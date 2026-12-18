use super::agent::AgentDeclaration;
use super::driver::SessionLaunch;
use super::manifest::Manifest;
use super::setting::RESERVED_SETTING_KEYS;
use super::setting::Setting;
use super::setting::SettingValue;
use crate::configuration::PluginConfiguration;
use crate::configuration::is_valid_variable_name;
use crate::environment::HostEnvironment;
use std::collections::BTreeMap;
use std::path::PathBuf;
use thiserror::Error;

/// Something in the configuration file that the host cannot use. The host
/// keeps running, the setting takes its default, and the problem goes to the
/// host's status (D-0085).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SettingsProblem {
	/// The file has settings for a plugin that is not loaded.
	#[error("the configuration has settings for the plugin {plugin}, and no loaded plugin has that identifier")]
	UnknownPlugin { plugin: String },

	/// The file sets a key that the plugin does not declare.
	#[error("the configuration sets {key}, and the plugin {plugin} does not declare a setting with that key")]
	UnknownSetting { plugin: String, key: String },

	/// The file sets a standard setting of an agent for a plugin that does not
	/// have exactly one agent. D-0085 leaves open how the standard settings are
	/// named for several agents.
	#[error(
		"the configuration sets {key}, a standard setting of an agent, and the plugin {plugin} declares {agents} \
		 agents; the standard settings exist only for a plugin with one agent"
	)]
	AmbiguousAgent { plugin: String, key: String, agents: usize },

	/// The value of a setting is not valid, so the setting takes its default.
	#[error("the setting {key} of the plugin {plugin} takes its default, because its value is not valid: {reason}")]
	InvalidValue { plugin: String, key: String, reason: String },
}

/// The three settings that every plugin with an agent has, without declaring
/// them (D-0085).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StandardSettings {
	/// The program that starts the agent, instead of the one in the manifest.
	pub program: Option<String>,

	/// Arguments that go after the ones of the plugin.
	pub arguments: Vec<String>,

	/// Variables for this agent only. They win over the ones of the manifest.
	pub environment: BTreeMap<String, String>,
}

/// The settings of one plugin: each declared setting with the value from the
/// configuration file or its default, and the standard settings of its agent.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginSettings {
	entries: Vec<(Setting, SettingValue)>,
	standard: StandardSettings,
	problems: Vec<SettingsProblem>,
}

impl PluginSettings {
	/// The settings of a plugin whose configuration says nothing.
	#[must_use]
	pub fn defaults(manifest: &Manifest) -> Self {
		return Self::resolve(manifest, None);
	}

	/// Gives each setting of `manifest` its value from `configuration`, or its
	/// default when there is none or the value is not valid. Each value that
	/// the host cannot use goes to [`problems`](Self::problems).
	#[must_use]
	pub fn resolve(manifest: &Manifest, configuration: Option<&PluginConfiguration>) -> Self {
		let plugin = manifest.identifier.as_str();
		let mut problems = Vec::new();
		let mut standard = StandardSettings::default();

		let empty = BTreeMap::new();
		let supplied = configuration.map_or(&empty, |configuration| return &configuration.settings);

		let mut entries = Vec::with_capacity(manifest.settings.len());

		for setting in &manifest.settings {
			let value = supplied.get(&setting.key).map_or_else(
				|| return setting.default.clone(),
				|value| {
					return setting.kind.check(value).unwrap_or_else(|reason| {
						problems.push(SettingsProblem::InvalidValue {
							plugin: plugin.to_owned(),
							key: setting.key.clone(),
							reason,
						});

						return setting.default.clone();
					});
				},
			);

			entries.push((setting.clone(), value));
		}

		for (key, value) in supplied {
			if manifest.settings.iter().any(|setting| return setting.key == *key) {
				continue;
			}

			if !RESERVED_SETTING_KEYS.contains(&key.as_str()) {
				problems.push(SettingsProblem::UnknownSetting { plugin: plugin.to_owned(), key: key.clone() });

				continue;
			}

			match manifest.agents.len() {
				0 => problems.push(SettingsProblem::UnknownSetting { plugin: plugin.to_owned(), key: key.clone() }),
				1 => {
					if let Err(reason) = standard.set(key, value) {
						problems.push(SettingsProblem::InvalidValue {
							plugin: plugin.to_owned(),
							key: key.clone(),
							reason,
						});
					}
				}
				agents => problems.push(SettingsProblem::AmbiguousAgent {
					plugin: plugin.to_owned(),
					key: key.clone(),
					agents,
				}),
			}
		}

		return Self { entries, standard, problems };
	}

	/// The declared settings, in the order of the manifest, each with its value.
	pub fn iter(&self) -> impl Iterator<Item = (&Setting, &SettingValue)> {
		return self.entries.iter().map(|(setting, value)| return (setting, value));
	}

	/// The value of the setting with this key.
	#[must_use]
	pub fn get(&self, key: &str) -> Option<&SettingValue> {
		return self
			.entries
			.iter()
			.find(|(setting, _)| return setting.key == key)
			.map(|(_, value)| return value);
	}

