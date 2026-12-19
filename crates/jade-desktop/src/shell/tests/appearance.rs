//! The appearance (D-0108): the window draws in the theme of the mode, follows the system's appearance under the
//! system's mode, and keeps the choice for the next launch (T-0093).

use std::fs;
use std::path::Path;

use rune::Key;
use rune::KeyEvent;
use rune::Mods;
use rune::Runtime;

use super::element;
use super::launch;
use super::preference_file;
use super::rest;
use super::runtime_with;
use super::saved;
use super::tree;
use crate::shell::SettingsPage;
use crate::shell::ShellState;
use crate::shell::fixtures;
use crate::theme::AppearanceMode;
use crate::theme::BuiltInTheme;
use crate::theme::ThemeIdentifier;
use crate::theme::ThemeKind;

/// The built-in theme whose window colour fills the main panel.
fn drawn(runtime: &Runtime<ShellState>) -> Option<BuiltInTheme> {
	let fill = element(runtime, "main").expect("the main panel is drawn").fill;

	return BuiltInTheme::ALL
		.into_iter()
		.find(|theme| return theme.theme().colors.background_window == fill);
}

/// A window of `fixtures::row` in `mode`, on a system whose appearance is dark.
fn window_in(mode: AppearanceMode) -> Runtime<ShellState> {
	let mut state = fixtures::row();

	state.appearance.mode = mode;

	return runtime_with(state);
}

/// The settings window on the Appearance page, in `mode`, on a system whose appearance is dark.
fn page_in(mode: AppearanceMode) -> Runtime<ShellState> {
	let mut state = fixtures::settings_appearance();

	state.appearance.mode = mode;

	return runtime_with(state);
}

/// Which list of themes shows on the Appearance page.
fn open_list(runtime: &Runtime<ShellState>) -> Option<ThemeKind> {
	let window = runtime.state.settings_window.as_ref().expect("the settings window is open");
	let SettingsPage::Appearance { open } = window.page else {
		panic!("the Appearance page does not show");
	};

	return open;
}

/// Clicks the element keyed `key`, and lets what it changes come to rest.
fn click(runtime: &mut Runtime<ShellState>, key: &str) {
	runtime.click(key);
	rest(runtime);
}

fn press_escape(runtime: &mut Runtime<ShellState>) {
	runtime.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
	runtime.frame(0.0);
}

/// Writes `contents` as the preference file at `path`.
fn write(path: &Path, contents: &str) {
	fs::create_dir_all(path.parent().expect("the file has a folder")).expect("the folder is created");
	fs::write(path, contents).expect("the file is written");
}

#[test]
fn appearance_starts_on_the_system() {
	assert_eq!(ShellState::default().appearance.mode, AppearanceMode::System);
}

#[test]
fn appearance_of_the_system_follows_its_change_in_the_same_window() {
	let mut runtime = window_in(AppearanceMode::System);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeDark));

	runtime.set_system_dark(false);
	runtime.frame(0.0);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeLight));

	runtime.set_system_dark(true);
	runtime.frame(0.0);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeDark));
}

#[test]
fn appearance_light_draws_light_on_a_dark_system() {
	let mut runtime = window_in(AppearanceMode::Light);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeLight));

	runtime.set_system_dark(false);
	runtime.frame(0.0);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeLight));
}

#[test]
fn appearance_dark_draws_dark_on_a_light_system() {
	let mut runtime = window_in(AppearanceMode::Dark);

	runtime.set_system_dark(false);
	runtime.frame(0.0);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeDark));
}

#[test]
fn appearance_is_kept_for_the_next_launch() {
	let (_folder, path) = preference_file();
	let mut runtime = launch(&path);

	runtime.update(|state, _| state.appearance.mode = AppearanceMode::Light);
	runtime.frame(0.0);
	drop(runtime);

	assert_eq!(saved(&path).appearance.mode, AppearanceMode::Light);

	let runtime = launch(&path);

	assert_eq!(runtime.state.appearance.mode, AppearanceMode::Light);
	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeLight));
}

#[test]
fn appearance_of_a_file_from_before_it_is_the_system() {
	let (_folder, path) = preference_file();

	write(&path, r#"{ "sidebarWidth": 300, "sidebarOpen": true }"#);

	let runtime = launch(&path);

	assert_eq!(runtime.state.appearance.mode, AppearanceMode::System);
	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeDark));
}

#[test]
fn appearance_with_a_theme_that_is_not_there_draws_the_built_in_one_and_keeps_its_name() {
	let (_folder, path) = preference_file();

	write(&path, r#"{ "appearance": { "mode": "dark", "darkTheme": "solarized/night" } }"#);

	let mut runtime = launch(&path);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeDark));

	// Hiding the sidebar writes the file again.
	runtime.click("sidebar-toggle");
	runtime.frame(0.0);
	drop(runtime);

	let appearance = saved(&path).appearance;

	assert!(!saved(&path).sidebar_open, "the file was not written again");
	assert_eq!(appearance.dark_theme, ThemeIdentifier::new("solarized/night"));
	assert_eq!(appearance.light_theme, BuiltInTheme::JadeLight.into());
}

