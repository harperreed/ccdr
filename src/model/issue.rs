// ABOUTME: Issue and detection result structures for contact corruption analysis.
// ABOUTME: Defines types for representing detected problems and their metadata (stub implementation).

use std::path::PathBuf;

/// Placeholder for issue detection results
/// TODO: Implement full issue detection types in later prompts
#[derive(Debug, Clone)]
pub struct IssueStub {
    pub message: String,
    pub file_path: PathBuf,
}

/// Placeholder for issue severity levels
/// TODO: Move to detector module in later prompts
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueSeverityStub {
    Critical,
    High,
    Medium,
    Low,
    Info,
}
