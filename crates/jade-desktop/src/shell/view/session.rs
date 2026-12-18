use jade_protocol::SessionSnapshot;
use rune::Align;
use rune::El;
use rune::ScrollSpec;
use rune::col;
use rune::el;
use rune::row;
use rune::text;

use super::asks::asks;
use super::composer::composer;
use super::main_area::message;
use super::plan::plan;
use super::session_menu::session_menu;
use super::transcript::transcript;
use crate::shell::OpenSession;
use crate::shell::ShellState;
use crate::shell::session_title;
use crate::shell::usage_words;
use crate::theme::Theme;

/// The open session: a header with its project, its title and what it used, the transcript in one centred column that follows what the
/// agent writes, and under it the plan, what the agent asks the person, and the composer.
pub fn session(state: &ShellState, open: &OpenSession, theme: &Theme, layer: &mut Vec<El>) -> El {
	let details = state
		.sessions
		.iter()
		.find(|session| return session.identifier == open.identifier);

	let project = details.map_or("", |session| return state.project_name(session));
	let title = details.map_or("", session_title);
	let usage = open
		.reading
		.state
		.as_ref()
		.and_then(|snapshot| return usage_words(&snapshot.usage));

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
		)
		.child(el().grow(1.0))
		.children(usage.map(|usage| {
			return text(usage)
				.key("session/usage")
				.font(theme.typography.figures)
				.color(theme.colors.text_tertiary);
		}))
		.child(session_menu(open, details.map(|session| return &session.state), layer));

	let view = col()
		.key(["open/", open.identifier.as_str()].concat())
		.w_full()
		.h_full()
		.child(header)
		.child(el().w_full().h(theme.sizes.divider).fill(theme.colors.border_subtle));

	let Some(snapshot) = open.reading.state.as_ref() else {
		return view.child(waiting(open, theme));
	};

	let mut bottom = column(theme).pb(theme.spacing.extra_large).gap(theme.spacing.small);

	if !snapshot.plan.entries.is_empty() {
		bottom = bottom.child(plan(&snapshot.plan, open.plan_unfolded, theme));
	}

	bottom = bottom.children(asks(state, snapshot, theme));

	return view
		.child(body(state, open, snapshot, theme))
		.child(bottom.child(composer(state, open, snapshot, theme, layer)));
}

/// The column that the transcript and what sits under it share: the width of the transcript, centred.
pub fn column(theme: &Theme) -> El {
	return col()
		.w_full()
		.max_w(theme.sizes.transcript_width)
		.px(theme.spacing.extra_large)
		.self_center();
}

/// Why the session shows nothing yet: the host could not open it, or its state has not come.
fn waiting(open: &OpenSession, theme: &Theme) -> El {
	let body = col().key("session/body").w_full().grow(1.0).center();

	if let Some(notice) = &open.notice {
		return body.child(message(theme, "session/notice", "The session did not open", Some(notice.as_str())));
	}

	return body.child(message(theme, "session/loading", "Loading the session", None));
}

/// The transcript, which scrolls and stays at its end while the agent writes, unless the person scrolled up.
fn body(state: &ShellState, open: &OpenSession, snapshot: &SessionSnapshot, theme: &Theme) -> El {
	let mut column = column(theme).py(theme.spacing.extra_large).gap(theme.spacing.extra_large);

	if let Some(notice) = &open.notice {
		column = column.child(
			text(notice.as_str())
				.key("session/notice")
				.role("status")
				.wrap()
				.font(theme.typography.body)
				.color(theme.colors.text_secondary),
		);
	}

	if snapshot.transcript.is_empty() {
		column = column.child(
			text("What you send to the agent shows here")
				.key("session/empty")
				.w_full()
				.align(Align::Center)
				.font(theme.typography.body)
				.color(theme.colors.text_tertiary),
		);
	}

	column = column.child(transcript(state, open, snapshot, theme));

	if let Some(error) = &snapshot.details.error {
		column = column.child(
			text(["The agent stopped: ", error.message.as_str()].concat())
				.key("session/error")
				.role("alert")
				.wrap()
				.font(theme.typography.body)
				.color(theme.colors.danger.foreground),
		);
	}

	return col()
		.key("session/body")
		.w_full()
		.grow(1.0)
		.scroll(ScrollSpec::stick_bottom())
		.child(column);
}
