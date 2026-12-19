//! The layout of the window (D-0100): the sidebar, and beside it the main area as a panel inset from the window, whose
//! top row shares its band with the first row of the sidebar (T-0076), and the traffic lights a little above its middle
//! (D-0109).

use rune::Runtime;
use rune::TitlebarAction;

use super::SIZE;
use super::bottom;
use super::element;
use super::rect;
use super::right;
use super::runtime_with;
use super::same;
use super::window_chrome;
use crate::shell::ShellState;
use crate::shell::fixtures;
use crate::theme::Theme;

/// How far the pointer travels after a press, past the distance that Linux waits for before it moves the window.
const DRAG_TRAVEL: f32 = 12.0;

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
	let frame = Theme::dark().sizes.frame_inset;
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
	let height = Theme::dark().sizes.header_height;

	assert!(title[0] > main[0] && right(title) < right(main), "the title is at {title:?}, the panel at {main:?}");
	assert!(
		title[1] >= main[1] && bottom(title) <= main[1] + height,
		"the title is at {title:?}, the panel at {main:?}"
	);

	assert!(rect(&runtime, "session/project-mark")[0] < title[0], "the project's mark does not lead the title");
	assert!(rect(&runtime, "session/menu")[0] > right(title), "the menu of the session does not follow the title");
}

#[test]
fn layout_traffic_lights_sit_6_points_above_the_middle_of_the_top_row_of_the_panel() {
	let runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let [close, ..] = window_chrome().traffic_light_rects().expect("the window has traffic lights");
	let lights = middle(close);

	// T-0076 put the close button at (16, 25), on the middle of the top row of the panel. The owner asked for it about 6
	// points higher (D-0109).
	assert!(same(close[0], 16.0) && same(close[1], 19.0), "the close button is at {close:?}");
	assert!(same(middle(rect(&runtime, "toolbar")) - lights, 6.0), "the lights are not 6 points above the top row");
	assert!(same(lights, middle(rect(&runtime, "profile"))), "the profile is not on the line of the lights");
	assert!(same(lights, middle(rect(&runtime, "sidebar-toggle"))), "the hide button is not on the line of the lights");
}

#[test]
fn layout_first_row_of_the_sidebar_and_top_row_of_the_panel_drag_the_window() {
	let mut runtime = runtime_with(fixtures::claude_code_edits_and_plan());
	let frame = Theme::dark().sizes.frame_inset;
	let band = frame + Theme::dark().sizes.header_height;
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
fn layout_settings_button_sits_at_the_bottom_left_of_the_sidebar() {
	let runtime = runtime_with(fixtures::row());
	let theme = Theme::dark();
	let sidebar = rect(&runtime, "sidebar-region");
	let settings = element(&runtime, "settings").expect("the sidebar has no settings button");

	assert_eq!(settings.accessible_name.as_deref(), Some("Settings"));
	assert!(!settings.disabled, "the settings button cannot be pressed");

	let [left, top, _, height] = settings.rect;

	assert!(left - sidebar[0] <= theme.spacing.small, "the button starts at {left}");
	assert!(bottom(sidebar) - (top + height) <= theme.sizes.control_height, "the button ends at {}", top + height);
}
