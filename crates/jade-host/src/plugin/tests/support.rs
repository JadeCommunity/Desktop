use crate::configuration::EnvironmentChanges;
use crate::environment::CaptureOptions;
use crate::environment::HostEnvironment;
use crate::plugin::PluginHost;
use crate::plugin::PluginLimits;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::sync::OnceLock;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use tempfile::TempDir;

/// How long building a test component may take.
const BUILD_TIMEOUT: Duration = Duration::from_mins(15);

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

/// Builds the component in `test-plugins/<name>` and returns its path.
///
/// It builds with the same Cargo that runs the tests, for `wasm32-wasip2`, in
/// `target/test-plugins`. The build waits at most [`BUILD_TIMEOUT`].
fn build_test_component(name: &str) -> PathBuf {
	let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
	let target = root.join("target/test-plugins");

	let mut build = Command::new(env!("CARGO"))
		.args(["build", "--target", "wasm32-wasip2", "--manifest-path"])
		.arg(root.join(format!("test-plugins/{name}/Cargo.toml")))
		.arg("--target-dir")
		.arg(&target)
		.stdin(Stdio::null())
		.spawn()
		.expect("cargo starts");

	let deadline = Instant::now() + BUILD_TIMEOUT;

	let status = loop {
		if let Some(status) = build.try_wait().expect("cargo can be waited for") {
			break status;
		}

		assert!(Instant::now() < deadline, "building test-plugins/{name} took longer than {BUILD_TIMEOUT:?}");
		thread::sleep(Duration::from_millis(100));
	};

	assert!(status.success(), "building test-plugins/{name} failed");

	return target.join(format!("wasm32-wasip2/debug/jade_test_plugin_{name}.wasm"));
}

/// How long a test may take before it fails. Tests that wait go through
/// [`within`], so that one that hangs fails instead of stopping the run.
const TEST_LIMIT: Duration = Duration::from_secs(60);

/// Runs `future` and fails the test when it takes longer than [`TEST_LIMIT`].
pub async fn within<T>(future: impl Future<Output = T>) -> T {
	return tokio::time::timeout(TEST_LIMIT, future)
		.await
		.unwrap_or_else(|_| panic!("the test took longer than {TEST_LIMIT:?}"));
}

/// An environment with the `PATH` of the test process, without running a shell.
pub fn environment() -> HostEnvironment {
	let service = BTreeMap::from([("PATH".to_owned(), std::env::var("PATH").unwrap_or_default())]);
	let options = CaptureOptions { shell: Some(PathBuf::from("/nonexistent/shell")), ..CaptureOptions::default() };

	return HostEnvironment::capture_with(&options, &EnvironmentChanges::default(), service);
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
