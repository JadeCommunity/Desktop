//! The fake agent follows its script, over the same stdio transport a real agent uses.

use crate::support::ChildAgent;
use crate::support::LIMIT;
use crate::support::chunk;
use crate::support::fake_agent;
use crate::support::message_texts;
use crate::support::write_script;
use agent_client_protocol::v1::schema::StopReason;
use jade_fake_agent::client::Conversation;
use jade_fake_agent::client::Event;
use jade_fake_agent::client::Options;
use jade_fake_agent::client::PermissionPolicy;
use serde_json::Value;
use serde_json::json;
use std::path::Path;

fn permission_script() -> Value {
	return json!({
		"turns": [{
			"prompt": "Create a file",
			"steps": [
				chunk("Creating the file."),
				{
					"type": "permission",
					"toolCall": { "toolCallId": "call-1", "title": "Write hello.txt" },
					"options": [
						{ "optionId": "allow", "name": "Allow", "kind": "allow_once" },
						{ "optionId": "reject", "name": "Reject", "kind": "reject_once" },
					],
					"rejected": [{ "type": "update", "update": {
						"sessionUpdate": "tool_call_update", "toolCallId": "call-1", "status": "failed"
					} }, { "type": "endTurn", "stopReason": "end_turn" }],
				},
				{ "type": "update", "update": {
					"sessionUpdate": "tool_call_update", "toolCallId": "call-1", "status": "completed"
				} },
				chunk("Done."),
				{ "type": "endTurn", "stopReason": "end_turn" },
			],
		}],
	});
}

async fn converse(script: &Value, permission: PermissionPolicy, prompts: &[&str]) -> Conversation {
	let path = write_script(script);
	let prompts: Vec<String> = prompts.iter().map(|prompt| return (*prompt).to_owned()).collect();
	let options = Options { permission, timeout: LIMIT };
	let conversation = Conversation::run(fake_agent(&path), options, Path::new("/"), None, &prompts);

	// The limit on each request is inside the conversation. This one also covers opening and closing the connection.
	return tokio::time::timeout(LIMIT * 2, conversation)
		.await
		.expect("the conversation ends in time")
		.expect("the conversation runs");
}

#[tokio::test]
async fn a_scripted_turn_sends_its_chunks_and_ends() {
	let script = json!({ "turns": [{
        "prompt": "Greet me",
        "steps": [chunk("Hel"), chunk("lo, "), chunk("world."), { "type": "endTurn", "stopReason": "end_turn" }],
    }] });

	let conversation = converse(&script, PermissionPolicy::Allow, &["Hi"]).await;

	let turn = &conversation.turns[0];
	assert_eq!(message_texts(&turn.events), ["Hel", "lo, ", "world."]);
	assert_eq!(turn.result, Ok(StopReason::EndTurn));
}

#[tokio::test]
async fn the_stop_reason_of_the_script_ends_the_turn() {
	let script = json!({ "turns": [{
        "prompt": "Go on",
        "steps": [chunk("Part of an answer"), { "type": "endTurn", "stopReason": "max_tokens" }],
    }] });

	let conversation = converse(&script, PermissionPolicy::Allow, &["Hi"]).await;

	assert_eq!(conversation.turns[0].result, Ok(StopReason::MaxTokens));
}

#[tokio::test]
async fn a_second_prompt_plays_the_second_turn() {
	let script = json!({ "turns": [
        { "prompt": "One", "steps": [chunk("first"), { "type": "endTurn", "stopReason": "end_turn" }] },
        { "prompt": "Two", "steps": [chunk("second"), { "type": "endTurn", "stopReason": "end_turn" }] },
    ] });

	let conversation = converse(&script, PermissionPolicy::Allow, &["a", "b"]).await;

	assert_eq!(message_texts(&conversation.turns[1].events), ["second"]);
}

#[tokio::test]
async fn a_prompt_with_no_turn_left_fails() {
	let script = json!({ "turns": [{ "prompt": "One", "steps": [{ "type": "endTurn", "stopReason": "end_turn" }] }] });

	let conversation = converse(&script, PermissionPolicy::Allow, &["a", "b"]).await;

	assert!(conversation.turns[1].result.is_err());
}

