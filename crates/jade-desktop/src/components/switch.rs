use rune::El;
use rune::col;
use rune::row;
use rune::text;
use rune_kit::Switch as KitSwitch;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives the switch its handler.
type Bind = Box<dyn FnOnce(KitSwitch) -> KitSwitch>;

/// A setting that is on or off, as a row of a form: its label and a line that describes it, then the switch at the
/// end. A note or an error goes under the row. It fills the width of its parent.
pub struct Switch {
	label: String,
	description: Option<String>,
	note: Option<String>,
	error: Option<String>,
	action: Option<El>,
	on: bool,
	disabled: bool,
	toggle: Option<Bind>,
}

impl Switch {
	/// A switch called `label`, on when `on`.
	#[must_use]
	pub fn new(label: impl Into<String>, on: bool) -> Self {
		return Self {
			label: label.into(),
			description: None,
			note: None,
			error: None,
			action: None,
			on,
			disabled: false,
			toggle: None,
		};
	}

	/// A line under the label that says what the switch does.
	#[must_use]
	pub fn description(mut self, description: Option<impl Into<String>>) -> Self {
		self.description = description.map(Into::into);

		return self;
	}

	/// A line under the row, such as where its value comes from.
	#[must_use]
	pub fn note(mut self, note: Option<impl Into<String>>) -> Self {
		self.note = note.map(Into::into);

		return self;
	}

	/// What went wrong with the last change, in place of the note.
	#[must_use]
	pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
		self.error = error.map(Into::into);

		return self;
	}

	/// An action before the switch, such as a button that resets the value.
	#[must_use]
	pub fn action(mut self, action: Option<El>) -> Self {
		self.action = action;

		return self;
	}

	/// Whether the switch can change now.
	#[must_use]
	pub const fn disabled(mut self, disabled: bool) -> Self {
		self.disabled = disabled;

		return self;
	}

	/// Called when the person flips the switch.
	#[must_use]
	pub fn on_toggle<S, Toggle>(mut self, toggle: Toggle) -> Self
	where
		S: 'static,
		Toggle: Fn(&mut S) + 'static,
	{
		self.toggle = Some(Box::new(move |switch: KitSwitch| return switch.on_toggle(toggle)));

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let colors = &theme.colors;

		let mut switch = KitSwitch::new(self.on)
			.label(self.label.as_str())
			.hide_label()
			.disabled(self.disabled);

		if let Some(toggle) = self.toggle {
			switch = toggle(switch);
		}

		// rune-kit draws the description of a switch beside it, so the switch takes it as its accessible description
		// only, and the words beside it stay out of the accessibility tree.
		// The track is 16 points tall, so its box grows to the smallest target around it.
		let mut switch = switch.build(kit).key("switch").min_h(theme.sizes.minimum_target);

		if let Some(description) = &self.description {
			switch = switch.description(description.as_str());
		}

		let mut words = col().grow(1.0).shrink().gap(theme.spacing.extra_small).child(
			text(self.label)
				.font(theme.typography.label)
				.color(colors.text_primary)
				.wrap()
				.a11y_hidden(),
		);

		if let Some(description) = self.description {
			words = words.child(
				text(description)
					.font(theme.typography.caption)
					.color(colors.text_secondary)
					.wrap()
					.a11y_hidden(),
			);
		}

		let line = row()
			.w_full()
			.min_h(theme.sizes.minimum_target)
			.items_center()
			.gap(theme.spacing.small)
			.child(words)
			.children(self.action)
			.child(switch);

		let under = match (self.error, self.note) {
			(Some(error), _) => Some(
				text(error)
					.key("error")
					.role("alert")
					.font(theme.typography.caption)
					.color(colors.danger.foreground)
					.wrap(),
			),
			(None, Some(note)) => Some(
				text(note)
					.key("note")
					.font(theme.typography.caption)
					.color(colors.text_secondary)
					.wrap(),
			),
			(None, None) => None,
		};

		return col().w_full().gap(theme.spacing.extra_small).child(line).children(under);
	}
}
