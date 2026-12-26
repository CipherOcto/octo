//! `snake-dev`: snapshot refresh, derived counts, and documentation/fixture
//! audits for the snake repository (D105).

use std::process::ExitCode;

use snake_dev::{
    audit, check_counts, derive_facts, find_root, outline_file, refresh, write_counts,
};

const HELP: &str = "\
snake-dev — repository development helpers for snake

Usage:
  snake-dev refresh [--check]     Regenerate UI/LLVM snapshots (check only with --check)
  snake-dev counts [--check|--write]  Print derived counts; verify or rewrite the marked block in docs/handover.md
  snake-dev audit                 Check decision references, canonical document roles/forward-design sections, diagnostic codes, fixture layout, and counts
  snake-dev outline <file>        Print a deterministic source outline (declarations and signatures)
  snake-dev -h, --help            Show this help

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
