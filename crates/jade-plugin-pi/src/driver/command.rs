/// What a person asks of a session, through a client. It has the cases of
/// `driver.command` in `wit/host.wit`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
	/// A prompt, as the JSON of a list of `PromptContent`.
	Prompt(String),

	/// Cancels the running turn.
	Cancel,

	/// Answers a permission request. Pi asks for none, so the driver ignores it.
	AnswerPermission,

	/// Answers a question that the driver asked.
	AnswerQuestion {
		/// The identifier of the question.
		question: String,

		/// The answer, as the JSON of `QuestionAnswer`.
		answer: String,
	},

	/// Changes a configuration option.
	ChangeConfiguration {
		/// The identifier of the configuration option.
		option: String,

		/// The value, as the JSON of `ConfigurationOptionValue`.
		value: String,
	},
}
