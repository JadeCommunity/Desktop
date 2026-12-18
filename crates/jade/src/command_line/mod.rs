//! The `jade` command (D-0065): `jade serve` runs the host, and the other
//! subcommands talk to the running host over its socket.

use clap::Args;
use clap::Parser;
use clap::Subcommand;
use jade_protocol::location::default_state_directory;
use std::io;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

pub use self::error::CommandLineError;
pub use self::error::HostError;
pub use self::error::RestartError;
pub use self::error::ServeError;
pub use self::error::StatusError;
pub use self::error::StopError;
pub use self::report::StatusReport;

mod error;
mod host;
mod report;
mod restart;
mod serve;
mod status;
mod stop;

#[cfg(test)]
mod tests;

/// The Jade host and its command line.
#[derive(Debug, Parser)]
#[command(name = "jade", version, about, arg_required_else_help = true)]
pub struct CommandLine {
	#[command(subcommand)]
	pub command: Command,
}

/// The subcommands of `jade`.
#[derive(Debug, Subcommand)]
pub enum Command {
	/// Run the host: listen on the socket of the state directory until a signal ends it.
	Serve(ServeArguments),

	/// Print what the running host is doing.
	Status(StatusArguments),

	/// Stop the running host: its turns end as interrupted, and its agents end.
	Stop(StateDirectoryArguments),

	/// Stop the running host if one runs, and start another in the background.
	Restart(ServeArguments),
}

/// Which state directory a command works on.
#[derive(Debug, Args, Clone, Default, PartialEq, Eq)]
pub struct StateDirectoryArguments {
	/// The state directory, which holds the socket.
	#[arg(
		long,
		value_name = "DIRECTORY",
		help = "The state directory, which holds the socket [default: $XDG_STATE_HOME/jade, or ~/.local/state/jade]"
	)]
	pub state_directory: Option<PathBuf>,
}

impl StateDirectoryArguments {
	/// The path that was asked for, or the default one. `None` when none was
	/// given and the default cannot be found, because neither `XDG_STATE_HOME`
	/// nor `HOME` is usable.
	#[must_use]
	pub fn resolve(&self) -> Option<PathBuf> {
		return self.state_directory.clone().or_else(default_state_directory);
	}
}

/// The arguments of `jade serve`, which `jade restart` passes on to the host
/// it starts.
#[derive(Debug, Args, Clone, Default, PartialEq, Eq)]
pub struct ServeArguments {
	/// Which state directory to run on.
	#[command(flatten)]
	pub state: StateDirectoryArguments,

	/// The configuration file.
	#[arg(
		long = "config",
		value_name = "FILE",
		help = "The configuration file, which must exist [default: $XDG_CONFIG_HOME/jade/config.toml, or 		        ~/.config/jade/config.toml, when there is one]"
	)]
	pub configuration: Option<PathBuf>,
}

/// The arguments of `jade status`.
#[derive(Debug, Args, Clone, Default, PartialEq, Eq)]
pub struct StatusArguments {
	/// Which state directory to ask.
	#[command(flatten)]
	pub state: StateDirectoryArguments,
}

impl CommandLine {
	/// Runs the command and says on the standard error what went wrong. The
	/// exit code is 0 when the command did what it was asked and 1 when not.
	pub fn run(self) -> ExitCode {
		let runtime = match tokio::runtime::Builder::new_multi_thread().enable_all().build() {
			Ok(runtime) => runtime,
			Err(error) => return fail(&format!("cannot start the runtime: {error}")),
		};

		return match runtime.block_on(self.execute()) {
			Ok(()) => ExitCode::SUCCESS,
			Err(error) => fail(&error.to_string()),
		};
	}

	/// Runs the command inside a Tokio runtime.
	///
	/// # Errors
	///
	/// Returns the error of the command that ran.
	pub async fn execute(self) -> Result<(), CommandLineError> {
		return match self.command {
			Command::Serve(arguments) => Ok(serve::serve(&arguments).await?),
			Command::Status(arguments) => Ok(status::status(&arguments).await?),
			Command::Stop(arguments) => Ok(stop::stop(&arguments).await?),
			Command::Restart(arguments) => Ok(restart::restart(&arguments).await?),
		};
	}
}

fn fail(message: &str) -> ExitCode {
	// Nothing is left to report a failed write of the report to.
	let _ = writeln!(io::stderr().lock(), "jade: {message}");

	return ExitCode::FAILURE;
}
