//! `jade serve`, `jade status` and `jade stop`, run as the real binary on a
//! state directory of their own.

use jade_host::state::HostLock;
use std::fs;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Read;
use std::os::unix::net::UnixListener;
use std::process::Command;
use std::process::ExitStatus;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use support::LIMIT;
use support::RunningHost;
use support::Sandbox;
use support::text;

mod support;

fn send_terminate_signal(host: &RunningHost) {
	let status = Command::new("kill")
		.arg("-TERM")
		.arg(host.child.id().to_string())
		.status()
		.expect("kill runs");

	assert!(status.success(), "kill failed");
}

fn wait_for_exit(host: &mut RunningHost) -> ExitStatus {
	let deadline = Instant::now() + LIMIT;

	loop {
		if let Some(status) = host.child.try_wait().expect("the host can be waited for") {
			return status;
		}

		assert!(Instant::now() < deadline, "the host did not exit within {LIMIT:?}");
		thread::sleep(Duration::from_millis(50));
	}
}

#[test]
fn command_line_second_host_on_the_same_state_directory() {
	let sandbox = Sandbox::new();
	let _host = sandbox.start_host();

	let output = sandbox.run("serve");

	assert!(!output.status.success(), "the second host ran");

	let message = text(&output.stderr);

	assert!(message.contains("already running"), "{message}");
	assert!(message.contains(&sandbox.socket().display().to_string()), "{message}");
}

#[test]
fn command_line_hosts_started_together_leave_exactly_one_running() {
	const ROUNDS: usize = 5;

	for _ in 0..ROUNDS {
		let sandbox = Sandbox::new();

		let mut hosts: Vec<RunningHost> = (0..2)
			.map(|_| return RunningHost { child: sandbox.command("serve").spawn().expect("jade serve starts") })
			.collect();

		// The loser exits at once, and the winner serves until it gets a signal.
		let deadline = Instant::now() + LIMIT;

		let loser = loop {
			let exited = hosts.iter_mut().position(|host| {
				return host.child.try_wait().expect("the host can be waited for").is_some();
			});

			if let Some(index) = exited {
				break hosts.remove(index);
			}

			assert!(Instant::now() < deadline, "no host exited within {LIMIT:?}");
			thread::sleep(Duration::from_millis(20));
		};

		let mut loser = loser;
		let status = loser.child.wait().expect("the host can be waited for");
		let mut stderr = Vec::new();

		loser
			.child
			.stderr
			.take()
			.expect("the standard error is piped")
			.read_to_end(&mut stderr)
			.expect("the standard error of the host");

		let message = text(&stderr);

		assert!(!status.success(), "a host exited without an error: {message}");
		assert!(message.contains("already running"), "{message}");

		let [mut winner] = <[RunningHost; 1]>::try_from(hosts).unwrap_or_else(|_| panic!("one host is left"));

		let status = sandbox.run("status");

		assert!(status.status.success(), "{}", text(&status.stderr));
		assert!(winner.child.try_wait().expect("the host can be waited for").is_none(), "the winner ended");
		assert!(sandbox.socket().exists(), "the winner has no socket");
	}
}

#[test]
fn command_line_socket_left_behind() {
	let sandbox = Sandbox::new();

	fs::create_dir_all(sandbox.state()).expect("the state directory");
	drop(UnixListener::bind(sandbox.socket()).expect("a socket file"));
	assert!(sandbox.socket().exists(), "the socket file was not left behind");

	let _host = sandbox.start_host();
	let output = sandbox.run("status");

	assert!(output.status.success(), "{}", text(&output.stderr));
}

#[test]
fn command_line_status_of_a_running_host() {
	let sandbox = Sandbox::new();
	let _host = sandbox.start_host();

	let output = sandbox.run("status");
	let report = text(&output.stdout);

	assert!(output.status.success(), "{}", text(&output.stderr));
	assert!(report.contains(concat!("Version: ", env!("CARGO_PKG_VERSION"))), "{report}");
	assert!(report.contains(&format!("State directory: {}", sandbox.state().display())), "{report}");
	assert!(report.contains(&format!("Socket: {}", sandbox.socket().display())), "{report}");
	assert!(report.contains("Environment:"), "{report}");
	assert!(report.contains("  claude-code 0.1.0"), "{report}");
}

