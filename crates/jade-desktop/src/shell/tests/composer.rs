//! The composer: the scenarios "Composer during a turn" and "Prompt when the host restarts", without a host. The intents
//! that the composer sends are read from the outbox.

use jade_client::SessionReading;
use jade_client::SessionStatus;
use jade_protocol::SessionIdentifier;
use jade_protocol::Turn;
use jade_protocol::TurnState;
use rune::Key;
use rune::KeyEvent;
use rune::Mods;
use rune::Runtime;
use rune::TextEdit;
use tokio::sync::mpsc;

use super::rect;
use super::right;
use super::runtime_with;
use super::tree;
use crate::shell::Composer;
use crate::shell::Delivery;
use crate::shell::Intent;
use crate::shell::Outbox;
use crate::shell::Refusal;
use crate::shell::Reply;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// What the controller says when the host restarted before it answered.
const RESTARTED: &str = "The host restarted before it answered, so this was not sent again";

fn window(state: ShellState) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (outbox, intents) = Outbox::channel();

	return (runtime_with(ShellState { outbox, ..state }), intents);
}

fn session(runtime: &Runtime<ShellState>) -> SessionIdentifier {
	return runtime
		.state
		.open_session()
		.map(|open| return open.identifier.clone())
		.expect("a session is open");
}

/// Clicks the field and types `words`, as a person does.
fn type_in(runtime: &mut Runtime<ShellState>, words: &str) {
	runtime.click("composer/field");
	runtime.key(KeyEvent { key: Key::Text(words.to_owned()), mods: Mods::default() });
	runtime.frame(0.0);
}

fn press_return(runtime: &mut Runtime<ShellState>) {
	runtime.key(KeyEvent { key: Key::Enter, mods: Mods::default() });
	runtime.frame(0.0);
}

fn draft(runtime: &Runtime<ShellState>) -> String {
	return runtime
		.state
		.composers
		.get(&session(runtime))
		.map_or_else(String::new, |composer| return composer.draft.text.clone());
}

fn sent(intents: &mut mpsc::UnboundedReceiver<Intent>) -> Vec<Intent> {
	let mut sent = Vec::new();

	while let Ok(intent) = intents.try_recv() {
		sent.push(intent);
	}

	return sent;
}

/// The turn of the open session ends, as the host says.
fn end_turn(runtime: &mut Runtime<ShellState>) {
	let identifier = session(runtime);
	let mut idle = fixtures::running_turn();

	idle.turn = Turn { state: TurnState::Idle, stop_reason: None };

	runtime.update(move |state, _| {
		state.show_reading(
			&identifier,
			SessionReading { state: Some(idle), status: SessionStatus::Ready, closed: Vec::new() },
		);
	});

	runtime.frame(0.0);
}

#[test]
fn composer_holds_a_draft_back_while_a_turn_runs() {
	let mut composer = Composer { draft: TextEdit::new("Next"), delivery: Delivery::Editing, ..Composer::default() };

	assert_eq!(composer.send(true), None);
	assert_eq!(composer.delivery, Delivery::Editing);
	assert_eq!(composer.draft.text, "Next");
}

#[test]
fn composer_sends_nothing_when_the_draft_is_empty_or_on_its_way() {
	let mut empty = Composer { draft: TextEdit::new("  \n "), delivery: Delivery::Editing, ..Composer::default() };
	let mut sending = Composer { draft: TextEdit::new("Next"), delivery: Delivery::Sending, ..Composer::default() };

	assert_eq!(empty.send(false), None);
	assert_eq!(sending.send(false), None);
}

#[test]
fn composer_sends_a_prompt_that_was_not_sent_when_the_person_sends_it_again() {
	let mut composer = Composer {
		draft: TextEdit::new("Next"),
		delivery: Delivery::NotSent(Refusal::new(RESTARTED)),
		..Composer::default()
	};

	assert_eq!(composer.send(false).as_deref(), Some("Next"));
	assert_eq!(composer.delivery, Delivery::Sending);
}

