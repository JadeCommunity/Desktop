use rune::Align;
use rune::El;
use rune::Tx;
use rune::col;
use rune::row;
use rune::text;

use super::connection_status::connection_status;
use super::session_row::session_row;
use crate::components::IconButton;
use crate::components::SearchField;
use crate::components::Sidebar;
use crate::components::SidebarGroup;
use crate::icons::generated::REICON_EDIT;
use crate::shell::SessionGroup;
use crate::shell::ShellState;
use crate::theme::Theme;

/// The keys that move to the search field, as its keycap shows them.
const SEARCH_SHORTCUT: &str = "⌘K";

/// The name of the profile, then the search field and the button for a new session, then the sessions grouped by
/// state, and at the bottom the state of the connection (D-0091).
pub fn sidebar(state: &ShellState, theme: &Theme) -> El {
	let colors = &theme.colors;
	let profile = text(&state.profile)
		.key("profile")
		.font(theme.typography.title)
		.color(colors.text_primary)
		.truncate()
		.px(theme.spacing.small);

	let mut list = Sidebar::new("Sessions")
		.header(profile)
		.header(tools(state, theme))
		.footer(connection_status(&state.connection, theme));

	if state.sessions.is_empty() {
		list = list.item(empty(theme, "no-session", "No session yet"));
	}

	let mut shown = 0;

	for group in SessionGroup::ORDER {
		let count = state.sessions_in(group).count();

		if count == 0 {
			continue;
		}

		shown += count;

		let folded = state.is_folded(group);
		let mut section = SidebarGroup::new(group.key(), group.title(), count)
			.folded(folded)
			.on_toggle(move |state: &mut ShellState, _: &mut Tx| state.toggle_fold(group));

		if !folded {
			section = section.rows(state.sessions_in(group).map(|session| session_row(session, state.now, theme)));
		}

		list = list.item(section.build());
	}

	if shown == 0 && state.is_searching() {
		list = list.item(empty(theme, "no-match", "No session matches"));
	}

	return col()
		.key("sidebar-region")
		.w(theme.sizes.sidebar_width)
		.h_full()
		.fill(colors.background_sidebar)
		.child(list.build());
}

/// The search field and, beside it, the button for a new session. What they do comes with T-0018 and T-0010: the
/// field filters the rows that the state holds, and the button does nothing yet.
fn tools(state: &ShellState, theme: &Theme) -> El {
	let search = SearchField::new(&state.search, SEARCH_SHORTCUT)
		.on_edit(|state: &mut ShellState| &mut state.search)
		.build();

	return row()
		.key("sidebar-tools")
		.w_full()
		.gap(theme.spacing.small)
		.items_center()
		.child(col().key("search").grow(1.0).shrink().child(search))
		.child(IconButton::new(&REICON_EDIT, "New session").build().key("new-session"));
}

/// A short line in the middle of the list, where no row shows.
fn empty(theme: &Theme, key: &str, words: &str) -> El {
	return text(words)
		.key(key)
		.font(theme.typography.body)
		.color(theme.colors.text_tertiary)
		.align(Align::Center)
		.w_full()
		.pt(theme.spacing.extra_large);
}
