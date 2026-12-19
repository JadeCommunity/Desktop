use jade_protocol::AgentIdentifier;
use jade_protocol::ConfigurationOptionIdentifier;
use jade_protocol::ConfigurationOptionValue;
use jade_protocol::ModelChoice;
use jade_protocol::ProjectIdentifier;
use jade_protocol::SessionIdentifier;
use jade_protocol::SettingValue;
use tokio::sync::mpsc;

use super::Answer;
use super::SettingKey;

/// What the person asked of the host, for `crate::controller` to carry out.
///
/// The views never reach the host. A handler calls a method of `ShellState`, which changes the state and pushes an
/// intent, and the outcome comes back as a `Reply`.
#[derive(Clone, Debug, PartialEq)]
pub enum Intent {
	/// Follow this session in the main area, and open it on the host.
	Open(SessionIdentifier),

	/// Start a session of `agent` in `project`, on `model`, or on the agent's default model without one.
	Create { project: ProjectIdentifier, agent: AgentIdentifier, model: Option<ModelChoice> },

	/// Add the folder at this absolute path as a project.
	AddProject { folder: String },

	/// Send a prompt of text to the agent of the session.
	Prompt { session: SessionIdentifier, text: String },

	/// Cancel the running turn of the session.
	Cancel(SessionIdentifier),

	/// Give a configuration option of the session a new value.
	SetOption { session: SessionIdentifier, option: ConfigurationOptionIdentifier, value: ConfigurationOptionValue },

	/// Settle the session (D-0069).
	Settle(SessionIdentifier),

	/// Delete the session, which the person confirmed (D-0041).
	Delete(SessionIdentifier),

	/// Answer a permission request or a question of the session (D-0028).
	Answer { session: SessionIdentifier, answer: Answer },

	/// Give a setting of a plugin a new value, which the host keeps for the profile, or put it back to its default
	/// when `value` is `None` (D-0102).
	SetSetting { setting: SettingKey, value: Option<SettingValue> },
}

/// Where the state of the shell sends its intents: the controller, or nothing in the stories and the tests that have
/// no host.
#[derive(Clone, Debug)]
pub struct Outbox {
	sender: mpsc::UnboundedSender<Intent>,
}

impl Outbox {
	/// An outbox, and the receiver of what it sends.
	#[must_use]
	pub fn channel() -> (Self, mpsc::UnboundedReceiver<Intent>) {
		let (sender, receiver) = mpsc::unbounded_channel();

		return (Self { sender }, receiver);
	}

	pub fn send(&self, intent: Intent) {
		// The receiver is gone only when the controller ended, as the application quits, or in a story with no host.
		let _ = self.sender.send(intent);
	}
}

impl Default for Outbox {
	/// An outbox whose intents go nowhere.
	fn default() -> Self {
		return Self::channel().0;
	}
}
