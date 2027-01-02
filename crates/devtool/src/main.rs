//! `octo-dev`: snapshot refresh, derived counts, and documentation/fixture
//! audits for the octo repository (D105).

use std::process::ExitCode;

use octo_dev::{
    audit, bench_compare, bench_save, callers_file, check_counts, deps_file, derive_facts,
    differential_file, differential_fuzz, differential_fuzz_range, differential_fuzz_replay,
    find_root, legality_evidence_file, legality_file, map_file, meta_eval_file, meta_manifest_file,
    outline_file, pass_dump_bless_file, pass_dump_file, plans_file, reaching_tests_file,
    reflect_file, refresh, show_file, write_counts, x86_64_file,
};

const HELP: &str = "\
octo-dev — repository development helpers for octo

Usage:
  octo-dev refresh [--check]     Regenerate UI/LLVM snapshots (check only with --check)
  octo-dev counts [--check|--write]  Print derived counts; verify or rewrite the marked block in docs/handover.md
  octo-dev audit                 Check decision references, canonical document roles/forward-design sections, diagnostic codes, fixture layout, and counts
  octo-dev outline <file>        Print a deterministic source outline (declarations and signatures)
  octo-dev map <file>            Print a deterministic module map (imports and declarations)
  octo-dev show <file> <name>    Print deterministic details for one top-level declaration
  octo-dev reflect <file>        Print the canonical C2.1 reflection schema dump for a source file
  octo-dev meta-eval <file> <expr> [--private] [--cached]  Evaluate a canonical octo-meta-expr-v1 expression against the file's reflection schema
  octo-dev meta-manifest <file> <position:expr>...  Build and dump the canonical expansion manifest from ordered splice requests
  octo-dev deps <file>           Print transitive imports in dependency order
  octo-dev callers <file> <name>  Print single-file syntactic call sites of a declaration
  octo-dev reaching-tests <file> <name>  Print declared tests that transitively call a declaration
  octo-dev legality <file>       Print deterministic V1 legality findings for a source file
  octo-dev legality-evidence <file>  Print V1 legality findings with proof-lite evidence
  octo-dev plans <file>          Print deterministic V2 plan recipes (default native profile)
  octo-dev pass-dump <file> [--bless]  Print deterministic canonical pass MIR/CFG/machine-IR dumps (or bless tests/pass snapshot)
  octo-dev x86-64 <file>         Print deterministic S3a owned x86-64 assembly for a scalar subset
  octo-dev differential <file>   Compare interpreter, LLVM, and owned x86-64 execution
  octo-dev differential-fuzz <seed|first-last> <cases>  Run deterministic seeded three-way differential cases
  octo-dev differential-fuzz --replay <token>  Replay one deterministic fuzz case by token
  octo-dev bench save <baseline> [fixture] [samples]  Measure and save a compiler self-profile baseline
  octo-dev bench compare <baseline> [fixture] [samples] [tolerance-pct]  Compare against a saved baseline (ratchet)
  octo-dev -h, --help            Show this help

Commands read the compiler library directly and write only inside this repository.
";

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
        "refresh" => cmd_refresh(&args[1..]),
        "counts" => cmd_counts(&args[1..]),
        "outline" => cmd_outline(&args[1..]),
        "map" => cmd_map(&args[1..]),
        "show" => cmd_show(&args[1..]),
        "reflect" => cmd_reflect(&args[1..]),
        "meta-eval" => cmd_meta_eval(&args[1..]),
        "meta-manifest" => cmd_meta_manifest(&args[1..]),
        "deps" => cmd_deps(&args[1..]),
        "callers" => cmd_callers(&args[1..]),
        "reaching-tests" => cmd_reaching_tests(&args[1..]),
        "legality" => cmd_legality(&args[1..]),
        "legality-evidence" => cmd_legality_evidence(&args[1..]),
        "plans" => cmd_plans(&args[1..]),
        "pass-dump" => cmd_pass_dump(&args[1..]),
        "x86-64" => cmd_x86_64(&args[1..]),
        "differential" => cmd_differential(&args[1..]),
        "differential-fuzz" => cmd_differential_fuzz(&args[1..]),
        "bench" => cmd_bench(&args[1..]),
        "audit" => {
            if args.len() > 1 {
                eprintln!("error: `audit` takes no arguments");
                return ExitCode::from(2);
            }
            let root = match find_root() {
                Ok(root) => root,
                Err(error) => {
                    eprintln!("error: {error}");
                    return ExitCode::from(1);
                }
            };
            let findings = audit(&root);
            if findings.is_empty() {
                ExitCode::SUCCESS
            } else {
                for finding in findings {
                    eprintln!("error: {finding}");
                }
                ExitCode::from(1)
            }
        }
        other => {
            eprintln!("error: unknown command `{other}`");
            eprintln!();
            eprint!("{HELP}");
            ExitCode::from(2)
        }
    }
}

