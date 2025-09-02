// ABOUTME: Text report rendering functionality for contact corruption detection results.
// ABOUTME: Produces human-readable ASCII reports with issues grouped by severity.

use crate::detector::{AffectedItem, DetectedIssue, IssueSeverity};
use crate::report::Statistics;
use std::collections::BTreeMap;

/// Render issues and statistics as a human-readable text report
pub fn render_text(
    issues: &[DetectedIssue],
    stats: &Statistics,
    show_recommendations: bool,
) -> String {
    // Pre-allocate capacity for better performance - estimate ~200 chars per issue + base
    let estimated_capacity = 1000 + (issues.len() * 200);
    let mut output = String::with_capacity(estimated_capacity);

    // Header
    output.push_str("=== Contact Corruption Detection Report ===\n\n");

    if issues.is_empty() {
        // Summary statistics for no issues case
        render_summary_no_issues(&mut output, stats);
        output.push_str("\n[✓] No issues detected. All contacts appear to be valid!\n");
        return output;
    }

    // Group issues by severity once for both summary and sections
    let grouped_issues = group_issues_by_severity(issues);

    // Summary statistics with grouped issues
    render_summary_with_issues(&mut output, &grouped_issues, stats);

    // Render issues by severity (Critical -> High -> Medium -> Low -> Info)
    let severity_order = [
        IssueSeverity::Critical,
        IssueSeverity::High,
        IssueSeverity::Medium,
        IssueSeverity::Low,
        IssueSeverity::Info,
    ];

    for severity in &severity_order {
        if let Some(severity_issues) = grouped_issues.get(severity) {
            render_severity_section(&mut output, severity, severity_issues);
        }
    }

    // Optional recommendations
    if show_recommendations {
        render_recommendations(&mut output, &grouped_issues);
    }

    output
}

/// Render summary statistics when no issues are found
fn render_summary_no_issues(output: &mut String, stats: &Statistics) {
    output.push_str("Summary:\n");
    output.push_str(&format!("  Files processed: {}\n", stats.total_files));
    output.push_str(&format!("  Contacts processed: {}\n", stats.total_contacts));
    output.push_str(&format!(
        "  Processing time: {:.2}s\n",
        stats.processing_time.as_secs_f64().max(0.0) // Ensure non-negative
    ));
    output.push_str("  Issues found: 0\n");
    output.push_str("    Critical: 0, High: 0, Medium: 0, Low: 0, Info: 0\n");
}

/// Render summary statistics with pre-grouped issues
fn render_summary_with_issues(
    output: &mut String,
    grouped_issues: &BTreeMap<IssueSeverity, Vec<&DetectedIssue>>,
    stats: &Statistics,
) {
    output.push_str("Summary:\n");
    output.push_str(&format!("  Files processed: {}\n", stats.total_files));
    output.push_str(&format!("  Contacts processed: {}\n", stats.total_contacts));
    output.push_str(&format!(
        "  Processing time: {:.2}s\n",
        stats.processing_time.as_secs_f64().max(0.0) // Ensure non-negative
    ));

    let total_issues: usize = grouped_issues.values().map(|v| v.len()).sum();
    output.push_str(&format!("  Issues found: {}\n", total_issues));

    // Issue counts by severity using pre-grouped data
    let critical_count = grouped_issues
        .get(&IssueSeverity::Critical)
        .map_or(0, |v| v.len());
    let high_count = grouped_issues
        .get(&IssueSeverity::High)
        .map_or(0, |v| v.len());
    let medium_count = grouped_issues
        .get(&IssueSeverity::Medium)
        .map_or(0, |v| v.len());
    let low_count = grouped_issues
        .get(&IssueSeverity::Low)
        .map_or(0, |v| v.len());
    let info_count = grouped_issues
        .get(&IssueSeverity::Info)
        .map_or(0, |v| v.len());

    output.push_str(&format!(
        "    Critical: {}, High: {}, Medium: {}, Low: {}, Info: {}\n",
        critical_count, high_count, medium_count, low_count, info_count
    ));
}

