//! What the window keeps between launches, apart from what the host keeps: the sidebar's width and whether it shows,
//! the model used last, which a new session starts on (D-0101), and the appearance (D-0108). The file sits in the
//! operating system's folder for application settings, one per profile (D-0046).

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;

use jade_protocol::location::xdg_directory;
use serde::Deserialize;
use serde::Serialize;

use super::ModelPick;
use super::ShellState;
use crate::components::PaneState;
use crate::theme::Appearance;
use crate::theme::Sizes;

/// The client preferences of one profile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
	/// The width of the sidebar in points. It stays while the sidebar hides.
	pub sidebar_width: f32,

	pub sidebar_open: bool,

	/// The model that the person used last: the one of the latest session that this window started, or that the person
	/// changed in an open session. A new session starts on it while its agent can start one.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub model: Option<ModelPick>,

	/// The mode and the themes that the person picked. A file from before them reads as the appearance of a first
	/// launch.
	pub appearance: Appearance,
}

impl Default for Preferences {
	/// The sidebar of a first launch: open, at the width of D-0091, no model used yet, and the system's appearance.
	fn default() -> Self {
		return Self {
			sidebar_width: Sizes::standard().sidebar_width,
			sidebar_open: true,
			model: None,
			appearance: Appearance::default(),
		};
	}
}

impl Preferences {
	/// What `sidebar` shows now, `model` and `appearance`.
	#[must_use]
	pub fn of(sidebar: &PaneState, model: Option<&ModelPick>, appearance: &Appearance) -> Self {
		return Self {
			sidebar_width: sidebar.width(),
			sidebar_open: sidebar.is_open(),
			model: model.cloned(),
			appearance: appearance.clone(),
		};
	}

	/// The sidebar that these preferences describe, with its width brought within the limits that a drag of its edge
	/// has. A double press on the edge returns it to the width of D-0091.
	#[must_use]
	pub fn sidebar(&self) -> PaneState {
		let sizes = Sizes::standard();
		let sidebar = PaneState::new(sizes.sidebar_width)
			.range(sizes.sidebar_minimum_width, sizes.sidebar_maximum_width)
			.with_width(self.sidebar_width);

		if self.sidebar_open {
			return sidebar;
		}

		return sidebar.collapsed();
	}

	/// Whether these preferences are what `sidebar` shows, `model` and `appearance`. It compares without copying the
	/// model or the appearance, as the window asks on every frame.
	fn describe(&self, sidebar: &PaneState, model: Option<&ModelPick>, appearance: &Appearance) -> bool {
		return self.sidebar_width.to_bits() == sidebar.width().to_bits()
			&& self.sidebar_open == sidebar.is_open()
			&& self.model.as_ref() == model
			&& self.appearance == *appearance;
	}
}

/// The file that keeps the preferences of a profile, and what it holds.
#[derive(Debug, Default)]
pub struct PreferenceFile {
	/// Where the file is. Tests and stories have none, and keep nothing.
	path: Option<PathBuf>,

	saved: Preferences,
}

impl PreferenceFile {
	/// Reads the file at `path`, and returns it with the preferences it holds. A missing file gives the preferences of
	/// a first launch. So does a file that does not read, which one line on standard error reports, and which the next
	/// change replaces.
	#[must_use]
	pub fn open(path: PathBuf) -> (Self, Preferences) {
		let preferences = match fs::read(&path) {
			Ok(contents) => serde_json::from_slice(&contents).unwrap_or_else(|error| {
				report(&path, "does not read, so the window starts as on a first launch", &error);

				return Preferences::default();
			}),
			Err(error) if error.kind() == io::ErrorKind::NotFound => Preferences::default(),
			Err(error) => {
				report(&path, "cannot be read, so the window starts as on a first launch", &error);

				Preferences::default()
			}
		};

		return (Self { path: Some(path), saved: preferences.clone() }, preferences);
	}

	/// Writes what `sidebar` shows, `model` and `appearance` when they differ from what the file holds. The contents go
	/// to a temporary file first, which then takes the place of the file, so that a crash leaves the old file or the new
	/// one and never a part of either. A write that fails is reported on standard error, and the next change tries
	/// again.
	pub fn keep(&mut self, sidebar: &PaneState, model: Option<&ModelPick>, appearance: &Appearance) {
		if self.saved.describe(sidebar, model, appearance) {
			return;
		}

		self.saved = Preferences::of(sidebar, model, appearance);

		let Some(path) = &self.path else {
			return;
		};

		if let Err(error) = write(path, &self.saved) {
			report(path, "cannot be written", &error);
		}
	}
}

/// The path of the preference file of `profile`, from the environment of this process. `None` when the home folder is
/// unknown, or when the name of the profile cannot be a file name.
#[must_use]
pub fn preference_path(profile: &str) -> Option<PathBuf> {
	return preference_path_in(env::var_os("HOME"), env::var_os("XDG_CONFIG_HOME"), profile);
}

/// The path of the preference file of `profile` for this home folder and `XDG_CONFIG_HOME` (D-0046).
///
/// It is `~/Library/Application Support/Jade/profiles/<profile>.json` on macOS, and
/// `$XDG_CONFIG_HOME/jade/desktop/profiles/<profile>.json` elsewhere, with `~/.config` in place of an unusable
/// `XDG_CONFIG_HOME`.
#[must_use]
pub fn preference_path_in(home: Option<OsString>, configuration: Option<OsString>, profile: &str) -> Option<PathBuf> {
	if profile.is_empty() || profile.starts_with('.') || profile.contains(['/', '\\']) {
		return None;
	}

	let folder = settings_folder(home, configuration)?;

	return Some(folder.join("profiles").join(format!("{profile}.json")));
}

/// Jade's folder in the operating system's folder for application settings.
fn settings_folder(home: Option<OsString>, configuration: Option<OsString>) -> Option<PathBuf> {
	if cfg!(target_os = "macos") {
		return home
			.map(PathBuf::from)
			.filter(|home| home.is_absolute())
			.map(|home| home.join("Library/Application Support/Jade"));
	}

	return xdg_directory(configuration, home, ".config").map(|jade| return jade.join("desktop"));
}

fn write(path: &Path, preferences: &Preferences) -> io::Result<()> {
	if let Some(folder) = path.parent() {
		fs::create_dir_all(folder)?;
	}

	let contents = serde_json::to_vec_pretty(preferences).map_err(io::Error::other)?;
	let temporary = path.with_extension("json.partial");

	fs::write(&temporary, contents)?;

	return fs::rename(&temporary, path);
}

fn report(path: &Path, problem: &str, error: &dyn std::error::Error) {
	// Nothing is left to report a failed write to standard error to.
	let _ = writeln!(io::stderr().lock(), "jade-desktop: {} {problem}: {error}", path.display());
}

impl ShellState {
	/// Takes the preferences that `file` held at launch: the sidebar, the model that a new session starts on, and the
	/// appearance.
	pub fn restore_preferences(&mut self, file: PreferenceFile, preferences: Preferences) {
		self.sidebar = preferences.sidebar();
		self.model_used_last = preferences.model;
		self.appearance = preferences.appearance;
		self.preferences = file;
	}
}
