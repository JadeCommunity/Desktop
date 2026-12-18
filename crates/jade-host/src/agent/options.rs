use crate::configuration::DEFAULT_START_LIMIT;
use crate::configuration::SessionsConfiguration;
use std::time::Duration;

/// How long an agent that the host asks to stop has before the host kills it,
/// when the host sets no other value.
pub const DEFAULT_STOP_GRACE: Duration = Duration::from_secs(5);

/// The time limits of the sessions of a host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionOptions {
	/// How long the agent has, once its process runs, to write its first
	/// line. When it passes, the host ends the process and the session shows
	/// an error that names the limit (D-0080).
	pub start_limit: Duration,

	/// How long an agent has to end after the host asks it to, with
	/// `SIGTERM`, before the host kills it.
	pub stop_grace: Duration,
}

impl Default for SessionOptions {
	fn default() -> Self {
		return Self { start_limit: DEFAULT_START_LIMIT, stop_grace: DEFAULT_STOP_GRACE };
	}
}

impl From<&SessionsConfiguration> for SessionOptions {
	fn from(configuration: &SessionsConfiguration) -> Self {
		return Self { start_limit: configuration.start_limit(), ..Self::default() };
	}
}
