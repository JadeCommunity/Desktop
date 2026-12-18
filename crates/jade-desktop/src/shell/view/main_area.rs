use std::path::Path;

use jade_protocol::VersionRange;
use rune::Align;
use rune::El;
use rune::col;
use rune::text;

use super::new_session::new_session;
use super::session::session;
use super::session::top_row;
use crate::components::Button;
use crate::components::TopRow;
use crate::shell::ConnectionState;
use crate::shell::MainView;
use crate::shell::ShellState;
use crate::theme::Theme;

/// What fills the main panel: the session that is open, the view that starts one, or why it is empty, and what the
/// panel's top row shows for it.
///
/// While the host is away, a session or a new session that shows stays, and the sidebar says that the application
/// reconnects. A host that cannot serve this application hides them.
pub fn main_area(state: &ShellState, theme: &Theme, layer: &mut Vec<El>) -> (El, TopRow) {
	let main = col().key("main-area").w_full();
	let reachable = matches!(
		state.connection,
		ConnectionState::Connected | ConnectionState::Connecting | ConnectionState::Reconnecting
	);

	return match &state.main {
		MainView::NewSession(new) if reachable => (
			main.center()
				.padding(theme.spacing.extra_large)
				.child(new_session(state, new, theme)),
			TopRow::default(),
		),
		MainView::Session(open) if reachable => {
			let top_row = top_row(state, open, theme, layer);

			(main.child(session(state, open, theme, layer)), top_row)
		}
		MainView::Empty | MainView::NewSession(_) | MainView::Session(_) => (
			main.center()
				.padding(theme.spacing.extra_large)
				.child(empty_state(state, theme)),
			TopRow::default(),
		),
	};
}

fn empty_state(state: &ShellState, theme: &Theme) -> El {
	match &state.connection {
		ConnectionState::Connected => {}
		ConnectionState::Connecting => {
			return message(
				theme,
				"main/connecting",
				"Connecting to the host",
				Some("The application looks for the host on this computer and starts one when none answers."),
			);
		}
		ConnectionState::Reconnecting => {
			return message(
				theme,
				"main/reconnecting",
				"Reconnecting to the host",
				Some("No host answers. Your sessions show here again when a host does."),
			);
		}
		ConnectionState::VersionNotSupported { application, host } => {
			return version_not_supported(theme, *application, *host);
		}
		ConnectionState::HostDidNotStart { reason, log_file } => {
			return host_did_not_start(theme, reason, log_file.as_deref());
		}
	}

	if state.projects.is_empty() {
		let add_folder = Button::primary("Add a folder")
			.on_press(|state: &mut ShellState, transaction| state.add_folder(transaction))
			.build()
			.key("add-folder");

		return message(
			theme,
			"main/no-project",
			"No project yet",
			Some("Add a folder as a project to start a session in it."),
		)
		.child(add_folder);
	}

	let start = Button::primary("New session")
		.on_press(|state: &mut ShellState, _| state.start_new_session())
		.build()
		.key("main/new-session");

	return message(
		theme,
		"main/no-session-open",
		"No session open",
		Some("Pick a session in the sidebar, or start one."),
	)
	.child(start);
}

/// A range as the interface says it: `version 1`, or `versions 2 to 3`.
fn describe(range: VersionRange) -> String {
	if range.minimum == range.maximum {
		return format!("version {}", range.minimum.0);
	}

	return format!("versions {} to {}", range.minimum.0, range.maximum.0);
}

fn version_not_supported(theme: &Theme, application: VersionRange, host: VersionRange) -> El {
	let colors = &theme.colors;
	let line = |key: &str, words: String| {
		return text(words)
			.key(key)
			.wrap()
			.align(Align::Center)
			.font(theme.typography.body)
			.color(colors.text_secondary);
	};

	return message(theme, "main/version-not-supported", "Version not supported", None)
		.child(line(
			"main/application-versions",
			format!("The application supports protocol {}.", describe(application)),
		))
		.child(line("main/host-versions", format!("The host supports protocol {}.", describe(host))))
		.child(line("main/version-advice", "Update whichever is older.".to_owned()));
}

fn host_did_not_start(theme: &Theme, reason: &str, log_file: Option<&Path>) -> El {
	let colors = &theme.colors;
	let mut message = message(theme, "main/host-did-not-start", "The host did not start", Some(reason));

	if let Some(log_file) = log_file {
		message = message.child(
			text(format!("Log file: {}", log_file.display()))
				.key("main/log-file")
				.wrap()
				.align(Align::Center)
				.font(theme.typography.monospace)
				.color(colors.text_tertiary),
		);
	}

	return message;
}

pub fn message(theme: &Theme, key: &str, title: &str, description: Option<&str>) -> El {
	let colors = &theme.colors;
	let mut message = col()
		.key(key)
		.w_full()
		.max_w(theme.sizes.message_width)
		.gap(theme.spacing.medium)
		.items_center()
		.child(
			text(title)
				.align(Align::Center)
				.font(theme.typography.heading)
				.color(colors.text_primary),
		);

	if let Some(description) = description {
		message = message.child(
			text(description)
				.wrap()
				.align(Align::Center)
				.font(theme.typography.body)
				.color(colors.text_secondary),
		);
	}

	return message;
}
