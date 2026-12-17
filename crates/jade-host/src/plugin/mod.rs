//! The host's side of the plugin API: manifests, loading, and wasmtime
//! instances that run inside limits (D-0032, D-0034, D-0055).

pub use self::error::CallError;
pub use self::error::LoadError;
pub use self::error::ManifestError;
pub use self::error::PluginHostError;
pub use self::host::PluginFailure;
pub use self::host::PluginHost;
pub use self::limits::PluginLimits;
pub use self::loaded::AgentStatus;
pub use self::loaded::Plugin;
pub use self::manifest::Interface;
pub use self::manifest::MANIFEST_FILE_NAME;
pub use self::manifest::Manifest;
pub use self::manifest::SUPPORTED_HOST_API;
pub use self::programs::ProgramAccess;
pub use self::source::EmbeddedFile;
pub use self::source::EmbeddedPlugin;
pub use self::source::PluginOrigin;

pub mod bindings;

mod epoch;
mod error;
mod host;
mod limits;
mod loaded;
mod manifest;
mod programs;
mod runtime;
mod source;

#[cfg(test)]
mod tests;
