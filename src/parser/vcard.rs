// ABOUTME: VCard line unfolding and basic parsing utilities.
// ABOUTME: Implements RFC 6350 line folding rules for VCard property processing.

use crate::model::{
    Communications, Contact, ContactId, ContactIdentity, ContactMetadata, Email, EmailType,
    NameFields, PropertyBag, SourceInfo, VCardVersion,
};
use crate::parser::properties::parse_property_line;
use crate::utils::string::normalize_email;
use crate::{CcdrError, Result};
use std::path::Path;

/// Policy for handling malformed properties during parsing
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MalformedPolicy {
    /// Skip malformed properties silently
    Skip,
    /// Skip malformed properties but record warning
    Warn,
    /// Return error on first malformed property
    Error,
}

/// Parser configuration for VCard parsing behavior
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParserConfig {
    /// Policy for handling malformed properties
    pub malformed: MalformedPolicy,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            malformed: MalformedPolicy::Warn,
        }
    }
}

/// Unfold VCard lines according to RFC 6350 rules
///
/// Lines that start with a space (SP) or tab (TAB) character are continuations
/// of the previous line. The leading whitespace is removed when unfolding.
///
/// Handles both CRLF (Windows) and LF (Unix) line endings.
pub fn unfold_lines(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current_line = String::new();

    // Split by lines, handling both CRLF and LF
    let lines: Vec<&str> = if input.contains("\r\n") {
        input.split("\r\n").collect()
    } else {
        input.split('\n').collect()
    };

    for line in lines {
        if line.starts_with(' ') || line.starts_with('\t') {
            // Continuation line - remove leading whitespace and append
            if let Some(stripped) = line.strip_prefix(' ') {
                current_line.push_str(stripped);
            } else if let Some(stripped) = line.strip_prefix('\t') {
                current_line.push_str(stripped);
            }
        } else {
            // New logical line
            if !current_line.is_empty() {
                result.push(current_line.clone());
            }
            current_line = line.to_string();
        }
    }

    // Don't forget the last line
    if !current_line.is_empty() {
        result.push(current_line);
    }

    result
}

