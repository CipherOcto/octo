//! Shared runtime trap descriptions for native code and the MIR interpreter.
//!
//! Both execution paths format failures with [`Trap::message`], so oracle
//! tests can compare the exact failure text, location, and kind.

use crate::diag::Span;
use crate::mir::CheckKind;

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
    LaneOutOfBounds,
    ParallelCount,
    Requires,
    Ensures,
    Invariant,
    Assert,
    ExternalCall,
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
            TrapKind::LaneOutOfBounds => "vector lane index out of bounds",
            TrapKind::ParallelCount => "parallel_map count out of range",
            TrapKind::Requires => "requires clause failed",
            TrapKind::Ensures => "ensures clause failed",
            TrapKind::Invariant => "invariant clause failed",
            TrapKind::Assert => "assertion failed",
            TrapKind::ExternalCall => {
                "external function call is unavailable in the interpreter; use native execution"
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trap {
    pub kind: TrapKind,
    pub span: Span,
    /// Clause-specific description for contract/assert failures; `None` for
    /// the fixed arithmetic/bounds traps.
    pub detail: Option<String>,
}

impl Trap {
    pub fn new(kind: TrapKind, span: Span) -> Self {
        Self {
            kind,
            span,
            detail: None,
        }
    }

    /// Construct a failed contract, loop-invariant, or assertion check.
    pub fn check(kind: CheckKind, span: Span, function: &str, clause: &str) -> Self {
        let trap_kind = match kind {
            CheckKind::Requires => TrapKind::Requires,
            CheckKind::Ensures => TrapKind::Ensures,
            CheckKind::Invariant => TrapKind::Invariant,
            CheckKind::Assert => TrapKind::Assert,
        };
        Self {
            kind: trap_kind,
            span,
            detail: Some(check_description(kind, function, clause)),
        }
    }

    pub fn description(&self) -> &str {
        self.detail
            .as_deref()
            .unwrap_or_else(|| self.kind.description())
    }

    /// Source-located runtime error line without a trailing newline:
    /// `<source>:<line>:<col>: runtime error: <description>`.
    pub fn message(&self, source_name: &str) -> String {
        format!(
            "{}:{}:{}: runtime error: {}",
            source_name,
            self.span.line,
            self.span.col,
            self.description()
        )
    }
}

/// Clause-specific failure description shared by native checks and the
/// interpreter.
pub fn check_description(kind: CheckKind, function: &str, clause: &str) -> String {
    match kind {
        CheckKind::Requires => {
            format!("requires clause `{clause}` failed in function `{function}`")
        }
        CheckKind::Ensures => {
            format!("ensures clause `{clause}` failed in function `{function}`")
        }
        CheckKind::Invariant => {
            format!("invariant clause `{clause}` failed in function `{function}`")
        }
        CheckKind::Assert => {
            if clause.is_empty() {
                "assertion failed".to_string()
            } else {
                format!("assertion `{clause}` failed")
            }
        }
    }
}

/// Full source-located message for a lowered check, used by LLVM emission.
pub fn check_message(
    source_name: &str,
    span: Span,
    kind: CheckKind,
    function: &str,
    clause: &str,
) -> String {
    format!(
        "{}:{}:{}: runtime error: {}",
        source_name,
        span.line,
        span.col,
        check_description(kind, function, clause)
    )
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trap_and_check_messages_share_source_location_contract() {
        let source = "tests/run/trap_provenance/input.octo";
        let span = Span::new(4, 12);
        let trap = Trap::new(TrapKind::OverflowAdd, span);
        assert_eq!(
            trap.message(source),
            "tests/run/trap_provenance/input.octo:4:12: runtime error: integer overflow in `+`"
        );
        assert_eq!(
            trap_message(source, span, TrapKind::OverflowAdd),
            trap.message(source)
        );

        let check = Trap::check(CheckKind::Assert, Span::new(7, 5), "f", "x > 0");
        assert_eq!(
            check.message(source),
            "tests/run/trap_provenance/input.octo:7:5: runtime error: assertion `x > 0` failed"
        );
        assert_eq!(
            check_message(source, Span::new(7, 5), CheckKind::Assert, "f", "x > 0"),
            check.message(source)
        );

        let requires = Trap::check(CheckKind::Requires, Span::new(2, 5), "f", "x >= 0");
        assert_eq!(
            requires.description(),
            "requires clause `x >= 0` failed in function `f`"
        );
        assert!(requires.message(source).starts_with(
            "tests/run/trap_provenance/input.octo:2:5: runtime error: requires clause"
        ));
    }
}
