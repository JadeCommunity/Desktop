use super::Empty;
use super::Method;
use super::NoError;
use crate::Agent;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// `agent/list`: the agents that plugins declare, with their state (T-0013).
#[derive(Debug, Clone, Copy)]
pub struct AgentList;

impl Method for AgentList {
	const NAME: &'static str = "agent/list";
	const CHANGES_STATE: bool = false;

	type Parameters = Empty;
	type Result = AgentListResult;
	type Error = NoError;
}

/// `agent/refresh`: detects the agents again, for example after the person
/// installed one, and returns the new list (T-0013).
#[derive(Debug, Clone, Copy)]
pub struct AgentRefresh;

impl Method for AgentRefresh {
	const NAME: &'static str = "agent/refresh";
	const CHANGES_STATE: bool = false;

	type Parameters = Empty;
	type Result = AgentListResult;
	type Error = NoError;
}

/// The result of `agent/list` and `agent/refresh`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AgentListResult {
	pub agents: Vec<Agent>,

	/// The sequence number of the topic `agents` that the list reflects. A
	/// client that subscribes with it gets only the updates after the list.
	pub sequence: u64,
}
