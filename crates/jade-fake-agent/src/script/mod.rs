//! The script format: what a fake agent announces and what it does for each prompt.
//!
//! A script is a JSON file. Its keys use camelCase, like the ACP messages it embeds. The ACP parts
//! (capabilities, session updates, permission options) are the ACP v1 types, so a script that
//! loads is made of valid messages.

use agent_client_protocol::v1::schema::AgentCapabilities;
use agent_client_protocol::v1::schema::AuthMethod;
use agent_client_protocol::v1::schema::Implementation;
use agent_client_protocol::v1::schema::SessionConfigOption;
use agent_client_protocol::v1::schema::SessionModeState;
use agent_client_protocol::v1::schema::SessionUpdate;
use serde::Deserialize;
use serde::Serialize;
use std::path::Path;
use std::path::PathBuf;

mod error;
mod recording;
mod step;

pub use error::ScriptError;
pub use recording::Redaction;
pub use step::PermissionStep;
pub use step::Step;

/// A scripted agent.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Script {
	/// The real agent this script was recorded from, as named in the catalog of the
	/// `jade-real-agents` binary. A script written by hand leaves it out.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub agent: Option<String>,

	/// What the agent answers to `initialize`.
	#[serde(default)]
	pub initialize: Announcement,

	/// What the agent answers to `session/new`.
	#[serde(default)]
	pub new_session: NewSession,

	/// The mode a client selects after `session/new`, before the first prompt. The fake agent only
	/// checks that a mode the client selects exists. `jade-real-agents` selects this one, so a real
	/// agent behaves as it did when the script was recorded.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub mode: Option<String>,

	/// Sessions that exist before the first prompt. `session/list` returns them and
	/// `session/load` replays their history.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub stored_sessions: Vec<StoredSession>,

	/// One entry for each prompt, in order. The n-th prompt of a session plays the n-th turn.
	#[serde(default)]
	pub turns: Vec<Turn>,
}

/// What an agent announces in its `initialize` response.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Announcement {
	#[serde(default)]
	pub agent_capabilities: AgentCapabilities,

	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub authentication_methods: Vec<AuthMethod>,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub agent_information: Option<Implementation>,
}

/// What an agent announces when a session starts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewSession {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub modes: Option<SessionModeState>,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub configuration_options: Option<Vec<SessionConfigOption>>,

	/// Updates sent right after the `session/new` response, such as the available commands.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub updates: Vec<SessionUpdate>,
}

/// A session that already exists when the agent starts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StoredSession {
	pub session_id: String,

	pub working_directory: PathBuf,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub title: Option<String>,

	/// The updates that `session/load` replays.
	#[serde(default)]
	pub history: Vec<SessionUpdate>,
}

/// The agent's behaviour for one prompt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Turn {
	/// The text a person sent when the turn was recorded. `jade-real-agents` sends it to real
	/// agents. The fake agent ignores it and plays the turn for whatever prompt arrives.
	pub prompt: String,

	/// What the agent does, in order. The last step ends the turn or the process.
	pub steps: Vec<Step>,
}

impl Script {
	/// Reads and checks a script.
	///
	/// # Errors
	///
	/// Returns an error when the file cannot be read, is not a valid script, or has a turn
	/// that never ends.
	pub fn from_path(path: &Path) -> Result<Self, ScriptError> {
		let text =
			std::fs::read_to_string(path).map_err(|source| ScriptError::Read { path: path.to_path_buf(), source })?;

		return Self::from_json(&text).map_err(|error| error.at(path));
	}

	/// Parses and checks a script.
	///
	/// # Errors
	///
	/// Returns an error when the text is not a valid script, or has a turn that never ends.
	pub fn from_json(text: &str) -> Result<Self, ScriptError> {
		let script: Self = serde_json::from_str(text).map_err(|source| ScriptError::Parse { path: None, source })?;
		script.validate()?;

		return Ok(script);
	}

	/// Writes the script as indented JSON with a final newline.
	///
	/// # Errors
	///
	/// Returns an error when serialization fails, which a script of valid ACP types never does.
	pub fn to_json(&self) -> Result<String, serde_json::Error> {
		let mut text = serde_json::to_string_pretty(self)?;
		text.push('\n');

		return Ok(text);
	}

	fn validate(&self) -> Result<(), ScriptError> {
		for (index, turn) in self.turns.iter().enumerate() {
			if !turn.steps.last().is_some_and(Step::is_final) {
				return Err(ScriptError::TurnNeverEnds { turn: index });
			}
		}

		return Ok(());
	}
}
