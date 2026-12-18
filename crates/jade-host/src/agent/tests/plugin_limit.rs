//! A call into a plugin that runs past its limit by the clock, outside the
//! sessions of the plugin, while one of them is live (T-0083).

use super::script::done;
use super::script::ends_turn;
use super::script::error_of;
use super::script::texts_of;
use super::support::Client;
use super::support::Fixture;
use crate::test_support::within;
use jade_protocol::SessionIdentifier;
use serde_json::Value;
use serde_json::json;
use std::time::Duration;

/// The limit by the clock of each call into the plugin. A slow call runs past
/// it, and every other call of the tests ends well within it.
const CALL_LIMIT: Duration = Duration::from_secs(2);

/// How long a session has to answer a prompt, or to show why it cannot.
const ANSWER_LIMIT: Duration = Duration::from_secs(10);

/// An agent that answers each prompt with the line it read, then ends the turn.
fn script() -> Value {
	return json!({ "prompt": ["echo", done("turnEnded")] });
}

/// Sends `text` to `session` and returns the text of the reply of the turn
/// `turn`, or the error that the session shows instead.
async fn ask(client: &mut Client, session: &SessionIdentifier, turn: u32, text: &str) -> Result<String, String> {
	client.prompt(session, text).await.expect("the prompt is sent");

	let updates = tokio::time::timeout(
		ANSWER_LIMIT,
		client.updates_until(|update| return ends_turn(update) || error_of(update).is_some()),
	)
	.await
	.expect("the session neither answered nor showed why it stopped");

	if let Some(error) = updates.iter().find_map(error_of) {
		return Err(error.message.clone());
	}

	return Ok(texts_of(&updates, &format!("reply-{turn}")).pop().unwrap_or_default());
}

#[tokio::test]
async fn plugin_limit_a_slow_detection_leaves_a_live_session_working() {
	let fixture = Fixture::with_extra_agent(&script(), "slow-detection", CALL_LIMIT);
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	let before = ask(&mut client, &session.identifier, 0, "Before").await;
	assert!(before.as_deref().is_ok_and(|reply| return reply.contains("Before")), "{before:?}");

	let agents = within(fixture.statuses.refresh()).await.agents;

	// The plugin gives every other agent a version, so none means that the
	// detection of `slow-detection` ran to the limit and was dropped.
	let slow = agents.iter().find(|agent| return agent.identifier.as_str() == "slow-detection");
	assert_eq!(slow.map(|agent| return agent.version.as_deref()), Some(None));

	let after = ask(&mut client, &session.identifier, 1, "After").await;
	assert!(after.as_deref().is_ok_and(|reply| return reply.contains("After")), "{after:?}");
}

#[tokio::test]
async fn plugin_limit_a_slow_listing_leaves_a_live_session_working() {
	let fixture = Fixture::with_extra_agent(&script(), "slow-listing", CALL_LIMIT);
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	let before = ask(&mut client, &session.identifier, 0, "Before").await;
	assert!(before.as_deref().is_ok_and(|reply| return reply.contains("Before")), "{before:?}");

	within(fixture.statuses.refresh()).await;

	// The listings run in the background after the detection, so the one of
	// `slow-listing` has passed its limit by then.
	tokio::time::sleep(CALL_LIMIT + Duration::from_secs(1)).await;

	let after = ask(&mut client, &session.identifier, 1, "After").await;
	assert!(after.as_deref().is_ok_and(|reply| return reply.contains("After")), "{after:?}");
}
