//! S2 owned machine IR prototype: typed scalar/string/vector/aggregate model,
//! deterministic printer, and verifier (D262, extended D266/D268; design
//! contract D259).
//!
//! This module is not wired into the canonical pipeline; LLVM remains the only
//! backend. It pins the S2 value/verifier model from `docs/forward-design.md`
//! §11; concrete target lowering and full export/ABI signature attributes
//! remain for later S3/S4 slices.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::{self, Write as _};

use crate::abi::MAX_NESTED_OPTION_CHAIN_DEPTH;
use crate::dataflow;
use crate::diag::Span;
use crate::trap::TrapKind;

/// Fixed-width vector element types in the S2 prototype subset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorElem {
    Int,
    Bool,
}

impl VectorElem {
    pub fn scalar_type(self) -> Type {
        match self {
            VectorElem::Int => Type::Int,
            VectorElem::Bool => Type::Bool,
        }
    }
}

impl fmt::Display for VectorElem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            VectorElem::Int => "i64",
            VectorElem::Bool => "i1",
        })
    }
}

/// Lane-wise binary operation kind retained from MIR vector operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorBinOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    And,
    Or,
}

impl VectorBinOp {
    pub fn as_str(self) -> &'static str {
        match self {
            VectorBinOp::Add => "add",
            VectorBinOp::Sub => "sub",
            VectorBinOp::Mul => "mul",
            VectorBinOp::Div => "div",
            VectorBinOp::Mod => "mod",
            VectorBinOp::And => "and",
            VectorBinOp::Or => "or",
        }
    }
}

/// Concrete types in the S2 prototype subset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Int,
    Bool,
    Unit,
    Str,
    Vector {
        elem: VectorElem,
        lanes: u32,
    },
    Tuple(Vec<Type>),
    Struct {
        name: String,
        fields: Vec<Type>,
    },
    Enum {
        name: String,
        variants: Vec<Vec<Type>>,
    },
    List(Box<Type>),
    Option(Box<Type>),
    Result(Box<Type>, Box<Type>),
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Int => f.write_str("i64"),
            Type::Bool => f.write_str("i1"),
            Type::Unit => f.write_str("unit"),
            Type::Str => f.write_str("str"),
            Type::Vector { elem, lanes } => write!(f, "<{lanes} x {elem}>"),
            Type::Tuple(elems) => {
                let elems: Vec<String> = elems.iter().map(ToString::to_string).collect();
                write!(f, "({})", elems.join(", "))
            }
            Type::Struct { name, fields } => {
                let fields: Vec<String> = fields.iter().map(ToString::to_string).collect();
                write!(f, "struct {name}{{{}}}", fields.join(", "))
            }
            Type::Enum { name, variants } => {
                let variants: Vec<String> = variants
                    .iter()
                    .enumerate()
                    .map(|(index, fields)| {
                        let fields: Vec<String> = fields.iter().map(ToString::to_string).collect();
                        format!("{index}:[{}]", fields.join(", "))
                    })
                    .collect();
                write!(f, "enum {name}{{{}}}", variants.join("|"))
            }
            Type::List(elem) => write!(f, "list<{elem}>"),
            Type::Option(inner) => write!(f, "option<{inner}>"),
            Type::Result(ok, err) => write!(f, "result<{ok}, {err}>"),
        }
    }
}

/// Export ABI flavor retained by the S4 export-signature model (D275).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiFlavor {
    C,
    Rust,
}

impl AbiFlavor {
    pub fn as_str(self) -> &'static str {
        match self {
            AbiFlavor::C => "C",
            AbiFlavor::Rust => "Rust",
        }
    }
}

/// ABI mapping class for one value in an exported signature (D275). The
/// vocabulary mirrors the canonical `abi.rs` classes (D016–D104); types not
/// representable in the current machine-IR `Type` remain `Unsupported` here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiClass {
    Int,
    Bool,
    Str,
    List,
    ScalarOption,
    NestedScalarOption,
    StrOption,
    NestedStrOption,
    ListOption,
    ScalarResult,
    StrResult,
    MixedStrResult,
    MixedResultOption,
    StrResultOption,
    OptionStrResult,
    OptionStrResultOption,
    ScalarUserEnum,
    AffineUserEnum,
    AffineUserStruct,
    TupleOption,
    TupleResult,
    StructOption,
    StructResult,
    VectorOption,
    VectorResult,
    EnumOption,
    EnumResult,
    ScalarTuple,
    AffineTuple,
    ScalarStruct,
    ScalarVector,
    None,
    Unsupported,
}

impl AbiClass {
    pub fn as_str(self) -> &'static str {
        match self {
            AbiClass::Int => "int",
            AbiClass::Bool => "bool",
            AbiClass::Str => "str",
            AbiClass::List => "list",
            AbiClass::ScalarOption => "scalar-option",
            AbiClass::NestedScalarOption => "nested-scalar-option",
            AbiClass::StrOption => "str-option",
            AbiClass::NestedStrOption => "nested-str-option",
            AbiClass::ListOption => "list-option",
            AbiClass::ScalarResult => "scalar-result",
            AbiClass::StrResult => "str-result",
            AbiClass::MixedStrResult => "mixed-str-result",
            AbiClass::MixedResultOption => "mixed-result-option",
            AbiClass::StrResultOption => "str-result-option",
            AbiClass::OptionStrResult => "option-str-result",
            AbiClass::OptionStrResultOption => "option-str-result-option",
            AbiClass::ScalarUserEnum => "scalar-user-enum",
            AbiClass::AffineUserEnum => "affine-user-enum",
            AbiClass::AffineUserStruct => "affine-user-struct",
            AbiClass::TupleOption => "tuple-option",
            AbiClass::TupleResult => "tuple-result",
            AbiClass::StructOption => "struct-option",
            AbiClass::StructResult => "struct-result",
            AbiClass::VectorOption => "vector-option",
            AbiClass::VectorResult => "vector-result",
            AbiClass::EnumOption => "enum-option",
            AbiClass::EnumResult => "enum-result",
            AbiClass::ScalarTuple => "scalar-tuple",
            AbiClass::AffineTuple => "affine-tuple",
            AbiClass::ScalarStruct => "scalar-struct",
            AbiClass::ScalarVector => "scalar-vector",
            AbiClass::None => "none",
            AbiClass::Unsupported => "unsupported",
        }
    }
}

/// Ownership/borrow transfer attribute for an exported parameter or return.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiOwnership {
    Copy,
    Borrowed,
    Owned,
    CallerOwned,
    None,
}

impl AbiOwnership {
    pub fn as_str(self) -> &'static str {
        match self {
            AbiOwnership::Copy => "copy",
            AbiOwnership::Borrowed => "borrowed",
            AbiOwnership::Owned => "owned",
            AbiOwnership::CallerOwned => "caller-owned",
            AbiOwnership::None => "none",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportParam {
    pub ty: Type,
    pub abi_class: AbiClass,
    pub ownership: AbiOwnership,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportSignature {
    pub flavor: AbiFlavor,
    pub exported_name: String,
    pub params: Vec<ExportParam>,
    pub ret_class: AbiClass,
    pub ret_ownership: AbiOwnership,
}

impl ExportSignature {
    /// Deterministic one-line snapshot format for export/ABI signatures.
    pub fn render(&self) -> String {
        let params: Vec<String> = self
            .params
            .iter()
            .map(|param| {
                format!(
                    "{}:{}/{}",
                    param.ty,
                    param.abi_class.as_str(),
                    param.ownership.as_str()
                )
            })
            .collect();
        format!(
            "export {} abi={} params=[{}] ret={}/{}",
            self.exported_name,
            self.flavor.as_str(),
            params.join(", "),
            self.ret_class.as_str(),
            self.ret_ownership.as_str()
        )
    }
}

/// True for a standalone scalar structural tuple (D349, D417, D423, D445,
/// D446, D447): at least two fields, each `Int`, `Bool`, a nested scalar
/// structural tuple of the same profile, a scalar-payload user enum, a
/// scalar user struct, or a fixed-width scalar vector. Such tuples flatten
/// to a `%T.CTuple<N>` C-ABI row with one qword per scalar leaf, vector
/// lane, or embedded scalar-enum row word.
fn is_c_abi_scalar_tuple(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Tuple(elems)
            if elems.len() >= 2
                && elems.iter().all(|elem| {
                    matches!(elem, Type::Int | Type::Bool)
                        || is_c_abi_scalar_vector(elem)
                        || (matches!(elem, Type::Struct { .. }) && is_c_abi_scalar_struct(elem))
                        || (matches!(elem, Type::Enum { .. }) && is_c_abi_scalar_user_enum(elem))
                        || is_c_abi_scalar_tuple(elem)
                })
    )
}

/// Scalar structural tuple admissible as an `Option`/`Result` C-ABI payload
/// (D351, D420, D423): at least two `Int`/`Bool` leaves with nested scalar
/// tuples flattened.
fn is_c_abi_scalar_tuple_payload(ty: &Type) -> bool {
    is_c_abi_scalar_tuple(ty)
}

/// True when `ty` is a structural tuple shape with at least two elements
/// whose leaves are `Int`, `Bool`, `Str`, scalar/affine user structs,
/// scalar- or affine-payload user enums, fixed-width scalar vectors, or
/// nested scalar/affine structural tuples recursively (D428, D439, D443,
/// D444).
fn is_c_abi_tuple_shape(ty: &Type) -> bool {
    let Type::Tuple(elems) = ty else {
        return false;
    };
    elems.len() >= 2
        && elems.iter().all(|elem| match elem {
            Type::Int | Type::Bool | Type::Str => true,
            Type::Struct { .. } => is_c_abi_scalar_struct(elem) || is_c_abi_affine_struct(elem),
            Type::Enum { .. } => is_c_abi_affine_user_enum(elem) || is_c_abi_scalar_user_enum(elem),
            Type::Vector { .. } => is_c_abi_scalar_vector(elem),
            Type::Tuple(_) => is_c_abi_scalar_tuple(elem) || is_c_abi_affine_tuple(elem),
            _ => false,
        })
}

fn c_abi_tuple_has_str(ty: &Type) -> bool {
    let Type::Tuple(elems) = ty else {
        return false;
    };
    if !is_c_abi_tuple_shape(ty) {
        return false;
    }
    elems.iter().any(|elem| match elem {
        Type::Str => true,
        Type::Struct { .. } => is_c_abi_affine_struct(elem),
        Type::Enum { .. } => is_c_abi_affine_user_enum(elem),
        Type::Tuple(_) => c_abi_tuple_has_str(elem),
        _ => false,
    })
}

/// Affine structural tuple (D428, D439): a tuple shape with at least one
/// `Str` leaf.
fn is_c_abi_affine_tuple(ty: &Type) -> bool {
    is_c_abi_tuple_shape(ty) && c_abi_tuple_has_str(ty)
}

/// Scalar or affine structural tuple admissible as an `Option`/`Result`
/// C-ABI payload (D428).
fn is_c_abi_tuple_payload(ty: &Type) -> bool {
    is_c_abi_scalar_tuple_payload(ty) || is_c_abi_affine_tuple(ty)
}

/// True when a tuple or tuple-payload `Option`/`Result` carries an affine
/// tuple side and therefore owned `Str` buffers across the C ABI (D428).
fn is_c_abi_affine_tuple_payload(ty: &Type) -> bool {
    match ty {
        ty if is_c_abi_affine_tuple(ty) => true,
        Type::Option(inner) => is_c_abi_affine_tuple(inner.as_ref()),
        Type::Result(ok, err) => {
            is_c_abi_affine_tuple(ok.as_ref()) || is_c_abi_affine_tuple(err.as_ref())
        }
        _ => false,
    }
}

/// True when `ty` is admissible as one field of a scalar user struct
/// (D353, D416, D435, D447): `Int`, `Bool`, a nested scalar user struct, a
/// scalar structural tuple, a fixed-width scalar vector, or a scalar-payload
/// user enum.
fn is_c_abi_scalar_struct_field_type(ty: &Type) -> bool {
    match ty {
        Type::Int | Type::Bool => true,
        Type::Struct { .. } => is_c_abi_scalar_struct(ty),
        Type::Enum { .. } => is_c_abi_scalar_user_enum(ty),
        ty if is_c_abi_scalar_tuple(ty) => true,
        ty if is_c_abi_scalar_vector(ty) => true,
        _ => false,
    }
}

/// True for a standalone scalar user struct (D353, D416, D435): at least one
/// field, each `Int`, `Bool`, a nested scalar user struct, a scalar
/// structural tuple, or a fixed-width scalar vector. Such structs flatten to
/// a C-ABI `%T.CStruct_<Name> = { i64, ... }` row with `max(2, leaves)` words
/// and scalar `Bool` leaves normalized to `0`/`1`.
fn is_c_abi_scalar_struct(ty: &Type) -> bool {
    let Type::Struct { fields, .. } = ty else {
        return false;
    };
    !fields.is_empty() && fields.iter().all(is_c_abi_scalar_struct_field_type)
}

/// Scalar user struct admissible as an `Option`/`Result` C-ABI payload
/// (D355, D420): at least one scalar field.
fn is_c_abi_scalar_struct_payload(ty: &Type) -> bool {
    is_c_abi_scalar_struct(ty)
}

/// Scalar or affine user struct admissible as an `Option`/`Result` C-ABI
/// payload (D355, D420, D427).
fn is_c_abi_struct_payload(ty: &Type) -> bool {
    is_c_abi_scalar_struct_payload(ty) || is_c_abi_affine_struct(ty)
}

/// True when both `Result` sides are struct-result sides: each is a scalar or
/// affine user struct or a plain `Int`/`Bool`, with at least one user struct
/// (D430).
fn is_c_abi_struct_result_sides(ok: &Type, err: &Type) -> bool {
    let is_side = |ty: &Type| matches!(ty, Type::Int | Type::Bool) || is_c_abi_struct_payload(ty);
    (is_c_abi_struct_payload(ok) || is_c_abi_struct_payload(err)) && is_side(ok) && is_side(err)
}

/// True for a standalone struct-shaped `Result` C-ABI value: both sides are
/// user structs or plain `Int`/`Bool` with at least one user struct (D355,
/// D420, D427, D430).
fn is_c_abi_struct_result(ty: &Type) -> bool {
    matches!(ty, Type::Result(ok, err)
        if is_c_abi_struct_result_sides(ok.as_ref(), err.as_ref()))
}

/// True when `ty` is an `Option`/`Result` whose payload struct(s) are affine
/// user structs (D427); such values carry owned `Str` buffers across the C
/// ABI like standalone affine structs.
fn is_c_abi_affine_struct_payload(ty: &Type) -> bool {
    match ty {
        Type::Option(inner) => is_c_abi_affine_struct(inner.as_ref()),
        Type::Result(ok, err) => {
            is_c_abi_affine_struct(ok.as_ref()) || is_c_abi_affine_struct(err.as_ref())
        }
        _ => false,
    }
}

/// True for an affine user struct (D426, D438, D440, D442, D444): at least
/// one field, every field `Str`, an admissible scalar user-struct field
/// (nested scalar user struct, scalar structural tuple, or fixed-width scalar
/// vector), a nested affine user struct, scalar- or affine-payload user enum,
/// or an affine structural tuple, and at least one `Str` leaf recursively.
fn is_c_abi_affine_struct(ty: &Type) -> bool {
    let Type::Struct { fields, .. } = ty else {
        return false;
    };
    !fields.is_empty()
        && fields.iter().all(|field| {
            *field == Type::Str
                || is_c_abi_scalar_struct_field_type(field)
                || is_c_abi_affine_tuple(field)
                || is_c_abi_affine_struct(field)
                || is_c_abi_affine_user_enum(field)
                || is_c_abi_scalar_user_enum(field)
        })
        && fields.iter().any(|field| {
            *field == Type::Str
                || is_c_abi_affine_tuple(field)
                || is_c_abi_affine_struct(field)
                || is_c_abi_affine_user_enum(field)
        })
}

/// True for a fixed-width scalar vector `Vector[Int|Bool, N]` with `N` in
/// `1..=16` (D415).
fn is_c_abi_scalar_vector(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Vector { lanes, .. } if (1..=16).contains(lanes)
    )
}

/// Scalar vector admissible as an `Option`/`Result` C-ABI payload (D421).
fn is_c_abi_scalar_vector_payload(ty: &Type) -> bool {
    is_c_abi_scalar_vector(ty)
}

/// True for a scalar enum-shaped C-ABI payload (D361, D424): a user enum
/// with the D343 scalar profile, a scalar `Option[Int|Bool]`, a scalar
/// `Result[Int|Bool, Int|Bool]`, or a plain `Int`/`Bool` mixed-`Result` side.
/// Such payloads share the enum-shaped side-row profile and can be nested
/// inside a standalone enum-shaped `Option`/`Result`.
/// True for a scalar nested option chain `Option^d(Int|Bool)` for
/// `2..=MAX_NESTED_OPTION_CHAIN_DEPTH` (D327, D328, D363–D365, D422).
fn is_c_abi_nested_scalar_option(ty: &Type) -> bool {
    let mut depth = 0usize;
    let mut current = ty;
    while let Type::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    (2..=MAX_NESTED_OPTION_CHAIN_DEPTH).contains(&depth)
        && matches!(current, Type::Int | Type::Bool)
}

fn is_c_abi_nested_str_option(ty: &Type) -> bool {
    let mut depth = 0usize;
    let mut current = ty;
    while let Type::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    (2..=MAX_NESTED_OPTION_CHAIN_DEPTH).contains(&depth) && *current == Type::Str
}

fn is_c_abi_mixed_str_result(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Result(ok, err)
            if (matches!(ok.as_ref(), Type::Int | Type::Bool) && err.as_ref() == &Type::Str)
                || (ok.as_ref() == &Type::Str && matches!(err.as_ref(), Type::Int | Type::Bool))
    )
}

fn is_c_abi_str_result(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Result(ok, err) if **ok == Type::Str && **err == Type::Str
    )
}

fn is_c_abi_option_str_result_side(ty: &Type) -> bool {
    *ty == Type::Str || matches!(ty, Type::Option(inner) if **inner == Type::Str)
}

fn is_c_abi_option_str_result(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Result(ok, err)
            if is_c_abi_option_str_result_side(ok)
                && is_c_abi_option_str_result_side(err)
                && (matches!(ok.as_ref(), Type::Option(_))
                    || matches!(err.as_ref(), Type::Option(_)))
    )
}

fn is_c_abi_option_str_result_option(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Option(inner) if matches!(inner.as_ref(), Type::Result(ok, err)
            if is_c_abi_option_str_result_side(ok)
                && is_c_abi_option_str_result_side(err)
                && (matches!(ok.as_ref(), Type::Option(_))
                    || matches!(err.as_ref(), Type::Option(_))))
    )
}

/// True for an `Option` chain (depth `1..=MAX_NESTED_OPTION_CHAIN_DEPTH`)
/// over nested scalar option chains, a scalar `Result`, plain scalars, a
/// user enum, a user struct, or a structural tuple (D425, D432, D433): safe
/// nested enum-shaped option sides.
fn is_c_abi_safe_enum_option_side(ty: &Type) -> bool {
    let mut depth = 0usize;
    let mut current = ty;
    while let Type::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    if depth == 0 || depth > MAX_NESTED_OPTION_CHAIN_DEPTH {
        return false;
    }
    match current {
        Type::Int | Type::Bool => {
            depth == 1 || matches!(ty, Type::Option(_)) && is_c_abi_nested_scalar_option(ty)
        }
        Type::Str => true,
        Type::Result(ok, err) => is_c_abi_safe_enum_result_composition(current, ok, err),
        Type::Enum { .. } => true,
        Type::Struct { .. } if is_c_abi_struct_payload(current) => true,
        Type::Tuple(_) if is_c_abi_tuple_payload(current) => true,
        Type::Vector { .. } if is_c_abi_scalar_vector(current) => true,
        Type::List(inner) if is_c_abi_list_elem(inner) => true,
        _ => false,
    }
}

/// True for a nested enum-shaped composite side (D425, D432, D433, D456):
/// plain `Int`/`Bool`, a user enum or user struct (profile-validated by the
/// resolver), a scalar or affine structural tuple, a C-ABI-safe C list, safe
/// option compositions, or recursively nested scalar `Result`s over those.
fn is_c_abi_safe_enum_composite_side(ty: &Type) -> bool {
    match ty {
        Type::Int | Type::Bool | Type::Str | Type::Enum { .. } => true,
        Type::Struct { .. } if is_c_abi_struct_payload(ty) => true,
        Type::Tuple(_) if is_c_abi_tuple_payload(ty) => true,
        Type::Vector { .. } if is_c_abi_scalar_vector(ty) => true,
        Type::List(inner) if is_c_abi_list_elem(inner) => true,
        Type::Option(_) => is_c_abi_safe_enum_option_side(ty),
        Type::Result(ok, err) => is_c_abi_safe_enum_result_composition(ty, ok, err),
        _ => false,
    }
}

/// True for a nested `Result` composition used as a composite side (D425,
/// D452, D453): both sides must be safe composite sides. Dedicated
/// `StrResult`/`MixedStrResult`/`OptionStrResult` classes keep precedence in
/// classification; other `Str`-bearing pairs share the generic `EnumResult`
/// row with a plain `Str` side.
fn is_c_abi_safe_enum_result_composition(_ty: &Type, ok: &Type, err: &Type) -> bool {
    is_c_abi_safe_enum_composite_side(ok) && is_c_abi_safe_enum_composite_side(err)
}

fn is_c_abi_pure_scalar_option_chain(ty: &Type) -> bool {
    let mut depth = 0usize;
    let mut current = ty;
    while let Type::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    depth > 0 && matches!(current, Type::Int | Type::Bool)
}

fn is_c_abi_scalar_enum_payload(ty: &Type) -> bool {
    match ty {
        Type::Int | Type::Bool => true,
        Type::Struct { .. } => is_c_abi_struct_payload(ty),
        Type::Enum { .. } => is_c_abi_scalar_user_enum_payload(ty) || is_c_abi_affine_user_enum(ty),
        Type::Tuple(_) if is_c_abi_tuple_payload(ty) => true,
        Type::Vector { .. } if is_c_abi_scalar_vector(ty) => true,
        Type::List(inner) if is_c_abi_list_elem(inner) => true,
        Type::Option(_) => is_c_abi_safe_enum_option_side(ty),
        Type::Result(ok, err) => is_c_abi_safe_enum_result_composition(ty, ok, err),
        _ => false,
    }
}

/// True for a scalar enum-shaped list-row payload (D357/D358, D419, D424,
/// D425, D433): list rows over scalar user-enum, user-struct, and structural
/// tuple `Option`/`Result` payloads accept any width and nested safe
/// enum-shaped compositions, matching standalone values.
fn is_c_abi_scalar_enum_list_payload(ty: &Type) -> bool {
    match ty {
        Type::Int | Type::Bool => true,
        Type::Struct { .. } => is_c_abi_struct_payload(ty),
        Type::Enum { .. } => {
            is_c_abi_scalar_user_enum_list_payload(ty) || is_c_abi_affine_user_enum(ty)
        }
        Type::Tuple(_) if is_c_abi_tuple_payload(ty) => true,
        Type::Vector { .. } if is_c_abi_scalar_vector(ty) => true,
        Type::List(inner) if is_c_abi_list_elem(inner) => true,
        Type::Option(_) => is_c_abi_safe_enum_option_side(ty),
        Type::Result(ok, err) => {
            is_c_abi_safe_enum_composite_side(ok) && is_c_abi_safe_enum_composite_side(err)
        }
        _ => false,
    }
}

/// True for a user enum with the D418/D436/D447 scalar C-ABI row profile:
/// at least one variant and every variant field is `Int`, `Bool`, a nested
/// scalar user struct, a scalar structural tuple, a fixed-width scalar
/// vector, or a nested scalar-payload user enum.
fn is_c_abi_scalar_user_enum(ty: &Type) -> bool {
    let Type::Enum { variants, .. } = ty else {
        return false;
    };
    !variants.is_empty()
        && variants
            .iter()
            .all(|fields| fields.iter().all(is_c_abi_scalar_struct_field_type))
}

/// True for a scalar user enum admissible as a standalone `Option`/`Result`
/// C-ABI payload: every variant has any number of `Int`/`Bool` fields
/// (D357, D419).
fn is_c_abi_scalar_user_enum_payload(ty: &Type) -> bool {
    is_c_abi_scalar_user_enum(ty)
}

/// True for a scalar user enum admissible as an `Option`/`Result` C-ABI
/// list-row payload: any number of `Int`/`Bool` fields per variant (D357,
/// D419).
fn is_c_abi_scalar_user_enum_list_payload(ty: &Type) -> bool {
    is_c_abi_scalar_user_enum(ty)
}

/// True when `ty` is an `Option`/`Result` enum-shaped payload whose nested
/// payload contains an affine user enum anywhere (D357, D419, D429, D432);
/// affine enum payloads carry owned `Str` buffers across the C ABI like
/// standalone affine enums.
fn is_c_abi_affine_user_enum_payload(ty: &Type) -> bool {
    fn side_contains_affine_enum(ty: &Type) -> bool {
        match ty {
            Type::Str => true,
            Type::Enum { .. } => is_c_abi_affine_user_enum(ty),
            Type::Struct { .. } => is_c_abi_affine_struct(ty),
            Type::Tuple(_) => is_c_abi_affine_tuple(ty),
            Type::List(_) => true,
            Type::Option(inner) => side_contains_affine_enum(inner.as_ref()),
            Type::Result(ok, err) => {
                side_contains_affine_enum(ok.as_ref()) || side_contains_affine_enum(err.as_ref())
            }
            _ => false,
        }
    }
    match ty {
        Type::Option(inner) => side_contains_affine_enum(inner.as_ref()),
        Type::Result(ok, err) => {
            side_contains_affine_enum(ok.as_ref()) || side_contains_affine_enum(err.as_ref())
        }
        _ => false,
    }
}

