//! The settings window (D-0102): a section for each agent with its state, its plugin and its settings, the standard
//! ones first (D-0085).

use rune::El;
use rune::el;
use rune::text;

use crate::components::Modal;
use crate::shell::ShellState;
use crate::theme::Theme;

mod plugin;

/// What the window says under its title: a running session keeps the values it started with (D-0085).
const APPLY_LATER: &str = "Changes apply to sessions that start after them.";

/// Puts the settings window in `layer` while it is open.
pub fn settings(state: &ShellState, theme: &Theme, layer: &mut Vec<El>) {
	let Some(window) = &state.settings_window else {
		return;
	};

	let mut body = Vec::with_capacity(state.agents.len() * 2);

	for agent in &state.agents {
		if !body.is_empty() {
			body.push(el().w_full().h(theme.sizes.divider).fill(theme.colors.border_subtle));
		}

		body.push(plugin::section(state, window, agent, theme));
	}

	if body.is_empty() {
		body.push(quiet(theme, "settings/no-agent", "No plugin declares an agent yet"));
	}

	Modal::new("settings", "Settings")
		.description(APPLY_LATER)
		.open(true)
		.children(body)
		.on_close(|state: &mut ShellState, _| state.close_settings())
		.build(layer);
}

/// A short line where a section or the window has nothing to show.
fn quiet(theme: &Theme, key: &str, words: &str) -> El {
	return text(words)
		.key(key)
		.font(theme.typography.body)
		.color(theme.colors.text_tertiary)
		.wrap();
}
