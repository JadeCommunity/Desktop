use rune::El;
use rune_kit::shell;
use rune_kit::shell::PaneState;

use crate::theme::Dark;
use crate::theme::dark;

/// The key of the sidebar's slot, which takes the sidebar's width.
const SIDEBAR_KEY: &str = "sidebar-region";

/// The key of the main panel.
const MAIN_KEY: &str = "main";

/// What the top row of the main panel holds: elements at its start, such as the title of the open session, and at
/// its end.
#[derive(Default)]
pub struct TopRow {
	pub leading: Vec<El>,
	pub trailing: Vec<El>,
}

/// The layout of the window (D-0100): the sidebar, and beside it the main area as a panel inset from the window.
///
/// The sidebar sits flush on the window's darkest surface. The panel has rounded corners, and its top row and the
/// strip above it drag the window.
///
/// The sidebar's width and whether it shows live in a `PaneState` of the application's state, which the edge of the
/// sidebar writes to.
pub struct SplitView {
	split: shell::SplitView,
	top_row: TopRow,
}

impl SplitView {
	/// A window whose main panel shows `main`.
	#[must_use]
	pub fn new(main: El) -> Self {
		return Self { split: shell::SplitView::new(main), top_row: TopRow::default() };
	}

	/// The sidebar, drawn as `state` says. `access` finds that state in the application's state.
	#[must_use]
	pub fn sidebar<S, Access>(mut self, state: &PaneState, access: Access, content: El) -> Self
	where
		S: 'static,
		Access: for<'state> Fn(&'state mut S) -> &'state mut PaneState + 'static,
	{
		self.split = self.split.sidebar(state, access, content);

		return self;
	}

	/// What the top row of the main panel holds.
	#[must_use]
	pub fn top_row(mut self, top_row: TopRow) -> Self {
		self.top_row = top_row;

		return self;
	}

	/// Where the window's traffic lights end, in points from its left edge, as `Cx::titlebar_inset` reports it. The top
	/// row clears them while the sidebar hides.
	#[must_use]
	pub fn titlebar_inset(mut self, points: f32) -> Self {
		self.split = self.split.titlebar_inset(points);

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let mut toolbar = shell::Toolbar::new();

		for element in self.top_row.leading {
			toolbar = toolbar.leading(element);
		}

		for element in self.top_row.trailing {
			toolbar = toolbar.trailing(element);
		}

		// The sidebar draws its own first row, beside the traffic lights, so the split leaves out its band and its
		// button that hides the sidebar.
		return self
			.split
			.toolbar(toolbar)
			.toolbar_in_panel()
			.frame_inset(theme.sizes.frame_inset)
			.titlebar(false)
			.hide_sidebar_toggle()
			.background(Some(theme.colors.background_sidebar))
			.pane_keys(SIDEBAR_KEY, MAIN_KEY, "")
			.build(kit);
	}
}
