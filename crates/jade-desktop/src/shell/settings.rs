//! The settings window (D-0102): a section for each agent with its state and the settings of its plugin, which the
//! person changes there.
//!
//! A value that the configuration file sets wins and shows read only (D-0085). A field of text keeps what the person
//! types as a draft while it has the focus, or while the window refuses it. Return and the loss of the focus send it,
//! a switch or a choice sends its value at once, and Escape puts the value back.

use std::collections::BTreeMap;

use jade_client::Listing;
use jade_protocol::ArgumentsSettingValue;
use jade_protocol::BooleanSettingValue;
use jade_protocol::IntegerSettingValue;
use jade_protocol::NumberSettingValue;
use jade_protocol::PluginIdentifier;
use jade_protocol::PluginSettings;
use jade_protocol::Setting;
use jade_protocol::SettingControl;
use jade_protocol::SettingSource;
use jade_protocol::SettingValue;
use jade_protocol::TextSettingValue;
use jade_protocol::VariablesSettingValue;
use rune::TextEdit;

use super::Intent;
use super::Refusal;
use super::ShellState;

/// The keys of the standard settings of an agent (D-0085), in the order the window shows them, before the settings
/// that its plugin declares.
pub const STANDARD_KEYS: [&str; 3] = ["program", "arguments", "environment"];

/// A setting of a plugin, as the window names it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SettingKey {
	pub plugin: PluginIdentifier,
	pub key: String,
}

impl SettingKey {
	#[must_use]
	pub fn new(plugin: &PluginIdentifier, key: &str) -> Self {
		return Self { plugin: plugin.clone(), key: key.to_owned() };
	}
}

/// What the window keeps about a setting that the person changes.
#[derive(Debug, Default)]
pub struct SettingField {
	/// What the person types in a field of text, which shows in place of the value while the field has the focus or
	/// a refusal. Rune also keeps the caret and the focus of the field here, so a draft can outlive the edit.
	pub draft: Option<TextEdit>,

	/// The value that the draft sent last, so that Return and then the loss of the focus send it once.
	pub sent: Option<SettingValue>,

	/// Why the window or the host did not take the last value, until the person changes it again.
	pub refusal: Option<Refusal>,
}

/// The settings window while it is open.
#[derive(Debug, Default)]
pub struct SettingsWindow {
	pub fields: BTreeMap<SettingKey, SettingField>,
}

impl ShellState {
	/// Takes the settings of the plugins, as the host's list has them now.
	pub fn show_settings(&mut self, listing: Listing<PluginSettings>) {
		self.settings = listing.entries;
	}

	pub fn open_settings(&mut self) {
		self.settings_window.get_or_insert_default();
	}

	/// Closes the window. The field that the person was editing sends its value, as when it loses the focus.
	pub fn close_settings(&mut self) {
		let fields = self.settings_window.iter().flat_map(|window| return &window.fields);
		let edited = fields.filter(|(_, field)| return field.draft.as_ref().is_some_and(|draft| return draft.focused));
		let edited = edited.map(|(key, _)| return key.clone()).collect::<Vec<_>>();

		for key in &edited {
			self.commit_setting(key);
		}

		self.settings_window = None;
	}

	/// The settings of `plugin`, or `None` before the list of settings holds them.
	#[must_use]
	pub fn plugin_settings(&self, plugin: &PluginIdentifier) -> Option<&PluginSettings> {
		return self.settings.iter().find(|settings| return settings.plugin == *plugin);
	}

	/// What the window keeps about the setting, when the person changed it.
	#[must_use]
	pub fn setting_field(&self, key: &SettingKey) -> Option<&SettingField> {
		return self.settings_window.as_ref()?.fields.get(key);
	}

	/// A field of text took the focus, or lost it.
	pub fn focus_setting(&mut self, key: &SettingKey, focused: bool) {
		if focused {
			return;
		}

		self.leave_setting(key);
	}

	/// The draft of a field of text. Until the field has the focus or a refusal, it follows the value of its setting,
	/// so an edit starts from the value that shows.
	pub fn setting_draft_mut(&mut self, key: &SettingKey) -> &mut TextEdit {
		let value = || return find(&self.settings, key).map(|setting| return setting_text(&setting.control));
		let window = self.settings_window.get_or_insert_default();
		let field = window.fields.entry(key.clone()).or_default();

		let draft = field
			.draft
			.get_or_insert_with(|| return TextEdit::new(value().unwrap_or_default()));

		if !draft.focused
			&& field.refusal.is_none()
			&& let Some(value) = value()
			&& draft.text != value
		{
			draft.replace_text(value);
		}

		return draft;
	}

