use rune::Color;
use rune::El;
use rune::el;
use rune::row;
use rune::text;

use crate::shell::ConnectionState;
use crate::theme::Theme;

/// The words of the interface for the state of the connection.
const fn label(connection: &ConnectionState) -> &'static str {
	return match connection {
		ConnectionState::Connecting => "Connecting",
		ConnectionState::Connected => "Connected",
		ConnectionState::Reconnecting => "Reconnecting",
		ConnectionState::VersionNotSupported { .. } => "Version not supported",
		ConnectionState::HostDidNotStart { .. } => "Host did not start",
	};
}

const fn mark_color(connection: &ConnectionState, theme: &Theme) -> Color {
	let colors = &theme.colors;

	return match connection {
		ConnectionState::Connected => colors.success.foreground,
		ConnectionState::Connecting | ConnectionState::Reconnecting => colors.warning.foreground,
		ConnectionState::VersionNotSupported { .. } | ConnectionState::HostDidNotStart { .. } => {
			colors.danger.foreground
		}
	};
}

/// A coloured mark and one line that says whether the application reaches the host. It takes the width left in the row
/// it sits in.
pub fn connection_status(connection: &ConnectionState, theme: &Theme) -> El {
	let label = label(connection);

	let mark = el()
		.size(theme.sizes.status_mark, theme.sizes.status_mark)
		.radius(theme.radii.extra_large)
		.fill(mark_color(connection, theme));

	return row()
		.key("connection")
		.role("status")
		.label(label)
		.grow(1.0)
		.shrink()
		.px(theme.spacing.small)
		.py(theme.spacing.small)
		.gap(theme.spacing.small)
		.items_center()
		.child(mark.a11y_hidden())
		.child(
			text(label)
				.font(theme.typography.caption)
				.color(theme.colors.text_secondary)
				.a11y_hidden(),
		);
}
