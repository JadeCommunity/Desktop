use super::SessionReading;
use super::SessionStatus;
use super::apply::apply;
use crate::SubscriptionError;
use jade_protocol::Update;

/// What an update or a snapshot did to a [`SessionReading`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Whether the reading changed, so that a reader must be told.
	pub changed: bool,

	/// Whether an update skipped a sequence number. The update was not
	/// applied, and the session must ask the host for the updates after
	/// [`SessionKeeper::sequence`].
	pub gap: bool,
}

impl Outcome {
	const UNCHANGED: Self = Self { changed: false, gap: false };
	const CHANGED: Self = Self { changed: true, gap: false };
	const GAP: Self = Self { changed: false, gap: true };
}

enum Phase {
	/// No snapshot has arrived since the subscription started. The updates
	/// wait, with their sequence numbers.
	Loading { waiting: Vec<(u64, Update)> },

	/// The state reflects the topic up to `sequence`.
	Live { sequence: u64 },
}

/// The rules that keep the state of a session current: which updates apply,
/// which wait, and which show that one went missing. It holds no connection,
/// so it runs on recorded updates (D-0041).
pub struct SessionKeeper {
	phase: Phase,
}

impl SessionKeeper {
	pub const fn new() -> Self {
		return Self { phase: Phase::Loading { waiting: Vec::new() } };
	}

	/// The sequence number that the state reflects, or `None` while the
	/// session waits for a snapshot.
	pub const fn sequence(&self) -> Option<u64> {
		return match self.phase {
			Phase::Live { sequence } => Some(sequence),
			Phase::Loading { .. } => None,
		};
	}

	/// Waits for a new snapshot. The state stays until it arrives.
	pub fn restart(&mut self, reading: &mut SessionReading) -> Outcome {
		self.phase = Phase::Loading { waiting: Vec::new() };

		return set_status(reading, SessionStatus::Loading);
	}

	/// Takes one update, in the order it arrived.
	///
	/// A snapshot replaces the state and sets the sequence number, whatever
	/// the number was. Any other update applies when its number follows the
	/// last one. An older one is ignored, and a number that skips one is a gap.
	/// Before the first snapshot, updates wait for it.
	pub fn receive(&mut self, reading: &mut SessionReading, sequence: u64, update: Update) -> Outcome {
		if let Update::SessionSnapshot(snapshot) = update {
			return self.replace(reading, sequence, *snapshot);
		}

		return match &mut self.phase {
			Phase::Loading { waiting } => {
				waiting.push((sequence, update));

				Outcome::UNCHANGED
			}
			// The connection also drops a repeated update, and a host that
			// started again begins with a snapshot, so only a skipped number is
			// left to tell.
			Phase::Live { sequence: current } if sequence <= *current => Outcome::UNCHANGED,
			Phase::Live { sequence: current } if sequence > *current + 1 => Outcome::GAP,
			Phase::Live { sequence: current } => {
				*current = sequence;

				let SessionReading { state, closed, .. } = reading;
				let changed = state.as_mut().is_some_and(|state| return apply(state, closed, update));

				Outcome { changed, gap: false }
			}
		};
	}

	fn replace(
		&mut self,
		reading: &mut SessionReading,
		sequence: u64,
		snapshot: jade_protocol::SessionSnapshot,
	) -> Outcome {
		let waiting = match std::mem::replace(&mut self.phase, Phase::Live { sequence }) {
			Phase::Loading { waiting } => waiting,
			Phase::Live { .. } => Vec::new(),
		};

		let status_changed = set_status(reading, SessionStatus::Ready).changed;
		let state_changed = reading.state.as_ref() != Some(&snapshot);

		if state_changed {
			reading.state = Some(snapshot);
		}

		let mut outcome = Outcome { changed: status_changed || state_changed, gap: false };

		// The updates that arrived before the snapshot apply on top of it. The
		// ones it already holds are older, and `receive` drops them.
		for (sequence, update) in waiting {
			let next = self.receive(reading, sequence, update);

			outcome.changed |= next.changed;

			if next.gap {
				outcome.gap = true;

				break;
			}
		}

		return outcome;
	}
}

/// Marks the session as stopped, with the reason.
pub fn fail(reading: &mut SessionReading, error: SubscriptionError) -> Outcome {
	return set_status(reading, SessionStatus::Failed(error));
}

fn set_status(reading: &mut SessionReading, status: SessionStatus) -> Outcome {
	if reading.status == status {
		return Outcome::UNCHANGED;
	}

	reading.status = status;

	return Outcome::CHANGED;
}
