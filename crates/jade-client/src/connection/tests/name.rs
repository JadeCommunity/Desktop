use super::support::Harness;
use super::support::TestResult;
use super::support::within;
use crate::Client;
use crate::ClientConfiguration;
use jade_host::socket::Caller;
use jade_host::socket::Router;
use jade_host::socket::Server;
use jade_host::socket::UnixSocketListener;
use jade_host::socket::add_method_with_caller;
use jade_host::state::StateDirectory;
use jade_protocol::method::Method;
use jade_protocol::method::NoError;
use serde_json::Value;
use serde_json::json;

/// A method that answers with the name that its caller gave at `initialize`.
struct CallerName;

impl Method for CallerName {
	const NAME: &'static str = "callerName";
	const CHANGES_STATE: bool = false;

	type Parameters = Value;
	type Result = Option<String>;
	type Error = NoError;
}

#[tokio::test]
async fn connection_gives_the_host_the_name_of_the_client() -> TestResult {
	let harness = Harness::new()?;
	let router = add_method_with_caller::<CallerName, _, _, _, _>(Router::new(), &(), |(), _, caller: Caller| {
		return async move { Ok::<_, NoError>(caller.name().map(str::to_owned)) };
	});

	let listener = UnixSocketListener::bind_in(&StateDirectory::open(&harness.state_directory)?)?;
	let server = tokio::spawn(async move {
		let _ = Server::new(router).serve(listener).await;
	});

	let named = Client::start(ClientConfiguration { name: Some("Phone".to_owned()), ..harness.direct() });
	let unnamed = Client::start(harness.direct());

	let named = within(named.request::<CallerName>(&json!({}))).await??;
	let unnamed = within(unnamed.request::<CallerName>(&json!({}))).await??;

	server.abort();

	assert_eq!(named.as_deref(), Some("Phone"));
	assert_eq!(unnamed, None);

	return Ok(());
}
