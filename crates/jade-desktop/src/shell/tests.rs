use rune::Env;
use rune::Runtime;

use super::ConnectionState;
use super::SessionGroup;
use super::ShellState;
use super::application;
use super::fixtures;

const SIZE: (f32, f32) = (1120.0, 760.0);

fn runtime_with(state: ShellState) -> Runtime<ShellState> {
	let mut runtime = application().with_state(state).headless_runtime(SIZE, Env::new(true, 1.0));

	runtime.frame(0.0);

	return runtime;
}

fn tree(runtime: &Runtime<ShellState>) -> String {
	return runtime.accessibility_json().to_string();
}

fn vertical(runtime: &Runtime<ShellState>, key: &str) -> f32 {
	return runtime.find(key).unwrap_or_else(|| panic!("{key} is not drawn")).1;
}

fn every_fixture() -> [(&'static str, ShellState); 8] {
	return [
		("first_open", fixtures::first_open()),
		("groups_by_state", fixtures::groups_by_state()),
		("row", fixtures::row()),
		("waiting_for_person", fixtures::waiting_for_person()),
		("connecting", fixtures::connecting()),
		("reconnecting", fixtures::reconnecting()),
		("version_not_supported", fixtures::version_not_supported()),
		("host_did_not_start", fixtures::host_did_not_start()),
	];
}

#[test]
fn shell_first_open_offers_to_add_a_folder_as_a_project() {
	let runtime = runtime_with(fixtures::first_open());
	let tree = tree(&runtime);

	assert!(tree.contains("No project yet"));
	assert!(tree.contains("Add a folder"));
	assert!(runtime.find("add-folder").is_some());
}

#[test]
fn shell_first_open_has_no_session_group() {
	let runtime = runtime_with(fixtures::first_open());

	for group in SessionGroup::ORDER {
		assert!(runtime.find(group.key()).is_none(), "{} is drawn", group.title());
	}
}

#[test]
fn shell_groups_sessions_by_state() {
	let state = fixtures::groups_by_state();

	assert_eq!(
		state
			.sessions_in(SessionGroup::Working)
			.map(|session| session.identifier.as_str())
			.collect::<Vec<_>>(),
		["running"]
	);

	assert_eq!(
		state
			.sessions_in(SessionGroup::Active)
			.map(|session| session.identifier.as_str())
			.collect::<Vec<_>>(),
		["idle"]
	);

	assert_eq!(
		state
			.sessions_in(SessionGroup::Settled)
			.map(|session| session.identifier.as_str())
			.collect::<Vec<_>>(),
		["settled"]
	);
}

#[test]
fn shell_lists_active_then_working_then_settled() {
	let runtime = runtime_with(fixtures::groups_by_state());

	assert!(vertical(&runtime, "group/active") < vertical(&runtime, "group/working"));
	assert!(vertical(&runtime, "group/working") < vertical(&runtime, "group/settled"));
	assert!(vertical(&runtime, "session/idle") < vertical(&runtime, "session/running"));
}

#[test]
fn shell_folds_the_settled_group_and_shows_its_count() {
	let runtime = runtime_with(fixtures::groups_by_state());

	assert!(runtime.state.is_folded(SessionGroup::Settled));
	assert!(runtime.find("session/settled").is_none());
	assert!(runtime.find("session/idle").is_some());
	assert!(runtime.find("session/running").is_some());
	assert!(tree(&runtime).contains("1 items"));
}

#[test]
fn shell_shows_the_sessions_of_a_group_that_is_opened() {
	let mut state = fixtures::groups_by_state();

	state.toggle_fold(SessionGroup::Settled);

	let runtime = runtime_with(state);

	assert!(runtime.find("session/settled").is_some());
}

#[test]
fn shell_folds_a_group_again_when_toggled_twice() {
	let mut state = fixtures::groups_by_state();

	state.toggle_fold(SessionGroup::Active);
	assert!(state.is_folded(SessionGroup::Active));

	state.toggle_fold(SessionGroup::Active);
	assert!(!state.is_folded(SessionGroup::Active));
}

#[test]
fn shell_moves_a_row_to_working_when_a_turn_starts_and_back_when_it_ends() {
	let mut runtime = runtime_with(fixtures::idle_session());

	assert!(runtime.find("group/active").is_some());
	assert!(runtime.find("group/working").is_none());

	runtime.update(|state, _| {
		assert!(state.start_turn(fixtures::IDLE_IDENTIFIER));
	});

	runtime.frame(0.0);

	assert!(runtime.find("group/active").is_none());
	assert!(runtime.find("group/working").is_some());
	assert!(runtime.find("session/idle").is_some());

	runtime.update(|state, _| {
		assert!(state.end_turn(fixtures::IDLE_IDENTIFIER));
	});

	runtime.frame(0.0);

	assert!(runtime.find("group/active").is_some());
	assert!(runtime.find("group/working").is_none());
}

#[test]
fn shell_ignores_a_turn_of_a_session_that_does_not_exist() {
	let mut state = fixtures::idle_session();

	assert!(!state.start_turn("missing"));
	assert!(!state.end_turn("missing"));
}

#[test]
fn shell_row_shows_the_title_the_project_the_host_and_the_agent() {
	let tree = tree(&runtime_with(fixtures::row()));

	for words in ["Review the Effect 4 upgrade", fixtures::PROJECT, fixtures::HOST, fixtures::AGENT] {
		assert!(tree.contains(words), "the row does not show {words}");
	}
}

#[test]
fn shell_row_that_waits_for_the_person_is_under_active_and_shows_the_mark() {
	let state = fixtures::waiting_for_person();

	assert_eq!(
		state
			.sessions_in(SessionGroup::Active)
			.map(|session| session.identifier.as_str())
			.collect::<Vec<_>>(),
		["waiting"]
	);

	let runtime = runtime_with(state);

	assert!(runtime.find("session/waiting/waiting").is_some());
	assert!(runtime.find("session/running/waiting").is_none());
	assert!(vertical(&runtime, "session/waiting") < vertical(&runtime, "session/running"));
}

#[test]
fn shell_opens_connecting_until_the_host_answers() {
	assert_eq!(ShellState::default().connection, ConnectionState::Connecting);
}

#[test]
fn shell_says_it_is_connecting() {
	let runtime = runtime_with(fixtures::connecting());

	assert!(runtime.find("main/connecting").is_some());
	assert!(tree(&runtime).contains("Connecting to the host"));
	assert!(runtime.find("add-folder").is_none());
}

#[test]
fn shell_says_it_is_connected_in_the_sidebar() {
	let runtime = runtime_with(fixtures::first_open());

	assert_eq!(runtime.state.connection, ConnectionState::Connected);
	assert!(runtime.find("connection").is_some());
	assert!(tree(&runtime).contains("Connected"));
	assert!(runtime.find("main/reconnecting").is_none());
}

#[test]
fn shell_says_it_is_reconnecting() {
	let runtime = runtime_with(fixtures::reconnecting());

	assert!(runtime.find("main/reconnecting").is_some());
	assert!(tree(&runtime).contains("Reconnecting to the host"));
	assert!(runtime.find("add-folder").is_none());
}

#[test]
fn shell_shows_both_ranges_when_the_version_is_not_supported() {
	let runtime = runtime_with(fixtures::version_not_supported());
	let tree = tree(&runtime);

	assert!(runtime.find("main/version-not-supported").is_some());
	assert!(tree.contains("The application supports protocol version 1."));
	assert!(tree.contains("The host supports protocol versions 2 to 3."));
}

#[test]
fn shell_shows_the_reason_and_the_log_file_when_the_host_did_not_start() {
	let runtime = runtime_with(fixtures::host_did_not_start());
	let tree = tree(&runtime);

	assert!(runtime.find("main/host-did-not-start").is_some());
	assert!(tree.contains("a host is already running"));
	assert!(tree.contains("Log file: /Users/person/.local/state/jade/logs/host.log"));
}

#[test]
fn shell_says_no_log_file_exists_when_the_host_has_no_state_directory() {
	let state = ShellState {
		connection: ConnectionState::HostDidNotStart { reason: "no state directory".to_owned(), log_file: None },
		..ShellState::default()
	};

	let runtime = runtime_with(state);

	assert!(tree(&runtime).contains("no state directory"));
	assert!(runtime.find("main/log-file").is_none());
}

#[test]
fn shell_names_the_state_of_the_connection_in_the_sidebar() {
	for (name, state) in every_fixture() {
		assert!(runtime_with(state).find("connection").is_some(), "{name} shows no state of the connection");
	}
}

#[test]
fn shell_does_not_use_the_words_thread_extension_or_machine() {
	for (name, state) in every_fixture() {
		let tree = tree(&runtime_with(state)).to_lowercase();

		for word in ["thread", "extension", "machine"] {
			assert!(!tree.contains(word), "{name} shows {word}");
		}
	}
}

#[test]
fn shell_views_use_no_colour_literal() {
	for (file, source) in view_sources() {
		for constructor in ["Color::", "srgb", "oklch", "hex(\"", "rgb("] {
			assert!(!source.contains(constructor), "{file} builds a colour with {constructor}");
		}
	}
}

#[test]
fn shell_views_use_no_size_literal() {
	for (file, source) in view_sources() {
		// Growing by a share of the free space is not a size.
		let source = source.replace(".grow(1.0)", "");
		let characters: Vec<char> = source.chars().collect();
		let has_literal = characters
			.windows(3)
			.any(|window| window[0].is_ascii_digit() && window[1] == '.' && window[2].is_ascii_digit());

		assert!(!has_literal, "{file} writes a number with a decimal point");
	}
}

fn view_sources() -> [(&'static str, &'static str); 5] {
	return [
		("view/mod.rs", include_str!("view/mod.rs")),
		("view/connection_status.rs", include_str!("view/connection_status.rs")),
		("view/sidebar.rs", include_str!("view/sidebar.rs")),
		("view/session_row.rs", include_str!("view/session_row.rs")),
		("view/main_area.rs", include_str!("view/main_area.rs")),
	];
}
