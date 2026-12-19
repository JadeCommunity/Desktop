//! The mapping from Jade's tokens to the tokens that `rune-kit` components read.

use rune::Color;
use rune::TextStyle;
use rune_kit::CheckboxColors;
use rune_kit::Kit;
use rune_kit::PaletteFocus;
use rune_kit::PaletteSeed;
use rune_kit::Radius;
use rune_kit::StateColors;
use rune_kit::TextAreaMetrics;
use rune_kit::Type;

use super::ColorTokens;
use super::Radii;
use super::Sizes;
use super::Spacing;
use super::StatusColors;
use super::Typography;

/// The `rune-kit` tokens for a theme made of these tokens.
///
/// `rune-kit` derives the tokens that Jade has no name for (layers above the raised background, sheens, shadows) from
/// the ones that it has. It makes a light kit when the text is darker than the window, so a theme needs no flag for its
/// kind.
pub(super) fn kit(
	colors: &ColorTokens,
	radii: &Radii,
	spacing: &Spacing,
	sizes: &Sizes,
	typography: &Typography,
) -> Kit {
	let seed = PaletteSeed { bg: colors.background_window, fg: colors.text_primary, accent: colors.accent };

	let mut kit = Kit::from_palette_focus(seed, PaletteFocus::Custom(colors.focus_ring));

	apply_colors(&mut kit, colors);

	// A ticked box takes the accent, as the primary button does, and an empty one a border that shows on a card.
	kit.metrics.checkbox = Some(CheckboxColors {
		fill: colors.accent,
		border: colors.accent,
		mark: colors.text_on_accent,
		unchecked_border: Some(colors.border_strong),
		..CheckboxColors::kit(&kit)
	});

	kit.radius =
		Radius { xs: radii.extra_small, sm: radii.small, md: radii.medium, lg: radii.large, xl: radii.extra_large };

	kit.ty = kit_type(typography);

	// Rune's editor exposes only its text line as its bounds, not the padding around it that also takes a click, so the
	// accessibility audit measures an empty field at one line. A line as tall as the smallest target passes it.
	kit.metrics.text_area =
		Some(TextAreaMetrics { style: typography.body.lh(sizes.minimum_target), padding: spacing.small });

	return kit;
}

const fn apply_colors(kit: &mut Kit, colors: &ColorTokens) {
	let knob = knob(colors, kit.dark);
	let palette = &mut kit.c;

	palette.page = colors.background_window;
	palette.bg_base = colors.background_window;
	palette.bg_deep = colors.background_sidebar;
	palette.layer_01 = colors.background_surface;
	palette.layer_02 = colors.background_raised;
	palette.bg_button_neutral = colors.background_raised;
	palette.bg_accent = colors.accent;
	palette.bg_icon_button_contrast = colors.accent;
	palette.surface_base = colors.background_surface;
	palette.surface_weak = colors.background_surface;
	palette.surface_raised = colors.background_raised;
	palette.surface_raised_base = colors.background_raised;
	palette.surface_disabled = colors.background_surface;

	palette.text_base = colors.text_primary;
	palette.text_strong = colors.text_primary;
	palette.std_text = colors.text_primary;
	palette.text_muted = colors.text_secondary;
	palette.text_weak = colors.text_secondary;
	palette.text_faint = colors.text_tertiary;
	palette.text_accent = colors.accent;
	palette.submit_fg = colors.text_on_accent;
	palette.submit_icon = colors.text_on_accent;

	palette.icon_base = colors.text_primary;
	palette.std_icon_strong = colors.text_primary;
	palette.icon_muted = colors.text_secondary;
	palette.std_icon = colors.text_secondary;
	palette.icon_faint = colors.text_tertiary;
	palette.icon_weaker = colors.text_tertiary;
	palette.icon_accent = colors.accent;

	palette.border_muted = colors.border_subtle;
	palette.border_weak = colors.border_subtle;
	palette.border_disabled = colors.border_subtle;
	palette.border_base = colors.border_default;
	palette.std_border = colors.border_default;
	palette.border_strong = colors.border_strong;
	palette.border_hover = colors.border_strong;
	palette.border_active = colors.accent;
	palette.border_focus = colors.focus_ring;

	palette.knob = knob;
	palette.knob_on = knob;

	palette.success = kit_state(&colors.success);
	palette.warning = kit_state(&colors.warning);
	palette.danger = kit_state(&colors.danger);

	// Info takes the secondary text with a hairline, so it no longer sits close to success (D-0092).
	palette.info = kit_state(&StatusColors {
		foreground: colors.text_secondary,
		background: colors.background_surface,
		border: colors.border_default,
	});
}

/// The colour of a switch's knob and a radio's dot: the lightest colour of the theme, as macOS draws them, which is the
/// text in a dark theme and a card in a light one. rune-kit takes the text in both, which draws them dark in a light
/// theme.
const fn knob(colors: &ColorTokens, dark: bool) -> Color {
	if dark {
		return colors.text_primary;
	}

	return colors.background_surface;
}

const fn kit_state(status: &StatusColors) -> StateColors {
	return StateColors {
		bg: status.background,
		fg: status.foreground,
		border: status.border,
		icon: status.foreground,
	};
}

fn kit_type(typography: &Typography) -> Type {
	let regular = |style: TextStyle| TextStyle { weight: 400.0, ..style };

	return Type {
		ui: typography.body,
		ui_medium: typography.body_emphasis,
		ui_compact: typography.body.lh(16.0),
		small: typography.caption,
		small_medium: TextStyle { weight: 500.0, ..typography.caption },
		body: regular(typography.title),
		body_medium: typography.title,
		text_small: typography.body,
		text_small_medium: typography.body_emphasis,
		text_xsmall: regular(typography.label).lh(18.0),
		text_xsmall_medium: typography.label.lh(18.0),
		mono: typography.monospace,
	};
}
