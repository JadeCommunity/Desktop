use crate::ProjectIdentifier;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// A folder that a person added, to which sessions belong (D-0045).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Project {
	pub identifier: ProjectIdentifier,

	/// The name of the project, for the person. It starts as the name of the
	/// folder.
	pub name: String,

	/// The absolute path of the folder on the host.
	pub folder: String,

	/// Whether the folder still exists. No session starts in a project whose
	/// folder is gone (T-0024).
	pub folder_exists: bool,
}
