use crate::SubscriptionError;
use jade_protocol::SessionSnapshot;

/// How far a followed session is from what the host holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionStatus {
	/// The session waits for the host's snapshot. This holds before the first
	/// one arrives, and again after a host restart. The state is then empty or
	/// from before.
	Loading,

	/// The state is what the host holds, up to the updates still on their way.
	Ready,

	/// The session stopped following the host and keeps its last state, as
	/// when the host refuses the topic.
	Failed(SubscriptionError),
}

/// A followed session at one moment: what a caller reads, and what a change
/// notice announces.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionReading {
	/// The state of the session, which is empty until the first snapshot
	/// arrives. It holds what the host's snapshot holds: the transcript, the
	/// plan, the turn, and the requests and questions that wait.
	pub state: Option<SessionSnapshot>,

	pub status: SessionStatus,
}

impl SessionReading {
	pub(super) const fn empty() -> Self {
		return Self { state: None, status: SessionStatus::Loading };
	}
}
