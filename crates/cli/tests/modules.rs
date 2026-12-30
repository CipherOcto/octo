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
            "octo-modules-{label}-{}-{counter}",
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
    match std::env::var("OCTO_CLANG") {
        Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => "clang-19".to_string(),
    }
}

fn write_clang_wrapper(dir: &Path) -> PathBuf {
    let path = dir.join("clang-wrap.sh");
    let clang = underlying_clang();
    fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$OCTO_CLANG_LOG\"\nexec {clang} \"$@\"\n"),
    )
    .expect("write clang wrapper");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod clang wrapper");
    }
    path
}

fn octo_with(cache: &Path, wrapper: &Path, log: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_octo"));
    command.current_dir(repo_root());
    command.env_remove("OCTO_RUNTIME");
    command.env_remove("OCTO_CACHE");
    command.env("OCTO_CACHE_DIR", cache);
    command.env("OCTO_CLANG", wrapper);
    command.env("OCTO_CLANG_LOG", log);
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
    fs::copy(src.join("input.octo"), dest.join("input.octo")).expect("copy entry");
    fs::copy(src.join("lib/util.octo"), lib.join("util.octo")).expect("copy module");
    dest.join("input.octo")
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
    let first = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out1)
        .output()
        .expect("octo build starts");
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
    let second = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out2)
        .output()
        .expect("octo build starts");
    assert!(second.status.success());
    assert_eq!(run_program(&out2), expected);
    assert_eq!(
        log_lines(&log),
        vec!["--version".to_string()],
        "warm module build should only query clang --version"
    );

    // Warm run uses the cached module executable directly.
    clear_log(&log);
    let run = octo_with(&cache, &wrapper, &log)
        .args(["run"])
        .arg(&source)
        .output()
        .expect("octo run starts");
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
    let third = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out3)
        .output()
        .expect("octo build starts");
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
    let util = dir.path().join("lib/util.octo");
    let expected = expected_stdout();

    let out1 = dir.path().join("app1");
    let first = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out1)
        .output()
        .expect("octo build starts");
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
    let second = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out2)
        .output()
        .expect("octo build starts");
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
    let third = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out3)
        .output()
        .expect("octo build starts");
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

