use std::collections::BTreeSet;

use jade_client::AskKey;
use jade_client::SessionReading;
use jade_client::SessionStatus;
use jade_protocol::AgentIdentifier;
use jade_protocol::AgentState;
use jade_protocol::ConfigurationOptionIdentifier;
use jade_protocol::MessageIdentifier;
use jade_protocol::Project;
use jade_protocol::ProjectIdentifier;
use jade_protocol::SessionIdentifier;

use super::Agent;
use super::Refusal;

/// What fills the window beside the sidebar.
#[derive(Debug, Default)]
pub enum MainView {
	/// Nothing is open.
	#[default]
	Empty,

	/// The person starts a session (D-0045).
	NewSession(NewSession),

	/// The person works with an agent in a session.
	Session(Box<OpenSession>),
}

/// The person picks a project and an agent for a new session.
///
/// A choice that the lists no longer hold falls back to the first one that can start a session, so the view never
/// offers a project or an agent that is gone.
#[derive(Debug, Default)]
pub struct NewSession {
	pub project: Option<ProjectIdentifier>,

	pub agent: Option<AgentIdentifier>,

	pub phase: NewSessionPhase,
}

/// Where the start of a new session stands.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum NewSessionPhase {
	/// The person picks a project and an agent.
	#[default]
	Picking,

	/// The dialog to pick a folder is open, or the host adds the folder as a project.
	AddingFolder,

	/// The host starts the session.
	Creating,

	/// The host did not add the folder or start the session. The person can pick again.
	Failed(Refusal),
}

impl NewSession {
	/// The project the session starts in: the chosen one while its folder exists, or else the first whose folder does.
	#[must_use]
	pub fn project<'projects>(&self, projects: &'projects [Project]) -> Option<&'projects Project> {
		let chosen = self.project.as_ref().and_then(|identifier| {
			return projects
				.iter()
				.find(|project| return project.identifier == *identifier && project.folder_exists);
		});

		return chosen.or_else(|| return projects.iter().find(|project| return project.folder_exists));
	}

	/// The agent that runs the session: the chosen one while it is installed, or else the first that is.
	#[must_use]
	pub fn agent<'agents>(&self, agents: &'agents [Agent]) -> Option<&'agents Agent> {
		let ready = |agent: &&Agent| return agent.state == AgentState::Installed;
		let chosen = self.agent.as_ref().and_then(|identifier| {
			return agents.iter().filter(ready).find(|agent| return agent.identifier == *identifier);
		});

		return chosen.or_else(|| return agents.iter().find(ready));
	}

	/// Whether the person can ask for the session now: nothing is on its way to the host.
	#[must_use]
	pub const fn is_idle(&self) -> bool {
		return matches!(self.phase, NewSessionPhase::Picking | NewSessionPhase::Failed(_));
	}
}

/// A session that the main area shows, and what the window keeps about it.
#[derive(Debug)]
pub struct OpenSession {
	pub identifier: SessionIdentifier,

	/// The state of the session as `jade-client` keeps it: its transcript, plan, options and turn.
	pub reading: SessionReading,

	/// What the person should know about the session, such as why the host could not open it.
	pub notice: Option<String>,

	/// The turns whose tool calls and thinking the person unfolded, by the identifier of their prompt. Every turn starts
	/// folded.
	pub unfolded: BTreeSet<Option<MessageIdentifier>>,

	/// Whether the person unfolded the plan.
	pub plan_unfolded: bool,

	/// What opened over the session: a menu, a dialog or the list of values of an option. One at a time.
	pub overlay: SessionOverlay,

	/// The asks whose note that another client answered them the person dismissed.
	pub dismissed: BTreeSet<AskKey>,
}

/// What opened over an open session.
#[derive(Debug, Default, PartialEq, Eq)]
pub enum SessionOverlay {
	#[default]
	None,

	/// The menu of the session, which settles or deletes it.
	Menu,

	/// The dialog that asks the person to confirm that the session goes.
	ConfirmingDelete,

	/// The list of values of this configuration option.
	Choosing(ConfigurationOptionIdentifier),
}

impl OpenSession {
	/// A session whose state has not come yet.
	#[must_use]
	pub const fn new(identifier: SessionIdentifier) -> Self {
		return Self {
			identifier,
			reading: SessionReading { state: None, status: SessionStatus::Loading, closed: Vec::new() },
			notice: None,
			unfolded: BTreeSet::new(),
			plan_unfolded: false,
			overlay: SessionOverlay::None,
			dismissed: BTreeSet::new(),
		};
	}

	/// Whether the list of values of `option` is open.
	#[must_use]
	pub fn is_choosing(&self, option: &ConfigurationOptionIdentifier) -> bool {
		return matches!(&self.overlay, SessionOverlay::Choosing(choosing) if choosing == option);
	}
}
