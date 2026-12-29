//! Centralized cross-stage ABI classification (D106/D107).
//!
//! The resolver and the LLVM emitter must agree on which types cross the C
//! ABI and the pinned native Rust ABI. Keep the classification here so a new
//! `Ty` shape or generic substitution has one place to extend.

use crate::hir::{Ty, TypeDefs};

/// The C-ABI mapping class for an octo type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CAbiClass {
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
    TupleOption,
    TupleResult,
    StructOption,
    StructResult,
    EnumOption,
    EnumResult,
    ScalarTuple,
    None,
    Unsupported,
}

/// Depth of a scalar nested option chain `Option^d(Int|Bool)` for `2..=31`
/// (the owned 32-qword scratch-block ceiling), or `None` for any other shape
/// (D327, D328, D363–D365). Depth 1 is the scalar `ScalarOption` class.
pub(crate) fn c_abi_nested_scalar_option_depth(ty: &Ty) -> Option<usize> {
    let mut depth = 0usize;
    let mut current = ty;
    while let Ty::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    if (2..=31).contains(&depth) && matches!(current, Ty::Int | Ty::Bool) {
        Some(depth)
    } else {
        None
    }
}

/// True when `ty` is an `Option` over a `Bool` leaf, walking nested scalar
/// option chains (D327, D363).
pub(crate) fn is_c_abi_scalar_option_bool_leaf(ty: &Ty) -> bool {
    let mut current = ty;
    while let Ty::Option(inner) = current {
        current = inner;
    }
    *current == Ty::Bool
}

/// Element types allowed inside recursively nested C-ABI lists (D036,
/// D095, D097, D321, D323, D325, D326, D328, D343, D346, D350, D352,
/// D363, D368): scalar payloads, direct nested scalar
/// `Option[Option[Int]]`/`Option[Option[Bool]]`, direct nested affine
/// `Option[Option[Str]]`/`Option[Option[Option[Str]]]`, scalar or affine
/// `Option[Str]`/`Result[Str, Str]` leaves, tuple-backed
/// `Option[(Int|Bool, Int|Bool)]`/`Result[(Int|Bool, Int|Bool),
/// (Int|Bool, Int|Bool)]` leaves (D352), `Option[List[...]]` leaves,
/// scalar- or affine-payload user enums validated by the resolver through
/// [`is_c_abi_scalar_user_enum_type`] / [`is_c_abi_affine_user_enum_type`],
/// one- or two-field scalar user structs validated through
/// [`is_c_abi_scalar_struct_type`] (D354), standalone `Option`/`Result`
/// leaves over those scalar structs (D356), two-element scalar structural
/// tuples (D350), and nested lists of those.
/// Other nested options remain rejected as list elements.
fn is_c_abi_nested_list_element_type(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str | Ty::Enum(_) | Ty::Struct(_) => true,
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type(ty) => true,
        Ty::List(inner) => is_c_abi_nested_list_element_type(inner),
        Ty::Option(_) if c_abi_nested_scalar_option_depth(ty).is_some() => true,
        Ty::Option(_) if is_nested_str_option_shape(ty) => true,
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Int | Ty::Bool | Ty::Str => true,
            Ty::Tuple(_) if is_c_abi_scalar_tuple_type(inner.as_ref()) => true,
            Ty::List(elem) => is_c_abi_list_element_type(elem),
            Ty::Struct(_) => true,
            ty if is_c_abi_mixed_str_result_type(ty) => true,
            ty if is_c_abi_str_result_type(ty) => true,
            ty if is_c_abi_option_str_result_type(ty) => true,
            ty if is_c_abi_scalar_enum_payload_type(ty) => true,
            _ => false,
        },
        Ty::Result(ok, err) => {
            (matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (matches!(ok.as_ref(), Ty::Str) && matches!(err.as_ref(), Ty::Str))
                || (matches!(ok.as_ref(), Ty::Int | Ty::Bool) && err.as_ref() == &Ty::Str)
                || (ok.as_ref() == &Ty::Str && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (is_c_abi_scalar_tuple_type(ok.as_ref())
                    && is_c_abi_scalar_tuple_type(err.as_ref()))
                || (matches!(ok.as_ref(), Ty::Struct(_)) && matches!(err.as_ref(), Ty::Struct(_)))
                || (is_c_abi_scalar_enum_payload_type(ok) && is_c_abi_scalar_enum_payload_type(err))
                || is_option_str_result_shape(ty)
        }
        _ => false,
    }
}

/// Element types allowed inside C-ABI lists (D036, D095, D097, D321, D323,
/// D325, D326, D328, D343, D346, D350, D352, D356, D358, D368): `Int`, `Bool`,
/// `Str`, scalar-payload `Option`/`Result`, direct nested scalar
/// `Option[Option[Int]]`/`Option[Option[Bool]]`, direct nested affine
/// `Option[Option[Str]]`/`Option[Option[Option[Str]]]`, affine
/// `Option[Str]`/`Result[Str, Str]` leaves, tuple-backed
/// `Option[(Int|Bool, Int|Bool)]`/`Result[(Int|Bool, Int|Bool),
/// (Int|Bool, Int|Bool)]` leaves (D352), `Option[List[...]]` leaves,
/// scalar- or affine-payload user enums validated by the resolver through
/// [`is_c_abi_scalar_user_enum_type`] / [`is_c_abi_affine_user_enum_type`],
/// two-element scalar structural tuples (D350), scalar-user-enum-payload
/// `Option`/`Result` rows (D358), and recursively nested lists of those.
/// Other nested option shapes remain rejected as list elements.
pub(crate) fn is_c_abi_list_element_type(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str | Ty::Enum(_) | Ty::Struct(_) => true,
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type(ty) => true,
        Ty::List(inner) => is_c_abi_nested_list_element_type(inner),
        Ty::Option(_) if c_abi_nested_scalar_option_depth(ty).is_some() => true,
        Ty::Option(_) if is_nested_str_option_shape(ty) => true,
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Int | Ty::Bool | Ty::Str => true,
            Ty::Tuple(_) if is_c_abi_scalar_tuple_type(inner.as_ref()) => true,
            Ty::List(elem) => is_c_abi_list_element_type(elem),
            Ty::Struct(_) => true,
            ty if is_c_abi_mixed_str_result_type(ty) => true,
            ty if is_c_abi_str_result_type(ty) => true,
            ty if is_c_abi_option_str_result_type(ty) => true,
            ty if is_c_abi_scalar_enum_payload_type(ty) => true,
            _ => false,
        },
        Ty::Result(ok, err) => {
            (matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (matches!(ok.as_ref(), Ty::Str) && matches!(err.as_ref(), Ty::Str))
                || (matches!(ok.as_ref(), Ty::Int | Ty::Bool) && err.as_ref() == &Ty::Str)
                || (ok.as_ref() == &Ty::Str && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (is_c_abi_scalar_tuple_type(ok.as_ref())
                    && is_c_abi_scalar_tuple_type(err.as_ref()))
                || (matches!(ok.as_ref(), Ty::Struct(_)) && matches!(err.as_ref(), Ty::Struct(_)))
                || (is_c_abi_scalar_enum_payload_type(ok) && is_c_abi_scalar_enum_payload_type(err))
                || is_option_str_result_shape(ty)
        }
        _ => false,
    }
}

