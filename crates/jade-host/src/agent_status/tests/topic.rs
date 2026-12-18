use crate::agent::tests::support::ABSENT_PROGRAM;
use crate::agent::tests::support::Fixture;
use crate::test_support::executable;
use jade_protocol::AgentState;
use jade_protocol::Update;
use serde_json::json;

#[tokio::test]
async fn a_subscription_without_a_sequence_number_starts_with_a_snapshot_of_the_agents() {
	let fixture = Fixture::new(&json!({}));
	fixture.statuses.refresh().await;

	let mut client = fixture.client().await;
	client.subscribe_from("agents", None).await;

	let update = client.next_numbered().await;

	let Update::AgentsSnapshot(snapshot) = update.payload else {
		panic!("a snapshot comes first: {:?}", update.payload);
	};

	let identifiers: Vec<&str> = snapshot.agents.iter().map(|agent| return agent.identifier.as_str()).collect();

	assert_eq!(identifiers, ["scripted", "old", "signed-out", "absent"]);
}

#[tokio::test]
async fn the_sequence_number_of_the_list_is_the_one_a_subscription_continues_from() {
	let fixture = Fixture::new(&json!({}));
	fixture.statuses.refresh().await;

	let mut client = fixture.client().await;
	let list = fixture.statuses.list();

	client.subscribe_from("agents", Some(list.sequence)).await;

	executable(&fixture.bin(), ABSENT_PROGRAM, "exit 0").expect("the program is installed");
	fixture.statuses.refresh().await;

	let update = client.next_numbered().await;

	assert_eq!(update.sequence, list.sequence + 1);
	assert!(matches!(update.payload, Update::Agent(agent) if agent.state == AgentState::Installed));
}

#[tokio::test]
async fn a_refresh_that_changes_nothing_publishes_nothing() {
	let fixture = Fixture::new(&json!({}));
	let first = fixture.statuses.refresh().await;
	let second = fixture.statuses.refresh().await;

	assert_eq!(first, second);
}

#[tokio::test]
async fn the_first_detection_publishes_one_update_for_each_agent() {
	let fixture = Fixture::new(&json!({}));
	let list = fixture.statuses.refresh().await;

	assert_eq!(list.sequence, 4);
}
