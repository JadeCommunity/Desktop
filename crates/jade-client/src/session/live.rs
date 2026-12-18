use super::SessionReading;
use super::SessionStatus;
use super::task::keep;
use crate::Client;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionSnapshot;
use tokio::sync::watch;

/// A session whose state the library keeps current: the snapshot that the
/// host sends, and the updates after it (D-0040, D-0041).
///
/// A live session is cheap to clone, and every clone reads the same state. The
/// library stops following the host when the last clone is dropped. It has no
/// UI code: a caller reads it, or waits for a change with
/// [`LiveSession::watch`].
///
/// Following a session does not start its agent. `session/open` does, and
/// the transcript comes through the topic either way.
#[derive(Debug, Clone)]
pub struct LiveSession {
	reading: watch::Receiver<SessionReading>,
}

impl LiveSession {
	/// Starts following `session` on the connection of `client`. This returns
	/// at once, and the state fills when the host sends the snapshot, also when
	/// the host is not running yet. It must be called inside a Tokio runtime.
	#[must_use]
	pub fn start(client: &Client, session: SessionIdentifier) -> Self {
		let (sender, reading) = watch::channel(SessionReading::empty());

		tokio::spawn(keep(client.clone(), session, sender));

		return Self { reading };
	}

	/// The state and the status now.
	#[must_use]
	pub fn reading(&self) -> SessionReading {
		return self.reading.borrow().clone();
	}

	/// The state now, or `None` before the first snapshot.
	#[must_use]
	pub fn state(&self) -> Option<SessionSnapshot> {
		return self.reading.borrow().state.clone();
	}

	/// The status now.
	#[must_use]
	pub fn status(&self) -> SessionStatus {
		return self.reading.borrow().status.clone();
	}

	/// A receiver that tells when the reading changes. It keeps only the
	/// newest reading, so a reader that is slow can miss one. Its `changed`
	/// returns an error once the library stopped following the host, after
	/// the last change.
	#[must_use]
	pub fn watch(&self) -> watch::Receiver<SessionReading> {
		return self.reading.clone();
	}
}
