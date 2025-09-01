// ABOUTME: Filesystem scanner for VCard file discovery and parsing.
// ABOUTME: Handles recursive directory traversal, glob filtering, and file parsing with UTF-8 encoding.

use crate::model::Contact;
use crate::parser::{parse_vcard_str, Encoding, EncodingDetector, ParserConfig};
use crate::Result;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Options for scanning the filesystem for VCard files
#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub recursive: bool,
    pub file_extensions: Vec<String>, // File extensions to match (e.g., "vcf", "vcard")
    pub one_per_file: bool,           // Placeholder for future use
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            recursive: true,
            file_extensions: vec!["vcf".to_string()],
            one_per_file: false,
        }
    }
}

/// Discover VCard files in a directory based on scan options
///
/// Uses walkdir for directory traversal and matches files by extension
/// (case-insensitive, e.g., "vcf" matches "contact.vcf" and "Contact.VCF").
///
/// # Arguments
/// * `root` - Root directory to start scanning
/// * `opts` - Scan options including recursion and file extensions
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

        // Check if file matches any file extension
        if matches_file_extensions(path, &opts.file_extensions) {
            matching_files.push(path.to_path_buf());
        }
    }

    // Sort for deterministic output
    matching_files.sort();
    Ok(matching_files)
}

/// Check if a file path matches any of the specified file extensions
///
/// Performs case-insensitive extension matching using proper file extension logic.
fn matches_file_extensions(path: &Path, extensions: &[String]) -> bool {
    if extensions.is_empty() {
        return true; // No extensions means match all files
    }

    let file_extension = match path.extension().and_then(|ext| ext.to_str()) {
        Some(ext) => ext.to_lowercase(),
        None => return false, // No extension
    };

    for extension in extensions {
        let extension_lower = extension.to_lowercase();
        if file_extension == extension_lower {
            return true;
        }
    }

    false
}

/// Parse a VCard file into Contact objects with automatic encoding detection
///
/// Reads the file as raw bytes, detects encoding using BOM detection,
/// then decodes and parses using the VCard parser.
///
/// # Arguments
/// * `path` - Path to the VCard file
/// * `parser_cfg` - Parser configuration for handling malformed properties
///
/// # Returns
/// Vector of Contact objects parsed from the file
pub fn parse_file_to_contacts(path: &Path, parser_cfg: &ParserConfig) -> Result<Vec<Contact>> {
    // Read file as raw bytes to detect encoding
    let bytes = fs::read(path).map_err(crate::error::CcdrError::Io)?;

    // Detect encoding from BOM or default to UTF-8
    let encoding = EncodingDetector::detect_prefix(&bytes);

    // Decode based on detected encoding
    let content =
        decode_bytes(&bytes, encoding).map_err(|e| crate::error::CcdrError::Encoding {
            file: path.to_path_buf(),
            message: format!("Failed to decode file with encoding {:?}: {}", encoding, e),
        })?;

    parse_vcard_str(&content, path, parser_cfg)
}