fn files_with_prefix(cache: &Path, prefix: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(cache)
        .map(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
                .map(|entry| entry.path())
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
}

#[test]
fn module_objects_validate_persisted_interface_artifacts() {
    let dir = TempDir::new("iface-artifacts");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");
    let source = copy_fixture(dir.path());
    let expected = expected_stdout();

    let out1 = dir.path().join("app1");
    let first = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out1)
        .output()
        .expect("octo build starts");
    assert!(first.status.success());
    assert_eq!(run_program(&out1), expected);
    assert_eq!(cache_count(&cache, "obj-"), 3);
    assert_eq!(cache_count(&cache, "iface-"), 3);
    for path in files_with_prefix(&cache, "iface-") {
        let text = fs::read_to_string(&path).expect("read interface artifact");
        assert!(text.starts_with("octo-interface-artifact-v1\nmodule "));
        let artifact = octo_compiler::interface::InterfaceArtifact::parse(&text)
            .expect("persisted interface artifact is canonical");
        artifact
            .interface
            .validate()
            .expect("embedded interface validates");
        assert!(artifact.digest.starts_with("octo-iface-artifact-v1:"));
    }

    // Removing the executable cache forces module-object reuse. A missing
    // interface artifact invalidates only that module's object.
    for path in files_with_prefix(&cache, "exe-") {
        fs::remove_file(path).expect("remove executable cache");
    }
    let removed = files_with_prefix(&cache, "iface-").remove(0);
    fs::remove_file(&removed).expect("remove interface artifact");
    clear_log(&log);
    let out2 = dir.path().join("app2");
    let second = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out2)
        .output()
        .expect("octo build starts");
    assert!(second.status.success());
    assert_eq!(run_program(&out2), expected);
    assert_eq!(
        compile_count(&log_lines(&log)),
        1,
        "only the module with a missing interface artifact should recompile: {:?}",
        log_lines(&log)
    );
    assert_eq!(cache_count(&cache, "iface-"), 3);

    // Corrupted/non-canonical interface text is rejected and repaired by
    // recompiling the corresponding module object.
    for path in files_with_prefix(&cache, "exe-") {
        fs::remove_file(path).expect("remove executable cache");
    }
    let tampered = files_with_prefix(&cache, "iface-").remove(0);
    fs::write(&tampered, "octo-module-interface-v6\nmodule tampered\n").expect("tamper");
    clear_log(&log);
    let out3 = dir.path().join("app3");
    let third = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out3)
        .output()
        .expect("octo build starts");
    assert!(third.status.success());
    assert_eq!(run_program(&out3), expected);
    assert_eq!(
        compile_count(&log_lines(&log)),
        1,
        "only the module with a corrupted interface artifact should recompile: {:?}",
        log_lines(&log)
    );
    assert_eq!(cache_count(&cache, "iface-"), 3);
    for path in files_with_prefix(&cache, "iface-") {
        let text = fs::read_to_string(&path).expect("read repaired interface artifact");
        assert_ne!(text, "octo-module-interface-v6\nmodule tampered\n");
        octo_compiler::interface::InterfaceArtifact::parse(&text)
            .expect("repaired interface artifact is canonical");
    }

    // A canonical artifact with a valid digest and interface but the wrong
    // imported-interface closure is rejected as stale and repaired by
    // recompiling only that module object (D395).
    for path in files_with_prefix(&cache, "exe-") {
        fs::remove_file(path).expect("remove executable cache");
    }
    let stale = files_with_prefix(&cache, "iface-").remove(0);
    let stale_text = fs::read_to_string(&stale).expect("read stale artifact");
    let parsed = octo_compiler::interface::InterfaceArtifact::parse(&stale_text)
        .expect("parse artifact before closure tamper");
    let rewritten = octo_compiler::interface::InterfaceArtifact::new(
        parsed.interface.clone(),
        vec![("bogus".to_string(), "missing".to_string())],
    )
    .expect("build closure-mismatched artifact")
    .render();
    fs::write(&stale, rewritten).expect("write stale closure artifact");
    clear_log(&log);
    let out4 = dir.path().join("app4");
    let fourth = octo_with(&cache, &wrapper, &log)
        .args(["build"])
        .arg(&source)
        .arg("-o")
        .arg(&out4)
        .output()
        .expect("octo build starts");
    assert!(fourth.status.success());
    assert_eq!(run_program(&out4), expected);
    assert_eq!(
        compile_count(&log_lines(&log)),
        1,
        "only the module with a stale interface closure should recompile: {:?}",
        log_lines(&log)
    );
    assert_eq!(cache_count(&cache, "iface-"), 3);
    for path in files_with_prefix(&cache, "iface-") {
        let text = fs::read_to_string(&path).expect("read repaired artifact");
        let artifact = octo_compiler::interface::InterfaceArtifact::parse(&text)
            .expect("repaired closure artifact is canonical");
        assert!(
            !artifact.trace.iter().any(|(name, _)| name == "bogus"),
            "closure mismatch should be repaired"
        );
    }
}

