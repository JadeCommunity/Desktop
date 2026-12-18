//! The views of the shell. They read the tokens of `crate::theme` and nothing else for colours and sizes, and draw
//! controls with `crate::components`, never with rune-kit (D-0093).

use rune::Cx;
use rune::El;
use rune::Tx;
use rune::el;
use rune::row;

use super::ShellState;
use crate::components::with_overlays;
use crate::theme::dark;

mod asks;
mod composer;
mod connection_status;
mod main_area;
mod new_session;
mod plan;
mod session;
mod session_menu;
mod session_row;
mod sidebar;
mod transcript;

/// The window: the sidebar and the main area, and over them the overlays that the views open.
#[must_use]
pub fn view(state: &ShellState, context: &mut Cx<ShellState>) -> El {
	let theme = &dark().theme;
	let mut layer = Vec::new();

	let shell = row()
		.key("shell")
		.w_full()
		.h_full()
		.fill(theme.colors.background_window)
		.child(sidebar::sidebar(state, theme, context.titlebar_inset()))
		.child(
			el().key("divider")
				.w(theme.sizes.divider)
				.h_full()
				.fill(theme.colors.border_subtle),
		)
		.child(main_area::main_area(state, theme, &mut layer));

	return with_overlays(shell, layer).on_window_focus(|state: &mut ShellState, focused, _: &mut Tx| {
		if !focused {
			state.window_unfocused();
		}
	});
}
