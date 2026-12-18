use jade_protocol::Diff;
use similar::ChangeTag;
use similar::TextDiff;
use std::ops::AddAssign;
use std::ops::SubAssign;

/// The lines that a diff, or all the diffs of a session, added and removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LineCount {
	pub added: u64,
	pub removed: u64,
}

impl LineCount {
	/// The lines that turn `old` into `new`. A file with no old text is new,
	/// so all its lines are added.
	#[must_use]
	pub fn between(old: Option<&str>, new: &str) -> Self {
		let mut count = Self::default();

		for change in TextDiff::from_lines(old.unwrap_or_default(), new).iter_all_changes() {
			match change.tag() {
				ChangeTag::Insert => count.added += 1,
				ChangeTag::Delete => count.removed += 1,
				ChangeTag::Equal => {}
			}
		}

		return count;
	}

	#[must_use]
	pub fn of(diff: &Diff) -> Self {
		return Self::between(diff.old_text.as_deref(), &diff.new_text);
	}
}

impl AddAssign for LineCount {
	fn add_assign(&mut self, other: Self) {
		self.added += other.added;
		self.removed += other.removed;
	}
}

impl SubAssign for LineCount {
	fn sub_assign(&mut self, other: Self) {
		self.added = self.added.saturating_sub(other.added);
		self.removed = self.removed.saturating_sub(other.removed);
	}
}