	/// The person changed the text of a field: what was refused or sent about the last value no longer applies.
	pub fn setting_edited(&mut self, key: &SettingKey) {
		let Some(field) = self
			.settings_window
			.as_mut()
			.and_then(|window| return window.fields.get_mut(key))
		else {
			return;
		};

		field.refusal = None;
		field.sent = None;
	}

	/// Sends the draft of a field of text, when it reads as a value of the setting and differs from the value.
	/// Otherwise the field says why it was not sent.
	pub fn commit_setting(&mut self, key: &SettingKey) {
		let Some(setting) = find(&self.settings, key).filter(|setting| return setting.source != SettingSource::File)
		else {
			return;
		};

		let Some(field) = self
			.settings_window
			.as_mut()
			.and_then(|window| return window.fields.get_mut(key))
		else {
			return;
		};

		let Some(draft) = &field.draft else {
			return;
		};

		let value = match parse(&setting.control, &draft.text) {
			Ok(value) => value,
			Err(words) => {
				field.refusal = Some(Refusal::new(words));

				return;
			}
		};

		if Some(&value) == value_of(&setting.control).as_ref() || field.sent.as_ref() == Some(&value) {
			return;
		}

		field.refusal = None;
		field.sent = Some(value.clone());
		self.outbox
			.send(Intent::SetSetting { setting: key.clone(), value: Some(value) });
	}

	/// The field lost the focus: it sends its draft, which goes unless the window refused it, so the field shows the
	/// value of the setting again.
	pub fn leave_setting(&mut self, key: &SettingKey) {
		self.commit_setting(key);

		let Some(window) = &mut self.settings_window else {
			return;
		};

		if window.fields.get(key).is_some_and(|field| return field.refusal.is_none()) {
			window.fields.remove(key);
		}
	}

	/// Puts the value of the setting back in place of the draft, and returns whether there was a change to undo. The
	/// draft stays, so the field keeps the focus.
	pub fn revert_setting(&mut self, key: &SettingKey) -> bool {
		let value = find(&self.settings, key).map(|setting| return setting_text(&setting.control));
		let Some(field) = self
			.settings_window
			.as_mut()
			.and_then(|window| return window.fields.get_mut(key))
		else {
			return false;
		};

		let value = value.unwrap_or_default();
		let changed = field.refusal.take().is_some();
		let Some(draft) = &mut field.draft else {
			return changed;
		};

		if draft.text == value {
			return changed;
		}

		draft.replace_text(value);

		return true;
	}

	/// Flips a setting that is on or off.
	pub fn toggle_setting(&mut self, key: &SettingKey) {
		let on = find(&self.settings, key).and_then(|setting| {
			return match &setting.control {
				SettingControl::Boolean(boolean) if setting.source != SettingSource::File => Some(boolean.value),
				_ => None,
			};
		});

		if let Some(on) = on {
			self.send_setting(key, Some(SettingValue::Boolean(BooleanSettingValue { value: !on })));
		}
	}

	/// Gives a setting with choices the value `value`.
	pub fn choose_setting(&mut self, key: &SettingKey, value: &str) {
		let chosen = find(&self.settings, key).is_some_and(|setting| {
			return setting.source != SettingSource::File
				&& matches!(&setting.control, SettingControl::Text(text) if text.value != value);
		});

		if chosen {
			self.send_setting(key, Some(SettingValue::Text(TextSettingValue { value: value.to_owned() })));
		}
	}

	/// Puts the setting back to its default: the profile no longer keeps a value for it.
	pub fn reset_setting(&mut self, key: &SettingKey) {
		if let Some(window) = &mut self.settings_window {
			window.fields.remove(key);
		}

		self.send_setting(key, None);
	}

	/// The host took the value of `key` and returned the settings of its plugin, or refused it.
	pub(super) fn setting_set(&mut self, key: &SettingKey, result: Result<PluginSettings, Refusal>) {
		let refusal = match result {
			Ok(settings) => {
				match self.settings.iter_mut().find(|held| return held.plugin == settings.plugin) {
					Some(held) => *held = settings,
					None => self.settings.push(settings),
				}

				None
			}
			Err(refusal) => Some(refusal),
		};

		let Some(window) = &mut self.settings_window else {
			return;
		};

		match refusal {
			Some(refusal) => window.fields.entry(key.clone()).or_default().refusal = Some(refusal),
			None => {
				if let Some(field) = window.fields.get_mut(key) {
					field.refusal = None;
				}
			}
		}
	}

