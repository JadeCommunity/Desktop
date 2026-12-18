use super::support::TestHost;
use super::support::message;
use super::support::messages;
use super::support::snapshot_of;
use crate::socket::DEFAULT_RETENTION;
use jade_protocol::Update;

/// Publishes the messages `message-<first>` to `message-<last>`.
fn publish_messages(session: &super::support::TestSession, name: &str, first: u64, last: u64) {
	for number in first..=last {
		session.publish(&message(name, &format!("message-{number}"), &format!("text {number}")));
	}
}

#[tokio::test]
async fn a_client_that_saw_40_of_55_gets_41_to_55_in_order_then_the_live_updates() {
	let host = TestHost::new(DEFAULT_RETENTION);
	let session = host.create("catch-up");
	publish_messages(&session, "catch-up", 1, 55);

	let mut client = host.client().await;
	let started = client.subscribe_from("session/catch-up", Some(40)).await;

	let mut sequences = Vec::new();

	for _ in 41..=55 {
		sequences.push(client.next_numbered().await.sequence);
	}

	session.publish(&message("catch-up", "message-56", "text 56"));
	let live = client.next_numbered().await;

	assert_eq!(started.latest_sequence, 55);
	assert_eq!(sequences, (41..=55).collect::<Vec<u64>>());
	assert_eq!(live.sequence, 56);
	assert!(matches!(live.payload, Update::SessionMessage(update) if update.message.as_str() == "message-56"));
}

#[tokio::test]
async fn a_client_behind_the_log_gets_a_snapshot_with_its_sequence_number() {
	let host = TestHost::new(10);
	let session = host.create("behind");
	publish_messages(&session, "behind", 1, 109);

	let mut client = host.client().await;
	let started = client.subscribe_from("session/behind", Some(10)).await;
	let first = client.next_numbered().await;

	session.publish(&message("behind", "message-110", "text 110"));
	let live = client.next_numbered().await;

	let snapshot = snapshot_of(&first.payload);
	let transcript = messages(&snapshot.transcript);

	assert_eq!(started.latest_sequence, 109);
	assert_eq!(first.sequence, 109);
	assert_eq!(transcript.len(), 109);
	assert_eq!(transcript.last().map(|(identifier, _)| return identifier.as_str()), Some("message-109"));
	assert_eq!(live.sequence, 110);
}

#[tokio::test]
async fn a_client_without_a_sequence_number_starts_with_a_snapshot() {
	let host = TestHost::new(DEFAULT_RETENTION);
	let session = host.create("fresh");
	publish_messages(&session, "fresh", 1, 3);

	let mut client = host.client().await;
	let started = client.subscribe_from("session/fresh", None).await;
	let first = client.next_numbered().await;

	assert_eq!(started.latest_sequence, 3);
	assert_eq!(first.sequence, 3);
	assert_eq!(snapshot_of(&first.payload).transcript.len(), 3);
}

#[tokio::test]
async fn a_subscriber_that_falls_behind_the_log_gets_a_snapshot_in_place_of_what_it_missed() {
	let host = TestHost::new(10);
	let session = host.create("slow");

	let mut client = host.client().await;
	client.subscribe_from("session/slow", Some(0)).await;

	// The test runs on one thread, so the subscription reads nothing until the
	// test waits, and by then the log no longer holds the first updates.
	publish_messages(&session, "slow", 1, 50);

	let first = client.next_numbered().await;
	session.publish(&message("slow", "message-51", "text 51"));
	let live = client.next_numbered().await;

	assert_eq!(first.sequence, 50);
	assert_eq!(snapshot_of(&first.payload).transcript.len(), 50);
	assert_eq!(live.sequence, 51);
}

#[tokio::test]
async fn the_index_starts_with_a_snapshot_of_the_sessions() {
	let host = TestHost::new(DEFAULT_RETENTION);
	host.create("first");

	let mut client = host.client().await;
	let started = client.subscribe_from("index", None).await;
	let first = client.next_numbered().await;

	host.create("second");
	let live = client.next_numbered().await;

	let Update::IndexSnapshot(snapshot) = first.payload else {
		panic!("expected a snapshot of the index, got {:?}", first.payload);
	};

	assert_eq!(started.latest_sequence, 1);
	assert_eq!(first.sequence, 1);
	assert_eq!(snapshot.sessions.len(), 1);
	assert!(matches!(live.payload, Update::IndexSession(session) if session.identifier.as_str() == "second"));
	assert_eq!(live.sequence, 2);
	assert_eq!(host.index.list().sequence, 2);
}
