use super::exercise::Exercised;
use super::exercise::Probe;
use crate::client::Event;
use crate::client::TurnRecord;
use crate::script::Script;
use crate::script::Step;
use agent_client_protocol::v1::schema::SessionUpdate;
use std::collections::BTreeMap;

/// The lines that say what a real agent did.
///
/// `script` is the recording the prompts came from. A turn that ends differently from its
/// recording is reported.
#[must_use]
pub fn describe(exercised: &Exercised, script: &Script) -> Vec<String> {
	let conversation = &exercised.conversation;
	let mut lines = Vec::new();

	let agent = conversation.initialize.agent_info.as_ref();
	lines.push(format!(
		"initialize: ok, {}",
		agent.map_or_else(
			|| "the agent does not name itself".to_owned(),
			|agent| return format!("{} {}", agent.name, agent.version)
		)
	));

	for (index, turn) in conversation.turns.iter().enumerate() {
		lines.push(describe_turn(index, turn, script));
	}

	lines.push(match &exercised.listing {
		Probe::NotAdvertised => "session/list: not advertised".to_owned(),
		Probe::Failed(message) => format!("session/list: failed, {message}"),
		Probe::Done(listing) => format!(
			"session/list: {} session(s) in the folder, the session of this run is {}",
			listing.count,
			if listing.session.is_some() { "listed" } else { "not listed" }
		),
	});

	lines.push(match &exercised.replay {
		Probe::NotAdvertised => "session/load: not advertised".to_owned(),
		Probe::Failed(message) => format!("session/load: failed, {message}"),
		Probe::Done(replay) => {
			format!("session/load: replay of {} update(s), {}", replay.len(), count_kinds(replay.iter()))
		}
	});

	return lines;
}

/// What the agent does differently from D-0041. Empty when it behaves as the decision expects.
#[must_use]
pub fn deviations(exercised: &Exercised) -> Vec<String> {
	let mut deviations = Vec::new();

	match &exercised.listing {
		Probe::NotAdvertised => deviations.push("does not advertise session/list".to_owned()),
		Probe::Failed(message) => deviations.push(format!("session/list fails: {message}")),
		Probe::Done(listing) if listing.session.is_none() => {
			deviations.push("does not list the session it just made".to_owned());
		}
		Probe::Done(_) => {}
	}

	match &exercised.replay {
		Probe::NotAdvertised => deviations.push("does not advertise session/load".to_owned()),
		Probe::Failed(message) => deviations.push(format!("session/load fails: {message}")),
		Probe::Done(replay) if replay.is_empty() => deviations.push("session/load replays nothing".to_owned()),
		Probe::Done(_) => {}
	}

	return deviations;
}

/// The name of an update's kind, as in the `sessionUpdate` field.
#[must_use]
pub fn update_kind(update: &SessionUpdate) -> String {
	let value = serde_json::to_value(update).unwrap_or_default();

	return value["sessionUpdate"].as_str().unwrap_or("unknown").to_owned();
}

fn describe_turn(index: usize, turn: &TurnRecord, script: &Script) -> String {
	let number = index + 1;

	let stop_reason = match &turn.result {
		Ok(stop_reason) => stop_reason,
		Err(message) => return format!("prompt {number}: failed, {message}"),
	};

	let updates = turn.events.iter().filter_map(|event| {
		return match event {
			Event::Update(update) => Some(update),
			Event::Permission(_) => None,
		};
	});

	let permissions = turn
		.events
		.iter()
		.filter(|event| return matches!(event, Event::Permission(_)))
		.count();

	let mut line =
		format!("prompt {number}: {stop_reason:?}, {} permission request(s), {}", permissions, count_kinds(updates));

	if let Some(recorded) = script.turns.get(index) {
		let recorded_permissions = recorded
			.steps
			.iter()
			.filter(|step| return matches!(step, Step::Permission(_)))
			.count();

		if recorded_permissions != permissions {
			line = format!("{line}; the recording has {recorded_permissions} permission request(s)");
		}
	}

	return line;
}

fn count_kinds<'a>(updates: impl Iterator<Item = &'a SessionUpdate>) -> String {
	let mut counts: BTreeMap<String, usize> = BTreeMap::new();

	for update in updates {
		*counts.entry(update_kind(update)).or_default() += 1;
	}

	if counts.is_empty() {
		return "no updates".to_owned();
	}

	return counts
		.iter()
		.map(|(kind, count)| return format!("{kind}: {count}"))
		.collect::<Vec<_>>()
		.join(", ");
}
