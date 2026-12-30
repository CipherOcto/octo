//! M2 typed HIR: the resolved, checked form before borrow checking and
//! ownership lowering.
//!
//! Every expression carries its static type and source span. Locals and
//! functions are addressed by numeric IDs. Blocks carry their declared local
//! IDs so the borrow checker and drop lowerer know scope-exit drops without
//! re-resolving names.

use std::collections::HashMap;

use crate::diag::Span;

pub type LocalId = u32;
pub type FunctionId = u32;
pub type ExternId = u32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Source paths indexed by [`Span::source`]; entry 0 is the root file.
    pub sources: Vec<String>,
    /// Canonical source-module interfaces and fingerprints captured before
    /// monomorphization (D129). Synthetic monomorphized declarations are not
    /// part of these source interfaces.
    pub interfaces: Vec<crate::interface::ModuleInterface>,
    pub structs: Vec<StructDef>,
    pub enums: Vec<EnumDef>,
    /// Source trait declarations before monomorphization (D391).
    pub traits: Vec<TraitDef>,
    /// Source impl blocks before monomorphization (D391).
    pub impls: Vec<ImplDef>,
    /// Resolved pure compile-time constants in deterministic declaration order
    /// (D113). Expressions referencing a constant are substituted with its
    /// literal value during resolution.
    pub constants: Vec<ConstDef>,
    pub functions: Vec<Function>,
    /// Bodyless C-ABI declarations from `extern "C":` blocks.
    pub externs: Vec<ExternFunction>,
    pub main: FunctionId,
    /// Test blocks in deterministic order; each names a synthetic function
    /// appended to `functions`.
    pub tests: Vec<TestDef>,
}

impl Program {
    pub fn source_for(&self, span: Span) -> &str {
        self.sources
            .get(span.source as usize)
            .map(String::as_str)
            .or_else(|| self.sources.first().map(String::as_str))
            .unwrap_or("<unknown>")
    }
}

/// A resolved compile-time constant value (D113). Constants are restricted to
/// scalar `Int`, `Bool`, and `Str` values and are inlined at use sites.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConstValue {
    Int(i64),
    Bool(bool),
    Str(String),
}

impl ConstValue {
    pub fn ty(&self) -> Ty {
        match self {
            ConstValue::Int(_) => Ty::Int,
            ConstValue::Bool(_) => Ty::Bool,
            ConstValue::Str(_) => Ty::Str,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstDef {
    pub name: String,
    pub module: String,
    pub visible: bool,
    pub ty: Ty,
    pub value: ConstValue,
    pub span: Span,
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
    /// ABI name from the block (`C` is the only supported value).
    pub abi: String,
    pub module: String,
    pub params: Vec<Ty>,
    pub ret_ty: Ty,
    /// Declaration name span, used for interpreter diagnostics.
    pub span: Span,
}

/// A resolved contract or loop-invariant clause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clause {
    /// Span of the clause keyword (`requires`, `ensures`, `invariant`).
    pub span: Span,
    /// Normalized source-like text used in runtime contract failures.
    pub text: String,
    pub expr: Expr,
}

/// Resolved trait method signature (D391). Receiver and parameter types may
/// mention `Ty::Param("Self")` for the implementing type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraitMethodSig {
    pub name: String,
    pub type_params: Vec<String>,
    pub type_param_bounds: Vec<Vec<String>>,
    pub params: Vec<(String, LocalKind, Ty)>,
    pub ret_ty: Ty,
    pub span: Span,
}

/// Resolved trait declaration before monomorphization (D391).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraitDef {
    pub name: String,
    pub module: String,
    pub visible: bool,
    pub methods: Vec<TraitMethodSig>,
    pub span: Span,
}

