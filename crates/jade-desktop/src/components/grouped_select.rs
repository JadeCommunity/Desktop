use rune::El;
use rune::HasPopup;
use rune::IconSource;
use rune::icon;
use rune::row;
use rune::text;
use rune_kit::MenuItem;
use rune_kit::Placement;
use rune_kit::Select;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives a value its handler.
type Pick = Box<dyn FnOnce(MenuItem) -> MenuItem>;

/// Gives the trigger its handler.
type Toggle = Box<dyn FnOnce(Select) -> Select>;

/// Gives the list its handler for closing.
type Close = Box<dyn FnOnce(rune_kit::Menu) -> rune_kit::Menu>;

/// One value of a [`GroupedSelect`]: its name, a line about it, and whether it is the current one.
pub struct GroupedChoice {
	key: String,
	name: String,
	description: Option<String>,
	current: bool,
	pick: Option<Pick>,
}

impl GroupedChoice {
	/// A value called `name`, keyed `key` in the view.
	#[must_use]
	pub fn new(key: impl Into<String>, name: impl Into<String>, current: bool) -> Self {
		return Self { key: key.into(), name: name.into(), description: None, current, pick: None };
	}

	/// A line under the name, such as what a model is for.
	#[must_use]
	pub fn description(mut self, description: Option<String>) -> Self {
		self.description = description;

		return self;
	}

	/// Called when the person picks the value.
	#[must_use]
	pub fn on_select<S, Select>(mut self, select: Select) -> Self
	where
		S: 'static,
		Select: Fn(&mut S) + 'static,
	{
		self.pick = Some(Box::new(move |item: MenuItem| return item.on_select(select)));

		return self;
	}
}

/// What a group of a [`GroupedSelect`] offers.
enum Offer {
	Choices(Vec<GroupedChoice>),

	/// Nothing, for a reason that the person can do something about.
	Unavailable {
		state: String,
		hint: Option<String>,
	},
}

/// A group of a [`GroupedSelect`], under a heading with a mark: its values, or why it offers none.
pub struct SelectGroup {
	key: String,
	name: String,
	mark: Option<IconSource>,
	offer: Offer,
}

impl SelectGroup {
	/// A group called `name`, keyed `key` in the view, with `mark` before its name, that offers nothing yet.
	#[must_use]
	pub fn new(key: impl Into<String>, name: impl Into<String>, mark: Option<IconSource>) -> Self {
		return Self { key: key.into(), name: name.into(), mark, offer: Offer::Choices(Vec::new()) };
	}

	#[must_use]
	pub fn choices(mut self, choices: impl IntoIterator<Item = GroupedChoice>) -> Self {
		self.offer = Offer::Choices(choices.into_iter().collect());

		return self;
	}

	/// The group offers nothing: `state` says why, and `hint` what the person can do about it.
	#[must_use]
	pub fn unavailable(mut self, state: impl Into<String>, hint: Option<String>) -> Self {
		self.offer = Offer::Unavailable { state: state.into(), hint };

		return self;
	}
}

/// A setting whose values come in groups, such as the model of a new session among the models of every agent.
///
/// The current value shows in quiet text, with the mark of its group, and opens a list of the groups under their
/// headings. A group that offers nothing says why, in full.
pub struct GroupedSelect {
	key: String,
	label: String,
	current: String,
	mark: Option<IconSource>,
	open: bool,
	groups: Vec<SelectGroup>,
	toggle: Option<Toggle>,
	close: Option<Close>,
}

impl GroupedSelect {
	/// A select keyed `key`, which a screen reader calls `label`, that shows `current` with `mark` before it.
	#[must_use]
	pub fn new(
		key: impl Into<String>,
		label: impl Into<String>,
		current: impl Into<String>,
		mark: Option<IconSource>,
	) -> Self {
		return Self {
			key: key.into(),
			label: label.into(),
			current: current.into(),
			mark,
			open: false,
			groups: Vec::new(),
			toggle: None,
			close: None,
		};
	}

	#[must_use]
	pub fn group(mut self, group: SelectGroup) -> Self {
		self.groups.push(group);

		return self;
	}

	/// Whether the list shows.
	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// Called when the person presses the current value, to open or close the list.
	#[must_use]
	pub fn on_toggle<S, Toggled>(mut self, toggle: Toggled) -> Self
	where
		S: 'static,
		Toggled: Fn(&mut S) + 'static,
	{
		self.toggle = Some(Box::new(move |select: Select| return select.on_toggle(toggle)));

		return self;
	}

	/// Called when the list closes, after a pick or without one.
	#[must_use]
	pub fn on_close<S, Closed>(mut self, close: Closed) -> Self
	where
		S: 'static,
		Closed: Fn(&mut S) + 'static,
	{
		self.close = Some(Box::new(move |menu: rune_kit::Menu| return menu.on_close(close)));

		return self;
	}

	/// The current value, and the list in `layer` while it is open.
	///
	/// The trigger is the one of a select, so that it reads like the selects beside it. The list is a menu anchored to
	/// it by their shared key, since the list of a select has rows of one line, and the reason of a group that offers
	/// nothing can take several.
	#[must_use]
	pub fn build(self, layer: &mut Vec<El>) -> El {
		let Dark { theme, kit } = dark();
		let current = [self.current.as_str()];
		let mut select = Select::new(self.key.as_str(), &current)
			.label(self.label.as_str())
			.current(Some(self.current.as_str()))
			.open(self.open);

		if let Some(mark) = self.mark {
			select = select.leading(icon(mark, theme.sizes.row_mark).color(theme.colors.text_primary));
		}

		if let Some(toggle) = self.toggle {
			select = toggle(select);
		}

		let trigger = select.trigger(kit).has_popup(HasPopup::Menu);

		let mut menu = rune_kit::Menu::new(self.key.as_str())
			.label(self.label)
			.placement(Placement::BottomEnd)
			.min_width(theme.sizes.menu_width)
			.max_width(theme.sizes.grouped_select_width)
			.open(self.open);

		for (index, group) in self.groups.into_iter().enumerate() {
			if index > 0 {
				menu = menu.separator();
			}

			let mut heading = row()
				.key(group.key.as_str())
				.h(theme.sizes.control_height)
				.px(theme.spacing.medium)
				.gap(theme.spacing.small)
				.items_center();

			if let Some(mark) = group.mark {
				heading = heading.child(icon(mark, theme.sizes.row_mark).color(theme.colors.text_tertiary));
			}

			menu = menu.custom(
				heading.child(
					text(group.name)
						.font(theme.typography.caption)
						.color(theme.colors.text_tertiary),
				),
			);

			match group.offer {
				Offer::Choices(choices) => {
					for choice in choices {
						let mut item = MenuItem::new(choice.name).key(choice.key).radio(choice.current);

						if let Some(description) = choice.description {
							item = item.description(description);
						}

						if let Some(pick) = choice.pick {
							item = pick(item);
						}

						menu = menu.item(item);
					}
				}
				Offer::Unavailable { state, hint } => {
					let mut item = MenuItem::new(state)
						.key([group.key.as_str(), "/unavailable"].concat())
						.wrap(true)
						.aria_disabled(true);

					if let Some(hint) = hint {
						item = item.description(hint);
					}

					menu = menu.item(item);
				}
			}
		}

		if let Some(close) = self.close {
			menu = close(menu);
		}

		menu.build_overlay(kit, layer);

		return trigger;
	}
}