/// Parse a VCard string into Contact objects
///
/// Processes unfolded VCard content by detecting BEGIN:VCARD/END:VCARD blocks
/// and mapping properties (FN, N, EMAIL, VERSION) to Contact fields.
pub fn parse_vcard_str(s: &str, file: &Path, config: &ParserConfig) -> Result<Vec<Contact>> {
    // Split by lines to track raw line numbers before unfolding
    let raw_lines: Vec<&str> = if s.contains("\r\n") {
        s.split("\r\n").collect()
    } else {
        s.split('\n').collect()
    };

    let lines = unfold_lines(s);
    let mut contacts = Vec::new();
    let mut current_card_lines = Vec::new();
    let mut card_index = 0;
    let mut card_start_line: Option<usize> = None;
    let mut raw_line_index = 0;

    for line in lines {
        // Find approximate raw line index for this unfolded line
        // This is a simple heuristic - we advance raw_line_index when we see content
        while raw_line_index < raw_lines.len()
            && (raw_lines[raw_line_index].trim().is_empty()
                || !line.starts_with(
                    raw_lines[raw_line_index]
                        .split_whitespace()
                        .next()
                        .unwrap_or(""),
                ))
        {
            raw_line_index += 1;
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        if line.eq_ignore_ascii_case("BEGIN:VCARD") {
            // Start of new card
            current_card_lines.clear();
            current_card_lines.push(line.to_string());
            card_start_line = Some(raw_line_index);
        } else if line.eq_ignore_ascii_case("END:VCARD") {
            // End of card - parse it
            current_card_lines.push(line.to_string());

            if !current_card_lines.is_empty() {
                let line_range = card_start_line.map(|start| (start, raw_line_index));
                let contact =
                    parse_single_vcard(&current_card_lines, file, card_index, config, line_range)?;
                contacts.push(contact);
                card_index += 1;
            }
            current_card_lines.clear();
            card_start_line = None;
        } else if !current_card_lines.is_empty() {
            // Property line inside a card
            current_card_lines.push(line.to_string());
        }

        raw_line_index += 1;
    }

    // Handle case where END:VCARD is missing (malformed)
    if !current_card_lines.is_empty() {
        let line_range = card_start_line.map(|start| (start, raw_line_index.saturating_sub(1)));
        let contact =
            parse_single_vcard(&current_card_lines, file, card_index, config, line_range)?;
        contacts.push(contact);
    }

    Ok(contacts)
}

/// Parse a single VCard from lines between BEGIN:VCARD and END:VCARD
fn parse_single_vcard(
    lines: &[String],
    file: &Path,
    card_index: usize,
    config: &ParserConfig,
    line_range: Option<(usize, usize)>,
) -> Result<Contact> {
    let mut identity = ContactIdentity::default();
    let mut communications = Communications::default();
    let mut metadata = ContactMetadata::default();
    let properties = PropertyBag::default();

    for line in lines {
        // Skip BEGIN/END lines
        if line.eq_ignore_ascii_case("BEGIN:VCARD") || line.eq_ignore_ascii_case("END:VCARD") {
            continue;
        }

        // Parse property
        match parse_property_line(line) {
            Ok(raw_prop) => {
                metadata.property_count += 1;

                match raw_prop.name.as_str() {
                    "FN" => {
                        identity.full_name = Some(raw_prop.value.clone());
                    }
                    "N" => {
                        identity.name = Some(parse_n_property(&raw_prop.value));
                    }
                    "EMAIL" => {
                        let email = parse_email_property(&raw_prop)?;
                        communications.emails.push(email);
                    }
                    "VERSION" => {
                        metadata.version = parse_version(&raw_prop.value);
                    }
                    _ => {
                        // Store other properties in the property bag for future use
                        // Converting from RawProperty format to internal Property format
                        // For now, skip since we're focusing on minimal implementation
                    }
                }
            }
            Err(parse_error) => {
                // Handle malformed property according to policy
                match config.malformed {
                    MalformedPolicy::Skip => {
                        // Skip silently, no warning recorded
                    }
                    MalformedPolicy::Warn => {
                        // Record warning and continue
                        metadata
                            .parse_warnings
                            .push(format!("Malformed property line: {}", line));
                    }
                    MalformedPolicy::Error => {
                        // Return error immediately
                        return Err(CcdrError::Parse {
                            file: file.to_path_buf(),
                            message: format!("Malformed property line: {}", line),
                            source: Some(Box::new(parse_error)),
                        });
                    }
                }
            }
        }
    }

    // Generate ContactId
    let id_parts = build_contact_id_parts(&identity, &communications);
    let id = if id_parts.is_empty() {
        ContactId::from_strs(&["unknown"])
    } else {
        ContactId::from_strs(&id_parts.iter().map(|s| s.as_str()).collect::<Vec<_>>())
    };

    // Create source info
    let source = SourceInfo {
        file_path: file.to_path_buf(),
        card_index,
        line_range,
    };

    Ok(Contact {
        id,
        source,
        identity,
        communications,
        metadata,
        properties,
    })
}

/// Parse N property value (family;given;additional;prefix;suffix)
fn parse_n_property(value: &str) -> NameFields {
    let parts: Vec<&str> = value.split(';').collect();
    let mut name_fields = NameFields::default();

    if !parts.is_empty() && !parts[0].is_empty() {
        name_fields.family_names = split_name_component(parts[0]);
    }
    if parts.len() > 1 && !parts[1].is_empty() {
        name_fields.given_names = split_name_component(parts[1]);
    }
    if parts.len() > 2 && !parts[2].is_empty() {
        name_fields.additional_names = split_name_component(parts[2]);
    }
    if parts.len() > 3 && !parts[3].is_empty() {
        name_fields.honorific_prefixes = split_name_component(parts[3]);
    }
    if parts.len() > 4 && !parts[4].is_empty() {
        name_fields.honorific_suffixes = split_name_component(parts[4]);
    }

    name_fields
}

/// Split name component by commas (multiple names in one component)
fn split_name_component(component: &str) -> Vec<String> {
    component
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Parse EMAIL property with type parameters
fn parse_email_property(raw_prop: &crate::parser::properties::RawProperty) -> Result<Email> {
    let mut types = Vec::new();
    let mut preference = None;

    // Parse TYPE parameter
    if let Some(type_value) = raw_prop.params.get("TYPE") {
        for type_str in type_value.split(',') {
            let type_str = type_str.trim().to_uppercase();
            let email_type = match type_str.as_str() {
                "WORK" => EmailType::Work,
                "HOME" => EmailType::Home,
                "INTERNET" => EmailType::Internet,
                "PREF" => EmailType::Pref,
                _ => EmailType::Custom(type_str),
            };
            types.push(email_type);
        }
    }

    // Parse PREF parameter
    if let Some(pref_value) = raw_prop.params.get("PREF") {
        if let Ok(pref) = pref_value.parse::<u8>() {
            preference = Some(pref);
        }
    }

    let normalized = normalize_email(&raw_prop.value);

    Ok(Email {
        value: raw_prop.value.clone(),
        normalized,
        types,
        preference,
    })
}

/// Parse VERSION property value
fn parse_version(value: &str) -> VCardVersion {
    match value.trim() {
        "2.1" => VCardVersion::V2_1,
        "3.0" => VCardVersion::V3_0,
        "4.0" => VCardVersion::V4_0,
        other => VCardVersion::Unknown(other.to_string()),
    }
}

/// Build ContactId parts from identity and communications
fn build_contact_id_parts(
    identity: &ContactIdentity,
    communications: &Communications,
) -> Vec<String> {
    let mut parts = Vec::new();

    // Use FN or constructed name from N
    if let Some(ref fn_name) = identity.full_name {
        parts.push(fn_name.clone());
    } else if let Some(ref name_fields) = identity.name {
        let mut name_parts = name_fields.given_names.clone();
        name_parts.extend(name_fields.family_names.clone());
        let name_string = name_parts.join(" ");
        if !name_string.trim().is_empty() {
            parts.push(name_string);
        }
    }

    // Use first normalized email
    if let Some(first_email) = communications.emails.first() {
        parts.push(first_email.normalized.clone());
    }

    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unfold_lines_simple() {
        let input = "EMAIL:john@example.com\nFN:John Doe";
        let result = unfold_lines(input);
        assert_eq!(result, vec!["EMAIL:john@example.com", "FN:John Doe"]);
    }

    #[test]
    fn test_unfold_lines_folded_email() {
        let input = "EMAIL;TYPE=WORK;PREF=1:john.doe.with.very.long.name@\n example.company.com";
        let result = unfold_lines(input);
        assert_eq!(
            result,
            vec!["EMAIL;TYPE=WORK;PREF=1:john.doe.with.very.long.name@example.company.com"]
        );
    }

    #[test]
    fn test_unfold_lines_multiple_continuation() {
        let input = "NOTE:This is a very long note that spans\n multiple lines and needs to be\n unfolded properly according to RFC";
        let result = unfold_lines(input);
        assert_eq!(result, vec!["NOTE:This is a very long note that spansmultiple lines and needs to beunfolded properly according to RFC"]);
    }

    #[test]
    fn test_unfold_lines_tab_continuation() {
        let input = "EMAIL:john@example.com\nNOTE:Line one\n\tLine two with tab";
        let result = unfold_lines(input);
        assert_eq!(
            result,
            vec!["EMAIL:john@example.com", "NOTE:Line oneLine two with tab"]
        );
    }

    #[test]
    fn test_unfold_lines_crlf() {
        let input = "EMAIL:john@example.com\r\nFN:John\r\n Doe";
        let result = unfold_lines(input);
        assert_eq!(result, vec!["EMAIL:john@example.com", "FN:JohnDoe"]);
    }

    #[test]
    fn test_unfold_lines_mixed_folding() {
        let input = "BEGIN:VCARD\nVERSION:4.0\nFN:John\n Doe\nEMAIL;TYPE=WORK:\n john@example.com\nEND:VCARD";
        let result = unfold_lines(input);
        assert_eq!(
            result,
            vec![
                "BEGIN:VCARD",
                "VERSION:4.0",
                "FN:JohnDoe",
                "EMAIL;TYPE=WORK:john@example.com",
                "END:VCARD"
            ]
        );
    }

    #[test]
    fn test_unfold_lines_empty_input() {
        let result = unfold_lines("");
        assert_eq!(result, Vec::<String>::new());
    }

    #[test]
    fn test_unfold_lines_only_whitespace_continuation() {
        let input = "EMAIL:test@example.com\n ";
        let result = unfold_lines(input);
        assert_eq!(result, vec!["EMAIL:test@example.com"]);
    }

    #[test]
    fn test_parse_vcard_str_simple() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
N:Doe;John;;;
EMAIL;TYPE=WORK:john.doe@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);

        let contact = &contacts[0];
        assert_eq!(contact.identity.full_name, Some("John Doe".to_string()));
        assert_eq!(contact.communications.emails.len(), 1);
        assert_eq!(
            contact.communications.emails[0].value,
            "john.doe@example.com"
        );
        assert_eq!(
            contact.communications.emails[0].types,
            vec![EmailType::Work]
        );
        assert_eq!(contact.metadata.version, VCardVersion::V3_0);
        assert_eq!(contact.source.file_path, file);
        assert_eq!(contact.source.card_index, 0);
        assert_eq!(contact.metadata.property_count, 4);
    }

    #[test]
    fn test_parse_vcard_str_multiple_cards() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
EMAIL:john@example.com
END:VCARD

BEGIN:VCARD
VERSION:4.0
FN:Jane Smith
N:Smith;Jane;;;
EMAIL;TYPE=HOME:jane@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 2);

        // First contact
        assert_eq!(contacts[0].identity.full_name, Some("John Doe".to_string()));
        assert_eq!(
            contacts[0].communications.emails[0].value,
            "john@example.com"
        );
        assert_eq!(contacts[0].metadata.version, VCardVersion::V3_0);
        assert_eq!(contacts[0].source.card_index, 0);

        // Second contact
        assert_eq!(
            contacts[1].identity.full_name,
            Some("Jane Smith".to_string())
        );
        assert_eq!(
            contacts[1].communications.emails[0].value,
            "jane@example.com"
        );
        assert_eq!(
            contacts[1].communications.emails[0].types,
            vec![EmailType::Home]
        );
        assert_eq!(contacts[1].metadata.version, VCardVersion::V4_0);
        assert_eq!(contacts[1].source.card_index, 1);
    }

    #[test]
    fn test_parse_n_property() {
        let name_fields = parse_n_property("Doe;John;Michael;Mr.;Jr.");

        assert_eq!(name_fields.family_names, vec!["Doe"]);
        assert_eq!(name_fields.given_names, vec!["John"]);
        assert_eq!(name_fields.additional_names, vec!["Michael"]);
        assert_eq!(name_fields.honorific_prefixes, vec!["Mr."]);
        assert_eq!(name_fields.honorific_suffixes, vec!["Jr."]);
    }

    #[test]
    fn test_parse_n_property_multiple_names() {
        let name_fields = parse_n_property("Smith,Johnson;John,Jack;;;");

        assert_eq!(name_fields.family_names, vec!["Smith", "Johnson"]);
        assert_eq!(name_fields.given_names, vec!["John", "Jack"]);
        assert_eq!(name_fields.additional_names, Vec::<String>::new());
        assert_eq!(name_fields.honorific_prefixes, Vec::<String>::new());
        assert_eq!(name_fields.honorific_suffixes, Vec::<String>::new());
    }

    #[test]
    fn test_parse_email_property() {
        use crate::parser::properties::RawProperty;
        use indexmap::IndexMap;

        let mut params = IndexMap::new();
        params.insert("TYPE".to_string(), "WORK,INTERNET".to_string());
        params.insert("PREF".to_string(), "1".to_string());

        let raw_prop = RawProperty {
            name: "EMAIL".to_string(),
            params,
            value: "john.doe@example.com".to_string(),
        };

        let email = parse_email_property(&raw_prop).unwrap();

        assert_eq!(email.value, "john.doe@example.com");
        assert_eq!(email.normalized, "john.doe@example.com");
        assert_eq!(email.types, vec![EmailType::Work, EmailType::Internet]);
        assert_eq!(email.preference, Some(1));
    }

    #[test]
    fn test_parse_version() {
        assert_eq!(parse_version("2.1"), VCardVersion::V2_1);
        assert_eq!(parse_version("3.0"), VCardVersion::V3_0);
        assert_eq!(parse_version("4.0"), VCardVersion::V4_0);
        assert_eq!(
            parse_version("custom"),
            VCardVersion::Unknown("custom".to_string())
        );
    }

    #[test]
    fn test_parse_vcard_str_with_folded_lines() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
