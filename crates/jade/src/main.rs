use clap::Parser;
use jade::command_line::CommandLine;
use std::process::ExitCode;

fn main() -> ExitCode {
	return CommandLine::parse().run();
}
