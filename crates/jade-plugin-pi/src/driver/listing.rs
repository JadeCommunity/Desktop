//! The run that lists the models of Pi before any session exists (T-0078),
//! with the thinking level that a session of each one gets when the person
//! picks none (T-0088). Pi answers `get_state` and then
//! `get_available_models`, in the order of the commands, and ends at the end
//! of its input. `--no-session` keeps it from writing a session file.

use super::configuration::agent_model;
use super::record::AvailableModels;
use super::record::Record;
use super::record::State;
use jade_protocol::AgentModel;
use serde_json::Value;
use serde_json::json;

/// The identifier of the `get_state` command of a listing.
const STATE_COMMAND: &str = "jade-state";

/// The identifier of the `get_available_models` command of a listing.
const MODELS_COMMAND: &str = "jade-1";

/// What starts a listing: the arguments of `pi`, and the commands that the
/// host writes to it, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
	pub arguments: Vec<String>,
	pub input: Vec<Value>,
}

/// The listing of the models. It asks for the state first, so that the
/// thinking level that Pi starts on is known when the models come.
pub fn listing() -> Listing {
	let arguments = ["--mode", "rpc", "--no-session"].map(str::to_owned).to_vec();
	let input = vec![
		json!({ "id": STATE_COMMAND, "type": "get_state" }),
		json!({ "id": MODELS_COMMAND, "type": "get_available_models" }),
	];

	return Listing { arguments, input };
}

/// What a listing has read so far.
#[derive(Debug, Default)]
pub struct Reading {
	/// The thinking level that Pi starts on without `--thinking`: the
	/// person's default, from the answer to `get_state`.
	default_level: Option<String>,
}

impl Reading {
	/// Reads a line of the listing. Returns the models once the line is Pi's
	/// answer to `get_available_models`, each with the person's default
	/// thinking level when it offers that level. Any other line, and an
	/// answer that failed, give nothing.
	pub fn read(&mut self, line: &str) -> Option<Vec<AgentModel>> {
		let Ok(Record::Response(response)) = serde_json::from_str::<Record>(line) else {
			return None;
		};

		if !response.success {
			return None;
		}

		if response.command == "get_state" {
			self.default_level = serde_json::from_value(response.data?).ok().and_then(default_level);

			return None;
		}

		if response.command != "get_available_models" {
			return None;
		}

		let AvailableModels { models } = serde_json::from_value(response.data?).ok()?;
		let default_level = self.default_level.as_deref();

		return Some(models.iter().map(|model| return agent_model(model, default_level)).collect());
	}
}

/// The person's default thinking level, as the state of a run that started
/// without `--thinking` shows it. Pi starts a model that does not reason at
/// `off` whatever the default, so the level of such a model says nothing.
fn default_level(state: State) -> Option<String> {
	return state.model.filter(|model| return model.reasoning).and(state.thinking_level);
}
