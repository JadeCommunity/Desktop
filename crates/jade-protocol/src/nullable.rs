//! A field that tells three cases apart: left out, `null`, and a value.

use serde::Deserialize;
use serde::Deserializer;

/// Reads a field that is present as `Some`, so that `null` becomes
/// `Some(None)`. With `#[serde(default)]`, a field that is left out stays
/// `None`.
// The two layers of options are the three cases of the field.
#[allow(clippy::option_option)]
pub fn deserialize<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
	D: Deserializer<'de>,
	T: Deserialize<'de>,
{
	return Option::<T>::deserialize(deserializer).map(Some);
}
