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

fn run_test(args: &[&str]) -> std::process::Output {
    snake().args(args).output().expect("snake test starts")
}

#[test]
fn test_list_prints_names_without_running() {
    let output = run_test(&["test", "--list", "tests/test/failing/input.snake"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "first\nsecond\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn test_filter_selects_by_case_sensitive_name_substring() {
    let output = run_test(&["test", "tests/test/failing/input.snake", "-k", "first"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "test first ... ok\n1 tests, 1 passed, 0 failed\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");

    let output = run_test(&["test", "-k", "second", "tests/test/failing/input.snake"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "test second ... FAILED: tests/test/failing/input.snake:9:5: runtime error: assertion `x == 3` failed\n1 tests, 0 passed, 1 failed\n"
    );

    let output = run_test(&[
        "test",
        "--list",
        "-k",
        "contract",
        "tests/test/passing/input.snake",
    ]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "contract checks pass\n"
    );

    let output = run_test(&[
        "test",
        "--list",
        "-k",
        "CONTRACT",
        "tests/test/passing/input.snake",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "error: no tests match filter `CONTRACT`\n"
    );
}

#[test]
fn test_filter_with_no_match_is_exit_two() {
    let output = run_test(&["test", "tests/test/passing/input.snake", "-k", "missing"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "error: no tests match filter `missing`\n"
    );
}

#[test]
fn test_options_usage_errors() {
    for (args, expected) in [
        (&["test"][..], "error: `test` requires a source file"),
        (&["test", "-k"][..], "error: `-k` requires a text value"),
        (
            &[
                "test",
                "tests/test/passing/input.snake",
                "-k",
                "a",
                "-k",
                "b",
            ][..],
            "error: `-k` specified more than once",
        ),
        (
            &["test", "tests/test/passing/input.snake", "--list", "--list"][..],
            "error: `--list` specified more than once",
        ),
        (
            &["test", "tests/test/passing/input.snake", "--nope"][..],
            "error: unknown option `--nope`",
        ),
        (
            &["test", "tests/test/passing/input.snake", "extra.snake"][..],
            "error: unexpected extra argument `extra.snake`",
        ),
    ] {
        let output = run_test(args);
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "",
            "args: {args:?}"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected),
            "args {args:?} stderr missing `{expected}`: {stderr}"
        );
    }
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
