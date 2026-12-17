use super::bindings::ServerEntry;
use super::bindings::jade::host::programs;
use super::error::CallError;
use super::error::LoadError;
use super::limits::MemoryLimiter;
use super::limits::PluginLimits;
use super::loaded::AgentStatus;
use super::manifest::Interface;
use super::manifest::Manifest;
use super::programs::ProgramAccess;
use super::source::PluginFiles;
use tokio::time::timeout;
use wasmtime::Engine;
use wasmtime::Store;
use wasmtime::component::Component;
use wasmtime::component::HasSelf;
use wasmtime::component::Linker;
use wasmtime::component::ResourceTable;
use wasmtime_wasi::WasiCtx;
use wasmtime_wasi::WasiCtxView;
use wasmtime_wasi::WasiView;

/// What the host keeps for one running plugin instance.
pub(super) struct PluginState {
	programs: ProgramAccess,
	limiter: MemoryLimiter,
	wasi: WasiCtx,
	table: ResourceTable,
}

impl PluginState {
	pub(super) fn new(programs: ProgramAccess, limits: &PluginLimits) -> Self {
		return Self {
			programs,
			limiter: MemoryLimiter::new(limits.memory_bytes),
			// An empty context: no files, environment, arguments, network or input, and the output is discarded.
			wasi: WasiCtx::builder().build(),
			table: ResourceTable::new(),
		};
	}
}

impl WasiView for PluginState {
	fn ctx(&mut self) -> WasiCtxView<'_> {
		return WasiCtxView { ctx: &mut self.wasi, table: &mut self.table };
	}
}

/// A compiled component and the linker that holds the interfaces its manifest
/// declares. It makes instances.
pub(super) struct Runtime {
	engine: Engine,
	component: Component,
	linker: Linker<PluginState>,
}

impl Runtime {
	/// Compiles the component of `manifest` and checks what it imports.
	///
	/// Returns nothing when the manifest has no component.
	pub(super) fn load(engine: &Engine, files: &PluginFiles, manifest: &Manifest) -> Result<Option<Self>, LoadError> {
		let Some(relative) = &manifest.component else {
			return Ok(None);
		};

		let path = files.describe(relative);
		let bytes = files
			.read(relative)
			.map_err(|source| LoadError::ReadComponent { path: path.clone(), source })?;

		let component = Component::new(engine, bytes)
			.map_err(|error| LoadError::CompileComponent { path, detail: format!("{error:#}") })?;

		check_imports(engine, &component, manifest)?;

		let mut linker = Linker::new(engine);

		wasmtime_wasi::p2::add_to_linker_async(&mut linker).map_err(|error| return link_error(&error))?;

		if manifest.interfaces.contains(&Interface::Programs) {
			programs::add_to_linker::<PluginState, HasSelf<ProgramAccess>>(&mut linker, |state| {
				return &mut state.programs;
			})
			.map_err(|error| return link_error(&error))?;
		}

		return Ok(Some(Self { engine: engine.clone(), component, linker }));
	}

	/// Creates an instance under `limits`. Instantiating has the same limit by
	/// the clock as a call.
	pub(super) async fn start(&self, state: PluginState, limits: &PluginLimits) -> Result<Running, CallError> {
		let mut store = Store::new(&self.engine, state);

		store.limiter(|state| return &mut state.limiter);

		// A plugin that computes without waiting yields to the host every tick, so the limit by the clock can drop it.
		store.set_epoch_deadline(1);
		store.epoch_deadline_async_yield_and_update(1);

		let instantiated =
			timeout(limits.call_duration, ServerEntry::instantiate_async(&mut store, &self.component, &self.linker))
				.await;

		return match instantiated {
			Ok(Ok(entry)) => Ok(Running { store, entry }),
			Ok(Err(error)) => {
				let failure = classify(&error, store.data(), limits);

				Err(match failure {
					CallError::Trapped { detail } => CallError::Instantiate { detail },
					other => other,
				})
			}
			Err(_) => Err(CallError::TimeLimit { limit: limits.call_duration }),
		};
	}
}

/// An instance of a plugin and its memory. It keeps its state between calls.
pub(super) struct Running {
	store: Store<PluginState>,
	entry: ServerEntry,
}

impl Running {
	/// Calls `agents.detect` under the limit by the clock of `limits`.
	///
	/// When the limit passes, the call is dropped, and wasmtime runs no more
	/// code of the plugin for it. The instance is in an unknown state, so the
	/// caller must discard it.
	pub(super) async fn detect(&mut self, agent: &str, limits: &PluginLimits) -> Result<AgentStatus, CallError> {
		let call = self.entry.jade_host_agents().call_detect(&mut self.store, agent);

		return match timeout(limits.call_duration, call).await {
			Ok(Ok(status)) => Ok(AgentStatus { version: status.version, signed_in: status.signed_in }),
			Ok(Err(error)) => Err(classify(&error, self.store.data(), limits)),
			Err(_) => Err(CallError::TimeLimit { limit: limits.call_duration }),
		};
	}
}

fn classify(error: &wasmtime::Error, state: &PluginState, limits: &PluginLimits) -> CallError {
	if state.limiter.exceeded() {
		return CallError::MemoryLimit { limit: limits.memory_bytes };
	}

	return CallError::Trapped { detail: format!("{error:#}") };
}

/// Refuses a component that imports a host interface its manifest does not
/// declare, or anything else the host does not provide. WASI interfaces come
/// with an empty context, so they are always allowed.
fn check_imports(engine: &Engine, component: &Component, manifest: &Manifest) -> Result<(), LoadError> {
	for (name, _) in component.component_type().imports(engine) {
		if name.starts_with("wasi:") {
			continue;
		}

		let interface = name
			.strip_prefix("jade:host/")
			.map(|rest| return rest.split('@').next().unwrap_or(rest))
			.ok_or_else(|| return LoadError::UnknownImport { import: name.to_owned() })?;

		match Interface::from_name(interface) {
			Some(declared) if manifest.interfaces.contains(&declared) => {}
			Some(_) => return Err(LoadError::UndeclaredInterface { interface: interface.to_owned() }),
			None => return Err(LoadError::UnknownImport { import: name.to_owned() }),
		}
	}

	return Ok(());
}

fn link_error(error: &wasmtime::Error) -> LoadError {
	return LoadError::Link { detail: format!("{error:#}") };
}
