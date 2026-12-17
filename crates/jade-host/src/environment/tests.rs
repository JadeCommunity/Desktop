use super::CaptureError;
use super::CaptureOptions;
use super::HostEnvironment;
use crate::configuration::EnvironmentChanges;
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;
use std::time::Instant;

type TestResult = Result<(), Box<dyn Error>>;

const RUN_SCRIPT: &str = "for argument; do script=\"$argument\"; done\neval \"$script\"";

fn executable(folder: &Path, name: &str, body: &str) -> Result<PathBuf, Box<dyn Error>> {
	let path = folder.join(name);

	fs::write(&path, format!("#!/bin/sh\n{body}\n"))?;
	fs::set_permissions(&path, fs::Permissions::from_mode(0o755))?;

	return Ok(path);
}

/// A fake login shell that adds `extra` to the front of `PATH`, prints noise
/// like a startup file, then runs the script the host passes as its last
/// argument.
fn fake_shell(folder: &Path, extra: &Path) -> Result<PathBuf, Box<dyn Error>> {
	let body =
		format!("PATH=\"{}:$PATH\"; export PATH\necho 'noise from the startup files'\n{RUN_SCRIPT}", extra.display());

	return executable(folder, "fake-shell", &body);
}

fn service() -> BTreeMap<String, String> {
	return BTreeMap::from([
		("PATH".to_owned(), "/usr/bin:/bin".to_owned()),
		("HOME".to_owned(), "/home/person".to_owned()),
	]);
}

fn options(shell: PathBuf, timeout: Duration) -> CaptureOptions {
	return CaptureOptions { shell: Some(shell), timeout };
}

fn capture(shell: PathBuf) -> HostEnvironment {
	return HostEnvironment::capture_with(
		&options(shell, Duration::from_secs(10)),
		&EnvironmentChanges::default(),
		service(),
	);
}

#[test]
fn agent_only_on_the_shell_path_is_found() -> TestResult {
	let folder = tempfile::tempdir()?;
	let extra = folder.path().join("extra");

	fs::create_dir(&extra)?;
	executable(&extra, "agent", "exit 0")?;

	let environment = capture(fake_shell(folder.path(), &extra)?);

	assert_eq!(environment.fallback(), None);
	assert_eq!(environment.find_program("agent"), Some(extra.join("agent")));
	assert_eq!(environment.find_program("missing"), None);

	let status = environment.configure(&mut Command::new("agent")).status()?;

	assert!(status.success());

	return Ok(());
}

#[test]
fn changes_replace_and_remove_variables() -> TestResult {
	let folder = tempfile::tempdir()?;
	let shell =
		executable(folder.path(), "fake-shell", &format!("export JADE_REMOVED=secret HOME=/from/shell\n{RUN_SCRIPT}"))?;

	let changes = EnvironmentChanges {
		add: BTreeMap::from([("ADDED".to_owned(), "one".to_owned())]),
		replace: BTreeMap::from([("HOME".to_owned(), "/replaced".to_owned())]),
		remove: vec!["JADE_REMOVED".to_owned()],
	};

	let environment = HostEnvironment::capture_with(&options(shell, Duration::from_secs(10)), &changes, service());

	assert_eq!(environment.fallback(), None);
	assert_eq!(environment.variables().get("HOME").map(String::as_str), Some("/replaced"));
	assert_eq!(environment.variables().get("ADDED").map(String::as_str), Some("one"));
	assert_eq!(environment.variables().get("JADE_REMOVED"), None);

	let output = environment
		.configure(&mut Command::new("/bin/sh"))
		.args(["-c", "echo \"$HOME:${JADE_REMOVED-unset}\""])
		.output()?;

	assert_eq!(String::from_utf8(output.stdout)?, "/replaced:unset\n");

	return Ok(());
}

#[test]
fn changes_apply_in_the_fallback_too() {
	let changes = EnvironmentChanges {
		replace: BTreeMap::from([("HOME".to_owned(), "/replaced".to_owned())]),
		remove: vec!["PATH".to_owned()],
		..EnvironmentChanges::default()
	};

	let environment = HostEnvironment::capture_with(
		&options(PathBuf::from("/nonexistent/shell"), Duration::from_secs(1)),
		&changes,
		service(),
	);

	assert!(environment.is_fallback());
	assert_eq!(environment.variables().get("HOME").map(String::as_str), Some("/replaced"));
	assert_eq!(environment.variables().get("PATH"), None);
}

#[test]
fn hanging_shell_falls_back_after_the_time_limit() -> TestResult {
	let folder = tempfile::tempdir()?;
	let shell = executable(folder.path(), "hanging-shell", "exec sleep 30")?;
	let limit = Duration::from_millis(300);

	let started = Instant::now();
	let environment = HostEnvironment::capture_with(&options(shell, limit), &EnvironmentChanges::default(), service());

	assert!(started.elapsed() < Duration::from_secs(10));
	assert_eq!(environment.fallback(), Some(&CaptureError::TimedOut(limit)));
	assert_eq!(environment.variables(), &service());

	return Ok(());
}

#[test]
fn failing_shell_falls_back() -> TestResult {
	let folder = tempfile::tempdir()?;
	let environment = capture(executable(folder.path(), "failing-shell", "exit 3")?);

	assert!(matches!(environment.fallback(), Some(CaptureError::Failed(_))));
	assert_eq!(environment.variables(), &service());

	return Ok(());
}

#[test]
fn shell_that_prints_no_environment_falls_back() -> TestResult {
	let folder = tempfile::tempdir()?;
	let environment = capture(executable(folder.path(), "silent-shell", "echo hello")?);

	assert_eq!(environment.fallback(), Some(&CaptureError::Malformed));

	return Ok(());
}

#[test]
fn restart_reads_the_shell_again() -> TestResult {
	let folder = tempfile::tempdir()?;
	let first = folder.path().join("first");
	let second = folder.path().join("second");

	fs::create_dir(&first)?;
	fs::create_dir(&second)?;
	executable(&second, "tool", "exit 0")?;

	let shell = fake_shell(folder.path(), &first)?;

	assert_eq!(capture(shell.clone()).find_program("tool"), None);

	fake_shell(folder.path(), &second)?;

	assert_eq!(capture(shell).find_program("tool"), Some(second.join("tool")));

	return Ok(());
}

#[test]
fn programs_with_a_slash_are_not_searched() -> TestResult {
	let folder = tempfile::tempdir()?;
	let program = executable(folder.path(), "direct", "exit 0")?;
	let environment = capture(PathBuf::from("/nonexistent/shell"));

	assert_eq!(environment.find_program(&program.display().to_string()), Some(program));
	assert_eq!(environment.find_program("/nonexistent/direct"), None);

	return Ok(());
}
