//! What the person does to start a session: pick a project or add a folder as one, write the first prompt, pick the
//! model that answers it and send it (D-0045, D-0101).

use std::mem;

use jade_protocol::AgentIdentifier;
use jade_protocol::Project;
use jade_protocol::ProjectIdentifier;
use jade_protocol::Session;
use rune::FileDialogOptions;
use rune::FileDialogResult;
use rune::TextEdit;
use rune::Tx;

use super::Delivery;
use super::Intent;
use super::MainView;
use super::ModelPick;
use super::NewSession;
use super::NewSessionList;
use super::NewSessionPhase;
use super::Refusal;
use super::ShellState;
use super::StartingModel;

/// The title of the dialog that picks a folder.
const ADD_FOLDER_TITLE: &str = "Add a folder as a project";

impl ShellState {
	/// Shows the view that starts a session, on the model used last, unless it shows already.
	pub fn start_new_session(&mut self) {
		if matches!(self.main, MainView::NewSession(_)) {
			return;
		}

		let new = NewSession { pick: self.model_used_last.clone(), ..NewSession::default() };

		self.main = MainView::NewSession(Box::new(new));
	}

	pub fn choose_project(&mut self, project: ProjectIdentifier) {
		if let MainView::NewSession(new) = &mut self.main {
			new.project = Some(project);
		}
	}

	/// Opens a list of the composer of the new session, or closes it when it is open.
	pub fn toggle_new_session_list(&mut self, list: NewSessionList) {
		if let MainView::NewSession(new) = &mut self.main {
			new.choosing = (new.choosing != Some(list)).then_some(list);
		}
	}

	/// Closes the open list of the composer of the new session.
	pub const fn close_new_session_list(&mut self) {
		if let MainView::NewSession(new) = &mut self.main {
			new.choosing = None;
		}
	}

	/// Picks the model of `agent` whose value is `model`, or with `None` the model that the agent starts on by itself.
	/// The effort stays when the model offers it, and otherwise goes back to the agent's own.
	pub fn choose_model(&mut self, agent: &AgentIdentifier, model: Option<&str>) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		let effort = new
			.model(&self.agents)
			.and_then(|starting| return starting.effort)
			.map(|effort| return effort.value.clone());

		let pick = ModelPick { agent: agent.clone(), model: model.map(str::to_owned), effort };

		new.pick = StartingModel::of(Some(&pick), &self.agents).map(|starting| return starting.pick());
		new.choosing = None;
	}

	/// Puts the effort at `stop` of the slider: the first stop leaves it to the agent, and the others are the efforts of
	/// the model that the view shows. The slider stays open.
	pub fn choose_effort(&mut self, stop: usize) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		new.pick = new.model(&self.agents).map(|starting| return starting.at_effort_stop(stop));
	}

	/// The draft of the first prompt, while the view that starts a session shows.
	pub const fn new_session_draft(&mut self) -> Option<&mut TextEdit> {
		return match &mut self.main {
			MainView::NewSession(new) => Some(&mut new.composer.draft),
			MainView::Empty | MainView::Session(_) => None,
		};
	}

	/// Opens the dialog that picks a folder, which becomes a project of the new session.
	pub fn add_folder(&mut self, transaction: &mut Tx) {
		self.start_new_session();

		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		if !new.is_idle() {
			return;
		}

		new.phase = NewSessionPhase::AddingFolder;

		let options = FileDialogOptions { title: ADD_FOLDER_TITLE.to_owned(), ..FileDialogOptions::default() };

		transaction.open_folder(options, |state: &mut Self, result, _| state.folder_chosen(result));
	}

	/// Asks the host to start a session in the project and on the model that the view shows, for the prompt in the
	/// composer. Nothing reaches the host before the person sends a prompt.
	pub fn create_session(&mut self) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		if !new.is_idle() {
			return;
		}

		let (Some(project), Some(starting)) = (new.project(&self.projects), new.model(&self.agents)) else {
			return;
		};

		let Some(prompt) = new.composer.send(false) else {
			return;
		};

		let intent = Intent::Create {
			project: project.identifier.clone(),
			agent: starting.agent.identifier.clone(),
			model: starting.choice(),
		};

		new.pick = Some(starting.pick());
		new.choosing = None;
		new.phase = NewSessionPhase::Creating { prompt };
		self.outbox.send(intent);
	}

	/// The host started the session: it shows in the sidebar at once and opens, its composer takes the prompt to the
	/// agent, and its model becomes the model used last.
	pub(super) fn created(&mut self, session: Session) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		let NewSessionPhase::Creating { prompt } = &mut new.phase else {
			return;
		};

		let prompt = mem::take(prompt);
		let composer = mem::take(&mut new.composer);
		let identifier = session.identifier.clone();

		if let Some(pick) = new.pick.take() {
			self.model_used_last = Some(pick);
		}

		if !self.sessions.iter().any(|held| return held.identifier == identifier) {
			self.sessions.push(session);
		}

		self.composers.insert(identifier.clone(), composer);
		self.open(identifier.clone());
		self.outbox.send(Intent::Prompt { session: identifier, text: prompt });
	}

	/// The host did not start the session: the prompt stays in the composer, marked as not sent, until the person sends
	/// it again.
	pub(super) fn not_created(&mut self, refusal: Refusal) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		if !matches!(new.phase, NewSessionPhase::Creating { .. }) {
			return;
		}

		new.phase = NewSessionPhase::Picking;
		new.composer.delivery = Delivery::NotSent(refusal);
	}

	/// The host added the folder as a project: it shows in the list at once, and is chosen.
	pub(super) fn project_added(&mut self, project: Project) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		new.project = Some(project.identifier.clone());
		new.phase = NewSessionPhase::Picking;

		if !self.projects.iter().any(|held| return held.identifier == project.identifier) {
			self.projects.push(project);
		}
	}

	fn folder_chosen(&mut self, result: FileDialogResult) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		if new.phase != NewSessionPhase::AddingFolder {
			return;
		}

		let folder = match result {
			Ok(Some(path)) => path,
			Ok(None) => {
				new.phase = NewSessionPhase::Picking;

				return;
			}
			Err(error) => {
				new.phase =
					NewSessionPhase::Failed(Refusal::new(format!("The dialog to pick a folder did not open: {error}")));

				return;
			}
		};

		let Some(folder) = folder.to_str() else {
			new.phase =
				NewSessionPhase::Failed(Refusal::new("The path of this folder is not text that the host reads"));

			return;
		};

		self.outbox.send(Intent::AddProject { folder: folder.to_owned() });
	}
}
