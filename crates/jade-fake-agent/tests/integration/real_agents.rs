//! `jade-real-agents check` reports the agents that are installed and the ones that are not.
//!
//! The test needs no real agent. A directory first on the `PATH` holds empty `claude` and `pi`
//! programs, so they count as installed, and a `bunx` that starts the fake agent in their place.

use crate::support::run_to_completion;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn write_program(directory: &Path, name: &str, text: &str) {
	let path = directory.join(name);
	std::fs::write(&path, text).expect("the target temporary directory is writable");
	std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("the permissions can be set");
}

/// A `PATH` with the programs of two agents and a `bunx` that runs the fake agent with the script of the adapter it is asked for.
fn path_with_two_agents(name: &str) -> String {
	let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("real-agents-{}-{name}", std::process::id()));
	std::fs::create_dir_all(&directory).expect("the target temporary directory is writable");

	write_program(&directory, "claude", "#!/bin/sh\n");
	write_program(&directory, "pi", "#!/bin/sh\n");

	let scripts = Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts");
	let bunx = format!(
		"#!/bin/sh\ncase \"$1\" in\n  @agentclientprotocol/claude-agent-acp*) script=claude-code ;;\n  pi-acp*) script=pi ;;\n  *) exit 64 ;;\nesac\nexec {} --script {}/$script.json\n",
		env!("CARGO_BIN_EXE_jade-fake-agent"),
		scripts.display()
	);

	write_program(&directory, "bunx", &bunx);

	return directory.display().to_string();
}

#[test]
fn the_check_reports_two_installed_agents_and_two_that_are_not() {
	let mut command = Command::new(env!("CARGO_BIN_EXE_jade-real-agents"));
	command
		.arg("check")
		.arg("--timeout-seconds")
		.arg("10")
		.env("PATH", path_with_two_agents("two"));

	let finished = run_to_completion(command);

	assert!(finished.status.success(), "the check passes:\n{}", finished.stdout);
	assert!(finished.stdout.contains("Codex (codex)\n  not installed"), "{}", finished.stdout);
	assert!(finished.stdout.contains("OpenCode (opencode)\n  not installed"), "{}", finished.stdout);
	assert!(
		finished
			.stdout
			.contains("2 checked, 2 not installed, 0 installed without a script, 0 failed"),
		"{}",
		finished.stdout
	);
}

#[test]
fn the_check_reports_what_the_installed_agents_did() {
	let mut command = Command::new(env!("CARGO_BIN_EXE_jade-real-agents"));
	command
		.arg("check")
		.arg("--timeout-seconds")
		.arg("10")
		.env("PATH", path_with_two_agents("report"));

	let finished = run_to_completion(command);

	assert!(finished.stdout.contains("prompt 2: EndTurn, 1 permission request(s)"), "{}", finished.stdout);
	assert!(finished.stdout.contains("session/list:"), "{}", finished.stdout);
	assert!(finished.stdout.contains("session/load:"), "{}", finished.stdout);
}

/// The fake agent keeps its sessions in memory, so a second process does not know the session of the first.
/// That is what an agent that does not keep its history looks like, and the check says so without failing.
#[test]
fn the_check_records_an_agent_that_does_not_behave_as_d_0041_expects() {
	let mut command = Command::new(env!("CARGO_BIN_EXE_jade-real-agents"));
	command
		.arg("check")
		.arg("--timeout-seconds")
		.arg("10")
		.env("PATH", path_with_two_agents("deviation"));

	let finished = run_to_completion(command);

	assert!(finished.status.success(), "{}", finished.stdout);
	assert!(
		finished
			.stdout
			.contains("session/list: 0 session(s) in the folder, the session of this run is not listed"),
		"{}",
		finished.stdout
	);

	assert!(
		finished
			.stdout
			.contains("D-0041 DEVIATION: does not list the session it just made"),
		"{}",
		finished.stdout
	);

	assert!(finished.stdout.contains("D-0041 DEVIATION: session/load fails: "), "{}", finished.stdout);
}

#[test]
fn an_installed_agent_without_a_script_is_reported() {
	let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("no-scripts-{}", std::process::id()));
	std::fs::create_dir_all(&empty).expect("the target temporary directory is writable");

	let mut command = Command::new(env!("CARGO_BIN_EXE_jade-real-agents"));
	command
		.arg("check")
		.arg("--scripts")
		.arg(&empty)
		.env("PATH", path_with_two_agents("empty"));

	let finished = run_to_completion(command);

	assert!(finished.stdout.contains("installed, but there is no script yet"), "{}", finished.stdout);
	assert!(
		finished
			.stdout
			.contains("0 checked, 2 not installed, 2 installed without a script, 0 failed"),
		"{}",
		finished.stdout
	);
}
