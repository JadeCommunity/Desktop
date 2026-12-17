use super::HostEnvironment;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

impl HostEnvironment {
	/// The folders of `PATH`, in order.
	#[must_use]
	pub fn search_path(&self) -> Vec<PathBuf> {
		return self
			.variables()
			.get("PATH")
			.map_or_default(|path| return std::env::split_paths(OsStr::new(path)).collect());
	}

	/// Finds an executable program the way a shell does: a name with a slash
	/// is taken as a path, any other name is searched in `PATH`.
	#[must_use]
	pub fn find_program(&self, program: &str) -> Option<PathBuf> {
		if program.contains('/') {
			return is_executable(Path::new(program)).then(|| return PathBuf::from(program));
		}

		return self
			.search_path()
			.into_iter()
			.filter(|folder| return !folder.as_os_str().is_empty())
			.map(|folder| return folder.join(program))
			.find(|candidate| return is_executable(candidate));
	}
}

fn is_executable(path: &Path) -> bool {
	return path
		.metadata()
		.is_ok_and(|metadata| return metadata.is_file() && metadata.permissions().mode() & 0o111 != 0);
}
