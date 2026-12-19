//! The listing of the models of Pi (T-0078), with the thinking level that
//! each one starts on (T-0088), replayed from `recordings/models.jsonl`.
//!
//! The first step, `{"listing": {}}`, expects the `arguments` and the `input`
//! that the driver gives the host for the run. Each later step is an `output`
//! that Pi printed, and expects the models that the driver reads from it, or
//! null for none. One reading reads the steps in order, as in a run. Set
//! `JADE_BLESS_RECORDINGS` to write the `expect` members again, and read the
//! diff.

use crate::driver::Reading;
use crate::driver::listing;
use jade_protocol::AgentModel;
use serde_json::Value;
use serde_json::json;
use std::fs;
use std::path::PathBuf;

fn path() -> PathBuf {
	return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("recordings/models.jsonl");
}

fn steps() -> Vec<Value> {
	return fs::read_to_string(path())
		.expect("the recording exists")
		.lines()
		.filter(|line| return !line.trim().is_empty())
		.map(|line| return serde_json::from_str(line).expect("a step is JSON"))
		.collect();
}

/// What the driver gives for `step`, with `reading` for an output.
fn actual(step: &Value, reading: &mut Reading) -> Value {
	if step.get("listing").is_some() {
		let listing = listing();

		return json!({ "arguments": listing.arguments, "input": listing.input });
	}

	let output = step.get("output").expect("a step with an output").to_string();

	return json!(reading.read(&output));
}

/// The models that the driver reads from the outputs of the recording, read
/// in order.
fn recorded_models() -> Vec<AgentModel> {
	let mut reading = Reading::default();
	let mut listed = None;

	for output in steps().iter().filter_map(|step| return step.get("output")) {
		listed = reading.read(&output.to_string()).or(listed);
	}

	return listed.expect("the answer holds the models");
}

/// Pi's answer to `get_state`, on a model that does or does not reason, at
/// `level`.
fn state(reasoning: bool, level: &str) -> String {
	let model = json!({ "id": "large", "provider": "local", "reasoning": reasoning });

	return json!({ "type": "response", "command": "get_state", "success": true, "data": { "model": model, "thinkingLevel": level } })
		.to_string();
}

/// Pi's answer to `get_available_models`, with `models`.
fn available(models: &Value) -> String {
	return json!({ "type": "response", "command": "get_available_models", "success": true, "data": { "models": models } })
		.to_string();
}

/// The default efforts of the models that a reading of `lines` gives.
fn default_efforts(lines: &[String]) -> Vec<Option<String>> {
	let mut reading = Reading::default();
	let mut listed = None;

	for line in lines {
		listed = reading.read(line).or(listed);
	}

	return listed
		.expect("the answer holds the models")
		.into_iter()
		.map(|model| return model.default_effort)
		.collect();
}

/// The efforts of the one model that a `get_available_models` answer holds.
fn efforts_of(model: &Value) -> Vec<String> {
	let listed = Reading::default()
		.read(&available(&json!([model])))
		.expect("the answer holds the models");

	return listed[0].efforts.iter().map(|effort| return effort.value.clone()).collect();
}

#[test]
fn models_of_the_recording_are_the_ones_that_the_driver_reads() {
	let mut steps = steps();
	let mut reading = Reading::default();

	if std::env::var_os("JADE_BLESS_RECORDINGS").is_some() {
		let mut lines = Vec::with_capacity(steps.len() + 1);

		for step in &mut steps {
			step["expect"] = actual(step, &mut reading);
			lines.push(step.to_string());
		}

		lines.push(String::new());
		fs::write(path(), lines.join("\n")).expect("the recording can be written");

		return;
	}

	for (index, step) in steps.iter().enumerate() {
		assert_eq!(step.get("expect"), Some(&actual(step, &mut reading)), "step {}", index + 1);
	}
}

#[test]
fn models_of_the_recording_have_the_values_of_the_model_option_and_seven_thinking_levels() {
	let listed = recorded_models();

	let values: Vec<&str> = listed.iter().map(|model| return model.value.as_str()).collect();
	let efforts: Vec<&str> = listed[2].efforts.iter().map(|effort| return effort.value.as_str()).collect();

	assert_eq!(
		values,
		[
			"example/example",
			"example/anthropic/claude-fable-5-2",
			"example/anthropic/claude-opus-5-5",
			"example/anthropic/claude-sonnet-5-5",
			"example/anthropic/claude-haiku-5-5",
		]
	);

	assert_eq!(listed[2].name, "Claude Opus 5.5");
	assert_eq!(efforts, ["off", "minimal", "low", "medium", "high", "xhigh", "max"]);
}

/// The scenario "Pi's own default", up to the list of agents: Pi was set to
/// the high thinking level by default when the run was recorded.
#[test]
fn models_of_the_recording_start_on_the_thinking_level_that_the_person_set_in_pi() {
	let defaults: Vec<Option<String>> =
		recorded_models().into_iter().map(|model| return model.default_effort).collect();

	assert_eq!(defaults, vec![Some("high".to_owned()); 5]);
}

#[test]
fn models_are_asked_for_after_the_state() {
	let commands: Vec<Value> = listing().input.iter().map(|command| return command["type"].clone()).collect();

	assert_eq!(commands, [json!("get_state"), json!("get_available_models")]);
}

#[test]
fn models_start_on_the_default_level_only_where_they_offer_it() {
	let models = json!([
		{ "id": "large", "provider": "local", "reasoning": true, "thinkingLevelMap": { "xhigh": "xhigh" } },
		{ "id": "medium", "provider": "local", "reasoning": true },
		{ "id": "small", "provider": "local", "reasoning": false },
	]);

	let defaults = default_efforts(&[state(true, "xhigh"), available(&models)]);

	assert_eq!(defaults, [Some("xhigh".to_owned()), None, None]);
}

#[test]
fn models_have_no_default_level_when_pi_starts_on_a_model_that_does_not_reason() {
	let models = json!([{ "id": "medium", "provider": "local", "reasoning": true }]);

	let defaults = default_efforts(&[state(false, "off"), available(&models)]);

	assert_eq!(defaults, [None]);
}

#[test]
fn models_without_an_answer_to_get_state_have_no_default_level() {
	let models = json!([{ "id": "medium", "provider": "local", "reasoning": true }]);

	assert_eq!(default_efforts(&[available(&models)]), [None]);
}

#[test]
fn models_that_do_not_reason_offer_no_effort() {
	let model = json!({ "id": "small", "provider": "local", "reasoning": false });

	assert_eq!(efforts_of(&model), Vec::<String>::new());
}

#[test]
fn models_without_a_map_offer_off_to_high() {
	let model = json!({ "id": "medium", "provider": "local", "reasoning": true });

	assert_eq!(efforts_of(&model), ["off", "minimal", "low", "medium", "high"]);
}

#[test]
fn models_hide_the_levels_that_their_map_sets_to_null() {
	let model = json!({
		"id": "large",
		"provider": "local",
		"reasoning": true,
		"thinkingLevelMap": { "minimal": null, "xhigh": "xhigh", "max": null },
	});

	assert_eq!(efforts_of(&model), ["off", "low", "medium", "high", "xhigh"]);
}

#[test]
fn models_come_from_no_other_line() {
	let lines = [
		"not json",
		r#"{"type":"response","command":"get_state","success":true,"data":{}}"#,
		r#"{"type":"response","command":"get_available_models","success":false,"error":"no"}"#,
		r#"{"type":"agent_settled"}"#,
	];

	for line in lines {
		assert_eq!(Reading::default().read(line), None, "{line}");
	}
}
