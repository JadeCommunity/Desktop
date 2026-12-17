//! The `jade-real-agents` command line: checks the real agents installed on this machine, and
//! records scripts from them.

use super::catalog::CATALOG;
use super::catalog::RealAgent;
use super::exercise::Exercised;
use super::exercise::exercise;
use super::record::FIXTURE_DIRECTORY;
use super::record::record;
use super::report::describe;
use super::report::deviations;
use crate::client::Options;
use crate::script::Redaction;
use crate::script::Script;
use clap::Args;
use clap::Parser;
use clap::Subcommand;
use std::fmt::Display;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

/// Where the scripts recorded in this repository are.
const BUNDLED_SCRIPTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts");

/// Checks the real agents against the recorded scripts, and records new scripts.
#[derive(Debug, Parser)]
pub struct Arguments {
	#[command(subcommand)]
	command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
	/// Sends the prompts of each script to the matching agent installed on this machine and reports the result.
	Check(Check),

	/// Sends prompts to one real agent and writes what happened as a script.
	Record(Record),
}

#[derive(Debug, Args)]
struct Check {
	/// The folder with the scripts, named after the agents.
	#[arg(long, default_value = BUNDLED_SCRIPTS)]
	scripts: PathBuf,

	/// Checks only this agent. Repeat the option for several agents.
	#[arg(long = "agent", value_name = "NAME")]
	agents: Vec<String>,

	/// How long to wait for the answer to each request.
	#[arg(long, default_value_t = 180)]
	timeout_seconds: u64,
}

#[derive(Debug, Args)]
struct Record {
	/// The agent to record: claude-code, codex, opencode or pi.
	agent: String,

	/// The script to write.
	#[arg(long)]
	output: PathBuf,

	/// The mode to select before the first prompt, for example `default` to make Claude Code ask for permission.
	#[arg(long)]
	mode: Option<String>,

	/// A prompt to send. Repeat the option for several prompts.
	#[arg(long = "prompt", required = true)]
	prompts: Vec<String>,

	/// How long to wait for the answer to each request.
	#[arg(long, default_value_t = 180)]
	timeout_seconds: u64,
}

/// What the check found for one agent.
enum Verdict {
	NotInstalled,
	NoScript,
	Failed,
	Checked,
}

/// Runs the command and returns the process's exit code.
pub async fn run(arguments: Arguments) -> ExitCode {
	return match arguments.command {
		Command::Check(check) => check_all(&check).await,
		Command::Record(record) => record_one(&record).await,
	};
}

async fn check_all(check: &Check) -> ExitCode {
	let mut counts = [0_usize; 4];

	for agent in CATALOG
		.iter()
		.filter(|agent| return check.agents.is_empty() || check.agents.iter().any(|name| return name == agent.name))
	{
		say(format!("{} ({})", agent.display_name, agent.name));

		let verdict = check_one(agent, check).await;
		counts[verdict_index(&verdict)] += 1;
		say("");
	}

	let [checked, not_installed, no_script, failed] = counts;
	say(format!(
		"{checked} checked, {not_installed} not installed, {no_script} installed without a script, {failed} failed"
	));

	if failed > 0 {
		return ExitCode::FAILURE;
	}

	return ExitCode::SUCCESS;
}

const fn verdict_index(verdict: &Verdict) -> usize {
	return match verdict {
		Verdict::Checked => 0,
		Verdict::NotInstalled => 1,
		Verdict::NoScript => 2,
		Verdict::Failed => 3,
	};
}

async fn check_one(agent: &RealAgent, check: &Check) -> Verdict {
	if !agent.is_installed() {
		say(format!("  not installed: {} is not on the PATH", agent.executable));
		return Verdict::NotInstalled;
	}

	let path = check.scripts.join(format!("{}.json", agent.name));

	if !path.is_file() {
		say(format!("  installed, but there is no script yet: {} does not exist", path.display()));
		return Verdict::NoScript;
	}

	let script = match Script::from_path(&path) {
		Ok(script) => script,
		Err(error) => return fail(&error),
	};

	let prompts: Vec<String> = script.turns.iter().map(|turn| return turn.prompt.clone()).collect();

	let exercised = match run_agent(agent, check.timeout_seconds, script.mode.as_deref(), &prompts).await {
		Ok(exercised) => exercised,
		Err(message) => return fail(&message),
	};

	for line in describe(&exercised, &script) {
		say(format!("  {line}"));
	}

	let deviations = deviations(&exercised);

	if deviations.is_empty() {
		say("  D-0041: the agent behaves as the decision expects");
	}

	for deviation in deviations {
		say(format!("  D-0041 DEVIATION: {deviation}"));
	}

	return Verdict::Checked;
}

