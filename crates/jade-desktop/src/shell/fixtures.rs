//! Shell states that stand in for the lists of the host until `jade-client` fills them (D-0082), and one for each
//! state of the connection.

use std::path::PathBuf;
use std::sync::OnceLock;

use jade_protocol::ProtocolVersion;
use jade_protocol::Timestamp;
use jade_protocol::VersionRange;
use rune::OwnedIcon;
use rune::TextEdit;

use super::Agent;
use super::ConnectionState;
use super::LineCounts;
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

/// The moment the fixtures measure the time since the last activity from: 2026-12-17 at 12:00 UTC.
pub const NOW: Timestamp = Timestamp(1_797_508_800_000);

const MINUTE: u64 = 60_000;

/// What the search of [`searching`] holds.
pub const SEARCH: &str = "effect";

/// The mark that a plugin's `icon.svg` draws.
fn plugin_mark(cell: &'static OnceLock<OwnedIcon>, name: &str, document: &str) -> OwnedIcon {
	return cell
		.get_or_init(|| {
			return OwnedIcon::from_restricted_svg(name, document).expect("the icon of a plugin is a restricted SVG");
		})
		.clone();
}

/// Claude Code, with the mark of its plugin.
#[must_use]
pub fn claude_code() -> Agent {
	static MARK: OnceLock<OwnedIcon> = OnceLock::new();

	let mark = plugin_mark(&MARK, "claude-code", include_str!("../../../jade-plugin-claude-code/icon.svg"));

	return Agent { name: AGENT.to_owned(), icon: Some(mark.into()) };
}

/// Pi, with the mark of its plugin.
#[must_use]
pub fn pi() -> Agent {
	static MARK: OnceLock<OwnedIcon> = OnceLock::new();

	let mark = plugin_mark(&MARK, "pi", include_str!("../../../jade-plugin-pi/icon.svg"));

	return Agent { name: "Pi".to_owned(), icon: Some(mark.into()) };
}

/// `minutes` before [`NOW`].
const fn minutes_ago(minutes: u64) -> Timestamp {
	return Timestamp(NOW.0 - minutes * MINUTE);
}

const fn lines(added: u32, removed: u32) -> LineCounts {
	return LineCounts { added, removed };
}

fn session(identifier: &str, title: &str) -> SessionRow {
	return SessionRow {
		identifier: identifier.to_owned(),
		title: title.to_owned(),
		project: PROJECT.to_owned(),
		host: HOST.to_owned(),
		agent: claude_code(),
		turn: TurnState::Idle,
		settled: false,
		waiting_for_person: false,
		last_activity: Some(minutes_ago(12)),
		lines: lines(86, 40),
	};
}

fn with_project(sessions: Vec<SessionRow>) -> ShellState {
	return ShellState {
		profile: "Personal".to_owned(),
		sessions,
		projects: vec![Project { name: PROJECT.to_owned() }],
		connection: ConnectionState::Connected,
		now: NOW,
		..ShellState::default()
	};
}

/// A profile with no project.
#[must_use]
pub fn first_open() -> ShellState {
	return ShellState { connection: ConnectionState::Connected, now: NOW, ..ShellState::default() };
}

/// One session with a running turn, one idle and one settled.
#[must_use]
pub fn groups_by_state() -> ShellState {
	let running = SessionRow {
		turn: TurnState::Running,
		lines: lines(412, 0),
		..session("running", "Port the file manager to Linux")
	};

	let settled = SessionRow {
		settled: true,
		last_activity: Some(minutes_ago(24 * 60)),
		..session("settled", "Pick the engine for the Rune client")
	};

	return with_project(vec![running, session("idle", "Review the Effect 4 upgrade"), settled]);
}

/// One idle session, whose turn can start.
#[must_use]
pub fn idle_session() -> ShellState {
	return with_project(vec![session(IDLE_IDENTIFIER, "Review the Effect 4 upgrade")]);
}

/// One session, with a title, a project, a host, an agent, a time and counts of lines.
#[must_use]
pub fn row() -> ShellState {
	return with_project(vec![session("row", "Review the Effect 4 upgrade")]);
}

/// One session that changed no line and has no time yet.
#[must_use]
pub fn quiet_row() -> ShellState {
	let quiet = SessionRow {
		last_activity: None,
		lines: LineCounts::default(),
		agent: pi(),
		..session("quiet", "Sketch the settings screen")
	};

	return with_project(vec![quiet]);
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

/// One row of [`long_list`].
struct LongRow {
	project: &'static str,
	title: &'static str,
	host: &'static str,
	agent: AgentKind,
	minutes_ago: u64,
	added: u32,
	removed: u32,
	group: Group,
}

#[derive(Clone, Copy)]
enum AgentKind {
	ClaudeCode,
	Pi,
}

impl AgentKind {
	fn agent(self) -> Agent {
		return match self {
			Self::ClaudeCode => claude_code(),
			Self::Pi => pi(),
		};
	}
}

/// Where a row of [`long_list`] shows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Group {
	Active,
	Waiting,
	Working,
	Settled,
}

impl Group {
	const fn turn(self) -> TurnState {
		return match self {
			Self::Waiting | Self::Working => TurnState::Running,
			Self::Active | Self::Settled => TurnState::Idle,
		};
	}
}

const fn long_row(
	project: &'static str,
	title: &'static str,
	host: &'static str,
	agent: AgentKind,
	minutes_ago: u64,
	(added, removed): (u32, u32),
	group: Group,
) -> LongRow {
	return LongRow { project, title, host, agent, minutes_ago, added, removed, group };
}

const HOUR: u64 = 60;
const DAY: u64 = 24 * HOUR;

