//! The Jade desktop application.
//!
//! `theme` holds Jade's design tokens and the `rune-kit` theme built from them.
//! `playground` registers stories for Rune's Playground that show the tokens and the main
//! `rune-kit` components in that theme. It is compiled only with the `playground` feature.

#[cfg(feature = "playground")]
pub mod playground;
pub mod theme;
