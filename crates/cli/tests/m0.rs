//! M0 end-to-end test harness.
//!
//! Conventions (see docs/plan.md "Cross-cutting testing rules"):
//! - `tests/run/<name>/input.octo` + `expected.stdout`, `expected.exit`,
//!   optional `expected.stderr`: run via `octo run`.
//! - `tests/ui/<name>/input.octo` + `expected.stderr`: run via `octo check`
//!   and expect exit code 1.
//! - `tests/ui/<name>/input.octo` + `expected.ll`: run via
//!   `octo emit <file> --emit=ll` and compare stdout exactly.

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
    // `OCTO_CLANG` (if set by the caller) is honored by every test so a CI
    // matrix can run the whole suite under another Clang; unset, the compiler
    // resolves its default `clang-19`.
    command.env_remove("OCTO_RUNTIME");
    command
}

fn case_names(parent: &str) -> Vec<String> {
    let root = repo_root().join(parent);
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
    assert!(!names.is_empty(), "no test cases found in `{parent}`");
    names
}

#[test]
fn run_suite_compiles_natively_and_matches_expected_output() {
    let root = repo_root();
    for name in case_names("tests/run") {
        let dir = root.join("tests/run").join(&name);
        let input = format!("tests/run/{name}/input.octo");
        let output = octo()
            .args(["run", &input])
            .output()
            .expect("octo run starts");

        let expected_stdout = fs::read_to_string(dir.join("expected.stdout")).unwrap_or_default();
        let expected_stderr = fs::read_to_string(dir.join("expected.stderr")).unwrap_or_default();
        let expected_exit: i32 = fs::read_to_string(dir.join("expected.exit"))
            .unwrap_or_else(|_| panic!("missing expected.exit for `{name}`"))
            .trim()
            .parse()
            .expect("expected.exit is an integer");

        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected_stdout,
            "stdout mismatch for run case `{name}`"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            expected_stderr,
            "stderr mismatch for run case `{name}`"
        );
        assert_eq!(
            output.status.code(),
            Some(expected_exit),
            "exit code mismatch for run case `{name}`"
        );

        let backends_path = dir.join("backends");
        let directives = fs::read_to_string(&backends_path).unwrap_or_else(|error| {
            panic!(
                "missing or unreadable backends file `{}` for run case `{name}`: {error}",
                backends_path.display()
            )
        });
        let mut seen_owned = false;
        let mut seen_unsupported = false;
        for (line_index, line) in directives.lines().enumerate() {
            let (directive_part, comment) = match line.split_once('#') {
                Some((directive, comment)) => (directive, Some(comment.trim())),
                None => (line, None),
            };
            let directive = directive_part.trim();
            if directive.is_empty() {
                continue;
            }
            match directive {
                "owned" => {
                    assert!(
                        !seen_owned,
                        "repeated `owned` directive in tests/run/{name}/backends line {}",
                        line_index + 1
                    );
                    seen_owned = true;
                    let owned = octo()
                        .env("OCTO_BACKEND", "owned")
                        .args(["run", &input])
                        .output()
                        .expect("owned octo run starts");
                    assert_eq!(
                        String::from_utf8_lossy(&owned.stdout),
                        expected_stdout,
                        "owned stdout mismatch for run case `{name}`"
                    );
                    assert_eq!(
                        String::from_utf8_lossy(&owned.stderr),
                        expected_stderr,
                        "owned stderr mismatch for run case `{name}`"
                    );
                    assert_eq!(
                        owned.status.code(),
                        Some(expected_exit),
                        "owned exit code mismatch for run case `{name}`"
                    );
                }
                "owned-unsupported" => {
                    assert!(
                        !seen_unsupported,
                        "repeated `owned-unsupported` directive in tests/run/{name}/backends line {}",
                        line_index + 1
                    );
                    assert!(
                        comment.is_some_and(|comment| !comment.is_empty()),
                        "tests/run/{name}/backends must explain `owned-unsupported` with a `#` comment on line {}",
                        line_index + 1
                    );
                    seen_unsupported = true;
                    let owned = octo()
                        .env("OCTO_BACKEND", "owned")
                        .args(["run", &input])
                        .output()
                        .expect("owned octo run starts");
                    assert!(
                        !owned.status.success(),
                        "owned run unexpectedly accepted `{name}`"
                    );
                    let stderr = String::from_utf8_lossy(&owned.stderr);
                    assert!(
                        stderr.contains("unsupported:"),
                        "owned run for `{name}` did not report an unsupported diagnostic: {stderr}"
                    );
                }
                other => panic!(
                    "unknown backends directive `{other}` in tests/run/{name}/backends line {}",
                    line_index + 1
                ),
            }
        }
        assert!(
            !(seen_owned && seen_unsupported),
            "tests/run/{name}/backends cannot combine `owned` and `owned-unsupported`"
        );
        assert!(
            seen_owned || seen_unsupported,
            "tests/run/{name}/backends has no directives"
        );
    }
}

