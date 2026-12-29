//! M2 structured MIR with explicit ownership operations and drops.
//!
//! The owner-lowering pass converts typed HIR into this form. Every
//! expression with runtime work is flattened into an `Assign` to a local;
//! affine temporaries are ordinary locals with explicit `Drop` statements on
//! every exit path (scope end, `return`, `break`, `continue`). Both the LLVM
//! emitter and the interpreter consume this same MIR.

use crate::diag::Span;
use crate::hir::{
    self, BinOp, Callee, EnumDef, ExternId, FunctionId, LocalId, LocalKind, StructDef, Ty,
    TypeDefs, UnaryOp,
};

#[derive(Clone)]
pub struct Program {
    /// Source paths indexed by [`Span::source`]; entry 0 is the root file.
    pub sources: Vec<String>,
    /// Canonical source-module interfaces and fingerprints captured before
    /// monomorphization (D129), carried through lowering so cache keys can use
    /// semantic module identities (D135).
    pub interfaces: Vec<crate::interface::ModuleInterface>,
    pub structs: Vec<StructDef>,
    pub enums: Vec<EnumDef>,
    pub functions: Vec<Function>,
    /// Bodyless C-ABI declaration targets; calls use `Callee::Extern`.
    pub externs: Vec<ExternFunction>,
    pub main: FunctionId,
    pub tests: Vec<TestDef>,
}

