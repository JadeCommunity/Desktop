use jade_client::AskKey;
use jade_protocol::PermissionOptionKind;
use jade_protocol::PermissionRequest;
use jade_protocol::SessionSnapshot;
use rune::El;
use rune::Tx;
use rune::col;
use rune::icon;
use rune::row;
use rune::text;

use crate::components::Button;
use crate::icons::generated::REICON_ALERT_CIRCLE_FILLED;
use crate::shell::Answer;
use crate::shell::AnswerDelivery;
use crate::shell::ShellState;
use crate::theme::Theme;

/// What the agent of the open session asks the person, between the plan and the composer, where the person acts: a
/// card for each permission request that waits, in the order the agent asked (D-0028). Nothing when nothing waits.
pub fn asks(state: &ShellState, snapshot: &SessionSnapshot, theme: &Theme) -> Option<El> {
	if snapshot.permission_requests.is_empty() {
		return None;
	}

	let cards = snapshot
		.permission_requests
		.iter()
		.map(|request| return permission_card(state, request, theme));

	return Some(col().key("asks").w_full().gap(theme.spacing.small).children(cards));
}

/// A permission request: what the agent wants to do, and a button for each option it offers, in its order. The first
/// option that allows is the primary one.
fn permission_card(state: &ShellState, request: &PermissionRequest, theme: &Theme) -> El {
	let key = AskKey::Permission(request.identifier.clone());
	let delivery = state.asks.get(&key).map(|form| return &form.delivery);
	let can_send = delivery.is_none_or(AnswerDelivery::can_send);
	let prefix = ["permission/", request.identifier.as_str()].concat();

	let primary = request.options.iter().position(|option| {
		return matches!(option.kind, PermissionOptionKind::AllowOnce | PermissionOptionKind::AllowAlways);
	});

	let buttons = request.options.iter().enumerate().map(|(index, option)| {
		let answer = Answer::Permission { request: request.identifier.clone(), option: option.identifier.clone() };

		return button(option.name.as_str(), primary == Some(index))
			.disabled(!can_send)
			.on_press(move |state: &mut ShellState, _: &mut Tx| state.answer(answer.clone()))
			.build()
			.key([prefix.as_str(), "/", option.identifier.as_str()].concat());
	});

	let actions = row().w_full().gap(theme.spacing.small).items_center().children(buttons);

	return card(&prefix, "Permission", &request.title, theme)
		.child(actions)
		.children(delivery.and_then(|delivery| return delivery_line(&prefix, delivery, theme)));
}

/// A button of an answer, on the accent when it is the primary one.
fn button(label: &str, primary: bool) -> Button {
	if primary {
		return Button::primary(label);
	}

	return Button::secondary(label);
}

/// The frame of an ask: the mark of a session that waits, what kind of ask it is, and what the agent asks.
fn card(key: &str, kind: &str, title: &str, theme: &Theme) -> El {
	let colors = &theme.colors;

	let header = row()
		.w_full()
		.gap(theme.spacing.small)
		.items_center()
		.child(
			icon(&REICON_ALERT_CIRCLE_FILLED, theme.sizes.row_icon)
				.color(colors.warning.foreground)
				.a11y_hidden(),
		)
		.child(text(kind).font(theme.typography.caption).color(colors.text_secondary));

	return col()
		.key(key)
		.role("group")
		.label([kind, ": ", title].concat())
		.w_full()
		.fill(colors.background_surface)
		.border(theme.sizes.divider, colors.border_default)
		.radius(theme.radii.large)
		.padding(theme.spacing.medium)
		.gap(theme.spacing.small)
		.child(header)
		.child(
			text(title)
				.key([key, "/title"].concat())
				.wrap()
				.font(theme.typography.body_emphasis)
				.color(colors.text_primary),
		);
}

/// A line under the buttons about the answer of this window: that it is on its way, or that the host did not take it
/// and why.
fn delivery_line(key: &str, delivery: &AnswerDelivery, theme: &Theme) -> Option<El> {
	let colors = &theme.colors;
	let line = |words: String, suffix: &str| {
		return text(words).key([key, suffix].concat()).wrap().font(theme.typography.caption);
	};

	return match delivery {
		AnswerDelivery::Sending => Some(line("Sending".to_owned(), "/sending").color(colors.text_tertiary)),
		AnswerDelivery::Refused(refusal) => Some(
			line(["Not sent: ", refusal.words.as_str()].concat(), "/not-sent")
				.role("alert")
				.color(colors.danger.foreground),
		),
		AnswerDelivery::Editing | AnswerDelivery::Sent => None,
	};
}
