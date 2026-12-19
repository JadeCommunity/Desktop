//! A story that shows Jade's components (D-0093) side by side, under the theme.

use rune::El;
use rune::Playground;
use rune::Story;
use rune::TextEdit;
use rune::Tx;
use rune::col;
use rune::el;
use rune::row;
use rune::text;

use super::context::frame;
use super::context::story_theme;
use crate::components::Button;
use crate::components::Choice;
use crate::components::ChoiceGroup;
use crate::components::EffortSlider;
use crate::components::GroupedChoice;
use crate::components::GroupedSelect;
use crate::components::IconButton;
use crate::components::ListRow;
use crate::components::Markdown;
use crate::components::Modal;
use crate::components::PromptField;
use crate::components::SearchField;
use crate::components::SelectGroup;
use crate::components::Sidebar;
use crate::components::SidebarGroup;
use crate::components::Spinner;
use crate::components::Switch;
use crate::components::TextField;
use crate::components::with_overlays;
use crate::icons::generated::REICON_MORE_H;
use crate::icons::generated::REICON_PLUS;
use crate::shell::fixtures;
use crate::theme::Theme;

const COLUMN_WIDTH: f32 = 260.0;
const SIDEBAR_HEIGHT: f32 = 240.0;

/// The levels of the effort slider of the story, after the agent's own.
const EFFORTS: [&str; 6] = ["Default", "Low", "Medium", "High", "Xhigh", "Max"];

/// The models of the grouped select of the story.
const MODELS: [&str; 3] = ["Opus", "Sonnet", "Haiku"];

/// What the story keeps: the text of the search field, whether the group is folded, the choice, and the model and the
/// effort with whether their lists are open.
#[derive(Default)]
pub struct Components {
	search: TextEdit,
	draft: TextEdit,
	folded: bool,
	choice: usize,
	model: usize,
	models_open: bool,
	effort: usize,
	efforts_open: bool,
}

/// What the stories of the form keep: the text of each field, the switch, and whether the modal is open.
pub struct Form {
	program: TextEdit,
	arguments: TextEdit,
	file: TextEdit,
	timeout: TextEdit,
	verbose: bool,
	open: bool,
}

impl Default for Form {
	fn default() -> Self {
		return Self {
			program: TextEdit::new("/opt/homebrew/bin/pi"),
			arguments: TextEdit::new("--verbose\n--no-color"),
			file: TextEdit::new("--model sonnet"),
			timeout: TextEdit::new("ninety"),
			verbose: true,
			open: true,
		};
	}
}

/// What the story of the list rows keeps: the entry that shows, and the plugin that the person opened last.
#[derive(Default)]
pub struct ListRows {
	entry: usize,
	opened: Option<usize>,
}

pub fn add(playground: Playground<()>) -> Playground<()> {
	return playground.story(side_by_side()).story(list_row()).story(form()).story(modal());
}

/// Entries of a column of pages, the first one current, and rows of plugins with their marks, states and versions.
fn list_row() -> Story<ListRows> {
	return Story::new("Components/List row", ListRows::default, |state, context| {
		let theme = story_theme(context);
		let colors = &theme.colors;
		let spacing = &theme.spacing;

		let entries = ["Plugins", "Appearance"].into_iter().enumerate().map(|(index, title)| {
			return ListRow::new(format!("story/entry/{index}"), title)
				.current(state.entry == index)
				.on_press(move |state: &mut ListRows, _: &mut Tx| state.entry = index)
				.build(theme);
		});

		let entries = col()
			.w(COLUMN_WIDTH)
			.padding(spacing.small)
			.gap(spacing.extra_small)
			.radius(theme.radii.medium)
			.fill(colors.background_sidebar)
			.children(entries);

		let (claude_code, pi) = (fixtures::claude_code(), fixtures::pi());
		let opened = |index: usize| return move |state: &mut ListRows, _: &mut Tx| state.opened = Some(index);

		let plugins = col()
			.w(theme.sizes.panel_width)
			.child(
				ListRow::new("story/claude-code", claude_code.name)
					.mark(claude_code.icon)
					.description("Installed · 2.1.339")
					.note("Built in · 0.1.0")
					.opens_a_page()
					.on_press(opened(0))
					.build(theme),
			)
			.child(el().w_full().h(theme.sizes.divider).fill(colors.border_subtle))
			.child(
				ListRow::new("story/pi", pi.name)
					.mark(pi.icon)
					.description("Needs a sign-in · Run pi in a terminal and sign in")
					.warning(true)
					.note("Built in · 0.1.0")
					.opens_a_page()
					.on_press(opened(1))
					.build(theme),
			);

		return frame(
			theme,
			row()
				.gap(spacing.huge)
				.items_start()
				.child(labelled(theme, "Entries", entries))
				.child(labelled(theme, "Plugins", plugins)),
		);
	});
}

