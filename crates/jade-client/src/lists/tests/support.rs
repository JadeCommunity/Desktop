use crate::Entry;
use crate::List;
use crate::Listing;
use crate::connection::tests::support::TestResult;
use crate::connection::tests::support::within;
use jade_host::socket::Router;
use jade_host::socket::Server;
use jade_host::socket::Topic as HostTopic;
use jade_host::socket::UnixSocketListener;
use jade_host::state::StateDirectory;
use jade_protocol::RunIdentifier;
use jade_protocol::Update;
use serde_json::Value;
use serde_json::json;
use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use tokio::task::JoinHandle;

pub const SESSION_LIST: &str = include_str!("fixtures/session-list.json");
pub const AGENT_LIST: &str = include_str!("fixtures/agent-list.json");
pub const PROJECT_LIST: &str = include_str!("fixtures/project-list.json");
pub const SETTING_LIST: &str = include_str!("fixtures/setting-list.json");
pub const SESSION_LIST_AFTER_RESTART: &str = include_str!("fixtures/session-list-after-restart.json");
pub const AGENT_LIST_AFTER_RESTART: &str = include_str!("fixtures/agent-list-after-restart.json");
pub const PROJECT_LIST_AFTER_RESTART: &str = include_str!("fixtures/project-list-after-restart.json");
pub const SESSION_WORKING: &str = include_str!("fixtures/index-session-working.json");
pub const SESSION_ACTIVE: &str = include_str!("fixtures/index-session-active.json");
pub const SESSION_WAITING: &str = include_str!("fixtures/index-session-waiting.json");
pub const SESSION_SETTLED: &str = include_str!("fixtures/index-session-settled.json");
pub const SESSION_NEW: &str = include_str!("fixtures/index-session-new.json");
pub const SESSION_REMOVED: &str = include_str!("fixtures/index-session-removed.json");
pub const INDEX_SNAPSHOT: &str = include_str!("fixtures/index-snapshot.json");
pub const AGENT_INSTALLED: &str = include_str!("fixtures/agents-agent-installed.json");
pub const PROJECT_ADDED: &str = include_str!("fixtures/projects-project-added.json");
pub const PROJECT_REMOVED: &str = include_str!("fixtures/projects-project-removed.json");
pub const SETTINGS_CHANGED: &str = include_str!("fixtures/settings-plugin-changed.json");

pub fn value(recorded: &str) -> Result<Value, serde_json::Error> {
	return serde_json::from_str(recorded);
}

pub fn update(recorded: &str) -> Result<Update, serde_json::Error> {
	return serde_json::from_str(recorded);
}

/// What an update that was recorded does to a list of `Item`.
pub fn change<Item>(recorded: &str) -> Result<crate::Change<Item>, serde_json::Error>
where
	Item: Entry,
{
	return Ok(Item::change(update(recorded)?));
}

/// One list of the host: the entries it returns, and the topic that carries
/// their updates. The two change together, so that the list always reflects
/// the sequence number it returns.
pub struct Feed {
	pub topic: HostTopic,
	member: &'static str,

	/// The member that tells two entries apart.
	key: &'static str,

	entries: Mutex<Vec<Value>>,

	/// How many times a client asked for the list.
	pub requests: AtomicUsize,
}

impl Feed {
	/// A feed that holds the entries of a recorded list. The topic starts at
	/// the recorded sequence number, with updates of a kind that no client
	/// knows, so that the list and the topic agree. The entries are told apart
	/// by their member `key`.
	pub fn new(
		member: &'static str,
		key: &'static str,
		recorded: &str,
		retention: usize,
	) -> Result<Arc<Self>, Box<dyn Error>> {
		let list = value(recorded)?;
		let entries = list[member].as_array().ok_or("the recorded list has no entries")?.clone();
		let sequence = list["sequence"].as_u64().ok_or("the recorded list has no sequence")?;

		let topic = HostTopic::with_retention(retention);

		for _ in 0..sequence {
			topic.publish(json!({ "kind": format!("{member}/recorded") }));
		}

		return Ok(Arc::new(Self { topic, member, key, entries: Mutex::new(entries), requests: AtomicUsize::new(0) }));
	}

	/// The result of the list method.
	pub fn list(&self) -> Value {
		self.requests.fetch_add(1, Ordering::SeqCst);

		let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner).clone();

