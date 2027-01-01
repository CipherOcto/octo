//! octo compiler library: the canonical M3 pipeline.
//!
//! ```text
//! source(s) -> lexer -> AST -> resolve/types -> typed HIR -> borrow check
//!           -> owner lowering -> MIR -> LLVM IR text
//!                                    \-> trace interpreter
//! ```
//!
//! Imports are loaded into one source table before resolution. Contracts are
//! checked at runtime from lowered MIR checks; proof-lite consumes typed HIR
//! separately (`prove`). The driver module invokes Clang on the IR text plus
//! the runtime staticlib.

mod abi;
pub mod ast;
pub mod backend;
pub mod borrow;
pub mod cfg;
pub mod dataflow;
pub mod diag;
pub mod driver;
pub mod formatter;
pub mod hir;
pub mod interface;
pub mod interp;
pub mod layout;
pub mod legality;
pub mod lexer;
pub mod llvm_ir;
mod llvm_version;
pub mod lower;
pub mod machine_ir;
pub mod meta;
pub mod mir;
mod mono;
pub mod obligation;
pub mod optimizer;
pub mod parser;
pub mod pass;
pub mod pattern;
pub mod plan;
pub mod prove;
pub mod query;
pub mod resolve;
pub mod rust_crate;
pub mod schema;
pub mod share;
pub mod target;
pub mod trap;
pub mod x86_64;

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

use diag::{Code, Diagnostic, Span};

/// Compiler-embedded minimal prelude, written in octo and loaded by
/// `import prelude`. The source lives in `prelude.octo` and is embedded at
/// build time (D113).
pub const PRELUDE_SOURCE: &str = include_str!("prelude.octo");

/// Name shown in diagnostics and runtime messages for the embedded prelude.
pub const PRELUDE_NAME: &str = "<prelude>";

/// A compile failure with the source table needed to render diagnostics from
/// any imported file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompileError {
    pub sources: Vec<String>,
    pub diagnostics: Vec<Diagnostic>,
}

impl CompileError {
    pub fn render(&self) -> String {
        self.diagnostics
            .iter()
            .map(|diagnostic| diagnostic.render_with_sources(&self.sources))
            .collect()
    }
}

/// Run the front end, import loader, resolver, and type checker, producing
/// typed HIR. `source_name` is used in runtime trap messages (normally the CLI
/// path) and as the base for resolving relative imports.
pub fn compile_to_hir(source: &str, source_name: &str) -> Result<hir::Program, CompileError> {
    let (modules, sources) = load_ast(source, source_name)?;
    resolve::resolve_modules(&modules, &sources).map_err(|diagnostics| CompileError {
        sources,
        diagnostics,
    })
}

/// Wall-clock phase timings for one compiler invocation (D386).
///
/// Phases mirror the canonical pipeline and are always measured on the local
/// process; no global state or profiling dependency is involved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompileProfile {
    /// Lex/parse/import loading plus resolve/type checking to typed HIR.
    pub front_resolve: Duration,
    /// Borrow checking over typed HIR.
    pub borrow: Duration,
    /// Owner lowering into structured MIR.
    pub lower: Duration,
    /// Explicit proof-lite check stripping (`--strip-checks`).
    pub strip: Duration,
    /// Explicit opt-in MIR pass application (`--mir-passes`, D406).
    pub mir_passes: Duration,
    /// MIR to textual LLVM IR emission.
    pub emit_ll: Duration,
}

impl CompileProfile {
    pub fn total(&self) -> Duration {
        self.front_resolve + self.borrow + self.lower + self.strip + self.mir_passes + self.emit_ll
    }
}

/// Failure from the compiling pipeline: either a front-end/borrow/lowering
/// diagnostic set or a fail-closed MIR pass error (D406).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompileFailure {
    Compile(CompileError),
    Pass(pass::PassError),
}

impl CompileFailure {
    pub fn render(&self) -> String {
        match self {
            CompileFailure::Compile(error) => error.render(),
            CompileFailure::Pass(error) => error.render(),
        }
    }
}

