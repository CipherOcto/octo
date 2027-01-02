//! Development-side helpers for the octo repository (D105).
//!
//! This crate is deliberately independent of the `octo` CLI surface: it reads
//! the tree, runs the compiler library to refresh derived snapshots, derives
//! fixture counts, and audits documentation/fixture invariants. All logic is
//! std + `octo-compiler`; no third-party dependencies are added.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use octo_compiler::ast::{self, BinOp, Expr, TypeAnn, TypeAnnKind, UnaryOp};
use octo_compiler::{
    StripChecksMode, compile_to_mir, emit_library_ll, emit_ll, emit_wasm_library_ll, lexer, meta,
    parser,
};

/// Marker that opens the generated counts block in `docs/handover.md`.
pub const COUNTS_BEGIN: &str = "<!-- octo-dev counts begin -->";
/// Marker that closes the generated counts block in `docs/handover.md`.
pub const COUNTS_END: &str = "<!-- octo-dev counts end -->";

/// Root agent guide size budget enforced by `octo-dev audit` (D394).
pub const AGENTS_CONTEXT_BUDGET_BYTES: usize = 32 * 1024;

/// Package-local worker guides linked from the root `AGENTS.md` (D394),
/// paired with the canonical docs each guide must link.
pub const WORKER_GUIDES: &[(&str, &[&str])] = &[
    (
        "crates/compiler/guides/frontend.md",
        &["docs/design.md", "docs/decisions.md", "docs/plan.md"],
    ),
    (
        "crates/compiler/guides/ownership-dataflow.md",
        &[
            "docs/design.md",
            "docs/decisions.md",
            "docs/forward-design.md",
        ],
    ),
    (
        "crates/compiler/guides/proof.md",
        &["docs/design.md", "docs/decisions.md", "docs/handover.md"],
    ),
    (
        "crates/compiler/guides/backends.md",
        &[
            "docs/design.md",
            "docs/decisions.md",
            "docs/ci-matrix.md",
            "docs/benchmarks.md",
        ],
    ),
    (
        "crates/devtool/guides/tooling.md",
        &[
            "docs/design.md",
            "docs/decisions.md",
            "docs/handover.md",
            "docs/forward-design.md",
        ],
    ),
];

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
    Err("could not find the octo repository root (run from inside the workspace)".to_string())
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
        let rel = format!("tests/ui/{case}/input.octo");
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
        rel_path: "tests/rust_to_octo/expected.ll".to_string(),
        input: "tests/rust_to_octo/a.octo".to_string(),
        mode: SnapshotMode::Library,
        expect_error: false,
    });
    tasks.push(SnapshotTask {
        rel_path: "tests/wasm/expected.ll".to_string(),
        input: "tests/wasm/library.octo".to_string(),
        mode: SnapshotMode::WasmLibrary,
        expect_error: false,
    });
    tasks.push(SnapshotTask {
        rel_path: "tests/rust_native/expected.ll".to_string(),
        input: "tests/rust_native/library.octo".to_string(),
        mode: SnapshotMode::Library,
        expect_error: false,
    });
    tasks.push(SnapshotTask {
        rel_path: "tests/rust_native/extern_expected.ll".to_string(),
        input: "tests/rust_native/extern_input.octo".to_string(),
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
        if dir.join(name).join("input.octo").is_file() {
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
    let path = root.join("tests/wasm/library.octo");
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
    let (_, program) = read_parse_target(root, target)?;
    Ok(render_outline(target, &program))
}

fn read_parse_target(root: &Path, target: &str) -> Result<(String, ast::Program), String> {
    let candidate = Path::new(target);
    let path = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let source = fs::read_to_string(&path).map_err(|e| format!("cannot read `{target}`: {e}"))?;
    let tokens = lexer::lex(&source).map_err(|diagnostic| diagnostic.render(target))?;
    let program = parser::parse(&tokens).map_err(|diagnostic| diagnostic.render(target))?;
    Ok((source, program))
}

fn module_name_for(target: &str, program: &ast::Program) -> String {
    match &program.module {
        Some(decl) => decl.name.clone(),
        None => Path::new(target)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_else(|| "main".to_string()),
    }
}

fn import_render_line(import: &ast::ImportDecl) -> String {
    let visibility = if import.visible { "pub " } else { "" };
    let alias = match &import.alias {
        Some(alias) => format!(" as {alias}"),
        None => String::new(),
    };
    match &import.target {
        ast::ImportTarget::Prelude => format!("{visibility}prelude{alias}"),
        ast::ImportTarget::File(path) => {
            format!("{visibility}{}{alias}", quote_outline_string(path))
        }
    }
}

/// Deterministic single-file module map (D387): module name, direct imports,
/// and top-level declarations in source order. Imports are not followed.
pub fn map_file(root: &Path, target: &str) -> Result<String, String> {
    let (_, program) = read_parse_target(root, target)?;
    let module = module_name_for(target, &program);
    let mut out = String::new();
    out.push_str(&format!("module {module}\n"));
    out.push_str(&format!("file {target}\n"));
    out.push_str("imports:\n");
    for import in &program.imports {
        out.push_str(&format!(
            "  {}:{}:{}\n",
            import.span.source, import.span.line, import.span.col
        ));
        out.push_str(&format!("    {}\n", import_render_line(import)));
    }
    let mut decls: Vec<(u32, u32, &'static str, String, bool)> = Vec::new();
    for decl in &program.constants {
        decls.push((
            decl.span.line,
            decl.span.col,
            "const",
            decl.name.clone(),
            decl.visible,
        ));
    }
    for decl in &program.structs {
        decls.push((
            decl.span.line,
            decl.span.col,
            "struct",
            decl.name.clone(),
            decl.visible,
        ));
    }
    for decl in &program.enums {
        decls.push((
            decl.span.line,
            decl.span.col,
            "enum",
            decl.name.clone(),
            decl.visible,
        ));
    }
    for decl in &program.functions {
        decls.push((
            decl.span.line,
            decl.span.col,
            "def",
            decl.name.clone(),
            decl.visible,
        ));
    }
    for decl in &program.traits {
        decls.push((
            decl.span.line,
            decl.span.col,
            "trait",
            decl.name.clone(),
            decl.visible,
        ));
    }
    for decl in &program.impls {
        decls.push((
            decl.span.line,
            decl.span.col,
            "impl",
            format!(
                "{} for {}{}",
                decl.trait_name,
                decl.type_name,
                outline_type_params(&decl.type_params)
            ),
            false,
        ));
    }
    for decl in &program.tests {
        decls.push((
            decl.span.line,
            decl.span.col,
            "test",
            decl.name.clone(),
            false,
        ));
    }
    decls.sort_by(|a, b| (a.0, a.1, a.2, &a.3).cmp(&(b.0, b.1, b.2, &b.3)));
    out.push_str("declarations:\n");
    for (line, col, kind, name, visible) in decls {
        let visibility = if visible { "pub " } else { "" };
        out.push_str(&format!("  {line}:{col} {visibility}{kind} {name}\n"));
    }
    Ok(out)
}

fn function_params_text(function: &ast::Function) -> String {
    function
        .params
        .iter()
        .map(|param| format!("{}: {}", param.name, outline_type(&param.ty)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Deterministic detail view for one named top-level declaration (D387).
pub fn show_file(root: &Path, target: &str, name: &str) -> Result<String, String> {
    let (_, program) = read_parse_target(root, target)?;
    let mut out = String::new();
    for decl in &program.constants {
        if decl.name == name {
            out.push_str(&format!(
                "kind=const name={} visibility={} ty={} span={}:{}:{}\n",
                decl.name,
                if decl.visible { "pub" } else { "private" },
                outline_type(&decl.ty),
                decl.span.source,
                decl.span.line,
                decl.span.col
            ));
            push_show_attributes(&mut out, &decl.attributes);
            out.push_str(&format!("value={}\n", outline_expr_prec(&decl.value, 0)));
            return Ok(out);
        }
    }
    for decl in &program.structs {
        if decl.name == name {
            out.push_str(&format!(
                "kind=struct name={} visibility={} type_params={} span={}:{}:{}\n",
                decl.name,
                if decl.visible { "pub" } else { "private" },
                outline_type_params(&decl.type_params),
                decl.span.source,
                decl.span.line,
                decl.span.col
            ));
            push_show_attributes(&mut out, &decl.attributes);
            for field in &decl.fields {
                push_show_attributes(&mut out, &field.attributes);
                out.push_str(&format!(
                    "field {}: {} visible={}\n",
                    field.name,
                    outline_type(&field.ty),
                    if field.visible { "pub" } else { "private" }
                ));
            }
            return Ok(out);
        }
    }
    for decl in &program.enums {
        if decl.name == name {
            out.push_str(&format!(
                "kind=enum name={} visibility={} type_params={} span={}:{}:{}\n",
                decl.name,
                if decl.visible { "pub" } else { "private" },
                outline_type_params(&decl.type_params),
                decl.span.source,
                decl.span.line,
                decl.span.col
            ));
            push_show_attributes(&mut out, &decl.attributes);
            for variant in &decl.variants {
                push_show_attributes(&mut out, &variant.attributes);
                if variant.fields.is_empty() {
                    out.push_str(&format!("variant {}\n", variant.name));
                } else {
                    let fields: Vec<String> = variant.fields.iter().map(outline_type).collect();
                    out.push_str(&format!(
                        "variant {}({})\n",
                        variant.name,
                        fields.join(", ")
                    ));
                }
            }
            return Ok(out);
        }
    }
    for decl in &program.traits {
        if decl.name == name {
            out.push_str(&format!(
                "kind=trait name={} visibility={} span={}:{}:{}\n",
                decl.name,
                if decl.visible { "pub" } else { "private" },
                decl.span.source,
                decl.span.line,
                decl.span.col
            ));
            push_show_attributes(&mut out, &decl.attributes);
            for method in &decl.methods {
                push_show_attributes(&mut out, &method.attributes);
                let params: Vec<String> = method
                    .params
                    .iter()
                    .map(|param| format!("{}: {}", param.name, outline_type(&param.ty)))
                    .collect();
                let ret = method
                    .ret
                    .as_ref()
                    .map(outline_type)
                    .unwrap_or_else(|| "None".to_string());
                out.push_str(&format!(
                    "method {}{}({}) -> {}\n",
                    method.name,
                    outline_type_params(&method.type_params),
                    params.join(", "),
                    ret
                ));
            }
            return Ok(out);
        }
    }
    for decl in &program.functions {
        if decl.name == name {
            let ret = decl
                .ret
                .as_ref()
                .map(outline_type)
                .unwrap_or_else(|| "None".to_string());
            out.push_str(&format!(
                "kind=function name={} visibility={} type_params={} params=({}) ret={} span={}:{}:{}\n",
                decl.name,
                if decl.visible { "pub" } else { "private" },
                outline_type_params(&decl.type_params),
                function_params_text(decl),
                ret,
                decl.span.source,
                decl.span.line,
                decl.span.col
            ));
            push_show_attributes(&mut out, &decl.attributes);
            for clause in &decl.requires {
                out.push_str(&format!(
                    "requires={}\n",
                    outline_expr_prec(&clause.expr, 0)
                ));
            }
            for clause in &decl.ensures {
                out.push_str(&format!("ensures={}\n", outline_expr_prec(&clause.expr, 0)));
            }
            out.push_str(&format!("body_statements={}\n", decl.body.len()));
            return Ok(out);
        }
    }
    for decl in &program.tests {
        if decl.name == name {
            out.push_str(&format!(
                "kind=test name={} span={}:{}:{}\n",
                decl.name, decl.span.source, decl.span.line, decl.span.col
            ));
            push_show_attributes(&mut out, &decl.attributes);
            out.push_str(&format!("body_statements={}\n", decl.body.len()));
            return Ok(out);
        }
    }
    Err(format!("no declaration named `{name}` in `{target}`"))
}

/// Deterministic reflection-schema dump for one parsed source file (D459).
pub fn reflect_file(root: &Path, target: &str) -> Result<String, String> {
    let (_, program) = read_parse_target(root, target)?;
    let module = program.module.as_ref().map(|decl| decl.name.as_str());
    let schema = meta::reflect_program(&program, module);
    let record = schema.canonical_record();
    Ok(format!(
        "schema: {}\nmodule: {}\ndeclarations: {}\ndigest: {}\ncanonical: {}\n",
        meta::REFLECTION_SCHEMA_VERSION,
        module.unwrap_or("<implicit>"),
        schema.declarations.len(),
        record.digest_hex(),
        record.encode(),
    ))
}

/// Deterministic pure meta evaluation for one source file and canonical
/// expression (D500), optionally through the keyed evaluation cache (D544).
pub fn meta_eval_file(
    root: &Path,
    target: &str,
    expression: &str,
    private_declarations: bool,
    cached: bool,
) -> Result<String, String> {
    let (_, program) = read_parse_target(root, target)?;
    let module = program.module.as_ref().map(|decl| decl.name.as_str());
    let schema = meta::reflect_program(&program, module);
    let expr = meta::MetaExpr::decode_canonical(expression).map_err(|error| error.render())?;
    let context = meta::MetaContext {
        schema: Some(&schema),
        capabilities: meta::MetaCapabilities {
            private_declarations,
        },
    };
    if cached {
        let (value, status) = meta::evaluate_cached_meta_with_context_status(
            &expr,
            &context,
            meta::MetaLimits::default(),
        )
        .map_err(|error| error.render())?;
        let cache = match status {
            Some(true) => "hit",
            Some(false) => "miss",
            None => "disabled",
        };
        Ok(format!(
            "schema: {}\nmodule: {}\nprivate: {}\ncache: {}\nvalue: {}\n",
            meta::REFLECTION_SCHEMA_VERSION,
            module.unwrap_or("<implicit>"),
            private_declarations,
            cache,
            value.encode_canonical(),
        ))
    } else {
        let value = meta::evaluate_meta_with_context(&expr, &context, meta::MetaLimits::default())
            .map_err(|error| error.render())?;
        Ok(format!(
            "schema: {}\nmodule: {}\nprivate: {}\nvalue: {}\n",
            meta::REFLECTION_SCHEMA_VERSION,
            module.unwrap_or("<implicit>"),
            private_declarations,
            value.encode_canonical(),
        ))
    }
}

/// Deterministic expansion-manifest dump for one source file and ordered
/// canonical splice requests (D517).
pub fn meta_manifest_file(
    root: &Path,
    target: &str,
    requests: &[String],
) -> Result<String, String> {
    let (_, program) = read_parse_target(root, target)?;
    let module = program.module.as_ref().map(|decl| decl.name.as_str());
    let schema = meta::reflect_program(&program, module);
    let mut splice_requests = Vec::with_capacity(requests.len());
    for request in requests {
        let Some((position_text, expr_text)) = request.split_once(':') else {
            return Err(format!(
                "invalid splice request `{request}` (expected `<position>:<expression>`)"
            ));
        };
        let position = meta::MetaSplicePosition::parse(position_text).ok_or_else(|| {
            format!(
                "unknown splice position `{position_text}` (expected one of decl, field, variant, method)"
            )
        })?;
        let expr = meta::MetaExpr::decode_canonical(expr_text).map_err(|error| error.render())?;
        splice_requests.push(meta::MetaSpliceRequest { position, expr });
    }
    let manifest = meta::build_meta_expansion_manifest(
        module,
        &schema,
        &splice_requests,
        meta::MetaLimits::default(),
    )
    .map_err(|error| error.render())?;
    manifest
        .validate_against(&schema)
        .map_err(|error| error.render())?;
    Ok(format!(
        "manifest: {}\nschema: {}\nmodule: {}\nschema_digest: {}\nexpansions: {}\ndigest: {}\ncanonical: {}\n",
        meta::META_EXPANSION_MANIFEST_VERSION,
        meta::REFLECTION_SCHEMA_VERSION,
        module.unwrap_or("<implicit>"),
        manifest.schema_digest,
        manifest.expansions.len(),
        manifest.digest_hex(),
        manifest.canonical_record().encode(),
    ))
}

fn normalize_import_path(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            Component::RootDir | Component::Prefix(_) => out.push(component.as_os_str()),
            Component::Normal(part) => out.push(part),
        }
    }
    out
}

struct DependencyModule {
    name: String,
    path: String,
    imports: Vec<String>,
}

fn collect_dependencies(
    full: &Path,
    display: &str,
    source_override: Option<&str>,
    root: &Path,
    states: &mut BTreeMap<PathBuf, u8>,
    stack: &mut Vec<(PathBuf, String)>,
    modules: &mut Vec<DependencyModule>,
    finished: &mut BTreeMap<PathBuf, String>,
) -> Result<(), String> {
    if states.get(full) == Some(&2) {
        return Ok(());
    }
    if states.get(full) == Some(&1) {
        let mut names: Vec<String> = stack
            .iter()
            .skip_while(|(path, _)| path != full)
            .map(|(_, name)| name.clone())
            .collect();
        names.push(
            stack
                .iter()
                .find(|(path, _)| path == full)
                .map(|(_, name)| name.clone())
                .unwrap_or_else(|| display.to_string()),
        );
        return Err(format!("import cycle detected: {}", names.join(" -> ")));
    }
    let source = match source_override {
        Some(source) => source.to_string(),
        None => fs::read_to_string(full).map_err(|e| format!("cannot read `{display}`: {e}"))?,
    };
    let tokens = lexer::lex(&source).map_err(|diagnostic| diagnostic.render(display))?;
    let program = parser::parse(&tokens).map_err(|diagnostic| diagnostic.render(display))?;
    let module = module_name_for(display, &program);
    states.insert(full.to_path_buf(), 1);
    stack.push((full.to_path_buf(), module.clone()));
    let mut import_names = Vec::new();
    for import in &program.imports {
        let (dep_full, dep_display, dep_source): (PathBuf, String, Option<&str>) =
            match &import.target {
                ast::ImportTarget::Prelude => (
                    PathBuf::from("<prelude>"),
                    "<prelude>".to_string(),
                    Some(octo_compiler::PRELUDE_SOURCE),
                ),
                ast::ImportTarget::File(path) => {
                    if path.trim().is_empty() {
                        return Err("import path cannot be empty".to_string());
                    }
                    let candidate = Path::new(path);
                    if candidate.is_absolute() {
                        return Err(format!(
                            "import `{path}` must be a relative path in `{display}`"
                        ));
                    }
                    let base = full
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| root.to_path_buf());
                    let normalized = normalize_import_path(&base.join(candidate));
                    let shown = normalized
                        .strip_prefix(root)
                        .map(|path| path.to_string_lossy().into_owned())
                        .unwrap_or_else(|_| normalized.to_string_lossy().into_owned());
                    (normalized, shown, None)
                }
            };
        let dep_index_len = modules.len();
        collect_dependencies(
            &dep_full,
            &dep_display,
            dep_source,
            root,
            states,
            stack,
            modules,
            finished,
        )?;
        let dep_name = finished
            .get(&dep_full)
            .cloned()
            .or_else(|| modules.get(dep_index_len).map(|module| module.name.clone()))
            .unwrap_or_else(|| dep_display.clone());
        import_names.push(dep_name);
    }
    stack.pop();
    states.insert(full.to_path_buf(), 2);
    finished.insert(full.to_path_buf(), module.clone());
    import_names.sort();
    import_names.dedup();
    modules.push(DependencyModule {
        name: module,
        path: display.to_string(),
        imports: import_names,
    });
    Ok(())
}

/// Deterministic transitive import dependency query for one source file
/// (D387). Dependencies are listed before their importers; cycles are errors.
pub fn deps_file(root: &Path, target: &str) -> Result<String, String> {
    let candidate = Path::new(target);
    let full = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let full = normalize_import_path(&full);
    let mut states = BTreeMap::new();
    let mut stack = Vec::new();
    let mut modules = Vec::new();
    let mut finished = BTreeMap::new();
    collect_dependencies(
        &full,
        target,
        None,
        root,
        &mut states,
        &mut stack,
        &mut modules,
        &mut finished,
    )?;
    let mut out = format!("deps {target}\n");
    out.push_str(&format!("modules={}\n", modules.len()));
    for module in &modules {
        out.push_str(&format!("module {} path={}\n", module.name, module.path));
        for import in &module.imports {
            out.push_str(&format!("  import {import}\n"));
        }
    }
    let order: Vec<String> = modules.iter().map(|module| module.name.clone()).collect();
    out.push_str(&format!("order={}\n", order.join(",")));
    Ok(out)
}

/// One callable declaration visible to the deterministic syntactic context
/// queries (D408): a top-level/impl function or a declared test.
#[derive(Clone, Debug)]
struct QueryCallable {
    name: String,
    kind: &'static str,
    line: u32,
    col: u32,
}

/// One syntactic call occurrence inside a callable body or contract.
#[derive(Clone, Debug)]
enum QueryCallSite {
    Direct {
        name: String,
        line: u32,
        col: u32,
    },
    Method {
        receiver_ident: Option<String>,
        method: String,
        line: u32,
        col: u32,
    },
}

fn push_expr_call_sites(expr: &Expr, out: &mut Vec<QueryCallSite>) {
    match expr {
        Expr::Int(_, _) | Expr::Bool(_, _) | Expr::Str(_, _) | Expr::Ident(_, _) => {}
        Expr::Unary { expr, .. } => push_expr_call_sites(expr, out),
        Expr::Binary { lhs, rhs, .. } => {
            push_expr_call_sites(lhs, out);
            push_expr_call_sites(rhs, out);
        }
        Expr::Call(call) => {
            out.push(QueryCallSite::Direct {
                name: call.callee.clone(),
                line: call.callee_span.line,
                col: call.callee_span.col,
            });
            for arg in &call.args {
                push_expr_call_sites(arg, out);
            }
        }
        Expr::MethodCall {
            receiver,
            method,
            method_span,
            args,
            ..
        } => {
            let receiver_ident = match receiver.as_ref() {
                Expr::Ident(name, _) => Some(name.clone()),
                _ => None,
            };
            out.push(QueryCallSite::Method {
                receiver_ident,
                method: method.clone(),
                line: method_span.line,
                col: method_span.col,
            });
            push_expr_call_sites(receiver, out);
            for arg in args {
                push_expr_call_sites(arg, out);
            }
        }
        Expr::Field { base, .. } => push_expr_call_sites(base, out),
        Expr::Index { base, index, .. } => {
            push_expr_call_sites(base, out);
            push_expr_call_sites(index, out);
        }
        Expr::ListLit { items, .. } | Expr::TupleLit { items, .. } => {
            for item in items {
                push_expr_call_sites(item, out);
            }
        }
    }
}

fn push_clause_call_sites(clauses: &[ast::Clause], out: &mut Vec<QueryCallSite>) {
    for clause in clauses {
        push_expr_call_sites(&clause.expr, out);
    }
}

fn push_stmt_call_sites(stmt: &ast::Stmt, out: &mut Vec<QueryCallSite>) {
    match stmt {
        ast::Stmt::Assign { value, .. } | ast::Stmt::Expr(value) | ast::Stmt::Let { value, .. } => {
            push_expr_call_sites(value, out)
        }
        ast::Stmt::AssignPlace { target, value, .. } => {
            push_expr_call_sites(target, out);
            push_expr_call_sites(value, out);
        }
        ast::Stmt::CompoundAssign { target, value, .. } => {
            push_expr_call_sites(target, out);
            push_expr_call_sites(value, out);
        }
        ast::Stmt::Swap { first, second, .. } => {
            push_expr_call_sites(first, out);
            push_expr_call_sites(second, out);
        }
        ast::Stmt::ParallelAssign {
            targets, values, ..
        } => {
            for target in targets {
                push_expr_call_sites(target, out);
            }
            for value in values {
                push_expr_call_sites(value, out);
            }
        }
        ast::Stmt::Destructure { value, .. } | ast::Stmt::LetDestructure { value, .. } => {
            push_expr_call_sites(value, out);
        }
        ast::Stmt::Return { value, .. } => {
            if let Some(value) = value {
                push_expr_call_sites(value, out);
            }
        }
        ast::Stmt::If {
            cond,
            then_body,
            else_body,
        } => {
            push_expr_call_sites(cond, out);
            for stmt in then_body {
                push_stmt_call_sites(stmt, out);
            }
            if let Some(else_body) = else_body {
                for stmt in else_body {
                    push_stmt_call_sites(stmt, out);
                }
            }
        }
        ast::Stmt::While {
            cond,
            invariants,
            body,
            ..
        } => {
            push_expr_call_sites(cond, out);
            push_clause_call_sites(invariants, out);
            for stmt in body {
                push_stmt_call_sites(stmt, out);
            }
        }
        ast::Stmt::ForRange {
            start,
            end,
            invariants,
            body,
            ..
        } => {
            push_expr_call_sites(start, out);
            push_expr_call_sites(end, out);
            push_clause_call_sites(invariants, out);
            for stmt in body {
                push_stmt_call_sites(stmt, out);
            }
        }
        ast::Stmt::ForList {
            iterable,
            invariants,
            body,
            ..
        } => {
            push_expr_call_sites(iterable, out);
            push_clause_call_sites(invariants, out);
            for stmt in body {
                push_stmt_call_sites(stmt, out);
            }
        }
        ast::Stmt::Match {
            scrutinee, arms, ..
        } => {
            push_expr_call_sites(scrutinee, out);
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    push_expr_call_sites(guard, out);
                }
                for stmt in &arm.body {
                    push_stmt_call_sites(stmt, out);
                }
            }
        }
        ast::Stmt::Assert { cond, .. } => push_expr_call_sites(cond, out),
        ast::Stmt::Break(_) | ast::Stmt::Continue(_) => {}
    }
}

fn function_call_sites(function: &ast::Function) -> Vec<QueryCallSite> {
    let mut sites = Vec::new();
    push_clause_call_sites(&function.requires, &mut sites);
    push_clause_call_sites(&function.ensures, &mut sites);
    for stmt in &function.body {
        push_stmt_call_sites(stmt, &mut sites);
    }
    sites
}

fn test_call_sites(test: &ast::TestDecl) -> Vec<QueryCallSite> {
    let mut sites = Vec::new();
    for stmt in &test.body {
        push_stmt_call_sites(stmt, &mut sites);
    }
    sites
}

struct QueryModel {
    callables: Vec<QueryCallable>,
    sites: Vec<Vec<QueryCallSite>>,
    exact: BTreeMap<String, Vec<usize>>,
    method_suffix: BTreeMap<String, Vec<usize>>,
    trait_methods: BTreeMap<(String, String), Vec<usize>>,
    traits: BTreeSet<String>,
}

impl QueryModel {
    fn build(program: &ast::Program) -> Self {
        let mut raw: Vec<(QueryCallable, Vec<QueryCallSite>)> = Vec::new();
        for function in &program.functions {
            raw.push((
                QueryCallable {
                    name: function.name.clone(),
                    kind: "def",
                    line: function.name_span.line,
                    col: function.name_span.col,
                },
                function_call_sites(function),
            ));
        }
        for decl in &program.impls {
            for method in &decl.methods {
                raw.push((
                    QueryCallable {
                        name: method.name.clone(),
                        kind: "def",
                        line: method.name_span.line,
                        col: method.name_span.col,
                    },
                    function_call_sites(method),
                ));
            }
        }
        for test in &program.tests {
            raw.push((
                QueryCallable {
                    name: test.name.clone(),
                    kind: "test",
                    line: test.name_span.line,
                    col: test.name_span.col,
                },
                test_call_sites(test),
            ));
        }
        raw.sort_by(|a, b| {
            (&a.0.name, a.0.kind, a.0.line, a.0.col).cmp(&(&b.0.name, b.0.kind, b.0.line, b.0.col))
        });
        let mut callables = Vec::with_capacity(raw.len());
        let mut sites = Vec::with_capacity(raw.len());
        let mut exact: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut method_suffix: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, (callable, call_sites)) in raw.into_iter().enumerate() {
            exact.entry(callable.name.clone()).or_default().push(index);
            if let Some((_, method)) = callable.name.rsplit_once('.') {
                method_suffix
                    .entry(method.to_string())
                    .or_default()
                    .push(index);
            }
            callables.push(callable);
            sites.push(call_sites);
        }
        let traits: BTreeSet<String> = program
            .traits
            .iter()
            .map(|decl| decl.name.clone())
            .collect();
        let mut trait_methods: BTreeMap<(String, String), Vec<usize>> = BTreeMap::new();
        for decl in &program.impls {
            for method in &decl.methods {
                let Some(index) = callables.iter().position(|callable| {
                    callable.kind == "def"
                        && callable.name == method.name
                        && callable.line == method.name_span.line
                        && callable.col == method.name_span.col
                }) else {
                    continue;
                };
                let Some((_, method_name)) = method.name.rsplit_once('.') else {
                    continue;
                };
                trait_methods
                    .entry((decl.trait_name.clone(), method_name.to_string()))
                    .or_default()
                    .push(index);
            }
        }
        Self {
            callables,
            sites,
            exact,
            method_suffix,
            trait_methods,
            traits,
        }
    }

    fn resolve_target(&self, name: &str) -> Vec<usize> {
        if let Some(ids) = self.exact.get(name) {
            if !ids.is_empty() {
                return ids.clone();
            }
        }
        self.method_suffix.get(name).cloned().unwrap_or_default()
    }

    fn resolve_site(&self, site: &QueryCallSite) -> Vec<usize> {
        match site {
            QueryCallSite::Direct { name, .. } => self.exact.get(name).cloned().unwrap_or_default(),
            QueryCallSite::Method {
                receiver_ident,
                method,
                ..
            } => {
                if let Some(receiver) = receiver_ident {
                    if let Some(ids) = self.exact.get(&format!("{receiver}.{method}")) {
                        if !ids.is_empty() {
                            return ids.clone();
                        }
                    }
                    if self.traits.contains(receiver) {
                        if let Some(ids) =
                            self.trait_methods.get(&(receiver.clone(), method.clone()))
                        {
                            if !ids.is_empty() {
                                return ids.clone();
                            }
                        }
                    }
                }
                self.method_suffix.get(method).cloned().unwrap_or_default()
            }
        }
    }

    fn edges(&self) -> Vec<Vec<usize>> {
        let mut edges = Vec::with_capacity(self.callables.len());
        for call_sites in &self.sites {
            let mut callees: BTreeSet<usize> = BTreeSet::new();
            for site in call_sites {
                for callee in self.resolve_site(site) {
                    callees.insert(callee);
                }
            }
            edges.push(callees.into_iter().collect());
        }
        edges
    }
}

