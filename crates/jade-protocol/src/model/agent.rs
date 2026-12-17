use crate::AgentIdentifier;
use crate::PluginIdentifier;
use crate::open::open_enum;
use crate::open::open_union;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

open_enum! {
	/// Whether an agent can run sessions on the host (D-0044, D-0080, T-0013).
	pub enum AgentState {
		/// The agent's program is on the host's path, and nothing stops it from
		/// running sessions.
		Installed = "installed",

		/// The agent's program is not on the host's path.
		Missing = "missing",

		/// The agent needs the person to sign in to it, on the host, with the
		/// agent itself.
		SignInRequired = "signInRequired",

		/// The plugin does not support the installed version of the agent, so
		/// the agent starts no session until it is updated.
		VersionUnsupported = "versionUnsupported",
	}
}

/// An icon as an SVG document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SvgIcon {
	/// The text of the SVG document.
	pub document: String,
}

open_union! {
	/// The icon of an agent, which its plugin's manifest declares (D-0044).
	#[derive(Eq)]
	pub enum Icon(tag = "type") {
		/// An SVG document.
		Svg(SvgIcon) = "svg",
	}
}

/// An agent that a plugin declares (D-0044).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
	pub identifier: AgentIdentifier,

	/// The name of the agent, for the person.
	pub name: String,

	/// The plugin that declares the agent.
	pub plugin: PluginIdentifier,

	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub icon: Option<Icon>,

	pub state: AgentState,

	/// The version of the agent's program, when it is installed and the plugin
	/// read it (D-0080).
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub version: Option<String>,

	/// What the person can do about the state: the install hint of a missing
	/// agent, or the hint the plugin gives for a sign-in or an update.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub hint: Option<String>,

	/// The folders of the path the host searched, for a missing agent.
	#[serde(default, skip_serializing_if = "Vec::is_empty")]
	pub searched_path: Vec<String>,
}
