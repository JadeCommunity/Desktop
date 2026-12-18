use jade_protocol::PermissionRequest;
use jade_protocol::Question;
use jade_protocol::StopReason;
use jade_protocol::Update;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// What the driver asks the host to do. Each variant becomes one action of
/// `wit/host.wit`. This type keeps the values decoded, so that the tests
/// compare them without text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
	/// An update of the session model.
	Emit(Update),

	/// A frame for Claude Code's standard input. The host adds no line feed, so
	/// the component does.
	Write(Value),

	/// A permission request for the person.
	AskPermission(PermissionRequest),

	/// A question for the person.
	AskQuestion(Question),

	/// The end of the turn, with the reason when there is one.
	EndTurn(Option<StopReason>),

	/// Claude Code needs the person to sign in. The text is the hint for the
	/// person. The host ends the turn and the process.
	SignInRequired(String),

	/// Stops Claude Code's process.
	Stop,
}

/// What the host needs to start the process for a session, and what it does
/// once the process runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Launch {
	/// The arguments that follow the program of the manifest.
	pub arguments: Vec<String>,

	/// The variables that the process gets, by name. The host sets them over
	/// those of the manifest, and the person's variables win over them.
	pub environment: BTreeMap<String, String>,

	/// The actions that the host carries out once the process runs.
	pub actions: Vec<Action>,
}
