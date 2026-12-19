use rune::El;
use rune::Tx;
use rune_kit::ButtonVariant;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives the button its press handler.
type Bind = Box<dyn FnOnce(rune_kit::Button) -> rune_kit::Button>;

/// A button with a label: the primary action of a screen, on the accent, a secondary action beside it, or a quiet action
/// inside a form.
pub struct Button {
	label: String,
	variant: ButtonVariant,
	disabled: bool,
	press: Option<Bind>,
}

impl Button {
	/// The primary action of a screen, such as adding the first project.
	#[must_use]
	pub fn primary(label: impl Into<String>) -> Self {
		return Self::of_variant(label, ButtonVariant::Submit);
	}

	/// An action beside the primary one, on the raised surface.
	#[must_use]
	pub fn secondary(label: impl Into<String>) -> Self {
		return Self::of_variant(label, ButtonVariant::Neutral);
	}

	/// An action that removes something, after the person confirmed it.
	#[must_use]
	pub fn danger(label: impl Into<String>) -> Self {
		return Self::of_variant(label, ButtonVariant::Danger);
	}

	/// A small action inside a form that stays out of the way of the fields, such as resetting one: muted text on no
	/// surface until the pointer rests on it, as tall as the smallest target.
	#[must_use]
	pub fn quiet(label: impl Into<String>) -> Self {
		return Self::of_variant(label, ButtonVariant::GhostMuted);
	}

	/// Whether the button can be pressed now. A disabled button keeps its press handler and never calls it.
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
		self.press = Some(Box::new(move |button: rune_kit::Button| return button.on_press(press)));

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let mut button = rune_kit::Button::new(self.label).variant(self.variant).disabled(self.disabled);

		if let Some(press) = self.press {
			button = press(button);
		}

		let height = match self.variant {
			ButtonVariant::GhostMuted => theme.sizes.minimum_target,
			_ => theme.sizes.control_height,
		};

		return button.build(kit).h(height);
	}

	fn of_variant(label: impl Into<String>, variant: ButtonVariant) -> Self {
		return Self { label: label.into(), variant, disabled: false, press: None };
	}
}
