//! Checks of the real agents against the scripts recorded from them.

mod catalog;
mod exercise;
mod record;
mod report;

pub mod command;

pub use catalog::CATALOG;
pub use catalog::RealAgent;
pub use exercise::Exercised;
pub use exercise::Listing;
pub use exercise::Probe;
pub use exercise::exercise;
pub use record::RecordError;
pub use record::record;
pub use report::describe;
pub use report::deviations;
