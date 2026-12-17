use std::sync::mpsc;
use std::sync::mpsc::RecvTimeoutError;
use std::thread;
use std::thread::JoinHandle;
use std::time::Duration;
use wasmtime::Engine;

/// How often the epoch of the engine advances. A plugin that computes without
/// waiting gives control back to the host once every tick, so the host can
/// cancel it.
pub(super) const TICK: Duration = Duration::from_millis(10);

/// Advances the epoch of an engine on a background thread, so that a plugin
/// that loops yields to the host. It stops when dropped.
#[derive(Debug)]
pub(super) struct EpochTicker {
	stop: Option<mpsc::Sender<()>>,
	thread: Option<JoinHandle<()>>,
}

impl EpochTicker {
	/// Starts the thread.
	///
	/// # Errors
	///
	/// Returns an error when the operating system cannot start a thread.
	pub(super) fn start(engine: Engine) -> std::io::Result<Self> {
		let (stop, receiver) = mpsc::channel::<()>();

		let thread = thread::Builder::new().name("jade-plugin-epoch".to_owned()).spawn(move || {
			while receiver.recv_timeout(TICK) == Err(RecvTimeoutError::Timeout) {
				engine.increment_epoch();
			}
		})?;

		return Ok(Self { stop: Some(stop), thread: Some(thread) });
	}
}

impl Drop for EpochTicker {
	fn drop(&mut self) {
		drop(self.stop.take());

		if let Some(thread) = self.thread.take() {
			// The thread only fails by panicking, and there is nothing left to clean up.
			let _ = thread.join();
		}
	}
}
