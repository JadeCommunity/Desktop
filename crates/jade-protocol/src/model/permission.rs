use crate::Answerer;
use crate::PermissionOptionIdentifier;
use crate::PermissionRequestIdentifier;
use crate::SessionIdentifier;
use crate::ToolCallIdentifier;
use crate::open::open_enum;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

open_enum! {
	/// What choosing an option of a permission request does.
	pub enum PermissionOptionKind {
		/// Allows this once.
		AllowOnce = "allowOnce",

		/// Allows this and the same action from now on.
		AllowAlways = "allowAlways",

		/// Refuses this once.
		RejectOnce = "rejectOnce",

		/// Refuses this and the same action from now on.
		RejectAlways = "rejectAlways",
	}
}

/// One answer that a permission request offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionOption {
	pub identifier: PermissionOptionIdentifier,

	/// The label of the option, for the person.
	pub name: String,

	pub kind: PermissionOptionKind,
}

open_enum! {
	/// Where a permission request is.
	pub enum PermissionRequestStatus {
		/// The request waits for an answer.
		Pending = "pending",

		/// A person answered. The first answer wins (D-0028).
		Answered = "answered",

		/// The turn was cancelled or ended before anyone answered.
		Cancelled = "cancelled",
	}
}

/// An agent's request for the person's permission, such as to run a command
/// (D-0028). A plugin never answers one itself (D-0034).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequest {
	pub identifier: PermissionRequestIdentifier,

	/// The tool call that needs the permission, when there is one.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tool_call: Option<ToolCallIdentifier>,

	/// What the agent asks for, for the person.
	pub title: String,

	/// The answers on offer, in the agent's order.
	pub options: Vec<PermissionOption>,

	pub status: PermissionRequestStatus,

	/// The option that was chosen, once the request is answered.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub selected_option: Option<PermissionOptionIdentifier>,

	/// The client that answered, once the request is answered (D-0097).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub answered_by: Option<Answerer>,
}

/// The update of kind `session/permissionRequest`: adds a permission request,
/// or replaces the one with the same identifier whole, as when it is answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRequestUpdate {
	pub session: SessionIdentifier,

	/// The permission request that the update adds or replaces.
	pub request: PermissionRequestIdentifier,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub tool_call: Option<ToolCallIdentifier>,

	pub title: String,
	pub options: Vec<PermissionOption>,
	pub status: PermissionRequestStatus,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub selected_option: Option<PermissionOptionIdentifier>,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub answered_by: Option<Answerer>,
}
