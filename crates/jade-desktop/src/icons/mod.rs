//! The icons that the desktop application draws (D-0090).
//!
//! `generated` holds one `Icon` of Rune for each icon that `icons.toml` lists, written by `devenv tasks run
//! desktop:icons` from pinned releases of Iconify JSON. `swap` draws the Reicon equivalent of each glyph of
//! rune-kit. Nothing here reads the network or npm.

// The task writes this file in its own layout, and rustfmt would rewrite every line of it.
#[rustfmt::skip]
pub mod generated;
mod swap;

#[cfg(test)]
mod tests;

pub use swap::KEPT_GLYPHS;
pub use swap::SWAPPED_GLYPHS;
pub use swap::install;
