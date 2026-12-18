use jade_protocol::Answerer;
use jade_protocol::PermissionRequest;
use jade_protocol::PermissionRequestIdentifier;
use jade_protocol::PermissionRequestStatus;
use jade_protocol::Question;
use jade_protocol::QuestionIdentifier;
use jade_protocol::QuestionStatus;

/// Which ask of a session: a permission request or a question, by its
/// identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AskKey {
	Permission(PermissionRequestIdentifier),
	Question(QuestionIdentifier),
}

/// What an agent asks the person: a permission request or a question
/// (D-0028, D-0080).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
	Permission(PermissionRequest),
	Question(Question),
}

impl Ask {
	#[must_use]
	pub fn key(&self) -> AskKey {
		return match self {
			Self::Permission(request) => AskKey::Permission(request.identifier.clone()),
			Self::Question(question) => AskKey::Question(question.identifier.clone()),
		};
	}

	/// Whether a client answered it. An ask that is not answered waits, or
	/// was cancelled.
	#[must_use]
	pub fn is_answered(&self) -> bool {
		return match self {
			Self::Permission(request) => request.status == PermissionRequestStatus::Answered,
			Self::Question(question) => question.status == QuestionStatus::Answered,
		};
	}

	/// The client that answered, as the host stamped it (D-0097).
	#[must_use]
	pub const fn answered_by(&self) -> Option<&Answerer> {
		return match self {
			Self::Permission(request) => request.answered_by.as_ref(),
			Self::Question(question) => question.answered_by.as_ref(),
		};
	}
}
