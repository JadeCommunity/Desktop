//! The turns of a transcript, as the session view draws them (D-0069).
//!
//! A turn is a prompt of the person and what the agent did after it, up to the next prompt. The tool calls and the
//! thinking of a turn fold under one line, with the text the agent wrote between them. The text before the first of
//! them and after the last stays outside the fold, and so does each diff, as a card of its own.

use jade_protocol::ContentBlock;
use jade_protocol::Diff;
use jade_protocol::MessageIdentifier;
use jade_protocol::MessageRole;
use jade_protocol::ToolCall;
use jade_protocol::TranscriptEntry;
use jade_protocol::TranscriptMessage;
use jade_protocol::Turn;
use jade_protocol::TurnState;
use jade_protocol::TurnTimes;

/// One thing the agent did in a turn, in the order of the transcript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step<'transcript> {
	/// A block of text that the agent wrote, in Markdown.
	Text {
		message: &'transcript MessageIdentifier,
		index: usize,
		text: &'transcript str,
	},

	/// A block of the reasoning that the agent shows.
	Thinking {
		message: &'transcript MessageIdentifier,
		index: usize,
		text: &'transcript str,
	},

	ToolCall(&'transcript ToolCall),
}

impl Step<'_> {
	/// Whether the step is work that folds: a tool call or thinking.
	#[must_use]
	pub const fn is_work(&self) -> bool {
		return matches!(self, Self::Thinking { .. } | Self::ToolCall(_));
	}
}

/// A prompt of the person and what the agent did after it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TurnView<'transcript> {
	/// The prompt that started the turn, or `None` for what came before the first prompt.
	pub prompt: Option<&'transcript TranscriptMessage>,

	/// The text the agent wrote before its first tool call or thinking.
	pub lead: Vec<Step<'transcript>>,

	/// The tool calls and the thinking, with the text between them, which fold under one line.
	pub work: Vec<Step<'transcript>>,

	/// The diffs of the turn, each of which shows as a card outside the fold.
	pub diffs: Vec<&'transcript Diff>,

	/// The text the agent wrote after its last tool call or thinking: its answer.
	pub reply: Vec<Step<'transcript>>,
}

impl<'transcript> TurnView<'transcript> {
	/// What tells the turn apart from the others: the identifier of its prompt.
	#[must_use]
	pub fn key(&self) -> Option<&'transcript MessageIdentifier> {
		return self.prompt.map(|prompt| return &prompt.identifier);
	}

	/// The tool calls of the turn.
	pub fn tool_calls(&self) -> impl Iterator<Item = &'transcript ToolCall> + '_ {
		return self.work.iter().filter_map(|step| {
			return match step {
				Step::ToolCall(tool_call) => Some(*tool_call),
				Step::Text { .. } | Step::Thinking { .. } => None,
			};
		});
	}

	/// The tool call the agent works on now: the last one of the turn.
	#[must_use]
	pub fn current_tool_call(&self) -> Option<&'transcript ToolCall> {
		return self.tool_calls().last();
	}

	/// Adds the steps that the agent took after the ones the turn holds.
	fn push(&mut self, steps: Vec<Step<'transcript>>) {
		for step in steps {
			if step.is_work() {
				// The text written since the last work happened between two pieces of work, so it folds with them.
				self.work.append(&mut self.reply);
				self.work.push(step);

				continue;
			}

			if self.work.is_empty() {
				self.lead.push(step);

				continue;
			}

			self.reply.push(step);
		}
	}
}

/// Splits `transcript` into turns, at each prompt of the person.
#[must_use]
pub fn turns(transcript: &[TranscriptEntry]) -> Vec<TurnView<'_>> {
	let mut turns: Vec<TurnView<'_>> = Vec::new();

	for entry in transcript {
		if let TranscriptEntry::Message(message) = entry
			&& message.role == MessageRole::User
		{
			turns.push(TurnView { prompt: Some(message), ..TurnView::default() });

			continue;
		}

		if turns.is_empty() {
			turns.push(TurnView::default());
		}

		let Some(turn) = turns.last_mut() else {
			continue;
		};

		match entry {
			TranscriptEntry::Message(message) => turn.push(steps(message)),
			TranscriptEntry::ToolCall(tool_call) => turn.push(vec![Step::ToolCall(tool_call)]),
			TranscriptEntry::Diff(diff) => turn.diffs.push(diff),
			TranscriptEntry::Unknown(_) => {}
		}
	}

	return turns;
}

/// The text and the thinking of a message of the agent. A block of a kind this version does not know is left out.
fn steps(message: &TranscriptMessage) -> Vec<Step<'_>> {
	let identifier = &message.identifier;

	return message
		.content
		.iter()
		.enumerate()
		.filter_map(|(index, block)| {
			return match block {
				ContentBlock::Text(text) => Some(Step::Text { message: identifier, index, text: &text.text }),
				ContentBlock::Thinking(text) => Some(Step::Thinking { message: identifier, index, text: &text.text }),
				ContentBlock::Unknown(_) => None,
			};
		})
		.collect();
}

/// Whether a turn runs: the agent works, or waits for the person to answer it.
#[must_use]
pub const fn is_running(turn: &Turn) -> bool {
	return matches!(turn.state, TurnState::Running | TurnState::WaitingForAnswer);
}

/// When the turn that answers `prompt` ran, as the host stamped it (T-0060). A turn that ran before the host kept
/// times has none.
#[must_use]
pub fn times_of<'times>(times: &'times [TurnTimes], prompt: Option<&MessageIdentifier>) -> Option<&'times TurnTimes> {
	let prompt = prompt?;

	return times.iter().rev().find(|times| return times.prompt == *prompt);
}

/// The text of a prompt, from its text blocks.
#[must_use]
pub fn prompt_text(prompt: &TranscriptMessage) -> String {
	return prompt
		.content
		.iter()
		.filter_map(|block| {
			return match block {
				ContentBlock::Text(text) => Some(text.text.as_str()),
				ContentBlock::Thinking(_) | ContentBlock::Unknown(_) => None,
			};
		})
		.collect::<Vec<_>>()
		.join("\n\n");
}

/// How long something took, as the interface says it: `42s`, `1m 12s`, `2h 5m`.
#[must_use]
pub fn duration_words(milliseconds: u64) -> String {
	let seconds = milliseconds / 1000;
	let minutes = seconds / 60;
	let hours = minutes / 60;

	if hours > 0 {
		return format!("{hours}h {}m", minutes % 60);
	}

	if minutes > 0 {
		return format!("{minutes}m {}s", seconds % 60);
	}

	return format!("{seconds}s");
}
