use super::identifier::now;
use super::identifier::random_identifier;
use crate::session_store::SessionCache;
use crate::session_store::SessionIndex;
use crate::session_store::SessionStore;
use crate::session_store::StoredSession;
use crate::socket::Snapshot;
use crate::socket::Topic;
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
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::sync::Weak;

/// What the host knows about one session, and the topic that tells its
/// subscribers. The task of the session's agent changes it, and the methods
/// read it.
///
/// Every change goes through the session's cache under the lock, so that the
/// updates on the topic come in the order of the changes, and a snapshot
/// matches its sequence number.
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
	cache: SessionCache,

	/// The person settled the session while a turn ran, so it settles when the
	/// turn ends.
	settle_after_turn: bool,
}

/// Where the records of a host keep their sessions (T-0011).
pub(super) struct Storage {
	pub store: Arc<SessionStore>,
	pub index: Arc<SessionIndex>,
}

impl SessionRecord {
	/// A session that enters the index now, with an empty transcript.
	pub(super) fn create(details: Session, plugin: String, folder: PathBuf, storage: &Storage) -> Arc<Self> {
		return Arc::new_cyclic(|record| {
			let topic = session_topic(record, 0, storage);

			let cache = SessionCache::create(
				details,
				&plugin,
				&folder,
				topic.clone(),
				Arc::clone(&storage.store),
				Arc::clone(&storage.index),
			);

			return Self::from_cache(cache, plugin, folder, topic);
		});
	}

	/// A session that the store kept. Its topic goes on from its newest
	/// sequence number, and its transcript loads when something needs it.
	pub(super) fn restore(stored: StoredSession, storage: &Storage) -> Arc<Self> {
		return Arc::new_cyclic(|record| {
			let topic = session_topic(record, stored.sequence, storage);

			let cache = SessionCache::restore(
				stored.details,
				topic.clone(),
				Arc::clone(&storage.store),
				Arc::clone(&storage.index),
			);

			return Self::from_cache(cache, stored.plugin, stored.folder, topic);
		});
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
		return self.lock().cache.details().clone();
	}

	pub(super) fn turn(&self) -> TurnState {
		return self.lock().cache.content().turn().state.clone();
	}

	/// The whole state of the session, with the sequence number of the newest
	/// update that it reflects.
	pub(super) fn snapshot(&self) -> Snapshot {
		return self.lock().cache.snapshot();
	}

	/// Keeps what the host needs from an update of the driver, then publishes
	/// it.
	///
	/// From the details, the host takes the agent's session and the title. The
	/// state of the session, its error and whether it waits for the person are
	/// the host's own.
	pub(super) fn apply_driver_update(&self, update: &Update) {
		let mut state = self.lock();

		match update {
			Update::SessionDetails(details) => {
				let update = SessionDetailsUpdate {
					agent_session: details.agent_session.clone(),
					title: details.title.clone(),
					updated_at: Some(details.updated_at.unwrap_or_else(now)),
					lines_added: None,
					lines_removed: None,
					..self.empty_details()
				};

				state.cache.publish(&Update::SessionDetails(update));
			}
			_ => state.cache.publish(update),
		}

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

		self.lock().cache.publish(&Update::SessionMessage(MessageUpdate {
			session: self.identifier.clone(),
			message: message.clone(),
			role: MessageRole::User,
			content: Some(content),
		}));

		return message;
	}

	/// A turn starts. A settled session becomes active again.
	pub(super) fn start_turn(&self) {
		let mut state = self.lock();

		state.settle_after_turn = false;

		self.publish_turn(&mut state, TurnState::Running, None);
		self.change_state(&mut state, SessionState::Working);
		drop(state);
	}

	/// The turn ends, with the reason the agent or the host gave. The
	/// requests to the person that still wait can no longer be answered. A
	/// session that the person settled during the turn settles now.
	pub(super) fn end_turn(&self, reason: Option<StopReason>) {
		let mut state = self.lock();

		self.cancel_requests(&mut state);
		self.publish_turn(&mut state, TurnState::Idle, reason);

		let session_state = state_after_turn(std::mem::take(&mut state.settle_after_turn));

		self.change_state(&mut state, session_state);
		drop(state);
	}

	/// Marks the session as settled in the index (D-0069), at once when no
	/// turn runs, and when the turn ends otherwise.
	pub(super) fn settle(&self) {
		let mut state = self.lock();

		if state.cache.content().turn().state != TurnState::Idle {
			state.settle_after_turn = true;

			return;
		}

		if state.cache.details().state != SessionState::Settled {
			self.change_state(&mut state, SessionState::Settled);
		}

		drop(state);
	}

