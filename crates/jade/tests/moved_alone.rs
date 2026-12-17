//! The default plugins are data inside the binary, so a binary that runs alone
//! in an empty folder has them (D-0084).
//!
//! `jade serve` does not exist yet (T-0045), so the test moves the test
//! executable, which links the same library, and runs it there.

use jade::default_plugins::DEFAULT_PLUGINS;
use jade_host::configuration::EnvironmentChanges;
use jade_host::environment::CaptureOptions;
use jade_host::environment::HostEnvironment;
use jade_host::plugin::PluginHost;
use jade_host::plugin::PluginLimits;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::thread;
use std::time::Duration;
use std::time::Instant;

const MOVED: &str = "JADE_TEST_MOVED_ALONE";
const TEST_NAME: &str = "default_plugins_load_from_a_binary_moved_alone";
const LIMIT: Duration = Duration::from_secs(120);

#[test]
fn default_plugins_load_from_a_binary_moved_alone() {
	if env::var_os(MOVED).is_some() {
		check_inside_the_moved_executable();

		return;
	}

	let folder = tempfile::tempdir().expect("a temporary folder");
	let moved = folder.path().join("jade-moved");
	fs::copy(env::current_exe().expect("the path of the executable"), &moved).expect("copying the executable");

	let mut child = Command::new(&moved)
		.args(["--exact", TEST_NAME, "--test-threads=1"])
		.env(MOVED, "1")
		.current_dir(folder.path())
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.expect("running the moved executable");

	let deadline = Instant::now() + LIMIT;

	let status = loop {
		if let Some(status) = child.try_wait().expect("the child can be waited for") {
			break status;
		}

		if Instant::now() > deadline {
			child.kill().expect("stopping the child");

			panic!("the moved executable took longer than {LIMIT:?}");
		}

		thread::sleep(Duration::from_millis(50));
	};

	let output = child.wait_with_output().expect("the output of the child");

	assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "the moved executable ran no test");

	assert!(
		status.success(),
		"{}\n{}",
		String::from_utf8_lossy(&output.stdout),
		String::from_utf8_lossy(&output.stderr)
	);
}

/// Runs in the copy: the executable is alone in its folder, and the plugins load.
fn check_inside_the_moved_executable() {
	let executable = env::current_exe()
		.and_then(|path| return path.canonicalize())
		.expect("the executable");

	let folder = env::current_dir()
		.and_then(|path| return path.canonicalize())
		.expect("the current folder");

	assert_eq!(executable.parent(), Some(folder.as_path()), "the executable did not move");
	assert_eq!(fs::read_dir(&folder).expect("the folder").count(), 1, "the folder has other files");

	let options = CaptureOptions { shell: Some(PathBuf::from("/nonexistent/shell")), ..CaptureOptions::default() };
	let environment = HostEnvironment::capture_with(&options, &EnvironmentChanges::default(), BTreeMap::new());

	let host = PluginHost::load_with_defaults(DEFAULT_PLUGINS, None, PluginLimits::default(), environment)
		.expect("the plugin host loads");

	assert!(host.failures().is_empty(), "{:?}", host.failures());
	assert_eq!(host.plugins().count(), DEFAULT_PLUGINS.len());
}
