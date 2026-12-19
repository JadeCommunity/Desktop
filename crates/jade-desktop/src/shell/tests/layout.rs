//! The layout of the window (D-0100): the sidebar, and beside it the main area as a panel inset from the window, whose
//! top row shares one line with the traffic lights and the first row of the sidebar, whether the sidebar shows or not
//! (D-0109).

use rune::Runtime;
use rune::TitlebarAction;

use super::SIZE;
use super::bottom;
use super::element;
use super::rect;
use super::rest;
use super::right;
use super::runtime_with;
use super::same;
use super::window_chrome;
use crate::shell::ShellState;
use crate::shell::fixtures;
use crate::theme::BuiltInTheme;
use crate::theme::Sizes;

/// How far the pointer travels after a press, past the distance that Linux waits for before it moves the window.
const DRAG_TRAVEL: f32 = 12.0;

/// The line of the traffic lights: the middle of the top row of the main panel, under the frame above it (D-0109).
const LINE: f32 = 26.0;

/// The middle of `rect` from top to bottom.
fn middle(rect: [f32; 4]) -> f32 {
	return rect[1] + rect[3] / 2.0;
}

/// Whether a press at a point of the window that the pointer then drags moves the window.
fn drags_the_window(runtime: &mut Runtime<ShellState>, horizontal: f32, vertical: f32) -> bool {
	runtime.pointer_move(horizontal, vertical);
	runtime.pointer_down(horizontal, vertical);

	let mut action = runtime.take_titlebar_action();

	if action.is_none() {
		runtime.pointer_move(horizontal + DRAG_TRAVEL, vertical);
		action = runtime.take_titlebar_action();
	}

	runtime.pointer_up(horizontal + DRAG_TRAVEL, vertical);
	runtime.frame(0.0);

	return action == Some(TitlebarAction::Drag);
}

#[test]
fn layout_main_panel_is_inset_from_the_top_the_right_and_the_bottom_of_the_window() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let frame = Sizes::standard().frame_inset;
	let main = rect(&runtime, "main");

	assert!(same(main[1], frame), "the panel starts {} points from the top", main[1]);
	assert!(same(right(main), SIZE.0 - frame), "the panel ends at {}", right(main));
	assert!(same(bottom(main), SIZE.1 - frame), "the panel ends at {}", bottom(main));
	assert!(same(main[0], right(rect(&runtime, "sidebar-region"))), "the panel does not meet the sidebar");
}

#[test]
fn layout_title_of_the_open_session_sits_in_the_top_row_of_the_panel() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let main = rect(&runtime, "main");
	let title = rect(&runtime, "session/title");
	let height = Sizes::standard().top_row_height;

	assert!(title[0] > main[0] && right(title) < right(main), "the title is at {title:?}, the panel at {main:?}");
	assert!(
		title[1] >= main[1] && bottom(title) <= main[1] + height,
		"the title is at {title:?}, the panel at {main:?}"
	);

	assert!(rect(&runtime, "session/project-mark")[0] < title[0], "the project's mark does not lead the title");
	assert!(rect(&runtime, "session/menu")[0] > right(title), "the menu of the session does not follow the title");
}

/// The keys of the elements that are not on the line of the traffic lights, out of `keys`.
fn off_the_line(runtime: &Runtime<ShellState>, keys: &[&'static str]) -> Vec<(&'static str, f32)> {
	return keys
		.iter()
		.map(|&key| return (key, middle(rect(runtime, key))))
		.filter(|&(_, line)| return !same(line, LINE))
		.collect();
}

#[test]
fn layout_traffic_lights_sit_at_16_19_on_the_line_of_the_top_row() {
	let [close, ..] = window_chrome().traffic_light_rects().expect("the window has traffic lights");

	assert!(same(close[0], 16.0) && same(close[1], 19.0), "the close button is at {close:?}");
	assert!(same(middle(close), LINE), "the lights have their middle at {}", middle(close));
}

#[test]
fn layout_sidebar_shown_puts_the_profile_the_hide_button_and_the_breadcrumb_on_the_line_of_the_traffic_lights() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let keys = ["toolbar", "profile", "sidebar-toggle", "session/path"];

	assert!(runtime.state.sidebar.is_open(), "the sidebar does not show");
	assert_eq!(off_the_line(&runtime, &keys), [], "these middles are not at {LINE}");
}

