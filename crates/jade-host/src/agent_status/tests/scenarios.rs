use crate::agent::tests::script::error_of;
use crate::agent::tests::script::print;
use crate::agent::tests::support::ABSENT_PROGRAM;
use crate::agent::tests::support::Client;
use crate::agent::tests::support::Fixture;
use crate::test_support::executable;
use jade_protocol::Agent;
use jade_protocol::AgentListResult;
use jade_protocol::AgentState;
use jade_protocol::ErrorObject;
use jade_protocol::StopReason;
use jade_protocol::Update;
use jade_protocol::error_code;
use serde_json::Value;
use serde_json::json;

const SIGN_IN_HINT: &str = "Sign in with `scripted login`.";

/// A fixture whose agents were detected, as they are when the host starts.
async fn detected(script: &Value) -> Fixture {
	let fixture = Fixture::new(script);

	fixture.statuses.refresh().await;

	return fixture;
}

/// The agent `identifier` of the list that `agent/list` returns.
async fn listed(client: &mut Client, identifier: &str) -> Agent {
	let list: AgentListResult = client.call_ok("agent/list", &json!({})).await;

	return list
		.agents
		.into_iter()
		.find(|agent| return agent.identifier.as_str() == identifier)
		.unwrap_or_else(|| panic!("the list has the agent {identifier}"));
}

/// Whether `update` says that the agent `identifier` is in `state`.
fn is_agent_in(update: &Update, identifier: &str, state: &AgentState) -> bool {
	return matches!(update, Update::Agent(agent) if agent.identifier.as_str() == identifier && agent.state == *state);
}

#[tokio::test]
async fn an_agent_that_is_installed_and_signed_in_shows_as_ready_with_its_version() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let agent = listed(&mut client, "scripted").await;

	assert_eq!(agent.state, AgentState::Installed);
	assert_eq!(agent.version.as_deref(), Some("1.0.0"));
	assert_eq!(agent.hint, None);
	assert_eq!(agent.searched_path, Vec::<String>::new());
}

#[tokio::test]
async fn an_agent_has_the_name_and_the_plugin_that_declare_it() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let agent = listed(&mut client, "scripted").await;

	assert_eq!(agent.name, "Scripted agent");
	assert_eq!(agent.plugin.as_str(), "scripted");
}

#[tokio::test]
async fn an_agent_whose_program_is_not_on_the_path_shows_as_missing_with_its_install_hint_and_the_path() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let agent = listed(&mut client, "absent").await;

	let searched: Vec<String> = fixture
		.search_path()
		.iter()
		.map(|folder| return folder.display().to_string())
		.collect();

	assert_eq!(agent.state, AgentState::Missing);
	assert_eq!(agent.version, None);
	assert_eq!(agent.hint.as_deref(), Some("Install the absent agent with `install-absent`."));
	assert_eq!(agent.searched_path, searched);
	assert!(searched.contains(&fixture.bin().display().to_string()));
}

#[tokio::test]
async fn an_agent_that_its_plugin_finds_signed_out_shows_as_needing_a_sign_in_with_the_hint() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let agent = listed(&mut client, "signed-out").await;

	assert_eq!(agent.state, AgentState::SignInRequired);
	assert_eq!(agent.version.as_deref(), Some("1.0.0"));
	assert_eq!(agent.hint.as_deref(), Some(SIGN_IN_HINT));
}

#[tokio::test]
async fn an_agent_that_answers_a_new_session_with_an_authentication_error_shows_as_needing_a_sign_in() {
	let script = json!({ "start": [print(&json!({ "type": "signIn", "hint": SIGN_IN_HINT }))] });
	let fixture = detected(&script).await;
	let mut client = fixture.client().await;

	assert_eq!(listed(&mut client, "scripted").await.state, AgentState::Installed);

	client.subscribe_from("agents", None).await;
	client.create("first").await;

	client
		.updates_until(|update| return is_agent_in(update, "scripted", &AgentState::SignInRequired))
		.await;

	let agent = listed(&mut client, "scripted").await;

	assert_eq!(agent.state, AgentState::SignInRequired);
	assert_eq!(agent.hint.as_deref(), Some(SIGN_IN_HINT));
	assert_eq!(agent.version.as_deref(), Some("1.0.0"));
}

#[tokio::test]
async fn a_session_that_needs_a_sign_in_ends_the_turn_as_refused_and_shows_the_hint_as_its_error() {
	let script = json!({ "prompt": [print(&json!({ "type": "signIn", "hint": SIGN_IN_HINT }))] });
	let fixture = detected(&script).await;
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.prompt(&session.identifier, "Hello").await.expect("the prompt is sent");

	let updates = client.updates_until(|update| return error_of(update).is_some()).await;

	let error = updates.last().and_then(error_of).expect("the session shows an error");
	let refused = updates.iter().any(|update| {
		return matches!(update, Update::SessionTurn(turn) if turn.stop_reason == Some(StopReason::Refused));
	});

	assert_eq!(error.message, SIGN_IN_HINT);
	assert!(refused, "the turn ended as refused: {updates:?}");
}

