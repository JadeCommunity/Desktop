use jade_protocol::AgentState;
use rune::Align;
use rune::El;
use rune::col;
use rune::text;

use crate::components::Button;
use crate::components::Choice;
use crate::components::ChoiceGroup;
use crate::shell::Agent;
use crate::shell::FileDialogs;
use crate::shell::NewSession;
use crate::shell::NewSessionPhase;
use crate::shell::ShellState;
use crate::theme::Theme;

/// Why no panel opens after a press on "Add a folder" in a window that `rune inspect` drives (T-0073).
const INSPECT_ANSWERS_THE_PICKER: &str = "No folder picker opens while rune inspect drives this window, because \
                                          RUNE_INSPECT_SOCKET is set. Start Jade without it to pick a folder.";

/// The view that starts a session (D-0045): the projects with a button to add a folder, the agents, and a button that
/// starts the session. An agent that cannot start a session shows what it needs instead.
pub fn new_session(state: &ShellState, new: &NewSession, theme: &Theme) -> El {
	let colors = &theme.colors;
	let spacing = &theme.spacing;
	let chosen_project = new.project(&state.projects).map(|project| return &project.identifier);
	let chosen_agent = new.agent(&state.agents).map(|agent| return &agent.identifier);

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
		.build();

	let add_folder = Button::secondary("Add a folder")
		.disabled(!new.is_idle())
		.on_press(|state: &mut ShellState, transaction| state.add_folder(transaction))
		.build()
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

	let agents = ChoiceGroup::new("new-session/agents", "Agent")
		.choices(state.agents.iter().map(|agent| {
			let key = ["new-session/agent/", agent.identifier.as_str()].concat();
			let choice = Choice::new(key, agent.name.as_str(), chosen_agent == Some(&agent.identifier));

			if agent.state != AgentState::Installed {
				return choice.description(needs(agent));
			}

			let identifier = agent.identifier.clone();

			return choice.on_select(move |state: &mut ShellState, _| state.choose_agent(identifier.clone()));
		}))
		.build();

	let ready = new.is_idle() && chosen_project.is_some() && chosen_agent.is_some();
	let start_label = match new.phase {
		NewSessionPhase::Creating => "Starting",
		NewSessionPhase::Picking | NewSessionPhase::AddingFolder | NewSessionPhase::Failed(_) => "Start session",
	};

	let start = Button::primary(start_label)
		.disabled(!ready)
		.on_press(|state: &mut ShellState, _| state.create_session())
		.build()
		.key("new-session/start");

	let mut panel = col()
		.key("new-session")
		.w_full()
		.max_w(theme.sizes.panel_width)
		.gap(spacing.extra_large)
		.items_start()
		.child(text("New session").font(theme.typography.heading).color(colors.text_primary))
		.child(project_column)
		.child(agents);

	if let NewSessionPhase::Failed(refusal) = &new.phase {
		panel = panel.child(
			text(refusal.words.as_str())
				.key("new-session/refusal")
				.role("alert")
				.wrap()
				.align(Align::Start)
				.font(theme.typography.body)
				.color(colors.danger.foreground),
		);
	}

	return panel.child(start);
}

/// What an agent that cannot start a session needs, as its plugin says it, or in Jade's words.
fn needs(agent: &Agent) -> String {
	if let Some(hint) = &agent.hint {
		return hint.clone();
	}

	let words = match agent.state {
		AgentState::Missing => "Not installed",
		AgentState::SignInRequired => "Needs a sign-in",
		AgentState::VersionUnsupported => "This version is not supported",
		AgentState::Installed | AgentState::Unknown(_) => "Not ready",
	};

	return words.to_owned();
}
