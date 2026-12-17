use super::action::Action;
use super::record::Block;
use super::record::ToolCall;
use super::record::ToolExecution;
use super::session::Session;
use jade_protocol::ContentBlock;
use jade_protocol::DiffIdentifier;
use jade_protocol::DiffUpdate;
use jade_protocol::TextContent;
use jade_protocol::ToolCallCategory;
use jade_protocol::ToolCallIdentifier;
use jade_protocol::ToolCallStatus;
use jade_protocol::ToolCallUpdate;
use jade_protocol::Update;
use serde_json::Value;

/// What the driver keeps of a tool call between the records of its life: the
/// arguments, once they are complete.
#[derive(Debug)]
pub struct ToolCallRecord {
	arguments: Value,
}

impl Session {
	/// The model started a tool call. Its arguments are still streaming, so
	/// the title is the name of the tool.
	pub(super) fn on_tool_call_start(&mut self, identifier: String, name: &str) -> Vec<Action> {
		let update = self.tool_call_update(&identifier, |update| {
			update.title = Some(name.to_owned());
			update.category = Some(category(name));
			update.status = Some(ToolCallStatus::Pending);
		});

		self.tool_calls.insert(identifier, ToolCallRecord { arguments: Value::Null });

		return vec![update];
	}

	/// The model finished writing a tool call, so its arguments are complete.
	pub(super) fn on_tool_call_end(&mut self, call: ToolCall) -> Vec<Action> {
		let update = self.describe_tool_call(&call.id, &call.name, &call.arguments);

		self.tool_calls.insert(call.id, ToolCallRecord { arguments: call.arguments });

		return vec![update];
	}

	/// Pi runs the tool.
	pub(super) fn on_tool_execution_start(&mut self, execution: &ToolExecution) -> Vec<Action> {
		let identifier = &execution.tool_call_id;

		// Pi announces a tool call before it runs it, but nothing needs that to hold.
		if !self.tool_calls.contains_key(identifier) {
			let describe = self.describe_tool_call(identifier, &execution.tool_name, &execution.arguments);

			self.tool_calls
				.insert(identifier.clone(), ToolCallRecord { arguments: execution.arguments.clone() });

			return vec![describe, self.status_update(identifier, ToolCallStatus::Running, None)];
		}

		return vec![self.status_update(identifier, ToolCallStatus::Running, None)];
	}

	/// The tool reported a partial result, such as the output of a command so far.
	pub(super) fn on_tool_execution_update(&self, execution: &ToolExecution) -> Vec<Action> {
		let Some(partial) = &execution.partial_result else {
			return Vec::new();
		};

		return vec![self.status_update(
			&execution.tool_call_id,
			ToolCallStatus::Running,
			Some(text_blocks(&partial.content)),
		)];
	}

	/// The tool finished. A file that an edit or a write changed becomes a diff.
	pub(super) fn on_tool_execution_end(&mut self, execution: &ToolExecution) -> Vec<Action> {
		let identifier = &execution.tool_call_id;

		let status = finished(execution.is_error);
		let content = execution.result.as_ref().map(|result| return text_blocks(&result.content));

		let mut actions = vec![self.status_update(identifier, status, content)];

		let record = self.tool_calls.remove(identifier);

		if !execution.is_error {
			let arguments = record.as_ref().map_or(&execution.arguments, |record| return &record.arguments);

			actions.extend(self.diffs(identifier, &execution.tool_name, arguments));
		}

		return actions;
	}

	fn describe_tool_call(&self, identifier: &str, name: &str, arguments: &Value) -> Action {
		return self.tool_call_update(identifier, |update| {
			update.title = Some(title(name, arguments));
			update.category = Some(category(name));
			update.locations = Some(locations(arguments));
		});
	}

	fn status_update(&self, identifier: &str, status: ToolCallStatus, content: Option<Vec<ContentBlock>>) -> Action {
		return self.tool_call_update(identifier, |update| {
			update.status = Some(status);
			update.content = content;
		});
	}

