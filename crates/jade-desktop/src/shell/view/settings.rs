//! The settings window (D-0102): a section for each agent with its state, its plugin and its settings, the standard
//! ones first (D-0085).

use std::borrow::Cow;

use jade_protocol::AgentState;
use jade_protocol::PluginSettings;
use jade_protocol::Setting;
use jade_protocol::SettingControl;
use jade_protocol::SettingSource;
use rune::El;
use rune::Key;
use rune::TextEdit;
use rune::col;
use rune::el;
use rune::icon;
use rune::row;
use rune::text;

use crate::components::Button;
use crate::components::Choice;
use crate::components::ChoiceGroup;
use crate::components::Modal;
use crate::components::Switch;
use crate::components::TextField;
use crate::shell::Agent;
use crate::shell::STANDARD_KEYS;
use crate::shell::SettingKey;
use crate::shell::SettingsWindow;
use crate::shell::ShellState;
use crate::shell::setting_text;
use crate::theme::Theme;

/// What the window says under its title: a running session keeps the values it started with (D-0085).
const APPLY_LATER: &str = "Changes apply to sessions that start after them.";

/// The note of a setting that the configuration file sets, which the window shows read only.
const SET_IN_FILE: &str = "Set in the configuration file";

/// How many lines a field of arguments or variables shows while it is short.
const LIST_LINES: usize = 2;

/// Puts the settings window in `layer` while it is open.
pub fn settings(state: &ShellState, theme: &Theme, layer: &mut Vec<El>) {
	let Some(window) = &state.settings_window else {
		return;
	};

	let mut body = Vec::with_capacity(state.agents.len() * 2);

	for agent in &state.agents {
		if !body.is_empty() {
			body.push(el().w_full().h(theme.sizes.divider).fill(theme.colors.border_subtle));
		}

		body.push(section(state, window, agent, theme));
	}

	if body.is_empty() {
		body.push(quiet(theme, "settings/no-agent", "No plugin declares an agent yet"));
	}

	Modal::new("settings", "Settings")
		.description(APPLY_LATER)
		.open(true)
		.children(body)
		.on_close(|state: &mut ShellState, _| state.close_settings())
		.build(layer);
}

/// The agent's mark, name and state, its plugin, and the settings of its plugin.
fn section(state: &ShellState, window: &SettingsWindow, agent: &Agent, theme: &Theme) -> El {
	let plugin = state.plugin_settings(&agent.plugin);
	let section = col()
		.key(["settings/", agent.identifier.as_str()].concat())
		.w_full()
		.gap(theme.spacing.large)
		.child(header(agent, plugin, theme));

	let Some(plugin) = plugin else {
		return section.child(quiet(theme, "settings/loading", "The host has not sent the settings of this agent yet"));
	};

	let standard = STANDARD_KEYS
		.iter()
		.filter_map(|key| return plugin.settings.iter().find(|setting| return setting.key == *key));

	let declared = plugin
		.settings
		.iter()
		.filter(|setting| return !STANDARD_KEYS.contains(&setting.key.as_str()));

	return section.children(
		standard
			.chain(declared)
			.map(|setting| return field(window, plugin, setting, theme)),
	);
}

fn header(agent: &Agent, plugin: Option<&PluginSettings>, theme: &Theme) -> El {
	let colors = &theme.colors;

	// The mark and the plugin sit in the middle of the line of the name.
	let name_line = || return row().h(theme.typography.title.line_px()).items_center();
	let mark = agent.icon.clone().map(|mark| {
		return name_line().child(icon(mark, theme.sizes.row_icon).color(colors.text_primary));
	});

	let words = col()
		.grow(1.0)
		.shrink()
		.child(
			text(agent.name.as_str())
				.font(theme.typography.title)
				.color(colors.text_primary),
		)
		.child(
			text(state_words(agent))
				.key("state")
				.font(theme.typography.caption)
				.color(colors.text_secondary)
				.wrap(),
		);

	let plugin = plugin.map(|plugin| {
		return name_line().child(
			text(plugin_words(plugin))
				.key("plugin")
				.font(theme.typography.caption)
				.color(colors.text_tertiary),
		);
	});

	return row()
		.key("header")
		.w_full()
		.items_start()
		.gap(theme.spacing.small)
		.children(mark)
		.child(words)
		.children(plugin);
}

/// The plugin of the agent: built in, as every plugin of M-0001 is (D-0102), and its version.
fn plugin_words(plugin: &PluginSettings) -> String {
	if plugin.built_in {
		return format!("Built in · {}", plugin.version);
	}

	return format!("Version {}", plugin.version);
}

/// Whether the agent can start a session, and what it needs when it cannot.
fn state_words(agent: &Agent) -> String {
	let state = match &agent.state {
		AgentState::Installed => "Installed",
		AgentState::Missing => "Not installed",
		AgentState::SignInRequired => "Needs a sign-in",
		AgentState::VersionUnsupported => "This version is not supported",
		AgentState::Unknown(_) => "In a state that this version does not know",
	};

	let detail = match &agent.state {
		AgentState::Installed => agent.version.as_deref(),
		_ => agent.hint.as_deref(),
	};

	return detail.map_or_else(|| return state.to_owned(), |detail| return [state, " · ", detail].concat());
}

