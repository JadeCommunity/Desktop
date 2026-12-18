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
use std::collections::BTreeMap;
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
async fn a_session_stored_before_turn_times_loads_without_them() {
	let host = TestHost::new(DEFAULT_RETENTION);
	host.create("old");

	// What a host wrote before it kept turn times: extras without them, and a
	// turn without times in the log.
	let connection = rusqlite::Connection::open(host.database()).expect("the database opens");

	let extras: String = connection
		.query_row("SELECT extras FROM caches WHERE session = 'old'", [], |row| return row.get(0))
		.expect("the extras read");

	let mut extras: serde_json::Value = serde_json::from_str(&extras).expect("the extras decode");

	extras
		.as_object_mut()
		.and_then(|extras| return extras.remove("turnTimes"))
		.expect("this host keeps turn times");

	connection
		.execute("UPDATE caches SET extras = ?1 WHERE session = 'old'", [extras.to_string()])
		.expect("the extras are written");

	connection
		.execute(
			"INSERT INTO updates (session, sequence, payload) VALUES ('old', 1, ?1)",
			[r#"{"kind":"session/turn","session":"old","state":"running"}"#],
		)
		.expect("the update is written");

	drop(connection);

	let store = Arc::new(SessionStore::open(&host.database()).expect("the store opens again"));
	let stored = store.sessions().expect("the sessions read").remove(0);
	let restored = TestSession::restore(&store, stored);
	let payload: Update = serde_json::from_value(restored.snapshot().payload).expect("the snapshot decodes");
	let snapshot = snapshot_of(&payload);

	assert_eq!(snapshot.details.error, None, "the store reads");
	assert_eq!(snapshot.turn.stop_reason, Some(StopReason::HostStopped), "the turn of the log ran");
	assert_eq!(snapshot.turn_times, []);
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
	connection.pragma_update(None, "user_version", 6).expect("the version is set");
	drop(connection);

	let error = SessionStore::open(&path).err().expect("the store refuses the file");

	assert!(error.to_string().contains("version 6"), "{error}");
}

#[test]
fn a_database_of_version_4_gains_the_settings() {
	let directory = tempfile::tempdir().expect("a temporary folder");
	let path = directory.path().join("sessions.sqlite");

	drop(SessionStore::open(&path).expect("the store opens"));

	let connection = rusqlite::Connection::open(&path).expect("the file opens");

	connection
		.execute_batch("DROP TABLE settings; PRAGMA user_version = 4;")
		.expect("the database goes back to version 4");

	drop(connection);

	let store = SessionStore::open(&path).expect("the store migrates");
	let program = toml::Value::String("/opt/pi".to_owned());

	store.set_setting("pi", "program", &program).expect("the value is kept");

	assert_eq!(store.plugin_settings("pi").expect("the values read").len(), 1);
}

#[test]
fn settings_that_the_profile_keeps_survive_a_new_store_on_the_same_file() {
	let directory = tempfile::tempdir().expect("a temporary folder");
	let path = directory.path().join("sessions.sqlite");

	let arguments = toml::Value::Array(vec![toml::Value::String("--fast".to_owned())]);
	let variables: toml::Value = toml::from_str::<toml::Table>("LEVEL = \"2\"").expect("a table").into();

	let writes = [
		("pi", "arguments", arguments.clone()),
		("pi", "environment", variables.clone()),
		("pi", "ratio", toml::Value::Float(2.0)),
		("pi", "limit", toml::Value::Integer(3)),
		("claude-code", "limit", toml::Value::Integer(4)),
		("pi", "limit", toml::Value::Integer(5)),
	];

	let store = SessionStore::open(&path).expect("the store opens");

	for (plugin, key, value) in &writes {
		store.set_setting(plugin, key, value).expect("the value is kept");
	}

	store.remove_setting("claude-code", "limit").expect("the value is forgotten");
	drop(store);

	let store = SessionStore::open(&path).expect("the store opens again");
	let settings = store.settings().expect("the values read");

	let pi = BTreeMap::from([
		("arguments".to_owned(), arguments),
		("environment".to_owned(), variables),
		("limit".to_owned(), toml::Value::Integer(5)),
		("ratio".to_owned(), toml::Value::Float(2.0)),
	]);

	assert_eq!(settings, BTreeMap::from([("pi".to_owned(), pi.clone())]));
	assert_eq!(store.plugin_settings("pi").expect("the values read"), pi);
	assert_eq!(store.plugin_settings("claude-code").expect("the values read"), BTreeMap::new());
}
