//! Stories for the main `rune-kit` components, built with the kit of Jade's theme.

use rune::Playground;
use rune::Story;
use rune::TextEdit;
use rune::Tx;
use rune::col;
use rune::row;
use rune::text;
use rune_kit::Badge;
use rune_kit::BadgeVariant;
use rune_kit::Button;
use rune_kit::ButtonVariant;
use rune_kit::Callout;
use rune_kit::Card;
use rune_kit::Checkbox;
use rune_kit::ControlSize;
use rune_kit::Divider;
use rune_kit::Keybind;
use rune_kit::Progress;
use rune_kit::RadioGroup;
use rune_kit::RadioItem;
use rune_kit::SegmentedControl;
use rune_kit::Slider;
use rune_kit::Spinner;
use rune_kit::Switch;
use rune_kit::TextInput;
use rune_kit::shell::Sidebar;
use rune_kit::shell::SidebarRow;

use super::context::frame;
use super::context::story_theme;

pub fn add(playground: Playground<()>) -> Playground<()> {
	return playground
		.story(buttons())
		.story(button_sizes())
		.story(switch())
		.story(checkbox())
		.story(radio_group())
		.story(slider())
		.story(segmented_control())
		.story(text_input())
		.story(callouts())
		.story(badges())
		.story(progress())
		.story(card())
		.story(sidebar());
}

fn buttons() -> Story<()> {
	return Story::new(
		"Controls/Buttons",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let kit = theme.kit();
			let mut variants = row().gap(theme.spacing.medium).flex_wrap();

			for (label, variant) in [
				("Neutral", ButtonVariant::Neutral),
				("Contrast", ButtonVariant::Contrast),
				("Submit", ButtonVariant::Submit),
				("Outline", ButtonVariant::Outline),
				("Danger", ButtonVariant::Danger),
				("Warning", ButtonVariant::Warning),
				("Ghost", ButtonVariant::Ghost),
				("Loading", ButtonVariant::Loading),
			] {
				variants = variants.child(Button::new(label).variant(variant).build(kit));
			}

			return frame(theme, variants);
		},
	);
}

fn button_sizes() -> Story<()> {
	return Story::new(
		"Controls/Button sizes",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let kit = theme.kit();
			let mut sizes = row().gap(theme.spacing.medium).items_center();

			for (label, size) in [
				("Mini", ControlSize::Mini),
				("Small", ControlSize::Small),
				("Regular", ControlSize::Regular),
				("Large", ControlSize::Large),
			] {
				sizes = sizes.child(Button::new(label).control_size(size).build(kit));
			}

			return frame(theme, sizes);
		},
	);
}

fn switch() -> Story<bool> {
	return Story::new(
		"Controls/Switch",
		|| true,
		|on, context| {
			let theme = story_theme(context);
			let switch = Switch::new(*on)
				.label("Notify when a session waits")
				.on_toggle(|on: &mut bool| *on = !*on)
				.build(theme.kit())
				.key("story/switch");

			return frame(theme, switch);
		},
	);
}

fn checkbox() -> Story<bool> {
	return Story::new(
		"Controls/Checkbox",
		|| false,
		|checked, context| {
			let theme = story_theme(context);
			let checkbox = Checkbox::new(*checked)
				.label("Ask before running commands")
				.description("Applies to every project.")
				.on_toggle(|checked: &mut bool| *checked = !*checked)
				.build(theme.kit());

			return frame(theme, checkbox);
		},
	);
}

fn radio_group() -> Story<usize> {
	return Story::new(
		"Controls/Radio group",
		|| 0,
		|picked, context| {
			let theme = story_theme(context);
			let mut group = RadioGroup::new().label("Summary");

			for (index, label) in ["Every turn", "When a session settles", "Never"].into_iter().enumerate() {
				group = group
					.item(RadioItem::new(label, *picked == index).on_select(move |picked: &mut usize| *picked = index));
			}

			return frame(theme, group.build(theme.kit()));
		},
	);
}

