use std::sync::OnceLock;

use rune_kit::Kit;

use super::Theme;

/// The dark theme and the `rune-kit` tokens built from it.
pub struct Dark {
	pub theme: Theme,
	pub kit: Kit,
}

/// The dark theme, built once. Building the kit solves translucent colours for the window's blend
/// mode, so every view shares this one.
pub fn dark() -> &'static Dark {
	static DARK: OnceLock<Dark> = OnceLock::new();

	return DARK.get_or_init(|| {
		let theme = Theme::dark();

		return Dark { kit: theme.kit(), theme };
	});
}
