//! The sidebar's edge and its button: the person drags the edge between its limits, a double press puts it back, the
//! button hides and shows the sidebar, and the window keeps both across launches (T-0077).

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use rune::Runtime;
use tempfile::TempDir;

use super::element;
use super::rect;
use super::right;
use super::runtime_with;
use super::same;
use super::window_chrome;
use crate::shell::PreferenceFile;
use crate::shell::Preferences;
use crate::shell::ShellState;
use crate::shell::fixtures;
use crate::shell::preference_path_in;
use crate::theme::Theme;

/// How many moves a drag takes, as a pointer reports them.
const DRAG_STEPS: u16 = 8;

/// The time between two frames of a drag, in seconds.
const FRAME: f64 = 1.0 / 60.0;

/// Longer than the sidebar's spring takes to come to rest, in seconds.
const REST: f64 = 2.0;

/// The middle of the edge of the sidebar, where the pointer takes it.
fn edge(runtime: &Runtime<ShellState>) -> (f32, f32) {
	let grip = rect(runtime, "sidebar-grip");

	return (grip[0] + grip[2] / 2.0, grip[1] + grip[3] / 2.0);
}

fn rest(runtime: &mut Runtime<ShellState>) {
	runtime.frame(REST);
	runtime.frame(REST);
}

/// Drags the edge of the sidebar `distance` points to the right, or to the left when it is negative.
fn drag_edge(runtime: &mut Runtime<ShellState>, distance: f32) {
	let (horizontal, vertical) = edge(runtime);

	runtime.pointer_move(horizontal, vertical);
	runtime.pointer_down(horizontal, vertical);
	runtime.frame(FRAME);

	for step in 1..=DRAG_STEPS {
		runtime.pointer_move(horizontal + distance * f32::from(step) / f32::from(DRAG_STEPS), vertical);
		runtime.frame(FRAME);
	}

	runtime.pointer_up(horizontal + distance, vertical);
	rest(runtime);
}

/// A window that reads its preferences from the file at `path`, as a launch does.
fn launch(path: &Path) -> Runtime<ShellState> {
	let (file, preferences) = PreferenceFile::open(path.to_path_buf());
	let mut state = fixtures::row();

	state.restore_preferences(file, preferences);

	return runtime_with(state);
}

/// A temporary folder, and the path of a preference file in it.
fn preference_file() -> (TempDir, PathBuf) {
	let folder = tempfile::tempdir().expect("a temporary folder is created");
	let path = folder.path().join("profiles").join("Personal.json");

	return (folder, path);
}

/// What the preference file at `path` holds.
fn saved(path: &Path) -> Preferences {
	let contents = fs::read(path).expect("the preference file is written");

	return serde_json::from_slice(&contents).expect("the preference file reads");
}

/// The width of the sidebar as the window draws it.
fn width(runtime: &Runtime<ShellState>) -> f32 {
	return rect(runtime, "sidebar-region")[2];
}

#[test]
fn sidebar_edge_follows_a_drag() {
	let mut runtime = runtime_with(fixtures::row());
	let start = Theme::dark().sizes.sidebar_width;

	drag_edge(&mut runtime, 60.0);

	assert!(same(width(&runtime), start + 60.0), "the sidebar is {} points wide", width(&runtime));
	assert!(same(rect(&runtime, "main")[0], start + 60.0), "the panel does not follow the edge");
}

#[test]
fn sidebar_stops_at_its_widest_and_its_narrowest() {
	let mut runtime = runtime_with(fixtures::row());
	let sizes = Theme::dark().sizes;

	drag_edge(&mut runtime, 300.0);

	assert!(same(width(&runtime), sizes.sidebar_maximum_width), "the sidebar is {} points wide", width(&runtime));

	drag_edge(&mut runtime, -230.0);

	assert!(same(width(&runtime), sizes.sidebar_minimum_width), "the sidebar is {} points wide", width(&runtime));
	assert!(runtime.state.sidebar.is_open(), "a drag above half the narrowest width hides the sidebar");
}

#[test]
fn sidebar_double_press_on_the_edge_returns_to_the_first_width() {
	let mut runtime = runtime_with(fixtures::row());

	let start = Theme::dark().sizes.sidebar_width;

	drag_edge(&mut runtime, 80.0);

	assert!(same(width(&runtime), start + 80.0), "the drag left the sidebar {} points wide", width(&runtime));

	let (horizontal, vertical) = edge(&runtime);

	for _ in 0..2 {
		runtime.pointer_move(horizontal, vertical);
		runtime.pointer_down(horizontal, vertical);
		runtime.pointer_up(horizontal, vertical);
	}

	rest(&mut runtime);

	assert!(same(width(&runtime), start), "the sidebar is {} points wide", width(&runtime));
}

#[test]
fn sidebar_dragged_below_half_its_narrowest_width_hides() {
	let mut runtime = runtime_with(fixtures::row());

	drag_edge(&mut runtime, -200.0);

	assert!(!runtime.state.sidebar.is_open(), "the sidebar still shows");
	assert!(same(width(&runtime), 0.0), "the sidebar is {} points wide", width(&runtime));
}

