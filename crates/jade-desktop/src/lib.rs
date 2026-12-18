//! The Jade desktop application.
//!
//! `components` holds Jade's components over the controls of `rune-kit`, which the views use (D-0093).
//! `controller` is the one task that talks to the host for the window, and copies what the host holds into the shell.
//! `host` connects the application to the local host, and starts one when none answers.
//! `icons` holds the Reicon icons that the task `desktop:icons` generates, and draws them in place of the glyphs of `rune-kit`.
//! `theme` holds Jade's design tokens and the `rune-kit` theme built from them.
//! `shell` is the window: a sidebar of sessions grouped by state, and a main area.
//! `playground` registers stories for Rune's Playground that show the tokens and the main
//! `rune-kit` components in that theme. It is compiled only with the `playground` feature.

pub mod components;
pub mod controller;
pub mod host;
pub mod icons;
#[cfg(feature = "playground")]
pub mod playground;
mod run;
pub mod shell;
pub mod theme;

pub use run::run;
