use jade_protocol::MessageIdentifier;
use jade_protocol::SessionSnapshot;
use jade_protocol::StopReason;
use jade_protocol::Timestamp;
use jade_protocol::ToolCall;
use jade_protocol::ToolCallStatus;
use jade_protocol::TranscriptMessage;
use jade_protocol::TurnState;
use jade_protocol::TurnTimes;
use rune::El;
use rune::Icon;
use rune::Tx;
use rune::col;
use rune::el;
use rune::icon;
use rune::row;
use rune::text;

use crate::components::DiffCard;
use crate::components::Markdown;
use crate::components::Spinner;
use crate::icons::generated::REICON_ALERT_CIRCLE_FILLED;
use crate::icons::generated::REICON_CHECK;
use crate::icons::generated::REICON_CHEVRON_DOWN;
use crate::icons::generated::REICON_CHEVRON_RIGHT;
use crate::icons::generated::REICON_MINUS;
use crate::icons::generated::REICON_X_CIRCLE;
use crate::shell::OpenSession;
use crate::shell::ShellState;
use crate::shell::Step;
use crate::shell::TurnView;
use crate::shell::duration_words;
use crate::shell::is_running;
use crate::shell::prompt_text;
use crate::shell::times_of;
use crate::shell::turns;
use crate::theme::Theme;

/// The turns of the transcript, each a prompt and what the agent did after it. The tool calls and the thinking of a
/// turn fold under one line that says how long the turn worked, and its diffs show as cards (D-0069).
pub fn transcript(state: &ShellState, open: &OpenSession, snapshot: &SessionSnapshot, theme: &Theme) -> El {
	let turns = turns(&snapshot.transcript);
	let running = is_running(&snapshot.turn);
	let last = turns.len().saturating_sub(1);

	let mut transcript = col().key("transcript").w_full().gap(theme.spacing.extra_large).children(
		turns
			.iter()
			.enumerate()
			.map(|(index, turn)| return turn_view(state, open, snapshot, turn, running && index == last, theme)),
	);

	if let Some(words) = snapshot.turn.stop_reason.as_ref().and_then(stop_words)
		&& !running
	{
		transcript = transcript.child(
			text(words)
				.key("transcript/stop")
				.font(theme.typography.caption)
				.color(theme.colors.text_tertiary),
		);
	}

	return transcript;
}

/// One turn. `live` says that the agent still works on it.
fn turn_view(
	state: &ShellState,
	open: &OpenSession,
	snapshot: &SessionSnapshot,
	turn: &TurnView<'_>,
	live: bool,
	theme: &Theme,
) -> El {
	let key = turn_key(turn.key());
	let mut column = col().key(key.as_str()).w_full().gap(theme.spacing.medium);

	if let Some(prompt) = turn.prompt {
		column = column.child(prompt_bubble(prompt, theme));
	}

	column = column.children(turn.lead.iter().map(|step| return step_view(step, false, theme)));

	if !turn.work.is_empty() || live {
		let unfolded = open.unfolded.contains(&turn.key().cloned());
		let times = times_of(&snapshot.turn_times, turn.key());
		let live_state = live.then_some(&snapshot.turn.state);

		column = column.child(fold_line(times, turn, live_state, unfolded, state.now, theme));

		if unfolded {
			column = column.child(
				col()
					.key([key.as_str(), "/work"].concat())
					.w_full()
					.pl(theme.spacing.large)
					.gap(theme.spacing.small)
					.children(turn.work.iter().map(|step| return step_view(step, false, theme))),
			);
		}
	}

	for diff in &turn.diffs {
		let identifier = diff.identifier.clone();
		let identifier_mut = diff.identifier.clone();
		let card = DiffCard::new(
			["diff/", diff.identifier.as_str()].concat(),
			move |state: &ShellState| return state.diffs.get(&identifier),
			move |state: &mut ShellState| return state.diffs.get_mut(&identifier_mut),
		);

		column = column.child(card.build(theme, state));
	}

	let last = turn.reply.len().saturating_sub(1);

	return column.children(
		turn.reply
			.iter()
			.enumerate()
			.map(|(index, step)| return step_view(step, live && index == last, theme)),
	);
}

/// The prompt of the person, on the right in a bubble, as they wrote it.
fn prompt_bubble(prompt: &TranscriptMessage, theme: &Theme) -> El {
	let bubble = text(prompt_text(prompt))
		.key(["prompt/", prompt.identifier.as_str()].concat())
		.wrap()
		.shrink()
		.max_w(theme.sizes.prompt_width)
		.padding(theme.spacing.medium)
		.px(theme.spacing.large)
		.fill(theme.colors.background_surface)
		.radius(theme.radii.large)
		.font(theme.typography.body)
		.color(theme.colors.text_primary);

	return row().w_full().justify_end().child(bubble);
}

/// The line that folds the work of a turn: how long it worked and how many tool calls it made, or, while it runs, how
/// long it has worked and the tool call it is on.
fn fold_line(
	times: Option<&TurnTimes>,
	turn: &TurnView<'_>,
	live: Option<&TurnState>,
	unfolded: bool,
	now: Timestamp,
	theme: &Theme,
) -> El {
	let colors = &theme.colors;
	let (words, detail, mark) = fold_parts(times, turn, live, unfolded, now, theme);

	let label = detail
		.as_ref()
		.map_or_else(|| return words.clone(), |detail| return [words.as_str(), ", ", detail].concat());

	let prompt = turn.key().cloned();

	return row()
		.key([turn_key(turn.key()).as_str(), "/fold"].concat())
		.role("button")
		.label(label)
		.expanded(unfolded)
		.min_h(theme.sizes.minimum_target)
		.gap(theme.spacing.small)
		.items_center()
		.on_press(move |state: &mut ShellState, _: &mut Tx| state.toggle_turn(prompt.clone()))
		.child(mark.a11y_hidden())
		.child(
			text(words)
				.font(theme.typography.body)
				.color(colors.text_secondary)
				.a11y_hidden(),
		)
		.children(detail.map(|detail| {
			return text(detail)
				.font(theme.typography.caption)
				.color(colors.text_tertiary)
				.truncate()
				.shrink()
				.a11y_hidden();
		}));
}

