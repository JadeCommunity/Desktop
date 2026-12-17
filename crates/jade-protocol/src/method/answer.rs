use super::Method;
use super::error::method_error;
use crate::PermissionOptionIdentifier;
use crate::PermissionRequestIdentifier;
use crate::QuestionIdentifier;
use crate::SessionIdentifier;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// `permission/answer`: answers a pending permission request. The first
/// answer wins, and every client learns of it through the topic of the
/// session (D-0028, T-0012).
#[derive(Debug, Clone, Copy)]
pub struct PermissionAnswer;

impl Method for PermissionAnswer {
	const NAME: &'static str = "permission/answer";
	const CHANGES_STATE: bool = true;

	type Parameters = PermissionAnswerParameters;
	type Result = ();
	type Error = PermissionAnswerError;
}

/// The parameters of `permission/answer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionAnswerParameters {
	pub session: SessionIdentifier,
	pub request: PermissionRequestIdentifier,

	/// The option the person chose.
	pub option: PermissionOptionIdentifier,
}

method_error! {
	/// The errors of `permission/answer`.
	pub enum PermissionAnswerError {
		SessionNotFound,
		PermissionRequestNotFound,
		PermissionRequestNotPending,
		PermissionOptionNotFound,
	}
}

/// `question/answer`: answers a pending question that an agent asked. The
/// first answer wins (D-0080, T-0012).
#[derive(Debug, Clone, Copy)]
pub struct QuestionAnswer;

impl Method for QuestionAnswer {
	const NAME: &'static str = "question/answer";
	const CHANGES_STATE: bool = true;

	type Parameters = QuestionAnswerParameters;
	type Result = ();
	type Error = QuestionAnswerError;
}

/// The parameters of `question/answer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct QuestionAnswerParameters {
	pub session: SessionIdentifier,
	pub question: QuestionIdentifier,
	pub answer: crate::QuestionAnswer,
}

method_error! {
	/// The errors of `question/answer`.
	pub enum QuestionAnswerError {
		SessionNotFound,
		QuestionNotFound,
		QuestionNotPending,
		AnswerInvalid,
	}
}
