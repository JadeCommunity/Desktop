use super::ConfigurationError;
use serde::Deserialize;
use std::time::Duration;

/// How long an agent has to start when the configuration file says nothing
/// (D-0080).
pub const DEFAULT_START_LIMIT: Duration = Duration::from_secs(120);

/// What the configuration file says about sessions, under `[sessions]`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionsConfiguration {
	/// How many seconds the agent of a session has, once its process runs, to
	/// write its first line.
	pub start_limit_seconds: Option<u64>,
}

impl SessionsConfiguration {
	/// The time limit for the start of a session: the one of the file, or
	/// [`DEFAULT_START_LIMIT`].
	#[must_use]
	pub fn start_limit(&self) -> Duration {
		return self.start_limit_seconds.map_or(DEFAULT_START_LIMIT, Duration::from_secs);
	}

	pub(super) fn validate(&self) -> Result<(), ConfigurationError> {
		if self.start_limit_seconds == Some(0) {
			return Err(ConfigurationError::invalid("sessions.start_limit_seconds", "the limit must be at least 1"));
		}

		return Ok(());
	}
}
