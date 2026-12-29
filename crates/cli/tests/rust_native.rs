//! Native Rust ABI interop tests (D026/D027).
//!
//! - octo -> Rust: `extern "Rust":` declarations call ordinary
//!   `#[unsafe(no_mangle)] pub fn` Rust functions in a `cdylib` using the
//!   Rust calling convention and plain Rust types (`i64`, `bool`, `&str`).
//! - Rust -> octo: `export "Rust"` functions are emitted as a native Rust
//!   crate by `octo build --rust-crate`, consumed directly as a Cargo path
//!   dependency (`octo_library::native_add(...)`).
//! - IR snapshots show the Rust ABI signatures and no `%T.CStr` C shim type.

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
            "octo-rust-native-{label}-{}-{counter}",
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

fn build_native_bridge(dir: &Path) -> PathBuf {
    let root = repo_root();
    let source = root.join("tests/rust_native/bridge.rs");
    let output = dir.join("libnative_bridge.so");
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
        .arg(&output)
        .arg(&source)
        .output()
        .expect("rustc starts");
    assert!(
        build.status.success(),
        "failed to build native Rust bridge:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(output.is_file(), "rustc did not produce the cdylib");
    output
}

#[test]
fn octo_calls_native_rust_cdylib() {
    let dir = TempDir::new("cdylib");
    let bridge = build_native_bridge(dir.path());
    let expected = fs::read_to_string(repo_root().join("tests/rust_native/extern_expected.stdout"))
        .expect("read expected stdout");

    let run = octo()
        .args(["run", "tests/rust_native/extern_input.octo", "--link"])
        .arg(&bridge)
        .output()
        .expect("octo run starts");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        expected,
        "native cdylib stdout mismatch"
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stderr),
        "",
        "native cdylib stderr mismatch"
    );
    assert_eq!(run.status.code(), Some(0));

    let exe = dir.path().join("native-app");
    let build = octo()
        .args(["build", "tests/rust_native/extern_input.octo", "--link"])
        .arg(&bridge)
        .arg("-o")
        .arg(&exe)
        .output()
        .expect("octo build starts");
    assert_silent_success(&build, "native build");
    let run_exe = Command::new(&exe)
        .current_dir(dir.path())
        .output()
        .expect("native app starts");
    assert_eq!(String::from_utf8_lossy(&run_exe.stdout), expected);
    assert_eq!(String::from_utf8_lossy(&run_exe.stderr), "");
    assert_eq!(run_exe.status.code(), Some(0));

    let trace = octo()
        .args(["trace", "tests/rust_native/extern_input.octo"])
        .output()
        .expect("octo trace starts");
    assert_eq!(trace.status.code(), Some(1));
    assert!(trace.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&trace.stderr);
    assert!(
        stderr.contains(
            "tests/rust_native/extern_input.octo:2:9: runtime error: external function `native_add` cannot be called by the interpreter; use native execution"
        ),
        "unexpected trace stderr:\n{stderr}"
    );
}

