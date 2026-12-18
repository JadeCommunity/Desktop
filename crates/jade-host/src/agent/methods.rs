use super::sessions::Sessions;
use crate::socket::MethodFuture;
use crate::socket::Router;
use jade_protocol::ErrorObject;
use jade_protocol::INDEX_TOPIC;
use jade_protocol::SESSION_TOPIC_PREFIX;
use jade_protocol::SessionCreateParameters;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionParameters;
use jade_protocol::SessionPromptParameters;
use jade_protocol::SessionSetConfigurationOptionParameters;
use jade_protocol::error_code;
use jade_protocol::method::Empty;
use jade_protocol::method::Method;
use jade_protocol::method::MethodError;
use jade_protocol::method::NoError;
use jade_protocol::method::SessionCancel;
use jade_protocol::method::SessionClose;
use jade_protocol::method::SessionCreate;
use jade_protocol::method::SessionDelete;
use jade_protocol::method::SessionList;
use jade_protocol::method::SessionOpen;
use jade_protocol::method::SessionPrompt;
use jade_protocol::method::SessionSetConfigurationOption;
use jade_protocol::method::SessionSettle;
use serde_json::Value;
use std::future::Future;

/// Adds the methods that run sessions to `router`, the topic of each session
/// and the topic of the index.
///
/// The methods are `session/list`, `session/create`, `session/open`,
/// `session/close`, `session/prompt`, `session/cancel`,
/// `session/set_config_option`, `session/settle` and `session/delete`. The
/// topic of a session is `session/<identifier>`, and the topic of the index is
/// `index`.
#[must_use]
pub fn add_session_methods(router: Router, sessions: &Sessions) -> Router {
	let topics = sessions.clone();

	let router = add::<SessionList, _, _>(router, sessions, |sessions, _: Empty| {
		return async move { return Ok::<_, NoError>(sessions.list()) };
	});

	let router = add::<SessionCreate, _, _>(router, sessions, |sessions, parameters: SessionCreateParameters| {
		return async move { return sessions.create(&parameters).await };
	});

	let router = add::<SessionOpen, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
		return async move { return sessions.open(&parameters.session) };
	});

	let router = add::<SessionClose, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
		return async move { return sessions.close(&parameters.session).await };
	});

	let router = add::<SessionPrompt, _, _>(router, sessions, |sessions, parameters: SessionPromptParameters| {
		return async move { return sessions.prompt(&parameters.session, parameters.prompt).await };
	});

	let router = add::<SessionCancel, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
		return async move { return sessions.cancel(&parameters.session).await };
	});

	let router = add::<SessionSetConfigurationOption, _, _>(
		router,
		sessions,
		|sessions, parameters: SessionSetConfigurationOptionParameters| {
			return async move { return sessions.set_configuration_option(parameters).await };
		},
	);

	let router = add::<SessionSettle, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
		return async move { return sessions.settle(&parameters.session) };
	});

	let router = add::<SessionDelete, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
		return async move { return sessions.delete(&parameters.session) };
	});

	return router
		.topic(INDEX_TOPIC, sessions.index_topic())
		.topic_family(SESSION_TOPIC_PREFIX, move |identifier| {
			return topics.topic(&SessionIdentifier::new(identifier));
		});
}

/// Adds the method `M`, which `call` runs with the decoded parameters. A
/// method that changes state needs an idempotency key (D-0041).
fn add<M, F, Fut>(router: Router, sessions: &Sessions, call: F) -> Router
where
	M: Method,
	M::Parameters: Send + 'static,
	M::Result: Send + 'static,
	M::Error: Send + 'static,
	F: Fn(Sessions, M::Parameters) -> Fut + Copy + Send + Sync + 'static,
	Fut: Future<Output = Result<M::Result, M::Error>> + Send + 'static,
{
	let sessions = sessions.clone();

	let handler = move |parameters: Option<Value>| -> MethodFuture {
		let sessions = sessions.clone();

		return Box::pin(async move {
			let parameters = decode::<M::Parameters>(parameters)?;
			let result = call(sessions, parameters).await.map_err(|error| return encode_error(&error))?;

			return serde_json::to_value(result).map_err(|error| {
				return ErrorObject::new(error_code::INTERNAL_ERROR, format!("the result cannot be written: {error}"));
			});
		});
	};

	if M::CHANGES_STATE {
		return router.command(M::NAME, handler);
	}

	return router.query(M::NAME, handler);
}

fn decode<T>(parameters: Option<Value>) -> Result<T, ErrorObject>
where
	T: serde::de::DeserializeOwned,
{
	let invalid = |message: String| return ErrorObject::new(error_code::INVALID_PARAMS, message);
	let parameters = parameters.ok_or_else(|| return invalid("the method needs parameters".to_owned()))?;

	return serde_json::from_value(parameters).map_err(|error| return invalid(error.to_string()));
}

fn encode_error(error: &impl MethodError) -> ErrorObject {
	return error.to_error_object().unwrap_or_else(|encoding| {
		return ErrorObject::new(
			error_code::INTERNAL_ERROR,
			format!("{error}, and the error cannot be written: {encoding}"),
		);
	});
}
