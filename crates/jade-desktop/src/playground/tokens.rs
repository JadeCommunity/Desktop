//! Stories that show every token.

use rune::Color;
use rune::El;
use rune::Playground;
use rune::Stage;
use rune::Story;
use rune::col;
use rune::el;
use rune::row;
use rune::text;

use super::context::frame;
use super::context::story_theme;
use crate::theme::StatusColors;
use crate::theme::Theme;
use crate::theme::contrast_ratio;

pub fn add(playground: Playground<()>) -> Playground<()> {
	return playground
		.story(story("Tokens/Backgrounds", backgrounds))
		.story(story("Tokens/Text", text_levels))
		.story(story("Tokens/Borders", borders))
		.story(story("Tokens/Accent and states", accent_and_states))
		.story(story("Tokens/Radii", radii))
		.story(story("Tokens/Spacing", spacing))
		.story(story("Tokens/Type", typography));
}

fn story(name: &'static str, view: fn(&Theme) -> El) -> Story<()> {
	return Story::new(
		name,
		|| (),
		move |(), context| {
			let theme = story_theme(context);

			return frame(theme, view(theme));
		},
	)
	.stage(Stage::Scroll);
}

fn wrapping_row(theme: &Theme) -> El {
	return row().w_full().gap(theme.spacing.large).flex_wrap();
}

/// `#rrggbb` for an opaque colour.
fn hexadecimal(color: Color) -> String {
	return color.hex().chars().take(7).collect();
}

/// A box drawn by `sample`, with the name of its token and its value under it.
fn labelled(theme: &Theme, name: &str, value: &str, sample: El) -> El {
	return col()
		.gap(theme.spacing.extra_small)
		.child(sample)
		.child(text(name).font(theme.typography.label).color(theme.colors.text_primary))
		.child(text(value).font(theme.typography.monospace).color(theme.colors.text_tertiary));
}

fn backgrounds(theme: &Theme) -> El {
	let colors = &theme.colors;
	let mut samples = wrapping_row(theme);

	for (name, color) in [
		("background_window", colors.background_window),
		("background_sidebar", colors.background_sidebar),
		("background_surface", colors.background_surface),
		("background_raised", colors.background_raised),
	] {
		let sample = el()
			.w(132.0)
			.h(56.0)
			.radius(theme.radii.medium)
			.fill(color)
			.border(1.0, colors.border_default);

		samples = samples.child(labelled(theme, name, &hexadecimal(color), sample));
	}

	return samples;
}

/// Each text level on each background, with the contrast ratio it reaches.
fn text_levels(theme: &Theme) -> El {
	let colors = &theme.colors;
	let mut panels = wrapping_row(theme);

	for (name, background) in [
		("background_window", colors.background_window),
		("background_sidebar", colors.background_sidebar),
		("background_surface", colors.background_surface),
		("background_raised", colors.background_raised),
	] {
		let mut lines = col()
			.gap(theme.spacing.extra_small)
			.child(text(name).font(theme.typography.caption).color(colors.text_tertiary));

		for (label, color) in [
			("text_primary", colors.text_primary),
			("text_secondary", colors.text_secondary),
			("text_tertiary", colors.text_tertiary),
			("accent", colors.accent),
		] {
			let ratio = contrast_ratio(color, background);

			lines = lines.child(
				row()
					.justify_between()
					.gap(theme.spacing.large)
					.child(text(label).font(theme.typography.body).color(color))
					.child(text(format!("{ratio:.1}:1")).font(theme.typography.monospace).color(color)),
			);
		}

		panels = panels.child(
			el().w(212.0)
				.fill(background)
				.border(1.0, colors.border_subtle)
				.radius(theme.radii.medium)
				.padding(theme.spacing.medium)
				.child(lines),
		);
	}

	return panels;
}

fn borders(theme: &Theme) -> El {
	let colors = &theme.colors;
	let mut samples = wrapping_row(theme);

	for (name, color) in [
		("border_subtle", colors.border_subtle),
		("border_default", colors.border_default),
		("border_strong", colors.border_strong),
	] {
		let sample = el()
			.w(132.0)
			.h(56.0)
			.radius(theme.radii.medium)
			.fill(colors.background_surface)
			.border(2.0, color);

		samples = samples.child(labelled(theme, name, &hexadecimal(color), sample));
	}

	return samples;
}

