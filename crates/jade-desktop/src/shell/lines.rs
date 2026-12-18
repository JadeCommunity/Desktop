/// The lines that a session added and removed, which the host counts from its diffs (T-0056).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineCounts {
	pub added: u32,

	pub removed: u32,
}

impl LineCounts {
	/// Whether the session changed no line. A row shows no counts then.
	#[must_use]
	pub const fn is_empty(self) -> bool {
		return self.added == 0 && self.removed == 0;
	}
}