fn render_query_targets(model: &QueryModel, target_ids: &[usize]) -> String {
    let mut out = String::new();
    writeln!(out, "targets={}", target_ids.len()).expect("write to string");
    for &id in target_ids {
        let callable = &model.callables[id];
        writeln!(out, "target {} {}", callable.kind, callable.name).expect("write to string");
    }
    out
}

fn render_callers_model(
    model: &QueryModel,
    target: &str,
    name: &str,
    target_ids: &[usize],
) -> String {
    let mut rows: BTreeSet<(u32, u32, &'static str, String, String)> = BTreeSet::new();
    for (caller_id, call_sites) in model.sites.iter().enumerate() {
        let caller = &model.callables[caller_id];
        for site in call_sites {
            let (line, col) = match site {
                QueryCallSite::Direct { line, col, .. }
                | QueryCallSite::Method { line, col, .. } => (*line, *col),
            };
            for callee_id in model.resolve_site(site) {
                if target_ids.contains(&callee_id) {
                    let callee = &model.callables[callee_id];
                    rows.insert((
                        line,
                        col,
                        caller.kind,
                        caller.name.clone(),
                        callee.name.clone(),
                    ));
                }
            }
        }
    }
    let mut out = format!("callers {target} {name}\n");
    out.push_str(&render_query_targets(model, target_ids));
    writeln!(out, "callers={}", rows.len()).expect("write to string");
    for (line, col, kind, caller, callee) in rows {
        writeln!(out, "  {line}:{col} {kind} {caller} -> {callee}").expect("write to string");
    }
    out
}

fn render_reaching_tests_model(
    model: &QueryModel,
    target: &str,
    name: &str,
    target_ids: &[usize],
) -> String {
    use std::collections::VecDeque;
    let edges = model.edges();
    let mut reaching: Vec<(String, String)> = Vec::new();
    for (test_id, callable) in model.callables.iter().enumerate() {
        if callable.kind != "test" {
            continue;
        }
        let mut parents: Vec<Option<usize>> = vec![None; model.callables.len()];
        let mut visited = vec![false; model.callables.len()];
        let mut queue = VecDeque::new();
        visited[test_id] = true;
        queue.push_back(test_id);
        let mut found: Option<usize> = None;
        while let Some(current) = queue.pop_front() {
            for &next in &edges[current] {
                if visited[next] {
                    continue;
                }
                visited[next] = true;
                parents[next] = Some(current);
                if target_ids.contains(&next) {
                    found = Some(next);
                    break;
                }
                queue.push_back(next);
            }
            if found.is_some() {
                break;
            }
        }
        let Some(mut current) = found else {
            continue;
        };
        let mut path = Vec::new();
        while current != test_id {
            path.push(model.callables[current].name.clone());
            current = parents[current].expect("path parent");
        }
        path.reverse();
        reaching.push((callable.name.clone(), path.join(" -> ")));
    }
    reaching.sort();
    let mut out = format!("reaching-tests {target} {name}\n");
    out.push_str(&render_query_targets(model, target_ids));
    writeln!(out, "tests={}", reaching.len()).expect("write to string");
    for (test, path) in reaching {
        writeln!(out, "  {test} path={path}").expect("write to string");
    }
    out
}

fn resolve_query_targets(
    model: &QueryModel,
    target: &str,
    name: &str,
) -> Result<Vec<usize>, String> {
    let ids = model.resolve_target(name);
    if ids.is_empty() {
        return Err(format!(
            "no callable declaration named `{name}` in `{target}`"
        ));
    }
    Ok(ids)
}

/// Deterministic single-file syntactic callers query (D408): call sites in
/// functions, impl methods, and tests whose syntactic callee resolves to the
/// named declaration. Does not compile, resolve imports, or infer receiver
/// types; method names fall back to all in-file `*.method` declarations.
pub fn callers_file(root: &Path, target: &str, name: &str) -> Result<String, String> {
    let (_, program) = read_parse_target(root, target)?;
    let model = QueryModel::build(&program);
    let target_ids = resolve_query_targets(&model, target, name)?;
    Ok(render_callers_model(&model, target, name, &target_ids))
}

/// Deterministic single-file reaching-tests query (D408): declared tests that
/// transitively call the named declaration through the in-file syntactic call
/// graph, with the shortest deterministic callee path.
pub fn reaching_tests_file(root: &Path, target: &str, name: &str) -> Result<String, String> {
    let (_, program) = read_parse_target(root, target)?;
    let model = QueryModel::build(&program);
    let target_ids = resolve_query_targets(&model, target, name)?;
    Ok(render_reaching_tests_model(
        &model,
        target,
        name,
        &target_ids,
    ))
}

fn compile_file_to_mir(root: &Path, target: &str) -> Result<octo_compiler::mir::Program, String> {
    let candidate = Path::new(target);
    let path = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let source = fs::read_to_string(&path).map_err(|e| format!("cannot read `{target}`: {e}"))?;
    compile_to_mir(&source, target).map_err(|error| error.render())
}

pub const BENCH_HEADER: &str = "# octo bench baseline v1";

/// Host/toolchain context recorded with every compiler benchmark number (D386).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchContext {
    pub host: String,
    pub rustc: String,
    pub clang: String,
    pub fixture: String,
    pub samples: usize,
}

/// Median compiler self-profile timings in milliseconds (D386).
#[derive(Clone, Debug, PartialEq)]
pub struct BenchRun {
    pub context: BenchContext,
    pub metrics: BTreeMap<String, f64>,
}

const BENCH_METRICS: &[&str] = &[
    "front_resolve_ms",
    "borrow_ms",
    "lower_ms",
    "strip_ms",
    "emit_ll_ms",
    "total_ms",
];

fn command_version(program: &str) -> String {
    match Command::new(program).arg("--version").output() {
        Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string(),
        _ => "unknown".to_string(),
    }
}

fn median_ms(samples: &mut [Duration]) -> f64 {
    samples.sort();
    samples[samples.len() / 2].as_secs_f64() * 1000.0
}

/// Measure compiler phase medians for `fixture` (D386). No timeout or budget
/// is enforced; these are development-loop observations only.
pub fn measure_bench(root: &Path, fixture: &str, samples: usize) -> Result<BenchRun, String> {
    if samples == 0 {
        return Err("benchmark samples must be at least 1".to_string());
    }
    let path = root.join(fixture);
    let source = fs::read_to_string(&path).map_err(|e| format!("cannot read `{fixture}`: {e}"))?;
    let mut front = Vec::with_capacity(samples);
    let mut borrow = Vec::with_capacity(samples);
    let mut lower = Vec::with_capacity(samples);
    let mut strip = Vec::with_capacity(samples);
    let mut emit = Vec::with_capacity(samples);
    let mut total = Vec::with_capacity(samples);
    for sample in 0..samples {
        let (mir, _removed, mut profile) = octo_compiler::compile_to_mir_stripping_profiled(
            &source,
            fixture,
            StripChecksMode::Proved,
        )
        .map_err(|error| error.render())?;
        let started = Instant::now();
        let _ir = emit_ll(&mir);
        profile.emit_ll = started.elapsed();
        let _ = sample;
        front.push(profile.front_resolve);
        borrow.push(profile.borrow);
        lower.push(profile.lower);
        strip.push(profile.strip);
        emit.push(profile.emit_ll);
        total.push(profile.total());
    }
    let clang = std::env::var("OCTO_CLANG")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "clang-19".to_string());
    let context = BenchContext {
        host: format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH),
        rustc: command_version("rustc"),
        clang: command_version(&clang),
        fixture: fixture.to_string(),
        samples,
    };
    let mut metrics = BTreeMap::new();
    metrics.insert("front_resolve_ms".to_string(), median_ms(&mut front));
    metrics.insert("borrow_ms".to_string(), median_ms(&mut borrow));
    metrics.insert("lower_ms".to_string(), median_ms(&mut lower));
    metrics.insert("strip_ms".to_string(), median_ms(&mut strip));
    metrics.insert("emit_ll_ms".to_string(), median_ms(&mut emit));
    metrics.insert("total_ms".to_string(), median_ms(&mut total));
    Ok(BenchRun { context, metrics })
}

/// Render a saved baseline with host/toolchain context on the numbers (D386).
pub fn render_bench_baseline(run: &BenchRun) -> String {
    let mut out = String::new();
    writeln!(out, "{BENCH_HEADER}").expect("write to string");
    writeln!(out, "host={}", run.context.host).expect("write to string");
    writeln!(out, "rustc={}", run.context.rustc).expect("write to string");
    writeln!(out, "clang={}", run.context.clang).expect("write to string");
    writeln!(out, "fixture={}", run.context.fixture).expect("write to string");
    writeln!(out, "samples={}", run.context.samples).expect("write to string");
    for name in BENCH_METRICS {
        let value = run.metrics.get(*name).copied().unwrap_or(0.0);
        writeln!(out, "{name}={value:.3}").expect("write to string");
    }
    out
}

/// Parse a saved benchmark baseline, rejecting malformed headers/metrics.
pub fn parse_bench_baseline(text: &str) -> Result<BenchRun, String> {
    let mut lines = text.lines();
    let header = lines
        .next()
        .ok_or_else(|| "benchmark baseline is empty".to_string())?;
    if header.trim() != BENCH_HEADER {
        return Err(format!(
            "unsupported benchmark baseline header `{}` (expected `{BENCH_HEADER}`)",
            header.trim()
        ));
    }
    let mut host = None;
    let mut rustc = None;
    let mut clang = None;
    let mut fixture = None;
    let mut samples = None;
    let mut metrics = BTreeMap::new();
    for (index, line) in lines.enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("malformed baseline line {}: `{line}`", index + 2))?;
        match key {
            "host" => host = Some(value.to_string()),
            "rustc" => rustc = Some(value.to_string()),
            "clang" => clang = Some(value.to_string()),
            "fixture" => fixture = Some(value.to_string()),
            "samples" => {
                samples = Some(
                    value
                        .parse::<usize>()
                        .map_err(|_| format!("invalid sample count `{value}`"))?,
                )
            }
            name if BENCH_METRICS.contains(&name) => {
                let parsed = value
                    .parse::<f64>()
                    .map_err(|_| format!("invalid metric value `{value}` for `{name}`"))?;
                if !parsed.is_finite() || parsed < 0.0 {
                    return Err(format!("metric `{name}` must be finite and non-negative"));
                }
                metrics.insert(name.to_string(), parsed);
            }
            other => return Err(format!("unknown benchmark baseline key `{other}`")),
        }
    }
    for name in BENCH_METRICS {
        if !metrics.contains_key(*name) {
            return Err(format!("benchmark baseline is missing metric `{name}`"));
        }
    }
    Ok(BenchRun {
        context: BenchContext {
            host: host.ok_or_else(|| "benchmark baseline is missing `host`".to_string())?,
            rustc: rustc.ok_or_else(|| "benchmark baseline is missing `rustc`".to_string())?,
            clang: clang.ok_or_else(|| "benchmark baseline is missing `clang`".to_string())?,
            fixture: fixture
                .ok_or_else(|| "benchmark baseline is missing `fixture`".to_string())?,
            samples: samples
                .ok_or_else(|| "benchmark baseline is missing `samples`".to_string())?,
        },
        metrics,
    })
}

