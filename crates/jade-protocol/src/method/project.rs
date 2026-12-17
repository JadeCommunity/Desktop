use super::Empty;
use super::Method;
use super::NoError;
use super::error::method_error;
use crate::Project;
use crate::ProjectIdentifier;
use schemars::JsonSchema;
use serde::Deserialize;
use serde::Serialize;

/// `project/list`: the projects of the profile (T-0024).
#[derive(Debug, Clone, Copy)]
pub struct ProjectList;

impl Method for ProjectList {
	const NAME: &'static str = "project/list";
	const CHANGES_STATE: bool = false;

	type Parameters = Empty;
	type Result = ProjectListResult;
	type Error = NoError;
}

/// The result of `project/list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProjectListResult {
	pub projects: Vec<Project>,

	/// The sequence number of the topic `projects` that the list reflects.
	pub sequence: u64,
}

/// `project/add`: adds a folder as a project, and returns it. Adding a folder
/// that already is a project returns that project (T-0024).
#[derive(Debug, Clone, Copy)]
pub struct ProjectAdd;

impl Method for ProjectAdd {
	const NAME: &'static str = "project/add";
	const CHANGES_STATE: bool = true;

	type Parameters = ProjectAddParameters;
	type Result = Project;
	type Error = ProjectAddError;
}

/// The parameters of `project/add`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProjectAddParameters {
	/// The absolute path of the folder on the host.
	pub folder: String,

	/// The name of the project. Left out, it is the name of the folder.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub name: Option<String>,
}

method_error! {
	/// The errors of `project/add`.
	pub enum ProjectAddError {
		FolderNotFound,
		NameEmpty,
	}
}

/// `project/rename`: gives a project another name, and returns it.
#[derive(Debug, Clone, Copy)]
pub struct ProjectRename;

impl Method for ProjectRename {
	const NAME: &'static str = "project/rename";
	const CHANGES_STATE: bool = true;

	type Parameters = ProjectRenameParameters;
	type Result = Project;
	type Error = ProjectRenameError;
}

/// The parameters of `project/rename`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRenameParameters {
	pub project: ProjectIdentifier,
	pub name: String,
}

method_error! {
	/// The errors of `project/rename`.
	pub enum ProjectRenameError {
		ProjectNotFound,
		NameEmpty,
	}
}

/// `project/remove`: removes a project. Its folder and the agents' histories
/// stay as they are (D-0045).
#[derive(Debug, Clone, Copy)]
pub struct ProjectRemove;

impl Method for ProjectRemove {
	const NAME: &'static str = "project/remove";
	const CHANGES_STATE: bool = true;

	type Parameters = ProjectRemoveParameters;
	type Result = ();
	type Error = ProjectRemoveError;
}

/// The parameters of `project/remove`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRemoveParameters {
	pub project: ProjectIdentifier,
}

method_error! {
	/// The errors of `project/remove`.
	pub enum ProjectRemoveError {
		ProjectNotFound,
	}
}
