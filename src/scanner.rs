// ABOUTME: Filesystem scanner for VCard file discovery and parsing.
// ABOUTME: Handles recursive directory traversal, glob filtering, and file parsing with UTF-8 encoding.

use crate::model::Contact;
use crate::parser::{parse_vcard_str, ParserConfig};
use crate::Result;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Options for scanning the filesystem for VCard files
#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub recursive: bool,
    pub glob: Vec<String>,
    pub one_per_file: bool, // Placeholder for future use
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            recursive: true,
            glob: vec![".vcf".to_string()],
            one_per_file: false,
        }
    }
}

/// Discover VCard files in a directory based on scan options
///
/// Uses walkdir for directory traversal and applies glob filters as case-insensitive
/// suffix matches (e.g., ".vcf" matches "contact.vcf" and "Contact.VCF").
///
/// # Arguments
/// * `root` - Root directory to start scanning
/// * `opts` - Scan options including recursion and glob patterns
///
/// # Returns
/// Vector of file paths that match the criteria
pub fn discover_files(root: &Path, opts: &ScanOptions) -> Result<Vec<PathBuf>> {
    let mut matching_files = Vec::new();

    let walker = if opts.recursive {
        WalkDir::new(root).into_iter()
    } else {
        WalkDir::new(root).max_depth(1).into_iter()
    };

    for entry in walker {
        let entry = entry.map_err(|e| crate::error::CcdrError::Io(e.into()))?;
        let path = entry.path();

        // Skip directories
        if path.is_dir() {
            continue;
        }

        // Check if file matches any glob pattern (case-insensitive suffix matching)
        if matches_glob_patterns(path, &opts.glob) {
            matching_files.push(path.to_path_buf());
        }
    }

    // Sort for deterministic output
    matching_files.sort();
    Ok(matching_files)
}

/// Check if a file path matches any of the glob patterns
///
/// For now, implements simple case-insensitive suffix matching.
/// Future versions could use a proper glob library.
fn matches_glob_patterns(path: &Path, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return true; // No patterns means match all files
    }

    let path_str = path.to_string_lossy().to_lowercase();

    for pattern in patterns {
        let pattern_lower = pattern.to_lowercase();
        if path_str.ends_with(&pattern_lower) {
            return true;
        }
    }

    false
}

/// Parse a VCard file into Contact objects
///
/// Reads the file as UTF-8 and parses it using the VCard parser.
///
/// # Arguments
/// * `path` - Path to the VCard file
/// * `parser_cfg` - Parser configuration for handling malformed properties
///
/// # Returns
/// Vector of Contact objects parsed from the file
pub fn parse_file_to_contacts(path: &Path, parser_cfg: &ParserConfig) -> Result<Vec<Contact>> {
    let content = fs::read_to_string(path).map_err(crate::error::CcdrError::Io)?;
    parse_vcard_str(&content, path, parser_cfg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::ParserConfig;
    use std::fs;
    use tempfile::TempDir;

    fn create_test_file(dir: &Path, name: &str, content: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, content).unwrap();
        path
    }

    #[test]
    fn test_scan_options_default() {
        let opts = ScanOptions::default();
        assert!(opts.recursive);
        assert_eq!(opts.glob, vec![".vcf"]);
        assert!(!opts.one_per_file);
    }

    #[test]
    fn test_discover_files_recursive() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create test files
        create_test_file(root, "contact1.vcf", "test content");
        create_test_file(root, "contact2.VCF", "test content");
        create_test_file(root, "other.txt", "text content");

        // Create subdirectory
        let sub_dir = root.join("subdir");
        fs::create_dir(&sub_dir).unwrap();
        create_test_file(&sub_dir, "contact3.vcf", "test content");

        let opts = ScanOptions {
            recursive: true,
            glob: vec![".vcf".to_string()],
            one_per_file: false,
        };

        let files = discover_files(root, &opts).unwrap();

        assert_eq!(files.len(), 3);
        assert!(files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact1.vcf"));
        assert!(files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact2.VCF"));
        assert!(files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact3.vcf"));
        assert!(!files.iter().any(|f| f.file_name().unwrap() == "other.txt"));
    }

    #[test]
    fn test_discover_files_non_recursive() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create test files in root
        create_test_file(root, "contact1.vcf", "test content");
        create_test_file(root, "contact2.vcf", "test content");

        // Create subdirectory with file
        let sub_dir = root.join("subdir");
        fs::create_dir(&sub_dir).unwrap();
        create_test_file(&sub_dir, "contact3.vcf", "test content");

        let opts = ScanOptions {
            recursive: false,
            glob: vec![".vcf".to_string()],
            one_per_file: false,
        };

        let files = discover_files(root, &opts).unwrap();

        assert_eq!(files.len(), 2);
        assert!(files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact1.vcf"));
        assert!(files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact2.vcf"));
        assert!(!files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact3.vcf"));
    }

    #[test]
    fn test_discover_files_multiple_globs() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create test files with different extensions
        create_test_file(root, "contact1.vcf", "test content");
        create_test_file(root, "contact2.vcard", "test content");
        create_test_file(root, "other.txt", "text content");

        let opts = ScanOptions {
            recursive: true,
            glob: vec![".vcf".to_string(), ".vcard".to_string()],
            one_per_file: false,
        };

        let files = discover_files(root, &opts).unwrap();

        assert_eq!(files.len(), 2);
        assert!(files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact1.vcf"));
        assert!(files
            .iter()
            .any(|f| f.file_name().unwrap() == "contact2.vcard"));
        assert!(!files.iter().any(|f| f.file_name().unwrap() == "other.txt"));
    }

    #[test]
    fn test_matches_glob_patterns_case_insensitive() {
        let path = Path::new("Contact.VCF");
        let patterns = vec![".vcf".to_string()];

        assert!(matches_glob_patterns(path, &patterns));
    }

    #[test]
    fn test_matches_glob_patterns_empty() {
        let path = Path::new("any_file.txt");
        let patterns = vec![];

        assert!(matches_glob_patterns(path, &patterns));
    }

    #[test]
    fn test_matches_glob_patterns_no_match() {
        let path = Path::new("document.txt");
        let patterns = vec![".vcf".to_string()];

        assert!(!matches_glob_patterns(path, &patterns));
    }

    #[test]
    fn test_parse_file_to_contacts() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        let vcard_content = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
EMAIL:john@example.com
END:VCARD

BEGIN:VCARD
VERSION:3.0
FN:Jane Smith
EMAIL:jane@example.com
END:VCARD"#;

        let file_path = create_test_file(root, "contacts.vcf", vcard_content);
        let config = ParserConfig::default();

        let contacts = parse_file_to_contacts(&file_path, &config).unwrap();

        assert_eq!(contacts.len(), 2);
        assert_eq!(contacts[0].identity.full_name.as_ref().unwrap(), "John Doe");
        assert_eq!(
            contacts[1].identity.full_name.as_ref().unwrap(),
            "Jane Smith"
        );

        // Verify source information
        assert_eq!(contacts[0].source.file_path, file_path);
        assert_eq!(contacts[0].source.card_index, 0);
        assert_eq!(contacts[1].source.card_index, 1);
    }

    #[test]
    fn test_parse_file_to_contacts_nonexistent_file() {
        let config = ParserConfig::default();
        let result = parse_file_to_contacts(Path::new("nonexistent.vcf"), &config);

        assert!(result.is_err());
        match result.unwrap_err() {
            crate::error::CcdrError::Io(_) => {} // Expected
            other => panic!("Expected IO error, got: {:?}", other),
        }
    }
}
