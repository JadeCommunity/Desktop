use rune::Icon;
use rune::text::set_icon_swap;
use rune_kit::glyphs;

use super::generated::REICON_ANGLES_LEFT;
use super::generated::REICON_ANGLES_RIGHT;
use super::generated::REICON_ARROW_RIGHT;
use super::generated::REICON_CALENDAR;
use super::generated::REICON_CARET_RIGHT_FILLED;
use super::generated::REICON_CHECK;
use super::generated::REICON_CHECK_CIRCLE;
use super::generated::REICON_CHEVRON_DOWN;
use super::generated::REICON_CHEVRON_LEFT;
use super::generated::REICON_CHEVRON_RIGHT;
use super::generated::REICON_CHEVRON_UP;
use super::generated::REICON_CLOCK;
use super::generated::REICON_CODE_FILE;
use super::generated::REICON_COPY;
use super::generated::REICON_EYE;
use super::generated::REICON_EYE_SLASH;
use super::generated::REICON_FILE;
use super::generated::REICON_FILE_TEXT;
use super::generated::REICON_FOLDER;
use super::generated::REICON_FOLDER_OPEN;
use super::generated::REICON_IMAGE;
use super::generated::REICON_INFO_CIRCLE;
use super::generated::REICON_KEYBOARD;
use super::generated::REICON_LOCK;
use super::generated::REICON_MAXIMIZE;
use super::generated::REICON_MIC;
use super::generated::REICON_MINUS;
use super::generated::REICON_PIPETTE;
use super::generated::REICON_PLUS;
use super::generated::REICON_SEARCH;
use super::generated::REICON_SPARKLE;
use super::generated::REICON_STAR;
use super::generated::REICON_STAR_FILLED;
use super::generated::REICON_TRIANGLE_WARNING;
use super::generated::REICON_X;
use super::generated::REICON_X_CIRCLE;

/// The glyphs of rune-kit that draw as Reicon icons, each with the icon that draws in its place.
///
/// An outline glyph maps to the Outline weight, and a glyph that marks what is on maps to the `-filled` one (D-0090).
pub static SWAPPED_GLYPHS: &[(&Icon, &Icon)] = &[
	(&glyphs::CHECK, &REICON_CHECK),
	(&glyphs::CHECK_SMALL, &REICON_CHECK),
	(&glyphs::CHEVRON_DOWN, &REICON_CHEVRON_DOWN),
	(&glyphs::CHEVRON_UP, &REICON_CHEVRON_UP),
	(&glyphs::CHEVRON_LEFT, &REICON_CHEVRON_LEFT),
	(&glyphs::CHEVRON_RIGHT, &REICON_CHEVRON_RIGHT),
	(&glyphs::CHEVRONS_LEFT, &REICON_ANGLES_LEFT),
	(&glyphs::CHEVRONS_RIGHT, &REICON_ANGLES_RIGHT),
	(&glyphs::CARET_RIGHT, &REICON_CARET_RIGHT_FILLED),
	(&glyphs::CLOSE, &REICON_X),
	(&glyphs::CIRCLE_X, &REICON_X_CIRCLE),
	(&glyphs::COPY, &REICON_COPY),
	(&glyphs::SEARCH, &REICON_SEARCH),
	(&glyphs::LOCK, &REICON_LOCK),
	(&glyphs::EYE, &REICON_EYE),
	(&glyphs::EYE_OFF, &REICON_EYE_SLASH),
	(&glyphs::DASH, &REICON_MINUS),
	(&glyphs::MINUS, &REICON_MINUS),
	(&glyphs::PLUS, &REICON_PLUS),
	(&glyphs::EYEDROPPER, &REICON_PIPETTE),
	(&glyphs::MIC, &REICON_MIC),
	(&glyphs::KEYBOARD, &REICON_KEYBOARD),
	(&glyphs::ARROW_RIGHT, &REICON_ARROW_RIGHT),
	(&glyphs::SPARKLE, &REICON_SPARKLE),
	(&glyphs::STAR, &REICON_STAR),
	(&glyphs::STAR_FILLED, &REICON_STAR_FILLED),
	(&glyphs::CLOCK, &REICON_CLOCK),
	(&glyphs::CALENDAR, &REICON_CALENDAR),
	(&glyphs::FIT, &REICON_MAXIMIZE),
	(&glyphs::INFO, &REICON_INFO_CIRCLE),
	(&glyphs::WARNING, &REICON_TRIANGLE_WARNING),
	(&glyphs::CIRCLE_CHECK, &REICON_CHECK_CIRCLE),
	(&glyphs::FOLDER, &REICON_FOLDER),
	(&glyphs::FOLDER_OPEN, &REICON_FOLDER_OPEN),
	(&glyphs::FILE, &REICON_FILE),
	(&glyphs::FILE_CODE, &REICON_CODE_FILE),
	(&glyphs::FILE_TEXT, &REICON_FILE_TEXT),
	(&glyphs::FILE_IMAGE, &REICON_IMAGE),
];

/// The glyphs of rune-kit that keep their own drawing, each with the reason.
pub static KEPT_GLYPHS: &[(&Icon, &str)] = &[
	(&glyphs::TRIANGLE_DOWN, "Reicon has no solid triangle that points down."),
	(&glyphs::TRIANGLE_RIGHT, "Its partner, the triangle that points down, stays."),
	(&glyphs::CURSOR_TEXT, "Reicon has no text cursor."),
	(&glyphs::RESIZE_GRIP, "Reicon has no resize grip."),
];

/// What draws in place of `icon`: the Reicon equivalent of a glyph of rune-kit, and nothing for every other icon.
pub(super) fn equivalent(icon: &Icon) -> Option<&'static Icon> {
	return SWAPPED_GLYPHS
		.iter()
		.find(|(glyph, _)| glyph.name == icon.name)
		.map(|(_, reicon)| return *reicon);
}

/// Draws the Reicon equivalent in place of each glyph of rune-kit, in every window. Call it before the first frame.
pub fn install() {
	set_icon_swap(Some(equivalent));
}
