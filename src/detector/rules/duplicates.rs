// ABOUTME: Duplicate contacts detection rule using structural comparison.
// ABOUTME: Identifies contacts with identical display names and email sets as potential duplicates.

use crate::detector::{AffectedItem, DetectedIssue, DetectionRule, IssueSeverity};
use crate::index::ContactIndex;
use ahash::AHashMap;
use async_trait::async_trait;
use std::collections::BTreeSet;

/// Key for identifying structurally identical contacts
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct DedupKey {
    normalized_name: String,
    normalized_emails: BTreeSet<String>,
}

impl DedupKey {
    /// Create a deduplication key from a contact
    fn from_contact(contact: &crate::model::Contact) -> Option<Self> {
        // Get normalized display name (lowercase + whitespace normalization)
        let normalized_name = contact
            .display_name()
            .unwrap_or_default()
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");

        // If no name, we can't reliably deduplicate
        if normalized_name.is_empty() {
            return None;
        }

        // Collect sorted set of normalized emails
        let normalized_emails: BTreeSet<String> = contact
            .communications
            .emails
            .iter()
            .map(|email| email.normalized.clone())
            .collect();

        // Need at least one email to create a meaningful dedup key
        if normalized_emails.is_empty() {
            return None;
        }

        Some(Self {
            normalized_name,
            normalized_emails,
        })
    }
}

/// Detection rule for duplicate contacts based on structural similarity
pub struct DuplicateContactsRule;

impl DuplicateContactsRule {
    /// Create a new duplicate contacts detection rule
    pub fn new() -> Self {
        Self
    }
}

impl Default for DuplicateContactsRule {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl DetectionRule for DuplicateContactsRule {
    fn id(&self) -> &str {
        "duplicate-contacts"
    }

