//! Compares the main screens of the desktop application with accepted snapshots, without a display or a GPU
//! (T-0020).
//!
//! Each test renders the shipped application, filled from a fixture, with Rune's CPU renderer and the font smoothing
//! that is the same on every platform. It renders under a dark system, in Jade Dark, and under a light one, in Jade
//! Light (T-0093), and compares each PNG and element tree with the files under `tests/snapshots`: `<screen>.png` and
//! `<screen>-light.png`, and one `<screen>.tree` for both, since a theme changes colours only. It fails on any
//! difference. On failure it leaves `<snapshot>.actual.png`, `<snapshot>.actual.tree` and `<snapshot>.difference.png`
//! under `target/tmp/headless`.
//!
//! With `JADE_ACCEPT_SNAPSHOTS=1`, which `devenv tasks run desktop:headless --input accept=true` sets, a test writes
//! the new rendering over the snapshots of its screen when they differ, and passes. A light tree that differs from the
//! dark one still fails.

use std::fmt;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::path::PathBuf;

use jade_desktop::shell::ShellState;
use jade_desktop::shell::application;
use jade_desktop::shell::fixtures;
use rune::CpuFirst;
use rune::FontSmoothing;
use rune::image::RgbaImage;
use serde_json::Value;
use similar::TextDiff;

/// The scale of the rendering, as on a Retina display.
const SCALE: &str = "2";

/// How far a channel of a pixel may move before the pixel counts as changed. Metal and the CPU renderer differ by up
/// to 2 on the same screen, and a moved or removed element changes channels by far more.
const CHANNEL_TOLERANCE: u8 = 2;

/// The appearance of the system that a screen renders under. The fixtures keep the system's mode, so a screen draws in
/// Jade Dark under the dark one and in Jade Light under the light one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SystemAppearance {
	Dark,
	Light,
}

impl SystemAppearance {
	const ALL: [Self; 2] = [Self::Dark, Self::Light];

	/// The value of Rune's `--theme`.
	const fn flag(self) -> &'static str {
		return match self {
			Self::Dark => "dark",
			Self::Light => "light",
		};
	}

	/// What the name of a PNG ends with. The dark snapshots came first, and keep their names.
	const fn suffix(self) -> &'static str {
		return match self {
			Self::Dark => "",
			Self::Light => "-light",
		};
	}
}

/// A screen that the checks render, the fixture that fills it, and the appearance of the system.
struct Screen {
	name: &'static str,
	fixture: fn() -> ShellState,
	appearance: SystemAppearance,
}

impl Screen {
	/// The name of the PNG of this screen in its appearance, and of the files that a failure leaves.
	fn snapshot(&self) -> String {
		return [self.name, self.appearance.suffix()].concat();
	}
}

/// What Rune drew for a screen: the PNG as written, its pixels, and the element tree as lines.
struct Rendering {
	png: Vec<u8>,
	image: RgbaImage,
	tree: String,
}

/// How a rendering differs from the accepted snapshots of its screen.
enum Difference {
	Missing,
	Size { snapshot: (u32, u32), actual: (u32, u32) },
	Pixels { changed: usize, image: Vec<u8> },
	Tree { unified: String },
}

impl fmt::Display for Difference {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		return match self {
			Self::Missing => write!(formatter, "no snapshot is accepted"),
			Self::Size { snapshot, actual } => write!(
				formatter,
				"the PNG is {}x{}, and the snapshot {}x{}",
				actual.0, actual.1, snapshot.0, snapshot.1
			),
			Self::Pixels { changed, .. } => write!(formatter, "{changed} pixels changed"),
			Self::Tree { unified } => write!(formatter, "the element tree changed:\n{unified}"),
		};
	}
}

fn snapshot_directory() -> PathBuf {
	return Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots");
}

fn output_directory() -> PathBuf {
	return Path::new(env!("CARGO_TARGET_TMPDIR")).join("headless");
}

fn accepting() -> bool {
	return std::env::var_os("JADE_ACCEPT_SNAPSHOTS").is_some_and(|value| value == "1");
}

