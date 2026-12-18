use rune::El;
use rune_kit::Checkbox as KitCheckbox;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives the box its handler.
type Bind = Box<dyn FnOnce(KitCheckbox) -> KitCheckbox>;

/// A box that the person ticks, with a label and a line under it that wrap to the width they get.
pub struct Checkbox {
	label: String,
	description: Option<String>,
	checked: bool,
	disabled: bool,
	toggle: Option<Bind>,
}

impl Checkbox {
	/// A box called `label`, ticked when `checked`.
	#[must_use]
	pub fn new(label: impl Into<String>, checked: bool) -> Self {
		return Self { label: label.into(), description: None, checked, disabled: false, toggle: None };
	}

	/// A line under the label.
	#[must_use]
	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());

		return self;
	}

	/// Whether the box can change now.
	#[must_use]
	pub const fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;

		return self;
	}

	/// Called when the person ticks or clears the box.
	#[must_use]
	pub fn on_toggle<S, Toggle>(mut self, toggle: Toggle) -> Self
	where
		S: 'static,
		Toggle: Fn(&mut S) + 'static,
	{
		self.toggle = Some(Box::new(move |checkbox: KitCheckbox| return checkbox.on_toggle(toggle)));

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let mut checkbox = KitCheckbox::new(self.checked)
			.label(self.label)
			.wrap()
			.gap(theme.spacing.small)
			.disabled(self.disabled);

		if let Some(description) = self.description {
			checkbox = checkbox.description(description);
		}

		if let Some(toggle) = self.toggle {
			checkbox = toggle(checkbox);
		}

		return checkbox.build(kit);
	}
}
