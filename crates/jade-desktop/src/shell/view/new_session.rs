use std::iter;

use jade_protocol::AgentState;
use rune::Align;
use rune::El;
use rune::Tx;
use rune::col;
use rune::text;

use super::composer::PLACEHOLDER;
use super::composer::card;
use super::composer::status;
use super::session::column;
use crate::components::Button;
use crate::components::Choice;
use crate::components::ChoiceGroup;
use crate::components::EffortSlider;
use crate::components::GroupedChoice;
use crate::components::GroupedSelect;
use crate::components::IconButton;
use crate::components::PromptField;
use crate::components::SelectGroup;
use crate::icons::generated::REICON_ARROW_UP;
use crate::shell::Agent;
use crate::shell::DEFAULT_MODEL;
use crate::shell::FileDialogs;
use crate::shell::NewSession;
use crate::shell::NewSessionList;
use crate::shell::NewSessionPhase;
use crate::shell::ShellState;
use crate::shell::StartingModel;
use crate::theme::Theme;

/// Why no panel opens after a press on "Add a folder" in a window that `rune inspect` drives (T-0073).
const INSPECT_ANSWERS_THE_PICKER: &str = "No folder picker opens while rune inspect drives this window, because \
                                          RUNE_INSPECT_SOCKET is set. Start Jade without it to pick a folder.";

/// What the model select shows when no agent can start a session. Its list says what each agent needs.
const NO_MODEL: &str = "No agent ready";

/// The view that starts a session (D-0045, D-0101): in the middle the projects, with a button to add a folder, and at
/// the bottom, where the composer of the session will be, the composer of its first prompt.
pub fn new_session(state: &ShellState, new: &NewSession, theme: &Theme, layer: &mut Vec<El>) -> El {
	let body = col()
		.key("new-session/body")
		.w_full()
		.grow(1.0)
		.center()
		.padding(theme.spacing.extra_large)
		.child(panel(state, new, theme));

	let bottom = column(theme)
		.pb(theme.spacing.extra_large)
		.child(composer(state, new, theme, layer));

	return col().key("new-session/view").w_full().h_full().child(body).child(bottom);
}

/// The heading and the projects, with a button to add a folder.
fn panel(state: &ShellState, new: &NewSession, theme: &Theme) -> El {
	let colors = &theme.colors;
	let spacing = &theme.spacing;
	let chosen_project = new.project(&state.projects).map(|project| return &project.identifier);

	let projects = ChoiceGroup::new("new-session/projects", "Project")
		.choices(state.projects.iter().map(|project| {
			let key = ["new-session/project/", project.identifier.as_str()].concat();
			let choice = Choice::new(key, project.name.as_str(), chosen_project == Some(&project.identifier));

			if !project.folder_exists {
				return choice.description(format!("{} no longer exists", project.folder));
			}

			let identifier = project.identifier.clone();

			return choice
				.description(project.folder.as_str())
				.on_select(move |state: &mut ShellState, _| state.choose_project(identifier.clone()));
		}))
		.build(theme);

	let add_folder = Button::secondary("Add a folder")
		.disabled(!new.is_idle())
		.on_press(|state: &mut ShellState, transaction| state.add_folder(transaction))
		.build(theme)
		.key("new-session/add-folder");

	let mut project_column = col()
		.w_full()
		.gap(spacing.medium)
		.items_start()
		.child(projects)
		.child(add_folder);

	if new.phase == NewSessionPhase::AddingFolder && state.file_dialogs == FileDialogs::Inspect {
		project_column = project_column.child(
			text(INSPECT_ANSWERS_THE_PICKER)
				.key("new-session/folder-picker")
				.role("status")
				.wrap()
				.align(Align::Start)
				.font(theme.typography.body)
				.color(colors.text_secondary),
		);
	}

	let panel = col()
		.key("new-session/panel")
		.w_full()
		.max_w(theme.sizes.panel_width)
		.gap(spacing.extra_large)
		.items_start()
		.child(text("New session").font(theme.typography.heading).color(colors.text_primary))
		.child(project_column);

	let NewSessionPhase::Failed(refusal) = &new.phase else {
		return panel;
	};

	return panel.child(
		text(refusal.words.as_str())
			.key("new-session/refusal")
			.role("alert")
			.wrap()
			.align(Align::Start)
			.font(theme.typography.body)
			.color(colors.danger.foreground),
	);
}