#[test]
fn layout_sidebar_hidden_puts_the_show_button_and_the_breadcrumb_on_the_line_of_the_traffic_lights() {
	let mut runtime = runtime_with(fixtures::claude_code_edits_and_plan());

	runtime.click("sidebar-toggle");
	rest(&mut runtime);

	assert!(!runtime.state.sidebar.is_open(), "the sidebar still shows");
	assert_eq!(
		off_the_line(&runtime, &["toolbar", "sidebar-toggle", "session/path"]),
		[],
		"these middles are not at {LINE}"
	);
}

#[test]
fn layout_sidebar_button_stays_at_the_same_height_when_the_sidebar_hides_and_shows_again() {
	let mut runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let mut heights = vec![rect(&runtime, "sidebar-toggle")[1]];

	for _ in 0..2 {
		runtime.click("sidebar-toggle");
		rest(&mut runtime);
		heights.push(rect(&runtime, "sidebar-toggle")[1]);
	}

	assert!(heights.iter().all(|&height| return same(height, heights[0])), "the button moves: {heights:?}");
}

#[test]
fn layout_search_field_keeps_its_place_under_the_first_row_of_the_sidebar() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let search = rect(&runtime, "search");

	// T-0076 put the search field 68 points from the top of the window, under a first row 48 points high.
	assert!(same(search[1], 68.0), "the search field starts at {}", search[1]);
}

#[test]
fn layout_first_row_of_the_sidebar_and_top_row_of_the_panel_drag_the_window() {
	let mut runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let frame = Sizes::standard().frame_inset;
	let band = frame + Sizes::standard().top_row_height;
	let sidebar = rect(&runtime, "sidebar-region");
	let panel = rect(&runtime, "main");
	let profile = rect(&runtime, "profile");

	let dragging = [
		("the left edge of the sidebar", 1.0, 1.0),
		("the profile", profile[0] + 1.0, middle(profile)),
		("the end of the first row", right(sidebar) - DRAG_TRAVEL, band - 1.0),
		("the strip above the panel", panel[0] + panel[2] / 2.0, frame / 2.0),
		("the top row of the panel", panel[0] + panel[2] / 2.0, frame + 1.0),
	];

	for (place, horizontal, vertical) in dragging {
		assert!(
			drags_the_window(&mut runtime, horizontal, vertical),
			"a press on {place} at {horizontal}, {vertical} does not move the window"
		);
	}

	let menu = rect(&runtime, "session/menu");
	let still = [
		("the transcript", panel[0] + panel[2] / 2.0, band + DRAG_TRAVEL),
		("the menu of the session", menu[0] + 1.0, middle(menu)),
	];

	for (place, horizontal, vertical) in still {
		assert!(
			!drags_the_window(&mut runtime, horizontal, vertical),
			"a press on {place} at {horizontal}, {vertical} moves the window"
		);
	}
}

#[test]
fn layout_double_press_on_the_top_row_of_the_panel_and_the_strip_above_it_zooms_the_window() {
	let mut runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let panel = rect(&runtime, "main");
	let horizontal = panel[0] + panel[2] / 2.0;

	for (place, vertical) in [("the strip above the panel", 4.0), ("the top row of the panel", LINE)] {
		let mut actions = Vec::new();

		for _ in 0..2 {
			runtime.pointer_move(horizontal, vertical);
			runtime.pointer_down(horizontal, vertical);
			actions.push(runtime.take_titlebar_action());
			runtime.pointer_up(horizontal, vertical);
		}

		runtime.frame(0.0);

		assert_eq!(
			actions.last(),
			Some(&Some(TitlebarAction::DoubleClick)),
			"a double press on {place} gives {actions:?}"
		);
	}
}

#[test]
fn layout_settings_button_sits_at_the_bottom_left_of_the_sidebar() {
	let runtime = runtime_with(fixtures::row());
	let theme = BuiltInTheme::JadeDark.theme();
	let sidebar = rect(&runtime, "sidebar-region");
	let settings = element(&runtime, "settings").expect("the sidebar has no settings button");

	assert_eq!(settings.accessible_name.as_deref(), Some("Settings"));
	assert!(!settings.disabled, "the settings button cannot be pressed");

	let [left, top, _, height] = settings.rect;

	assert!(left - sidebar[0] <= theme.spacing.small, "the button starts at {left}");
	assert!(bottom(sidebar) - (top + height) <= theme.sizes.control_height, "the button ends at {}", top + height);
}
