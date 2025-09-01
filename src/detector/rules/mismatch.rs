// ABOUTME: Name/email mismatch detection rule using configurable regex patterns.
// ABOUTME: Detects suspicious combinations of names and emails based on user-defined patterns.

use crate::detector::{AffectedItem, DetectedIssue, DetectionRule, IssueSeverity};
use crate::index::ContactIndex;
use ahash::AHashSet;
use async_trait::async_trait;
use regex::Regex;

/// Pattern for detecting name/email mismatches
#[derive(Debug, Clone)]
pub struct MismatchPattern {
    pub id: String,
    pub name_regex: Regex,
    pub email_regex: Regex,
    pub confidence: f32,
    pub description: String,
}

impl MismatchPattern {
    /// Create a new mismatch pattern with compiled regexes
    pub fn new(
        id: String,
        name_pattern: &str,
        email_pattern: &str,
        confidence: f32,
        description: String,
    ) -> crate::Result<Self> {
        // Validate confidence is in reasonable range
        if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
            return Err(crate::error::CcdrError::Config(format!(
                "Confidence must be between 0.0 and 1.0, got: {}",
                confidence
            )));
        }

        let name_regex = Regex::new(name_pattern).map_err(|e| {
            crate::error::CcdrError::Config(format!(
                "Invalid name regex pattern '{}': {}",
                name_pattern, e
            ))
        })?;

        let email_regex = Regex::new(email_pattern).map_err(|e| {
            crate::error::CcdrError::Config(format!(
                "Invalid email regex pattern '{}': {}",
                email_pattern, e
            ))
        })?;

        Ok(Self {
            id,
            name_regex,
            email_regex,
            confidence,
            description,
        })
    }
}

/// Detection rule for name/email mismatches using configurable patterns
pub struct NameEmailMismatchRule {
    patterns: Vec<MismatchPattern>,
}

impl NameEmailMismatchRule {
    /// Create a new name/email mismatch detection rule with the given patterns
    pub fn new(patterns: Vec<MismatchPattern>) -> Self {
        Self { patterns }
    }
}

impl Default for NameEmailMismatchRule {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

#[async_trait]
impl DetectionRule for NameEmailMismatchRule {
    fn id(&self) -> &str {
        "name-email-mismatch"
    }

