use std::collections::BTreeMap;
use std::fmt;

use jade_protocol::Diff;
use jade_protocol::DiffIdentifier;
use jade_protocol::TranscriptEntry;
use rune_kit::diff::DiffState;
use rune_kit::diff::FileDiff;

/// How each diff of the open session shows: rune-kit's state for its `DiffView`, rebuilt when the diff changes.
///
/// A diff shows as a closed card until the person opens it, which its `DiffState` keeps as the one file collapsed.
#[derive(Default)]
pub struct DiffStates {
	entries: BTreeMap<DiffIdentifier, DiffEntry>,

	/// What a view reads for a diff that left the transcript between the frame that drew it and the handler that
	/// reads it.
	missing: DiffState,
}

struct DiffEntry {
	diff: Diff,
	state: DiffState,
}

impl DiffStates {
	/// Follows the diffs of `transcript`: a new diff gets a closed card, a changed one a new state that stays open or
	/// closed, and one that left goes.
	pub fn follow(&mut self, transcript: &[TranscriptEntry]) {
		let diffs: BTreeMap<&DiffIdentifier, &Diff> = transcript
			.iter()
			.filter_map(|entry| {
				return match entry {
					TranscriptEntry::Diff(diff) => Some((&diff.identifier, diff)),
					TranscriptEntry::Message(_) | TranscriptEntry::ToolCall(_) | TranscriptEntry::Unknown(_) => None,
				};
			})
			.collect();

		self.entries.retain(|identifier, _| return diffs.contains_key(identifier));

		for (identifier, diff) in diffs {
			let collapsed = match self.entries.get(identifier) {
				Some(entry) if entry.diff == *diff => continue,
				Some(entry) => entry.state.collapsed(0),
				None => true,
			};

			self.entries
				.insert(identifier.clone(), DiffEntry { diff: diff.clone(), state: state_of(diff, collapsed) });
		}
	}

	/// The state of the diff with this identifier, or an empty one when it is gone.
	#[must_use]
	pub fn get(&self, identifier: &DiffIdentifier) -> &DiffState {
		return self.entries.get(identifier).map_or(&self.missing, |entry| return &entry.state);
	}

	/// The state of the diff with this identifier, or an empty one when it is gone.
	pub fn get_mut(&mut self, identifier: &DiffIdentifier) -> &mut DiffState {
		return self
			.entries
			.get_mut(identifier)
			.map_or(&mut self.missing, |entry| return &mut entry.state);
	}

	/// Whether the diff with this identifier shows open.
	#[must_use]
	pub fn is_open(&self, identifier: &DiffIdentifier) -> bool {
		return self
			.entries
			.get(identifier)
			.is_some_and(|entry| return !entry.state.collapsed(0));
	}
}

impl fmt::Debug for DiffStates {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		return formatter.debug_set().entries(self.entries.keys()).finish();
	}
}

/// The state of one diff: one file, wrapped to the width of the transcript, collapsed or not.
fn state_of(diff: &Diff, collapsed: bool) -> DiffState {
	let file = FileDiff::from_texts(diff.path.as_str(), diff.old_text.as_deref().unwrap_or_default(), &diff.new_text);
	let mut state = DiffState::new(vec![file]);

	state.set_wrap(true);
	state.set_collapsed(0, collapsed);

	return state;
}
