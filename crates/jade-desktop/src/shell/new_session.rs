//! What the person does to start a session: pick a project or add a folder as one, pick an agent, and start (D-0045).

use jade_protocol::AgentIdentifier;
use jade_protocol::Project;
use jade_protocol::ProjectIdentifier;
use jade_protocol::Session;
use rune::FileDialogOptions;
use rune::FileDialogResult;
use rune::Tx;

use super::Intent;
use super::MainView;
use super::NewSession;
use super::NewSessionPhase;
use super::Refusal;
use super::ShellState;

/// The title of the dialog that picks a folder.
const ADD_FOLDER_TITLE: &str = "Add a folder as a project";

impl ShellState {
	/// Shows the view that starts a session, unless it shows already.
	pub fn start_new_session(&mut self) {
		if !matches!(self.main, MainView::NewSession(_)) {
			self.main = MainView::NewSession(NewSession::default());
		}
	}

	pub fn choose_project(&mut self, project: ProjectIdentifier) {
		if let MainView::NewSession(new) = &mut self.main {
			new.project = Some(project);
		}
	}

	pub fn choose_agent(&mut self, agent: AgentIdentifier) {
		if let MainView::NewSession(new) = &mut self.main {
			new.agent = Some(agent);
		}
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

	/// Asks the host to start a session in the project and with the agent that the view shows.
	pub fn create_session(&mut self) {
		let MainView::NewSession(new) = &mut self.main else {
			return;
		};

		if !new.is_idle() {
			return;
		}

		let (Some(project), Some(agent)) = (new.project(&self.projects), new.agent(&self.agents)) else {
			return;
		};

		let intent = Intent::Create { project: project.identifier.clone(), agent: agent.identifier.clone() };

		new.phase = NewSessionPhase::Creating;
		self.outbox.send(intent);
	}

	/// The host started the session: it shows in the sidebar at once, and opens.
	pub(super) fn created(&mut self, session: Session) {
		if !matches!(&self.main, MainView::NewSession(new) if new.phase == NewSessionPhase::Creating) {
			return;
		}

		let identifier = session.identifier.clone();

		if !self.sessions.iter().any(|held| return held.identifier == identifier) {
			self.sessions.push(session);
		}

		self.open(identifier);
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