impl Program {
    pub fn defs(&self) -> TypeDefs<'_> {
        TypeDefs {
            structs: &self.structs,
            enums: &self.enums,
        }
    }

    pub fn source_for(&self, span: Span) -> &str {
        self.sources
            .get(span.source as usize)
            .map(String::as_str)
            .or_else(|| self.sources.first().map(String::as_str))
            .unwrap_or("<unknown>")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestDef {
    pub name: String,
    pub name_span: Span,
    pub function: FunctionId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternFunction {
    pub name: String,
    pub abi: String,
    pub params: Vec<Ty>,
    pub ret_ty: Ty,
    pub span: Span,
}

impl Program {
    pub fn extern_function(&self, id: ExternId) -> &ExternFunction {
        &self.externs[id as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckKind {
    Requires,
    Ensures,
    Invariant,
    Assert,
}

/// A runtime check injected by contract or assertion lowering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Check {
    pub kind: CheckKind,
    pub cond: Operand,
    pub span: Span,
    pub function: String,
    /// Normalized clause text (or assertion expression text).
    pub clause: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    /// Source module name that declared this function (D109).
    pub module: String,
    /// Stable LLVM function symbol (D109).
    pub symbol: String,
    /// `Some("C")` when this function has a C-ABI export wrapper.
    pub export_abi: Option<String>,
    pub params: Vec<LocalId>,
    pub ret_ty: Ty,
    pub locals: Vec<Local>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    pub name: String,
    pub ty: Ty,
    pub span: Span,
    pub hidden: bool,
    pub kind: LocalKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operand {
    Int(i64),
    Bool(bool),
    StrLit(String),
    Local(LocalId),
    Unit,
}

/// An owned value source. `Local` transfers ownership (clears the source's
/// drop flag); `StrLit` is a static, non-owning string value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OwnedVal {
    Local(LocalId),
    StrLit(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Init {
    Copy(Operand),
    Owned(OwnedVal),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallArg {
    Value(Operand),
    Owned(OwnedVal),
    Ref {
        local: LocalId,
        mutable: bool,
    },
    /// Call-scoped reference to a field/list-element place (D137). The target
    /// place is computed once by the caller; the interpreter models it with a
    /// temporary slot plus writeback for mutable references, while LLVM passes
    /// the computed place pointer directly.
    PlaceRef {
        place: Place,
        mutable: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    Local(LocalId),
    Field {
        base: Box<Place>,
        base_ty: Ty,
        field: usize,
    },
    Index {
        base: Box<Place>,
        base_ty: Ty,
        index: Operand,
        elem_ty: Ty,
        span: Span,
    },
    /// Vector lane place target (D117): read-modify-write one lane of the
    /// inline vector at `base`, bounds-checked at `span`.
    Lane {
        base: Box<Place>,
        base_ty: Ty,
        index: Operand,
        elem_ty: Ty,
        lanes: u32,
        span: Span,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RValue {
    Copy(Operand),
    StrLit(String),
    MoveLocal(LocalId),
    Clone {
        place: Place,
        ty: Ty,
    },
    Unary {
        op: UnaryOp,
        operand: Operand,
        span: Span,
    },
    Binary {
        op: BinOp,
        lhs: Operand,
        rhs: Operand,
        span: Span,
        ty: Ty,
    },
    Call {
        callee: Callee,
        args: Vec<CallArg>,
        ret_ty: Ty,
    },
    Print {
        arg: Operand,
    },
    Len {
        operand: Operand,
    },
    /// Enum/Option/Result discriminant test (D390).
    IsVariant {
        value: Operand,
        ty: Ty,
        variant: u32,
    },
    /// Structured data-parallel map (D115): evaluate `count` once, check its
    /// range, call `worker(i)` for each index, and return `List[Int]`.
    ParallelMap {
        worker: FunctionId,
        count: Operand,
        context: Option<Operand>,
        span: Span,
    },
    ListLit {
        elem_ty: Ty,
        elems: Vec<Init>,
    },
    TupleLit {
        ty: Ty,
        elems: Vec<Init>,
    },
    StructLit {
        struct_name: String,
        fields: Vec<Init>,
    },
    EnumLit {
        ty: Ty,
        variant: u32,
        fields: Vec<Init>,
    },
    Field {
        base: Place,
        field: usize,
        ty: Ty,
    },
    Index {
        base: Place,
        index: Operand,
        elem_ty: Ty,
        span: Span,
    },
    /// Fixed-width vector literal (D114); elements are Copy operands.
    VectorLit {
        elem_ty: Ty,
        lanes: u32,
        elems: Vec<Operand>,
    },
    VectorSplat {
        elem_ty: Ty,
        lanes: u32,
        value: Operand,
    },
    LaneExtract {
        vector: Operand,
        index: Operand,
        elem_ty: Ty,
        lanes: u32,
        span: Span,
    },
    LaneInsert {
        vector: Operand,
        index: Operand,
        value: Operand,
        elem_ty: Ty,
        lanes: u32,
        span: Span,
    },
    VectorSelect {
        mask: Operand,
        if_true: Operand,
        if_false: Operand,
        elem_ty: Ty,
        lanes: u32,
    },
    VectorAny {
        mask: Operand,
        lanes: u32,
    },
    VectorAll {
        mask: Operand,
        lanes: u32,
    },
    VectorReduceAdd {
        vector: Operand,
        lanes: u32,
        span: Span,
    },
    VectorReduceMin {
        vector: Operand,
        lanes: u32,
    },
    VectorReduceMax {
        vector: Operand,
        lanes: u32,
    },
    VectorMin {
        lhs: Operand,
        rhs: Operand,
        lanes: u32,
    },
    VectorMax {
        lhs: Operand,
        rhs: Operand,
        lanes: u32,
    },
    VectorReverse {
        vector: Operand,
        elem_ty: Ty,
        lanes: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stmt {
    Assign {
        local: LocalId,
        value: RValue,
    },
    /// Store into a field or list-element place, dropping the previous value
    /// first when the place type is affine (D038).
    AssignPlace {
        place: Place,
        ty: Ty,
        value: RValue,
    },
    /// Compute `old op rhs` from the current place value and store it back,
    /// dropping the old affine value after the new value is computed (D039).
    CompoundAssign {
        place: Place,
        ty: Ty,
        op: BinOp,
        value: RValue,
        span: Span,
    },
    /// Exchange the values at two places without dropping either value
    /// (D042). Places are evaluated once, left then right.
    Swap {
        left: Place,
        right: Place,
        ty: Ty,
    },
    /// Evaluate the tuple RHS once and extract flattened leaves into their
    /// destination locals left-to-right (D206). Wildcard leaves have no local
    /// and are dropped when affine.
    Destructure {
        value: RValue,
        ty: Ty,
        targets: Vec<hir::DestructureTarget>,
    },
    Expr(RValue),
    Drop(LocalId),
    Return {
        value: Option<Operand>,
        span: Span,
    },
    If {
        cond: Operand,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    },
    Loop {
        body: Vec<Stmt>,
    },
    ForRange {
        var: LocalId,
        start: Operand,
        end: Operand,
        body: Vec<Stmt>,
        loop_id: u32,
    },
    ForList {
        var: LocalId,
        list: LocalId,
        elem_ty: Ty,
        body: Vec<Stmt>,
        loop_id: u32,
    },
    Match {
        scrutinee: LocalId,
        ty: Ty,
        arms: Vec<Arm>,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    Check(Check),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arm {
    pub variant: u32,
    pub bindings: Vec<LocalId>,
    pub body: Vec<Stmt>,
}

pub fn function_param_kind(function: &Function, param: LocalId) -> LocalKind {
    function.locals[param as usize].kind
}

pub fn variants<'a>(defs: TypeDefs<'a>, ty: &Ty) -> Option<Vec<(String, Vec<Ty>)>> {
    defs.variants(ty)
}

#[allow(dead_code)]
fn _ty_marker(_: hir::Ty) {}
