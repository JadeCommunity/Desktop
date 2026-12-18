use super::ListError;

/// How far a list is from what the host holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListStatus {
	/// The list waits for the host's list or snapshot. This holds before the
	/// first one arrives, and again after the library found a gap or a host
	/// restart. The entries are then empty or from before, and a view can show
	/// them as stale.
	Loading,

	/// The entries are what the host holds, up to the updates still on their
	/// way.
	Ready,

	/// The list stopped following the host and keeps its last entries.
	Failed(ListError),
}

/// A list at one moment: what a caller reads, and what a change notice
/// announces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing<Item> {
	/// The entries in the order the host listed them. A new entry goes last.
	pub entries: Vec<Item>,

	pub status: ListStatus,
}

impl<Item> Listing<Item> {
	pub(super) const fn empty() -> Self {
		return Self { entries: Vec::new(), status: ListStatus::Loading };
	}
}
