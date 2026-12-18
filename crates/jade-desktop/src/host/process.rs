use std::env;
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::process::Stdio;

use thiserror::Error;
use tokio::process::Command;

use super::HostFailure;
use super::HostLauncher;
use super::log::HostLog;
use super::log_path;

/// The name of the program that runs the host (D-0065).
const PROGRAM_NAME: &str = "jade";

/// Runs `jade serve` for a state directory, as a process of its own that outlives the application.
///
/// The process leads its own process group, so a signal that the terminal sends to the application does not
/// reach it, and nothing kills it when the application quits. Its standard output and error go to the log file
/// of the state directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostProcess {
	program: PathBuf,
	state_directory: PathBuf,
}

impl HostProcess {
	#[must_use]
	pub fn new(program: impl Into<PathBuf>, state_directory: impl Into<PathBuf>) -> Self {
		return Self { program: program.into(), state_directory: state_directory.into() };
	}

	/// The `jade` binary that ships with the application: the one in the folder of the running executable.
	/// Where the executable cannot be found, the program is `jade` on the `PATH`.
	#[must_use]
	pub fn beside_application(state_directory: impl Into<PathBuf>) -> Self {
		let program = env::current_exe()
			.ok()
			.and_then(|executable| executable.parent().map(|folder| folder.join(PROGRAM_NAME)))
			.unwrap_or_else(|| PathBuf::from(PROGRAM_NAME));

		return Self::new(program, state_directory);
	}

	#[must_use]
	pub fn program(&self) -> &Path {
		return &self.program;
	}

	async fn run(&self) -> Result<String, LaunchError> {
		let log = HostLog::open(&self.state_directory)
			.map_err(|source| LaunchError::Log { path: log_path(&self.state_directory), source })?;
		let (standard_output, standard_error) = log
			.outputs()
			.map_err(|source| LaunchError::Log { path: log.path().to_path_buf(), source })?;

		let mut child = Command::new(&self.program)
			.arg("serve")
			.arg("--state-directory")
			.arg(&self.state_directory)
			.stdin(Stdio::null())
			.stdout(standard_output)
			.stderr(standard_error)
			.process_group(0)
			.spawn()
			.map_err(|source| LaunchError::Start { program: self.program.clone(), source })?;

		let status = child.wait().await.map_err(LaunchError::Wait)?;
		let written = log.written();

		if written.is_empty() {
			return Ok(describe(status));
		}

		return Ok(written);
	}
}

impl HostLauncher for HostProcess {
	async fn start(&self) -> HostFailure {
		let reason = self.run().await.unwrap_or_else(|error| error.to_string());

		return HostFailure { reason, log_file: Some(log_path(&self.state_directory)) };
	}
}

/// Why the application could not run the host program, or lost track of it.
#[derive(Debug, Error)]
enum LaunchError {
	#[error("cannot open the log file {}: {source}", path.display())]
	Log { path: PathBuf, source: io::Error },

	#[error("cannot start {}: {source}", program.display())]
	Start { program: PathBuf, source: io::Error },

	#[error("cannot wait for the host: {0}")]
	Wait(io::Error),
}

fn describe(status: ExitStatus) -> String {
	if let Some(code) = status.code() {
		return format!("the host exited with code {code} and wrote nothing");
	}

	if let Some(signal) = status.signal() {
		return format!("a signal ended the host: {signal}");
	}

	return "the host ended".to_owned();
}