/// Classify an octo type for the stable C ABI (D016–D104).
pub(crate) fn c_abi_class(ty: &Ty) -> CAbiClass {
    match ty {
        Ty::Int => CAbiClass::Int,
        Ty::Bool => CAbiClass::Bool,
        Ty::Str => CAbiClass::Str,
        Ty::None => CAbiClass::None,
        Ty::List(inner) if is_c_abi_list_element_type(inner) => CAbiClass::List,
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Int | Ty::Bool => CAbiClass::ScalarOption,
            _ if c_abi_nested_scalar_option_depth(ty).is_some() => CAbiClass::NestedScalarOption,
            _ if is_nested_str_option_shape(ty) => CAbiClass::NestedStrOption,
            Ty::Str => CAbiClass::StrOption,
            Ty::List(elem) if is_c_abi_list_element_type(elem) => CAbiClass::ListOption,
            Ty::Tuple(_) if is_c_abi_scalar_tuple_type(inner) => CAbiClass::TupleOption,
            Ty::Struct(_) => CAbiClass::StructOption,
            inner if is_c_abi_mixed_str_result_type(inner) => CAbiClass::MixedResultOption,
            inner if is_c_abi_str_result_type(inner) => CAbiClass::StrResultOption,
            inner if is_c_abi_option_str_result_type(inner) => CAbiClass::OptionStrResultOption,
            inner if is_c_abi_scalar_enum_payload_type(inner) => CAbiClass::EnumOption,
            _ => CAbiClass::Unsupported,
        },
        Ty::Result(ok, err) => {
            if matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool)
            {
                CAbiClass::ScalarResult
            } else if **ok == Ty::Str && **err == Ty::Str {
                CAbiClass::StrResult
            } else if (matches!(ok.as_ref(), Ty::Int | Ty::Bool) && **err == Ty::Str)
                || (**ok == Ty::Str && matches!(err.as_ref(), Ty::Int | Ty::Bool))
            {
                CAbiClass::MixedStrResult
            } else if is_c_abi_scalar_tuple_type(ok) && is_c_abi_scalar_tuple_type(err) {
                CAbiClass::TupleResult
            } else if matches!(ok.as_ref(), Ty::Struct(_)) && matches!(err.as_ref(), Ty::Struct(_))
            {
                CAbiClass::StructResult
            } else if is_c_abi_scalar_enum_payload_type(ok)
                && is_c_abi_scalar_enum_payload_type(err)
            {
                CAbiClass::EnumResult
            } else if is_option_str_result_shape(ty) {
                CAbiClass::OptionStrResult
            } else {
                CAbiClass::Unsupported
            }
        }
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type(ty) => CAbiClass::ScalarTuple,
        _ => CAbiClass::Unsupported,
    }
}

/// True when `ty` is a two-element structural tuple whose fields are each
/// `Int` or `Bool` (D349/D350). Such tuples map to the 16-byte C-ABI
/// `%T.CTuple2 = { i64, i64 }` row with `Bool` fields normalized to 0/1.
/// Other arities and aggregate fields remain unsupported; nested tuples
/// remain rejected, while list elements (D350) and `Option`/`Result`
/// payloads (D351) are supported.
pub(crate) fn is_c_abi_scalar_tuple_type(ty: &Ty) -> bool {
    let Ty::Tuple(elems) = ty else {
        return false;
    };
    elems.len() == 2 && elems.iter().all(|elem| matches!(elem, Ty::Int | Ty::Bool))
}

/// True for a `Option[(Int|Bool, Int|Bool)]` C-ABI value (D351).
pub(crate) fn is_c_abi_tuple_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::TupleOption
}

/// True for a `Result[(Int|Bool, Int|Bool), (Int|Bool, Int|Bool)]` C-ABI
/// value (D351).
pub(crate) fn is_c_abi_tuple_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::TupleResult
}

/// True for a syntactic `Option[Struct]` C-ABI value (D355); the resolver
/// validates that the struct itself satisfies the scalar-field profile.
pub(crate) fn is_c_abi_struct_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::StructOption
}

/// True for a syntactic `Result[Struct, Struct]` C-ABI value (D355); the
/// resolver validates both structs against the scalar-field profile.
pub(crate) fn is_c_abi_struct_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::StructResult
}

/// True for a syntactic `Option[payload]` enum-shaped C-ABI value (D357,
/// D361), where the payload is a user enum (validated by the resolver against
/// the scalar-payload profile), a scalar `Option[Int|Bool]`, or a scalar
/// `Result[Int|Bool, Int|Bool]`.
pub(crate) fn is_c_abi_enum_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::EnumOption
}

/// True for a syntactic `Option[Result[Int|Bool, Str]]` /
/// `Option[Result[Str, Int|Bool]]` C-ABI value (D366), mapping to the
/// 32-byte `%T.COptionMixedResult = { i64, %T.CResultMixed }` aggregate.
pub(crate) fn is_c_abi_mixed_result_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::MixedResultOption
}

/// True for a syntactic `Option[Result[Str, Str]]` C-ABI value (D367),
/// mapping to the 32-byte `%T.COptionStrResult = { i64, %T.CResultStr }`
/// aggregate.
pub(crate) fn is_c_abi_str_result_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::StrResultOption
}

/// True for a syntactic `Result[Option[Str], Option[Str]]` or asymmetric
/// `Result[Option[Str], Str]`/`Result[Str, Option[Str]]` C-ABI value (D372,
/// D373), mapping to the 32-byte
/// `%T.CResultOptionStr = { i64, %T.COptionStr }` aggregate.
pub(crate) fn is_c_abi_option_str_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::OptionStrResult
}

/// True for a syntactic `Option[Result[Option[Str], Str]]` or
/// `Option[Result[Str, Option[Str]]]` C-ABI value (D374), mapping to the
/// 40-byte `%T.COptionOptionStrResult = { i64, %T.CResultOptionStr }`
/// aggregate.
pub(crate) fn is_c_abi_option_str_result_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::OptionStrResultOption
}