/// A debug host compiles the default plugins before it listens. Without
/// optimized wasmtime and Cranelift in the dev profile, it took 13 seconds
/// (T-0052). It takes about one second now, so this limit leaves room for a
/// slow CI runner and fails when the optimization is lost.
///
/// Other builds on the machine slow one start down for reasons that are not
/// the host's, so the test passes when any of a few starts is quick. Losing the
/// optimization makes every start slow, so it still fails then.
#[test]
fn command_line_host_with_the_default_plugins_answers_status_quickly() {
	const START_LIMIT: Duration = Duration::from_secs(10);
	const ATTEMPTS: usize = 3;

	let mut elapsed_times = Vec::with_capacity(ATTEMPTS);

	for _ in 0..ATTEMPTS {
		let sandbox = Sandbox::new();
		let started = Instant::now();
		let _host = sandbox.start_host();
		let elapsed = started.elapsed();

		if elapsed < START_LIMIT {
			return;
		}

		elapsed_times.push(elapsed);
	}

	panic!("the host answered status after {elapsed_times:?} in {ATTEMPTS} starts, the limit is {START_LIMIT:?}");
}

#[test]
fn command_line_status_waits_for_a_host_that_is_starting() {
	let sandbox = Sandbox::new();
	let lock = HostLock::acquire(&sandbox.state()).expect("the lock of the state directory");

	let mut command = sandbox.command("status");
	let mut child = command.spawn().expect("jade status starts");
	let mut stderr = BufReader::new(child.stderr.take().expect("the standard error is piped"));
	let mut line = String::new();

	stderr.read_line(&mut line).expect("the first line of the standard error");

	assert!(line.contains("is starting"), "status did not say that it waits for the host: {line:?}");
	assert!(child.try_wait().expect("status can be waited for").is_none(), "status ended while the host started");

	// The host ends without a socket. Status stops waiting and says that no host runs.
	drop(lock);

	let deadline = Instant::now() + LIMIT;

	let status = loop {
		if let Some(status) = child.try_wait().expect("status can be waited for") {
			break status;
		}

		if Instant::now() > deadline {
			child.kill().expect("stopping status");
			panic!("status kept waiting within {LIMIT:?} after the lock was released");
		}

		thread::sleep(Duration::from_millis(20));
	};

	let mut rest = String::new();

	stderr.read_to_string(&mut rest).expect("the rest of the standard error");

	assert!(!status.success(), "status succeeded without a host");
	assert!(rest.contains("no host runs"), "{rest}");
}

#[test]
fn command_line_status_without_a_host() {
	let sandbox = Sandbox::new();

	let output = sandbox.run("status");

	assert!(!output.status.success(), "status succeeded without a host");
	assert!(text(&output.stderr).contains("no host runs"), "{}", text(&output.stderr));
}

#[test]
fn command_line_status_with_a_socket_nobody_listens_on() {
	let sandbox = Sandbox::new();

	fs::create_dir_all(sandbox.state()).expect("the state directory");
	drop(UnixListener::bind(sandbox.socket()).expect("a socket file"));

	let output = sandbox.run("status");

	assert!(!output.status.success(), "status succeeded without a host");
	assert!(text(&output.stderr).contains("no host runs"), "{}", text(&output.stderr));
}

#[test]
fn command_line_signal_ends_the_host_and_removes_the_socket() {
	let sandbox = Sandbox::new();
	let mut host = sandbox.start_host();

	assert!(sandbox.socket().exists());

	send_terminate_signal(&host);

	assert!(wait_for_exit(&mut host).success(), "the host exited with an error");
	assert!(!sandbox.socket().exists(), "the socket file is still there");
}

#[test]
fn command_line_stop_without_a_host() {
	let sandbox = Sandbox::new();

	let output = sandbox.run("stop");

	assert_eq!(output.status.code(), Some(1), "{}", text(&output.stderr));
	assert!(text(&output.stderr).contains("no host runs"), "{}", text(&output.stderr));
}

#[test]
fn command_line_stop_ends_the_host() {
	let sandbox = Sandbox::new();
	let mut host = sandbox.start_host();

	let output = sandbox.run("stop");

	assert!(output.status.success(), "{}", text(&output.stderr));
	assert!(wait_for_exit(&mut host).success(), "the host exited with an error");
	assert!(!sandbox.socket().exists(), "the socket file is still there");
	assert!(!HostLock::is_held(&sandbox.state()).expect("the lock file can be read"), "the lock is still held");
}

#[test]
fn command_line_configuration_that_is_not_valid_stops_the_host() {
	let sandbox = Sandbox::new();
	let configuration = sandbox.directory.path().join("configuration/jade");

	fs::create_dir_all(&configuration).expect("the configuration folder");
	fs::write(configuration.join("config.toml"), "unknown_key = 1\n").expect("the configuration file");

	let output = sandbox.run("serve");

	assert!(!output.status.success(), "the host ran with a configuration that is not valid");
	assert!(text(&output.stderr).contains("configuration"), "{}", text(&output.stderr));
	assert!(!sandbox.socket().exists());
}
