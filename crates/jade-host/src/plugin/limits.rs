use std::time::Duration;
use wasmtime::ResourceLimiter;

/// The most memory an instance of a plugin may hold, in bytes, when the host
/// sets no limit.
pub const DEFAULT_MEMORY_BYTES: usize = 64 * 1024 * 1024;

/// The longest a call may run, when the host sets no limit.
pub const DEFAULT_CALL_DURATION: Duration = Duration::from_secs(10);

/// The most elements a table of a plugin may hold.
const TABLE_ELEMENTS: usize = 100_000;

/// The caps that wasmtime enforces on a plugin (D-0034).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PluginLimits {
	/// The most memory, in bytes, that all the memories of one instance of a
	/// plugin hold together. A plugin has up to two instances (D-0105).
	pub memory_bytes: usize,

	/// The longest one call may take, by the clock. The clock keeps running
	/// while the call waits, for a program it started or inside a WASI
	/// function. When it passes, the host drops the call and discards the
	/// instance (D-0087).
	pub call_duration: Duration,
}

impl Default for PluginLimits {
	fn default() -> Self {
		return Self { memory_bytes: DEFAULT_MEMORY_BYTES, call_duration: DEFAULT_CALL_DURATION };
	}
}

/// Caps the memory of one instance, and remembers when the plugin asked for
/// more.
#[derive(Debug)]
pub(super) struct MemoryLimiter {
	cap: usize,
	used: usize,
	exceeded: bool,
}

impl MemoryLimiter {
	pub(super) const fn new(cap: usize) -> Self {
		return Self { cap, used: 0, exceeded: false };
	}

	pub(super) const fn exceeded(&self) -> bool {
		return self.exceeded;
	}
}

impl ResourceLimiter for MemoryLimiter {
	fn memory_growing(&mut self, current: usize, desired: usize, _maximum: Option<usize>) -> wasmtime::Result<bool> {
		let total = self.used.saturating_sub(current).saturating_add(desired);

		if total > self.cap {
			self.exceeded = true;

			// An error stops the call, whether or not the plugin handles a failed allocation.
			return Err(wasmtime::format_err!("the plugin asked for more than {} bytes of memory", self.cap));
		}

		self.used = total;

		return Ok(true);
	}

	fn table_growing(&mut self, _current: usize, desired: usize, _maximum: Option<usize>) -> wasmtime::Result<bool> {
		return Ok(desired <= TABLE_ELEMENTS);
	}
}
