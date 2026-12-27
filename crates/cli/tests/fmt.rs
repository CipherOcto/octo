//! Canonical formatter CLI and fixture-sweep tests (D034).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use octo_compiler::formatter;
use octo_compiler::lexer;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new() -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("octo-fmt-{}-{counter}", std::process::id()));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn octo_in(dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_octo"));
    command.current_dir(dir);
    command.env_remove("OCTO_RUNTIME");
    command.env("OCTO_CACHE", "0");
    command
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    octo_in(dir).args(args).output().expect("octo starts")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn kinds(source: &str) -> Vec<lexer::TokenKind> {
    lexer::lex(source)
        .expect("source lexes")
        .into_iter()
        .map(|token| token.kind)
        .collect()
}

#[test]
fn fmt_rewrites_in_place_and_check_is_clean() {
    let dir = TempDir::new();
    let path = dir.path.join("main.octo");
    fs::write(&path, "def   main( ):\n  x=1+2\n  print( x )\n").unwrap();

    let output = run_in(&dir.path, &["fmt", "main.octo"]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "");
    let expected = "def main():\n    x = 1 + 2\n    print(x)\n";
    assert_eq!(fs::read_to_string(&path).unwrap(), expected);

    let again = run_in(&dir.path, &["fmt", "main.octo"]);
    assert_eq!(again.status.code(), Some(0));
    assert_eq!(stderr(&again), "");
    assert_eq!(fs::read_to_string(&path).unwrap(), expected);

    let check = run_in(&dir.path, &["fmt", "--check", "main.octo"]);
    assert_eq!(check.status.code(), Some(0), "stderr: {}", stderr(&check));
    assert_eq!(stdout(&check), "");
    assert_eq!(stderr(&check), "");
}

#[test]
fn fmt_check_reports_unformatted_without_writing() {
    let dir = TempDir::new();
    let path = dir.path.join("main.octo");
    let original = "def main():\n  print( 1 )\n";
    fs::write(&path, original).unwrap();

    let output = run_in(&dir.path, &["fmt", "--check", "main.octo"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let err = stderr(&output);
    assert!(
        err.contains("`main.octo` is not formatted"),
        "stderr: {err}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn fmt_rejects_invalid_source_without_writing() {
    let dir = TempDir::new();
    let path = dir.path.join("bad.octo");
    let original = "def main(:\n";
    fs::write(&path, original).unwrap();

    let output = run_in(&dir.path, &["fmt", "bad.octo"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let err = stderr(&output);
    assert!(err.starts_with("error[E0001]:"), "stderr: {err}");
    assert!(err.contains("bad.octo"), "stderr: {err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn fmt_preserves_comments_strings_and_token_stream() {
    let dir = TempDir::new();
    let path = dir.path.join("commented.octo");
    let original =
        "# top\n\n\ndef main(): # keep\n  s = \"hash # inside\"\n  # inner\n  print( s ) # end\n\n";
    fs::write(&path, original).unwrap();

    let output = run_in(&dir.path, &["fmt", "commented.octo"]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    let formatted = fs::read_to_string(&path).unwrap();
    assert!(formatted.contains("# top"));
    assert!(formatted.contains("# keep"));
    assert!(formatted.contains("# inner"));
    assert!(formatted.contains("# end"));
    assert!(formatted.contains("\"hash # inside\""));
    assert_eq!(kinds(original), kinds(&formatted));
    assert_eq!(formatter::format_source(&formatted).unwrap(), formatted);
}

#[test]
fn fmt_uses_manifest_entry() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.path.join("src")).unwrap();
    fs::write(
        dir.path.join("octo.toml"),
        "[package]\nname = \"demo\"\nentry = \"src/main.octo\"\n",
    )
    .unwrap();
    let path = dir.path.join("src/main.octo");
    fs::write(&path, "def main():\n  print( \"hi\" )\n").unwrap();

    let output = run_in(&dir.path, &["fmt"]);
    assert_eq!(output.status.code(), Some(0), "stderr: {}", stderr(&output));
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        "def main():\n    print(\"hi\")\n"
    );

    let check = run_in(&dir.path, &["fmt", "--check"]);
    assert_eq!(check.status.code(), Some(0), "stderr: {}", stderr(&check));
}

#[test]
fn fmt_usage_errors() {
    let dir = TempDir::new();
    fs::write(dir.path.join("main.octo"), "def main():\n    print(1)\n").unwrap();
    for (args, expected) in [
        (
            &["fmt", "--nope", "main.octo"][..],
            "error: unknown option `--nope`",
        ),
        (
            &["fmt", "--check", "--check", "main.octo"][..],
            "error: `--check` specified more than once",
        ),
        (
            &["fmt", "main.octo", "extra.octo"][..],
            "error: unexpected extra argument `extra.octo`",
        ),
    ] {
        let output = run_in(&dir.path, args);
        assert_eq!(output.status.code(), Some(2), "args: {args:?}");
        assert_eq!(stdout(&output), "", "args: {args:?}");
        let err = stderr(&output);
        assert!(
            err.contains(expected),
            "args {args:?} stderr missing `{expected}`: {err}"
        );
    }

    let empty = TempDir::new();
    let output = run_in(&empty.path, &["fmt"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains(
        "error: `fmt` requires a source file or an octo.toml with `[package] name` and `entry`"
    ));
}

fn collect_octo_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries =
        fs::read_dir(dir).unwrap_or_else(|error| panic!("read {}: {error}", dir.display()));
    for entry in entries {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir() {
            collect_octo_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "octo") {
            out.push(path);
        }
    }
}

#[test]
fn all_parseable_octo_fixtures_format_idempotently_and_preserve_tokens() {
    let root = repo_root();
    let mut files = Vec::new();
    collect_octo_files(&root.join("examples"), &mut files);
    collect_octo_files(&root.join("tests"), &mut files);
    files.sort();
    assert!(
        files.len() >= 20,
        "expected many fixtures, found {}",
        files.len()
    );

    let mut formatted_count = 0usize;
    for path in &files {
        let source = fs::read_to_string(path).expect("read fixture");
        match formatter::format_source(&source) {
            Ok(formatted) => {
                formatted_count += 1;
                assert_eq!(
                    kinds(&source),
                    kinds(&formatted),
                    "token stream changed for {}",
                    path.display()
                );
                assert_eq!(
                    formatter::format_source(&formatted).unwrap(),
                    formatted,
                    "formatter not idempotent for {}",
                    path.display()
                );
            }
            Err(_) => {
                // Invalid-fixture UI cases are expected to be rejected; make
                // sure at least one front-end stage really fails.
                assert!(
                    lexer::lex(&source).is_err()
                        || octo_compiler::parser::parse(&lexer::lex(&source).unwrap()).is_err(),
                    "formatter rejected valid fixture {}",
                    path.display()
                );
            }
        }
    }
    assert!(
        formatted_count >= 20,
        "expected at least 20 valid fixtures, formatted {formatted_count}"
    );

    let prelude = formatter::format_source(octo_compiler::PRELUDE_SOURCE).expect("prelude formats");
    assert_eq!(
        formatter::format_source(&prelude).unwrap(),
        prelude,
        "prelude formatting is not idempotent"
    );
}
