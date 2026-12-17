use super::Event;
use super::Options;
use super::connect;
use agent_client_protocol::Client;
use agent_client_protocol::ConnectTo;
use agent_client_protocol::Error;
use agent_client_protocol::v1::schema::InitializeResponse;
use agent_client_protocol::v1::schema::NewSessionResponse;
use agent_client_protocol::v1::schema::StopReason;
use std::path::Path;

/// A session driven from start to finish: what the agent announced and what it did for each prompt.
#[derive(Debug, Clone)]
pub struct Conversation {
	pub initialize: InitializeResponse,
	pub new_session: NewSessionResponse,
	pub turns: Vec<TurnRecord>,
}

/// What happened for one prompt.
#[derive(Debug, Clone)]
pub struct TurnRecord {
	pub prompt: String,

	/// Everything the agent sent until the turn ended, in order.
	pub events: Vec<Event>,

	/// How the turn ended, or the error the agent answered with.
	pub result: Result<StopReason, String>,
}

impl Conversation {
	/// Initializes the agent, opens a session in `working_directory`, selects `mode` when there is one
	/// and sends each prompt in turn.
	///
	/// An agent that fails a prompt does not fail the conversation. The failure is in the turn's
	/// result.
	///
	/// # Errors
	///
	/// Returns an error when `initialize`, `session/new` or `session/set_mode` fails, or the connection closes.
	pub async fn run(
		agent: impl ConnectTo<Client> + 'static,
		options: Options,
		working_directory: &Path,
		mode: Option<&str>,
		prompts: &[String],
	) -> Result<Self, Error> {
		return connect(agent, options, async |peer| {
			let initialize = peer.initialize().await?;
			let new_session = peer.new_session(working_directory).await?;
			let mut turns = Vec::with_capacity(prompts.len());

			if let Some(mode) = mode {
				peer.set_mode(&new_session.session_id, mode).await?;
			}

			for prompt in prompts {
				let result = peer.prompt(&new_session.session_id, prompt).await;

				turns.push(TurnRecord {
					prompt: prompt.clone(),
					events: peer.take_events(),
					result: result
						.map(|response| return response.stop_reason)
						.map_err(|error| return error.to_string()),
				});
			}

			return Ok(Self { initialize, new_session, turns });
		})
		.await;
	}
}
