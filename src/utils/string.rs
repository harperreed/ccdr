// ABOUTME: String utility functions for email normalization and text processing.
// ABOUTME: Handles whitespace, encoding, internationalization, and format standardization.

use std::borrow::Cow;

/// Normalize an email address for consistent comparison and storage
///
/// Performs the following transformations:
/// - Trim leading/trailing whitespace
/// - Collapse inner whitespace to single spaces
/// - Lowercase both local and domain parts
/// - Apply IDNA encoding to domain part
/// - Remove zero-width characters
/// - Strip surrounding quotes from local part
pub fn normalize_email(raw: &str) -> String {
    // Step 1: Trim and remove zero-width characters
    let trimmed = raw.trim();
    let no_zero_width = remove_zero_width_chars(trimmed);

    // Step 2: Collapse inner whitespace
    let collapsed = collapse_whitespace(&no_zero_width);

    // Step 3: Split at @ and process local/domain parts
    if let Some(at_pos) = collapsed.rfind('@') {
        let (local_part, domain_part) = collapsed.split_at(at_pos);
        let domain_part = &domain_part[1..]; // Skip the @ character

        // Check for empty domain or local part
        if domain_part.trim().is_empty() {
            // Empty domain, treat as invalid - just return normalized without @
            let unquoted = strip_surrounding_quotes(&collapsed);
            return unquoted.to_lowercase();
        }

        if local_part.trim().is_empty() {
            // Empty local part, treat as invalid - just return normalized without @
            let unquoted = strip_surrounding_quotes(&collapsed);
            return unquoted.to_lowercase();
        }

        // Step 4: Strip surrounding quotes from local part and lowercase
        let local_unquoted = strip_surrounding_quotes(local_part);
        let local_normalized = local_unquoted.to_lowercase();

        // Step 5: Lowercase and IDNA encode domain part
        let domain_normalized = normalize_domain(domain_part);

        let result = format!("{}@{}", local_normalized, domain_normalized);

        // Basic validation: ensure result looks reasonable
        if is_reasonable_email(&result) {
            result
        } else {
            // Fall back to treating entire input as non-email
            let unquoted = strip_surrounding_quotes(&collapsed);
            unquoted.to_lowercase()
        }
    } else {
        // No @ found, strip quotes from entire string and return lowercased
        let unquoted = strip_surrounding_quotes(&collapsed);
        unquoted.to_lowercase()
    }
}

/// Remove zero-width characters (zero-width space, zero-width joiner, etc.)
fn remove_zero_width_chars(input: &str) -> String {
    input.chars().filter(|&c| !is_zero_width_char(c)).collect()
}

/// Check if a character is zero-width
fn is_zero_width_char(c: char) -> bool {
    matches!(
        c,
        '\u{200B}' | // Zero-width space
        '\u{200C}' | // Zero-width non-joiner
        '\u{200D}' | // Zero-width joiner
        '\u{2060}' | // Word joiner
        '\u{FEFF}' // Zero-width no-break space (BOM)
    )
}

/// Strip surrounding quotes if present (supports ASCII and Unicode quotes)
fn strip_surrounding_quotes(input: &str) -> Cow<str> {
    if input.len() >= 2 {
        let chars: Vec<char> = input.chars().collect();
        if chars.len() >= 2 {
            let first = chars[0];
            let last = chars[chars.len() - 1];

            // Check for matching quote pairs
            if (first == '"' && last == '"') ||
               (first == '\u{201C}' && last == '\u{201D}') || // "curly double quotes"
               (first == '\u{201E}' && last == '\u{201D}') || // „reverse curly quotes"
               (first == '\'' && last == '\'') ||
               (first == '\u{2018}' && last == '\u{2019}') || // 'curly single quotes'
               (first == '\u{201A}' && last == '\u{2019}')
            {
                // ‚reverse curly quotes'
                // Extract middle part
                let start_bytes = first.len_utf8();
                let end_bytes = last.len_utf8();
                let middle = &input[start_bytes..input.len() - end_bytes];
                return Cow::Borrowed(middle);
            }
        }
    }
    Cow::Borrowed(input)
}

