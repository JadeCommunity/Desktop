/// A text that must not reach a recorded script, and what replaces it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redaction {
	pub text: String,
	pub replacement: String,
}

impl Redaction {
	#[must_use]
	pub fn new(text: impl Into<String>, replacement: impl Into<String>) -> Self {
		return Self { text: text.into(), replacement: replacement.into() };
	}

	/// Replaces every occurrence of the text in `document`.
	#[must_use]
	pub fn apply(&self, document: &str) -> String {
		if self.text.is_empty() {
			return document.to_owned();
		}

		return document.replace(&self.text, &self.replacement);
	}
}
