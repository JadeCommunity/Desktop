use std::path::Path;
use std::path::PathBuf;

/// Why a script could not be loaded.
#[derive(Debug, thiserror::Error)]
pub enum ScriptError {
	#[error("cannot read the script {}", path.display())]
	Read {
		path: PathBuf,
		#[source]
		source: std::io::Error,
	},

	#[error("the script is not valid{}", location(path.as_deref()))]
	Parse {
		path: Option<PathBuf>,
		#[source]
		source: serde_json::Error,
	},

	#[error("turn {turn} does not end with an endTurn or an exit step")]
	TurnNeverEnds { turn: usize },
}

fn location(path: Option<&Path>) -> String {
	return path.map_or_else(String::new, |path| format!(": {}", path.display()));
}

impl ScriptError {
	/// Names the file a parse error came from.
	pub(super) fn at(self, path: &Path) -> Self {
		return match self {
			Self::Parse { source, .. } => Self::Parse { path: Some(path.to_path_buf()), source },
			other => other,
		};
	}
}
