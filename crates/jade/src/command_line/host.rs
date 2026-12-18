//! Finding the host of a state directory, for the commands that talk to a
//! running host.

use super::HostError;
use jade_host::state::HostLock;
use jade_protocol::location::socket_path_in;
use std::io;
use std::io::ErrorKind;
use std::io::Write;
use std::path::Path;
use std::time::Duration;
use tokio::net::UnixStream;
use tokio::time::sleep;

/// How long the host has to answer. A host that is still loading its plugins
/// answers once it serves, and loading takes a few seconds.
pub(super) const PATIENCE: Duration = Duration::from_secs(30);

/// How long to wait before looking again for a host that is starting.
const RETRY_INTERVAL: Duration = Duration::from_millis(50);

/// The host of a state directory, as a command finds it.
pub(super) enum Host {
	/// Nothing listens on the socket, and no process holds the lock of the
	/// state directory.
	Absent,

	/// A host listens on the socket.
	Serving { connection: UnixStream },
}

/// Connects to the host of a state directory.
///
/// A host takes the lock of the state directory before it binds the socket.
/// While the lock is held and nothing listens yet, the host is starting, so
/// this waits for it and ends only at the limit of the caller.
pub(super) async fn find(state_directory: &Path) -> Result<Host, HostError> {
	let socket = socket_path_in(state_directory);
	let mut announced = false;

	loop {
		match UnixStream::connect(&socket).await {
			Ok(connection) => return Ok(Host::Serving { connection }),
			Err(source) if matches!(source.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
				if !HostLock::is_held(state_directory)? {
					return Ok(Host::Absent);
				}

				if !announced {
					announced = true;
					let _ = writeln!(
						io::stderr().lock(),
						"jade: the host for the state directory {} is starting; waiting for it",
						state_directory.display()
					);
				}

				sleep(RETRY_INTERVAL).await;
			}
			Err(source) => return Err(HostError::Connection { socket, source }),
		}
	}
}