/// The fields of a form: one line, several lines, one read only, one with an error, and a switch.
fn form_fields(theme: &Theme, state: &Form) -> [El; 5] {
	return [
		TextField::line(&state.program, "Program")
			.description(Some("The program that Jade starts for the agent"))
			.action(Some(Button::quiet("Reset").build(theme).key("story/reset")))
			.on_edit(|state: &mut Form| &mut state.program)
			.build(theme)
			.key("story/program"),
		TextField::lines(&state.arguments, "Arguments", 2)
			.description(Some("One argument per line"))
			.on_edit(|state: &mut Form| &mut state.arguments)
			.build(theme)
			.key("story/arguments"),
		TextField::line(&state.file, "Read only")
			.note(Some("Set in the configuration file"))
			.read_only(true)
			.on_edit(|state: &mut Form| &mut state.file)
			.build(theme)
			.key("story/read-only"),
		TextField::line(&state.timeout, "Timeout")
			.error(Some("Enter a whole number"))
			.on_edit(|state: &mut Form| &mut state.timeout)
			.build(theme)
			.key("story/invalid"),
		Switch::new("Verbose", state.verbose)
			.description(Some("Log every request to the agent"))
			.on_toggle(|state: &mut Form| state.verbose = !state.verbose)
			.build(theme)
			.key("story/switch"),
	];
}

fn form() -> Story<Form> {
	return Story::new("Components/Form", Form::default, |state, context| {
		let theme = story_theme(context);

		return frame(
			theme,
			col()
				.w(theme.sizes.modal_width)
				.gap(theme.spacing.extra_large)
				.children(form_fields(theme, state)),
		);
	});
}

fn modal() -> Story<Form> {
	return Story::new("Components/Modal", Form::default, |state, context| {
		let theme = story_theme(context);
		let mut layer = Vec::new();
		let reopen = Button::secondary("Open the modal")
			.on_press(|state: &mut Form, _: &mut Tx| state.open = true)
			.build(theme)
			.key("story/open");

		let entries = ["Form", "Appearance"].map(|title| {
			return ListRow::new(["story/modal/", title].concat(), title)
				.current(title == "Form")
				.build(theme);
		});

		let title = text("Form").font(theme.typography.title).color(theme.colors.text_primary);
		let line = text("Changes apply to sessions that start after them.")
			.font(theme.typography.body)
			.color(theme.colors.text_secondary);

		Modal::new("story/modal", "Settings")
			.open(state.open)
			.entries(entries)
			.header([title])
			.children([line])
			.children(form_fields(theme, state))
			.on_close(|state: &mut Form, _: &mut Tx| state.open = false)
			.build(theme, &mut layer);

		return with_overlays(frame(theme, reopen), layer);
	});
}

/// A component with its name above it.
fn labelled(theme: &Theme, name: &str, component: El) -> El {
	return col()
		.gap(theme.spacing.small)
		.items_start()
		.child(text(name).font(theme.typography.caption).color(theme.colors.text_tertiary))
		.child(component);
}

