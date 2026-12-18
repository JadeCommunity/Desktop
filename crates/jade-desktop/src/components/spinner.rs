use rune::El;

use crate::theme::Dark;
use crate::theme::dark;

/// The spinner of a running turn, in the accent, which marks what is alive (D-0092).
pub struct Spinner;

impl Spinner {
	#[must_use]
	pub fn build() -> El {
		let Dark { theme, kit } = dark();

		return rune_kit::Spinner::new()
			.size(theme.sizes.spinner)
			.color(theme.colors.accent)
			.build(kit);
	}
}
