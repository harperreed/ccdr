// ABOUTME: JSON report formatting for contact corruption detection results.
// ABOUTME: Provides structured JSON output with schema versioning and round-trip serialization.

use crate::detector::{DetectedIssue, IssueSeverity};
use crate::report::Statistics;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::io::Write;

/// JSON report schema version for compatibility tracking
const REPORT_SCHEMA_VERSION: &str = "1.0.0";

/// Complete JSON report structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonReport {
    /// Schema version for compatibility
    pub version: String,
    /// Report generation timestamp
    pub timestamp: DateTime<Utc>,
    /// Processing summary statistics
    pub summary: JsonSummary,
    /// List of detected issues
    pub issues: Vec<JsonIssue>,
}

/// Summary statistics in JSON format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonSummary {
    /// Total number of files processed
    pub total_files: usize,
    /// Total number of contacts processed
    pub total_contacts: usize,
    /// Processing time in seconds
    pub processing_time_secs: f64,
    /// Total number of issues found
    pub total_issues: usize,
    /// Issues grouped by severity count
    pub issues_by_severity: JsonSeverityCounts,
}

/// Issue counts by severity level
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonSeverityCounts {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub info: usize,
}

/// JSON representation of a detected issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonIssue {
    /// Issue severity level
    pub severity: String,
    /// Human-readable issue description
    pub description: String,
    /// List of affected items (contacts/files)
    pub affected_items: Vec<JsonAffectedItem>,
}

/// JSON representation of an affected item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonAffectedItem {
    /// Path to the file containing this item
    pub file_path: String,
    /// Optional card index within the file (0-based)
    pub card_index: Option<usize>,
    /// Optional contact name
    pub contact_name: Option<String>,
    /// Optional contact email
    pub contact_email: Option<String>,
}

/// Render issues and statistics as a JSON report
pub fn render_json(issues: &[DetectedIssue], stats: &Statistics) -> crate::Result<JsonReport> {
    render_json_with_timestamp(issues, stats, Utc::now())
}

/// Render issues and statistics as a JSON report with specified timestamp
pub fn render_json_with_timestamp(
    issues: &[DetectedIssue],
    stats: &Statistics,
    timestamp: DateTime<Utc>,
) -> crate::Result<JsonReport> {
    // Count issues by severity
    let mut severity_counts = JsonSeverityCounts {
        critical: 0,
        high: 0,
        medium: 0,
        low: 0,
        info: 0,
    };

    for issue in issues {
        match issue.severity {
            IssueSeverity::Critical => severity_counts.critical += 1,
            IssueSeverity::High => severity_counts.high += 1,
            IssueSeverity::Medium => severity_counts.medium += 1,
            IssueSeverity::Low => severity_counts.low += 1,
            IssueSeverity::Info => severity_counts.info += 1,
        }
    }

    let summary = JsonSummary {
        total_files: stats.total_files,
        total_contacts: stats.total_contacts,
        processing_time_secs: stats.processing_time.as_secs_f64(),
        total_issues: issues.len(),
        issues_by_severity: severity_counts,
    };

    let json_issues: Vec<JsonIssue> = issues
        .iter()
        .map(|issue| JsonIssue {
            severity: severity_to_string(&issue.severity).to_string(),
            description: issue.description.clone(),
            affected_items: issue
                .affected_items
                .iter()
                .map(|item| JsonAffectedItem {
                    file_path: sanitize_file_path(&item.file_path.display().to_string()),
                    card_index: item.card_index,
                    contact_name: item.contact_name.clone(),
                    contact_email: item.contact_email.clone(),
                })
                .collect(),
        })
        .collect();

    Ok(JsonReport {
        version: REPORT_SCHEMA_VERSION.to_string(),
        timestamp,
        summary,
        issues: json_issues,
    })
}

/// Render issues and statistics as a JSON string
pub fn render_json_string(issues: &[DetectedIssue], stats: &Statistics) -> crate::Result<String> {
    let report = render_json(issues, stats)?;
    serde_json::to_string_pretty(&report).map_err(|e| {
        crate::CcdrError::Validation(format!("Failed to serialize JSON report: {}", e))
    })
}

