//! The Appearance page (D-0108): the mode, dark, light or the system's, and a select of the themes of each kind. A
//! change draws at once, and the preference file keeps it.

use rune::El;
use rune::Tx;
use rune::col;
use rune::row;
use rune::text;

use super::Page;
use super::title;
use crate::components::Choice;
use crate::components::ChoiceGroup;
use crate::components::OptionSelect;
use crate::shell::SettingsPage;
use crate::shell::ShellState;
use crate::theme::AppearanceMode;
use crate::theme::BuiltInTheme;
use crate::theme::Theme;
use crate::theme::ThemeKind;

/// A mode as the page lists it: the end of its key, its name, and the line under it.
struct ModeChoice {
	mode: AppearanceMode,
	key: &'static str,
	name: &'static str,
	description: Option<&'static str>,
}

/// The modes, in the order of D-0108.
const MODES: [ModeChoice; 3] = [
	ModeChoice { mode: AppearanceMode::Dark, key: "dark", name: "Dark", description: None },
	ModeChoice { mode: AppearanceMode::Light, key: "light", name: "Light", description: None },
	ModeChoice {
		mode: AppearanceMode::System,
		key: "system",
		name: "System",
		description: Some("Follows the appearance of the system"),
	},
];

/// The page, with the list of the themes of `open` in `layer` while it shows.
pub(super) fn page(state: &ShellState, open: Option<ThemeKind>, theme: &Theme, layer: &mut Vec<El>) -> Page {
	let header = vec![title(theme, SettingsPage::Appearance { open: None }.title())];

	let body = vec![
		mode(state, theme),
		theme_select(state, ThemeKind::Dark, open, theme, layer),
		theme_select(state, ThemeKind::Light, open, theme, layer),
	];

	return Page { header, body };
}

/// The mode as a choice of three. A pick also gives the window's buttons and the panels of the system the mode.
fn mode(state: &ShellState, theme: &Theme) -> El {
	let choices = MODES.map(|choice| {
		let mode = choice.mode;
		let mut item =
			Choice::new(["settings/appearance/mode/", choice.key].concat(), choice.name, state.appearance.mode == mode)
				.on_select(move |state: &mut ShellState, transaction: &mut Tx| {
					state.pick_appearance_mode(mode);
					transaction.set_color_scheme(state.appearance.color_scheme());
				});

		if let Some(description) = choice.description {
			item = item.description(description);
		}

		return item;
	});

	let group = ChoiceGroup::new("settings/appearance/mode", "Mode")
		.hide_label()
		.choices(choices)
		.build(theme);

	return col()
		.key("settings/appearance/mode-section")
		.w_full()
		.gap(theme.spacing.small)
		.child(label(theme, "Mode"))
		.child(group);
}

/// The theme of `kind`: its name and when it draws, then a select of the built-in themes of the kind.
fn theme_select(
	state: &ShellState,
	kind: ThemeKind,
	open: Option<ThemeKind>,
	theme: &Theme,
	layer: &mut Vec<El>,
) -> El {
	let (key, name, description) = match kind {
		ThemeKind::Dark => ("settings/appearance/dark-theme", "Dark theme", "Draws while the appearance is dark"),
		ThemeKind::Light => ("settings/appearance/light-theme", "Light theme", "Draws while the appearance is light"),
	};

	let names = BuiltInTheme::ALL
		.into_iter()
		.filter(|built_in| return built_in.kind() == kind)
		.map(BuiltInTheme::name)
		.collect::<Vec<_>>();

	let select = OptionSelect::new(key, name, &names)
		.current(Some(state.appearance.drawn(kind).name()))
		.open(open == Some(kind))
		.on_toggle(move |state: &mut ShellState| state.toggle_theme_list(kind))
		.on_close(|state: &mut ShellState| state.close_theme_list())
		.on_choose(move |state: &mut ShellState, picked: &str, _: &mut Tx| state.pick_theme(kind, picked))
		.build(theme, layer);

	// The select carries the name for a screen reader, so the words beside it stay out of the accessibility tree.
	let words = col()
		.grow(1.0)
		.shrink()
		.gap(theme.spacing.extra_small)
		.child(label(theme, name))
		.child(
			text(description)
				.font(theme.typography.caption)
				.color(theme.colors.text_secondary)
				.wrap()
				.a11y_hidden(),
		);

	return row()
		.key([key, "-row"].concat())
		.w_full()
		.min_h(theme.sizes.minimum_target)
		.items_center()
		.gap(theme.spacing.small)
		.child(words)
		.child(select);
}

/// The name of a setting above or beside its control, which names the control for a screen reader.
fn label(theme: &Theme, words: &str) -> El {
	return text(words)
		.font(theme.typography.label)
		.color(theme.colors.text_primary)
		.wrap()
		.a11y_hidden();
}
