use super::RunFailure;
use super::RunLimits;
use super::run;
use crate::test_support::assert_gone;
use crate::test_support::background_process;
use crate::test_support::start_background_process;
use std::error::Error;
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

type TestResult = Result<(), Box<dyn Error>>;

/// A test that waits on a process fails after this long instead of hanging.
const TEST_LIMIT: Duration = Duration::from_secs(60);

fn script(body: &str) -> Command {
	let mut command = Command::new("sh");
	command.args(["-c", body]).stdout(Stdio::piped()).stderr(Stdio::piped());

	return command;
}

fn limits(timeout_milliseconds: u64, output_bytes: usize) -> RunLimits {
	return RunLimits { timeout: Duration::from_millis(timeout_milliseconds), output_bytes };
}

#[tokio::test]
async fn a_program_that_ends_returns_its_output_and_status() -> TestResult {
	let completed =
		tokio::time::timeout(TEST_LIMIT, run(script("echo out; echo error >&2; exit 3"), limits(5000, 1024))).await??;

	assert_eq!(completed.status.code(), Some(3));
	assert_eq!(completed.standard_output, b"out\n");
	assert_eq!(completed.standard_error, b"error\n");

	return Ok(());
}

#[tokio::test]
async fn a_stream_that_is_not_piped_comes_back_empty() -> TestResult {
	let mut command = script("echo out; echo error >&2");
	command.stderr(Stdio::null());

	let completed = tokio::time::timeout(TEST_LIMIT, run(command, limits(5000, 1024))).await??;

	assert_eq!(completed.standard_error, b"");

	return Ok(());
}

#[tokio::test]
async fn a_program_that_does_not_exist_fails_to_start() {
	let result = run(Command::new("/nonexistent/program"), limits(5000, 1024)).await;

	assert!(matches!(result, Err(RunFailure::Spawn(_))));
}

#[tokio::test]
async fn a_background_process_ends_at_the_time_limit() -> TestResult {
	let folder = tempfile::tempdir()?;
	let file = folder.path().join("background");

	let body = format!("{}; wait", start_background_process(&file));
	let result = tokio::time::timeout(TEST_LIMIT, run(script(&body), limits(500, 1024))).await?;

	assert!(matches!(result, Err(RunFailure::TimedOut)));
	assert_gone(background_process(&file));

	return Ok(());
}

#[tokio::test]
async fn a_background_process_that_holds_the_output_ends_at_the_time_limit() -> TestResult {
	let folder = tempfile::tempdir()?;
	let file = folder.path().join("background");

	let body = format!("{}; echo started", start_background_process(&file));
	let result = tokio::time::timeout(TEST_LIMIT, run(script(&body), limits(500, 1024))).await?;

	assert!(matches!(result, Err(RunFailure::TimedOut)));
	assert_gone(background_process(&file));

	return Ok(());
}

#[tokio::test]
async fn a_background_process_ends_at_the_output_limit() -> TestResult {
	let folder = tempfile::tempdir()?;
	let file = folder.path().join("background");

	let body = format!("{}; yes", start_background_process(&file));
	let result = tokio::time::timeout(TEST_LIMIT, run(script(&body), limits(30_000, 64))).await?;

	assert!(matches!(result, Err(RunFailure::OutputTooLarge)));
	assert_gone(background_process(&file));

	return Ok(());
}

#[tokio::test]
async fn a_dropped_call_ends_the_group() -> TestResult {
	let folder = tempfile::tempdir()?;
	let file = folder.path().join("background");

	let body = format!("{}; wait", start_background_process(&file));
	let result = tokio::time::timeout(Duration::from_millis(500), run(script(&body), limits(30_000, 1024))).await;

	assert!(result.is_err(), "the clock should have dropped the call");
	assert_gone(background_process(&file));

	return Ok(());
}
