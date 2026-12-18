//! The frames that the driver writes to Claude Code, in the shape its
//! stream-json input expects.

use jade_protocol::PromptContent;
use serde_json::Value;
use serde_json::json;

/// What Claude Code tells the model when the person refuses a tool.
pub const REFUSED_MESSAGE: &str = "The person refused this request.";

/// What Claude Code tells the model when the person dismisses a question.
pub const DISMISSED_MESSAGE: &str = "The person dismissed the question.";

/// Asks for the models, the commands and the permission mode.
pub fn initialize(request: &str) -> Value {
	return control_request(request, &json!({ "subtype": "initialize" }));
}

/// A prompt, as one user message with a block for each piece of text.
pub fn user_message(prompt: &[PromptContent]) -> Value {
	let blocks: Vec<Value> = prompt
		.iter()
		.filter_map(|content| {
			return match content {
				PromptContent::Text(text) => Some(json!({ "type": "text", "text": text.text })),
				PromptContent::Unknown(_) => None,
			};
		})
		.collect();

	return json!({ "type": "user", "message": { "role": "user", "content": blocks } });
}

/// Asks for the settings that apply to the session, which hold its effort.
pub fn get_settings(request: &str) -> Value {
	return control_request(request, &json!({ "subtype": "get_settings" }));
}

/// Changes the effort of the session, as `--effort` sets it at the start.
pub fn set_effort(request: &str, effort: &str) -> Value {
	return control_request(
		request,
		&json!({ "subtype": "apply_flag_settings", "settings": { "effortLevel": effort } }),
	);
}

/// Interrupts the turn that runs.
pub fn interrupt(request: &str) -> Value {
	return control_request(request, &json!({ "subtype": "interrupt" }));
}

/// Changes the model of the session.
pub fn set_model(request: &str, model: &str) -> Value {
	return control_request(request, &json!({ "subtype": "set_model", "model": model }));
}

/// Changes the permission mode of the session.
pub fn set_permission_mode(request: &str, mode: &str) -> Value {
	return control_request(request, &json!({ "subtype": "set_permission_mode", "mode": mode }));
}

/// Lets a tool run, with the input that Claude Code asked about or one the
/// person changed.
pub fn allow(request: &str, input: &Value) -> Value {
	return control_response(request, &json!({ "behavior": "allow", "updatedInput": input }));
}

/// Refuses a tool, with the message that Claude Code shows the model.
pub fn deny(request: &str, message: &str) -> Value {
	return control_response(request, &json!({ "behavior": "deny", "message": message }));
}

fn control_request(request: &str, body: &Value) -> Value {
	return json!({ "type": "control_request", "request_id": request, "request": body });
}

fn control_response(request: &str, body: &Value) -> Value {
	return json!({
		"type": "control_response",
		"response": { "subtype": "success", "request_id": request, "response": body },
	});
}
