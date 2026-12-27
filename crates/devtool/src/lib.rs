//! Development-side helpers for the snake repository (D105).
//!
//! This crate is deliberately independent of the `snake` CLI surface: it reads
//! the tree, runs the compiler library to refresh derived snapshots, derives
//! fixture counts, and audits documentation/fixture invariants. All logic is
//! std + `snake-compiler`; no third-party dependencies are added.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use snake_compiler::ast::{self, BinOp, Expr, TypeAnn, TypeAnnKind, UnaryOp};
use snake_compiler::{
    compile_to_mir, emit_library_ll, emit_ll, emit_wasm_library_ll, lexer, parser,
};

/// Marker that opens the generated counts block in `docs/handover.md`.
pub const COUNTS_BEGIN: &str = "<!-- snake-dev counts begin -->";
/// Marker that closes the generated counts block in `docs/handover.md`.
pub const COUNTS_END: &str = "<!-- snake-dev counts end -->";

/// Canonical document roles and their required exact banner lines (D124).
pub const CANONICAL_DOC_ROLES: &[(&str, &str)] = &[
    (
        "AGENTS.md",
        "> **Canonical role:** repository rules, canonical-document contract, and invariant summaries.",
    ),
    (
        "README.md",
        "> **Canonical role:** overview, quick start, and repository map (no decision changelog or measured totals).",
    ),
    (
        "docs/handover.md",
        "> **Canonical role:** current state, derived counts, pitfalls, immediate next slice, and host environment (no milestone archive or roadmap duplication).",
    ),
    (
        "docs/design.md",
        "> **Canonical role:** current language semantics, ABI, pipeline, and non-goals (no implementation-status history or measured totals).",
    ),
    (
        "docs/forward-design.md",
        "> **Canonical role:** research-backed forward-engineering directions, staging, and acceptance criteria for gated epics (design-only; no authorized semantics or implementation).",
    ),
    (
        "docs/plan.md",
        "> **Canonical role:** milestone history, exit criteria, and forward roadmap (no per-decision rationale, test inventories, or measured totals).",
    ),
    (
        "docs/decisions.md",
        "> **Canonical role:** decision rationale and decision history (the only home for per-decision details and historical verification).",
    ),
    (
        "docs/ci-matrix.md",
        "> **Canonical role:** Clang/LLVM gate command, supported environments, and current measured matrix (no per-slice diary or duplicated suite totals).",
    ),
    (
        "docs/benchmarks.md",
        "> **Canonical role:** measured development-loop timings only (no counts, decisions, or roadmap).",
    ),
];

/// Suite-total labels that belong only in the generated handover counts block.
const SUITE_TOTAL_LABELS: &[&str] = &[
    "compiler unit tests",
    "UI cases",
    "run cases",
    "oracle cases",
    "trace cases",
    "prove cases",
    "wasm C exports",
];

/// The repository root, found by walking up from the current directory.
pub fn find_root() -> Result<PathBuf, String> {
    let mut dir = std::env::current_dir().map_err(|e| format!("cannot read current dir: {e}"))?;
    loop {
        if dir.join("Cargo.toml").is_file()
            && dir.join("crates/compiler").is_dir()
            && dir.join("tests/ui").is_dir()
        {
            return Ok(dir);
        }
        if !dir.pop() {
            break;
        }
    }
    Err("could not find the snake repository root (run from inside the workspace)".to_string())
}

#[derive(Clone, Copy)]
enum SnapshotMode {
    Executable,
    Library,
    WasmLibrary,
}

struct SnapshotTask {
    rel_path: String,
    input: String,
    mode: SnapshotMode,
    expect_error: bool,
}

/// Refresh derived snapshot files; returns the relative paths that changed or
/// are stale (`check` never writes).
pub fn refresh(root: &Path, check: bool) -> Result<Vec<String>, String> {
    let tasks = snapshot_tasks(root)?;
    let mut changed = Vec::new();
    for task in tasks {
        let expected = render_snapshot(root, &task)?;
        let path = root.join(&task.rel_path);
        let existing = fs::read_to_string(&path).ok();
        if existing.as_deref() == Some(expected.as_str()) {
            continue;
        }
        if check {
            changed.push(task.rel_path);
        } else {
            fs::write(&path, &expected)
                .map_err(|e| format!("cannot write `{}`: {e}", task.rel_path))?;
            changed.push(task.rel_path);
        }
    }
    Ok(changed)
}

fn snapshot_tasks(root: &Path) -> Result<Vec<SnapshotTask>, String> {
    let mut tasks = Vec::new();
    for case in case_names(&root.join("tests/ui"))? {
        let dir = root.join("tests/ui").join(&case);
        let rel = format!("tests/ui/{case}/input.snake");
        if dir.join("expected.ll").is_file() {
            tasks.push(SnapshotTask {
                rel_path: format!("tests/ui/{case}/expected.ll"),
                input: rel,
                mode: SnapshotMode::Executable,
                expect_error: false,
            });
        } else if dir.join("expected.stderr").is_file() {
            tasks.push(SnapshotTask {
                rel_path: format!("tests/ui/{case}/expected.stderr"),
                input: rel,
                mode: SnapshotMode::Executable,
                expect_error: true,
            });
        } else {
            return Err(format!(
                "tests/ui/{case} has neither `expected.ll` nor `expected.stderr`"
            ));
        }
    }
    tasks.push(SnapshotTask {
        rel_path: "tests/rust_to_snake/expected.ll".to_string(),
        input: "tests/rust_to_snake/a.snake".to_string(),
        mode: SnapshotMode::Library,
        expect_error: false,
    });
    tasks.push(SnapshotTask {
        rel_path: "tests/wasm/expected.ll".to_string(),
        input: "tests/wasm/library.snake".to_string(),
        mode: SnapshotMode::WasmLibrary,
        expect_error: false,
    });
    tasks.push(SnapshotTask {
        rel_path: "tests/rust_native/expected.ll".to_string(),
        input: "tests/rust_native/library.snake".to_string(),
        mode: SnapshotMode::Library,
        expect_error: false,
    });
    tasks.push(SnapshotTask {
        rel_path: "tests/rust_native/extern_expected.ll".to_string(),
        input: "tests/rust_native/extern_input.snake".to_string(),
        mode: SnapshotMode::Executable,
        expect_error: false,
    });
    Ok(tasks)
}