#[test]
fn sidebar_button_hides_the_sidebar_and_shows_it_again_from_the_top_row() {
	let mut runtime = runtime_with(fixtures::row());
	let sizes = Theme::dark().sizes;

	runtime.click("sidebar-toggle");
	rest(&mut runtime);

	let button = rect(&runtime, "sidebar-toggle");

	assert!(same(width(&runtime), 0.0), "the hidden sidebar is {} points wide", width(&runtime));
	assert!(same(rect(&runtime, "main")[0], sizes.frame_inset), "the panel starts at {}", rect(&runtime, "main")[0]);
	assert!(button[0] >= window_chrome().titlebar_inset(), "the button is under the traffic lights at {button:?}");
	assert!(element(&runtime, "sidebar-toggle").is_some_and(|button| {
		return button.accessible_name.as_deref() == Some("Show the sidebar");
	}));

	runtime.click("sidebar-toggle");
	rest(&mut runtime);

	assert!(same(width(&runtime), sizes.sidebar_width), "the sidebar is {} points wide", width(&runtime));
	assert!(same(rect(&runtime, "main")[0], sizes.sidebar_width), "the panel starts at {}", rect(&runtime, "main")[0]);
	assert!(right(rect(&runtime, "sidebar-toggle")) <= sizes.sidebar_width, "the button left the first row");
}

#[test]
fn sidebar_drag_writes_the_width_once_when_it_ends() {
	let (_folder, path) = preference_file();
	let mut runtime = launch(&path);
	let (horizontal, vertical) = edge(&runtime);

	runtime.pointer_move(horizontal, vertical);
	runtime.pointer_down(horizontal, vertical);
	runtime.frame(FRAME);

	let mut pointer = horizontal;

	for _ in 0..DRAG_STEPS {
		pointer += 7.0;
		runtime.pointer_move(pointer, vertical);
		runtime.frame(FRAME);
	}

	assert!(runtime.state.sidebar.is_resizing(), "the drag ended before the pointer was released");
	assert!(!path.exists(), "the drag wrote the file before it ended");

	runtime.pointer_up(pointer, vertical);
	rest(&mut runtime);

	assert_eq!(saved(&path), Preferences { sidebar_width: 316.0, sidebar_open: true, model: None });
}

#[test]
fn sidebar_width_is_kept_for_the_next_launch() {
	let (_folder, path) = preference_file();
	let mut runtime = launch(&path);

	drag_edge(&mut runtime, 70.0);
	drop(runtime);

	let runtime = launch(&path);

	assert!(same(width(&runtime), 330.0), "the next launch draws the sidebar {} points wide", width(&runtime));
}

#[test]
fn sidebar_hidden_stays_hidden_at_the_next_launch() {
	let (_folder, path) = preference_file();
	let mut runtime = launch(&path);

	runtime.click("sidebar-toggle");
	rest(&mut runtime);
	drop(runtime);

	let runtime = launch(&path);

	assert!(!runtime.state.sidebar.is_open(), "the sidebar shows again");
	assert!(same(width(&runtime), 0.0), "the next launch draws the sidebar {} points wide", width(&runtime));
	assert!(same(saved(&path).sidebar_width, Theme::dark().sizes.sidebar_width), "the hidden sidebar lost its width");
}

#[test]
fn sidebar_starts_as_on_a_first_launch_when_the_file_does_not_read() {
	let (_folder, path) = preference_file();

	fs::create_dir_all(path.parent().expect("the file has a folder")).expect("the folder is created");
	fs::write(&path, "{ the sidebar was").expect("the file is written");

	let runtime = launch(&path);

	assert!(same(width(&runtime), Theme::dark().sizes.sidebar_width), "the sidebar is {} points wide", width(&runtime));
	assert!(runtime.state.sidebar.is_open(), "the sidebar hides");
}

#[test]
fn sidebar_width_from_the_file_stays_within_the_limits() {
	let (_folder, path) = preference_file();

	fs::create_dir_all(path.parent().expect("the file has a folder")).expect("the folder is created");
	fs::write(&path, r#"{ "sidebarWidth": 5000, "sidebarOpen": true }"#).expect("the file is written");

	let runtime = launch(&path);

	assert!(
		same(width(&runtime), Theme::dark().sizes.sidebar_maximum_width),
		"the sidebar is {} points wide",
		width(&runtime)
	);
}

#[test]
#[cfg(target_os = "macos")]
fn sidebar_preferences_sit_in_the_application_support_folder_on_macos() {
	let path = preference_path_in(Some("/Users/person".into()), Some("/config".into()), "Default");

	assert_eq!(path, Some(PathBuf::from("/Users/person/Library/Application Support/Jade/profiles/Default.json")));
}

#[test]
#[cfg(not(target_os = "macos"))]
fn sidebar_preferences_sit_in_the_configuration_folder_of_xdg_elsewhere() {
	let path = preference_path_in(Some("/home/person".into()), Some("/config".into()), "Default");

	assert_eq!(path, Some(PathBuf::from("/config/jade/desktop/profiles/Default.json")));
}

#[test]
fn sidebar_preferences_need_a_home_and_a_profile_that_can_be_a_file_name() {
	let home = Some("/Users/person".into());

	assert_eq!(preference_path_in(home.clone(), None, "../Default"), None);
	assert_eq!(preference_path_in(home, None, ""), None);
	assert_eq!(preference_path_in(None, None, "Default"), None);
}
