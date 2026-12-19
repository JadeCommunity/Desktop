use rune::Color;

use super::BuiltInTheme;
use super::ColorTokens;
use super::MINIMUM_TEXT_CONTRAST;
use super::StatusColors;
use super::Theme;
use super::ThemeKind;
use super::contrast_ratio;
use super::typography::MONOSPACE_FONT;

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

/// Each built-in theme with its name, for the checks that every theme passes.
fn themes() -> impl Iterator<Item = (&'static str, &'static Theme)> {
	return BuiltInTheme::ALL.into_iter().map(|theme| return (theme.name(), theme.theme()));
}

#[test]
fn theme_text_reaches_the_minimum_contrast_on_every_background() {
	for (theme_name, theme) in themes() {
		let colors = &theme.colors;

		for (background_name, background) in backgrounds(colors) {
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
					"{theme_name}: {text_name} on {background_name} reaches {ratio:.2}:1, below {MINIMUM_TEXT_CONTRAST}:1"
				);
			}
		}
	}
}

#[test]
fn theme_text_on_the_accent_and_on_each_state_reaches_the_minimum_contrast() {
	for (theme_name, theme) in themes() {
		let colors = &theme.colors;

		let ratio = contrast_ratio(colors.text_on_accent, colors.accent);
		assert!(ratio >= MINIMUM_TEXT_CONTRAST, "{theme_name}: text_on_accent on accent reaches {ratio:.2}:1");

		for (name, status) in statuses(colors) {
			let ratio = contrast_ratio(status.foreground, status.background);
			assert!(
				ratio >= MINIMUM_TEXT_CONTRAST,
				"{theme_name}: {name} foreground on its background reaches {ratio:.2}:1"
			);
		}
	}
}

#[test]
fn theme_text_levels_step_down_from_primary_to_tertiary() {
	for (theme_name, theme) in themes() {
		let colors = &theme.colors;
		let window = colors.background_window;

		let primary = contrast_ratio(colors.text_primary, window);
		let secondary = contrast_ratio(colors.text_secondary, window);
		let tertiary = contrast_ratio(colors.text_tertiary, window);

		assert!(primary > secondary && secondary > tertiary, "{theme_name}: {primary}, {secondary}, {tertiary}");
	}
}

#[test]
fn theme_backgrounds_and_borders_are_distinct() {
	for (theme_name, theme) in themes() {
		let colors = &theme.colors;
		let named = all_colors(colors);

		for (name, color) in &named[..7] {
			for (other_name, other) in &named[..7] {
				if name != other_name {
					assert_ne!(color, other, "{theme_name}: {name} and {other_name} share a value");
				}
			}
		}

		assert!(
			contrast_ratio(colors.border_default, colors.background_surface) > 1.2,
			"{theme_name}: border_default must show on a surface"
		);
	}
}

#[test]
fn theme_colors_are_opaque() {
	for (theme_name, theme) in themes() {
		for (name, color) in all_colors(&theme.colors) {
			assert!((color.a - 1.0).abs() < f32::EPSILON, "{theme_name}: {name} is translucent");
		}
	}
}

#[test]
fn theme_scales_grow_with_the_step() {
	let theme = BuiltInTheme::JadeDark.theme();
	let radii = theme.radii;
	let spacing = theme.spacing;
	let radius_steps = [radii.extra_small, radii.small, radii.medium, radii.large, radii.extra_large];
	let spacing_steps =
		[spacing.extra_small, spacing.small, spacing.medium, spacing.large, spacing.extra_large, spacing.huge];
	let type_steps = [
		theme.typography.caption.size,
		theme.typography.body.size,
		theme.typography.title.size,
		theme.typography.heading.size,
	];

	assert!(radius_steps.is_sorted_by(|smaller, larger| smaller < larger));
	assert!(spacing_steps.is_sorted_by(|smaller, larger| smaller < larger));
	assert!(type_steps.is_sorted_by(|smaller, larger| smaller < larger));
}

