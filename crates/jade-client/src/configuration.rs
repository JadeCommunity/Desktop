use crate::Backoff;
use jade_protocol::SUPPORTED_VERSIONS;
use jade_protocol::VersionRange;
use jade_protocol::location::default_socket_path;
use jade_protocol::location::socket_path_in;
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

/// How long the client waits for the host to answer `initialize`.
pub const DEFAULT_HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);

/// What a client needs to find and keep a connection to a host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientConfiguration {
	/// The path of the host's socket.
	pub socket_path: PathBuf,

	/// The protocol versions that the client supports.
	pub versions: VersionRange,

	/// The wait between attempts to connect.
	pub backoff: Backoff,

	/// How long to wait for the host to answer `initialize` before the
	/// attempt counts as failed.
	pub handshake_timeout: Duration,

	/// The name that the client gives the host at `initialize`, such as the
	/// name of the application. The host stamps the client's answers to
	/// permission requests and questions with it (D-0097). `None` leaves the
	/// client without a name.
	pub name: Option<String>,
}

impl ClientConfiguration {
	/// A configuration for the socket at `socket_path`, with the versions of
	/// this build, the default waits and no name.
	#[must_use]
	pub fn new(socket_path: impl Into<PathBuf>) -> Self {
		return Self {
			socket_path: socket_path.into(),
			versions: SUPPORTED_VERSIONS,
			backoff: Backoff::default(),
			handshake_timeout: DEFAULT_HANDSHAKE_TIMEOUT,
			name: None,
		};
	}

	/// A configuration for the host whose state directory is `state_directory`.
	/// The client finds the socket in it as the host does (D-0076).
	#[must_use]
	pub fn in_state_directory(state_directory: &Path) -> Self {
		return Self::new(socket_path_in(state_directory));
	}

	/// A configuration for the host at the default location (D-0076). Returns
	/// `None` when neither `XDG_STATE_HOME` nor `HOME` is usable.
	#[must_use]
	pub fn at_default_location() -> Option<Self> {
		return default_socket_path().map(Self::new);
	}
}

#[cfg(test)]
mod tests {
	use super::ClientConfiguration;
	use jade_protocol::location::SOCKET_FILE_NAME;
	use std::path::Path;

	#[test]
	fn the_socket_of_a_state_directory_is_where_the_host_puts_it() {
		let configuration = ClientConfiguration::in_state_directory(Path::new("/state/jade"));

		assert_eq!(configuration.socket_path, Path::new("/state/jade").join(SOCKET_FILE_NAME));
	}
}
