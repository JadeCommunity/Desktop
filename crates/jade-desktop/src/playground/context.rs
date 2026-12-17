//! The theme and the `rune-kit` tokens that every story reads, built once.

use std::sync::OnceLock;

use rune::El;
use rune::col;
use rune_kit::Kit;

use crate::theme::Theme;

pub struct Dark {
	pub theme: Theme,
	pub kit: Kit,
}

pub fn dark() -> &'static Dark {
	static DARK: OnceLock<Dark> = OnceLock::new();

	return DARK.get_or_init(|| {
		let theme = Theme::dark();

		return Dark { kit: theme.kit(), theme };
	});
}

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
