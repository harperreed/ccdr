// ABOUTME: Main entry point for the ccdr CLI tool.
// ABOUTME: Provides command-line interface for contact corruption detection in VCard files.

#![forbid(unsafe_code)]

use ccdr::cli;
use clap::Parser;
use tracing_subscriber::{fmt, EnvFilter};

fn main() {
    let cli = cli::Cli::parse();

    // Initialize tracing subscriber with env filter (default INFO)
    // TODO: Support --no-color flag from CLI args
    let subscriber = fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("Failed to set tracing subscriber");

    tracing::debug!("ccdr starting up");

    let exit_code = match cli::run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Error: {}", e);
            1
        }
    };

    std::process::exit(exit_code);
}
