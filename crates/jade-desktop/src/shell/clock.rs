use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use jade_protocol::Timestamp;

/// The system clock as a timestamp. A clock set before 1970 reads as the epoch.
#[must_use]
pub fn system_now() -> Timestamp {
	let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();

	return Timestamp(u64::try_from(since_epoch.as_millis()).unwrap_or(u64::MAX));
}
