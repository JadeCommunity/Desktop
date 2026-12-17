/// Whether an agent is working on a turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TurnState {
	#[default]
	Idle,

	Running,
}

/// The group of the sidebar that a session shows under (D-0069).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionGroup {
	/// No turn is running and the person has not settled the session.
	Active,

	/// A turn is running.
	Working,

	/// The person settled the session.
	Settled,
}

impl SessionGroup {
	/// The groups in the order the sidebar lists them.
	pub const ORDER: [Self; 3] = [Self::Active, Self::Working, Self::Settled];

	/// The words of the interface for the group.
	#[must_use]
	pub const fn title(self) -> &'static str {
		return match self {
			Self::Active => "Active",
			Self::Working => "Working",
			Self::Settled => "Settled",
		};
	}

	/// The key of the group's section in the view.
	#[must_use]
	pub const fn key(self) -> &'static str {
		return match self {
			Self::Active => "group/active",
			Self::Working => "group/working",
			Self::Settled => "group/settled",
		};
	}
}

/// One row of the sidebar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRow {
	/// Names the row among the others. It does not show.
	pub identifier: String,

	pub title: String,

	/// The name of the project the session belongs to.
	pub project: String,

	/// The name of the host the session runs on.
	pub host: String,

	/// The name of the agent that runs the session.
	pub agent: String,

	pub turn: TurnState,

	/// The person settled the session.
	pub settled: bool,

	/// A permission request is pending.
	pub waiting_for_person: bool,
}

impl SessionRow {
	/// The group the row shows under.
	///
	/// A session that waits for the person shows under Active, even while its turn is running,
	/// because the turn cannot go on without the person (D-0069).
	#[must_use]
	pub const fn group(&self) -> SessionGroup {
		if self.settled {
			return SessionGroup::Settled;
		}

		if self.waiting_for_person {
			return SessionGroup::Active;
		}

		return match self.turn {
			TurnState::Running => SessionGroup::Working,
			TurnState::Idle => SessionGroup::Active,
		};
	}
}
