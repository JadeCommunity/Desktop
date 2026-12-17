use serde_json::Value;
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use tokio::sync::watch;

/// How many updates a topic keeps for clients that reconnect.
pub const DEFAULT_RETENTION: usize = 1024;

/// One update of a topic.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Update {
	pub sequence: u64,
	pub payload: Value,
}

/// Why a subscription cannot start from the sequence number the client gave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StartFailure {
	/// The topic dropped updates that the client has not seen.
	BehindRetention { oldest: u64 },

	/// The client saw a sequence number that the topic never reached, as
	/// after the host lost its state.
	AheadOfTopic { latest: u64 },
}

/// Why a subscription stopped getting updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EndReason {
	/// The subscriber fell behind the topic's retention.
	Behind,

	/// The topic no longer exists.
	Dropped,
}

/// A stream of updates that the host publishes to every subscriber
/// (D-0041).
///
/// Every update gets the next sequence number of the topic, starting at 1. The
/// topic keeps the most recent updates, so a client that reconnects with the
/// last sequence number it saw gets what it missed. It is cheap to clone, and
/// every clone is the same topic.
#[derive(Debug, Clone)]
pub struct Topic {
	shared: Arc<Shared>,
}

#[derive(Debug)]
struct Shared {
	state: Mutex<State>,
	latest: watch::Sender<u64>,
}

#[derive(Debug)]
struct State {
	updates: VecDeque<Update>,
	retention: usize,
	latest: u64,
}

impl State {
	/// The updates after `delivered`, or `None` when some of them are gone.
	fn after(&self, delivered: u64) -> Option<Vec<Update>> {
		let mut updates = self.updates.iter().skip_while(|update| update.sequence <= delivered).peekable();

		if updates.peek().is_some_and(|first| first.sequence > delivered + 1) {
			return None;
		}

		return Some(updates.cloned().collect());
	}

	fn oldest(&self) -> u64 {
		return self.updates.front().map_or(self.latest + 1, |update| update.sequence);
	}
}

impl Default for Topic {
	fn default() -> Self {
		return Self::with_retention(DEFAULT_RETENTION);
	}
}

impl Topic {
	/// A topic that keeps the last [`DEFAULT_RETENTION`] updates.
	#[must_use]
	pub fn new() -> Self {
		return Self::default();
	}

	/// A topic that keeps the last `retention` updates, and at least one.
	#[must_use]
	pub fn with_retention(retention: usize) -> Self {
		let retention = retention.max(1);
		let state = State { updates: VecDeque::with_capacity(retention), retention, latest: 0 };

		return Self { shared: Arc::new(Shared { state: Mutex::new(state), latest: watch::channel(0).0 }) };
	}

	/// Publishes an update to the subscribers, and returns its sequence number.
	// The sequence number is a convenience, so ignoring it is fine.
	#[allow(clippy::must_use_candidate)]
	pub fn publish(&self, payload: Value) -> u64 {
		let mut state = self.lock();

		state.latest += 1;
		let sequence = state.latest;

		if state.updates.len() == state.retention {
			state.updates.pop_front();
		}

		state.updates.push_back(Update { sequence, payload });

		// Still under the lock, so subscribers see the sequence numbers in
		// the order of the log.
		self.shared.latest.send_replace(sequence);
		drop(state);

		return sequence;
	}

	/// The sequence number of the newest update, or 0 when there is none.
	#[must_use]
	pub fn latest_sequence(&self) -> u64 {
		return self.lock().latest;
	}

	/// Starts a subscription, and returns the topic's newest sequence number
	/// at that moment. With `last_sequence`, the subscription begins with the
	/// updates after it. Without, it begins with the next update.
	///
	/// Nothing falls between the log and the live updates, because the
	/// subscription is registered under the same lock as publishing.
	pub(super) fn subscribe(&self, last_sequence: Option<u64>) -> Result<(Subscription, u64), StartFailure> {
		let state = self.lock();

		let delivered = last_sequence.unwrap_or(state.latest);

		if delivered > state.latest {
			return Err(StartFailure::AheadOfTopic { latest: state.latest });
		}

		if state.after(delivered).is_none() {
			return Err(StartFailure::BehindRetention { oldest: state.oldest() });
		}

		let subscription =
			Subscription { shared: Arc::clone(&self.shared), delivered, receiver: self.shared.latest.subscribe() };

		return Ok((subscription, state.latest));
	}

	fn lock(&self) -> MutexGuard<'_, State> {
		// A panic while the lock was held cannot leave the log half written:
		// every change under it is a single push or pop.
		return self.shared.state.lock().unwrap_or_else(PoisonError::into_inner);
	}
}

/// The updates of one subscriber, in order.
#[derive(Debug)]
pub(super) struct Subscription {
	shared: Arc<Shared>,
	delivered: u64,
	receiver: watch::Receiver<u64>,
}

impl Subscription {
	/// Waits for updates after the last ones returned, and returns all that
	/// are ready.
	pub(super) async fn next(&mut self) -> Result<Vec<Update>, EndReason> {
		loop {
			if let Some(ready) = self.take_ready() {
				return ready;
			}

			self.receiver.changed().await.map_err(|_| EndReason::Dropped)?;
		}
	}

	fn take_ready(&mut self) -> Option<Result<Vec<Update>, EndReason>> {
		let (latest, updates) = {
			let state = self.shared.state.lock().unwrap_or_else(PoisonError::into_inner);

			(state.latest, state.after(self.delivered))
		};

		if latest <= self.delivered {
			return None;
		}

		self.delivered = latest;

		return Some(updates.ok_or(EndReason::Behind));
	}
}
