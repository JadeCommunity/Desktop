use super::StateError;
use std::io;
use std::path::Path;

/// The version of the state directory that this host writes.
pub const CURRENT_VERSION: u32 = 1;

/// The migrations of this host. Version 1 is the first, so there are none.
pub(super) const MIGRATIONS: &[Migration] = &[];

/// A step that takes the state directory from version `from` to `from + 1`.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
	/// The version the step starts from.
	pub from: u32,

	/// Changes the databases in the directory.
	pub apply: fn(&Path) -> io::Result<()>,
}

pub(super) fn run(directory: &Path, from: u32, to: u32, migrations: &[Migration]) -> Result<(), StateError> {
	for version in from..to {
		let migration = migrations
			.iter()
			.find(|migration| migration.from == version)
			.ok_or(StateError::MissingMigration { from: version })?;

		(migration.apply)(directory).map_err(|source| StateError::Migration { from: version, source })?;
	}

	return Ok(());
}
