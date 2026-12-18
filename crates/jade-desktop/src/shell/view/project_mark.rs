use rune::El;
use rune::el;
use rune::text;

use crate::theme::Theme;

/// A small square in the project's colour, with the first letter of its name (D-0091). The rows of the sidebar and the
/// top row of an open session show it.
pub fn project_mark(project: &str, theme: &Theme) -> El {
	let letter: String = project.chars().take(1).flat_map(char::to_uppercase).collect();
	let side = theme.sizes.row_mark;

	return el()
		.size(side, side)
		.radius(theme.radii.extra_small)
		.fill(theme.colors.project_mark(project))
		.center()
		.child(text(letter).font(theme.typography.label).color(theme.colors.text_primary));
}
