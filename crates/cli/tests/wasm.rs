//! Freestanding wasm32 exporter tests (D029).
//!
//! - `octo build <file> --library --target wasm32-unknown-unknown` produces a
//!   zero-import WebAssembly module exporting `export "C"` functions, memory,
//!   and the `octo_alloc`/`octo_free`/`octo_runtime_finish` helpers.
//! - `tests/wasm/host.mjs` (Node) instantiates the module with no imports and
//!   checks scalar/Str C-ABI calls, memory growth, leak checking, and trap
//!   behavior. The node-dependent assertions are skipped only when `node` is
//!   not installed on the host.
//! - `octo emit --emit=ll --library --target wasm32-unknown-unknown` matches
//!   the exact IR snapshot in `tests/wasm/expected.ll`.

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
    command
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "octo-wasm-{label}-{}-{counter}",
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

fn node_available() -> bool {
    Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn wasm_library_builds_and_runs_in_node() {
    let dir = TempDir::new("host");
    let root = repo_root();

    // Explicit output path.
    let wasm = dir.path().join("library.wasm");
    let build = octo()
        .args([
            "build",
            "tests/wasm/library.octo",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "-o",
        ])
        .arg(&wasm)
        .output()
        .expect("octo wasm build starts");
    assert_silent_success(&build, "wasm library build");
    assert!(wasm.is_file(), "wasm module missing");
    let bytes = fs::read(&wasm).expect("read wasm module");
    assert!(bytes.starts_with(b"\0asm"), "output is not a wasm binary");

    // Default output name is `<stem>.wasm` in the current directory.
    let default_build = octo()
        .current_dir(dir.path())
        .arg("build")
        .arg(root.join("tests/wasm/library.octo"))
        .args(["--library", "--target", "wasm32-unknown-unknown"])
        .output()
        .expect("octo wasm default build starts");
    assert_silent_success(&default_build, "wasm default build");
    let default_wasm = dir.path().join("library.wasm");
    let default_bytes = fs::read(&default_wasm).expect("read default wasm module");
    assert!(
        default_bytes.starts_with(b"\0asm") && default_bytes.len() > 8,
        "default wasm output library.wasm is not a wasm module"
    );

    // The `wasm32` alias selects the same target.
    let alias_wasm = dir.path().join("alias.wasm");
    let alias_build = octo()
        .args([
            "build",
            "tests/wasm/library.octo",
            "--library",
            "--target",
            "wasm32",
            "-o",
        ])
        .arg(&alias_wasm)
        .output()
        .expect("octo wasm alias build starts");
    assert_silent_success(&alias_build, "wasm alias build");
    assert!(alias_wasm.is_file(), "alias wasm module missing");

    if !node_available() {
        eprintln!("skipping node wasm host checks: `node` is not installed");
        return;
    }

    let run = Command::new("node")
        .arg("tests/wasm/host.mjs")
        .arg(&wasm)
        .current_dir(&root)
        .output()
        .expect("node host starts");
    let expected = fs::read_to_string(root.join("tests/wasm/expected.stdout"))
        .expect("read expected wasm stdout");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        expected,
        "node host stdout mismatch:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stderr),
        "",
        "node host stderr mismatch"
    );
    assert_eq!(run.status.code(), Some(0), "node host exit code");
}

#[test]
fn multi_module_wasm_library_builds_and_runs_in_node() {
    let dir = TempDir::new("multi");
    let root = repo_root();
    fs::create_dir_all(dir.path().join("lib")).expect("create lib dir");
    fs::write(
        dir.path().join("lib/util.octo"),
        "module util\npub def twice(x: Int) -> Int:\n    return x + x\n",
    )
    .expect("write util module");
    let source = dir.path().join("app.octo");
    fs::write(
        &source,
        "module app\nimport \"lib/util.octo\"\nexport \"C\" def answer(x: Int) -> Int:\n    return twice(x) + 1\n",
    )
    .expect("write app module");
    let wasm = dir.path().join("app.wasm");
    let build = octo()
        .arg("build")
        .arg(&source)
        .args(["--library", "--target", "wasm32-unknown-unknown", "-o"])
        .arg(&wasm)
        .output()
        .expect("octo multi-module wasm build starts");
    assert_silent_success(&build, "multi-module wasm library build");
    let bytes = fs::read(&wasm).expect("read wasm module");
    assert!(bytes.starts_with(b"\0asm"), "output is not a wasm binary");

    if !node_available() {
        eprintln!("skipping node multi-module wasm checks: `node` is not installed");
        return;
    }
    let script = dir.path().join("run.mjs");
    fs::write(
        &script,
        "import fs from 'fs';\nconst bytes = fs.readFileSync(process.argv[2]);\nconst { instance } = await WebAssembly.instantiate(bytes, {});\nconsole.log(String(instance.exports.answer(20n)));\n",
    )
    .expect("write node script");
    let run = Command::new("node")
        .arg(&script)
        .arg(&wasm)
        .current_dir(&root)
        .output()
        .expect("node multi-module wasm host starts");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "41\n",
        "node multi-module wasm stdout mismatch:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&run.stderr), "");
    assert_eq!(run.status.code(), Some(0), "node host exit code");
}