fn render_snapshot(root: &Path, task: &SnapshotTask) -> Result<String, String> {
    let source = fs::read_to_string(root.join(&task.input))
        .map_err(|e| format!("cannot read `{}`: {e}", task.input))?;
    let compiled = compile_to_mir(&source, &task.input);
    if task.expect_error {
        return match compiled {
            Err(error) => Ok(error.render()),
            Ok(_) => Err(format!(
                "`{}` compiled successfully but `{}` expects a diagnostic",
                task.input, task.rel_path
            )),
        };
    }
    let program = compiled.map_err(|error| {
        format!(
            "`{}` failed to compile while refreshing `{}`: {}",
            task.input,
            task.rel_path,
            error.render()
        )
    })?;
    Ok(match task.mode {
        SnapshotMode::Executable => emit_ll(&program),
        SnapshotMode::Library => emit_library_ll(&program),
        SnapshotMode::WasmLibrary => emit_wasm_library_ll(&program),
    })
}

fn case_names(dir: &Path) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("cannot read `{}`: {e}", dir.display()))?;
    for entry in entries.flatten() {
        if entry.path().is_dir() {
            names.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    names.sort();
    Ok(names)
}

/// Derive the fixture/test facts reported by `counts`.
pub fn derive_facts(root: &Path) -> Result<Vec<(String, usize)>, String> {
    Ok(vec![
        (
            "compiler unit tests".to_string(),
            compiler_unit_tests(root)?,
        ),
        ("UI cases".to_string(), count_cases(root, "tests/ui")?),
        ("run cases".to_string(), count_cases(root, "tests/run")?),
        (
            "oracle cases".to_string(),
            count_cases(root, "tests/oracle")?,
        ),
        ("trace cases".to_string(), count_cases(root, "tests/trace")?),
        ("prove cases".to_string(), count_cases(root, "tests/prove")?),
        ("wasm C exports".to_string(), wasm_c_exports(root)?),
    ])
}

fn count_cases(root: &Path, rel: &str) -> Result<usize, String> {
    let dir = root.join(rel);
    let mut count = 0;
    for name in case_names(&dir)? {
        if dir.join(name).join("input.snake").is_file() {
            count += 1;
        }
    }
    Ok(count)
}

fn compiler_unit_tests(root: &Path) -> Result<usize, String> {
    fn walk(dir: &Path, count: &mut usize) -> Result<(), String> {
        let entries =
            fs::read_dir(dir).map_err(|e| format!("cannot read `{}`: {e}", dir.display()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, count)?;
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let text = fs::read_to_string(&path)
                    .map_err(|e| format!("cannot read `{}`: {e}", path.display()))?;
                for line in text.lines() {
                    if line.trim_start().starts_with("#[test]") {
                        *count += 1;
                    }
                }
            }
        }
        Ok(())
    }
    let mut count = 0;
    walk(&root.join("crates/compiler/src"), &mut count)?;
    Ok(count)
}

fn wasm_c_exports(root: &Path) -> Result<usize, String> {
    let path = root.join("tests/wasm/library.snake");
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read `{}`: {e}", path.display()))?;
    Ok(text
        .lines()
        .filter(|line| line.trim_start().starts_with("export \"C\" def "))
        .count())
}

/// Render a deterministic source outline for `target` (D113). Relative paths
/// resolve against the repository root; imports are not followed.
pub fn outline_file(root: &Path, target: &str) -> Result<String, String> {
    let candidate = Path::new(target);
    let path = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let source = fs::read_to_string(&path).map_err(|e| format!("cannot read `{target}`: {e}"))?;
    let tokens = lexer::lex(&source).map_err(|diagnostic| diagnostic.render(target))?;
    let program = parser::parse(&tokens).map_err(|diagnostic| diagnostic.render(target))?;
    Ok(render_outline(target, &program))
}

fn quote_outline_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn outline_type(ty: &TypeAnn) -> String {
    match &ty.kind {
        TypeAnnKind::Name(name) => name.clone(),
        TypeAnnKind::Generic { name, args } => {
            let args: Vec<String> = args.iter().map(outline_type).collect();
            format!("{name}[{}]", args.join(", "))
        }
        TypeAnnKind::Vector { elem, lanes } => {
            format!("Vector[{}, {lanes}]", outline_type(elem))
        }
        TypeAnnKind::Tuple { elems } => {
            let elems: Vec<String> = elems.iter().map(outline_type).collect();
            format!("({})", elems.join(", "))
        }
        TypeAnnKind::Ref { mutable, inner } => {
            if *mutable {
                format!("mut ref {}", outline_type(inner))
            } else {
                format!("ref {}", outline_type(inner))
            }
        }
    }
}