fn render(screen: &Screen) -> Rendering {
	let directory = output_directory();
	fs::create_dir_all(&directory).expect("the output directory is created");

	let image_path = directory.join(format!("{}.actual.png", screen.snapshot()));
	let tree_path = directory.join(format!("{}.actual.json", screen.snapshot()));
	let arguments = [
		"--snap".to_owned(),
		image_path.display().to_string(),
		"--tree".to_owned(),
		tree_path.display().to_string(),
		"--scale".to_owned(),
		SCALE.to_owned(),
		"--theme".to_owned(),
		screen.appearance.flag().to_owned(),
	];

	// Text draws only from the fonts that the desktop bundles, as on every system. Otherwise macOS draws the keyboard
	// symbols, such as the ⌘ of the search field, in its own interface font.
	rune::text::set_system_fonts(false);

	application()
		.with_state((screen.fixture)())
		.cpu_first(CpuFirst::Only)
		.font_smoothing(FontSmoothing::Windfoil)
		.args(arguments)
		.try_run()
		.unwrap_or_else(|error| panic!("{} does not render: {error}", screen.name));

	let png = fs::read(&image_path).expect("the PNG is written");
	let image = decode(&png, &image_path);

	let tree = tree_lines(&fs::read_to_string(&tree_path).expect("the tree is written"));
	remove(&tree_path);

	return Rendering { png, image, tree };
}

