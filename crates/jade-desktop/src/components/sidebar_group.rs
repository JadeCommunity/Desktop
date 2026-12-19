use rune::El;
use rune::Icon;
use rune::Tx;
use rune::col;
use rune::icon;
use rune::row;
use rune::text;

use crate::icons::generated::REICON_CHEVRON_DOWN;
use crate::icons::generated::REICON_CHEVRON_RIGHT;
use crate::theme::Dark;
use crate::theme::dark;

/// Gives the header its press handler.
type Bind = Box<dyn FnOnce(El) -> El>;

/// A titled group of rows in the sidebar that folds: its title, how many rows it holds and a chevron, then the rows.
///
/// Jade draws it itself rather than with rune-kit's section, whose header has no room for the 24 points above and the
/// 8 below that D-0091 asks for. The rows sit 8 points apart, a step of the spacing scale more than the 4 that rune-kit
/// leaves, which the owner asked for (T-0091).
pub struct SidebarGroup {
	key: String,
	title: String,
	count: usize,
	folded: bool,
	toggle: Option<Bind>,
	rows: Vec<El>,
}

impl SidebarGroup {
	/// A group called `title` that holds `count` rows. `key` names it in the view.
	#[must_use]
	pub fn new(key: impl Into<String>, title: impl Into<String>, count: usize) -> Self {
		return Self { key: key.into(), title: title.into(), count, folded: false, toggle: None, rows: Vec::new() };
	}

	/// Whether the group hides its rows. Folded groups show only their header.
	#[must_use]
	pub const fn folded(mut self, folded: bool) -> Self {
		self.folded = folded;

		return self;
	}

	/// Called when the person presses the header.
	#[must_use]
	pub fn on_toggle<S, Toggle>(mut self, toggle: Toggle) -> Self
	where
		S: 'static,
		Toggle: Fn(&mut S, &mut Tx) + 'static,
	{
		self.toggle = Some(Box::new(move |header: El| return header.on_press(toggle)));

		return self;
	}

	/// The rows of the group, drawn when it is not folded.
	#[must_use]
	pub fn rows(mut self, rows: impl IntoIterator<Item = El>) -> Self {
		self.rows.extend(rows);

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let colors = &theme.colors;
		let spacing = &theme.spacing;

		// The header is a line of label text with half the space to its rows above and below it, so the text sits 24
		// points under the group above and 8 points over its own rows (D-0091).
		let mut header = row()
			.key("group-header")
			.label(self.title.as_str())
			.description(describe_count(self.count))
			.w_full()
			.h(theme.typography.caption.line_px() + spacing.small)
			.px(spacing.small)
			.gap(spacing.extra_small)
			.items_center()
			.radius(theme.radii.small)
			.child(
				text(self.title.as_str())
					.font(theme.typography.caption)
					.color(colors.text_tertiary)
					.truncate()
					.grow(1.0)
					.shrink()
					.a11y_hidden(),
			)
			.child(
				text(self.count.to_string())
					.key("count")
					.font(theme.typography.figures)
					.color(colors.text_tertiary)
					.a11y_hidden(),
			)
			.child(
				icon(chevron(self.folded), theme.sizes.spinner)
					.key("chevron")
					.color(colors.text_tertiary)
					.a11y_hidden(),
			);

		header = match self.toggle {
			// Pointer only, as rune-kit's sections do: in the list's focus group the arrow keys step through rows, and a
			// focusable header would fold its group as they passed.
			Some(toggle) => toggle(kit.interactive(header))
				.role("button")
				.expanded(!self.folded)
				.focusable(false),
			None => header.role("heading"),
		};

		let mut group = col()
			.key(self.key)
			.role("group")
			.label(self.title)
			.w_full()
			.pt(spacing.extra_large - spacing.extra_small)
			.gap(spacing.extra_small)
			.child(header);

		if !self.folded {
			group = group.child(col().key("rows").w_full().gap(spacing.small).children(self.rows));
		}

		return group;
	}
}

/// What a screen reader hears after the title of a group: `1 row`, `3 rows`.
fn describe_count(count: usize) -> String {
	if count == 1 {
		return "1 row".to_owned();
	}

	return format!("{count} rows");
}

/// The chevron of the header, which points at the rows when they show.
const fn chevron(folded: bool) -> &'static Icon {
	if folded {
		return &REICON_CHEVRON_RIGHT;
	}

	return &REICON_CHEVRON_DOWN;
}
