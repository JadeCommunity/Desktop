//! The model that a new session starts on, which picks its agent (D-0101).

use jade_protocol::AgentIdentifier;
use jade_protocol::AgentModel;
use jade_protocol::AgentState;
use jade_protocol::ConfigurationOption;
use jade_protocol::ConfigurationOptionCategory;
use jade_protocol::ConfigurationOptionChoice;
use jade_protocol::ConfigurationOptionControl;
use jade_protocol::ModelChoice;
use serde::Deserialize;
use serde::Serialize;

use super::Agent;

/// What the picker calls the model that an agent starts on by itself, before the host has listed its models.
pub const DEFAULT_MODEL: &str = "Default model";

/// The word that starts the name of the first stop of the effort slider, which leaves the effort to the agent.
const DEFAULT_EFFORT: &str = "Default";

/// A model that the person picked for a new session, or used last, which the preference file keeps.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPick {
	pub agent: AgentIdentifier,

	/// The `value` of one of the agent's models, or `None` for the model that the agent starts on by itself, which is
	/// the one choice an agent offers before the host has listed its models.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub model: Option<String>,

	/// The `value` of one of the model's efforts, or `None` to leave the effort to the agent.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub effort: Option<String>,
}

impl ModelPick {
	/// The model and the effort of a session of `agent` whose `options` change as `changed` takes `value`, when
	/// `changed` is its model or its effort. The values of these options are those of the agent's list of models
	/// (T-0078).
	#[must_use]
	pub fn after_change(
		agent: &AgentIdentifier,
		options: &[ConfigurationOption],
		changed: &ConfigurationOption,
		value: &str,
	) -> Option<Self> {
		let current = |category: ConfigurationOptionCategory| {
			return options
				.iter()
				.find(|option| return option.category == category)
				.and_then(|option| {
					return match &option.control {
						ConfigurationOptionControl::Select(select) => Some(select.current_value.clone()),
						ConfigurationOptionControl::Boolean(_) | ConfigurationOptionControl::Unknown(_) => None,
					};
				});
		};

		let (model, effort) = match changed.category {
			ConfigurationOptionCategory::Model => {
				(Some(value.to_owned()), current(ConfigurationOptionCategory::ThinkingLevel))
			}
			ConfigurationOptionCategory::ThinkingLevel => {
				(current(ConfigurationOptionCategory::Model), Some(value.to_owned()))
			}
			_ => return None,
		};

		return Some(Self { agent: agent.clone(), model, effort });
	}
}

/// A pick read against the list of agents: the model that a new session starts on now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartingModel<'agents> {
	pub agent: &'agents Agent,

	/// `None` while the host has not listed the agent's models: the agent starts on its default model.
	pub model: Option<&'agents AgentModel>,

	/// `None` when the agent picks the effort.
	pub effort: Option<&'agents ConfigurationOptionChoice>,
}

impl<'agents> StartingModel<'agents> {
	/// What `pick` names while the agents still offer it.
	///
	/// While the agent of the pick can start a session, that is its model, or the agent's first model when the agent
	/// no longer offers it, with the effort when that model offers it. Otherwise it is the first model of the first agent
	/// that can start a session, with the agent's own effort. `None` when no agent can start a session.
	#[must_use]
	pub fn of(pick: Option<&ModelPick>, agents: &'agents [Agent]) -> Option<Self> {
		let ready = |agent: &&'agents Agent| return agent.state == AgentState::Installed;

		let picked = pick.and_then(|pick| {
			let agent = agents
				.iter()
				.filter(ready)
				.find(|agent| return agent.identifier == pick.agent)?;

			return Some(Self::on(agent, pick.model.as_deref(), pick.effort.as_deref()));
		});

		return picked.or_else(|| return agents.iter().find(ready).map(|agent| return Self::on(agent, None, None)));
	}

	/// The model that `session/create` asks for, which is none while the host has not listed the agent's models.
	#[must_use]
	pub fn choice(&self) -> Option<ModelChoice> {
		return self.model.map(|model| {
			return ModelChoice {
				model: model.value.clone(),
				effort: self.effort.map(|effort| return effort.value.clone()),
			};
		});
	}

	/// The pick that names this model.
	#[must_use]
	pub fn pick(&self) -> ModelPick {
		return ModelPick {
			agent: self.agent.identifier.clone(),
			model: self.model.map(|model| return model.value.clone()),
			effort: self.effort.map(|effort| return effort.value.clone()),
		};
	}

	/// Where the effort sits on the slider, whose first stop leaves it to the agent and whose others are the model's
	/// efforts in order.
	#[must_use]
	pub fn effort_stop(&self) -> usize {
		let (Some(model), Some(effort)) = (self.model, self.effort) else {
			return 0;
		};

		return model
			.efforts
			.iter()
			.position(|offered| return offered.value == effort.value)
			.map_or(0, |index| return index + 1);
	}

	/// The name of the first stop of the slider, which leaves the effort to the agent: "Default", with the name of the
	/// effort that the agent gives the model by itself when the agent says which, as in "Default · High" (T-0088).
	#[must_use]
	pub fn default_effort_name(&self) -> String {
		let own = self.model.and_then(|model| {
			let value = model.default_effort.as_deref()?;

			return model.efforts.iter().find(|effort| return effort.value == value);
		});

		return own.map_or_else(
			|| return DEFAULT_EFFORT.to_owned(),
			|effort| return format!("{DEFAULT_EFFORT} · {}", effort.name),
		);
	}

	/// The pick of this model with the effort at `stop` of the slider. A stop past the last is the last.
	#[must_use]
	pub fn at_effort_stop(&self, stop: usize) -> ModelPick {
		let effort = stop.checked_sub(1).and_then(|index| {
			let efforts = &self.model?.efforts;

			return efforts.get(index).or_else(|| return efforts.last());
		});

		return ModelPick { effort: effort.map(|effort| return effort.value.clone()), ..self.pick() };
	}

	/// The name of the model for the person.
	#[must_use]
	pub fn name(&self) -> &'agents str {
		return self.model.map_or(DEFAULT_MODEL, |model| return model.name.as_str());
	}

	/// The model whose value is `model` among those of `agent`, or else its first, and the effort whose value is
	/// `effort` when that model offers it.
	fn on(agent: &'agents Agent, model: Option<&str>, effort: Option<&str>) -> Self {
		let model = model
			.and_then(|value| return agent.models.iter().find(|offered| return offered.value == value))
			.or_else(|| return agent.models.first());

		let effort = effort.and_then(|value| {
			return model?.efforts.iter().find(|offered| return offered.value == value);
		});

		return Self { agent, model, effort };
	}
}
