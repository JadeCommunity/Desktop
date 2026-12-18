use rune::El;

use crate::theme::Dark;
use crate::theme::dark;

/// Text that an agent wrote, in Markdown: headings, lists, code with syntax colours, tables and diffs (D-0024).
///
/// Its text can be selected, and code blocks wrap at the width of the transcript.
pub struct Markdown {
	source: String,
	key: String,
	streaming: bool,
}

impl Markdown {
	/// Markdown from `source`, keyed `key` in the view.
	#[must_use]
	pub fn new(key: impl Into<String>, source: impl Into<String>) -> Self {
		return Self { source: source.into(), key: key.into(), streaming: false };
	}

	/// Whether the text still grows, as while an agent writes it. Each new word fades in, and an unclosed block draws
	/// as it is.
	#[must_use]
	pub const fn streaming(mut self, streaming: bool) -> Self {
		self.streaming = streaming;

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { kit, .. } = dark();

		return rune_kit::Markdown::new(self.source)
			.key(self.key)
			.streaming(self.streaming)
			.selectable(true)
			.wrap_code(true)
			.build(kit);
	}
}
