//! The default plugins are data inside the binary, so a binary that runs alone
//! in an empty folder has them (D-0084).
//!
//! The test copies the `jade` binary alone into a folder, runs `jade serve` from
//! there, and asks the host with `jade status` which plugins it loaded.

use jade::default_plugins::DEFAULT_PLUGINS;
use std::fs;
use support::Sandbox;
use support::text;

mod support;

#[test]
fn default_plugins_load_from_a_binary_moved_alone() {
	let mut sandbox = Sandbox::new();

	let folder = sandbox.directory.path().join("alone");
	fs::create_dir_all(&folder).expect("the folder of the binary");

	let moved = folder.join("jade-moved");
	fs::copy(env!("CARGO_BIN_EXE_jade"), &moved).expect("copying the binary");
	sandbox.executable = moved;
	sandbox.working_directory = Some(folder.clone());

	let _host = sandbox.start_host();
	let output = sandbox.run("status");
	let report = text(&output.stdout);

	assert!(output.status.success(), "{}", text(&output.stderr));
	assert_eq!(fs::read_dir(&folder).expect("the folder").count(), 1, "the folder has other files");

	let loaded = report
		.lines()
		.skip_while(|line| return *line != "Plugins loaded:")
		.skip(1)
		.take_while(|line| return line.starts_with("  "))
		.count();

	assert_eq!(loaded, DEFAULT_PLUGINS.len(), "{report}");
	assert!(report.contains("Plugins not loaded:\n  none\n"), "{report}");
}
