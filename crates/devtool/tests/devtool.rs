//! Integration tests for the `snake-dev` repository tool (D105).

use std::path::PathBuf;
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn dev() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snake-dev"));
    command.current_dir(repo_root());
    command
}

fn assert_success_no_stderr(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{what} wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_silent_success(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "{what} wrote stdout");
    assert!(
        output.stderr.is_empty(),
        "{what} wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn audit_and_counts_check_are_clean() {
    assert_silent_success(&dev().arg("audit").output().expect("audit starts"), "audit");
    assert_silent_success(
        &dev()
            .args(["counts", "--check"])
            .output()
            .expect("counts starts"),
        "counts --check",
    );
}

#[test]
fn counts_prints_derived_facts() {
    let output = dev().arg("counts").output().expect("counts starts");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in [
        "compiler unit tests: 199",
        "UI cases: 166",
        "run cases: 52",
        "oracle cases: 66",
        "trace cases: 38",
        "prove cases: 193",
        "wasm C exports: 32",
    ] {
        assert!(
            stdout.lines().any(|got| got == line),
            "missing `{line}` in:\n{stdout}"
        );
    }
}

#[test]
fn snapshots_are_fresh() {
    assert_silent_success(
        &dev()
            .args(["refresh", "--check"])
            .output()
            .expect("refresh starts"),
        "refresh --check",
    );
}

#[test]
fn outline_prints_declarations_and_signatures() {
    let output = dev()
        .args(["outline", "tests/ui/ir_const/input.snake"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/ui/ir_const/input.snake
module: <implicit>
constants:
  const BASE: Int = 6
  const NEG: Int = -BASE + 8
  const FLAG: Bool = NEG < 0 or False
  const LABEL: Str = \"hi\"
functions:
  def main()
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/ui/ir_generic_adts/input.snake"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/ui/ir_generic_adts/input.snake
module: <implicit>
structs:
  struct Box[T]:
    value: T
  struct Pair[A, B]:
    first: A
    second: B
enums:
  enum Maybe[T]:
    Some(T)
    Empty
functions:
  def Box.get[T](self: ref Box[T]) -> T
  def make_pair[T](x: T, y: T) -> Pair[T, T]
  def keep[T](m: Maybe[T], fallback: T) -> T
  def main()
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/run/module_alias_access/input.snake"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/run/module_alias_access/input.snake
module: app
imports:
  \"lib/util.snake\" as util
functions:
  def main()
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/run/module_reexport/lib/mid.snake"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/run/module_reexport/lib/mid.snake
module: mid
imports:
  pub \"base.snake\"
functions:
  pub def doubled(x: Int) -> Int
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/run/generic_modules/lib/util.snake"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/run/generic_modules/lib/util.snake
module: util
imports:
  prelude
structs:
  pub struct Point:
    pub x: Int
    pub y: Int
functions:
  pub def pick[T](a: T, b: T) -> T
  pub def first[T](xs: List[T]) -> T
  pub def bump[T](x: T) -> T
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

#[test]
fn outline_usage_and_errors() {
    let output = dev().arg("outline").output().expect("outline starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("exactly one source file"));

    let output = dev()
        .args(["outline", "tests/ui/does_not_exist/input.snake"])
        .output()
        .expect("outline starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot read"));
}

#[test]
fn usage_errors_exit_two() {
    let output = dev()
        .args(["counts", "--check", "--write"])
        .output()
        .expect("counts starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot be combined"));

    let output = dev().arg("bogus").output().expect("dev starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown command"));

    let output = dev().arg("--help").output().expect("dev starts");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("snake-dev refresh"));
    assert!(stdout.contains("snake-dev counts"));
    assert!(stdout.contains("snake-dev audit"));
    assert!(stdout.contains("snake-dev outline"));
}
