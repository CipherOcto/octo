//! M3 proof-lite golden tests (`snake prove <file>`).
//!
//! Each `tests/prove/<name>/` contains `input.snake`, `expected.stdout`, and
//! `expected.exit`. The command must write nothing to stderr.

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
    let root = repo_root().join("tests/prove");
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
    assert!(!names.is_empty(), "no prove cases found");
    names
}

#[test]
fn prove_suite_matches_expected_verdicts() {
    let root = repo_root();
    for name in case_names() {
        let dir = root.join("tests/prove").join(&name);
        let relative = format!("tests/prove/{name}/input.snake");
        let output = snake()
            .args(["prove", &relative])
            .output()
            .expect("snake prove starts");

        let expected_stdout = fs::read_to_string(dir.join("expected.stdout")).unwrap_or_default();
        let expected_exit: i32 = fs::read_to_string(dir.join("expected.exit"))
            .unwrap_or_else(|_| panic!("missing expected.exit for `{name}`"))
            .trim()
            .parse()
            .expect("expected.exit is an integer");

        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "prove stdout mismatch for `{name}`"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "prove wrote to stderr for `{name}`"
        );
        assert_eq!(
            output.status.code(),
            Some(expected_exit),
            "prove exit mismatch for `{name}`"
        );
    }
}
