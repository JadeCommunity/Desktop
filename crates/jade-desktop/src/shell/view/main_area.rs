use rune::El;
use rune::col;
use rune::text;
use rune_kit::Button;
use rune_kit::ButtonVariant;
use rune_kit::Kit;

use crate::shell::ConnectionState;
use crate::shell::ShellState;
use crate::theme::Theme;

/// What fills the window beside the sidebar. The session view and the composer come with T-0018,
/// so for now the main area only says why it is empty.
pub fn main_area(state: &ShellState, theme: &Theme, kit: &Kit) -> El {
	return col()
		.key("main")
		.grow(1.0)
		.h_full()
		.center()
		.padding(theme.spacing.extra_large)
		.child(empty_state(state, theme, kit));
}

fn empty_state(state: &ShellState, theme: &Theme, kit: &Kit) -> El {
	if state.connection == ConnectionState::HostNotReachable {
		return message(
			theme,
			"main/host-not-reachable",
			"Host not reachable",
			Some("No host answers. Your sessions show here again when a host does."),
		);
	}

	if state.projects.is_empty() {
		// The button does nothing yet: adding a project goes through the host, which a later task connects.
		let add_folder = Button::new("Add a folder")
			.variant(ButtonVariant::Submit)
			.build(kit)
			.key("add-folder");

		return message(
			theme,
			"main/no-project",
			"No project yet",
			Some("Add a folder as a project to start a session in it."),
		)
		.child(add_folder);
	}

	return message(theme, "main/no-session-open", "No session open", None);
}

fn message(theme: &Theme, key: &str, title: &str, description: Option<&str>) -> El {
	let colors = &theme.colors;
	let mut message = col()
		.key(key)
		.w_full()
		.max_w(theme.sizes.message_width)
		.gap(theme.spacing.medium)
		.items_center()
		.child(text(title).font(theme.typography.heading).color(colors.text_primary));

	if let Some(description) = description {
		message = message.child(
			text(description)
				.wrap()
				.font(theme.typography.body)
				.color(colors.text_secondary),
		);
	}

	return message;
}
