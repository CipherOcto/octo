//! `snake` command-line driver for the M3 prototype.

use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};

use snake_compiler::borrow;
use snake_compiler::driver;
use snake_compiler::interp;
use snake_compiler::mir::Program;
use snake_compiler::prove;
use snake_compiler::{compile_to_hir, compile_to_mir, emit_library_ll, emit_ll};

const HELP: &str = "\
snake — Python-ish systems language prototype (M3 + Rust interop)

Usage:
  snake <command> [options]

Commands:
  check <file>              Parse and type-check a .snake file
  build <file> [-o <path>]  Compile a native executable (default output: a.out)
  run <file>                Compile and run a native executable
  trace <file>              Run the MIR interpreter; trace events go to stderr
  test <file>               Run declared `test` blocks deterministically
  prove <file>              Report proof-lite verdicts for contracts
  emit <file> --emit=ll     Print LLVM IR text and stop
  runtime --host -o <path>  Write the host-compatible snake runtime archive

Options:
  -o <path>       Output path for `build` and `runtime`
  --link <library>  Link a static archive or shared library into `build`/`run` (repeatable)
  --library       With `build`/`emit`: library mode (no main, internal snake symbols,
                  only explicit `export \"C\"` functions global; default output lib<stem>.a)
  --emit=ll       Stage to emit for `emit` (only `ll` is supported)
  -h, --help      Show this help

Environment:
  SNAKE_CLANG     Clang executable to use (default: clang-19)
  SNAKE_RUNTIME   Path to libsnake_runtime.a for executable links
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
        "test" => cmd_test(&args[1..]),
        "prove" => cmd_prove(&args[1..]),
        "emit" => cmd_emit(&args[1..]),
        "runtime" => cmd_runtime(&args[1..]),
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
    let mut library = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--emit=ll" {
            emit_ll_flag = true;
        } else if arg == "--library" {
            library = true;
        } else if let Some(stage) = arg.strip_prefix("--emit=") {
            eprintln!("error: unsupported --emit stage `{stage}`; only `ll` is supported");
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
        Ok(program) => {
            if library {
                print!("{}", emit_library_ll(&program));
            } else {
                print!("{}", emit_ll(&program));
            }
            ExitCode::SUCCESS
        }
        Err(code) => code,
    }
}

fn cmd_runtime(args: &[String]) -> ExitCode {
    let mut host = false;
    let mut output: Option<PathBuf> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--host" {
            if host {
                eprintln!("error: `--host` specified more than once");
                return ExitCode::from(2);
            }
            host = true;
        } else if arg == "-o" {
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
        } else {
            eprintln!("error: unexpected extra argument `{arg}`");
            return ExitCode::from(2);
        }
        index += 1;
    }
    if !host {
        eprintln!("error: `runtime` requires `--host` (the only implemented runtime artifact)");
        return ExitCode::from(2);
    }
    let Some(output) = output else {
        eprintln!("error: `runtime` requires `-o <path>`");
        return ExitCode::from(2);
    };
    match driver::write_host_runtime(&output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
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
            let message = trap.message(program.source_for(trap.span));
            eprintln!("{message}");
            ExitCode::from(1)
        }
        None => ExitCode::SUCCESS,
    }
}

fn cmd_test(args: &[String]) -> ExitCode {
    let path = match single_file_arg("test", args) {
        Ok(path) => path,
        Err(code) => return code,
    };
    let program = match load_and_check(path) {
        Ok(program) => program,
        Err(code) => return code,
    };
    let total = program.tests.len();
    let mut failed = 0usize;
    for test in &program.tests {
        let result = interp::run_function(&program, test.function);
        match result.trap() {
            Some(trap) => {
                failed += 1;
                let message = trap.message(program.source_for(trap.span));
                println!("test {} ... FAILED: {message}", test.name);
            }
            None => println!("test {} ... ok", test.name),
        }
    }
    println!(
        "{total} tests, {} passed, {failed} failed",
        total.saturating_sub(failed)
    );
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn cmd_prove(args: &[String]) -> ExitCode {
    let path = match single_file_arg("prove", args) {
        Ok(path) => path,
        Err(code) => return code,
    };
    let source = match read_source(path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let hir = match compile_to_hir(&source, path) {
        Ok(hir) => hir,
        Err(error) => {
            eprint!("{}", error.render());
            return ExitCode::from(1);
        }
    };
    if let Err(diagnostics) = borrow::check(&hir) {
        for diagnostic in diagnostics {
            eprint!("{}", diagnostic.render_with_sources(&hir.sources));
        }
        return ExitCode::from(1);
    }
    let report = prove::prove(&hir);
    print!("{}", report.render());
    if report.has_failed() {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn cmd_build(args: &[String]) -> ExitCode {
    let mut file: Option<&str> = None;
    let mut output: Option<PathBuf> = None;
    let mut links: Vec<PathBuf> = Vec::new();
    let mut library = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--library" {
            library = true;
        } else if arg == "-o" {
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
        } else if arg == "--link" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--link` requires a library path");
                return ExitCode::from(2);
            };
            links.push(PathBuf::from(value));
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
    if library && !links.is_empty() {
        eprintln!(
            "error: `--library` cannot be combined with `--link`; link snake libraries and the host runtime into the Rust host instead"
        );
        return ExitCode::from(2);
    }
    let output = match output {
        Some(output) => output,
        None if library => {
            let stem = std::path::Path::new(path)
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_else(|| "snake".to_string());
            PathBuf::from(format!("lib{stem}.a"))
        }
        None => PathBuf::from("a.out"),
    };

    let program = match load_and_check(path) {
        Ok(program) => program,
        Err(code) => return code,
    };
    let result = if library {
        let ir = emit_library_ll(&program);
        driver::compile_ll_to_library(&ir, &output)
    } else {
        let ir = emit_ll(&program);
        driver::compile_ll_to_exe_with_links(&ir, &output, &links)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn cmd_run(args: &[String]) -> ExitCode {
    let (path, links) = match parse_run_args(args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let hir = match load_and_check(path) {
        Ok(hir) => hir,
        Err(code) => return code,
    };
    let ir = emit_ll(&hir);
    let exe = temp_exe_path();
    if let Err(message) = driver::compile_ll_to_exe_with_links(&ir, &exe, &links) {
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

/// Parse `run <file> [--link <archive>]...`.
fn parse_run_args(args: &[String]) -> Result<(&str, Vec<PathBuf>), ExitCode> {
    let mut file: Option<&str> = None;
    let mut links = Vec::new();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--link" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--link` requires a library path");
                return Err(ExitCode::from(2));
            };
            links.push(PathBuf::from(value));
        } else if arg.starts_with('-') {
            eprintln!("error: unknown option `{arg}`");
            return Err(ExitCode::from(2));
        } else if file.is_some() {
            eprintln!("error: unexpected extra argument `{arg}`");
            return Err(ExitCode::from(2));
        } else {
            file = Some(arg);
        }
        index += 1;
    }
    let Some(file) = file else {
        eprintln!("error: `run` requires a source file");
        return Err(ExitCode::from(2));
    };
    Ok((file, links))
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
    compile_to_mir(&source, path).map_err(|error| {
        eprint!("{}", error.render());
        ExitCode::from(1)
    })
}

fn temp_exe_path() -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("snake-run-{}-{counter}", std::process::id()))
}
