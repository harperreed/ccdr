// ABOUTME: Core contact data structures and related types for VCard processing.
// ABOUTME: Defines Contact, properties, identity fields, and metadata structures.

use ahash::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, Hasher};
use std::path::PathBuf;

/// Stable contact identifier using deterministic hashing
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContactId(pub u64);

impl ContactId {
    /// Create a stable ContactId from string parts using deterministic hashing
    ///
    /// # Panics
    /// Panics if parts slice is empty, as a ContactId requires at least one part for identification
    pub fn from_strs(parts: &[&str]) -> ContactId {
        if parts.is_empty() {
            panic!("ContactId::from_strs requires at least one part for identification");
        }

        // Create a deterministic hasher with fixed keys for stable results
        let build_hasher = RandomState::with_seeds(
            0x1234_5678_9ABC_DEF0,
            0xFEDC_BA98_7654_3210,
            0x1111_2222_3333_4444,
            0x5555_6666_7777_8888,
        );
        let mut hasher = build_hasher.build_hasher();

        for part in parts {
            part.hash(&mut hasher);
        }
        ContactId(hasher.finish())
    }
}

/// VCard version information
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VCardVersion {
    V2_1,
    V3_0,
    V4_0,
    Unknown(String),
}

impl Default for VCardVersion {
    fn default() -> Self {
        VCardVersion::Unknown("unknown".to_string())
    }
}

/// Email type classifications
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EmailType {
    Work,
    Home,
    Internet,
    Pref,
    Custom(String),
}

/// Individual email address with metadata
#[derive(Debug, Clone)]
pub struct Email {
    pub value: String,
    pub normalized: String,
    pub types: Vec<EmailType>,
    pub preference: Option<u8>,
}

/// Structured name fields from vCard N property
#[derive(Debug, Clone, Default)]
pub struct NameFields {
    pub family_names: Vec<String>,
    pub given_names: Vec<String>,
    pub additional_names: Vec<String>,
    pub honorific_prefixes: Vec<String>,
    pub honorific_suffixes: Vec<String>,
}

/// Communication information (emails, phones, etc.)
#[derive(Debug, Clone, Default)]
pub struct Communications {
    pub emails: Vec<Email>,
    // Future: phones, urls, etc.
}

/// Contact identity information
#[derive(Debug, Clone, Default)]
pub struct ContactIdentity {
    pub full_name: Option<String>, // FN property
    pub name: Option<NameFields>,  // N property
}

/// Generic property value types
#[derive(Debug, Clone)]
pub enum PropertyValue {
    Text(String),
    Uri(String),
    Binary(Vec<u8>),
}

/// Individual VCard property with parameters
#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub params: HashMap<String, String>,
    pub value: PropertyValue,
}

/// Collection of raw VCard properties
#[derive(Debug, Clone, Default)]
pub struct PropertyBag {
    pub properties: Vec<Property>,
}

/// Source location information for a contact
#[derive(Debug, Clone)]
pub struct SourceInfo {
    pub file_path: PathBuf,
    pub card_index: usize,
    pub line_range: Option<(usize, usize)>,
}

/// Parse warnings and metadata about the contact
#[derive(Debug, Clone, Default)]
pub struct ContactMetadata {
    pub version: VCardVersion,
    pub parse_warnings: Vec<String>,
    pub property_count: usize,
}

/// Main contact structure containing all contact information
#[derive(Debug, Clone)]
pub struct Contact {
    pub id: ContactId,
    pub source: SourceInfo,
    pub identity: ContactIdentity,
    pub communications: Communications,
    pub metadata: ContactMetadata,
    pub properties: PropertyBag,
}

impl Contact {
    /// Get the display name, preferring FN over N
    pub fn display_name(&self) -> Option<String> {
        // Prefer full_name (FN property)
        if let Some(ref fn_name) = self.identity.full_name {
            let trimmed = fn_name.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }

        // Fall back to constructing from structured name (N property)
        if let Some(ref name_fields) = self.identity.name {
            let mut name_parts = Vec::new();

            // Add given names first, filtering empty strings and trimming
            for given in &name_fields.given_names {
                let trimmed = given.trim();
                if !trimmed.is_empty() {
                    name_parts.push(trimmed);
                }
            }

            // Add family names, filtering empty strings and trimming
            for family in &name_fields.family_names {
                let trimmed = family.trim();
                if !trimmed.is_empty() {
                    name_parts.push(trimmed);
                }
            }

            if !name_parts.is_empty() {
                return Some(name_parts.join(" "));
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_contact_id_stable_hashing() {
        let id1 = ContactId::from_strs(&["John Doe", "john@example.com"]);
        let id2 = ContactId::from_strs(&["John Doe", "john@example.com"]);
        let id3 = ContactId::from_strs(&["Jane Doe", "jane@example.com"]);

        // Same input should produce same ID
        assert_eq!(id1, id2);

        // Different input should produce different ID
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_contact_display_name_fn_preference() {
        let contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: None,
            },
            identity: ContactIdentity {
                full_name: Some("John Doe".to_string()),
                name: Some(NameFields {
                    given_names: vec!["John".to_string()],
                    family_names: vec!["Smith".to_string()],
                    ..Default::default()
                }),
            },
            communications: Communications::default(),
            metadata: ContactMetadata::default(),
            properties: PropertyBag::default(),
        };

        // Should prefer FN over N
        assert_eq!(contact.display_name(), Some("John Doe".to_string()));
    }

    #[test]
    fn test_contact_display_name_fallback_to_n() {
        let contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: None,
            },
            identity: ContactIdentity {
                full_name: None,
                name: Some(NameFields {
                    given_names: vec!["John".to_string()],
                    family_names: vec!["Smith".to_string()],
                    ..Default::default()
                }),
            },
            communications: Communications::default(),
            metadata: ContactMetadata::default(),
            properties: PropertyBag::default(),
        };

        // Should construct name from N fields
        assert_eq!(contact.display_name(), Some("John Smith".to_string()));
    }

