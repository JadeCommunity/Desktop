use super::StateError;
use super::secure;
use std::fs::File;
use std::fs::OpenOptions;
use std::fs::TryLockError;
use std::io::ErrorKind;
use std::path::Path;

/// The name of the lock file in the state directory.
pub const LOCK_FILE_NAME: &str = "host.lock";

/// The right to run the host of one state directory.
///
/// The operating system holds the lock for the open file, so it goes away
/// when this value is dropped and when the process ends, however it ends. A
/// host that crashed leaves a lock file behind and no lock.
///
/// Take it before anything else touches the directory, and drop it after the
/// socket is closed, so that the next host never meets the socket of this one.
#[derive(Debug)]
pub struct HostLock {
	_file: File,
}

impl HostLock {
	/// Creates the state directory when it is missing, with the mode that
	/// [`StateDirectory::open`](super::StateDirectory::open) gives it, and takes
	/// an exclusive lock on the lock file inside it. This does not wait.
	///
	/// # Errors
	///
	/// Returns [`StateError::HostRunning`] when another process holds the lock,
	/// and an error when the directory or the file cannot be made or locked.
	pub fn acquire(directory: &Path) -> Result<Self, StateError> {
		secure(directory)?;

		let path = directory.join(LOCK_FILE_NAME);

		let file = OpenOptions::new()
			.create(true)
			.write(true)
			.truncate(false)
			.open(&path)
			.map_err(|source| StateError::io(&path, source))?;

		return match file.try_lock() {
			Ok(()) => Ok(Self { _file: file }),
			Err(TryLockError::WouldBlock) => Err(StateError::HostRunning { path }),
			Err(TryLockError::Error(source)) => Err(StateError::io(&path, source)),
		};
	}

	/// Tells whether a process holds the lock of the state directory, which is
	/// the case from the start of a host until it ends. A directory without a
	/// lock file has no host.
	///
	/// The check takes a shared lock for an instant, so a host that starts in
	/// that instant finds the lock taken and stops. Call it only after the
	/// host did not answer.
	///
	/// # Errors
	///
	/// Returns an error when the lock file exists and cannot be opened or locked.
	pub fn is_held(directory: &Path) -> Result<bool, StateError> {
		let path = directory.join(LOCK_FILE_NAME);

		let file = match File::open(&path) {
			Ok(file) => file,
			Err(source) if source.kind() == ErrorKind::NotFound => return Ok(false),
			Err(source) => return Err(StateError::io(&path, source)),
		};

		return match file.try_lock_shared() {
			Ok(()) => Ok(false),
			Err(TryLockError::WouldBlock) => Ok(true),
			Err(TryLockError::Error(source)) => Err(StateError::io(&path, source)),
		};
	}
}
