use rune::El;
use rune::row;
use rune_kit::Dialog;

use crate::theme::Dark;
use crate::theme::dark;

/// Gives the dialog its handler for closing.
type Close = Box<dyn FnOnce(Dialog) -> Dialog>;

/// A dialog that asks the person to confirm an action that cannot be undone, with its buttons at the end.
pub struct Confirmation {
	key: String,
	title: String,
	description: String,
	open: bool,
	actions: Vec<El>,
	close: Option<Close>,
}

impl Confirmation {
	/// A dialog keyed `key`, titled `title`, that says what the action does in `description`.
	#[must_use]
	pub fn new(key: impl Into<String>, title: impl Into<String>, description: impl Into<String>) -> Self {
		return Self {
			key: key.into(),
			title: title.into(),
			description: description.into(),
			open: false,
			actions: Vec::new(),
			close: None,
		};
	}

	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// The buttons, in order: the one that cancels first, the one that confirms last.
	#[must_use]
	pub fn actions(mut self, actions: impl IntoIterator<Item = El>) -> Self {
		self.actions.extend(actions);

		return self;
	}

	/// Called when the dialog closes without a confirmation, as with Escape.
	#[must_use]
	pub fn on_close<S, Dismiss>(mut self, close: Dismiss) -> Self
	where
		S: 'static,
		Dismiss: Fn(&mut S) + 'static,
	{
		self.close = Some(Box::new(move |dialog: Dialog| return dialog.on_close(close)));

		return self;
	}

	/// Puts the dialog in `layer` while it is open.
	pub fn build(self, layer: &mut Vec<El>) {
		let Dark { theme, kit } = dark();
		let actions = row()
			.w_full()
			.padding(theme.spacing.large)
			.gap(theme.spacing.small)
			.justify_end()
			.children(self.actions);

		let mut dialog = Dialog::alert(self.key, self.title)
			.description(self.description)
			.width(theme.sizes.panel_width)
			.fit()
			.open(self.open)
			.child(actions);

		if let Some(close) = self.close {
			dialog = close(dialog);
		}

		dialog.build(kit, layer);
	}
}
