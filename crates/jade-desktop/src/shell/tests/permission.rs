//! The permission request of the open session, without a host: the scenario "Answer" up to the intent that leaves the
//! window. The intents are read from the outbox.

use jade_client::AskKey;
use jade_client::SessionReading;
use jade_client::SessionStatus;
use jade_protocol::PermissionOptionIdentifier;
use jade_protocol::PermissionRequestIdentifier;
use jade_protocol::SessionIdentifier;
use rune::Runtime;
use tokio::sync::mpsc;

use super::bottom;
use super::rect;
use super::runtime_with;
use super::tree;
use crate::shell::Answer;
use crate::shell::Intent;
use crate::shell::Outbox;
use crate::shell::Refusal;
use crate::shell::Reply;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// The identifier of the recorded permission request.
const REQUEST: &str = "00000000-0000-4000-8000-000000000023";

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

fn sent(intents: &mut mpsc::UnboundedReceiver<Intent>) -> Vec<Intent> {
	let mut sent = Vec::new();

	while let Ok(intent) = intents.try_recv() {
		sent.push(intent);
	}

	return sent;
}

fn key(suffix: &str) -> String {
	return ["permission/", REQUEST, suffix].concat();
}

fn click(runtime: &mut Runtime<ShellState>, key: &str) {
	runtime.click(key);
	runtime.frame(0.0);
}

fn allow() -> Answer {
	return Answer::Permission {
		request: PermissionRequestIdentifier::new(REQUEST),
		option: PermissionOptionIdentifier::new("allow"),
	};
}

#[test]
fn permission_request_shows_what_the_agent_asks_and_its_options() {
	let (runtime, _) = window(fixtures::claude_code_permission_request());
	let tree = tree(&runtime);

	assert!(runtime.find(&key("")).is_some(), "the request has no card");
	assert!(tree.contains("Run touch marker.txt"));
	assert!(runtime.find(&key("/allow")).is_some());
	assert!(runtime.find(&key("/reject")).is_some());
}

#[test]
fn permission_request_sits_between_the_transcript_and_the_composer() {
	let (runtime, _) = window(fixtures::claude_code_permission_request());

	assert!(bottom(rect(&runtime, &key(""))) <= rect(&runtime, "composer")[1]);
	assert!(bottom(rect(&runtime, "session/body")) <= rect(&runtime, &key(""))[1]);
}

#[test]
fn permission_turn_that_waits_says_so_on_its_fold_line() {
	let (runtime, _) = window(fixtures::claude_code_permission_request());

	assert!(tree(&runtime).contains("Waiting for you, Create marker.txt in the working directory"));
}

#[test]
fn permission_click_sends_the_answer_with_that_option() {
	let (mut runtime, mut intents) = window(fixtures::claude_code_permission_request());

	sent(&mut intents);
	click(&mut runtime, &key("/allow"));

	assert_eq!(sent(&mut intents), [Intent::Answer { session: session(&runtime), answer: allow() }]);
}

#[test]
fn permission_buttons_wait_while_the_answer_is_on_its_way() {
	let (mut runtime, mut intents) = window(fixtures::claude_code_permission_request());

	sent(&mut intents);
	click(&mut runtime, &key("/allow"));
	sent(&mut intents);

	assert!(runtime.find(&key("/sending")).is_some());

	click(&mut runtime, &key("/reject"));
	runtime.update(|state, _| state.answer(allow()));

	assert_eq!(sent(&mut intents), Vec::<Intent>::new(), "a second answer left while the first was on its way");
}

#[test]
fn permission_refusal_shows_on_the_card_and_the_person_can_answer_again() {
	let (mut runtime, mut intents) = window(fixtures::claude_code_permission_request());
	let refusal = "The turn ended before this was answered";

	click(&mut runtime, &key("/allow"));
	sent(&mut intents);

	let identifier = session(&runtime);
	let ask = AskKey::Permission(PermissionRequestIdentifier::new(REQUEST));

	runtime.update(move |state, _| {
		state.receive(Reply::Answered { session: identifier, ask, result: Err(Refusal::new(refusal)) });
	});

	runtime.frame(0.0);

	assert!(tree(&runtime).contains(&["Not sent: ", refusal].concat()));

	click(&mut runtime, &key("/reject"));

	assert_eq!(sent(&mut intents).len(), 1);
}

#[test]
fn permission_card_closes_when_the_request_stops_waiting() {
	let (mut runtime, _) = window(fixtures::claude_code_permission_request());
	let identifier = session(&runtime);
	let mut answered = fixtures::permission_request();

	answered.permission_requests.clear();

	runtime.update(move |state, _| {
		state.show_reading(
			&identifier,
			SessionReading { state: Some(answered), status: SessionStatus::Ready, closed: Vec::new() },
		);
	});

	runtime.frame(0.0);

	assert!(runtime.find(&key("")).is_none(), "the card of a request that closed still shows");
}