#[test]
fn generated_rust_crate_links_two_octo_libraries() {
    let dir = TempDir::new("crate");
    let crate_a = dir.path().join("crate_a");
    let crate_b = dir.path().join("crate_b");

    let build_a = octo()
        .args(["build", "tests/rust_native/library.octo", "--rust-crate"])
        .arg(&crate_a)
        .output()
        .expect("octo build --rust-crate starts");
    assert_silent_success(&build_a, "crate a generation");
    let build_b = octo()
        .args(["build", "tests/rust_native/library_b.octo", "--rust-crate"])
        .arg(&crate_b)
        .output()
        .expect("octo build --rust-crate starts");
    assert_silent_success(&build_b, "crate b generation");

    for (crate_dir, package, archive) in [
        (&crate_a, "octo_library", "libocto_library.a"),
        (&crate_b, "octo_library_b", "libocto_library_b.a"),
    ] {
        for relative in [
            "Cargo.toml",
            "build.rs",
            "src/lib.rs",
            "lib/libocto_runtime_host.a",
        ] {
            assert!(
                crate_dir.join(relative).is_file(),
                "missing generated file `{relative}`"
            );
        }
        let archive_path = crate_dir.join("lib").join(archive);
        assert!(archive_path.is_file(), "missing octo archive {archive}");
        let archive_list = Command::new("ar")
            .arg("t")
            .arg(&archive_path)
            .output()
            .expect("ar t starts");
        assert!(archive_list.status.success());
        assert_eq!(String::from_utf8_lossy(&archive_list.stdout), "octo.o\n");
        let manifest = fs::read_to_string(crate_dir.join("Cargo.toml")).unwrap();
        assert!(manifest.contains(&format!("name = \"{package}\"")));
        let lib_rs = fs::read_to_string(crate_dir.join("src/lib.rs")).unwrap();
        assert!(lib_rs.contains("unsafe extern \"Rust\""));
        assert!(lib_rs.contains("OCTO_NATIVE_ABI"));
        assert!(!lib_rs.contains("extern \"C\""));
        assert!(!lib_rs.contains("repr(C)"));
    }
    let lib_rs = fs::read_to_string(crate_a.join("src/lib.rs")).unwrap();
    assert!(lib_rs.contains("pub fn native_add(arg0: i64, arg1: i64) -> i64"));
    assert!(lib_rs.contains("pub fn native_not(arg0: bool) -> bool"));
    assert!(lib_rs.contains("pub fn native_len(arg0: &str) -> i64"));
    assert!(lib_rs.contains("pub fn native_noop()"));

    let host_dir = dir.path().join("host");
    fs::create_dir_all(host_dir.join("src")).expect("create host src");
    let host_manifest = format!(
        "[package]\nname = \"native-host\"\nversion = \"0.0.1\"\nedition = \"2024\"\nrust-version = \"1.96\"\n\n[dependencies]\nocto_library = {{ path = \"{}\" }}\nocto_library_b = {{ path = \"{}\" }}\n\n[workspace]\n",
        crate_a.display(),
        crate_b.display()
    );
    fs::write(host_dir.join("Cargo.toml"), host_manifest).unwrap();
    fs::write(
        host_dir.join("src/main.rs"),
        "fn main() {\n    assert_eq!(octo_library::native_add(20, 22), 62);\n    assert!(octo_library::native_not(false));\n    assert_eq!(octo_library::native_len(\"native rust\"), 11);\n    octo_library::native_noop();\n    assert_eq!(octo_library_b::second_add(5, 7), 112);\n    println!(\"native-rust-ok\");\n}\n",
    )
    .unwrap();

    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let run = Command::new(&cargo)
        .args(["run", "--quiet", "--offline", "--manifest-path"])
        .arg(host_dir.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(dir.path().join("target"))
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("cargo starts");
    assert!(
        run.status.success(),
        "native Cargo host failed:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "native-rust-ok\n",
        "native Cargo host stdout mismatch"
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stderr),
        "",
        "native Cargo host stderr mismatch"
    );
}

#[test]
fn native_ir_snapshots_and_usage_errors() {
    let root = repo_root();

    let library_ir = octo()
        .args([
            "emit",
            "tests/rust_native/library.octo",
            "--emit=ll",
            "--library",
        ])
        .output()
        .expect("octo emit starts");
    assert_eq!(library_ir.status.code(), Some(0));
    let expected = fs::read_to_string(root.join("tests/rust_native/expected.ll")).unwrap();
    let library_ir_text = String::from_utf8_lossy(&library_ir.stdout);
    assert_eq!(library_ir_text, expected, "native library IR mismatch");
    assert!(
        !library_ir_text.contains("%T.CStr"),
        "native Rust ABI library IR must not define %T.CStr"
    );

    let extern_ir = octo()
        .args(["emit", "tests/rust_native/extern_input.octo", "--emit=ll"])
        .output()
        .expect("octo emit starts");
    assert_eq!(extern_ir.status.code(), Some(0));
    let expected = fs::read_to_string(root.join("tests/rust_native/extern_expected.ll")).unwrap();
    let extern_ir_text = String::from_utf8_lossy(&extern_ir.stdout);
    assert_eq!(extern_ir_text, expected, "native extern IR mismatch");
    assert!(!extern_ir_text.contains("%T.CStr"));
    assert!(extern_ir_text.contains("declare i64 @native_len(ptr, i64)"));

    let dir = TempDir::new("usage");
    let crate_dir = dir.path().join("crate");
    let with_output = octo()
        .args(["build", "tests/rust_native/library.octo", "--rust-crate"])
        .arg(&crate_dir)
        .args(["-o", "unused.a"])
        .output()
        .expect("octo build starts");
    assert_eq!(with_output.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&with_output.stderr).contains("do not combine with `-o`"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&with_output.stderr)
    );

    let with_link = octo()
        .args(["build", "tests/rust_native/library.octo", "--rust-crate"])
        .arg(&crate_dir)
        .args(["--link", "unused.so"])
        .output()
        .expect("octo build starts");
    assert_eq!(with_link.status.code(), Some(2));

    let missing_value = octo()
        .args(["build", "tests/rust_native/library.octo", "--rust-crate"])
        .output()
        .expect("octo build starts");
    assert_eq!(missing_value.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&missing_value.stderr).contains("`--rust-crate` requires"));

    let no_rust_exports = octo()
        .args(["build", "tests/rust_to_octo/a.octo", "--rust-crate"])
        .arg(&crate_dir)
        .output()
        .expect("octo build starts");
    assert_eq!(no_rust_exports.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&no_rust_exports.stderr)
            .contains("no `export \"Rust\"` functions found"),
        "unexpected stderr: {}",
        String::from_utf8_lossy(&no_rust_exports.stderr)
    );
    assert!(
        !crate_dir.exists(),
        "failed generation must not create crate dir"
    );
}

