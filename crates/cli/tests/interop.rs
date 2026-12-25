//! Rust interop tests: compile the example Rust `cdylib` bridge, link it with
//! native snake builds, and verify the interpreter's explicit boundary.
//!
//! The bridge is compiled directly with `rustc` (same source as the Cargo
//! example) so this test stays self-contained and does not create a lockfile
//! or shared Cargo target directory. Native execution is authoritative; the
//! interpreter is expected to reject extern calls with a source-located error.

use std::collections::BTreeSet;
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

fn snake() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snake"));
    command.current_dir(repo_root());
    command.env_remove("SNAKE_CLANG");
    command.env_remove("SNAKE_RUNTIME");
    command
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "snake-interop-{label}-{}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create interop temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn build_cdylib(source: &Path, output: &Path) {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let build = Command::new(rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(output)
        .arg(source)
        .output()
        .expect("rustc starts");
    assert!(
        build.status.success(),
        "failed to build Rust bridge:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(output.is_file(), "rustc did not produce the cdylib");
}

fn build_bridge(dir: &Path) -> PathBuf {
    let root = repo_root();
    let source = root.join("examples/rust_bridge/src/lib.rs");
    let output = dir.join("libsnake_bridge.so");
    build_cdylib(&source, &output);
    output
}

fn build_second_bridge(dir: &Path) -> PathBuf {
    let root = repo_root();
    let source = root.join("tests/interop/second_bridge.rs");
    let output = dir.join("libsnake_second_bridge.so");
    build_cdylib(&source, &output);
    output
}

fn expected_stdout() -> String {
    fs::read_to_string(repo_root().join("tests/interop/expected.stdout"))
        .expect("read interop expected stdout")
}

fn expected_exit() -> i32 {
    fs::read_to_string(repo_root().join("tests/interop/expected.exit"))
        .expect("read interop expected exit")
        .trim()
        .parse()
        .expect("expected.exit is an integer")
}

fn assert_output(output: &Output) {
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        expected_stdout(),
        "interop stdout mismatch"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "",
        "interop stderr mismatch"
    );
    assert_eq!(
        output.status.code(),
        Some(expected_exit()),
        "interop exit mismatch"
    );
}

#[test]
fn native_run_and_build_link_the_rust_cdylib() {
    let dir = TempDir::new("native");
    let bridge = build_bridge(dir.path());

    // `snake check` does not need the library and stays silent.
    let check = snake()
        .args(["check", "tests/interop/input.snake"])
        .output()
        .expect("snake check starts");
    assert_eq!(check.status.code(), Some(0));
    assert!(check.stdout.is_empty());
    assert!(check.stderr.is_empty());

    // `snake run` links the Rust cdylib and runs natively.
    let run = snake()
        .args(["run", "tests/interop/input.snake", "--link"])
        .arg(&bridge)
        .output()
        .expect("snake run starts");
    assert_output(&run);

    // `snake build` produces a standalone executable; run it from a different
    // working directory to verify the rpath/absolute link handling.
    let exe = dir.path().join("interop-app");
    let build = snake()
        .args(["build", "tests/interop/input.snake", "--link"])
        .arg(&bridge)
        .arg("-o")
        .arg(&exe)
        .output()
        .expect("snake build starts");
    assert!(
        build.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(build.stdout.is_empty(), "build should be silent");
    assert!(build.stderr.is_empty(), "build wrote stderr");
    assert!(exe.is_file(), "build did not create the executable");

    let run_exe = Command::new(&exe)
        .current_dir(dir.path())
        .output()
        .expect("built interop executable starts");
    assert_output(&run_exe);
}

#[test]
fn interpreter_reports_the_extern_boundary() {
    let output = snake()
        .args(["trace", "tests/interop/input.snake"])
        .output()
        .expect("snake trace starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        output.stdout.is_empty(),
        "trace should not print before the failed extern call"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(
            "tests/interop/input.snake:2:9: runtime error: external function `rs_add` cannot be called by the interpreter; use native execution"
        ),
        "unexpected trace stderr:\n{stderr}"
    );
}

#[test]
fn link_usage_and_missing_library_errors_are_clear() {
    let missing =
        std::env::temp_dir().join(format!("snake-missing-bridge-{}.so", std::process::id()));
    let _ = fs::remove_file(&missing);

    let output = snake()
        .args(["run", "tests/interop/input.snake", "--link"])
        .arg(&missing)
        .output()
        .expect("snake run starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("does not exist or is not a file"),
        "stderr: {stderr}"
    );

    let usage = snake()
        .args(["run", "tests/interop/input.snake", "--link"])
        .output()
        .expect("snake run starts");
    assert_eq!(usage.status.code(), Some(2));
    assert!(usage.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&usage.stderr);
    assert!(
        stderr.contains("`--link` requires a library path"),
        "stderr: {stderr}"
    );

    let help = snake().arg("--help").output().expect("snake --help starts");
    let help = String::from_utf8_lossy(&help.stdout);
    assert!(
        help.contains("--link <library>"),
        "help missing --link:\n{help}"
    );
}

#[test]
fn linked_executable_exports_only_runtime_abi() {
    let dir = TempDir::new("exports");
    let bridge = build_bridge(dir.path());
    let app = dir.path().join("exports-app");
    let build = snake()
        .args(["build", "tests/interop/input.snake", "--link"])
        .arg(&bridge)
        .arg("-o")
        .arg(&app)
        .output()
        .expect("snake build starts");
    assert!(
        build.status.success(),
        "build failed: {}",
        String::from_utf8_lossy(&build.stderr)
    );

    let nm = Command::new("nm")
        .args(["-D", "--defined-only"])
        .arg(&app)
        .output()
        .expect("nm starts");
    assert!(
        nm.status.success(),
        "nm failed: {}",
        String::from_utf8_lossy(&nm.stderr)
    );
    let mut exported = BTreeSet::new();
    for line in String::from_utf8_lossy(&nm.stdout).lines() {
        if let Some(symbol) = line.split_whitespace().last() {
            exported.insert(symbol.to_string());
        }
    }
    let expected: BTreeSet<String> = [
        "snake_abort",
        "snake_alloc",
        "snake_free",
        "snake_print",
        "snake_print_bool",
        "snake_print_int",
        "snake_runtime_finish",
        "snake_str_clone",
        "snake_str_concat",
        "snake_str_eq",
    ]
    .into_iter()
    .map(str::to_string)
    .collect();
    assert_eq!(
        exported, expected,
        "linked executable dynamic exports must be exactly the runtime C ABI"
    );
}

#[test]
fn multiple_rust_cdylibs_link_without_symbol_clashes() {
    let dir = TempDir::new("multi");
    let first = build_bridge(dir.path());
    let second = build_second_bridge(dir.path());
    let run = snake()
        .args(["run", "tests/interop/two_bridges/input.snake", "--link"])
        .arg(&first)
        .arg("--link")
        .arg(&second)
        .output()
        .expect("snake run starts");
    let expected =
        fs::read_to_string(repo_root().join("tests/interop/two_bridges/expected.stdout"))
            .expect("read two-bridge expected stdout");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        expected,
        "two-bridge stdout mismatch"
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stderr),
        "",
        "two-bridge stderr mismatch"
    );
    assert_eq!(run.status.code(), Some(0), "two-bridge exit mismatch");
}
