//! `jade-fake-agent --script <file>`: serves a script as an ACP v1 agent over standard input and output.

use agent_client_protocol::Stdio;
use clap::Parser;
use jade_fake_agent::agent::FakeAgent;
use jade_fake_agent::agent::Outcome;
use jade_fake_agent::script::Script;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// An ACP v1 agent that follows a script.
#[derive(Debug, Parser)]
struct Arguments {
	/// The script to follow.
	#[arg(long)]
	script: PathBuf,
}

#[tokio::main]
async fn main() -> ExitCode {
	let arguments = Arguments::parse();

	let script = match Script::from_path(&arguments.script) {
		Ok(script) => script,
		Err(error) => return fail(&error, 2),
	};

	return match FakeAgent::serve(script, Stdio::new()).await {
		Ok(Outcome::Closed) => ExitCode::SUCCESS,
		Ok(Outcome::Exited(code)) => ExitCode::from(code),
		Err(error) => fail(&error, 1),
	};
}

/// Standard output carries the protocol, so diagnostics go to standard error.
fn fail(error: &dyn std::fmt::Display, code: u8) -> ExitCode {
	// If standard error is closed there is nowhere left to report to.
	let _ = writeln!(std::io::stderr(), "jade-fake-agent: {error}");

	return ExitCode::from(code);
}