/// What the fold line of a turn says, what it adds in quiet type, and its mark: the spinner while the turn runs, the
/// mark of the sidebar while it waits for the person, and otherwise the chevron. `live` is the state of a turn that has
/// not ended. The time comes from the host (T-0060), and a turn without times says only that it worked.
fn fold_parts(
	times: Option<&TurnTimes>,
	turn: &TurnView<'_>,
	live: Option<&TurnState>,
	unfolded: bool,
	now: Timestamp,
	theme: &Theme,
) -> (String, Option<String>, El) {
	let side = theme.sizes.row_icon;

	if live == Some(&TurnState::WaitingForAnswer) {
		let detail = turn.current_tool_call().map(|tool_call| return tool_call.title.clone());
		let mark = icon(&REICON_ALERT_CIRCLE_FILLED, side).color(theme.colors.warning.foreground);

		return ("Waiting for you".to_owned(), detail, mark);
	}

	if live.is_some() {
		let running_for = times.map(|times| return now.0.saturating_sub(times.started_at.0));
		let words = running_for.map_or_else(
			|| return "Working".to_owned(),
			|time| return ["Working for ", &duration_words(time)].concat(),
		);

		let detail = turn.current_tool_call().map(|tool_call| return tool_call.title.clone());

		return (words, detail, el().size(side, side).center().child(Spinner::build(theme)));
	}

	let worked = times.and_then(|times| {
		return times
			.ended_at
			.map(|ended_at| return ended_at.0.saturating_sub(times.started_at.0));
	});

	let words = worked
		.map_or_else(|| return "Worked".to_owned(), |time| return ["Worked for ", &duration_words(time)].concat());

	return (words, tool_call_count(turn), icon(chevron(unfolded), side).color(theme.colors.text_tertiary));
}

/// How many tool calls a turn made, as the fold line says it.
fn tool_call_count(turn: &TurnView<'_>) -> Option<String> {
	return match turn.tool_calls().count() {
		0 => None,
		1 => Some("1 tool call".to_owned()),
		count => Some(format!("{count} tool calls")),
	};
}

/// A step of the agent: its text in Markdown, its thinking in quiet type, or a tool call with how far it got.
fn step_view(step: &Step<'_>, streaming: bool, theme: &Theme) -> El {
	return match step {
		Step::Text { message, index, text } => Markdown::new(step_key(message, *index), *text)
			.streaming(streaming)
			.build(theme),
		Step::Thinking { message, index, text: thinking } => text(*thinking)
			.key(step_key(message, *index))
			.wrap()
			.font(theme.typography.caption)
			.color(theme.colors.text_tertiary),
		Step::ToolCall(tool_call) => tool_call_view(tool_call, theme),
	};
}

fn tool_call_view(tool_call: &ToolCall, theme: &Theme) -> El {
	let colors = &theme.colors;
	let side = theme.sizes.row_icon;
	let slot = el().size(side, side).center();

	let mark = match &tool_call.status {
		ToolCallStatus::Pending | ToolCallStatus::Running => slot.child(Spinner::build(theme)),
		ToolCallStatus::Completed => slot.child(icon(&REICON_CHECK, side).color(colors.text_tertiary)),
		ToolCallStatus::Failed => slot.child(icon(&REICON_X_CIRCLE, side).color(colors.danger.foreground)),
		ToolCallStatus::Cancelled | ToolCallStatus::Unknown(_) => {
			slot.child(icon(&REICON_MINUS, side).color(colors.text_tertiary))
		}
	};

	return row()
		.key(["tool/", tool_call.identifier.as_str()].concat())
		.w_full()
		.gap(theme.spacing.small)
		.items_center()
		.child(mark)
		.child(
			text(tool_call.title.as_str())
				.font(theme.typography.body)
				.color(colors.text_secondary)
				.truncate()
				.grow(1.0)
				.shrink(),
		);
}

/// What the interface says under the last turn when it ended before the agent finished it.
const fn stop_words(reason: &StopReason) -> Option<&'static str> {
	return match reason {
		StopReason::LimitReached => Some("The turn reached a limit of the agent"),
		StopReason::Refused => Some("The agent refused to go on"),
		StopReason::Cancelled => Some("You cancelled the turn"),
		StopReason::AgentExited => Some("The agent's process ended during the turn"),
		StopReason::HostStopped => Some("The host stopped during the turn"),
		StopReason::TurnEnded | StopReason::Unknown(_) => None,
	};
}

fn turn_key(prompt: Option<&MessageIdentifier>) -> String {
	return ["turn/", prompt.map_or("start", MessageIdentifier::as_str)].concat();
}

fn step_key(message: &MessageIdentifier, index: usize) -> String {
	return format!("step/{message}/{index}");
}

/// The chevron of a fold line, which points at the work when it shows.
const fn chevron(unfolded: bool) -> &'static Icon {
	if unfolded {
		return &REICON_CHEVRON_DOWN;
	}

	return &REICON_CHEVRON_RIGHT;
}