/// True for a user enum with the D346/D431/D437/D441/D442/D444 affine C-ABI
/// profile: at least one variant, every variant field is `Str`, a nested
/// scalar user struct, scalar structural tuple, fixed-width scalar vector,
/// `Int`, `Bool`, a nested affine user struct, scalar- or affine-payload user
/// enum, or an affine structural tuple, and at least one `Str` leaf exists
/// somewhere directly or through those nested affine fields.
fn is_c_abi_affine_user_enum(ty: &Type) -> bool {
    let Type::Enum { variants, .. } = ty else {
        return false;
    };
    !variants.is_empty()
        && variants.iter().all(|fields| {
            fields.iter().all(|field| {
                *field == Type::Str
                    || is_c_abi_scalar_struct_field_type(field)
                    || is_c_abi_affine_tuple(field)
                    || is_c_abi_affine_struct(field)
                    || is_c_abi_affine_user_enum(field)
                    || is_c_abi_scalar_user_enum(field)
            })
        })
        && variants.iter().any(|fields| {
            fields.iter().any(|field| {
                *field == Type::Str
                    || is_c_abi_affine_tuple(field)
                    || is_c_abi_affine_struct(field)
                    || is_c_abi_affine_user_enum(field)
            })
        })
}

fn is_c_abi_nested_list_elem(ty: &Type) -> bool {
    match ty {
        Type::Int | Type::Bool | Type::Str => true,
        ty if is_c_abi_scalar_tuple(ty) || is_c_abi_affine_tuple(ty) => true,
        ty if is_c_abi_scalar_struct(ty) || is_c_abi_affine_struct(ty) => true,
        ty if is_c_abi_scalar_vector(ty) => true,
        ty if is_c_abi_scalar_user_enum(ty) || is_c_abi_affine_user_enum(ty) => true,
        Type::List(inner) => is_c_abi_nested_list_elem(inner),
        Type::Option(inner) => {
            if is_c_abi_nested_scalar_option(ty) || is_c_abi_nested_str_option(ty) {
                return true;
            }
            match inner.as_ref() {
                Type::Int | Type::Bool | Type::Str => true,
                Type::Tuple(_) if is_c_abi_tuple_payload(inner.as_ref()) => true,
                Type::Vector { .. } if is_c_abi_scalar_vector_payload(inner.as_ref()) => true,
                Type::List(elem) => is_c_abi_list_elem(elem),
                ty if is_c_abi_struct_payload(ty) => true,
                ty if is_c_abi_mixed_str_result(ty) => true,
                ty if is_c_abi_str_result(ty) => true,
                ty if is_c_abi_option_str_result(ty) => true,
                ty if is_c_abi_scalar_enum_list_payload(ty)
                    && !is_c_abi_pure_scalar_option_chain(ty)
                    && !is_c_abi_nested_str_option(ty) =>
                {
                    true
                }
                _ => false,
            }
        }
        Type::Result(ok, err) => {
            (matches!(ok.as_ref(), Type::Int | Type::Bool)
                && matches!(err.as_ref(), Type::Int | Type::Bool))
                || (matches!(ok.as_ref(), Type::Str) && matches!(err.as_ref(), Type::Str))
                || (matches!(ok.as_ref(), Type::Int | Type::Bool) && err.as_ref() == &Type::Str)
                || (ok.as_ref() == &Type::Str && matches!(err.as_ref(), Type::Int | Type::Bool))
                || (is_c_abi_tuple_payload(ok.as_ref()) && is_c_abi_tuple_payload(err.as_ref()))
                || is_c_abi_struct_result_sides(ok.as_ref(), err.as_ref())
                || (is_c_abi_scalar_vector_payload(ok.as_ref())
                    && is_c_abi_scalar_vector_payload(err.as_ref()))
                || (is_c_abi_scalar_enum_list_payload(ok.as_ref())
                    && is_c_abi_scalar_enum_list_payload(err.as_ref()))
                || is_c_abi_safe_enum_result_composition(ty, ok, err)
                || is_c_abi_option_str_result(ty)
        }
        _ => false,
    }
}

fn is_c_abi_list_elem(ty: &Type) -> bool {
    match ty {
        Type::Int | Type::Bool | Type::Str => true,
        ty if is_c_abi_scalar_tuple(ty) || is_c_abi_affine_tuple(ty) => true,
        ty if is_c_abi_scalar_struct(ty) || is_c_abi_affine_struct(ty) => true,
        ty if is_c_abi_scalar_vector(ty) => true,
        ty if is_c_abi_scalar_user_enum(ty) || is_c_abi_affine_user_enum(ty) => true,
        Type::List(inner) => is_c_abi_nested_list_elem(inner),
        Type::Option(inner) => {
            if is_c_abi_nested_scalar_option(ty) || is_c_abi_nested_str_option(ty) {
                return true;
            }
            match inner.as_ref() {
                Type::Int | Type::Bool | Type::Str => true,
                Type::Tuple(_) if is_c_abi_tuple_payload(inner.as_ref()) => true,
                Type::Vector { .. } if is_c_abi_scalar_vector_payload(inner.as_ref()) => true,
                Type::List(elem) => is_c_abi_list_elem(elem),
                ty if is_c_abi_struct_payload(ty) => true,
                ty if is_c_abi_mixed_str_result(ty) => true,
                ty if is_c_abi_str_result(ty) => true,
                ty if is_c_abi_option_str_result(ty) => true,
                ty if is_c_abi_scalar_enum_list_payload(ty)
                    && !is_c_abi_pure_scalar_option_chain(ty)
                    && !is_c_abi_nested_str_option(ty) =>
                {
                    true
                }
                _ => false,
            }
        }
        Type::Result(ok, err) => {
            (matches!(ok.as_ref(), Type::Int | Type::Bool)
                && matches!(err.as_ref(), Type::Int | Type::Bool))
                || (matches!(ok.as_ref(), Type::Str) && matches!(err.as_ref(), Type::Str))
                || (matches!(ok.as_ref(), Type::Int | Type::Bool) && err.as_ref() == &Type::Str)
                || (ok.as_ref() == &Type::Str && matches!(err.as_ref(), Type::Int | Type::Bool))
                || (is_c_abi_tuple_payload(ok.as_ref()) && is_c_abi_tuple_payload(err.as_ref()))
                || is_c_abi_struct_result_sides(ok.as_ref(), err.as_ref())
                || (is_c_abi_scalar_vector_payload(ok.as_ref())
                    && is_c_abi_scalar_vector_payload(err.as_ref()))
                || (is_c_abi_scalar_enum_list_payload(ok.as_ref())
                    && is_c_abi_scalar_enum_list_payload(err.as_ref()))
                || is_c_abi_safe_enum_result_composition(ty, ok, err)
                || is_c_abi_option_str_result(ty)
        }
        _ => false,
    }
}

/// Classify one parameter/return type for the C ABI (D016–D104 subset
/// representable in machine IR).
fn c_abi_class(ty: &Type) -> AbiClass {
    match ty {
        Type::Int => AbiClass::Int,
        Type::Bool => AbiClass::Bool,
        Type::Str => AbiClass::Str,
        Type::Unit => AbiClass::None,
        Type::List(inner) if is_c_abi_list_elem(inner) => AbiClass::List,
        Type::Option(inner) => {
            if is_c_abi_option_str_result_option(ty) {
                AbiClass::OptionStrResultOption
            } else if is_c_abi_nested_scalar_option(ty) {
                AbiClass::NestedScalarOption
            } else if is_c_abi_nested_str_option(ty) {
                AbiClass::NestedStrOption
            } else {
                match inner.as_ref() {
                    Type::Int | Type::Bool => AbiClass::ScalarOption,
                    Type::Str => AbiClass::StrOption,
                    Type::List(elem) if is_c_abi_list_elem(elem) => AbiClass::ListOption,
                    Type::Tuple(_) if is_c_abi_tuple_payload(inner) => AbiClass::TupleOption,
                    Type::Struct { .. } if is_c_abi_struct_payload(inner) => AbiClass::StructOption,
                    Type::Vector { .. } if is_c_abi_scalar_vector_payload(inner) => {
                        AbiClass::VectorOption
                    }
                    ty if is_c_abi_mixed_str_result(ty) => AbiClass::MixedResultOption,
                    ty if is_c_abi_str_result(ty) => AbiClass::StrResultOption,
                    ty if is_c_abi_option_str_result(ty) => AbiClass::OptionStrResultOption,
                    ty if is_c_abi_scalar_enum_payload(ty)
                        && !is_c_abi_pure_scalar_option_chain(ty)
                        && !is_c_abi_nested_str_option(ty) =>
                    {
                        AbiClass::EnumOption
                    }
                    _ => AbiClass::Unsupported,
                }
            }
        }
        Type::Result(ok, err) => {
            if matches!(ok.as_ref(), Type::Int | Type::Bool)
                && matches!(err.as_ref(), Type::Int | Type::Bool)
            {
                AbiClass::ScalarResult
            } else if **ok == Type::Str && **err == Type::Str {
                AbiClass::StrResult
            } else if (matches!(ok.as_ref(), Type::Int | Type::Bool) && **err == Type::Str)
                || (**ok == Type::Str && matches!(err.as_ref(), Type::Int | Type::Bool))
            {
                AbiClass::MixedStrResult
            } else if is_c_abi_tuple_payload(ok) && is_c_abi_tuple_payload(err) {
                AbiClass::TupleResult
            } else if is_c_abi_struct_result(ty) {
                AbiClass::StructResult
            } else if is_c_abi_scalar_vector_payload(ok) && is_c_abi_scalar_vector_payload(err) {
                AbiClass::VectorResult
            } else if is_c_abi_option_str_result(ty) {
                AbiClass::OptionStrResult
            } else if is_c_abi_scalar_enum_payload(ok) && is_c_abi_scalar_enum_payload(err) {
                AbiClass::EnumResult
            } else if is_c_abi_safe_enum_result_composition(ty, ok, err) {
                AbiClass::EnumResult
            } else {
                AbiClass::Unsupported
            }
        }
        ty if is_c_abi_scalar_tuple(ty) => AbiClass::ScalarTuple,
        ty if is_c_abi_affine_tuple(ty) => AbiClass::AffineTuple,
        ty if is_c_abi_scalar_struct(ty) => AbiClass::ScalarStruct,
        ty if is_c_abi_affine_struct(ty) => AbiClass::AffineUserStruct,
        ty if is_c_abi_scalar_vector(ty) => AbiClass::ScalarVector,
        ty if is_c_abi_scalar_user_enum(ty) => AbiClass::ScalarUserEnum,
        ty if is_c_abi_affine_user_enum(ty) => AbiClass::AffineUserEnum,
        _ => AbiClass::Unsupported,
    }
}

fn rust_abi_param_class(ty: &Type) -> AbiClass {
    match ty {
        Type::Int => AbiClass::Int,
        Type::Bool => AbiClass::Bool,
        Type::Str => AbiClass::Str,
        _ => AbiClass::Unsupported,
    }
}

fn c_abi_ownership(ty: &Type, is_return: bool) -> AbiOwnership {
    if is_c_abi_affine_struct_payload(ty)
        || is_c_abi_affine_tuple_payload(ty)
        || is_c_abi_affine_user_enum_payload(ty)
    {
        return if is_return {
            AbiOwnership::CallerOwned
        } else {
            AbiOwnership::Owned
        };
    }
    match c_abi_class(ty) {
        AbiClass::Int
        | AbiClass::Bool
        | AbiClass::ScalarOption
        | AbiClass::NestedScalarOption
        | AbiClass::ScalarResult
        | AbiClass::ScalarUserEnum
        | AbiClass::TupleOption
        | AbiClass::TupleResult
        | AbiClass::StructOption
        | AbiClass::StructResult
        | AbiClass::VectorOption
        | AbiClass::VectorResult
        | AbiClass::EnumOption
        | AbiClass::EnumResult
        | AbiClass::ScalarTuple
        | AbiClass::ScalarStruct
        | AbiClass::ScalarVector => AbiOwnership::Copy,
        AbiClass::Str => {
            if is_return {
                AbiOwnership::CallerOwned
            } else {
                AbiOwnership::Borrowed
            }
        }
        AbiClass::List
        | AbiClass::StrOption
        | AbiClass::NestedStrOption
        | AbiClass::ListOption
        | AbiClass::StrResult
        | AbiClass::MixedStrResult
        | AbiClass::MixedResultOption
        | AbiClass::StrResultOption
        | AbiClass::OptionStrResult
        | AbiClass::OptionStrResultOption
        | AbiClass::AffineUserEnum
        | AbiClass::AffineUserStruct
        | AbiClass::AffineTuple => {
            if is_return {
                AbiOwnership::CallerOwned
            } else {
                AbiOwnership::Owned
            }
        }
        AbiClass::None | AbiClass::Unsupported => AbiOwnership::None,
    }
}

/// Virtual register identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct VReg(pub u32);

impl fmt::Display for VReg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "v{}", self.0)
    }
}

pub type BlockId = u32;

/// Call argument passing mode retained from MIR `CallArg`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgMode {
    Value,
    Owned,
    Ref { mutable: bool },
    PlaceRef { mutable: bool },
}

/// Canonical trap description retained from `trap::Trap`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrapSite {
    pub kind: TrapKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    ConstInt(i64),
    ConstBool(bool),
    ConstUnit,
    Copy(VReg),
    Add(VReg, VReg),
    Sub(VReg, VReg),
    Mul(VReg, VReg),
    Div(VReg, VReg),
    Mod(VReg, VReg),
    Neg(VReg),
    Not(VReg),
    Eq(VReg, VReg),
    Ne(VReg, VReg),
    Lt(VReg, VReg),
    Le(VReg, VReg),
    Gt(VReg, VReg),
    Ge(VReg, VReg),
    And(VReg, VReg),
    Or(VReg, VReg),
    ConstStr(String),
    StrConcat(VReg, VReg),
    StrLen(VReg),
    VectorLit {
        elem: VectorElem,
        lanes: u32,
        elems: Vec<VReg>,
    },
    VectorSplat {
        value: VReg,
        elem: VectorElem,
        lanes: u32,
    },
    LaneExtract {
        vector: VReg,
        index: VReg,
        elem: VectorElem,
        lanes: u32,
    },
    LaneInsert {
        vector: VReg,
        index: VReg,
        value: VReg,
        elem: VectorElem,
        lanes: u32,
    },
    VectorBinary {
        op: VectorBinOp,
        lhs: VReg,
        rhs: VReg,
        elem: VectorElem,
        lanes: u32,
    },
    VectorReduceAdd {
        vector: VReg,
        elem: VectorElem,
        lanes: u32,
    },
    AggregateLit {
        ty: Type,
        fields: Vec<VReg>,
    },
    EnumLit {
        ty: Type,
        variant: u32,
        fields: Vec<VReg>,
    },
    FieldGet {
        base: VReg,
        base_ty: Type,
        field: usize,
    },
    ListLit {
        elem: Type,
        elems: Vec<VReg>,
    },
    ListIndex {
        list: VReg,
        index: VReg,
        elem: Type,
    },
    ListLen {
        list: VReg,
        elem: Type,
    },
    Call {
        symbol: String,
        args: Vec<(VReg, ArgMode)>,
        ret_ty: Type,
    },
    Drop(VReg),
}

impl Op {
    /// Checked operations that require an explicit `fallible` edge.
    pub fn trap_kind(&self) -> Option<TrapKind> {
        match self {
            Op::Add(..) => Some(TrapKind::OverflowAdd),
            Op::Sub(..) => Some(TrapKind::OverflowSub),
            Op::Mul(..) => Some(TrapKind::OverflowMul),
            Op::Div(..) => Some(TrapKind::DivByZero),
            Op::Mod(..) => Some(TrapKind::RemByZero),
            Op::Neg(..) => Some(TrapKind::OverflowNeg),
            Op::LaneExtract { .. } | Op::LaneInsert { .. } => Some(TrapKind::LaneOutOfBounds),
            Op::VectorBinary { op, .. } => match op {
                VectorBinOp::Add => Some(TrapKind::OverflowAdd),
                VectorBinOp::Sub => Some(TrapKind::OverflowSub),
                VectorBinOp::Mul => Some(TrapKind::OverflowMul),
                VectorBinOp::Div => Some(TrapKind::DivByZero),
                VectorBinOp::Mod => Some(TrapKind::RemByZero),
                VectorBinOp::And | VectorBinOp::Or => None,
            },
            Op::VectorReduceAdd { .. } => Some(TrapKind::OverflowAdd),
            Op::ListIndex { .. } => Some(TrapKind::IndexOutOfBounds),
            _ => None,
        }
    }

