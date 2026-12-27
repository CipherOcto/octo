//! Separate-compilation module object cache tests (D110).
//!
//! A shell wrapper around the selected Clang logs every invocation so the
//! tests can observe per-module object compilation, cached object reuse, and
//! full executable cache hits. Linked builds must keep bypassing the cache
//! (D030).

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

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "snake-modules-{label}-{}-{counter}",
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

fn compile_count(lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|line| line.split_whitespace().any(|arg| arg == "-c"))
        .count()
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

fn copy_fixture(dest: &Path) -> PathBuf {
    let src = repo_root().join("tests/run/modules_public");
    let lib = dest.join("lib");
    fs::create_dir_all(&lib).expect("create fixture lib dir");
    fs::copy(src.join("input.snake"), dest.join("input.snake")).expect("copy entry");
    fs::copy(src.join("lib/util.snake"), lib.join("util.snake")).expect("copy module");
    dest.join("input.snake")
}

fn expected_stdout() -> String {
    fs::read_to_string(repo_root().join("tests/run/modules_public/expected.stdout"))
        .expect("read expected stdout")
}

fn run_program(path: &Path) -> String {
    let output = Command::new(path).output().expect("run executable");
    assert_eq!(
        output.status.code(),
        Some(0),
        "executable failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn module_objects_are_cached_and_reused_after_entry_edit() {
    let dir = TempDir::new("reuse");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");
    let source = copy_fixture(dir.path());
    let expected = expected_stdout();

    // Cold build: app, util, and prelude objects compile separately, then link.
    let out1 = dir.path().join("app1");
    let first = snake_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out1)
        .output()
        .expect("snake build starts");
    assert!(
        first.status.success(),
        "cold module build failed:\n{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(first.stdout.is_empty());
    assert!(first.stderr.is_empty());
    assert_eq!(run_program(&out1), expected);
    let cold_lines = log_lines(&log);
    assert_eq!(
        compile_count(&cold_lines),
        3,
        "expected one object compile per code-bearing module: {cold_lines:?}"
    );
    assert_eq!(
        cache_count(&cache, "obj-"),
        3,
        "expected three module objects"
    );
    assert_eq!(
        cache_count(&cache, "exe-"),
        1,
        "expected one cached executable"
    );

    // Warm build: only the cache-key `--version` probe runs.
    clear_log(&log);
    let out2 = dir.path().join("app2");
    let second = snake_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out2)
        .output()
        .expect("snake build starts");
    assert!(second.status.success());
    assert_eq!(run_program(&out2), expected);
    assert_eq!(
        log_lines(&log),
        vec!["--version".to_string()],
        "warm module build should only query clang --version"
    );

    // Warm run uses the cached module executable directly.
    clear_log(&log);
    let run = snake_with(&cache, &wrapper, &log)
        .args(["run"])
        .arg(&source)
        .output()
        .expect("snake run starts");
    assert_eq!(run.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&run.stdout), expected);
    assert_eq!(String::from_utf8_lossy(&run.stderr), "");
    assert_eq!(
        log_lines(&log),
        vec!["--version".to_string()],
        "warm module run should not invoke clang compile"
    );

    // Editing only the entry module recompiles one object and relinks; the
    // imported util and prelude objects come from the object cache.
    let edited = fs::read_to_string(&source)
        .expect("read source")
        .replace("print(helper(4))", "print(helper(10))");
    fs::write(&source, edited).expect("rewrite entry");
    let updated = expected.replacen("5\n", "11\n", 1);
    clear_log(&log);
    let out3 = dir.path().join("app3");
    let third = snake_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out3)
        .output()
        .expect("snake build starts");
    assert!(
        third.status.success(),
        "edited module build failed:\n{}",
        String::from_utf8_lossy(&third.stderr)
    );
    assert_eq!(run_program(&out3), updated);
    let edit_lines = log_lines(&log);
    assert_eq!(
        compile_count(&edit_lines),
        1,
        "only the edited entry module should recompile: {edit_lines:?}"
    );
    assert_eq!(
        cache_count(&cache, "obj-"),
        4,
        "one new object for the entry"
    );
    assert_eq!(cache_count(&cache, "exe-"), 2, "one new executable entry");
    assert!(
        edit_lines.iter().any(|line| !line.contains("-c")),
        "edited build should relink: {edit_lines:?}"
    );
}

#[test]
fn module_objects_recompile_when_dependency_interface_changes() {
    let dir = TempDir::new("iface");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");
    let source = copy_fixture(dir.path());
    let util = dir.path().join("lib/util.snake");
    let expected = expected_stdout();

    let out1 = dir.path().join("app1");
    let first = snake_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out1)
        .output()
        .expect("snake build starts");
    assert!(first.status.success());
    assert_eq!(run_program(&out1), expected);
    assert_eq!(compile_count(&log_lines(&log)), 3);
    assert_eq!(cache_count(&cache, "obj-"), 3);

    // A new public constant changes util's interface fingerprint without
    // changing any module's emitted IR, so util's own object and app's
    // interface-dependent object must recompile while prelude stays cached.
    let util_source = fs::read_to_string(&util).expect("read util");
    fs::write(&util, format!("{util_source}\npub const EXTRA: Int = 7\n")).expect("rewrite util");
    clear_log(&log);
    let out2 = dir.path().join("app2");
    let second = snake_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out2)
        .output()
        .expect("snake build starts");
    assert!(second.status.success());
    assert_eq!(run_program(&out2), expected);
    assert_eq!(
        compile_count(&log_lines(&log)),
        2,
        "util plus interface-dependent app should recompile: {:?}",
        log_lines(&log)
    );
    assert_eq!(cache_count(&cache, "obj-"), 5);

    // Changing only a function body leaves both interface fingerprints
    // unchanged; app's object is reused and only util recompiles.
    let util_body = fs::read_to_string(&util)
        .expect("read util")
        .replace("return x * 2", "return x * 3");
    fs::write(&util, util_body).expect("rewrite util body");
    clear_log(&log);
    let out3 = dir.path().join("app3");
    let third = snake_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out3)
        .output()
        .expect("snake build starts");
    assert!(third.status.success());
    assert_eq!(run_program(&out3), expected.replacen("13\n", "17\n", 1));
    assert_eq!(
        compile_count(&log_lines(&log)),
        1,
        "only util should recompile when interfaces are unchanged: {:?}",
        log_lines(&log)
    );
    assert_eq!(cache_count(&cache, "obj-"), 6);
}

#[test]
fn linked_module_builds_bypass_the_cache() {
    let dir = TempDir::new("linked");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");
    let source = copy_fixture(dir.path());
    let expected = expected_stdout();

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
        let out = dir.path().join(format!("linked{index}"));
        let build = snake_with(&cache, &wrapper, &log)
            .args(["build"])
            .arg(&source)
            .arg("--link")
            .arg(&lib)
            .arg("-o")
            .arg(&out)
            .output()
            .expect("snake build starts");
        assert!(
            build.status.success(),
            "linked module build {index} failed:\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        assert_eq!(run_program(&out), expected);
        let lines = log_lines(&log);
        assert_eq!(
            compile_count(&lines),
            3,
            "linked build {index} should compile every module fresh: {lines:?}"
        );
    }
    assert_eq!(cache_count(&cache, "obj-"), 0);
    assert_eq!(cache_count(&cache, "exe-"), 0);
}
