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

/// The colours that a theme picks. Its hairlines, the washes of its states and the letter marks of the projects follow
/// from them by the same rules in every theme.
struct Palette {
	background_window: Color,
	background_sidebar: Color,
	background_surface: Color,
	background_raised: Color,
	text_primary: Color,
	text_secondary: Color,
	text_tertiary: Color,
	accent: Color,
	text_on_accent: Color,
	success: Color,
	warning: Color,
	danger: Color,

	/// The lightness of the letter marks in `OKLab`, far enough from `text_primary` for the letter on top.
	project_mark_lightness: f32,

	/// The chroma of the letter marks in `OKLab`, muted enough to sit in the ramp.
	project_mark_chroma: f32,
}

impl ColorTokens {
	/// Jade Dark, the dark theme of D-0092: a graphite ramp tinted a hair toward green, with the jade mint as the one
	/// accent.
	///
	/// Muted text and the negative colour are a step lighter than the starting values of D-0092, which stay below 4.5
	/// to 1 on the raised background. The letter marks are dark under light text.
	#[must_use]
	pub fn jade_dark() -> Self {
		return Self::from_palette(&Palette {
			background_window: rgb(0x13, 0x15, 0x14),
			background_sidebar: rgb(0x0e, 0x0f, 0x0f),
			background_surface: rgb(0x19, 0x1b, 0x1a),
			background_raised: rgb(0x23, 0x25, 0x24),
			text_primary: rgb(0xed, 0xed, 0xed),
			text_secondary: rgb(0xa3, 0xa6, 0xa4),
			text_tertiary: rgb(0x8b, 0x8e, 0x8c),
			accent: rgb(0x5f, 0xe3, 0xb0),
			text_on_accent: rgb(0x0e, 0x0f, 0x0f),
			success: rgb(0x4c, 0xc3, 0x8a),
			warning: rgb(0xe2, 0xa3, 0x3a),
			danger: rgb(0xed, 0x62, 0x66),
			project_mark_lightness: 0.47,
			project_mark_chroma: 0.08,
		});
	}

	/// Jade Light (D-0108): the ramp of Jade Dark as light graphite, with the jade stone's deep green as the accent.
	///
	/// The window is near white, cards are white, the sidebar is a step darker, and the raised background a step darker
	/// again, so the open row and menus read darker. The mint reaches only 1.3 to 1.6 to 1 on these surfaces, so the
	/// accent keeps its hue at the lightest shade that reaches 4.6 on each surface and under white text, which leaves
	/// room for the rounding of Rune's colours. The states keep the hues of Jade Dark, darkened the same way, except
	/// success, which moves from hue 159 to 145 so that it does not sit beside the accent. The letter marks are light
	/// under dark text.
	#[must_use]
	pub fn jade_light() -> Self {
		return Self::from_palette(&Palette {
			background_window: rgb(0xfa, 0xfb, 0xfa),
			background_sidebar: rgb(0xf2, 0xf3, 0xf2),
			background_surface: rgb(0xff, 0xff, 0xff),
			background_raised: rgb(0xe6, 0xe8, 0xe7),
			text_primary: rgb(0x1a, 0x1c, 0x1b),
			text_secondary: rgb(0x52, 0x56, 0x54),
			text_tertiary: rgb(0x61, 0x65, 0x63),
			accent: rgb(0x06, 0x75, 0x54),
			text_on_accent: rgb(0xff, 0xff, 0xff),
			success: rgb(0x1d, 0x76, 0x29),
			warning: rgb(0x8b, 0x5e, 0x02),
			danger: rgb(0xbc, 0x34, 0x3f),
			project_mark_lightness: 0.86,
			project_mark_chroma: 0.06,
		});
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

	/// The tokens of `palette`. The hairlines are `text_primary` mixed into the window, so they stay opaque. The state
	/// colours are mixed into `background_surface` for their wash and border.
	fn from_palette(palette: &Palette) -> Self {
		let hairline = |amount| return mix(palette.background_window, palette.text_primary, amount);
		let state = |foreground| return StatusColors::over(foreground, palette.background_surface);

		let project_marks = PROJECT_MARK_HUES.map(|degrees| {
			return project_mark(degrees, palette.project_mark_lightness, palette.project_mark_chroma);
		});

		return Self {
			background_window: palette.background_window,
			background_sidebar: palette.background_sidebar,
			background_surface: palette.background_surface,
			background_raised: palette.background_raised,
			border_subtle: hairline(0.08),
			border_default: hairline(0.12),
			border_strong: hairline(0.2),
			text_primary: palette.text_primary,
			text_secondary: palette.text_secondary,
			text_tertiary: palette.text_tertiary,
			accent: palette.accent,
			text_on_accent: palette.text_on_accent,
			focus_ring: palette.accent,
			success: state(palette.success),
			warning: state(palette.warning),
			danger: state(palette.danger),
			project_marks,
		};
	}
}

/// A letter mark at `degrees` around the `OKLab` circle, at the lightness and the chroma that the marks of a theme
/// share.
fn project_mark(degrees: f32, lightness: f32, chroma: f32) -> Color {
	let hue = degrees.to_radians();

	return Color::from_oklab([lightness, chroma * hue.cos(), chroma * hue.sin(), 1.0]);
}

fn rgb(red: u8, green: u8, blue: u8) -> Color {
	return Color::srgb_u8(red, green, blue);
}
