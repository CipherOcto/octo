//! 🐙 `octo` command-line driver for the M3 prototype.

mod manifest;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use octo_compiler::backend::BackendKind;
use octo_compiler::borrow;
use octo_compiler::driver;
use octo_compiler::formatter;
use octo_compiler::interp;
use octo_compiler::mir::Program;
use octo_compiler::pass;
use octo_compiler::prove;
use octo_compiler::target::{CpuProfile, OptLevel, TargetKind, TargetProfile};
use octo_compiler::x86_64;
use octo_compiler::{
    CompileProfile, StripChecksMode, code_module_names, compile_to_hir, compile_to_mir_profiled,
    compile_to_mir_with_passes_profiled, emit_library_ll, emit_library_modules_ll,
    emit_library_modules_owned, emit_ll, emit_modules_ll, emit_modules_owned, emit_wasm_library_ll,
    emit_wasm_library_modules_ll, generate_rust_crate,
};

const HELP: &str = "\
octo 🐙 — Python-ish systems language prototype (M3 + Rust interop)

Usage:
  octo <command> [options]

Commands:
  check <file>              Parse and type-check a .octo file
  build <file> [-o <path>] [--strip-checks <mode>] [--opt <level>] [--cpu <profile>]  Compile a native executable (default output: a.out)
  run <file> [--strip-checks <mode>] [--opt <level>] [--cpu <profile>]  Compile and run a native executable
  trace <file>              Run the MIR interpreter; trace events go to stderr
  test <file> [-k <text>] [--list]  Run declared `test` blocks deterministically
  prove <file>              Report proof-lite verdicts for contracts
  emit <file> --emit=ll [--strip-checks <mode>]  Print LLVM IR text and stop
  fmt [--check] [<file>]    Format a source file in place (canonical style)
  runtime --host -o <path>  Write the host-compatible octo runtime archive

Options:
  -o <path>       Output path for `build` and `runtime`
  --link <library>  Link a static archive or shared library into `build`/`run` (repeatable)
  --library       With `build`/`emit`: library mode (no main, internal octo symbols,
                  only explicit `export` functions global; default output lib<stem>.a)
  --rust-crate <dir>  With `build`: emit a native Rust crate (implies `--library`;
                  binds `export \"Rust\"` functions; no `-o`/`--link`)
  --target <target>  With `build`/`emit`: `wasm32-unknown-unknown` selects a
                  freestanding wasm32 library module (requires `--library`;
                  default output `<stem>.wasm`)
  --opt <level>   With `build`/`run`: LLVM optimization level `0`-`3`, `s`, or
                  `z` (default: `0`, which keeps `-g` for the fast dev loop)
  --cpu <profile> With `build`/`run`: target CPU profile `generic` (default),
                  `native`, `x86-64-v2`, `x86-64-v3`, `x86-64-v4` (native), or
                  `wasm-simd128` (`--target wasm32-unknown-unknown`)
  --emit=ll       Stage to emit for `emit` (only `ll` is supported)
  --self-profile  With `check`/`emit`: print compiler phase timings to stderr
  --strip-checks <mode>  With `build`/`run`/`emit`: explicitly remove runtime
                  contract/assert checks; `proved` strips only proof-lite-proved
                  `ensures` checks, `all` strips every contract/assert/invariant
                  check (bounds/overflow/leak traps stay). A note is written to
                  stderr whenever this switch is used.
  --mir-passes <list>  With `build`/`run`/`emit`: explicitly apply an ordered
                  comma-separated list of opt-in MIR passes
                  (`constant-folding`, `dead-code-elimination`,
                  `proved-check-elimination`); default pipeline applies none.
                  A note is written to stderr whenever this switch is used.
  -k <text>       With `test`: only run/list tests whose name contains <text>
                  (case-sensitive substring)
  --list          With `test`: list matching test names without running them
  --native        With `test`: run selected tests as native executables using
                  OCTO_BACKEND (`llvm` default or `owned`), preserving the
                  interpreter's selection, output, and summary format
  --check         With `fmt`: exit 1 if the file is not already formatted
                  (never writes)
  -h, --help      Show this help

If <file> is omitted, `check`, `build`, `run`, `trace`, `test`, `prove`,
`emit`, and `fmt` read `name` and `entry` from `octo.toml` in the current
directory
(`[package]` section; `name` also names default build outputs).

Environment:
  OCTO_CLANG     Clang executable to use (default: clang-19)
  OCTO_RUNTIME   Path to libocto_runtime.a for executable links
  OCTO_CACHE     Set to 0 to disable the native executable cache
  OCTO_CACHE_DIR Directory for cached executables (default:
                  $XDG_CACHE_HOME/octo or $HOME/.cache/octo)
  OCTO_BACKEND   Native `build`/`run` backend: `llvm` (default) or `owned`
                  (opt-in S3 x86-64 slice; unsupported constructs error,
                  never fall back)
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
        "fmt" => cmd_fmt(&args[1..]),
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
    let (file, self_profile) = match parse_optional_file_with_profile("check", args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let (path, _) = match resolve_source_file("check", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    if self_profile {
        match load_and_check_profiled(&path) {
            Ok((_, profile)) => {
                report_self_profile(&profile);
                ExitCode::SUCCESS
            }
            Err(code) => code,
        }
    } else {
        match load_and_check(&path) {
            Ok(_) => ExitCode::SUCCESS,
            Err(code) => code,
        }
    }
}

/// Build target selected with `--target`; absence means the native target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BuildTarget {
    Wasm32,
}

