use assert_cmd::Command;
use insta::assert_snapshot;

#[test]
fn test_help_output() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd.arg("--help").output().unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();

    // Snapshot the help output
    assert_snapshot!(stdout);
}

#[test]
fn test_scan_command_parsing() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd
        .args(&["scan", "--path", ".", "--output", "json"])
        .output()
        .unwrap();

    // Should succeed (return 0) even though it's a no-op
    assert!(output.status.success());
}

#[test]
fn test_repair_command_parsing() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd
        .args(&[
            "repair",
            "--report",
            "report.json",
            "--output-dir",
            "repaired/",
        ])
        .output()
        .unwrap();

    // Should succeed (return 0) even though it's a no-op
    assert!(output.status.success());
}

#[test]
fn test_validate_config_command_parsing() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd
        .args(&["validate-config", "--config", "config.toml"])
        .output()
        .unwrap();

    // Should succeed (return 0) even though it's a no-op
    assert!(output.status.success());
}

#[test]
fn test_completions_command_parsing() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd.args(&["completions", "bash"]).output().unwrap();

    // Should succeed (return 0) even though it's a no-op
    assert!(output.status.success());
}

#[test]
fn test_global_flags() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd
        .args(&["--no-color", "scan", "--path", "."])
        .output()
        .unwrap();

    // Should succeed with --no-color flag
    assert!(output.status.success());
}

#[test]
fn test_verbose_quiet_conflict() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd
        .args(&["-v", "--quiet", "scan", "--path", "."])
        .output()
        .unwrap();

    // Should fail with error due to conflicting flags
    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Cannot specify both --quiet and --verbose flags"));
}

#[test]
fn test_verbose_levels() {
    let mut cmd = Command::cargo_bin("ccdr").unwrap();
    let output = cmd.args(&["-vvv", "scan", "--path", "."]).output().unwrap();

    // Should succeed with multiple verbose flags
    assert!(output.status.success());
}