    async fn detect(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
        let mut issues = Vec::new();
        let mut reported_combinations = AHashSet::new();

        // Iterate contacts first for better performance O(C×E×P) instead of O(P×C×E)
        for contact in index.all_contacts() {
            // Get display name for checking
            let display_name = match contact.display_name() {
                Some(name) => name,
                None => continue, // Skip contacts without names
            };

            // Check each email address for this contact
            for email in &contact.communications.emails {
                // Check all patterns against this contact+email combination
                for pattern in &self.patterns {
                    // Check if both name and email match the pattern
                    if pattern.name_regex.is_match(&display_name)
                        && pattern.email_regex.is_match(&email.normalized)
                    // Use normalized email for consistency
                    {
                        // Create unique key to prevent duplicate issues per contact-pattern combo
                        let combination_key = (contact.id, &pattern.id);
                        if reported_combinations.contains(&combination_key) {
                            continue; // Skip duplicate issue for same contact-pattern
                        }
                        reported_combinations.insert(combination_key);

                        let description = format!(
                            "{} (Pattern: {}, Confidence: {:.1}%)",
                            pattern.description,
                            pattern.id,
                            pattern.confidence * 100.0
                        );

                        let affected_item = AffectedItem {
                            file_path: contact.source.file_path.clone(),
                            card_index: Some(contact.source.card_index),
                            contact_name: Some(display_name.clone()),
                            contact_email: Some(email.value.clone()), // Keep original email for display
                        };

                        issues.push(DetectedIssue {
                            severity: IssueSeverity::High,
                            description,
                            affected_items: vec![affected_item],
                        });
                    }
                }
            }
        }

        Ok(issues)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::ContactIndex;
    use crate::model::{
        Communications, Contact, ContactId, ContactIdentity, ContactMetadata, Email, EmailType,
        NameFields, PropertyBag, SourceInfo, VCardVersion,
    };
    use crate::utils::string::normalize_email;
    use std::path::PathBuf;

    fn create_test_contact(name: &str, email: &str, file_path: &str, card_index: usize) -> Contact {
        let id = ContactId::from_strs(&[name, email]);
        let source = SourceInfo {
            file_path: PathBuf::from(file_path),
            card_index,
            line_range: Some((0, 5)),
        };

        let identity = ContactIdentity {
            full_name: Some(name.to_string()),
            name: Some(NameFields {
                given_names: vec![name.split_whitespace().next().unwrap_or(name).to_string()],
                family_names: vec![name.split_whitespace().nth(1).unwrap_or("").to_string()],
                ..Default::default()
            }),
        };

        let communications = Communications {
            emails: vec![Email {
                value: email.to_string(),
                normalized: normalize_email(email),
                types: vec![EmailType::Work],
                preference: Some(1),
            }],
        };

        Contact {
            id,
            source,
            identity,
            communications,
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 3,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        }
    }

    #[tokio::test]
    async fn test_mismatch_pattern_creation() {
        let pattern = MismatchPattern::new(
            "test-pattern".to_string(),
            r"(?i)mendler",
            r"(?i)engates",
            0.8,
            "Suspicious name/email combination".to_string(),
        )
        .unwrap();

        assert_eq!(pattern.id, "test-pattern");
        assert_eq!(pattern.confidence, 0.8);
        assert!(pattern.name_regex.is_match("Mendler"));
        assert!(pattern.email_regex.is_match("someone@engates.com"));
    }

    #[tokio::test]
    async fn test_mismatch_pattern_invalid_regex() {
        // Invalid name regex
        let result = MismatchPattern::new(
            "test".to_string(),
            r"[invalid",
            r"valid",
            0.5,
            "Test".to_string(),
        );
        assert!(result.is_err());

        // Invalid email regex
        let result = MismatchPattern::new(
            "test".to_string(),
            r"valid",
            r"[invalid",
            0.5,
            "Test".to_string(),
        );
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_mismatch_pattern_invalid_confidence() {
        // Negative confidence
        let result = MismatchPattern::new(
            "test".to_string(),
            r"valid",
            r"valid",
            -0.1,
            "Test".to_string(),
        );
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("between 0.0 and 1.0"));

        // Confidence > 1.0
        let result = MismatchPattern::new(
            "test".to_string(),
            r"valid",
            r"valid",
            1.1,
            "Test".to_string(),
        );
        assert!(result.is_err());

        // NaN confidence
        let result = MismatchPattern::new(
            "test".to_string(),
            r"valid",
            r"valid",
            f32::NAN,
            "Test".to_string(),
        );
        assert!(result.is_err());

        // Infinity confidence
        let result = MismatchPattern::new(
            "test".to_string(),
            r"valid",
            r"valid",
            f32::INFINITY,
            "Test".to_string(),
        );
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_name_email_mismatch_rule_id() {
        let rule = NameEmailMismatchRule::new(vec![]);
        assert_eq!(rule.id(), "name-email-mismatch");
    }

    #[tokio::test]
    async fn test_name_email_mismatch_rule_default() {
        let rule = NameEmailMismatchRule::default();
        assert_eq!(rule.id(), "name-email-mismatch");
    }

    #[tokio::test]
    async fn test_no_patterns_no_issues() {
        let rule = NameEmailMismatchRule::new(vec![]);
        let mut index = ContactIndex::new();

        let contact = create_test_contact("John Doe", "john@example.com", "test.vcf", 0);
        index.add(contact);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_no_matches_no_issues() {
        let pattern = MismatchPattern::new(
            "test-pattern".to_string(),
            r"(?i)smith",
            r"(?i)@company\.com$",
            0.7,
            "Name should not be Smith with company email".to_string(),
        )
        .unwrap();

        let rule = NameEmailMismatchRule::new(vec![pattern]);
        let mut index = ContactIndex::new();

        // Contact that doesn't match the pattern
        let contact = create_test_contact("John Doe", "john@example.com", "test.vcf", 0);
        index.add(contact);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_pattern_match_detected() {
        let pattern = MismatchPattern::new(
            "mendler-engates".to_string(),
            r"(?i)mendler",
            r"(?i)engates",
            0.8,
            "Suspicious Mendler/Engates combination".to_string(),
        )
        .unwrap();

        let rule = NameEmailMismatchRule::new(vec![pattern]);
        let mut index = ContactIndex::new();

        // Contact that matches the pattern
        let contact = create_test_contact("John Mendler", "john@engates.com", "test.vcf", 0);
        index.add(contact);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert_eq!(issue.severity, IssueSeverity::High);
        assert!(issue.description.contains("mendler-engates"));
        assert!(issue.description.contains("80.0%"));
        assert!(issue
            .description
            .contains("Suspicious Mendler/Engates combination"));
        assert_eq!(issue.affected_items.len(), 1);

        let affected_item = &issue.affected_items[0];
        assert_eq!(affected_item.contact_name, Some("John Mendler".to_string()));
        assert_eq!(
            affected_item.contact_email,
            Some("john@engates.com".to_string())
        );
    }

    #[tokio::test]
    async fn test_case_insensitive_matching() {
        let pattern = MismatchPattern::new(
            "test-pattern".to_string(),
            r"(?i)mendler",
            r"(?i)engates",
            0.9,
            "Test case insensitive".to_string(),
        )
        .unwrap();

        let rule = NameEmailMismatchRule::new(vec![pattern]);
        let mut index = ContactIndex::new();

        // Test different case combinations
        let contact1 = create_test_contact("MENDLER John", "test@ENGATES.COM", "file1.vcf", 0);
        let contact2 = create_test_contact("mendler jane", "jane@engates.org", "file2.vcf", 0);

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 2);

        for issue in &issues {
            assert_eq!(issue.severity, IssueSeverity::High);
            assert!(issue.description.contains("90.0%"));
        }
    }

    #[tokio::test]
    async fn test_multiple_patterns() {
        let pattern1 = MismatchPattern::new(
            "pattern1".to_string(),
            r"(?i)mendler",
            r"(?i)engates",
            0.8,
            "Pattern 1 match".to_string(),
        )
        .unwrap();

        let pattern2 = MismatchPattern::new(
            "pattern2".to_string(),
            r"(?i)smith",
            r"(?i)@suspicious\.com$",
            0.9,
            "Pattern 2 match".to_string(),
        )
        .unwrap();

        let rule = NameEmailMismatchRule::new(vec![pattern1, pattern2]);
        let mut index = ContactIndex::new();

        // Contacts that match different patterns
        let contact1 = create_test_contact("John Mendler", "john@engates.com", "file1.vcf", 0);
        let contact2 = create_test_contact("Jane Smith", "jane@suspicious.com", "file2.vcf", 0);
        let contact3 = create_test_contact("Bob Jones", "bob@normal.com", "file3.vcf", 0); // No match

        index.add(contact1);
        index.add(contact2);
        index.add(contact3);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 2);

        // Sort issues by pattern id for stable testing
        let mut issue_descriptions: Vec<String> =
            issues.iter().map(|i| i.description.clone()).collect();
        issue_descriptions.sort();

        assert!(issue_descriptions[0].contains("pattern1"));
        assert!(issue_descriptions[1].contains("pattern2"));
    }

    #[tokio::test]
    async fn test_multiple_emails_per_contact() {
        let pattern = MismatchPattern::new(
            "test-pattern".to_string(),
            r"(?i)mendler",
            r"(?i)engates",
            0.8,
            "Test multiple emails".to_string(),
        )
        .unwrap();

        let rule = NameEmailMismatchRule::new(vec![pattern]);
        let mut index = ContactIndex::new();

        // Create contact with multiple emails, only one matching pattern
        let id = ContactId::from_strs(&["John Mendler", "multiple-emails"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 5)),
        };

        let identity = ContactIdentity {
            full_name: Some("John Mendler".to_string()),
            ..Default::default()
        };

        let communications = Communications {
            emails: vec![
                Email {
                    value: "john@normal.com".to_string(),
                    normalized: normalize_email("john@normal.com"),
                    types: vec![EmailType::Work],
                    preference: Some(1),
                },
                Email {
                    value: "john@engates.com".to_string(),
                    normalized: normalize_email("john@engates.com"),
                    types: vec![EmailType::Home],
                    preference: Some(2),
                },
            ],
        };

        let contact = Contact {
            id,
            source,
            identity,
            communications,
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 3,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        index.add(contact);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1); // Only one issue for the matching email

        let issue = &issues[0];
        assert_eq!(issue.affected_items.len(), 1);
        assert_eq!(
            issue.affected_items[0].contact_email,
            Some("john@engates.com".to_string())
        );
    }

    #[tokio::test]
    async fn test_contacts_without_display_names() {
        let pattern = MismatchPattern::new(
            "test-pattern".to_string(),
            r"(?i)mendler",
            r"(?i)engates",
            0.8,
            "Test no name".to_string(),
        )
        .unwrap();

        let rule = NameEmailMismatchRule::new(vec![pattern]);
        let mut index = ContactIndex::new();

        // Create contact without display name
        let id = ContactId::from_strs(&["no-name", "test@engates.com"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 2)),
        };

        let contact = Contact {
            id,
            source,
            identity: ContactIdentity::default(), // No name
            communications: Communications {
                emails: vec![Email {
                    value: "test@engates.com".to_string(),
                    normalized: normalize_email("test@engates.com"),
                    types: vec![EmailType::Work],
                    preference: Some(1),
                }],
            },
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 1,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        index.add(contact);

        let issues = rule.detect(&index).await.unwrap();
        // Should be 0 because contacts without display names are skipped
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_no_duplicate_issues_per_contact_pattern() {
        let pattern = MismatchPattern::new(
            "test-pattern".to_string(),
            r"(?i)mendler",
            r"(?i)engates",
            0.8,
            "Test duplicate prevention".to_string(),
        )
        .unwrap();

        let rule = NameEmailMismatchRule::new(vec![pattern]);
        let mut index = ContactIndex::new();

        // Create contact with multiple matching emails
        let id = ContactId::from_strs(&["John Mendler", "multiple-matching"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 5)),
        };

        let identity = ContactIdentity {
            full_name: Some("John Mendler".to_string()),
            ..Default::default()
        };

        let communications = Communications {
            emails: vec![
                Email {
                    value: "john@engates.com".to_string(),
                    normalized: normalize_email("john@engates.com"),
                    types: vec![EmailType::Work],
                    preference: Some(1),
                },
                Email {
                    value: "mendler@engates.org".to_string(),
                    normalized: normalize_email("mendler@engates.org"),
                    types: vec![EmailType::Home],
                    preference: Some(2),
                },
            ],
        };

        let contact = Contact {
            id,
            source,
            identity,
            communications,
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 3,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        index.add(contact);

        let issues = rule.detect(&index).await.unwrap();
        // Should be only 1 issue despite 2 matching emails (no duplicates per contact-pattern)
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert_eq!(issue.affected_items.len(), 1);
        assert!(issue.description.contains("test-pattern"));
    }
}
