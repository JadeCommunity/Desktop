use crate::SubscriptionError;
use crate::command::Command;
use jade_protocol::Topic;
use jade_protocol::Update;
use tokio::sync::mpsc;

/// One update of a topic, as the host sent it (D-0083).
#[derive(Debug, Clone, PartialEq)]
pub struct TopicUpdate {
	pub topic: Topic,

	/// The sequence number of the update within its topic.
	pub sequence: u64,

	pub payload: Update,
}

/// A subscription to a topic. It survives reconnects: the client subscribes
/// again by itself, and the updates continue.
///
/// The updates wait in an unbounded queue until [`Subscription::next`] reads
/// them. Dropping the subscription ends it on the host.
#[derive(Debug)]
pub struct Subscription {
	local: u64,
	topic: Topic,
	updates: mpsc::UnboundedReceiver<Result<TopicUpdate, SubscriptionError>>,
	commands: mpsc::UnboundedSender<Command>,
}

impl Subscription {
	pub(crate) const fn new(
		local: u64,
		topic: Topic,
		updates: mpsc::UnboundedReceiver<Result<TopicUpdate, SubscriptionError>>,
		commands: mpsc::UnboundedSender<Command>,
	) -> Self {
		return Self { local, topic, updates, commands };
	}

	/// The topic of this subscription.
	#[must_use]
	pub const fn topic(&self) -> &Topic {
		return &self.topic;
	}

	/// Tells the client that the caller holds the topic up to `sequence`, from
	/// a source other than this subscription, such as the result of a list
	/// method. After a reconnect to the same run of the host, the client then
	/// asks for the updates after `sequence` when the subscription delivered
	/// none yet. A lower number than the subscription already saw changes
	/// nothing.
	pub(crate) fn acknowledge(&self, sequence: u64) {
		// The task is gone when the runtime shuts down, and nothing is left to
		// resume then.
		let _ = self.commands.send(Command::Acknowledge { local: self.local, sequence });
	}

	/// Waits for the next update.
	///
	/// After a reconnect to a host that restarted, or after the host closed the
	/// subscription, the topic starts again from a snapshot, and its sequence
	/// numbers may start over.
	///
	/// This is safe to cancel.
	///
	/// # Errors
	///
	/// Returns the reason when the subscription ended. It gives nothing after
	/// that.
	pub async fn next(&mut self) -> Result<TopicUpdate, SubscriptionError> {
		return self.updates.recv().await.unwrap_or(Err(SubscriptionError::Stopped));
	}
}

impl Drop for Subscription {
	fn drop(&mut self) {
		// The task is gone when the runtime shuts down, and nothing is left to
		// end then.
		let _ = self.commands.send(Command::Unsubscribe { local: self.local });
	}
}
