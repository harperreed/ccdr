// ABOUTME: Detection rules for identifying specific contact corruption and quality issues.
// ABOUTME: Each rule implements DetectionRule trait for pluggable rule system.

pub mod duplicates;
pub mod email_cross;
pub mod mismatch;

pub use duplicates::*;
pub use email_cross::*;
pub use mismatch::*;
