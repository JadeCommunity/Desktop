//! A component that behaves as the name of the agent says, for the tests of
//! the plugin host in `jade-host`.
//!
//! - `count` returns how many times it was called, so a test can tell whether
//!   two calls used the same instance.
//! - `loop` never returns.
//! - `allocate` asks for 256 MiB of memory.
//! - `sleep` waits for an hour inside a WASI call, so it never returns in
//!   the time of a test.
//! - `settings` returns the settings it got, as `key=value` pairs joined
//!   by commas.
//! - `old` says that the plugin does not support the version of the agent.
//! - `run`, then a program and its arguments, each after a newline, runs the
//!   program through the `programs` interface with a timeout of an hour and
//!   returns its exit code.
//! - Any other name is a program: the component returns the path that the
//!   `programs` interface finds for it.

use bindings::exports::jade::host::agents::Guest;
use bindings::exports::jade::host::agents::SignIn;
use bindings::exports::jade::host::agents::Status;
use bindings::exports::jade::host::agents::Support;
use bindings::jade::host::programs;
use bindings::jade::host::settings::Setting;
use bindings::jade::host::settings::Value;
use std::hint::black_box;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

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
	fn detect(agent: String, settings: Vec<Setting>) -> Status {
		if agent == "old" {
			return Status {
				version: Some("0.1.0".to_owned()),
				sign_in: SignIn::Unknown,
				support: Support::Unsupported("Update the agent to 1.0.0 or later.".to_owned()),
			};
		}

		if agent == "signed-out" {
			return Status {
				version: Some("1.0.0".to_owned()),
				sign_in: SignIn::Required("Sign in with `test-agent login`.".to_owned()),
				support: Support::Supported,
			};
		}

		if agent == "signed-in" {
			return Status {
				version: Some("1.0.0".to_owned()),
				sign_in: SignIn::SignedIn,
				support: Support::Supported,
			};
		}

		let version = match agent.as_str() {
			"settings" => Some(describe(&settings)),
			"count" => Some((CALLS.fetch_add(1, Ordering::Relaxed) + 1).to_string()),
			"loop" => loop {
				black_box(());
			},
			"sleep" => {
				thread::sleep(Duration::from_hours(1));

				None
			}
			"allocate" => Some(black_box(vec![1_u8; 256 * 1024 * 1024]).len().to_string()),
			request if request.starts_with("run\n") => {
				let mut parts = request.split('\n').skip(1);
				let program = parts.next().unwrap_or_default();
				let arguments: Vec<String> = parts.map(str::to_owned).collect();
				let limits = programs::Limits { timeout_milliseconds: 3_600_000, output_bytes: 1024 };

				programs::run(program, &arguments, limits)
					.ok()
					.map(|output| output.exit_code.to_string())
			}
			program => programs::find(program),
		};

		return Status { version, sign_in: SignIn::Unknown, support: Support::Supported };
	}
}

fn describe(settings: &[Setting]) -> String {
	let pairs: Vec<String> = settings
		.iter()
		.map(|setting| {
			let value = match &setting.value {
				Value::Text(text) => text.clone(),
				Value::Number(number) => number.to_string(),
				Value::Integer(integer) => integer.to_string(),
				Value::Boolean(boolean) => boolean.to_string(),
			};

			return format!("{}={value}", setting.key);
		})
		.collect();

	return pairs.join(",");
}

// The export macro expands to `unsafe` exported functions.
#[allow(unsafe_code)]
mod export {
	use super::Plugin;

	super::bindings::export!(Plugin with_types_in super::bindings);
}
