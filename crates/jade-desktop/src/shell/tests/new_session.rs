//! Starting a session: the scenarios "New session" and "Start with a model" up to the open session, without a host.
//! The intents that the view sends are read from the outbox.

use std::fs;
use std::path::Path;
use std::path::PathBuf;

use jade_protocol::AgentIdentifier;
use jade_protocol::AgentState;
use jade_protocol::ModelChoice;
use jade_protocol::ProjectIdentifier;
use jade_protocol::Session;
use jade_protocol::SessionIdentifier;
use rune::FileDialogKind;
use rune::Key;
use rune::KeyEvent;
use rune::Mods;
use rune::Runtime;
use tempfile::TempDir;
use tokio::sync::mpsc;

use super::bottom;
use super::element;
use super::rect;
use super::runtime_with;
use super::same;
use super::tree;
use crate::shell::Delivery;
use crate::shell::FileDialogs;
use crate::shell::Intent;
use crate::shell::MainView;
use crate::shell::ModelPick;
use crate::shell::NewSession;
use crate::shell::NewSessionPhase;
use crate::shell::Outbox;
use crate::shell::PreferenceFile;
use crate::shell::Preferences;
use crate::shell::Refusal;
use crate::shell::Reply;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// The value of Pi's Claude Opus 5.5 in the recorded listing.
const PI_OPUS: &str = "example/anthropic/claude-opus-5-5";

/// The window on `state`, and what it sends to the controller.
fn window(state: ShellState) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (outbox, intents) = Outbox::channel();

	return (runtime_with(ShellState { outbox, ..state }), intents);
}

fn press(runtime: &mut Runtime<ShellState>, key: &str) {
	runtime.click(key);
	runtime.frame(0.0);
}

/// Clicks the field of the composer and types `words`, as a person does.
fn type_in(runtime: &mut Runtime<ShellState>, words: &str) {
	runtime.click("composer/field");
	runtime.key(KeyEvent { key: Key::Text(words.to_owned()), mods: Mods::default() });
	runtime.frame(0.0);
}

fn sent(intents: &mut mpsc::UnboundedReceiver<Intent>) -> Vec<Intent> {
	let mut sent = Vec::new();

	while let Ok(intent) = intents.try_recv() {
		sent.push(intent);
	}

	return sent;
}

fn new_session(runtime: &Runtime<ShellState>) -> &NewSession {
	let MainView::NewSession(new) = &runtime.state.main else {
		panic!("the view that starts a session is not open");
	};

	return new;
}

fn phase(runtime: &Runtime<ShellState>) -> Option<&NewSessionPhase> {
	return match &runtime.state.main {
		MainView::NewSession(new) => Some(&new.phase),
		MainView::Empty | MainView::Session(_) => None,
	};
}

/// The model that the view would start the session on, as a pick.
fn starting(runtime: &Runtime<ShellState>) -> Option<ModelPick> {
	return new_session(runtime)
		.model(&runtime.state.agents)
		.map(|starting| return starting.pick());
}

fn pick(agent: &str, model: Option<&str>, effort: Option<&str>) -> ModelPick {
	return ModelPick {
		agent: AgentIdentifier::new(agent),
		model: model.map(str::to_owned),
		effort: effort.map(str::to_owned),
	};
}

/// Opens the list of models and picks the model of `agent` whose value is `model`.
fn pick_model(runtime: &mut Runtime<ShellState>, agent: &str, model: &str) {
	press(runtime, "new-session/model-trigger");
	press(runtime, &["new-session/agent/", agent, "/model/", model].concat());
}

fn key(runtime: &mut Runtime<ShellState>, key: Key) {
	runtime.key(KeyEvent { key, mods: Mods::default() });
	runtime.frame(0.0);
}

/// Opens the effort slider, presses the dot of `stop`, and closes the slider with Escape. The first stop leaves the
/// effort to the agent, and the others are the model's efforts in order.
fn pick_effort(runtime: &mut Runtime<ShellState>, stop: usize) {
	press(runtime, "new-session/effort-trigger");

	let dot = ["new-session/effort-stop-", &stop.to_string()].concat();

	if runtime.find(&dot).is_some() {
		press(runtime, &dot);
	}

	key(runtime, Key::Escape);
}

/// The name that the effort slider shows.
fn effort_name(runtime: &Runtime<ShellState>) -> String {
	let starting = new_session(runtime).model(&runtime.state.agents).expect("a model is picked");

	return starting
		.effort
		.map_or_else(|| return starting.default_effort_name(), |effort| return effort.name.clone());
}

