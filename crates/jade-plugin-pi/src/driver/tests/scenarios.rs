//! Scenarios that no recording covers, with the lines written out.

use super::recording::emitted;
use super::recording::prompt;
use crate::driver::Action;
use crate::driver::Command;
use crate::driver::Driver;
use crate::driver::SessionStart;
use jade_protocol::ContentBlock;
use jade_protocol::ModelChoice;
use jade_protocol::StopReason;
use jade_protocol::Update;
use serde_json::Value;
use serde_json::json;

const SESSION: &str = "session-1";

fn started() -> Driver {
	let mut driver = Driver::default();

	driver.start(&SessionStart { session: SESSION, agent_session: None, run: 1, model: None });

	return driver;
}

fn output(driver: &mut Driver, record: &Value) -> Vec<Action> {
	return driver.on_output(SESSION, &record.to_string());
}

fn running() -> Driver {
	let mut driver = started();

	driver.on_command(SESSION, prompt("Do it."));

	return driver;
}

fn assistant_start(timestamp: i64) -> Value {
	return json!({ "type": "message_start", "message": { "role": "assistant", "content": [], "stopReason": "pending", "timestamp": timestamp } });
}

fn text_delta(delta: &str) -> Value {
	return json!({
		"type": "message_update",
		"assistantMessageEvent": { "type": "text_delta", "contentIndex": 0, "delta": delta },
	});
}

#[test]
fn new_session_starts_pi_in_rpc_mode() {
	let launch = Driver::default().start(&SessionStart { session: SESSION, agent_session: None, run: 1, model: None });

	assert_eq!(launch.arguments, ["--mode", "rpc"]);
}

#[test]
fn resumed_session_gives_pi_its_own_identifier_of_the_session() {
	let launch = Driver::default().start(&SessionStart {
		session: SESSION,
		agent_session: Some("01a2-b3"),
		run: 1,
		model: None,
	});

	assert_eq!(launch.arguments, ["--mode", "rpc", "--session", "01a2-b3"]);
}

#[test]
fn new_session_on_a_picked_model_starts_pi_with_its_provider_model_and_thinking_level() {
	let choice = ModelChoice { model: "example/anthropic/claude-haiku-5-5".to_owned(), effort: Some("low".to_owned()) };
	let start = SessionStart { session: SESSION, agent_session: None, run: 1, model: Some(&choice) };

	let launch = Driver::default().start(&start);

	assert_eq!(
		launch.arguments,
		["--mode", "rpc", "--provider", "example", "--model", "anthropic/claude-haiku-5-5", "--thinking", "low",]
	);
}

#[test]
fn new_session_on_a_model_without_a_provider_or_a_level_names_only_the_model() {
	let choice = ModelChoice { model: "local-model".to_owned(), effort: None };
	let start = SessionStart { session: SESSION, agent_session: None, run: 1, model: Some(&choice) };

	let launch = Driver::default().start(&start);

	assert_eq!(launch.arguments, ["--mode", "rpc", "--model", "local-model"]);
}

#[test]
fn line_that_is_not_json_gives_no_action() {
	let mut driver = started();

	assert_eq!(driver.on_output(SESSION, "Warning: something on the wrong stream"), []);
	assert_eq!(driver.on_output(SESSION, ""), []);
	assert_eq!(driver.on_output(SESSION, "[1, 2]"), []);
}

#[test]
fn record_of_an_unknown_kind_gives_no_action_and_the_lines_after_it_still_translate() {
	let mut driver = started();

	assert_eq!(output(&mut driver, &json!({ "type": "a_kind_from_the_future", "value": 1 })), []);
	assert_eq!(output(&mut driver, &json!({ "no": "type" })), []);

	output(&mut driver, &assistant_start(7));

	let actions = output(&mut driver, &text_delta("Hello"));

	assert!(matches!(actions.as_slice(), [action] if matches!(emitted(action), Some(Update::SessionMessageChunk(_)))));
}

#[test]
fn line_for_a_session_that_never_started_gives_no_action() {
	let mut driver = Driver::default();

	assert_eq!(driver.on_output("other", &text_delta("Hello").to_string()), []);
}

#[test]
fn process_that_exits_in_the_middle_of_a_turn_ends_it_as_the_agent_ending() {
	let mut driver = running();

	assert_eq!(driver.on_exit(SESSION), [Action::EndTurn(Some(StopReason::AgentExited))]);
}

#[test]
fn process_that_exits_between_turns_gives_no_action() {
	let mut driver = started();

	assert_eq!(driver.on_exit(SESSION), []);
}

