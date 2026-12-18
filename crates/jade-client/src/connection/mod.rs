//! The task that keeps the connection to the host alive (D-0029).
//!
//! One task owns the socket and every piece of state that outlives a
//! connection. The handles of the client talk to it through a channel, so no
//! lock is shared.

use self::exchange::Exchange;
use self::link::Incoming;
use self::link::Link;
use self::link::Refusal;
use crate::ClientConfiguration;
use crate::ConnectionState;
use crate::command::Command;
use jade_protocol::NoCommonVersion;
use jade_protocol::RunIdentifier;
use std::time::Duration;
use tokio::select;
use tokio::sync::mpsc;
use tokio::sync::watch;
use tokio::time::sleep;

mod exchange;
mod link;

#[cfg(test)]
pub mod tests;

/// Why a connection ended.
#[derive(Debug, PartialEq, Eq)]
enum Served {
	/// The connection dropped, or the host closed it.
	Lost,

	/// Every handle is gone, so nobody needs the connection.
	Stopped,
}

/// Connects, serves the handles until the connection drops, and connects
/// again, until the handles are gone or the host speaks no common version.
pub async fn run(
	configuration: ClientConfiguration,
	mut commands: mpsc::UnboundedReceiver<Command>,
	state: watch::Sender<ConnectionState>,
	run: watch::Sender<Option<RunIdentifier>>,
) {
	let mut exchange = Exchange::new();
	let mut failed_attempts: u32 = 0;

	loop {
		match Link::establish(&configuration).await {
			Ok((link, initialized)) => {
				failed_attempts = 0;

				run.send_replace(Some(initialized.run.clone()));
				exchange.resume(initialized.run, &link);
				state.send_replace(ConnectionState::Connected);

				if serve(&mut exchange, &mut commands, link).await == Served::Stopped {
					return;
				}

				exchange.lose();
				state.send_replace(ConnectionState::Reconnecting { failed_attempts: 0, delay: Duration::ZERO });
			}
			Err(Refusal::VersionNotSupported(error)) => {
				state.send_replace(ConnectionState::VersionNotSupported(error));
				exchange.fail_all(error);

				refuse_commands(&mut commands, error).await;

				return;
			}
			Err(Refusal::Unavailable) => {
				failed_attempts = failed_attempts.saturating_add(1);

				let delay = configuration.backoff.delay(failed_attempts);
				state.send_replace(ConnectionState::Reconnecting { failed_attempts, delay });

				if !wait(&mut exchange, &mut commands, delay).await {
					return;
				}
			}
		}
	}
}

/// Serves the handles and the host on one connection.
async fn serve(exchange: &mut Exchange, commands: &mut mpsc::UnboundedReceiver<Command>, mut link: Link) -> Served {
	loop {
		select! {
			command = commands.recv() => match command {
				Some(command) => exchange.accept(command, Some(&link)),
				None => return Served::Stopped,
			},
			incoming = link.incoming.recv() => match incoming {
				Some(Incoming::Frame(frame)) => exchange.handle(frame, &link),
				Some(Incoming::Closed) | None => return Served::Lost,
			},
		}
	}
}

/// Waits `delay` before the next attempt, and keeps what the handles ask in
/// the meantime. Returns `false` when every handle is gone.
async fn wait(exchange: &mut Exchange, commands: &mut mpsc::UnboundedReceiver<Command>, delay: Duration) -> bool {
	let timer = sleep(delay);
	tokio::pin!(timer);

	loop {
		select! {
			() = &mut timer => return true,
			command = commands.recv() => match command {
				Some(command) => exchange.accept(command, None),
				None => return false,
			},
		}
	}
}

/// Answers every command with the version error, until every handle is
/// gone. The client does not try again, so nothing else can happen.
async fn refuse_commands(commands: &mut mpsc::UnboundedReceiver<Command>, error: NoCommonVersion) {
	while let Some(command) = commands.recv().await {
		Exchange::refuse(command, error);
	}
}
