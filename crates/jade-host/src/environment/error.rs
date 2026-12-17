use std::io;
use std::path::Path;
use std::process::ExitStatus;
use std::time::Duration;
use thiserror::Error;

/// Why the host did not read the environment of the login shell.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CaptureError {
	#[error("no login shell: the account has none and SHELL is not set")]
	NoShell,

	#[error("cannot run the shell {shell}: {message}")]
	Spawn { shell: String, message: String },

	#[error("the shell did not finish within {} seconds", .0.as_secs_f32())]
	TimedOut(Duration),

	#[error("the shell exited with {0}")]
	Failed(String),

	#[error("the shell printed no environment")]
	Malformed,
}

impl CaptureError {
	pub(super) fn spawn(shell: &Path, error: &io::Error) -> Self {
		return Self::Spawn { shell: shell.display().to_string(), message: error.to_string() };
	}

	pub(super) fn failed(status: ExitStatus) -> Self {
		return Self::Failed(status.to_string());
	}
}
