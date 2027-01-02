//! M2 abstract syntax tree.

use crate::diag::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// Optional `module <name>` header; must be the first top-level item.
    pub module: Option<ModuleDecl>,
    pub imports: Vec<ImportDecl>,
    pub externs: Vec<ExternBlock>,
    pub structs: Vec<StructDecl>,
    pub enums: Vec<EnumDecl>,
    pub traits: Vec<TraitDecl>,
    pub impls: Vec<ImplDecl>,
    pub constants: Vec<ConstDecl>,
    pub functions: Vec<Function>,
    pub tests: Vec<TestDecl>,
}

/// A declaration, field, or variant attribute `@name` / `@name(args)` (D458).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribute {
    pub name: String,
    pub name_span: Span,
    pub args: Vec<AttributeArg>,
    pub span: Span,
}

/// One canonical attribute argument token text (D458).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttributeArg {
    pub text: String,
    pub span: Span,
}

/// A top-level pure compile-time constant (D113).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstDecl {
    pub name: String,
    pub name_span: Span,
    pub attributes: Vec<Attribute>,
    /// Declared with `pub` (visible to importing modules, D109/D113).
    pub visible: bool,
    pub ty: TypeAnn,
    pub value: Expr,
    pub span: Span,
}

/// An optional `module <name>` header at the top of a file (D109).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleDecl {
    pub name: String,
    pub name_span: Span,
    pub span: Span,
}

