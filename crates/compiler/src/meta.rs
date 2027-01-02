//! Compile-time reflection schema (D459) and pure meta evaluator foundation
//! (D460).
//!
//! The reflection schema owns the closed, versioned declaration-metadata
//! schema used by future derive expansion and expansion manifests. It records
//! declaration names, type spellings, visibility, spans, and declared
//! attributes only; function/test bodies, constant expressions, and contract
//! clauses are never included. Canonical encoding goes through
//! `schema::CanonicalRecord`.
//!
//! The pure meta evaluator foundation interprets deterministic `MetaExpr`
//! trees over scalar/list/tuple/record `MetaValue` values under bounded
//! step, memory, output, and recursion budgets, and evaluates capability-gated
//! declaration-metadata queries against a `ReflectionSchema` (D461) and
//! arity/type-checked pure builtins (`len`, `abs`, `min`, `max`; D462), plus
//! typed syntax values with provenance/binders/spans and deterministic
//! hygiene counters (D463), declaration-position splice validation (D465),
//! deterministic hygienic binder renaming of syntax values (D466), canonical
//! expansion manifests with content digests (D467), and deterministic manifest
//! validation against reflection schemas (D469), and manifest construction
//! from ordered splice requests (D470), strict canonical manifest
//! decoding, file-backed manifest caching under the shared cache root (D473),
//! canonical meta value encoding/decoding (D475), and string conversion/search
//! builtins (D476); quote/splice host expansion insertion and source syntax
//! remain later C2.2 slices.

use std::path::{Path, PathBuf};

use crate::ast::{self, TypeAnn, TypeAnnKind};
use crate::diag::Span;
use crate::schema::{CanonicalDecodeError, CanonicalRecord, CanonicalValue};

/// Version string for the deterministic pure meta evaluator (D460).
pub const META_EVALUATOR_VERSION: &str = "octo-meta-v1";

/// Version string for the reflection schema record.
pub const REFLECTION_SCHEMA_VERSION: &str = "octo-reflect-v1";

/// Version string for the deterministic meta expansion manifest (D467).
pub const META_EXPANSION_MANIFEST_VERSION: &str = "octo-meta-manifest-v1";

/// Subdirectory of the shared cache root holding expansion manifests (D473).
pub const META_MANIFEST_CACHE_DIR: &str = "meta-manifests";

/// Version string for keyed meta manifest build cache entries (D481).
pub const META_MANIFEST_BUILD_VERSION: &str = "octo-meta-manifest-build-v1";

/// Subdirectory of the shared cache root holding keyed manifest builds (D481).
pub const META_MANIFEST_BUILD_CACHE_DIR: &str = "meta-manifest-builds";

/// Version string for canonical meta value artifacts (D475).
pub const META_VALUE_VERSION: &str = "octo-meta-value-v1";

/// Version string for canonical meta expression artifacts (D479).
pub const META_EXPR_VERSION: &str = "octo-meta-expr-v1";

/// Version string for cached meta evaluation records (D480).
pub const META_EVAL_VERSION: &str = "octo-meta-eval-v1";

/// Subdirectory of the shared cache root holding cached meta evaluations (D480).
pub const META_EVAL_CACHE_DIR: &str = "meta-evals";

/// Subdirectory of the shared cache root holding reflection schemas (D483).
pub const REFLECTION_SCHEMA_CACHE_DIR: &str = "reflection-schemas";

/// Subdirectory of the shared cache root holding canonical meta values (D477).
pub const META_VALUE_CACHE_DIR: &str = "meta-values";

/// Top-level declaration kind recorded in the reflection schema.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum DeclKind {
    Const,
    Function,
    Struct,
    Enum,
    Trait,
    Impl,
    Test,
}

impl DeclKind {
    pub fn as_str(self) -> &'static str {
        match self {
            DeclKind::Const => "const",
            DeclKind::Function => "function",
            DeclKind::Struct => "struct",
            DeclKind::Enum => "enum",
            DeclKind::Trait => "trait",
            DeclKind::Impl => "impl",
            DeclKind::Test => "test",
        }
    }
}

/// One declared attribute with its canonical argument spellings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttrInfo {
    pub name: String,
    pub args: Vec<String>,
    pub span: Span,
}

/// One struct field declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldInfo {
    pub name: String,
    pub ty: String,
    pub visible: bool,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// One enum variant declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantInfo {
    pub name: String,
    pub fields: Vec<String>,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// One trait or impl method declaration (signature metadata only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodInfo {
    pub name: String,
    pub type_params: Vec<String>,
    pub params: Vec<(String, String)>,
    pub ret: Option<String>,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// One top-level declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclInfo {
    pub kind: DeclKind,
    pub name: String,
    pub visible: bool,
    pub type_params: Vec<String>,
    pub params: Vec<(String, String)>,
    pub ret: Option<String>,
    pub ty: Option<String>,
    pub impl_trait: Option<String>,
    pub impl_target: Option<String>,
    pub fields: Vec<FieldInfo>,
    pub variants: Vec<VariantInfo>,
    pub methods: Vec<MethodInfo>,
    pub attributes: Vec<AttrInfo>,
    pub span: Span,
}

/// Closed reflection schema for one parsed module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReflectionSchema {
    pub module: Option<String>,
    pub declarations: Vec<DeclInfo>,
}

impl ReflectionSchema {
    /// Encode as the versioned canonical record with fixed field order.
    pub fn canonical_record(&self) -> CanonicalRecord {
        CanonicalRecord::new(
            REFLECTION_SCHEMA_VERSION,
            [
                (
                    "module",
                    CanonicalValue::Text(self.module.clone().unwrap_or_default()),
                ),
                (
                    "declarations",
                    CanonicalValue::List(self.declarations.iter().map(decl_value).collect()),
                ),
            ],
        )
    }

    pub fn digest_hex(&self) -> String {
        self.canonical_record().digest_hex()
    }

    /// Encode as canonical reflection schema text (D482).
    pub fn encode_canonical(&self) -> String {
        self.canonical_record().encode()
    }

    /// Strictly decode a canonical reflection schema, rejecting malformed or
    /// non-canonical encodings (D482).
    pub fn decode_canonical(text: &str) -> Result<Self, ReflectionSchemaDecodeError> {
        let record =
            CanonicalRecord::decode(text).map_err(ReflectionSchemaDecodeError::Canonical)?;
        if record.version != REFLECTION_SCHEMA_VERSION {
            return Err(schema_structure(format!(
                "unsupported reflection schema version `{}`",
                record.version
            )));
        }
        let record_value = CanonicalValue::Record(record.fields);
        let schema = decode_reflection_schema_canonical(&record_value)?;
        if schema.canonical_record().encode() != text {
            return Err(schema_structure(
                "reflection schema encoding is not canonical",
            ));
        }
        Ok(schema)
    }
}

/// Build the reflection schema for a parsed program, ordered by source span.
pub fn reflect_program(program: &ast::Program, module: Option<&str>) -> ReflectionSchema {
    let mut declarations = Vec::new();
    for constant in &program.constants {
        declarations.push(DeclInfo {
            kind: DeclKind::Const,
            name: constant.name.clone(),
            visible: constant.visible,
            type_params: Vec::new(),
            params: Vec::new(),
            ret: None,
            ty: Some(type_text(&constant.ty)),
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: Vec::new(),
            methods: Vec::new(),
            attributes: attr_infos(&constant.attributes),
            span: constant.span,
        });
    }
    for function in &program.functions {
        declarations.push(function_decl(function));
    }
    for decl in &program.structs {
        declarations.push(DeclInfo {
            kind: DeclKind::Struct,
            name: decl.name.clone(),
            visible: decl.visible,
            type_params: type_param_texts(&decl.type_params),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: decl
                .fields
                .iter()
                .map(|field| FieldInfo {
                    name: field.name.clone(),
                    ty: type_text(&field.ty),
                    visible: field.visible,
                    attributes: attr_infos(&field.attributes),
                    span: field.name_span,
                })
                .collect(),
            variants: Vec::new(),
            methods: Vec::new(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for decl in &program.enums {
        declarations.push(DeclInfo {
            kind: DeclKind::Enum,
            name: decl.name.clone(),
            visible: decl.visible,
            type_params: type_param_texts(&decl.type_params),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: decl
                .variants
                .iter()
                .map(|variant| VariantInfo {
                    name: variant.name.clone(),
                    fields: variant.fields.iter().map(type_text).collect(),
                    attributes: attr_infos(&variant.attributes),
                    span: variant.span,
                })
                .collect(),
            methods: Vec::new(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for decl in &program.traits {
        declarations.push(DeclInfo {
            kind: DeclKind::Trait,
            name: decl.name.clone(),
            visible: decl.visible,
            type_params: Vec::new(),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: Vec::new(),
            methods: decl
                .methods
                .iter()
                .map(|method| MethodInfo {
                    name: method.name.clone(),
                    type_params: type_param_texts(&method.type_params),
                    params: param_texts(&method.params),
                    ret: method.ret.as_ref().map(type_text),
                    attributes: attr_infos(&method.attributes),
                    span: method.span,
                })
                .collect(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for decl in &program.impls {
        declarations.push(DeclInfo {
            kind: DeclKind::Impl,
            name: format!("{} for {}", decl.trait_name, decl.type_name),
            visible: false,
            type_params: type_param_texts(&decl.type_params),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: Some(decl.trait_name.clone()),
            impl_target: Some(decl.type_name.clone()),
            fields: Vec::new(),
            variants: Vec::new(),
            methods: decl
                .methods
                .iter()
                .map(|method| method_info(method))
                .collect(),
            attributes: attr_infos(&decl.attributes),
            span: decl.span,
        });
    }
    for test in &program.tests {
        declarations.push(DeclInfo {
            kind: DeclKind::Test,
            name: test.name.clone(),
            visible: false,
            type_params: Vec::new(),
            params: Vec::new(),
            ret: None,
            ty: None,
            impl_trait: None,
            impl_target: None,
            fields: Vec::new(),
            variants: Vec::new(),
            methods: Vec::new(),
            attributes: attr_infos(&test.attributes),
            span: test.span,
        });
    }
    declarations.sort_by(|a, b| {
        (
            a.span.source,
            a.span.line,
            a.span.col,
            a.kind,
            a.name.as_str(),
        )
            .cmp(&(
                b.span.source,
                b.span.line,
                b.span.col,
                b.kind,
                b.name.as_str(),
            ))
    });
    ReflectionSchema {
        module: module.map(str::to_string),
        declarations,
    }
}

fn function_decl(function: &ast::Function) -> DeclInfo {
    DeclInfo {
        kind: DeclKind::Function,
        name: function.name.clone(),
        visible: function.visible,
        type_params: type_param_texts(&function.type_params),
        params: param_texts(&function.params),
        ret: function.ret.as_ref().map(type_text),
        ty: None,
        impl_trait: None,
        impl_target: None,
        fields: Vec::new(),
        variants: Vec::new(),
        methods: Vec::new(),
        attributes: attr_infos(&function.attributes),
        span: function.span,
    }
}

fn method_info(method: &ast::Function) -> MethodInfo {
    MethodInfo {
        name: method.name.clone(),
        type_params: type_param_texts(&method.type_params),
        params: param_texts(&method.params),
        ret: method.ret.as_ref().map(type_text),
        attributes: attr_infos(&method.attributes),
        span: method.span,
    }
}

fn attr_infos(attributes: &[ast::Attribute]) -> Vec<AttrInfo> {
    attributes
        .iter()
        .map(|attribute| AttrInfo {
            name: attribute.name.clone(),
            args: attribute.args.iter().map(|arg| arg.text.clone()).collect(),
            span: attribute.span,
        })
        .collect()
}

fn type_param_texts(params: &[ast::TypeParam]) -> Vec<String> {
    params
        .iter()
        .map(|param| {
            if param.bounds.is_empty() {
                param.name.clone()
            } else {
                let bounds: Vec<&str> = param
                    .bounds
                    .iter()
                    .map(|bound| bound.name.as_str())
                    .collect();
                format!("{}: {}", param.name, bounds.join(" + "))
            }
        })
        .collect()
}

fn param_texts(params: &[ast::Param]) -> Vec<(String, String)> {
    params
        .iter()
        .map(|param| (param.name.clone(), type_text(&param.ty)))
        .collect()
}

fn type_text(ty: &TypeAnn) -> String {
    match &ty.kind {
        TypeAnnKind::Name(name) => name.clone(),
        TypeAnnKind::Generic { name, args } => {
            let args: Vec<String> = args.iter().map(type_text).collect();
            format!("{}[{}]", name, args.join(", "))
        }
        TypeAnnKind::Vector { elem, lanes } => format!("Vector[{}, {lanes}]", type_text(elem)),
        TypeAnnKind::Tuple { elems } => {
            let elems: Vec<String> = elems.iter().map(type_text).collect();
            format!("({})", elems.join(", "))
        }
        TypeAnnKind::Ref { mutable, inner } => {
            if *mutable {
                format!("mut ref {}", type_text(inner))
            } else {
                format!("ref {}", type_text(inner))
            }
        }
    }
}

fn span_value(span: Span) -> CanonicalValue {
    CanonicalValue::record([
        ("source", CanonicalValue::Int(i64::from(span.source))),
        ("line", CanonicalValue::Int(i64::from(span.line))),
        ("col", CanonicalValue::Int(i64::from(span.col))),
    ])
}

fn params_value(params: &[(String, String)]) -> CanonicalValue {
    CanonicalValue::List(
        params
            .iter()
            .map(|(name, ty)| {
                CanonicalValue::record([
                    ("name", CanonicalValue::Text(name.clone())),
                    ("ty", CanonicalValue::Text(ty.clone())),
                ])
            })
            .collect(),
    )
}

fn attr_value(attr: &AttrInfo) -> CanonicalValue {
    CanonicalValue::record([
        ("name", CanonicalValue::Text(attr.name.clone())),
        (
            "args",
            CanonicalValue::List(
                attr.args
                    .iter()
                    .map(|arg| CanonicalValue::Text(arg.clone()))
                    .collect(),
            ),
        ),
        ("span", span_value(attr.span)),
    ])
}

fn attrs_value(attributes: &[AttrInfo]) -> CanonicalValue {
    CanonicalValue::List(attributes.iter().map(attr_value).collect())
}

fn decl_value(decl: &DeclInfo) -> CanonicalValue {
    CanonicalValue::record([
        ("kind", CanonicalValue::Text(decl.kind.as_str().to_string())),
        ("name", CanonicalValue::Text(decl.name.clone())),
        ("visible", CanonicalValue::Bool(decl.visible)),
        (
            "type_params",
            CanonicalValue::List(
                decl.type_params
                    .iter()
                    .map(|param| CanonicalValue::Text(param.clone()))
                    .collect(),
            ),
        ),
        ("params", params_value(&decl.params)),
        (
            "ret",
            CanonicalValue::Text(decl.ret.clone().unwrap_or_default()),
        ),
        (
            "ty",
            CanonicalValue::Text(decl.ty.clone().unwrap_or_default()),
        ),
        (
            "impl_trait",
            CanonicalValue::Text(decl.impl_trait.clone().unwrap_or_default()),
        ),
        (
            "impl_target",
            CanonicalValue::Text(decl.impl_target.clone().unwrap_or_default()),
        ),
        (
            "fields",
            CanonicalValue::List(
                decl.fields
                    .iter()
                    .map(|field| {
                        CanonicalValue::record([
                            ("name", CanonicalValue::Text(field.name.clone())),
                            ("ty", CanonicalValue::Text(field.ty.clone())),
                            ("visible", CanonicalValue::Bool(field.visible)),
                            ("attributes", attrs_value(&field.attributes)),
                            ("span", span_value(field.span)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "variants",
            CanonicalValue::List(
                decl.variants
                    .iter()
                    .map(|variant| {
                        CanonicalValue::record([
                            ("name", CanonicalValue::Text(variant.name.clone())),
                            (
                                "fields",
                                CanonicalValue::List(
                                    variant
                                        .fields
                                        .iter()
                                        .map(|field| CanonicalValue::Text(field.clone()))
                                        .collect(),
                                ),
                            ),
                            ("attributes", attrs_value(&variant.attributes)),
                            ("span", span_value(variant.span)),
                        ])
                    })
                    .collect(),
            ),
        ),
        (
            "methods",
            CanonicalValue::List(
                decl.methods
                    .iter()
                    .map(|method| {
                        CanonicalValue::record([
                            ("name", CanonicalValue::Text(method.name.clone())),
                            (
                                "type_params",
                                CanonicalValue::List(
                                    method
                                        .type_params
                                        .iter()
                                        .map(|param| CanonicalValue::Text(param.clone()))
                                        .collect(),
                                ),
                            ),
                            ("params", params_value(&method.params)),
                            (
                                "ret",
                                CanonicalValue::Text(method.ret.clone().unwrap_or_default()),
                            ),
                            ("attributes", attrs_value(&method.attributes)),
                            ("span", span_value(method.span)),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("attributes", attrs_value(&decl.attributes)),
        ("span", span_value(decl.span)),
    ])
}

/// Deterministic budget for one pure meta evaluation (D460).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetaLimits {
    pub steps: u64,
    pub memory_cells: u64,
    pub output_nodes: u64,
    pub recursion_depth: u64,
}

impl Default for MetaLimits {
    fn default() -> Self {
        MetaLimits {
            steps: 100_000,
            memory_cells: 100_000,
            output_nodes: 100_000,
            recursion_depth: 128,
        }
    }
}

/// Which deterministic evaluator budget was exceeded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaLimit {
    Steps,
    MemoryCells,
    OutputNodes,
    RecursionDepth,
}

impl MetaLimit {
    pub fn as_str(self) -> &'static str {
        match self {
            MetaLimit::Steps => "steps",
            MetaLimit::MemoryCells => "memory_cells",
            MetaLimit::OutputNodes => "output_nodes",
            MetaLimit::RecursionDepth => "recursion_depth",
        }
    }
}

/// A deterministic pure meta evaluation failure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaError {
    Limit {
        limit: MetaLimit,
        stack: Vec<String>,
    },
    TypeMismatch {
        message: String,
        stack: Vec<String>,
    },
    ArithmeticOverflow {
        stack: Vec<String>,
    },
    DivisionByZero {
        stack: Vec<String>,
    },
    IndexOutOfBounds {
        index: i64,
        len: usize,
        stack: Vec<String>,
    },
    UnknownField {
        field: String,
        stack: Vec<String>,
    },
    MissingContext {
        stack: Vec<String>,
    },
    ArityMismatch {
        builtin: String,
        expected: usize,
        actual: usize,
        stack: Vec<String>,
    },
    SpliceMismatch {
        position: MetaSplicePosition,
        expected: MetaSyntaxKind,
        actual: MetaSyntaxKind,
        stack: Vec<String>,
    },
}

impl MetaError {
    pub fn stack(&self) -> &[String] {
        match self {
            MetaError::Limit { stack, .. }
            | MetaError::TypeMismatch { stack, .. }
            | MetaError::ArithmeticOverflow { stack }
            | MetaError::DivisionByZero { stack }
            | MetaError::IndexOutOfBounds { stack, .. }
            | MetaError::UnknownField { stack, .. }
            | MetaError::MissingContext { stack }
            | MetaError::ArityMismatch { stack, .. }
            | MetaError::SpliceMismatch { stack, .. } => stack,
        }
    }

    /// Render the error with its limit or cause and deterministic eval stack.
    pub fn render(&self) -> String {
        let stack = self.stack();
        let rendered_stack = if stack.is_empty() {
            "<root>".to_string()
        } else {
            stack.join(" -> ")
        };
        match self {
            MetaError::Limit { limit, .. } => format!(
                "meta evaluation exceeded {} limit (stack: {rendered_stack})",
                limit.as_str()
            ),
            MetaError::TypeMismatch { message, .. } => {
                format!("meta evaluation type error: {message} (stack: {rendered_stack})")
            }
            MetaError::ArithmeticOverflow { .. } => {
                format!("meta evaluation arithmetic overflow (stack: {rendered_stack})")
            }
            MetaError::DivisionByZero { .. } => {
                format!("meta evaluation division by zero (stack: {rendered_stack})")
            }
            MetaError::IndexOutOfBounds { index, len, .. } => format!(
                "meta evaluation index {index} out of bounds for length {len} (stack: {rendered_stack})"
            ),
            MetaError::UnknownField { field, .. } => {
                format!("meta evaluation unknown record field `{field}` (stack: {rendered_stack})")
            }
            MetaError::MissingContext { .. } => format!(
                "meta declaration query requires a reflection schema context (stack: {rendered_stack})"
            ),
            MetaError::ArityMismatch {
                builtin,
                expected,
                actual,
                ..
            } => format!(
                "meta call `{builtin}` expects {expected} argument(s), got {actual} (stack: {rendered_stack})"
            ),
            MetaError::SpliceMismatch {
                position,
                expected,
                actual,
                ..
            } => format!(
                "meta splice at `{}` expects {} syntax, got {} (stack: {rendered_stack})",
                position.as_str(),
                expected.as_str(),
                actual.as_str()
            ),
        }
    }
}

/// Kind of a typed meta syntax value (D463).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaSyntaxKind {
    Decl,
    Field,
    Variant,
    Method,
    Expr,
    Type,
}

impl MetaSyntaxKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MetaSyntaxKind::Decl => "decl",
            MetaSyntaxKind::Field => "field",
            MetaSyntaxKind::Variant => "variant",
            MetaSyntaxKind::Method => "method",
            MetaSyntaxKind::Expr => "expr",
            MetaSyntaxKind::Type => "type",
        }
    }
}

/// Closed set of declaration positions allowed for meta splice values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaSplicePosition {
    Decl,
    Field,
    Variant,
    Method,
}

impl MetaSplicePosition {
    pub fn as_str(self) -> &'static str {
        match self {
            MetaSplicePosition::Decl => "decl",
            MetaSplicePosition::Field => "field",
            MetaSplicePosition::Variant => "variant",
            MetaSplicePosition::Method => "method",
        }
    }

    pub fn parse(text: &str) -> Option<MetaSplicePosition> {
        match text {
            "decl" => Some(MetaSplicePosition::Decl),
            "field" => Some(MetaSplicePosition::Field),
            "variant" => Some(MetaSplicePosition::Variant),
            "method" => Some(MetaSplicePosition::Method),
            _ => None,
        }
    }

    pub fn expected_kind(self) -> MetaSyntaxKind {
        match self {
            MetaSplicePosition::Decl => MetaSyntaxKind::Decl,
            MetaSplicePosition::Field => MetaSyntaxKind::Field,
            MetaSplicePosition::Variant => MetaSyntaxKind::Variant,
            MetaSplicePosition::Method => MetaSyntaxKind::Method,
        }
    }
}

/// Origin of a meta syntax value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaSyntaxProvenance {
    DefinitionSite,
    CallSite,
    Expansion(u64),
}

/// Binder origin for hygiene tracking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaBinderOrigin {
    DefinitionSite,
    CallSite,
}

/// One binder carried by a meta syntax value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaSyntaxBinder {
    pub name: String,
    pub origin: MetaBinderOrigin,
}

/// Typed syntax value with provenance, binders, and source spans (D463).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaSyntax {
    pub kind: MetaSyntaxKind,
    pub provenance: MetaSyntaxProvenance,
    pub binders: Vec<MetaSyntaxBinder>,
    pub spans: Vec<Span>,
}

/// Deterministic fresh-name counters for hygienic meta expansion (D463).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaHygiene {
    next_counter: u64,
}

impl Default for MetaHygiene {
    fn default() -> Self {
        Self::new()
    }
}

impl MetaHygiene {
    pub fn new() -> Self {
        MetaHygiene { next_counter: 0 }
    }

    pub fn next_counter(&mut self) -> u64 {
        let counter = self.next_counter;
        self.next_counter = self.next_counter.saturating_add(1);
        counter
    }

    pub fn provenance(&mut self) -> MetaSyntaxProvenance {
        MetaSyntaxProvenance::Expansion(self.next_counter())
    }

    /// Deterministic identifier spelling valid for generated Octo names.
    pub fn fresh_name(&mut self, base: &str, origin: MetaBinderOrigin) -> String {
        let counter = self.next_counter();
        let tag = match origin {
            MetaBinderOrigin::DefinitionSite => "def",
            MetaBinderOrigin::CallSite => "call",
        };
        format!("__octo_{tag}_{base}_{counter}")
    }
}

/// One requested declaration-position splice for manifest construction (D470).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaSpliceRequest {
    pub position: MetaSplicePosition,
    pub expr: MetaExpr,
}

/// One accepted declaration-position expansion recorded in a manifest (D467).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaExpansion {
    pub position: MetaSplicePosition,
    pub syntax: MetaSyntax,
}

/// Deterministic expansion manifest for one module's splice results (D467).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetaExpansionManifest {
    pub module: Option<String>,
    pub schema_digest: String,
    pub expansions: Vec<MetaExpansion>,
}

impl MetaExpansionManifest {
    /// Encode as the versioned canonical record with fixed field order.
    pub fn canonical_record(&self) -> CanonicalRecord {
        CanonicalRecord::new(
            META_EXPANSION_MANIFEST_VERSION,
            [
                (
                    "module",
                    CanonicalValue::Text(self.module.clone().unwrap_or_default()),
                ),
                (
                    "schema_digest",
                    CanonicalValue::Text(self.schema_digest.clone()),
                ),
                (
                    "expansions",
                    CanonicalValue::List(self.expansions.iter().map(expansion_value).collect()),
                ),
            ],
        )
    }

    pub fn digest_hex(&self) -> String {
        self.canonical_record().digest_hex()
    }

    /// Validate a cached manifest against a reflection schema without
    /// re-evaluating expansions (D469).
    pub fn validate_against(&self, schema: &ReflectionSchema) -> Result<(), MetaManifestError> {
        let actual = schema.digest_hex();
        if self.schema_digest != actual {
            return Err(MetaManifestError::SchemaDigestMismatch {
                manifest: self.schema_digest.clone(),
                schema: actual,
            });
        }
        for (index, expansion) in self.expansions.iter().enumerate() {
            let expected = expansion.position.expected_kind();
            if expansion.syntax.kind != expected {
                return Err(MetaManifestError::PositionMismatch {
                    index,
                    position: expansion.position,
                    expected,
                    actual: expansion.syntax.kind,
                });
            }
        }
        Ok(())
    }
}

/// Deterministic manifest validation diagnostics (D469).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaManifestError {
    SchemaDigestMismatch {
        manifest: String,
        schema: String,
    },
    PositionMismatch {
        index: usize,
        position: MetaSplicePosition,
        expected: MetaSyntaxKind,
        actual: MetaSyntaxKind,
    },
}

impl MetaManifestError {
    pub fn render(&self) -> String {
        match self {
            MetaManifestError::SchemaDigestMismatch { manifest, schema } => {
                format!("manifest schema digest mismatch: manifest {manifest}, schema {schema}")
            }
            MetaManifestError::PositionMismatch {
                index,
                position,
                expected,
                actual,
            } => format!(
                "manifest expansion {index} at `{}` expects {} syntax, got {}",
                position.as_str(),
                expected.as_str(),
                actual.as_str()
            ),
        }
    }
}

/// Deterministic failure decoding a canonical expansion manifest (D473).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaManifestDecodeError {
    Canonical(CanonicalDecodeError),
    Structure(String),
}

impl MetaManifestDecodeError {
    pub fn render(&self) -> String {
        match self {
            MetaManifestDecodeError::Canonical(error) => error.render(),
            MetaManifestDecodeError::Structure(message) => {
                format!("manifest decode error: {message}")
            }
        }
    }
}

fn manifest_structure(message: impl Into<String>) -> MetaManifestDecodeError {
    MetaManifestDecodeError::Structure(message.into())
}

fn expect_manifest_fields(
    fields: &[(String, CanonicalValue)],
    expected: &[&str],
) -> Result<(), MetaManifestDecodeError> {
    if fields.len() != expected.len() {
        return Err(manifest_structure(format!(
            "expected {} fields, found {}",
            expected.len(),
            fields.len()
        )));
    }
    for (index, name) in expected.iter().enumerate() {
        if fields[index].0 != *name {
            return Err(manifest_structure(format!(
                "expected field `{name}` at index {index}, found `{}`",
                fields[index].0
            )));
        }
    }
    Ok(())
}

fn expect_text_field<'a>(
    value: &'a CanonicalValue,
    field: &str,
) -> Result<&'a str, MetaManifestDecodeError> {
    match value {
        CanonicalValue::Text(text) => Ok(text),
        _ => Err(manifest_structure(format!("field `{field}` must be text"))),
    }
}

fn expect_int_field(value: &CanonicalValue, field: &str) -> Result<i64, MetaManifestDecodeError> {
    match value {
        CanonicalValue::Int(int) => Ok(*int),
        _ => Err(manifest_structure(format!(
            "field `{field}` must be an integer"
        ))),
    }
}

fn expect_list_field<'a>(
    value: &'a CanonicalValue,
    field: &str,
) -> Result<&'a [CanonicalValue], MetaManifestDecodeError> {
    match value {
        CanonicalValue::List(items) => Ok(items),
        _ => Err(manifest_structure(format!(
            "field `{field}` must be a list"
        ))),
    }
}

fn expect_record_fields<'a>(
    value: &'a CanonicalValue,
    what: &str,
    expected: &[&str],
) -> Result<&'a [(String, CanonicalValue)], MetaManifestDecodeError> {
    match value {
        CanonicalValue::Record(fields) => {
            expect_manifest_fields(fields, expected).map_err(|error| match error {
                MetaManifestDecodeError::Structure(message) => {
                    manifest_structure(format!("{what}: {message}"))
                }
                other => other,
            })?;
            Ok(fields)
        }
        _ => Err(manifest_structure(format!("{what} must be a record"))),
    }
}

fn parse_splice_position(text: &str) -> Result<MetaSplicePosition, MetaManifestDecodeError> {
    MetaSplicePosition::parse(text)
        .ok_or_else(|| manifest_structure(format!("unknown splice position `{text}`")))
}

fn parse_syntax_kind(text: &str) -> Result<MetaSyntaxKind, MetaManifestDecodeError> {
    match text {
        "decl" => Ok(MetaSyntaxKind::Decl),
        "field" => Ok(MetaSyntaxKind::Field),
        "variant" => Ok(MetaSyntaxKind::Variant),
        "method" => Ok(MetaSyntaxKind::Method),
        "expr" => Ok(MetaSyntaxKind::Expr),
        "type" => Ok(MetaSyntaxKind::Type),
        other => Err(manifest_structure(format!("unknown syntax kind `{other}`"))),
    }
}

fn parse_binder_origin(text: &str) -> Result<MetaBinderOrigin, MetaManifestDecodeError> {
    match text {
        "definition_site" => Ok(MetaBinderOrigin::DefinitionSite),
        "call_site" => Ok(MetaBinderOrigin::CallSite),
        other => Err(manifest_structure(format!(
            "unknown binder origin `{other}`"
        ))),
    }
}

fn decode_span_value(value: &CanonicalValue) -> Result<Span, MetaManifestDecodeError> {
    let fields = expect_record_fields(value, "span", &["source", "line", "col"])?;
    let source = expect_int_field(&fields[0].1, "source")?;
    let line = expect_int_field(&fields[1].1, "line")?;
    let col = expect_int_field(&fields[2].1, "col")?;
    let convert = |value: i64, field: &str| {
        u32::try_from(value)
            .map_err(|_| manifest_structure(format!("span field `{field}` is out of range")))
    };
    Ok(Span {
        source: convert(source, "source")?,
        line: convert(line, "line")?,
        col: convert(col, "col")?,
    })
}

fn decode_expansion_value(
    value: &CanonicalValue,
) -> Result<MetaExpansion, MetaManifestDecodeError> {
    let fields = expect_record_fields(
        value,
        "expansion",
        &[
            "position",
            "kind",
            "provenance",
            "expansion_id",
            "binders",
            "spans",
        ],
    )?;
    let position = parse_splice_position(expect_text_field(&fields[0].1, "position")?)?;
    let kind = parse_syntax_kind(expect_text_field(&fields[1].1, "kind")?)?;
    let provenance_text = expect_text_field(&fields[2].1, "provenance")?;
    let expansion_id = expect_int_field(&fields[3].1, "expansion_id")?;
    let provenance = match provenance_text {
        "definition_site" => {
            if expansion_id != -1 {
                return Err(manifest_structure(
                    "non-expansion provenance must use expansion_id -1",
                ));
            }
            MetaSyntaxProvenance::DefinitionSite
        }
        "call_site" => {
            if expansion_id != -1 {
                return Err(manifest_structure(
                    "non-expansion provenance must use expansion_id -1",
                ));
            }
            MetaSyntaxProvenance::CallSite
        }
        "expansion" => {
            if expansion_id < 0 {
                return Err(manifest_structure(
                    "expansion provenance requires a non-negative expansion_id",
                ));
            }
            MetaSyntaxProvenance::Expansion(expansion_id as u64)
        }
        other => {
            return Err(manifest_structure(format!("unknown provenance `{other}`")));
        }
    };
    let mut binders = Vec::new();
    for binder in expect_list_field(&fields[4].1, "binders")? {
        let binder_fields = expect_record_fields(binder, "binder", &["name", "origin"])?;
        binders.push(MetaSyntaxBinder {
            name: expect_text_field(&binder_fields[0].1, "name")?.to_string(),
            origin: parse_binder_origin(expect_text_field(&binder_fields[1].1, "origin")?)?,
        });
    }
    let mut spans = Vec::new();
    for span in expect_list_field(&fields[5].1, "spans")? {
        spans.push(decode_span_value(span)?);
    }
    Ok(MetaExpansion {
        position,
        syntax: MetaSyntax {
            kind,
            provenance,
            binders,
            spans,
        },
    })
}

impl MetaExpansionManifest {
    /// Strictly decode a canonical manifest record, rejecting malformed or
    /// non-canonical encodings (D473).
    pub fn decode_canonical(text: &str) -> Result<Self, MetaManifestDecodeError> {
        let record = CanonicalRecord::decode(text).map_err(MetaManifestDecodeError::Canonical)?;
        if record.version != META_EXPANSION_MANIFEST_VERSION {
            return Err(manifest_structure(format!(
                "unsupported manifest version `{}`",
                record.version
            )));
        }
        expect_manifest_fields(&record.fields, &["module", "schema_digest", "expansions"])?;
        let module_text = expect_text_field(&record.fields[0].1, "module")?;
        let module = if module_text.is_empty() {
            None
        } else {
            Some(module_text.to_string())
        };
        let schema_digest = expect_text_field(&record.fields[1].1, "schema_digest")?.to_string();
        let mut expansions = Vec::new();
        for expansion in expect_list_field(&record.fields[2].1, "expansions")? {
            expansions.push(decode_expansion_value(expansion)?);
        }
        let manifest = MetaExpansionManifest {
            module,
            schema_digest,
            expansions,
        };
        if manifest.canonical_record().encode() != text {
            return Err(manifest_structure("manifest encoding is not canonical"));
        }
        Ok(manifest)
    }
}

fn manifest_cache_file(root: &Path, digest: &str) -> PathBuf {
    root.join(META_MANIFEST_CACHE_DIR)
        .join(format!("{digest}.octo-meta"))
}

fn valid_cache_digest(digest: &str) -> bool {
    digest.len() == 32
        && digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Validate and store a manifest under an explicit cache root (D473).
pub fn store_meta_expansion_manifest_in(
    root: &Path,
    manifest: &MetaExpansionManifest,
    schema: &ReflectionSchema,
) -> Result<PathBuf, String> {
    manifest
        .validate_against(schema)
        .map_err(|error| format!("invalid manifest: {}", error.render()))?;
    let digest = manifest.digest_hex();
    let path = manifest_cache_file(root, &digest);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create manifest cache directory: {error}"))?;
    }
    let text = manifest.canonical_record().encode();
    std::fs::write(&path, text)
        .map_err(|error| format!("failed to write manifest cache entry: {error}"))?;
    Ok(path)
}

/// Load and validate a cached manifest from an explicit cache root; missing,
/// corrupt, digest-mismatched, or schema-stale entries are cache misses (D473).
pub fn load_meta_expansion_manifest_from(
    root: &Path,
    schema: &ReflectionSchema,
    digest: &str,
) -> Result<Option<MetaExpansionManifest>, String> {
    if !valid_cache_digest(digest) {
        return Err(format!("invalid manifest cache digest `{digest}`"));
    }
    let path = manifest_cache_file(root, digest);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("failed to read manifest cache entry: {error}")),
    };
    let Ok(manifest) = MetaExpansionManifest::decode_canonical(&text) else {
        return Ok(None);
    };
    if manifest.digest_hex() != digest {
        return Ok(None);
    }
    if manifest.validate_against(schema).is_err() {
        return Ok(None);
    }
    Ok(Some(manifest))
}

/// Store a validated manifest under the shared cache root; returns `None` when
/// caching is disabled (D473).
pub fn store_cached_meta_expansion_manifest(
    manifest: &MetaExpansionManifest,
    schema: &ReflectionSchema,
) -> Result<Option<PathBuf>, String> {
    let Some(root) = crate::driver::cache_root()? else {
        return Ok(None);
    };
    store_meta_expansion_manifest_in(&root, manifest, schema).map(Some)
}

/// Load a validated manifest from the shared cache root; returns `None` when
/// caching is disabled or the entry is missing/stale/corrupt (D473).
pub fn load_cached_meta_expansion_manifest(
    schema: &ReflectionSchema,
    digest: &str,
) -> Result<Option<MetaExpansionManifest>, String> {
    let Some(root) = crate::driver::cache_root()? else {
        return Ok(None);
    };
    load_meta_expansion_manifest_from(&root, schema, digest)
}

fn meta_value_cache_file(root: &Path, digest: &str) -> PathBuf {
    root.join(META_VALUE_CACHE_DIR)
        .join(format!("{digest}.octo-value"))
}

/// Store a canonical meta value under an explicit cache root (D477).
pub fn store_meta_value_in(root: &Path, value: &MetaValue) -> Result<PathBuf, String> {
    let digest = value.digest_hex();
    let path = meta_value_cache_file(root, &digest);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create meta value cache directory: {error}"))?;
    }
    let text = value.canonical_record().encode();
    std::fs::write(&path, text)
        .map_err(|error| format!("failed to write meta value cache entry: {error}"))?;
    Ok(path)
}

/// Load a cached meta value from an explicit cache root; missing, corrupt, or
/// digest-mismatched entries are cache misses (D477).
pub fn load_meta_value_from(root: &Path, digest: &str) -> Result<Option<MetaValue>, String> {
    if !valid_cache_digest(digest) {
        return Err(format!("invalid meta value cache digest `{digest}`"));
    }
    let path = meta_value_cache_file(root, digest);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("failed to read meta value cache entry: {error}")),
    };
    let Ok(value) = MetaValue::decode_canonical(&text) else {
        return Ok(None);
    };
    if value.digest_hex() != digest {
        return Ok(None);
    }
    Ok(Some(value))
}

/// Store a canonical meta value under the shared cache root; returns `None`
/// when caching is disabled (D477).
pub fn store_cached_meta_value(value: &MetaValue) -> Result<Option<PathBuf>, String> {
    let Some(root) = crate::driver::cache_root()? else {
        return Ok(None);
    };
    store_meta_value_in(&root, value).map(Some)
}

/// Load a cached meta value from the shared cache root; returns `None` when
/// caching is disabled or the entry is missing/corrupt/stale (D477).
pub fn load_cached_meta_value(digest: &str) -> Result<Option<MetaValue>, String> {
    let Some(root) = crate::driver::cache_root()? else {
        return Ok(None);
    };
    load_meta_value_from(&root, digest)
}

fn reflection_schema_cache_file(root: &Path, digest: &str) -> PathBuf {
    root.join(REFLECTION_SCHEMA_CACHE_DIR)
        .join(format!("{digest}.octo-reflect"))
}

/// Validate and store a reflection schema under an explicit cache root (D483).
pub fn store_reflection_schema_in(
    root: &Path,
    schema: &ReflectionSchema,
) -> Result<PathBuf, String> {
    let text = schema.encode_canonical();
    match ReflectionSchema::decode_canonical(&text) {
        Ok(decoded) if decoded == *schema => {}
        Ok(_) => {
            return Err(
                "invalid reflection schema: encoding does not round-trip canonically".to_string(),
            );
        }
        Err(error) => return Err(format!("invalid reflection schema: {}", error.render())),
    }
    let digest = schema.digest_hex();
    let path = reflection_schema_cache_file(root, &digest);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            format!("failed to create reflection schema cache directory: {error}")
        })?;
    }
    std::fs::write(&path, text)
        .map_err(|error| format!("failed to write reflection schema cache entry: {error}"))?;
    Ok(path)
}

/// Load a cached reflection schema from an explicit cache root; missing,
/// corrupt, or digest-mismatched entries are cache misses (D483).
pub fn load_reflection_schema_from(
    root: &Path,
    digest: &str,
) -> Result<Option<ReflectionSchema>, String> {
    if !valid_cache_digest(digest) {
        return Err(format!("invalid reflection schema cache digest `{digest}`"));
    }
    let path = reflection_schema_cache_file(root, digest);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "failed to read reflection schema cache entry: {error}"
            ));
        }
    };
    let Ok(schema) = ReflectionSchema::decode_canonical(&text) else {
        return Ok(None);
    };
    if schema.digest_hex() != digest {
        return Ok(None);
    }
    Ok(Some(schema))
}

/// Store a reflection schema under the shared cache root; returns `None` when
/// caching is disabled (D483).
pub fn store_cached_reflection_schema(
    schema: &ReflectionSchema,
) -> Result<Option<PathBuf>, String> {
    let Some(root) = crate::driver::cache_root()? else {
        return Ok(None);
    };
    store_reflection_schema_in(&root, schema).map(Some)
}

/// Load a reflection schema from the shared cache root; returns `None` when
/// caching is disabled or the entry is missing/corrupt/stale (D483).
pub fn load_cached_reflection_schema(digest: &str) -> Result<Option<ReflectionSchema>, String> {
    let Some(root) = crate::driver::cache_root()? else {
        return Ok(None);
    };
    load_reflection_schema_from(&root, digest)
}

/// Failure of a cached meta evaluation: either the evaluation itself or the
/// cache layer (D480).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaCachedEvalError {
    Evaluation(MetaError),
    Cache(String),
}

impl MetaCachedEvalError {
    pub fn render(&self) -> String {
        match self {
            MetaCachedEvalError::Evaluation(error) => error.render(),
            MetaCachedEvalError::Cache(message) => {
                format!("meta evaluation cache error: {message}")
            }
        }
    }
}

impl From<MetaError> for MetaCachedEvalError {
    fn from(error: MetaError) -> Self {
        MetaCachedEvalError::Evaluation(error)
    }
}

fn meta_eval_request_fields(
    expr: &MetaExpr,
    context: &MetaContext<'_>,
    limits: MetaLimits,
) -> Vec<(String, CanonicalValue)> {
    vec![
        (
            "expr_digest".to_string(),
            CanonicalValue::Text(expr.digest_hex()),
        ),
        (
            "schema_digest".to_string(),
            CanonicalValue::Text(
                context
                    .schema
                    .map(|schema| schema.digest_hex())
                    .unwrap_or_default(),
            ),
        ),
        (
            "private_declarations".to_string(),
            CanonicalValue::Bool(context.capabilities.private_declarations),
        ),
        (
            "steps".to_string(),
            CanonicalValue::Text(limits.steps.to_string()),
        ),
        (
            "memory_cells".to_string(),
            CanonicalValue::Text(limits.memory_cells.to_string()),
        ),
        (
            "output_nodes".to_string(),
            CanonicalValue::Text(limits.output_nodes.to_string()),
        ),
        (
            "recursion_depth".to_string(),
            CanonicalValue::Text(limits.recursion_depth.to_string()),
        ),
    ]
}

fn meta_eval_key_digest(expr: &MetaExpr, context: &MetaContext<'_>, limits: MetaLimits) -> String {
    CanonicalRecord::new(
        META_EVAL_VERSION,
        meta_eval_request_fields(expr, context, limits),
    )
    .digest_hex()
}

fn meta_eval_cache_file(root: &Path, key: &str) -> PathBuf {
    root.join(META_EVAL_CACHE_DIR)
        .join(format!("{key}.octo-eval"))
}

fn decode_meta_eval_entry(text: &str, expected: &[(String, CanonicalValue)]) -> Option<MetaValue> {
    let record = CanonicalRecord::decode(text).ok()?;
    if record.version != META_EVAL_VERSION {
        return None;
    }
    if record.fields.len() != expected.len() + 1 {
        return None;
    }
    if record.fields[..expected.len()] != expected[..] {
        return None;
    }
    if record.fields[expected.len()].0 != "value" {
        return None;
    }
    let value = decode_value_canonical(&record.fields[expected.len()].1).ok()?;
    if CanonicalRecord::new(META_EVAL_VERSION, record.fields).encode() != text {
        return None;
    }
    Some(value)
}

/// Store a meta evaluation result under an explicit cache root keyed by the
/// expression digest, schema digest, capability flag, and limits (D480).
pub fn store_meta_evaluation_in(
    root: &Path,
    expr: &MetaExpr,
    context: &MetaContext<'_>,
    limits: MetaLimits,
    value: &MetaValue,
) -> Result<PathBuf, String> {
    let key = meta_eval_key_digest(expr, context, limits);
    let path = meta_eval_cache_file(root, &key);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            format!("failed to create meta evaluation cache directory: {error}")
        })?;
    }
    let mut fields = meta_eval_request_fields(expr, context, limits);
    fields.push(("value".to_string(), meta_value_canonical(value)));
    let text = CanonicalRecord::new(META_EVAL_VERSION, fields).encode();
    std::fs::write(&path, text)
        .map_err(|error| format!("failed to write meta evaluation cache entry: {error}"))?;
    Ok(path)
}

/// Load a cached meta evaluation result from an explicit cache root; missing,
/// corrupt, stale, or mismatched entries are cache misses (D480).
pub fn load_meta_evaluation_from(
    root: &Path,
    expr: &MetaExpr,
    context: &MetaContext<'_>,
    limits: MetaLimits,
) -> Result<Option<MetaValue>, String> {
    let key = meta_eval_key_digest(expr, context, limits);
    let path = meta_eval_cache_file(root, &key);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "failed to read meta evaluation cache entry: {error}"
            ));
        }
    };
    let expected = meta_eval_request_fields(expr, context, limits);
    Ok(decode_meta_eval_entry(&text, &expected))
}

/// Evaluate a pure meta expression, reading and writing a keyed cache entry
/// under an explicit cache root (D480).
pub fn evaluate_cached_meta_with_context_in(
    root: &Path,
    expr: &MetaExpr,
    context: &MetaContext<'_>,
    limits: MetaLimits,
) -> Result<MetaValue, MetaCachedEvalError> {
    if let Some(value) = load_meta_evaluation_from(root, expr, context, limits)
        .map_err(MetaCachedEvalError::Cache)?
    {
        return Ok(value);
    }
    let value = evaluate_meta_with_context(expr, context, limits)?;
    store_meta_evaluation_in(root, expr, context, limits, &value)
        .map_err(MetaCachedEvalError::Cache)?;
    Ok(value)
}

/// Evaluate a pure meta expression through the shared cache root, falling back
/// to uncached evaluation when caching is disabled (D480).
pub fn evaluate_cached_meta_with_context(
    expr: &MetaExpr,
    context: &MetaContext<'_>,
    limits: MetaLimits,
) -> Result<MetaValue, MetaCachedEvalError> {
    let Some(root) = crate::driver::cache_root().map_err(MetaCachedEvalError::Cache)? else {
        return evaluate_meta_with_context(expr, context, limits).map_err(Into::into);
    };
    evaluate_cached_meta_with_context_in(&root, expr, context, limits)
}

/// Evaluate a pure meta expression through the shared cache root while
/// reporting whether caching was disabled (`None`), hit (`Some(true)`), or
/// missed and stored (`Some(false)`) (D544).
pub fn evaluate_cached_meta_with_context_status(
    expr: &MetaExpr,
    context: &MetaContext<'_>,
    limits: MetaLimits,
) -> Result<(MetaValue, Option<bool>), MetaCachedEvalError> {
    let Some(root) = crate::driver::cache_root().map_err(MetaCachedEvalError::Cache)? else {
        let value = evaluate_meta_with_context(expr, context, limits)?;
        return Ok((value, None));
    };
    if let Some(value) = load_meta_evaluation_from(&root, expr, context, limits)
        .map_err(MetaCachedEvalError::Cache)?
    {
        return Ok((value, Some(true)));
    }
    let value = evaluate_meta_with_context(expr, context, limits)?;
    store_meta_evaluation_in(&root, expr, context, limits, &value)
        .map_err(MetaCachedEvalError::Cache)?;
    Ok((value, Some(false)))
}

/// Evaluate a pure meta expression with default context through the shared
/// cache root (D480).
pub fn evaluate_cached_meta(
    expr: &MetaExpr,
    limits: MetaLimits,
) -> Result<MetaValue, MetaCachedEvalError> {
    let context = MetaContext::default();
    evaluate_cached_meta_with_context(expr, &context, limits)
}

fn expansion_value(expansion: &MetaExpansion) -> CanonicalValue {
    let syntax = &expansion.syntax;
    let (provenance, expansion_id) = match syntax.provenance {
        MetaSyntaxProvenance::DefinitionSite => ("definition_site", -1),
        MetaSyntaxProvenance::CallSite => ("call_site", -1),
        MetaSyntaxProvenance::Expansion(id) => ("expansion", i64::try_from(id).unwrap_or(i64::MAX)),
    };
    let binders = syntax
        .binders
        .iter()
        .map(|binder| {
            let origin = match binder.origin {
                MetaBinderOrigin::DefinitionSite => "definition_site",
                MetaBinderOrigin::CallSite => "call_site",
            };
            CanonicalValue::record([
                ("name", CanonicalValue::Text(binder.name.clone())),
                ("origin", CanonicalValue::Text(origin.to_string())),
            ])
        })
        .collect();
    CanonicalValue::record([
        (
            "position",
            CanonicalValue::Text(expansion.position.as_str().to_string()),
        ),
        (
            "kind",
            CanonicalValue::Text(syntax.kind.as_str().to_string()),
        ),
        ("provenance", CanonicalValue::Text(provenance.to_string())),
        ("expansion_id", CanonicalValue::Int(expansion_id)),
        ("binders", CanonicalValue::List(binders)),
        (
            "spans",
            CanonicalValue::List(syntax.spans.iter().map(|span| span_value(*span)).collect()),
        ),
    ])
}

/// A pure meta value over scalars, lists, tuples, records, and syntax values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaValue {
    Int(i64),
    Bool(bool),
    Str(String),
    List(Vec<MetaValue>),
    Tuple(Vec<MetaValue>),
    Record(Vec<(String, MetaValue)>),
    Syntax(Box<MetaSyntax>),
}

impl MetaValue {
    /// Deterministic cell accounting used by `MetaLimits::memory_cells`.
    pub fn cell_count(&self) -> u64 {
        match self {
            MetaValue::Int(_) | MetaValue::Bool(_) => 1,
            MetaValue::Str(value) => 1 + value.chars().count() as u64,
            MetaValue::List(items) | MetaValue::Tuple(items) => items
                .iter()
                .fold(1u64, |total, item| total.saturating_add(item.cell_count())),
            MetaValue::Record(fields) => fields.iter().fold(1u64, |total, (_, value)| {
                total.saturating_add(value.cell_count())
            }),
            MetaValue::Syntax(syntax) => 2u64
                .saturating_add(syntax.binders.len() as u64)
                .saturating_add(syntax.spans.len() as u64),
        }
    }

    /// Deterministic node accounting used by `MetaLimits::output_nodes`.
    pub fn node_count(&self) -> u64 {
        match self {
            MetaValue::Int(_) | MetaValue::Bool(_) | MetaValue::Str(_) => 1,
            MetaValue::List(items) | MetaValue::Tuple(items) => items
                .iter()
                .fold(1u64, |total, item| total.saturating_add(item.node_count())),
            MetaValue::Record(fields) => fields.iter().fold(1u64, |total, (_, value)| {
                total.saturating_add(value.node_count())
            }),
            MetaValue::Syntax(syntax) => 1u64
                .saturating_add(syntax.binders.len() as u64)
                .saturating_add(syntax.spans.len() as u64),
        }
    }
}

/// Deterministic failure decoding a canonical meta value (D475).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaValueDecodeError {
    Canonical(CanonicalDecodeError),
    Structure(String),
}

impl MetaValueDecodeError {
    pub fn render(&self) -> String {
        match self {
            MetaValueDecodeError::Canonical(error) => error.render(),
            MetaValueDecodeError::Structure(message) => {
                format!("meta value decode error: {message}")
            }
        }
    }
}

fn value_structure(message: impl Into<String>) -> MetaValueDecodeError {
    MetaValueDecodeError::Structure(message.into())
}

fn meta_value_canonical(value: &MetaValue) -> CanonicalValue {
    match value {
        MetaValue::Int(int) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("int".to_string())),
            ("value", CanonicalValue::Int(*int)),
        ]),
        MetaValue::Bool(flag) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("bool".to_string())),
            ("value", CanonicalValue::Bool(*flag)),
        ]),
        MetaValue::Str(text) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("str".to_string())),
            ("value", CanonicalValue::Text(text.clone())),
        ]),
        MetaValue::List(items) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("list".to_string())),
            (
                "values",
                CanonicalValue::List(items.iter().map(meta_value_canonical).collect()),
            ),
        ]),
        MetaValue::Tuple(items) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("tuple".to_string())),
            (
                "values",
                CanonicalValue::List(items.iter().map(meta_value_canonical).collect()),
            ),
        ]),
        MetaValue::Record(fields) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("record".to_string())),
            (
                "fields",
                CanonicalValue::List(
                    fields
                        .iter()
                        .map(|(name, value)| {
                            CanonicalValue::record([
                                ("name", CanonicalValue::Text(name.clone())),
                                ("value", meta_value_canonical(value)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]),
        MetaValue::Syntax(syntax) => {
            let (provenance, expansion_id) = match syntax.provenance {
                MetaSyntaxProvenance::DefinitionSite => ("definition_site", -1),
                MetaSyntaxProvenance::CallSite => ("call_site", -1),
                MetaSyntaxProvenance::Expansion(id) => {
                    ("expansion", i64::try_from(id).unwrap_or(i64::MAX))
                }
            };
            let binders = syntax
                .binders
                .iter()
                .map(|binder| {
                    let origin = match binder.origin {
                        MetaBinderOrigin::DefinitionSite => "definition_site",
                        MetaBinderOrigin::CallSite => "call_site",
                    };
                    CanonicalValue::record([
                        ("name", CanonicalValue::Text(binder.name.clone())),
                        ("origin", CanonicalValue::Text(origin.to_string())),
                    ])
                })
                .collect();
            CanonicalValue::record([
                ("kind", CanonicalValue::Text("syntax".to_string())),
                (
                    "syntax_kind",
                    CanonicalValue::Text(syntax.kind.as_str().to_string()),
                ),
                ("provenance", CanonicalValue::Text(provenance.to_string())),
                ("expansion_id", CanonicalValue::Int(expansion_id)),
                ("binders", CanonicalValue::List(binders)),
                (
                    "spans",
                    CanonicalValue::List(
                        syntax.spans.iter().map(|span| span_value(*span)).collect(),
                    ),
                ),
            ])
        }
    }
}

fn value_expect_fields<'a>(
    value: &'a CanonicalValue,
    what: &str,
    expected: &[&str],
) -> Result<&'a [(String, CanonicalValue)], MetaValueDecodeError> {
    let CanonicalValue::Record(fields) = value else {
        return Err(value_structure(format!("{what} must be a record")));
    };
    if fields.len() != expected.len() {
        return Err(value_structure(format!(
            "{what}: expected {} fields, found {}",
            expected.len(),
            fields.len()
        )));
    }
    for (index, name) in expected.iter().enumerate() {
        if fields[index].0 != *name {
            return Err(value_structure(format!(
                "{what}: expected field `{name}` at index {index}, found `{}`",
                fields[index].0
            )));
        }
    }
    Ok(fields)
}

fn value_expect_text(value: &CanonicalValue, field: &str) -> Result<String, MetaValueDecodeError> {
    match value {
        CanonicalValue::Text(text) => Ok(text.clone()),
        _ => Err(value_structure(format!("field `{field}` must be text"))),
    }
}

fn value_expect_int(value: &CanonicalValue, field: &str) -> Result<i64, MetaValueDecodeError> {
    match value {
        CanonicalValue::Int(int) => Ok(*int),
        _ => Err(value_structure(format!(
            "field `{field}` must be an integer"
        ))),
    }
}

fn value_expect_list<'a>(
    value: &'a CanonicalValue,
    field: &str,
) -> Result<&'a [CanonicalValue], MetaValueDecodeError> {
    match value {
        CanonicalValue::List(items) => Ok(items),
        _ => Err(value_structure(format!("field `{field}` must be a list"))),
    }
}

fn decode_value_syntax_kind(text: &str) -> Result<MetaSyntaxKind, MetaValueDecodeError> {
    match text {
        "decl" => Ok(MetaSyntaxKind::Decl),
        "field" => Ok(MetaSyntaxKind::Field),
        "variant" => Ok(MetaSyntaxKind::Variant),
        "method" => Ok(MetaSyntaxKind::Method),
        "expr" => Ok(MetaSyntaxKind::Expr),
        "type" => Ok(MetaSyntaxKind::Type),
        other => Err(value_structure(format!("unknown syntax kind `{other}`"))),
    }
}

fn decode_value_binder_origin(text: &str) -> Result<MetaBinderOrigin, MetaValueDecodeError> {
    match text {
        "definition_site" => Ok(MetaBinderOrigin::DefinitionSite),
        "call_site" => Ok(MetaBinderOrigin::CallSite),
        other => Err(value_structure(format!("unknown binder origin `{other}`"))),
    }
}

fn decode_value_span(value: &CanonicalValue) -> Result<Span, MetaValueDecodeError> {
    let fields = value_expect_fields(value, "span", &["source", "line", "col"])?;
    let source = value_expect_int(&fields[0].1, "source")?;
    let line = value_expect_int(&fields[1].1, "line")?;
    let col = value_expect_int(&fields[2].1, "col")?;
    let convert = |value: i64, field: &str| {
        u32::try_from(value)
            .map_err(|_| value_structure(format!("span field `{field}` is out of range")))
    };
    Ok(Span {
        source: convert(source, "source")?,
        line: convert(line, "line")?,
        col: convert(col, "col")?,
    })
}

fn decode_value_canonical(value: &CanonicalValue) -> Result<MetaValue, MetaValueDecodeError> {
    let tag = match value {
        CanonicalValue::Record(fields) => match fields.first() {
            Some((name, CanonicalValue::Text(tag))) if name == "kind" => tag.as_str(),
            _ => {
                return Err(value_structure(
                    "value record must start with a `kind` text field",
                ));
            }
        },
        _ => return Err(value_structure("canonical value must be a record")),
    };
    match tag {
        "int" => {
            let fields = value_expect_fields(value, "int", &["kind", "value"])?;
            Ok(MetaValue::Int(value_expect_int(&fields[1].1, "value")?))
        }
        "bool" => {
            let fields = value_expect_fields(value, "bool", &["kind", "value"])?;
            match &fields[1].1 {
                CanonicalValue::Bool(flag) => Ok(MetaValue::Bool(*flag)),
                _ => Err(value_structure("field `value` must be a bool")),
            }
        }
        "str" => {
            let fields = value_expect_fields(value, "str", &["kind", "value"])?;
            Ok(MetaValue::Str(value_expect_text(&fields[1].1, "value")?))
        }
        "list" => {
            let fields = value_expect_fields(value, "list", &["kind", "values"])?;
            let mut items = Vec::new();
            for item in value_expect_list(&fields[1].1, "values")? {
                items.push(decode_value_canonical(item)?);
            }
            Ok(MetaValue::List(items))
        }
        "tuple" => {
            let fields = value_expect_fields(value, "tuple", &["kind", "values"])?;
            let mut items = Vec::new();
            for item in value_expect_list(&fields[1].1, "values")? {
                items.push(decode_value_canonical(item)?);
            }
            Ok(MetaValue::Tuple(items))
        }
        "record" => {
            let fields = value_expect_fields(value, "record", &["kind", "fields"])?;
            let mut out = Vec::new();
            for field in value_expect_list(&fields[1].1, "fields")? {
                let parts = value_expect_fields(field, "record field", &["name", "value"])?;
                out.push((
                    value_expect_text(&parts[0].1, "name")?,
                    decode_value_canonical(&parts[1].1)?,
                ));
            }
            Ok(MetaValue::Record(out))
        }
        "syntax" => {
            let fields = value_expect_fields(
                value,
                "syntax",
                &[
                    "kind",
                    "syntax_kind",
                    "provenance",
                    "expansion_id",
                    "binders",
                    "spans",
                ],
            )?;
            let syntax_kind =
                decode_value_syntax_kind(&value_expect_text(&fields[1].1, "syntax_kind")?)?;
            let provenance_text = value_expect_text(&fields[2].1, "provenance")?;
            let expansion_id = value_expect_int(&fields[3].1, "expansion_id")?;
            let provenance = match provenance_text.as_str() {
                "definition_site" => {
                    if expansion_id != -1 {
                        return Err(value_structure(
                            "non-expansion provenance must use expansion_id -1",
                        ));
                    }
                    MetaSyntaxProvenance::DefinitionSite
                }
                "call_site" => {
                    if expansion_id != -1 {
                        return Err(value_structure(
                            "non-expansion provenance must use expansion_id -1",
                        ));
                    }
                    MetaSyntaxProvenance::CallSite
                }
                "expansion" => {
                    if expansion_id < 0 {
                        return Err(value_structure(
                            "expansion provenance requires a non-negative expansion_id",
                        ));
                    }
                    MetaSyntaxProvenance::Expansion(expansion_id as u64)
                }
                other => return Err(value_structure(format!("unknown provenance `{other}`"))),
            };
            let mut binders = Vec::new();
            for binder in value_expect_list(&fields[4].1, "binders")? {
                let parts = value_expect_fields(binder, "binder", &["name", "origin"])?;
                binders.push(MetaSyntaxBinder {
                    name: value_expect_text(&parts[0].1, "name")?,
                    origin: decode_value_binder_origin(&value_expect_text(&parts[1].1, "origin")?)?,
                });
            }
            let mut spans = Vec::new();
            for span in value_expect_list(&fields[5].1, "spans")? {
                spans.push(decode_value_span(span)?);
            }
            Ok(MetaValue::Syntax(Box::new(MetaSyntax {
                kind: syntax_kind,
                provenance,
                binders,
                spans,
            })))
        }
        other => Err(value_structure(format!("unknown value kind `{other}`"))),
    }
}

/// Deterministic failure decoding a canonical reflection schema (D482).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReflectionSchemaDecodeError {
    Canonical(CanonicalDecodeError),
    Structure(String),
}

impl ReflectionSchemaDecodeError {
    pub fn render(&self) -> String {
        match self {
            ReflectionSchemaDecodeError::Canonical(error) => error.render(),
            ReflectionSchemaDecodeError::Structure(message) => {
                format!("reflection schema decode error: {message}")
            }
        }
    }
}

impl From<MetaValueDecodeError> for ReflectionSchemaDecodeError {
    fn from(error: MetaValueDecodeError) -> Self {
        match error {
            MetaValueDecodeError::Canonical(error) => ReflectionSchemaDecodeError::Canonical(error),
            MetaValueDecodeError::Structure(message) => {
                ReflectionSchemaDecodeError::Structure(message)
            }
        }
    }
}

fn schema_structure(message: impl Into<String>) -> ReflectionSchemaDecodeError {
    ReflectionSchemaDecodeError::Structure(message.into())
}

fn schema_expect_bool(
    value: &CanonicalValue,
    field: &str,
) -> Result<bool, ReflectionSchemaDecodeError> {
    match value {
        CanonicalValue::Bool(flag) => Ok(*flag),
        _ => Err(schema_structure(format!("field `{field}` must be a bool"))),
    }
}

fn schema_text_list(
    value: &CanonicalValue,
    field: &str,
) -> Result<Vec<String>, ReflectionSchemaDecodeError> {
    let mut items = Vec::new();
    for item in value_expect_list(value, field)? {
        items.push(value_expect_text(item, field)?);
    }
    Ok(items)
}

fn schema_optional_text(
    value: &CanonicalValue,
    field: &str,
) -> Result<Option<String>, ReflectionSchemaDecodeError> {
    let text = value_expect_text(value, field)?;
    Ok(if text.is_empty() { None } else { Some(text) })
}

fn schema_params(
    value: &CanonicalValue,
    field: &str,
) -> Result<Vec<(String, String)>, ReflectionSchemaDecodeError> {
    let mut params = Vec::new();
    for item in value_expect_list(value, field)? {
        let parts = value_expect_fields(item, "parameter", &["name", "ty"])?;
        params.push((
            value_expect_text(&parts[0].1, "name")?,
            value_expect_text(&parts[1].1, "ty")?,
        ));
    }
    Ok(params)
}

fn schema_attrs(value: &CanonicalValue) -> Result<Vec<AttrInfo>, ReflectionSchemaDecodeError> {
    let mut attributes = Vec::new();
    for item in value_expect_list(value, "attributes")? {
        let parts = value_expect_fields(item, "attribute", &["name", "args", "span"])?;
        attributes.push(AttrInfo {
            name: value_expect_text(&parts[0].1, "name")?,
            args: schema_text_list(&parts[1].1, "args")?,
            span: decode_value_span(&parts[2].1)?,
        });
    }
    Ok(attributes)
}

fn schema_decl_kind(text: &str) -> Result<DeclKind, ReflectionSchemaDecodeError> {
    match text {
        "const" => Ok(DeclKind::Const),
        "function" => Ok(DeclKind::Function),
        "struct" => Ok(DeclKind::Struct),
        "enum" => Ok(DeclKind::Enum),
        "trait" => Ok(DeclKind::Trait),
        "impl" => Ok(DeclKind::Impl),
        "test" => Ok(DeclKind::Test),
        other => Err(schema_structure(format!(
            "unknown declaration kind `{other}`"
        ))),
    }
}

fn schema_decl_info(value: &CanonicalValue) -> Result<DeclInfo, ReflectionSchemaDecodeError> {
    let fields = value_expect_fields(
        value,
        "declaration",
        &[
            "kind",
            "name",
            "visible",
            "type_params",
            "params",
            "ret",
            "ty",
            "impl_trait",
            "impl_target",
            "fields",
            "variants",
            "methods",
            "attributes",
            "span",
        ],
    )?;
    let mut decl_fields = Vec::new();
    for item in value_expect_list(&fields[9].1, "fields")? {
        let parts = value_expect_fields(
            item,
            "field",
            &["name", "ty", "visible", "attributes", "span"],
        )?;
        decl_fields.push(FieldInfo {
            name: value_expect_text(&parts[0].1, "name")?,
            ty: value_expect_text(&parts[1].1, "ty")?,
            visible: schema_expect_bool(&parts[2].1, "visible")?,
            attributes: schema_attrs(&parts[3].1)?,
            span: decode_value_span(&parts[4].1)?,
        });
    }
    let mut variants = Vec::new();
    for item in value_expect_list(&fields[10].1, "variants")? {
        let parts =
            value_expect_fields(item, "variant", &["name", "fields", "attributes", "span"])?;
        variants.push(VariantInfo {
            name: value_expect_text(&parts[0].1, "name")?,
            fields: schema_text_list(&parts[1].1, "fields")?,
            attributes: schema_attrs(&parts[2].1)?,
            span: decode_value_span(&parts[3].1)?,
        });
    }
    let mut methods = Vec::new();
    for item in value_expect_list(&fields[11].1, "methods")? {
        let parts = value_expect_fields(
            item,
            "method",
            &["name", "type_params", "params", "ret", "attributes", "span"],
        )?;
        methods.push(MethodInfo {
            name: value_expect_text(&parts[0].1, "name")?,
            type_params: schema_text_list(&parts[1].1, "type_params")?,
            params: schema_params(&parts[2].1, "params")?,
            ret: schema_optional_text(&parts[3].1, "ret")?,
            attributes: schema_attrs(&parts[4].1)?,
            span: decode_value_span(&parts[5].1)?,
        });
    }
    Ok(DeclInfo {
        kind: schema_decl_kind(&value_expect_text(&fields[0].1, "kind")?)?,
        name: value_expect_text(&fields[1].1, "name")?,
        visible: schema_expect_bool(&fields[2].1, "visible")?,
        type_params: schema_text_list(&fields[3].1, "type_params")?,
        params: schema_params(&fields[4].1, "params")?,
        ret: schema_optional_text(&fields[5].1, "ret")?,
        ty: schema_optional_text(&fields[6].1, "ty")?,
        impl_trait: schema_optional_text(&fields[7].1, "impl_trait")?,
        impl_target: schema_optional_text(&fields[8].1, "impl_target")?,
        fields: decl_fields,
        variants,
        methods,
        attributes: schema_attrs(&fields[12].1)?,
        span: decode_value_span(&fields[13].1)?,
    })
}

fn decode_reflection_schema_canonical(
    value: &CanonicalValue,
) -> Result<ReflectionSchema, ReflectionSchemaDecodeError> {
    let fields = value_expect_fields(
        value,
        "reflection schema record",
        &["module", "declarations"],
    )?;
    let module = schema_optional_text(&fields[0].1, "module")?;
    let mut declarations = Vec::new();
    for item in value_expect_list(&fields[1].1, "declarations")? {
        declarations.push(schema_decl_info(item)?);
    }
    Ok(ReflectionSchema {
        module,
        declarations,
    })
}

impl MetaValue {
    /// Encode as the versioned canonical meta value record (D475).
    pub fn canonical_record(&self) -> CanonicalRecord {
        CanonicalRecord::new(META_VALUE_VERSION, [("value", meta_value_canonical(self))])
    }

    /// Encode as canonical meta value text (D475).
    pub fn encode_canonical(&self) -> String {
        self.canonical_record().encode()
    }

    /// Deterministic content digest for cache-key material (D477).
    pub fn digest_hex(&self) -> String {
        self.canonical_record().digest_hex()
    }

    /// Strictly decode a canonical meta value, rejecting malformed or
    /// non-canonical encodings (D475).
    pub fn decode_canonical(text: &str) -> Result<Self, MetaValueDecodeError> {
        let record = CanonicalRecord::decode(text).map_err(MetaValueDecodeError::Canonical)?;
        if record.version != META_VALUE_VERSION {
            return Err(value_structure(format!(
                "unsupported meta value version `{}`",
                record.version
            )));
        }
        let record_value = CanonicalValue::Record(record.fields);
        let fields = value_expect_fields(&record_value, "meta value record", &["value"])?;
        let value = decode_value_canonical(&fields[0].1)?;
        if value.canonical_record().encode() != text {
            return Err(value_structure("meta value encoding is not canonical"));
        }
        Ok(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaUnaryOp {
    Neg,
    Not,
}

impl MetaUnaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            MetaUnaryOp::Neg => "-",
            MetaUnaryOp::Not => "not",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaBinaryOp {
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

impl MetaBinaryOp {
    pub fn symbol(self) -> &'static str {
        match self {
            MetaBinaryOp::Add => "+",
            MetaBinaryOp::Sub => "-",
            MetaBinaryOp::Mul => "*",
            MetaBinaryOp::Div => "/",
            MetaBinaryOp::Mod => "%",
            MetaBinaryOp::Eq => "==",
            MetaBinaryOp::Ne => "!=",
            MetaBinaryOp::Lt => "<",
            MetaBinaryOp::Le => "<=",
            MetaBinaryOp::Gt => ">",
            MetaBinaryOp::Ge => ">=",
            MetaBinaryOp::And => "and",
            MetaBinaryOp::Or => "or",
        }
    }
}

/// Declaration-metadata query capabilities for the pure meta evaluator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MetaCapabilities {
    /// Allow metadata queries to observe non-`pub` declarations.
    pub private_declarations: bool,
}

/// Evaluation context supplying the reflection schema and capabilities.
#[derive(Clone, Copy, Debug)]
pub struct MetaContext<'a> {
    pub schema: Option<&'a ReflectionSchema>,
    pub capabilities: MetaCapabilities,
}

impl Default for MetaContext<'_> {
    fn default() -> Self {
        MetaContext {
            schema: None,
            capabilities: MetaCapabilities::default(),
        }
    }
}

/// Closed set of declaration-metadata query fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaDeclField {
    Exists,
    Kind,
    Visible,
    FieldCount,
    VariantCount,
    MethodCount,
    AttributeCount,
    AttributeNames,
    FieldNames,
    VariantNames,
    MethodNames,
    TypeParams,
    ParamNames,
    Ret,
    Ty,
    FieldTypes,
    ParamTypes,
    ImplTrait,
    ImplTarget,
    AttributeArgs,
    VariantFieldTypes,
    MethodTypeParams,
    MethodParamNames,
    MethodParamTypes,
    MethodRets,
    Line,
    Col,
    Source,
    FieldAttributeNames,
    FieldAttributeArgs,
    VariantAttributeNames,
    VariantAttributeArgs,
    MethodAttributeNames,
    MethodAttributeArgs,
    FieldLines,
    FieldCols,
    VariantLines,
    VariantCols,
    MethodLines,
    MethodCols,
}

impl MetaDeclField {
    pub fn as_str(self) -> &'static str {
        match self {
            MetaDeclField::Exists => "exists",
            MetaDeclField::Kind => "kind",
            MetaDeclField::Visible => "visible",
            MetaDeclField::FieldCount => "field_count",
            MetaDeclField::VariantCount => "variant_count",
            MetaDeclField::MethodCount => "method_count",
            MetaDeclField::AttributeCount => "attribute_count",
            MetaDeclField::AttributeNames => "attribute_names",
            MetaDeclField::FieldNames => "field_names",
            MetaDeclField::VariantNames => "variant_names",
            MetaDeclField::MethodNames => "method_names",
            MetaDeclField::TypeParams => "type_params",
            MetaDeclField::ParamNames => "param_names",
            MetaDeclField::Ret => "ret",
            MetaDeclField::Ty => "ty",
            MetaDeclField::FieldTypes => "field_types",
            MetaDeclField::ParamTypes => "param_types",
            MetaDeclField::ImplTrait => "impl_trait",
            MetaDeclField::ImplTarget => "impl_target",
            MetaDeclField::AttributeArgs => "attribute_args",
            MetaDeclField::VariantFieldTypes => "variant_field_types",
            MetaDeclField::MethodTypeParams => "method_type_params",
            MetaDeclField::MethodParamNames => "method_param_names",
            MetaDeclField::MethodParamTypes => "method_param_types",
            MetaDeclField::MethodRets => "method_rets",
            MetaDeclField::Line => "line",
            MetaDeclField::Col => "col",
            MetaDeclField::Source => "source",
            MetaDeclField::FieldAttributeNames => "field_attribute_names",
            MetaDeclField::FieldAttributeArgs => "field_attribute_args",
            MetaDeclField::VariantAttributeNames => "variant_attribute_names",
            MetaDeclField::VariantAttributeArgs => "variant_attribute_args",
            MetaDeclField::MethodAttributeNames => "method_attribute_names",
            MetaDeclField::MethodAttributeArgs => "method_attribute_args",
            MetaDeclField::FieldLines => "field_lines",
            MetaDeclField::FieldCols => "field_cols",
            MetaDeclField::VariantLines => "variant_lines",
            MetaDeclField::VariantCols => "variant_cols",
            MetaDeclField::MethodLines => "method_lines",
            MetaDeclField::MethodCols => "method_cols",
        }
    }
}

/// Closed set of pure builtins available to meta expressions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaBuiltin {
    Len,
    Abs,
    Min,
    Max,
    ToStr,
    Contains,
    Count,
    StartsWith,
    EndsWith,
    IndexOf,
    LastIndexOf,
    Replace,
    Split,
    Join,
    Trim,
    TrimStart,
    TrimEnd,
    ToLower,
    ToUpper,
    Repeat,
    IsEmpty,
    Chars,
    ParseInt,
    ParseBool,
    Range,
    Reverse,
    Slice,
    Concat,
    Sort,
    SortDesc,
    Sum,
    Product,
    Dedup,
    Keys,
    Values,
    Flatten,
    Zip,
    Clamp,
    Sign,
    Minimum,
    Maximum,
    First,
    Last,
    Take,
    Drop,
    HasKey,
    GetOr,
    MinimumIndex,
    MaximumIndex,
    SplitWhitespace,
    IsDigit,
    IsAlpha,
    IsSpace,
    IsAlnum,
    Chunks,
    Windows,
    FindAll,
    PadStart,
    PadEnd,
    Bytes,
    FromBytes,
    Compare,
    Between,
    SplitAt,
    Lines,
    At,
    RemoveAt,
    IsSorted,
    IsSortedDesc,
    RotateLeft,
    RotateRight,
    StripPrefix,
    StripSuffix,
    Enumerate,
    Transpose,
    Intersperse,
    Ord,
    Chr,
    IsLower,
    IsUpper,
    IsAscii,
    Gcd,
    Lcm,
}

impl MetaBuiltin {
    pub fn as_str(self) -> &'static str {
        match self {
            MetaBuiltin::Len => "len",
            MetaBuiltin::Abs => "abs",
            MetaBuiltin::Min => "min",
            MetaBuiltin::Max => "max",
            MetaBuiltin::ToStr => "to_str",
            MetaBuiltin::Contains => "contains",
            MetaBuiltin::Count => "count",
            MetaBuiltin::StartsWith => "starts_with",
            MetaBuiltin::EndsWith => "ends_with",
            MetaBuiltin::IndexOf => "index_of",
            MetaBuiltin::LastIndexOf => "last_index_of",
            MetaBuiltin::Replace => "replace",
            MetaBuiltin::Split => "split",
            MetaBuiltin::Join => "join",
            MetaBuiltin::Trim => "trim",
            MetaBuiltin::TrimStart => "trim_start",
            MetaBuiltin::TrimEnd => "trim_end",
            MetaBuiltin::ToLower => "to_lower",
            MetaBuiltin::ToUpper => "to_upper",
            MetaBuiltin::Repeat => "repeat",
            MetaBuiltin::IsEmpty => "is_empty",
            MetaBuiltin::Chars => "chars",
            MetaBuiltin::ParseInt => "parse_int",
            MetaBuiltin::ParseBool => "parse_bool",
            MetaBuiltin::Range => "range",
            MetaBuiltin::Reverse => "reverse",
            MetaBuiltin::Slice => "slice",
            MetaBuiltin::Concat => "concat",
            MetaBuiltin::Sort => "sort",
            MetaBuiltin::SortDesc => "sort_desc",
            MetaBuiltin::Sum => "sum",
            MetaBuiltin::Product => "product",
            MetaBuiltin::Dedup => "dedup",
            MetaBuiltin::Keys => "keys",
            MetaBuiltin::Values => "values",
            MetaBuiltin::Flatten => "flatten",
            MetaBuiltin::Zip => "zip",
            MetaBuiltin::Clamp => "clamp",
            MetaBuiltin::Sign => "sign",
            MetaBuiltin::Minimum => "minimum",
            MetaBuiltin::Maximum => "maximum",
            MetaBuiltin::First => "first",
            MetaBuiltin::Last => "last",
            MetaBuiltin::Take => "take",
            MetaBuiltin::Drop => "drop",
            MetaBuiltin::HasKey => "has_key",
            MetaBuiltin::GetOr => "get_or",
            MetaBuiltin::MinimumIndex => "minimum_index",
            MetaBuiltin::MaximumIndex => "maximum_index",
            MetaBuiltin::SplitWhitespace => "split_whitespace",
            MetaBuiltin::IsDigit => "is_digit",
            MetaBuiltin::IsAlpha => "is_alpha",
            MetaBuiltin::IsSpace => "is_space",
            MetaBuiltin::IsAlnum => "is_alnum",
            MetaBuiltin::Chunks => "chunks",
            MetaBuiltin::Windows => "windows",
            MetaBuiltin::FindAll => "find_all",
            MetaBuiltin::PadStart => "pad_start",
            MetaBuiltin::PadEnd => "pad_end",
            MetaBuiltin::Bytes => "bytes",
            MetaBuiltin::FromBytes => "from_bytes",
            MetaBuiltin::Compare => "compare",
            MetaBuiltin::Between => "between",
            MetaBuiltin::SplitAt => "split_at",
            MetaBuiltin::Lines => "lines",
            MetaBuiltin::At => "at",
            MetaBuiltin::RemoveAt => "remove_at",
            MetaBuiltin::IsSorted => "is_sorted",
            MetaBuiltin::IsSortedDesc => "is_sorted_desc",
            MetaBuiltin::RotateLeft => "rotate_left",
            MetaBuiltin::RotateRight => "rotate_right",
            MetaBuiltin::StripPrefix => "strip_prefix",
            MetaBuiltin::StripSuffix => "strip_suffix",
            MetaBuiltin::Enumerate => "enumerate",
            MetaBuiltin::Transpose => "transpose",
            MetaBuiltin::Intersperse => "intersperse",
            MetaBuiltin::Ord => "ord",
            MetaBuiltin::Chr => "chr",
            MetaBuiltin::IsLower => "is_lower",
            MetaBuiltin::IsUpper => "is_upper",
            MetaBuiltin::IsAscii => "is_ascii",
            MetaBuiltin::Gcd => "gcd",
            MetaBuiltin::Lcm => "lcm",
        }
    }

    pub fn arity(self) -> usize {
        match self {
            MetaBuiltin::Len
            | MetaBuiltin::Abs
            | MetaBuiltin::ToStr
            | MetaBuiltin::Trim
            | MetaBuiltin::TrimStart
            | MetaBuiltin::TrimEnd
            | MetaBuiltin::ToLower
            | MetaBuiltin::ToUpper
            | MetaBuiltin::IsEmpty
            | MetaBuiltin::Chars
            | MetaBuiltin::ParseInt
            | MetaBuiltin::ParseBool
            | MetaBuiltin::Reverse
            | MetaBuiltin::Sort
            | MetaBuiltin::SortDesc
            | MetaBuiltin::Sum
            | MetaBuiltin::Product
            | MetaBuiltin::Dedup
            | MetaBuiltin::Keys
            | MetaBuiltin::Values
            | MetaBuiltin::Flatten
            | MetaBuiltin::Sign
            | MetaBuiltin::Minimum
            | MetaBuiltin::Maximum
            | MetaBuiltin::MinimumIndex
            | MetaBuiltin::MaximumIndex
            | MetaBuiltin::SplitWhitespace
            | MetaBuiltin::IsDigit
            | MetaBuiltin::IsAlpha
            | MetaBuiltin::IsSpace
            | MetaBuiltin::IsAlnum
            | MetaBuiltin::Bytes
            | MetaBuiltin::FromBytes
            | MetaBuiltin::First
            | MetaBuiltin::Last
            | MetaBuiltin::Lines
            | MetaBuiltin::IsSorted
            | MetaBuiltin::IsSortedDesc
            | MetaBuiltin::Enumerate
            | MetaBuiltin::Transpose
            | MetaBuiltin::Ord
            | MetaBuiltin::Chr
            | MetaBuiltin::IsLower
            | MetaBuiltin::IsUpper
            | MetaBuiltin::IsAscii => 1,
            MetaBuiltin::Gcd | MetaBuiltin::Lcm => 2,
            MetaBuiltin::Min
            | MetaBuiltin::Max
            | MetaBuiltin::Contains
            | MetaBuiltin::Count
            | MetaBuiltin::StartsWith
            | MetaBuiltin::EndsWith
            | MetaBuiltin::IndexOf
            | MetaBuiltin::LastIndexOf
            | MetaBuiltin::Split
            | MetaBuiltin::Join
            | MetaBuiltin::Repeat
            | MetaBuiltin::Range
            | MetaBuiltin::Concat
            | MetaBuiltin::Zip
            | MetaBuiltin::Take
            | MetaBuiltin::Drop
            | MetaBuiltin::HasKey
            | MetaBuiltin::Chunks
            | MetaBuiltin::Windows
            | MetaBuiltin::FindAll
            | MetaBuiltin::Compare
            | MetaBuiltin::SplitAt
            | MetaBuiltin::At
            | MetaBuiltin::RemoveAt
            | MetaBuiltin::RotateLeft
            | MetaBuiltin::RotateRight
            | MetaBuiltin::StripPrefix
            | MetaBuiltin::StripSuffix
            | MetaBuiltin::Intersperse => 2,
            MetaBuiltin::Replace
            | MetaBuiltin::Slice
            | MetaBuiltin::Clamp
            | MetaBuiltin::GetOr
            | MetaBuiltin::PadStart
            | MetaBuiltin::PadEnd
            | MetaBuiltin::Between => 3,
        }
    }
}

fn ordering_sign(ordering: std::cmp::Ordering) -> i64 {
    match ordering {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}

/// Pure evaluator expression tree (D460/D461/D462; syntax values and
/// quote/splice are added by later C2.2 slices).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaExpr {
    Int(i64),
    Bool(bool),
    Str(String),
    List(Vec<MetaExpr>),
    Tuple(Vec<MetaExpr>),
    Record(Vec<(String, MetaExpr)>),
    Unary {
        op: MetaUnaryOp,
        expr: Box<MetaExpr>,
    },
    Binary {
        op: MetaBinaryOp,
        lhs: Box<MetaExpr>,
        rhs: Box<MetaExpr>,
    },
    If {
        cond: Box<MetaExpr>,
        then_branch: Box<MetaExpr>,
        else_branch: Box<MetaExpr>,
    },
    ListIndex {
        base: Box<MetaExpr>,
        index: Box<MetaExpr>,
    },
    TupleIndex {
        base: Box<MetaExpr>,
        index: usize,
    },
    RecordField {
        base: Box<MetaExpr>,
        field: String,
    },
    Decl {
        name: String,
        kind: Option<DeclKind>,
        field: MetaDeclField,
    },
    Builtin {
        builtin: MetaBuiltin,
        args: Vec<MetaExpr>,
    },
    Syntax(Box<MetaSyntax>),
    Splice {
        position: MetaSplicePosition,
        value: Box<MetaExpr>,
    },
    Hygiene {
        value: Box<MetaExpr>,
    },
}

impl MetaExpr {
    fn label(&self) -> String {
        match self {
            MetaExpr::Int(_) => "int".to_string(),
            MetaExpr::Bool(_) => "bool".to_string(),
            MetaExpr::Str(_) => "str".to_string(),
            MetaExpr::List(_) => "list".to_string(),
            MetaExpr::Tuple(_) => "tuple".to_string(),
            MetaExpr::Record(_) => "record".to_string(),
            MetaExpr::Unary { op, .. } => format!("unary {}", op.symbol()),
            MetaExpr::Binary { op, .. } => format!("binary {}", op.symbol()),
            MetaExpr::If { .. } => "if".to_string(),
            MetaExpr::ListIndex { .. } => "list_index".to_string(),
            MetaExpr::TupleIndex { .. } => "tuple_index".to_string(),
            MetaExpr::RecordField { .. } => "record_field".to_string(),
            MetaExpr::Decl { .. } => "decl_query".to_string(),
            MetaExpr::Builtin { builtin, .. } => format!("builtin {}", builtin.as_str()),
            MetaExpr::Syntax(_) => "syntax".to_string(),
            MetaExpr::Splice { position, .. } => format!("splice {}", position.as_str()),
            MetaExpr::Hygiene { .. } => "hygiene".to_string(),
        }
    }
}

/// Deterministic failure decoding a canonical meta expression (D479).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaExprDecodeError {
    Canonical(CanonicalDecodeError),
    Structure(String),
}

impl MetaExprDecodeError {
    pub fn render(&self) -> String {
        match self {
            MetaExprDecodeError::Canonical(error) => error.render(),
            MetaExprDecodeError::Structure(message) => {
                format!("meta expression decode error: {message}")
            }
        }
    }
}

impl From<MetaValueDecodeError> for MetaExprDecodeError {
    fn from(error: MetaValueDecodeError) -> Self {
        match error {
            MetaValueDecodeError::Canonical(error) => MetaExprDecodeError::Canonical(error),
            MetaValueDecodeError::Structure(message) => MetaExprDecodeError::Structure(message),
        }
    }
}

fn expr_structure(message: impl Into<String>) -> MetaExprDecodeError {
    MetaExprDecodeError::Structure(message.into())
}

fn meta_expr_canonical(expr: &MetaExpr) -> CanonicalValue {
    match expr {
        MetaExpr::Int(int) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("int".to_string())),
            ("value", CanonicalValue::Int(*int)),
        ]),
        MetaExpr::Bool(flag) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("bool".to_string())),
            ("value", CanonicalValue::Bool(*flag)),
        ]),
        MetaExpr::Str(text) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("str".to_string())),
            ("value", CanonicalValue::Text(text.clone())),
        ]),
        MetaExpr::List(exprs) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("list".to_string())),
            (
                "items",
                CanonicalValue::List(exprs.iter().map(meta_expr_canonical).collect()),
            ),
        ]),
        MetaExpr::Tuple(exprs) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("tuple".to_string())),
            (
                "items",
                CanonicalValue::List(exprs.iter().map(meta_expr_canonical).collect()),
            ),
        ]),
        MetaExpr::Record(fields) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("record".to_string())),
            (
                "fields",
                CanonicalValue::List(
                    fields
                        .iter()
                        .map(|(name, expr)| {
                            CanonicalValue::record([
                                ("name", CanonicalValue::Text(name.clone())),
                                ("expr", meta_expr_canonical(expr)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]),
        MetaExpr::Unary { op, expr } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("unary".to_string())),
            ("op", CanonicalValue::Text(op.symbol().to_string())),
            ("expr", meta_expr_canonical(expr)),
        ]),
        MetaExpr::Binary { op, lhs, rhs } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("binary".to_string())),
            ("op", CanonicalValue::Text(op.symbol().to_string())),
            ("lhs", meta_expr_canonical(lhs)),
            ("rhs", meta_expr_canonical(rhs)),
        ]),
        MetaExpr::If {
            cond,
            then_branch,
            else_branch,
        } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("if".to_string())),
            ("cond", meta_expr_canonical(cond)),
            ("then", meta_expr_canonical(then_branch)),
            ("else", meta_expr_canonical(else_branch)),
        ]),
        MetaExpr::ListIndex { base, index } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("list_index".to_string())),
            ("base", meta_expr_canonical(base)),
            ("index", meta_expr_canonical(index)),
        ]),
        MetaExpr::TupleIndex { base, index } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("tuple_index".to_string())),
            ("base", meta_expr_canonical(base)),
            ("index", CanonicalValue::Text(index.to_string())),
        ]),
        MetaExpr::RecordField { base, field } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("record_field".to_string())),
            ("base", meta_expr_canonical(base)),
            ("field", CanonicalValue::Text(field.clone())),
        ]),
        MetaExpr::Decl { name, kind, field } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("decl".to_string())),
            ("name", CanonicalValue::Text(name.clone())),
            (
                "decl_kind",
                CanonicalValue::Text(kind.map(DeclKind::as_str).unwrap_or("").to_string()),
            ),
            ("field", CanonicalValue::Text(field.as_str().to_string())),
        ]),
        MetaExpr::Builtin { builtin, args } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("builtin".to_string())),
            (
                "builtin",
                CanonicalValue::Text(builtin.as_str().to_string()),
            ),
            (
                "args",
                CanonicalValue::List(args.iter().map(meta_expr_canonical).collect()),
            ),
        ]),
        MetaExpr::Syntax(syntax) => CanonicalValue::record([
            ("kind", CanonicalValue::Text("syntax".to_string())),
            (
                "syntax",
                meta_value_canonical(&MetaValue::Syntax(syntax.clone())),
            ),
        ]),
        MetaExpr::Splice { position, value } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("splice".to_string())),
            (
                "position",
                CanonicalValue::Text(position.as_str().to_string()),
            ),
            ("value", meta_expr_canonical(value)),
        ]),
        MetaExpr::Hygiene { value } => CanonicalValue::record([
            ("kind", CanonicalValue::Text("hygiene".to_string())),
            ("value", meta_expr_canonical(value)),
        ]),
    }
}

fn decode_meta_decl_kind(text: &str) -> Result<DeclKind, MetaExprDecodeError> {
    match text {
        "const" => Ok(DeclKind::Const),
        "function" => Ok(DeclKind::Function),
        "struct" => Ok(DeclKind::Struct),
        "enum" => Ok(DeclKind::Enum),
        "trait" => Ok(DeclKind::Trait),
        "impl" => Ok(DeclKind::Impl),
        "test" => Ok(DeclKind::Test),
        other => Err(expr_structure(format!(
            "unknown declaration kind `{other}`"
        ))),
    }
}

fn decode_meta_decl_field(text: &str) -> Result<MetaDeclField, MetaExprDecodeError> {
    match text {
        "exists" => Ok(MetaDeclField::Exists),
        "kind" => Ok(MetaDeclField::Kind),
        "visible" => Ok(MetaDeclField::Visible),
        "field_count" => Ok(MetaDeclField::FieldCount),
        "variant_count" => Ok(MetaDeclField::VariantCount),
        "method_count" => Ok(MetaDeclField::MethodCount),
        "attribute_count" => Ok(MetaDeclField::AttributeCount),
        "attribute_names" => Ok(MetaDeclField::AttributeNames),
        "field_names" => Ok(MetaDeclField::FieldNames),
        "variant_names" => Ok(MetaDeclField::VariantNames),
        "method_names" => Ok(MetaDeclField::MethodNames),
        "type_params" => Ok(MetaDeclField::TypeParams),
        "param_names" => Ok(MetaDeclField::ParamNames),
        "ret" => Ok(MetaDeclField::Ret),
        "ty" => Ok(MetaDeclField::Ty),
        "field_types" => Ok(MetaDeclField::FieldTypes),
        "param_types" => Ok(MetaDeclField::ParamTypes),
        "impl_trait" => Ok(MetaDeclField::ImplTrait),
        "impl_target" => Ok(MetaDeclField::ImplTarget),
        "attribute_args" => Ok(MetaDeclField::AttributeArgs),
        "variant_field_types" => Ok(MetaDeclField::VariantFieldTypes),
        "method_type_params" => Ok(MetaDeclField::MethodTypeParams),
        "method_param_names" => Ok(MetaDeclField::MethodParamNames),
        "method_param_types" => Ok(MetaDeclField::MethodParamTypes),
        "method_rets" => Ok(MetaDeclField::MethodRets),
        "line" => Ok(MetaDeclField::Line),
        "col" => Ok(MetaDeclField::Col),
        "source" => Ok(MetaDeclField::Source),
        "field_attribute_names" => Ok(MetaDeclField::FieldAttributeNames),
        "field_attribute_args" => Ok(MetaDeclField::FieldAttributeArgs),
        "variant_attribute_names" => Ok(MetaDeclField::VariantAttributeNames),
        "variant_attribute_args" => Ok(MetaDeclField::VariantAttributeArgs),
        "method_attribute_names" => Ok(MetaDeclField::MethodAttributeNames),
        "method_attribute_args" => Ok(MetaDeclField::MethodAttributeArgs),
        "field_lines" => Ok(MetaDeclField::FieldLines),
        "field_cols" => Ok(MetaDeclField::FieldCols),
        "variant_lines" => Ok(MetaDeclField::VariantLines),
        "variant_cols" => Ok(MetaDeclField::VariantCols),
        "method_lines" => Ok(MetaDeclField::MethodLines),
        "method_cols" => Ok(MetaDeclField::MethodCols),
        other => Err(expr_structure(format!(
            "unknown declaration field `{other}`"
        ))),
    }
}

fn decode_meta_builtin(text: &str) -> Result<MetaBuiltin, MetaExprDecodeError> {
    match text {
        "len" => Ok(MetaBuiltin::Len),
        "abs" => Ok(MetaBuiltin::Abs),
        "min" => Ok(MetaBuiltin::Min),
        "max" => Ok(MetaBuiltin::Max),
        "to_str" => Ok(MetaBuiltin::ToStr),
        "contains" => Ok(MetaBuiltin::Contains),
        "count" => Ok(MetaBuiltin::Count),
        "starts_with" => Ok(MetaBuiltin::StartsWith),
        "ends_with" => Ok(MetaBuiltin::EndsWith),
        "index_of" => Ok(MetaBuiltin::IndexOf),
        "last_index_of" => Ok(MetaBuiltin::LastIndexOf),
        "replace" => Ok(MetaBuiltin::Replace),
        "split" => Ok(MetaBuiltin::Split),
        "join" => Ok(MetaBuiltin::Join),
        "trim" => Ok(MetaBuiltin::Trim),
        "trim_start" => Ok(MetaBuiltin::TrimStart),
        "trim_end" => Ok(MetaBuiltin::TrimEnd),
        "to_lower" => Ok(MetaBuiltin::ToLower),
        "to_upper" => Ok(MetaBuiltin::ToUpper),
        "repeat" => Ok(MetaBuiltin::Repeat),
        "is_empty" => Ok(MetaBuiltin::IsEmpty),
        "chars" => Ok(MetaBuiltin::Chars),
        "parse_int" => Ok(MetaBuiltin::ParseInt),
        "parse_bool" => Ok(MetaBuiltin::ParseBool),
        "range" => Ok(MetaBuiltin::Range),
        "reverse" => Ok(MetaBuiltin::Reverse),
        "slice" => Ok(MetaBuiltin::Slice),
        "concat" => Ok(MetaBuiltin::Concat),
        "sort" => Ok(MetaBuiltin::Sort),
        "sort_desc" => Ok(MetaBuiltin::SortDesc),
        "sum" => Ok(MetaBuiltin::Sum),
        "product" => Ok(MetaBuiltin::Product),
        "dedup" => Ok(MetaBuiltin::Dedup),
        "keys" => Ok(MetaBuiltin::Keys),
        "values" => Ok(MetaBuiltin::Values),
        "flatten" => Ok(MetaBuiltin::Flatten),
        "zip" => Ok(MetaBuiltin::Zip),
        "clamp" => Ok(MetaBuiltin::Clamp),
        "sign" => Ok(MetaBuiltin::Sign),
        "minimum" => Ok(MetaBuiltin::Minimum),
        "maximum" => Ok(MetaBuiltin::Maximum),
        "first" => Ok(MetaBuiltin::First),
        "last" => Ok(MetaBuiltin::Last),
        "take" => Ok(MetaBuiltin::Take),
        "drop" => Ok(MetaBuiltin::Drop),
        "has_key" => Ok(MetaBuiltin::HasKey),
        "get_or" => Ok(MetaBuiltin::GetOr),
        "minimum_index" => Ok(MetaBuiltin::MinimumIndex),
        "maximum_index" => Ok(MetaBuiltin::MaximumIndex),
        "split_whitespace" => Ok(MetaBuiltin::SplitWhitespace),
        "is_digit" => Ok(MetaBuiltin::IsDigit),
        "is_alpha" => Ok(MetaBuiltin::IsAlpha),
        "is_space" => Ok(MetaBuiltin::IsSpace),
        "is_alnum" => Ok(MetaBuiltin::IsAlnum),
        "chunks" => Ok(MetaBuiltin::Chunks),
        "windows" => Ok(MetaBuiltin::Windows),
        "find_all" => Ok(MetaBuiltin::FindAll),
        "pad_start" => Ok(MetaBuiltin::PadStart),
        "pad_end" => Ok(MetaBuiltin::PadEnd),
        "bytes" => Ok(MetaBuiltin::Bytes),
        "from_bytes" => Ok(MetaBuiltin::FromBytes),
        "compare" => Ok(MetaBuiltin::Compare),
        "between" => Ok(MetaBuiltin::Between),
        "split_at" => Ok(MetaBuiltin::SplitAt),
        "lines" => Ok(MetaBuiltin::Lines),
        "at" => Ok(MetaBuiltin::At),
        "remove_at" => Ok(MetaBuiltin::RemoveAt),
        "rotate_left" => Ok(MetaBuiltin::RotateLeft),
        "rotate_right" => Ok(MetaBuiltin::RotateRight),
        "strip_prefix" => Ok(MetaBuiltin::StripPrefix),
        "strip_suffix" => Ok(MetaBuiltin::StripSuffix),
        "enumerate" => Ok(MetaBuiltin::Enumerate),
        "transpose" => Ok(MetaBuiltin::Transpose),
        "intersperse" => Ok(MetaBuiltin::Intersperse),
        "ord" => Ok(MetaBuiltin::Ord),
        "chr" => Ok(MetaBuiltin::Chr),
        "is_lower" => Ok(MetaBuiltin::IsLower),
        "is_upper" => Ok(MetaBuiltin::IsUpper),
        "is_ascii" => Ok(MetaBuiltin::IsAscii),
        "gcd" => Ok(MetaBuiltin::Gcd),
        "lcm" => Ok(MetaBuiltin::Lcm),
        "is_sorted" => Ok(MetaBuiltin::IsSorted),
        "is_sorted_desc" => Ok(MetaBuiltin::IsSortedDesc),
        other => Err(expr_structure(format!("unknown builtin `{other}`"))),
    }
}

fn decode_meta_unary_op(text: &str) -> Result<MetaUnaryOp, MetaExprDecodeError> {
    match text {
        "-" => Ok(MetaUnaryOp::Neg),
        "not" => Ok(MetaUnaryOp::Not),
        other => Err(expr_structure(format!("unknown unary operator `{other}`"))),
    }
}

fn decode_meta_binary_op(text: &str) -> Result<MetaBinaryOp, MetaExprDecodeError> {
    match text {
        "+" => Ok(MetaBinaryOp::Add),
        "-" => Ok(MetaBinaryOp::Sub),
        "*" => Ok(MetaBinaryOp::Mul),
        "/" => Ok(MetaBinaryOp::Div),
        "%" => Ok(MetaBinaryOp::Mod),
        "==" => Ok(MetaBinaryOp::Eq),
        "!=" => Ok(MetaBinaryOp::Ne),
        "<" => Ok(MetaBinaryOp::Lt),
        "<=" => Ok(MetaBinaryOp::Le),
        ">" => Ok(MetaBinaryOp::Gt),
        ">=" => Ok(MetaBinaryOp::Ge),
        "and" => Ok(MetaBinaryOp::And),
        "or" => Ok(MetaBinaryOp::Or),
        other => Err(expr_structure(format!("unknown binary operator `{other}`"))),
    }
}

fn decode_meta_splice_position(text: &str) -> Result<MetaSplicePosition, MetaExprDecodeError> {
    match text {
        "decl" => Ok(MetaSplicePosition::Decl),
        "field" => Ok(MetaSplicePosition::Field),
        "variant" => Ok(MetaSplicePosition::Variant),
        "method" => Ok(MetaSplicePosition::Method),
        other => Err(expr_structure(format!("unknown splice position `{other}`"))),
    }
}

fn decode_meta_expr_canonical(value: &CanonicalValue) -> Result<MetaExpr, MetaExprDecodeError> {
    let tag = match value {
        CanonicalValue::Record(fields) => match fields.first() {
            Some((name, CanonicalValue::Text(tag))) if name == "kind" => tag.as_str(),
            _ => {
                return Err(expr_structure(
                    "expression record must start with a `kind` text field",
                ));
            }
        },
        _ => return Err(expr_structure("canonical expression must be a record")),
    };
    match tag {
        "int" => {
            let fields = value_expect_fields(value, "int expression", &["kind", "value"])?;
            Ok(MetaExpr::Int(value_expect_int(&fields[1].1, "value")?))
        }
        "bool" => {
            let fields = value_expect_fields(value, "bool expression", &["kind", "value"])?;
            match &fields[1].1 {
                CanonicalValue::Bool(flag) => Ok(MetaExpr::Bool(*flag)),
                _ => Err(expr_structure("field `value` must be a bool")),
            }
        }
        "str" => {
            let fields = value_expect_fields(value, "str expression", &["kind", "value"])?;
            Ok(MetaExpr::Str(value_expect_text(&fields[1].1, "value")?))
        }
        "list" => {
            let fields = value_expect_fields(value, "list expression", &["kind", "items"])?;
            let mut items = Vec::new();
            for item in value_expect_list(&fields[1].1, "items")? {
                items.push(decode_meta_expr_canonical(item)?);
            }
            Ok(MetaExpr::List(items))
        }
        "tuple" => {
            let fields = value_expect_fields(value, "tuple expression", &["kind", "items"])?;
            let mut items = Vec::new();
            for item in value_expect_list(&fields[1].1, "items")? {
                items.push(decode_meta_expr_canonical(item)?);
            }
            Ok(MetaExpr::Tuple(items))
        }
        "record" => {
            let fields = value_expect_fields(value, "record expression", &["kind", "fields"])?;
            let mut record_fields = Vec::new();
            for entry in value_expect_list(&fields[1].1, "fields")? {
                let parts =
                    value_expect_fields(entry, "record expression field", &["name", "expr"])?;
                record_fields.push((
                    value_expect_text(&parts[0].1, "name")?,
                    decode_meta_expr_canonical(&parts[1].1)?,
                ));
            }
            Ok(MetaExpr::Record(record_fields))
        }
        "unary" => {
            let fields = value_expect_fields(value, "unary expression", &["kind", "op", "expr"])?;
            Ok(MetaExpr::Unary {
                op: decode_meta_unary_op(&value_expect_text(&fields[1].1, "op")?)?,
                expr: Box::new(decode_meta_expr_canonical(&fields[2].1)?),
            })
        }
        "binary" => {
            let fields =
                value_expect_fields(value, "binary expression", &["kind", "op", "lhs", "rhs"])?;
            Ok(MetaExpr::Binary {
                op: decode_meta_binary_op(&value_expect_text(&fields[1].1, "op")?)?,
                lhs: Box::new(decode_meta_expr_canonical(&fields[2].1)?),
                rhs: Box::new(decode_meta_expr_canonical(&fields[3].1)?),
            })
        }
        "if" => {
            let fields =
                value_expect_fields(value, "if expression", &["kind", "cond", "then", "else"])?;
            Ok(MetaExpr::If {
                cond: Box::new(decode_meta_expr_canonical(&fields[1].1)?),
                then_branch: Box::new(decode_meta_expr_canonical(&fields[2].1)?),
                else_branch: Box::new(decode_meta_expr_canonical(&fields[3].1)?),
            })
        }
        "list_index" => {
            let fields =
                value_expect_fields(value, "list index expression", &["kind", "base", "index"])?;
            Ok(MetaExpr::ListIndex {
                base: Box::new(decode_meta_expr_canonical(&fields[1].1)?),
                index: Box::new(decode_meta_expr_canonical(&fields[2].1)?),
            })
        }
        "tuple_index" => {
            let fields =
                value_expect_fields(value, "tuple index expression", &["kind", "base", "index"])?;
            let index_text = value_expect_text(&fields[2].1, "index")?;
            let index = index_text
                .parse::<usize>()
                .map_err(|_| expr_structure(format!("invalid tuple index `{index_text}`")))?;
            Ok(MetaExpr::TupleIndex {
                base: Box::new(decode_meta_expr_canonical(&fields[1].1)?),
                index,
            })
        }
        "record_field" => {
            let fields =
                value_expect_fields(value, "record field expression", &["kind", "base", "field"])?;
            Ok(MetaExpr::RecordField {
                base: Box::new(decode_meta_expr_canonical(&fields[1].1)?),
                field: value_expect_text(&fields[2].1, "field")?,
            })
        }
        "decl" => {
            let fields = value_expect_fields(
                value,
                "decl expression",
                &["kind", "name", "decl_kind", "field"],
            )?;
            let kind_text = value_expect_text(&fields[2].1, "decl_kind")?;
            let kind = if kind_text.is_empty() {
                None
            } else {
                Some(decode_meta_decl_kind(&kind_text)?)
            };
            Ok(MetaExpr::Decl {
                name: value_expect_text(&fields[1].1, "name")?,
                kind,
                field: decode_meta_decl_field(&value_expect_text(&fields[3].1, "field")?)?,
            })
        }
        "builtin" => {
            let fields =
                value_expect_fields(value, "builtin expression", &["kind", "builtin", "args"])?;
            let builtin = decode_meta_builtin(&value_expect_text(&fields[1].1, "builtin")?)?;
            let mut args = Vec::new();
            for arg in value_expect_list(&fields[2].1, "args")? {
                args.push(decode_meta_expr_canonical(arg)?);
            }
            Ok(MetaExpr::Builtin { builtin, args })
        }
        "syntax" => {
            let fields = value_expect_fields(value, "syntax expression", &["kind", "syntax"])?;
            match decode_value_canonical(&fields[1].1)? {
                MetaValue::Syntax(syntax) => Ok(MetaExpr::Syntax(syntax)),
                _ => Err(expr_structure("field `syntax` must be a syntax value")),
            }
        }
        "splice" => {
            let fields =
                value_expect_fields(value, "splice expression", &["kind", "position", "value"])?;
            Ok(MetaExpr::Splice {
                position: decode_meta_splice_position(&value_expect_text(
                    &fields[1].1,
                    "position",
                )?)?,
                value: Box::new(decode_meta_expr_canonical(&fields[2].1)?),
            })
        }
        "hygiene" => {
            let fields = value_expect_fields(value, "hygiene expression", &["kind", "value"])?;
            Ok(MetaExpr::Hygiene {
                value: Box::new(decode_meta_expr_canonical(&fields[1].1)?),
            })
        }
        other => Err(expr_structure(format!("unknown expression kind `{other}`"))),
    }
}

impl MetaExpr {
    /// Encode as the versioned canonical meta expression record (D479).
    pub fn canonical_record(&self) -> CanonicalRecord {
        CanonicalRecord::new(META_EXPR_VERSION, [("expr", meta_expr_canonical(self))])
    }

    /// Encode as canonical meta expression text (D479).
    pub fn encode_canonical(&self) -> String {
        self.canonical_record().encode()
    }

    /// Deterministic content digest for cache-key material (D479).
    pub fn digest_hex(&self) -> String {
        self.canonical_record().digest_hex()
    }

    /// Strictly decode a canonical meta expression, rejecting malformed or
    /// non-canonical encodings (D479).
    pub fn decode_canonical(text: &str) -> Result<Self, MetaExprDecodeError> {
        let record = CanonicalRecord::decode(text).map_err(MetaExprDecodeError::Canonical)?;
        if record.version != META_EXPR_VERSION {
            return Err(expr_structure(format!(
                "unsupported meta expression version `{}`",
                record.version
            )));
        }
        let record_value = CanonicalValue::Record(record.fields);
        let fields = value_expect_fields(&record_value, "meta expression record", &["expr"])?;
        let expr = decode_meta_expr_canonical(&fields[0].1)?;
        if expr.canonical_record().encode() != text {
            return Err(expr_structure("meta expression encoding is not canonical"));
        }
        Ok(expr)
    }
}

/// Evaluate a pure meta expression under deterministic budgets.
pub fn evaluate_meta(expr: &MetaExpr, limits: MetaLimits) -> Result<MetaValue, MetaError> {
    let context = MetaContext::default();
    evaluate_meta_with_context(expr, &context, limits)
}

/// Evaluate a pure meta expression with a reflection schema context and
/// declaration-metadata query capabilities.
pub fn evaluate_meta_with_context<'a>(
    expr: &MetaExpr,
    context: &MetaContext<'a>,
    limits: MetaLimits,
) -> Result<MetaValue, MetaError> {
    let mut evaluator = MetaEvaluator::new(limits, *context);
    let value = evaluator.eval(expr)?;
    if value.node_count() > limits.output_nodes {
        return Err(MetaError::Limit {
            limit: MetaLimit::OutputNodes,
            stack: vec!["<output>".to_string()],
        });
    }
    Ok(value)
}

/// Evaluate declaration-position splice requests in order under one
/// deterministic evaluator (shared hygiene counters and cumulative budgets)
/// and build the canonical manifest for the supplied reflection schema (D470).
pub fn build_meta_expansion_manifest(
    module: Option<&str>,
    schema: &ReflectionSchema,
    requests: &[MetaSpliceRequest],
    limits: MetaLimits,
) -> Result<MetaExpansionManifest, MetaError> {
    let context = MetaContext {
        schema: Some(schema),
        capabilities: MetaCapabilities::default(),
    };
    let mut evaluator = MetaEvaluator::new(limits, context);
    let mut expansions = Vec::with_capacity(requests.len());
    let mut output_nodes = 0u64;
    for request in requests {
        let value = evaluator.eval(&MetaExpr::Splice {
            position: request.position,
            value: Box::new(request.expr.clone()),
        })?;
        output_nodes = output_nodes.saturating_add(value.node_count());
        if output_nodes > limits.output_nodes {
            return Err(MetaError::Limit {
                limit: MetaLimit::OutputNodes,
                stack: vec!["<manifest>".to_string()],
            });
        }
        let MetaValue::Syntax(syntax) = value else {
            unreachable!("splice evaluation returns a syntax value");
        };
        expansions.push(MetaExpansion {
            position: request.position,
            syntax: *syntax,
        });
    }
    Ok(MetaExpansionManifest {
        module: module.map(str::to_string),
        schema_digest: schema.digest_hex(),
        expansions,
    })
}

/// Failure of a cached meta manifest build: either evaluation or the cache
/// layer (D481).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaCachedManifestError {
    Evaluation(MetaError),
    Cache(String),
}

impl MetaCachedManifestError {
    pub fn render(&self) -> String {
        match self {
            MetaCachedManifestError::Evaluation(error) => error.render(),
            MetaCachedManifestError::Cache(message) => {
                format!("meta manifest build cache error: {message}")
            }
        }
    }
}

impl From<MetaError> for MetaCachedManifestError {
    fn from(error: MetaError) -> Self {
        MetaCachedManifestError::Evaluation(error)
    }
}

fn meta_manifest_build_request_fields(
    module: Option<&str>,
    schema: &ReflectionSchema,
    requests: &[MetaSpliceRequest],
    limits: MetaLimits,
) -> Vec<(String, CanonicalValue)> {
    let request_values = requests
        .iter()
        .map(|request| {
            CanonicalValue::record([
                (
                    "position",
                    CanonicalValue::Text(request.position.as_str().to_string()),
                ),
                (
                    "expr_digest",
                    CanonicalValue::Text(request.expr.digest_hex()),
                ),
            ])
        })
        .collect();
    vec![
        (
            "module".to_string(),
            CanonicalValue::Text(module.unwrap_or("").to_string()),
        ),
        (
            "schema_digest".to_string(),
            CanonicalValue::Text(schema.digest_hex()),
        ),
        ("requests".to_string(), CanonicalValue::List(request_values)),
        (
            "steps".to_string(),
            CanonicalValue::Text(limits.steps.to_string()),
        ),
        (
            "memory_cells".to_string(),
            CanonicalValue::Text(limits.memory_cells.to_string()),
        ),
        (
            "output_nodes".to_string(),
            CanonicalValue::Text(limits.output_nodes.to_string()),
        ),
        (
            "recursion_depth".to_string(),
            CanonicalValue::Text(limits.recursion_depth.to_string()),
        ),
    ]
}

fn meta_manifest_build_key_digest(
    module: Option<&str>,
    schema: &ReflectionSchema,
    requests: &[MetaSpliceRequest],
    limits: MetaLimits,
) -> String {
    CanonicalRecord::new(
        META_MANIFEST_BUILD_VERSION,
        meta_manifest_build_request_fields(module, schema, requests, limits),
    )
    .digest_hex()
}

fn meta_manifest_build_cache_file(root: &Path, key: &str) -> PathBuf {
    root.join(META_MANIFEST_BUILD_CACHE_DIR)
        .join(format!("{key}.octo-build"))
}

/// Store a manifest build result under an explicit cache root keyed by the
/// module, schema digest, request expression digests, and limits (D481).
pub fn store_cached_meta_expansion_manifest_build_in(
    root: &Path,
    module: Option<&str>,
    schema: &ReflectionSchema,
    requests: &[MetaSpliceRequest],
    limits: MetaLimits,
    manifest: &MetaExpansionManifest,
) -> Result<PathBuf, String> {
    manifest
        .validate_against(schema)
        .map_err(|error| format!("invalid manifest: {}", error.render()))?;
    let key = meta_manifest_build_key_digest(module, schema, requests, limits);
    let path = meta_manifest_build_cache_file(root, &key);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create manifest build cache directory: {error}"))?;
    }
    let mut fields = meta_manifest_build_request_fields(module, schema, requests, limits);
    fields.push((
        "manifest".to_string(),
        CanonicalValue::Text(manifest.canonical_record().encode()),
    ));
    let text = CanonicalRecord::new(META_MANIFEST_BUILD_VERSION, fields).encode();
    std::fs::write(&path, text)
        .map_err(|error| format!("failed to write manifest build cache entry: {error}"))?;
    Ok(path)
}

/// Load a cached manifest build result from an explicit cache root; missing,
/// corrupt, key-mismatched, or schema-stale entries are cache misses (D481).
pub fn load_cached_meta_expansion_manifest_build_from(
    root: &Path,
    module: Option<&str>,
    schema: &ReflectionSchema,
    requests: &[MetaSpliceRequest],
    limits: MetaLimits,
) -> Result<Option<MetaExpansionManifest>, String> {
    let key = meta_manifest_build_key_digest(module, schema, requests, limits);
    let path = meta_manifest_build_cache_file(root, &key);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "failed to read manifest build cache entry: {error}"
            ));
        }
    };
    let expected = meta_manifest_build_request_fields(module, schema, requests, limits);
    let Ok(record) = CanonicalRecord::decode(&text) else {
        return Ok(None);
    };
    if record.version != META_MANIFEST_BUILD_VERSION || record.fields.len() != expected.len() + 1 {
        return Ok(None);
    }
    if record.fields[..expected.len()] != expected[..] {
        return Ok(None);
    }
    if record.fields[expected.len()].0 != "manifest" {
        return Ok(None);
    }
    let CanonicalValue::Text(manifest_text) = &record.fields[expected.len()].1 else {
        return Ok(None);
    };
    let Ok(manifest) = MetaExpansionManifest::decode_canonical(manifest_text) else {
        return Ok(None);
    };
    if CanonicalRecord::new(META_MANIFEST_BUILD_VERSION, record.fields).encode() != text {
        return Ok(None);
    }
    if manifest.validate_against(schema).is_err() {
        return Ok(None);
    }
    Ok(Some(manifest))
}

/// Build a meta expansion manifest through an explicit cache root, skipping
/// evaluation on a valid keyed cache hit (D481).
pub fn build_cached_meta_expansion_manifest_in(
    root: &Path,
    module: Option<&str>,
    schema: &ReflectionSchema,
    requests: &[MetaSpliceRequest],
    limits: MetaLimits,
) -> Result<MetaExpansionManifest, MetaCachedManifestError> {
    if let Some(manifest) =
        load_cached_meta_expansion_manifest_build_from(root, module, schema, requests, limits)
            .map_err(MetaCachedManifestError::Cache)?
    {
        return Ok(manifest);
    }
    let manifest = build_meta_expansion_manifest(module, schema, requests, limits)?;
    store_cached_meta_expansion_manifest_build_in(
        root, module, schema, requests, limits, &manifest,
    )
    .map_err(MetaCachedManifestError::Cache)?;
    Ok(manifest)
}

/// Build a meta expansion manifest through the shared cache root, falling back
/// to uncached construction when caching is disabled (D481).
pub fn build_cached_meta_expansion_manifest(
    module: Option<&str>,
    schema: &ReflectionSchema,
    requests: &[MetaSpliceRequest],
    limits: MetaLimits,
) -> Result<MetaExpansionManifest, MetaCachedManifestError> {
    let Some(root) = crate::driver::cache_root().map_err(MetaCachedManifestError::Cache)? else {
        return build_meta_expansion_manifest(module, schema, requests, limits).map_err(Into::into);
    };
    build_cached_meta_expansion_manifest_in(&root, module, schema, requests, limits)
}

struct MetaEvaluator<'a> {
    limits: MetaLimits,
    context: MetaContext<'a>,
    hygiene: MetaHygiene,
    steps: u64,
    memory_cells: u64,
    depth: u64,
    stack: Vec<String>,
}

impl<'a> MetaEvaluator<'a> {
    fn new(limits: MetaLimits, context: MetaContext<'a>) -> Self {
        MetaEvaluator {
            limits,
            context,
            hygiene: MetaHygiene::new(),
            steps: 0,
            memory_cells: 0,
            depth: 0,
            stack: Vec::new(),
        }
    }

    fn limit_error(&self, limit: MetaLimit) -> MetaError {
        MetaError::Limit {
            limit,
            stack: self.stack.clone(),
        }
    }

    fn type_error(&self, message: impl Into<String>) -> MetaError {
        MetaError::TypeMismatch {
            message: message.into(),
            stack: self.stack.clone(),
        }
    }

    fn eval(&mut self, expr: &MetaExpr) -> Result<MetaValue, MetaError> {
        self.stack.push(expr.label());
        self.steps = self.steps.saturating_add(1);
        if self.steps > self.limits.steps {
            return Err(self.limit_error(MetaLimit::Steps));
        }
        self.depth = self.depth.saturating_add(1);
        if self.depth > self.limits.recursion_depth {
            return Err(self.limit_error(MetaLimit::RecursionDepth));
        }
        let inner = self.eval_inner(expr);
        let result = match inner {
            Ok(value) => {
                self.memory_cells = self.memory_cells.saturating_add(value.cell_count());
                if self.memory_cells > self.limits.memory_cells {
                    Err(self.limit_error(MetaLimit::MemoryCells))
                } else {
                    Ok(value)
                }
            }
            Err(error) => Err(error),
        };
        self.stack.pop();
        self.depth = self.depth.saturating_sub(1);
        result
    }

    fn eval_inner(&mut self, expr: &MetaExpr) -> Result<MetaValue, MetaError> {
        match expr {
            MetaExpr::Int(value) => Ok(MetaValue::Int(*value)),
            MetaExpr::Bool(value) => Ok(MetaValue::Bool(*value)),
            MetaExpr::Str(value) => Ok(MetaValue::Str(value.clone())),
            MetaExpr::List(exprs) => {
                let mut values = Vec::with_capacity(exprs.len());
                for item in exprs {
                    values.push(self.eval(item)?);
                }
                Ok(MetaValue::List(values))
            }
            MetaExpr::Tuple(exprs) => {
                let mut values = Vec::with_capacity(exprs.len());
                for item in exprs {
                    values.push(self.eval(item)?);
                }
                Ok(MetaValue::Tuple(values))
            }
            MetaExpr::Record(exprs) => {
                let mut fields = Vec::with_capacity(exprs.len());
                for (name, item) in exprs {
                    fields.push((name.clone(), self.eval(item)?));
                }
                Ok(MetaValue::Record(fields))
            }
            MetaExpr::Unary { op, expr } => {
                let value = self.eval(expr)?;
                match (op, value) {
                    (MetaUnaryOp::Neg, MetaValue::Int(value)) => value
                        .checked_neg()
                        .map(MetaValue::Int)
                        .ok_or_else(|| MetaError::ArithmeticOverflow {
                            stack: self.stack.clone(),
                        }),
                    (MetaUnaryOp::Not, MetaValue::Bool(value)) => Ok(MetaValue::Bool(!value)),
                    _ => Err(self.type_error("unary operator operand type mismatch")),
                }
            }
            MetaExpr::Binary { op, lhs, rhs } => self.eval_binary(*op, lhs, rhs),
            MetaExpr::If {
                cond,
                then_branch,
                else_branch,
            } => match self.eval(cond)? {
                MetaValue::Bool(true) => self.eval(then_branch),
                MetaValue::Bool(false) => self.eval(else_branch),
                _ => Err(self.type_error("`if` condition must be Bool")),
            },
            MetaExpr::ListIndex { base, index } => {
                let base = self.eval(base)?;
                let MetaValue::List(items) = base else {
                    return Err(self.type_error("list index requires a List base"));
                };
                let index_value = self.eval(index)?;
                let MetaValue::Int(index_value) = index_value else {
                    return Err(self.type_error("list index must be Int"));
                };
                let Ok(index_usize) = usize::try_from(index_value) else {
                    return Err(MetaError::IndexOutOfBounds {
                        index: index_value,
                        len: items.len(),
                        stack: self.stack.clone(),
                    });
                };
                items
                    .get(index_usize)
                    .cloned()
                    .ok_or_else(|| MetaError::IndexOutOfBounds {
                        index: index_value,
                        len: items.len(),
                        stack: self.stack.clone(),
                    })
            }
            MetaExpr::TupleIndex { base, index } => {
                let base = self.eval(base)?;
                let MetaValue::Tuple(items) = base else {
                    return Err(self.type_error("tuple index requires a Tuple base"));
                };
                items
                    .get(*index)
                    .cloned()
                    .ok_or_else(|| MetaError::IndexOutOfBounds {
                        index: i64::try_from(*index).unwrap_or(i64::MAX),
                        len: items.len(),
                        stack: self.stack.clone(),
                    })
            }
            MetaExpr::RecordField { base, field } => {
                let base = self.eval(base)?;
                let MetaValue::Record(fields) = base else {
                    return Err(self.type_error("record field access requires a Record base"));
                };
                fields
                    .into_iter()
                    .find(|(name, _)| name == field)
                    .map(|(_, value)| value)
                    .ok_or_else(|| MetaError::UnknownField {
                        field: field.clone(),
                        stack: self.stack.clone(),
                    })
            }
            MetaExpr::Decl { name, kind, field } => self.eval_decl(name, *kind, *field),
            MetaExpr::Builtin { builtin, args } => self.eval_builtin(*builtin, args),
            MetaExpr::Syntax(syntax) => Ok(MetaValue::Syntax(syntax.clone())),
            MetaExpr::Splice { position, value } => {
                let evaluated = self.eval(value)?;
                let MetaValue::Syntax(syntax) = evaluated else {
                    return Err(self.type_error("splice value must be a Syntax value"));
                };
                let expected = position.expected_kind();
                if syntax.kind != expected {
                    return Err(MetaError::SpliceMismatch {
                        position: *position,
                        expected,
                        actual: syntax.kind,
                        stack: self.stack.clone(),
                    });
                }
                Ok(MetaValue::Syntax(syntax))
            }
            MetaExpr::Hygiene { value } => {
                let evaluated = self.eval(value)?;
                let MetaValue::Syntax(syntax) = evaluated else {
                    return Err(self.type_error("hygiene requires a Syntax value"));
                };
                let expansion = self.hygiene.next_counter();
                let binders = syntax
                    .binders
                    .iter()
                    .map(|binder| MetaSyntaxBinder {
                        name: self.hygiene.fresh_name(&binder.name, binder.origin),
                        origin: binder.origin,
                    })
                    .collect();
                Ok(MetaValue::Syntax(Box::new(MetaSyntax {
                    kind: syntax.kind,
                    provenance: MetaSyntaxProvenance::Expansion(expansion),
                    binders,
                    spans: syntax.spans.clone(),
                })))
            }
        }
    }

    fn eval_builtin(
        &mut self,
        builtin: MetaBuiltin,
        args: &[MetaExpr],
    ) -> Result<MetaValue, MetaError> {
        let expected = builtin.arity();
        if args.len() != expected {
            return Err(MetaError::ArityMismatch {
                builtin: builtin.as_str().to_string(),
                expected,
                actual: args.len(),
                stack: self.stack.clone(),
            });
        }
        let mut values = Vec::with_capacity(args.len());
        for arg in args {
            values.push(self.eval(arg)?);
        }
        match builtin {
            MetaBuiltin::Len => match &values[0] {
                MetaValue::Str(value) => Ok(MetaValue::Int(
                    i64::try_from(value.len()).unwrap_or(i64::MAX),
                )),
                MetaValue::List(items) | MetaValue::Tuple(items) => Ok(MetaValue::Int(
                    i64::try_from(items.len()).unwrap_or(i64::MAX),
                )),
                MetaValue::Record(fields) => Ok(MetaValue::Int(
                    i64::try_from(fields.len()).unwrap_or(i64::MAX),
                )),
                _ => Err(self.type_error("`len` requires Str, List, Tuple, or Record")),
            },
            MetaBuiltin::Abs => match values[0] {
                MetaValue::Int(value) => value.checked_abs().map(MetaValue::Int).ok_or_else(|| {
                    MetaError::ArithmeticOverflow {
                        stack: self.stack.clone(),
                    }
                }),
                _ => Err(self.type_error("`abs` requires Int")),
            },
            MetaBuiltin::Gcd | MetaBuiltin::Lcm => {
                let (MetaValue::Int(left), MetaValue::Int(right)) = (&values[0], &values[1]) else {
                    return Err(self.type_error("`gcd` and `lcm` require two Int operands"));
                };
                let magnitude = |value: i64| i128::from(value).unsigned_abs();
                if matches!(builtin, MetaBuiltin::Lcm) && (*left == 0 || *right == 0) {
                    return Ok(MetaValue::Int(0));
                }
                let mut a = magnitude(*left);
                let mut b = magnitude(*right);
                while b != 0 {
                    let remainder = a % b;
                    a = b;
                    b = remainder;
                }
                let result = if matches!(builtin, MetaBuiltin::Gcd) {
                    a
                } else {
                    (magnitude(*left) / a) * magnitude(*right)
                };
                i64::try_from(result).map(MetaValue::Int).map_err(|_| {
                    MetaError::ArithmeticOverflow {
                        stack: self.stack.clone(),
                    }
                })
            }
            MetaBuiltin::Min | MetaBuiltin::Max => match (&values[0], &values[1]) {
                (MetaValue::Int(left), MetaValue::Int(right)) => {
                    let value = if matches!(builtin, MetaBuiltin::Min) {
                        *left.min(right)
                    } else {
                        *left.max(right)
                    };
                    Ok(MetaValue::Int(value))
                }
                (MetaValue::Bool(left), MetaValue::Bool(right)) => {
                    let value = if matches!(builtin, MetaBuiltin::Min) {
                        *left.min(right)
                    } else {
                        *left.max(right)
                    };
                    Ok(MetaValue::Bool(value))
                }
                (MetaValue::Str(left), MetaValue::Str(right)) => {
                    let value = if matches!(builtin, MetaBuiltin::Min) {
                        left.min(right)
                    } else {
                        left.max(right)
                    };
                    Ok(MetaValue::Str(value.clone()))
                }
                _ => Err(self.type_error("`min` and `max` require two Int, Bool, or Str operands")),
            },
            MetaBuiltin::Compare => match (&values[0], &values[1]) {
                (MetaValue::Int(left), MetaValue::Int(right)) => {
                    Ok(MetaValue::Int(ordering_sign(left.cmp(right))))
                }
                (MetaValue::Bool(left), MetaValue::Bool(right)) => {
                    Ok(MetaValue::Int(ordering_sign(left.cmp(right))))
                }
                (MetaValue::Str(left), MetaValue::Str(right)) => {
                    Ok(MetaValue::Int(ordering_sign(left.cmp(right))))
                }
                _ => Err(self
                    .type_error("`compare` requires two Int, Bool, or Str operands of one kind")),
            },
            MetaBuiltin::Between => match (&values[0], &values[1], &values[2]) {
                (MetaValue::Int(value), MetaValue::Int(low), MetaValue::Int(high)) => {
                    Ok(MetaValue::Bool(low <= value && value <= high))
                }
                (MetaValue::Bool(value), MetaValue::Bool(low), MetaValue::Bool(high)) => {
                    Ok(MetaValue::Bool(low <= value && value <= high))
                }
                (MetaValue::Str(value), MetaValue::Str(low), MetaValue::Str(high)) => {
                    Ok(MetaValue::Bool(low <= value && value <= high))
                }
                _ => Err(self.type_error(
                    "`between` requires a value and bounds of one Int, Bool, or Str kind",
                )),
            },
            MetaBuiltin::SplitAt => match (&values[0], &values[1]) {
                (MetaValue::List(items), MetaValue::Int(index)) => {
                    let len = items.len();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    if *index < 0 || *index > len_i {
                        return Err(MetaError::IndexOutOfBounds {
                            index: *index,
                            len,
                            stack: self.stack.clone(),
                        });
                    }
                    let split = usize::try_from(*index).unwrap_or(len);
                    let left = MetaValue::List(items[..split].to_vec());
                    let right = MetaValue::List(items[split..].to_vec());
                    let predicted = 1u64
                        .saturating_add(left.cell_count())
                        .saturating_add(right.cell_count());
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::Tuple(vec![left, right]))
                }
                (MetaValue::Str(text), MetaValue::Int(index)) => {
                    let len = text.chars().count();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    if *index < 0 || *index > len_i {
                        return Err(MetaError::IndexOutOfBounds {
                            index: *index,
                            len,
                            stack: self.stack.clone(),
                        });
                    }
                    let split = usize::try_from(*index).unwrap_or(len);
                    let left = MetaValue::Str(text.chars().take(split).collect());
                    let right = MetaValue::Str(text.chars().skip(split).collect());
                    let predicted = 1u64
                        .saturating_add(left.cell_count())
                        .saturating_add(right.cell_count());
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::Tuple(vec![left, right]))
                }
                _ => Err(self.type_error("`split_at` requires a List or Str and an Int index")),
            },
            MetaBuiltin::Lines => match &values[0] {
                MetaValue::Str(text) => {
                    let lines: Vec<MetaValue> = text
                        .lines()
                        .map(|line| MetaValue::Str(line.to_string()))
                        .collect();
                    let predicted = 1u64.saturating_add(
                        lines
                            .iter()
                            .fold(0u64, |total, line| total.saturating_add(line.cell_count())),
                    );
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(lines))
                }
                _ => Err(self.type_error("`lines` requires a Str operand")),
            },
            MetaBuiltin::At => match (&values[0], &values[1]) {
                (MetaValue::List(items), MetaValue::Int(index)) => {
                    let len = items.len();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    if *index < 0 || *index >= len_i {
                        return Err(MetaError::IndexOutOfBounds {
                            index: *index,
                            len,
                            stack: self.stack.clone(),
                        });
                    }
                    let position = usize::try_from(*index).unwrap_or(0);
                    Ok(items[position].clone())
                }
                (MetaValue::Str(text), MetaValue::Int(index)) => {
                    let len = text.chars().count();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    if *index < 0 || *index >= len_i {
                        return Err(MetaError::IndexOutOfBounds {
                            index: *index,
                            len,
                            stack: self.stack.clone(),
                        });
                    }
                    let position = usize::try_from(*index).unwrap_or(0);
                    let ch = text.chars().nth(position).expect("validated index");
                    Ok(MetaValue::Str(ch.to_string()))
                }
                _ => Err(self.type_error("`at` requires a List or Str and an Int index")),
            },
            MetaBuiltin::RemoveAt => match (&values[0], &values[1]) {
                (MetaValue::List(items), MetaValue::Int(index)) => {
                    let len = items.len();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    if *index < 0 || *index >= len_i {
                        return Err(MetaError::IndexOutOfBounds {
                            index: *index,
                            len,
                            stack: self.stack.clone(),
                        });
                    }
                    let position = usize::try_from(*index).unwrap_or(0);
                    let mut remaining = items.clone();
                    remaining.remove(position);
                    let value = MetaValue::List(remaining);
                    let predicted = value.cell_count();
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(value)
                }
                (MetaValue::Str(text), MetaValue::Int(index)) => {
                    let len = text.chars().count();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    if *index < 0 || *index >= len_i {
                        return Err(MetaError::IndexOutOfBounds {
                            index: *index,
                            len,
                            stack: self.stack.clone(),
                        });
                    }
                    let position = usize::try_from(*index).unwrap_or(0);
                    let value = MetaValue::Str(
                        text.chars()
                            .enumerate()
                            .filter(|(at, _)| *at != position)
                            .map(|(_, ch)| ch)
                            .collect(),
                    );
                    let predicted = value.cell_count();
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(value)
                }
                _ => Err(self.type_error("`remove_at` requires a List or Str and an Int index")),
            },
            MetaBuiltin::IsSorted | MetaBuiltin::IsSortedDesc => {
                let name = builtin.as_str();
                let descending = matches!(builtin, MetaBuiltin::IsSortedDesc);
                let MetaValue::List(items) = &values[0] else {
                    return Err(self.type_error(format!("`{name}` requires a List operand")));
                };
                let kind = match items.first() {
                    None => return Ok(MetaValue::Bool(true)),
                    Some(MetaValue::Int(_)) => 1,
                    Some(MetaValue::Bool(_)) => 2,
                    Some(MetaValue::Str(_)) => 3,
                    Some(_) => {
                        return Err(self.type_error(format!(
                            "`{name}` requires a List of Int, Bool, or Str values"
                        )));
                    }
                };
                if !items.iter().all(|item| match kind {
                    1 => matches!(item, MetaValue::Int(_)),
                    2 => matches!(item, MetaValue::Bool(_)),
                    3 => matches!(item, MetaValue::Str(_)),
                    _ => false,
                }) {
                    return Err(self.type_error(format!(
                        "`{name}` requires a List of Int, Bool, or Str values"
                    )));
                }
                let mut sorted = true;
                for pair in items.windows(2) {
                    let ordering = match (&pair[0], &pair[1]) {
                        (MetaValue::Int(a), MetaValue::Int(b)) => a.cmp(b),
                        (MetaValue::Bool(a), MetaValue::Bool(b)) => a.cmp(b),
                        (MetaValue::Str(a), MetaValue::Str(b)) => a.cmp(b),
                        _ => std::cmp::Ordering::Equal,
                    };
                    let ok = if descending {
                        ordering != std::cmp::Ordering::Less
                    } else {
                        ordering != std::cmp::Ordering::Greater
                    };
                    if !ok {
                        sorted = false;
                        break;
                    }
                }
                Ok(MetaValue::Bool(sorted))
            }
            MetaBuiltin::RotateLeft | MetaBuiltin::RotateRight => {
                let name = builtin.as_str();
                let (MetaValue::List(items), MetaValue::Int(count)) = (&values[0], &values[1])
                else {
                    return Err(
                        self.type_error(format!("`{name}` requires a List and an Int count"))
                    );
                };
                let predicted = 1u64.saturating_add(
                    items
                        .iter()
                        .fold(0u64, |total, item| total.saturating_add(item.cell_count())),
                );
                if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                    return Err(self.limit_error(MetaLimit::MemoryCells));
                }
                let len = items.len();
                if len == 0 {
                    return Ok(MetaValue::List(Vec::new()));
                }
                let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                let steps = usize::try_from(count.rem_euclid(len_i)).unwrap_or(0);
                let split = if matches!(builtin, MetaBuiltin::RotateLeft) {
                    steps
                } else {
                    len - steps
                };
                let mut rotated = Vec::with_capacity(len);
                rotated.extend_from_slice(&items[split..]);
                rotated.extend_from_slice(&items[..split]);
                Ok(MetaValue::List(rotated))
            }
            MetaBuiltin::StripPrefix | MetaBuiltin::StripSuffix => {
                let name = builtin.as_str();
                let (MetaValue::Str(text), MetaValue::Str(affix)) = (&values[0], &values[1]) else {
                    return Err(self.type_error(format!("`{name}` requires two Str operands")));
                };
                let stripped = if matches!(builtin, MetaBuiltin::StripPrefix) {
                    text.strip_prefix(affix.as_str())
                } else {
                    text.strip_suffix(affix.as_str())
                };
                let value = MetaValue::Str(stripped.unwrap_or(text).to_string());
                let predicted = value.cell_count();
                if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                    return Err(self.limit_error(MetaLimit::MemoryCells));
                }
                Ok(value)
            }
            MetaBuiltin::Enumerate => match &values[0] {
                MetaValue::List(items) => {
                    let mut pairs = Vec::with_capacity(items.len());
                    let mut predicted = 1u64;
                    for (index, item) in items.iter().enumerate() {
                        let pair = MetaValue::Tuple(vec![
                            MetaValue::Int(i64::try_from(index).unwrap_or(i64::MAX)),
                            item.clone(),
                        ]);
                        predicted = predicted.saturating_add(pair.cell_count());
                        pairs.push(pair);
                    }
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(pairs))
                }
                _ => Err(self.type_error("`enumerate` requires a List operand")),
            },
            MetaBuiltin::Transpose => match &values[0] {
                MetaValue::List(rows) => {
                    let mut width: Option<usize> = None;
                    for row in rows {
                        let MetaValue::List(items) = row else {
                            return Err(self
                                .type_error("`transpose` requires a List of equal-length Lists"));
                        };
                        match width {
                            None => width = Some(items.len()),
                            Some(want) if want != items.len() => {
                                return Err(self.type_error(
                                    "`transpose` requires a List of equal-length Lists",
                                ));
                            }
                            Some(_) => {}
                        }
                    }
                    let columns = width.unwrap_or(0);
                    let mut predicted = 1u64;
                    let mut result = Vec::with_capacity(columns);
                    for column in 0..columns {
                        let mut out_row = Vec::with_capacity(rows.len());
                        for row in rows {
                            let MetaValue::List(items) = row else {
                                unreachable!("row kinds validated");
                            };
                            out_row.push(items[column].clone());
                        }
                        let value = MetaValue::List(out_row);
                        predicted = predicted.saturating_add(value.cell_count());
                        result.push(value);
                    }
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(result))
                }
                _ => Err(self.type_error("`transpose` requires a List of equal-length Lists")),
            },
            MetaBuiltin::Intersperse => match (&values[0], &values[1]) {
                (MetaValue::List(items), separator) => {
                    let mut result = Vec::with_capacity(items.len().saturating_mul(2));
                    let mut predicted = 1u64;
                    for (index, item) in items.iter().enumerate() {
                        if index > 0 {
                            result.push(separator.clone());
                            predicted = predicted.saturating_add(separator.cell_count());
                        }
                        result.push(item.clone());
                        predicted = predicted.saturating_add(item.cell_count());
                    }
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(result))
                }
                _ => Err(self.type_error("`intersperse` requires a List and any value")),
            },
            MetaBuiltin::Ord => match &values[0] {
                MetaValue::Str(text) => {
                    let mut chars = text.chars();
                    let Some(ch) = chars.next() else {
                        return Err(
                            self.type_error("`ord` requires a single-character Str operand")
                        );
                    };
                    if chars.next().is_some() {
                        return Err(
                            self.type_error("`ord` requires a single-character Str operand")
                        );
                    }
                    Ok(MetaValue::Int(i64::from(ch as u32)))
                }
                _ => Err(self.type_error("`ord` requires a single-character Str operand")),
            },
            MetaBuiltin::Chr => {
                match &values[0] {
                    MetaValue::Int(code) => {
                        let Ok(code) = u32::try_from(*code) else {
                            return Err(self
                                .type_error("`chr` requires a valid Unicode scalar Int operand"));
                        };
                        let Some(ch) = char::from_u32(code) else {
                            return Err(self
                                .type_error("`chr` requires a valid Unicode scalar Int operand"));
                        };
                        let value = MetaValue::Str(ch.to_string());
                        let predicted = value.cell_count();
                        if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                            return Err(self.limit_error(MetaLimit::MemoryCells));
                        }
                        Ok(value)
                    }
                    _ => Err(self.type_error("`chr` requires a valid Unicode scalar Int operand")),
                }
            }
            MetaBuiltin::ToStr => match &values[0] {
                MetaValue::Int(value) => Ok(MetaValue::Str(value.to_string())),
                MetaValue::Bool(value) => Ok(MetaValue::Str(
                    if *value { "true" } else { "false" }.to_string(),
                )),
                MetaValue::Str(value) => Ok(MetaValue::Str(value.clone())),
                _ => Err(self.type_error("`to_str` requires Int, Bool, or Str")),
            },
            MetaBuiltin::Contains => {
                match (&values[0], &values[1]) {
                    (MetaValue::Str(haystack), MetaValue::Str(needle)) => {
                        Ok(MetaValue::Bool(haystack.contains(needle.as_str())))
                    }
                    (MetaValue::List(items), needle) => {
                        Ok(MetaValue::Bool(items.iter().any(|item| item == needle)))
                    }
                    _ => Err(self
                        .type_error("`contains` requires two Str operands or a List and a value")),
                }
            }
            MetaBuiltin::Count => match (&values[0], &values[1]) {
                (MetaValue::Str(text), MetaValue::Str(needle)) => {
                    let count = if needle.is_empty() {
                        0
                    } else {
                        text.matches(needle.as_str()).count()
                    };
                    Ok(MetaValue::Int(i64::try_from(count).unwrap_or(i64::MAX)))
                }
                (MetaValue::List(items), needle) => {
                    let count = items.iter().filter(|item| *item == needle).count();
                    Ok(MetaValue::Int(i64::try_from(count).unwrap_or(i64::MAX)))
                }
                _ => {
                    Err(self.type_error("`count` requires two Str operands or a List and a value"))
                }
            },
            MetaBuiltin::StartsWith => match (&values[0], &values[1]) {
                (MetaValue::Str(text), MetaValue::Str(prefix)) => {
                    Ok(MetaValue::Bool(text.starts_with(prefix.as_str())))
                }
                (MetaValue::List(items), MetaValue::List(prefix)) => Ok(MetaValue::Bool(
                    items.len() >= prefix.len() && items[..prefix.len()] == prefix[..],
                )),
                _ => Err(self.type_error("`starts_with` requires two Str or two List operands")),
            },
            MetaBuiltin::EndsWith => match (&values[0], &values[1]) {
                (MetaValue::Str(text), MetaValue::Str(suffix)) => {
                    Ok(MetaValue::Bool(text.ends_with(suffix.as_str())))
                }
                (MetaValue::List(items), MetaValue::List(suffix)) => Ok(MetaValue::Bool(
                    items.len() >= suffix.len()
                        && items[items.len() - suffix.len()..] == suffix[..],
                )),
                _ => Err(self.type_error("`ends_with` requires two Str or two List operands")),
            },
            MetaBuiltin::IndexOf => {
                match (&values[0], &values[1]) {
                    (MetaValue::Str(text), MetaValue::Str(needle)) => Ok(MetaValue::Int(
                        text.find(needle.as_str())
                            .map(|offset| i64::try_from(offset).unwrap_or(i64::MAX))
                            .unwrap_or(-1),
                    )),
                    (MetaValue::List(items), needle) => Ok(MetaValue::Int(
                        items
                            .iter()
                            .position(|item| item == needle)
                            .map(|index| i64::try_from(index).unwrap_or(i64::MAX))
                            .unwrap_or(-1),
                    )),
                    _ => Err(self
                        .type_error("`index_of` requires two Str operands or a List and a value")),
                }
            }
            MetaBuiltin::LastIndexOf => match (&values[0], &values[1]) {
                (MetaValue::Str(text), MetaValue::Str(needle)) => Ok(MetaValue::Int(
                    text.rfind(needle.as_str())
                        .map(|offset| i64::try_from(offset).unwrap_or(i64::MAX))
                        .unwrap_or(-1),
                )),
                (MetaValue::List(items), needle) => Ok(MetaValue::Int(
                    items
                        .iter()
                        .rposition(|item| item == needle)
                        .map(|index| i64::try_from(index).unwrap_or(i64::MAX))
                        .unwrap_or(-1),
                )),
                _ => Err(self
                    .type_error("`last_index_of` requires two Str operands or a List and a value")),
            },
            MetaBuiltin::Replace => match (&values[0], &values[1], &values[2]) {
                (MetaValue::Str(text), MetaValue::Str(from), MetaValue::Str(to)) => {
                    if from.is_empty() {
                        Ok(MetaValue::Str(text.clone()))
                    } else {
                        Ok(MetaValue::Str(text.replace(from.as_str(), to.as_str())))
                    }
                }
                (MetaValue::List(items), from, to) => {
                    let predicted =
                        1u64.saturating_add(u64::try_from(items.len()).unwrap_or(u64::MAX));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(
                        items
                            .iter()
                            .map(|item| {
                                if item == from {
                                    to.clone()
                                } else {
                                    item.clone()
                                }
                            })
                            .collect(),
                    ))
                }
                _ => Err(self.type_error(
                    "`replace` requires three Str operands or a List with from and to values",
                )),
            },
            MetaBuiltin::IsDigit
            | MetaBuiltin::IsAlpha
            | MetaBuiltin::IsSpace
            | MetaBuiltin::IsAlnum
            | MetaBuiltin::IsLower
            | MetaBuiltin::IsUpper
            | MetaBuiltin::IsAscii => {
                let name = builtin.as_str();
                match &values[0] {
                    MetaValue::Str(text) => {
                        let matches = match builtin {
                            MetaBuiltin::IsDigit => {
                                !text.is_empty() && text.chars().all(|ch| ch.is_ascii_digit())
                            }
                            MetaBuiltin::IsAlpha => {
                                !text.is_empty() && text.chars().all(|ch| ch.is_ascii_alphabetic())
                            }
                            MetaBuiltin::IsSpace => {
                                !text.is_empty() && text.chars().all(|ch| ch.is_whitespace())
                            }
                            MetaBuiltin::IsAlnum => {
                                !text.is_empty()
                                    && text.chars().all(|ch| ch.is_ascii_alphanumeric())
                            }
                            MetaBuiltin::IsLower => {
                                !text.is_empty() && text.chars().all(|ch| ch.is_lowercase())
                            }
                            MetaBuiltin::IsUpper => {
                                !text.is_empty() && text.chars().all(|ch| ch.is_uppercase())
                            }
                            MetaBuiltin::IsAscii => {
                                !text.is_empty() && text.chars().all(|ch| ch.is_ascii())
                            }
                            _ => unreachable!("predicate arm only"),
                        };
                        Ok(MetaValue::Bool(matches))
                    }
                    _ => Err(self.type_error(format!("`{name}` requires a Str operand"))),
                }
            }
            MetaBuiltin::SplitWhitespace => match &values[0] {
                MetaValue::Str(text) => {
                    let words: Vec<&str> = text.split_whitespace().collect();
                    let predicted = 1u64
                        .saturating_add(u64::try_from(words.len()).unwrap_or(u64::MAX))
                        .saturating_add(words.iter().fold(0u64, |total, word| {
                            total.saturating_add(
                                u64::try_from(word.chars().count()).unwrap_or(u64::MAX),
                            )
                        }));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(
                        words
                            .iter()
                            .map(|word| MetaValue::Str((*word).to_string()))
                            .collect(),
                    ))
                }
                _ => Err(self.type_error("`split_whitespace` requires a Str operand")),
            },
            MetaBuiltin::Split => match (&values[0], &values[1]) {
                (MetaValue::Str(text), MetaValue::Str(separator)) => {
                    let parts = if separator.is_empty() {
                        vec![MetaValue::Str(text.clone())]
                    } else {
                        text.split(separator.as_str())
                            .map(|part| MetaValue::Str(part.to_string()))
                            .collect()
                    };
                    Ok(MetaValue::List(parts))
                }
                _ => Err(self.type_error("`split` requires two Str operands")),
            },
            MetaBuiltin::Join => match (&values[0], &values[1]) {
                (MetaValue::List(items), MetaValue::Str(separator)) => {
                    let mut parts = Vec::with_capacity(items.len());
                    for item in items {
                        let MetaValue::Str(part) = item else {
                            return Err(self
                                .type_error("`join` requires a List of Str and a Str separator"));
                        };
                        parts.push(part.clone());
                    }
                    Ok(MetaValue::Str(parts.join(separator.as_str())))
                }
                _ => Err(self.type_error("`join` requires a List of Str and a Str separator")),
            },
            MetaBuiltin::Trim => match &values[0] {
                MetaValue::Str(text) => Ok(MetaValue::Str(text.trim().to_string())),
                _ => Err(self.type_error("`trim` requires a Str operand")),
            },
            MetaBuiltin::TrimStart | MetaBuiltin::TrimEnd => {
                let name = builtin.as_str();
                match &values[0] {
                    MetaValue::Str(text) => Ok(MetaValue::Str(
                        if matches!(builtin, MetaBuiltin::TrimStart) {
                            text.trim_start().to_string()
                        } else {
                            text.trim_end().to_string()
                        },
                    )),
                    _ => Err(self.type_error(format!("`{name}` requires a Str operand"))),
                }
            }
            MetaBuiltin::ToLower => match &values[0] {
                MetaValue::Str(text) => Ok(MetaValue::Str(text.to_lowercase())),
                _ => Err(self.type_error("`to_lower` requires a Str operand")),
            },
            MetaBuiltin::ToUpper => match &values[0] {
                MetaValue::Str(text) => Ok(MetaValue::Str(text.to_uppercase())),
                _ => Err(self.type_error("`to_upper` requires a Str operand")),
            },
            MetaBuiltin::Repeat => match (&values[0], &values[1]) {
                (MetaValue::Str(text), MetaValue::Int(count)) => {
                    if *count <= 0 {
                        return Ok(MetaValue::Str(String::new()));
                    }
                    let count = u64::try_from(*count).unwrap_or(u64::MAX);
                    let chars = text.chars().count() as u64;
                    let predicted = 1u64.saturating_add(chars.saturating_mul(count));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    let count = usize::try_from(count)
                        .map_err(|_| self.limit_error(MetaLimit::MemoryCells))?;
                    if text.len().checked_mul(count).is_none() {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::Str(text.repeat(count)))
                }
                (MetaValue::List(items), MetaValue::Int(count)) => {
                    if items.is_empty() || *count <= 0 {
                        return Ok(MetaValue::List(Vec::new()));
                    }
                    let count = u64::try_from(*count).unwrap_or(u64::MAX);
                    let len = u64::try_from(items.len()).unwrap_or(u64::MAX);
                    let predicted = 1u64.saturating_add(len.saturating_mul(count));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    let count = usize::try_from(count)
                        .map_err(|_| self.limit_error(MetaLimit::MemoryCells))?;
                    let total = items
                        .len()
                        .checked_mul(count)
                        .ok_or_else(|| self.limit_error(MetaLimit::MemoryCells))?;
                    let mut repeated = Vec::with_capacity(total);
                    for _ in 0..count {
                        repeated.extend(items.iter().cloned());
                    }
                    Ok(MetaValue::List(repeated))
                }
                _ => Err(self.type_error("`repeat` requires a Str or List and an Int operand")),
            },
            MetaBuiltin::IsEmpty => match &values[0] {
                MetaValue::Str(text) => Ok(MetaValue::Bool(text.is_empty())),
                MetaValue::List(items) | MetaValue::Tuple(items) => {
                    Ok(MetaValue::Bool(items.is_empty()))
                }
                MetaValue::Record(fields) => Ok(MetaValue::Bool(fields.is_empty())),
                _ => Err(self.type_error("`is_empty` requires Str, List, Tuple, or Record")),
            },
            MetaBuiltin::Chars => match &values[0] {
                MetaValue::Str(text) => Ok(MetaValue::List(
                    text.chars()
                        .map(|ch| MetaValue::Str(ch.to_string()))
                        .collect(),
                )),
                _ => Err(self.type_error("`chars` requires a Str operand")),
            },
            MetaBuiltin::ParseInt => match &values[0] {
                MetaValue::Str(text) => {
                    let bytes = text.as_bytes();
                    let digits = match bytes.first() {
                        Some(b'+') | Some(b'-') => &bytes[1..],
                        _ => bytes,
                    };
                    if digits.is_empty() || !digits.iter().all(|byte| byte.is_ascii_digit()) {
                        return Err(
                            self.type_error("`parse_int` requires a signed decimal Int spelling")
                        );
                    }
                    text.parse::<i64>().map(MetaValue::Int).map_err(|_| {
                        MetaError::ArithmeticOverflow {
                            stack: self.stack.clone(),
                        }
                    })
                }
                _ => Err(self.type_error("`parse_int` requires a Str operand")),
            },
            MetaBuiltin::ParseBool => match &values[0] {
                MetaValue::Str(text) => match text.as_str() {
                    "true" => Ok(MetaValue::Bool(true)),
                    "false" => Ok(MetaValue::Bool(false)),
                    _ => Err(self.type_error("`parse_bool` requires `true` or `false`")),
                },
                _ => Err(self.type_error("`parse_bool` requires a Str operand")),
            },
            MetaBuiltin::Range => match (&values[0], &values[1]) {
                (MetaValue::Int(start), MetaValue::Int(end)) => {
                    let count = i128::from(*end) - i128::from(*start);
                    if count <= 0 {
                        return Ok(MetaValue::List(Vec::new()));
                    }
                    let predicted = 1u64.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(
                        (*start..*end).map(MetaValue::Int).collect(),
                    ))
                }
                _ => Err(self.type_error("`range` requires two Int operands")),
            },
            MetaBuiltin::Reverse => match &values[0] {
                MetaValue::Str(text) => Ok(MetaValue::Str(text.chars().rev().collect())),
                MetaValue::List(items) => {
                    Ok(MetaValue::List(items.iter().rev().cloned().collect()))
                }
                _ => Err(self.type_error("`reverse` requires a Str or List operand")),
            },
            MetaBuiltin::Slice => match (&values[0], &values[1], &values[2]) {
                (MetaValue::List(items), MetaValue::Int(start), MetaValue::Int(end)) => {
                    let len = items.len();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    let out_of_bounds = |index: i64| MetaError::IndexOutOfBounds {
                        index,
                        len,
                        stack: self.stack.clone(),
                    };
                    if *start < 0 {
                        return Err(out_of_bounds(*start));
                    }
                    if *end < *start {
                        return Err(out_of_bounds(*end));
                    }
                    if *end > len_i {
                        return Err(out_of_bounds(*end));
                    }
                    let start_usize = usize::try_from(*start).map_err(|_| out_of_bounds(*start))?;
                    let end_usize = usize::try_from(*end).map_err(|_| out_of_bounds(*end))?;
                    Ok(MetaValue::List(items[start_usize..end_usize].to_vec()))
                }
                (MetaValue::Str(text), MetaValue::Int(start), MetaValue::Int(end)) => {
                    let len = text.chars().count();
                    let len_i = i64::try_from(len).unwrap_or(i64::MAX);
                    let out_of_bounds = |index: i64| MetaError::IndexOutOfBounds {
                        index,
                        len,
                        stack: self.stack.clone(),
                    };
                    if *start < 0 {
                        return Err(out_of_bounds(*start));
                    }
                    if *end < *start {
                        return Err(out_of_bounds(*end));
                    }
                    if *end > len_i {
                        return Err(out_of_bounds(*end));
                    }
                    let start_usize = usize::try_from(*start).map_err(|_| out_of_bounds(*start))?;
                    let end_usize = usize::try_from(*end).map_err(|_| out_of_bounds(*end))?;
                    Ok(MetaValue::Str(
                        text.chars()
                            .skip(start_usize)
                            .take(end_usize - start_usize)
                            .collect(),
                    ))
                }
                _ => Err(self.type_error("`slice` requires a List or Str and two Int operands")),
            },
            MetaBuiltin::Concat => match (&values[0], &values[1]) {
                (MetaValue::List(left), MetaValue::List(right)) => {
                    let predicted = 1u64
                        .saturating_add(u64::try_from(left.len()).unwrap_or(u64::MAX))
                        .saturating_add(u64::try_from(right.len()).unwrap_or(u64::MAX));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    let mut items = Vec::with_capacity(left.len() + right.len());
                    items.extend(left.iter().cloned());
                    items.extend(right.iter().cloned());
                    Ok(MetaValue::List(items))
                }
                (MetaValue::Str(left), MetaValue::Str(right)) => {
                    let predicted = 1u64
                        .saturating_add(u64::try_from(left.chars().count()).unwrap_or(u64::MAX))
                        .saturating_add(u64::try_from(right.chars().count()).unwrap_or(u64::MAX));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    let mut joined = String::with_capacity(left.len() + right.len());
                    joined.push_str(left);
                    joined.push_str(right);
                    Ok(MetaValue::Str(joined))
                }
                _ => Err(self.type_error("`concat` requires two Lists or two Str operands")),
            },
            MetaBuiltin::Sort | MetaBuiltin::SortDesc => {
                let name = builtin.as_str();
                let MetaValue::List(items) = &values[0] else {
                    return Err(self.type_error(format!("`{name}` requires a List operand")));
                };
                let kind = match items.first() {
                    None => 0,
                    Some(MetaValue::Int(_)) => 1,
                    Some(MetaValue::Bool(_)) => 2,
                    Some(MetaValue::Str(_)) => 3,
                    Some(_) => {
                        return Err(self.type_error(format!(
                            "`{name}` requires a List of Int, Bool, or Str values"
                        )));
                    }
                };
                if !items.iter().all(|item| match kind {
                    1 => matches!(item, MetaValue::Int(_)),
                    2 => matches!(item, MetaValue::Bool(_)),
                    3 => matches!(item, MetaValue::Str(_)),
                    _ => false,
                }) {
                    return Err(self.type_error(format!(
                        "`{name}` requires a List of Int, Bool, or Str values"
                    )));
                }
                let predicted = 1u64.saturating_add(u64::try_from(items.len()).unwrap_or(u64::MAX));
                if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                    return Err(self.limit_error(MetaLimit::MemoryCells));
                }
                let reverse = matches!(builtin, MetaBuiltin::SortDesc);
                let mut sorted = items.clone();
                match kind {
                    1 => sorted.sort_by(|a, b| match (a, b) {
                        (MetaValue::Int(a), MetaValue::Int(b)) => {
                            if reverse {
                                b.cmp(a)
                            } else {
                                a.cmp(b)
                            }
                        }
                        _ => std::cmp::Ordering::Equal,
                    }),
                    2 => sorted.sort_by(|a, b| match (a, b) {
                        (MetaValue::Bool(a), MetaValue::Bool(b)) => {
                            if reverse {
                                b.cmp(a)
                            } else {
                                a.cmp(b)
                            }
                        }
                        _ => std::cmp::Ordering::Equal,
                    }),
                    3 => sorted.sort_by(|a, b| match (a, b) {
                        (MetaValue::Str(a), MetaValue::Str(b)) => {
                            if reverse {
                                b.cmp(a)
                            } else {
                                a.cmp(b)
                            }
                        }
                        _ => std::cmp::Ordering::Equal,
                    }),
                    _ => {}
                }
                Ok(MetaValue::List(sorted))
            }
            MetaBuiltin::Sum | MetaBuiltin::Product => {
                let name = builtin.as_str();
                let MetaValue::List(items) = &values[0] else {
                    return Err(self.type_error(format!("`{name}` requires a List operand")));
                };
                let mut acc: i64 = if matches!(builtin, MetaBuiltin::Sum) {
                    0
                } else {
                    1
                };
                for item in items {
                    let MetaValue::Int(value) = item else {
                        return Err(
                            self.type_error(format!("`{name}` requires a List of Int values"))
                        );
                    };
                    acc = if matches!(builtin, MetaBuiltin::Sum) {
                        acc.checked_add(*value)
                    } else {
                        acc.checked_mul(*value)
                    }
                    .ok_or_else(|| MetaError::ArithmeticOverflow {
                        stack: self.stack.clone(),
                    })?;
                }
                Ok(MetaValue::Int(acc))
            }
            MetaBuiltin::Dedup => match &values[0] {
                MetaValue::List(items) => {
                    let mut unique: Vec<MetaValue> = Vec::new();
                    for item in items {
                        if !unique.iter().any(|seen| seen == item) {
                            unique.push(item.clone());
                        }
                    }
                    Ok(MetaValue::List(unique))
                }
                _ => Err(self.type_error("`dedup` requires a List operand")),
            },
            MetaBuiltin::Keys => match &values[0] {
                MetaValue::Record(fields) => Ok(MetaValue::List(
                    fields
                        .iter()
                        .map(|(name, _)| MetaValue::Str(name.clone()))
                        .collect(),
                )),
                _ => Err(self.type_error("`keys` requires a Record operand")),
            },
            MetaBuiltin::Values => match &values[0] {
                MetaValue::Record(fields) => Ok(MetaValue::List(
                    fields.iter().map(|(_, value)| value.clone()).collect(),
                )),
                _ => Err(self.type_error("`values` requires a Record operand")),
            },
            MetaBuiltin::Flatten => match &values[0] {
                MetaValue::List(items) => {
                    let mut total = 0usize;
                    for item in items {
                        let MetaValue::List(inner) = item else {
                            return Err(self.type_error("`flatten` requires a List of List values"));
                        };
                        total = total.saturating_add(inner.len());
                    }
                    let predicted = 1u64.saturating_add(u64::try_from(total).unwrap_or(u64::MAX));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    let mut flat = Vec::with_capacity(total);
                    for item in items {
                        let MetaValue::List(inner) = item else {
                            unreachable!("shape validated above");
                        };
                        flat.extend(inner.iter().cloned());
                    }
                    Ok(MetaValue::List(flat))
                }
                _ => Err(self.type_error("`flatten` requires a List of List values")),
            },
            MetaBuiltin::Zip => match (&values[0], &values[1]) {
                (MetaValue::List(left), MetaValue::List(right)) => {
                    if left.len() != right.len() {
                        return Err(self.type_error("`zip` requires two Lists of equal length"));
                    }
                    let pairs = u64::try_from(left.len()).unwrap_or(u64::MAX);
                    let predicted = 1u64.saturating_add(pairs.saturating_mul(3));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(
                        left.iter()
                            .zip(right.iter())
                            .map(|(l, r)| MetaValue::Tuple(vec![l.clone(), r.clone()]))
                            .collect(),
                    ))
                }
                _ => Err(self.type_error("`zip` requires two List operands")),
            },
            MetaBuiltin::Clamp => match (&values[0], &values[1], &values[2]) {
                (MetaValue::Int(x), MetaValue::Int(lo), MetaValue::Int(hi)) => {
                    if lo > hi {
                        return Err(self.type_error("`clamp` requires lo <= hi"));
                    }
                    Ok(MetaValue::Int((*x).clamp(*lo, *hi)))
                }
                _ => Err(self.type_error("`clamp` requires three Int operands")),
            },
            MetaBuiltin::Sign => match values[0] {
                MetaValue::Int(x) => Ok(MetaValue::Int(match x.cmp(&0) {
                    std::cmp::Ordering::Less => -1,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                })),
                _ => Err(self.type_error("`sign` requires an Int operand")),
            },
            MetaBuiltin::Minimum
            | MetaBuiltin::Maximum
            | MetaBuiltin::MinimumIndex
            | MetaBuiltin::MaximumIndex => {
                let name = builtin.as_str();
                let is_index = matches!(
                    builtin,
                    MetaBuiltin::MinimumIndex | MetaBuiltin::MaximumIndex
                );
                let is_min = matches!(builtin, MetaBuiltin::Minimum | MetaBuiltin::MinimumIndex);
                let message = format!("`{name}` requires a homogeneous List of Int, Bool, or Str");
                let MetaValue::List(items) = &values[0] else {
                    return Err(self.type_error(message.clone()));
                };
                let Some(first) = items.first() else {
                    return Err(MetaError::IndexOutOfBounds {
                        index: 0,
                        len: 0,
                        stack: self.stack.clone(),
                    });
                };
                if !matches!(
                    first,
                    MetaValue::Int(_) | MetaValue::Bool(_) | MetaValue::Str(_)
                ) {
                    return Err(self.type_error(message.clone()));
                }
                let compare = |a: &MetaValue, b: &MetaValue| -> Option<std::cmp::Ordering> {
                    match (a, b) {
                        (MetaValue::Int(x), MetaValue::Int(y)) => Some(x.cmp(y)),
                        (MetaValue::Bool(x), MetaValue::Bool(y)) => Some(x.cmp(y)),
                        (MetaValue::Str(x), MetaValue::Str(y)) => Some(x.cmp(y)),
                        _ => None,
                    }
                };
                let mut best = first;
                let mut best_index = 0usize;
                for (index, item) in items.iter().enumerate().skip(1) {
                    let Some(ordering) = compare(item, best) else {
                        return Err(self.type_error(message.clone()));
                    };
                    if (is_min && ordering == std::cmp::Ordering::Less)
                        || (!is_min && ordering == std::cmp::Ordering::Greater)
                    {
                        best = item;
                        best_index = index;
                    }
                }
                if is_index {
                    Ok(MetaValue::Int(
                        i64::try_from(best_index).unwrap_or(i64::MAX),
                    ))
                } else {
                    Ok(best.clone())
                }
            }
            MetaBuiltin::First | MetaBuiltin::Last => {
                let name = builtin.as_str();
                let is_first = matches!(builtin, MetaBuiltin::First);
                match &values[0] {
                    MetaValue::List(items) => {
                        if items.is_empty() {
                            return Err(MetaError::IndexOutOfBounds {
                                index: 0,
                                len: 0,
                                stack: self.stack.clone(),
                            });
                        }
                        let value = if is_first {
                            &items[0]
                        } else {
                            &items[items.len() - 1]
                        };
                        Ok(value.clone())
                    }
                    MetaValue::Str(text) => {
                        let mut chars = text.chars();
                        let Some(first) = chars.next() else {
                            return Err(MetaError::IndexOutOfBounds {
                                index: 0,
                                len: 0,
                                stack: self.stack.clone(),
                            });
                        };
                        let ch = if is_first {
                            first
                        } else {
                            chars.last().unwrap_or(first)
                        };
                        Ok(MetaValue::Str(ch.to_string()))
                    }
                    _ => Err(self.type_error(format!("`{name}` requires a List or Str operand"))),
                }
            }
            MetaBuiltin::FromBytes => match &values[0] {
                MetaValue::List(items) => {
                    let mut bytes = Vec::with_capacity(items.len());
                    for item in items {
                        let MetaValue::Int(value) = item else {
                            return Err(self.type_error(
                                "`from_bytes` requires a List of Int byte values in 0..=255",
                            ));
                        };
                        let Ok(byte) = u8::try_from(*value) else {
                            return Err(self.type_error(
                                "`from_bytes` requires a List of Int byte values in 0..=255",
                            ));
                        };
                        bytes.push(byte);
                    }
                    let Ok(text) = std::str::from_utf8(&bytes) else {
                        return Err(self.type_error("`from_bytes` requires valid UTF-8 bytes"));
                    };
                    let predicted = 1u64
                        .saturating_add(u64::try_from(text.chars().count()).unwrap_or(u64::MAX));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::Str(text.to_string()))
                }
                _ => {
                    Err(self
                        .type_error("`from_bytes` requires a List of Int byte values in 0..=255"))
                }
            },
            MetaBuiltin::Bytes => match &values[0] {
                MetaValue::Str(text) => {
                    let predicted =
                        1u64.saturating_add(u64::try_from(text.len()).unwrap_or(u64::MAX));
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    Ok(MetaValue::List(
                        text.as_bytes()
                            .iter()
                            .map(|byte| MetaValue::Int(i64::from(*byte)))
                            .collect(),
                    ))
                }
                _ => Err(self.type_error("`bytes` requires a Str operand")),
            },
            MetaBuiltin::PadStart | MetaBuiltin::PadEnd => {
                let name = builtin.as_str();
                let message = || format!("`{name}` requires a Str, an Int width, and a Str fill");
                let (MetaValue::Str(text), MetaValue::Int(width), MetaValue::Str(fill)) =
                    (&values[0], &values[1], &values[2])
                else {
                    return Err(self.type_error(message()));
                };
                let text_len = text.chars().count();
                let Ok(text_len_i64) = i64::try_from(text_len) else {
                    return Err(self.type_error(message()));
                };
                if *width <= text_len_i64 || fill.is_empty() {
                    return Ok(MetaValue::Str(text.clone()));
                }
                let Ok(width_usize) = usize::try_from(*width) else {
                    return Err(self.type_error(message()));
                };
                let predicted = 1u64.saturating_add(u64::try_from(width_usize).unwrap_or(u64::MAX));
                if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                    return Err(self.limit_error(MetaLimit::MemoryCells));
                }
                let needed = width_usize - text_len;
                let fill_chars: Vec<char> = fill.chars().collect();
                let padding: String = (0..needed)
                    .map(|index| fill_chars[index % fill_chars.len()])
                    .collect();
                let result = if matches!(builtin, MetaBuiltin::PadStart) {
                    format!("{padding}{text}")
                } else {
                    format!("{text}{padding}")
                };
                Ok(MetaValue::Str(result))
            }
            MetaBuiltin::FindAll => {
                match (&values[0], &values[1]) {
                    (MetaValue::Str(text), MetaValue::Str(needle)) => {
                        let indices: Vec<i64> = if needle.is_empty() {
                            Vec::new()
                        } else {
                            text.match_indices(needle.as_str())
                                .map(|(offset, _)| i64::try_from(offset).unwrap_or(i64::MAX))
                                .collect()
                        };
                        let predicted =
                            1u64.saturating_add(u64::try_from(indices.len()).unwrap_or(u64::MAX));
                        if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                            return Err(self.limit_error(MetaLimit::MemoryCells));
                        }
                        Ok(MetaValue::List(
                            indices.into_iter().map(MetaValue::Int).collect(),
                        ))
                    }
                    (MetaValue::List(items), needle) => {
                        let mut indices = Vec::new();
                        for (index, item) in items.iter().enumerate() {
                            if item == needle {
                                indices.push(i64::try_from(index).unwrap_or(i64::MAX));
                            }
                        }
                        let predicted =
                            1u64.saturating_add(u64::try_from(indices.len()).unwrap_or(u64::MAX));
                        if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                            return Err(self.limit_error(MetaLimit::MemoryCells));
                        }
                        Ok(MetaValue::List(
                            indices.into_iter().map(MetaValue::Int).collect(),
                        ))
                    }
                    _ => Err(self
                        .type_error("`find_all` requires two Str operands or a List and a value")),
                }
            }
            MetaBuiltin::Chunks | MetaBuiltin::Windows => {
                let name = builtin.as_str();
                let message = || format!("`{name}` requires a List and a positive Int size");
                let (MetaValue::List(items), MetaValue::Int(size)) = (&values[0], &values[1])
                else {
                    return Err(self.type_error(message()));
                };
                if *size <= 0 {
                    return Err(self.type_error(message()));
                }
                let Ok(size) = usize::try_from(*size) else {
                    return Err(self.type_error(message()));
                };
                if matches!(builtin, MetaBuiltin::Chunks) {
                    let num_chunks = if items.is_empty() {
                        0
                    } else {
                        items.len().div_ceil(size)
                    };
                    let elem_cells = items
                        .iter()
                        .fold(0u64, |total, item| total.saturating_add(item.cell_count()));
                    let predicted = 1u64
                        .saturating_add(u64::try_from(num_chunks).unwrap_or(u64::MAX))
                        .saturating_add(elem_cells);
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    let chunks = items
                        .chunks(size)
                        .map(|chunk| MetaValue::List(chunk.to_vec()))
                        .collect();
                    Ok(MetaValue::List(chunks))
                } else {
                    let num_windows = if size > items.len() {
                        0
                    } else {
                        items.len() - size + 1
                    };
                    let mut window_cells = 0u64;
                    for start in 0..num_windows {
                        let mut cells = 1u64;
                        for item in &items[start..start + size] {
                            cells = cells.saturating_add(item.cell_count());
                        }
                        window_cells = window_cells.saturating_add(cells);
                    }
                    let predicted = 1u64.saturating_add(window_cells);
                    if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                        return Err(self.limit_error(MetaLimit::MemoryCells));
                    }
                    let windows = items
                        .windows(size)
                        .map(|window| MetaValue::List(window.to_vec()))
                        .collect();
                    Ok(MetaValue::List(windows))
                }
            }
            MetaBuiltin::Take | MetaBuiltin::Drop => {
                let name = builtin.as_str();
                let is_take = matches!(builtin, MetaBuiltin::Take);
                match (&values[0], &values[1]) {
                    (MetaValue::List(items), MetaValue::Int(count)) => {
                        let take_len = if *count <= 0 {
                            0usize
                        } else {
                            usize::try_from(*count)
                                .unwrap_or(usize::MAX)
                                .min(items.len())
                        };
                        let (start, end) = if is_take {
                            (0usize, take_len)
                        } else {
                            (take_len, items.len())
                        };
                        let predicted =
                            1u64.saturating_add(u64::try_from(end - start).unwrap_or(u64::MAX));
                        if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                            return Err(self.limit_error(MetaLimit::MemoryCells));
                        }
                        Ok(MetaValue::List(items[start..end].to_vec()))
                    }
                    (MetaValue::Str(text), MetaValue::Int(count)) => {
                        let chars: Vec<char> = text.chars().collect();
                        let take_len = if *count <= 0 {
                            0usize
                        } else {
                            usize::try_from(*count)
                                .unwrap_or(usize::MAX)
                                .min(chars.len())
                        };
                        let (start, end) = if is_take {
                            (0usize, take_len)
                        } else {
                            (take_len, chars.len())
                        };
                        let predicted =
                            1u64.saturating_add(u64::try_from(end - start).unwrap_or(u64::MAX));
                        if self.memory_cells.saturating_add(predicted) > self.limits.memory_cells {
                            return Err(self.limit_error(MetaLimit::MemoryCells));
                        }
                        Ok(MetaValue::Str(chars[start..end].iter().collect()))
                    }
                    _ => Err(self.type_error(format!(
                        "`{name}` requires a List or Str and an Int operand"
                    ))),
                }
            }
            MetaBuiltin::HasKey => match (&values[0], &values[1]) {
                (MetaValue::Record(fields), MetaValue::Str(key)) => {
                    Ok(MetaValue::Bool(fields.iter().any(|(name, _)| name == key)))
                }
                _ => Err(self.type_error("`has_key` requires a Record and a Str operand")),
            },
            MetaBuiltin::GetOr => {
                match (&values[0], &values[1], &values[2]) {
                    (MetaValue::Record(fields), MetaValue::Str(key), default) => {
                        let value = fields
                            .iter()
                            .find(|(name, _)| name == key)
                            .map(|(_, value)| value.clone())
                            .unwrap_or_else(|| default.clone());
                        Ok(value)
                    }
                    _ => Err(self
                        .type_error("`get_or` requires a Record, a Str key, and a default value")),
                }
            }
        }
    }

    fn eval_decl(
        &self,
        name: &str,
        kind: Option<DeclKind>,
        field: MetaDeclField,
    ) -> Result<MetaValue, MetaError> {
        let Some(schema) = self.context.schema else {
            return Err(MetaError::MissingContext {
                stack: self.stack.clone(),
            });
        };
        let declaration = schema
            .declarations
            .iter()
            .find(|decl| decl.name == name && kind.map_or(true, |kind| decl.kind == kind))
            .filter(|decl| decl.visible || self.context.capabilities.private_declarations);
        let value = match (declaration, field) {
            (None, MetaDeclField::Exists) => MetaValue::Bool(false),
            (
                None,
                MetaDeclField::AttributeNames
                | MetaDeclField::FieldNames
                | MetaDeclField::VariantNames
                | MetaDeclField::MethodNames
                | MetaDeclField::TypeParams
                | MetaDeclField::ParamNames
                | MetaDeclField::FieldTypes
                | MetaDeclField::ParamTypes
                | MetaDeclField::AttributeArgs
                | MetaDeclField::VariantFieldTypes
                | MetaDeclField::MethodTypeParams
                | MetaDeclField::MethodParamNames
                | MetaDeclField::MethodParamTypes
                | MetaDeclField::MethodRets
                | MetaDeclField::FieldAttributeNames
                | MetaDeclField::FieldAttributeArgs
                | MetaDeclField::VariantAttributeNames
                | MetaDeclField::VariantAttributeArgs
                | MetaDeclField::MethodAttributeNames
                | MetaDeclField::MethodAttributeArgs
                | MetaDeclField::FieldLines
                | MetaDeclField::FieldCols
                | MetaDeclField::VariantLines
                | MetaDeclField::VariantCols
                | MetaDeclField::MethodLines
                | MetaDeclField::MethodCols,
            ) => MetaValue::List(Vec::new()),
            (
                None,
                MetaDeclField::Kind
                | MetaDeclField::Ret
                | MetaDeclField::Ty
                | MetaDeclField::ImplTrait
                | MetaDeclField::ImplTarget,
            ) => MetaValue::Str(String::new()),
            (None, MetaDeclField::Visible) => MetaValue::Bool(false),
            (None, _) => MetaValue::Int(0),
            (Some(_), MetaDeclField::Exists) => MetaValue::Bool(true),
            (Some(decl), MetaDeclField::Kind) => MetaValue::Str(decl.kind.as_str().to_string()),
            (Some(decl), MetaDeclField::Visible) => MetaValue::Bool(decl.visible),
            (Some(decl), MetaDeclField::FieldCount) => {
                MetaValue::Int(i64::try_from(decl.fields.len()).unwrap_or(i64::MAX))
            }
            (Some(decl), MetaDeclField::VariantCount) => {
                MetaValue::Int(i64::try_from(decl.variants.len()).unwrap_or(i64::MAX))
            }
            (Some(decl), MetaDeclField::MethodCount) => {
                MetaValue::Int(i64::try_from(decl.methods.len()).unwrap_or(i64::MAX))
            }
            (Some(decl), MetaDeclField::AttributeCount) => {
                MetaValue::Int(i64::try_from(decl.attributes.len()).unwrap_or(i64::MAX))
            }
            (Some(decl), MetaDeclField::AttributeNames) => MetaValue::List(
                decl.attributes
                    .iter()
                    .map(|attribute| MetaValue::Str(attribute.name.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::FieldNames) => MetaValue::List(
                decl.fields
                    .iter()
                    .map(|field| MetaValue::Str(field.name.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::VariantNames) => MetaValue::List(
                decl.variants
                    .iter()
                    .map(|variant| MetaValue::Str(variant.name.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodNames) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| MetaValue::Str(method.name.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::TypeParams) => MetaValue::List(
                decl.type_params
                    .iter()
                    .map(|param| MetaValue::Str(param.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::ParamNames) => MetaValue::List(
                decl.params
                    .iter()
                    .map(|(name, _)| MetaValue::Str(name.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::Ret) => {
                MetaValue::Str(decl.ret.clone().unwrap_or_default())
            }
            (Some(decl), MetaDeclField::Ty) => MetaValue::Str(decl.ty.clone().unwrap_or_default()),
            (Some(decl), MetaDeclField::FieldTypes) => MetaValue::List(
                decl.fields
                    .iter()
                    .map(|field| MetaValue::Str(field.ty.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::ParamTypes) => MetaValue::List(
                decl.params
                    .iter()
                    .map(|(_, ty)| MetaValue::Str(ty.clone()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::ImplTrait) => {
                MetaValue::Str(decl.impl_trait.clone().unwrap_or_default())
            }
            (Some(decl), MetaDeclField::ImplTarget) => {
                MetaValue::Str(decl.impl_target.clone().unwrap_or_default())
            }
            (Some(decl), MetaDeclField::AttributeArgs) => MetaValue::List(
                decl.attributes
                    .iter()
                    .map(|attribute| {
                        MetaValue::List(
                            attribute
                                .args
                                .iter()
                                .map(|arg| MetaValue::Str(arg.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::VariantFieldTypes) => MetaValue::List(
                decl.variants
                    .iter()
                    .map(|variant| {
                        MetaValue::List(
                            variant
                                .fields
                                .iter()
                                .map(|field| MetaValue::Str(field.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodTypeParams) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| {
                        MetaValue::List(
                            method
                                .type_params
                                .iter()
                                .map(|param| MetaValue::Str(param.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodParamNames) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| {
                        MetaValue::List(
                            method
                                .params
                                .iter()
                                .map(|(name, _)| MetaValue::Str(name.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodParamTypes) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| {
                        MetaValue::List(
                            method
                                .params
                                .iter()
                                .map(|(_, ty)| MetaValue::Str(ty.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodRets) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| MetaValue::Str(method.ret.clone().unwrap_or_default()))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::Line) => MetaValue::Int(i64::from(decl.span.line)),
            (Some(decl), MetaDeclField::Col) => MetaValue::Int(i64::from(decl.span.col)),
            (Some(decl), MetaDeclField::Source) => MetaValue::Int(i64::from(decl.span.source)),
            (Some(decl), MetaDeclField::FieldAttributeNames) => MetaValue::List(
                decl.fields
                    .iter()
                    .map(|field| {
                        MetaValue::List(
                            field
                                .attributes
                                .iter()
                                .map(|attribute| MetaValue::Str(attribute.name.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::FieldAttributeArgs) => MetaValue::List(
                decl.fields
                    .iter()
                    .map(|field| {
                        MetaValue::List(
                            field
                                .attributes
                                .iter()
                                .map(|attribute| {
                                    MetaValue::List(
                                        attribute
                                            .args
                                            .iter()
                                            .map(|arg| MetaValue::Str(arg.clone()))
                                            .collect(),
                                    )
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::VariantAttributeNames) => MetaValue::List(
                decl.variants
                    .iter()
                    .map(|variant| {
                        MetaValue::List(
                            variant
                                .attributes
                                .iter()
                                .map(|attribute| MetaValue::Str(attribute.name.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::VariantAttributeArgs) => MetaValue::List(
                decl.variants
                    .iter()
                    .map(|variant| {
                        MetaValue::List(
                            variant
                                .attributes
                                .iter()
                                .map(|attribute| {
                                    MetaValue::List(
                                        attribute
                                            .args
                                            .iter()
                                            .map(|arg| MetaValue::Str(arg.clone()))
                                            .collect(),
                                    )
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodAttributeNames) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| {
                        MetaValue::List(
                            method
                                .attributes
                                .iter()
                                .map(|attribute| MetaValue::Str(attribute.name.clone()))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodAttributeArgs) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| {
                        MetaValue::List(
                            method
                                .attributes
                                .iter()
                                .map(|attribute| {
                                    MetaValue::List(
                                        attribute
                                            .args
                                            .iter()
                                            .map(|arg| MetaValue::Str(arg.clone()))
                                            .collect(),
                                    )
                                })
                                .collect(),
                        )
                    })
                    .collect(),
            ),
            (Some(decl), MetaDeclField::FieldLines) => MetaValue::List(
                decl.fields
                    .iter()
                    .map(|field| MetaValue::Int(i64::from(field.span.line)))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::FieldCols) => MetaValue::List(
                decl.fields
                    .iter()
                    .map(|field| MetaValue::Int(i64::from(field.span.col)))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::VariantLines) => MetaValue::List(
                decl.variants
                    .iter()
                    .map(|variant| MetaValue::Int(i64::from(variant.span.line)))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::VariantCols) => MetaValue::List(
                decl.variants
                    .iter()
                    .map(|variant| MetaValue::Int(i64::from(variant.span.col)))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodLines) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| MetaValue::Int(i64::from(method.span.line)))
                    .collect(),
            ),
            (Some(decl), MetaDeclField::MethodCols) => MetaValue::List(
                decl.methods
                    .iter()
                    .map(|method| MetaValue::Int(i64::from(method.span.col)))
                    .collect(),
            ),
        };
        Ok(value)
    }

    fn eval_binary(
        &mut self,
        op: MetaBinaryOp,
        lhs: &MetaExpr,
        rhs: &MetaExpr,
    ) -> Result<MetaValue, MetaError> {
        if matches!(op, MetaBinaryOp::And | MetaBinaryOp::Or) {
            let left = self.eval(lhs)?;
            let MetaValue::Bool(left) = left else {
                return Err(self.type_error("boolean operator requires Bool operands"));
            };
            if matches!(
                (op, left),
                (MetaBinaryOp::And, false) | (MetaBinaryOp::Or, true)
            ) {
                return Ok(MetaValue::Bool(left));
            }
            let right = self.eval(rhs)?;
            let MetaValue::Bool(right) = right else {
                return Err(self.type_error("boolean operator requires Bool operands"));
            };
            return Ok(MetaValue::Bool(right));
        }
        let left = self.eval(lhs)?;
        let right = self.eval(rhs)?;
        match op {
            MetaBinaryOp::Add => match (left, right) {
                (MetaValue::Int(a), MetaValue::Int(b)) => a
                    .checked_add(b)
                    .map(MetaValue::Int)
                    .ok_or_else(|| MetaError::ArithmeticOverflow {
                        stack: self.stack.clone(),
                    }),
                (MetaValue::Str(a), MetaValue::Str(b)) => Ok(MetaValue::Str(format!("{a}{b}"))),
                _ => Err(self.type_error("`+` requires two Int or two Str operands")),
            },
            MetaBinaryOp::Sub | MetaBinaryOp::Mul | MetaBinaryOp::Div | MetaBinaryOp::Mod => {
                let (MetaValue::Int(a), MetaValue::Int(b)) = (left, right) else {
                    if matches!(op, MetaBinaryOp::Sub | MetaBinaryOp::Mul) {
                        return Err(self.type_error("arithmetic operator requires Int operands"));
                    }
                    return Err(self.type_error("division operator requires Int operands"));
                };
                let result = match op {
                    MetaBinaryOp::Sub => a.checked_sub(b),
                    MetaBinaryOp::Mul => a.checked_mul(b),
                    MetaBinaryOp::Div => {
                        if b == 0 {
                            return Err(MetaError::DivisionByZero {
                                stack: self.stack.clone(),
                            });
                        }
                        a.checked_div(b)
                    }
                    MetaBinaryOp::Mod => {
                        if b == 0 {
                            return Err(MetaError::DivisionByZero {
                                stack: self.stack.clone(),
                            });
                        }
                        a.checked_rem(b)
                    }
                    _ => unreachable!(),
                };
                result
                    .map(MetaValue::Int)
                    .ok_or_else(|| MetaError::ArithmeticOverflow {
                        stack: self.stack.clone(),
                    })
            }
            MetaBinaryOp::Eq | MetaBinaryOp::Ne => {
                if std::mem::discriminant(&left) != std::mem::discriminant(&right) {
                    return Err(self.type_error("equality operands must have the same type"));
                }
                let equal = left == right;
                Ok(MetaValue::Bool(if matches!(op, MetaBinaryOp::Eq) {
                    equal
                } else {
                    !equal
                }))
            }
            MetaBinaryOp::Lt | MetaBinaryOp::Le | MetaBinaryOp::Gt | MetaBinaryOp::Ge => {
                let ordering = match (&left, &right) {
                    (MetaValue::Int(a), MetaValue::Int(b)) => a.cmp(b),
                    (MetaValue::Str(a), MetaValue::Str(b)) => a.cmp(b),
                    _ => {
                        return Err(self
                            .type_error("ordering operators require two Int or two Str operands"));
                    }
                };
                let answer = match op {
                    MetaBinaryOp::Lt => ordering.is_lt(),
                    MetaBinaryOp::Le => ordering.is_le(),
                    MetaBinaryOp::Gt => ordering.is_gt(),
                    MetaBinaryOp::Ge => ordering.is_ge(),
                    _ => unreachable!(),
                };
                Ok(MetaValue::Bool(answer))
            }
            MetaBinaryOp::And | MetaBinaryOp::Or => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use crate::parser;

    fn parse(source: &str) -> ast::Program {
        parser::parse(&lexer::lex(source).expect("source lexes")).expect("source parses")
    }

    fn record_fields(value: &CanonicalValue) -> &[(String, CanonicalValue)] {
        match value {
            CanonicalValue::Record(fields) => fields,
            other => panic!("expected record, got {other:?}"),
        }
    }

    #[test]
    fn reflection_schema_covers_declarations_members_and_attributes() {
        let source = "module app\n\n@derive(Eq, Show)\n@doc(\"point\")\npub struct Point:\n    @range(0, 10)\n    pub x: Int\n    y: Bool\n\n@flags\nenum Shape:\n    @unit\n    Dot\n    Line(Int, Int)\n\n@marker\ntrait Named:\n    @sig(\"name\")\n    def name(self: ref Self) -> Int:\n\nimpl Named for Point:\n    @fast\n    def Point.name(self: ref Point) -> Int:\n        return self.x\n\n@pure\nconst LIMIT: Int = 3\n\n@entry\npub def helper[T: Eq](value: T, count: Int) -> T:\n    return value\n\n@smoke\ntest \"main\":\n    assert LIMIT > 0\n";
        let program = parse(source);
        let schema = reflect_program(&program, program.module.as_ref().map(|m| m.name.as_str()));
        assert_eq!(schema.module.as_deref(), Some("app"));
        let kinds: Vec<DeclKind> = schema.declarations.iter().map(|d| d.kind).collect();
        assert_eq!(
            kinds,
            vec![
                DeclKind::Struct,
                DeclKind::Enum,
                DeclKind::Trait,
                DeclKind::Impl,
                DeclKind::Const,
                DeclKind::Function,
                DeclKind::Test,
            ]
        );
        let point = &schema.declarations[0];
        assert!(point.visible);
        assert_eq!(point.attributes.len(), 2);
        assert_eq!(point.attributes[0].name, "derive");
        assert_eq!(point.attributes[0].args, vec!["Eq", "Show"]);
        assert_eq!(point.fields[0].attributes[0].args, vec!["0", "10"]);
        let shape = &schema.declarations[1];
        assert_eq!(shape.attributes[0].name, "flags");
        assert_eq!(shape.variants[1].fields, vec!["Int", "Int"]);
        assert_eq!(shape.variants[0].attributes[0].name, "unit");
        let named = &schema.declarations[2];
        assert_eq!(named.methods[0].name, "name");
        assert_eq!(
            named.methods[0].params,
            vec![("self".to_string(), "ref Self".to_string())]
        );
        assert_eq!(named.methods[0].ret.as_deref(), Some("Int"));
        assert_eq!(named.methods[0].attributes[0].name, "sig");
        assert_eq!(named.methods[0].attributes[0].args, vec!["\"name\""]);
        let implementation = &schema.declarations[3];
        assert_eq!(implementation.name, "Named for Point");
        assert_eq!(implementation.impl_trait.as_deref(), Some("Named"));
        assert_eq!(implementation.impl_target.as_deref(), Some("Point"));
        assert_eq!(implementation.methods[0].name, "Point.name");
        assert_eq!(implementation.methods[0].attributes[0].name, "fast");
        let limit = &schema.declarations[4];
        assert_eq!(limit.ty.as_deref(), Some("Int"));
        assert_eq!(limit.attributes[0].name, "pure");
        let helper = &schema.declarations[5];
        assert_eq!(helper.type_params, vec!["T: Eq"]);
        assert_eq!(
            helper.params,
            vec![
                ("value".to_string(), "T".to_string()),
                ("count".to_string(), "Int".to_string()),
            ]
        );
        assert_eq!(helper.ret.as_deref(), Some("T"));
        assert_eq!(helper.attributes[0].name, "entry");
        let smoke = &schema.declarations[6];
        assert_eq!(smoke.kind, DeclKind::Test);
        assert_eq!(smoke.name, "main");
        assert_eq!(smoke.attributes[0].name, "smoke");

        let record = schema.canonical_record();
        assert_eq!(record.version, REFLECTION_SCHEMA_VERSION);
        assert_eq!(record.encode(), schema.canonical_record().encode());
        assert_eq!(record.digest_hex().len(), 32);
        let names: Vec<&str> = record
            .fields
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(names, vec!["module", "declarations"]);
        let CanonicalValue::List(declarations) = &record.fields[1].1 else {
            panic!("declarations must be a list");
        };
        let decl_fields = record_fields(&declarations[0]);
        let decl_names: Vec<&str> = decl_fields.iter().map(|(name, _)| name.as_str()).collect();
        assert_eq!(
            decl_names,
            vec![
                "kind",
                "name",
                "visible",
                "type_params",
                "params",
                "ret",
                "ty",
                "impl_trait",
                "impl_target",
                "fields",
                "variants",
                "methods",
                "attributes",
                "span",
            ]
        );
    }

    #[test]
    fn reflection_schema_ignores_bodies_and_const_values() {
        let first = parse(
            "const LIMIT: Int = 3\n\ndef helper(x: Int) -> Int:\n    return x\n\ntest \"t\":\n    assert True\n",
        );
        let second = parse(
            "const LIMIT: Int = 99\n\ndef helper(x: Int) -> Int:\n    return x + 1\n\ntest \"t\":\n    assert LIMIT > 0\n",
        );
        let first_schema = reflect_program(&first, None);
        let second_schema = reflect_program(&second, None);
        assert_eq!(first_schema, second_schema);
        assert_eq!(
            first_schema.canonical_record().encode(),
            second_schema.canonical_record().encode()
        );
    }

    #[test]
    fn meta_string_builtins_convert_and_search_deterministically() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        assert_eq!(
            call(MetaBuiltin::ToStr, vec![MetaExpr::Int(-42)]).expect("int converts"),
            MetaValue::Str("-42".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::ToStr, vec![MetaExpr::Bool(true)]).expect("bool converts"),
            MetaValue::Str("true".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::ToStr, vec![MetaExpr::Bool(false)]).expect("bool converts"),
            MetaValue::Str("false".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::ToStr,
                vec![MetaExpr::Str("caf\u{e9}".to_string())]
            )
            .expect("str passes through"),
            MetaValue::Str("caf\u{e9}".to_string())
        );
        assert!(matches!(
            call(MetaBuiltin::ToStr, vec![MetaExpr::List(Vec::new())]).unwrap_err(),
            MetaError::TypeMismatch { .. }
        ));
        assert!(matches!(
            call(
                MetaBuiltin::ToStr,
                vec![MetaExpr::Int(1), MetaExpr::Int(2)]
            )
            .unwrap_err(),
            MetaError::ArityMismatch {
                builtin,
                expected: 1,
                actual: 2,
                ..
            } if builtin == "to_str"
        ));
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str("ness".to_string())
                ]
            )
            .expect("substring finds"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str(String::new())
                ]
            )
            .expect("empty needle finds"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str("x".to_string())
                ]
            )
            .expect("missing substring"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![
                    MetaExpr::Str("caf\u{e9}".to_string()),
                    MetaExpr::Str("\u{e9}".to_string())
                ]
            )
            .expect("utf8 substring"),
            MetaValue::Bool(true)
        );
        let error = call(
            MetaBuiltin::Contains,
            vec![MetaExpr::Str("a".to_string()), MetaExpr::Int(1)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("contains"));
        assert!(matches!(
            call(MetaBuiltin::Contains, vec![MetaExpr::Str("a".to_string())]).unwrap_err(),
            MetaError::ArityMismatch { .. }
        ));
    }

    #[test]
    fn meta_starts_with_and_ends_with_accept_list_operands() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::StartsWith,
                vec![list(&[1, 2, 3]), list(&[1, 2])]
            )
            .expect("list prefix"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::StartsWith,
                vec![list(&[1, 2, 3]), list(&[2, 3])]
            )
            .expect("list non-prefix"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::StartsWith, vec![list(&[1, 2]), list(&[])]).expect("empty prefix"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::StartsWith,
                vec![list(&[1, 2]), list(&[1, 2, 3])]
            )
            .expect("longer prefix"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::EndsWith, vec![list(&[1, 2, 3]), list(&[2, 3])])
                .expect("list suffix"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::EndsWith, vec![list(&[1, 2, 3]), list(&[1, 2])])
                .expect("list non-suffix"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::EndsWith, vec![list(&[1, 2]), list(&[])]).expect("empty suffix"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::EndsWith, vec![list(&[1, 2]), list(&[1, 2, 3])])
                .expect("longer suffix"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(
                MetaBuiltin::EndsWith,
                vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                    ]),
                    MetaExpr::List(vec![MetaExpr::Str("b".to_string())]),
                ]
            )
            .expect("string list suffix"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::StartsWith,
                vec![
                    MetaExpr::List(vec![MetaExpr::Tuple(vec![
                        MetaExpr::Int(1),
                        MetaExpr::Bool(true),
                    ])]),
                    MetaExpr::List(vec![MetaExpr::Tuple(vec![
                        MetaExpr::Int(1),
                        MetaExpr::Bool(true),
                    ])]),
                ]
            )
            .expect("tuple list prefix"),
            MetaValue::Bool(true)
        );
        for builtin in [MetaBuiltin::StartsWith, MetaBuiltin::EndsWith] {
            for args in [
                vec![list(&[1]), MetaExpr::Int(1)],
                vec![MetaExpr::Int(1), list(&[1])],
                vec![list(&[1]), MetaExpr::Str("1".to_string())],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [vec![list(&[1])], vec![list(&[1]), list(&[2]), list(&[3])]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 2,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_string_predicate_builtins_match_prefixes_and_suffixes() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::StartsWith, vec![text("harness"), text("har")])
                .expect("prefix matches"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::StartsWith, vec![text("harness"), text("ness")]).expect("non-prefix"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::StartsWith, vec![text("harness"), text("")])
                .expect("empty prefix matches"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::EndsWith, vec![text("harness"), text("ness")])
                .expect("suffix matches"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::EndsWith, vec![text("harness"), text("har")]).expect("non-suffix"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::EndsWith, vec![text("harness"), text("")])
                .expect("empty suffix matches"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::StartsWith,
                vec![text("caf\u{e9}"), text("caf")]
            )
            .expect("utf8 prefix"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::EndsWith,
                vec![text("caf\u{e9}"), text("\u{e9}")]
            )
            .expect("utf8 suffix"),
            MetaValue::Bool(true)
        );
        let error = call(MetaBuiltin::StartsWith, vec![text("a"), MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("starts_with"));
        let error = call(MetaBuiltin::EndsWith, vec![text("a")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "ends_with"
        ));
        assert!(matches!(
            call(
                MetaBuiltin::StartsWith,
                vec![MetaExpr::List(Vec::new()), text("a")]
            )
            .unwrap_err(),
            MetaError::TypeMismatch { .. }
        ));
    }

    #[test]
    fn meta_replace_list_extension() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        let list = |items: Vec<MetaExpr>| MetaExpr::List(items);
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![
                    list(vec![
                        MetaExpr::Int(1),
                        MetaExpr::Int(2),
                        MetaExpr::Int(1),
                        MetaExpr::Int(3),
                    ]),
                    MetaExpr::Int(1),
                    MetaExpr::Int(9),
                ]
            )
            .expect("replace int elements"),
            MetaValue::List(vec![
                MetaValue::Int(9),
                MetaValue::Int(2),
                MetaValue::Int(9),
                MetaValue::Int(3),
            ])
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![
                    list(vec![MetaExpr::Int(2), MetaExpr::Int(3)]),
                    MetaExpr::Int(1),
                    MetaExpr::Int(9),
                ]
            )
            .expect("absent replace keeps list"),
            MetaValue::List(vec![MetaValue::Int(2), MetaValue::Int(3)])
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![
                    list(vec![text("a"), text("b"), text("a")]),
                    text("a"),
                    text("xy"),
                ]
            )
            .expect("replace string elements"),
            MetaValue::List(vec![
                MetaValue::Str("xy".to_string()),
                MetaValue::Str("b".to_string()),
                MetaValue::Str("xy".to_string()),
            ])
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![
                    list(vec![MetaExpr::Bool(true), MetaExpr::Bool(false)]),
                    MetaExpr::Bool(true),
                    MetaExpr::Bool(false),
                ]
            )
            .expect("replace bool elements"),
            MetaValue::List(vec![MetaValue::Bool(false), MetaValue::Bool(false)])
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![list(Vec::new()), MetaExpr::Int(1), MetaExpr::Int(2)]
            )
            .expect("replace empty list"),
            MetaValue::List(Vec::new())
        );
        let error = call(
            MetaBuiltin::Replace,
            vec![MetaExpr::Int(1), text("a"), text("b")],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("replace"));
        let error = call(
            MetaBuiltin::Replace,
            vec![text("abc"), MetaExpr::Int(1), MetaExpr::Int(2)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("replace"));
        let error = call(
            MetaBuiltin::Replace,
            vec![list(vec![MetaExpr::Int(1)]), MetaExpr::Int(1)],
        )
        .unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 3,
                actual: 2,
                ..
            } if builtin == "replace"
        ));
        let limits = MetaLimits {
            memory_cells: 1,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Replace,
                args: vec![
                    list(vec![MetaExpr::Int(1), MetaExpr::Int(2), MetaExpr::Int(3)]),
                    MetaExpr::Int(1),
                    MetaExpr::Int(9),
                ],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_string_transform_builtins_index_and_replace_deterministically() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::IndexOf, vec![text("abracadabra"), text("cad")])
                .expect("substring index"),
            MetaValue::Int(4)
        );
        assert_eq!(
            call(MetaBuiltin::IndexOf, vec![text("abracadabra"), text("zzz")])
                .expect("missing substring"),
            MetaValue::Int(-1)
        );
        assert_eq!(
            call(MetaBuiltin::IndexOf, vec![text("abracadabra"), text("")]).expect("empty needle"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(
                MetaBuiltin::IndexOf,
                vec![text("caf\u{e9}"), text("\u{e9}")]
            )
            .expect("utf8 byte offset"),
            MetaValue::Int(3)
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![text("a-b-a"), text("a"), text("xy")]
            )
            .expect("replace all"),
            MetaValue::Str("xy-b-xy".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![text("aaa"), text("aa"), text("b")]
            )
            .expect("non-overlapping replace"),
            MetaValue::Str("ba".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![text("harness"), text("zzz"), text("x")]
            )
            .expect("absent replace"),
            MetaValue::Str("harness".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![text("harness"), text(""), text("x")]
            )
            .expect("empty needle replace"),
            MetaValue::Str("harness".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Replace,
                vec![text("caf\u{e9}!"), text("\u{e9}"), text("e")]
            )
            .expect("utf8 replace"),
            MetaValue::Str("cafe!".to_string())
        );
        let error = call(MetaBuiltin::IndexOf, vec![text("a"), MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("index_of"));
        let error = call(MetaBuiltin::IndexOf, vec![text("a")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "index_of"
        ));
        let error = call(
            MetaBuiltin::Replace,
            vec![text("a"), text("b"), MetaExpr::Bool(true)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("replace"));
        let error = call(MetaBuiltin::Replace, vec![text("a"), text("b")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 3,
                actual: 2,
                ..
            } if builtin == "replace"
        ));
    }

    #[test]
    fn meta_string_split_and_join_builtins_round_trip() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        let list = |items: &[&str]| {
            MetaExpr::List(
                items
                    .iter()
                    .map(|item| MetaExpr::Str((*item).to_string()))
                    .collect(),
            )
        };
        assert_eq!(
            call(MetaBuiltin::Split, vec![text("a,,b"), text(",")])
                .expect("split preserves empty fields"),
            MetaValue::List(vec![
                MetaValue::Str("a".to_string()),
                MetaValue::Str(String::new()),
                MetaValue::Str("b".to_string()),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Split, vec![text("harness"), text("")]).expect("empty separator"),
            MetaValue::List(vec![MetaValue::Str("harness".to_string())])
        );
        assert_eq!(
            call(MetaBuiltin::Split, vec![text(""), text(",")]).expect("empty input"),
            MetaValue::List(vec![MetaValue::Str(String::new())])
        );
        assert_eq!(
            call(
                MetaBuiltin::Split,
                vec![text("caf\u{e9}!\u{e9}"), text("\u{e9}")]
            )
            .expect("utf8 split"),
            MetaValue::List(vec![
                MetaValue::Str("caf".to_string()),
                MetaValue::Str("!".to_string()),
                MetaValue::Str(String::new()),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Join, vec![list(&["a", "", "b"]), text(",")]).expect("join"),
            MetaValue::Str("a,,b".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Join, vec![list(&[]), text(",")]).expect("empty join"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(MetaBuiltin::Join, vec![list(&["caf\u{e9}"]), text("-")]).expect("single join"),
            MetaValue::Str("caf\u{e9}".to_string())
        );
        let error = call(MetaBuiltin::Split, vec![text("a")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "split"
        ));
        let error = call(MetaBuiltin::Split, vec![text("a"), MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("split"));
        let error = call(
            MetaBuiltin::Join,
            vec![MetaExpr::List(vec![MetaExpr::Int(1)]), text(",")],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("join"));
        let error = call(MetaBuiltin::Join, vec![text("a"), text(",")]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("join"));
        let error = call(MetaBuiltin::Join, vec![list(&["a"])]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "join"
        ));
    }

    #[test]
    fn meta_trim_start_and_trim_end_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::TrimStart, vec![text("  harness\t\n")])
                .expect("trim start whitespace"),
            MetaValue::Str("harness\t\n".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::TrimEnd, vec![text("  harness\t\n")]).expect("trim end whitespace"),
            MetaValue::Str("  harness".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::TrimStart, vec![text("no-space")]).expect("trim start unchanged"),
            MetaValue::Str("no-space".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::TrimEnd, vec![text("no-space")]).expect("trim end unchanged"),
            MetaValue::Str("no-space".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::TrimStart, vec![text("   ")]).expect("trim start all whitespace"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(MetaBuiltin::TrimEnd, vec![text("   ")]).expect("trim end all whitespace"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(MetaBuiltin::TrimStart, vec![text("\u{a0}x y")]).expect("trim start unicode"),
            MetaValue::Str("x y".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::TrimEnd, vec![text("x y\u{a0}")]).expect("trim end unicode"),
            MetaValue::Str("x y".to_string())
        );
        for builtin in [MetaBuiltin::TrimStart, MetaBuiltin::TrimEnd] {
            let error = call(builtin, vec![MetaExpr::Int(1)]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains(builtin.as_str()));
            let error = call(builtin, vec![text("a"), text("b")]).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin: name,
                    expected: 1,
                    actual: 2,
                    ..
                } if name == builtin.as_str()
            ));
        }
    }

    #[test]
    fn meta_string_normalization_builtins_trim_and_case() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::Trim, vec![text("  harness\t\n")]).expect("trim whitespace"),
            MetaValue::Str("harness".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Trim, vec![text("no-space")]).expect("trim unchanged"),
            MetaValue::Str("no-space".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Trim, vec![text("   ")]).expect("trim all whitespace"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(MetaBuiltin::Trim, vec![text("\u{e9} x \u{e9}")]).expect("internal preserved"),
            MetaValue::Str("\u{e9} x \u{e9}".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::ToLower, vec![text("HaRness")]).expect("lower ascii"),
            MetaValue::Str("harness".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::ToLower, vec![text("CAF\u{c9}")]).expect("lower utf8"),
            MetaValue::Str("caf\u{e9}".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::ToUpper, vec![text("harness")]).expect("upper ascii"),
            MetaValue::Str("HARNESS".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::ToUpper, vec![text("caf\u{e9}")]).expect("upper utf8"),
            MetaValue::Str("CAF\u{c9}".to_string())
        );
        for builtin in [
            MetaBuiltin::Trim,
            MetaBuiltin::ToLower,
            MetaBuiltin::ToUpper,
        ] {
            let error = call(builtin, vec![MetaExpr::Int(1)]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains(builtin.as_str()));
            let error = call(builtin, vec![text("a"), text("b")]).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin: name,
                    expected: 1,
                    actual: 2,
                    ..
                } if name == builtin.as_str()
            ));
        }
    }

    #[test]
    fn meta_repeat_and_emptiness_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![text("ab"), MetaExpr::Int(3)]).expect("repeat"),
            MetaValue::Str("ababab".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![text("x"), MetaExpr::Int(0)]).expect("zero count"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![text("x"), MetaExpr::Int(-2)]).expect("negative count"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![text(""), MetaExpr::Int(5)]).expect("empty text"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![text("\u{e9}"), MetaExpr::Int(2)]).expect("utf8 repeat"),
            MetaValue::Str("\u{e9}\u{e9}".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::IsEmpty, vec![text("")]).expect("empty str"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::IsEmpty, vec![text("a")]).expect("nonempty str"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::IsEmpty, vec![MetaExpr::List(Vec::new())]).expect("empty list"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::IsEmpty,
                vec![MetaExpr::List(vec![MetaExpr::Int(1)])]
            )
            .expect("nonempty list"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::IsEmpty, vec![MetaExpr::Tuple(Vec::new())]).expect("empty tuple"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::IsEmpty,
                vec![MetaExpr::Record(vec![("a".to_string(), MetaExpr::Int(1))])]
            )
            .expect("nonempty record"),
            MetaValue::Bool(false)
        );
        let error = call(
            MetaBuiltin::Repeat,
            vec![MetaExpr::Int(1), MetaExpr::Int(2)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("repeat"));
        let error = call(MetaBuiltin::Repeat, vec![text("a"), text("b")]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("repeat"));
        let error = call(MetaBuiltin::Repeat, vec![text("a")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "repeat"
        ));
        let error = call(MetaBuiltin::IsEmpty, vec![MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("is_empty"));
        let error = call(MetaBuiltin::IsEmpty, vec![text("a"), text("b")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 1,
                actual: 2,
                ..
            } if builtin == "is_empty"
        ));
        let limits = MetaLimits {
            memory_cells: 30,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Repeat,
                args: vec![text("abc"), MetaExpr::Int(20)],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_string_slice_and_concat_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![text("abcd"), MetaExpr::Int(1), MetaExpr::Int(3)]
            )
            .expect("slice ascii middle"),
            MetaValue::Str("bc".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![text("abc"), MetaExpr::Int(0), MetaExpr::Int(3)]
            )
            .expect("slice ascii full"),
            MetaValue::Str("abc".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![text("abc"), MetaExpr::Int(2), MetaExpr::Int(2)]
            )
            .expect("slice ascii empty"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![text(""), MetaExpr::Int(0), MetaExpr::Int(0)]
            )
            .expect("slice empty string"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![text("caf\u{e9}!"), MetaExpr::Int(3), MetaExpr::Int(5)]
            )
            .expect("slice utf8"),
            MetaValue::Str("\u{e9}!".to_string())
        );
        for (start, end) in [(-1, 1), (1, 4), (2, 1)] {
            let error = call(
                MetaBuiltin::Slice,
                vec![text("abc"), MetaExpr::Int(start), MetaExpr::Int(end)],
            )
            .unwrap_err();
            assert!(matches!(error, MetaError::IndexOutOfBounds { .. }));
            assert!(error.render().contains("out of bounds"));
        }
        let error = call(MetaBuiltin::Slice, vec![text("abc"), MetaExpr::Int(0)]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 3,
                actual: 2,
                ..
            } if builtin == "slice"
        ));
        assert_eq!(
            call(MetaBuiltin::Concat, vec![text("ab"), text("cd")]).expect("concat ascii"),
            MetaValue::Str("abcd".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Concat, vec![text(""), text("x")]).expect("concat empty left"),
            MetaValue::Str("x".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Concat, vec![text("caf\u{e9}"), text("!")]).expect("concat utf8"),
            MetaValue::Str("caf\u{e9}!".to_string())
        );
        let error = call(MetaBuiltin::Concat, vec![text("a"), MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("concat"));
        let error = call(MetaBuiltin::Concat, vec![text("a")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "concat"
        ));
        let limits = MetaLimits {
            memory_cells: 5,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Concat,
                args: vec![text("abc"), text("def")],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_count_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        let list = |items: Vec<MetaExpr>| MetaExpr::List(items);
        assert_eq!(
            call(MetaBuiltin::Count, vec![text("banana"), text("an")])
                .expect("overlapping-looking matches count non-overlapping"),
            MetaValue::Int(2)
        );
        assert_eq!(
            call(MetaBuiltin::Count, vec![text("aaaa"), text("aa")])
                .expect("non-overlapping matches"),
            MetaValue::Int(2)
        );
        assert_eq!(
            call(MetaBuiltin::Count, vec![text("abc"), text("zzz")]).expect("no matches"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(MetaBuiltin::Count, vec![text("abc"), text("")]).expect("empty needle"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(
                MetaBuiltin::Count,
                vec![text("caf\u{e9}\u{e9}"), text("\u{e9}")]
            )
            .expect("utf8 matches"),
            MetaValue::Int(2)
        );
        assert_eq!(
            call(
                MetaBuiltin::Count,
                vec![
                    list(vec![
                        MetaExpr::Int(5),
                        MetaExpr::Int(6),
                        MetaExpr::Int(5),
                        MetaExpr::Int(5),
                    ]),
                    MetaExpr::Int(5),
                ]
            )
            .expect("list count"),
            MetaValue::Int(3)
        );
        assert_eq!(
            call(
                MetaBuiltin::Count,
                vec![list(vec![MetaExpr::Int(5)]), MetaExpr::Int(9)]
            )
            .expect("list miss"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(MetaBuiltin::Count, vec![list(Vec::new()), MetaExpr::Int(1)]).expect("empty list"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(
                MetaBuiltin::Count,
                vec![list(vec![text("a"), text("b"), text("a")]), text("a")]
            )
            .expect("string list count"),
            MetaValue::Int(2)
        );
        assert_eq!(
            call(
                MetaBuiltin::Count,
                vec![
                    list(vec![MetaExpr::Bool(true), MetaExpr::Bool(false)]),
                    MetaExpr::Bool(true),
                ]
            )
            .expect("bool list count"),
            MetaValue::Int(1)
        );
        let error = call(MetaBuiltin::Count, vec![MetaExpr::Int(1), MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("count"));
        let error = call(MetaBuiltin::Count, vec![text("a")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "count"
        ));
    }

    #[test]
    fn meta_last_index_of_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        let list = |items: Vec<MetaExpr>| MetaExpr::List(items);
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![text("abracadabra"), text("bra")]
            )
            .expect("last substring index"),
            MetaValue::Int(8)
        );
        assert_eq!(
            call(MetaBuiltin::LastIndexOf, vec![text("abc"), text("zzz")])
                .expect("missing substring"),
            MetaValue::Int(-1)
        );
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![text("abracadabra"), text("")]
            )
            .expect("empty needle"),
            MetaValue::Int(11)
        );
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![text("caf\u{e9}"), text("\u{e9}")]
            )
            .expect("utf8 byte offset"),
            MetaValue::Int(3)
        );
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![
                    list(vec![
                        MetaExpr::Int(5),
                        MetaExpr::Int(6),
                        MetaExpr::Int(7),
                        MetaExpr::Int(6),
                    ]),
                    MetaExpr::Int(6),
                ]
            )
            .expect("last list index"),
            MetaValue::Int(3)
        );
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![list(vec![MetaExpr::Int(5)]), MetaExpr::Int(9)]
            )
            .expect("list miss"),
            MetaValue::Int(-1)
        );
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![list(Vec::new()), MetaExpr::Int(1)]
            )
            .expect("empty list"),
            MetaValue::Int(-1)
        );
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![list(vec![text("a"), text("b"), text("a")]), text("a"),]
            )
            .expect("string list last"),
            MetaValue::Int(2)
        );
        assert_eq!(
            call(
                MetaBuiltin::LastIndexOf,
                vec![
                    list(vec![
                        MetaExpr::Bool(false),
                        MetaExpr::Bool(true),
                        MetaExpr::Bool(true),
                    ]),
                    MetaExpr::Bool(true),
                ]
            )
            .expect("bool list last"),
            MetaValue::Int(2)
        );
        let error = call(
            MetaBuiltin::LastIndexOf,
            vec![MetaExpr::Int(1), MetaExpr::Int(1)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("last_index_of"));
        let error = call(MetaBuiltin::LastIndexOf, vec![text("a")]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "last_index_of"
        ));
    }

    #[test]
    fn meta_minimum_and_maximum_list_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::Minimum, vec![int_list(&[4, -2, 9, -2, 0])]).expect("minimum list"),
            MetaValue::Int(-2)
        );
        assert_eq!(
            call(MetaBuiltin::Maximum, vec![int_list(&[4, -2, 9, -2, 0])]).expect("maximum list"),
            MetaValue::Int(9)
        );
        assert_eq!(
            call(MetaBuiltin::Minimum, vec![int_list(&[7])]).expect("minimum single"),
            MetaValue::Int(7)
        );
        assert_eq!(
            call(MetaBuiltin::Maximum, vec![int_list(&[7])]).expect("maximum single"),
            MetaValue::Int(7)
        );
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(
                MetaBuiltin::Minimum,
                vec![MetaExpr::List(vec![text("b"), text("a"), text("c"),])]
            )
            .expect("minimum strings"),
            MetaValue::Str("a".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Maximum,
                vec![MetaExpr::List(vec![text("b"), text("a"), text("c"),])]
            )
            .expect("maximum strings"),
            MetaValue::Str("c".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Minimum,
                vec![MetaExpr::List(vec![
                    MetaExpr::Bool(true),
                    MetaExpr::Bool(false),
                ])]
            )
            .expect("minimum bools"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(
                MetaBuiltin::Maximum,
                vec![MetaExpr::List(vec![
                    MetaExpr::Bool(false),
                    MetaExpr::Bool(true),
                ])]
            )
            .expect("maximum bools"),
            MetaValue::Bool(true)
        );
        for builtin in [MetaBuiltin::Minimum, MetaBuiltin::Maximum] {
            let empty = call(builtin, vec![int_list(&[])]).unwrap_err();
            assert!(
                matches!(
                    empty,
                    MetaError::IndexOutOfBounds {
                        index: 0,
                        len: 0,
                        ..
                    }
                ),
                "empty {} should report index out of bounds",
                builtin.as_str()
            );
            let mixed = call(
                builtin,
                vec![MetaExpr::List(vec![
                    MetaExpr::Int(1),
                    MetaExpr::Str("a".to_string()),
                ])],
            )
            .unwrap_err();
            assert!(matches!(mixed, MetaError::TypeMismatch { .. }));
            assert!(mixed.render().contains(builtin.as_str()));
            let unsupported = call(
                builtin,
                vec![MetaExpr::List(vec![MetaExpr::List(Vec::new())])],
            )
            .unwrap_err();
            assert!(matches!(unsupported, MetaError::TypeMismatch { .. }));
            assert!(unsupported.render().contains(builtin.as_str()));
            let non_list = call(builtin, vec![MetaExpr::Int(1)]).unwrap_err();
            assert!(matches!(non_list, MetaError::TypeMismatch { .. }));
            assert!(non_list.render().contains(builtin.as_str()));
            let arity = call(builtin, vec![]).unwrap_err();
            assert!(matches!(
                arity,
                MetaError::ArityMismatch {
                    builtin: name,
                    expected: 1,
                    actual: 0,
                    ..
                } if name == builtin.as_str()
            ));
        }
    }

    #[test]
    fn meta_minimum_and_maximum_index_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::MinimumIndex,
                vec![int_list(&[4, -2, 9, -2, 0])]
            )
            .expect("minimum_index ints"),
            MetaValue::Int(1)
        );
        assert_eq!(
            call(
                MetaBuiltin::MaximumIndex,
                vec![int_list(&[4, -2, 9, -2, 0])]
            )
            .expect("maximum_index ints"),
            MetaValue::Int(2)
        );
        assert_eq!(
            call(MetaBuiltin::MinimumIndex, vec![int_list(&[7, 7])]).expect("minimum_index ties"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(MetaBuiltin::MaximumIndex, vec![int_list(&[7, 7])]).expect("maximum_index ties"),
            MetaValue::Int(0)
        );
        let bool_list = MetaExpr::List(vec![
            MetaExpr::Bool(true),
            MetaExpr::Bool(false),
            MetaExpr::Bool(false),
        ]);
        assert_eq!(
            call(MetaBuiltin::MinimumIndex, vec![bool_list.clone()]).expect("minimum_index bools"),
            MetaValue::Int(1)
        );
        assert_eq!(
            call(MetaBuiltin::MaximumIndex, vec![bool_list]).expect("maximum_index bools"),
            MetaValue::Int(0)
        );
        let str_list = MetaExpr::List(vec![
            MetaExpr::Str("b".to_string()),
            MetaExpr::Str("a".to_string()),
            MetaExpr::Str("c".to_string()),
            MetaExpr::Str("a".to_string()),
        ]);
        assert_eq!(
            call(MetaBuiltin::MinimumIndex, vec![str_list.clone()]).expect("minimum_index strs"),
            MetaValue::Int(1)
        );
        assert_eq!(
            call(MetaBuiltin::MaximumIndex, vec![str_list]).expect("maximum_index strs"),
            MetaValue::Int(2)
        );
        for builtin in [MetaBuiltin::MinimumIndex, MetaBuiltin::MaximumIndex] {
            let error = call(builtin, vec![int_list(&[])]).unwrap_err();
            assert!(matches!(
                error,
                MetaError::IndexOutOfBounds {
                    index: 0,
                    len: 0,
                    ..
                }
            ));
            for bad in [
                MetaExpr::Int(1),
                MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Str("x".to_string())]),
                MetaExpr::List(vec![MetaExpr::Tuple(vec![MetaExpr::Int(1)])]),
            ] {
                let error = call(builtin, vec![bad]).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_first_and_last_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::First, vec![int_list(&[4, 5, 6])]).expect("first list"),
            MetaValue::Int(4)
        );
        assert_eq!(
            call(MetaBuiltin::Last, vec![int_list(&[4, 5, 6])]).expect("last list"),
            MetaValue::Int(6)
        );
        assert_eq!(
            call(MetaBuiltin::First, vec![int_list(&[7])]).expect("first single"),
            MetaValue::Int(7)
        );
        assert_eq!(
            call(MetaBuiltin::Last, vec![int_list(&[7])]).expect("last single"),
            MetaValue::Int(7)
        );
        assert_eq!(
            call(
                MetaBuiltin::First,
                vec![MetaExpr::List(vec![MetaExpr::Str("a".to_string())])]
            )
            .expect("first string list"),
            MetaValue::Str("a".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::First, vec![MetaExpr::Str("abc".to_string())]).expect("first string"),
            MetaValue::Str("a".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Last, vec![MetaExpr::Str("abc".to_string())]).expect("last string"),
            MetaValue::Str("c".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Last,
                vec![MetaExpr::Str("caf\u{e9}".to_string())]
            )
            .expect("last utf8 string"),
            MetaValue::Str("\u{e9}".to_string())
        );
        for builtin in [MetaBuiltin::First, MetaBuiltin::Last] {
            for empty in [int_list(&[]), MetaExpr::Str(String::new())] {
                let error = call(builtin, vec![empty]).unwrap_err();
                assert!(
                    matches!(
                        error,
                        MetaError::IndexOutOfBounds {
                            index: 0,
                            len: 0,
                            ..
                        }
                    ),
                    "expected index out of bounds for {}",
                    builtin.as_str()
                );
                assert!(error.render().contains("out of bounds"));
            }
            let error = call(builtin, vec![MetaExpr::Int(1)]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains(builtin.as_str()));
            for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_take_and_drop_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let ints =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::Take,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(2)]
            )
            .expect("take list"),
            ints(&[4, 5])
        );
        assert_eq!(
            call(
                MetaBuiltin::Drop,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(2)]
            )
            .expect("drop list"),
            ints(&[6])
        );
        assert_eq!(
            call(
                MetaBuiltin::Take,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(0)]
            )
            .expect("take zero"),
            ints(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Drop,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(0)]
            )
            .expect("drop zero"),
            ints(&[4, 5, 6])
        );
        assert_eq!(
            call(
                MetaBuiltin::Take,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(-2)]
            )
            .expect("take negative"),
            ints(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Drop,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(-2)]
            )
            .expect("drop negative"),
            ints(&[4, 5, 6])
        );
        assert_eq!(
            call(
                MetaBuiltin::Take,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(9)]
            )
            .expect("take clamped"),
            ints(&[4, 5, 6])
        );
        assert_eq!(
            call(
                MetaBuiltin::Drop,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(9)]
            )
            .expect("drop clamped"),
            ints(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Take,
                vec![MetaExpr::Str("caf\u{e9}".to_string()), MetaExpr::Int(2)]
            )
            .expect("take string"),
            MetaValue::Str("ca".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Drop,
                vec![MetaExpr::Str("caf\u{e9}".to_string()), MetaExpr::Int(2)]
            )
            .expect("drop string"),
            MetaValue::Str("f\u{e9}".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::Take,
                vec![MetaExpr::Str(String::new()), MetaExpr::Int(2)]
            )
            .expect("take empty string"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(
                MetaBuiltin::Drop,
                vec![MetaExpr::Str("abc".to_string()), MetaExpr::Int(0)]
            )
            .expect("drop zero string"),
            MetaValue::Str("abc".to_string())
        );
        for builtin in [MetaBuiltin::Take, MetaBuiltin::Drop] {
            for args in [
                vec![MetaExpr::Int(1), MetaExpr::Int(1)],
                vec![int_list(&[1]), MetaExpr::Str("x".to_string())],
                vec![MetaExpr::Str("x".to_string()), MetaExpr::Bool(true)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [
                vec![int_list(&[1])],
                vec![int_list(&[1]), MetaExpr::Int(1), MetaExpr::Int(2)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 2,
                        actual,
                        ..
                    } if name == builtin.as_str() && (actual == 1 || actual == 3)
                ));
            }
        }
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Take,
                args: vec![int_list(&[1, 2, 3, 4, 5, 6]), MetaExpr::Int(6)],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_clamp_and_sign_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        assert_eq!(
            call(
                MetaBuiltin::Clamp,
                vec![MetaExpr::Int(-5), MetaExpr::Int(0), MetaExpr::Int(10)]
            )
            .expect("clamp low"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(
                MetaBuiltin::Clamp,
                vec![MetaExpr::Int(4), MetaExpr::Int(0), MetaExpr::Int(10)]
            )
            .expect("clamp inside"),
            MetaValue::Int(4)
        );
        assert_eq!(
            call(
                MetaBuiltin::Clamp,
                vec![MetaExpr::Int(99), MetaExpr::Int(0), MetaExpr::Int(10)]
            )
            .expect("clamp high"),
            MetaValue::Int(10)
        );
        assert_eq!(
            call(
                MetaBuiltin::Clamp,
                vec![MetaExpr::Int(7), MetaExpr::Int(7), MetaExpr::Int(7)]
            )
            .expect("clamp equal bounds"),
            MetaValue::Int(7)
        );
        let error = call(
            MetaBuiltin::Clamp,
            vec![MetaExpr::Int(1), MetaExpr::Int(5), MetaExpr::Int(2)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("clamp"));
        let error = call(
            MetaBuiltin::Clamp,
            vec![
                MetaExpr::Str("a".to_string()),
                MetaExpr::Int(0),
                MetaExpr::Int(2),
            ],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("clamp"));
        for args in [
            vec![MetaExpr::Int(1), MetaExpr::Int(2)],
            vec![
                MetaExpr::Int(1),
                MetaExpr::Int(2),
                MetaExpr::Int(3),
                MetaExpr::Int(4),
            ],
        ] {
            let error = call(MetaBuiltin::Clamp, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 3,
                    ..
                } if builtin == "clamp"
            ));
        }
        assert_eq!(
            call(MetaBuiltin::Sign, vec![MetaExpr::Int(-12)]).expect("sign negative"),
            MetaValue::Int(-1)
        );
        assert_eq!(
            call(MetaBuiltin::Sign, vec![MetaExpr::Int(0)]).expect("sign zero"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(MetaBuiltin::Sign, vec![MetaExpr::Int(12)]).expect("sign positive"),
            MetaValue::Int(1)
        );
        let error = call(MetaBuiltin::Sign, vec![MetaExpr::Bool(true)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("sign"));
        for args in [vec![], vec![MetaExpr::Int(1), MetaExpr::Int(2)]] {
            let error = call(MetaBuiltin::Sign, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "sign"
            ));
        }
    }

    #[test]
    fn meta_zip_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::Zip,
                vec![int_list(&[1, 2, 3]), int_list(&[4, 5, 6])]
            )
            .expect("zip ints"),
            MetaValue::List(vec![
                MetaValue::Tuple(vec![MetaValue::Int(1), MetaValue::Int(4)]),
                MetaValue::Tuple(vec![MetaValue::Int(2), MetaValue::Int(5)]),
                MetaValue::Tuple(vec![MetaValue::Int(3), MetaValue::Int(6)]),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Zip, vec![int_list(&[]), int_list(&[])]).expect("zip empty"),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            call(
                MetaBuiltin::Zip,
                vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                    ]),
                    int_list(&[1, 2]),
                ]
            )
            .expect("zip strings and ints"),
            MetaValue::List(vec![
                MetaValue::Tuple(vec![MetaValue::Str("a".to_string()), MetaValue::Int(1),]),
                MetaValue::Tuple(vec![MetaValue::Str("b".to_string()), MetaValue::Int(2),]),
            ])
        );
        let error = call(MetaBuiltin::Zip, vec![int_list(&[1, 2]), int_list(&[3])]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("zip"));
        for args in [
            vec![int_list(&[1]), MetaExpr::Int(2)],
            vec![MetaExpr::Int(1), int_list(&[2])],
        ] {
            let error = call(MetaBuiltin::Zip, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("zip"));
        }
        for args in [
            vec![int_list(&[1])],
            vec![int_list(&[1]), int_list(&[2]), int_list(&[3])],
        ] {
            let error = call(MetaBuiltin::Zip, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 2,
                    ..
                } if builtin == "zip"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Zip,
                args: vec![int_list(&[1, 2, 3, 4]), int_list(&[5, 6, 7, 8])],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_flatten_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let int_values =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::Flatten,
                vec![MetaExpr::List(vec![
                    int_list(&[1, 2]),
                    int_list(&[]),
                    int_list(&[3]),
                ])]
            )
            .expect("flatten ints"),
            int_values(&[1, 2, 3])
        );
        assert_eq!(
            call(MetaBuiltin::Flatten, vec![MetaExpr::List(Vec::new())]).expect("flatten empty"),
            int_values(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Flatten,
                vec![MetaExpr::List(vec![
                    MetaExpr::List(vec![MetaExpr::Str("a".to_string())]),
                    MetaExpr::List(vec![
                        MetaExpr::Str("b".to_string()),
                        MetaExpr::Str("c".to_string()),
                    ]),
                ])]
            )
            .expect("flatten strings"),
            MetaValue::List(vec![
                MetaValue::Str("a".to_string()),
                MetaValue::Str("b".to_string()),
                MetaValue::Str("c".to_string()),
            ])
        );
        for arg in [
            MetaExpr::List(vec![MetaExpr::Int(1)]),
            MetaExpr::List(vec![
                int_list(&[1]),
                MetaExpr::List(vec![MetaExpr::Tuple(vec![MetaExpr::Int(1)])]),
                MetaExpr::Int(2),
            ]),
            MetaExpr::Int(1),
        ] {
            let error = call(MetaBuiltin::Flatten, vec![arg]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("flatten"));
        }
        for args in [
            vec![],
            vec![
                MetaExpr::List(vec![int_list(&[1])]),
                MetaExpr::List(vec![int_list(&[2])]),
            ],
        ] {
            let error = call(MetaBuiltin::Flatten, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "flatten"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Flatten,
                args: vec![MetaExpr::List(vec![
                    int_list(&[1, 2, 3]),
                    int_list(&[4, 5, 6]),
                ])],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_from_bytes_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let byte_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::FromBytes, vec![byte_list(&[65, 66])]).expect("ascii bytes"),
            MetaValue::Str("AB".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::FromBytes,
                vec![byte_list(&[99, 97, 102, 195, 169])]
            )
            .expect("utf8 bytes"),
            MetaValue::Str("caf\u{e9}".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::FromBytes, vec![byte_list(&[])]).expect("empty bytes"),
            MetaValue::Str(String::new())
        );
        for bad in [
            byte_list(&[256]),
            byte_list(&[-1]),
            byte_list(&[195]),
            byte_list(&[65, -3]),
            MetaExpr::List(vec![MetaExpr::Str("a".to_string())]),
            MetaExpr::Int(1),
            MetaExpr::Str("AB".to_string()),
        ] {
            let error = call(MetaBuiltin::FromBytes, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("from_bytes"));
        }
        for args in [vec![], vec![byte_list(&[65]), byte_list(&[66])]] {
            let error = call(MetaBuiltin::FromBytes, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "from_bytes"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 3,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::FromBytes,
                args: vec![byte_list(&[97, 98, 99, 100, 101, 102])],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_bytes_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let bytes =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::Bytes, vec![MetaExpr::Str("AB".to_string())]).expect("ascii bytes"),
            bytes(&[65, 66])
        );
        assert_eq!(
            call(
                MetaBuiltin::Bytes,
                vec![MetaExpr::Str("caf\u{e9}".to_string())]
            )
            .expect("utf8 bytes"),
            bytes(&[99, 97, 102, 195, 169])
        );
        assert_eq!(
            call(MetaBuiltin::Bytes, vec![MetaExpr::Str(String::new())]).expect("empty bytes"),
            bytes(&[])
        );
        for bad in [MetaExpr::Int(1), MetaExpr::List(vec![])] {
            let error = call(MetaBuiltin::Bytes, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("bytes"));
        }
        for args in [
            vec![],
            vec![
                MetaExpr::Str("a".to_string()),
                MetaExpr::Str("b".to_string()),
            ],
        ] {
            let error = call(MetaBuiltin::Bytes, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "bytes"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 3,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Bytes,
                args: vec![MetaExpr::Str("abcdef".to_string())],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_pad_start_and_end_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let pad_call = |builtin: MetaBuiltin, text: &str, width: i64, fill: &str| {
            call(
                builtin,
                vec![
                    MetaExpr::Str(text.to_string()),
                    MetaExpr::Int(width),
                    MetaExpr::Str(fill.to_string()),
                ],
            )
        };
        assert_eq!(
            pad_call(MetaBuiltin::PadStart, "7", 3, "0").expect("pad_start basic"),
            MetaValue::Str("007".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadEnd, "7", 3, "0").expect("pad_end basic"),
            MetaValue::Str("700".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadStart, "x", 5, "ab").expect("pad_start repeat fill"),
            MetaValue::Str("ababx".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadEnd, "x", 5, "ab").expect("pad_end repeat fill"),
            MetaValue::Str("xabab".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadStart, "abcd", 2, "0").expect("pad_start already wide"),
            MetaValue::Str("abcd".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadEnd, "abcd", 4, "0").expect("pad_end exact width"),
            MetaValue::Str("abcd".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadStart, "x", 4, "").expect("pad_start empty fill"),
            MetaValue::Str("x".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadEnd, "x", -2, "0").expect("pad_end negative width"),
            MetaValue::Str("x".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadStart, "\u{e9}", 3, "\u{f1}").expect("pad_start unicode"),
            MetaValue::Str("\u{f1}\u{f1}\u{e9}".to_string())
        );
        assert_eq!(
            pad_call(MetaBuiltin::PadEnd, "\u{e9}", 3, "\u{f1}").expect("pad_end unicode"),
            MetaValue::Str("\u{e9}\u{f1}\u{f1}".to_string())
        );
        for builtin in [MetaBuiltin::PadStart, MetaBuiltin::PadEnd] {
            for args in [
                vec![
                    MetaExpr::Int(1),
                    MetaExpr::Int(3),
                    MetaExpr::Str("0".to_string()),
                ],
                vec![
                    MetaExpr::Str("7".to_string()),
                    MetaExpr::Str("3".to_string()),
                    MetaExpr::Str("0".to_string()),
                ],
                vec![
                    MetaExpr::Str("7".to_string()),
                    MetaExpr::Int(3),
                    MetaExpr::Int(0),
                ],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [
                vec![],
                vec![MetaExpr::Str("7".to_string()), MetaExpr::Int(3)],
                vec![
                    MetaExpr::Str("7".to_string()),
                    MetaExpr::Int(3),
                    MetaExpr::Str("0".to_string()),
                    MetaExpr::Int(1),
                ],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 3,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
        let limits = MetaLimits {
            memory_cells: 5,
            ..MetaLimits::default()
        };
        for builtin in [MetaBuiltin::PadStart, MetaBuiltin::PadEnd] {
            let error = evaluate_meta(
                &MetaExpr::Builtin {
                    builtin,
                    args: vec![
                        MetaExpr::Str("x".to_string()),
                        MetaExpr::Int(6),
                        MetaExpr::Str("0".to_string()),
                    ],
                },
                limits,
            )
            .unwrap_err();
            assert!(matches!(error, MetaError::Limit { .. }));
            assert!(error.render().contains("memory_cells"));
        }
    }

    #[test]
    fn meta_find_all_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let indices =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::FindAll,
                vec![
                    MetaExpr::Str("abababa".to_string()),
                    MetaExpr::Str("aba".to_string()),
                ]
            )
            .expect("find_all non-overlapping"),
            indices(&[0, 4])
        );
        assert_eq!(
            call(
                MetaBuiltin::FindAll,
                vec![
                    MetaExpr::Str("caf\u{e9} caf\u{e9}".to_string()),
                    MetaExpr::Str("\u{e9}".to_string()),
                ]
            )
            .expect("find_all unicode"),
            indices(&[3, 9])
        );
        assert_eq!(
            call(
                MetaBuiltin::FindAll,
                vec![
                    MetaExpr::Str("abc".to_string()),
                    MetaExpr::Str(String::new()),
                ]
            )
            .expect("find_all empty needle"),
            indices(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::FindAll,
                vec![
                    MetaExpr::Str("abc".to_string()),
                    MetaExpr::Str("z".to_string()),
                ]
            )
            .expect("find_all absent"),
            indices(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::FindAll,
                vec![int_list(&[1, 2, 1, 3, 1]), MetaExpr::Int(1)]
            )
            .expect("find_all list"),
            indices(&[0, 2, 4])
        );
        assert_eq!(
            call(
                MetaBuiltin::FindAll,
                vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                        MetaExpr::Str("a".to_string()),
                    ]),
                    MetaExpr::Str("a".to_string()),
                ]
            )
            .expect("find_all string list"),
            indices(&[0, 2])
        );
        assert_eq!(
            call(MetaBuiltin::FindAll, vec![int_list(&[]), MetaExpr::Int(1)])
                .expect("find_all empty list"),
            indices(&[])
        );
        for args in [
            vec![MetaExpr::Int(1), MetaExpr::Int(1)],
            vec![MetaExpr::Str("a".to_string()), MetaExpr::Int(1)],
        ] {
            let error = call(MetaBuiltin::FindAll, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("find_all"));
        }
        for args in [
            vec![],
            vec![MetaExpr::Str("a".to_string())],
            vec![
                MetaExpr::Str("a".to_string()),
                MetaExpr::Str("a".to_string()),
                MetaExpr::Int(1),
            ],
        ] {
            let error = call(MetaBuiltin::FindAll, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 2,
                    ..
                } if builtin == "find_all"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 5,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::FindAll,
                args: vec![
                    MetaExpr::List(vec![
                        MetaExpr::Int(1),
                        MetaExpr::Int(1),
                        MetaExpr::Int(1),
                        MetaExpr::Int(1),
                        MetaExpr::Int(1),
                        MetaExpr::Int(1),
                    ]),
                    MetaExpr::Int(1),
                ],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_chunks_and_windows_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let ints =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        let nested = |rows: &[&[i64]]| MetaValue::List(rows.iter().map(|row| ints(row)).collect());
        assert_eq!(
            call(
                MetaBuiltin::Chunks,
                vec![int_list(&[1, 2, 3, 4, 5]), MetaExpr::Int(2)]
            )
            .expect("chunks size two"),
            nested(&[&[1, 2], &[3, 4], &[5]])
        );
        assert_eq!(
            call(
                MetaBuiltin::Chunks,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(1)]
            )
            .expect("chunks size one"),
            nested(&[&[1], &[2], &[3]])
        );
        assert_eq!(
            call(
                MetaBuiltin::Chunks,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(9)]
            )
            .expect("chunks oversize"),
            nested(&[&[1, 2, 3]])
        );
        assert_eq!(
            call(MetaBuiltin::Chunks, vec![int_list(&[]), MetaExpr::Int(2)]).expect("chunks empty"),
            nested(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Windows,
                vec![int_list(&[1, 2, 3, 4, 5]), MetaExpr::Int(3)]
            )
            .expect("windows size three"),
            nested(&[&[1, 2, 3], &[2, 3, 4], &[3, 4, 5]])
        );
        assert_eq!(
            call(
                MetaBuiltin::Windows,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(1)]
            )
            .expect("windows size one"),
            nested(&[&[1], &[2], &[3]])
        );
        assert_eq!(
            call(
                MetaBuiltin::Windows,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(3)]
            )
            .expect("windows exact"),
            nested(&[&[1, 2, 3]])
        );
        assert_eq!(
            call(
                MetaBuiltin::Windows,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(9)]
            )
            .expect("windows oversize"),
            nested(&[])
        );
        assert_eq!(
            call(MetaBuiltin::Windows, vec![int_list(&[]), MetaExpr::Int(2)])
                .expect("windows empty"),
            nested(&[])
        );
        for builtin in [MetaBuiltin::Chunks, MetaBuiltin::Windows] {
            for args in [
                vec![MetaExpr::Int(1), MetaExpr::Int(1)],
                vec![int_list(&[1, 2]), MetaExpr::Str("2".to_string())],
                vec![int_list(&[1, 2]), MetaExpr::Int(0)],
                vec![int_list(&[1, 2]), MetaExpr::Int(-3)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [
                vec![],
                vec![int_list(&[1, 2])],
                vec![int_list(&[1, 2]), MetaExpr::Int(1), MetaExpr::Int(2)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 2,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        for builtin in [MetaBuiltin::Chunks, MetaBuiltin::Windows] {
            let error = evaluate_meta(
                &MetaExpr::Builtin {
                    builtin,
                    args: vec![int_list(&[1, 2, 3, 4, 5, 6]), MetaExpr::Int(2)],
                },
                limits,
            )
            .unwrap_err();
            assert!(matches!(error, MetaError::Limit { .. }));
            assert!(error.render().contains("memory_cells"));
        }
    }

    #[test]
    fn meta_is_space_and_is_alnum_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        for (builtin, value, expected) in [
            (MetaBuiltin::IsSpace, " \t\n", true),
            (MetaBuiltin::IsSpace, "\u{a0}", true),
            (MetaBuiltin::IsSpace, "", false),
            (MetaBuiltin::IsSpace, " a ", false),
            (MetaBuiltin::IsAlnum, "abc123", true),
            (MetaBuiltin::IsAlnum, "ABC", true),
            (MetaBuiltin::IsAlnum, "", false),
            (MetaBuiltin::IsAlnum, "abc-1", false),
            (MetaBuiltin::IsAlnum, "caf\u{e9}", false),
        ] {
            assert_eq!(
                call(builtin, vec![text(value)]).expect("predicate result"),
                MetaValue::Bool(expected),
                "{} on {value:?}",
                builtin.as_str()
            );
        }
        for builtin in [MetaBuiltin::IsSpace, MetaBuiltin::IsAlnum] {
            for bad in [
                MetaExpr::Int(1),
                MetaExpr::Bool(false),
                MetaExpr::List(vec![]),
            ] {
                let error = call(builtin, vec![bad]).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [vec![], vec![text("a"), text("b")]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_compare_and_between_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        for (args, expected) in [
            ((MetaExpr::Int(1), MetaExpr::Int(2)), -1),
            ((MetaExpr::Int(2), MetaExpr::Int(2)), 0),
            ((MetaExpr::Int(3), MetaExpr::Int(2)), 1),
            ((MetaExpr::Bool(false), MetaExpr::Bool(true)), -1),
            ((MetaExpr::Bool(true), MetaExpr::Bool(false)), 1),
            ((MetaExpr::Bool(true), MetaExpr::Bool(true)), 0),
            ((text("a"), text("b")), -1),
            ((text("b"), text("b")), 0),
            ((text("z"), text("caf\u{e9}")), 1),
        ] {
            assert_eq!(
                call(MetaBuiltin::Compare, vec![args.0, args.1]).expect("compare result"),
                MetaValue::Int(expected)
            );
        }
        for (args, expected) in [
            ((MetaExpr::Int(3), MetaExpr::Int(1), MetaExpr::Int(5)), true),
            (
                (MetaExpr::Int(0), MetaExpr::Int(1), MetaExpr::Int(5)),
                false,
            ),
            (
                (MetaExpr::Int(5), MetaExpr::Int(5), MetaExpr::Int(1)),
                false,
            ),
            (
                (
                    MetaExpr::Bool(false),
                    MetaExpr::Bool(false),
                    MetaExpr::Bool(true),
                ),
                true,
            ),
            (
                (
                    MetaExpr::Bool(true),
                    MetaExpr::Bool(false),
                    MetaExpr::Bool(true),
                ),
                true,
            ),
            ((text("b"), text("a"), text("c")), true),
            ((text("c"), text("b"), text("a")), false),
        ] {
            assert_eq!(
                call(MetaBuiltin::Between, vec![args.0, args.1, args.2]).expect("between result"),
                MetaValue::Bool(expected)
            );
        }
        for (builtin, args) in [
            (
                MetaBuiltin::Compare,
                vec![MetaExpr::Int(1), MetaExpr::Bool(true)],
            ),
            (MetaBuiltin::Compare, vec![text("a"), MetaExpr::Int(1)]),
            (
                MetaBuiltin::Between,
                vec![MetaExpr::Int(1), MetaExpr::Bool(false), MetaExpr::Int(2)],
            ),
            (
                MetaBuiltin::Between,
                vec![MetaExpr::Int(1), MetaExpr::Int(0), text("2")],
            ),
        ] {
            let error = call(builtin, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains(builtin.as_str()));
        }
        for (builtin, expected, args) in [
            (MetaBuiltin::Compare, 2usize, vec![MetaExpr::Int(1)]),
            (
                MetaBuiltin::Compare,
                2usize,
                vec![MetaExpr::Int(1), MetaExpr::Int(2), MetaExpr::Int(3)],
            ),
            (
                MetaBuiltin::Between,
                3usize,
                vec![MetaExpr::Int(1), MetaExpr::Int(2)],
            ),
            (
                MetaBuiltin::Between,
                3usize,
                vec![
                    MetaExpr::Int(1),
                    MetaExpr::Int(0),
                    MetaExpr::Int(2),
                    MetaExpr::Int(3),
                ],
            ),
        ] {
            let error = call(builtin, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin: name,
                    expected: want,
                    ..
                } if name == builtin.as_str() && want == expected
            ));
        }
    }

    #[test]
    fn meta_split_at_and_lines_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let text = |value: &str| MetaExpr::Str(value.to_string());
        let ints =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::SplitAt,
                vec![list(&[1, 2, 3]), MetaExpr::Int(0)]
            )
            .expect("split at zero"),
            MetaValue::Tuple(vec![ints(&[]), ints(&[1, 2, 3])])
        );
        assert_eq!(
            call(
                MetaBuiltin::SplitAt,
                vec![list(&[1, 2, 3]), MetaExpr::Int(2)]
            )
            .expect("split in middle"),
            MetaValue::Tuple(vec![ints(&[1, 2]), ints(&[3])])
        );
        assert_eq!(
            call(
                MetaBuiltin::SplitAt,
                vec![list(&[1, 2, 3]), MetaExpr::Int(3)]
            )
            .expect("split at end"),
            MetaValue::Tuple(vec![ints(&[1, 2, 3]), ints(&[])])
        );
        assert_eq!(
            call(
                MetaBuiltin::SplitAt,
                vec![text("caf\u{e9}"), MetaExpr::Int(3)]
            )
            .expect("split unicode text"),
            MetaValue::Tuple(vec![
                MetaValue::Str("caf".to_string()),
                MetaValue::Str("\u{e9}".to_string()),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::SplitAt, vec![text(""), MetaExpr::Int(0)]).expect("split empty text"),
            MetaValue::Tuple(vec![
                MetaValue::Str(String::new()),
                MetaValue::Str(String::new()),
            ])
        );
        for (args, index, len) in [
            (vec![list(&[1, 2, 3]), MetaExpr::Int(-1)], -1, 3usize),
            (vec![list(&[1, 2, 3]), MetaExpr::Int(4)], 4, 3usize),
            (vec![text("caf\u{e9}"), MetaExpr::Int(5)], 5, 4usize),
        ] {
            let error = call(MetaBuiltin::SplitAt, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::IndexOutOfBounds {
                    index: got_index,
                    len: got_len,
                    ..
                } if got_index == index && got_len == len
            ));
        }
        for args in [
            vec![MetaExpr::Int(1), MetaExpr::Int(0)],
            vec![list(&[1]), text("1")],
            vec![text("a")],
        ] {
            let error = call(MetaBuiltin::SplitAt, args).unwrap_err();
            match error {
                MetaError::TypeMismatch { .. } => {
                    assert!(error.render().contains("split_at"));
                }
                MetaError::ArityMismatch {
                    builtin, expected, ..
                } => {
                    assert_eq!(builtin, "split_at");
                    assert_eq!(expected, 2);
                }
                other => panic!("unexpected error: {other:?}"),
            }
        }
        for (source, expected) in [
            ("a\nb", vec!["a", "b"]),
            ("a\r\nb\r\n", vec!["a", "b"]),
            ("a\n\nb", vec!["a", "", "b"]),
            ("\n", vec![""]),
            ("x", vec!["x"]),
        ] {
            assert_eq!(
                call(MetaBuiltin::Lines, vec![text(source)]).expect("lines result"),
                MetaValue::List(
                    expected
                        .into_iter()
                        .map(|s| MetaValue::Str(s.to_string()))
                        .collect()
                )
            );
        }
        assert_eq!(
            call(MetaBuiltin::Lines, vec![text("")]).expect("empty lines"),
            MetaValue::List(Vec::new())
        );
        for bad in [MetaExpr::Int(1), list(&[1]), MetaExpr::Bool(false)] {
            let error = call(MetaBuiltin::Lines, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("lines"));
        }
        for args in [vec![], vec![text("a"), text("b")]] {
            let error = call(MetaBuiltin::Lines, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "lines"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 5,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::SplitAt,
                args: vec![list(&[1]), MetaExpr::Int(0)],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Lines,
                args: vec![text("abcd")],
            },
            MetaLimits {
                memory_cells: 10,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_is_digit_and_is_alpha_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        for (builtin, value, expected) in [
            (MetaBuiltin::IsDigit, "12345", true),
            (MetaBuiltin::IsDigit, "12a45", false),
            (MetaBuiltin::IsDigit, "", false),
            (MetaBuiltin::IsDigit, " 12", false),
            (MetaBuiltin::IsDigit, "12.3", false),
            (MetaBuiltin::IsAlpha, "abcXYZ", true),
            (MetaBuiltin::IsAlpha, "abc1", false),
            (MetaBuiltin::IsAlpha, "", false),
            (MetaBuiltin::IsAlpha, "a b", false),
            (MetaBuiltin::IsAlpha, "caf\u{e9}", false),
        ] {
            assert_eq!(
                call(builtin, vec![text(value)]).expect("predicate result"),
                MetaValue::Bool(expected),
                "{} on {value:?}",
                builtin.as_str()
            );
        }
        for builtin in [MetaBuiltin::IsDigit, MetaBuiltin::IsAlpha] {
            for bad in [
                MetaExpr::Int(1),
                MetaExpr::Bool(true),
                MetaExpr::List(vec![]),
            ] {
                let error = call(builtin, vec![bad]).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [vec![], vec![text("a"), text("b")]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_split_whitespace_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let words = |values: &[&str]| {
            MetaValue::List(
                values
                    .iter()
                    .map(|value| MetaValue::Str((*value).to_string()))
                    .collect(),
            )
        };
        assert_eq!(
            call(
                MetaBuiltin::SplitWhitespace,
                vec![MetaExpr::Str("  alpha\tbeta\n gamma  ".to_string())]
            )
            .expect("split whitespace"),
            words(&["alpha", "beta", "gamma"])
        );
        assert_eq!(
            call(
                MetaBuiltin::SplitWhitespace,
                vec![MetaExpr::Str("single".to_string())]
            )
            .expect("single word"),
            words(&["single"])
        );
        assert_eq!(
            call(
                MetaBuiltin::SplitWhitespace,
                vec![MetaExpr::Str("   \t\n ".to_string())]
            )
            .expect("whitespace only"),
            words(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::SplitWhitespace,
                vec![MetaExpr::Str(String::new())]
            )
            .expect("empty string"),
            words(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::SplitWhitespace,
                vec![MetaExpr::Str("caf\u{e9} th\u{e9}".to_string())]
            )
            .expect("unicode words"),
            words(&["caf\u{e9}", "th\u{e9}"])
        );
        for bad in [MetaExpr::Int(1), MetaExpr::List(vec![])] {
            let error = call(MetaBuiltin::SplitWhitespace, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("split_whitespace"));
        }
        for args in [
            vec![],
            vec![
                MetaExpr::Str("a".to_string()),
                MetaExpr::Str(" ".to_string()),
            ],
        ] {
            let error = call(MetaBuiltin::SplitWhitespace, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "split_whitespace"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 3,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::SplitWhitespace,
                args: vec![MetaExpr::Str("alpha beta".to_string())],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_record_key_access_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let record = MetaExpr::Record(vec![
            ("a".to_string(), MetaExpr::Int(1)),
            ("b".to_string(), MetaExpr::Str("x".to_string())),
        ]);
        assert_eq!(
            call(
                MetaBuiltin::HasKey,
                vec![record.clone(), MetaExpr::Str("a".to_string())]
            )
            .expect("has_key present"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::HasKey,
                vec![record.clone(), MetaExpr::Str("z".to_string())]
            )
            .expect("has_key absent"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(
                MetaBuiltin::GetOr,
                vec![
                    record.clone(),
                    MetaExpr::Str("b".to_string()),
                    MetaExpr::Int(0)
                ]
            )
            .expect("get_or present"),
            MetaValue::Str("x".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::GetOr,
                vec![
                    record.clone(),
                    MetaExpr::Str("z".to_string()),
                    MetaExpr::Int(7)
                ]
            )
            .expect("get_or absent"),
            MetaValue::Int(7)
        );
        assert_eq!(
            call(
                MetaBuiltin::GetOr,
                vec![
                    record.clone(),
                    MetaExpr::Str("z".to_string()),
                    MetaExpr::List(vec![MetaExpr::Int(2)])
                ]
            )
            .expect("get_or list default"),
            MetaValue::List(vec![MetaValue::Int(2)])
        );
        for args in [
            vec![MetaExpr::Int(1), MetaExpr::Str("a".to_string())],
            vec![record.clone(), MetaExpr::Int(1)],
        ] {
            let error = call(MetaBuiltin::HasKey, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("has_key"));
        }
        for args in [
            vec![
                MetaExpr::Int(1),
                MetaExpr::Str("a".to_string()),
                MetaExpr::Int(0),
            ],
            vec![record.clone(), MetaExpr::Bool(true), MetaExpr::Int(0)],
        ] {
            let error = call(MetaBuiltin::GetOr, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("get_or"));
        }
        for args in [
            vec![],
            vec![record.clone()],
            vec![
                record.clone(),
                MetaExpr::Str("a".to_string()),
                MetaExpr::Int(1),
            ],
        ] {
            let error = call(MetaBuiltin::HasKey, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 2,
                    ..
                } if builtin == "has_key"
            ));
        }
        for args in [vec![], vec![record.clone(), MetaExpr::Str("a".to_string())]] {
            let error = call(MetaBuiltin::GetOr, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 3,
                    ..
                } if builtin == "get_or"
            ));
        }
    }

    #[test]
    fn meta_record_keys_and_values_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let record = MetaExpr::Record(vec![
            ("a".to_string(), MetaExpr::Int(1)),
            ("b".to_string(), MetaExpr::Bool(true)),
            ("c".to_string(), MetaExpr::Str("x".to_string())),
        ]);
        assert_eq!(
            call(MetaBuiltin::Keys, vec![record.clone()]).expect("record keys"),
            MetaValue::List(vec![
                MetaValue::Str("a".to_string()),
                MetaValue::Str("b".to_string()),
                MetaValue::Str("c".to_string()),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Values, vec![record]).expect("record values"),
            MetaValue::List(vec![
                MetaValue::Int(1),
                MetaValue::Bool(true),
                MetaValue::Str("x".to_string()),
            ])
        );
        let empty: MetaExpr = MetaExpr::Record(Vec::new());
        assert_eq!(
            call(MetaBuiltin::Keys, vec![empty.clone()]).expect("empty keys"),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            call(MetaBuiltin::Values, vec![empty]).expect("empty values"),
            MetaValue::List(Vec::new())
        );
        let nested = MetaExpr::Record(vec![
            (
                "inner".to_string(),
                MetaExpr::Record(vec![("x".to_string(), MetaExpr::Int(4))]),
            ),
            ("flag".to_string(), MetaExpr::Bool(false)),
        ]);
        assert_eq!(
            call(MetaBuiltin::Values, vec![nested]).expect("nested values"),
            MetaValue::List(vec![
                MetaValue::Record(vec![("x".to_string(), MetaValue::Int(4))]),
                MetaValue::Bool(false),
            ])
        );
        for builtin in [MetaBuiltin::Keys, MetaBuiltin::Values] {
            let error = call(builtin, vec![MetaExpr::List(Vec::new())]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains(builtin.as_str()));
            for args in [vec![], vec![MetaExpr::Tuple(Vec::new()), MetaExpr::Int(1)]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_dedup_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let int_values =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::Dedup, vec![int_list(&[1, 2, 1, 3, 2])]).expect("dedup ints"),
            int_values(&[1, 2, 3])
        );
        assert_eq!(
            call(MetaBuiltin::Dedup, vec![int_list(&[])]).expect("dedup empty"),
            int_values(&[])
        );
        assert_eq!(
            call(MetaBuiltin::Dedup, vec![int_list(&[4, 5, 6])]).expect("dedup unique"),
            int_values(&[4, 5, 6])
        );
        assert_eq!(
            call(
                MetaBuiltin::Dedup,
                vec![MetaExpr::List(vec![
                    MetaExpr::Str("b".to_string()),
                    MetaExpr::Str("a".to_string()),
                    MetaExpr::Str("b".to_string()),
                ])]
            )
            .expect("dedup strings"),
            MetaValue::List(vec![
                MetaValue::Str("b".to_string()),
                MetaValue::Str("a".to_string()),
            ])
        );
        assert_eq!(
            call(
                MetaBuiltin::Dedup,
                vec![MetaExpr::List(vec![
                    MetaExpr::Tuple(vec![MetaExpr::Int(1), MetaExpr::Bool(true)]),
                    MetaExpr::Tuple(vec![MetaExpr::Int(1), MetaExpr::Bool(true)]),
                    MetaExpr::Tuple(vec![MetaExpr::Int(2), MetaExpr::Bool(false)]),
                ])]
            )
            .expect("dedup tuples"),
            MetaValue::List(vec![
                MetaValue::Tuple(vec![MetaValue::Int(1), MetaValue::Bool(true)]),
                MetaValue::Tuple(vec![MetaValue::Int(2), MetaValue::Bool(false)]),
            ])
        );
        assert_eq!(
            call(
                MetaBuiltin::Dedup,
                vec![MetaExpr::List(vec![
                    MetaExpr::List(vec![MetaExpr::Int(1)]),
                    MetaExpr::List(vec![MetaExpr::Int(1)]),
                    MetaExpr::List(vec![MetaExpr::Int(2)]),
                ])]
            )
            .expect("dedup nested lists"),
            MetaValue::List(vec![
                MetaValue::List(vec![MetaValue::Int(1)]),
                MetaValue::List(vec![MetaValue::Int(2)]),
            ])
        );
        let error = call(MetaBuiltin::Dedup, vec![MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("dedup"));
        for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
            let error = call(MetaBuiltin::Dedup, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "dedup"
            ));
        }
    }

    #[test]
    fn meta_sum_and_product_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::Sum, vec![int_list(&[1, 2, 3])]).expect("sum"),
            MetaValue::Int(6)
        );
        assert_eq!(
            call(MetaBuiltin::Sum, vec![int_list(&[])]).expect("sum empty"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(MetaBuiltin::Sum, vec![int_list(&[-5, 2, -1])]).expect("sum negative"),
            MetaValue::Int(-4)
        );
        assert_eq!(
            call(MetaBuiltin::Product, vec![int_list(&[2, 3, 4])]).expect("product"),
            MetaValue::Int(24)
        );
        assert_eq!(
            call(MetaBuiltin::Product, vec![int_list(&[])]).expect("product empty"),
            MetaValue::Int(1)
        );
        assert_eq!(
            call(MetaBuiltin::Product, vec![int_list(&[0, 5])]).expect("product zero"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(MetaBuiltin::Product, vec![int_list(&[-2, -3])]).expect("product negative"),
            MetaValue::Int(6)
        );
        for (builtin, values) in [
            (MetaBuiltin::Sum, vec![i64::MAX, 1]),
            (MetaBuiltin::Product, vec![i64::MAX, 2]),
        ] {
            let error = call(builtin, vec![int_list(&values)]).unwrap_err();
            assert!(matches!(error, MetaError::ArithmeticOverflow { .. }));
            assert!(error.render().contains("overflow"));
        }
        let error = call(
            MetaBuiltin::Sum,
            vec![MetaExpr::List(vec![
                MetaExpr::Int(1),
                MetaExpr::Str("a".to_string()),
            ])],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("sum"));
        let error = call(
            MetaBuiltin::Product,
            vec![MetaExpr::List(vec![MetaExpr::Bool(true)])],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("product"));
        for builtin in [MetaBuiltin::Sum, MetaBuiltin::Product] {
            let error = call(builtin, vec![MetaExpr::Int(1)]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains(builtin.as_str()));
            for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_repeat_accepts_list_operands() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let value_list =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![list(&[1, 2]), MetaExpr::Int(3)]).expect("repeat list"),
            value_list(&[1, 2, 1, 2, 1, 2])
        );
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![list(&[1, 2]), MetaExpr::Int(1)]).expect("repeat once"),
            value_list(&[1, 2])
        );
        for count in [0, -3] {
            assert_eq!(
                call(
                    MetaBuiltin::Repeat,
                    vec![list(&[1, 2]), MetaExpr::Int(count)]
                )
                .expect("empty repeat count"),
                value_list(&[])
            );
        }
        assert_eq!(
            call(MetaBuiltin::Repeat, vec![list(&[]), MetaExpr::Int(5)]).expect("repeat empty"),
            value_list(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Repeat,
                vec![
                    MetaExpr::List(vec![MetaExpr::Tuple(vec![
                        MetaExpr::Int(1),
                        MetaExpr::Bool(true),
                    ])]),
                    MetaExpr::Int(2),
                ]
            )
            .expect("repeat tuple list"),
            MetaValue::List(vec![
                MetaValue::Tuple(vec![MetaValue::Int(1), MetaValue::Bool(true)]),
                MetaValue::Tuple(vec![MetaValue::Int(1), MetaValue::Bool(true)]),
            ])
        );
        let error = call(
            MetaBuiltin::Repeat,
            vec![
                MetaExpr::List(vec![MetaExpr::Int(1)]),
                MetaExpr::Str("2".to_string()),
            ],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("repeat"));
        let error = call(
            MetaBuiltin::Repeat,
            vec![MetaExpr::Tuple(vec![MetaExpr::Int(1)]), MetaExpr::Int(2)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("repeat"));
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Repeat,
                args: vec![list(&[1, 2, 3]), MetaExpr::Int(4)],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_contains_and_index_of_accept_list_operands() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![list(&[1, 2, 3]), MetaExpr::Int(2)]
            )
            .expect("list contains"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::Contains, vec![list(&[1, 2]), MetaExpr::Int(9)])
                .expect("list misses"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(MetaBuiltin::Contains, vec![list(&[]), MetaExpr::Int(1)])
                .expect("empty list contains"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                    ]),
                    MetaExpr::Str("b".to_string()),
                ]
            )
            .expect("string list contains"),
            MetaValue::Bool(true)
        );
        let tuple = MetaExpr::Tuple(vec![MetaExpr::Int(1), MetaExpr::Bool(true)]);
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![
                    MetaExpr::List(vec![tuple.clone(), MetaExpr::Tuple(vec![MetaExpr::Int(2)])]),
                    tuple,
                ]
            )
            .expect("tuple list contains"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(
                MetaBuiltin::Contains,
                vec![
                    MetaExpr::List(vec![MetaExpr::Bool(true)]),
                    MetaExpr::Bool(false),
                ]
            )
            .expect("bool list misses"),
            MetaValue::Bool(false)
        );
        assert_eq!(
            call(
                MetaBuiltin::IndexOf,
                vec![list(&[5, 6, 7]), MetaExpr::Int(6)]
            )
            .expect("list index finds"),
            MetaValue::Int(1)
        );
        assert_eq!(
            call(MetaBuiltin::IndexOf, vec![list(&[5]), MetaExpr::Int(9)])
                .expect("list index misses"),
            MetaValue::Int(-1)
        );
        assert_eq!(
            call(MetaBuiltin::IndexOf, vec![list(&[]), MetaExpr::Int(1)])
                .expect("empty list index"),
            MetaValue::Int(-1)
        );
        assert_eq!(
            call(
                MetaBuiltin::IndexOf,
                vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                        MetaExpr::Str("a".to_string()),
                    ]),
                    MetaExpr::Str("a".to_string()),
                ]
            )
            .expect("list index first"),
            MetaValue::Int(0)
        );
        assert_eq!(
            call(
                MetaBuiltin::IndexOf,
                vec![
                    MetaExpr::List(vec![MetaExpr::Bool(false), MetaExpr::Bool(true)]),
                    MetaExpr::Bool(true),
                ]
            )
            .expect("bool list index"),
            MetaValue::Int(1)
        );
        let error = call(
            MetaBuiltin::Contains,
            vec![MetaExpr::Int(1), MetaExpr::Int(1)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("contains"));
        let error = call(
            MetaBuiltin::IndexOf,
            vec![MetaExpr::Int(1), MetaExpr::Int(1)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("index_of"));
        let error = call(MetaBuiltin::Contains, vec![list(&[1])]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "contains"
        ));
        let error = call(
            MetaBuiltin::IndexOf,
            vec![list(&[1]), MetaExpr::Int(1), MetaExpr::Int(2)],
        )
        .unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 3,
                ..
            } if builtin == "index_of"
        ));
    }

    #[test]
    fn meta_slice_and_concat_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let value_list =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![list(&[1, 2, 3, 4]), MetaExpr::Int(1), MetaExpr::Int(3)]
            )
            .expect("slice middle"),
            value_list(&[2, 3])
        );
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![list(&[1, 2, 3]), MetaExpr::Int(0), MetaExpr::Int(3)]
            )
            .expect("slice full"),
            value_list(&[1, 2, 3])
        );
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![list(&[1, 2, 3]), MetaExpr::Int(2), MetaExpr::Int(2)]
            )
            .expect("slice empty"),
            value_list(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Slice,
                vec![list(&[]), MetaExpr::Int(0), MetaExpr::Int(0)]
            )
            .expect("slice empty list"),
            value_list(&[])
        );
        for (start, end) in [(-1, 1), (1, 3), (2, 1)] {
            let error = call(
                MetaBuiltin::Slice,
                vec![list(&[1, 2]), MetaExpr::Int(start), MetaExpr::Int(end)],
            )
            .unwrap_err();
            assert!(matches!(error, MetaError::IndexOutOfBounds { .. }));
            assert!(error.render().contains("out of bounds"));
        }
        let error = call(
            MetaBuiltin::Slice,
            vec![MetaExpr::Int(3), MetaExpr::Int(0), MetaExpr::Int(1)],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("slice"));
        let error = call(MetaBuiltin::Slice, vec![list(&[1]), MetaExpr::Int(0)]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 3,
                actual: 2,
                ..
            } if builtin == "slice"
        ));
        assert_eq!(
            call(MetaBuiltin::Concat, vec![list(&[1, 2]), list(&[3])]).expect("concat"),
            value_list(&[1, 2, 3])
        );
        assert_eq!(
            call(MetaBuiltin::Concat, vec![list(&[]), list(&[])]).expect("concat empty"),
            value_list(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Concat,
                vec![
                    MetaExpr::List(vec![MetaExpr::Str("a".to_string())]),
                    MetaExpr::List(vec![MetaExpr::Str("b".to_string())]),
                ]
            )
            .expect("concat strings"),
            MetaValue::List(vec![
                MetaValue::Str("a".to_string()),
                MetaValue::Str("b".to_string()),
            ])
        );
        let error = call(
            MetaBuiltin::Concat,
            vec![MetaExpr::Str("a".to_string()), list(&[1])],
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("concat"));
        let error = call(MetaBuiltin::Concat, vec![list(&[1])]).unwrap_err();
        assert!(matches!(
            error,
            MetaError::ArityMismatch {
                builtin,
                expected: 2,
                actual: 1,
                ..
            } if builtin == "concat"
        ));
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Concat,
                args: vec![list(&[1, 2, 3]), list(&[4, 5, 6])],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_sort_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let int_values =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::Sort, vec![int_list(&[3, 1, 2])]).expect("sort ints"),
            int_values(&[1, 2, 3])
        );
        assert_eq!(
            call(MetaBuiltin::Sort, vec![int_list(&[2, -1, 2, 0])]).expect("sort duplicates"),
            int_values(&[-1, 0, 2, 2])
        );
        assert_eq!(
            call(MetaBuiltin::Sort, vec![int_list(&[])]).expect("sort empty"),
            int_values(&[])
        );
        assert_eq!(
            call(MetaBuiltin::Sort, vec![int_list(&[7])]).expect("sort single"),
            int_values(&[7])
        );
        assert_eq!(
            call(
                MetaBuiltin::Sort,
                vec![MetaExpr::List(vec![
                    MetaExpr::Bool(true),
                    MetaExpr::Bool(false),
                    MetaExpr::Bool(true),
                ])]
            )
            .expect("sort bools"),
            MetaValue::List(vec![
                MetaValue::Bool(false),
                MetaValue::Bool(true),
                MetaValue::Bool(true),
            ])
        );
        assert_eq!(
            call(
                MetaBuiltin::Sort,
                vec![MetaExpr::List(vec![
                    MetaExpr::Str("b".to_string()),
                    MetaExpr::Str("a".to_string()),
                    MetaExpr::Str("c".to_string()),
                ])]
            )
            .expect("sort strings"),
            MetaValue::List(vec![
                MetaValue::Str("a".to_string()),
                MetaValue::Str("b".to_string()),
                MetaValue::Str("c".to_string()),
            ])
        );
        for args in [
            vec![MetaExpr::List(vec![
                MetaExpr::Int(1),
                MetaExpr::Str("a".to_string()),
            ])],
            vec![MetaExpr::List(vec![MetaExpr::Tuple(vec![
                MetaExpr::Int(1),
                MetaExpr::Int(2),
            ])])],
            vec![MetaExpr::Int(1)],
        ] {
            let error = call(MetaBuiltin::Sort, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("sort"));
        }
        for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
            let error = call(MetaBuiltin::Sort, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "sort"
            ));
        }
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Sort,
                args: vec![int_list(&[4, 3, 2, 1])],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_sort_desc_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let int_values =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::SortDesc, vec![int_list(&[1, 3, 2])]).expect("sort_desc ints"),
            int_values(&[3, 2, 1])
        );
        assert_eq!(
            call(MetaBuiltin::SortDesc, vec![int_list(&[2, -1, 2, 0])]).expect("sort_desc dupes"),
            int_values(&[2, 2, 0, -1])
        );
        assert_eq!(
            call(MetaBuiltin::SortDesc, vec![int_list(&[])]).expect("sort_desc empty"),
            int_values(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::SortDesc,
                vec![MetaExpr::List(vec![
                    MetaExpr::Bool(false),
                    MetaExpr::Bool(true),
                    MetaExpr::Bool(false),
                ])]
            )
            .expect("sort_desc bools"),
            MetaValue::List(vec![
                MetaValue::Bool(true),
                MetaValue::Bool(false),
                MetaValue::Bool(false),
            ])
        );
        assert_eq!(
            call(
                MetaBuiltin::SortDesc,
                vec![MetaExpr::List(vec![
                    MetaExpr::Str("b".to_string()),
                    MetaExpr::Str("c".to_string()),
                    MetaExpr::Str("a".to_string()),
                ])]
            )
            .expect("sort_desc strings"),
            MetaValue::List(vec![
                MetaValue::Str("c".to_string()),
                MetaValue::Str("b".to_string()),
                MetaValue::Str("a".to_string()),
            ])
        );
        for args in [
            vec![MetaExpr::List(vec![
                MetaExpr::Int(1),
                MetaExpr::Str("a".to_string()),
            ])],
            vec![MetaExpr::Int(1)],
        ] {
            let error = call(MetaBuiltin::SortDesc, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("sort_desc"));
        }
        for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
            let error = call(MetaBuiltin::SortDesc, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "sort_desc"
            ));
        }
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::SortDesc,
                args: vec![int_list(&[1, 2, 3, 4])],
            },
            MetaLimits {
                memory_cells: 10,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_at_and_remove_at_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let int_values =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::At,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(0)]
            )
            .expect("at list"),
            MetaValue::Int(4)
        );
        assert_eq!(
            call(
                MetaBuiltin::At,
                vec![int_list(&[4, 5, 6]), MetaExpr::Int(2)]
            )
            .expect("at list"),
            MetaValue::Int(6)
        );
        assert_eq!(
            call(
                MetaBuiltin::At,
                vec![MetaExpr::Str("caf\u{e9}".to_string()), MetaExpr::Int(3)]
            )
            .expect("at unicode text"),
            MetaValue::Str("\u{e9}".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::At,
                vec![MetaExpr::Str("abc".to_string()), MetaExpr::Int(0)]
            )
            .expect("at text"),
            MetaValue::Str("a".to_string())
        );
        for builtin in [MetaBuiltin::At, MetaBuiltin::RemoveAt] {
            for (args, index, len) in [
                (vec![int_list(&[1, 2]), MetaExpr::Int(-1)], -1, 2usize),
                (vec![int_list(&[1, 2]), MetaExpr::Int(2)], 2, 2usize),
                (
                    vec![MetaExpr::Str("caf\u{e9}".to_string()), MetaExpr::Int(4)],
                    4,
                    4usize,
                ),
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(
                    matches!(
                        error,
                        MetaError::IndexOutOfBounds {
                            index: got_index,
                            len: got_len,
                            ..
                        } if got_index == index && got_len == len
                    ),
                    "{} bounds",
                    builtin.as_str()
                );
            }
            for args in [
                vec![MetaExpr::Int(1), MetaExpr::Int(0)],
                vec![int_list(&[1]), MetaExpr::Str("0".to_string())],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [
                vec![int_list(&[1])],
                vec![int_list(&[1]), MetaExpr::Int(0), MetaExpr::Int(1)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 2,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
        assert_eq!(
            call(
                MetaBuiltin::RemoveAt,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(0)]
            )
            .expect("remove first"),
            int_values(&[2, 3])
        );
        assert_eq!(
            call(
                MetaBuiltin::RemoveAt,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(2)]
            )
            .expect("remove last"),
            int_values(&[1, 2])
        );
        assert_eq!(
            call(
                MetaBuiltin::RemoveAt,
                vec![int_list(&[7]), MetaExpr::Int(0)]
            )
            .expect("remove only"),
            int_values(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::RemoveAt,
                vec![MetaExpr::Str("abc".to_string()), MetaExpr::Int(1)]
            )
            .expect("remove text"),
            MetaValue::Str("ac".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::RemoveAt,
                vec![MetaExpr::Str("caf\u{e9}".to_string()), MetaExpr::Int(3)]
            )
            .expect("remove unicode text"),
            MetaValue::Str("caf".to_string())
        );
        assert_eq!(
            call(
                MetaBuiltin::RemoveAt,
                vec![MetaExpr::Str("x".to_string()), MetaExpr::Int(0)]
            )
            .expect("remove only char"),
            MetaValue::Str(String::new())
        );
        for (builtin, args) in [
            (
                MetaBuiltin::RemoveAt,
                vec![int_list(&[1]), MetaExpr::Int(0)],
            ),
            (
                MetaBuiltin::RemoveAt,
                vec![MetaExpr::Str("a".to_string()), MetaExpr::Int(0)],
            ),
        ] {
            let error = evaluate_meta(
                &MetaExpr::Builtin { builtin, args },
                MetaLimits {
                    memory_cells: 2,
                    ..MetaLimits::default()
                },
            )
            .unwrap_err();
            assert!(matches!(error, MetaError::Limit { .. }));
            assert!(error.render().contains("memory_cells"));
        }
    }

    #[test]
    fn meta_is_sorted_and_is_sorted_desc_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let text = |value: &str| MetaExpr::Str(value.to_string());
        for (args, ascending, descending) in [
            (int_list(&[1, 2, 2, 3]), true, false),
            (int_list(&[1, 3, 2]), false, false),
            (int_list(&[3, 2, 1]), false, true),
            (int_list(&[2, 1, 1]), false, true),
            (int_list(&[]), true, true),
            (int_list(&[7]), true, true),
            (
                MetaExpr::List(vec![MetaExpr::Bool(false), MetaExpr::Bool(true)]),
                true,
                false,
            ),
            (
                MetaExpr::List(vec![MetaExpr::Bool(true), MetaExpr::Bool(false)]),
                false,
                true,
            ),
            (
                MetaExpr::List(vec![text("a"), text("b"), text("c")]),
                true,
                false,
            ),
            (
                MetaExpr::List(vec![text("c"), text("b"), text("a")]),
                false,
                true,
            ),
            (MetaExpr::List(vec![text("a"), text("a")]), true, true),
        ] {
            assert_eq!(
                call(MetaBuiltin::IsSorted, vec![args.clone()]).expect("is_sorted result"),
                MetaValue::Bool(ascending)
            );
            assert_eq!(
                call(MetaBuiltin::IsSortedDesc, vec![args]).expect("is_sorted_desc result"),
                MetaValue::Bool(descending)
            );
        }
        for builtin in [MetaBuiltin::IsSorted, MetaBuiltin::IsSortedDesc] {
            for bad in [
                MetaExpr::Int(1),
                MetaExpr::List(vec![MetaExpr::Int(1), text("a")]),
                MetaExpr::List(vec![MetaExpr::List(vec![MetaExpr::Int(1)])]),
            ] {
                let error = call(builtin, vec![bad]).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_rotate_left_and_right_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let int_values =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        for (builtin, count, expected) in [
            (MetaBuiltin::RotateLeft, 0, vec![1, 2, 3, 4]),
            (MetaBuiltin::RotateLeft, 1, vec![2, 3, 4, 1]),
            (MetaBuiltin::RotateLeft, 4, vec![1, 2, 3, 4]),
            (MetaBuiltin::RotateLeft, 6, vec![3, 4, 1, 2]),
            (MetaBuiltin::RotateLeft, -1, vec![4, 1, 2, 3]),
            (MetaBuiltin::RotateRight, 0, vec![1, 2, 3, 4]),
            (MetaBuiltin::RotateRight, 1, vec![4, 1, 2, 3]),
            (MetaBuiltin::RotateRight, 5, vec![4, 1, 2, 3]),
            (MetaBuiltin::RotateRight, 6, vec![3, 4, 1, 2]),
            (MetaBuiltin::RotateRight, -1, vec![2, 3, 4, 1]),
        ] {
            assert_eq!(
                call(builtin, vec![int_list(&[1, 2, 3, 4]), MetaExpr::Int(count)])
                    .expect("rotate result"),
                int_values(&expected),
                "{} by {count}",
                builtin.as_str()
            );
        }
        assert_eq!(
            call(
                MetaBuiltin::RotateLeft,
                vec![int_list(&[]), MetaExpr::Int(3)]
            )
            .expect("rotate empty"),
            int_values(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::RotateLeft,
                vec![int_list(&[7]), MetaExpr::Int(2)]
            )
            .expect("rotate single"),
            int_values(&[7])
        );
        assert_eq!(
            call(
                MetaBuiltin::RotateLeft,
                vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                        MetaExpr::Str("c".to_string()),
                    ]),
                    MetaExpr::Int(1)
                ]
            )
            .expect("rotate strings"),
            MetaValue::List(vec![
                MetaValue::Str("b".to_string()),
                MetaValue::Str("c".to_string()),
                MetaValue::Str("a".to_string()),
            ])
        );
        for builtin in [MetaBuiltin::RotateLeft, MetaBuiltin::RotateRight] {
            for args in [
                vec![MetaExpr::Int(1), MetaExpr::Int(1)],
                vec![int_list(&[1]), MetaExpr::Str("1".to_string())],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [
                vec![int_list(&[1])],
                vec![int_list(&[1]), MetaExpr::Int(0), MetaExpr::Int(1)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 2,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
        for builtin in [MetaBuiltin::RotateLeft, MetaBuiltin::RotateRight] {
            let error = evaluate_meta(
                &MetaExpr::Builtin {
                    builtin,
                    args: vec![int_list(&[1, 2]), MetaExpr::Int(1)],
                },
                MetaLimits {
                    memory_cells: 5,
                    ..MetaLimits::default()
                },
            )
            .unwrap_err();
            assert!(matches!(error, MetaError::Limit { .. }));
            assert!(error.render().contains("memory_cells"));
        }
    }

    #[test]
    fn meta_strip_prefix_and_suffix_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        let out = |value: &str| MetaValue::Str(value.to_string());
        for (builtin, source, affix, expected) in [
            (MetaBuiltin::StripPrefix, "foobar", "foo", "bar"),
            (MetaBuiltin::StripPrefix, "foobar", "bar", "foobar"),
            (MetaBuiltin::StripPrefix, "abc", "", "abc"),
            (MetaBuiltin::StripPrefix, "", "x", ""),
            (MetaBuiltin::StripPrefix, "caf\u{e9}", "caf", "\u{e9}"),
            (MetaBuiltin::StripSuffix, "foobar", "bar", "foo"),
            (MetaBuiltin::StripSuffix, "foobar", "foo", "foobar"),
            (MetaBuiltin::StripSuffix, "abc", "", "abc"),
            (MetaBuiltin::StripSuffix, "", "x", ""),
            (MetaBuiltin::StripSuffix, "caf\u{e9}", "\u{e9}", "caf"),
        ] {
            assert_eq!(
                call(builtin, vec![text(source), text(affix)]).expect("strip result"),
                out(expected),
                "{} {source:?} {affix:?}",
                builtin.as_str()
            );
        }
        for builtin in [MetaBuiltin::StripPrefix, MetaBuiltin::StripSuffix] {
            for args in [
                vec![MetaExpr::Int(1), text("a")],
                vec![text("a"), MetaExpr::Bool(true)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [vec![text("a")], vec![text("a"), text("b"), text("c")]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 2,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
        for builtin in [MetaBuiltin::StripPrefix, MetaBuiltin::StripSuffix] {
            let error = evaluate_meta(
                &MetaExpr::Builtin {
                    builtin,
                    args: vec![text("abcd"), text("a")],
                },
                MetaLimits {
                    memory_cells: 10,
                    ..MetaLimits::default()
                },
            )
            .unwrap_err();
            assert!(matches!(error, MetaError::Limit { .. }));
            assert!(error.render().contains("memory_cells"));
        }
    }

    #[test]
    fn meta_enumerate_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        assert_eq!(
            call(MetaBuiltin::Enumerate, vec![int_list(&[10, 20])]).expect("enumerate ints"),
            MetaValue::List(vec![
                MetaValue::Tuple(vec![MetaValue::Int(0), MetaValue::Int(10)]),
                MetaValue::Tuple(vec![MetaValue::Int(1), MetaValue::Int(20)]),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Enumerate, vec![int_list(&[])]).expect("enumerate empty"),
            MetaValue::List(vec![])
        );
        assert_eq!(
            call(
                MetaBuiltin::Enumerate,
                vec![MetaExpr::List(vec![
                    MetaExpr::Str("a".to_string()),
                    MetaExpr::Str("b".to_string()),
                ])]
            )
            .expect("enumerate strings"),
            MetaValue::List(vec![
                MetaValue::Tuple(vec![MetaValue::Int(0), MetaValue::Str("a".to_string())]),
                MetaValue::Tuple(vec![MetaValue::Int(1), MetaValue::Str("b".to_string())]),
            ])
        );
        for bad in [MetaExpr::Int(1), MetaExpr::Str("ab".to_string())] {
            let error = call(MetaBuiltin::Enumerate, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("enumerate"));
        }
        for args in [vec![], vec![int_list(&[1]), int_list(&[2])]] {
            let error = call(MetaBuiltin::Enumerate, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "enumerate"
            ));
        }
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Enumerate,
                args: vec![int_list(&[1, 2])],
            },
            MetaLimits {
                memory_cells: 9,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_transpose_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let matrix = |rows: &[&[i64]]| {
            MetaExpr::List(
                rows.iter()
                    .map(|row| MetaExpr::List(row.iter().map(|v| MetaExpr::Int(*v)).collect()))
                    .collect(),
            )
        };
        let out = |rows: &[&[i64]]| {
            MetaValue::List(
                rows.iter()
                    .map(|row| MetaValue::List(row.iter().map(|v| MetaValue::Int(*v)).collect()))
                    .collect(),
            )
        };
        assert_eq!(
            call(
                MetaBuiltin::Transpose,
                vec![matrix(&[&[1, 2, 3], &[4, 5, 6]])]
            )
            .expect("transpose matrix"),
            out(&[&[1, 4], &[2, 5], &[3, 6]])
        );
        assert_eq!(
            call(MetaBuiltin::Transpose, vec![matrix(&[&[1, 2]])]).expect("transpose row"),
            out(&[&[1], &[2]])
        );
        assert_eq!(
            call(MetaBuiltin::Transpose, vec![matrix(&[&[], &[]])]).expect("transpose empty rows"),
            out(&[])
        );
        assert_eq!(
            call(MetaBuiltin::Transpose, vec![matrix(&[])]).expect("transpose empty"),
            out(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Transpose,
                vec![MetaExpr::List(vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string())
                    ]),
                    MetaExpr::List(vec![
                        MetaExpr::Str("c".to_string()),
                        MetaExpr::Str("d".to_string())
                    ]),
                ])]
            )
            .expect("transpose strings"),
            MetaValue::List(vec![
                MetaValue::List(vec![
                    MetaValue::Str("a".to_string()),
                    MetaValue::Str("c".to_string())
                ]),
                MetaValue::List(vec![
                    MetaValue::Str("b".to_string()),
                    MetaValue::Str("d".to_string())
                ]),
            ])
        );
        for bad in [
            MetaExpr::Int(1),
            MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)]),
            matrix(&[&[1, 2], &[3]]),
            matrix(&[&[1], &[2, 3]]),
        ] {
            let error = call(MetaBuiltin::Transpose, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("transpose"));
        }
        for args in [vec![], vec![matrix(&[&[1]]), matrix(&[&[2]])]] {
            let error = call(MetaBuiltin::Transpose, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "transpose"
            ));
        }
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Transpose,
                args: vec![matrix(&[&[1, 2], &[3, 4]])],
            },
            MetaLimits {
                memory_cells: 13,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_intersperse_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let int_list =
            |values: &[i64]| MetaExpr::List(values.iter().map(|v| MetaExpr::Int(*v)).collect());
        let int_values =
            |values: &[i64]| MetaValue::List(values.iter().map(|v| MetaValue::Int(*v)).collect());
        assert_eq!(
            call(
                MetaBuiltin::Intersperse,
                vec![int_list(&[1, 2, 3]), MetaExpr::Int(0)]
            )
            .expect("intersperse ints"),
            int_values(&[1, 0, 2, 0, 3])
        );
        assert_eq!(
            call(
                MetaBuiltin::Intersperse,
                vec![int_list(&[]), MetaExpr::Int(0)]
            )
            .expect("intersperse empty"),
            int_values(&[])
        );
        assert_eq!(
            call(
                MetaBuiltin::Intersperse,
                vec![int_list(&[7]), MetaExpr::Int(0)]
            )
            .expect("intersperse single"),
            int_values(&[7])
        );
        assert_eq!(
            call(
                MetaBuiltin::Intersperse,
                vec![
                    MetaExpr::List(vec![MetaExpr::Bool(true), MetaExpr::Bool(false),]),
                    MetaExpr::Bool(false)
                ]
            )
            .expect("intersperse bools"),
            MetaValue::List(vec![
                MetaValue::Bool(true),
                MetaValue::Bool(false),
                MetaValue::Bool(false),
            ])
        );
        assert_eq!(
            call(
                MetaBuiltin::Intersperse,
                vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                    ]),
                    MetaExpr::Str("-".to_string())
                ]
            )
            .expect("intersperse strings"),
            MetaValue::List(vec![
                MetaValue::Str("a".to_string()),
                MetaValue::Str("-".to_string()),
                MetaValue::Str("b".to_string()),
            ])
        );
        for args in [
            vec![MetaExpr::Int(1), MetaExpr::Int(0)],
            vec![MetaExpr::Str("ab".to_string()), MetaExpr::Int(0)],
        ] {
            let error = call(MetaBuiltin::Intersperse, args).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("intersperse"));
        }
        for args in [
            vec![int_list(&[1])],
            vec![int_list(&[1]), MetaExpr::Int(0), MetaExpr::Int(1)],
        ] {
            let error = call(MetaBuiltin::Intersperse, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 2,
                    ..
                } if builtin == "intersperse"
            ));
        }
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Intersperse,
                args: vec![int_list(&[1, 2]), MetaExpr::Int(0)],
            },
            MetaLimits {
                memory_cells: 7,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_ord_and_chr_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        for (source, code) in [("A", 65), ("\u{e9}", 233), ("\u{1F600}", 128512)] {
            assert_eq!(
                call(MetaBuiltin::Ord, vec![text(source)]).expect("ord result"),
                MetaValue::Int(code),
                "ord {source:?}"
            );
            assert_eq!(
                call(MetaBuiltin::Chr, vec![MetaExpr::Int(code)]).expect("chr result"),
                MetaValue::Str(source.to_string()),
                "chr {code}"
            );
        }
        assert_eq!(
            call(MetaBuiltin::Chr, vec![MetaExpr::Int(0)]).expect("chr nul"),
            MetaValue::Str("\u{0}".to_string())
        );
        for bad in [
            text(""),
            text("ab"),
            MetaExpr::Int(65),
            MetaExpr::Bool(true),
        ] {
            let error = call(MetaBuiltin::Ord, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("ord"));
        }
        for bad in [
            MetaExpr::Int(-1),
            MetaExpr::Int(0x11_0000),
            MetaExpr::Int(0xD800),
            text("A"),
            MetaExpr::Bool(true),
        ] {
            let error = call(MetaBuiltin::Chr, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("chr"));
        }
        for builtin in [MetaBuiltin::Ord, MetaBuiltin::Chr] {
            for args in [vec![], vec![text("a"), text("b")]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Chr,
                args: vec![MetaExpr::Int(65)],
            },
            MetaLimits {
                memory_cells: 2,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_parse_bool_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::ParseBool, vec![text("true")]).expect("parse true"),
            MetaValue::Bool(true)
        );
        assert_eq!(
            call(MetaBuiltin::ParseBool, vec![text("false")]).expect("parse false"),
            MetaValue::Bool(false)
        );
        for input in ["", "True", "FALSE", " true", "1", "falsey", "yes"] {
            let error = call(MetaBuiltin::ParseBool, vec![text(input)]).unwrap_err();
            assert!(
                matches!(error, MetaError::TypeMismatch { .. }),
                "expected type error for {input:?}"
            );
            assert!(error.render().contains("parse_bool"));
        }
        for bad in [MetaExpr::Int(1), MetaExpr::Bool(true), text("t")] {
            let error = call(MetaBuiltin::ParseBool, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("parse_bool"));
        }
        for args in [vec![], vec![text("true"), text("false")]] {
            let error = call(MetaBuiltin::ParseBool, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin,
                    expected: 1,
                    ..
                } if builtin == "parse_bool"
            ));
        }
    }

    #[test]
    fn meta_is_lower_and_is_upper_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        for (builtin, value, expected) in [
            (MetaBuiltin::IsLower, "abc", true),
            (MetaBuiltin::IsLower, "a\u{e9}", true),
            (MetaBuiltin::IsLower, "abc123", false),
            (MetaBuiltin::IsLower, "Abc", false),
            (MetaBuiltin::IsLower, "", false),
            (MetaBuiltin::IsUpper, "ABC", true),
            (MetaBuiltin::IsUpper, "\u{c9}", true),
            (MetaBuiltin::IsUpper, "ABC1", false),
            (MetaBuiltin::IsUpper, "aBc", false),
            (MetaBuiltin::IsUpper, "", false),
        ] {
            assert_eq!(
                call(builtin, vec![text(value)]).expect("predicate result"),
                MetaValue::Bool(expected),
                "{} on {value:?}",
                builtin.as_str()
            );
        }
        for builtin in [MetaBuiltin::IsLower, MetaBuiltin::IsUpper] {
            for bad in [
                MetaExpr::Int(1),
                MetaExpr::Bool(false),
                MetaExpr::List(vec![]),
            ] {
                let error = call(builtin, vec![bad]).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [vec![], vec![text("a"), text("b")]] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 1,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_is_ascii_builtin() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        for (value, expected) in [
            ("abc123", true),
            (" ~\t", true),
            ("", false),
            ("caf\u{e9}", false),
            ("\u{1f600}", false),
        ] {
            assert_eq!(
                call(MetaBuiltin::IsAscii, vec![text(value)]).expect("predicate result"),
                MetaValue::Bool(expected),
                "is_ascii on {value:?}"
            );
        }
        for bad in [
            MetaExpr::Int(1),
            MetaExpr::Bool(false),
            MetaExpr::List(vec![]),
        ] {
            let error = call(MetaBuiltin::IsAscii, vec![bad]).unwrap_err();
            assert!(matches!(error, MetaError::TypeMismatch { .. }));
            assert!(error.render().contains("is_ascii"));
        }
        for args in [vec![], vec![text("a"), text("b")]] {
            let error = call(MetaBuiltin::IsAscii, args).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin: name,
                    expected: 1,
                    ..
                } if name == "is_ascii"
            ));
        }
    }

    #[test]
    fn meta_gcd_and_lcm_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        for (builtin, left, right, expected) in [
            (MetaBuiltin::Gcd, 12, 18, 6),
            (MetaBuiltin::Gcd, -12, 18, 6),
            (MetaBuiltin::Gcd, 12, -18, 6),
            (MetaBuiltin::Gcd, -12, -18, 6),
            (MetaBuiltin::Gcd, 0, 0, 0),
            (MetaBuiltin::Gcd, 0, -5, 5),
            (MetaBuiltin::Gcd, 7, 0, 7),
            (MetaBuiltin::Lcm, 4, 6, 12),
            (MetaBuiltin::Lcm, -4, 6, 12),
            (MetaBuiltin::Lcm, 0, 9, 0),
            (MetaBuiltin::Lcm, 9, 0, 0),
            (MetaBuiltin::Lcm, 7, 3, 21),
        ] {
            assert_eq!(
                call(builtin, vec![MetaExpr::Int(left), MetaExpr::Int(right)])
                    .expect("integer result"),
                MetaValue::Int(expected),
                "{} on {left}, {right}",
                builtin.as_str()
            );
        }
        let overflow = call(
            MetaBuiltin::Gcd,
            vec![MetaExpr::Int(i64::MIN), MetaExpr::Int(0)],
        )
        .unwrap_err();
        assert!(matches!(overflow, MetaError::ArithmeticOverflow { .. }));
        let lcm_overflow = call(
            MetaBuiltin::Lcm,
            vec![MetaExpr::Int(i64::MAX), MetaExpr::Int(i64::MAX - 1)],
        )
        .unwrap_err();
        assert!(matches!(lcm_overflow, MetaError::ArithmeticOverflow { .. }));
        for builtin in [MetaBuiltin::Gcd, MetaBuiltin::Lcm] {
            for bad in [
                vec![MetaExpr::Int(1), MetaExpr::Bool(true)],
                vec![MetaExpr::Str("2".to_string()), MetaExpr::Int(3)],
                vec![MetaExpr::Int(2), MetaExpr::List(vec![])],
            ] {
                let error = call(builtin, bad).unwrap_err();
                assert!(matches!(error, MetaError::TypeMismatch { .. }));
                assert!(error.render().contains(builtin.as_str()));
            }
            for args in [
                vec![MetaExpr::Int(2)],
                vec![MetaExpr::Int(2), MetaExpr::Int(3), MetaExpr::Int(4)],
            ] {
                let error = call(builtin, args).unwrap_err();
                assert!(matches!(
                    error,
                    MetaError::ArityMismatch {
                        builtin: name,
                        expected: 2,
                        ..
                    } if name == builtin.as_str()
                ));
            }
        }
    }

    #[test]
    fn meta_range_and_reverse_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::Range, vec![MetaExpr::Int(0), MetaExpr::Int(3)]).expect("range"),
            MetaValue::List(vec![
                MetaValue::Int(0),
                MetaValue::Int(1),
                MetaValue::Int(2),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Range, vec![MetaExpr::Int(3), MetaExpr::Int(3)])
                .expect("empty range"),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            call(MetaBuiltin::Range, vec![MetaExpr::Int(3), MetaExpr::Int(0)])
                .expect("reversed bounds"),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            call(
                MetaBuiltin::Range,
                vec![MetaExpr::Int(-2), MetaExpr::Int(2)]
            )
            .expect("negative start"),
            MetaValue::List(vec![
                MetaValue::Int(-2),
                MetaValue::Int(-1),
                MetaValue::Int(0),
                MetaValue::Int(1),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Reverse, vec![text("abc")]).expect("reverse ascii"),
            MetaValue::Str("cba".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Reverse, vec![text("caf\u{e9}")]).expect("reverse utf8"),
            MetaValue::Str("\u{e9}fac".to_string())
        );
        assert_eq!(
            call(MetaBuiltin::Reverse, vec![text("")]).expect("reverse empty"),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            call(
                MetaBuiltin::Reverse,
                vec![MetaExpr::List(vec![
                    MetaExpr::Int(1),
                    MetaExpr::Int(2),
                    MetaExpr::Int(3),
                ])]
            )
            .expect("reverse list"),
            MetaValue::List(vec![
                MetaValue::Int(3),
                MetaValue::Int(2),
                MetaValue::Int(1),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Reverse, vec![MetaExpr::List(Vec::new())])
                .expect("reverse empty list"),
            MetaValue::List(Vec::new())
        );
        let error = call(MetaBuiltin::Range, vec![text("a"), MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("range"));
        let error = call(MetaBuiltin::Reverse, vec![MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("reverse"));
        for (builtin, args) in [
            (MetaBuiltin::Range, vec![MetaExpr::Int(1)]),
            (
                MetaBuiltin::Reverse,
                vec![MetaExpr::Str("a".to_string()), MetaExpr::Int(1)],
            ),
        ] {
            let error = call(builtin, args).unwrap_err();
            assert!(
                matches!(error, MetaError::ArityMismatch { .. }),
                "expected arity error for {}",
                builtin.as_str()
            );
        }
        let limits = MetaLimits {
            memory_cells: 10,
            ..MetaLimits::default()
        };
        let error = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Range,
                args: vec![MetaExpr::Int(0), MetaExpr::Int(100)],
            },
            limits,
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::Limit { .. }));
        assert!(error.render().contains("memory_cells"));
    }

    #[test]
    fn meta_chars_and_parse_int_builtins() {
        let call = |builtin: MetaBuiltin, args: Vec<MetaExpr>| {
            evaluate_meta(&MetaExpr::Builtin { builtin, args }, MetaLimits::default())
        };
        let text = |value: &str| MetaExpr::Str(value.to_string());
        assert_eq!(
            call(MetaBuiltin::Chars, vec![text("")]).expect("empty chars"),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            call(MetaBuiltin::Chars, vec![text("ab")]).expect("ascii chars"),
            MetaValue::List(vec![
                MetaValue::Str("a".to_string()),
                MetaValue::Str("b".to_string()),
            ])
        );
        assert_eq!(
            call(MetaBuiltin::Chars, vec![text("caf\u{e9}")]).expect("utf8 chars"),
            MetaValue::List(vec![
                MetaValue::Str("c".to_string()),
                MetaValue::Str("a".to_string()),
                MetaValue::Str("f".to_string()),
                MetaValue::Str("\u{e9}".to_string()),
            ])
        );
        for (input, expected) in [
            ("42", 42),
            ("-7", -7),
            ("+13", 13),
            ("0", 0),
            ("9223372036854775807", i64::MAX),
            ("-9223372036854775808", i64::MIN),
        ] {
            assert_eq!(
                call(MetaBuiltin::ParseInt, vec![text(input)]).expect("parse decimal"),
                MetaValue::Int(expected)
            );
        }
        for input in ["", "-", "+", " 1", "1 ", "1_0", "abc", "1.5"] {
            let error = call(MetaBuiltin::ParseInt, vec![text(input)]).unwrap_err();
            assert!(
                matches!(error, MetaError::TypeMismatch { .. }),
                "expected type error for {input:?}"
            );
            assert!(error.render().contains("parse_int"));
        }
        let error = call(MetaBuiltin::ParseInt, vec![text("9223372036854775808")]).unwrap_err();
        assert!(matches!(error, MetaError::ArithmeticOverflow { .. }));
        let error = call(MetaBuiltin::ParseInt, vec![MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("parse_int"));
        let error = call(MetaBuiltin::Chars, vec![MetaExpr::Int(1)]).unwrap_err();
        assert!(matches!(error, MetaError::TypeMismatch { .. }));
        assert!(error.render().contains("chars"));
        for builtin in [MetaBuiltin::Chars, MetaBuiltin::ParseInt] {
            let error = call(builtin, vec![text("a"), text("b")]).unwrap_err();
            assert!(matches!(
                error,
                MetaError::ArityMismatch {
                    builtin: name,
                    expected: 1,
                    actual: 2,
                    ..
                } if name == builtin.as_str()
            ));
        }
    }

    #[test]
    fn meta_splice_accepts_only_matching_declaration_syntax_values() {
        let make = |kind| MetaSyntax {
            kind,
            provenance: MetaSyntaxProvenance::CallSite,
            binders: Vec::new(),
            spans: vec![Span::new(2, 3)],
        };
        for (position, kind) in [
            (MetaSplicePosition::Decl, MetaSyntaxKind::Decl),
            (MetaSplicePosition::Field, MetaSyntaxKind::Field),
            (MetaSplicePosition::Variant, MetaSyntaxKind::Variant),
            (MetaSplicePosition::Method, MetaSyntaxKind::Method),
        ] {
            let syntax = make(kind);
            let value = evaluate_meta(
                &MetaExpr::Splice {
                    position,
                    value: Box::new(MetaExpr::Syntax(Box::new(syntax.clone()))),
                },
                MetaLimits::default(),
            )
            .expect("matching splice accepted");
            assert_eq!(value, MetaValue::Syntax(Box::new(syntax)));
        }
        let mismatch = evaluate_meta(
            &MetaExpr::Splice {
                position: MetaSplicePosition::Field,
                value: Box::new(MetaExpr::Syntax(Box::new(make(MetaSyntaxKind::Decl)))),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(mismatch, MetaError::SpliceMismatch { .. }));
        assert!(mismatch.render().contains("splice at `field`"));
        assert!(mismatch.render().contains("expects field syntax, got decl"));
        assert!(mismatch.render().contains("splice field"));

        let non_syntax = evaluate_meta(
            &MetaExpr::Splice {
                position: MetaSplicePosition::Decl,
                value: Box::new(MetaExpr::Int(1)),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(non_syntax, MetaError::TypeMismatch { .. }));
    }

    #[test]
    fn meta_syntax_values_carry_provenance_binders_spans_and_hygiene() {
        let syntax = MetaSyntax {
            kind: MetaSyntaxKind::Decl,
            provenance: MetaSyntaxProvenance::DefinitionSite,
            binders: vec![
                MetaSyntaxBinder {
                    name: "x".to_string(),
                    origin: MetaBinderOrigin::DefinitionSite,
                },
                MetaSyntaxBinder {
                    name: "y".to_string(),
                    origin: MetaBinderOrigin::CallSite,
                },
            ],
            spans: vec![Span::new(1, 1), Span::new(3, 5)],
        };
        let value = evaluate_meta(
            &MetaExpr::Syntax(Box::new(syntax.clone())),
            MetaLimits::default(),
        )
        .expect("syntax value evaluates");
        assert_eq!(value, MetaValue::Syntax(Box::new(syntax.clone())));
        assert_eq!(value.cell_count(), 6);
        assert_eq!(value.node_count(), 5);
        assert_ne!(
            MetaSyntaxProvenance::DefinitionSite,
            MetaSyntaxProvenance::CallSite
        );
        assert_ne!(
            MetaSyntaxProvenance::CallSite,
            MetaSyntaxProvenance::Expansion(0)
        );
        assert_ne!(MetaBinderOrigin::DefinitionSite, MetaBinderOrigin::CallSite);

        let mut hygiene = MetaHygiene::new();
        assert_eq!(hygiene.next_counter(), 0);
        assert_eq!(
            hygiene.fresh_name("tmp", MetaBinderOrigin::CallSite),
            "__octo_call_tmp_1"
        );
        assert_eq!(
            hygiene.fresh_name("tmp", MetaBinderOrigin::DefinitionSite),
            "__octo_def_tmp_2"
        );
        assert_eq!(hygiene.provenance(), MetaSyntaxProvenance::Expansion(3));
        let mut other = MetaHygiene::new();
        assert_eq!(
            other.fresh_name("tmp", MetaBinderOrigin::CallSite),
            "__octo_call_tmp_0"
        );
    }

    #[test]
    fn meta_expansion_manifest_encoding_is_canonical_and_digest_stable() {
        let manifest = MetaExpansionManifest {
            module: Some("app".to_string()),
            schema_digest: "0123456789abcdef0123456789abcdef".to_string(),
            expansions: vec![
                MetaExpansion {
                    position: MetaSplicePosition::Decl,
                    syntax: MetaSyntax {
                        kind: MetaSyntaxKind::Decl,
                        provenance: MetaSyntaxProvenance::DefinitionSite,
                        binders: vec![MetaSyntaxBinder {
                            name: "__octo_def_x_1".to_string(),
                            origin: MetaBinderOrigin::DefinitionSite,
                        }],
                        spans: vec![Span::new(2, 3)],
                    },
                },
                MetaExpansion {
                    position: MetaSplicePosition::Field,
                    syntax: MetaSyntax {
                        kind: MetaSyntaxKind::Field,
                        provenance: MetaSyntaxProvenance::Expansion(4),
                        binders: Vec::new(),
                        spans: vec![Span::new(7, 1), Span::new(9, 2)],
                    },
                },
            ],
        };
        let encoded = manifest.canonical_record().encode();
        assert!(encoded.starts_with("v:21:octo-meta-manifest-v1;"));
        assert!(encoded.contains("f:12:expansion_id=i:4;"));
        assert!(encoded.contains("f:10:provenance=s:9:expansion;"));
        assert!(encoded.contains("f:10:provenance=s:15:definition_site;"));
        assert!(encoded.contains("f:7:binders=l:1:["));
        assert_eq!(manifest.digest_hex().len(), 32);

        let repeat = MetaExpansionManifest {
            module: Some("app".to_string()),
            schema_digest: "0123456789abcdef0123456789abcdef".to_string(),
            expansions: manifest.expansions.clone(),
        };
        assert_eq!(manifest.digest_hex(), repeat.digest_hex());

        let mut changed_module = repeat.clone();
        changed_module.module = Some("other".to_string());
        assert_ne!(manifest.digest_hex(), changed_module.digest_hex());

        let mut changed_schema = repeat.clone();
        changed_schema.schema_digest = "ffffffffffffffffffffffffffffffff".to_string();
        assert_ne!(manifest.digest_hex(), changed_schema.digest_hex());

        let mut changed_position = repeat.clone();
        changed_position.expansions[0].position = MetaSplicePosition::Method;
        assert_ne!(manifest.digest_hex(), changed_position.digest_hex());

        let mut changed_kind = repeat.clone();
        changed_kind.expansions[1].syntax.kind = MetaSyntaxKind::Method;
        assert_ne!(manifest.digest_hex(), changed_kind.digest_hex());

        let mut changed_provenance = repeat.clone();
        changed_provenance.expansions[0].syntax.provenance = MetaSyntaxProvenance::Expansion(0);
        assert_ne!(manifest.digest_hex(), changed_provenance.digest_hex());

        let mut changed_binder_origin = repeat.clone();
        changed_binder_origin.expansions[0].syntax.binders[0].origin = MetaBinderOrigin::CallSite;
        assert_ne!(manifest.digest_hex(), changed_binder_origin.digest_hex());

        let mut changed_binder_name = repeat.clone();
        changed_binder_name.expansions[0].syntax.binders[0].name = "__octo_def_y_1".to_string();
        assert_ne!(manifest.digest_hex(), changed_binder_name.digest_hex());

        let mut changed_span = repeat.clone();
        changed_span.expansions[1].syntax.spans[1] = Span::new(9, 3);
        assert_ne!(manifest.digest_hex(), changed_span.digest_hex());

        let mut swapped_order = repeat.clone();
        swapped_order.expansions.swap(0, 1);
        assert_ne!(manifest.digest_hex(), swapped_order.digest_hex());
    }

    #[test]
    fn meta_expansion_manifest_validates_against_reflection_schema() {
        let schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n"),
            Some("app"),
        );
        let manifest = MetaExpansionManifest {
            module: Some("app".to_string()),
            schema_digest: schema.digest_hex(),
            expansions: vec![
                MetaExpansion {
                    position: MetaSplicePosition::Decl,
                    syntax: MetaSyntax {
                        kind: MetaSyntaxKind::Decl,
                        provenance: MetaSyntaxProvenance::DefinitionSite,
                        binders: Vec::new(),
                        spans: Vec::new(),
                    },
                },
                MetaExpansion {
                    position: MetaSplicePosition::Field,
                    syntax: MetaSyntax {
                        kind: MetaSyntaxKind::Field,
                        provenance: MetaSyntaxProvenance::Expansion(1),
                        binders: Vec::new(),
                        spans: vec![Span::new(1, 1)],
                    },
                },
            ],
        };
        assert_eq!(manifest.validate_against(&schema), Ok(()));

        let mut wrong_digest = manifest.clone();
        wrong_digest.schema_digest = "ffffffffffffffffffffffffffffffff".to_string();
        let error = wrong_digest
            .validate_against(&schema)
            .expect_err("wrong schema digest rejected");
        assert_eq!(
            error,
            MetaManifestError::SchemaDigestMismatch {
                manifest: "ffffffffffffffffffffffffffffffff".to_string(),
                schema: schema.digest_hex(),
            }
        );
        assert!(error.render().contains("manifest schema digest mismatch"));
        assert!(error.render().contains(&schema.digest_hex()));

        let mut wrong_position = manifest.clone();
        wrong_position.expansions[1].position = MetaSplicePosition::Method;
        let error = wrong_position
            .validate_against(&schema)
            .expect_err("position/kind mismatch rejected");
        assert_eq!(
            error,
            MetaManifestError::PositionMismatch {
                index: 1,
                position: MetaSplicePosition::Method,
                expected: MetaSyntaxKind::Method,
                actual: MetaSyntaxKind::Field,
            }
        );
        assert!(
            error
                .render()
                .contains("manifest expansion 1 at `method` expects method syntax, got field")
        );

        let mut both = wrong_position.clone();
        both.schema_digest = "00000000000000000000000000000000".to_string();
        assert!(matches!(
            both.validate_against(&schema),
            Err(MetaManifestError::SchemaDigestMismatch { .. })
        ));
    }

    #[test]
    fn meta_expansion_manifest_builder_threads_hygiene_and_schema_context() {
        let schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\nstruct Hidden:\n    y: Int\n"),
            Some("app"),
        );
        let decl = MetaSyntax {
            kind: MetaSyntaxKind::Decl,
            provenance: MetaSyntaxProvenance::DefinitionSite,
            binders: vec![MetaSyntaxBinder {
                name: "x".to_string(),
                origin: MetaBinderOrigin::DefinitionSite,
            }],
            spans: vec![Span::new(1, 1)],
        };
        let field = MetaSyntax {
            kind: MetaSyntaxKind::Field,
            provenance: MetaSyntaxProvenance::CallSite,
            binders: vec![
                MetaSyntaxBinder {
                    name: "x".to_string(),
                    origin: MetaBinderOrigin::DefinitionSite,
                },
                MetaSyntaxBinder {
                    name: "y".to_string(),
                    origin: MetaBinderOrigin::CallSite,
                },
            ],
            spans: vec![Span::new(2, 1)],
        };
        let requests = vec![
            MetaSpliceRequest {
                position: MetaSplicePosition::Decl,
                expr: MetaExpr::If {
                    cond: Box::new(MetaExpr::Decl {
                        name: "Point".to_string(),
                        kind: None,
                        field: MetaDeclField::Exists,
                    }),
                    then_branch: Box::new(MetaExpr::Hygiene {
                        value: Box::new(MetaExpr::Syntax(Box::new(decl.clone()))),
                    }),
                    else_branch: Box::new(MetaExpr::Bool(false)),
                },
            },
            MetaSpliceRequest {
                position: MetaSplicePosition::Field,
                expr: MetaExpr::Hygiene {
                    value: Box::new(MetaExpr::Syntax(Box::new(field.clone()))),
                },
            },
        ];
        let manifest =
            build_meta_expansion_manifest(Some("app"), &schema, &requests, MetaLimits::default())
                .expect("manifest builds");
        assert_eq!(manifest.module.as_deref(), Some("app"));
        assert_eq!(manifest.schema_digest, schema.digest_hex());
        assert_eq!(manifest.expansions.len(), 2);
        assert_eq!(manifest.expansions[0].position, MetaSplicePosition::Decl);
        assert_eq!(manifest.expansions[0].syntax.kind, MetaSyntaxKind::Decl);
        assert_eq!(
            manifest.expansions[0].syntax.provenance,
            MetaSyntaxProvenance::Expansion(0)
        );
        assert_eq!(
            manifest.expansions[0].syntax.binders,
            vec![MetaSyntaxBinder {
                name: "__octo_def_x_1".to_string(),
                origin: MetaBinderOrigin::DefinitionSite,
            }]
        );
        assert_eq!(manifest.expansions[1].position, MetaSplicePosition::Field);
        assert_eq!(manifest.expansions[1].syntax.kind, MetaSyntaxKind::Field);
        assert_eq!(
            manifest.expansions[1].syntax.provenance,
            MetaSyntaxProvenance::Expansion(2)
        );
        assert_eq!(
            manifest.expansions[1].syntax.binders,
            vec![
                MetaSyntaxBinder {
                    name: "__octo_def_x_3".to_string(),
                    origin: MetaBinderOrigin::DefinitionSite,
                },
                MetaSyntaxBinder {
                    name: "__octo_call_y_4".to_string(),
                    origin: MetaBinderOrigin::CallSite,
                },
            ]
        );
        assert_eq!(manifest.validate_against(&schema), Ok(()));
        let repeat =
            build_meta_expansion_manifest(Some("app"), &schema, &requests, MetaLimits::default())
                .expect("manifest repeats");
        assert_eq!(manifest, repeat);
        assert_eq!(manifest.digest_hex(), repeat.digest_hex());

        let hidden = vec![MetaSpliceRequest {
            position: MetaSplicePosition::Decl,
            expr: MetaExpr::If {
                cond: Box::new(MetaExpr::Decl {
                    name: "Hidden".to_string(),
                    kind: None,
                    field: MetaDeclField::Exists,
                }),
                then_branch: Box::new(MetaExpr::Syntax(Box::new(decl.clone()))),
                else_branch: Box::new(MetaExpr::Bool(false)),
            },
        }];
        let hidden_error =
            build_meta_expansion_manifest(None, &schema, &hidden, MetaLimits::default())
                .unwrap_err();
        assert!(matches!(hidden_error, MetaError::TypeMismatch { .. }));

        let mismatch = vec![MetaSpliceRequest {
            position: MetaSplicePosition::Field,
            expr: MetaExpr::Syntax(Box::new(decl.clone())),
        }];
        let mismatch_error =
            build_meta_expansion_manifest(None, &schema, &mismatch, MetaLimits::default())
                .unwrap_err();
        assert!(matches!(mismatch_error, MetaError::SpliceMismatch { .. }));
        assert!(mismatch_error.render().contains("splice at `field`"));
        assert!(mismatch_error.render().contains("splice field"));

        let budget = MetaLimits {
            steps: 1,
            ..MetaLimits::default()
        };
        let budget_error =
            build_meta_expansion_manifest(None, &schema, &requests, budget).unwrap_err();
        assert!(matches!(
            budget_error,
            MetaError::Limit {
                limit: MetaLimit::Steps,
                ..
            }
        ));
        assert!(budget_error.render().contains("splice decl"));

        let empty = build_meta_expansion_manifest(Some("app"), &schema, &[], MetaLimits::default())
            .expect("empty manifest builds");
        assert!(empty.expansions.is_empty());
        assert_eq!(empty.schema_digest, schema.digest_hex());
    }

    #[test]
    fn meta_manifest_build_cache_keys_requests_and_treats_stale_entries_as_misses() {
        let root = std::env::temp_dir().join(format!(
            "octo-d481-manifest-build-cache-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n"),
            Some("app"),
        );
        let other_schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n    y: Bool\n"),
            Some("app"),
        );
        let requests = vec![MetaSpliceRequest {
            position: MetaSplicePosition::Decl,
            expr: MetaExpr::Syntax(Box::new(MetaSyntax {
                kind: MetaSyntaxKind::Decl,
                provenance: MetaSyntaxProvenance::Expansion(0),
                binders: Vec::new(),
                spans: vec![Span::new(1, 1)],
            })),
        }];
        let limits = MetaLimits::default();
        let expected = build_meta_expansion_manifest(Some("app"), &schema, &requests, limits)
            .expect("manifest builds");
        let key = meta_manifest_build_key_digest(Some("app"), &schema, &requests, limits);
        let path = meta_manifest_build_cache_file(&root, &key);
        assert!(!path.exists());

        let first =
            build_cached_meta_expansion_manifest_in(&root, Some("app"), &schema, &requests, limits)
                .expect("cached build succeeds");
        assert_eq!(first, expected);
        assert!(path.exists());
        assert_eq!(
            load_cached_meta_expansion_manifest_build_from(
                &root,
                Some("app"),
                &schema,
                &requests,
                limits
            )
            .expect("lookup succeeds"),
            Some(expected.clone())
        );

        std::fs::write(&path, "garbage").expect("corrupt write");
        assert_eq!(
            load_cached_meta_expansion_manifest_build_from(
                &root,
                Some("app"),
                &schema,
                &requests,
                limits
            )
            .expect("corrupt lookup succeeds"),
            None
        );
        assert_eq!(
            build_cached_meta_expansion_manifest_in(&root, Some("app"), &schema, &requests, limits)
                .expect("corrupt entry re-builds"),
            expected
        );

        let other_requests = vec![MetaSpliceRequest {
            position: MetaSplicePosition::Field,
            expr: MetaExpr::Syntax(Box::new(MetaSyntax {
                kind: MetaSyntaxKind::Field,
                provenance: MetaSyntaxProvenance::CallSite,
                binders: Vec::new(),
                spans: Vec::new(),
            })),
        }];
        let other_key =
            meta_manifest_build_key_digest(Some("app"), &schema, &other_requests, limits);
        assert_ne!(key, other_key);
        let other_path = meta_manifest_build_cache_file(&root, &other_key);
        std::fs::copy(&path, &other_path).expect("stale build copied");
        assert_eq!(
            load_cached_meta_expansion_manifest_build_from(
                &root,
                Some("app"),
                &schema,
                &other_requests,
                limits
            )
            .expect("key-mismatched lookup succeeds"),
            None
        );
        let other_manifest = build_cached_meta_expansion_manifest_in(
            &root,
            Some("app"),
            &schema,
            &other_requests,
            limits,
        )
        .expect("key-mismatched entry re-builds");
        assert_eq!(
            other_manifest.expansions[0].position,
            MetaSplicePosition::Field
        );

        let other_schema_key =
            meta_manifest_build_key_digest(Some("app"), &other_schema, &requests, limits);
        assert_ne!(key, other_schema_key);
        std::fs::copy(
            &path,
            meta_manifest_build_cache_file(&root, &other_schema_key),
        )
        .expect("schema-stale build copied");
        assert_eq!(
            load_cached_meta_expansion_manifest_build_from(
                &root,
                Some("app"),
                &other_schema,
                &requests,
                limits
            )
            .expect("schema-stale lookup succeeds"),
            None
        );

        let tighter = MetaLimits {
            steps: 7,
            ..MetaLimits::default()
        };
        let tighter_key = meta_manifest_build_key_digest(Some("app"), &schema, &requests, tighter);
        assert_ne!(key, tighter_key);

        let mut bad_manifest = expected.clone();
        bad_manifest.expansions[0].position = MetaSplicePosition::Field;
        let error = store_cached_meta_expansion_manifest_build_in(
            &root,
            Some("app"),
            &schema,
            &requests,
            limits,
            &bad_manifest,
        )
        .expect_err("invalid manifest rejected");
        assert!(error.contains("invalid manifest: manifest expansion 0"));
        assert_eq!(
            load_cached_meta_expansion_manifest_build_from(
                &root,
                Some("app"),
                &schema,
                &requests,
                limits
            )
            .expect("valid entry remains"),
            Some(expected)
        );

        let budget = MetaLimits {
            steps: 1,
            ..MetaLimits::default()
        };
        let budget_key = meta_manifest_build_key_digest(Some("app"), &schema, &requests, budget);
        let budget_path = meta_manifest_build_cache_file(&root, &budget_key);
        let error =
            build_cached_meta_expansion_manifest_in(&root, Some("app"), &schema, &requests, budget)
                .expect_err("budget failure");
        assert!(matches!(
            error,
            MetaCachedManifestError::Evaluation(MetaError::Limit {
                limit: MetaLimit::Steps,
                ..
            })
        ));
        assert!(error.render().contains("exceeded steps"));
        assert!(!budget_path.exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn meta_manifest_canonical_decoding_round_trips_and_rejects_malformed() {
        let manifest = MetaExpansionManifest {
            module: Some("app".to_string()),
            schema_digest: "0123456789abcdef0123456789abcdef".to_string(),
            expansions: vec![
                MetaExpansion {
                    position: MetaSplicePosition::Decl,
                    syntax: MetaSyntax {
                        kind: MetaSyntaxKind::Decl,
                        provenance: MetaSyntaxProvenance::DefinitionSite,
                        binders: vec![MetaSyntaxBinder {
                            name: "__octo_def_x_1".to_string(),
                            origin: MetaBinderOrigin::DefinitionSite,
                        }],
                        spans: vec![Span::new(2, 3)],
                    },
                },
                MetaExpansion {
                    position: MetaSplicePosition::Field,
                    syntax: MetaSyntax {
                        kind: MetaSyntaxKind::Field,
                        provenance: MetaSyntaxProvenance::Expansion(4),
                        binders: Vec::new(),
                        spans: vec![Span::new(7, 1), Span::new(9, 2)],
                    },
                },
            ],
        };
        let encoded = manifest.canonical_record().encode();
        assert_eq!(
            MetaExpansionManifest::decode_canonical(&encoded).expect("manifest decodes"),
            manifest
        );
        let empty = MetaExpansionManifest {
            module: None,
            schema_digest: "0123456789abcdef0123456789abcdef".to_string(),
            expansions: Vec::new(),
        };
        let empty_encoded = empty.canonical_record().encode();
        assert_eq!(
            MetaExpansionManifest::decode_canonical(&empty_encoded).expect("empty decodes"),
            empty
        );

        let fields = manifest.canonical_record().fields.clone();
        let wrong_version = CanonicalRecord::new("octo-meta-v2", fields.clone()).encode();
        let error = MetaExpansionManifest::decode_canonical(&wrong_version)
            .expect_err("unsupported version rejected");
        assert!(
            error
                .render()
                .contains("unsupported manifest version `octo-meta-v2`")
        );

        let mut swapped = fields.clone();
        swapped.swap(0, 1);
        let swapped_text = CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, swapped).encode();
        let error = MetaExpansionManifest::decode_canonical(&swapped_text)
            .expect_err("field order rejected");
        assert!(
            error
                .render()
                .contains("expected field `module` at index 0")
        );

        let short =
            CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, fields[..2].to_vec()).encode();
        let error =
            MetaExpansionManifest::decode_canonical(&short).expect_err("short field list rejected");
        assert!(error.render().contains("expected 3 fields, found 2"));

        let mut bad_module = fields.clone();
        bad_module[0].1 = CanonicalValue::Int(1);
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_module).encode(),
        )
        .expect_err("non-text module rejected");
        assert!(error.render().contains("field `module` must be text"));

        let mut bad_expansions = fields.clone();
        bad_expansions[2].1 = CanonicalValue::Bool(true);
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_expansions).encode(),
        )
        .expect_err("non-list expansions rejected");
        assert!(error.render().contains("field `expansions` must be a list"));

        let mut bad_position_fields = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_position_fields[2].1 {
            if let CanonicalValue::Record(expansion_fields) = &mut items[0] {
                expansion_fields[0].1 = CanonicalValue::Text("bogus".to_string());
            }
        }
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_position_fields).encode(),
        )
        .expect_err("unknown position rejected");
        assert!(error.render().contains("unknown splice position `bogus`"));

        let mut bad_kind_fields = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_kind_fields[2].1 {
            if let CanonicalValue::Record(expansion_fields) = &mut items[0] {
                expansion_fields[1].1 = CanonicalValue::Text("bogus".to_string());
            }
        }
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_kind_fields).encode(),
        )
        .expect_err("unknown kind rejected");
        assert!(error.render().contains("unknown syntax kind `bogus`"));

        let mut bad_provenance_fields = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_provenance_fields[2].1 {
            if let CanonicalValue::Record(expansion_fields) = &mut items[0] {
                expansion_fields[3].1 = CanonicalValue::Int(5);
            }
        }
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_provenance_fields).encode(),
        )
        .expect_err("non-expansion provenance with id rejected");
        assert!(
            error
                .render()
                .contains("non-expansion provenance must use expansion_id -1")
        );

        let mut bad_expansion_id_fields = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_expansion_id_fields[2].1 {
            if let CanonicalValue::Record(expansion_fields) = &mut items[1] {
                expansion_fields[3].1 = CanonicalValue::Int(-2);
            }
        }
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_expansion_id_fields)
                .encode(),
        )
        .expect_err("negative expansion id rejected");
        assert!(
            error
                .render()
                .contains("expansion provenance requires a non-negative expansion_id")
        );

        let mut bad_origin_fields = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_origin_fields[2].1 {
            if let CanonicalValue::Record(expansion_fields) = &mut items[0] {
                if let CanonicalValue::List(binders) = &mut expansion_fields[4].1 {
                    if let CanonicalValue::Record(binder_fields) = &mut binders[0] {
                        binder_fields[1].1 = CanonicalValue::Text("elsewhere".to_string());
                    }
                }
            }
        }
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_origin_fields).encode(),
        )
        .expect_err("unknown binder origin rejected");
        assert!(error.render().contains("unknown binder origin `elsewhere`"));

        let mut bad_span_fields = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_span_fields[2].1 {
            if let CanonicalValue::Record(expansion_fields) = &mut items[0] {
                if let CanonicalValue::List(spans) = &mut expansion_fields[5].1 {
                    if let CanonicalValue::Record(span_fields) = &mut spans[0] {
                        span_fields[1].1 = CanonicalValue::Int(-3);
                    }
                }
            }
        }
        let error = MetaExpansionManifest::decode_canonical(
            &CanonicalRecord::new(META_EXPANSION_MANIFEST_VERSION, bad_span_fields).encode(),
        )
        .expect_err("out-of-range span rejected");
        assert!(error.render().contains("span field `line` is out of range"));

        let truncated = &encoded[..encoded.len() - 2];
        let error = MetaExpansionManifest::decode_canonical(truncated)
            .expect_err("truncated manifest rejected");
        assert!(error.render().contains("canonical decode error"));
    }

    #[test]
    fn meta_manifest_cache_stores_loads_and_rejects_stale_or_corrupt_entries() {
        let root =
            std::env::temp_dir().join(format!("octo-d473-meta-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n"),
            Some("app"),
        );
        let other_schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n    y: Bool\n"),
            Some("app"),
        );
        let manifest = MetaExpansionManifest {
            module: Some("app".to_string()),
            schema_digest: schema.digest_hex(),
            expansions: vec![MetaExpansion {
                position: MetaSplicePosition::Decl,
                syntax: MetaSyntax {
                    kind: MetaSyntaxKind::Decl,
                    provenance: MetaSyntaxProvenance::Expansion(0),
                    binders: vec![MetaSyntaxBinder {
                        name: "__octo_def_x_1".to_string(),
                        origin: MetaBinderOrigin::DefinitionSite,
                    }],
                    spans: vec![Span::new(1, 1)],
                },
            }],
        };
        let digest = manifest.digest_hex();
        let path =
            store_meta_expansion_manifest_in(&root, &manifest, &schema).expect("manifest stores");
        assert!(path.ends_with(format!("{digest}.octo-meta")));
        assert_eq!(
            std::fs::read_to_string(&path).expect("cache file reads"),
            manifest.canonical_record().encode()
        );
        assert_eq!(
            load_meta_expansion_manifest_from(&root, &schema, &digest).expect("lookup succeeds"),
            Some(manifest.clone())
        );
        assert_eq!(
            load_meta_expansion_manifest_from(&root, &other_schema, &digest)
                .expect("stale lookup succeeds"),
            None
        );
        assert_eq!(
            load_meta_expansion_manifest_from(&root, &schema, "00000000000000000000000000000000")
                .expect("missing lookup succeeds"),
            None
        );
        let error = load_meta_expansion_manifest_from(&root, &schema, "not-a-digest")
            .expect_err("invalid digest rejected");
        assert!(error.contains("invalid manifest cache digest"));

        std::fs::write(&path, "garbage").expect("corrupt write");
        assert_eq!(
            load_meta_expansion_manifest_from(&root, &schema, &digest)
                .expect("corrupt lookup succeeds"),
            None
        );

        let other_digest = "11111111111111111111111111111111";
        let wrong_path = manifest_cache_file(&root, other_digest);
        std::fs::write(&wrong_path, manifest.canonical_record().encode())
            .expect("mismatched digest write");
        assert_eq!(
            load_meta_expansion_manifest_from(&root, &schema, other_digest)
                .expect("digest-mismatched lookup succeeds"),
            None
        );

        let mut bad_manifest = manifest.clone();
        bad_manifest.expansions[0].position = MetaSplicePosition::Field;
        let bad_digest = bad_manifest.digest_hex();
        let error = store_meta_expansion_manifest_in(&root, &bad_manifest, &schema)
            .expect_err("invalid manifest rejected");
        assert!(error.contains("invalid manifest: manifest expansion 0"));
        assert!(!manifest_cache_file(&root, &bad_digest).exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn meta_value_cache_stores_loads_and_rejects_corrupt_or_mismatched_entries() {
        let root =
            std::env::temp_dir().join(format!("octo-d477-meta-value-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let value = MetaValue::Record(vec![
            ("name".to_string(), MetaValue::Str("point".to_string())),
            ("count".to_string(), MetaValue::Int(-3)),
            (
                "items".to_string(),
                MetaValue::List(vec![
                    MetaValue::Bool(true),
                    MetaValue::Tuple(vec![MetaValue::Int(4)]),
                ]),
            ),
        ]);
        let digest = value.digest_hex();
        let path = store_meta_value_in(&root, &value).expect("value stores");
        assert!(path.ends_with(format!("{digest}.octo-value")));
        assert_eq!(
            std::fs::read_to_string(&path).expect("cache file reads"),
            value.encode_canonical()
        );
        assert_eq!(
            load_meta_value_from(&root, &digest).expect("lookup succeeds"),
            Some(value.clone())
        );
        assert_eq!(
            load_meta_value_from(&root, "00000000000000000000000000000000")
                .expect("missing lookup succeeds"),
            None
        );
        let error =
            load_meta_value_from(&root, "not-a-digest").expect_err("invalid digest rejected");
        assert!(error.contains("invalid meta value cache digest"));

        std::fs::write(&path, "garbage").expect("corrupt write");
        assert_eq!(
            load_meta_value_from(&root, &digest).expect("corrupt lookup succeeds"),
            None
        );

        let other_digest = "11111111111111111111111111111111";
        let wrong_path = meta_value_cache_file(&root, other_digest);
        std::fs::write(&wrong_path, value.encode_canonical()).expect("mismatched digest write");
        assert_eq!(
            load_meta_value_from(&root, other_digest).expect("digest-mismatched lookup succeeds"),
            None
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn meta_expressions_encode_and_decode_canonically() {
        let syntax = MetaSyntax {
            kind: MetaSyntaxKind::Field,
            provenance: MetaSyntaxProvenance::Expansion(2),
            binders: vec![MetaSyntaxBinder {
                name: "__octo_def_x_3".to_string(),
                origin: MetaBinderOrigin::DefinitionSite,
            }],
            spans: vec![Span::new(4, 5)],
        };
        let expressions = vec![
            MetaExpr::Int(-7),
            MetaExpr::Bool(true),
            MetaExpr::Str("name".to_string()),
            MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Bool(false)]),
            MetaExpr::Tuple(vec![MetaExpr::Str("t".to_string())]),
            MetaExpr::Record(vec![("k".to_string(), MetaExpr::Bool(false))]),
            MetaExpr::Unary {
                op: MetaUnaryOp::Not,
                expr: Box::new(MetaExpr::Bool(true)),
            },
            MetaExpr::Binary {
                op: MetaBinaryOp::Add,
                lhs: Box::new(MetaExpr::Int(1)),
                rhs: Box::new(MetaExpr::Int(2)),
            },
            MetaExpr::If {
                cond: Box::new(MetaExpr::Bool(true)),
                then_branch: Box::new(MetaExpr::Int(1)),
                else_branch: Box::new(MetaExpr::Int(2)),
            },
            MetaExpr::ListIndex {
                base: Box::new(MetaExpr::List(vec![MetaExpr::Int(1)])),
                index: Box::new(MetaExpr::Int(0)),
            },
            MetaExpr::TupleIndex {
                base: Box::new(MetaExpr::Tuple(vec![MetaExpr::Bool(true)])),
                index: 0,
            },
            MetaExpr::RecordField {
                base: Box::new(MetaExpr::Record(vec![("x".to_string(), MetaExpr::Int(3))])),
                field: "x".to_string(),
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::AttributeNames,
            },
            MetaExpr::Decl {
                name: "hidden".to_string(),
                kind: None,
                field: MetaDeclField::Exists,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::FieldNames,
            },
            MetaExpr::Decl {
                name: "Shape".to_string(),
                kind: Some(DeclKind::Enum),
                field: MetaDeclField::VariantNames,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodNames,
            },
            MetaExpr::Decl {
                name: "identity".to_string(),
                kind: Some(DeclKind::Function),
                field: MetaDeclField::TypeParams,
            },
            MetaExpr::Decl {
                name: "identity".to_string(),
                kind: Some(DeclKind::Function),
                field: MetaDeclField::ParamNames,
            },
            MetaExpr::Decl {
                name: "helper".to_string(),
                kind: Some(DeclKind::Function),
                field: MetaDeclField::Ret,
            },
            MetaExpr::Decl {
                name: "LIMIT".to_string(),
                kind: Some(DeclKind::Const),
                field: MetaDeclField::Ty,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::FieldTypes,
            },
            MetaExpr::Decl {
                name: "identity".to_string(),
                kind: Some(DeclKind::Function),
                field: MetaDeclField::ParamTypes,
            },
            MetaExpr::Decl {
                name: "Named for Point".to_string(),
                kind: Some(DeclKind::Impl),
                field: MetaDeclField::ImplTrait,
            },
            MetaExpr::Decl {
                name: "Named for Point".to_string(),
                kind: Some(DeclKind::Impl),
                field: MetaDeclField::ImplTarget,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::AttributeArgs,
            },
            MetaExpr::Decl {
                name: "Shape".to_string(),
                kind: Some(DeclKind::Enum),
                field: MetaDeclField::VariantFieldTypes,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodTypeParams,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodParamNames,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodParamTypes,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodRets,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::Line,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::Col,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::Source,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::FieldAttributeNames,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::FieldAttributeArgs,
            },
            MetaExpr::Decl {
                name: "Shape".to_string(),
                kind: Some(DeclKind::Enum),
                field: MetaDeclField::VariantAttributeNames,
            },
            MetaExpr::Decl {
                name: "Shape".to_string(),
                kind: Some(DeclKind::Enum),
                field: MetaDeclField::VariantAttributeArgs,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodAttributeNames,
            },
            MetaExpr::Decl {
                name: "Named for Point".to_string(),
                kind: Some(DeclKind::Impl),
                field: MetaDeclField::MethodAttributeArgs,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::FieldLines,
            },
            MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::FieldCols,
            },
            MetaExpr::Decl {
                name: "Shape".to_string(),
                kind: Some(DeclKind::Enum),
                field: MetaDeclField::VariantLines,
            },
            MetaExpr::Decl {
                name: "Shape".to_string(),
                kind: Some(DeclKind::Enum),
                field: MetaDeclField::VariantCols,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodLines,
            },
            MetaExpr::Decl {
                name: "Named".to_string(),
                kind: Some(DeclKind::Trait),
                field: MetaDeclField::MethodCols,
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Len,
                args: vec![MetaExpr::List(Vec::new())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Count,
                args: vec![
                    MetaExpr::Str("banana".to_string()),
                    MetaExpr::Str("an".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::StartsWith,
                args: vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str("har".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::EndsWith,
                args: vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str("ness".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IndexOf,
                args: vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str("ness".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::LastIndexOf,
                args: vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str("ss".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Replace,
                args: vec![
                    MetaExpr::Str("harness".to_string()),
                    MetaExpr::Str("ness".to_string()),
                    MetaExpr::Str("x".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Replace,
                args: vec![
                    MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)]),
                    MetaExpr::Int(1),
                    MetaExpr::Int(9),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Split,
                args: vec![
                    MetaExpr::Str("a,b".to_string()),
                    MetaExpr::Str(",".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Join,
                args: vec![
                    MetaExpr::List(vec![
                        MetaExpr::Str("a".to_string()),
                        MetaExpr::Str("b".to_string()),
                    ]),
                    MetaExpr::Str(",".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Trim,
                args: vec![MetaExpr::Str(" a ".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::TrimStart,
                args: vec![MetaExpr::Str(" a ".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::TrimEnd,
                args: vec![MetaExpr::Str(" a ".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::ToLower,
                args: vec![MetaExpr::Str("A".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::ToUpper,
                args: vec![MetaExpr::Str("a".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Repeat,
                args: vec![MetaExpr::Str("ab".to_string()), MetaExpr::Int(2)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsEmpty,
                args: vec![MetaExpr::List(Vec::new())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Chars,
                args: vec![MetaExpr::Str("ab".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::ParseInt,
                args: vec![MetaExpr::Str("-42".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::ParseBool,
                args: vec![MetaExpr::Str("true".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Range,
                args: vec![MetaExpr::Int(0), MetaExpr::Int(3)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Reverse,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Slice,
                args: vec![
                    MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)]),
                    MetaExpr::Int(0),
                    MetaExpr::Int(1),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Concat,
                args: vec![
                    MetaExpr::List(vec![MetaExpr::Int(1)]),
                    MetaExpr::List(vec![MetaExpr::Int(2)]),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Sort,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(2), MetaExpr::Int(1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::SortDesc,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(2), MetaExpr::Int(1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Sum,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Product,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(2), MetaExpr::Int(3)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Dedup,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Keys,
                args: vec![MetaExpr::Record(vec![("a".to_string(), MetaExpr::Int(1))])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Values,
                args: vec![MetaExpr::Record(vec![("a".to_string(), MetaExpr::Int(1))])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Flatten,
                args: vec![MetaExpr::List(vec![MetaExpr::List(vec![MetaExpr::Int(1)])])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Zip,
                args: vec![
                    MetaExpr::List(vec![MetaExpr::Int(1)]),
                    MetaExpr::List(vec![MetaExpr::Int(2)]),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Clamp,
                args: vec![MetaExpr::Int(5), MetaExpr::Int(0), MetaExpr::Int(3)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Sign,
                args: vec![MetaExpr::Int(-3)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Minimum,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(3), MetaExpr::Int(-1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Maximum,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(3), MetaExpr::Int(-1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::MinimumIndex,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(3), MetaExpr::Int(-1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::MaximumIndex,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(3), MetaExpr::Int(-1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::SplitWhitespace,
                args: vec![MetaExpr::Str("a b".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsDigit,
                args: vec![MetaExpr::Str("123".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsAlpha,
                args: vec![MetaExpr::Str("abc".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsSpace,
                args: vec![MetaExpr::Str(" \t".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsAlnum,
                args: vec![MetaExpr::Str("a1".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsLower,
                args: vec![MetaExpr::Str("abc".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsUpper,
                args: vec![MetaExpr::Str("ABC".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsAscii,
                args: vec![MetaExpr::Str("abc123".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Gcd,
                args: vec![MetaExpr::Int(12), MetaExpr::Int(18)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Lcm,
                args: vec![MetaExpr::Int(4), MetaExpr::Int(6)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Chunks,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)]), MetaExpr::Int(1)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Windows,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)]), MetaExpr::Int(1)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::FindAll,
                args: vec![
                    MetaExpr::Str("aba".to_string()),
                    MetaExpr::Str("a".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::PadStart,
                args: vec![
                    MetaExpr::Str("7".to_string()),
                    MetaExpr::Int(3),
                    MetaExpr::Str("0".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::PadEnd,
                args: vec![
                    MetaExpr::Str("7".to_string()),
                    MetaExpr::Int(3),
                    MetaExpr::Str("0".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Bytes,
                args: vec![MetaExpr::Str("AB".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::FromBytes,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(65), MetaExpr::Int(66)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Compare,
                args: vec![MetaExpr::Int(1), MetaExpr::Int(2)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Between,
                args: vec![MetaExpr::Int(1), MetaExpr::Int(0), MetaExpr::Int(2)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::SplitAt,
                args: vec![MetaExpr::Str("ab".to_string()), MetaExpr::Int(1)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Lines,
                args: vec![MetaExpr::Str("a\nb".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::At,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)]), MetaExpr::Int(0)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::RemoveAt,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)]), MetaExpr::Int(0)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsSorted,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::IsSortedDesc,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(2), MetaExpr::Int(1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::RotateLeft,
                args: vec![
                    MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)]),
                    MetaExpr::Int(1),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::RotateRight,
                args: vec![
                    MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)]),
                    MetaExpr::Int(1),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::StripPrefix,
                args: vec![
                    MetaExpr::Str("abc".to_string()),
                    MetaExpr::Str("a".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::StripSuffix,
                args: vec![
                    MetaExpr::Str("abc".to_string()),
                    MetaExpr::Str("c".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Enumerate,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Transpose,
                args: vec![MetaExpr::List(vec![MetaExpr::List(vec![
                    MetaExpr::Int(1),
                    MetaExpr::Int(2),
                ])])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Intersperse,
                args: vec![
                    MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)]),
                    MetaExpr::Int(0),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Ord,
                args: vec![MetaExpr::Str("A".to_string())],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Chr,
                args: vec![MetaExpr::Int(65)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::First,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Last,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)])],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Take,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)]), MetaExpr::Int(1)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::Drop,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1)]), MetaExpr::Int(1)],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::HasKey,
                args: vec![
                    MetaExpr::Record(vec![("a".to_string(), MetaExpr::Int(1))]),
                    MetaExpr::Str("a".to_string()),
                ],
            },
            MetaExpr::Builtin {
                builtin: MetaBuiltin::GetOr,
                args: vec![
                    MetaExpr::Record(vec![("a".to_string(), MetaExpr::Int(1))]),
                    MetaExpr::Str("b".to_string()),
                    MetaExpr::Int(0),
                ],
            },
            MetaExpr::Syntax(Box::new(syntax.clone())),
            MetaExpr::Splice {
                position: MetaSplicePosition::Field,
                value: Box::new(MetaExpr::Syntax(Box::new(syntax.clone()))),
            },
            MetaExpr::Hygiene {
                value: Box::new(MetaExpr::Syntax(Box::new(syntax))),
            },
        ];
        for expr in expressions {
            let encoded = expr.encode_canonical();
            assert_eq!(
                MetaExpr::decode_canonical(&encoded).expect("expression decodes"),
                expr
            );
            assert_eq!(expr.encode_canonical(), encoded);
            assert_eq!(expr.digest_hex().len(), 32);
        }

        let expr = MetaExpr::Splice {
            position: MetaSplicePosition::Decl,
            value: Box::new(MetaExpr::Syntax(Box::new(MetaSyntax {
                kind: MetaSyntaxKind::Decl,
                provenance: MetaSyntaxProvenance::DefinitionSite,
                binders: Vec::new(),
                spans: Vec::new(),
            }))),
        };
        let encoded = expr.encode_canonical();
        let record = expr.canonical_record();
        let fields = record.fields.clone();
        let wrong_version = CanonicalRecord::new("octo-meta-expr-v2", fields.clone()).encode();
        let error =
            MetaExpr::decode_canonical(&wrong_version).expect_err("unsupported version rejected");
        assert!(
            error
                .render()
                .contains("unsupported meta expression version `octo-meta-expr-v2`")
        );

        let CanonicalValue::Record(inner) = &fields[0].1 else {
            panic!("expression must encode as a record");
        };
        let mut swapped = inner.clone();
        swapped.swap(0, 1);
        let swapped_text = CanonicalRecord::new(
            META_EXPR_VERSION,
            [("expr", CanonicalValue::Record(swapped))],
        )
        .encode();
        let error =
            MetaExpr::decode_canonical(&swapped_text).expect_err("swapped field order rejected");
        assert!(
            error
                .render()
                .contains("expression record must start with a `kind` text field")
        );

        let mut unknown = inner.clone();
        unknown[0].1 = CanonicalValue::Text("bogus".to_string());
        let unknown_text = CanonicalRecord::new(
            META_EXPR_VERSION,
            [("expr", CanonicalValue::Record(unknown))],
        )
        .encode();
        let error = MetaExpr::decode_canonical(&unknown_text)
            .expect_err("unknown expression kind rejected");
        assert!(error.render().contains("unknown expression kind `bogus`"));

        let mut bad_position = inner.clone();
        bad_position[1].1 = CanonicalValue::Text("bogus".to_string());
        let bad_position_text = CanonicalRecord::new(
            META_EXPR_VERSION,
            [("expr", CanonicalValue::Record(bad_position))],
        )
        .encode();
        let error = MetaExpr::decode_canonical(&bad_position_text)
            .expect_err("unknown splice position rejected");
        assert!(error.render().contains("unknown splice position `bogus`"));

        let decl = MetaExpr::Decl {
            name: "Point".to_string(),
            kind: Some(DeclKind::Struct),
            field: MetaDeclField::Exists,
        };
        let decl_fields = decl.canonical_record().fields.clone();
        let CanonicalValue::Record(decl_inner) = &decl_fields[0].1 else {
            panic!("declaration expression must encode as a record");
        };
        let mut bad_decl = decl_inner.clone();
        bad_decl[2].1 = CanonicalValue::Text("bogus".to_string());
        let bad_decl_text = CanonicalRecord::new(
            META_EXPR_VERSION,
            [("expr", CanonicalValue::Record(bad_decl))],
        )
        .encode();
        let error = MetaExpr::decode_canonical(&bad_decl_text)
            .expect_err("unknown declaration kind rejected");
        assert!(error.render().contains("unknown declaration kind `bogus`"));

        let syntax_expr = MetaExpr::Syntax(Box::new(MetaSyntax {
            kind: MetaSyntaxKind::Type,
            provenance: MetaSyntaxProvenance::CallSite,
            binders: Vec::new(),
            spans: Vec::new(),
        }));
        let syntax_fields = syntax_expr.canonical_record().fields.clone();
        let CanonicalValue::Record(syntax_inner) = &syntax_fields[0].1 else {
            panic!("syntax expression must encode as a record");
        };
        let mut bad_syntax = syntax_inner.clone();
        bad_syntax[1].1 = CanonicalValue::Int(1);
        let bad_syntax_text = CanonicalRecord::new(
            META_EXPR_VERSION,
            [("expr", CanonicalValue::Record(bad_syntax))],
        )
        .encode();
        let error =
            MetaExpr::decode_canonical(&bad_syntax_text).expect_err("non-record syntax rejected");
        assert!(error.render().contains("canonical value must be a record"));

        let truncated = &encoded[..encoded.len() - 2];
        let error =
            MetaExpr::decode_canonical(truncated).expect_err("truncated expression rejected");
        assert!(error.render().contains("canonical decode error"));
    }

    #[test]
    fn meta_evaluation_cache_round_trips_and_treats_stale_entries_as_misses() {
        let root =
            std::env::temp_dir().join(format!("octo-d480-meta-eval-cache-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n"),
            Some("app"),
        );
        let other_schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n    y: Bool\n"),
            Some("app"),
        );
        let context = MetaContext {
            schema: Some(&schema),
            capabilities: MetaCapabilities::default(),
        };
        let expr = MetaExpr::If {
            cond: Box::new(MetaExpr::Decl {
                name: "Point".to_string(),
                kind: Some(DeclKind::Struct),
                field: MetaDeclField::Exists,
            }),
            then_branch: Box::new(MetaExpr::Str("yes".to_string())),
            else_branch: Box::new(MetaExpr::Str("no".to_string())),
        };
        let limits = MetaLimits::default();
        let key = meta_eval_key_digest(&expr, &context, limits);
        let path = meta_eval_cache_file(&root, &key);
        assert!(!path.exists());

        let first = evaluate_cached_meta_with_context_in(&root, &expr, &context, limits)
            .expect("cached evaluation succeeds");
        assert_eq!(first, MetaValue::Str("yes".to_string()));
        assert!(path.exists());
        assert!(path.ends_with(format!("{key}.octo-eval")));
        let stored = std::fs::read_to_string(&path).expect("cache entry reads");
        assert!(stored.contains("octo-meta-eval-v1"));
        assert_eq!(
            load_meta_evaluation_from(&root, &expr, &context, limits)
                .expect("cached lookup succeeds"),
            Some(first.clone())
        );

        std::fs::write(&path, "garbage").expect("corrupt write");
        assert_eq!(
            load_meta_evaluation_from(&root, &expr, &context, limits)
                .expect("corrupt lookup succeeds"),
            None
        );
        assert_eq!(
            evaluate_cached_meta_with_context_in(&root, &expr, &context, limits)
                .expect("corrupt entry re-evaluates"),
            first
        );

        let other_context = MetaContext {
            schema: Some(&other_schema),
            capabilities: MetaCapabilities::default(),
        };
        let other_key = meta_eval_key_digest(&expr, &other_context, limits);
        assert_ne!(key, other_key);
        let other_path = meta_eval_cache_file(&root, &other_key);
        std::fs::copy(&path, &other_path).expect("stale entry copied");
        assert_eq!(
            load_meta_evaluation_from(&root, &expr, &other_context, limits)
                .expect("stale lookup succeeds"),
            None
        );
        assert_eq!(
            evaluate_cached_meta_with_context_in(&root, &expr, &other_context, limits)
                .expect("stale entry re-evaluates"),
            first
        );

        let tighter = MetaLimits {
            steps: 100,
            ..MetaLimits::default()
        };
        assert_eq!(
            load_meta_evaluation_from(&root, &expr, &context, tighter)
                .expect("limit-mismatched lookup succeeds"),
            None
        );
        let wrong_version =
            stored.replacen("v:17:octo-meta-eval-v1;", "v:17:octo-meta-eval-v2;", 1);
        assert_ne!(wrong_version, stored);
        std::fs::write(&path, wrong_version).expect("wrong version write");
        assert_eq!(
            load_meta_evaluation_from(&root, &expr, &context, limits)
                .expect("wrong-version lookup succeeds"),
            None
        );
        assert_eq!(
            evaluate_cached_meta_with_context_in(&root, &expr, &context, limits)
                .expect("wrong-version entry re-evaluates"),
            first
        );

        let bad_expr = MetaExpr::Binary {
            op: MetaBinaryOp::Div,
            lhs: Box::new(MetaExpr::Int(1)),
            rhs: Box::new(MetaExpr::Int(0)),
        };
        let error = evaluate_cached_meta_with_context_in(&root, &bad_expr, &context, limits)
            .expect_err("division by zero fails");
        assert!(matches!(
            error,
            MetaCachedEvalError::Evaluation(MetaError::DivisionByZero { .. })
        ));
        assert!(error.render().contains("division by zero"));
        let bad_key = meta_eval_key_digest(&bad_expr, &context, limits);
        assert!(!meta_eval_cache_file(&root, &bad_key).exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reflection_schema_cache_stores_loads_and_rejects_corrupt_or_mismatched_entries() {
        let root = std::env::temp_dir().join(format!(
            "octo-d483-reflection-schema-cache-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let schema = reflect_program(
            &parse("module app\npub struct Point:\n    x: Int\n    y: Bool\n"),
            Some("app"),
        );
        let digest = schema.digest_hex();
        let path = store_reflection_schema_in(&root, &schema).expect("schema stores");
        assert!(path.ends_with(format!("{digest}.octo-reflect")));
        assert_eq!(
            std::fs::read_to_string(&path).expect("cache file reads"),
            schema.encode_canonical()
        );
        assert_eq!(
            load_reflection_schema_from(&root, &digest).expect("lookup succeeds"),
            Some(schema.clone())
        );
        assert_eq!(
            load_reflection_schema_from(&root, "00000000000000000000000000000000")
                .expect("missing lookup succeeds"),
            None
        );
        let error = load_reflection_schema_from(&root, "not-a-digest")
            .expect_err("invalid digest rejected");
        assert!(error.contains("invalid reflection schema cache digest"));

        std::fs::write(&path, "garbage").expect("corrupt write");
        assert_eq!(
            load_reflection_schema_from(&root, &digest).expect("corrupt lookup succeeds"),
            None
        );

        let other_digest = "11111111111111111111111111111111";
        let wrong_path = reflection_schema_cache_file(&root, other_digest);
        std::fs::write(&wrong_path, schema.encode_canonical()).expect("mismatched digest write");
        assert_eq!(
            load_reflection_schema_from(&root, other_digest)
                .expect("digest-mismatched lookup succeeds"),
            None
        );

        let mut bad_schema = schema.clone();
        bad_schema.module = Some(String::new());
        let error = store_reflection_schema_in(&root, &bad_schema)
            .expect_err("non-canonical optional rejected");
        assert!(error.contains("invalid reflection schema"));
        assert!(!reflection_schema_cache_file(&root, &bad_schema.digest_hex()).exists());

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn reflection_schema_encodes_and_decodes_canonically() {
        let schema = reflect_program(
            &parse(
                "module app\n\n@doc(\"point\")\npub struct Point[T]:\n    @range(0, 10)\n    pub x: Int\n    y: Bool\n\n@flags\npub enum Shape:\n    @unit\n    Dot\n    Line(Int, Int)\n\n@marker\npub trait Named:\n    def name(self: ref Self) -> Int:\n\nimpl Named for Point:\n    def Point.name(self: ref Point) -> Int:\n        return self.x\n\n@pure\nconst LIMIT: Int = 3\n\n@entry\npub def helper[T: Eq](value: T, count: Int) -> T:\n    return value\n\n@smoke\ntest \"main\":\n    assert LIMIT > 0\n",
            ),
            Some("app"),
        );
        let encoded = schema.encode_canonical();
        assert_eq!(
            ReflectionSchema::decode_canonical(&encoded).expect("schema decodes"),
            schema
        );
        assert_eq!(schema.encode_canonical(), encoded);
        assert_eq!(schema.digest_hex().len(), 32);

        let empty = reflect_program(&parse("module app\n"), None);
        let empty_encoded = empty.encode_canonical();
        assert_eq!(
            ReflectionSchema::decode_canonical(&empty_encoded).expect("empty schema decodes"),
            empty
        );

        let fields = schema.canonical_record().fields.clone();
        let wrong_version = CanonicalRecord::new("octo-reflect-v2", fields.clone()).encode();
        let error = ReflectionSchema::decode_canonical(&wrong_version)
            .expect_err("unsupported version rejected");
        assert!(
            error
                .render()
                .contains("unsupported reflection schema version `octo-reflect-v2`")
        );

        let mut swapped = fields.clone();
        swapped.swap(0, 1);
        let swapped_text = CanonicalRecord::new(REFLECTION_SCHEMA_VERSION, swapped).encode();
        let error =
            ReflectionSchema::decode_canonical(&swapped_text).expect_err("swapped fields rejected");
        assert!(
            error
                .render()
                .contains("expected field `module` at index 0")
        );

        let mut bad_kind = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_kind[1].1 {
            if let CanonicalValue::Record(decl) = &mut items[0] {
                decl[0].1 = CanonicalValue::Text("bogus".to_string());
            }
        }
        let error = ReflectionSchema::decode_canonical(
            &CanonicalRecord::new(REFLECTION_SCHEMA_VERSION, bad_kind).encode(),
        )
        .expect_err("unknown declaration kind rejected");
        assert!(error.render().contains("unknown declaration kind `bogus`"));

        let mut bad_visible = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_visible[1].1 {
            if let CanonicalValue::Record(decl) = &mut items[0] {
                decl[2].1 = CanonicalValue::Int(1);
            }
        }
        let error = ReflectionSchema::decode_canonical(
            &CanonicalRecord::new(REFLECTION_SCHEMA_VERSION, bad_visible).encode(),
        )
        .expect_err("non-bool visibility rejected");
        assert!(error.render().contains("field `visible` must be a bool"));

        let mut bad_span = fields.clone();
        if let CanonicalValue::List(items) = &mut bad_span[1].1 {
            if let CanonicalValue::Record(decl) = &mut items[0] {
                if let CanonicalValue::Record(span) = &mut decl[13].1 {
                    span[2].1 = CanonicalValue::Int(-1);
                }
            }
        }
        let error = ReflectionSchema::decode_canonical(
            &CanonicalRecord::new(REFLECTION_SCHEMA_VERSION, bad_span).encode(),
        )
        .expect_err("negative span rejected");
        assert!(error.render().contains("span field `col` is out of range"));

        let truncated = &encoded[..encoded.len() - 2];
        let error =
            ReflectionSchema::decode_canonical(truncated).expect_err("truncated schema rejected");
        assert!(error.render().contains("canonical decode error"));
    }

    #[test]
    fn meta_values_encode_and_decode_canonically() {
        let syntax = MetaSyntax {
            kind: MetaSyntaxKind::Variant,
            provenance: MetaSyntaxProvenance::Expansion(7),
            binders: vec![
                MetaSyntaxBinder {
                    name: "__octo_def_x_8".to_string(),
                    origin: MetaBinderOrigin::DefinitionSite,
                },
                MetaSyntaxBinder {
                    name: "y".to_string(),
                    origin: MetaBinderOrigin::CallSite,
                },
            ],
            spans: vec![Span::new(1, 2), Span::new(3, 4)],
        };
        let values = vec![
            MetaValue::Int(-42),
            MetaValue::Bool(true),
            MetaValue::Bool(false),
            MetaValue::Str("caf\u{e9}:;".to_string()),
            MetaValue::Str(String::new()),
            MetaValue::List(Vec::new()),
            MetaValue::Tuple(vec![
                MetaValue::Int(1),
                MetaValue::Tuple(vec![MetaValue::Bool(false)]),
            ]),
            MetaValue::Record(vec![
                ("b".to_string(), MetaValue::List(vec![MetaValue::Int(2)])),
                ("a".to_string(), MetaValue::Syntax(Box::new(syntax))),
            ]),
        ];
        for value in values {
            let text = value.encode_canonical();
            assert!(text.starts_with("v:18:octo-meta-value-v1;"));
            let decoded = MetaValue::decode_canonical(&text).expect("meta value decodes");
            assert_eq!(decoded, value);
            assert_eq!(decoded.encode_canonical(), text);
            assert_eq!(decoded.cell_count(), value.cell_count());
            assert_eq!(decoded.node_count(), value.node_count());
        }
    }

    #[test]
    fn rejects_malformed_canonical_meta_values() {
        let base = MetaValue::Str("ok".to_string()).encode_canonical();
        let field_list = |kind: &str, field: &str, value: CanonicalValue| {
            CanonicalRecord::new(
                META_VALUE_VERSION,
                [(
                    "value",
                    CanonicalValue::record([
                        ("kind", CanonicalValue::Text(kind.to_string())),
                        (field, value),
                    ]),
                )],
            )
            .encode()
        };
        let cases = vec![
            (
                CanonicalRecord::new("octo-meta-value-v0", [("value", CanonicalValue::Int(1))])
                    .encode(),
                "unsupported meta value version `octo-meta-value-v0`",
            ),
            (
                CanonicalRecord::new(META_VALUE_VERSION, [("other", CanonicalValue::Int(1))])
                    .encode(),
                "expected field `value`",
            ),
            (CanonicalValue::Int(1).encode(), "canonical decode error"),
            (
                CanonicalRecord::new(
                    META_VALUE_VERSION,
                    [(
                        "value",
                        CanonicalValue::record([(
                            "kind",
                            CanonicalValue::Text("nope".to_string()),
                        )]),
                    )],
                )
                .encode(),
                "unknown value kind `nope`",
            ),
            (
                field_list("int", "value", CanonicalValue::Bool(true)),
                "field `value` must be an integer",
            ),
            (
                field_list("str", "value", CanonicalValue::Int(1)),
                "field `value` must be text",
            ),
            (
                field_list("str", "values", CanonicalValue::List(Vec::new())),
                "expected field `value` at index 1, found `values`",
            ),
            (
                field_list("bool", "value", CanonicalValue::Int(1)),
                "field `value` must be a bool",
            ),
            (
                CanonicalRecord::new(
                    META_VALUE_VERSION,
                    [(
                        "value",
                        CanonicalValue::record([
                            ("kind", CanonicalValue::Text("syntax".to_string())),
                            ("syntax_kind", CanonicalValue::Text("bogus".to_string())),
                            (
                                "provenance",
                                CanonicalValue::Text("definition_site".to_string()),
                            ),
                            ("expansion_id", CanonicalValue::Int(-1)),
                            ("binders", CanonicalValue::List(Vec::new())),
                            ("spans", CanonicalValue::List(Vec::new())),
                        ]),
                    )],
                )
                .encode(),
                "unknown syntax kind `bogus`",
            ),
            (
                CanonicalRecord::new(
                    META_VALUE_VERSION,
                    [(
                        "value",
                        CanonicalValue::record([
                            ("kind", CanonicalValue::Text("syntax".to_string())),
                            ("syntax_kind", CanonicalValue::Text("decl".to_string())),
                            ("provenance", CanonicalValue::Text("call_site".to_string())),
                            ("expansion_id", CanonicalValue::Int(2)),
                            ("binders", CanonicalValue::List(Vec::new())),
                            ("spans", CanonicalValue::List(Vec::new())),
                        ]),
                    )],
                )
                .encode(),
                "non-expansion provenance must use expansion_id -1",
            ),
            (
                CanonicalRecord::new(
                    META_VALUE_VERSION,
                    [(
                        "value",
                        CanonicalValue::record([
                            ("kind", CanonicalValue::Text("syntax".to_string())),
                            ("syntax_kind", CanonicalValue::Text("decl".to_string())),
                            ("provenance", CanonicalValue::Text("expansion".to_string())),
                            ("expansion_id", CanonicalValue::Int(-3)),
                            ("binders", CanonicalValue::List(Vec::new())),
                            ("spans", CanonicalValue::List(Vec::new())),
                        ]),
                    )],
                )
                .encode(),
                "expansion provenance requires a non-negative expansion_id",
            ),
            (
                CanonicalRecord::new(
                    META_VALUE_VERSION,
                    [(
                        "value",
                        CanonicalValue::record([
                            ("kind", CanonicalValue::Text("syntax".to_string())),
                            ("syntax_kind", CanonicalValue::Text("decl".to_string())),
                            ("provenance", CanonicalValue::Text("expansion".to_string())),
                            ("expansion_id", CanonicalValue::Int(0)),
                            (
                                "binders",
                                CanonicalValue::List(vec![CanonicalValue::record([
                                    ("name", CanonicalValue::Text("x".to_string())),
                                    ("origin", CanonicalValue::Text("nowhere".to_string())),
                                ])]),
                            ),
                            ("spans", CanonicalValue::List(Vec::new())),
                        ]),
                    )],
                )
                .encode(),
                "unknown binder origin `nowhere`",
            ),
            (
                CanonicalRecord::new(
                    META_VALUE_VERSION,
                    [(
                        "value",
                        CanonicalValue::record([
                            ("kind", CanonicalValue::Text("syntax".to_string())),
                            ("syntax_kind", CanonicalValue::Text("decl".to_string())),
                            ("provenance", CanonicalValue::Text("expansion".to_string())),
                            ("expansion_id", CanonicalValue::Int(0)),
                            ("binders", CanonicalValue::List(Vec::new())),
                            (
                                "spans",
                                CanonicalValue::List(vec![CanonicalValue::record([
                                    ("source", CanonicalValue::Int(0)),
                                    ("line", CanonicalValue::Int(-1)),
                                    ("col", CanonicalValue::Int(0)),
                                ])]),
                            ),
                        ]),
                    )],
                )
                .encode(),
                "span field `line` is out of range",
            ),
            (
                format!("{}trail", base),
                "trailing bytes after canonical record",
            ),
        ];
        for (text, expected) in cases {
            let error =
                MetaValue::decode_canonical(&text).expect_err("malformed meta value is rejected");
            let rendered = error.render();
            assert!(rendered.contains(expected), "{text}: {rendered}");
        }
    }

    #[test]
    fn meta_hygiene_renames_syntax_binders_without_capture() {
        let syntax = MetaSyntax {
            kind: MetaSyntaxKind::Decl,
            provenance: MetaSyntaxProvenance::DefinitionSite,
            binders: vec![
                MetaSyntaxBinder {
                    name: "x".to_string(),
                    origin: MetaBinderOrigin::DefinitionSite,
                },
                MetaSyntaxBinder {
                    name: "x".to_string(),
                    origin: MetaBinderOrigin::CallSite,
                },
            ],
            spans: vec![Span::new(1, 2)],
        };
        let expr = MetaExpr::List(vec![
            MetaExpr::Hygiene {
                value: Box::new(MetaExpr::Syntax(Box::new(syntax.clone()))),
            },
            MetaExpr::Hygiene {
                value: Box::new(MetaExpr::Syntax(Box::new(syntax.clone()))),
            },
        ]);
        let first = evaluate_meta(&expr, MetaLimits::default()).expect("hygiene evaluates");
        let second = evaluate_meta(&expr, MetaLimits::default()).expect("hygiene repeats");
        assert_eq!(first, second);

        let MetaValue::List(values) = first else {
            panic!("expected list of syntax values");
        };
        let [MetaValue::Syntax(left), MetaValue::Syntax(right)] = values.as_slice() else {
            panic!("expected two syntax values");
        };
        assert_eq!(left.provenance, MetaSyntaxProvenance::Expansion(0));
        assert_eq!(right.provenance, MetaSyntaxProvenance::Expansion(3));
        assert_eq!(left.kind, MetaSyntaxKind::Decl);
        assert_eq!(left.spans, vec![Span::new(1, 2)]);
        assert_eq!(
            left.binders,
            vec![
                MetaSyntaxBinder {
                    name: "__octo_def_x_1".to_string(),
                    origin: MetaBinderOrigin::DefinitionSite,
                },
                MetaSyntaxBinder {
                    name: "__octo_call_x_2".to_string(),
                    origin: MetaBinderOrigin::CallSite,
                },
            ]
        );
        assert_eq!(
            right.binders,
            vec![
                MetaSyntaxBinder {
                    name: "__octo_def_x_4".to_string(),
                    origin: MetaBinderOrigin::DefinitionSite,
                },
                MetaSyntaxBinder {
                    name: "__octo_call_x_5".to_string(),
                    origin: MetaBinderOrigin::CallSite,
                },
            ]
        );
        let all_names: Vec<&str> = left
            .binders
            .iter()
            .chain(right.binders.iter())
            .map(|binder| binder.name.as_str())
            .collect();
        assert_eq!(
            all_names,
            vec![
                "__octo_def_x_1",
                "__octo_call_x_2",
                "__octo_def_x_4",
                "__octo_call_x_5",
            ]
        );

        let non_syntax = evaluate_meta(
            &MetaExpr::Hygiene {
                value: Box::new(MetaExpr::Int(1)),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(non_syntax, MetaError::TypeMismatch { .. }));
        assert!(non_syntax.render().contains("hygiene"));
    }

    #[test]
    fn meta_builtins_apply_arity_types_and_checked_arithmetic() {
        let len_str = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Len,
                args: vec![MetaExpr::Str("h\u{e9}llo".to_string())],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(len_str, MetaValue::Int(6));
        let len_list = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Len,
                args: vec![MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)])],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(len_list, MetaValue::Int(2));
        let len_record = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Len,
                args: vec![MetaExpr::Record(vec![
                    ("a".to_string(), MetaExpr::Int(1)),
                    ("b".to_string(), MetaExpr::Bool(true)),
                ])],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(len_record, MetaValue::Int(2));
        let abs = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Abs,
                args: vec![MetaExpr::Int(-7)],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(abs, MetaValue::Int(7));
        let min = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Min,
                args: vec![MetaExpr::Int(4), MetaExpr::Int(-2)],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(min, MetaValue::Int(-2));
        let max = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Max,
                args: vec![MetaExpr::Int(4), MetaExpr::Int(-2)],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(max, MetaValue::Int(4));
        let min_str = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Min,
                args: vec![
                    MetaExpr::Str("beta".to_string()),
                    MetaExpr::Str("alpha".to_string()),
                ],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(min_str, MetaValue::Str("alpha".to_string()));
        let max_str = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Max,
                args: vec![
                    MetaExpr::Str("beta".to_string()),
                    MetaExpr::Str("alpha".to_string()),
                ],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(max_str, MetaValue::Str("beta".to_string()));
        let min_bool = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Min,
                args: vec![MetaExpr::Bool(true), MetaExpr::Bool(false)],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(min_bool, MetaValue::Bool(false));
        let max_bool = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Max,
                args: vec![MetaExpr::Bool(false), MetaExpr::Bool(true)],
            },
            MetaLimits::default(),
        )
        .unwrap();
        assert_eq!(max_bool, MetaValue::Bool(true));
        let mixed = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Min,
                args: vec![MetaExpr::Str("a".to_string()), MetaExpr::Int(1)],
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(mixed, MetaError::TypeMismatch { .. }));

        let arity = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Min,
                args: vec![MetaExpr::Int(1)],
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(arity, MetaError::ArityMismatch { .. }));
        assert!(arity.render().contains("`min` expects 2"));
        assert!(arity.render().contains("builtin min"));

        let mismatch = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Len,
                args: vec![MetaExpr::Int(1)],
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(mismatch, MetaError::TypeMismatch { .. }));

        let overflow = evaluate_meta(
            &MetaExpr::Builtin {
                builtin: MetaBuiltin::Abs,
                args: vec![MetaExpr::Int(i64::MIN)],
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(overflow, MetaError::ArithmeticOverflow { .. }));
    }

    #[test]
    fn meta_member_position_queries() {
        let program = parse(
            "module app\n\npub struct Point:\n    x: Int\n    y: Bool\n\npub enum Shape:\n    Dot\n    Line(Int, Int)\n\npub trait Named:\n    def name(self: ref Self) -> Int:\n",
        );
        let schema = reflect_program(&program, program.module.as_ref().map(|m| m.name.as_str()));
        let context = MetaContext {
            schema: Some(&schema),
            capabilities: MetaCapabilities::default(),
        };
        let eval = |name: &str, kind: Option<DeclKind>, field: MetaDeclField| {
            evaluate_meta_with_context(
                &MetaExpr::Decl {
                    name: name.to_string(),
                    kind,
                    field,
                },
                &context,
                MetaLimits::default(),
            )
            .expect("query evaluates")
        };
        let ints = |values: &[u32]| {
            MetaValue::List(
                values
                    .iter()
                    .map(|value| MetaValue::Int(i64::from(*value)))
                    .collect(),
            )
        };
        let point = schema
            .declarations
            .iter()
            .find(|decl| decl.name == "Point")
            .expect("Point is reflected");
        let point_lines: Vec<u32> = point.fields.iter().map(|field| field.span.line).collect();
        let point_cols: Vec<u32> = point.fields.iter().map(|field| field.span.col).collect();
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::FieldLines),
            ints(&point_lines)
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::FieldCols),
            ints(&point_cols)
        );
        let shape = schema
            .declarations
            .iter()
            .find(|decl| decl.name == "Shape")
            .expect("Shape is reflected");
        let variant_lines: Vec<u32> = shape
            .variants
            .iter()
            .map(|variant| variant.span.line)
            .collect();
        let variant_cols: Vec<u32> = shape
            .variants
            .iter()
            .map(|variant| variant.span.col)
            .collect();
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::VariantLines),
            ints(&variant_lines)
        );
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::VariantCols),
            ints(&variant_cols)
        );
        let named = schema
            .declarations
            .iter()
            .find(|decl| decl.name == "Named")
            .expect("Named is reflected");
        let method_lines: Vec<u32> = named
            .methods
            .iter()
            .map(|method| method.span.line)
            .collect();
        let method_cols: Vec<u32> = named.methods.iter().map(|method| method.span.col).collect();
        assert_eq!(
            eval("Named", Some(DeclKind::Trait), MetaDeclField::MethodLines),
            ints(&method_lines)
        );
        assert_eq!(
            eval("Named", Some(DeclKind::Trait), MetaDeclField::MethodCols),
            ints(&method_cols)
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::VariantLines),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::MethodLines),
            MetaValue::List(Vec::new())
        );
        for field in [
            MetaDeclField::FieldLines,
            MetaDeclField::FieldCols,
            MetaDeclField::VariantLines,
            MetaDeclField::VariantCols,
            MetaDeclField::MethodLines,
            MetaDeclField::MethodCols,
        ] {
            assert_eq!(eval("Nope", None, field), MetaValue::List(Vec::new()));
        }
    }

    #[test]
    fn meta_declaration_queries_respect_schema_and_visibility_capability() {
        let program = parse(
            "module app\n\n@doc(\"point\")\npub struct Point:\n    @range(0, 10)\n    pub x: Int\n    y: Bool\n\n@hidden\nstruct Secret:\n    value: Int\n\n@shape\npub enum Shape:\n    @unit\n    Dot\n    Line(Int, Int)\n\n@traited\npub trait Named:\n    @sig(\"name\")\n    def name(self: ref Self) -> Int:\n\n@entry\ndef helper(x: Int) -> Int:\n    return x\n\n@generic\npub def identity[T: Eq](value: T, count: Int) -> T:\n    return value\n\npub const LIMIT: Int = 3\n\nimpl Named for Point:\n    @fast\n    def Point.name(self: ref Point) -> Int:\n        return self.x\n",
        );
        let schema = reflect_program(&program, program.module.as_ref().map(|m| m.name.as_str()));
        let context = MetaContext {
            schema: Some(&schema),
            capabilities: MetaCapabilities::default(),
        };
        let query = |name: &str, kind: Option<DeclKind>, field: MetaDeclField| MetaExpr::Decl {
            name: name.to_string(),
            kind,
            field,
        };
        let eval = |name: &str, kind: Option<DeclKind>, field: MetaDeclField| {
            evaluate_meta_with_context(&query(name, kind, field), &context, MetaLimits::default())
                .expect("query evaluates")
        };
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::Exists),
            MetaValue::Bool(true)
        );
        assert_eq!(
            eval("Point", None, MetaDeclField::Kind),
            MetaValue::Str("struct".to_string())
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::Visible),
            MetaValue::Bool(true)
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::FieldCount),
            MetaValue::Int(2)
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::FieldNames),
            MetaValue::List(vec![
                MetaValue::Str("x".to_string()),
                MetaValue::Str("y".to_string()),
            ])
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::VariantNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Point", None, MetaDeclField::MethodNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::TypeParams),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::ParamNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::Ret),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::FieldTypes),
            MetaValue::List(vec![
                MetaValue::Str("Int".to_string()),
                MetaValue::Str("Bool".to_string()),
            ])
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::Ty),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::ImplTrait),
            MetaValue::Str(String::new())
        );
        let point_span = schema
            .declarations
            .iter()
            .find(|decl| decl.name == "Point")
            .expect("Point is reflected")
            .span;
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::Line),
            MetaValue::Int(i64::from(point_span.line))
        );
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::Line),
            MetaValue::Int(i64::from(
                schema
                    .declarations
                    .iter()
                    .find(|decl| decl.name == "Shape")
                    .expect("Shape is reflected")
                    .span
                    .line
            ))
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::Col),
            MetaValue::Int(i64::from(point_span.col))
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Struct), MetaDeclField::Source),
            MetaValue::Int(i64::from(point_span.source))
        );
        assert_eq!(
            eval(
                "Point",
                Some(DeclKind::Struct),
                MetaDeclField::FieldAttributeNames
            ),
            MetaValue::List(vec![
                MetaValue::List(vec![MetaValue::Str("range".to_string())]),
                MetaValue::List(Vec::new()),
            ])
        );
        assert_eq!(
            eval(
                "Point",
                Some(DeclKind::Struct),
                MetaDeclField::FieldAttributeArgs
            ),
            MetaValue::List(vec![
                MetaValue::List(vec![MetaValue::List(vec![
                    MetaValue::Str("0".to_string()),
                    MetaValue::Str("10".to_string()),
                ])]),
                MetaValue::List(Vec::new()),
            ])
        );
        assert_eq!(
            eval(
                "Point",
                Some(DeclKind::Struct),
                MetaDeclField::VariantAttributeNames
            ),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval(
                "Shape",
                Some(DeclKind::Enum),
                MetaDeclField::FieldAttributeNames
            ),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval(
                "Shape",
                Some(DeclKind::Enum),
                MetaDeclField::VariantAttributeNames
            ),
            MetaValue::List(vec![
                MetaValue::List(vec![MetaValue::Str("unit".to_string())]),
                MetaValue::List(Vec::new()),
            ])
        );
        assert_eq!(
            eval(
                "Shape",
                Some(DeclKind::Enum),
                MetaDeclField::VariantAttributeArgs
            ),
            MetaValue::List(vec![
                MetaValue::List(vec![MetaValue::List(Vec::new())]),
                MetaValue::List(Vec::new()),
            ])
        );
        assert_eq!(
            eval(
                "Point",
                Some(DeclKind::Struct),
                MetaDeclField::AttributeArgs
            ),
            MetaValue::List(vec![MetaValue::List(vec![MetaValue::Str(
                "\"point\"".to_string()
            )])])
        );
        assert_eq!(
            eval(
                "Point",
                Some(DeclKind::Struct),
                MetaDeclField::VariantFieldTypes
            ),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Point", None, MetaDeclField::AttributeCount),
            MetaValue::Int(1)
        );
        assert_eq!(
            eval("Point", None, MetaDeclField::AttributeNames),
            MetaValue::List(vec![MetaValue::Str("doc".to_string())])
        );
        assert_eq!(
            eval("Point", Some(DeclKind::Function), MetaDeclField::Exists),
            MetaValue::Bool(false)
        );
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::VariantCount),
            MetaValue::Int(2)
        );
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::VariantNames),
            MetaValue::List(vec![
                MetaValue::Str("Dot".to_string()),
                MetaValue::Str("Line".to_string()),
            ])
        );
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::AttributeArgs),
            MetaValue::List(vec![MetaValue::List(Vec::new())])
        );
        assert_eq!(
            eval(
                "Shape",
                Some(DeclKind::Enum),
                MetaDeclField::VariantFieldTypes
            ),
            MetaValue::List(vec![
                MetaValue::List(Vec::new()),
                MetaValue::List(vec![
                    MetaValue::Str("Int".to_string()),
                    MetaValue::Str("Int".to_string()),
                ]),
            ])
        );
        assert_eq!(
            eval(
                "Shape",
                Some(DeclKind::Enum),
                MetaDeclField::MethodParamNames
            ),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Shape", Some(DeclKind::Enum), MetaDeclField::MethodNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Named", Some(DeclKind::Trait), MetaDeclField::MethodCount),
            MetaValue::Int(1)
        );
        assert_eq!(
            eval("Named", Some(DeclKind::Trait), MetaDeclField::MethodNames),
            MetaValue::List(vec![MetaValue::Str("name".to_string())])
        );
        assert_eq!(
            eval(
                "Named",
                Some(DeclKind::Trait),
                MetaDeclField::MethodTypeParams
            ),
            MetaValue::List(vec![MetaValue::List(Vec::new())])
        );
        assert_eq!(
            eval(
                "Named",
                Some(DeclKind::Trait),
                MetaDeclField::MethodParamNames
            ),
            MetaValue::List(vec![MetaValue::List(vec![MetaValue::Str(
                "self".to_string()
            )])])
        );
        assert_eq!(
            eval(
                "Named",
                Some(DeclKind::Trait),
                MetaDeclField::MethodParamTypes
            ),
            MetaValue::List(vec![MetaValue::List(vec![MetaValue::Str(
                "ref Self".to_string()
            )])])
        );
        assert_eq!(
            eval("Named", Some(DeclKind::Trait), MetaDeclField::MethodRets),
            MetaValue::List(vec![MetaValue::Str("Int".to_string())])
        );
        assert_eq!(
            eval(
                "Named",
                Some(DeclKind::Trait),
                MetaDeclField::MethodAttributeNames
            ),
            MetaValue::List(vec![MetaValue::List(vec![MetaValue::Str(
                "sig".to_string()
            )])])
        );
        assert_eq!(
            eval(
                "Named",
                Some(DeclKind::Trait),
                MetaDeclField::MethodAttributeArgs
            ),
            MetaValue::List(vec![MetaValue::List(vec![MetaValue::List(vec![
                MetaValue::Str("\"name\"".to_string())
            ])])])
        );
        assert_eq!(
            eval(
                "Point",
                Some(DeclKind::Struct),
                MetaDeclField::MethodAttributeNames
            ),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval(
                "identity",
                Some(DeclKind::Function),
                MetaDeclField::TypeParams
            ),
            MetaValue::List(vec![MetaValue::Str("T: Eq".to_string())])
        );
        assert_eq!(
            eval(
                "identity",
                Some(DeclKind::Function),
                MetaDeclField::ParamNames
            ),
            MetaValue::List(vec![
                MetaValue::Str("value".to_string()),
                MetaValue::Str("count".to_string()),
            ])
        );
        assert_eq!(
            eval("identity", Some(DeclKind::Function), MetaDeclField::Ret),
            MetaValue::Str("T".to_string())
        );
        assert_eq!(
            eval(
                "identity",
                Some(DeclKind::Function),
                MetaDeclField::ParamTypes
            ),
            MetaValue::List(vec![
                MetaValue::Str("T".to_string()),
                MetaValue::Str("Int".to_string()),
            ])
        );
        assert_eq!(
            eval("LIMIT", Some(DeclKind::Const), MetaDeclField::Ty),
            MetaValue::Str("Int".to_string())
        );
        assert_eq!(
            eval("Secret", None, MetaDeclField::Exists),
            MetaValue::Bool(false)
        );
        assert_eq!(
            eval("Secret", None, MetaDeclField::FieldCount),
            MetaValue::Int(0)
        );
        assert_eq!(
            eval("Secret", None, MetaDeclField::FieldNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Secret", None, MetaDeclField::AttributeNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::Exists),
            MetaValue::Bool(false)
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::FieldNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::TypeParams),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::ParamNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::Ret),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::FieldTypes),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::ParamTypes),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::Ty),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::ImplTrait),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::ImplTarget),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::AttributeArgs),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::VariantFieldTypes),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::MethodTypeParams),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::MethodParamNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::MethodParamTypes),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::MethodRets),
            MetaValue::List(Vec::new())
        );
        assert_eq!(eval("Nope", None, MetaDeclField::Line), MetaValue::Int(0));
        assert_eq!(eval("Nope", None, MetaDeclField::Col), MetaValue::Int(0));
        assert_eq!(eval("Nope", None, MetaDeclField::Source), MetaValue::Int(0));
        assert_eq!(
            eval("Nope", None, MetaDeclField::FieldAttributeNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::FieldAttributeArgs),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::VariantAttributeNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::VariantAttributeArgs),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::MethodAttributeNames),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            eval("Nope", None, MetaDeclField::MethodAttributeArgs),
            MetaValue::List(Vec::new())
        );

        let private_context = MetaContext {
            schema: Some(&schema),
            capabilities: MetaCapabilities {
                private_declarations: true,
            },
        };
        let private_eval = |name: &str, field: MetaDeclField| {
            evaluate_meta_with_context(
                &query(name, None, field),
                &private_context,
                MetaLimits::default(),
            )
            .expect("private query evaluates")
        };
        assert_eq!(
            private_eval("Secret", MetaDeclField::Exists),
            MetaValue::Bool(true)
        );
        assert_eq!(
            private_eval("Secret", MetaDeclField::Visible),
            MetaValue::Bool(false)
        );
        assert_eq!(
            private_eval("Secret", MetaDeclField::FieldCount),
            MetaValue::Int(1)
        );
        assert_eq!(
            private_eval("Secret", MetaDeclField::FieldNames),
            MetaValue::List(vec![MetaValue::Str("value".to_string())])
        );
        assert_eq!(
            private_eval("Secret", MetaDeclField::TypeParams),
            MetaValue::List(Vec::new())
        );
        assert_eq!(
            private_eval("Secret", MetaDeclField::Ret),
            MetaValue::Str(String::new())
        );
        assert_eq!(
            private_eval("Secret", MetaDeclField::AttributeNames),
            MetaValue::List(vec![MetaValue::Str("hidden".to_string())])
        );
        assert_eq!(
            private_eval("helper", MetaDeclField::ParamNames),
            MetaValue::List(vec![MetaValue::Str("x".to_string())])
        );
        assert_eq!(
            private_eval("helper", MetaDeclField::Ret),
            MetaValue::Str("Int".to_string())
        );
        assert_eq!(
            private_eval("Named for Point", MetaDeclField::ImplTrait),
            MetaValue::Str("Named".to_string())
        );
        assert_eq!(
            private_eval("Named for Point", MetaDeclField::ImplTarget),
            MetaValue::Str("Point".to_string())
        );
        assert_eq!(
            private_eval("Named for Point", MetaDeclField::MethodAttributeNames),
            MetaValue::List(vec![MetaValue::List(vec![MetaValue::Str(
                "fast".to_string()
            )])])
        );
        assert_eq!(
            private_eval("Named for Point", MetaDeclField::MethodAttributeArgs),
            MetaValue::List(vec![MetaValue::List(vec![MetaValue::List(Vec::new())])])
        );

        let no_schema = MetaContext::default();
        let error = evaluate_meta_with_context(
            &query("Point", None, MetaDeclField::Exists),
            &no_schema,
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(error, MetaError::MissingContext { .. }));
        assert!(error.render().contains("reflection schema context"));
        assert!(error.render().contains("decl_query"));
    }

    #[test]
    fn evaluates_meta_values_operators_control_flow_and_accessors() {
        let expression = MetaExpr::Record(vec![
            (
                "sum".to_string(),
                MetaExpr::Binary {
                    op: MetaBinaryOp::Add,
                    lhs: Box::new(MetaExpr::Int(40)),
                    rhs: Box::new(MetaExpr::Int(2)),
                },
            ),
            (
                "label".to_string(),
                MetaExpr::Binary {
                    op: MetaBinaryOp::Add,
                    lhs: Box::new(MetaExpr::Str("o".to_string())),
                    rhs: Box::new(MetaExpr::Str("k".to_string())),
                },
            ),
            (
                "picked".to_string(),
                MetaExpr::If {
                    cond: Box::new(MetaExpr::Binary {
                        op: MetaBinaryOp::Gt,
                        lhs: Box::new(MetaExpr::Int(3)),
                        rhs: Box::new(MetaExpr::Int(2)),
                    }),
                    then_branch: Box::new(MetaExpr::ListIndex {
                        base: Box::new(MetaExpr::List(vec![MetaExpr::Int(7), MetaExpr::Int(9)])),
                        index: Box::new(MetaExpr::Int(1)),
                    }),
                    else_branch: Box::new(MetaExpr::Int(0)),
                },
            ),
            (
                "tuple".to_string(),
                MetaExpr::TupleIndex {
                    base: Box::new(MetaExpr::Tuple(vec![
                        MetaExpr::Bool(false),
                        MetaExpr::Bool(true),
                    ])),
                    index: 1,
                },
            ),
        ]);
        let value = evaluate_meta(&expression, MetaLimits::default()).expect("evaluates");
        let MetaValue::Record(fields) = value else {
            panic!("expected record");
        };
        assert_eq!(
            fields,
            vec![
                ("sum".to_string(), MetaValue::Int(42)),
                ("label".to_string(), MetaValue::Str("ok".to_string())),
                ("picked".to_string(), MetaValue::Int(9)),
                ("tuple".to_string(), MetaValue::Bool(true)),
            ]
        );

        let field = evaluate_meta(
            &MetaExpr::RecordField {
                base: Box::new(expression),
                field: "sum".to_string(),
            },
            MetaLimits::default(),
        )
        .expect("field access");
        assert_eq!(field, MetaValue::Int(42));

        let short_circuit = MetaExpr::Binary {
            op: MetaBinaryOp::Or,
            lhs: Box::new(MetaExpr::Bool(true)),
            rhs: Box::new(MetaExpr::Binary {
                op: MetaBinaryOp::Div,
                lhs: Box::new(MetaExpr::Int(1)),
                rhs: Box::new(MetaExpr::Int(0)),
            }),
        };
        assert_eq!(
            evaluate_meta(&short_circuit, MetaLimits::default()).unwrap(),
            MetaValue::Bool(true)
        );
        assert_eq!(MetaValue::Str("abc".to_string()).cell_count(), 4);
        assert_eq!(MetaValue::Int(1).node_count(), 1);
        assert_eq!(
            MetaValue::Tuple(vec![MetaValue::Int(1), MetaValue::Int(2)]).node_count(),
            3
        );
    }

    #[test]
    fn meta_limits_name_the_limit_and_eval_stack() {
        let steps = evaluate_meta(
            &MetaExpr::List(vec![MetaExpr::Int(1), MetaExpr::Int(2)]),
            MetaLimits {
                steps: 1,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(
            steps,
            MetaError::Limit {
                limit: MetaLimit::Steps,
                ..
            }
        ));
        assert!(steps.render().contains("exceeded steps limit"));
        assert!(steps.render().contains("list"));

        let memory = evaluate_meta(
            &MetaExpr::Str("abcd".to_string()),
            MetaLimits {
                memory_cells: 3,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(
            memory,
            MetaError::Limit {
                limit: MetaLimit::MemoryCells,
                ..
            }
        ));
        assert!(memory.render().contains("exceeded memory_cells limit"));

        let output = evaluate_meta(
            &MetaExpr::Tuple(vec![MetaExpr::Int(1), MetaExpr::Bool(true)]),
            MetaLimits {
                output_nodes: 2,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(
            output,
            MetaError::Limit {
                limit: MetaLimit::OutputNodes,
                ..
            }
        ));
        assert!(output.render().contains("exceeded output_nodes limit"));

        let mut nested = MetaExpr::Int(1);
        for _ in 0..5 {
            nested = MetaExpr::Unary {
                op: MetaUnaryOp::Neg,
                expr: Box::new(nested),
            };
        }
        let depth = evaluate_meta(
            &nested,
            MetaLimits {
                recursion_depth: 3,
                ..MetaLimits::default()
            },
        )
        .unwrap_err();
        assert!(matches!(
            depth,
            MetaError::Limit {
                limit: MetaLimit::RecursionDepth,
                ..
            }
        ));
        assert!(depth.render().contains("unary -"));
    }

    #[test]
    fn meta_errors_cover_overflow_division_types_bounds_and_fields() {
        let overflow = evaluate_meta(
            &MetaExpr::Binary {
                op: MetaBinaryOp::Add,
                lhs: Box::new(MetaExpr::Int(i64::MAX)),
                rhs: Box::new(MetaExpr::Int(1)),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(overflow, MetaError::ArithmeticOverflow { .. }));
        assert!(overflow.render().contains("arithmetic overflow"));

        let divide = evaluate_meta(
            &MetaExpr::Binary {
                op: MetaBinaryOp::Div,
                lhs: Box::new(MetaExpr::Int(1)),
                rhs: Box::new(MetaExpr::Int(0)),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(divide, MetaError::DivisionByZero { .. }));

        let mismatch = evaluate_meta(
            &MetaExpr::Binary {
                op: MetaBinaryOp::Add,
                lhs: Box::new(MetaExpr::Int(1)),
                rhs: Box::new(MetaExpr::Bool(true)),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(mismatch, MetaError::TypeMismatch { .. }));
        assert!(mismatch.render().contains("type error"));

        let bounds = evaluate_meta(
            &MetaExpr::ListIndex {
                base: Box::new(MetaExpr::List(vec![MetaExpr::Int(1)])),
                index: Box::new(MetaExpr::Int(2)),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(
            bounds,
            MetaError::IndexOutOfBounds {
                index: 2,
                len: 1,
                ..
            }
        ));

        let field = evaluate_meta(
            &MetaExpr::RecordField {
                base: Box::new(MetaExpr::Record(vec![("a".to_string(), MetaExpr::Int(1))])),
                field: "missing".to_string(),
            },
            MetaLimits::default(),
        )
        .unwrap_err();
        assert!(matches!(field, MetaError::UnknownField { .. }));
    }

    #[test]
    fn reflection_schema_snapshot_digest_is_stable() {
        let program = parse(
            "module app\n\n@marker\npub struct Point:\n    @range(0, 10)\n    pub x: Int\n    y: Bool\n",
        );
        let schema = reflect_program(&program, program.module.as_ref().map(|m| m.name.as_str()));
        assert_eq!(schema.digest_hex(), "bfa2f0979d2d69a9a078e6379f747ba3");
        assert!(
            schema
                .canonical_record()
                .encode()
                .starts_with("v:15:octo-reflect-v1;r:2:{f:6:module=s:3:app;f:12:declarations=l:1:")
        );
    }

    #[test]
    fn reflection_schema_distinguishes_visibility_attributes_and_type_spellings() {
        let base = parse("struct S:\n    x: Int\n");
        let public = parse("pub struct S:\n    pub x: Int\n");
        let attributed = parse("@doc(\"a\")\nstruct S:\n    x: Int\n");
        let typed = parse("struct S:\n    x: Option[List[Int]]\n");
        let digests: Vec<String> = [&base, &public, &attributed, &typed]
            .iter()
            .map(|program| reflect_program(program, None).digest_hex())
            .collect();
        for (index, left) in digests.iter().enumerate() {
            for right in digests.iter().skip(index + 1) {
                assert_ne!(left, right);
            }
        }
    }
}
