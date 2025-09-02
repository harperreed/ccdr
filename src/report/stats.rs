// ABOUTME: Statistics collection for tracking scan progress and performance metrics.
// ABOUTME: Provides RunStats for timing operations and converting to final Statistics.

use std::time::{Duration, Instant};

use super::Statistics;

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

    /// Increment file count (with overflow protection)
    pub fn add_file(&mut self) {
        self.total_files = self.total_files.saturating_add(1);
    }

    /// Add to contact count (with overflow protection)
    ///
    /// Adding 0 contacts is allowed and has no effect.
    pub fn add_contacts(&mut self, count: usize) {
        self.total_contacts = self.total_contacts.saturating_add(count);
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

    #[test]
    fn test_run_stats_new_and_default() {
        let stats1 = RunStats::new();
        let stats2 = RunStats::default();

        // Both should initialize with zeros
        assert_eq!(stats1.total_files, 0);
        assert_eq!(stats1.total_contacts, 0);
        assert_eq!(stats2.total_files, 0);
        assert_eq!(stats2.total_contacts, 0);

        // Both should have non-zero elapsed time (but don't assert specific values)
        let elapsed1 = stats1.elapsed();
        let elapsed2 = stats2.elapsed();
        assert!(elapsed1 >= Duration::ZERO);
        assert!(elapsed2 >= Duration::ZERO);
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
    fn test_add_contacts_zero() {
        let mut stats = RunStats::new();
        stats.add_contacts(0);
        assert_eq!(stats.total_contacts, 0);

        stats.add_contacts(5);
        stats.add_contacts(0);
        assert_eq!(stats.total_contacts, 5);
    }

    #[test]
    fn test_overflow_protection() {
        let mut stats = RunStats::new();

        // Set to near max value to test overflow protection
        stats.total_files = usize::MAX - 1;
        stats.add_file();
        assert_eq!(stats.total_files, usize::MAX);

        // This should saturate, not overflow
        stats.add_file();
        assert_eq!(stats.total_files, usize::MAX);

        // Test contacts overflow protection
        stats.total_contacts = usize::MAX - 5;
        stats.add_contacts(10);
        assert_eq!(stats.total_contacts, usize::MAX);
    }

    #[test]
    fn test_elapsed_time_monotonic() {
        let stats = RunStats::new();
        let first_elapsed = stats.elapsed();

        // Small delay to ensure time passes
        thread::sleep(Duration::from_millis(1));

        let second_elapsed = stats.elapsed();

        // Second reading should be >= first (monotonic)
        assert!(second_elapsed >= first_elapsed);
    }

    #[test]
    fn test_finish_conversion() {
        let mut run_stats = RunStats::new();
        run_stats.add_file();
        run_stats.add_contacts(10);

        let final_stats = run_stats.finish();

        // Verify data is correctly transferred
        assert_eq!(final_stats.total_files, 1);
        assert_eq!(final_stats.total_contacts, 10);

        // Verify processing time is reasonable (non-negative, not excessive)
        assert!(final_stats.processing_time >= Duration::ZERO);
        assert!(final_stats.processing_time < Duration::from_secs(1)); // Should be very quick
    }

    #[test]
    fn test_large_numbers() {
        let mut stats = RunStats::new();

        // Add large numbers to test normal operation
        stats.add_contacts(1_000_000);
        for _ in 0..1000 {
            stats.add_file();
        }

        assert_eq!(stats.total_files, 1000);
        assert_eq!(stats.total_contacts, 1_000_000);

        let final_stats = stats.finish();
        assert_eq!(final_stats.total_files, 1000);
        assert_eq!(final_stats.total_contacts, 1_000_000);
    }
}
