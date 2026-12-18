//! The scenarios of T-0015, with a client and a host that sends recorded
//! updates.

use super::host::ScriptedHost;
use super::support::SNAPSHOT;
use super::support::TestResult;
use super::support::value;
use crate::Client;
use crate::LiveSession;
use crate::SessionReading;
use crate::SessionStatus;
use crate::SubscriptionError;
use crate::connection::tests::support::Harness;
use crate::connection::tests::support::wait_until_connected;
use crate::connection::tests::support::wait_until_reconnecting;
use crate::connection::tests::support::within;
use jade_host::socket::Router;
use jade_host::socket::Server;
use jade_host::socket::UnixSocketListener;
use jade_host::state::StateDirectory;
use jade_protocol::ContentBlock;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionSnapshot;
use jade_protocol::TextContent;
use jade_protocol::ToolCallStatus;
use jade_protocol::TranscriptEntry;
use jade_protocol::TurnState;
use serde_json::Value;
use serde_json::json;
use std::error::Error;

fn start(client: &Client) -> LiveSession {
	return LiveSession::start(client, SessionIdentifier::new("session-1"));
}

/// Waits until the reading satisfies `predicate`, and returns it.
async fn until(
	session: &LiveSession,
	predicate: impl FnMut(&SessionReading) -> bool,
) -> Result<SessionReading, Box<dyn Error>> {
	let mut receiver = session.watch();
	let reading = within(receiver.wait_for(predicate)).await??.clone();

	return Ok(reading);
}

fn ready(reading: &SessionReading) -> bool {
	return reading.status == SessionStatus::Ready;
}

/// The recorded snapshot, for a script that runs inside the host.
fn snapshot() -> Value {
	return value(SNAPSHOT).expect("the recorded snapshot is JSON");
}

fn tool_call_completed() -> Value {
	return json!({ "kind": "session/toolCall", "session": "session-1", "toolCall": "tool-1", "status": "completed" });
}

fn chunk(text: &str) -> Value {
	return json!({
		"kind": "session/messageChunk",
		"session": "session-1",
		"message": "message-2",
		"role": "assistant",
		"content": { "type": "text", "text": text }
	});
}

fn turn_idle() -> Value {
	return json!({ "kind": "session/turn", "session": "session-1", "state": "idle", "stopReason": "turnEnded" });
}

fn tool_status(state: &SessionSnapshot) -> Option<ToolCallStatus> {
	return state.transcript.iter().find_map(|entry| {
		return match entry {
			TranscriptEntry::ToolCall(tool_call) => Some(tool_call.status.clone()),
			_ => None,
		};
	});
}

fn reply_text(state: &SessionSnapshot) -> Option<String> {
	return state.transcript.iter().find_map(|entry| {
		return match entry {
			TranscriptEntry::Message(message) if message.identifier.as_str() == "message-2" => {
				message.content.iter().find_map(|block| {
					return match block {
						ContentBlock::Text(TextContent { text }) => Some(text.clone()),
						_ => None,
					};
				})
			}
			_ => None,
		};
	});
}

#[tokio::test]
async fn a_session_takes_the_snapshot_of_the_host() -> TestResult {
	let harness = Harness::new()?;
	let _host = ScriptedHost::start(&harness.state_directory, "run-1", |_| return vec![(20, snapshot())])?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	assert_eq!(session.status(), SessionStatus::Loading);
	assert_eq!(session.state(), None);

	let reading = until(&session, ready).await?;
	let state = reading.state.ok_or("no state")?;

	assert_eq!(state.details.title.as_deref(), Some("Fix the build"));
	assert_eq!(state.transcript.len(), 4);

	return Ok(());
}

#[tokio::test]
async fn a_session_keeps_what_an_update_does_not_mention() -> TestResult {
	let harness = Harness::new()?;
	let _host = ScriptedHost::start(&harness.state_directory, "run-1", |_| {
		return vec![(20, snapshot()), (21, tool_call_completed())];
	})?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	let reading = until(&session, |reading| {
		return reading.state.as_ref().and_then(tool_status) == Some(ToolCallStatus::Completed);
	})
	.await?;

	let state = reading.state.ok_or("no state")?;
	let title = state.transcript.iter().find_map(|entry| {
		return match entry {
			TranscriptEntry::ToolCall(tool_call) => Some(tool_call.title.clone()),
			_ => None,
		};
	});

	assert_eq!(title.as_deref(), Some("Run cargo test"));

	return Ok(());
}

#[tokio::test]
async fn a_snapshot_replaces_the_state() -> TestResult {
	let harness = Harness::new()?;
	let _host = ScriptedHost::start(&harness.state_directory, "run-1", |_| {
		let mut replacement = snapshot();
		replacement["transcript"] = json!([]);
		replacement["turn"] = json!({ "state": "idle" });

		return vec![(20, snapshot()), (21, chunk("tests")), (30, replacement)];
	})?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	// The update that follows the snapshot applies. The second snapshot has a
	// higher number than the one after it, and replaces everything.
	let reading = until(&session, |reading| {
		return reading.state.as_ref().is_some_and(|state| return state.transcript.is_empty());
	})
	.await?;

	assert_eq!(reading.state.ok_or("no state")?.turn.state, TurnState::Idle);

	return Ok(());
}

