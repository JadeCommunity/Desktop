//! Helpers shared by the integration tests.

use agent_client_protocol::AcpAgent;
use jade_fake_agent::client::Event;
use serde_json::Value;
use std::io::BufRead;
use std::io::BufReader;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Child;
use std::process::ChildStderr;
use std::process::ChildStdin;
use std::process::Command;
use std::process::ExitStatus;
use std::process::Stdio;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use std::time::Instant;

/// How long a test waits for a child process before it fails.
pub const LIMIT: Duration = Duration::from_secs(10);

static SCRIPT_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Writes a script to a file of its own and returns the path.
pub fn write_script(script: &Value) -> PathBuf {
	let number = SCRIPT_COUNT.fetch_add(1, Ordering::Relaxed);
	let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("script-{}-{number}.json", std::process::id()));
	std::fs::write(&path, script.to_string()).expect("the target temporary directory is writable");

	return path;
}

/// The fake agent binary, following the script at `path`.
pub fn fake_agent(path: &Path) -> AcpAgent {
	let binary = env!("CARGO_BIN_EXE_jade-fake-agent");
	let script = path.to_str().expect("the path is valid UTF-8");

	return AcpAgent::from_args([binary, "--script", script]).expect("the command is valid");
}

/// The text of the message chunks, in order.
pub fn message_texts(events: &[Event]) -> Vec<String> {
	use agent_client_protocol::v1::schema::ContentBlock;
	use agent_client_protocol::v1::schema::SessionUpdate;

	return events
		.iter()
		.filter_map(|event| {
			return match event {
				Event::Update(SessionUpdate::AgentMessageChunk(chunk)) => match &chunk.content {
					ContentBlock::Text(text) => Some(text.text.clone()),
					_ => None,
				},
				_ => None,
			};
		})
		.collect();
}

/// An `update` step with an agent message chunk.
pub fn chunk(text: &str) -> Value {
	return serde_json::json!({
		"type": "update",
		"update": { "sessionUpdate": "agent_message_chunk", "content": { "type": "text", "text": text } },
	});
}

/// The fake agent as a child process the test talks to by hand, one JSON-RPC line at a time.
///
/// Every wait has a limit, and the process is killed when the value is dropped, so a test that
/// hangs fails with a message.
pub struct ChildAgent {
	child: Child,
	input: ChildStdin,
	stderr: ChildStderr,
	lines: Receiver<String>,
}

impl ChildAgent {
	pub fn start(script: &Path) -> Self {
		let mut child = Command::new(env!("CARGO_BIN_EXE_jade-fake-agent"))
			.arg("--script")
			.arg(script)
			.stdin(Stdio::piped())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()
			.expect("the binary starts");

		let input = child.stdin.take().expect("the input is piped");
		let output = child.stdout.take().expect("the output is piped");
		let stderr = child.stderr.take().expect("the error output is piped");

		// A thread reads the output, so that waiting for a line can time out.
		let (sender, lines) = mpsc::channel();
		std::thread::spawn(move || {
			for line in BufReader::new(output).lines().map_while(Result::ok) {
				if sender.send(line).is_err() {
					return;
				}
			}
		});

		return Self { child, input, stderr, lines };
	}

	pub fn send(&mut self, message: &Value) {
		writeln!(self.input, "{message}").expect("the agent reads its input");
	}

	/// The next line the agent writes, as JSON. `None` when its output closes first.
	pub fn next_message(&self) -> Option<Value> {
		return match self.lines.recv_timeout(LIMIT) {
			Ok(line) => Some(serde_json::from_str(&line).expect("every line is JSON")),
			Err(mpsc::RecvTimeoutError::Disconnected) => None,
			Err(mpsc::RecvTimeoutError::Timeout) => panic!("the agent wrote nothing for {LIMIT:?}"),
		};
	}

	/// Reads messages until the response to the request with this identifier. Returns what came before it.
	pub fn read_until_response(&self, identifier: u64) -> Vec<Value> {
		let mut messages = Vec::new();

		while let Some(message) = self.next_message() {
			let done = message["id"] == identifier && message.get("method").is_none();
			messages.push(message);

			if done {
				return messages;
			}
		}

		panic!("the output closed before the response to request {identifier}");
	}

	/// Waits for the process to end.
	pub fn wait(&mut self) -> ExitStatus {
		let started = Instant::now();

		loop {
			if let Some(status) = self.child.try_wait().expect("the process can be polled") {
				return status;
			}

			assert!(started.elapsed() < LIMIT, "the agent did not exit within {LIMIT:?}");
			std::thread::sleep(Duration::from_millis(10));
		}
	}
}

impl ChildAgent {
	/// What the process wrote to its error output. Call it after `wait`, when the output is closed.
	pub fn error_output(&mut self) -> String {
		let mut text = String::new();
		self.stderr.read_to_string(&mut text).expect("the error output is UTF-8");

		return text;
	}
}

impl Drop for ChildAgent {
	fn drop(&mut self) {
		// The process may have ended already.
		let _ = self.child.kill();
		let _ = self.child.wait();
	}
}

/// What a command printed and how it ended.
pub struct Finished {
	pub status: ExitStatus,
	pub stdout: String,
}

/// Runs a command to its end, and kills it when it takes longer than `LIMIT * 3`.
pub fn run_to_completion(mut command: Command) -> Finished {
	let mut child = command
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.spawn()
		.expect("the command starts");

	let mut output = child.stdout.take().expect("the output is piped");

	let (sender, receiver) = mpsc::channel();
	std::thread::spawn(move || {
		let mut text = String::new();

		// The text is only sent when the command closes its output, which also happens when it is killed.
		let _ = output.read_to_string(&mut text);
		let _ = sender.send(text);
	});

	let limit = LIMIT * 3;
	let started = Instant::now();

	let status = loop {
		if let Some(status) = child.try_wait().expect("the process can be polled") {
			break status;
		}

		if started.elapsed() > limit {
			let _ = child.kill();
			let _ = child.wait();

			panic!("the command did not end within {limit:?}");
		}

		std::thread::sleep(Duration::from_millis(10));
	};

	let stdout = receiver.recv_timeout(LIMIT).expect("the output closes when the command ends");

	return Finished { status, stdout };
}
