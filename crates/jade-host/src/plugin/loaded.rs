use super::error::CallError;
use super::error::LoadError;
use super::limits::PluginLimits;
use super::manifest::Manifest;
use super::manifest::SUPPORTED_HOST_API;
use super::programs::ProgramAccess;
use super::runtime::PluginState;
use super::runtime::Running;
use super::runtime::Runtime;
use super::settings::AgentLaunch;
use super::settings::PluginSettings;
use super::source::PluginFiles;
use super::source::PluginOrigin;
use crate::environment::HostEnvironment;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use tokio::sync::Mutex;
use wasmtime::Engine;

/// What a plugin found out about an agent (`agents.detect` in `wit/host.wit`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentStatus {
	/// The version of the agent, or nothing when the plugin could not read it.
	pub version: Option<String>,

	/// Whether the agent is signed in, or nothing when the plugin cannot tell.
	pub signed_in: Option<bool>,
}

/// A plugin that loaded: its manifest, and its component when it has one.
///
/// The host creates the instance on the first call and keeps it (D-0055).
/// Calls into one plugin run one at a time.
pub struct Plugin {
	manifest: Manifest,
	origin: PluginOrigin,
	limits: PluginLimits,
	environment: Arc<HostEnvironment>,
	runtime: Option<Runtime>,
	settings: PluginSettings,
	instance: Mutex<Option<Running>>,
	instantiations: AtomicU64,
}

impl Plugin {
	/// Checks `manifest` against the host and compiles the component, which
	/// it reads from `files`.
	pub(super) fn load(
		engine: &Engine,
		files: &PluginFiles,
		origin: PluginOrigin,
		manifest: Manifest,
		limits: PluginLimits,
		environment: Arc<HostEnvironment>,
	) -> Result<Self, LoadError> {
		if !manifest.targets_supported_host_api() {
			let supported: Vec<String> = SUPPORTED_HOST_API
				.iter()
				.map(|(major, minor)| return format!("{major}.{minor}.x"))
				.collect();

			return Err(LoadError::UnsupportedHostAPI {
				requested: manifest.host_api_version,
				supported: supported.join(", "),
			});
		}

		let runtime = Runtime::load(engine, files, &manifest)?;

		return Ok(Self {
			settings: PluginSettings::defaults(&manifest),
			manifest,
			origin,
			limits,
			environment,
			runtime,
			instance: Mutex::new(None),
			instantiations: AtomicU64::new(0),
		});
	}

	/// What the plugin declares.
	#[must_use]
	pub const fn manifest(&self) -> &Manifest {
		return &self.manifest;
	}

	/// The settings of the plugin: the defaults until the host reads the
	/// configuration (see `PluginHost::configure`).
	#[must_use]
	pub const fn settings(&self) -> &PluginSettings {
		return &self.settings;
	}

	/// Gives the plugin the settings that the host worked out. The plugin drops
	/// its instance, so that the next call starts one that follows them.
	pub(super) fn set_settings(&mut self, settings: PluginSettings) {
		self.settings = settings;
		*self.instance.get_mut() = None;
	}

	/// What starts the agent with this identifier, with the standard settings of
	/// the plugin applied. Nothing when the plugin does not declare the agent.
	#[must_use]
	pub fn launch(&self, agent: &str) -> Option<AgentLaunch> {
		let declaration = self
			.manifest
			.agents
			.iter()
			.find(|declaration| return declaration.identifier == agent)?;

		return Some(AgentLaunch::new(declaration, self.settings.standard()));
	}

	/// Where the plugin was loaded from.
	#[must_use]
	pub const fn origin(&self) -> &PluginOrigin {
		return &self.origin;
	}

	/// Whether the plugin comes approved. Default plugins do (D-0034).
	#[must_use]
	pub const fn is_approved(&self) -> bool {
		return self.origin.is_approved();
	}

	/// Whether the plugin has an instance in memory. It waits for a call that
	/// is running, because that call holds the instance.
	pub async fn has_instance(&self) -> bool {
		return self.instance.lock().await.is_some();
	}

	/// How many instances the host has created for the plugin. An instance
	/// that failed a call is dropped, and the next call creates another.
	#[must_use]
	pub fn instantiation_count(&self) -> u64 {
		return self.instantiations.load(Ordering::Relaxed);
	}

	/// Asks the plugin about an agent, creating the instance if there is none.
	///
	/// A call that fails drops the instance, so the next call starts a fresh
	/// one. So does a call that the host drops before it ends, for example
	/// when the caller gives up: the call holds the instance while it runs and
	/// hands it back only when it succeeds. Calls into one plugin run one at a
	/// time.
	///
	/// # Errors
	///
	/// Returns an error when the plugin has no component, when the call passes
	/// its memory or time limit, or when the plugin traps.
	pub async fn detect(&self, agent: &str) -> Result<AgentStatus, CallError> {
		let runtime = self
			.runtime
			.as_ref()
			.ok_or_else(|| return CallError::NoComponent { identifier: self.manifest.identifier.clone() })?;

		let mut slot = self.instance.lock().await;

		let mut running = match slot.take() {
			Some(running) => running,
			None => self.start(runtime).await?,
		};

		let status = running.detect(agent, &self.limits).await?;

		*slot = Some(running);
		drop(slot);

		return Ok(status);
	}

	async fn start(&self, runtime: &Runtime) -> Result<Running, CallError> {
		let mut programs = ProgramAccess::new(self.manifest.named_programs(), Arc::clone(&self.environment));

		if let Some((name, replacement)) = self.settings.program_replacement(&self.manifest) {
			programs = programs.with_replacement(name, replacement);
		}

		self.instantiations.fetch_add(1, Ordering::Relaxed);

		return runtime.start(PluginState::new(programs, &self.limits), &self.limits).await;
	}
}
