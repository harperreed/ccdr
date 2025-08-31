// ABOUTME: Error types and result alias for the ccdr crate.
// ABOUTME: Provides centralized error handling with thiserror-based error enum and standard Result type alias.

use std::error::Error;
use std::path::PathBuf;

use thiserror::Error;

/// Main error type for ccdr operations
#[derive(Error, Debug)]
pub enum CcdrError {
    /// I/O operation failed
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Configuration error
    #[error("Configuration error: {0}")]
    Config(String),

    /// Parse error with file context
    #[error("Parse error in file {file}: {message}")]
    Parse {
        file: PathBuf,
        message: String,
        #[source]
        source: Option<Box<dyn Error + Send + Sync>>,
    },

    /// Detection engine error
    #[error("Detection error: {0}")]
    Detection(String),

    /// Encoding detection error
    #[error("Encoding error in file {file}: {message}")]
    Encoding { file: PathBuf, message: String },

    /// Repair operation error
    #[error("Repair error: {0}")]
    Repair(String),

    /// Validation error
    #[error("Validation error: {0}")]
    Validation(String),
}

/// Result type alias for ccdr operations
pub type Result<T> = std::result::Result<T, CcdrError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[test]
    fn test_io_error_conversion() {
        let io_err = io::Error::new(io::ErrorKind::NotFound, "file not found");
        let ccdr_err: CcdrError = io_err.into();
        match ccdr_err {
            CcdrError::Io(_) => {}
            _ => panic!("Expected Io variant"),
        }
    }

    #[test]
    fn test_config_error_display() {
        let err = CcdrError::Config("invalid threshold value".to_string());
        let display = format!("{}", err);
        assert_eq!(display, "Configuration error: invalid threshold value");
    }

    #[test]
    fn test_parse_error_display() {
        let err = CcdrError::Parse {
            file: PathBuf::from("/test/file.vcf"),
            message: "malformed property line".to_string(),
            source: None,
        };
        let display = format!("{}", err);
        assert_eq!(
            display,
            "Parse error in file /test/file.vcf: malformed property line"
        );
    }

    #[test]
    fn test_parse_error_with_source() {
        let source_err = io::Error::new(io::ErrorKind::InvalidData, "bad data");
        let err = CcdrError::Parse {
            file: PathBuf::from("/test/file.vcf"),
            message: "failed to read property".to_string(),
            source: Some(Box::new(source_err)),
        };
        let display = format!("{}", err);
        assert_eq!(
            display,
            "Parse error in file /test/file.vcf: failed to read property"
        );

        // Test that source is accessible
        assert!(err.source().is_some());
    }

    #[test]
    fn test_encoding_error_display() {
        let err = CcdrError::Encoding {
            file: PathBuf::from("/test/file.vcf"),
            message: "unsupported encoding".to_string(),
        };
        let display = format!("{}", err);
        assert_eq!(
            display,
            "Encoding error in file /test/file.vcf: unsupported encoding"
        );
    }

    #[test]
    fn test_detection_error_display() {
        let err = CcdrError::Detection("rule execution failed".to_string());
        let display = format!("{}", err);
        assert_eq!(display, "Detection error: rule execution failed");
    }

    #[test]
    fn test_repair_error_display() {
        let err = CcdrError::Repair("backup creation failed".to_string());
        let display = format!("{}", err);
        assert_eq!(display, "Repair error: backup creation failed");
    }

    #[test]
    fn test_validation_error_display() {
        let err = CcdrError::Validation("regex compilation failed".to_string());
        let display = format!("{}", err);
        assert_eq!(display, "Validation error: regex compilation failed");
    }
}
