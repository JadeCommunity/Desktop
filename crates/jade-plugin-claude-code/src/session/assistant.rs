//! The frames that carry what the model says and what its tools did.

use super::PendingTool;
use super::Session;
use crate::action::Action;
use crate::frame::AssistantFrame;
use crate::frame::ContentItem;
use crate::frame::Delta;
use crate::frame::MessageUsage;
use crate::frame::StreamEvent;
use crate::frame::StreamEventFrame;
use crate::frame::ToolResult;
use crate::frame::UserFrame;
use crate::tool::EDIT_TOOL;
use crate::tool::QUESTION_TOOL;
use crate::tool::TOOL_SEARCH_TOOL;
use crate::tool::WRITE_TOOL;
use crate::tool::describe;
use jade_protocol::ContentBlock;
use jade_protocol::DiffIdentifier;
use jade_protocol::DiffUpdate;
use jade_protocol::MessageChunk;
use jade_protocol::MessageIdentifier;
use jade_protocol::MessageRole;
use jade_protocol::MessageUpdate;
use jade_protocol::PlanUpdate;
use jade_protocol::TextContent;
use jade_protocol::ToolCallIdentifier;
use jade_protocol::ToolCallStatus;
use jade_protocol::ToolCallUpdate;
use jade_protocol::Update;
use serde_json::Value;

/// The identifier of a message that Claude Code gave none.
const UNNAMED_MESSAGE: &str = "message";

impl Session {
	/// A block of an assistant message. Text and thinking replace the content
	/// of the message, and a tool call adds a tool call. The frames of a
	/// subagent are left out, because the model has no subagents yet.
	pub(super) fn on_assistant(&mut self, frame: AssistantFrame) -> Vec<Action> {
		if frame.parent_tool_use_id.is_some() {
			return Vec::new();
		}

		if frame.error.as_deref() == Some("authentication_failed") {
			return self.sign_in_required();
		}

		// A message that Claude Code made up, as the one about a missing sign-in, has no usage.
		if let Some(usage) = frame
			.message
			.usage
			.as_ref()
			.map(MessageUsage::context_tokens)
			.filter(|tokens| return *tokens > 0)
		{
			self.context_tokens = Some(usage);
		}

		let message = frame.message.id.unwrap_or_else(|| return UNNAMED_MESSAGE.to_owned());
		let mut changed = false;
		let mut tool_actions = Vec::new();

		for item in frame.message.content {
			match item {
				ContentItem::Text { text } => {
					changed = true;
					self.add_block(&message, ContentBlock::Text(TextContent::new(text)));
				}
				ContentItem::Thinking { thinking } if !thinking.is_empty() => {
					changed = true;
					self.add_block(&message, ContentBlock::Thinking(TextContent::new(thinking)));
				}
				ContentItem::ToolUse { id, name, input } => tool_actions.extend(self.on_tool_use(id, name, input)),
				ContentItem::Thinking { .. } | ContentItem::Other => {}
			}
		}

		let mut actions = Vec::new();

		if changed {
			actions.push(self.message_update(&message));
		}

		actions.extend(tool_actions);

		return actions;
	}

	/// A piece of a message that streams. It appends to the message, and the
	/// frame of the whole block that follows replaces what the pieces made.
	pub(super) fn on_stream_event(&mut self, frame: StreamEventFrame) -> Vec<Action> {
		if frame.parent_tool_use_id.is_some() {
			return Vec::new();
		}

		let content = match frame.event {
			StreamEvent::MessageStart { message } => {
				self.current_message = message.id;

				return Vec::new();
			}
			StreamEvent::ContentBlockDelta { delta: Delta::Text { text } } if !text.is_empty() => {
				ContentBlock::Text(TextContent::new(text))
			}
			StreamEvent::ContentBlockDelta { delta: Delta::Thinking { thinking } } if !thinking.is_empty() => {
				ContentBlock::Thinking(TextContent::new(thinking))
			}
			StreamEvent::ContentBlockDelta { .. } | StreamEvent::Other => return Vec::new(),
		};

		let Some(message) = &self.current_message else {
			return Vec::new();
		};

		return vec![Action::Emit(Update::SessionMessageChunk(MessageChunk {
			session: self.identifier.clone(),
			message: MessageIdentifier::new(message),
			role: MessageRole::Assistant,
			content,
		}))];
	}

