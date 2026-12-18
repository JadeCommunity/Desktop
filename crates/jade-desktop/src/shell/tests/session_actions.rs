//! Settling and deleting a session: the scenario "Delete", without a host.

use jade_protocol::SessionDeleteOutcome;
use rune::Runtime;
use tokio::sync::mpsc;

use super::runtime_with;
use super::tree;
use crate::shell::Intent;
use crate::shell::MainView;
use crate::shell::Outbox;
use crate::shell::Reply;
use crate::shell::SessionOverlay;
use crate::shell::ShellState;
use crate::shell::fixtures;

fn window(state: ShellState) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (outbox, intents) = Outbox::channel();

	return (runtime_with(ShellState { outbox, ..state }), intents);
}

fn sent(intents: &mut mpsc::UnboundedReceiver<Intent>) -> Vec<Intent> {
	let mut sent = Vec::new();

	while let Ok(intent) = intents.try_recv() {
		sent.push(intent);
	}

	return sent;
}

fn press(runtime: &mut Runtime<ShellState>, key: &str) {
	runtime.click(key);
	runtime.frame(0.0);
}

fn overlay(runtime: &Runtime<ShellState>) -> Option<&SessionOverlay> {
	return runtime.state.open_session().map(|open| return &open.overlay);
}

#[test]
fn session_delete_asks_to_confirm_and_sends_nothing_until_the_person_does() {
	let (mut runtime, mut intents) = window(fixtures::claude_code_edits_and_plan());
	let session = runtime
		.state
		.open_session()
		.map(|open| return open.identifier.clone())
		.expect("a session is open");

	sent(&mut intents);
	press(&mut runtime, "session/menu");
	press(&mut runtime, "session/delete");

	assert_eq!(overlay(&runtime), Some(&SessionOverlay::ConfirmingDelete));
	assert!(tree(&runtime).contains("Delete this session?"));
	assert_eq!(sent(&mut intents), Vec::<Intent>::new(), "the session went before the person confirmed");

	press(&mut runtime, "delete/confirm");

	assert_eq!(sent(&mut intents), [Intent::Delete(session)]);
	assert_eq!(overlay(&runtime), Some(&SessionOverlay::None));
}

#[test]
fn session_delete_that_the_person_cancels_sends_nothing() {
	let (mut runtime, mut intents) = window(fixtures::claude_code_edits_and_plan());

	sent(&mut intents);
	press(&mut runtime, "session/menu");
	press(&mut runtime, "session/delete");
	press(&mut runtime, "delete/cancel");

	assert_eq!(overlay(&runtime), Some(&SessionOverlay::None));
	assert_eq!(sent(&mut intents), Vec::<Intent>::new());
}

#[test]
fn session_that_the_host_settled_in_place_of_deleting_stays_and_says_so() {
	let (mut runtime, _) = window(fixtures::claude_code_edits_and_plan());
	let session = runtime
		.state
		.open_session()
		.map(|open| return open.identifier.clone())
		.expect("a session is open");

	runtime.update(move |state, _| {
		state.receive(Reply::Deleted { session, result: Ok(SessionDeleteOutcome::Settled) });
	});

	runtime.frame(0.0);

	assert!(runtime.state.open_session().is_some());
	assert!(tree(&runtime).contains("so Jade settled it instead of deleting it"));
}

#[test]
fn session_that_the_host_deleted_leaves_the_main_area() {
	let (mut runtime, _) = window(fixtures::claude_code_edits_and_plan());
	let session = runtime
		.state
		.open_session()
		.map(|open| return open.identifier.clone())
		.expect("a session is open");

	runtime.update(move |state, _| {
		state.receive(Reply::Deleted { session, result: Ok(SessionDeleteOutcome::Deleted) });
	});

	runtime.frame(0.0);

	assert!(matches!(runtime.state.main, MainView::Empty));
	assert_eq!(runtime.state.sessions, Vec::new());
}

#[test]
fn session_settle_sends_the_session_from_its_menu() {
	let (mut runtime, mut intents) = window(fixtures::claude_code_edits_and_plan());
	let session = runtime
		.state
		.open_session()
		.map(|open| return open.identifier.clone())
		.expect("a session is open");

	sent(&mut intents);
	press(&mut runtime, "session/menu");
	press(&mut runtime, "session/settle");

	assert_eq!(sent(&mut intents), [Intent::Settle(session)]);
}

#[test]
fn session_that_is_settled_offers_only_deleting() {
	let mut state = fixtures::claude_code_edits_and_plan();

	state.sessions[0].state = jade_protocol::SessionState::Settled;

	let (mut runtime, _) = window(state);

	press(&mut runtime, "session/menu");

	assert!(runtime.find("session/delete").is_some());
	assert!(runtime.find("session/settle").is_none());
}
