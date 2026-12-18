//! The listing of the models of Pi (T-0078), replayed from
//! `recordings/models.jsonl`.
//!
//! The first step, `{"listing": {}}`, expects the `arguments` and the `input`
//! that the driver gives the host for the run. Each later step is an `output`
//! that Pi printed, and expects the models that the driver reads from it, or
//! null for none. Set `JADE_BLESS_RECORDINGS` to write the `expect` members
//! again, and read the diff.

use crate::driver::listing;
use crate::driver::models;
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

/// What the driver gives for `step`.
fn actual(step: &Value) -> Value {
	if step.get("listing").is_some() {
		let listing = listing();

		return json!({ "arguments": listing.arguments, "input": listing.input });
	}

	let output = step.get("output").expect("a step with an output").to_string();

	return json!(models(&output));
}

#[test]
fn models_of_the_recording_are_the_ones_that_the_driver_reads() {
	let mut steps = steps();

	if std::env::var_os("JADE_BLESS_RECORDINGS").is_some() {
		let mut lines = Vec::with_capacity(steps.len() + 1);

		for step in &mut steps {
			step["expect"] = actual(step);
			lines.push(step.to_string());
		}

		lines.push(String::new());
		fs::write(path(), lines.join("\n")).expect("the recording can be written");

		return;
	}

	for (index, step) in steps.iter().enumerate() {
		assert_eq!(step.get("expect"), Some(&actual(step)), "step {}", index + 1);
	}
}

#[test]
fn models_of_the_recording_have_the_values_of_the_model_option_and_seven_thinking_levels() {
	let output = steps()[1]["output"].to_string();
	let listed = models(&output).expect("the answer holds the models");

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

/// The efforts of the one model that a `get_available_models` answer holds.
fn efforts_of(model: &Value) -> Vec<String> {
	let line = json!({ "type": "response", "command": "get_available_models", "success": true, "data": { "models": [model] } });
	let listed = models(&line.to_string()).expect("the answer holds the models");

	return listed[0].efforts.iter().map(|effort| return effort.value.clone()).collect();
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
		assert_eq!(models(line), None, "{line}");
	}
}
