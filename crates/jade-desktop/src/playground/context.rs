//! The theme that every story draws in, and the frame around a story.

use rune::Cx;
use rune::El;
use rune::col;

use crate::theme::BuiltInTheme;
use crate::theme::Theme;
use crate::theme::ThemeKind;

/// The theme of a story: the built-in theme of the appearance of its stage, which the Playground's switch sets, so
/// that each story shows in Jade Dark and in Jade Light.
pub fn story_theme<S>(context: &Cx<S>) -> &'static Theme {
	return BuiltInTheme::of_kind(ThemeKind::from_dark(context.system_dark())).theme();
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
