use super::topic::Topic;
use jade_protocol::ErrorObject;
use jade_protocol::error_code;
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// The future that a method returns.
pub type MethodFuture = Pin<Box<dyn Future<Output = Result<Value, ErrorObject>> + Send>>;

pub(super) type Handler = Arc<dyn Fn(Option<Value>) -> MethodFuture + Send + Sync>;

/// Whether a method changes state. A command needs an idempotency key, and
/// the host runs it once per key (D-0041).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum MethodKind {
	Query,
	Command,
}

#[derive(Clone)]
pub(super) struct Method {
	pub kind: MethodKind,
	pub handler: Handler,
}

/// The methods and the topics that a host serves.
///
/// `initialize`, `subscribe` and `unsubscribe` belong to the connection, and
/// a method with one of those names is never called.
#[derive(Default)]
pub struct Router {
	methods: HashMap<String, Method>,
	topics: HashMap<String, Topic>,
}

impl Router {
	#[must_use]
	pub fn new() -> Self {
		return Self::default();
	}

	/// Adds a method that does not change state. A client can repeat it
	/// freely.
	#[must_use]
	pub fn query<F, Fut>(self, name: impl Into<String>, handler: F) -> Self
	where
		F: Fn(Option<Value>) -> Fut + Send + Sync + 'static,
		Fut: Future<Output = Result<Value, ErrorObject>> + Send + 'static,
	{
		return self.method(name.into(), MethodKind::Query, handler);
	}

	/// Adds a method that changes state. Requests to it carry an idempotency
	/// key, and the host answers a repeated key with the first result without
	/// running the handler again.
	#[must_use]
	pub fn command<F, Fut>(self, name: impl Into<String>, handler: F) -> Self
	where
		F: Fn(Option<Value>) -> Fut + Send + Sync + 'static,
		Fut: Future<Output = Result<Value, ErrorObject>> + Send + 'static,
	{
		return self.method(name.into(), MethodKind::Command, handler);
	}

	/// Adds a topic that clients subscribe to by name.
	#[must_use]
	pub fn topic(mut self, name: impl Into<String>, topic: Topic) -> Self {
		self.topics.insert(name.into(), topic);

		return self;
	}

	pub(super) fn find_method(&self, name: &str) -> Option<&Method> {
		return self.methods.get(name);
	}

	pub(super) fn find_topic(&self, name: &str) -> Option<&Topic> {
		return self.topics.get(name);
	}

	fn method<F, Fut>(mut self, name: String, kind: MethodKind, handler: F) -> Self
	where
		F: Fn(Option<Value>) -> Fut + Send + Sync + 'static,
		Fut: Future<Output = Result<Value, ErrorObject>> + Send + 'static,
	{
		let handler: Handler = Arc::new(move |parameters| return Box::pin(handler(parameters)));
		self.methods.insert(name, Method { kind, handler });

		return self;
	}
}

/// Runs a handler in its own task, so that a panic becomes an error response
/// and a client that disconnects does not stop it halfway.
pub(super) async fn run_handler(handler: &Handler, parameters: Option<Value>) -> Result<Value, ErrorObject> {
	let future = handler(parameters);

	return tokio::spawn(future)
		.await
		.unwrap_or_else(|_| Err(ErrorObject::new(error_code::INTERNAL_ERROR, "the method failed")));
}
