//! A host that serves the lists of a profile from memory, on a real socket, and a window without a screen that the
//! controller fills.

use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::time::Duration;

use jade_client::Client;
use jade_host::socket::Router;
use jade_host::socket::Server;
use jade_host::socket::Topic;
use jade_host::socket::UnixSocketListener;
use jade_host::socket::add_method;
use jade_host::state::StateDirectory;
use jade_protocol::Agent;
use jade_protocol::Project;
use jade_protocol::Session;
use jade_protocol::Update;
use jade_protocol::method::AgentList;
use jade_protocol::method::AgentListResult;
use jade_protocol::method::NoError;
use jade_protocol::method::ProjectList;
use jade_protocol::method::ProjectListResult;
use jade_protocol::method::SessionList;
use jade_protocol::method::SessionListResult;
use rune::Env;
use rune::Runtime;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tokio::time::sleep;

use crate::controller::control;
use crate::host::tests::support::PATIENCE;
use crate::host::tests::support::TestResult;
use crate::host::tests::support::configuration;
use crate::shell::ShellState;
use crate::shell::application;

const SIZE: (f32, f32) = (1120.0, 760.0);

/// The lists that the client recorded from a host (T-0041).
pub const RECORDED_SESSIONS: &str = include_str!("../../../../jade-client/src/lists/tests/fixtures/session-list.json");
pub const RECORDED_AGENTS: &str = include_str!("../../../../jade-client/src/lists/tests/fixtures/agent-list.json");
pub const RECORDED_PROJECTS: &str = include_str!("../../../../jade-client/src/lists/tests/fixtures/project-list.json");
pub const RECORDED_WORKING: &str =
	include_str!("../../../../jade-client/src/lists/tests/fixtures/index-session-working.json");

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
	return mutex.lock().unwrap_or_else(PoisonError::into_inner);
}

/// What the host holds: the lists, and the topics whose updates keep a client's lists current.
#[derive(Default)]
struct Held {
	index: Topic,
	agents_topic: Topic,
	projects_topic: Topic,
	sessions: Mutex<Vec<Session>>,
	agents: Mutex<Vec<Agent>>,
	projects: Mutex<Vec<Project>>,
}

/// A host that serves from memory. Clones share what it holds.
#[derive(Clone, Default)]
pub struct Host {
	held: Arc<Held>,
}

impl Host {
	/// A host with the lists that the client recorded.
	pub fn recorded() -> Result<Self, Box<dyn Error>> {
		let host = Self::default();
		let sessions: SessionListResult = serde_json::from_str(RECORDED_SESSIONS)?;
		let agents: AgentListResult = serde_json::from_str(RECORDED_AGENTS)?;
		let projects: ProjectListResult = serde_json::from_str(RECORDED_PROJECTS)?;

		*lock(&host.held.sessions) = sessions.sessions;
		*lock(&host.held.agents) = agents.agents;
		*lock(&host.held.projects) = projects.projects;

		return Ok(host);
	}

	/// Starts serving on the socket of the state directory. Each call is a new run of the host, as after a restart.
	pub fn serve(&self, state_directory: &Path) -> Result<Serving, Box<dyn Error>> {
		let state = StateDirectory::open(state_directory)?;
		let listener = UnixSocketListener::bind_in(&state)?;
		let server = Server::new(self.router());

		let task = tokio::spawn(async move {
			let _ = server.serve(listener).await;
		});

		return Ok(Serving { task });
	}

	/// Adds a session to the index, or replaces the one with its identifier, and tells the clients.
	pub fn upsert_session(&self, session: Session) -> TestResult {
		let mut sessions = lock(&self.held.sessions);

		match sessions.iter_mut().find(|held| return held.identifier == session.identifier) {
			Some(held) => *held = session.clone(),
			None => sessions.push(session.clone()),
		}

		// Under the lock, so that a list asked for in between holds the sequence number it reflects.
		self.held.index.publish(serde_json::to_value(Update::IndexSession(session))?);
		drop(sessions);

		return Ok(());
	}

	fn router(&self) -> Router {
		let router = Router::new()
			.topic("index", self.held.index.clone())
			.topic("agents", self.held.agents_topic.clone())
			.topic("projects", self.held.projects_topic.clone());

		let router = add_method::<SessionList, _, _, _, _>(router, self, |host, _| async move {
			let sessions = lock(&host.held.sessions);

			return Ok::<_, NoError>(SessionListResult {
				sessions: sessions.clone(),
				sequence: host.held.index.latest_sequence(),
			});
		});

		let router = add_method::<AgentList, _, _, _, _>(router, self, |host, _| async move {
			let agents = lock(&host.held.agents);

			return Ok::<_, NoError>(AgentListResult {
				agents: agents.clone(),
				sequence: host.held.agents_topic.latest_sequence(),
			});
		});

		return add_method::<ProjectList, _, _, _, _>(router, self, |host, _| async move {
			let projects = lock(&host.held.projects);

			return Ok::<_, NoError>(ProjectListResult {
				projects: projects.clone(),
				sequence: host.held.projects_topic.latest_sequence(),
			});
		});
	}
}

/// A run of the host. Dropping it ends the run as a crash does.
pub struct Serving {
	task: JoinHandle<()>,
}

impl Drop for Serving {
	fn drop(&mut self) {
		self.task.abort();
	}
}

/// The window without a screen, with a controller that fills it from a host.
pub struct Window {
	pub runtime: Runtime<ShellState>,
	controller: JoinHandle<()>,
	seconds: f64,
}

impl Window {
	/// Opens the window on `state`, and starts a controller on the host of the state directory.
	pub fn open(state: ShellState, state_directory: &Path) -> Self {
		let application = application().with_state(state);
		let shell = application.handle();
		let mut runtime = application.headless_runtime(SIZE, Env::new(true, 1.0));
		let client = Client::start(configuration(state_directory));
		let controller = tokio::spawn(control(client, shell));

		runtime.frame(0.0);

		return Self { runtime, controller, seconds: 0.0 };
	}

	/// Draws frames until `done` holds, and fails after [`PATIENCE`] with `what` in the message.
	// A window is not `Send`, as a real one stays on its thread. The tests run on a current-thread runtime, so the
	// future never leaves the test's thread.
	#[allow(clippy::future_not_send)]
	pub async fn until(&mut self, what: &str, done: impl Fn(&Runtime<ShellState>) -> bool) -> TestResult {
		let deadline = Instant::now() + PATIENCE;

		while !done(&self.runtime) {
			if Instant::now() > deadline {
				return Err(format!("the window never showed {what}").into());
			}

			sleep(Duration::from_millis(10)).await;

			self.seconds += 0.01;
			self.runtime.frame(self.seconds);
		}

		return Ok(());
	}
}

impl Drop for Window {
	fn drop(&mut self) {
		self.controller.abort();
	}
}
