//! The fake agent: an ACP v1 agent that follows a [`Script`].

use crate::script::PermissionStep;
use crate::script::Script;
use crate::script::Step;
use crate::script::Turn;
use agent_client_protocol::Agent;
use agent_client_protocol::Client;
use agent_client_protocol::ConnectTo;
use agent_client_protocol::Error;
use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::Responder;
use agent_client_protocol::v1::schema::AuthenticateRequest;
use agent_client_protocol::v1::schema::AuthenticateResponse;
use agent_client_protocol::v1::schema::CancelNotification;
use agent_client_protocol::v1::schema::InitializeRequest;
use agent_client_protocol::v1::schema::InitializeResponse;
use agent_client_protocol::v1::schema::ListSessionsRequest;
use agent_client_protocol::v1::schema::ListSessionsResponse;
use agent_client_protocol::v1::schema::LoadSessionRequest;
use agent_client_protocol::v1::schema::LoadSessionResponse;
use agent_client_protocol::v1::schema::NewSessionRequest;
use agent_client_protocol::v1::schema::NewSessionResponse;
use agent_client_protocol::v1::schema::PromptRequest;
use agent_client_protocol::v1::schema::PromptResponse;
use agent_client_protocol::v1::schema::RequestPermissionOutcome;
use agent_client_protocol::v1::schema::RequestPermissionRequest;
use agent_client_protocol::v1::schema::SessionId;
use agent_client_protocol::v1::schema::SessionNotification;
use agent_client_protocol::v1::schema::SessionUpdate;
use agent_client_protocol::v1::schema::SetSessionModeRequest;
use agent_client_protocol::v1::schema::SetSessionModeResponse;
use agent_client_protocol::v1::schema::StopReason;
use session::Sessions;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

mod session;

/// Time the connection gets to write the queued messages before the process exits.
const FLUSH_DELAY: Duration = Duration::from_millis(200);

/// How a [`FakeAgent`] stopped serving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
	/// The client closed the connection.
	Closed,

	/// An `exit` step ran. The process is to end with this code.
	Exited(u8),
}

/// How a turn ended.
enum TurnEnd {
	Stopped(StopReason),
	Exited(u8),
}

/// An ACP v1 agent that follows a [`Script`], with no network and no model.
#[derive(Debug, Clone)]
pub struct FakeAgent {
	script: Arc<Script>,
	sessions: Arc<Sessions>,
	exit: mpsc::UnboundedSender<u8>,
}

