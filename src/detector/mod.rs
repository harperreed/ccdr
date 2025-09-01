// ABOUTME: Detection engine and rule system for identifying contact corruption and quality issues.
// ABOUTME: Provides async trait-based rule execution with severity-based issue reporting.

pub mod engine;
pub mod rules;

pub use engine::*;
pub use rules::*;