		return json!({ self.member: entries, "sequence": self.topic.latest_sequence() });
	}

	/// Changes the entries and publishes `payload` as one step, so that the
	/// list always reflects the sequence number it returns.
	pub fn publish(&self, payload: Value, change: impl FnOnce(&mut Vec<Value>) -> TestResult) -> TestResult {
		let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);

		change(&mut entries)?;
		self.topic.publish(payload);

		// Held until here on purpose: a list that is asked for in between would
		// return the new entries with the old sequence number.
		drop(entries);

		return Ok(());
	}

	/// Publishes an update that adds or replaces the entry it carries.
	pub fn upsert(&self, recorded: &str) -> TestResult {
		let payload = value(recorded)?;

		let mut entry = payload.as_object().ok_or("the update is not an object")?.clone();
		entry.remove("kind");
		let entry = Value::Object(entry);

		return self.publish(payload, |entries| {
			match entries.iter_mut().find(|held| return held[self.key] == entry[self.key]) {
				Some(held) => *held = entry,
				None => entries.push(entry),
			}

			return Ok(());
		});
	}

	/// Publishes an update that removes the entry named in the member `member`.
	pub fn remove(&self, recorded: &str, member: &str) -> TestResult {
		let payload = value(recorded)?;
		let removed = payload[member].clone();

		return self.publish(payload, |entries| {
			entries.retain(|held| return held["identifier"] != removed);

			return Ok(());
		});
	}

	/// Publishes a snapshot that carries the entries in its own member.
	pub fn replace(&self, recorded: &str) -> TestResult {
		let payload = value(recorded)?;
		let snapshot = payload[self.member].as_array().ok_or("the snapshot has no entries")?.clone();

		return self.publish(payload, |entries| {
			*entries = snapshot;

			return Ok(());
		});
	}
}

/// A host that serves the four lists and their topics, with the entries of
/// recorded lists. It serves on the socket of a state directory, as
/// `TestHost` of the connection tests does.
pub struct ListHost {
	pub sessions: Arc<Feed>,
	pub agents: Arc<Feed>,
	pub projects: Arc<Feed>,
	pub settings: Arc<Feed>,
	pub run: RunIdentifier,
	server: Option<Server>,
	task: Option<JoinHandle<()>>,
}

impl ListHost {
	pub fn new(retention: usize, sessions: &str, agents: &str, projects: &str) -> Result<Self, Box<dyn Error>> {
		let sessions = Feed::new("sessions", "identifier", sessions, retention)?;
		let agents = Feed::new("agents", "identifier", agents, retention)?;
		let projects = Feed::new("projects", "identifier", projects, retention)?;
		let settings = Feed::new("plugins", "plugin", SETTING_LIST, retention)?;

		let router = Router::new()
			.topic("index", sessions.topic.clone())
			.topic("agents", agents.topic.clone())
			.topic("projects", projects.topic.clone())
			.topic("settings", settings.topic.clone())
			.query("session/list", answer(&sessions))
			.query("agent/list", answer(&agents))
			.query("project/list", answer(&projects))
			.query("setting/list", answer(&settings))
			.query("echo", |parameters| async move { Ok(parameters.unwrap_or(Value::Null)) });

		let server = Server::new(router);

		return Ok(Self {
			sessions,
			agents,
			projects,
			settings,
			run: server.run().clone(),
			server: Some(server),
			task: None,
		});
	}

	/// A host with the first recorded lists, whose topics keep the last
	/// `retention` updates.
	pub fn recorded(retention: usize) -> Result<Self, Box<dyn Error>> {
		return Self::new(retention, SESSION_LIST, AGENT_LIST, PROJECT_LIST);
	}

	/// A host with the recorded lists of a host that started again.
	pub fn recorded_after_restart() -> Result<Self, Box<dyn Error>> {
		return Self::new(1024, SESSION_LIST_AFTER_RESTART, AGENT_LIST_AFTER_RESTART, PROJECT_LIST_AFTER_RESTART);
	}

	/// Starts listening on the socket of the state directory.
	pub fn serve(&mut self, state_directory: &Path) -> TestResult {
		let server = self.server.take().ok_or("the host already serves")?;

		let state = StateDirectory::open(state_directory)?;
		let listener = UnixSocketListener::bind_in(&state)?;

		self.task = Some(tokio::spawn(async move {
			let _ = server.serve(listener).await;
		}));

		return Ok(());
	}

	/// Stops the host as a crash does: the connections close, and the socket
	/// goes away with the listener.
	pub async fn stop(&mut self) {
		let Some(task) = self.task.take() else {
			return;
		};

		task.abort();

		// Waits until the listener is dropped.
		let _ = task.await;
	}
}

impl Drop for ListHost {
	fn drop(&mut self) {
		if let Some(task) = &self.task {
			task.abort();
		}
	}
}

fn answer(
	feed: &Arc<Feed>,
) -> impl Fn(Option<Value>) -> std::future::Ready<Result<Value, jade_protocol::ErrorObject>> + Send + Sync + use<> {
	let feed = Arc::clone(feed);

	return move |_| return std::future::ready(Ok(feed.list()));
}

/// Waits until the listing satisfies `predicate`, and returns it.
pub async fn until<Item>(
	list: &List<Item>,
	predicate: impl FnMut(&Listing<Item>) -> bool,
) -> Result<Listing<Item>, Box<dyn Error>>
where
	Item: Entry,
{
	let mut receiver = list.watch();
	let listing = within(receiver.wait_for(predicate)).await??.clone();

	return Ok(listing);
}
