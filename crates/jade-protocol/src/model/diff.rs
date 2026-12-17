use crate::DiffIdentifier;
use crate::SessionIdentifier;
use crate::ToolCallIdentifier;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// A change that an agent made to one file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Diff {
	pub identifier: DiffIdentifier,

	/// The tool call that made the change, when the agent says which.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tool_call: Option<ToolCallIdentifier>,

	/// The path of the file.
	pub path: String,

	/// The text of the file before the change. Left out for a new file.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub old_text: Option<String>,

	/// The text of the file after the change.
	pub new_text: String,
}

/// The update of kind `session/diff`: adds a diff, or replaces the diff with
/// the same identifier whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiffUpdate {
	pub session: SessionIdentifier,

	/// The diff that the update adds or replaces.
	pub diff: DiffIdentifier,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tool_call: Option<ToolCallIdentifier>,

	pub path: String,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub old_text: Option<String>,

	pub new_text: String,
}
