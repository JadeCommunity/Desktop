/// The spacing scale in points, for gaps and padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spacing {
	pub extra_small: f32,
	pub small: f32,
	pub medium: f32,
	pub large: f32,
	pub extra_large: f32,
	pub huge: f32,
}

impl Spacing {
	/// The spacing scale that every theme shares.
	#[must_use]
	pub const fn standard() -> Self {
		return Self { extra_small: 4.0, small: 8.0, medium: 12.0, large: 16.0, extra_large: 24.0, huge: 32.0 };
	}
}
