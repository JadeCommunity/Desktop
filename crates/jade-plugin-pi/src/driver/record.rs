//! The records that Pi writes to its standard output in RPC mode, as far as
//! the driver reads them. Pi's own documentation has the full protocol:
//! `rpc.md`, `rpc-commands.md`, `rpc-extension-ui.md` and `json.md`.
//!
//! A record of a kind the driver does not read decodes to [`Record::Other`].
//! A line that is not a record at all does not decode.

use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// One line of Pi's standard output.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Record {
	/// The result of a command.
	Response(Response),

	/// One low-level run ended. Retries can still follow.
	AgentEnd(AgentEnd),

	/// Pi has nothing more to do for the prompt.
	AgentSettled(AgentSettled),

	MessageStart {
		message: Message,
	},

	MessageUpdate(MessageUpdate),

	MessageEnd {
		message: Message,
	},

	ToolExecutionStart(ToolExecution),
	ToolExecutionUpdate(ToolExecution),
	ToolExecutionEnd(ToolExecution),

	/// The name of the session changed. Pi calls the record
	/// `session_info_changed`.
	#[serde(rename = "session_info_changed")]
	SessionNameChanged {
		name: Option<String>,
	},

	ThinkingLevelChanged {
		level: String,
	},

	/// An extension asks for something, such as a dialog.
	ExtensionUiRequest(DialogRequest),

	#[serde(other)]
	Other,
}

#[derive(Debug, Deserialize)]
pub struct Response {
	pub command: String,
	pub success: bool,
	pub error: Option<String>,
	pub data: Option<Value>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentEnd {
	#[serde(default)]
	pub will_retry: bool,
}

#[derive(Debug, Deserialize)]
pub struct AgentSettled {
	#[serde(default)]
	pub aborted: bool,
}

/// A message of the conversation. Only the fields that the driver reads are
/// here.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
	pub role: String,

	#[serde(default)]
	pub content: Content,

	pub stop_reason: Option<String>,

	#[serde(rename = "errorMessage")]
	pub error: Option<String>,

	/// Milliseconds since the Unix epoch. It identifies the message in its
	/// session.
	#[serde(default)]
	pub timestamp: i64,

	pub usage: Option<Usage>,
}

/// The content of a message: a text, or blocks.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Content {
	Text(String),
	Blocks(Vec<Block>),
}

impl Default for Content {
	fn default() -> Self {
		return Self::Blocks(Vec::new());
	}
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Block {
	Text {
		text: String,
	},

	Thinking {
		thinking: String,
	},

	#[serde(other)]
	Other,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Usage {
	#[serde(default)]
	pub total_tokens: u64,

	pub cost: Option<UsageCost>,
}

#[derive(Debug, Deserialize)]
pub struct UsageCost {
	#[serde(default)]
	pub total: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageUpdate {
	pub assistant_message_event: StreamEvent,
}

/// The change of an assistant message that a `message_update` carries.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamEvent {
	TextDelta {
		delta: String,
	},

	ThinkingDelta {
		delta: String,
	},

	#[serde(rename_all = "camelCase")]
	ToolcallStart {
		id: String,
		tool_name: String,
	},

	#[serde(rename_all = "camelCase")]
	ToolcallEnd {
		tool_call: ToolCall,
	},

	#[serde(other)]
	Other,
}

#[derive(Debug, Deserialize)]
pub struct ToolCall {
	pub id: String,
	pub name: String,

	#[serde(default)]
	pub arguments: Value,
}

/// A `tool_execution_*` record.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolExecution {
	pub tool_call_id: String,
	pub tool_name: String,

	#[serde(default, rename = "args")]
	pub arguments: Value,

	/// The result so far, in `tool_execution_update`.
	pub partial_result: Option<ToolResult>,

	/// The final result, in `tool_execution_end`.
	pub result: Option<ToolResult>,

	#[serde(default)]
	pub is_error: bool,
}

#[derive(Debug, Deserialize)]
pub struct ToolResult {
	#[serde(default)]
	pub content: Vec<Block>,
}

/// An `extension_ui_request`. The dialog methods are `select`, `confirm`,
/// `input` and `editor`. The others need no answer.
#[derive(Debug, Deserialize)]
pub struct DialogRequest {
	pub id: String,
	pub method: String,
	pub title: Option<String>,

	#[serde(default)]
	pub options: Vec<String>,

	/// The text under the title of a `confirm`.
	pub message: Option<String>,

	pub placeholder: Option<String>,

	/// The text that an `editor` starts with.
	pub prefill: Option<String>,
}

/// A model that Pi can use, from `get_state`, `get_available_models` and
/// `set_model`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
	pub id: String,
	pub provider: String,

	#[serde(default)]
	pub name: String,

	pub context_window: Option<u64>,

	/// Whether the model reasons, so that it has thinking levels beyond `off`.
	#[serde(default)]
	pub reasoning: bool,

	/// The value that Pi sends the provider for each thinking level. A level
	/// mapped to null is hidden, and `xhigh` and `max` exist only when mapped
	/// to a value.
	#[serde(default)]
	pub thinking_level_map: BTreeMap<String, Option<String>>,
}

/// Every thinking level of Pi, in its order.
const THINKING_LEVELS: [&str; 7] = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];

impl Model {
	/// The thinking levels that Pi offers for the model, worked out as Pi
	/// 1.8.0 does in `getSupportedThinkingLevels`: only `off` for a model that
	/// does not reason, and otherwise every level that the map does not hide,
	/// where `xhigh` and `max` need a value of their own.
	pub fn thinking_levels(&self) -> Vec<&'static str> {
		if !self.reasoning {
			return vec!["off"];
		}

		return THINKING_LEVELS
			.into_iter()
			.filter(|level| {
				let needs_a_value = matches!(*level, "xhigh" | "max");

				return self.thinking_level_map.get(*level).map_or(!needs_a_value, Option::is_some);
			})
			.collect();
	}

	/// The value of the model as a configuration choice. Model identifiers
	/// can hold slashes, so it is the provider and the identifier joined by one.
	pub fn choice_value(&self) -> String {
		return format!("{}/{}", self.provider, self.id);
	}
}

/// The data of `get_state`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
	pub model: Option<Model>,
	pub thinking_level: Option<String>,
	pub session_id: Option<String>,
	pub session_name: Option<String>,
}

/// The data of `get_available_models`.
#[derive(Debug, Deserialize)]
pub struct AvailableModels {
	pub models: Vec<Model>,
}

/// The data of `get_available_thinking_levels`.
#[derive(Debug, Deserialize)]
pub struct AvailableThinkingLevels {
	pub levels: Vec<String>,
}

/// The data of `get_commands`.
#[derive(Debug, Deserialize)]
pub struct AvailableCommands {
	pub commands: Vec<AvailableCommand>,
}

#[derive(Debug, Deserialize)]
pub struct AvailableCommand {
	pub name: String,
	pub description: Option<String>,
}

/// The data of a `prompt` response.
#[derive(Debug, Deserialize)]
pub struct PromptData {
	pub disposition: Option<String>,
}
