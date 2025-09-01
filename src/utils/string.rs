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

        // Step 4: Strip surrounding quotes from local part and lowercase
        let local_unquoted = strip_surrounding_quotes(local_part);
        let local_normalized = local_unquoted.to_lowercase();

        // Step 5: Lowercase and IDNA encode domain part
        let domain_normalized = normalize_domain(domain_part);

        format!("{}@{}", local_normalized, domain_normalized)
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

/// Strip surrounding quotes if present
fn strip_surrounding_quotes(input: &str) -> Cow<str> {
    if input.len() >= 2 && input.starts_with('"') && input.ends_with('"') {
        Cow::Borrowed(&input[1..input.len() - 1])
    } else {
        Cow::Borrowed(input)
    }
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
        let expected = "user@domain@example.com";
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
}
