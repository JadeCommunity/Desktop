use jade_protocol::SessionSnapshot;
use rune::El;
use rune::KeyEvent;
use rune::TextEdit;
use rune::Tx;
use rune::col;
use rune::el;
use rune::row;
use rune::text;

use crate::components::Completion;
use crate::components::CompletionList;
use crate::components::IconButton;
use crate::components::OptionSelect;
use crate::components::PromptField;
use crate::icons::generated::REICON_ARROW_UP;
use crate::icons::generated::REICON_STOP_FILLED;
use crate::shell::Composer;
use crate::shell::Delivery;
use crate::shell::OpenSession;
use crate::shell::ShellState;
use crate::shell::option_choices;
use crate::theme::Theme;

/// What the empty field says, and what a screen reader calls it.
pub(super) const PLACEHOLDER: &str = "Ask the agent";

/// What the empty field says when the agent offers slash commands.
const PLACEHOLDER_WITH_COMMANDS: &str = "Ask the agent, or type / for a command";

/// The key of the card of the composer, over which the list of slash commands opens.
const COMPOSER_KEY: &str = "composer";

/// The composer of the open session: the draft, and under it a line about the prompt, then at the right the
/// configuration options such as the model (D-0100) and the button that sends the draft, or stops the turn while one
/// runs. A prompt that did not reach the host stays, marked as not sent
/// (D-0081). While a turn runs the draft waits, since the first milestone has no queue of prompts (D-0086). A slash at
/// the start of the draft opens the slash commands of the agent.
pub fn composer(
	state: &ShellState,
	open: &OpenSession,
	snapshot: &SessionSnapshot,
	theme: &Theme,
	layer: &mut Vec<El>,
) -> El {
	let empty = TextEdit::default();
	let composer = state.composers.get(&open.identifier);
	let draft = composer.map_or(&empty, |composer| return &composer.draft);
	let running = state.is_turn_running();
	let session = open.identifier.clone();

	let placeholder = placeholder(snapshot);

	completions(state, composer.map_or(0, |composer| return composer.completion), theme, layer);

	let field = PromptField::new(draft, placeholder)
		.read_only(composer.is_some_and(|composer| return !composer.is_editable()))
		.on_edit(move |state: &mut ShellState| return Some(&mut state.composer_mut(&session).draft))
		.on_submit(|state: &mut ShellState, _: &mut Tx| state.send_prompt())
		.on_change(|state: &mut ShellState, _: &mut Tx| state.draft_changed())
		.on_key_preview(|state: &mut ShellState, event: &KeyEvent, _: &mut Tx| return state.completion_key(event))
		.build(theme)
		.key("composer/field");

	return card(
		theme,
		field,
		status(composer, running, theme),
		options(open, snapshot, theme, layer),
		action(composer, running, theme),
	);
}

/// The card of a composer: the field, and under it the line about the prompt at the left, then the settings and the
/// button at the right.
pub(super) fn card(theme: &Theme, field: El, status: Option<El>, settings: Vec<El>, action: El) -> El {
	let footer = row()
		.key("composer/footer")
		.w_full()
		.gap(theme.spacing.small)
		.items_center()
		.children(status)
		.child(el().grow(1.0))
		.children(settings)
		.child(action);

	return col()
		.key(COMPOSER_KEY)
		.w_full()
		.fill(theme.colors.background_surface)
		.border(theme.sizes.divider, theme.colors.border_default)
		.radius(theme.radii.large)
		.padding(theme.spacing.small)
		.gap(theme.spacing.extra_small)
		.child(field)
		.child(footer);
}

/// What the empty field says: that a slash opens the commands, when the agent has any.
const fn placeholder(snapshot: &SessionSnapshot) -> &'static str {
	if snapshot.slash_commands.is_empty() {
		return PLACEHOLDER;
	}

	return PLACEHOLDER_WITH_COMMANDS;
}

