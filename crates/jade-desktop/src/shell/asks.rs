//! The permission requests and the questions of the open session (D-0028, D-0080): what the person picked or wrote
//! for each, and whether this window sent the answer.
//!
//! The asks themselves come from `jade-client`, which keeps the ones that wait in the state of the session and the ones
//! that closed with who answered them. The window keeps only what the person does with them.

use jade_client::AskKey;
use jade_protocol::PermissionOptionIdentifier;
use jade_protocol::PermissionRequestIdentifier;
use jade_protocol::SessionIdentifier;

use super::Intent;
use super::OpenSession;
use super::Refusal;
use super::ShellState;

/// The answer that the person gives an ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
	/// Picks one of the options of a permission request.
	Permission { request: PermissionRequestIdentifier, option: PermissionOptionIdentifier },
}

impl Answer {
	/// The ask that it answers.
	#[must_use]
	pub fn key(&self) -> AskKey {
		return match self {
			Self::Permission { request, .. } => AskKey::Permission(request.clone()),
		};
	}
}

/// What the window keeps about one ask of the open session.
#[derive(Debug, Default)]
pub struct AskForm {
	pub delivery: AnswerDelivery,
}

/// Where the answer that this window gives an ask stands.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum AnswerDelivery {
	/// The person has not answered here.
	#[default]
	Editing,

	/// The answer is on its way to the host, and no other can leave.
	Sending,

	/// The host took the answer. The ask closes once the host says so.
	Sent,

	/// The host did not take the answer, as when another client answered first. The person can answer again while the
	/// ask waits.
	Refused(Refusal),
}

impl AnswerDelivery {
	/// Whether an answer can leave now: none is on its way, and the host took none.
	#[must_use]
	pub const fn can_send(&self) -> bool {
		return matches!(self, Self::Editing | Self::Refused(_));
	}
}

impl OpenSession {
	/// Whether the ask waits for an answer.
	#[must_use]
	pub fn is_pending(&self, key: &AskKey) -> bool {
		let Some(state) = &self.reading.state else {
			return false;
		};

		return match key {
			AskKey::Permission(identifier) => state
				.permission_requests
				.iter()
				.any(|request| return request.identifier == *identifier),
			AskKey::Question(identifier) => {
				state.questions.iter().any(|question| return question.identifier == *identifier)
			}
		};
	}
}

impl ShellState {
	/// Sends the answer of the person to an ask of the open session, and marks it on its way. This is the one way an
	/// answer leaves the window.
	///
	/// Nothing leaves for an ask that no longer waits, or while an answer to it is on its way or was taken.
	pub fn answer(&mut self, answer: Answer) {
		let key = answer.key();

		let Some(open) = self.open_session().filter(|open| return open.is_pending(&key)) else {
			return;
		};

		let session = open.identifier.clone();
		let form = self.asks.entry(key).or_default();

		if !form.delivery.can_send() {
			return;
		}

		form.delivery = AnswerDelivery::Sending;
		self.outbox.send(Intent::Answer { session, answer });
	}

	/// The host took the answer to `ask` of `session`, or did not.
	pub(super) fn answered(&mut self, session: &SessionIdentifier, ask: AskKey, result: Result<(), Refusal>) {
		if self.open_session().is_none_or(|open| return open.identifier != *session) {
			return;
		}

		self.asks.entry(ask).or_default().delivery = match result {
			Ok(()) => AnswerDelivery::Sent,
			Err(refusal) => AnswerDelivery::Refused(refusal),
		};
	}
}