/// Write issues as JSON Lines (one JSON object per line) to a Write sink
pub fn write_jsonl<W: Write>(
    writer: &mut W,
    issues: &[DetectedIssue],
    stats: &Statistics,
) -> crate::Result<()> {
    write_jsonl_with_timestamp(writer, issues, stats, Utc::now())
}

/// Write issues as JSON Lines with specified timestamp
pub fn write_jsonl_with_timestamp<W: Write>(
    writer: &mut W,
    issues: &[DetectedIssue],
    stats: &Statistics,
    timestamp: DateTime<Utc>,
) -> crate::Result<()> {
    // Write summary line first
    let summary_line = serde_json::json!({
        "type": "summary",
        "version": REPORT_SCHEMA_VERSION,
        "timestamp": timestamp,
        "total_files": stats.total_files,
        "total_contacts": stats.total_contacts,
        "processing_time_secs": stats.processing_time.as_secs_f64(),
        "total_issues": issues.len()
    });

    writeln!(writer, "{}", summary_line).map_err(crate::CcdrError::Io)?;

    // Write each issue as a separate JSON line
    for issue in issues {
        let issue_line = serde_json::json!({
            "type": "issue",
            "severity": severity_to_string(&issue.severity),
            "description": issue.description,
            "affected_items": issue.affected_items.iter().map(|item| {
                serde_json::json!({
                    "file_path": sanitize_file_path(&item.file_path.display().to_string()),
                    "card_index": item.card_index,
                    "contact_name": item.contact_name,
                    "contact_email": item.contact_email
                })
            }).collect::<Vec<_>>()
        });

        writeln!(writer, "{}", issue_line).map_err(crate::CcdrError::Io)?;
    }

    Ok(())
}

/// Convert IssueSeverity to string representation (using static strings for performance)
fn severity_to_string(severity: &IssueSeverity) -> &'static str {
    match severity {
        IssueSeverity::Critical => "critical",
        IssueSeverity::High => "high",
        IssueSeverity::Medium => "medium",
        IssueSeverity::Low => "low",
        IssueSeverity::Info => "info",
    }
}

