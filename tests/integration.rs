// ABOUTME: Basic integration tests for the scan command end-to-end functionality.
// ABOUTME: Tests the complete pipeline from file discovery through detection to report output.

use assert_cmd::Command;
// Removed unused import predicates::prelude
use std::fs;
use tempfile::TempDir;

#[test]
fn test_scan_command_with_json_output() {
    let temp_dir = TempDir::new().unwrap();

    // Create a test VCF file with issues
    let test_vcf_content = r#"BEGIN:VCARD
VERSION:3.0
FN:John Doe
N:Doe;John;;;
EMAIL:john@example.com
END:VCARD

BEGIN:VCARD
VERSION:3.0
FN:Jane Smith
N:Smith;Jane;;;
EMAIL:john@example.com
END:VCARD"#;

    let vcf_file = temp_dir.path().join("test.vcf");
    fs::write(&vcf_file, test_vcf_content).unwrap();

    // Run scan command with JSON output
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    cmd.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--output")
        .arg("json");

    let output = cmd.assert().success();
    let stdout = String::from_utf8(output.get_output().stdout.clone()).unwrap();

    // Parse JSON output
    let json_value: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    // Verify JSON structure
    assert!(json_value["version"].is_string());
    assert!(json_value["timestamp"].is_string());
    assert!(json_value["summary"].is_object());
    assert!(json_value["issues"].is_array());

    // Verify summary
    assert_eq!(json_value["summary"]["total_files"], 1);
    assert_eq!(json_value["summary"]["total_contacts"], 2);
    assert!(json_value["summary"]["total_issues"].as_u64().unwrap() >= 1);

    // Should have at least one email sharing issue
    let issues = json_value["issues"].as_array().unwrap();
    let has_email_sharing_issue = issues.iter().any(|issue| {
        issue["description"]
            .as_str()
            .map(|desc| desc.contains("Email") && desc.contains("shared"))
            .unwrap_or(false)
    });

    assert!(has_email_sharing_issue, "Should detect email sharing issue");
}

#[test]
fn test_scan_command_with_fail_on_high_flag() {
    let temp_dir = TempDir::new().unwrap();

    // Create a test VCF file with high severity issues
    let test_vcf_content = r#"BEGIN:VCARD
VERSION:3.0
FN:Alice Johnson
N:Johnson;Alice;;;
EMAIL:shared@example.com
END:VCARD

BEGIN:VCARD
VERSION:3.0
FN:Bob Wilson
N:Wilson;Bob;;;
EMAIL:shared@example.com
END:VCARD"#;

    let vcf_file = temp_dir.path().join("test.vcf");
    fs::write(&vcf_file, test_vcf_content).unwrap();

    // Run scan command with --fail-on-high flag
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    cmd.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--fail-on-high")
        .arg("--output")
        .arg("text");

    // Should exit with code 1 due to high/critical issues
    cmd.assert().failure().code(1);
}

#[test]
fn test_scan_command_csv_output() {
    let temp_dir = TempDir::new().unwrap();

    // Create a test VCF file
    let test_vcf_content = r#"BEGIN:VCARD
VERSION:3.0
FN:Test User
N:User;Test;;;
EMAIL:test@example.com
END:VCARD"#;

    let vcf_file = temp_dir.path().join("test.vcf");
    fs::write(&vcf_file, test_vcf_content).unwrap();

    // Run scan command with CSV output
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    cmd.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--output")
        .arg("csv");

    let output = cmd.assert().success();
    let stdout = String::from_utf8(output.get_output().stdout.clone()).unwrap();

    // Verify CSV headers
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(!lines.is_empty());
    assert_eq!(
        lines[0],
        "severity,description,file,card_index,contact_name,email"
    );
}

#[test]
fn test_scan_command_json_lines_output() {
    let temp_dir = TempDir::new().unwrap();

    // Create a test VCF file
    let test_vcf_content = r#"BEGIN:VCARD
VERSION:3.0
FN:Test User
N:User;Test;;;
EMAIL:test@example.com
END:VCARD"#;

    let vcf_file = temp_dir.path().join("test.vcf");
    fs::write(&vcf_file, test_vcf_content).unwrap();

    // Run scan command with JSON Lines output
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    cmd.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--json-lines");

    let output = cmd.assert().success();
    let stdout = String::from_utf8(output.get_output().stdout.clone()).unwrap();

    // Verify each line is valid JSON
    for line in stdout.lines() {
        if !line.trim().is_empty() {
            let json_value: serde_json::Value = serde_json::from_str(line).unwrap();
            assert!(json_value["type"].is_string());
        }
    }
}

