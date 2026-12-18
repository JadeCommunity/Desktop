use super::statuses::AgentStatuses;
use crate::socket::Router;
use jade_protocol::AGENTS_TOPIC;
use jade_protocol::ErrorObject;
use jade_protocol::error_code;
use jade_protocol::method::AgentList;
use jade_protocol::method::AgentRefresh;
use jade_protocol::method::Method;

/// Adds `agent/list`, `agent/refresh` and the topic `agents` to `router`.
#[must_use]
pub fn add_agent_methods(router: Router, statuses: &AgentStatuses) -> Router {
	let listing = statuses.clone();
	let refreshing = statuses.clone();

	return router
		.query(AgentList::NAME, move |_parameters| {
			let statuses = listing.clone();

			return async move { return write(&statuses.list()) };
		})
		.query(AgentRefresh::NAME, move |_parameters| {
			let statuses = refreshing.clone();

			return async move { return write(&statuses.refresh().await) };
		})
		.topic(AGENTS_TOPIC, statuses.topic());
}

fn write(result: &impl serde::Serialize) -> Result<serde_json::Value, ErrorObject> {
	return serde_json::to_value(result).map_err(|error| {
		return ErrorObject::new(error_code::INTERNAL_ERROR, format!("the result cannot be written: {error}"));
	});
}
