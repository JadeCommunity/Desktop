use std::time::Duration;

use jade_protocol::Agent;
use jade_protocol::AgentState;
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
use crate::shell::Delivery;
use crate::shell::ShellState;

/// The composer of the open session, if it holds a draft.
fn delivery(state: &ShellState) -> Option<&Delivery> {
	let open = state.open_session()?;

	return state.composers.get(&open.identifier).map(|composer| return &composer.delivery);
}

/// The scenario "Prompt when the host restarts" (D-0081): a prompt that a host took and never answered, before a new
/// run of the host serves, shows as not sent with its text, and goes to no host by itself.
///
/// The new run holds the snapshot of the session back until the refusal of the prompt has reached the window, as a run
/// that is slow to send it does. The session shows no composer until its snapshot comes.
#[tokio::test]
async fn controller_keeps_a_prompt_that_the_host_lost_in_its_restart_as_not_sent() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let installed: Agent = serde_json::from_str(RECORDED_INSTALLED)?;

	host.upsert_agent(installed)?;
	host.hold_snapshots();

	let first = host.serve(directory.path())?;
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
	window.press_return();

	window
		.until("the prompt on its way", |runtime| return delivery(&runtime.state) == Some(&Delivery::Sending))
		.await?;

	timeout(PATIENCE, async {
		while first.prompts() == 0 {
			sleep(Duration::from_millis(10)).await;
		}
	})
	.await?;

	first.stop().await;

	let second = host.serve(directory.path())?;

	window
		.until("the prompt marked as not sent", |runtime| {
			return matches!(delivery(&runtime.state), Some(Delivery::NotSent(_)));
		})
		.await?;

	host.release_snapshots();

	window
		.until("the composer saying the prompt was not sent", |runtime| {
			return runtime
				.accessibility_json()
				.to_string()
				.contains("Not sent: The host restarted");
		})
		.await?;

	let draft = window
		.runtime
		.state
		.open_session()
		.map(|open| open.identifier.clone())
		.and_then(|session| {
			return window
				.runtime
				.state
				.composers
				.get(&session)
				.map(|composer| return composer.draft.text.clone());
		});

	assert_eq!(draft.as_deref(), Some("List the files"));

	// Long enough for a client that sent the prompt again by itself to reach the new run.
	sleep(Duration::from_millis(300)).await;

	assert_eq!(second.prompts(), 0, "the prompt reached the new run of the host by itself");
	assert_eq!(window.runtime.state.open_session().map(|open| open.identifier.as_str()), Some(CREATED));

	return Ok(());
}