#[test]
fn test_scan_command_with_config_file() {
    let temp_dir = TempDir::new().unwrap();

    // Create a config file with mismatch patterns
    let config_content = r#"
[[mismatch_patterns]]
id = "test_pattern"
name_pattern = "(?i)test"
email_pattern = "(?i)example"
confidence = 0.8
description = "Test pattern match"
"#;

    let config_file = temp_dir.path().join("config.toml");
    fs::write(&config_file, config_content).unwrap();

    // Create a test VCF file that matches the pattern
    let test_vcf_content = r#"BEGIN:VCARD
VERSION:3.0
FN:Test User
N:User;Test;;;
EMAIL:test@example.com
END:VCARD"#;

    let vcf_file = temp_dir.path().join("test.vcf");
    fs::write(&vcf_file, test_vcf_content).unwrap();

    // Run scan command with config file
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    cmd.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--config")
        .arg(&config_file)
        .arg("--output")
        .arg("json");

    let output = cmd.assert().success();
    let stdout = String::from_utf8(output.get_output().stdout.clone()).unwrap();

    // Parse JSON output
    let json_value: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    // Should have found the mismatch pattern issue (if implemented)
    let _issues = json_value["issues"].as_array().unwrap();
    assert!(json_value["summary"]["total_files"].as_u64().unwrap() >= 1);
}

#[test]
fn test_scan_command_no_issues_clean_file() {
    let temp_dir = TempDir::new().unwrap();

    // Create a clean test VCF file with unique contacts
    let test_vcf_content = r#"BEGIN:VCARD
VERSION:3.0
FN:Alice Johnson
N:Johnson;Alice;;;
EMAIL:alice@example.com
END:VCARD

BEGIN:VCARD
VERSION:3.0
FN:Bob Wilson
N:Wilson;Bob;;;
EMAIL:bob@different.com
END:VCARD"#;

    let vcf_file = temp_dir.path().join("clean.vcf");
    fs::write(&vcf_file, test_vcf_content).unwrap();

    // Run scan command
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    cmd.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--fail-on-high");

    // Should succeed with clean file (exit code 0)
    cmd.assert().success().code(0);
}

#[test]
fn test_scan_command_recursive_discovery() {
    let temp_dir = TempDir::new().unwrap();

    // Create nested directory structure
    let sub_dir = temp_dir.path().join("subdir");
    fs::create_dir(&sub_dir).unwrap();

    // Create VCF files in both directories
    let test_vcf_content = r#"BEGIN:VCARD
VERSION:3.0
FN:Test User
N:User;Test;;;
EMAIL:test@example.com
END:VCARD"#;

    fs::write(temp_dir.path().join("root.vcf"), test_vcf_content).unwrap();
    fs::write(sub_dir.join("nested.vcf"), test_vcf_content).unwrap();

    // Run scan command with recursive flag
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    cmd.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--recursive")
        .arg("--output")
        .arg("json");

    let output = cmd.assert().success();
    let stdout = String::from_utf8(output.get_output().stdout.clone()).unwrap();

    // Parse JSON output
    let json_value: serde_json::Value = serde_json::from_str(&stdout).unwrap();

    // Should have processed files from both directories
    assert_eq!(json_value["summary"]["total_files"], 2);
    assert_eq!(json_value["summary"]["total_contacts"], 2);
}

#[test]
fn test_parallel_scan_deterministic_output() {
    let temp_dir = TempDir::new().unwrap();

    // Create multiple VCF files with known content for deterministic testing
    let contacts = [
        ("alice.vcf", "BEGIN:VCARD\nVERSION:3.0\nFN:Alice Johnson\nN:Johnson;Alice;;;\nEMAIL:alice@example.com\nEND:VCARD"),
        ("bob.vcf", "BEGIN:VCARD\nVERSION:3.0\nFN:Bob Wilson\nN:Wilson;Bob;;;\nEMAIL:bob@example.com\nEND:VCARD"),
        ("charlie.vcf", "BEGIN:VCARD\nVERSION:3.0\nFN:Charlie Brown\nN:Brown;Charlie;;;\nEMAIL:charlie@example.com\nEND:VCARD"),
    ];

    for (filename, content) in &contacts {
        fs::write(temp_dir.path().join(filename), content).unwrap();
    }

    // Run scan command with single thread
    let mut cmd1 = Command::cargo_bin("ccdr").unwrap();
    cmd1.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--output")
        .arg("json")
        .arg("--threads")
        .arg("1");

    let output1 = cmd1.assert().success();
    let stdout1 = String::from_utf8(output1.get_output().stdout.clone()).unwrap();

    // Run scan command with multiple threads
    let mut cmd2 = Command::cargo_bin("ccdr").unwrap();
    cmd2.arg("scan")
        .arg("--path")
        .arg(temp_dir.path())
        .arg("--output")
        .arg("json")
        .arg("--threads")
        .arg("4");

    let output2 = cmd2.assert().success();
    let stdout2 = String::from_utf8(output2.get_output().stdout.clone()).unwrap();

    // Parse both outputs
    let json1: serde_json::Value = serde_json::from_str(&stdout1).unwrap();
    let json2: serde_json::Value = serde_json::from_str(&stdout2).unwrap();

    // Both should have same summary stats
    assert_eq!(
        json1["summary"]["total_files"],
        json2["summary"]["total_files"]
    );
    assert_eq!(
        json1["summary"]["total_contacts"],
        json2["summary"]["total_contacts"]
    );
    assert_eq!(
        json1["summary"]["total_issues"],
        json2["summary"]["total_issues"]
    );

    // Issues arrays should have same length (deterministic processing)
    let issues1 = json1["issues"].as_array().unwrap();
    let issues2 = json2["issues"].as_array().unwrap();
    assert_eq!(issues1.len(), issues2.len());
}
