use std::io;
use std::path::Path;
use std::path::PathBuf;
use thiserror::Error;

/// A failure to load the configuration file.
#[derive(Debug, Error)]
pub enum ConfigurationError {
	/// The file could not be read.
	#[error("cannot read the configuration file {}: {source}", path.display())]
	Read {
		path: PathBuf,
		#[source]
		source: io::Error,
	},

	/// The file is not valid TOML, has an unknown key or a value of the wrong
	/// type. `detail` shows the key and the line.
	#[error("invalid configuration{}:\n{detail}", file_suffix(path))]
	Parse { path: PathBuf, detail: String },

	/// The value of `key` is not valid.
	#[error("invalid configuration{}: {key}: {reason}", file_suffix(path))]
	Invalid { path: PathBuf, key: String, reason: String },
}

impl ConfigurationError {
	pub(super) fn invalid(key: impl Into<String>, reason: impl Into<String>) -> Self {
		return Self::Invalid { path: PathBuf::new(), key: key.into(), reason: reason.into() };
	}

	pub(super) fn in_file(self, file: PathBuf) -> Self {
		return match self {
			Self::Parse { detail, .. } => Self::Parse { path: file, detail },
			Self::Invalid { key, reason, .. } => Self::Invalid { path: file, key, reason },
			other @ Self::Read { .. } => other,
		};
	}
}

fn file_suffix(path: &Path) -> String {
	if path.as_os_str().is_empty() {
		return String::new();
	}

	return format!(" in {}", path.display());
}
