//! The lists of sessions, agents, projects and plugin settings of a profile
//! (D-0082).
//!
//! A [`List`] starts from what the host returns for its list method and
//! follows the updates of its topic (D-0083). The rules, which a
//! [`Keeper`](keeper::Keeper) applies to recorded updates in the tests:
//!
//! - The library subscribes to the topic first and then asks for the list, so
//!   that no update falls between the two. Updates that arrive before the list
//!   wait for it, and the ones the list already holds are dropped.
//! - An update applies when its sequence number follows the last one. An older
//!   one is ignored. A number that skips one means an update went missing: the
//!   library does not apply it, keeps the entries, and starts again from a new
//!   snapshot, with [`ListStatus::Loading`] in the meantime.
//! - A snapshot, as the host sends when a subscription starts without a
//!   sequence number, replaces the whole list whatever its sequence number.
//!   After a reconnect to the same run of the host, the connection resumes the
//!   subscription and the list continues. After a host restart, each list
//!   starts again and replaces its entries with the new snapshot (D-0081), so
//!   no entry of the old run stays.
//!
//! A list has no UI code. A caller reads it, or waits for a change on a
//! [`tokio::sync::watch::Receiver`] from [`List::watch`].

pub use self::entry::Change;
pub use self::entry::Entry;
pub use self::entry::ListError;
pub use self::entry::Loaded;
pub use self::list::List;
pub use self::listing::ListStatus;
pub use self::listing::Listing;
pub use self::profile::ProfileLists;

mod entry;
mod keeper;
mod list;
mod listing;
mod profile;
mod task;

#[cfg(test)]
mod tests;
