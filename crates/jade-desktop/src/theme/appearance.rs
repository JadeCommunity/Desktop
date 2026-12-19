/// Whether a theme draws light text on dark surfaces or dark text on light ones. The person picks a theme for each kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind {
	Dark,
	Light,
}

impl ThemeKind {
	/// The kind of an appearance that is dark when `dark` is.
	#[must_use]
	pub const fn from_dark(dark: bool) -> Self {
		if dark {
			return Self::Dark;
		}

		return Self::Light;
	}
}
