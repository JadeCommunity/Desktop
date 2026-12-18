//! The configuration options, the slash commands and the usage of an open session: the scenario "Config option",
//! without a host.

use jade_client::SessionReading;
use jade_client::SessionStatus;
use jade_protocol::ConfigurationOptionControl;
use jade_protocol::ConfigurationOptionIdentifier;
use jade_protocol::ConfigurationOptionValue;
use jade_protocol::SelectValue;
use rune::Key;
use rune::KeyEvent;
use rune::Mods;
use rune::Runtime;
use tokio::sync::mpsc;

use super::runtime_with;
use super::tree;
use crate::shell::Intent;
use crate::shell::Outbox;
use crate::shell::SessionOverlay;
use crate::shell::ShellState;
use crate::shell::compact;
use crate::shell::fixtures;

/// The model of Pi in the recording, and the one the person picks.
const SONNET: &str = "example/anthropic/claude-sonnet-5-5";
const OPUS: &str = "Claude Opus 5.5";

fn window(state: ShellState) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (outbox, intents) = Outbox::channel();

	return (runtime_with(ShellState { outbox, ..state }), intents);
}

fn sent(intents: &mut mpsc::UnboundedReceiver<Intent>) -> Vec<Intent> {
	let mut sent = Vec::new();

	while let Ok(intent) = intents.try_recv() {
		sent.push(intent);
	}

	return sent;
}

fn key(runtime: &mut Runtime<ShellState>, key: Key) {
	runtime.key(KeyEvent { key, mods: Mods::default() });
	runtime.frame(0.0);
}

fn draft(runtime: &Runtime<ShellState>) -> String {
	return runtime
		.state
		.open_session()
		.and_then(|open| return runtime.state.composers.get(&open.identifier))
		.map_or_else(String::new, |composer| return composer.draft.text.clone());
}

/// The value of the choice named `name` of the model option of the recording.
fn model_value(name: &str) -> String {
	let snapshot = fixtures::recorded(fixtures::PI_CONFIGURATION);
	let option = snapshot
		.configuration_options
		.iter()
		.find(|option| return option.identifier.as_str() == "model");

	let Some(ConfigurationOptionControl::Select(select)) = option.map(|option| return &option.control) else {
		panic!("the recording has no model to pick");
	};

	return select
		.choices
		.iter()
		.find(|choice| return choice.name == name)
		.map_or_else(String::new, |choice| return choice.value.clone());
}

#[test]
fn session_configuration_option_sends_the_model_that_the_person_picks_and_shows_it_once_the_agent_has_it() {
	let (mut runtime, mut intents) = window(fixtures::pi_configuration());

	sent(&mut intents);
	assert!(tree(&runtime).contains("Claude Sonnet 5.5"), "the select does not show the current model");

	runtime.click("option/model-trigger");
	runtime.frame(0.0);
	runtime.click_by_role("option", OPUS);
	runtime.frame(0.0);

	let option = ConfigurationOptionIdentifier::new("model");
	let value = ConfigurationOptionValue::Select(SelectValue { value: model_value(OPUS) });
	let session = runtime
		.state
		.open_session()
		.map(|open| return open.identifier.clone())
		.expect("a session is open");

	assert_eq!(sent(&mut intents), [Intent::SetOption { session: session.clone(), option, value }]);
	assert!(model_value(OPUS) != SONNET);

	let mut changed = fixtures::recorded(fixtures::PI_CONFIGURATION);

	for option in &mut changed.configuration_options {
		if let ConfigurationOptionControl::Select(select) = &mut option.control
			&& option.identifier.as_str() == "model"
		{
			select.current_value = model_value(OPUS);
		}
	}

	runtime.update(move |state, _| {
		state.show_reading(
			&session,
			SessionReading { state: Some(changed), status: SessionStatus::Ready, closed: Vec::new() },
		);
	});

	runtime.frame(0.0);

	let tree = tree(&runtime);

	assert!(tree.contains(OPUS), "the select does not show the new model");
	assert!(!tree.contains("Claude Sonnet 5.5"));
}

#[test]
fn session_configuration_option_that_keeps_its_value_sends_nothing() {
	let (mut runtime, mut intents) = window(fixtures::pi_configuration());

	sent(&mut intents);
	runtime.update(|state, _| state.choose_option(&ConfigurationOptionIdentifier::new("model"), "Claude Sonnet 5.5"));
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), Vec::<Intent>::new());
}

/// Whether anything keyed `key` is drawn, including an element that is still leaving.
fn drawn(runtime: &Runtime<ShellState>, key: &str) -> bool {
	return runtime
		.elements()
		.iter()
		.any(|element| return element.key.as_deref() == Some(key));
}

