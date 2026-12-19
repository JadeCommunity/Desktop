use rune::El;

use crate::theme::Theme;

/// The spinner of a running turn, in the accent, which marks what is alive (D-0092).
pub struct Spinner;

impl Spinner {
	#[must_use]
	pub fn build(theme: &Theme) -> El {
		let kit = theme.kit();

		return rune_kit::Spinner::new()
			.size(theme.sizes.spinner)
			.color(theme.colors.accent)
			.build(kit);
	}
}
