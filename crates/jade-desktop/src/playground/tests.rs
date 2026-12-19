use rune::Env;
use rune::Runtime;

use super::application;
use crate::icons::generated;
use crate::theme::BuiltInTheme;

const SIZE: (f32, f32) = (1120.0, 800.0);

const TOKEN_STORIES: [&str; 7] = [
	"Tokens/Backgrounds",
	"Tokens/Text",
	"Tokens/Borders",
	"Tokens/Accent and states",
	"Tokens/Radii",
	"Tokens/Spacing",
	"Tokens/Type",
];

const COMPONENT_STORIES: [&str; 13] = [
	"Controls/Buttons",
	"Controls/Button sizes",
	"Controls/Switch",
	"Controls/Checkbox",
	"Controls/Radio group",
	"Controls/Slider",
	"Controls/Segmented control",
	"Inputs/Text input",
	"Feedback/Callouts",
	"Feedback/Badges",
	"Feedback/Progress",
	"Containers/Card",
	"Shell/Sidebar",
];

const JADE_COMPONENT_STORIES: [&str; 4] =
	["Components/Side by side", "Components/List row", "Components/Form", "Components/Modal"];

const SHELL_STORIES: [&str; 32] = [
	"Shell/First open",
	"Shell/Groups by state",
	"Shell/A turn starts and ends",
	"Shell/Row",
	"Shell/Row without lines",
	"Shell/Long list",
	"Shell/Search",
	"Shell/New session",
	"Shell/Settings",
	"Shell/Settings appearance",
	"Shell/Settings of a plugin",
	"Session/Claude Code edits and plan",
	"Session/Pi edit and write",
	"Session/Claude Code cancelled while running",
	"Session/Running turn",
	"Session/Prompt not sent",
	"Session/Configuration options",
	"Session/Slash commands",
	"Session/Delete",
	"Session/Permission request",
	"Session/Question with options",
	"Session/Question yes or no",
	"Session/Question with text",
	"Session/Question with several lines",
	"Session/Claude Code question",
	"Session/Question with several answers",
	"Session/Answered elsewhere",
	"Shell/Waiting for the person",
	"Shell/Connecting",
	"Shell/Reconnecting",
	"Shell/Version not supported",
	"Shell/Host did not start",
];

const ICON_STORIES: [&str; 3] = ["Icons/Listed", "Icons/Controls with the swap", "Icons/Agent marks"];

fn runtime_on(story: &str) -> Runtime<()> {
	return runtime_on_stage(story, true);
}

/// The Playground open on `story`, on a dark stage or a light one.
fn runtime_on_stage(story: &str, dark: bool) -> Runtime<()> {
	let mut runtime = application().headless_runtime(SIZE, Env::new(dark, 1.0));

	runtime.update(|(), transaction| transaction.open_playground_at(story, None));
	runtime.frame(0.0);

	return runtime;
}

#[test]
fn playground_theme_stories_all_open_and_draw() {
	for story in TOKEN_STORIES.into_iter().chain(COMPONENT_STORIES).chain(JADE_COMPONENT_STORIES) {
		let runtime = runtime_on(story);

		assert!(runtime.playground_env().is_some(), "{story} did not open");
		assert!(!runtime.instances.is_empty(), "{story} drew nothing");
	}
}

#[test]
fn playground_shell_stories_all_open_and_draw() {
	for story in SHELL_STORIES {
		let runtime = runtime_on(story);

		assert!(runtime.playground_env().is_some(), "{story} did not open");
		assert!(!runtime.instances.is_empty(), "{story} drew nothing");
	}
}

#[test]
fn playground_icon_stories_all_open_and_draw() {
	for story in ICON_STORIES {
		let runtime = runtime_on(story);

		assert!(runtime.playground_env().is_some(), "{story} did not open");
		assert!(!runtime.instances.is_empty(), "{story} drew nothing");
	}
}

