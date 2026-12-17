use rune::Color;

use super::mix::mix;

/// Colours for one state: text and icons, the wash behind them, and the edge of a box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusColors {
	pub foreground: Color,

	pub background: Color,

	pub border: Color,
}

impl StatusColors {
	/// A state whose wash and border are the foreground mixed into `surface`.
	fn over(foreground: Color, surface: Color) -> Self {
		return Self { foreground, background: mix(surface, foreground, 0.12), border: mix(surface, foreground, 0.35) };
	}
}

/// Colours by role. All of them are opaque.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorTokens {
	/// Behind the main content of the window.
	pub background_window: Color,

	/// Behind the sidebar.
	pub background_sidebar: Color,

	/// Cards, panels and fields that sit on the window.
	pub background_surface: Color,

	/// Menus, popovers and anything that floats over a surface.
	pub background_raised: Color,

	/// Dividers and the edges of quiet boxes.
	pub border_subtle: Color,

	/// The edges of controls and cards.
	pub border_default: Color,

	/// Hovered and selected edges.
	pub border_strong: Color,

	/// Titles, running text and values.
	pub text_primary: Color,

	/// Descriptions and the names of fields.
	pub text_secondary: Color,

	/// Timestamps, counts and placeholders.
	pub text_tertiary: Color,

	/// Primary actions, selection and links.
	pub accent: Color,

	/// Text and icons drawn on top of the accent.
	pub text_on_accent: Color,

	/// The ring that shows keyboard focus.
	pub focus_ring: Color,

	pub success: StatusColors,

	pub warning: StatusColors,

	pub danger: StatusColors,
}

impl ColorTokens {
	/// The dark theme: near-black greens with a mint accent.
	///
	/// The state colours are mixed into `background_surface` for their wash and border.
	#[must_use]
	pub fn dark() -> Self {
		let background_surface = rgb(0x0d, 0x22, 0x18);
		let accent = rgb(0x5f, 0xe3, 0xb0);

		return Self {
			background_window: rgb(0x07, 0x16, 0x0f),
			background_sidebar: rgb(0x04, 0x0e, 0x09),
			background_surface,
			background_raised: rgb(0x14, 0x31, 0x25),
			border_subtle: rgb(0x16, 0x30, 0x25),
			border_default: rgb(0x21, 0x45, 0x36),
			border_strong: rgb(0x36, 0x64, 0x4f),
			text_primary: rgb(0xe2, 0xf3, 0xea),
			text_secondary: rgb(0x9f, 0xc2, 0xae),
			text_tertiary: rgb(0x82, 0xa9, 0x95),
			accent,
			text_on_accent: rgb(0x03, 0x13, 0x0c),
			focus_ring: accent,
			success: StatusColors::over(rgb(0xa3, 0xe6, 0x6a), background_surface),
			warning: StatusColors::over(rgb(0xec, 0xc2, 0x5a), background_surface),
			danger: StatusColors::over(rgb(0xf4, 0x7f, 0x76), background_surface),
		};
	}
}

fn rgb(red: u8, green: u8, blue: u8) -> Color {
	return Color::srgb_u8(red, green, blue);
}
