//! The composer of a session: the draft of the next prompt, and whether it reached the host (D-0081, D-0086).

use jade_protocol::SessionIdentifier;
use rune::TextEdit;

use super::Intent;
use super::MainView;
use super::Refusal;
use super::ShellState;

/// The draft of the next prompt of a session, which the session keeps while the person looks at another.
#[derive(Debug, Default)]
pub struct Composer {
	pub draft: TextEdit,

	pub delivery: Delivery,
}

/// Where the prompt in the composer stands.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum Delivery {
	/// The person writes. Nothing was sent.
	#[default]
	Editing,

	/// The prompt is on its way to the host, and the draft cannot change.
	Sending,

	/// The host did not take the prompt, as when it restarted before it answered (D-0081). The text stays, and nothing
	/// is sent until the person sends it again.
	NotSent(Refusal),
}

impl Composer {
	/// Takes the prompt to send, and marks it on its way. This is the one way a prompt leaves the window.
	///
	/// Returns `None` while a prompt is on its way, when the draft holds only white space, and while a turn runs, since
	/// the first milestone has no queue of prompts (D-0086). The draft keeps its text then.
	pub fn send(&mut self, turn_running: bool) -> Option<String> {
		if self.delivery == Delivery::Sending || turn_running {
			return None;
		}

		let text = self.draft.text.trim();

		if text.is_empty() {
			return None;
		}

		let text = text.to_owned();

		self.delivery = Delivery::Sending;

		return Some(text);
	}

	/// Whether the person can change the draft: not while it is on its way.
	#[must_use]
	pub fn is_editable(&self) -> bool {
		return self.delivery != Delivery::Sending;
	}
}

impl ShellState {
	/// The composer of a session, which is empty until the person writes in it.
	pub fn composer_mut(&mut self, session: &SessionIdentifier) -> &mut Composer {
		return self.composers.entry(session.clone()).or_default();
	}

	/// Sends the draft of the open session as a prompt, unless its composer holds it back.
	pub fn send_prompt(&mut self) {
		let Some(session) = self.open_session().map(|open| return open.identifier.clone()) else {
			return;
		};

		let running = self.is_turn_running();

		if let Some(text) = self.composer_mut(&session).send(running) {
			self.outbox.send(Intent::Prompt { session, text });
		}
	}

	/// Asks the host to cancel the running turn of the open session.
	pub fn cancel_turn(&mut self) {
		if !self.is_turn_running() {
			return;
		}

		if let Some(open) = self.open_session() {
			self.outbox.send(Intent::Cancel(open.identifier.clone()));
		}
	}

	/// The host took the prompt of `session`, or did not.
	pub(super) fn prompted(&mut self, session: &SessionIdentifier, result: Result<(), Refusal>) {
		let composer = self.composer_mut(session);

		match result {
			Ok(()) => *composer = Composer::default(),
			Err(refusal) => composer.delivery = Delivery::NotSent(refusal),
		}
	}

	/// The host did not cancel the turn of `session`: the open session says why.
	pub(super) fn not_cancelled(&mut self, session: &SessionIdentifier, refusal: Refusal) {
		if let MainView::Session(open) = &mut self.main
			&& open.identifier == *session
		{
			open.notice = Some(refusal.words);
		}
	}
}
