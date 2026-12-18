use jade_protocol::Agent;
use jade_protocol::AgentState;
use tempfile::TempDir;

use super::support::CREATED;
use super::support::Host;
use super::support::RECORDED_INSTALLED;
use super::support::Window;
use super::support::connected;
use crate::host::tests::support::TestResult;

#[tokio::test]
async fn controller_starts_a_session_in_a_project_and_follows_it() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let installed: Agent = serde_json::from_str(RECORDED_INSTALLED)?;

	host.upsert_agent(installed)?;

	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window
		.until("the installed agent", |runtime| {
			return runtime
				.state
				.agents
				.iter()
				.any(|agent| return agent.state == AgentState::Installed);
		})
		.await?;

	window.press("new-session");
	window.press("new-session/start");

	window
		.until("the state of the new session", |runtime| {
			return runtime
				.state
				.open_session()
				.is_some_and(|open| return open.identifier.as_str() == CREATED && open.reading.state.is_some());
		})
		.await?;

	assert!(window.runtime.find(&["session/", CREATED].concat()).is_some(), "the new session has no row");
	assert!(window.runtime.find("session/loading").is_none());

	return Ok(());
}

#[tokio::test]
async fn controller_adds_the_folder_that_the_person_picks_as_a_project() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::default();
	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window.press("add-folder");
	window.runtime.resolve_file_dialog(Some("/work/rune".into()))?;

	window
		.until("the project, chosen", |runtime| return runtime.find("new-session/project/rune").is_some())
		.await?;

	let tree = window.runtime.accessibility_json().to_string();

	assert!(tree.contains("/work/rune"));

	return Ok(());
}
