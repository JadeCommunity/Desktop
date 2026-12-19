use rune::Align;
use rune::El;
use rune::Tx;
use rune::col;
use rune::el;
use rune::row;
use rune::text;

use super::connection_status::connection_status;
use super::session_row::session_row;
use crate::components::IconButton;
use crate::components::SearchField;
use crate::components::Sidebar;
use crate::components::SidebarGroup;
use crate::icons::generated::REICON_PLUS;
use crate::icons::generated::REICON_SETTINGS;
use crate::icons::generated::REICON_SIDEBAR;
use crate::shell::SessionGroup;
use crate::shell::ShellState;
use crate::theme::Theme;

/// The keys that move to the search field, as its keycap shows them.
const SEARCH_SHORTCUT: &str = "⌘K";

/// The key of the button that hides and shows the sidebar, where the split view returns the focus when the sidebar
/// opens or closes.
const SIDEBAR_TOGGLE_KEY: &str = "sidebar-toggle";

/// The name of the profile, then the search field and the button for a new session, then the sessions grouped by
/// state (D-0091), and at the bottom the settings button and the state of the connection (D-0100).
///
/// `traffic_lights` is where the window's traffic lights end, in points from its left edge, as
/// `Cx::titlebar_inset` reports it: 0 in full screen and where the window has none.
pub fn sidebar(state: &ShellState, theme: &Theme, traffic_lights: f32) -> El {
	let colors = &theme.colors;
	let profile = text(&state.profile)
		.key("profile")
		.font(theme.typography.title)
		.color(colors.text_primary)
		.truncate()
		.shrink()
		.px(theme.spacing.small);

	// This row sits beside the top row of the main panel and is as high, so the traffic lights, the profile and the
	// button that hides the sidebar share its middle (D-0109). The margin below it keeps the search field where it was
	// when the row was 48 points high. The inset of the sidebar and the padding of the profile keep its name as far from
	// the traffic lights as the search icon is from the edge of the sidebar. The button that hides the sidebar ends the
	// row while it shows.
	let first_row = row()
		.key("sidebar-top")
		.w_full()
		.h(theme.sizes.top_row_height)
		.mb(theme.spacing.medium)
		.items_center()
		.pl(traffic_lights)
		.child(profile)
		.child(el().grow(1.0))
		.children(state.sidebar.is_open().then(|| return sidebar_toggle(state, theme)));

	let mut list = Sidebar::new("Sessions")
		.first_row(first_row)
		.header(tools(state, theme))
		.footer(footer(state, theme));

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
			section = section.rows(state.sessions_in(group).map(|session| session_row(session, state, theme)));
		}

		list = list.item(section.build(theme));
	}

	if shown == 0 && state.is_searching() {
		list = list.item(empty(theme, "no-match", "No session matches"));
	}

	return list.build(theme);
}

/// The button that hides the sidebar, at the end of its first row, or shows it again from the start of the top row of
/// the main panel while it hides (D-0100).
pub fn sidebar_toggle(state: &ShellState, theme: &Theme) -> El {
	let open = state.sidebar.is_open();

	return IconButton::quiet(&REICON_SIDEBAR, toggle_label(open))
		.on_press(|state: &mut ShellState, _: &mut Tx| state.sidebar.toggle())
		.build(theme)
		.key(SIDEBAR_TOGGLE_KEY)
		.expanded(open);
}

/// What the button that hides and shows the sidebar says it does.
const fn toggle_label(open: bool) -> &'static str {
	if open {
		return "Hide the sidebar";
	}

	return "Show the sidebar";
}

/// The search field, which filters the rows, and beside it the button that starts a session.
fn tools(state: &ShellState, theme: &Theme) -> El {
	let search = SearchField::new(&state.search, SEARCH_SHORTCUT)
		.on_edit(|state: &mut ShellState| &mut state.search)
		.build(theme);

	return row()
		.key("sidebar-tools")
		.w_full()
		.gap(theme.spacing.small)
		.items_center()
		.child(col().key("search").grow(1.0).shrink().child(search))
		.child(
			IconButton::new(&REICON_PLUS, "New session")
				.on_press(|state: &mut ShellState, _| state.start_new_session())
				.build(theme)
				.key("new-session"),
		);
}

/// The settings button, which opens the settings window (D-0102), then the state of the connection while the
/// application is not connected.
fn footer(state: &ShellState, theme: &Theme) -> El {
	let settings = IconButton::quiet(&REICON_SETTINGS, "Settings")
		.on_press(|state: &mut ShellState, _: &mut Tx| state.open_settings())
		.build(theme)
		.key("settings");

	return row()
		.key("sidebar-bottom")
		.w_full()
		.items_center()
		.child(settings)
		.children(connection_status(&state.connection, theme));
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
