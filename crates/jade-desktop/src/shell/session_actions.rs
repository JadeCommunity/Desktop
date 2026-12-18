//! Settling a session and deleting it, from the menu of the session (D-0041, D-0069). Deleting asks the person to
//! confirm first.

use jade_protocol::SessionDeleteOutcome;
use jade_protocol::SessionIdentifier;

use super::Intent;
use super::MainView;
use super::Refusal;
use super::SessionOverlay;
use super::ShellState;

/// What the session says when the host settled it in place of deleting it.
const SETTLED_INSTEAD: &str =
	"The agent keeps its own history of this session, so Jade settled it instead of deleting it";

impl ShellState {
	/// Opens the menu of the open session, or closes it.
	pub fn toggle_session_menu(&mut self) {
		if let MainView::Session(open) = &mut self.main {
			open.overlay = match open.overlay {
				SessionOverlay::Menu => SessionOverlay::None,
				_ => SessionOverlay::Menu,
			};
		}
	}

	/// Closes what opened over the open session.
	pub fn close_overlay(&mut self) {
		if let MainView::Session(open) = &mut self.main {
			open.overlay = SessionOverlay::None;
		}
	}

	/// Asks the host to settle the open session (D-0069).
	pub fn settle_session(&mut self) {
		let MainView::Session(open) = &mut self.main else {
			return;
		};

		open.overlay = SessionOverlay::None;
		self.outbox.send(Intent::Settle(open.identifier.clone()));
	}

	/// Asks the person to confirm that the open session goes. Nothing goes to the host yet.
	pub fn ask_to_delete(&mut self) {
		if let MainView::Session(open) = &mut self.main {
			open.overlay = SessionOverlay::ConfirmingDelete;
		}
	}

	/// The person confirmed: asks the host to delete the open session.
	pub fn confirm_delete(&mut self) {
		let MainView::Session(open) = &mut self.main else {
			return;
		};

		if open.overlay != SessionOverlay::ConfirmingDelete {
			return;
		}

		open.overlay = SessionOverlay::None;
		self.outbox.send(Intent::Delete(open.identifier.clone()));
	}

	/// The host did not settle `session`: the session says why.
	pub(super) fn not_settled(&mut self, session: &SessionIdentifier, refusal: Refusal) {
		self.tell(session, refusal.words);
	}

	/// The host deleted `session`, which leaves the main area, or settled it instead, which the session says.
	pub(super) fn deleted(&mut self, session: &SessionIdentifier, result: Result<SessionDeleteOutcome, Refusal>) {
		match result {
			Ok(SessionDeleteOutcome::Deleted) => {
				if self.open_session().is_some_and(|open| return open.identifier == *session) {
					self.main = MainView::Empty;
				}

				self.sessions.retain(|held| return held.identifier != *session);
				self.composers.remove(session);
			}
			Ok(SessionDeleteOutcome::Settled | SessionDeleteOutcome::Unknown(_)) => {
				self.tell(session, SETTLED_INSTEAD.to_owned());
			}
			Err(refusal) => self.tell(session, refusal.words),
		}
	}

	/// Shows `words` in `session`, when it is the open one.
	fn tell(&mut self, session: &SessionIdentifier, words: String) {
		if let MainView::Session(open) = &mut self.main
			&& open.identifier == *session
		{
			open.notice = Some(words);
		}
	}
}
