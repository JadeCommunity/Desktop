//! The settings window (D-0107, D-0102), without a host: its pages, what it draws from the lists, and the intents it
//! sends.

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
use rune::Key;
use rune::KeyEvent;
use rune::Mods;
use rune::Runtime;
use serde_json::Value;
use tokio::sync::mpsc;

use super::element;
use super::runtime_with;
use super::tree;
use crate::shell::Intent;
use crate::shell::Outbox;
use crate::shell::Refusal;
use crate::shell::Reply;
use crate::shell::SettingKey;
use crate::shell::SettingsPage;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// A way for the person to close the window.
type Closing = fn(&mut Runtime<ShellState>);

/// The window on the page of `plugin`, with the receiver of the intents that it sends.
fn page_of(plugin: &str) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	return window(fixtures::settings_plugin(plugin));
}

fn window(state: ShellState) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (outbox, intents) = Outbox::channel();
	let runtime = runtime_with(ShellState { outbox, ..state });

	return (runtime, intents);
}

/// The page that the settings window shows, or `None` while it is closed.
fn page(runtime: &Runtime<ShellState>) -> Option<&SettingsPage> {
	return runtime.state.settings_window.as_ref().map(|window| return &window.page);
}

fn plugin_page(plugin: &str) -> SettingsPage {
	return SettingsPage::Plugins { open: Some(PluginIdentifier::new(plugin)) };
}

