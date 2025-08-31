// ABOUTME: Configuration types and loading for the ccdr crate.
// ABOUTME: Provides TOML-based configuration with defaults, validation, and structured settings.

use crate::Result;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Top-level configuration structure
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct Config {
    #[serde(default)]
    pub general: GeneralConfig,
    #[serde(default)]
    pub parser: ParserConfig,
    #[serde(default)]
    pub normalization: NormalizationConfig,
    #[serde(default)]
    pub detection: DetectionConfig,
    #[serde(default)]
    pub output: OutputConfig,
    #[serde(default)]
    pub repair: RepairConfig,
    #[serde(default)]
    pub mismatch_patterns: Vec<MismatchPattern>,
}

/// General processing settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GeneralConfig {
    #[serde(default)]
    pub parallel_threads: usize, // 0 is correct default
    #[serde(default = "default_memory_limit_mb")]
    pub memory_limit_mb: usize,
    #[serde(default = "default_progress_reporting")]
    pub progress_reporting: bool,
}

fn default_memory_limit_mb() -> usize {
    1024
}
fn default_progress_reporting() -> bool {
    true
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            parallel_threads: 0, // 0 = auto-detect CPU cores
            memory_limit_mb: 1024,
            progress_reporting: true,
        }
    }
}

/// Parser configuration
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ParserConfig {
    #[serde(default)]
    pub strict_mode: bool,
    #[serde(default)]
    pub max_line_length: usize,
    #[serde(default)]
    pub max_property_size: usize,
    #[serde(default)]
    pub supported_versions: Vec<String>,
    #[serde(default)]
    pub encoding_fallbacks: Vec<String>,
    #[serde(default)]
    pub malformed: MalformedConfig,
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            strict_mode: false,
            max_line_length: 998,        // RFC 6350 recommendation
            max_property_size: 10485760, // 10MB
            supported_versions: vec!["2.1".to_string(), "3.0".to_string(), "4.0".to_string()],
            encoding_fallbacks: vec![
                "UTF-8".to_string(),
                "Windows-1252".to_string(),
                "ISO-8859-1".to_string(),
            ],
            malformed: MalformedConfig::default(),
        }
    }
}

/// Malformed data handling
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MalformedConfig {
    #[serde(default)]
    pub policy: String, // skip, warn, error, attempt
    #[serde(default)]
    pub recovery_attempts: usize,
}

impl Default for MalformedConfig {
    fn default() -> Self {
        Self {
            policy: "warn".to_string(),
            recovery_attempts: 3,
        }
    }
}

/// Text normalization settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NormalizationConfig {
    #[serde(default)]
    pub unicode_nfc: bool,
    #[serde(default)]
    pub email_lowercase: bool,
    #[serde(default)]
    pub email_trim_whitespace: bool,
    #[serde(default)]
    pub idna_domains: bool,
    #[serde(default)]
    pub remove_zero_width: bool,
}

impl Default for NormalizationConfig {
    fn default() -> Self {
        Self {
            unicode_nfc: true,
            email_lowercase: true,
            email_trim_whitespace: true,
            idna_domains: true,
            remove_zero_width: true,
        }
    }
}

/// Detection engine configuration
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DetectionConfig {
    #[serde(default)]
    pub enabled_rules: Vec<String>,
    #[serde(default)]
    pub email_cross: EmailCrossConfig,
    #[serde(default)]
    pub duplicates: DuplicatesConfig,
    #[serde(default)]
    pub uid: UidConfig,
    #[serde(default)]
    pub photo: PhotoConfig,
}

impl Default for DetectionConfig {
    fn default() -> Self {
        Self {
            enabled_rules: vec![
                "email_cross_contamination".to_string(),
                "name_email_mismatch".to_string(),
                "duplicate_contacts".to_string(),
                "malformed_uid".to_string(),
                "photo_issues".to_string(),
                "encoding_consistency".to_string(),
                "missing_fields".to_string(),
            ],
            email_cross: EmailCrossConfig::default(),
            duplicates: DuplicatesConfig::default(),
            uid: UidConfig::default(),
            photo: PhotoConfig::default(),
        }
    }
}

/// Email cross-contamination detection
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailCrossConfig {
    #[serde(default)]
    pub min_distinct_names: usize,
    #[serde(default)]
    pub case_sensitive: bool,
    #[serde(default)]
    pub ignore_organization_emails: Vec<String>,
}

impl Default for EmailCrossConfig {
    fn default() -> Self {
        Self {
            min_distinct_names: 2,
            case_sensitive: false,
            ignore_organization_emails: vec![
                "noreply@".to_string(),
                "info@".to_string(),
                "support@".to_string(),
            ],
        }
    }
}

/// Duplicate detection settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DuplicatesConfig {
    #[serde(default)]
    pub by_name: bool,
    #[serde(default)]
    pub by_structural_key: bool,
    #[serde(default)]
    pub by_fuzzy_match: bool,
    #[serde(default)]
    pub fuzzy_threshold: f64,
    #[serde(default)]
    pub ignore_fields: Vec<String>,
}

