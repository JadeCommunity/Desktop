//! The settings window (D-0107): the entries of its pages in a column on the left, and the open page on the right. The
//! Appearance page picks the mode and the themes (D-0108). The Plugins page lists the plugins, and a row opens the page
//! of its plugin with the settings of D-0102.

use rune::El;
use rune::text;

use crate::components::ListRow;
use crate::components::Modal;
use crate::shell::SettingsPage;
use crate::shell::ShellState;
use crate::theme::Theme;

mod appearance;
mod plugin;
mod plugins;

/// The key of the button that goes from the page of a plugin back to the list.
const BACK_KEY: &str = "settings/back";

/// What a page draws: the start of its title row, and its body.
struct Page {
	header: Vec<El>,
	body: Vec<El>,
}

/// Puts the settings window in `layer` while it is open.
pub fn settings(state: &ShellState, theme: &Theme, layer: &mut Vec<El>) {
	let Some(window) = &state.settings_window else {
		return;
	};

	let entries = SettingsPage::ENTRIES.iter().map(|entry| {
		let showing = entry.clone();

		return ListRow::new(entry.key(), entry.title())
			.current(entry.same_entry(&window.page))
			.on_press(move |state: &mut ShellState, _| state.show_settings_page(showing.clone()))
			.build(theme);
	});

	// A list that a page opens goes over the window, so it joins the layer after the window.
	let mut page_layer = Vec::new();

	let page = match &window.page {
		SettingsPage::Appearance { open } => appearance::page(state, *open, theme, &mut page_layer),
		SettingsPage::Plugins { open: None } => plugins::page(state, theme),
		SettingsPage::Plugins { open: Some(plugin) } => plugin::page(state, window, plugin, theme),
	};

	Modal::new("settings", "Settings")
		.open(true)
		.entries(entries)
		.header(page.header)
		.children(page.body)
		.on_close(|state: &mut ShellState, _| state.close_settings())
		.build(theme, layer);

	layer.append(&mut page_layer);
}

/// The title of a page, at the start of its title row.
fn title(theme: &Theme, words: &str) -> El {
	return text(words)
		.key("settings/title")
		.font(theme.typography.title)
		.color(theme.colors.text_primary)
		.truncate()
		.shrink()
		.role("heading");
}

/// A short line where a page has nothing to show.
fn quiet(theme: &Theme, key: &str, words: &str) -> El {
	return text(words)
		.key(key)
		.font(theme.typography.body)
		.color(theme.colors.text_tertiary)
		.wrap();
}
