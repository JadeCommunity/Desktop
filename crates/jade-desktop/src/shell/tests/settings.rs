//! The settings window (D-0102), without a host: what it draws from the lists, and the intents it sends.

use std::collections::BTreeMap;

use jade_client::ListStatus;
use jade_client::Listing;
use jade_protocol::BooleanSettingValue;
use jade_protocol::IntegerSettingValue;
use jade_protocol::PluginIdentifier;
use jade_protocol::SettingControl;
use jade_protocol::SettingSource;
use jade_protocol::SettingValue;
use jade_protocol::TextSettingControl;
use jade_protocol::TextSettingValue;
use jade_protocol::VariablesSettingValue;
use rune::Env;
use rune::Key;
use rune::KeyEvent;
use rune::Mods;
use rune::Runtime;
use serde_json::Value;
use tokio::sync::mpsc;

use super::application;
use super::runtime_with;
use super::tree;
use crate::shell::Intent;
use crate::shell::Outbox;
use crate::shell::Refusal;
use crate::shell::Reply;
use crate::shell::SettingKey;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// A window tall enough that the settings window shows every field without scrolling.
const SIZE: (f32, f32) = (1120.0, 2800.0);

fn window(state: ShellState) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (outbox, intents) = Outbox::channel();
	let mut runtime = application()
		.with_state(ShellState { outbox, ..state })
		.headless_runtime(SIZE, Env::new(true, 1.0));

	runtime.frame(0.0);

	return (runtime, intents);
}

/// How the path of an element writes `key`.
fn path(key: &str) -> String {
	return key.replace('/', "%2F");
}

fn sent(intents: &mut mpsc::UnboundedReceiver<Intent>) -> Vec<Intent> {
	let mut sent = Vec::new();

	while let Ok(intent) = intents.try_recv() {
		sent.push(intent);
	}

	return sent;
}

fn key(plugin: &str, key: &str) -> SettingKey {
	return SettingKey::new(&PluginIdentifier::new(plugin), key);
}

fn set(plugin: &str, setting: &str, value: SettingValue) -> Intent {
	return Intent::SetSetting { setting: key(plugin, setting), value: Some(value) };
}

fn text(value: &str) -> SettingValue {
	return SettingValue::Text(TextSettingValue { value: value.to_owned() });
}

fn press(runtime: &mut Runtime<ShellState>, key: Key, mods: Mods) {
	runtime.key(KeyEvent { key, mods });
	runtime.frame(0.0);
}

/// Clicks into the editor of the field of `plugin` keyed `setting`, and puts the caret at the end of its text.
fn click_in(runtime: &mut Runtime<ShellState>, plugin: &str, setting: &str) {
	let field = path(&["settings/", plugin, "/", setting].concat());
	let elements = runtime.elements();

	// The box of the field and the editor inside it are both text boxes. The editor comes last.
	let editor = elements
		.iter()
		.rev()
		.find(|element| return element.path.contains(&field) && element.role == "textbox")
		.unwrap_or_else(|| {
			let inside = elements.iter().filter(|element| return element.path.contains(&field));
			let inside = inside.map(|element| return (&element.path, element.role)).collect::<Vec<_>>();

			panic!("{field} has no editor among {inside:?}");
		});

	let [left, top, width, height] = editor.rect;

	runtime.pointer_down(left + width / 2.0, top + height / 2.0);
	runtime.pointer_up(left + width / 2.0, top + height / 2.0);
	runtime.frame(0.0);

	press(runtime, Key::End, Mods { cmd: true, ..Mods::default() });
}

fn type_text(runtime: &mut Runtime<ShellState>, words: &str) {
	press(runtime, Key::Text(words.to_owned()), Mods::default());
}

/// The node of the accessibility tree whose name is `name` and whose value is `value`.
fn node(runtime: &Runtime<ShellState>, name: &str, value: &str) -> Option<Value> {
	fn find(node: &Value, name: &str, value: &str) -> Option<Value> {
		if node["name"] == name && node["value"] == value {
			return Some(node.clone());
		}

		return node["children"]
			.as_array()?
			.iter()
			.find_map(|child| return find(child, name, value));
	}

	let tree = serde_json::from_str(&tree(runtime)).expect("the accessibility tree is JSON");

	return find(&tree, name, value);
}

fn is_read_only(node: &Value) -> bool {
	return node["states"]
		.as_array()
		.is_some_and(|states| return states.iter().any(|state| return state == "read-only"));
}

