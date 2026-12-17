use super::catalog::RealAgent;
use super::exercise::Exercised;
use super::exercise::Probe;
use crate::client::Event;
use crate::script::Announcement;
use crate::script::NewSession;
use crate::script::PermissionStep;
use crate::script::Redaction;
use crate::script::Script;
use crate::script::ScriptError;
use crate::script::Step;
use crate::script::StoredSession;
use crate::script::Turn;
use agent_client_protocol::v1::schema::SessionUpdate;
use agent_client_protocol::v1::schema::StopReason;
use std::path::PathBuf;

/// The folder every recorded path is moved to.
pub const FIXTURE_DIRECTORY: &str = "/work/fixture";

/// The identifier of the stored session in a recording.
const STORED_SESSION: &str = "stored-session";

/// Why a conversation cannot become a script.
#[derive(Debug, thiserror::Error)]
pub enum RecordError {
	#[error("the agent failed the prompt {prompt:?}: {message}")]
	TurnFailed { prompt: String, message: String },

	#[error("cannot write the script")]
	Serialize(#[from] serde_json::Error),

	#[error("the redacted script is not valid")]
	Redacted(#[from] ScriptError),
}

/// Turns what a real agent did into a script.
///
/// The recording follows the path of an allowed tool call, so a permission step has no `allowed`
/// steps and rejects by ending the turn. That branch is not recorded. A session the agent listed and replayed
/// becomes a stored session. The redactions run on the script's text before it is read back, so
/// nothing of a person's machine stays in it.
///
/// # Errors
///
/// Returns an error when a prompt failed, or the redactions break the script.
pub fn record(
	agent: &RealAgent,
	exercised: &Exercised,
	mode: Option<&str>,
	redactions: &[Redaction],
) -> Result<Script, RecordError> {
	let conversation = &exercised.conversation;
	let mut turns = Vec::with_capacity(conversation.turns.len());
	let mut announcements = Vec::new();

	for (index, turn) in conversation.turns.iter().enumerate() {
		let stop_reason = turn.result.as_ref().map_err(|message| {
			return RecordError::TurnFailed { prompt: turn.prompt.clone(), message: message.clone() };
		})?;

		let mut events = turn.events.iter().peekable();

		// What an agent announces after `session/new` arrives with the first turn's events.
		if index == 0 {
			while let Some(Event::Update(update)) = events.peek() {
				if !is_announcement(update) {
					break;
				}

				announcements.push(scrub(update));
				events.next();
			}
		}

		let mut steps: Vec<Step> = events.map(step).collect();
		steps.push(Step::EndTurn { stop_reason: *stop_reason });

		turns.push(Turn { prompt: turn.prompt.clone(), steps });
	}

	let script = Script {
		agent: Some(agent.name.to_owned()),
		mode: mode.map(str::to_owned),
		initialize: Announcement {
			agent_capabilities: conversation.initialize.agent_capabilities.clone(),
			authentication_methods: conversation.initialize.auth_methods.clone(),
			agent_information: conversation.initialize.agent_info.clone(),
		},
		new_session: NewSession {
			modes: conversation.new_session.modes.clone(),
			configuration_options: conversation.new_session.config_options.clone(),
			updates: announcements,
		},
		stored_sessions: stored_sessions(exercised),
		turns,
	};

	let redacted = redactions
		.iter()
		.fold(script.to_json()?, |text, redaction| return redaction.apply(&text));

	return Ok(Script::from_json(&redacted)?);
}

const fn is_announcement(update: &SessionUpdate) -> bool {
	return matches!(
		update,
		SessionUpdate::AvailableCommandsUpdate(_)
			| SessionUpdate::ConfigOptionUpdate(_)
			| SessionUpdate::SessionInfoUpdate(_)
			| SessionUpdate::CurrentModeUpdate(_)
	);
}

/// Takes the commands out that come from the person's own skills and plugins. Claude Code lists
/// them next to its own, with `(user)` or `(project)` at the end of the description, and a plugin's
/// name after a colon.
fn scrub(update: &SessionUpdate) -> SessionUpdate {
	let SessionUpdate::AvailableCommandsUpdate(announced) = update else {
		return update.clone();
	};

	let mut scrubbed = announced.clone();

	scrubbed.available_commands.retain(|command| {
		let personal = command.description.ends_with("(user)")
			|| command.description.ends_with("(project)")
			|| command.name.contains(':');

		return !personal;
	});

	return SessionUpdate::AvailableCommandsUpdate(scrubbed);
}

fn step(event: &Event) -> Step {
	return match event {
		Event::Update(update) => Step::Update { update: scrub(update) },
		Event::Permission(record) => Step::Permission(PermissionStep {
			tool_call: record.request.tool_call.clone(),
			options: record.request.options.clone(),
			allowed: Vec::new(),
			rejected: vec![Step::EndTurn { stop_reason: StopReason::EndTurn }],
		}),
	};
}

fn stored_sessions(exercised: &Exercised) -> Vec<StoredSession> {
	let Probe::Done(history) = &exercised.replay else {
		return Vec::new();
	};

	let title = match &exercised.listing {
		Probe::Done(listing) => listing.session.as_ref().and_then(|session| return session.title.clone()),
		_ => None,
	};

	return vec![StoredSession {
		session_id: STORED_SESSION.to_owned(),
		working_directory: PathBuf::from(FIXTURE_DIRECTORY),
		title,
		history: history.clone(),
	}];
}
