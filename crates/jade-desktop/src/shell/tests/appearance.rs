//! The appearance (D-0108): the window draws in the theme of the mode, follows the system's appearance under the
//! system's mode, and keeps the choice for the next launch (T-0093).

use std::fs;
use std::path::Path;

use rune::Runtime;

use super::element;
use super::launch;
use super::preference_file;
use super::runtime_with;
use super::saved;
use crate::shell::ShellState;
use crate::shell::fixtures;
use crate::theme::AppearanceMode;
use crate::theme::BuiltInTheme;
use crate::theme::ThemeIdentifier;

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
