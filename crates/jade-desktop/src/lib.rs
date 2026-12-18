//! The Jade desktop application.
//!
//! `host` connects the application to the local host, and starts one when none answers.
//! `theme` holds Jade's design tokens and the `rune-kit` theme built from them.
//! `shell` is the window: a sidebar of sessions grouped by state, and a main area.
//! `playground` registers stories for Rune's Playground that show the tokens and the main
//! `rune-kit` components in that theme. It is compiled only with the `playground` feature.

pub mod host;
#[cfg(feature = "playground")]
pub mod playground;
mod run;
pub mod shell;
pub mod theme;

pub use run::run;
