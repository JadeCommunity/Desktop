use super::catalog::RealAgent;
use crate::client::Conversation;
use crate::client::Event;
use crate::client::Options;
use crate::client::Peer;
use crate::client::connect;
use agent_client_protocol::Error;
use agent_client_protocol::v1::schema::SessionId;
use agent_client_protocol::v1::schema::SessionInfo;
use agent_client_protocol::v1::schema::SessionUpdate;
use std::path::Path;

/// What a call to an agent came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Probe<T> {
	/// The agent does not announce the capability, so the call was not made.
	NotAdvertised,

	/// The agent announced the capability and the call failed.
	Failed(String),

	Done(T),
}

/// The answer to `session/list` for the folder of the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
	/// The session the conversation made, when the agent lists it.
	pub session: Option<SessionInfo>,

	/// How many sessions the agent listed for the folder.
	pub count: usize,
}

/// What a real agent did for a script's prompts, and what it says about the session afterwards.
#[derive(Debug, Clone)]
pub struct Exercised {
	pub conversation: Conversation,

	/// `session/list` on a new process, for the folder of the session.
	pub listing: Probe<Listing>,

	/// The updates of `session/load` on a new process.
	pub replay: Probe<Vec<SessionUpdate>>,
}

/// Sends the prompts to a real agent in `working_directory`, then starts the agent again and asks
/// for the session through `session/list` and `session/load`.
///
/// The second process is the point: it shows what a client sees for a session the agent made
/// earlier, as D-0041 expects.
///
/// # Errors
///
/// Returns an error when the agent cannot be started, `initialize` or `session/new` fails, or
/// the connection closes.
pub async fn exercise(
	agent: &RealAgent,
	options: Options,
	working_directory: &Path,
	mode: Option<&str>,
	prompts: &[String],
) -> Result<Exercised, Error> {
	let conversation = Conversation::run(agent.launch()?, options, working_directory, mode, prompts).await?;
	let session_id = conversation.new_session.session_id.clone();

	let (listing, replay) = connect(agent.launch()?, options, async |peer| {
		let initialize = peer.initialize().await?;
		let capabilities = &initialize.agent_capabilities;

		let listing =
			list(&peer, capabilities.session_capabilities.list.is_some(), working_directory, &session_id).await;

		let replay = load(&peer, capabilities.load_session, working_directory, &session_id).await;

		return Ok((listing, replay));
	})
	.await?;

	return Ok(Exercised { conversation, listing, replay });
}

async fn list(peer: &Peer, advertised: bool, working_directory: &Path, session_id: &SessionId) -> Probe<Listing> {
	if !advertised {
		return Probe::NotAdvertised;
	}

	return match peer.list_sessions(working_directory).await {
		Ok(sessions) => {
			let count = sessions.len();
			let session = sessions.into_iter().find(|session| return &session.session_id == session_id);

			Probe::Done(Listing { session, count })
		}
		Err(error) => Probe::Failed(error.to_string()),
	};
}

async fn load(
	peer: &Peer,
	advertised: bool,
	working_directory: &Path,
	session_id: &SessionId,
) -> Probe<Vec<SessionUpdate>> {
	if !advertised {
		return Probe::NotAdvertised;
	}

	// What came before is not part of the replay.
	drop(peer.take_events());

	return match peer.load_session(session_id, working_directory).await {
		Ok(()) => Probe::Done(updates(peer.take_events())),
		Err(error) => Probe::Failed(error.to_string()),
	};
}

fn updates(events: Vec<Event>) -> Vec<SessionUpdate> {
	return events
		.into_iter()
		.filter_map(|event| {
			return match event {
				Event::Update(update) => Some(update),
				Event::Permission(_) => None,
			};
		})
		.collect();
}
