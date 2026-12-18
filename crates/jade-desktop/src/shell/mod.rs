//! The shell of the desktop application: a sidebar with the sessions of the profile grouped by
//! state, and a main area.
//!
//! The views draw `ShellState`, plain data that this crate owns. `crate::host` fills the state of the
//! connection. Until the lists of `jade-client` fill the rest (T-0018), fixtures do in the stories and the tests.

mod application;
mod connection;
mod project;
mod session;
mod state;
mod view;

#[cfg(any(test, feature = "playground"))]
pub mod fixtures;

#[cfg(test)]
mod tests;

pub use application::application;
pub use connection::ConnectionState;
pub use project::Project;
pub use session::SessionGroup;
pub use session::SessionRow;
pub use session::TurnState;
pub use state::ShellState;
pub use view::view;
