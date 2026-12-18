//! The run that lists the models of Claude Code before any session exists
//! (T-0078). Claude Code answers `initialize` with its models, as it does at
//! the start of a session, and ends at the end of its input.

use crate::configuration::read_models;
use crate::frame::Frame;
use crate::request;
use jade_protocol::AgentModel;
use serde_json::Value;

/// The arguments that make Claude Code read and write stream-json and keep no
/// file of the session.
const ARGUMENTS: [&str; 7] = [
	"--print",
	"--input-format",
	"stream-json",
	"--output-format",
	"stream-json",
	"--verbose",
	"--no-session-persistence",
];

/// The identifier of the `initialize` request of a listing.
const REQUEST: &str = "jade-1";

/// What starts a listing: the arguments of `claude`, and the frame that the
/// host writes to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
	pub arguments: Vec<String>,
	pub input: Value,
}

/// The listing of the models.
pub fn listing() -> Listing {
	let arguments = ARGUMENTS.iter().map(|argument| return (*argument).to_owned()).collect();

	return Listing { arguments, input: request::initialize(REQUEST) };
}

/// The models of a line of a listing, once it is Claude Code's answer to
/// `initialize`. Any other line, and an answer that failed, give nothing.
pub fn models(line: &str) -> Option<Vec<AgentModel>> {
	let Some(Frame::ControlResponse(frame)) = Frame::parse(line) else {
		return None;
	};

	let answer = frame.response;

	if answer.request_id != REQUEST || answer.subtype != "success" {
		return None;
	}

	return Some(
		read_models(&answer.response)
			.iter()
			.map(|model| return model.describe())
			.collect(),
	);
}
