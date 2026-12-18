use rune::El;
use rune::TextEdit;
use rune_kit::Keybind;
use rune_kit::TextInput;

use crate::icons::generated::REICON_SEARCH;
use crate::theme::Dark;
use crate::theme::dark;

/// What the field says when it is empty, and what it is called for a screen reader.
const PLACEHOLDER: &str = "Search";

/// A field to search with: the search icon, the text, and the keycap of its shortcut at the end. It fills the width
/// of its parent.
pub struct SearchField<'edit> {
	edit: &'edit TextEdit,
	shortcut: &'static str,
	bind: Option<Box<dyn FnOnce(TextInput) -> TextInput>>,
}

impl<'edit> SearchField<'edit> {
	/// A field that shows `edit`, with `shortcut` in a keycap, such as `⌘K`.
	#[must_use]
	pub fn new(edit: &'edit TextEdit, shortcut: &'static str) -> Self {
		return Self { edit, shortcut, bind: None };
	}

	/// Where the typed text goes: `access` finds the `TextEdit` in the state.
	#[must_use]
	pub fn on_edit<S, Access>(mut self, access: Access) -> Self
	where
		S: 'static,
		Access: for<'state> Fn(&'state mut S) -> &'state mut TextEdit + 'static,
	{
		self.bind = Some(Box::new(move |input: TextInput| return input.on_edit(access)));

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let keycap = Keybind::new(&[self.shortcut]).keep_case().build(kit);

		// Rune's editor exposes only its text line as its bounds, not the padding around it that also takes a click, so
		// the accessibility audit measures the field at one line. A line as tall as the smallest target passes it, and
		// the box keeps its height.
		let mut input = TextInput::new(self.edit)
			.text_style(kit.ty.ui_compact.lh(theme.sizes.minimum_target))
			.label(PLACEHOLDER)
			.placeholder(PLACEHOLDER)
			.leading_icon(&REICON_SEARCH)
			.trailing(keycap)
			.width(None)
			.height(theme.sizes.control_height);

		if let Some(bind) = self.bind {
			input = bind(input);
		}

		return input.build(kit);
	}
}