/// Run type checking, borrow checking, and ownership lowering, producing MIR.
pub fn compile_to_mir(source: &str, source_name: &str) -> Result<mir::Program, CompileError> {
    compile_to_mir_profiled(source, source_name).map(|(program, _)| program)
}

/// Profiled variant of [`compile_to_mir`] (D386): returns the MIR and the
/// measured front-end/borrow/lowering phases.
pub fn compile_to_mir_profiled(
    source: &str,
    source_name: &str,
) -> Result<(mir::Program, CompileProfile), CompileError> {
    compile_to_mir_with_passes_profiled(source, source_name, None, None)
        .map(|(program, _, profile, _)| (program, profile))
        .map_err(|failure| match failure {
            CompileFailure::Compile(error) => error,
            CompileFailure::Pass(_) => unreachable!("no passes requested"),
        })
}

/// How `--strip-checks` removes lowered runtime checks (D032).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripChecksMode {
    /// Remove only `ensures` checks whose proof-lite verdict is `proved`.
    Proved,
    /// Remove every lowered contract/invariant/assert `Check` statement.
    /// Arithmetic-overflow, bounds, and leak traps are still emitted.
    All,
}

impl StripChecksMode {
    pub fn as_str(self) -> &'static str {
        match self {
            StripChecksMode::Proved => "proved",
            StripChecksMode::All => "all",
        }
    }
}

/// Compile to MIR, optionally stripping runtime checks explicitly (D032).
/// Returns the MIR and the number of removed `Check` statements. Proof-lite
/// runs on the same typed HIR before lowering for `Proved`, so a check is
/// removed only when this compiler actually produced a `proved` verdict.
pub fn compile_to_mir_stripping(
    source: &str,
    source_name: &str,
    mode: StripChecksMode,
) -> Result<(mir::Program, usize), CompileError> {
    compile_to_mir_stripping_profiled(source, source_name, mode)
        .map(|(program, removed, _)| (program, removed))
}

/// Profiled variant of [`compile_to_mir_stripping`] (D386).
pub fn compile_to_mir_stripping_profiled(
    source: &str,
    source_name: &str,
    mode: StripChecksMode,
) -> Result<(mir::Program, usize, CompileProfile), CompileError> {
    compile_to_mir_with_passes_profiled(source, source_name, Some(mode), None)
        .map(|(program, removed, profile, _)| (program, removed, profile))
        .map_err(|failure| match failure {
            CompileFailure::Compile(error) => error,
            CompileFailure::Pass(_) => unreachable!("no passes requested"),
        })
}

/// Full canonical pipeline through MIR with explicit D032 stripping and
/// explicit verifier-token-gated opt-in MIR passes (D406). Passes run after
/// lowering (and after optional `--strip-checks`) in the caller-supplied order;
/// a pass error or failed verification fails closed.
pub fn compile_to_mir_with_passes_profiled(
    source: &str,
    source_name: &str,
    strip: Option<StripChecksMode>,
    passes: Option<&[String]>,
) -> Result<(mir::Program, usize, CompileProfile, Vec<pass::PassStep>), CompileFailure> {
    let started = Instant::now();
    let hir = compile_to_hir(source, source_name).map_err(CompileFailure::Compile)?;
    let front_resolve = started.elapsed();
    let started = Instant::now();
    if let Err(diagnostics) = borrow::check(&hir) {
        return Err(CompileFailure::Compile(CompileError {
            sources: hir.sources.clone(),
            diagnostics,
        }));
    }
    let borrow = started.elapsed();
    let started = Instant::now();
    let mut program = lower::lower(&hir);
    let lower = started.elapsed();
    let started = Instant::now();
    let removed = match strip {
        Some(StripChecksMode::Proved) => prove::strip_proved_checks(&hir, &mut program),
        Some(StripChecksMode::All) => strip_all_checks(&mut program),
        None => 0,
    };
    let strip = started.elapsed();
    let started = Instant::now();
    let (program, pass_steps) = if let Some(names) = passes {
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let manager = pass::PassManager::from_names(&refs).map_err(CompileFailure::Pass)?;
        let facts = prove::proved_check_facts(&hir);
        let context = pass::PassContext::new().with_proved_checks(&facts);
        let verified = pass::verify(program).map_err(CompileFailure::Pass)?;
        let run = manager
            .run(verified, &context)
            .map_err(CompileFailure::Pass)?;
        let program = run.program.into_program();
        (program, run.steps)
    } else {
        (program, Vec::new())
    };
    let mir_passes = started.elapsed();
    Ok((
        program,
        removed,
        CompileProfile {
            front_resolve,
            borrow,
            lower,
            strip,
            mir_passes,
            emit_ll: Duration::ZERO,
        },
        pass_steps,
    ))
}