impl FakeAgent {
	/// Serves the script over `transport` until the client closes it or an `exit` step runs.
	///
	/// # Errors
	///
	/// Returns the connection's error when it fails.
	pub async fn serve(script: Script, transport: impl ConnectTo<Agent> + 'static) -> Result<Outcome, Error> {
		let (exit, mut exit_receiver) = mpsc::unbounded_channel();
		let sessions = Sessions::new(&script.stored_sessions);
		let agent = Self { script: Arc::new(script), sessions: Arc::new(sessions), exit };

		let connection = Agent
			.v1()
			.name("jade-fake-agent")
			.on_receive_request(
				{
					let agent = agent.clone();
					async move |request: InitializeRequest,
					            responder: Responder<InitializeResponse>,
					            _: ConnectionTo<Client>| {
						return responder.respond(agent.initialize(&request));
					}
				},
				agent_client_protocol::on_receive_request!(),
			)
			.on_receive_request(
				{
					let agent = agent.clone();
					async move |request: AuthenticateRequest,
					            responder: Responder<AuthenticateResponse>,
					            _: ConnectionTo<Client>| {
						return responder.respond_with_result(agent.authenticate(&request));
					}
				},
				agent_client_protocol::on_receive_request!(),
			)
			.on_receive_request(
				{
					let agent = agent.clone();
					async move |request: NewSessionRequest,
					            responder: Responder<NewSessionResponse>,
					            connection: ConnectionTo<Client>| {
						let response = agent.new_session(request);
						let session_id = response.session_id.clone();
						responder.respond(response)?;

						return agent.announce_session_updates(&connection, &session_id);
					}
				},
				agent_client_protocol::on_receive_request!(),
			)
			.on_receive_request(
				{
					let agent = agent.clone();
					async move |request: LoadSessionRequest,
					            responder: Responder<LoadSessionResponse>,
					            connection: ConnectionTo<Client>| {
						let result = agent.load_session(&request, &connection);

						return responder.respond_with_result(result);
					}
				},
				agent_client_protocol::on_receive_request!(),
			)
			.on_receive_request(
				{
					let agent = agent.clone();
					async move |request: ListSessionsRequest,
					            responder: Responder<ListSessionsResponse>,
					            _: ConnectionTo<Client>| {
						return responder.respond(agent.list_sessions(&request));
					}
				},
				agent_client_protocol::on_receive_request!(),
			)
			.on_receive_request(
				{
					let agent = agent.clone();
					async move |request: SetSessionModeRequest,
					            responder: Responder<SetSessionModeResponse>,
					            _: ConnectionTo<Client>| {
						return responder.respond_with_result(agent.set_session_mode(&request));
					}
				},
				agent_client_protocol::on_receive_request!(),
			)
			.on_receive_request(
				{
					let agent = agent.clone();
					async move |request: PromptRequest,
					            responder: Responder<PromptResponse>,
					            connection: ConnectionTo<Client>| {
						return agent.prompt(request, responder, &connection);
					}
				},
				agent_client_protocol::on_receive_request!(),
			)
			.on_receive_notification(
				async move |_: CancelNotification, _: ConnectionTo<Client>| {
					// A script has no step that waits, so there is no work to cancel.
					return Ok(());
				},
				agent_client_protocol::on_receive_notification!(),
			)
			.connect_to(transport);

		return tokio::select! {
			result = connection => result.map(|()| Outcome::Closed),
			Some(code) = exit_receiver.recv() => Ok(Outcome::Exited(code)),
		};
	}

	/// Starts the turn of a prompt in a task of its own, so that the connection keeps serving while the turn waits.
	fn prompt(
		&self,
		request: PromptRequest,
		responder: Responder<PromptResponse>,
		connection: &ConnectionTo<Client>,
	) -> Result<(), Error> {
		let index = match self.sessions.begin_turn(&request, self.script.turns.len()) {
			Ok(index) => index,
			Err(error) => return responder.respond_with_error(error),
		};

		let agent = self.clone();
		let task_connection = connection.clone();

		return connection.spawn(async move {
			let turn = &agent.script.turns[index];

			return match agent.play(&task_connection, &request.session_id, turn).await {
				Ok(TurnEnd::Stopped(stop_reason)) => responder.respond(PromptResponse::new(stop_reason)),
				Ok(TurnEnd::Exited(code)) => agent.exit(code).await,
				Err(error) => responder.respond_with_error(error),
			};
		});
	}

	fn initialize(&self, _request: &InitializeRequest) -> InitializeResponse {
		let announcement = &self.script.initialize;

		return InitializeResponse::new(ProtocolVersion::V1)
			.agent_capabilities(announcement.agent_capabilities.clone())
			.auth_methods(announcement.authentication_methods.clone())
			.agent_info(announcement.agent_information.clone());
	}

	fn authenticate(&self, request: &AuthenticateRequest) -> Result<AuthenticateResponse, Error> {
		let announced = self
			.script
			.initialize
			.authentication_methods
			.iter()
			.any(|method| return method.id() == &request.method_id);

		if !announced {
			return Err(
				Error::invalid_params().data(format!("the agent does not announce the method {}", request.method_id))
			);
		}

		return Ok(AuthenticateResponse::new());
	}

