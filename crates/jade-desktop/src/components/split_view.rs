use rune::El;
use rune::col;
use rune::el;
use rune::row;
use rune_kit::shell;
use rune_kit::shell::PaneMotion;
use rune_kit::shell::PaneState;

use crate::theme::Dark;
use crate::theme::Theme;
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

/// Puts the sidebar into rune-kit's split view once the split view exists.
type AttachSidebar = Box<dyn FnOnce(shell::SplitView) -> shell::SplitView>;

/// The layout of the window (D-0100): the sidebar, and beside it the main area as a panel inset from the window.
///
/// The sidebar sits flush on the window's darkest surface. The panel has rounded corners, and its top row and the
/// strip above it drag the window, and zoom it on a double press.
///
/// The sidebar's width and whether it shows live in a `PaneState` of the application's state, which the edge of the
/// sidebar writes to.
pub struct SplitView {
	main: El,
	sidebar: Option<(PaneState, AttachSidebar)>,
	top_row: TopRow,
	titlebar_inset: f32,
}

impl SplitView {
	/// A window whose main panel shows `main`.
	#[must_use]
	pub fn new(main: El) -> Self {
		return Self { main, sidebar: None, top_row: TopRow::default(), titlebar_inset: 0.0 };
	}

	/// The sidebar, drawn as `state` says. `access` finds that state in the application's state.
	#[must_use]
	pub fn sidebar<S, Access>(mut self, state: &PaneState, access: Access, content: El) -> Self
	where
		S: 'static,
		Access: for<'state> Fn(&'state mut S) -> &'state mut PaneState + 'static,
	{
		let state = *state;
		let attach: AttachSidebar = Box::new(move |split| return split.sidebar(&state, access, content));
		self.sidebar = Some((state, attach));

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
	pub const fn titlebar_inset(mut self, points: f32) -> Self {
		self.titlebar_inset = points;

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let sizes = &theme.sizes;
		let spacing = &theme.spacing;
		let background = theme.colors.background_sidebar;
		let sidebar = self.sidebar.as_ref().map(|(state, _)| return *state);
		let sidebar_open = sidebar.is_some_and(|state| return state.is_open());

		// rune-kit's toolbar is 48 points high, with no way to make it lower, so Jade draws the top row itself, 36 points
		// high, on the line of the traffic lights (D-0109). It moves on the spring of the sidebar, as rune-kit's toolbar
		// does.
		let spring = PaneMotion::new().spring_for(kit, sidebar.map_or(0.0, |state| return state.width()));

		let top_row = row()
			.key("toolbar")
			.role("toolbar")
			.w_full()
			.h(sizes.top_row_height)
			.pl(leading_padding(sidebar_open, self.titlebar_inset, theme))
			.pr(spacing.medium)
			.gap(spacing.small)
			.items_center()
			.window_drag()
			.motion(spring)
			.child(
				row()
					.key("leading")
					.gap(spacing.extra_small)
					.items_center()
					.shrink()
					.min_w(0.0)
					.children(self.top_row.leading),
			)
			.child(el().key("spacer").grow(1.0).a11y_hidden())
			.child(
				row()
					.key("trailing")
					.gap(spacing.extra_small)
					.items_center()
					.children(self.top_row.trailing),
			);

		let panel = col()
			.key("panel")
			.w_full()
			.grow(1.0)
			.min_h(0.0)
			.child(top_row)
			.child(self.main.grow(1.0).min_h(0.0));

		let mut split = shell::SplitView::new(panel);

		if let Some((_, attach)) = self.sidebar {
			split = attach(split);
		}

		// The sidebar draws its own first row, beside the traffic lights, and the panel its own top row, so the split
		// leaves out its band, its toolbar and its button that hides the sidebar. Without a toolbar it draws no strip
		// above the panel either, so the strip comes first here, across the whole window.
		let split = split
			.frame_inset(sizes.frame_inset)
			.titlebar(false)
			.hide_sidebar_toggle()
			.background(Some(background))
			.pane_keys(SIDEBAR_KEY, MAIN_KEY, "")
			.build(kit);

		return col()
			.key("window")
			.w_full()
			.h_full()
			.fill(background)
			.child(el().key("titlebar-strip").w_full().h(sizes.frame_inset).window_drag())
			.child(split.shrink().min_h(0.0));
	}
}

/// Where the content of the top row starts. While the sidebar hides, the row starts past the traffic lights, which end
/// `titlebar_inset` points from the window's left edge.
fn leading_padding(sidebar_open: bool, titlebar_inset: f32, theme: &Theme) -> f32 {
	let spacing = &theme.spacing;

	if sidebar_open {
		return spacing.medium;
	}

	return (titlebar_inset + spacing.small - theme.sizes.frame_inset).max(spacing.medium);
}