impl Default for DuplicatesConfig {
    fn default() -> Self {
        Self {
            by_name: true,
            by_structural_key: true,
            by_fuzzy_match: false,
            fuzzy_threshold: 0.85,
            ignore_fields: vec!["REV".to_string(), "PRODID".to_string()],
        }
    }
}

/// UID validation settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UidConfig {
    #[serde(default)]
    pub allow_pattern: String,
    #[serde(default)]
    pub forbid_characters: String,
    #[serde(default)]
    pub min_length: usize,
    #[serde(default)]
    pub max_length: usize,
    #[serde(default)]
    pub check_uniqueness: bool,
}

impl Default for UidConfig {
    fn default() -> Self {
        Self {
            allow_pattern: r"^[A-Za-z0-9\-\.]+$".to_string(),
            forbid_characters: " _".to_string(),
            min_length: 8,
            max_length: 128,
            check_uniqueness: true,
        }
    }
}

/// Photo property settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PhotoConfig {
    #[serde(default)]
    pub max_inline_bytes: usize,
    #[serde(default)]
    pub warn_large_inline: bool,
    #[serde(default)]
    pub deny_params: Vec<String>,
    #[serde(default)]
    pub check_format: bool,
}

impl Default for PhotoConfig {
    fn default() -> Self {
        Self {
            max_inline_bytes: 2097152, // 2MB
            warn_large_inline: true,
            deny_params: vec![
                "X-SHARED-PHOTO-DISPLAY-PREF".to_string(),
                "X-ABCROP-RECTANGLE".to_string(),
            ],
            check_format: true,
        }
    }
}

/// Name/Email mismatch pattern
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MismatchPattern {
    pub id: String,
    pub name_pattern: String,
    pub email_pattern: String,
    pub confidence: f64,
    pub description: String,
}

/// Output settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OutputConfig {
    #[serde(default)]
    pub colored: bool,
    #[serde(default)]
    pub verbose: bool,
    #[serde(default)]
    pub show_recommendations: bool,
    #[serde(default)]
    pub group_by_severity: bool,
    #[serde(default)]
    pub max_issues_per_type: usize,
    #[serde(default)]
    pub include_statistics: bool,
    #[serde(default)]
    pub text: TextOutputConfig,
    #[serde(default)]
    pub json: JsonOutputConfig,
    #[serde(default)]
    pub html: HtmlOutputConfig,
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            colored: true,
            verbose: false,
            show_recommendations: true,
            group_by_severity: true,
            max_issues_per_type: 100,
            include_statistics: true,
            text: TextOutputConfig::default(),
            json: JsonOutputConfig::default(),
            html: HtmlOutputConfig::default(),
        }
    }
}

/// Text output settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TextOutputConfig {
    #[serde(default)]
    pub use_unicode: bool,
    #[serde(default)]
    pub compact_mode: bool,
    #[serde(default)]
    pub show_progress: bool,
}

impl Default for TextOutputConfig {
    fn default() -> Self {
        Self {
            use_unicode: true,
            compact_mode: false,
            show_progress: true,
        }
    }
}

/// JSON output settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct JsonOutputConfig {
    #[serde(default)]
    pub pretty_print: bool,
    #[serde(default)]
    pub include_metadata: bool,
    #[serde(default)]
    pub schema_version: String,
}

impl Default for JsonOutputConfig {
    fn default() -> Self {
        Self {
            pretty_print: true,
            include_metadata: true,
            schema_version: "1.0".to_string(),
        }
    }
}

/// HTML output settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct HtmlOutputConfig {
    #[serde(default)]
    pub template: String,
    #[serde(default)]
    pub include_charts: bool,
    #[serde(default)]
    pub embed_css: bool,
}

impl Default for HtmlOutputConfig {
    fn default() -> Self {
        Self {
            template: "default".to_string(),
            include_charts: true,
            embed_css: true,
        }
    }
}

/// Repair settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RepairConfig {
    #[serde(default)]
    pub backup_enabled: bool,
    #[serde(default)]
    pub backup_suffix: String,
    #[serde(default)]
    pub dry_run: bool,
    #[serde(default)]
    pub interactive_default: String,
    #[serde(default)]
    pub auto_fix: AutoFixConfig,
}

impl Default for RepairConfig {
    fn default() -> Self {
        Self {
            backup_enabled: true,
            backup_suffix: ".backup".to_string(),
            dry_run: false,
            interactive_default: "skip".to_string(),
            auto_fix: AutoFixConfig::default(),
        }
    }
}

/// Automatic fix settings
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AutoFixConfig {
    #[serde(default)]
    pub remove_duplicate_emails: bool,
    #[serde(default)]
    pub fix_encoding: bool,
    #[serde(default)]
    pub regenerate_missing_uid: bool,
    #[serde(default)]
    pub normalize_phone_numbers: bool,
}

