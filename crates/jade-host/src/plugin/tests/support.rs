use crate::plugin::PluginHost;
use crate::plugin::PluginLimits;
use crate::test_support::build_test_component;

pub use crate::test_support::environment;
pub use crate::test_support::within;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::sync::OnceLock;
use tempfile::TempDir;

/// The component of `test-plugins/behavior`, built once for all the tests.
pub fn behavior_component() -> &'static Path {
	static COMPONENT: OnceLock<PathBuf> = OnceLock::new();

	return COMPONENT.get_or_init(|| return build_test_component("behavior"));
}

/// The component of `test-plugins/driver`, built once for all the tests.
pub fn driver_component() -> &'static Path {
	static COMPONENT: OnceLock<PathBuf> = OnceLock::new();

	return COMPONENT.get_or_init(|| return build_test_component("driver"));
}

/// A manifest for the behavior component.
pub fn behavior_manifest(identifier: &str, host_api_version: &str, interfaces: &str, programs: &str) -> String {
	return format!(
		r#"
identifier = "{identifier}"
name = "Behavior"
version = "0.1.0"
host_api_version = "{host_api_version}"
interfaces = [{interfaces}]
programs = [{programs}]
component = "plugin.wasm"

[[agents]]
identifier = "count"
name = "Counter"
program = "counter"
"#
	);
}

/// The folder of plugins of one test.
pub struct Plugins {
	directory: TempDir,
}

impl Plugins {
	pub fn new() -> Self {
		return Self { directory: tempfile::tempdir().expect("a temporary folder") };
	}

	/// Adds a plugin folder with a manifest.
	pub fn add(&self, folder: &str, manifest: &str) -> PathBuf {
		let path = self.directory.path().join(folder);

		fs::create_dir_all(&path).expect("the plugin folder");
		fs::write(path.join("plugin.toml"), manifest).expect("the manifest");

		return path;
	}

	/// Adds a plugin folder with a manifest and the behavior component.
	pub fn add_with_component(&self, folder: &str, manifest: &str) {
		self.add_with(folder, manifest, behavior_component());
	}

	/// Adds a plugin folder with a manifest and `component`.
	pub fn add_with(&self, folder: &str, manifest: &str, component: &Path) {
		let path = self.add(folder, manifest);

		fs::copy(component, path.join("plugin.wasm")).expect("the component");
	}

	pub fn path(&self) -> &Path {
		return self.directory.path();
	}

	pub fn load(&self) -> PluginHost {
		return self.load_with(PluginLimits::default());
	}

	pub fn load_with(&self, limits: PluginLimits) -> PluginHost {
		return PluginHost::load(self.directory.path(), limits, environment()).expect("the plugin host loads");
	}
}
