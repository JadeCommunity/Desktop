use rune::TextStyle;

/// The interface and monospace fonts, and the type styles built from them.
///
/// The interface font is the Inter that Rune bundles. The monospace font is the system one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Typography {
	pub interface_family: &'static str,

	pub monospace_family: &'static str,

	/// Timestamps, counts and the smallest labels.
	pub caption: TextStyle,

	/// Names of fields and controls.
	pub label: TextStyle,

	/// Running text.
	pub body: TextStyle,

	/// Body text that needs weight: row titles and buttons.
	pub body_emphasis: TextStyle,

	/// Titles of panels and cards.
	pub title: TextStyle,

	/// The title of a screen.
	pub heading: TextStyle,

	/// Code, identifiers and hashes.
	pub monospace: TextStyle,
}

impl Typography {
	pub(super) const fn standard() -> Self {
		return Self {
			interface_family: "Inter",
			monospace_family: "ui-monospace",
			caption: TextStyle::new(11.0, 400.0).lh(16.0),
			label: TextStyle::new(12.0, 500.0).lh(16.0),
			body: TextStyle::new(13.0, 400.0).lh(20.0),
			body_emphasis: TextStyle::new(13.0, 500.0).lh(20.0),
			title: TextStyle::new(14.0, 500.0).lh(21.0),
			heading: TextStyle::new(18.0, 600.0).lh(26.0),
			monospace: TextStyle::new(12.0, 400.0).mono().lh(18.0),
		};
	}
}