fn accent_and_states(theme: &Theme) -> El {
	let colors = &theme.colors;
	let accent = el()
		.w(132.0)
		.h(56.0)
		.radius(theme.radii.medium)
		.fill(colors.accent)
		.center()
		.child(
			text("On accent")
				.font(theme.typography.body_emphasis)
				.color(colors.text_on_accent),
		);

	let mut samples = wrapping_row(theme).child(labelled(theme, "accent", &hexadecimal(colors.accent), accent));

	for (name, status) in [("success", &colors.success), ("warning", &colors.warning), ("danger", &colors.danger)] {
		samples = samples.child(status_sample(theme, name, status));
	}

	return samples;
}

fn status_sample(theme: &Theme, name: &str, status: &StatusColors) -> El {
	let sample = el()
		.w(132.0)
		.h(56.0)
		.radius(theme.radii.medium)
		.fill(status.background)
		.border(1.0, status.border)
		.center()
		.child(text(name).font(theme.typography.body_emphasis).color(status.foreground));

	return labelled(theme, name, &hexadecimal(status.foreground), sample);
}

fn radii(theme: &Theme) -> El {
	let colors = &theme.colors;
	let mut samples = wrapping_row(theme);

	for (name, radius) in [
		("extra_small", theme.radii.extra_small),
		("small", theme.radii.small),
		("medium", theme.radii.medium),
		("large", theme.radii.large),
		("extra_large", theme.radii.extra_large),
	] {
		let sample = el()
			.w(72.0)
			.h(72.0)
			.radius(radius)
			.fill(colors.background_raised)
			.border(1.0, colors.border_default);

		samples = samples.child(labelled(theme, name, &format!("{radius} pt"), sample));
	}

	return samples;
}

fn spacing(theme: &Theme) -> El {
	let colors = &theme.colors;
	let mut bars = col().gap(theme.spacing.small);

	for (name, points) in [
		("extra_small", theme.spacing.extra_small),
		("small", theme.spacing.small),
		("medium", theme.spacing.medium),
		("large", theme.spacing.large),
		("extra_large", theme.spacing.extra_large),
		("huge", theme.spacing.huge),
	] {
		bars = bars.child(
			row()
				.gap(theme.spacing.medium)
				.items_center()
				.child(text(name).font(theme.typography.label).color(colors.text_primary).w(96.0))
				.child(el().w(points).h(12.0).radius(theme.radii.extra_small).fill(colors.accent))
				.child(
					text(format!("{points} pt"))
						.font(theme.typography.monospace)
						.color(colors.text_tertiary),
				),
		);
	}

	return bars;
}

fn typography(theme: &Theme) -> El {
	let colors = &theme.colors;
	let styles = &theme.typography;
	let mut samples = col().gap(theme.spacing.medium);

	for (name, style, sample) in [
		("heading", styles.heading, "Sessions that wait for you"),
		("title", styles.title, "Prototype the session screen"),
		("body_emphasis", styles.body_emphasis, "The agent changed three files."),
		("body", styles.body, "The agent changed three files in the project."),
		("label", styles.label, "Permission mode"),
		("caption", styles.caption, "Worked for 9m 40s"),
		("figures", styles.figures, "+86 \u{2212}40 12m"),
		("monospace", styles.monospace, "cargo gc test --workspace"),
	] {
		let description = col()
			.w(180.0)
			.child(text(name).font(styles.label).color(colors.text_primary))
			.child(
				text(format!("{} / {} · weight {}", style.size, style.line_px(), style.weight))
					.font(styles.caption)
					.color(colors.text_tertiary),
			);

		samples = samples.child(
			row()
				.gap(theme.spacing.large)
				.items_center()
				.child(description)
				.child(text(sample).font(style).color(colors.text_primary)),
		);
	}

	return samples;
}
