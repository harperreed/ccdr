// ABOUTME: Command-line interface definition and argument parsing for ccdr.
// ABOUTME: Provides structured CLI commands and global options using clap derive macros.

use crate::Result;
use clap::{Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use std::fs::File;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::config::Config;
use crate::detector::engine::DetectionEngine;
use crate::detector::rules::{
    duplicates::DuplicateContactsRule,
    email_cross::EmailCrossContaminationRule,
    mismatch::{MismatchPattern as RuleMismatchPattern, NameEmailMismatchRule},
};
use crate::index::builder::ContactIndex;
use crate::parser::vcard::ParserConfig;
use crate::report::{render_csv_string, render_json_string, render_text, write_jsonl, RunStats};
use crate::scanner::{discover_files, parse_file_to_contacts, ScanOptions};
use crate::utils::progress::ProgressReporter;
use rayon::prelude::*;

/// Contact Corruption Detector - Analyze VCF files for data quality issues
#[derive(Parser)]
#[command(name = "ccdr")]
#[command(about = "Contact Corruption Detector - Analyze VCF files for data quality issues")]
#[command(version, author)]
pub struct Cli {
    /// Increase verbosity (-v, -vv, -vvv for more verbose output)
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,

    /// Quiet mode (suppress progress and info output)
    #[arg(short, long)]
    pub quiet: bool,

    /// Disable colored output
    #[arg(long)]
    pub no_color: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Scan VCF files for corruption and quality issues
    Scan {
        /// Path to scan (file or directory)
        #[arg(short, long)]
        path: PathBuf,

        /// Scan directories recursively
        #[arg(long, default_value = "false")]
        recursive: bool,

        /// File glob patterns to include
        #[arg(short, long, default_value = "*.vcf")]
        glob: Vec<String>,

        /// Output format
        #[arg(short, long, value_enum, default_value = "text")]
        output: OutputFormat,

        /// Output file (default: stdout)
        #[arg(long)]
        out_file: Option<PathBuf>,

        /// Configuration file path
        #[arg(short, long)]
        config: Option<PathBuf>,

        /// Number of parallel threads (0 = auto)
        #[arg(short, long)]
        threads: Option<usize>,

        /// Process only one contact per file
        #[arg(long)]
        one_per_file: bool,

        /// Exit with non-zero code on high/critical issues
        #[arg(long)]
        fail_on_high: bool,

        /// Stream output as JSON Lines
        #[arg(long)]
        json_lines: bool,

        /// Include statistics in output
        #[arg(long)]
        stats: bool,

        /// Skip processing PHOTO properties
        #[arg(long)]
        skip_photos: bool,

        /// Use strict parsing mode
        #[arg(long)]
        strict: bool,
    },
    /// Repair issues based on detection report
    Repair {
        /// Path to JSON report file from scan
        #[arg(short, long)]
        report: PathBuf,

        /// Output directory for repaired files
        #[arg(short, long)]
        output_dir: PathBuf,

        /// Create backup files before repair
        #[arg(long, default_value = "true")]
        backup: bool,

        /// Automatically apply fixes without confirmation
        #[arg(long)]
        auto_fix: bool,

        /// Interactive repair mode
        #[arg(short, long)]
        interactive: bool,
    },
    /// Validate configuration file
    ValidateConfig {
        /// Configuration file to validate
        #[arg(short, long)]
        config: PathBuf,
    },
    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: Shell,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum OutputFormat {
    /// Human-readable text output
    Text,
    /// JSON format
    Json,
    /// CSV format
    Csv,
    /// HTML report
    Html,
    /// SARIF format
    Sarif,
    /// JSON Lines (streaming)
    JsonLines,
}

/// Run the CLI application
pub async fn run(cli: Cli) -> Result<i32> {
    // Validate conflicting global flags
    if cli.quiet && cli.verbose > 0 {
        return Err(crate::CcdrError::Validation(
            "Cannot specify both --quiet and --verbose flags".to_string(),
        ));
    }

    // Log global flags for debugging
    tracing::debug!(
        verbose = cli.verbose,
        quiet = cli.quiet,
        no_color = cli.no_color,
        "Global CLI flags processed"
    );

    match cli.command {
        Commands::Scan {
            path,
            recursive,
            glob,
            output,
            out_file,
            config,
            threads,
            one_per_file,
            fail_on_high,
            json_lines,
            stats,
            skip_photos: _skip_photos, // TODO: Use for photo filtering
            strict,
        } => {
            run_scan_command(
                path,
                recursive,
                glob,
                output,
                out_file,
                config,
                threads,
                one_per_file,
                fail_on_high,
                json_lines,
                stats,
                strict,
                cli.quiet,
            )
            .await
        }
        Commands::Repair { .. } => {
            tracing::debug!("Repair command called");
            Ok(0)
        }
        Commands::ValidateConfig { .. } => {
            tracing::debug!("ValidateConfig command called");
            Ok(0)
        }
        Commands::Completions { .. } => {
            tracing::debug!("Completions command called");
            Ok(0)
        }
    }
}

/// Execute the scan command with full end-to-end processing
#[allow(clippy::too_many_arguments)]
async fn run_scan_command(
    path: PathBuf,
    recursive: bool,
    glob: Vec<String>,
    output: OutputFormat,
    out_file: Option<PathBuf>,
    config_path: Option<PathBuf>,
    threads: Option<usize>,
    one_per_file: bool,
    fail_on_high: bool,
    json_lines: bool,
    stats: bool,
    strict: bool,
    quiet: bool,
) -> Result<i32> {
    let mut run_stats = RunStats::new();

    // Create progress reporter
    let progress_reporter = ProgressReporter::new(quiet, stats);

    // Load configuration
    let config = if let Some(config_path) = config_path {
        tracing::info!("Loading configuration from {:?}", config_path);
        Config::load(&config_path)?
    } else {
        tracing::debug!("Using default configuration");
        Config::load_with_defaults(None)?
    };

    // Validate configuration
    config.validate()?;

    // Create parser configuration
    let parser_config = ParserConfig {
        malformed: if strict {
            crate::parser::vcard::MalformedPolicy::Error
        } else {
            crate::parser::vcard::MalformedPolicy::Warn
        },
    };

    // Configure scan options
    let scan_options = ScanOptions {
        recursive,
        file_extensions: if glob.is_empty() {
            vec!["vcf".to_string()]
        } else {
            // Convert glob patterns like "*.vcf" to extensions like "vcf"
            glob.into_iter()
                .filter_map(|pattern| {
                    if pattern.starts_with("*.") && pattern.len() > 2 {
                        let ext = &pattern[2..];
                        if !ext.is_empty() && !ext.contains('.') {
                            Some(ext.to_string())
                        } else if ext.contains('.') {
                            // Handle "*.backup.vcf" -> "vcf" (get final extension)
                            ext.rsplit('.')
                                .next()
                                .filter(|s| !s.is_empty())
                                .map(|s| s.to_string())
                        } else {
                            None // Skip empty or invalid extensions
                        }
                    } else if pattern.contains('.')
                        && !pattern.starts_with('.')
                        && !pattern.ends_with('.')
                    {
                        // Extract extension from patterns like "file.vcf"
                        pattern
                            .rsplit('.')
                            .next()
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string())
                    } else if !pattern.contains('.') && !pattern.is_empty() {
                        // Assume it's already just an extension
                        Some(pattern)
                    } else {
                        None // Skip invalid patterns like ".", "", etc.
                    }
                })
                .collect()
        },
        one_per_file,
    };

    // Discover files
    tracing::info!("Discovering files in {:?}", path);
    let files = discover_files(&path, &scan_options)?;
    tracing::info!("Found {} files to process", files.len());

    // Create progress bar for file processing
    let progress_bar = progress_reporter.create_scan_progress(files.len());

    // Configure thread pool if requested
    if let Some(thread_count) = threads {
        if thread_count == 0 {
            // Auto-detect based on CPU cores
            rayon::ThreadPoolBuilder::new()
                .build_global()
                .map_err(|e| {
                    crate::CcdrError::Detection(format!("Failed to configure thread pool: {}", e))
                })?;
        } else {
            rayon::ThreadPoolBuilder::new()
                .num_threads(thread_count)
                .build_global()
                .map_err(|e| {
                    crate::CcdrError::Detection(format!("Failed to configure thread pool: {}", e))
                })?;
        }
    }

    // Process files in parallel and collect results
    tracing::info!("Processing files with parallel scanning");
    let file_results: Vec<(PathBuf, std::result::Result<Vec<_>, crate::CcdrError>)> = files
        .par_iter()
        .map(|file_path| {
            tracing::debug!("Processing file: {:?}", file_path);
            let result = parse_file_to_contacts(file_path, &parser_config);
            (file_path.clone(), result)
        })
        .collect();

    // Build contact index with deterministic ordering
    let mut contact_index = ContactIndex::new();

    // Sort file results by path for deterministic output
    let mut sorted_results = file_results;
    sorted_results.sort_by(|a, b| a.0.cmp(&b.0));

    for (_file_path, parse_result) in sorted_results {
        let contacts = parse_result?;
        let contact_count = contacts.len();

        // Sort contacts within each file by card index for deterministic ordering
        let mut sorted_contacts = contacts;
        sorted_contacts.sort_by_key(|contact| contact.source.card_index);

        for contact in sorted_contacts {
            contact_index.add(contact);
        }

        run_stats.add_file();
        run_stats.add_contacts(contact_count);

        // Update progress bar
        if let Some(ref pb) = progress_bar {
            pb.inc(1);
        }
    }

    // Finish progress bar
    progress_reporter.finish_progress(progress_bar);

    tracing::info!(
        "Processed {} contacts from {} files",
        run_stats.total_contacts,
        run_stats.total_files
    );

    // Create detection engine with rules
    let mut engine = DetectionEngine::default();

    // Add email cross-contamination rule
    engine.add_rule(Box::new(EmailCrossContaminationRule))?;

    // Add name/email mismatch rule with patterns from config
    if !config.mismatch_patterns.is_empty() {
        // Build all patterns first to ensure they're all valid before adding rule
        let mut rule_patterns = Vec::new();
        for config_pattern in &config.mismatch_patterns {
            let rule_pattern = RuleMismatchPattern::new(
                config_pattern.id.clone(),
                &config_pattern.name_pattern,
                &config_pattern.email_pattern,
                config_pattern.confidence as f32,
                config_pattern.description.clone(),
            )
            .map_err(|e| {
                crate::CcdrError::Validation(format!(
                    "Invalid mismatch pattern '{}': {}",
                    config_pattern.id, e
                ))
            })?;
            rule_patterns.push(rule_pattern);
        }
        engine.add_rule(Box::new(NameEmailMismatchRule::new(rule_patterns)))?;
    }

    // Add duplicate contacts rule
    engine.add_rule(Box::new(DuplicateContactsRule))?;

    // Run detection
    tracing::info!("Running detection rules");
    let issues = engine.run(&contact_index).await?;
    tracing::info!("Found {} issues", issues.len());

    // Finalize statistics
    let final_stats = run_stats.finish();

    // Handle streaming JSON Lines output
    if json_lines || matches!(output, OutputFormat::JsonLines) {
        let mut writer: Box<dyn Write> = if let Some(out_file) = out_file {
            Box::new(File::create(out_file)?)
        } else {
            Box::new(io::stdout())
        };

        write_jsonl(&mut writer, &issues, &final_stats)?;
        writer.flush()?;
    } else {
        // Generate report in requested format
        let report_content = match output {
            OutputFormat::Text => render_text(&issues, &final_stats, true),
            OutputFormat::Json => render_json_string(&issues, &final_stats)?,
            OutputFormat::Csv => render_csv_string(&issues, &final_stats)?,
            OutputFormat::Html => {
                return Err(crate::CcdrError::Validation(
                    "HTML output not yet implemented".to_string(),
                ));
            }
            OutputFormat::Sarif => {
                return Err(crate::CcdrError::Validation(
                    "SARIF output not yet implemented".to_string(),
                ));
            }
            OutputFormat::JsonLines => unreachable!(), // Handled above
        };

        // Write output
        if let Some(out_file) = out_file {
            std::fs::write(out_file, report_content)?;
        } else {
            print!("{}", report_content);
        }
    }

    // Determine exit code based on issues found and --fail-on-high flag
    if fail_on_high {
        let has_high_or_critical = issues.iter().any(|issue| {
            matches!(
                issue.severity,
                crate::detector::engine::IssueSeverity::Critical
                    | crate::detector::engine::IssueSeverity::High
            )
        });

        if has_high_or_critical {
            tracing::warn!("Found high or critical issues, exiting with code 1");
            // Print stats before exiting
            progress_reporter.print_stats(final_stats.total_files, final_stats.total_contacts);
            return Ok(1);
        }
    }

    // Print stats summary to stderr if requested
    progress_reporter.print_stats(final_stats.total_files, final_stats.total_contacts);

    Ok(0)
}
