//! snake compiler library: the canonical M3 pipeline.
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
pub mod borrow;
pub mod diag;
pub mod driver;
pub mod formatter;
pub mod hir;
pub mod interp;
pub mod lexer;
pub mod llvm_ir;
mod llvm_version;
pub mod lower;
pub mod mir;
pub mod parser;
pub mod prove;
pub mod resolve;
pub mod rust_crate;
pub mod trap;

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use diag::{Code, Diagnostic};

/// Compiler-embedded minimal prelude, written in snake and loaded by
/// `import prelude`.
pub const PRELUDE_SOURCE: &str = "\
def min(a: Int, b: Int) -> Int:
    if a < b:
        return a
    else:
        return b

def max(a: Int, b: Int) -> Int:
    if a > b:
        return a
    else:
        return b

def abs(x: Int) -> Int:
    if x < 0:
        return -x
    else:
        return x
";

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
    let (ast, sources) = load_ast(source, source_name)?;
    resolve::resolve(&ast, &sources).map_err(|diagnostics| CompileError {
        sources,
        diagnostics,
    })
}

/// Run type checking, borrow checking, and ownership lowering, producing MIR.
pub fn compile_to_mir(source: &str, source_name: &str) -> Result<mir::Program, CompileError> {
    let hir = compile_to_hir(source, source_name)?;
    if let Err(diagnostics) = borrow::check(&hir) {
        return Err(CompileError {
            sources: hir.sources.clone(),
            diagnostics,
        });
    }
    Ok(lower::lower(&hir))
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
    let hir = compile_to_hir(source, source_name)?;
    if let Err(diagnostics) = borrow::check(&hir) {
        return Err(CompileError {
            sources: hir.sources.clone(),
            diagnostics,
        });
    }
    let mut program = lower::lower(&hir);
    let removed = match mode {
        StripChecksMode::Proved => prove::strip_proved_checks(&hir, &mut program),
        StripChecksMode::All => strip_all_checks(&mut program),
    };
    Ok((program, removed))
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

/// Lower MIR to LLVM IR text for a static library: no `@main`, all
/// snake-internal functions/helpers `internal`, only `export "C"` wrappers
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
    compile_to_mir(source, source_name).map(|mir| emit_ll(&mir))
}

fn lex_parse(source: &str, source_id: u32) -> Result<ast::Program, Diagnostic> {
    let tokens = lexer::lex_with_source(source, source_id)?;
    parser::parse(&tokens)
}

fn load_ast(source: &str, source_name: &str) -> Result<(ast::Program, Vec<String>), CompileError> {
    let mut loader = Loader {
        sources: vec![source_name.to_string()],
        combined: ast::Program {
            imports: Vec::new(),
            externs: Vec::new(),
            structs: Vec::new(),
            enums: Vec::new(),
            functions: Vec::new(),
            tests: Vec::new(),
        },
        active: vec![normalize_path(Path::new(source_name))],
        loaded: HashMap::new(),
        prelude_loaded: false,
    };

    let root = lex_parse(source, 0).map_err(|diagnostic| CompileError {
        sources: loader.sources.clone(),
        diagnostics: vec![diagnostic],
    })?;
    loader
        .extend_ast(&root)
        .and_then(|()| loader.process_imports(&root.imports, 0))
        .map_err(|diagnostics| CompileError {
            sources: loader.sources.clone(),
            diagnostics,
        })?;
    loader
        .loaded
        .insert(normalize_path(Path::new(source_name)), ());
    loader.active.pop();
    Ok((loader.combined, loader.sources))
}

struct Loader {
    sources: Vec<String>,
    combined: ast::Program,
    active: Vec<PathBuf>,
    loaded: HashMap<PathBuf, ()>,
    prelude_loaded: bool,
}

impl Loader {
    fn extend_ast(&mut self, program: &ast::Program) -> Result<(), Vec<Diagnostic>> {
        self.combined
            .externs
            .extend(program.externs.iter().cloned());
        self.combined
            .structs
            .extend(program.structs.iter().cloned());
        self.combined.enums.extend(program.enums.iter().cloned());
        self.combined
            .functions
            .extend(program.functions.iter().cloned());
        self.combined.tests.extend(program.tests.iter().cloned());
        Ok(())
    }

    fn process_imports(
        &mut self,
        imports: &[ast::ImportDecl],
        importer_source: u32,
    ) -> Result<(), Vec<Diagnostic>> {
        for import in imports {
            match &import.target {
                ast::ImportTarget::Prelude => {
                    if self.prelude_loaded {
                        continue;
                    }
                    self.prelude_loaded = true;
                    let source_id = self.sources.len() as u32;
                    self.sources.push(PRELUDE_NAME.to_string());
                    let program = lex_parse(PRELUDE_SOURCE, source_id)
                        .map_err(|diagnostic| Vec::from([diagnostic]))?;
                    self.extend_ast(&program)?;
                    self.process_imports(&program.imports, source_id)?;
                }
                ast::ImportTarget::File(target) => {
                    if target.trim().is_empty() {
                        return Err(vec![
                            Diagnostic::new(
                                Code::Import,
                                import.span,
                                "import path cannot be empty",
                            )
                            .with_hint("write `import \"relative/path.snake\"`"),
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
                        .get(importer_source as usize)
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
                    if self.loaded.contains_key(&normalized) {
                        continue;
                    }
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
                    self.extend_ast(&program)?;
                    self.process_imports(&program.imports, source_id)?;
                    self.active.pop();
                    self.loaded.insert(normalized, ());
                }
            }
        }
        Ok(())
    }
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
            let _ = compile_to_hir(source, "/nonexistent/snake-fuzz.snake");
            let _ = compile_to_mir(source, "/nonexistent/snake-fuzz.snake");
        }
    }
}
