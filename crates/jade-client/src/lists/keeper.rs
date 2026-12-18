use super::Change;
use super::Entry;
use super::ListError;
use super::ListStatus;
use super::Listing;
use super::Loaded;

/// What an update or a list did to a [`Listing`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Outcome {
	/// Whether the listing changed, so that a reader must be told.
	pub changed: bool,

	/// Whether an update skipped a sequence number. The update was not
	/// applied, and the list must start again from a snapshot.
	pub gap: bool,
}

impl Outcome {
	const UNCHANGED: Self = Self { changed: false, gap: false };
	const CHANGED: Self = Self { changed: true, gap: false };
	const GAP: Self = Self { changed: false, gap: true };
}

enum Phase<Item>
where
	Item: Entry,
{
	/// No snapshot or list has arrived since the subscription started. The
	/// updates wait, with their sequence numbers.
	Loading { waiting: Vec<(u64, Change<Item>)> },

	/// The listing reflects the topic up to `sequence`.
	Live { sequence: u64 },
}

/// The rules that keep a [`Listing`] current: which updates apply, which
/// wait, and which show that one went missing. It holds no connection, so it
/// runs on recorded updates.
pub struct Keeper<Item>
where
	Item: Entry,
{
	phase: Phase<Item>,
}

impl<Item> Keeper<Item>
where
	Item: Entry,
{
	pub const fn new() -> Self {
		return Self { phase: Phase::Loading { waiting: Vec::new() } };
	}

	/// Waits for a new snapshot or list. The entries stay until it arrives.
	pub fn restart(&mut self, listing: &mut Listing<Item>) -> Outcome {
		self.phase = Phase::Loading { waiting: Vec::new() };

		return set_status(listing, ListStatus::Loading);
	}

	/// Takes the list that the host returned. It does nothing when a snapshot
	/// already arrived, because the updates after that snapshot follow it.
	/// Updates that arrived before the list apply on top of it, those it
	/// already holds are dropped.
	pub fn load(&mut self, listing: &mut Listing<Item>, loaded: Loaded<Item>) -> Outcome {
		let Phase::Loading { waiting } = &mut self.phase else {
			return Outcome::UNCHANGED;
		};

		let waiting = std::mem::take(waiting);
		let mut outcome = self.replace(listing, loaded.sequence, loaded.entries);

		for (sequence, change) in waiting {
			let next = self.receive(listing, sequence, change);

			outcome.changed |= next.changed;

			if next.gap {
				outcome.gap = true;

				break;
			}
		}

		return outcome;
	}

	/// Takes one update, in the order it arrived.
	pub fn receive(&mut self, listing: &mut Listing<Item>, sequence: u64, change: Change<Item>) -> Outcome {
		if let Change::Replace(entries) = change {
			return self.replace(listing, sequence, entries);
		}

		return match &mut self.phase {
			Phase::Loading { waiting } => {
				waiting.push((sequence, change));

				Outcome::UNCHANGED
			}
			// The connection also drops a repeated update, and a host that
			// started again begins with a snapshot, so only a skipped number is
			// left to tell.
			Phase::Live { sequence: current } if sequence <= *current => Outcome::UNCHANGED,
			Phase::Live { sequence: current } if sequence > *current + 1 => Outcome::GAP,
			Phase::Live { sequence: current } => {
				*current = sequence;

				apply(listing, change)
			}
		};
	}

	fn replace(&mut self, listing: &mut Listing<Item>, sequence: u64, entries: Vec<Item>) -> Outcome {
		self.phase = Phase::Live { sequence };

		let changed_status = set_status(listing, ListStatus::Ready).changed;

		if listing.entries == entries {
			return Outcome { changed: changed_status, gap: false };
		}

		listing.entries = entries;

		return Outcome::CHANGED;
	}
}

/// Marks the listing as stopped, with the reason.
pub fn fail<Item>(listing: &mut Listing<Item>, error: ListError) -> Outcome {
	return set_status(listing, ListStatus::Failed(error));
}

fn set_status<Item>(listing: &mut Listing<Item>, status: ListStatus) -> Outcome {
	if listing.status == status {
		return Outcome::UNCHANGED;
	}

	listing.status = status;

	return Outcome::CHANGED;
}

fn apply<Item>(listing: &mut Listing<Item>, change: Change<Item>) -> Outcome
where
	Item: Entry,
{
	return match change {
		Change::Upsert(entry) => upsert(listing, entry),
		Change::Remove(key) => {
			let before = listing.entries.len();
			listing.entries.retain(|held| return *held.key() != key);

			Outcome { changed: listing.entries.len() != before, gap: false }
		}
		Change::Replace(_) | Change::Nothing => Outcome::UNCHANGED,
	};
}

fn upsert<Item>(listing: &mut Listing<Item>, entry: Item) -> Outcome
where
	Item: Entry,
{
	let Some(position) = listing.entries.iter().position(|held| return held.key() == entry.key()) else {
		listing.entries.push(entry);

		return Outcome::CHANGED;
	};

	if listing.entries[position] == entry {
		return Outcome::UNCHANGED;
	}

	listing.entries[position] = entry;

	return Outcome::CHANGED;
}
