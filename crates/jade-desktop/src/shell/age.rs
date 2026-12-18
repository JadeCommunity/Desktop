use jade_protocol::Timestamp;

const SECOND: u64 = 1000;
const MINUTE: u64 = 60 * SECOND;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;
const WEEK: u64 = 7 * DAY;

/// How long ago `since` was at `now`, in the largest whole unit: `now`, `12m`, `3h`, `1d`, `2w`.
///
/// A moment after `now`, as from a clock that runs ahead on the host, reads `now`.
#[must_use]
pub fn age(since: Timestamp, now: Timestamp) -> String {
	let elapsed = now.0.saturating_sub(since.0);

	for (unit, suffix) in [(WEEK, "w"), (DAY, "d"), (HOUR, "h"), (MINUTE, "m")] {
		if elapsed >= unit {
			return format!("{}{suffix}", elapsed / unit);
		}
	}

	return "now".to_owned();
}
