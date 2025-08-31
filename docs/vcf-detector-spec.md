# VCF Contact Corruption Detector - Unified Rust Specification

## Executive Summary

**Project**: `ccdr` (Contact Corruption DetectoR)  
**Purpose**: High-performance Rust CLI tool for detecting corruption, cross-contamination, and data quality issues in VCF (vCard) contact files  
**Target**: Production-ready replacement for existing Python implementation with enhanced features

## 1. Architecture Overview

### 1.1 Design Principles
- **Memory Safety**: Leverage Rust's ownership system for safe concurrent processing
- **Performance**: Parallel processing, streaming parsers, minimal allocations
- **Robustness**: Graceful error handling, encoding detection, malformed data recovery
- **Extensibility**: Modular detection rules, pluggable output formats
- **Compatibility**: Maintain parity with Python version via flags

### 1.2 High-Level Components
```
┌─────────────┐     ┌──────────┐     ┌──────────┐
│   CLI/Args  │────▶│  Scanner │────▶│  Parser  │
└─────────────┘     └──────────┘     └──────────┘
                           │                │
                           ▼                ▼
                    ┌──────────┐     ┌──────────┐
                    │  Config  │     │  Contact │
                    └──────────┘     │   Model  │
                                     └──────────┘
                                           │
                    ┌──────────────────────┼──────────────────────┐
                    ▼                      ▼                      ▼
             ┌──────────┐          ┌──────────┐          ┌──────────┐
             │  Index   │          │ Detector │          │  Repair  │
             │  Builder │          │  Engine  │          │  Engine  │
             └──────────┘          └──────────┘          └──────────┘
                    │                      │                      │
                    └──────────────────────┼──────────────────────┘
                                           ▼
                                    ┌──────────┐
                                    │  Report  │
                                    │Generator │
                                    └──────────┘
```

## 2. Project Structure

```
ccdr/
├── Cargo.toml
├── README.md
├── LICENSE
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── src/
│   ├── main.rs                 # CLI entry point
│   ├── lib.rs                  # Library interface
│   ├── cli.rs                  # Command-line argument parsing
│   ├── config.rs               # Configuration management
│   ├── scanner.rs              # File discovery and orchestration
│   ├── model/
│   │   ├── mod.rs
│   │   ├── contact.rs          # Contact data structures
│   │   ├── issue.rs            # Issue types and severity
│   │   └── normalization.rs    # Data normalization utilities
│   ├── parser/
│   │   ├── mod.rs
│   │   ├── vcard.rs            # Streaming vCard parser
│   │   ├── properties.rs       # Property extraction
│   │   ├── encoding.rs         # Encoding detection/handling
│   │   └── quoted_printable.rs # QP decoder
│   ├── index/
│   │   ├── mod.rs
│   │   ├── builder.rs          # Index construction
│   │   ├── email_index.rs      # Email-based indexing
│   │   └── name_index.rs       # Name-based indexing
│   ├── detector/
│   │   ├── mod.rs
│   │   ├── engine.rs           # Detection orchestration
│   │   ├── rules/
│   │   │   ├── mod.rs
│   │   │   ├── email_cross.rs  # Email cross-contamination
│   │   │   ├── mismatch.rs     # Name/email mismatch
│   │   │   ├── duplicates.rs   # Duplicate detection
│   │   │   ├── uid.rs          # UID validation
│   │   │   ├── photo.rs        # Photo property issues
│   │   │   └── encoding.rs     # Encoding consistency
│   │   └── patterns.rs         # Pattern matching engine
│   ├── repair/
│   │   ├── mod.rs
│   │   ├── analyzer.rs         # Issue analysis
│   │   ├── suggestions.rs      # Fix suggestions
│   │   └── exporter.rs         # Clean export
│   ├── report/
│   │   ├── mod.rs
│   │   ├── formatter.rs        # Common formatting
│   │   ├── text.rs             # Terminal output
│   │   ├── json.rs             # JSON/JSONL output
│   │   ├── csv.rs              # CSV output
│   │   ├── html.rs             # HTML reports
│   │   └── sarif.rs            # SARIF for CI/CD
│   ├── error.rs                # Error types
│   └── utils/
│       ├── mod.rs
│       ├── string.rs           # String utilities
│       ├── similarity.rs       # Name similarity algorithms
│       └── progress.rs         # Progress reporting
├── tests/
│   ├── integration/
│   │   ├── mod.rs
│   │   ├── basic.rs
│   │   ├── large_corpus.rs
│   │   └── edge_cases.rs
│   └── fixtures/
│       ├── valid/
│       ├── corrupted/
│       └── edge_cases/
├── benches/
│   ├── parser.rs
│   ├── detector.rs
│   └── large_corpus.rs
└── examples/
    ├── basic_usage.rs
    ├── custom_rules.rs
    └── repair_workflow.rs
```

## 3. Core Data Model

### 3.1 Contact Representation

