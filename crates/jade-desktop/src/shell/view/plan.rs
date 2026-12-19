use jade_protocol::Plan;
use jade_protocol::PlanEntryStatus;
use rune::Color;
use rune::El;
use rune::Icon;
use rune::Tx;
use rune::col;
use rune::el;
use rune::icon;
use rune::row;
use rune::text;

use crate::components::Spinner;
use crate::icons::generated::REICON_CHECK;
use crate::icons::generated::REICON_CHEVRON_DOWN;
use crate::icons::generated::REICON_CHEVRON_UP;
use crate::shell::ShellState;
use crate::theme::Theme;

/// The plan of the session, which the agent replaces whole: one line that says how far it got, which unfolds on its
/// steps (D-0069).
pub fn plan(plan: &Plan, unfolded: bool, theme: &Theme) -> El {
	let colors = &theme.colors;
	let done = plan
		.entries
		.iter()
		.filter(|entry| return entry.status == PlanEntryStatus::Completed)
		.count();

	let progress = format!("{done} of {}", plan.entries.len());

	let line = row()
		.key("plan/line")
		.role("button")
		.label(["Plan, ", progress.as_str(), " done"].concat())
		.expanded(unfolded)
		.w_full()
		.h(theme.sizes.control_height)
		.px(theme.spacing.medium)
		.gap(theme.spacing.small)
		.items_center()
		.on_press(|state: &mut ShellState, _: &mut Tx| state.toggle_plan())
		.hover_fill(colors.background_raised)
		.radius(theme.radii.medium)
		.child(
			text("Plan")
				.font(theme.typography.label)
				.color(colors.text_secondary)
				.a11y_hidden(),
		)
		.child(
			text(progress.as_str())
				.font(theme.typography.figures)
				.color(colors.text_tertiary)
				.a11y_hidden(),
		)
		.child(el().grow(1.0))
		.child(
			icon(chevron(unfolded), theme.sizes.spinner)
				.color(colors.text_tertiary)
				.a11y_hidden(),
		);

	let mut card = col()
		.key("plan")
		.w_full()
		.fill(colors.background_surface)
		.border(theme.sizes.divider, colors.border_subtle)
		.radius(theme.radii.large)
		.padding(theme.spacing.extra_small)
		.child(line);

	if unfolded {
		card = card.child(
			col()
				.key("plan/entries")
				.role("list")
				.w_full()
				.px(theme.spacing.medium)
				.pb(theme.spacing.small)
				.gap(theme.spacing.extra_small)
				.children(plan.entries.iter().enumerate().map(|(index, entry)| {
					return row()
						.key(["plan/", index.to_string().as_str()].concat())
						.role("listitem")
						.w_full()
						.gap(theme.spacing.small)
						.items_start()
						.child(mark(&entry.status, theme))
						.child(
							text(entry.content.as_str())
								.wrap()
								.grow(1.0)
								.shrink()
								.font(theme.typography.body)
								.color(entry_color(&entry.status, theme)),
						);
				})),
		);
	}

	return card;
}

/// The mark before a step: a check when it is done, the spinner while the agent works on it, and an empty ring until
/// then.
fn mark(status: &PlanEntryStatus, theme: &Theme) -> El {
	let side = theme.sizes.row_icon;
	let slot = el().size(side, theme.typography.body.line_px()).center();

	return match status {
		PlanEntryStatus::Completed => slot.child(icon(&REICON_CHECK, side).color(theme.colors.text_tertiary)),
		PlanEntryStatus::Running => slot.child(Spinner::build(theme)),
		PlanEntryStatus::Pending | PlanEntryStatus::Unknown(_) => slot.child(
			el().size(theme.sizes.spinner, theme.sizes.spinner)
				.radius(theme.radii.extra_large)
				.border(theme.sizes.divider, theme.colors.border_strong),
		),
	};
}

/// The chevron of the line, which points at the steps when they show.
const fn chevron(unfolded: bool) -> &'static Icon {
	if unfolded {
		return &REICON_CHEVRON_DOWN;
	}

	return &REICON_CHEVRON_UP;
}

/// A step that is done steps back.
fn entry_color(status: &PlanEntryStatus, theme: &Theme) -> Color {
	if *status == PlanEntryStatus::Completed {
		return theme.colors.text_tertiary;
	}

	return theme.colors.text_primary;
}
