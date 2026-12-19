use jade_client::AskKey;
use jade_protocol::PluginSettings;
use jade_protocol::Project;
use jade_protocol::Session;
use jade_protocol::SessionDeleteOutcome;
use jade_protocol::SessionIdentifier;

use super::SettingKey;

/// Why the host did not do what the person asked, in the words of the interface. `crate::controller` writes them from
/// the error of the request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
	pub words: String,
}

impl Refusal {
	#[must_use]
	pub fn new(words: impl Into<String>) -> Self {
		return Self { words: words.into() };
	}
}

/// How the host answered an intent. `ShellState::receive` applies it.
#[derive(Clone, Debug, PartialEq)]
pub enum Reply {
	/// The host opened the session, or refused to.
	Opened { session: SessionIdentifier, result: Result<Session, Refusal> },

	/// The host started a session, or refused to.
	Created(Result<Session, Refusal>),

	/// The host added the folder as a project, or refused to.
	ProjectAdded(Result<Project, Refusal>),

	/// The host took the prompt, or did not.
	Prompted { session: SessionIdentifier, result: Result<(), Refusal> },

	/// The host asked the agent to cancel the turn, or refused to.
	Cancelled { session: SessionIdentifier, result: Result<(), Refusal> },

	/// The host gave the option its new value, or refused to.
	OptionSet { session: SessionIdentifier, result: Result<(), Refusal> },

	/// The host settled the session, or refused to.
	Settled { session: SessionIdentifier, result: Result<(), Refusal> },

	/// The host deleted the session, settled it instead, or refused to.
	Deleted { session: SessionIdentifier, result: Result<SessionDeleteOutcome, Refusal> },

	/// The host took the answer to the ask, or refused it.
	Answered { session: SessionIdentifier, ask: AskKey, result: Result<(), Refusal> },

	/// The host kept the value of the setting and returned the settings of its plugin, or refused the value.
	SettingSet { setting: SettingKey, result: Result<PluginSettings, Refusal> },
}