	fn new_session(&self, request: NewSessionRequest) -> NewSessionResponse {
		let session_id = self.sessions.create(request.cwd);
		let announcement = &self.script.new_session;

		return NewSessionResponse::new(session_id)
			.modes(announcement.modes.clone())
			.config_options(announcement.configuration_options.clone());
	}

	fn announce_session_updates(&self, connection: &ConnectionTo<Client>, session_id: &SessionId) -> Result<(), Error> {
		for update in &self.script.new_session.updates {
			send_update(connection, session_id, update.clone())?;
		}

		return Ok(());
	}

	fn load_session(
		&self,
		request: &LoadSessionRequest,
		connection: &ConnectionTo<Client>,
	) -> Result<LoadSessionResponse, Error> {
		let history = self.sessions.history(&request.session_id)?;

		for update in history {
			send_update(connection, &request.session_id, update)?;
		}

		let announcement = &self.script.new_session;

		return Ok(LoadSessionResponse::new()
			.modes(announcement.modes.clone())
			.config_options(announcement.configuration_options.clone()));
	}

	fn list_sessions(&self, request: &ListSessionsRequest) -> ListSessionsResponse {
		return ListSessionsResponse::new(self.sessions.list(request.cwd.as_deref()));
	}

	fn set_session_mode(&self, request: &SetSessionModeRequest) -> Result<SetSessionModeResponse, Error> {
		let known = self.script.new_session.modes.as_ref().is_some_and(|modes| {
			return modes.available_modes.iter().any(|mode| return mode.id == request.mode_id);
		});

		if !known {
			return Err(Error::invalid_params().data(format!("the agent has no mode {}", request.mode_id)));
		}

		return Ok(SetSessionModeResponse::new());
	}

	/// Plays the steps of a turn until one ends it.
	async fn play(
		&self,
		connection: &ConnectionTo<Client>,
		session_id: &SessionId,
		turn: &Turn,
	) -> Result<TurnEnd, Error> {
		let mut pending = vec![turn.steps.iter()];

		while let Some(steps) = pending.last_mut() {
			let Some(step) = steps.next() else {
				pending.pop();
				continue;
			};

			match step {
				Step::Update { update } => {
					self.sessions.record(session_id, update);
					send_update(connection, session_id, update.clone())?;
				}
				Step::Permission(permission) => {
					let allowed = Self::ask_permission(connection, session_id, permission).await?;
					pending.push(permission.branch(allowed).iter());
				}
				Step::EndTurn { stop_reason } => return Ok(TurnEnd::Stopped(*stop_reason)),
				Step::Exit { code } => return Ok(TurnEnd::Exited(*code)),
			}
		}

		return Err(Error::internal_error().data("the turn ran out of steps"));
	}

	/// Sends a permission request and reports whether the client allowed the tool call.
	async fn ask_permission(
		connection: &ConnectionTo<Client>,
		session_id: &SessionId,
		permission: &PermissionStep,
	) -> Result<bool, Error> {
		let request =
			RequestPermissionRequest::new(session_id.clone(), permission.tool_call.clone(), permission.options.clone());

		let response = connection.send_request(request).block_task().await?;

		let RequestPermissionOutcome::Selected(selected) = response.outcome else {
			return Ok(false);
		};

		let option_id = selected.option_id.0.as_ref();

		return permission
			.allows(option_id)
			.ok_or_else(|| return Error::invalid_params().data(format!("the request has no option {option_id}")));
	}

	/// Asks the serving loop to end the process, and never answers the prompt.
	async fn exit(&self, code: u8) -> Result<(), Error> {
		tokio::time::sleep(FLUSH_DELAY).await;
		self.exit.send(code).map_err(|_| return Error::internal_error())?;

		return std::future::pending().await;
	}
}

fn send_update(connection: &ConnectionTo<Client>, session_id: &SessionId, update: SessionUpdate) -> Result<(), Error> {
	return connection.send_notification(SessionNotification::new(session_id.clone(), update));
}