```rust
use std::path::PathBuf;
use indexmap::IndexMap;

/// Represents a parsed contact from a vCard
#[derive(Debug, Clone)]
pub struct Contact {
    /// Source file information
    pub source: SourceInfo,
    
    /// Core identity fields
    pub identity: ContactIdentity,
    
    /// Communication details
    pub communications: Communications,
    
    /// Raw properties for advanced analysis
    pub raw_properties: PropertyBag,
    
    /// Computed stable ID for deduplication
    pub id: ContactId,
    
    /// Metadata
    pub metadata: ContactMetadata,
}

#[derive(Debug, Clone)]
pub struct SourceInfo {
    pub file_path: PathBuf,
    pub card_index: usize,  // Index within file (for multi-card files)
    pub line_range: (usize, usize),  // Start and end lines in file
}

#[derive(Debug, Clone)]
pub struct ContactIdentity {
    pub full_name: Option<String>,      // FN property
    pub structured_name: NameFields,    // N property components
    pub nicknames: Vec<String>,         // NICKNAME property
    pub organization: Option<String>,   // ORG property
    pub title: Option<String>,          // TITLE property
    pub uid: Option<String>,            // UID/X-ABUID
}

#[derive(Debug, Clone, Default)]
pub struct NameFields {
    pub family: Option<String>,
    pub given: Option<String>,
    pub additional: Vec<String>,
    pub prefix: Vec<String>,
    pub suffix: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Communications {
    pub emails: Vec<Email>,
    pub phones: Vec<PhoneNumber>,
    pub addresses: Vec<Address>,
    pub urls: Vec<Url>,
    pub instant_messaging: Vec<InstantMessaging>,
}

#[derive(Debug, Clone)]
pub struct Email {
    pub value: String,
    pub normalized: String,  // Lowercase, trimmed, punycode
    pub types: Vec<EmailType>,
    pub preference: Option<u8>,
}

#[derive(Debug, Clone)]
pub enum EmailType {
    Home,
    Work,
    Internet,
    Preferred,
    Custom(String),
}

/// Efficient storage for raw properties
pub type PropertyBag = IndexMap<String, Vec<Property>>;

#[derive(Debug, Clone)]
pub struct Property {
    pub name: String,
    pub params: IndexMap<String, String>,
    pub value: PropertyValue,
}

#[derive(Debug, Clone)]
pub enum PropertyValue {
    Text(String),
    Binary(Vec<u8>),
    Uri(String),
    Date(String),
    Structured(Vec<String>),
}

/// Stable hash-based identifier for deduplication
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ContactId(pub u64);

#[derive(Debug, Clone)]
pub struct ContactMetadata {
    pub version: VCardVersion,
    pub encoding: String,
    pub last_modified: Option<String>,
    pub categories: Vec<String>,
    pub parse_warnings: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VCardVersion {
    V21,
    V30,
    V40,
    Unknown,
}
```

### 3.2 Issue Tracking

```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueSeverity {
    Critical,  // Data loss risk
    High,      // Corruption detected
    Medium,    // Quality issues
    Low,       // Suggestions
    Info,      // Informational
}

#[derive(Debug, Clone)]
pub struct DetectedIssue {
    pub id: IssueId,
    pub issue_type: IssueType,
    pub severity: IssueSeverity,
    pub affected_items: Vec<AffectedItem>,
    pub description: String,
    pub details: Option<String>,
    pub recommendation: Option<Recommendation>,
    pub metadata: IssueMetadata,
}

#[derive(Debug, Clone)]
pub enum IssueType {
    // Critical Issues
    DataLoss {
        field: String,
        reason: String,
    },
    
    // High Severity
    EmailCrossContamination {
        email: String,
        distinct_names: Vec<String>,
    },
    NameEmailMismatch {
        pattern_id: String,
        confidence: f32,
    },
    
    // Medium Severity
    DuplicateContacts {
        dedup_key: DedupKey,
        count: usize,
    },
    MalformedUid {
        uid: String,
        violations: Vec<UidViolation>,
    },
    PhotoPropertyIssue {
        issue_type: PhotoIssueType,
        size_bytes: Option<usize>,
    },
    
    // Low Severity
    EncodingInconsistency {
        expected: String,
        found: String,
    },
    MissingRequiredField {
        field: String,
        vcard_version: VCardVersion,
    },
    
    // Informational
    ParseWarning {
        warning: String,
        recoverable: bool,
    },
}

#[derive(Debug, Clone)]
pub struct AffectedItem {
    pub file_path: PathBuf,
    pub card_index: Option<usize>,
    pub line_number: Option<usize>,
    pub contact_name: Option<String>,
    pub contact_email: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Recommendation {
    pub action: RecommendedAction,
    pub description: String,
    pub automated: bool,
    pub risk_level: RiskLevel,
}

#[derive(Debug, Clone)]
pub enum RecommendedAction {
    RemoveDuplicate,
    MergeContacts,
    FixEncoding,
    RegenerateUid,
    RemoveProperty,
    ManualReview,
}
```

## 4. CLI Interface

### 4.1 Command Structure

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ccdr")]
#[command(about = "Contact Corruption Detector - Analyze VCF files for data quality issues")]
#[command(version, author)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
    
    /// Verbosity level (-v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,
    
    /// Suppress all output except errors
    #[arg(short, long)]
    pub quiet: bool,
    
    /// Disable colored output
    #[arg(long)]
    pub no_color: bool,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Scan directory for VCF files and detect issues
    Scan {
        /// Directory to scan
        path: PathBuf,
        
        /// Scan recursively
        #[arg(short, long)]
        recursive: bool,
        
        /// File glob patterns
        #[arg(long, default_value = "*.vcf")]
        glob: Vec<String>,
        
        /// Output format
        #[arg(short, long, value_enum, default_value = "text")]
        output: OutputFormat,
        
        /// Output file (stdout if not specified)
        #[arg(long)]
        out_file: Option<PathBuf>,
        
        /// Configuration file
        #[arg(short, long)]
        config: Option<PathBuf>,
        
        /// Number of parallel threads
        #[arg(short, long)]
        threads: Option<usize>,
        
        /// Legacy mode: one contact per file
        #[arg(long)]
        one_per_file: bool,
        
        /// Exit with error code on high severity issues
        #[arg(long)]
        fail_on_high: bool,
        
        /// Stream issues as JSONL
        #[arg(long)]
        json_lines: bool,
        
        /// Show performance statistics
        #[arg(long)]
        stats: bool,
        
        /// Skip photo analysis for speed
        #[arg(long)]
        skip_photos: bool,
        
        /// Strict vCard parsing mode
        #[arg(long)]
        strict: bool,
    },
    
    /// Analyze and suggest repairs for issues
    Repair {
        /// Input report file (JSON format)
        report: PathBuf,
        
        /// Output directory for cleaned contacts
        #[arg(short, long)]
        output_dir: PathBuf,
        
        /// Create backups before modifications
        #[arg(long, default_value = "true")]
        backup: bool,
        
        /// Apply automatic fixes
        #[arg(long)]
        auto_fix: bool,
        
        /// Interactive mode
        #[arg(short, long)]
        interactive: bool,
    },
    
    /// Validate configuration file
    ValidateConfig {
        /// Configuration file to validate
        config: PathBuf,
    },
    
    /// Generate shell completions
    Completions {
        /// Shell to generate for
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, clap::ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
    Csv,
    Html,
    Sarif,
    JsonLines,
}
```

### 4.2 Usage Examples

```bash
# Basic scan with text output
ccdr scan ~/Contacts

