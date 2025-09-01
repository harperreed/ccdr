// ABOUTME: ContactIndex implementation for building and querying contact indexes.
// ABOUTME: Supports fast lookups by email, name, and contact ID using hash maps.

use crate::model::{Contact, ContactId};
use ahash::AHashMap;

#[cfg(test)]
use crate::utils::string::normalize_email;

/// Reference to a contact stored in the ContactIndex
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContactRef(pub usize);

/// Contact index providing fast lookups by email, name, and ID
#[derive(Debug)]
pub struct ContactIndex {
    /// Lookup by normalized email address
    pub by_email: AHashMap<String, Vec<ContactRef>>,
    /// Lookup by normalized display name
    pub by_name: AHashMap<String, Vec<ContactRef>>,
    /// Lookup by contact ID
    pub by_id: AHashMap<ContactId, Vec<ContactRef>>,
    /// Vector storing all contacts, indexed by ContactRef
    pub contacts: Vec<Contact>,
}

impl ContactIndex {
    /// Create a new empty contact index
    pub fn new() -> Self {
        Self {
            by_email: AHashMap::new(),
            by_name: AHashMap::new(),
            by_id: AHashMap::new(),
            contacts: Vec::new(),
        }
    }

    /// Add a contact to the index and return its reference
    ///
    /// The contact will be indexed by:
    /// - All normalized email addresses
    /// - Display name (lowercased)
    /// - Contact ID
    pub fn add(&mut self, contact: Contact) -> ContactRef {
        let contact_ref = ContactRef(self.contacts.len());

        // Index by contact ID
        self.by_id.entry(contact.id).or_default().push(contact_ref);

        // Index by display name (lowercased)
        if let Some(display_name) = contact.display_name() {
            let normalized_name = display_name.to_lowercase();
            self.by_name
                .entry(normalized_name)
                .or_default()
                .push(contact_ref);
        }

        // Index by all normalized email addresses
        for email in &contact.communications.emails {
            self.by_email
                .entry(email.normalized.clone())
                .or_default()
                .push(contact_ref);
        }

        // Store the contact
        self.contacts.push(contact);

        contact_ref
    }

    /// Get an iterator over all contacts in the index
    pub fn all_contacts(&self) -> impl Iterator<Item = &Contact> {
        self.contacts.iter()
    }

    /// Get a contact by its reference
    ///
    /// Returns `None` if the ContactRef is invalid (out of bounds).
    /// This provides bounds checking to ensure ContactRefs are valid.
    pub fn get_contact(&self, contact_ref: ContactRef) -> Option<&Contact> {
        self.contacts.get(contact_ref.0)
    }

    /// Check if a ContactRef is valid for this index
    ///
    /// This is useful for validating ContactRefs that might come from
    /// different indexes or be stale after index modifications.
    pub fn is_valid_ref(&self, contact_ref: ContactRef) -> bool {
        contact_ref.0 < self.contacts.len()
    }

