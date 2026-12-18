use jade_protocol::ConfigurationOptionValue;
use jade_protocol::PromptContent;
use jade_protocol::QuestionAnswer;
use serde::Deserialize;

/// What a person asks of a session, with the JSON of the host already decoded.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Command {
	/// A prompt, which the host sends only when no turn runs.
	Prompt(Vec<PromptContent>),

	/// Cancels the running turn.
	Cancel,

	/// Answers a permission request that the driver asked.
	AnswerPermission { request: String, option: String },

	/// Answers a question that the driver asked.
	AnswerQuestion { question: String, answer: QuestionAnswer },

	/// Changes a configuration option.
	ChangeConfiguration { option: String, value: ConfigurationOptionValue },
}