const LONG_LIST: [LongRow; 24] = {
	use AgentKind::ClaudeCode;
	use AgentKind::Pi;
	use Group::Active;
	use Group::Settled;
	use Group::Waiting;
	use Group::Working;

	[
		long_row("ade", "Prototype the session screen", "donnes-pc", ClaudeCode, 3, (0, 0), Waiting),
		long_row("monodrive", "Review the Effect 4 upgrade", "build-box", ClaudeCode, 12, (86, 40), Active),
		long_row("ade", "Pick the engine for the Rune client", "donnes-pc", ClaudeCode, DAY, (0, 0), Active),
		long_row("jade", "Draw the rows of the sidebar", "Local", Pi, 34, (318, 122), Active),
		long_row("rune", "Measure the text cache on a cold start", "Local", ClaudeCode, 95, (12, 3), Active),
		long_row("relate", "Explain the planner of a slow query", "build-box", Pi, 5 * HOUR, (0, 0), Active),
		long_row("website", "Rewrite the pricing page", "Local", ClaudeCode, 26 * HOUR, (204, 187), Active),
		long_row("monodrive", "Port the file manager to Linux", "donnes-pc", ClaudeCode, 112, (412, 0), Working),
		long_row("jade", "Count the lines of a diff in the host", "Local", Pi, 2, (57, 9), Working),
		long_row("rune", "Fix the caret after an emoji", "build-box", ClaudeCode, 8, (0, 14), Working),
		long_row("ade", "Wire the composer to the agent", "donnes-pc", ClaudeCode, 1, (0, 0), Waiting),
		long_row("relate", "Add a vector index to the graph", "Local", ClaudeCode, 3 * DAY, (1_204, 310), Active),
		long_row("website", "Compress the hero images", "Local", Pi, 9 * DAY, (0, 2), Active),
		long_row("monodrive", "Sync the thumbnails in the background", "build-box", ClaudeCode, 44, (73, 18), Active),
		long_row("jade", "Show the state of the connection", "Local", ClaudeCode, 2 * DAY, (141, 66), Settled),
		long_row("rune", "Ship the Playground stories", "Local", Pi, 4 * DAY, (512, 98), Settled),
		long_row("ade", "Use the words of the glossary", "donnes-pc", ClaudeCode, 15 * DAY, (33, 33), Settled),
		long_row("monodrive", "Drop the old upload queue", "build-box", ClaudeCode, 6 * DAY, (0, 940), Settled),
		long_row("jade", "Generate the Reicon icons", "Local", ClaudeCode, DAY, (2_310, 41), Settled),
		long_row("relate", "Document the markdown mode", "Local", Pi, 40 * DAY, (88, 12), Settled),
		long_row("website", "Move the blog to the new theme", "Local", ClaudeCode, 8 * DAY, (640, 702), Settled),
		long_row("rune", "Bisect the flicker on resize", "build-box", ClaudeCode, 5 * DAY, (6, 6), Settled),
		long_row("ade", "Try a third layout for focus mode", "donnes-pc", Pi, 12 * DAY, (0, 0), Settled),
		long_row("jade", "Plan the session view", "Local", ClaudeCode, 20 * DAY, (24, 0), Settled),
	]
};

/// A profile with many sessions over several projects, hosts and agents, in every group.
#[must_use]
pub fn long_list() -> ShellState {
	let sessions = LONG_LIST
		.iter()
		.enumerate()
		.map(|(index, row)| {
			return SessionRow {
				identifier: format!("long-{index}"),
				title: row.title.to_owned(),
				project: row.project.to_owned(),
				host: row.host.to_owned(),
				agent: row.agent.agent(),
				turn: row.group.turn(),
				settled: row.group == Group::Settled,
				waiting_for_person: row.group == Group::Waiting,
				last_activity: Some(minutes_ago(row.minutes_ago)),
				lines: lines(row.added, row.removed),
			};
		})
		.collect();

	let mut projects: Vec<Project> = Vec::with_capacity(LONG_LIST.len());

	for row in &LONG_LIST {
		if !projects.iter().any(|known| known.name == row.project) {
			projects.push(Project { name: row.project.to_owned() });
		}
	}

	return ShellState { projects, ..with_project(sessions) };
}

/// The long list with a search typed in the field, which keeps the rows whose title or project holds it.
#[must_use]
pub fn searching() -> ShellState {
	return ShellState { search: TextEdit::new(SEARCH), ..long_list() };
}

fn with_connection(connection: ConnectionState) -> ShellState {
	return ShellState { connection, ..first_open() };
}

/// The application looks for a host, or waits for the one that it started.
#[must_use]
pub fn connecting() -> ShellState {
	return with_connection(ConnectionState::Connecting);
}

/// The application lost its host, and tries again.
#[must_use]
pub fn reconnecting() -> ShellState {
	return with_connection(ConnectionState::Reconnecting);
}

/// A host that speaks versions 2 to 3 of the protocol, and an application that speaks version 1.
#[must_use]
pub fn version_not_supported() -> ShellState {
	let version = |number| return ProtocolVersion(number);

	return with_connection(ConnectionState::VersionNotSupported {
		application: VersionRange { minimum: version(1), maximum: version(1) },
		host: VersionRange { minimum: version(2), maximum: version(3) },
	});
}

/// The host that the application started exited at once.
#[must_use]
pub fn host_did_not_start() -> ShellState {
	return with_connection(ConnectionState::HostDidNotStart {
		reason: "jade: a host is already running for the state directory /Users/person/.local/state/jade".to_owned(),
		log_file: Some(PathBuf::from("/Users/person/.local/state/jade/logs/host.log")),
	});
}
