//! The Pi plugin: it declares the Pi agent, reads the version of its program,
//! and translates Pi's RPC mode into the session model (D-0080).
//!
//! Pi runs as `pi --mode rpc` and speaks JSON records, one for each line, on
//! standard input and output. The [`driver`] translates those records and
//! does no I/O: the host owns the process. [`detection`] decides whether the
//! installed version is supported. The `component` module is the thin layer
//! that exposes both to the host as a WebAssembly component.

mod component;
pub mod detection;
pub mod driver;