/// Remove every lowered `Stmt::Check` (contracts, invariants, asserts).
/// Returns the number of removed checks; non-`Check` traps stay untouched.
pub fn strip_all_checks(program: &mut mir::Program) -> usize {
    let mut removed = 0;
    for function in &mut program.functions {
        removed += strip_checks_in_stmts(&mut function.body, &mut |_| true);
    }
    removed
}

pub(crate) fn strip_checks_in_stmts(
    stmts: &mut Vec<mir::Stmt>,
    predicate: &mut impl FnMut(&mir::Check) -> bool,
) -> usize {
    let before = stmts.len();
    stmts.retain(|stmt| match stmt {
        mir::Stmt::Check(check) => !predicate(check),
        _ => true,
    });
    let mut removed = before - stmts.len();
    for stmt in stmts.iter_mut() {
        match stmt {
            mir::Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                removed += strip_checks_in_stmts(then_body, predicate);
                removed += strip_checks_in_stmts(else_body, predicate);
            }
            mir::Stmt::Loop { body } => {
                removed += strip_checks_in_stmts(body, predicate);
            }
            mir::Stmt::ForRange { body, .. } | mir::Stmt::ForList { body, .. } => {
                removed += strip_checks_in_stmts(body, predicate);
            }
            mir::Stmt::Match { arms, .. } => {
                for arm in arms {
                    removed += strip_checks_in_stmts(&mut arm.body, predicate);
                }
            }
            _ => {}
        }
    }
    removed
}

/// Lower MIR to LLVM IR text for an executable (defines `@main`).
pub fn emit_ll(program: &mir::Program) -> String {
    llvm_ir::emit(program)
}

/// Code-bearing module names in stable program order (D110).
pub fn code_module_names(program: &mir::Program) -> Vec<String> {
    llvm_ir::module_names(program)
}

/// Emit separate-compilation native executable IR, one entry per
/// code-bearing module in stable program order (D110): `(name, IR, semantic
/// cache identity, canonical interface text)` (D135/D218).
pub fn emit_modules_ll(program: &mir::Program) -> Vec<(String, String, String, String)> {
    llvm_ir::emit_modules(program)
}

/// Emit separate-compilation native static-library IR, one entry per
/// code-bearing module in stable program order (D219): `(name, IR, semantic
/// cache identity, canonical interface text)`.
pub fn emit_library_modules_ll(program: &mir::Program) -> Vec<(String, String, String, String)> {
    llvm_ir::emit_library_modules(program)
}

/// Emit separate-compilation native executable owned x86-64 assembly, one
/// entry per code-bearing module in stable program order (D380):
/// `(name, assembly, semantic cache identity, canonical interface text)`.
pub fn emit_modules_owned(
    program: &mir::Program,
) -> Result<Vec<(String, String, String, String)>, Vec<x86_64::Unsupported>> {
    x86_64::lower_modules(program)
}

/// Emit separate-compilation native static-library owned x86-64 assembly, one
/// entry per code-bearing module in stable program order (D380).
pub fn emit_library_modules_owned(
    program: &mir::Program,
) -> Result<Vec<(String, String, String, String)>, Vec<x86_64::Unsupported>> {
    x86_64::lower_library_modules(program)
}

/// Emit separate-compilation freestanding wasm32 library IR, one entry per
/// code-bearing module in stable program order (D220).
pub fn emit_wasm_library_modules_ll(
    program: &mir::Program,
) -> Vec<(String, String, String, String)> {
    llvm_ir::emit_wasm_library_modules(program)
}

