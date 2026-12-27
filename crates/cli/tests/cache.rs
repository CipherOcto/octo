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

fn underlying_ar() -> String {
    match std::env::var("AR") {
        Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => "ar".to_string(),
    }
}

fn write_ar_wrapper(dir: &Path) -> PathBuf {
    let path = dir.join("ar-wrap.sh");
    let ar = underlying_ar();
    fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$SNAKE_AR_LOG\"\nexec {ar} \"$@\"\n"),
    )
    .expect("write ar wrapper");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod ar wrapper");
    }
    path
}

fn snake_with_tools(
    cache: &Path,
    wrapper: &Path,
    ar_wrapper: &Path,
    clang_log: &Path,
    ar_log: &Path,
) -> Command {
    let mut command = snake_with(cache, wrapper, clang_log);
    command.env("AR", ar_wrapper);
    command.env("SNAKE_AR_LOG", ar_log);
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
    cache_count(cache, "exe-")
}

fn cache_count(cache: &Path, prefix: &str) -> usize {
    fs::read_dir(cache)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
                .count()
        })
        .unwrap_or(0)
}

fn has_flag(lines: &[String], flag: &str) -> bool {
    lines
        .iter()
        .any(|line| line.split_whitespace().any(|arg| arg == flag))
}

fn cache_leftovers(cache: &Path) -> Vec<String> {
    fs::read_dir(cache)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.starts_with(".tmp-"))
                .collect()
        })
        .unwrap_or_default()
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

#[test]
fn library_builds_use_cached_archive_and_preserve_path_sensitivity() {
    let dir = TempDir::new("library");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let ar_wrapper = write_ar_wrapper(dir.path());
    let clang_log = dir.path().join("clang.log");
    let ar_log = dir.path().join("ar.log");
    let source = dir.path().join("lib.snake");
    fs::write(
        &source,
        "export \"C\" def pick(a: Int) -> Int:\n    xs = [1, 2]\n    return xs[a]\n",
    )
    .expect("write library source");
    let log_lines = |path: &Path| -> Vec<String> {
        fs::read_to_string(path)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    };
    let clear_logs = || {
        clear_log(&clang_log);
        fs::write(&ar_log, "").expect("clear ar log");
    };

    let out1 = dir.path().join("lib1.a");
    let first = snake_with_tools(&cache, &wrapper, &ar_wrapper, &clang_log, &ar_log)
        .args(["build"])
        .arg(&source)
        .arg("--library")
        .arg("-o")
        .arg(&out1)
        .output()
        .expect("snake build starts");
    assert_silent_success(&first, "cold library build");
    let archive1 = fs::read(&out1).expect("read archive");
    assert!(archive1.starts_with(b"!<arch>\n"), "not an archive");
    let cold_clang = log_lines(&clang_log);
    assert!(
        has_flag(&cold_clang, "-fPIC"),
        "cold clang log: {cold_clang:?}"
    );
    assert!(
        has_flag(&cold_clang, "-c"),
        "cold clang log: {cold_clang:?}"
    );
    let cold_ar = log_lines(&ar_log);
    assert!(
        cold_ar.iter().any(|line| line.starts_with("rcs ")),
        "cold ar log: {cold_ar:?}"
    );
    assert_eq!(cache_count(&cache, "lib-"), 1, "one cached archive");

    let out2 = dir.path().join("lib2.a");
    clear_logs();
    let second = snake_with_tools(&cache, &wrapper, &ar_wrapper, &clang_log, &ar_log)
        .args(["build"])
        .arg(&source)
        .arg("--library")
        .arg("-o")
        .arg(&out2)
        .output()
        .expect("snake build starts");
    assert_silent_success(&second, "warm library build");
    assert_eq!(
        log_lines(&clang_log),
        vec!["--version".to_string()],
        "warm library build should only probe clang --version"
    );
    assert_eq!(
        log_lines(&ar_log),
        vec!["--version".to_string()],
        "warm library build should not invoke ar rcs"
    );
    assert_eq!(
        fs::read(&out2).expect("read archive"),
        archive1,
        "cached archive must be byte-identical"
    );
    assert!(cache_leftovers(&cache).is_empty());

    // A different source path changes path-sensitive IR and gets a new entry.
    let source2 = dir.path().join("lib2.snake");
    fs::copy(&source, &source2).expect("copy source");
    let out3 = dir.path().join("lib3.a");
    clear_logs();
    let third = snake_with_tools(&cache, &wrapper, &ar_wrapper, &clang_log, &ar_log)
        .args(["build"])
        .arg(&source2)
        .arg("--library")
        .arg("-o")
        .arg(&out3)
        .output()
        .expect("snake build starts");
    assert_silent_success(&third, "second-path library build");
    assert!(
        has_flag(&log_lines(&clang_log), "-c"),
        "different path must miss the cache"
    );
    assert_eq!(cache_count(&cache, "lib-"), 2, "two cached archives");

    // Different profiles occupy distinct cache entries.
    let out4 = dir.path().join("lib4.a");
    clear_logs();
    let fourth = snake_with_tools(&cache, &wrapper, &ar_wrapper, &clang_log, &ar_log)
        .args(["build"])
        .arg(&source)
        .arg("--library")
        .args(["--opt", "2", "-o"])
        .arg(&out4)
        .output()
        .expect("snake build starts");
    assert_silent_success(&fourth, "opt-2 library build");
    assert!(
        has_flag(&log_lines(&clang_log), "-c"),
        "different profile must miss the cache"
    );
    assert_eq!(cache_count(&cache, "lib-"), 3, "three cached archives");

    // SNAKE_CACHE=0 compiles fresh and leaves the cache untouched.
    clear_logs();
    let out5 = dir.path().join("lib5.a");
    let disabled = snake_with_tools(&cache, &wrapper, &ar_wrapper, &clang_log, &ar_log)
        .env("SNAKE_CACHE", "0")
        .args(["build"])
        .arg(&source)
        .arg("--library")
        .arg("-o")
        .arg(&out5)
        .output()
        .expect("snake build starts");
    assert_silent_success(&disabled, "cache-disabled library build");
    assert!(has_flag(&log_lines(&clang_log), "-c"));
    assert_eq!(cache_count(&cache, "lib-"), 3);
}

