use rune::ColorScheme;
use serde::Deserialize;
use serde::Serialize;

use super::BuiltInTheme;
use super::Theme;

/// Whether the desktop draws dark, light, or as macOS does (D-0108).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppearanceMode {
	/// Draws in the dark theme, whatever the system's appearance.
	Dark,

	/// Draws in the light theme, whatever the system's appearance.
	Light,

	/// Follows the appearance of the system, also when it changes while the window shows. A first launch starts in
	/// this mode, like the applications of macOS.
	#[default]
	System,
}

/// Whether a theme draws light text on dark surfaces or dark text on light ones. The person picks a theme for each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind {
	Dark,
	Light,
}

impl ThemeKind {
	/// The kind of an appearance that is dark when `dark` is.
	#[must_use]
	pub const fn from_dark(dark: bool) -> Self {
		if dark {
			return Self::Dark;
		}

		return Self::Light;
	}
}

/// The name of a theme in the preferences file: `jade-dark` and `jade-light` for the built-in themes, and
/// `<plugin>/<name>` for a theme that a plugin declares (M-0002).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ThemeIdentifier(String);

impl ThemeIdentifier {
	#[must_use]
	pub fn new(identifier: impl Into<String>) -> Self {
		return Self(identifier.into());
	}

	#[must_use]
	pub fn as_str(&self) -> &str {
		return &self.0;
	}
}

impl From<BuiltInTheme> for ThemeIdentifier {
	fn from(theme: BuiltInTheme) -> Self {
		return Self::new(theme.identifier());
	}
}

/// The appearance that the person picked: the mode, and the theme of each kind. It is a preference of the client for
/// the profile (D-0036).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Appearance {
	pub mode: AppearanceMode,

	/// The theme that draws while the appearance is dark.
	pub dark_theme: ThemeIdentifier,

	/// The theme that draws while the appearance is light.
	pub light_theme: ThemeIdentifier,
}

impl Default for Appearance {
	/// The appearance of a first launch: the system's, in Jade Dark and Jade Light.
	fn default() -> Self {
		return Self {
			mode: AppearanceMode::System,
			dark_theme: BuiltInTheme::JadeDark.into(),
			light_theme: BuiltInTheme::JadeLight.into(),
		};
	}
}

impl Appearance {
	/// Whether the window draws dark or light, when the system's appearance is dark when `system_dark` is.
	#[must_use]
	pub const fn kind(&self, system_dark: bool) -> ThemeKind {
		return match self.mode {
			AppearanceMode::Dark => ThemeKind::Dark,
			AppearanceMode::Light => ThemeKind::Light,
			AppearanceMode::System => ThemeKind::from_dark(system_dark),
		};
	}

	/// The theme that the person picked for `kind`.
	#[must_use]
	pub const fn theme_of(&self, kind: ThemeKind) -> &ThemeIdentifier {
		return match kind {
			ThemeKind::Dark => &self.dark_theme,
			ThemeKind::Light => &self.light_theme,
		};
	}

	/// Picks `theme` for `kind`.
	pub fn pick(&mut self, kind: ThemeKind, theme: ThemeIdentifier) {
		match kind {
			ThemeKind::Dark => self.dark_theme = theme,
			ThemeKind::Light => self.light_theme = theme,
		}
	}

	/// The theme that draws while the appearance is of `kind`: the one that the person picked for it.
	///
	/// A picked theme that is not there, or that is of the other kind, draws as the built-in theme of the kind. The
	/// preference keeps its identifier, so a theme of a plugin that comes back draws again.
	#[must_use]
	pub fn drawn(&self, kind: ThemeKind) -> BuiltInTheme {
		let picked = self.theme_of(kind).as_str();

		let built_in = BuiltInTheme::ALL
			.into_iter()
			.find(|theme| return theme.identifier() == picked && theme.kind() == kind);

		return built_in.unwrap_or_else(|| return BuiltInTheme::of_kind(kind));
	}

	/// The theme that the window draws in now, when the system's appearance is dark when `system_dark` is.
	#[must_use]
	pub fn theme(&self, system_dark: bool) -> &'static Theme {
		return self.drawn(self.kind(system_dark)).theme();
	}

	/// The appearance of the window's own chrome, such as its buttons and the panels of the system that it opens, so
	/// that they match a mode that differs from the system's.
	#[must_use]
	pub const fn color_scheme(&self) -> ColorScheme {
		return match self.mode {
			AppearanceMode::Dark => ColorScheme::Dark,
			AppearanceMode::Light => ColorScheme::Light,
			AppearanceMode::System => ColorScheme::System,
		};
	}
}
