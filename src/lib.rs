// ABOUTME: Library entry point for the Contact Corruption Detector Rust (ccdr) crate.
// ABOUTME: Provides core functionality for scanning and analyzing VCard files for corruption and quality issues.

#![forbid(unsafe_code)]

pub mod error;
pub use error::{CcdrError, Result};

pub mod config;
pub use config::Config;

pub mod cli;

pub mod model;

pub mod utils;

pub mod parser;

pub mod scanner;

pub mod index;

pub mod detector;

pub mod report;
