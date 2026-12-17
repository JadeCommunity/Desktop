use jade_protocol::NoCommonVersion;
use std::time::Duration;

/// The state of the connection, for a client to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
	/// The first attempt to connect is running.
	Connecting,

	/// The client and the host agreed on a protocol version, and the client
	/// resumed its subscriptions and requests.
	Connected,

	/// The host is not reachable. The client waits `delay`, and then tries
	/// again.
	Reconnecting {
		/// How many attempts in a row failed. It is zero when the connection
		/// was just lost.
		failed_attempts: u32,

		/// The wait before the next attempt.
		delay: Duration,
	},

	/// The host speaks no version that this client does, so the client stops
	/// trying. The value holds both ranges, so that the person knows which side
	/// to update.
	VersionNotSupported(NoCommonVersion),
}
