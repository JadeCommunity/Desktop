use super::SessionReading;
use super::keeper::Outcome;
use super::keeper::SessionKeeper;
use super::keeper::fail;
use crate::Client;
use jade_protocol::RunIdentifier;
use jade_protocol::SessionIdentifier;
use jade_protocol::Topic;
use tokio::select;
use tokio::sync::watch;

/// How a round of following the host ended.
enum Round {
	/// An update skipped a sequence number. Ask the host for the updates after
	/// the last one that applied.
	CatchUp,

	/// The host restarted. Start from a new snapshot.
	Again,

	/// Nobody reads the session, or it cannot go on.
	Over,
}

/// Keeps the state of a session current until every reader is gone or the
/// session fails (D-0041).
///
/// A round subscribes to the topic of the session, from the last sequence
/// number that applied when there is one. The host answers with the updates
/// after it, or with a snapshot. A round ends when an update skips a number,
/// and the next one asks the host again from the last number that applied. A
/// gap right after such a request means the host cannot fill it, so the
/// session starts again from a snapshot. A host that restarted begins with a
/// snapshot too (D-0081).
pub async fn keep(client: Client, session: SessionIdentifier, sender: watch::Sender<SessionReading>) {
	let mut runs = client.watch_run();
	let mut known_run = runs.borrow_and_update().clone();
	let mut keeper = SessionKeeper::new();
	let mut last_gap: Option<u64> = None;

	loop {
		let round = follow(&client, &session, &sender, &mut keeper, &mut runs, &mut known_run).await;

		match round {
			Round::Over => return,
			Round::Again => {
				last_gap = None;

				publish(&sender, |reading| return keeper.restart(reading));
			}
			Round::CatchUp => {
				if last_gap == keeper.sequence() {
					publish(&sender, |reading| return keeper.restart(reading));
				}

				last_gap = keeper.sequence();
			}
		}
	}
}

async fn follow(
	client: &Client,
	session: &SessionIdentifier,
	sender: &watch::Sender<SessionReading>,
	keeper: &mut SessionKeeper,
	runs: &mut watch::Receiver<Option<RunIdentifier>>,
	known_run: &mut Option<RunIdentifier>,
) -> Round {
	let mut subscription = client.subscribe_from(Topic::Session(session.clone()), keeper.sequence());

	loop {
		select! {
			() = sender.closed() => return Round::Over,
			update = subscription.next() => {
				let update = match update {
					Ok(update) => update,
					Err(error) => {
						publish(sender, |reading| return fail(reading, error));

						return Round::Over;
					}
				};

				let outcome = publish(sender, |reading| return keeper.receive(reading, update.sequence, update.payload));

				if outcome.gap {
					return Round::CatchUp;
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

/// Changes the reading, and tells the readers when it changed.
fn publish(sender: &watch::Sender<SessionReading>, change: impl FnOnce(&mut SessionReading) -> Outcome) -> Outcome {
	let mut outcome = Outcome::default();

	sender.send_if_modified(|reading| {
		outcome = change(reading);

		return outcome.changed;
	});

	return outcome;
}
