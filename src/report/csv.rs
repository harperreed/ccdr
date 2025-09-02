// ABOUTME: CSV report formatting for contact corruption detection results.
// ABOUTME: Provides structured CSV output with fixed headers for data analysis tools.

use crate::detector::{DetectedIssue, IssueSeverity};
use crate::report::Statistics;
use csv::Writer;
use std::io::Write;

/// Standard CSV headers for report output
const CSV_HEADERS: &[&str] = &[
    "severity",
    "description",
    "file",
    "card_index",
    "contact_name",
    "email",
];

/// CSV record representing a single issue occurrence
#[derive(Debug, Clone)]
pub struct CsvRecord {
    pub severity: String,
    pub description: String,
    pub file: String,
    pub card_index: String,
    pub contact_name: String,
    pub email: String,
}

/// Render issues as CSV format to a Write sink
pub fn write_csv<W: Write>(
    writer: W,
    issues: &[DetectedIssue],
    _stats: &Statistics, // Stats not used in CSV format, reserved for future use
) -> crate::Result<()> {
    let mut csv_writer = Writer::from_writer(writer);

    // Write headers
    csv_writer
        .write_record(CSV_HEADERS)
        .map_err(|e| crate::CcdrError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

    // Write each issue as one or more CSV records (one per affected item)
    for issue in issues {
        let severity_str = severity_to_string(&issue.severity);

        if issue.affected_items.is_empty() {
            // Issue with no affected items - write a single record with empty fields
            let record = CsvRecord {
                severity: severity_str.to_string(),
                description: issue.description.clone(),
                file: String::new(),
                card_index: String::new(),
                contact_name: String::new(),
                email: String::new(),
            };
            write_csv_record(&mut csv_writer, &record)?;
        } else {
            // Write one record per affected item
            for item in &issue.affected_items {
                let record = CsvRecord {
                    severity: severity_str.to_string(),
                    description: issue.description.clone(),
                    file: sanitize_file_path(&item.file_path.display().to_string()),
                    card_index: item.card_index.map(|i| i.to_string()).unwrap_or_default(),
                    contact_name: item.contact_name.as_ref().cloned().unwrap_or_default(),
                    email: item.contact_email.as_ref().cloned().unwrap_or_default(),
                };
                write_csv_record(&mut csv_writer, &record)?;
            }
        }
    }

    csv_writer
        .flush()
        .map_err(|e| crate::CcdrError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?;

    Ok(())
}

/// Convert issues to CSV string format
pub fn render_csv_string(issues: &[DetectedIssue], stats: &Statistics) -> crate::Result<String> {
    let mut buffer = Vec::new();
    write_csv(&mut buffer, issues, stats)?;
    String::from_utf8(buffer).map_err(|e| {
        crate::CcdrError::Validation(format!("Failed to convert CSV to UTF-8 string: {}", e))
    })
}

/// Write a single CSV record to the writer
fn write_csv_record<W: Write>(writer: &mut Writer<W>, record: &CsvRecord) -> crate::Result<()> {
    writer
        .write_record([
            &record.severity,
            &record.description,
            &record.file,
            &record.card_index,
            &record.contact_name,
            &record.email,
        ])
        .map_err(|e| crate::CcdrError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))
}

/// Convert IssueSeverity to lowercase string representation for CSV
fn severity_to_string(severity: &IssueSeverity) -> &'static str {
    match severity {
        IssueSeverity::Critical => "critical",
        IssueSeverity::High => "high",
        IssueSeverity::Medium => "medium",
        IssueSeverity::Low => "low",
        IssueSeverity::Info => "info",
    }
}

