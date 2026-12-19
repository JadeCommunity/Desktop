use jade_protocol::SessionState;
use rune::El;
use rune::Tx;

use crate::components::Button;
use crate::components::Confirmation;
use crate::components::IconButton;
use crate::components::Menu;
use crate::components::MenuEntry;
use crate::icons::generated::REICON_ARCHIVE;
use crate::icons::generated::REICON_MORE_H;
use crate::icons::generated::REICON_TRASH;
use crate::shell::OpenSession;
use crate::shell::SessionOverlay;
use crate::shell::ShellState;
use crate::theme::Theme;

/// The menu of the open session, in the top row of the main panel: settle it, or delete it after the person confirms
/// (D-0041, D-0069). A settled session offers only deleting.
pub fn session_menu(open: &OpenSession, state: Option<&SessionState>, theme: &Theme, layer: &mut Vec<El>) -> El {
	let trigger = IconButton::quiet(&REICON_MORE_H, "Session actions")
		.on_press(|state: &mut ShellState, _: &mut Tx| state.toggle_session_menu())
		.build(theme)
		.key("session/menu");

	let mut menu = Menu::new("session/actions", "Session actions", trigger)
		.open(open.overlay == SessionOverlay::Menu)
		.on_close(|state: &mut ShellState| state.close_overlay());

	if state != Some(&SessionState::Settled) {
		menu = menu.entry(
			MenuEntry::new("session/settle", "Settle", &REICON_ARCHIVE)
				.on_select(|state: &mut ShellState| state.settle_session()),
		);
	}

	menu = menu.entry(
		MenuEntry::new("session/delete", "Delete", &REICON_TRASH)
			.danger(true)
			.on_select(|state: &mut ShellState| state.ask_to_delete()),
	);

	let cancel = Button::secondary("Cancel")
		.on_press(|state: &mut ShellState, _: &mut Tx| state.close_overlay())
		.build(theme)
		.key("delete/cancel");

	let confirm = Button::danger("Delete")
		.on_press(|state: &mut ShellState, _: &mut Tx| state.confirm_delete())
		.build(theme)
		.key("delete/confirm");

	Confirmation::new(
		"session/delete-dialog",
		"Delete this session?",
		"Jade removes it from your sessions. When the agent keeps its own history of it, Jade settles the session instead.",
	)
	.open(open.overlay == SessionOverlay::ConfirmingDelete)
	.actions([cancel, confirm])
	.on_close(|state: &mut ShellState| state.close_overlay())
	.build(theme, layer);

	return menu.build(theme, layer);
}
