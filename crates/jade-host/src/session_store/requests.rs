use jade_protocol::PermissionRequest;
use jade_protocol::PermissionRequestIdentifier;
use jade_protocol::PermissionRequestStatus;
use jade_protocol::PermissionRequestUpdate;
use jade_protocol::Question;
use jade_protocol::QuestionIdentifier;
use jade_protocol::QuestionStatus;
use jade_protocol::QuestionUpdate;
use jade_protocol::SessionIdentifier;
use jade_protocol::Update;
use std::collections::HashMap;

/// What identifies an ask of a session.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum AskKey {
	Permission(PermissionRequestIdentifier),
	Question(QuestionIdentifier),
}

/// A permission request or a question that the agent asked the person
/// (D-0080), with its status. Both travel the same way: every client sees
/// it, and the first answer wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
	Permission(PermissionRequest),
	Question(Question),
}

impl Ask {
	pub fn key(&self) -> AskKey {
		return match self {
			Self::Permission(request) => AskKey::Permission(request.identifier.clone()),
			Self::Question(question) => AskKey::Question(question.identifier.clone()),
		};
	}

	/// Whether the ask waits for an answer.
	pub fn is_pending(&self) -> bool {
		return match self {
			Self::Permission(request) => request.status == PermissionRequestStatus::Pending,
			Self::Question(question) => question.status == QuestionStatus::Pending,
		};
	}

	/// The update of `session` that publishes the ask as it is.
	pub fn update(&self, session: &SessionIdentifier) -> Update {
		return match self {
			Self::Permission(request) => Update::SessionPermissionRequest(PermissionRequestUpdate {
				session: session.clone(),
				request: request.identifier.clone(),
				tool_call: request.tool_call.clone(),
				title: request.title.clone(),
				options: request.options.clone(),
				status: request.status.clone(),
				selected_option: request.selected_option.clone(),
				answered_by: request.answered_by.clone(),
			}),
			Self::Question(question) => Update::SessionQuestion(QuestionUpdate {
				session: session.clone(),
				question: question.identifier.clone(),
				title: question.title.clone(),
				detail: question.detail.clone(),
				input: question.input.clone(),
				status: question.status.clone(),
				answer: question.answer.clone(),
				answered_by: question.answered_by.clone(),
			}),
		};
	}

	/// The ask that `update` carries, when it is an update of an ask.
	fn of(update: &Update) -> Option<Self> {
		return match update {
			Update::SessionPermissionRequest(update) => Some(Self::Permission(PermissionRequest {
				identifier: update.request.clone(),
				tool_call: update.tool_call.clone(),
				title: update.title.clone(),
				options: update.options.clone(),
				status: update.status.clone(),
				selected_option: update.selected_option.clone(),
				answered_by: update.answered_by.clone(),
			})),
			Update::SessionQuestion(update) => Some(Self::Question(Question {
				identifier: update.question.clone(),
				title: update.title.clone(),
				detail: update.detail.clone(),
				input: update.input.clone(),
				status: update.status.clone(),
				answer: update.answer.clone(),
				answered_by: update.answered_by.clone(),
			})),
			_ => None,
		};
	}

	fn cancel(&mut self) {
		match self {
			Self::Permission(request) => request.status = PermissionRequestStatus::Cancelled,
			Self::Question(question) => question.status = QuestionStatus::Cancelled,
		}
	}
}

/// Every ask of a session, pending or resolved, in the order the agent asked.
/// The updates of the session's topic build it, as they build the transcript,
/// and an ask keeps its position.
#[derive(Debug, Clone, Default)]
pub struct Requests {
	asks: Vec<Ask>,
	positions: HashMap<AskKey, usize>,
}

impl Requests {
	/// The asks that the store kept, in their order.
	pub(super) fn new(asks: Vec<Ask>) -> Self {
		let positions = asks
			.iter()
			.enumerate()
			.map(|(position, ask)| return (ask.key(), position))
			.collect();

		return Self { asks, positions };
	}

	/// Adds the ask that `update` carries, or replaces the one with its key,
	/// and returns its position. Returns nothing for an update of another
	/// kind.
	pub(super) fn apply(&mut self, update: &Update) -> Option<usize> {
		let ask = Ask::of(update)?;
		let key = ask.key();

		if let Some(&position) = self.positions.get(&key) {
			self.asks[position] = ask;

			return Some(position);
		}

		let position = self.asks.len();

		self.positions.insert(key, position);
		self.asks.push(ask);

		return Some(position);
	}

	/// The ask at `position`.
	pub(super) fn ask(&self, position: usize) -> Option<&Ask> {
		return self.asks.get(position);
	}

	/// The asks that wait for an answer, in the order the agent asked them.
	pub fn pending(&self) -> impl Iterator<Item = &Ask> {
		return self.asks.iter().filter(|ask| return ask.is_pending());
	}

	/// An update of `session` that cancels each ask that waits.
	pub fn cancellations(&self, session: &SessionIdentifier) -> Vec<Update> {
		return self
			.pending()
			.map(|ask| {
				let mut cancelled = ask.clone();
				cancelled.cancel();

				return cancelled.update(session);
			})
			.collect();
	}

	/// Cancels each ask that waits, without an update, as when the host
	/// stopped while the agent asked. Returns their positions.
	pub(super) fn cancel_pending(&mut self) -> Vec<usize> {
		let mut cancelled = Vec::new();

		for (position, ask) in self.asks.iter_mut().enumerate() {
			if !ask.is_pending() {
				continue;
			}

			ask.cancel();
			cancelled.push(position);
		}

		return cancelled;
	}
}
