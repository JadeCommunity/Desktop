use super::support::Harness;
use super::support::Slow;
use super::support::TestHost;
use super::support::TestResult;
use super::support::barrier;
use super::support::wait_until;
use super::support::within;
use crate::Client;
use serde_json::json;
use std::sync::atomic::Ordering;

#[tokio::test]
async fn connection_sends_a_request_in_flight_again_with_the_same_key_after_a_drop() -> TestResult {
	let harness = Harness::new()?;
	let mut host = TestHost::new(1024);
	host.serve(&harness.state_directory)?;

	let proxy = harness.proxy()?;
	let client = Client::start(harness.through_proxy());
	barrier(&client).await?;

	let request = tokio::spawn({
		let client = client.clone();

		async move { client.request::<Slow>(&json!({})).await }
	});

	// The host runs the request, and the connection drops before it answers.
	wait_until(|| return host.counters.started.load(Ordering::SeqCst) == 1).await?;
	proxy.sever();

	let result = within(request).await???;

	assert_eq!(result, json!({ "run": 1 }), "the caller gets the one result");
	assert_eq!(host.counters.started.load(Ordering::SeqCst), 1, "the host ran the request once");
	assert_eq!(host.counters.runs.load(Ordering::SeqCst), 1);

	return Ok(());
}