	/// The results of tool calls.
	pub(super) fn on_user(&mut self, frame: &UserFrame) -> Vec<Action> {
		if frame.parent_tool_use_id.is_some() {
			return Vec::new();
		}

		let mut actions = Vec::new();

		for result in frame.tool_results() {
			actions.extend(self.on_tool_result(&result));
		}

		return actions;
	}

	fn on_tool_result(&mut self, result: &ToolResult) -> Vec<Action> {
		let Some(tool) = self.tools.remove(&result.tool_use_identifier) else {
			return Vec::new();
		};

		let refused = self.refused.remove(&result.tool_use_identifier);
		let content =
			(!result.text.is_empty()).then(|| return vec![ContentBlock::Text(TextContent::new(&result.text))]);

		let mut actions = vec![Action::Emit(Update::SessionToolCall(ToolCallUpdate {
			session: self.identifier.clone(),
			tool_call: ToolCallIdentifier::new(&result.tool_use_identifier),
			title: None,
			category: None,
			status: Some(final_status(refused, result.is_error)),
			content,
			locations: None,
		}))];

		if refused || result.is_error {
			return actions;
		}

		actions.extend(self.diff(&result.tool_use_identifier, &tool));

		if self.plan.apply(&tool.name, &tool.input, Some(&result.text)) {
			actions.push(self.plan_update());
		}

		return actions;
	}

	/// A call of a tool. Claude Code runs it at once, unless it asks for
	/// permission first.
	fn on_tool_use(&mut self, identifier: String, name: String, input: Value) -> Vec<Action> {
		if name == QUESTION_TOOL || name == TOOL_SEARCH_TOOL {
			return Vec::new();
		}

		let description = describe(&name, &input);

		let mut actions = vec![Action::Emit(Update::SessionToolCall(ToolCallUpdate {
			session: self.identifier.clone(),
			tool_call: ToolCallIdentifier::new(&identifier),
			title: Some(description.title),
			category: Some(description.category),
			status: Some(ToolCallStatus::Running),
			content: None,
			locations: Some(description.locations),
		}))];

		// The call of a todo list carries the whole list, and no result adds to it.
		if self.plan.apply(&name, &input, None) {
			actions.push(self.plan_update());
		}

		self.tools.insert(identifier, PendingTool { name, input });

		return actions;
	}

	/// The change that a tool made to a file.
	fn diff(&self, tool_use_identifier: &str, tool: &PendingTool) -> Option<Action> {
		let path = tool.input.get("file_path")?.as_str()?.to_owned();

		let (old_text, new_text) = match tool.name.as_str() {
			WRITE_TOOL => (None, text_of(&tool.input, "content")?),
			EDIT_TOOL => (Some(text_of(&tool.input, "old_string")?), text_of(&tool.input, "new_string")?),
			_ => return None,
		};

		return Some(Action::Emit(Update::SessionDiff(DiffUpdate {
			session: self.identifier.clone(),
			diff: DiffIdentifier::new(tool_use_identifier),
			tool_call: Some(ToolCallIdentifier::new(tool_use_identifier)),
			path,
			old_text,
			new_text,
		})));
	}

	fn plan_update(&self) -> Action {
		return Action::Emit(Update::SessionPlan(PlanUpdate {
			session: self.identifier.clone(),
			entries: self.plan.entries(),
		}));
	}

	fn add_block(&mut self, message: &str, block: ContentBlock) {
		self.messages.entry(message.to_owned()).or_default().push(block);
	}

	fn message_update(&self, message: &str) -> Action {
		return Action::Emit(Update::SessionMessage(MessageUpdate {
			session: self.identifier.clone(),
			message: MessageIdentifier::new(message),
			role: MessageRole::Assistant,
			content: self.messages.get(message).cloned(),
		}));
	}
}

/// How a tool call ended: the person refused it, it failed, or it finished.
const fn final_status(refused: bool, is_error: bool) -> ToolCallStatus {
	if refused {
		return ToolCallStatus::Cancelled;
	}

	if is_error {
		return ToolCallStatus::Failed;
	}

	return ToolCallStatus::Completed;
}

fn text_of(input: &Value, key: &str) -> Option<String> {
	return input.get(key)?.as_str().map(str::to_owned);
}