EMAIL;TYPE=WORK;PREF=1:john.doe.with.very.long.name@
 example.company.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];
        assert_eq!(contact.communications.emails.len(), 1);
        assert_eq!(
            contact.communications.emails[0].value,
            "john.doe.with.very.long.name@example.company.com"
        );
        assert_eq!(
            contact.communications.emails[0].types,
            vec![EmailType::Work]
        );
        assert_eq!(contact.communications.emails[0].preference, Some(1));
    }

    #[test]
    fn test_parse_vcard_str_malformed_property() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
MALFORMED_LINE_WITHOUT_COLON
EMAIL:john@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];

        // Should have parsed the valid properties
        assert_eq!(contact.identity.full_name, Some("John Doe".to_string()));
        assert_eq!(contact.communications.emails.len(), 1);

        // Should have recorded a warning for the malformed line
        assert_eq!(contact.metadata.parse_warnings.len(), 1);
        assert!(contact.metadata.parse_warnings[0].contains("MALFORMED_LINE_WITHOUT_COLON"));
    }

    #[test]
    fn test_parse_vcard_str_no_end_card() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
EMAIL:john@example.com"#; // Missing END:VCARD

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];
        assert_eq!(contact.identity.full_name, Some("John Doe".to_string()));
        assert_eq!(contact.communications.emails.len(), 1);
    }

    #[test]
    fn test_build_contact_id_parts() {
        let identity = ContactIdentity {
            full_name: Some("John Doe".to_string()),
            name: None,
        };

        let communications = Communications {
            emails: vec![Email {
                value: "john@example.com".to_string(),
                normalized: "john@example.com".to_string(),
                types: vec![],
                preference: None,
            }],
        };

        let parts = build_contact_id_parts(&identity, &communications);
        assert_eq!(parts, vec!["John Doe", "john@example.com"]);
    }

    #[test]
    fn test_malformed_policy_skip() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
