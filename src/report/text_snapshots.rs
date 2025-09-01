// ABOUTME: Snapshot tests for text report rendering to ensure deterministic output.
// ABOUTME: Uses insta for golden file testing of report formats.

#[cfg(test)]
mod snapshot_tests {
    use super::super::{render_text, Statistics};
    use crate::detector::{AffectedItem, DetectedIssue, IssueSeverity};
    use insta::assert_snapshot;
    use std::path::PathBuf;
    use std::time::Duration;

    fn create_test_statistics() -> Statistics {
        Statistics::new(150, 8, Duration::from_millis(1234))
    }

    fn create_affected_item(
        file: &str,
        card_index: Option<usize>,
        name: Option<&str>,
        email: Option<&str>,
    ) -> AffectedItem {
        AffectedItem {
            file_path: PathBuf::from(file),
            card_index,
            contact_name: name.map(|s| s.to_string()),
            contact_email: email.map(|s| s.to_string()),
        }
    }

    #[test]
    fn test_render_text_no_issues_snapshot() {
        let issues = vec![];
        let stats = create_test_statistics();
        let result = render_text(&issues, &stats, false);

        assert_snapshot!("no_issues", result);
    }

    #[test]
    fn test_render_text_mixed_issues_snapshot() {
        let issues = vec![
            DetectedIssue {
                severity: IssueSeverity::Critical,
                description: "Critical data corruption detected in contact structure".to_string(),
                affected_items: vec![
                    create_affected_item(
                        "contacts/business.vcf",
                        Some(5),
                        Some("John Smith"),
                        Some("john.smith@company.com"),
                    ),
                    create_affected_item(
                        "contacts/business.vcf",
                        Some(7),
                        Some("Jane Doe"),
                        Some("jane.doe@company.com"),
                    ),
                ],
            },
            DetectedIssue {
                severity: IssueSeverity::High,
                description: "Email cross-contamination: 'shared@example.com' is used by multiple contacts with different names".to_string(),
                affected_items: vec![
                    create_affected_item(
                        "personal.vcf",
                        Some(0),
                        Some("Alice Johnson"),
                        Some("shared@example.com"),
                    ),
                    create_affected_item(
                        "personal.vcf",
                        Some(2),
                        Some("Bob Wilson"),
                        Some("shared@example.com"),
                    ),
                ],
            },
            DetectedIssue {
                severity: IssueSeverity::Medium,
                description: "Found 3 duplicate contacts with name 'mike davis' and 2 email(s): mike@work.com, mike.davis@personal.net".to_string(),
                affected_items: vec![
                    create_affected_item(
                        "work_contacts.vcf",
                        Some(12),
                        Some("Mike Davis"),
                        Some("mike@work.com, mike.davis@personal.net"),
                    ),
                    create_affected_item(
                        "personal_backup.vcf",
                        Some(3),
                        Some("Mike Davis"),
                        Some("mike@work.com, mike.davis@personal.net"),
                    ),
                    create_affected_item(
                        "merged_contacts.vcf",
                        Some(45),
                        Some("Mike Davis"),
                        Some("mike@work.com, mike.davis@personal.net"),
                    ),
                ],
            },
            DetectedIssue {
                severity: IssueSeverity::Low,
                description: "Contact has inconsistent name formatting".to_string(),
                affected_items: vec![create_affected_item(
                    "family.vcf",
                    Some(1),
                    Some("mary-jane watson"),
                    Some("mj@family.org"),
                )],
            },
            DetectedIssue {
                severity: IssueSeverity::Info,
                description: "Contact uses outdated vCard version 2.1".to_string(),
                affected_items: vec![create_affected_item(
                    "old_contacts.vcf",
                    Some(0),
                    Some("Legacy Contact"),
                    Some("legacy@oldformat.com"),
                )],
            },
        ];

        let stats = create_test_statistics();
        let result = render_text(&issues, &stats, false);

        assert_snapshot!("mixed_issues_no_recommendations", result);
    }

    #[test]
    fn test_render_text_mixed_issues_with_recommendations_snapshot() {
        let issues = vec![
            DetectedIssue {
                severity: IssueSeverity::Critical,
                description: "Severe data corruption in contact metadata".to_string(),
                affected_items: vec![create_affected_item(
                    "corrupted.vcf",
                    Some(0),
                    Some("Corrupted Contact"),
                    Some("corrupt@data.bad"),
                )],
            },
            DetectedIssue {
                severity: IssueSeverity::High,
                description: "Invalid email format causes parsing errors".to_string(),
                affected_items: vec![create_affected_item(
                    "invalid.vcf",
                    Some(2),
                    Some("Test User"),
                    Some("not-an-email"),
                )],
            },
            DetectedIssue {
                severity: IssueSeverity::Medium,
                description: "Duplicate contact entries detected".to_string(),
                affected_items: vec![
                    create_affected_item(
                        "dup1.vcf",
                        Some(0),
                        Some("Duplicate"),
                        Some("dup@test.com"),
                    ),
                    create_affected_item(
                        "dup2.vcf",
                        Some(0),
                        Some("Duplicate"),
                        Some("dup@test.com"),
                    ),
                ],
            },
        ];

        let stats = create_test_statistics();
        let result = render_text(&issues, &stats, true);

        assert_snapshot!("mixed_issues_with_recommendations", result);
    }
}
