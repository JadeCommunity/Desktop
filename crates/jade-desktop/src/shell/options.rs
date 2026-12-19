//! The configuration options of the open session, such as its model and its mode (D-0040, D-0069).

use jade_protocol::BooleanValue;
use jade_protocol::ConfigurationOption;
use jade_protocol::ConfigurationOptionControl;
use jade_protocol::ConfigurationOptionIdentifier;
use jade_protocol::ConfigurationOptionValue;
use jade_protocol::SelectValue;

use super::Intent;
use super::MainView;
use super::ModelPick;
use super::Refusal;
use super::SessionOverlay;
use super::ShellState;

/// The names under which a switch shows its two values.
pub const ON: &str = "On";
pub const OFF: &str = "Off";

/// The names of the values that an option offers, in its order, and the name of its current value.
#[must_use]
pub fn option_choices(option: &ConfigurationOption) -> (Vec<&str>, Option<&str>) {
	return match &option.control {
		ConfigurationOptionControl::Select(select) => {
			let names = select.choices.iter().map(|choice| return choice.name.as_str()).collect();
			let current = select
				.choices
				.iter()
				.find(|choice| return choice.value == select.current_value)
				.map(|choice| return choice.name.as_str());

			(names, current)
		}
		ConfigurationOptionControl::Boolean(switch) => (vec![ON, OFF], Some(switch_name(switch.current_value))),
		ConfigurationOptionControl::Unknown(_) => (Vec::new(), None),
	};
}

/// The name under which a switch shows its value.
const fn switch_name(on: bool) -> &'static str {
	if on {
		return ON;
	}

	return OFF;
}

impl ShellState {
	/// Opens the list of values of an option of the open session, or closes it.
	pub fn toggle_option(&mut self, option: &ConfigurationOptionIdentifier) {
		let MainView::Session(open) = &mut self.main else {
			return;
		};

		if open.is_choosing(option) {
			open.overlay = SessionOverlay::None;

			return;
		}

		open.overlay = SessionOverlay::Choosing(option.clone());
	}

	/// Closes the list of values of an option.
	pub fn close_option(&mut self) {
		if let MainView::Session(open) = &mut self.main {
			open.overlay = SessionOverlay::None;
		}
	}

	/// The window lost focus, as when the person clicks in another application: an open list of values closes, as a
	/// native pop-up menu does. Other overlays, such as the confirmation of a delete, stay.
	pub fn window_unfocused(&mut self) {
		match &mut self.main {
			MainView::Session(open) if matches!(open.overlay, SessionOverlay::Choosing(_)) => {
				open.overlay = SessionOverlay::None;
			}
			MainView::NewSession(new) => new.choosing = None,
			MainView::Empty | MainView::Session(_) => {}
		}
	}

	/// Asks the host to give an option of the open session the value named `name`. The new value shows once the agent
	/// takes it, as the options of the session come back changed. A new model or effort becomes the model used last.
	pub fn choose_option(&mut self, option: &ConfigurationOptionIdentifier, name: &str) {
		let MainView::Session(open) = &mut self.main else {
			return;
		};

		open.overlay = SessionOverlay::None;

		let Some(state) = open.reading.state.as_ref() else {
			return;
		};

		let Some(found) = state
			.configuration_options
			.iter()
			.find(|held| return held.identifier == *option)
		else {
			return;
		};

		let value = match &found.control {
			ConfigurationOptionControl::Select(select) => select
				.choices
				.iter()
				.find(|choice| return choice.name == name && choice.value != select.current_value)
				.map(|choice| return ConfigurationOptionValue::Select(SelectValue { value: choice.value.clone() })),
			ConfigurationOptionControl::Boolean(switch) => {
				let value = name == ON;

				(value != switch.current_value).then_some(ConfigurationOptionValue::Boolean(BooleanValue { value }))
			}
			ConfigurationOptionControl::Unknown(_) => None,
		};

		let Some(value) = value else {
			return;
		};

		if let ConfigurationOptionValue::Select(select) = &value
			&& let Some(pick) =
				ModelPick::after_change(&state.details.agent, &state.configuration_options, found, &select.value)
		{
			self.model_used_last = Some(pick);
		}

		let intent = Intent::SetOption { session: open.identifier.clone(), option: option.clone(), value };

		self.outbox.send(intent);
	}

	/// The host did not change an option of `session`: the open session says why.
	pub(super) fn option_not_set(&mut self, session: &jade_protocol::SessionIdentifier, refusal: Refusal) {
		if let MainView::Session(open) = &mut self.main
			&& open.identifier == *session
		{
			open.notice = Some(refusal.words);
		}
	}
}
