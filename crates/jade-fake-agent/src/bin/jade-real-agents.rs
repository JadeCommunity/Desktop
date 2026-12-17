//! `jade-real-agents check` and `jade-real-agents record <agent>`.

use clap::Parser;
use jade_fake_agent::real_agents::command::Arguments;
use jade_fake_agent::real_agents::command::run;
use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
	return run(Arguments::parse()).await;
}
