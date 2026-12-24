//! M1 typed HIR: the resolved, checked form consumed by LLVM emission and
//! the trace interpreter.
//!
//! Every expression carries its static type and source span. Locals and
//! functions are addressed by numeric IDs, so later stages never re-resolve
//! names. Short-circuit `and`/`or` are represented explicitly and must be
//! evaluated lazily by both backends.

use crate::diag::Span;

pub type LocalId = u32;
pub type FunctionId = u32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Source path used in runtime trap messages (exactly as passed to the
    /// compiler).
    pub source_name: String,
    pub functions: Vec<Function>,
    pub main: FunctionId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    /// Local IDs of parameters, in declaration order.
    pub params: Vec<LocalId>,
    pub ret_ty: Ty,
    /// All locals in this function, indexed by [`LocalId`] (including
    /// parameters and loop variables).
    pub locals: Vec<Local>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    pub name: String,
    pub ty: Ty,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ty {
    Int,
    Bool,
    Str,
    None,
}

impl Ty {
    pub const fn name(self) -> &'static str {
        match self {
            Ty::Int => "Int",
            Ty::Bool => "Bool",
            Ty::Str => "Str",
            Ty::None => "None",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stmt {
    Assign {
        local: LocalId,
        expr: Expr,
    },
    /// Expression statement (a call whose result is discarded).
    Expr(Expr),
    Return {
        value: Option<Expr>,
        span: Span,
    },
    If {
        cond: Expr,
        then_body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    For {
        /// Visible loop variable; assigned the iteration index each round.
        var: LocalId,
        start: Expr,
        end: Expr,
        body: Vec<Stmt>,
        /// Unique per function; identifies the hidden iteration counter used
        /// by codegen so mutating `var` in the body cannot affect iteration.
        loop_id: u32,
    },
    Break(Span),
    Continue(Span),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Ty,
    /// For binary/unary expressions this is the operator's span (used by
    /// runtime traps); for literals/names/calls it is the token span.
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprKind {
    Int(i64),
    Bool(bool),
    Str(String),
    Local(LocalId),
    Unary {
        op: UnaryOp,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Call {
        callee: Callee,
        args: Vec<Expr>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

impl BinOp {
    pub const fn symbol(self) -> &'static str {
        match self {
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Callee {
    Print,
    Function(FunctionId),
}
