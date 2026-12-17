use rune::El;
use rune::col;
use rune::el;
use rune::row;
use rune::text;
use rune_kit::Kit;
use rune_kit::Spinner;

use crate::shell::SessionRow;
use crate::shell::TurnState;
use crate::theme::Theme;

/// What the row's mark says to a screen reader.
const WAITING_LABEL: &str = "Waiting for you";

/// The mark that a session waits for the person, or the spinner of a running turn. A session that
/// waits shows the mark only, because its turn cannot go on.
fn status_mark(session: &SessionRow, theme: &Theme, kit: &Kit) -> Option<El> {
	if session.waiting_for_person {
		return Some(
			el().key(["session/", &session.identifier, "/waiting"].concat())
				.size(theme.sizes.status_mark, theme.sizes.status_mark)
				.radius(theme.radii.extra_large)
				.fill(theme.colors.warning.foreground)
				.label(WAITING_LABEL),
		);
	}

	if session.turn == TurnState::Running {
		return Some(
			Spinner::new()
				.size(theme.sizes.spinner)
				.color(theme.colors.text_secondary)
				.build(kit),
		);
	}

	return None;
}

/// What a screen reader hears after the name of the row.
const fn description(session: &SessionRow) -> &'static str {
	if session.waiting_for_person {
		return WAITING_LABEL;
	}

	return "";
}

/// The project, the title, and the host and agent of one session.
pub fn session_row(session: &SessionRow, theme: &Theme, kit: &Kit) -> El {
	let colors = &theme.colors;
	let typography = &theme.typography;

	let mut project_line = row().w_full().gap(theme.spacing.small).items_center().child(
		text(&session.project)
			.font(typography.caption)
			.color(colors.text_tertiary)
			.truncate()
			.grow(1.0)
			.shrink(),
	);

	if let Some(mark) = status_mark(session, theme, kit) {
		project_line = project_line.child(mark);
	}

	let title = text(&session.title)
		.font(typography.body_emphasis)
		.color(colors.text_primary)
		.truncate()
		.w_full();

	let origin = text([session.host.as_str(), " · ", session.agent.as_str()].concat())
		.font(typography.caption)
		.color(colors.text_tertiary)
		.truncate()
		.w_full();

	let name = [
		session.title.as_str(),
		", ",
		session.project.as_str(),
		", ",
		session.host.as_str(),
		", ",
		session.agent.as_str(),
	]
	.concat();

	return col()
		.key(["session/", &session.identifier].concat())
		.role("listitem")
		.label(name)
		.description(description(session))
		.w_full()
		.px(theme.spacing.small)
		.py(theme.spacing.small)
		.gap(theme.spacing.extra_small)
		.radius(theme.radii.medium)
		.child(project_line.a11y_hidden())
		.child(title.a11y_hidden())
		.child(origin.a11y_hidden());
}
