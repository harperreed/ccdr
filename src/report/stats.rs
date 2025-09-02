// ABOUTME: Statistics collection for tracking scan progress and performance metrics.
// ABOUTME: Provides RunStats for timing operations and converting to final Statistics.

use super::Statistics;
use std::time::{Duration, Instant};

/// Running statistics collector for scan operations
#[derive(Debug, Clone)]
pub struct RunStats {
    /// Total number of files processed
    pub total_files: usize,
    /// Total number of contacts processed
    pub total_contacts: usize,
    /// Start time of the operation
    pub started: Instant,
}

impl RunStats {
    /// Create a new RunStats instance with current timestamp
    pub fn new() -> Self {
        Self {
            total_files: 0,
            total_contacts: 0,
            started: Instant::now(),
        }
    }

    /// Increment file count
    pub fn add_file(&mut self) {
        self.total_files += 1;
    }

    /// Add to contact count
    pub fn add_contacts(&mut self, count: usize) {
        self.total_contacts += count;
    }

    /// Finalize statistics and compute duration
    pub fn finish(self) -> Statistics {
        Statistics::new(
            self.total_contacts,
            self.total_files,
            self.started.elapsed(),
        )
    }

    /// Get current elapsed duration
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
}

impl Default for RunStats {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_run_stats_new() {
        let stats = RunStats::new();
        assert_eq!(stats.total_files, 0);
        assert_eq!(stats.total_contacts, 0);
        assert!(stats.elapsed() < Duration::from_millis(10)); // Should be very small
    }

    #[test]
    fn test_run_stats_default() {
        let stats = RunStats::default();
        assert_eq!(stats.total_files, 0);
        assert_eq!(stats.total_contacts, 0);
    }

    #[test]
    fn test_add_file() {
        let mut stats = RunStats::new();
        stats.add_file();
        stats.add_file();
        assert_eq!(stats.total_files, 2);
    }

    #[test]
    fn test_add_contacts() {
        let mut stats = RunStats::new();
        stats.add_contacts(5);
        stats.add_contacts(3);
        assert_eq!(stats.total_contacts, 8);
    }

    #[test]
    fn test_elapsed_increases() {
        let stats = RunStats::new();
        thread::sleep(Duration::from_millis(1));
        assert!(stats.elapsed() >= Duration::from_millis(1));
    }

    #[test]
    fn test_finish_conversion() {
        let mut run_stats = RunStats::new();
        run_stats.add_file();
        run_stats.add_contacts(10);

        // Small delay to ensure non-zero processing time
        thread::sleep(Duration::from_millis(1));

        let final_stats = run_stats.finish();
        assert_eq!(final_stats.total_files, 1);
        assert_eq!(final_stats.total_contacts, 10);
        assert!(final_stats.processing_time >= Duration::from_millis(1));
    }
}