fn slider() -> Story<f32> {
	return Story::new(
		"Controls/Slider",
		|| 60.0,
		|volume, context| {
			let theme = story_theme(context);
			let slider = Slider::new("volume", *volume)
				.range(0.0..=100.0)
				.label("Volume")
				.value_text(format!("{volume:.0}%"))
				.on_change(|volume: &mut f32, value, _| *volume = value)
				.build(theme.kit());

			return frame(theme, row().w(320.0).child(slider));
		},
	);
}

fn segmented_control() -> Story<usize> {
	return Story::new(
		"Controls/Segmented control",
		|| 0,
		|picked, context| {
			let theme = story_theme(context);
			let control = SegmentedControl::new(&["Single column", "Side surfaces", "Focus"], Some(*picked))
				.label("Layout")
				.fit()
				.on_pick(|picked: &mut usize, index: usize, _: &mut Tx| *picked = index)
				.build(theme.kit());

			return frame(theme, control);
		},
	);
}

fn text_input() -> Story<TextEdit> {
	return Story::new(
		"Inputs/Text input",
		|| TextEdit::new("Prototype the session screen"),
		|edit, context| {
			let theme = story_theme(context);
			let input = TextInput::new(edit)
				.placeholder("Name the session")
				.on_edit(|edit: &mut TextEdit| edit)
				.build(theme.kit());

			return frame(theme, row().w(320.0).child(input));
		},
	);
}

fn callouts() -> Story<()> {
	return Story::new(
		"Feedback/Callouts",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let kit = theme.kit();
			let callouts = col()
				.w(520.0)
				.gap(theme.spacing.small)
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
				);

			return frame(theme, callouts);
		},
	);
}

fn badges() -> Story<()> {
	return Story::new(
		"Feedback/Badges",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let kit = theme.kit();
			let badges = row()
				.gap(theme.spacing.large)
				.items_center()
				.child(Badge::new("Working").build(kit))
				.child(Badge::new("3").variant(BadgeVariant::Subtle).build(kit))
				.child(Keybind::new(&["⌘", "K"]).build(kit))
				.child(Spinner::new().build(kit));

			return frame(theme, badges);
		},
	);
}

fn progress() -> Story<()> {
	return Story::new(
		"Feedback/Progress",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let progress = Progress::new(Some(0.6)).label("Build").show_value().build(theme.kit());

			return frame(theme, row().w(320.0).child(progress));
		},
	);
}

fn card() -> Story<()> {
	return Story::new(
		"Containers/Card",
		|| (),
		|(), context| {
			let theme = story_theme(context);
			let kit = theme.kit();
			let card = Card::new()
				.title("Card title", None)
				.description("Small supporting text.")
				.accent(theme.colors.accent)
				.action(Button::new("Action").build(kit))
				.build(kit);

			let body = col()
				.w(420.0)
				.gap(theme.spacing.large)
				.child(card)
				.child(Divider::horizontal().build(kit))
				.child(
					text("Text under a divider.")
						.font(theme.typography.body)
						.color(theme.colors.text_secondary),
				);

			return frame(theme, body);
		},
	);
}

fn sidebar() -> Story<usize> {
	return Story::new(
		"Shell/Sidebar",
		|| 0,
		|selected, context| {
			let theme = story_theme(context);
			let kit = theme.kit();
			let mut rows = Sidebar::new().label("Pages").inset(theme.spacing.small);

			for (index, label) in ["Working", "Active", "Settled"].into_iter().enumerate() {
				let row = SidebarRow::new(label)
					.selected(*selected == index)
					.on_select(move |selected: &mut usize, _: &mut Tx| *selected = index)
					.build(kit)
					.key(["sidebar/", label].concat());

				rows = rows.child(row);
			}

			let sidebar = col()
				.w(220.0)
				.fill(theme.colors.background_sidebar)
				.padding(theme.spacing.small)
				.child(rows.build(kit));

			return frame(theme, sidebar);
		},
	);
}
