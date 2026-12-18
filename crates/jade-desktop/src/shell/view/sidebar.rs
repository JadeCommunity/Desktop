use rune::El;
use rune::Tx;
use rune::col;
use rune::text;
use rune_kit::Kit;
use rune_kit::shell::Sidebar;
use rune_kit::shell::SidebarSection;

use super::connection_status::connection_status;
use super::session_row::session_row;
use crate::shell::SessionGroup;
use crate::shell::ShellState;
use crate::theme::Theme;

/// The profile at the top, under it the sessions grouped by state, and at the bottom the state of the connection.
pub fn sidebar(state: &ShellState, theme: &Theme, kit: &Kit) -> El {
	let colors = &theme.colors;
	let profile = text(&state.profile)
		.key("profile")
		.font(theme.typography.title)
		.color(colors.text_primary)
		.truncate()
		.px(theme.spacing.small);

	let mut list = Sidebar::new()
		.label("Sessions")
		.inset(theme.spacing.small)
		.header(profile)
		.header_padding(theme.spacing.large, theme.spacing.small)
		.footer(connection_status(&state.connection, theme));

	if state.sessions.is_empty() {
		list = list.child(
			text("No session yet")
				.key("no-session")
				.font(theme.typography.body)
				.color(colors.text_tertiary)
				.px(theme.spacing.small),
		);
	}

	for group in SessionGroup::ORDER {
		let count = state.sessions_in(group).count();

		if count == 0 {
			continue;
		}

		let folded = state.is_folded(group);
		let mut section = SidebarSection::new(group.title())
			.key(group.key())
			.count(count)
			.collapsed(folded)
			.on_toggle(move |state: &mut ShellState, _: &mut Tx| state.toggle_fold(group));

		if !folded {
			section = section.rows(state.sessions_in(group).map(|session| session_row(session, theme, kit)));
		}

		list = list.section(section);
	}

	return col()
		.key("sidebar-region")
		.w(theme.sizes.sidebar_width)
		.h_full()
		.fill(colors.background_sidebar)
		.child(list.build(kit));
}
