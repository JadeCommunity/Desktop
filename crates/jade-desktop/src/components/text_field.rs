use rune::El;
use rune::KeyEvent;
use rune::TextEdit;
use rune::Tx;
use rune::col;
use rune::el;
use rune::row;
use rune::text;
use rune_kit::Field;
use rune_kit::TextArea;
use rune_kit::TextInput;

use crate::theme::Dark;
use crate::theme::dark;

/// The most lines a field of several lines grows to before it scrolls.
const MAXIMUM_LINES: usize = 8;

/// The editor of a field: one line, or several.
enum Editor {
	Line(TextInput),
	Lines(TextArea),
}

/// Calls the same builder method on either editor.
macro_rules! on_editor {
	($editor:expr, $method:ident($($argument:expr),*)) => {
		match $editor {
			Editor::Line(input) => Editor::Line(input.$method($($argument),*)),
			Editor::Lines(area) => Editor::Lines(area.$method($($argument),*)),
		}
	};
}

/// A field of a form, with its label above it.
///
/// An action such as a reset can end the label. A line under the label describes the field, and a note or an error
/// goes under it. It fills the width of its parent.
pub struct TextField {
	label: String,
	description: Option<String>,
	note: Option<String>,
	error: Option<String>,
	action: Option<El>,
	editor: Editor,
}

impl TextField {
	/// A field of one line that shows `edit`, which a screen reader calls `label`. Return submits it.
	#[must_use]
	pub fn line(edit: &TextEdit, label: impl Into<String>) -> Self {
		return Self::with_editor(label, Editor::Line(TextInput::new(edit)));
	}

	/// A field of several lines that shows `edit`, at least `lines` tall. Return starts a new line, and ⌘Return
	/// submits it.
	#[must_use]
	pub fn lines(edit: &TextEdit, label: impl Into<String>, lines: usize) -> Self {
		let area = TextArea::new(edit)
			.auto_grow(lines, MAXIMUM_LINES.max(lines))
			.return_inserts_newline(true);

		return Self::with_editor(label, Editor::Lines(area));
	}

	/// A line under the label that says what the field holds.
	#[must_use]
	pub fn description(mut self, description: Option<impl Into<String>>) -> Self {
		self.description = description.map(Into::into);

		return self;
	}

	/// A line under the field, such as where its value comes from.
	#[must_use]
	pub fn note(mut self, note: Option<impl Into<String>>) -> Self {
		self.note = note.map(Into::into);

		return self;
	}

	/// What is wrong with the value, in place of the note. The field shows as invalid while there is one.
	#[must_use]
	pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
		self.error = error.map(Into::into);

		return self;
	}

	/// An action at the end of the label, such as a button that resets the value.
	#[must_use]
	pub fn action(mut self, action: Option<El>) -> Self {
		self.action = action;

		return self;
	}

	/// What the field says while it is empty, such as how to write its value.
	#[must_use]
	pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
		self.editor = on_editor!(self.editor, placeholder(placeholder));

		return self;
	}

	/// Whether the person can only read and copy the value.
	#[must_use]
	pub fn read_only(mut self, read_only: bool) -> Self {
		self.editor = on_editor!(self.editor, read_only(read_only));

		return self;
	}

	/// Where the typed text goes: `access` finds the `TextEdit` in the state.
	#[must_use]
	pub fn on_edit<S, Access>(mut self, access: Access) -> Self
	where
		S: 'static,
		Access: for<'state> Fn(&'state mut S) -> &'state mut TextEdit + 'static,
	{
		self.editor = on_editor!(self.editor, on_edit(access));

		return self;
	}

	/// Called when the text changes.
	#[must_use]
	pub fn on_change<S, Change>(mut self, change: Change) -> Self
	where
		S: 'static,
		Change: Fn(&mut S, &mut Tx) + 'static,
	{
		self.editor = on_editor!(self.editor, on_change(change));

		return self;
	}

	/// Called when the person submits the field, with Return or ⌘Return.
	#[must_use]
	pub fn on_submit<S, Submit>(mut self, submit: Submit) -> Self
	where
		S: 'static,
		Submit: Fn(&mut S, &mut Tx) + 'static,
	{
		self.editor = on_editor!(self.editor, on_submit(submit));

		return self;
	}

	/// Called with `true` when the field takes the focus inside the window and `false` when it loses it, also when it
	/// goes away. A window that loses the focus and takes it back does not call it.
	#[must_use]
	pub fn on_focus_change<S, Focus>(mut self, focus: Focus) -> Self
	where
		S: 'static,
		Focus: Fn(&mut S, bool, &mut Tx) + 'static,
	{
		self.editor = on_editor!(self.editor, on_focus_change(focus));

		return self;
	}

	/// Called with each key the person presses in the field. It returns whether it handled the key, which the field
	/// then ignores.
	#[must_use]
	pub fn on_key<S, Key>(mut self, key: Key) -> Self
	where
		S: 'static,
		Key: Fn(&mut S, &KeyEvent, &mut Tx) -> bool + 'static,
	{
		self.editor = on_editor!(self.editor, on_key(key));

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let invalid = self.error.is_some();

		// The editor carries the name and the lines around it, so the words above and under it stay out of the
		// accessibility tree, as rune-kit's field does with its own. rune-kit attaches the error itself.
		let described = [&self.description, &self.note].into_iter().flatten().map(String::as_str);
		let described = described.collect::<Vec<_>>().join("\n");

		let control = match self.editor {
			// Rune's editor exposes only its text line as its bounds, so the line is as tall as the smallest target, as
			// in the search field, for the accessibility audit.
			Editor::Line(input) => input
				.text_style(kit.ty.ui_compact.lh(theme.sizes.minimum_target))
				.label(self.label.as_str())
				.description(described)
				.invalid(invalid)
				.width(None)
				.height(theme.sizes.control_height)
				.build(kit),
			Editor::Lines(area) => area
				.label(self.label.as_str())
				.description(described)
				.invalid(invalid)
				.width(None)
				.build(kit),
		};

		let label = row()
			.key("label")
			.w_full()
			.h(theme.sizes.minimum_target)
			.items_center()
			.gap(theme.spacing.small)
			.child(
				text(self.label)
					.font(theme.typography.label)
					.color(theme.colors.text_primary)
					.truncate()
					.shrink()
					.a11y_hidden(),
			)
			.child(el().grow(1.0))
			.children(self.action);

		let mut field = Field::new().control(control).error_opt(self.error);

		if let Some(description) = self.description {
			field = field.prefix(description);
		}

		if let Some(note) = self.note {
			field = field.suffix(note);
		}

		return col()
			.w_full()
			.gap(theme.spacing.extra_small)
			.child(label)
			.child(field.build(kit));
	}

	fn with_editor(label: impl Into<String>, editor: Editor) -> Self {
		return Self { label: label.into(), description: None, note: None, error: None, action: None, editor };
	}
}