MALFORMED_LINE_WITHOUT_COLON
EMAIL:john@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig {
            malformed: MalformedPolicy::Skip,
        };
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];

        // Should have parsed the valid properties
        assert_eq!(contact.identity.full_name, Some("John Doe".to_string()));
        assert_eq!(contact.communications.emails.len(), 1);

        // Should NOT have recorded any warnings (Skip policy)
        assert_eq!(contact.metadata.parse_warnings.len(), 0);
    }

    #[test]
    fn test_malformed_policy_warn() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
MALFORMED_LINE_WITHOUT_COLON
EMAIL:john@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig {
            malformed: MalformedPolicy::Warn,
        };
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];

        // Should have parsed the valid properties
        assert_eq!(contact.identity.full_name, Some("John Doe".to_string()));
        assert_eq!(contact.communications.emails.len(), 1);

        // Should have recorded a warning (Warn policy)
        assert_eq!(contact.metadata.parse_warnings.len(), 1);
        assert!(contact.metadata.parse_warnings[0].contains("MALFORMED_LINE_WITHOUT_COLON"));
    }

    #[test]
    fn test_malformed_policy_error() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
MALFORMED_LINE_WITHOUT_COLON
EMAIL:john@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig {
            malformed: MalformedPolicy::Error,
        };
        let result = parse_vcard_str(vcard_str, file, &config);

        // Should return error immediately when malformed property encountered
        assert!(result.is_err());

        if let Err(CcdrError::Parse { message, .. }) = result {
            assert!(message.contains("MALFORMED_LINE_WITHOUT_COLON"));
        } else {
            panic!("Expected CcdrError::Parse, got different error type");
        }
    }

    #[test]
    fn test_parser_config_default() {
        let config = ParserConfig::default();
        assert_eq!(config.malformed, MalformedPolicy::Warn);
    }

    #[test]
    fn test_parser_config_equality() {
        let config1 = ParserConfig {
            malformed: MalformedPolicy::Skip,
        };
        let config2 = ParserConfig {
            malformed: MalformedPolicy::Skip,
        };
        let config3 = ParserConfig {
            malformed: MalformedPolicy::Warn,
        };

        assert_eq!(config1, config2);
        assert_ne!(config1, config3);
    }

    #[test]
    fn test_malformed_policy_skip_property_count() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