/// The text of the element keyed `key`.
fn text_of(runtime: &Runtime<ShellState>, key: &str) -> Option<String> {
	return element(runtime, key)?.text;
}

/// A temporary folder, and the path of a preference file in it, which holds `model` as the model used last when there
/// is one.
fn preference_file(model: Option<&ModelPick>) -> (TempDir, PathBuf) {
	let folder = tempfile::tempdir().expect("a temporary folder is created");
	let path = folder.path().join("Personal.json");

	if let Some(model) = model {
		let preferences = Preferences { model: Some(model.clone()), ..Preferences::default() };

		fs::write(&path, serde_json::to_vec(&preferences).expect("the preferences are written"))
			.expect("the preference file is written");
	}

	return (folder, path);
}

/// The window of `state` on the preference file at `path`, which it reads as a launch does.
fn launch(mut state: ShellState, path: &Path) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (file, preferences) = PreferenceFile::open(path.to_path_buf());

	state.restore_preferences(file, preferences);

	return window(state);
}

/// The model used last that the preference file at `path` holds.
fn saved_model(path: &Path) -> Option<ModelPick> {
	return PreferenceFile::open(path.to_path_buf()).1.model;
}

/// The row fixture, with Pi waiting for a sign-in.
fn with_pi_not_signed_in() -> ShellState {
	let mut state = fixtures::row();

	state.agents[1].state = AgentState::SignInRequired;
	state.agents[1].hint = Some("Run pi and sign in".to_owned());

	return state;
}

#[test]
fn new_session_asks_for_the_project_only_and_offers_the_models_of_every_agent_grouped_by_agent() {
	let (mut runtime, _) = window(fixtures::row());

	press(&mut runtime, "new-session");

	assert!(tree(&runtime).contains("/Users/person/Developer/monodrive"));
	assert!(runtime.find("new-session/agents").is_none(), "the view still asks for an agent");
	assert!(runtime.find("new-session/start").is_none(), "the view still has a button apart from the composer");

	press(&mut runtime, "new-session/model-trigger");

	let claude_code = rect(&runtime, "new-session/agent/claude-code");
	let opus = rect(&runtime, "new-session/agent/claude-code/model/opus");
	let pi = rect(&runtime, "new-session/agent/pi");
	let pi_opus = rect(&runtime, &["new-session/agent/pi/model/", PI_OPUS].concat());

	assert!(claude_code[1] < opus[1] && opus[1] < pi[1] && pi[1] < pi_opus[1], "the models are not under their agent");
	assert!(tree(&runtime).contains("Best for everyday, complex tasks"), "the models have no description");
}

#[test]
fn new_session_starts_on_the_first_model_of_the_first_agent_that_can_start_a_session() {
	let (mut runtime, _) = window(with_pi_not_signed_in());

	press(&mut runtime, "new-session");

	assert_eq!(starting(&runtime), Some(pick("claude-code", Some("default"), None)));
	assert!(tree(&runtime).contains("Default (recommended)"));
}

#[test]
fn new_session_agent_that_is_not_signed_in_shows_its_state_and_hint_and_cannot_be_picked() {
	let (mut runtime, _) = window(with_pi_not_signed_in());

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/model-trigger");

	let tree = tree(&runtime);

	assert!(tree.contains("Needs a sign-in") && tree.contains("Run pi and sign in"));
	assert!(runtime.find(&["new-session/agent/pi/model/", PI_OPUS].concat()).is_none());

	press(&mut runtime, "new-session/agent/pi/unavailable");

	assert_eq!(starting(&runtime).map(|pick| pick.agent), Some(AgentIdentifier::new("claude-code")));
}

#[test]
fn new_session_effort_follows_the_model_and_falls_back_to_the_agents_own() {
	let (mut runtime, _) = window(fixtures::row());

	press(&mut runtime, "new-session");
	pick_model(&mut runtime, "claude-code", "opus");
	pick_effort(&mut runtime, 3);

	assert_eq!(starting(&runtime), Some(pick("claude-code", Some("opus"), Some("high"))));

	pick_model(&mut runtime, "pi", PI_OPUS);

	assert_eq!(starting(&runtime), Some(pick("pi", Some(PI_OPUS), Some("high"))), "the effort did not stay");

	pick_effort(&mut runtime, 2);

	assert_eq!(effort_name(&runtime), "Minimal");

	pick_model(&mut runtime, "claude-code", "sonnet");

	assert_eq!(starting(&runtime), Some(pick("claude-code", Some("sonnet"), None)), "Claude Code has no minimal");
	assert!(tree(&runtime).contains("Default"));

	pick_effort(&mut runtime, 1);
	pick_effort(&mut runtime, 0);

	assert_eq!(starting(&runtime), Some(pick("claude-code", Some("sonnet"), None)));
}

