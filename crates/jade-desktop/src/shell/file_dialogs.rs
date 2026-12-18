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
