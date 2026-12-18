//! The status of the agents that plugins declare (T-0013).
//!
//! For each agent: whether its program is on the host's PATH, its version,
//! whether it is signed in, and whether its plugin supports the version
//! (D-0043, D-0044, D-0080).
//!
//! [`AgentStatuses`] detects the agents, keeps the list, and tells clients
//! through the topic `agents` when an agent changes (D-0083).
//! [`add_agent_methods`] serves `agent/list` and `agent/refresh` and that
//! topic on the socket.

pub use self::methods::add_agent_methods;
pub use self::statuses::AgentStatuses;

mod detection;
mod methods;
mod statuses;

#[cfg(test)]
mod tests;
