use super::CaptureError;
use super::CaptureOptions;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::time::Instant;

/// How long the host waits for the login shell by default.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// Text printed before and after the environment, so that whatever the shell
/// startup files print does not end up in it.
const MARKER: &str = "__JADE_ENVIRONMENT__";

/// The arguments that make a shell run `script` as a login shell. bash, zsh
/// and fish take the same ones.
///
/// The shell also runs interactively (`-i`). Many people set their `PATH` in
/// `.bashrc`, `.zshrc` or an interactive block of `config.fish` (the Homebrew
/// setup is often there), which a login shell alone does not read. The shell
/// has no terminal, so it cannot ask questions.
fn arguments(script: &str) -> Vec<String> {
	return ["-l", "-i", "-c", script].map(str::to_owned).to_vec();
}

fn script() -> String {
	return format!("printf '%s' {MARKER}; env -0; printf '%s' {MARKER}");
}

pub fn capture(
	options: &CaptureOptions,
	service: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, CaptureError> {
	let shell = options
		.shell
		.clone()
		.or_else(account_shell)
		.or_else(|| return service.get("SHELL").map(PathBuf::from))
		.or_else(|| return std::env::var_os("SHELL").map(PathBuf::from))
		.ok_or(CaptureError::NoShell)?;

	let output = run(&shell, options.timeout)?;

	return parse(&output);
}

fn run(shell: &Path, timeout: Duration) -> Result<Vec<u8>, CaptureError> {
	let deadline = Instant::now() + timeout;

	let mut child = Command::new(shell)
		.args(arguments(&script()))
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::null())
		.spawn()
		.map_err(|error| return CaptureError::spawn(shell, &error))?;

	// A thread reads the pipe so that a large environment cannot fill it. The
	// host never joins the thread: a process the shell left behind can keep
	// the pipe open after the shell is gone.
	let mut pipe = child.stdout.take().ok_or(CaptureError::Malformed)?;
	let (sender, receiver) = mpsc::channel();

	thread::spawn(move || {
		let mut bytes = Vec::new();
		let _ = pipe.read_to_end(&mut bytes);
		let _ = sender.send(bytes);
	});

	loop {
		match child.try_wait() {
			Ok(Some(status)) if status.success() => break,
			Ok(Some(status)) => return Err(CaptureError::failed(status)),
			Ok(None) if Instant::now() >= deadline => {
				let _ = child.kill();
				let _ = child.wait();

				return Err(CaptureError::TimedOut(timeout));
			}
			Ok(None) => thread::sleep(Duration::from_millis(10)),
			Err(error) => return Err(CaptureError::spawn(shell, &error)),
		}
	}

	return receiver
		.recv_timeout(deadline.saturating_duration_since(Instant::now()))
		.map_err(|_| return CaptureError::TimedOut(timeout));
}

fn parse(output: &[u8]) -> Result<BTreeMap<String, String>, CaptureError> {
	let marker = MARKER.as_bytes();

	let start = find(output, marker).ok_or(CaptureError::Malformed)? + marker.len();
	let length = rfind(&output[start..], marker).ok_or(CaptureError::Malformed)?;

	let variables: BTreeMap<String, String> = output[start..start + length]
		.split(|byte| return *byte == 0)
		.filter_map(|entry| {
			let text = String::from_utf8_lossy(entry);
			let (name, value) = text.split_once('=')?;

			if name.is_empty() {
				return None;
			}

			return Some((name.to_owned(), value.to_owned()));
		})
		.collect();

	if variables.is_empty() {
		return Err(CaptureError::Malformed);
	}

	return Ok(variables);
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
	return haystack.windows(needle.len()).position(|window| return window == needle);
}

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
	return haystack.windows(needle.len()).rposition(|window| return window == needle);
}

/// The shell of the user's account: `dscl` on macOS, `getent` elsewhere. Both
/// are asked by name, so a service with an empty `PATH` finds them through the
/// system directories.
fn account_shell() -> Option<PathBuf> {
	let user = command_output("/usr/bin/id", &["-un"])?;
	let user = user.trim();

	let shell = account_record(user)?;

	if shell.is_empty() {
		return None;
	}

	return Some(PathBuf::from(shell));
}

#[cfg(target_os = "macos")]
fn account_record(user: &str) -> Option<String> {
	let record = command_output("/usr/bin/dscl", &[".", "-read", &format!("/Users/{user}"), "UserShell"])?;

	return Some(record.trim().strip_prefix("UserShell:")?.trim().to_owned());
}

#[cfg(not(target_os = "macos"))]
fn account_record(user: &str) -> Option<String> {
	let record = command_output("getent", &["passwd", user])?;

	return Some(record.trim().rsplit(':').next()?.to_owned());
}

fn command_output(program: &str, arguments: &[&str]) -> Option<String> {
	let output = Command::new(program).args(arguments).stdin(Stdio::null()).output().ok()?;

	if !output.status.success() {
		return None;
	}

	return String::from_utf8(output.stdout).ok();
}
