//! The settings window against a host that keeps the settings of the plugins: the scenarios "Change a setting" and
//! "File value", from the window to the host and back.

use jade_protocol::SettingSource;
use jade_protocol::SettingValue;
use jade_protocol::TextSettingValue;
use rune::Key;
use rune::Mods;
use rune::Runtime;
use tempfile::TempDir;

use super::support::Host;
use super::support::Window;
use super::support::connected;
use crate::host::tests::support::TestResult;
use crate::shell::ShellState;

/// Whether the window shows the setting of `plugin` keyed `key` with the value `value` from `source`.
fn shows(runtime: &Runtime<ShellState>, plugin: &str, key: &str, value: &str, source: &SettingSource) -> bool {
	return runtime
		.state
		.settings
		.iter()
		.filter(|settings| return settings.plugin.as_str() == plugin)
		.flat_map(|settings| return &settings.settings)
		.any(|setting| {
			return setting.key == key
				&& setting.source == *source
				&& crate::shell::setting_text(&setting.control) == value;
		})
		&& runtime.accessibility_json().to_string().contains(value);
}

/// Whether the window has the agents and the settings of their plugins from the host.
fn has_the_settings(runtime: &Runtime<ShellState>) -> bool {
	return runtime.state.agents.len() == 2 && runtime.state.settings.len() == 2;
}

/// The scenario "Change a setting", up to the host: the person changes the program of an agent, the host keeps it,
/// and the window shows the value that the host returns.
#[tokio::test]
async fn controller_sends_a_changed_setting_and_shows_what_the_host_keeps() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window.until("the agents and their settings", has_the_settings).await?;
	window.press("settings");
	window.press("settings/page/plugins");
	window.press("settings/plugins/claude-code");

	window.click_into("settings/claude-code/program");
	window.press_key(Key::Text("-next".to_owned()), Mods::default());
	window.press_key(Key::Enter, Mods::default());

	window
		.until("the program that the host keeps", |runtime| {
			return shows(runtime, "claude-code", "program", "claude-next", &SettingSource::Profile);
		})
		.await?;

	let set = host.settings_set();

	assert_eq!(set.len(), 1, "the host got {set:?}");
	assert_eq!(set[0].value, Some(SettingValue::Text(TextSettingValue { value: "claude-next".to_owned() })));

	return Ok(());
}

#[tokio::test]
async fn controller_shows_why_the_host_refused_a_value() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;
	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window.until("the agents and their settings", has_the_settings).await?;
	window.press("settings");
	window.press("settings/page/plugins");
	window.press("settings/plugins/claude-code");

	window.click_into("settings/claude-code/program");

	for _ in "claude".chars() {
		window.press_key(Key::Backspace, Mods::default());
	}

	window.press_key(Key::Enter, Mods::default());

	window
		.until("the words of the refusal", |runtime| {
			return runtime.accessibility_json().to_string().contains("The program cannot be empty");
		})
		.await?;

	assert_eq!(host.settings_set(), []);

	return Ok(());
}

/// The scenario "File value": a value that the configuration file sets shows read only, and the window sends nothing
/// for it.
#[tokio::test]
async fn controller_shows_a_value_of_the_configuration_file_read_only() -> TestResult {
	let directory = TempDir::new()?;
	let host = Host::recorded()?;

	host.set_in_file("claude-code", "program");

	let _serving = host.serve(directory.path())?;
	let mut window = Window::open(connected(), directory.path());

	window.until("the agents and their settings", has_the_settings).await?;
	window.press("settings");
	window.press("settings/page/plugins");
	window.press("settings/plugins/claude-code");

	window.click_into("settings/claude-code/program");
	window.press_key(Key::Text("-next".to_owned()), Mods::default());
	window.press_key(Key::Enter, Mods::default());

	let tree = window.runtime.accessibility_json().to_string();

	assert!(tree.contains("Set in the configuration file"));
	assert!(shows(&window.runtime, "claude-code", "program", "claude", &SettingSource::File));
	assert_eq!(host.settings_set(), [], "the window sent a value that the file sets");

	return Ok(());
}
