use rune::El;
use rune::TextEdit;
use rune::Tx;
use rune::col;
use rune::el;
use rune::row;
use rune::text;

use crate::components::IconButton;
use crate::components::PromptField;
use crate::icons::generated::REICON_ARROW_UP;
use crate::icons::generated::REICON_STOP_FILLED;
use crate::shell::Composer;
use crate::shell::Delivery;
use crate::shell::OpenSession;
use crate::shell::ShellState;
use crate::theme::Theme;

/// What the empty field says, and what a screen reader calls it.
const PLACEHOLDER: &str = "Ask the agent";

/// The composer of the open session: the draft, and the button that sends it, or stops the turn while one runs. A
/// prompt that did not reach the host stays, marked as not sent (D-0081). While a turn runs the draft waits, since
/// the first milestone has no queue of prompts (D-0086).
pub fn composer(state: &ShellState, open: &OpenSession, theme: &Theme) -> El {
	let empty = TextEdit::default();
	let composer = state.composers.get(&open.identifier);
	let draft = composer.map_or(&empty, |composer| return &composer.draft);
	let running = state.is_turn_running();
	let session = open.identifier.clone();

	let field = PromptField::new(draft, PLACEHOLDER)
		.read_only(composer.is_some_and(|composer| return !composer.is_editable()))
		.on_edit(move |state: &mut ShellState| return &mut state.composer_mut(&session).draft)
		.on_submit(|state: &mut ShellState, _: &mut Tx| state.send_prompt())
		.build()
		.key("composer/field");

	let footer = row()
		.key("composer/footer")
		.w_full()
		.gap(theme.spacing.small)
		.items_center()
		.children(status(composer, running, theme))
		.child(el().grow(1.0))
		.child(action(composer, running));

	return col()
		.key("composer")
		.w_full()
		.fill(theme.colors.background_surface)
		.border(theme.sizes.divider, theme.colors.border_default)
		.radius(theme.radii.large)
		.padding(theme.spacing.small)
		.gap(theme.spacing.extra_small)
		.child(field)
		.child(footer);
}

/// Stop while a turn runs, and otherwise send, which waits for text.
fn action(composer: Option<&Composer>, running: bool) -> El {
	if running {
		return IconButton::new(&REICON_STOP_FILLED, "Stop the turn")
			.on_press(|state: &mut ShellState, _: &mut Tx| state.cancel_turn())
			.build()
			.key("composer/stop");
	}

	let ready = composer.is_some_and(|composer| {
		return composer.is_editable() && !composer.draft.text.trim().is_empty();
	});

	return IconButton::primary(&REICON_ARROW_UP, "Send")
		.disabled(!ready)
		.on_press(|state: &mut ShellState, _: &mut Tx| state.send_prompt())
		.build()
		.key("composer/send");
}

/// A line beside the button about the prompt: that it did not reach the host and why, that it is on its way, or that
/// it waits for the turn to end.
fn status(composer: Option<&Composer>, running: bool, theme: &Theme) -> Option<El> {
	let composer = composer?;
	let colors = &theme.colors;
	let line = |words: String, key: &str| {
		return text(words).key(key).font(theme.typography.caption).truncate().shrink();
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