/// Scrolls the page until the element keyed `key` shows, as the fields of a long page start below its fold.
fn show(runtime: &mut Runtime<ShellState>, key: &str) {
	let key = key.to_owned();

	runtime.update(move |_, transaction| transaction.scroll_into_view(key));
	runtime.frame(0.0);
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
	let key = ["settings/", plugin, "/", setting].concat();

	show(runtime, &key);

	let field = path(&key);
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

/// The first node of the accessibility tree that `matches`.
fn find_node(runtime: &Runtime<ShellState>, matches: impl Fn(&Value) -> bool) -> Option<Value> {
	fn find(node: &Value, matches: &impl Fn(&Value) -> bool) -> Option<Value> {
		if matches(node) {
			return Some(node.clone());
		}

		return node["children"]
			.as_array()?
			.iter()
			.find_map(|child| return find(child, matches));
	}

	let tree = serde_json::from_str(&tree(runtime)).expect("the accessibility tree is JSON");

	return find(&tree, &matches);
}

/// The node of the accessibility tree whose name is `name` and whose value is `value`.
fn node(runtime: &Runtime<ShellState>, name: &str, value: &str) -> Option<Value> {
	return find_node(runtime, |node| return node["name"] == name && node["value"] == value);
}

/// Whether the element keyed `key` has the focus.
fn is_focused(runtime: &Runtime<ShellState>, key: &str) -> bool {
	return element(runtime, key).is_some_and(|element| return element.focused);
}

/// Whether the settings window is open and the backdrop under it shows.
fn is_open(runtime: &Runtime<ShellState>) -> bool {
	return runtime.state.settings_window.is_some() && runtime.find("settings-scrim").is_some();
}

fn is_read_only(node: &Value) -> bool {
	return node["states"]
		.as_array()
		.is_some_and(|states| return states.iter().any(|state| return state == "read-only"));
}

/// The scenario "Open the settings": the button opens the window on a dimmed backdrop, on its first page, Appearance
/// (D-0107), and the entry of Plugins lists a row for each plugin.
#[test]
fn settings_button_opens_the_window_on_its_first_page_and_plugins_lists_the_plugins() {
	let (outbox, _) = Outbox::channel();
	let mut runtime = runtime_with(ShellState { settings: fixtures::plugin_settings(), outbox, ..fixtures::row() });

	assert!(!is_open(&runtime));

	runtime.click("settings");
	runtime.frame(0.0);

	assert!(is_open(&runtime), "the window or its backdrop does not show");
	assert_eq!(page(&runtime), Some(&SettingsPage::Appearance { open: None }));
	assert!(
		find_node(&runtime, |node| return node["name"] == "Appearance" && node["current"] == "page").is_some(),
		"the entry of Appearance is not the current page"
	);

	runtime.click("settings/page/plugins");
	runtime.frame(0.0);

	assert_eq!(page(&runtime), Some(&SettingsPage::Plugins { open: None }));
	assert!(
		find_node(&runtime, |node| return node["name"] == "Plugins" && node["current"] == "page").is_some(),
		"the entry of Plugins is not the current page"
	);

	assert!(runtime.find("settings/plugins/claude-code").is_some());
	assert!(runtime.find("settings/plugins/pi").is_some());
}

#[test]
fn settings_window_lists_its_pages_in_order() {
	assert_eq!(SettingsPage::ENTRIES.map(|entry| return entry.title()), ["Appearance", "Plugins"]);
	assert_eq!(SettingsPage::default(), SettingsPage::ENTRIES[0]);
}

/// The scenario "Plugin rows": each row shows the plugin's mark, name and version, and the state of its agent.
#[test]
fn settings_window_shows_the_mark_name_version_and_state_of_each_plugin() {
	let (runtime, _) = window(fixtures::settings_window());
	let tree = tree(&runtime);

	assert!(tree.contains("Claude Code"));
	assert!(tree.contains("Installed · 2.1.339"));
	assert!(tree.contains("Needs a sign-in · Run pi in a terminal and sign in"));
	assert_eq!(tree.matches("Built in · 0.1.0").count(), 2);

	for plugin in ["claude-code", "pi"] {
		let mark = ["settings/plugins/", plugin, "/leading"].concat();

		assert!(runtime.find(&mark).is_some(), "the row of {plugin} has no mark");
	}
}

#[test]
fn settings_window_says_when_the_host_has_not_sent_the_plugins() {
	let (runtime, _) = window(ShellState { settings: Vec::new(), ..fixtures::settings_window() });

	assert!(tree(&runtime).contains("The host has not sent the plugins yet"));
}

#[test]
fn settings_window_shows_a_plugin_without_an_agent_by_its_identifier() {
	let mut state = fixtures::settings_window();

	state.agents.retain(|agent| return agent.plugin.as_str() != "pi");

	let (runtime, _) = window(state);

	assert!(runtime.find("settings/plugins/pi").is_some());
	assert!(runtime.find("settings/plugins/pi/leading").is_none(), "a plugin without an agent shows a mark");
	assert!(find_node(&runtime, |node| return node["name"] == "pi" && node["role"] == "list-item").is_some());
}

/// The scenario "Open a plugin": a row opens the page of its plugin, and going back shows the list again.
#[test]
fn settings_window_opens_the_page_of_a_plugin_from_its_row_and_goes_back() {
	let (mut runtime, _) = window(fixtures::settings_window());

	runtime.click("settings/plugins/claude-code");
	runtime.frame(0.0);

	assert_eq!(page(&runtime), Some(&plugin_page("claude-code")));
	assert!(runtime.find("settings/claude-code/program").is_some(), "the page shows no settings");
	assert!(runtime.find("settings/plugins/pi").is_none(), "the list stays under the page");
	assert!(is_focused(&runtime, "settings/back"), "the focus does not move to the way back");

	runtime.click("settings/back");
	runtime.frame(0.0);

	assert_eq!(page(&runtime), Some(&SettingsPage::Plugins { open: None }));
	assert!(runtime.find("settings/plugins/pi").is_some());
	assert!(is_focused(&runtime, "settings/plugins/claude-code"), "the focus does not go back to the row");
}

#[test]
fn settings_window_goes_back_to_the_list_from_the_entry_of_plugins() {
	let (mut runtime, _) = page_of("pi");

	runtime.click("settings/page/plugins");
	runtime.frame(0.0);

	assert_eq!(page(&runtime), Some(&SettingsPage::Plugins { open: None }));
}

#[test]
fn settings_window_opens_the_page_of_a_plugin_with_the_keyboard() {
	let (mut runtime, _) = window(fixtures::settings_window());

	runtime.update(|_, transaction| transaction.focus("settings/plugins/pi", true));
	runtime.frame(0.0);
	press(&mut runtime, Key::Enter, Mods::default());

	assert_eq!(page(&runtime), Some(&plugin_page("pi")));
	assert!(is_focused(&runtime, "settings/back"));
}

#[test]
fn settings_window_shows_the_state_and_the_version_on_the_page_of_a_plugin() {
	let (runtime, _) = page_of("pi");
	let tree = tree(&runtime);

	assert!(tree.contains("Needs a sign-in · Run pi in a terminal and sign in"));
	assert!(tree.contains("Built in · 0.1.0"));
	assert!(tree.contains("Changes apply to sessions that start after them."));
}

#[test]
fn settings_window_shows_the_standard_settings_before_the_declared_ones() {
	let (runtime, _) = page_of("pi");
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
	let (claude_code, _) = page_of("claude-code");
	let (pi, _) = page_of("pi");

	let from_file = node(&claude_code, "Arguments", "--model\nsonnet").expect("the arguments of Claude Code show");
	let from_default = node(&pi, "Arguments", "").expect("the arguments of Pi show");

	assert!(is_read_only(&from_file), "the value of the file can change: {from_file}");

	let note = from_file["description"].as_str();

	assert!(note.is_some_and(|words| return words.contains("Set in the configuration file")));
	assert!(!is_read_only(&from_default), "a value that the file does not set is read only");
}

#[test]
fn settings_window_sends_a_text_on_return() {
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Enter, Mods::default());

	assert_eq!(sent(&mut intents), [set("pi", "program", text("pi-next"))]);
}

#[test]
fn settings_window_sends_a_text_when_the_field_loses_the_focus() {
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Tab, Mods::default());

	assert_eq!(sent(&mut intents), [set("pi", "program", text("pi-next"))]);
	assert!(runtime.state.setting_field(&key("pi", "program")).is_none(), "the draft stays after the field");
}

#[test]
fn settings_window_shows_a_value_that_changed_elsewhere_once_the_field_lost_the_focus() {
	let (mut runtime, _) = page_of("pi");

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
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "program");
	press(&mut runtime, Key::Enter, Mods::default());
	press(&mut runtime, Key::Tab, Mods::default());

	assert_eq!(sent(&mut intents), []);
}