#[test]
fn wasm_ir_snapshot_and_usage_errors() {
    let root = repo_root();

    let snapshot = octo()
        .args([
            "emit",
            "tests/wasm/library.octo",
            "--emit=ll",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .output()
        .expect("octo emit starts");
    assert_eq!(
        snapshot.status.code(),
        Some(0),
        "wasm emit failed: {}",
        String::from_utf8_lossy(&snapshot.stderr)
    );
    assert!(snapshot.stderr.is_empty(), "wasm emit wrote stderr");
    let expected =
        fs::read_to_string(root.join("tests/wasm/expected.ll")).expect("read wasm IR snapshot");
    let emitted = String::from_utf8_lossy(&snapshot.stdout);
    assert_eq!(emitted, expected, "wasm IR snapshot mismatch");
    assert!(emitted.contains("target triple = \"wasm32-unknown-unknown\""));
    assert!(emitted.contains("\"wasm-export-name\"=\"wasm_add\""));
    assert!(emitted.contains("@llvm.used = appending global [556 x ptr]"));
    assert!(!emitted.contains("target triple = \"x86_64"));

    let alias = octo()
        .args([
            "emit",
            "tests/wasm/library.octo",
            "--emit=ll",
            "--library",
            "--target",
            "wasm32",
        ])
        .output()
        .expect("octo emit starts");
    assert_eq!(alias.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&alias.stdout),
        expected,
        "wasm32 alias IR differs"
    );

    // `--target wasm32-unknown-unknown` requires `--library` on build and emit.
    let build_no_lib = octo()
        .args([
            "build",
            "tests/wasm/library.octo",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .output()
        .expect("octo build starts");
    assert_eq!(build_no_lib.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&build_no_lib.stderr)
            .contains("`--target wasm32-unknown-unknown` requires `--library`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&build_no_lib.stderr)
    );
    assert!(build_no_lib.stdout.is_empty());

    let emit_no_lib = octo()
        .args([
            "emit",
            "tests/wasm/library.octo",
            "--emit=ll",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .output()
        .expect("octo emit starts");
    assert_eq!(emit_no_lib.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&emit_no_lib.stderr)
            .contains("`--target wasm32-unknown-unknown` requires `--library`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&emit_no_lib.stderr)
    );

    let unsupported = octo()
        .args([
            "build",
            "tests/wasm/library.octo",
            "--library",
            "--target",
            "wasm64-unknown-unknown",
        ])
        .output()
        .expect("octo build starts");
    assert_eq!(unsupported.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&unsupported.stderr)
            .contains("unsupported target `wasm64-unknown-unknown`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&unsupported.stderr)
    );

    let missing_value = octo()
        .args(["build", "tests/wasm/library.octo", "--library", "--target"])
        .output()
        .expect("octo build starts");
    assert_eq!(missing_value.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&missing_value.stderr).contains("`--target` requires a value"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&missing_value.stderr)
    );

    let duplicate = octo()
        .args([
            "build",
            "tests/wasm/library.octo",
            "--library",
            "--target",
            "wasm32",
            "--target",
            "wasm32-unknown-unknown",
        ])
        .output()
        .expect("octo build starts");
    assert_eq!(duplicate.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&duplicate.stderr).contains("`--target` specified more than once"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&duplicate.stderr)
    );

    let with_link = octo()
        .args([
            "build",
            "tests/wasm/library.octo",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "--link",
            "unused",
        ])
        .output()
        .expect("octo build starts");
    assert_eq!(with_link.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&with_link.stderr)
            .contains("`--library` cannot be combined with `--link`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&with_link.stderr)
    );

    let with_crate = octo()
        .args([
            "build",
            "tests/rust_native/library.octo",
            "--target",
            "wasm32-unknown-unknown",
            "--rust-crate",
            "unused-crate",
        ])
        .output()
        .expect("octo build starts");
    assert_eq!(with_crate.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&with_crate.stderr)
            .contains("`--rust-crate` cannot be combined with `--target wasm32-unknown-unknown`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&with_crate.stderr)
    );
}

#[test]
fn wasm_rejects_unsupported_features() {
    let dir = TempDir::new("reject");
    for (fixture, expected) in [
        (
            "tests/wasm/unsupported_extern.octo",
            "external declaration `host_add` is not supported with `--target wasm32-unknown-unknown`",
        ),
        (
            "tests/wasm/unsupported_rust_export.octo",
            "`export \"Rust\"` function `native_add` is not supported with `--target wasm32-unknown-unknown`",
        ),
        (
            "tests/wasm/no_exports.octo",
            "`--target wasm32-unknown-unknown` requires at least one `export \"C\"` function",
        ),
    ] {
        let output_path = dir.path().join("out.wasm");
        let build = octo()
            .args([
                "build",
                fixture,
                "--library",
                "--target",
                "wasm32-unknown-unknown",
                "-o",
            ])
            .arg(&output_path)
            .output()
            .expect("octo build starts");
        assert_eq!(
            build.status.code(),
            Some(1),
            "expected compile-stage rejection for {fixture}: {}",
            String::from_utf8_lossy(&build.stderr)
        );
        assert!(build.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&build.stderr);
        assert!(
            stderr.contains(expected),
            "unexpected stderr for {fixture}: {stderr}"
        );
        assert!(
            !output_path.exists(),
            "rejected wasm build created output for {fixture}"
        );

        let emit = octo()
            .args([
                "emit",
                fixture,
                "--emit=ll",
                "--library",
                "--target",
                "wasm32-unknown-unknown",
            ])
            .output()
            .expect("octo emit starts");
        assert_eq!(emit.status.code(), Some(1));
        assert!(emit.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&emit.stderr).contains(expected),
            "unexpected emit stderr for {fixture}: {}",
            String::from_utf8_lossy(&emit.stderr)
        );
    }
}
