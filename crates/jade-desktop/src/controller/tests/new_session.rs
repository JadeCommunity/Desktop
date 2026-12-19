use std::time::Duration;

use jade_protocol::Agent;
use jade_protocol::AgentIdentifier;
use jade_protocol::AgentState;
use jade_protocol::ModelChoice;
use rune::Runtime;
use tempfile::TempDir;
use tokio::time::sleep;
use tokio::time::timeout;

use super::support::CREATED;
use super::support::Host;
use super::support::RECORDED_INSTALLED;
use super::support::Window;
use super::support::connected;
use crate::host::tests::support::PATIENCE;
use crate::host::tests::support::TestResult;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// A host whose recorded Claude Code is installed, with the models that Claude Code listed.
fn with_models() -> Result<Host, Box<dyn std::error::Error>> {
	let host = Host::recorded()?;
	let installed: Agent = serde_json::from_str(RECORDED_INSTALLED)?;

	host.upsert_agent(Agent { models: fixtures::claude_code().models, ..installed })?;

	return Ok(host);
}

/// Whether the window has the models of the installed agent.
fn has_models(runtime: &Runtime<ShellState>) -> bool {
	return runtime.state.agents.iter().any(|agent| return !agent.models.is_empty());
}

/// Opens the view that starts a session, picks Haiku at a low effort and writes `prompt`.
fn pick_haiku(window: &mut Window, prompt: &str) {
	window.press("new-session");
	window.press("new-session/model-trigger");
	window.press("new-session/agent/claude-code/model/haiku");
	window.press("new-session/effort-trigger");
	window.press("new-session/effort-stop-1");
	window.press_escape();
	window.type_in("composer/field", prompt);
}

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
	window.type_in("composer/field", "List the files");
	window.press("composer/send");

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

/// The scenario "Start with a model", up to the host: it receives the session with the model and the effort that the
/// person picked, then the prompt.
#[tokio::test]
async fn controller_starts_a_session_on_the_model_that_the_person_picks_then_sends_the_prompt() -> TestResult {
	let directory = TempDir::new()?;
	let host = with_models()?;
	let serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window.until("the models of the installed agent", has_models).await?;
	pick_haiku(&mut window, "Reply with ok");
	window.press("composer/send");

	window
		.until("the new session", |runtime| {
			return runtime
				.state
				.open_session()
				.is_some_and(|open| return open.identifier.as_str() == CREATED);
		})
		.await?;

	timeout(PATIENCE, async {
		while serving.prompts() == 0 {
			sleep(Duration::from_millis(10)).await;
		}
	})
	.await?;

	let created: Vec<_> = host
		.creates()
		.into_iter()
		.map(|parameters| return (parameters.agent, parameters.model))
		.collect();

	let haiku = ModelChoice { model: "haiku".to_owned(), effort: Some("low".to_owned()) };

	assert_eq!(created, [(AgentIdentifier::new("claude-code"), Some(haiku))]);
	assert_eq!(serving.prompts(), 1);

	return Ok(());
}

#[tokio::test]
async fn controller_says_why_the_host_did_not_start_a_session_on_a_model_that_the_agent_no_longer_offers() -> TestResult
{
	let directory = TempDir::new()?;
	let host = with_models()?;
	let serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window.until("the models of the installed agent", has_models).await?;
	pick_haiku(&mut window, "Reply with ok");
	host.forget_models("claude-code");
	window.press("composer/send");

	window
		.until("why the session did not start", |runtime| {
			let tree = runtime.accessibility_json().to_string();

			return tree.contains("Not sent: The agent no longer offers this model");
		})
		.await?;

	assert_eq!(serving.prompts(), 0);
	assert!(window.runtime.state.open_session().is_none(), "a session opened");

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
