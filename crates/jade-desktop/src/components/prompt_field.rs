use rune::El;
use rune::KeyEvent;
use rune::TextEdit;
use rune::Tx;
use rune_kit::TextArea;

use crate::theme::Theme;

/// Gives the field its handlers.
type Bind = Box<dyn FnOnce(TextArea) -> TextArea>;

/// How many lines the field shows before it scrolls.
const MAXIMUM_LINES: usize = 8;

/// The field of a composer: text on no box of its own, from one line up to eight, inside the card that the view draws.
/// Return submits and Shift+Return starts a new line.
pub struct PromptField<'edit> {
	edit: &'edit TextEdit,
	placeholder: String,
	read_only: bool,
	binds: Vec<Bind>,
}

impl<'edit> PromptField<'edit> {
	/// A field that shows `edit`, and `placeholder` while it is empty, which also names it for a screen reader.
	#[must_use]
	pub fn new(edit: &'edit TextEdit, placeholder: impl Into<String>) -> Self {
		return Self { edit, placeholder: placeholder.into(), read_only: false, binds: Vec::new() };
	}

	/// Whether the text can be read and not changed, as while it is on its way.
	#[must_use]
	pub const fn read_only(mut self, read_only: bool) -> Self {
		self.read_only = read_only;

		return self;
	}

	/// Where the typed text goes: `access` finds the `TextEdit` in the state. An edit for which it finds none, as when
	/// the view that drew the field has gone, is dropped.
	#[must_use]
	pub fn on_edit<S, Access>(mut self, access: Access) -> Self
	where
		S: 'static,
		Access: for<'state> Fn(&'state mut S) -> Option<&'state mut TextEdit> + 'static,
	{
		self.binds
			.push(Box::new(move |field: TextArea| return field.on_edit_opt(access)));

		return self;
	}

	/// Called when the person presses Return.
	#[must_use]
	pub fn on_submit<S, Submit>(mut self, submit: Submit) -> Self
	where
		S: 'static,
		Submit: Fn(&mut S, &mut Tx) + 'static,
	{
		self.binds.push(Box::new(move |field: TextArea| return field.on_submit(submit)));

		return self;
	}

	/// Called after each change of the text.
	#[must_use]
	pub fn on_change<S, Change>(mut self, change: Change) -> Self
	where
		S: 'static,
		Change: Fn(&mut S, &mut Tx) + 'static,
	{
		self.binds.push(Box::new(move |field: TextArea| return field.on_change(change)));

		return self;
	}

	/// Sees each key before the field does, and keeps it from the field by returning `true`, as a list of completions
	/// over the field takes the arrow keys and Return.
	#[must_use]
	pub fn on_key_preview<S, Preview>(mut self, preview: Preview) -> Self
	where
		S: 'static,
		Preview: Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
	{
		self.binds
			.push(Box::new(move |field: TextArea| return field.on_key_preview(preview)));

		return self;
	}

	#[must_use]
	pub fn build(self, theme: &Theme) -> El {
		let kit = theme.kit();
		let mut field = TextArea::new(self.edit)
			.plain()
			.auto_grow(1, MAXIMUM_LINES)
			.width(None)
			.label(self.placeholder.as_str())
			.placeholder(self.placeholder)
			.read_only(self.read_only);

		for bind in self.binds {
			field = bind(field);
		}

		return field.build(kit);
	}
}