    #[test]
    fn test_contact_display_name_none() {
        let contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: None,
            },
            identity: ContactIdentity {
                full_name: None,
                name: None,
            },
            communications: Communications::default(),
            metadata: ContactMetadata::default(),
            properties: PropertyBag::default(),
        };

        // Should return None when no name available
        assert_eq!(contact.display_name(), None);
    }

    #[test]
    fn test_email_type_custom_debug() {
        let email_type = EmailType::Custom("SPECIAL".to_string());
        let debug_str = format!("{:?}", email_type);
        assert!(debug_str.contains("Custom"));
        assert!(debug_str.contains("SPECIAL"));
    }

    #[test]
    fn test_contact_display_name_empty_strings() {
        let contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: None,
            },
            identity: ContactIdentity {
                full_name: None,
                name: Some(NameFields {
                    given_names: vec!["".to_string(), "  ".to_string()],
                    family_names: vec!["".to_string(), "   ".to_string()],
                    ..Default::default()
                }),
            },
            communications: Communications::default(),
            metadata: ContactMetadata::default(),
            properties: PropertyBag::default(),
        };

        // Should return None when all name parts are empty/whitespace
        assert_eq!(contact.display_name(), None);
    }

    #[test]
    fn test_contact_display_name_mixed_empty_strings() {
        let contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: None,
            },
            identity: ContactIdentity {
                full_name: None,
                name: Some(NameFields {
                    given_names: vec!["John".to_string(), "".to_string()],
                    family_names: vec!["  ".to_string(), "Smith".to_string()],
                    ..Default::default()
                }),
            },
            communications: Communications::default(),
            metadata: ContactMetadata::default(),
            properties: PropertyBag::default(),
        };

        // Should filter out empty strings and return clean name
        assert_eq!(contact.display_name(), Some("John Smith".to_string()));
    }

    #[test]
    fn test_contact_display_name_whitespace_fn() {
        let contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: None,
            },
            identity: ContactIdentity {
                full_name: Some("  John Doe  ".to_string()),
                name: Some(NameFields {
                    given_names: vec!["Different".to_string()],
                    family_names: vec!["Name".to_string()],
                    ..Default::default()
                }),
            },
            communications: Communications::default(),
            metadata: ContactMetadata::default(),
            properties: PropertyBag::default(),
        };

        // Should trim FN field
        assert_eq!(contact.display_name(), Some("John Doe".to_string()));
    }

    #[test]
    fn test_contact_display_name_empty_fn_fallback() {
        let contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: None,
            },
            identity: ContactIdentity {
                full_name: Some("   ".to_string()), // Whitespace-only FN
                name: Some(NameFields {
                    given_names: vec!["John".to_string()],
                    family_names: vec!["Smith".to_string()],
                    ..Default::default()
                }),
            },
            communications: Communications::default(),
            metadata: ContactMetadata::default(),
            properties: PropertyBag::default(),
        };

        // Should fall back to N when FN is empty/whitespace
        assert_eq!(contact.display_name(), Some("John Smith".to_string()));
    }

    #[test]
    #[should_panic(expected = "ContactId::from_strs requires at least one part for identification")]
    fn test_contact_id_empty_parts_panics() {
        ContactId::from_strs(&[]);
    }

    #[test]
    fn test_contact_id_single_part() {
        let id1 = ContactId::from_strs(&["single"]);
        let id2 = ContactId::from_strs(&["single"]);
        let id3 = ContactId::from_strs(&["different"]);

        // Same single part should produce same ID
        assert_eq!(id1, id2);
        // Different single part should produce different ID
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_vcard_version_default() {
        let version = VCardVersion::default();
        assert_eq!(version, VCardVersion::Unknown("unknown".to_string()));
    }
}
