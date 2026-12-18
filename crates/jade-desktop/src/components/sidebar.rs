use rune::El;
use rune_kit::shell;

use crate::theme::Dark;
use crate::theme::dark;

/// The content of the sidebar: a header that stays at the top, a list that scrolls, and a footer at the bottom.
///
/// The header starts at the top edge of the window, so that its first element can share the band of the traffic
/// lights.
///
/// The list is one Tab stop, and the arrow keys move through its rows, as rune-kit's sidebar does.
pub struct Sidebar {
	label: String,
	header: Vec<El>,
	items: Vec<El>,
	footer: Vec<El>,
}

impl Sidebar {
	/// A sidebar whose list a screen reader calls `label`.
	#[must_use]
	pub fn new(label: impl Into<String>) -> Self {
		return Self { label: label.into(), header: Vec::new(), items: Vec::new(), footer: Vec::new() };
	}

	/// An element above the list, such as the name of the profile or the search field.
	#[must_use]
	pub fn header(mut self, element: El) -> Self {
		self.header.push(element);

		return self;
	}

	/// An element of the list, such as a group of rows.
	#[must_use]
	pub fn item(mut self, element: El) -> Self {
		self.items.push(element);

		return self;
	}

	/// An element below the list, such as the state of the connection.
	#[must_use]
	pub fn footer(mut self, element: El) -> Self {
		self.footer.push(element);

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let spacing = &theme.spacing;

		let mut sidebar = shell::Sidebar::new()
			.label(self.label)
			.inset(spacing.small)
			.header_gap(spacing.medium)
			.header_padding(0.0, 0.0);

		for element in self.header {
			sidebar = sidebar.header(element);
		}

		for element in self.items {
			sidebar = sidebar.child(element);
		}

		for element in self.footer {
			sidebar = sidebar.footer(element);
		}

		return sidebar.build(kit);
	}
}
