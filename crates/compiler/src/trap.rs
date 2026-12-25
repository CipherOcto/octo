//! Shared runtime trap descriptions for native code and the HIR interpreter.
//!
//! Both execution paths format failures with [`Trap::message`], so oracle
//! tests can compare the exact failure text, location, and kind.

use crate::diag::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrapKind {
    OverflowAdd,
    OverflowSub,
    OverflowMul,
    OverflowNeg,
    DivByZero,
    RemByZero,
    OverflowDiv,
    OverflowRem,
    IndexOutOfBounds,
}

impl TrapKind {
    pub const fn description(self) -> &'static str {
        match self {
            TrapKind::OverflowAdd => "integer overflow in `+`",
            TrapKind::OverflowSub => "integer overflow in `-`",
            TrapKind::OverflowMul => "integer overflow in `*`",
            TrapKind::OverflowNeg => "integer overflow in unary `-`",
            TrapKind::DivByZero => "division by zero",
            TrapKind::RemByZero => "remainder by zero",
            TrapKind::OverflowDiv => "integer overflow in `/`",
            TrapKind::OverflowRem => "integer overflow in `%`",
            TrapKind::IndexOutOfBounds => "list index out of bounds",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trap {
    pub kind: TrapKind,
    pub span: Span,
}

impl Trap {
    pub fn new(kind: TrapKind, span: Span) -> Self {
        Self { kind, span }
    }

    /// Source-located runtime error line without a trailing newline:
    /// `<source>:<line>:<col>: runtime error: <description>`.
    pub fn message(&self, source_name: &str) -> String {
        trap_message(source_name, self.span, self.kind)
    }
}

pub fn trap_message(source_name: &str, span: Span, kind: TrapKind) -> String {
    format!(
        "{}:{}:{}: runtime error: {}",
        source_name,
        span.line,
        span.col,
        kind.description()
    )
}