    /// Find contacts by normalized email address
    ///
    /// Returns an empty slice if no contacts are found.
    pub fn find_by_email(&self, email: &str) -> &[ContactRef] {
        self.by_email
            .get(email)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Find contacts by display name (case insensitive)
    ///
    /// Returns an empty slice if no contacts are found.
    ///
    /// Note: This method allocates a string for normalization on each call.
    /// For performance-critical code with many lookups, consider using
    /// `find_by_name_normalized` with pre-lowercased names.
    pub fn find_by_name(&self, name: &str) -> &[ContactRef] {
        let normalized_name = name.to_lowercase();
        self.by_name
            .get(&normalized_name)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Find contacts by pre-normalized (lowercased) display name
    ///
    /// Returns an empty slice if no contacts are found.
    ///
    /// This is more efficient than `find_by_name` when you already have
    /// a lowercased name or are doing many lookups.
    pub fn find_by_name_normalized(&self, normalized_name: &str) -> &[ContactRef] {
        self.by_name
            .get(normalized_name)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Find contacts by contact ID
    ///
    /// Returns an empty slice if no contacts are found.
    pub fn find_by_id(&self, id: &ContactId) -> &[ContactRef] {
        self.by_id.get(id).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// Get the total number of contacts in the index
    pub fn len(&self) -> usize {
        self.contacts.len()
    }

    /// Check if the index is empty
    pub fn is_empty(&self) -> bool {
        self.contacts.is_empty()
    }
}

impl Default for ContactIndex {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        Communications, Contact, ContactIdentity, ContactMetadata, Email, EmailType, NameFields,
        PropertyBag, SourceInfo, VCardVersion,
    };
    use std::path::PathBuf;

    fn create_test_contact(
        fn_name: &str,
        given_name: &str,
        family_name: &str,
        email: &str,
    ) -> Contact {
        let id = ContactId::from_strs(&[fn_name, email]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 5)),
        };

        let identity = ContactIdentity {
            full_name: Some(fn_name.to_string()),
            name: Some(NameFields {
                given_names: vec![given_name.to_string()],
                family_names: vec![family_name.to_string()],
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
                property_count: 4,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        }
    }

    #[test]
    fn test_contact_index_new() {
        let index = ContactIndex::new();
        assert!(index.is_empty());
        assert_eq!(index.len(), 0);
        assert_eq!(index.all_contacts().count(), 0);
    }

    #[test]
    fn test_contact_index_default() {
        let index = ContactIndex::default();
        assert!(index.is_empty());
        assert_eq!(index.len(), 0);
    }

    #[test]
    fn test_add_single_contact() {
        let mut index = ContactIndex::new();
        let contact = create_test_contact("John Doe", "John", "Doe", "john@example.com");

        let contact_ref = index.add(contact);

        assert_eq!(contact_ref, ContactRef(0));
        assert_eq!(index.len(), 1);
        assert!(!index.is_empty());
        assert_eq!(index.all_contacts().count(), 1);
    }

    #[test]
    fn test_lookup_by_email() {
        let mut index = ContactIndex::new();
        let contact1 = create_test_contact("John Doe", "John", "Doe", "john@example.com");
        let contact2 = create_test_contact("Jane Smith", "Jane", "Smith", "jane@example.com");

        let ref1 = index.add(contact1);
        let ref2 = index.add(contact2);

        // Test email lookups
        let john_refs = index.find_by_email("john@example.com");
        assert_eq!(john_refs.len(), 1);
        assert_eq!(john_refs[0], ref1);

        let jane_refs = index.find_by_email("jane@example.com");
        assert_eq!(jane_refs.len(), 1);
        assert_eq!(jane_refs[0], ref2);

        // Test non-existent email
        assert_eq!(index.find_by_email("nonexistent@example.com").len(), 0);
    }

    #[test]
    fn test_lookup_by_name() {
        let mut index = ContactIndex::new();
        let contact1 = create_test_contact("John Doe", "John", "Doe", "john@example.com");
        let contact2 = create_test_contact("Jane Smith", "Jane", "Smith", "jane@example.com");

        let ref1 = index.add(contact1);
        let ref2 = index.add(contact2);

        // Test name lookups (case insensitive)
        let john_refs = index.find_by_name("john doe");
        assert_eq!(john_refs.len(), 1);
        assert_eq!(john_refs[0], ref1);

        let jane_refs = index.find_by_name("Jane Smith");
        assert_eq!(jane_refs.len(), 1);
        assert_eq!(jane_refs[0], ref2);

        // Test non-existent name
        assert_eq!(index.find_by_name("Non Existent").len(), 0);
    }

    #[test]
    fn test_lookup_by_id() {
        let mut index = ContactIndex::new();
        let contact = create_test_contact("John Doe", "John", "Doe", "john@example.com");
        let contact_id = contact.id;

        let contact_ref = index.add(contact);

        // Test ID lookup
        let refs = index.find_by_id(&contact_id);
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0], contact_ref);

        // Test non-existent ID
        let non_existent_id = ContactId::from_strs(&["nonexistent"]);
        assert_eq!(index.find_by_id(&non_existent_id).len(), 0);
    }

    #[test]
    fn test_get_contact_by_ref() {
        let mut index = ContactIndex::new();
        let contact = create_test_contact("John Doe", "John", "Doe", "john@example.com");
        let expected_name = contact.identity.full_name.clone();

        let contact_ref = index.add(contact);

        // Test valid reference
        let retrieved_contact = index.get_contact(contact_ref).unwrap();
        assert_eq!(retrieved_contact.identity.full_name, expected_name);

        // Test invalid reference
        let invalid_ref = ContactRef(999);
        assert!(index.get_contact(invalid_ref).is_none());
    }

    #[test]
    fn test_multiple_contacts_same_email() {
        let mut index = ContactIndex::new();
        let contact1 = create_test_contact("John Doe", "John", "Doe", "shared@example.com");
        let contact2 = create_test_contact("Johnny Doe", "Johnny", "Doe", "shared@example.com");

        let ref1 = index.add(contact1);
        let ref2 = index.add(contact2);

        // Both contacts should be found by the shared email
        let refs = index.find_by_email("shared@example.com");
        assert_eq!(refs.len(), 2);
        assert!(refs.contains(&ref1));
        assert!(refs.contains(&ref2));
    }

    #[test]
    fn test_multiple_contacts_same_name() {
        let mut index = ContactIndex::new();
        let contact1 = create_test_contact("John Doe", "John", "Doe", "john1@example.com");
        let contact2 = create_test_contact("John Doe", "John", "Doe", "john2@example.com");

        let ref1 = index.add(contact1);
        let ref2 = index.add(contact2);

        // Both contacts should be found by the shared name
        let refs = index.find_by_name("John Doe");
        assert_eq!(refs.len(), 2);
        assert!(refs.contains(&ref1));
        assert!(refs.contains(&ref2));
    }

    #[test]
    fn test_contact_with_multiple_emails() {
        let mut index = ContactIndex::new();
        let id = ContactId::from_strs(&["John Doe", "john@example.com"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 5)),
        };

        let identity = ContactIdentity {
            full_name: Some("John Doe".to_string()),
            ..Default::default()
        };

        let communications = Communications {
            emails: vec![
                Email {
                    value: "john@example.com".to_string(),
                    normalized: normalize_email("john@example.com"),
                    types: vec![EmailType::Work],
                    preference: Some(1),
                },
                Email {
                    value: "john.doe@personal.com".to_string(),
                    normalized: normalize_email("john.doe@personal.com"),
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
                property_count: 4,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        let contact_ref = index.add(contact);

        // Contact should be findable by both email addresses
        let refs1 = index.find_by_email("john@example.com");
        assert_eq!(refs1.len(), 1);
        assert_eq!(refs1[0], contact_ref);

        let refs2 = index.find_by_email("john.doe@personal.com");
        assert_eq!(refs2.len(), 1);
        assert_eq!(refs2[0], contact_ref);
    }

    #[test]
    fn test_contact_without_display_name() {
        let mut index = ContactIndex::new();
        let id = ContactId::from_strs(&["test@example.com"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 5)),
        };

        let contact = Contact {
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

        let contact_ref = index.add(contact);

        // Contact should still be findable by email and ID
        let email_refs = index.find_by_email("test@example.com");
        assert_eq!(email_refs.len(), 1);
        assert_eq!(email_refs[0], contact_ref);

        let id_refs = index.find_by_id(&id);
        assert_eq!(id_refs.len(), 1);
        assert_eq!(id_refs[0], contact_ref);

        // No name lookup should be available
        assert_eq!(index.by_name.len(), 0);
    }

    #[test]
    fn test_contact_with_zero_emails() {
        let mut index = ContactIndex::new();
        let id = ContactId::from_strs(&["no-email-contact"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 3)),
        };

        let contact = Contact {
            id,
            source,
            identity: ContactIdentity {
                full_name: Some("Contact With No Email".to_string()),
                ..Default::default()
            },
            communications: Communications {
                emails: vec![], // Zero emails
            },
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 2,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        let contact_ref = index.add(contact);

        // Contact should be findable by name and ID
        let name_refs = index.find_by_name("Contact With No Email");
        assert_eq!(name_refs.len(), 1);
        assert_eq!(name_refs[0], contact_ref);

        let id_refs = index.find_by_id(&id);
        assert_eq!(id_refs.len(), 1);
        assert_eq!(id_refs[0], contact_ref);

        // No email lookup should be available for this contact
        assert_eq!(index.by_email.len(), 0);
    }

    #[test]
    fn test_contact_ref_validation() {
        let mut index = ContactIndex::new();
        let contact = create_test_contact("John Doe", "John", "Doe", "john@example.com");

        let contact_ref = index.add(contact);

        // Valid ContactRef should pass validation
        assert!(index.is_valid_ref(contact_ref));
        assert_eq!(contact_ref, ContactRef(0));

        // Out-of-bounds ContactRef should fail validation
        let invalid_ref = ContactRef(999);
        assert!(!index.is_valid_ref(invalid_ref));
        assert!(index.get_contact(invalid_ref).is_none());

        // Edge case: ContactRef at exact boundary
        let boundary_ref = ContactRef(index.len());
        assert!(!index.is_valid_ref(boundary_ref));
        assert!(index.get_contact(boundary_ref).is_none());
    }

    #[test]
    fn test_contact_ref_stability() {
        let mut index = ContactIndex::new();

        // Add contacts and verify refs are stable
        let contact1 = create_test_contact("John Doe", "John", "Doe", "john@example.com");
        let contact2 = create_test_contact("Jane Smith", "Jane", "Smith", "jane@example.com");
        let contact3 = create_test_contact("Bob Johnson", "Bob", "Johnson", "bob@example.com");

        let ref1 = index.add(contact1);
        let ref2 = index.add(contact2);
        let ref3 = index.add(contact3);

        // Verify refs are sequential
        assert_eq!(ref1, ContactRef(0));
        assert_eq!(ref2, ContactRef(1));
        assert_eq!(ref3, ContactRef(2));

        // Verify refs still point to correct contacts
        assert_eq!(
            index.get_contact(ref1).unwrap().identity.full_name,
            Some("John Doe".to_string())
        );
        assert_eq!(
            index.get_contact(ref2).unwrap().identity.full_name,
            Some("Jane Smith".to_string())
        );
        assert_eq!(
            index.get_contact(ref3).unwrap().identity.full_name,
            Some("Bob Johnson".to_string())
        );
    }

    #[test]
    fn test_normalized_name_method() {
        let mut index = ContactIndex::new();
        let contact = create_test_contact("John Doe", "John", "Doe", "john@example.com");
        let contact_ref = index.add(contact);

        // Test both case-sensitive normalized method and case-insensitive method
        let refs_normalized = index.find_by_name_normalized("john doe");
        assert_eq!(refs_normalized.len(), 1);
        assert_eq!(refs_normalized[0], contact_ref);

        let refs_insensitive = index.find_by_name("John Doe");
        assert_eq!(refs_insensitive.len(), 1);
        assert_eq!(refs_insensitive[0], contact_ref);

        // Normalized method should not find incorrectly cased name
        let refs_wrong_case = index.find_by_name_normalized("John Doe");
        assert_eq!(refs_wrong_case.len(), 0);
    }

    #[test]
    fn test_email_normalization_edge_cases() {
        let mut index = ContactIndex::new();

        // Create contact with complex email that needs normalization
        let id = ContactId::from_strs(&["Complex Email", "Test@EXAMPLE.COM"]);
        let source = SourceInfo {
            file_path: PathBuf::from("test.vcf"),
            card_index: 0,
            line_range: Some((0, 3)),
        };

        let contact = Contact {
            id,
            source,
            identity: ContactIdentity {
                full_name: Some("Complex Email Test".to_string()),
                ..Default::default()
            },
            communications: Communications {
                emails: vec![Email {
                    value: "  Test@EXAMPLE.COM  ".to_string(),
                    normalized: normalize_email("  Test@EXAMPLE.COM  "),
                    types: vec![EmailType::Work],
                    preference: Some(1),
                }],
            },
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 2,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };

        let contact_ref = index.add(contact);

        // Should be findable by normalized form
        let refs = index.find_by_email("test@example.com");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0], contact_ref);

        // Should not be findable by unnormalized form
        let refs_unnormalized = index.find_by_email("  Test@EXAMPLE.COM  ");
        assert_eq!(refs_unnormalized.len(), 0);
    }
}
