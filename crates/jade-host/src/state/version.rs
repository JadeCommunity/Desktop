use super::StateError;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const FILE_NAME: &str = "version";

/// Reads the version, or `None` when the directory has no version file.
pub(super) fn read(directory: &Path) -> Result<Option<u32>, StateError> {
	let path = directory.join(FILE_NAME);
	let content = match fs::read_to_string(&path) {
		Ok(content) => content,
		Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
		Err(source) => return Err(StateError::io(&path, source)),
	};

	return content
		.trim()
		.parse()
		.map(Some)
		.map_err(|_| StateError::InvalidVersion { path, content });
}

/// Writes the version through a temporary file, so a crash leaves either the
/// old or the new number.
pub(super) fn write(directory: &Path, version: u32) -> Result<(), StateError> {
	let path = directory.join(FILE_NAME);
	let temporary = directory.join("version.temporary");

	fs::write(&temporary, format!("{version}\n")).map_err(|source| StateError::io(&temporary, source))?;

	return fs::rename(&temporary, &path).map_err(|source| StateError::io(&path, source));
}
