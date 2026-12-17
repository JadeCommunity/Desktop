use super::ConfigurationError;
use super::environment::validate_name;
use serde::Deserialize;
use std::collections::BTreeMap;

/// An agent that the person declares, with the fields of D-0044.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentConfiguration {
	/// Stable identifier of the agent.
	pub identifier: String,

	/// Name shown to the person.
	pub name: String,

	/// The program to run. The host searches its PATH when it has no slash.
	pub program: String,

	/// Arguments for the program.
	#[serde(default)]
	pub arguments: Vec<String>,

	/// Environment variables for this agent only.
	#[serde(default)]
	pub environment: BTreeMap<String, String>,

	/// Variable of the agent's configuration folder, such as `CODEX_HOME` (D-0036).
	pub configuration_variable: Option<String>,

	/// Icon of the agent.
	pub icon: Option<String>,

	/// Shown when the program is missing.
	pub install_hint: Option<String>,
}

impl AgentConfiguration {
	pub(crate) fn validate(&self, index: usize) -> Result<(), ConfigurationError> {
		let required = [("identifier", &self.identifier), ("name", &self.name), ("program", &self.program)];

		for (field, value) in required {
			if value.trim().is_empty() {
				return Err(ConfigurationError::invalid(
					format!("agents[{index}].{field}"),
					"the value cannot be empty",
				));
			}
		}

		for name in self.environment.keys() {
			validate_name(&format!("agents[{index}].environment.{name}"), name)?;
		}

		if let Some(variable) = &self.configuration_variable {
			validate_name(&format!("agents[{index}].configuration_variable"), variable)?;
		}

		return Ok(());
	}
}
