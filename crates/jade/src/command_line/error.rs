use jade_host::configuration::ConfigurationError;
use jade_host::plugin::PluginHostError;
use jade_host::session_store::StoreError;
use jade_host::socket::SocketError;
use jade_host::state::StateError;
use jade_protocol::ErrorObject;
use std::io;
use std::path::PathBuf;
use thiserror::Error;

/// Why a command did not do what it was asked.
#[derive(Debug, Error)]
pub enum CommandLineError {
	#[error(transparent)]
	Serve(#[from] ServeError),

	#[error(transparent)]
	Status(#[from] StatusError),
}

/// Why `jade serve` stopped before it ran, or while it ran.
#[derive(Debug, Error)]
pub enum ServeError {
	/// No state directory was given, and the default one cannot be found.
	#[error("no state directory: set --state-directory, XDG_STATE_HOME or HOME")]
	NoStateDirectory,

	#[error("the configuration: {0}")]
	Configuration(#[from] ConfigurationError),

	#[error("the state directory: {0}")]
	State(#[from] StateError),

	/// A host that is running listens on the socket of this state directory.
	#[error("a host is already running for the state directory {} and listens on {}", state_directory.display(), socket.display())]
	AlreadyRunning { state_directory: PathBuf, socket: PathBuf },

	#[error("the socket: {0}")]
	Socket(#[from] SocketError),

	#[error("the plugins: {0}")]
	Plugins(#[from] PluginHostError),

	#[error("the sessions: {0}")]
	Sessions(#[from] StoreError),

	#[error("cannot load the plugins: {0}")]
	Start(#[from] tokio::task::JoinError),

	#[error("cannot watch for the signals that end the host: {0}")]
	Signals(#[source] io::Error),

	#[error("the socket stopped accepting connections: {0}")]
	Accept(#[source] io::Error),
}

/// Why a command could not reach the host of a state directory.
#[derive(Debug, Error)]
pub enum HostError {
	#[error("the state directory: {0}")]
	State(#[from] StateError),

	#[error("cannot talk to the host on {}: {source}", socket.display())]
	Connection {
		socket: PathBuf,
		#[source]
		source: io::Error,
	},

	#[error("the host on {} did not answer within {seconds} seconds", socket.display())]
	TimedOut { socket: PathBuf, seconds: u64 },
}

/// Why `jade status` could not say what the host is doing.
#[derive(Debug, Error)]
pub enum StatusError {
	/// No state directory was given, and the default one cannot be found.
	#[error("no state directory: set --state-directory, XDG_STATE_HOME or HOME")]
	NoStateDirectory,

	/// Nothing listens on the socket of the state directory.
	#[error("no host runs for the state directory {} (nothing listens on {})", state_directory.display(), socket.display())]
	NoHost { state_directory: PathBuf, socket: PathBuf },

	#[error(transparent)]
	Host(#[from] HostError),

	#[error("the host answered something that is not valid: {0}")]
	InvalidAnswer(String),

	#[error("the host refused the request: {0}")]
	Refused(#[from] ErrorObject),
}
