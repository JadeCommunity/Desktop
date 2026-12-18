//! Sends a prompt to the real Claude Code through the host, with the default
//! plugin of T-0009, and prints the updates as they stream.
//!
//! The test is ignored: it needs Claude Code installed and signed in, and it
//! spends the tokens of the person who runs it. The test serves the sessions
//! itself, with one project in a temporary folder, and no database of projects. Run it with:
//!
//! ```sh
//! cargo gc test --package jade --test real_agent -- --ignored --nocapture
//! ```

use jade::default_plugins::DEFAULT_PLUGINS;
use jade_host::agent::SessionOptions;
use jade_host::agent::Sessions;
use jade_host::agent::add_session_methods;
use jade_host::agent_status::AgentStatuses;
use jade_host::configuration::EnvironmentChanges;
use jade_host::environment::CaptureOptions;
use jade_host::environment::HostEnvironment;
use jade_host::plugin::PluginHost;
use jade_host::plugin::PluginLimits;
use jade_host::session_store::DATABASE_FILE_NAME;
use jade_host::session_store::SessionStore;
use jade_host::socket::Router;
use jade_host::socket::Server;
use jade_host::socket::UnixSocketListener;
use jade_host::state::DEFAULT_PROFILE;
use jade_host::state::StateDirectory;
use jade_protocol::Capabilities;
use jade_protocol::ContentBlock;
use jade_protocol::Frame;
use jade_protocol::INITIALIZE_METHOD;
use jade_protocol::InitializeParameters;
use jade_protocol::Message;
use jade_protocol::MessageRole;
use jade_protocol::ProjectIdentifier;
use jade_protocol::Request;
use jade_protocol::RequestIdentifier;
use jade_protocol::ResponsePayload;
use jade_protocol::SUBSCRIBE_METHOD;
use jade_protocol::SUPPORTED_VERSIONS;
use jade_protocol::Session;
use jade_protocol::StopReason;
use jade_protocol::SubscriptionUpdate;
use jade_protocol::TurnState;
use jade_protocol::Update;
use jade_protocol::read_frame;
use jade_protocol::write_frame;
use serde_json::Value;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::UnixStream;
use tokio::net::unix::OwnedReadHalf;
use tokio::net::unix::OwnedWriteHalf;
use tokio::time::timeout;

/// What the test asks Claude Code. The answer takes several lines, so it
/// streams in pieces.
const PROMPT: &str = "Count from one to five in words, one word on each line, and nothing else.";

/// How long the whole exchange with Claude Code may take.
const LIMIT: Duration = Duration::from_mins(5);

#[tokio::test]
#[ignore = "runs Claude Code, signed in, with the tokens of the person who runs it"]
async fn real_agent_claude_code_streams_a_reply() {
	timeout(LIMIT, exchange()).await.expect("Claude Code answered within the limit");
}

