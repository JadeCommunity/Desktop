use super::support::Hang;
use super::support::Harness;
use super::support::TestHost;
use super::support::TestResult;
use super::support::Wait;
use super::support::barrier;
use super::support::next_update;
use super::support::removed;
use super::support::removed_update;
use super::support::wait_until;
use super::support::wait_until_connected;
use super::support::wait_until_reconnecting;
use super::support::within;
use crate::Client;
use crate::RequestError;
use jade_protocol::Topic;
use serde_json::json;
use std::sync::atomic::Ordering;

#[tokio::test]
async fn connection_subscribes_again_without_a_sequence_after_the_host_restarts() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::new(1024);
	host.serve(&harness.state_directory)?;

	let client = Client::start(harness.direct());

	let mut index = client.subscribe(Topic::Index);
	let mut agents = client.subscribe(Topic::Agents);
	barrier(&client).await?;

	host.index.publish(removed("before"));
	host.index.publish(removed("before"));
	host.agents.publish(removed("before"));

	assert_eq!(next_update(&mut index).await?.sequence, 1);
	assert_eq!(next_update(&mut index).await?.sequence, 2);
	assert_eq!(next_update(&mut agents).await?.sequence, 1);

	host.stop().await;
	wait_until_reconnecting(&client).await?;

	// The new host already has more updates than the client saw. A client that
	// took it for the same run would ask for those after its last sequence
	// number, and get them again.
	let mut restarted = TestHost::new(1024);

	for _ in 0..7 {
		restarted.index.publish(removed("old"));
	}

	for _ in 0..3 {
		restarted.agents.publish(removed("old"));
	}

	assert_ne!(restarted.run, host.run, "a host that starts again has a new run");

	restarted.serve(&harness.state_directory)?;
	wait_until_connected(&client).await?;
	barrier(&client).await?;

	restarted.index.publish(removed("fresh"));
	restarted.agents.publish(removed("fresh"));

	let fresh = next_update(&mut index).await?;
	assert_eq!((fresh.sequence, fresh.payload), (8, removed_update("fresh")));

	let fresh = next_update(&mut agents).await?;
	assert_eq!((fresh.sequence, fresh.payload), (4, removed_update("fresh")));

	return Ok(());
}

#[tokio::test]
async fn connection_fails_a_request_with_a_key_when_the_host_restarts() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::new(1024);
	host.serve(&harness.state_directory)?;

	let client = Client::start(harness.direct());
	barrier(&client).await?;

	let request = tokio::spawn({
		let client = client.clone();

		async move { client.request::<Hang>(&json!({})).await }
	});

	wait_until(|| return host.counters.started.load(Ordering::SeqCst) == 1).await?;

	host.stop().await;

	let mut restarted = TestHost::new(1024);
	restarted.serve(&harness.state_directory)?;

	let outcome = within(request).await??;

	assert!(matches!(outcome, Err(RequestError::HostRestarted)), "{outcome:?}");

	// The client had time to send the request again, and did not.
	wait_until_connected(&client).await?;
	barrier(&client).await?;

	assert_eq!(restarted.counters.started.load(Ordering::SeqCst), 0);

	return Ok(());
}

#[tokio::test]
async fn connection_sends_a_request_without_a_key_again_when_the_host_restarts() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::hanging();
	host.serve(&harness.state_directory)?;

	let client = Client::start(harness.direct());
	barrier(&client).await?;

	let request = tokio::spawn({
		let client = client.clone();

		async move { client.request::<Wait>(&json!({})).await }
	});

	wait_until(|| return host.counters.started.load(Ordering::SeqCst) == 1).await?;

	host.stop().await;

	// This host answers `wait`, which changes nothing, so the client can ask
	// again.
	let mut restarted = TestHost::new(1024);
	restarted.serve(&harness.state_directory)?;

	let result = within(request).await???;

	assert_eq!(result, json!("answered"));
	assert_eq!(restarted.counters.started.load(Ordering::SeqCst), 1);

	return Ok(());
}
