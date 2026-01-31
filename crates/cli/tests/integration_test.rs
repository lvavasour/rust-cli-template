//! Integration tests for the CLI application.

use std::process::Command;

#[test]
#[allow(clippy::expect_used)]
fn test_cli_help() {
    let output = Command::new(env!("CARGO_BIN_EXE_mycli"))
        .arg("--help")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("A production-grade Rust CLI template"));
}

#[test]
#[allow(clippy::expect_used)]
fn test_cli_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_mycli"))
        .arg("--version")
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mycli"));
}

#[test]
#[allow(clippy::expect_used)]
fn test_run_command_dry_run() {
    let output = Command::new(env!("CARGO_BIN_EXE_mycli"))
        .args(["run", "test-task", "--dry-run"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("DRY RUN"));
    assert!(stdout.contains("test-task"));
}

#[test]
#[allow(clippy::expect_used)]
fn test_completions_bash() {
    let output = Command::new(env!("CARGO_BIN_EXE_mycli"))
        .args(["completions", "bash"])
        .output()
        .expect("Failed to execute command");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mycli"));
}
