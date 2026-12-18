//! Jade's design tokens and the dark fallback theme built from them.
//!
//! Token names say what a value is for, never what it is. Every client reads the same names, and
//! plugins style only through variants and these tokens (D-0033). The colours of the dark theme
//! are Jade's own (D-0092), and its type and density follow D-0091.

mod colors;
mod contrast;
mod kit;
mod mix;
mod radii;
mod shared;
mod sizes;
mod spacing;
mod typography;

#[cfg(test)]
mod tests;

pub use colors::ColorTokens;
pub use colors::StatusColors;
pub use contrast::contrast_ratio;
pub use radii::Radii;
pub use shared::Dark;
pub use shared::dark;
pub use sizes::Sizes;
pub use spacing::Spacing;
pub use typography::Typography;
pub use typography::install_fonts;

/// The smallest contrast ratio between text and the background it sits on.
pub const MINIMUM_TEXT_CONTRAST: f32 = 4.5;

/// A complete set of tokens: colours, radii, spacing, sizes and type.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
	pub colors: ColorTokens,
	pub radii: Radii,
	pub spacing: Spacing,
	pub sizes: Sizes,
	pub typography: Typography,
}

impl Theme {
	/// The dark theme that Jade uses when no theme plugin is on.
	#[must_use]
	pub fn dark() -> Self {
		return Self {
			colors: ColorTokens::dark(),
			radii: Radii::standard(),
			spacing: Spacing::standard(),
			sizes: Sizes::standard(),
			typography: Typography::standard(),
		};
	}
}
