use rune::App;
use rune::AppSpec;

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
		..AppSpec::new("Jade", WINDOW_SIZE, ShellState::default, view)
	});
}
