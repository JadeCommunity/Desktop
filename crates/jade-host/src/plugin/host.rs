use super::epoch::EpochTicker;
use super::error::CallError;
use super::error::LoadError;
use super::error::PluginHostError;
use super::limits::PluginLimits;
use super::loaded::AgentStatus;
use super::loaded::Plugin;
use super::manifest::MANIFEST_FILE_NAME;
use super::manifest::Manifest;
use crate::configuration::AgentConfiguration;
use crate::environment::HostEnvironment;
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use wasmtime::Config;
use wasmtime::Engine;

/// A plugin that did not load, and why. `jade status` shows both.
#[derive(Debug)]
pub struct PluginFailure {
	/// The folder of the plugin.
	pub folder: PathBuf,

	/// The identifier from the manifest, when the manifest was read.
	pub identifier: Option<String>,

	/// Why the plugin did not load.
	pub error: LoadError,
}

impl fmt::Display for PluginFailure {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		return write!(formatter, "{}: {}", self.folder.display(), self.error);
	}
}

/// The plugins of one folder, loaded and ready to be called.
///
/// Loading reads each manifest, checks it, and compiles the component. It
/// runs no plugin code: instances come on the first call (D-0055).
pub struct PluginHost {
	plugins: BTreeMap<String, Plugin>,
	failures: Vec<PluginFailure>,
	// Declared last, so the ticker stops after the plugins drop.
	_ticker: EpochTicker,
}

impl PluginHost {
	/// Loads every plugin in the subfolders of `directory`.
	///
	/// A plugin that does not load is not an error of the host: it goes to
	/// [`failures`](Self::failures) with its reason. `environment` gives the
	/// `PATH` that plugins search for the programs their manifests name.
	///
	/// # Errors
	///
	/// Returns an error when `directory` cannot be read or the WebAssembly
	/// engine cannot start.
	pub fn load(directory: &Path, limits: PluginLimits, environment: HostEnvironment) -> Result<Self, PluginHostError> {
		let mut configuration = Config::new();
		configuration.wasm_component_model(true).epoch_interruption(true);

		let engine = Engine::new(&configuration)
			.map_err(|error| return PluginHostError::Engine { detail: format!("{error:#}") })?;
		let ticker = EpochTicker::start(engine.clone())
			.map_err(|error| return PluginHostError::Engine { detail: error.to_string() })?;

		let read_error = |source| return PluginHostError::ReadDirectory { path: directory.to_path_buf(), source };
		let mut folders = Vec::new();

		for entry in fs::read_dir(directory).map_err(read_error)? {
			let path = entry.map_err(read_error)?.path();

			if path.is_dir() {
				folders.push(path);
			}
		}

		folders.sort();

		let environment = Arc::new(environment);
		let mut plugins = BTreeMap::new();
		let mut failures = Vec::new();

		for folder in folders {
			match load_folder(&engine, &folder, limits, &environment) {
				Ok(plugin) => {
					let identifier = plugin.manifest().identifier.clone();

					let Some(first) = plugins.get(&identifier).map(Plugin::folder) else {
						plugins.insert(identifier, plugin);

						continue;
					};

					failures.push(PluginFailure {
						error: LoadError::DuplicateIdentifier {
							identifier: identifier.clone(),
							folder: first.to_path_buf(),
						},
						identifier: Some(identifier),
						folder,
					});
				}
				Err(failure) => failures.push(failure),
			}
		}

		return Ok(Self { plugins, failures, _ticker: ticker });
	}

	/// The plugins that loaded, ordered by identifier.
	pub fn plugins(&self) -> impl Iterator<Item = &Plugin> {
		return self.plugins.values();
	}

	/// The loaded plugin with this identifier.
	#[must_use]
	pub fn plugin(&self, identifier: &str) -> Option<&Plugin> {
		return self.plugins.get(identifier);
	}

	/// The plugins that did not load, in the order of their folders.
	#[must_use]
	pub fn failures(&self) -> &[PluginFailure] {
		return &self.failures;
	}

	/// The agents that the loaded plugins declare, with the identifier of the
	/// plugin that declares each. Listing them runs no plugin.
	pub fn agents(&self) -> impl Iterator<Item = (&str, &AgentConfiguration)> {
		return self.plugins.values().flat_map(|plugin| {
			let identifier = plugin.manifest().identifier.as_str();

			return plugin.manifest().agents.iter().map(move |agent| return (identifier, agent));
		});
	}

	/// Asks a plugin about one of its agents.
	///
	/// # Errors
	///
	/// Returns an error when no loaded plugin has this identifier, or when the
	/// call fails (see [`Plugin::detect`]).
	pub async fn detect(&self, plugin: &str, agent: &str) -> Result<AgentStatus, CallError> {
		return self
			.plugins
			.get(plugin)
			.ok_or_else(|| return CallError::UnknownPlugin { identifier: plugin.to_owned() })?
			.detect(agent)
			.await;
	}
}

fn load_folder(
	engine: &Engine,
	folder: &Path,
	limits: PluginLimits,
	environment: &Arc<HostEnvironment>,
) -> Result<Plugin, PluginFailure> {
	let fail = |identifier: Option<String>, error: LoadError| {
		return PluginFailure { folder: folder.to_path_buf(), identifier, error };
	};

	let manifest = Manifest::load(&folder.join(MANIFEST_FILE_NAME)).map_err(|error| return fail(None, error.into()))?;
	let identifier = manifest.identifier.clone();

	return Plugin::load(engine, folder, manifest, limits, Arc::clone(environment))
		.map_err(|error| return fail(Some(identifier), error));
}
