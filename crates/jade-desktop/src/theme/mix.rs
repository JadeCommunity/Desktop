use rune::Color;

/// `amount` of the way from `base` to `toward`, in `OKLab`.
pub(super) fn mix(base: Color, toward: Color, amount: f32) -> Color {
	let base = base.to_oklab();
	let toward = toward.to_oklab();

	return Color::from_oklab(std::array::from_fn(|lane| (toward[lane] - base[lane]).mul_add(amount, base[lane])));
}
