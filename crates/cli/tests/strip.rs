//! Explicit check-stripping switch tests (D032).
//!
//! `snake build/run/emit --strip-checks=<proved|all>` must remove only the
//! selected lowered runtime checks, print a stderr note, and leave non-contract
//! traps (overflow, bounds) intact.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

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
    command.env("SNAKE_CACHE", "0");
    command
}

fn run(args: &[&str]) -> Output {
    snake().args(args).output().expect("snake starts")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn emit_strip_proved_removes_only_proved_ensures() {
    let default = run(&["emit", "tests/strip/checks.snake", "--emit=ll"]);
    assert_eq!(default.status.code(), Some(0));
    assert_eq!(stderr(&default), "");
    let default_ll = stdout(&default);
    assert!(default_ll.contains("ensures clause `result == x + 1` failed in function `good`"));
    assert!(default_ll.contains("ensures clause `result >= 0` failed in function `unproved`"));
    assert!(default_ll.contains("requires clause `x >= 0` failed in function `good`"));
    assert!(default_ll.contains("assertion `x > 0` failed"));

    let stripped = run(&[
        "emit",
        "tests/strip/checks.snake",
        "--emit=ll",
        "--strip-checks",
        "proved",
    ]);
    assert_eq!(stripped.status.code(), Some(0));
    assert_eq!(
        stderr(&stripped),
        "note: --strip-checks=proved removed 2 runtime check(s)\n"
    );
    let stripped_ll = stdout(&stripped);
    assert_ne!(default_ll, stripped_ll);
    assert!(!stripped_ll.contains("ensures clause `result == x + 1`"));
    // Unknown ensures, requires, and asserts are not stripped.
    assert!(stripped_ll.contains("ensures clause `result >= 0` failed in function `unproved`"));
    assert!(stripped_ll.contains("requires clause `x >= 0` failed in function `good`"));
    assert!(stripped_ll.contains("requires clause `x > 0` failed in function `fail_requires`"));
    assert!(stripped_ll.contains("assertion `x > 0` failed"));
}

#[test]
fn emit_strip_all_removes_all_checks_but_keeps_overflow_traps() {
    let output = run(&[
        "emit",
        "tests/strip/checks.snake",
        "--emit=ll",
        "--strip-checks",
        "all",
    ]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stderr(&output),
        "note: --strip-checks=all removed 7 runtime check(s)\n"
    );
    let ir = stdout(&output);
    for removed in ["requires clause", "ensures clause", "assertion `"] {
        assert!(
            !ir.contains(removed),
            "IR still contains `{removed}`:\n{ir}"
        );
    }
    // Non-contract traps remain emitted.
    assert!(ir.contains("integer overflow in `+`"));
    assert!(ir.contains("integer overflow in `*`"));
    assert!(ir.contains("call void @snake_abort"));
}

#[test]
fn run_strip_proved_keeps_requires_checks() {
    let output = run(&[
        "run",
        "tests/strip/checks.snake",
        "--strip-checks",
        "proved",
    ]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "2\n9\n");
    let err = stderr(&output);
    assert!(err.starts_with("note: --strip-checks=proved removed 2 runtime check(s)\n"));
    assert!(err.contains("requires clause `x > 0` failed in function `fail_requires`"));
}

#[test]
fn run_strip_all_skips_assert_but_keeps_bounds_trap() {
    let asserts = run(&["run", "tests/strip/asserts.snake", "--strip-checks", "all"]);
    assert_eq!(asserts.status.code(), Some(0));
    assert_eq!(stdout(&asserts), "after\n");
    assert_eq!(
        stderr(&asserts),
        "note: --strip-checks=all removed 1 runtime check(s)\n"
    );

    let bounds = run(&["run", "tests/strip/bounds.snake", "--strip-checks", "all"]);
    assert_eq!(bounds.status.code(), Some(1));
    let err = stderr(&bounds);
    assert!(err.starts_with("note: --strip-checks=all removed 0 runtime check(s)\n"));
    assert!(err.contains("list index out of bounds"));
}

#[test]
fn build_with_strip_checks_produces_stripped_executable() {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let exe = std::env::temp_dir().join(format!(
        "snake-strip-build-{}-{counter}",
        std::process::id()
    ));
    let exe_str = exe.to_str().expect("temp path is UTF-8");
    let build = run(&[
        "build",
        "tests/strip/asserts.snake",
        "-o",
        exe_str,
        "--strip-checks",
        "all",
    ]);
    assert_eq!(
        build.status.code(),
        Some(0),
        "build failed: {}",
        stderr(&build)
    );
    assert_eq!(
        stderr(&build),
        "note: --strip-checks=all removed 1 runtime check(s)\n"
    );
    let executed = Command::new(&exe).output().expect("built binary runs");
    assert_eq!(executed.status.code(), Some(0));
    assert_eq!(stdout(&executed), "after\n");
    let _ = fs::remove_file(&exe);
}

#[test]
fn strip_checks_usage_errors_and_scope() {
    for (args, expected) in [
        (
            &["build", "tests/strip/asserts.snake", "--strip-checks"][..],
            "error: `--strip-checks` requires a mode (`proved` or `all`)",
        ),
        (
            &["run", "tests/strip/asserts.snake", "--strip-checks"][..],
            "error: `--strip-checks` requires a mode (`proved` or `all`)",
        ),
        (
            &[
                "emit",
                "tests/strip/asserts.snake",
                "--emit=ll",
                "--strip-checks",
            ][..],
            "error: `--strip-checks` requires a mode (`proved` or `all`)",
        ),
        (
            &[
                "build",
                "tests/strip/asserts.snake",
                "--strip-checks",
                "bogus",
            ][..],
            "error: unknown --strip-checks mode `bogus` (expected `proved` or `all`)",
        ),
        (
            &[
                "run",
                "tests/strip/asserts.snake",
                "--strip-checks",
                "bogus",
            ][..],
            "error: unknown --strip-checks mode `bogus` (expected `proved` or `all`)",
        ),
        (
            &[
                "emit",
                "tests/strip/asserts.snake",
                "--emit=ll",
                "--strip-checks",
                "bogus",
            ][..],
            "error: unknown --strip-checks mode `bogus` (expected `proved` or `all`)",
        ),
        (
            &[
                "build",
                "tests/strip/asserts.snake",
                "--strip-checks",
                "all",
                "--strip-checks",
                "proved",
            ][..],
            "error: `--strip-checks` specified more than once",
        ),
        (
            &[
                "run",
                "tests/strip/asserts.snake",
                "--strip-checks",
                "all",
                "--strip-checks",
                "proved",
            ][..],
            "error: `--strip-checks` specified more than once",
        ),
        (
            &[
                "emit",
                "tests/strip/asserts.snake",
                "--emit=ll",
                "--strip-checks",
                "all",
                "--strip-checks",
                "proved",
            ][..],
            "error: `--strip-checks` specified more than once",
        ),
        (
            &[
                "check",
                "tests/strip/asserts.snake",
                "--strip-checks",
                "all",
            ][..],
            "error: unknown option `--strip-checks`",
        ),
        (
            &[
                "trace",
                "tests/strip/asserts.snake",
                "--strip-checks",
                "all",
            ][..],
            "error: unknown option `--strip-checks`",
        ),
        (
            &["test", "tests/strip/asserts.snake", "--strip-checks", "all"][..],
            "error: unknown option `--strip-checks`",
        ),
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert_eq!(stdout(&output), "", "args: {args:?}");
        let err = stderr(&output);
        assert!(
            err.contains(expected),
            "args {args:?} stderr missing `{expected}`: {err}"
        );
    }
}
