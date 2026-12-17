use super::Empty;
use super::Method;
use super::NoError;
use crate::PluginIdentifier;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// `host/status`: what the host is doing (T-0045).
#[derive(Debug, Clone, Copy)]
pub struct HostStatus;

impl Method for HostStatus {
	const NAME: &'static str = "host/status";
	const CHANGES_STATE: bool = false;

	type Parameters = Empty;
	type Result = HostStatusResult;
	type Error = NoError;
}

/// A plugin that the host loaded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LoadedPlugin {
	pub identifier: PluginIdentifier,
	pub version: String,
}

/// A plugin that the host did not load (T-0008).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct FailedPlugin {
	/// The plugin's identifier, or the path of its folder when the manifest
	/// could not be read.
	pub plugin: String,

	/// Why the plugin did not load.
	pub reason: String,
}

/// The result of `host/status`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct HostStatusResult {
	/// The version of the host.
	pub version: String,

	/// The path of the state directory.
	pub state_directory: String,

	/// The path of the socket the host listens on.
	pub socket: String,

	pub loaded_plugins: Vec<LoadedPlugin>,
	pub failed_plugins: Vec<FailedPlugin>,

	/// The problems the host found in its configuration, for the person.
	pub configuration_problems: Vec<String>,

	/// Whether the host captured the environment of the login shell (D-0043).
	pub environment_captured: bool,

	/// Why the capture failed, when it did.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub environment_problem: Option<String>,
}
