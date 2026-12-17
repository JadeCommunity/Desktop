use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// A failure to open the local socket.
#[derive(Debug, Error)]
pub enum SocketError {
	/// The path does not fit in the address of a Unix socket.
	#[error(
		"the socket path {} has {length} bytes, and the operating system allows {maximum}; use a shorter state directory",
		path.display()
	)]
	PathTooLong { path: PathBuf, length: usize, maximum: usize },

	/// A host already listens on the socket.
	#[error("another host already listens on {}", path.display())]
	AlreadyListening { path: PathBuf },

	/// The path holds a file that is not a socket, so the host keeps it.
	#[error("{} exists and is not a socket", path.display())]
	NotASocket { path: PathBuf },

	/// The socket could not be created or prepared.
	#[error("{}: {source}", path.display())]
	Io {
		path: PathBuf,
		#[source]
		source: io::Error,
	},
}
