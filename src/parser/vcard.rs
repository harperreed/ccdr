// ABOUTME: VCard line unfolding and basic parsing utilities.
// ABOUTME: Implements RFC 6350 line folding rules for VCard property processing.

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
}
