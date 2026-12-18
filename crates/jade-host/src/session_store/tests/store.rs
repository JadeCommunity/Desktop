use super::support::TestHost;
use super::support::TestSession;
use super::support::chunk;
use super::support::details;
use super::support::messages;
use super::support::snapshot_of;
use super::support::turn;
use crate::session_store::SessionStore;
use crate::socket::DEFAULT_RETENTION;
use jade_protocol::SessionDetailsUpdate;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionState;
use jade_protocol::StopReason;
use jade_protocol::TurnState;
use jade_protocol::Update;
use std::sync::Arc;

fn reply(text: &str) -> Vec<(String, String)> {
	return vec![("reply".to_owned(), text.to_owned())];
}

#[tokio::test]
async fn streamed_chunks_are_merged_into_their_message_when_it_ends() {
	let host = TestHost::new(DEFAULT_RETENTION);
	let session = host.create("stream");
	let identifier = SessionIdentifier::new("stream");

	session.publish(&turn("stream", TurnState::Running));
	session.publish(&chunk("stream", "reply", "Hel"));
	session.publish(&chunk("stream", "reply", "lo"));
	session.publish(&chunk("stream", "reply", " there"));

	let streaming = host.store.cache(&identifier).expect("the cache reads");

	session.publish(&turn("stream", TurnState::Idle));

	let ended = host.store.cache(&identifier).expect("the cache reads");

	assert_eq!(messages(&streaming.transcript), reply("Hel"));
	assert_eq!(streaming.updates.len(), 2, "the log holds the chunks that the cache does not reflect");
	assert_eq!(messages(&ended.transcript), reply("Hello there"));
	assert!(ended.updates.is_empty(), "{:?}", ended.updates);
}

#[tokio::test]
async fn a_cache_that_missed_the_end_of_a_message_takes_it_from_the_log() {
	let host = TestHost::new(DEFAULT_RETENTION);
	let session = host.create("crash");

	session.publish(&turn("crash", TurnState::Running));
	session.publish(&chunk("crash", "reply", "Hel"));
	session.publish(&chunk("crash", "reply", "lo"));

	let store = Arc::new(SessionStore::open(&host.database()).expect("the store opens again"));
	let stored = store.sessions().expect("the sessions read").remove(0);
	let restored = TestSession::restore(&store, stored);
	let snapshot = restored.snapshot();
	let payload: Update = serde_json::from_value(snapshot.payload).expect("the snapshot decodes");
	let restored = snapshot_of(&payload);

	assert_eq!(snapshot.sequence, 3);
	assert_eq!(messages(&restored.transcript), reply("Hello"));
	assert_eq!(restored.turn.state, TurnState::Idle);
	assert_eq!(restored.turn.stop_reason, Some(StopReason::HostStopped), "the host stopped during the turn");
}

#[tokio::test]
async fn the_index_keeps_the_details_of_a_session() {
	let host = TestHost::new(DEFAULT_RETENTION);
	let session = host.create("details");

	session.publish(&Update::SessionDetails(SessionDetailsUpdate {
		session: SessionIdentifier::new("details"),
		agent_session: None,
		title: Some("A title".to_owned()),
		state: Some(SessionState::Settled),
		waiting_for_person: Some(true),
		error: None,
		updated_at: Some(jade_protocol::Timestamp(5)),
		lines_added: None,
		lines_removed: None,
	}));

	let stored = host.store.sessions().expect("the sessions read");

	let mut expected = details("details");
	expected.title = Some("A title".to_owned());
	expected.state = SessionState::Settled;
	expected.updated_at = jade_protocol::Timestamp(5);

	assert_eq!(stored.len(), 1);
	assert_eq!(stored[0].details, expected, "the store does not keep whether a session waits");
	assert_eq!(stored[0].sequence, 1);
	assert_eq!(host.index.list().sessions[0].title.as_deref(), Some("A title"));
}

#[test]
fn a_database_of_a_newer_host_is_refused() {
	let directory = tempfile::tempdir().expect("a temporary folder");
	let path = directory.path().join("sessions.sqlite");

	let connection = rusqlite::Connection::open(&path).expect("the file opens");
	connection.pragma_update(None, "user_version", 5).expect("the version is set");
	drop(connection);

	let error = SessionStore::open(&path).err().expect("the store refuses the file");

	assert!(error.to_string().contains("version 5"), "{error}");
}