#[test]
fn thinking_streams_as_thinking_blocks_of_the_same_message() {
	let mut driver = started();

	output(&mut driver, &assistant_start(9));

	let actions = output(
		&mut driver,
		&json!({
			"type": "message_update",
			"assistantMessageEvent": { "type": "thinking_delta", "contentIndex": 0, "delta": "Let me see" },
		}),
	);

	let [action] = actions.as_slice() else {
		panic!("one action: {actions:?}");
	};

	let Some(Update::SessionMessageChunk(chunk)) = emitted(action) else {
		panic!("one chunk: {actions:?}");
	};

	assert!(matches!(&chunk.content, ContentBlock::Thinking(text) if text.text == "Let me see"));
	assert_eq!(chunk.message.as_str(), "assistant-9");
}

#[test]
fn agent_end_that_will_retry_does_not_end_the_turn() {
	let mut driver = running();

	assert_eq!(output(&mut driver, &json!({ "type": "agent_end", "messages": [], "willRetry": true })), []);
	assert_eq!(
		output(&mut driver, &json!({ "type": "agent_settled", "aborted": false })),
		[Action::EndTurn(Some(StopReason::TurnEnded))]
	);
}

#[test]
fn turn_that_hit_the_output_limit_ends_with_that_stop_reason() {
	let mut driver = running();

	output(&mut driver, &assistant_start(3));
	output(
		&mut driver,
		&json!({ "type": "message_end", "message": { "role": "assistant", "content": [], "stopReason": "length", "timestamp": 3 } }),
	);

	assert_eq!(
		output(&mut driver, &json!({ "type": "agent_settled", "aborted": false })),
		[Action::EndTurn(Some(StopReason::LimitReached))]
	);
}

#[test]
fn settling_when_no_turn_runs_ends_nothing() {
	let mut driver = started();

	assert_eq!(output(&mut driver, &json!({ "type": "agent_settled", "aborted": false })), []);
}

#[test]
fn prompt_that_pi_rejects_shows_its_error_and_ends_the_turn() {
	let mut driver = running();

	let actions = output(
		&mut driver,
		&json!({ "id": "jade-5", "type": "response", "command": "prompt", "success": false, "error": "Agent is already processing." }),
	);

	assert!(matches!(
		actions.as_slice(),
		[first, Action::EndTurn(Some(StopReason::Refused))] if matches!(emitted(first), Some(Update::SessionMessage(_)))
	));
}

#[test]
fn prompt_with_no_text_ends_the_turn_without_writing_to_pi() {
	let mut driver = started();

	let actions = driver.on_command(SESSION, Command::Prompt("[]".to_owned()));

	assert!(matches!(actions.as_slice(), [Action::Emit(_), Action::EndTurn(Some(StopReason::Refused))]));
}

#[test]
fn cancel_also_cancels_the_dialogs_that_wait() {
	let mut driver = running();

	output(
		&mut driver,
		&json!({ "type": "extension_ui_request", "id": "dialog-1", "method": "confirm", "title": "Sure?" }),
	);

	let actions = driver.on_command(SESSION, Command::Cancel);

	let writes: Vec<Value> = actions
		.iter()
		.filter_map(|action| {
			return match action {
				Action::Write(bytes) => Some(super::recording::written(bytes)),
				_ => None,
			};
		})
		.collect();

	assert_eq!(writes.len(), 2);
	assert_eq!(writes[0], json!({ "type": "extension_ui_response", "id": "dialog-1", "cancelled": true }));
	assert_eq!(writes[1]["type"], "abort");
}

#[test]
fn answer_to_a_question_that_nobody_asked_gives_no_action() {
	let mut driver = started();

	let command = Command::AnswerQuestion {
		question: "unknown".to_owned(),
		answer: json!({ "type": "confirmation", "confirmed": true }).to_string(),
	};

	assert_eq!(driver.on_command(SESSION, command), []);
}

#[test]
fn name_of_the_session_becomes_its_title() {
	let mut driver = started();

	let actions = output(&mut driver, &json!({ "type": "session_info_changed", "name": "Fix the build" }));

	let [action] = actions.as_slice() else {
		panic!("one action: {actions:?}");
	};

	let Some(Update::SessionDetails(details)) = emitted(action) else {
		panic!("one update: {actions:?}");
	};

	assert_eq!(details.title.as_deref(), Some("Fix the build"));
}

#[test]
fn notifications_and_widgets_of_an_extension_give_no_action() {
	let mut driver = started();

	for method in ["notify", "setStatus", "setWidget", "setTitle", "set_editor_text"] {
		let request = json!({ "type": "extension_ui_request", "id": "x", "method": method, "message": "m" });

		assert_eq!(output(&mut driver, &request), [], "{method}");
	}
}
