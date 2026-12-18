use jade_protocol::PermissionRequest;
use jade_protocol::Question;
use jade_protocol::StopReason;
use jade_protocol::Update;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;

/// What the driver asks the host to do. Each variant becomes one action of
/// `wit/host.wit`. This type keeps the values decoded, so that the tests
/// compare them without text.
// An update is much larger than the other variants. Actions live in a short list that the host reads once,
// so boxing each update would only add an allocation.
#[expect(clippy::large_enum_variant)]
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

	/// Stops Claude Code's process.
	Stop,
}

/// What the host needs to start the process for a session, and what it does
/// once the process runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Launch {
	/// The arguments that follow the program of the manifest.
	pub arguments: Vec<String>,

	/// The actions that the host carries out once the process runs.
	pub actions: Vec<Action>,
}
