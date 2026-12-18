//! Renders the main screens of the desktop application without a display or a GPU (T-0020).
//!
//! Each test renders the shipped application, filled from a fixture, with Rune's CPU renderer and the font smoothing
//! that is the same on every platform. It writes the PNG and the element tree of the screen under
//! `target/tmp/headless`.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use jade_desktop::shell::ShellState;
use jade_desktop::shell::application;
use jade_desktop::shell::fixtures;
use rune::CpuFirst;
use rune::FontSmoothing;
use serde_json::Value;

/// The scale of the rendering, as on a Retina display.
const SCALE: u32 = 2;

/// The size of the window that `application()` opens, in points.
const WINDOW_SIZE: (u32, u32) = (1120, 760);

/// A screen that the checks render, and a text that it shows.
struct Screen {
	name: &'static str,
	fixture: fn() -> ShellState,
	text: &'static str,
}

/// The PNG and the element tree of a screen.
struct Rendering {
	width: u32,
	height: u32,
	tree: String,
}

fn output_directory() -> PathBuf {
	return Path::new(env!("CARGO_TARGET_TMPDIR")).join("headless");
}

fn render(screen: &Screen) -> Rendering {
	let directory = output_directory();
	fs::create_dir_all(&directory).expect("the output directory is created");

	let image_path = directory.join(format!("{}.actual.png", screen.name));
	let tree_path = directory.join(format!("{}.actual.json", screen.name));
	let arguments = [
		"--snap".to_owned(),
		image_path.display().to_string(),
		"--tree".to_owned(),
		tree_path.display().to_string(),
		"--scale".to_owned(),
		SCALE.to_string(),
	];

	application()
		.with_state((screen.fixture)())
		.cpu_first(CpuFirst::Only)
		.font_smoothing(FontSmoothing::Windfoil)
		.args(arguments)
		.try_run()
		.unwrap_or_else(|error| panic!("{} does not render: {error}", screen.name));

	let image = rune::image::png_rgba8(&fs::read(&image_path).expect("the PNG is written"))
		.unwrap_or_else(|error| panic!("the PNG of {} does not decode: {error}", screen.name));

	let tree = tree_lines(&fs::read_to_string(&tree_path).expect("the tree is written"));
	fs::write(directory.join(format!("{}.actual.tree", screen.name)), &tree).expect("the tree is written");

	return Rendering { width: image.width(), height: image.height(), tree };
}

/// The elements of a `--tree` dump, one per line: `path role [x y width height] "text or label"`.
fn tree_lines(dump: &str) -> String {
	let dump: Value = serde_json::from_str(dump).expect("the tree is JSON");
	let elements = dump["elements"].as_array().expect("the tree lists its elements");

	return elements
		.iter()
		.map(|element| {
			let path = element["path"].as_str().expect("an element has a path");
			let role = element["role"].as_str().expect("an element has a role");
			let text = element["text"].as_str().or_else(|| element["label"].as_str());
			let text = text.map_or_default(|text| format!(" {text:?}"));

			let rect = element["rect"].as_array().expect("an element has a rect");
			let rect = rect.iter().map(Value::to_string).collect::<Vec<_>>().join(" ");

			return format!("{path} {role} [{rect}]{text}\n");
		})
		.collect();
}

fn check(screen: &Screen) {
	let rendering = render(screen);

	assert_eq!((rendering.width, rendering.height), (WINDOW_SIZE.0 * SCALE, WINDOW_SIZE.1 * SCALE));
	assert!(
		rendering.tree.contains(&format!("{:?}", screen.text)),
		"{} does not show {:?}:\n{}",
		screen.name,
		screen.text,
		rendering.tree
	);
}

#[test]
fn shell() {
	check(&Screen { name: "shell", fixture: fixtures::groups_by_state, text: "Active" });
}

#[test]
fn session() {
	check(&Screen { name: "session", fixture: fixtures::claude_code_edits_and_plan, text: "Plan" });
}

#[test]
fn permission_request() {
	check(&Screen { name: "permission-request", fixture: fixtures::claude_code_permission_request, text: "Allow" });
}
