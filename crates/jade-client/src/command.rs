use crate::SubscriptionError;
use crate::TopicUpdate;
use jade_protocol::ErrorObject;
use jade_protocol::NoCommonVersion;
use jade_protocol::Topic;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

/// What a handle asks of the connection task.
pub enum Command {
	Request {
		method: String,
		parameters: Value,

		/// The idempotency key, for a method that changes state.
		key: Option<String>,

		reply: oneshot::Sender<Result<Value, Failure>>,
	},

	Subscribe {
		/// The client's own number for the subscription. The host's number
		/// changes with every connection.
		local: u64,

		topic: Topic,

		/// The last sequence number the caller holds, when it holds the topic
		/// up to there.
		last_sequence: Option<u64>,

		updates: mpsc::UnboundedSender<Result<TopicUpdate, SubscriptionError>>,
	},

	/// The caller holds the topic up to this sequence number, from a source
	/// other than the subscription, as a list that a method returned.
	Acknowledge {
		local: u64,
		sequence: u64,
	},

	Unsubscribe {
		local: u64,
	},
}

/// Why a request got no result, before the method's own errors are read.
#[derive(Debug)]
pub enum Failure {
	Host(ErrorObject),
	HostRestarted,
	VersionNotSupported(NoCommonVersion),
}