#[test]
fn playground_icon_stories_show_what_they_say() {
	let labels = [
		("Icons/Listed", "chevron-down"),
		("Icons/Controls with the swap", "check → check"),
		("Icons/Controls with the swap", "Reicon has no resize grip."),
		("Icons/Agent marks", "Claude Code"),
	];

	for (story, label) in labels {
		let tree = runtime_on(story).accessibility_json().to_string();

		assert!(tree.contains(label), "{story} does not show {label}");
	}
}

#[test]
fn playground_icon_story_lists_every_generated_icon() {
	let tree = runtime_on("Icons/Listed").accessibility_json().to_string();

	for icon in generated::ALL {
		let name = icon.name.split_once(':').map_or(icon.name, |(_, name)| name);

		assert!(tree.contains(name), "Icons/Listed does not show {}", icon.name);
	}
}

#[test]
fn playground_shell_stories_show_what_their_scenario_says() {
	let labels = [
		("Shell/First open", "Add a folder"),
		("Shell/Groups by state", "Settled"),
		("Shell/A turn starts and ends", "Review the Effect 4 upgrade"),
		("Shell/Row", "Claude Code"),
		("Shell/Row without lines", "Sketch the settings screen"),
		("Shell/Long list", "Sync the thumbnails in the background"),
		("Shell/Search", "Review the Effect 4 upgrade"),
		("Shell/New session", "Ask the agent"),
		("Shell/New session models", "Best for everyday, complex tasks"),
		("Shell/New session agent to sign in", "Run pi in a terminal and sign in"),
		("Shell/New session default effort", "Faster"),
		("Shell/New session effort", "Smarter"),
		("Shell/New session top effort", "Max"),
		("Shell/Settings", "Needs a sign-in · Run pi in a terminal and sign in"),
		("Shell/Settings appearance", "Follows the appearance of the system"),
		("Shell/Settings of a plugin", "Changes apply to sessions that start after them."),
		("Session/Claude Code edits and plan", "Done. Both tasks are recorded"),
		("Session/Sidebar hidden", "Show the sidebar"),
		("Session/Pi edit and write", "greeting.txt"),
		("Session/Claude Code cancelled while running", "Say the word hello and nothing else."),
		("Session/Running turn", "Print hi via echo"),
		("Session/Prompt not sent", "Not sent: The host restarted"),
		("Session/Configuration options", "Claude Sonnet 5.5"),
		("Session/Slash commands", "/compact"),
		("Session/Delete", "Delete this session?"),
		("Session/Permission request", "Run touch marker.txt"),
		("Session/Question with options", "Which colour?"),
		("Session/Question yes or no", "Keep going?"),
		("Session/Question with text", "type a name"),
		("Session/Question with several lines", "Second line"),
		("Session/Claude Code question", "Choose red as your preferred color."),
		("Session/Question with several answers", "Which color do you prefer?"),
		("Session/Answered elsewhere", "Phone answered: Allow"),
		("Shell/Waiting for the person", "Delete the build directory"),
		("Shell/Connecting", "Connecting to the host"),
		("Shell/Reconnecting", "Reconnecting to the host"),
		("Shell/Version not supported", "The host supports protocol versions 2 to 3."),
		("Shell/Host did not start", "Log file: /Users/person/.local/state/jade/logs/host.log"),
	];

	for (story, label) in labels {
		let tree = runtime_on(story).accessibility_json().to_string();

		assert!(tree.contains(label), "{story} does not show {label}");
	}
}

#[test]
fn playground_theme_token_stories_show_the_token_names() {
	let names = [
		("Tokens/Backgrounds", "background_raised"),
		("Tokens/Text", "text_tertiary"),
		("Tokens/Borders", "border_strong"),
		("Tokens/Accent and states", "danger"),
		("Tokens/Radii", "extra_large"),
		("Tokens/Spacing", "huge"),
		("Tokens/Type", "monospace"),
	];

	for (story, name) in names {
		let tree = runtime_on(story).accessibility_json().to_string();

		assert!(tree.contains(name), "{story} does not show {name}");
	}
}

