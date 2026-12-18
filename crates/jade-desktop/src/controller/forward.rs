use rune::AppHandle;
use tokio::sync::watch;

use crate::shell::ShellState;

/// Copies every value of `values` into the state of the shell with `show`, until the sender is dropped.
///
/// The receiver keeps only the newest value, so a value that a newer one replaced before the shell took it is skipped.
pub async fn forward<Value>(
	mut values: watch::Receiver<Value>,
	shell: AppHandle<ShellState>,
	show: fn(&mut ShellState, Value),
) where
	Value: Clone + Send + Sync + 'static,
{
	loop {
		let value = values.borrow_and_update().clone();

		shell.update(move |state, _| show(state, value));

		if values.changed().await.is_err() {
			return;
		}
	}
}
