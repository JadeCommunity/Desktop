use jade_protocol::Cost;
use jade_protocol::Usage;

/// What a session used, as the header says it: the tokens in its context and what it cost, as far as the agent
/// reports them. `None` when it reports nothing.
#[must_use]
pub fn usage_words(usage: &Usage) -> Option<String> {
	let tokens = usage.used_tokens.map(|used| {
		return usage.context_window.map_or_else(
			|| return format!("{} tokens", compact(used)),
			|window| return format!("{} of {} tokens", compact(used), compact(window)),
		);
	});

	let parts: Vec<String> = tokens.into_iter().chain(usage.cost.as_ref().map(cost_words)).collect();

	return (!parts.is_empty()).then(|| return parts.join(", "));
}

/// A count in few figures: `950`, `11.6K`, `1M`.
#[must_use]
pub fn compact(count: u64) -> String {
	for (unit, suffix) in [(1_000_000, "M"), (1_000, "K")] {
		if count < unit {
			continue;
		}

		let tenths = count * 10 / unit;
		let (whole, tenth) = (tenths / 10, tenths % 10);

		if tenth == 0 || whole >= 100 {
			return format!("{whole}{suffix}");
		}

		return format!("{whole}.{tenth}{suffix}");
	}

	return count.to_string();
}

/// An amount of money, with the dollar sign for dollars and the code of any other currency after it.
fn cost_words(cost: &Cost) -> String {
	if cost.currency == "USD" {
		return format!("${:.2}", cost.amount);
	}

	return format!("{:.2} {}", cost.amount, cost.currency);
}