/// The composer of the first prompt (D-0101): the draft, and under it at the right the model, picked among the models
/// of every agent, which picks the agent, the effort of that model, and the button that starts the session with the
/// prompt.
fn composer(state: &ShellState, new: &NewSession, theme: &Theme, layer: &mut Vec<El>) -> El {
	let starting = new.model(&state.agents);
	let editable = new.composer.is_editable();

	let field = PromptField::new(&new.composer.draft, PLACEHOLDER)
		.read_only(!editable)
		.on_edit(|state: &mut ShellState| return state.new_session_draft())
		.on_submit(|state: &mut ShellState, _: &mut Tx| state.create_session())
		.build(theme)
		.key("composer/field");

	let ready = editable
		&& !new.composer.draft.text.trim().is_empty()
		&& starting.is_some()
		&& new.project(&state.projects).is_some();

	let send = IconButton::primary(&REICON_ARROW_UP, "Send")
		.disabled(!ready)
		.on_press(|state: &mut ShellState, _: &mut Tx| state.create_session())
		.build(theme)
		.key("composer/send");

	let settings = iter::once(model_select(state, new, starting, theme, layer))
		.chain(effort_select(new, starting, theme, layer))
		.collect();

	return card(theme, field, status(Some(&new.composer), false, theme), settings, send);
}

/// The model, with the mark of its agent, and the list of the models of every agent, grouped by agent.
fn model_select(
	state: &ShellState,
	new: &NewSession,
	starting: Option<StartingModel<'_>>,
	theme: &Theme,
	layer: &mut Vec<El>,
) -> El {
	let (current, mark) = starting.map_or((NO_MODEL, None), |starting| {
		return (starting.name(), starting.agent.icon.clone());
	});

	let mut select = GroupedSelect::new("new-session/model", "Model", current, mark)
		.open(new.choosing == Some(NewSessionList::Models))
		.on_toggle(|state: &mut ShellState| state.toggle_new_session_list(NewSessionList::Models))
		.on_close(|state: &mut ShellState| state.close_new_session_list());

	for agent in &state.agents {
		select = select.group(models_of(agent, starting));
	}

	return select.build(theme, layer);
}

/// The models of `agent` in the list, or what it needs before it can start a session (D-0101). An agent whose models
/// the host has not listed yet offers the model it starts on by itself.
fn models_of(agent: &Agent, starting: Option<StartingModel<'_>>) -> SelectGroup {
	let key = ["new-session/agent/", agent.identifier.as_str()].concat();
	let group = SelectGroup::new(key.as_str(), agent.name.as_str(), agent.icon.clone());

	if agent.state != AgentState::Installed {
		return group.unavailable(state_words(&agent.state), agent.hint.clone());
	}

	let picked = starting.filter(|starting| return starting.agent.identifier == agent.identifier);

	if agent.models.is_empty() {
		let identifier = agent.identifier.clone();
		let choice = GroupedChoice::new([key.as_str(), "/default"].concat(), DEFAULT_MODEL, picked.is_some())
			.on_select(move |state: &mut ShellState| state.choose_model(&identifier, None));

		return group.choices([choice]);
	}

	let picked = picked.and_then(|starting| return starting.model);

	return group.choices(agent.models.iter().map(|model| {
		let identifier = agent.identifier.clone();
		let value = model.value.clone();
		let current = picked.is_some_and(|picked| return picked.value == model.value);

		return GroupedChoice::new(
			[key.as_str(), "/model/", model.value.as_str()].concat(),
			model.name.as_str(),
			current,
		)
		.description(model.description.clone())
		.on_select(move |state: &mut ShellState| state.choose_model(&identifier, Some(&value)));
	}));
}

/// The effort of the picked model, when the model offers a choice, on a slider whose first stop leaves it to the agent and
/// whose others are the model's efforts. The first stop names the effort that the agent then gives the model, when the
/// agent says which.
fn effort_select(
	new: &NewSession,
	starting: Option<StartingModel<'_>>,
	theme: &Theme,
	layer: &mut Vec<El>,
) -> Option<El> {
	let starting = starting?;
	let model = starting.model.filter(|model| return !model.efforts.is_empty())?;
	let default_stop = starting.default_effort_name();
	let stops: Vec<&str> = iter::once(default_stop.as_str())
		.chain(model.efforts.iter().map(|effort| return effort.name.as_str()))
		.collect();

	let slider = EffortSlider::new("new-session/effort", "Effort", &stops, starting.effort_stop())
		.open(new.choosing == Some(NewSessionList::Efforts))
		.on_toggle(|state: &mut ShellState| state.toggle_new_session_list(NewSessionList::Efforts))
		.on_close(|state: &mut ShellState| state.close_new_session_list())
		.on_choose(|state: &mut ShellState, stop| state.choose_effort(stop))
		.build(theme, layer);

	return Some(slider);
}

/// Why an agent cannot start a session, in Jade's words. Its hint, when the plugin gives one, says what to do.
const fn state_words(state: &AgentState) -> &'static str {
	return match state {
		AgentState::Missing => "Not installed",
		AgentState::SignInRequired => "Needs a sign-in",
		AgentState::VersionUnsupported => "This version is not supported",
		AgentState::Installed | AgentState::Unknown(_) => "Not ready",
	};
}
