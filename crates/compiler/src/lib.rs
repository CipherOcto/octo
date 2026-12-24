//! snake compiler library: the canonical M0 pipeline.
//!
//! ```text
//! source -> lexer -> AST -> resolve/types -> typed HIR -> LLVM IR text
//! ```
//!
//! The driver module then invokes Clang on the IR text plus the runtime
//! staticlib. Later milestones insert borrow checking, contracts, and CFG MIR
//! between typed HIR and LLVM IR.

pub mod ast;
pub mod diag;
pub mod driver;
pub mod hir;
pub mod lexer;
pub mod llvm_ir;
pub mod parser;
pub mod resolve;

use diag::Diagnostic;

/// Run the front end and checker, producing typed HIR.
pub fn compile_to_hir(source: &str) -> Result<hir::Program, Vec<Diagnostic>> {
    let tokens = match lexer::lex(source) {
        Ok(tokens) => tokens,
        Err(diag) => return Err(vec![diag]),
    };
    let ast = match parser::parse(&tokens) {
        Ok(ast) => ast,
        Err(diag) => return Err(vec![diag]),
    };
    resolve::resolve(&ast)
}

/// Lower typed HIR to LLVM IR text.
pub fn emit_ll(program: &hir::Program) -> String {
    llvm_ir::emit(program)
}

/// Convenience: source text straight to LLVM IR text.
pub fn compile_source_to_ll(source: &str) -> Result<String, Vec<Diagnostic>> {
    compile_to_hir(source).map(|hir| emit_ll(&hir))
}
