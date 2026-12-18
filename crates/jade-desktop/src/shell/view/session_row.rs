use jade_protocol::Timestamp;
use rune::El;
use rune::col;
use rune::el;
use rune::icon;
use rune::row;
use rune::text;

use crate::components::Spinner;
use crate::icons::generated::REICON_ALERT_CIRCLE_FILLED;
use crate::icons::generated::REICON_MONITOR;
use crate::shell::SessionRow;
use crate::shell::TurnState;
use crate::shell::age;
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
pub fn session_row(session: &SessionRow, now: Timestamp, theme: &Theme) -> El {
	let colors = &theme.colors;
	let typography = &theme.typography;
	let spacing = &theme.spacing;
	let line_height = typography.caption.line_px();
	let part = |name: &str| return ["session/", session.identifier.as_str(), "/", name].concat();

	let first_line = row()
		.key(part("first-line"))
		.w_full()
		.h(line_height)
		.gap(spacing.small)
		.items_center()
		.child(project_mark(&session.project, theme).key(part("project-mark")))
		.child(
			text(&session.project)
				.font(typography.caption)
				.color(colors.text_secondary)
				.truncate()
				.grow(1.0)
				.shrink(),
		)
		.children(status(session, now, theme).map(|(name, status)| return status.key(part(name))));

	let title = text(&session.title)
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
			text(&session.host)
				.font(typography.caption)
				.color(colors.text_tertiary)
				.truncate()
				.grow(1.0)
				.shrink(),
		)
		.children(line_counts(session, theme).map(|counts| return counts.key(part("lines"))))
		.children(session.agent.icon.clone().map(|mark| {
			return icon(mark, theme.sizes.row_icon).key(part("agent")).color(colors.text_primary);
		}));

	return col()
		.key(["session/", session.identifier.as_str()].concat())
		.role("listitem")
		.label(name(session))
		.description(description(session, now))
		.w_full()
		.h(theme.sizes.session_row_height)
		.px(spacing.small)
		.py(spacing.small)
		.radius(theme.radii.medium)
		.child(first_line.a11y_hidden())
		.child(title.a11y_hidden())
		.child(third_line.a11y_hidden());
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
fn status(session: &SessionRow, now: Timestamp, theme: &Theme) -> Option<(&'static str, El)> {
	let colors = &theme.colors;
	let side = theme.sizes.row_icon;

	if session.waiting_for_person {
		let mark = icon(&REICON_ALERT_CIRCLE_FILLED, side).color(colors.warning.foreground);

		return Some(("waiting", mark));
	}

	if session.turn == TurnState::Running {
		return Some(("spinner", el().size(side, side).center().child(Spinner::build())));
	}

	let since = session.last_activity?;
	let time = text(age(since, now)).font(theme.typography.figures).color(colors.text_tertiary);

	return Some(("time", time));
}

/// The lines that the session added, in green, and removed, in red. Nothing when it changed no line.
fn line_counts(session: &SessionRow, theme: &Theme) -> Option<El> {
	let lines = session.lines;

	if lines.is_empty() {
		return None;
	}

	let colors = &theme.colors;
	let count = |words: String, color| return text(words).font(theme.typography.figures).color(color);
	let mut counts = row().gap(theme.spacing.extra_small).items_center();

	if lines.added > 0 {
		counts = counts.child(count(format!("+{}", lines.added), colors.success.foreground));
	}

	if lines.removed > 0 {
		counts = counts.child(count(format!("{MINUS}{}", lines.removed), colors.danger.foreground));
	}

	return Some(counts);
}

/// The name of the row for a screen reader: the title, the project, the host and the agent.
fn name(session: &SessionRow) -> String {
	return [session.title.as_str(), session.project.as_str(), session.host.as_str(), session.agent.name.as_str()]
		.join(", ");
}

/// What a screen reader hears after the name: whether the session waits or works, or how long ago it changed, and
/// the lines it changed.
fn description(session: &SessionRow, now: Timestamp) -> String {
	let mut parts = Vec::with_capacity(2);

	parts.extend(status_words(session, now));

	let lines = session.lines;

	if !lines.is_empty() {
		parts.push(format!("{} lines added, {} removed", lines.added, lines.removed));
	}

	return parts.join(", ");
}

/// The words for what the end of the first line shows.
fn status_words(session: &SessionRow, now: Timestamp) -> Option<String> {
	if session.waiting_for_person {
		return Some(WAITING_LABEL.to_owned());
	}

	if session.turn == TurnState::Running {
		return Some(WORKING_LABEL.to_owned());
	}

	return session.last_activity.map(|since| return age(since, now));
}