/// Collapse consecutive whitespace to single spaces
fn collapse_whitespace(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Normalize domain part with lowercase and IDNA encoding
fn normalize_domain(domain: &str) -> String {
    let lowercased = domain.to_lowercase();

    // Apply IDNA encoding
    match idna::domain_to_ascii(&lowercased) {
        Ok(ascii_domain) => ascii_domain,
        Err(_) => lowercased, // Fall back to original if IDNA fails
    }
}

/// Basic validation to check if a string looks like a reasonable email
fn is_reasonable_email(email: &str) -> bool {
    // Very basic checks - not full RFC validation, just sanity
    if email.len() > 320 {
        return false; // Too long
    }

    let at_count = email.chars().filter(|&c| c == '@').count();
    if at_count != 1 {
        return false; // Must have exactly one @
    }

    if let Some(at_pos) = email.find('@') {
        let local_part = &email[..at_pos];
        let domain_part = &email[at_pos + 1..];

        // Local part checks
        if local_part.is_empty() || local_part.len() > 64 {
            return false;
        }

        // Domain part checks
        if domain_part.is_empty() || domain_part.len() > 253 {
            return false;
        }

        // Domain must contain at least one dot
        if !domain_part.contains('.') {
            return false;
        }

        // Domain can't start or end with dot or dash
        if domain_part.starts_with('.')
            || domain_part.ends_with('.')
            || domain_part.starts_with('-')
            || domain_part.ends_with('-')
        {
            return false;
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_email_basic() {
        let input = "  John.Doe@EXAMPLE.COM  ";
        let expected = "john.doe@example.com";
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_idna() {
        let input = "büro@exämple.org";
        let expected = "büro@xn--exmple-cua.org";
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_zero_width_chars() {
        let input = "test\u{200B}@\u{200C}example\u{200D}.com";
        let expected = "test@example.com";
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_quoted() {
        let input = "\"quoted.user\"@example.com";
        let expected = "quoted.user@example.com";
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_whitespace_collapse() {
        let input = "user  name@example.com";
        let expected = "user name@example.com";
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_no_at_symbol() {
        let input = "  NOT AN EMAIL  ";
        let expected = "not an email";
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_multiple_at_symbols() {
        // Should use the rightmost @ for splitting
        let input = "user@domain@example.com";
        let expected = "user@domain@example.com"; // Local part includes first @
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_remove_zero_width_chars() {
        let input = "test\u{200B}string\u{200C}with\u{200D}zero\u{2060}width\u{FEFF}";
        let expected = "teststringwithzerowidth";
        assert_eq!(remove_zero_width_chars(input), expected);
    }

    #[test]
    fn test_strip_surrounding_quotes() {
        assert_eq!(strip_surrounding_quotes("\"quoted\""), "quoted");
        assert_eq!(strip_surrounding_quotes("not quoted"), "not quoted");
        assert_eq!(strip_surrounding_quotes("\"partial"), "\"partial");
        assert_eq!(strip_surrounding_quotes("\"\""), "");
    }

    #[test]
    fn test_collapse_whitespace() {
        assert_eq!(
            collapse_whitespace("  multiple   spaces  "),
            "multiple spaces"
        );
        assert_eq!(collapse_whitespace("single"), "single");
        assert_eq!(collapse_whitespace("  "), "");
    }

    #[test]
    fn test_normalize_domain() {
        assert_eq!(normalize_domain("EXAMPLE.COM"), "example.com");
        assert_eq!(normalize_domain("exämple.org"), "xn--exmple-cua.org");
        assert_eq!(normalize_domain("test.co.uk"), "test.co.uk");
    }

    #[test]
    fn test_normalize_email_empty_domain() {
        let input = "user@";
        let expected = "user@"; // Falls back to non-email normalization
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_empty_local() {
        let input = "@example.com";
        let expected = "@example.com"; // Falls back to non-email normalization
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_normalize_email_unicode_quotes() {
        assert_eq!(
            normalize_email("\u{201C}quoted.user\u{201D}@example.com"),
            "quoted.user@example.com"
        );
        assert_eq!(
            normalize_email("\u{2018}quoted.user\u{2019}@example.com"),
            "quoted.user@example.com"
        );
        assert_eq!(
            normalize_email("\u{201A}quoted.user\u{2019}@example.com"),
            "quoted.user@example.com"
        );
    }

    #[test]
    fn test_normalize_email_invalid_format() {
        // No dot in domain - should fall back to non-email
        let input = "user@localhost";
        let expected = "user@localhost";
        assert_eq!(normalize_email(input), expected);
    }

    #[test]
    fn test_is_reasonable_email() {
        assert!(is_reasonable_email("test@example.com"));
        assert!(is_reasonable_email("user.name@sub.example.org"));

        assert!(!is_reasonable_email("@example.com")); // Empty local
        assert!(!is_reasonable_email("user@")); // Empty domain
        assert!(!is_reasonable_email("user@localhost")); // No dot in domain
        assert!(!is_reasonable_email("user@@example.com")); // Multiple @
        assert!(!is_reasonable_email("user@.example.com")); // Domain starts with dot
        assert!(!is_reasonable_email("user@example.com.")); // Domain ends with dot
    }

    #[test]
    fn test_strip_unicode_quotes() {
        assert_eq!(strip_surrounding_quotes("\u{201C}quoted\u{201D}"), "quoted");
        assert_eq!(strip_surrounding_quotes("\u{2018}quoted\u{2019}"), "quoted");
        assert_eq!(strip_surrounding_quotes("\u{201A}quoted\u{2019}"), "quoted");
        assert_eq!(
            strip_surrounding_quotes("\u{2018}mixed\u{201D}"),
            "\u{2018}mixed\u{201D}"
        ); // Mismatched
    }
}
