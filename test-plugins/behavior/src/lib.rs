//! A component that behaves as the name of the agent says, for the tests of
//! the plugin host in `jade-host`.
//!
//! - `count` returns how many times it was called, so a test can tell whether
//!   two calls used the same instance.
//! - `loop` never returns.
//! - `allocate` asks for 256 MiB of memory.
//! - Any other name is a program: the component returns the path that the
//!   `programs` interface finds for it.

use bindings::exports::jade::host::agents::Guest;
use bindings::exports::jade::host::agents::Status;
use bindings::jade::host::programs;
use std::hint::black_box;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;

/// Bindings generated from `wit/host.wit`, for the `server-entry` world.
// wit-bindgen generates `unsafe` glue that the component model needs, and a
// `Vec::from_raw_parts` call that clippy flags. Both stay inside this module.
#[allow(unsafe_code, clippy::same_length_and_capacity)]
pub mod bindings {
	wit_bindgen::generate!({
		path: "../../wit",
		world: "server-entry",
		pub_export_macro: true,
	});
}

static CALLS: AtomicU32 = AtomicU32::new(0);

struct Plugin;

impl Guest for Plugin {
	fn detect(agent: String) -> Status {
		let version = match agent.as_str() {
			"count" => Some((CALLS.fetch_add(1, Ordering::Relaxed) + 1).to_string()),
			"loop" => loop {
				black_box(());
			},
			"allocate" => Some(black_box(vec![1_u8; 256 * 1024 * 1024]).len().to_string()),
			program => programs::find(program),
		};

		return Status { version, signed_in: None };
	}
}

// The export macro expands to `unsafe` exported functions.
#[allow(unsafe_code)]
mod export {
	use super::Plugin;

	super::bindings::export!(Plugin with_types_in super::bindings);
}