/// Lower MIR to LLVM IR text for a static library: no `@main`, all
/// octo-internal functions/helpers `internal`, only `export "C"` wrappers
/// global (D021/D022).
pub fn emit_library_ll(program: &mir::Program) -> String {
    llvm_ir::emit_library(program)
}

/// Lower MIR to freestanding `wasm32-unknown-unknown` library IR (D029):
/// library-mode symbols, `export "C"` wrappers marked `"wasm-export-name"`,
/// no `@main`.
pub fn emit_wasm_library_ll(program: &mir::Program) -> String {
    llvm_ir::emit_wasm_library(program)
}

/// Generate a native Rust crate for `export "Rust"` functions (D026/D027).
pub fn generate_rust_crate(
    program: &mir::Program,
    stem: &str,
) -> Result<rust_crate::RustCrateFiles, String> {
    rust_crate::generate_rust_crate(program, stem)
}

/// Convenience: source text straight to LLVM IR text.
pub fn compile_source_to_ll(source: &str, source_name: &str) -> Result<String, CompileError> {
    compile_source_to_ll_profiled(source, source_name).map(|(ir, _)| ir)
}

/// Profiled source-to-LLVM-IR compile (D386), including the LLVM IR emission
/// phase.
pub fn compile_source_to_ll_profiled(
    source: &str,
    source_name: &str,
) -> Result<(String, CompileProfile), CompileError> {
    let (mir, mut profile) = compile_to_mir_profiled(source, source_name)?;
    let started = Instant::now();
    let ir = emit_ll(&mir);
    profile.emit_ll = started.elapsed();
    Ok((ir, profile))
}

fn lex_parse(source: &str, source_id: u32) -> Result<ast::Program, Diagnostic> {
    let tokens = lexer::lex_with_source(source, source_id)?;
    parser::parse(&tokens)
}

fn load_ast(
    source: &str,
    source_name: &str,
) -> Result<(Vec<resolve::ModuleInput>, Vec<String>), CompileError> {
    let mut loader = Loader {
        sources: vec![source_name.to_string()],
        modules: Vec::new(),
        active: Vec::new(),
        loaded_paths: HashMap::new(),
        module_names: HashMap::new(),
        prelude_index: None,
    };
    let root = lex_parse(source, 0).map_err(|diagnostic| CompileError {
        sources: loader.sources.clone(),
        diagnostics: vec![diagnostic],
    })?;
    let root_key = normalize_path(Path::new(source_name));
    loader.active.push(root_key.clone());
    let result = loader.load_root(root, root_key);
    loader.active.pop();
    result.map_err(|diagnostics| CompileError {
        sources: loader.sources.clone(),
        diagnostics,
    })?;
    let modules = loader
        .modules
        .into_iter()
        .map(|module| resolve::ModuleInput {
            name: module.name,
            source: module.source,
            is_entry: module.is_entry,
            program: module.ast,
            imports: module.imports,
        })
        .collect();
    Ok((modules, loader.sources))
}

struct LoadedModule {
    name: String,
    source: u32,
    is_entry: bool,
    ast: ast::Program,
    imports: Vec<resolve::ModuleImport>,
}

struct Loader {
    sources: Vec<String>,
    modules: Vec<LoadedModule>,
    active: Vec<PathBuf>,
    loaded_paths: HashMap<PathBuf, usize>,
    module_names: HashMap<String, usize>,
    prelude_index: Option<usize>,
}

impl Loader {
    fn load_root(&mut self, ast: ast::Program, path_key: PathBuf) -> Result<(), Vec<Diagnostic>> {
        let index = self.register_module(ast, 0, true, Some(path_key), None)?;
        self.process_imports(index)
    }

