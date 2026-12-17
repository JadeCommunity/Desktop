use super::support::BACKOFF;
use super::support::Count;
use super::support::Harness;
use super::support::TestHost;
use super::support::TestResult;
use super::support::barrier;
use super::support::next_update;
use super::support::removed;
use super::support::removed_update;
use super::support::wait_for_state;
use super::support::wait_until_connected;
use super::support::wait_until_reconnecting;
use super::support::within;
use crate::Client;
use crate::ConnectionState;
use jade_protocol::Topic;
use serde_json::json;
use std::time::Duration;
use tokio::time::sleep;

#[tokio::test]
async fn connection_resumes_both_subscriptions_from_the_last_sequence_after_a_drop() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::new(1024);
	host.serve(&harness.state_directory)?;

	let proxy = harness.proxy()?;
	let client = Client::start(harness.through_proxy());

	let mut index = client.subscribe(Topic::Index);
	let mut agents = client.subscribe(Topic::Agents);
	barrier(&client).await?;

	host.index.publish(removed("first"));
	host.index.publish(removed("second"));
	host.agents.publish(removed("only"));

	assert_eq!(next_update(&mut index).await?.sequence, 1);
	assert_eq!(next_update(&mut index).await?.sequence, 2);
	assert_eq!(next_update(&mut agents).await?.sequence, 1);

	// The host keeps running, and the client cannot come back until the
	// updates it will miss are published.
	proxy.refuse_new_connections(true);
	proxy.sever();
	wait_until_reconnecting(&client).await?;

	host.index.publish(removed("third"));
	host.agents.publish(removed("later"));
	proxy.refuse_new_connections(false);

	let third = next_update(&mut index).await?;
	assert_eq!((third.topic, third.sequence, third.payload), (Topic::Index, 3, removed_update("third")));

	let later = next_update(&mut agents).await?;
	assert_eq!((later.topic, later.sequence, later.payload), (Topic::Agents, 2, removed_update("later")));

	wait_until_connected(&client).await?;

	return Ok(());
}

#[tokio::test]
async fn connection_reports_reconnecting_with_a_growing_delay_while_no_host_runs() -> TestResult {
	let harness = Harness::new()?;
	let client = Client::start(harness.direct());

	assert_eq!(client.state(), ConnectionState::Connecting);

	// A request made now waits for the host.
	let request = tokio::spawn({
		let client = client.clone();

		async move { client.request::<Count>(&json!({})).await }
	});

	let first = wait_for_state(&client, |state| return matches!(state, ConnectionState::Reconnecting { .. })).await?;

	assert!(matches!(first, ConnectionState::Reconnecting { delay, .. } if delay >= BACKOFF.initial), "{first:?}");

	let grown = wait_for_state(
		&client,
		|state| return matches!(state, ConnectionState::Reconnecting { delay, .. } if *delay == BACKOFF.maximum),
	)
	.await?;

	assert!(matches!(grown, ConnectionState::Reconnecting { failed_attempts, .. } if failed_attempts > 1), "{grown:?}");

	// The delay stops at its limit.
	sleep(Duration::from_millis(300)).await;

	assert!(
		matches!(client.state(), ConnectionState::Reconnecting { delay, .. } if delay == BACKOFF.maximum),
		"{:?}",
		client.state()
	);

	let mut host = TestHost::new(1024);
	host.serve(&harness.state_directory)?;

	wait_until_connected(&client).await?;

	let result = within(request).await???;
	assert_eq!(result, json!({ "run": 1 }));
	assert_eq!(host.counters.runs.load(std::sync::atomic::Ordering::SeqCst), 1);

	return Ok(());
}

#[tokio::test]
async fn connection_ends_a_subscription_to_a_topic_the_host_does_not_have() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::new(1024);
	host.serve(&harness.state_directory)?;

	let client = Client::start(harness.direct());
	let mut missing = client.subscribe(Topic::Projects);

	let error = within(missing.next()).await?.expect_err("the host has no such topic");

	assert!(
		matches!(error, crate::SubscriptionError::Rejected(rejected) if rejected.code == jade_protocol::error_code::UNKNOWN_TOPIC)
	);

	// The subscription is over, and the connection is not.
	barrier(&client).await?;

	return Ok(());
}
