use rune::TextStyle;

/// IBM Plex Mono Regular, under the SIL Open Font License (`fonts/IBMPlexMono-LICENSE.txt`). The desktop bundles it so
/// that code looks the same on every system (D-0099).
pub(super) const MONOSPACE_FONT: &[u8] = include_bytes!("../../fonts/IBMPlexMono-Regular.ttf");

/// Registers the fonts that the desktop bundles with Rune. Call it before the first window opens.
pub fn install_fonts() {
	rune::text::add_static_font(MONOSPACE_FONT);
}

/// The interface and monospace fonts, and the type styles built from them.
///
/// The interface font is the Inter that Rune bundles, at weights 400 and 500 only. Body text is 13 points and meta
/// text 12 (D-0091). Line heights sit on the 4 point grid. The monospace font is IBM Plex Mono, which
/// [`install_fonts`] registers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
	pub interface_family: &'static str,

	pub monospace_family: &'static str,

	/// Meta text: project and host names, timestamps, counts and the smallest labels.
	pub caption: TextStyle,

	/// Meta text that needs weight: names of fields, controls and groups.
	pub label: TextStyle,

	/// Times and counts that line up in a column: meta text in tabular figures.
	pub figures: TextStyle,

	/// Running text and row titles.
	pub body: TextStyle,

	/// Body text that needs weight: buttons.
	pub body_emphasis: TextStyle,

	/// Titles of panels and cards, and the name of the profile.
	pub title: TextStyle,

	/// The title of a screen. Weight 500, like every heading (D-0092).
	pub heading: TextStyle,

	/// Code, identifiers and hashes.
	pub monospace: TextStyle,
}

impl Typography {
	/// The type that every theme shares.
	#[must_use]
	pub const fn standard() -> Self {
		let caption = TextStyle::new(12.0, 400.0).lh(16.0);

		return Self {
			interface_family: "Inter",
			monospace_family: "IBM Plex Mono",
			caption,
			label: TextStyle::new(12.0, 500.0).lh(16.0),
			figures: caption.features("'tnum' 1"),
			body: TextStyle::new(13.0, 400.0).lh(20.0),
			body_emphasis: TextStyle::new(13.0, 500.0).lh(20.0),
			title: TextStyle::new(14.0, 500.0).lh(20.0),
			heading: TextStyle::new(18.0, 500.0).lh(24.0),
			monospace: TextStyle::new(12.0, 400.0).mono().lh(16.0),
		};
	}
}