/// Resolved impl block before monomorphization (D391).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImplDef {
    pub trait_name: String,
    pub type_name: String,
    pub type_params: Vec<String>,
    pub type_param_bounds: Vec<Vec<String>>,
    pub module: String,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructDef {
    pub name: String,
    /// Declaring module (D129 interface grouping).
    pub module: String,
    /// Declared with `pub` (D129 interface visibility).
    pub visible: bool,
    /// Ordered generic type parameter names (D126); non-empty only on
    /// resolver-stage templates before monomorphization.
    pub type_params: Vec<String>,
    /// Trait bounds per type parameter, aligned with `type_params` (D391).
    pub type_param_bounds: Vec<Vec<String>>,
    pub fields: Vec<FieldDef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDef {
    pub name: String,
    pub ty: Ty,
    pub span: Span,
    /// Declared with `pub` (D133 field visibility).
    pub visible: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumDef {
    pub name: String,
    /// Declaring module (D129 interface grouping).
    pub module: String,
    /// Declared with `pub` (D129 interface visibility).
    pub visible: bool,
    /// Ordered generic type parameter names (D126); non-empty only on
    /// resolver-stage templates before monomorphization.
    pub type_params: Vec<String>,
    /// Trait bounds per type parameter, aligned with `type_params` (D391).
    pub type_param_bounds: Vec<Vec<String>>,
    pub variants: Vec<VariantDef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantDef {
    pub name: String,
    pub fields: Vec<Ty>,
    pub span: Span,
}

#[derive(Clone, Copy)]
pub struct TypeDefs<'a> {
    pub structs: &'a [StructDef],
    pub enums: &'a [EnumDef],
}

impl Program {
    pub fn defs(&self) -> TypeDefs<'_> {
        TypeDefs {
            structs: &self.structs,
            enums: &self.enums,
        }
    }
}

impl<'a> TypeDefs<'a> {
    pub fn struct_def(&self, name: &str) -> Option<&'a StructDef> {
        self.structs.iter().find(|s| s.name == name)
    }

    pub fn enum_def(&self, name: &str) -> Option<&'a EnumDef> {
        self.enums.iter().find(|e| e.name == name)
    }

    /// True when values of `ty` copy on assignment instead of moving.
    pub fn is_copy(&self, ty: &Ty) -> bool {
        match ty {
            Ty::Int | Ty::Bool | Ty::None | Ty::Vector(_, _) => true,
            Ty::Str | Ty::List(_) => false,
            Ty::Option(inner) => self.is_copy(inner),
            Ty::Result(ok, err) => self.is_copy(ok) && self.is_copy(err),
            Ty::Tuple(elems) => elems.iter().all(|elem| self.is_copy(elem)),
            // A bare type parameter may be affine at instantiation; template
            // structural checks treat it conservatively as non-copy.
            Ty::Param(_) => false,
            Ty::Struct(name) => self
                .struct_def(name)
                .map(|def| def.fields.iter().all(|f| self.is_copy(&f.ty)))
                .unwrap_or(false),
            Ty::Enum(name) => self
                .enum_def(name)
                .map(|def| {
                    def.variants
                        .iter()
                        .all(|v| v.fields.iter().all(|t| self.is_copy(t)))
                })
                .unwrap_or(false),
            Ty::Generic(name, args) => {
                if let Some(def) = self.struct_def(name)
                    && def.type_params.len() == args.len()
                {
                    let subst: HashMap<String, Ty> = def
                        .type_params
                        .iter()
                        .cloned()
                        .zip(args.iter().cloned())
                        .collect();
                    return def
                        .fields
                        .iter()
                        .all(|f| self.is_copy(&f.ty.substitute(&subst)));
                }
                if let Some(def) = self.enum_def(name)
                    && def.type_params.len() == args.len()
                {
                    let subst: HashMap<String, Ty> = def
                        .type_params
                        .iter()
                        .cloned()
                        .zip(args.iter().cloned())
                        .collect();
                    return def
                        .variants
                        .iter()
                        .all(|v| v.fields.iter().all(|t| self.is_copy(&t.substitute(&subst))));
                }
                false
            }
        }
    }

    /// Variant names and field types for enum-like types.
    pub fn variants(&self, ty: &Ty) -> Option<Vec<(String, Vec<Ty>)>> {
        match ty {
            Ty::Option(inner) => Some(vec![
                ("Some".to_string(), vec![(**inner).clone()]),
                ("None".to_string(), Vec::new()),
            ]),
            Ty::Result(ok, err) => Some(vec![
                ("Ok".to_string(), vec![(**ok).clone()]),
                ("Err".to_string(), vec![(**err).clone()]),
            ]),
            Ty::Enum(name) => self.enum_def(name).map(|def| {
                def.variants
                    .iter()
                    .map(|v| (v.name.clone(), v.fields.clone()))
                    .collect()
            }),
            Ty::Generic(name, args) => self.enum_def(name).and_then(|def| {
                if def.type_params.len() != args.len() {
                    return None;
                }
                let subst: HashMap<String, Ty> = def
                    .type_params
                    .iter()
                    .cloned()
                    .zip(args.iter().cloned())
                    .collect();
                Some(
                    def.variants
                        .iter()
                        .map(|v| {
                            (
                                v.name.clone(),
                                v.fields.iter().map(|ty| ty.substitute(&subst)).collect(),
                            )
                        })
                        .collect(),
                )
            }),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    /// Source module name that declared this function (D109).
    pub module: String,
    /// Declared with `pub` (D129 interface visibility).
    pub visible: bool,
    /// Stable LLVM function symbol: entry-module functions keep
    /// `octo_fn_<name>`; other modules use a length-prefixed module name.
    pub symbol: String,
    /// Ordered generic type parameter names (D111). Non-empty only on
    /// resolver-stage templates; monomorphization emits concrete functions
    /// with this list empty.
    pub type_params: Vec<String>,
    /// Trait bounds per type parameter, aligned with `type_params` (D391).
    pub type_param_bounds: Vec<Vec<String>>,
    /// `Some("C")` when declared `export "C" def ...`.
    pub export_abi: Option<String>,
    /// Local IDs of parameters, in declaration order.
    pub params: Vec<LocalId>,
    pub ret_ty: Ty,
    /// Hidden local holding the return value for `ensures` when the return
    /// type is Int or Bool; also used by the proof-lite analyzer.
    pub result_local: Option<LocalId>,
    pub requires: Vec<Clause>,
    pub ensures: Vec<Clause>,
    /// All locals in this function, indexed by [`LocalId`] (including
    /// parameters and loop variables).
    pub locals: Vec<Local>,
    pub body: Vec<Stmt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalKind {
    Local,
    ParamValue,
    ParamRef { mutable: bool },
}

impl LocalKind {
    pub fn is_ref(self) -> bool {
        matches!(self, LocalKind::ParamRef { .. })
    }

    pub fn is_mut_ref(self) -> bool {
        matches!(self, LocalKind::ParamRef { mutable: true })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Local {
    pub name: String,
    pub ty: Ty,
    pub span: Span,
    /// Hidden compiler/pattern local (`_` pattern binding); excluded from
    /// trace output.
    pub hidden: bool,
    pub kind: LocalKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Int,
    Bool,
    Str,
    None,
    List(Box<Ty>),
    Option(Box<Ty>),
    Result(Box<Ty>, Box<Ty>),
    /// Fixed-width SIMD vector `Vector[elem, lanes]` (D114).
    Vector(Box<Ty>, u32),
    /// Structural tuple type with left-to-right element order (D204).
    Tuple(Vec<Ty>),
    Struct(String),
    Enum(String),
    /// A user generic type application (`Box[Int]`, D126), valid only in
    /// resolver-stage templates and concrete HIR before monomorphization;
    /// monomorphization replaces it with a concrete `Struct`/`Enum` instance.
    Generic(String, Vec<Ty>),
    /// Generic type parameter placeholder, valid only in resolver-stage
    /// function templates before monomorphization (D111).
    Param(String),
}

impl Ty {
    /// True when this type contains a resolver-stage generic parameter.
    pub fn contains_param(&self) -> bool {
        match self {
            Ty::Param(_) => true,
            Ty::List(inner) | Ty::Option(inner) | Ty::Vector(inner, _) => inner.contains_param(),
            Ty::Result(ok, err) => ok.contains_param() || err.contains_param(),
            Ty::Tuple(elems) => elems.iter().any(Ty::contains_param),
            Ty::Generic(_, args) => args.iter().any(Ty::contains_param),
            Ty::Int | Ty::Bool | Ty::Str | Ty::None | Ty::Struct(_) | Ty::Enum(_) => false,
        }
    }

    /// Substitute generic type parameters using `subst` (D111).
    pub fn substitute(&self, subst: &HashMap<String, Ty>) -> Ty {
        match self {
            Ty::Param(name) => subst.get(name).cloned().unwrap_or_else(|| self.clone()),
            Ty::List(inner) => Ty::List(Box::new(inner.substitute(subst))),
            Ty::Option(inner) => Ty::Option(Box::new(inner.substitute(subst))),
            Ty::Result(ok, err) => Ty::Result(
                Box::new(ok.substitute(subst)),
                Box::new(err.substitute(subst)),
            ),
            Ty::Vector(inner, lanes) => Ty::Vector(Box::new(inner.substitute(subst)), *lanes),
            Ty::Tuple(elems) => {
                Ty::Tuple(elems.iter().map(|elem| elem.substitute(subst)).collect())
            }
            Ty::Generic(name, args) => Ty::Generic(
                name.clone(),
                args.iter().map(|arg| arg.substitute(subst)).collect(),
            ),
            Ty::Int | Ty::Bool | Ty::Str | Ty::None | Ty::Struct(_) | Ty::Enum(_) => self.clone(),
        }
    }

    /// Stable injective type-key encoding used in monomorphized symbols
    /// (D111). User type names are length-prefixed so concatenation stays
    /// unambiguous.
    pub fn mangle_key(&self) -> String {
        match self {
            Ty::Int => "I".to_string(),
            Ty::Bool => "B".to_string(),
            Ty::Str => "S".to_string(),
            Ty::None => "N".to_string(),
            Ty::List(inner) => format!("L{}", inner.mangle_key()),
            Ty::Option(inner) => format!("O{}", inner.mangle_key()),
            Ty::Result(ok, err) => {
                format!("R{}_{}", ok.mangle_key(), err.mangle_key())
            }
            Ty::Vector(inner, lanes) => format!("V{}_{}", lanes, inner.mangle_key()),
            Ty::Tuple(elems) => format!(
                "T{}_{}",
                elems.len(),
                elems
                    .iter()
                    .map(Ty::mangle_key)
                    .collect::<Vec<_>>()
                    .join("$")
            ),
            Ty::Struct(name) => format!("S{}_{name}", name.len()),
            Ty::Enum(name) => format!("E{}_{name}", name.len()),
            Ty::Generic(name, args) => format!(
                "G{}_{}${}",
                name.len(),
                name,
                args.iter()
                    .map(Ty::mangle_key)
                    .collect::<Vec<_>>()
                    .join("$")
            ),
            Ty::Param(name) => format!("P{}_{name}", name.len()),
        }
    }

    pub fn display(&self) -> String {
        match self {
            Ty::Int => "Int".to_string(),
            Ty::Bool => "Bool".to_string(),
            Ty::Str => "Str".to_string(),
            Ty::None => "None".to_string(),
            Ty::List(inner) => format!("List[{}]", inner.display()),
            Ty::Option(inner) => format!("Option[{}]", inner.display()),
            Ty::Result(ok, err) => format!("Result[{}, {}]", ok.display(), err.display()),
            Ty::Vector(inner, lanes) => format!("Vector[{}, {}]", inner.display(), lanes),
            Ty::Tuple(elems) => format!(
                "({})",
                elems.iter().map(Ty::display).collect::<Vec<_>>().join(", ")
            ),
            Ty::Generic(name, args) => format!(
                "{}[{}]",
                name,
                args.iter().map(Ty::display).collect::<Vec<_>>().join(", ")
            ),
            Ty::Struct(name) | Ty::Enum(name) | Ty::Param(name) => name.clone(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompoundPlaceShape {
    /// Target-owned in-place `op_i*` method: args `[target, value]`, `None`.
    ForwardInPlace,
    /// Target-owned binary `op_*` fallback: args `[target, value]`, result
    /// stored back into the place.
    ForwardBinary,
    /// RHS reverse in-place `op_ir*` method: args `[value, target]`, `None`.
    ReverseInPlace,
    /// RHS reverse binary `op_r*` fallback: args `[value, target]`, result
    /// stored back into the place.
    ReverseBinary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stmt {
    /// A lexical block with the locals declared directly in it. Dropped in
    /// reverse declaration order at normal scope exit (and before return,
    /// break, or continue through enclosing blocks).
    Block {
        locals: Vec<LocalId>,
        body: Vec<Stmt>,
    },
    Assign {
        local: LocalId,
        expr: Expr,
        span: Span,
    },
    /// Assignment into a field or list-element place chain rooted at a local
    /// or reference parameter (D038).
    AssignPlace {
        target: Expr,
        value: Expr,
        span: Span,
    },
    /// Compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`) to a place chain or
    /// local; `span` is the operator span used for arithmetic traps (D039).
    CompoundAssign {
        target: Expr,
        op: BinOp,
        value: Expr,
        span: Span,
    },
    /// Overloaded compound assignment to a field/list-element place target
    /// (D137). The RHS expression is evaluated before target index
    /// expressions; the target place is computed once and mutated/called in
    /// place through the resolved operator method.
    OperatorCompoundPlace {
        target: Expr,
        op: BinOp,
        value: Expr,
        method: FunctionId,
        type_args: Vec<Ty>,
        shape: CompoundPlaceShape,
        span: Span,
    },
    /// Swap two places in place (`a, b = b, a`, D042). Both exchange values
    /// without drops and without changing move state.
    Swap {
        first: Expr,
        second: Expr,
        span: Span,
    },
    /// Multi-target parallel assignment (`a, b, ph = b, ph, a`, D043).
    /// Lowered to hidden temporaries plus ordinary assignment statements.
    ParallelAssign {
        targets: Vec<Expr>,
        values: Vec<Expr>,
        span: Span,
    },
    /// Parenthesized tuple destructuring statement (D206). Evaluates `value`
    /// once and binds its elements into the listed locals left-to-right;
    /// wildcard leaves have no local and are dropped when affine.
    Destructure {
        value: Expr,
        targets: Vec<DestructureTarget>,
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
        invariants: Vec<Clause>,
        body: Vec<Stmt>,
    },
    For {
        /// Visible loop variable; assigned the iteration index each round.
        var: LocalId,
        start: Expr,
        end: Expr,
        invariants: Vec<Clause>,
        body: Vec<Stmt>,
        /// Unique per function; identifies the hidden iteration counter used
        /// by codegen so mutating `var` in the body cannot affect iteration.
        loop_id: u32,
    },
    ForList {
        var: LocalId,
        iterable: Expr,
        invariants: Vec<Clause>,
        body: Vec<Stmt>,
        loop_id: u32,
    },
    Match {
        scrutinee: Expr,
        arms: Vec<MatchArm>,
        span: Span,
    },
    Break(Span),
    Continue(Span),
    Assert {
        cond: Expr,
        text: String,
        span: Span,
    },
}

/// One flattened leaf of a tuple destructuring pattern (D206): the tuple
/// field index path from the root and the local bound to that leaf, or
/// `None` for a wildcard `_` that still needs affine drop handling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DestructureTarget {
    pub path: Vec<usize>,
    pub local: Option<LocalId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchArm {
    /// Variant index in the scrutinee enum.
    pub variant: u32,
    /// Binding locals for the variant's fields, in order.
    pub bindings: Vec<LocalId>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub ty: Ty,
    /// For binary/unary expressions this is the operator's span (used by
    /// runtime traps); for indexing it is the `[` span.
    pub span: Span,
}

impl Expr {
    /// Return the root local expression of a place chain (field/index bases).
    pub fn place_root(&self) -> Option<&Expr> {
        match &self.kind {
            ExprKind::Local(_) => Some(self),
            ExprKind::Field { base, .. } | ExprKind::Index { base, .. } => base.place_root(),
            _ => None,
        }
    }

    pub fn place_root_local(&self) -> Option<LocalId> {
        match self.place_root().map(|root| &root.kind) {
            Some(ExprKind::Local(id)) => Some(*id),
            _ => None,
        }
    }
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
        /// Explicit call-site type arguments in declaration order; empty for
        /// inferred calls. Consumed by monomorphization, empty afterwards.
        type_args: Vec<Ty>,
        args: Vec<Expr>,
    },
    /// Reverse operator call `lhs op rhs` desugared to
    /// `rhs.op_r*(lhs)` (D045). Source evaluation order is `operand` (the
    /// left operand) first, then `receiver` (the right operand); the MIR call
    /// receives `[receiver, operand]` in method parameter order.
    ReverseCall {
        callee: FunctionId,
        /// Explicit call-site type arguments in declaration order; empty for
        /// inferred calls. Consumed by monomorphization, empty afterwards.
        type_args: Vec<Ty>,
        receiver: Box<Expr>,
        operand: Box<Expr>,
    },
    /// Short-circuit reverse boolean operator call `operand op receiver`
    /// for `op_rand`/`op_ror` on a user right operand with a `Bool` left
    /// operand (D084/D087, including `ref`/`mut ref Bool` left parameters
    /// passed from a variable). The left operand value is evaluated once;
    /// the receiver and call are skipped when that value decides the result,
    /// otherwise the method receives `[receiver, left]` like `ReverseCall`
    /// (by value or by reference according to the operand parameter mode).
    ShortCircuitReverseCall {
        callee: FunctionId,
        /// Explicit call-site type arguments in declaration order; empty for
        /// inferred calls. Consumed by monomorphization, empty afterwards.
        type_args: Vec<Ty>,
        receiver: Box<Expr>,
        operand: Box<Expr>,
        op: BinOp,
    },
    /// Short-circuit forward boolean operator call `receiver op operand`
    /// for `op_and`/`op_or` on a user left operand with a `Bool` right
    /// operand (D138). The left receiver evaluates first (once), then the
    /// right Bool operand (once); when that Bool decides the result (`False`
    /// for `and`, `True` for `or`) the method call is skipped and the deciding
    /// Bool returned, otherwise the method receives `[receiver, operand]`
    /// (copy temp for value parameters or call-scoped reference for
    /// `ref`/`mut ref` parameters).
    ShortCircuitForwardCall {
        callee: FunctionId,
        /// Explicit call-site type arguments in declaration order; empty for
        /// inferred calls. Consumed by monomorphization, empty afterwards.
        type_args: Vec<Ty>,
        receiver: Box<Expr>,
        operand: Box<Expr>,
        op: BinOp,
    },
    Clone {
        expr: Box<Expr>,
    },
    Field {
        base: Box<Expr>,
        field: usize,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
    },
    /// Enum/Option/Result discriminant test (D390): true when `value`'s
    /// runtime variant equals `variant`. Reads the value without moving it.
    IsVariant {
        value: Box<Expr>,
        variant: u32,
    },
    ListLit(Vec<Expr>),
    TupleLit(Vec<Expr>),
    StructLit {
        struct_name: String,
        fields: Vec<Expr>,
    },
    EnumLit {
        ty: Ty,
        variant: u32,
        fields: Vec<Expr>,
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
    Len,
    /// Structured data-parallel map (D115): `parallel_map(worker, count)`.
    /// The worker is a resolved top-level `(Int) -> Int` function; the single
    /// argument is the count expression.
    ParallelMap(FunctionId),
    /// Fixed-width vector builtins (D114); operand types come from the
    /// lowered HIR argument/result types.
    VectorSplat,
    VectorLane,
    VectorWithLane,
    VectorSelect,
    VectorAny,
    VectorAll,
    VectorReduceAdd,
    VectorReduceMin,
    VectorReduceMax,
    VectorMin,
    VectorMax,
    VectorReverse,
    VectorLen,
    Function(FunctionId),
    Extern(ExternId),
    /// Static dispatch through a trait bound on a generic type parameter
    /// (D391); monomorphization replaces it with the concrete impl method.
    TraitMethod {
        trait_name: String,
        method: String,
    },
}
