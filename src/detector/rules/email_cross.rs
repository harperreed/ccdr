// ABOUTME: Email cross-contamination detection rule for identifying shared emails across contacts.
// ABOUTME: Detects when the same email address is used by multiple contacts with different names.

use crate::detector::{AffectedItem, DetectedIssue, DetectionRule, IssueSeverity};
use crate::index::ContactIndex;
use ahash::AHashMap;
use async_trait::async_trait;

/// Detection rule for email cross-contamination
///
/// This rule identifies cases where the same normalized email address
/// is associated with multiple contacts that have different display names.
/// This often indicates data corruption or improper contact merging.
pub struct EmailCrossContaminationRule;

impl EmailCrossContaminationRule {
    /// Create a new email cross-contamination detection rule
    pub fn new() -> Self {
        Self
    }
}

impl Default for EmailCrossContaminationRule {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl DetectionRule for EmailCrossContaminationRule {
    fn id(&self) -> &str {
        "email-cross-contamination"
    }

    async fn detect(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
        let mut issues = Vec::new();

        // Check each email with multiple contacts for name conflicts
        for (email, contact_refs) in &index.by_email {
            if contact_refs.len() <= 1 {
                continue; // Skip emails with only one contact
            }

            let mut names_seen = AHashMap::new();
            let mut affected_items = Vec::new();

            // Collect all display names for this email
            for contact_ref in contact_refs {
                // Validate ContactRef before using it
                if !index.is_valid_ref(*contact_ref) {
                    continue;
                }

                if let Some(contact) = index.get_contact(*contact_ref) {
                    let display_name = contact
                        .display_name()
                        .unwrap_or_else(|| "Unknown".to_string())
                        .to_lowercase();

                    // Track which contacts have each normalized name
                    names_seen
                        .entry(display_name.clone())
                        .or_insert_with(Vec::new)
                        .push(contact);

                    // Create affected item for this contact - use original email if available
                    let original_email = contact
                        .communications
                        .emails
                        .first()
                        .map(|e| e.value.clone())
                        .unwrap_or_else(|| email.clone());

                    affected_items.push(AffectedItem {
                        file_path: contact.source.file_path.clone(),
                        card_index: Some(contact.source.card_index),
                        contact_name: contact.display_name(),
                        contact_email: Some(original_email),
                    });
                }
            }

            // If we have multiple distinct names for the same email, it's cross-contamination
            if names_seen.len() > 1 {
                // Sort names for deterministic output
                let mut name_list: Vec<String> = names_seen.keys().cloned().collect();
                name_list.sort();

                let description = format!(
                    "Email '{}' is shared by {} contacts with different names: {}",
                    email,
                    affected_items.len(),
                    name_list.join(", ")
                );

                issues.push(DetectedIssue {
                    severity: IssueSeverity::High,
                    description,
                    affected_items,
                });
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
    async fn test_email_cross_contamination_rule_id() {
        let rule = EmailCrossContaminationRule::new();
        assert_eq!(rule.id(), "email-cross-contamination");
    }

    #[tokio::test]
    async fn test_email_cross_contamination_rule_default() {
        let rule = EmailCrossContaminationRule::default();
        assert_eq!(rule.id(), "email-cross-contamination");
    }

    #[tokio::test]
    async fn test_no_cross_contamination_empty_index() {
        let rule = EmailCrossContaminationRule::new();
        let index = ContactIndex::new();

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_no_cross_contamination_unique_emails() {
        let rule = EmailCrossContaminationRule::new();
        let mut index = ContactIndex::new();

        // Add contacts with unique emails
        let contact1 =
            create_test_contact("Alice Johnson", "alice@example.com", "contacts1.vcf", 0);
        let contact2 = create_test_contact("Bob Smith", "bob@example.com", "contacts1.vcf", 1);

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_email_cross_contamination_detected() {
        let rule = EmailCrossContaminationRule::new();
        let mut index = ContactIndex::new();

        // Add two contacts with different names but same email
        let contact1 =
            create_test_contact("Alice Johnson", "shared@example.com", "contacts1.vcf", 0);
        let contact2 = create_test_contact("Bob Smith", "shared@example.com", "contacts2.vcf", 0);

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert_eq!(issue.severity, IssueSeverity::High);
        assert!(issue.description.contains("shared@example.com"));
        assert!(issue.description.contains("alice johnson"));
        assert!(issue.description.contains("bob smith"));
        assert_eq!(issue.affected_items.len(), 2);

        // Verify affected items contain correct information
        let affected_emails: Vec<_> = issue
            .affected_items
            .iter()
            .filter_map(|item| item.contact_email.as_ref())
            .collect();
        assert!(affected_emails
            .iter()
            .all(|&email| email == "shared@example.com"));

        let affected_names: Vec<_> = issue
            .affected_items
            .iter()
            .filter_map(|item| item.contact_name.as_ref())
            .collect();
        assert!(affected_names.contains(&&"Alice Johnson".to_string()));
        assert!(affected_names.contains(&&"Bob Smith".to_string()));
    }

    #[tokio::test]
    async fn test_same_name_same_email_no_issue() {
        let rule = EmailCrossContaminationRule::new();
        let mut index = ContactIndex::new();

        // Add two contacts with same name and same email (duplicate, but not cross-contamination)
        let contact1 =
            create_test_contact("Alice Johnson", "alice@example.com", "contacts1.vcf", 0);
        let contact2 =
            create_test_contact("Alice Johnson", "alice@example.com", "contacts2.vcf", 0);

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        // Should be 0 because both contacts have the same normalized name
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_multiple_cross_contamination_scenarios() {
        let rule = EmailCrossContaminationRule::new();
        let mut index = ContactIndex::new();

        // First cross-contamination: shared1@example.com
        index.add(create_test_contact(
            "Alice Johnson",
            "shared1@example.com",
            "file1.vcf",
            0,
        ));
        index.add(create_test_contact(
            "Bob Smith",
            "shared1@example.com",
            "file2.vcf",
            0,
        ));

        // Second cross-contamination: shared2@example.com
        index.add(create_test_contact(
            "Charlie Brown",
            "shared2@example.com",
            "file3.vcf",
            0,
        ));
        index.add(create_test_contact(
            "Diana Prince",
            "shared2@example.com",
            "file4.vcf",
            0,
        ));

        // Unique email (should not trigger issue)
        index.add(create_test_contact(
            "Eve Adams",
            "eve@example.com",
            "file5.vcf",
            0,
        ));

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 2);

        // Both issues should be High severity
        assert!(issues
            .iter()
            .all(|issue| issue.severity == IssueSeverity::High));

        // Each issue should affect exactly 2 contacts
        assert!(issues.iter().all(|issue| issue.affected_items.len() == 2));

        // Check that the correct emails are mentioned
        let descriptions: Vec<_> = issues.iter().map(|issue| &issue.description).collect();
        assert!(descriptions
            .iter()
            .any(|desc| desc.contains("shared1@example.com")));
        assert!(descriptions
            .iter()
            .any(|desc| desc.contains("shared2@example.com")));
    }

    #[tokio::test]
    async fn test_case_insensitive_name_matching() {
        let rule = EmailCrossContaminationRule::new();
        let mut index = ContactIndex::new();

        // Add contacts with same name but different case (should not trigger cross-contamination)
        let contact1 = create_test_contact("alice johnson", "test@example.com", "file1.vcf", 0);
        let contact2 = create_test_contact("Alice Johnson", "test@example.com", "file2.vcf", 0);
        let contact3 = create_test_contact("ALICE JOHNSON", "test@example.com", "file3.vcf", 0);

        index.add(contact1);
        index.add(contact2);
        index.add(contact3);

        let issues = rule.detect(&index).await.unwrap();
        // Should be 0 because all names normalize to the same value
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_deterministic_output_ordering() {
        let rule = EmailCrossContaminationRule::new();
        let mut index = ContactIndex::new();

        // Add contacts with names that would be in different order if unsorted
        let contact1 = create_test_contact("Zoe Wilson", "shared@example.com", "file1.vcf", 0);
        let contact2 = create_test_contact("Alice Johnson", "shared@example.com", "file2.vcf", 0);
        let contact3 = create_test_contact("Bob Smith", "shared@example.com", "file3.vcf", 0);

        index.add(contact1);
        index.add(contact2);
        index.add(contact3);

        // Run detection multiple times to ensure consistent output
        let issues1 = rule.detect(&index).await.unwrap();
        let issues2 = rule.detect(&index).await.unwrap();
        let issues3 = rule.detect(&index).await.unwrap();

        assert_eq!(issues1.len(), 1);
        assert_eq!(issues2.len(), 1);
        assert_eq!(issues3.len(), 1);

        // All runs should produce identical descriptions (names sorted alphabetically)
        let desc1 = &issues1[0].description;
        let desc2 = &issues2[0].description;
        let desc3 = &issues3[0].description;

        assert_eq!(desc1, desc2);
        assert_eq!(desc2, desc3);

        // Names should be in alphabetical order in the description
        assert!(desc1.contains("alice johnson, bob smith, zoe wilson"));
    }

    #[tokio::test]
    async fn test_contacts_without_display_names() {
        let rule = EmailCrossContaminationRule::new();
        let mut index = ContactIndex::new();

        // Create contact without display name
        let id = ContactId::from_strs(&["no-name", "test@example.com"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 2)),
        };

        let contact_no_name = Contact {
            id,
            source,
            identity: ContactIdentity::default(), // No name
            communications: Communications {
                emails: vec![Email {
                    value: "test@example.com".to_string(),
                    normalized: normalize_email("test@example.com"),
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

        let contact_with_name =
            create_test_contact("Alice Johnson", "test@example.com", "file2.vcf", 0);

        index.add(contact_no_name);
        index.add(contact_with_name);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert_eq!(issue.severity, IssueSeverity::High);
        assert!(issue.description.contains("unknown")); // Contacts without names use "Unknown"
        assert!(issue.description.contains("alice johnson"));
    }
}