#[test]
fn wasm_library_builds_use_cached_module() {
    let dir = TempDir::new("wasmlib");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");

    let out1 = dir.path().join("lib1.wasm");
    let first = snake_with(&cache, &wrapper, &log)
        .args([
            "build",
            "tests/wasm/library.snake",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "-o",
        ])
        .arg(&out1)
        .output()
        .expect("snake build starts");
    assert_silent_success(&first, "cold wasm library build");
    let wasm1 = fs::read(&out1).expect("read wasm");
    assert!(wasm1.starts_with(b"\0asm"), "not a wasm module");
    assert!(
        has_flag(&log_lines(&log), "-nostdlib"),
        "cold wasm should invoke clang"
    );
    assert_eq!(cache_count(&cache, "wasm-"), 1, "one cached wasm module");

    let out2 = dir.path().join("lib2.wasm");
    clear_log(&log);
    let second = snake_with(&cache, &wrapper, &log)
        .args([
            "build",
            "tests/wasm/library.snake",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "-o",
        ])
        .arg(&out2)
        .output()
        .expect("snake build starts");
    assert_silent_success(&second, "warm wasm library build");
    assert_eq!(
        log_lines(&log),
        vec!["--version".to_string()],
        "warm wasm build should only probe clang --version"
    );
    assert_eq!(fs::read(&out2).expect("read wasm"), wasm1);
    assert!(cache_leftovers(&cache).is_empty());

    // Optimized wasm builds use a distinct profile entry and also cache.
    let out3 = dir.path().join("lib3.wasm");
    clear_log(&log);
    let third = snake_with(&cache, &wrapper, &log)
        .args([
            "build",
            "tests/wasm/library.snake",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "--opt",
            "2",
            "-o",
        ])
        .arg(&out3)
        .output()
        .expect("snake build starts");
    assert_silent_success(&third, "opt-2 wasm library build");
    assert!(has_flag(&log_lines(&log), "-c"));
    assert_eq!(cache_count(&cache, "wasm-"), 2, "two cached wasm modules");
    clear_log(&log);
    let out4 = dir.path().join("lib4.wasm");
    let fourth = snake_with(&cache, &wrapper, &log)
        .args([
            "build",
            "tests/wasm/library.snake",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "--opt",
            "2",
            "-o",
        ])
        .arg(&out4)
        .output()
        .expect("snake build starts");
    assert_silent_success(&fourth, "warm opt-2 wasm library build");
    assert_eq!(log_lines(&log), vec!["--version".to_string()]);
    assert_eq!(
        fs::read(&out4).expect("read wasm"),
        fs::read(&out3).unwrap()
    );

    // SNAKE_CACHE=0 compiles fresh without populating the cache.
    clear_log(&log);
    let out5 = dir.path().join("lib5.wasm");
    let disabled = snake_with(&cache, &wrapper, &log)
        .env("SNAKE_CACHE", "0")
        .args([
            "build",
            "tests/wasm/library.snake",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "-o",
        ])
        .arg(&out5)
        .output()
        .expect("snake build starts");
    assert_silent_success(&disabled, "cache-disabled wasm build");
    assert!(has_flag(&log_lines(&log), "-nostdlib"));
    assert_eq!(cache_count(&cache, "wasm-"), 2);
}

