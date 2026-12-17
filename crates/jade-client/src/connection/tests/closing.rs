use super::support::Harness;
use super::support::TestHost;
use super::support::TestResult;
use super::support::barrier;
use super::support::next_update;
use super::support::next_update_while_publishing;
use super::support::removed;
use super::support::wait_until_connected;
use super::support::wait_until_reconnecting;
use crate::Client;
use jade_protocol::Topic;

/// How many updates the topics of these tests keep.
const RETENTION: usize = 2;

#[tokio::test]
async fn connection_subscribes_again_without_a_sequence_when_the_host_closes_a_subscription() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::new(RETENTION);
	host.serve(&harness.state_directory)?;

	let client = Client::start(harness.direct());
	let mut index = client.subscribe(Topic::Index);
	barrier(&client).await?;

	host.index.publish(removed("seen"));
	assert_eq!(next_update(&mut index).await?.sequence, 1);

	// The host publishes more than it keeps before its task can send them, so
	// it closes the subscription of a client that fell behind.
	for _ in 0..5 {
		host.index.publish(removed("missed"));
	}

	// The client subscribes again by itself. Without a sequence number, the
	// host does not send the updates it missed.
	let next = next_update_while_publishing(&mut index, &host.index).await?;

	assert!(next.sequence > 6, "the update with sequence {} came from the missed ones", next.sequence);

	return Ok(());
}

#[tokio::test]
async fn connection_subscribes_without_a_sequence_when_the_host_no_longer_keeps_the_missed_updates() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::new(RETENTION);
	host.serve(&harness.state_directory)?;

	let proxy = harness.proxy()?;
	let client = Client::start(harness.through_proxy());
	let mut index = client.subscribe(Topic::Index);
	barrier(&client).await?;

	host.index.publish(removed("seen"));
	assert_eq!(next_update(&mut index).await?.sequence, 1);

	// The connection drops, and the host publishes more than it keeps.
	proxy.refuse_new_connections(true);
	proxy.sever();
	wait_until_reconnecting(&client).await?;

	for _ in 0..5 {
		host.index.publish(removed("missed"));
	}

	proxy.refuse_new_connections(false);

	// The host refuses the sequence number 1, and the client takes the topic
	// from the start without one.
	let next = next_update_while_publishing(&mut index, &host.index).await?;

	assert!(next.sequence > 6, "the update with sequence {} came from the missed ones", next.sequence);

	wait_until_connected(&client).await?;

	return Ok(());
}