/// Group issues by severity using BTreeMap for consistent ordering
fn group_issues_by_severity(
    issues: &[DetectedIssue],
) -> BTreeMap<IssueSeverity, Vec<&DetectedIssue>> {
    let mut grouped: BTreeMap<IssueSeverity, Vec<&DetectedIssue>> = BTreeMap::new();

    for issue in issues {
        grouped
            .entry(issue.severity.clone())
            .or_default()
            .push(issue);
    }

    // Sort issues within each severity group by description for deterministic output
    for issues_list in grouped.values_mut() {
        issues_list.sort_by(|a, b| a.description.cmp(&b.description));
    }

    grouped
}

/// Render a section for a specific severity level
fn render_severity_section(
    output: &mut String,
    severity: &IssueSeverity,
    issues: &[&DetectedIssue],
) {
    if issues.is_empty() {
        return;
    }

    output.push('\n');
    // Use ASCII-compatible indicators instead of Unicode emojis
    let severity_icon = match severity {
        IssueSeverity::Critical => "[!]",
        IssueSeverity::High => "[H]",
        IssueSeverity::Medium => "[M]",
        IssueSeverity::Low => "[L]",
        IssueSeverity::Info => "[i]",
    };

    let severity_name = match severity {
        IssueSeverity::Critical => "CRITICAL",
        IssueSeverity::High => "HIGH",
        IssueSeverity::Medium => "MEDIUM",
        IssueSeverity::Low => "LOW",
        IssueSeverity::Info => "INFO",
    };

    let header = format!(
        "{} {} Issues ({})",
        severity_icon,
        severity_name,
        issues.len()
    );
    output.push_str(&format!("{}:\n", header));
    // Dynamic separator length based on header
    output.push_str(&format!("{}\n", "=".repeat(header.len() + 1)));

    for (index, issue) in issues.iter().enumerate() {
        output.push_str(&format!("{}. {}\n", index + 1, issue.description));

        // Show affected items
        if !issue.affected_items.is_empty() {
            output.push_str("   Affected items:\n");
            for item in &issue.affected_items {
                render_affected_item(output, item);
            }
        }
        output.push('\n');
    }
}

/// Render details for an affected item
fn render_affected_item(output: &mut String, item: &AffectedItem) {
    output.push_str("     - ");

    // File path - safer handling for edge cases
    if let Some(file_name) = item.file_path.file_name() {
        let file_name_str = file_name.to_string_lossy();
        // Handle empty file names
        if file_name_str.is_empty() {
            output.push_str(&format!("File: {}", item.file_path.display()));
        } else {
            output.push_str(&format!("File: {}", file_name_str));
        }
    } else {
        // Fallback to filename only from full path for privacy
        let display_path = item.file_path.display().to_string();
        let file_part = display_path.split('/').next_back().unwrap_or(&display_path);
        output.push_str(&format!("File: {}", file_part));
    }

    // Card index
    if let Some(card_index) = item.card_index {
        output.push_str(&format!(", Card: {}", card_index + 1)); // 1-based for user display
    }

    // Contact name
    if let Some(ref name) = item.contact_name {
        output.push_str(&format!(", Contact: {}", name));
    }

    // Contact email
    if let Some(ref email) = item.contact_email {
        output.push_str(&format!(", Email: {}", email));
    }

    output.push('\n');
}