	fn tool_call_update(&self, identifier: &str, change: impl FnOnce(&mut ToolCallUpdate)) -> Action {
		let mut update = ToolCallUpdate {
			session: self.identifier.clone(),
			tool_call: ToolCallIdentifier::new(identifier),
			title: None,
			category: None,
			status: None,
			content: None,
			locations: None,
		};

		change(&mut update);

		return Action::emit(Update::SessionToolCall(update));
	}

	/// The diffs of a tool call that changed files. Pi's `edit` replaces
	/// blocks of text, so each block is a diff with the text it replaced and
	/// the text it wrote. Its `write` replaces a file whole, and Pi does not say
	/// what the file held.
	fn diffs(&self, identifier: &str, name: &str, arguments: &Value) -> Vec<Action> {
		let Some(path) = arguments.get("path").and_then(Value::as_str) else {
			return Vec::new();
		};

		let changes: Vec<(Option<String>, String)> = match name {
			"edit" => edit_blocks(arguments),
			"write" => arguments
				.get("content")
				.and_then(Value::as_str)
				.map(|content| return (None, content.to_owned()))
				.into_iter()
				.collect(),
			_ => Vec::new(),
		};

		return changes
			.into_iter()
			.enumerate()
			.map(|(index, (old_text, new_text))| {
				return Action::emit(Update::SessionDiff(DiffUpdate {
					session: self.identifier.clone(),
					diff: DiffIdentifier::new(format!("{identifier}:{index}")),
					tool_call: Some(ToolCallIdentifier::new(identifier)),
					path: path.to_owned(),
					old_text,
					new_text,
				}));
			})
			.collect();
	}
}

/// The blocks of an `edit`: the list in `edits`, or the one block that older
/// versions of the tool took in its arguments.
fn edit_blocks(arguments: &Value) -> Vec<(Option<String>, String)> {
	let block = |value: &Value| -> Option<(Option<String>, String)> {
		let old_text = value.get("oldText")?.as_str()?;
		let new_text = value.get("newText")?.as_str()?;

		return Some((Some(old_text.to_owned()), new_text.to_owned()));
	};

	return arguments.get("edits").and_then(Value::as_array).map_or_else(
		|| return block(arguments).into_iter().collect(),
		|edits| return edits.iter().filter_map(block).collect(),
	);
}

const fn finished(is_error: bool) -> ToolCallStatus {
	if is_error {
		return ToolCallStatus::Failed;
	}

	return ToolCallStatus::Completed;
}

fn text_blocks(blocks: &[Block]) -> Vec<ContentBlock> {
	return blocks
		.iter()
		.filter_map(|block| {
			return match block {
				Block::Text { text } => Some(ContentBlock::Text(TextContent::new(text.as_str()))),
				Block::Thinking { .. } | Block::Other => None,
			};
		})
		.collect();
}

fn category(name: &str) -> ToolCallCategory {
	return match name {
		"read" => ToolCallCategory::Read,
		"edit" | "write" => ToolCallCategory::Edit,
		"bash" => ToolCallCategory::Execute,
		"grep" | "find" | "ls" => ToolCallCategory::Search,
		_ => ToolCallCategory::Other,
	};
}

/// A short description of a tool call for the person. A tool that this
/// function does not know keeps its name.
fn title(name: &str, arguments: &Value) -> String {
	let text = |key: &str| return arguments.get(key).and_then(Value::as_str);

	let (verb, subject) = match name {
		"read" => ("Read", text("path")),
		"edit" => ("Edit", text("path")),
		"write" => ("Write", text("path")),
		"bash" => ("Run", text("command").and_then(|command| return command.lines().next())),
		"grep" => ("Search for", text("pattern")),
		"find" => ("Find", text("pattern")),
		"ls" => ("List", text("path").or(Some("."))),
		_ => return name.to_owned(),
	};

	return subject.map_or_else(|| return name.to_owned(), |subject| return format!("{verb} {subject}"));
}

/// The files that a tool call reads or changes, as far as its arguments say.
fn locations(arguments: &Value) -> Vec<String> {
	return arguments
		.get("path")
		.and_then(Value::as_str)
		.map(str::to_owned)
		.into_iter()
		.collect();
}
