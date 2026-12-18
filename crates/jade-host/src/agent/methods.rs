use super::sessions::Sessions;
use crate::socket::Router;
use crate::socket::add_method;
use jade_protocol::INDEX_TOPIC;
use jade_protocol::SESSION_TOPIC_PREFIX;
use jade_protocol::SessionCreateParameters;
use jade_protocol::SessionIdentifier;
use jade_protocol::SessionParameters;
use jade_protocol::SessionPromptParameters;
use jade_protocol::SessionSetConfigurationOptionParameters;
use jade_protocol::method::Empty;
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

	let router = add_method::<SessionList, _, _, _, _>(router, sessions, |sessions, _: Empty| {
		return async move { return Ok::<_, NoError>(sessions.list()) };
	});

	let router =
		add_method::<SessionCreate, _, _, _, _>(router, sessions, |sessions, parameters: SessionCreateParameters| {
			return async move { return sessions.create(&parameters).await };
		});

	let router = add_method::<SessionOpen, _, _, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
		return async move { return sessions.open(&parameters.session) };
	});

	let router = add_method::<SessionClose, _, _, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
		return async move { return sessions.close(&parameters.session).await };
	});

	let router =
		add_method::<SessionPrompt, _, _, _, _>(router, sessions, |sessions, parameters: SessionPromptParameters| {
			return async move { return sessions.prompt(&parameters.session, parameters.prompt).await };
		});

	let router =
		add_method::<SessionCancel, _, _, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
			return async move { return sessions.cancel(&parameters.session).await };
		});

	let router = add_method::<SessionSetConfigurationOption, _, _, _, _>(
		router,
		sessions,
		|sessions, parameters: SessionSetConfigurationOptionParameters| {
			return async move { return sessions.set_configuration_option(parameters).await };
		},
	);

	let router =
		add_method::<SessionSettle, _, _, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
			return async move { return sessions.settle(&parameters.session) };
		});

	let router =
		add_method::<SessionDelete, _, _, _, _>(router, sessions, |sessions, parameters: SessionParameters| {
			return async move { return sessions.delete(&parameters.session) };
		});

	return router
		.topic(INDEX_TOPIC, sessions.index_topic())
		.topic_family(SESSION_TOPIC_PREFIX, move |identifier| {
			return topics.topic(&SessionIdentifier::new(identifier));
		});
}