#[test]
fn ui_suite_matches_expected_diagnostics_and_ir() {
    let root = repo_root();
    for name in case_names("tests/ui") {
        let dir = root.join("tests/ui").join(&name);
        let input = format!("tests/ui/{name}/input.octo");

        if dir.join("expected.ll").is_file() {
            let output = octo()
                .args(["emit", &input, "--emit=ll"])
                .output()
                .expect("octo emit starts");
            let expected_ll = fs::read_to_string(dir.join("expected.ll")).unwrap();
            assert_eq!(
                output.status.code(),
                Some(0),
                "emit failed for `{name}`: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(
                String::from_utf8_lossy(&output.stdout),
                expected_ll,
                "IR snapshot mismatch for `{name}`"
            );
            assert!(
                output.stderr.is_empty(),
                "emit wrote to stderr for `{name}`: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        } else {
            let expected_stderr = fs::read_to_string(dir.join("expected.stderr"))
                .unwrap_or_else(|_| panic!("missing expected.stderr for `{name}`"));
            let output = octo()
                .args(["check", &input])
                .output()
                .expect("octo check starts");
            assert_eq!(
                output.status.code(),
                Some(1),
                "expected failure for ui case `{name}`"
            );
            assert!(output.stdout.is_empty(), "ui case `{name}` wrote to stdout");
            assert_eq!(
                String::from_utf8_lossy(&output.stderr),
                expected_stderr,
                "diagnostic mismatch for ui case `{name}`"
            );
        }
    }
}

#[test]
fn build_produces_a_native_executable() {
    let root = repo_root();
    let output_path =
        std::env::temp_dir().join(format!("octo-m0-build-{}.exe", std::process::id()));
    let _ = fs::remove_file(&output_path);

    let build = octo()
        .args([
            "build",
            "tests/run/hello/input.octo",
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(build.stdout.is_empty(), "build should be silent on success");
    assert!(output_path.is_file(), "build did not create the executable");

    let run = Command::new(&output_path)
        .output()
        .expect("built executable starts");
    let _ = fs::remove_file(&output_path);
    assert_eq!(String::from_utf8_lossy(&run.stdout), "hello\n");
    assert_eq!(String::from_utf8_lossy(&run.stderr), "");
    assert_eq!(run.status.code(), Some(0));
    let _ = root;
}

#[test]
fn check_is_silent_on_success() {
    let output = octo()
        .args(["check", "examples/hello.octo"])
        .output()
        .expect("octo check starts");
    assert_eq!(output.status.code(), Some(0));
    assert!(
        output.stdout.is_empty(),
        "check should be silent on success"
    );
    assert!(
        output.stderr.is_empty(),
        "check should be silent on success"
    );
}

#[test]
fn missing_clang_override_is_reported_clearly() {
    let output_path =
        std::env::temp_dir().join(format!("octo-m0-missing-clang-{}.exe", std::process::id()));
    let _ = fs::remove_file(&output_path);
    let output = octo()
        .env("OCTO_CLANG", "/nonexistent/octo-clang-19")
        .args([
            "build",
            "tests/run/hello/input.octo",
            "-o",
            output_path.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "stderr: {stderr}");
    assert!(stderr.contains("OCTO_CLANG"), "stderr: {stderr}");
    assert!(stderr.contains("clang"), "stderr: {stderr}");
    assert!(!output_path.exists(), "failed build must not leave output");
}

#[test]
fn help_lists_only_implemented_options() {
    let output = octo().arg("--help").output().expect("octo --help starts");
    assert_eq!(output.status.code(), Some(0));
    let help = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "check",
        "build",
        "run",
        "trace <file>",
        "test <file>",
        "-k <text>",
        "--list",
        "prove <file>",
        "emit",
        "fmt [--check] [<file>]",
        "--emit=ll",
        "--strip-checks <mode>",
        "--self-profile",
        "-o",
        "--link <library>",
        "--library",
        "--rust-crate <dir>",
        "--target <target>",
        "--opt <level>",
        "--cpu <profile>",
        "wasm32-unknown-unknown",
        "OCTO_CACHE",
        "OCTO_CACHE_DIR",
        "octo.toml",
        "runtime --host",
    ] {
        assert!(
            help.contains(expected),
            "help missing `{expected}`:\n{help}"
        );
    }
    for unimplemented in ["--trace", "--emit=ast", "--emit=hir"] {
        assert!(
            !help.contains(unimplemented),
            "help advertises unimplemented `{unimplemented}`:\n{help}"
        );
    }
}

#[test]
fn self_profile_reports_compiler_phases_for_check_and_emit() {
    let check = octo()
        .args(["check", "examples/fib.octo", "--self-profile"])
        .output()
        .expect("octo check starts");
    assert!(
        check.status.success(),
        "check failed: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(
        stderr.contains("self-profile: front_resolve="),
        "stderr: {stderr}"
    );
    for field in ["borrow=", "lower=", "strip=", "emit_ll=", "total="] {
        assert!(stderr.contains(field), "missing `{field}` in: {stderr}");
    }

    let emit = octo()
        .args([
            "emit",
            "examples/fib.octo",
            "--emit=ll",
            "--strip-checks",
            "proved",
            "--self-profile",
        ])
        .output()
        .expect("octo emit starts");
    assert!(
        emit.status.success(),
        "emit failed: {}",
        String::from_utf8_lossy(&emit.stderr)
    );
    let stdout = String::from_utf8_lossy(&emit.stdout);
    assert!(stdout.contains("ModuleID"), "stdout: {stdout}");
    let stderr = String::from_utf8_lossy(&emit.stderr);
    assert!(
        stderr.contains("self-profile: front_resolve="),
        "stderr: {stderr}"
    );
    assert!(stderr.contains("emit_ll="), "stderr: {stderr}");

    let duplicate = octo()
        .args([
            "check",
            "examples/fib.octo",
            "--self-profile",
            "--self-profile",
        ])
        .output()
        .expect("octo check starts");
    assert_eq!(duplicate.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&duplicate.stderr).contains("more than once"));
}

#[test]
fn unsupported_emit_stage_is_a_usage_error() {
    let output = octo()
        .args(["emit", "examples/hello.octo", "--emit=ast"])
        .output()
        .expect("octo emit starts");
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("unsupported --emit stage `ast`"),
        "stderr: {stderr}"
    );
    assert!(output.stdout.is_empty());
}
