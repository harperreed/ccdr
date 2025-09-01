// ABOUTME: VCard property parsing for name;param=value:data format.
// ABOUTME: Handles parameter extraction and quoted value processing per RFC 6350.

use crate::{CcdrError, Result};
use indexmap::IndexMap;

/// A raw VCard property with name, parameters, and value
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawProperty {
    pub name: String,
    pub params: IndexMap<String, String>,
    pub value: String,
}

/// Parse a VCard property line into name, parameters, and value
///
/// Format: NAME;PARAM1=VAL1;PARAM2=VAL2:VALUE
/// The colon separates the property specification from the value
/// Parameters can have quoted values: NAME;TYPE="work,home":value
pub fn parse_property_line(line: &str) -> Result<RawProperty> {
    // Find the first colon that separates property spec from value
    let colon_pos = line.find(':').ok_or_else(|| {
        CcdrError::Validation(format!("Missing colon in property line: {}", line))
    })?;

    let property_spec = &line[..colon_pos];
    let value = &line[colon_pos + 1..];

    // Split property spec by semicolons to get name and parameters
    let mut parts = property_spec.split(';');
    let name = parts.next().unwrap_or("").trim().to_uppercase();

    if name.is_empty() {
        return Err(CcdrError::Validation("Empty property name".to_string()));
    }

    let mut params = IndexMap::new();

    // Parse parameters
    for param_part in parts {
        if let Some(eq_pos) = param_part.find('=') {
            let param_name = param_part[..eq_pos].trim().to_uppercase();
            let param_value = param_part[eq_pos + 1..].trim();

            if param_name.is_empty() {
                continue; // Skip malformed parameters
            }

            // Strip surrounding quotes if present
            let param_value = strip_quotes(param_value);
            params.insert(param_name, param_value.to_string());
        } else {
            // Parameter without value (e.g., PREF)
            let param_name = param_part.trim().to_uppercase();
            if !param_name.is_empty() {
                params.insert(param_name, String::new());
            }
        }
    }

    Ok(RawProperty {
        name,
        params,
        value: value.to_string(),
    })
}

/// Strip surrounding quotes from a parameter value
fn strip_quotes(value: &str) -> &str {
    if value.len() >= 2
        && ((value.starts_with('"') && value.ends_with('"'))
            || (value.starts_with('\'') && value.ends_with('\'')))
    {
        return &value[1..value.len() - 1];
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_property() {
        let line = "EMAIL:john@example.com";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 0);
        assert_eq!(property.value, "john@example.com");
    }

    #[test]
    fn test_parse_property_with_type() {
        let line = "EMAIL;TYPE=WORK:john@work.com";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 1);
        assert_eq!(property.params.get("TYPE"), Some(&"WORK".to_string()));
        assert_eq!(property.value, "john@work.com");
    }

    #[test]
    fn test_parse_property_multiple_params() {
        let line = "EMAIL;TYPE=WORK;PREF=1:john@work.com";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 2);
        assert_eq!(property.params.get("TYPE"), Some(&"WORK".to_string()));
        assert_eq!(property.params.get("PREF"), Some(&"1".to_string()));
        assert_eq!(property.value, "john@work.com");
    }

    #[test]
    fn test_parse_property_with_quoted_value() {
        let line = r#"EMAIL;TYPE="work,home":john@example.com"#;
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 1);
        assert_eq!(property.params.get("TYPE"), Some(&"work,home".to_string()));
        assert_eq!(property.value, "john@example.com");
    }

    #[test]
    fn test_parse_property_with_valueless_param() {
        let line = "EMAIL;PREF;TYPE=WORK:john@work.com";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 2);
        assert_eq!(property.params.get("PREF"), Some(&"".to_string()));
        assert_eq!(property.params.get("TYPE"), Some(&"WORK".to_string()));
        assert_eq!(property.value, "john@work.com");
    }

    #[test]
    fn test_parse_property_colon_in_value() {
        let line = "URL:https://example.com:8080/path";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "URL");
        assert_eq!(property.params.len(), 0);
        assert_eq!(property.value, "https://example.com:8080/path");
    }

    #[test]
    fn test_parse_property_case_insensitive() {
        let line = "email;type=work:john@work.com";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.get("TYPE"), Some(&"work".to_string()));
        assert_eq!(property.value, "john@work.com");
    }

    #[test]
    fn test_parse_property_missing_colon() {
        let line = "EMAIL;TYPE=WORK";
        let result = parse_property_line(line);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), CcdrError::Validation(_)));
    }

    #[test]
    fn test_parse_property_empty_name() {
        let line = ";TYPE=WORK:value";
        let result = parse_property_line(line);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), CcdrError::Validation(_)));
    }

    #[test]
    fn test_parse_property_malformed_param() {
        let line = "EMAIL;=WORK;TYPE=HOME:john@example.com";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 1); // Malformed param should be skipped
        assert_eq!(property.params.get("TYPE"), Some(&"HOME".to_string()));
    }

    #[test]
    fn test_strip_quotes() {
        assert_eq!(strip_quotes(r#""quoted""#), "quoted");
        assert_eq!(strip_quotes("'quoted'"), "quoted");
        assert_eq!(strip_quotes("not quoted"), "not quoted");
        assert_eq!(strip_quotes(r#""partial"#), r#""partial"#);
        assert_eq!(strip_quotes(""), "");
        assert_eq!(strip_quotes(r#""""#), "");
    }

    #[test]
    fn test_parse_property_whitespace_handling() {
        let line = "  EMAIL  ;  TYPE = WORK  ;  PREF = 1  :  john@work.com  ";
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.get("TYPE"), Some(&"WORK".to_string()));
        assert_eq!(property.params.get("PREF"), Some(&"1".to_string()));
        assert_eq!(property.value, "  john@work.com  "); // Value should preserve whitespace
    }
}
