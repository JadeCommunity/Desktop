use rune::El;
use rune::Icon;
use rune::Tx;
use rune_kit::IconButtonVariant;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives the button its press handler.
type Bind = Box<dyn FnOnce(rune_kit::IconButton) -> rune_kit::IconButton>;

/// A square button that shows a Reicon icon, as high as a field, on the raised surface.
pub struct IconButton {
	icon: &'static Icon,
	label: String,
	press: Option<Bind>,
}

impl IconButton {
	/// A button that shows `icon`. `label` names it for a screen reader and in its tooltip.
	#[must_use]
	pub fn new(icon: &'static Icon, label: impl Into<String>) -> Self {
		return Self { icon, label: label.into(), press: None };
	}

	/// Called when the person presses the button.
	#[must_use]
	pub fn on_press<S, Press>(mut self, press: Press) -> Self
	where
		S: 'static,
		Press: Fn(&mut S, &mut Tx) + 'static,
	{
		self.press = Some(Box::new(move |button: rune_kit::IconButton| return button.on_press(press)));

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();

		let mut button = rune_kit::IconButton::new(self.icon)
			.variant(IconButtonVariant::Neutral)
			.label(self.label)
			.side(theme.sizes.control_height);

		if let Some(press) = self.press {
			button = press(button);
		}

		return button.build(kit);
	}
}