#[test]
fn owned_rust_crate_matches_llvm_output() {
    let dir = TempDir::new("owned-crate");
    let owned_crate = dir.path().join("owned_crate");
    let llvm_crate = dir.path().join("llvm_crate");

    let build_owned = octo()
        .env("OCTO_BACKEND", "owned")
        .args(["build", "tests/rust_native/library.octo", "--rust-crate"])
        .arg(&owned_crate)
        .output()
        .expect("octo build --rust-crate starts");
    assert_silent_success(&build_owned, "owned crate generation");

    let build_llvm = octo()
        .args(["build", "tests/rust_native/library.octo", "--rust-crate"])
        .arg(&llvm_crate)
        .output()
        .expect("octo build --rust-crate starts");
    assert_silent_success(&build_llvm, "llvm crate generation");

    for relative in ["Cargo.toml", "build.rs", "src/lib.rs"] {
        assert_eq!(
            fs::read(owned_crate.join(relative)).unwrap(),
            fs::read(llvm_crate.join(relative)).unwrap(),
            "generated crate file `{relative}` differs between backends"
        );
    }
    for crate_dir in [&owned_crate, &llvm_crate] {
        let archive_path = crate_dir.join("lib/libocto_library.a");
        assert!(archive_path.is_file(), "missing archive in generated crate");
        let archive_list = Command::new("ar")
            .arg("t")
            .arg(&archive_path)
            .output()
            .expect("ar t starts");
        assert!(archive_list.status.success());
        assert_eq!(String::from_utf8_lossy(&archive_list.stdout), "octo.o\n");
        assert!(
            crate_dir.join("lib/libocto_runtime_host.a").is_file(),
            "missing host runtime archive"
        );
    }

    let host_source = "fn main() {\n    assert_eq!(octo_library::native_add(20, 22), 62);\n    assert!(octo_library::native_not(false));\n    assert_eq!(octo_library::native_len(\"native rust\"), 11);\n    assert_eq!(octo_library::native_len(\"\"), 0);\n    octo_library::native_noop();\n    println!(\"native-rust-ok\");\n}\n";
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let mut outputs = Vec::new();
    for (label, crate_dir) in [("owned", &owned_crate), ("llvm", &llvm_crate)] {
        let host_dir = dir.path().join(format!("host-{label}"));
        fs::create_dir_all(host_dir.join("src")).expect("create host src");
        let host_manifest = format!(
            "[package]\nname = \"native-host-{label}\"\nversion = \"0.0.1\"\nedition = \"2024\"\nrust-version = \"1.96\"\n\n[dependencies]\nocto_library = {{ path = \"{}\" }}\n\n[workspace]\n",
            crate_dir.display()
        );
        fs::write(host_dir.join("Cargo.toml"), host_manifest).unwrap();
        fs::write(host_dir.join("src/main.rs"), host_source).unwrap();
        let run = Command::new(&cargo)
            .args(["run", "--quiet", "--offline", "--manifest-path"])
            .arg(host_dir.join("Cargo.toml"))
            .arg("--target-dir")
            .arg(dir.path().join(format!("target-{label}")))
            .env("CARGO_NET_OFFLINE", "true")
            .output()
            .expect("cargo starts");
        assert!(
            run.status.success(),
            "{label} native Cargo host failed:\n{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&run.stderr), "");
        outputs.push(run.stdout);
    }
    assert_eq!(outputs[0], b"native-rust-ok\n");
    assert_eq!(outputs[1], outputs[0]);
}