    fn register_module(
        &mut self,
        ast: ast::Program,
        source: u32,
        is_entry: bool,
        path_key: Option<PathBuf>,
        explicit_name: Option<&str>,
    ) -> Result<usize, Vec<Diagnostic>> {
        let (name, name_span) = if let Some(name) = explicit_name {
            (name.to_string(), Span::with_source(source, 1, 1))
        } else if let Some(module) = &ast.module {
            (module.name.clone(), module.name_span)
        } else {
            let source_path = self
                .sources
                .get(source as usize)
                .cloned()
                .unwrap_or_default();
            let stem = Path::new(&source_path)
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or("");
            if !is_module_identifier(stem) {
                return Err(vec![
                    Diagnostic::new(
                        Code::Import,
                        Span::with_source(source, 1, 1),
                        format!(
                            "module name `{stem}` derived from file `{source_path}` is not a valid identifier"
                        ),
                    )
                    .with_hint("add `module <name>` as the first line of the file"),
                ]);
            }
            (stem.to_string(), Span::with_source(source, 1, 1))
        };
        if explicit_name != Some("prelude") && name == "prelude" {
            return Err(vec![
                Diagnostic::new(
                    Code::Import,
                    name_span,
                    "module name `prelude` is reserved for the embedded prelude",
                )
                .with_hint("rename the module"),
            ]);
        }
        if let Some(&existing) = self.module_names.get(&name) {
            let other_source = self
                .sources
                .get(self.modules[existing].source as usize)
                .cloned()
                .unwrap_or_else(|| "<unknown>".to_string());
            return Err(vec![
                Diagnostic::new(
                    Code::Import,
                    name_span,
                    format!("duplicate module name `{name}`"),
                )
                .with_hint(format!(
                    "module names must be unique across the program; `{name}` is already used by `{other_source}`"
                )),
            ]);
        }
        let index = self.modules.len();
        self.modules.push(LoadedModule {
            name: name.clone(),
            source,
            is_entry,
            ast,
            imports: Vec::new(),
        });
        self.module_names.insert(name, index);
        if let Some(key) = path_key {
            self.loaded_paths.insert(key, index);
        }
        Ok(index)
    }

    fn process_imports(&mut self, module_index: usize) -> Result<(), Vec<Diagnostic>> {
        let imports = self.modules[module_index].ast.imports.clone();
        for import in imports {
            let target_index = match &import.target {
                ast::ImportTarget::Prelude => {
                    if let Some(index) = self.prelude_index {
                        index
                    } else {
                        let source_id = self.sources.len() as u32;
                        self.sources.push(PRELUDE_NAME.to_string());
                        let program = lex_parse(PRELUDE_SOURCE, source_id)
                            .map_err(|diagnostic| Vec::from([diagnostic]))?;
                        let index =
                            self.register_module(program, source_id, false, None, Some("prelude"))?;
                        self.prelude_index = Some(index);
                        self.process_imports(index)?;
                        index
                    }
                }
                ast::ImportTarget::File(target) => {
                    if target.trim().is_empty() {
                        return Err(vec![
                            Diagnostic::new(
                                Code::Import,
                                import.span,
                                "import path cannot be empty",
                            )
                            .with_hint(r#"write `import "relative/path.octo"`"#),
                        ]);
                    }
                    let target_path = Path::new(target);
                    if target_path.is_absolute() {
                        return Err(vec![
                            Diagnostic::new(
                                Code::Import,
                                import.span,
                                format!("import `{target}` must be a relative path"),
                            )
                            .with_hint("imports resolve relative to the importing file"),
                        ]);
                    }
                    let importer_path = self
                        .sources
                        .get(self.modules[module_index].source as usize)
                        .cloned()
                        .unwrap_or_default();
                    let base = Path::new(&importer_path)
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_default();
                    let normalized = normalize_path(&base.join(target_path));
                    if self.active.contains(&normalized) {
                        return Err(vec![
                            Diagnostic::new(
                                Code::Import,
                                import.span,
                                format!("import cycle detected involving `{target}`"),
                            )
                            .with_hint("remove the cyclic import"),
                        ]);
                    }
                    if let Some(&index) = self.loaded_paths.get(&normalized) {
                        index
                    } else {
                        let display = normalized.to_string_lossy().into_owned();
                        let imported_source = match std::fs::read_to_string(&normalized) {
                            Ok(text) => text,
                            Err(error) => {
                                let reason = if error.kind() == std::io::ErrorKind::NotFound {
                                    "file not found".to_string()
                                } else {
                                    "cannot read file".to_string()
                                };
                                return Err(vec![
                                    Diagnostic::new(
                                        Code::Import,
                                        import.span,
                                        format!("cannot import `{target}`: {reason}"),
                                    )
                                    .with_hint(format!("looked for `{display}`")),
                                ]);
                            }
                        };
                        let source_id = self.sources.len() as u32;
                        self.sources.push(display);
                        self.active.push(normalized.clone());
                        let program = lex_parse(&imported_source, source_id)
                            .map_err(|diagnostic| Vec::from([diagnostic]))?;
                        let index = self.register_module(
                            program,
                            source_id,
                            false,
                            Some(normalized.clone()),
                            None,
                        )?;
                        self.process_imports(index)?;
                        self.active.pop();
                        index
                    }
                }
            };
            let target_name = self.modules[target_index].name.clone();
            let alias = import.alias.clone();
            if let Some(existing) = self.modules[module_index]
                .imports
                .iter_mut()
                .find(|edge| edge.module == target_name && edge.alias == alias)
            {
                existing.visible |= import.visible;
            } else {
                self.modules[module_index]
                    .imports
                    .push(resolve::ModuleImport {
                        module: target_name,
                        alias,
                        visible: import.visible,
                        span: import.span,
                    });
            }
        }
        Ok(())
    }
}

fn is_module_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(ch) if ch.is_ascii_alphabetic() || ch == '_' => {}
        _ => return false,
    }
    chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
}

