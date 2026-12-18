//! Starting a session: the scenario "New session" up to the open session, without a host. The intents that the view
//! sends are read from the outbox.

use std::path::PathBuf;

use jade_protocol::AgentState;
use jade_protocol::ProjectIdentifier;
use jade_protocol::Session;
use jade_protocol::SessionIdentifier;
use rune::FileDialogKind;
use rune::Runtime;
use tokio::sync::mpsc;

use super::runtime_with;
use super::tree;
use crate::shell::FileDialogs;
use crate::shell::Intent;
use crate::shell::MainView;
use crate::shell::NewSessionPhase;
use crate::shell::Outbox;
use crate::shell::Refusal;
use crate::shell::Reply;
use crate::shell::ShellState;
use crate::shell::fixtures;

/// The window on `state`, and what it sends to the controller.
fn window(state: ShellState) -> (Runtime<ShellState>, mpsc::UnboundedReceiver<Intent>) {
	let (outbox, intents) = Outbox::channel();

	return (runtime_with(ShellState { outbox, ..state }), intents);
}

fn press(runtime: &mut Runtime<ShellState>, key: &str) {
	runtime.click(key);
	runtime.frame(0.0);
}

fn sent(intents: &mut mpsc::UnboundedReceiver<Intent>) -> Vec<Intent> {
	let mut sent = Vec::new();

	while let Ok(intent) = intents.try_recv() {
		sent.push(intent);
	}

	return sent;
}

fn phase(runtime: &Runtime<ShellState>) -> Option<&NewSessionPhase> {
	return match &runtime.state.main {
		MainView::NewSession(new) => Some(&new.phase),
		MainView::Empty | MainView::Session(_) => None,
	};
}

/// The row fixture, with Pi waiting for a sign-in.
fn with_pi_not_signed_in() -> ShellState {
	let mut state = fixtures::row();

	state.agents[1].state = AgentState::SignInRequired;
	state.agents[1].hint = Some("Run pi and sign in".to_owned());

	return state;
}

#[test]
fn session_new_button_shows_the_projects_and_the_agents() {
	let (mut runtime, _) = window(fixtures::row());

	press(&mut runtime, "new-session");

	let tree = tree(&runtime);

	assert!(matches!(runtime.state.main, MainView::NewSession(_)));
	assert!(tree.contains("Start session"));
	assert!(tree.contains("/Users/person/Developer/monodrive"));
	assert!(tree.contains("Claude Code") && tree.contains("Pi"));
}

#[test]
fn session_agent_that_is_not_signed_in_shows_its_hint_and_cannot_be_picked() {
	let (mut runtime, _) = window(with_pi_not_signed_in());

	press(&mut runtime, "new-session");
	assert!(tree(&runtime).contains("Run pi and sign in"));

	press(&mut runtime, "new-session/agent/pi");

	let MainView::NewSession(new) = &runtime.state.main else {
		panic!("the view that starts a session closed");
	};

	assert_eq!(new.agent(&runtime.state.agents).map(|agent| agent.name.as_str()), Some("Claude Code"));
}

#[test]
fn session_start_sends_the_project_and_the_agent_that_the_view_shows() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/agent/pi");
	press(&mut runtime, "new-session/start");

	assert_eq!(
		sent(&mut intents),
		[Intent::Create { project: ProjectIdentifier::new(fixtures::PROJECT), agent: fixtures::pi().identifier }]
	);

	assert_eq!(phase(&runtime), Some(&NewSessionPhase::Creating));
	assert!(tree(&runtime).contains("Starting"));

	press(&mut runtime, "new-session/start");
	assert!(sent(&mut intents).is_empty(), "a second press started a second session");
}

#[test]
fn session_created_by_the_host_opens_and_shows_in_the_sidebar() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/start");
	sent(&mut intents);

	let created = Session { title: None, ..fixtures::session("created", "") };

	runtime.update(move |state, _| state.receive(Reply::Created(Ok(created))));
	runtime.frame(0.0);

	assert_eq!(runtime.state.open_session().map(|open| open.identifier.as_str()), Some("created"));
	assert_eq!(sent(&mut intents), [Intent::Open(SessionIdentifier::new("created"))]);
	assert!(runtime.find("session/created").is_some(), "the new session has no row");
	assert!(runtime.find("session/loading").is_some());
}

#[test]
fn session_refused_by_the_host_says_why_and_can_start_again() {
	let (mut runtime, mut intents) = window(fixtures::row());

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/start");
	sent(&mut intents);

	let refusal = Refusal::new("The folder /Users/person/Developer/monodrive no longer exists");

	runtime.update(move |state, _| state.receive(Reply::Created(Err(refusal))));
	runtime.frame(0.0);

	assert!(tree(&runtime).contains("The folder /Users/person/Developer/monodrive no longer exists"));

	press(&mut runtime, "new-session/start");
	assert_eq!(sent(&mut intents).len(), 1);
}

#[test]
fn session_cannot_start_without_an_agent_that_is_installed() {
	let mut state = fixtures::row();

	for agent in &mut state.agents {
		agent.state = AgentState::Missing;
	}

	let (mut runtime, mut intents) = window(state);

	press(&mut runtime, "new-session");
	press(&mut runtime, "new-session/start");

	assert_eq!(sent(&mut intents), Vec::<Intent>::new());
	assert_eq!(phase(&runtime), Some(&NewSessionPhase::Picking));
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
