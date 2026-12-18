use jade_client::ConnectionState as ClientState;

use super::HostFailure;
use crate::shell::ConnectionState;

/// What the application knows about its host, besides the state of the client.
#[derive(Debug, Default)]
pub struct Progress {
	/// The application started a host, or tried to.
	launched: bool,

	/// The client reached a host at some point.
	connected_once: bool,

	failure: Option<HostFailure>,
}

impl Progress {
	/// Takes in a state of the client. Returns `true` when the application has to start a host now: the first
	/// attempt to reach one failed, and the application has not started one.
	pub fn observe(&mut self, state: &ClientState) -> bool {
		if matches!(state, ClientState::Connected) {
			self.connected_once = true;
			self.failure = None;

			return false;
		}

		// A failed attempt count of zero is a connection that was just lost, which means a host ran.
		let ClientState::Reconnecting { failed_attempts, .. } = state else {
			return false;
		};

		if *failed_attempts == 0 || self.launched || self.connected_once {
			return false;
		}

		self.launched = true;

		return true;
	}

	/// The host that the application started ended. It counts as a failure to start when the client never
	/// reached a host, and otherwise the client's own state tells that the host went away.
	pub fn record(&mut self, failure: HostFailure) {
		if !self.connected_once {
			self.failure = Some(failure);
		}
	}

	/// What the shell shows for the state of the client.
	#[must_use]
	pub fn display(&self, state: &ClientState) -> ConnectionState {
		return match state {
			ClientState::Connected => ConnectionState::Connected,
			ClientState::VersionNotSupported(error) => {
				ConnectionState::VersionNotSupported { application: error.client, host: error.host }
			}
			ClientState::Connecting | ClientState::Reconnecting { .. } => match &self.failure {
				Some(failure) => ConnectionState::HostDidNotStart {
					reason: failure.reason.clone(),
					log_file: failure.log_file.clone(),
				},
				None if self.connected_once => ConnectionState::Reconnecting,
				None => ConnectionState::Connecting,
			},
		};
	}
}
