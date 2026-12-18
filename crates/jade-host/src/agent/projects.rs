use jade_protocol::ProjectIdentifier;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Where the host finds the folder of a project, which is where the agent of
/// a session runs (D-0045).
pub trait ProjectFolders: Send + Sync {
	/// The folder of `project`, or nothing when no project has the identifier.
	fn folder(&self, project: &ProjectIdentifier) -> Option<PathBuf>;
}

impl ProjectFolders for BTreeMap<ProjectIdentifier, PathBuf> {
	fn folder(&self, project: &ProjectIdentifier) -> Option<PathBuf> {
		return self.get(project).cloned();
	}
}

/// No project at all, for a host that does not keep projects yet (T-0024).
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProjects;

impl ProjectFolders for NoProjects {
	fn folder(&self, _project: &ProjectIdentifier) -> Option<PathBuf> {
		return None;
	}
}
