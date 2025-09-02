// ABOUTME: Main entry point for the ccdr CLI tool.
// ABOUTME: Provides command-line interface for contact corruption detection in VCard files.

#![forbid(unsafe_code)]

use ccdr::cli;
use clap::Parser;
use tracing_subscriber::{fmt, EnvFilter};

#[tokio::main]
async fn main() {
    let cli = cli::Cli::parse();

    // Map verbosity and quiet flags to appropriate tracing level
    let log_level = if cli.quiet {
        "error"
    } else {
        match cli.verbose {
            0 => "info",
            1 => "debug",
            _ => "trace",
        }
    };

    // Initialize tracing subscriber with proper color and level support
    let subscriber = fmt()
        .with_writer(std::io::stderr) // Write logs to stderr, not stdout
        .with_ansi(!cli.no_color)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level)),
        )
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("Failed to set tracing subscriber");

    tracing::debug!("ccdr starting up");

    let exit_code = match cli::run(cli).await {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Error: {}", e);
            1
        }
    };

    std::process::exit(exit_code);
}
