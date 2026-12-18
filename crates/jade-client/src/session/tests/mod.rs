//! Tests of the state of a session. The rules run on recorded updates, the
//! recordings of Claude Code and Pi replay through them, and the scenarios run
//! a client against a host that sends what a test script says, as the tests of
//! the lists do.

mod host;
mod keeper;
mod recordings;
mod scenarios;
mod support;
