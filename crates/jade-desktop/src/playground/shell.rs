//! Stories that show the shell in each state of the scenarios of T-0016, and the rows of D-0091 (T-0055).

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
					state.start_turn(fixtures::IDLE_IDENTIFIER);
				})
				.trigger('e', "End the turn", |state, _| {
					state.end_turn(fixtures::IDLE_IDENTIFIER);
				}),
		)
		.story(story("Shell/Row", fixtures::row))
		.story(story("Shell/Row without lines or time", fixtures::quiet_row))
		.story(story("Shell/Long list", fixtures::long_list))
		.story(story("Shell/Search", fixtures::searching))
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
