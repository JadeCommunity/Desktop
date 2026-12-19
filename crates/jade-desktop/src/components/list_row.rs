use rune::Color;
use rune::Current;
use rune::El;
use rune::IconSource;
use rune::Tx;
use rune::col;
use rune::icon;
use rune::text;
use rune_kit::ControlSize;

use crate::icons::generated::REICON_CHEVRON_RIGHT;
use crate::theme::Dark;
use crate::theme::Theme;
use crate::theme::dark;

/// Gives the row its press handler.
type Bind = Box<dyn FnOnce(rune_kit::ListRow) -> rune_kit::ListRow>;

/// A row of a list in a panel, such as a page of the settings or a plugin: a mark, a title with a line under it, quiet
/// words at the end, and a chevron when the row opens a page.
///
/// The row of what shows now, such as the open page, steps up from its surface, as the open session does in the
/// sidebar. A screen reader hears the title, then the line under it and the words at the end.
pub struct ListRow {
	key: String,
	title: String,
	description: Option<String>,
	warning: bool,
	mark: Option<IconSource>,
	note: Option<String>,
	opens: bool,
	current: bool,
	press: Option<Bind>,
}

impl ListRow {
	/// A row keyed `key` and titled `title`, which is also what a screen reader calls it.
	#[must_use]
	pub fn new(key: impl Into<String>, title: impl Into<String>) -> Self {
		return Self {
			key: key.into(),
			title: title.into(),
			description: None,
			warning: false,
			mark: None,
			note: None,
			opens: false,
			current: false,
			press: None,
		};
	}

	/// The mark before the title, such as the mark of an agent. `None` leaves the title at the start.
	#[must_use]
	pub fn mark(mut self, mark: Option<IconSource>) -> Self {
		self.mark = mark;

		return self;
	}

	/// A line under the title, such as the state of an agent.
	#[must_use]
	pub fn description(mut self, description: impl Into<String>) -> Self {
		self.description = Some(description.into());

		return self;
	}

	/// Draws the line under the title in the warning colour, for a state that the person has to act on, such as an
	/// agent that needs a sign-in.
	#[must_use]
	pub const fn warning(mut self, warning: bool) -> Self {
		self.warning = warning;

		return self;
	}

	/// Quiet words at the end of the row, such as the version of a plugin.
	#[must_use]
	pub fn note(mut self, note: impl Into<String>) -> Self {
		self.note = Some(note.into());

		return self;
	}

	/// Ends the row with a chevron, for a row that opens a page.
	#[must_use]
	pub const fn opens_a_page(mut self) -> Self {
		self.opens = true;

		return self;
	}

	/// Whether the row stands for the page that shows now.
	#[must_use]
	pub const fn current(mut self, current: bool) -> Self {
		self.current = current;

		return self;
	}

	/// Called when the person presses the row.
	#[must_use]
	pub fn on_press<S, Press>(mut self, press: Press) -> Self
	where
		S: 'static,
		Press: Fn(&mut S, &mut Tx) + 'static,
	{
		self.press = Some(Box::new(move |row: rune_kit::ListRow| return row.on_press(press)));

		return self;
	}

	#[must_use]
	pub fn build(self) -> El {
		let Dark { theme, kit } = dark();
		let colors = &theme.colors;
		let typography = &theme.typography;

		// rune-kit draws its line under the title in one colour, so the row draws both lines, and gives a screen reader
		// the line as its description below.
		let (title_font, title_color) = (typography.body, colors.text_primary);
		let (description_font, description_color) = (typography.caption, description_color(theme, self.warning));

		let title = self.title.clone();
		let description = self.description.clone();

		let mut row = rune_kit::ListRow::new(self.title)
			.key(self.key)
			.control_size(ControlSize::Small)
			.title_with(move |_, _| {
				let description = description.map(|description| {
					return text(description)
						.key("description")
						.font(description_font)
						.color(description_color)
						.wrap()
						.w_full();
				});

				return col()
					.w_full()
					.child(text(title).key("title").font(title_font).color(title_color).truncate().w_full())
					.children(description);
			});

		if let Some(mark) = self.mark {
			row = row.leading(icon(mark, theme.sizes.row_icon).color(colors.text_primary));
		}

		if let Some(note) = &self.note {
			row = row.trailing_accessory(text(note).key("note").font(typography.caption).color(colors.text_tertiary));
		}

		if self.opens {
			row = row.trailing_accessory(icon(&REICON_CHEVRON_RIGHT, theme.sizes.row_icon).color(colors.text_tertiary));
		}

		if let Some(press) = self.press {
			row = press(row);
		}

		// rune-kit's small row has the padding of Jade's rows across, and the room of the sidebar's rows above and below.
		let mut row = row
			.build(kit)
			.px(theme.spacing.small)
			.py(theme.spacing.small)
			.radius(theme.radii.medium);

		let heard = [self.description, self.note].into_iter().flatten().collect::<Vec<_>>();

		if !heard.is_empty() {
			row = row.description(heard.join(", "));
		}

		if self.current {
			return row
				.current(Current::Page)
				.fill(colors.background_raised)
				.border(theme.sizes.divider, colors.border_subtle);
		}

		return row;
	}
}

/// The colour of the line under the title: the warning colour when it asks the person to act.
const fn description_color(theme: &Theme, warning: bool) -> Color {
	if warning {
		return theme.colors.warning.foreground;
	}

	return theme.colors.text_secondary;
}
