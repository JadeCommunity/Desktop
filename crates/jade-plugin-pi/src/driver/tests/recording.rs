//! Reading the recordings in `recordings/` and replaying them through the
//! driver.
//!
//! A recording is a JSON Lines file. Each line is one step, and the member that
//! names the step comes first:
//!
//! - `start` starts the session, with the member `session`, `agentSession` and
//!   `run`, and `model` for the `ModelChoice` of a new session. Its `expect`
//!   is the launch: `arguments` and `actions`.
//! - `output` is a line that Pi printed. A JSON object stands for the line that
//!   holds it, and a string is a line that is not JSON.
//! - `command` is what the person asked: `{"prompt": text}`, `"cancel"`,
//!   `{"answerQuestion": {question, answer}}` or
//!   `{"changeConfiguration": {option, value}}`.
//! - `exit` tells the driver that Pi's process ended.
//! - `input` is a line that the driver wrote to Pi, and that Pi accepted when
//!   the session was recorded. It has no `expect`.
//!
//! The `expect` of the other steps lists the actions that the driver returns,
//! as `{"emit": update}`, `{"write": command}`, `{"askQuestion": question}`,
//! `{"endTurn": reason}` and `"stop"`. Set `JADE_BLESS_RECORDINGS` to write the
//! `expect` members from what the driver returns now. Read the result before
//! you commit it, since a driver that is wrong blesses its own mistakes.

use crate::driver::Action;
use crate::driver::Command;
use crate::driver::Driver;
use crate::driver::SessionStart;
use jade_protocol::ModelChoice;
use jade_protocol::PromptContent;
use jade_protocol::TextContent;
use jade_protocol::Update;
use serde_json::Value;
use serde_json::json;
use std::fs;
use std::path::PathBuf;

/// What the driver returned for one step.
pub enum Outcome {
	Launch { arguments: Vec<String>, actions: Vec<Action> },
	Actions(Vec<Action>),
	Input(Value),
}

/// One line of a recording, and what the driver returned for it.
pub struct Step {
	text: String,
	pub outcome: Outcome,
	expected: Option<Value>,
}

impl Step {
	/// The actions of the step, or none for a step that has no actions.
	pub fn actions(&self) -> &[Action] {
		return match &self.outcome {
			Outcome::Launch { actions, .. } | Outcome::Actions(actions) => actions,
			Outcome::Input(_) => &[],
		};
	}

	/// What the person asked, for a `command` step.
	pub fn command(&self) -> Option<Value> {
		let step: Value = serde_json::from_str(&self.text).ok()?;

		return step.get("command").cloned();
	}

	/// The type of the record that Pi printed, for an `output` step.
	pub fn record_type(&self) -> Option<String> {
		let step: Value = serde_json::from_str(&self.text).ok()?;

		return step.get("output")?.get("type")?.as_str().map(str::to_owned);
	}

	fn actual(&self) -> Option<Value> {
		return match &self.outcome {
			Outcome::Launch { arguments, actions } => {
				Some(json!({ "arguments": arguments, "actions": actions.iter().map(describe).collect::<Vec<_>>() }))
			}
			Outcome::Actions(actions) => Some(Value::Array(actions.iter().map(describe).collect())),
			Outcome::Input(_) => None,
		};
	}
}

/// A recording that went through the driver.
pub struct Replay {
	path: PathBuf,
	pub steps: Vec<Step>,
}

impl Replay {
	/// The actions of every step, in order.
	pub fn actions(&self) -> impl Iterator<Item = &Action> {
		return self.steps.iter().flat_map(|step| return step.actions());
	}

	/// The commands that the driver wrote to Pi, in order, as JSON.
	pub fn writes(&self) -> Vec<Value> {
		return self
			.actions()
			.filter_map(|action| {
				return match action {
					Action::Write(bytes) => Some(written(bytes)),
					_ => None,
				};
			})
			.collect();
	}

	/// The lines that were written to Pi when the session was recorded.
	pub fn recorded_inputs(&self) -> Vec<Value> {
		return self
			.steps
			.iter()
			.filter_map(|step| {
				return match &step.outcome {
					Outcome::Input(value) => Some(value.clone()),
					_ => None,
				};
			})
			.collect();
	}

	/// Checks the `expect` of every step, or writes them when
	/// `JADE_BLESS_RECORDINGS` is set.
	pub fn verify(&self) {
		if std::env::var_os("JADE_BLESS_RECORDINGS").is_some() {
			self.bless();

			return;
		}

		for (index, step) in self.steps.iter().enumerate() {
			assert_eq!(
				step.actual(),
				step.expected,
				"{}, line {}: the driver returned something else than the recording expects",
				self.path.display(),
				index + 1
			);
		}
	}

