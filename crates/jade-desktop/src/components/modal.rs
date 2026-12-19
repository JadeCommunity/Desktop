use rune::El;
use rune::ScrollSpec;
use rune::Tx;
use rune::col;
use rune::el;
use rune::row;
use rune::text;
use rune_kit::Dialog;

use super::IconButton;
use crate::icons::generated::REICON_X;
use crate::theme::Theme;

/// Gives the window its handler for closing.
type Close = Box<dyn FnOnce(Dialog) -> Dialog>;

/// Builds the close button in the theme of the window.
type CloseButton = Box<dyn FnOnce(&Theme) -> El>;

/// A window over the shell in two columns, such as the settings (D-0107).
///
/// The left column has its title and the entries of its pages. The right one has the open page, with a title row, the
/// close button and a body that scrolls. It repeats the frame of the window (D-0100): the left column on the surface
/// of the sidebar, and the page a panel inset from it. Its size stays the same from one page to the next. The close
/// button, Escape and a press on the dimmed backdrop close it.
pub struct Modal {
	key: String,
	title: String,
	open: bool,
	entries: Vec<El>,
	header: Vec<El>,
	body: Vec<El>,
	close: Option<(CloseButton, Close)>,
}

impl Modal {
	/// A window keyed `key` and titled `title`, which a screen reader also calls it.
	#[must_use]
	pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
		return Self {
			key: key.into(),
			title: title.into(),
			open: false,
			entries: Vec::new(),
			header: Vec::new(),
			body: Vec::new(),
			close: None,
		};
	}

	#[must_use]
	pub const fn open(mut self, open: bool) -> Self {
		self.open = open;

		return self;
	}

	/// The entries of the left column under the title, in order from the top, one for each page.
	#[must_use]
	pub fn entries(mut self, entries: impl IntoIterator<Item = El>) -> Self {
		self.entries.extend(entries);

		return self;
	}

	/// The start of the title row of the page, such as its title. The close button ends the row.
	#[must_use]
	pub fn header(mut self, header: impl IntoIterator<Item = El>) -> Self {
		self.header.extend(header);

		return self;
	}

	/// The body of the page, in order from the top.
	#[must_use]
	pub fn children(mut self, body: impl IntoIterator<Item = El>) -> Self {
		self.body.extend(body);

		return self;
	}

	/// Called when the person closes the window.
	#[must_use]
	pub fn on_close<S, Dismiss>(mut self, close: Dismiss) -> Self
	where
		S: 'static,
		Dismiss: Fn(&mut S, &mut Tx) + Clone + 'static,
	{
		let press = close.clone();
		let button: CloseButton = Box::new(move |theme| {
			return IconButton::quiet(&REICON_X, "Close").on_press(press).build(theme).key("close");
		});

		self.close = Some((button, Box::new(move |dialog: Dialog| return dialog.on_close_tx(close))));

		return self;
	}

	/// Puts the window in `layer` while it is open.
	pub fn build(self, theme: &Theme, layer: &mut Vec<El>) {
		let kit = theme.kit();
		let colors = &theme.colors;
		let sizes = &theme.sizes;
		let spacing = &theme.spacing;
		let (close_button, close) = self.close.unzip();
		let close_button = close_button.map(|button| return button(theme));

		// The title sits in a row as tall as the title row of the page beside it, so the two read as one line.
		let title = row()
			.key("title")
			.w_full()
			.h(sizes.header_height)
			.px(spacing.small)
			.items_center()
			.child(
				text(self.title.as_str())
					.font(theme.typography.title)
					.color(colors.text_primary)
					.truncate()
					.role("heading"),
			);

		let navigation = col()
			.key("navigation")
			.w(sizes.modal_navigation_width - sizes.frame_inset)
			.pr(spacing.small)
			.child(title)
			.child(
				col()
					.key("entries")
					.role("list")
					.label(self.title.as_str())
					.w_full()
					.gap(spacing.extra_small)
					.children(self.entries),
			);

		let header = row()
			.key("page-header")
			.w_full()
			.h(sizes.header_height)
			.px(spacing.large)
			.gap(spacing.small)
			.items_center()
			.border_sides([0.0, 0.0, sizes.divider, 0.0], colors.border_subtle)
			.children(self.header)
			.child(el().grow(1.0))
			.children(close_button);

		let body = col()
			.key("page-body")
			.w_full()
			.grow(1.0)
			.shrink()
			.min_h(0.0)
			.scroll(ScrollSpec { stick_bottom: false })
			.child(
				col()
					.w_full()
					.padding(spacing.large)
					.gap(spacing.extra_large)
					.children(self.body),
			);

		let page = col()
			.key("page")
			.grow(1.0)
			.shrink()
			.min_w(0.0)
			.fill(colors.background_window)
			.radius(theme.radii.small)
			.border(sizes.divider, colors.border_subtle)
			.clip_rounded(theme.radii.small)
			.child(header)
			.child(body);

		// The window's own surface is rune-kit's, with the corners of every dialog, so the frame takes the same corners.
		let frame = row()
			.key("frame")
			.w_full()
			.grow(1.0)
			.items_stretch()
			.padding(sizes.frame_inset)
			.fill(colors.background_sidebar)
			.radius(theme.radii.medium)
			.clip_rounded(theme.radii.medium)
			.child(navigation)
			.child(page);

		let mut dialog = Dialog::new(self.key, self.title)
			.header(false)
			.width(sizes.modal_width)
			.height(sizes.modal_height)
			.open(self.open)
			.child(frame);

		if let Some(close) = close {
			dialog = close(dialog);
		}

		dialog.build(kit, layer);
	}
}
