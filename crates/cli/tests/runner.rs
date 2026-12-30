//! M3 deterministic test-runner golden tests (`octo test <file>`).
//!
//! Each `tests/test/<name>/` contains `input.octo`, `expected.stdout`, and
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

fn octo() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_octo"));
    command.current_dir(repo_root());
    command.env_remove("OCTO_RUNTIME");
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
    octo().args(args).output().expect("octo test starts")
}

#[test]
fn test_list_prints_names_without_running() {
    let output = run_test(&["test", "--list", "tests/test/failing/input.octo"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "first\nsecond\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn test_filter_selects_by_case_sensitive_name_substring() {
    let output = run_test(&["test", "tests/test/failing/input.octo", "-k", "first"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "test first ... ok\n1 tests, 1 passed, 0 failed\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");

    let output = run_test(&["test", "-k", "second", "tests/test/failing/input.octo"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "test second ... FAILED: tests/test/failing/input.octo:9:5: runtime error: assertion `x == 3` failed\n1 tests, 0 passed, 1 failed\n"
    );

    let output = run_test(&[
        "test",
        "--list",
        "-k",
        "contract",
        "tests/test/passing/input.octo",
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
        "tests/test/passing/input.octo",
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
    let output = run_test(&["test", "tests/test/passing/input.octo", "-k", "missing"]);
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
                "tests/test/passing/input.octo",
                "-k",
                "a",
                "-k",
                "b",
            ][..],
            "error: `-k` specified more than once",
        ),
        (
            &["test", "tests/test/passing/input.octo", "--list", "--list"][..],
            "error: `--list` specified more than once",
        ),
        (
            &["test", "tests/test/passing/input.octo", "--nope"][..],
            "error: unknown option `--nope`",
        ),
        (
            &["test", "tests/test/passing/input.octo", "extra.octo"][..],
            "error: unexpected extra argument `extra.octo`",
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
        let relative = format!("tests/test/{name}/input.octo");
        let output = octo()
            .args(["test", &relative])
            .output()
            .expect("octo test starts");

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

fn assert_same_output(left: &std::process::Output, right: &std::process::Output, what: &str) {
    assert_eq!(left.status.code(), right.status.code(), "{what}: exit code");
    assert_eq!(
        String::from_utf8_lossy(&left.stdout),
        String::from_utf8_lossy(&right.stdout),
        "{what}: stdout"
    );
    assert_eq!(
        String::from_utf8_lossy(&left.stderr),
        String::from_utf8_lossy(&right.stderr),
        "{what}: stderr"
    );
}

fn octo_with_backend(backend: Option<&str>) -> Command {
    let mut command = octo();
    command.env_remove("OCTO_BACKEND");
    command.env("OCTO_CACHE", "0");
    if let Some(value) = backend {
        command.env("OCTO_BACKEND", value);
    }
    command
}

#[test]
fn native_test_mode_matches_interpreter_selection_output_and_exit() {
    for args in [
        &["test", "tests/test/passing/input.octo"][..],
        &["test", "tests/test/failing/input.octo"][..],
        &["test", "tests/test/failing/input.octo", "-k", "first"][..],
        &["test", "--list", "tests/test/passing/input.octo"][..],
        &["test", "-k", "missing", "tests/test/passing/input.octo"][..],
    ] {
        let interpreter = octo_with_backend(None)
            .args(args)
            .output()
            .expect("interpreter test starts");
        let mut native_args = vec!["test", "--native"];
        native_args.extend_from_slice(&args[1..]);
        for backend in [None, Some("owned")] {
            let native = octo_with_backend(backend)
                .args(&native_args)
                .output()
                .expect("native test starts");
            assert_same_output(
                &interpreter,
                &native,
                &format!("{args:?} backend={backend:?}"),
            );
        }
    }
}

#[test]
fn native_test_mode_reports_body_stdout_suppression_and_traps_like_interpreter() {
    let source =
        std::env::temp_dir().join(format!("octo-native-test-body-{}.octo", std::process::id()));
    fs::write(
        &source,
        "def main():\n    print(\"main-unused\")\n\ntest \"prints and passes\":\n    print(\"inside\")\n    assert 1 + 1 == 2\n\ntest \"prints and fails\":\n    print(\"before trap\")\n    assert 2 == 3\n",
    )
    .expect("write native test probe source");
    let source = source.to_str().expect("utf-8 path");
    let interpreter = octo_with_backend(None)
        .args(["test", source])
        .output()
        .expect("interpreter test starts");
    for backend in [None, Some("owned")] {
        let native = octo_with_backend(backend)
            .args(["test", "--native", source])
            .output()
            .expect("native test starts");
        assert_same_output(&interpreter, &native, &format!("backend={backend:?}"));
        assert!(
            !String::from_utf8_lossy(&native.stdout).contains("inside"),
            "native test body stdout must stay suppressed like the interpreter"
        );
    }
}

#[test]
fn native_test_mode_runs_cross_module_tests_on_both_backends() {
    let root =
        std::env::temp_dir().join(format!("octo-native-test-modules-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("lib")).expect("create module test dir");
    fs::write(
        root.join("lib/util.octo"),
        "module util\nimport prelude\n\npub def wrap[T](x: T) -> List[T]:\n    return [x]\n",
    )
    .expect("write util module");
    fs::write(
        root.join("input.octo"),
        "module app\nimport \"lib/util.octo\"\n\ndef main():\n    print(0)\n\ntest \"cross module\":\n    xs = wrap(7)\n    assert xs[0] == 7\n",
    )
    .expect("write entry module");
    let source = root.join("input.octo");
    let source = source.to_str().expect("utf-8 path");
    let interpreter = octo_with_backend(None)
        .args(["test", source])
        .output()
        .expect("interpreter test starts");
    for backend in [None, Some("owned")] {
        let native = octo_with_backend(backend)
            .args(["test", "--native", source])
            .output()
            .expect("native test starts");
        assert_same_output(&interpreter, &native, &format!("backend={backend:?}"));
        assert_eq!(
            String::from_utf8_lossy(&native.stdout),
            "test cross module ... ok\n1 tests, 1 passed, 0 failed\n"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn native_test_mode_rejects_duplicate_flag() {
    let output = run_test(&[
        "test",
        "--native",
        "--native",
        "tests/test/passing/input.octo",
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("error: `--native` specified more than once")
    );
}
