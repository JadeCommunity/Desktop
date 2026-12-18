//! How Claude Code's tools show up in the session model.

use jade_protocol::ToolCallCategory;
use serde_json::Value;

/// The tool through which Claude Code asks the person a question. The driver
/// shows it as a question, so it has no tool call.
pub const QUESTION_TOOL: &str = "AskUserQuestion";

/// The tool through which Claude Code loads the schemas of deferred tools,
/// such as its task tools, before it calls them. It does nothing that the
/// person asked for, so it has no tool call.
pub const TOOL_SEARCH_TOOL: &str = "ToolSearch";

/// The tool that writes a whole file.
pub const WRITE_TOOL: &str = "Write";

/// The tool that replaces a piece of a file.
pub const EDIT_TOOL: &str = "Edit";

/// The tool that replaces a todo list whole.
pub const TODO_TOOL: &str = "TodoWrite";

/// The tool that adds a task to the task list.
pub const TASK_CREATE_TOOL: &str = "TaskCreate";

/// The tool that changes a task of the task list.
pub const TASK_UPDATE_TOOL: &str = "TaskUpdate";

/// What a tool call is, for the person.
pub struct Description {
	pub title: String,
	pub category: ToolCallCategory,
	pub locations: Vec<String>,
}

/// Describes a call of the tool `name` with `input`.
pub fn describe(name: &str, input: &Value) -> Description {
	let text = |key: &str| return input.get(key).and_then(Value::as_str);

	let (title, category, location) = match name {
		"Bash" => {
			(text("description").or_else(|| return text("command")).map(str::to_owned), ToolCallCategory::Execute, None)
		}
		"Read" => {
			(text("file_path").map(|path| return format!("Read {path}")), ToolCallCategory::Read, text("file_path"))
		}
		WRITE_TOOL => {
			(text("file_path").map(|path| return format!("Write {path}")), ToolCallCategory::Edit, text("file_path"))
		}
		EDIT_TOOL => {
			(text("file_path").map(|path| return format!("Edit {path}")), ToolCallCategory::Edit, text("file_path"))
		}
		"NotebookEdit" => (
			text("notebook_path").map(|path| return format!("Edit {path}")),
			ToolCallCategory::Edit,
			text("notebook_path"),
		),
		"Glob" | "Grep" => {
			(text("pattern").map(|pattern| return format!("Search {pattern}")), ToolCallCategory::Search, text("path"))
		}
		"WebSearch" => (text("query").map(|query| return format!("Search {query}")), ToolCallCategory::Search, None),
		"WebFetch" => (text("url").map(|url| return format!("Fetch {url}")), ToolCallCategory::Fetch, None),
		TASK_CREATE_TOOL => {
			(text("subject").map(|subject| return format!("Add task {subject}")), ToolCallCategory::Think, None)
		}
		TASK_UPDATE_TOOL => {
			(text("taskId").map(|task| return task_update_title(task, text("status"))), ToolCallCategory::Think, None)
		}
		_ => (text("description").map(str::to_owned), ToolCallCategory::Other, None),
	};

	return Description {
		title: title.unwrap_or_else(|| return name.to_owned()),
		category,
		locations: location.map(str::to_owned).into_iter().collect(),
	};
}

fn task_update_title(task: &str, status: Option<&str>) -> String {
	return status.map_or_else(
		|| return format!("Update task #{task}"),
		|status| return format!("Mark task #{task} as {}", status.replace('_', " ")),
	);
}

/// What a permission request for the tool asks, for the person.
pub fn permission_title(name: &str, input: &Value) -> String {
	if name == "Bash"
		&& let Some(command) = input.get("command").and_then(Value::as_str)
	{
		return format!("Run {command}");
	}

	return describe(name, input).title;
}
