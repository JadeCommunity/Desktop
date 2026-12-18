//! The controller: the one task that talks to the host for the window (T-0018).
//!
//! It owns the client of the connection and the lists of the profile (D-0082). Each list that changes is copied into
//! `ShellState`, which stays plain data that the views draw, so no view reaches the host.

use std::time::Duration;

use jade_client::Client;
use jade_client::ProfileLists;
use rune::AppHandle;
use tokio::task::JoinSet;
use tokio::time::MissedTickBehavior;
use tokio::time::interval;

pub use self::forward::forward;
use crate::shell::ShellState;
use crate::shell::system_now;

mod forward;

#[cfg(test)]
mod tests;

/// How often the controller reads the clock.
const TICK: Duration = Duration::from_secs(1);

/// Fills `shell` from the host behind `client` and keeps it current, until the task is dropped.
pub async fn control(client: Client, shell: AppHandle<ShellState>) {
	let lists = ProfileLists::start(&client);

	// Dropping the set, when this task ends, stops every task in it.
	let mut tasks = JoinSet::new();

	tasks.spawn(forward(lists.sessions.watch(), shell.clone(), ShellState::show_sessions));
	tasks.spawn(forward(lists.agents.watch(), shell.clone(), ShellState::show_agents));
	tasks.spawn(forward(lists.projects.watch(), shell.clone(), ShellState::show_projects));
	tasks.spawn(tick(shell));

	while tasks.join_next().await.is_some() {}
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
