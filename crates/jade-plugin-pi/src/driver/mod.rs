//! The driver of Pi (D-0080): it translates the records that `pi --mode rpc`
//! writes into the updates of the session model, and the commands of a person
//! into the commands that Pi reads.
//!
//! It does no I/O. The host starts Pi, hands each line of its standard output
//! to [`Driver::on_output`], and carries out the [`Action`]s that come back.
//! The driver keeps what it learns between calls for each session, because
//! one instance of the plugin drives every session.

pub use self::action::Action;
pub use self::command::Command;
pub use self::listing::Listing;
pub use self::listing::Reading;
pub use self::listing::listing;

use self::record::Record;
use self::session::Session;
use jade_protocol::ModelChoice;
use std::collections::BTreeMap;

mod action;
mod command;
mod configuration;
mod dialog;
mod event;
mod input;
mod listing;
mod record;
mod response;
mod session;
mod tool;

#[cfg(test)]
mod tests;

/// A session that starts or resumes.
#[derive(Debug, Clone, Copy)]
pub struct SessionStart<'a> {
	/// Jade's identifier of the session.
	pub session: &'a str,

	/// Pi's own identifier of the session, for a session that resumes.
	pub agent_session: Option<&'a str>,

	/// A number that differs from the one of any earlier process of the
	/// session, such as the time in milliseconds. It keeps the identifiers of
	/// the messages that the driver makes apart.
	pub run: u64,

	/// The model that the person picked for a new session, as the value of the
	/// model option, `provider/model`, with a thinking level as its effort.
	pub model: Option<&'a ModelChoice>,
}

/// What the host needs to start Pi for a session.
#[derive(Debug, Clone, PartialEq)]
pub struct Launch {
	/// The arguments that follow the program and the arguments of the manifest.
	pub arguments: Vec<String>,

	/// The actions that the host carries out once the process runs.
	pub actions: Vec<Action>,
}

/// The driver for every session of the plugin.
#[derive(Default)]
pub struct Driver {
	sessions: BTreeMap<String, Session>,
}

impl Driver {
	/// Starts or resumes a session. A resumed session gives Pi its own
	/// identifier of the session, which it finds in its session files.
	pub fn start(&mut self, start: &SessionStart<'_>) -> Launch {
		let mut session = Session::new(start.session, start.run);

		let mut arguments = vec!["--mode".to_owned(), "rpc".to_owned()];

		if let Some(agent_session) = start.agent_session {
			arguments.extend(["--session".to_owned(), agent_session.to_owned()]);
		}

		if let Some(choice) = start.model {
			// The value names the provider before the first slash, since a model identifier can hold slashes.
			match choice.model.split_once('/') {
				Some((provider, model)) => arguments.extend([
					"--provider".to_owned(),
					provider.to_owned(),
					"--model".to_owned(),
					model.to_owned(),
				]),
				None => arguments.extend(["--model".to_owned(), choice.model.clone()]),
			}

			if let Some(level) = &choice.effort {
				arguments.extend(["--thinking".to_owned(), level.clone()]);
			}
		}

		let actions = session.start_requests();

		self.sessions.insert(start.session.to_owned(), session);

		return Launch { arguments, actions };
	}

	/// Translates a line that Pi wrote to its standard output, without the line
	/// feed. A line that is not a record, and a record of a kind the driver
	/// does not read, give no action.
	pub fn on_output(&mut self, session: &str, line: &str) -> Vec<Action> {
		let Some(state) = self.sessions.get_mut(session) else {
			return Vec::new();
		};

		let Ok(record) = serde_json::from_str::<Record>(line) else {
			return Vec::new();
		};

		return state.handle(record);
	}

	/// Translates a command of a person.
	pub fn on_command(&mut self, session: &str, command: Command) -> Vec<Action> {
		return self
			.sessions
			.get_mut(session)
			.map_or_else(Vec::new, |state| return state.on_command(command));
	}

	/// Tells the driver that Pi's process ended. A turn that still runs ends
	/// with the stop reason that says the agent ended.
	pub fn on_exit(&mut self, session: &str) -> Vec<Action> {
		let Some(state) = self.sessions.remove(session) else {
			return Vec::new();
		};

		if state.running {
			return vec![Action::EndTurn(Some(jade_protocol::StopReason::AgentExited))];
		}

		return Vec::new();
	}
}
