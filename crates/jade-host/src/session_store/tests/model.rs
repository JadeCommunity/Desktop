use super::support::chunk;
use super::support::details;
use super::support::message;
use super::support::messages;
use crate::session_store::model::Change;
use crate::session_store::model::SessionContent;
use jade_protocol::ContentBlock;
use jade_protocol::MessageChunk;
use jade_protocol::MessageIdentifier;
use jade_protocol::MessageRole;
use jade_protocol::PermissionRequestIdentifier;
use jade_protocol::PermissionRequestStatus;
use jade_protocol::PermissionRequestUpdate;
use jade_protocol::SessionIdentifier;
use jade_protocol::TextContent;
use jade_protocol::ToolCallCategory;
use jade_protocol::ToolCallIdentifier;
use jade_protocol::ToolCallStatus;
use jade_protocol::ToolCallUpdate;
use jade_protocol::TranscriptEntry;
use jade_protocol::Update;

fn thinking(text: &str) -> Update {
	return Update::SessionMessageChunk(MessageChunk {
		session: SessionIdentifier::new("model"),
		message: MessageIdentifier::new("reply"),
		role: MessageRole::Assistant,
		content: ContentBlock::Thinking(TextContent::new(text)),
	});
}

fn permission(status: PermissionRequestStatus) -> Update {
	return Update::SessionPermissionRequest(PermissionRequestUpdate {
		session: SessionIdentifier::new("model"),
		request: PermissionRequestIdentifier::new("request"),
		tool_call: None,
		title: "Run a command".to_owned(),
		options: Vec::new(),
		status,
		selected_option: None,
		answered_by: None,
	});
}

#[test]
fn chunks_join_the_last_block_of_the_same_type() {
	let mut content = SessionContent::default();

	content.apply(&thinking("Let me "));
	content.apply(&thinking("think"));
	content.apply(&chunk("model", "reply", "Hel"));
	content.apply(&chunk("model", "reply", "lo"));

	let snapshot = content.snapshot(details("model"));

	let Some(TranscriptEntry::Message(reply)) = snapshot.transcript.first() else {
		panic!("the transcript holds the reply: {:?}", snapshot.transcript);
	};

	assert_eq!(
		reply.content,
		[ContentBlock::Thinking(TextContent::new("Let me think")), ContentBlock::Text(TextContent::new("Hello"))]
	);
}

#[test]
fn a_message_keeps_its_place_when_it_changes() {
	let mut content = SessionContent::default();

	let first = content.apply(&message("model", "first", "One"));
	content.apply(&message("model", "second", "Two"));
	let changed = content.apply(&message("model", "first", "One, again"));

	let transcript = messages(&content.snapshot(details("model")).transcript);

	assert_eq!(first, Change::Entry(0));
	assert_eq!(changed, Change::Entry(0));
	assert_eq!(transcript, [("first".to_owned(), "One, again".to_owned()), ("second".to_owned(), "Two".to_owned())]);
}

#[test]
fn a_new_tool_call_takes_the_defaults_for_what_its_update_leaves_out() {
	let mut content = SessionContent::default();

	content.apply(&Update::SessionToolCall(ToolCallUpdate {
		session: SessionIdentifier::new("model"),
		tool_call: ToolCallIdentifier::new("read"),
		title: Some("Read a file".to_owned()),
		category: None,
		status: None,
		content: None,
		locations: None,
	}));

	content.apply(&Update::SessionToolCall(ToolCallUpdate {
		session: SessionIdentifier::new("model"),
		tool_call: ToolCallIdentifier::new("read"),
		title: None,
		category: None,
		status: Some(ToolCallStatus::Completed),
		content: None,
		locations: None,
	}));

	let snapshot = content.snapshot(details("model"));

	let Some(TranscriptEntry::ToolCall(tool_call)) = snapshot.transcript.first() else {
		panic!("the transcript holds the tool call: {:?}", snapshot.transcript);
	};

	assert_eq!(tool_call.title, "Read a file");
	assert_eq!(tool_call.category, ToolCallCategory::Other);
	assert_eq!(tool_call.status, ToolCallStatus::Completed);
}

#[test]
fn a_permission_request_waits_until_it_is_answered() {
	let mut content = SessionContent::default();

	content.apply(&permission(PermissionRequestStatus::Pending));
	let waiting = content.snapshot(details("model")).permission_requests.len();

	content.apply(&permission(PermissionRequestStatus::Answered));

	assert_eq!(waiting, 1);
	assert_eq!(content.snapshot(details("model")).permission_requests, []);
}
