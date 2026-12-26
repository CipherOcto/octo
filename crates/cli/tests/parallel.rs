//! Structured data-parallel map CLI tests (D115): native concurrency with
//! serialized print lines, optimized-profile execution, and deterministic
//! sequential wasm32 execution with zero host imports.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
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
            "snake-parallel-{label}-{}-{counter}",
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

#[test]
fn native_parallel_map_orders_results_and_serializes_prints() {
    let dir = TempDir::new("native");
    let source = dir.path().join("parallel.snake");
    fs::write(
        &source,
        "def emit(i: Int) -> Int:\n    print(i)\n    return i + 100\n\ndef main():\n    xs: List[Int] = parallel_map(emit, 32)\n    total = 0\n    for x in xs:\n        total += x\n    print(total)\n",
    )
    .expect("write parallel program");
    let cache = dir.path().join("cache");
    for args in [vec!["run"], vec!["run", "--opt", "2", "--cpu", "x86-64-v3"]] {
        let output = snake()
            .env("SNAKE_CACHE_DIR", &cache)
            .arg(&args[0])
            .arg(&source)
            .args(&args[1..])
            .output()
            .expect("snake run starts");
        assert!(
            output.status.success(),
            "parallel run {args:?} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.stderr.is_empty(),
            "parallel run {args:?} wrote stderr:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(
            lines.len(),
            33,
            "expected 32 worker lines + total:\n{stdout}"
        );
        assert_eq!(lines[32], "3696", "final total mismatch:\n{stdout}");
        let mut printed: Vec<i64> = lines[..32]
            .iter()
            .map(|line| line.parse().expect("worker line is an integer"))
            .collect();
        printed.sort_unstable();
        assert_eq!(
            printed,
            (0..32).collect::<Vec<i64>>(),
            "worker lines must each be intact:\n{stdout}"
        );
    }
}

#[test]
fn native_parallel_map_context_orders_results_and_serializes_prints() {
    let dir = TempDir::new("native-ctx");
    let source = dir.path().join("parallel_ctx.snake");
    fs::write(
        &source,
        "def scale(i: Int, factor: Int) -> Int:\n    print(i)\n    return i * factor\n\ndef main():\n    xs: List[Int] = parallel_map(scale, 16, 3)\n    total = 0\n    for x in xs:\n        total += x\n    print(total)\n",
    )
    .expect("write parallel context program");
    let cache = dir.path().join("cache");
    for args in [vec!["run"], vec!["run", "--opt", "2", "--cpu", "x86-64-v3"]] {
        let output = snake()
            .env("SNAKE_CACHE_DIR", &cache)
            .arg(&args[0])
            .arg(&source)
            .args(&args[1..])
            .output()
            .expect("snake run starts");
        assert!(
            output.status.success(),
            "parallel context run {args:?} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            output.stderr.is_empty(),
            "parallel context run {args:?} wrote stderr:\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(
            lines.len(),
            17,
            "expected 16 worker lines + total:\n{stdout}"
        );
        assert_eq!(lines[16], "360", "final total mismatch:\n{stdout}");
        let mut printed: Vec<i64> = lines[..16]
            .iter()
            .map(|line| line.parse().expect("worker line is an integer"))
            .collect();
        printed.sort_unstable();
        assert_eq!(
            printed,
            (0..16).collect::<Vec<i64>>(),
            "worker lines must each be intact:\n{stdout}"
        );
    }
}

#[test]
fn wasm_parallel_map_runs_sequentially_in_node() {
    let node = Command::new("node").arg("--version").output();
    if !matches!(node, Ok(output) if output.status.success()) {
        eprintln!("skipping node wasm parallel_map check: `node` is not installed");
        return;
    }
    let dir = TempDir::new("wasm");
    let source = dir.path().join("parallel_lib.snake");
    fs::write(
        &source,
        "def bump(i: Int) -> Int:\n    return i + 1\n\ndef scale(i: Int, factor: Int) -> Int:\n    return i + factor\n\nexport \"C\" def sum_bump(n: Int) -> Int:\n    xs: List[Int] = parallel_map(bump, n)\n    total = 0\n    for x in xs:\n        total += x\n    return total\n\nexport \"C\" def sum_scaled(n: Int, factor: Int) -> Int:\n    xs: List[Int] = parallel_map(scale, n, factor)\n    total = 0\n    for x in xs:\n        total += x\n    return total\n",
    )
    .expect("write wasm parallel library");
    let host = dir.path().join("host.mjs");
    fs::write(
        &host,
        "import fs from \"node:fs\";\nconst mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));\nconst imports = WebAssembly.Module.imports(mod);\nconst inst = new WebAssembly.Instance(mod, {});\nconsole.log(`imports=${imports.length}`);\nconsole.log(`sum=${Number(inst.exports.sum_bump(5n))}`);\nconsole.log(`sum_ctx=${Number(inst.exports.sum_scaled(4n, 10n))}`);\n",
    )
    .expect("write node host script");
    for (label, extra) in [
        ("default", Vec::<&str>::new()),
        ("simd128", vec!["--cpu", "wasm-simd128"]),
    ] {
        let out = dir.path().join(format!("parallel-{label}.wasm"));
        let build = snake()
            .args(["build", "--library", "--target", "wasm32-unknown-unknown"])
            .arg(&source)
            .args(&extra)
            .arg("-o")
            .arg(&out)
            .output()
            .expect("snake wasm build starts");
        assert!(
            build.status.success() && build.stderr.is_empty(),
            "wasm parallel build {label} failed:\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new("node")
            .arg(&host)
            .arg(&out)
            .output()
            .expect("node host starts");
        assert!(
            run.status.success(),
            "node wasm parallel host {label} failed:\n{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            "imports=0\nsum=15\nsum_ctx=46\n",
            "wasm parallel output mismatch for {label}"
        );
        assert!(
            run.stderr.is_empty(),
            "node host wrote stderr for {label}:\n{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}