#[test]
fn theme_type_is_compact_with_body_at_13_and_meta_at_12() {
	let typography = BuiltInTheme::JadeDark.theme().typography;

	assert!((typography.body.size - 13.0).abs() < f32::EPSILON);
	assert!((typography.caption.size - 12.0).abs() < f32::EPSILON);
	assert!((typography.label.size - 12.0).abs() < f32::EPSILON);
	assert!((typography.figures.size - 12.0).abs() < f32::EPSILON);
	assert!(typography.figures.features.contains("tnum"), "figures are not tabular");
}

#[test]
fn theme_type_uses_the_weights_400_and_500_only() {
	let typography = BuiltInTheme::JadeDark.theme().typography;

	for (name, style) in [
		("caption", typography.caption),
		("label", typography.label),
		("figures", typography.figures),
		("body", typography.body),
		("body_emphasis", typography.body_emphasis),
		("title", typography.title),
		("heading", typography.heading),
		("monospace", typography.monospace),
	] {
		let weight = style.weight;

		assert!(
			(weight - 400.0).abs() < f32::EPSILON || (weight - 500.0).abs() < f32::EPSILON,
			"{name} has weight {weight}"
		);

		assert!(on_grid(style.line_px()), "the line height of {name} is off the 4 point grid");
	}
}

/// Whether `points` is a whole multiple of 4.
fn on_grid(points: f32) -> bool {
	return (points / 4.0).fract().abs() < f32::EPSILON;
}

#[test]
fn theme_spacing_and_the_sidebar_sit_on_the_4_point_grid() {
	let theme = BuiltInTheme::JadeDark.theme();
	let spacing = theme.spacing;
	let sizes = theme.sizes;

	for (name, points) in [
		("extra_small", spacing.extra_small),
		("small", spacing.small),
		("medium", spacing.medium),
		("large", spacing.large),
		("extra_large", spacing.extra_large),
		("huge", spacing.huge),
		("sidebar_width", sizes.sidebar_width),
		("sidebar_minimum_width", sizes.sidebar_minimum_width),
		("sidebar_maximum_width", sizes.sidebar_maximum_width),
		("frame_inset", sizes.frame_inset),
		("top_row_height", sizes.top_row_height),
		("control_height", sizes.control_height),
		("minimum_target", sizes.minimum_target),
		("session_row_height", sizes.session_row_height),
		("row_icon", sizes.row_icon),
		("modal_width", sizes.modal_width),
		("modal_height", sizes.modal_height),
		("modal_navigation_width", sizes.modal_navigation_width),
	] {
		assert!(on_grid(points), "{name} is {points}, off the 4 point grid");
	}

	assert!((sizes.sidebar_width - 260.0).abs() < f32::EPSILON);
}

#[test]
fn theme_row_marks_sit_a_whole_point_inside_a_line_of_meta_text() {
	let theme = BuiltInTheme::JadeDark.theme();
	let room = theme.typography.caption.line_px() - theme.sizes.row_mark;

	assert!(room > 0.0 && (room / 2.0).fract() == 0.0, "a row mark leaves {room} points of its line");
}

#[test]
fn theme_session_row_holds_its_three_lines_and_their_padding() {
	let theme = BuiltInTheme::JadeDark.theme();
	let typography = theme.typography;
	let lines = typography.caption.line_px() + typography.body.line_px() + typography.caption.line_px();

	assert!((theme.sizes.session_row_height - theme.spacing.small.mul_add(2.0, lines)).abs() < f32::EPSILON);
}

#[test]
fn theme_project_marks_keep_their_colour_and_carry_the_letter() {
	for (theme_name, theme) in themes() {
		let colors = &theme.colors;

		assert_eq!(colors.project_mark("monodrive"), colors.project_mark("monodrive"));

		for mark in colors.project_marks {
			let ratio = contrast_ratio(colors.text_primary, mark);

			assert!(
				ratio >= MINIMUM_TEXT_CONTRAST,
				"{theme_name}: text_primary on a project mark reaches {ratio:.2}:1"
			);
		}
	}
}

