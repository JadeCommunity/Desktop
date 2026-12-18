use super::ConnectionState;
use super::Project;
use super::SessionGroup;
use super::SessionRow;
use super::TurnState;

/// What the shell draws: the rows of the sidebar, the projects and the state of the connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellState {
	/// The name of the profile whose sessions the sidebar lists.
	pub profile: String,

	pub sessions: Vec<SessionRow>,

	pub projects: Vec<Project>,

	pub connection: ConnectionState,

	/// The groups that the person folded. Settled starts folded.
	pub folded: Vec<SessionGroup>,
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
		};
	}
}

impl ShellState {
	/// The sessions that show under `group`, in the order of the list.
	pub fn sessions_in(&self, group: SessionGroup) -> impl Iterator<Item = &SessionRow> {
		return self.sessions.iter().filter(move |session| session.group() == group);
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

	fn set_turn(&mut self, identifier: &str, turn: TurnState) -> bool {
		let Some(session) = self.sessions.iter_mut().find(|session| session.identifier == identifier) else {
			return false;
		};

		session.turn = turn;

		return true;
	}
}
