use crate::open::open_union;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// A piece of text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TextContent {
	/// The text, in Markdown when it comes from an agent.
	pub text: String,
}

impl TextContent {
	#[must_use]
	pub fn new(text: impl Into<String>) -> Self {
		return Self { text: text.into() };
	}
}

open_union! {
	/// A block of the content of a message or of a tool call.
	#[derive(Eq)]
	pub enum ContentBlock(tag = "type") {
		/// Text that the person or the agent wrote.
		Text(TextContent) = "text",

		/// The reasoning that an agent shows while it works.
		Thinking(TextContent) = "thinking",
	}
}

open_union! {
	/// A block of the content of a prompt. In M-0001 a prompt is text
	/// (D-0086). Images and file mentions come later as new variants.
	#[derive(Eq)]
	pub enum PromptContent(tag = "type") {
		/// Text that the person wrote.
		Text(TextContent) = "text",
	}
}
