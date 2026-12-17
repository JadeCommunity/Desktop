use crate::script::StoredSession;
use agent_client_protocol::Error;
use agent_client_protocol::v1::schema::ContentChunk;
use agent_client_protocol::v1::schema::PromptRequest;
use agent_client_protocol::v1::schema::SessionId;
use agent_client_protocol::v1::schema::SessionInfo;
use agent_client_protocol::v1::schema::SessionUpdate;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;

/// The sessions of a fake agent: the stored ones of the script and the ones clients create.
#[derive(Debug)]
pub struct Sessions {
	state: Mutex<State>,
}

#[derive(Debug)]
struct State {
	created: usize,
	sessions: Vec<Session>,
}

#[derive(Debug)]
struct Session {
	identifier: SessionId,
	working_directory: PathBuf,
	title: Option<String>,
	history: Vec<SessionUpdate>,
	turns_played: usize,
}

impl Sessions {
	pub fn new(stored: &[StoredSession]) -> Self {
		let sessions = stored
			.iter()
			.map(|stored| {
				return Session {
					identifier: SessionId::new(stored.session_id.clone()),
					working_directory: stored.working_directory.clone(),
					title: stored.title.clone(),
					history: stored.history.clone(),
					turns_played: 0,
				};
			})
			.collect();

		return Self { state: Mutex::new(State { created: 0, sessions }) };
	}

	/// Starts a session and returns its identifier.
	pub fn create(&self, working_directory: PathBuf) -> SessionId {
		let mut state = self.lock();
		state.created += 1;

		let session_id = SessionId::new(format!("session-{}", state.created));
		state.sessions.push(Session {
			identifier: session_id.clone(),
			working_directory,
			title: None,
			history: Vec::new(),
			turns_played: 0,
		});

		drop(state);

		return session_id;
	}

	/// The sessions in `working_directory`, or all of them.
	pub fn list(&self, working_directory: Option<&Path>) -> Vec<SessionInfo> {
		let state = self.lock();

		return state
			.sessions
			.iter()
			.filter(|session| {
				return working_directory.is_none_or(|directory| return directory == session.working_directory);
			})
			.map(|session| {
				return SessionInfo::new(session.identifier.clone(), session.working_directory.clone())
					.title(session.title.clone());
			})
			.collect();
	}

	/// The updates that `session/load` replays.
	pub fn history(&self, session_id: &SessionId) -> Result<Vec<SessionUpdate>, Error> {
		return self.with_session(session_id, |session| return session.history.clone());
	}

	/// Takes the next turn of the session for a prompt, and returns its index.
	///
	/// The prompt becomes part of the session's history.
	pub fn begin_turn(&self, request: &PromptRequest, turn_count: usize) -> Result<usize, Error> {
		return self.with_session(&request.session_id, |session| {
			let index = session.turns_played;

			if index >= turn_count {
				return Err(Error::invalid_request().data(format!("the script has no turn {index} for the prompt")));
			}

			session.turns_played += 1;
			session.history.extend(
				request
					.prompt
					.iter()
					.cloned()
					.map(|block| return SessionUpdate::UserMessageChunk(ContentChunk::new(block))),
			);

			return Ok(index);
		})?;
	}

	/// Adds an update the agent sent to the session's history.
	pub fn record(&self, session_id: &SessionId, update: &SessionUpdate) {
		let mut state = self.lock();

		if let Some(session) = state
			.sessions
			.iter_mut()
			.find(|session| return &session.identifier == session_id)
		{
			session.history.push(update.clone());
		}
	}

	fn with_session<T>(&self, session_id: &SessionId, action: impl FnOnce(&mut Session) -> T) -> Result<T, Error> {
		let mut state = self.lock();
		let session = state
			.sessions
			.iter_mut()
			.find(|session| return &session.identifier == session_id)
			.ok_or_else(|| {
				return Error::from(agent_client_protocol::v1::schema::Error::session_not_found(session_id.clone()));
			})?;

		let result = action(session);

		drop(state);

		return Ok(result);
	}

	fn lock(&self) -> MutexGuard<'_, State> {
		// A panic while the lock is held cannot leave the state half updated, so a poisoned lock is still usable.
		return self.state.lock().unwrap_or_else(PoisonError::into_inner);
	}
}
