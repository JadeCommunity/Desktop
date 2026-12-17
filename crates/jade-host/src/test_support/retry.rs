use std::thread;
use std::time::Duration;
use std::time::Instant;

/// The longest time a test waits for a forked child to release a script.
const LIMIT: Duration = Duration::from_secs(5);

/// The pause between two attempts.
const INTERVAL: Duration = Duration::from_millis(10);

/// Runs `attempt` again while `is_busy` holds for its result, for at most
/// [`LIMIT`]. Returns the result of the last attempt.
pub fn retry_while_busy<T>(mut attempt: impl FnMut() -> T, is_busy: impl Fn(&T) -> bool) -> T {
	let started = Instant::now();

	loop {
		let result = attempt();

		if !is_busy(&result) || started.elapsed() >= LIMIT {
			return result;
		}

		thread::sleep(INTERVAL);
	}
}
