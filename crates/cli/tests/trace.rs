//! Trace-mode golden tests (`snake trace <file>`).
//!
//! Each `tests/trace/<name>/` contains `input.snake`, `expected.stdout`,
//! `expected.stderr` (trace events plus any trap line), and `expected.exit`.
//! Program output stays on stdout; trace events and runtime errors go to
//! stderr.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn snake() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snake"));
    command.current_dir(repo_root());
    command.env_remove("SNAKE_CLANG");
    command.env_remove("SNAKE_RUNTIME");
    command
}

#[test]
fn trace_suite_matches_expected_events_and_output() {
    let root = repo_root();
    let trace_root = root.join("tests/trace");
    let mut names: Vec<String> = fs::read_dir(&trace_root)
        .unwrap_or_else(|error| panic!("cannot read `{}`: {error}", trace_root.display()))
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if entry.path().is_dir() {
                Some(entry.file_name().to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no trace cases found");

    for name in names {
        let dir = trace_root.join(&name);
        let relative = format!("tests/trace/{name}/input.snake");
        let output = snake()
            .args(["trace", &relative])
            .output()
            .expect("snake trace starts");

        let expected_stdout = fs::read_to_string(dir.join("expected.stdout")).unwrap_or_default();
        let expected_stderr = fs::read_to_string(dir.join("expected.stderr")).unwrap_or_default();
        let expected_exit: i32 = fs::read_to_string(dir.join("expected.exit"))
            .unwrap_or_else(|_| panic!("missing expected.exit for trace case `{name}`"))
            .trim()
            .parse()
            .expect("expected.exit is an integer");

        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "stdout mismatch for trace case `{name}`"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            expected_stderr,
            "stderr mismatch for trace case `{name}`"
        );
        assert_eq!(
            output.status.code(),
            Some(expected_exit),
            "exit code mismatch for trace case `{name}`"
        );
    }
}
