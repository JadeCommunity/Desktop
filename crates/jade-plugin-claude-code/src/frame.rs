//! The frames that Claude Code prints in stream-json, as far as the driver
//! reads them. A frame of a kind the driver does not know, and a member it does
//! not read, are left out.

use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// One line of Claude Code's standard output.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Frame {
	System(SystemFrame),
	Assistant(AssistantFrame),
	User(UserFrame),
	StreamEvent(StreamEventFrame),
	Result(ResultFrame),
	ControlRequest(ControlRequestFrame),
	ControlResponse(ControlResponseFrame),
	#[serde(other)]
	Unknown,
}

impl Frame {
	/// Reads a line. A line that is not JSON, or whose members have the wrong
	/// type, gives nothing.
	pub fn parse(line: &str) -> Option<Self> {
		return serde_json::from_str(line).ok();
	}
}

/// A frame about the session: its start, its status, its title.
#[derive(Debug, Deserialize)]
pub struct SystemFrame {
	pub subtype: String,
	pub session_id: Option<String>,
	pub model: Option<String>,
	#[serde(rename = "permissionMode")]
	pub permission_mode: Option<String>,
	pub title: Option<String>,
}

/// A message of the model, one block at a time.
#[derive(Debug, Deserialize)]
pub struct AssistantFrame {
	pub message: AssistantMessage,
	pub parent_tool_use_id: Option<String>,
	pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AssistantMessage {
	pub id: Option<String>,
	#[serde(default)]
	pub content: Vec<ContentItem>,
	pub usage: Option<MessageUsage>,
}

/// A block of an assistant message.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ContentItem {
	Text {
		text: String,
	},
	Thinking {
		#[serde(default)]
		thinking: String,
	},
	ToolUse {
		id: String,
		name: String,
		#[serde(default)]
		input: Value,
	},
	#[serde(other)]
	Other,
}

/// The tokens of one request to the model.
#[derive(Debug, Deserialize)]
pub struct MessageUsage {
	#[serde(rename = "input_tokens")]
	input: Option<u64>,
	#[serde(rename = "cache_creation_input_tokens")]
	cache_creation: Option<u64>,
	#[serde(rename = "cache_read_input_tokens")]
	cache_read: Option<u64>,
	#[serde(rename = "output_tokens")]
	output: Option<u64>,
}

impl MessageUsage {
	/// The tokens that the context holds after this request.
	pub fn context_tokens(&self) -> u64 {
		return [self.input, self.cache_creation, self.cache_read, self.output]
			.into_iter()
			.flatten()
			.sum();
	}
}

/// A frame that carries what the person's side of the conversation holds: the
/// results of tools.
#[derive(Debug, Deserialize)]
pub struct UserFrame {
	pub message: UserMessage,
	pub parent_tool_use_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UserMessage {
	/// A text, or a list of blocks.
	#[serde(default)]
	pub content: Value,
}

/// The result of a tool call.
#[derive(Debug, PartialEq, Eq)]
pub struct ToolResult {
	pub tool_use_identifier: String,
	pub text: String,
	pub is_error: bool,
}

impl UserFrame {
	/// The results of tool calls that the frame carries.
	pub fn tool_results(&self) -> Vec<ToolResult> {
		let Some(blocks) = self.message.content.as_array() else {
			return Vec::new();
		};

		return blocks
			.iter()
			.filter(|block| return block.get("type").and_then(Value::as_str) == Some("tool_result"))
			.filter_map(|block| {
				let tool_use_identifier = block.get("tool_use_id")?.as_str()?.to_owned();
				let is_error = block.get("is_error").and_then(Value::as_bool).unwrap_or(false);

				return Some(ToolResult { tool_use_identifier, text: result_text(block.get("content")), is_error });
			})
			.collect();
	}
}

/// The text of the content of a tool result, which is a text or a list of
/// blocks.
fn result_text(content: Option<&Value>) -> String {
	return match content {
		Some(Value::String(text)) => text.clone(),
		Some(Value::Array(blocks)) => blocks
			.iter()
			.filter_map(|block| return block.get("text").and_then(Value::as_str))
			.collect::<Vec<_>>()
			.join("\n"),
		_ => String::new(),
	};
}

/// A piece of a message that is still streaming.
#[derive(Debug, Deserialize)]
pub struct StreamEventFrame {
	pub event: StreamEvent,
	pub parent_tool_use_id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StreamEvent {
	MessageStart {
		message: StreamMessage,
	},
	ContentBlockDelta {
		delta: Delta,
	},
	#[serde(other)]
	Other,
}

#[derive(Debug, Deserialize)]
pub struct StreamMessage {
	pub id: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Delta {
	#[serde(rename = "text_delta")]
	Text { text: String },
	#[serde(rename = "thinking_delta")]
	Thinking {
		#[serde(default)]
		thinking: String,
	},
	#[serde(other)]
	Other,
}

/// The end of a turn.
#[derive(Debug, Deserialize)]
pub struct ResultFrame {
	pub subtype: Option<String>,
	#[serde(default)]
	pub is_error: bool,
	pub stop_reason: Option<String>,
	pub terminal_reason: Option<String>,
	pub total_cost_usd: Option<f64>,
	#[serde(default, rename = "modelUsage")]
	pub model_usage: BTreeMap<String, ModelUsage>,
}

#[derive(Debug, Deserialize)]
pub struct ModelUsage {
	#[serde(rename = "contextWindow")]
	pub context_window: Option<u64>,
}

/// A request of Claude Code to the client.
#[derive(Debug, Deserialize)]
pub struct ControlRequestFrame {
	pub request_id: String,
	pub request: ControlRequest,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "subtype", rename_all = "snake_case")]
pub enum ControlRequest {
	/// Claude Code asks whether it may use a tool.
	CanUseTool {
		tool_name: String,
		#[serde(default)]
		input: Value,
		tool_use_id: Option<String>,
	},
	#[serde(other)]
	Other,
}

/// The answer of Claude Code to a request of the driver.
#[derive(Debug, Deserialize)]
pub struct ControlResponseFrame {
	pub response: ControlResponse,
}

#[derive(Debug, Deserialize)]
pub struct ControlResponse {
	pub subtype: String,
	pub request_id: String,
	#[serde(default)]
	pub response: Value,
}