/// Compare current self-profile medians against a saved baseline. Returns the
/// deterministic report and whether any metric exceeded `tolerance_pct`
/// (D386 ratchet).
pub fn compare_bench_runs(
    baseline: &BenchRun,
    current: &BenchRun,
    tolerance_pct: f64,
) -> Result<(String, bool), String> {
    if !tolerance_pct.is_finite() || tolerance_pct < 0.0 {
        return Err("tolerance must be a finite non-negative percentage".to_string());
    }
    let mut out = String::new();
    writeln!(out, "tolerance={tolerance_pct:.1}%").expect("write to string");
    writeln!(
        out,
        "baseline_context: host={} rustc=\"{}\" clang=\"{}\" fixture={} samples={}",
        baseline.context.host,
        baseline.context.rustc,
        baseline.context.clang,
        baseline.context.fixture,
        baseline.context.samples
    )
    .expect("write to string");
    writeln!(
        out,
        "current_context: host={} rustc=\"{}\" clang=\"{}\" fixture={} samples={}",
        current.context.host,
        current.context.rustc,
        current.context.clang,
        current.context.fixture,
        current.context.samples
    )
    .expect("write to string");
    let mut regressed = 0usize;
    for name in BENCH_METRICS {
        let base = *baseline
            .metrics
            .get(*name)
            .ok_or_else(|| format!("baseline is missing metric `{name}`"))?;
        let now = *current
            .metrics
            .get(*name)
            .ok_or_else(|| format!("current run is missing metric `{name}`"))?;
        let delta = if base > 0.0 {
            (now - base) / base * 100.0
        } else if now > 0.0 {
            f64::INFINITY
        } else {
            0.0
        };
        let is_regressed = if base > 0.0 {
            delta > tolerance_pct
        } else {
            now > 0.0
        };
        if is_regressed {
            regressed += 1;
        }
        let delta_text = if delta.is_finite() {
            format!("{delta:+.1}%")
        } else {
            "+inf%".to_string()
        };
        writeln!(
            out,
            "{name}: baseline={base:.3}ms current={now:.3}ms delta={delta_text} status={}",
            if is_regressed { "regressed" } else { "ok" }
        )
        .expect("write to string");
    }
    writeln!(
        out,
        "summary: metrics={} regressed={regressed}",
        BENCH_METRICS.len()
    )
    .expect("write to string");
    Ok((out, regressed > 0))
}

/// Save a measured compiler self-profile baseline to `path` (D386).
pub fn bench_save(
    root: &Path,
    path: &str,
    fixture: &str,
    samples: usize,
) -> Result<String, String> {
    let run = measure_bench(root, fixture, samples)?;
    let text = render_bench_baseline(&run);
    fs::write(path, text).map_err(|e| format!("cannot write `{path}`: {e}"))?;
    Ok(format!(
        "bench save: path={path}\nhost={}\nrustc={}\nclang={}\nfixture={} samples={}\n",
        run.context.host,
        run.context.rustc,
        run.context.clang,
        run.context.fixture,
        run.context.samples
    ))
}

/// Compare a fresh compiler self-profile run against saved baseline `path`
/// (D386). Returns the report and whether the ratchet regressed.
pub fn bench_compare(
    root: &Path,
    path: &str,
    fixture: &str,
    samples: usize,
    tolerance_pct: f64,
) -> Result<(String, bool), String> {
    let baseline_text =
        fs::read_to_string(path).map_err(|e| format!("cannot read `{path}`: {e}"))?;
    let baseline = parse_bench_baseline(&baseline_text)?;
    let current = measure_bench(root, fixture, samples)?;
    let (mut report, regressed) = compare_bench_runs(&baseline, &current, tolerance_pct)?;
    let mut prefixed = format!("bench compare: baseline={path}\n");
    prefixed.push_str(&report);
    report = prefixed;
    Ok((report, regressed))
}

/// Render deterministic V1 legality findings for `target` (D267). One finding
/// per line in the same canonical order/format as the analysis API; no
/// transformation or CLI diagnostic surface is added.
pub fn legality_file(root: &Path, target: &str) -> Result<String, String> {
    let program = compile_file_to_mir(root, target)?;
    let mut queries = octo_compiler::query::AnalysisQueries::new(
        &program,
        octo_compiler::target::TargetProfile::native(),
    );
    let findings = queries.legality();
    let mut out = String::new();
    for finding in findings {
        out.push_str(&finding.render());
        out.push('\n');
    }
    Ok(out)
}

/// Render deterministic V1 legality findings with attached proof-lite clause
/// evidence for `target` (D270). Uses the same front end, borrow check, and
/// lowering as `compile_to_mir`, then runs proof-lite on the typed HIR and
/// prints each finding followed by indented evidence lines.
pub fn legality_evidence_file(root: &Path, target: &str) -> Result<String, String> {
    let candidate = Path::new(target);
    let path = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let source = fs::read_to_string(&path).map_err(|e| format!("cannot read `{target}`: {e}"))?;
    let hir = octo_compiler::compile_to_hir(&source, target).map_err(|error| error.render())?;
    if let Err(diagnostics) = octo_compiler::borrow::check(&hir) {
        let error = octo_compiler::CompileError {
            sources: hir.sources.clone(),
            diagnostics,
        };
        return Err(error.render());
    }
    let program = octo_compiler::lower::lower(&hir);
    let report = octo_compiler::prove::prove(&hir);
    let mut queries = octo_compiler::query::AnalysisQueries::new(
        &program,
        octo_compiler::target::TargetProfile::native(),
    );
    let findings = queries.legality_with_proof(&report);
    let mut out = String::new();
    for finding in findings {
        out.push_str(&finding.render_with_evidence());
        out.push('\n');
    }
    Ok(out)
}

/// Render deterministic V2 plan recipes for `target` (D267) using the default
/// native target profile. Plans never select an alternative; legal loop-only
/// programs produce empty output.
pub fn plans_file(root: &Path, target: &str) -> Result<String, String> {
    let program = compile_file_to_mir(root, target)?;
    let mut queries = octo_compiler::query::AnalysisQueries::new(
        &program,
        octo_compiler::target::TargetProfile::native(),
    );
    let plans = queries.plans();
    let rendered = octo_compiler::plan::render(plans);
    if rendered.is_empty() {
        Ok(rendered)
    } else {
        Ok(format!("{rendered}\n"))
    }
}

/// Render deterministic before/after MIR/CFG/machine-IR dumps for the
/// canonical pass order with proof-lite minted facts (D403). The pass manager
/// is never selected by the default compiler pipeline, so default compiler
/// output is unchanged.
pub fn pass_dump_file(root: &Path, target: &str) -> Result<String, String> {
    let candidate = Path::new(target);
    let path = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let source = fs::read_to_string(&path).map_err(|e| format!("cannot read `{target}`: {e}"))?;
    let hir = octo_compiler::compile_to_hir(&source, target).map_err(|error| error.render())?;
    if let Err(diagnostics) = octo_compiler::borrow::check(&hir) {
        let error = octo_compiler::CompileError {
            sources: hir.sources.clone(),
            diagnostics,
        };
        return Err(error.render());
    }
    let program = octo_compiler::lower::lower(&hir);
    let facts = octo_compiler::prove::proved_check_facts(&hir);
    let verified = octo_compiler::pass::verify(program).map_err(|error| error.render())?;
    let context = octo_compiler::pass::PassContext::new().with_proved_checks(&facts);
    let run = octo_compiler::pass::PassManager::canonical()
        .run(verified, &context)
        .map_err(|error| error.render())?;
    Ok(run.render())
}

/// Repository bless path for a `tests/pass` corpus snapshot (D403): write the
/// deterministic canonical pass dump to the sibling `expected.dump`. Refuses
/// paths outside `tests/pass` or inputs not named `input.octo`.
pub fn pass_dump_bless_file(root: &Path, target: &str) -> Result<String, String> {
    let candidate = Path::new(target);
    let path = if candidate.is_absolute() {
        candidate.to_path_buf()
    } else {
        root.join(candidate)
    };
    let canonical =
        fs::canonicalize(&path).map_err(|e| format!("cannot resolve `{target}`: {e}"))?;
    let corpus = fs::canonicalize(root.join("tests/pass"))
        .map_err(|e| format!("cannot resolve `tests/pass`: {e}"))?;
    if canonical.file_name().and_then(|name| name.to_str()) != Some("input.octo")
        || canonical.parent().and_then(|parent| parent.parent()) != Some(corpus.as_path())
    {
        return Err(format!(
            "cannot bless `{target}`: expected tests/pass/<case>/input.octo"
        ));
    }
    let dump = pass_dump_file(root, target)?;
    let dump_path = canonical
        .parent()
        .expect("input path has parent")
        .join("expected.dump");
    fs::write(&dump_path, &dump).map_err(|e| format!("cannot write `expected.dump`: {e}"))?;
    let case = canonical
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("unknown");
    Ok(format!("blessed tests/pass/{case}/expected.dump\n"))
}

/// Render deterministic S3a owned x86-64 textual assembly for `target`
/// (D277) for the supported scalar MIR subset. Unsupported constructs return
/// one rendered diagnostic per line; no assembly or fallback is produced.
pub fn x86_64_file(root: &Path, target: &str) -> Result<String, String> {
    let program = compile_file_to_mir(root, target)?;
    match octo_compiler::x86_64::lower(&program) {
        Ok(assembly) => Ok(assembly),
        Err(errors) => Err(errors
            .iter()
            .map(|error| error.render())
            .collect::<Vec<_>>()
            .join("\n")),
    }
}

/// Run the three-way differential comparison for `target` (D276/D277):
/// interpreter (`interp::run`), the canonical LLVM path via the embedded
/// runtime, and the owned S3a x86-64 assembly slice. Reports deterministic
/// output/trap diagnostics; unsupported owned constructs are listed
/// explicitly and never silently fall back to LLVM.
pub fn differential_file(root: &Path, target: &str) -> Result<String, String> {
    let program = compile_file_to_mir(root, target)?;
    run_differential(&program, target).map(|(report, _)| report)
}

/// Deterministic seeded differential fuzzing over the supported owned subset
/// (D308, D382). Each generated program is compiled through the canonical
/// front end and compared across interpreter, LLVM, and owned x86-64
/// execution. Cases are grouped into deterministic feature families and
/// complexity levels with versioned replay tokens (`octo-fuzz-v1:...`).
pub struct DifferentialFuzz {
    pub report: String,
    pub failures: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FuzzFamily {
    Scalar,
    Structs,
    Enums,
    Generics,
    Contracts,
    Traits,
    Patterns,
    Aggregates,
    Parallel,
    Nested,
    Strings,
    Tuples,
    Vectors,
    Loops,
    Operators,
    Refs,
    Recursion,
    Booleans,
    Constants,
    Bindings,
    Comparisons,
    Mixed,
    Arithmetic,
    Lists,
    Ownership,
    Control,
    Methods,
}

impl FuzzFamily {
    const ALL: [FuzzFamily; 27] = [
        FuzzFamily::Scalar,
        FuzzFamily::Structs,
        FuzzFamily::Enums,
        FuzzFamily::Generics,
        FuzzFamily::Contracts,
        FuzzFamily::Traits,
        FuzzFamily::Patterns,
        FuzzFamily::Aggregates,
        FuzzFamily::Parallel,
        FuzzFamily::Nested,
        FuzzFamily::Strings,
        FuzzFamily::Tuples,
        FuzzFamily::Vectors,
        FuzzFamily::Loops,
        FuzzFamily::Operators,
        FuzzFamily::Refs,
        FuzzFamily::Recursion,
        FuzzFamily::Booleans,
        FuzzFamily::Constants,
        FuzzFamily::Bindings,
        FuzzFamily::Comparisons,
        FuzzFamily::Mixed,
        FuzzFamily::Arithmetic,
        FuzzFamily::Lists,
        FuzzFamily::Ownership,
        FuzzFamily::Control,
        FuzzFamily::Methods,
    ];

    fn name(self) -> &'static str {
        match self {
            FuzzFamily::Scalar => "scalar",
            FuzzFamily::Structs => "structs",
            FuzzFamily::Enums => "enums",
            FuzzFamily::Generics => "generics",
            FuzzFamily::Contracts => "contracts",
            FuzzFamily::Traits => "traits",
            FuzzFamily::Patterns => "patterns",
            FuzzFamily::Aggregates => "aggregates",
            FuzzFamily::Parallel => "parallel",
            FuzzFamily::Nested => "nested",
            FuzzFamily::Strings => "strings",
            FuzzFamily::Tuples => "tuples",
            FuzzFamily::Vectors => "vectors",
            FuzzFamily::Loops => "loops",
            FuzzFamily::Operators => "operators",
            FuzzFamily::Refs => "refs",
            FuzzFamily::Recursion => "recursion",
            FuzzFamily::Booleans => "booleans",
            FuzzFamily::Constants => "constants",
            FuzzFamily::Bindings => "bindings",
            FuzzFamily::Comparisons => "comparisons",
            FuzzFamily::Mixed => "mixed",
            FuzzFamily::Arithmetic => "arithmetic",
            FuzzFamily::Lists => "lists",
            FuzzFamily::Ownership => "ownership",
            FuzzFamily::Control => "control",
            FuzzFamily::Methods => "methods",
        }
    }

    fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|family| family.name() == name)
    }

    fn salt(self) -> u64 {
        match self {
            FuzzFamily::Scalar => 0x1111_1111_1111_1111,
            FuzzFamily::Structs => 0x2222_2222_2222_2222,
            FuzzFamily::Enums => 0x3333_3333_3333_3333,
            FuzzFamily::Generics => 0x4444_4444_4444_4444,
            FuzzFamily::Contracts => 0x5555_5555_5555_5555,
            FuzzFamily::Traits => 0x6666_6666_6666_6666,
            FuzzFamily::Patterns => 0x7777_7777_7777_7777,
            FuzzFamily::Aggregates => 0x8888_8888_8888_8888,
            FuzzFamily::Parallel => 0x9999_9999_9999_9999,
            FuzzFamily::Nested => 0xaaaa_aaaa_aaaa_aaaa,
            FuzzFamily::Strings => 0xbbbb_bbbb_bbbb_bbbb,
            FuzzFamily::Tuples => 0xcccc_cccc_cccc_cccc,
            FuzzFamily::Vectors => 0xdddd_dddd_dddd_dddd,
            FuzzFamily::Loops => 0xeeee_eeee_eeee_eeee,
            FuzzFamily::Operators => 0xffff_ffff_ffff_ffff,
            FuzzFamily::Refs => 0xabcd_abcd_abcd_abcd,
            FuzzFamily::Recursion => 0x1234_5678_9abc_def0,
            FuzzFamily::Booleans => 0x2468_ace0_1357_9bdf,
            FuzzFamily::Constants => 0x0f0f_f0f0_1234_5678,
            FuzzFamily::Bindings => 0x5a5a_a5a5_5a5a_a5a5,
            FuzzFamily::Comparisons => 0x0bad_f00d_cafe_beef,
            FuzzFamily::Mixed => 0x0c0f_fee0_dead_1111,
            FuzzFamily::Arithmetic => 0xa11c_e5a1_7b0d_c0de,
            FuzzFamily::Lists => 0x1157_1157_c0de_1157,
            FuzzFamily::Ownership => 0x0b0e_0011_7a11_0001,
            FuzzFamily::Control => 0x0c0a_7201_c0de_0001,
            FuzzFamily::Methods => 0x0e7b_0d51_c0de_0001,
        }
    }
}

const FUZZ_TOKEN_PREFIX: &str = "octo-fuzz-v1";
const FUZZ_MAX_LEVEL: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FuzzCase {
    seed: u64,
    index: u32,
    family: FuzzFamily,
    level: u32,
}

impl FuzzCase {
    fn token(self) -> String {
        format!(
            "{FUZZ_TOKEN_PREFIX}:{}:{}:{}:{}",
            self.seed,
            self.index,
            self.family.name(),
            self.level
        )
    }

    fn parse(token: &str) -> Result<Self, String> {
        let parts: Vec<&str> = token.split(':').collect();
        let expected = format!("{FUZZ_TOKEN_PREFIX}:<seed>:<index>:<family>:<level>");
        if parts.len() != 5 || parts[0] != FUZZ_TOKEN_PREFIX {
            return Err(format!(
                "invalid fuzz replay token `{token}` (expected `{expected}`)"
            ));
        }
        let seed = parts[1]
            .parse::<u64>()
            .map_err(|_| format!("invalid fuzz replay seed `{}` in `{token}`", parts[1]))?;
        let index = parts[2]
            .parse::<u32>()
            .map_err(|_| format!("invalid fuzz replay index `{}` in `{token}`", parts[2]))?;
        let family = FuzzFamily::parse(parts[3]).ok_or_else(|| {
            format!(
                "unknown fuzz family `{}` in `{token}` (expected one of scalar, structs, enums, generics, contracts, traits, patterns, aggregates, parallel, nested, strings, tuples, vectors, loops, operators, refs, recursion, booleans, constants, bindings, comparisons, mixed, arithmetic, lists, ownership, control, methods)",
                parts[3]
            )
        })?;
        let level = parts[4]
            .parse::<u32>()
            .map_err(|_| format!("invalid fuzz replay level `{}` in `{token}`", parts[4]))?;
        if level > FUZZ_MAX_LEVEL {
            return Err(format!(
                "fuzz replay level {level} exceeds maximum {FUZZ_MAX_LEVEL} in `{token}`"
            ));
        }
        Ok(FuzzCase {
            seed,
            index,
            family,
            level,
        })
    }
}