    fn uses(&self, out: &mut Vec<VReg>) {
        match self {
            Op::ConstInt(_) | Op::ConstBool(_) | Op::ConstUnit | Op::ConstStr(_) => {}
            Op::Copy(v) | Op::Neg(v) | Op::Not(v) | Op::Drop(v) | Op::StrLen(v) => out.push(*v),
            Op::VectorSplat { value, .. } => out.push(*value),
            Op::VectorLit { elems, .. } => out.extend(elems.iter().copied()),
            Op::LaneExtract { vector, index, .. } => {
                out.push(*vector);
                out.push(*index);
            }
            Op::LaneInsert {
                vector,
                index,
                value,
                ..
            } => {
                out.push(*vector);
                out.push(*index);
                out.push(*value);
            }
            Op::VectorBinary { lhs, rhs, .. } => {
                out.push(*lhs);
                out.push(*rhs);
            }
            Op::VectorReduceAdd { vector, .. } => out.push(*vector),
            Op::AggregateLit { fields, .. } | Op::EnumLit { fields, .. } => {
                out.extend(fields.iter().copied())
            }
            Op::FieldGet { base, .. } => out.push(*base),
            Op::ListLit { elems, .. } => out.extend(elems.iter().copied()),
            Op::ListIndex { list, index, .. } => {
                out.push(*list);
                out.push(*index);
            }
            Op::ListLen { list, .. } => out.push(*list),
            Op::Add(a, b)
            | Op::Sub(a, b)
            | Op::Mul(a, b)
            | Op::Div(a, b)
            | Op::Mod(a, b)
            | Op::Eq(a, b)
            | Op::Ne(a, b)
            | Op::Lt(a, b)
            | Op::Le(a, b)
            | Op::Gt(a, b)
            | Op::Ge(a, b)
            | Op::And(a, b)
            | Op::Or(a, b)
            | Op::StrConcat(a, b) => {
                out.push(*a);
                out.push(*b);
            }
            Op::Call { args, .. } => out.extend(args.iter().map(|(v, _)| *v)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inst {
    pub result: Option<VReg>,
    pub op: Op,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchArm {
    pub variant: u32,
    pub bindings: Vec<VReg>,
    pub target: BlockId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Terminator {
    Jump(BlockId),
    Branch {
        cond: VReg,
        then_block: BlockId,
        else_block: BlockId,
    },
    Match {
        scrutinee: VReg,
        ty: Type,
        arms: Vec<MatchArm>,
    },
    /// A potentially trapping instruction: normal `next` edge and `trap` edge.
    Fallible {
        next: BlockId,
        trap: BlockId,
    },
    Return(Option<VReg>),
    Trap(Vec<TrapSite>),
}

impl Terminator {
    fn successors(&self) -> Vec<BlockId> {
        match self {
            Terminator::Jump(b) => vec![*b],
            Terminator::Branch {
                then_block,
                else_block,
                ..
            } => vec![*then_block, *else_block],
            Terminator::Match { arms, .. } => arms.iter().map(|arm| arm.target).collect(),
            Terminator::Fallible { next, trap } => vec![*next, *trap],
            Terminator::Return(_) | Terminator::Trap(_) => Vec::new(),
        }
    }

    fn uses(&self, out: &mut Vec<VReg>) {
        match self {
            Terminator::Branch { cond, .. } => out.push(*cond),
            Terminator::Match { scrutinee, .. } => out.push(*scrutinee),
            Terminator::Return(Some(value)) => out.push(*value),
            Terminator::Jump(_)
            | Terminator::Return(None)
            | Terminator::Fallible { .. }
            | Terminator::Trap(_) => {}
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub id: BlockId,
    pub insts: Vec<Inst>,
    pub terminator: Terminator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub symbol: String,
    pub entry: BlockId,
    pub params: Vec<(VReg, Type)>,
    pub ret_ty: Type,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extern {
    pub symbol: String,
    pub params: Vec<Type>,
    pub ret_ty: Type,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub functions: Vec<Function>,
    pub externs: Vec<Extern>,
}

impl Program {
    pub fn print(&self) -> String {
        let mut out = String::new();
        for (index, ext) in self.externs.iter().enumerate() {
            if index > 0 {
                out.push('\n');
            }
            let params: Vec<String> = ext.params.iter().map(|ty| ty.to_string()).collect();
            let _ = writeln!(
                out,
                "extern @{}({}) -> {}",
                ext.symbol,
                params.join(", "),
                ext.ret_ty
            );
        }
        for (index, function) in self.functions.iter().enumerate() {
            if index > 0 || !self.externs.is_empty() {
                out.push('\n');
            }
            out.push_str(&function.print());
        }
        out
    }
}

impl Function {
    pub fn print(&self) -> String {
        let mut out = String::new();
        let params: Vec<String> = self
            .params
            .iter()
            .map(|(vreg, ty)| format!("{vreg}: {ty}"))
            .collect();
        let _ = writeln!(
            out,
            "func @{}() -> {} entry bb{} {{",
            self.symbol, self.ret_ty, self.entry
        );
        out.push_str(&format!("  params: {}\n", params.join(", ")));
        for block in &self.blocks {
            let _ = writeln!(out, "bb{}:", block.id);
            for inst in &block.insts {
                let _ = write!(out, "  ");
                if let Some(result) = inst.result {
                    let _ = write!(out, "{result} = ");
                }
                let _ = write!(out, "{}", format_op(&inst.op));
                if let Some(kind) = inst.op.trap_kind() {
                    let _ = write!(out, "  ; may trap {}", kind.description());
                }
                out.push('\n');
            }
            let line = format_terminator(&block.terminator);
            let _ = writeln!(out, "  {line}");
        }
        out.push_str("}\n");
        out
    }
}

impl Function {
    /// Build the full export/ABI signature for this function under `flavor`
    /// (D275). Returns deterministic diagnostics for unsupported types,
    /// reserved or empty export names, and ABI-only restrictions.
    pub fn export_signature(
        &self,
        flavor: AbiFlavor,
        exported_name: &str,
    ) -> Result<ExportSignature, Vec<String>> {
        let mut errors = Vec::new();
        if exported_name.is_empty() {
            errors.push("export name is empty".to_string());
        }
        if exported_name == "main" {
            errors.push("export name `main` is reserved".to_string());
        }
        if exported_name.starts_with("octo_") {
            errors.push(format!(
                "export name `{exported_name}` uses reserved `octo_` prefix"
            ));
        }
        let mut params = Vec::new();
        for (vreg, ty) in &self.params {
            let (class, ownership) = match flavor {
                AbiFlavor::C => {
                    let class = c_abi_class(ty);
                    if class == AbiClass::Unsupported || class == AbiClass::None {
                        errors.push(format!("parameter {vreg} type `{ty}` has no C-ABI mapping"));
                        continue;
                    }
                    (class, c_abi_ownership(ty, false))
                }
                AbiFlavor::Rust => {
                    let class = rust_abi_param_class(ty);
                    if class == AbiClass::Unsupported {
                        errors.push(format!(
                            "parameter {vreg} type `{ty}` has no Rust-ABI mapping"
                        ));
                        continue;
                    }
                    let ownership = if class == AbiClass::Str {
                        AbiOwnership::Borrowed
                    } else {
                        AbiOwnership::Copy
                    };
                    (class, ownership)
                }
            };
            params.push(ExportParam {
                ty: ty.clone(),
                abi_class: class,
                ownership,
            });
        }
        let (ret_class, ret_ownership) = match flavor {
            AbiFlavor::C => {
                let class = c_abi_class(&self.ret_ty);
                if class == AbiClass::Unsupported {
                    errors.push(format!(
                        "return type `{}` has no C-ABI mapping",
                        self.ret_ty
                    ));
                    (class, AbiOwnership::None)
                } else {
                    (class, c_abi_ownership(&self.ret_ty, true))
                }
            }
            AbiFlavor::Rust => match &self.ret_ty {
                Type::Unit => (AbiClass::None, AbiOwnership::None),
                Type::Int => (AbiClass::Int, AbiOwnership::Copy),
                Type::Bool => (AbiClass::Bool, AbiOwnership::Copy),
                other => {
                    errors.push(format!("return type `{other}` has no Rust-ABI mapping"));
                    (AbiClass::Unsupported, AbiOwnership::None)
                }
            },
        };
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(ExportSignature {
            flavor,
            exported_name: exported_name.to_string(),
            params,
            ret_class,
            ret_ownership,
        })
    }
}

fn format_op(op: &Op) -> String {
    match op {
        Op::ConstInt(value) => format!("const.int {value}"),
        Op::ConstBool(value) => format!("const.bool {value}"),
        Op::ConstUnit => "const.unit".to_string(),
        Op::Copy(v) => format!("copy {v}"),
        Op::Add(a, b) => format!("add.checked {a}, {b}"),
        Op::Sub(a, b) => format!("sub.checked {a}, {b}"),
        Op::Mul(a, b) => format!("mul.checked {a}, {b}"),
        Op::Div(a, b) => format!("div.checked {a}, {b}"),
        Op::Mod(a, b) => format!("mod.checked {a}, {b}"),
        Op::Neg(v) => format!("neg.checked {v}"),
        Op::Not(v) => format!("not {v}"),
        Op::Eq(a, b) => format!("eq {a}, {b}"),
        Op::Ne(a, b) => format!("ne {a}, {b}"),
        Op::Lt(a, b) => format!("lt {a}, {b}"),
        Op::Le(a, b) => format!("le {a}, {b}"),
        Op::Gt(a, b) => format!("gt {a}, {b}"),
        Op::Ge(a, b) => format!("ge {a}, {b}"),
        Op::And(a, b) => format!("and {a}, {b}"),
        Op::Or(a, b) => format!("or {a}, {b}"),
        Op::ConstStr(value) => format!("const.str {value:?}"),
        Op::StrConcat(a, b) => format!("str.concat {a}, {b}"),
        Op::StrLen(v) => format!("str.len {v}"),
        Op::VectorLit { elem, lanes, elems } => {
            let elems: Vec<String> = elems.iter().map(|v| v.to_string()).collect();
            format!("vlit.<{lanes} x {elem}> [{}]", elems.join(", "))
        }
        Op::VectorSplat { value, elem, lanes } => format!("v.splat.<{lanes} x {elem}> {value}"),
        Op::LaneExtract {
            vector,
            index,
            elem,
            lanes,
        } => format!("lane.extract.<{lanes} x {elem}> {vector}, {index}"),
        Op::LaneInsert {
            vector,
            index,
            value,
            elem,
            lanes,
        } => format!("lane.insert.<{lanes} x {elem}> {vector}, {index}, {value}"),
        Op::VectorBinary {
            op,
            lhs,
            rhs,
            elem,
            lanes,
        } => {
            let checked = if matches!(op, VectorBinOp::And | VectorBinOp::Or) {
                ""
            } else {
                ".checked"
            };
            format!("v.{}{checked}.<{lanes} x {elem}> {lhs}, {rhs}", op.as_str())
        }
        Op::VectorReduceAdd {
            vector,
            elem,
            lanes,
        } => format!("v.reduce.add.checked.<{lanes} x {elem}> {vector}"),
        Op::AggregateLit { ty, fields } => {
            let fields: Vec<String> = fields.iter().map(|v| v.to_string()).collect();
            format!("agg.{ty} [{}]", fields.join(", "))
        }
        Op::EnumLit {
            ty,
            variant,
            fields,
        } => {
            let fields: Vec<String> = fields.iter().map(|v| v.to_string()).collect();
            format!("enum.lit.{variant} : {ty} [{}]", fields.join(", "))
        }
        Op::FieldGet {
            base,
            base_ty,
            field,
        } => format!("field.get.{field}.{base_ty} {base}"),
        Op::ListLit { elem, elems } => {
            let elems: Vec<String> = elems.iter().map(|v| v.to_string()).collect();
            format!("list.<{elem}> [{}]", elems.join(", "))
        }
        Op::ListIndex { list, index, elem } => {
            format!("list.index.<{elem}> {list}, {index}")
        }
        Op::ListLen { list, elem } => format!("list.len.<{elem}> {list}"),
        Op::Call {
            symbol,
            args,
            ret_ty,
        } => {
            let args: Vec<String> = args
                .iter()
                .map(|(v, mode)| {
                    let mode = match mode {
                        ArgMode::Value => "value".to_string(),
                        ArgMode::Owned => "owned".to_string(),
                        ArgMode::Ref { mutable } => {
                            if *mutable {
                                "mut ref".to_string()
                            } else {
                                "ref".to_string()
                            }
                        }
                        ArgMode::PlaceRef { mutable } => {
                            if *mutable {
                                "place mut ref".to_string()
                            } else {
                                "place ref".to_string()
                            }
                        }
                    };
                    format!("{v} [{mode}]")
                })
                .collect();
            format!("call @{symbol}({}) -> {ret_ty}", args.join(", "))
        }
        Op::Drop(v) => format!("drop {v}"),
    }
}

fn format_terminator(term: &Terminator) -> String {
    match term {
        Terminator::Jump(target) => format!("jump bb{target}"),
        Terminator::Branch {
            cond,
            then_block,
            else_block,
        } => format!("branch {cond}, bb{then_block}, bb{else_block}"),
        Terminator::Match {
            scrutinee,
            ty,
            arms,
        } => {
            let arms: Vec<String> = arms
                .iter()
                .map(|arm| {
                    let bindings: Vec<String> =
                        arm.bindings.iter().map(|v| v.to_string()).collect();
                    format!(
                        "{}=>[{}] -> bb{}",
                        arm.variant,
                        bindings.join(", "),
                        arm.target
                    )
                })
                .collect();
            format!("match {scrutinee}: {ty} [{}]", arms.join(", "))
        }
        Terminator::Fallible { next, trap } => format!("fallible bb{next}, bb{trap}"),
        Terminator::Return(Some(value)) => format!("ret {value}"),
        Terminator::Return(None) => "ret".to_string(),
        Terminator::Trap(sites) => {
            let sites: Vec<String> = sites
                .iter()
                .map(|site| {
                    format!(
                        "{}@{}:{}:{}",
                        site.kind.description(),
                        site.span.source,
                        site.span.line,
                        site.span.col
                    )
                })
                .collect();
            format!("trap {}", sites.join(", "))
        }
    }
}

impl Program {
    /// Verify every function in deterministic order; returns all findings.
    pub fn verify(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        let mut signatures: BTreeMap<&str, (Vec<Type>, Type)> = BTreeMap::new();
        for ext in &self.externs {
            if signatures
                .insert(&ext.symbol, (ext.params.clone(), ext.ret_ty.clone()))
                .is_some()
            {
                errors.push(format!("duplicate signature `{}`", ext.symbol));
            }
        }
        for function in &self.functions {
            if signatures
                .insert(
                    &function.symbol,
                    (
                        function.params.iter().map(|(_, ty)| ty.clone()).collect(),
                        function.ret_ty.clone(),
                    ),
                )
                .is_some()
            {
                errors.push(format!("duplicate signature `{}`", function.symbol));
            }
        }
        for function in &self.functions {
            verify_function(function, &signatures, &mut errors);
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

#[derive(Clone, Copy)]
enum DefSite {
    Param,
    Inst(BlockId, usize),
    BlockEntry(BlockId),
}

fn verify_function(
    function: &Function,
    signatures: &BTreeMap<&str, (Vec<Type>, Type)>,
    errors: &mut Vec<String>,
) {
    let prefix = &function.symbol;
    if function.blocks.is_empty() {
        errors.push(format!("{prefix}: function has no blocks"));
        return;
    }
    let mut indices: BTreeMap<BlockId, usize> = BTreeMap::new();
    for (index, block) in function.blocks.iter().enumerate() {
        if indices.insert(block.id, index).is_some() {
            errors.push(format!("{prefix}: duplicate block bb{}", block.id));
        }
    }
    if !indices.contains_key(&function.entry) {
        errors.push(format!(
            "{prefix}: entry block bb{} does not exist",
            function.entry
        ));
    }

    // Definitions and def locations (parameters dominate all reachable
    // blocks; match bindings are block-entry definitions of their arm target).
    // Duplicate definitions are rejected immediately.
    let mut defs: BTreeMap<VReg, DefSite> = BTreeMap::new();
    let mut types: BTreeMap<VReg, Type> = function
        .params
        .iter()
        .map(|(vreg, ty)| (*vreg, ty.clone()))
        .collect();
    for (vreg, _) in &function.params {
        if defs.insert(*vreg, DefSite::Param).is_some() {
            errors.push(format!("{prefix}: duplicate definition of {vreg}"));
        }
    }
    for block in &function.blocks {
        for (index, inst) in block.insts.iter().enumerate() {
            if let Some(result) = inst.result {
                if defs
                    .insert(result, DefSite::Inst(block.id, index))
                    .is_some()
                {
                    errors.push(format!("{prefix}: duplicate definition of {result}"));
                }
            }
        }
        if let Terminator::Match { ty, arms, .. } = &block.terminator
            && let Some((_, variants)) = variant_layout(ty)
        {
            for arm in arms {
                if let Some(fields) = variants.get(arm.variant as usize) {
                    for (binding, field_ty) in arm.bindings.iter().zip(fields) {
                        if defs
                            .insert(*binding, DefSite::BlockEntry(arm.target))
                            .is_some()
                        {
                            errors.push(format!("{prefix}: duplicate definition of {binding}"));
                        }
                        types.insert(*binding, field_ty.clone());
                    }
                }
            }
        }
    }
    // Infer result types by fixpoint so cross-block/loop uses and Copy chains
    // resolve independent of block order.
    loop {
        let mut changed = false;
        for block in &function.blocks {
            for inst in &block.insts {
                let Some(result) = inst.result else { continue };
                if types.contains_key(&result) {
                    continue;
                }
                if let Some(ty) = infer_op_type(&inst.op, &types) {
                    types.insert(result, ty);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    // Dominators over reachable blocks from entry (D454 shared solver).
    let reachable = reachable_blocks(function, &indices);
    let successors: Vec<Vec<usize>> = function
        .blocks
        .iter()
        .map(|block| {
            block
                .terminator
                .successors()
                .into_iter()
                .filter_map(|succ| indices.get(&succ).copied())
                .collect()
        })
        .collect();
    let entry_index = indices
        .get(&function.entry)
        .copied()
        .unwrap_or(function.blocks.len());
    let dom_by_index = dataflow::dominators(&successors, entry_index);
    let mut dom: BTreeMap<BlockId, BTreeSet<BlockId>> = BTreeMap::new();
    for (index, block) in function.blocks.iter().enumerate() {
        if !reachable.contains(&block.id) {
            continue;
        }
        let set = dom_by_index[index]
            .iter()
            .map(|id| function.blocks[*id].id)
            .collect();
        dom.insert(block.id, set);
    }

    // Check terminator targets and structure.
    for block in &function.blocks {
        let prefix_block = format!("{prefix}: bb{}", block.id);
        for succ in block.terminator.successors() {
            if !indices.contains_key(&succ) {
                errors.push(format!("{prefix_block}: unknown target bb{succ}"));
            }
        }
        for (index, inst) in block.insts.iter().enumerate() {
            if inst.op.trap_kind().is_some()
                && (index + 1 != block.insts.len()
                    || !matches!(block.terminator, Terminator::Fallible { .. }))
            {
                errors.push(format!(
                    "{prefix_block}: trapping instruction must end a fallible block"
                ));
            }
        }
        match &block.terminator {
            Terminator::Fallible { next, trap } => {
                let last = block.insts.last();
                let kind = last.and_then(|inst| inst.op.trap_kind());
                if last.is_none() || kind.is_none() {
                    errors.push(format!(
                        "{prefix_block}: fallible block must end in a trapping instruction"
                    ));
                }
                if let Some(kind) = kind {
                    match indices.get(trap).map(|i| &function.blocks[*i]) {
                        Some(trap_block) => match &trap_block.terminator {
                            Terminator::Trap(sites) if !sites.is_empty() => {
                                if !sites.iter().any(|site| site.kind == kind) {
                                    errors.push(format!(
                                        "{prefix_block}: trap block bb{trap} lacks a `{}` site",
                                        kind.description()
                                    ));
                                }
                            }
                            _ => errors.push(format!(
                                "{prefix_block}: trap target bb{trap} must terminate in a non-empty trap"
                            )),
                        },
                        None => errors.push(format!("{prefix_block}: unknown trap target bb{trap}")),
                    }
                }
                let _ = next;
            }
            Terminator::Branch { cond, .. } => {
                if types.get(cond) != Some(&Type::Bool) {
                    errors.push(format!(
                        "{prefix_block}: branch condition {cond} is not Bool"
                    ));
                }
            }
            Terminator::Match {
                scrutinee,
                ty,
                arms,
            } => {
                if types.get(scrutinee) != Some(ty) {
                    errors.push(format!(
                        "{prefix_block}: match scrutinee {scrutinee} type mismatch"
                    ));
                }
                if let Some((label, variants)) = variant_layout(ty) {
                    let mut seen = BTreeSet::new();
                    for arm in arms {
                        match variants.get(arm.variant as usize) {
                            None => errors.push(format!(
                                "{prefix_block}: match on {label} has unknown variant {}",
                                arm.variant
                            )),
                            Some(fields) => {
                                if !seen.insert(arm.variant) {
                                    errors.push(format!(
                                        "{prefix_block}: duplicate match arm for variant {}",
                                        arm.variant
                                    ));
                                }
                                if arm.bindings.len() != fields.len() {
                                    errors.push(format!(
                                        "{prefix_block}: match arm {} has {} bindings, expected {}",
                                        arm.variant,
                                        arm.bindings.len(),
                                        fields.len()
                                    ));
                                }
                                for (binding, field_ty) in arm.bindings.iter().zip(fields) {
                                    if types.get(binding) != Some(field_ty) {
                                        errors.push(format!(
                                            "{prefix_block}: match binding {binding} type mismatch"
                                        ));
                                    }
                                }
                            }
                        }
                    }
                    for (index, _) in variants.iter().enumerate() {
                        if !seen.contains(&(index as u32)) {
                            errors.push(format!(
                                "{prefix_block}: match on {label} is missing variant {index}"
                            ));
                        }
                    }
                } else {
                    errors.push(format!(
                        "{prefix_block}: match scrutinee type must be an enum, Option, or Result"
                    ));
                }
            }
            Terminator::Return(value) => match (value, &function.ret_ty) {
                (Some(v), ret_ty) => {
                    if types.get(v) != Some(ret_ty) {
                        errors.push(format!(
                            "{prefix_block}: return value {v} does not match function return type"
                        ));
                    }
                }
                (None, Type::Unit) => {}
                (None, _) => errors.push(format!(
                    "{prefix_block}: missing return value for non-unit function"
                )),
            },
            Terminator::Trap(sites) => {
                if sites.is_empty() {
                    errors.push(format!("{prefix_block}: trap terminator has no sites"));
                }
            }
            Terminator::Jump(_) => {}
        }
        // Dominance-check uses in this block.
        for (index, inst) in block.insts.iter().enumerate() {
            check_uses(
                function,
                block.id,
                index,
                &inst_uses(inst),
                &types,
                &defs,
                &reachable,
                &dom,
                prefix,
                errors,
            );
        }
        let mut term_uses = Vec::new();
        block.terminator.uses(&mut term_uses);
        check_uses(
            function,
            block.id,
            block.insts.len(),
            &term_uses,
            &types,
            &defs,
            &reachable,
            &dom,
            prefix,
            errors,
        );
    }

    // Type-check operators now that all types are available.
    for block in &function.blocks {
        for inst in &block.insts {
            verify_inst_types(inst, block.id, &types, prefix, signatures, errors);
        }
    }
}

fn reachable_blocks(function: &Function, indices: &BTreeMap<BlockId, usize>) -> BTreeSet<BlockId> {
    let mut seen = BTreeSet::new();
    let mut queue = VecDeque::new();
    if indices.contains_key(&function.entry) {
        queue.push_back(function.entry);
        seen.insert(function.entry);
    }
    while let Some(id) = queue.pop_front() {
        let Some(index) = indices.get(&id) else {
            continue;
        };
        for succ in function.blocks[*index].terminator.successors() {
            if indices.contains_key(&succ) && seen.insert(succ) {
                queue.push_back(succ);
            }
        }
    }
    seen
}

fn inst_uses(inst: &Inst) -> Vec<VReg> {
    let mut out = Vec::new();
    inst.op.uses(&mut out);
    out
}

#[allow(clippy::too_many_arguments)]
fn check_uses(
    function: &Function,
    block_id: BlockId,
    use_index: usize,
    uses: &[VReg],
    types: &BTreeMap<VReg, Type>,
    defs: &BTreeMap<VReg, DefSite>,
    reachable: &BTreeSet<BlockId>,
    dom: &BTreeMap<BlockId, BTreeSet<BlockId>>,
    prefix: &str,
    errors: &mut Vec<String>,
) {
    let _ = function;
    for vreg in uses {
        if !types.contains_key(vreg) {
            errors.push(format!("{prefix}: bb{block_id} uses undefined {vreg}"));
            continue;
        }
        let Some(site) = defs.get(vreg) else {
            errors.push(format!("{prefix}: bb{block_id} uses undefined {vreg}"));
            continue;
        };
        if !reachable.contains(&block_id) {
            continue;
        }
        match site {
            DefSite::Param => {}
            DefSite::Inst(def_block, def_index) => {
                if *def_block == block_id {
                    if *def_index >= use_index {
                        errors.push(format!(
                            "{prefix}: bb{block_id} uses {vreg} before its definition"
                        ));
                    }
                } else if !dom
                    .get(&block_id)
                    .map(|set| set.contains(def_block))
                    .unwrap_or(false)
                {
                    errors.push(format!(
                        "{prefix}: bb{block_id} uses {vreg} without a dominating definition"
                    ));
                }
            }
            DefSite::BlockEntry(def_block) => {
                if *def_block != block_id
                    && !dom
                        .get(&block_id)
                        .map(|set| set.contains(def_block))
                        .unwrap_or(false)
                {
                    errors.push(format!(
                        "{prefix}: bb{block_id} uses {vreg} without a dominating definition"
                    ));
                }
            }
        }
    }
}

fn infer_op_type(op: &Op, types: &BTreeMap<VReg, Type>) -> Option<Type> {
    match op {
        Op::ConstInt(_) => Some(Type::Int),
        Op::ConstBool(_) => Some(Type::Bool),
        Op::ConstUnit => Some(Type::Unit),
        Op::Copy(v) => types.get(v).cloned(),
        Op::Add(..) | Op::Sub(..) | Op::Mul(..) | Op::Div(..) | Op::Mod(..) | Op::Neg(..) => {
            Some(Type::Int)
        }
        Op::Not(..)
        | Op::Eq(..)
        | Op::Ne(..)
        | Op::Lt(..)
        | Op::Le(..)
        | Op::Gt(..)
        | Op::Ge(..)
        | Op::And(..)
        | Op::Or(..) => Some(Type::Bool),
        Op::ConstStr(_) | Op::StrConcat(..) => Some(Type::Str),
        Op::StrLen(_) | Op::VectorReduceAdd { .. } => Some(Type::Int),
        Op::VectorLit { elem, lanes, .. }
        | Op::VectorSplat { elem, lanes, .. }
        | Op::LaneInsert { elem, lanes, .. }
        | Op::VectorBinary { elem, lanes, .. } => Some(Type::Vector {
            elem: *elem,
            lanes: *lanes,
        }),
        Op::LaneExtract { elem, .. } => Some(elem.scalar_type()),
        Op::AggregateLit { ty, .. } | Op::EnumLit { ty, .. } => Some(ty.clone()),
        Op::FieldGet { base_ty, field, .. } => match base_ty {
            Type::Tuple(elems) => elems.get(*field).cloned(),
            Type::Struct { fields, .. } => fields.get(*field).cloned(),
            _ => None,
        },
        Op::ListLit { elem, .. } => Some(Type::List(Box::new(elem.clone()))),
        Op::ListIndex { elem, .. } => Some(elem.clone()),
        Op::ListLen { .. } => Some(Type::Int),
        Op::Call { ret_ty, .. } => Some(ret_ty.clone()),
        Op::Drop(_) => None,
    }
}

/// Variant layout for enum-like scrutinees: user enums plus built-in
/// `Option` (0 = Some(inner), 1 = None) and `Result` (0 = Ok(ok), 1 =
/// Err(err)). Returns the diagnostic label and per-variant field types (D282).
fn variant_layout(ty: &Type) -> Option<(String, Vec<Vec<Type>>)> {
    match ty {
        Type::Enum { name, variants } => Some((name.clone(), variants.clone())),
        Type::Option(inner) => Some((ty.to_string(), vec![vec![(**inner).clone()], Vec::new()])),
        Type::Result(ok, err) => Some((
            ty.to_string(),
            vec![vec![(**ok).clone()], vec![(**err).clone()]],
        )),
        _ => None,
    }
}

fn validate_vector_lanes(lanes: u32, location: &str, errors: &mut Vec<String>) {
    if lanes == 0 || lanes > 16 {
        errors.push(format!(
            "{location}: vector lane count {lanes} must be in 1..=16"
        ));
    }
}

fn check_result(
    inst: &Inst,
    expected: Type,
    label: &str,
    location: &str,
    types: &BTreeMap<VReg, Type>,
    errors: &mut Vec<String>,
) {
    match inst.result {
        Some(result) => {
            if types.get(&result) != Some(&expected) {
                errors.push(format!(
                    "{location}: {label} result {result} must be {expected}"
                ));
            }
        }
        None => errors.push(format!("{location}: {label} instruction has no result")),
    }
}

fn verify_inst_types(
    inst: &Inst,
    block_id: BlockId,
    types: &BTreeMap<VReg, Type>,
    prefix: &str,
    signatures: &BTreeMap<&str, (Vec<Type>, Type)>,
    errors: &mut Vec<String>,
) {
    let location = format!("{prefix}: bb{block_id}");
    let require = |vreg: VReg, ty: Type, expected_name: &str, errors: &mut Vec<String>| match types
        .get(&vreg)
    {
        Some(actual) if *actual == ty => true,
        Some(_) => {
            errors.push(format!("{location}: {vreg} must be {expected_name}"));
            false
        }
        None => false,
    };
    match &inst.op {
        Op::ConstInt(_) | Op::ConstBool(_) | Op::ConstUnit => {}
        Op::Copy(v) => {
            if let (Some(result), Some(actual)) = (inst.result, types.get(v)) {
                if types.get(&result) != Some(actual) {
                    errors.push(format!("{location}: copy result type mismatch"));
                }
            }
        }
        Op::Add(a, b) | Op::Sub(a, b) | Op::Mul(a, b) | Op::Div(a, b) | Op::Mod(a, b) => {
            require(*a, Type::Int, "Int", errors);
            require(*b, Type::Int, "Int", errors);
            if let Some(result) = inst.result {
                if types.get(&result) != Some(&Type::Int) {
                    errors.push(format!(
                        "{location}: arithmetic result {result} must be Int"
                    ));
                }
            } else {
                errors.push(format!("{location}: arithmetic instruction has no result"));
            }
        }
        Op::Neg(v) => {
            require(*v, Type::Int, "Int", errors);
            if let Some(result) = inst.result {
                if types.get(&result) != Some(&Type::Int) {
                    errors.push(format!("{location}: neg result {result} must be Int"));
                }
            } else {
                errors.push(format!("{location}: neg instruction has no result"));
            }
        }
        Op::Not(v) => {
            require(*v, Type::Bool, "Bool", errors);
            if let Some(result) = inst.result {
                if types.get(&result) != Some(&Type::Bool) {
                    errors.push(format!("{location}: not result {result} must be Bool"));
                }
            } else {
                errors.push(format!("{location}: not instruction has no result"));
            }
        }
        Op::Eq(a, b) | Op::Ne(a, b) | Op::Lt(a, b) | Op::Le(a, b) | Op::Gt(a, b) | Op::Ge(a, b) => {
            require(*a, Type::Int, "Int", errors);
            require(*b, Type::Int, "Int", errors);
            if let Some(result) = inst.result {
                if types.get(&result) != Some(&Type::Bool) {
                    errors.push(format!(
                        "{location}: comparison result {result} must be Bool"
                    ));
                }
            } else {
                errors.push(format!("{location}: comparison instruction has no result"));
            }
        }
        Op::And(a, b) | Op::Or(a, b) => {
            require(*a, Type::Bool, "Bool", errors);
            require(*b, Type::Bool, "Bool", errors);
            if let Some(result) = inst.result {
                if types.get(&result) != Some(&Type::Bool) {
                    errors.push(format!("{location}: boolean result {result} must be Bool"));
                }
            } else {
                errors.push(format!("{location}: boolean instruction has no result"));
            }
        }
        Op::ConstStr(_) => {}
        Op::StrConcat(a, b) => {
            require(*a, Type::Str, "Str", errors);
            require(*b, Type::Str, "Str", errors);
            check_result(inst, Type::Str, "string concat", &location, types, errors);
        }
        Op::StrLen(v) => {
            require(*v, Type::Str, "Str", errors);
            check_result(inst, Type::Int, "string length", &location, types, errors);
        }
        Op::VectorLit { elem, lanes, elems } => {
            validate_vector_lanes(*lanes, &location, errors);
            if elems.len() != *lanes as usize {
                errors.push(format!(
                    "{location}: vector literal has {} elements, expected {lanes}",
                    elems.len()
                ));
            }
            let element_ty = elem.scalar_type();
            for (index, value) in elems.iter().enumerate() {
                if types.get(value) != Some(&element_ty) {
                    errors.push(format!(
                        "{location}: vector literal element {index} ({value}) must be {element_ty}"
                    ));
                }
            }
            let result_ty = Type::Vector {
                elem: *elem,
                lanes: *lanes,
            };
            check_result(inst, result_ty, "vector literal", &location, types, errors);
        }
        Op::VectorSplat { value, elem, lanes } => {
            validate_vector_lanes(*lanes, &location, errors);
            require(*value, elem.scalar_type(), "vector element", errors);
            let result_ty = Type::Vector {
                elem: *elem,
                lanes: *lanes,
            };
            check_result(inst, result_ty, "vector splat", &location, types, errors);
        }
        Op::LaneExtract {
            vector,
            index,
            elem,
            lanes,
        } => {
            validate_vector_lanes(*lanes, &location, errors);
            let vector_ty = Type::Vector {
                elem: *elem,
                lanes: *lanes,
            };
            if types.get(vector) != Some(&vector_ty) {
                errors.push(format!(
                    "{location}: lane.extract vector {vector} must be {vector_ty}"
                ));
            }
            require(*index, Type::Int, "Int", errors);
            check_result(
                inst,
                elem.scalar_type(),
                "lane extract",
                &location,
                types,
                errors,
            );
        }
        Op::LaneInsert {
            vector,
            index,
            value,
            elem,
            lanes,
        } => {
            validate_vector_lanes(*lanes, &location, errors);
            let vector_ty = Type::Vector {
                elem: *elem,
                lanes: *lanes,
            };
            if types.get(vector) != Some(&vector_ty) {
                errors.push(format!(
                    "{location}: lane.insert vector {vector} must be {vector_ty}"
                ));
            }
            require(*index, Type::Int, "Int", errors);
            require(*value, elem.scalar_type(), "vector element", errors);
            check_result(inst, vector_ty, "lane insert", &location, types, errors);
        }
        Op::VectorBinary {
            op,
            lhs,
            rhs,
            elem,
            lanes,
        } => {
            validate_vector_lanes(*lanes, &location, errors);
            match op {
                VectorBinOp::Add
                | VectorBinOp::Sub
                | VectorBinOp::Mul
                | VectorBinOp::Div
                | VectorBinOp::Mod => {
                    if *elem != VectorElem::Int {
                        errors.push(format!("{location}: vector arithmetic requires Int lanes"));
                    }
                }
                VectorBinOp::And | VectorBinOp::Or => {
                    if *elem != VectorElem::Bool {
                        errors.push(format!("{location}: vector boolean op requires Bool lanes"));
                    }
                }
            }
            let vector_ty = Type::Vector {
                elem: *elem,
                lanes: *lanes,
            };
            if types.get(lhs) != Some(&vector_ty) {
                errors.push(format!(
                    "{location}: vector op lhs {lhs} must be {vector_ty}"
                ));
            }
            if types.get(rhs) != Some(&vector_ty) {
                errors.push(format!(
                    "{location}: vector op rhs {rhs} must be {vector_ty}"
                ));
            }
            check_result(inst, vector_ty, "vector binary", &location, types, errors);
        }
        Op::VectorReduceAdd {
            vector,
            elem,
            lanes,
        } => {
            validate_vector_lanes(*lanes, &location, errors);
            if *elem != VectorElem::Int {
                errors.push(format!("{location}: vector reduce_add requires Int lanes"));
            }
            let vector_ty = Type::Vector {
                elem: *elem,
                lanes: *lanes,
            };
            if types.get(vector) != Some(&vector_ty) {
                errors.push(format!(
                    "{location}: vector reduce_add operand {vector} must be {vector_ty}"
                ));
            }
            check_result(
                inst,
                Type::Int,
                "vector reduce_add",
                &location,
                types,
                errors,
            );
        }
        Op::AggregateLit { ty, fields } => {
            match ty {
                Type::Tuple(elems) => {
                    if elems.len() < 2 {
                        errors.push(format!(
                            "{location}: tuple aggregate requires at least two elements"
                        ));
                    }
                    if fields.len() != elems.len() {
                        errors.push(format!(
                            "{location}: aggregate literal has {} fields, expected {}",
                            fields.len(),
                            elems.len()
                        ));
                    }
                    for (index, (field, expected)) in fields.iter().zip(elems).enumerate() {
                        if types.get(field) != Some(expected) {
                            errors.push(format!(
                                "{location}: aggregate field {index} ({field}) must be {expected}"
                            ));
                        }
                    }
                }
                Type::Struct {
                    name,
                    fields: field_tys,
                } => {
                    if fields.len() != field_tys.len() {
                        errors.push(format!(
                            "{location}: struct {name} literal has {} fields, expected {}",
                            fields.len(),
                            field_tys.len()
                        ));
                    }
                    for (index, (field, expected)) in fields.iter().zip(field_tys).enumerate() {
                        if types.get(field) != Some(expected) {
                            errors.push(format!(
                                "{location}: struct {name} field {index} ({field}) must be {expected}"
                            ));
                        }
                    }
                }
                _ => errors.push(format!(
                    "{location}: aggregate literal type must be Tuple or Struct"
                )),
            }
            check_result(
                inst,
                ty.clone(),
                "aggregate literal",
                &location,
                types,
                errors,
            );
        }
        Op::EnumLit {
            ty,
            variant,
            fields,
        } => {
            if let Some((_, variants)) = variant_layout(ty) {
                match variants.get(*variant as usize) {
                    None => errors.push(format!("{location}: {ty} has no variant {variant}")),
                    Some(expected_fields) => {
                        if fields.len() != expected_fields.len() {
                            errors.push(format!(
                                "{location}: {ty} variant {variant} has {} fields, expected {}",
                                fields.len(),
                                expected_fields.len()
                            ));
                        }
                        for (index, (field, expected)) in
                            fields.iter().zip(expected_fields).enumerate()
                        {
                            if types.get(field) != Some(expected) {
                                errors.push(format!(
                                    "{location}: {ty} field {index} ({field}) must be {expected}"
                                ));
                            }
                        }
                    }
                }
            } else {
                errors.push(format!(
                    "{location}: enum literal type {ty} must be Enum, Option, or Result"
                ));
            }
            check_result(inst, ty.clone(), "enum literal", &location, types, errors);
        }
        Op::FieldGet {
            base,
            base_ty,
            field,
        } => {
            let field_ty = match base_ty {
                Type::Tuple(elems) => elems.get(*field).cloned(),
                Type::Struct { fields, .. } => fields.get(*field).cloned(),
                _ => None,
            };
            match field_ty {
                None => errors.push(format!(
                    "{location}: field.get type {base_ty} has no field {field}"
                )),
                Some(expected) => {
                    if types.get(base) != Some(base_ty) {
                        errors.push(format!(
                            "{location}: field.get base {base} must be {base_ty}"
                        ));
                    }
                    check_result(inst, expected, "field get", &location, types, errors);
                }
            }
        }
        Op::ListLit { elem, elems } => {
            for (index, value) in elems.iter().enumerate() {
                if types.get(value) != Some(elem) {
                    errors.push(format!(
                        "{location}: list literal element {index} ({value}) must be {elem}"
                    ));
                }
            }
            check_result(
                inst,
                Type::List(Box::new(elem.clone())),
                "list literal",
                &location,
                types,
                errors,
            );
        }
        Op::ListIndex { list, index, elem } => {
            let list_ty = Type::List(Box::new(elem.clone()));
            if types.get(list) != Some(&list_ty) {
                errors.push(format!(
                    "{location}: list.index operand {list} must be {list_ty}"
                ));
            }
            require(*index, Type::Int, "Int", errors);
            check_result(inst, elem.clone(), "list index", &location, types, errors);
        }
        Op::ListLen { list, elem } => {
            let list_ty = Type::List(Box::new(elem.clone()));
            if types.get(list) != Some(&list_ty) {
                errors.push(format!(
                    "{location}: list.len operand {list} must be {list_ty}"
                ));
            }
            check_result(inst, Type::Int, "list len", &location, types, errors);
        }
        Op::Call {
            symbol,
            args,
            ret_ty,
        } => {
            if let Some((params, _)) = signatures.get(symbol.as_str()) {
                if params.len() != args.len() {
                    errors.push(format!(
                        "{location}: call @{symbol} has {} arguments, expected {}",
                        args.len(),
                        params.len()
                    ));
                } else {
                    for ((vreg, _mode), param_ty) in args.iter().zip(params) {
                        if types.get(vreg) != Some(param_ty) {
                            errors.push(format!(
                                "{location}: call @{symbol} argument {vreg} type mismatch"
                            ));
                        }
                    }
                }
            }
            match inst.result {
                Some(result) if ret_ty != &Type::Unit => {
                    if types.get(&result) != Some(ret_ty) {
                        errors.push(format!("{location}: call result {result} type mismatch"));
                    }
                }
                Some(result) if ret_ty == &Type::Unit => {
                    errors.push(format!(
                        "{location}: unit call @{symbol} must not define {result}"
                    ));
                }
                None if ret_ty != &Type::Unit => {
                    errors.push(format!(
                        "{location}: call @{symbol} returns {ret_ty} but has no result"
                    ));
                }
                None | Some(_) => {}
            }
        }
        Op::Drop(v) => {
            if !types.contains_key(v) {
                errors.push(format!("{location}: drop of undefined {v}"));
            }
            if inst.result.is_some() {
                errors.push(format!("{location}: drop must not define a result"));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trap_site(line: u32) -> TrapSite {
        TrapSite {
            kind: TrapKind::OverflowAdd,
            span: Span::new(line, 1),
        }
    }

    fn sample_program() -> Program {
        let function = Function {
            symbol: "sample".to_string(),
            entry: 0,
            params: vec![(VReg(0), Type::Int), (VReg(1), Type::Int)],
            ret_ty: Type::Int,
            blocks: vec![
                Block {
                    id: 0,
                    insts: vec![Inst {
                        result: Some(VReg(2)),
                        op: Op::Add(VReg(0), VReg(1)),
                    }],
                    terminator: Terminator::Fallible { next: 1, trap: 2 },
                },
                Block {
                    id: 1,
                    insts: vec![],
                    terminator: Terminator::Return(Some(VReg(2))),
                },
                Block {
                    id: 2,
                    insts: vec![],
                    terminator: Terminator::Trap(vec![trap_site(1)]),
                },
            ],
        };
        Program {
            functions: vec![function],
            externs: vec![Extern {
                symbol: "octo_print_int".to_string(),
                params: vec![Type::Int],
                ret_ty: Type::Unit,
            }],
        }
    }

    #[test]
    fn machine_ir_prints_deterministically_and_verifies() {
        let program = sample_program();
        program.verify().expect("valid scalar machine IR");
        let first = program.print();
        let second = program.print();
        assert_eq!(first, second);
        assert!(first.contains("extern @octo_print_int(i64) -> unit"));
        assert!(first.contains("func @sample() -> i64 entry bb0 {"));
        assert!(first.contains("v2 = add.checked v0, v1"));
        assert!(first.contains("fallible bb1, bb2"));
        assert!(first.contains("trap integer overflow in `+`@0:1:1"));
    }

    #[test]
    fn machine_ir_rejects_use_without_dominating_definition() {
        let mut program = sample_program();
        program.functions[0].blocks[1].terminator = Terminator::Return(Some(VReg(3)));
        let errors = program.verify().expect_err("undefined vreg must fail");
        assert!(errors.iter().any(|e| e.contains("uses undefined v3")));
    }

    #[test]
    fn machine_ir_rejects_duplicate_defs_and_blocks() {
        let mut program = sample_program();
        program.functions[0].blocks[0].insts.push(Inst {
            result: Some(VReg(0)),
            op: Op::ConstInt(1),
        });
        program.functions[0].blocks.push(Block {
            id: 1,
            insts: vec![],
            terminator: Terminator::Return(None),
        });
        let errors = program
            .verify()
            .expect_err("duplicate defs/blocks must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("duplicate definition of v0"))
        );
        assert!(errors.iter().any(|e| e.contains("duplicate block bb1")));
    }

    #[test]
    fn machine_ir_rejects_fallible_without_trapping_op_or_site() {
        let mut program = sample_program();
        program.functions[0].blocks[0].insts[0].op = Op::Copy(VReg(0));
        let errors = program.verify().expect_err("fallible copy must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("fallible block must end in a trapping instruction"))
        );

        let mut program = sample_program();
        program.functions[0].blocks[2].terminator = Terminator::Trap(vec![TrapSite {
            kind: TrapKind::OverflowSub,
            span: Span::new(1, 1),
        }]);
        let errors = program
            .verify()
            .expect_err("mismatched trap site must fail");
        assert!(errors.iter().any(|e| e.contains("lacks a")));

        let mut program = sample_program();
        program.functions[0].blocks[0].terminator = Terminator::Jump(1);
        let errors = program
            .verify()
            .expect_err("trapping op outside fallible block must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("trapping instruction must end a fallible block"))
        );
    }

    #[test]
    fn machine_ir_rejects_branch_type_mismatch() {
        let mut program = sample_program();
        program.functions[0].blocks[0].terminator = Terminator::Branch {
            cond: VReg(0),
            then_block: 1,
            else_block: 2,
        };
        let errors = program
            .verify()
            .expect_err("Int branch condition must fail");
        assert!(errors.iter().any(|e| e.contains("is not Bool")));
    }

    fn vector_program() -> Program {
        Program {
            functions: vec![Function {
                symbol: "vectors".to_string(),
                entry: 0,
                params: vec![],
                ret_ty: Type::Int,
                blocks: vec![
                    Block {
                        id: 0,
                        insts: vec![
                            Inst {
                                result: Some(VReg(0)),
                                op: Op::ConstInt(1),
                            },
                            Inst {
                                result: Some(VReg(1)),
                                op: Op::ConstInt(2),
                            },
                            Inst {
                                result: Some(VReg(2)),
                                op: Op::ConstInt(3),
                            },
                            Inst {
                                result: Some(VReg(3)),
                                op: Op::ConstInt(4),
                            },
                            Inst {
                                result: Some(VReg(4)),
                                op: Op::VectorLit {
                                    elem: VectorElem::Int,
                                    lanes: 4,
                                    elems: vec![VReg(0), VReg(1), VReg(2), VReg(3)],
                                },
                            },
                            Inst {
                                result: Some(VReg(5)),
                                op: Op::ConstInt(2),
                            },
                            Inst {
                                result: Some(VReg(6)),
                                op: Op::VectorSplat {
                                    value: VReg(5),
                                    elem: VectorElem::Int,
                                    lanes: 4,
                                },
                            },
                            Inst {
                                result: Some(VReg(7)),
                                op: Op::VectorBinary {
                                    op: VectorBinOp::Add,
                                    lhs: VReg(4),
                                    rhs: VReg(6),
                                    elem: VectorElem::Int,
                                    lanes: 4,
                                },
                            },
                        ],
                        terminator: Terminator::Fallible { next: 1, trap: 3 },
                    },
                    Block {
                        id: 1,
                        insts: vec![
                            Inst {
                                result: Some(VReg(8)),
                                op: Op::ConstInt(1),
                            },
                            Inst {
                                result: Some(VReg(9)),
                                op: Op::LaneExtract {
                                    vector: VReg(7),
                                    index: VReg(8),
                                    elem: VectorElem::Int,
                                    lanes: 4,
                                },
                            },
                        ],
                        terminator: Terminator::Fallible { next: 2, trap: 3 },
                    },
                    Block {
                        id: 2,
                        insts: vec![Inst {
                            result: Some(VReg(10)),
                            op: Op::LaneInsert {
                                vector: VReg(7),
                                index: VReg(8),
                                value: VReg(9),
                                elem: VectorElem::Int,
                                lanes: 4,
                            },
                        }],
                        terminator: Terminator::Fallible { next: 4, trap: 3 },
                    },
                    Block {
                        id: 3,
                        insts: vec![],
                        terminator: Terminator::Trap(vec![
                            TrapSite {
                                kind: TrapKind::OverflowAdd,
                                span: Span::new(1, 1),
                            },
                            TrapSite {
                                kind: TrapKind::LaneOutOfBounds,
                                span: Span::new(2, 1),
                            },
                        ]),
                    },
                    Block {
                        id: 4,
                        insts: vec![Inst {
                            result: Some(VReg(11)),
                            op: Op::VectorReduceAdd {
                                vector: VReg(10),
                                elem: VectorElem::Int,
                                lanes: 4,
                            },
                        }],
                        terminator: Terminator::Fallible { next: 5, trap: 3 },
                    },
                    Block {
                        id: 5,
                        insts: vec![],
                        terminator: Terminator::Return(Some(VReg(11))),
                    },
                ],
            }],
            externs: vec![],
        }
    }

    #[test]
    fn machine_ir_verifies_vector_ops() {
        let program = vector_program();
        program.verify().expect("valid vector machine IR");
        let printed = program.print();
        assert!(printed.contains("v4 = vlit.<4 x i64> [v0, v1, v2, v3]"));
        assert!(printed.contains("v6 = v.splat.<4 x i64> v5"));
        assert!(printed.contains("v7 = v.add.checked.<4 x i64> v4, v6"));
        assert!(printed.contains("v9 = lane.extract.<4 x i64> v7, v8"));
        assert!(printed.contains("v10 = lane.insert.<4 x i64> v7, v8, v9"));
        assert!(printed.contains("v11 = v.reduce.add.checked.<4 x i64> v10"));
        assert!(printed.contains("vector lane index out of bounds@0:2:1"));
        assert!(printed.contains("v7 = v.add.checked"));
        assert!(printed.contains("; may trap integer overflow in `+`"));
    }

    #[test]
    fn machine_ir_verifies_string_ops() {
        let program = Program {
            functions: vec![Function {
                symbol: "strings".to_string(),
                entry: 0,
                params: vec![],
                ret_ty: Type::Int,
                blocks: vec![Block {
                    id: 0,
                    insts: vec![
                        Inst {
                            result: Some(VReg(0)),
                            op: Op::ConstStr("hi".to_string()),
                        },
                        Inst {
                            result: Some(VReg(1)),
                            op: Op::ConstStr("!".to_string()),
                        },
                        Inst {
                            result: Some(VReg(2)),
                            op: Op::StrConcat(VReg(0), VReg(1)),
                        },
                        Inst {
                            result: Some(VReg(3)),
                            op: Op::StrLen(VReg(2)),
                        },
                    ],
                    terminator: Terminator::Return(Some(VReg(3))),
                }],
            }],
            externs: vec![],
        };
        program.verify().expect("valid string machine IR");
        let printed = program.print();
        assert!(printed.contains("v0 = const.str \"hi\""));
        assert!(printed.contains("v2 = str.concat v0, v1"));
        assert!(printed.contains("v3 = str.len v2"));
        let mut bad = program.clone();
        bad.functions[0].blocks[0].insts[2].op = Op::StrConcat(VReg(0), VReg(3));
        let errors = bad
            .verify()
            .expect_err("string concat with Int operand must fail");
        assert!(errors.iter().any(|e| e.contains("v3 must be Str")));
    }

    #[test]
    fn machine_ir_rejects_invalid_vector_types_and_lanes() {
        let mut bad = vector_program();
        bad.functions[0].blocks[0].insts[4].op = Op::VectorLit {
            elem: VectorElem::Int,
            lanes: 4,
            elems: vec![VReg(0), VReg(1), VReg(2)],
        };
        let errors = bad.verify().expect_err("short vector literal must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("vector literal has 3 elements, expected 4"))
        );

        let mut bad = vector_program();
        bad.functions[0].blocks[0].insts[6].op = Op::VectorSplat {
            value: VReg(5),
            elem: VectorElem::Int,
            lanes: 0,
        };
        let errors = bad.verify().expect_err("zero vector lanes must fail");
        assert!(errors.iter().any(|e| e.contains("must be in 1..=16")));

        let mut bad = vector_program();
        bad.functions[0].blocks[0].insts[7].op = Op::VectorBinary {
            op: VectorBinOp::And,
            lhs: VReg(4),
            rhs: VReg(6),
            elem: VectorElem::Int,
            lanes: 4,
        };
        let errors = bad.verify().expect_err("Int vector and must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("vector boolean op requires Bool lanes"))
        );

        let mut bad = vector_program();
        bad.functions[0].blocks[4].insts[0].op = Op::VectorReduceAdd {
            vector: VReg(10),
            elem: VectorElem::Bool,
            lanes: 4,
        };
        let errors = bad.verify().expect_err("Bool vector reduce_add must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("vector reduce_add requires Int lanes"))
        );

        let mut bad = vector_program();
        bad.functions[0].blocks[0].insts[6].op = Op::VectorSplat {
            value: VReg(9),
            elem: VectorElem::Int,
            lanes: 4,
        };
        let errors = bad.verify().expect_err("splat from lane-int mismatch");
        assert!(!errors.is_empty());
    }

    #[test]
    fn machine_ir_vector_lane_trap_site_matching() {
        let mut program = vector_program();
        program.functions[0].blocks[3].terminator = Terminator::Trap(vec![trap_site(1)]);
        let errors = program
            .verify()
            .expect_err("missing lane bounds trap site must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("vector lane index out of bounds"))
        );

        let mut bad = vector_program();
        bad.functions[0].blocks[1].insts[1].op = Op::LaneExtract {
            vector: VReg(7),
            index: VReg(8),
            elem: VectorElem::Int,
            lanes: 2,
        };
        let errors = bad
            .verify()
            .expect_err("lane extract lane-count mismatch must fail");
        assert!(errors.iter().any(|e| e.contains("lane.extract vector v7")));
    }

    #[test]
    fn machine_ir_verifies_aggregates_enums_and_match() {
        let point_ty = Type::Struct {
            name: "Point".to_string(),
            fields: vec![Type::Int, Type::Int],
        };
        let shape_ty = Type::Enum {
            name: "Shape".to_string(),
            variants: vec![vec![Type::Int], vec![]],
        };
        let program = Program {
            functions: vec![Function {
                symbol: "shapes".to_string(),
                entry: 0,
                params: vec![(VReg(0), Type::Int), (VReg(1), Type::Int)],
                ret_ty: Type::Int,
                blocks: vec![
                    Block {
                        id: 0,
                        insts: vec![
                            Inst {
                                result: Some(VReg(2)),
                                op: Op::AggregateLit {
                                    ty: point_ty.clone(),
                                    fields: vec![VReg(0), VReg(1)],
                                },
                            },
                            Inst {
                                result: Some(VReg(3)),
                                op: Op::FieldGet {
                                    base: VReg(2),
                                    base_ty: point_ty.clone(),
                                    field: 1,
                                },
                            },
                            Inst {
                                result: Some(VReg(4)),
                                op: Op::EnumLit {
                                    ty: shape_ty.clone(),
                                    variant: 0,
                                    fields: vec![VReg(3)],
                                },
                            },
                        ],
                        terminator: Terminator::Match {
                            scrutinee: VReg(4),
                            ty: shape_ty.clone(),
                            arms: vec![
                                MatchArm {
                                    variant: 0,
                                    bindings: vec![VReg(5)],
                                    target: 1,
                                },
                                MatchArm {
                                    variant: 1,
                                    bindings: vec![],
                                    target: 2,
                                },
                            ],
                        },
                    },
                    Block {
                        id: 1,
                        insts: vec![Inst {
                            result: Some(VReg(6)),
                            op: Op::Copy(VReg(5)),
                        }],
                        terminator: Terminator::Return(Some(VReg(6))),
                    },
                    Block {
                        id: 2,
                        insts: vec![Inst {
                            result: Some(VReg(7)),
                            op: Op::ConstInt(0),
                        }],
                        terminator: Terminator::Return(Some(VReg(7))),
                    },
                ],
            }],
            externs: vec![],
        };
        program
            .verify()
            .expect("valid aggregate/enum/match machine IR");
        let printed = program.print();
        assert!(printed.contains("v2 = agg.struct Point{i64, i64} [v0, v1]"));
        assert!(printed.contains("v3 = field.get.1.struct Point{i64, i64} v2"));
        assert!(printed.contains("v4 = enum.lit.0 : enum Shape{0:[i64]|1:[]} [v3]"));
        assert!(
            printed.contains("match v4: enum Shape{0:[i64]|1:[]} [0=>[v5] -> bb1, 1=>[] -> bb2]")
        );

        let mut bad = program.clone();
        if let Terminator::Match { arms, .. } = &mut bad.functions[0].blocks[0].terminator {
            arms.pop();
        }
        let errors = bad.verify().expect_err("missing match arm must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("match on Shape is missing variant 1"))
        );

        let mut bad = program.clone();
        bad.functions[0].blocks[0].insts[1].op = Op::FieldGet {
            base: VReg(2),
            base_ty: point_ty,
            field: 5,
        };
        let errors = bad.verify().expect_err("out-of-range field must fail");
        assert!(errors.iter().any(|e| e.contains("has no field 5")));

        let mut bad = program.clone();
        bad.functions[0].blocks[0].insts[2].op = Op::EnumLit {
            ty: shape_ty,
            variant: 2,
            fields: vec![VReg(3)],
        };
        let errors = bad.verify().expect_err("unknown enum variant must fail");
        assert!(errors.iter().any(|e| e.contains("has no variant 2")));

        let mut bad = program;
        bad.functions[0].blocks[2].insts[0].op = Op::Copy(VReg(5));
        let errors = bad
            .verify()
            .expect_err("match binding outside its arm must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("without a dominating definition"))
        );
    }

    #[test]
    fn machine_ir_verifies_lists_and_place_ref_calls() {
        let int_list = Type::List(Box::new(Type::Int));
        let program = Program {
            functions: vec![Function {
                symbol: "lists".to_string(),
                entry: 0,
                params: vec![],
                ret_ty: Type::Int,
                blocks: vec![
                    Block {
                        id: 0,
                        insts: vec![
                            Inst {
                                result: Some(VReg(0)),
                                op: Op::ConstInt(1),
                            },
                            Inst {
                                result: Some(VReg(1)),
                                op: Op::ConstInt(2),
                            },
                            Inst {
                                result: Some(VReg(2)),
                                op: Op::ListLit {
                                    elem: Type::Int,
                                    elems: vec![VReg(0), VReg(1)],
                                },
                            },
                            Inst {
                                result: Some(VReg(3)),
                                op: Op::ConstInt(0),
                            },
                            Inst {
                                result: Some(VReg(4)),
                                op: Op::ListIndex {
                                    list: VReg(2),
                                    index: VReg(3),
                                    elem: Type::Int,
                                },
                            },
                        ],
                        terminator: Terminator::Fallible { next: 1, trap: 2 },
                    },
                    Block {
                        id: 1,
                        insts: vec![
                            Inst {
                                result: Some(VReg(5)),
                                op: Op::ListLen {
                                    list: VReg(2),
                                    elem: Type::Int,
                                },
                            },
                            Inst {
                                result: None,
                                op: Op::Call {
                                    symbol: "consume".to_string(),
                                    args: vec![
                                        (VReg(2), ArgMode::Value),
                                        (VReg(4), ArgMode::PlaceRef { mutable: true }),
                                    ],
                                    ret_ty: Type::Unit,
                                },
                            },
                        ],
                        terminator: Terminator::Return(Some(VReg(5))),
                    },
                    Block {
                        id: 2,
                        insts: vec![],
                        terminator: Terminator::Trap(vec![TrapSite {
                            kind: TrapKind::IndexOutOfBounds,
                            span: Span::new(3, 1),
                        }]),
                    },
                ],
            }],
            externs: vec![Extern {
                symbol: "consume".to_string(),
                params: vec![int_list, Type::Int],
                ret_ty: Type::Unit,
            }],
        };
        program.verify().expect("valid list/place-ref machine IR");
        let printed = program.print();
        assert!(printed.contains("v2 = list.<i64> [v0, v1]"));
        assert!(printed.contains("v4 = list.index.<i64> v2, v3"));
        assert!(printed.contains("v5 = list.len.<i64> v2"));
        assert!(printed.contains("v2 [value], v4 [place mut ref]"));
        assert!(printed.contains("list index out of bounds@0:3:1"));

        let mut bad = program.clone();
        bad.functions[0].blocks[0].insts[3].op = Op::ConstBool(true);
        let errors = bad.verify().expect_err("Bool list index must fail");
        assert!(errors.iter().any(|e| e.contains("v3 must be Int")));

        let mut bad = program.clone();
        bad.functions[0].blocks[0].insts[2].op = Op::ListLit {
            elem: Type::Bool,
            elems: vec![VReg(0), VReg(1)],
        };
        let errors = bad.verify().expect_err("list element mismatch must fail");
        assert!(errors.iter().any(|e| e.contains("list literal element 0")));

        let mut bad = program;
        bad.functions[0].blocks[1].insts[1].op = Op::Call {
            symbol: "consume".to_string(),
            args: vec![
                (VReg(2), ArgMode::Value),
                (VReg(2), ArgMode::PlaceRef { mutable: true }),
            ],
            ret_ty: Type::Unit,
        };
        let errors = bad
            .verify()
            .expect_err("call argument type mismatch must fail");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("argument v2 type mismatch"))
        );
    }

    #[test]
    fn machine_ir_verifies_typed_call_and_unit_return() {
        let program = Program {
            functions: vec![Function {
                symbol: "main".to_string(),
                entry: 0,
                params: vec![],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: vec![
                        Inst {
                            result: Some(VReg(0)),
                            op: Op::ConstInt(7),
                        },
                        Inst {
                            result: None,
                            op: Op::Call {
                                symbol: "octo_print_int".to_string(),
                                args: vec![(VReg(0), ArgMode::Value)],
                                ret_ty: Type::Unit,
                            },
                        },
                    ],
                    terminator: Terminator::Return(None),
                }],
            }],
            externs: vec![Extern {
                symbol: "octo_print_int".to_string(),
                params: vec![Type::Int],
                ret_ty: Type::Unit,
            }],
        };
        program.verify().expect("typed call should verify");
        let printed = program.print();
        assert!(printed.contains("v0 [value]"));
        let mut bad = program.clone();
        bad.functions[0].blocks[0].insts[1].op = Op::Call {
            symbol: "octo_print_int".to_string(),
            args: vec![(VReg(9), ArgMode::Value)],
            ret_ty: Type::Unit,
        };
        assert!(bad.verify().is_err());
    }

    #[test]
    fn classifies_export_abi_signatures() {
        let function = Function {
            symbol: "octo_fn_export_me".to_string(),
            entry: 0,
            params: vec![
                (VReg(0), Type::Int),
                (VReg(1), Type::Bool),
                (VReg(2), Type::Str),
                (VReg(3), Type::List(Box::new(Type::Int))),
            ],
            ret_ty: Type::Str,
            blocks: vec![Block {
                id: 0,
                insts: vec![Inst {
                    result: Some(VReg(4)),
                    op: Op::ConstStr("ok".to_string()),
                }],
                terminator: Terminator::Return(Some(VReg(4))),
            }],
        };
        let c = function
            .export_signature(AbiFlavor::C, "export_me")
            .expect("C signature");
        assert_eq!(
            c.render(),
            "export export_me abi=C params=[i64:int/copy, i1:bool/copy, str:str/borrowed, list<i64>:list/owned] ret=str/caller-owned"
        );
        assert_eq!(c.params[2].ownership, AbiOwnership::Borrowed);
        assert_eq!(c.ret_ownership, AbiOwnership::CallerOwned);

        let rust = function
            .export_signature(AbiFlavor::Rust, "export_me")
            .expect_err("Rust ABI rejects list parameter and Str return");
        assert!(rust.iter().any(|error| error.contains("list<i64>")));
        assert!(rust.iter().any(|error| error.contains("return type `str`")));

        let rust_ok = Function {
            symbol: "octo_fn_rust_me".to_string(),
            entry: 0,
            params: vec![(VReg(0), Type::Int), (VReg(1), Type::Str)],
            ret_ty: Type::Bool,
            blocks: vec![Block {
                id: 0,
                insts: vec![Inst {
                    result: Some(VReg(2)),
                    op: Op::ConstBool(true),
                }],
                terminator: Terminator::Return(Some(VReg(2))),
            }],
        };
        let rust = rust_ok
            .export_signature(AbiFlavor::Rust, "rust_me")
            .expect("Rust signature");
        assert_eq!(
            rust.render(),
            "export rust_me abi=Rust params=[i64:int/copy, str:str/borrowed] ret=bool/copy"
        );

        let bad = function
            .export_signature(AbiFlavor::C, "octo_bad")
            .expect_err("reserved prefix rejected");
        assert!(bad.iter().any(|error| error.contains("octo_")));
        let unit_param = Function {
            symbol: "octo_fn_bad".to_string(),
            entry: 0,
            params: vec![(VReg(0), Type::Unit)],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let bad = unit_param
            .export_signature(AbiFlavor::C, "bad")
            .expect_err("unit parameter rejected");
        assert!(bad.iter().any(|error| error.contains("unit")));

        let list_of_list = Function {
            symbol: "octo_fn_nested".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::List(Box::new(Type::Bool)))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested = list_of_list
            .export_signature(AbiFlavor::C, "nested")
            .expect("nested list C signature");
        assert_eq!(nested.ret_class, AbiClass::None);
        assert_eq!(nested.ret_ownership, AbiOwnership::None);

        let enum_list = Function {
            symbol: "octo_fn_enum_rows".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Enum {
                    name: "Shape".to_string(),
                    variants: vec![vec![], vec![Type::Int], vec![Type::Bool]],
                })),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let enum_rows = enum_list
            .export_signature(AbiFlavor::C, "enum_rows")
            .expect("scalar user enum list C signature");
        assert_eq!(enum_rows.params[0].abi_class, AbiClass::List);
        assert_eq!(enum_rows.params[0].ownership, AbiOwnership::Owned);
        // D346: affine-payload user-enum list elements are accepted.
        let affine_enum_list = Function {
            symbol: "octo_fn_affine_enum_rows".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Enum {
                    name: "Msg".to_string(),
                    variants: vec![vec![Type::Str], vec![]],
                })),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let affine_rows = affine_enum_list
            .export_signature(AbiFlavor::C, "affine_enum_rows")
            .expect("affine user enum list C signature");
        assert_eq!(affine_rows.params[0].abi_class, AbiClass::List);
        assert_eq!(affine_rows.params[0].ownership, AbiOwnership::Owned);
        let bad_enum_list = Function {
            symbol: "octo_fn_bad_enum_rows".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Enum {
                    name: "Nested".to_string(),
                    variants: vec![vec![Type::List(Box::new(Type::Str))], vec![]],
                })),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_enum_list
                .export_signature(AbiFlavor::C, "bad_enum_rows")
                .is_err()
        );

        // D344: standalone scalar-payload user-enum values are copy values.
        let enum_value = Function {
            symbol: "octo_fn_enum_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Enum {
                    name: "Shape".to_string(),
                    variants: vec![vec![], vec![Type::Int], vec![Type::Bool]],
                },
            )],
            ret_ty: Type::Enum {
                name: "Shape".to_string(),
                variants: vec![vec![], vec![Type::Int], vec![Type::Bool]],
            },
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let enum_value_sig = enum_value
            .export_signature(AbiFlavor::C, "enum_value")
            .expect("standalone scalar user enum C signature");
        assert_eq!(enum_value_sig.params[0].abi_class, AbiClass::ScalarUserEnum);
        assert_eq!(enum_value_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(enum_value_sig.ret_class, AbiClass::ScalarUserEnum);
        assert_eq!(enum_value_sig.ret_ownership, AbiOwnership::Copy);
        // D418/D419: multi-field scalar user-enum values, list elements, and
        // Option/Result payloads/rows are copy values.
        let wide_enum = Type::Enum {
            name: "Wide".to_string(),
            variants: vec![
                vec![],
                vec![Type::Int, Type::Bool],
                vec![Type::Bool, Type::Int, Type::Int],
            ],
        };
        let wide_enum_value = Function {
            symbol: "octo_fn_wide_enum_value".to_string(),
            entry: 0,
            params: vec![(VReg(0), wide_enum.clone())],
            ret_ty: wide_enum.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let wide_enum_sig = wide_enum_value
            .export_signature(AbiFlavor::C, "wide_enum_value")
            .expect("wide scalar user enum C signature");
        assert_eq!(wide_enum_sig.params[0].abi_class, AbiClass::ScalarUserEnum);
        assert_eq!(wide_enum_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(wide_enum_sig.ret_class, AbiClass::ScalarUserEnum);
        let wide_enum_list = Function {
            symbol: "octo_fn_wide_enum_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), Type::List(Box::new(wide_enum.clone())))],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert_eq!(
            wide_enum_list
                .export_signature(AbiFlavor::C, "wide_enum_list")
                .expect("wide scalar user enum list C signature")
                .params[0]
                .abi_class,
            AbiClass::List
        );
        for payload_ty in [
            Type::Option(Box::new(wide_enum.clone())),
            Type::Result(Box::new(wide_enum.clone()), Box::new(wide_enum.clone())),
            Type::List(Box::new(Type::Option(Box::new(wide_enum.clone())))),
            Type::List(Box::new(Type::Result(
                Box::new(wide_enum.clone()),
                Box::new(wide_enum.clone()),
            ))),
        ] {
            let good = Function {
                symbol: "octo_fn_wide_enum_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), payload_ty.clone())],
                ret_ty: payload_ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = good
                .export_signature(AbiFlavor::C, "wide_enum_payload")
                .expect("wide scalar user enum payload/row C signature");
            if matches!(payload_ty, Type::List(_)) {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            } else {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
                assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
            }
        }
        // D436: scalar user enums with nested scalar struct/tuple/vector
        // fields keep the ScalarUserEnum class and copy ownership across
        // values, list rows, and Option/Result payloads.
        let width_struct = Type::Struct {
            name: "Width".to_string(),
            fields: vec![
                Type::Tuple(vec![Type::Int, Type::Bool]),
                Type::Vector {
                    elem: VectorElem::Int,
                    lanes: 3,
                },
            ],
        };
        let nested_scalar_enum = Type::Enum {
            name: "Nested".to_string(),
            variants: vec![
                vec![],
                vec![
                    Type::Struct {
                        name: "Inner".to_string(),
                        fields: vec![Type::Int, Type::Bool],
                    },
                    Type::Int,
                ],
                vec![Type::Tuple(vec![Type::Int, Type::Bool, Type::Int])],
                vec![Type::Vector {
                    elem: VectorElem::Bool,
                    lanes: 2,
                }],
                vec![width_struct, Type::Bool],
            ],
        };
        let nested_enum_value = Function {
            symbol: "octo_fn_nested_scalar_enum_value".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_scalar_enum.clone())],
            ret_ty: nested_scalar_enum.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_enum_sig = nested_enum_value
            .export_signature(AbiFlavor::C, "nested_scalar_enum_value")
            .expect("nested scalar user enum C signature");
        assert_eq!(
            nested_enum_sig.params[0].abi_class,
            AbiClass::ScalarUserEnum
        );
        assert_eq!(nested_enum_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(nested_enum_sig.ret_class, AbiClass::ScalarUserEnum);
        assert_eq!(nested_enum_sig.ret_ownership, AbiOwnership::Copy);
        for payload_ty in [
            Type::Option(Box::new(nested_scalar_enum.clone())),
            Type::Result(
                Box::new(nested_scalar_enum.clone()),
                Box::new(nested_scalar_enum.clone()),
            ),
            Type::List(Box::new(nested_scalar_enum.clone())),
            Type::List(Box::new(Type::Option(Box::new(nested_scalar_enum.clone())))),
        ] {
            let good = Function {
                symbol: "octo_fn_nested_enum_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), payload_ty.clone())],
                ret_ty: payload_ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = good
                .export_signature(AbiFlavor::C, "nested_enum_payload")
                .expect("nested scalar user enum payload/row C signature");
            if matches!(payload_ty, Type::List(_)) {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            } else {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
                assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
            }
        }
        let bad_nested_enum = Type::Enum {
            name: "Bad".to_string(),
            variants: vec![vec![Type::Option(Box::new(Type::Int))]],
        };
        let bad_enum_value = Function {
            symbol: "octo_fn_bad_nested_enum".to_string(),
            entry: 0,
            params: vec![(VReg(0), bad_nested_enum)],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_enum_value
                .export_signature(AbiFlavor::C, "bad_nested_enum")
                .is_err()
        );
        // D347: standalone affine-payload user-enum values are owned values.
        let affine_enum_value = Function {
            symbol: "octo_fn_affine_enum_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Enum {
                    name: "Msg".to_string(),
                    variants: vec![vec![Type::Str], vec![]],
                },
            )],
            ret_ty: Type::Enum {
                name: "Msg".to_string(),
                variants: vec![vec![Type::Str], vec![]],
            },
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let affine_enum_value_sig = affine_enum_value
            .export_signature(AbiFlavor::C, "affine_enum_value")
            .expect("standalone affine user enum C signature");
        assert_eq!(
            affine_enum_value_sig.params[0].abi_class,
            AbiClass::AffineUserEnum
        );
        assert_eq!(
            affine_enum_value_sig.params[0].ownership,
            AbiOwnership::Owned
        );
        assert_eq!(affine_enum_value_sig.ret_class, AbiClass::AffineUserEnum);
        assert_eq!(
            affine_enum_value_sig.ret_ownership,
            AbiOwnership::CallerOwned
        );
        // D429: affine user enums are owned Option/Result payloads and list
        // rows, including mixed scalar/affine enum Result sides.
        let msg_ty = Type::Enum {
            name: "Msg".to_string(),
            variants: vec![vec![Type::Str], vec![Type::Int], vec![]],
        };
        for (ty, class) in [
            (Type::Option(Box::new(msg_ty.clone())), AbiClass::EnumOption),
            (
                Type::Result(Box::new(msg_ty.clone()), Box::new(Type::Int)),
                AbiClass::EnumResult,
            ),
            (
                Type::Result(Box::new(Type::Int), Box::new(msg_ty.clone())),
                AbiClass::EnumResult,
            ),
            (
                Type::Result(Box::new(msg_ty.clone()), Box::new(msg_ty.clone())),
                AbiClass::EnumResult,
            ),
            (
                Type::List(Box::new(Type::Option(Box::new(msg_ty.clone())))),
                AbiClass::List,
            ),
            (
                Type::List(Box::new(Type::Result(
                    Box::new(msg_ty.clone()),
                    Box::new(Type::Int),
                ))),
                AbiClass::List,
            ),
            // D432: nested enum-shaped compositions containing an affine
            // user enum stay owned/caller-owned in both directions.
            (
                Type::Option(Box::new(Type::Option(Box::new(msg_ty.clone())))),
                AbiClass::EnumOption,
            ),
            (
                Type::Result(
                    Box::new(Type::Option(Box::new(msg_ty.clone()))),
                    Box::new(Type::Int),
                ),
                AbiClass::EnumResult,
            ),
            (
                Type::Result(
                    Box::new(Type::Int),
                    Box::new(Type::Option(Box::new(msg_ty.clone()))),
                ),
                AbiClass::EnumResult,
            ),
            (
                Type::Option(Box::new(Type::Result(
                    Box::new(msg_ty.clone()),
                    Box::new(Type::Int),
                ))),
                AbiClass::EnumOption,
            ),
            (
                Type::List(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    msg_ty.clone(),
                )))))),
                AbiClass::List,
            ),
            (
                Type::List(Box::new(Type::Result(
                    Box::new(Type::Option(Box::new(msg_ty.clone()))),
                    Box::new(Type::Int),
                ))),
                AbiClass::List,
            ),
        ] {
            let sig = Function {
                symbol: "octo_fn_affine_enum_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "affine_enum_payload")
            .expect("affine user enum payload C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        // D437: affine user enums with nested scalar struct/tuple/vector
        // fields stay affine and owned/caller-owned across values,
        // Option/Result payloads, and list rows.
        let nested_affine_enum = Type::Enum {
            name: "AEMsg".to_string(),
            variants: vec![
                vec![],
                vec![Type::Str],
                vec![
                    Type::Struct {
                        name: "Inner".to_string(),
                        fields: vec![Type::Int, Type::Bool],
                    },
                    Type::Str,
                    Type::Tuple(vec![Type::Int, Type::Bool]),
                    Type::Vector {
                        elem: VectorElem::Bool,
                        lanes: 2,
                    },
                ],
            ],
        };
        for (ty, class) in [
            (nested_affine_enum.clone(), AbiClass::AffineUserEnum),
            (
                Type::Option(Box::new(nested_affine_enum.clone())),
                AbiClass::EnumOption,
            ),
            (
                Type::Result(
                    Box::new(nested_affine_enum.clone()),
                    Box::new(nested_affine_enum.clone()),
                ),
                AbiClass::EnumResult,
            ),
            (
                Type::List(Box::new(nested_affine_enum.clone())),
                AbiClass::List,
            ),
            (
                Type::List(Box::new(Type::Option(Box::new(nested_affine_enum.clone())))),
                AbiClass::List,
            ),
        ] {
            let sig = Function {
                symbol: "octo_fn_nested_affine_enum".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "nested_affine_enum")
            .expect("nested affine enum C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        // D438: affine user structs with nested scalar struct/tuple/vector
        // fields stay affine and owned/caller-owned across values,
        // Option/Result payloads, and list rows.
        let nested_affine_struct = Type::Struct {
            name: "AffBig".to_string(),
            fields: vec![
                Type::Int,
                Type::Struct {
                    name: "Inner".to_string(),
                    fields: vec![Type::Int, Type::Bool],
                },
                Type::Tuple(vec![Type::Int, Type::Bool, Type::Int]),
                Type::Vector {
                    elem: VectorElem::Bool,
                    lanes: 2,
                },
                Type::Str,
                Type::Bool,
            ],
        };
        let nested_affine_nest = Type::Struct {
            name: "AffNest".to_string(),
            fields: vec![
                Type::Struct {
                    name: "Inner".to_string(),
                    fields: vec![Type::Int, Type::Bool],
                },
                Type::Str,
            ],
        };
        for (ty, class) in [
            (nested_affine_struct.clone(), AbiClass::AffineUserStruct),
            (
                Type::Option(Box::new(nested_affine_struct.clone())),
                AbiClass::StructOption,
            ),
            (
                Type::Result(
                    Box::new(nested_affine_struct.clone()),
                    Box::new(nested_affine_nest.clone()),
                ),
                AbiClass::StructResult,
            ),
            (
                Type::List(Box::new(nested_affine_struct.clone())),
                AbiClass::List,
            ),
            (
                Type::List(Box::new(Type::Option(Box::new(
                    nested_affine_struct.clone(),
                )))),
                AbiClass::List,
            ),
        ] {
            let sig = Function {
                symbol: "octo_fn_nested_affine_struct".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "nested_affine_struct")
            .expect("nested affine struct C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        // D426: affine user struct values and list elements are owned values.
        let affine_struct = Type::Struct {
            name: "Rec".to_string(),
            fields: vec![Type::Int, Type::Str],
        };
        let affine_struct_value = Function {
            symbol: "octo_fn_affine_struct_value".to_string(),
            entry: 0,
            params: vec![(VReg(0), affine_struct.clone())],
            ret_ty: affine_struct.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let affine_struct_value_sig = affine_struct_value
            .export_signature(AbiFlavor::C, "affine_struct_value")
            .expect("standalone affine user struct C signature");
        assert_eq!(
            affine_struct_value_sig.params[0].abi_class,
            AbiClass::AffineUserStruct
        );
        assert_eq!(
            affine_struct_value_sig.params[0].ownership,
            AbiOwnership::Owned
        );
        assert_eq!(
            affine_struct_value_sig.ret_class,
            AbiClass::AffineUserStruct
        );
        assert_eq!(
            affine_struct_value_sig.ret_ownership,
            AbiOwnership::CallerOwned
        );
        for list_ty in [
            Type::List(Box::new(affine_struct.clone())),
            Type::List(Box::new(Type::List(Box::new(affine_struct.clone())))),
        ] {
            let list_sig = Function {
                symbol: "octo_fn_affine_struct_list".to_string(),
                entry: 0,
                params: vec![(VReg(0), list_ty.clone())],
                ret_ty: list_ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "affine_struct_list")
            .expect("affine user struct list C signature");
            assert_eq!(list_sig.params[0].abi_class, AbiClass::List);
            assert_eq!(list_sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(list_sig.ret_class, AbiClass::List);
            assert_eq!(list_sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        // D427: affine user structs are owned Option/Result payloads.
        let affine_opt = Type::Option(Box::new(affine_struct.clone()));
        let affine_res = Type::Result(
            Box::new(affine_struct.clone()),
            Box::new(affine_struct.clone()),
        );
        for (ty, class) in [
            (affine_opt.clone(), AbiClass::StructOption),
            (affine_res.clone(), AbiClass::StructResult),
            (Type::List(Box::new(affine_opt.clone())), AbiClass::List),
            (Type::List(Box::new(affine_res.clone())), AbiClass::List),
        ] {
            let sig = Function {
                symbol: "octo_fn_affine_struct_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "affine_struct_payload")
            .expect("affine user struct payload C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        // D430: mixed plain Int/Bool and user-struct Result values keep
        // StructResult; scalar-struct sides stay copy while affine-struct
        // sides and list rows are owned/caller-owned.
        let scalar_struct = Type::Struct {
            name: "Point".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        for (ty, class, owned) in [
            (
                Type::Result(Box::new(scalar_struct.clone()), Box::new(Type::Int)),
                AbiClass::StructResult,
                false,
            ),
            (
                Type::Result(Box::new(Type::Bool), Box::new(scalar_struct.clone())),
                AbiClass::StructResult,
                false,
            ),
            (
                Type::Result(Box::new(affine_struct.clone()), Box::new(Type::Int)),
                AbiClass::StructResult,
                true,
            ),
            (
                Type::Result(Box::new(Type::Bool), Box::new(affine_struct.clone())),
                AbiClass::StructResult,
                true,
            ),
            (
                Type::List(Box::new(Type::Result(
                    Box::new(scalar_struct.clone()),
                    Box::new(Type::Bool),
                ))),
                AbiClass::List,
                true,
            ),
            (
                Type::List(Box::new(Type::Result(
                    Box::new(Type::Int),
                    Box::new(affine_struct.clone()),
                ))),
                AbiClass::List,
                true,
            ),
        ] {
            let sig = Function {
                symbol: "octo_fn_mixed_struct_result".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "mixed_struct_result")
            .expect("mixed plain/user-struct Result C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.ret_class, class);
            if owned {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            } else {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
                assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
            }
        }
        let mixed_struct_str = Function {
            symbol: "octo_fn_ok_mixed_struct_str".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(Box::new(scalar_struct.clone()), Box::new(Type::Str)),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let sig = mixed_struct_str
            .export_signature(AbiFlavor::C, "ok_mixed_struct_str")
            .expect("D453 mixed struct/Str Result C signature");
        assert_eq!(sig.params[0].abi_class, AbiClass::EnumResult);
        for bad_ty in [Type::Result(
            Box::new(Type::List(Box::new(Type::Int))),
            Box::new(Type::Vector {
                elem: VectorElem::Int,
                lanes: 17,
            }),
        )] {
            let bad = Function {
                symbol: "octo_fn_bad_mixed_struct".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad_ty)],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            assert!(
                bad.export_signature(AbiFlavor::C, "bad_mixed_struct")
                    .is_err()
            );
        }
        let bad_enum_value = Function {
            symbol: "octo_fn_bad_enum_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Enum {
                    name: "Nested".to_string(),
                    variants: vec![vec![Type::List(Box::new(Type::Str))], vec![]],
                },
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_enum_value
                .export_signature(AbiFlavor::C, "bad_enum_value")
                .is_err()
        );
        // D349: standalone two-element scalar structural tuples are copy values.
        let tuple_value = Function {
            symbol: "octo_fn_tuple_value".to_string(),
            entry: 0,
            params: vec![(VReg(0), Type::Tuple(vec![Type::Int, Type::Bool]))],
            ret_ty: Type::Tuple(vec![Type::Bool, Type::Int]),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let tuple_sig = tuple_value
            .export_signature(AbiFlavor::C, "tuple_value")
            .expect("standalone scalar tuple C signature");
        assert_eq!(tuple_sig.params[0].abi_class, AbiClass::ScalarTuple);
        assert_eq!(tuple_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(tuple_sig.ret_class, AbiClass::ScalarTuple);
        assert_eq!(tuple_sig.ret_ownership, AbiOwnership::Copy);
        // D417: arbitrary-arity scalar structural tuples are copy values.
        let wide_tuple_value = Function {
            symbol: "octo_fn_wide_tuple_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Tuple(vec![Type::Int, Type::Bool, Type::Int, Type::Bool]),
            )],
            ret_ty: Type::Tuple(vec![Type::Bool, Type::Int, Type::Bool]),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let wide_tuple_sig = wide_tuple_value
            .export_signature(AbiFlavor::C, "wide_tuple_value")
            .expect("wide scalar tuple C signature");
        assert_eq!(wide_tuple_sig.params[0].abi_class, AbiClass::ScalarTuple);
        assert_eq!(wide_tuple_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(wide_tuple_sig.ret_class, AbiClass::ScalarTuple);
        assert_eq!(wide_tuple_sig.ret_ownership, AbiOwnership::Copy);
        let tuple_list_value = Function {
            symbol: "octo_fn_tuple_list_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Tuple(vec![Type::Int, Type::Bool]))),
            )],
            ret_ty: Type::List(Box::new(Type::Tuple(vec![Type::Bool, Type::Int]))),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let tuple_list_sig = tuple_list_value
            .export_signature(AbiFlavor::C, "tuple_list_value")
            .expect("scalar tuple list C signature");
        assert_eq!(tuple_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(tuple_list_sig.ret_class, AbiClass::List);
        // D353: standalone one-/two-field scalar user structs are copy values.
        let struct_value = Function {
            symbol: "octo_fn_struct_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Struct {
                    name: "Point".to_string(),
                    fields: vec![Type::Int, Type::Bool],
                },
            )],
            ret_ty: Type::Struct {
                name: "Flag".to_string(),
                fields: vec![Type::Bool],
            },
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let struct_sig = struct_value
            .export_signature(AbiFlavor::C, "struct_value")
            .expect("standalone scalar struct C signature");
        assert_eq!(struct_sig.params[0].abi_class, AbiClass::ScalarStruct);
        assert_eq!(struct_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(struct_sig.ret_class, AbiClass::ScalarStruct);
        assert_eq!(struct_sig.ret_ownership, AbiOwnership::Copy);
        // D416: arbitrary-field scalar structs are standalone/list C values.
        let wide_struct_value = Function {
            symbol: "octo_fn_wide_struct_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Struct {
                    name: "Triple".to_string(),
                    fields: vec![Type::Int, Type::Int, Type::Bool],
                },
            )],
            ret_ty: Type::Struct {
                name: "Triple".to_string(),
                fields: vec![Type::Int, Type::Int, Type::Bool],
            },
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let wide_struct_sig = wide_struct_value
            .export_signature(AbiFlavor::C, "wide_struct_value")
            .expect("wide scalar struct C signature");
        assert_eq!(wide_struct_sig.params[0].abi_class, AbiClass::ScalarStruct);
        assert_eq!(wide_struct_sig.ret_class, AbiClass::ScalarStruct);
        // D420: wide scalar structs are valid Option/Result payloads.
        let wide_struct_option = Function {
            symbol: "octo_fn_wide_struct_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Struct {
                    name: "Triple".to_string(),
                    fields: vec![Type::Int, Type::Int, Type::Bool],
                })),
            )],
            ret_ty: Type::Struct {
                name: "Triple".to_string(),
                fields: vec![Type::Bool, Type::Int, Type::Int],
            },
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let wide_struct_option_sig = wide_struct_option
            .export_signature(AbiFlavor::C, "wide_struct_option")
            .expect("wide scalar struct Option payload C signature");
        assert_eq!(
            wide_struct_option_sig.params[0].abi_class,
            AbiClass::StructOption
        );
        assert_eq!(wide_struct_option_sig.ret_class, AbiClass::ScalarStruct);
        let struct_list_value = Function {
            symbol: "octo_fn_struct_list_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Struct {
                    name: "Point".to_string(),
                    fields: vec![Type::Int, Type::Bool],
                })),
            )],
            ret_ty: Type::List(Box::new(Type::Struct {
                name: "Flag".to_string(),
                fields: vec![Type::Bool],
            })),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let struct_list_sig = struct_list_value
            .export_signature(AbiFlavor::C, "struct_list_value")
            .expect("scalar struct list C signature");
        assert_eq!(struct_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(struct_list_sig.ret_class, AbiClass::List);
        let wide_struct_list_value = Function {
            symbol: "octo_fn_wide_struct_list_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Struct {
                    name: "Triple".to_string(),
                    fields: vec![Type::Int, Type::Int, Type::Bool],
                })),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let wide_list_sig = wide_struct_list_value
            .export_signature(AbiFlavor::C, "wide_struct_list_value")
            .expect("wide scalar struct list C signature");
        assert_eq!(wide_list_sig.params[0].abi_class, AbiClass::List);
        let wide_struct_list_option = Function {
            symbol: "octo_fn_wide_struct_list_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Option(Box::new(Type::Struct {
                    name: "Triple".to_string(),
                    fields: vec![Type::Int, Type::Int, Type::Bool],
                })))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let wide_struct_list_option_sig = wide_struct_list_option
            .export_signature(AbiFlavor::C, "wide_struct_list_option")
            .expect("wide scalar struct Option list-row C signature");
        assert_eq!(
            wide_struct_list_option_sig.params[0].abi_class,
            AbiClass::List
        );
        // D435: scalar structs with nested scalar struct, tuple, and vector
        // fields stay Copy values and list/option/result payloads.
        let inner_point = Type::Struct {
            name: "Point".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let flag_field = Type::Struct {
            name: "Flag".to_string(),
            fields: vec![Type::Bool],
        };
        let nested_struct = Type::Struct {
            name: "Deep".to_string(),
            fields: vec![
                inner_point.clone(),
                Type::Tuple(vec![Type::Int, Type::Bool]),
                Type::Vector {
                    elem: VectorElem::Int,
                    lanes: 3,
                },
                flag_field.clone(),
            ],
        };
        for (ty, class, owned) in [
            (nested_struct.clone(), AbiClass::ScalarStruct, false),
            (
                Type::List(Box::new(nested_struct.clone())),
                AbiClass::List,
                true,
            ),
            (
                Type::Option(Box::new(nested_struct.clone())),
                AbiClass::StructOption,
                false,
            ),
            (
                Type::List(Box::new(Type::Option(Box::new(nested_struct.clone())))),
                AbiClass::List,
                true,
            ),
        ] {
            let sig = Function {
                symbol: "octo_fn_nested_struct_fields".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "nested_struct_fields")
            .expect("nested scalar struct fields C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.ret_class, class);
            if owned {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            } else {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
                assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
            }
        }
        for bad in [
            Type::Struct {
                name: "BadNested".to_string(),
                fields: vec![inner_point.clone(), Type::Option(Box::new(Type::Int))],
            },
            Type::Struct {
                name: "EmptyNested".to_string(),
                fields: vec![Type::Struct {
                    name: "Empty".to_string(),
                    fields: Vec::new(),
                }],
            },
        ] {
            let sig = Function {
                symbol: "octo_fn_bad_nested_struct_fields".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad.clone())],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "bad_nested_struct_fields");
            assert!(sig.is_err(), "{bad:?}");
        }
        // D351: standalone tuple Option/Result values are 24-byte copy rows.
        let tuple_option_value = Function {
            symbol: "octo_fn_tuple_option_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Tuple(vec![Type::Int, Type::Bool]))),
            )],
            ret_ty: Type::Option(Box::new(Type::Tuple(vec![Type::Bool, Type::Int]))),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let tuple_option_sig = tuple_option_value
            .export_signature(AbiFlavor::C, "tuple_option_value")
            .expect("tuple option C signature");
        assert_eq!(tuple_option_sig.params[0].abi_class, AbiClass::TupleOption);
        assert_eq!(tuple_option_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(tuple_option_sig.ret_class, AbiClass::TupleOption);
        assert_eq!(tuple_option_sig.ret_ownership, AbiOwnership::Copy);
        let tuple_result_value = Function {
            symbol: "octo_fn_tuple_result_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(
                    Box::new(Type::Tuple(vec![Type::Int, Type::Bool])),
                    Box::new(Type::Tuple(vec![Type::Bool, Type::Int])),
                ),
            )],
            ret_ty: Type::Result(
                Box::new(Type::Tuple(vec![Type::Bool, Type::Bool])),
                Box::new(Type::Tuple(vec![Type::Int, Type::Int])),
            ),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let tuple_result_sig = tuple_result_value
            .export_signature(AbiFlavor::C, "tuple_result_value")
            .expect("tuple result C signature");
        assert_eq!(tuple_result_sig.params[0].abi_class, AbiClass::TupleResult);
        assert_eq!(tuple_result_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(tuple_result_sig.ret_class, AbiClass::TupleResult);
        assert_eq!(tuple_result_sig.ret_ownership, AbiOwnership::Copy);
        // D355: standalone Option/Result struct payloads are 24-byte copy
        // aggregates with their own ABI classes.
        let point_ty = || Type::Struct {
            name: "Point".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let flag_ty = || Type::Struct {
            name: "Flag".to_string(),
            fields: vec![Type::Bool],
        };
        let struct_option_value = Function {
            symbol: "octo_fn_struct_option_value".to_string(),
            entry: 0,
            params: vec![(VReg(0), Type::Option(Box::new(point_ty())))],
            ret_ty: Type::Option(Box::new(flag_ty())),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let struct_option_sig = struct_option_value
            .export_signature(AbiFlavor::C, "struct_option_value")
            .expect("struct option C signature");
        assert_eq!(
            struct_option_sig.params[0].abi_class,
            AbiClass::StructOption
        );
        assert_eq!(struct_option_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(struct_option_sig.ret_class, AbiClass::StructOption);
        assert_eq!(struct_option_sig.ret_ownership, AbiOwnership::Copy);
        let struct_result_value = Function {
            symbol: "octo_fn_struct_result_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(Box::new(point_ty()), Box::new(flag_ty())),
            )],
            ret_ty: Type::Result(Box::new(flag_ty()), Box::new(point_ty())),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let struct_result_sig = struct_result_value
            .export_signature(AbiFlavor::C, "struct_result_value")
            .expect("struct result C signature");
        assert_eq!(
            struct_result_sig.params[0].abi_class,
            AbiClass::StructResult
        );
        assert_eq!(struct_result_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(struct_result_sig.ret_class, AbiClass::StructResult);
        assert_eq!(struct_result_sig.ret_ownership, AbiOwnership::Copy);
        // D420: wide scalar tuple Option/Result values classify as copy rows.
        let wide_tuple_option = Function {
            symbol: "octo_fn_wide_tuple_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Tuple(vec![
                    Type::Int,
                    Type::Bool,
                    Type::Int,
                ]))),
            )],
            ret_ty: Type::Result(
                Box::new(Type::Tuple(vec![Type::Int, Type::Bool, Type::Int])),
                Box::new(Type::Tuple(vec![Type::Bool, Type::Bool])),
            ),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let wide_tuple_option_sig = wide_tuple_option
            .export_signature(AbiFlavor::C, "wide_tuple_option")
            .expect("wide scalar tuple Option/Result C signature");
        assert_eq!(
            wide_tuple_option_sig.params[0].abi_class,
            AbiClass::TupleOption
        );
        assert_eq!(
            wide_tuple_option_sig.params[0].ownership,
            AbiOwnership::Copy
        );
        assert_eq!(wide_tuple_option_sig.ret_class, AbiClass::TupleResult);
        let wide_tuple_list = Function {
            symbol: "octo_fn_wide_tuple_list".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Option(Box::new(Type::Tuple(vec![
                    Type::Int,
                    Type::Bool,
                    Type::Int,
                ]))))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert_eq!(
            wide_tuple_list
                .export_signature(AbiFlavor::C, "wide_tuple_list")
                .expect("wide scalar tuple Option list C signature")
                .params[0]
                .abi_class,
            AbiClass::List
        );
        // Struct payloads with non-scalar, non-affine fields remain rejected.
        let bad_struct_option = Function {
            symbol: "octo_fn_bad_struct_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Struct {
                    name: "Label".to_string(),
                    fields: vec![Type::List(Box::new(Type::Str))],
                })),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_struct_option
                .export_signature(AbiFlavor::C, "bad_struct_option")
                .is_err()
        );
        let bad_struct_result = Function {
            symbol: "octo_fn_bad_struct_result".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(
                    Box::new(point_ty()),
                    Box::new(Type::Struct {
                        name: "Label".to_string(),
                        fields: vec![Type::List(Box::new(Type::Str))],
                    }),
                ),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_struct_result
                .export_signature(AbiFlavor::C, "bad_struct_result")
                .is_err()
        );
        // D356: lists of struct-payload Option/Result rows use the List class.
        for list_ty in [
            Type::List(Box::new(Type::Option(Box::new(point_ty())))),
            Type::List(Box::new(Type::Result(
                Box::new(point_ty()),
                Box::new(flag_ty()),
            ))),
            Type::List(Box::new(Type::List(Box::new(Type::Option(Box::new(
                point_ty(),
            )))))),
        ] {
            let list_value = Function {
                symbol: "octo_fn_struct_enum_list".to_string(),
                entry: 0,
                params: vec![(VReg(0), list_ty.clone())],
                ret_ty: list_ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let list_sig = list_value
                .export_signature(AbiFlavor::C, "struct_enum_list")
                .expect("struct option/result list C signature");
            assert_eq!(list_sig.params[0].abi_class, AbiClass::List);
            assert_eq!(list_sig.ret_class, AbiClass::List);
        }
        // D357: standalone Option/Result over scalar-payload user enums are
        // 24-byte copy aggregates with their own ABI classes.
        let shape_ty = || Type::Enum {
            name: "Shape".to_string(),
            variants: vec![vec![], vec![Type::Int], vec![Type::Bool]],
        };
        let unit_ty = || Type::Enum {
            name: "Unit".to_string(),
            variants: vec![vec![], vec![]],
        };
        let enum_option_value = Function {
            symbol: "octo_fn_enum_option_value".to_string(),
            entry: 0,
            params: vec![(VReg(0), Type::Option(Box::new(shape_ty())))],
            ret_ty: Type::Option(Box::new(unit_ty())),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let enum_option_sig = enum_option_value
            .export_signature(AbiFlavor::C, "enum_option_value")
            .expect("enum option C signature");
        assert_eq!(enum_option_sig.params[0].abi_class, AbiClass::EnumOption);
        assert_eq!(enum_option_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(enum_option_sig.ret_class, AbiClass::EnumOption);
        assert_eq!(enum_option_sig.ret_ownership, AbiOwnership::Copy);
        let enum_result_value = Function {
            symbol: "octo_fn_enum_result_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(Box::new(shape_ty()), Box::new(unit_ty())),
            )],
            ret_ty: Type::Result(Box::new(unit_ty()), Box::new(shape_ty())),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let enum_result_sig = enum_result_value
            .export_signature(AbiFlavor::C, "enum_result_value")
            .expect("enum result C signature");
        assert_eq!(enum_result_sig.params[0].abi_class, AbiClass::EnumResult);
        assert_eq!(enum_result_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(enum_result_sig.ret_class, AbiClass::EnumResult);
        assert_eq!(enum_result_sig.ret_ownership, AbiOwnership::Copy);
        // D432: nested scalar-enum Option/Result compositions remain Copy.
        for ty in [
            Type::Option(Box::new(Type::Option(Box::new(shape_ty())))),
            Type::Result(
                Box::new(Type::Option(Box::new(shape_ty()))),
                Box::new(unit_ty()),
            ),
            Type::Option(Box::new(Type::Result(
                Box::new(shape_ty()),
                Box::new(unit_ty()),
            ))),
        ] {
            let sig = Function {
                symbol: "octo_fn_nested_scalar_enum_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "nested_scalar_enum_payload")
            .expect("nested scalar enum payload C signature");
            assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
            assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
        }
        let nested_scalar_enum_list = Function {
            symbol: "octo_fn_nested_scalar_enum_list".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    shape_ty(),
                )))))),
            )],
            ret_ty: Type::List(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                shape_ty(),
            )))))),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_scalar_enum_list_sig = nested_scalar_enum_list
            .export_signature(AbiFlavor::C, "nested_scalar_enum_list")
            .expect("nested scalar enum list C signature");
        assert_eq!(
            nested_scalar_enum_list_sig.params[0].ownership,
            AbiOwnership::Owned
        );
        assert_eq!(
            nested_scalar_enum_list_sig.ret_ownership,
            AbiOwnership::CallerOwned
        );
        // D433: nested enum-shaped compositions over user structs and tuples.
        let affine_tuple = Type::Tuple(vec![Type::Int, Type::Str]);
        let scalar_tuple = Type::Tuple(vec![Type::Int, Type::Bool]);
        for (ty, class, owned) in [
            (
                Type::Option(Box::new(Type::Option(Box::new(scalar_struct.clone())))),
                AbiClass::EnumOption,
                false,
            ),
            (
                Type::Result(
                    Box::new(Type::Option(Box::new(affine_struct.clone()))),
                    Box::new(scalar_struct.clone()),
                ),
                AbiClass::EnumResult,
                true,
            ),
            (
                Type::Result(
                    Box::new(Type::Option(Box::new(affine_tuple.clone()))),
                    Box::new(scalar_tuple.clone()),
                ),
                AbiClass::EnumResult,
                true,
            ),
            (
                Type::Option(Box::new(Type::Result(
                    Box::new(Type::Option(Box::new(scalar_struct.clone()))),
                    Box::new(Type::Option(Box::new(affine_struct.clone()))),
                ))),
                AbiClass::EnumOption,
                true,
            ),
            (
                Type::List(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    affine_struct.clone(),
                )))))),
                AbiClass::List,
                true,
            ),
            (
                Type::Option(Box::new(Type::Option(Box::new(Type::List(Box::new(
                    Type::Int,
                )))))),
                AbiClass::EnumOption,
                true,
            ),
        ] {
            let sig = Function {
                symbol: "octo_fn_nested_struct_tuple_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "nested_struct_tuple_payload")
            .expect("nested struct/tuple payload C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.ret_class, class);
            if owned {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            } else {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
                assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
            }
        }
        for bad in [Type::Option(Box::new(Type::Option(Box::new(
            Type::Struct {
                name: "Bad".to_string(),
                fields: vec![Type::List(Box::new(Type::Str))],
            },
        ))))] {
            let sig = Function {
                symbol: "octo_fn_bad_nested_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad.clone())],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "bad_nested_payload");
            assert!(sig.is_err(), "{bad:?}");
        }
        // D434: nested enum-shaped compositions over fixed-width scalar vectors.
        let int4 = Type::Vector {
            elem: VectorElem::Int,
            lanes: 4,
        };
        let bool2 = Type::Vector {
            elem: VectorElem::Bool,
            lanes: 2,
        };
        let bool1 = Type::Vector {
            elem: VectorElem::Bool,
            lanes: 1,
        };
        for (ty, class, owned) in [
            (
                Type::Option(Box::new(Type::Option(Box::new(int4.clone())))),
                AbiClass::EnumOption,
                false,
            ),
            (
                Type::Result(
                    Box::new(Type::Option(Box::new(bool1.clone()))),
                    Box::new(Type::Tuple(vec![Type::Int, Type::Bool])),
                ),
                AbiClass::EnumResult,
                false,
            ),
            (
                Type::Option(Box::new(Type::Result(
                    Box::new(int4.clone()),
                    Box::new(bool2.clone()),
                ))),
                AbiClass::EnumOption,
                false,
            ),
            (
                Type::List(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    int4.clone(),
                )))))),
                AbiClass::List,
                true,
            ),
            (
                Type::Result(
                    Box::new(Type::Option(Box::new(affine_tuple.clone()))),
                    Box::new(bool2.clone()),
                ),
                AbiClass::EnumResult,
                true,
            ),
        ] {
            let sig = Function {
                symbol: "octo_fn_nested_vector_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "nested_vector_payload")
            .expect("nested vector payload C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.ret_class, class);
            if owned {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            } else {
                assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
                assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
            }
        }
        for bad in [
            Type::Option(Box::new(Type::Option(Box::new(Type::Vector {
                elem: VectorElem::Int,
                lanes: 17,
            })))),
            Type::Option(Box::new(Type::Option(Box::new(Type::Vector {
                elem: VectorElem::Int,
                lanes: 0,
            })))),
        ] {
            let sig = Function {
                symbol: "octo_fn_bad_nested_vector_payload".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad.clone())],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            }
            .export_signature(AbiFlavor::C, "bad_nested_vector_payload");
            assert!(sig.is_err(), "{bad:?}");
        }
        // D361: built-in scalar Option/Result payloads are accepted in
        // standalone enum-shaped Option/Result values, while nested scalar
        // Option[Option[...]] keeps its own class and mixed plain payloads
        // stay rejected.
        let builtin_option_value = Function {
            symbol: "octo_fn_builtin_option_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Result(
                    Box::new(Type::Int),
                    Box::new(Type::Bool),
                ))),
            )],
            ret_ty: Type::Option(Box::new(Type::Option(Box::new(Type::Bool)))),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let builtin_option_sig = builtin_option_value
            .export_signature(AbiFlavor::C, "builtin_option_value")
            .expect("built-in option payload C signature");
        assert_eq!(builtin_option_sig.params[0].abi_class, AbiClass::EnumOption);
        assert_eq!(builtin_option_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(builtin_option_sig.ret_class, AbiClass::NestedScalarOption);
        let builtin_result_value = Function {
            symbol: "octo_fn_builtin_result_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(
                    Box::new(Type::Option(Box::new(Type::Int))),
                    Box::new(Type::Result(Box::new(Type::Bool), Box::new(Type::Int))),
                ),
            )],
            ret_ty: Type::Result(Box::new(Type::Int), Box::new(Type::Int)),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let builtin_result_sig = builtin_result_value
            .export_signature(AbiFlavor::C, "builtin_result_value")
            .expect("built-in result payload C signature");
        assert_eq!(builtin_result_sig.params[0].abi_class, AbiClass::EnumResult);
        assert_eq!(builtin_result_sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(builtin_result_sig.ret_class, AbiClass::ScalarResult);
        // D362: C-ABI list rows over built-in enum-shaped Option/Result
        // payloads are owned list signatures too.
        let builtin_opt_row_ty = Type::List(Box::new(Type::Option(Box::new(Type::Result(
            Box::new(Type::Int),
            Box::new(Type::Bool),
        )))));
        let builtin_opt_rows = Function {
            symbol: "octo_fn_builtin_option_rows".to_string(),
            entry: 0,
            params: vec![(VReg(0), builtin_opt_row_ty.clone())],
            ret_ty: builtin_opt_row_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let builtin_opt_rows_sig = builtin_opt_rows
            .export_signature(AbiFlavor::C, "builtin_option_rows")
            .expect("built-in option row list C signature");
        assert_eq!(builtin_opt_rows_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(
            builtin_opt_rows_sig.params[0].ownership,
            AbiOwnership::Owned
        );
        assert_eq!(builtin_opt_rows_sig.ret_class, AbiClass::List);
        assert_eq!(
            builtin_opt_rows_sig.ret_ownership,
            AbiOwnership::CallerOwned
        );
        let builtin_res_row_ty = Type::List(Box::new(Type::Result(
            Box::new(Type::Option(Box::new(Type::Int))),
            Box::new(Type::Option(Box::new(Type::Bool))),
        )));
        let builtin_res_rows = Function {
            symbol: "octo_fn_builtin_result_rows".to_string(),
            entry: 0,
            params: vec![(VReg(0), builtin_res_row_ty.clone())],
            ret_ty: builtin_res_row_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let builtin_res_rows_sig = builtin_res_rows
            .export_signature(AbiFlavor::C, "builtin_result_rows")
            .expect("built-in result row list C signature");
        assert_eq!(builtin_res_rows_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(
            builtin_res_rows_sig.params[0].ownership,
            AbiOwnership::Owned
        );
        assert_eq!(builtin_res_rows_sig.ret_class, AbiClass::List);
        assert_eq!(
            builtin_res_rows_sig.ret_ownership,
            AbiOwnership::CallerOwned
        );
        let mixed_plain_result = Function {
            symbol: "octo_fn_mixed_plain_result".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(
                    Box::new(Type::Option(Box::new(Type::Int))),
                    Box::new(Type::Int),
                ),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let mixed_plain_sig = mixed_plain_result
            .export_signature(AbiFlavor::C, "mixed_plain_result")
            .expect("mixed plain/enum-shaped Result C signature");
        assert_eq!(mixed_plain_sig.params[0].abi_class, AbiClass::EnumResult);
        assert_eq!(mixed_plain_sig.params[0].ownership, AbiOwnership::Copy);
        let mixed_nested_option_str_result = Function {
            symbol: "octo_fn_mixed_nested_option_str_result".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(
                    Box::new(Type::Option(Box::new(Type::Option(Box::new(Type::Int))))),
                    Box::new(Type::Str),
                ),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_sig = mixed_nested_option_str_result
            .export_signature(AbiFlavor::C, "mixed_nested_option_str_result")
            .expect("D453 nested option/Str Result C signature");
        assert_eq!(nested_str_sig.params[0].abi_class, AbiClass::EnumResult);
        assert_eq!(nested_str_sig.params[0].ownership, AbiOwnership::Owned);
        // D359: standalone mixed scalar/Str Result values are owned affine
        // aggregates with their own ABI class.
        let mixed_result_value = Function {
            symbol: "octo_fn_mixed_result_value".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(Box::new(Type::Int), Box::new(Type::Str)),
            )],
            ret_ty: Type::Result(Box::new(Type::Bool), Box::new(Type::Str)),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let mixed_result_sig = mixed_result_value
            .export_signature(AbiFlavor::C, "mixed_result_value")
            .expect("mixed result C signature");
        assert_eq!(
            mixed_result_sig.params[0].abi_class,
            AbiClass::MixedStrResult
        );
        assert_eq!(mixed_result_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(mixed_result_sig.ret_class, AbiClass::MixedStrResult);
        assert_eq!(mixed_result_sig.ret_ownership, AbiOwnership::CallerOwned);
        // D358: C-ABI list rows over enum-payload Option/Result values are
        // owned list signatures.
        let enum_opt_list_ty = Type::List(Box::new(Type::Option(Box::new(shape_ty()))));
        let enum_opt_list = Function {
            symbol: "octo_fn_enum_option_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), enum_opt_list_ty.clone())],
            ret_ty: enum_opt_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let enum_opt_list_sig = enum_opt_list
            .export_signature(AbiFlavor::C, "enum_option_list")
            .expect("enum option list C signature");
        assert_eq!(enum_opt_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(enum_opt_list_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(enum_opt_list_sig.ret_class, AbiClass::List);
        assert_eq!(enum_opt_list_sig.ret_ownership, AbiOwnership::CallerOwned);
        let enum_res_list_ty = Type::List(Box::new(Type::Result(
            Box::new(shape_ty()),
            Box::new(unit_ty()),
        )));
        let enum_res_list = Function {
            symbol: "octo_fn_enum_result_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), enum_res_list_ty.clone())],
            ret_ty: enum_res_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let enum_res_list_sig = enum_res_list
            .export_signature(AbiFlavor::C, "enum_result_list")
            .expect("enum result list C signature");
        assert_eq!(enum_res_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(enum_res_list_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(enum_res_list_sig.ret_class, AbiClass::List);
        assert_eq!(enum_res_list_sig.ret_ownership, AbiOwnership::CallerOwned);
        let bad_enum_option = Function {
            symbol: "octo_fn_bad_enum_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Enum {
                    name: "Msg".to_string(),
                    variants: vec![vec![Type::List(Box::new(Type::Str))]],
                })),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_enum_option
                .export_signature(AbiFlavor::C, "bad_enum_option")
                .is_err()
        );
        let bad_enum_result = Function {
            symbol: "octo_fn_bad_enum_result".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(
                    Box::new(Type::Option(Box::new(Type::Option(Box::new(Type::Int))))),
                    Box::new(Type::Str),
                ),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_option_str_sig = bad_enum_result
            .export_signature(AbiFlavor::C, "bad_enum_result")
            .expect("D453 nested option/Str Result C signature");
        assert_eq!(
            nested_option_str_sig.params[0].abi_class,
            AbiClass::EnumResult
        );
        let opt_list_ty = Type::Option(Box::new(Type::List(Box::new(Type::Result(
            Box::new(point_ty()),
            Box::new(flag_ty()),
        )))));
        let opt_list_value = Function {
            symbol: "octo_fn_struct_enum_opt_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), opt_list_ty.clone())],
            ret_ty: opt_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let opt_list_sig = opt_list_value
            .export_signature(AbiFlavor::C, "struct_enum_opt_list")
            .expect("struct option/result option-list C signature");
        assert_eq!(opt_list_sig.params[0].abi_class, AbiClass::ListOption);
        assert_eq!(opt_list_sig.ret_class, AbiClass::ListOption);
        // D420: wide scalar struct Option rows are accepted; non-scalar
        // struct payloads remain rejected.
        let wide_struct_option_list = Function {
            symbol: "octo_fn_wide_struct_option_list".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Option(Box::new(Type::Struct {
                    name: "Triple".to_string(),
                    fields: vec![Type::Int, Type::Int, Type::Bool],
                })))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert_eq!(
            wide_struct_option_list
                .export_signature(AbiFlavor::C, "wide_struct_option_list")
                .expect("wide struct option list C signature")
                .params[0]
                .abi_class,
            AbiClass::List
        );
        for bad_ty in [
            Type::List(Box::new(Type::Option(Box::new(Type::Struct {
                name: "Label".to_string(),
                fields: vec![Type::List(Box::new(Type::Str))],
            })))),
            Type::List(Box::new(Type::Result(
                Box::new(point_ty()),
                Box::new(Type::Struct {
                    name: "Label".to_string(),
                    fields: vec![Type::List(Box::new(Type::Str))],
                }),
            ))),
        ] {
            let bad_list = Function {
                symbol: "octo_fn_bad_struct_enum_list".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad_ty)],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            assert!(
                bad_list
                    .export_signature(AbiFlavor::C, "bad_struct_enum_list")
                    .is_err()
            );
        }
        // D428: affine structural tuples and their Option/Result payloads are
        // owned/caller-owned and list-admissible.
        let int_str = Type::Tuple(vec![Type::Int, Type::Str]);
        let str_bool = Type::Tuple(vec![Type::Str, Type::Bool]);
        for (ty, class) in [
            (int_str.clone(), AbiClass::AffineTuple),
            (
                Type::Option(Box::new(int_str.clone())),
                AbiClass::TupleOption,
            ),
            (
                Type::Result(Box::new(int_str.clone()), Box::new(str_bool.clone())),
                AbiClass::TupleResult,
            ),
            (Type::List(Box::new(int_str.clone())), AbiClass::List),
            (
                Type::List(Box::new(Type::Option(Box::new(int_str.clone())))),
                AbiClass::List,
            ),
        ] {
            let affine_tuple = Function {
                symbol: "octo_fn_affine_tuple".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = affine_tuple
                .export_signature(AbiFlavor::C, "affine_tuple")
                .expect("affine tuple C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        // D352: lists of tuple-backed Option/Result rows use the List class.
        for list_ty in [
            Type::List(Box::new(Type::Option(Box::new(Type::Tuple(vec![
                Type::Int,
                Type::Bool,
            ]))))),
            Type::List(Box::new(Type::Result(
                Box::new(Type::Tuple(vec![Type::Int, Type::Bool])),
                Box::new(Type::Tuple(vec![Type::Bool, Type::Int])),
            ))),
        ] {
            let list_value = Function {
                symbol: "octo_fn_tuple_enum_list".to_string(),
                entry: 0,
                params: vec![(VReg(0), list_ty.clone())],
                ret_ty: list_ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let list_sig = list_value
                .export_signature(AbiFlavor::C, "tuple_enum_list")
                .expect("tuple option/result list C signature");
            assert_eq!(list_sig.params[0].abi_class, AbiClass::List);
            assert_eq!(list_sig.ret_class, AbiClass::List);
        }
        for bad_ty in [
            Type::Tuple(vec![Type::Int, Type::Unit]),
            Type::Tuple(vec![Type::Int]),
            Type::List(Box::new(Type::Tuple(vec![Type::Int, Type::Unit]))),
            Type::List(Box::new(Type::Option(Box::new(Type::Tuple(vec![
                Type::Int,
                Type::Unit,
            ]))))),
            Type::List(Box::new(Type::Result(
                Box::new(Type::Tuple(vec![Type::Int, Type::Unit])),
                Box::new(Type::Int),
            ))),
        ] {
            let bad_tuple = Function {
                symbol: "octo_fn_bad_tuple".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad_ty.clone())],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            assert!(
                bad_tuple
                    .export_signature(AbiFlavor::C, "bad_tuple")
                    .is_err(),
                "{bad_ty:?}"
            );
        }

        let vector = Function {
            symbol: "octo_fn_vec".to_string(),
            entry: 0,
            params: vec![
                (
                    VReg(0),
                    Type::Vector {
                        elem: VectorElem::Int,
                        lanes: 2,
                    },
                ),
                (
                    VReg(1),
                    Type::Vector {
                        elem: VectorElem::Bool,
                        lanes: 4,
                    },
                ),
                (
                    VReg(2),
                    Type::List(Box::new(Type::Vector {
                        elem: VectorElem::Int,
                        lanes: 3,
                    })),
                ),
            ],
            ret_ty: Type::Vector {
                elem: VectorElem::Int,
                lanes: 1,
            },
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let vector_sig = vector
            .export_signature(AbiFlavor::C, "vec")
            .expect("scalar vector C signature");
        assert_eq!(
            vector_sig.render(),
            "export vec abi=C params=[<2 x i64>:scalar-vector/copy, <4 x i1>:scalar-vector/copy, list<<3 x i64>>:list/owned] ret=scalar-vector/copy"
        );
        assert_eq!(vector_sig.ret_ownership, AbiOwnership::Copy);

        let unsupported = Function {
            symbol: "octo_fn_vec_bad".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Vector {
                    elem: VectorElem::Int,
                    lanes: 17,
                },
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(unsupported.export_signature(AbiFlavor::C, "vec").is_err());
    }

    #[test]
    fn classifies_list_side_export_abi_signatures() {
        let list_int = Type::List(Box::new(Type::Int));
        let opt_list_int = Type::Option(Box::new(list_int.clone()));
        let opt_str = Type::Option(Box::new(Type::Str));
        let opt_opt_str = Type::Option(Box::new(opt_str.clone()));
        let result_a = Type::Result(Box::new(opt_list_int.clone()), Box::new(Type::Str));
        let result_b = Type::Result(Box::new(opt_str), Box::new(opt_list_int.clone()));
        let opt_result_c = Type::Option(Box::new(result_a));
        let opt_result_d = Type::Option(Box::new(Type::Result(
            Box::new(opt_opt_str),
            Box::new(opt_list_int.clone()),
        )));
        let opt_opt_list = Type::Option(Box::new(opt_list_int.clone()));
        let list_str = Type::List(Box::new(Type::Str));
        let result_sym = Type::Result(
            Box::new(Type::Option(Box::new(list_str.clone()))),
            Box::new(Type::Option(Box::new(list_str))),
        );
        let list_result_f = Type::List(Box::new(result_b));
        let bare_result_a = Type::Result(
            Box::new(Type::List(Box::new(Type::Int))),
            Box::new(Type::Str),
        );
        let bare_result_b = Type::Result(
            Box::new(Type::List(Box::new(Type::Str))),
            Box::new(Type::List(Box::new(Type::Int))),
        );
        let bare_opt_result = Type::Option(Box::new(bare_result_a.clone()));
        let bare_result_opt_list = Type::Result(
            Box::new(Type::Option(Box::new(Type::Str))),
            Box::new(Type::List(Box::new(Type::Int))),
        );
        let bare_opt_result_mixed = Type::Option(Box::new(Type::Result(
            Box::new(Type::List(Box::new(Type::Str))),
            Box::new(Type::Option(Box::new(Type::List(Box::new(Type::Int))))),
        )));
        let bare_rows_f = Type::List(Box::new(bare_result_a.clone()));
        for (ty, class) in [
            (result_a_for_class(), AbiClass::EnumResult),
            (
                Type::Result(
                    Box::new(Type::Option(Box::new(Type::Str))),
                    Box::new(opt_list_int.clone()),
                ),
                AbiClass::EnumResult,
            ),
            (opt_result_c, AbiClass::EnumOption),
            (opt_result_d, AbiClass::EnumOption),
            (opt_opt_list, AbiClass::EnumOption),
            (result_sym, AbiClass::EnumResult),
            (list_result_f, AbiClass::List),
            (bare_result_a, AbiClass::EnumResult),
            (bare_result_b, AbiClass::EnumResult),
            (bare_opt_result, AbiClass::EnumOption),
            (bare_result_opt_list, AbiClass::EnumResult),
            (bare_opt_result_mixed, AbiClass::EnumOption),
            (bare_rows_f, AbiClass::List),
        ] {
            let function = Function {
                symbol: "octo_fn_list_side".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = function
                .export_signature(AbiFlavor::C, "list_side")
                .expect("D455 list side C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        for bad in [
            Type::Result(
                Box::new(Type::List(Box::new(Type::Int))),
                Box::new(Type::Vector {
                    elem: VectorElem::Int,
                    lanes: 17,
                }),
            ),
            Type::Option(Box::new(Type::Result(
                Box::new(Type::Str),
                Box::new(Type::List(Box::new(Type::Vector {
                    elem: VectorElem::Int,
                    lanes: 17,
                }))),
            ))),
        ] {
            let function = Function {
                symbol: "octo_fn_bad_list_side".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad.clone())],
                ret_ty: Type::Unit,
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            assert!(
                function
                    .export_signature(AbiFlavor::C, "bad_list_side")
                    .is_err(),
                "{bad:?}"
            );
        }
    }

    fn result_a_for_class() -> Type {
        Type::Result(
            Box::new(Type::Option(Box::new(Type::List(Box::new(Type::Int))))),
            Box::new(Type::Str),
        )
    }

    #[test]
    fn classifies_option_and_result_export_abi_signatures() {
        let function = Function {
            symbol: "octo_fn_options".to_string(),
            entry: 0,
            params: vec![
                (VReg(0), Type::Option(Box::new(Type::Int))),
                (VReg(1), Type::Option(Box::new(Type::Str))),
                (
                    VReg(2),
                    Type::Option(Box::new(Type::List(Box::new(Type::Bool)))),
                ),
                (
                    VReg(3),
                    Type::Result(Box::new(Type::Int), Box::new(Type::Bool)),
                ),
                (
                    VReg(4),
                    Type::Result(Box::new(Type::Str), Box::new(Type::Str)),
                ),
            ],
            ret_ty: Type::Result(Box::new(Type::Str), Box::new(Type::Str)),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let c = function
            .export_signature(AbiFlavor::C, "options")
            .expect("C option/result signature");
        assert_eq!(
            c.render(),
            "export options abi=C params=[option<i64>:scalar-option/copy, option<str>:str-option/owned, option<list<i1>>:list-option/owned, result<i64, i1>:scalar-result/copy, result<str, str>:str-result/owned] ret=str-result/caller-owned"
        );
        assert_eq!(c.params[1].ownership, AbiOwnership::Owned);
        assert_eq!(c.params[4].ownership, AbiOwnership::Owned);
        assert_eq!(c.ret_ownership, AbiOwnership::CallerOwned);

        let rust = function
            .export_signature(AbiFlavor::Rust, "options")
            .expect_err("Rust ABI rejects option/result");
        assert!(rust.iter().any(|error| error.contains("option<i64>")));
        assert!(rust.iter().any(|error| error.contains("return type")));

        let vector_option = Function {
            symbol: "octo_fn_vector_option".to_string(),
            entry: 0,
            params: vec![
                (
                    VReg(0),
                    Type::Option(Box::new(Type::Vector {
                        elem: VectorElem::Int,
                        lanes: 4,
                    })),
                ),
                (
                    VReg(1),
                    Type::Result(
                        Box::new(Type::Vector {
                            elem: VectorElem::Int,
                            lanes: 4,
                        }),
                        Box::new(Type::Vector {
                            elem: VectorElem::Bool,
                            lanes: 2,
                        }),
                    ),
                ),
            ],
            ret_ty: Type::Option(Box::new(Type::Vector {
                elem: VectorElem::Bool,
                lanes: 1,
            })),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let vector = vector_option
            .export_signature(AbiFlavor::C, "vector")
            .expect("C vector option/result signature");
        assert_eq!(
            vector.render(),
            "export vector abi=C params=[option<<4 x i64>>:vector-option/copy, result<<4 x i64>, <2 x i1>>:vector-result/copy] ret=vector-option/copy"
        );

        let unsupported_option = Function {
            symbol: "octo_fn_bad_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Vector {
                    elem: VectorElem::Int,
                    lanes: 17,
                })),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            unsupported_option
                .export_signature(AbiFlavor::C, "bad_option")
                .is_err()
        );

        let nested_option = Function {
            symbol: "octo_fn_nested_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Option(Box::new(Type::Int)))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested = nested_option
            .export_signature(AbiFlavor::C, "nested_option")
            .expect("nested scalar option C signature");
        assert_eq!(nested.params[0].abi_class, AbiClass::NestedScalarOption);
        assert_eq!(nested.params[0].ownership, AbiOwnership::Copy);
        let nested_rows = Function {
            symbol: "octo_fn_nested_option_rows".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::List(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    Type::Int,
                )))))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_rows_sig = nested_rows
            .export_signature(AbiFlavor::C, "nested_option_rows")
            .expect("nested scalar option list C signature");
        assert_eq!(nested_rows_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(nested_rows_sig.params[0].ownership, AbiOwnership::Owned);
        let depth3_option = Function {
            symbol: "octo_fn_depth3_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    Type::Int,
                )))))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let depth3 = depth3_option
            .export_signature(AbiFlavor::C, "depth3_option")
            .expect("depth-3 nested scalar option C signature");
        assert_eq!(depth3.params[0].abi_class, AbiClass::NestedScalarOption);
        assert_eq!(depth3.params[0].ownership, AbiOwnership::Copy);
        let depth4_option = Function {
            symbol: "octo_fn_depth4_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    Type::Option(Box::new(Type::Int)),
                )))))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let depth4 = depth4_option
            .export_signature(AbiFlavor::C, "depth4_option")
            .expect("depth-4 nested scalar option C signature");
        assert_eq!(depth4.params[0].abi_class, AbiClass::NestedScalarOption);
        assert_eq!(depth4.params[0].ownership, AbiOwnership::Copy);
        let depth5_option = Function {
            symbol: "octo_fn_depth5_option".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Option(Box::new(Type::Option(Box::new(Type::Option(Box::new(
                    Type::Option(Box::new(Type::Option(Box::new(Type::Int)))),
                )))))),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let depth5 = depth5_option
            .export_signature(AbiFlavor::C, "depth5_option")
            .expect("depth-5 nested scalar option C signature");
        assert_eq!(depth5.params[0].abi_class, AbiClass::NestedScalarOption);
        assert_eq!(depth5.params[0].ownership, AbiOwnership::Copy);
        let mut affine_nested_option_ty = Type::Str;
        for _ in 0..64 {
            affine_nested_option_ty = Type::Option(Box::new(affine_nested_option_ty));
        }
        let affine_nested_option = Function {
            symbol: "octo_fn_affine_nested_option".to_string(),
            entry: 0,
            params: vec![(VReg(0), affine_nested_option_ty)],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            affine_nested_option
                .export_signature(AbiFlavor::C, "affine_nested_option")
                .is_err()
        );

        // D359: mixed scalar/Str Result values are accepted as owned
        // affine C-ABI aggregates; mixed Str/List payloads stay unsupported.
        let mixed_result = Function {
            symbol: "octo_fn_mixed_result".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(Box::new(Type::Str), Box::new(Type::Int)),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let mixed_sig = mixed_result
            .export_signature(AbiFlavor::C, "mixed_result")
            .expect("mixed result C signature");
        assert_eq!(mixed_sig.params[0].abi_class, AbiClass::MixedStrResult);
        assert_eq!(mixed_sig.params[0].ownership, AbiOwnership::Owned);
        // D360: mixed scalar/Str Result values as C-ABI list rows.
        let mixed_list_ty = Type::List(Box::new(Type::Result(
            Box::new(Type::Str),
            Box::new(Type::Bool),
        )));
        let mixed_list = Function {
            symbol: "octo_fn_mixed_result_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), mixed_list_ty.clone())],
            ret_ty: mixed_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let mixed_list_sig = mixed_list
            .export_signature(AbiFlavor::C, "mixed_result_list")
            .expect("mixed result list C signature");
        assert_eq!(mixed_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(mixed_list_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(mixed_list_sig.ret_class, AbiClass::List);
        assert_eq!(mixed_list_sig.ret_ownership, AbiOwnership::CallerOwned);
        // D366: Option over mixed scalar/Str Result values and list rows.
        let mixed_opt_ty = Type::Option(Box::new(Type::Result(
            Box::new(Type::Int),
            Box::new(Type::Str),
        )));
        let mixed_opt = Function {
            symbol: "octo_fn_mixed_result_option".to_string(),
            entry: 0,
            params: vec![(VReg(0), mixed_opt_ty.clone())],
            ret_ty: mixed_opt_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let mixed_opt_sig = mixed_opt
            .export_signature(AbiFlavor::C, "mixed_result_option")
            .expect("mixed result option C signature");
        assert_eq!(
            mixed_opt_sig.params[0].abi_class,
            AbiClass::MixedResultOption
        );
        assert_eq!(mixed_opt_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(mixed_opt_sig.ret_class, AbiClass::MixedResultOption);
        assert_eq!(mixed_opt_sig.ret_ownership, AbiOwnership::CallerOwned);
        let mixed_opt_list_ty = Type::List(Box::new(Type::Option(Box::new(Type::Result(
            Box::new(Type::Str),
            Box::new(Type::Bool),
        )))));
        let mixed_opt_list = Function {
            symbol: "octo_fn_mixed_result_option_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), mixed_opt_list_ty.clone())],
            ret_ty: mixed_opt_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let mixed_opt_list_sig = mixed_opt_list
            .export_signature(AbiFlavor::C, "mixed_result_option_list")
            .expect("mixed result option list C signature");
        assert_eq!(mixed_opt_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(mixed_opt_list_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(mixed_opt_list_sig.ret_class, AbiClass::List);
        assert_eq!(mixed_opt_list_sig.ret_ownership, AbiOwnership::CallerOwned);
        // D374: Option over asymmetric option-string Result values and rows.
        for (name, ok, err) in [
            (
                "opt_optstr_res",
                Box::new(Type::Option(Box::new(Type::Str))) as Box<Type>,
                Box::new(Type::Str) as Box<Type>,
            ),
            (
                "opt_str_optres",
                Box::new(Type::Str) as Box<Type>,
                Box::new(Type::Option(Box::new(Type::Str))) as Box<Type>,
            ),
        ] {
            let ty = Type::Option(Box::new(Type::Result(ok, err)));
            let value = Function {
                symbol: format!("octo_fn_{name}"),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = value
                .export_signature(AbiFlavor::C, name)
                .expect("option option-str result C signature");
            assert_eq!(sig.params[0].abi_class, AbiClass::OptionStrResultOption);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, AbiClass::OptionStrResultOption);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            let row = Function {
                symbol: format!("octo_fn_{name}_row"),
                entry: 0,
                params: vec![(VReg(0), Type::List(Box::new(ty.clone())))],
                ret_ty: Type::List(Box::new(ty)),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = row
                .export_signature(AbiFlavor::C, &format!("{name}_row"))
                .expect("option option-str result row C signature");
            assert_eq!(sig.params[0].abi_class, AbiClass::List);
            assert_eq!(sig.ret_class, AbiClass::List);
        }
        let bad_mixed_result = Function {
            symbol: "octo_fn_bad_mixed_result".to_string(),
            entry: 0,
            params: vec![(
                VReg(0),
                Type::Result(
                    Box::new(Type::Str),
                    Box::new(Type::List(Box::new(Type::Vector {
                        elem: VectorElem::Int,
                        lanes: 17,
                    }))),
                ),
            )],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_mixed_result
                .export_signature(AbiFlavor::C, "bad_mixed_result")
                .is_err()
        );

        // D368: direct nested affine Option[Option[Str]] values and rows.
        let nested_str_opt_ty = Type::Option(Box::new(Type::Option(Box::new(Type::Str))));
        let nested_str_opt = Function {
            symbol: "octo_fn_nested_str_option".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt_ty.clone())],
            ret_ty: nested_str_opt_ty.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt_sig = nested_str_opt
            .export_signature(AbiFlavor::C, "nested_str_option")
            .expect("nested str option C signature");
        assert_eq!(
            nested_str_opt_sig.params[0].abi_class,
            AbiClass::NestedStrOption
        );
        assert_eq!(nested_str_opt_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(nested_str_opt_sig.ret_class, AbiClass::NestedStrOption);
        assert_eq!(nested_str_opt_sig.ret_ownership, AbiOwnership::CallerOwned);
        let nested_str_opt_list_ty = Type::List(Box::new(nested_str_opt_ty.clone()));
        let nested_str_opt_list = Function {
            symbol: "octo_fn_nested_str_option_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt_list_ty.clone())],
            ret_ty: nested_str_opt_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt_list_sig = nested_str_opt_list
            .export_signature(AbiFlavor::C, "nested_str_option_list")
            .expect("nested str option list C signature");
        assert_eq!(nested_str_opt_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(
            nested_str_opt_list_sig.params[0].ownership,
            AbiOwnership::Owned
        );
        assert_eq!(nested_str_opt_list_sig.ret_class, AbiClass::List);
        assert_eq!(
            nested_str_opt_list_sig.ret_ownership,
            AbiOwnership::CallerOwned
        );
        let nested_str_opt3_ty = Type::Option(Box::new(nested_str_opt_ty.clone()));
        let nested_str_opt3 = Function {
            symbol: "octo_fn_nested_str_option3".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt3_ty.clone())],
            ret_ty: nested_str_opt3_ty.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt3_sig = nested_str_opt3
            .export_signature(AbiFlavor::C, "nested_str_option3")
            .expect("nested str option depth-3 C signature");
        assert_eq!(
            nested_str_opt3_sig.params[0].abi_class,
            AbiClass::NestedStrOption
        );
        assert_eq!(nested_str_opt3_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(nested_str_opt3_sig.ret_class, AbiClass::NestedStrOption);
        assert_eq!(nested_str_opt3_sig.ret_ownership, AbiOwnership::CallerOwned);
        let nested_str_opt3_list_ty = Type::List(Box::new(nested_str_opt3_ty.clone()));
        let nested_str_opt3_list = Function {
            symbol: "octo_fn_nested_str_option3_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt3_list_ty.clone())],
            ret_ty: nested_str_opt3_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt3_list_sig = nested_str_opt3_list
            .export_signature(AbiFlavor::C, "nested_str_option3_list")
            .expect("nested str option depth-3 list C signature");
        assert_eq!(nested_str_opt3_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(nested_str_opt3_list_sig.ret_class, AbiClass::List);
        let nested_str_opt4_ty = Type::Option(Box::new(nested_str_opt3_ty.clone()));
        let nested_str_opt4 = Function {
            symbol: "octo_fn_nested_str_option4".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt4_ty.clone())],
            ret_ty: nested_str_opt4_ty.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt4_sig = nested_str_opt4
            .export_signature(AbiFlavor::C, "nested_str_option4")
            .expect("nested str option depth-4 C signature");
        assert_eq!(
            nested_str_opt4_sig.params[0].abi_class,
            AbiClass::NestedStrOption
        );
        assert_eq!(nested_str_opt4_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(nested_str_opt4_sig.ret_class, AbiClass::NestedStrOption);
        assert_eq!(nested_str_opt4_sig.ret_ownership, AbiOwnership::CallerOwned);
        let nested_str_opt4_list_ty = Type::List(Box::new(nested_str_opt4_ty.clone()));
        let nested_str_opt4_list = Function {
            symbol: "octo_fn_nested_str_option4_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt4_list_ty.clone())],
            ret_ty: nested_str_opt4_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt4_list_sig = nested_str_opt4_list
            .export_signature(AbiFlavor::C, "nested_str_option4_list")
            .expect("nested str option depth-4 list C signature");
        assert_eq!(nested_str_opt4_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(nested_str_opt4_list_sig.ret_class, AbiClass::List);
        let nested_str_opt5_ty = Type::Option(Box::new(nested_str_opt4_ty.clone()));
        let nested_str_opt5 = Function {
            symbol: "octo_fn_nested_str_option5".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt5_ty.clone())],
            ret_ty: nested_str_opt5_ty.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt5_sig = nested_str_opt5
            .export_signature(AbiFlavor::C, "nested_str_option5")
            .expect("nested str option depth-5 C signature");
        assert_eq!(
            nested_str_opt5_sig.params[0].abi_class,
            AbiClass::NestedStrOption
        );
        assert_eq!(nested_str_opt5_sig.params[0].ownership, AbiOwnership::Owned);
        assert_eq!(nested_str_opt5_sig.ret_class, AbiClass::NestedStrOption);
        assert_eq!(nested_str_opt5_sig.ret_ownership, AbiOwnership::CallerOwned);
        let nested_str_opt5_list_ty = Type::List(Box::new(nested_str_opt5_ty));
        let nested_str_opt5_list = Function {
            symbol: "octo_fn_nested_str_option5_list".to_string(),
            entry: 0,
            params: vec![(VReg(0), nested_str_opt5_list_ty.clone())],
            ret_ty: nested_str_opt5_list_ty,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let nested_str_opt5_list_sig = nested_str_opt5_list
            .export_signature(AbiFlavor::C, "nested_str_option5_list")
            .expect("nested str option depth-5 list C signature");
        assert_eq!(nested_str_opt5_list_sig.params[0].abi_class, AbiClass::List);
        assert_eq!(nested_str_opt5_list_sig.ret_class, AbiClass::List);
        let mut bad_nested_str_opt_ty = Type::Str;
        for _ in 0..64 {
            bad_nested_str_opt_ty = Type::Option(Box::new(bad_nested_str_opt_ty));
        }
        let bad_nested_str_opt = Function {
            symbol: "octo_fn_bad_nested_str_option".to_string(),
            entry: 0,
            params: vec![(VReg(0), bad_nested_str_opt_ty)],
            ret_ty: Type::Unit,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        assert!(
            bad_nested_str_opt
                .export_signature(AbiFlavor::C, "bad_nested_str_option")
                .is_err()
        );
    }

    #[test]
    fn verifies_option_and_result_literals_and_matches() {
        let option_ty = Type::Option(Box::new(Type::Int));
        let result_ty = Type::Result(Box::new(Type::Int), Box::new(Type::Bool));
        let program = Program {
            functions: vec![
                Function {
                    symbol: "octo_fn_opt".to_string(),
                    entry: 0,
                    params: vec![(VReg(0), option_ty.clone())],
                    ret_ty: Type::Int,
                    blocks: vec![
                        Block {
                            id: 0,
                            insts: Vec::new(),
                            terminator: Terminator::Match {
                                scrutinee: VReg(0),
                                ty: option_ty.clone(),
                                arms: vec![
                                    MatchArm {
                                        variant: 0,
                                        bindings: vec![VReg(1)],
                                        target: 1,
                                    },
                                    MatchArm {
                                        variant: 1,
                                        bindings: vec![],
                                        target: 2,
                                    },
                                ],
                            },
                        },
                        Block {
                            id: 1,
                            insts: Vec::new(),
                            terminator: Terminator::Return(Some(VReg(1))),
                        },
                        Block {
                            id: 2,
                            insts: vec![Inst {
                                result: Some(VReg(2)),
                                op: Op::ConstInt(0),
                            }],
                            terminator: Terminator::Return(Some(VReg(2))),
                        },
                    ],
                },
                Function {
                    symbol: "octo_fn_res".to_string(),
                    entry: 0,
                    params: vec![(VReg(0), result_ty.clone())],
                    ret_ty: Type::Int,
                    blocks: vec![
                        Block {
                            id: 0,
                            insts: Vec::new(),
                            terminator: Terminator::Match {
                                scrutinee: VReg(0),
                                ty: result_ty.clone(),
                                arms: vec![
                                    MatchArm {
                                        variant: 0,
                                        bindings: vec![VReg(1)],
                                        target: 1,
                                    },
                                    MatchArm {
                                        variant: 1,
                                        bindings: vec![VReg(2)],
                                        target: 2,
                                    },
                                ],
                            },
                        },
                        Block {
                            id: 1,
                            insts: Vec::new(),
                            terminator: Terminator::Return(Some(VReg(1))),
                        },
                        Block {
                            id: 2,
                            insts: vec![Inst {
                                result: Some(VReg(3)),
                                op: Op::ConstInt(0),
                            }],
                            terminator: Terminator::Return(Some(VReg(3))),
                        },
                    ],
                },
                Function {
                    symbol: "octo_fn_make_opt".to_string(),
                    entry: 0,
                    params: vec![],
                    ret_ty: option_ty.clone(),
                    blocks: vec![Block {
                        id: 0,
                        insts: vec![
                            Inst {
                                result: Some(VReg(0)),
                                op: Op::ConstInt(7),
                            },
                            Inst {
                                result: Some(VReg(1)),
                                op: Op::EnumLit {
                                    ty: option_ty.clone(),
                                    variant: 0,
                                    fields: vec![VReg(0)],
                                },
                            },
                        ],
                        terminator: Terminator::Return(Some(VReg(1))),
                    }],
                },
            ],
            externs: vec![],
        };
        program
            .verify()
            .expect("valid Option/Result literals and matches");
        let printed = program.print();
        assert!(printed.contains("option<i64>"));
        assert!(printed.contains("result<i64, i1>"));
        assert!(printed.contains("v1 = enum.lit.0 : option<i64> [v0]"));
        assert!(printed.contains("match v0: option<i64>"));

        let mut bad = program.clone();
        if let Terminator::Match { arms, .. } = &mut bad.functions[0].blocks[0].terminator {
            arms.pop();
        }
        let errors = bad.verify().expect_err("Option must be exhaustive");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("match on option<i64> is missing variant 1"))
        );

        let mut bad = program.clone();
        bad.functions[2].blocks[0].insts[1].op = Op::EnumLit {
            ty: Type::Result(Box::new(Type::Int), Box::new(Type::Bool)),
            variant: 2,
            fields: vec![VReg(0)],
        };
        let errors = bad.verify().expect_err("Result has only variants 0 and 1");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("has no variant 2"))
        );
    }

    #[test]
    fn classifies_nested_scalar_affine_tuple_signatures() {
        let inner = Type::Struct {
            name: "Inner".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let nest = Type::Tuple(vec![inner.clone(), Type::Str]);
        let stup = Type::Tuple(vec![Type::Tuple(vec![Type::Int, Type::Bool]), Type::Str]);
        let vec = Type::Tuple(vec![
            Type::Vector {
                elem: VectorElem::Bool,
                lanes: 2,
            },
            Type::Str,
        ]);
        let nested = Type::Tuple(vec![Type::Int, Type::Tuple(vec![inner.clone(), Type::Str])]);
        let big = Type::Tuple(vec![
            Type::Int,
            inner.clone(),
            Type::Tuple(vec![Type::Int, Type::Bool]),
            Type::Vector {
                elem: VectorElem::Int,
                lanes: 3,
            },
            Type::Str,
            Type::Bool,
        ]);
        for ty in [nest.clone(), stup, vec, nested, big.clone()] {
            for (param_ty, class) in [
                (ty.clone(), AbiClass::AffineTuple),
                (Type::Option(Box::new(ty.clone())), AbiClass::TupleOption),
                (
                    Type::Result(Box::new(ty.clone()), Box::new(nest.clone())),
                    AbiClass::TupleResult,
                ),
                (Type::List(Box::new(ty.clone())), AbiClass::List),
            ] {
                let function = Function {
                    symbol: "octo_fn_nested_affine_tuple".to_string(),
                    entry: 0,
                    params: vec![(VReg(0), param_ty.clone())],
                    ret_ty: param_ty.clone(),
                    blocks: vec![Block {
                        id: 0,
                        insts: Vec::new(),
                        terminator: Terminator::Return(None),
                    }],
                };
                let sig = function
                    .export_signature(AbiFlavor::C, "nested_affine_tuple")
                    .expect("nested scalar affine tuple C signature");
                assert_eq!(sig.params[0].abi_class, class);
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_class, class);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            }
        }
        let label = Type::Struct {
            name: "Label".to_string(),
            fields: vec![Type::Str, Type::List(Box::new(Type::Int))],
        };
        // A scalar-payload user enum element makes the tuple scalar (D447).
        let scalar_enum_tuple = Type::Tuple(vec![
            Type::Enum {
                name: "E".to_string(),
                variants: vec![vec![Type::Int]],
            },
            Type::Int,
        ]);
        assert_eq!(
            c_abi_class(&scalar_enum_tuple),
            AbiClass::ScalarTuple,
            "{scalar_enum_tuple}"
        );
        for bad in [
            Type::Tuple(vec![label.clone(), Type::Str]),
            Type::Tuple(vec![Type::List(Box::new(Type::Int)), Type::Str]),
            Type::Tuple(vec![Type::Option(Box::new(Type::Int)), Type::Str]),
            Type::Tuple(vec![Type::Int, Type::Tuple(vec![label, Type::Int])]),
        ] {
            assert_eq!(c_abi_class(&bad), AbiClass::Unsupported, "{bad}");
        }
    }

    #[test]
    fn classifies_nested_affine_tuple_struct_fields() {
        let inner = Type::Struct {
            name: "Inner".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let rec = Type::Struct {
            name: "Rec".to_string(),
            fields: vec![
                Type::Int,
                Type::Tuple(vec![inner.clone(), Type::Str]),
                Type::Str,
            ],
        };
        let deep = Type::Struct {
            name: "Deep".to_string(),
            fields: vec![
                Type::Bool,
                Type::Tuple(vec![Type::Int, Type::Tuple(vec![inner.clone(), Type::Str])]),
                Type::Str,
            ],
        };
        let mix = Type::Struct {
            name: "Mix".to_string(),
            fields: vec![
                Type::Int,
                Type::Tuple(vec![
                    Type::Tuple(vec![Type::Int, Type::Bool]),
                    Type::Tuple(vec![
                        Type::Vector {
                            elem: VectorElem::Bool,
                            lanes: 2,
                        },
                        Type::Str,
                    ]),
                ]),
                Type::Str,
            ],
        };
        for ty in [rec.clone(), deep.clone(), mix] {
            for (param_ty, class) in [
                (ty.clone(), AbiClass::AffineUserStruct),
                (Type::Option(Box::new(ty.clone())), AbiClass::StructOption),
                (
                    Type::Result(Box::new(ty.clone()), Box::new(rec.clone())),
                    AbiClass::StructResult,
                ),
                (Type::List(Box::new(ty.clone())), AbiClass::List),
            ] {
                let function = Function {
                    symbol: "octo_fn_nested_affine_tuple_struct".to_string(),
                    entry: 0,
                    params: vec![(VReg(0), param_ty.clone())],
                    ret_ty: param_ty.clone(),
                    blocks: vec![Block {
                        id: 0,
                        insts: Vec::new(),
                        terminator: Terminator::Return(None),
                    }],
                };
                let sig = function
                    .export_signature(AbiFlavor::C, "nested_affine_tuple_struct")
                    .expect("nested affine tuple struct C signature");
                assert_eq!(sig.params[0].abi_class, class);
                assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
                assert_eq!(sig.ret_class, class);
                assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
            }
        }
        let bad_no_str = Type::Struct {
            name: "BadNoStr".to_string(),
            fields: vec![
                Type::Int,
                Type::Tuple(vec![inner.clone(), Type::Int]),
                Type::Str,
            ],
        };
        assert_eq!(c_abi_class(&bad_no_str), AbiClass::AffineUserStruct);
        let label = Type::Struct {
            name: "Label".to_string(),
            fields: vec![Type::Str, Type::List(Box::new(Type::Int))],
        };
        for bad in [
            Type::Struct {
                name: "BadAffTuple".to_string(),
                fields: vec![Type::Int, Type::Tuple(vec![label, Type::Str]), Type::Str],
            },
            Type::Struct {
                name: "BadListTuple".to_string(),
                fields: vec![
                    Type::Int,
                    Type::Tuple(vec![Type::List(Box::new(Type::Int)), Type::Str]),
                    Type::Str,
                ],
            },
        ] {
            assert_eq!(c_abi_class(&bad), AbiClass::Unsupported, "{bad}");
        }
    }

    #[test]
    fn classifies_nested_affine_tuple_enum_fields() {
        let inner = Type::Struct {
            name: "Inner".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let ev = Type::Enum {
            name: "Ev".to_string(),
            variants: vec![
                vec![],
                vec![Type::Str],
                vec![Type::Int, Type::Bool, Type::Str],
                vec![Type::Str, Type::Tuple(vec![Type::Int, Type::Str])],
                vec![
                    Type::Tuple(vec![Type::Bool, Type::Tuple(vec![inner, Type::Str])]),
                    Type::Str,
                ],
                vec![
                    Type::Str,
                    Type::Tuple(vec![
                        Type::Tuple(vec![Type::Int, Type::Bool]),
                        Type::Tuple(vec![
                            Type::Vector {
                                elem: VectorElem::Bool,
                                lanes: 2,
                            },
                            Type::Str,
                        ]),
                    ]),
                ],
            ],
        };
        for (ty, class) in [
            (ev.clone(), AbiClass::AffineUserEnum),
            (Type::Option(Box::new(ev.clone())), AbiClass::EnumOption),
            (
                Type::Result(Box::new(ev.clone()), Box::new(ev.clone())),
                AbiClass::EnumResult,
            ),
            (Type::List(Box::new(ev.clone())), AbiClass::List),
            (
                Type::List(Box::new(Type::Option(Box::new(ev.clone())))),
                AbiClass::List,
            ),
        ] {
            let function = Function {
                symbol: "octo_fn_nested_affine_tuple_enum".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = function
                .export_signature(AbiFlavor::C, "nested_affine_tuple_enum")
                .expect("nested affine tuple enum C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        let label = Type::Struct {
            name: "Label".to_string(),
            fields: vec![Type::Str, Type::List(Box::new(Type::Int))],
        };
        for bad in [
            Type::Enum {
                name: "BadA".to_string(),
                variants: vec![vec![Type::Str, label.clone()]],
            },
            Type::Enum {
                name: "BadB".to_string(),
                variants: vec![vec![Type::Str, Type::Tuple(vec![label, Type::Str])]],
            },
            Type::Enum {
                name: "BadC".to_string(),
                variants: vec![vec![Type::Str, Type::List(Box::new(Type::Int))]],
            },
            Type::Enum {
                name: "BadD".to_string(),
                variants: vec![vec![
                    Type::Str,
                    Type::Enum {
                        name: "Inner".to_string(),
                        variants: vec![vec![Type::Option(Box::new(Type::Int))]],
                    },
                ]],
            },
        ] {
            let function = Function {
                symbol: "octo_fn_bad_affine_tuple_enum".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad.clone())],
                ret_ty: bad.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            assert!(
                function
                    .export_signature(AbiFlavor::C, "bad_affine_tuple_enum")
                    .is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn classifies_nested_affine_struct_enum_fields() {
        let small = Type::Struct {
            name: "Small".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let leaf = Type::Struct {
            name: "Leaf".to_string(),
            fields: vec![Type::Int, Type::Str, small.clone()],
        };
        let tone = Type::Enum {
            name: "Tone".to_string(),
            variants: vec![vec![], vec![Type::Str], vec![Type::Int, Type::Str]],
        };
        let box_ty = Type::Struct {
            name: "Box".to_string(),
            fields: vec![
                tone.clone(),
                leaf.clone(),
                Type::Bool,
                Type::Str,
                Type::Tuple(vec![Type::Int, Type::Str]),
            ],
        };
        let tree = Type::Enum {
            name: "Tree".to_string(),
            variants: vec![
                vec![],
                vec![box_ty.clone()],
                vec![tone.clone(), leaf.clone()],
                vec![Type::Str, Type::Tuple(vec![Type::Bool, Type::Str])],
            ],
        };
        for (ty, class) in [
            (leaf.clone(), AbiClass::AffineUserStruct),
            (tone.clone(), AbiClass::AffineUserEnum),
            (box_ty.clone(), AbiClass::AffineUserStruct),
            (tree.clone(), AbiClass::AffineUserEnum),
            (
                Type::Option(Box::new(box_ty.clone())),
                AbiClass::StructOption,
            ),
            (Type::Option(Box::new(tree.clone())), AbiClass::EnumOption),
            (
                Type::Result(Box::new(tree.clone()), Box::new(tree.clone())),
                AbiClass::EnumResult,
            ),
            (Type::List(Box::new(box_ty.clone())), AbiClass::List),
            (
                Type::List(Box::new(Type::Option(Box::new(tree.clone())))),
                AbiClass::List,
            ),
        ] {
            let function = Function {
                symbol: "octo_fn_nested_affine_struct_enum".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = function
                .export_signature(AbiFlavor::C, "nested_affine_struct_enum")
                .expect("nested affine struct enum C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        let bad_enum = Type::Enum {
            name: "BadE".to_string(),
            variants: vec![vec![Type::Option(Box::new(Type::Int))]],
        };
        for bad in [
            Type::Struct {
                name: "BadOption".to_string(),
                fields: vec![Type::Str, Type::Option(Box::new(Type::Int))],
            },
            Type::Struct {
                name: "BadList".to_string(),
                fields: vec![Type::Str, Type::List(Box::new(Type::Int))],
            },
            Type::Struct {
                name: "BadScalarEnum".to_string(),
                fields: vec![Type::Str, bad_enum],
            },
            Type::Enum {
                name: "BadTupleEnum".to_string(),
                variants: vec![vec![
                    Type::Str,
                    Type::Tuple(vec![
                        Type::Struct {
                            name: "Label".to_string(),
                            fields: vec![Type::Str, Type::List(Box::new(Type::Int))],
                        },
                        Type::Str,
                    ]),
                ]],
            },
        ] {
            let function = Function {
                symbol: "octo_fn_bad_nested_affine_struct_enum".to_string(),
                entry: 0,
                params: vec![(VReg(0), bad.clone())],
                ret_ty: bad.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            assert!(
                function
                    .export_signature(AbiFlavor::C, "bad_nested_affine_struct_enum")
                    .is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn classifies_affine_tuple_affine_struct_enum_elements() {
        let small = Type::Struct {
            name: "Small".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let label = Type::Struct {
            name: "Label".to_string(),
            fields: vec![Type::Str],
        };
        let tone = Type::Enum {
            name: "Tone".to_string(),
            variants: vec![vec![], vec![Type::Str], vec![Type::Int, Type::Str]],
        };
        let lt = Type::Tuple(vec![label.clone(), tone.clone()]);
        let ts = Type::Tuple(vec![tone, Type::Str]);
        for (ty, class) in [
            (lt.clone(), AbiClass::AffineTuple),
            (Type::Option(Box::new(lt.clone())), AbiClass::TupleOption),
            (
                Type::Result(Box::new(lt.clone()), Box::new(ts)),
                AbiClass::TupleResult,
            ),
            (Type::List(Box::new(lt.clone())), AbiClass::List),
        ] {
            let function = Function {
                symbol: "octo_fn_affine_tuple_affine_struct_enum".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = function
                .export_signature(AbiFlavor::C, "affine_tuple_affine_struct_enum")
                .expect("affine tuple affine struct/enum element C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        let bad_aff = Type::Struct {
            name: "BadAff".to_string(),
            fields: vec![Type::Str, Type::List(Box::new(Type::Int))],
        };
        let scalar_enum = Type::Enum {
            name: "SE".to_string(),
            variants: vec![vec![]],
        };
        let se_str = Type::Tuple(vec![scalar_enum.clone(), Type::Str]);
        assert_eq!(c_abi_class(&se_str), AbiClass::AffineTuple);
        let small_int = Type::Tuple(vec![small, Type::Int]);
        assert_eq!(c_abi_class(&small_int), AbiClass::ScalarTuple);
        let se_int = Type::Tuple(vec![scalar_enum, Type::Int]);
        assert_eq!(c_abi_class(&se_int), AbiClass::ScalarTuple, "{se_int}");
        let bad = Type::Tuple(vec![bad_aff, Type::Str]);
        assert_eq!(c_abi_class(&bad), AbiClass::Unsupported, "{bad}");
    }

    #[test]
    fn classifies_affine_scalar_user_enum_fields_and_elements() {
        let se = Type::Enum {
            name: "SE".to_string(),
            variants: vec![vec![]],
        };
        let se2 = Type::Enum {
            name: "SE2".to_string(),
            variants: vec![
                vec![],
                vec![Type::Int, Type::Bool],
                vec![Type::Int, Type::Int, Type::Int],
            ],
        };
        let tone = Type::Enum {
            name: "Tone".to_string(),
            variants: vec![vec![], vec![Type::Str]],
        };
        let slot = Type::Struct {
            name: "Slot".to_string(),
            fields: vec![Type::Str, se2.clone()],
        };
        let choice = Type::Enum {
            name: "Choice".to_string(),
            variants: vec![vec![Type::Str], vec![se2.clone(), Type::Int]],
        };
        let se_str = Type::Tuple(vec![se.clone(), Type::Str]);
        let se2_str = Type::Tuple(vec![se2.clone(), Type::Str]);
        let se2_tone = Type::Tuple(vec![se2, tone]);
        for (ty, class) in [
            (slot, AbiClass::AffineUserStruct),
            (choice, AbiClass::AffineUserEnum),
            (se_str, AbiClass::AffineTuple),
            (se2_str, AbiClass::AffineTuple),
            (se2_tone, AbiClass::AffineTuple),
        ] {
            let function = Function {
                symbol: "octo_fn_affine_scalar_enum".to_string(),
                entry: 0,
                params: vec![(VReg(0), ty.clone())],
                ret_ty: ty.clone(),
                blocks: vec![Block {
                    id: 0,
                    insts: Vec::new(),
                    terminator: Terminator::Return(None),
                }],
            };
            let sig = function
                .export_signature(AbiFlavor::C, "affine_scalar_enum")
                .expect("affine scalar enum field C signature");
            assert_eq!(sig.params[0].abi_class, class);
            assert_eq!(sig.params[0].ownership, AbiOwnership::Owned);
            assert_eq!(sig.ret_class, class);
            assert_eq!(sig.ret_ownership, AbiOwnership::CallerOwned);
        }
        let plain_slot = Type::Struct {
            name: "PlainSlot".to_string(),
            fields: vec![se.clone(), Type::Int],
        };
        let plain_enum = Type::Enum {
            name: "PlainE".to_string(),
            variants: vec![vec![se.clone()]],
        };
        // Scalar-only aggregates are scalar structs, user enums, and tuples
        // rather than affine ones (D447).
        assert_eq!(c_abi_class(&plain_slot), AbiClass::ScalarStruct);
        assert_eq!(c_abi_class(&plain_enum), AbiClass::ScalarUserEnum);
        assert_eq!(
            c_abi_class(&Type::Tuple(vec![se.clone(), Type::Int])),
            AbiClass::ScalarTuple
        );
        assert_eq!(
            c_abi_class(&Type::Tuple(vec![se.clone(), se])),
            AbiClass::ScalarTuple
        );
    }

    #[test]
    fn classifies_scalar_tuple_vectors() {
        let int2 = Type::Vector {
            elem: VectorElem::Int,
            lanes: 2,
        };
        let t3 = Type::Tuple(vec![int2.clone(), Type::Int]);
        assert!(is_c_abi_scalar_tuple(&t3));
        assert_eq!(c_abi_class(&t3), AbiClass::ScalarTuple);
        let func = Function {
            symbol: "octo_fn_scalar_tuple_vec".to_string(),
            entry: 0,
            params: vec![(VReg(0), t3.clone())],
            ret_ty: Type::Tuple(vec![
                Type::Bool,
                Type::Vector {
                    elem: VectorElem::Bool,
                    lanes: 3,
                },
            ]),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let sig = func
            .export_signature(AbiFlavor::C, "scalar_tuple_vec")
            .expect("scalar tuple vector C signature");
        assert_eq!(sig.params[0].abi_class, AbiClass::ScalarTuple);
        assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(sig.ret_class, AbiClass::ScalarTuple);
        assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
        let bad = Type::Tuple(vec![
            Type::Vector {
                elem: VectorElem::Int,
                lanes: 17,
            },
            Type::Int,
        ]);
        assert_eq!(c_abi_class(&bad), AbiClass::Unsupported);
    }

    #[test]
    fn classifies_scalar_tuple_structs() {
        let leaf = Type::Struct {
            name: "Leaf".to_string(),
            fields: vec![Type::Int, Type::Bool],
        };
        let wrap = Type::Struct {
            name: "Wrap".to_string(),
            fields: vec![
                leaf.clone(),
                Type::Vector {
                    elem: VectorElem::Bool,
                    lanes: 2,
                },
            ],
        };
        let t3 = Type::Tuple(vec![leaf.clone(), Type::Int]);
        assert!(is_c_abi_scalar_tuple(&t3));
        assert_eq!(c_abi_class(&t3), AbiClass::ScalarTuple);
        let nested = Type::Tuple(vec![wrap.clone(), Type::Bool]);
        assert!(is_c_abi_scalar_tuple(&nested));
        let func = Function {
            symbol: "octo_fn_scalar_tuple_struct".to_string(),
            entry: 0,
            params: vec![(VReg(0), t3.clone())],
            ret_ty: nested,
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let sig = func
            .export_signature(AbiFlavor::C, "scalar_tuple_struct")
            .expect("scalar tuple struct C signature");
        assert_eq!(sig.params[0].abi_class, AbiClass::ScalarTuple);
        assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(sig.ret_class, AbiClass::ScalarTuple);
        assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
        let affine = Type::Struct {
            name: "Aff".to_string(),
            fields: vec![Type::Str],
        };
        let affine_tuple = Type::Tuple(vec![affine, Type::Int]);
        assert_eq!(c_abi_class(&affine_tuple), AbiClass::AffineTuple);
        let bag = Type::Struct {
            name: "Bag".to_string(),
            fields: vec![Type::List(Box::new(Type::Int))],
        };
        let bad = Type::Tuple(vec![bag, Type::Int]);
        assert_eq!(c_abi_class(&bad), AbiClass::Unsupported);
    }

    #[test]
    fn classifies_scalar_user_enum_embeddings() {
        let tiny = Type::Enum {
            name: "Tiny".to_string(),
            variants: vec![vec![]],
        };
        let small = Type::Enum {
            name: "Small".to_string(),
            variants: vec![vec![], vec![Type::Int], vec![Type::Bool, Type::Int]],
        };
        let wrap_tiny = Type::Enum {
            name: "WrapTiny".to_string(),
            variants: vec![vec![], vec![tiny.clone()]],
        };
        let rune = Type::Enum {
            name: "Rune".to_string(),
            variants: vec![vec![small.clone()]],
        };
        let pair = Type::Struct {
            name: "Pair".to_string(),
            fields: vec![tiny.clone(), Type::Int],
        };
        let holder = Type::Struct {
            name: "Holder".to_string(),
            fields: vec![small.clone(), Type::Int],
        };
        assert_eq!(c_abi_class(&pair), AbiClass::ScalarStruct);
        assert_eq!(c_abi_class(&holder), AbiClass::ScalarStruct);
        assert_eq!(c_abi_class(&wrap_tiny), AbiClass::ScalarUserEnum);
        assert_eq!(c_abi_class(&rune), AbiClass::ScalarUserEnum);
        let tiny_tuple = Type::Tuple(vec![tiny.clone(), Type::Int]);
        let small_tuple = Type::Tuple(vec![small.clone(), Type::Bool]);
        let mix_tuple = Type::Tuple(vec![wrap_tiny.clone(), tiny.clone()]);
        assert_eq!(c_abi_class(&tiny_tuple), AbiClass::ScalarTuple);
        assert_eq!(c_abi_class(&small_tuple), AbiClass::ScalarTuple);
        assert_eq!(c_abi_class(&mix_tuple), AbiClass::ScalarTuple);
        let func = Function {
            symbol: "octo_fn_scalar_enum_embeddings".to_string(),
            entry: 0,
            params: vec![
                (VReg(0), pair.clone()),
                (VReg(1), small_tuple.clone()),
                (VReg(2), wrap_tiny.clone()),
            ],
            ret_ty: holder.clone(),
            blocks: vec![Block {
                id: 0,
                insts: Vec::new(),
                terminator: Terminator::Return(None),
            }],
        };
        let sig = func
            .export_signature(AbiFlavor::C, "scalar_enum_embeddings")
            .expect("scalar enum embedding C signature");
        assert_eq!(sig.params[0].abi_class, AbiClass::ScalarStruct);
        assert_eq!(sig.params[0].ownership, AbiOwnership::Copy);
        assert_eq!(sig.params[1].abi_class, AbiClass::ScalarTuple);
        assert_eq!(sig.params[1].ownership, AbiOwnership::Copy);
        assert_eq!(sig.params[2].abi_class, AbiClass::ScalarUserEnum);
        assert_eq!(sig.params[2].ownership, AbiOwnership::Copy);
        assert_eq!(sig.ret_class, AbiClass::ScalarStruct);
        assert_eq!(sig.ret_ownership, AbiOwnership::Copy);
        assert_eq!(
            c_abi_class(&Type::Option(Box::new(Type::Tuple(vec![
                small.clone(),
                Type::Int
            ])))),
            AbiClass::TupleOption
        );
        assert_eq!(
            c_abi_class(&Type::Result(
                Box::new(Type::Tuple(vec![small.clone(), Type::Int])),
                Box::new(tiny_tuple.clone())
            )),
            AbiClass::TupleResult
        );
        assert_eq!(
            c_abi_class(&Type::Option(Box::new(pair.clone()))),
            AbiClass::StructOption
        );
        assert_eq!(
            c_abi_class(&Type::Result(
                Box::new(pair.clone()),
                Box::new(holder.clone())
            )),
            AbiClass::StructResult
        );
        let bad = Type::Tuple(vec![Type::List(Box::new(Type::Int)), Type::Str]);
        assert_eq!(c_abi_class(&bad), AbiClass::Unsupported);
    }
}