#[test]
fn new_session_effort_slider_opens_on_default_and_moves_a_stop_with_each_arrow_until_escape_closes_it() {
	let (mut runtime, _) = window(fixtures::row());

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/effort-trigger");

	// The popover comes in.
	runtime.frame(2.0);

	let track = rect(&runtime, "new-session/effort-track");
	let handle = rect(&runtime, "new-session/effort-handle");

	assert_eq!(effort_name(&runtime), "Default · Medium");
	assert!(handle[0] < track[0] + track[2] / 6.0, "the handle is not on the first stop");

	key(&mut runtime, Key::Right);
	key(&mut runtime, Key::Right);
	assert_eq!(effort_name(&runtime), "Medium");

	key(&mut runtime, Key::Left);
	assert_eq!(effort_name(&runtime), "Low");
	assert!(runtime.find("new-session/effort-track").is_some(), "the slider closed on an arrow");

	key(&mut runtime, Key::Escape);
	assert!(runtime.find("new-session/effort-track").is_none(), "Escape did not close the slider");
	assert_eq!(starting(&runtime), Some(pick("claude-code", Some("default"), Some("low"))));
}

/// The scenario "Pi's own default". Pi was set to the high thinking level by default when its listing was recorded.
#[test]
fn new_session_effort_slider_names_the_level_that_the_agent_gives_by_default_and_still_sends_no_effort() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	pick_model(&mut runtime, "pi", PI_OPUS);
	press(&mut runtime, "new-session/effort-trigger");

	// The popover comes in.
	runtime.frame(2.0);

	assert_eq!(text_of(&runtime, "new-session/effort-name").as_deref(), Some("Default · High"));

	key(&mut runtime, Key::Escape);
	type_in(&mut runtime, "Reply with ok");
	press(&mut runtime, "composer/send");

	let model = ModelChoice { model: PI_OPUS.to_owned(), effort: None };

	assert_eq!(
		sent(&mut intents),
		[Intent::Create {
			project: ProjectIdentifier::new(fixtures::PROJECT),
			agent: fixtures::pi().identifier,
			model: Some(model),
		}]
	);
}

#[test]
fn new_session_effort_slider_names_only_default_when_the_agent_does_not_say_which() {
	let mut state = fixtures::row();

	for model in &mut state.agents[1].models {
		model.default_effort = None;
	}

	let (mut runtime, _) = window(state);

	press(&mut runtime, "new-session");
	pick_model(&mut runtime, "pi", PI_OPUS);
	press(&mut runtime, "new-session/effort-trigger");
	runtime.frame(2.0);

	assert_eq!(text_of(&runtime, "new-session/effort-name").as_deref(), Some("Default"));
}

#[test]
fn new_session_effort_slider_names_its_last_stop_as_the_model_does() {
	let (mut runtime, _) = window(fixtures::row());

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/effort-trigger");
	press(&mut runtime, "new-session/effort-stop-5");

	// The handle glides to its stop.
	runtime.frame(2.0);

	let track = rect(&runtime, "new-session/effort-track");
	let handle = rect(&runtime, "new-session/effort-handle");

	assert_eq!(effort_name(&runtime), "Max");
	assert!(handle[0] > track[0] + track[2] * 5.0 / 6.0 - handle[2], "the handle is not on the last stop");
	assert!(runtime.find("new-session/effort-stop-5").is_none(), "the last stop shows a dot under the handle");
}

/// The scenario "Start with a model", up to the intents: one create on the model, then one prompt.
#[test]
fn new_session_send_starts_the_session_on_the_picked_model_and_then_sends_the_prompt() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	pick_model(&mut runtime, "pi", PI_OPUS);
	pick_effort(&mut runtime, 3);
	type_in(&mut runtime, "Reply with ok");
	press(&mut runtime, "composer/send");

	let model = ModelChoice { model: PI_OPUS.to_owned(), effort: Some("low".to_owned()) };

	assert_eq!(
		sent(&mut intents),
		[Intent::Create {
			project: ProjectIdentifier::new(fixtures::PROJECT),
			agent: fixtures::pi().identifier,
			model: Some(model),
		}]
	);

	assert!(matches!(phase(&runtime), Some(NewSessionPhase::Creating { .. })));

	press(&mut runtime, "composer/send");
	assert!(sent(&mut intents).is_empty(), "a second press started a second session");

	let created = Session { title: None, agent: fixtures::pi().identifier, ..fixtures::session("created", "") };

	runtime.update(move |state, _| state.receive(Reply::Created(Ok(created))));
	runtime.frame(0.0);

	let session = SessionIdentifier::new("created");

	assert_eq!(
		sent(&mut intents),
		[Intent::Open(session.clone()), Intent::Prompt { session: session.clone(), text: "Reply with ok".to_owned() }]
	);

	let composer = runtime
		.state
		.composers
		.get(&session)
		.expect("the session has the composer of the prompt");

	assert_eq!(composer.draft.text, "Reply with ok");
	assert_eq!(composer.delivery, Delivery::Sending);
}

