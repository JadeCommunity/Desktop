use std::sync::OnceLock;

use super::ColorTokens;
use super::Theme;

/// A theme that ships with the desktop, until themes come from plugins (M-0002).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltInTheme {
	/// The dark palette of D-0092.
	JadeDark,
}

impl BuiltInTheme {
	/// The tokens of this theme, built on first use and shared after that.
	#[must_use]
	pub fn theme(self) -> &'static Theme {
		static JADE_DARK: OnceLock<Theme> = OnceLock::new();

		return match self {
			Self::JadeDark => JADE_DARK.get_or_init(|| return Theme::new(ColorTokens::jade_dark())),
		};
	}
}
