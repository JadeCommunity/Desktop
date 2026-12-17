/// Corner radii in points, from the tightest to the roundest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radii {
	pub extra_small: f32,
	pub small: f32,
	pub medium: f32,
	pub large: f32,
	pub extra_large: f32,
}

impl Radii {
	pub(super) const fn standard() -> Self {
		return Self { extra_small: 3.0, small: 5.0, medium: 8.0, large: 12.0, extra_large: 16.0 };
	}
}