async fn exchange() {
	let directory = tempfile::Builder::new()
		.prefix("jr")
		.tempdir_in("/tmp")
		.expect("a temporary folder");

	let project = directory.path().join("project");
	std::fs::create_dir(&project).expect("the project folder");

	let environment = HostEnvironment::capture(&CaptureOptions::default(), &EnvironmentChanges::default());
	let plugins = PluginHost::load_with_defaults(DEFAULT_PLUGINS, None, PluginLimits::default(), environment.clone())
		.expect("the default plugins load");

	let projects = BTreeMap::from([(ProjectIdentifier::new("real"), project)]);
	let state = StateDirectory::open(directory.path().join("state")).expect("the state directory");
	let store = SessionStore::open(&state.profile(DEFAULT_PROFILE).join(DATABASE_FILE_NAME)).expect("the store");

	let plugins = Arc::new(plugins);
	let environment = Arc::new(environment);
	let statuses = AgentStatuses::detect(Arc::clone(&plugins), Arc::clone(&environment)).await;

	let sessions =
		Sessions::new(plugins, environment, statuses, Arc::new(projects), SessionOptions::default(), Arc::new(store))
			.expect("the sessions load");

	let listener = UnixSocketListener::bind_in(&state).expect("the socket");
	let socket = listener.path().to_path_buf();
	let server = Server::new(add_session_methods(Router::new(), &sessions));
	let serving = tokio::spawn(async move { server.serve(listener).await });

	let stream = UnixStream::connect(&socket).await.expect("the client connects");
	let (mut reader, mut writer) = stream.into_split();

	let initialize = InitializeParameters {
		versions: SUPPORTED_VERSIONS,
		capabilities: Capabilities { streams: false },
		client: None,
	};

	send(&mut writer, 1, INITIALIZE_METHOD, serde_json::to_value(initialize).expect("the parameters encode")).await;
	receive(&mut reader).await;

	send(&mut writer, 2, "session/create", json!({ "project": "real", "agent": "claude-code" })).await;

	let Message::Response(response) = receive(&mut reader).await else {
		panic!("session/create answers");
	};

	let ResponsePayload::Success { result } = response.payload else {
		panic!("session/create failed: {:?}", response.payload);
	};

	let session: Session = serde_json::from_value(result).expect("the session decodes");
	let topic = json!({ "topic": format!("session/{}", session.identifier), "lastSequence": 0 });
	let prompt = json!({ "session": session.identifier, "prompt": [{ "type": "text", "text": PROMPT }] });

	send(&mut writer, 3, SUBSCRIBE_METHOD, topic).await;
	send(&mut writer, 4, "session/prompt", prompt).await;

	let mut log = Vec::new();
	let mut reply = Vec::new();

	let stop_reason = loop {
		let Message::Notification(notification) = receive(&mut reader).await else {
			continue;
		};

		let update: SubscriptionUpdate<Update> =
			serde_json::from_value(notification.parameters.expect("an update")).expect("the update decodes");

		log.push(update.payload.tag().to_owned());

		match update.payload {
			Update::SessionMessage(message) if message.role == MessageRole::Assistant => {
				reply.push(text(message.content.as_deref().unwrap_or_default()));
			}
			Update::SessionMessageChunk(chunk) if chunk.role == MessageRole::Assistant => {
				reply.push(text(std::slice::from_ref(&chunk.content)));
			}
			Update::SessionDetails(details) if details.error.is_some() => log.push(format!("{:?}", details.error)),
			Update::SessionTurn(turn) if turn.state == TurnState::Idle => break turn.stop_reason,
			_ => {}
		}
	};

	sessions.shutdown().await;
	serving.abort();

	let whole = reply.concat().to_lowercase();

	assert!(reply.len() > 1, "the reply came in one update or none: {reply:?}, after {log:?}");
	assert!(whole.contains("five"), "the reply does not count to five: {reply:?}");
	assert_eq!(stop_reason, Some(StopReason::TurnEnded), "{log:?}");
}

async fn send(writer: &mut OwnedWriteHalf, identifier: i64, method: &str, parameters: Value) {
	let request = Request::new(RequestIdentifier::Number(identifier), method, Some(parameters))
		.with_idempotency_key(format!("real-{identifier}"));

	let frame = Frame::from_json(&request).expect("the request encodes");

	write_frame(writer, &frame).await.expect("the request is sent");
}

async fn receive(reader: &mut OwnedReadHalf) -> Message {
	let frame = read_frame(reader)
		.await
		.expect("a frame reads")
		.expect("the host keeps the connection");

	let Frame::Text(text) = frame else {
		panic!("the host sent a binary frame");
	};

	return Message::parse(&text).expect("the message parses");
}

fn text(content: &[ContentBlock]) -> String {
	return content
		.iter()
		.filter_map(|block| {
			return match block {
				ContentBlock::Text(text) | ContentBlock::Thinking(text) => Some(text.text.as_str()),
				ContentBlock::Unknown(_) => None,
			};
		})
		.collect();
}