# Recursive scan with JSON output
ccdr scan ~/Contacts --recursive --output json --out-file report.json

# Parallel scan with custom config
ccdr scan . --threads 8 --config my-rules.toml

# Legacy compatibility mode
ccdr scan ~/vcards --one-per-file --fail-on-high

# Streaming analysis for large datasets
ccdr scan /mnt/contacts --json-lines | process-stream

# Repair workflow
ccdr scan ~/contacts --output json --out-file issues.json
ccdr repair issues.json --output-dir ~/contacts-clean --auto-fix
```

## 5. Parser Implementation

### 5.1 Streaming vCard Parser

```rust
use std::io::{BufRead, BufReader};
use std::fs::File;

pub struct VCardParser {
    config: ParserConfig,
    encoding_detector: EncodingDetector,
}

#[derive(Debug, Clone)]
pub struct ParserConfig {
    pub strict_mode: bool,
    pub max_line_length: usize,
    pub max_property_size: usize,
    pub supported_versions: Vec<VCardVersion>,
    pub encoding_fallbacks: Vec<&'static str>,
    pub handle_malformed: MalformedPolicy,
}

#[derive(Debug, Clone)]
pub enum MalformedPolicy {
    Skip,
    Warn,
    Error,
    Attempt,
}

impl VCardParser {
    pub fn parse_file(&self, path: &Path) -> Result<Vec<Contact>> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        
        // Detect encoding
        let encoding = self.encoding_detector.detect(&mut reader)?;
        
        // Parse with streaming approach
        let mut contacts = Vec::new();
        let mut line_buffer = String::new();
        let mut in_vcard = false;
        let mut current_lines = Vec::new();
        
        while reader.read_line(&mut line_buffer)? > 0 {
            // Handle line folding (RFC 6350)
            let line = self.unfold_line(&line_buffer)?;
            
            if line.starts_with("BEGIN:VCARD") {
                in_vcard = true;
                current_lines.clear();
            } else if line.starts_with("END:VCARD") {
                if in_vcard {
                    let contact = self.parse_vcard_lines(&current_lines)?;
                    contacts.push(contact);
                }
                in_vcard = false;
            } else if in_vcard {
                current_lines.push(line);
            }
            
            line_buffer.clear();
        }
        
        Ok(contacts)
    }
    
    fn unfold_line(&self, raw: &str) -> Result<String> {
        // RFC 6350: Lines beginning with SPACE or TAB are continuations
        // Implementation handles multi-line unfolding
    }
    
    fn parse_vcard_lines(&self, lines: &[String]) -> Result<Contact> {
        let mut builder = ContactBuilder::new();
        
        for line in lines {
            let property = self.parse_property(line)?;
            builder.add_property(property)?;
        }
        
        builder.build()
    }
    
    fn parse_property(&self, line: &str) -> Result<Property> {
        // Parse: NAME;PARAM1=VALUE1;PARAM2=VALUE2:property-value
        let (name_params, value) = self.split_property(line)?;
        let (name, params) = self.parse_params(name_params)?;
        
        // Handle encoding
        let decoded_value = self.decode_value(&value, &params)?;
        
        Ok(Property {
            name,
            params,
            value: decoded_value,
        })
    }
}
```

### 5.2 Encoding Detection and Handling

```rust
pub struct EncodingDetector {
    confidence_threshold: f32,
}

impl EncodingDetector {
    pub fn detect<R: BufRead>(&self, reader: &mut R) -> Result<Encoding> {
        // Sample first N bytes
        let mut buffer = vec![0u8; 8192];
        let bytes_read = reader.read(&mut buffer)?;
        
        // Try detection strategies
        if let Some(bom) = self.detect_bom(&buffer[..bytes_read]) {
            return Ok(bom);
        }
        
        // Statistical detection
        let candidates = vec![
            Encoding::Utf8,
            Encoding::Utf16Le,
            Encoding::Utf16Be,
            Encoding::Windows1252,
            Encoding::Iso8859_1,
        ];
        
        let best = self.find_best_encoding(&buffer[..bytes_read], &candidates)?;
        Ok(best)
    }
}
```

## 6. Detection Engine

### 6.1 Rule-Based Detection System

```rust
use async_trait::async_trait;

#[async_trait]
pub trait DetectionRule: Send + Sync {
    fn id(&self) -> &str;
    fn name(&self) -> &str;
    fn severity(&self) -> IssueSeverity;
    
    async fn detect(
        &self,
        index: &ContactIndex,
        config: &DetectorConfig,
    ) -> Result<Vec<DetectedIssue>>;
}

pub struct DetectionEngine {
    rules: Vec<Box<dyn DetectionRule>>,
    config: DetectorConfig,
    index: ContactIndex,
}

