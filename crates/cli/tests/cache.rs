//! Native executable cache tests (D030).
//!
//! A shell wrapper around the selected Clang (`SNAKE_CLANG` from the test
//! environment, otherwise the compiler default `clang-19`) logs every
//! invocation so the tests can observe that a warm cache hit calls clang only
//! for `--version` (the cache key's compiler identity) and skips the
//! compile/link invocation entirely.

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

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "snake-cache-{label}-{}-{counter}",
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

fn underlying_clang() -> String {
    match std::env::var("SNAKE_CLANG") {
        Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => "clang-19".to_string(),
    }
}

fn write_clang_wrapper(dir: &Path) -> PathBuf {
    let path = dir.join("clang-wrap.sh");
    let clang = underlying_clang();
    fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$SNAKE_CLANG_LOG\"\nexec {clang} \"$@\"\n"),
    )
    .expect("write clang wrapper");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod clang wrapper");
    }
    path
}

fn snake_with(cache: &Path, wrapper: &Path, log: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snake"));
    command.current_dir(repo_root());
    command.env_remove("SNAKE_RUNTIME");
    command.env_remove("SNAKE_CACHE");
    command.env("SNAKE_CACHE_DIR", cache);
    command.env("SNAKE_CLANG", wrapper);
    command.env("SNAKE_CLANG_LOG", log);
    command
}

fn log_lines(log: &Path) -> Vec<String> {
    fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

fn clear_log(log: &Path) {
    fs::write(log, "").expect("clear clang log");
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

fn has_compile_line(lines: &[String]) -> bool {
    lines.iter().any(|line| line.contains("-O0"))
}

fn cache_exe_count(cache: &Path) -> usize {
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
fn native_build_and_run_reuse_cached_executable() {
    let dir = TempDir::new("reuse");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");

    // First build: cold cache, compiles/links once.
    let out1 = dir.path().join("fib1");
    let first = snake_with(&cache, &wrapper, &log)
        .args(["build", "examples/fib.snake", "-o"])
        .arg(&out1)
        .output()
        .expect("snake build starts");
    assert_silent_success(&first, "cold build");
    assert!(out1.is_file(), "cold build output missing");
    let cold_lines = log_lines(&log);
    assert!(
        has_compile_line(&cold_lines),
        "cold build did not invoke clang compile: {cold_lines:?}"
    );
    assert_eq!(cache_exe_count(&cache), 1, "expected one cache entry");

    // Second build: warm cache, only `--version` for the cache key.
    clear_log(&log);
    let out2 = dir.path().join("fib2");
    let second = snake_with(&cache, &wrapper, &log)
        .args(["build", "examples/fib.snake", "-o"])
        .arg(&out2)
        .output()
        .expect("snake build starts");
    assert_silent_success(&second, "warm build");
    assert!(out2.is_file(), "warm build output missing");
    let warm_lines = log_lines(&log);
    assert_eq!(
        warm_lines,
        vec!["--version".to_string()],
        "warm build should only query clang --version"
    );

    // Both executables produce the same output.
    let run1 = Command::new(&out1).output().expect("run fib1");
    let run2 = Command::new(&out2).output().expect("run fib2");
    assert_eq!(run1.status.code(), Some(0));
    assert_eq!(run2.status.code(), Some(0));
    assert_eq!(run1.stdout, run2.stdout);
    assert!(!run1.stdout.is_empty(), "fib output should be non-empty");

    // Warm run: executes the cached executable directly.
    clear_log(&log);
    let run_warm = snake_with(&cache, &wrapper, &log)
        .args(["run", "examples/fib.snake"])
        .output()
        .expect("snake run starts");
    assert_eq!(run_warm.status.code(), Some(0));
    assert_eq!(run_warm.stdout, run1.stdout, "warm run stdout mismatch");
    assert_eq!(String::from_utf8_lossy(&run_warm.stderr), "");
    assert_eq!(
        log_lines(&log),
        vec!["--version".to_string()],
        "warm run should not invoke clang compile"
    );

    // Cold run in a fresh cache: compiles once, then the next run hits.
    let cache2 = dir.path().join("cache2");
    clear_log(&log);
    let cold_run = snake_with(&cache2, &wrapper, &log)
        .args(["run", "examples/fib.snake"])
        .output()
        .expect("snake run starts");
    assert_eq!(cold_run.status.code(), Some(0));
    assert_eq!(cold_run.stdout, run1.stdout);
    let cold_run_lines = log_lines(&log);
    assert!(
        has_compile_line(&cold_run_lines),
        "cold run did not compile: {cold_run_lines:?}"
    );
    clear_log(&log);
    let hit_run = snake_with(&cache2, &wrapper, &log)
        .args(["run", "examples/fib.snake"])
        .output()
        .expect("snake run starts");
    assert_eq!(hit_run.status.code(), Some(0));
    assert_eq!(hit_run.stdout, run1.stdout);
    assert_eq!(
        log_lines(&log),
        vec!["--version".to_string()],
        "second cold-dir run should be a cache hit"
    );
}

#[test]
fn cache_disabled_env_forces_recompile() {
    let dir = TempDir::new("disabled");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");

    for index in 0..2 {
        clear_log(&log);
        let output_path = dir.path().join(format!("out{index}"));
        let build = snake_with(&cache, &wrapper, &log)
            .env("SNAKE_CACHE", "0")
            .args(["build", "examples/fib.snake", "-o"])
            .arg(&output_path)
            .output()
            .expect("snake build starts");
        assert_silent_success(&build, "cache-disabled build");
        let lines = log_lines(&log);
        assert!(
            has_compile_line(&lines),
            "SNAKE_CACHE=0 build {index} skipped clang compile: {lines:?}"
        );
    }
    assert_eq!(
        cache_exe_count(&cache),
        0,
        "SNAKE_CACHE=0 should not populate the cache"
    );
}

#[test]
fn cache_key_changes_with_source() {
    let dir = TempDir::new("source");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");
    let source = dir.path().join("program.snake");

    fs::write(&source, "def main():\n    print(1)\n").expect("write source");
    let first = snake_with(&cache, &wrapper, &log)
        .args(["run"])
        .arg(&source)
        .output()
        .expect("snake run starts");
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&first.stdout), "1\n");

    fs::write(&source, "def main():\n    print(2)\n").expect("rewrite source");
    let second = snake_with(&cache, &wrapper, &log)
        .args(["run"])
        .arg(&source)
        .output()
        .expect("snake run starts");
    assert_eq!(second.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&second.stdout),
        "2\n",
        "source change must not reuse the old cached executable"
    );
    assert_eq!(
        cache_exe_count(&cache),
        2,
        "changed IR should add a second cache entry"
    );
    let leftovers: Vec<String> = fs::read_dir(&cache)
        .expect("read cache dir")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".tmp-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "temporary cache files left behind: {leftovers:?}"
    );
}

