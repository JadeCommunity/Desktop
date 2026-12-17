use agent_client_protocol::v1::schema::PermissionOption;
use agent_client_protocol::v1::schema::PermissionOptionKind;
use agent_client_protocol::v1::schema::SessionUpdate;
use agent_client_protocol::v1::schema::StopReason;
use agent_client_protocol::v1::schema::ToolCallUpdate;
use serde::Deserialize;
use serde::Serialize;

/// One thing the agent does during a turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", deny_unknown_fields)]
pub enum Step {
	/// Sends a `session/update` notification.
	Update { update: SessionUpdate },

	/// Sends a `session/request_permission` request and waits for the answer.
	Permission(PermissionStep),

	/// Answers the `session/prompt` request. Later steps do not run.
	#[serde(rename_all = "camelCase")]
	EndTurn { stop_reason: StopReason },

	/// Ends the process in the middle of the turn, without answering the prompt.
	Exit { code: u8 },
}

/// A permission request and what the agent does for each answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PermissionStep {
	pub tool_call: ToolCallUpdate,

	pub options: Vec<PermissionOption>,

	/// Runs when the client selects an option of kind `allow_once` or `allow_always`. The steps
	/// after the permission step run next, unless this list ends the turn.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub allowed: Vec<Step>,

	/// Runs when the client selects another option or cancels. The steps after the permission
	/// step run next, unless this list ends the turn.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub rejected: Vec<Step>,
}

impl Step {
	/// Whether the step ends the turn or the process.
	pub(super) const fn is_final(&self) -> bool {
		return matches!(self, Self::EndTurn { .. } | Self::Exit { .. });
	}
}

impl PermissionStep {
	/// The steps to run for an answer.
	#[must_use]
	pub fn branch(&self, allowed: bool) -> &[Step] {
		if allowed {
			return &self.allowed;
		}

		return &self.rejected;
	}

	/// Whether the option the client selected allows the tool call. `None` when the step has no
	/// option with that identifier.
	#[must_use]
	pub fn allows(&self, selected: &str) -> Option<bool> {
		return self
			.options
			.iter()
			.find(|option| option.option_id.0.as_ref() == selected)
			.map(|option| {
				return matches!(option.kind, PermissionOptionKind::AllowOnce | PermissionOptionKind::AllowAlways);
			});
	}
}
