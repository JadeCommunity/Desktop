use std::collections::BTreeMap;

use jade_protocol::MessageIdentifier;
use jade_protocol::MessageRole;
use jade_protocol::SessionSnapshot;
use jade_protocol::Timestamp;
use jade_protocol::TranscriptEntry;
use jade_protocol::Turn;
use jade_protocol::TurnState;

/// How long the turns that the window watched worked.
///
/// The model puts no time on turns (D-0040), so the window times each turn it sees start and end, by the prompt the
/// turn answers. A turn that ran before the window opened the session has no time.
#[derive(Debug, Default)]
pub struct TurnClock {
	/// The prompt of the running turn that the window saw start, and when it started.
	running: Option<(Option<MessageIdentifier>, Timestamp)>,

	/// How long each watched turn worked, in milliseconds, by its prompt.
	worked: BTreeMap<Option<MessageIdentifier>, u64>,
}

impl TurnClock {
	/// Follows the turn of a session from `before` to `after`, a change that the window saw at `at`.
	pub fn observe(&mut self, before: Option<&SessionSnapshot>, after: &SessionSnapshot, at: Timestamp) {
		let was_running = before.is_some_and(|state| return is_running(&state.turn));

		if !was_running && is_running(&after.turn) && before.is_some() {
			self.running = Some((last_prompt(after), at));
		}

		if was_running
			&& !is_running(&after.turn)
			&& let Some((prompt, since)) = self.running.take()
		{
			self.worked.insert(prompt, at.0.saturating_sub(since.0));
		}
	}

	/// How long the running turn that answers `prompt` has worked at `now`, if the window saw it start.
	#[must_use]
	pub fn running_for(&self, prompt: Option<&MessageIdentifier>, now: Timestamp) -> Option<u64> {
		let (running, since) = self.running.as_ref()?;

		return (running.as_ref() == prompt).then(|| return now.0.saturating_sub(since.0));
	}

	/// How long the finished turn that answered `prompt` worked, if the window watched it.
	#[must_use]
	pub fn worked(&self, prompt: Option<&MessageIdentifier>) -> Option<u64> {
		return self.worked.get(&prompt.cloned()).copied();
	}
}

/// Whether a turn runs: the agent works, or waits for the person to answer it.
#[must_use]
pub const fn is_running(turn: &Turn) -> bool {
	return matches!(turn.state, TurnState::Running | TurnState::WaitingForAnswer);
}

/// The last prompt of the transcript, which the running turn answers.
fn last_prompt(state: &SessionSnapshot) -> Option<MessageIdentifier> {
	return state.transcript.iter().rev().find_map(|entry| {
		return match entry {
			TranscriptEntry::Message(message) if message.role == MessageRole::User => Some(message.identifier.clone()),
			_ => None,
		};
	});
}