/// Sanitize file path for privacy protection
fn sanitize_file_path(file_path: &str) -> String {
    // Extract only the filename for privacy, unless it's a relative path
    if file_path.starts_with('/') || file_path.contains('\\') {
        // Absolute path - extract filename only
        std::path::Path::new(file_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(file_path)
            .to_string()
    } else {
        // Relative path - keep as-is
        file_path.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::detector::{AffectedItem, DetectedIssue, IssueSeverity};
    use std::path::PathBuf;
    use std::time::Duration;

    fn create_test_issue(severity: IssueSeverity, description: &str) -> DetectedIssue {
        DetectedIssue {
            severity,
            description: description.to_string(),
            affected_items: vec![AffectedItem {
                file_path: PathBuf::from("test.vcf"),
                card_index: Some(0),
                contact_name: Some("Test Contact".to_string()),
                contact_email: Some("test@example.com".to_string()),
            }],
        }
    }

    fn create_test_stats() -> Statistics {
        Statistics::new(100, 5, Duration::from_secs(2))
    }

    #[test]
    fn test_csv_headers() {
        let issues = vec![];
        let stats = create_test_stats();
        let csv_string = render_csv_string(&issues, &stats).unwrap();

        let lines: Vec<&str> = csv_string.lines().collect();
        assert_eq!(lines.len(), 1); // Only header line
        assert_eq!(
            lines[0],
            "severity,description,file,card_index,contact_name,email"
        );
    }

    #[test]
    fn test_csv_single_issue() {
        let issues = vec![create_test_issue(
            IssueSeverity::High,
            "Test issue with comma, quotes",
        )];
        let stats = create_test_stats();
        let csv_string = render_csv_string(&issues, &stats).unwrap();

        let lines: Vec<&str> = csv_string.lines().collect();
        assert_eq!(lines.len(), 2); // Header + 1 data line

        // Check header
        assert_eq!(
            lines[0],
            "severity,description,file,card_index,contact_name,email"
        );

        // Check data row
        let expected =
            "high,\"Test issue with comma, quotes\",test.vcf,0,Test Contact,test@example.com";
        assert_eq!(lines[1], expected);
    }

    #[test]
    fn test_csv_multiple_affected_items() {
        let issue = DetectedIssue {
            severity: IssueSeverity::Medium,
            description: "Issue affecting multiple items".to_string(),
            affected_items: vec![
                AffectedItem {
                    file_path: PathBuf::from("file1.vcf"),
                    card_index: Some(0),
                    contact_name: Some("Contact 1".to_string()),
                    contact_email: Some("contact1@example.com".to_string()),
                },
                AffectedItem {
                    file_path: PathBuf::from("file2.vcf"),
                    card_index: Some(5),
                    contact_name: Some("Contact 2".to_string()),
                    contact_email: Some("contact2@example.com".to_string()),
                },
            ],
        };

        let issues = vec![issue];
        let stats = create_test_stats();
        let csv_string = render_csv_string(&issues, &stats).unwrap();

        let lines: Vec<&str> = csv_string.lines().collect();
        assert_eq!(lines.len(), 3); // Header + 2 data lines (one per affected item)

        // Both data lines should have the same description but different affected item info
        assert!(lines[1].contains("Issue affecting multiple items"));
        assert!(lines[2].contains("Issue affecting multiple items"));
        assert!(lines[1].contains("Contact 1"));
        assert!(lines[2].contains("Contact 2"));
        assert!(lines[1].contains("file1.vcf"));
        assert!(lines[2].contains("file2.vcf"));
    }

    #[test]
    fn test_csv_empty_affected_items() {
        let issue = DetectedIssue {
            severity: IssueSeverity::Info,
            description: "Issue with no affected items".to_string(),
            affected_items: vec![],
        };

        let issues = vec![issue];
        let stats = create_test_stats();
        let csv_string = render_csv_string(&issues, &stats).unwrap();

        let lines: Vec<&str> = csv_string.lines().collect();
        assert_eq!(lines.len(), 2); // Header + 1 data line

        // Data line should have issue info but empty affected item fields
        assert_eq!(lines[1], "info,Issue with no affected items,,,,");
    }

    #[test]
    fn test_csv_optional_fields() {
        let issue = DetectedIssue {
            severity: IssueSeverity::Low,
            description: "Issue with missing optional fields".to_string(),
            affected_items: vec![AffectedItem {
                file_path: PathBuf::from("partial.vcf"),
                card_index: None,   // Missing card index
                contact_name: None, // Missing contact name
                contact_email: Some("email@example.com".to_string()),
            }],
        };

        let issues = vec![issue];
        let stats = create_test_stats();
        let csv_string = render_csv_string(&issues, &stats).unwrap();

        let lines: Vec<&str> = csv_string.lines().collect();
        assert_eq!(lines.len(), 2);

        // Check that missing fields are handled correctly (empty strings)
        let expected = "low,Issue with missing optional fields,partial.vcf,,,email@example.com";
        assert_eq!(lines[1], expected);
    }

    #[test]
    fn test_csv_special_characters() {
        let issue = DetectedIssue {
            severity: IssueSeverity::Critical,
            description: "Issue with \"quotes\", commas, and\nnewlines".to_string(),
            affected_items: vec![AffectedItem {
                file_path: PathBuf::from("special.vcf"),
                card_index: Some(10),
                contact_name: Some("Name with, comma".to_string()),
                contact_email: Some("email\"quoted\"@example.com".to_string()),
            }],
        };

        let issues = vec![issue];
        let stats = create_test_stats();
        let csv_string = render_csv_string(&issues, &stats).unwrap();

        // Should not panic and should properly escape/quote fields
        assert!(csv_string.contains("critical"));
        assert!(csv_string.contains("special.vcf"));
        assert!(csv_string.contains("10"));
    }

    #[test]
    fn test_severity_strings() {
        assert_eq!(severity_to_string(&IssueSeverity::Critical), "critical");
        assert_eq!(severity_to_string(&IssueSeverity::High), "high");
        assert_eq!(severity_to_string(&IssueSeverity::Medium), "medium");
        assert_eq!(severity_to_string(&IssueSeverity::Low), "low");
        assert_eq!(severity_to_string(&IssueSeverity::Info), "info");
    }

    #[test]
    fn test_csv_round_trip_parsing() {
        let issues = vec![create_test_issue(IssueSeverity::High, "Parse test issue")];
        let stats = create_test_stats();
        let csv_string = render_csv_string(&issues, &stats).unwrap();

        // Parse the CSV back using csv crate
        let mut reader = csv::Reader::from_reader(csv_string.as_bytes());

        // Check headers
        let headers = reader.headers().unwrap();
        assert_eq!(headers.len(), 6);
        assert_eq!(headers.get(0).unwrap(), "severity");
        assert_eq!(headers.get(1).unwrap(), "description");
        assert_eq!(headers.get(2).unwrap(), "file");
        assert_eq!(headers.get(3).unwrap(), "card_index");
        assert_eq!(headers.get(4).unwrap(), "contact_name");
        assert_eq!(headers.get(5).unwrap(), "email");

        // Check data row
        let mut records = reader.records();
        let record = records.next().unwrap().unwrap();
        assert_eq!(record.get(0).unwrap(), "high");
        assert_eq!(record.get(1).unwrap(), "Parse test issue");
        assert_eq!(record.get(2).unwrap(), "test.vcf");
        assert_eq!(record.get(3).unwrap(), "0");
        assert_eq!(record.get(4).unwrap(), "Test Contact");
        assert_eq!(record.get(5).unwrap(), "test@example.com");

        // Should have exactly one record
        assert!(records.next().is_none());
    }
}
