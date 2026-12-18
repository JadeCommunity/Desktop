use crate::SessionIdentifier;
use std::fmt;
use std::str::FromStr;
use thiserror::Error;

/// The beginning of the name of a session's topic, which the session's
/// identifier follows.
pub const SESSION_TOPIC_PREFIX: &str = "session/";

/// The name of the topic of the index.
pub const INDEX_TOPIC: &str = "index";

/// The name of the topic of the agents.
pub const AGENTS_TOPIC: &str = "agents";

/// The name of the topic of the projects.
pub const PROJECTS_TOPIC: &str = "projects";

/// The name of the topic of the plugin settings.
pub const SETTINGS_TOPIC: &str = "settings";

/// A topic that a client subscribes to (D-0083). Its name is what
/// `subscribe` takes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Topic {
	/// `session/<identifier>`: the updates of one session and its snapshot, with
	/// Jade's identifier of the session.
	Session(SessionIdentifier),

	/// `index`: a session entered the index, changed state or left it.
	Index,

	/// `agents`: the list of agents.
	Agents,

	/// `projects`: the list of projects.
	Projects,

	/// `settings`: the settings of the plugins.
	Settings,
}

impl fmt::Display for Topic {
	fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		return match self {
			Self::Session(session) => write!(formatter, "{SESSION_TOPIC_PREFIX}{session}"),
			Self::Index => formatter.write_str(INDEX_TOPIC),
			Self::Agents => formatter.write_str(AGENTS_TOPIC),
			Self::Projects => formatter.write_str(PROJECTS_TOPIC),
			Self::Settings => formatter.write_str(SETTINGS_TOPIC),
		};
	}
}

/// A name that is not the name of a topic.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{name} is not the name of a topic")]
pub struct UnknownTopicName {
	pub name: String,
}

impl FromStr for Topic {
	type Err = UnknownTopicName;

	fn from_str(name: &str) -> Result<Self, Self::Err> {
		return match name {
			INDEX_TOPIC => Ok(Self::Index),
			AGENTS_TOPIC => Ok(Self::Agents),
			PROJECTS_TOPIC => Ok(Self::Projects),
			SETTINGS_TOPIC => Ok(Self::Settings),
			_ => name
				.strip_prefix(SESSION_TOPIC_PREFIX)
				.filter(|identifier| !identifier.is_empty())
				.map(|identifier| Self::Session(SessionIdentifier::new(identifier)))
				.ok_or_else(|| UnknownTopicName { name: name.to_owned() }),
		};
	}
}
