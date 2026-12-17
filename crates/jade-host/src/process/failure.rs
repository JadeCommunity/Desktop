use std::io;
use thiserror::Error;

/// Why a program did not run to its end within its limits.
#[derive(Debug, Error)]
pub enum RunFailure {
	#[error("cannot start the program: {0}")]
	Spawn(#[source] io::Error),

	#[error("cannot wait for the program: {0}")]
	Wait(#[source] io::Error),

	#[error("the program did not finish within its time limit")]
	TimedOut,

	#[error("the program printed more than its output limit")]
	OutputTooLarge,
}
