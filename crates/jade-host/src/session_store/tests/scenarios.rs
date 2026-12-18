//! The scenarios of T-0011 that need an agent, with the scripted plugin.

use super::support::messages;
use super::support::snapshot_of;
use crate::agent::tests::script::done;
use crate::agent::tests::script::ends_turn;
use crate::agent::tests::script::sets_message;
use crate::agent::tests::script::text;
use crate::agent::tests::support::Client;
use crate::agent::tests::support::Fixture;
use jade_protocol::Session;
use jade_protocol::SessionDeleteOutcome;
use jade_protocol::SessionDeleteResult;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionListResult;
use jade_protocol::SessionState;
use jade_protocol::Update;
use serde_json::Value;
use serde_json::json;

/// The state of `session` in the index.
async fn state_in_index(client: &mut Client, session: &SessionIdentifier) -> SessionState {
	let list: SessionListResult = client.call_ok("session/list", &json!({})).await;

	return list
		.sessions
		.into_iter()
		.find(|listed| return listed.identifier == *session)
		.map(|listed| return listed.state)
		.expect("the index lists the session");
}

/// Creates a session and runs one turn, whose reply is `Hello`.
async fn session_with_a_reply(fixture: &Fixture) -> (Client, Session) {
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client
		.prompt(&session.identifier, "Say hello")
		.await
		.expect("the prompt is sent");
	client.updates_until(ends_turn).await;

	return (client, session);
}

fn hello_script() -> Value {
	return json!({ "prompt": [text("Hel"), text("lo"), done("turnEnded")] });
}

#[tokio::test]
async fn after_a_restart_the_transcript_comes_from_the_cache_and_no_agent_starts() {
	let mut fixture = Fixture::new(&hello_script());
	let (client, session) = session_with_a_reply(&fixture).await;
	drop(client);

	fixture.restart().await;

	let mut client = fixture.client().await;
	let opened: Session = client.call_ok("session/open", &json!({ "session": session.identifier })).await;
	let topic = format!("session/{}", session.identifier);
	let started = client.subscribe_from(&topic, None).await;
	let first = client.next_numbered().await;

	let snapshot = snapshot_of(&first.payload);
	let transcript = messages(&snapshot.transcript);

	assert_eq!(opened.state, SessionState::Active);
	assert!(started.latest_sequence > 0, "the topic goes on from the sequence before the restart");
	assert_eq!(first.sequence, started.latest_sequence);
	assert_eq!(transcript.get(1).map(|(_, text)| return text.as_str()), Some("Hello"), "{transcript:?}");
	assert_eq!(transcript.first().map(|(_, text)| return text.as_str()), Some("Say hello"));
	assert!(!fixture.sessions.has_agent(&session.identifier), "opening a session starts no agent");
}

#[tokio::test]
async fn deleting_a_session_whose_agent_keeps_its_history_settles_it() {
	let fixture = Fixture::new(&hello_script());
	let (mut client, session) = session_with_a_reply(&fixture).await;

	let parameters = json!({ "session": session.identifier });
	let deleted: SessionDeleteResult = client.call_ok("session/delete", &parameters).await;
	let state = state_in_index(&mut client, &session.identifier).await;

	// A client that did not follow the session, as one that opens it now.
	let mut reader = fixture.client().await;
	reader.subscribe_from(&format!("session/{}", session.identifier), None).await;

	let first = reader.next_numbered().await;
	let snapshot = snapshot_of(&first.payload);

	assert_eq!(deleted.outcome, SessionDeleteOutcome::Settled, "Jade says the agent keeps its history");
	assert_eq!(state, SessionState::Settled);
	assert_eq!(snapshot.details.state, SessionState::Settled);
	assert_eq!(messages(&snapshot.transcript).len(), 2, "the cache stays");
}

#[tokio::test]
async fn a_prompt_makes_a_settled_session_active_again() {
	let fixture = Fixture::new(&hello_script());
	let (mut client, session) = session_with_a_reply(&fixture).await;

	let _: Value = client
		.call_ok("session/settle", &json!({ "session": session.identifier }))
		.await;
	let settled = state_in_index(&mut client, &session.identifier).await;

	client.prompt(&session.identifier, "Again").await.expect("the prompt is sent");
	client.updates_until(ends_turn).await;
	client
		.updates_until(|update| return matches!(update, Update::SessionDetails(details) if details.state.is_some()))
		.await;

	assert_eq!(settled, SessionState::Settled);
	assert_eq!(state_in_index(&mut client, &session.identifier).await, SessionState::Active);
}

#[tokio::test]
async fn a_session_settled_during_a_turn_settles_when_the_turn_ends() {
	let fixture = Fixture::new(&json!({ "prompt": [text("working")], "cancel": [done("cancelled")] }));
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.prompt(&session.identifier, "Work").await.expect("the prompt is sent");
	client.updates_until(|update| return sets_message(update, "reply-0")).await;

	let _: Value = client
		.call_ok("session/settle", &json!({ "session": session.identifier }))
		.await;
	let during = state_in_index(&mut client, &session.identifier).await;

	let _: Value = client
		.call_ok("session/cancel", &json!({ "session": session.identifier }))
		.await;
	client.updates_until(ends_turn).await;
	client
		.updates_until(|update| return matches!(update, Update::SessionDetails(details) if details.state.is_some()))
		.await;

	assert_eq!(during, SessionState::Working);
	assert_eq!(state_in_index(&mut client, &session.identifier).await, SessionState::Settled);
}