/// Lexically normalize a relative path: drop `.` components and collapse
/// `name/..` pairs without touching the filesystem (deterministic keys and
/// diagnostics even when the target does not exist).
fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    out.push("..");
                }
            }
            other => out.push(other.as_os_str()),
        }
    }
    if out.as_os_str().is_empty() {
        out.push(".");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arbitrary_sources_do_not_panic_through_front_end() {
        const BASE: &str = "\
struct Point:
    x: Int
    y: Bool

enum Mode:
    A
    B(Int)

def Point.op_add(self: ref Point, other: ref Point) -> Point:
    return Point(self.x + other.x, self.y or other.y)

def choose(m: Mode, xs: List[Int]) -> Int:
    requires len(xs) >= 0
    ensures result >= 0
    match m:
        case A:
            return 0
        case B(v):
            return v
    return 0

def main():
    p = Point(1, True)
    q = Point(2, False)
    r = p + q
    xs = [1, 2, 3]
    for i in 0..len(xs):
        invariant len(xs) >= 0
        xs[i] += 1
    print(choose(Mode.B(r.x), xs))
";
        let mut samples: Vec<String> = vec![
            String::new(),
            "\0".to_string(),
            "\"unterminated".to_string(),
            "def main(:\n\t\t\n".to_string(),
            "x = 1 .. 2".to_string(),
            "é\0\u{1f600}".to_string(),
            "    ".to_string(),
            "def f(x: Int) -> Int:\n    return x / 0\n".to_string(),
            "import missing\n".to_string(),
        ]
        .into_iter()
        .collect();

        let chars: Vec<char> = BASE.chars().collect();
        let mut step = 0usize;
        while step <= chars.len() {
            samples.push(chars[..step].iter().collect());
            step += 7;
        }
        for cut in 1..chars.len().min(200) {
            let mut mutated = chars.clone();
            mutated.remove(cut);
            if cut + 1 < mutated.len() {
                mutated.swap(cut, cut + 1);
            }
            samples.push(mutated.into_iter().collect());
        }

        let alphabet: Vec<char> =
            "def main():\n    return if else match case print x y z = + - * / % < <= > >= == != and or not True False \"abc\" 123 [] . , : # \\ \0 é"
                .chars()
                .collect();
        let mut state = 0x1234_5678_9abc_def0u64;
        for _ in 0..200 {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let len = (state >> 33) as usize % 80;
            let mut source = String::new();
            for _ in 0..len {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                source.push(alphabet[(state >> 33) as usize % alphabet.len()]);
            }
            samples.push(source);
        }

        for source in &samples {
            let _ = compile_to_hir(source, "/nonexistent/octo-fuzz.octo");
            let _ = compile_to_mir(source, "/nonexistent/octo-fuzz.octo");
        }
    }
}
