use rune::El;
use rune::Icon;
use rune_kit::IconButtonVariant;

use crate::theme::Dark;
use crate::theme::dark;

/// A square button that shows a Reicon icon, as high as a field, on the raised surface.
pub struct IconButton {
	icon: &'static Icon,
	label: String,
}

impl IconButton {
	/// A button that shows `icon`. `label` names it for a screen reader and in its tooltip.
	#[must_use]
	pub fn new(icon: &'static Icon, label: impl Into<String>) -> Self {
		return Self { icon, label: label.into() };
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();

		return rune_kit::IconButton::new(self.icon)
			.variant(IconButtonVariant::Neutral)
			.label(self.label)
			.side(theme.sizes.control_height)
			.build(kit);
	}
}
