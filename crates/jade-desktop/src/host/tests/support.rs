use std::error::Error;
use std::future::pending;
use std::path::Path;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Duration;

use jade_client::Backoff;
use jade_client::ClientConfiguration;
use jade_host::socket::Router;
use jade_host::socket::Server;
use jade_host::socket::UnixSocketListener;
use jade_host::state::StateDirectory;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::host::HostFailure;
use crate::host::HostLauncher;
use crate::shell::ConnectionState;

pub type TestResult = Result<(), Box<dyn Error>>;

/// Nothing in these tests takes this long, and a test that waits must not hang the whole run.
pub const PATIENCE: Duration = Duration::from_secs(5);

/// The waits between attempts, short so that the tests are quick.
const BACKOFF: Backoff = Backoff { initial: Duration::from_millis(10), maximum: Duration::from_millis(80) };

pub fn configuration(state_directory: &Path) -> ClientConfiguration {
	let mut configuration = ClientConfiguration::in_state_directory(state_directory);

	configuration.backoff = BACKOFF;

	return configuration;
}

/// A host that answers on the socket of the state directory, until the task ends.
pub fn serve(state_directory: &Path) -> Result<JoinHandle<()>, Box<dyn Error>> {
	let state = StateDirectory::open(state_directory)?;
	let listener = UnixSocketListener::bind_in(&state)?;
	let server = Server::new(Router::new());

	return Ok(tokio::spawn(async move {
		let _ = server.serve(listener).await;
	}));
}

/// Stops a host as a crash does, and waits until its socket is gone.
pub async fn stop(host: JoinHandle<()>) {
	host.abort();

	let _ = host.await;
}

/// Waits for the state that `expected` accepts, and returns it.
pub async fn wait_for(
	states: &mut watch::Receiver<ConnectionState>,
	expected: impl Fn(&ConnectionState) -> bool,
) -> Result<ConnectionState, Box<dyn Error>> {
	let state = timeout(PATIENCE, states.wait_for(expected)).await??;

	return Ok(state.clone());
}

/// Counts how many times a launcher started a host.
#[derive(Clone, Debug, Default)]
pub struct Starts(Arc<AtomicUsize>);

impl Starts {
	pub fn count(&self) -> usize {
		return self.0.load(Ordering::SeqCst);
	}

	/// Waits until the launcher started a host.
	pub async fn wait_for_one(&self) -> TestResult {
		timeout(PATIENCE, async {
			while self.count() == 0 {
				tokio::task::yield_now().await;
			}
		})
		.await?;

		return Ok(());
	}

	fn record(&self) {
		self.0.fetch_add(1, Ordering::SeqCst);
	}
}

/// The hosts that a [`ServingLauncher`] started.
#[derive(Clone, Debug, Default)]
pub struct Hosts(Arc<Mutex<Vec<JoinHandle<()>>>>);

impl Hosts {
	/// Stops every host, as a crash does.
	pub async fn stop_all(&self) {
		let hosts = std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner));

		for host in hosts {
			stop(host).await;
		}
	}

	fn add(&self, host: JoinHandle<()>) {
		self.0.lock().unwrap_or_else(PoisonError::into_inner).push(host);
	}
}

/// A launcher that starts a host in this process, which keeps serving after the connection ends.
pub struct ServingLauncher {
	pub starts: Starts,
	pub hosts: Hosts,
	state_directory: PathBuf,
}

impl ServingLauncher {
	pub fn new(state_directory: &Path) -> Self {
		return Self {
			starts: Starts::default(),
			hosts: Hosts::default(),
			state_directory: state_directory.to_path_buf(),
		};
	}
}

impl HostLauncher for ServingLauncher {
	async fn start(&self) -> HostFailure {
		self.starts.record();

		match serve(&self.state_directory) {
			Ok(host) => self.hosts.add(host),
			Err(error) => return HostFailure { reason: error.to_string(), log_file: None },
		}

		return pending().await;
	}
}

/// A launcher whose host never serves, and that does not end.
pub struct SilentLauncher {
	pub starts: Starts,
}

impl HostLauncher for SilentLauncher {
	async fn start(&self) -> HostFailure {
		self.starts.record();

		return pending().await;
	}
}

/// A launcher whose host ends at once.
pub struct ExitingLauncher {
	pub starts: Starts,
	pub failure: HostFailure,
}

impl HostLauncher for ExitingLauncher {
	async fn start(&self) -> HostFailure {
		self.starts.record();

		return self.failure.clone();
	}
}