/// The slash commands that complete the draft, in a list over the composer.
fn completions(state: &ShellState, active: usize, theme: &Theme, layer: &mut Vec<El>) {
	let completions: Vec<Completion> = state
		.completions()
		.into_iter()
		.map(|command| {
			return Completion {
				identifier: command.name.clone(),
				label: ["/", command.name.as_str()].concat(),
				// A description of several lines would spill out of its row.
				description: command.description.split_whitespace().collect::<Vec<_>>().join(" "),
				hint: command.input_hint.clone(),
			};
		})
		.collect();

	let active = active.min(completions.len().saturating_sub(1));

	CompletionList::new("composer/completions", COMPOSER_KEY, "Slash commands")
		.open(!completions.is_empty())
		.active(Some(active))
		.completions(completions)
		.on_active(|state: &mut ShellState, index| state.set_completion(index))
		.on_choose(|state: &mut ShellState, name: &str, _: &mut Tx| state.choose_completion(name))
		.on_close(|state: &mut ShellState| state.dismiss_completion())
		.build(theme, layer);
}

/// A select for each configuration option of the session, such as its model and its mode (D-0069). A new value
/// shows once the agent takes it.
fn options(open: &OpenSession, snapshot: &SessionSnapshot, theme: &Theme, layer: &mut Vec<El>) -> Vec<El> {
	return snapshot
		.configuration_options
		.iter()
		.map(|option| {
			let (names, current) = option_choices(option);
			let identifier = option.identifier.clone();
			let toggling = option.identifier.clone();
			let choosing = option.identifier.clone();

			return OptionSelect::new(["option/", identifier.as_str()].concat(), option.name.as_str(), &names)
				.current(current)
				.open(open.is_choosing(&identifier))
				.on_toggle(move |state: &mut ShellState| state.toggle_option(&toggling))
				.on_close(|state: &mut ShellState| state.close_option())
				.on_choose(move |state: &mut ShellState, name: &str, _: &mut Tx| state.choose_option(&choosing, name))
				.build(theme, layer);
		})
		.collect();
}

/// Stop while a turn runs, and otherwise send, which waits for text.
fn action(composer: Option<&Composer>, running: bool, theme: &Theme) -> El {
	if running {
		return IconButton::new(&REICON_STOP_FILLED, "Stop the turn")
			.on_press(|state: &mut ShellState, _: &mut Tx| state.cancel_turn())
			.build(theme)
			.key("composer/stop");
	}

	let ready = composer.is_some_and(|composer| {
		return composer.is_editable() && !composer.draft.text.trim().is_empty();
	});

	return IconButton::primary(&REICON_ARROW_UP, "Send")
		.disabled(!ready)
		.on_press(|state: &mut ShellState, _: &mut Tx| state.send_prompt())
		.build(theme)
		.key("composer/send");
}

/// A line at the left of the footer about the prompt: that it did not reach the host and why, that it is on its way, or
/// that it waits for the turn to end.
pub(super) fn status(composer: Option<&Composer>, running: bool, theme: &Theme) -> Option<El> {
	let composer = composer?;
	let colors = &theme.colors;

	// The padding lines the words up with the text of the field above them.
	let line = |words: String, key: &str| {
		return text(words)
			.key(key)
			.font(theme.typography.caption)
			.truncate()
			.shrink()
			.pl(theme.spacing.small);
	};

	return match &composer.delivery {
		Delivery::NotSent(refusal) => Some(
			line(["Not sent: ", refusal.words.as_str()].concat(), "composer/not-sent")
				.role("alert")
				.color(colors.danger.foreground),
		),
		Delivery::Sending => Some(line("Sending".to_owned(), "composer/sending").color(colors.text_tertiary)),
		Delivery::Editing if running && !composer.draft.text.trim().is_empty() => Some(
			line("Send it when the turn ends, or stop the turn".to_owned(), "composer/waiting")
				.color(colors.text_tertiary),
		),
		Delivery::Editing => None,
	};
}
