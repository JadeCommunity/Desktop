use crate::plugin::bindings::exports::jade::host::driver;
use jade_protocol::ConfigurationOptionIdentifier;
use jade_protocol::ConfigurationOptionValue;
use jade_protocol::PermissionOptionIdentifier;
use jade_protocol::PermissionRequestIdentifier;
use jade_protocol::PromptContent;
use jade_protocol::QuestionAnswer;
use jade_protocol::QuestionIdentifier;
use serde::Serialize;

/// What a person asks of a session through a client, as the host passes it
/// to the driver (`driver.command` in `wit/host.wit`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriverCommand {
	/// A prompt, with its blocks in order.
	Prompt(Vec<PromptContent>),

	/// Cancels the running turn.
	Cancel,

	/// The answer to a permission request that the driver asked.
	AnswerPermission { request: PermissionRequestIdentifier, option: PermissionOptionIdentifier },

	/// The answer to a question that the driver asked.
	AnswerQuestion { question: QuestionIdentifier, answer: QuestionAnswer },

	/// A new value for a configuration option.
	ChangeConfiguration { option: ConfigurationOptionIdentifier, value: ConfigurationOptionValue },
}

impl DriverCommand {
	pub(in crate::plugin) fn to_interface(&self) -> driver::Command {
		return match self {
			Self::Prompt(prompt) => driver::Command::Prompt(json(prompt)),
			Self::Cancel => driver::Command::Cancel,
			Self::AnswerPermission { request, option } => driver::Command::AnswerPermission(driver::PermissionAnswer {
				request: request.as_str().to_owned(),
				option: option.as_str().to_owned(),
			}),
			Self::AnswerQuestion { question, answer } => driver::Command::AnswerQuestion(driver::QuestionAnswer {
				question: question.as_str().to_owned(),
				answer: json(answer),
			}),
			Self::ChangeConfiguration { option, value } => {
				driver::Command::ChangeConfiguration(driver::ConfigurationChange {
					option: option.as_str().to_owned(),
					value: json(value),
				})
			}
		};
	}
}

pub(super) fn json(value: &impl Serialize) -> String {
	// The types of the session model hold strings, numbers, lists and objects
	// with string keys, which serde_json always encodes.
	return serde_json::to_string(value).expect("a value of the session model encodes as JSON");
}