fn plan_fuzz_case(seed: u64, index: u32) -> FuzzCase {
    let mut rng = FuzzRng::new(seed ^ (index as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
    let family = FuzzFamily::ALL[rng.below(FuzzFamily::ALL.len() as u64) as usize];
    let level = rng.below(FUZZ_MAX_LEVEL as u64 + 1) as u32;
    FuzzCase {
        seed,
        index,
        family,
        level,
    }
}

fn run_fuzz_case(case: &FuzzCase) -> Result<(String, bool), String> {
    let source = generate_case_source(case);
    let target = format!("fuzz_{}_{}.octo", case.seed, case.index);
    compile_to_mir(&source, &target)
        .map_err(|error| {
            format!(
                "fuzz replay={} compile error:\n{}\nsource:\n{}",
                case.token(),
                error.render(),
                source
            )
        })
        .and_then(|program| run_differential(&program, &target))
}

fn minimize_failing_case<F>(case: &FuzzCase, mut is_failure: F) -> Result<FuzzCase, String>
where
    F: FnMut(&FuzzCase) -> Result<bool, String>,
{
    for level in 0..case.level {
        let candidate = FuzzCase { level, ..*case };
        if is_failure(&candidate)? {
            return Ok(candidate);
        }
    }
    Ok(*case)
}

fn record_fuzz_case(
    report: &mut String,
    case: &FuzzCase,
    seed_prefix: Option<u64>,
    minimize: bool,
) -> Result<(u32, usize), String> {
    let (case_report, ok) = run_fuzz_case(case)?;
    let prefix = match seed_prefix {
        Some(seed) => format!("seed {seed} "),
        None => String::new(),
    };
    if ok {
        let _ = writeln!(
            report,
            "{prefix}case {}: ok replay={}",
            case.index,
            case.token()
        );
        Ok((1, 0))
    } else {
        let _ = writeln!(
            report,
            "{prefix}case {}: mismatch replay={}",
            case.index,
            case.token()
        );
        for line in case_report.lines() {
            let _ = writeln!(report, "  {line}");
        }
        if minimize {
            let minimized = minimize_failing_case(case, |candidate| {
                let (_, ok) = run_fuzz_case(candidate)?;
                Ok(!ok)
            })?;
            let _ = writeln!(report, "  minimized replay={}", minimized.token());
            if minimized != *case {
                let source = generate_case_source(&minimized);
                let _ = writeln!(report, "  minimized source:");
                for line in source.lines() {
                    let _ = writeln!(report, "    {line}");
                }
            }
        }
        Ok((0, 1))
    }
}

pub fn differential_fuzz(seed: u64, cases: u32) -> Result<DifferentialFuzz, String> {
    if cases == 0 {
        return Err("fuzz run requires at least one case".to_string());
    }
    let mut report = String::new();
    let _ = writeln!(report, "fuzz seed={seed} cases={cases}");
    let mut matched = 0u32;
    let mut failures = 0usize;
    for index in 0..cases {
        let case = plan_fuzz_case(seed, index);
        let (ok, failed) = record_fuzz_case(&mut report, &case, None, true)?;
        matched += ok;
        failures += failed;
    }
    let _ = writeln!(report, "summary: matched={matched} failed={failures}");
    Ok(DifferentialFuzz { report, failures })
}

pub fn differential_fuzz_range(
    first_seed: u64,
    last_seed: u64,
    cases: u32,
) -> Result<DifferentialFuzz, String> {
    if first_seed > last_seed {
        return Err(format!(
            "fuzz seed range `{first_seed}-{last_seed}` starts after it ends"
        ));
    }
    if cases == 0 {
        return Err("fuzz run requires at least one case".to_string());
    }
    let mut report = String::new();
    let _ = writeln!(report, "fuzz seeds={first_seed}-{last_seed} cases={cases}");
    let mut matched = 0u32;
    let mut failures = 0usize;
    for seed in first_seed..=last_seed {
        for index in 0..cases {
            let case = plan_fuzz_case(seed, index);
            let (ok, failed) = record_fuzz_case(&mut report, &case, Some(seed), true)?;
            matched += ok;
            failures += failed;
        }
    }
    let _ = writeln!(report, "summary: matched={matched} failed={failures}");
    Ok(DifferentialFuzz { report, failures })
}

pub fn differential_fuzz_replay(token: &str) -> Result<DifferentialFuzz, String> {
    let case = FuzzCase::parse(token)?;
    let mut report = String::new();
    let _ = writeln!(report, "fuzz replay={}", case.token());
    let (matched, failures) = record_fuzz_case(&mut report, &case, None, true)?;
    let _ = writeln!(report, "summary: matched={matched} failed={failures}");
    Ok(DifferentialFuzz { report, failures })
}

fn run_differential(
    program: &octo_compiler::mir::Program,
    target: &str,
) -> Result<(String, bool), String> {
    let interpreter = octo_compiler::interp::run(program);
    let llvm_ir = octo_compiler::emit_ll(program);
    let owned = octo_compiler::x86_64::lower(program);

    let counter = TEMP_DIFF_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "octo-dev-differential-{}-{counter}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).map_err(|e| format!("cannot create `{}`: {e}", dir.display()))?;
    let result = (|| -> Result<(String, bool), String> {
        let llvm_exe = dir.join("llvm-native");
        octo_compiler::driver::compile_ll_to_exe(&llvm_ir, &llvm_exe)?;
        let llvm_run = run_native(&llvm_exe)?;

        let mut out = String::new();
        let _ = writeln!(out, "source: {target}");
        match &interpreter {
            octo_compiler::interp::RunResult::Ok { stdout } => {
                let _ = writeln!(
                    out,
                    "interpreter: ok stdout={}",
                    quote_outline_string(stdout)
                );
            }
            octo_compiler::interp::RunResult::Trap { stdout, trap } => {
                let _ = writeln!(
                    out,
                    "interpreter: trap stdout={} message={}",
                    quote_outline_string(stdout),
                    quote_outline_string(&trap.message(target))
                );
            }
        }
        let llvm_ok = matches_native(&interpreter, &llvm_run, target);
        write_native_line(&mut out, "llvm", &interpreter, &llvm_run, target);

        let owned_ok = match &owned {
            Ok(assembly) => {
                let owned_exe = dir.join("owned-native");
                octo_compiler::driver::compile_asm_to_exe(assembly, &owned_exe)?;
                let owned_run = run_native(&owned_exe)?;
                write_native_line(&mut out, "owned-x86-64", &interpreter, &owned_run, target);
                matches_native(&interpreter, &owned_run, target)
            }
            Err(errors) => {
                let _ = writeln!(out, "owned-x86-64: unsupported ({})", errors.len());
                for error in errors {
                    let _ = writeln!(out, "  {}", error.render());
                }
                false
            }
        };
        let _ = writeln!(out, "match: llvm-interpreter={llvm_ok} owned={owned_ok}");
        Ok((out, llvm_ok && owned_ok))
    })();
    let _ = fs::remove_dir_all(&dir);
    result
}

struct FuzzRng {
    state: u64,
}

impl FuzzRng {
    fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9e37_79b9_7f4a_7c15,
        }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

fn fuzz_int_expr(rng: &mut FuzzRng, vars: &[&str], depth: u32) -> String {
    if depth == 0 {
        if rng.below(2) == 0 || vars.is_empty() {
            return (rng.below(9) + 1).to_string();
        }
        return vars[rng.below(vars.len() as u64) as usize].to_string();
    }
    match rng.below(8) {
        0 => format!(
            "({} + {})",
            fuzz_int_expr(rng, vars, depth - 1),
            fuzz_int_expr(rng, vars, depth - 1)
        ),
        1 => format!(
            "({} - {})",
            fuzz_int_expr(rng, vars, depth - 1),
            fuzz_int_expr(rng, vars, depth - 1)
        ),
        2 => format!(
            "({} * {})",
            fuzz_int_expr(rng, vars, depth - 1),
            fuzz_int_expr(rng, vars, depth - 1)
        ),
        3 => format!(
            "({} / {})",
            fuzz_int_expr(rng, vars, depth - 1),
            rng.below(9) + 1
        ),
        4 => format!(
            "({} % {})",
            fuzz_int_expr(rng, vars, depth - 1),
            rng.below(9) + 1
        ),
        5 => format!("-{}", fuzz_int_expr(rng, vars, depth - 1)),
        _ => fuzz_int_expr(rng, vars, 0),
    }
}

fn fuzz_bool_expr(rng: &mut FuzzRng, vars: &[&str], depth: u32) -> String {
    if depth == 0 || rng.below(3) == 0 {
        let op = ["==", "!=", "<", "<=", ">", ">="][rng.below(6) as usize];
        return format!(
            "({} {} {})",
            fuzz_int_expr(rng, vars, 1),
            op,
            fuzz_int_expr(rng, vars, 1)
        );
    }
    match rng.below(4) {
        0 => format!("not {}", fuzz_bool_expr(rng, vars, depth - 1)),
        1 => format!(
            "({} and {})",
            fuzz_bool_expr(rng, vars, depth - 1),
            fuzz_bool_expr(rng, vars, depth - 1)
        ),
        2 => format!(
            "({} or {})",
            fuzz_bool_expr(rng, vars, depth - 1),
            fuzz_bool_expr(rng, vars, depth - 1)
        ),
        _ => {
            let op = ["==", "!=", "<", "<=", ">", ">="][rng.below(6) as usize];
            format!(
                "({} {} {})",
                fuzz_int_expr(rng, vars, 1),
                op,
                fuzz_int_expr(rng, vars, 1)
            )
        }
    }
}

fn generate_case_source(case: &FuzzCase) -> String {
    let seed = case
        .seed
        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
        .wrapping_add(case.index as u64)
        .wrapping_add(case.family.salt());
    let mut rng = FuzzRng::new(seed);
    match case.family {
        FuzzFamily::Scalar => generate_scalar_family(&mut rng, case.level),
        FuzzFamily::Structs => generate_struct_family(&mut rng, case.level),
        FuzzFamily::Enums => generate_enum_family(&mut rng, case.level),
        FuzzFamily::Generics => generate_generic_family(&mut rng, case.level),
        FuzzFamily::Contracts => generate_contract_family(&mut rng, case.level),
        FuzzFamily::Traits => generate_trait_family(&mut rng, case.level),
        FuzzFamily::Patterns => generate_pattern_family(&mut rng, case.level),
        FuzzFamily::Aggregates => generate_aggregate_family(&mut rng, case.level),
        FuzzFamily::Parallel => generate_parallel_family(&mut rng, case.level),
        FuzzFamily::Nested => generate_nested_family(&mut rng, case.level),
        FuzzFamily::Strings => generate_strings_family(&mut rng, case.level),
        FuzzFamily::Tuples => generate_tuple_family(&mut rng, case.level),
        FuzzFamily::Vectors => generate_vector_family(&mut rng, case.level),
        FuzzFamily::Loops => generate_loops_family(&mut rng, case.level),
        FuzzFamily::Operators => generate_operator_family(&mut rng, case.level),
        FuzzFamily::Refs => generate_refs_family(&mut rng, case.level),
        FuzzFamily::Recursion => generate_recursion_family(&mut rng, case.level),
        FuzzFamily::Booleans => generate_booleans_family(&mut rng, case.level),
        FuzzFamily::Constants => generate_constants_family(&mut rng, case.level),
        FuzzFamily::Bindings => generate_bindings_family(&mut rng, case.level),
        FuzzFamily::Comparisons => generate_comparisons_family(&mut rng, case.level),
        FuzzFamily::Mixed => generate_mixed_family(&mut rng, case.level),
        FuzzFamily::Arithmetic => generate_arithmetic_family(&mut rng, case.level),
        FuzzFamily::Lists => generate_lists_family(&mut rng, case.level),
        FuzzFamily::Ownership => generate_ownership_family(&mut rng, case.level),
        FuzzFamily::Control => generate_control_family(&mut rng, case.level),
        FuzzFamily::Methods => generate_methods_family(&mut rng, case.level),
    }
}

fn generate_scalar_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let lane = rng.below(4);
    let c0 = rng.below(9) + 1;
    let c1 = rng.below(9) + 1;
    let c2 = rng.below(9) + 1;
    let c3 = rng.below(9) + 1;
    let calc_expr = fuzz_int_expr(rng, &["a", "b"], 2);
    let main_expr = fuzz_int_expr(rng, &["x", "y"], 3);
    let branch_expr = fuzz_int_expr(rng, &["x", "y"], 2);
    let cond = fuzz_bool_expr(rng, &["x", "y"], 2);
    let field_bool = fuzz_bool_expr(rng, &["x", "y"], 1);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "def calc(a: Int, b: Int) -> Int:\n    return {calc_expr}\n"
    );
    if level >= 2 {
        out.push_str("struct Pair:\n    left: Int\n    right: Bool\n\n");
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    print({main_expr})"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    if {cond}:\n        print({branch_expr})\n    else:\n        print(calc(x, y))\n    print(calc(x, y))\n    v: Vector[Int, 4] = [x, y, {c0}, {c1}]\n    print(v.lane({lane}))\n    s: Vector[Int, 4] = v + Vector.splat({c2})\n    print(s.reduce_add())"
        );
    } else {
        out.push_str("    print(calc(x, y))\n");
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    z: Vector[Int, 4] = s\n    z += [{c0}, {c1}, {c2}, {c3}]\n    print(z.reduce_add())\n    t: (Int, Bool) = (x + y, {field_bool})\n    print(t.0)\n    print(t.1)\n    p = Pair(calc(x, y), {field_bool})\n    print(p.left)\n    print(p.right)"
        );
    }
    if level >= 3 {
        let _ = writeln!(out, "    xs: List[Int] = [x, y, {c3}]\n    print(xs[2])");
    }
    out
}

fn generate_struct_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let c0 = rng.below(9) + 1;
    let c1 = rng.below(9) + 1;
    let c2 = rng.below(9) + 1;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "struct Vec2:\n    x: Int\n    y: Int\n\ndef Vec2.magnitude(self: ref Vec2) -> Int:\n    return self.x * self.x + self.y + self.y\n\ndef Vec2.op_add(self: ref Vec2, other: ref Vec2) -> Vec2:\n    return Vec2(self.x + other.x, self.y + other.y)\n\ndef Vec2.op_eq(self: ref Vec2, other: ref Vec2) -> Bool:\n    return self.x == other.x and self.y == other.y\n\ndef Vec2.bump(self: mut ref Vec2, dx: Int):\n    self.x = self.x + dx\n\ndef main():\n    a = Vec2({x}, {y})\n    b = Vec2({c0}, {c1})\n    print(a.magnitude())\n    print(a.x + b.y)"
    );
    if level >= 1 {
        out.push_str(
            "    c = a + b\n    print(c.x)\n    print(c.y)\n    print(c == b)\n    d = a + b\n    print(c == d)\n",
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    a.bump({c2})\n    print(a.x)\n    a.x = a.x + 1\n    print(a.magnitude())"
        );
    }
    if level >= 3 {
        out.push_str("    p = a + b\n    q = p + a\n    print(q.x + q.y)\n    print(q == b)\n");
    }
    out
}

fn generate_enum_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let branch_expr = fuzz_int_expr(rng, &[], 2);
    let cond = fuzz_bool_expr(rng, &[], 2);
    let field_bool = fuzz_bool_expr(rng, &["x", "y"], 1);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "enum Kind:\n    Zero\n    Single(Int)\n    Pair(Int, Int)\n\ndef score(k: Kind) -> Int:\n    match k:\n        case Kind.Zero:\n            return 0\n        case Kind.Single(a):\n            return a\n        case Kind.Pair(a, b):\n            return a + b\n\ndef opt_score(o: Option[Int]) -> Int:\n    match o:\n        case Some(v):\n            return v\n        case None:\n            return -1\n\ndef tuple_score(p: (Int, Bool)) -> Int:\n    match p:\n        case (0, True) if {cond}:\n            return {branch_expr}\n        case (a, b) if b:\n            return a + {x}\n        case (a, _):\n            return a\n"
    );
    if level >= 1 {
        out.push_str(
            "\ndef result_score(r: Result[Int, Str]) -> Int:\n    match r:\n        case Ok(v):\n            return v\n        case Err(s):\n            return len(s)\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\nenum Token:\n    Word(Str)\n    End\n\ndef token_len(t: Token) -> Int:\n    match t:\n        case Token.Word(s):\n            return len(s)\n        case Token.End:\n            return 0\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef nested_opt(o: Option[(Int, Bool)]) -> Int:\n    match o:\n        case Some((a, b)):\n            if b:\n                return a + 1\n            return a\n        case None:\n            return 0\n",
        );
    }
    let _ = writeln!(
        out,
        "\ndef main():\n    x: Int = {x}\n    y: Int = {y}\n    print(score(Kind.Zero))\n    print(score(Kind.Single({x})))\n    print(score(Kind.Pair({x}, {y})))\n    print(opt_score(Some({x} + {y})))\n    none_val: Option[Int] = None\n    print(opt_score(none_val))\n    print(tuple_score((0, True)))\n    print(tuple_score(({x}, {field_bool})))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    ok_val: Result[Int, Str] = Ok({x} + {y})\n    err_val: Result[Int, Str] = Err(\"e\" + \"\")\n    print(result_score(ok_val))\n    print(result_score(err_val))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    print(token_len(Token.Word(\"ab\" + \"\")))\n    print(token_len(Token.End))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    nested_hit: Option[(Int, Bool)] = Some(({x}, {field_bool}))\n    nested_miss: Option[(Int, Bool)] = None\n    print(nested_opt(nested_hit))\n    print(nested_opt(nested_miss))"
        );
    }
    out
}

fn generate_aggregate_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let c0 = rng.below(9) + 1;
    let c1 = rng.below(9) + 1;
    let flag = fuzz_bool_expr(rng, &["x", "y"], 1);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "struct Inner:\n    tag: Int\n    on: Bool\n\ndef Inner.score(self: ref Inner) -> Int:\n    if self.on:\n        return self.tag + 1\n    return self.tag\n"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "struct Outer:\n    inner: Inner\n    pair: (Int, Bool)\n    lanes: Vector[Int, 4]\n    name: Str\n\ndef Outer.total(self: ref Outer) -> Int:\n    inner: Inner = self.inner\n    lanes: Vector[Int, 4] = self.lanes\n    return inner.score() + self.pair.0 + lanes.reduce_add() + len(self.name)\n\ndef inspect(o: ref Outer) -> Int:\n    inner: Inner = o.inner\n    lanes: Vector[Int, 4] = o.lanes\n    return inner.score() + o.pair.0 + lanes.reduce_add() + len(o.name)\n"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "enum Shape:\n    Empty\n    Dot(Inner)\n    Rect(Int, Int, Bool)\n    Tagged((Int, Bool), Str)\n\ndef shape_score(s: ref Shape) -> Int:\n    match s.clone():\n        case Shape.Empty:\n            return 0\n        case Shape.Dot(inner):\n            return inner.score()\n        case Shape.Rect(w, h, fill):\n            if fill:\n                return w * h + 1\n            return w * h\n        case Shape.Tagged(p, name):\n            return p.0 + len(name)\n"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "def opt_inner(o: Option[Inner]) -> Int:\n    match o:\n        case Some(v):\n            return v.score()\n        case None:\n            return -1\n\ndef res_shape(r: Result[Inner, Shape]) -> Int:\n    match r:\n        case Ok(v):\n            return v.score()\n        case Err(s):\n            return shape_score(s)\n"
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    flag: Bool = {flag}\n    inner: Inner = Inner(x, flag)\n    print(inner.score())\n    print(inner.tag + y)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    outer: Outer = Outer(inner, (x + y, flag), [x, y, {c0}, {c1}], \"nm\" + \"\")\n    print(outer.total())\n    print(inspect(outer))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    rect: Shape = Shape.Rect(x, y, flag)\n    print(shape_score(rect))\n    tagged: Shape = Shape.Tagged((x, flag), \"ab\" + \"\")\n    print(shape_score(tagged))\n    empty: Shape = Shape.Empty\n    print(shape_score(empty))\n    dot: Shape = Shape.Dot(Inner(y, not flag))\n    print(shape_score(dot))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    hit: Option[Inner] = Some(Inner(x + y, False))\n    miss: Option[Inner] = None\n    print(opt_inner(hit))\n    print(opt_inner(miss))\n    ok_val: Result[Inner, Shape] = Ok(Inner(y, True))\n    err_val: Result[Inner, Shape] = Err(Shape.Tagged((y, False), \"qr\" + \"\"))\n    print(res_shape(ok_val))\n    print(res_shape(err_val))\n    items: List[Inner] = [Inner(x, flag), Inner(y, not flag), Inner(x + y, True)]\n    for i in 0..len(items):\n        row: Inner = items[i]\n        print(row.score())"
        );
    }
    out
}

fn generate_generic_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let field_bool = fuzz_bool_expr(rng, &[], 1);
    let mut out = String::new();
    let _ = writeln!(
        out,
        "struct Box[T]:\n    value: T\n\nenum Maybe[T]:\n    Some(T)\n    Empty\n\ndef Box.get[T](self: ref Box[T]) -> T:\n    return self.value.clone()\n\ndef Box.replace[T](self: mut ref Box[T], value: T):\n    self.value = value\n\ndef id[T](x: T) -> T:\n    return x\n\ndef maybe_or[T](m: ref Maybe[T], fallback: T) -> T:\n    match m.clone():\n        case Maybe.Some(v):\n            return v\n        case Maybe.Empty:\n            return fallback\n\ndef swap_pair[A, B](a: A, b: B) -> (B, A):\n    return (b, a)\n\ndef main():\n    b = Box({x})\n    print(b.get())\n    print(id({x} + {y}))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    c = Box({y})\n    print(c.get())\n    s = Box(\"a\" + \"\")\n    print(s.get())"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    b.replace({x} + {y})\n    print(b.get())\n    s.replace(\"b\" + \"\")\n    print(s.get())\n    m = Maybe.Some({x})\n    print(maybe_or(m, {y}))\n    e: Maybe[Int] = Maybe.Empty[Int]()\n    print(maybe_or(e, {y}))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    swapped = swap_pair({x}, {field_bool})\n    print(swapped.0)\n    print(swapped.1)\n    nested: Box[Box[Int]] = Box(Box({x} + {y}))\n    print(nested.value.value)\n    ms: Maybe[Str] = Maybe.Some(\"q\" + \"\")\n    print(maybe_or(ms, \"f\" + \"\"))"
        );
    }
    out
}

fn generate_parallel_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let n = rng.below(3) + 2;
    let ctx = rng.below(9) + 1;
    let mut out = String::new();
    let _ = writeln!(
        out,
        "def worker(i: Int) -> Int:\n    return i * i + {x}\n\ndef weighted(i: Int, c: Int) -> Int:\n    return i * c + {y}\n"
    );
    if level >= 1 {
        out.push_str(
            "def twice_map(i: Int, c: Int) -> Int:\n    total = 0\n    for j in 0..c:\n        if j % 2 == 0:\n            total = total + i + j\n    return total\n\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    n: Int = {n}\n    values: List[Int] = parallel_map(worker, n)\n    print(len(values))\n    for i in 0..len(values):\n        print(values[i])"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    ctx: Int = {ctx}\n    scaled: List[Int] = parallel_map(weighted, n, ctx)\n    print(len(scaled))\n    for i in 0..len(scaled):\n        print(scaled[i])"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    chained: List[Int] = parallel_map(twice_map, n, ctx)\n    print(len(chained))\n    for i in 0..len(chained):\n        print(chained[i])"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    empty: List[Int] = parallel_map(worker, 0)\n    print(len(empty))\n    total = 0\n    for i in 0..len(values):\n        total = total + values[i]\n    for i in 0..len(scaled):\n        total = total + scaled[i]\n    print(total)"
        );
    }
    out
}