impl DetectionEngine {
    pub async fn run_all_detections(&mut self) -> Result<DetectionReport> {
        let mut all_issues = Vec::new();
        
        // Run rules in parallel where possible
        let futures: Vec<_> = self.rules.iter()
            .map(|rule| rule.detect(&self.index, &self.config))
            .collect();
        
        let results = futures::future::join_all(futures).await;
        
        for result in results {
            all_issues.extend(result?);
        }
        
        // Sort by severity and type
        all_issues.sort_by_key(|i| (i.severity.clone(), i.issue_type.to_string()));
        
        Ok(DetectionReport {
            issues: all_issues,
            statistics: self.calculate_statistics(),
            metadata: self.create_metadata(),
        })
    }
}
```

### 6.2 Specific Detection Rules

```rust
// Email Cross-Contamination Detection
pub struct EmailCrossContaminationRule;

impl EmailCrossContaminationRule {
    pub async fn detect(
        &self,
        index: &ContactIndex,
        config: &DetectorConfig,
    ) -> Result<Vec<DetectedIssue>> {
        let mut issues = Vec::new();
        
        // Group contacts by normalized email
        for (email, contact_refs) in &index.by_email {
            if contact_refs.len() <= 1 {
                continue;
            }
            
            // Extract unique names
            let names: HashSet<String> = contact_refs.iter()
                .filter_map(|cr| index.get_contact(cr))
                .filter_map(|c| c.display_name())
                .map(|n| n.to_lowercase())
                .collect();
            
            if names.len() > 1 {
                issues.push(DetectedIssue {
                    issue_type: IssueType::EmailCrossContamination {
                        email: email.clone(),
                        distinct_names: names.into_iter().collect(),
                    },
                    severity: IssueSeverity::High,
                    description: format!(
                        "Email {} is associated with {} different names",
                        email, names.len()
                    ),
                    // ... other fields
                });
            }
        }
        
        Ok(issues)
    }
}

// Name/Email Mismatch Detection
pub struct NameEmailMismatchRule {
    patterns: Vec<MismatchPattern>,
}

#[derive(Debug, Clone)]
pub struct MismatchPattern {
    pub id: String,
    pub name_pattern: Regex,
    pub email_pattern: Regex,
    pub confidence: f32,
    pub description: String,
}

impl NameEmailMismatchRule {
    pub async fn detect(
        &self,
        index: &ContactIndex,
        config: &DetectorConfig,
    ) -> Result<Vec<DetectedIssue>> {
        let mut issues = Vec::new();
        
        for contact in index.all_contacts() {
            for email in &contact.communications.emails {
                for pattern in &self.patterns {
                    if let Some(name) = contact.display_name() {
                        let name_lower = name.to_lowercase();
                        let email_lower = email.normalized.to_lowercase();
                        
                        if pattern.name_pattern.is_match(&name_lower) &&
                           pattern.email_pattern.is_match(&email_lower) {
                            issues.push(DetectedIssue {
                                issue_type: IssueType::NameEmailMismatch {
                                    pattern_id: pattern.id.clone(),
                                    confidence: pattern.confidence,
                                },
                                severity: IssueSeverity::High,
                                description: pattern.description.clone(),
                                // ... other fields
                            });
                        }
                    }
                }
            }
        }
        
        Ok(issues)
    }
}
```

## 7. Configuration System

### 7.1 Configuration File Format (TOML)

```toml
# ccdr.toml - Configuration for Contact Corruption Detector

[general]
# Processing settings
parallel_threads = 0  # 0 = auto-detect CPU cores
memory_limit_mb = 1024
progress_reporting = true

[parser]
# vCard parsing settings
strict_mode = false
max_line_length = 998  # RFC 6350 recommendation
max_property_size = 10485760  # 10MB
supported_versions = ["2.1", "3.0", "4.0"]
encoding_fallbacks = ["UTF-8", "Windows-1252", "ISO-8859-1"]

[parser.malformed]
# How to handle malformed data
policy = "warn"  # skip, warn, error, attempt
recovery_attempts = 3

[normalization]
# Text normalization settings
unicode_nfc = true
email_lowercase = true
email_trim_whitespace = true
idna_domains = true
remove_zero_width = true

[detection]
# General detection settings
enabled_rules = [
    "email_cross_contamination",
    "name_email_mismatch",
    "duplicate_contacts",
    "malformed_uid",
    "photo_issues",
    "encoding_consistency",
    "missing_fields"
]

[detection.email_cross]
# Email cross-contamination settings
min_distinct_names = 2
case_sensitive = false
ignore_organization_emails = ["noreply@", "info@", "support@"]

[detection.duplicates]
# Duplicate detection settings
by_name = true
by_structural_key = true
by_fuzzy_match = false
fuzzy_threshold = 0.85
ignore_fields = ["REV", "PRODID"]

[detection.uid]
# UID validation settings
allow_pattern = "^[A-Za-z0-9\\-\\.]+$"
forbid_characters = " _"
min_length = 8
max_length = 128
check_uniqueness = true

[detection.photo]
# Photo property settings
max_inline_bytes = 2097152  # 2MB
warn_large_inline = true
deny_params = ["X-SHARED-PHOTO-DISPLAY-PREF", "X-ABCROP-RECTANGLE"]
check_format = true

[[mismatch_patterns]]
# Name/Email mismatch patterns
id = "mendler_engates"
name_pattern = "(?i).*mendler.*"
email_pattern = "(?i).*engates.*"
confidence = 0.95
description = "Suspicious: Mendler name with Engates email"

[[mismatch_patterns]]
id = "wilson_tek"
name_pattern = "(?i).*wilson.*"
email_pattern = "(?i).*tek.*"
confidence = 0.90
description = "Suspicious: Wilson name with Tek email"

# Add more patterns as needed
[[mismatch_patterns]]
id = "custom_1"
name_pattern = "(?i)john.*smith"
email_pattern = "(?i)jane.*doe"
confidence = 0.85
description = "Custom pattern: John Smith with Jane Doe email"

