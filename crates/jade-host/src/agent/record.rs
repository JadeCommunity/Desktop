use super::identifier::now;
use super::identifier::random_identifier;
use crate::socket::Topic;
use jade_protocol::ConfigurationOption;
use jade_protocol::ConfigurationOptionControl;
use jade_protocol::ConfigurationOptionIdentifier;
use jade_protocol::ConfigurationOptionValue;
use jade_protocol::ContentBlock;
use jade_protocol::MessageIdentifier;
use jade_protocol::MessageRole;
use jade_protocol::MessageUpdate;
use jade_protocol::PermissionRequest;
use jade_protocol::PermissionRequestStatus;
use jade_protocol::PermissionRequestUpdate;
use jade_protocol::PromptContent;
use jade_protocol::Question;
use jade_protocol::QuestionStatus;
use jade_protocol::QuestionUpdate;
use jade_protocol::Session;
use jade_protocol::SessionDetailsUpdate;
use jade_protocol::SessionError;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionSetConfigurationOptionError;
use jade_protocol::SessionState;
use jade_protocol::StopReason;
use jade_protocol::TurnState;
use jade_protocol::TurnUpdate;
use jade_protocol::Update;
use jade_protocol::method::reason::ConfigurationOptionNotFound;
use jade_protocol::method::reason::ConfigurationOptionValueInvalid;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;

/// What the host knows about one session, and the topic that tells its
/// subscribers. The task of the session's agent changes it, and the methods
/// read it.
///
/// Every change publishes its update under the lock, so that the updates on
/// the topic come in the order of the changes.
pub(super) struct SessionRecord {
	identifier: SessionIdentifier,
	plugin: String,
	folder: PathBuf,
	topic: Topic,
	state: Mutex<RecordState>,

	/// Held while an agent starts for the session, so that two clients that
	/// open it at once start one agent.
	pub starting: tokio::sync::Mutex<()>,
}

struct RecordState {
	details: Session,
	turn: TurnState,
	configuration_options: Vec<ConfigurationOption>,
	permission_requests: Vec<PermissionRequest>,
	questions: Vec<Question>,
}

impl SessionRecord {
	pub(super) fn new(details: Session, plugin: String, folder: PathBuf) -> Self {
		let state = RecordState {
			details,
			turn: TurnState::Idle,
			configuration_options: Vec::new(),
			permission_requests: Vec::new(),
			questions: Vec::new(),
		};

		return Self {
			identifier: state.details.identifier.clone(),
			plugin,
			folder,
			topic: Topic::new(),
			state: Mutex::new(state),
			starting: tokio::sync::Mutex::new(()),
		};
	}

	pub(super) const fn identifier(&self) -> &SessionIdentifier {
		return &self.identifier;
	}

	/// The identifier of the plugin that drives the session.
	pub(super) fn plugin(&self) -> &str {
		return &self.plugin;
	}

	/// The folder where the agent runs.
	pub(super) fn folder(&self) -> &Path {
		return &self.folder;
	}

	/// The topic of the session, `session/<identifier>`.
	pub(super) const fn topic(&self) -> &Topic {
		return &self.topic;
	}

	/// The session as the index has it.
	pub(super) fn details(&self) -> Session {
		return self.lock().details.clone();
	}

	pub(super) fn turn(&self) -> TurnState {
		return self.lock().turn.clone();
	}

	/// Keeps what the host needs from an update of the driver, then publishes it.
	pub(super) fn apply_driver_update(&self, update: &Update) {
		let mut state = self.lock();

		match update {
			Update::SessionDetails(details) => {
				if let Some(agent_session) = &details.agent_session {
					state.details.agent_session = Some(agent_session.clone());
				}

				if let Some(title) = &details.title {
					state.details.title = Some(title.clone());
				}

				state.details.updated_at = details.updated_at.unwrap_or_else(now);
			}
			Update::SessionConfigurationOptions(options) => {
				state.configuration_options.clone_from(&options.configuration_options);
			}
			_ => {}
		}

		self.publish(update);
		drop(state);
	}

	/// Adds the person's prompt to the transcript, as a message of the host
	/// (D-0080), and returns its identifier.
	pub(super) fn add_prompt(&self, prompt: &[PromptContent]) -> MessageIdentifier {
		let message = MessageIdentifier::new(random_identifier());

		let content = prompt
			.iter()
			.map(|block| {
				return match block {
					PromptContent::Text(text) => ContentBlock::Text(text.clone()),
					PromptContent::Unknown(unknown) => ContentBlock::Unknown(unknown.clone()),
				};
			})
			.collect();

		let state = self.lock();

		self.publish(&Update::SessionMessage(MessageUpdate {
			session: self.identifier.clone(),
			message: message.clone(),
			role: MessageRole::User,
			content: Some(content),
		}));

		drop(state);

		return message;
	}

	/// A turn starts.
	pub(super) fn start_turn(&self) {
		let mut state = self.lock();

		state.turn = TurnState::Running;
		self.publish_turn(&state, None);
		self.change_state(&mut state, SessionState::Working);
		drop(state);
	}

	/// The turn ends, with the reason the agent or the host gave. The
	/// requests to the person that still wait can no longer be answered.
	pub(super) fn end_turn(&self, reason: Option<StopReason>) {
		let mut state = self.lock();

		self.cancel_requests(&mut state);

		state.turn = TurnState::Idle;
		self.publish_turn(&state, reason);
		self.change_state(&mut state, SessionState::Active);
		drop(state);
	}