#[test]
fn settings_button_opens_the_window() {
	let (outbox, _) = Outbox::channel();
	let mut runtime = runtime_with(ShellState { settings: fixtures::plugin_settings(), outbox, ..fixtures::row() });

	assert!(runtime.find("settings/claude-code").is_none());

	runtime.click("settings");
	runtime.frame(0.0);

	assert!(runtime.state.settings_window.is_some());
	assert!(runtime.find("settings/claude-code").is_some());
	assert!(runtime.find("settings/pi").is_some());
	assert!(tree(&runtime).contains("Changes apply to sessions that start after them."));
}

#[test]
fn settings_window_shows_the_state_and_the_plugin_of_each_agent() {
	let (runtime, _) = window(fixtures::settings_window());
	let tree = tree(&runtime);

	assert!(tree.contains("Installed · 2.1.339"));
	assert!(tree.contains("Needs a sign-in · Run pi in a terminal and sign in"));
	assert_eq!(tree.matches("Built in · 0.1.0").count(), 2);
}

#[test]
fn settings_window_shows_the_standard_settings_before_the_declared_ones() {
	let (runtime, _) = window(fixtures::settings_window());
	let top = |setting: &str| return super::vertical(&runtime, &["settings/pi/", setting].concat());

	assert!(top("program") < top("arguments"));
	assert!(top("arguments") < top("environment"));
	assert!(top("environment") < top("theme"));
	assert!(top("theme") < top("temperature"));
	assert!(top("turns") < top("verbose"));
}

/// The scenario "File value": a value that the configuration file sets shows read only.
#[test]
fn settings_window_shows_a_value_of_the_configuration_file_read_only() {
	let (runtime, _) = window(fixtures::settings_window());

	let from_file = node(&runtime, "Arguments", "--model\nsonnet").expect("the arguments of Claude Code show");
	let from_default = node(&runtime, "Arguments", "").expect("the arguments of Pi show");

	assert!(is_read_only(&from_file), "the value of the file can change: {from_file}");
	assert!(
		from_file["description"]
			.as_str()
			.is_some_and(|words| return words.contains("Set in the configuration file"))
	);
	assert!(!is_read_only(&from_default), "a value that the file does not set is read only");
}

#[test]
fn settings_window_sends_a_text_on_return() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Enter, Mods::default());

	assert_eq!(sent(&mut intents), [set("pi", "program", text("pi-next"))]);
}

#[test]
fn settings_window_sends_a_text_when_the_field_loses_the_focus() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Tab, Mods::default());

	assert_eq!(sent(&mut intents), [set("pi", "program", text("pi-next"))]);
	assert!(runtime.state.setting_field(&key("pi", "program")).is_none(), "the draft stays after the field");
}

#[test]
fn settings_window_shows_a_value_that_changed_elsewhere_once_the_field_lost_the_focus() {
	let (mut runtime, _) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Tab, Mods::default());

	let mut settings = fixtures::plugin_settings();

	if let Some(program) = settings[1].settings.iter_mut().find(|setting| return setting.key == "program") {
		program.source = SettingSource::Profile;
		program.control = SettingControl::Text(TextSettingControl {
			value: "/opt/homebrew/bin/pi".to_owned(),
			default: "pi".to_owned(),
			choices: Vec::new(),
		});
	}

	runtime.update(move |state, _| state.show_settings(Listing { entries: settings, status: ListStatus::Ready }));
	runtime.frame(0.0);

	assert!(node(&runtime, "Program", "/opt/homebrew/bin/pi").is_some());
}

#[test]
fn settings_window_sends_nothing_for_a_text_that_did_not_change() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "program");
	press(&mut runtime, Key::Enter, Mods::default());
	press(&mut runtime, Key::Tab, Mods::default());

	assert_eq!(sent(&mut intents), []);
}

#[test]
fn settings_window_sends_variables_one_per_line() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "environment");
	press(&mut runtime, Key::Enter, Mods::default());
	type_text(&mut runtime, "MODE = fast");
	press(&mut runtime, Key::Enter, Mods { cmd: true, ..Mods::default() });

	let variables = BTreeMap::from([("JADE_PROOF", "1"), ("MODE", "fast")])
		.into_iter()
		.map(|(name, value)| return (name.to_owned(), value.to_owned()))
		.collect();

	assert_eq!(
		sent(&mut intents),
		[set("pi", "environment", SettingValue::Variables(VariablesSettingValue { value: variables }))]
	);
}

