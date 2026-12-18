use crate::PlanEntryIdentifier;
use crate::SessionIdentifier;
use crate::open::open_enum;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

open_enum! {
	/// How much an entry of a plan matters, as the agent sees it.
	pub enum PlanEntryPriority {
		/// Matters most.
		High = "high",

		/// Matters.
		Medium = "medium",

		/// Can wait.
		Low = "low",
	}
}

open_enum! {
	/// How far an entry of a plan got.
	pub enum PlanEntryStatus {
		/// Not started.
		Pending = "pending",

		/// The agent works on it.
		Running = "running",

		/// Done.
		Completed = "completed",
	}
}

/// One step of a plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlanEntry {
	/// The agent's own name for the step, with which a driver applies the
	/// agent's later changes of the step after a restart (D-0098). Nothing when
	/// the agent does not name its steps.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub identifier: Option<PlanEntryIdentifier>,

	/// What the step is, for the person.
	pub content: String,

	pub priority: PlanEntryPriority,
	pub status: PlanEntryStatus,
}

/// The plan of a session, such as an agent's todo list. An update replaces it
/// whole (D-0040).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
	/// The steps, in order. Empty when the session has no plan.
	pub entries: Vec<PlanEntry>,
}

/// The update of kind `session/plan`: replaces the plan of the session whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PlanUpdate {
	pub session: SessionIdentifier,
	pub entries: Vec<PlanEntry>,
}
