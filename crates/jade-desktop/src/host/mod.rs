//! The connection of the application to the local host (T-0046, D-0086).
//!
//! `HostConnection` connects through `jade-client` when the application opens. When no host answers
//! the first attempt, it starts one with a `HostLauncher`, and the launcher of the application is
//! `HostProcess`: `jade serve` from the `jade` binary that ships with the application, detached,
//! so the host keeps running after the application quits. The state of the connection that the shell
//! draws follows the client's state, plus what became of the host that the application started. The client goes to
//! `crate::controller`, which makes every request of the window.

mod connection;
mod failure;
mod launcher;
mod log;
mod process;
mod progress;

#[cfg(test)]
pub(crate) mod tests;

pub use connection::HostConnection;
pub use failure::HostFailure;
pub use launcher::HostLauncher;
pub use log::LOG_FILE_NAME;
pub use log::log_path;
pub use process::HostProcess;

/// The name that the application gives the host at `initialize`. The host stamps the answers given in the window with it,
/// and the other clients show it (D-0097).
pub const CLIENT_NAME: &str = "Jade desktop";
