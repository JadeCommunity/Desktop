use super::Entry;
use super::ListError;
use super::Listing;
use super::keeper::Keeper;
use super::keeper::Outcome;
use super::keeper::fail;
use crate::Client;
use jade_protocol::RunIdentifier;
use jade_protocol::method::Empty;
use tokio::select;
use tokio::sync::watch;

/// How a round of following the host ended.
enum Round {
	/// Start again: subscribe, and take a new snapshot or list.
	Again,

	/// Nobody reads the list, or it cannot go on.
	Over,
}

/// Keeps a list current until every reader is gone or the list fails
/// (D-0082).
///
/// A round subscribes to the topic and asks for the list, in that order, so
/// that the host holds no update back between the two. Updates that arrive
/// before the list wait for it. A round ends when an update skips a sequence
/// number, or when the client connects to a host that restarted, and the next
/// round starts from a new snapshot (D-0081).
pub async fn keep<Item>(client: Client, sender: watch::Sender<Listing<Item>>)
where
	Item: Entry,
{
	let mut runs = client.watch_run();
	let mut known_run = runs.borrow_and_update().clone();
	let mut keeper = Keeper::<Item>::new();

	loop {
		publish(&sender, |listing| return keeper.restart(listing));

		let round = follow(&client, &sender, &mut keeper, &mut runs, &mut known_run).await;

		if matches!(round, Round::Over) {
			return;
		}
	}
}

async fn follow<Item>(
	client: &Client,
	sender: &watch::Sender<Listing<Item>>,
	keeper: &mut Keeper<Item>,
	runs: &mut watch::Receiver<Option<RunIdentifier>>,
	known_run: &mut Option<RunIdentifier>,
) -> Round
where
	Item: Entry,
{
	let mut subscription = client.subscribe(Item::TOPIC);

	let parameters = Empty {};
	let list = client.request::<Item::ListMethod>(&parameters);
	tokio::pin!(list);

	let mut waiting_for_list = true;

	loop {
		select! {
			() = sender.closed() => return Round::Over,
			update = subscription.next() => {
				let update = match update {
					Ok(update) => update,
					Err(error) => {
						publish(sender, |listing| return fail(listing, ListError::Subscription(error)));

						return Round::Over;
					}
				};

				let change = Item::change(update.payload);
				let outcome = publish(sender, |listing| return keeper.receive(listing, update.sequence, change));

				if outcome.gap {
					return Round::Again;
				}
			},
			result = &mut list, if waiting_for_list => {
				waiting_for_list = false;

				let result = match result {
					Ok(result) => result,
					Err(error) => {
						publish(sender, |listing| return fail(listing, ListError::Request(error.to_string())));

						return Round::Over;
					}
				};

				let loaded = Item::loaded(result);

				// A reconnect to the same run then asks for the updates after the
				// list, also when none arrived yet.
				subscription.acknowledge(loaded.sequence);

				let outcome = publish(sender, |listing| return keeper.load(listing, loaded));

				if outcome.gap {
					return Round::Again;
				}
			},
			changed = runs.changed() => {
				if changed.is_err() {
					return Round::Over;
				}

				let run = runs.borrow_and_update().clone();

				if run != *known_run {
					let restarted = known_run.is_some();
					*known_run = run;

					if restarted {
						return Round::Again;
					}
				}
			},
		}
	}
}

/// Changes the listing, and tells the readers when it changed.
fn publish<Item>(sender: &watch::Sender<Listing<Item>>, change: impl FnOnce(&mut Listing<Item>) -> Outcome) -> Outcome {
	let mut outcome = Outcome::default();

	sender.send_if_modified(|listing| {
		outcome = change(listing);

		return outcome.changed;
	});

	return outcome;
}
