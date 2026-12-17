use super::error::SocketError;
use super::transport::Listener;
use super::transport::StreamReader;
use super::transport::StreamWriter;
use crate::state::StateDirectory;
use std::fs;
use std::io;
use std::io::ErrorKind;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixStream as BlockingUnixStream;
use std::path::Path;
use std::path::PathBuf;
use tokio::net::UnixListener;
use tokio::net::unix::OwnedReadHalf;
use tokio::net::unix::OwnedWriteHalf;

/// The name of the socket file in the state directory.
pub const SOCKET_FILE_NAME: &str = "host.sock";

/// The most bytes that the operating system accepts in the path of a Unix
/// socket, counting the terminating zero byte. macOS and the BSDs have 104,
/// Linux has 108.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
const ADDRESS_CAPACITY: usize = 104;
#[cfg(not(any(
	target_os = "macos",
	target_os = "ios",
	target_os = "freebsd",
	target_os = "openbsd",
	target_os = "netbsd"
)))]
const ADDRESS_CAPACITY: usize = 108;

/// Only the owner may read and write the socket. Connecting needs write
/// permission, so this keeps out every other user of the machine (D-0029).
const SOCKET_MODE: u32 = 0o600;

/// A Unix socket that only the host's user can open.
///
/// The file is removed when the listener is dropped.
#[derive(Debug)]
pub struct UnixSocketListener {
	listener: UnixListener,
	path: PathBuf,
}

impl UnixSocketListener {
	/// The path of the socket in a state directory.
	#[must_use]
	pub fn path_in(state: &StateDirectory) -> PathBuf {
		return state.path().join(SOCKET_FILE_NAME);
	}

	/// Listens on the socket of a state directory.
	///
	/// # Errors
	///
	/// Same as [`UnixSocketListener::bind`].
	pub fn bind_in(state: &StateDirectory) -> Result<Self, SocketError> {
		return Self::bind(Self::path_in(state));
	}

	/// Listens on `path`, and restricts the socket file to its owner.
	///
	/// A socket file that no host listens on, left by a host that crashed, is
	/// replaced. This must run inside a Tokio runtime.
	///
	/// # Errors
	///
	/// Returns an error when the path is too long for a socket address, when a
	/// host already listens on it, when it holds a file that is not a socket,
	/// or when the socket cannot be created.
	pub fn bind(path: impl Into<PathBuf>) -> Result<Self, SocketError> {
		let path = path.into();
		let length = path.as_os_str().len();

		if length >= ADDRESS_CAPACITY {
			return Err(SocketError::PathTooLong { path, length, maximum: ADDRESS_CAPACITY - 1 });
		}

		remove_stale_socket(&path)?;

		let listener = UnixListener::bind(&path).map_err(|source| SocketError::Io { path: path.clone(), source })?;

		if let Err(source) = fs::set_permissions(&path, fs::Permissions::from_mode(SOCKET_MODE)) {
			// Nobody connected yet, so the file can go. A socket with the
			// umask's permissions must not stay behind.
			let _ = fs::remove_file(&path);

			return Err(SocketError::Io { path, source });
		}

		return Ok(Self { listener, path });
	}

	/// The path of the socket.
	#[must_use]
	pub fn path(&self) -> &Path {
		return &self.path;
	}
}

impl Drop for UnixSocketListener {
	fn drop(&mut self) {
		let _ = fs::remove_file(&self.path);
	}
}

impl Listener for UnixSocketListener {
	type Reader = StreamReader<OwnedReadHalf>;
	type Writer = StreamWriter<OwnedWriteHalf>;

	async fn accept(&mut self) -> io::Result<(Self::Reader, Self::Writer)> {
		let (stream, _address) = self.listener.accept().await?;
		let (reader, writer) = stream.into_split();

		return Ok((StreamReader(reader), StreamWriter(writer)));
	}
}

/// Removes the socket file of a host that is gone, and refuses to take over
/// the socket of a host that is running.
fn remove_stale_socket(path: &Path) -> Result<(), SocketError> {
	let io_error = |source| SocketError::Io { path: path.to_path_buf(), source };

	let metadata = match fs::symlink_metadata(path) {
		Ok(metadata) => metadata,
		Err(source) if source.kind() == ErrorKind::NotFound => return Ok(()),
		Err(source) => return Err(io_error(source)),
	};

	if !metadata.file_type().is_socket() {
		return Err(SocketError::NotASocket { path: path.to_path_buf() });
	}

	return match BlockingUnixStream::connect(path) {
		Ok(_) => Err(SocketError::AlreadyListening { path: path.to_path_buf() }),
		Err(source) if matches!(source.kind(), ErrorKind::ConnectionRefused | ErrorKind::NotFound) => {
			fs::remove_file(path).map_err(io_error)
		}
		Err(source) => Err(io_error(source)),
	};
}
