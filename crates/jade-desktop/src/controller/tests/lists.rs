use jade_protocol::Session;
use rune::ElementInfo;
use rune::Runtime;
use tempfile::TempDir;

use super::support::Host;
use super::support::RECORDED_WORKING;
use super::support::Window;
use crate::host::tests::support::TestResult;
use crate::shell::ShellState;

fn drawn(runtime: &Runtime<ShellState>, key: &str) -> bool {
	return runtime
		.elements()
		.iter()
		.any(|element: &ElementInfo| return element.key.as_deref() == Some(key) && !element.exiting);
}

#[tokio::test]
async fn controller_fills_the_rows_from_the_lists_of_the_host() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(ShellState::default(), directory.path());

	window
		.until("the row of the recorded session", |runtime| return drawn(runtime, "session/session-1"))
		.await?;

	let tree = window.runtime.accessibility_json().to_string();

	assert!(tree.contains("List the files, jade, Local"), "the row does not name its project");
	assert_eq!(window.runtime.state.agents.len(), 2);

	return Ok(());
}

#[tokio::test]
async fn controller_moves_a_row_to_working_when_the_index_says_a_turn_runs() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(ShellState::default(), directory.path());

	window
		.until("the row of the recorded session", |runtime| return drawn(runtime, "session/session-1"))
		.await?;

	let working: Session = serde_json::from_str(RECORDED_WORKING)?;

	host.upsert_session(working)?;

	window
		.until("the spinner of the working session", |runtime| return drawn(runtime, "session/session-1/spinner"))
		.await?;

	assert!(drawn(&window.runtime, "group/working"));

	return Ok(());
}
