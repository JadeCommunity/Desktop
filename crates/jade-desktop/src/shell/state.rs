use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use jade_protocol::Timestamp;
use rune::TextEdit;

use super::ConnectionState;
use super::Project;
use super::SessionGroup;
use super::SessionRow;
use super::TurnState;

/// What the shell draws: the rows of the sidebar, the projects, the search and the state of the connection.
#[derive(Clone, Debug, PartialEq)]
pub struct ShellState {
	/// The name of the profile whose sessions the sidebar lists.
	pub profile: String,

	pub sessions: Vec<SessionRow>,

	pub projects: Vec<Project>,

	pub connection: ConnectionState,

	/// The groups that the person folded. Settled starts folded.
	pub folded: Vec<SessionGroup>,

	/// What the person typed in the search field of the sidebar. The sidebar lists the rows whose title or project
	/// holds it.
	pub search: TextEdit,

	/// The moment the rows measure the time since their last activity from.
	pub now: Timestamp,
}

impl Default for ShellState {
	/// The first open: the Default profile with no project and no session, before the host answers.
	fn default() -> Self {
		return Self {
			profile: "Default".to_owned(),
			sessions: Vec::new(),
			projects: Vec::new(),
			connection: ConnectionState::Connecting,
			folded: vec![SessionGroup::Settled],
			search: TextEdit::default(),
			now: system_now(),
		};
	}
}

/// The system clock as a timestamp. A clock set before 1970 reads as the epoch.
fn system_now() -> Timestamp {
	let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();

	return Timestamp(u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX));
}

impl ShellState {
	/// Whether the person searches for something.
	#[must_use]
	pub fn is_searching(&self) -> bool {
		return !self.search.text.trim().is_empty();
	}

	/// The sessions that show under `group` and match the search, in the order of the list.
	pub fn sessions_in(&self, group: SessionGroup) -> impl Iterator<Item = &SessionRow> {
		let query = self.query();

		return self
			.sessions
			.iter()
			.filter(move |session| session.group() == group && session.matches(&query));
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

	/// A turn of the session starts. Returns `false` when no session has that identifier.
	pub fn start_turn(&mut self, identifier: &str) -> bool {
		return self.set_turn(identifier, TurnState::Running);
	}

	/// The turn of the session ends. Returns `false` when no session has that identifier.
	pub fn end_turn(&mut self, identifier: &str) -> bool {
		return self.set_turn(identifier, TurnState::Idle);
	}

	/// The search in lower case, without the spaces around it.
	fn query(&self) -> String {
		return self.search.text.trim().to_lowercase();
	}

	fn set_turn(&mut self, identifier: &str, turn: TurnState) -> bool {
		let Some(session) = self.sessions.iter_mut().find(|session| session.identifier == identifier) else {
			return false;
		};

		session.turn = turn;

		return true;
	}
}