#[test]
fn rust_crate_build_reuses_cached_library_archive() {
    let dir = TempDir::new("rustcrate");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let ar_wrapper = write_ar_wrapper(dir.path());
    let clang_log = dir.path().join("clang.log");
    let ar_log = dir.path().join("ar.log");
    let crate1 = dir.path().join("crate1");
    let crate2 = dir.path().join("crate2");

    let first = snake_with_tools(&cache, &wrapper, &ar_wrapper, &clang_log, &ar_log)
        .args(["build", "tests/rust_native/library.snake", "--rust-crate"])
        .arg(&crate1)
        .output()
        .expect("snake build starts");
    assert_silent_success(&first, "cold rust crate build");
    let archive_rel = "lib/libsnake_library.a";
    let archive1 = fs::read(crate1.join(archive_rel)).expect("read crate archive");
    assert!(!archive1.is_empty());
    assert!(crate1.join("lib/libsnake_runtime_host.a").is_file());
    assert!(has_flag(&log_lines(&clang_log), "-fPIC"));
    assert!(
        log_lines(&ar_log)
            .iter()
            .any(|line| line.starts_with("rcs "))
    );
    assert_eq!(cache_count(&cache, "lib-"), 1);

    clear_log(&clang_log);
    fs::write(&ar_log, "").expect("clear ar log");
    let second = snake_with_tools(&cache, &wrapper, &ar_wrapper, &clang_log, &ar_log)
        .args(["build", "tests/rust_native/library.snake", "--rust-crate"])
        .arg(&crate2)
        .output()
        .expect("snake build starts");
    assert_silent_success(&second, "warm rust crate build");
    assert_eq!(
        log_lines(&clang_log),
        vec!["--version".to_string()],
        "warm crate build should reuse the cached archive"
    );
    assert_eq!(
        log_lines(&ar_log),
        vec!["--version".to_string()],
        "warm crate build should not run ar rcs"
    );
    assert_eq!(
        fs::read(crate2.join(archive_rel)).expect("read warm archive"),
        archive1
    );
    assert!(crate2.join("src/lib.rs").is_file());
    assert!(crate2.join("lib/libsnake_runtime_host.a").is_file());
    assert_eq!(cache_count(&cache, "lib-"), 1);
    assert!(cache_leftovers(&cache).is_empty());
}