#[test]
fn settings_window_sends_variables_one_per_line() {
	let (mut runtime, mut intents) = page_of("pi");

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
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "environment");
	press(&mut runtime, Key::Enter, Mods::default());
	type_text(&mut runtime, "MODE");
	press(&mut runtime, Key::Enter, Mods { cmd: true, ..Mods::default() });

	assert_eq!(sent(&mut intents), []);
	assert!(tree(&runtime).contains("Write MODE as NAME=value"));
}

#[test]
fn settings_window_refuses_a_text_that_is_not_a_whole_number() {
	let (mut runtime, mut intents) = page_of("pi");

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
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Escape, Mods::default());

	assert!(node(&runtime, "Program", "pi").is_some(), "the field does not show the value again");
	assert!(is_open(&runtime), "the first Escape closed the window");

	press(&mut runtime, Key::Tab, Mods::default());

	assert_eq!(sent(&mut intents), []);
}

#[test]
fn settings_window_closes_on_the_escape_after_the_one_that_puts_the_value_back() {
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	press(&mut runtime, Key::Escape, Mods::default());
	press(&mut runtime, Key::Escape, Mods::default());

	assert!(!is_open(&runtime), "the second Escape left the window open");
	assert_eq!(sent(&mut intents), []);
}

/// The scenario "Close": Escape, the close button and a press on the backdrop close the window, on either page.
#[test]
fn settings_window_closes_on_escape_the_close_button_and_the_backdrop() {
	let closes: [(&str, Closing); 3] = [
		("Escape", |runtime| press(runtime, Key::Escape, Mods::default())),
		("the close button", |runtime| runtime.click("close")),
		("the backdrop", |runtime| {
			runtime.pointer_down(8.0, 8.0);
			runtime.pointer_up(8.0, 8.0);
			runtime.frame(0.0);
		}),
	];

	for (how, close) in closes {
		for state in [fixtures::settings_window(), fixtures::settings_plugin("pi")] {
			let (mut runtime, _) = window(state);

			assert!(is_open(&runtime));

			close(&mut runtime);
			runtime.frame(0.0);

			assert!(!is_open(&runtime), "{how} left the window open on {:?}", page(&runtime));
		}
	}
}

#[test]
fn settings_window_opens_again_on_its_first_page() {
	let (mut runtime, _) = page_of("pi");

	runtime.click("close");
	runtime.frame(0.0);
	runtime.click("settings");
	runtime.frame(0.0);

	assert_eq!(page(&runtime), Some(&SettingsPage::ENTRIES[0]));
}

#[test]
fn settings_window_sends_the_draft_when_the_page_changes() {
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	runtime.update(|state, _| state.show_settings_page(SettingsPage::Plugins { open: None }));
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [set("pi", "program", text("pi-next"))]);
	assert!(runtime.state.setting_field(&key("pi", "program")).is_none(), "the draft stays after its page");
}

#[test]
fn settings_window_keeps_a_refusal_for_when_the_person_comes_back_to_the_page() {
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "turns");
	type_text(&mut runtime, ".5");
	runtime.update(|state, _| state.show_settings_page(SettingsPage::Plugins { open: None }));
	runtime.frame(0.0);
	runtime.click("settings/plugins/pi");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), []);
	assert!(tree(&runtime).contains("Enter a whole number"));
	assert!(!is_focused(&runtime, "settings/pi/turns"), "the field took the focus back");
}

#[test]
fn settings_window_sends_a_switch_at_once() {
	let (mut runtime, mut intents) = page_of("pi");

	show(&mut runtime, "settings/pi/verbose");
	runtime.click("settings/pi/verbose/switch");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [set("pi", "verbose", SettingValue::Boolean(BooleanSettingValue { value: true }))]);
}

#[test]
fn settings_window_sends_a_choice_at_once() {
	let (mut runtime, mut intents) = page_of("pi");

	show(&mut runtime, "settings/pi/theme");
	runtime.click("settings/pi/theme/light");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [set("pi", "theme", text("light"))]);
}

#[test]
fn settings_window_resets_a_value_that_the_profile_keeps() {
	let (mut runtime, mut intents) = page_of("pi");
	let resets = runtime
		.elements()
		.into_iter()
		.filter(|element| return element.key.as_deref() == Some("reset") && !element.exiting)
		.map(|element| return element.path)
		.collect::<Vec<_>>();

	assert_eq!(resets.len(), 2, "only the values that the profile keeps can reset: {resets:?}");

	show(&mut runtime, "settings/pi/environment");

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
	let (mut runtime, mut intents) = page_of("pi");

	click_in(&mut runtime, "pi", "program");
	type_text(&mut runtime, "-next");
	runtime.update(|state, _| state.close_settings());
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [set("pi", "program", text("pi-next"))]);
	assert!(runtime.find("settings/pi").is_none());
}

#[test]
fn settings_window_shows_why_the_host_refused_a_value() {
	let (mut runtime, _) = page_of("pi");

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
	let (mut runtime, _) = page_of("pi");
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
