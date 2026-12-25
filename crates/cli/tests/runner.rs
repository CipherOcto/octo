//! M3 deterministic test-runner golden tests (`snake test <file>`).
//!
//! Each `tests/test/<name>/` contains `input.snake`, `expected.stdout`, and
//! `expected.exit`. Test blocks run in declaration order on the MIR
//! interpreter; the command must write nothing to stderr.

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

fn case_names() -> Vec<String> {
    let root = repo_root().join("tests/test");
    let mut names: Vec<String> = fs::read_dir(&root)
        .unwrap_or_else(|error| panic!("cannot read `{}`: {error}", root.display()))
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
    assert!(!names.is_empty(), "no test-runner cases found");
    names
}

#[test]
fn test_runner_suite_matches_expected_output() {
    let root = repo_root();
    for name in case_names() {
        let dir = root.join("tests/test").join(&name);
        let relative = format!("tests/test/{name}/input.snake");
        let output = snake()
            .args(["test", &relative])
            .output()
            .expect("snake test starts");

        let expected_stdout = fs::read_to_string(dir.join("expected.stdout")).unwrap_or_default();
        let expected_exit: i32 = fs::read_to_string(dir.join("expected.exit"))
            .unwrap_or_else(|_| panic!("missing expected.exit for `{name}`"))
            .trim()
            .parse()
            .expect("expected.exit is an integer");

        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "test stdout mismatch for `{name}`"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "test runner wrote to stderr for `{name}`"
        );
        assert_eq!(
            output.status.code(),
            Some(expected_exit),
            "test exit mismatch for `{name}`"
        );
    }
}
