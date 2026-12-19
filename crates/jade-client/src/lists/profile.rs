use super::List;
use crate::Client;
use jade_protocol::Agent;
use jade_protocol::PluginSettings;
use jade_protocol::Project;
use jade_protocol::Session;

/// The lists of a profile that every client needs: its sessions, its agents,
/// its projects and the settings of its plugins (D-0082).
#[derive(Debug, Clone)]
pub struct ProfileLists {
	/// The sessions of the index (D-0069).
	pub sessions: List<Session>,

	/// The agents, with their install and sign-in state (D-0080).
	pub agents: List<Agent>,

	/// The projects (D-0045).
	pub projects: List<Project>,

	/// The settings of each loaded plugin, with their values (D-0102).
	pub settings: List<PluginSettings>,
}

impl ProfileLists {
	/// Starts the four lists on the connection of `client`. It must be called
	/// inside a Tokio runtime.
	#[must_use]
	pub fn start(client: &Client) -> Self {
		return Self {
			sessions: List::start(client),
			agents: List::start(client),
			projects: List::start(client),
			settings: List::start(client),
		};
	}
}
