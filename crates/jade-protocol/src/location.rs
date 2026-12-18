//! Where the host keeps its files, which the host and its clients both need
//! (D-0076).
//!
//! The host creates the socket, and a client opens it, so the two must agree
//! on its path. The client cannot depend on `jade-host`, which brings the
//! plugin runtime into the mobile applications (D-0031), so the definition
//! lives here, where both crates reach it.

use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::path::PathBuf;

/// The name of the socket file in the state directory.
pub const SOCKET_FILE_NAME: &str = "host.sock";

/// The name of the file that holds what a host started in the background
/// writes, in the logs folder of the state directory.
pub const LOG_FILE_NAME: &str = "host.log";

/// The folder of the logs in the state directory.
const LOGS_DIRECTORY: &str = "logs";

/// The path of the socket in a state directory.
#[must_use]
pub fn socket_path_in(state_directory: &Path) -> PathBuf {
	return state_directory.join(SOCKET_FILE_NAME);
}

/// The path of the log of a host that the application or `jade restart`
/// started in the background, in a state directory. Both append to it.
#[must_use]
pub fn host_log_path_in(state_directory: &Path) -> PathBuf {
	return state_directory.join(LOGS_DIRECTORY).join(LOG_FILE_NAME);
}

/// The default path of the state directory (D-0076): `$XDG_STATE_HOME/jade`,
/// or `~/.local/state/jade`.
///
/// Returns `None` when neither `XDG_STATE_HOME` nor `HOME` is usable.
#[must_use]
pub fn default_state_directory() -> Option<PathBuf> {
	return xdg_directory(env::var_os("XDG_STATE_HOME"), env::var_os("HOME"), ".local/state");
}

/// The default path of the socket, in the default state directory.
///
/// Returns `None` when there is no default state directory.
#[must_use]
pub fn default_socket_path() -> Option<PathBuf> {
	return default_state_directory().map(|directory| socket_path_in(&directory));
}

/// The `jade` folder of an XDG base directory: `variable` when it is an
/// absolute path, and otherwise `home_subdirectory` of the home directory.
/// XDG says to ignore a relative or empty variable.
///
/// Returns `None` when neither is usable.
#[must_use]
pub fn xdg_directory(variable: Option<OsString>, home: Option<OsString>, home_subdirectory: &str) -> Option<PathBuf> {
	let base = variable.map(PathBuf::from).filter(|path| path.is_absolute()).or_else(|| {
		return home
			.map(PathBuf::from)
			.filter(|path| path.is_absolute())
			.map(|home| home.join(home_subdirectory));
	})?;

	return Some(base.join("jade"));
}
