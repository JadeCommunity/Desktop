use super::script::done;
use super::script::ends_turn;
use super::script::print;
use super::script::texts_of;
use super::support::Fixture;
use jade_protocol::ConfigurationOptionControl;
use jade_protocol::Update;
use jade_protocol::error_code;
use serde_json::Value;
use serde_json::json;

fn options(model: &str) -> Value {
	return print(&json!({ "type": "options", "model": model }));
}

/// The current model in `update`, when it gives the options.
fn model_of(update: &Update) -> Option<String> {
	let Update::SessionConfigurationOptions(options) = update else {
		return None;
	};

	return options.configuration_options.iter().find_map(|option| {
		return match &option.control {
			ConfigurationOptionControl::Select(select) => Some(select.current_value.clone()),
			_ => None,
		};
	});
}

#[tokio::test]
async fn a_configuration_change_reaches_the_agent() {
	let fixture = Fixture::new(&json!({ "start": [options("small")], "configure": [options("large")] }));
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.updates_until(|update| return model_of(update).is_some()).await;

	let change =
		json!({ "session": session.identifier, "option": "model", "value": { "type": "select", "value": "large" } });
	client
		.call("session/set_config_option", &change)
		.await
		.expect("the option changes");

	let updates = client.updates_until(|update| return model_of(update).is_some()).await;

	assert_eq!(updates.last().and_then(model_of), Some("large".to_owned()));
}

#[tokio::test]
async fn a_configuration_option_change_starts_the_agent_of_a_reopened_session() {
	let mut fixture = Fixture::new(&json!({ "start": [options("small")], "configure": [options("large")] }));
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.updates_until(|update| return model_of(update).is_some()).await;
	drop(client);

	fixture.restart().await;
	assert!(!fixture.sessions.has_agent(&session.identifier));

	let mut client = fixture.client().await;
	client.subscribe(&session.identifier).await;

	let change =
		json!({ "session": session.identifier, "option": "model", "value": { "type": "select", "value": "large" } });
	client
		.call("session/set_config_option", &change)
		.await
		.expect("the option changes");

	client
		.updates_until(|update| return model_of(update).as_deref() == Some("large"))
		.await;

	assert!(fixture.sessions.has_agent(&session.identifier));
}

#[tokio::test]
async fn a_picked_configuration_option_is_set_again_after_a_restart() {
	let script =
		json!({ "start": [options("small")], "configure": ["echo", options("large")], "prompt": [done("endTurn")] });
	let mut fixture = Fixture::new(&script);
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.updates_until(|update| return model_of(update).is_some()).await;

	let change =
		json!({ "session": session.identifier, "option": "model", "value": { "type": "select", "value": "large" } });

	client
		.call("session/set_config_option", &change)
		.await
		.expect("the option changes");

	client
		.updates_until(|update| return model_of(update).as_deref() == Some("large"))
		.await;

	drop(client);
	fixture.restart().await;

	let mut client = fixture.client().await;
	client.subscribe(&session.identifier).await;

	client.prompt(&session.identifier, "hello").await.expect("the prompt is sent");

	let updates = client.updates_until(ends_turn).await;
	let configure = json!({ "type": "configure", "option": "model", "value": { "type": "select", "value": "large" } });

	assert_eq!(texts_of(&updates, "reply-0"), vec![configure.to_string()]);
	assert_eq!(updates.iter().rev().find_map(model_of), Some("large".to_owned()));
}

#[tokio::test]
async fn a_new_session_sends_no_configuration_option() {
	let script = json!({ "start": [options("small")], "configure": ["echo"], "prompt": [done("endTurn")] });
	let fixture = Fixture::new(&script);
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.prompt(&session.identifier, "hello").await.expect("the prompt is sent");

	let updates = client.updates_until(ends_turn).await;

	assert_eq!(updates.iter().rev().find_map(model_of), Some("small".to_owned()));
	assert_eq!(texts_of(&updates, "reply-0"), Vec::<String>::new());
}

#[tokio::test]
async fn a_configuration_value_that_the_agent_does_not_offer_is_refused() {
	let fixture = Fixture::new(&json!({ "start": [options("small")] }));
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	client.updates_until(|update| return model_of(update).is_some()).await;

	let change =
		json!({ "session": session.identifier, "option": "model", "value": { "type": "select", "value": "huge" } });
	let error = client
		.call("session/set_config_option", &change)
		.await
		.expect_err("the value is not a choice");

	assert_eq!(error.code, error_code::CONFIGURATION_OPTION_VALUE_INVALID);
}

#[tokio::test]
async fn a_configuration_option_that_the_agent_does_not_have_is_refused() {
	let fixture = Fixture::new(&json!({}));
	let mut client = fixture.client().await;
	let session = client.create("first").await;

	let change =
		json!({ "session": session.identifier, "option": "speed", "value": { "type": "boolean", "value": true } });
	let error = client
		.call("session/set_config_option", &change)
		.await
		.expect_err("the option is unknown");

	assert_eq!(error.code, error_code::CONFIGURATION_OPTION_NOT_FOUND);
}