fn decode(png: &[u8], path: &Path) -> RgbaImage {
	return rune::image::png_rgba8(png).unwrap_or_else(|error| panic!("{} does not decode: {error}", path.display()));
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

/// How `rendering` differs from the PNG of `screen` in its appearance, and from the tree of the screen, which both
/// appearances share.
fn compare(screen: &Screen, rendering: &Rendering) -> Vec<Difference> {
	let directory = snapshot_directory();
	let image_path = directory.join(format!("{}.png", screen.snapshot()));
	let tree_path = directory.join(format!("{}.tree", screen.name));

	let mut differences = Vec::new();

	match fs::read(&image_path) {
		Ok(png) => differences.extend(compare_pixels(&decode(&png, &image_path), &rendering.image)),
		Err(_) => differences.push(Difference::Missing),
	}

	let Ok(tree) = fs::read_to_string(&tree_path) else {
		if !differences.iter().any(|difference| matches!(difference, Difference::Missing)) {
			differences.push(Difference::Missing);
		}

		return differences;
	};

	if tree != rendering.tree {
		let unified = TextDiff::from_lines(&tree, &rendering.tree)
			.unified_diff()
			.context_radius(2)
			.header("snapshot", "actual")
			.to_string();

		differences.push(Difference::Tree { unified });
	}

	return differences;
}

/// The pixels that moved beyond the tolerance, drawn red over the dimmed snapshot.
fn compare_pixels(snapshot: &RgbaImage, actual: &RgbaImage) -> Option<Difference> {
	if snapshot.dimensions() != actual.dimensions() {
		return Some(Difference::Size { snapshot: snapshot.dimensions(), actual: actual.dimensions() });
	}

	let mut changed = 0;
	let mut image = Vec::with_capacity(snapshot.as_raw().len());

	let (snapshot_pixels, _) = snapshot.as_raw().as_chunks::<4>();
	let (actual_pixels, _) = actual.as_raw().as_chunks::<4>();

	for (before, after) in snapshot_pixels.iter().zip(actual_pixels) {
		let moved = before
			.iter()
			.zip(after)
			.any(|(before, after)| before.abs_diff(*after) > CHANNEL_TOLERANCE);

		changed += usize::from(moved);
		image.extend(difference_pixel(*before, moved));
	}

	return (changed > 0).then_some(Difference::Pixels { changed, image });
}

/// A pixel of the difference image: red where the rendering moved, and the snapshot dimmed elsewhere.
const fn difference_pixel(before: [u8; 4], moved: bool) -> [u8; 4] {
	if moved {
		return [255, 0, 0, 255];
	}

	return [before[0] / 3, before[1] / 3, before[2] / 3, 255];
}

fn remove(path: &Path) {
	match fs::remove_file(path) {
		Ok(()) => {}
		Err(error) if error.kind() == ErrorKind::NotFound => {}
		Err(error) => panic!("{} is not removed: {error}", path.display()),
	}
}

fn write(path: &Path, contents: impl AsRef<[u8]>) {
	fs::write(path, contents).unwrap_or_else(|error| panic!("{} is not written: {error}", path.display()));
}

/// Writes the PNG of `screen` in its appearance, and the tree from the dark one, which the light one must match.
fn accept(screen: &Screen, rendering: &Rendering) {
	let snapshots = snapshot_directory();
	fs::create_dir_all(&snapshots).expect("the snapshot directory is created");

	write(&snapshots.join(format!("{}.png", screen.snapshot())), &rendering.png);

	if screen.appearance == SystemAppearance::Dark {
		write(&snapshots.join(format!("{}.tree", screen.name)), &rendering.tree);
	}
}

/// Checks the screen `name` filled by `fixture` under a dark system, then under a light one.
fn check_both(name: &'static str, fixture: fn() -> ShellState) {
	for appearance in SystemAppearance::ALL {
		check(&Screen { name, fixture, appearance });
	}
}

fn check(screen: &Screen) {
	let output = output_directory();
	let actual_image = output.join(format!("{}.actual.png", screen.snapshot()));
	let actual_tree = output.join(format!("{}.actual.tree", screen.snapshot()));
	let difference_image = output.join(format!("{}.difference.png", screen.snapshot()));

	remove(&actual_tree);
	remove(&difference_image);

	let rendering = render(screen);
	let differences = compare(screen, &rendering);

	if differences.is_empty() {
		remove(&actual_image);
		return;
	}

	// The light rendering takes the tree of the dark one, so accepting cannot make a light tree that differs pass.
	let light_tree_differs = screen.appearance == SystemAppearance::Light
		&& differences
			.iter()
			.any(|difference| matches!(difference, Difference::Tree { .. }));

	if accepting() && !light_tree_differs {
		remove(&actual_image);
		accept(screen, &rendering);
		return;
	}

	write(&actual_tree, &rendering.tree);

	let pixels = differences.iter().find_map(|difference| match difference {
		Difference::Pixels { image, .. } => Some(image),
		_ => None,
	});

	if let Some(pixels) = pixels {
		let (width, height) = rendering.image.dimensions();
		let png = rune::encode_png_rgba8(width, height, pixels).expect("the difference encodes as a PNG");

		write(&difference_image, png);
	}

	let report = differences
		.iter()
		.map(|difference| format!("- {difference}"))
		.collect::<Vec<_>>()
		.join("\n");

	assert!(
		!light_tree_differs,
		"{} differs from its snapshots in tests/snapshots:\n{report}\n\nThe tree of the light theme must be the tree \
		 of the dark one, since a theme changes colours only. The rendering is in {}.",
		screen.snapshot(),
		output.display()
	);

	panic!(
		"{} differs from its snapshots in tests/snapshots:\n{report}\n\nThe rendering is in {}. If the change is \
		 meant, accept it with `devenv tasks run desktop:headless --input accept=true`.",
		screen.snapshot(),
		output.display()
	);
}

#[test]
fn shell() {
	check_both("shell", fixtures::groups_by_state);
}

#[test]
fn session() {
	check_both("session", fixtures::claude_code_edits_and_plan);
}

#[test]
fn permission_request() {
	check_both("permission-request", fixtures::claude_code_permission_request);
}

#[test]
fn sidebar_hidden() {
	check_both("sidebar-hidden", fixtures::sidebar_hidden);
}

#[test]
fn settings() {
	check_both("settings", fixtures::settings_window);
}

#[test]
fn settings_appearance() {
	check_both("settings-appearance", fixtures::settings_appearance);
}

#[test]
fn settings_plugin() {
	check_both("settings-plugin", || fixtures::settings_plugin("pi"));
}

#[test]
fn new_session_models() {
	check_both("new-session-models", fixtures::new_session_agent_to_sign_in);
}

#[test]
fn new_session_effort() {
	check_both("new-session-effort", fixtures::new_session_top_effort);
}
