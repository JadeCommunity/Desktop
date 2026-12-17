use super::support::environment;
use crate::plugin::ProgramAccess;
use crate::plugin::bindings::jade::host::programs::Failure;
use crate::plugin::bindings::jade::host::programs::Host;
use crate::plugin::bindings::jade::host::programs::Limits;
use std::sync::Arc;
use std::time::Duration;
use std::time::Instant;

fn access() -> ProgramAccess {
	return ProgramAccess::new(
		["echo", "sh", "sleep", "yes", "false", "jade-no-such-program"],
		Arc::new(environment()),
	);
}

fn limits(timeout_milliseconds: u32, output_bytes: u32) -> Limits {
	return Limits { timeout_milliseconds, output_bytes };
}

fn arguments(values: &[&str]) -> Vec<String> {
	return values.iter().map(|value| return (*value).to_owned()).collect();
}

#[test]
fn find_returns_the_absolute_path_of_a_named_program() {
	let path = access().find("echo".to_owned()).expect("echo is on the PATH");

	assert!(path.starts_with('/') && path.ends_with("/echo"), "{path}");
}

#[test]
fn find_returns_nothing_for_a_program_the_manifest_does_not_name() {
	assert_eq!(access().find("ls".to_owned()), None);
}

#[test]
fn find_returns_nothing_for_a_path() {
	assert_eq!(access().find("/bin/echo".to_owned()), None);
}

#[test]
fn run_returns_what_the_program_printed() {
	let output = access()
		.run("echo".to_owned(), arguments(&["hello"]), limits(5000, 1024))
		.expect("echo runs");

	assert_eq!((output.exit_code, output.standard_output.as_str()), (0, "hello\n"));
}

#[test]
fn run_reports_a_non_zero_exit_code_as_output() {
	let output = access()
		.run("false".to_owned(), Vec::new(), limits(5000, 1024))
		.expect("false runs");

	assert_eq!(output.exit_code, 1);
}

#[test]
fn run_refuses_a_program_the_manifest_does_not_name() {
	let result = access().run("ls".to_owned(), Vec::new(), limits(5000, 1024));

	assert!(matches!(result, Err(Failure::NotDeclared)));
}

#[test]
fn run_reports_a_named_program_that_is_not_on_the_path() {
	let result = access().run("jade-no-such-program".to_owned(), Vec::new(), limits(5000, 1024));

	assert!(matches!(result, Err(Failure::NotFound)));
}

#[test]
fn run_stops_a_program_at_its_timeout() {
	let start = Instant::now();
	let result = access().run("sleep".to_owned(), arguments(&["30"]), limits(100, 1024));

	assert!(matches!(result, Err(Failure::TimedOut)));
	assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn run_stops_a_program_at_its_output_limit() {
	let start = Instant::now();
	let result = access().run("yes".to_owned(), Vec::new(), limits(10_000, 64));

	assert!(matches!(result, Err(Failure::OutputTooLarge)));
	assert!(start.elapsed() < Duration::from_secs(10));
}

#[test]
fn run_returns_at_the_timeout_when_a_background_process_keeps_the_output_open() {
	let start = Instant::now();
	let result = access().run("sh".to_owned(), arguments(&["-c", "sleep 5 & echo started"]), limits(500, 1024));

	assert!(matches!(result, Err(Failure::TimedOut)));
	assert!(start.elapsed() < Duration::from_secs(3), "{:?}", start.elapsed());
}

#[test]
fn run_returns_the_output_of_a_program_that_leaves_nothing_behind() {
	let output = access()
		.run("sh".to_owned(), arguments(&["-c", "echo started"]), limits(5000, 1024))
		.expect("sh runs");

	assert_eq!(output.standard_output, "started\n");
}