	fn send_setting(&mut self, key: &SettingKey, value: Option<SettingValue>) {
		if let Some(field) = self
			.settings_window
			.as_mut()
			.and_then(|window| return window.fields.get_mut(key))
		{
			field.refusal = None;
		}

		self.outbox.send(Intent::SetSetting { setting: key.clone(), value });
	}
}

/// The setting that `key` names among the settings of the plugins.
fn find<'settings>(settings: &'settings [PluginSettings], key: &SettingKey) -> Option<&'settings Setting> {
	return settings
		.iter()
		.find(|plugin| return plugin.plugin == key.plugin)?
		.settings
		.iter()
		.find(|setting| return setting.key == key.key);
}

/// The value of `control` as the person reads and types it: arguments one per line, and variables one `NAME=value` per
/// line.
#[must_use]
pub fn setting_text(control: &SettingControl) -> String {
	return match control {
		SettingControl::Text(text) => text.value.clone(),
		SettingControl::Number(number) => number.value.to_string(),
		SettingControl::Integer(integer) => integer.value.to_string(),
		SettingControl::Boolean(boolean) => on_or_off(boolean.value).to_owned(),
		SettingControl::Arguments(arguments) => arguments.value.join("\n"),
		SettingControl::Variables(variables) => variables
			.value
			.iter()
			.map(|(name, value)| return [name.as_str(), "=", value.as_str()].concat())
			.collect::<Vec<_>>()
			.join("\n"),
		SettingControl::Unknown(_) => String::new(),
	};
}

const fn on_or_off(on: bool) -> &'static str {
	if on {
		return "On";
	}

	return "Off";
}

/// The value that `control` holds now.
fn value_of(control: &SettingControl) -> Option<SettingValue> {
	return match control {
		SettingControl::Text(text) => Some(SettingValue::Text(TextSettingValue { value: text.value.clone() })),
		SettingControl::Number(number) => Some(SettingValue::Number(NumberSettingValue { value: number.value })),
		SettingControl::Integer(integer) => Some(SettingValue::Integer(IntegerSettingValue { value: integer.value })),
		SettingControl::Boolean(boolean) => Some(SettingValue::Boolean(BooleanSettingValue { value: boolean.value })),
		SettingControl::Arguments(arguments) => {
			Some(SettingValue::Arguments(ArgumentsSettingValue { value: arguments.value.clone() }))
		}
		SettingControl::Variables(variables) => {
			Some(SettingValue::Variables(VariablesSettingValue { value: variables.value.clone() }))
		}
		SettingControl::Unknown(_) => None,
	};
}

/// Reads `text` as a value of `control`, or says why it does not read.
///
/// Arguments take one line each and variables one `NAME=value` each, with no quoting. Blank lines are left out, and
/// so are the spaces around an argument, a name and a value. The host checks the rest, such as a minimum.
fn parse(control: &SettingControl, text: &str) -> Result<SettingValue, String> {
	let lines = || return text.lines().map(str::trim).filter(|line| return !line.is_empty());

	return match control {
		SettingControl::Text(_) => Ok(SettingValue::Text(TextSettingValue { value: text.to_owned() })),
		SettingControl::Number(_) => text
			.trim()
			.parse()
			.map(|value| return SettingValue::Number(NumberSettingValue { value }))
			.map_err(|_| return "Enter a number".to_owned()),
		SettingControl::Integer(_) => text
			.trim()
			.parse()
			.map(|value| return SettingValue::Integer(IntegerSettingValue { value }))
			.map_err(|_| return "Enter a whole number".to_owned()),
		SettingControl::Arguments(_) => {
			Ok(SettingValue::Arguments(ArgumentsSettingValue { value: lines().map(str::to_owned).collect() }))
		}
		SettingControl::Variables(_) => {
			let mut variables = BTreeMap::new();

			for line in lines() {
				let Some((name, value)) = line.split_once('=') else {
					return Err(format!("Write {line} as NAME=value"));
				};

				variables.insert(name.trim().to_owned(), value.trim().to_owned());
			}

			Ok(SettingValue::Variables(VariablesSettingValue { value: variables }))
		}
		SettingControl::Boolean(_) | SettingControl::Unknown(_) => Err("This setting does not take text".to_owned()),
	};
}
