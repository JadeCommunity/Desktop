use jade_protocol::Session;
use jade_protocol::SessionState;

/// The name of the host that every row shows, until hosts have names (D-0019).
pub const LOCAL_HOST: &str = "Local";

/// What a session without a title is called, until its agent gives it one.
const UNTITLED: &str = "New session";

/// The title of `session`, as the interface shows it.
#[must_use]
pub fn session_title(session: &Session) -> &str {
	return session.title.as_deref().unwrap_or(UNTITLED);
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

	/// The group that `session` shows under.
	///
	/// A session that waits for the person shows under Active, even while its turn is running,
	/// because the turn cannot go on without the person (D-0069). A state that this version does not know shows
	/// under Active too.
	#[must_use]
	pub const fn of(session: &Session) -> Self {
		return match session.state {
			SessionState::Settled => Self::Settled,
			_ if session.waiting_for_person => Self::Active,
			SessionState::Working => Self::Working,
			SessionState::Active | SessionState::Unknown(_) => Self::Active,
		};
	}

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