/// Sanitize file path for privacy protection
fn sanitize_file_path(file_path: &str) -> String {
    // Extract only the filename for privacy, unless it's a relative path
    if file_path.starts_with('/') || file_path.contains('\\') {
        // Absolute path - extract filename only
        std::path::Path::new(file_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(file_path)
            .to_string()
    } else {
        // Relative path - keep as-is
        file_path.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detector::{AffectedItem, DetectedIssue, IssueSeverity};
    use std::path::PathBuf;
    use std::time::Duration;

    fn create_test_issue(severity: IssueSeverity, description: &str) -> DetectedIssue {
        DetectedIssue {
            severity,
            description: description.to_string(),
            affected_items: vec![AffectedItem {
                file_path: PathBuf::from("test.vcf"),
                card_index: Some(0),
                contact_name: Some("Test Contact".to_string()),
                contact_email: Some("test@example.com".to_string()),
            }],
        }
    }

    fn create_test_stats() -> Statistics {
        Statistics::new(100, 5, Duration::from_secs(2))
    }

    #[test]
    fn test_render_json_empty_issues() {
        let issues = vec![];
        let stats = create_test_stats();
        let report = render_json(&issues, &stats).unwrap();

        assert_eq!(report.version, "1.0.0");
        assert_eq!(report.summary.total_files, 5);
        assert_eq!(report.summary.total_contacts, 100);
        assert_eq!(report.summary.processing_time_secs, 2.0);
        assert_eq!(report.summary.total_issues, 0);
        assert_eq!(report.issues.len(), 0);
        assert_eq!(report.summary.issues_by_severity.critical, 0);
    }

    #[test]
    fn test_render_json_with_issues() {
        let issues = vec![
            create_test_issue(IssueSeverity::Critical, "Critical issue"),
            create_test_issue(IssueSeverity::High, "High issue"),
            create_test_issue(IssueSeverity::Medium, "Medium issue"),
        ];
        let stats = create_test_stats();
        let report = render_json(&issues, &stats).unwrap();

        assert_eq!(report.issues.len(), 3);
        assert_eq!(report.summary.issues_by_severity.critical, 1);
        assert_eq!(report.summary.issues_by_severity.high, 1);
        assert_eq!(report.summary.issues_by_severity.medium, 1);
        assert_eq!(report.summary.issues_by_severity.low, 0);
        assert_eq!(report.summary.issues_by_severity.info, 0);

        // Check issue content
        assert_eq!(report.issues[0].severity, "critical");
        assert_eq!(report.issues[0].description, "Critical issue");
        assert_eq!(report.issues[0].affected_items.len(), 1);
        assert_eq!(
            report.issues[0].affected_items[0].contact_name,
            Some("Test Contact".to_string())
        );
    }

    #[test]
    fn test_json_round_trip() {
        let issues = vec![create_test_issue(IssueSeverity::High, "Test issue")];
        let stats = create_test_stats();
        let original_report = render_json(&issues, &stats).unwrap();

        // Serialize to JSON string
        let json_string = serde_json::to_string(&original_report).unwrap();

        // Deserialize back
        let deserialized_report: JsonReport = serde_json::from_str(&json_string).unwrap();

        // Compare key fields
        assert_eq!(original_report.version, deserialized_report.version);
        assert_eq!(
            original_report.summary.total_files,
            deserialized_report.summary.total_files
        );
        assert_eq!(
            original_report.issues.len(),
            deserialized_report.issues.len()
        );
        assert_eq!(
            original_report.issues[0].severity,
            deserialized_report.issues[0].severity
        );
        assert_eq!(
            original_report.issues[0].description,
            deserialized_report.issues[0].description
        );
    }

    #[test]
    fn test_render_json_string() {
        let issues = vec![create_test_issue(IssueSeverity::Info, "Info message")];
        let stats = create_test_stats();
        let json_string = render_json_string(&issues, &stats).unwrap();

        // Verify it's valid JSON
        let parsed: serde_json::Value = serde_json::from_str(&json_string).unwrap();
        assert_eq!(parsed["version"], "1.0.0");
        assert_eq!(parsed["summary"]["total_files"], 5);
        assert_eq!(parsed["issues"][0]["severity"], "info");
    }

    #[test]
    fn test_write_jsonl() {
        let issues = vec![
            create_test_issue(IssueSeverity::High, "High priority issue"),
            create_test_issue(IssueSeverity::Low, "Low priority issue"),
        ];
        let stats = create_test_stats();
        let mut buffer = Vec::new();

        write_jsonl(&mut buffer, &issues, &stats).unwrap();

        let output = String::from_utf8(buffer).unwrap();
        let lines: Vec<&str> = output.lines().collect();

        // Should have summary line + 2 issue lines
        assert_eq!(lines.len(), 3);

        // Check summary line
        let summary: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(summary["type"], "summary");
        assert_eq!(summary["total_issues"], 2);

        // Check issue lines
        let issue1: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
        assert_eq!(issue1["type"], "issue");
        assert_eq!(issue1["severity"], "high");
        assert_eq!(issue1["description"], "High priority issue");

        let issue2: serde_json::Value = serde_json::from_str(lines[2]).unwrap();
        assert_eq!(issue2["severity"], "low");
    }

    #[test]
    fn test_severity_to_string() {
        assert_eq!(severity_to_string(&IssueSeverity::Critical), "critical");
        assert_eq!(severity_to_string(&IssueSeverity::High), "high");
        assert_eq!(severity_to_string(&IssueSeverity::Medium), "medium");
        assert_eq!(severity_to_string(&IssueSeverity::Low), "low");
        assert_eq!(severity_to_string(&IssueSeverity::Info), "info");
    }
}
