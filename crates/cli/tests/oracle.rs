//! M1 differential oracle tests: typed-HIR interpreter vs native executable.
//!
//! Each `tests/oracle/<name>/` contains `input.snake`, `expected.stdout`,
//! `expected.exit`, and optional `expected.stderr`. The test compiles the
//! source once to ownership-lowered MIR, runs the interpreter on that HIR, and runs the
//! native `snake run` path; both must match the expected stdout/stderr/exit
//! exactly. Runtime traps therefore agree on failure description and source
//! location as well as exit status.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use snake_compiler::compile_to_mir;
use snake_compiler::interp;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn snake() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_snake"));
    command.current_dir(repo_root());
    command.env_remove("SNAKE_CLANG");
    command.env_remove("SNAKE_RUNTIME");
    command
}

fn case_names() -> Vec<String> {
    let root = repo_root().join("tests/oracle");
    let mut names: Vec<String> = fs::read_dir(&root)
        .unwrap_or_else(|error| panic!("cannot read `{}`: {error}", root.display()))
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if entry.path().is_dir() {
                Some(entry.file_name().to_string_lossy().into_owned())
            } else {
                None
            }
        })
        .collect();
    names.sort();
    assert!(!names.is_empty(), "no oracle cases found");
    names
}

#[test]
fn oracle_suite_interpreter_agrees_with_native() {
    let root = repo_root();
    // The library resolves relative imports against the process working
    // directory, matching how the CLI is invoked from the repo root.
    std::env::set_current_dir(&root).expect("set oracle test cwd");
    for name in case_names() {
        let dir = root.join("tests/oracle").join(&name);
        let relative = format!("tests/oracle/{name}/input.snake");
        let source = fs::read_to_string(root.join(&relative))
            .unwrap_or_else(|error| panic!("cannot read `{relative}`: {error}"));
        let program = compile_to_mir(&source, &relative).unwrap_or_else(|error| {
            panic!(
                "oracle case `{name}` failed to compile:\n{}",
                error.render()
            );
        });

        // Interpreter side.
        let interpreted = interp::run(&program);
        let interp_stdout = interpreted.stdout().to_string();
        let interp_stderr = match interpreted.trap() {
            Some(trap) => format!("{}\n", trap.message(program.source_for(trap.span))),
            None => String::new(),
        };
        let interp_exit = if interpreted.trap().is_some() { 1 } else { 0 };

        // Native side.
        let native = snake()
            .args(["run", &relative])
            .output()
            .expect("snake run starts");
        let native_stdout = String::from_utf8_lossy(&native.stdout).into_owned();
        let native_stderr = String::from_utf8_lossy(&native.stderr).into_owned();
        let native_exit = native.status.code().unwrap_or(-1);

        let expected_stdout = fs::read_to_string(dir.join("expected.stdout")).unwrap_or_default();
        let expected_stderr = fs::read_to_string(dir.join("expected.stderr")).unwrap_or_default();
        let expected_exit: i32 = fs::read_to_string(dir.join("expected.exit"))
            .unwrap_or_else(|_| panic!("missing expected.exit for oracle case `{name}`"))
            .trim()
            .parse()
            .expect("expected.exit is an integer");

        assert_eq!(
            interp_exit, expected_exit,
            "interpreter exit mismatch for oracle case `{name}`"
        );
        assert_eq!(
            native_exit, expected_exit,
            "native exit mismatch for oracle case `{name}`"
        );
        assert_eq!(
            interp_stdout, expected_stdout,
            "interpreter stdout mismatch for oracle case `{name}`"
        );
        assert_eq!(
            native_stdout, expected_stdout,
            "native stdout mismatch for oracle case `{name}`"
        );
        assert_eq!(
            interp_stderr, expected_stderr,
            "interpreter stderr mismatch for oracle case `{name}`"
        );
        assert_eq!(
            native_stderr, expected_stderr,
            "native stderr mismatch for oracle case `{name}`"
        );
        assert_eq!(
            interp_stdout, native_stdout,
            "interpreter and native stdout disagree for `{name}`"
        );
        assert_eq!(
            interp_stderr, native_stderr,
            "interpreter and native stderr disagree for `{name}`"
        );
    }
}
