// ABOUTME: Main entry point for the ccdr CLI tool.
// ABOUTME: Provides command-line interface for contact corruption detection in VCard files.

#![forbid(unsafe_code)]

use tracing_subscriber::{fmt, EnvFilter};

fn main() {
    // Initialize tracing subscriber with env filter (default INFO)
    // TODO: Add --no-color flag support later
    let subscriber = fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("Failed to set tracing subscriber");

    tracing::debug!("ccdr starting up");

    println!("Hello, world!");
}