/// One side of an option-string result: either an affine `Option[Str]` or a
/// plain affine `Str` (D373).
fn is_option_str_result_side(ty: &Ty) -> bool {
    *ty == Ty::Str || matches!(ty, Ty::Option(inner) if **inner == Ty::Str)
}

/// Syntactic `Result[ok, err]` shape where both sides are `Option[Str]` or
/// `Str` and at least one side is `Option[Str]`, used by classification and
/// list-element checks before the class is assigned (D372/D373).
fn is_option_str_result_shape(ty: &Ty) -> bool {
    matches!(
        ty,
        Ty::Result(ok, err)
            if is_option_str_result_side(ok)
                && is_option_str_result_side(err)
                && (matches!(ok.as_ref(), Ty::Option(_))
                    || matches!(err.as_ref(), Ty::Option(_)))
    )
}

/// True for a syntactic `Result[ok, err]` enum-shaped C-ABI value (D357,
/// D361), where each side is a user enum (validated by the resolver against
/// the scalar-payload profile), a scalar `Option[Int|Bool]`, or a scalar
/// `Result[Int|Bool, Int|Bool]`.
pub(crate) fn is_c_abi_enum_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::EnumResult
}

/// True for a scalar enum-shaped 2-qword C-ABI payload (D361): a user enum
/// (syntactically; the resolver validates the scalar-payload profile), a
/// scalar `Option[Int|Bool]` (`%T.COption`), or a scalar
/// `Result[Int|Bool, Int|Bool]` (`%T.CResult`). Such payloads map to the same
/// `{ i64 tag, i64 payload }` shape as user enums (`%T.CEnum`) and can be
/// nested inside a standalone enum-shaped `Option`/`Result` (D361).
fn is_c_abi_scalar_enum_payload_type(ty: &Ty) -> bool {
    match ty {
        Ty::Enum(_) => true,
        Ty::Option(inner) => matches!(inner.as_ref(), Ty::Int | Ty::Bool),
        Ty::Result(ok, err) => {
            matches!(ok.as_ref(), Ty::Int | Ty::Bool) && matches!(err.as_ref(), Ty::Int | Ty::Bool)
        }
        _ => false,
    }
}

/// True for a standalone user struct with one or two fields where each field
/// is `Int` or `Bool` (D353). Such structs map to a 16-byte C-ABI
/// `%T.CStruct_<Name> = { i64, i64 }` row with `Bool` fields normalized to
/// `0`/`1` and an absent second field zeroed. Zero-field, three-or-more-field,
/// and non-scalar-field structs remain unsupported, and structs inside
/// lists/`Option`/`Result` remain rejected.
pub(crate) fn is_c_abi_scalar_struct_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let Ty::Struct(name) = ty else {
        return false;
    };
    let Some(def) = defs.struct_def(name) else {
        return false;
    };
    (1..=2).contains(&def.fields.len())
        && def
            .fields
            .iter()
            .all(|field| matches!(field.ty, Ty::Int | Ty::Bool))
}

/// True when `ty` is a user enum whose variants are all C-ABI scalar rows
/// (D343): the enum exists with at least one variant and every variant has
/// zero or one field, where a field is `Int` or `Bool`. The C row is
/// `{ i64 tag, i64 payload }` with the variant index and zero-extended or
/// zeroed scalar payload; `Str`/aggregate/multi-field variants remain
/// unsupported. D344 also maps standalone scalar-payload user-enum values as
/// C-ABI parameters and returns using the same 16-byte row.
pub(crate) fn is_c_abi_scalar_user_enum_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let Ty::Enum(name) = ty else {
        return false;
    };
    let Some(def) = defs.enum_def(name) else {
        return false;
    };
    !def.variants.is_empty()
        && def
            .variants
            .iter()
            .all(|variant| match variant.fields.as_slice() {
                [] => true,
                [Ty::Int | Ty::Bool] => true,
                _ => false,
            })
}

/// True when `ty` is a user enum whose variants each carry zero or one
/// `Int`/`Bool`/`Str` field and at least one variant carries a `Str` field
/// (D346/D347). Such enums are affine and map to a 24-byte
/// `%T.CEnumAffine = { i64 tag, i64 payload/ptr, i64 len }` C-ABI value or
/// list row; an active `Str` variant transfers or clones its buffer. Other
/// payload shapes (multiple fields, nested aggregates) remain unsupported.
pub(crate) fn is_c_abi_affine_user_enum_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let Ty::Enum(name) = ty else {
        return false;
    };
    let Some(def) = defs.enum_def(name) else {
        return false;
    };
    !def.variants.is_empty()
        && def
            .variants
            .iter()
            .all(|variant| match variant.fields.as_slice() {
                [] | [Ty::Int | Ty::Bool | Ty::Str] => true,
                _ => false,
            })
        && def
            .variants
            .iter()
            .any(|variant| matches!(variant.fields.as_slice(), [Ty::Str]))
}

/// Types with a defined octo-to-C ABI mapping (D017, D021, D036, D095, D097,
/// D100, D101, D102, D103, D104). `None` is only valid as a return type.
pub(crate) fn is_c_abi_type(ty: &Ty) -> bool {
    !matches!(c_abi_class(ty), CAbiClass::None | CAbiClass::Unsupported)
}

pub(crate) fn is_c_abi_scalar_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::ScalarOption
}

/// True for nested scalar options `Option[Option[Int]]`/
/// `Option[Option[Bool]]`, `Option[Option[Option[Int]]]`/
/// `Option[Option[Option[Bool]]]`, and
/// `Option[Option[Option[Option[Int]]]]`/
/// `Option[Option[Option[Option[Bool]]]]` (D327, D363, D364).
pub(crate) fn is_c_abi_nested_scalar_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::NestedScalarOption
}

pub(crate) fn is_c_abi_str_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::StrOption
}

/// Depth of a nested affine option chain `Option^d(Str)` for `2..=31`
/// (D368–D371), or `None` for any other shape. Depth 1 is the affine
/// `StrOption` class.
pub(crate) fn c_abi_nested_str_option_depth(ty: &Ty) -> Option<usize> {
    let mut depth = 0usize;
    let mut current = ty;
    while let Ty::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    if (2..=31).contains(&depth) && *current == Ty::Str {
        Some(depth)
    } else {
        None
    }
}

