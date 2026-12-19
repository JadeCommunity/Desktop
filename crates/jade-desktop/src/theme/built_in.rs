use std::sync::OnceLock;

use super::ColorTokens;
use super::Theme;
use super::ThemeKind;

/// A theme that ships with the desktop, until themes come from plugins (M-0002).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltInTheme {
	/// The dark palette of D-0092.
	JadeDark,

	/// The light palette of D-0108, on the direction of Jade Dark.
	JadeLight,
}

impl BuiltInTheme {
	/// Every built-in theme, in the order that a list of themes shows them.
	pub const ALL: [Self; 2] = [Self::JadeDark, Self::JadeLight];

	/// The built-in theme of `kind`, which draws when the theme that the person picked for it is not there.
	#[must_use]
	pub const fn of_kind(kind: ThemeKind) -> Self {
		return match kind {
			ThemeKind::Dark => Self::JadeDark,
			ThemeKind::Light => Self::JadeLight,
		};
	}

	/// What the preferences file keeps for this theme. A theme plugin names its themes `<plugin>/<name>` (M-0002), so
	/// a built-in name never takes a slash.
	#[must_use]
	pub const fn identifier(self) -> &'static str {
		return match self {
			Self::JadeDark => "jade-dark",
			Self::JadeLight => "jade-light",
		};
	}

	/// The name that the person reads.
	#[must_use]
	pub const fn name(self) -> &'static str {
		return match self {
			Self::JadeDark => "Jade Dark",
			Self::JadeLight => "Jade Light",
		};
	}

	#[must_use]
	pub const fn kind(self) -> ThemeKind {
		return match self {
			Self::JadeDark => ThemeKind::Dark,
			Self::JadeLight => ThemeKind::Light,
		};
	}

	/// The tokens of this theme, built on first use and shared after that.
	#[must_use]
	pub fn theme(self) -> &'static Theme {
		static JADE_DARK: OnceLock<Theme> = OnceLock::new();
		static JADE_LIGHT: OnceLock<Theme> = OnceLock::new();

		return match self {
			Self::JadeDark => JADE_DARK.get_or_init(|| return Theme::new(ColorTokens::jade_dark())),
			Self::JadeLight => JADE_LIGHT.get_or_init(|| return Theme::new(ColorTokens::jade_light())),
		};
	}
}