[output]
# Output settings
colored = true
verbose = false
show_recommendations = true
group_by_severity = true
max_issues_per_type = 100
include_statistics = true

[output.text]
# Terminal output settings
use_unicode = true
compact_mode = false
show_progress = true

[output.json]
# JSON output settings
pretty_print = true
include_metadata = true
schema_version = "1.0"

[output.html]
# HTML report settings
template = "default"
include_charts = true
embed_css = true

[repair]
# Repair settings
backup_enabled = true
backup_suffix = ".backup"
dry_run = false
interactive_default = "skip"

[repair.auto_fix]
# Automatic fix settings
remove_duplicate_emails = true
fix_encoding = true
regenerate_missing_uid = true
normalize_phone_numbers = true
```

### 7.2 Configuration Loading

```rust
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Deserialize, Serialize)]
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

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        config.validate()?;
        Ok(config)
    }
    
    pub fn load_with_defaults(path: Option<&Path>) -> Result<Self> {
        let mut config = Self::default();
        
        if let Some(path) = path {
            let custom = Self::load(path)?;
            config.merge(custom);
        }
        
        Ok(config)
    }
    
    pub fn validate(&self) -> Result<()> {
        // Validate regex patterns compile
        for pattern in &self.mismatch_patterns {
            Regex::new(&pattern.name_pattern)?;
            Regex::new(&pattern.email_pattern)?;
        }
        
        // Validate thresholds
        if self.detection.duplicates.fuzzy_threshold < 0.0 ||
           self.detection.duplicates.fuzzy_threshold > 1.0 {
            return Err(anyhow!("Fuzzy threshold must be between 0 and 1"));
        }
        
        Ok(())
    }
}
```

## 8. Performance Optimization

### 8.1 Parallel Processing Strategy

```rust
use rayon::prelude::*;
use crossbeam_channel::{bounded, Sender, Receiver};

pub struct ParallelScanner {
    thread_count: usize,
    chunk_size: usize,
    progress_tx: Option<Sender<Progress>>,
}

impl ParallelScanner {
    pub fn scan_directory(&self, path: &Path) -> Result<Vec<Contact>> {
        let files = self.discover_files(path)?;
        
        // Process files in parallel chunks
        let contacts: Result<Vec<_>> = files
            .par_chunks(self.chunk_size)
            .map(|chunk| self.process_chunk(chunk))
            .try_reduce(Vec::new, |mut acc, mut chunk| {
                acc.append(&mut chunk);
                Ok(acc)
            });
        
        contacts
    }
    
    fn process_chunk(&self, files: &[PathBuf]) -> Result<Vec<Contact>> {
        let mut contacts = Vec::new();
        let parser = VCardParser::new(self.config.parser.clone());
        
        for file in files {
            match parser.parse_file(file) {
                Ok(mut file_contacts) => {
                    contacts.append(&mut file_contacts);
                    self.report_progress(Progress::FileProcessed(file.clone()));
                }
                Err(e) => {
                    self.report_progress(Progress::FileError(file.clone(), e));
                }
            }
        }
        
        Ok(contacts)
    }
}
```

### 8.2 Memory-Efficient Indexing

```rust
use ahash::AHashMap;
use parking_lot::RwLock;

pub struct ContactIndex {
    // Use AHash for faster hashing
    by_email: AHashMap<String, Vec<ContactRef>>,
    by_name: AHashMap<String, Vec<ContactRef>>,
    by_id: AHashMap<ContactId, Vec<ContactRef>>,
    
    // Store contacts in a memory-efficient arena
    contacts: ContactArena,
    
    // Thread-safe statistics
    stats: RwLock<IndexStatistics>,
}

pub struct ContactArena {
    // Store contacts contiguously for cache efficiency
    contacts: Vec<Contact>,
    
    // String interning for common values
    strings: StringInterner,
}

impl ContactArena {
    pub fn add(&mut self, mut contact: Contact) -> ContactRef {
        // Intern common strings
        if let Some(org) = &contact.identity.organization {
            contact.identity.organization = Some(self.strings.intern(org));
        }
        
        let index = self.contacts.len();
        self.contacts.push(contact);
        ContactRef(index)
    }
}

pub struct StringInterner {
    map: AHashMap<String, Arc<str>>,
}

impl StringInterner {
    pub fn intern(&mut self, s: &str) -> String {
        if let Some(interned) = self.map.get(s) {
            return interned.to_string();
        }
        
        let arc: Arc<str> = Arc::from(s);
        self.map.insert(s.to_string(), arc.clone());
        arc.to_string()
    }
}
```

### 8.3 Streaming Large Files

```rust
use memmap2::MmapOptions;
use std::fs::File;

pub struct LargeFileParser {
    use_mmap_threshold: usize,  // Use memory mapping for files larger than this
}

impl LargeFileParser {
    pub fn parse_file(&self, path: &Path) -> Result<Vec<Contact>> {
        let metadata = std::fs::metadata(path)?;
        
        if metadata.len() > self.use_mmap_threshold as u64 {
            self.parse_with_mmap(path)
        } else {
            self.parse_with_buffer(path)
        }
    }
    
    fn parse_with_mmap(&self, path: &Path) -> Result<Vec<Contact>> {
        let file = File::open(path)?;
        let mmap = unsafe { MmapOptions::new().map(&file)? };
        
        // Parse from memory-mapped bytes
        let content = std::str::from_utf8(&mmap)?;
        self.parse_content(content)
    }
    
    fn parse_with_buffer(&self, path: &Path) -> Result<Vec<Contact>> {
        let file = File::open(path)?;
        let reader = BufReader::with_capacity(64 * 1024, file);
        self.parse_reader(reader)
    }
}
```

## 9. Reporting System

### 9.1 Report Generation

```rust
pub struct ReportGenerator {
    format: OutputFormat,
    config: OutputConfig,
}

