//! The views of the shell. They read the tokens of `crate::theme` and nothing else for colours and sizes, and draw
//! controls with `crate::components`, never with rune-kit (D-0093).

use rune::Cx;
use rune::El;
use rune::Tx;

use super::ShellState;
use crate::components::SplitView;
use crate::components::with_overlays;

mod asks;
mod composer;
mod connection_status;
mod main_area;
mod new_session;
mod plan;
mod project_mark;
mod session;
mod session_menu;
mod session_row;
mod settings;
mod sidebar;
mod transcript;

/// The window: the sidebar and the main panel, and over them the overlays that the views open.
///
/// It draws in the theme that the appearance picks now. Rune runs the view again when the system's appearance changes,
/// so the window follows macOS under the system's mode with no observer of its own.
#[must_use]
pub fn view(state: &ShellState, context: &mut Cx<ShellState>) -> El {
	let theme = state.appearance.theme(context.system_dark());
	let traffic_lights = context.titlebar_inset();
	let mut layer = Vec::new();
	let (main, mut top_row) = main_area::main_area(state, theme, &mut layer);

	if !state.sidebar.is_open() {
		top_row.leading.insert(0, sidebar::sidebar_toggle(state, theme));
	}

	settings::settings(state, theme, &mut layer);

	let shell = SplitView::new(main)
		.sidebar(
			&state.sidebar,
			|state: &mut ShellState| return &mut state.sidebar,
			sidebar::sidebar(state, theme, traffic_lights),
		)
		.top_row(top_row)
		.titlebar_inset(traffic_lights)
		.build(theme);

	return with_overlays(shell, layer).on_window_focus(|state: &mut ShellState, focused, _: &mut Tx| {
		if !focused {
			state.window_unfocused();
		}
	});
}
