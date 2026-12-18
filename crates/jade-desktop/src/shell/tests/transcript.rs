//! The transcript of an open session, from the states that `jade-client` recorded from Claude Code and Pi.

use jade_client::SessionReading;
use jade_client::SessionStatus;
use jade_protocol::DiffIdentifier;
use jade_protocol::MessageIdentifier;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionSnapshot;
use jade_protocol::Timestamp;
use jade_protocol::TranscriptEntry;
use rune::Runtime;

use super::runtime_with;
use super::tree;
use crate::shell::Intent;
use crate::shell::Outbox;
use crate::shell::ShellState;
use crate::shell::Step;
use crate::shell::duration_words;
use crate::shell::fixtures;
use crate::shell::turns;

fn press(runtime: &mut Runtime<ShellState>, key: &str) {
	runtime.click(key);
	runtime.frame(0.0);
}

fn reading(snapshot: SessionSnapshot) -> SessionReading {
	return SessionReading { state: Some(snapshot), status: SessionStatus::Ready, closed: Vec::new() };
}

#[test]
fn session_transcript_folds_the_tool_calls_of_claude_code_under_one_line_and_shows_the_reply() {
	let tree = tree(&runtime_with(fixtures::claude_code_edits_and_plan()));

	assert!(tree.contains("Use TaskCreate to record two tasks"), "the prompt does not show");
	assert!(tree.contains("Worked for 5s, 6 tool calls"), "the fold line does not say how long the turn worked");
	assert!(tree.contains("Done. Both tasks are recorded"), "the reply does not show");
	assert!(!tree.contains("Add task Create notes.txt"), "a folded tool call shows");
}

#[test]
fn session_transcript_unfolds_the_tool_calls_when_the_fold_line_is_pressed() {
	let mut runtime = runtime_with(fixtures::claude_code_edits_and_plan());

	press(&mut runtime, "turn/prompt-1/fold");

	let tree = tree(&runtime);

	assert!(tree.contains("Add task Create notes.txt"));
	assert!(tree.contains("Edit /work/project/notes.txt"));

	press(&mut runtime, "turn/prompt-1/fold");
	assert!(!super::tree(&runtime).contains("Add task Create notes.txt"));
}

#[test]
fn session_transcript_shows_each_diff_as_a_card_that_starts_closed() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());

	for identifier in ["toolu_03", "toolu_05"] {
		assert!(runtime.find(&["diff/", identifier].concat()).is_some(), "the diff {identifier} has no card");
		assert!(!runtime.state.diffs.is_open(&DiffIdentifier::new(identifier)), "the diff {identifier} starts open");
	}

	assert!(tree(&runtime).contains("notes.txt"));
}

#[test]
fn session_transcript_of_pi_shows_its_tool_calls_and_both_diffs() {
	let mut runtime = runtime_with(fixtures::pi_edit_and_write());

	press(&mut runtime, "turn/prompt-1/fold");

	let tree = tree(&runtime);

	assert!(tree.contains("Read /home/user/project/greeting.txt"));
	assert!(tree.contains("Write /home/user/project/done.txt"));
	assert!(tree.contains("done.txt") && tree.contains("greeting.txt"));
	assert!(tree.contains("in `greeting.txt`") || tree.contains("greeting.txt"));
}

#[test]
fn session_transcript_of_claude_code_cancelled_while_a_command_ran_shows_both_turns() {
	let mut runtime = runtime_with(fixtures::claude_code_cancelled_while_running());

	let tree = tree(&runtime);

	assert!(tree.contains("Worked for 3s, 1 tool call"), "the cancelled turn does not say how long it worked");
	assert!(tree.contains("Say the word hello and nothing else."));
	assert!(tree.contains("hello"));

	press(&mut runtime, "turn/prompt-1/fold");

	assert!(super::tree(&runtime).contains("Count 1 to 10 with 3-second pauses"));
}

#[test]
fn session_plan_shows_how_far_it_got_and_unfolds_on_its_steps() {
	let mut runtime = runtime_with(fixtures::claude_code_edits_and_plan());

	assert!(tree(&runtime).contains("Plan, 2 of 2 done"));
	assert!(runtime.find("plan/entries").is_none());

	press(&mut runtime, "plan/line");

	assert!(runtime.find("plan/entries").is_some());
	assert!(tree(&runtime).contains("Edit notes.txt"));
}

#[test]
fn session_without_a_plan_shows_none() {
	let runtime = runtime_with(fixtures::pi_edit_and_write());

	assert!(runtime.find("plan").is_none());
}