#[test]
fn theme_project_marks_spread_names_over_several_colours() {
	for (theme_name, theme) in themes() {
		let mut used = Vec::new();

		for name in ["monodrive", "ade", "jade", "rune", "website", "nix", "relate", "paseo"] {
			let mark = theme.colors.project_mark(name);

			if !used.contains(&mark) {
				used.push(mark);
			}
		}

		assert!(used.len() >= 4, "{theme_name}: eight names take {} colours", used.len());
	}
}

#[test]
fn theme_information_callouts_take_the_secondary_text_and_not_the_accent() {
	for (theme_name, theme) in themes() {
		let kit = theme.kit();

		assert_eq!(kit.c.info.fg, theme.colors.text_secondary, "{theme_name}");
		assert_ne!(kit.c.info.fg, theme.colors.accent, "{theme_name}");
		assert_ne!(kit.c.info.fg, theme.colors.success.foreground, "{theme_name}");
	}
}

#[test]
fn theme_monospace_family_names_the_bundled_font() {
	let families = rune::text::add_static_font(MONOSPACE_FONT);

	assert_eq!(families, [BuiltInTheme::JadeDark.theme().typography.monospace_family]);
}

#[test]
fn theme_surfaces_are_neutral() {
	for (theme_name, theme) in themes() {
		for (name, background) in backgrounds(&theme.colors) {
			let [_, green_red, blue_yellow, _] = background.to_oklab();
			let chroma = green_red.hypot(blue_yellow);

			assert!(chroma < 0.01, "{theme_name}: {name} reads as a colour, with chroma {chroma:.3}");
		}
	}
}

#[test]
fn theme_kit_reads_the_tokens_by_role() {
	for built_in in BuiltInTheme::ALL {
		let theme = built_in.theme();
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
		assert_eq!(
			kit.dark,
			built_in.kind() == ThemeKind::Dark,
			"{} draws rune-kit in the other kind",
			built_in.name()
		);
	}
}

#[test]
fn theme_kit_text_reaches_the_minimum_contrast_on_the_kit_backgrounds() {
	for (theme_name, theme) in themes() {
		let palette = &theme.kit().c;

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
					"{theme_name}: kit {text_name} on {background_name} reaches {ratio:.2}:1, below \
					 {MINIMUM_TEXT_CONTRAST}:1"
				);
			}
		}
	}
}

#[test]
fn theme_kit_knobs_are_lighter_than_the_accent_they_sit_on() {
	for (theme_name, theme) in themes() {
		let palette = &theme.kit().c;

		for (name, knob) in [("knob", palette.knob), ("knob_on", palette.knob_on)] {
			assert!(
				knob.luminance() > theme.colors.accent.luminance(),
				"{theme_name}: the {name} of a switch or a radio is darker than the accent"
			);
		}
	}
}

#[test]
fn theme_built_in_themes_cover_both_kinds_under_their_own_identifiers() {
	for kind in [ThemeKind::Dark, ThemeKind::Light] {
		assert_eq!(BuiltInTheme::of_kind(kind).kind(), kind);
	}

	for theme in BuiltInTheme::ALL {
		let others = BuiltInTheme::ALL.into_iter().filter(|other| return *other != theme);

		assert!(!theme.identifier().contains('/'), "{} takes the form of a plugin's theme", theme.name());
		assert!(others.clone().all(|other| return other.identifier() != theme.identifier()));
		assert!(others.clone().all(|other| return other.name() != theme.name()));
	}
}

#[test]
fn theme_jade_light_keeps_the_hue_of_the_mint() {
	let hue = |color: Color| {
		let [_, green_red, blue_yellow, _] = color.to_oklab();

		return blue_yellow.atan2(green_red).to_degrees();
	};

	let mint = hue(BuiltInTheme::JadeDark.theme().colors.accent);
	let light = hue(BuiltInTheme::JadeLight.theme().colors.accent);

	assert!((mint - light).abs() < 1.0, "the accent of Jade Light sits at hue {light:.1}, the mint at {mint:.1}");
}
