use rune::El;
use rune::Tx;
use rune::text;
use rune_kit::PopupItem;
use rune_kit::PopupList;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives the list its handlers.
type Bind<S> = Box<dyn FnOnce(PopupList<S>) -> PopupList<S>>;

/// One completion: what it inserts, as its name, a line about it, and a hint of what may follow.
pub struct Completion {
	pub identifier: String,
	pub label: String,
	pub description: String,
	pub hint: Option<String>,
}

/// The completions of a field, in a list over it that the arrow keys move through.
pub struct CompletionList<S> {
	key: String,
	anchor: String,
	label: String,
	completions: Vec<Completion>,
	active: Option<usize>,
	open: bool,
	binds: Vec<Bind<S>>,
}

impl<S> CompletionList<S>
where
	S: 'static,
{
	/// A list keyed `key`, which a screen reader calls `label`, over the element keyed `anchor`.
	#[must_use]
	pub fn new(key: impl Into<String>, anchor: impl Into<String>, label: impl Into<String>) -> Self {
		return Self {
			key: key.into(),
			anchor: anchor.into(),
			label: label.into(),
			completions: Vec::new(),
			active: None,
			open: false,
			binds: Vec::new(),
		};
	}

	#[must_use]
	pub fn completions(mut self, completions: Vec<Completion>) -> Self {
		self.completions = completions;

		return self;
	}

	/// The completion that the arrow keys reached.
	#[must_use]
	pub const fn active(mut self, active: Option<usize>) -> Self {
		self.active = active;

		return self;
	}

	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// Called when the pointer moves the active completion.
	#[must_use]
	pub fn on_active(mut self, active: impl Fn(&mut S, usize) + 'static) -> Self {
		self.binds
			.push(Box::new(move |list: PopupList<S>| return list.on_active(active)));

		return self;
	}

	/// Called with the identifier of the completion the person picks.
	#[must_use]
	pub fn on_choose(mut self, choose: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
		self.binds
			.push(Box::new(move |list: PopupList<S>| return list.on_choose(choose)));

		return self;
	}

	/// Called when the list closes without a choice, as when the person presses outside it. That press still reaches
	/// what it lands on, so one click on a button next to the field closes the list and presses the button.
	#[must_use]
	pub fn on_close(mut self, close: impl Fn(&mut S) + 'static) -> Self {
		self.binds.push(Box::new(move |list: PopupList<S>| return list.on_close(close)));

		return self;
	}

	/// Puts the list in `layer` while it is open.
	pub fn build(self, layer: &mut Vec<El>) {
		let Dark { theme, kit } = dark();
		let items = self.completions.into_iter().map(|completion| {
			let item = PopupItem::new(completion.identifier, completion.label).description(completion.description);

			return match completion.hint {
				Some(hint) => {
					item.trailing(text(hint).font(theme.typography.caption).color(theme.colors.text_tertiary))
				}
				None => item,
			};
		});

		let mut list = PopupList::new(self.key, self.anchor)
			.label(self.label)
			.open(self.open)
			.width(theme.sizes.completion_width)
			.non_blocking_dismiss(true)
			.items(items)
			.active(self.active);

		for bind in self.binds {
			list = bind(list);
		}

		list.build(kit, layer);
	}
}