impl Default for AutoFixConfig {
    fn default() -> Self {
        Self {
            remove_duplicate_emails: true,
            fix_encoding: true,
            regenerate_missing_uid: true,
            normalize_phone_numbers: true,
        }
    }
}

impl Config {
    /// Load configuration from a file
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path).map_err(crate::CcdrError::Io)?;
        let config: Config = toml::from_str(&content)
            .map_err(|e| crate::CcdrError::Config(format!("Failed to parse TOML: {}", e)))?;
        config.validate()?;
        Ok(config)
    }

    /// Load configuration with defaults fallback
    pub fn load_with_defaults(path: Option<&Path>) -> Result<Self> {
        match path {
            Some(p) => Self::load(p),
            None => {
                let config = Self::default();
                config.validate()?;
                Ok(config)
            }
        }
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<()> {
        // Validate fuzzy threshold is in [0,1]
        if self.detection.duplicates.fuzzy_threshold < 0.0
            || self.detection.duplicates.fuzzy_threshold > 1.0
        {
            return Err(crate::CcdrError::Validation(
                "fuzzy_threshold must be between 0.0 and 1.0".to_string(),
            ));
        }

        // Compile regexes from mismatch patterns
        for pattern in &self.mismatch_patterns {
            Regex::new(&pattern.name_pattern).map_err(|e| {
                crate::CcdrError::Validation(format!(
                    "Invalid name_pattern regex in pattern '{}': {}",
                    pattern.id, e
                ))
            })?;
            Regex::new(&pattern.email_pattern).map_err(|e| {
                crate::CcdrError::Validation(format!(
                    "Invalid email_pattern regex in pattern '{}': {}",
                    pattern.id, e
                ))
            })?;
        }

        // Compile UID allow pattern
        Regex::new(&self.detection.uid.allow_pattern).map_err(|e| {
            crate::CcdrError::Validation(format!("Invalid uid allow_pattern regex: {}", e))
        })?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_config_defaults() {
        let config = Config::default();
        assert_eq!(config.general.parallel_threads, 0);
        assert_eq!(config.parser.strict_mode, false);
        assert_eq!(config.detection.duplicates.fuzzy_threshold, 0.85);
        assert_eq!(config.output.colored, true);
        assert_eq!(config.repair.backup_enabled, true);
    }

    #[test]
    fn test_load_from_toml_string() {
        let toml_content = r#"
            [general]
            parallel_threads = 4

            [detection.duplicates]
            fuzzy_threshold = 0.9

            [[mismatch_patterns]]
            id = "test_pattern"
            name_pattern = "(?i)test"
            email_pattern = "(?i)example"
            confidence = 0.8
            description = "Test pattern"
        "#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(toml_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let config = Config::load(temp_file.path()).unwrap();

        assert_eq!(config.general.parallel_threads, 4);
        assert_eq!(config.detection.duplicates.fuzzy_threshold, 0.9);
        assert_eq!(config.mismatch_patterns.len(), 1);
        assert_eq!(config.mismatch_patterns[0].id, "test_pattern");
        assert_eq!(config.mismatch_patterns[0].confidence, 0.8);
    }

    #[test]
    fn test_defaults_applied_when_missing() {
        let toml_content = r#"
            [general]
            parallel_threads = 2
        "#;

        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(toml_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let config = Config::load(temp_file.path()).unwrap();

        // Specified value
        assert_eq!(config.general.parallel_threads, 2);
        // Default values should be applied
        assert_eq!(config.general.memory_limit_mb, 1024);
        assert_eq!(config.parser.strict_mode, false);
        assert_eq!(config.detection.duplicates.fuzzy_threshold, 0.85);
    }

    #[test]
    fn test_invalid_fuzzy_threshold_validation() {
        let mut config = Config::default();
        config.detection.duplicates.fuzzy_threshold = 1.5; // Invalid: > 1.0

        let result = config.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("fuzzy_threshold must be between 0.0 and 1.0"));

        config.detection.duplicates.fuzzy_threshold = -0.1; // Invalid: < 0.0
        let result = config.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_regex_validation() {
        let mut config = Config::default();
        config.mismatch_patterns.push(MismatchPattern {
            id: "invalid_pattern".to_string(),
            name_pattern: "[invalid".to_string(), // Invalid regex
            email_pattern: "valid".to_string(),
            confidence: 0.8,
            description: "Test".to_string(),
        });

        let result = config.validate();
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Invalid name_pattern regex"));
    }

    #[test]
    fn test_load_with_defaults_none() {
        let config = Config::load_with_defaults(None).unwrap();
        assert_eq!(config.general.parallel_threads, 0);
        assert_eq!(config.detection.duplicates.fuzzy_threshold, 0.85);
    }
}
