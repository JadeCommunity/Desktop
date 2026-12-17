//! A test client: connects to an agent over any ACP transport and records what the agent sends.

use agent_client_protocol::Agent;
use agent_client_protocol::Client;
use agent_client_protocol::ConnectTo;
use agent_client_protocol::Error;
use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::ContentBlock;
use agent_client_protocol::v1::schema::InitializeRequest;
use agent_client_protocol::v1::schema::InitializeResponse;
use agent_client_protocol::v1::schema::ListSessionsRequest;
use agent_client_protocol::v1::schema::LoadSessionRequest;
use agent_client_protocol::v1::schema::NewSessionRequest;
use agent_client_protocol::v1::schema::NewSessionResponse;
use agent_client_protocol::v1::schema::PermissionOptionKind;
use agent_client_protocol::v1::schema::PromptRequest;
use agent_client_protocol::v1::schema::PromptResponse;
use agent_client_protocol::v1::schema::RequestPermissionOutcome;
use agent_client_protocol::v1::schema::RequestPermissionRequest;
use agent_client_protocol::v1::schema::RequestPermissionResponse;
use agent_client_protocol::v1::schema::SelectedPermissionOutcome;
use agent_client_protocol::v1::schema::SessionId;
use agent_client_protocol::v1::schema::SessionInfo;
use agent_client_protocol::v1::schema::SessionNotification;
use agent_client_protocol::v1::schema::SetSessionModeRequest;
use agent_client_protocol::v1::schema::TextContent;
use std::path::Path;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::time::Duration;

mod conversation;
mod event;

pub use conversation::Conversation;
pub use conversation::TurnRecord;
pub use event::Event;
pub use event::PermissionRecord;

/// What the client answers to a permission request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PermissionPolicy {
	/// Selects the first option that allows the tool call once, or always.
	#[default]
	Allow,

	/// Selects the first option that rejects the tool call, or cancels when there is none.
	Reject,
}

/// How a client behaves.
#[derive(Debug, Clone, Copy)]
pub struct Options {
	pub permission: PermissionPolicy,

	/// How long a request may take to be answered.
	pub timeout: Duration,
}

impl Default for Options {
	fn default() -> Self {
		return Self { permission: PermissionPolicy::default(), timeout: Duration::from_secs(120) };
	}
}

/// A connection to an agent. Everything the agent sends is kept in order, until `take_events`.
#[derive(Debug, Clone)]
pub struct Peer {
	connection: ConnectionTo<Agent>,
	events: Arc<Mutex<Vec<Event>>>,
	timeout: Duration,
}

/// Connects to an agent and runs `body` with the connection. The connection closes when `body`
/// returns.
///
/// # Errors
///
/// Returns the error of `body`. When `body` did not finish, returns the connection's error.
pub async fn connect<T>(
	agent: impl ConnectTo<Client> + 'static,
	options: Options,
	body: impl AsyncFnOnce(Peer) -> Result<T, Error>,
) -> Result<T, Error> {
	let events = Arc::new(Mutex::new(Vec::new()));
	let mut outcome = None;

	let connection = Client
		.v1()
		.name("jade-test-client")
		.on_receive_notification(
			{
				let events = Arc::clone(&events);
				async move |notification: SessionNotification, _: ConnectionTo<Agent>| {
					push(&events, Event::Update(notification.update));

					return Ok(());
				}
			},
			agent_client_protocol::on_receive_notification!(),
		)
		.on_receive_request(
			{
				let events = Arc::clone(&events);
				async move |request: RequestPermissionRequest, responder, _: ConnectionTo<Agent>| {
					let (outcome, allowed) = decide(&request, options.permission);
					push(&events, Event::Permission(PermissionRecord { request, allowed }));

					return responder.respond(RequestPermissionResponse::new(outcome));
				}
			},
			agent_client_protocol::on_receive_request!(),
		)
		.connect_with(agent, async |connection: ConnectionTo<Agent>| {
			outcome = Some(body(Peer { connection, events, timeout: options.timeout }).await);

			return Ok(());
		})
		.await;

	// An adapter can crash while it shuts down, because we closed its input while it was writing.
	// That does not undo what `body` already found out.
	return outcome.unwrap_or_else(|| return Err(connection.err().unwrap_or_else(Error::internal_error)));
}

