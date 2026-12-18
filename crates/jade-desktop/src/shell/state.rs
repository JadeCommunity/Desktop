use jade_client::Listing;
use jade_client::SessionReading;
use jade_protocol::AgentIdentifier;
use jade_protocol::Project;
use jade_protocol::ProjectIdentifier;
use jade_protocol::Session;
use jade_protocol::SessionIdentifier;
use jade_protocol::Timestamp;
use rune::TextEdit;

use super::Agent;
use super::ConnectionState;
use super::Intent;
use super::MainView;
use super::NewSessionPhase;
use super::OpenSession;
use super::Outbox;
use super::Reply;
use super::SessionGroup;
use super::session_title;
use super::system_now;

/// How much the clock of the rows may lag behind: they read the time since the last activity in whole minutes.
const CLOCK_STEP_MILLISECONDS: u64 = 30_000;

/// What the shell draws: the rows of the sidebar, the projects, the agents, the search and the state of the
/// connection.
///
/// The sessions, projects and agents mirror the lists of the host (D-0082), and refer to one another by identifier,
/// so a renamed project shows its new name on every row at once.
#[derive(Debug)]
pub struct ShellState {
	/// The name of the profile whose sessions the sidebar lists.
	pub profile: String,

	/// The sessions of the index, in the order of the host's list.
	pub sessions: Vec<Session>,

	pub projects: Vec<Project>,

	pub agents: Vec<Agent>,

	pub connection: ConnectionState,

	/// The groups that the person folded. Settled starts folded.
	pub folded: Vec<SessionGroup>,

	/// What the person typed in the search field of the sidebar. The sidebar lists the rows whose title or project
	/// holds it.
	pub search: TextEdit,

	/// The moment the rows measure the time since their last activity from.
	pub now: Timestamp,

	/// What the main area shows.
	pub main: MainView,

	/// Where the intents of the person go.
	pub outbox: Outbox,
}

impl Default for ShellState {
	/// The first open: the Default profile with no project and no session, before the host answers.
	fn default() -> Self {
		return Self {
			profile: "Default".to_owned(),
			sessions: Vec::new(),
			projects: Vec::new(),
			agents: Vec::new(),
			connection: ConnectionState::Connecting,
			folded: vec![SessionGroup::Settled],
			search: TextEdit::default(),
			now: system_now(),
			main: MainView::Empty,
			outbox: Outbox::default(),
		};
	}
}

impl ShellState {
	/// Whether the person searches for something.
	#[must_use]
	pub fn is_searching(&self) -> bool {
		return !self.search.text.trim().is_empty();
	}

	/// The sessions that show under `group` and match the search, in the order of the list.
	pub fn sessions_in(&self, group: SessionGroup) -> impl Iterator<Item = &Session> {
		let query = self.query();

		return self
			.sessions
			.iter()
			.filter(move |session| SessionGroup::of(session) == group && self.matches(session, &query));
	}

	#[must_use]
	pub fn is_folded(&self, group: SessionGroup) -> bool {
		return self.folded.contains(&group);
	}

	/// Folds the group when it is open and opens it when it is folded.
	pub fn toggle_fold(&mut self, group: SessionGroup) {
		let Some(index) = self.folded.iter().position(|folded| *folded == group) else {
			self.folded.push(group);

			return;
		};

		self.folded.remove(index);
	}

	/// The project with this identifier, or `None` before the list of projects holds it.
	#[must_use]
	pub fn project(&self, identifier: &ProjectIdentifier) -> Option<&Project> {
		return self.projects.iter().find(|project| project.identifier == *identifier);
	}

	/// The agent with this identifier, or `None` before the list of agents holds it.
	#[must_use]
	pub fn agent(&self, identifier: &AgentIdentifier) -> Option<&Agent> {
		return self.agents.iter().find(|agent| agent.identifier == *identifier);
	}

	/// The name of the project that `session` belongs to, or nothing before the list of projects holds it.
	#[must_use]
	pub fn project_name(&self, session: &Session) -> &str {
		return self.project(&session.project).map_or("", |project| project.name.as_str());
	}

	pub fn show_connection(&mut self, connection: ConnectionState) {
		self.connection = connection;
	}

	/// Takes the sessions of the index, as the host's list has them now.
	pub fn show_sessions(&mut self, listing: Listing<Session>) {
		self.sessions = listing.entries;
	}

	/// Takes the projects, as the host's list has them now.
	pub fn show_projects(&mut self, listing: Listing<Project>) {
		self.projects = listing.entries;
	}

	/// Takes the agents, as the host's list has them now, and reads the mark of each.
	pub fn show_agents(&mut self, listing: Listing<jade_protocol::Agent>) {
		self.agents = listing.entries.into_iter().map(Agent::from).collect();
	}

	/// The session that the main area shows, if one is open.
	#[must_use]
	pub fn open_session(&self) -> Option<&OpenSession> {
		return match &self.main {
			MainView::Session(open) => Some(open),
			MainView::Empty | MainView::NewSession(_) => None,
		};
	}

	/// Shows the session in the main area, and asks the controller to follow it. The one way a session opens.
	pub fn open(&mut self, identifier: SessionIdentifier) {
		if self.open_session().is_some_and(|open| return open.identifier == identifier) {
			return;
		}

		self.main = MainView::Session(Box::new(OpenSession::new(identifier.clone())));
		self.outbox.send(Intent::Open(identifier));
	}

	/// Takes the state of the open session, as `jade-client` keeps it now. A reading of a session that is no longer
	/// open is dropped.
	pub fn show_reading(&mut self, identifier: &SessionIdentifier, reading: SessionReading) {
		let MainView::Session(open) = &mut self.main else {
			return;
		};

		if open.identifier == *identifier {
			open.reading = reading;
		}
	}

	/// Applies how the host answered an intent.
	pub fn receive(&mut self, reply: Reply) {
		match reply {
			Reply::Opened { session, result } => {
				let MainView::Session(open) = &mut self.main else {
					return;
				};

				if open.identifier == session {
					open.notice = result.err().map(|refusal| return refusal.words);
				}
			}
			Reply::Created(Ok(session)) => self.created(session),
			Reply::ProjectAdded(Ok(project)) => self.project_added(project),
			Reply::Created(Err(refusal)) | Reply::ProjectAdded(Err(refusal)) => {
				if let MainView::NewSession(new) = &mut self.main {
					new.phase = NewSessionPhase::Failed(refusal);
				}
			}
		}
	}

	/// Moves the clock of the rows to `now`, and returns whether the view must draw again.
	///
	/// The clock moves only when the rows could read another time, so most ticks change nothing.
	pub const fn tick(&mut self, now: Timestamp) -> bool {
		if now.0.saturating_sub(self.now.0) < CLOCK_STEP_MILLISECONDS {
			return false;
		}

		self.now = now;

		return true;
	}

	/// The search in lower case, without the spaces around it.
	fn query(&self) -> String {
		return self.search.text.trim().to_lowercase();
	}

	/// Whether the title or the project of `session` holds `query`, which is in lower case. Every session matches an
	/// empty query.
	fn matches(&self, session: &Session, query: &str) -> bool {
		if query.is_empty() {
			return true;
		}

		return [session_title(session), self.project_name(session)]
			.into_iter()
			.any(|field| field.to_lowercase().contains(query));
	}
}