fn generate_nested_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let mut out = String::new();
    out.push_str(
        "def show_opt_str(o: Option[Str]) -> Int:\n    match o:\n        case Some(s):\n            return len(s)\n        case None:\n            return -1\n\ndef show_res_int_str(r: Result[Int, Str]) -> Int:\n    match r:\n        case Ok(v):\n            return v + 1\n        case Err(s):\n            return 0 - len(s)\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef show_opt_ints(o: Option[List[Int]]) -> Int:\n    match o:\n        case Some(xs):\n            return len(xs) + xs[0]\n        case None:\n            return -3\n\ndef show_res_lists(r: Result[List[Str], List[Int]]) -> Int:\n    match r:\n        case Ok(names):\n            total = 0\n            for i in 0..len(names):\n                total = total + len(names[i].clone())\n            return total\n        case Err(nums):\n            total2 = 0\n            for i in 0..len(nums):\n                total2 = total2 + nums[i]\n            return total2\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef show_opt_res(o: Option[Result[List[Int], Str]]) -> Int:\n    match o:\n        case Some(r):\n            match r:\n                case Ok(xs):\n                    return len(xs) + 10\n                case Err(s):\n                    return 0 - len(s)\n        case None:\n            return -7\n\ndef show_res_opt_list(r: Result[Option[Str], List[Int]]) -> Int:\n    match r:\n        case Ok(o):\n            match o:\n                case Some(s):\n                    return len(s)\n                case None:\n                    return 0\n        case Err(xs):\n            return len(xs)\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef show_deep(o: Option[Result[List[Str], Option[List[Int]]]]) -> Int:\n    match o:\n        case Some(r):\n            match r:\n                case Ok(names):\n                    total = 0\n                    for i in 0..len(names):\n                        total = total + len(names[i].clone())\n                    return total\n                case Err(opt_nums):\n                    match opt_nums:\n                        case Some(nums):\n                            return len(nums) + 20\n                        case None:\n                            return 20\n        case None:\n            return -9\n\ndef show_row_ints(r: Result[List[Int], Str]) -> Int:\n    match r:\n        case Ok(xs):\n            return len(xs)\n        case Err(s):\n            return len(s)\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    o1: Option[Str] = Some(\"a\" + \"b\")\n    print(show_opt_str(o1))\n    o2: Option[Str] = None\n    print(show_opt_str(o2))\n    r1: Result[Int, Str] = Ok(x)\n    print(show_res_int_str(r1))\n    r2: Result[Int, Str] = Err(\"e\" + \"r\")\n    print(show_res_int_str(r2))\n    xs: List[Int] = [x, y, x + y]\n    print(len(xs))\n    for i in 0..len(xs):\n        print(xs[i])"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    ints1: List[Int] = [x, y]\n    ol1: Option[List[Int]] = Some(ints1)\n    print(show_opt_ints(ol1))\n    ol2: Option[List[Int]] = None\n    print(show_opt_ints(ol2))\n    names: List[Str] = [\"ab\" + \"c\", \"d\" + \"ef\"]\n    rl1: Result[List[Str], List[Int]] = Ok(names)\n    print(show_res_lists(rl1))\n    nums: List[Int] = [x, y, x + y]\n    rl2: Result[List[Str], List[Int]] = Err(nums)\n    print(show_res_lists(rl2))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    xs2: List[Int] = [x, y]\n    r_in: Result[List[Int], Str] = Ok(xs2)\n    or1: Option[Result[List[Int], Str]] = Some(r_in)\n    print(show_opt_res(or1))\n    r_bad: Result[List[Int], Str] = Err(\"z\" + \"z\")\n    or2: Option[Result[List[Int], Str]] = Some(r_bad)\n    print(show_opt_res(or2))\n    or3: Option[Result[List[Int], Str]] = None\n    print(show_opt_res(or3))\n    hs: Option[Str] = Some(\"hi\" + \"!\")\n    rol1: Result[Option[Str], List[Int]] = Ok(hs)\n    print(show_res_opt_list(rol1))\n    n1: Option[Str] = None\n    rol2: Result[Option[Str], List[Int]] = Ok(n1)\n    print(show_res_opt_list(rol2))\n    xs3: List[Int] = [x, y]\n    rol3: Result[Option[Str], List[Int]] = Err(xs3)\n    print(show_res_opt_list(rol3))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    names2: List[Str] = [\"q\" + \"q\"]\n    d1: Result[List[Str], Option[List[Int]]] = Ok(names2)\n    deep1: Option[Result[List[Str], Option[List[Int]]]] = Some(d1)\n    print(show_deep(deep1))\n    xs4: List[Int] = [x, y]\n    onums: Option[List[Int]] = Some(xs4)\n    d2: Result[List[Str], Option[List[Int]]] = Err(onums)\n    deep2: Option[Result[List[Str], Option[List[Int]]]] = Some(d2)\n    print(show_deep(deep2))\n    onone: Option[List[Int]] = None\n    d3: Result[List[Str], Option[List[Int]]] = Err(onone)\n    deep3: Option[Result[List[Str], Option[List[Int]]]] = Some(d3)\n    print(show_deep(deep3))\n    deep4: Option[Result[List[Str], Option[List[Int]]]] = None\n    print(show_deep(deep4))\n    row_ints: List[Int] = [x, y, x]\n    row1: Result[List[Int], Str] = Ok(row_ints)\n    row2: Result[List[Int], Str] = Err(\"r\" + \"s\")\n    rows1: List[Result[List[Int], Str]] = [row1, row2]\n    for i in 0..len(rows1):\n        print(show_row_ints(rows1[i].clone()))\n    os1: Option[Str] = Some(\"ab\" + \"c\")\n    orow1: Result[Option[Str], List[Int]] = Ok(os1)\n    os2: Option[Str] = None\n    orow2: Result[Option[Str], List[Int]] = Ok(os2)\n    row_nums: List[Int] = [x + y]\n    orow3: Result[Option[Str], List[Int]] = Err(row_nums)\n    rows2: List[Result[Option[Str], List[Int]]] = [orow1, orow2, orow3]\n    for i in 0..len(rows2):\n        print(show_res_opt_list(rows2[i].clone()))"
        );
    }
    out
}

fn generate_strings_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let words = ["alpha", "beta", "gamma", "delta"];
    let colors = ["red", "blue", "green"];
    let word = words[rng.below(4) as usize];
    let other = words[rng.below(4) as usize];
    let color = colors[rng.below(3) as usize];
    let mut out = String::new();
    out.push_str(
        "def join_len(a: Str, b: Str) -> Int:\n    joined = a + b\n    return len(joined)\n\ndef same_text(a: Str, b: Str) -> Bool:\n    return a == b\n",
    );
    if level >= 1 {
        out.push_str(
            "\nstruct Label:\n    text: Str\n    count: Int\n\nenum Tone:\n    Word(Str)\n    Num(Int)\n\ndef make_label(s: Str, n: Int) -> Label:\n    return Label(s, n)\n\ndef label_score(l: Label) -> Int:\n    return len(l.text) + l.count\n\ndef tone_score(t: Tone) -> Int:\n    match t:\n        case Tone.Word(s):\n            return len(s)\n        case Tone.Num(v):\n            return v\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef sum_lengths(xs: ref List[Str]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        total = total + len(xs[i].clone())\n    return total\n\ndef option_text(o: Option[Str]) -> Int:\n    match o:\n        case Some(s):\n            return len(s)\n        case None:\n            return -1\n\ndef result_text(r: Result[Str, Int]) -> Int:\n    match r:\n        case Ok(s):\n            return len(s)\n        case Err(v):\n            return v\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\nstruct Item:\n    name: Str\n    count: Int\n\ndef item_summary(items: ref List[Item]) -> Int:\n    total = 0\n    for i in 0..len(items):\n        total = total + len(items[i].name.clone()) + items[i].count\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    s1 = \"{word}\" + \"{other}\"\n    s2 = \"{word}\" + \"{other}\"\n    print(len(s1.clone()))\n    print(join_len(s1.clone(), \"!\" + \"{color}\"))\n    print(same_text(s1.clone(), s2.clone()))\n    print(same_text(s1.clone(), \"nope\" + \"x\"))\n    print(x + y)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    l1 = make_label(\"{word}\" + \"{other}\", x)\n    print(label_score(l1.clone()))\n    t1 = Tone.Word(\"{color}\" + \"!\")\n    print(tone_score(t1.clone()))\n    t2 = Tone.Num(y)\n    print(tone_score(t2))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    words: List[Str] = [\"ab\" + \"c\", \"{word}\" + \"{other}\"]\n    print(sum_lengths(words))\n    o1: Option[Str] = Some(\"{color}\" + \"s\")\n    print(option_text(o1))\n    o2: Option[Str] = None\n    print(option_text(o2))\n    r1: Result[Str, Int] = Ok(\"{other}\" + \"t\")\n    print(result_text(r1))\n    r2: Result[Str, Int] = Err(x + y)\n    print(result_text(r2))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    items: List[Item] = [Item(\"{word}\" + \"1\", x), Item(\"{other}\" + \"2\", y)]\n    print(item_summary(items))\n    names: List[Str] = [\"a\" + \"{color}\", \"b\" + \"{other}\"]\n    for i in 0..len(names):\n        print(len(names[i].clone()))\n    eq1 = \"{word}\" + \"{other}\"\n    eq2 = \"{word}\" + \"{other}\"\n    print(same_text(eq1, eq2))"
        );
    }
    out
}

fn generate_tuple_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let c0 = rng.below(9) + 1;
    let c1 = rng.below(9) + 1;
    let flag = rng.below(2) == 0;
    let flag_lit = if flag { "True" } else { "False" };
    let mut out = String::new();
    out.push_str(
        "def pair_sum(a: Int, b: Int) -> (Int, Int):\n    return (a + b, a * b)\n\ndef swap_flag(a: Int, b: Bool) -> (Bool, Int):\n    return (b, a)\n\ndef split3(p: (Int, Int, Bool)) -> Int:\n    (a, b, on) = p\n    if on:\n        return a + b\n    return a - b\n\ndef nested_pair(a: Int, b: Int) -> ((Int, Int), Int):\n    return ((a + b, a - b), a * b)\n",
    );
    if level >= 2 {
        out.push_str(
            "\nstruct Boxed:\n    pair: (Int, Bool)\n    tag: Int\n\ndef boxed_score(b: ref Boxed) -> Int:\n    pair: (Int, Bool) = b.pair\n    if pair.1:\n        return pair.0 + b.tag\n    return pair.0 - b.tag\n\ndef tuple_match(p: (Int, Bool)) -> Int:\n    match p:\n        case (v, True):\n            return v + 1\n        case (v, False):\n            return v - 1\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef pair_list(xs: ref List[(Int, Int)]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        p: (Int, Int) = xs[i]\n        total = total + p.0 + p.1\n    return total\n\ndef opt_tuple(o: Option[(Int, Int)]) -> Int:\n    match o:\n        case Some(p):\n            return p.0 * p.1\n        case None:\n            return -1\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    flag: Bool = {flag_lit}\n    s = pair_sum(x, y)\n    print(s.0)\n    print(s.1)\n    (a, b) = s\n    print(a + b)\n    sw = swap_flag(x, flag)\n    print(sw.0)\n    print(sw.1)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    t3: (Int, Int, Bool) = (x, y, flag)\n    print(split3(t3))\n    np = nested_pair(x, y)\n    print(np.0.0)\n    print(np.0.1)\n    print(np.1)"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    bx = Boxed((x + y, flag), y)\n    print(boxed_score(bx))\n    print(tuple_match((x, flag)))\n    print(tuple_match((y, not flag)))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    rows: List[(Int, Int)] = [(x, y), (x + 1, y + 1), ({c0}, {c1})]\n    print(pair_list(rows))\n    ot: Option[(Int, Int)] = Some((x, y))\n    print(opt_tuple(ot))\n    none_t: Option[(Int, Int)] = None\n    print(opt_tuple(none_t))"
        );
    }
    out
}

fn generate_vector_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let c0 = rng.below(9) + 1;
    let c1 = rng.below(9) + 1;
    let mut out = String::new();
    out.push_str(
        "def sum_lanes(v: Vector[Int, 4]) -> Int:\n    return v.reduce_add()\n\ndef neg_max(v: Vector[Int, 4]) -> Int:\n    return (-v).reduce_max()\n\ndef scale_sum(v: Vector[Int, 4], k: Int) -> Int:\n    return (v * Vector.splat(k)).reduce_add()\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef set_lane(v: mut ref Vector[Int, 4], i: Int, x: Int):\n    v[i] = x\n\ndef add_lane(v: mut ref Vector[Int, 4], i: Int, x: Int):\n    v[i] += x\n\ndef swap_lanes(v: mut ref Vector[Int, 4]):\n    v[0], v[3] = v[3], v[0]\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\nstruct VBox:\n    lanes: Vector[Int, 4]\n    tag: Int\n\ndef vbox_score(b: ref VBox) -> Int:\n    lanes: Vector[Int, 4] = b.lanes\n    return lanes.reduce_add() + b.tag\n\nenum VShape:\n    Empty\n    Lane(Vector[Int, 4])\n\ndef shape_score(s: VShape) -> Int:\n    match s:\n        case VShape.Empty:\n            return 0\n        case VShape.Lane(row):\n            return row.reduce_max()\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef vector_list_sum(xs: ref List[Vector[Int, 4]]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        row: Vector[Int, 4] = xs[i]\n        total = total + row.reduce_add()\n    return total\n\ndef mask_weight(m: Vector[Bool, 4]) -> Int:\n    n = 0\n    if m[0]:\n        n = n + 1\n    if m[1]:\n        n = n + 2\n    if m[2]:\n        n = n + 4\n    if m[3]:\n        n = n + 8\n    return n\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    a: Vector[Int, 4] = [x, y, {c0}, {c1}]\n    b: Vector[Int, 4] = [y, {c0}, {c1}, x]\n    print(a.len())\n    print(a.reduce_add())\n    print(a.reduce_min())\n    print(b.reduce_max())\n    print(sum_lanes(a))\n    print(neg_max(a))\n    print(scale_sum(b, x))\n    print((a + b).reduce_max())\n    print(a.min(b).reduce_min())\n    print(a.max(b).reduce_max())\n    print(a.reverse().reduce_add())"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    v: Vector[Int, 4] = [x, y, {c0}, {c1}]\n    set_lane(v, 1, x + y)\n    add_lane(v, 2, {c0})\n    print(v[0])\n    print(v[1])\n    print(v[2])\n    print(v[3])\n    swap_lanes(v)\n    print(v[0])\n    print(v[3])\n    m: Vector[Bool, 4] = a < b\n    print(m[0])\n    print(m[1])\n    print(m[2])\n    print(m[3])"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    vb = VBox(v, y)\n    print(vbox_score(vb))\n    s: Vector[Int, 4] = Vector.splat(x)\n    print(s.reduce_add())\n    sh: VShape = VShape.Lane(a)\n    print(shape_score(sh))\n    em: VShape = VShape.Empty\n    print(shape_score(em))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    c: Vector[Int, 4] = [x, x, y, y]\n    rows: List[Vector[Int, 4]] = [a, b, c]\n    print(vector_list_sum(rows))\n    print(mask_weight(m))\n    bools: Vector[Bool, 4] = [True, False, True, False]\n    print(mask_weight(bools))"
        );
    }
    out
}

fn generate_loops_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let n = rng.below(4) + 3;
    let mut out = String::new();
    out.push_str(
        "def sum_while(n: Int) -> Int:\n    requires n >= 0\n    total = 0\n    i = 0\n    while i < n:\n        invariant i <= n\n        total = total + i\n        i = i + 1\n    return total\n\ndef sum_odds(n: Int) -> Int:\n    total = 0\n    i = 0\n    while i < n:\n        i = i + 1\n        if i % 2 == 0:\n            continue\n        total = total + i\n    return total\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef first_above(xs: ref List[Int], limit: Int) -> Int:\n    found = -1\n    for i in 0..len(xs):\n        if xs[i] > limit:\n            found = xs[i]\n            break\n    return found\n\ndef nested_sum(n: Int, m: Int) -> Int:\n    total = 0\n    i = 0\n    while i < n:\n        j = 0\n        while j < m:\n            total = total + i * m + j\n            j = j + 1\n        i = i + 1\n    return total\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\nstruct Acc:\n    total: Int\n\ndef Acc.add_until(self: mut ref Acc, limit: Int):\n    i = 0\n    while i < limit:\n        self.total = self.total + i\n        i = i + 1\n\ndef count_down(n: Int) -> Int:\n    steps = 0\n    while n > 0:\n        n = n - 1\n        steps = steps + 1\n    return steps\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef nested_break(n: Int) -> Int:\n    total = 0\n    i = 0\n    while i < n:\n        j = 0\n        while j < n:\n            if i + j > n:\n                break\n            total = total + 1\n            j = j + 1\n        i = i + 1\n    return total\n\ndef sum_until_zero(xs: ref List[Int]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        v = xs[i]\n        if v == 0:\n            break\n        total = total + v\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    n: Int = {n}\n    print(sum_while(n))\n    print(sum_while(0))\n    print(sum_odds(n))\n    print(x + y)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    xs: List[Int] = [x, y, x + y, x * 2]\n    print(first_above(xs, x))\n    print(first_above(xs, x + y + 100))\n    print(nested_sum(3, 4))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    acc = Acc(0)\n    acc.add_until(n)\n    print(acc.total)\n    print(count_down(n))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    print(nested_break(4))\n    zeros: List[Int] = [x, y, 0, x + y]\n    print(sum_until_zero(zeros))"
        );
    }
    out
}

fn generate_operator_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(7) + 1;
    let y = rng.below(7) + 1;
    let a = rng.below(5) + 1;
    let b = rng.below(5) + 1;
    let mut out = String::new();
    out.push_str(
        "struct Vec2:\n    x: Int\n    y: Int\n\ndef Vec2.op_add(self: ref Vec2, other: ref Vec2) -> Vec2:\n    return Vec2(self.x + other.x, self.y + other.y)\n\ndef Vec2.op_eq(self: ref Vec2, other: ref Vec2) -> Bool:\n    return self.x == other.x and self.y == other.y\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef Vec2.op_sub(self: ref Vec2, other: ref Vec2) -> Vec2:\n    return Vec2(self.x - other.x, self.y - other.y)\n\ndef Vec2.op_neg(self: ref Vec2) -> Vec2:\n    return Vec2(-self.x, -self.y)\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef Vec2.op_mul(self: ref Vec2, other: ref Vec2) -> Vec2:\n    return Vec2(self.x * other.x, self.y * other.y)\n\ndef Vec2.op_iadd(self: mut ref Vec2, other: ref Vec2) -> None:\n    self.x = self.x + other.x\n    self.y = self.y + other.y\n\ndef Vec2.op_isub(self: mut ref Vec2, other: ref Vec2) -> None:\n    self.x = self.x - other.x\n    self.y = self.y - other.y\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef Vec2.op_radd(self: ref Vec2, left: Int) -> Int:\n    return left + self.x + self.y\n\ndef Vec2.op_rsub(self: ref Vec2, left: Int) -> Int:\n    return left - self.x - self.y\n\nstruct Offset:\n    dx: Int\n\ndef Offset.op_add(self: ref Offset, other: ref Offset) -> Offset:\n    return Offset(self.dx + other.dx)\n\ndef Offset.op_iadd(self: mut ref Offset, other: ref Offset) -> None:\n    self.dx = self.dx + other.dx\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    p = Vec2({x}, {y})\n    q = Vec2({a}, {b})\n    s = p + q\n    print(s.x)\n    print(s.y)\n    print(p == q)\n    print(p == p)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    d = p - q\n    print(d.x)\n    print(d.y)\n    n = -q\n    print(n.x + n.y)"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    m = p * q\n    print(m.x + m.y)\n    acc = Vec2(1, 2)\n    acc += q\n    print(acc.x)\n    print(acc.y)\n    acc -= p\n    print(acc.x + acc.y)"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    print({a} + p)\n    print({b} - q)\n    o1 = Offset({x})\n    o2 = Offset({y})\n    o3 = o1 + o2\n    print(o3.dx)\n    o1 += o2\n    print(o1.dx)"
        );
    }
    out
}

fn generate_refs_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(7) + 1;
    let y = rng.below(7) + 1;
    let a = rng.below(5) + 1;
    let b = rng.below(5) + 1;
    let mut out = String::new();
    out.push_str(
        "struct Counter:\n    value: Int\n\ndef bump(c: mut ref Counter, delta: Int) -> None:\n    c.value = c.value + delta\n\ndef combined(a: ref Counter, b: ref Counter) -> Int:\n    return a.value + b.value\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef Counter.advance(self: mut ref Counter, by: Int) -> None:\n    self.value = self.value + by\n\ndef Counter.read(self: ref Counter) -> Int:\n    return self.value\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef bump_twice(c: mut ref Counter, first: Int, second: Int) -> None:\n    bump(c, first)\n    bump(c, second)\n\ndef swap_counters(a: mut ref Counter, b: mut ref Counter) -> None:\n    tmp = a.value\n    a.value = b.value\n    b.value = tmp\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef set_slot(xs: mut ref List[Int], i: Int, v: Int) -> None:\n    xs[i] = v\n\ndef swap_slots(xs: mut ref List[Int], i: Int, j: Int) -> None:\n    xs[i], xs[j] = xs[j], xs[i]\n\ndef sum_slots(xs: ref List[Int]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        total = total + xs[i]\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    a: Int = {a}\n    b: Int = {b}\n    p = Counter(x)\n    q = Counter(y)\n    bump(p, a)\n    print(p.value)\n    print(combined(p, q))"
    );
    if level >= 1 {
        let _ = writeln!(out, "    p.advance(b)\n    print(p.read())");
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    bump_twice(q, a, b)\n    print(q.value)\n    swap_counters(p, q)\n    print(p.value)\n    print(q.value)"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    xs: List[Int] = [x, y, a, b]\n    set_slot(xs, 1, x + b)\n    swap_slots(xs, 0, 2)\n    print(xs[0])\n    print(xs[1])\n    print(xs[2])\n    print(sum_slots(xs))"
        );
    }
    out
}