	fn bless(&self) {
		let mut text = String::new();

		for step in &self.steps {
			let line = step
				.text
				.rfind(",\"expect\":")
				.map_or(step.text.as_str(), |position| return &step.text[..position]);

			let line = line.strip_suffix('}').unwrap_or(line);

			text.push_str(line);

			if let Some(actual) = step.actual() {
				text.push_str(",\"expect\":");
				text.push_str(&serde_json::to_string(&actual).expect("a JSON value encodes"));
			}

			text.push_str("}\n");
		}

		fs::write(&self.path, text).expect("the recording can be written");
	}
}

/// Plays the recording `name` through a new driver.
pub fn replay(name: &str) -> Replay {
	let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("recordings")
		.join(format!("{name}.jsonl"));

	let text = fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));

	let mut driver = Driver::default();
	let mut session = String::new();
	let mut steps = Vec::new();

	for line in text.lines() {
		let record: Value = serde_json::from_str(line).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
		let expected = record.get("expect").cloned();

		let outcome = play(&mut driver, &mut session, &record)
			.unwrap_or_else(|| panic!("{}: a step that this reader does not know: {line}", path.display()));

		steps.push(Step { text: line.to_owned(), outcome, expected });
	}

	return Replay { path, steps };
}

/// Plays one step of a recording. Nothing comes back for a step that this
/// reader does not know.
fn play(driver: &mut Driver, session: &mut String, record: &Value) -> Option<Outcome> {
	if let Some(start) = record.get("start") {
		start["session"].as_str().expect("a session").clone_into(session);

		let model: Option<ModelChoice> = start
			.get("model")
			.map(|model| return serde_json::from_value(model.clone()).expect("a model"));

		let launch = driver.start(&SessionStart {
			session,
			agent_session: start["agentSession"].as_str(),
			run: start["run"].as_u64().expect("a run"),
			model: model.as_ref(),
		});

		return Some(Outcome::Launch { arguments: launch.arguments, actions: launch.actions });
	}

	if let Some(output) = record.get("output") {
		let line = output.as_str().map_or_else(|| return output.to_string(), str::to_owned);

		return Some(Outcome::Actions(driver.on_output(session, &line)));
	}

	if let Some(command) = record.get("command") {
		return Some(Outcome::Actions(driver.on_command(session, command_of(command))));
	}

	if record.get("exit").is_some() {
		return Some(Outcome::Actions(driver.on_exit(session)));
	}

	return record.get("input").map(|input| return Outcome::Input(input.clone()));
}

/// The command that a `command` step describes.
pub fn command_of(command: &Value) -> Command {
	if command == "cancel" {
		return Command::Cancel;
	}

	if let Some(text) = command.get("prompt").and_then(Value::as_str) {
		return prompt(text);
	}

	if let Some(answer) = command.get("answerQuestion") {
		return Command::AnswerQuestion {
			question: answer["question"].as_str().expect("a question").to_owned(),
			answer: answer["answer"].to_string(),
		};
	}

	if let Some(change) = command.get("changeConfiguration") {
		return Command::ChangeConfiguration {
			option: change["option"].as_str().expect("an option").to_owned(),
			value: change["value"].to_string(),
		};
	}

	panic!("a command that this reader does not know: {command}");
}

/// A prompt of one block of text, as the host sends it.
pub fn prompt(text: &str) -> Command {
	let content = vec![PromptContent::Text(TextContent::new(text))];

	return Command::Prompt(serde_json::to_string(&content).expect("a prompt encodes"));
}

/// The update that an action publishes, if it publishes one.
pub fn emitted(action: &Action) -> Option<&Update> {
	return match action {
		Action::Emit(update) => Some(update),
		_ => None,
	};
}

/// What an action looks like in a recording.
pub fn describe(action: &Action) -> Value {
	return match action {
		Action::Emit(update) => json!({ "emit": update }),
		Action::Write(bytes) => json!({ "write": written(bytes) }),
		Action::AskQuestion(question) => json!({ "askQuestion": question }),
		Action::EndTurn(reason) => json!({ "endTurn": reason }),
		Action::SignInRequired(hint) => json!({ "signInRequired": hint }),
		Action::Stop => json!("stop"),
	};
}

/// The command in the bytes that the driver wrote. A line ends with a line feed.
pub fn written(bytes: &[u8]) -> Value {
	let line = bytes.strip_suffix(b"\n").expect("a written line ends with a line feed");

	return serde_json::from_slice(line).expect("the driver writes JSON");
}
