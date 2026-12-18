use rune::El;
use rune::Icon;
use rune::Tx;
use rune_kit::IconButtonVariant;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives the button its press handler.
type Bind = Box<dyn FnOnce(rune_kit::IconButton) -> rune_kit::IconButton>;

/// A square button that shows a Reicon icon, as high as a field: on the raised surface, on the accent, or quiet with no
/// surface until the pointer rests on it.
pub struct IconButton {
	icon: &'static Icon,
	label: String,
	variant: IconButtonVariant,
	disabled: bool,
	press: Option<Bind>,
}

impl IconButton {
	/// A button that shows `icon`. `label` names it for a screen reader and in its tooltip.
	#[must_use]
	pub fn new(icon: &'static Icon, label: impl Into<String>) -> Self {
		return Self { icon, label: label.into(), variant: IconButtonVariant::Neutral, disabled: false, press: None };
	}

	/// The primary action of a view, on the accent, such as sending a prompt.
	#[must_use]
	pub fn primary(icon: &'static Icon, label: impl Into<String>) -> Self {
		return Self { variant: IconButtonVariant::Submit, ..Self::new(icon, label) };
	}

	/// A button that stays out of the way of what it sits beside, such as the menu of the open session in the top row:
	/// a muted icon on no surface, which brightens under the pointer.
	#[must_use]
	pub fn quiet(icon: &'static Icon, label: impl Into<String>) -> Self {
		return Self { variant: IconButtonVariant::GhostMuted, ..Self::new(icon, label) };
	}

	/// Whether the button can be pressed now.
	#[must_use]
	pub const fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;

		return self;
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
			.variant(self.variant)
			.disabled(self.disabled)
			.label(self.label)
			.side(theme.sizes.control_height);

		if let Some(press) = self.press {
			button = press(button);
		}

		return button.build(kit);
	}
}