#[test]
fn multi_module_libraries_compile_separate_objects_and_link_exports() {
    let dir = TempDir::new("mlib");
    let cache = dir.path().join("cache");
    let wrapper = write_clang_wrapper(dir.path());
    let log = dir.path().join("clang.log");
    let root = dir.path();

    let write_fixture = |tag: &str| -> PathBuf {
        let base = root.join(tag);
        fs::create_dir_all(base.join("lib")).expect("create lib dir");
        fs::write(
            base.join("lib/util.octo"),
            format!(
                "module util\npub def pick_{tag}(x: Int) -> Int:\n    return hidden(x)\ndef hidden(x: Int) -> Int:\n    return x\n"
            ),
        )
        .expect("write util module");
        fs::write(
            base.join("app.octo"),
            format!(
                "module app\nimport \"lib/util.octo\"\nexport \"C\" def answer_{tag}(x: Int) -> Int:\n    return pick_{tag}(x)\ndef hidden(x: Int) -> Int:\n    return x\n"
            ),
        )
        .expect("write entry module");
        base.join("app.octo")
    };

    let source_a = write_fixture("a");
    let source_b = write_fixture("b");
    let lib_a = root.join("liba.a");
    let lib_b = root.join("libb.a");
    for (source, lib, what) in [
        (&source_a, &lib_a, "library a"),
        (&source_b, &lib_b, "library b"),
    ] {
        let build = octo_with(&cache, &wrapper, &log)
            .arg("build")
            .arg(source)
            .arg("--library")
            .arg("-o")
            .arg(lib)
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "{what} failed:\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        assert!(lib.is_file(), "{what} output missing");
        let list = Command::new("ar")
            .arg("t")
            .arg(lib)
            .output()
            .expect("ar t starts");
        assert!(list.status.success(), "ar t failed for {what}");
        assert_eq!(
            String::from_utf8_lossy(&list.stdout),
            "module-0.o\nmodule-1.o\n",
            "{what} should contain one member per code-bearing module"
        );
    }

    let host_source = root.join("host.c");
    fs::write(
        &host_source,
        "extern long long answer_a(long long);\nextern long long answer_b(long long);\nint main(void) { return answer_a(7) == 7 && answer_b(9) == 9 ? 0 : 1; }\n",
    )
    .expect("write host");
    let host = root.join("host");
    let compile = Command::new(underlying_clang())
        .arg(&host_source)
        .arg(&lib_a)
        .arg(&lib_b)
        .arg("-o")
        .arg(&host)
        .output()
        .expect("host link starts");
    assert!(
        compile.status.success(),
        "multi-module library link failed:\n{}",
        String::from_utf8_lossy(&compile.stderr)
    );
    let run = Command::new(&host).output().expect("run host");
    assert_eq!(run.status.code(), Some(0), "host rejected linked libraries");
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
    fs::write(&lib_src, "int octo_dummy_symbol(void) { return 1; }\n").expect("write lib source");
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
        let build = octo_with(&cache, &wrapper, &log)
            .args(["build"])
            .arg(&source)
            .arg("--link")
            .arg(&lib)
            .arg("-o")
            .arg(&out)
            .output()
            .expect("octo build starts");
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

fn write_generic_modules(dest: &Path) -> PathBuf {
    let lib = dest.join("lib");
    fs::create_dir_all(&lib).expect("create generic fixture lib dir");
    fs::write(
        lib.join("util.octo"),
        "module util\nimport prelude\n\npub def pick[T](a: T, b: T) -> T:\n    return a\n",
    )
    .expect("write generic module");
    let entry = dest.join("input.octo");
    fs::write(
        &entry,
        "module app\nimport \"lib/util.octo\"\n\ndef main():\n    print(pick(4, 5))\n    print(pick(7, 8))\n",
    )
    .expect("write generic entry module");
    entry
}

#[test]
fn generic_instances_are_owned_by_defining_module_and_reuse_objects() {
    for (label, backend, object_prefix) in
        [("llvm", None, "obj-"), ("owned", Some("owned"), "oobj-")]
    {
        let dir = TempDir::new(&format!("generic-{label}"));
        let cache = dir.path().join("cache");
        let wrapper = write_clang_wrapper(dir.path());
        let log = dir.path().join("clang.log");
        let source = write_generic_modules(dir.path());

        let mut command = octo_with(&cache, &wrapper, &log);
        match backend {
            Some(backend) => {
                command.env("OCTO_BACKEND", backend);
            }
            None => {
                command.env_remove("OCTO_BACKEND");
            }
        }
        let out1 = dir.path().join("app1");
        let first = command
            .args(["build"])
            .arg(&source)
            .arg("-o")
            .arg(&out1)
            .output()
            .expect("octo build starts");
        assert!(
            first.status.success(),
            "{label} generic module build failed:\n{}",
            String::from_utf8_lossy(&first.stderr)
        );
        assert_eq!(run_program(&out1), "4\n7\n");
        let cold_lines = log_lines(&log);
        assert_eq!(
            compile_count(&cold_lines),
            3,
            "{label} expected one object per code-bearing module: {cold_lines:?}"
        );
        assert_eq!(
            cache_count(&cache, object_prefix),
            3,
            "{label} expected three module objects"
        );

        // Warm build reuses every object and only probes the clang version.
        clear_log(&log);
        let mut command = octo_with(&cache, &wrapper, &log);
        match backend {
            Some(backend) => {
                command.env("OCTO_BACKEND", backend);
            }
            None => {
                command.env_remove("OCTO_BACKEND");
            }
        }
        let out2 = dir.path().join("app2");
        let second = command
            .args(["build"])
            .arg(&source)
            .arg("-o")
            .arg(&out2)
            .output()
            .expect("octo build starts");
        assert!(second.status.success());
        assert_eq!(run_program(&out2), "4\n7\n");
        assert_eq!(
            log_lines(&log),
            vec!["--version".to_string()],
            "{label} warm generic module build should only query clang --version"
        );

        // Editing only the entry module recompiles only that object; the
        // defining module keeps owning both concrete generic instances.
        let edited_entry = fs::read_to_string(&source).expect("read generic entry module");
        fs::write(&source, edited_entry.replace("pick(4, 5)", "pick(10, 5)"))
            .expect("rewrite generic entry module");
        clear_log(&log);
        let mut command = octo_with(&cache, &wrapper, &log);
        match backend {
            Some(backend) => {
                command.env("OCTO_BACKEND", backend);
            }
            None => {
                command.env_remove("OCTO_BACKEND");
            }
        }
        let out3 = dir.path().join("app3");
        let third = command
            .args(["build"])
            .arg(&source)
            .arg("-o")
            .arg(&out3)
            .output()
            .expect("octo build starts");
        assert!(
            third.status.success(),
            "{label} edited generic entry build failed:\n{}",
            String::from_utf8_lossy(&third.stderr)
        );
        assert_eq!(run_program(&out3), "10\n7\n");
        let entry_lines = log_lines(&log);
        assert_eq!(
            compile_count(&entry_lines),
            1,
            "{label} only the edited entry object should recompile: {entry_lines:?}"
        );
        assert_eq!(
            cache_count(&cache, object_prefix),
            4,
            "{label} expected one new entry object"
        );

        // Editing the defining generic body recompiles only that module while
        // the caller object still references the same defining-module symbols.
        let util = dir.path().join("lib/util.octo");
        let edited_util = fs::read_to_string(&util).expect("read generic module");
        fs::write(&util, edited_util.replace("return a", "return b"))
            .expect("rewrite generic module");
        clear_log(&log);
        let mut command = octo_with(&cache, &wrapper, &log);
        match backend {
            Some(backend) => {
                command.env("OCTO_BACKEND", backend);
            }
            None => {
                command.env_remove("OCTO_BACKEND");
            }
        }
        let out4 = dir.path().join("app4");
        let fourth = command
            .args(["build"])
            .arg(&source)
            .arg("-o")
            .arg(&out4)
            .output()
            .expect("octo build starts");
        assert!(
            fourth.status.success(),
            "{label} generic definition edit build failed:\n{}",
            String::from_utf8_lossy(&fourth.stderr)
        );
        assert_eq!(run_program(&out4), "5\n8\n");
        let util_lines = log_lines(&log);
        assert_eq!(
            compile_count(&util_lines),
            1,
            "{label} only the edited defining module should recompile: {util_lines:?}"
        );
        assert_eq!(
            cache_count(&cache, object_prefix),
            5,
            "{label} expected one new defining-module object"
        );
    }
}
