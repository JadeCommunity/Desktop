use super::Entry;
use super::ListStatus;
use super::Listing;
use super::task::keep;
use crate::Client;
use tokio::sync::watch;

/// A list that the library keeps current: what the host returns for the list
/// method, and the updates of its topic after that.
///
/// A list is cheap to clone, and every clone reads the same entries. The
/// library stops following the host when the last clone is dropped. A list
/// has no UI code: a caller reads it, or waits for a change with
/// [`List::watch`].
#[derive(Debug, Clone)]
pub struct List<Item> {
	listing: watch::Receiver<Listing<Item>>,
}

impl<Item> List<Item>
where
	Item: Entry,
{
	/// Starts a list on the connection of `client`. This returns at once, and
	/// the list fills when the host answers, also when the host is not running
	/// yet. It must be called inside a Tokio runtime.
	#[must_use]
	pub fn start(client: &Client) -> Self {
		let (sender, listing) = watch::channel(Listing::empty());

		tokio::spawn(keep(client.clone(), sender));

		return Self { listing };
	}

	/// The entries and the status now.
	#[must_use]
	pub fn listing(&self) -> Listing<Item> {
		return self.listing.borrow().clone();
	}

	/// The entries now.
	#[must_use]
	pub fn entries(&self) -> Vec<Item> {
		return self.listing.borrow().entries.clone();
	}

	/// The status now.
	#[must_use]
	pub fn status(&self) -> ListStatus {
		return self.listing.borrow().status.clone();
	}

	/// A receiver that tells when the listing changes. It keeps only the newest
	/// listing, so a reader that is slow can miss one. Its `changed` returns an
	/// error once the library stopped following the host, after the last
	/// change.
	#[must_use]
	pub fn watch(&self) -> watch::Receiver<Listing<Item>> {
		return self.listing.clone();
	}
}