fn generate_recursion_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(6) + 1;
    let y = rng.below(4) + 2;
    let a = rng.below(9) + 1;
    let b = rng.below(9) + 1;
    let mut out = String::new();
    out.push_str(
        "def sum_to(n: Int) -> Int:\n    requires n >= 0\n    if n == 0:\n        return 0\n    return n + sum_to(n - 1)\n\ndef fib(n: Int) -> Int:\n    requires n >= 0\n    if n < 2:\n        return n\n    return fib(n - 1) + fib(n - 2)\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef gcd(a: Int, b: Int) -> Int:\n    requires a >= 0 and b >= 0\n    if b == 0:\n        return a\n    return gcd(b, a % b)\n\ndef power(base: Int, exp: Int) -> Int:\n    requires exp >= 0\n    if exp == 0:\n        return 1\n    return base * power(base, exp - 1)\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef sum_from(xs: ref List[Int], i: Int) -> Int:\n    requires i >= 0\n    if i >= len(xs):\n        return 0\n    return xs[i] + sum_from(xs, i + 1)\n\ndef count_down(n: Int, acc: Int) -> Int:\n    requires n >= 0 and acc >= 0\n    if n == 0:\n        return acc\n    return count_down(n - 1, acc + n)\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef alternating(n: Int, sign: Int) -> Int:\n    requires n >= 0\n    if n == 0:\n        return 0\n    return sign * n + alternating(n - 1, 0 - sign)\n\ndef total_len(xs: ref List[Int], i: Int) -> Int:\n    requires i >= 0\n    if i >= len(xs):\n        return 0\n    return 1 + total_len(xs, i + 1)\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    a: Int = {a}\n    b: Int = {b}\n    print(sum_to(x))\n    print(fib(y))"
    );
    if level >= 1 {
        let _ = writeln!(out, "    print(gcd(a, b))\n    print(power(2, y - 1))");
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    xs: List[Int] = [x, y, a, b]\n    print(sum_from(xs, 0))\n    print(count_down(b, 0))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    print(alternating(b, 1))\n    print(total_len(xs, 1))"
        );
    }
    out
}

fn generate_booleans_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let z = rng.below(9) + 1;
    let left = if rng.below(2) == 0 { "True" } else { "False" };
    let right = if rng.below(2) == 0 { "True" } else { "False" };
    let mut out = String::new();
    out.push_str(
        "struct Counter:\n    value: Int\n\ndef bump(c: mut ref Counter, result: Bool) -> Bool:\n    c.value = c.value + 1\n    return result\n\ndef combine(a: Bool, b: Bool) -> Bool:\n    return a and b\n\ndef either(a: Bool, b: Bool) -> Bool:\n    return a or b\n\ndef negate(a: Bool) -> Bool:\n    return not a\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef implies(a: Bool, b: Bool) -> Bool:\n    return (not a) or b\n\ndef xor(a: Bool, b: Bool) -> Bool:\n    return a != b\n\ndef same(a: Bool, b: Bool) -> Bool:\n    return a == b\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef sign_class(x: Int) -> Int:\n    if x < 0:\n        return -1\n    elif x == 0:\n        return 0\n    else:\n        return 1\n\ndef is_even(x: Int) -> Bool:\n    return x % 2 == 0\n\ndef check_all(x: Int, y: Int, c: mut ref Counter) -> Bool:\n    return bump(c, x < y) and (is_even(x) or bump(c, y > 0))\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef count_up(limit: Int, c: mut ref Counter) -> Int:\n    total = 0\n    while total < limit and c.value < 50:\n        total = total + 1\n        c.value = c.value + 1\n    return total\n\ndef nested_flag(x: Int, y: Int, a: Bool, b: Bool) -> Bool:\n    if a and x < y:\n        return not b\n    elif b or x == y:\n        return True\n    else:\n        return False\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    z: Int = {z}\n    left: Bool = {left}\n    right: Bool = {right}\n    print(combine(left, right))\n    print(either(left, right))\n    print(negate(left))\n    print(left == right)\n    print(left != right)\n    c = Counter(0)\n    done = bump(c, False) and bump(c, True)\n    print(done)\n    print(c.value)\n    skipped = bump(c, True) or bump(c, False)\n    print(skipped)\n    print(c.value)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    print(implies(left, right))\n    print(implies(right, left))\n    print(xor(left, right))\n    print(same(left, left))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    print(sign_class(0 - x))\n    print(sign_class(0))\n    print(sign_class(x))\n    print(is_even(x))\n    print(is_even(x + y))\n    print(check_all(x, y, c))\n    print(c.value)"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    print(count_up(x, c))\n    print(c.value)\n    print(nested_flag(x, y, left, right))\n    print(nested_flag(y, x, right, left))\n    print(nested_flag(z, z, left, right))"
        );
    }
    out
}

fn generate_constants_family(rng: &mut FuzzRng, level: u32) -> String {
    let base = rng.below(5) + 1;
    let scale = rng.below(4) + 1;
    let z = rng.below(4) + 1;
    let limit = base * scale;
    let mut out = String::new();
    out.push_str(&format!(
        "const BASE: Int = {base}\nconst SCALE: Int = {scale}\nconst LIMIT: Int = BASE * SCALE\nconst FLAG: Bool = LIMIT == {limit} and not False\nconst SAFE: Bool = False and (1 / 0 == 0)\nconst GUARD: Bool = True or (1 / 0 == 0)\nconst MESSAGE: Str = \"ab\" + \"cd\"\n"
    ));
    if level >= 1 {
        out.push_str(
            "\nconst NEG: Int = 0 - BASE\n\ndef bounded(x: Int) -> Int:\n    if x > LIMIT:\n        return LIMIT\n    return x + BASE\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef sum_limits(cap: Int) -> Int:\n    total = 0\n    i = 0\n    while i < cap and i < LIMIT + BASE:\n        total = total + i\n        i = i + 1\n    return total\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef classify(x: Int) -> Int:\n    if x < NEG:\n        return 0\n    elif x < BASE:\n        return BASE\n    elif x == LIMIT:\n        return LIMIT + SCALE\n    else:\n        return x - SCALE\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    z: Int = {z}\n    print(BASE)\n    print(LIMIT)\n    print(FLAG)\n    print(SAFE)\n    print(GUARD)\n    print(len(MESSAGE))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    print(NEG)\n    print(bounded(0 - z))\n    print(bounded(z))\n    print(bounded(LIMIT + z))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    print(sum_limits(z + 2))\n    xs: List[Int] = [BASE, SCALE, LIMIT, NEG]\n    total = 0\n    for i in 0..len(xs):\n        total = total + xs[i]\n    print(total)"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    print(classify(0 - LIMIT))\n    print(classify(0))\n    print(classify(LIMIT))\n    print(classify(LIMIT + z))\n    banner = MESSAGE + \"!\"\n    print(len(banner))\n    if FLAG and GUARD:\n        print(BASE)\n    else:\n        print(SCALE)"
        );
    }
    out
}

fn generate_mixed_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(7) + 1;
    let y = rng.below(7) + 1;
    let w = rng.below(5) + 1;
    let mut out = String::new();
    out.push_str(
        "struct Pair:\n    left: Int\n    right: Int\n\ndef combine(p: Pair) -> Int:\n    return p.left + p.right\n\ndef sum_list(xs: ref List[Int]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        total = total + xs[i]\n    return total\n\nenum Shape:\n    Dot\n    Line(Int)\n    Box(Int, Int)\n\ndef shape_area(s: Shape) -> Int:\n    match s:\n        case Shape.Dot:\n            return 0\n        case Shape.Line(w):\n            return w\n        case Shape.Box(w, h):\n            return w * h\n\ndef opt_value(o: Option[Int]) -> Int:\n    match o:\n        case Some(v):\n            return v\n        case None:\n            return -1\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef Pair.scaled(self: ref Pair, k: Int) -> Int:\n    return (self.left + self.right) * k\n\ndef bump_pair(p: mut ref Pair, by: Int) -> None:\n    p.left = p.left + by\n\nstruct VBox:\n    lanes: Vector[Int, 4]\n    tag: Int\n\ndef vbox_total(b: ref VBox) -> Int:\n    lanes: Vector[Int, 4] = b.lanes\n    return lanes.reduce_add() + b.tag\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef make_flag(x: Int, y: Int) -> (Int, Bool):\n    return (x + y, x < y)\n\ndef result_score(r: Result[Int, Str]) -> Int:\n    match r:\n        case Ok(v):\n            return v\n        case Err(s):\n            return 0 - len(s)\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef pair_rows_total(rows: ref List[Pair]) -> Int:\n    total = 0\n    for i in 0..len(rows):\n        p: Pair = rows[i]\n        total = total + p.left + p.right\n    return total\n\ndef shape_rows_total(rows: ref List[Shape]) -> Int:\n    total = 0\n    for i in 0..len(rows):\n        total = total + shape_area(rows[i].clone())\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    w: Int = {w}\n    p = Pair(x, y)\n    print(combine(p))\n    xs: List[Int] = [x, y, x + y]\n    print(sum_list(xs))\n    s1: Shape = Shape.Box(x, y)\n    print(shape_area(s1))\n    s2: Shape = Shape.Line(y)\n    print(shape_area(s2))\n    s3: Shape = Shape.Dot\n    print(shape_area(s3))\n    o1: Option[Int] = Some(x + y)\n    print(opt_value(o1))\n    o2: Option[Int] = None\n    print(opt_value(o2))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    print(p.scaled(y))\n    bump_pair(p, w)\n    print(p.left)\n    vb = VBox([x, y, x + 1, y + 1], x)\n    print(vbox_total(vb))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    f = make_flag(x, y)\n    print(f.0)\n    print(f.1)\n    r1: Result[Int, Str] = Ok(x + y)\n    print(result_score(r1))\n    r2: Result[Int, Str] = Err(\"ab\" + \"c\")\n    print(result_score(r2))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    rows: List[Pair] = [Pair(x, y), Pair(y, x)]\n    print(pair_rows_total(rows))\n    shapes: List[Shape] = [Shape.Box(w, x), Shape.Line(w), Shape.Dot]\n    print(shape_rows_total(shapes))"
        );
    }
    out
}

fn generate_arithmetic_family(rng: &mut FuzzRng, level: u32) -> String {
    let a = rng.below(20) + 1;
    let b = rng.below(9) + 1;
    let c = rng.below(7) + 1;
    let d = rng.below(5) + 1;
    let mut out = String::new();
    out.push_str(
        "def div_mod(a: Int, b: Int) -> (Int, Int):\n    requires b != 0\n    return (a / b, a % b)\n\ndef mixed_expr(a: Int, b: Int, c: Int) -> Int:\n    return a * b + c * (a - b) - a / (b + c)\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef signed_expr(a: Int, b: Int) -> Int:\n    requires b != 0\n    neg = -a\n    return neg * b + (neg / b) - (neg % b) + a % b\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef classify_ratio(a: Int, b: Int) -> Int:\n    requires b != 0\n    q = a / b\n    r = a % b\n    if q > 3:\n        return q - r\n    elif q < 0 - 3:\n        return q + r\n    else:\n        return q * r\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef accumulate(start: Int, steps: Int, divisor: Int) -> Int:\n    requires steps >= 0\n    requires divisor > 0\n    total = start\n    i = 0\n    while i < steps:\n        total = total + (i * start) % divisor\n        total = total - (i + 1) / divisor\n        i = i + 1\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    a: Int = {a}\n    b: Int = {b}\n    c: Int = {c}\n    d: Int = {d}\n    q = div_mod(a, b)\n    print(q.0)\n    print(q.1)\n    print(mixed_expr(a, b, c))\n    print(mixed_expr(0 - a, b, c))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    print(signed_expr(a, b))\n    print(signed_expr(0 - a, b))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    print(classify_ratio(a, b))\n    print(classify_ratio(0 - a, b))\n    print(classify_ratio(a * b, c))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    print(accumulate(a, d, b))\n    print(accumulate(0 - a, d, b))\n    total = a\n    total += b\n    total *= c\n    print(total)"
        );
    }
    out
}

fn generate_lists_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let z = rng.below(5) + 1;
    let w = rng.below(4) + 1;
    let mut out = String::new();
    out.push_str(
        "def sum_list(xs: ref List[Int]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        total = total + xs[i]\n    return total\n\ndef list_len(xs: ref List[Int]) -> Int:\n    return len(xs)\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef set_at(xs: mut ref List[Int], i: Int, v: Int) -> None:\n    xs[i] = v\n\ndef first_or(xs: ref List[Int], fallback: Int) -> Int:\n    if len(xs) == 0:\n        return fallback\n    return xs[0]\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef nested_total(rows: ref List[List[Int]]) -> Int:\n    total = 0\n    for i in 0..len(rows):\n        inner: List[Int] = rows[i].clone()\n        total = total + sum_list(inner)\n        print(total)\n    return total\n\ndef max_index(xs: ref List[Int]) -> Int:\n    if len(xs) == 0:\n        return -1\n    best = 0\n    for i in 1..len(xs):\n        if xs[i] > xs[best]:\n            best = i\n    return best\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef swap_ends(xs: mut ref List[Int]) -> None:\n    if len(xs) > 1:\n        xs[0], xs[len(xs) - 1] = xs[len(xs) - 1], xs[0]\n\ndef sum_rows(rows: ref List[List[Int]]) -> Int:\n    total = 0\n    for i in 0..len(rows):\n        inner: List[Int] = rows[i].clone()\n        for j in 0..len(inner):\n            total = total + inner[j]\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    z: Int = {z}\n    w: Int = {w}\n    xs: List[Int] = [x, y, x + y]\n    print(list_len(xs))\n    print(sum_list(xs))\n    print(xs[0])\n    print(xs[2])\n    ys: List[Int] = []\n    print(list_len(ys))\n    print(sum_list(ys))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    set_at(xs, 1, z)\n    print(xs[1])\n    print(sum_list(xs))\n    print(first_or(xs, w))\n    print(first_or(ys, w))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    empty_row: List[Int] = []\n    rows: List[List[Int]] = [[x, y], [z, w], empty_row]\n    print(nested_total(rows))\n    print(max_index(xs))\n    print(max_index(ys))\n    negs: List[Int] = [0 - x, 0 - y, z]\n    print(max_index(negs))\n    print(sum_list(negs))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    swap_ends(xs)\n    print(xs[0])\n    print(xs[len(xs) - 1])\n    print(sum_list(xs))\n    print(sum_rows(rows))\n    copy: List[Int] = xs.clone()\n    set_at(copy, 0, w)\n    print(sum_list(copy))\n    print(sum_list(xs))\n    srow: List[Str] = [\"a\" + \"b\", \"c\" + \"d\"]\n    for i in 0..len(srow):\n        print(len(srow[i].clone()))"
        );
    }
    out
}

fn generate_ownership_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let z = rng.below(5) + 1;
    let words = ["alpha", "beta", "gamma", "delta"];
    let word = words[rng.below(4) as usize];
    let other = words[rng.below(4) as usize];
    let mut out = String::new();
    out.push_str(
        "def consume_list(xs: List[Int]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        total = total + xs[i]\n    return total\n\ndef consume_str(s: Str) -> Int:\n    return len(s)\n\ndef clone_total(xs: List[Int]) -> Int:\n    a = xs.clone()\n    b = xs.clone()\n    return consume_list(a) + consume_list(b) + len(xs)\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef move_back(xs: List[Int]) -> List[Int]:\n    moved = xs\n    return moved\n\ndef str_roundtrip(s: Str) -> Str:\n    return s + \"!\"\n\ndef total_after_clone(xs: List[Int]) -> Int:\n    saved = xs.clone()\n    moved = consume_list(xs)\n    return moved + consume_list(saved)\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\nstruct Bag:\n    items: List[Int]\n    label: Str\n\ndef bag_total(b: ref Bag) -> Int:\n    return len(b.items) + len(b.label)\n\ndef consume_bag(b: Bag) -> Int:\n    return len(b.items) + len(b.label)\n\ndef replace_items(xs: List[Int], v: Int) -> Int:\n    ys: List[Int] = [v, v + 1]\n    xs = ys\n    return consume_list(xs)\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef nested_clone_all(rows: List[List[Int]]) -> Int:\n    total = 0\n    for i in 0..len(rows):\n        inner: List[Int] = rows[i].clone()\n        total = total + consume_list(inner.clone()) + len(inner)\n    return total\n\ndef pair_total(p: (List[Int], Str)) -> Int:\n    xs = p.0.clone()\n    label = p.1.clone()\n    return consume_list(xs) + len(label)\n\ndef branch_move(flag: Bool, x: Int) -> Int:\n    xs: List[Int] = [x, x + 1]\n    total = 0\n    if flag:\n        total = consume_list(xs)\n    else:\n        total = len(xs) + x\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    z: Int = {z}\n    xs: List[Int] = [x, y, x + y]\n    print(consume_list(xs))\n    s = \"{word}\" + \"{other}\"\n    print(consume_str(s))\n    print(x + y)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    more: List[Int] = [x, y]\n    returned: List[Int] = move_back(more)\n    print(len(returned))\n    print(consume_list(returned))\n    print(consume_str(str_roundtrip(\"hi\" + \"!\")))\n    print(total_after_clone([x, y, x + y]))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    bag = Bag([x, y], \"{word}\" + \"{other}\")\n    print(bag_total(bag))\n    print(consume_bag(bag))\n    print(replace_items([x, y], z))\n    print(clone_total([x, y, z]))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    rows: List[List[Int]] = [[x, y], [z, x + z]]\n    print(nested_clone_all(rows))\n    pair: (List[Int], Str) = ([x, y], \"{word}\" + \"!\")\n    print(pair_total(pair))\n    print(branch_move(True, x))\n    print(branch_move(False, y))"
        );
    }
    out
}

fn generate_control_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let z = rng.below(5) + 1;
    let mut out = String::new();
    out.push_str(
        "def classify(n: Int) -> Int:\n    if n < 0:\n        return -1\n    elif n == 0:\n        return 0\n    elif n < 10:\n        return 1\n    else:\n        return 2\n\ndef clamp_step(v: Int, cap: Int) -> Int:\n    if v > cap:\n        return cap\n    if v < -cap:\n        return -cap\n    return v\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef nested_branch(x: Int, y: Int) -> Int:\n    total = 0\n    if x > y:\n        if x % 2 == 0:\n            total = x * 2\n        else:\n            total = x + y\n    else:\n        if y % 2 == 0:\n            total = y * 2\n        else:\n            total = x + y\n    return total\n\ndef choose(flag: Bool, a: Int, b: Int) -> Int:\n    if flag:\n        return a\n    else:\n        return b\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef early_chain(xs: ref List[Int]) -> Int:\n    for i in 0..len(xs):\n        v = xs[i]\n        if v < 0:\n            return -1\n        if v == 0:\n            return 0\n    return 1\n\ndef while_guard(n: Int) -> Int:\n    total = 0\n    while total < n:\n        total = total + 1\n        if total == 2:\n            continue\n        if total > 8:\n            break\n    return total\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\nstruct Gate:\n    open: Bool\n    limit: Int\n\ndef Gate.decide(self: ref Gate, value: Int) -> Int:\n    if not self.open:\n        return -1\n    if value > self.limit:\n        return self.limit\n    return value\n\ndef branch_return(x: Int, y: Int, z: Int) -> Int:\n    if x == y:\n        if y == z:\n            return 0\n        return 1\n    elif x == z:\n        return 2\n    elif y == z:\n        return 3\n    else:\n        if x > y and y > z:\n            return 4\n        return 5\n\ndef count_hits(xs: ref List[Int], threshold: Int) -> Int:\n    hits = 0\n    for i in 0..len(xs):\n        if xs[i] >= threshold:\n            hits = hits + 1\n    return hits\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    z: Int = {z}\n    print(classify(0 - x))\n    print(classify(0))\n    print(classify(x))\n    print(clamp_step(x + y, z))\n    print(clamp_step(0 - (x + y), z))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    print(nested_branch(x, y))\n    print(nested_branch(y, x))\n    print(nested_branch(x, x))\n    print(choose(True, x, y))\n    print(choose(False, x, y))"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    xs: List[Int] = [x, y, 0, x + y]\n    print(early_chain(xs))\n    neg: List[Int] = [x, 0 - y]\n    print(early_chain(neg))\n    print(while_guard(x + y))\n    print(while_guard(12))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    gate = Gate(True, x + y)\n    print(gate.decide(z))\n    closed = Gate(False, y)\n    print(closed.decide(x))\n    print(branch_return(x, y, z))\n    print(branch_return(x, x, z))\n    print(branch_return(x, y, x))\n    print(branch_return(y, z, y))\n    print(branch_return(x, y, x + y))\n    print(count_hits(xs, y))\n    print(count_hits(xs, x + y + 10))"
        );
    }
    out
}

