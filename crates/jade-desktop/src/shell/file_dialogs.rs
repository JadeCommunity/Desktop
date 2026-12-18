use std::env;

/// Who answers the file dialogs that the window asks Rune for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FileDialogs {
	/// The operating system shows its panel, and the person answers it.
	#[default]
	System,

	/// `rune inspect` answers them. While a debug build listens on an inspect socket, Rune shows no panel and keeps each
	/// dialog until a `file-dialog` event of the socket answers it.
	Inspect,
}

impl FileDialogs {
	/// Who answers the dialogs of this process: `rune inspect` when `RUNE_INSPECT_SOCKET` names a socket for Rune to
	/// listen on.
	#[must_use]
	pub fn from_environment() -> Self {
		// Rune reads the variable only in a build with its development tooling, which a debug build of Jade gets from
		// Rune's default devtools feature. A release build ignores it and shows the panel of the system.
		if cfg!(debug_assertions) && env::var_os("RUNE_INSPECT_SOCKET").is_some_and(|socket| !socket.is_empty()) {
			return Self::Inspect;
		}

		return Self::System;
	}
}
