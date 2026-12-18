use rune::AppHandle;
use tokio::sync::watch;

use crate::shell::ShellState;

/// Copies every value of `values` into the state of the shell with `show`, until the sender is dropped.
///
/// The receiver keeps only the newest value, so a value that a newer one replaced before the shell took it is skipped.
pub async fn forward<Value, Show>(mut values: watch::Receiver<Value>, shell: AppHandle<ShellState>, show: Show)
where
	Value: Clone + Send + Sync + 'static,
	Show: Fn(&mut ShellState, Value) + Clone + Send + 'static,
{
	loop {
		let value = values.borrow_and_update().clone();
		let show = show.clone();

		shell.update(move |state, _| show(state, value));

		if values.changed().await.is_err() {
			return;
		}
	}
}
