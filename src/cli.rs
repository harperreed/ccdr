// ABOUTME: Command-line interface definition and argument parsing for ccdr.
// ABOUTME: Provides structured CLI commands and global options using clap derive macros.

use crate::Result;
use clap::{Parser, Subcommand, ValueEnum};
use clap_complete::Shell;
use std::path::PathBuf;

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
pub fn run(cli: Cli) -> Result<i32> {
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

    // For now, just return 0 for all commands
    // TODO: Implement actual command logic
    match cli.command {
        Commands::Scan { .. } => {
            tracing::debug!("Scan command called");
            Ok(0)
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
