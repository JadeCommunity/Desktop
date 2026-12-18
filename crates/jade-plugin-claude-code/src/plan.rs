//! The plan of a session, which Claude Code keeps as a todo list or as tasks.

use crate::tool::TASK_CREATE_TOOL;
use crate::tool::TASK_UPDATE_TOOL;
use crate::tool::TODO_TOOL;
use jade_protocol::PlanEntry;
use jade_protocol::PlanEntryIdentifier;
use jade_protocol::PlanEntryPriority;
use jade_protocol::PlanEntryStatus;
use serde_json::Value;

struct Task {
	/// Claude Code's number for the task, or nothing for an entry of a todo list.
	identifier: Option<PlanEntryIdentifier>,

	content: String,
	status: PlanEntryStatus,
}

/// The tasks of the session, in the order Claude Code made them.
#[derive(Default)]
pub struct Plan {
	tasks: Vec<Task>,
}

impl Plan {
	/// The plan that the host stored for a session that starts again, so that
	/// Claude Code's changes of the tasks it made before apply (D-0098). An
	/// entry stored before entries had identifiers gets its position plus one,
	/// which is Claude Code's number for it unless a task was deleted.
	pub fn restore(entries: Vec<PlanEntry>) -> Self {
		let tasks = entries
			.into_iter()
			.enumerate()
			.map(|(index, entry)| {
				let identifier = entry
					.identifier
					.unwrap_or_else(|| return PlanEntryIdentifier::new((index + 1).to_string()));

				return Task { identifier: Some(identifier), content: entry.content, status: entry.status };
			})
			.collect();

		return Self { tasks };
	}

	/// Applies a call of a tool that changes the plan. Returns whether the
	/// plan changed.
	///
	/// `result` is nothing when the tool was just called, and the text of its
	/// result once it finished. A todo list is complete in the call. A task
	/// counts once its tool returned, because the result names the identifier
	/// that Claude Code gave it.
	pub fn apply(&mut self, tool: &str, input: &Value, result: Option<&str>) -> bool {
		return match (tool, result) {
			(TODO_TOOL, None) => self.replace(input),
			(TASK_CREATE_TOOL, Some(result)) => self.create(input, result),
			(TASK_UPDATE_TOOL, Some(_)) => self.update(input),
			_ => false,
		};
	}

	/// The entries of the plan, in order.
	pub fn entries(&self) -> Vec<PlanEntry> {
		return self
			.tasks
			.iter()
			.map(|task| {
				return PlanEntry {
					identifier: task.identifier.clone(),
					content: task.content.clone(),
					priority: PlanEntryPriority::Medium,
					status: task.status.clone(),
				};
			})
			.collect();
	}

	/// The call of `TodoWrite` carries the whole list.
	fn replace(&mut self, input: &Value) -> bool {
		let Some(todos) = input.get("todos").and_then(Value::as_array) else {
			return false;
		};

		self.tasks = todos
			.iter()
			.filter_map(|todo| {
				let content = todo.get("content")?.as_str()?.to_owned();
				let status = todo
					.get("status")
					.and_then(Value::as_str)
					.map_or(PlanEntryStatus::Pending, status_of);

				return Some(Task { identifier: None, content, status });
			})
			.collect();

		return true;
	}

	fn create(&mut self, input: &Value, result: &str) -> bool {
		let Some(subject) = input.get("subject").and_then(Value::as_str) else {
			return false;
		};

		// The result reads `Task #1 created successfully: ...`.
		let identifier = result
			.split_once('#')
			.map(|(_, rest)| return rest.chars().take_while(char::is_ascii_digit).collect::<String>())
			.filter(|digits| return !digits.is_empty())
			.unwrap_or_else(|| return (self.tasks.len() + 1).to_string());

		self.tasks.push(Task {
			identifier: Some(PlanEntryIdentifier::new(identifier)),
			content: subject.to_owned(),
			status: PlanEntryStatus::Pending,
		});

		return true;
	}

	fn update(&mut self, input: &Value) -> bool {
		let Some(identifier) = input.get("taskId").and_then(Value::as_str) else {
			return false;
		};

		let Some(position) = self
			.tasks
			.iter()
			.position(|task| return task.identifier.as_ref().map(PlanEntryIdentifier::as_str) == Some(identifier))
		else {
			return false;
		};

		let status = input.get("status").and_then(Value::as_str);

		if status == Some("deleted") {
			self.tasks.remove(position);

			return true;
		}

		let task = &mut self.tasks[position];

		if let Some(subject) = input.get("subject").and_then(Value::as_str) {
			subject.clone_into(&mut task.content);
		}

		if let Some(status) = status {
			task.status = status_of(status);
		}

		return true;
	}
}

fn status_of(status: &str) -> PlanEntryStatus {
	return match status {
		"in_progress" => PlanEntryStatus::Running,
		"completed" => PlanEntryStatus::Completed,
		_ => PlanEntryStatus::Pending,
	};
}