	/// The driver asks the person for permission. A running turn waits for the
	/// answer.
	pub(super) fn ask_permission(&self, request: PermissionRequest) {
		let mut state = self.lock();

		self.publish(&permission_update(&self.identifier, &request));
		state.permission_requests.push(request);
		self.wait_for_person(&mut state);
		drop(state);
	}

	/// The driver asks the person a question. A running turn waits for the
	/// answer.
	pub(super) fn ask_question(&self, question: Question) {
		let mut state = self.lock();

		self.publish(&question_update(&self.identifier, &question));
		state.questions.push(question);
		self.wait_for_person(&mut state);
		drop(state);
	}

	/// Sets the error of the session, or clears it. Publishes nothing when it
	/// does not change.
	pub(super) fn set_error(&self, error: Option<SessionError>) {
		let mut state = self.lock();

		if state.details.error == error {
			return;
		}

		state.details.error.clone_from(&error);
		state.details.updated_at = now();

		self.publish(&Update::SessionDetails(SessionDetailsUpdate {
			error: Some(error),
			updated_at: Some(state.details.updated_at),
			..self.empty_details()
		}));

		drop(state);
	}

	/// Checks that `value` fits the configuration option `option` that the
	/// driver gave last.
	pub(super) fn check_configuration(
		&self,
		option: &ConfigurationOptionIdentifier,
		value: &ConfigurationOptionValue,
	) -> Result<(), SessionSetConfigurationOptionError> {
		let state = self.lock();

		let Some(found) = state
			.configuration_options
			.iter()
			.find(|known| return known.identifier == *option)
		else {
			return Err(ConfigurationOptionNotFound { session: self.identifier.clone(), option: option.clone() }.into());
		};

		let fits = match (&found.control, value) {
			(ConfigurationOptionControl::Select(control), ConfigurationOptionValue::Select(value)) => {
				control.choices.iter().any(|choice| return choice.value == value.value)
			}
			(ConfigurationOptionControl::Boolean(_), ConfigurationOptionValue::Boolean(_)) => true,
			_ => false,
		};

		drop(state);

		if !fits {
			return Err(
				ConfigurationOptionValueInvalid { session: self.identifier.clone(), option: option.clone() }.into()
			);
		}

		return Ok(());
	}

	fn wait_for_person(&self, state: &mut RecordState) {
		if state.turn == TurnState::Running {
			state.turn = TurnState::WaitingForAnswer;
			self.publish_turn(state, None);
		}

		if !state.details.waiting_for_person {
			state.details.waiting_for_person = true;
			state.details.updated_at = now();

			self.publish(&Update::SessionDetails(SessionDetailsUpdate {
				waiting_for_person: Some(true),
				updated_at: Some(state.details.updated_at),
				..self.empty_details()
			}));
		}
	}

	fn cancel_requests(&self, state: &mut RecordState) {
		for mut request in state.permission_requests.drain(..) {
			request.status = PermissionRequestStatus::Cancelled;
			self.publish(&permission_update(&self.identifier, &request));
		}

		for mut question in state.questions.drain(..) {
			question.status = QuestionStatus::Cancelled;
			self.publish(&question_update(&self.identifier, &question));
		}

		if state.details.waiting_for_person {
			state.details.waiting_for_person = false;

			self.publish(&Update::SessionDetails(SessionDetailsUpdate {
				waiting_for_person: Some(false),
				..self.empty_details()
			}));
		}
	}

	fn publish_turn(&self, state: &RecordState, reason: Option<StopReason>) {
		self.publish(&Update::SessionTurn(TurnUpdate {
			session: self.identifier.clone(),
			state: state.turn.clone(),
			stop_reason: reason,
		}));
	}

	fn change_state(&self, state: &mut RecordState, session_state: SessionState) {
		state.details.state = session_state.clone();
		state.details.updated_at = now();

		self.publish(&Update::SessionDetails(SessionDetailsUpdate {
			state: Some(session_state),
			updated_at: Some(state.details.updated_at),
			..self.empty_details()
		}));
	}

	fn empty_details(&self) -> SessionDetailsUpdate {
		return SessionDetailsUpdate {
			session: self.identifier.clone(),
			agent_session: None,
			title: None,
			state: None,
			waiting_for_person: None,
			error: None,
			updated_at: None,
		};
	}

	fn publish(&self, update: &Update) {
		// The updates of the session model hold strings, numbers, lists and
		// objects with string keys, which serde_json always encodes.
		let payload = serde_json::to_value(update).expect("an update of the session model encodes as JSON");

		self.topic.publish(payload);
	}

	fn lock(&self) -> MutexGuard<'_, RecordState> {
		// Each change under the lock is a few assignments and publications, so
		// a panic leaves the state usable.
		return self.state.lock().unwrap_or_else(PoisonError::into_inner);
	}
}

fn permission_update(session: &SessionIdentifier, request: &PermissionRequest) -> Update {
	return Update::SessionPermissionRequest(PermissionRequestUpdate {
		session: session.clone(),
		request: request.identifier.clone(),
		tool_call: request.tool_call.clone(),
		title: request.title.clone(),
		options: request.options.clone(),
		status: request.status.clone(),
		selected_option: request.selected_option.clone(),
	});
}

fn question_update(session: &SessionIdentifier, question: &Question) -> Update {
	return Update::SessionQuestion(QuestionUpdate {
		session: session.clone(),
		question: question.identifier.clone(),
		title: question.title.clone(),
		detail: question.detail.clone(),
		input: question.input.clone(),
		status: question.status.clone(),
		answer: question.answer.clone(),
	});
}
