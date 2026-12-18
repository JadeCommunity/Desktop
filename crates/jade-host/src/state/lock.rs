use super::StateError;
use super::secure;
use std::fs::File;
use std::fs::OpenOptions;
use std::fs::TryLockError;
use std::io::ErrorKind;
use std::path::Path;
use std::thread;
use std::time::Duration;
use std::time::Instant;

/// The name of the lock file in the state directory.
pub const LOCK_FILE_NAME: &str = "host.lock";

/// How long a host waits for a lock that no host holds. A status check holds
/// it for a few microseconds, so a lock that stays taken this long belongs to
/// a process that is not part of Jade.
const SHARED_LOCK_LIMIT: Duration = Duration::from_secs(5);

/// How long a host waits before it tries the lock again.
const RETRY_INTERVAL: Duration = Duration::from_millis(1);

/// The right to run the host of one state directory.
///
/// Dropping this value unlocks the file. The operating system also releases
/// the lock when the process ends, however it ends, so a host that crashed
/// leaves a lock file behind and no lock.
///
/// Take it before anything else touches the directory, and drop it after the
/// socket is closed, so that the next host never meets the socket of this one.
#[derive(Debug)]
pub struct HostLock {
	file: File,
}

impl Drop for HostLock {
	fn drop(&mut self) {
		// A program that another thread starts at this moment holds a copy of
		// the open file until it calls exec, and closing the file leaves the
		// lock with that copy. If unlocking fails, the lock still goes away
		// once the last copy is closed.
		let _ = self.file.unlock();
	}
}

impl HostLock {
	/// Creates the state directory when it is missing, with the mode that
	/// [`StateDirectory::open`](super::StateDirectory::open) gives it, and takes
	/// an exclusive lock on the lock file inside it.
	///
	/// This does not wait for another host. A status check holds a shared lock
	/// for an instant (see [`is_held`](Self::is_held)), so while the lock is
	/// taken and no host holds it, this tries again for up to five seconds.
	///
	/// # Errors
	///
	/// Returns [`StateError::HostRunning`] when another host holds the lock,
	/// [`StateError::SharedLockHeld`] when a shared lock stays for five
	/// seconds, and an error when the directory or the file cannot be made or
	/// locked.
	pub fn acquire(directory: &Path) -> Result<Self, StateError> {
		secure(directory)?;

		let path = directory.join(LOCK_FILE_NAME);

		let file = OpenOptions::new()
			.create(true)
			.write(true)
			.truncate(false)
			.open(&path)
			.map_err(|source| StateError::io(&path, source))?;

		let deadline = Instant::now() + SHARED_LOCK_LIMIT;

		loop {
			match file.try_lock() {
				Ok(()) => return Ok(Self { file }),
				Err(TryLockError::WouldBlock) => {}
				Err(TryLockError::Error(source)) => return Err(StateError::io(&path, source)),
			}

			if Self::is_held(directory)? {
				return Err(StateError::HostRunning { path });
			}

			if Instant::now() >= deadline {
				return Err(StateError::SharedLockHeld { path, seconds: SHARED_LOCK_LIMIT.as_secs() });
			}

			thread::sleep(RETRY_INTERVAL);
		}
	}

	/// Tells whether a host holds the lock of the state directory, which is the
	/// case from the start of a host until it ends. A directory without a lock
	/// file has no host.
	///
	/// The check takes a shared lock for an instant. Only a host holds the lock
	/// exclusively, so a shared lock that another process holds does not count,
	/// and a host that starts in that instant tries the lock again.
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
