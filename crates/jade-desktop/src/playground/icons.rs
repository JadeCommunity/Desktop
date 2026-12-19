//! Stories that show the icons: the listed ones, the glyphs of rune-kit with their Reicon equivalents, and the marks of the agents.

use std::sync::OnceLock;

use rune::El;
use rune::Icon;
use rune::OwnedIcon;
use rune::Playground;
use rune::Stage;
use rune::Story;
use rune::col;
use rune::icon;
use rune::row;
use rune::text;
use rune_kit::Callout;
use rune_kit::Checkbox;
use rune_kit::Switch;

use super::context::frame;
use super::context::story_theme;
use crate::icons;
use crate::icons::generated;
use crate::theme::Theme;

const ICON_SIZE: f32 = 24.0;
const TILE_WIDTH: f32 = 148.0;
const PAIRS_WIDTH: f32 = 780.0;
const PAIR_WIDTH: f32 = 250.0;

pub fn add(playground: Playground<()>) -> Playground<()> {
	return playground.story(listed()).story(swap()).story(agent_marks());
}

/// A label under an icon, or beside it.
fn caption(theme: &Theme, label: &str) -> El {
	return text(label).font(theme.typography.monospace).color(theme.colors.text_tertiary);
}

/// The name of an icon without its set or its prefix.
fn short(name: &str) -> &str {
	return name
		.split_once(':')
		.map_or_else(|| return name.trim_start_matches("kit-"), |(_, name)| return name);
}

fn heading(theme: &Theme, label: &str) -> El {
	return text(label).font(theme.typography.title).color(theme.colors.text_primary);
}

/// An icon with a caption, in one cell of a table.
fn pair(theme: &Theme, icon_to_draw: &'static Icon, label: &str) -> El {
	return row()
		.w(PAIR_WIDTH)
		.gap(theme.spacing.medium)
		.items_center()
		.child(icon(icon_to_draw, ICON_SIZE).color(theme.colors.text_primary))
		.child(caption(theme, label));
}

/// Every icon that `icons.toml` lists, with its name.
fn listed() -> Story<()> {
	return Story::new(
		"Icons/Listed",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let mut tiles = row().w_full().gap(theme.spacing.large).flex_wrap();

			for listed in generated::ALL {
				let tile = col()
					.w(TILE_WIDTH)
					.gap(theme.spacing.small)
					.items_start()
					.child(icon(*listed, ICON_SIZE).color(theme.colors.text_primary))
					.child(caption(theme, short(listed.name)));

				tiles = tiles.child(tile);
			}

			return frame(theme, tiles);
		},
	)
	.stage(Stage::Scroll);
}

/// The controls of rune-kit that draw glyphs, with the swap on, and the table of the pairs.
fn swap() -> Story<bool> {
	return Story::new(
		"Icons/Controls with the swap",
		|| true,
		|checked, context| {
			let theme = story_theme(context);
			let kit = theme.kit();

			let controls = col()
				.w(420.0)
				.gap(theme.spacing.medium)
				.child(
					Callout::info()
						.title("Info")
						.description("The session runs on another host.")
						.build(kit),
				)
				.child(
					Callout::success()
						.title("Success")
						.description("The pull request is open.")
						.build(kit),
				)
				.child(
					Callout::warning()
						.title("Warning")
						.description("The disk has less than 10G free.")
						.build(kit),
				)
				.child(
					Callout::danger()
						.title("Danger")
						.description("The agent stopped with an error.")
						.build(kit),
				)
				.child(
					Checkbox::new(*checked)
						.label("Ask before running commands")
						.on_toggle(|checked: &mut bool| *checked = !*checked)
						.build(kit),
				)
				.child(
					Switch::new(*checked)
						.label("Notify when a session waits")
						.on_toggle(|on: &mut bool| *on = !*on)
						.build(kit),
				);

			let mut pairs = row().w(PAIRS_WIDTH).gap(theme.spacing.medium).flex_wrap();

			for (glyph, reicon) in icons::SWAPPED_GLYPHS {
				pairs = pairs.child(pair(theme, glyph, &[short(glyph.name), " → ", short(reicon.name)].concat()));
			}

			let mut kept = col().w(PAIRS_WIDTH).gap(theme.spacing.small);

			for (glyph, reason) in icons::KEPT_GLYPHS {
				kept = kept.child(pair(theme, glyph, &[short(glyph.name), ": ", reason].concat()));
			}

			let tables = col()
				.gap(theme.spacing.large)
				.child(heading(theme, "Swapped"))
				.child(pairs)
				.child(heading(theme, "Kept"))
				.child(kept);

			return frame(theme, row().gap(theme.spacing.huge).items_start().child(controls).child(tables));
		},
	)
	.stage(Stage::Scroll);
}

/// The `icon.svg` of a plugin, drawn from its document.
fn plugin_mark(document: &str) -> OwnedIcon {
	return Icon::from_restricted_svg("agent-mark", document).expect("the icon of a plugin is a restricted SVG");
}

/// The marks of the Claude Code and Pi plugins, on the surface of a session row.
fn agent_marks() -> Story<()> {
	static CLAUDE: OnceLock<OwnedIcon> = OnceLock::new();
	static PI: OnceLock<OwnedIcon> = OnceLock::new();

	return Story::new(
		"Icons/Agent marks",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let claude = CLAUDE.get_or_init(|| plugin_mark(include_str!("../../../jade-plugin-claude-code/icon.svg")));
			let pi = PI.get_or_init(|| plugin_mark(include_str!("../../../jade-plugin-pi/icon.svg")));

			let marks = row()
				.gap(theme.spacing.huge)
				.child(labelled_mark(theme, "Claude Code", icon(claude, 48.0)))
				.child(labelled_mark(theme, "Pi", icon(pi, 48.0).color(theme.colors.text_primary)));

			return frame(theme, marks);
		},
	);
}

fn labelled_mark(theme: &Theme, name: &str, mark: El) -> El {
	return col()
		.gap(theme.spacing.small)
		.items_center()
		.padding(theme.spacing.large)
		.fill(theme.colors.background_surface)
		.child(mark)
		.child(text(name).font(theme.typography.label).color(theme.colors.text_primary));
}
