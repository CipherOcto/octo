//! snake compiler library: the canonical M2 pipeline.
//!
//! ```text
//! source -> lexer -> AST -> resolve/types -> typed HIR -> borrow check
//!        -> owner lowering -> MIR -> LLVM IR text
//!                                  \-> trace interpreter
//! ```
//!
//! The driver module then invokes Clang on the IR text plus the runtime
//! staticlib. Later milestones insert contracts and CFG MIR after this
//! ownership-lowered MIR.

pub mod ast;
pub mod borrow;
pub mod diag;
pub mod driver;
pub mod hir;
pub mod interp;
pub mod lexer;
pub mod llvm_ir;
pub mod lower;
pub mod mir;
pub mod parser;
pub mod resolve;
pub mod trap;

use diag::Diagnostic;

/// Run the front end, resolver, and type checker, producing typed HIR.
/// `source_name` is used in runtime trap messages (normally the CLI path).
pub fn compile_to_hir(source: &str, source_name: &str) -> Result<hir::Program, Vec<Diagnostic>> {
    let tokens = match lexer::lex(source) {
        Ok(tokens) => tokens,
        Err(diag) => return Err(vec![diag]),
    };
    let ast = match parser::parse(&tokens) {
        Ok(ast) => ast,
        Err(diag) => return Err(vec![diag]),
    };
    resolve::resolve(&ast, source_name)
}

/// Run type checking, borrow checking, and ownership lowering, producing MIR.
pub fn compile_to_mir(source: &str, source_name: &str) -> Result<mir::Program, Vec<Diagnostic>> {
    let hir = compile_to_hir(source, source_name)?;
    borrow::check(&hir)?;
    Ok(lower::lower(&hir))
}

/// Lower MIR to LLVM IR text.
pub fn emit_ll(program: &mir::Program) -> String {
    llvm_ir::emit(program)
}

/// Convenience: source text straight to LLVM IR text.
pub fn compile_source_to_ll(source: &str, source_name: &str) -> Result<String, Vec<Diagnostic>> {
    compile_to_mir(source, source_name).map(|mir| emit_ll(&mir))
}