fn generate_methods_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let z = rng.below(5) + 1;
    let mut out = String::new();
    out.push_str(
        "struct Point:\n    x: Int\n    y: Int\n\ndef Point.sum(self: ref Point) -> Int:\n    return self.x + self.y\n\ndef Point.scaled(self: ref Point, k: Int) -> Point:\n    return Point(self.x * k, self.y * k)\n\ndef Point.pair(self: ref Point) -> (Int, Int):\n    return (self.x, self.y)\n\ndef make_point(x: Int, y: Int) -> Point:\n    return Point(x, y)\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef Point.shift(self: mut ref Point, dx: Int, dy: Int) -> None:\n    self.x = self.x + dx\n    self.y = self.y + dy\n\ndef Point.total_with(self: ref Point, other: ref Point) -> Int:\n    return self.x + self.y + other.x + other.y\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\nstruct Rect:\n    origin: Point\n    width: Int\n    height: Int\n\ndef Rect.area(self: ref Rect) -> Int:\n    return self.width * self.height\n\ndef Rect.origin_sum(self: ref Rect) -> Int:\n    return self.origin.x + self.origin.y\n\ndef Rect.grow(self: mut ref Rect, by: Int) -> None:\n    self.width = self.width + by\n    self.height = self.height + by\n\ndef Rect.contains(self: ref Rect, p: ref Point) -> Bool:\n    return p.x >= self.origin.x and p.x <= self.origin.x + self.width and p.y >= self.origin.y and p.y <= self.origin.y + self.height\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\nstruct Bag:\n    items: List[Int]\n    label: Str\n\ndef Bag.total(self: ref Bag) -> Int:\n    total = 0\n    for i in 0..len(self.items):\n        total = total + self.items[i]\n    return total\n\ndef Bag.relabel(self: mut ref Bag, label: Str) -> None:\n    self.label = label\n\ndef Point.scale_in_place(self: mut ref Point, k: Int) -> None:\n    self.x = self.x * k\n    self.y = self.y * k\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    z: Int = {z}\n    p = make_point(x, y)\n    print(p.sum())\n    pair: (Int, Int) = p.pair()\n    print(pair.0)\n    print(pair.1)"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    p.shift(z, x)\n    print(p.sum())\n    q = make_point(y, z)\n    print(p.total_with(q))\n    sp: Point = p.scaled(2)\n    print(sp.sum())"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    r = Rect(make_point(x, y), z, x + 1)\n    print(r.area())\n    print(r.origin_sum())\n    r.grow(1)\n    print(r.area())\n    print(r.contains(p))\n    print(r.contains(q))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    bag = Bag([x, y, z], \"a\" + \"b\")\n    print(bag.total())\n    bag.relabel(\"c\" + \"d\")\n    print(bag.label.clone())\n    p.scale_in_place(z)\n    print(p.sum())\n    moved = p.scaled(z)\n    print(moved.sum())\n    tmp = Rect(moved, y, z)\n    print(tmp.area())"
        );
    }
    out
}

fn generate_bindings_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(7) + 1;
    let y = rng.below(7) + 1;
    let z = rng.below(5) + 1;
    let mut out = String::new();
    out.push_str("def pair_sum(p: (Int, Int)) -> Int:\n    let (a, b) = p\n    return a + b\n");
    if level >= 1 {
        out.push_str(
            "\ndef nested_sum(p: ((Int, Int), Int)) -> Int:\n    let ((a, b), c) = p\n    return a + b + c\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef local_mix(x: Int, y: Int) -> Int:\n    let first: Int = x + y\n    let second = first * 2\n    return second\n\ndef typed_flag(x: Int, y: Int) -> Bool:\n    let left: Bool = x < y\n    let right: Bool = x != y\n    return left and right\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef affine_let(x: Int, y: Int) -> Int:\n    let text: Str = \"a\" + \"b\"\n    let copy: Str = text.clone()\n    let size = len(text) + len(copy) + x\n    let xs: List[Int] = [x, y, size]\n    let total = sum_list(xs)\n    return total\n\ndef sum_list(xs: List[Int]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        total = total + xs[i]\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    let a: Int = x + y\n    let b = a * 2\n    let c: Int = {z}\n    let flag: Bool = a < b\n    let text = \"ab\" + \"cd\"\n    let pair: (Int, Int) = (a, b)\n    let (p, q) = pair\n    print(a)\n    print(b)\n    print(flag)\n    print(len(text))\n    print(p)\n    print(q)\n    print(pair_sum((p, q)))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    let nested: ((Int, Int), Int) = ((x, y), p)\n    let ((n, m), k) = nested\n    print(nested_sum(((n, m), k)))\n    print(n)\n    print(m)\n    print(k)"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    print(local_mix(x, c))\n    print(typed_flag(x, y))"
        );
    }
    if level >= 3 {
        let _ = writeln!(out, "    print(affine_let(x, y))");
    }
    out
}

fn generate_comparisons_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(5) + 1;
    let y = rng.below(5) + 1;
    let flag = if rng.below(2) == 0 { "True" } else { "False" };
    let mut out = String::new();
    out.push_str(
        "def rel_mask(a: Int, b: Int) -> Int:\n    mask = 0\n    if a == b:\n        mask = mask + 1\n    if a != b:\n        mask = mask + 2\n    if a < b:\n        mask = mask + 4\n    if a <= b:\n        mask = mask + 8\n    if a > b:\n        mask = mask + 16\n    if a >= b:\n        mask = mask + 32\n    return mask\n\ndef same_bool(a: Bool, b: Bool) -> Bool:\n    return a == b\n\ndef diff_bool(a: Bool, b: Bool) -> Bool:\n    return a != b\n\ndef same_str(a: Str, b: Str) -> Bool:\n    return a == b\n",
    );
    if level >= 1 {
        out.push_str(
            "\nstruct Key:\n    a: Int\n    b: Bool\n\ndef Key.op_eq(self: ref Key, other: ref Key) -> Bool:\n    return self.a == other.a and self.b == other.b\n\ndef Key.op_lt(self: ref Key, other: ref Key) -> Bool:\n    return self.a < other.a\n\ndef key_score(k: Key, other: Key) -> Int:\n    if k == other:\n        return 1\n    if k < other:\n        return 2\n    if k != other:\n        return 3\n    return 0\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef tuple_rel(a: (Int, Int), b: (Int, Int)) -> Int:\n    if a == b:\n        return 1\n    if a < b:\n        return 2\n    if a <= b:\n        return 3\n    if a > b:\n        return 4\n    if a >= b:\n        return 5\n    return 0\n\ndef mixed_eq(a: (Int, Bool), b: (Int, Bool)) -> Bool:\n    return a == b\n",
        );
    }
    if level >= 3 {
        out.push_str(
            "\ndef nested_rel(a: ((Int, Int), Int), b: ((Int, Int), Int)) -> Int:\n    if a == b:\n        return 1\n    if a < b:\n        return 2\n    if a > b:\n        return 3\n    return 0\n\ndef lane_mask(a: Vector[Int, 4], b: Vector[Int, 4]) -> Vector[Bool, 4]:\n    return a < b\n\ndef mask_bits(m: Vector[Bool, 4]) -> Int:\n    n = 0\n    if m[0]:\n        n = n + 1\n    if m[1]:\n        n = n + 2\n    if m[2]:\n        n = n + 4\n    if m[3]:\n        n = n + 8\n    return n\n",
        );
    }
    let _ = writeln!(
        out,
        "def main():\n    x: Int = {x}\n    y: Int = {y}\n    flag: Bool = {flag}\n    print(rel_mask(x, y))\n    print(rel_mask(y, x))\n    print(rel_mask(x, x))\n    print(x < y)\n    print(x >= y)\n    print(x != y)\n    print(same_bool(flag, not flag))\n    print(diff_bool(flag, flag))\n    print(flag == True)\n    print(same_str(\"ab\", \"ab\"))\n    print(same_str(\"ab\", \"bc\"))"
    );
    if level >= 1 {
        let _ = writeln!(
            out,
            "    k1 = Key(x, flag)\n    k2 = Key(y, not flag)\n    k3 = Key(x, flag)\n    print(key_score(k1, k3))\n    print(key_score(k1, k2))\n    print(k1 == k3)\n    print(k1 != k2)\n    print(k1 < k2)"
        );
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    t1: (Int, Int) = (x, y)\n    t2: (Int, Int) = (y, x)\n    print(tuple_rel(t1, t2))\n    print(tuple_rel(t1, t1))\n    print(tuple_rel(t2, t1))\n    m1: (Int, Bool) = (x, flag)\n    m2: (Int, Bool) = (x, not flag)\n    print(mixed_eq(m1, m1))\n    print(mixed_eq(m1, m2))"
        );
    }
    if level >= 3 {
        let _ = writeln!(
            out,
            "    n1: ((Int, Int), Int) = ((x, y), x)\n    n2: ((Int, Int), Int) = ((x, y), y)\n    print(nested_rel(n1, n2))\n    print(nested_rel(n1, n1))\n    print(nested_rel(n2, n1))\n    va: Vector[Int, 4] = [x, y, x + 1, y + 1]\n    vb: Vector[Int, 4] = [y, x, y + 1, x + 1]\n    lt_mask: Vector[Bool, 4] = va < vb\n    eq_mask: Vector[Bool, 4] = va == vb\n    print(mask_bits(lane_mask(va, vb)))\n    print(mask_bits(lt_mask))\n    print(mask_bits(eq_mask))"
        );
    }
    out
}

fn generate_contract_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let hi = rng.below(9) + 1;
    let n = rng.below(8) + 1;
    let c0 = rng.below(9) + 1;
    let mut out = String::new();
    out.push_str(
        "def clamp(x: Int, lo: Int, hi: Int) -> Int:\n    requires lo <= hi\n    ensures lo <= result and result <= hi\n    if x < lo:\n        return lo\n    elif x > hi:\n        return hi\n    else:\n        return x\n",
    );
    if level >= 1 {
        out.push_str(
            "\ndef sum_to(n: Int) -> Int:\n    requires n >= 0\n    ensures result >= 0\n    total = 0\n    i = 0\n    while i < n:\n        invariant i <= n\n        total = total + i\n        i = i + 1\n    return total\n",
        );
    }
    if level >= 2 {
        out.push_str(
            "\ndef sum_list(xs: ref List[Int]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        total = total + xs[i]\n    return total\n",
        );
    }
    let _ = writeln!(
        out,
        "\ndef main():\n    print(clamp({x}, 0, {hi}))\n    assert clamp({x}, 0, {hi}) == clamp({x}, 0, {hi})"
    );
    if level >= 1 {
        let _ = writeln!(out, "    print(sum_to({n}))");
    }
    if level >= 2 {
        let _ = writeln!(
            out,
            "    xs: List[Int] = [{x}, {y}, {c0}]\n    print(sum_list(xs))"
        );
    }
    if level >= 3 {
        out.push_str(
            "    for v in xs:\n        print(v)\n    label = \"a\" + \"b\" + \"\"\n    print(len(label))\n",
        );
    }
    out
}

fn generate_trait_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let c0 = rng.below(9) + 1;
    let c1 = rng.below(5) + 1;
    let c2 = rng.below(5) + 1;
    let mut decls = String::new();
    let mut body = String::new();
    let _ = writeln!(
        decls,
        "trait Score:\n    def score(self: ref Self) -> Int:\n\ntrait Bump:\n    def bump(self: mut ref Self, by: Int):\n    def total(self: ref Self) -> Int:\n\nstruct Pair:\n    a: Int\n    b: Int\n\nstruct Cell:\n    n: Int\n\nstruct Wrap[T: Score]:\n    value: T\n\nimpl Score for Pair:\n    def Pair.score(self: ref Pair) -> Int:\n        return self.a + self.b\n\nimpl Score for Cell:\n    def Cell.score(self: ref Cell) -> Int:\n        return self.n\n\nimpl Bump for Cell:\n    def Cell.bump(self: mut ref Cell, by: Int):\n        self.n += by\n    def Cell.total(self: ref Cell) -> Int:\n        return self.n\n\nimpl[T: Score] Score for Wrap[T]:\n    def Wrap.score(self: ref Wrap[T]) -> Int:\n        inner = self.value.clone()\n        return Score.score(inner) + {c0}\n\ndef describe[T: Score](v: ref T) -> Int:\n    return v.score() + 1\n\ndef bump_twice[T: Bump](v: mut ref T):\n    v.bump({c1})\n    v.bump({c2})\n"
    );
    let _ = writeln!(
        body,
        "    p = Pair({x}, {y})\n    print(describe(p))\n    c = Cell({x})\n    print(describe(c))\n    bump_twice(c)\n    print(c.total())"
    );
    if level >= 1 {
        decls.push_str(
            "\nstruct Label:\n    text: Str\n\nimpl Score for Label:\n    def Label.score(self: ref Label) -> Int:\n        return len(self.text)\n",
        );
        body.push_str(
            "\n    print(Score.score(p))\n    l = Label(\"ab\" + \"\")\n    print(describe(l))",
        );
    }
    if level >= 2 {
        let _ = writeln!(
            body,
            "\n    w = Wrap(p)\n    print(describe(w))\n    print(Score.score(w))\n    c.bump({c0})\n    print(c.total())"
        );
    }
    if level >= 3 {
        decls.push_str(
            "\ndef score_two[A: Score, B: Score](a: ref A, b: ref B) -> Int:\n    return a.score() + b.score()\n",
        );
        let _ = writeln!(
            body,
            "\n    wc = Wrap(c.clone())\n    print(describe(wc))\n    print(score_two(p, l))\n    print(score_two(w, c))"
        );
    }
    format!("{decls}\ndef main():\n{body}\n")
}

fn generate_pattern_family(rng: &mut FuzzRng, level: u32) -> String {
    let x = rng.below(9) + 1;
    let y = rng.below(9) + 1;
    let c0 = rng.below(9) + 1;
    let c1 = rng.below(9) + 1;
    let c2 = rng.below(9) + 1;
    let field_bool = fuzz_bool_expr(rng, &[], 1);
    let mut decls = String::new();
    let mut body = String::new();
    let _ = writeln!(
        decls,
        "enum Shape:\n    Circle(Int)\n    Rect(Int, Int)\n    Empty\n\ndef classify(p: (Int, Bool)) -> Int:\n    match p:\n        case (1 | 2, True):\n            return {c0}\n        case (3 | 4, _):\n            return {c1}\n        case (x, b) if b:\n            return x + {c2}\n        case (_, _):\n            return 0\n\ndef bind(p: (Int, Int)) -> Int:\n    match p:\n        case (1, x) | (2, x):\n            return x\n        case (y, _):\n            return y\n\ndef shape(s: Shape) -> Int:\n    match s:\n        case Shape.Circle(r) if r > 3:\n            return r * 2\n        case Shape.Circle(r):\n            return r + 1\n        case Shape.Rect(a, b):\n            return a * b\n        case Shape.Empty:\n            return -1\n\ndef nested(o: Option[(Int, Bool)]) -> Int:\n    match o:\n        case Some((v, b)) if b:\n            return v + 10\n        case Some((v, b)):\n            return v - 1\n        case None:\n            return 0\n\ndef sum_pair(pair: (Int, Int)) -> Int:\n    let (a, b) = pair\n    return a + b\n"
    );
    let _ = writeln!(
        body,
        "    let x: Int = {x}\n    let y: Int = {y}\n    let t: (Int, Int) = (x, y)\n    print(classify((1, True)))\n    print(classify((2, True)))\n    print(classify((4, False)))\n    print(classify((5, {field_bool})))\n    print(bind((1, x)))\n    print(bind((x + 1, y)))\n    print(shape(Shape.Circle(4)))\n    print(shape(Shape.Circle(x)))\n    print(shape(Shape.Rect(x, y)))\n    print(shape(Shape.Empty))\n    print(sum_pair(t))"
    );
    if level >= 1 {
        let _ = writeln!(
            body,
            "\n    print(nested(Some((x, {field_bool}))))\n    miss: Option[(Int, Bool)] = None\n    print(nested(miss))"
        );
    }
    if level >= 2 {
        decls.push_str(
            "\nenum Mode:\n    Big(Int)\n    Small(Int)\n    Zero\n\ndef mode_value(m: (Mode, Int)) -> Int:\n    match m:\n        case (Mode.Big(v) | Mode.Small(v), k) if v > 0:\n            return v + k\n        case (Mode.Big(v) | Mode.Small(v), _):\n            return -v\n        case (Mode.Zero, k):\n            return k\n",
        );
        let _ = writeln!(
            body,
            "\n    print(mode_value((Mode.Big({x}), {y})))\n    print(mode_value((Mode.Small(-{y}), {x})))\n    print(mode_value((Mode.Zero, {c0})))"
        );
    }
    if level >= 3 {
        decls.push_str(
            "\ndef shapes(p: (Shape, Bool)) -> Int:\n    match p:\n        case (Shape.Circle(r), True):\n            return r * 3\n        case (Shape.Circle(r), False):\n            return r\n        case (Shape.Rect(a, b), True):\n            return a + b\n        case (Shape.Rect(a, b), False):\n            return a - b\n        case (Shape.Empty, True):\n            return 1\n        case (Shape.Empty, False):\n            return 0\n\ndef deep(p: ((Option[Int], Int), Int)) -> Int:\n    match p:\n        case ((Some(v), a), b) if v == a:\n            return v + b\n        case ((Some(v), a), b):\n            return a + b\n        case ((None, a), b):\n            return a - b\n",
        );
        let _ = writeln!(
            body,
            "\n    print(shapes((Shape.Circle({x}), True)))\n    print(shapes((Shape.Rect({x}, {y}), False)))\n    print(shapes((Shape.Empty, False)))\n    print(deep(((Some({x}), {x}), {y})))\n    print(deep(((Some({x}), {y}), {c0})))\n    print(deep(((None, {y}), {c0})))"
        );
    }
    format!("{decls}\ndef main():\n{body}\n")
}

static TEMP_DIFF_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

struct NativeRun {
    stdout: String,
    stderr: String,
    exit: i32,
    success: bool,
}

fn run_native(path: &Path) -> Result<NativeRun, String> {
    let output = std::process::Command::new(path)
        .output()
        .map_err(|e| format!("cannot run `{}`: {e}", path.display()))?;
    Ok(NativeRun {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit: output.status.code().unwrap_or(-1),
        success: output.status.success(),
    })
}

fn matches_native(
    interpreter: &octo_compiler::interp::RunResult,
    native: &NativeRun,
    target: &str,
) -> bool {
    match interpreter {
        octo_compiler::interp::RunResult::Ok { stdout } => {
            native.success && native.stdout == *stdout
        }
        octo_compiler::interp::RunResult::Trap { stdout, trap } => {
            !native.success
                && native.stdout == *stdout
                && native.stderr.trim_end() == trap.message(target)
        }
    }
}

fn write_native_line(
    out: &mut String,
    label: &str,
    interpreter: &octo_compiler::interp::RunResult,
    native: &NativeRun,
    target: &str,
) {
    let matched = matches_native(interpreter, native, target);
    match interpreter {
        octo_compiler::interp::RunResult::Ok { .. } => {
            let _ = writeln!(
                out,
                "{label}: {} exit={} stdout={}",
                if native.success { "ok" } else { "mismatch" },
                native.exit,
                quote_outline_string(&native.stdout)
            );
        }
        octo_compiler::interp::RunResult::Trap { .. } => {
            let _ = writeln!(
                out,
                "{label}: {} exit={} stdout={} stderr={} matched={matched}",
                if matched { "trap" } else { "mismatch" },
                native.exit,
                quote_outline_string(&native.stdout),
                quote_outline_string(native.stderr.trim_end())
            );
        }
    }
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
    let rendered: Vec<String> = params
        .iter()
        .map(|param| {
            if param.bounds.is_empty() {
                param.name.clone()
            } else {
                let bounds: Vec<&str> = param.bounds.iter().map(|b| b.name.as_str()).collect();
                format!("{}: {}", param.name, bounds.join(" + "))
            }
        })
        .collect();
    format!("[{}]", rendered.join(", "))
}

fn outline_attribute(attribute: &ast::Attribute) -> String {
    if attribute.args.is_empty() {
        format!("@{}", attribute.name)
    } else {
        let args: Vec<&str> = attribute.args.iter().map(|arg| arg.text.as_str()).collect();
        format!("@{}({})", attribute.name, args.join(", "))
    }
}

fn push_outline_attributes(out: &mut String, attributes: &[ast::Attribute], indent: &str) {
    for attribute in attributes {
        out.push_str(&format!("{indent}{}\n", outline_attribute(attribute)));
    }
}

