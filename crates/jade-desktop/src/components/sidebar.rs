use rune::El;
use rune::row;
use rune_kit::shell;

use crate::theme::Dark;
use crate::theme::dark;

/// The content of the sidebar: a first row beside the traffic lights, a header that stays at the top, a list that
/// scrolls, and a footer at the bottom.
///
/// The list is one Tab stop, and the arrow keys move through its rows, as rune-kit's sidebar does.
pub struct Sidebar {
	label: String,
	first_row: Option<El>,
	header: Vec<El>,
	items: Vec<El>,
	footer: Vec<El>,
}

impl Sidebar {
	/// A sidebar whose list a screen reader calls `label`.
	#[must_use]
	pub fn new(label: impl Into<String>) -> Self {
		return Self {
			label: label.into(),
			first_row: None,
			header: Vec::new(),
			items: Vec::new(),
			footer: Vec::new(),
		};
	}

	/// The row under the strip at the top of the window, which shares the line of the traffic lights. It spans the whole
	/// width of the sidebar and drags the window, except where it holds a control.
	#[must_use]
	pub fn first_row(mut self, element: El) -> Self {
		self.first_row = Some(element);

		return self;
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

		// The header insets its elements from the edges of the sidebar, and the first row reaches back over that inset,
		// so that the whole band drags the window.
		if let Some(first_row) = self.first_row {
			sidebar = sidebar.header(
				row()
					.key("sidebar-first-row")
					.self_stretch()
					.mx(-spacing.small)
					.px(spacing.small)
					.window_drag()
					.child(first_row),
			);
		}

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
