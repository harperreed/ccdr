# ccdr - Contact Corruption Detector Rust

A fast, safe Rust CLI that scans VCF files, detects corruption/quality issues, and outputs reports/formats with optional repair/export.

## Features

- Scans VCard (.vcf) files for corruption and quality issues
- Detects email cross-contamination, name/email mismatches, duplicates
- Outputs reports in multiple formats (text, JSON, CSV, JSONL)
- Safe repair and export capabilities
- Parallel processing for performance

## Installation

```bash
cargo install ccdr
```

## Usage

```bash
# Scan a directory for VCard corruption
ccdr scan /path/to/vcards --output json

# Repair detected issues
ccdr repair issues.json --output-dir repaired/
```

## License

Licensed under either of

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
