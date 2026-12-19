//! The page of a plugin: its agent's state and the version of the plugin, then its settings, the standard ones first
//! (D-0085). The title row has the way back to the list of plugins.

use std::borrow::Cow;

use jade_protocol::PluginIdentifier;
use jade_protocol::PluginSettings;
use jade_protocol::Setting;
use jade_protocol::SettingControl;
use jade_protocol::SettingSource;
use rune::Color;
use rune::El;
use rune::Key;
use rune::TextEdit;
use rune::Tx;
use rune::col;
use rune::icon;
use rune::row;
use rune::text;

use super::BACK_KEY;
use super::Page;
use super::plugins::agent_of;
use super::plugins::needs_the_person;
use super::plugins::plugin_words;
use super::plugins::row_key;
use super::plugins::state_words;
use super::quiet;
use super::title;
use crate::components::Button;
use crate::components::Choice;
use crate::components::ChoiceGroup;
use crate::components::IconButton;
use crate::components::Switch;
use crate::components::TextField;
use crate::icons::generated::REICON_CHEVRON_LEFT;
use crate::shell::Agent;
use crate::shell::STANDARD_KEYS;
use crate::shell::SettingKey;
use crate::shell::SettingsPage;
use crate::shell::SettingsWindow;
use crate::shell::ShellState;
use crate::shell::setting_text;
use crate::theme::Theme;

/// What the page says above the settings: a running session keeps the values it started with (D-0085).
const APPLY_LATER: &str = "Changes apply to sessions that start after them.";

/// The note of a setting that the configuration file sets, which the window shows read only.
const SET_IN_FILE: &str = "Set in the configuration file";

/// How many lines a field of arguments or variables shows while it is short.
const LIST_LINES: usize = 2;

/// The page of `plugin`. A plugin without an agent shows its identifier, with no mark and no state.
pub(super) fn page(state: &ShellState, window: &SettingsWindow, plugin: &PluginIdentifier, theme: &Theme) -> Page {
	let agent = agent_of(state, plugin);
	let name = agent.map_or(plugin.as_str(), |agent| return agent.name.as_str());
	let mark = agent.and_then(|agent| return agent.icon.clone()).map(|mark| {
		return icon(mark, theme.sizes.row_icon)
			.key("settings/mark")
			.color(theme.colors.text_primary)
			.a11y_hidden();
	});

	let back_to = plugin.clone();
	let back = IconButton::quiet(&REICON_CHEVRON_LEFT, "Back to the plugins")
		.on_press(move |state: &mut ShellState, transaction: &mut Tx| {
			state.show_settings_page(SettingsPage::Plugins { open: None });
			transaction.focus(row_key(&back_to), transaction.by_keys());
		})
		.build(theme)
		.key(BACK_KEY);

	let header = [Some(back), mark, Some(title(theme, name))].into_iter().flatten().collect();

	let Some(settings) = state.plugin_settings(plugin) else {
		let waiting = quiet(theme, "settings/loading", "The host has not sent the settings of this plugin yet");

		return Page { header, body: vec![waiting] };
	};

	let standard = STANDARD_KEYS
		.iter()
		.filter_map(|key| return settings.settings.iter().find(|setting| return setting.key == *key));

	let declared = settings
		.settings
		.iter()
		.filter(|setting| return !STANDARD_KEYS.contains(&setting.key.as_str()));

	let form = col()
		.key(["settings/", plugin.as_str()].concat())
		.w_full()
		.gap(theme.spacing.extra_large)
		.child(summary(state, settings, theme))
		.children(
			standard
				.chain(declared)
				.map(|setting| return field(window, settings, setting, theme)),
		);

	return Page { header, body: vec![form] };
}

/// The state of the agent and the version of the plugin on one line, and under it when a change applies.
fn summary(state: &ShellState, plugin: &PluginSettings, theme: &Theme) -> El {
	let colors = &theme.colors;
	let typography = &theme.typography;
	let agent = agent_of(state, &plugin.plugin);

	let agent_state = agent.map(|agent| {
		return text(state_words(agent))
			.key("state")
			.font(typography.caption)
			.color(state_color(theme, agent))
			.wrap()
			.grow(1.0)
			.shrink();
	});

	let version = text(plugin_words(plugin))
		.key("plugin")
		.font(typography.caption)
		.color(colors.text_tertiary);

	return col()
		.key("summary")
		.w_full()
		.gap(theme.spacing.extra_small)
		.child(
			row()
				.w_full()
				.gap(theme.spacing.small)
				.items_start()
				.children(agent_state)
				.child(version),
		)
		.child(
			text(APPLY_LATER)
				.key("apply-later")
				.font(typography.body)
				.color(colors.text_secondary)
				.wrap(),
		);
}

/// The colour of the state of the agent: the warning colour when it asks the person to act, as on its row.
const fn state_color(theme: &Theme, agent: &Agent) -> Color {
	if needs_the_person(agent) {
		return theme.colors.warning.foreground;
	}

	return theme.colors.text_secondary;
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
			.build(theme)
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
				.build(theme)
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
				.build(theme);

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
		.build(theme)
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
