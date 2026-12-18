//! The shell of the desktop application: a sidebar with the sessions of the profile grouped by
//! state, and a main area (D-0091).
//!
//! The views draw `ShellState`, plain data that this crate owns. `crate::host` fills the state of the
//! connection. Until the lists of `jade-client` fill the rest (T-0018), fixtures do in the stories and the tests.

mod age;
mod agent;
mod application;
mod connection;
mod lines;
mod project;
mod session;
mod state;
mod view;

#[cfg(any(test, feature = "playground"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use age::age;
pub use agent::Agent;
pub use application::application;
pub use connection::ConnectionState;
pub use lines::LineCounts;
pub use project::Project;
pub use session::SessionGroup;
pub use session::SessionRow;
pub use session::TurnState;
pub use state::ShellState;
pub use view::view;
