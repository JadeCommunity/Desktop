use crate::ClientConfiguration;
use crate::ConnectionState;
use crate::RequestError;
use crate::Subscription;
use crate::command::Command;
use crate::command::Failure;
use crate::connection;
use jade_protocol::RunIdentifier;
use jade_protocol::Topic;
use jade_protocol::method::Method;
use jade_protocol::method::MethodError;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use tokio::sync::mpsc;
use tokio::sync::oneshot;
use tokio::sync::watch;

/// A connection to a host that survives a restart of the host. See the
/// [crate documentation](crate) for what it does after a reconnect.
///
/// A client is cheap to clone, and every clone is the same connection. The
/// connection ends when the last clone and the last [`Subscription`] are
/// dropped.
#[derive(Debug, Clone)]
pub struct Client {
	commands: mpsc::UnboundedSender<Command>,
	state: watch::Receiver<ConnectionState>,
	run: watch::Receiver<Option<RunIdentifier>>,
	counters: Arc<Counters>,
}

#[derive(Debug)]
struct Counters {
	subscriptions: AtomicU64,
	keys: AtomicU64,

	/// Makes the keys of this client differ from those of every other client of
	/// the host.
	key_prefix: String,
}

impl Client {
	/// Starts a client. It connects in the background, so this returns at once,
	/// also when no host runs. It must be called inside a Tokio runtime.
	#[must_use]
	pub fn start(configuration: ClientConfiguration) -> Self {
		let (commands, receiver) = mpsc::unbounded_channel();
		let (state_sender, state) = watch::channel(ConnectionState::Connecting);

		let (run_sender, run) = watch::channel(None);

		tokio::spawn(connection::run(configuration, receiver, state_sender, run_sender));

		let random = || return RandomState::new().hash_one(0_u8);
		let counters = Counters {
			subscriptions: AtomicU64::new(1),
			keys: AtomicU64::new(1),
			key_prefix: format!("{:016x}{:016x}", random(), random()),
		};

		return Self { commands, state, run, counters: Arc::new(counters) };
	}

	/// The state of the connection now.
	#[must_use]
	pub fn state(&self) -> ConnectionState {
		return *self.state.borrow();
	}

	/// A receiver that tells when the state of the connection changes. It
	/// keeps only the newest state, so a reader that is slow can miss one.
	#[must_use]
	pub fn watch_state(&self) -> watch::Receiver<ConnectionState> {
		return self.state.clone();
	}

	/// A receiver for the run of the host that the client is connected to
	/// (D-0081). It holds `None` until the first connection, and a new value
	/// each time the client connects to a host that restarted. The value stays
	/// when the connection drops, so a reader compares it with the run it knew.
	/// It keeps only the newest run.
	#[must_use]
	pub fn watch_run(&self) -> watch::Receiver<Option<RunIdentifier>> {
		return self.run.clone();
	}

	/// Calls a method of the host and waits for its result.
	///
	/// While the host is not reachable the request waits, and the client sends
	/// it once the connection is back. A method that changes state gets an
	/// idempotency key, which the client reuses when it repeats the request
	/// (D-0041). Wrap the call in a timeout to give up sooner.
	///
	/// Dropping the future cancels the request on the client's side. The host
	/// may still run it.
	///
	/// # Errors
	///
	/// Returns the method's own error when the host answers with one, and
	/// another [`RequestError`] when the host answers with a different error,
	/// restarts before it answers a request that carries a key, does not speak
	/// a version that the client does, or answers with a result of another
	/// shape.
	pub async fn request<M>(&self, parameters: &M::Parameters) -> Result<M::Result, RequestError<M::Error>>
	where
		M: Method,
		M::Parameters: Sync,
	{
		let parameters = serde_json::to_value(parameters).map_err(RequestError::InvalidParameters)?;
		let key = M::CHANGES_STATE.then(|| return self.next_key());
		let (reply, response) = oneshot::channel();

		let command = Command::Request { method: M::NAME.to_owned(), parameters, key, reply };
		self.commands.send(command).map_err(|_| return RequestError::Stopped)?;

		let outcome = response.await.map_err(|_| return RequestError::Stopped)?;

		return match outcome {
			Ok(result) => serde_json::from_value(result).map_err(RequestError::InvalidResult),
			Err(Failure::Host(error)) => Err(M::Error::from_error_object(&error)
				.map_or_else(|| return RequestError::Host(error), RequestError::Method)),
			Err(Failure::HostRestarted) => Err(RequestError::HostRestarted),
			Err(Failure::VersionNotSupported(error)) => Err(RequestError::VersionNotSupported(error)),
		};
	}

	/// Subscribes to a topic. This returns at once. The client subscribes on the
	/// host when it is connected, and again after every reconnect, so the
	/// subscription can start before the host runs.
	#[must_use]
	pub fn subscribe(&self, topic: Topic) -> Subscription {
		return self.subscribe_from(topic, None);
	}

	/// Subscribes to a topic that the caller already holds up to
	/// `last_sequence`. The host sends the updates after it, or a snapshot when
	/// it no longer keeps them (D-0041). Without a number, this is
	/// [`Client::subscribe`].
	#[must_use]
	pub fn subscribe_from(&self, topic: Topic, last_sequence: Option<u64>) -> Subscription {
		let local = self.counters.subscriptions.fetch_add(1, Ordering::Relaxed);
		let (updates_sender, updates) = mpsc::unbounded_channel();

		// When the task is gone, the command and the sender in it are dropped,
		// and the subscription reports that the client stopped.
		let _ = self.commands.send(Command::Subscribe {
			local,
			topic: topic.clone(),
			last_sequence,
			updates: updates_sender,
		});

		return Subscription::new(local, topic, updates, self.commands.clone());
	}

	fn next_key(&self) -> String {
		let number = self.counters.keys.fetch_add(1, Ordering::Relaxed);

		return format!("{}-{number}", self.counters.key_prefix);
	}
}