/// True for nested affine `Option^d(Str)` (`d` in `2..=31`) C-ABI values
/// (D368–D371), mapping to the dynamically named
/// `%T.COption...Str = { i64, %T.COption...Str }` chain with
/// `8*(depth+2)` bytes (32, 40, 48, ... at depths 2, 3, 4, ...).
pub(crate) fn is_c_abi_nested_str_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::NestedStrOption
}

/// Syntactic `Option^d(Str)` shape (depth `2..=31`) used by classification
/// before the class is assigned.
fn is_nested_str_option_shape(ty: &Ty) -> bool {
    c_abi_nested_str_option_depth(ty).is_some()
}

pub(crate) fn is_c_abi_list_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::ListOption
}

/// True for affine options carried as 24-byte aggregates (D101, D102).
pub(crate) fn is_c_abi_large_option_type(ty: &Ty) -> bool {
    matches!(
        c_abi_class(ty),
        CAbiClass::NestedScalarOption
            | CAbiClass::StrOption
            | CAbiClass::NestedStrOption
            | CAbiClass::ListOption
            | CAbiClass::TupleOption
            | CAbiClass::StructOption
            | CAbiClass::EnumOption
            | CAbiClass::MixedResultOption
            | CAbiClass::StrResultOption
            | CAbiClass::OptionStrResultOption
    )
}

/// True for any option value with a C ABI mapping (D100, D101, D102).
pub(crate) fn is_c_abi_option_type(ty: &Ty) -> bool {
    matches!(
        c_abi_class(ty),
        CAbiClass::ScalarOption
            | CAbiClass::NestedScalarOption
            | CAbiClass::StrOption
            | CAbiClass::NestedStrOption
            | CAbiClass::ListOption
            | CAbiClass::TupleOption
            | CAbiClass::StructOption
            | CAbiClass::EnumOption
            | CAbiClass::MixedResultOption
            | CAbiClass::StrResultOption
            | CAbiClass::OptionStrResultOption
    )
}

/// True for scalar `Result[ok, err]` values where both payloads are `Int` or
/// `Bool` (D103).
pub(crate) fn is_c_abi_scalar_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::ScalarResult
}

/// True for affine `Result[Str, Str]` values with a C ABI mapping (D104).
pub(crate) fn is_c_abi_str_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::StrResult
}

/// True for a mixed scalar/`Str` `Result[T, E]` C-ABI value (D359), where
/// exactly one payload is `Int` or `Bool` and the other is `Str`. The C row
/// is 24-byte `%T.CResultMixed { i64 tag, i64 word0, i64 word1 }`: the
/// scalar branch stores its normalized payload in `word0` and zeroes
/// `word1`, while the `Str` branch stores a pointer and length.
pub(crate) fn is_c_abi_mixed_str_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::MixedStrResult
}

/// True for affine results carried as 24-byte aggregates (D104).
pub(crate) fn is_c_abi_large_result_type(ty: &Ty) -> bool {
    matches!(
        c_abi_class(ty),
        CAbiClass::StrResult
            | CAbiClass::MixedStrResult
            | CAbiClass::OptionStrResult
            | CAbiClass::TupleResult
            | CAbiClass::StructResult
            | CAbiClass::EnumResult
    )
}

/// True for any result value with a C ABI mapping (D103, D104).
pub(crate) fn is_c_abi_result_type(ty: &Ty) -> bool {
    matches!(
        c_abi_class(ty),
        CAbiClass::ScalarResult
            | CAbiClass::StrResult
            | CAbiClass::MixedStrResult
            | CAbiClass::OptionStrResult
            | CAbiClass::TupleResult
            | CAbiClass::StructResult
            | CAbiClass::EnumResult
    )
}

/// Types with a defined native Rust ABI mapping (D026): borrowed `Str`
/// parameters only; `Str` returns are rejected separately via
/// [`is_rust_abi_ret_type`].
pub(crate) fn is_rust_abi_type(ty: &Ty) -> bool {
    matches!(ty, Ty::Int | Ty::Bool | Ty::Str)
}