#[test]
fn playground_theme_component_stories_show_their_components() {
	let labels = [
		("Controls/Buttons", "Submit"),
		("Controls/Switch", "Notify when a session waits"),
		("Controls/Radio group", "Summary"),
		("Controls/Slider", "Volume"),
		("Feedback/Callouts", "Danger"),
		("Feedback/Progress", "Build"),
		("Containers/Card", "Card title"),
		("Shell/Sidebar", "Settled"),
	];

	for (story, label) in labels {
		let tree = runtime_on(story).accessibility_json().to_string();

		assert!(tree.contains(label), "{story} does not show {label}");
	}
}

#[test]
fn playground_jade_components_story_shows_every_component() {
	let tree = runtime_on("Components/Side by side").accessibility_json().to_string();

	for label in [
		"Add a folder",
		"Delete",
		"Not installed",
		"New session",
		"Session actions",
		"Search",
		"Active",
		"Sessions",
		"Ask the agent",
		"Markdown",
		"Opus",
		"Effort",
	] {
		assert!(tree.contains(label), "Components/Side by side does not show {label}");
	}
}

#[test]
fn playground_list_row_story_shows_the_entries_and_the_plugins() {
	let tree = runtime_on("Components/List row").accessibility_json().to_string();

	for label in ["Plugins", "Appearance", "Claude Code", "Installed · 2.1.339", "Needs a sign-in", "Pi"] {
		assert!(tree.contains(label), "Components/List row does not show {label}");
	}
}

#[test]
fn playground_form_stories_show_every_field() {
	for story in ["Components/Form", "Components/Modal"] {
		let tree = runtime_on(story).accessibility_json().to_string();

		for label in
			["Program", "Reset", "Arguments", "Set in the configuration file", "Enter a whole number", "Verbose"]
		{
			assert!(tree.contains(label), "{story} does not show {label}");
		}
	}
}

#[test]
fn playground_modal_story_shows_its_title_and_line() {
	let tree = runtime_on("Components/Modal").accessibility_json().to_string();

	assert!(tree.contains("Settings"));
	assert!(tree.contains("Changes apply to sessions that start after them."));
}

#[test]
fn playground_theme_story_state_changes_when_the_switch_is_pressed() {
	let mut runtime = runtime_on("Controls/Switch");
	let before = runtime.playground_state::<bool>().copied();

	let (horizontal, vertical) = runtime.find("story/switch").expect("the story has a switch");
	runtime.pointer_down(horizontal, vertical);
	runtime.pointer_up(horizontal, vertical);
	runtime.frame(0.0);

	assert_ne!(runtime.playground_state::<bool>().copied(), before);
}

#[test]
fn playground_stories_draw_in_the_built_in_theme_of_the_stage() {
	for (dark, shown, hidden) in [
		(true, BuiltInTheme::JadeDark, BuiltInTheme::JadeLight),
		(false, BuiltInTheme::JadeLight, BuiltInTheme::JadeDark),
	] {
		let elements = runtime_on_stage("Tokens/Backgrounds", dark).elements();
		let filled = |theme: BuiltInTheme| {
			let window = theme.theme().colors.background_window;

			return elements.iter().any(|element| return element.fill == window);
		};

		assert!(filled(shown), "a stage that is dark when {dark} does not draw {}", shown.name());
		assert!(!filled(hidden), "a stage that is dark when {dark} draws {}", hidden.name());
	}
}

#[test]
fn playground_theme_stories_use_no_colour_literal() {
	for (file, source) in [
		("playground/mod.rs", include_str!("mod.rs")),
		("playground/context.rs", include_str!("context.rs")),
		("playground/tokens.rs", include_str!("tokens.rs")),
		("playground/components.rs", include_str!("components.rs")),
		("playground/jade_components.rs", include_str!("jade_components.rs")),
		("playground/shell.rs", include_str!("shell.rs")),
		("playground/icons.rs", include_str!("icons.rs")),
	] {
		for constructor in ["Color::", "srgb", "oklch", "hex(\"", "rgb("] {
			assert!(!source.contains(constructor), "{file} builds a colour with {constructor}");
		}
	}
}