#[test]
fn settings_window_refuses_a_line_that_is_not_a_variable() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "environment");
	press(&mut runtime, Key::Enter, Mods::default());
	type_text(&mut runtime, "MODE");
	press(&mut runtime, Key::Enter, Mods { cmd: true, ..Mods::default() });

	assert_eq!(sent(&mut intents), []);
	assert!(tree(&runtime).contains("Write MODE as NAME=value"));
}

#[test]
fn settings_window_refuses_a_text_that_is_not_a_whole_number() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "turns");
	type_text(&mut runtime, ".5");
	press(&mut runtime, Key::Enter, Mods::default());

	assert_eq!(sent(&mut intents), []);
	assert!(tree(&runtime).contains("Enter a whole number"));

	press(&mut runtime, Key::Backspace, Mods::default());
	press(&mut runtime, Key::Backspace, Mods::default());

	assert!(!tree(&runtime).contains("Enter a whole number"), "the error stays after the person changed the text");

	type_text(&mut runtime, "5");
	press(&mut runtime, Key::Enter, Mods::default());

	assert_eq!(sent(&mut intents), [set("pi", "turns", SettingValue::Integer(IntegerSettingValue { value: 405 }))]);
}

#[test]
fn settings_window_puts_the_value_back_on_escape() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Escape, Mods::default());

	assert!(node(&runtime, "Program", "pi").is_some(), "the field does not show the value again");
	assert!(runtime.state.settings_window.is_some(), "the first Escape closed the window");

	press(&mut runtime, Key::Tab, Mods::default());

	assert_eq!(sent(&mut intents), []);
}

#[test]
fn settings_window_sends_a_switch_at_once() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	runtime.click("settings/pi/verbose/switch");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [set("pi", "verbose", SettingValue::Boolean(BooleanSettingValue { value: true }))]);
}

#[test]
fn settings_window_sends_a_choice_at_once() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	runtime.click("settings/pi/theme/light");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [set("pi", "theme", text("light"))]);
}

#[test]
fn settings_window_resets_a_value_that_the_profile_keeps() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());
	let resets = runtime
		.elements()
		.into_iter()
		.filter(|element| return element.key.as_deref() == Some("reset") && !element.exiting)
		.map(|element| return element.path)
		.collect::<Vec<_>>();

	assert_eq!(resets.len(), 2, "only the values that the profile keeps can reset: {resets:?}");

	let reset = runtime
		.elements()
		.into_iter()
		.find(|element| {
			return element.key.as_deref() == Some("reset") && element.path.contains(&path("settings/pi/environment"));
		})
		.expect("the variables of Pi can reset");

	let [left, top, width, height] = reset.rect;

	runtime.pointer_down(left + width / 2.0, top + height / 2.0);
	runtime.pointer_up(left + width / 2.0, top + height / 2.0);
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [Intent::SetSetting { setting: key("pi", "environment"), value: None }]);
}

#[test]
fn settings_window_sends_the_draft_when_it_closes() {
	let (mut runtime, mut intents) = window(fixtures::settings_window());

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	runtime.update(|state, _| state.close_settings());
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [set("pi", "program", text("pi-next"))]);
	assert!(runtime.find("settings/pi").is_none());
}

#[test]
fn settings_window_shows_why_the_host_refused_a_value() {
	let (mut runtime, _) = window(fixtures::settings_window());

	runtime.update(|state, _| {
		state.receive(Reply::SettingSet {
			setting: key("pi", "program"),
			result: Err(Refusal::new("The program cannot be empty")),
		});
	});

	runtime.frame(0.0);

	assert!(tree(&runtime).contains("The program cannot be empty"));
}

#[test]
fn settings_window_shows_the_settings_that_the_host_returns() {
	let (mut runtime, _) = window(fixtures::settings_window());
	let mut pi = fixtures::plugin_settings().remove(1);

	if let Some(program) = pi.settings.iter_mut().find(|setting| return setting.key == "program") {
		program.source = SettingSource::Profile;
		program.control = SettingControl::Text(TextSettingControl {
			value: "/opt/homebrew/bin/pi".to_owned(),
			default: "pi".to_owned(),
			choices: Vec::new(),
		});
	}

	runtime.update(move |state, _| state.receive(Reply::SettingSet { setting: key("pi", "program"), result: Ok(pi) }));
	runtime.frame(0.0);

	assert!(node(&runtime, "Program", "/opt/homebrew/bin/pi").is_some());
}
