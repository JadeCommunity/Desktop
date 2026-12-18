//! The Claude Code plugin, built as a WebAssembly component.
//!
//! It declares the agent `claude-code`, reads the version of `claude`, lists
//! the models it offers, and translates between Claude Code's stream-json and
//! the session model of `jade-protocol` (D-0080). The host owns the process: it starts
//! `claude`, passes each line of its output to the driver and writes what
//! the driver returns.
//!
//! The translation lives in [`session::Session`] and does no I/O, so the tests
//! replay recordings of Claude Code through it without a component.

mod action;
mod command;
mod component;
mod configuration;
mod detection;
mod frame;
mod listing;
mod plan;
mod request;
mod session;
mod stop_reason;
mod tool;

#[cfg(test)]
mod tests;
