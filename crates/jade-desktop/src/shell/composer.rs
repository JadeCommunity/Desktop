//! The composer of a session: the draft of the next prompt, and whether it reached the host (D-0081, D-0086).

use jade_protocol::SessionIdentifier;
use jade_protocol::SlashCommand;
use rune::Key;
use rune::KeyEvent;
use rune::TextEdit;

use super::Intent;
use super::MainView;
use super::Refusal;
use super::ShellState;

/// The draft of the next prompt of a session, which the session keeps while the person looks at another.
#[derive(Debug, Default)]
pub struct Composer {
	pub draft: TextEdit,

	pub delivery: Delivery,

	/// The slash command that the arrow keys reached in the list of completions.
	pub completion: usize,

	/// Whether the person closed the list of completions, with Escape, until the draft changes.
	pub completion_dismissed: bool,
}

/// Where the prompt in the composer stands.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum Delivery {
	/// The person writes. Nothing was sent.
	#[default]
	Editing,

	/// The prompt is on its way to the host, and the draft cannot change.
	Sending,

	/// The host did not take the prompt, as when it restarted before it answered (D-0081). The text stays, and nothing
	/// is sent until the person sends it again.
	NotSent(Refusal),
}

impl Composer {
	/// Takes the prompt to send, and marks it on its way. This is the one way a prompt leaves the window.
	///
	/// Returns `None` while a prompt is on its way, when the draft holds only white space, and while a turn runs, since
	/// the first milestone has no queue of prompts (D-0086). The draft keeps its text then.
	pub fn send(&mut self, turn_running: bool) -> Option<String> {
		if self.delivery == Delivery::Sending || turn_running {
			return None;
		}

		let text = self.draft.text.trim();

		if text.is_empty() {
			return None;
		}

		let text = text.to_owned();

		self.delivery = Delivery::Sending;

		return Some(text);
	}

	/// Whether the person can change the draft: not while it is on its way.
	#[must_use]
	pub fn is_editable(&self) -> bool {
		return self.delivery != Delivery::Sending;
	}

	/// What the person typed after a slash at the start of the draft, while it can still be the name of a command:
	/// nothing follows it yet.
	#[must_use]
	pub fn slash_query(&self) -> Option<&str> {
		let query = self.draft.text.strip_prefix('/')?;

		return (!query.contains(char::is_whitespace)).then_some(query);
	}
}

impl ShellState {
	/// The composer of a session, which is empty until the person writes in it.
	pub fn composer_mut(&mut self, session: &SessionIdentifier) -> &mut Composer {
		return self.composers.entry(session.clone()).or_default();
	}

	/// Sends the draft of the open session as a prompt, unless its composer holds it back.
	pub fn send_prompt(&mut self) {
		let Some(session) = self.open_session().map(|open| return open.identifier.clone()) else {
			return;
		};

		let running = self.is_turn_running();

		if let Some(text) = self.composer_mut(&session).send(running) {
			self.outbox.send(Intent::Prompt { session, text });
		}
	}

	/// Asks the host to cancel the running turn of the open session.
	pub fn cancel_turn(&mut self) {
		if !self.is_turn_running() {
			return;
		}

		if let Some(open) = self.open_session() {
			self.outbox.send(Intent::Cancel(open.identifier.clone()));
		}
	}

	/// The slash commands of the open session that complete the draft, while the draft is a slash and the start of a
	/// name, and the person did not close the list.
	#[must_use]
	pub fn completions(&self) -> Vec<&SlashCommand> {
		let Some(open) = self.open_session() else {
			return Vec::new();
		};

		let Some(composer) = self
			.composers
			.get(&open.identifier)
			.filter(|composer| return !composer.completion_dismissed)
		else {
			return Vec::new();
		};

		let (Some(query), Some(state)) = (composer.slash_query(), open.reading.state.as_ref()) else {
			return Vec::new();
		};

		let query = query.to_lowercase();

		return state
			.slash_commands
			.iter()
			.filter(|command| return command.name.to_lowercase().starts_with(&query))
			.collect();
	}

	/// Moves through the list of completions, picks one, or closes the list, when the key is for it. Returns whether
	/// the key was, so that the field does not see it.
	pub fn completion_key(&mut self, event: &KeyEvent) -> bool {
		let names: Vec<String> = self.completions().iter().map(|command| return command.name.clone()).collect();

		let Some(session) = self.open_session().map(|open| return open.identifier.clone()) else {
			return false;
		};

		if names.is_empty() {
			return false;
		}

		let composer = self.composer_mut(&session);
		let last = names.len() - 1;
		let active = composer.completion.min(last);

		match event.key {
			Key::Up => composer.completion = active.checked_sub(1).unwrap_or(last),
			Key::Down => composer.completion = (active + 1) % names.len(),
			Key::Escape => composer.completion_dismissed = true,
			Key::Enter | Key::Tab => self.choose_completion(&names[active]),
			_ => return false,
		}

		return true;
	}

	/// Puts the slash command `name` in the draft, ready for what follows it.
	pub fn choose_completion(&mut self, name: &str) {
		let Some(session) = self.open_session().map(|open| return open.identifier.clone()) else {
			return;
		};

		let composer = self.composer_mut(&session);
		let mut draft = TextEdit::new(["/", name, " "].concat());

		draft.focused = composer.draft.focused;
		composer.draft = draft;
		composer.completion = 0;
	}

	/// The list of completions reached the completion at `index`.
	pub fn set_completion(&mut self, index: usize) {
		if let Some(session) = self.open_session().map(|open| return open.identifier.clone()) {
			self.composer_mut(&session).completion = index;
		}
	}

	/// Closes the list of completions until the draft changes.
	pub fn dismiss_completion(&mut self) {
		if let Some(session) = self.open_session().map(|open| return open.identifier.clone()) {
			self.composer_mut(&session).completion_dismissed = true;
		}
	}

	/// The draft of the open session changed: the list of completions starts again at the top.
	pub fn draft_changed(&mut self) {
		let Some(session) = self.open_session().map(|open| return open.identifier.clone()) else {
			return;
		};

		let composer = self.composer_mut(&session);

		composer.completion = 0;
		composer.completion_dismissed = false;
	}

	/// The host took the prompt of `session`, or did not.
	pub(super) fn prompted(&mut self, session: &SessionIdentifier, result: Result<(), Refusal>) {
		let composer = self.composer_mut(session);

		match result {
			Ok(()) => *composer = Composer::default(),
			Err(refusal) => composer.delivery = Delivery::NotSent(refusal),
		}
	}

	/// The host did not cancel the turn of `session`: the open session says why.
	pub(super) fn not_cancelled(&mut self, session: &SessionIdentifier, refusal: Refusal) {
		if let MainView::Session(open) = &mut self.main
			&& open.identifier == *session
		{
			open.notice = Some(refusal.words);
		}
	}
}