async fn record_one(record_arguments: &Record) -> ExitCode {
	let Some(agent) = RealAgent::named(&record_arguments.agent) else {
		say(format!("unknown agent {}, the agents are {}", record_arguments.agent, names()));
		return ExitCode::from(2);
	};

	if !agent.is_installed() {
		say(format!("{} is not installed: {} is not on the PATH", agent.display_name, agent.executable));
		return ExitCode::FAILURE;
	}

	return match record_agent(agent, record_arguments).await {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			say(format!("cannot record {}: {message}", agent.display_name));
			ExitCode::FAILURE
		}
	};
}

async fn record_agent(agent: &RealAgent, arguments: &Record) -> Result<(), String> {
	let mode = arguments.mode.as_deref();
	let (exercised, redactions) =
		run_agent_with_redactions(agent, arguments.timeout_seconds, mode, &arguments.prompts).await?;

	for line in describe(&exercised, &Script::default()) {
		say(format!("  {line}"));
	}

	let script = record(agent, &exercised, mode, &redactions).map_err(|error| return error_chain(&error))?;
	let text = script.to_json().map_err(|error| return error.to_string())?;
	std::fs::write(&arguments.output, text)
		.map_err(|error| return format!("{}: {error}", arguments.output.display()))?;

	say(format!("wrote {}. Read it before you commit it.", arguments.output.display()));

	return Ok(());
}

async fn run_agent(
	agent: &RealAgent,
	timeout_seconds: u64,
	mode: Option<&str>,
	prompts: &[String],
) -> Result<Exercised, String> {
	return run_agent_with_redactions(agent, timeout_seconds, mode, prompts)
		.await
		.map(|(exercised, _)| return exercised);
}

/// Runs the agent in a folder of its own and returns the redactions that hide the folder and the home directory.
async fn run_agent_with_redactions(
	agent: &RealAgent,
	timeout_seconds: u64,
	mode: Option<&str>,
	prompts: &[String],
) -> Result<(Exercised, Vec<Redaction>), String> {
	if let Some(launcher) = agent.missing_launcher() {
		return Err(format!("{launcher} is not on the PATH, and it starts the adapter"));
	}

	let folder = Folder::create(agent.name)?;
	let options = Options { timeout: Duration::from_secs(timeout_seconds), ..Options::default() };

	// Every request has its own limit. This one covers the processes starting and stopping.
	let total =
		Duration::from_secs(timeout_seconds) * (u32::try_from(prompts.len()).unwrap_or(u32::MAX).saturating_add(4));

	let run = exercise(agent, options, folder.path(), mode, prompts);

	let exercised = tokio::time::timeout(total, run)
		.await
		.map_err(|_| return format!("the agent did not finish within {total:?}"))?
		.map_err(|error| return error.to_string())?;

	let mut redactions = vec![Redaction::new(folder.path().display().to_string(), FIXTURE_DIRECTORY)];

	if let Some(home) = std::env::var_os("HOME") {
		redactions.push(Redaction::new(home.to_string_lossy(), "/home/user"));
	}

	return Ok((exercised, redactions));
}

fn fail(error: &dyn Display) -> Verdict {
	say(format!("  FAILED: {error}"));

	return Verdict::Failed;
}

fn error_chain(error: &dyn std::error::Error) -> String {
	let mut text = error.to_string();
	let mut source = error.source();

	while let Some(cause) = source {
		text = format!("{text}: {cause}");
		source = cause.source();
	}

	return text;
}

fn names() -> String {
	return CATALOG.iter().map(|agent| return agent.name).collect::<Vec<_>>().join(", ");
}

fn say(text: impl Display) {
	// If standard output is closed there is nowhere left to report to.
	let _ = writeln!(std::io::stdout(), "{text}");
}

/// A folder for one run, removed when the value is dropped.
struct Folder {
	path: PathBuf,
}

impl Folder {
	fn create(name: &str) -> Result<Self, String> {
		let path = std::env::temp_dir().join(format!("jade-real-agents-{}-{name}", std::process::id()));
		std::fs::create_dir_all(&path).map_err(|error| return format!("{}: {error}", path.display()))?;

		// Agents list sessions by the real path of the folder.
		let path = path
			.canonicalize()
			.map_err(|error| return format!("{}: {error}", path.display()))?;

		return Ok(Self { path });
	}

	fn path(&self) -> &Path {
		return &self.path;
	}
}

impl Drop for Folder {
	fn drop(&mut self) {
		// The folder is a leftover of a test run. A failure to remove it is not worth a second error.
		let _ = std::fs::remove_dir_all(&self.path);
	}
}
