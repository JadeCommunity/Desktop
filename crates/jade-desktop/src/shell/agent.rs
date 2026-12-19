use jade_protocol::AgentIdentifier;
use jade_protocol::AgentModel;
use jade_protocol::AgentState;
use jade_protocol::Icon;
use jade_protocol::PluginIdentifier;
use rune::IconSource;
use rune::OwnedIcon;

/// An agent as the window shows it: its name and mark, whether it can start a session (T-0013), and the models it
/// offers (D-0101).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
	pub identifier: AgentIdentifier,

	pub name: String,

	/// The mark of the agent, from the `icon.svg` of its plugin (D-0044), not from Reicon. `None` when the plugin gives
	/// none or its SVG does not read, and then the row shows no mark.
	pub icon: Option<IconSource>,

	pub state: AgentState,

	/// What the person can do about the state, as the host gives it.
	pub hint: Option<String>,

	/// The plugin that declares the agent, whose settings the settings window shows with it (D-0102).
	pub plugin: PluginIdentifier,

	/// The version of the agent's program, when it is installed and the plugin read it.
	pub version: Option<String>,

	/// The models that the agent offers, in its order. Empty until the host has listed them.
	pub models: Vec<AgentModel>,
}

impl From<jade_protocol::Agent> for Agent {
	/// Reads the agent of the host's list, and its mark once, so that no frame parses an SVG.
	fn from(agent: jade_protocol::Agent) -> Self {
		let icon = agent.icon.as_ref().and_then(|icon| {
			return match icon {
				Icon::Svg(svg) => OwnedIcon::from_restricted_svg(agent.identifier.as_str(), &svg.document)
					.ok()
					.map(IconSource::from),
				Icon::Unknown(_) => None,
			};
		});

		return Self {
			identifier: agent.identifier,
			name: agent.name,
			icon,
			state: agent.state,
			hint: agent.hint,
			plugin: agent.plugin,
			version: agent.version,
			models: agent.models,
		};
	}
}
