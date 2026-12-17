use super::bindings::jade::host::programs::Failure;
use super::bindings::jade::host::programs::Host;
use super::bindings::jade::host::programs::Limits;
use super::bindings::jade::host::programs::Output;
use crate::environment::HostEnvironment;
use std::collections::BTreeSet;
use std::io::Read;
use std::path::PathBuf;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::thread::JoinHandle;
use std::time::Duration;
use std::time::Instant;

/// How often the host checks on a running program.
const POLL_INTERVAL: Duration = Duration::from_millis(5);

/// The host's implementation of the `programs` interface for one plugin.
///
/// The plugin reaches only the programs that its manifest names, found by name
/// on the `PATH` of the host's environment (D-0034, D-0043).
#[derive(Debug, Clone)]
pub struct ProgramAccess {
	named: BTreeSet<String>,
	environment: Arc<HostEnvironment>,
}

impl ProgramAccess {
	/// Gives access to the programs in `named`.
	pub fn new(named: impl IntoIterator<Item = impl Into<String>>, environment: Arc<HostEnvironment>) -> Self {
		return Self { named: named.into_iter().map(Into::into).collect(), environment };
	}

	fn locate(&self, name: &str) -> Option<PathBuf> {
		if !self.named.contains(name) {
			return None;
		}

		return self.environment.find_program(name);
	}
}

impl Host for ProgramAccess {
	fn find(&mut self, name: String) -> Option<String> {
		return self.locate(&name).map(|path| return path.to_string_lossy().into_owned());
	}

	fn run(&mut self, name: String, arguments: Vec<String>, limits: Limits) -> Result<Output, Failure> {
		if !self.named.contains(&name) {
			return Err(Failure::NotDeclared);
		}

		let program = self.locate(&name).ok_or(Failure::NotFound)?;

		let mut command = Command::new(program);
		command
			.args(arguments)
			.env_clear()
			.stdin(Stdio::null())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped());

		// The filtered environment of D-0034: the program finds its own helpers on the PATH and nothing else.
		if let Some(path) = self.environment.variables().get("PATH") {
			command.env("PATH", path);
		}

		let child = command.spawn().map_err(|_| return Failure::NotFound)?;

		return wait(child, limits);
	}
}

fn wait(mut child: Child, limits: Limits) -> Result<Output, Failure> {
	let output_limit = limits.output_bytes as usize;
	let exceeded = Arc::new(AtomicBool::new(false));

	let standard_output = child
		.stdout
		.take()
		.map(|stream| return capture(stream, output_limit, &exceeded));

	let standard_error = child
		.stderr
		.take()
		.map(|stream| return capture(stream, output_limit, &exceeded));

	let deadline = Instant::now() + Duration::from_millis(u64::from(limits.timeout_milliseconds));

	let status = loop {
		if exceeded.load(Ordering::Acquire) {
			stop(&mut child);

			return Err(Failure::OutputTooLarge);
		}

		match child.try_wait() {
			Ok(Some(status)) => break status,
			Ok(None) => {}
			Err(_) => {
				stop(&mut child);

				return Err(Failure::NotFound);
			}
		}

		if Instant::now() >= deadline {
			stop(&mut child);

			return Err(Failure::TimedOut);
		}

		thread::sleep(POLL_INTERVAL);
	};

	let standard_output = collect(standard_output);
	let standard_error = collect(standard_error);

	if exceeded.load(Ordering::Acquire) {
		return Err(Failure::OutputTooLarge);
	}

	return Ok(Output {
		exit_code: status.code().unwrap_or(-1),
		standard_output: String::from_utf8_lossy(&standard_output).into_owned(),
		standard_error: String::from_utf8_lossy(&standard_error).into_owned(),
	});
}

/// Reads `stream` until it ends, and sets `exceeded` when it holds more than
/// `limit` bytes.
fn capture(mut stream: impl Read + Send + 'static, limit: usize, exceeded: &Arc<AtomicBool>) -> JoinHandle<Vec<u8>> {
	let exceeded = Arc::clone(exceeded);

	return thread::spawn(move || {
		let mut collected = Vec::new();
		let mut chunk = [0_u8; 8192];

		loop {
			match stream.read(&mut chunk) {
				Ok(0) | Err(_) => break,
				Ok(count) => {
					if count > limit - collected.len() {
						exceeded.store(true, Ordering::Release);

						break;
					}

					collected.extend_from_slice(&chunk[..count]);
				}
			}
		}

		return collected;
	});
}

fn collect(reader: Option<JoinHandle<Vec<u8>>>) -> Vec<u8> {
	return reader.and_then(|reader| return reader.join().ok()).unwrap_or_default();
}

fn stop(child: &mut Child) {
	// The program may have ended already, which is what the caller wants.
	let _ = child.kill();
	let _ = child.wait();
}