/// Return types for the native Rust ABI mode (D026): owned `Str` returns are
/// not mapped, because Rust `String` is allocator- and layout-bound.
pub(crate) fn is_rust_abi_ret_type(ty: &Ty) -> bool {
    matches!(ty, Ty::None | Ty::Int | Ty::Bool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diag::Span;
    use crate::hir::{EnumDef, VariantDef};

    fn list(ty: Ty) -> Ty {
        Ty::List(Box::new(ty))
    }

    fn option(ty: Ty) -> Ty {
        Ty::Option(Box::new(ty))
    }

    fn result(ok: Ty, err: Ty) -> Ty {
        Ty::Result(Box::new(ok), Box::new(err))
    }

    #[test]
    fn classifies_supported_c_abi_shapes() {
        assert_eq!(c_abi_class(&Ty::Int), CAbiClass::Int);
        assert_eq!(c_abi_class(&Ty::Bool), CAbiClass::Bool);
        assert_eq!(c_abi_class(&Ty::Str), CAbiClass::Str);
        assert_eq!(c_abi_class(&list(Ty::Int)), CAbiClass::List);
        assert_eq!(c_abi_class(&list(list(Ty::Str))), CAbiClass::List);
        assert_eq!(c_abi_class(&list(option(Ty::Int))), CAbiClass::List);
        assert_eq!(c_abi_class(&list(option(Ty::Bool))), CAbiClass::List);
        assert_eq!(
            c_abi_class(&list(result(Ty::Int, Ty::Bool))),
            CAbiClass::List
        );
        assert_eq!(c_abi_class(&list(option(Ty::Str))), CAbiClass::List);
        assert_eq!(
            c_abi_class(&list(result(Ty::Str, Ty::Str))),
            CAbiClass::List
        );
        assert_eq!(c_abi_class(&option(Ty::Bool)), CAbiClass::ScalarOption);
        assert_eq!(
            c_abi_class(&option(option(Ty::Int))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&option(option(Ty::Bool))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&option(option(option(Ty::Int)))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&option(option(option(Ty::Bool)))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&list(option(option(option(Ty::Int))))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(list(option(option(option(Ty::Bool)))))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(option(option(option(Ty::Int))))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&list(option(option(option(option(Ty::Bool)))))),
            CAbiClass::List
        );
        assert_eq!(c_abi_class(&option(Ty::Str)), CAbiClass::StrOption);
        let nested_str_option = option(option(Ty::Str));
        assert_eq!(c_abi_class(&nested_str_option), CAbiClass::NestedStrOption);
        assert!(is_c_abi_nested_str_option_type(&nested_str_option));
        let nested_str_option3 = option(nested_str_option.clone());
        assert_eq!(c_abi_class(&nested_str_option3), CAbiClass::NestedStrOption);
        assert!(is_c_abi_nested_str_option_type(&nested_str_option3));
        let nested_str_option4 = option(nested_str_option3.clone());
        assert_eq!(c_abi_class(&nested_str_option4), CAbiClass::NestedStrOption);
        assert!(is_c_abi_nested_str_option_type(&nested_str_option4));
        let nested_str_option5 = option(nested_str_option4.clone());
        assert_eq!(c_abi_class(&nested_str_option5), CAbiClass::NestedStrOption);
        assert!(is_c_abi_nested_str_option_type(&nested_str_option5));
        let mut nested_str_option31 = Ty::Str;
        for _ in 0..31 {
            nested_str_option31 = option(nested_str_option31);
        }
        assert_eq!(
            c_abi_class(&nested_str_option31),
            CAbiClass::NestedStrOption
        );
        assert!(is_c_abi_nested_str_option_type(&nested_str_option31));
        let mut nested_str_option32 = Ty::Str;
        for _ in 0..32 {
            nested_str_option32 = option(nested_str_option32);
        }
        assert_eq!(c_abi_class(&nested_str_option32), CAbiClass::Unsupported);
        assert!(!is_c_abi_nested_str_option_type(&nested_str_option32));
        assert_eq!(
            c_abi_class(&list(nested_str_option.clone())),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(nested_str_option3.clone())),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(nested_str_option4.clone())),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(nested_str_option5.clone())),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(nested_str_option32.clone())),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&list(list(nested_str_option.clone()))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(nested_str_option.clone()))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(list(nested_str_option3.clone()))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(list(nested_str_option4.clone()))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(list(nested_str_option5.clone()))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(list(nested_str_option32.clone()))),
            CAbiClass::Unsupported
        );
        assert_eq!(c_abi_class(&option(list(Ty::Int))), CAbiClass::ListOption);
        assert_eq!(
            c_abi_class(&option(list(option(Ty::Int)))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(list(option(Ty::Str)))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(list(result(Ty::Str, Ty::Str)))),
            CAbiClass::ListOption
        );
        assert_eq!(c_abi_class(&list(list(option(Ty::Str)))), CAbiClass::List);
        assert_eq!(
            c_abi_class(&list(list(result(Ty::Str, Ty::Str)))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(list(option(Ty::Str))))),
            CAbiClass::ListOption
        );
        assert_eq!(c_abi_class(&list(option(list(Ty::Int)))), CAbiClass::List);
        assert_eq!(
            c_abi_class(&list(option(list(option(Ty::Str))))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(list(option(list(Ty::Int))))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(option(list(Ty::Str))))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&result(Ty::Int, Ty::Bool)),
            CAbiClass::ScalarResult
        );
        assert_eq!(c_abi_class(&result(Ty::Str, Ty::Str)), CAbiClass::StrResult);
        assert_eq!(
            c_abi_class(&result(Ty::Int, Ty::Str)),
            CAbiClass::MixedStrResult
        );
        assert_eq!(
            c_abi_class(&result(Ty::Str, Ty::Bool)),
            CAbiClass::MixedStrResult
        );
        let mixed_result_option = option(result(Ty::Int, Ty::Str));
        assert_eq!(
            c_abi_class(&mixed_result_option),
            CAbiClass::MixedResultOption
        );
        assert_eq!(
            c_abi_class(&option(result(Ty::Str, Ty::Bool))),
            CAbiClass::MixedResultOption
        );
        assert!(is_c_abi_mixed_result_option_type(&mixed_result_option));
        assert_eq!(c_abi_class(&list(mixed_result_option)), CAbiClass::List);
        let str_result_option = option(result(Ty::Str, Ty::Str));
        assert_eq!(c_abi_class(&str_result_option), CAbiClass::StrResultOption);
        assert!(is_c_abi_str_result_option_type(&str_result_option));
        assert_eq!(c_abi_class(&list(str_result_option)), CAbiClass::List);
        let option_str_result = result(option(Ty::Str), option(Ty::Str));
        assert_eq!(c_abi_class(&option_str_result), CAbiClass::OptionStrResult);
        assert!(is_c_abi_option_str_result_type(&option_str_result));
        assert_eq!(
            c_abi_class(&list(option_str_result.clone())),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(list(option_str_result.clone()))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(option_str_result.clone()))),
            CAbiClass::ListOption
        );
        let option_str_result_asym = result(option(Ty::Str), Ty::Str);
        assert_eq!(
            c_abi_class(&option_str_result_asym),
            CAbiClass::OptionStrResult
        );
        assert!(is_c_abi_option_str_result_type(&option_str_result_asym));
        assert_eq!(c_abi_class(&list(option_str_result_asym)), CAbiClass::List);
        let str_option_result_asym = result(Ty::Str, option(Ty::Str));
        assert_eq!(
            c_abi_class(&str_option_result_asym),
            CAbiClass::OptionStrResult
        );
        assert!(is_c_abi_option_str_result_type(&str_option_result_asym));
        let opt_ok_res = option(result(option(Ty::Str), Ty::Str));
        let opt_err_res = option(result(Ty::Str, option(Ty::Str)));
        assert_eq!(c_abi_class(&opt_ok_res), CAbiClass::OptionStrResultOption);
        assert_eq!(c_abi_class(&opt_err_res), CAbiClass::OptionStrResultOption);
        assert!(is_c_abi_option_str_result_option_type(&opt_ok_res));
        assert!(is_c_abi_option_str_result_option_type(&opt_err_res));
        assert_eq!(c_abi_class(&list(opt_ok_res.clone())), CAbiClass::List);
        assert_eq!(c_abi_class(&list(opt_err_res.clone())), CAbiClass::List);
        assert_eq!(
            c_abi_class(&list(list(opt_ok_res.clone()))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(opt_ok_res.clone()))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(result(option(Ty::Str), option(Ty::Str)))),
            CAbiClass::OptionStrResultOption
        );
        assert_eq!(
            c_abi_class(&option(result(Ty::Str, Ty::Str))),
            CAbiClass::StrResultOption
        );
        assert_eq!(
            c_abi_class(&option(result(Ty::Int, Ty::Str))),
            CAbiClass::MixedResultOption
        );
        assert_eq!(c_abi_class(&list(str_option_result_asym)), CAbiClass::List);
        assert_eq!(
            c_abi_class(&option(list(result(Ty::Str, Ty::Str)))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(result(
                result(Ty::Int, Ty::Str),
                result(Ty::Int, Ty::Str)
            ))),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&list(result(Ty::Int, Ty::Str))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(result(Ty::Str, Ty::Bool))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(result(Ty::Bool, Ty::Str)))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&list(Ty::Enum("Shape".to_string()))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&list(list(Ty::Enum("Shape".to_string())))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(Ty::Enum("Shape".to_string())))),
            CAbiClass::ListOption
        );
        for ty in [
            Ty::Int,
            Ty::Bool,
            Ty::Str,
            list(Ty::Int),
            list(option(Ty::Int)),
            list(option(option(Ty::Int))),
            list(option(option(Ty::Bool))),
            list(option(option(option(Ty::Int)))),
            list(option(option(option(option(Ty::Int))))),
            list(option(option(option(option(option(Ty::Int)))))),
            list(list(option(option(option(Ty::Bool))))),
            list(list(option(option(option(option(Ty::Bool)))))),
            list(option(Ty::Str)),
            list(result(Ty::Int, Ty::Bool)),
            list(result(Ty::Str, Ty::Str)),
            option(Ty::Str),
            option(option(Ty::Str)),
            list(option(option(Ty::Str))),
            list(list(option(option(Ty::Str)))),
            option(list(option(option(Ty::Str)))),
            option(option(Ty::Int)),
            option(option(Ty::Bool)),
            option(option(option(Ty::Int))),
            option(option(option(Ty::Bool))),
            option(option(option(option(Ty::Int)))),
            option(option(option(option(Ty::Bool)))),
            option(option(option(option(option(Ty::Bool))))),
            option(list(option(Ty::Int))),
            option(list(option(Ty::Str))),
            option(list(result(Ty::Str, Ty::Str))),
            list(list(option(Ty::Str))),
            list(list(result(Ty::Str, Ty::Str))),
            option(list(list(option(Ty::Str)))),
            list(option(list(Ty::Int))),
            list(option(list(Ty::Str))),
            list(list(option(list(Ty::Int)))),
            option(list(option(list(Ty::Str)))),
            list(list(option(option(Ty::Int)))),
            option(list(option(option(Ty::Int)))),
            list(list(list(option(option(Ty::Bool))))),
            result(Ty::Int, Ty::Bool),
            result(Ty::Int, Ty::Str),
            result(Ty::Str, Ty::Bool),
            list(result(Ty::Int, Ty::Str)),
            list(result(Ty::Str, Ty::Bool)),
            list(list(result(Ty::Bool, Ty::Str))),
            option(list(result(Ty::Int, Ty::Str))),
            Ty::Tuple(vec![Ty::Int, Ty::Bool]),
            list(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
            list(Ty::Tuple(vec![Ty::Bool, Ty::Bool])),
            list(list(Ty::Tuple(vec![Ty::Int, Ty::Bool]))),
            option(list(Ty::Tuple(vec![Ty::Bool, Ty::Int]))),
        ] {
            assert!(is_c_abi_type(&ty), "{ty:?} should be C-ABI");
        }
        assert_eq!(
            c_abi_class(&list(Ty::Tuple(vec![Ty::Int, Ty::Bool]))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(list(Ty::Tuple(vec![Ty::Int, Ty::Bool])))),
            CAbiClass::ListOption
        );
        let tuple_a = Ty::Tuple(vec![Ty::Int, Ty::Bool]);
        let tuple_b = Ty::Tuple(vec![Ty::Bool, Ty::Int]);
        let tuple_opt = option(tuple_a.clone());
        let tuple_res = result(tuple_a.clone(), tuple_b.clone());
        assert_eq!(c_abi_class(&tuple_opt), CAbiClass::TupleOption);
        assert_eq!(c_abi_class(&tuple_res), CAbiClass::TupleResult);
        // D352: tuple-backed Option/Result values are C-ABI list elements.
        for ty in [
            list(tuple_opt.clone()),
            list(tuple_res.clone()),
            list(list(tuple_opt.clone())),
            list(list(tuple_res.clone())),
        ] {
            assert_eq!(c_abi_class(&ty), CAbiClass::List, "{ty:?}");
            assert!(is_c_abi_type(&ty), "{ty:?}");
        }
        assert_eq!(c_abi_class(&option(list(tuple_opt))), CAbiClass::ListOption);
        assert_eq!(c_abi_class(&option(list(tuple_res))), CAbiClass::ListOption);
        for ty in [
            Ty::Tuple(vec![Ty::Int, Ty::Bool]),
            Ty::Tuple(vec![Ty::Bool, Ty::Int]),
            Ty::Tuple(vec![Ty::Int, Ty::Int]),
            Ty::Tuple(vec![Ty::Bool, Ty::Bool]),
        ] {
            assert_eq!(c_abi_class(&ty), CAbiClass::ScalarTuple, "{ty:?}");
            assert!(is_c_abi_type(&ty), "{ty:?}");
            assert!(is_c_abi_scalar_tuple_type(&ty), "{ty:?}");
        }
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Int));
        assert!(!is_c_abi_scalar_tuple_type(&list(Ty::Int)));
    }

    #[test]
    fn classifies_scalar_payload_user_enums() {
        let variants = vec![
            VariantDef {
                name: "Dot".to_string(),
                fields: vec![],
                span: Span::new(0, 0),
            },
            VariantDef {
                name: "Int".to_string(),
                fields: vec![Ty::Int],
                span: Span::new(0, 0),
            },
            VariantDef {
                name: "Flag".to_string(),
                fields: vec![Ty::Bool],
                span: Span::new(0, 0),
            },
        ];
        let enums = [EnumDef {
            name: "Shape".to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: Vec::new(),
            variants,
        }];
        let defs = TypeDefs {
            structs: &[],
            enums: &enums,
        };
        let shape = Ty::Enum("Shape".to_string());
        assert!(is_c_abi_scalar_user_enum_type(&shape, defs));
        assert!(is_c_abi_type(&list(shape.clone())));
        // D357/D358: standalone Option/Result over user enums classify as
        // their own C-ABI aggregate classes and their list rows are accepted;
        // the resolver validates the enum profile.
        let shape_opt = option(shape.clone());
        let shape_res = result(shape.clone(), shape.clone());
        assert_eq!(c_abi_class(&shape_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_class(&shape_res), CAbiClass::EnumResult);
        assert!(is_c_abi_enum_option_type(&shape_opt));
        assert!(is_c_abi_enum_result_type(&shape_res));
        assert!(is_c_abi_type(&shape_opt));
        assert!(is_c_abi_type(&shape_res));
        assert!(is_c_abi_large_option_type(&shape_opt));
        assert!(is_c_abi_large_result_type(&shape_res));
        assert!(is_c_abi_option_type(&shape_opt));
        assert!(is_c_abi_result_type(&shape_res));
        assert!(!is_c_abi_enum_option_type(&option(Ty::Int)));
        assert!(!is_c_abi_enum_result_type(&result(shape.clone(), Ty::Int)));
        // D361: built-in scalar Option/Result payloads are enum-shaped too,
        // while nested scalar Option[Option[Int]] keeps its own class.
        let opt_res = option(result(Ty::Int, Ty::Bool));
        let res_opt = result(option(Ty::Int), result(Ty::Bool, Ty::Int));
        assert_eq!(c_abi_class(&opt_res), CAbiClass::EnumOption);
        assert_eq!(c_abi_class(&res_opt), CAbiClass::EnumResult);
        assert!(is_c_abi_enum_option_type(&opt_res));
        assert!(is_c_abi_enum_result_type(&res_opt));
        assert_eq!(
            c_abi_class(&option(option(Ty::Int))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&option(option(Ty::Bool))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&option(option(option(Ty::Int)))),
            CAbiClass::NestedScalarOption
        );
        assert_eq!(
            c_abi_class(&option(option(option(Ty::Bool)))),
            CAbiClass::NestedScalarOption
        );
        assert!(!is_c_abi_enum_option_type(&option(option(Ty::Int))));
        assert!(!is_c_abi_enum_option_type(&option(option(option(Ty::Int)))));
        assert!(!is_c_abi_enum_option_type(&option(option(option(option(
            Ty::Int
        ))))));
        let res_opt2 = result(option(Ty::Int), option(Ty::Bool));
        assert_eq!(c_abi_class(&res_opt2), CAbiClass::EnumResult);
        assert!(is_c_abi_enum_result_type(&res_opt2));
        assert_eq!(
            c_abi_class(&result(option(Ty::Int), Ty::Int)),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&result(option(option(Ty::Int)), option(option(Ty::Int)))),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&option(option(option(option(option(Ty::Int)))))),
            CAbiClass::NestedScalarOption
        );
        let mut depth31 = Ty::Int;
        for _ in 0..31 {
            depth31 = option(depth31);
        }
        assert_eq!(c_abi_class(&depth31), CAbiClass::NestedScalarOption);
        assert_eq!(c_abi_class(&list(depth31.clone())), CAbiClass::List);
        let mut depth32 = Ty::Int;
        for _ in 0..32 {
            depth32 = option(depth32);
        }
        assert_eq!(c_abi_class(&depth32), CAbiClass::Unsupported);
        assert_eq!(c_abi_class(&list(depth32)), CAbiClass::Unsupported);
        let mut deep_str_depth32 = Ty::Str;
        for _ in 0..32 {
            deep_str_depth32 = option(deep_str_depth32);
        }
        assert_eq!(c_abi_class(&deep_str_depth32), CAbiClass::Unsupported);
        assert_eq!(c_abi_class(&list(deep_str_depth32)), CAbiClass::Unsupported);
        assert!(is_c_abi_type(&list(opt_res.clone())));
        assert!(is_c_abi_type(&list(res_opt.clone())));
        assert!(is_c_abi_type(&list(res_opt2.clone())));
        assert!(is_c_abi_type(&list(list(opt_res.clone()))));
        assert!(is_c_abi_type(&option(list(opt_res.clone()))));
        assert!(is_c_abi_type(&list(list(res_opt.clone()))));
        assert!(is_c_abi_type(&option(list(res_opt.clone()))));
        assert!(is_c_abi_type(&list(option(result(Ty::Int, Ty::Str)))));
        assert!(is_c_abi_type(&list(shape_opt)));
        assert!(is_c_abi_type(&list(shape_res)));
        assert!(!is_c_abi_scalar_user_enum_type(&Ty::Int, defs));
        assert!(!is_c_abi_scalar_user_enum_type(
            &Ty::Enum("Missing".to_string()),
            defs
        ));
        for variants in [
            vec![VariantDef {
                name: "Text".to_string(),
                fields: vec![Ty::Str],
                span: Span::new(0, 0),
            }],
            vec![VariantDef {
                name: "Pair".to_string(),
                fields: vec![Ty::Int, Ty::Bool],
                span: Span::new(0, 0),
            }],
            vec![VariantDef {
                name: "Nested".to_string(),
                fields: vec![Ty::Option(Box::new(Ty::Int))],
                span: Span::new(0, 0),
            }],
            Vec::new(),
        ] {
            let enums = [EnumDef {
                name: "Bad".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                variants,
            }];
            let defs = TypeDefs {
                structs: &[],
                enums: &enums,
            };
            assert!(!is_c_abi_scalar_user_enum_type(
                &Ty::Enum("Bad".to_string()),
                defs
            ));
        }
    }

    #[test]
    fn classifies_affine_payload_user_enums() {
        let enums = [
            EnumDef {
                name: "Msg".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                variants: vec![
                    VariantDef {
                        name: "Blank".to_string(),
                        fields: vec![],
                        span: Span::new(0, 0),
                    },
                    VariantDef {
                        name: "Count".to_string(),
                        fields: vec![Ty::Int],
                        span: Span::new(0, 0),
                    },
                    VariantDef {
                        name: "Flag".to_string(),
                        fields: vec![Ty::Bool],
                        span: Span::new(0, 0),
                    },
                    VariantDef {
                        name: "Text".to_string(),
                        fields: vec![Ty::Str],
                        span: Span::new(0, 0),
                    },
                ],
            },
            EnumDef {
                name: "AllText".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                variants: vec![VariantDef {
                    name: "Text".to_string(),
                    fields: vec![Ty::Str],
                    span: Span::new(0, 0),
                }],
            },
        ];
        let defs = TypeDefs {
            structs: &[],
            enums: &enums,
        };
        let msg = Ty::Enum("Msg".to_string());
        let all_text = Ty::Enum("AllText".to_string());
        assert!(is_c_abi_affine_user_enum_type(&msg, defs));
        assert!(is_c_abi_affine_user_enum_type(&all_text, defs));
        assert!(!is_c_abi_scalar_user_enum_type(&msg, defs));
        assert!(!is_c_abi_affine_user_enum_type(&Ty::Int, defs));
        assert!(!is_c_abi_affine_user_enum_type(
            &Ty::Enum("Missing".to_string()),
            defs
        ));
        for variants in [
            vec![VariantDef {
                name: "Dot".to_string(),
                fields: vec![],
                span: Span::new(0, 0),
            }],
            vec![VariantDef {
                name: "Pair".to_string(),
                fields: vec![Ty::Str, Ty::Int],
                span: Span::new(0, 0),
            }],
            vec![VariantDef {
                name: "Nested".to_string(),
                fields: vec![Ty::List(Box::new(Ty::Str))],
                span: Span::new(0, 0),
            }],
            Vec::new(),
        ] {
            let enums = [EnumDef {
                name: "Bad".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                variants,
            }];
            let defs = TypeDefs {
                structs: &[],
                enums: &enums,
            };
            assert!(!is_c_abi_affine_user_enum_type(
                &Ty::Enum("Bad".to_string()),
                defs
            ));
        }
    }

    #[test]
    fn rejects_unsupported_c_abi_shapes() {
        assert_eq!(c_abi_class(&Ty::None), CAbiClass::None);
        assert!(!is_c_abi_type(&Ty::None));
        let mut deep_str_option = Ty::Str;
        for _ in 0..32 {
            deep_str_option = option(deep_str_option);
        }
        let unsupported = [
            list(Ty::None),
            list(deep_str_option.clone()),
            option(list(list(deep_str_option.clone()))),
            option(Ty::None),
            deep_str_option.clone(),
            list(result(Ty::Str, list(Ty::Int))),
            result(list(Ty::Int), list(Ty::Int)),
            Ty::Struct("User".to_string()),
            Ty::Enum("Choice".to_string()),
            Ty::Vector(Box::new(Ty::Int), 4),
            Ty::Vector(Box::new(Ty::Bool), 4),
            list(Ty::Vector(Box::new(Ty::Int), 4)),
            list(Ty::Tuple(vec![Ty::Int, Ty::Str])),
            list(Ty::Tuple(vec![Ty::Int, Ty::Int, Ty::Bool])),
            list(Ty::Option(Box::new(Ty::Tuple(vec![Ty::Int, Ty::Str])))),
            list(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                Box::new(Ty::Int),
            )),
            list(list(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::Str,
            ]))))),
            option(list(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::Str,
            ]))))),
            Ty::Option(Box::new(Ty::Tuple(vec![Ty::Int, Ty::Str]))),
            Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                Box::new(Ty::Int),
            ),
            Ty::Tuple(vec![Ty::Int, Ty::Str]),
            Ty::Tuple(vec![Ty::Int, Ty::Int, Ty::Bool]),
            Ty::Tuple(vec![Ty::Int]),
            Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, Ty::Bool])]),
            deep_str_option.clone(),
            list(deep_str_option),
        ];
        for ty in unsupported {
            assert_eq!(c_abi_class(&ty), CAbiClass::Unsupported, "{ty:?}");
            assert!(!is_c_abi_type(&ty), "{ty:?}");
            assert!(!is_c_abi_option_type(&ty), "{ty:?}");
            assert!(!is_c_abi_result_type(&ty), "{ty:?}");
        }
    }

    #[test]
    fn classifies_scalar_user_structs() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let structs = vec![
            StructDef {
                name: "Point".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                fields: vec![field("x", Ty::Int), field("y", Ty::Bool)],
            },
            StructDef {
                name: "Flag".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                fields: vec![field("on", Ty::Bool)],
            },
            StructDef {
                name: "Empty".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                fields: Vec::new(),
            },
            StructDef {
                name: "Triple".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                fields: vec![
                    field("a", Ty::Int),
                    field("b", Ty::Int),
                    field("c", Ty::Bool),
                ],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        for name in ["Point", "Flag"] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_scalar_struct_type(&ty, defs), "{name}");
        }
        for name in ["Empty", "Triple", "Label", "Missing"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_scalar_struct_type(&ty, defs), "{name}");
        }
        let point = Ty::Struct("Point".to_string());
        assert!(!is_c_abi_type(&point));
        assert!(!is_c_abi_scalar_struct_type(&Ty::Int, defs));
        assert!(!is_c_abi_scalar_struct_type(&list(point.clone()), defs));
        assert!(!is_c_abi_scalar_struct_type(&option(point.clone()), defs));
        assert!(!is_c_abi_scalar_struct_type(
            &result(point.clone(), Ty::Int),
            defs
        ));
        // D354: list/option-list shapes over scalar structs classify as C-ABI
        // lists syntactically; the resolver validates the struct profile.
        assert_eq!(c_abi_class(&list(point.clone())), CAbiClass::List);
        assert_eq!(
            c_abi_class(&option(list(point.clone()))),
            CAbiClass::ListOption
        );
        assert!(is_c_abi_type(&list(list(point.clone()))));
        // D355: standalone Option/Result struct payloads classify as their
        // own C-ABI aggregate classes; the resolver validates the profile.
        let flag = Ty::Struct("Flag".to_string());
        let point_opt = option(point.clone());
        let point_res = result(point.clone(), flag.clone());
        assert_eq!(c_abi_class(&point_opt), CAbiClass::StructOption);
        assert_eq!(c_abi_class(&point_res), CAbiClass::StructResult);
        assert!(is_c_abi_struct_option_type(&point_opt));
        assert!(is_c_abi_struct_result_type(&point_res));
        assert!(is_c_abi_type(&point_opt));
        assert!(is_c_abi_type(&point_res));
        assert!(!is_c_abi_struct_option_type(&option(Ty::Int)));
        assert!(!is_c_abi_struct_result_type(&result(Ty::Int, flag.clone())));
        // D356: Option/Result struct payloads classify as C-ABI list leaves.
        for list_ty in [
            list(point_opt.clone()),
            list(point_res.clone()),
            list(list(point_opt.clone())),
            list(list(point_res.clone())),
        ] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        assert_eq!(
            c_abi_class(&option(list(point_opt.clone()))),
            CAbiClass::ListOption
        );
        assert_eq!(
            c_abi_class(&option(list(point_res.clone()))),
            CAbiClass::ListOption
        );
    }

    #[test]
    fn classifies_rust_abi_boundary() {
        assert!(is_rust_abi_type(&Ty::Int));
        assert!(is_rust_abi_type(&Ty::Bool));
        assert!(is_rust_abi_type(&Ty::Str));
        assert!(!is_rust_abi_type(&Ty::None));
        assert!(!is_rust_abi_type(&list(Ty::Int)));

        assert!(is_rust_abi_ret_type(&Ty::None));
        assert!(is_rust_abi_ret_type(&Ty::Int));
        assert!(is_rust_abi_ret_type(&Ty::Bool));
        assert!(!is_rust_abi_ret_type(&Ty::Str));
        assert!(!is_rust_abi_ret_type(&list(Ty::Int)));
    }
}
