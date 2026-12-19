use rune::App;
use rune::AppSpec;
use rune::Chrome;
use rune::Tx;

use super::ShellState;
use super::view;
use crate::icons::install;
use crate::theme::Theme;
use crate::theme::install_fonts;

/// The size of the window when it opens, in points.
const WINDOW_SIZE: (f32, f32) = (1120.0, 760.0);

/// The smallest size the person can resize the window to, in points.
const WINDOW_MINIMUM_SIZE: (f32, f32) = (720.0, 480.0);

/// The desktop application, with the first-open state until a list fills it.
#[must_use]
pub fn application() -> App<ShellState> {
	let typography = Theme::dark().typography;

	install();
	install_fonts();

	return App::new(AppSpec {
		families: (typography.interface_family, typography.monospace_family),
		min_size: Some(WINDOW_MINIMUM_SIZE),
		poll: Some(poll),
		..AppSpec::new("Jade", WINDOW_SIZE, ShellState::default, view)
	})
	.chrome(window_chrome());
}

/// Runs at the start of each frame and after each handler, so the preference file follows the window.
fn poll(state: &mut ShellState, _seconds: f64, _transaction: &mut Tx) -> bool {
	state.keep_preferences();

	return false;
}

/// The frame of the window: the content under a transparent title bar, with the traffic lights placed by Jade.
///
/// On macOS the lights sit a little above the middle of the band that the sidebar's first row and the top row of the
/// main panel share (D-0109), in line with the content of the sidebar. `AppKit` would put them at the top-left corner,
/// over the name of the profile. Only the regions that the views mark move the window, so that
/// `AppKit`'s band of 28 points does not decide where a drag starts.
#[must_use]
pub fn window_chrome() -> Chrome {
	let theme = Theme::dark();
	let sizes = &theme.sizes;
	let top = sizes.frame_inset + (sizes.header_height - Chrome::TRAFFIC_LIGHT) / 2.0 - sizes.window_buttons_lift;

	return Chrome { traffic_lights: Some((theme.spacing.large, top)), drag_regions: true, ..Chrome::DEFAULT };
}
