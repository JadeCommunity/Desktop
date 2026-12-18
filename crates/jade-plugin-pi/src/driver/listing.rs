//! The run that lists the models of Pi before any session exists (T-0078). Pi
//! answers `get_available_models` and ends at the end of its input, and
//! `--no-session` keeps it from writing a session file.

use super::configuration::agent_model;
use super::record::AvailableModels;
use super::record::Record;
use jade_protocol::AgentModel;
use serde_json::Value;
use serde_json::json;

/// The identifier of the command of a listing.
const COMMAND: &str = "jade-1";

/// What starts a listing: the arguments of `pi`, and the command that the
/// host writes to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
	pub arguments: Vec<String>,
	pub input: Value,
}

/// The listing of the models.
pub fn listing() -> Listing {
	let arguments = ["--mode", "rpc", "--no-session"].map(str::to_owned).to_vec();

	return Listing { arguments, input: json!({ "id": COMMAND, "type": "get_available_models" }) };
}

/// The models of a line of a listing, once it is Pi's answer to
/// `get_available_models`. Any other line, and an answer that failed, give
/// nothing.
pub fn models(line: &str) -> Option<Vec<AgentModel>> {
	let Ok(Record::Response(response)) = serde_json::from_str::<Record>(line) else {
		return None;
	};

	if response.command != "get_available_models" || !response.success {
		return None;
	}

	let AvailableModels { models } = serde_json::from_value(response.data?).ok()?;

	return Some(models.iter().map(agent_model).collect());
}
