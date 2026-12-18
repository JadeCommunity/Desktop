use rune::AppHandle;
use tokio::sync::watch;

use crate::shell::ConnectionState;
use crate::shell::ShellState;

/// Copies every state of the connection into the state of the shell, until the connection ends.
pub async fn forward(mut states: watch::Receiver<ConnectionState>, application: AppHandle<ShellState>) {
	loop {
		let connection = states.borrow_and_update().clone();

		application.update(move |shell, _| shell.connection = connection);

		if states.changed().await.is_err() {
			return;
		}
	}
}
