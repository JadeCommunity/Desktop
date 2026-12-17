use rune::Color;
use rune_kit::Kit;

use super::ColorTokens;
use super::MINIMUM_TEXT_CONTRAST;
use super::StatusColors;
use super::Theme;
use super::contrast_ratio;

fn backgrounds(colors: &ColorTokens) -> [(&'static str, Color); 4] {
	return [
		("background_window", colors.background_window),
		("background_sidebar", colors.background_sidebar),
		("background_surface", colors.background_surface),
		("background_raised", colors.background_raised),
	];
}

fn all_colors(colors: &ColorTokens) -> Vec<(&'static str, Color)> {
	let mut named = Vec::from(backgrounds(colors));

	named.extend([
		("border_subtle", colors.border_subtle),
		("border_default", colors.border_default),
		("border_strong", colors.border_strong),
		("text_primary", colors.text_primary),
		("text_secondary", colors.text_secondary),
		("text_tertiary", colors.text_tertiary),
		("accent", colors.accent),
		("text_on_accent", colors.text_on_accent),
		("focus_ring", colors.focus_ring),
	]);

	for (name, status) in statuses(colors) {
		named.push((name, status.foreground));
		named.push((name, status.background));
		named.push((name, status.border));
	}

	return named;
}

fn statuses(colors: &ColorTokens) -> [(&'static str, &StatusColors); 3] {
	return [("success", &colors.success), ("warning", &colors.warning), ("danger", &colors.danger)];
}

#[test]
fn theme_text_reaches_the_minimum_contrast_on_every_background() {
	let colors = Theme::dark().colors;

	for (background_name, background) in backgrounds(&colors) {
		for (text_name, text) in [
			("text_primary", colors.text_primary),
			("text_secondary", colors.text_secondary),
			("text_tertiary", colors.text_tertiary),
			("accent", colors.accent),
			("success", colors.success.foreground),
			("warning", colors.warning.foreground),
			("danger", colors.danger.foreground),
		] {
			let ratio = contrast_ratio(text, background);

			assert!(
				ratio >= MINIMUM_TEXT_CONTRAST,
				"{text_name} on {background_name} reaches {ratio:.2}:1, below {MINIMUM_TEXT_CONTRAST}:1"
			);
		}
	}
}

#[test]
fn theme_text_on_the_accent_and_on_each_state_reaches_the_minimum_contrast() {
	let colors = Theme::dark().colors;

	let ratio = contrast_ratio(colors.text_on_accent, colors.accent);
	assert!(ratio >= MINIMUM_TEXT_CONTRAST, "text_on_accent on accent reaches {ratio:.2}:1");

	for (name, status) in statuses(&colors) {
		let ratio = contrast_ratio(status.foreground, status.background);
		assert!(ratio >= MINIMUM_TEXT_CONTRAST, "{name} foreground on its background reaches {ratio:.2}:1");
	}
}

#[test]
fn theme_text_levels_step_down_from_primary_to_tertiary() {
	let colors = Theme::dark().colors;
	let window = colors.background_window;

	assert!(contrast_ratio(colors.text_primary, window) > contrast_ratio(colors.text_secondary, window));
	assert!(contrast_ratio(colors.text_secondary, window) > contrast_ratio(colors.text_tertiary, window));
}

#[test]
fn theme_backgrounds_and_borders_are_distinct() {
	let colors = Theme::dark().colors;
	let named = all_colors(&colors);

	for (name, color) in &named[..7] {
		for (other_name, other) in &named[..7] {
			if name != other_name {
				assert_ne!(color, other, "{name} and {other_name} share a value");
			}
		}
	}

	assert!(
		contrast_ratio(colors.border_default, colors.background_surface) > 1.2,
		"border_default must show on a surface"
	);
}

#[test]
fn theme_colors_are_opaque() {
	for (name, color) in all_colors(&Theme::dark().colors) {
		assert!((color.a - 1.0).abs() < f32::EPSILON, "{name} is translucent");
	}
}

#[test]
fn theme_scales_grow_with_the_step() {
	let theme = Theme::dark();
	let radii = theme.radii;
	let spacing = theme.spacing;
	let radius_steps = [radii.extra_small, radii.small, radii.medium, radii.large, radii.extra_large];
	let spacing_steps =
		[spacing.extra_small, spacing.small, spacing.medium, spacing.large, spacing.extra_large, spacing.huge];
	let type_steps = [
		theme.typography.caption.size,
		theme.typography.label.size,
		theme.typography.body.size,
		theme.typography.title.size,
		theme.typography.heading.size,
	];

	assert!(radius_steps.is_sorted_by(|smaller, larger| smaller < larger));
	assert!(spacing_steps.is_sorted_by(|smaller, larger| smaller < larger));
	assert!(type_steps.is_sorted_by(|smaller, larger| smaller < larger));
}

#[test]
fn theme_kit_reads_the_tokens_by_role() {
	let theme = Theme::dark();
	let colors = theme.colors;
	let kit = theme.kit();

	assert_eq!(kit.c.page, colors.background_window);
	assert_eq!(kit.c.bg_deep, colors.background_sidebar);
	assert_eq!(kit.c.layer_01, colors.background_surface);
	assert_eq!(kit.c.layer_02, colors.background_raised);
	assert_eq!(kit.c.text_base, colors.text_primary);
	assert_eq!(kit.c.text_muted, colors.text_secondary);
	assert_eq!(kit.c.text_faint, colors.text_tertiary);
	assert_eq!(kit.c.border_base, colors.border_default);
	assert_eq!(kit.c.bg_accent, colors.accent);
	assert_eq!(kit.c.border_focus, colors.focus_ring);
	assert_eq!(kit.c.success.fg, colors.success.foreground);
	assert_eq!(kit.c.warning.bg, colors.warning.background);
	assert_eq!(kit.c.danger.border, colors.danger.border);

	assert!((kit.radius.md - theme.radii.medium).abs() < f32::EPSILON);
	assert_eq!(kit.ty.ui, theme.typography.body);
	assert_eq!(kit.ty.mono, theme.typography.monospace);
	assert!(kit.dark);
}

#[test]
fn theme_kit_text_reaches_the_minimum_contrast_on_the_kit_backgrounds() {
	let kit: Kit = Theme::dark().kit();
	let palette = kit.c;

	for (background_name, background) in [
		("bg_base", palette.bg_base),
		("bg_deep", palette.bg_deep),
		("layer_01", palette.layer_01),
		("layer_02", palette.layer_02),
	] {
		for (text_name, text) in [
			("text_base", palette.text_base),
			("text_muted", palette.text_muted),
			("text_faint", palette.text_faint),
			("text_accent", palette.text_accent),
			("success", palette.success.fg),
			("warning", palette.warning.fg),
			("danger", palette.danger.fg),
			("info", palette.info.fg),
		] {
			let ratio = contrast_ratio(text, background);

			assert!(
				ratio >= MINIMUM_TEXT_CONTRAST,
				"kit {text_name} on {background_name} reaches {ratio:.2}:1, below {MINIMUM_TEXT_CONTRAST}:1"
			);
		}
	}
}