fn cmd_outline(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `outline` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match outline_file(&root, &args[0]) {
        Ok(outline) => {
            print!("{outline}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_map(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `map` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match map_file(&root, &args[0]) {
        Ok(map) => {
            print!("{map}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_show(args: &[String]) -> ExitCode {
    if args.len() != 2 || args[0].starts_with('-') || args[1].starts_with('-') {
        eprintln!("error: `show` expects a source file and a declaration name");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match show_file(&root, &args[0], &args[1]) {
        Ok(shown) => {
            print!("{shown}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_reflect(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `reflect` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match reflect_file(&root, &args[0]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_meta_eval(args: &[String]) -> ExitCode {
    let mut private_declarations = false;
    let mut cached = false;
    let mut positional = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--private" => private_declarations = true,
            "--cached" => cached = true,
            other if other.starts_with('-') => {
                eprintln!("error: unknown `meta-eval` option `{other}`");
                return ExitCode::from(2);
            }
            other => positional.push(other),
        }
    }
    if positional.len() != 2 {
        eprintln!("error: `meta-eval` expects a source file and a canonical expression");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match meta_eval_file(
        &root,
        positional[0],
        positional[1],
        private_declarations,
        cached,
    ) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_meta_manifest(args: &[String]) -> ExitCode {
    if args.len() < 2 || args.iter().any(|arg| arg.starts_with('-')) {
        eprintln!(
            "error: `meta-manifest` expects a source file and one or more `<position>:<expression>` splice requests"
        );
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match meta_manifest_file(&root, &args[0], &args[1..]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_deps(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `deps` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match deps_file(&root, &args[0]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_callers(args: &[String]) -> ExitCode {
    if args.len() != 2 || args[0].starts_with('-') || args[1].starts_with('-') {
        eprintln!("error: `callers` expects a source file and a declaration name");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match callers_file(&root, &args[0], &args[1]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_reaching_tests(args: &[String]) -> ExitCode {
    if args.len() != 2 || args[0].starts_with('-') || args[1].starts_with('-') {
        eprintln!("error: `reaching-tests` expects a source file and a declaration name");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match reaching_tests_file(&root, &args[0], &args[1]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_legality(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `legality` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match legality_file(&root, &args[0]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_legality_evidence(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `legality-evidence` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match legality_evidence_file(&root, &args[0]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_plans(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `plans` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match plans_file(&root, &args[0]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_pass_dump(args: &[String]) -> ExitCode {
    let (target, bless) = match args {
        [target] if !target.starts_with('-') => (target.as_str(), false),
        [target, flag] if !target.starts_with('-') && flag == "--bless" => (target.as_str(), true),
        _ => {
            eprintln!("error: `pass-dump` expects <file> or <file> --bless");
            return ExitCode::from(2);
        }
    };
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    let result = if bless {
        pass_dump_bless_file(&root, target)
    } else {
        pass_dump_file(&root, target)
    };
    match result {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_x86_64(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `x86-64` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match x86_64_file(&root, &args[0]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_differential(args: &[String]) -> ExitCode {
    if args.len() != 1 || args[0].starts_with('-') {
        eprintln!("error: `differential` expects exactly one source file");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match differential_file(&root, &args[0]) {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_differential_fuzz(args: &[String]) -> ExitCode {
    let result = if args.len() == 2 && args[0] == "--replay" && !args[1].starts_with('-') {
        differential_fuzz_replay(&args[1])
    } else if args.len() == 2 && !args[0].starts_with('-') && !args[1].starts_with('-') {
        let cases = match args[1].parse::<u32>() {
            Ok(cases) if cases > 0 => cases,
            _ => {
                eprintln!("error: invalid case count `{}`", args[1]);
                return ExitCode::from(2);
            }
        };
        match args[0].split_once('-') {
            Some((first, last)) => match (first.parse::<u64>(), last.parse::<u64>()) {
                (Ok(first_seed), Ok(last_seed)) if first_seed <= last_seed => {
                    differential_fuzz_range(first_seed, last_seed, cases)
                }
                _ => {
                    eprintln!(
                        "error: invalid seed range `{}` (expected `first-last` with first <= last)",
                        args[0]
                    );
                    return ExitCode::from(2);
                }
            },
            None => match args[0].parse::<u64>() {
                Ok(seed) => differential_fuzz(seed, cases),
                Err(_) => {
                    eprintln!("error: invalid seed `{}`", args[0]);
                    return ExitCode::from(2);
                }
            },
        }
    } else {
        eprintln!(
            "error: `differential-fuzz` expects `<seed|first-last> <cases>` or `--replay <token>`"
        );
        return ExitCode::from(2);
    };
    match result {
        Ok(result) => {
            print!("{}", result.report);
            if result.failures == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_bench(args: &[String]) -> ExitCode {
    const DEFAULT_FIXTURE: &str = "examples/fib.octo";
    const DEFAULT_SAMPLES: usize = 9;
    const DEFAULT_TOLERANCE: f64 = 10.0;
    let Some(sub) = args.first() else {
        eprintln!(
            "error: `bench` expects `save <baseline> [fixture] [samples]` or `compare <baseline> [fixture] [samples] [tolerance-pct]`"
        );
        return ExitCode::from(2);
    };
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match sub.as_str() {
        "save" => {
            if args.len() < 2 || args.len() > 4 || args[1].starts_with('-') {
                eprintln!("error: `bench save` expects `<baseline> [fixture] [samples]`");
                return ExitCode::from(2);
            }
            let baseline = &args[1];
            let fixture = args.get(2).map(String::as_str).unwrap_or(DEFAULT_FIXTURE);
            if fixture.starts_with('-') {
                eprintln!("error: invalid fixture `{fixture}`");
                return ExitCode::from(2);
            }
            let samples = match args.get(3) {
                Some(raw) => match raw.parse::<usize>() {
                    Ok(value) if value > 0 => value,
                    _ => {
                        eprintln!("error: invalid sample count `{raw}`");
                        return ExitCode::from(2);
                    }
                },
                None => DEFAULT_SAMPLES,
            };
            match bench_save(&root, baseline, fixture, samples) {
                Ok(report) => {
                    print!("{report}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::from(1)
                }
            }
        }
        "compare" => {
            if args.len() < 2 || args.len() > 5 || args[1].starts_with('-') {
                eprintln!(
                    "error: `bench compare` expects `<baseline> [fixture] [samples] [tolerance-pct]`"
                );
                return ExitCode::from(2);
            }
            let baseline = &args[1];
            let fixture = args.get(2).map(String::as_str).unwrap_or(DEFAULT_FIXTURE);
            if fixture.starts_with('-') {
                eprintln!("error: invalid fixture `{fixture}`");
                return ExitCode::from(2);
            }
            let samples = match args.get(3) {
                Some(raw) => match raw.parse::<usize>() {
                    Ok(value) if value > 0 => value,
                    _ => {
                        eprintln!("error: invalid sample count `{raw}`");
                        return ExitCode::from(2);
                    }
                },
                None => DEFAULT_SAMPLES,
            };
            let tolerance = match args.get(4) {
                Some(raw) => match raw.parse::<f64>() {
                    Ok(value) if value.is_finite() && value >= 0.0 => value,
                    _ => {
                        eprintln!("error: invalid tolerance `{raw}`");
                        return ExitCode::from(2);
                    }
                },
                None => DEFAULT_TOLERANCE,
            };
            match bench_compare(&root, baseline, fixture, samples, tolerance) {
                Ok((report, regressed)) => {
                    print!("{report}");
                    if regressed {
                        ExitCode::from(1)
                    } else {
                        ExitCode::SUCCESS
                    }
                }
                Err(error) => {
                    eprintln!("error: {error}");
                    ExitCode::from(1)
                }
            }
        }
        other => {
            eprintln!("error: unknown bench subcommand `{other}`");
            ExitCode::from(2)
        }
    }
}

fn cmd_refresh(args: &[String]) -> ExitCode {
    let mut check = false;
    for arg in args {
        if arg == "--check" {
            if check {
                eprintln!("error: `--check` specified more than once");
                return ExitCode::from(2);
            }
            check = true;
        } else {
            eprintln!("error: unknown option `{arg}`");
            return ExitCode::from(2);
        }
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    match refresh(&root, check) {
        Ok(changed) => {
            for path in &changed {
                if check {
                    println!("stale {path}");
                } else {
                    println!("updated {path}");
                }
            }
            if check && !changed.is_empty() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}

fn cmd_counts(args: &[String]) -> ExitCode {
    let mut check = false;
    let mut write = false;
    for arg in args {
        match arg.as_str() {
            "--check" => {
                if check {
                    eprintln!("error: `--check` specified more than once");
                    return ExitCode::from(2);
                }
                check = true;
            }
            "--write" => {
                if write {
                    eprintln!("error: `--write` specified more than once");
                    return ExitCode::from(2);
                }
                write = true;
            }
            other => {
                eprintln!("error: unknown option `{other}`");
                return ExitCode::from(2);
            }
        }
    }
    if check && write {
        eprintln!("error: `--check` and `--write` cannot be combined");
        return ExitCode::from(2);
    }
    let root = match find_root() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(1);
        }
    };
    if check {
        return match check_counts(&root) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::from(1)
            }
        };
    }
    if write {
        return match write_counts(&root) {
            Ok(true) => {
                println!("updated docs/handover.md");
                ExitCode::SUCCESS
            }
            Ok(false) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::from(1)
            }
        };
    }
    match derive_facts(&root) {
        Ok(facts) => {
            for (name, count) in facts {
                println!("{name}: {count}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(1)
        }
    }
}
