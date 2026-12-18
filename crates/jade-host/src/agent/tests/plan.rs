use super::script::done;
use super::script::ends_turn;
use super::script::print;
use super::script::sets_message;
use super::script::texts_of;
use super::support::Fixture;
use jade_protocol::Update;
use serde_json::Value;
use serde_json::json;

/// The steps of a plan, the first one done, as the agent names them.
fn entries() -> Value {
	return json!([
		{ "identifier": "1", "content": "Write one", "priority": "medium", "status": "completed" },
		{ "identifier": "2", "content": "Write two", "priority": "medium", "status": "pending" },
	]);
}

/// A script whose agent echoes the start line that the driver writes, and
/// shows the plan of [`entries`] in each turn.
fn script() -> Value {
	return json!({
		"start": ["echo"],
		"prompt": [print(&json!({ "type": "plan", "entries": entries() })), done("endTurn")],
	});
}

/// The start lines that the agent echoed in `updates`, as JSON.
fn start_lines(updates: &[Update]) -> Vec<Value> {
	return texts_of(updates, "reply-0")
		.iter()
		.map(|text| return serde_json::from_str(text).expect("the agent echoes JSON"))
		.collect();
}

#[tokio::test]
async fn a_new_session_gives_its_driver_a_plan_with_no_entries() {
	let fixture = Fixture::new(&script());
	let mut client = fixture.client().await;

	client.create("first").await;

	let updates = client.updates_until(|update| return sets_message(update, "reply-0")).await;

	assert_eq!(start_lines(&updates), [json!({ "type": "start", "plan": { "entries": [] } })]);
}

#[tokio::test]
async fn a_session_that_starts_again_gives_its_driver_the_plan_it_showed() {
	let mut fixture = Fixture::new(&script());
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.prompt(&session.identifier, "plan").await.expect("the prompt is sent");
	client.updates_until(ends_turn).await;
	drop(client);

	fixture.restart().await;

	let mut client = fixture.client().await;
	client.subscribe(&session.identifier).await;
	client
		.prompt(&session.identifier, "mark two")
		.await
		.expect("the prompt is sent");

	let updates = client.updates_until(ends_turn).await;

	assert_eq!(start_lines(&updates), [json!({ "type": "start", "plan": { "entries": entries() } })]);
}