#[test]
fn composer_during_a_turn_keeps_the_text_and_sends_it_when_asked_after_the_turn() {
	let (mut runtime, mut intents) = window(fixtures::open_running_turn());

	sent(&mut intents);
	type_in(&mut runtime, "Now print bye");
	press_return(&mut runtime);

	assert_eq!(sent(&mut intents), Vec::<Intent>::new(), "the composer sent during a turn");
	assert_eq!(draft(&runtime), "Now print bye");
	assert!(tree(&runtime).contains("Send it when the turn ends"));

	end_turn(&mut runtime);

	assert_eq!(sent(&mut intents), Vec::<Intent>::new(), "the composer sent by itself when the turn ended");

	press_return(&mut runtime);

	assert_eq!(sent(&mut intents), [Intent::Prompt { session: session(&runtime), text: "Now print bye".to_owned() }]);
	assert!(runtime.find("composer/sending").is_some());

	let identifier = session(&runtime);

	runtime.update(move |state, _| state.receive(Reply::Prompted { session: identifier, result: Ok(()) }));
	runtime.frame(0.0);

	assert_eq!(draft(&runtime), "");
}

#[test]
fn composer_shows_a_prompt_that_the_host_lost_as_not_sent_with_its_text() {
	let (mut runtime, mut intents) = window(fixtures::claude_code_edits_and_plan());

	type_in(&mut runtime, "Add a third task");
	runtime.click("composer/send");
	runtime.frame(0.0);
	sent(&mut intents);

	let identifier = session(&runtime);

	runtime.update(move |state, _| {
		state.receive(Reply::Prompted { session: identifier, result: Err(Refusal::new(RESTARTED)) });
	});

	runtime.frame(0.0);

	assert!(tree(&runtime).contains(&["Not sent: ", RESTARTED].concat()));
	assert_eq!(draft(&runtime), "Add a third task");
	assert_eq!(sent(&mut intents), Vec::<Intent>::new(), "the composer sent the prompt again by itself");

	runtime.click("composer/send");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents).len(), 1);
}

#[test]
fn composer_sends_with_one_click_while_the_list_of_commands_is_open() {
	let (mut runtime, mut intents) = window(fixtures::with_slash_commands());

	sent(&mut intents);
	type_in(&mut runtime, "/c");

	assert!(tree(&runtime).contains("/compact"), "the list of commands did not open");

	runtime.click("composer/send");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [Intent::Prompt { session: session(&runtime), text: "/c".to_owned() }]);
	assert!(!tree(&runtime).contains("/compact"), "the list of commands stayed open");
}

#[test]
fn composer_stops_the_running_turn() {
	let (mut runtime, mut intents) = window(fixtures::open_running_turn());

	sent(&mut intents);
	runtime.click("composer/stop");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [Intent::Cancel(session(&runtime))]);
}

#[test]
fn composer_keeps_the_draft_of_each_session() {
	let (mut runtime, _) = window(fixtures::claude_code_edits_and_plan());

	type_in(&mut runtime, "Draft of the first");

	let first = session(&runtime);

	runtime.update(|state, _| state.start_new_session());
	runtime.frame(0.0);
	runtime.update(move |state, _| state.open(first));
	runtime.frame(0.0);

	assert_eq!(draft(&runtime), "Draft of the first");
}

#[test]
fn composer_puts_the_line_about_the_prompt_at_the_left_and_the_options_beside_the_button() {
	let runtime = runtime_with(fixtures::prompt_not_sent());
	let status = rect(&runtime, "composer/not-sent");
	let model = rect(&runtime, "option/model-trigger");
	let mode = rect(&runtime, "option/permissionMode-trigger");
	let send = rect(&runtime, "composer/send");

	assert!(right(status) < model[0], "the options do not follow the line about the prompt");
	assert!(right(model) < mode[0], "the model does not come before the mode");
	assert!(right(mode) < send[0], "the options are not left of the button");
	assert!(send[0] - right(mode) <= rect(&runtime, "composer/footer")[3], "the options sit away from the button");
}
