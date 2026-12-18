use rune::El;
use rune::col;
use rune::el;
use rune::row;
use rune::text;

use super::main_area::message;
use crate::shell::OpenSession;
use crate::shell::ShellState;
use crate::shell::session_title;
use crate::theme::Theme;

/// The open session: a header with its project and title, then what the host holds of it.
pub fn session(state: &ShellState, open: &OpenSession, theme: &Theme) -> El {
	let details = state
		.sessions
		.iter()
		.find(|session| return session.identifier == open.identifier);

	let project = details.map_or("", |session| return state.project_name(session));
	let title = details.map_or("", session_title);

	let header = row()
		.key("session/header")
		.w_full()
		.h(theme.sizes.header_height)
		.px(theme.spacing.large)
		.gap(theme.spacing.small)
		.items_center()
		.child(text(project).font(theme.typography.body).color(theme.colors.text_secondary))
		.child(text("/").font(theme.typography.body).color(theme.colors.text_tertiary))
		.child(
			text(title)
				.key("session/title")
				.font(theme.typography.body_emphasis)
				.color(theme.colors.text_primary)
				.truncate(),
		);

	return col()
		.key(["open/", open.identifier.as_str()].concat())
		.w_full()
		.h_full()
		.child(header)
		.child(el().w_full().h(theme.sizes.divider).fill(theme.colors.border_subtle))
		.child(body(open, theme));
}

/// Why the session shows nothing yet, or what it holds.
fn body(open: &OpenSession, theme: &Theme) -> El {
	let body = col().key("session/body").w_full().grow(1.0).center();

	if let Some(notice) = &open.notice {
		return body.child(message(theme, "session/notice", "The session did not open", Some(notice.as_str())));
	}

	if open.reading.state.is_none() {
		return body.child(message(theme, "session/loading", "Loading the session", None));
	}

	return body;
}
