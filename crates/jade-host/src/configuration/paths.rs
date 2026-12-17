use jade_protocol::location::xdg_directory;
use std::env;
use std::path::PathBuf;

/// The default path of the configuration file (D-0076):
/// `$XDG_CONFIG_HOME/jade/config.toml`, or `~/.config/jade/config.toml`.
///
/// Returns `None` when neither `XDG_CONFIG_HOME` nor `HOME` is usable.
#[must_use]
pub fn default_configuration_path() -> Option<PathBuf> {
	let directory = xdg_directory(env::var_os("XDG_CONFIG_HOME"), env::var_os("HOME"), ".config")?;

	return Some(directory.join("config.toml"));
}
