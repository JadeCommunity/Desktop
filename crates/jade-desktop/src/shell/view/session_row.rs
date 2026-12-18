use jade_protocol::Session;
use jade_protocol::SessionState;
use jade_protocol::Timestamp;
use rune::Color;
use rune::Current;
use rune::El;
use rune::Tx;
use rune::col;
use rune::el;
use rune::icon;
use rune::row;
use rune::text;

use crate::components::Spinner;
use crate::icons::generated::REICON_ALERT_CIRCLE_FILLED;
use crate::icons::generated::REICON_MONITOR;
use crate::shell::LOCAL_HOST;
use crate::shell::ShellState;
use crate::shell::age;
use crate::shell::session_title;
use crate::theme::Theme;

/// What a screen reader hears for the mark of a session that waits.
const WAITING_LABEL: &str = "Waiting for you";

/// What a screen reader hears for the spinner of a running turn.
const WORKING_LABEL: &str = "Working";

/// The minus sign of the count of removed lines, which lines up with the plus sign where a hyphen would not.
const MINUS: &str = "\u{2212}";

/// One session in three lines (D-0091): the project's letter mark, its name and the time since the last activity;
/// the title; the host, the added and removed lines and the agent's mark. The mark that the session waits for the
/// person, or the spinner of its running turn, takes the place of the time.
///
/// The project and the agent are looked up by identifier in `state`. A press opens the session.
pub fn session_row(session: &Session, state: &ShellState, theme: &Theme) -> El {
	let colors = &theme.colors;
	let typography = &theme.typography;
	let spacing = &theme.spacing;
	let line_height = typography.caption.line_px();
	let identifier = session.identifier.as_str();
	let part = |name: &str| return ["session/", identifier, "/", name].concat();
	let project = state.project_name(session);
	let agent = state.agent(&session.agent);

	let first_line = row()
		.key(part("first-line"))
		.w_full()
		.h(line_height)
		.gap(spacing.small)
		.items_center()
		.child(project_mark(project, theme).key(part("project-mark")))
		.child(
			text(project)
				.font(typography.caption)
				.color(colors.text_secondary)
				.truncate()
				.grow(1.0)
				.shrink(),
		)
		.child({
			let (name, status) = status(session, state.now, theme);

			status.key(part(name))
		});

	let title = text(session_title(session))
		.key(part("title"))
		.font(typography.body)
		.color(colors.text_primary)
		.truncate()
		.w_full();

	let third_line = row()
		.key(part("third-line"))
		.w_full()
		.h(line_height)
		.gap(spacing.small)
		.items_center()
		.child(
			icon(&REICON_MONITOR, theme.sizes.row_icon)
				.key(part("host-icon"))
				.color(colors.text_tertiary),
		)
		.child(
			text(LOCAL_HOST)
				.font(typography.caption)
				.color(colors.text_tertiary)
				.truncate()
				.grow(1.0)
				.shrink(),
		)
		.children(line_counts(session, theme).map(|counts| return counts.key(part("lines"))))
		.children(agent.and_then(|agent| agent.icon.clone()).map(|mark| {
			return icon(mark, theme.sizes.row_icon).key(part("agent")).color(colors.text_primary);
		}));

	let agent_name = agent.map_or("", |agent| agent.name.as_str());
	let open = state
		.open_session()
		.is_some_and(|open| return open.identifier == session.identifier);

	let opening = session.identifier.clone();

	let row = col()
		.key(["session/", identifier].concat())
		.role("listitem")
		.label([session_title(session), project, LOCAL_HOST, agent_name].join(", "))
		.description(description(session, state.now))
		.w_full()
		.h(theme.sizes.session_row_height)
		.px(spacing.small)
		.py(spacing.small)
		.radius(theme.radii.medium)
		.fill(row_fill(open, theme))
		.hover_fill(colors.background_surface)
		.on_press(move |state: &mut ShellState, _: &mut Tx| state.open(opening.clone()))
		.child(first_line.a11y_hidden())
		.child(title.a11y_hidden())
		.child(third_line.a11y_hidden());

	if open {
		return row.current(Current::True);
	}

	return row;
}

/// The open session steps up from the sidebar.
const fn row_fill(open: bool, theme: &Theme) -> Color {
	if open {
		return theme.colors.background_raised;
	}

	return theme.colors.background_sidebar;
}

/// A small square in the project's colour, with the first letter of its name.
fn project_mark(project: &str, theme: &Theme) -> El {
	let letter: String = project.chars().take(1).flat_map(char::to_uppercase).collect();
	let side = theme.sizes.row_icon;

	return el()
		.size(side, side)
		.radius(theme.radii.extra_small)
		.fill(theme.colors.project_mark(project))
		.center()
		.child(text(letter).font(theme.typography.label).color(theme.colors.text_primary));
}

/// What sits at the end of the first line, with the name of its key: the mark that the session waits for the person,
/// the spinner of a running turn, or the time since the last activity. A session that waits shows the mark only,
/// because its turn cannot go on.
fn status(session: &Session, now: Timestamp, theme: &Theme) -> (&'static str, El) {
	let colors = &theme.colors;
	let side = theme.sizes.row_icon;

	if session.waiting_for_person {
		return ("waiting", icon(&REICON_ALERT_CIRCLE_FILLED, side).color(colors.warning.foreground));
	}

	if session.state == SessionState::Working {
		return ("spinner", el().size(side, side).center().child(Spinner::build()));
	}

	let time = text(age(session.updated_at, now))
		.font(theme.typography.figures)
		.color(colors.text_tertiary);

	return ("time", time);
}

/// The lines that the session added, in green, and removed, in red. Nothing when it changed no line.
fn line_counts(session: &Session, theme: &Theme) -> Option<El> {
	if session.lines_added == 0 && session.lines_removed == 0 {
		return None;
	}

	let colors = &theme.colors;
	let count = |words: String, color| return text(words).font(theme.typography.figures).color(color);
	let mut counts = row().gap(theme.spacing.extra_small).items_center();

	if session.lines_added > 0 {
		counts = counts.child(count(format!("+{}", session.lines_added), colors.success.foreground));
	}

	if session.lines_removed > 0 {
		counts = counts.child(count(format!("{MINUS}{}", session.lines_removed), colors.danger.foreground));
	}

	return Some(counts);
}

/// What a screen reader hears after the name: whether the session waits or works, or how long ago it changed, and
/// the lines it changed.
fn description(session: &Session, now: Timestamp) -> String {
	let status = status_words(session, now);

	if session.lines_added == 0 && session.lines_removed == 0 {
		return status;
	}

	return format!("{status}, {} lines added, {} removed", session.lines_added, session.lines_removed);
}

/// The words for what the end of the first line shows.
fn status_words(session: &Session, now: Timestamp) -> String {
	if session.waiting_for_person {
		return WAITING_LABEL.to_owned();
	}

	if session.state == SessionState::Working {
		return WORKING_LABEL.to_owned();
	}

	return age(session.updated_at, now);
}