/// A top-level `extern "C":` block of bodyless function declarations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternBlock {
    pub abi: String,
    pub abi_span: Span,
    pub functions: Vec<ExternFunction>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExternFunction {
    pub name: String,
    pub name_span: Span,
    pub params: Vec<Param>,
    pub ret: Option<TypeAnn>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportDecl {
    pub target: ImportTarget,
    /// Optional module qualifier binding from `import ... as alias` (D131).
    pub alias: Option<String>,
    /// Declared as `pub import`, re-exporting the target's public names
    /// through this module (D132).
    pub visible: bool,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportTarget {
    /// A relative path string, e.g. `import "lib/math.octo"`.
    File(String),
    /// The compiler-embedded minimal prelude, written in octo.
    Prelude,
}

/// A contract or loop-invariant clause: a single `Bool` expression with its
/// source span (the clause keyword's span).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clause {
    pub span: Span,
    pub expr: Expr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestDecl {
    pub name: String,
    pub name_span: Span,
    pub attributes: Vec<Attribute>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StructDecl {
    pub name: String,
    pub name_span: Span,
    /// Declared with `pub` (visible to importing modules, D109).
    pub visible: bool,
    /// Optional generic type parameter list (`struct Name[T]:`, D126).
    pub type_params: Vec<TypeParam>,
    pub attributes: Vec<Attribute>,
    pub fields: Vec<FieldDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDecl {
    pub name: String,
    pub name_span: Span,
    pub attributes: Vec<Attribute>,
    /// Declared with `pub`: accessible/constructible outside the declaring
    /// module (D133). Unmarked fields are module-private.
    pub visible: bool,
    pub ty: TypeAnn,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumDecl {
    pub name: String,
    pub name_span: Span,
    /// Declared with `pub` (visible to importing modules, D109).
    pub visible: bool,
    /// Optional generic type parameter list (`enum Name[T]:`, D126).
    pub type_params: Vec<TypeParam>,
    pub attributes: Vec<Attribute>,
    pub variants: Vec<VariantDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantDecl {
    pub name: String,
    pub name_span: Span,
    pub attributes: Vec<Attribute>,
    pub fields: Vec<TypeAnn>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    /// Bare name for functions; `Type.method` for struct methods.
    pub name: String,
    pub name_span: Span,
    /// Declared with `pub` (visible to importing modules, D109). `export` is
    /// independent host-ABI visibility and does not make an octo name public.
    pub visible: bool,
    /// `Some("Type")` for `def Type.method(...)` declarations (D037).
    pub method_of: Option<String>,
    pub attributes: Vec<Attribute>,
    /// Optional generic type parameter list (`def id[T](...)`, D111).
    pub type_params: Vec<TypeParam>,
    pub params: Vec<Param>,
    pub ret: Option<TypeAnn>,
    /// Present for `export "C" def ...` functions; absent for normal ones.
    pub export: Option<ExportSpec>,
    pub requires: Vec<Clause>,
    pub ensures: Vec<Clause>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportSpec {
    pub abi: String,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeParam {
    pub name: String,
    pub span: Span,
    pub bounds: Vec<TypeParamBound>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeParamBound {
    pub name: String,
    pub span: Span,
}

/// `trait Name:` declaration containing method signatures only (D391).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraitDecl {
    pub name: String,
    pub name_span: Span,
    pub visible: bool,
    pub attributes: Vec<Attribute>,
    pub methods: Vec<TraitMethodDecl>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraitMethodDecl {
    pub name: String,
    pub name_span: Span,
    pub attributes: Vec<Attribute>,
    pub type_params: Vec<TypeParam>,
    pub params: Vec<Param>,
    pub ret: Option<TypeAnn>,
    pub span: Span,
}

/// `impl Trait for Type:` block with method definitions (D391).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImplDecl {
    pub trait_name: String,
    pub trait_span: Span,
    pub type_name: String,
    pub type_span: Span,
    /// Generic parameters of a generic impl target (`impl[T] Trait for Type[T]`).
    pub type_params: Vec<TypeParam>,
    pub attributes: Vec<Attribute>,
    /// Target type arguments; always the impl parameter names in order.
    pub target_args: Vec<String>,
    pub methods: Vec<Function>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub name: String,
    pub name_span: Span,
    pub ty: TypeAnn,
    /// Parenthesized tuple pattern parameter (D384). Simple parameters
    /// keep `name` and leave this `None`.
    pub pattern: Option<DestructurePattern>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeAnn {
    pub kind: TypeAnnKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeAnnKind {
    Name(String),
    Generic {
        name: String,
        args: Vec<TypeAnn>,
    },
    /// Fixed-width SIMD vector type `Vector[T, N]` (D114).
    Vector {
        elem: Box<TypeAnn>,
        lanes: u32,
    },
    /// Structural tuple type `(T1, T2, ...)` (D204).
    Tuple {
        elems: Vec<TypeAnn>,
    },
    Ref {
        mutable: bool,
        inner: Box<TypeAnn>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stmt {
    Assign {
        name: String,
        name_span: Span,
        annotation: Option<TypeAnn>,
        value: Expr,
    },
    /// Assignment to a field or list-element place chain (D038).
    AssignPlace {
        target: Expr,
        value: Expr,
        span: Span,
    },
    /// Compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`) to a place chain
    /// or local (D039). `span` is the operator span.
    CompoundAssign {
        target: Expr,
        op: BinOp,
        op_span: Span,
        value: Expr,
    },
    /// Swap statement `a, b = b, a` (D042). The parser accepts only the
    /// exact reversed-place form.
    Swap {
        first: Expr,
        second: Expr,
        span: Span,
    },
    /// Parallel assignment `p1, p2, ... = e1, e2, ...` (D042/D043). The
    /// exact reversed two-place form is parsed as `Swap`.
    ParallelAssign {
        targets: Vec<Expr>,
        values: Vec<Expr>,
        span: Span,
    },
    /// Parenthesized tuple destructuring statement `(p1, p2, ...) = expr`
    /// (D206). The parser requires a tuple pattern (at least two elements)
    /// and preserves D042/D043 unparenthesized forms.
    Destructure {
        pattern: DestructurePattern,
        value: Expr,
        span: Span,
    },
    /// Explicit `let name [: Type] = expr` declaration (D389): always
    /// introduces a fresh local and rejects an already-declared binding name.
    Let {
        name: String,
        name_span: Span,
        annotation: Option<TypeAnn>,
        value: Expr,
        span: Span,
    },
    /// Explicit parenthesized tuple pattern binding `let (p1, p2, ...) = expr`
    /// (D389), reusing D206 whole-tuple ownership and freshness rules.
    LetDestructure {
        pattern: DestructurePattern,
        value: Expr,
        span: Span,
    },
    /// Expression statement. The parser admits only calls.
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
    ForRange {
        var: String,
        var_span: Span,
        start: Expr,
        end: Expr,
        invariants: Vec<Clause>,
        body: Vec<Stmt>,
    },
    ForList {
        var: String,
        var_span: Span,
        iterable: Expr,
        invariants: Vec<Clause>,
        body: Vec<Stmt>,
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
        span: Span,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchArm {
    pub pattern: Pattern,
    /// Optional tuple-match guard `if expr` (D217).
    pub guard: Option<Expr>,
    pub body: Vec<Stmt>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Bare identifier pattern: an enum variant (`None`) or, for tuple
    /// matches, a binding name (D207).
    Ident { name: String, span: Span },
    /// Variant pattern with optional enum qualifier and bindings.
    /// `Some(x)` / `None` have no qualifier; `Shape.Circle(r)` has
    /// `qualifier = Some("Shape")`.
    Variant {
        qualifier: Option<String>,
        name: String,
        name_span: Span,
        bindings: Vec<DestructurePattern>,
        span: Span,
    },
    /// Wildcard `_`.
    Wildcard { span: Span },
    /// Integer literal pattern in a tuple match (D207).
    Int { value: i64, span: Span },
    /// Boolean literal pattern in a tuple match (D207).
    Bool { value: bool, span: Span },
    /// String literal pattern in a tuple match (D207).
    Str { value: String, span: Span },
    /// Parenthesized tuple pattern with at least two elements (D207).
    Tuple { elems: Vec<Pattern>, span: Span },
    /// Or-pattern `p1 | p2 | ...` (D383); alternatives must bind the same
    /// names at the same tuple positions.
    Or {
        alternatives: Vec<Pattern>,
        span: Span,
    },
}

impl Pattern {
    pub fn span(&self) -> Span {
        match self {
            Pattern::Ident { span, .. }
            | Pattern::Variant { span, .. }
            | Pattern::Wildcard { span }
            | Pattern::Int { span, .. }
            | Pattern::Bool { span, .. }
            | Pattern::Str { span, .. }
            | Pattern::Tuple { span, .. }
            | Pattern::Or { span, .. } => *span,
        }
    }
}

/// An irrefutable parenthesized tuple destructuring pattern element (D206).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DestructurePattern {
    Bind {
        name: String,
        span: Span,
    },
    Wildcard {
        span: Span,
    },
    Tuple {
        elems: Vec<DestructurePattern>,
        span: Span,
    },
}

impl DestructurePattern {
    pub fn span(&self) -> Span {
        match self {
            DestructurePattern::Bind { span, .. }
            | DestructurePattern::Wildcard { span }
            | DestructurePattern::Tuple { span, .. } => *span,
        }
    }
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Int(i64, Span),
    Bool(bool, Span),
    Str(String, Span),
    Ident(String, Span),
    Unary {
        op: UnaryOp,
        op_span: Span,
        expr: Box<Expr>,
    },
    Binary {
        op: BinOp,
        op_span: Span,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    Call(Call),
    /// A method-style call `receiver.name(args)`. Used for `.clone()` and
    /// enum variant construction `Enum.Variant(args)`.
    MethodCall {
        receiver: Box<Expr>,
        method: String,
        method_span: Span,
        type_args: Vec<TypeAnn>,
        args: Vec<Expr>,
        span: Span,
    },
    Field {
        base: Box<Expr>,
        field: String,
        field_span: Span,
        span: Span,
    },
    Index {
        base: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
    ListLit {
        items: Vec<Expr>,
        span: Span,
    },
    /// Structural tuple literal `(e1, e2, ...)` (D204).
    TupleLit {
        items: Vec<Expr>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Int(_, s)
            | Expr::Bool(_, s)
            | Expr::Str(_, s)
            | Expr::Ident(_, s)
            | Expr::Unary { op_span: s, .. }
            | Expr::Binary { op_span: s, .. } => *s,
            Expr::Call(call) => call.span,
            Expr::MethodCall { span, .. }
            | Expr::Field { span, .. }
            | Expr::Index { span, .. }
            | Expr::ListLit { span, .. }
            | Expr::TupleLit { span, .. } => *span,
        }
    }

    /// True when this expression denotes a place (variable, field, or index
    /// chain) that may be borrowed, cloned, or indexed.
    pub fn is_place(&self) -> bool {
        match self {
            Expr::Ident(_, _) => true,
            Expr::Field { base, .. } => base.is_place(),
            Expr::Index { base, .. } => base.is_place(),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    pub callee: String,
    pub callee_span: Span,
    pub type_args: Vec<TypeAnn>,
    pub args: Vec<Expr>,
    pub span: Span,
}
