//! Minimal `snake.toml` package manifest tests (D033).
//!
//! A manifest supplies `[package] name` and `entry`; when `<file>` is omitted,
//! `check`/`build`/`run`/`trace`/`test`/`prove`/`emit` use `entry` and
//! default build outputs use `name`. Explicit files ignore the manifest.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("snake-manifest-{}-{counter}", std::process::id()));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn snake_in(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snake"));
    command.current_dir(dir);
    command.env_remove("SNAKE_CLANG");
    command.env_remove("SNAKE_RUNTIME");
    command.env("SNAKE_CACHE", "0");
    command
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    snake_in(dir).args(args).output().expect("snake starts")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn write_manifest(dir: &Path, contents: &str) {
    fs::write(dir.join("snake.toml"), contents).expect("write manifest");
}

#[test]
fn manifest_entry_drives_all_commands() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path.join("src")).expect("create src dir");
    write_manifest(
        &dir.path,
        "# demo package\n[package]\nname = \"demo_pkg\" # output name\nentry = \"src/main.snake\"\n",
    );
    fs::write(
        dir.path.join("src/main.snake"),
        "def main():\n    print(\"from manifest\")\n\ntest \"demo\":\n    assert 1 == 1\n",
    )
    .expect("write source");

    let check = run_in(&dir.path, &["check"]);
    assert_eq!(check.status.code(), Some(0), "stderr: {}", stderr(&check));
    assert_eq!(stdout(&check), "");
    assert_eq!(stderr(&check), "");

    let run = run_in(&dir.path, &["run"]);
    assert_eq!(run.status.code(), Some(0), "stderr: {}", stderr(&run));
    assert_eq!(stdout(&run), "from manifest\n");
    assert_eq!(stderr(&run), "");

    let build = run_in(&dir.path, &["build"]);
    assert_eq!(build.status.code(), Some(0), "stderr: {}", stderr(&build));
    assert_eq!(stderr(&build), "");
    let exe = dir.path.join("demo_pkg");
    assert!(exe.is_file(), "manifest name should be the default output");
    assert!(
        !dir.path.join("a.out").exists(),
        "a.out must not be created"
    );
    let executed = Command::new(&exe).output().expect("built binary runs");
    assert_eq!(executed.status.code(), Some(0));
    assert_eq!(stdout(&executed), "from manifest\n");

    let emit = run_in(&dir.path, &["emit", "--emit=ll"]);
    assert_eq!(emit.status.code(), Some(0), "stderr: {}", stderr(&emit));
    assert_eq!(stderr(&emit), "");
    let ir = stdout(&emit);
    assert!(ir.contains("snake_fn_main"), "IR: {ir}");
    assert!(ir.contains("src/main.snake"), "IR: {ir}");

    let test = run_in(&dir.path, &["test"]);
    assert_eq!(test.status.code(), Some(0), "stderr: {}", stderr(&test));
    assert_eq!(
        stdout(&test),
        "test demo ... ok\n1 tests, 1 passed, 0 failed\n"
    );
    assert_eq!(stderr(&test), "");

    let list = run_in(&dir.path, &["test", "-k", "demo", "--list"]);
    assert_eq!(list.status.code(), Some(0), "stderr: {}", stderr(&list));
    assert_eq!(stdout(&list), "demo\n");

    let prove = run_in(&dir.path, &["prove"]);
    assert_eq!(prove.status.code(), Some(0), "stderr: {}", stderr(&prove));
    assert!(stdout(&prove).contains("summary: 0 proved, 0 failed, 0 unknown"));

    let trace = run_in(&dir.path, &["trace"]);
    assert_eq!(trace.status.code(), Some(0), "stderr: {}", stderr(&trace));
    assert_eq!(stdout(&trace), "from manifest\n");
    assert!(!stderr(&trace).is_empty(), "trace should write events");
}

