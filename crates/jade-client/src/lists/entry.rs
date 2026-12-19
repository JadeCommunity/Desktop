use crate::SubscriptionError;
use jade_protocol::Agent;
use jade_protocol::AgentIdentifier;
use jade_protocol::PluginIdentifier;
use jade_protocol::PluginSettings;
use jade_protocol::Project;
use jade_protocol::ProjectIdentifier;
use jade_protocol::Session;
use jade_protocol::SessionIdentifier;
use jade_protocol::Topic;
use jade_protocol::Update;
use jade_protocol::method::AgentList;
use jade_protocol::method::Empty;
use jade_protocol::method::Method;
use jade_protocol::method::NoError;
use jade_protocol::method::ProjectList;
use jade_protocol::method::SessionList;
use jade_protocol::method::SettingList;
use thiserror::Error;

/// What a list method returned: the entries, and the sequence number of the
/// topic that they reflect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded<Item> {
	pub entries: Vec<Item>,
	pub sequence: u64,
}

/// What an update does to a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change<Item>
where
	Item: Entry,
{
	/// The entries of the update replace the whole list, as a snapshot does.
	Replace(Vec<Item>),

	/// The entry is new, or replaces the entry with the same key.
	Upsert(Item),

	/// The entry with this key left the list.
	Remove(Item::Key),

	/// The update is not about the entries, as one of a kind that this version
	/// does not know. It still counts in the sequence of the topic.
	Nothing,
}

/// An item of a list that a client keeps: the topic that carries its updates,
/// the method that lists it, and what each kind of update does to the list.
pub trait Entry: Clone + PartialEq + Send + Sync + 'static {
	/// What tells two entries apart.
	type Key: PartialEq + Send;

	/// The method that returns the whole list with a sequence number.
	type ListMethod: Method<Parameters = Empty, Error = NoError, Result: Send>;

	/// The topic whose updates keep the list current.
	const TOPIC: Topic;

	fn key(&self) -> &Self::Key;

	/// Reads the result of [`Entry::ListMethod`].
	fn loaded(result: <Self::ListMethod as Method>::Result) -> Loaded<Self>;

	/// Reads what an update of the topic does to the list.
	fn change(update: Update) -> Change<Self>;
}

impl Entry for Session {
	type Key = SessionIdentifier;
	type ListMethod = SessionList;

	const TOPIC: Topic = Topic::Index;

	fn key(&self) -> &Self::Key {
		return &self.identifier;
	}

	fn loaded(result: <Self::ListMethod as Method>::Result) -> Loaded<Self> {
		return Loaded { entries: result.sessions, sequence: result.sequence };
	}

	fn change(update: Update) -> Change<Self> {
		return match update {
			Update::IndexSession(session) => Change::Upsert(session),
			Update::IndexSessionRemoved(removed) => Change::Remove(removed.session),
			Update::IndexSnapshot(snapshot) => Change::Replace(snapshot.sessions),
			_ => Change::Nothing,
		};
	}
}

impl Entry for Agent {
	type Key = AgentIdentifier;
	type ListMethod = AgentList;

	const TOPIC: Topic = Topic::Agents;

	fn key(&self) -> &Self::Key {
		return &self.identifier;
	}

	fn loaded(result: <Self::ListMethod as Method>::Result) -> Loaded<Self> {
		return Loaded { entries: result.agents, sequence: result.sequence };
	}

	fn change(update: Update) -> Change<Self> {
		return match update {
			Update::Agent(agent) => Change::Upsert(agent),
			Update::AgentsSnapshot(snapshot) => Change::Replace(snapshot.agents),
			_ => Change::Nothing,
		};
	}
}

impl Entry for Project {
	type Key = ProjectIdentifier;
	type ListMethod = ProjectList;

	const TOPIC: Topic = Topic::Projects;

	fn key(&self) -> &Self::Key {
		return &self.identifier;
	}

	fn loaded(result: <Self::ListMethod as Method>::Result) -> Loaded<Self> {
		return Loaded { entries: result.projects, sequence: result.sequence };
	}

	fn change(update: Update) -> Change<Self> {
		return match update {
			Update::Project(project) => Change::Upsert(project),
			Update::ProjectRemoved(removed) => Change::Remove(removed.project),
			Update::ProjectsSnapshot(snapshot) => Change::Replace(snapshot.projects),
			_ => Change::Nothing,
		};
	}
}

impl Entry for PluginSettings {
	type Key = PluginIdentifier;
	type ListMethod = SettingList;

	const TOPIC: Topic = Topic::Settings;

	fn key(&self) -> &Self::Key {
		return &self.plugin;
	}

	fn loaded(result: <Self::ListMethod as Method>::Result) -> Loaded<Self> {
		return Loaded { entries: result.plugins, sequence: result.sequence };
	}

	fn change(update: Update) -> Change<Self> {
		return match update {
			Update::SettingsPlugin(settings) => Change::Upsert(settings),
			Update::SettingsSnapshot(snapshot) => Change::Replace(snapshot.plugins),
			_ => Change::Nothing,
		};
	}
}

/// Why a list stopped following the host.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ListError {
	/// The subscription to the topic ended, as when the host refuses the topic.
	#[error("the subscription to the topic ended: {0}")]
	Subscription(#[from] SubscriptionError),

	/// The host did not return the list.
	#[error("the host did not return the list: {0}")]
	Request(String),
}
