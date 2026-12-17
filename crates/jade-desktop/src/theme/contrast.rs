use rune::Color;

/// The WCAG contrast ratio between two opaque colours, from 1 to 21.
#[must_use]
pub fn contrast_ratio(first: Color, second: Color) -> f32 {
	let first = first.luminance();
	let second = second.luminance();

	return (first.max(second) + 0.05) / (first.min(second) + 0.05);
}
