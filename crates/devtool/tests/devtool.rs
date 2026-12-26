//! Integration tests for the `snake-dev` repository tool (D105).

use std::path::PathBuf;
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn dev() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snake-dev"));
    command.current_dir(repo_root());
    command
}

fn assert_silent_success(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "{what} wrote stdout");
    assert!(
        output.stderr.is_empty(),
        "{what} wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn audit_and_counts_check_are_clean() {
    assert_silent_success(&dev().arg("audit").output().expect("audit starts"), "audit");
    assert_silent_success(
        &dev()
            .args(["counts", "--check"])
            .output()
            .expect("counts starts"),
        "counts --check",
    );
}

#[test]
fn counts_prints_derived_facts() {
    let output = dev().arg("counts").output().expect("counts starts");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in [
        "compiler unit tests: 99",
        "UI cases: 116",
        "run cases: 23",
        "oracle cases: 36",
        "trace cases: 20",
        "prove cases: 97",
        "wasm C exports: 32",
    ] {
        assert!(
            stdout.lines().any(|got| got == line),
            "missing `{line}` in:\n{stdout}"
        );
    }
}

#[test]
fn snapshots_are_fresh() {
    assert_silent_success(
        &dev()
            .args(["refresh", "--check"])
            .output()
            .expect("refresh starts"),
        "refresh --check",
    );
}

#[test]
fn usage_errors_exit_two() {
    let output = dev()
        .args(["counts", "--check", "--write"])
        .output()
        .expect("counts starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot be combined"));

    let output = dev().arg("bogus").output().expect("dev starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown command"));

    let output = dev().arg("--help").output().expect("dev starts");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("snake-dev refresh"));
    assert!(stdout.contains("snake-dev counts"));
    assert!(stdout.contains("snake-dev audit"));
}
