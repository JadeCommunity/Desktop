use super::bindings::jade::host::programs::Failure;
use super::bindings::jade::host::programs::Host;
use super::bindings::jade::host::programs::Limits;
use super::bindings::jade::host::programs::Output;
use crate::environment::HostEnvironment;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncRead;
use tokio::io::AsyncReadExt;
use tokio::process::Child;
use tokio::process::Command;
use tokio::time::timeout;

/// The host's implementation of the `programs` interface for one plugin.
///
/// The plugin reaches only the programs that its manifest names, found by name
/// on the `PATH` of the host's environment (D-0034, D-0043).
///
/// A plugin asks for a program by the name its manifest gives. When a person
/// changed the program of the plugin's agent (D-0085), the host finds and runs
/// the changed program under that name.
///
/// During a call of the driver, the plugin reaches no program, because a
/// driver does no I/O (D-0080).
#[derive(Debug, Clone)]
pub struct ProgramAccess {
	named: BTreeSet<String>,
	replacements: BTreeMap<String, String>,
	environment: Arc<HostEnvironment>,
	available: bool,
}

impl ProgramAccess {
	/// Gives access to the programs in `named`.
	pub fn new(named: impl IntoIterator<Item = impl Into<String>>, environment: Arc<HostEnvironment>) -> Self {
		return Self {
			named: named.into_iter().map(Into::into).collect(),
			replacements: BTreeMap::new(),
			environment,
			available: true,
		};
	}

	/// Whether the plugin reaches its programs in the calls that follow. When
	/// they are not available, `find` finds nothing and `run` fails as for a
	/// program that the manifest does not name.
	pub(super) const fn set_available(&mut self, available: bool) {
		self.available = available;
	}

	/// Runs `replacement` when the plugin asks for `name`. The replacement is a
	/// program like the ones of an agent: a path, or a name that the host
	/// searches on its PATH. The plugin still cannot ask for it by its own name.
	#[must_use]
	pub fn with_replacement(mut self, name: impl Into<String>, replacement: impl Into<String>) -> Self {
		self.replacements.insert(name.into(), replacement.into());

		return self;
	}

	fn is_reachable(&self, name: &str) -> bool {
		return self.available && self.named.contains(name);
	}

	fn locate(&self, name: &str) -> Option<PathBuf> {
		if !self.is_reachable(name) {
			return None;
		}

		let program = self.replacements.get(name).map_or(name, String::as_str);

		return self.environment.find_program(program);
	}
}

impl Host for ProgramAccess {
	async fn find(&mut self, name: String) -> Option<String> {
		return self.locate(&name).map(|path| return path.to_string_lossy().into_owned());
	}

	/// A program that this call started ends when the call is dropped, because
	/// the host drops the call at the limit by the clock. Only the program
	/// itself ends: a process that it started in the background keeps running
	/// (see `wait`).
	async fn run(&mut self, name: String, arguments: Vec<String>, limits: Limits) -> Result<Output, Failure> {
		if !self.is_reachable(&name) {
			return Err(Failure::NotDeclared);
		}

		let program = self.locate(&name).ok_or(Failure::NotFound)?;

		let mut command = Command::new(program);
		command
			.args(arguments)
			.env_clear()
			.stdin(Stdio::null())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.kill_on_drop(true);

		// The filtered environment of D-0034: the program finds its own helpers on the PATH and nothing else.
		if let Some(path) = self.environment.variables().get("PATH") {
			command.env("PATH", path);
		}

		let child = command.spawn().map_err(|_| return Failure::NotFound)?;

		return wait(child, limits).await;
	}
}

/// Waits for the program to end and for its output, within the timeout of
/// `limits`.
///
/// A process that the program left in the background can hold the pipes open
/// after the program ends, so the wait for the output ends at the timeout too.
/// Ending a program kills only that program, not the processes it started: that
/// needs a process group, and Jade has no unsafe code and no dependency that
/// signals one.
async fn wait(mut child: Child, limits: Limits) -> Result<Output, Failure> {
	let output_limit = limits.output_bytes as usize;
	let duration = Duration::from_millis(u64::from(limits.timeout_milliseconds));

	let standard_output = child.stdout.take();
	let standard_error = child.stderr.take();

	let finished = timeout(duration, async {
		return tokio::try_join!(
			read_limited(standard_output, output_limit),
			read_limited(standard_error, output_limit),
			status(&mut child),
		);
	})
	.await;

	let (standard_output, standard_error, status) = match finished {
		Ok(Ok(finished)) => finished,
		Ok(Err(failure)) => {
			stop(&mut child).await;

			return Err(failure);
		}
		Err(_) => {
			stop(&mut child).await;

			return Err(Failure::TimedOut);
		}
	};

	return Ok(Output {
		exit_code: status.code().unwrap_or(-1),
		standard_output: String::from_utf8_lossy(&standard_output).into_owned(),
		standard_error: String::from_utf8_lossy(&standard_error).into_owned(),
	});
}

async fn status(child: &mut Child) -> Result<ExitStatus, Failure> {
	return child.wait().await.map_err(|_| return Failure::NotFound);
}

/// Reads `stream` until it ends. Fails when it holds more than `limit` bytes.
async fn read_limited(stream: Option<impl AsyncRead + Unpin>, limit: usize) -> Result<Vec<u8>, Failure> {
	let Some(stream) = stream else {
		return Ok(Vec::new());
	};

	let mut collected = Vec::new();

	// One byte past the limit is enough to know that the output is too large.
	let mut bounded = stream.take(limit as u64 + 1);

	// A read error ends the output, as the end of the stream does.
	let _ = bounded.read_to_end(&mut collected).await;

	if collected.len() > limit {
		return Err(Failure::OutputTooLarge);
	}

	return Ok(collected);
}

async fn stop(child: &mut Child) {
	// The program may have ended already, which is what the caller wants.
	let _ = child.kill().await;
}
