//! The host's side of the `driver` interface of `wit/host.wit` (D-0080): what
//! the host tells a plugin's driver, and the actions it gets back, checked
//! with the types of `jade-protocol`.

pub use self::action::DriverAction;
pub use self::command::DriverCommand;
pub use self::start::SessionLaunch;
pub use self::start::SessionStart;

pub(super) use self::action::decode_actions;

mod action;
mod command;
mod start;
