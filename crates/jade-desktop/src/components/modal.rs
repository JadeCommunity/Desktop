use rune::El;
use rune::Tx;
use rune_kit::Dialog;

use super::IconButton;
use crate::icons::generated::REICON_X;
use crate::theme::Dark;
use crate::theme::dark;

/// Gives the window its handler for closing.
type Close = Box<dyn FnOnce(Dialog) -> Dialog>;

/// A window over the shell that holds a form, such as the settings (D-0102).
///
/// It has a title, a line under it, and a body that scrolls when it is taller than the shell. The close button, Escape
/// and a press outside close it.
pub struct Modal {
	key: String,
	title: String,
	description: Option<String>,
	open: bool,
	body: Vec<El>,
	close: Option<Close>,
}

impl Modal {
	/// A window keyed `key` and titled `title`.
	#[must_use]
	pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
		return Self {
			key: key.into(),
			title: title.into(),
			description: None,
			open: false,
			body: Vec::new(),
			close: None,
		};
	}

	/// A line under the title.
	#[must_use]
	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());

		return self;
	}

	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// The body, in order from the top.
	#[must_use]
	pub fn children(mut self, body: impl IntoIterator<Item = El>) -> Self {
		self.body.extend(body);

		return self;
	}

	/// Called when the person closes the window.
	#[must_use]
	pub fn on_close<S, Dismiss>(mut self, close: Dismiss) -> Self
	where
		S: 'static,
		Dismiss: Fn(&mut S, &mut Tx) + Clone + 'static,
	{
		self.close = Some(Box::new(move |dialog: Dialog| {
			// rune-kit's own close button is 20 points, under the smallest target, so the window has Jade's.
			let button = IconButton::quiet(&REICON_X, "Close")
				.on_press(close.clone())
				.build()
				.key("close");

			return dialog.close_button(false).header_action(button).on_close_tx(close);
		}));

		return self;
	}

	/// Puts the window in `layer` while it is open.
	pub fn build(self, layer: &mut Vec<El>) {
		let Dark { theme, kit } = dark();
		let mut dialog = Dialog::new(self.key, self.title)
			.width(theme.sizes.modal_width)
			.fit()
			.body_padded(true)
			.body_scrollable(true)
			.open(self.open)
			.child(rune::col().w_full().gap(theme.spacing.extra_large).children(self.body));

		if let Some(description) = self.description {
			dialog = dialog.description(description);
		}

		if let Some(close) = self.close {
			dialog = close(dialog);
		}

		dialog.build(kit, layer);
	}
}