fn push_show_attributes(out: &mut String, attributes: &[ast::Attribute]) {
    for attribute in attributes {
        out.push_str(&format!("attribute={}\n", outline_attribute(attribute)));
    }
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
            push_outline_attributes(&mut out, &constant.attributes, "  ");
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
            push_outline_attributes(&mut out, &decl.attributes, "  ");
            let visibility = if decl.visible { "pub " } else { "" };
            out.push_str(&format!(
                "  {visibility}struct {}{}:\n",
                decl.name,
                outline_type_params(&decl.type_params)
            ));
            for field in &decl.fields {
                push_outline_attributes(&mut out, &field.attributes, "    ");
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
            push_outline_attributes(&mut out, &decl.attributes, "  ");
            let visibility = if decl.visible { "pub " } else { "" };
            out.push_str(&format!(
                "  {visibility}enum {}{}:\n",
                decl.name,
                outline_type_params(&decl.type_params)
            ));
            for variant in &decl.variants {
                push_outline_attributes(&mut out, &variant.attributes, "    ");
                if variant.fields.is_empty() {
                    out.push_str(&format!("    {}\n", variant.name));
                } else {
                    let fields: Vec<String> = variant.fields.iter().map(outline_type).collect();
                    out.push_str(&format!("    {}({})\n", variant.name, fields.join(", ")));
                }
            }
        }
    }
    if !program.traits.is_empty() {
        out.push_str("traits:\n");
        for decl in &program.traits {
            push_outline_attributes(&mut out, &decl.attributes, "  ");
            let visibility = if decl.visible { "pub " } else { "" };
            out.push_str(&format!("  {visibility}trait {}:\n", decl.name));
            for method in &decl.methods {
                push_outline_attributes(&mut out, &method.attributes, "    ");
                let params: Vec<String> = method
                    .params
                    .iter()
                    .map(|param| format!("{}: {}", param.name, outline_type(&param.ty)))
                    .collect();
                let ret = method
                    .ret
                    .as_ref()
                    .map(|ty| format!(" -> {}", outline_type(ty)))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "    def {}{}({}){}\n",
                    method.name,
                    outline_type_params(&method.type_params),
                    params.join(", "),
                    ret
                ));
            }
        }
    }
    if !program.impls.is_empty() {
        out.push_str("impls:\n");
        for decl in &program.impls {
            push_outline_attributes(&mut out, &decl.attributes, "  ");
            out.push_str(&format!(
                "  impl {} for {}{}:\n",
                decl.trait_name,
                decl.type_name,
                outline_type_params(&decl.type_params)
            ));
            for method in &decl.methods {
                push_outline_attributes(&mut out, &method.attributes, "    ");
                let params: Vec<String> = method
                    .params
                    .iter()
                    .map(|param| format!("{}: {}", param.name, outline_type(&param.ty)))
                    .collect();
                let ret = method
                    .ret
                    .as_ref()
                    .map(|ty| format!(" -> {}", outline_type(ty)))
                    .unwrap_or_default();
                out.push_str(&format!(
                    "    def {}{}({}){}\n",
                    method.name,
                    outline_type_params(&method.type_params),
                    params.join(", "),
                    ret
                ));
            }
        }
    }
    if !program.functions.is_empty() {
        out.push_str("functions:\n");
        for function in &program.functions {
            push_outline_attributes(&mut out, &function.attributes, "  ");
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
            push_outline_attributes(&mut out, &test.attributes, "  ");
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
        Err("docs/handover.md counts block is stale; run `cargo run -q -p octo-dev -- counts --write`".to_string())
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

fn check_agents_guide_text(text: &str, findings: &mut Vec<String>) {
    let bytes = text.len();
    if bytes > AGENTS_CONTEXT_BUDGET_BYTES {
        findings.push(format!(
            "AGENTS.md is {bytes} bytes, over the {AGENTS_CONTEXT_BUDGET_BYTES}-byte runtime context budget; move detail into package-local worker guides"
        ));
    }
    if !text.contains("## Worker guides") {
        findings.push(
            "AGENTS.md is missing the `## Worker guides` section linking package-local guides"
                .to_string(),
        );
    }
    for (guide, _) in WORKER_GUIDES {
        if !text.contains(guide) {
            findings.push(format!(
                "AGENTS.md must link package-local worker guide `{guide}`"
            ));
        }
    }
}

fn check_worker_guide_text(
    file: &str,
    text: &str,
    canonical_docs: &[&str],
    findings: &mut Vec<String>,
) {
    if text.trim().is_empty() {
        findings.push(format!("{file} is empty"));
        return;
    }
    if !text.contains("AGENTS.md") {
        findings.push(format!("{file} must link the root `AGENTS.md`"));
    }
    for doc in canonical_docs {
        if !text.contains(doc) {
            findings.push(format!("{file} must link canonical document `{doc}`"));
        }
    }
    if text.contains("> **Canonical role:**") {
        findings.push(format!(
            "{file} is a worker guide, not a canonical document; link canonical docs instead of claiming a canonical role"
        ));
    }
    check_no_suite_totals(file, text, findings);
}

fn audit_worker_guides(root: &Path, findings: &mut Vec<String>) {
    match fs::read_to_string(root.join("AGENTS.md")) {
        Ok(text) => check_agents_guide_text(&text, findings),
        Err(error) => findings.push(format!("cannot read `AGENTS.md`: {error}")),
    }
    for (guide, canonical_docs) in WORKER_GUIDES {
        match fs::read_to_string(root.join(guide)) {
            Ok(text) => check_worker_guide_text(guide, &text, canonical_docs, findings),
            Err(error) => findings.push(format!(
                "missing package-local worker guide `{guide}`: {error}"
            )),
        }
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

fn audit_backends(name: &str, text: &str, findings: &mut Vec<String>) {
    let mut seen_owned = false;
    let mut seen_unsupported = false;
    for (line_index, line) in text.lines().enumerate() {
        let (directive_part, comment) = match line.split_once('#') {
            Some((directive, comment)) => (directive, Some(comment.trim())),
            None => (line, None),
        };
        let directive = directive_part.trim();
        if directive.is_empty() {
            continue;
        }
        match directive {
            "owned" => {
                if seen_owned {
                    findings.push(format!(
                        "tests/run/{name}/backends repeats `owned` on line {}",
                        line_index + 1
                    ));
                }
                seen_owned = true;
            }
            "owned-unsupported" => {
                if seen_unsupported {
                    findings.push(format!(
                        "tests/run/{name}/backends repeats `owned-unsupported` on line {}",
                        line_index + 1
                    ));
                }
                if comment.is_none_or(str::is_empty) {
                    findings.push(format!(
                        "tests/run/{name}/backends must explain `owned-unsupported` with a `#` comment on line {}",
                        line_index + 1
                    ));
                }
                seen_unsupported = true;
            }
            other => findings.push(format!(
                "tests/run/{name}/backends has unknown directive `{other}` on line {}",
                line_index + 1
            )),
        }
    }
    if seen_owned && seen_unsupported {
        findings.push(format!(
            "tests/run/{name}/backends cannot combine `owned` and `owned-unsupported`"
        ));
    }
    if !seen_owned && !seen_unsupported {
        findings.push(format!("tests/run/{name}/backends has no directives"));
    }
}

fn audit_fixtures(root: &Path, findings: &mut Vec<String>) {
    if let Ok(names) = case_names(&root.join("tests/ui")) {
        for name in names {
            let dir = root.join("tests/ui").join(&name);
            if !dir.join("input.octo").is_file() {
                findings.push(format!("tests/ui/{name} is missing input.octo"));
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
                if !dir.join("input.octo").is_file() {
                    findings.push(format!("{rel}/{name} is missing input.octo"));
                }
                if !dir.join("expected.exit").is_file() {
                    findings.push(format!("{rel}/{name} is missing expected.exit"));
                }
                if rel == "tests/run" {
                    let path = dir.join("backends");
                    if !path.is_file() {
                        findings.push(format!("tests/run/{name} is missing backends"));
                    } else {
                        match fs::read_to_string(&path) {
                            Ok(text) => audit_backends(&name, &text, findings),
                            Err(error) => findings
                                .push(format!("cannot read `tests/run/{name}/backends`: {error}")),
                        }
                    }
                }
            }
        }
    }
    if let Ok(names) = case_names(&root.join("tests/pass")) {
        for name in names {
            let dir = root.join("tests/pass").join(&name);
            if !dir.join("input.octo").is_file() {
                findings.push(format!("tests/pass/{name} is missing input.octo"));
            }
            match fs::read_to_string(dir.join("expected.dump")) {
                Ok(text) if !text.trim().is_empty() => {}
                Ok(_) => findings.push(format!("tests/pass/{name}/expected.dump is empty")),
                Err(_) => findings.push(format!("tests/pass/{name} is missing expected.dump")),
            }
        }
    }
    for rel in [
        "tests/rust_to_octo/expected.ll",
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
            let mut doc_files = vec![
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
            doc_files.extend(WORKER_GUIDES.iter().map(|(guide, _)| *guide));
            scan_d_files(root, &doc_files, &valid, max, &mut findings);
            let mut code_files = vec![
                "AGENTS.md",
                "README.md",
                "docs/design.md",
                "docs/forward-design.md",
                "docs/handover.md",
                "docs/plan.md",
                "docs/ci-matrix.md",
            ];
            code_files.extend(WORKER_GUIDES.iter().map(|(guide, _)| *guide));
            match defined_error_codes(root) {
                Ok(codes) => scan_error_codes(root, &code_files, &codes, &mut findings),
                Err(error) => findings.push(error),
            }
        }
        Err(error) => findings.push(error),
    }
    audit_doc_roles(root, &mut findings);
    audit_worker_guides(root, &mut findings);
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
    fn backends_directives_require_owned_or_explained_unsupported() {
        let mut findings = Vec::new();
        audit_backends("ok", "owned\n", &mut findings);
        assert!(findings.is_empty(), "{findings:?}");
        audit_backends(
            "unsupported",
            "owned-unsupported # pinned Rust ABI export\n",
            &mut findings,
        );
        assert!(findings.is_empty(), "{findings:?}");

        let mut findings = Vec::new();
        audit_backends("missing-rationale", "owned-unsupported\n", &mut findings);
        assert!(
            findings
                .iter()
                .any(|finding| finding.contains("must explain `owned-unsupported`")),
            "{findings:?}"
        );

        let mut findings = Vec::new();
        audit_backends(
            "combined",
            "owned\nowned-unsupported # reason\n",
            &mut findings,
        );
        assert!(
            findings
                .iter()
                .any(|finding| finding.contains("cannot combine")),
            "{findings:?}"
        );

        let mut findings = Vec::new();
        audit_backends("empty", "# no directive\n", &mut findings);
        assert!(
            findings
                .iter()
                .any(|finding| finding.contains("no directives")),
            "{findings:?}"
        );

        let mut findings = Vec::new();
        audit_backends("unknown", "wasm\n", &mut findings);
        assert!(
            findings
                .iter()
                .any(|finding| finding.contains("unknown directive `wasm`")),
            "{findings:?}"
        );
    }

    #[test]
    fn audit_fixtures_requires_pass_corpus_inputs_and_nonempty_dumps() {
        let root = std::env::temp_dir().join(format!("octo_dev_pass_audit_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let write = |rel: &str, text: &str| {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
            fs::write(path, text).expect("write");
        };
        write("tests/pass/ok/input.octo", "def main():\n    print(1)\n");
        write("tests/pass/ok/expected.dump", "pass-run order=[]\n");
        write("tests/pass/empty/input.octo", "def main():\n    print(1)\n");
        write("tests/pass/empty/expected.dump", " \n");
        write(
            "tests/pass/missing/input.octo",
            "def main():\n    print(1)\n",
        );

        let mut findings = Vec::new();
        audit_fixtures(&root, &mut findings);
        let pass_findings: Vec<&String> = findings
            .iter()
            .filter(|finding| finding.contains("tests/pass/"))
            .collect();
        assert_eq!(pass_findings.len(), 2, "{findings:?}");
        assert!(
            pass_findings
                .iter()
                .any(|finding| finding.contains("tests/pass/empty/expected.dump is empty"))
        );
        assert!(
            pass_findings
                .iter()
                .any(|finding| finding.contains("tests/pass/missing is missing expected.dump"))
        );
        let _ = fs::remove_dir_all(&root);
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
            "# octo\n",
            CANONICAL_DOC_ROLES[1].1,
            &mut findings,
        );
        assert_eq!(findings.len(), 1);
        assert!(findings[0].contains("canonical role banner"));
        findings.clear();
        let text = format!("# octo\n\n{}\n", CANONICAL_DOC_ROLES[1].1);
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
    fn worker_guide_gate_enforces_root_context_budget_and_links() {
        let mut findings = Vec::new();
        check_agents_guide_text("# AGENTS\n", &mut findings);
        assert!(
            findings.iter().any(|f| f.contains("## Worker guides")),
            "{findings:?}"
        );
        assert_eq!(
            findings.iter().filter(|f| f.contains("must link")).count(),
            WORKER_GUIDES.len()
        );

        let base = format!(
            "## Worker guides\n{}\n",
            WORKER_GUIDES
                .iter()
                .map(|(guide, _)| *guide)
                .collect::<Vec<_>>()
                .join("\n")
        );
        assert!(base.len() < AGENTS_CONTEXT_BUDGET_BYTES);
        let exact = format!(
            "{base}{}",
            "x".repeat(AGENTS_CONTEXT_BUDGET_BYTES - base.len())
        );
        assert_eq!(exact.len(), AGENTS_CONTEXT_BUDGET_BYTES);
        let mut findings = Vec::new();
        check_agents_guide_text(&exact, &mut findings);
        assert!(findings.is_empty(), "{findings:?}");

        let over = format!("{exact}x");
        let mut findings = Vec::new();
        check_agents_guide_text(&over, &mut findings);
        assert!(
            findings
                .iter()
                .any(|f| f.contains("runtime context budget")),
            "{findings:?}"
        );
    }

    #[test]
    fn worker_guide_gate_requires_canonical_links_and_forbids_totals() {
        let mut findings = Vec::new();
        check_worker_guide_text(
            "crates/compiler/guides/proof.md",
            "",
            &["docs/design.md"],
            &mut findings,
        );
        assert!(findings.iter().any(|f| f.contains("is empty")));

        let mut findings = Vec::new();
        check_worker_guide_text(
            "crates/compiler/guides/proof.md",
            "# Proof\nSee docs/design.md\ncompiler unit tests | 494 |\n",
            &["docs/design.md", "docs/decisions.md"],
            &mut findings,
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("must link the root `AGENTS.md`")),
            "{findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("must link canonical document `docs/decisions.md`")),
            "{findings:?}"
        );
        assert!(
            findings
                .iter()
                .any(|f| f.contains("duplicates measured totals")),
            "{findings:?}"
        );

        let mut findings = Vec::new();
        check_worker_guide_text(
            "crates/compiler/guides/proof.md",
            "# Proof\nSee [AGENTS.md](../../AGENTS.md) and docs/design.md.\n",
            &["docs/design.md"],
            &mut findings,
        );
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn fuzz_tokens_roundtrip_and_reject_malformed() {
        let case = FuzzCase {
            seed: 17,
            index: 3,
            family: FuzzFamily::Enums,
            level: 2,
        };
        let token = case.token();
        assert_eq!(token, "octo-fuzz-v1:17:3:enums:2");
        assert_eq!(FuzzCase::parse(&token).unwrap(), case);
        for bad in [
            "",
            "octo-fuzz-v1:17:3:enums",
            "octo-fuzz-v2:17:3:enums:2",
            "octo-fuzz-v1:x:3:enums:2",
            "octo-fuzz-v1:17:x:enums:2",
            "octo-fuzz-v1:17:3:unknown:2",
            "octo-fuzz-v1:17:3:enums:4",
        ] {
            assert!(FuzzCase::parse(bad).is_err(), "accepted `{bad}`");
        }
    }

    #[test]
    fn fuzz_minimization_finds_smallest_failing_level() {
        let case = FuzzCase {
            seed: 9,
            index: 5,
            family: FuzzFamily::Contracts,
            level: 3,
        };
        let minimized = minimize_failing_case(&case, |candidate| Ok(candidate.level >= 2)).unwrap();
        assert_eq!(minimized.level, 2);
        assert_eq!(minimized.seed, case.seed);
        assert_eq!(minimized.index, case.index);
        assert_eq!(minimized.family, case.family);

        let unchanged = minimize_failing_case(&case, |_| Ok(false)).unwrap();
        assert_eq!(unchanged, case);
    }

    #[test]
    fn fuzz_family_generation_is_deterministic_and_level_scoped() {
        for family in FuzzFamily::ALL {
            let low = generate_case_source(&FuzzCase {
                seed: 11,
                index: 2,
                family,
                level: 0,
            });
            let repeat = generate_case_source(&FuzzCase {
                seed: 11,
                index: 2,
                family,
                level: 0,
            });
            let high = generate_case_source(&FuzzCase {
                seed: 11,
                index: 2,
                family,
                level: FUZZ_MAX_LEVEL,
            });
            assert_eq!(
                low,
                repeat,
                "{} generation not deterministic",
                family.name()
            );
            assert!(
                high.len() > low.len(),
                "{} level {FUZZ_MAX_LEVEL} did not add work",
                family.name()
            );
            assert!(
                plan_fuzz_case(42, 0).token() != plan_fuzz_case(42, 1).token(),
                "case planning not index-dependent"
            );
        }
    }

    #[test]
    fn fuzz_families_generate_compiling_programs_across_seeds() {
        for family in FuzzFamily::ALL {
            for level in 0..=FUZZ_MAX_LEVEL {
                for seed in 0..6u64 {
                    let case = FuzzCase {
                        seed,
                        index: seed as u32,
                        family,
                        level,
                    };
                    let source = generate_case_source(&case);
                    let target = format!("fuzz_{}_{}.octo", case.seed, case.index);
                    compile_to_mir(&source, &target).unwrap_or_else(|error| {
                        panic!(
                            "{} level {level} seed {seed} failed to compile:\n{}\nsource:\n{source}",
                            family.name(),
                            error.render()
                        )
                    });
                }
            }
        }
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:traits:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:patterns:2").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:aggregates:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:parallel:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:nested:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:strings:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:tuples:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:vectors:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:loops:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:operators:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:refs:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:recursion:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:booleans:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:constants:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:bindings:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:comparisons:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:mixed:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:arithmetic:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:lists:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:ownership:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:control:3").is_ok());
        assert!(FuzzCase::parse("octo-fuzz-v1:1:0:methods:3").is_ok());
        let error = FuzzCase::parse("octo-fuzz-v1:1:0:nope:2").unwrap_err();
        assert!(error.contains("traits, patterns"), "{error}");
    }

    fn query_model(source: &str) -> QueryModel {
        let tokens = lexer::lex(source).expect("lexes");
        let program = parser::parse(&tokens).expect("parses");
        QueryModel::build(&program)
    }

    #[test]
    fn callers_query_resolves_direct_method_and_trait_sites() {
        let source = "\
trait Show:
    def show(self: ref Self) -> Int:

struct P:
    x: Int

impl Show for P:
    def P.show(self: ref P) -> Int:
        return self.x

def leaf(x: Int) -> Int:
    return x + 1

def P.touch(self: ref P) -> Int:
    return Show.show(self) + leaf(self.x)

def mid(x: Int) -> Int:
    return leaf(x)

test \"chain\":
    y = mid(1)
    assert y > 0

def entry(p: ref P) -> Int:
    return p.touch() + Show.show(p)
";
        let model = query_model(source);
        let leaf = resolve_query_targets(&model, "query.octo", "leaf").expect("leaf target");
        let leaf_report = render_callers_model(&model, "query.octo", "leaf", &leaf);
        assert!(leaf_report.contains("targets=1\n"), "{leaf_report}");
        assert!(leaf_report.contains("target def leaf\n"), "{leaf_report}");
        assert!(leaf_report.contains("callers=2\n"), "{leaf_report}");
        assert!(
            leaf_report.contains("def P.touch -> leaf\n"),
            "{leaf_report}"
        );
        assert!(leaf_report.contains("def mid -> leaf\n"), "{leaf_report}");
        let same = render_callers_model(&model, "query.octo", "leaf", &leaf);
        assert_eq!(leaf_report, same);

        let show = resolve_query_targets(&model, "query.octo", "show").expect("show target");
        assert_eq!(show.len(), 1);
        assert_eq!(model.callables[show[0]].name, "P.show");
        let show_report = render_callers_model(&model, "query.octo", "show", &show);
        assert!(show_report.contains("callers=2\n"), "{show_report}");
        assert!(
            show_report.contains("def P.touch -> P.show\n"),
            "{show_report}"
        );
        assert!(
            show_report.contains("def entry -> P.show\n"),
            "{show_report}"
        );

        let reaching = render_reaching_tests_model(&model, "query.octo", "leaf", &leaf);
        assert!(reaching.contains("tests=1\n"), "{reaching}");
        assert!(
            reaching.contains("  chain path=mid -> leaf\n"),
            "{reaching}"
        );

        let missing = resolve_query_targets(&model, "query.octo", "absent").unwrap_err();
        assert!(
            missing.contains("no callable declaration named `absent` in `query.octo`"),
            "{missing}"
        );
    }

    #[test]
    fn reaching_tests_query_uses_shortest_deterministic_paths() {
        let source = "\
def target(x: Int) -> Int:
    return x

def left(x: Int) -> Int:
    return target(x)

def right(x: Int) -> Int:
    return left(x)

def cycle(x: Int) -> Int:
    return right(x)

test \"b reaches via right\":
    y = right(1)
    assert y > 0

test \"a reaches directly\":
    assert target(2) > 0

test \"unrelated\":
    assert cycle(3) > 0
";
        let model = query_model(source);
        let targets = resolve_query_targets(&model, "query.octo", "target").expect("target");
        let report = render_reaching_tests_model(&model, "query.octo", "target", &targets);
        let expected = "\
reaching-tests query.octo target
targets=1
target def target
tests=3
  a reaches directly path=target
  b reaches via right path=right -> left -> target
  unrelated path=cycle -> right -> left -> target
";
        assert_eq!(report, expected);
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
