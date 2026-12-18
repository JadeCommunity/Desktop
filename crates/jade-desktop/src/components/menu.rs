use rune::El;
use rune::Icon;
use rune_kit::MenuItem;
use rune_kit::Placement;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives an entry its handler.
type Select = Box<dyn FnOnce(MenuItem) -> MenuItem>;

/// Gives the menu its handler for closing.
type Close = Box<dyn FnOnce(rune_kit::Menu) -> rune_kit::Menu>;

/// One entry of a [`Menu`]: an icon and a label, red when it removes something.
pub struct MenuEntry {
	key: String,
	label: String,
	icon: &'static Icon,
	danger: bool,
	select: Option<Select>,
}

impl MenuEntry {
	/// An entry called `label`, keyed `key`, with `icon` before it.
	#[must_use]
	pub fn new(key: impl Into<String>, label: impl Into<String>, icon: &'static Icon) -> Self {
		return Self { key: key.into(), label: label.into(), icon, danger: false, select: None };
	}

	/// Whether the entry removes something, as deleting does.
	#[must_use]
	pub const fn danger(mut self, danger: bool) -> Self {
		self.danger = danger;

		return self;
	}

	/// Called when the person picks the entry.
	#[must_use]
	pub fn on_select<S, Pick>(mut self, pick: Pick) -> Self
	where
		S: 'static,
		Pick: Fn(&mut S) + 'static,
	{
		self.select = Some(Box::new(move |item: MenuItem| return item.on_select(pick)));

		return self;
	}
}

/// A menu that opens under its trigger, at its end, such as the menu of a session.
pub struct Menu {
	key: String,
	label: String,
	trigger: El,
	entries: Vec<MenuEntry>,
	open: bool,
	close: Option<Close>,
}

impl Menu {
	/// A menu keyed `key`, which a screen reader calls `label`, under `trigger`.
	#[must_use]
	pub fn new(key: impl Into<String>, label: impl Into<String>, trigger: El) -> Self {
		return Self { key: key.into(), label: label.into(), trigger, entries: Vec::new(), open: false, close: None };
	}

	#[must_use]
	pub fn entry(mut self, entry: MenuEntry) -> Self {
		self.entries.push(entry);

		return self;
	}

	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// Called when the menu closes, after a pick or without one.
	#[must_use]
	pub fn on_close<S, Dismiss>(mut self, close: Dismiss) -> Self
	where
		S: 'static,
		Dismiss: Fn(&mut S) + 'static,
	{
		self.close = Some(Box::new(move |menu: rune_kit::Menu| return menu.on_close(close)));

		return self;
	}

	/// The trigger, and the menu in `layer` while it is open.
	#[must_use]
	pub fn build(self, layer: &mut Vec<El>) -> El {
		let Dark { theme, kit } = dark();
		let mut menu = rune_kit::Menu::new(self.key)
			.label(self.label)
			.trigger(self.trigger)
			.placement(Placement::BottomEnd)
			.min_width(theme.sizes.menu_width)
			.open(self.open);

		for entry in self.entries {
			let mut item = MenuItem::new(entry.label).key(entry.key).icon(entry.icon).danger(entry.danger);

			if let Some(select) = entry.select {
				item = select(item);
			}

			menu = menu.item(item);
		}

		if let Some(close) = self.close {
			menu = close(menu);
		}

		return menu.build(kit, layer);
	}
}
