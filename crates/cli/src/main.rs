//! `snake` command-line driver for the M0 walking skeleton.

use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};

use snake_compiler::driver;
use snake_compiler::hir::Program;
use snake_compiler::interp;
use snake_compiler::{compile_to_hir, emit_ll};

const HELP: &str = "\
snake — Python-ish systems language prototype (M0)

Usage:
  snake <command> [options]

Commands:
  check <file>              Parse and type-check a .snake file
  build <file> [-o <path>]  Compile a native executable (default output: a.out)
  run <file>                Compile and run a native executable
  trace <file>              Run the typed-HIR interpreter; trace events go to stderr
  emit <file> --emit=ll     Print LLVM IR text and stop

Options:
  -o <path>       Output path for `build`
  --emit=ll       Stage to emit for `emit` (only `ll` is supported in M0)
  -h, --help      Show this help

Environment:
  SNAKE_CLANG     Clang executable to use (default: clang-19)
  SNAKE_RUNTIME   Path to libsnake_runtime.a
";

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else {
        eprint!("{HELP}");
        return ExitCode::from(2);
    };
    match command.as_str() {
        "-h" | "--help" | "help" => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        "check" => cmd_check(&args[1..]),
        "build" => cmd_build(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "trace" => cmd_trace(&args[1..]),
        "emit" => cmd_emit(&args[1..]),
        other => {
            eprintln!("error: unknown command `{other}`");
            eprintln!();
            eprint!("{HELP}");
            ExitCode::from(2)
        }
    }
}

fn cmd_check(args: &[String]) -> ExitCode {
    let path = match single_file_arg("check", args) {
        Ok(path) => path,
        Err(code) => return code,
    };
    match load_and_check(path) {
        Ok(_) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}

fn cmd_emit(args: &[String]) -> ExitCode {
    let mut file: Option<&str> = None;
    let mut emit_ll_flag = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--emit=ll" {
            emit_ll_flag = true;
        } else if let Some(stage) = arg.strip_prefix("--emit=") {
            eprintln!("error: unsupported --emit stage `{stage}`; only `ll` is supported in M0");
            return ExitCode::from(2);
        } else if arg.starts_with('-') {
            eprintln!("error: unknown option `{arg}`");
            return ExitCode::from(2);
        } else if file.is_some() {
            eprintln!("error: unexpected extra argument `{arg}`");
            return ExitCode::from(2);
        } else {
            file = Some(arg);
        }
        index += 1;
    }

    let Some(path) = file else {
        eprintln!("error: `emit` requires a source file");
        return ExitCode::from(2);
    };
    if !emit_ll_flag {
        eprintln!("error: `emit` requires `--emit=ll`");
        return ExitCode::from(2);
    }

    match load_and_check(path) {
        Ok(hir) => {
            print!("{}", emit_ll(&hir));
            ExitCode::SUCCESS
        }
        Err(code) => code,
    }
}

fn cmd_trace(args: &[String]) -> ExitCode {
    let path = match single_file_arg("trace", args) {
        Ok(path) => path,
        Err(code) => return code,
    };
    let program = match load_and_check(path) {
        Ok(program) => program,
        Err(code) => return code,
    };
    let (result, trace) = interp::run_with_trace(&program);
    print!("{}", result.stdout());
    eprint!("{trace}");
    match result.trap() {
        Some(trap) => {
            eprintln!("{}", trap.message(&program.source_name));
            ExitCode::from(1)
        }
        None => ExitCode::SUCCESS,
    }
}

fn cmd_build(args: &[String]) -> ExitCode {
    let mut file: Option<&str> = None;
    let mut output: Option<PathBuf> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "-o" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `-o` requires a path");
                return ExitCode::from(2);
            };
            if output.is_some() {
                eprintln!("error: `-o` specified more than once");
                return ExitCode::from(2);
            }
            output = Some(PathBuf::from(value));
        } else if arg.starts_with('-') {
            eprintln!("error: unknown option `{arg}`");
            return ExitCode::from(2);
        } else if file.is_some() {
            eprintln!("error: unexpected extra argument `{arg}`");
            return ExitCode::from(2);
        } else {
            file = Some(arg);
        }
        index += 1;
    }

    let Some(path) = file else {
        eprintln!("error: `build` requires a source file");
        return ExitCode::from(2);
    };
    let output = output.unwrap_or_else(|| PathBuf::from("a.out"));

    let hir = match load_and_check(path) {
        Ok(hir) => hir,
        Err(code) => return code,
    };
    let ir = emit_ll(&hir);
    match driver::compile_ll_to_exe(&ir, &output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn cmd_run(args: &[String]) -> ExitCode {
    let path = match single_file_arg("run", args) {
        Ok(path) => path,
        Err(code) => return code,
    };
    let hir = match load_and_check(path) {
        Ok(hir) => hir,
        Err(code) => return code,
    };
    let ir = emit_ll(&hir);
    let exe = temp_exe_path();
    if let Err(message) = driver::compile_ll_to_exe(&ir, &exe) {
        eprintln!("error: {message}");
        let _ = std::fs::remove_file(&exe);
        return ExitCode::from(1);
    }
    let status = Command::new(&exe).status();
    let _ = std::fs::remove_file(&exe);
    match status {
        Ok(status) => ExitCode::from(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1)),
        Err(error) => {
            eprintln!("error: failed to run `{}`: {error}", exe.display());
            ExitCode::from(1)
        }
    }
}

/// Parse a command that takes exactly one source file and no options.
fn single_file_arg<'a>(command: &str, args: &'a [String]) -> Result<&'a str, ExitCode> {
    if args.is_empty() {
        eprintln!("error: `{command}` requires a source file");
        return Err(ExitCode::from(2));
    }
    if args.len() > 1 {
        let extra = &args[1];
        if extra.starts_with('-') {
            eprintln!("error: unknown option `{extra}`");
        } else {
            eprintln!("error: unexpected extra argument `{extra}`");
        }
        return Err(ExitCode::from(2));
    }
    if args[0].starts_with('-') {
        eprintln!("error: unknown option `{}`", args[0]);
        return Err(ExitCode::from(2));
    }
    Ok(&args[0])
}

fn read_source(path: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(path).map_err(|error| {
        eprintln!("error: cannot read `{path}`: {error}");
        ExitCode::from(1)
    })
}

fn load_and_check(path: &str) -> Result<Program, ExitCode> {
    let source = read_source(path)?;
    compile_to_hir(&source, path).map_err(|diagnostics| {
        for diagnostic in diagnostics {
            eprint!("{}", diagnostic.render(path));
        }
        ExitCode::from(1)
    })
}

fn temp_exe_path() -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("snake-run-{}-{counter}", std::process::id()))
}
