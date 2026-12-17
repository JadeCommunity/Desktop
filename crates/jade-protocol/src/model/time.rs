use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// A moment in time, as the number of milliseconds since the Unix epoch, in
/// UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct Timestamp(pub u64);