/// A press and release at the centre of `rect`, then a frame with no time passing, as on a clock that does not
/// move.
fn press(runtime: &mut Runtime<ShellState>, rect: [f32; 4]) {
	let (horizontal, vertical) = (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0);

	runtime.pointer_move(horizontal, vertical);
	runtime.pointer_down(horizontal, vertical);
	runtime.pointer_up(horizontal, vertical);
	runtime.frame(0.0);
}

/// Opens the picker of `option` and returns the key of its list.
fn open_picker(runtime: &mut Runtime<ShellState>, option: &str) -> String {
	let list = ["option/", option, "-content"].concat();

	runtime.click(&["option/", option, "-trigger"].concat());
	runtime.frame(0.0);
	assert!(drawn(runtime, &list), "the picker of {option} does not open");

	return list;
}

fn assert_closed(runtime: &Runtime<ShellState>, list: &str, how: &str) {
	let overlay = runtime.state.open_session().map(|open| return &open.overlay);

	assert_eq!(overlay, Some(&SessionOverlay::None), "the picker stays open after {how}");
	assert!(!drawn(runtime, list), "the list stays on screen after {how} until time passes");
}

#[test]
fn session_option_pickers_close_at_once_on_a_pick_on_escape_and_on_a_click_outside() {
	for (option, pick) in [("model", OPUS), ("thinkingLevel", "High")] {
		let (mut runtime, _) = window(fixtures::pi_configuration());

		let list = open_picker(&mut runtime, option);
		let choice = runtime
			.find_all_by_role("option", pick)
			.first()
			.map_or_else(|| panic!("the picker of {option} has no {pick}"), |element| return element.rect);

		press(&mut runtime, choice);
		assert_closed(&runtime, &list, "a pick");

		let list = open_picker(&mut runtime, option);

		key(&mut runtime, Key::Escape);
		assert_closed(&runtime, &list, "Escape");

		let list = open_picker(&mut runtime, option);
		let outside = super::rect(&runtime, "session/title");

		press(&mut runtime, outside);
		assert_closed(&runtime, &list, "a click outside");
	}
}

#[test]
fn session_option_picker_closes_when_the_window_loses_focus() {
	let (mut runtime, _) = window(fixtures::pi_configuration());

	runtime.window_focus(true);
	runtime.frame(0.0);

	let list = open_picker(&mut runtime, "model");

	// What a click in another application does.
	runtime.window_focus(false);
	runtime.frame(0.0);
	assert_closed(&runtime, &list, "the window lost focus");
}

#[test]
fn session_slash_lists_the_commands_that_start_with_what_follows_it_and_puts_the_one_picked_in_the_draft() {
	let (mut runtime, mut intents) = window(fixtures::with_slash_commands());

	sent(&mut intents);
	runtime.click("composer/field");
	key(&mut runtime, Key::Text("/".to_owned()));

	assert_eq!(runtime.state.completions().len(), 3);
	assert!(tree(&runtime).contains("/compact"));

	key(&mut runtime, Key::Text("c".to_owned()));

	let names: Vec<&str> = runtime
		.state
		.completions()
		.iter()
		.map(|command| return command.name.as_str())
		.collect();

	assert_eq!(names, ["compact", "clear"]);

	key(&mut runtime, Key::Down);
	key(&mut runtime, Key::Enter);

	assert_eq!(draft(&runtime), "/clear ");
	assert_eq!(sent(&mut intents), Vec::<Intent>::new(), "picking a command sent the prompt");
	assert_eq!(
		runtime.state.completions(),
		Vec::<&jade_protocol::SlashCommand>::new(),
		"the list stays open after the pick"
	);
}

#[test]
fn session_slash_list_closes_on_escape_and_opens_again_when_the_draft_changes() {
	let (mut runtime, _) = window(fixtures::with_slash_commands());

	runtime.click("composer/field");
	key(&mut runtime, Key::Text("/".to_owned()));
	key(&mut runtime, Key::Escape);

	assert_eq!(runtime.state.completions(), Vec::<&jade_protocol::SlashCommand>::new());

	key(&mut runtime, Key::Text("r".to_owned()));

	assert_eq!(runtime.state.completions().len(), 1);
}

#[test]
fn session_header_says_what_the_session_used() {
	let tree = tree(&runtime_with(fixtures::claude_code_edits_and_plan()));

	assert!(tree.contains("11.5K of 1M tokens, $0.01"));
}

#[test]
fn session_counts_read_in_few_figures() {
	assert_eq!(compact(950), "950");
	assert_eq!(compact(11_559), "11.5K");
	assert_eq!(compact(200_000), "200K");
	assert_eq!(compact(1_000_000), "1M");
	assert_eq!(compact(1_250_000), "1.2M");
}
