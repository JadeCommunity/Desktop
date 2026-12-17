use crate::SessionIdentifier;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// A slash command that an agent announces, which the person runs by sending
/// a prompt that starts with its name (D-0040).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SlashCommand {
	/// The name, without the slash.
	pub name: String,

	pub description: String,

	/// A hint for the text that follows the name, when the command takes any.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub input_hint: Option<String>,
}

/// The update of kind `session/slashCommands`: replaces the list of slash
/// commands of the session whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SlashCommandsUpdate {
	pub session: SessionIdentifier,
	pub slash_commands: Vec<SlashCommand>,
}
