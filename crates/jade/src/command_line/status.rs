use super::StatusArguments;
use super::StatusError;
use super::StatusReport;
use jade_host::state::HostLock;
use jade_protocol::Capabilities;
use jade_protocol::Frame;
use jade_protocol::HostStatusResult;
use jade_protocol::INITIALIZE_METHOD;
use jade_protocol::InitializeParameters;
use jade_protocol::InitializeResult;
use jade_protocol::Message;
use jade_protocol::Request;
use jade_protocol::RequestIdentifier;
use jade_protocol::ResponsePayload;
use jade_protocol::SUPPORTED_VERSIONS;
use jade_protocol::location::socket_path_in;
use jade_protocol::method::Empty;
use jade_protocol::method::HostStatus;
use jade_protocol::method::Method;
use jade_protocol::read_frame;
use jade_protocol::write_frame;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::fmt::Display;
use std::io;
use std::io::ErrorKind;
use std::io::Write;
use std::path::Path;
use std::time::Duration;
use tokio::net::UnixStream;
use tokio::net::unix::OwnedReadHalf;
use tokio::net::unix::OwnedWriteHalf;
use tokio::time::sleep;
use tokio::time::timeout;

/// How long the host has to answer. A host that is still loading its plugins
/// answers once it serves, and loading takes a few seconds.
const PATIENCE: Duration = Duration::from_secs(30);

/// How long to wait before looking again for a host that is starting.
const RETRY_INTERVAL: Duration = Duration::from_millis(50);

/// Asks the host of a state directory what it is doing, and prints the answer.
pub(super) async fn status(arguments: &StatusArguments) -> Result<(), StatusError> {
	let state_directory = arguments.state.resolve().ok_or(StatusError::NoStateDirectory)?;
	let socket = socket_path_in(&state_directory);

	let status = timeout(PATIENCE, fetch(&state_directory, &socket))
		.await
		.map_err(|_| StatusError::TimedOut { socket: socket.clone(), seconds: PATIENCE.as_secs() })??;

	let report = StatusReport(&status).to_string();

	return io::stdout()
		.lock()
		.write_all(report.as_bytes())
		.map_err(|source| StatusError::Connection { socket, source });
}

/// Connects to the socket, agrees on a protocol version and calls `host/status`.
///
/// A host takes the lock of the state directory before it binds the socket.
/// While the lock is held and nothing listens yet, the host is starting, so
/// this waits for it and ends only at the limit of the caller.
async fn fetch(state_directory: &Path, socket: &Path) -> Result<HostStatusResult, StatusError> {
	let mut announced = false;

	let stream = loop {
		match UnixStream::connect(socket).await {
			Ok(stream) => break stream,
			Err(source) if matches!(source.kind(), ErrorKind::NotFound | ErrorKind::ConnectionRefused) => {
				if !HostLock::is_held(state_directory)? {
					return Err(StatusError::NoHost {
						state_directory: state_directory.to_path_buf(),
						socket: socket.to_path_buf(),
					});
				}

				if !announced {
					announced = true;
					let _ = writeln!(
						io::stderr().lock(),
						"jade: the host for the state directory {} is starting; waiting for it",
						state_directory.display()
					);
				}

				sleep(RETRY_INTERVAL).await;
			}
			Err(source) => return Err(StatusError::Connection { socket: socket.to_path_buf(), source }),
		}
	};

	let (reader, writer) = stream.into_split();
	let mut connection = Connection { reader, writer, next_identifier: 1 };

	let initialize =
		InitializeParameters { versions: SUPPORTED_VERSIONS, capabilities: Capabilities::default(), client: None };
	let _: InitializeResult = connection.call(INITIALIZE_METHOD, &initialize).await?;

	return connection.call(HostStatus::NAME, &Empty {}).await;
}

fn invalid(error: &dyn Display) -> StatusError {
	return StatusError::InvalidAnswer(error.to_string());
}

/// One connection of this command: it sends a request and waits for its answer.
struct Connection {
	reader: OwnedReadHalf,
	writer: OwnedWriteHalf,
	next_identifier: i64,
}

impl Connection {
	async fn call<P, R>(&mut self, method: &str, parameters: &P) -> Result<R, StatusError>
	where
		P: Serialize + Sync,
		R: DeserializeOwned,
	{
		let identifier = RequestIdentifier::Number(self.next_identifier);
		self.next_identifier += 1;

		let parameters = serde_json::to_value(parameters).map_err(|error| invalid(&error))?;
		let request = Request::new(identifier.clone(), method, Some(parameters));
		let frame = Frame::from_json(&request).map_err(|error| invalid(&error))?;

		write_frame(&mut self.writer, &frame).await.map_err(|error| invalid(&error))?;

		loop {
			let frame = read_frame(&mut self.reader)
				.await
				.map_err(|error| invalid(&error))?
				.ok_or_else(|| invalid(&"the host closed the connection"))?;

			let Frame::Text(text) = frame else {
				return Err(invalid(&"the host sent a binary frame"));
			};

			let Message::Response(response) = Message::parse(&text).map_err(|error| invalid(&error))? else {
				continue;
			};

			if response.identifier.as_ref() != Some(&identifier) {
				continue;
			}

			return match response.payload {
				ResponsePayload::Success { result } => serde_json::from_value(result).map_err(|error| invalid(&error)),
				ResponsePayload::Failure { error } => Err(StatusError::Refused(error)),
			};
		}
	}
}
