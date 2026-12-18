use super::bindings::exports::jade::host::agents;
use super::bindings::exports::jade::host::driver;
use super::bindings::jade::host::programs;
use super::bindings::jade::host::settings;
use super::bindings::jade::host::settings::Setting;
use super::error::CallError;
use super::error::LoadError;
use super::limits::MemoryLimiter;
use super::limits::PluginLimits;
use super::manifest::Export;
use super::manifest::Interface;
use super::manifest::Manifest;
use super::programs::AgentProgram;
use super::programs::ProgramAccess;
use super::source::PluginFiles;
use tokio::time::error::Elapsed;
use tokio::time::timeout;
use wasmtime::Engine;
use wasmtime::Store;
use wasmtime::component::Component;
use wasmtime::component::HasSelf;
use wasmtime::component::InstancePre;
use wasmtime::component::Linker;
use wasmtime::component::ResourceTable;
use wasmtime_wasi::WasiCtx;
use wasmtime_wasi::WasiCtxView;
use wasmtime_wasi::WasiView;

/// The interface of `wit/host.wit` that declares only types: the settings
/// that the exports take.
const TYPES_ONLY_INTERFACE: &str = "settings";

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

impl settings::Host for PluginState {}

impl WasiView for PluginState {
	fn ctx(&mut self) -> WasiCtxView<'_> {
		return WasiCtxView { ctx: &mut self.wasi, table: &mut self.table };
	}
}

/// A compiled component, linked to the interfaces its manifest declares, with
/// the exports the host calls. It makes instances.
pub(super) struct Runtime {
	engine: Engine,
	instance: InstancePre<PluginState>,
	agents: agents::GuestIndices,
	driver: Option<driver::GuestIndices>,
}

impl Runtime {
	/// Compiles the component of `manifest`, checks what it imports and
	/// exports, and links it.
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

		settings::add_to_linker::<PluginState, HasSelf<PluginState>>(&mut linker, |state| return state)
			.map_err(|error| return link_error(&error))?;

		let instance = linker.instantiate_pre(&component).map_err(|error| return link_error(&error))?;

		let agents = agents::GuestIndices::new(&instance).map_err(|error| return missing_export("agents", &error))?;

		let driver = manifest
			.has_export(Export::Driver)
			.then(|| return driver::GuestIndices::new(&instance))
			.transpose()
			.map_err(|error| return missing_export(Export::Driver.name(), &error))?;

		return Ok(Some(Self { engine: engine.clone(), instance, agents, driver }));
	}

	/// Creates an instance under `limits`. Instantiating has the same limit by
	/// the clock as a call.
	pub(super) async fn start(&self, state: PluginState, limits: &PluginLimits) -> Result<Running, CallError> {
		let mut store = Store::new(&self.engine, state);

		store.limiter(|state| return &mut state.limiter);

		// A plugin that computes without waiting yields to the host every tick, so the limit by the clock can drop it.
		store.set_epoch_deadline(1);
		store.epoch_deadline_async_yield_and_update(1);

		let instantiated = timeout(limits.call_duration, self.instance.instantiate_async(&mut store)).await;

		let instance = match instantiated {
			Ok(Ok(instance)) => instance,
			Ok(Err(error)) => return Err(instantiate_error(&error, store.data(), limits)),
			Err(_) => return Err(CallError::TimeLimit { limit: limits.call_duration }),
		};

		let agents = self
			.agents
			.load(&mut store, &instance)
			.map_err(|error| return instantiate_error(&error, store.data(), limits))?;

		let driver = self
			.driver
			.as_ref()
			.map(|indices| return indices.load(&mut store, &instance))
			.transpose()
			.map_err(|error| return instantiate_error(&error, store.data(), limits))?;

		return Ok(Running { store, agents, driver });
	}
}

/// An instance of a plugin and its memory. It keeps its state between calls.
///
/// Each call runs under the limit by the clock of `limits`. When the limit
/// passes, the call is dropped, and wasmtime runs no more code of the plugin
/// for it. The instance is then in an unknown state, so the caller must
/// discard it, as it must after any other error of a call.
pub(super) struct Running {
	store: Store<PluginState>,
	agents: agents::Guest,
	driver: Option<driver::Guest>,
}

impl Running {
	/// The driver of the instance, when the manifest declares it.
	pub(super) fn driver(&self) -> Option<driver::Guest> {
		return self.driver.clone();
	}

	/// Calls `agents.detect`. The plugin reaches its programs, and asking for
	/// the program of its agent runs `agent_program` (see
	/// [`ProgramAccess::with_agent`]).
	pub(super) async fn detect(
		&mut self,
		agent: &str,
		settings: &[Setting],
		agent_program: Option<AgentProgram>,
		limits: &PluginLimits,
	) -> Result<agents::Status, CallError> {
		let programs = &mut self.store.data_mut().programs;
		programs.set_available(true);
		programs.set_agent(agent_program);

		let call = self.agents.call_detect(&mut self.store, agent, settings);
		let outcome = timeout(limits.call_duration, call).await;

		return settle(outcome, self.store.data(), limits);
	}

