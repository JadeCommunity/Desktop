use agent_client_protocol::v1::schema::RequestPermissionRequest;
use agent_client_protocol::v1::schema::SessionUpdate;

/// Something the agent sent.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
	/// A `session/update` notification.
	Update(SessionUpdate),

	/// A `session/request_permission` request, and how the client answered it.
	Permission(PermissionRecord),
}

/// A permission request and the client's answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionRecord {
	pub request: RequestPermissionRequest,

	/// Whether the client allowed the tool call.
	pub allowed: bool,
}