fn parse_target(value: &str) -> Result<BuildTarget, String> {
    match value {
        "wasm32-unknown-unknown" | "wasm32" => Ok(BuildTarget::Wasm32),
        other => Err(format!(
            "unsupported target `{other}`; only `wasm32-unknown-unknown` is supported"
        )),
    }
}

/// Reject language features the freestanding wasm slice does not support:
/// host imports (extern declarations), the native Rust ABI, and modules with
/// no `export "C"` entry point.
fn validate_wasm_program(program: &Program) -> Result<(), String> {
    if let Some(extern_function) = program.externs.first() {
        return Err(format!(
            "external declaration `{}` is not supported with `--target wasm32-unknown-unknown`: freestanding wasm modules have zero imports",
            extern_function.name
        ));
    }
    if let Some(function) = program
        .functions
        .iter()
        .find(|function| function.export_abi.as_deref() == Some("Rust"))
    {
        return Err(format!(
            "`export \"Rust\"` function `{}` is not supported with `--target wasm32-unknown-unknown`; use `export \"C\"`",
            function.name
        ));
    }
    if !program
        .functions
        .iter()
        .any(|function| function.export_abi.as_deref() == Some("C"))
    {
        return Err(
            "`--target wasm32-unknown-unknown` requires at least one `export \"C\"` function"
                .to_string(),
        );
    }
    Ok(())
}

