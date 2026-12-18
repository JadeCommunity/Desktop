//! The sidebar's edge and its button: the person drags the edge between its limits, a double press puts it back, and the
//! button hides and shows the sidebar (T-0077).

use rune::Runtime;

use super::element;
use super::rect;
use super::right;
use super::runtime_with;
use super::same;
use super::window_chrome;
use crate::shell::ShellState;
use crate::shell::fixtures;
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