#[tokio::test]
async fn an_agent_that_its_plugin_does_not_support_shows_as_needing_an_update_with_the_hint() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let agent = listed(&mut client, "old").await;

	assert_eq!(agent.state, AgentState::VersionUnsupported);
	assert_eq!(agent.version.as_deref(), Some("0.1.0"));
	assert_eq!(agent.hint.as_deref(), Some("Update the agent to 1.0.0 or later."));
}

#[tokio::test]
async fn creating_a_session_with_an_agent_that_its_plugin_does_not_support_fails_with_the_hint() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let error = refused_creation(&mut client, "old").await;

	assert_eq!(error.data.as_ref().and_then(|data| return data["state"].as_str()), Some("versionUnsupported"));
	assert_eq!(
		error.data.as_ref().and_then(|data| return data["hint"].as_str()),
		Some("Update the agent to 1.0.0 or later.")
	);
}

#[tokio::test]
async fn creating_a_session_with_an_agent_whose_program_is_missing_fails_with_the_install_hint() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let error = refused_creation(&mut client, "absent").await;

	assert_eq!(error.data.as_ref().and_then(|data| return data["state"].as_str()), Some("missing"));
}

#[tokio::test]
async fn an_agent_that_the_person_installs_shows_as_installed_after_a_refresh_without_a_restart() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	assert_eq!(listed(&mut client, "absent").await.state, AgentState::Missing);

	client.subscribe_from("agents", None).await;

	executable(&fixture.bin(), ABSENT_PROGRAM, "exit 0").expect("the program is installed");

	let list: AgentListResult = client.call_ok("agent/refresh", &json!({})).await;

	let absent = list
		.agents
		.iter()
		.find(|agent| return agent.identifier.as_str() == "absent")
		.expect("the list has the agent");

	assert_eq!(absent.state, AgentState::Installed);
	assert_eq!(absent.hint, None);
	assert_eq!(absent.searched_path, Vec::<String>::new());
	assert_eq!(listed(&mut client, "absent").await.state, AgentState::Installed);

	client
		.updates_until(|update| return is_agent_in(update, "absent", &AgentState::Installed))
		.await;
}

#[tokio::test]
async fn a_refresh_forgets_what_a_session_taught_the_host_about_the_sign_in() {
	let script = json!({ "start": [print(&json!({ "type": "signIn", "hint": SIGN_IN_HINT }))] });
	let fixture = detected(&script).await;
	let mut client = fixture.client().await;

	client.subscribe_from("agents", None).await;
	client.create("first").await;
	client
		.updates_until(|update| return is_agent_in(update, "scripted", &AgentState::SignInRequired))
		.await;

	let list: AgentListResult = client.call_ok("agent/refresh", &json!({})).await;

	let scripted = list
		.agents
		.iter()
		.find(|agent| return agent.identifier.as_str() == "scripted")
		.expect("the list has the agent");

	assert_eq!(scripted.state, AgentState::Installed);
	assert_eq!(scripted.hint, None);
}

#[tokio::test]
async fn a_refresh_keeps_the_sign_in_state_that_the_plugin_reports() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let list: AgentListResult = client.call_ok("agent/refresh", &json!({})).await;

	let signed_out = list
		.agents
		.iter()
		.find(|agent| return agent.identifier.as_str() == "signed-out")
		.expect("the list has the agent");

	assert_eq!(signed_out.state, AgentState::SignInRequired);
	assert_eq!(signed_out.hint.as_deref(), Some(SIGN_IN_HINT));
}

#[tokio::test]
async fn the_agents_list_in_the_order_that_the_plugin_declares_them() {
	let fixture = detected(&json!({})).await;
	let mut client = fixture.client().await;

	let list: AgentListResult = client.call_ok("agent/list", &json!({})).await;
	let identifiers: Vec<&str> = list.agents.iter().map(|agent| return agent.identifier.as_str()).collect();

	assert_eq!(identifiers, ["scripted", "old", "signed-out", "absent"]);
}

/// Creates a session with the agent `agent` in the first project, and returns
/// the error that says the agent is not ready.
async fn refused_creation(client: &mut Client, agent: &str) -> ErrorObject {
	let error = client
		.call("session/create", &json!({ "project": "first", "agent": agent }))
		.await
		.expect_err("the agent cannot start a session");

	assert_eq!(error.code, error_code::AGENT_NOT_READY);
	assert_eq!(error.data.as_ref().and_then(|data| return data["agent"].as_str()), Some(agent));

	return error;
}