#[test]
fn appearance_with_a_theme_of_the_other_kind_draws_the_built_in_one() {
	let mut state = fixtures::row();

	state.appearance.mode = AppearanceMode::Dark;
	state.appearance.dark_theme = BuiltInTheme::JadeLight.into();

	assert_eq!(drawn(&runtime_with(state)), Some(BuiltInTheme::JadeDark));
}

/// The scenario "Light": in the dark mode, the person picks light, and the window draws in Jade Light at once.
#[test]
fn appearance_page_picks_light_and_the_window_draws_it_at_once() {
	let mut runtime = page_in(AppearanceMode::Dark);

	runtime.set_system_dark(false);
	runtime.frame(0.0);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeDark));

	click(&mut runtime, "settings/appearance/mode/light");

	assert_eq!(runtime.state.appearance.mode, AppearanceMode::Light);
	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeLight));
	assert!(runtime.state.settings_window.is_some(), "the window closed");
}

/// The scenario "System": with the system's mode picked on a dark system, the system turns light and the window draws
/// in the light theme.
#[test]
fn appearance_page_picks_the_system_and_the_window_follows_it() {
	let mut runtime = page_in(AppearanceMode::Dark);

	click(&mut runtime, "settings/appearance/mode/system");

	assert_eq!(runtime.state.appearance.mode, AppearanceMode::System);
	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeDark));

	runtime.set_system_dark(false);
	runtime.frame(0.0);

	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeLight));
}

/// The scenario "Kept": light picked on the page, the next launch opens in light.
#[test]
fn appearance_page_pick_is_kept_for_the_next_launch() {
	let (_folder, path) = preference_file();
	let mut runtime = launch(&path);

	click(&mut runtime, "settings");
	click(&mut runtime, "settings/appearance/mode/light");
	click(&mut runtime, "close");
	drop(runtime);

	let runtime = launch(&path);

	assert_eq!(runtime.state.appearance.mode, AppearanceMode::Light);
	assert_eq!(drawn(&runtime), Some(BuiltInTheme::JadeLight));
}

#[test]
fn appearance_page_shows_the_mode_and_the_theme_of_each_kind() {
	let runtime = page_in(AppearanceMode::System);
	let tree = tree(&runtime);

	for words in ["Dark", "Light", "System", "Follows the appearance of the system", "Dark theme", "Light theme"] {
		assert!(tree.contains(words), "the page does not show {words}");
	}

	assert!(tree.contains("Jade Dark"), "the select of the dark theme does not show Jade Dark");
	assert!(tree.contains("Jade Light"), "the select of the light theme does not show Jade Light");
}

#[test]
fn appearance_page_lists_only_the_themes_of_the_kind_of_a_select() {
	let mut runtime = page_in(AppearanceMode::System);

	click(&mut runtime, "settings/appearance/light-theme-trigger");

	assert_eq!(open_list(&runtime), Some(ThemeKind::Light));
	assert_eq!(runtime.find_all_by_role("option", "Jade Light").len(), 1, "the list does not show Jade Light");
	assert!(runtime.find_all_by_role("option", "Jade Dark").is_empty(), "the list shows a theme of the other kind");

	runtime.click_by_role("option", "Jade Light");
	rest(&mut runtime);

	assert_eq!(open_list(&runtime), None);
	assert_eq!(runtime.state.appearance.light_theme, BuiltInTheme::JadeLight.into());
}

#[test]
fn appearance_page_picks_a_theme_of_the_kind_only() {
	let mut state = fixtures::settings_appearance();

	state.pick_theme(ThemeKind::Dark, BuiltInTheme::JadeLight.name());
	assert_eq!(state.appearance.dark_theme, BuiltInTheme::JadeDark.into());

	state.appearance.dark_theme = ThemeIdentifier::new("solarized/night");
	state.pick_theme(ThemeKind::Dark, BuiltInTheme::JadeDark.name());
	assert_eq!(state.appearance.dark_theme, BuiltInTheme::JadeDark.into());
}

#[test]
fn appearance_page_closes_an_open_list_on_escape_before_the_window() {
	let mut runtime = page_in(AppearanceMode::System);

	click(&mut runtime, "settings/appearance/dark-theme-trigger");

	assert_eq!(open_list(&runtime), Some(ThemeKind::Dark));

	press_escape(&mut runtime);

	assert_eq!(open_list(&runtime), None, "Escape did not close the list");
	assert!(runtime.state.settings_window.is_some(), "Escape closed the window with the list");

	press_escape(&mut runtime);

	assert!(runtime.state.settings_window.is_none(), "the second Escape did not close the window");
}
