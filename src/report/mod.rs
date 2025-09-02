// ABOUTME: Report formatting and rendering functionality for different output formats.
// ABOUTME: Handles conversion of detected issues and statistics into human-readable reports.

use std::time::Duration;

pub mod csv;
pub mod json;
pub mod stats;
pub mod text;

pub use csv::{render_csv_string, write_csv};
pub use json::{render_json, render_json_string, write_jsonl, JsonReport};
pub use stats::RunStats;
pub use text::render_text;

#[cfg(test)]
mod text_snapshots;

/// Statistics collected during the scanning process
#[derive(Debug, Clone)]
pub struct Statistics {
    /// Total number of contacts processed
    pub total_contacts: usize,
    /// Total number of files processed
    pub total_files: usize,
    /// Time taken to process everything
    pub processing_time: Duration,
}

impl Statistics {
    /// Create new statistics
    pub fn new(total_contacts: usize, total_files: usize, processing_time: Duration) -> Self {
        Self {
            total_contacts,
            total_files,
            processing_time,
        }
    }
}
