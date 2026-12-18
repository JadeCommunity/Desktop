use super::script::done;
use super::script::ends_turn;
use super::script::error_of;
use super::script::print;
use super::script::text;
use super::script::texts_of;
use super::support::AGENT;
use super::support::Fixture;
use crate::test_support::background_process;
use crate::test_support::wait_until_gone;
use jade_protocol::error_code;
use serde_json::json;

#[tokio::test]
async fn a_plugin_that_fails_ends_the_agents_of_its_sessions_and_the_host_keeps_running() {
	let script = json!({
		"start": [json!({ "processFile": "agent.process" })],
		"prompt": [print(&json!({ "type": "trap" }))],
	});

	let fixture = Fixture::new(&script);
	let mut first_client = fixture.client().await;
	let mut second_client = fixture.client().await;
	let first = first_client.create("first").await;
	second_client.create("second").await;

	let first_agent = background_process(&fixture.folder("first").join("agent.process"));
	let second_agent = background_process(&fixture.folder("second").join("agent.process"));

	first_client
		.prompt(&first.identifier, "Trap")
		.await
		.expect("the prompt is sent");

	let first_updates = first_client.updates_until(|update| return error_of(update).is_some()).await;
	let first_error = first_updates
		.last()
		.and_then(error_of)
		.expect("the first session shows an error");

	let second_updates = second_client.updates_until(|update| return error_of(update).is_some()).await;
	let second_error = second_updates
		.last()
		.and_then(error_of)
		.expect("the second session shows an error");

	assert!(first_error.message.contains("the plugin scripted failed"), "{}", first_error.message);
	assert!(second_error.message.contains("lost the state of this session"), "{}", second_error.message);

	wait_until_gone(first_agent).await;
	wait_until_gone(second_agent).await;

	let mut client = fixture.client().await;
	let third = client.create("first").await;

	client
		.prompt(&third.identifier, "Again")
		.await
		.expect("the host still runs sessions");
}

#[tokio::test]
async fn an_agent_that_writes_lines_after_a_failure_reaches_no_plugin() {
	let script = json!({ "prompt": [print(&json!({ "type": "trap" })), text("late"), done("turnEnded")] });
	let fixture = Fixture::new(&script);
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.prompt(&session.identifier, "Trap").await.expect("the prompt is sent");

	let updates = client.updates_until(ends_turn).await;

	assert_eq!(texts_of(&updates, "reply-0"), Vec::<String>::new());
	assert!(updates.iter().any(|update| return error_of(update).is_some()));
}

#[tokio::test]
async fn a_session_of_an_unknown_project_is_refused() {
	let fixture = Fixture::new(&json!({}));
	let mut client = fixture.client().await;

	let error = client
		.call("session/create", &json!({ "project": "elsewhere", "agent": AGENT }))
		.await
		.expect_err("no project has the identifier");

	assert_eq!(error.code, error_code::PROJECT_NOT_FOUND);
}

#[tokio::test]
async fn a_session_of_an_unknown_agent_is_refused() {
	let fixture = Fixture::new(&json!({}));
	let mut client = fixture.client().await;

	let error = client
		.call("session/create", &json!({ "project": "first", "agent": "nobody" }))
		.await
		.expect_err("no plugin declares the agent");

	assert_eq!(error.code, error_code::AGENT_NOT_FOUND);
}

#[tokio::test]
async fn a_session_in_a_folder_that_is_gone_is_refused() {
	let fixture = Fixture::new(&json!({}));
	let mut client = fixture.client().await;

	std::fs::remove_dir(fixture.folder("second")).expect("the folder is removed");

	let error = client
		.call("session/create", &json!({ "project": "second", "agent": AGENT }))
		.await
		.expect_err("the folder is gone");

	assert_eq!(error.code, error_code::PROJECT_FOLDER_MISSING);
}

#[tokio::test]
async fn a_prompt_to_an_unknown_session_fails() {
	let fixture = Fixture::new(&json!({}));
	let mut client = fixture.client().await;

	let error = client
		.prompt(&jade_protocol::SessionIdentifier::new("nobody"), "Hi")
		.await
		.expect_err("no session has the identifier");

	assert_eq!(error.code, error_code::SESSION_NOT_FOUND);
}
