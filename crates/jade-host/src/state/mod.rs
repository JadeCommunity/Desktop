//! The state directory (D-0046): a version number, the logs, and the
//! profiles. A newer host migrates an older directory forward and refuses a
//! newer one.
//!
//! ```text
//! <state directory>/
//!   version
//!   logs/
//!   profiles/
//!     Default/
//!   backups/
//! ```

use std::fs;
use std::path::Path;
use std::path::PathBuf;

pub use self::error::StateError;
pub use self::logs::RotatingLog;
pub use self::migration::CURRENT_VERSION;
pub use self::migration::Migration;

mod backup;
mod error;
mod logs;
mod migration;
#[cfg(test)]
mod tests;
mod version;

/// Name of the only profile in the first milestone (D-0036).
pub const DEFAULT_PROFILE: &str = "Default";

/// How many copies made before a migration the host keeps (D-0046).
pub const BACKUP_COUNT: usize = 3;

/// An open state directory at the version of this host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateDirectory {
	path: PathBuf,
}

impl StateDirectory {
	/// Opens the state directory at `path`, creating it when it is missing.
	///
	/// # Errors
	///
	/// Returns an error when the directory is newer than this host, when a
	/// migration fails, or when a file cannot be read or written.
	pub fn open(path: impl Into<PathBuf>) -> Result<Self, StateError> {
		return Self::open_with(path, CURRENT_VERSION, migration::MIGRATIONS);
	}

	/// Opens the directory for a host at `current_version` with its
	/// `migrations`. Each migration takes the directory one version forward,
	/// so `migrations` needs one for every version below `current_version`.
	///
	/// A directory of an older version is copied first, migrated step by step,
	/// and then its version file is written. A newer directory is left alone.
	///
	/// # Errors
	///
	/// Same as [`StateDirectory::open`].
	pub fn open_with(
		path: impl Into<PathBuf>,
		current_version: u32,
		migrations: &[Migration],
	) -> Result<Self, StateError> {
		let path = path.into();

		match version::read(&path)? {
			None => {
				create_layout(&path)?;
				version::write(&path, current_version)?;
			}
			Some(found) if found > current_version => {
				return Err(StateError::NewerDirectory { path, found, supported: current_version });
			}
			Some(found) if found < current_version => {
				backup::create(&path, found)?;
				migration::run(&path, found, current_version, migrations)?;
				create_layout(&path)?;
				version::write(&path, current_version)?;
				backup::prune(&path, BACKUP_COUNT)?;
			}
			Some(_) => create_layout(&path)?,
		}

		return Ok(Self { path });
	}

	/// The path of the directory.
	#[must_use]
	pub fn path(&self) -> &Path {
		return &self.path;
	}

	/// The version recorded in the directory.
	///
	/// # Errors
	///
	/// Returns an error when the version file cannot be read or is invalid.
	pub fn version(&self) -> Result<u32, StateError> {
		return version::read(&self.path)?.ok_or_else(|| StateError::MissingVersion { path: self.path.clone() });
	}

	/// The folder of the logs.
	#[must_use]
	pub fn logs(&self) -> PathBuf {
		return self.path.join("logs");
	}

	/// The folder of a profile.
	#[must_use]
	pub fn profile(&self, name: &str) -> PathBuf {
		return self.path.join("profiles").join(name);
	}

	/// The copies made before migrations, oldest first.
	///
	/// # Errors
	///
	/// Returns an error when the folder cannot be read.
	pub fn backups(&self) -> Result<Vec<PathBuf>, StateError> {
		return backup::list(&self.path);
	}
}

fn create_layout(path: &Path) -> Result<(), StateError> {
	for directory in [path.join("logs"), path.join("profiles").join(DEFAULT_PROFILE)] {
		fs::create_dir_all(&directory).map_err(|source| StateError::io(&directory, source))?;
	}

	return Ok(());
}
