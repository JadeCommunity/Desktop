use super::source::PluginOrigin;
use crate::configuration::ConfigurationError;
use semver::Version;
use std::io;
use std::path::PathBuf;
use std::time::Duration;
use thiserror::Error;

/// A failure to read or validate a plugin manifest.
#[derive(Debug, Error)]
pub enum ManifestError {
	/// The file could not be read.
	#[error("cannot read the manifest {}: {source}", path.display())]
	Read {
		path: PathBuf,
		#[source]
		source: io::Error,
	},

	/// The file is not valid TOML, has an unknown key or a value of the wrong
	/// type. `detail` shows the key and the line.
	#[error("invalid manifest:\n{detail}")]
	Parse { detail: String },

	/// The value of `key` is not valid.
	#[error("invalid manifest: {key}: {reason}")]
	Invalid { key: String, reason: String },

	/// An agent of the manifest is not valid.
	#[error("invalid manifest: {0}")]
	Agent(#[source] ConfigurationError),
}

impl ManifestError {
	pub(super) fn invalid(key: impl Into<String>, reason: impl Into<String>) -> Self {
		return Self::Invalid { key: key.into(), reason: reason.into() };
	}
}

/// The reason a plugin did not load. `jade status` shows it.
#[derive(Debug, Error)]
pub enum LoadError {
	/// The manifest could not be read or is not valid.
	#[error(transparent)]
	Manifest(#[from] ManifestError),

	/// The manifest targets a host API version that the host does not support.
	#[error("the plugin targets host API version {requested}, and the host supports {supported}")]
	UnsupportedHostAPI { requested: Version, supported: String },

	/// Another plugin already has the identifier.
	#[error("the identifier {identifier} is already used by the plugin from {origin}")]
	DuplicateIdentifier { identifier: String, origin: PluginOrigin },

	/// The component file could not be read.
	#[error("cannot read the component {}: {source}", path.display())]
	ReadComponent {
		path: PathBuf,
		#[source]
		source: io::Error,
	},

	/// The component is not a valid WebAssembly component.
	#[error("cannot compile the component {}: {detail}", path.display())]
	CompileComponent { path: PathBuf, detail: String },

	/// The component imports a host interface that its manifest does not declare.
	#[error("the component imports the interface {interface}, which its manifest does not declare")]
	UndeclaredInterface { interface: String },

	/// The component imports something that the host does not provide.
	#[error("the component imports {import}, which the host does not provide")]
	UnknownImport { import: String },

	/// The host could not link the interfaces that the manifest declares.
	#[error("cannot link the interfaces of the plugin: {detail}")]
	Link { detail: String },
}

/// A failure of a call into a plugin.
#[derive(Debug, Error)]
pub enum CallError {
	/// No loaded plugin has this identifier.
	#[error("no loaded plugin has the identifier {identifier}")]
	UnknownPlugin { identifier: String },

	/// The plugin has a manifest and no component.
	#[error("the plugin {identifier} has no component")]
	NoComponent { identifier: String },

	/// The call ran longer than its limit by the clock, and the host cancelled
	/// it. The limit counts the time the call spends waiting, for a program or
	/// a WASI function, as well as the time it computes. The host discards the
	/// instance.
	#[error("the call ran longer than {limit:?} and was cancelled")]
	TimeLimit { limit: Duration },

	/// The plugin asked for more memory than its limit allows.
	#[error("the plugin asked for more than {limit} bytes of memory")]
	MemoryLimit { limit: usize },

	/// The instance could not be created.
	#[error("cannot create the instance: {detail}")]
	Instantiate { detail: String },

	/// The call trapped or returned an error. The host drops the instance.
	#[error("the call failed: {detail}")]
	Trapped { detail: String },
}

/// A failure to start the plugin host.
#[derive(Debug, Error)]
pub enum PluginHostError {
	/// The folder of plugins could not be read.
	#[error("cannot read the plugin folder {}: {source}", path.display())]
	ReadDirectory {
		path: PathBuf,
		#[source]
		source: io::Error,
	},

	/// wasmtime could not create its engine.
	#[error("cannot create the WebAssembly engine: {detail}")]
	Engine { detail: String },
}