impl ReportGenerator {
    pub fn generate(&self, report: &DetectionReport) -> Result<String> {
        match self.format {
            OutputFormat::Text => self.generate_text(report),
            OutputFormat::Json => self.generate_json(report),
            OutputFormat::Csv => self.generate_csv(report),
            OutputFormat::Html => self.generate_html(report),
            OutputFormat::Sarif => self.generate_sarif(report),
            OutputFormat::JsonLines => self.generate_jsonl(report),
        }
    }
    
    fn generate_text(&self, report: &DetectionReport) -> Result<String> {
        let mut output = String::new();
        
        // Header
        writeln!(output, "{}", "═".repeat(80))?;
        writeln!(output, "{:^80}", "VCF CONTACT CORRUPTION DETECTION REPORT")?;
        writeln!(output, "{}", "═".repeat(80))?;
        
        // Summary Statistics
        writeln!(output, "\n📊 SUMMARY")?;
        writeln!(output, "{}", "─".repeat(40))?;
        writeln!(output, "  Total Contacts Analyzed: {}", report.statistics.total_contacts)?;
        writeln!(output, "  Total Files Processed:   {}", report.statistics.total_files)?;
        writeln!(output, "  Processing Time:         {:?}", report.statistics.processing_time)?;
        writeln!(output)?;
        
        // Issue Summary by Severity
        writeln!(output, "  Issues by Severity:")?;
        writeln!(output, "    🔴 Critical: {}", report.count_by_severity(IssueSeverity::Critical))?;
        writeln!(output, "    🟠 High:     {}", report.count_by_severity(IssueSeverity::High))?;
        writeln!(output, "    🟡 Medium:   {}", report.count_by_severity(IssueSeverity::Medium))?;
        writeln!(output, "    🟢 Low:      {}", report.count_by_severity(IssueSeverity::Low))?;
        writeln!(output, "    ℹ️  Info:     {}", report.count_by_severity(IssueSeverity::Info))?;
        
        // Detailed Issues
        if !report.issues.is_empty() {
            writeln!(output, "\n📋 DETAILED ISSUES")?;
            writeln!(output, "{}", "─".repeat(40))?;
            
            for (severity, issues) in report.issues_by_severity() {
                if !issues.is_empty() {
                    writeln!(output, "\n{} {} Issues ({})", 
                        severity.icon(), 
                        severity, 
                        issues.len())?;
                    
                    for issue in issues {
                        self.format_issue_text(&mut output, issue)?;
                    }
                }
            }
        }
        
        // Recommendations
        if self.config.show_recommendations {
            let recommendations = report.generate_recommendations();
            if !recommendations.is_empty() {
                writeln!(output, "\n💡 RECOMMENDATIONS")?;
                writeln!(output, "{}", "─".repeat(40))?;
                for (i, rec) in recommendations.iter().enumerate() {
                    writeln!(output, "  {}. {}", i + 1, rec)?;
                }
            }
        }
        
        Ok(output)
    }
}
```

### 9.2 Structured Output Formats

```rust
// JSON Output Schema
#[derive(Serialize)]
pub struct JsonReport {
    pub version: String,
    pub timestamp: DateTime<Utc>,
    pub summary: Summary,
    pub issues: Vec<JsonIssue>,
    pub statistics: Statistics,
    pub metadata: Metadata,
}

#[derive(Serialize)]
pub struct JsonIssue {
    pub id: String,
    pub severity: String,
    pub issue_type: String,
    pub description: String,
    pub affected_items: Vec<JsonAffectedItem>,
    pub recommendation: Option<JsonRecommendation>,
    pub details: Option<serde_json::Value>,
}

// CSV Output
impl ReportGenerator {
    fn generate_csv(&self, report: &DetectionReport) -> Result<String> {
        let mut wtr = csv::Writer::from_writer(vec![]);
        
        // Write header
        wtr.write_record(&[
            "severity",
            "type",
            "file",
            "card_index",
            "contact_name",
            "email",
            "description",
            "recommendation",
        ])?;
        
        // Write issues
        for issue in &report.issues {
            for affected in &issue.affected_items {
                wtr.write_record(&[
                    &issue.severity.to_string(),
                    &issue.issue_type.to_string(),
                    &affected.file_path.display().to_string(),
                    &affected.card_index.map_or(String::new(), |i| i.to_string()),
                    &affected.contact_name.as_deref().unwrap_or(""),
                    &affected.contact_email.as_deref().unwrap_or(""),
                    &issue.description,
                    &issue.recommendation.as_ref().map_or(String::new(), |r| r.description.clone()),
                ])?;
            }
        }
        
        Ok(String::from_utf8(wtr.into_inner()?)?)
    }
}

// HTML Report with Interactive Features
impl ReportGenerator {
    fn generate_html(&self, report: &DetectionReport) -> Result<String> {
        let template = include_str!("../templates/report.html");
        
        let mut context = tera::Context::new();
        context.insert("report", &report);
        context.insert("timestamp", &Utc::now());
        context.insert("version", env!("CARGO_PKG_VERSION"));
        
        let tera = tera::Tera::one_off(template, &context, false)?;
        Ok(tera)
    }
}
```

## 10. Repair and Export System

### 10.1 Repair Engine

```rust
pub struct RepairEngine {
    config: RepairConfig,
    backup_manager: BackupManager,
}

impl RepairEngine {
    pub fn analyze_issues(&self, issues: &[DetectedIssue]) -> RepairPlan {
        let mut plan = RepairPlan::new();
        
        for issue in issues {
            if let Some(action) = self.determine_repair_action(issue) {
                plan.add_action(action);
            }
        }
        
        plan.optimize();  // Combine and reorder actions
        plan
    }
    