#[tokio::test]
async fn a_gap_makes_the_session_ask_for_the_updates_after_the_last_one() -> TestResult {
	let harness = Harness::new()?;

	// A host that lost updates 21 and 22 for the first subscription, and has
	// them for the second.
	let host = ScriptedHost::start(&harness.state_directory, "run-1", |from| {
		return match from {
			Some(20) => vec![(21, tool_call_completed()), (22, chunk("tests")), (23, turn_idle())],
			_ => vec![(20, snapshot()), (23, turn_idle())],
		};
	})?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	let reading = until(&session, |reading| {
		return reading
			.state
			.as_ref()
			.is_some_and(|state| return state.turn.state == TurnState::Idle);
	})
	.await?;

	let state = reading.state.ok_or("no state")?;

	assert_eq!(tool_status(&state), Some(ToolCallStatus::Completed));
	assert_eq!(reply_text(&state).as_deref(), Some("Running tests"));
	assert_eq!(host.subscribed_from(), [None, Some(20)]);

	return Ok(());
}

#[tokio::test]
async fn a_gap_does_not_apply_the_update_that_skipped_ahead() -> TestResult {
	let harness = Harness::new()?;

	// The host cannot fill the gap: it sends the same update that skipped
	// ahead, so the update never applies on its own.
	let host = ScriptedHost::start(&harness.state_directory, "run-1", |from| {
		return match from {
			Some(20) => vec![(23, turn_idle())],
			_ => vec![(20, snapshot()), (23, turn_idle())],
		};
	})?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	until(&session, ready).await?;

	// A host that cannot fill the gap makes the session ask again from a
	// snapshot, which is the third subscription.
	within(async {
		while host.subscribed_from().len() < 3 {
			tokio::time::sleep(std::time::Duration::from_millis(10)).await;
		}
	})
	.await?;

	assert_eq!(host.subscribed_from()[..3], [None, Some(20), None]);
	assert_eq!(session.state().ok_or("no state")?.turn.state, TurnState::Running);

	return Ok(());
}

#[tokio::test]
async fn an_update_that_arrives_again_changes_nothing() -> TestResult {
	let harness = Harness::new()?;
	let host = ScriptedHost::start(&harness.state_directory, "run-1", |_| {
		return vec![(20, snapshot()), (19, turn_idle()), (21, tool_call_completed())];
	})?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	let reading = until(&session, |reading| {
		return reading.state.as_ref().and_then(tool_status) == Some(ToolCallStatus::Completed);
	})
	.await?;

	assert_eq!(reading.state.ok_or("no state")?.turn.state, TurnState::Running);
	assert_eq!(host.subscribed_from(), [None], "the session did not ask again");

	return Ok(());
}

#[tokio::test]
async fn a_session_continues_after_a_reconnect_to_the_same_run() -> TestResult {
	let harness = Harness::new()?;
	let host = ScriptedHost::start(&harness.state_directory, "run-1", |from| {
		return match from {
			Some(20) => vec![(21, tool_call_completed())],
			_ => vec![(20, snapshot())],
		};
	})?;

	let proxy = harness.proxy()?;
	let client = Client::start(harness.through_proxy());
	let session = start(&client);

	until(&session, ready).await?;

	proxy.sever();
	wait_until_reconnecting(&client).await?;
	wait_until_connected(&client).await?;

	until(&session, |reading| {
		return reading.state.as_ref().and_then(tool_status) == Some(ToolCallStatus::Completed);
	})
	.await?;

	assert_eq!(host.subscribed_from(), [None, Some(20)], "the session resumes from the last number it saw");

	return Ok(());
}

#[tokio::test]
async fn a_session_starts_again_after_the_host_restarts() -> TestResult {
	let harness = Harness::new()?;
	let first = ScriptedHost::start(&harness.state_directory, "run-1", |_| return vec![(20, snapshot())])?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	until(&session, ready).await?;

	first.stop().await;
	wait_until_reconnecting(&client).await?;

	// The host that started again counts from the start.
	let second = ScriptedHost::start(&harness.state_directory, "run-2", |_| {
		let mut fresh = snapshot();
		fresh["transcript"] = json!([]);

		return vec![(1, fresh)];
	})?;

	let reading = until(&session, |reading| {
		return ready(reading) && reading.state.as_ref().is_some_and(|state| return state.transcript.is_empty());
	})
	.await?;

	assert_eq!(reading.status, SessionStatus::Ready);

	// The connection and the session each subscribe again, and neither
	// subscribes from a number of the old run.
	let subscriptions = second.subscribed_from();
	assert_ne!(subscriptions.len(), 0);
	assert!(subscriptions.iter().all(Option::is_none));

	return Ok(());
}

#[tokio::test]
async fn a_session_tells_a_reader_when_it_changes() -> TestResult {
	let harness = Harness::new()?;
	let _host = ScriptedHost::start(&harness.state_directory, "run-1", |_| return vec![(20, snapshot())])?;

	let client = Client::start(harness.direct());
	let session = start(&client);

	let mut receiver = session.watch();
	within(receiver.changed()).await??;

	assert_eq!(receiver.borrow().status, SessionStatus::Ready);

	return Ok(());
}

#[tokio::test]
async fn a_session_fails_when_the_host_refuses_the_topic() -> TestResult {
	let harness = Harness::new()?;

	let state = StateDirectory::open(&harness.state_directory)?;
	let listener = UnixSocketListener::bind_in(&state)?;
	let server = Server::new(Router::new());
	let task = tokio::spawn(async move {
		let _ = server.serve(listener).await;
	});

	let client = Client::start(harness.direct());
	let session = start(&client);

	let reading = until(&session, |reading| return matches!(reading.status, SessionStatus::Failed(_))).await?;

	assert!(matches!(reading.status, SessionStatus::Failed(SubscriptionError::Rejected(_))));
	assert_eq!(reading.state, None);

	task.abort();

	return Ok(());
}