#[test]
fn manifest_name_names_library_and_wasm_default_outputs() {
    let dir = TempDir::new();
    write_manifest(
        &dir.path,
        "[package]\nname = \"demo_lib\"\nentry = \"lib.snake\"\n",
    );
    fs::write(
        dir.path.join("lib.snake"),
        "export \"C\" def add_one(x: Int) -> Int:\n    return x + 1\n",
    )
    .expect("write source");

    let library = run_in(&dir.path, &["build", "--library"]);
    assert_eq!(
        library.status.code(),
        Some(0),
        "stderr: {}",
        stderr(&library)
    );
    assert!(dir.path.join("libdemo_lib.a").is_file());

    let wasm = run_in(
        &dir.path,
        &["build", "--library", "--target", "wasm32-unknown-unknown"],
    );
    assert_eq!(wasm.status.code(), Some(0), "stderr: {}", stderr(&wasm));
    assert!(dir.path.join("demo_lib.wasm").is_file());

    let explicit = run_in(&dir.path, &["build", "--library", "-o", "custom.a"]);
    assert_eq!(
        explicit.status.code(),
        Some(0),
        "stderr: {}",
        stderr(&explicit)
    );
    assert!(dir.path.join("custom.a").is_file());
}

#[test]
fn explicit_file_ignores_manifest() {
    let dir = TempDir::new();
    write_manifest(&dir.path, "this is not a valid manifest\n");
    fs::write(
        dir.path.join("other.snake"),
        "def main():\n    print(\"explicit\")\n",
    )
    .expect("write source");

    let run = run_in(&dir.path, &["run", "other.snake"]);
    assert_eq!(run.status.code(), Some(0), "stderr: {}", stderr(&run));
    assert_eq!(stdout(&run), "explicit\n");
    assert_eq!(stderr(&run), "");

    let build = run_in(&dir.path, &["build", "other.snake"]);
    assert_eq!(build.status.code(), Some(0), "stderr: {}", stderr(&build));
    assert!(dir.path.join("a.out").is_file());
    assert!(!dir.path.join("demo_pkg").exists());
}

#[test]
fn missing_manifest_or_file_is_a_usage_error() {
    let dir = TempDir::new();
    for args in [
        &["check"][..],
        &["build"][..],
        &["run"][..],
        &["trace"][..],
        &["prove"][..],
        &["emit", "--emit=ll"][..],
        &["test"][..],
        &["test", "-k", "x"][..],
        &["fmt"][..],
    ] {
        let output = run_in(&dir.path, args);
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert_eq!(stdout(&output), "", "args: {args:?}");
        let err = stderr(&output);
        assert!(
            err.contains(
                "requires a source file or a snake.toml with `[package] name` and `entry`"
            ),
            "args {args:?}: {err}"
        );
    }
}

#[test]
fn invalid_manifest_errors_are_line_located() {
    let cases = [
        (
            "name = \"demo\"\nentry = \"main.snake\"\n",
            "key `name` appears outside the `[package]` section",
        ),
        (
            "[package]\nname = \"demo\"\n",
            "missing `entry` in `[package]`",
        ),
        (
            "[package]\nentry = \"main.snake\"\n",
            "missing `name` in `[package]`",
        ),
        (
            "[package]\nname = \"demo\"\nentry = \"main.snake\"\nname = \"other\"\n",
            "duplicate key `name`",
        ),
        (
            "[package]\nname = \"bad name\"\nentry = \"main.snake\"\n",
            "`name` must be a non-empty ASCII package name",
        ),
        (
            "[package]\nname = demo\nentry = \"main.snake\"\n",
            "`name` must be a double-quoted string",
        ),
        (
            "[package]\nname = \"demo\"\nentry = \"main.snake\"\nextra = \"x\"\n",
            "unknown key `extra`",
        ),
        ("[deps]\nfoo = \"bar\"\n", "unknown section `[deps]`"),
        (
            "[package]\nname = \"de\\qmo\"\nentry = \"main.snake\"\n",
            "unsupported escape in `name`",
        ),
        ("[package\n", "unterminated section header"),
        (
            "[package]\nname = \"demo\"\nentry = \"unterminated\n",
            "unterminated string for `entry`",
        ),
        (
            "[package]\nname = \"demo\"\nentry = \"main.snake\" trailing\n",
            "unexpected trailing characters after `entry` value",
        ),
    ];
    for (contents, expected) in cases {
        let dir = TempDir::new();
        write_manifest(&dir.path, contents);
        let output = run_in(&dir.path, &["check"]);
        assert_eq!(output.status.code(), Some(1), "manifest: {contents:?}");
        assert_eq!(stdout(&output), "");
        let err = stderr(&output);
        assert!(
            err.starts_with("error: snake.toml:"),
            "manifest {contents:?} stderr: {err}"
        );
        assert!(
            err.contains(expected),
            "manifest {contents:?} stderr missing `{expected}`: {err}"
        );
    }
}