    pub fn execute_plan(&self, plan: &RepairPlan) -> Result<RepairReport> {
        let mut report = RepairReport::new();
        
        // Create backups first
        if self.config.backup_enabled {
            self.backup_manager.create_backups(&plan.affected_files())?;
        }
        
        // Execute repairs
        for action in &plan.actions {
            match self.execute_action(action) {
                Ok(result) => report.add_success(result),
                Err(e) => report.add_failure(action.clone(), e),
            }
        }
        
        Ok(report)
    }
}

#[derive(Debug, Clone)]
pub struct RepairAction {
    pub action_type: RepairActionType,
    pub target: RepairTarget,
    pub parameters: HashMap<String, String>,
}

#[derive(Debug, Clone)]
pub enum RepairActionType {
    RemoveDuplicate,
    MergeContacts,
    FixEncoding,
    RegenerateUid,
    NormalizeEmail,
    RemoveProperty,
    UpdateProperty,
}

#[derive(Debug, Clone)]
pub struct RepairTarget {
    pub file_path: PathBuf,
    pub card_index: Option<usize>,
    pub property: Option<String>,
}
```

### 10.2 Clean Export

```rust
pub struct ContactExporter {
    format: ExportFormat,
    options: ExportOptions,
}

#[derive(Debug, Clone)]
pub struct ExportOptions {
    pub deduplicate: bool,
    pub normalize: bool,
    pub validate: bool,
    pub split_files: bool,
    pub max_contacts_per_file: usize,
}

impl ContactExporter {
    pub fn export_clean(
        &self,
        contacts: &[Contact],
        output_dir: &Path,
    ) -> Result<ExportReport> {
        // Prepare contacts
        let mut clean_contacts = contacts.to_vec();
        
        if self.options.deduplicate {
            clean_contacts = self.deduplicate_contacts(clean_contacts)?;
        }
        
        if self.options.normalize {
            clean_contacts = self.normalize_contacts(clean_contacts)?;
        }
        
        if self.options.validate {
            self.validate_contacts(&clean_contacts)?;
        }
        
        // Export to files
        if self.options.split_files {
            self.export_split(clean_contacts, output_dir)
        } else {
            self.export_single(clean_contacts, output_dir)
        }
    }
    
    fn export_vcard(&self, contact: &Contact) -> String {
        let mut vcard = String::new();
        
        // Write vCard 4.0 format
        vcard.push_str("BEGIN:VCARD\r\n");
        vcard.push_str("VERSION:4.0\r\n");
        
        // UID (generate if missing)
        let uid = contact.identity.uid.as_ref()
            .unwrap_or(&self.generate_uid());
        writeln!(vcard, "UID:{}", uid);
        
        // Name fields
        if let Some(fn_) = &contact.identity.full_name {
            writeln!(vcard, "FN:{}", self.escape_value(fn_));
        }
        
        // Structured name
        let n = &contact.identity.structured_name;
        writeln!(vcard, "N:{};{};{};{};{}",
            n.family.as_deref().unwrap_or(""),
            n.given.as_deref().unwrap_or(""),
            n.additional.join(","),
            n.prefix.join(","),
            n.suffix.join(",")
        );
        
        // Emails
        for email in &contact.communications.emails {
            let types = email.types.iter()
                .map(|t| format!("TYPE={}", t))
                .collect::<Vec<_>>()
                .join(",");
            writeln!(vcard, "EMAIL;{}:{}", types, email.value);
        }
        
        vcard.push_str("END:VCARD\r\n");
        vcard
    }
}
```

## 11. Error Handling

### 11.1 Error Types

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum CcdrError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error in {file}: {message}")]
    Parse {
        file: PathBuf,
        message: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
    
    #[error("Configuration error: {0}")]
    Config(String),
    
    #[error("Detection error: {0}")]
    Detection(String),
    
    #[error("Encoding error in {file}: {message}")]
    Encoding {
        file: PathBuf,
        message: String,
    },
    
    #[error("Repair error: {0}")]
    Repair(String),
    
    #[error("Validation error: {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, CcdrError>;
```

## 12. Testing Strategy

### 12.1 Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_email_normalization() {
        let email = Email {
            value: "  John.Doe@EXAMPLE.COM  ".to_string(),
            normalized: String::new(),
            types: vec![],
            preference: None,
        };
        
        let normalized = normalize_email(&email);
        assert_eq!(normalized.normalized, "john.doe@example.com");
    }
    
    #[test]
    fn test_vcard_parsing() {
        let vcard = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
N:Doe;John;;;
EMAIL;TYPE=WORK:john@example.com
END:VCARD"#;
        
        let parser = VCardParser::new(Default::default());
        let contacts = parser.parse_content(vcard, Path::new("test.vcf")).unwrap();
        
        assert_eq!(contacts.len(), 1);
        assert_eq!(contacts[0].identity.full_name, Some("John Doe".to_string()));
    }
    
    #[test]
    fn test_cross_contamination_detection() {
        let mut index = ContactIndex::new();
        
        // Add contacts with same email but different names
        let contact1 = create_test_contact("Alice", "shared@example.com");
        let contact2 = create_test_contact("Bob", "shared@example.com");
        
        index.add(contact1);
        index.add(contact2);
        
        let rule = EmailCrossContaminationRule;
        let issues = rule.detect(&index, &Default::default()).await.unwrap();
        
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].severity, IssueSeverity::High);
    }
}
```

### 12.2 Integration Tests

```rust
#[test]
fn test_full_scan_workflow() {
    let temp_dir = tempdir().unwrap();
    create_test_vcf_files(&temp_dir);
    
    let args = Cli {
        command: Commands::Scan {
            path: temp_dir.path().to_path_buf(),
            recursive: true,
            output: OutputFormat::Json,
            // ... other args
        },
        verbose: 0,
        quiet: false,
        no_color: true,
    };
    
    let result = run_cli(args);
    assert!(result.is_ok());
    
    let report = result.unwrap();
    assert!(report.issues.len() > 0);
}
```

### 12.3 Performance Benchmarks

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn benchmark_parse_large_file(c: &mut Criterion) {
    let large_vcf = generate_large_vcf(10000);  // 10k contacts
    
    c.bench_function("parse_10k_contacts", |b| {
        b.iter(|| {
            let parser = VCardParser::new(Default::default());
            parser.parse_content(black_box(&large_vcf), Path::new("bench.vcf"))
        });
    });
}

fn benchmark_index_building(c: &mut Criterion) {
    let contacts = generate_test_contacts(5000);
    
    c.bench_function("build_index_5k", |b| {
        b.iter(|| {
            let mut index = ContactIndex::new();
            for contact in &contacts {
                index.add(black_box(contact.clone()));
            }
        });
    });
}

criterion_group!(benches, benchmark_parse_large_file, benchmark_index_building);
criterion_main!(benches);
```