fn binop_precedence(op: BinOp) -> u8 {
    match op {
        BinOp::Or => 1,
        BinOp::And => 2,
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => 3,
        BinOp::Add | BinOp::Sub => 4,
        BinOp::Mul | BinOp::Div | BinOp::Mod => 5,
    }
}

fn binop_symbol(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Mod => "%",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        BinOp::Ge => ">=",
        BinOp::And => "and",
        BinOp::Or => "or",
    }
}

fn outline_expr_prec(expr: &Expr, min_prec: u8) -> String {
    match expr {
        Expr::Int(value, _) => value.to_string(),
        Expr::Bool(value, _) => {
            if *value {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        Expr::Str(value, _) => quote_outline_string(value),
        Expr::Ident(name, _) => name.clone(),
        Expr::Unary { op, expr, .. } => match op {
            UnaryOp::Neg => format!("-{}", outline_expr_prec(expr, 6)),
            UnaryOp::Not => format!("not {}", outline_expr_prec(expr, 3)),
        },
        Expr::Binary { op, lhs, rhs, .. } => {
            let prec = binop_precedence(*op);
            let text = format!(
                "{} {} {}",
                outline_expr_prec(lhs, prec),
                binop_symbol(*op),
                outline_expr_prec(rhs, prec + 1)
            );
            if prec < min_prec {
                format!("({text})")
            } else {
                text
            }
        }
        Expr::Call(call) => {
            let args: Vec<String> = call
                .args
                .iter()
                .map(|arg| outline_expr_prec(arg, 0))
                .collect();
            let callee = if call.type_args.is_empty() {
                call.callee.clone()
            } else {
                let type_args: Vec<String> = call.type_args.iter().map(outline_type).collect();
                format!("{}[{}]", call.callee, type_args.join(", "))
            };
            format!("{callee}({})", args.join(", "))
        }
        Expr::MethodCall {
            receiver,
            method,
            type_args,
            args,
            ..
        } => {
            let args: Vec<String> = args.iter().map(|arg| outline_expr_prec(arg, 0)).collect();
            let method = if type_args.is_empty() {
                method.clone()
            } else {
                let type_args: Vec<String> = type_args.iter().map(outline_type).collect();
                format!("{method}[{}]", type_args.join(", "))
            };
            format!(
                "{}.{}({})",
                outline_expr_prec(receiver, 6),
                method,
                args.join(", ")
            )
        }
        Expr::Field { base, field, .. } => {
            format!("{}.{}", outline_expr_prec(base, 6), field)
        }
        Expr::Index { base, index, .. } => {
            format!(
                "{}[{}]",
                outline_expr_prec(base, 6),
                outline_expr_prec(index, 0)
            )
        }
        Expr::ListLit { items, .. } => {
            let items: Vec<String> = items
                .iter()
                .map(|item| outline_expr_prec(item, 0))
                .collect();
            format!("[{}]", items.join(", "))
        }
        Expr::TupleLit { items, .. } => {
            let items: Vec<String> = items
                .iter()
                .map(|item| outline_expr_prec(item, 0))
                .collect();
            format!("({})", items.join(", "))
        }
    }
}

fn outline_type_params(params: &[ast::TypeParam]) -> String {
    if params.is_empty() {
        return String::new();
    }
    let names: Vec<&str> = params.iter().map(|param| param.name.as_str()).collect();
    format!("[{}]", names.join(", "))
}

fn render_outline(target: &str, program: &ast::Program) -> String {
    let mut out = String::new();
    out.push_str(&format!("file: {target}\n"));
    let module = program
        .module
        .as_ref()
        .map(|decl| decl.name.as_str())
        .unwrap_or("<implicit>");
    out.push_str(&format!("module: {module}\n"));
    if !program.imports.is_empty() {
        out.push_str("imports:\n");
        for import in &program.imports {
            let visibility = if import.visible { "pub " } else { "" };
            let alias = match &import.alias {
                Some(alias) => format!(" as {alias}"),
                None => String::new(),
            };
            match &import.target {
                ast::ImportTarget::Prelude => {
                    out.push_str(&format!("  {visibility}prelude{alias}\n"));
                }
                ast::ImportTarget::File(path) => {
                    out.push_str(&format!(
                        "  {visibility}{}{alias}\n",
                        quote_outline_string(path)
                    ));
                }
            }
        }
    }
    if !program.constants.is_empty() {
        out.push_str("constants:\n");
        for constant in &program.constants {
            let visibility = if constant.visible { "pub " } else { "" };
            out.push_str(&format!(
                "  {visibility}const {}: {} = {}\n",
                constant.name,
                outline_type(&constant.ty),
                outline_expr_prec(&constant.value, 0)
            ));
        }
    }
    if !program.structs.is_empty() {
        out.push_str("structs:\n");
        for decl in &program.structs {
            let visibility = if decl.visible { "pub " } else { "" };
            out.push_str(&format!(
                "  {visibility}struct {}{}:\n",
                decl.name,
                outline_type_params(&decl.type_params)
            ));
            for field in &decl.fields {
                let visibility = if field.visible { "pub " } else { "" };
                out.push_str(&format!(
                    "    {visibility}{}: {}\n",
                    field.name,
                    outline_type(&field.ty)
                ));
            }
        }
    }
    if !program.enums.is_empty() {
        out.push_str("enums:\n");
        for decl in &program.enums {
            let visibility = if decl.visible { "pub " } else { "" };
            out.push_str(&format!(
                "  {visibility}enum {}{}:\n",
                decl.name,
                outline_type_params(&decl.type_params)
            ));
            for variant in &decl.variants {
                if variant.fields.is_empty() {
                    out.push_str(&format!("    {}\n", variant.name));
                } else {
                    let fields: Vec<String> = variant.fields.iter().map(outline_type).collect();
                    out.push_str(&format!("    {}({})\n", variant.name, fields.join(", ")));
                }
            }
        }
    }
    if !program.functions.is_empty() {
        out.push_str("functions:\n");
        for function in &program.functions {
            let mut line = String::from("  ");
            if function.visible {
                line.push_str("pub ");
            }
            if let Some(export) = &function.export {
                line.push_str(&format!("export \"{}\" ", export.abi));
            }
            line.push_str("def ");
            line.push_str(&function.name);
            line.push_str(&outline_type_params(&function.type_params));
            let params: Vec<String> = function
                .params
                .iter()
                .map(|param| format!("{}: {}", param.name, outline_type(&param.ty)))
                .collect();
            line.push_str(&format!("({})", params.join(", ")));
            if let Some(ret) = &function.ret {
                line.push_str(&format!(" -> {}", outline_type(ret)));
            }
            out.push_str(&line);
            out.push('\n');
        }
    }
    if !program.tests.is_empty() {
        out.push_str("tests:\n");
        for test in &program.tests {
            out.push_str(&format!("  {}\n", quote_outline_string(&test.name)));
        }
    }
    out
}

/// Render the generated counts block (without a trailing newline).
pub fn render_counts_block(facts: &[(String, usize)]) -> String {
    let mut out = String::new();
    out.push_str(COUNTS_BEGIN);
    out.push('\n');
    out.push_str("| fact | count |\n");
    out.push_str("|---|---|\n");
    for (name, count) in facts {
        out.push_str(&format!("| {name} | {count} |\n"));
    }
    out.push_str(COUNTS_END);
    out
}

/// Replace the marked counts block in `text` with `block`.
pub fn replace_counts_block(text: &str, block: &str) -> Result<String, String> {
    let start = text
        .find(COUNTS_BEGIN)
        .ok_or_else(|| format!("missing `{COUNTS_BEGIN}` in docs/handover.md"))?;
    let after_start = start + COUNTS_BEGIN.len();
    let end_rel = text[after_start..]
        .find(COUNTS_END)
        .ok_or_else(|| format!("missing `{COUNTS_END}` in docs/handover.md"))?;
    let end = after_start + end_rel + COUNTS_END.len();
    let mut out = String::new();
    out.push_str(&text[..start]);
    out.push_str(block);
    out.push_str(&text[end..]);
    Ok(out)
}

/// Check that the generated counts block in `docs/handover.md` matches the
/// tree.
pub fn check_counts(root: &Path) -> Result<(), String> {
    let path = root.join("docs/handover.md");
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read `docs/handover.md`: {e}"))?;
    let facts = derive_facts(root)?;
    let block = render_counts_block(&facts);
    let expected = replace_counts_block(&text, &block)?;
    if expected == text {
        Ok(())
    } else {
        Err("docs/handover.md counts block is stale; run `cargo run -q -p snake-dev -- counts --write`".to_string())
    }
}

/// Rewrite the generated counts block in `docs/handover.md`; returns whether
/// the file changed.
pub fn write_counts(root: &Path) -> Result<bool, String> {
    let path = root.join("docs/handover.md");
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read `docs/handover.md`: {e}"))?;
    let facts = derive_facts(root)?;
    let block = render_counts_block(&facts);
    let updated = replace_counts_block(&text, &block)?;
    if updated == text {
        return Ok(false);
    }
    fs::write(&path, updated).map_err(|e| format!("cannot write `docs/handover.md`: {e}"))?;
    Ok(true)
}

fn decision_ids(root: &Path) -> Result<(usize, BTreeSet<usize>, Vec<String>), String> {
    let path = root.join("docs/decisions.md");
    let text =
        fs::read_to_string(&path).map_err(|e| format!("cannot read `docs/decisions.md`: {e}"))?;
    let mut findings = Vec::new();
    let mut ids = Vec::new();
    let mut lines = text.lines().peekable();
    while let Some(line) = lines.next() {
        if !line.starts_with("## D") {
            continue;
        }
        let heading = line.trim_start_matches("## ");
        let parts: Vec<&str> = heading.split(" — ").collect();
        if parts.len() != 4 {
            findings.push(format!(
                "docs/decisions.md heading is not `## DNNN — title — date — status`: {line}"
            ));
        }
        let id_text = parts[0].strip_prefix('D').unwrap_or("");
        let id = id_text.parse::<usize>().ok().filter(|_| id_text.len() == 3);
        match id {
            Some(id) => ids.push((id, line.to_string())),
            None => findings.push(format!("docs/decisions.md malformed decision id: {line}")),
        }
        // The section must have at least one body line before the next heading.
        let mut has_body = false;
        while let Some(next) = lines.peek() {
            if next.starts_with("## ") {
                break;
            }
            if !next.trim().is_empty() {
                has_body = true;
            }
            lines.next();
        }
        if !has_body {
            findings.push(format!(
                "docs/decisions.md decision has an empty body: {line}"
            ));
        }
    }
    if ids.is_empty() {
        findings.push("docs/decisions.md has no decision headings".to_string());
        return Ok((0, BTreeSet::new(), findings));
    }
    let mut set = BTreeSet::new();
    let mut max = 0usize;
    for (id, line) in &ids {
        if !set.insert(*id) {
            findings.push(format!(
                "docs/decisions.md duplicate decision id D{id:03}: {line}"
            ));
        }
        max = max.max(*id);
    }
    // File order is not enforced: backfilled decisions can appear after a
    // later-numbered decision. The ids must still form a unique contiguous
    // range D001..=DNNN.
    for expected in 1..=max {
        if !set.contains(&expected) {
            findings.push(format!(
                "docs/decisions.md is missing decision id D{expected:03}"
            ));
        }
    }
    Ok((max, set, findings))
}

fn scan_d_files(
    root: &Path,
    files: &[&str],
    valid: &BTreeSet<usize>,
    max: usize,
    findings: &mut Vec<String>,
) {
    for file in files {
        let path = root.join(file);
        let Ok(text) = fs::read_to_string(&path) else {
            findings.push(format!("missing documentation file `{file}`"));
            continue;
        };
        let bytes = text.as_bytes();
        let mut i = 0;
        while i + 4 <= bytes.len() {
            if bytes[i] == b'D'
                && bytes[i + 1].is_ascii_digit()
                && bytes[i + 2].is_ascii_digit()
                && bytes[i + 3].is_ascii_digit()
                && !bytes.get(i + 4).is_some_and(u8::is_ascii_digit)
            {
                let followed_by_plus = bytes.get(i + 4) == Some(&b'+');
                let id: usize = text[i + 1..i + 4].parse().unwrap_or(0);
                if !followed_by_plus && !valid.contains(&id) {
                    findings.push(format!(
                        "{file} references unknown decision D{id:03} (latest D{max:03})"
                    ));
                }
                i += 4;
            } else {
                i += 1;
            }
        }
        // Check generated-looking `D001–DNNN` ranges and `current DNNN suite`
        // markers name the latest decision.
        let mut rest = text.as_str();
        while let Some(at) = rest.find("D001–D") {
            let tail = &rest[at + "D001–D".len()..];
            if tail.len() >= 3 {
                if let Ok(id) = tail[..3].parse::<usize>() {
                    if id != max {
                        findings.push(format!(
                            "{file} range D001–D{id:03} does not end at latest D{max:03}"
                        ));
                    }
                }
            }
            rest = &rest[at + "D001–D".len()..];
        }
        let mut rest = text.as_str();
        while let Some(at) = rest.find("current D") {
            let tail = &rest[at + "current D".len()..];
            if tail.len() >= 9 && tail.as_bytes()[3].is_ascii_digit() {
                if let (Ok(id), true) =
                    (tail[..3].parse::<usize>(), tail[3..].starts_with(" suite"))
                {
                    if id != max {
                        findings.push(format!(
                            "{file} says `current D{id:03} suite` but latest is D{max:03}"
                        ));
                    }
                }
            }
            rest = &rest[at + "current D".len()..];
        }
    }
}

fn check_role_banner(file: &str, text: &str, banner: &str, findings: &mut Vec<String>) {
    if !text.lines().any(|line| line.trim() == banner) {
        findings.push(format!("{file} is missing its canonical role banner"));
    }
}

fn check_no_suite_totals(file: &str, text: &str, findings: &mut Vec<String>) {
    for label in SUITE_TOTAL_LABELS {
        if text.contains(label) {
            findings.push(format!(
                "{file} duplicates measured totals (`{label}`); keep them in the generated `docs/handover.md` counts block"
            ));
        }
    }
}

fn counts_block_removed(text: &str) -> String {
    match (text.find(COUNTS_BEGIN), text.find(COUNTS_END)) {
        (Some(begin), Some(end)) if end > begin => {
            let after_end = end + COUNTS_END.len();
            format!("{}{}", &text[..begin], &text[after_end..])
        }
        _ => text.to_string(),
    }
}

fn has_line_prefix(text: &str, prefix: &str) -> bool {
    text.lines().any(|line| line.starts_with(prefix))
}

fn check_required_text(file: &str, text: &str, required: &[&str], findings: &mut Vec<String>) {
    for item in required {
        if !text.contains(item) {
            findings.push(format!("{file} is missing required role content `{item}`"));
        }
    }
}

fn check_forbidden_text(file: &str, text: &str, forbidden: &[&str], findings: &mut Vec<String>) {
    for item in forbidden {
        if text.contains(item) {
            findings.push(format!(
                "{file} contains forbidden duplicate/history marker `{item}`"
            ));
        }
    }
}

fn check_forbidden_line_prefix(
    file: &str,
    text: &str,
    prefixes: &[&str],
    findings: &mut Vec<String>,
) {
    for prefix in prefixes {
        if has_line_prefix(text, prefix) {
            findings.push(format!(
                "{file} contains forbidden archived/history heading or line `{prefix}`"
            ));
        }
    }
}

fn check_doc_role_text(file: &str, text: &str, findings: &mut Vec<String>) {
    if !matches!(file, "docs/decisions.md" | "AGENTS.md") {
        if text.to_ascii_lowercase().contains("re-measured") {
            findings.push(format!(
                "{file} contains residual re-measurement diary wording"
            ));
        }
        let bytes = text.as_bytes();
        let mut i = 0;
        while i + 8 <= bytes.len() {
            let matches = bytes[i].eq_ignore_ascii_case(&b'a')
                && bytes[i + 1].eq_ignore_ascii_case(&b'f')
                && bytes[i + 2].eq_ignore_ascii_case(&b't')
                && bytes[i + 3].eq_ignore_ascii_case(&b'e')
                && bytes[i + 4].eq_ignore_ascii_case(&b'r')
                && bytes[i + 5] == b' '
                && bytes[i + 6].eq_ignore_ascii_case(&b'd')
                && bytes[i + 7].is_ascii_digit();
            if matches {
                let end = (i + 11).min(bytes.len());
                findings.push(format!(
                    "{file} contains per-slice diary reference `{}`",
                    String::from_utf8_lossy(&bytes[i..end])
                ));
                break;
            }
            i += 1;
        }
    }
    match file {
        "README.md" => {
            check_required_text(
                file,
                text,
                &[
                    "AGENTS.md",
                    "docs/handover.md",
                    "docs/design.md",
                    "docs/forward-design.md",
                    "docs/plan.md",
                    "docs/decisions.md",
                    "docs/ci-matrix.md",
                    "docs/benchmarks.md",
                ],
                findings,
            );
            if has_line_prefix(text, "## Status") {
                findings
                    .push("README.md must not carry a `## Status` decision changelog".to_string());
            }
            check_no_suite_totals(file, text, findings);
        }
        "docs/handover.md" => {
            check_required_text(
                file,
                text,
                &[
                    "## Current state",
                    "## Derived counts",
                    "## Pitfalls and notes to carry forward",
                    "## Immediate next slice",
                    "## Host and environment",
                    "current D",
                    COUNTS_BEGIN,
                    COUNTS_END,
                ],
                findings,
            );
            check_forbidden_line_prefix(
                file,
                text,
                &[
                    "## Where we left off",
                    "## Deferred items",
                    "## Next task",
                    "## Verification (",
                ],
                findings,
            );
            if has_line_prefix(text, "### ") {
                findings.push(
                    "docs/handover.md must not contain archived slice subsections (`### ...`)"
                        .to_string(),
                );
            }
            let outside_counts = counts_block_removed(text);
            check_no_suite_totals(file, &outside_counts, findings);
        }
        "docs/design.md" => {
            check_forbidden_text(
                file,
                text,
                &[
                    "Resolved during",
                    "Resolved as post-M4",
                    "Still open for later milestones",
                    "Status (D",
                ],
                findings,
            );
            check_no_suite_totals(file, text, findings);
        }
        "docs/forward-design.md" => {
            check_required_text(
                file,
                text,
                &[
                    "## 1. Decision protocol",
                    "## 2. Architecture invariants and extension points",
                    "## 3. Research inputs",
                    "## 4. Epic — Generic data types and traits",
                    "## 5. Epic — Higher meta-programming",
                    "## 6. Epic — Structured concurrency and acceleration",
                    "## 7. Epic — Module interfaces and separate compilation",
                    "## 8. Epic — Closures, patterns, custom indexing, and CFG view",
                    "## 9. Epic — Proof-lite generalization",
                    "## 10. Cross-epic sequencing and measurement gates",
                ],
                findings,
            );
            check_forbidden_text(file, text, &["Resolved during", "Status (D"], findings);
            check_no_suite_totals(file, text, findings);
        }
        "docs/plan.md" => {
            check_forbidden_text(
                file,
                text,
                &[
                    "Status (D",
                    "Canonical details/tests:",
                    "Exit (measured",
                    "Measured 2026-",
                ],
                findings,
            );
            check_no_suite_totals(file, text, findings);
        }
        "docs/ci-matrix.md" => {
            check_required_text(
                file,
                text,
                &[
                    "## Gate command",
                    "## Measured matrix",
                    "./scripts/ci.sh",
                    "clang-19",
                    "clang-20",
                    "clang-23",
                    "1.96.0",
                    "Node 22",
                    ".github/workflows/ci.yml",
                ],
                findings,
            );
            check_no_suite_totals(file, text, findings);
        }
        "docs/benchmarks.md" => {
            check_required_text(file, text, &["## Reproduce"], findings);
            check_no_suite_totals(file, text, findings);
        }
        "AGENTS.md" => {
            check_required_text(
                file,
                text,
                &[
                    "## Canonical document roles",
                    "README.md",
                    "docs/handover.md",
                    "docs/design.md",
                    "docs/forward-design.md",
                    "docs/plan.md",
                    "docs/decisions.md",
                    "docs/ci-matrix.md",
                    "docs/benchmarks.md",
                ],
                findings,
            );
        }
        "docs/decisions.md" => {}
        _ => {}
    }
}

fn audit_doc_roles(root: &Path, findings: &mut Vec<String>) {
    for (file, banner) in CANONICAL_DOC_ROLES {
        let Ok(text) = fs::read_to_string(root.join(file)) else {
            findings.push(format!("missing documentation file `{file}`"));
            continue;
        };
        check_role_banner(file, &text, banner, findings);
        check_doc_role_text(file, &text, findings);
    }
}

fn defined_error_codes(root: &Path) -> Result<BTreeSet<String>, String> {
    let path = root.join("crates/compiler/src/diag.rs");
    let text = fs::read_to_string(&path)
        .map_err(|e| format!("cannot read `crates/compiler/src/diag.rs`: {e}"))?;
    let mut codes = BTreeSet::new();
    for line in text.lines() {
        if let Some(pos) = line.find("=> \"E") {
            let tail = &line[pos + "=> \"E".len()..];
            if tail.len() >= 4 && tail.as_bytes()[..4].iter().all(u8::is_ascii_digit) {
                codes.insert(format!("E{}", &tail[..4]));
            }
        }
    }
    Ok(codes)
}

fn scan_error_codes(
    root: &Path,
    files: &[&str],
    defined: &BTreeSet<String>,
    findings: &mut Vec<String>,
) {
    for file in files {
        let Ok(text) = fs::read_to_string(root.join(file)) else {
            continue;
        };
        let bytes = text.as_bytes();
        let mut i = 0;
        while i + 5 <= bytes.len() {
            if bytes[i] == b'E'
                && bytes[i + 1..i + 5].iter().all(u8::is_ascii_digit)
                && !bytes.get(i + 5).is_some_and(u8::is_ascii_digit)
            {
                let code = &text[i..i + 5];
                if !defined.contains(code) {
                    findings.push(format!("{file} references unknown diagnostic code {code}"));
                }
                i += 5;
            } else {
                i += 1;
            }
        }
    }
}

fn audit_fixtures(root: &Path, findings: &mut Vec<String>) {
    if let Ok(names) = case_names(&root.join("tests/ui")) {
        for name in names {
            let dir = root.join("tests/ui").join(&name);
            if !dir.join("input.snake").is_file() {
                findings.push(format!("tests/ui/{name} is missing input.snake"));
            }
            let has_ll = dir.join("expected.ll").is_file();
            let has_err = dir.join("expected.stderr").is_file();
            if has_ll == has_err {
                findings.push(format!(
                    "tests/ui/{name} must have exactly one of expected.ll/expected.stderr"
                ));
            }
        }
    }
    for rel in ["tests/run", "tests/oracle", "tests/trace", "tests/prove"] {
        if let Ok(names) = case_names(&root.join(rel)) {
            for name in names {
                let dir = root.join(rel).join(&name);
                if !dir.join("input.snake").is_file() {
                    findings.push(format!("{rel}/{name} is missing input.snake"));
                }
                if !dir.join("expected.exit").is_file() {
                    findings.push(format!("{rel}/{name} is missing expected.exit"));
                }
            }
        }
    }
    for rel in [
        "tests/rust_to_snake/expected.ll",
        "tests/wasm/expected.ll",
        "tests/rust_native/expected.ll",
        "tests/rust_native/extern_expected.ll",
        "tests/interop/expected.stdout",
        "tests/wasm/expected.stdout",
    ] {
        if !root.join(rel).is_file() {
            findings.push(format!("missing snapshot file `{rel}`"));
        }
    }
}

/// Run all repository audits; an empty vector means the tree is consistent.
pub fn audit(root: &Path) -> Vec<String> {
    let mut findings = Vec::new();
    match decision_ids(root) {
        Ok((max, valid, mut decision_findings)) => {
            findings.append(&mut decision_findings);
            let doc_files = [
                "AGENTS.md",
                "README.md",
                "docs/decisions.md",
                "docs/design.md",
                "docs/forward-design.md",
                "docs/handover.md",
                "docs/plan.md",
                "docs/ci-matrix.md",
                "docs/benchmarks.md",
                "docs/research-notes.md",
            ];
            scan_d_files(root, &doc_files, &valid, max, &mut findings);
            let code_files = [
                "AGENTS.md",
                "README.md",
                "docs/design.md",
                "docs/forward-design.md",
                "docs/handover.md",
                "docs/plan.md",
                "docs/ci-matrix.md",
            ];
            match defined_error_codes(root) {
                Ok(codes) => scan_error_codes(root, &code_files, &codes, &mut findings),
                Err(error) => findings.push(error),
            }
        }
        Err(error) => findings.push(error),
    }
    audit_doc_roles(root, &mut findings);
    audit_fixtures(root, &mut findings);
    if let Err(error) = check_counts(root) {
        findings.push(error);
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_block_roundtrips_and_replaces() {
        let facts = vec![
            ("compiler unit tests".to_string(), 80),
            ("UI cases".to_string(), 97),
        ];
        let block = render_counts_block(&facts);
        assert!(block.starts_with(COUNTS_BEGIN));
        assert!(block.ends_with(COUNTS_END));
        assert!(block.contains("| compiler unit tests | 80 |"));
        let doc = format!("before\n{block}\nafter\n");
        let replaced = replace_counts_block(&doc, &block).unwrap();
        assert_eq!(replaced, doc);
        let new_block = render_counts_block(&[("UI cases".to_string(), 98)]);
        let updated = replace_counts_block(&doc, &new_block).unwrap();
        assert!(updated.starts_with("before\n"));
        assert!(updated.ends_with("\nafter\n"));
        assert!(updated.contains("| UI cases | 98 |"));
        assert!(!updated.contains("| compiler unit tests | 80 |"));
    }

    #[test]
    fn counts_block_requires_both_markers() {
        let err = replace_counts_block("no markers here", "block").unwrap_err();
        assert!(err.contains(COUNTS_BEGIN));
        let err = replace_counts_block(COUNTS_BEGIN, "block").unwrap_err();
        assert!(err.contains(COUNTS_END));
    }

    #[test]
    fn role_banner_must_match_exactly() {
        let mut findings = Vec::new();
        check_role_banner(
            "README.md",
            "# snake\n",
            CANONICAL_DOC_ROLES[1].1,
            &mut findings,
        );
        assert_eq!(findings.len(), 1);
        assert!(findings[0].contains("canonical role banner"));
        findings.clear();
        let text = format!("# snake\n\n{}\n", CANONICAL_DOC_ROLES[1].1);
        check_role_banner("README.md", &text, CANONICAL_DOC_ROLES[1].1, &mut findings);
        assert!(findings.is_empty());
    }

    #[test]
    fn doc_role_gate_flags_duplicated_history_and_missing_content() {
        let mut findings = Vec::new();
        check_doc_role_text(
            "README.md",
            "## Status\nAfter D123\nre-measured on the host after D123\n119 compiler unit tests\n",
            &mut findings,
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("missing required role content"))
        );
        assert!(findings.iter().any(|f| f.contains("`## Status`")));
        assert!(findings.iter().any(|f| f.contains("per-slice diary")));
        assert!(
            findings
                .iter()
                .any(|f| f.contains("residual re-measurement"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("duplicates measured totals"))
        );

        let mut findings = Vec::new();
        check_doc_role_text(
            "docs/handover.md",
            "### Rust interop slice (D016–D020)\n## Deferred items\n## Verification (measured)\n",
            &mut findings,
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("missing required role content"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("archived slice subsections"))
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("archived/history heading"))
        );

        let mut findings = Vec::new();
        let with_block = format!(
            "## Derived counts\n{COUNTS_BEGIN}\n| compiler unit tests | 119 |\n{COUNTS_END}\ncurrent D124 suite\n"
        );
        check_doc_role_text("docs/handover.md", &with_block, &mut findings);
        assert!(
            !findings
                .iter()
                .any(|f| f.contains("duplicates measured totals")),
            "{findings:?}"
        );

        let mut findings = Vec::new();
        check_doc_role_text(
            "docs/design.md",
            "Resolved during M0 (D001).\nStatus (D108): implemented.\n",
            &mut findings,
        );
        assert!(findings.iter().any(|f| f.contains("Resolved during")));
        assert!(findings.iter().any(|f| f.contains("Status (D")));

        let mut findings = Vec::new();
        check_doc_role_text(
            "docs/plan.md",
            "Status (D108): done\nCanonical details/tests: D105\nMeasured 2026-12-25: 1 UI cases\n",
            &mut findings,
        );
        assert!(findings.iter().any(|f| f.contains("Status (D")));
        assert!(
            findings
                .iter()
                .any(|f| f.contains("Canonical details/tests:"))
        );
        assert!(findings.iter().any(|f| f.contains("Measured 2026-")));
        assert!(
            findings
                .iter()
                .any(|f| f.contains("duplicates measured totals"))
        );

        let mut findings = Vec::new();
        check_doc_role_text(
            "docs/ci-matrix.md",
            "## Gate command\nAfter D123\n119 compiler unit tests\n",
            &mut findings,
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("missing required role content"))
        );
        assert!(findings.iter().any(|f| f.contains("per-slice diary")));
        assert!(
            findings
                .iter()
                .any(|f| f.contains("duplicates measured totals"))
        );
    }

    #[test]
    fn forward_design_role_gate_requires_sections_and_forbids_status_history() {
        let mut findings = Vec::new();
        check_doc_role_text(
            "docs/forward-design.md",
            "Status (D125): implemented\nResolved during M5\n119 compiler unit tests\n",
            &mut findings,
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("missing required role content"))
        );
        assert!(findings.iter().any(|f| f.contains("Status (D")));
        assert!(findings.iter().any(|f| f.contains("Resolved during")));
        assert!(
            findings
                .iter()
                .any(|f| f.contains("duplicates measured totals"))
        );

        let mut findings = Vec::new();
        let text = format!(
            "{}\n## 1. Decision protocol\n## 2. Architecture invariants and extension points\n## 3. Research inputs\n## 4. Epic — Generic data types and traits\n## 5. Epic — Higher meta-programming\n## 6. Epic — Structured concurrency and acceleration\n## 7. Epic — Module interfaces and separate compilation\n## 8. Epic — Closures, patterns, custom indexing, and CFG view\n## 9. Epic — Proof-lite generalization\n## 10. Cross-epic sequencing and measurement gates\n",
            CANONICAL_DOC_ROLES
                .iter()
                .find(|(file, _)| *file == "docs/forward-design.md")
                .expect("forward-design role registered")
                .1
        );
        check_role_banner(
            "docs/forward-design.md",
            &text,
            CANONICAL_DOC_ROLES
                .iter()
                .find(|(file, _)| *file == "docs/forward-design.md")
                .expect("forward-design role registered")
                .1,
            &mut findings,
        );
        check_doc_role_text("docs/forward-design.md", &text, &mut findings);
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn outline_expr_prints_explicit_call_type_arguments() {
        let source = "def main():\n    f[Int](1)\n    value.method[List[Int]](2)\n";
        let tokens = lexer::lex(source).expect("lexes");
        let program = parser::parse(&tokens).expect("parses");
        let body = &program.functions[0].body;
        let ast::Stmt::Expr(first) = &body[0] else {
            panic!("expected expression statement");
        };
        assert_eq!(outline_expr_prec(first, 0), "f[Int](1)");
        let ast::Stmt::Expr(second) = &body[1] else {
            panic!("expected expression statement");
        };
        assert_eq!(outline_expr_prec(second, 0), "value.method[List[Int]](2)");
    }
}
