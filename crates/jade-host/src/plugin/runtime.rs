use super::bindings::ServerEntry;
use super::bindings::jade::host::programs;
use super::epoch::TICK;
use super::error::CallError;
use super::error::LoadError;
use super::limits::MemoryLimiter;
use super::limits::PluginLimits;
use super::loaded::AgentStatus;
use super::manifest::Interface;
use super::manifest::Manifest;
use super::programs::ProgramAccess;
use std::fs;
use std::path::Path;
use wasmtime::Engine;
use wasmtime::Store;
use wasmtime::Trap;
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
	pub(super) fn load(engine: &Engine, folder: &Path, manifest: &Manifest) -> Result<Option<Self>, LoadError> {
		let Some(relative) = &manifest.component else {
			return Ok(None);
		};

		let path = folder.join(relative);
		let bytes = fs::read(&path).map_err(|source| LoadError::ReadComponent { path: path.clone(), source })?;

		let component = Component::new(engine, bytes)
			.map_err(|error| LoadError::CompileComponent { path, detail: format!("{error:#}") })?;

		check_imports(engine, &component, manifest)?;

		let mut linker = Linker::new(engine);

		wasmtime_wasi::p2::add_to_linker_sync(&mut linker).map_err(|error| return link_error(&error))?;

		if manifest.interfaces.contains(&Interface::Programs) {
			programs::add_to_linker::<PluginState, HasSelf<ProgramAccess>>(&mut linker, |state| {
				return &mut state.programs;
			})
			.map_err(|error| return link_error(&error))?;
		}

		return Ok(Some(Self { engine: engine.clone(), component, linker }));
	}

	/// Creates an instance under `limits`.
	pub(super) fn start(&self, state: PluginState, limits: &PluginLimits) -> Result<Running, CallError> {
		let mut store = Store::new(&self.engine, state);

		store.limiter(|state| return &mut state.limiter);
		store.epoch_deadline_trap();
		arm(&mut store, limits);

		return match ServerEntry::instantiate(&mut store, &self.component, &self.linker) {
			Ok(entry) => Ok(Running { store, entry }),
			Err(error) => {
				let failure = classify(&error, store.data(), limits);

				Err(match failure {
					CallError::Trapped { detail } => CallError::Instantiate { detail },
					other => other,
				})
			}
		};
	}
}

/// An instance of a plugin and its memory. It keeps its state between calls.
pub(super) struct Running {
	store: Store<PluginState>,
	entry: ServerEntry,
}

impl Running {
	/// Calls `agents.detect` under the CPU time limit of `limits`.
	pub(super) fn detect(&mut self, agent: &str, limits: &PluginLimits) -> Result<AgentStatus, CallError> {
		arm(&mut self.store, limits);

		return match self.entry.jade_host_agents().call_detect(&mut self.store, agent) {
			Ok(status) => Ok(AgentStatus { version: status.version, signed_in: status.signed_in }),
			Err(error) => Err(classify(&error, self.store.data(), limits)),
		};
	}
}

fn arm(store: &mut Store<PluginState>, limits: &PluginLimits) {
	let ticks = limits.call_duration.as_millis().div_ceil(TICK.as_millis());

	store.set_epoch_deadline(u64::try_from(ticks).unwrap_or(u64::MAX).max(1));
}

fn classify(error: &wasmtime::Error, state: &PluginState, limits: &PluginLimits) -> CallError {
	if state.limiter.exceeded() {
		return CallError::MemoryLimit { limit: limits.memory_bytes };
	}

	if error.downcast_ref::<Trap>() == Some(&Trap::Interrupt) {
		return CallError::CpuLimit { limit: limits.call_duration };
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
