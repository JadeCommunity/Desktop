//! The theme that every story draws in, and the frame around a story.

use rune::El;
use rune::col;

use crate::theme::BuiltInTheme;
use crate::theme::Theme;

/// The theme of the stories.
pub fn story_theme() -> &'static Theme {
	return BuiltInTheme::JadeDark.theme();
}

/// The window background and padding around a story.
pub fn frame(theme: &Theme, body: El) -> El {
	return col()
		.w_full()
		.h_full()
		.fill(theme.colors.background_window)
		.padding(theme.spacing.extra_large)
		.gap(theme.spacing.large)
		.items_start()
		.child(body);
}
