use std::env;
use std::ffi::OsString;
use std::path::PathBuf;

/// The default path of the configuration file (D-0076):
/// `$XDG_CONFIG_HOME/jade/config.toml`, or `~/.config/jade/config.toml`.
///
/// Returns `None` when neither `XDG_CONFIG_HOME` nor `HOME` is usable.
#[must_use]
pub fn default_configuration_path() -> Option<PathBuf> {
	let directory = resolve(env::var_os("XDG_CONFIG_HOME"), env::var_os("HOME"), ".config")?;

	return Some(directory.join("config.toml"));
}

/// The default path of the state directory (D-0076): `$XDG_STATE_HOME/jade`,
/// or `~/.local/state/jade`.
///
/// Returns `None` when neither `XDG_STATE_HOME` nor `HOME` is usable.
#[must_use]
pub fn default_state_directory() -> Option<PathBuf> {
	return resolve(env::var_os("XDG_STATE_HOME"), env::var_os("HOME"), ".local/state");
}

/// Follows the XDG rule that a relative or empty variable is ignored.
pub(super) fn resolve(variable: Option<OsString>, home: Option<OsString>, home_subdirectory: &str) -> Option<PathBuf> {
	let base = variable.map(PathBuf::from).filter(|path| path.is_absolute()).or_else(|| {
		return home
			.map(PathBuf::from)
			.filter(|path| path.is_absolute())
			.map(|home| home.join(home_subdirectory));
	})?;

	return Some(base.join("jade"));
}
