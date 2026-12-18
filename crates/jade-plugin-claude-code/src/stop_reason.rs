use crate::frame::ResultFrame;
use jade_protocol::StopReason;

/// Why the turn ended, from the result frame that closes it. Nothing stands
/// for a turn that failed and that Claude Code did not explain.
pub fn stop_reason(result: &ResultFrame) -> Option<StopReason> {
	let terminal = result.terminal_reason.as_deref();
	let stop = result.stop_reason.as_deref();
	let subtype = result.subtype.as_deref();

	if matches!(terminal, Some("aborted_streaming" | "aborted_tools")) {
		return Some(StopReason::Cancelled);
	}

	if stop == Some("refusal") {
		return Some(StopReason::Refused);
	}

	let reached_limit = matches!(stop, Some("max_tokens" | "model_context_window_exceeded"))
		|| matches!(terminal, Some("max_turns" | "blocking_limit" | "prompt_too_long"))
		|| matches!(subtype, Some("error_max_turns" | "error_max_budget_usd"));

	if reached_limit {
		return Some(StopReason::LimitReached);
	}

	if result.is_error {
		return None;
	}

	return Some(StopReason::TurnEnded);
}
