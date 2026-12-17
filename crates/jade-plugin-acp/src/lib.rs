//! The generic ACP plugin, built as a WebAssembly component.

use bindings::exports::jade::host::agents::Guest;
use bindings::exports::jade::host::agents::Status;
use bindings::exports::jade::host::agents::Support;
use bindings::jade::host::settings::Setting;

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

struct Plugin;

impl Guest for Plugin {
	/// Reports nothing about any agent. T-0009 reads versions and sign-in states.
	fn detect(_agent: String, _settings: Vec<Setting>) -> Status {
		return Status { version: None, signed_in: None, support: Support::Supported };
	}
}

// The export macro expands to `unsafe` exported functions.
#[allow(unsafe_code)]
mod export {
	use super::Plugin;

	super::bindings::export!(Plugin with_types_in super::bindings);
}