	/// The driver asks the person for permission. A running turn waits for the
	/// answer.
	pub(super) fn ask_permission(&self, request: &PermissionRequest) {
		let mut state = self.lock();

		state.cache.publish(&permission_update(&self.identifier, request));
		self.wait_for_person(&mut state);
		drop(state);
	}

	/// The driver asks the person a question. A running turn waits for the
	/// answer.
	pub(super) fn ask_question(&self, question: &Question) {
		let mut state = self.lock();

		state.cache.publish(&question_update(&self.identifier, question));
		self.wait_for_person(&mut state);
		drop(state);
	}

	/// Sets the error of the session, or clears it. Publishes nothing when it
	/// does not change.
	pub(super) fn set_error(&self, error: Option<SessionError>) {
		let mut state = self.lock();

		if state.cache.details().error == error {
			return;
		}

		state.cache.publish(&Update::SessionDetails(SessionDetailsUpdate {
			error: Some(error),
			updated_at: Some(now()),
			lines_added: None,
			lines_removed: None,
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
		let mut state = self.lock();

		let Some(found) = state
			.cache
			.content()
			.extras()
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

	fn from_cache(cache: SessionCache, plugin: String, folder: PathBuf, topic: Topic) -> Self {
		return Self {
			identifier: cache.details().identifier.clone(),
			plugin,
			folder,
			topic,
			state: Mutex::new(RecordState { cache, settle_after_turn: false }),
			starting: tokio::sync::Mutex::new(()),
		};
	}

	fn wait_for_person(&self, state: &mut RecordState) {
		if state.cache.content().turn().state == TurnState::Running {
			self.publish_turn(state, TurnState::WaitingForAnswer, None);
		}

		if !state.cache.details().waiting_for_person {
			state.cache.publish(&Update::SessionDetails(SessionDetailsUpdate {
				waiting_for_person: Some(true),
				updated_at: Some(now()),
				lines_added: None,
				lines_removed: None,
				..self.empty_details()
			}));
		}
	}

	fn cancel_requests(&self, state: &mut RecordState) {
		let content = state.cache.content();
		let requests = content.permission_requests().to_vec();
		let questions = content.questions().to_vec();

		for mut request in requests {
			request.status = PermissionRequestStatus::Cancelled;
			state.cache.publish(&permission_update(&self.identifier, &request));
		}

		for mut question in questions {
			question.status = QuestionStatus::Cancelled;
			state.cache.publish(&question_update(&self.identifier, &question));
		}

		if state.cache.details().waiting_for_person {
			state.cache.publish(&Update::SessionDetails(SessionDetailsUpdate {
				waiting_for_person: Some(false),
				..self.empty_details()
			}));
		}
	}

	fn publish_turn(&self, state: &mut RecordState, turn: TurnState, reason: Option<StopReason>) {
		state.cache.publish(&Update::SessionTurn(TurnUpdate {
			session: self.identifier.clone(),
			state: turn,
			stop_reason: reason,
		}));
	}

	fn change_state(&self, state: &mut RecordState, session_state: SessionState) {
		state.cache.publish(&Update::SessionDetails(SessionDetailsUpdate {
			state: Some(session_state),
			updated_at: Some(now()),
			lines_added: None,
			lines_removed: None,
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
			lines_added: None,
			lines_removed: None,
		};
	}

	fn lock(&self) -> MutexGuard<'_, RecordState> {
		// Each change under the lock is a few publications through the cache,
		// so a panic leaves the state usable.
		return self.state.lock().unwrap_or_else(PoisonError::into_inner);
	}
}

/// The state of a session whose turn ended: settled when the person settled it
/// during the turn, and active otherwise.
const fn state_after_turn(settles: bool) -> SessionState {
	if settles {
		return SessionState::Settled;
	}

	return SessionState::Active;
}

/// The topic of a session, whose snapshots `record` takes.
fn session_topic(record: &Weak<SessionRecord>, latest: u64, storage: &Storage) -> Topic {
	let record = record.clone();

	return Topic::with_snapshots(storage.store.retention(), latest, move || {
		return record.upgrade().map(|record| return record.snapshot());
	});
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
		answered_by: request.answered_by.clone(),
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
		answered_by: question.answered_by.clone(),
	});
}
