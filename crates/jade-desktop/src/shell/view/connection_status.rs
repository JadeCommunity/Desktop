use rune::Color;
use rune::El;
use rune::el;
use rune::row;
use rune::text;

use crate::shell::ConnectionState;
use crate::theme::Theme;

/// The words of the interface for the state of the connection, and the colour of its mark. Nothing while the
/// application is connected, which is the state it spends its time in.
const fn shown(connection: &ConnectionState, theme: &Theme) -> Option<(&'static str, Color)> {
	let colors = &theme.colors;

	return match connection {
		ConnectionState::Connected => None,
		ConnectionState::Connecting => Some(("Connecting", colors.warning.foreground)),
		ConnectionState::Reconnecting => Some(("Reconnecting", colors.warning.foreground)),
		ConnectionState::VersionNotSupported { .. } => Some(("Version not supported", colors.danger.foreground)),
		ConnectionState::HostDidNotStart { .. } => Some(("Host did not start", colors.danger.foreground)),
	};
}

/// A coloured mark and one line that says that the application does not reach the host, or nothing while it is
/// connected. It takes the width left in the row it sits in.
pub fn connection_status(connection: &ConnectionState, theme: &Theme) -> Option<El> {
	let (label, color) = shown(connection, theme)?;

	let mark = el()
		.size(theme.sizes.status_mark, theme.sizes.status_mark)
		.radius(theme.radii.extra_large)
		.fill(color);

	let status = row()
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

	return Some(status);
}
