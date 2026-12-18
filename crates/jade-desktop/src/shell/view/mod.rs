//! The views of the shell. They read the tokens of `crate::theme` and nothing else for colours and sizes.

use rune::Cx;
use rune::El;
use rune::el;
use rune::row;

use super::ShellState;
use crate::theme::Dark;
use crate::theme::dark;

mod connection_status;
mod main_area;
mod session_row;
mod sidebar;

/// The window: the sidebar and the main area.
#[must_use]
pub fn view(state: &ShellState, _context: &mut Cx<ShellState>) -> El {
	let Dark { theme, kit } = dark();

	return row()
		.key("shell")
		.w_full()
		.h_full()
		.fill(theme.colors.background_window)
		.child(sidebar::sidebar(state, theme, kit))
		.child(
			el().key("divider")
				.w(theme.sizes.divider)
				.h_full()
				.fill(theme.colors.border_subtle),
		)
		.child(main_area::main_area(state, theme, kit));
}
