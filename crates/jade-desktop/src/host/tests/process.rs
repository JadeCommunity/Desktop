use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use std::time::Instant;

use tempfile::TempDir;
use tokio::time::sleep;

use super::support::PATIENCE;
use super::support::TestResult;
use crate::host::HostFailure;
use crate::host::HostLauncher;
use crate::host::HostProcess;
use crate::host::LOG_FILE_NAME;

/// Writes a shell script that stands in for the `jade` binary.
fn script(folder: &Path, body: &str) -> Result<PathBuf, std::io::Error> {
	let path = folder.join("jade");

	fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
	fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;

	return Ok(path);
}

/// Linux refuses to run a script while a thread that forked at the moment of its write still holds the
/// descriptor, and the refusal ends within milliseconds. Runs the host again while that is the reason.
async fn run_to_the_end(process: &HostProcess) -> HostFailure {
	let started = Instant::now();

	loop {
		let failure = process.start().await;

		if !failure.reason.contains("busy") || started.elapsed() > PATIENCE {
			return failure;
		}

		sleep(Duration::from_millis(10)).await;
	}
}

/// Ends the process on drop, so that a failed assertion leaves none behind.
struct Process(String);

impl Drop for Process {
	fn drop(&mut self) {
		let _ = Command::new("kill").arg(&self.0).status();
	}
}

fn is_alive(identifier: &str) -> bool {
	return Command::new("kill")
		.args(["-0", identifier])
		.status()
		.is_ok_and(|status| status.success());
}

fn group_of(identifier: &str) -> String {
	let output = Command::new("ps")
		.args(["-o", "pgid=", "-p", identifier])
		.output()
		.expect("ps runs");

	return String::from_utf8_lossy(&output.stdout).trim().to_owned();
}

#[tokio::test]
async fn process_runs_jade_serve_on_the_state_directory() -> TestResult {
	let directory = TempDir::new()?;
	let state_directory = directory.path().join("state");
	let arguments = directory.path().join("arguments");
	let program = script(directory.path(), &format!("printf '%s\\n' \"$@\" > '{}'\nexit 3", arguments.display()))?;

	let failure = run_to_the_end(&HostProcess::new(program, &state_directory)).await;

	assert_eq!(fs::read_to_string(arguments)?, format!("serve\n--state-directory\n{}\n", state_directory.display()));

	assert_eq!(failure.reason, "the host exited with code 3 and wrote nothing");

	return Ok(());
}

#[tokio::test]
async fn process_gives_the_reason_and_the_log_file_of_a_host_that_exits_on_start() -> TestResult {
	let directory = TempDir::new()?;
	let state_directory = directory.path().join("state");
	let program = script(directory.path(), "echo 'jade: the configuration: unknown key' >&2\nexit 1")?;

	let failure = run_to_the_end(&HostProcess::new(program, &state_directory)).await;

	let log_file = state_directory.join("logs").join(LOG_FILE_NAME);

	assert_eq!(failure.reason, "jade: the configuration: unknown key");
	assert_eq!(failure.log_file, Some(log_file.clone()));
	assert_eq!(fs::read_to_string(log_file)?, "jade: the configuration: unknown key\n");

	return Ok(());
}

#[tokio::test]
async fn process_shows_only_what_this_host_wrote_to_the_log_file() -> TestResult {
	let directory = TempDir::new()?;
	let state_directory = directory.path().join("state");
	let program = script(directory.path(), "echo 'the second host' >&2\nexit 1")?;

	fs::create_dir_all(state_directory.join("logs"))?;
	fs::write(state_directory.join("logs").join(LOG_FILE_NAME), "the first host\n")?;

	let failure = run_to_the_end(&HostProcess::new(program, &state_directory)).await;

	assert_eq!(failure.reason, "the second host");
	assert_eq!(
		fs::read_to_string(state_directory.join("logs").join(LOG_FILE_NAME))?,
		"the first host\nthe second host\n"
	);

	return Ok(());
}

#[tokio::test]
async fn process_keeps_the_log_file_and_its_folders_private() -> TestResult {
	let directory = TempDir::new()?;
	let state_directory = directory.path().join("state");
	let program = script(directory.path(), "exit 1")?;

	run_to_the_end(&HostProcess::new(program, &state_directory)).await;

	let mode = |path: &Path| return fs::metadata(path).map(|metadata| metadata.permissions().mode() & 0o777);

	assert_eq!(mode(&state_directory)?, 0o700);
	assert_eq!(mode(&state_directory.join("logs"))?, 0o700);
	assert_eq!(mode(&state_directory.join("logs").join(LOG_FILE_NAME))?, 0o600);

	return Ok(());
}

#[tokio::test]
async fn process_says_when_the_program_cannot_start() -> TestResult {
	let directory = TempDir::new()?;
	let process = HostProcess::new(directory.path().join("missing"), directory.path().join("state"));

	let failure = process.start().await;

	assert!(failure.reason.starts_with("cannot start "), "{}", failure.reason);
	assert!(failure.reason.contains("missing"), "{}", failure.reason);
	assert!(failure.log_file.is_some());

	return Ok(());
}

#[tokio::test]
async fn process_says_when_the_log_file_cannot_be_opened() -> TestResult {
	let directory = TempDir::new()?;
	let blocker = directory.path().join("blocker");

	fs::write(&blocker, "a file, not a folder")?;

	let program = script(directory.path(), "exit 0")?;
	let failure = HostProcess::new(program, blocker.join("state")).start().await;

	assert!(failure.reason.starts_with("cannot open the log file "), "{}", failure.reason);

	return Ok(());
}

#[tokio::test]
async fn process_leaves_the_host_running_when_the_application_stops_waiting() -> TestResult {
	let directory = TempDir::new()?;
	let state_directory = directory.path().join("state");
	let identifier_file = directory.path().join("identifier");
	let program =
		script(directory.path(), &format!("echo $$ > '{}'\necho serving\nexec sleep 60", identifier_file.display()))?;

	let process = HostProcess::new(program, &state_directory);

	// The application quits while the host runs: its task is dropped.
	let mut waiting = tokio::spawn({
		let process = process.clone();

		async move { process.start().await }
	});

	let started = Instant::now();

	let identifier = loop {
		if let Ok(identifier) = fs::read_to_string(&identifier_file)
			&& !identifier.trim().is_empty()
		{
			break identifier.trim().to_owned();
		}

		assert!(started.elapsed() < PATIENCE, "the host never started");

		if waiting.is_finished() {
			// The script was busy. Try again.
			waiting = tokio::spawn({
				let process = process.clone();

				async move { process.start().await }
			});
		}

		sleep(Duration::from_millis(10)).await;
	};

	let _guard = Process(identifier.clone());

	waiting.abort();
	let _ = waiting.await;
	sleep(Duration::from_millis(100)).await;

	assert!(is_alive(&identifier));
	assert_eq!(group_of(&identifier), identifier, "the host is not the leader of its own process group");
	assert_eq!(fs::read_to_string(state_directory.join("logs").join(LOG_FILE_NAME))?, "serving\n");

	return Ok(());
}

#[test]
fn process_beside_the_application_is_the_jade_in_the_folder_of_the_executable() {
	let process = HostProcess::beside_application("/state");
	let executable = std::env::current_exe().expect("the test has an executable");

	assert_eq!(process.program(), executable.parent().expect("a folder").join("jade"));
}
