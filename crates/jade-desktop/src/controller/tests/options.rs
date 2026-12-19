use jade_protocol::Agent;
use jade_protocol::AgentState;
use tempfile::TempDir;

use super::support::Host;
use super::support::RECORDED_INSTALLED;
use super::support::Window;
use super::support::connected;
use crate::host::tests::support::TestResult;

/// The scenario "Config option": the person picks the other model, and the session shows it once the host sends the
/// new options.
#[tokio::test]
async fn controller_changes_the_model_of_a_session_and_shows_the_one_the_host_sends_back() -> TestResult {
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
	window.type_in("composer/field", "List the files");
	window.press("composer/send");
	window
		.until("the model of the new session", |runtime| return runtime.find("option/model-trigger").is_some())
		.await?;

	window.press("option/model-trigger");
	window.runtime.click_by_role("option", "Claude Opus 5.5");

	window
		.until("the new model", |runtime| {
			let tree = runtime.accessibility_json().to_string();

			return tree.contains("Claude Opus 5.5") && !tree.contains("Claude Sonnet 5.5");
		})
		.await?;

	return Ok(());
}