/// Decode bytes to string based on the detected encoding
fn decode_bytes(
    bytes: &[u8],
    encoding: Encoding,
) -> std::result::Result<String, Box<dyn std::error::Error + Send + Sync>> {
    match encoding {
        Encoding::Utf8 => {
            // Handle UTF-8 BOM if present
            let start_offset =
                if bytes.len() >= 3 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
                    3 // Skip UTF-8 BOM
                } else {
                    0
                };
            String::from_utf8(bytes[start_offset..].to_vec()).map_err(|e| e.into())
        }
        Encoding::Utf16Le => {
            // Handle UTF-16 LE BOM if present
            let start_offset = if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
                2 // Skip UTF-16 LE BOM
            } else {
                0
            };

            // Convert bytes to u16 values in little-endian format
            let u16_bytes = &bytes[start_offset..];
            if u16_bytes.len() % 2 != 0 {
                return Err("Invalid UTF-16 LE: odd number of bytes".into());
            }

            let u16_values: Vec<u16> = u16_bytes
                .chunks_exact(2)
                .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                .collect();

            String::from_utf16(&u16_values).map_err(|e| e.into())
        }
        Encoding::Utf16Be => {
            // Handle UTF-16 BE BOM if present
            let start_offset = if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
                2 // Skip UTF-16 BE BOM
            } else {
                0
            };

            // Convert bytes to u16 values in big-endian format
            let u16_bytes = &bytes[start_offset..];
            if u16_bytes.len() % 2 != 0 {
                return Err("Invalid UTF-16 BE: odd number of bytes".into());
            }

            let u16_values: Vec<u16> = u16_bytes
                .chunks_exact(2)
                .map(|chunk| u16::from_be_bytes([chunk[0], chunk[1]]))
                .collect();

            String::from_utf16(&u16_values).map_err(|e| e.into())
        }
        Encoding::Windows1252 | Encoding::Iso8859_1 => {
            // For these single-byte encodings, we'll fall back to UTF-8 for now
            // A full implementation would use a proper charset conversion library
            Ok(String::from_utf8_lossy(bytes).into_owned())
        }
    }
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
        assert_eq!(opts.file_extensions, vec!["vcf"]);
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
            file_extensions: vec!["vcf".to_string()],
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
            file_extensions: vec!["vcf".to_string()],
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
            file_extensions: vec!["vcf".to_string(), "vcard".to_string()],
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
    fn test_matches_file_extensions_case_insensitive() {
        let path = Path::new("Contact.VCF");
        let extensions = vec!["vcf".to_string()];

        assert!(matches_file_extensions(path, &extensions));
    }

    #[test]
    fn test_matches_file_extensions_empty() {
        let path = Path::new("any_file.txt");
        let extensions = vec![];

        assert!(matches_file_extensions(path, &extensions));
    }

    #[test]
    fn test_matches_file_extensions_no_match() {
        let path = Path::new("document.txt");
        let extensions = vec!["vcf".to_string()];

        assert!(!matches_file_extensions(path, &extensions));
    }

    #[test]
    fn test_matches_file_extensions_no_extension() {
        let path = Path::new("filename_no_extension");
        let extensions = vec!["vcf".to_string()];

        assert!(!matches_file_extensions(path, &extensions));
    }

    #[test]
    fn test_matches_file_extensions_multiple() {
        let path = Path::new("contact.vcard");
        let extensions = vec!["vcf".to_string(), "vcard".to_string()];

        assert!(matches_file_extensions(path, &extensions));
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

    #[test]
    fn test_parse_file_to_contacts_with_utf8_bom() {
        let temp_dir = TempDir::new().unwrap();
        let root = temp_dir.path();

        // Create file with UTF-8 BOM
        let vcard_content = "BEGIN:VCARD\nVERSION:3.0\nFN:John Doe\nEND:VCARD";
        let mut content_with_bom = vec![0xEF, 0xBB, 0xBF]; // UTF-8 BOM
        content_with_bom.extend_from_slice(vcard_content.as_bytes());

        let file_path = root.join("utf8_bom.vcf");
        fs::write(&file_path, content_with_bom).unwrap();

        let config = ParserConfig::default();
        let contacts = parse_file_to_contacts(&file_path, &config).unwrap();

        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].identity.full_name.as_ref().unwrap(), "John Doe");
    }

    #[test]
    fn test_decode_bytes_utf8() {
        let content = "Hello, World!";
        let bytes = content.as_bytes();
        let decoded = decode_bytes(bytes, Encoding::Utf8).unwrap();
        assert_eq!(decoded, content);
    }

    #[test]
    fn test_decode_bytes_utf8_with_bom() {
        let content = "Hello, World!";
        let mut bytes = vec![0xEF, 0xBB, 0xBF]; // UTF-8 BOM
        bytes.extend_from_slice(content.as_bytes());
        let decoded = decode_bytes(&bytes, Encoding::Utf8).unwrap();
        assert_eq!(decoded, content);
    }

    #[test]
    fn test_decode_bytes_utf16le() {
        // "Hi" in UTF-16 LE with BOM
        let bytes = vec![0xFF, 0xFE, 0x48, 0x00, 0x69, 0x00]; // BOM + "Hi"
        let decoded = decode_bytes(&bytes, Encoding::Utf16Le).unwrap();
        assert_eq!(decoded, "Hi");
    }

    #[test]
    fn test_decode_bytes_utf16be() {
        // "Hi" in UTF-16 BE with BOM
        let bytes = vec![0xFE, 0xFF, 0x00, 0x48, 0x00, 0x69]; // BOM + "Hi"
        let decoded = decode_bytes(&bytes, Encoding::Utf16Be).unwrap();
        assert_eq!(decoded, "Hi");
    }
}
