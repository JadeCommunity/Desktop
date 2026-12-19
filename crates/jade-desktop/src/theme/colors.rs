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

	/// What is alive and what is selected: a running turn, the selection and the primary action. The one colour of the
	/// chrome (D-0092).
	pub accent: Color,

	/// Text and icons drawn on top of the accent.
	pub text_on_accent: Color,

	/// The ring that shows keyboard focus.
	pub focus_ring: Color,

	pub success: StatusColors,

	pub warning: StatusColors,

	pub danger: StatusColors,

	/// The squares behind the letter of a project, under text in `text_primary`. A project takes one by its name.
	pub project_marks: [Color; PROJECT_MARK_HUES.len()],
}

/// The hues of the letter marks of the projects, in degrees around the `OKLab` circle.
const PROJECT_MARK_HUES: [f32; 8] = [20.0, 65.0, 110.0, 155.0, 200.0, 245.0, 290.0, 335.0];

/// The lightness and the chroma of the letter marks in `OKLab`, dark and muted enough for `text_primary` on top.
const PROJECT_MARK_LIGHTNESS: f32 = 0.47;
const PROJECT_MARK_CHROMA: f32 = 0.08;

impl ColorTokens {
	/// The dark theme of D-0092: a graphite ramp tinted a hair toward green, with the jade mint as the one accent.
	///
	/// The hairlines are `text_primary` mixed into the window, so they stay opaque. The state colours are mixed into
	/// `background_surface` for their wash and border. Muted text and the negative colour are a step lighter than the
	/// starting values of D-0092, which stay below 4.5 to 1 on the raised background.
	#[must_use]
	pub fn jade_dark() -> Self {
		let background_window = rgb(0x13, 0x15, 0x14);
		let background_surface = rgb(0x19, 0x1b, 0x1a);
		let text_primary = rgb(0xed, 0xed, 0xed);
		let accent = rgb(0x5f, 0xe3, 0xb0);
		let hairline = |amount| return mix(background_window, text_primary, amount);

		return Self {
			background_window,
			background_sidebar: rgb(0x0e, 0x0f, 0x0f),
			background_surface,
			background_raised: rgb(0x23, 0x25, 0x24),
			border_subtle: hairline(0.08),
			border_default: hairline(0.12),
			border_strong: hairline(0.2),
			text_primary,
			text_secondary: rgb(0xa3, 0xa6, 0xa4),
			text_tertiary: rgb(0x8b, 0x8e, 0x8c),
			accent,
			text_on_accent: rgb(0x0e, 0x0f, 0x0f),
			focus_ring: accent,
			success: StatusColors::over(rgb(0x4c, 0xc3, 0x8a), background_surface),
			warning: StatusColors::over(rgb(0xe2, 0xa3, 0x3a), background_surface),
			danger: StatusColors::over(rgb(0xed, 0x62, 0x66), background_surface),
			project_marks: PROJECT_MARK_HUES.map(project_mark),
		};
	}

	/// The colour of the letter mark of the project named `name`. A name always takes the same colour.
	#[must_use]
	pub fn project_mark(&self, name: &str) -> Color {
		// FNV-1a: small, and stable across runs and releases, unlike the hasher of the standard library.
		let hash = name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
			return (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
		});

		let count = self.project_marks.len() as u64;
		let index = usize::try_from(hash % count).unwrap_or_default();

		return self.project_marks[index];
	}
}

/// A letter mark at `degrees` around the `OKLab` circle, at the lightness and the chroma that every mark shares.
fn project_mark(degrees: f32) -> Color {
	let hue = degrees.to_radians();

	return Color::from_oklab([
		PROJECT_MARK_LIGHTNESS,
		PROJECT_MARK_CHROMA * hue.cos(),
		PROJECT_MARK_CHROMA * hue.sin(),
		1.0,
	]);
}

fn rgb(red: u8, green: u8, blue: u8) -> Color {
	return Color::srgb_u8(red, green, blue);
}
