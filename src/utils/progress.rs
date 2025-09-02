// ABOUTME: Progress reporting utilities using indicatif for terminal output.
// ABOUTME: Provides TTY-aware progress bars with stats formatting capabilities.

use indicatif::{ProgressBar, ProgressStyle};
use std::io::{self, IsTerminal};
use std::time::{Duration, Instant};

/// Progress reporter that shows progress bars when appropriate
pub struct ProgressReporter {
    pub(crate) enabled: bool,
    pub(crate) stats_enabled: bool,
    start_time: Instant,
}

impl ProgressReporter {
    /// Create a new progress reporter
    /// Progress is enabled when stdout is a TTY and quiet is false
    pub fn new(quiet: bool, stats_enabled: bool) -> Self {
        let enabled = !quiet && io::stdout().is_terminal();

        Self {
            enabled,
            stats_enabled,
            start_time: Instant::now(),
        }
    }

    /// Create a progress bar for file scanning
    pub fn create_scan_progress(&self, total_files: usize) -> Option<ProgressBar> {
        if !self.enabled {
            return None;
        }

        let pb = ProgressBar::new(total_files as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} files ({eta})")
                .unwrap()
                .progress_chars("#>-"),
        );
        pb.set_message("Scanning files");

        Some(pb)
    }

    /// Finish a progress bar and clean up
    pub fn finish_progress(&self, pb: Option<ProgressBar>) {
        if let Some(pb) = pb {
            pb.finish_with_message("Scan complete");
        }
    }

    /// Print stats summary to stderr if stats are enabled
    pub fn print_stats(&self, total_files: usize, total_contacts: usize) {
        if !self.stats_enabled {
            return;
        }

        let elapsed = self.start_time.elapsed();
        let elapsed_ms = elapsed.as_millis();

        eprintln!(
            "files: {}, contacts: {}, time: {}ms",
            total_files, total_contacts, elapsed_ms
        );
    }
}

/// Format stats for display (unit testable function)
pub fn format_stats(total_files: usize, total_contacts: usize, elapsed: Duration) -> String {
    let elapsed_ms = elapsed.as_millis();
    format!(
        "files: {}, contacts: {}, time: {}ms",
        total_files, total_contacts, elapsed_ms
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_format_stats() {
        let elapsed = Duration::from_millis(1500);
        let result = format_stats(10, 250, elapsed);
        assert_eq!(result, "files: 10, contacts: 250, time: 1500ms");
    }

    #[test]
    fn test_format_stats_zero() {
        let elapsed = Duration::from_millis(0);
        let result = format_stats(0, 0, elapsed);
        assert_eq!(result, "files: 0, contacts: 0, time: 0ms");
    }

    #[test]
    fn test_progress_reporter_creation() {
        // With quiet=true, progress should be disabled
        let reporter = ProgressReporter::new(true, false);
        assert!(!reporter.enabled);

        // With quiet=false but stats disabled
        let reporter = ProgressReporter::new(false, false);
        assert!(!reporter.stats_enabled);

        // With stats enabled
        let reporter = ProgressReporter::new(false, true);
        assert!(reporter.stats_enabled);
    }

    #[test]
    fn test_progress_bar_creation() {
        // When progress disabled (quiet mode), should return None
        let reporter = ProgressReporter::new(true, false);
        let pb = reporter.create_scan_progress(10);
        assert!(pb.is_none());
    }

    #[test]
    fn test_finish_progress_with_none() {
        let reporter = ProgressReporter::new(true, false);
        // Should not panic when called with None
        reporter.finish_progress(None);
    }
}