/// Render general recommendations based on detected issues
fn render_recommendations(
    output: &mut String,
    grouped_issues: &BTreeMap<IssueSeverity, Vec<&DetectedIssue>>,
) {
    output.push_str("\n=== Recommendations ===\n");

    let has_critical = grouped_issues.contains_key(&IssueSeverity::Critical);
    let has_high = grouped_issues.contains_key(&IssueSeverity::High);
    let has_medium = grouped_issues.contains_key(&IssueSeverity::Medium);
    let has_low = grouped_issues.contains_key(&IssueSeverity::Low);
    let has_info = grouped_issues.contains_key(&IssueSeverity::Info);

    if has_critical {
        output.push_str("* CRITICAL issues require immediate attention to prevent data loss\n");
    }

    if has_high {
        output
            .push_str("* HIGH severity issues indicate data corruption that should be resolved\n");
    }

    if has_medium {
        output.push_str("* MEDIUM issues suggest quality problems that may affect usability\n");
    }

    if has_low {
        output.push_str("* LOW severity issues are suggestions for improvement\n");
    }

    if has_info {
        output.push_str("* INFO level issues are informational notices\n");
    }

    if has_critical || has_high {
        output.push_str("* Consider running with the --repair flag to fix automatically\n");
        output.push_str("* Always backup your data before attempting repairs\n");
    }

    // Note: Removed the impossible condition check for empty grouped_issues
    // since this function is only called when issues exist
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
    fn test_render_text_no_issues() {
        let issues = vec![];
        let stats = create_test_stats();
        let result = render_text(&issues, &stats, false);

        assert!(result.contains("=== Contact Corruption Detection Report ==="));
        assert!(result.contains("Files processed: 5"));
        assert!(result.contains("Contacts processed: 100"));
        assert!(result.contains("Issues found: 0"));
        assert!(result.contains("[✓] No issues detected"));
    }

    #[test]
    fn test_render_text_with_mixed_issues() {
        let issues = vec![
            create_test_issue(IssueSeverity::Critical, "Critical data loss risk"),
            create_test_issue(IssueSeverity::High, "Data corruption detected"),
            create_test_issue(IssueSeverity::Medium, "Quality issue found"),
            create_test_issue(IssueSeverity::Low, "Minor suggestion"),
            create_test_issue(IssueSeverity::Info, "Informational notice"),
        ];
        let stats = create_test_stats();
        let result = render_text(&issues, &stats, false);

        assert!(result.contains("[!] CRITICAL Issues (1)"));
        assert!(result.contains("[H] HIGH Issues (1)"));
        assert!(result.contains("[M] MEDIUM Issues (1)"));
        assert!(result.contains("[L] LOW Issues (1)"));
        assert!(result.contains("[i] INFO Issues (1)"));
        assert!(result.contains("Critical: 1, High: 1, Medium: 1, Low: 1, Info: 1"));
    }

    #[test]
    fn test_render_text_with_recommendations() {
        let issues = vec![
            create_test_issue(IssueSeverity::Critical, "Critical issue"),
            create_test_issue(IssueSeverity::High, "High issue"),
        ];
        let stats = create_test_stats();
        let result = render_text(&issues, &stats, true);

        assert!(result.contains("=== Recommendations ==="));
        assert!(result.contains("CRITICAL issues require immediate attention"));
        assert!(result.contains("HIGH severity issues indicate data corruption"));
        assert!(result.contains("Consider running with the --repair flag"));
        assert!(result.contains("Always backup your data"));
    }

    #[test]
    fn test_group_issues_by_severity() {
        let issues = vec![
            create_test_issue(IssueSeverity::High, "Z issue"),
            create_test_issue(IssueSeverity::Critical, "A issue"),
            create_test_issue(IssueSeverity::High, "A issue"),
        ];

        let grouped = group_issues_by_severity(&issues);

        assert_eq!(grouped.len(), 2);
        assert_eq!(grouped[&IssueSeverity::Critical].len(), 1);
        assert_eq!(grouped[&IssueSeverity::High].len(), 2);

        // Check that issues within severity are sorted by description
        let high_issues = &grouped[&IssueSeverity::High];
        assert_eq!(high_issues[0].description, "A issue");
        assert_eq!(high_issues[1].description, "Z issue");
    }

    #[test]
    fn test_affected_item_rendering() {
        let issue = DetectedIssue {
            severity: IssueSeverity::Medium,
            description: "Test issue with detailed affected item".to_string(),
            affected_items: vec![AffectedItem {
                file_path: PathBuf::from("/path/to/contacts.vcf"),
                card_index: Some(2),
                contact_name: Some("John Doe".to_string()),
                contact_email: Some("john.doe@example.com".to_string()),
            }],
        };

        let issues = vec![issue];
        let stats = create_test_stats();
        let result = render_text(&issues, &stats, false);

        assert!(result.contains("contacts.vcf")); // File name only
        assert!(result.contains("Card: 3")); // 1-based indexing
        assert!(result.contains("Contact: John Doe"));
        assert!(result.contains("Email: john.doe@example.com"));
    }
}
