//! The end of a turn.

use super::Session;
use crate::action::Action;
use crate::frame::ResultFrame;
use crate::stop_reason::stop_reason;
use jade_protocol::Cost;
use jade_protocol::Update;
use jade_protocol::Usage;
use jade_protocol::UsageUpdate;

impl Session {
	/// The `result` frame closes the turn. A `result` that no prompt asked for,
	/// as after a turn that ended already, closes nothing.
	pub(super) fn on_result(&mut self, frame: &ResultFrame) -> Vec<Action> {
		if !self.turn_running {
			return Vec::new();
		}

		self.close_turn();

		let mut actions = Vec::new();

		if let Some(usage) = self.usage(frame) {
			actions.push(Action::Emit(Update::SessionUsage(UsageUpdate { session: self.identifier.clone(), usage })));
		}

		actions.push(Action::EndTurn(stop_reason(frame)));

		return actions;
	}

	/// What the session used, as far as Claude Code says it. Nothing stands for
	/// a result that says nothing about it.
	fn usage(&self, frame: &ResultFrame) -> Option<Usage> {
		let usage = Usage {
			used_tokens: self.context_tokens,
			context_window: frame.model_usage.values().filter_map(|usage| return usage.context_window).max(),
			cost: frame
				.total_cost_usd
				.map(|amount| return Cost { amount, currency: "USD".to_owned() }),
		};

		if usage == Usage::default() {
			return None;
		}

		return Some(usage);
	}
}
