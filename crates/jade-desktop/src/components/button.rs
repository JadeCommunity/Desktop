use rune::El;
use rune_kit::ButtonVariant;

use crate::theme::Dark;
use crate::theme::dark;

/// A button with a label. The design uses one kind so far: the primary action of a screen, on the accent.
pub struct Button {
	label: String,
}

impl Button {
	/// The primary action of a screen, such as adding the first project.
	#[must_use]
	pub fn primary(label: impl Into<String>) -> Self {
		return Self { label: label.into() };
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();

		return rune_kit::Button::new(self.label)
			.variant(ButtonVariant::Submit)
			.build(kit)
			.h(theme.sizes.control_height);
	}
}
