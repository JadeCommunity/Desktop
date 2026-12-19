//! Stories that show the shell in each state of the scenarios of T-0016, and the rows of D-0091 (T-0055).

use jade_protocol::SessionState;
use rune::Playground;
use rune::Stage;
use rune::Story;

use crate::shell::ShellState;
use crate::shell::fixtures;
use crate::shell::view;

pub fn add(playground: Playground<()>) -> Playground<()> {
	return playground
		.story(story("Shell/First open", fixtures::first_open))
		.story(story("Shell/Groups by state", fixtures::groups_by_state))
		.story(
			story("Shell/A turn starts and ends", fixtures::idle_session)
				.trigger('s', "Start the turn", |state, _| {
					state.show_sessions(fixtures::idle_session_in(SessionState::Working));
				})
				.trigger('e', "End the turn", |state, _| {
					state.show_sessions(fixtures::idle_session_in(SessionState::Active));
				}),
		)
		.story(story("Shell/Row", fixtures::row))
		.story(story("Shell/Row without lines", fixtures::quiet_row))
		.story(story("Shell/Long list", fixtures::long_list))
		.story(story("Shell/Search", fixtures::searching))
		.story(story("Shell/New session", fixtures::new_session))
		.story(story("Shell/Settings", fixtures::settings_window))
		.story(story("Shell/Settings appearance", fixtures::settings_appearance))
		.story(story("Shell/Settings of a plugin", || fixtures::settings_plugin("pi")))
		.story(story("Shell/New session models", fixtures::new_session_models))
		.story(story("Shell/New session agent to sign in", fixtures::new_session_agent_to_sign_in))
		.story(story("Shell/New session default effort", fixtures::new_session_default_effort))
		.story(story("Shell/New session effort", fixtures::new_session_effort))
		.story(story("Shell/New session top effort", fixtures::new_session_top_effort))
		.story(story("Session/Claude Code edits and plan", fixtures::claude_code_edits_and_plan))
		.story(story("Session/Sidebar hidden", fixtures::sidebar_hidden))
		.story(story("Session/Pi edit and write", fixtures::pi_edit_and_write))
		.story(story("Session/Claude Code cancelled while running", fixtures::claude_code_cancelled_while_running))
		.story(story("Session/Running turn", fixtures::open_running_turn))
		.story(story("Session/Prompt not sent", fixtures::prompt_not_sent))
		.story(story("Session/Configuration options", fixtures::pi_configuration))
		.story(story("Session/Slash commands", fixtures::completing_a_command))
		.story(story("Session/Delete", fixtures::confirming_delete))
		.story(story("Session/Permission request", fixtures::claude_code_permission_request))
		.story(story("Session/Question with options", fixtures::pi_choice_question))
		.story(story("Session/Question yes or no", fixtures::pi_confirmation_question))
		.story(story("Session/Question with text", fixtures::pi_text_question))
		.story(story("Session/Question with several lines", fixtures::pi_editor_question))
		.story(story("Session/Claude Code question", fixtures::claude_code_question))
		.story(story("Session/Question with several answers", fixtures::claude_code_multiple_choice))
		.story(story("Session/Answered elsewhere", fixtures::answered_elsewhere))
		.story(story("Shell/Waiting for the person", fixtures::waiting_for_person))
		.story(story("Shell/Connecting", fixtures::connecting))
		.story(story("Shell/Reconnecting", fixtures::reconnecting))
		.story(story("Shell/Version not supported", fixtures::version_not_supported))
		.story(story("Shell/Host did not start", fixtures::host_did_not_start));
}

/// A story the size of a window, with the shell drawn from the fixture.
fn story(name: &'static str, fixture: fn() -> ShellState) -> Story<ShellState> {
	return Story::new(name, fixture, view).stage(Stage::Fill);
}
