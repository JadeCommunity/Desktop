use rustix::process::Pid;
use rustix::process::test_kill_process;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Duration;
use std::time::Instant;

/// The longest time a test waits for a process to appear or to end.
const LIMIT: Duration = Duration::from_secs(10);

/// The pause between two looks.
const INTERVAL: Duration = Duration::from_millis(20);

/// The script text that starts `sleep` in the background and writes its process
/// identifier to `file`.
pub fn start_background_process(file: &Path) -> String {
	return format!("sleep 60 & echo $! > '{}'", file.display());
}

/// The identifier of the background process that a script wrote to `file`.
/// Waits for the script to write it.
///
/// # Panics
///
/// Panics when the file holds no identifier after [`LIMIT`].
pub fn background_process(file: &Path) -> Pid {
	let started = Instant::now();

	loop {
		let identifier = fs::read_to_string(file)
			.ok()
			.and_then(|text| return text.trim().parse::<i32>().ok())
			.and_then(Pid::from_raw);

		if let Some(identifier) = identifier {
			return identifier;
		}

		assert!(started.elapsed() < LIMIT, "no process identifier in {}", file.display());

		thread::sleep(INTERVAL);
	}
}

/// Waits until `process` has ended.
///
/// # Panics
///
/// Panics when it still runs after [`LIMIT`].
pub fn assert_gone(process: Pid) {
	let started = Instant::now();

	while test_kill_process(process).is_ok() {
		assert!(started.elapsed() < LIMIT, "the process {} still runs", process.as_raw_nonzero());

		thread::sleep(INTERVAL);
	}
}

/// Waits until `process` has ended, and lets the other tasks of the test run
/// meanwhile.
///
/// # Panics
///
/// Panics when it still runs after [`LIMIT`].
pub async fn wait_until_gone(process: Pid) {
	let started = Instant::now();

	while test_kill_process(process).is_ok() {
		assert!(started.elapsed() < LIMIT, "the process {} still runs", process.as_raw_nonzero());

		tokio::time::sleep(INTERVAL).await;
	}
}
