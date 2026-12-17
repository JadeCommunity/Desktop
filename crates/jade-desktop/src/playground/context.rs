//! The theme and the `rune-kit` tokens that every story reads, built once.

use rune::El;
use rune::col;

pub use crate::theme::Dark;
pub use crate::theme::dark;

/// The window background and padding around a story.
pub fn frame(body: El) -> El {
	let theme = &dark().theme;

	return col()
		.w_full()
		.h_full()
		.fill(theme.colors.background_window)
		.padding(theme.spacing.extra_large)
		.gap(theme.spacing.large)
		.items_start()
		.child(body);
}
