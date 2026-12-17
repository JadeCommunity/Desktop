use std::time::Duration;

/// The wait between two attempts to connect: it starts at `initial`, doubles
/// after every failed attempt, and stops growing at `maximum`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
	/// The wait after the first failed attempt.
	pub initial: Duration,

	/// The longest wait.
	pub maximum: Duration,
}

impl Default for Backoff {
	fn default() -> Self {
		return Self { initial: Duration::from_millis(100), maximum: Duration::from_secs(10) };
	}
}

impl Backoff {
	/// The wait after `failed_attempts` attempts in a row failed. It is zero
	/// when none failed.
	#[must_use]
	pub fn delay(&self, failed_attempts: u32) -> Duration {
		if failed_attempts == 0 {
			return Duration::ZERO;
		}

		let factor = 2_u32.saturating_pow(failed_attempts - 1);

		return self.initial.saturating_mul(factor).min(self.maximum);
	}
}

#[cfg(test)]
mod tests {
	use super::Backoff;
	use std::time::Duration;

	#[test]
	fn the_delay_doubles_up_to_the_maximum() {
		let backoff = Backoff { initial: Duration::from_millis(10), maximum: Duration::from_millis(100) };

		let delays: Vec<u128> = (0..8).map(|attempts| backoff.delay(attempts).as_millis()).collect();

		assert_eq!(delays, [0, 10, 20, 40, 80, 100, 100, 100]);
	}

	#[test]
	fn the_delay_does_not_overflow_after_many_failures() {
		let backoff = Backoff::default();

		assert_eq!(backoff.delay(u32::MAX), backoff.maximum);
	}
}