MALFORMED_LINE_WITHOUT_COLON
EMAIL:john@example.com
ANOTHER_MALFORMED_LINE
N:Doe;John;;;
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig {
            malformed: MalformedPolicy::Skip,
        };
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];

        // Should only count successfully parsed properties (VERSION, FN, EMAIL, N)
        // Malformed properties should not be counted
        assert_eq!(contact.metadata.property_count, 4);

        // No warnings recorded with Skip policy
        assert_eq!(contact.metadata.parse_warnings.len(), 0);
    }

    #[test]
    fn test_malformed_policy_debug() {
        let policies = [
            MalformedPolicy::Skip,
            MalformedPolicy::Warn,
            MalformedPolicy::Error,
        ];

        for policy in policies.iter() {
            let debug_str = format!("{:?}", policy);
            assert!(!debug_str.is_empty());
        }
    }

    #[test]
    fn test_line_ranges_multiple_cards() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
END:VCARD

BEGIN:VCARD
VERSION:4.0
FN:Jane Smith
EMAIL:jane@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 2);

        // First contact should have line range
        let contact1 = &contacts[0];
        assert_eq!(contact1.source.card_index, 0);
        assert!(contact1.source.line_range.is_some());
        let (start1, end1) = contact1.source.line_range.unwrap();

        // Second contact should have line range
        let contact2 = &contacts[1];
        assert_eq!(contact2.source.card_index, 1);
        assert!(contact2.source.line_range.is_some());
        let (start2, end2) = contact2.source.line_range.unwrap();

        // Line ranges should be non-overlapping
        assert!(
            end1 < start2,
            "Card line ranges should not overlap: card1=({},{}), card2=({},{})",
            start1,
            end1,
            start2,
            end2
        );

        // Start should be before end for each card
        assert!(start1 < end1);
        assert!(start2 < end2);
    }

    #[test]
    fn test_line_ranges_single_card() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
EMAIL:john@example.com
END:VCARD"#;

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];
        assert_eq!(contact.source.card_index, 0);

        assert!(contact.source.line_range.is_some());
        let (start, end) = contact.source.line_range.unwrap();

        // Should span from BEGIN to END
        assert_eq!(start, 0); // First line should be BEGIN:VCARD
        assert_eq!(end, 4); // Last line should be END:VCARD (0-indexed)
        assert!(start < end);
    }

    #[test]
    fn test_line_ranges_malformed_no_end() {
        let vcard_str = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe"#; // Missing END:VCARD

        let file = Path::new("test.vcf");
        let config = ParserConfig::default();
        let contacts = parse_vcard_str(vcard_str, file, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        let contact = &contacts[0];
        assert_eq!(contact.source.card_index, 0);

        assert!(contact.source.line_range.is_some());
        let (start, end) = contact.source.line_range.unwrap();

        assert_eq!(start, 0); // Should start at BEGIN:VCARD
        assert!(start <= end); // End should be valid even without END:VCARD
    }
}
