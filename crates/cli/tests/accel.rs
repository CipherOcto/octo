//! Acceleration substrate CLI tests (D112): `--opt`/`--cpu` profiles are
//! opt-in, validated per target, keep the default dev flags unchanged, and
//! participate in the native executable cache key.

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
            "snake-accel-{label}-{}-{counter}",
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

fn assert_success_stdout(output: &Output, what: &str, expected_stdout: &str) {
    assert!(
        output.status.success(),
        "{what} failed:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected_stdout);
    assert!(
        output.stderr.is_empty(),
        "{what} wrote stderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn help_advertises_opt_and_cpu_profiles() {
    let output = snake().arg("--help").output().expect("help starts");
    assert_eq!(output.status.code(), Some(0));
    let help = String::from_utf8_lossy(&output.stdout);
    for expected in [
        "--opt <level>",
        "--cpu <profile>",
        "x86-64-v2",
        "[--opt <level>]",
        "[--cpu <profile>]",
    ] {
        assert!(
            help.contains(expected),
            "help missing `{expected}`:\n{help}"
        );
    }
    assert!(
        !help.contains("--trace"),
        "help advertises unimplemented --trace"
    );
}

#[test]
fn opt_and_cpu_profiles_run_and_build() {
    let dir = TempDir::new("profiles");
    for opt in ["0", "1", "2", "3", "s", "z"] {
        let run = snake()
            .args(["run", "examples/hello.snake", "--opt", opt])
            .output()
            .expect("snake run starts");
        assert_success_stdout(&run, &format!("run --opt {opt}"), "hello\n");
    }
    let native = snake()
        .args([
            "run",
            "examples/hello.snake",
            "--opt",
            "2",
            "--cpu",
            "native",
        ])
        .output()
        .expect("snake run starts");
    assert_success_stdout(&native, "run --opt 2 --cpu native", "hello\n");

    let out = dir.path().join("hello-v3");
    let build = snake()
        .args([
            "build",
            "examples/hello.snake",
            "--opt",
            "3",
            "--cpu",
            "x86-64-v3",
            "-o",
        ])
        .arg(&out)
        .output()
        .expect("snake build starts");
    assert!(
        build.status.success() && build.stderr.is_empty(),
        "build --opt 3 --cpu x86-64-v3 failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(out.is_file(), "optimized build output missing");
}

#[test]
fn wasm_simd_profile_builds() {
    let dir = TempDir::new("wasm-simd");
    let out = dir.path().join("library.wasm");
    let build = snake()
        .args([
            "build",
            "tests/wasm/library.snake",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "--opt",
            "2",
            "--cpu",
            "wasm-simd128",
            "-o",
        ])
        .arg(&out)
        .output()
        .expect("snake wasm build starts");
    assert!(
        build.status.success() && build.stderr.is_empty(),
        "wasm simd build failed:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let bytes = fs::read(&out).expect("read wasm module");
    assert!(bytes.starts_with(b"\0asm"), "output is not a wasm binary");

    let node = Command::new("node").arg("--version").output();
    if node.is_ok_and(|output| output.status.success()) {
        let run = Command::new("node")
            .arg("tests/wasm/host.mjs")
            .arg(&out)
            .current_dir(repo_root())
            .output()
            .expect("node wasm host starts");
        let expected = fs::read_to_string(repo_root().join("tests/wasm/expected.stdout"))
            .expect("read expected wasm stdout");
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            expected,
            "optimized wasm host failed:\n{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&run.stderr), "");
    }
}

#[test]
fn profile_errors_are_usage_errors() {
    let cases: &[(&[&str], &str)] = &[
        (
            &["build", "examples/hello.snake", "--opt"],
            "`--opt` requires a level",
        ),
        (
            &["build", "examples/hello.snake", "--opt", "fast"],
            "unknown --opt level `fast`",
        ),
        (
            &["run", "examples/hello.snake", "--cpu", "bogus"],
            "unknown --cpu profile `bogus`",
        ),
        (
            &["build", "examples/hello.snake", "--opt", "1", "--opt", "2"],
            "`--opt` specified more than once",
        ),
        (
            &[
                "run",
                "examples/hello.snake",
                "--cpu",
                "native",
                "--cpu",
                "generic",
            ],
            "`--cpu` specified more than once",
        ),
        (
            &["run", "examples/hello.snake", "--cpu", "wasm-simd128"],
            "`wasm-simd128` requires `--target wasm32-unknown-unknown`",
        ),
        (
            &[
                "build",
                "tests/wasm/library.snake",
                "--library",
                "--target",
                "wasm32-unknown-unknown",
                "--cpu",
                "native",
            ],
            "wasm32 builds accept",
        ),
    ];
    for (args, expected) in cases {
        let output = snake().args(*args).output().expect("snake starts");
        assert_eq!(
            output.status.code(),
            Some(2),
            "args {args:?} stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(expected),
            "args {args:?} expected `{expected}` in stderr:\n{stderr}"
        );
        assert!(output.stdout.is_empty(), "args {args:?} wrote stdout");
    }
}

fn exe_cache_count(cache: &Path) -> usize {
    fs::read_dir(cache)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_name().to_string_lossy().starts_with("exe-"))
                .count()
        })
        .unwrap_or(0)
}

#[test]
fn cache_keys_include_opt_profile() {
    let dir = TempDir::new("cache");
    let cache = dir.path().join("cache");
    for (index, opt) in ["0", "2"].iter().enumerate() {
        let out = dir.path().join(format!("hello-{index}"));
        let build = snake()
            .env("SNAKE_CACHE_DIR", &cache)
            .args(["build", "examples/hello.snake", "--opt", opt, "-o"])
            .arg(&out)
            .output()
            .expect("snake build starts");
        assert!(
            build.status.success() && build.stderr.is_empty(),
            "build --opt {opt} failed:\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        assert!(out.is_file());
    }
    assert_eq!(
        exe_cache_count(&cache),
        2,
        "different --opt profiles must not share a cache entry"
    );
}

#[test]
fn vector_program_runs_default_and_opt_in_profiles() {
    let dir = TempDir::new("vectors");
    let native_src = dir.path().join("vector.snake");
    fs::write(
        &native_src,
        "def main():\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    b: Vector[Int, 4] = Vector.splat(2)\n    m: Vector[Bool, 4] = a < b\n    print((a + b).reduce_add())\n    print(m.select(a, b).reduce_add())\n",
    )
    .expect("write vector program");
    for args in [vec!["run"], vec!["run", "--opt", "2", "--cpu", "x86-64-v3"]] {
        let output = snake()
            .arg(&args[0])
            .arg(&native_src)
            .args(&args[1..])
            .output()
            .expect("snake run starts");
        assert_success_stdout(&output, &format!("vector run {args:?}"), "18\n7\n");
    }

    let wasm_src = dir.path().join("vector_lib.snake");
    fs::write(
        &wasm_src,
        "export \"C\" def vector_sum() -> Int:\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    b: Vector[Int, 4] = Vector.splat(3)\n    m: Vector[Bool, 4] = a < b\n    a[0] = 10\n    a[1] += 4\n    m[1] = False\n    lo: Vector[Int, 4] = a.min(b)\n    hi: Vector[Int, 4] = a.max(b)\n    flipped: Vector[Int, 4] = lo.reverse().max(hi.reverse())\n    return m.select(a, b).reduce_add() + flipped.reduce_min()\n",
    )
    .expect("write vector wasm library");
    for (label, extra) in [
        ("default", Vec::<&str>::new()),
        ("simd128", vec!["--cpu", "wasm-simd128"]),
    ] {
        let out = dir.path().join(format!("vector-{label}.wasm"));
        let build = snake()
            .args(["build", "--library", "--target", "wasm32-unknown-unknown"])
            .arg(&wasm_src)
            .args(&extra)
            .arg("-o")
            .arg(&out)
            .output()
            .expect("snake wasm build starts");
        assert!(
            build.status.success() && build.stderr.is_empty(),
            "wasm vector build {label} failed:\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let bytes = fs::read(&out).expect("read wasm module");
        assert!(bytes.starts_with(b"\0asm"), "output is not a wasm binary");
    }
}