#[test]
fn session_running_turn_says_it_works_and_names_its_tool_call() {
	let runtime = runtime_with(fixtures::open_running_turn());
	let tree = tree(&runtime);

	assert!(
		tree.contains("Working for 42s, Print hi via echo"),
		"the running turn does not count up or name its tool call"
	);
}

#[test]
fn session_turn_that_ended_says_how_long_it_worked_from_the_times_of_the_host() {
	let mut runtime = runtime_with(fixtures::open_running_turn());
	let identifier = fixtures::running_turn().details.identifier;
	let mut ended = fixtures::recorded(fixtures::CLAUDE_CODE_REPLY_WITH_TOOL);

	for times in &mut ended.turn_times {
		times.started_at = Timestamp(fixtures::NOW.0 - 72_000);
		times.ended_at = Some(fixtures::NOW);
	}

	runtime.update(move |state, _| state.show_reading(&identifier, reading(ended)));
	runtime.frame(0.0);

	assert!(tree(&runtime).contains("Worked for 1m 12s, 1 tool call"));
}

#[test]
fn session_turn_without_times_says_only_that_it_worked() {
	let mut snapshot = fixtures::recorded(fixtures::CLAUDE_CODE_REPLY_WITH_TOOL);

	snapshot.turn_times.clear();

	assert!(tree(&runtime_with(fixtures::open(snapshot))).contains("Worked, 1 tool call"));
}

#[test]
fn session_row_opens_its_session_when_pressed() {
	let (outbox, mut intents) = Outbox::channel();
	let mut runtime = runtime_with(ShellState { outbox, ..fixtures::row() });

	press(&mut runtime, "session/row");

	assert_eq!(runtime.state.open_session().map(|open| open.identifier.as_str()), Some("row"));
	assert_eq!(intents.try_recv().ok(), Some(Intent::Open(SessionIdentifier::new("row"))));
}

#[test]
fn session_turns_split_the_transcript_at_each_prompt() {
	let snapshot = fixtures::recorded(fixtures::CLAUDE_CODE_EDITS_AND_PLAN);
	let turns = turns(&snapshot.transcript);

	assert_eq!(turns.len(), 1);
	assert_eq!(turns[0].key(), Some(&MessageIdentifier::new("prompt-1")));
	assert_eq!(turns[0].tool_calls().count(), 6);
	assert_eq!(turns[0].diffs.len(), 2);
	assert_eq!(turns[0].lead, Vec::new());
	assert_eq!(turns[0].reply.len(), 1);
}

#[test]
fn session_turn_folds_the_text_between_two_tool_calls_and_keeps_the_text_around_them() {
	let transcript: Vec<TranscriptEntry> = serde_json::from_value(serde_json::json!([
		{ "type": "message", "identifier": "p", "role": "user", "content": [{ "type": "text", "text": "Go" }] },
		{ "type": "message", "identifier": "a", "role": "assistant", "content": [{ "type": "text", "text": "First" }] },
		{ "type": "toolCall", "identifier": "t1", "title": "One", "category": "read", "status": "completed", "content": [], "locations": [] },
		{ "type": "message", "identifier": "b", "role": "assistant", "content": [{ "type": "text", "text": "Between" }] },
		{ "type": "toolCall", "identifier": "t2", "title": "Two", "category": "read", "status": "completed", "content": [], "locations": [] },
		{ "type": "message", "identifier": "c", "role": "assistant", "content": [{ "type": "thinking", "text": "Hmm" }, { "type": "text", "text": "Last" }] },
	]))
	.expect("the transcript reads");

	let turns = turns(&transcript);
	let texts = |steps: &[Step<'_>]| -> Vec<String> {
		return steps
			.iter()
			.map(|step| {
				return match step {
					Step::Text { text, .. } => (*text).to_owned(),
					Step::Thinking { text, .. } => ["thinking ", text].concat(),
					Step::ToolCall(tool_call) => ["tool ", tool_call.title.as_str()].concat(),
				};
			})
			.collect();
	};

	assert_eq!(texts(&turns[0].lead), ["First"]);
	assert_eq!(texts(&turns[0].work), ["tool One", "Between", "tool Two", "thinking Hmm"]);
	assert_eq!(texts(&turns[0].reply), ["Last"]);
}

#[test]
fn session_durations_read_in_minutes_and_seconds() {
	assert_eq!(duration_words(42_000), "42s");
	assert_eq!(duration_words(72_000), "1m 12s");
	assert_eq!(duration_words(3_900_000), "1h 5m");
	assert_eq!(duration_words(999), "0s");
}
