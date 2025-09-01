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

    // Split property spec by semicolons, respecting quoted values
    let parts = split_parameters(property_spec);
    if parts.is_empty() {
        return Err(CcdrError::Validation(
            "Empty property specification".to_string(),
        ));
    }

    let name = parts[0].trim().to_uppercase();
    if name.is_empty() {
        return Err(CcdrError::Validation("Empty property name".to_string()));
    }

    let mut params = IndexMap::new();

    // Parse parameters (skip first part which is the property name)
    for param_part in &parts[1..] {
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

/// Split parameter string by semicolons, respecting quoted values
///
/// This function properly handles semicolons inside quoted parameter values.
/// For example: `NAME;TYPE="work,home";PREF` becomes `["NAME", "TYPE=\"work,home\"", "PREF"]`
fn split_parameters(input: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut quote_char = '\0';

    for ch in input.chars() {
        match ch {
            '"' | '\'' if !in_quotes => {
                in_quotes = true;
                quote_char = ch;
                current.push(ch);
            }
            ch if in_quotes && ch == quote_char => {
                in_quotes = false;
                quote_char = '\0';
                current.push(ch);
            }
            ';' if !in_quotes => {
                result.push(current.clone());
                current.clear();
            }
            _ => {
                current.push(ch);
            }
        }
    }

    // Don't forget the last part
    result.push(current);

    result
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

    #[test]
    fn test_parse_property_semicolon_in_quoted_param() {
        let line = r#"EMAIL;NOTE="office;room 123";TYPE=WORK:john@work.com"#;
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 2);
        assert_eq!(
            property.params.get("NOTE"),
            Some(&"office;room 123".to_string())
        );
        assert_eq!(property.params.get("TYPE"), Some(&"WORK".to_string()));
        assert_eq!(property.value, "john@work.com");
    }

    #[test]
    fn test_parse_property_nested_quotes_in_param() {
        let line = r#"EMAIL;NOTE="she said \"hello\"":john@example.com"#;
        let property = parse_property_line(line).unwrap();

        assert_eq!(property.name, "EMAIL");
        assert_eq!(property.params.len(), 1);
        // Note: We don't handle escaped quotes, just the outer ones
        assert_eq!(
            property.params.get("NOTE"),
            Some(&r#"she said \"hello\""#.to_string())
        );
    }

    #[test]
    fn test_parse_property_empty_input() {
        let line = "";
        let result = parse_property_line(line);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), CcdrError::Validation(_)));
    }

    #[test]
    fn test_parse_property_only_colon() {
        let line = ":";
        let result = parse_property_line(line);

        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), CcdrError::Validation(_)));
    }

    #[test]
    fn test_split_parameters() {
        assert_eq!(
            split_parameters("NAME;TYPE=WORK;PREF"),
            vec!["NAME", "TYPE=WORK", "PREF"]
        );
        assert_eq!(
            split_parameters(r#"NAME;TYPE="work;home";PREF"#),
            vec!["NAME", r#"TYPE="work;home""#, "PREF"]
        );
        assert_eq!(split_parameters("NAME"), vec!["NAME"]);
        assert_eq!(split_parameters(""), vec![""]);
        assert_eq!(split_parameters(";TYPE=WORK"), vec!["", "TYPE=WORK"]);
    }
}