#[test]
fn new_session_agent_whose_models_have_not_come_offers_its_default_model() {
	let mut state = fixtures::row();

	state.agents[1].models.clear();

	let (mut runtime, mut intents) = window(state);

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/model-trigger");
	press(&mut runtime, "new-session/agent/pi/default");

	assert!(runtime.find("new-session/effort-trigger").is_none(), "the default model offers efforts");

	type_in(&mut runtime, "Reply with ok");
	press(&mut runtime, "composer/send");

	assert_eq!(
		sent(&mut intents),
		[Intent::Create {
			project: ProjectIdentifier::new(fixtures::PROJECT),
			agent: fixtures::pi().identifier,
			model: None
		}]
	);
}

#[test]
fn new_session_composer_sits_where_the_composer_of_the_session_will_be() {
	let (mut runtime, _) = window(fixtures::row());

	press(&mut runtime, "new-session");

	let new = rect(&runtime, "composer");
	let open = rect(&runtime_with(fixtures::claude_code_edits_and_plan()), "composer");

	assert!(same(new[0], open[0]) && same(new[2], open[2]), "the composer is not as wide or not in line");
	assert!(same(bottom(new), bottom(open)), "the composer does not end where the session's does");
}

#[test]
fn new_session_created_by_the_host_opens_and_shows_in_the_sidebar() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	type_in(&mut runtime, "List the files");
	press(&mut runtime, "composer/send");
	sent(&mut intents);

	let created = Session { title: None, ..fixtures::session("created", "") };

	runtime.update(move |state, _| state.receive(Reply::Created(Ok(created))));
	runtime.frame(0.0);

	assert_eq!(runtime.state.open_session().map(|open| open.identifier.as_str()), Some("created"));
	assert!(runtime.find("session/created").is_some(), "the new session has no row");
	assert!(runtime.find("session/loading").is_some());
}

#[test]
fn new_session_refused_by_the_host_keeps_the_prompt_as_not_sent_and_can_be_sent_again() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	type_in(&mut runtime, "List the files");
	press(&mut runtime, "composer/send");
	sent(&mut intents);

	let refusal = Refusal::new("The agent no longer offers this model");

	runtime.update(move |state, _| state.receive(Reply::Created(Err(refusal))));
	runtime.frame(0.0);

	assert!(tree(&runtime).contains("Not sent: The agent no longer offers this model"));
	assert_eq!(new_session(&runtime).composer.draft.text, "List the files");

	press(&mut runtime, "composer/send");
	assert_eq!(sent(&mut intents).len(), 1);
}

#[test]
fn new_session_cannot_start_without_an_agent_that_is_installed_or_without_a_prompt() {
	let mut state = fixtures::row();

	for agent in &mut state.agents {
		agent.state = AgentState::Missing;
	}

	let (mut runtime, mut intents) = window(state);

	press(&mut runtime, "new-session");
	type_in(&mut runtime, "List the files");
	press(&mut runtime, "composer/send");

	assert!(tree(&runtime).contains("No agent ready"));
	assert_eq!(sent(&mut intents), Vec::<Intent>::new());
	assert_eq!(phase(&runtime), Some(&NewSessionPhase::Picking));

	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	press(&mut runtime, "composer/send");

	assert_eq!(sent(&mut intents), Vec::<Intent>::new(), "a session started without a prompt");
}

#[test]
fn session_add_a_folder_opens_the_dialog_and_adds_the_folder_it_picks() {
	let (mut runtime, mut intents) = window(fixtures::first_open());

	press(&mut runtime, "add-folder");

	assert!(matches!(runtime.file_dialog(), Some((FileDialogKind::Folder, _))));
	assert_eq!(phase(&runtime), Some(&NewSessionPhase::AddingFolder));
	assert!(
		runtime.find("new-session/folder-picker").is_none(),
		"the panel of the system shows, yet the view explains its absence"
	);

	runtime
		.resolve_file_dialog(Some(PathBuf::from("/Users/person/Developer/rune")))
		.expect("the dialog is open");

	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [Intent::AddProject { folder: "/Users/person/Developer/rune".to_owned() }]);

	runtime.update(|state, _| state.receive(Reply::ProjectAdded(Ok(fixtures::project("rune")))));
	runtime.frame(0.0);

	let MainView::NewSession(new) = &runtime.state.main else {
		panic!("the view that starts a session closed");
	};

	assert_eq!(new.project(&runtime.state.projects).map(|project| project.name.as_str()), Some("rune"));
	assert_eq!(new.phase, NewSessionPhase::Picking);
}

