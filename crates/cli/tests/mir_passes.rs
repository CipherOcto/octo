//! Explicit opt-in MIR pass activation tests (D406).
//!
//! `octo build/run/emit --mir-passes <list>` applies only the named, ordered
//! opt-in passes through the verifier-token pass manager, prints a stderr
//! note, leaves the default pipeline unchanged, and preserves interpreter/
//! LLVM/owned behavior including traps and drops.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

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
    command.env_remove("OCTO_BACKEND");
    command.env("OCTO_CACHE", "0");
    command
}

fn run(args: &[&str]) -> Output {
    octo().args(args).output().expect("octo starts")
}

fn run_with_backend(args: &[&str], backend: Option<&str>) -> Output {
    let mut command = octo();
    if let Some(backend) = backend {
        command.env("OCTO_BACKEND", backend);
    }
    command.args(args).output().expect("octo starts")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn temp_source(name: &str, source: &str) -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "octo_mir_passes_{name}_{}_{counter}.octo",
        std::process::id()
    ));
    fs::write(&path, source).expect("write temporary source");
    path
}

fn path_str(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[test]
fn help_lists_mir_passes_switch() {
    let help = run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    let text = stdout(&help);
    assert!(text.contains("--mir-passes <list>"));
    assert!(text.contains("constant-folding"));
    assert!(text.contains("dead-code-elimination"));
    assert!(text.contains("proved-check-elimination"));
}

#[test]
fn emit_mir_passes_changes_ir_prints_note_and_default_is_unchanged() {
    let default = run(&[
        "emit",
        "tests/pass/constant_folding/input.octo",
        "--emit=ll",
    ]);
    assert_eq!(default.status.code(), Some(0));
    assert_eq!(stderr(&default), "");
    let default_ir = stdout(&default);

    let passes = "constant-folding,dead-code-elimination";
    let folded = run(&[
        "emit",
        "tests/pass/constant_folding/input.octo",
        "--emit=ll",
        "--mir-passes",
        passes,
    ]);
    assert_eq!(folded.status.code(), Some(0));
    let note = format!("note: --mir-passes={passes} ran 2 pass(es) (2 changed)\n");
    assert_eq!(stderr(&folded), note);
    let folded_ir = stdout(&folded);
    assert_ne!(default_ir, folded_ir, "opt-in passes did not change IR");
    assert!(
        !folded_ir.contains("@octo_tmp_"),
        "folded temporaries remain"
    );

    let repeated = run(&[
        "emit",
        "tests/pass/constant_folding/input.octo",
        "--emit=ll",
        "--mir-passes",
        passes,
    ]);
    assert_eq!(repeated.stdout, folded.stdout);

    let proved = run(&[
        "emit",
        "tests/strip/checks.octo",
        "--emit=ll",
        "--mir-passes",
        "proved-check-elimination",
    ]);
    assert_eq!(proved.status.code(), Some(0));
    assert_eq!(
        stderr(&proved),
        "note: --mir-passes=proved-check-elimination ran 1 pass(es) (1 changed)\n"
    );
    let proved_ir = stdout(&proved);
    assert!(!proved_ir.contains("ensures clause `result == x + 1`"));
    assert!(proved_ir.contains("ensures clause `result >= 0` failed in function `unproved`"));
    assert!(proved_ir.contains("requires clause `x >= 0` failed in function `good`"));
    assert!(proved_ir.contains("assertion `x > 0` failed"));
}

#[test]
fn mir_passes_usage_errors_are_exit_two() {
    for args in [
        vec![
            "emit",
            "tests/pass/dead_code/input.octo",
            "--emit=ll",
            "--mir-passes",
        ],
        vec!["run", "tests/pass/dead_code/input.octo", "--mir-passes"],
        vec!["build", "tests/pass/dead_code/input.octo", "--mir-passes"],
    ] {
        let missing = run(&args);
        assert_eq!(missing.status.code(), Some(2), "missing value: {args:?}");
        assert!(stderr(&missing).contains("--mir-passes` requires"));
    }

    let unknown = run(&[
        "emit",
        "tests/pass/dead_code/input.octo",
        "--emit=ll",
        "--mir-passes",
        "mystery",
    ]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(stderr(&unknown).contains("invalid-pass-list: unknown pass `mystery`"));
    assert!(stderr(&unknown).contains("dead-code-elimination"));

    let duplicate = run(&[
        "run",
        "tests/pass/dead_code/input.octo",
        "--mir-passes",
        "constant-folding,constant-folding",
    ]);
    assert_eq!(duplicate.status.code(), Some(2));
    assert!(stderr(&duplicate).contains("duplicate pass `constant-folding`"));

    let empty = run(&[
        "emit",
        "tests/pass/dead_code/input.octo",
        "--emit=ll",
        "--mir-passes",
        "",
    ]);
    assert_eq!(empty.status.code(), Some(2));
    assert!(stderr(&empty).contains("invalid-pass-list"));

    let repeated = run(&[
        "build",
        "tests/pass/dead_code/input.octo",
        "--mir-passes",
        "dead-code-elimination",
        "--mir-passes",
        "dead-code-elimination",
    ]);
    assert_eq!(repeated.status.code(), Some(2));
    assert!(stderr(&repeated).contains("specified more than once"));
}

#[test]
fn opt_in_passes_preserve_interpreter_llvm_and_owned_behavior() {
    let source = r#"def noisy(v: Int) -> Bool:
    print(v)
    return False

def main():
    a: Int = 1 + 2 * 3
    b: Int = a
    c: Int = b
    if a == 7:
        print(a)
    else:
        print(-1)
    x: Int = 0
    i: Int = 0
    while i < 3:
        x = x + a
        i = i + 1
    print(x)
    flag: Bool = False
    if flag and noisy(5):
        print(999)
    else:
        print(x)
    if True or noisy(6):
        print(c)
    else:
        print(888)
    s: Str = "hi"
    print(s)
"#;
    let path = temp_source("parity", source);
    let file = path_str(&path);
    let passes = "constant-folding,dead-code-elimination,proved-check-elimination";

    let interpreter = run(&["trace", &file]);
    assert_eq!(
        interpreter.status.code(),
        Some(0),
        "{}",
        stderr(&interpreter)
    );
    assert_eq!(stdout(&interpreter), "7\n21\n21\n7\nhi\n");

    for backend in [None, Some("owned")] {
        let default = run_with_backend(&["run", &file], backend);
        assert_eq!(
            default.status.code(),
            Some(0),
            "default run failed on {backend:?}: {}",
            stderr(&default)
        );
        assert_eq!(stdout(&default), stdout(&interpreter));
        assert_eq!(stderr(&default), "");

        let optimized = run_with_backend(&["run", &file, "--mir-passes", passes], backend);
        assert_eq!(
            optimized.status.code(),
            Some(0),
            "optimized run failed on {backend:?}: {}",
            stderr(&optimized)
        );
        assert_eq!(stdout(&optimized), stdout(&interpreter));
        assert_eq!(
            stderr(&optimized),
            format!("note: --mir-passes={passes} ran 3 pass(es) (2 changed)\n")
        );
    }
    fs::remove_file(&path).ok();
}

#[test]
fn opt_in_passes_preserve_runtime_traps() {
    for (name, source, expected) in [
        (
            "divzero",
            "def main():\n    print(1 + 2)\n    x: Int = 1 / 0\n    print(x)\n",
            "division by zero",
        ),
        (
            "overflow",
            "def main():\n    print(1 + 2)\n    x: Int = 9223372036854775807 + 1\n    print(x)\n",
            "integer overflow in `+`",
        ),
    ] {
        let path = temp_source(name, source);
        let file = path_str(&path);
        let passes = "constant-folding,dead-code-elimination";

        let interpreter = run(&["trace", &file]);
        assert_eq!(interpreter.status.code(), Some(1));
        assert_eq!(stdout(&interpreter), "3\n");
        assert!(
            stderr(&interpreter).contains(expected),
            "{}",
            stderr(&interpreter)
        );

        for backend in [None, Some("owned")] {
            let default = run_with_backend(&["run", &file], backend);
            assert_eq!(default.status.code(), Some(1));
            assert_eq!(stdout(&default), "3\n");
            assert!(stderr(&default).contains(expected), "{}", stderr(&default));

            let optimized = run_with_backend(&["run", &file, "--mir-passes", passes], backend);
            assert_eq!(
                optimized.status.code(),
                Some(1),
                "optimized trap run on {backend:?}: {}",
                stderr(&optimized)
            );
            assert_eq!(stdout(&optimized), "3\n");
            let note = format!("note: --mir-passes={passes} ran 2 pass(es) (2 changed)\n");
            assert_eq!(
                stderr(&optimized),
                format!("{note}{}", stderr(&default)),
                "trap diagnostics changed on {backend:?}"
            );
        }
        fs::remove_file(&path).ok();
    }
}

#[test]
fn build_accepts_explicit_mir_passes() {
    let path = temp_source(
        "build",
        "def main():\n    x: Int = 2 + 3 * 4\n    dead: Int = 5\n    if x == 14:\n        print(x)\n    else:\n        print(0)\n",
    );
    let file = path_str(&path);
    let output = std::env::temp_dir().join(format!("octo_mir_passes_build_{}", std::process::id()));
    let out = path_str(&output);
    let built = run(&[
        "build",
        &file,
        "-o",
        &out,
        "--mir-passes",
        "constant-folding,dead-code-elimination",
    ]);
    assert_eq!(built.status.code(), Some(0), "{}", stderr(&built));
    assert_eq!(
        stderr(&built),
        "note: --mir-passes=constant-folding,dead-code-elimination ran 2 pass(es) (2 changed)\n"
    );
    let executed = Command::new(&output)
        .output()
        .expect("built executable starts");
    assert!(executed.status.success());
    assert_eq!(String::from_utf8_lossy(&executed.stdout), "14\n");
    fs::remove_file(&output).ok();
    fs::remove_file(&path).ok();
}
