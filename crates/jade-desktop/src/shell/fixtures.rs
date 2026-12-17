//! Shell states that stand in for the lists of the host until `jade-client` fills them (D-0082).

use super::ConnectionState;
use super::Project;
use super::SessionRow;
use super::ShellState;
use super::TurnState;

/// The project of the fixtures.
pub const PROJECT: &str = "monodrive";

/// The host of the fixtures.
pub const HOST: &str = "Local";

/// The agent of the fixtures.
pub const AGENT: &str = "Claude Code";

/// The identifier of the session of [`idle_session`].
pub const IDLE_IDENTIFIER: &str = "idle";

fn session(identifier: &str, title: &str) -> SessionRow {
	return SessionRow {
		identifier: identifier.to_owned(),
		title: title.to_owned(),
		project: PROJECT.to_owned(),
		host: HOST.to_owned(),
		agent: AGENT.to_owned(),
		turn: TurnState::Idle,
		settled: false,
		waiting_for_person: false,
	};
}

fn with_project(sessions: Vec<SessionRow>) -> ShellState {
	return ShellState { sessions, projects: vec![Project { name: PROJECT.to_owned() }], ..ShellState::default() };
}

/// A profile with no project.
#[must_use]
pub fn first_open() -> ShellState {
	return ShellState::default();
}

/// One session with a running turn, one idle and one settled.
#[must_use]
pub fn groups_by_state() -> ShellState {
	let running = SessionRow { turn: TurnState::Running, ..session("running", "Port the file manager to Linux") };
	let settled = SessionRow { settled: true, ..session("settled", "Pick the engine for the Rune client") };

	return with_project(vec![running, session("idle", "Review the Effect 4 upgrade"), settled]);
}

/// One idle session, whose turn can start.
#[must_use]
pub fn idle_session() -> ShellState {
	return with_project(vec![session(IDLE_IDENTIFIER, "Review the Effect 4 upgrade")]);
}

/// One session, with a title, a project, a host and an agent.
#[must_use]
pub fn row() -> ShellState {
	return with_project(vec![session("row", "Review the Effect 4 upgrade")]);
}

/// A running turn that waits on a permission request, and a running turn that does not.
#[must_use]
pub fn waiting_for_person() -> ShellState {
	let waiting = SessionRow {
		turn: TurnState::Running,
		waiting_for_person: true,
		..session("waiting", "Delete the build directory")
	};
	let running = SessionRow { turn: TurnState::Running, ..session("running", "Port the file manager to Linux") };

	return with_project(vec![waiting, running]);
}

/// A profile whose sessions cannot be listed because no host answers.
#[must_use]
pub fn host_not_reachable() -> ShellState {
	return ShellState { connection: ConnectionState::HostNotReachable, ..first_open() };
}