fn cmd_emit(args: &[String]) -> ExitCode {
    let mut file: Option<&str> = None;
    let mut emit_ll_flag = false;
    let mut library = false;
    let mut target: Option<BuildTarget> = None;
    let mut strip_checks: Option<StripChecksMode> = None;
    let mut mir_passes: Option<Vec<String>> = None;
    let mut self_profile = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--emit=ll" {
            emit_ll_flag = true;
        } else if arg == "--self-profile" {
            if self_profile {
                eprintln!("error: `--self-profile` specified more than once");
                return ExitCode::from(2);
            }
            self_profile = true;
        } else if arg == "--library" {
            library = true;
        } else if arg == "--strip-checks" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--strip-checks` requires a mode (`proved` or `all`)");
                return ExitCode::from(2);
            };
            if strip_checks.is_some() {
                eprintln!("error: `--strip-checks` specified more than once");
                return ExitCode::from(2);
            }
            match parse_strip_checks_mode(value) {
                Ok(mode) => strip_checks = Some(mode),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--mir-passes" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!(
                    "error: `--mir-passes` requires a comma-separated list (constant-folding, dead-code-elimination, proved-check-elimination)"
                );
                return ExitCode::from(2);
            };
            if mir_passes.is_some() {
                eprintln!("error: `--mir-passes` specified more than once");
                return ExitCode::from(2);
            }
            match parse_mir_passes(value) {
                Ok(names) => mir_passes = Some(names),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--target" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--target` requires a value");
                return ExitCode::from(2);
            };
            if target.is_some() {
                eprintln!("error: `--target` specified more than once");
                return ExitCode::from(2);
            }
            match parse_target(value) {
                Ok(parsed) => target = Some(parsed),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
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

    let (path, _) = match resolve_source_file("emit", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    if !emit_ll_flag {
        eprintln!("error: `emit` requires `--emit=ll`");
        return ExitCode::from(2);
    }
    if target == Some(BuildTarget::Wasm32) && !library {
        eprintln!(
            "error: `--target wasm32-unknown-unknown` requires `--library` (only library modules are supported for wasm)"
        );
        return ExitCode::from(2);
    }

    match load_and_check_stripping_profiled(&path, strip_checks, mir_passes.as_deref()) {
        Ok((program, removed, mut profile, pass_steps)) => {
            report_strip(strip_checks, removed);
            report_mir_passes(mir_passes.as_deref(), &pass_steps);
            if target == Some(BuildTarget::Wasm32) {
                if let Err(message) = validate_wasm_program(&program) {
                    eprintln!("error: {message}");
                    return ExitCode::from(1);
                }
            }
            let started = Instant::now();
            let output = if target == Some(BuildTarget::Wasm32) {
                emit_wasm_library_ll(&program)
            } else if library {
                emit_library_ll(&program)
            } else {
                emit_ll(&program)
            };
            profile.emit_ll = started.elapsed();
            if self_profile {
                report_self_profile(&profile);
            }
            print!("{output}");
            ExitCode::SUCCESS
        }
        Err(code) => code,
    }
}

fn cmd_fmt(args: &[String]) -> ExitCode {
    let mut check = false;
    let mut file: Option<&str> = None;
    for arg in args {
        let arg = arg.as_str();
        if arg == "--check" {
            if check {
                eprintln!("error: `--check` specified more than once");
                return ExitCode::from(2);
            }
            check = true;
        } else if arg.starts_with('-') {
            eprintln!("error: unknown option `{arg}`");
            return ExitCode::from(2);
        } else if file.is_some() {
            eprintln!("error: unexpected extra argument `{arg}`");
            return ExitCode::from(2);
        } else {
            file = Some(arg);
        }
    }
    let (path, _) = match resolve_source_file("fmt", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    let source = match read_source(&path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let formatted = match formatter::format_source(&source) {
        Ok(formatted) => formatted,
        Err(diagnostic) => {
            eprint!("{}", diagnostic.render(&path));
            return ExitCode::from(1);
        }
    };
    if formatted == source {
        return ExitCode::SUCCESS;
    }
    if check {
        eprintln!("error: `{path}` is not formatted; run `octo fmt {path}`");
        return ExitCode::from(1);
    }
    if let Err(error) = std::fs::write(&path, formatted) {
        eprintln!("error: cannot write `{path}`: {error}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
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
    let file = match single_optional_file_arg("trace", args) {
        Ok(file) => file,
        Err(code) => return code,
    };
    let (path, _) = match resolve_source_file("trace", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    let program = match load_and_check(&path) {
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

/// Parse `test <file> [-k <text>] [--list]`, in any option order.
fn parse_test_args(args: &[String]) -> Result<(Option<&str>, Option<&str>, bool, bool), ExitCode> {
    let mut file: Option<&str> = None;
    let mut filter: Option<&str> = None;
    let mut list = false;
    let mut native = false;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "-k" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `-k` requires a text value");
                return Err(ExitCode::from(2));
            };
            if filter.is_some() {
                eprintln!("error: `-k` specified more than once");
                return Err(ExitCode::from(2));
            }
            filter = Some(value.as_str());
        } else if arg == "--list" {
            if list {
                eprintln!("error: `--list` specified more than once");
                return Err(ExitCode::from(2));
            }
            list = true;
        } else if arg == "--native" {
            if native {
                eprintln!("error: `--native` specified more than once");
                return Err(ExitCode::from(2));
            }
            native = true;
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
    Ok((file, filter, list, native))
}

fn cmd_test(args: &[String]) -> ExitCode {
    let (file, filter, list, native) = match parse_test_args(args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let (path, _) = match resolve_source_file("test", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    let program = match load_and_check(&path) {
        Ok(program) => program,
        Err(code) => return code,
    };
    let selected: Vec<&octo_compiler::mir::TestDef> = program
        .tests
        .iter()
        .filter(|test| filter.is_none_or(|text| test.name.contains(text)))
        .collect();
    if let Some(text) = filter
        && selected.is_empty()
    {
        eprintln!("error: no tests match filter `{text}`");
        return ExitCode::from(2);
    }
    if list {
        for test in &selected {
            println!("{}", test.name);
        }
        return ExitCode::SUCCESS;
    }
    if native {
        return run_native_tests(&program, &selected);
    }
    let total = selected.len();
    let mut failed = 0usize;
    for test in &selected {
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

fn run_native_tests(program: &Program, tests: &[&octo_compiler::mir::TestDef]) -> ExitCode {
    let backend = match selected_backend() {
        Ok(backend) => backend,
        Err(code) => return code,
    };
    let total = tests.len();
    let mut failed = 0usize;
    for test in tests {
        let mut test_program = program.clone();
        test_program.main = test.function;
        let exe = match compile_native_test_exe(&test_program, backend) {
            Ok(exe) => exe,
            Err(code) => return code,
        };
        let output = Command::new(&exe).output();
        let _ = std::fs::remove_file(&exe);
        let output = match output {
            Ok(output) => output,
            Err(error) => {
                eprintln!("error: failed to run native test `{}`: {error}", test.name);
                return ExitCode::from(1);
            }
        };
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr.trim_end();
        if output.status.success() && reason.is_empty() {
            println!("test {} ... ok", test.name);
        } else {
            failed += 1;
            let reason = if reason.is_empty() {
                format!(
                    "runtime error: exit code {}",
                    output.status.code().unwrap_or(1)
                )
            } else {
                reason.to_string()
            };
            println!("test {} ... FAILED: {reason}", test.name);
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

fn compile_native_test_exe(program: &Program, backend: BackendKind) -> Result<PathBuf, ExitCode> {
    let exe = temp_exe_path();
    let separate_modules = code_module_names(program).len() > 1;
    let result = if backend == BackendKind::OwnedX86_64 {
        let profile = TargetProfile::native();
        if separate_modules {
            let modules = owned_modules(program)?;
            driver::compile_owned_modules_to_exe_uncached(&modules, &exe, profile)
        } else {
            let assembly = owned_assembly(program)?;
            driver::compile_asm_to_exe_with_profile(&assembly, &exe, profile)
        }
    } else if separate_modules {
        let modules = emit_modules_ll(program);
        driver::compile_modules_to_exe_uncached(&modules, &exe)
    } else {
        driver::compile_ll_to_exe(&emit_ll(program), &exe)
    };
    match result {
        Ok(()) => Ok(exe),
        Err(message) => {
            let _ = std::fs::remove_file(&exe);
            eprintln!("error: {message}");
            Err(ExitCode::from(1))
        }
    }
}

fn cmd_prove(args: &[String]) -> ExitCode {
    let file = match single_optional_file_arg("prove", args) {
        Ok(file) => file,
        Err(code) => return code,
    };
    let (path, _) = match resolve_source_file("prove", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    let source = match read_source(&path) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let hir = match compile_to_hir(&source, &path) {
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
    let mut rust_crate: Option<PathBuf> = None;
    let mut target: Option<BuildTarget> = None;
    let mut strip_checks: Option<StripChecksMode> = None;
    let mut mir_passes: Option<Vec<String>> = None;
    let mut opt: Option<OptLevel> = None;
    let mut cpu: Option<CpuProfile> = None;
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        if arg == "--library" {
            library = true;
        } else if arg == "--strip-checks" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--strip-checks` requires a mode (`proved` or `all`)");
                return ExitCode::from(2);
            };
            if strip_checks.is_some() {
                eprintln!("error: `--strip-checks` specified more than once");
                return ExitCode::from(2);
            }
            match parse_strip_checks_mode(value) {
                Ok(mode) => strip_checks = Some(mode),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--mir-passes" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!(
                    "error: `--mir-passes` requires a comma-separated list (constant-folding, dead-code-elimination, proved-check-elimination)"
                );
                return ExitCode::from(2);
            };
            if mir_passes.is_some() {
                eprintln!("error: `--mir-passes` specified more than once");
                return ExitCode::from(2);
            }
            match parse_mir_passes(value) {
                Ok(names) => mir_passes = Some(names),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--opt" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--opt` requires a level (`0`-`3`, `s`, or `z`)");
                return ExitCode::from(2);
            };
            if opt.is_some() {
                eprintln!("error: `--opt` specified more than once");
                return ExitCode::from(2);
            }
            match OptLevel::parse(value) {
                Ok(level) => opt = Some(level),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--cpu" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--cpu` requires a profile");
                return ExitCode::from(2);
            };
            if cpu.is_some() {
                eprintln!("error: `--cpu` specified more than once");
                return ExitCode::from(2);
            }
            match CpuProfile::parse(value) {
                Ok(profile) => cpu = Some(profile),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--target" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--target` requires a value");
                return ExitCode::from(2);
            };
            if target.is_some() {
                eprintln!("error: `--target` specified more than once");
                return ExitCode::from(2);
            }
            match parse_target(value) {
                Ok(parsed) => target = Some(parsed),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(2);
                }
            }
        } else if arg == "--rust-crate" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--rust-crate` requires a directory path");
                return ExitCode::from(2);
            };
            if rust_crate.is_some() {
                eprintln!("error: `--rust-crate` specified more than once");
                return ExitCode::from(2);
            }
            rust_crate = Some(PathBuf::from(value));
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

    let target_kind = if target == Some(BuildTarget::Wasm32) {
        TargetKind::Wasm32
    } else {
        TargetKind::Native
    };
    let profile = match resolve_profile(target_kind, opt, cpu) {
        Ok(profile) => profile,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::from(2);
        }
    };
    let backend = match selected_backend() {
        Ok(backend) => backend,
        Err(code) => return code,
    };
    if backend == BackendKind::OwnedX86_64 && target == Some(BuildTarget::Wasm32) {
        return reject_owned_unsupported("wasm32 targets");
    }
    let (path, manifest) = match resolve_source_file("build", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    if target == Some(BuildTarget::Wasm32) {
        if rust_crate.is_some() {
            eprintln!(
                "error: `--rust-crate` cannot be combined with `--target wasm32-unknown-unknown`"
            );
            return ExitCode::from(2);
        }
        if !library {
            eprintln!(
                "error: `--target wasm32-unknown-unknown` requires `--library` (only library modules are supported for wasm)"
            );
            return ExitCode::from(2);
        }
    }
    if rust_crate.is_some() {
        if output.is_some() {
            eprintln!(
                "error: `--rust-crate` writes the archive inside the crate directory; do not combine with `-o`"
            );
            return ExitCode::from(2);
        }
        library = true;
    }
    if library && !links.is_empty() {
        eprintln!(
            "error: `--library` cannot be combined with `--link`; link octo libraries and the host runtime into the Rust host instead"
        );
        return ExitCode::from(2);
    }
    let stem = match &manifest {
        Some(manifest) => manifest.name.clone(),
        None => std::path::Path::new(&path)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "octo".to_string()),
    };
    let output = match output {
        Some(output) => output,
        None if target == Some(BuildTarget::Wasm32) => PathBuf::from(format!("{stem}.wasm")),
        None if library => PathBuf::from(format!("lib{stem}.a")),
        None if manifest.is_some() => PathBuf::from(&stem),
        None => PathBuf::from("a.out"),
    };

    let (program, removed, pass_steps) =
        match load_and_check_stripping_profiled(&path, strip_checks, mir_passes.as_deref()) {
            Ok((program, removed, _, pass_steps)) => (program, removed, pass_steps),
            Err(code) => return code,
        };
    report_strip(strip_checks, removed);
    report_mir_passes(mir_passes.as_deref(), &pass_steps);
    if backend == BackendKind::OwnedX86_64 {
        if let Some(crate_dir) = rust_crate.as_deref() {
            let crate_stem = match &manifest {
                Some(manifest) => manifest.name.clone(),
                None => std::path::Path::new(&path)
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "library".to_string()),
            };
            return build_rust_crate(&program, &crate_stem, crate_dir, profile, backend);
        }
        let separate_modules = code_module_names(&program).len() > 1;
        let result = if separate_modules {
            if library {
                match owned_library_modules(&program) {
                    Ok(modules) => driver::compile_owned_modules_to_library_with_profile(
                        &modules, &output, profile,
                    ),
                    Err(code) => return code,
                }
            } else {
                match owned_modules(&program) {
                    Ok(modules) if links.is_empty() => {
                        driver::compile_owned_modules_to_exe_with_profile(
                            &modules, &output, profile,
                        )
                    }
                    Ok(modules) => driver::compile_owned_modules_to_exe_with_links_profile(
                        &modules, &output, &links, profile,
                    ),
                    Err(code) => return code,
                }
            }
        } else {
            match if library {
                owned_library_assembly(&program)
            } else {
                owned_assembly(&program)
            } {
                Ok(assembly) if library => {
                    driver::compile_owned_asm_to_library_with_profile(&assembly, &output, profile)
                }
                Ok(assembly) if links.is_empty() => {
                    driver::compile_owned_asm_to_exe_with_profile(&assembly, &output, profile)
                }
                Ok(assembly) => driver::compile_asm_to_exe_with_links_profile(
                    &assembly, &output, &links, profile,
                ),
                Err(code) => return code,
            }
        };
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(1)
            }
        };
    }
    if let Some(crate_dir) = rust_crate {
        let crate_stem = match &manifest {
            Some(manifest) => manifest.name.clone(),
            None => std::path::Path::new(&path)
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_else(|| "library".to_string()),
        };
        return build_rust_crate(&program, &crate_stem, &crate_dir, profile, backend);
    }
    if target == Some(BuildTarget::Wasm32) {
        if let Err(message) = validate_wasm_program(&program) {
            eprintln!("error: {message}");
            return ExitCode::from(1);
        }
        let result = if code_module_names(&program).len() > 1 {
            let modules = emit_wasm_library_modules_ll(&program);
            driver::compile_modules_to_wasm_library_with_profile(&modules, &output, profile)
        } else {
            let ir = emit_wasm_library_ll(&program);
            driver::compile_ll_to_wasm_library_with_profile(&ir, &output, profile)
        };
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("error: {message}");
                ExitCode::from(1)
            }
        };
    }
    let result = if library {
        if code_module_names(&program).len() > 1 {
            let modules = emit_library_modules_ll(&program);
            driver::compile_modules_to_library_with_profile(&modules, &output, profile)
        } else {
            let ir = emit_library_ll(&program);
            driver::compile_ll_to_library_with_profile(&ir, &output, profile)
        }
    } else if code_module_names(&program).len() > 1 {
        let modules = emit_modules_ll(&program);
        driver::compile_modules_to_exe_with_links_profile(&modules, &output, &links, profile)
    } else {
        let ir = emit_ll(&program);
        driver::compile_ll_to_exe_with_links_profile(&ir, &output, &links, profile)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(1)
        }
    }
}

fn build_rust_crate(
    program: &Program,
    stem: &str,
    crate_dir: &std::path::Path,
    profile: TargetProfile,
    backend: BackendKind,
) -> ExitCode {
    let generated = match generate_rust_crate(program, stem) {
        Ok(generated) => generated,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::from(1);
        }
    };
    let lib_dir = crate_dir.join("lib");
    let src_dir = crate_dir.join("src");
    if let Err(error) =
        std::fs::create_dir_all(&lib_dir).and_then(|()| std::fs::create_dir_all(&src_dir))
    {
        eprintln!(
            "error: cannot create crate directory `{}`: {error}",
            crate_dir.display()
        );
        return ExitCode::from(1);
    }
    let archive = lib_dir.join(generated.archive_file_name());
    let archive_result = if backend == BackendKind::OwnedX86_64 {
        if code_module_names(program).len() > 1 {
            match owned_library_modules(program) {
                Ok(modules) => driver::compile_owned_modules_to_library_with_profile(
                    &modules, &archive, profile,
                ),
                Err(code) => return code,
            }
        } else {
            match owned_library_assembly(program) {
                Ok(assembly) => {
                    driver::compile_owned_asm_to_library_with_profile(&assembly, &archive, profile)
                }
                Err(code) => return code,
            }
        }
    } else if code_module_names(program).len() > 1 {
        let modules = emit_library_modules_ll(program);
        driver::compile_modules_to_library_with_profile(&modules, &archive, profile)
    } else {
        let ir = emit_library_ll(program);
        driver::compile_ll_to_library_with_profile(&ir, &archive, profile)
    };
    if let Err(message) = archive_result {
        eprintln!("error: {message}");
        return ExitCode::from(1);
    }
    if let Err(message) = driver::write_host_runtime(&lib_dir.join("libocto_runtime_host.a")) {
        eprintln!("error: {message}");
        return ExitCode::from(1);
    }
    let files = [
        ("Cargo.toml", &generated.cargo_toml),
        ("build.rs", &generated.build_rs),
        ("src/lib.rs", &generated.lib_rs),
    ];
    for (relative, contents) in files {
        let path = crate_dir.join(relative);
        if let Err(error) = std::fs::write(&path, contents) {
            eprintln!("error: cannot write `{}`: {error}", path.display());
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}

fn cmd_run(args: &[String]) -> ExitCode {
    let (file, links, strip_checks, profile, mir_passes) = match parse_run_args(args) {
        Ok(parsed) => parsed,
        Err(code) => return code,
    };
    let backend = match selected_backend() {
        Ok(backend) => backend,
        Err(code) => return code,
    };
    let (path, _) = match resolve_source_file("run", file) {
        Ok(resolved) => resolved,
        Err(code) => return code,
    };
    let (program, removed, pass_steps) =
        match load_and_check_stripping_profiled(&path, strip_checks, mir_passes.as_deref()) {
            Ok((program, removed, _, pass_steps)) => (program, removed, pass_steps),
            Err(code) => return code,
        };
    report_strip(strip_checks, removed);
    report_mir_passes(mir_passes.as_deref(), &pass_steps);
    if backend == BackendKind::OwnedX86_64 {
        let separate_modules = code_module_names(&program).len() > 1;
        let modules = if separate_modules {
            match owned_modules(&program) {
                Ok(modules) => Some(modules),
                Err(code) => return code,
            }
        } else {
            None
        };
        let assembly = if separate_modules {
            None
        } else {
            match owned_assembly(&program) {
                Ok(assembly) => Some(assembly),
                Err(code) => return code,
            }
        };
        let (exe, temporary) = if !links.is_empty() {
            let exe = temp_exe_path();
            let result = match (&modules, &assembly) {
                (Some(modules), _) => driver::compile_owned_modules_to_exe_with_links_profile(
                    modules, &exe, &links, profile,
                ),
                (None, Some(assembly)) => {
                    driver::compile_asm_to_exe_with_links_profile(assembly, &exe, &links, profile)
                }
                _ => unreachable!("owned run has modules or assembly"),
            };
            if let Err(message) = result {
                eprintln!("error: {message}");
                let _ = std::fs::remove_file(&exe);
                return ExitCode::from(1);
            }
            (exe, true)
        } else {
            let cached = match (&modules, &assembly) {
                (Some(modules), _) => {
                    driver::cached_owned_module_exe_with_profile(modules, profile)
                }
                (None, Some(assembly)) => driver::cached_owned_exe_with_profile(assembly, profile),
                _ => unreachable!("owned run has modules or assembly"),
            };
            let cached = match cached {
                Ok(cached) => cached,
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::from(1);
                }
            };
            let (exe, temporary) = match cached {
                Some(path) => (path, false),
                None => (temp_exe_path(), true),
            };
            if temporary {
                let result = match (&modules, &assembly) {
                    (Some(modules), _) => {
                        driver::compile_owned_modules_to_exe_with_profile(modules, &exe, profile)
                    }
                    (None, Some(assembly)) => {
                        driver::compile_asm_to_exe_with_profile(assembly, &exe, profile)
                    }
                    _ => unreachable!("owned run has modules or assembly"),
                };
                if let Err(message) = result {
                    eprintln!("error: {message}");
                    let _ = std::fs::remove_file(&exe);
                    return ExitCode::from(1);
                }
            }
            (exe, temporary)
        };
        return run_executable(&exe, temporary);
    }
    let separate_modules = code_module_names(&program).len() > 1;
    let modules = if separate_modules {
        emit_modules_ll(&program)
    } else {
        Vec::new()
    };
    let ir = if separate_modules {
        None
    } else {
        Some(emit_ll(&program))
    };
    // Native `run` without `--link` executes the cached executable directly on
    // a cache hit (D030/D110); linked builds keep the temporary-file path.
    let cached = if links.is_empty() {
        let result = match &ir {
            Some(ir) => driver::cached_exe_with_profile(ir, profile),
            None => driver::cached_module_exe_with_profile(&modules, profile),
        };
        match result {
            Ok(cached) => cached,
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::from(1);
            }
        }
    } else {
        None
    };
    let (exe, temporary) = match cached {
        Some(path) => (path, false),
        None => (temp_exe_path(), true),
    };
    if temporary {
        let result = match &ir {
            Some(ir) => driver::compile_ll_to_exe_with_links_profile(ir, &exe, &links, profile),
            None => {
                driver::compile_modules_to_exe_with_links_profile(&modules, &exe, &links, profile)
            }
        };
        if let Err(message) = result {
            eprintln!("error: {message}");
            let _ = std::fs::remove_file(&exe);
            return ExitCode::from(1);
        }
    }
    run_executable(&exe, temporary)
}

fn run_executable(exe: &Path, temporary: bool) -> ExitCode {
    let status = Command::new(exe).status();
    if temporary {
        let _ = std::fs::remove_file(exe);
    }
    match status {
        Ok(status) => ExitCode::from(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1)),
        Err(error) => {
            eprintln!("error: failed to run `{}`: {error}", exe.display());
            ExitCode::from(1)
        }
    }
}

fn selected_backend() -> Result<BackendKind, ExitCode> {
    driver::backend_from_env().map_err(|message| {
        eprintln!("error: {message}");
        ExitCode::from(2)
    })
}

fn reject_owned_unsupported(what: &str) -> ExitCode {
    eprintln!(
        "error: OCTO_BACKEND=owned (S3 x86-64 slice) does not support {what}; unset OCTO_BACKEND or set `llvm` for the default pipeline"
    );
    ExitCode::from(2)
}

fn owned_assembly(program: &Program) -> Result<String, ExitCode> {
    owned_assembly_result(x86_64::lower(program))
}

fn owned_library_assembly(program: &Program) -> Result<String, ExitCode> {
    owned_assembly_result(x86_64::lower_library(program))
}

fn owned_modules(program: &Program) -> Result<Vec<(String, String, String, String)>, ExitCode> {
    owned_assembly_result(emit_modules_owned(program))
}

fn owned_library_modules(
    program: &Program,
) -> Result<Vec<(String, String, String, String)>, ExitCode> {
    owned_assembly_result(emit_library_modules_owned(program))
}

fn owned_assembly_result<T>(result: Result<T, Vec<x86_64::Unsupported>>) -> Result<T, ExitCode> {
    result.map_err(|errors| {
        for error in errors {
            eprintln!("error: owned backend: {}", error.render());
        }
        ExitCode::from(1)
    })
}

/// Parse `run <file> [--link <archive>]... [--strip-checks <mode>] [--mir-passes <list>] [--opt <level>] [--cpu <profile>]`.
fn parse_run_args(
    args: &[String],
) -> Result<
    (
        Option<&str>,
        Vec<PathBuf>,
        Option<StripChecksMode>,
        TargetProfile,
        Option<Vec<String>>,
    ),
    ExitCode,
> {
    let mut file: Option<&str> = None;
    let mut links = Vec::new();
    let mut strip_checks: Option<StripChecksMode> = None;
    let mut mir_passes: Option<Vec<String>> = None;
    let mut opt: Option<OptLevel> = None;
    let mut cpu: Option<CpuProfile> = None;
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
        } else if arg == "--strip-checks" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--strip-checks` requires a mode (`proved` or `all`)");
                return Err(ExitCode::from(2));
            };
            if strip_checks.is_some() {
                eprintln!("error: `--strip-checks` specified more than once");
                return Err(ExitCode::from(2));
            }
            match parse_strip_checks_mode(value) {
                Ok(mode) => strip_checks = Some(mode),
                Err(message) => {
                    eprintln!("error: {message}");
                    return Err(ExitCode::from(2));
                }
            }
        } else if arg == "--mir-passes" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!(
                    "error: `--mir-passes` requires a comma-separated list (constant-folding, dead-code-elimination, proved-check-elimination)"
                );
                return Err(ExitCode::from(2));
            };
            if mir_passes.is_some() {
                eprintln!("error: `--mir-passes` specified more than once");
                return Err(ExitCode::from(2));
            }
            match parse_mir_passes(value) {
                Ok(names) => mir_passes = Some(names),
                Err(message) => {
                    eprintln!("error: {message}");
                    return Err(ExitCode::from(2));
                }
            }
        } else if arg == "--opt" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--opt` requires a level (`0`-`3`, `s`, or `z`)");
                return Err(ExitCode::from(2));
            };
            if opt.is_some() {
                eprintln!("error: `--opt` specified more than once");
                return Err(ExitCode::from(2));
            }
            match OptLevel::parse(value) {
                Ok(level) => opt = Some(level),
                Err(message) => {
                    eprintln!("error: {message}");
                    return Err(ExitCode::from(2));
                }
            }
        } else if arg == "--cpu" {
            index += 1;
            let Some(value) = args.get(index) else {
                eprintln!("error: `--cpu` requires a profile");
                return Err(ExitCode::from(2));
            };
            if cpu.is_some() {
                eprintln!("error: `--cpu` specified more than once");
                return Err(ExitCode::from(2));
            }
            match CpuProfile::parse(value) {
                Ok(profile) => cpu = Some(profile),
                Err(message) => {
                    eprintln!("error: {message}");
                    return Err(ExitCode::from(2));
                }
            }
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
    let profile = match resolve_profile(TargetKind::Native, opt, cpu) {
        Ok(profile) => profile,
        Err(message) => {
            eprintln!("error: {message}");
            return Err(ExitCode::from(2));
        }
    };
    Ok((file, links, strip_checks, profile, mir_passes))
}

fn resolve_profile(
    target: TargetKind,
    opt: Option<OptLevel>,
    cpu: Option<CpuProfile>,
) -> Result<TargetProfile, String> {
    let mut profile = TargetProfile::default_for(target);
    if let Some(opt) = opt {
        profile.opt = opt;
    }
    if let Some(cpu) = cpu {
        profile.cpu = cpu;
    }
    profile.validate()?;
    Ok(profile)
}

fn parse_strip_checks_mode(value: &str) -> Result<StripChecksMode, String> {
    match value {
        "proved" => Ok(StripChecksMode::Proved),
        "all" => Ok(StripChecksMode::All),
        other => Err(format!(
            "unknown --strip-checks mode `{other}` (expected `proved` or `all`)"
        )),
    }
}

/// Parse and validate a comma-separated explicit opt-in MIR pass list (D406).
fn parse_mir_passes(value: &str) -> Result<Vec<String>, String> {
    let names: Vec<String> = value
        .split(',')
        .map(|part| part.trim().to_string())
        .collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    pass::PassManager::from_names(&refs).map_err(|error| error.render())?;
    Ok(names)
}

fn report_strip(mode: Option<StripChecksMode>, removed: usize) {
    if let Some(mode) = mode {
        eprintln!(
            "note: --strip-checks={} removed {removed} runtime check(s)",
            mode.as_str()
        );
    }
}

fn report_mir_passes(passes: Option<&[String]>, steps: &[pass::PassStep]) {
    if let Some(names) = passes {
        let changed = steps.iter().filter(|step| step.changed).count();
        eprintln!(
            "note: --mir-passes={} ran {} pass(es) ({changed} changed)",
            names.join(","),
            steps.len()
        );
    }
}

/// Print measured compiler self-profile phase timings in a stable format
/// (D386; extended with the opt-in MIR pass phase in D406). Timings are
/// observations only and are not asserted by tests.
fn report_self_profile(profile: &CompileProfile) {
    eprintln!(
        "self-profile: front_resolve={:.3}ms borrow={:.3}ms lower={:.3}ms strip={:.3}ms mir_passes={:.3}ms emit_ll={:.3}ms total={:.3}ms",
        profile.front_resolve.as_secs_f64() * 1000.0,
        profile.borrow.as_secs_f64() * 1000.0,
        profile.lower.as_secs_f64() * 1000.0,
        profile.strip.as_secs_f64() * 1000.0,
        profile.mir_passes.as_secs_f64() * 1000.0,
        profile.emit_ll.as_secs_f64() * 1000.0,
        profile.total().as_secs_f64() * 1000.0,
    );
}

/// Parse an optional source file plus the implemented `--self-profile` flag.
fn parse_optional_file_with_profile<'a>(
    command: &str,
    args: &'a [String],
) -> Result<(Option<&'a str>, bool), ExitCode> {
    let mut file = None;
    let mut self_profile = false;
    for arg in args {
        let arg = arg.as_str();
        if arg == "--self-profile" {
            if self_profile {
                eprintln!("error: `--self-profile` specified more than once");
                return Err(ExitCode::from(2));
            }
            self_profile = true;
        } else if arg.starts_with('-') {
            eprintln!("error: unknown option `{arg}` for `{command}`");
            return Err(ExitCode::from(2));
        } else if file.is_some() {
            eprintln!("error: unexpected extra argument `{arg}`");
            return Err(ExitCode::from(2));
        } else {
            file = Some(arg);
        }
    }
    Ok((file, self_profile))
}

/// Parse a command that takes at most one source file and no other options.
fn single_optional_file_arg<'a>(
    _command: &str,
    args: &'a [String],
) -> Result<Option<&'a str>, ExitCode> {
    if args.is_empty() {
        return Ok(None);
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
    Ok(Some(&args[0]))
}

/// Resolve an explicit `<file>` or, when omitted, the `entry` from
/// `octo.toml` in the current directory (D033).
fn resolve_source_file(
    command: &str,
    file: Option<&str>,
) -> Result<(String, Option<manifest::Manifest>), ExitCode> {
    if let Some(file) = file {
        return Ok((file.to_string(), None));
    }
    match manifest::load_manifest() {
        Ok(Some(manifest)) => Ok((manifest.entry.clone(), Some(manifest))),
        Ok(None) => {
            eprintln!(
                "error: `{command}` requires a source file or an octo.toml with `[package] name` and `entry` in the current directory"
            );
            Err(ExitCode::from(2))
        }
        Err(message) => {
            eprintln!("error: {message}");
            Err(ExitCode::from(1))
        }
    }
}

fn read_source(path: &str) -> Result<String, ExitCode> {
    std::fs::read_to_string(path).map_err(|error| {
        eprintln!("error: cannot read `{path}`: {error}");
        ExitCode::from(1)
    })
}

fn load_and_check(path: &str) -> Result<Program, ExitCode> {
    load_and_check_stripping(path, None).map(|(program, _)| program)
}

fn load_and_check_profiled(path: &str) -> Result<(Program, CompileProfile), ExitCode> {
    let source = read_source(path)?;
    compile_to_mir_profiled(&source, path).map_err(|error| {
        eprint!("{}", error.render());
        ExitCode::from(1)
    })
}

fn load_and_check_stripping(
    path: &str,
    strip: Option<StripChecksMode>,
) -> Result<(Program, usize), ExitCode> {
    load_and_check_stripping_profiled(path, strip, None)
        .map(|(program, removed, _, _)| (program, removed))
}

fn load_and_check_stripping_profiled(
    path: &str,
    strip: Option<StripChecksMode>,
    mir_passes: Option<&[String]>,
) -> Result<(Program, usize, CompileProfile, Vec<pass::PassStep>), ExitCode> {
    let source = read_source(path)?;
    compile_to_mir_with_passes_profiled(&source, path, strip, mir_passes).map_err(|error| {
        eprint!("{}", error.render());
        ExitCode::from(1)
    })
}

fn temp_exe_path() -> PathBuf {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("octo-run-{}-{counter}", std::process::id()))
}
