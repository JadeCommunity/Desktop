use super::ConfigurationError;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Changes to the environment that agents receive (D-0043).
///
/// The host applies them to the captured environment in this order: `remove`,
/// `add`, `replace`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentChanges {
	/// Variables to set when the environment does not have them.
	#[serde(default)]
	pub add: BTreeMap<String, String>,

	/// Variables to set whether or not the environment has them.
	#[serde(default)]
	pub replace: BTreeMap<String, String>,

	/// Names of variables to remove.
	#[serde(default)]
	pub remove: Vec<String>,
}

impl EnvironmentChanges {
	/// Applies the changes to `environment`.
	pub fn apply(&self, environment: &mut BTreeMap<String, String>) {
		for name in &self.remove {
			environment.remove(name);
		}

		for (name, value) in &self.add {
			environment.entry(name.clone()).or_insert_with(|| value.clone());
		}

		for (name, value) in &self.replace {
			environment.insert(name.clone(), value.clone());
		}
	}

	pub(super) fn validate(&self) -> Result<(), ConfigurationError> {
		for name in self.add.keys() {
			validate_name(&format!("environment.add.{name}"), name)?;
		}

		for name in self.replace.keys() {
			validate_name(&format!("environment.replace.{name}"), name)?;
		}

		for (index, name) in self.remove.iter().enumerate() {
			validate_name(&format!("environment.remove[{index}]"), name)?;
		}

		return Ok(());
	}
}

/// Whether `name` can name an environment variable: it is not empty and has no
/// `=` or null character.
pub fn is_valid_variable_name(name: &str) -> bool {
	return !(name.is_empty() || name.contains('=') || name.contains('\0'));
}

pub(super) fn validate_name(key: &str, name: &str) -> Result<(), ConfigurationError> {
	if !is_valid_variable_name(name) {
		return Err(ConfigurationError::invalid(
			key,
			"a variable name cannot be empty or contain '=' or a null character",
		));
	}

	return Ok(());
}
