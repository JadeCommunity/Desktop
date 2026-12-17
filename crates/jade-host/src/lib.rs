//! The Jade host, as a library. The `jade` binary runs it.

pub mod configuration;
pub mod environment;
pub mod plugin;
pub mod socket;
pub mod state;
pub mod status;

#[cfg(test)]
mod test_support;