	/// The standard settings of the plugin's agent. They are empty for a plugin
	/// that does not declare exactly one agent.
	#[must_use]
	pub const fn standard(&self) -> &StandardSettings {
		return &self.standard;
	}

	/// What was wrong in the configuration of this plugin.
	#[must_use]
	pub fn problems(&self) -> &[SettingsProblem] {
		return &self.problems;
	}

	/// The program that the plugin runs when it asks for the program of its
	/// agent by name, as `(name in the manifest, program to run)`. Nothing when
	/// the configuration does not change the program.
	pub(super) fn program_replacement(&self, manifest: &Manifest) -> Option<(String, String)> {
		let program = self.standard.program.as_ref()?;
		let agent = manifest.agents.first()?;

		return Some((agent.program.clone(), program.clone()));
	}
}

impl StandardSettings {
	fn set(&mut self, key: &str, value: &toml::Value) -> Result<(), String> {
		match key {
			"program" => {
				let program = value.as_str().ok_or_else(|| return expected("a text", value))?;

				if program.trim().is_empty() {
					return Err("the program cannot be empty".to_owned());
				}

				self.program = Some(program.to_owned());
			}
			"arguments" => {
				let list = value.as_array().ok_or_else(|| return expected("a list of texts", value))?;

				self.arguments = list
					.iter()
					.map(|argument| return argument.as_str().map(str::to_owned))
					.collect::<Option<_>>()
					.ok_or_else(|| return "every argument must be a text".to_owned())?;
			}
			"environment" => {
				let table = value.as_table().ok_or_else(|| return expected("a table of texts", value))?;
				let mut variables = BTreeMap::new();

				for (name, variable) in table {
					if !is_valid_variable_name(name) {
						return Err(format!("{name:?} cannot be the name of a variable"));
					}

					let variable = variable
						.as_str()
						.ok_or_else(|| return format!("the variable {name} must be a text"))?;

					variables.insert(name.clone(), variable.to_owned());
				}

				self.environment = variables;
			}
			other => return Err(format!("{other} is not a standard setting")),
		}

		return Ok(());
	}
}

fn expected(description: &str, found: &toml::Value) -> String {
	return format!("expected {description}, found a {}", found.type_str());
}

/// What starts an agent: the program, its arguments and the variables of the
/// agent. The host's environment (D-0043) comes under the variables.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentLaunch {
	/// The program. The host searches its PATH when it has no slash.
	pub program: String,

	/// The arguments of the plugin, then the ones of the person.
	pub arguments: Vec<String>,

	/// The variables of the manifest, with the ones of the person on top.
	pub environment: BTreeMap<String, String>,
}

impl AgentLaunch {
	/// Works out what starts `agent`, from its declaration and the standard
	/// settings of its plugin.
	#[must_use]
	pub fn new(agent: &AgentDeclaration, standard: &StandardSettings) -> Self {
		let mut arguments = agent.arguments.clone();
		arguments.extend(standard.arguments.iter().cloned());

		let mut environment = agent.environment.clone();
		environment.extend(
			standard
				.environment
				.iter()
				.map(|(name, value)| return (name.clone(), value.clone())),
		);

		return Self {
			program: standard.program.clone().unwrap_or_else(|| return agent.program.clone()),
			arguments,
			environment,
		};
	}

	/// Works out what starts `agent` for one session. The arguments and the
	/// variables that the driver returned in `session` go between those of the
	/// manifest and those of the person (D-0085).
	#[must_use]
	pub fn for_session(agent: &AgentDeclaration, standard: &StandardSettings, session: &SessionLaunch) -> Self {
		let mut arguments =
			Vec::with_capacity(agent.arguments.len() + session.arguments.len() + standard.arguments.len());
		arguments.extend(agent.arguments.iter().cloned());
		arguments.extend(session.arguments.iter().cloned());
		arguments.extend(standard.arguments.iter().cloned());

		let mut environment = agent.environment.clone();

		for variables in [&session.environment, &standard.environment] {
			environment.extend(variables.iter().map(|(name, value)| return (name.clone(), value.clone())));
		}

		return Self {
			program: standard.program.clone().unwrap_or_else(|| return agent.program.clone()),
			arguments,
			environment,
		};
	}

	/// Looks for the program the way the host does for an agent (D-0043).
	#[must_use]
	pub fn availability(&self, environment: &HostEnvironment) -> Availability {
		if let Some(path) = environment.find_program(&self.program) {
			return Availability::Found(path);
		}

		if self.program.contains('/') {
			return Availability::Missing { searched: vec![PathBuf::from(&self.program)] };
		}

		return Availability::Missing { searched: environment.search_path() };
	}
}

/// Whether the program of an agent is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
	/// The program is an executable file at this path.
	Found(PathBuf),

	/// The program is not there. `searched` is the path of the program when it
	/// has a slash, and the folders of the host's PATH otherwise.
	Missing { searched: Vec<PathBuf> },
}