	/// Calls `driver.start` on `driver`, the driver of this instance.
	pub(super) async fn start_session(
		&mut self,
		driver: &driver::Guest,
		session: &driver::SessionStart,
		limits: &PluginLimits,
	) -> Result<driver::Launch, CallError> {
		self.prepare_driver_call();

		let outcome = timeout(limits.call_duration, driver.call_start(&mut self.store, session)).await;

		return settle(outcome, self.store.data(), limits);
	}

	/// Calls `driver.on-output` on `driver`, the driver of this instance.
	pub(super) async fn on_output(
		&mut self,
		driver: &driver::Guest,
		session: &str,
		line: &str,
		limits: &PluginLimits,
	) -> Result<Vec<driver::Action>, CallError> {
		self.prepare_driver_call();

		let outcome = timeout(limits.call_duration, driver.call_on_output(&mut self.store, session, line)).await;

		return settle(outcome, self.store.data(), limits);
	}

	/// Calls `driver.on-command` on `driver`, the driver of this instance.
	pub(super) async fn on_command(
		&mut self,
		driver: &driver::Guest,
		session: &str,
		command: &driver::Command,
		limits: &PluginLimits,
	) -> Result<Vec<driver::Action>, CallError> {
		self.prepare_driver_call();

		let outcome = timeout(limits.call_duration, driver.call_on_command(&mut self.store, session, command)).await;

		return settle(outcome, self.store.data(), limits);
	}

	/// Calls `driver.on-exit` on `driver`, the driver of this instance.
	pub(super) async fn on_exit(
		&mut self,
		driver: &driver::Guest,
		session: &str,
		code: Option<i32>,
		limits: &PluginLimits,
	) -> Result<Vec<driver::Action>, CallError> {
		self.prepare_driver_call();

		let outcome = timeout(limits.call_duration, driver.call_on_exit(&mut self.store, session, code)).await;

		return settle(outcome, self.store.data(), limits);
	}

	/// Calls `driver.list-models` on `driver`, the driver of this instance.
	pub(super) async fn list_models(
		&mut self,
		driver: &driver::Guest,
		agent: &str,
		settings: &[Setting],
		limits: &PluginLimits,
	) -> Result<driver::Listing, CallError> {
		self.prepare_driver_call();

		let outcome = timeout(limits.call_duration, driver.call_list_models(&mut self.store, agent, settings)).await;

		return settle(outcome, self.store.data(), limits);
	}

	/// Calls `driver.on-listing-output` on `driver`, the driver of this instance.
	pub(super) async fn on_listing_output(
		&mut self,
		driver: &driver::Guest,
		agent: &str,
		line: &str,
		limits: &PluginLimits,
	) -> Result<Option<String>, CallError> {
		self.prepare_driver_call();

		let outcome = timeout(limits.call_duration, driver.call_on_listing_output(&mut self.store, agent, line)).await;

		return settle(outcome, self.store.data(), limits);
	}

	/// A driver does no I/O (D-0080), so its calls reach no program.
	fn prepare_driver_call(&mut self) {
		self.store.data_mut().programs.set_available(false);
	}
}

/// Turns the outcome of a call under a time limit into its result.
fn settle<T>(
	outcome: Result<wasmtime::Result<T>, Elapsed>,
	state: &PluginState,
	limits: &PluginLimits,
) -> Result<T, CallError> {
	return match outcome {
		Ok(Ok(value)) => Ok(value),
		Ok(Err(error)) => Err(classify(&error, state, limits)),
		Err(_) => Err(CallError::TimeLimit { limit: limits.call_duration }),
	};
}

fn instantiate_error(error: &wasmtime::Error, state: &PluginState, limits: &PluginLimits) -> CallError {
	return match classify(error, state, limits) {
		CallError::Trapped { detail } => CallError::Instantiate { detail },
		other => other,
	};
}

fn classify(error: &wasmtime::Error, state: &PluginState, limits: &PluginLimits) -> CallError {
	if state.limiter.exceeded() {
		return CallError::MemoryLimit { limit: limits.memory_bytes };
	}

	return CallError::Trapped { detail: format!("{error:#}") };
}

/// Refuses a component that imports a host interface its manifest does not
/// declare, or anything else the host does not provide. WASI interfaces come
/// with an empty context, and `settings` holds only types, so they are always
/// allowed.
fn check_imports(engine: &Engine, component: &Component, manifest: &Manifest) -> Result<(), LoadError> {
	for (name, _) in component.component_type().imports(engine) {
		if name.starts_with("wasi:") {
			continue;
		}

		let interface = name
			.strip_prefix("jade:host/")
			.map(|rest| return rest.split('@').next().unwrap_or(rest))
			.ok_or_else(|| return LoadError::UnknownImport { import: name.to_owned() })?;

		if interface == TYPES_ONLY_INTERFACE {
			continue;
		}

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

fn missing_export(interface: &str, error: &wasmtime::Error) -> LoadError {
	return LoadError::MissingExport { interface: interface.to_owned(), detail: format!("{error:#}") };
}
