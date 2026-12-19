//! The controller: the one task that talks to the host for the window (T-0018).
//!
//! It owns the client of the connection, the lists of the profile (D-0082) and the session that the main area shows.
//! Each of them that changes is copied into `ShellState`, which stays plain data that the views draw. The views push
//! intents to the outbox of the state, and the controller sends each one to the host in a task of its own and gives
//! the state the reply.

use std::time::Duration;

use jade_client::Client;
use jade_client::LiveSession;
use jade_client::ProfileLists;
use rune::AppHandle;
use tokio::select;
use tokio::sync::mpsc;
use tokio::task::AbortHandle;
use tokio::task::JoinSet;
use tokio::time::MissedTickBehavior;
use tokio::time::interval;

use self::answer::answer;
pub use self::forward::forward;
use crate::shell::Intent;
use crate::shell::ShellState;
use crate::shell::system_now;

mod answer;
mod forward;
mod refusal;

#[cfg(test)]
mod tests;

/// How often the controller reads the clock.
const TICK: Duration = Duration::from_secs(1);

/// Fills `shell` from the host behind `client` and keeps it current, and carries out each of `intents`, until the
/// sender of the intents is dropped.
pub async fn control(client: Client, mut intents: mpsc::UnboundedReceiver<Intent>, shell: AppHandle<ShellState>) {
	let lists = ProfileLists::start(&client);

	// Dropping the set, when this task ends, stops every task in it.
	let mut tasks = JoinSet::new();
	let mut followed: Option<AbortHandle> = None;

	tasks.spawn(forward(lists.sessions.watch(), shell.clone(), ShellState::show_sessions));
	tasks.spawn(forward(lists.agents.watch(), shell.clone(), ShellState::show_agents));
	tasks.spawn(forward(lists.projects.watch(), shell.clone(), ShellState::show_projects));
	tasks.spawn(forward(lists.settings.watch(), shell.clone(), ShellState::show_settings));
	tasks.spawn(tick(shell.clone()));

	loop {
		select! {
			intent = intents.recv() => {
				let Some(intent) = intent else {
					return;
				};

				if let Intent::Open(session) = &intent {
					// The session that was open stops being followed once its forward drops its receiver.
					if let Some(previous) = followed.take() {
						previous.abort();
					}

					let live = LiveSession::start(&client, session.clone());
					let session = session.clone();

					followed = Some(tasks.spawn(forward(live.watch(), shell.clone(), move |state, reading| {
						state.show_reading(&session, reading);
					})));
				}

				tasks.spawn(answer(client.clone(), shell.clone(), intent));
			}
			Some(_) = tasks.join_next() => {}
		}
	}
}

/// Gives the shell the time every second. The shell draws again only when what it shows depends on it.
async fn tick(shell: AppHandle<ShellState>) {
	let mut ticks = interval(TICK);

	ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);

	loop {
		ticks.tick().await;

		let now = system_now();

		shell.update_if(move |state, _| return state.tick(now));
	}
}