#[test]
fn empty_cache_dir_env_is_an_error() {
    let dir = TempDir::new("emptyenv");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");
    let output_path = dir.path().join("out");

    let build = snake_with(Path::new("unused"), &wrapper, &log)
        .env("SNAKE_CACHE_DIR", "")
        .args(["build", "examples/fib.snake", "-o"])
        .arg(&output_path)
        .output()
        .expect("snake build starts");
    assert_eq!(build.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&build.stderr);
    assert!(
        stderr.contains("SNAKE_CACHE_DIR is set but empty"),
        "unexpected stderr: {stderr}"
    );
    assert!(build.stdout.is_empty());
    assert!(!output_path.exists(), "failed build created output");
}

#[test]
fn linked_builds_bypass_the_cache() {
    let dir = TempDir::new("linked");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");

    // Build a tiny shared library to pass to `--link`.
    let lib_src = dir.path().join("lib.c");
    let lib = dir.path().join("libdummy.so");
    fs::write(&lib_src, "int snake_dummy_symbol(void) { return 1; }\n").expect("write lib source");
    let compile = Command::new(underlying_clang())
        .args(["-shared", "-fPIC"])
        .arg(&lib_src)
        .arg("-o")
        .arg(&lib)
        .output()
        .expect("clang starts");
    assert!(
        compile.status.success(),
        "failed to build dummy shared library:\n{}",
        String::from_utf8_lossy(&compile.stderr)
    );

    for index in 0..2 {
        clear_log(&log);
        let output_path = dir.path().join(format!("linked{index}"));
        let build = snake_with(&cache, &wrapper, &log)
            .args(["build", "examples/hello.snake", "--link"])
            .arg(&lib)
            .arg("-o")
            .arg(&output_path)
            .output()
            .expect("snake build starts");
        assert_silent_success(&build, "linked build");
        let lines = log_lines(&log);
        assert!(
            has_compile_line(&lines),
            "linked build {index} should bypass the cache: {lines:?}"
        );
    }
    assert_eq!(
        cache_exe_count(&cache),
        0,
        "linked builds should not populate the executable cache"
    );
}