#[test]
fn session_folder_dialog_that_is_cancelled_adds_nothing() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/add-folder");

	runtime.resolve_file_dialog(None).expect("the dialog is open");
	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), Vec::<Intent>::new());
	assert_eq!(phase(&runtime), Some(&NewSessionPhase::Picking));

	press(&mut runtime, "new-session/add-folder");
	assert!(matches!(runtime.file_dialog(), Some((FileDialogKind::Folder, _))), "a second press opened no dialog");
}

/// The window listens on an inspect socket, as `desktop:run --input inspect=true` starts it: Rune shows no panel.
#[test]
fn session_add_a_folder_under_rune_inspect_says_why_no_panel_opens() {
	let (mut runtime, mut intents) =
		window(ShellState { file_dialogs: FileDialogs::Inspect, ..fixtures::first_open() });

	press(&mut runtime, "add-folder");

	assert!(matches!(runtime.file_dialog(), Some((FileDialogKind::Folder, _))), "rune inspect has no dialog to answer");
	assert!(runtime.find("new-session/folder-picker").is_some(), "the view does not say why no panel opens");
	assert!(tree(&runtime).contains("RUNE_INSPECT_SOCKET"));

	runtime
		.resolve_file_dialog(Some(PathBuf::from("/Users/person/Developer/rune")))
		.expect("the dialog is open");

	runtime.frame(0.0);

	assert_eq!(sent(&mut intents), [Intent::AddProject { folder: "/Users/person/Developer/rune".to_owned() }]);
}

#[test]
fn new_session_starts_on_the_model_used_last_that_the_preference_file_keeps() {
	let used = pick("pi", Some(PI_OPUS), Some("low"));
	let (_folder, path) = preference_file(Some(&used));
	let (mut runtime, _) = launch(fixtures::row(), &path);

	press(&mut runtime, "new-session");

	assert_eq!(starting(&runtime), Some(used));
	assert!(tree(&runtime).contains("Claude Opus 5.5"));
}

#[test]
fn new_session_starts_on_another_model_while_the_agent_used_last_cannot_start_a_session() {
	let (_folder, path) = preference_file(Some(&pick("pi", Some(PI_OPUS), Some("low"))));
	let (mut runtime, _) = launch(with_pi_not_signed_in(), &path);

	press(&mut runtime, "new-session");

	assert_eq!(starting(&runtime), Some(pick("claude-code", Some("default"), None)));
}

#[test]
fn new_session_keeps_the_model_of_the_session_it_started_as_the_model_used_last() {
	let (_folder, path) = preference_file(None);
	let (mut runtime, _) = launch(fixtures::row(), &path);

	press(&mut runtime, "new-session");
	pick_model(&mut runtime, "pi", PI_OPUS);
	pick_effort(&mut runtime, 3);
	type_in(&mut runtime, "Reply with ok");
	press(&mut runtime, "composer/send");

	assert_eq!(saved_model(&path), None, "the model was kept before the session started");

	let created = Session { title: None, agent: fixtures::pi().identifier, ..fixtures::session("created", "") };

	runtime.update(move |state, _| state.receive(Reply::Created(Ok(created))));
	runtime.frame(0.0);

	assert_eq!(saved_model(&path), Some(pick("pi", Some(PI_OPUS), Some("low"))));
}

#[test]
fn new_session_starts_on_the_model_that_the_person_picked_last_in_an_open_session() {
	let (_folder, path) = preference_file(None);
	let (mut runtime, _) = launch(fixtures::pi_configuration(), &path);

	press(&mut runtime, "option/model-trigger");
	runtime.click_by_role("option", "Claude Opus 5.5");
	runtime.frame(0.0);

	assert_eq!(saved_model(&path), Some(pick("pi", Some(PI_OPUS), Some("low"))));

	runtime.update(|state, _| state.start_new_session());
	runtime.frame(0.0);

	assert_eq!(starting(&runtime), Some(pick("pi", Some(PI_OPUS), Some("low"))));
}