/// The control of a setting, drawn from its declaration (D-0085): a switch, a list of choices, or a field of text. A
/// value that the configuration file sets is read only.
fn field(window: &SettingsWindow, plugin: &PluginSettings, setting: &Setting, theme: &Theme) -> El {
	let key = SettingKey::new(&plugin.plugin, &setting.key);
	let element = ["settings/", plugin.plugin.as_str(), "/", setting.key.as_str()].concat();
	let kept = window.fields.get(&key);
	let refusal = kept
		.and_then(|kept| return kept.refusal.as_ref())
		.map(|refusal| return refusal.words.as_str());

	let read_only = setting.source == SettingSource::File;
	let description = setting.description.as_deref();

	let reset = (setting.source == SettingSource::Profile).then(|| {
		let resetting = key.clone();

		return Button::quiet("Reset")
			.on_press(move |state: &mut ShellState, _| state.reset_setting(&resetting))
			.build()
			.key("reset");
	});

	match &setting.control {
		SettingControl::Boolean(boolean) => {
			return Switch::new(setting.title.as_str(), boolean.value)
				.description(description)
				.note(note(setting))
				.error(refusal)
				.action(reset)
				.disabled(read_only)
				.on_toggle(move |state: &mut ShellState| state.toggle_setting(&key))
				.build()
				.key(element);
		}
		SettingControl::Text(control) if !control.choices.is_empty() && !read_only => {
			let choices = ChoiceGroup::new([element.as_str(), "/choices"].concat(), setting.title.as_str())
				.hide_label()
				.choices(control.choices.iter().map(|choice| {
					let choosing = key.clone();
					let value = choice.value.clone();

					return Choice::new(
						[element.as_str(), "/", choice.value.as_str()].concat(),
						choice.label.as_str(),
						choice.value == control.value,
					)
					.on_select(move |state: &mut ShellState, _| state.choose_setting(&choosing, &value));
				}))
				.build();

			return labelled(theme, setting, reset, choices, note(setting).as_deref(), refusal).key(element);
		}
		_ => {}
	}

	// A draft shows while the person edits it, or while the window says why it was not taken.
	let draft = kept.and_then(|kept| return kept.draft.as_ref());
	let draft = draft.filter(|draft| return draft.focused || refusal.is_some());

	let edit = draft.map_or_else(|| return Cow::Owned(TextEdit::new(shown_text(&setting.control))), Cow::Borrowed);

	let editor = match &setting.control {
		SettingControl::Arguments(_) => {
			TextField::lines(&edit, setting.title.as_str(), LIST_LINES).placeholder("One argument per line")
		}
		SettingControl::Variables(_) => {
			TextField::lines(&edit, setting.title.as_str(), LIST_LINES).placeholder("One NAME=value per line")
		}
		_ => TextField::line(&edit, setting.title.as_str()),
	};

	let (editing, edited, committing, focusing) = (key.clone(), key.clone(), key.clone(), key.clone());

	return editor
		.description(description)
		.note(note(setting))
		.error(refusal)
		.action(reset)
		.read_only(read_only || matches!(setting.control, SettingControl::Unknown(_)))
		.on_edit(move |state: &mut ShellState| return state.setting_draft_mut(&editing))
		.on_change(move |state: &mut ShellState, _| state.setting_edited(&edited))
		.on_submit(move |state: &mut ShellState, _| state.commit_setting(&committing))
		.on_focus_change(move |state: &mut ShellState, focused, _| state.focus_setting(&focusing, focused))
		.on_key(move |state: &mut ShellState, event, _| return event.key == Key::Escape && state.revert_setting(&key))
		.build()
		.key(element);
}

/// The value as a field of text shows it: the label of a choice in place of its value.
fn shown_text(control: &SettingControl) -> String {
	if let SettingControl::Text(text) = control
		&& let Some(choice) = text.choices.iter().find(|choice| return choice.value == text.value)
	{
		return choice.label.clone();
	}

	return setting_text(control);
}

/// Where the value comes from when it is not the default, or why the default applies in its place.
fn note(setting: &Setting) -> Option<String> {
	if let Some(problem) = &setting.problem {
		let source = match setting.source {
			SettingSource::File => "The configuration file sets a value",
			_ => "The value that this profile keeps",
		};

		return Some(format!("{source} that does not fit, so the default applies: {problem}"));
	}

	return (setting.source == SettingSource::File).then(|| return SET_IN_FILE.to_owned());
}

/// A control with the title of its setting above it, the action at the end of the title, the description under it,
/// and the note or the error under the control, as a field of text has them.
fn labelled(
	theme: &Theme,
	setting: &Setting,
	action: Option<El>,
	control: El,
	note: Option<&str>,
	error: Option<&str>,
) -> El {
	let colors = &theme.colors;
	let title = row()
		.w_full()
		.h(theme.sizes.minimum_target)
		.items_center()
		.child(
			text(setting.title.as_str())
				.font(theme.typography.label)
				.color(colors.text_primary)
				.grow(1.0)
				.a11y_hidden(),
		)
		.children(action);

	let line = |words: &str| return text(words).font(theme.typography.caption).color(colors.text_secondary).wrap();

	let under = match (error, note) {
		(Some(error), _) => Some(line(error).key("error").role("alert").color(colors.danger.foreground)),
		(None, Some(note)) => Some(line(note).key("note")),
		(None, None) => None,
	};

	return col()
		.w_full()
		.gap(theme.spacing.small)
		.child(title)
		.children(setting.description.as_deref().map(line))
		.child(control)
		.children(under);
}

/// A short line where a section or the window has nothing to show.
fn quiet(theme: &Theme, key: &str, words: &str) -> El {
	return text(words)
		.key(key)
		.font(theme.typography.body)
		.color(theme.colors.text_tertiary)
		.wrap();
}
