//! The listing of the models of Claude Code (T-0078), replayed from
//! `recordings/models.jsonl`.
//!
//! The first event, `{"listing": {}}`, holds the `arguments` and the `input`
//! that the driver gives the host for the run. Each later event is a `line`
//! that Claude Code printed, with the `models` that the driver reads from it,
//! or null for none. Run the tests with `JADE_BLESS_RECORDINGS=1` to write
//! the expected members again, and read the diff.

use crate::listing::listing;
use crate::listing::models;
use serde_json::Value;
use serde_json::json;
use std::fs;
use std::path::PathBuf;

fn path() -> PathBuf {
	return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("recordings/models.jsonl");
}

fn events() -> Vec<Value> {
	return fs::read_to_string(path())
		.expect("the recording exists")
		.lines()
		.filter(|line| return !line.trim().is_empty())
		.map(|line| return serde_json::from_str(line).expect("an event is JSON"))
		.collect();
}

/// What the driver gives for `event`: the listing for the first event, and
/// the models of a line for the others.
fn expected_members(event: &Value) -> Vec<(&'static str, Value)> {
	if event.get("listing").is_some() {
		let listing = listing();

		return vec![("arguments", json!(listing.arguments)), ("input", listing.input)];
	}

	let line = event.get("line").expect("an event with a line").to_string();

	return vec![("models", json!(models(&line)))];
}

#[test]
fn models_of_the_recording_are_the_ones_that_the_driver_reads() {
	let mut events = events();

	if std::env::var_os("JADE_BLESS_RECORDINGS").is_some() {
		let mut lines = Vec::with_capacity(events.len() + 1);

		for event in &mut events {
			for (member, value) in expected_members(event) {
				event[member] = value;
			}

			lines.push(event.to_string());
		}

		lines.push(String::new());
		fs::write(path(), lines.join("\n")).expect("the recording can be written");

		return;
	}

	for (index, event) in events.iter().enumerate() {
		for (member, value) in expected_members(event) {
			assert_eq!(event.get(member), Some(&value), "event {index}, {member}");
		}
	}
}

#[test]
fn models_of_the_recording_are_the_five_of_claude_code_with_their_efforts() {
	let line = events()[1]["line"].to_string();
	let listed = models(&line).expect("the answer to initialize holds the models");

	let values: Vec<&str> = listed.iter().map(|model| return model.value.as_str()).collect();
	let efforts: Vec<&str> = listed[0].efforts.iter().map(|effort| return effort.value.as_str()).collect();

	assert_eq!(values, ["default", "opus", "fable", "sonnet", "haiku"]);
	assert_eq!(listed[0].name, "Default (recommended)");
	assert_eq!(efforts, ["low", "medium", "high", "xhigh", "max"]);
	assert_eq!(listed[0].efforts[0].name, "Low");
}

#[test]
fn models_come_from_no_other_line() {
	let lines = [
		"not json",
		r#"{"type":"system","subtype":"init","session_id":"s"}"#,
		r#"{"type":"control_response","response":{"subtype":"success","request_id":"jade-7","response":{"models":[{"value":"opus"}]}}}"#,
		r#"{"type":"control_response","response":{"subtype":"error","request_id":"jade-1","error":"no"}}"#,
	];

	for line in lines {
		assert_eq!(models(line), None, "{line}");
	}
}

#[test]
fn models_without_effort_levels_offer_no_effort() {
	let line = r#"{"type":"control_response","response":{"subtype":"success","request_id":"jade-1","response":{"models":[{"value":"local"}]}}}"#;
	let listed = models(line).expect("the answer holds the models");

	assert_eq!(listed.len(), 1);
	assert_eq!(listed[0].name, "local");
	assert_eq!(listed[0].efforts, []);
}
