use jade_protocol::Timestamp;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

/// Makes an identifier: 128 random bits in hexadecimal. `RandomState` takes
/// its keys from the operating system, so this needs no dependency.
pub(super) fn random_identifier() -> String {
	let random = || return RandomState::new().hash_one(0_u8);

	return format!("{:016x}{:016x}", random(), random());
}

/// The time now, as the session model keeps it.
pub(super) fn now() -> Timestamp {
	let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();

	return Timestamp(u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX));
}
