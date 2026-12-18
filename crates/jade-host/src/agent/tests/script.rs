//! Steps of the scripts of the scripted agent, and what the tests read from
//! the updates of a session.

use jade_protocol::ContentBlock;
use jade_protocol::MessageIdentifier;
use jade_protocol::SessionError;
use jade_protocol::StopReason;
use jade_protocol::TurnState;
use jade_protocol::Update;
use serde_json::Value;
use serde_json::json;

/// Prints `line` to the standard output.
pub fn print(line: &Value) -> Value {
	return json!({ "print": line.to_string() });
}

/// Prints a piece of the reply.
pub fn text(text: &str) -> Value {
	return print(&json!({ "type": "text", "text": text }));
}

/// Prints the end of the turn, with `reason`.
pub fn done(reason: &str) -> Value {
	return print(&json!({ "type": "done", "reason": reason }));
}

/// The turn states of `updates`, in order, each with its stop reason.
pub fn turns(updates: &[Update]) -> Vec<(TurnState, Option<StopReason>)> {
	return updates
		.iter()
		.filter_map(|update| {
			return match update {
				Update::SessionTurn(turn) => Some((turn.state.clone(), turn.stop_reason.clone())),
				_ => None,
			};
		})
		.collect();
}

/// Whether `update` ends a turn.
pub fn ends_turn(update: &Update) -> bool {
	return matches!(update, Update::SessionTurn(turn) if turn.state == TurnState::Idle);
}

/// The texts of the message `message` in `updates`, in order.
pub fn texts_of(updates: &[Update], message: &str) -> Vec<String> {
	let message = MessageIdentifier::new(message);

	return updates
		.iter()
		.filter_map(|update| {
			return match update {
				Update::SessionMessage(update) if update.message == message => {
					Some(text_of(update.content.as_deref()?))
				}
				_ => None,
			};
		})
		.collect();
}

/// Whether `update` sets the message `message`.
pub fn sets_message(update: &Update, message: &str) -> bool {
	return matches!(update, Update::SessionMessage(update) if update.message.as_str() == message);
}

/// The error that `update` sets, when it sets one.
pub fn error_of(update: &Update) -> Option<&SessionError> {
	return match update {
		Update::SessionDetails(details) => details.error.as_ref()?.as_ref(),
		_ => None,
	};
}

fn text_of(content: &[ContentBlock]) -> String {
	return content
		.iter()
		.filter_map(|block| {
			return match block {
				ContentBlock::Text(text) => Some(text.text.as_str()),
				_ => None,
			};
		})
		.collect();
}
