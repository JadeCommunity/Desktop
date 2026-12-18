//! The state of a session, built from what the host sends (D-0040, D-0041).
//!
//! A [`LiveSession`] subscribes to the topic of a session and keeps its state
//! current, with no UI code (D-0031). The rules, which a
//! [`SessionKeeper`](keeper::SessionKeeper) applies to recorded updates in
//! the tests:
//!
//! - The host starts a subscription without a sequence number with a snapshot
//!   of the session. The snapshot replaces the state and sets the sequence
//!   number, and the updates that arrived before it apply on top of it.
//! - An update applies when its sequence number follows the last one. An older
//!   one is ignored, so a repeated update changes nothing.
//! - A field that an update leaves out stays as it was. A message or a tool
//!   call is added by its identifier and changed by the next update with that
//!   identifier. A chunk appends to its message. A plan, the configuration
//!   options, the slash commands and the usage are replaced whole.
//! - A number that skips one means an update went missing. The library does
//!   not apply the update, keeps the state, and subscribes again with the last
//!   number that applied. The host sends what is missing, or a snapshot.
//! - After a reconnect to the same run of the host, the connection resumes the
//!   subscription and the session continues. After a host restart the session
//!   starts again and replaces its state with the new snapshot (D-0081).
//!
//! The state keeps the permission requests and the questions that wait for an
//! answer. One that was answered or cancelled leaves it for the reading's
//! `closed`, with the client that answered (D-0097), so that a client can
//! say that another one answered (D-0028).
//!
//! A caller reads the session, or waits for a change on a
//! [`tokio::sync::watch::Receiver`] from [`LiveSession::watch`].

pub use self::ask::Ask;
pub use self::ask::AskKey;
pub use self::live::LiveSession;
pub use self::reading::SessionReading;
pub use self::reading::SessionStatus;

mod apply;
mod ask;
mod keeper;
mod live;
mod reading;
mod task;

#[cfg(test)]
mod tests;