#[tokio::test]
async fn an_allowed_permission_request_continues_with_the_tool_call() {
	let conversation = converse(&permission_script(), PermissionPolicy::Allow, &["Create hello.txt"]).await;

	let turn = &conversation.turns[0];
	let Event::Permission(record) = &turn.events[1] else { panic!("the second event is the permission request") };
	assert!(record.allowed);
	assert_eq!(message_texts(&turn.events), ["Creating the file.", "Done."]);
	assert_eq!(turn.events.len(), 4);
}

#[tokio::test]
async fn a_rejected_permission_request_runs_the_rejected_steps() {
	let conversation = converse(&permission_script(), PermissionPolicy::Reject, &["Create hello.txt"]).await;

	let turn = &conversation.turns[0];
	assert_eq!(message_texts(&turn.events), ["Creating the file."]);
	assert_eq!(turn.result, Ok(StopReason::EndTurn));
}

#[tokio::test]
async fn the_agent_announces_what_the_script_says() {
	let script = json!({
		"initialize": {
			"agentCapabilities": { "loadSession": true },
			"authenticationMethods": [{ "id": "login", "name": "Log in" }],
			"agentInformation": { "name": "scripted", "version": "1.0.0" },
		},
		"newSession": {
			"modes": {
				"currentModeId": "ask",
				"availableModes": [{ "id": "ask", "name": "Ask" }, { "id": "code", "name": "Code" }],
			},
			"updates": [{ "sessionUpdate": "available_commands_update", "availableCommands": [
				{ "name": "review", "description": "Review the changes" },
			] }],
		},
	});

	let conversation = converse(&script, PermissionPolicy::Allow, &[]).await;

	assert!(conversation.initialize.agent_capabilities.load_session);
	assert_eq!(conversation.initialize.auth_methods.len(), 1);
	assert_eq!(conversation.initialize.agent_info.expect("the agent names itself").name, "scripted");
	assert_eq!(
		conversation
			.new_session
			.modes
			.expect("the agent announces modes")
			.available_modes
			.len(),
		2
	);
}

#[test]
fn a_script_that_ends_the_process_exits_in_the_middle_of_the_turn() {
	let script = json!({ "turns": [{
        "prompt": "Crash",
        "steps": [chunk("Before the crash"), { "type": "exit", "code": 3 }, { "type": "endTurn", "stopReason": "end_turn" }],
    }] });

	let mut agent = ChildAgent::start(&write_script(&script));

	// The agent accepts no other request before `initialize` is answered, so each request waits for its response.
	agent.send(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": 1 } }));
	agent.read_until_response(1);

	agent.send(
		&json!({ "jsonrpc": "2.0", "id": 2, "method": "session/new", "params": { "cwd": "/", "mcpServers": [] } }),
	);

	let session_id = agent.read_until_response(2).pop().expect("the response is last")["result"]["sessionId"].clone();

	agent.send(&json!({ "jsonrpc": "2.0", "id": 3, "method": "session/prompt", "params": {
        "sessionId": session_id, "prompt": [{ "type": "text", "text": "Crash" }]
    } }));

	let mut messages = Vec::new();

	while let Some(message) = agent.next_message() {
		messages.push(message);
	}

	assert_eq!(agent.wait().code(), Some(3));
	assert!(
		messages
			.iter()
			.any(|message| return message["params"]["update"]["content"]["text"] == "Before the crash")
	);

	assert!(messages.iter().all(|message| return message["id"] != 3), "the prompt gets no answer");
}

#[test]
fn a_script_that_never_ends_a_turn_is_rejected() {
	let path = write_script(&json!({ "turns": [{ "prompt": "Hi", "steps": [chunk("No end")] }] }));
	let mut agent = ChildAgent::start(&path);

	assert_eq!(agent.wait().code(), Some(2));
	assert!(agent.error_output().contains("turn 0"));
}
