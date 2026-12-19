//! Jade's design tokens and the built-in themes made from them.
//!
//! Token names say what a value is for, never what it is. Every client reads the same names, and
//! plugins style only through variants and these tokens (D-0033). The colours of the dark theme
//! are Jade's own (D-0092), and its type and density follow D-0091.

use rune_kit::Kit;

mod appearance;
mod built_in;
mod colors;
mod contrast;
mod kit;
mod mix;
mod radii;
mod sizes;
mod spacing;
mod typography;

#[cfg(test)]
mod tests;

pub use appearance::Appearance;
pub use appearance::AppearanceMode;
pub use appearance::ThemeIdentifier;
pub use appearance::ThemeKind;
pub use built_in::BuiltInTheme;
pub use colors::ColorTokens;
pub use colors::StatusColors;
pub use contrast::contrast_ratio;
pub use radii::Radii;
pub use sizes::Sizes;
pub use spacing::Spacing;
pub use typography::Typography;
pub use typography::install_fonts;

/// The smallest contrast ratio between text and the background it sits on.
pub const MINIMUM_TEXT_CONTRAST: f32 = 4.5;

/// A complete set of tokens: colours, radii, spacing, sizes and type, and the `rune-kit` tokens built from them.
///
/// The view resolves one on each run and passes it down, so a component draws in the theme that the person picked.
#[derive(Clone, Debug)]
pub struct Theme {
	pub colors: ColorTokens,
	pub radii: Radii,
	pub spacing: Spacing,
	pub sizes: Sizes,
	pub typography: Typography,
	kit: Kit,
}

impl Theme {
	/// A theme in `colors`, with the radii, spacing, sizes and type that every theme shares.
	///
	/// It builds the `rune-kit` tokens, which solves translucent colours for the window's blend mode, so build a theme
	/// once and share it.
	#[must_use]
	pub fn new(colors: ColorTokens) -> Self {
		let radii = Radii::standard();
		let spacing = Spacing::standard();
		let sizes = Sizes::standard();
		let typography = Typography::standard();
		let kit = kit::kit(&colors, &radii, &spacing, &sizes, &typography);

		return Self { colors, radii, spacing, sizes, typography, kit };
	}

	/// The `rune-kit` tokens of this theme, which the components pass to the controls of `rune-kit`.
	#[must_use]
	pub const fn kit(&self) -> &Kit {
		return &self.kit;
	}
}