    async fn detect(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
        let mut dedup_groups: AHashMap<DedupKey, Vec<&crate::model::Contact>> = AHashMap::new();
        let mut issues = Vec::new();

        // Group contacts by their deduplication key
        for contact in index.all_contacts() {
            if let Some(key) = DedupKey::from_contact(contact) {
                dedup_groups.entry(key).or_default().push(contact);
            }
        }

        // Generate issues for groups with multiple contacts
        for (key, contacts) in dedup_groups {
            if contacts.len() > 1 {
                let email_list: Vec<String> = key.normalized_emails.iter().cloned().collect();
                let email_list_str = email_list.join(", ");
                let description = format!(
                    "Found {} duplicate contacts with name '{}' and {} email(s): {}",
                    contacts.len(),
                    key.normalized_name,
                    key.normalized_emails.len(),
                    email_list_str
                );

                let affected_items: Vec<AffectedItem> = contacts
                    .iter()
                    .map(|contact| AffectedItem {
                        file_path: contact.source.file_path.clone(),
                        card_index: Some(contact.source.card_index),
                        contact_name: contact.display_name(),
                        contact_email: Some(
                            contact
                                .communications
                                .emails
                                .iter()
                                .map(|e| e.value.clone())
                                .collect::<Vec<_>>()
                                .join(", "),
                        ),
                    })
                    .collect();

                issues.push(DetectedIssue {
                    severity: IssueSeverity::Medium,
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

    fn create_test_contact(
        name: &str,
        emails: &[&str],
        file_path: &str,
        card_index: usize,
    ) -> Contact {
        let id = ContactId::from_strs(&[name, &emails.join(",")]);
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

        let email_list: Vec<Email> = emails
            .iter()
            .enumerate()
            .map(|(i, &email)| Email {
                value: email.to_string(),
                normalized: normalize_email(email),
                types: vec![EmailType::Work],
                preference: Some((i + 1) as u8),
            })
            .collect();

        let communications = Communications { emails: email_list };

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
    async fn test_duplicate_contacts_rule_id() {
        let rule = DuplicateContactsRule::new();
        assert_eq!(rule.id(), "duplicate-contacts");
    }

    #[tokio::test]
    async fn test_duplicate_contacts_rule_default() {
        let rule = DuplicateContactsRule::default();
        assert_eq!(rule.id(), "duplicate-contacts");
    }

    #[tokio::test]
    async fn test_no_duplicates_empty_index() {
        let rule = DuplicateContactsRule::new();
        let index = ContactIndex::new();

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_no_duplicates_unique_contacts() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        let contact1 = create_test_contact("Alice Johnson", &["alice@example.com"], "file1.vcf", 0);
        let contact2 = create_test_contact("Bob Smith", &["bob@example.com"], "file2.vcf", 0);

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_duplicate_contacts_detected() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Add two identical contacts
        let contact1 = create_test_contact("Alice Johnson", &["alice@example.com"], "file1.vcf", 0);
        let contact2 = create_test_contact("Alice Johnson", &["alice@example.com"], "file2.vcf", 0);

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert_eq!(issue.severity, IssueSeverity::Medium);
        assert!(issue.description.contains("2 duplicate contacts"));
        assert!(issue.description.contains("alice johnson"));
        assert!(issue.description.contains("alice@example.com"));
        assert_eq!(issue.affected_items.len(), 2);
    }

    #[tokio::test]
    async fn test_three_duplicate_contacts() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Add three identical contacts
        let contact1 = create_test_contact("Alice Johnson", &["alice@example.com"], "file1.vcf", 0);
        let contact2 = create_test_contact("Alice Johnson", &["alice@example.com"], "file2.vcf", 0);
        let contact3 = create_test_contact("Alice Johnson", &["alice@example.com"], "file3.vcf", 0);

        index.add(contact1);
        index.add(contact2);
        index.add(contact3);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert_eq!(issue.severity, IssueSeverity::Medium);
        assert!(issue.description.contains("3 duplicate contacts"));
        assert_eq!(issue.affected_items.len(), 3);
    }

    #[tokio::test]
    async fn test_case_insensitive_name_matching() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Add contacts with same name but different cases
        let contact1 = create_test_contact("alice johnson", &["alice@example.com"], "file1.vcf", 0);
        let contact2 = create_test_contact("Alice Johnson", &["alice@example.com"], "file2.vcf", 0);
        let contact3 = create_test_contact("ALICE JOHNSON", &["alice@example.com"], "file3.vcf", 0);

        index.add(contact1);
        index.add(contact2);
        index.add(contact3);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert!(issue.description.contains("3 duplicate contacts"));
        assert!(issue.description.contains("alice johnson")); // Normalized to lowercase
    }

    #[tokio::test]
    async fn test_multiple_emails_sorting() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Add contacts with same name and emails but in different order
        let contact1 = create_test_contact(
            "Alice Johnson",
            &["alice@example.com", "alice.johnson@work.com"],
            "file1.vcf",
            0,
        );
        let contact2 = create_test_contact(
            "Alice Johnson",
            &["alice.johnson@work.com", "alice@example.com"], // Different order
            "file2.vcf",
            0,
        );

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert!(issue.description.contains("2 duplicate contacts"));
        assert!(issue.description.contains("2 email(s)"));
    }

    #[tokio::test]
    async fn test_contacts_without_display_names_skipped() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Create contacts without display names
        let id1 = ContactId::from_strs(&["no-name-1"]);
        let contact1 = Contact {
            id: id1,
            source: SourceInfo {
                file_path: PathBuf::from("file1.vcf"),
                card_index: 0,
                line_range: Some((0, 2)),
            },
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

        let id2 = ContactId::from_strs(&["no-name-2"]);
        let contact2 = Contact {
            id: id2,
            source: SourceInfo {
                file_path: PathBuf::from("file2.vcf"),
                card_index: 0,
                line_range: Some((0, 2)),
            },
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

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        // Should be 0 because contacts without display names are skipped
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_contacts_without_emails_skipped() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Create contacts without emails
        let id1 = ContactId::from_strs(&["Alice Johnson", "no-email-1"]);
        let contact1 = Contact {
            id: id1,
            source: SourceInfo {
                file_path: PathBuf::from("file1.vcf"),
                card_index: 0,
                line_range: Some((0, 2)),
            },
            identity: ContactIdentity {
                full_name: Some("Alice Johnson".to_string()),
                ..Default::default()
            },
            communications: Communications { emails: vec![] }, // No emails
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 1,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        let id2 = ContactId::from_strs(&["Alice Johnson", "no-email-2"]);
        let contact2 = Contact {
            id: id2,
            source: SourceInfo {
                file_path: PathBuf::from("file2.vcf"),
                card_index: 0,
                line_range: Some((0, 2)),
            },
            identity: ContactIdentity {
                full_name: Some("Alice Johnson".to_string()),
                ..Default::default()
            },
            communications: Communications { emails: vec![] }, // No emails
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 1,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        // Should be 0 because contacts without emails are skipped
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_whitespace_normalization() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Add contacts with same name but different whitespace patterns
        let contact1 =
            create_test_contact("Alice  Johnson", &["alice@example.com"], "file1.vcf", 0); // Extra space
        let contact2 =
            create_test_contact(" Alice Johnson ", &["alice@example.com"], "file2.vcf", 0); // Leading/trailing spaces
        let contact3 =
            create_test_contact("Alice\tJohnson", &["alice@example.com"], "file3.vcf", 0); // Tab instead of space

        index.add(contact1);
        index.add(contact2);
        index.add(contact3);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        assert!(issue.description.contains("3 duplicate contacts"));
        assert!(issue.description.contains("alice johnson")); // Normalized to single spaces
    }

    #[tokio::test]
    async fn test_multiple_duplicate_groups() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // First group: Alice Johnson
        let contact1 = create_test_contact("Alice Johnson", &["alice@example.com"], "file1.vcf", 0);
        let contact2 = create_test_contact("Alice Johnson", &["alice@example.com"], "file2.vcf", 0);

        // Second group: Bob Smith
        let contact3 = create_test_contact("Bob Smith", &["bob@example.com"], "file3.vcf", 0);
        let contact4 = create_test_contact("Bob Smith", &["bob@example.com"], "file4.vcf", 0);

        // Unique contact (should not trigger)
        let contact5 =
            create_test_contact("Charlie Brown", &["charlie@example.com"], "file5.vcf", 0);

        index.add(contact1);
        index.add(contact2);
        index.add(contact3);
        index.add(contact4);
        index.add(contact5);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 2);

        // Check that both groups are detected
        let descriptions: Vec<String> = issues.iter().map(|i| i.description.clone()).collect();
        assert!(descriptions
            .iter()
            .any(|desc| desc.contains("alice johnson")));
        assert!(descriptions.iter().any(|desc| desc.contains("bob smith")));

        // Each issue should affect exactly 2 contacts
        assert!(issues.iter().all(|issue| issue.affected_items.len() == 2));
    }

    #[tokio::test]
    async fn test_all_emails_in_affected_items() {
        let rule = DuplicateContactsRule::new();
        let mut index = ContactIndex::new();

        // Add duplicate contacts with multiple emails
        let contact1 = create_test_contact(
            "Alice Johnson",
            &["alice@example.com", "alice.johnson@work.com"],
            "file1.vcf",
            0,
        );
        let contact2 = create_test_contact(
            "Alice Johnson",
            &["alice@example.com", "alice.johnson@work.com"],
            "file2.vcf",
            0,
        );

        index.add(contact1);
        index.add(contact2);

        let issues = rule.detect(&index).await.unwrap();
        assert_eq!(issues.len(), 1);

        let issue = &issues[0];
        // Verify that affected items show all emails, not just the first one
        for affected_item in &issue.affected_items {
            assert!(affected_item
                .contact_email
                .as_ref()
                .unwrap()
                .contains("alice@example.com"));
            assert!(affected_item
                .contact_email
                .as_ref()
                .unwrap()
                .contains("alice.johnson@work.com"));
        }
    }
}
