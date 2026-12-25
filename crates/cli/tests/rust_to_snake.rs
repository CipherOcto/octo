//! Rust -> snake interop tests.
//!
//! Build two snake static libraries with `snake build --library`, write the
//! host-compatible runtime archive with `snake runtime --host`, and link a
//! Rust `std` host against both libraries plus the single runtime archive.
//! Both libraries define the same internal `helper` function and the same
//! `Str` drop/clone helpers; linking succeeds only because library-mode IR
//! marks snake-internal symbols `internal`. The host frees every returned
//! `Str` through `snake_free` and calls `snake_runtime_finish`, so the runtime
//! leak counter also exercises the ownership contract across the boundary.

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
            "snake-rust-to-snake-{label}-{}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp dir");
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

fn assert_silent_success(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "{what} wrote stdout");
    assert!(
        output.stderr.is_empty(),
        "{what} wrote stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn rust_std_host_links_two_snake_libraries_without_symbol_clashes() {
    let dir = TempDir::new("host");
    let root = repo_root();
    let a_source = root.join("tests/rust_to_snake/a.snake");
    let b_source = root.join("tests/rust_to_snake/b.snake");
    let host_source = root.join("tests/rust_to_snake/host.rs");

    // Default library output is `lib<stem>.a` in the current directory.
    let build_a = snake()
        .current_dir(dir.path())
        .arg("build")
        .arg(&a_source)
        .arg("--library")
        .output()
        .expect("snake build --library starts");
    assert_silent_success(&build_a, "library build a");
    let lib_a = dir.path().join("liba.a");
    assert!(lib_a.is_file(), "default library output liba.a missing");

    let build_b = snake()
        .current_dir(dir.path())
        .arg("build")
        .arg(&b_source)
        .arg("--library")
        .arg("-o")
        .arg("libb.a")
        .output()
        .expect("snake build --library starts");
    assert_silent_success(&build_b, "library build b");
    let lib_b = dir.path().join("libb.a");
    assert!(lib_b.is_file(), "explicit library output libb.a missing");

    // Library archives contain only the snake object (deterministic name).
    let archive_list = Command::new("ar")
        .arg("t")
        .arg(&lib_a)
        .output()
        .expect("ar t starts");
    assert!(archive_list.status.success(), "ar t failed");
    assert_eq!(String::from_utf8_lossy(&archive_list.stdout), "snake.o\n");

    let runtime = dir.path().join("libsnake_runtime_host.a");
    let runtime_build = snake()
        .arg("runtime")
        .arg("--host")
        .arg("-o")
        .arg(&runtime)
        .output()
        .expect("snake runtime starts");
    assert_silent_success(&runtime_build, "host runtime write");
    assert!(runtime.is_file(), "host runtime archive missing");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let expected = fs::read_to_string(root.join("tests/rust_to_snake/expected.stdout"))
        .expect("read expected stdout");

    for (label, extra) in [("unwind", None), ("abort", Some("panic=abort"))] {
        let host = dir.path().join(format!("host-{label}"));
        let mut compile = Command::new(&rustc);
        compile
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source);
        if let Some(panic) = extra {
            compile.args(["-C", panic]);
        }
        compile
            .arg("-L")
            .arg(format!("native={}", dir.path().display()))
            .args([
                "-l",
                "static=a",
                "-l",
                "static=b",
                "-l",
                "static=snake_runtime_host",
                "-o",
            ])
            .arg(&host);
        let output = compile.output().expect("rustc starts");
        assert!(
            output.status.success(),
            "failed to link Rust host ({label}):\n{}",
            String::from_utf8_lossy(&output.stderr)
        );

        let run = Command::new(&host)
            .current_dir(dir.path())
            .output()
            .expect("host starts");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            expected,
            "host stdout mismatch ({label})"
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stderr),
            "",
            "host stderr mismatch ({label})"
        );
        assert_eq!(run.status.code(), Some(0), "host exit mismatch ({label})");
    }
}

#[test]
fn library_ir_snapshot_and_usage_errors() {
    let root = repo_root();

    let snapshot = snake()
        .args([
            "emit",
            "tests/rust_to_snake/a.snake",
            "--emit=ll",
            "--library",
        ])
        .output()
        .expect("snake emit starts");
    assert_eq!(
        snapshot.status.code(),
        Some(0),
        "library emit failed: {}",
        String::from_utf8_lossy(&snapshot.stderr)
    );
    assert!(snapshot.stderr.is_empty(), "library emit wrote stderr");
    let expected = fs::read_to_string(root.join("tests/rust_to_snake/expected.ll"))
        .expect("read library IR snapshot");
    assert_eq!(
        String::from_utf8_lossy(&snapshot.stdout),
        expected,
        "library IR snapshot mismatch"
    );

    let conflict = snake()
        .args([
            "build",
            "tests/rust_to_snake/a.snake",
            "--library",
            "--link",
            "unused.so",
        ])
        .output()
        .expect("snake build starts");
    assert_eq!(conflict.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&conflict.stderr)
            .contains("`--library` cannot be combined with `--link`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&conflict.stderr)
    );
    assert!(conflict.stdout.is_empty());

    let missing_host = snake()
        .args(["runtime"])
        .output()
        .expect("snake runtime starts");
    assert_eq!(missing_host.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing_host.stderr).contains("`runtime` requires `--host`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&missing_host.stderr)
    );

    let missing_output = snake()
        .args(["runtime", "--host"])
        .output()
        .expect("snake runtime starts");
    assert_eq!(missing_output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing_output.stderr).contains("-o <path>"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&missing_output.stderr)
    );
}
