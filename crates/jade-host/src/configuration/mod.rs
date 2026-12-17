//! The host's TOML configuration file (D-0027).

use serde::Deserialize;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;

pub use self::agent::AgentConfiguration;
pub use self::environment::EnvironmentChanges;
pub use self::error::ConfigurationError;
pub use self::paths::default_configuration_path;
pub use self::paths::default_state_directory;

mod agent;
mod environment;
mod error;
mod paths;

#[cfg(test)]
mod tests;

/// The parsed and validated configuration of the host.
///
/// Every key is optional. An empty file and a missing default file both give
/// [`Configuration::default`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
	/// Changes to the environment that agents receive (D-0043).
	#[serde(default)]
	pub environment: EnvironmentChanges,

	/// Agents the person declares, run through the generic ACP plugin (D-0044).
	#[serde(default)]
	pub agents: Vec<AgentConfiguration>,
}

impl Configuration {
	/// Loads the configuration.
	///
	/// With `path` set, the file must exist. Without it, the file at the
	/// default path (D-0076) is optional, and a missing file gives the
	/// defaults.
	///
	/// # Errors
	///
	/// Returns an error when the file cannot be read, when a key is unknown or
	/// has a value of the wrong type, or when a value is not valid.
	pub fn load(path: Option<&Path>) -> Result<Self, ConfigurationError> {
		if let Some(path) = path {
			return Self::load_file(path);
		}

		let Some(path) = default_configuration_path() else {
			return Ok(Self::default());
		};

		return match Self::load_file(&path) {
			Err(ConfigurationError::Read { source, .. }) if source.kind() == ErrorKind::NotFound => Ok(Self::default()),
			result => result,
		};
	}

	/// Parses and validates configuration text.
	///
	/// # Errors
	///
	/// Returns an error when a key is unknown or has a value of the wrong type,
	/// or when a value is not valid.
	pub fn parse(text: &str) -> Result<Self, ConfigurationError> {
		let configuration: Self = toml::from_str(text)
			.map_err(|error| ConfigurationError::Parse { path: PathBuf::new(), detail: error.to_string() })?;

		configuration.validate()?;

		return Ok(configuration);
	}

	fn load_file(path: &Path) -> Result<Self, ConfigurationError> {
		let text =
			fs::read_to_string(path).map_err(|source| ConfigurationError::Read { path: path.to_path_buf(), source })?;

		return Self::parse(&text).map_err(|error| error.in_file(path.to_path_buf()));
	}

	fn validate(&self) -> Result<(), ConfigurationError> {
		self.environment.validate()?;

		for (index, agent) in self.agents.iter().enumerate() {
			agent.validate(index)?;

			let duplicate = self.agents[..index]
				.iter()
				.any(|earlier| earlier.identifier == agent.identifier);

			if duplicate {
				return Err(ConfigurationError::invalid(
					format!("agents[{index}].identifier"),
					format!("the identifier {:?} is already used by another agent", agent.identifier),
				));
			}
		}

		return Ok(());
	}
}