fn side_by_side() -> Story<Components> {
	return Story::new("Components/Side by side", Components::default, |state, context| {
		let theme = story_theme(context);

		let group = SidebarGroup::new("story/group", "Active", 2)
			.folded(state.folded)
			.on_toggle(|state: &mut Components, _: &mut Tx| state.folded = !state.folded)
			.rows(["Review the Effect 4 upgrade", "Port the file manager to Linux"].map(|title| {
				return text(title)
					.font(theme.typography.body)
					.color(theme.colors.text_primary)
					.px(theme.spacing.small);
			}))
			.build(theme);

		let sidebar = col()
			.w(COLUMN_WIDTH)
			.h(SIDEBAR_HEIGHT)
			.fill(theme.colors.background_sidebar)
			.child(
				Sidebar::new("Sessions")
					.header(text("Personal").font(theme.typography.title).color(theme.colors.text_primary))
					.item(group)
					.build(theme),
			);

		let controls = row()
			.gap(theme.spacing.huge)
			.items_start()
			.child(labelled(
				theme,
				"Button",
				row()
					.gap(theme.spacing.small)
					.child(Button::primary("Start session").build(theme))
					.child(Button::secondary("Add a folder").build(theme))
					.child(Button::danger("Delete").build(theme)),
			))
			.child(labelled(
				theme,
				"IconButton",
				row()
					.gap(theme.spacing.small)
					.child(IconButton::new(&REICON_PLUS, "New session").build(theme))
					.child(IconButton::quiet(&REICON_MORE_H, "Session actions").build(theme)),
			))
			.child(labelled(theme, "Spinner", Spinner::build(theme)));

		let search = SearchField::new(&state.search, "⌘K")
			.on_edit(|state: &mut Components| &mut state.search)
			.build(theme)
			.key("story/search");

		let choices = ChoiceGroup::new("story/choices", "Agent")
			.choices(["Claude Code", "Pi"].into_iter().enumerate().map(|(index, name)| {
				return Choice::new(name, name, state.choice == index)
					.description("Ready")
					.on_select(move |state: &mut Components, _: &mut Tx| state.choice = index);
			}))
			.choices([Choice::new("Codex", "Codex", false).description("Not installed")])
			.build(theme);

		let prompt = PromptField::new(&state.draft, "Ask the agent")
			.on_edit(|state: &mut Components| Some(&mut state.draft))
			.build(theme)
			.key("story/prompt");

		let markdown =
			Markdown::new("story/markdown", "**Markdown** with `code` and a list:\n\n- one\n- two").build(theme);

		let mut layer = Vec::new();

		let models = SelectGroup::new("story/models/agent", "Agent", None).choices(MODELS.into_iter().enumerate().map(
			|(index, name)| {
				return GroupedChoice::new(["story/models/", name].concat(), name, state.model == index)
					.on_select(move |state: &mut Components| state.model = index);
			},
		));

		let unavailable =
			SelectGroup::new("story/models/other", "Other agent", None).unavailable("Not installed", None);

		let model = GroupedSelect::new("story/model", "Model", MODELS[state.model], None)
			.group(models)
			.group(unavailable)
			.open(state.models_open)
			.on_toggle(|state: &mut Components| state.models_open = !state.models_open)
			.on_close(|state: &mut Components| state.models_open = false)
			.build(theme, &mut layer);

		let effort = EffortSlider::new("story/effort", "Effort", &EFFORTS, state.effort)
			.open(state.efforts_open)
			.on_toggle(|state: &mut Components| state.efforts_open = !state.efforts_open)
			.on_close(|state: &mut Components| state.efforts_open = false)
			.on_choose(|state: &mut Components, stop| state.effort = stop)
			.build(theme, &mut layer);

		let body = col()
			.gap(theme.spacing.extra_large)
			.child(controls)
			.child(labelled(theme, "PromptField", col().w(COLUMN_WIDTH).child(prompt)))
			.child(labelled(
				theme,
				"GroupedSelect and EffortSlider",
				row().gap(theme.spacing.small).child(model).child(effort),
			))
			.child(labelled(theme, "Markdown", col().w(COLUMN_WIDTH).child(markdown)))
			.child(labelled(theme, "ChoiceGroup", col().w(COLUMN_WIDTH).child(choices)))
			.child(labelled(theme, "SearchField", col().w(COLUMN_WIDTH).child(search)))
			.child(labelled(theme, "Sidebar and SidebarGroup", sidebar));

		return with_overlays(frame(theme, body), layer);
	});
}
