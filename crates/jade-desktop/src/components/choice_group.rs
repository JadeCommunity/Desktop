use rune::El;
use rune::Tx;
use rune_kit::RadioGroup;
use rune_kit::RadioItem;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives a choice its handler.
type Bind = Box<dyn FnOnce(RadioItem) -> RadioItem>;

/// One choice of a [`ChoiceGroup`]: a name, a line under it, and whether it is the one chosen.
pub struct Choice {
	key: String,
	label: String,
	description: Option<String>,
	chosen: bool,
	select: Option<Bind>,
}

impl Choice {
	/// A choice called `label`, keyed `key` in the view. It cannot be chosen until it has a handler.
	#[must_use]
	pub fn new(key: impl Into<String>, label: impl Into<String>, chosen: bool) -> Self {
		return Self { key: key.into(), label: label.into(), description: None, chosen, select: None };
	}

	/// A line under the name, such as the folder of a project or what an agent needs before it can start.
	#[must_use]
	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());

		return self;
	}

	/// Called when the person chooses it.
	#[must_use]
	pub fn on_select<S, Select>(mut self, select: Select) -> Self
	where
		S: 'static,
		Select: Fn(&mut S, &mut Tx) + 'static,
	{
		self.select = Some(Box::new(move |item: RadioItem| return item.on_select_tx(select)));

		return self;
	}
}

/// A list of choices of which the person picks one, with a label above it. A choice without a handler shows as
/// unavailable.
pub struct ChoiceGroup {
	key: String,
	label: String,
	label_hidden: bool,
	choices: Vec<Choice>,
}

impl ChoiceGroup {
	/// A group called `label`, keyed `key` in the view.
	#[must_use]
	pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
		return Self { key: key.into(), label: label.into(), label_hidden: false, choices: Vec::new() };
	}

	/// Names the group for a screen reader only, where a title above it already shows the label.
	#[must_use]
	pub const fn hide_label(mut self) -> Self {
		self.label_hidden = true;

		return self;
	}

	#[must_use]
	pub fn choices(mut self, choices: impl IntoIterator<Item = Choice>) -> Self {
		self.choices.extend(choices);

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let mut group = RadioGroup::new().key(self.key).label(self.label).gap(theme.spacing.small);

		if self.label_hidden {
			group = group.hide_label();
		}

		for choice in self.choices {
			let mut item = RadioItem::new(choice.label, choice.chosen).key(choice.key);

			if let Some(description) = choice.description {
				item = item.description(description);
			}

			item = match choice.select {
				Some(select) => select(item),
				None => item.aria_disabled(true),
			};

			group = group.item(item);
		}

		return group.build(kit);
	}
}