## 13. Dependencies

```toml
[package]
name = "ccdr"
version = "1.0.0"
edition = "2021"
rust-version = "1.75"

[dependencies]
# Core
anyhow = "1.0"
thiserror = "1.0"

# CLI
clap = { version = "4.4", features = ["derive", "env"] }
clap_complete = "4.4"

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
toml = "0.8"

# Data Processing
csv = "1.3"
regex = "1.10"
unicode-normalization = "0.1"
idna = "0.5"

# Collections
indexmap = { version = "2.1", features = ["serde"] }
ahash = "0.8"
smallvec = "1.11"

# Parallel Processing
rayon = "1.8"
crossbeam-channel = "0.5"
parking_lot = "0.12"

# File System
walkdir = "2.4"
memmap2 = { version = "0.9", optional = true }

# Output
colored = "2.1"
indicatif = "0.17"  # Progress bars
tera = { version = "1.19", optional = true }  # HTML templates

# Logging
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }

# Date/Time
chrono = { version = "0.4", features = ["serde"] }

# Async (for detection rules)
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
async-trait = "0.1"
futures = "0.3"

# Testing
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }
tempfile = "3.8"
pretty_assertions = "1.4"
proptest = "1.4"
insta = "1.34"  # Snapshot testing

# Features
[features]
default = ["mmap", "html-reports"]
mmap = ["memmap2"]
html-reports = ["tera"]
unstable = []

# Optimizations
[profile.release]
lto = true
codegen-units = 1
strip = true
opt-level = 3

[profile.bench]
inherits = "release"
```

## 14. Performance Targets & Benchmarks

| Metric | Target | Notes |
|--------|--------|-------|
| Parsing Speed | 10,000+ contacts/second | Single-threaded |
| Memory Usage | <1GB for 100k contacts | With full indexing |
| Startup Time | <100ms | Cold start |
| Large File Support | 1GB+ VCF files | Via streaming/mmap |
| Parallel Efficiency | 80%+ CPU utilization | 8-core system |
| Detection Accuracy | 99%+ | Known patterns |
| Report Generation | <1s for 10k issues | All formats |

## 15. Delivery Milestones

### Phase 1: Core Implementation (Week 1-2)
- [x] Project setup and CLI skeleton
- [ ] Basic vCard parser (single card per file)
- [ ] Core data models
- [ ] Email cross-contamination detection
- [ ] Text output format

### Phase 2: Feature Parity (Week 3-4)
- [ ] Multi-card file support
- [ ] All detection rules from Python
- [ ] Configuration file support
- [ ] JSON/CSV output formats
- [ ] Integration tests

### Phase 3: Enhanced Features (Week 5-6)
- [ ] Parallel processing
- [ ] Streaming parser for large files
- [ ] Repair suggestions
- [ ] HTML/SARIF reports
- [ ] Performance optimizations

### Phase 4: Production Ready (Week 7-8)
- [ ] Comprehensive test suite
- [ ] Documentation
- [ ] CI/CD pipelines
- [ ] Performance benchmarks
- [ ] Release builds for multiple platforms

## 16. Future Enhancements

- **Machine Learning**: Pattern detection using ML models
- **GUI Application**: Native or web-based interface
- **Cloud Integration**: Direct scanning of cloud storage
- **API Server**: REST API for integration
- **Mobile Support**: iOS/Android libraries via FFI
- **Database Backend**: SQLite for large-scale analysis
- **Real-time Monitoring**: Watch mode for continuous scanning
- **Internationalization**: Multi-language support
- **Plugin System**: Custom detection rules via dynamic loading

## Appendix A: Example Usage

```bash
# Quick scan with default settings
ccdr scan ~/Contacts

# Full analysis with custom config
ccdr scan ~/Contacts \
  --recursive \
  --config my-rules.toml \
  --output json \
  --out-file report.json \
  --threads 8 \
  --stats

# Repair workflow
ccdr scan ~/contacts --output json --out-file issues.json
ccdr repair issues.json --output-dir ~/contacts-clean --auto-fix

# CI/CD integration
ccdr scan . --output sarif --fail-on-high > results.sarif

# Streaming for large datasets
ccdr scan /mnt/big-contacts --json-lines | \
  jq 'select(.severity == "HIGH")' | \
  tee high-priority.jsonl

# Generate completion scripts
ccdr completions bash > /etc/bash_completion.d/ccdr
```

## Appendix B: Configuration Examples

See the included `ccdr.defaults.toml` for a complete configuration reference with all available options and their default values.

---

This specification provides a complete, production-ready design for the Contact Corruption Detector Rust implementation, incorporating the best features from both original specifications while adding robustness, performance, and extensibility.