use rune::El;
use rune::Transition;
use rune::Tx;
use rune_kit::Select;

use crate::theme::Theme;

/// Gives the select its handlers.
type Bind = Box<dyn FnOnce(Select) -> Select>;

/// A setting that takes one of a few values, such as the model of a session, shown as its current value in quiet text
/// that opens a list of the others.
pub struct OptionSelect<'choices> {
	key: String,
	label: String,
	choices: &'choices [&'choices str],
	current: Option<&'choices str>,
	open: bool,
	binds: Vec<Bind>,
}

impl<'choices> OptionSelect<'choices> {
	/// A select keyed `key`, which a screen reader calls `label`, over the names of `choices`.
	#[must_use]
	pub fn new(key: impl Into<String>, label: impl Into<String>, choices: &'choices [&'choices str]) -> Self {
		return Self { key: key.into(), label: label.into(), choices, current: None, open: false, binds: Vec::new() };
	}

	/// The name of the current value.
	#[must_use]
	pub const fn current(mut self, current: Option<&'choices str>) -> Self {
		self.current = current;

		return self;
	}

	/// Whether the list of values shows.
	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// Called when the person presses the current value, to open or close the list.
	#[must_use]
	pub fn on_toggle<S, Toggle>(mut self, toggle: Toggle) -> Self
	where
		S: 'static,
		Toggle: Fn(&mut S) + 'static,
	{
		self.binds.push(Box::new(move |select: Select| return select.on_toggle(toggle)));

		return self;
	}

	/// Called when the list closes without a choice.
	#[must_use]
	pub fn on_close<S, Close>(mut self, close: Close) -> Self
	where
		S: 'static,
		Close: Fn(&mut S) + 'static,
	{
		self.binds.push(Box::new(move |select: Select| return select.on_close(close)));

		return self;
	}

	/// Called with the name of the value the person picks.
	#[must_use]
	pub fn on_choose<S, Choose>(mut self, choose: Choose) -> Self
	where
		S: 'static,
		Choose: Fn(&mut S, &str, &mut Tx) + Clone + 'static,
	{
		self.binds.push(Box::new(move |select: Select| return select.on_choose(choose)));

		return self;
	}

	/// The current value, and the list in `layer` while it is open. The list goes the frame it closes, with no fade.
	#[must_use]
	pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
		let kit = theme.kit();
		let first_overlay = layer.len();
		let mut select = Select::new(self.key, self.choices)
			.label(self.label)
			.current(self.current)
			.open(self.open);

		for bind in self.binds {
			select = bind(select);
		}

		let trigger = select.build(kit, layer);

		// rune-kit fades the list out on the frame clock, so a window whose clock stops, such as one that
		// `rune inspect clock --mode virtual` drives, kept the closed list on screen (T-0074).
		let overlays = layer.split_off(first_overlay);

		layer.extend(
			overlays
				.into_iter()
				.map(|overlay| return overlay.transition(Transition::none())),
		);

		return trigger;
	}
}
