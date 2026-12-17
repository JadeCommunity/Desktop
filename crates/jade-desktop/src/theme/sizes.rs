/// Fixed sizes of the shell in points: widths of regions and the marks drawn on a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
	/// The width of the sidebar.
	pub sidebar_width: f32,

	/// The widest a message in the middle of an empty area gets.
	pub message_width: f32,

	/// The dot that says a session waits for the person.
	pub status_mark: f32,

	/// The spinner of a session whose turn is running.
	pub spinner: f32,

	/// The line that divides two regions of the window.
	pub divider: f32,
}

impl Sizes {
	pub(super) const fn standard() -> Self {
		return Self { sidebar_width: 280.0, message_width: 360.0, status_mark: 8.0, spinner: 12.0, divider: 1.0 };
	}
}
