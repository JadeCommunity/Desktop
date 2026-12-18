use jade_protocol::ClientInformation;
use std::sync::Arc;

/// The client that calls a method, as it named itself in `initialize`
/// (D-0097). Nothing checks the name in M-0001 (D-0048). Clones share the
/// name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Caller {
	name: Option<Arc<str>>,
}

impl Caller {
	/// The name that the client gave, if it gave one.
	#[must_use]
	pub fn name(&self) -> Option<&str> {
		return self.name.as_deref();
	}
}

impl From<Option<ClientInformation>> for Caller {
	fn from(client: Option<ClientInformation>) -> Self {
		return Self { name: client.map(|client| return Arc::from(client.name)) };
	}
}
