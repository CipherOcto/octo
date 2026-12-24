//! M0 typed HIR: the resolved, checked form consumed by LLVM emission.
//!
//! M0 has no locals, control flow, or user types. Every expression has a
//! statically known type recorded in the HIR; the only named call targets are
//! the `print` builtin and parameterless user functions.

use crate::diag::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub functions: Vec<Function>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stmt {
    Expr(Expr),
    Return,
}

/// M0 value types. Kept small and explicit so codegen never re-infers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    Int,
    Str,
    None,
}

impl Ty {
    pub const fn name(self) -> &'static str {
        match self {
            Ty::Int => "Int",
            Ty::Str => "Str",
            Ty::None => "None",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Ty,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprKind {
    Int(i64),
    Str(String),
    Call(Call),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub callee: Callee,
    pub args: Vec<Expr>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Callee {
    Print,
    Function(String),
}