impl Peer {
	/// Sends `initialize` for protocol version 1.
	///
	/// # Errors
	///
	/// Returns an error when the request fails or times out.
	pub async fn initialize(&self) -> Result<InitializeResponse, Error> {
		return self.request(InitializeRequest::new(ProtocolVersion::V1)).await;
	}

	/// Sends `session/new`.
	///
	/// # Errors
	///
	/// Returns an error when the request fails or times out.
	pub async fn new_session(&self, working_directory: &Path) -> Result<NewSessionResponse, Error> {
		return self.request(NewSessionRequest::new(working_directory)).await;
	}

	/// Sends `session/set_mode`.
	///
	/// # Errors
	///
	/// Returns an error when the request fails or times out.
	pub async fn set_mode(&self, session_id: &SessionId, mode_id: &str) -> Result<(), Error> {
		self.request(SetSessionModeRequest::new(session_id.clone(), mode_id.to_owned()))
			.await?;

		return Ok(());
	}

	/// Sends `session/prompt` with a text prompt and waits for the end of the turn.
	///
	/// # Errors
	///
	/// Returns an error when the agent answers with one, the connection closes, or the turn takes
	/// longer than the timeout.
	pub async fn prompt(&self, session_id: &SessionId, text: &str) -> Result<PromptResponse, Error> {
		let prompt = vec![ContentBlock::Text(TextContent::new(text))];

		return self.request(PromptRequest::new(session_id.clone(), prompt)).await;
	}

	/// Sends `session/list` for the sessions of a folder and follows the pages.
	///
	/// # Errors
	///
	/// Returns an error when a request fails or times out.
	pub async fn list_sessions(&self, working_directory: &Path) -> Result<Vec<SessionInfo>, Error> {
		let mut sessions = Vec::new();
		let mut cursor = None;

		loop {
			let mut request = ListSessionsRequest::new().cwd(working_directory);
			request.cursor = cursor;

			let page = self.request(request).await?;
			sessions.extend(page.sessions);

			cursor = page.next_cursor;

			if cursor.is_none() {
				return Ok(sessions);
			}
		}
	}

	/// Sends `session/load`. The agent replays the session before it answers, so the replay is in
	/// the events `take_events` returns next.
	///
	/// # Errors
	///
	/// Returns an error when the request fails or times out.
	pub async fn load_session(&self, session_id: &SessionId, working_directory: &Path) -> Result<(), Error> {
		self.request(LoadSessionRequest::new(session_id.clone(), working_directory))
			.await?;

		return Ok(());
	}

	/// Everything the agent sent since the last call, in order.
	#[must_use]
	pub fn take_events(&self) -> Vec<Event> {
		return std::mem::take(&mut *self.events.lock().unwrap_or_else(PoisonError::into_inner));
	}

	async fn request<R>(&self, request: R) -> Result<R::Response, Error>
	where
		R: agent_client_protocol::JsonRpcRequest,
	{
		let response = self.connection.send_request(request).block_task();

		return tokio::time::timeout(self.timeout, response)
			.await
			.map_err(|_| return Error::internal_error().data("the agent did not answer in time"))?;
	}
}

fn push(events: &Mutex<Vec<Event>>, event: Event) {
	events.lock().unwrap_or_else(PoisonError::into_inner).push(event);
}

/// Picks an option by kind, never by position or name.
fn decide(request: &RequestPermissionRequest, policy: PermissionPolicy) -> (RequestPermissionOutcome, bool) {
	let kinds = match policy {
		PermissionPolicy::Allow => [PermissionOptionKind::AllowOnce, PermissionOptionKind::AllowAlways],
		PermissionPolicy::Reject => [PermissionOptionKind::RejectOnce, PermissionOptionKind::RejectAlways],
	};

	let selected = kinds
		.iter()
		.find_map(|kind| return request.options.iter().find(|option| return option.kind == *kind));

	return selected.map_or_else(
		|| return (RequestPermissionOutcome::Cancelled, false),
		|option| {
			return (
				RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(option.option_id.clone())),
				policy == PermissionPolicy::Allow,
			);
		},
	);
}
