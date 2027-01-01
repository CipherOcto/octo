//! Centralized cross-stage ABI classification (D106/D107).
//!
//! The resolver and the LLVM emitter must agree on which types cross the C
//! ABI and the pinned native Rust ABI. Keep the classification here so a new
//! `Ty` shape or generic substitution has one place to extend.

use crate::hir::{Ty, TypeDefs};
use std::collections::HashSet;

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
    VectorOption,
    VectorResult,
    EnumOption,
    EnumResult,
    ScalarTuple,
    AffineTuple,
    ScalarVector,
    None,
    Unsupported,
}

/// Define simple class-membership predicates from one shape list (D375).
/// Keeping these generated from `CAbiClass` avoids hand-written one-line
/// wrappers drifting when a new class arm is added.
macro_rules! c_abi_class_predicates {
    ($( $(#[$meta:meta])* $name:ident => $class:ident ),+ $(,)?) => {
        $(
            $(#[$meta])*
            pub(crate) fn $name(ty: &Ty) -> bool {
                c_abi_class(ty) == CAbiClass::$class
            }
        )+
    };
}

/// One side of a `Result[Option[Str], Str]`-family C-ABI value (D372/D373).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CAbiOptionStrResultSide {
    OptionStr,
    PlainStr,
}

impl CAbiOptionStrResultSide {
    pub(crate) fn is_option(self) -> bool {
        matches!(self, Self::OptionStr)
    }
}

/// Shared descriptor for the `Result[Option[Str], Option[Str]]`,
/// `Result[Option[Str], Str]`, and `Result[Str, Option[Str]]` C-ABI family
/// (D372/D373/D374). Symmetric and asymmetric shapes differ only in the kind
/// of each side; backends query this descriptor instead of re-matching
/// `Ty::Result` payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CAbiOptionStrResultShape {
    pub(crate) ok: CAbiOptionStrResultSide,
    pub(crate) err: CAbiOptionStrResultSide,
}

impl CAbiOptionStrResultShape {
    fn side(ty: &Ty) -> Option<CAbiOptionStrResultSide> {
        if *ty == Ty::Str {
            Some(CAbiOptionStrResultSide::PlainStr)
        } else if matches!(ty, Ty::Option(inner) if **inner == Ty::Str) {
            Some(CAbiOptionStrResultSide::OptionStr)
        } else {
            None
        }
    }

    fn of_result(ty: &Ty) -> Option<Self> {
        let Ty::Result(ok, err) = ty else {
            return None;
        };
        let shape = Self {
            ok: Self::side(ok)?,
            err: Self::side(err)?,
        };
        if shape.ok.is_option() || shape.err.is_option() {
            Some(shape)
        } else {
            None
        }
    }

    pub(crate) fn ok_is_option(self) -> bool {
        self.ok.is_option()
    }

    pub(crate) fn err_is_option(self) -> bool {
        self.err.is_option()
    }
}

/// Descriptor for a standalone `Result[Option[Str], Str]`-family C-ABI value.
pub(crate) fn c_abi_option_str_result_shape(ty: &Ty) -> Option<CAbiOptionStrResultShape> {
    CAbiOptionStrResultShape::of_result(ty)
}

/// Descriptor for a standalone `Option[Result[Option[Str], Str]]`-family
/// C-ABI value (D374), returning the wrapped result shape.
pub(crate) fn c_abi_option_str_result_option_shape(ty: &Ty) -> Option<CAbiOptionStrResultShape> {
    if let Ty::Option(inner) = ty {
        CAbiOptionStrResultShape::of_result(inner)
    } else {
        None
    }
}

/// True when the `Ok` side of a standalone result-family value is
/// `Option[Str]` (D372/D373).
pub(crate) fn c_abi_option_str_result_ok_is_option(ty: &Ty) -> bool {
    c_abi_option_str_result_shape(ty).is_some_and(|shape| shape.ok_is_option())
}

/// True when the `Err` side of a standalone result-family value is
/// `Option[Str]` (D372/D373).
pub(crate) fn c_abi_option_str_result_err_is_option(ty: &Ty) -> bool {
    c_abi_option_str_result_shape(ty).is_some_and(|shape| shape.err_is_option())
}

/// True when the `Ok` side of an outer-option result-family value is
/// `Option[Str]` (D374).
pub(crate) fn c_abi_option_str_result_option_ok_is_option(ty: &Ty) -> bool {
    c_abi_option_str_result_option_shape(ty).is_some_and(|shape| shape.ok_is_option())
}

/// True when the `Err` side of an outer-option result-family value is
/// `Option[Str]` (D374).
pub(crate) fn c_abi_option_str_result_option_err_is_option(ty: &Ty) -> bool {
    c_abi_option_str_result_option_shape(ty).is_some_and(|shape| shape.err_is_option())
}

/// Maximum supported depth of a direct nested `Option` C-ABI chain
/// (D327, D328, D363–D365, D422). The shared bound covers both scalar
/// `Option^d(Int|Bool)` and affine `Option^d(Str)` chains; deeper chains stay
/// rejected with `E0009`.
pub(crate) const MAX_NESTED_OPTION_CHAIN_DEPTH: usize = 63;

/// Depth of a scalar nested option chain `Option^d(Int|Bool)` for
/// `2..=MAX_NESTED_OPTION_CHAIN_DEPTH`, or `None` for any other shape
/// (D327, D328, D363–D365, D422). Depth 1 is the scalar `ScalarOption` class.
pub(crate) fn c_abi_nested_scalar_option_depth(ty: &Ty) -> Option<usize> {
    let mut depth = 0usize;
    let mut current = ty;
    while let Ty::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    if (2..=MAX_NESTED_OPTION_CHAIN_DEPTH).contains(&depth) && matches!(current, Ty::Int | Ty::Bool)
    {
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
/// leaves over those scalar structs (D356), scalar structural tuples with
/// `Int`/`Bool` elements (D350, D417), and nested lists of those.
/// Other nested options remain rejected as list elements.
fn is_c_abi_nested_list_element_type(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str | Ty::Enum(_) | Ty::Struct(_) => true,
        Ty::Tuple(_) if is_c_abi_tuple_type(ty) => true,
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => true,
        Ty::List(inner) => is_c_abi_nested_list_element_type(inner),
        Ty::Option(_) if c_abi_nested_scalar_option_depth(ty).is_some() => true,
        Ty::Option(_) if is_nested_str_option_shape(ty) => true,
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Int | Ty::Bool | Ty::Str => true,
            Ty::Tuple(_) if is_c_abi_tuple_payload_type(inner.as_ref()) => true,
            Ty::Vector(..) if is_c_abi_scalar_vector_payload_type(inner.as_ref()) => true,
            Ty::List(elem) => is_c_abi_list_element_type(elem),
            Ty::Struct(_) => true,
            ty if is_c_abi_mixed_str_result_type(ty) => true,
            ty if is_c_abi_str_result_type(ty) => true,
            ty if is_c_abi_option_str_result_type(ty) => true,
            ty if is_c_abi_scalar_enum_payload_type(ty)
                && !is_c_abi_pure_scalar_option_chain(ty)
                && !is_nested_str_option_shape(ty) =>
            {
                true
            }
            _ => false,
        },
        Ty::Result(ok, err) => {
            (matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (matches!(ok.as_ref(), Ty::Str) && matches!(err.as_ref(), Ty::Str))
                || (matches!(ok.as_ref(), Ty::Int | Ty::Bool) && err.as_ref() == &Ty::Str)
                || (ok.as_ref() == &Ty::Str && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (is_c_abi_tuple_payload_type(ok.as_ref())
                    && is_c_abi_tuple_payload_type(err.as_ref()))
                || (is_c_abi_scalar_vector_payload_type(ok.as_ref())
                    && is_c_abi_scalar_vector_payload_type(err.as_ref()))
                || is_c_abi_struct_result_shape(ty)
                || (is_c_abi_scalar_enum_payload_type(ok) && is_c_abi_scalar_enum_payload_type(err))
                || c_abi_option_str_result_shape(ty).is_some()
                || is_c_abi_safe_enum_result_composition(ty, ok, err)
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
/// scalar structural tuples with `Int`/`Bool` elements (D350, D417),
/// scalar-user-enum-payload `Option`/`Result` rows (D358), and recursively
/// nested lists of those.
/// Other nested option shapes remain rejected as list elements.
pub(crate) fn is_c_abi_list_element_type(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str | Ty::Enum(_) | Ty::Struct(_) => true,
        Ty::Tuple(_) if is_c_abi_tuple_type(ty) => true,
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => true,
        Ty::List(inner) => is_c_abi_nested_list_element_type(inner),
        Ty::Option(_) if c_abi_nested_scalar_option_depth(ty).is_some() => true,
        Ty::Option(_) if is_nested_str_option_shape(ty) => true,
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Int | Ty::Bool | Ty::Str => true,
            Ty::Tuple(_) if is_c_abi_tuple_payload_type(inner.as_ref()) => true,
            Ty::Vector(..) if is_c_abi_scalar_vector_payload_type(inner.as_ref()) => true,
            Ty::List(elem) => is_c_abi_list_element_type(elem),
            Ty::Struct(_) => true,
            ty if is_c_abi_mixed_str_result_type(ty) => true,
            ty if is_c_abi_str_result_type(ty) => true,
            ty if is_c_abi_option_str_result_type(ty) => true,
            ty if is_c_abi_scalar_enum_payload_type(ty)
                && !is_c_abi_pure_scalar_option_chain(ty)
                && !is_nested_str_option_shape(ty) =>
            {
                true
            }
            _ => false,
        },
        Ty::Result(ok, err) => {
            (matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (matches!(ok.as_ref(), Ty::Str) && matches!(err.as_ref(), Ty::Str))
                || (matches!(ok.as_ref(), Ty::Int | Ty::Bool) && err.as_ref() == &Ty::Str)
                || (ok.as_ref() == &Ty::Str && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || (is_c_abi_tuple_payload_type(ok.as_ref())
                    && is_c_abi_tuple_payload_type(err.as_ref()))
                || (is_c_abi_scalar_vector_payload_type(ok.as_ref())
                    && is_c_abi_scalar_vector_payload_type(err.as_ref()))
                || is_c_abi_struct_result_shape(ty)
                || (is_c_abi_scalar_enum_payload_type(ok) && is_c_abi_scalar_enum_payload_type(err))
                || c_abi_option_str_result_shape(ty).is_some()
                || is_c_abi_safe_enum_result_composition(ty, ok, err)
        }
        _ => false,
    }
}

/// True when a `Result` is struct-shaped for the C ABI: each side is a
/// plain `Int`/`Bool` or a `Ty::Struct` (profile-validated by the resolver
/// through [`is_c_abi_struct_payload_type`]), and at least one side is a
/// struct (D355, D420, D427, D430). Plain/plain results keep
/// `CAbiClass::ScalarResult`.
fn is_c_abi_struct_result_shape(ty: &Ty) -> bool {
    let Ty::Result(ok, err) = ty else {
        return false;
    };
    let side_shape = |side: &Ty| matches!(side, Ty::Int | Ty::Bool | Ty::Struct(_));
    let has_struct = matches!(ok.as_ref(), Ty::Struct(_)) || matches!(err.as_ref(), Ty::Struct(_));
    has_struct && side_shape(ok) && side_shape(err)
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
            Ty::Tuple(_) if is_c_abi_tuple_payload_type(inner) => CAbiClass::TupleOption,
            Ty::Struct(_) => CAbiClass::StructOption,
            Ty::Vector(..) if is_c_abi_scalar_vector_payload_type(inner) => CAbiClass::VectorOption,
            inner if is_c_abi_mixed_str_result_type(inner) => CAbiClass::MixedResultOption,
            inner if is_c_abi_str_result_type(inner) => CAbiClass::StrResultOption,
            inner if is_c_abi_option_str_result_type(inner) => CAbiClass::OptionStrResultOption,
            inner
                if is_c_abi_scalar_enum_payload_type(inner)
                    && !is_c_abi_pure_scalar_option_chain(inner)
                    && !is_nested_str_option_shape(inner) =>
            {
                CAbiClass::EnumOption
            }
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
            } else if is_c_abi_tuple_payload_type(ok) && is_c_abi_tuple_payload_type(err) {
                CAbiClass::TupleResult
            } else if is_c_abi_struct_result_shape(ty) {
                CAbiClass::StructResult
            } else if is_c_abi_scalar_vector_payload_type(ok)
                && is_c_abi_scalar_vector_payload_type(err)
            {
                CAbiClass::VectorResult
            } else if c_abi_option_str_result_shape(ty).is_some() {
                CAbiClass::OptionStrResult
            } else if is_c_abi_scalar_enum_payload_type(ok)
                && is_c_abi_scalar_enum_payload_type(err)
            {
                CAbiClass::EnumResult
            } else if is_c_abi_safe_enum_result_composition(ty, ok, err) {
                CAbiClass::EnumResult
            } else {
                CAbiClass::Unsupported
            }
        }
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type(ty) => CAbiClass::ScalarTuple,
        Ty::Tuple(_) if is_c_abi_affine_tuple_shape_syntactic(ty) => CAbiClass::AffineTuple,
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => CAbiClass::ScalarVector,
        _ => CAbiClass::Unsupported,
    }
}

/// Classification of `ty` with definition-aware scalar-versus-affine tuple
/// disambiguation (D446). Only standalone structural tuples differ from
/// [`c_abi_class`]: `(Leaf, Int)` classifies as `ScalarTuple` while
/// `(Aff, Int)` classifies as `AffineTuple`. Payload `Option`/`Result`
/// classes are the same for both tuple profiles.
#[cfg(test)]
pub(crate) fn c_abi_class_with_defs(ty: &Ty, defs: TypeDefs<'_>) -> CAbiClass {
    match ty {
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type_with_defs(ty, defs) => CAbiClass::ScalarTuple,
        Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, defs) => CAbiClass::AffineTuple,
        _ => c_abi_class(ty),
    }
}

/// True when `ty` is a structural tuple with at least two fields, each
/// `Int`, `Bool`, a nested scalar structural tuple of the same profile, a
/// fixed-width scalar vector `Vector[Int|Bool, N]` (`1 <= N <= 16`), a
/// scalar user struct (D349/D350, D417, D423, D445, D446), or a
/// scalar-payload user enum (D447). Such tuples flatten to the C-ABI
/// `%T.CTuple<N> = { i64, ... }` row with one word per scalar leaf, vector
/// lane, or scalar-enum row word and `Bool` leaves normalized to 0/1. Struct
/// and enum elements are validated against the D435/D447 scalar profile by
/// [`is_c_abi_scalar_tuple_type_with_defs`] in the resolver and backends;
/// other element types remain unsupported, while list elements (D350),
/// arbitrary-arity standalone values (D417), nested scalar tuples (D423),
/// and `Option`/`Result` payloads (D351, D420) are supported.
pub(crate) fn is_c_abi_scalar_tuple_type(ty: &Ty) -> bool {
    let Ty::Tuple(elems) = ty else {
        return false;
    };
    elems.len() >= 2
        && elems.iter().all(|elem| {
            matches!(elem, Ty::Int | Ty::Bool | Ty::Struct(_) | Ty::Enum(_))
                || (matches!(elem, Ty::Vector(..)) && is_c_abi_scalar_vector_type(elem))
                || is_c_abi_scalar_tuple_type(elem)
        })
}

/// True when `ty` is a scalar structural tuple whose scalar user struct and
/// scalar-payload user enum elements (including nested structs/tuples/enums)
/// satisfy the D435/D447 scalar profile (D446, D447). Uses a per-call visited
/// set so by-value recursive definitions fail validation instead of looping.
pub(crate) fn is_c_abi_scalar_tuple_type_with_defs(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let mut visited = HashSet::new();
    is_c_abi_scalar_tuple_type_inner(ty, defs, &mut visited)
}

fn is_c_abi_scalar_tuple_type_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    let Ty::Tuple(elems) = ty else {
        return false;
    };
    elems.len() >= 2
        && elems.iter().all(|elem| match elem {
            Ty::Int | Ty::Bool => true,
            Ty::Vector(..) => is_c_abi_scalar_vector_type(elem),
            Ty::Struct(_) => is_c_abi_scalar_struct_type_inner(elem, defs, visited),
            Ty::Enum(_) => is_c_abi_scalar_user_enum_type_inner(elem, defs, visited),
            Ty::Tuple(_) => is_c_abi_scalar_tuple_type_inner(elem, defs, visited),
            _ => false,
        })
}

/// True when `ty` is a scalar structural tuple admissible as an
/// `Option`/`Result` C-ABI payload: at least two `Int`/`Bool` or scalar
/// vector leaves with nested scalar tuples flattened (D351, D420, D423,
/// D445). Wide scalar tuples use widened `1 + max(payload C words)`
/// `Option`/`Result` rows.
pub(crate) fn is_c_abi_scalar_tuple_payload_type(ty: &Ty) -> bool {
    is_c_abi_scalar_tuple_type(ty)
}

/// True when `ty` is an admissible affine structural tuple element shape
/// (D428, D439, D443, D444): `Int`, `Bool`, `Str`, a user struct (scalar or
/// affine profile validated with definitions), a scalar- or affine-payload
/// user enum (validated with definitions), a fixed-width scalar vector, or a
/// nested scalar/affine structural tuple.
fn is_c_abi_affine_tuple_element(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str => true,
        Ty::Struct(_) | Ty::Enum(_) => true,
        Ty::Vector(..) => is_c_abi_scalar_vector_type(ty),
        Ty::Tuple(_) => is_c_abi_scalar_tuple_type(ty) || is_c_abi_affine_tuple_shape_syntactic(ty),
        _ => false,
    }
}

/// True when `ty` is a structural tuple shape with at least two elements
/// whose leaves are `Int`, `Bool`, `Str`, user structs, user enums, scalar
/// structural tuples, fixed-width scalar vectors, or nested scalar/affine
/// structural tuples (D428, D439, D443). Profiles are validated with
/// definitions by `c_abi_tuple_c_words` and the resolver.
pub(crate) fn is_c_abi_tuple_shape(ty: &Ty) -> bool {
    let Ty::Tuple(elems) = ty else {
        return false;
    };
    elems.len() >= 2 && elems.iter().all(is_c_abi_affine_tuple_element)
}

/// True when `ty` is an affine structural tuple (D428, D439, D446): a tuple
/// shape with at least two elements and at least one real `Str` leaf
/// recursively through nested tuples, affine user structs, or affine-payload
/// user enums. Scalar user struct elements contribute no `Str` leaf, so
/// `(Leaf, Int)` is a scalar tuple while `(Aff, Int)` is affine. Such tuples
/// map to `%T.CTupleAffine<W>` memory rows of `W = flattened scalar leaves +
/// 2 * Str leaves` C words (`Int`/`Bool` and scalar aggregate leaves one
/// word, `Str` `{ptr, len}` two words).
pub(crate) fn is_c_abi_affine_tuple_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let mut visited = HashSet::new();
    is_c_abi_affine_tuple_type_inner(ty, defs, &mut visited)
}

fn is_c_abi_affine_tuple_type_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    is_c_abi_tuple_shape(ty) && c_abi_affine_tuple_has_str_inner(ty, defs, visited)
}

/// Syntactic tuple-`Str` check used only by definition-free shape
/// classification (`c_abi_class`, `is_c_abi_tuple_type`): treats every user
/// struct/enum element as a possible `Str` carrier. Semantic decisions use
/// the profile-aware [`is_c_abi_affine_tuple_type`].
fn c_abi_tuple_has_str_syntactic(ty: &Ty) -> bool {
    let Ty::Tuple(elems) = ty else {
        return false;
    };
    if !is_c_abi_tuple_shape(ty) {
        return false;
    }
    elems.iter().any(|elem| match elem {
        Ty::Str => true,
        Ty::Struct(_) | Ty::Enum(_) => true,
        Ty::Tuple(_) => c_abi_tuple_has_str_syntactic(elem),
        _ => false,
    })
}

/// Syntactic affine-tuple shape check (see [`is_c_abi_affine_tuple_type`]).
fn is_c_abi_affine_tuple_shape_syntactic(ty: &Ty) -> bool {
    is_c_abi_tuple_shape(ty) && c_abi_tuple_has_str_syntactic(ty)
}

/// True when `ty` is a scalar or affine structural tuple C-ABI value
/// (D428, D439).
pub(crate) fn is_c_abi_tuple_type(ty: &Ty) -> bool {
    is_c_abi_scalar_tuple_type(ty) || is_c_abi_affine_tuple_shape_syntactic(ty)
}

/// True when `ty` is a scalar or affine structural tuple admissible as an
/// `Option`/`Result` C-ABI payload (D351, D420, D423, D428, D439).
pub(crate) fn is_c_abi_tuple_payload_type(ty: &Ty) -> bool {
    is_c_abi_tuple_type(ty)
}

/// C-ABI qword count of a scalar or affine structural tuple row (D428,
/// D439): scalar tuples use their D417 arity, affine tuples count one word
/// per `Int`/`Bool`, scalar struct, scalar tuple, or vector leaf and two
/// words per `Str` leaf recursively.
pub(crate) fn c_abi_tuple_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    let mut visited = HashSet::new();
    c_abi_tuple_c_words_inner(ty, defs, &mut visited)
}

/// True when an affine structural tuple has at least one real `Str` leaf
/// recursively through nested tuples, affine user structs, or affine-payload
/// user enums (D443). Uses the shared `visited` set so by-value recursive
/// type definitions terminate.
fn c_abi_affine_tuple_has_str_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    let Ty::Tuple(elems) = ty else {
        return false;
    };
    if !is_c_abi_tuple_shape(ty) {
        return false;
    }
    elems.iter().any(|elem| match elem {
        Ty::Str => true,
        Ty::Tuple(_) => is_c_abi_affine_tuple_type_inner(elem, defs, visited),
        Ty::Struct(_) => is_c_abi_affine_struct_type_inner(elem, defs, visited),
        Ty::Enum(_) => is_c_abi_affine_user_enum_type_inner(elem, defs, visited),
        _ => false,
    })
}

fn c_abi_tuple_c_words_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> Option<usize> {
    if is_c_abi_scalar_tuple_type_with_defs(ty, defs) {
        return Some(c_abi_scalar_tuple_c_words(c_abi_scalar_tuple_arity(
            ty, defs,
        )));
    }
    if !is_c_abi_affine_tuple_type_inner(ty, defs, visited) {
        return None;
    }
    let Ty::Tuple(elems) = ty else {
        return None;
    };
    let mut total = 0usize;
    for elem in elems {
        total += match elem {
            Ty::Int | Ty::Bool => 1,
            Ty::Str => 2,
            Ty::Struct(_) => {
                if is_c_abi_affine_struct_type_inner(elem, defs, visited) {
                    c_abi_affine_struct_c_words(elem, defs)?
                } else {
                    c_abi_scalar_struct_field_leaf_count(elem, defs)?
                }
            }
            Ty::Enum(_) => {
                if is_c_abi_affine_user_enum_type_inner(elem, defs, visited) {
                    c_abi_affine_user_enum_c_words(elem, defs)?
                } else if is_c_abi_scalar_user_enum_type(elem, defs) {
                    let max_fields = c_abi_scalar_user_enum_max_fields(elem, defs)?;
                    c_abi_scalar_user_enum_c_words(max_fields)
                } else {
                    return None;
                }
            }
            Ty::Vector(..) => c_abi_scalar_vector_lanes(elem),
            Ty::Tuple(_) => c_abi_tuple_c_words_inner(elem, defs, visited)?,
            _ => return None,
        };
    }
    if !c_abi_affine_tuple_has_str_inner(ty, defs, visited) {
        return None;
    }
    Some(total)
}

/// Shared SysV placement of an affine structural tuple (D428, D439): affine
/// tuples have at least three C words and always cross by memory
/// (`byval`/`sret`).
pub(crate) fn c_abi_affine_tuple_passing(ty: &Ty, defs: TypeDefs<'_>) -> CAbiArgPassing {
    CAbiArgPassing::Memory(c_abi_tuple_c_words(ty, defs).unwrap_or(3) * 8)
}

/// Flattened scalar-leaf count of a classified scalar tuple C-ABI value
/// (D417, D423, D445, D446, D447): one C word per `Int`/`Bool` leaf, scalar
/// vector lane, scalar user struct leaf, or scalar user enum row word,
/// recursively through nested scalar tuples.
pub(crate) fn c_abi_scalar_tuple_arity(ty: &Ty, defs: TypeDefs<'_>) -> usize {
    match ty {
        Ty::Tuple(elems) if is_c_abi_scalar_tuple_type(ty) => elems
            .iter()
            .map(|elem| match elem {
                Ty::Int | Ty::Bool => 1,
                Ty::Vector(..) => c_abi_scalar_vector_lanes(elem),
                Ty::Struct(_) => c_abi_scalar_struct_leaf_count(elem, defs)
                    .expect("validated scalar struct tuple element"),
                Ty::Enum(_) => c_abi_scalar_user_enum_leaf_words(elem, defs)
                    .expect("validated scalar enum tuple element"),
                Ty::Tuple(_) => c_abi_scalar_tuple_arity(elem, defs),
                _ => unreachable!("validated scalar tuple element"),
            })
            .sum(),
        _ => unreachable!("scalar tuple type expected"),
    }
}

/// Bool normalization flags for the flattened scalar leaves of a classified
/// scalar structural tuple (D423, D446, D447): one flag per C word, in
/// flattening order, recursing through scalar user struct elements; scalar
/// enum words are variant-dependent and stay unflagged here (their tags and
/// payload `Bool` leaves normalize inside enum conversion).
#[cfg(test)]
pub(crate) fn c_abi_scalar_tuple_bool_leaves(ty: &Ty, defs: TypeDefs<'_>) -> Vec<bool> {
    match ty {
        Ty::Tuple(elems) if is_c_abi_scalar_tuple_type(ty) => {
            let mut leaves = Vec::new();
            for elem in elems {
                match elem {
                    Ty::Int => leaves.push(false),
                    Ty::Bool => leaves.push(true),
                    Ty::Vector(..) => {
                        let lanes = c_abi_scalar_vector_lanes(elem);
                        let bool_lanes = c_abi_scalar_vector_bool(elem);
                        leaves.extend(std::iter::repeat_n(bool_lanes, lanes));
                    }
                    Ty::Struct(_) => leaves.extend(c_abi_scalar_struct_leaf_bools(elem, defs)),
                    Ty::Enum(_) => {
                        let words = c_abi_scalar_user_enum_leaf_words(elem, defs)
                            .expect("validated scalar enum tuple element");
                        leaves.extend(std::iter::repeat_n(false, words));
                    }
                    Ty::Tuple(_) => leaves.extend(c_abi_scalar_tuple_bool_leaves(elem, defs)),
                    _ => unreachable!("validated scalar tuple element"),
                }
            }
            leaves
        }
        _ => unreachable!("scalar tuple type expected"),
    }
}

/// Bool normalization flags for the flattened scalar leaves of a validated
/// scalar user struct (D446), matching [`c_abi_scalar_struct_leaf_count`].
#[cfg(test)]
fn c_abi_scalar_struct_leaf_bools(ty: &Ty, defs: TypeDefs<'_>) -> Vec<bool> {
    let Ty::Struct(name) = ty else {
        unreachable!("scalar struct type expected")
    };
    let def = defs
        .struct_def(name)
        .expect("validated scalar struct definition");
    let mut leaves = Vec::new();
    for field in &def.fields {
        c_abi_scalar_struct_field_leaf_bools(&field.ty, defs, &mut leaves);
    }
    leaves
}

#[cfg(test)]
fn c_abi_scalar_struct_field_leaf_bools(ty: &Ty, defs: TypeDefs<'_>, out: &mut Vec<bool>) {
    match ty {
        Ty::Int => out.push(false),
        Ty::Bool => out.push(true),
        Ty::Struct(_) => out.extend(c_abi_scalar_struct_leaf_bools(ty, defs)),
        Ty::Enum(_) => {
            let words =
                c_abi_scalar_user_enum_leaf_words(ty, defs).expect("validated scalar enum field");
            out.extend(std::iter::repeat_n(false, words));
        }
        Ty::Tuple(_) => out.extend(c_abi_scalar_tuple_bool_leaves(ty, defs)),
        Ty::Vector(..) => {
            let lanes = c_abi_scalar_vector_lanes(ty);
            let bool_lanes = c_abi_scalar_vector_bool(ty);
            out.extend(std::iter::repeat_n(bool_lanes, lanes));
        }
        _ => unreachable!("validated scalar struct field"),
    }
}

/// C-ABI qword count of a scalar structural tuple with `arity` flattened
/// scalar leaves (D417, D423): one qword per leaf (tuples have at least two
/// leaves).
pub(crate) fn c_abi_scalar_tuple_c_words(arity: usize) -> usize {
    arity.max(2)
}

/// Shared SysV placement of a scalar structural tuple with `arity` elements
/// (D417): two-element tuples use two GP slots, wider tuples cross by memory
/// (`byval` parameter and hidden `sret` return).
pub(crate) fn c_abi_scalar_tuple_passing(arity: usize) -> CAbiArgPassing {
    if arity > 2 {
        CAbiArgPassing::Memory(arity * 8)
    } else {
        CAbiArgPassing::Gp(arity)
    }
}

/// True when a scalar structural tuple row is wider than two qwords and
/// therefore memory-passed/returned (D417).
pub(crate) fn c_abi_scalar_tuple_is_memory(arity: usize) -> bool {
    arity > 2
}

/// True for a fixed-width scalar vector `Vector[Int|Bool, N]` with
/// `N` in `1..=16` (D415). The C-ABI row is `N` `i64` words with `Bool` lanes
/// normalized to `0`/`1`; vectors wider than two words cross by memory on
/// SysV, while one- or two-lane rows use GP slots.
pub(crate) fn is_c_abi_scalar_vector_type(ty: &Ty) -> bool {
    matches!(
        ty,
        Ty::Vector(elem, lanes)
            if matches!(elem.as_ref(), Ty::Int | Ty::Bool) && (1..=16).contains(lanes)
    )
}

/// Lane count of a classified scalar vector C-ABI value (D415).
pub(crate) fn c_abi_scalar_vector_lanes(ty: &Ty) -> usize {
    match ty {
        Ty::Vector(_, lanes) if is_c_abi_scalar_vector_type(ty) => *lanes as usize,
        _ => unreachable!("scalar vector type expected"),
    }
}

/// True when the scalar vector's lanes are `Bool` and normalize to 0/1
/// (D415).
pub(crate) fn c_abi_scalar_vector_bool(ty: &Ty) -> bool {
    match ty {
        Ty::Vector(elem, _) if is_c_abi_scalar_vector_type(ty) => **elem == Ty::Bool,
        _ => unreachable!("scalar vector type expected"),
    }
}

/// True when `ty` is a scalar vector admissible as an `Option`/`Result`
/// C-ABI payload (D421): a fixed-width `Vector[Int|Bool, N]` with `N` in
/// `1..=16`. One-lane payload rows pad a second zero word so every
/// `Option`/`Result` payload row stays a memory aggregate.
pub(crate) fn is_c_abi_scalar_vector_payload_type(ty: &Ty) -> bool {
    is_c_abi_scalar_vector_type(ty)
}

/// C-ABI qword count of a scalar vector payload inside an `Option`/`Result`
/// row (D421): the lane count padded to at least two words.
pub(crate) fn c_abi_scalar_vector_payload_c_words(lanes: usize) -> usize {
    lanes.max(2)
}

c_abi_class_predicates! {
    /// True for a `Option[(Int|Bool, Int|Bool)]` C-ABI value (D351).
    is_c_abi_tuple_option_type => TupleOption,
}

c_abi_class_predicates! {
    /// True for a `Result[(Int|Bool, Int|Bool), (Int|Bool, Int|Bool)]` C-ABI
    /// value (D351).
    is_c_abi_tuple_result_type => TupleResult,
}

c_abi_class_predicates! {
    /// True for an `Option[Vector[Int|Bool, N]]` C-ABI value (D421).
    is_c_abi_vector_option_type => VectorOption,
}

c_abi_class_predicates! {
    /// True for a `Result[Vector[Int|Bool, N], Vector[Int|Bool, M]]` C-ABI
    /// value (D421).
    is_c_abi_vector_result_type => VectorResult,
}

c_abi_class_predicates! {
    /// True for a syntactic `Option[Struct]` C-ABI value (D355); the resolver
    /// validates that the struct itself satisfies the scalar-field profile.
    is_c_abi_struct_option_type => StructOption,
}

c_abi_class_predicates! {
    /// True for a syntactic `Result[Struct, Struct]` C-ABI value (D355); the
    /// resolver validates both structs against the scalar-field profile.
    is_c_abi_struct_result_type => StructResult,
}

c_abi_class_predicates! {
    /// True for a syntactic `Option[payload]` enum-shaped C-ABI value (D357,
    /// D361), where the payload is a user enum (validated by the resolver against
    /// the scalar-payload profile), a scalar `Option[Int|Bool]`, or a scalar
    /// `Result[Int|Bool, Int|Bool]`.
    is_c_abi_enum_option_type => EnumOption,
}

c_abi_class_predicates! {
    /// True for a syntactic `Option[Result[Int|Bool, Str]]` /
    /// `Option[Result[Str, Int|Bool]]` C-ABI value (D366), mapping to the
    /// 32-byte `%T.COptionMixedResult = { i64, %T.CResultMixed }` aggregate.
    is_c_abi_mixed_result_option_type => MixedResultOption,
}

c_abi_class_predicates! {
    /// True for a syntactic `Option[Result[Str, Str]]` C-ABI value (D367),
    /// mapping to the 32-byte `%T.COptionStrResult = { i64, %T.CResultStr }`
    /// aggregate.
    is_c_abi_str_result_option_type => StrResultOption,
}

c_abi_class_predicates! {
    /// True for a syntactic `Result[Option[Str], Option[Str]]` or asymmetric
    /// `Result[Option[Str], Str]`/`Result[Str, Option[Str]]` C-ABI value
    /// (D372, D373), mapping to the 32-byte
    /// `%T.CResultOptionStr = { i64, %T.COptionStr }` aggregate.
    is_c_abi_option_str_result_type => OptionStrResult,
    /// True for a syntactic `Option[Result[Option[Str], Str]]` or
    /// `Option[Result[Str, Option[Str]]]` C-ABI value (D374), mapping to the
    /// 40-byte `%T.COptionOptionStrResult = { i64, %T.CResultOptionStr }`
    /// aggregate.
    is_c_abi_option_str_result_option_type => OptionStrResultOption,
}

c_abi_class_predicates! {
    /// True for a syntactic `Result[ok, err]` enum-shaped C-ABI value (D357,
    /// D361), where each side is a user enum (validated by the resolver against
    /// the scalar-payload profile), a scalar `Option[Int|Bool]`, or a scalar
    /// `Result[Int|Bool, Int|Bool]`.
    is_c_abi_enum_result_type => EnumResult,
}

/// True when `ty` is an `Option` chain (depth `1..=MAX_NESTED_OPTION_CHAIN_DEPTH`)
/// over nested scalar option chains, a scalar `Result`, plain scalars, a
/// user enum, a user struct, or a structural tuple (D425, D432, D433): such
/// option sides are safe nested enum-shaped composites. Nested compositions
/// are admitted by the resolver only when every nested user enum/struct
/// satisfies the scalar/affine payload profiles, and conversion helpers use
/// explicit per-side C/row widths rather than symmetric word copies.
pub(crate) fn is_c_abi_safe_enum_option_side(ty: &Ty) -> bool {
    let mut depth = 0usize;
    let mut current = ty;
    while let Ty::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    if depth == 0 || depth > MAX_NESTED_OPTION_CHAIN_DEPTH {
        return false;
    }
    match current {
        Ty::Int | Ty::Bool => depth == 1 || c_abi_nested_scalar_option_depth(ty).is_some(),
        Ty::Str => true,
        Ty::Result(ok, err) => is_c_abi_safe_enum_result_composition(current, ok, err),
        Ty::Enum(_) | Ty::Struct(_) => true,
        Ty::Tuple(_) if is_c_abi_tuple_type(current) => true,
        Ty::Vector(..) if is_c_abi_scalar_vector_type(current) => true,
        Ty::List(inner) if is_c_abi_list_element_type(inner) => true,
        _ => false,
    }
}

/// True for a nested enum-shaped composite side (D425, D432, D433, D434,
/// D456): plain `Int`/`Bool`, a user enum or user struct (profile-validated
/// by the resolver), a scalar or affine structural tuple, a fixed-width
/// scalar vector, a C-ABI-safe C list, safe option compositions, or
/// recursively nested scalar `Result`s over those.
pub(crate) fn is_c_abi_safe_enum_composite_side(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str | Ty::Enum(_) | Ty::Struct(_) => true,
        Ty::Tuple(_) if is_c_abi_tuple_type(ty) => true,
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => true,
        Ty::List(inner) if is_c_abi_list_element_type(inner) => true,
        Ty::Option(_) => is_c_abi_safe_enum_option_side(ty),
        Ty::Result(ok, err) => is_c_abi_safe_enum_result_composition(ty, ok, err),
        _ => false,
    }
}

/// True for a nested `Result` composition used as a composite side (D425,
/// D452, D453): both sides must be safe composite sides. Dedicated
/// `StrResult`/`MixedStrResult`/`OptionStrResult` classes keep precedence in
/// classification; other `Str`-bearing pairs share the generic `EnumResult`
/// row with a plain `Str` side.
fn is_c_abi_safe_enum_result_composition(_ty: &Ty, ok: &Ty, err: &Ty) -> bool {
    is_c_abi_safe_enum_composite_side(ok) && is_c_abi_safe_enum_composite_side(err)
}

/// True when `ty` is a non-empty `Option` chain whose innermost payload is a
/// plain `Int`/`Bool` (D425): such chains keep their dedicated
/// `ScalarOption`/`NestedScalarOption` classification and must never be
/// reclassified as enum-shaped payload sides when the chain exceeds the
/// depth bound.
pub(crate) fn is_c_abi_pure_scalar_option_chain(ty: &Ty) -> bool {
    let mut depth = 0usize;
    let mut current = ty;
    while let Ty::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    depth > 0 && matches!(current, Ty::Int | Ty::Bool)
}

/// True for a scalar enum-shaped C-ABI payload (D361, D424, D425): a user
/// enum (syntactically; the resolver validates the scalar-payload profile),
/// a scalar `Option[Int|Bool]` (`%T.COption`), a scalar
/// `Result[Int|Bool, Int|Bool]` (`%T.CResult`), a plain `Int`/`Bool` side of
/// a mixed enum-shaped `Result` (D424), a C-ABI-safe C list side (D456), or a
/// nested safe enum-shaped `Option`/`Result` composition over nested scalar
/// option chains and plain scalars (D425). Enum-shaped aggregates share the
/// `{ i64 tag, i64 payload }` profile and can be nested inside a standalone
/// enum-shaped `Option`/`Result` (D361, D425); plain `Int`/`Bool` sides use
/// the normalized two-word side row `{value, 0}` when mixed with an
/// enum-shaped `Result` side (D424).
fn is_c_abi_scalar_enum_payload_type(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Enum(_) | Ty::Struct(_) => true,
        Ty::Tuple(_) if is_c_abi_tuple_type(ty) => true,
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => true,
        Ty::List(inner) if is_c_abi_list_element_type(inner) => true,
        Ty::Option(_) => is_c_abi_safe_enum_option_side(ty),
        Ty::Result(ok, err) => is_c_abi_safe_enum_result_composition(ty, ok, err),
        _ => false,
    }
}

/// True when `ty` is admissible as one field of a scalar user struct
/// (D353, D416, D435, D446, D447): `Int`, `Bool`, a nested scalar user struct,
/// a scalar structural tuple (validated recursively), a fixed-width scalar
/// vector, or a scalar-payload user enum. All such fields flatten to scalar
/// row words with no `Str` or affine leaves; a scalar enum field contributes
/// its tag and widest-variant payload words, normalized inside enum
/// conversion.
pub(crate) fn is_c_abi_scalar_struct_field_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let mut visited = HashSet::new();
    is_c_abi_scalar_struct_field_type_inner(ty, defs, &mut visited)
}

/// True for a standalone scalar user struct with at least one field, each
/// `Int`, `Bool`, a nested scalar user struct, a scalar structural tuple, a
/// fixed-width scalar vector, or a scalar-payload user enum (D353, D416,
/// D435, D447). Such structs flatten to
/// the C-ABI `%T.CStruct_<Name> = { i64, ... }` row with `max(2, leaves)`
/// words and scalar `Bool` leaves normalized to `0`/`1`; a one-leaf row pads
/// a second zero word. Zero-field and affine/non-scalar-field structs remain
/// unsupported; by-value recursive definitions are rejected by the resolver
/// and fail classification here without looping.
pub(crate) fn is_c_abi_scalar_struct_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let mut visited = HashSet::new();
    is_c_abi_scalar_struct_type_inner(ty, defs, &mut visited)
}

fn is_c_abi_scalar_struct_type_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    let Ty::Struct(name) = ty else {
        return false;
    };
    let key = format!("S:{name}");
    if !visited.insert(key.clone()) {
        return false;
    }
    let Some(def) = defs.struct_def(name) else {
        visited.remove(&key);
        return false;
    };
    let result = !def.fields.is_empty()
        && def
            .fields
            .iter()
            .all(|field| is_c_abi_scalar_struct_field_type_inner(&field.ty, defs, visited));
    visited.remove(&key);
    result
}

fn is_c_abi_scalar_struct_field_type_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    match ty {
        Ty::Int | Ty::Bool => true,
        Ty::Struct(_) => is_c_abi_scalar_struct_type_inner(ty, defs, visited),
        Ty::Enum(_) => is_c_abi_scalar_user_enum_type_inner(ty, defs, visited),
        Ty::Tuple(_) => is_c_abi_scalar_tuple_type_inner(ty, defs, visited),
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => true,
        _ => false,
    }
}

/// Flattened scalar leaf count of one admissible scalar user struct field
/// (D435, D447): one word for `Int`/`Bool`, the recursive leaf count for a
/// nested scalar struct, the flattened arity for a scalar tuple, the lane
/// count for a fixed-width scalar vector, and the tag plus widest-variant
/// payload word count for a scalar-payload user enum.
pub(crate) fn c_abi_scalar_struct_field_leaf_count(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    if !is_c_abi_scalar_struct_field_type(ty, defs) {
        return None;
    }
    match ty {
        Ty::Int | Ty::Bool => Some(1),
        Ty::Struct(_) => c_abi_scalar_struct_leaf_count(ty, defs),
        Ty::Enum(_) => c_abi_scalar_user_enum_leaf_words(ty, defs),
        Ty::Tuple(_) => Some(c_abi_scalar_tuple_arity(ty, defs)),
        Ty::Vector(..) => Some(c_abi_scalar_vector_lanes(ty)),
        _ => None,
    }
}

/// Flattened scalar leaf count of a validated scalar user struct (D435): the
/// sum of its recursive field leaf counts, matching the internal owned
/// layout's qword count.
pub(crate) fn c_abi_scalar_struct_leaf_count(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    if !is_c_abi_scalar_struct_type(ty, defs) {
        return None;
    }
    let Ty::Struct(name) = ty else {
        return None;
    };
    let def = defs.struct_def(name)?;
    let mut leaves = 0usize;
    for field in &def.fields {
        leaves += c_abi_scalar_struct_field_leaf_count(&field.ty, defs)?;
    }
    Some(leaves)
}

/// C-ABI qword count of a validated scalar user struct row (D416, D435):
/// one word per flattened scalar leaf, padded to at least two words.
pub(crate) fn c_abi_scalar_struct_row_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    c_abi_scalar_struct_leaf_count(ty, defs).map(c_abi_scalar_struct_c_words)
}

/// Shared SysV placement of a validated scalar user struct (D416, D435):
/// one/two flattened leaves use two GP slots, three or more leaves cross by
/// memory (`byval` parameter and hidden `sret` return).
pub(crate) fn c_abi_scalar_struct_type_passing(ty: &Ty, defs: TypeDefs<'_>) -> CAbiArgPassing {
    let leaves = c_abi_scalar_struct_leaf_count(ty, defs).unwrap_or(1);
    c_abi_scalar_struct_passing(leaves)
}

/// True when a validated scalar user struct row is wider than two qwords and
/// therefore memory-passed/returned (D416, D435).
pub(crate) fn c_abi_scalar_struct_type_is_memory(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    c_abi_scalar_struct_leaf_count(ty, defs).is_some_and(c_abi_scalar_struct_is_memory)
}

/// True when `ty` is a scalar user struct admissible as an
/// `Option`/`Result` C-ABI payload: at least one `Int`/`Bool` field
/// (D355, D420). Wide scalar structs use widened `1 + max(payload C words)`
/// `Option`/`Result` rows.
pub(crate) fn is_c_abi_scalar_struct_payload_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    is_c_abi_scalar_struct_type(ty, defs)
}

/// True when `ty` is a scalar or affine user struct admissible as an
/// `Option`/`Result` C-ABI payload (D355, D420, D427): a scalar struct with
/// at least one `Int`/`Bool` field, or an affine struct with `Str`,
/// `Int`/`Bool`, nested scalar user struct, scalar structural tuple,
/// fixed-width scalar vector, or affine structural tuple fields and at least
/// one `Str` leaf (D440). Both kinds use widened
/// `1 + max(payload C words)` `Option`/`Result` rows.
pub(crate) fn is_c_abi_struct_payload_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    is_c_abi_scalar_struct_payload_type(ty, defs) || is_c_abi_affine_struct_type(ty, defs)
}

/// True when `ty` is an admissible affine user-struct field (D438, D440,
/// D442, D444): `Str`, an admissible scalar user-struct field (nested scalar
/// user struct, scalar structural tuple, or fixed-width scalar vector, D435),
/// a nested affine user struct, a nested scalar- or affine-payload user enum,
/// or an affine structural tuple whose elements satisfy the D439 profile.
fn is_c_abi_affine_struct_field_type(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    ty == &Ty::Str
        || is_c_abi_scalar_struct_field_type_inner(ty, defs, visited)
        || (matches!(ty, Ty::Struct(_)) && is_c_abi_affine_struct_type_inner(ty, defs, visited))
        || (matches!(ty, Ty::Enum(_))
            && (is_c_abi_affine_user_enum_type_inner(ty, defs, visited)
                || is_c_abi_scalar_user_enum_type(ty, defs)))
        || (is_c_abi_affine_tuple_type_inner(ty, defs, visited)
            && c_abi_tuple_c_words_inner(ty, defs, visited).is_some())
}

/// True when an admissible affine user-struct field carries a `Str` leaf
/// directly, through a nested affine user struct or affine-payload user enum,
/// or through a nested affine structural tuple (D438, D440, D442).
fn c_abi_affine_struct_field_has_str(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    ty == &Ty::Str
        || (matches!(ty, Ty::Tuple(_))
            && is_c_abi_affine_tuple_type_inner(ty, defs, visited)
            && c_abi_tuple_c_words_inner(ty, defs, visited).is_some())
        || (matches!(ty, Ty::Struct(_)) && is_c_abi_affine_struct_type_inner(ty, defs, visited))
        || (matches!(ty, Ty::Enum(_)) && is_c_abi_affine_user_enum_type_inner(ty, defs, visited))
}

/// True for an affine user struct with at least one field, every field
/// `Str`, an admissible scalar user-struct field (nested scalar user struct,
/// scalar structural tuple, or fixed-width scalar vector, D435), a nested
/// affine user struct or affine-payload user enum (D442), or an affine
/// structural tuple (D440), and at least one `Str` leaf recursively (D426,
/// D438). Such a struct maps to a `%T.CStructAffine_<Name>` memory row whose
/// words follow declaration order: one word per flattened scalar leaf, two
/// words (`ptr`, `len`) per `Str` field, a nested affine struct first emits
/// its own row (so nested rows are complete), a nested affine enum emits its
/// tag plus payload row words, and an affine structural tuple field
/// contributes its flattened tuple row words, padded to at least three
/// words. Every `Bool` leaf normalizes to `0`/`1`; every `Str` field
/// transfers or clones its buffer like an affine user-enum payload. By-value
/// recursive definitions fail classification without looping.
pub(crate) fn is_c_abi_affine_struct_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let mut visited = HashSet::new();
    is_c_abi_affine_struct_type_inner(ty, defs, &mut visited)
}

fn is_c_abi_affine_struct_type_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    let Ty::Struct(name) = ty else {
        return false;
    };
    let key = format!("S:{name}");
    if !visited.insert(key.clone()) {
        return false;
    }
    let Some(def) = defs.struct_def(name) else {
        visited.remove(&key);
        return false;
    };
    let result = !def.fields.is_empty()
        && def
            .fields
            .iter()
            .all(|field| is_c_abi_affine_struct_field_type(&field.ty, defs, visited))
        && def
            .fields
            .iter()
            .any(|field| c_abi_affine_struct_field_has_str(&field.ty, defs, visited));
    visited.remove(&key);
    result
}

/// C-ABI qword count of an affine user struct (D426, D438, D440, D442): one
/// word per flattened scalar leaf, two words per `Str` field, the recursive
/// row words per nested affine user struct, affine-payload user enum, or
/// affine structural tuple field, and at least three words so every affine
/// struct has a uniform memory-passed/returned row.
pub(crate) fn c_abi_affine_struct_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    if !is_c_abi_affine_struct_type(ty, defs) {
        return None;
    }
    let Ty::Struct(name) = ty else {
        return None;
    };
    let def = defs.struct_def(name)?;
    let mut words = 0usize;
    for field in &def.fields {
        words += if field.ty == Ty::Str {
            2
        } else if matches!(field.ty, Ty::Tuple(_)) {
            c_abi_tuple_c_words(&field.ty, defs)?
        } else if matches!(field.ty, Ty::Struct(_)) && is_c_abi_affine_struct_type(&field.ty, defs)
        {
            c_abi_affine_struct_c_words(&field.ty, defs)?
        } else if matches!(field.ty, Ty::Enum(_)) && is_c_abi_affine_user_enum_type(&field.ty, defs)
        {
            c_abi_affine_user_enum_c_words(&field.ty, defs)?
        } else if matches!(field.ty, Ty::Enum(_)) && is_c_abi_scalar_user_enum_type(&field.ty, defs)
        {
            c_abi_scalar_user_enum_c_words(c_abi_scalar_user_enum_max_fields(&field.ty, defs)?)
        } else {
            c_abi_scalar_struct_field_leaf_count(&field.ty, defs)?
        };
    }
    Some(words.max(3))
}

/// Shared SysV placement of an affine user struct (D426): every affine row
/// is at least three words (24 bytes) and crosses by memory (`byval`/`sret`).
pub(crate) fn c_abi_affine_struct_passing(ty: &Ty, defs: TypeDefs<'_>) -> CAbiArgPassing {
    CAbiArgPassing::Memory(c_abi_affine_struct_c_words(ty, defs).unwrap_or(3) * 8)
}

/// C-ABI qword count of a scalar user struct with `leaf_count` flattened
/// scalar leaves (D416, D435): one-leaf rows stay 16 bytes for compatibility,
/// wider rows carry one qword per leaf.
pub(crate) fn c_abi_scalar_struct_c_words(leaf_count: usize) -> usize {
    leaf_count.max(2)
}

/// Shared SysV placement of a scalar user struct with `leaf_count` flattened
/// scalar leaves (D416, D435): one/two leaves use two GP slots, three or more
/// leaves cross by memory (`byval` parameter and hidden `sret` return).
pub(crate) fn c_abi_scalar_struct_passing(leaf_count: usize) -> CAbiArgPassing {
    if leaf_count > 2 {
        CAbiArgPassing::Memory(leaf_count * 8)
    } else {
        CAbiArgPassing::Gp(2)
    }
}

/// True when a scalar user struct row is wider than two qwords and therefore
/// memory-passed/returned (D416, D435).
pub(crate) fn c_abi_scalar_struct_is_memory(leaf_count: usize) -> bool {
    leaf_count > 2
}

/// True when `ty` is a user enum whose variants are all C-ABI scalar rows
/// (D343, D418, D436, D447): the enum exists with at least one variant and
/// every variant has zero or more fields, each `Int`, `Bool`, a nested scalar
/// user struct, a scalar structural tuple, a fixed-width scalar vector, or a
/// nested scalar-payload user enum. The C row is `{ i64 tag, i64, ... }` with
/// the variant index, one word per flattened scalar leaf or nested enum word
/// (up to the widest variant), `Bool` leaves normalized inside each active
/// variant, and zeroed inactive words; `Str`/affine/compound fields remain
/// unsupported. D344 also maps standalone user-enum values as C-ABI
/// parameters and returns. By-value recursive definitions fail classification
/// without looping.
pub(crate) fn is_c_abi_scalar_user_enum_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let mut visited = HashSet::new();
    is_c_abi_scalar_user_enum_type_inner(ty, defs, &mut visited)
}

fn is_c_abi_scalar_user_enum_type_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    let Ty::Enum(name) = ty else {
        return false;
    };
    let key = format!("E:{name}");
    if !visited.insert(key.clone()) {
        return false;
    }
    let Some(def) = defs.enum_def(name) else {
        visited.remove(&key);
        return false;
    };
    let result = !def.variants.is_empty()
        && def.variants.iter().all(|variant| {
            variant
                .fields
                .iter()
                .all(|field| is_c_abi_scalar_struct_field_type_inner(field, defs, visited))
        });
    visited.remove(&key);
    result
}

/// True when `ty` is a scalar user enum admissible as a standalone
/// `Option`/`Result` C-ABI payload: any number of `Int`/`Bool` fields per
/// variant (D357, D419). `is_c_abi_scalar_user_enum_list_payload_type` is
/// the list-row counterpart and accepts the same profile.
pub(crate) fn is_c_abi_scalar_user_enum_payload_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    is_c_abi_scalar_user_enum_type(ty, defs)
}

/// True when `ty` is a scalar user enum admissible as an `Option`/`Result`
/// C-ABI list-row payload: any number of `Int`/`Bool` fields per variant
/// (D357, D419). List rows widen with the payload's C row words exactly like
/// standalone values.
pub(crate) fn is_c_abi_scalar_user_enum_list_payload_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    is_c_abi_scalar_user_enum_type(ty, defs)
}

/// True when `ty` is a scalar or affine user enum admissible as a standalone
/// `Option`/`Result` C-ABI payload (D357, D419, D429, D431): a scalar enum
/// with any number of `Int`/`Bool` fields per variant, or an affine enum
/// with any number of `Int`/`Bool`/`Str` fields per variant and at least one
/// `Str` field. Both use widened `1 + max(payload C words)` rows; an affine
/// enum payload contributes its D431 `%T.CEnumAffine[ _<Name>]` C row.
pub(crate) fn is_c_abi_user_enum_payload_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    is_c_abi_scalar_user_enum_payload_type(ty, defs) || is_c_abi_affine_user_enum_type(ty, defs)
}

/// True when `ty` is a scalar or affine user enum admissible as an
/// `Option`/`Result` C-ABI list-row payload (D357, D419, D429). List rows
/// widen with the payload's C row words exactly like standalone values.
pub(crate) fn is_c_abi_user_enum_list_payload_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    is_c_abi_scalar_user_enum_list_payload_type(ty, defs)
        || is_c_abi_affine_user_enum_type(ty, defs)
}

/// C-row qword count of a scalar enum-shaped payload stored inside an
/// `Option`/`Result` C-ABI row (D361, D419, D424, D425, D429, D431): a
/// scalar user enum uses its D418 C row width (`%T.CEnum` or
/// `%T.CEnum_<Name>`), an affine user enum uses its D431 row width
/// (`1 + max flattened payload words`, at least three), built-in scalar
/// `Option`/`Result` payloads and plain `Int`/`Bool` mixed-`Result` sides
/// use their conceptual two-word side row (`{value, 0}` for plain scalars),
/// and nested safe enum-shaped compositions add one outer tag word to the
/// payload side width (`1 + inner words` for `Option`, `1 + max(ok, err)`
/// for non-scalar `Result`).
pub(crate) fn c_abi_enum_payload_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str => Some(2),
        Ty::Enum(_) if is_c_abi_affine_user_enum_type(ty, defs) => {
            c_abi_affine_user_enum_c_words(ty, defs)
        }
        Ty::Enum(_) => {
            c_abi_scalar_user_enum_max_fields(ty, defs).map(c_abi_scalar_user_enum_c_words)
        }
        Ty::Struct(_) => c_abi_struct_payload_c_words(ty, defs),
        Ty::Tuple(_) => c_abi_tuple_payload_c_words(ty, defs),
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => Some(
            c_abi_scalar_vector_payload_c_words(c_abi_scalar_vector_lanes(ty)),
        ),
        Ty::Option(inner) if matches!(inner.as_ref(), Ty::Int | Ty::Bool) => Some(2),
        Ty::Option(inner) => c_abi_enum_payload_c_words(inner, defs).map(|words| words + 1),
        Ty::Result(ok, err)
            if matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool) =>
        {
            Some(2)
        }
        Ty::Result(ok, err) => {
            let ok_words = c_abi_enum_payload_c_words(ok, defs)?;
            let err_words = c_abi_enum_payload_c_words(err, defs)?;
            Some(1 + ok_words.max(err_words))
        }
        Ty::List(inner) if is_c_abi_list_element_type(inner) => Some(2),
        _ => None,
    }
}

/// C-row qword count of an enum-payload `Option[P]` C-ABI value (D357, D419):
/// one outer tag word followed by the payload's C row words. Narrow payloads
/// keep the legacy three-word `%T.COptionEnum` row; multi-field scalar user
/// enums widen the row to `1 + enum C words`.
pub(crate) fn c_abi_enum_option_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    let Ty::Option(inner) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::EnumOption {
        return None;
    }
    c_abi_enum_payload_c_words(inner, defs).map(|words| words + 1)
}

/// C-row qword count of an enum-payload `Result[P, Q]` C-ABI value (D357,
/// D419): one outer tag word followed by the wider payload C row words.
/// Narrow payloads keep the legacy three-word `%T.CResultEnum` row.
pub(crate) fn c_abi_enum_result_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    let Ty::Result(ok, err) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::EnumResult {
        return None;
    }
    let ok_words = c_abi_enum_payload_c_words(ok, defs)?;
    let err_words = c_abi_enum_payload_c_words(err, defs)?;
    Some(1 + ok_words.max(err_words))
}

/// C-row qword count of a struct-shaped payload stored inside an
/// `Option`/`Result` C-ABI row (D420, D427, D430): a scalar user struct uses
/// its D416 C row width (`%T.CStruct_<Name>`), an affine user struct uses
/// its D426 `%T.CStructAffine_<Name>` width, and a plain `Int`/`Bool` `Result`
/// side uses the conceptual two-word `{value, 0}` side row.
pub(crate) fn c_abi_struct_payload_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    if matches!(ty, Ty::Int | Ty::Bool) {
        return Some(2);
    }
    if is_c_abi_affine_struct_type(ty, defs) {
        return c_abi_affine_struct_c_words(ty, defs);
    }
    if !is_c_abi_scalar_struct_type(ty, defs) {
        return None;
    }
    c_abi_scalar_struct_row_c_words(ty, defs)
}

/// C-row qword count of a tuple-shaped payload stored inside an
/// `Option`/`Result` C-ABI row (D420, D428): a scalar structural tuple uses
/// its D417 arity and an affine structural tuple uses its D428 C word count.
pub(crate) fn c_abi_tuple_payload_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    c_abi_tuple_c_words(ty, defs)
}

/// C-row qword count of a struct-payload `Option[S]` C-ABI value (D355,
/// D420): one outer tag word followed by the payload's C row words. Narrow
/// payloads keep the legacy three-word `%T.COptionStruct` row; wide scalar
/// structs widen the row to `1 + struct C words`.
pub(crate) fn c_abi_struct_option_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    let Ty::Option(inner) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::StructOption {
        return None;
    }
    c_abi_struct_payload_c_words(inner, defs).map(|words| words + 1)
}

/// C-row qword count of a struct-payload `Result[S1, S2]` C-ABI value
/// (D355, D420, D430): one outer tag word followed by the wider payload C
/// row words, where each side is a user struct or a plain `Int`/`Bool`.
/// Narrow payloads keep the legacy three-word `%T.CResultStruct` row.
pub(crate) fn c_abi_struct_result_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    let Ty::Result(ok, err) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::StructResult {
        return None;
    }
    let ok_words = c_abi_struct_payload_c_words(ok, defs)?;
    let err_words = c_abi_struct_payload_c_words(err, defs)?;
    Some(1 + ok_words.max(err_words))
}

/// C-row qword count of a tuple-payload `Option[T]` C-ABI value (D351,
/// D420): one outer tag word followed by the payload's C row words. Narrow
/// two-element payloads keep the legacy three-word `%T.COptionTuple` row;
/// wider scalar tuples widen the row to `1 + tuple C words`.
pub(crate) fn c_abi_tuple_option_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    let Ty::Option(inner) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::TupleOption {
        return None;
    }
    c_abi_tuple_payload_c_words(inner, defs).map(|words| words + 1)
}

/// C-row qword count of a tuple-payload `Result[T1, T2]` C-ABI value
/// (D351, D420): one outer tag word followed by the wider payload C row
/// words. Narrow payloads keep the legacy three-word `%T.CResultTuple` row.
pub(crate) fn c_abi_tuple_result_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    let Ty::Result(ok, err) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::TupleResult {
        return None;
    }
    let ok_words = c_abi_tuple_payload_c_words(ok, defs)?;
    let err_words = c_abi_tuple_payload_c_words(err, defs)?;
    Some(1 + ok_words.max(err_words))
}

/// C-row qword count of a vector-shaped payload stored inside an
/// `Option`/`Result` C-ABI row (D421): the D415 C row width padded to at
/// least two payload words.
pub(crate) fn c_abi_vector_payload_c_words(ty: &Ty) -> Option<usize> {
    if !is_c_abi_scalar_vector_type(ty) {
        return None;
    }
    Some(c_abi_scalar_vector_payload_c_words(
        c_abi_scalar_vector_lanes(ty),
    ))
}

/// C-row qword count of a vector-payload `Option[V]` C-ABI value (D421):
/// one outer tag word followed by the payload's padded C row words.
pub(crate) fn c_abi_vector_option_c_words(ty: &Ty) -> Option<usize> {
    let Ty::Option(inner) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::VectorOption {
        return None;
    }
    c_abi_vector_payload_c_words(inner).map(|words| words + 1)
}

/// C-row qword count of a vector-payload `Result[V1, V2]` C-ABI value
/// (D421): one outer tag word followed by the wider payload C row words.
pub(crate) fn c_abi_vector_result_c_words(ty: &Ty) -> Option<usize> {
    let Ty::Result(ok, err) = ty else {
        return None;
    };
    if c_abi_class(ty) != CAbiClass::VectorResult {
        return None;
    }
    let ok_words = c_abi_vector_payload_c_words(ok)?;
    let err_words = c_abi_vector_payload_c_words(err)?;
    Some(1 + ok_words.max(err_words))
}

/// Byte size of a C-ABI large aggregate, accounting for widened
/// enum-, struct-, tuple-, and vector-payload `Option`/`Result` rows
/// (D419–D421).
pub(crate) fn c_abi_large_bytes_with_defs(ty: &Ty, defs: TypeDefs<'_>) -> usize {
    if let Some(words) = c_abi_affine_struct_c_words(ty, defs) {
        return words * 8;
    }
    if let Some(words) = c_abi_affine_user_enum_c_words(ty, defs) {
        return words * 8;
    }
    if is_c_abi_affine_tuple_type(ty, defs) {
        return c_abi_tuple_c_words(ty, defs).unwrap_or(3) * 8;
    }
    if let Some(words) = c_abi_enum_option_c_words(ty, defs)
        .or_else(|| c_abi_enum_result_c_words(ty, defs))
        .or_else(|| c_abi_struct_option_c_words(ty, defs))
        .or_else(|| c_abi_struct_result_c_words(ty, defs))
        .or_else(|| c_abi_tuple_option_c_words(ty, defs))
        .or_else(|| c_abi_tuple_result_c_words(ty, defs))
        .or_else(|| c_abi_vector_option_c_words(ty))
        .or_else(|| c_abi_vector_result_c_words(ty))
    {
        words * 8
    } else {
        c_abi_large_bytes(ty)
    }
}

/// Maximum flattened scalar leaf count in any variant of a validated scalar
/// user enum (D418, D436), or `None` when `ty` is not a scalar user enum.
pub(crate) fn c_abi_scalar_user_enum_max_fields(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    if !is_c_abi_scalar_user_enum_type(ty, defs) {
        return None;
    }
    let Ty::Enum(name) = ty else {
        return None;
    };
    defs.enum_def(name).map(|def| {
        def.variants
            .iter()
            .map(|variant| {
                variant
                    .fields
                    .iter()
                    .map(|field| c_abi_scalar_struct_field_leaf_count(field, defs).unwrap_or(0))
                    .sum()
            })
            .max()
            .unwrap_or(0)
    })
}

/// Embedded scalar word count of a validated scalar user enum when it is a
/// field of a scalar user struct, element of a scalar structural tuple, or
/// nested variant field of another scalar user enum (D447): one tag word plus
/// the widest variant's flattened payload words, matching the internal enum
/// layout width. Standalone C rows pad this to at least two words via
/// [`c_abi_scalar_user_enum_c_words`], and D444 affine-family aggregates embed
/// the padded C-row width instead.
pub(crate) fn c_abi_scalar_user_enum_leaf_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    c_abi_scalar_user_enum_max_fields(ty, defs).map(|max_fields| max_fields + 1)
}

/// C-ABI qword count of a scalar user enum with `max_fields` widest-variant
/// fields (D418): one tag word plus one word per field, with a minimum of two
/// words (preserving the D343 16-byte `%T.CEnum` row for zero/one-field
/// enums).
pub(crate) fn c_abi_scalar_user_enum_c_words(max_fields: usize) -> usize {
    (1 + max_fields).max(2)
}

/// Shared SysV placement of a scalar user enum with `max_fields` widest-
/// variant fields (D418): zero/one fields use two GP slots, two or more
/// fields cross by memory (`byval` parameter and hidden `sret` return).
pub(crate) fn c_abi_scalar_user_enum_passing(max_fields: usize) -> CAbiArgPassing {
    if max_fields > 1 {
        CAbiArgPassing::Memory((1 + max_fields) * 8)
    } else {
        CAbiArgPassing::Gp(2)
    }
}

/// True when a scalar user enum C row is wider than two qwords and therefore
/// memory-passed/returned (D418).
pub(crate) fn c_abi_scalar_user_enum_is_memory(max_fields: usize) -> bool {
    max_fields > 1
}

/// True when `ty` is an admissible affine user-enum variant field (D346,
/// D431, D437, D441, D442, D444): `Str`, an admissible scalar user-struct
/// field (nested scalar user struct, scalar structural tuple, or fixed-width
/// scalar vector), a nested affine user struct, a nested scalar- or
/// affine-payload user enum, or an affine structural tuple whose elements
/// satisfy the D439 profile.
fn is_c_abi_affine_user_enum_field_type(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    ty == &Ty::Str
        || is_c_abi_scalar_struct_field_type_inner(ty, defs, visited)
        || (matches!(ty, Ty::Struct(_)) && is_c_abi_affine_struct_type_inner(ty, defs, visited))
        || (matches!(ty, Ty::Enum(_))
            && (is_c_abi_affine_user_enum_type_inner(ty, defs, visited)
                || is_c_abi_scalar_user_enum_type(ty, defs)))
        || (is_c_abi_affine_tuple_type_inner(ty, defs, visited)
            && c_abi_tuple_c_words_inner(ty, defs, visited).is_some())
}

/// True when an admissible affine user-enum variant field carries a `Str`
/// leaf directly, through a nested affine user struct or affine-payload user
/// enum, or through an affine structural tuple (D441, D442).
fn c_abi_affine_user_enum_field_has_str(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    ty == &Ty::Str
        || (matches!(ty, Ty::Tuple(_))
            && is_c_abi_affine_tuple_type_inner(ty, defs, visited)
            && c_abi_tuple_c_words_inner(ty, defs, visited).is_some())
        || (matches!(ty, Ty::Struct(_)) && is_c_abi_affine_struct_type_inner(ty, defs, visited))
        || (matches!(ty, Ty::Enum(_)) && is_c_abi_affine_user_enum_type_inner(ty, defs, visited))
}

/// True when `ty` is a user enum whose variant fields are each `Str`, an
/// admissible scalar user-struct field (`Int`, `Bool`, nested scalar user
/// struct, scalar structural tuple, fixed-width scalar vector), a nested
/// affine user struct or affine-payload user enum (D442), or an affine
/// structural tuple (D441), with at least one `Str` leaf recursively
/// (D346/D347, D431, D437, D441). Such enums are affine and map to a
/// `{ i64 tag, ... }` C-ABI row of `1 + max flattened C words` words (one
/// word per scalar leaf, two per `Str`, the recursive row words per nested
/// affine struct, affine enum, or affine structural tuple field, at least
/// three words; the legacy three-word `%T.CEnumAffine` row covers rows that
/// fit it, wider rows use `%T.CEnumAffine_<Name>`). An active `Str` leaf
/// transfers or clones its buffer. Other payload shapes remain unsupported.
/// By-value recursive definitions fail classification without looping.
pub(crate) fn is_c_abi_affine_user_enum_type(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let mut visited = HashSet::new();
    is_c_abi_affine_user_enum_type_inner(ty, defs, &mut visited)
}

fn is_c_abi_affine_user_enum_type_inner(
    ty: &Ty,
    defs: TypeDefs<'_>,
    visited: &mut HashSet<String>,
) -> bool {
    let Ty::Enum(name) = ty else {
        return false;
    };
    let key = format!("E:{name}");
    if !visited.insert(key.clone()) {
        return false;
    }
    let Some(def) = defs.enum_def(name) else {
        visited.remove(&key);
        return false;
    };
    let result = !def.variants.is_empty()
        && def.variants.iter().all(|variant| {
            variant
                .fields
                .iter()
                .all(|field| is_c_abi_affine_user_enum_field_type(field, defs, visited))
        })
        && def.variants.iter().any(|variant| {
            variant
                .fields
                .iter()
                .any(|field| c_abi_affine_user_enum_field_has_str(field, defs, visited))
        });
    visited.remove(&key);
    result
}

/// C-ABI qword count of an affine user enum (D431, D437, D441, D442): one
/// tag word plus the widest variant's flattened C payload words (one word per
/// scalar leaf, two per `Str`, the recursive row words per nested affine
/// struct, affine enum, or affine structural tuple field), padded to at least
/// three words so every affine enum row stays a memory-passed/returned
/// aggregate.
pub(crate) fn c_abi_affine_user_enum_c_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    if !is_c_abi_affine_user_enum_type(ty, defs) {
        return None;
    }
    let Ty::Enum(name) = ty else {
        return None;
    };
    let def = defs.enum_def(name)?;
    let mut max_payload_words = 0usize;
    for variant in &def.variants {
        let mut words = 0usize;
        for field in &variant.fields {
            words += if *field == Ty::Str {
                2
            } else if matches!(field, Ty::Tuple(_)) {
                c_abi_tuple_c_words(field, defs)?
            } else if matches!(field, Ty::Struct(_)) && is_c_abi_affine_struct_type(field, defs) {
                c_abi_affine_struct_c_words(field, defs)?
            } else if matches!(field, Ty::Enum(_)) && is_c_abi_affine_user_enum_type(field, defs) {
                c_abi_affine_user_enum_c_words(field, defs)?
            } else if matches!(field, Ty::Enum(_)) && is_c_abi_scalar_user_enum_type(field, defs) {
                c_abi_scalar_user_enum_c_words(c_abi_scalar_user_enum_max_fields(field, defs)?)
            } else {
                c_abi_scalar_struct_field_leaf_count(field, defs)?
            };
        }
        max_payload_words = max_payload_words.max(words);
    }
    Some((1 + max_payload_words).max(3))
}

/// Shared SysV placement of an affine user enum (D346, D431): every affine
/// enum row is at least three words and crosses by memory (`byval`/`sret`).
pub(crate) fn c_abi_affine_user_enum_passing(ty: &Ty, defs: TypeDefs<'_>) -> CAbiArgPassing {
    CAbiArgPassing::Memory(c_abi_affine_user_enum_c_words(ty, defs).unwrap_or(3) * 8)
}

/// Types with a defined octo-to-C ABI mapping (D017, D021, D036, D095, D097,
/// D100, D101, D102, D103, D104). `None` is only valid as a return type.
pub(crate) fn is_c_abi_type(ty: &Ty) -> bool {
    !matches!(c_abi_class(ty), CAbiClass::None | CAbiClass::Unsupported)
}

c_abi_class_predicates! {
    is_c_abi_scalar_option_type => ScalarOption,
}

c_abi_class_predicates! {
    /// True for nested scalar options `Option[Option[Int]]`/
    /// `Option[Option[Bool]]`, `Option[Option[Option[Int]]]`/
    /// `Option[Option[Option[Bool]]]`, and
    /// `Option[Option[Option[Option[Int]]]]`/
    /// `Option[Option[Option[Option[Bool]]]]` (D327, D363, D364).
    is_c_abi_nested_scalar_option_type => NestedScalarOption,
}

c_abi_class_predicates! {
    is_c_abi_str_option_type => StrOption,
}

/// Depth of a nested affine option chain `Option^d(Str)` for
/// `2..=MAX_NESTED_OPTION_CHAIN_DEPTH` (D368–D371, D422), or `None` for any
/// other shape. Depth 1 is the affine `StrOption` class.
pub(crate) fn c_abi_nested_str_option_depth(ty: &Ty) -> Option<usize> {
    let mut depth = 0usize;
    let mut current = ty;
    while let Ty::Option(inner) = current {
        depth += 1;
        current = inner;
    }
    if (2..=MAX_NESTED_OPTION_CHAIN_DEPTH).contains(&depth) && *current == Ty::Str {
        Some(depth)
    } else {
        None
    }
}

c_abi_class_predicates! {
    /// True for nested affine `Option^d(Str)` (`d` in
    /// `2..=MAX_NESTED_OPTION_CHAIN_DEPTH`) C-ABI values
    /// (D368–D371), mapping to the dynamically named
    /// `%T.COption...Str = { i64, %T.COption...Str }` chain with
    /// `8*(depth+2)` bytes (32, 40, 48, ... at depths 2, 3, 4, ...).
    is_c_abi_nested_str_option_type => NestedStrOption,
}

/// Syntactic `Option^d(Str)` shape (depth `2..=MAX_NESTED_OPTION_CHAIN_DEPTH`)
/// used by classification
/// before the class is assigned.
fn is_nested_str_option_shape(ty: &Ty) -> bool {
    c_abi_nested_str_option_depth(ty).is_some()
}

c_abi_class_predicates! {
    is_c_abi_list_option_type => ListOption,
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
            | CAbiClass::VectorOption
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
            | CAbiClass::VectorOption
            | CAbiClass::EnumOption
            | CAbiClass::MixedResultOption
            | CAbiClass::StrResultOption
            | CAbiClass::OptionStrResultOption
    )
}

c_abi_class_predicates! {
    /// True for scalar `Result[ok, err]` values where both payloads are `Int` or
    /// `Bool` (D103).
    is_c_abi_scalar_result_type => ScalarResult,
}

c_abi_class_predicates! {
    /// True for affine `Result[Str, Str]` values with a C ABI mapping (D104).
    is_c_abi_str_result_type => StrResult,
}

c_abi_class_predicates! {
    /// True for a mixed scalar/`Str` `Result[T, E]` C-ABI value (D359), where
    /// exactly one payload is `Int` or `Bool` and the other is `Str`. The C row
    /// is 24-byte `%T.CResultMixed { i64 tag, i64 word0, i64 word1 }`: the
    /// scalar branch stores its normalized payload in `word0` and zeroes
    /// `word1`, while the `Str` branch stores a pointer and length.
    is_c_abi_mixed_str_result_type => MixedStrResult,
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
            | CAbiClass::VectorResult
            | CAbiClass::EnumResult
    )
}

/// Qword count of a C-ABI memory aggregate (D393, D431). Large option/result
/// shapes are 3 qwords except nested chains, the 4/5-qword result-option
/// families, and widened payload rows; standalone affine user enums use
/// `c_abi_affine_user_enum_c_words` (at least 3 qwords), and every other
/// memory aggregate is 24 bytes.
pub(crate) fn c_abi_large_fields(ty: &Ty) -> usize {
    match c_abi_class(ty) {
        CAbiClass::NestedScalarOption => c_abi_nested_scalar_option_depth(ty)
            .map(|depth| depth + 1)
            .unwrap_or(0),
        CAbiClass::NestedStrOption => c_abi_nested_str_option_depth(ty)
            .map(|depth| depth + 2)
            .unwrap_or(0),
        CAbiClass::MixedResultOption | CAbiClass::StrResultOption | CAbiClass::OptionStrResult => 4,
        CAbiClass::OptionStrResultOption => 5,
        CAbiClass::VectorOption => c_abi_vector_option_c_words(ty).unwrap_or(3),
        CAbiClass::VectorResult => c_abi_vector_result_c_words(ty).unwrap_or(3),
        _ => 3,
    }
}

/// Byte size of a C-ABI memory aggregate (D393).
pub(crate) fn c_abi_large_bytes(ty: &Ty) -> usize {
    c_abi_large_fields(ty) * 8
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
            | CAbiClass::VectorResult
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

/// Number of SysV x86-64 integer argument registers (D393).
pub(crate) const SYSV_GP_ARG_SLOTS: usize = 6;

/// Largest signed 32-bit displacement representable by assembly stack
/// operands (D393); signature layouts above this budget stay rejected.
pub(crate) const SYSV_MAX_STACK_BYTES: usize = i32::MAX as usize;

/// How one C-ABI argument is classified before SysV placement (D393):
/// integer eightbytes in GP registers or a by-value memory aggregate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CAbiArgPassing {
    /// One or two GP eightbytes (scalar, `Str`, list, scalar option/result,
    /// scalar enum/struct/tuple rows).
    Gp(usize),
    /// Aggregate wider than 16 bytes passed by value on the stack.
    Memory(usize),
}

/// SysV classification of a scalar vector C-ABI value (D415): one- or
/// two-lane rows use GP slots, wider rows cross by memory.
pub(crate) fn c_abi_scalar_vector_passing(ty: &Ty) -> CAbiArgPassing {
    let lanes = c_abi_scalar_vector_lanes(ty);
    if lanes <= 2 {
        CAbiArgPassing::Gp(lanes)
    } else {
        CAbiArgPassing::Memory(lanes * 8)
    }
}

/// True when a scalar vector C-ABI row is wider than two qwords and therefore
/// passed by memory / returned through a hidden `sret` pointer (D415).
pub(crate) fn c_abi_scalar_vector_is_memory(ty: &Ty) -> bool {
    c_abi_scalar_vector_lanes(ty) > 2
}

/// Final SysV placement of one C-ABI argument (D393). `Gp.first` is the
/// absolute argument-register index including any hidden `sret` pointer in
/// slot 0; `Stack.offset` is the byte offset from the start of the outgoing
/// stack argument area (or `[rbp + 16 + offset]` in a callee).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CAbiArgLocation {
    Gp { first: usize, slots: usize },
    Stack { offset: usize, bytes: usize },
}

/// Shared SysV x86-64 C-ABI call layout: GP-slot allocation, stack argument
/// ordering, and hidden `sret` reservation (D393). Memory aggregates and
/// spilled GP arguments share the stack area in argument order; two-slot
/// arguments fall back to memory as a whole when fewer than two GP slots
/// remain, matching the System V ABI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CAbiCallLayout {
    pub(crate) sret_gp: bool,
    pub(crate) args: Vec<CAbiArgLocation>,
    pub(crate) gp_slots_used: usize,
    pub(crate) stack_bytes: usize,
}

impl CAbiCallLayout {
    /// Outgoing caller stack area rounded up to 16-byte call alignment.
    pub(crate) fn stack_size_aligned(&self) -> usize {
        self.stack_bytes.div_ceil(16) * 16
    }

    /// True when every stack offset fits a signed 32-bit displacement.
    pub(crate) fn stack_representable(&self) -> bool {
        self.stack_bytes <= SYSV_MAX_STACK_BYTES
    }
}

/// Plan SysV x86-64 placement for `args` (D393). `sret_gp` reserves slot 0
/// (`rdi`) for a hidden return pointer.
pub(crate) fn sysv_call_layout(args: &[CAbiArgPassing], sret_gp: bool) -> CAbiCallLayout {
    let mut gp = usize::from(sret_gp);
    let mut stack = 0usize;
    let mut locations = Vec::with_capacity(args.len());
    for arg in args {
        match arg {
            CAbiArgPassing::Gp(slots) => {
                if gp + slots <= SYSV_GP_ARG_SLOTS {
                    locations.push(CAbiArgLocation::Gp {
                        first: gp,
                        slots: *slots,
                    });
                    gp += slots;
                } else {
                    let bytes = slots * 8;
                    locations.push(CAbiArgLocation::Stack {
                        offset: stack,
                        bytes,
                    });
                    stack += bytes;
                }
            }
            CAbiArgPassing::Memory(bytes) => {
                locations.push(CAbiArgLocation::Stack {
                    offset: stack,
                    bytes: *bytes,
                });
                stack += bytes;
            }
        }
    }
    CAbiCallLayout {
        sret_gp,
        args: locations,
        gp_slots_used: gp,
        stack_bytes: stack,
    }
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
        let defs = TypeDefs {
            structs: &[],
            enums: &[],
        };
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
        let mut nested_str_option63 = Ty::Str;
        for _ in 0..63 {
            nested_str_option63 = option(nested_str_option63);
        }
        assert_eq!(
            c_abi_class(&nested_str_option63),
            CAbiClass::NestedStrOption
        );
        assert!(is_c_abi_nested_str_option_type(&nested_str_option63));
        let mut nested_str_option64 = Ty::Str;
        for _ in 0..64 {
            nested_str_option64 = option(nested_str_option64);
        }
        assert_eq!(c_abi_class(&nested_str_option64), CAbiClass::Unsupported);
        assert!(!is_c_abi_nested_str_option_type(&nested_str_option64));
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
            c_abi_class(&list(nested_str_option64.clone())),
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
            c_abi_class(&option(list(nested_str_option64.clone()))),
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
        // D452: Str-bearing nested Result sides compose inside enum-shaped
        // Option rows once each inner Result keeps a dedicated Str class.
        let nested_mixed_res = option(result(result(Ty::Int, Ty::Str), result(Ty::Int, Ty::Str)));
        assert_eq!(c_abi_class(&nested_mixed_res), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&nested_mixed_res, defs), Some(5));
        let opt2_str_res = option(option(result(Ty::Str, Ty::Str)));
        assert_eq!(c_abi_class(&opt2_str_res), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt2_str_res, defs), Some(5));
        let opt2_mixed_res = option(option(result(Ty::Int, Ty::Str)));
        assert_eq!(c_abi_class(&opt2_mixed_res), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt2_mixed_res, defs), Some(5));
        let opt2_optstr_res = option(option(result(option(Ty::Str), Ty::Str)));
        assert_eq!(c_abi_class(&opt2_optstr_res), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt2_optstr_res, defs), Some(6));
        // D453: direct Str sides and depth-two-through-sixty-three affine
        // string option chain sides compose inside nested enum-shaped rows.
        let opt_res_opt2_str = option(result(option(option(Ty::Str)), Ty::Str));
        assert_eq!(c_abi_class(&opt_res_opt2_str), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt_res_opt2_str, defs), Some(6));
        let opt2_res_vec_str = option(option(result(Ty::Vector(Box::new(Ty::Int), 4), Ty::Str)));
        assert_eq!(c_abi_class(&opt2_res_vec_str), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt2_res_vec_str, defs), Some(7));
        // D456: bare List sides compose inside nested compositions.
        assert_eq!(
            c_abi_class(&option(result(Ty::Str, Ty::List(Box::new(Ty::Int))))),
            CAbiClass::EnumOption
        );
        assert_eq!(
            c_abi_class(&option(result(Ty::List(Box::new(Ty::Int)), Ty::Str))),
            CAbiClass::EnumOption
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
            Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int]),
            Ty::Tuple(vec![Ty::Bool, Ty::Int, Ty::Bool, Ty::Int]),
        ] {
            assert_eq!(c_abi_class(&ty), CAbiClass::ScalarTuple, "{ty:?}");
            assert!(is_c_abi_type(&ty), "{ty:?}");
            assert!(is_c_abi_scalar_tuple_type(&ty), "{ty:?}");
        }
        assert_eq!(c_abi_scalar_tuple_arity(&tuple_a, defs), 2);
        assert_eq!(c_abi_scalar_tuple_c_words(2), 2);
        assert_eq!(c_abi_scalar_tuple_c_words(4), 4);
        assert_eq!(c_abi_scalar_tuple_passing(2), CAbiArgPassing::Gp(2));
        assert_eq!(c_abi_scalar_tuple_passing(4), CAbiArgPassing::Memory(32));
        assert!(!c_abi_scalar_tuple_is_memory(2));
        assert!(c_abi_scalar_tuple_is_memory(3));
        let triple = Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int]);
        assert_eq!(c_abi_class(&triple), CAbiClass::ScalarTuple);
        assert!(is_c_abi_type(&triple));
        assert!(is_c_abi_scalar_tuple_type(&triple));
        assert_eq!(c_abi_class(&list(triple.clone())), CAbiClass::List);
        assert_eq!(c_abi_class(&list(list(triple.clone()))), CAbiClass::List);
        assert_eq!(
            c_abi_class(&option(list(triple.clone()))),
            CAbiClass::ListOption
        );
        // D420: wide scalar tuples are valid Option/Result payloads and
        // list-row leaves with widened C rows.
        assert_eq!(c_abi_class(&option(triple.clone())), CAbiClass::TupleOption);
        assert_eq!(
            c_abi_class(&result(triple.clone(), triple.clone())),
            CAbiClass::TupleResult
        );
        assert_eq!(c_abi_class(&list(option(triple.clone()))), CAbiClass::List);
        assert_eq!(
            c_abi_tuple_option_c_words(&option(triple.clone()), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_tuple_result_c_words(&result(triple.clone(), triple.clone()), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_tuple_option_c_words(&option(tuple_a.clone()), defs),
            Some(3)
        );
        assert_eq!(
            c_abi_large_bytes_with_defs(
                &option(triple.clone()),
                TypeDefs {
                    structs: &[],
                    enums: &[]
                }
            ),
            32
        );
        assert!(is_c_abi_scalar_tuple_payload_type(&tuple_a));
        assert!(is_c_abi_scalar_tuple_payload_type(&triple));
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Int));
        assert!(!is_c_abi_scalar_tuple_type(&list(Ty::Int)));
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Tuple(vec![Ty::Int])));
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Tuple(vec![
            Ty::Int,
            Ty::Str
        ])));
        // D423: nested scalar structural tuples flatten recursively.
        let nested = Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, Ty::Int])]);
        assert!(is_c_abi_scalar_tuple_type(&nested));
        assert!(is_c_abi_scalar_tuple_payload_type(&nested));
        assert_eq!(c_abi_class(&nested), CAbiClass::ScalarTuple);
        assert!(is_c_abi_type(&nested));
        assert_eq!(c_abi_scalar_tuple_arity(&nested, defs), 3);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&nested, defs),
            vec![false, true, false]
        );
        assert_eq!(
            c_abi_scalar_tuple_passing(c_abi_scalar_tuple_arity(&nested, defs)),
            CAbiArgPassing::Memory(24)
        );
        assert_eq!(c_abi_class(&list(nested.clone())), CAbiClass::List);
        assert_eq!(c_abi_class(&option(nested.clone())), CAbiClass::TupleOption);
        assert_eq!(
            c_abi_tuple_option_c_words(&option(nested.clone()), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_class(&result(nested.clone(), nested.clone())),
            CAbiClass::TupleResult
        );
        let deep = Ty::Tuple(vec![
            Ty::Tuple(vec![Ty::Bool, Ty::Int]),
            Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, Ty::Bool])]),
        ]);
        assert_eq!(c_abi_scalar_tuple_arity(&deep, defs), 5);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&deep, defs),
            vec![true, false, false, true, true]
        );
        assert_eq!(
            c_abi_tuple_option_c_words(&option(deep.clone()), defs),
            Some(6)
        );
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Tuple(vec![
            Ty::Int,
            Ty::Tuple(vec![Ty::Int, Ty::Str])
        ])));
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Tuple(vec![
            Ty::Int,
            Ty::Tuple(vec![Ty::Int])
        ])));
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
            type_param_bounds: Vec::new(),
            variants,
        }];
        let defs = TypeDefs {
            structs: &[],
            enums: &enums,
        };
        let shape = Ty::Enum("Shape".to_string());
        assert!(is_c_abi_scalar_user_enum_type(&shape, defs));
        assert!(is_c_abi_scalar_user_enum_payload_type(&shape, defs));
        assert_eq!(c_abi_scalar_user_enum_max_fields(&shape, defs), Some(1));
        assert_eq!(c_abi_scalar_user_enum_c_words(1), 2);
        assert_eq!(c_abi_scalar_user_enum_c_words(0), 2);
        assert_eq!(c_abi_scalar_user_enum_c_words(2), 3);
        assert_eq!(c_abi_scalar_user_enum_c_words(4), 5);
        assert_eq!(c_abi_scalar_user_enum_passing(1), CAbiArgPassing::Gp(2));
        assert_eq!(
            c_abi_scalar_user_enum_passing(2),
            CAbiArgPassing::Memory(24)
        );
        assert!(!c_abi_scalar_user_enum_is_memory(1));
        assert!(c_abi_scalar_user_enum_is_memory(2));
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
        // D424: plain Int/Bool sides mixed with enum-shaped sides classify as
        // EnumResult, while plain/plain Results stay ScalarResult.
        assert_eq!(
            c_abi_class(&result(shape.clone(), Ty::Int)),
            CAbiClass::EnumResult
        );
        assert!(is_c_abi_enum_result_type(&result(shape.clone(), Ty::Int)));
        assert_eq!(
            c_abi_class(&result(Ty::Int, shape.clone())),
            CAbiClass::EnumResult
        );
        assert_eq!(
            c_abi_class(&result(Ty::Int, Ty::Bool)),
            CAbiClass::ScalarResult
        );
        assert_eq!(c_abi_enum_payload_c_words(&Ty::Int, defs), Some(2));
        assert_eq!(c_abi_enum_payload_c_words(&Ty::Bool, defs), Some(2));
        assert_eq!(
            c_abi_enum_result_c_words(&result(Ty::Int, shape.clone()), defs),
            Some(3)
        );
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
            CAbiClass::EnumResult
        );
        // D425: nested scalar option chains and safe nested Result
        // compositions are enum-shaped payload sides and rows.
        let res_opt2 = result(option(option(Ty::Int)), Ty::Int);
        let opt_res2 = option(result(option(Ty::Int), Ty::Int));
        assert_eq!(c_abi_class(&res_opt2), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_result_c_words(&res_opt2, defs), Some(4));
        assert_eq!(c_abi_class(&opt_res2), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt_res2, defs), Some(4));
        let res_both_opt2 = result(option(option(Ty::Int)), option(option(Ty::Bool)));
        assert_eq!(c_abi_class(&res_both_opt2), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_result_c_words(&res_both_opt2, defs), Some(4));
        let opt_over_res2 = option(result(option(option(Ty::Int)), Ty::Int));
        assert_eq!(c_abi_class(&opt_over_res2), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt_over_res2, defs), Some(5));
        let nested_res = result(res_opt2.clone(), option(option(Ty::Int)));
        assert_eq!(c_abi_class(&nested_res), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_result_c_words(&nested_res, defs), Some(5));
        let opt_nested_res = option(option(result(Ty::Int, Ty::Bool)));
        assert_eq!(c_abi_class(&opt_nested_res), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&opt_nested_res, defs), Some(4));
        assert_eq!(
            c_abi_class(&result(option(option(Ty::Int)), Ty::Str)),
            CAbiClass::EnumResult
        );
        assert_eq!(
            c_abi_enum_result_c_words(&result(option(option(Ty::Int)), Ty::Str), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_class(&option(option(option(option(Ty::Int))))),
            CAbiClass::NestedScalarOption
        );
        // D432: user enums are admitted inside nested enum-shaped
        // Option/Result compositions; the resolver validates enum profiles.
        let nested_shape_opt = option(result(shape.clone(), Ty::Int));
        let nested_shape_res = result(option(shape.clone()), Ty::Int);
        assert_eq!(c_abi_class(&nested_shape_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&nested_shape_opt, defs), Some(4));
        assert_eq!(c_abi_class(&nested_shape_res), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_result_c_words(&nested_shape_res, defs), Some(4));
        // D453: direct Str sides compose with enum-shaped payload sides.
        assert_eq!(
            c_abi_class(&option(result(shape.clone(), Ty::Str))),
            CAbiClass::EnumOption
        );
        assert_eq!(
            c_abi_class(&result(option(shape.clone()), Ty::Str)),
            CAbiClass::EnumResult
        );
        // D455: Option[List[T]] composite sides compose with enum-shaped
        // payload sides, including nested Option chains and Result pairs.
        let opt_list_int = option(list(Ty::Int));
        assert_eq!(
            c_abi_class(&result(opt_list_int.clone(), Ty::Str)),
            CAbiClass::EnumResult
        );
        assert_eq!(c_abi_enum_payload_c_words(&opt_list_int, defs), Some(3));
        assert_eq!(
            c_abi_enum_result_c_words(&result(opt_list_int.clone(), Ty::Str), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_class(&option(result(
                option(option(Ty::Str)),
                opt_list_int.clone()
            ))),
            CAbiClass::EnumOption
        );
        assert_eq!(
            c_abi_enum_option_c_words(
                &option(result(option(option(Ty::Str)), opt_list_int.clone())),
                defs
            ),
            Some(6)
        );
        assert_eq!(
            c_abi_class(&option(option(list(Ty::Int)))),
            CAbiClass::EnumOption
        );
        assert_eq!(
            c_abi_enum_option_c_words(&option(option(list(Ty::Int))), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_class(&result(option(list(Ty::Str)), option(list(Ty::Str)))),
            CAbiClass::EnumResult
        );
        assert_eq!(
            c_abi_class(&result(option(shape.clone()), opt_list_int.clone())),
            CAbiClass::EnumResult
        );
        // D456: bare List[T] sides compose with enum-shaped payload sides
        // over C-ABI-safe list elements, including nested Option/Result and
        // list rows.
        let list_int = list(Ty::Int);
        let list_str = list(Ty::Str);
        assert_eq!(
            c_abi_class(&result(list_int.clone(), Ty::Str)),
            CAbiClass::EnumResult
        );
        assert_eq!(
            c_abi_enum_result_c_words(&result(list_int.clone(), Ty::Str), defs),
            Some(3)
        );
        assert_eq!(
            c_abi_class(&result(list_str.clone(), list_int.clone())),
            CAbiClass::EnumResult
        );
        assert_eq!(
            c_abi_class(&option(result(list_int.clone(), Ty::Str))),
            CAbiClass::EnumOption
        );
        assert_eq!(
            c_abi_enum_option_c_words(&option(result(list_int.clone(), Ty::Str)), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_class(&result(option(Ty::Str), list_int.clone())),
            CAbiClass::EnumResult
        );
        assert_eq!(
            c_abi_enum_result_c_words(&result(option(Ty::Str), list_int.clone()), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_class(&option(result(list_str.clone(), option(list_int.clone())))),
            CAbiClass::EnumOption
        );
        assert_eq!(
            c_abi_enum_option_c_words(&option(result(list_str, option(list_int))), defs),
            Some(5)
        );
        assert_eq!(
            c_abi_class(&list(result(list(Ty::Int), Ty::Str))),
            CAbiClass::List
        );
        assert_eq!(
            c_abi_class(&option(option(option(option(option(Ty::Int)))))),
            CAbiClass::NestedScalarOption
        );
        let mut depth63 = Ty::Int;
        for _ in 0..63 {
            depth63 = option(depth63);
        }
        assert_eq!(c_abi_class(&depth63), CAbiClass::NestedScalarOption);
        assert_eq!(c_abi_class(&list(depth63.clone())), CAbiClass::List);
        let mut depth64 = Ty::Int;
        for _ in 0..64 {
            depth64 = option(depth64);
        }
        assert_eq!(c_abi_class(&depth64), CAbiClass::Unsupported);
        assert_eq!(c_abi_class(&list(depth64.clone())), CAbiClass::Unsupported);
        assert_eq!(
            c_abi_class(&option(option(depth63.clone()))),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&result(depth63.clone(), Ty::Int)),
            CAbiClass::EnumResult
        );
        assert_eq!(
            c_abi_enum_result_c_words(&result(depth63.clone(), Ty::Int), defs),
            Some(65)
        );
        assert_eq!(
            c_abi_class(&result(depth64.clone(), Ty::Int)),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&list(result(depth64.clone(), Ty::Int))),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&result(list(depth64.clone()), Ty::Int)),
            CAbiClass::Unsupported
        );
        assert_eq!(
            c_abi_class(&option(result(list(depth64.clone()), Ty::Str))),
            CAbiClass::Unsupported
        );
        let mut deep_str_depth64 = Ty::Str;
        for _ in 0..64 {
            deep_str_depth64 = option(deep_str_depth64);
        }
        assert_eq!(c_abi_class(&deep_str_depth64), CAbiClass::Unsupported);
        assert_eq!(c_abi_class(&list(deep_str_depth64)), CAbiClass::Unsupported);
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
        let wide_variants = vec![
            VariantDef {
                name: "Empty".to_string(),
                fields: vec![],
                span: Span::new(0, 0),
            },
            VariantDef {
                name: "Pair".to_string(),
                fields: vec![Ty::Int, Ty::Bool],
                span: Span::new(0, 0),
            },
            VariantDef {
                name: "Triple".to_string(),
                fields: vec![Ty::Bool, Ty::Int, Ty::Int],
                span: Span::new(0, 0),
            },
        ];
        let wide_enums = [EnumDef {
            name: "Wide".to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            variants: wide_variants,
        }];
        let wide_defs = TypeDefs {
            structs: &[],
            enums: &wide_enums,
        };
        let wide = Ty::Enum("Wide".to_string());
        assert!(is_c_abi_scalar_user_enum_type(&wide, wide_defs));
        // D419: standalone and list-row Option/Result payloads accept
        // multi-field scalar user enums with widened C rows.
        assert!(is_c_abi_scalar_user_enum_payload_type(&wide, wide_defs));
        assert!(is_c_abi_scalar_user_enum_list_payload_type(
            &wide, wide_defs
        ));
        assert_eq!(c_abi_scalar_user_enum_max_fields(&wide, wide_defs), Some(3));
        assert_eq!(c_abi_scalar_user_enum_c_words(3), 4);
        assert!(is_c_abi_type(&list(wide.clone())));
        let wide_opt = option(wide.clone());
        let wide_res = result(wide.clone(), wide.clone());
        assert_eq!(c_abi_class(&wide_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_class(&wide_res), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_option_c_words(&wide_opt, wide_defs), Some(5));
        assert_eq!(c_abi_enum_result_c_words(&wide_res, wide_defs), Some(5));
        assert_eq!(c_abi_large_bytes_with_defs(&wide_opt, wide_defs), 40);
        assert_eq!(c_abi_large_bytes_with_defs(&wide_res, wide_defs), 40);
        for ty in [
            option(wide.clone()),
            result(wide.clone(), shape.clone()),
            result(wide.clone(), wide.clone()),
        ] {
            assert!(is_c_abi_type(&ty), "{ty:?}");
        }
        for ty in [
            list(option(wide.clone())),
            list(result(wide.clone(), wide.clone())),
            list(list(option(wide.clone()))),
        ] {
            assert_eq!(c_abi_class(&ty), CAbiClass::List, "{ty:?}");
            assert!(is_c_abi_type(&ty), "{ty:?}");
        }
        for variants in [
            vec![VariantDef {
                name: "Text".to_string(),
                fields: vec![Ty::Str],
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
                type_param_bounds: Vec::new(),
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
            assert!(!is_c_abi_scalar_user_enum_payload_type(
                &Ty::Enum("Bad".to_string()),
                defs
            ));
            assert_eq!(
                c_abi_scalar_user_enum_max_fields(&Ty::Enum("Bad".to_string()), defs),
                None
            );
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
                type_param_bounds: Vec::new(),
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
                type_param_bounds: Vec::new(),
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
        // D429: affine user enums are Option/Result payloads with three-word
        // enum C rows widened to `1 + 3` words.
        for ty in [&msg, &all_text] {
            assert!(is_c_abi_user_enum_payload_type(ty, defs));
            assert!(is_c_abi_user_enum_list_payload_type(ty, defs));
            assert!(!is_c_abi_scalar_user_enum_payload_type(ty, defs));
            assert_eq!(c_abi_enum_payload_c_words(ty, defs), Some(3));
        }
        let msg_opt = option(msg.clone());
        let int_msg_res = result(Ty::Int, msg.clone());
        let msg_int_res = result(msg.clone(), Ty::Int);
        let msg_msg_res = result(msg.clone(), all_text.clone());
        assert_eq!(c_abi_class(&msg_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&msg_opt, defs), Some(4));
        assert_eq!(c_abi_class(&int_msg_res), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_result_c_words(&int_msg_res, defs), Some(4));
        assert_eq!(c_abi_enum_result_c_words(&msg_int_res, defs), Some(4));
        assert_eq!(c_abi_enum_result_c_words(&msg_msg_res, defs), Some(4));
        assert_eq!(c_abi_large_bytes_with_defs(&msg_opt, defs), 32);
        assert_eq!(c_abi_large_bytes_with_defs(&msg_msg_res, defs), 32);
        for list_ty in [
            list(msg_opt.clone()),
            list(int_msg_res.clone()),
            list(msg_msg_res.clone()),
        ] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        assert!(is_c_abi_type(&msg_opt));
        let msg_opt_opt = option(msg_opt.clone());
        assert_eq!(c_abi_class(&msg_opt_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&msg_opt_opt, defs), Some(5));
        assert!(is_c_abi_type(&msg_opt_opt));
        let nested_aff_res = result(option(all_text.clone()), option(msg.clone()));
        assert_eq!(c_abi_class(&nested_aff_res), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_result_c_words(&nested_aff_res, defs), Some(5));
        assert!(is_c_abi_type(&nested_aff_res));
        let msg_plain_res = result(msg.clone(), Ty::Str);
        assert_eq!(c_abi_class(&msg_plain_res), CAbiClass::EnumResult);
        assert!(is_c_abi_type(&msg_plain_res));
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
                name: "Scalars".to_string(),
                fields: vec![Ty::Int, Ty::Bool],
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
                type_param_bounds: Vec::new(),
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

        // D431: multi-field affine variants flatten their C payload words in
        // field order (`Int`/`Bool` one word, `Str` two) and widen the C row
        // to `max(3, 1 + widest variant words)`.
        let multi_enums = [EnumDef {
            name: "Mix".to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            variants: vec![
                VariantDef {
                    name: "Empty".to_string(),
                    fields: vec![],
                    span: Span::new(0, 0),
                },
                VariantDef {
                    name: "Pair".to_string(),
                    fields: vec![Ty::Str, Ty::Int],
                    span: Span::new(0, 0),
                },
                VariantDef {
                    name: "Row".to_string(),
                    fields: vec![Ty::Bool, Ty::Str, Ty::Int, Ty::Str],
                    span: Span::new(0, 0),
                },
            ],
        }];
        let multi_defs = TypeDefs {
            structs: &[],
            enums: &multi_enums,
        };
        let mix = Ty::Enum("Mix".to_string());
        assert!(is_c_abi_affine_user_enum_type(&mix, multi_defs));
        // Row: Bool(1) + Str(2) + Int(1) + Str(2) = 6 payload words.
        assert_eq!(c_abi_affine_user_enum_c_words(&mix, multi_defs), Some(7));
        assert_eq!(
            c_abi_affine_user_enum_passing(&mix, multi_defs),
            CAbiArgPassing::Memory(56)
        );
        assert_eq!(c_abi_large_bytes_with_defs(&mix, multi_defs), 56);
        let mix_opt = option(mix.clone());
        assert_eq!(c_abi_class(&mix_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&mix_opt, multi_defs), Some(8));
        assert_eq!(c_abi_large_bytes_with_defs(&mix_opt, multi_defs), 64);
        let mix_int_res = result(mix.clone(), Ty::Int);
        assert_eq!(c_abi_enum_result_c_words(&mix_int_res, multi_defs), Some(8));
        assert_eq!(c_abi_large_bytes_with_defs(&mix_int_res, multi_defs), 64);
        let mix_list = list(mix);
        assert_eq!(c_abi_class(&mix_list), CAbiClass::List);
        assert!(is_c_abi_type(&mix_list));

        let pair_enums = [EnumDef {
            name: "PairMsg".to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            variants: vec![VariantDef {
                name: "Pair".to_string(),
                fields: vec![Ty::Str, Ty::Int],
                span: Span::new(0, 0),
            }],
        }];
        let pair_defs = TypeDefs {
            structs: &[],
            enums: &pair_enums,
        };
        let pair_msg = Ty::Enum("PairMsg".to_string());
        // Pair: Str(2) + Int(1) = 3 payload words → 4-word row.
        assert_eq!(
            c_abi_affine_user_enum_c_words(&pair_msg, pair_defs),
            Some(4)
        );
        assert_eq!(c_abi_large_bytes_with_defs(&pair_msg, pair_defs), 32);
        let pair_opt = option(pair_msg.clone());
        assert_eq!(c_abi_enum_option_c_words(&pair_opt, pair_defs), Some(5));
        assert_eq!(c_abi_large_bytes_with_defs(&pair_opt, pair_defs), 40);
    }

    #[test]
    fn classifies_scalar_vector_c_abi_shapes() {
        let int4 = Ty::Vector(Box::new(Ty::Int), 4);
        let bool2 = Ty::Vector(Box::new(Ty::Bool), 2);
        let int1 = Ty::Vector(Box::new(Ty::Int), 1);
        let int16 = Ty::Vector(Box::new(Ty::Int), 16);
        for ty in [&int1, &int4, &int16, &bool2] {
            assert_eq!(c_abi_class(ty), CAbiClass::ScalarVector, "{ty:?}");
            assert!(is_c_abi_scalar_vector_type(ty), "{ty:?}");
            assert!(is_c_abi_type(ty), "{ty:?}");
        }
        assert_eq!(c_abi_scalar_vector_lanes(&int4), 4);
        assert_eq!(c_abi_scalar_vector_lanes(&bool2), 2);
        assert!(c_abi_scalar_vector_bool(&bool2));
        assert!(!c_abi_scalar_vector_bool(&int4));
        assert_eq!(c_abi_scalar_vector_passing(&int1), CAbiArgPassing::Gp(1));
        assert_eq!(c_abi_scalar_vector_passing(&bool2), CAbiArgPassing::Gp(2));
        assert_eq!(
            c_abi_scalar_vector_passing(&int4),
            CAbiArgPassing::Memory(32)
        );
        assert!(!c_abi_scalar_vector_is_memory(&bool2));
        assert!(c_abi_scalar_vector_is_memory(&int4));
        assert_eq!(c_abi_class(&list(int4.clone())), CAbiClass::List);
        assert!(is_c_abi_list_element_type(&int4));
        assert_eq!(c_abi_class(&list(list(bool2.clone()))), CAbiClass::List);
        for unsupported in [
            Ty::Vector(Box::new(Ty::Int), 0),
            Ty::Vector(Box::new(Ty::Int), 17),
            Ty::Vector(Box::new(Ty::Str), 2),
            Ty::Vector(Box::new(Ty::Int), 32),
        ] {
            assert_eq!(
                c_abi_class(&unsupported),
                CAbiClass::Unsupported,
                "{unsupported:?}"
            );
            assert!(!is_c_abi_scalar_vector_type(&unsupported));
        }
    }

    #[test]
    fn rejects_unsupported_c_abi_shapes() {
        assert_eq!(c_abi_class(&Ty::None), CAbiClass::None);
        assert!(!is_c_abi_type(&Ty::None));
        let mut deep_str_option = Ty::Str;
        for _ in 0..64 {
            deep_str_option = option(deep_str_option);
        }
        let unsupported = [
            list(Ty::None),
            list(deep_str_option.clone()),
            option(list(list(deep_str_option.clone()))),
            option(Ty::None),
            deep_str_option.clone(),
            result(Ty::Str, list(deep_str_option.clone())),
            result(list(deep_str_option.clone()), Ty::Int),
            Ty::Struct("User".to_string()),
            Ty::Enum("Choice".to_string()),
            list(Ty::Tuple(vec![Ty::Int, Ty::None])),
            list(Ty::Option(Box::new(Ty::Tuple(vec![Ty::Int, Ty::None])))),
            list(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::None])),
                Box::new(Ty::Int),
            )),
            list(list(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::None,
            ]))))),
            option(list(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::None,
            ]))))),
            Ty::Option(Box::new(Ty::Tuple(vec![Ty::Int, Ty::None]))),
            Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::None])),
                Box::new(Ty::Int),
            ),
            Ty::Tuple(vec![Ty::Int, Ty::None]),
            Ty::Tuple(vec![Ty::Int]),
            Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, list(Ty::Str)])]),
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
                type_param_bounds: Vec::new(),
                fields: vec![field("x", Ty::Int), field("y", Ty::Bool)],
            },
            StructDef {
                name: "Flag".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("on", Ty::Bool)],
            },
            StructDef {
                name: "Empty".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: Vec::new(),
            },
            StructDef {
                name: "Triple".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("a", Ty::Int),
                    field("b", Ty::Int),
                    field("c", Ty::Bool),
                ],
            },
            StructDef {
                name: "Pair".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("p", Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                    field("v", Ty::Vector(Box::new(Ty::Int), 3)),
                ],
            },
            StructDef {
                name: "Nested".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("a", Ty::Struct("Point".to_string())),
                    field("f", Ty::Struct("Flag".to_string())),
                ],
            },
            StructDef {
                name: "AffNested".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("inner", Ty::Struct("Label".to_string()))],
            },
            StructDef {
                name: "OptField".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("x", Ty::Option(Box::new(Ty::Int)))],
            },
            StructDef {
                name: "EmptyNested".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("inner", Ty::Struct("Empty".to_string()))],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        for name in ["Point", "Flag", "Triple"] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_scalar_struct_type(&ty, defs), "{name}");
        }
        for name in ["Empty", "Label", "Missing"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_scalar_struct_type(&ty, defs), "{name}");
        }
        for name in ["Point", "Flag", "Triple"] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_scalar_struct_payload_type(&ty, defs), "{name}");
        }
        for name in ["Empty", "Label", "Missing"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_scalar_struct_payload_type(&ty, defs), "{name}");
        }
        // D420: wide scalar structs widen their Option/Result rows.
        let triple = Ty::Struct("Triple".to_string());
        let triple_opt = option(triple.clone());
        let triple_res = result(triple.clone(), Ty::Struct("Flag".to_string()));
        assert_eq!(c_abi_class(&triple_opt), CAbiClass::StructOption);
        assert_eq!(c_abi_class(&triple_res), CAbiClass::StructResult);
        assert_eq!(c_abi_struct_option_c_words(&triple_opt, defs), Some(4));
        assert_eq!(c_abi_struct_result_c_words(&triple_res, defs), Some(4));
        assert_eq!(
            c_abi_struct_option_c_words(&option(Ty::Struct("Point".to_string())), defs),
            Some(3)
        );
        assert_eq!(c_abi_large_bytes_with_defs(&triple_opt, defs), 32);
        assert_eq!(c_abi_large_bytes_with_defs(&triple_res, defs), 32);
        for list_ty in [list(triple_opt.clone()), list(triple_res.clone())] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        assert_eq!(c_abi_scalar_struct_c_words(1), 2);
        assert_eq!(c_abi_scalar_struct_c_words(2), 2);
        assert_eq!(c_abi_scalar_struct_c_words(3), 3);
        assert_eq!(c_abi_scalar_struct_passing(1), CAbiArgPassing::Gp(2));
        assert_eq!(c_abi_scalar_struct_passing(2), CAbiArgPassing::Gp(2));
        assert_eq!(c_abi_scalar_struct_passing(3), CAbiArgPassing::Memory(24));
        assert!(!c_abi_scalar_struct_is_memory(2));
        assert!(c_abi_scalar_struct_is_memory(3));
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
        assert!(!is_c_abi_struct_result_type(&result(Ty::Str, flag.clone())));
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
        // D435: nested scalar struct, tuple, and vector fields flatten to
        // scalar leaves and keep the scalar struct row/passing profile.
        for name in ["Pair", "Nested"] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_scalar_struct_type(&ty, defs), "{name}");
            assert!(is_c_abi_scalar_struct_payload_type(&ty, defs), "{name}");
        }
        for name in ["AffNested", "OptField", "EmptyNested"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_scalar_struct_type(&ty, defs), "{name}");
            assert!(!is_c_abi_scalar_struct_payload_type(&ty, defs), "{name}");
        }
        let nested = Ty::Struct("Nested".to_string());
        let pair = Ty::Struct("Pair".to_string());
        assert_eq!(
            c_abi_scalar_struct_field_leaf_count(&Ty::Struct("Point".to_string()), defs),
            Some(2)
        );
        assert_eq!(
            c_abi_scalar_struct_field_leaf_count(&Ty::Tuple(vec![Ty::Int, Ty::Bool]), defs),
            Some(2)
        );
        assert_eq!(
            c_abi_scalar_struct_field_leaf_count(&Ty::Vector(Box::new(Ty::Int), 3), defs),
            Some(3)
        );
        assert_eq!(
            c_abi_scalar_struct_field_leaf_count(&Ty::Struct("Label".to_string()), defs),
            None
        );
        assert_eq!(c_abi_scalar_struct_leaf_count(&nested, defs), Some(3));
        assert_eq!(c_abi_scalar_struct_leaf_count(&pair, defs), Some(5));
        assert_eq!(c_abi_scalar_struct_row_c_words(&nested, defs), Some(3));
        assert_eq!(c_abi_scalar_struct_row_c_words(&pair, defs), Some(5));
        assert_eq!(
            c_abi_scalar_struct_type_passing(&nested, defs),
            CAbiArgPassing::Memory(24)
        );
        assert_eq!(
            c_abi_scalar_struct_type_passing(&pair, defs),
            CAbiArgPassing::Memory(40)
        );
        assert!(c_abi_scalar_struct_type_is_memory(&nested, defs));
        assert!(c_abi_scalar_struct_type_is_memory(&pair, defs));
        assert!(!c_abi_scalar_struct_type_is_memory(&point, defs));
        let nested_opt = option(nested.clone());
        let nested_res = result(nested.clone(), point.clone());
        assert_eq!(c_abi_class(&nested_opt), CAbiClass::StructOption);
        assert_eq!(c_abi_class(&nested_res), CAbiClass::StructResult);
        assert_eq!(c_abi_struct_option_c_words(&nested_opt, defs), Some(4));
        assert_eq!(c_abi_struct_result_c_words(&nested_res, defs), Some(4));
        for list_ty in [list(nested.clone()), list(nested_opt), list(nested_res)] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
    }

    #[test]
    fn classifies_nested_scalar_user_enum_fields() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let variant = |name: &str, fields: Vec<Ty>| VariantDef {
            name: name.to_string(),
            fields,
            span: Span::new(0, 0),
        };
        let structs = vec![
            StructDef {
                name: "Inner".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "One".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("v", Ty::Int)],
            },
            StructDef {
                name: "Pair".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("x", Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                    field("y", Ty::Vector(Box::new(Ty::Int), 3)),
                ],
            },
            StructDef {
                name: "S".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("p", Ty::Struct("Pair".to_string())),
                    field("f", Ty::Bool),
                ],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
        ];
        let enums = vec![
            EnumDef {
                name: "Nested".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Empty", vec![]),
                    variant("Flat", vec![Ty::Int, Ty::Bool]),
                    variant("Inner", vec![Ty::Struct("Inner".to_string()), Ty::Int]),
                    variant("Tup", vec![Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int])]),
                    variant("Vec", vec![Ty::Vector(Box::new(Ty::Bool), 2)]),
                    variant("Big", vec![Ty::Struct("S".to_string()), Ty::Bool]),
                ],
            },
            EnumDef {
                name: "Single".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("Only", vec![Ty::Struct("One".to_string())])],
            },
            EnumDef {
                name: "BadLabel".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("S", vec![Ty::Struct("Label".to_string())])],
            },
            EnumDef {
                name: "BadOpt".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("O", vec![option(Ty::Int)])],
            },
            EnumDef {
                name: "BadList".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("L", vec![list(Ty::Int)])],
            },
            EnumDef {
                name: "BadAffTuple".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("T", vec![Ty::Tuple(vec![Ty::Int, Ty::Str])])],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let nested = Ty::Enum("Nested".to_string());
        assert!(is_c_abi_scalar_user_enum_type(&nested, defs));
        assert!(is_c_abi_scalar_user_enum_payload_type(&nested, defs));
        // S = Pair(2 + 3) + Bool = 6 leaves; Big(S, Bool) = 7 leaves.
        assert_eq!(c_abi_scalar_user_enum_max_fields(&nested, defs), Some(7));
        assert_eq!(c_abi_scalar_user_enum_c_words(7), 8);
        assert_eq!(
            c_abi_scalar_user_enum_passing(7),
            CAbiArgPassing::Memory(64)
        );
        assert!(c_abi_scalar_user_enum_is_memory(7));
        let single = Ty::Enum("Single".to_string());
        assert!(is_c_abi_scalar_user_enum_type(&single, defs));
        assert_eq!(c_abi_scalar_user_enum_max_fields(&single, defs), Some(1));
        assert_eq!(c_abi_scalar_user_enum_passing(1), CAbiArgPassing::Gp(2));
        assert!(!c_abi_scalar_user_enum_is_memory(1));
        for name in ["BadLabel", "BadOpt", "BadList", "BadAffTuple", "Missing"] {
            let ty = Ty::Enum(name.to_string());
            assert!(!is_c_abi_scalar_user_enum_type(&ty, defs), "{name}");
        }
        let nested_opt = option(nested.clone());
        let nested_res = result(nested.clone(), single.clone());
        assert_eq!(c_abi_class(&nested_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_class(&nested_res), CAbiClass::EnumResult);
        assert_eq!(c_abi_enum_option_c_words(&nested_opt, defs), Some(9));
        assert_eq!(c_abi_enum_result_c_words(&nested_res, defs), Some(9));
        assert_eq!(c_abi_large_bytes_with_defs(&nested_opt, defs), 72);
        for list_ty in [list(nested.clone()), list(nested_opt), list(nested_res)] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
    }

    #[test]
    fn classifies_nested_scalar_affine_user_enum_fields() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let variant = |name: &str, fields: Vec<Ty>| VariantDef {
            name: name.to_string(),
            fields,
            span: Span::new(0, 0),
        };
        let structs = vec![
            StructDef {
                name: "Inner".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "S".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("p", Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                    field("y", Ty::Vector(Box::new(Ty::Int), 3)),
                ],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
            StructDef {
                name: "BadAff".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("items", Ty::List(Box::new(Ty::Int))),
                ],
            },
        ];
        let enums = vec![
            EnumDef {
                name: "AE".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Empty", vec![]),
                    variant("Text", vec![Ty::Str]),
                    variant("Flat", vec![Ty::Int, Ty::Bool, Ty::Str]),
                    variant("Nested", vec![Ty::Struct("Inner".to_string()), Ty::Str]),
                    variant(
                        "Tup",
                        vec![Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int]), Ty::Str],
                    ),
                    variant("Vec", vec![Ty::Vector(Box::new(Ty::Bool), 2), Ty::Str]),
                    variant("Big", vec![Ty::Struct("S".to_string()), Ty::Str, Ty::Bool]),
                ],
            },
            EnumDef {
                name: "BadAffLabel".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant(
                    "S",
                    vec![Ty::Str, Ty::Struct("BadAff".to_string())],
                )],
            },
            EnumDef {
                name: "BadAffTuple".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant(
                    "T",
                    vec![
                        Ty::Str,
                        Ty::Tuple(vec![Ty::Struct("BadAff".to_string()), Ty::Str]),
                    ],
                )],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let ae = Ty::Enum("AE".to_string());
        assert!(is_c_abi_affine_user_enum_type(&ae, defs));
        assert!(!is_c_abi_scalar_user_enum_type(&ae, defs));
        // Big = S(2 + 3) + Str(2) + Bool(1) = 8 payload words -> 9-word row.
        assert_eq!(c_abi_affine_user_enum_c_words(&ae, defs), Some(9));
        assert_eq!(
            c_abi_affine_user_enum_passing(&ae, defs),
            CAbiArgPassing::Memory(72)
        );
        assert_eq!(c_abi_large_bytes_with_defs(&ae, defs), 72);
        let ae_opt = option(ae.clone());
        assert_eq!(c_abi_class(&ae_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&ae_opt, defs), Some(10));
        assert_eq!(c_abi_large_bytes_with_defs(&ae_opt, defs), 80);
        for name in ["BadAffLabel", "BadAffTuple"] {
            let ty = Ty::Enum(name.to_string());
            assert!(!is_c_abi_affine_user_enum_type(&ty, defs), "{name}");
            assert!(!is_c_abi_scalar_user_enum_type(&ty, defs), "{name}");
        }
    }

    #[test]
    fn classifies_nested_affine_tuple_affine_user_enum_fields() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let variant = |name: &str, fields: Vec<Ty>| VariantDef {
            name: name.to_string(),
            fields,
            span: Span::new(0, 0),
        };
        let inner = || Ty::Struct("Inner".to_string());
        let tup = || Ty::Tuple(vec![Ty::Int, Ty::Str]);
        let deep_tup = || Ty::Tuple(vec![Ty::Bool, Ty::Tuple(vec![inner(), Ty::Str])]);
        let mix_tup = || {
            Ty::Tuple(vec![
                Ty::Tuple(vec![Ty::Int, Ty::Bool]),
                Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Bool), 2), Ty::Str]),
            ])
        };
        let structs = vec![
            StructDef {
                name: "Inner".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
            StructDef {
                name: "BadAff".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("items", Ty::List(Box::new(Ty::Int))),
                ],
            },
        ];
        let enums = vec![
            EnumDef {
                name: "Ev".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Empty", vec![]),
                    variant("Text", vec![Ty::Str]),
                    variant("Flat", vec![Ty::Int, Ty::Bool, Ty::Str]),
                    variant("Tup", vec![Ty::Str, tup()]),
                    variant("Deep", vec![deep_tup(), Ty::Str]),
                    variant("Mix", vec![Ty::Str, mix_tup()]),
                ],
            },
            EnumDef {
                name: "TupOnly".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("T", vec![Ty::Str, tup()])],
            },
            EnumDef {
                name: "BadAffLabel".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant(
                    "S",
                    vec![Ty::Str, Ty::Struct("BadAff".to_string())],
                )],
            },
            EnumDef {
                name: "BadAffTuple".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant(
                    "T",
                    vec![
                        Ty::Str,
                        Ty::Tuple(vec![Ty::Struct("BadAff".to_string()), Ty::Str]),
                    ],
                )],
            },
            EnumDef {
                name: "BadOption".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("T", vec![Ty::Str, Ty::Option(Box::new(Ty::Int))])],
            },
            EnumDef {
                name: "BadList".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant(
                    "T",
                    vec![
                        Ty::Str,
                        Ty::Tuple(vec![Ty::List(Box::new(Ty::Int)), Ty::Str]),
                    ],
                )],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let ev = Ty::Enum("Ev".to_string());
        assert!(is_c_abi_affine_user_enum_type(&ev, defs));
        assert!(!is_c_abi_scalar_user_enum_type(&ev, defs));
        // Mix = Str(2) + ((Int1 + Bool1) + (Vector2 + Str2)) = 8 payload
        // words -> 9-word row.
        assert_eq!(c_abi_affine_user_enum_c_words(&ev, defs), Some(9));
        assert_eq!(
            c_abi_affine_user_enum_passing(&ev, defs),
            CAbiArgPassing::Memory(72)
        );
        assert_eq!(c_abi_large_bytes_with_defs(&ev, defs), 72);
        let ev_opt = option(ev.clone());
        assert_eq!(c_abi_class(&ev_opt), CAbiClass::EnumOption);
        assert_eq!(c_abi_enum_option_c_words(&ev_opt, defs), Some(10));
        assert_eq!(c_abi_large_bytes_with_defs(&ev_opt, defs), 80);
        let tup_only = Ty::Enum("TupOnly".to_string());
        assert!(is_c_abi_affine_user_enum_type(&tup_only, defs));
        // TupOnly = Str(2) + (Int1 + Str2) = 5 payload words -> 6-word row.
        assert_eq!(c_abi_affine_user_enum_c_words(&tup_only, defs), Some(6));
        assert_eq!(
            c_abi_affine_user_enum_passing(&tup_only, defs),
            CAbiArgPassing::Memory(48)
        );
        for name in ["BadAffLabel", "BadAffTuple", "BadOption", "BadList"] {
            let ty = Ty::Enum(name.to_string());
            assert!(!is_c_abi_affine_user_enum_type(&ty, defs), "{name}");
            assert!(!is_c_abi_scalar_user_enum_type(&ty, defs), "{name}");
        }
    }

    #[test]
    fn classifies_nested_scalar_affine_struct_fields() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let structs = vec![
            StructDef {
                name: "Inner".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "AffNest".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("inr", Ty::Struct("Inner".to_string())),
                    field("tag", Ty::Str),
                ],
            },
            StructDef {
                name: "AffTup".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("pr", Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int])),
                    field("tag", Ty::Str),
                ],
            },
            StructDef {
                name: "AffVec".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("v", Ty::Vector(Box::new(Ty::Bool), 2)),
                    field("tag", Ty::Str),
                ],
            },
            StructDef {
                name: "AffBig".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("x", Ty::Int),
                    field("inr", Ty::Struct("Inner".to_string())),
                    field("pr", Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int])),
                    field("v", Ty::Vector(Box::new(Ty::Bool), 2)),
                    field("tag", Ty::Str),
                    field("flag", Ty::Bool),
                ],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
            StructDef {
                name: "BadAff".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("items", Ty::List(Box::new(Ty::Int))),
                ],
            },
            StructDef {
                name: "BadAffNested".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("inner", Ty::Struct("BadAff".to_string())),
                    field("tag", Ty::Str),
                ],
            },
            StructDef {
                name: "BadAffTuple".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field(
                        "pr",
                        Ty::Tuple(vec![Ty::Struct("BadAff".to_string()), Ty::Str]),
                    ),
                    field("tag", Ty::Str),
                ],
            },
            StructDef {
                name: "BadList".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("items", Ty::List(Box::new(Ty::Int))),
                    field("tag", Ty::Str),
                ],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        for (name, words, bytes) in [
            ("AffNest", 4usize, 32usize),
            ("AffTup", 5, 40),
            ("AffVec", 4, 32),
            ("AffBig", 11, 88),
        ] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_affine_struct_type(&ty, defs), "{name}");
            assert!(!is_c_abi_scalar_struct_type(&ty, defs), "{name}");
            assert_eq!(
                c_abi_affine_struct_c_words(&ty, defs),
                Some(words),
                "{name}"
            );
            assert_eq!(
                c_abi_affine_struct_passing(&ty, defs),
                CAbiArgPassing::Memory(bytes),
                "{name}"
            );
            assert_eq!(c_abi_large_bytes_with_defs(&ty, defs), bytes, "{name}");
            assert!(is_c_abi_struct_payload_type(&ty, defs), "{name}");
        }
        let big = Ty::Struct("AffBig".to_string());
        let big_opt = option(big.clone());
        assert_eq!(c_abi_class(&big_opt), CAbiClass::StructOption);
        assert_eq!(c_abi_struct_option_c_words(&big_opt, defs), Some(12));
        assert_eq!(c_abi_large_bytes_with_defs(&big_opt, defs), 96);
        let aff_nest = Ty::Struct("AffNest".to_string());
        let big_res = result(big.clone(), aff_nest.clone());
        assert_eq!(c_abi_class(&big_res), CAbiClass::StructResult);
        assert_eq!(c_abi_struct_result_c_words(&big_res, defs), Some(12));
        assert_eq!(c_abi_large_bytes_with_defs(&big_res, defs), 96);
        for name in ["BadAffNested", "BadAffTuple", "BadList"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_affine_struct_type(&ty, defs), "{name}");
            assert_eq!(c_abi_affine_struct_c_words(&ty, defs), None, "{name}");
            assert!(!is_c_abi_struct_payload_type(&ty, defs), "{name}");
        }
    }

    #[test]
    fn classifies_nested_scalar_affine_tuple_fields() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let structs = vec![
            StructDef {
                name: "Inner".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        let inner = || Ty::Struct("Inner".to_string());
        let nest = Ty::Tuple(vec![inner(), Ty::Str]);
        let stup = Ty::Tuple(vec![Ty::Tuple(vec![Ty::Int, Ty::Bool]), Ty::Str]);
        let vec = Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Bool), 2), Ty::Str]);
        let nested_aff = Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![inner(), Ty::Str])]);
        let big = Ty::Tuple(vec![
            Ty::Int,
            inner(),
            Ty::Tuple(vec![Ty::Int, Ty::Bool]),
            Ty::Vector(Box::new(Ty::Bool), 2),
            Ty::Str,
            Ty::Bool,
        ]);
        for (ty, words) in [
            (&nest, 4usize),
            (&stup, 4),
            (&vec, 4),
            (&nested_aff, 5),
            (&big, 10),
        ] {
            assert!(is_c_abi_affine_tuple_type(ty, defs), "{ty:?}");
            assert!(is_c_abi_tuple_type(ty), "{ty:?}");
            assert!(is_c_abi_tuple_payload_type(ty), "{ty:?}");
            assert!(!is_c_abi_scalar_tuple_type(ty), "{ty:?}");
            assert_eq!(c_abi_tuple_c_words(ty, defs), Some(words), "{ty:?}");
            assert_eq!(
                c_abi_class_with_defs(ty, defs),
                CAbiClass::AffineTuple,
                "{ty:?}"
            );
            assert!(is_c_abi_type(ty), "{ty:?}");
            assert_eq!(
                c_abi_affine_tuple_passing(ty, defs),
                CAbiArgPassing::Memory(words * 8),
                "{ty:?}"
            );
            assert_eq!(c_abi_large_bytes_with_defs(ty, defs), words * 8, "{ty:?}");
        }
        let big_opt = option(big.clone());
        assert_eq!(c_abi_class(&big_opt), CAbiClass::TupleOption);
        assert_eq!(c_abi_tuple_option_c_words(&big_opt, defs), Some(11));
        assert_eq!(c_abi_large_bytes_with_defs(&big_opt, defs), 88);
        let res = result(big.clone(), nest.clone());
        assert_eq!(c_abi_class(&res), CAbiClass::TupleResult);
        assert_eq!(c_abi_tuple_result_c_words(&res, defs), Some(11));
        assert_eq!(c_abi_large_bytes_with_defs(&res, defs), 88);
        for list_ty in [
            list(big.clone()),
            list(option(big.clone())),
            list(list(option(big.clone()))),
        ] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List);
            assert!(is_c_abi_type(&list_ty));
        }
        for bad in [
            Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Str), 2), Ty::Str]),
            Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Int), 17), Ty::Str]),
            Ty::Tuple(vec![list(Ty::Int), Ty::Str]),
            Ty::Tuple(vec![option(Ty::Int), Ty::Str]),
            Ty::Tuple(vec![result(Ty::Int, Ty::Bool), Ty::Str]),
        ] {
            assert!(!is_c_abi_affine_tuple_type(&bad, defs), "{bad:?}");
            assert_eq!(c_abi_tuple_c_words(&bad, defs), None, "{bad:?}");
            assert!(!is_c_abi_type(&bad), "{bad:?}");
        }
        // Scalar-struct-only tuples carry no real `Str` leaf, so they are
        // scalar tuples (D446); nested inside an affine tuple they contribute
        // their scalar leaf words (D443, D446).
        let scalar_struct_tuple = Ty::Tuple(vec![inner(), Ty::Int]);
        assert!(!is_c_abi_affine_tuple_type(&scalar_struct_tuple, defs));
        assert!(is_c_abi_scalar_tuple_type_with_defs(
            &scalar_struct_tuple,
            defs
        ));
        assert_eq!(c_abi_tuple_c_words(&scalar_struct_tuple, defs), Some(3));
        let nested_scalar = Ty::Tuple(vec![Ty::Str, scalar_struct_tuple]);
        assert!(is_c_abi_affine_tuple_type(&nested_scalar, defs));
        assert_eq!(c_abi_tuple_c_words(&nested_scalar, defs), Some(5));
        // D443: affine user struct elements are valid and contribute their
        // full recursive row words (Label = max(3, 2) = 3, Str = 2 -> 5).
        let label = Ty::Struct("Label".to_string());
        let aff_label = Ty::Tuple(vec![label.clone(), Ty::Str]);
        assert!(is_c_abi_affine_tuple_type(&aff_label, defs));
        assert_eq!(c_abi_tuple_c_words(&aff_label, defs), Some(5));
        assert_eq!(
            c_abi_affine_tuple_passing(&aff_label, defs),
            CAbiArgPassing::Memory(40)
        );
        // A `Str` leaf nested only inside the affine struct still makes the
        // tuple affine (Label = 3, Int = 1 -> 4).
        let label_int = Ty::Tuple(vec![label, Ty::Int]);
        assert!(is_c_abi_affine_tuple_type(&label_int, defs));
        assert_eq!(c_abi_tuple_c_words(&label_int, defs), Some(4));
    }

    #[test]
    fn classifies_affine_tuples() {
        let defs = TypeDefs {
            structs: &[],
            enums: &[],
        };
        let int_str = Ty::Tuple(vec![Ty::Int, Ty::Str]);
        let str_int = Ty::Tuple(vec![Ty::Str, Ty::Int]);
        let str_str = Ty::Tuple(vec![Ty::Str, Ty::Str]);
        let nested = Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, Ty::Str])]);
        let wide_err = Ty::Tuple(vec![Ty::Str, Ty::Bool, Ty::Int]);
        let scalar = Ty::Tuple(vec![Ty::Int, Ty::Bool]);
        for (ty, words) in [(&int_str, 3), (&str_int, 3), (&str_str, 4), (&nested, 4)] {
            assert!(is_c_abi_affine_tuple_type(ty, defs), "{ty:?}");
            assert!(is_c_abi_tuple_type(ty), "{ty:?}");
            assert!(is_c_abi_tuple_payload_type(ty), "{ty:?}");
            assert!(!is_c_abi_scalar_tuple_type(ty), "{ty:?}");
            assert_eq!(c_abi_tuple_c_words(ty, defs), Some(words), "{ty:?}");
            assert_eq!(
                c_abi_class_with_defs(ty, defs),
                CAbiClass::AffineTuple,
                "{ty:?}"
            );
            assert!(is_c_abi_type(ty), "{ty:?}");
            assert_eq!(
                c_abi_affine_tuple_passing(ty, defs),
                CAbiArgPassing::Memory(words * 8),
                "{ty:?}"
            );
        }
        let _ = &wide_err;
        assert!(is_c_abi_scalar_tuple_type(&scalar));
        assert!(!is_c_abi_affine_tuple_type(&scalar, defs));
        assert_eq!(c_abi_tuple_c_words(&scalar, defs), Some(2));

        let opt = option(int_str.clone());
        assert_eq!(c_abi_class(&opt), CAbiClass::TupleOption);
        assert_eq!(c_abi_tuple_option_c_words(&opt, defs), Some(4));
        assert_eq!(c_abi_large_bytes_with_defs(&opt, defs), 32);
        let res = result(int_str.clone(), wide_err.clone());
        assert_eq!(c_abi_class(&res), CAbiClass::TupleResult);
        assert_eq!(c_abi_tuple_result_c_words(&res, defs), Some(5));
        assert_eq!(c_abi_large_bytes_with_defs(&res, defs), 40);
        for list_ty in [
            list(int_str.clone()),
            list(opt.clone()),
            list(res.clone()),
            list(list(option(int_str.clone()))),
        ] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        assert_eq!(
            c_abi_class(&option(list(option(int_str.clone())))),
            CAbiClass::ListOption
        );
        assert!(!is_c_abi_tuple_shape(&Ty::Tuple(vec![Ty::Int])));
        assert!(!is_c_abi_tuple_shape(&Ty::Tuple(vec![
            Ty::Int,
            list(Ty::Str)
        ])));
        assert!(!is_c_abi_affine_tuple_type(
            &Ty::Tuple(vec![Ty::Int, Ty::None]),
            defs
        ));
    }

    #[test]
    fn classifies_affine_user_structs() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let structs = vec![
            StructDef {
                name: "Rec".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("id", Ty::Int), field("name", Ty::Str)],
            },
            StructDef {
                name: "Packed".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("a", Ty::Int),
                    field("b", Ty::Bool),
                    field("text", Ty::Str),
                    field("more", Ty::Str),
                ],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
            StructDef {
                name: "Scalar".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("x", Ty::Int), field("y", Ty::Bool)],
            },
            StructDef {
                name: "Empty".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: Vec::new(),
            },
            StructDef {
                name: "Mixed".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("items", Ty::List(Box::new(Ty::Str)))],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        for name in ["Rec", "Packed", "Label"] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_affine_struct_type(&ty, defs), "{name}");
        }
        for name in ["Scalar", "Empty", "Mixed", "Missing"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_affine_struct_type(&ty, defs), "{name}");
            assert_eq!(c_abi_affine_struct_c_words(&ty, defs), None, "{name}");
        }
        assert!(!is_c_abi_affine_struct_type(&Ty::Int, defs));
        assert_eq!(
            c_abi_affine_struct_c_words(&Ty::Struct("Rec".to_string()), defs),
            Some(3)
        );
        assert_eq!(
            c_abi_affine_struct_c_words(&Ty::Struct("Packed".to_string()), defs),
            Some(6)
        );
        assert_eq!(
            c_abi_affine_struct_c_words(&Ty::Struct("Label".to_string()), defs),
            Some(3)
        );
        assert_eq!(
            c_abi_affine_struct_passing(&Ty::Struct("Rec".to_string()), defs),
            CAbiArgPassing::Memory(24)
        );
        assert_eq!(
            c_abi_affine_struct_passing(&Ty::Struct("Packed".to_string()), defs),
            CAbiArgPassing::Memory(48)
        );
        // D427: affine structs are Option/Result payloads with widened rows.
        for name in ["Rec", "Packed", "Label", "Scalar"] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_struct_payload_type(&ty, defs), "{name}");
        }
        for name in ["Empty", "Mixed", "Missing"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_struct_payload_type(&ty, defs), "{name}");
        }
        let rec = Ty::Struct("Rec".to_string());
        let packed = Ty::Struct("Packed".to_string());
        let label = Ty::Struct("Label".to_string());
        let scalar = Ty::Struct("Scalar".to_string());
        let rec_opt = option(rec.clone());
        let packed_opt = option(packed.clone());
        let scalar_opt = option(scalar.clone());
        let rec_label_res = result(rec.clone(), label.clone());
        let packed_res = result(packed.clone(), rec.clone());
        assert_eq!(c_abi_struct_option_c_words(&rec_opt, defs), Some(4));
        assert_eq!(c_abi_struct_option_c_words(&packed_opt, defs), Some(7));
        assert_eq!(c_abi_struct_option_c_words(&scalar_opt, defs), Some(3));
        assert_eq!(c_abi_struct_option_c_words(&option(label), defs), Some(4));
        assert_eq!(c_abi_struct_result_c_words(&rec_label_res, defs), Some(4));
        assert_eq!(c_abi_struct_result_c_words(&packed_res, defs), Some(7));
        assert_eq!(c_abi_large_bytes_with_defs(&rec_opt, defs), 32);
        assert_eq!(c_abi_large_bytes_with_defs(&packed_opt, defs), 56);
        assert_eq!(c_abi_large_bytes_with_defs(&packed_res, defs), 56);
        for list_ty in [list(rec_opt), list(rec_label_res)] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        assert_eq!(
            c_abi_class(&option(Ty::Struct("Empty".to_string()))),
            CAbiClass::StructOption
        );
        assert_eq!(
            c_abi_struct_option_c_words(&option(Ty::Struct("Empty".to_string())), defs),
            None
        );
        // D430: mixed plain Int/Bool and user-struct Result sides use
        // StructResult, two-word plain side rows, and widened rows.
        assert_eq!(c_abi_struct_payload_c_words(&Ty::Int, defs), Some(2));
        assert_eq!(c_abi_struct_payload_c_words(&Ty::Bool, defs), Some(2));
        let rec_int_res = result(rec.clone(), Ty::Int);
        let int_rec_res = result(Ty::Int, rec.clone());
        let packed_bool_res = result(packed.clone(), Ty::Bool);
        let bool_packed_res = result(Ty::Bool, packed.clone());
        let scalar_int_res = result(scalar.clone(), Ty::Int);
        let bool_scalar_res = result(Ty::Bool, scalar.clone());
        let rec_bool_res = result(rec.clone(), Ty::Bool);
        for res in [
            &rec_int_res,
            &int_rec_res,
            &packed_bool_res,
            &bool_packed_res,
            &scalar_int_res,
            &bool_scalar_res,
            &rec_bool_res,
        ] {
            assert_eq!(c_abi_class(res), CAbiClass::StructResult, "{res:?}");
            assert!(is_c_abi_struct_result_type(res), "{res:?}");
            assert!(is_c_abi_type(res), "{res:?}");
        }
        assert_eq!(c_abi_struct_result_c_words(&rec_int_res, defs), Some(4));
        assert_eq!(c_abi_struct_result_c_words(&int_rec_res, defs), Some(4));
        assert_eq!(c_abi_struct_result_c_words(&packed_bool_res, defs), Some(7));
        assert_eq!(c_abi_struct_result_c_words(&bool_packed_res, defs), Some(7));
        assert_eq!(c_abi_struct_result_c_words(&scalar_int_res, defs), Some(3));
        assert_eq!(c_abi_struct_result_c_words(&bool_scalar_res, defs), Some(3));
        assert_eq!(c_abi_struct_result_c_words(&rec_bool_res, defs), Some(4));
        assert_eq!(c_abi_large_bytes_with_defs(&rec_int_res, defs), 32);
        assert_eq!(c_abi_large_bytes_with_defs(&packed_bool_res, defs), 56);
        assert_eq!(c_abi_large_bytes_with_defs(&scalar_int_res, defs), 24);
        for list_ty in [list(scalar_int_res.clone()), list(rec_int_res.clone())] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        for ok_str_side in [result(rec.clone(), Ty::Str), result(Ty::Str, rec.clone())] {
            assert_eq!(
                c_abi_class(&ok_str_side),
                CAbiClass::EnumResult,
                "{ok_str_side:?}"
            );
            assert!(is_c_abi_type(&ok_str_side), "{ok_str_side:?}");
        }
        let rec_opt_list = result(rec.clone(), option(list(Ty::Int)));
        assert_eq!(
            c_abi_class(&rec_opt_list),
            CAbiClass::EnumResult,
            "{rec_opt_list:?}"
        );
        assert!(is_c_abi_type(&rec_opt_list), "{rec_opt_list:?}");
        let mut deep = Ty::Int;
        for _ in 0..64 {
            deep = option(deep);
        }
        for bad in [result(list(deep), Ty::Int)] {
            assert_eq!(c_abi_class(&bad), CAbiClass::Unsupported, "{bad:?}");
            assert!(!is_c_abi_type(&bad), "{bad:?}");
        }
        // D433: nested enum-shaped compositions over user structs and tuples.
        let nested_struct_opt = option(option(scalar.clone()));
        assert_eq!(
            c_abi_class(&nested_struct_opt),
            CAbiClass::EnumOption,
            "{nested_struct_opt:?}"
        );
        assert_eq!(c_abi_enum_option_c_words(&nested_struct_opt, defs), Some(4));
        assert_eq!(
            c_abi_enum_payload_c_words(&option(rec.clone()), defs),
            Some(4)
        );
        let opt_rec_label = result(option(rec.clone()), Ty::Struct("Label".to_string()));
        assert_eq!(
            c_abi_class(&opt_rec_label),
            CAbiClass::EnumResult,
            "{opt_rec_label:?}"
        );
        assert_eq!(c_abi_enum_result_c_words(&opt_rec_label, defs), Some(5));
        let affine_tuple = Ty::Tuple(vec![Ty::Int, Ty::Str]);
        let scalar_tuple = Ty::Tuple(vec![Ty::Int, Ty::Bool]);
        let res_opt_atup = result(option(affine_tuple.clone()), scalar_tuple.clone());
        assert_eq!(
            c_abi_class(&res_opt_atup),
            CAbiClass::EnumResult,
            "{res_opt_atup:?}"
        );
        assert_eq!(c_abi_enum_result_c_words(&res_opt_atup, defs), Some(5));
        let deep = option(result(option(scalar.clone()), option(rec.clone())));
        assert_eq!(c_abi_class(&deep), CAbiClass::EnumOption, "{deep:?}");
        assert_eq!(c_abi_enum_option_c_words(&deep, defs), Some(6));
        for list_ty in [
            list(nested_struct_opt.clone()),
            list(opt_rec_label.clone()),
            list(res_opt_atup.clone()),
        ] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        for bad in [
            result(list(Ty::Int), option(option(Ty::Tuple(vec![Ty::Int])))),
            option(option(Ty::Tuple(vec![Ty::Int]))),
        ] {
            assert_eq!(c_abi_class(&bad), CAbiClass::Unsupported, "{bad:?}");
            assert!(!is_c_abi_type(&bad), "{bad:?}");
        }
        // D434: nested enum-shaped compositions over fixed-width scalar vectors.
        let int4 = Ty::Vector(Box::new(Ty::Int), 4);
        let bool2 = Ty::Vector(Box::new(Ty::Bool), 2);
        let bool1 = Ty::Vector(Box::new(Ty::Bool), 1);
        assert_eq!(c_abi_enum_payload_c_words(&int4, defs), Some(4));
        assert_eq!(c_abi_enum_payload_c_words(&bool1, defs), Some(2));
        assert_eq!(c_abi_enum_payload_c_words(&bool2, defs), Some(2));
        let nested_vec_opt = option(option(int4.clone()));
        assert_eq!(
            c_abi_class(&nested_vec_opt),
            CAbiClass::EnumOption,
            "{nested_vec_opt:?}"
        );
        assert_eq!(c_abi_enum_option_c_words(&nested_vec_opt, defs), Some(6));
        let res_opt_vec_tuple = result(option(bool1.clone()), scalar_tuple.clone());
        assert_eq!(
            c_abi_class(&res_opt_vec_tuple),
            CAbiClass::EnumResult,
            "{res_opt_vec_tuple:?}"
        );
        assert_eq!(c_abi_enum_result_c_words(&res_opt_vec_tuple, defs), Some(4));
        let deep_vec = option(result(int4.clone(), bool2.clone()));
        assert_eq!(
            c_abi_class(&deep_vec),
            CAbiClass::EnumOption,
            "{deep_vec:?}"
        );
        assert_eq!(c_abi_enum_option_c_words(&deep_vec, defs), Some(6));
        for list_ty in [
            list(nested_vec_opt.clone()),
            list(res_opt_vec_tuple.clone()),
            list(deep_vec.clone()),
        ] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        for bad in [
            option(option(Ty::Vector(Box::new(Ty::Str), 2))),
            option(option(Ty::Vector(Box::new(Ty::Int), 17))),
            option(option(Ty::Vector(Box::new(Ty::Int), 0))),
            result(option(Ty::Vector(Box::new(Ty::Bool), 17)), Ty::Int),
        ] {
            assert_eq!(c_abi_class(&bad), CAbiClass::Unsupported, "{bad:?}");
            assert!(!is_c_abi_type(&bad), "{bad:?}");
        }
    }

    #[test]
    fn describes_option_str_result_shapes() {
        use CAbiOptionStrResultSide::{OptionStr, PlainStr};
        let sym = result(option(Ty::Str), option(Ty::Str));
        let ok_opt = result(option(Ty::Str), Ty::Str);
        let err_opt = result(Ty::Str, option(Ty::Str));
        assert_eq!(
            c_abi_option_str_result_shape(&sym),
            Some(CAbiOptionStrResultShape {
                ok: OptionStr,
                err: OptionStr,
            })
        );
        assert_eq!(
            c_abi_option_str_result_shape(&ok_opt),
            Some(CAbiOptionStrResultShape {
                ok: OptionStr,
                err: PlainStr,
            })
        );
        assert_eq!(
            c_abi_option_str_result_shape(&err_opt),
            Some(CAbiOptionStrResultShape {
                ok: PlainStr,
                err: OptionStr,
            })
        );
        assert_eq!(
            c_abi_option_str_result_option_shape(&option(sym.clone())),
            c_abi_option_str_result_shape(&sym)
        );
        assert_eq!(
            c_abi_option_str_result_option_shape(&option(ok_opt.clone())),
            c_abi_option_str_result_shape(&ok_opt)
        );
        assert_eq!(
            c_abi_option_str_result_option_shape(&option(err_opt.clone())),
            c_abi_option_str_result_shape(&err_opt)
        );
        assert!(c_abi_option_str_result_ok_is_option(&sym));
        assert!(c_abi_option_str_result_ok_is_option(&ok_opt));
        assert!(!c_abi_option_str_result_ok_is_option(&err_opt));
        assert!(c_abi_option_str_result_err_is_option(&sym));
        assert!(!c_abi_option_str_result_err_is_option(&ok_opt));
        assert!(c_abi_option_str_result_err_is_option(&err_opt));
        assert!(c_abi_option_str_result_option_ok_is_option(&option(
            ok_opt.clone()
        )));
        assert!(!c_abi_option_str_result_option_ok_is_option(&option(
            err_opt.clone()
        )));
        assert!(c_abi_option_str_result_option_err_is_option(&option(
            err_opt.clone()
        )));
        assert!(!c_abi_option_str_result_option_err_is_option(&option(
            ok_opt.clone()
        )));
        assert_eq!(
            c_abi_option_str_result_shape(&result(Ty::Str, Ty::Str)),
            None
        );
        assert_eq!(
            c_abi_option_str_result_shape(&result(option(Ty::Int), Ty::Str)),
            None
        );
        assert_eq!(c_abi_option_str_result_option_shape(&sym), None);
        assert_eq!(
            c_abi_option_str_result_option_shape(&option(option(sym.clone()))),
            None
        );
        assert_eq!(
            c_abi_option_str_result_option_shape(&option(sym.clone())),
            c_abi_option_str_result_shape(&sym)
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

    #[test]
    fn plans_sysv_gp_and_stack_argument_locations() {
        use CAbiArgLocation::{Gp, Stack};
        use CAbiArgPassing::{Gp as ArgGp, Memory};

        // Eight scalar parameters: the last two spill to the stack.
        let wider = sysv_call_layout(&[ArgGp(1); 8], false);
        assert_eq!(
            wider.args,
            vec![
                Gp { first: 0, slots: 1 },
                Gp { first: 1, slots: 1 },
                Gp { first: 2, slots: 1 },
                Gp { first: 3, slots: 1 },
                Gp { first: 4, slots: 1 },
                Gp { first: 5, slots: 1 },
                Stack {
                    offset: 0,
                    bytes: 8
                },
                Stack {
                    offset: 8,
                    bytes: 8
                },
            ]
        );
        assert_eq!(wider.gp_slots_used, 6);
        assert_eq!(wider.stack_bytes, 16);
        assert_eq!(wider.stack_size_aligned(), 16);
        assert!(wider.stack_representable());

        // Hidden sret reserves rdi, so the sixth integer parameter spills.
        let sret = sysv_call_layout(&[ArgGp(1); 6], true);
        assert_eq!(sret.args[0], Gp { first: 1, slots: 1 });
        assert_eq!(sret.args[4], Gp { first: 5, slots: 1 });
        assert_eq!(
            sret.args[5],
            Stack {
                offset: 0,
                bytes: 8
            }
        );
        assert_eq!(sret.gp_slots_used, 6);

        // A two-slot argument never splits across registers and stack; a
        // trailing scalar still uses the remaining GP register.
        let mixed = sysv_call_layout(
            &[
                ArgGp(1),
                ArgGp(1),
                ArgGp(1),
                ArgGp(1),
                ArgGp(1),
                ArgGp(2),
                ArgGp(1),
            ],
            false,
        );
        assert_eq!(
            mixed.args[5],
            Stack {
                offset: 0,
                bytes: 16
            }
        );
        assert_eq!(mixed.args[6], Gp { first: 5, slots: 1 });

        // Memory aggregates do not consume GP slots and interleave with
        // spilled GP arguments in argument order.
        let memory = sysv_call_layout(
            &[
                ArgGp(1),
                ArgGp(1),
                ArgGp(1),
                ArgGp(1),
                ArgGp(1),
                ArgGp(1),
                Memory(24),
                ArgGp(1),
            ],
            false,
        );
        assert_eq!(
            memory.args[6],
            Stack {
                offset: 0,
                bytes: 24
            }
        );
        assert_eq!(
            memory.args[7],
            Stack {
                offset: 24,
                bytes: 8
            }
        );
        assert_eq!(memory.stack_bytes, 32);
        assert_eq!(memory.stack_size_aligned(), 32);

        // A single spilled eightbyte rounds up to a 16-byte aligned call area.
        let odd = sysv_call_layout(&[ArgGp(1); 7], false);
        assert_eq!(odd.stack_bytes, 8);
        assert_eq!(odd.stack_size_aligned(), 16);
    }

    #[test]
    fn classifies_nested_affine_tuple_affine_struct_fields() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let inner = || Ty::Struct("Inner".to_string());
        let rec_tup = || Ty::Tuple(vec![inner(), Ty::Str]);
        let deep_tup = || Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![inner(), Ty::Str])]);
        let mix_tup = || {
            Ty::Tuple(vec![
                Ty::Tuple(vec![Ty::Int, Ty::Bool]),
                Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Bool), 2), Ty::Str]),
            ])
        };
        let structs = vec![
            StructDef {
                name: "Inner".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "Rec".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("x", Ty::Int),
                    field("t", rec_tup()),
                    field("s", Ty::Str),
                ],
            },
            StructDef {
                name: "Deep".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("y", Ty::Bool),
                    field("p", deep_tup()),
                    field("q", Ty::Str),
                ],
            },
            StructDef {
                name: "Mix".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("n", Ty::Int),
                    field("t", mix_tup()),
                    field("s", Ty::Str),
                ],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
            StructDef {
                name: "BadNoStr".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("x", Ty::Int),
                    field("t", Ty::Tuple(vec![inner(), Ty::Int])),
                    field("s", Ty::Str),
                ],
            },
            StructDef {
                name: "BadAff".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("items", Ty::List(Box::new(Ty::Int))),
                ],
            },
            StructDef {
                name: "BadAffTuple".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("x", Ty::Int),
                    field(
                        "t",
                        Ty::Tuple(vec![Ty::Struct("BadAff".to_string()), Ty::Str]),
                    ),
                    field("s", Ty::Str),
                ],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        for (name, words) in [("Rec", 7usize), ("Deep", 8), ("Mix", 9), ("BadNoStr", 6)] {
            let ty = Ty::Struct(name.to_string());
            assert!(is_c_abi_affine_struct_type(&ty, defs), "{name}");
            assert_eq!(
                c_abi_affine_struct_c_words(&ty, defs),
                Some(words),
                "{name}"
            );
            assert_eq!(
                c_abi_affine_struct_passing(&ty, defs),
                CAbiArgPassing::Memory(words * 8),
                "{name}"
            );
            assert!(is_c_abi_struct_payload_type(&ty, defs), "{name}");
            assert_eq!(c_abi_large_bytes_with_defs(&ty, defs), words * 8, "{name}");
        }
        let rec = Ty::Struct("Rec".to_string());
        let deep = Ty::Struct("Deep".to_string());
        let rec_opt = option(rec.clone());
        let res = result(deep.clone(), rec.clone());
        assert_eq!(c_abi_class(&rec_opt), CAbiClass::StructOption);
        assert_eq!(c_abi_struct_option_c_words(&rec_opt, defs), Some(8));
        assert_eq!(c_abi_large_bytes_with_defs(&rec_opt, defs), 64);
        assert_eq!(c_abi_class(&res), CAbiClass::StructResult);
        assert_eq!(c_abi_struct_result_c_words(&res, defs), Some(9));
        assert_eq!(c_abi_large_bytes_with_defs(&res, defs), 72);
        for list_ty in [list(rec.clone()), list(rec_opt), list(res)] {
            assert_eq!(c_abi_class(&list_ty), CAbiClass::List, "{list_ty:?}");
            assert!(is_c_abi_type(&list_ty), "{list_ty:?}");
        }
        for name in ["BadAffTuple"] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_affine_struct_type(&ty, defs), "{name}");
            assert_eq!(c_abi_affine_struct_c_words(&ty, defs), None, "{name}");
        }
        let aff_label = Ty::Tuple(vec![Ty::Struct("Label".to_string()), Ty::Str]);
        assert!(is_c_abi_affine_tuple_type(&aff_label, defs));
        assert_eq!(c_abi_tuple_c_words(&aff_label, defs), Some(5));
    }

    #[test]
    fn classifies_nested_affine_struct_enum_fields() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let variant = |name: &str, fields: Vec<Ty>| VariantDef {
            name: name.to_string(),
            fields,
            span: Span::new(0, 0),
        };
        let small = || Ty::Struct("Small".to_string());
        let leaf = || Ty::Struct("Leaf".to_string());
        let tone = || Ty::Enum("Tone".to_string());
        let box_ty = || Ty::Struct("Box".to_string());
        let tree = || Ty::Enum("Tree".to_string());
        let pair_tup = || Ty::Tuple(vec![Ty::Int, Ty::Str]);
        let structs = vec![
            StructDef {
                name: "Small".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "Leaf".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("tag", Ty::Int),
                    field("name", Ty::Str),
                    field("small", small()),
                ],
            },
            StructDef {
                name: "Box".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("tone", tone()),
                    field("leaf", leaf()),
                    field("flag", Ty::Bool),
                    field("label", Ty::Str),
                    field("pair", pair_tup()),
                ],
            },
            StructDef {
                name: "BadOption".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("opt", Ty::Option(Box::new(Ty::Int))),
                ],
            },
            StructDef {
                name: "BadList".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("items", Ty::List(Box::new(Ty::Int))),
                ],
            },
            StructDef {
                name: "BadScalarEnumField".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("e", Ty::Enum("BadOEnum".to_string())),
                ],
            },
            StructDef {
                name: "Node".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("next", Ty::Struct("Node".to_string())),
                ],
            },
            StructDef {
                name: "MutA".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("b", Ty::Struct("MutB".to_string())),
                ],
            },
            StructDef {
                name: "MutB".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Struct("MutA".to_string()))],
            },
        ];
        let enums = vec![
            EnumDef {
                name: "SE".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("A", vec![])],
            },
            EnumDef {
                name: "Tone".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Silent", vec![]),
                    variant("Sound", vec![Ty::Str]),
                    variant("Duo", vec![Ty::Int, Ty::Str]),
                ],
            },
            EnumDef {
                name: "Tree".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Nil", vec![]),
                    variant("One", vec![box_ty()]),
                    variant("Two", vec![tone(), leaf()]),
                    variant("Three", vec![Ty::Str, Ty::Tuple(vec![Ty::Bool, Ty::Str])]),
                ],
            },
            EnumDef {
                name: "BadOEnum".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("T", vec![Ty::Str, Ty::Option(Box::new(Ty::Int))])],
            },
            EnumDef {
                name: "BadTupleEnum".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant(
                    "T",
                    vec![
                        Ty::Str,
                        Ty::Tuple(vec![Ty::Struct("BadOption".to_string()), Ty::Str]),
                    ],
                )],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        assert!(is_c_abi_affine_struct_type(&leaf(), defs));
        assert!(is_c_abi_affine_struct_type(&box_ty(), defs));
        assert!(!is_c_abi_affine_struct_type(&small(), defs));
        assert_eq!(c_abi_affine_struct_c_words(&leaf(), defs), Some(5));
        assert_eq!(c_abi_affine_struct_c_words(&box_ty(), defs), Some(15));
        assert_eq!(
            c_abi_affine_struct_passing(&leaf(), defs),
            CAbiArgPassing::Memory(40)
        );
        assert_eq!(
            c_abi_affine_struct_passing(&box_ty(), defs),
            CAbiArgPassing::Memory(120)
        );
        assert!(is_c_abi_affine_user_enum_type(&tone(), defs));
        assert!(is_c_abi_affine_user_enum_type(&tree(), defs));
        assert_eq!(c_abi_affine_user_enum_c_words(&tone(), defs), Some(4));
        assert_eq!(c_abi_affine_user_enum_c_words(&tree(), defs), Some(16));
        assert_eq!(
            c_abi_affine_user_enum_passing(&tone(), defs),
            CAbiArgPassing::Memory(32)
        );
        assert_eq!(
            c_abi_affine_user_enum_passing(&tree(), defs),
            CAbiArgPassing::Memory(128)
        );
        let mut option_counts = vec![option(box_ty()), option(tree())];
        let res_tree = result(tree(), tree());
        let mut result_counts = vec![res_tree.clone()];
        for ty in &mut option_counts {
            assert_eq!(
                c_abi_large_bytes_with_defs(ty, defs),
                if *ty == option(box_ty()) { 128 } else { 136 }
            );
        }
        for ty in &mut result_counts {
            assert_eq!(c_abi_large_bytes_with_defs(ty, defs), 136);
        }
        assert_eq!(
            c_abi_struct_option_c_words(&option(box_ty()), defs),
            Some(16)
        );
        assert_eq!(c_abi_enum_option_c_words(&option(tree()), defs), Some(17));
        assert_eq!(c_abi_enum_result_c_words(&res_tree, defs), Some(17));
        for name in [
            "BadOption",
            "BadList",
            "BadScalarEnumField",
            "Node",
            "MutA",
            "MutB",
        ] {
            let ty = Ty::Struct(name.to_string());
            assert!(!is_c_abi_affine_struct_type(&ty, defs), "{name}");
            assert_eq!(c_abi_affine_struct_c_words(&ty, defs), None, "{name}");
        }
        for name in ["BadOEnum", "BadTupleEnum"] {
            let ty = Ty::Enum(name.to_string());
            assert!(!is_c_abi_affine_user_enum_type(&ty, defs), "{name}");
            assert_eq!(c_abi_affine_user_enum_c_words(&ty, defs), None, "{name}");
        }
    }

    #[test]
    fn classifies_affine_tuple_affine_struct_enum_elements() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let variant = |name: &str, fields: Vec<Ty>| VariantDef {
            name: name.to_string(),
            fields,
            span: Span::new(0, 0),
        };
        let structs = vec![
            StructDef {
                name: "Small".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("a", Ty::Int), field("b", Ty::Bool)],
            },
            StructDef {
                name: "Label".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("text", Ty::Str)],
            },
            StructDef {
                name: "BadAff".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("items", Ty::List(Box::new(Ty::Int))),
                ],
            },
            StructDef {
                name: "Shelf".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field(
                        "pair",
                        Ty::Tuple(vec![
                            Ty::Struct("Label".to_string()),
                            Ty::Enum("Tone".to_string()),
                        ]),
                    ),
                    field("tag", Ty::Str),
                ],
            },
        ];
        let enums = vec![
            EnumDef {
                name: "SE".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("A", vec![])],
            },
            EnumDef {
                name: "Tone".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Silent", vec![]),
                    variant("Sound", vec![Ty::Str]),
                    variant("Duo", vec![Ty::Int, Ty::Str]),
                ],
            },
            EnumDef {
                name: "Wrap".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant(
                    "T",
                    vec![Ty::Tuple(vec![
                        Ty::Struct("Label".to_string()),
                        Ty::Enum("Tone".to_string()),
                    ])],
                )],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let label = || Ty::Struct("Label".to_string());
        let tone = || Ty::Enum("Tone".to_string());
        let small = || Ty::Struct("Small".to_string());
        let li = Ty::Tuple(vec![label(), Ty::Int]);
        let lt = Ty::Tuple(vec![label(), tone()]);
        let ts = Ty::Tuple(vec![tone(), Ty::Str]);
        let nested = Ty::Tuple(vec![Ty::Tuple(vec![label(), Ty::Int]), Ty::Str]);
        let sm_tone = Ty::Tuple(vec![small(), tone()]);
        for (ty, words) in [
            (&li, 4usize),
            (&lt, 7),
            (&ts, 6),
            (&nested, 6),
            (&sm_tone, 6),
        ] {
            assert!(is_c_abi_affine_tuple_type(ty, defs), "{ty:?}");
            assert!(is_c_abi_tuple_type(ty), "{ty:?}");
            assert_eq!(c_abi_tuple_c_words(ty, defs), Some(words), "{ty:?}");
            assert_eq!(
                c_abi_affine_tuple_passing(ty, defs),
                CAbiArgPassing::Memory(words * 8),
                "{ty:?}"
            );
        }
        let lt_opt = option(lt.clone());
        assert_eq!(c_abi_class(&lt_opt), CAbiClass::TupleOption);
        assert_eq!(c_abi_tuple_option_c_words(&lt_opt, defs), Some(8));
        assert_eq!(c_abi_large_bytes_with_defs(&lt_opt, defs), 64);
        let lt_res = result(lt.clone(), ts);
        assert_eq!(c_abi_class(&lt_res), CAbiClass::TupleResult);
        assert_eq!(c_abi_tuple_result_c_words(&lt_res, defs), Some(8));
        assert_eq!(c_abi_large_bytes_with_defs(&lt_res, defs), 64);
        // An affine user struct/enum may carry a tuple of affine struct/enum
        // elements as a field/variant payload (D443).
        let shelf = Ty::Struct("Shelf".to_string());
        assert!(is_c_abi_affine_struct_type(&shelf, defs));
        assert_eq!(c_abi_affine_struct_c_words(&shelf, defs), Some(9));
        let wrap = Ty::Enum("Wrap".to_string());
        assert!(is_c_abi_affine_user_enum_type(&wrap, defs));
        assert_eq!(c_abi_affine_user_enum_c_words(&wrap, defs), Some(8));
        // Still rejected: invalid affine struct elements and tuples without
        // any real `Str` leaf (D443, D444).
        let bad_aff = Ty::Struct("BadAff".to_string());
        let se = Ty::Enum("SE".to_string());
        let se_str = Ty::Tuple(vec![se, Ty::Str]);
        assert!(is_c_abi_affine_tuple_type(&se_str, defs));
        assert_eq!(c_abi_tuple_c_words(&se_str, defs), Some(4));
        // A scalar-payload user enum element makes the tuple scalar (D447).
        let se_int = Ty::Tuple(vec![Ty::Enum("SE".to_string()), Ty::Int]);
        assert!(!is_c_abi_affine_tuple_type(&se_int, defs));
        assert!(is_c_abi_scalar_tuple_type_with_defs(&se_int, defs));
        assert_eq!(c_abi_class_with_defs(&se_int, defs), CAbiClass::ScalarTuple);
        assert_eq!(c_abi_tuple_c_words(&se_int, defs), Some(2));
        let bad = Ty::Tuple(vec![bad_aff, Ty::Str]);
        assert_eq!(c_abi_tuple_c_words(&bad, defs), None, "{bad:?}");
        // A scalar user struct element makes the tuple scalar (D446).
        let small_int = Ty::Tuple(vec![small(), Ty::Int]);
        assert!(!is_c_abi_affine_tuple_type(&small_int, defs));
        assert_eq!(
            c_abi_class_with_defs(&small_int, defs),
            CAbiClass::ScalarTuple
        );
        assert_eq!(c_abi_tuple_c_words(&small_int, defs), Some(3));
        for shape_bad in [
            Ty::Tuple(vec![option(Ty::Int), Ty::Str]),
            Ty::Tuple(vec![list(Ty::Int), Ty::Str]),
        ] {
            assert!(
                !is_c_abi_affine_tuple_type(&shape_bad, defs),
                "{shape_bad:?}"
            );
        }
    }
    #[test]
    fn classifies_affine_scalar_user_enum_fields_and_elements() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let variant = |name: &str, fields: Vec<Ty>| VariantDef {
            name: name.to_string(),
            fields,
            span: Span::new(0, 0),
        };
        let structs = vec![
            StructDef {
                name: "Slot".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![
                    field("text", Ty::Str),
                    field("e", Ty::Enum("SE2".to_string())),
                ],
            },
            StructDef {
                name: "PlainSlot".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: vec![field("e", Ty::Enum("SE2".to_string())), field("n", Ty::Int)],
            },
        ];
        let enums = vec![
            EnumDef {
                name: "SE".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("A", vec![])],
            },
            EnumDef {
                name: "SE2".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Empty", vec![]),
                    variant("Pair", vec![Ty::Int, Ty::Bool]),
                    variant("Wide", vec![Ty::Int, Ty::Int, Ty::Int]),
                ],
            },
            EnumDef {
                name: "Tone".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("Silent", vec![]), variant("Sound", vec![Ty::Str])],
            },
            EnumDef {
                name: "Choice".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("A", vec![Ty::Str]),
                    variant("B", vec![Ty::Enum("SE2".to_string()), Ty::Int]),
                ],
            },
            EnumDef {
                name: "PlainE".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("A", vec![Ty::Enum("SE2".to_string())])],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let se = Ty::Enum("SE".to_string());
        let se2 = Ty::Enum("SE2".to_string());
        let tone = Ty::Enum("Tone".to_string());
        assert_eq!(c_abi_scalar_user_enum_max_fields(&se, defs), Some(0));
        assert_eq!(c_abi_scalar_user_enum_max_fields(&se2, defs), Some(3));
        assert_eq!(c_abi_scalar_user_enum_c_words(0), 2);
        assert_eq!(c_abi_scalar_user_enum_c_words(3), 4);
        let slot = Ty::Struct("Slot".to_string());
        assert!(is_c_abi_affine_struct_type(&slot, defs));
        assert!(!is_c_abi_scalar_struct_type(&slot, defs));
        assert_eq!(c_abi_affine_struct_c_words(&slot, defs), Some(6));
        let choice = Ty::Enum("Choice".to_string());
        assert!(is_c_abi_affine_user_enum_type(&choice, defs));
        assert_eq!(c_abi_affine_user_enum_c_words(&choice, defs), Some(6));
        for (ty, words) in [
            (Ty::Tuple(vec![se.clone(), Ty::Int, Ty::Str]), 5usize),
            (Ty::Tuple(vec![se2.clone(), Ty::Str]), 6),
            (Ty::Tuple(vec![se2.clone(), tone]), 7),
        ] {
            assert!(is_c_abi_affine_tuple_type(&ty, defs), "{ty:?}");
            assert_eq!(c_abi_tuple_c_words(&ty, defs), Some(words), "{ty:?}");
        }
        for name in ["PlainSlot", "PlainE"] {
            let ty = if name == "PlainSlot" {
                Ty::Struct(name.to_string())
            } else {
                Ty::Enum(name.to_string())
            };
            assert!(!is_c_abi_affine_struct_type(&ty, defs), "{name}");
            assert!(!is_c_abi_affine_user_enum_type(&ty, defs), "{name}");
            assert_eq!(c_abi_affine_struct_c_words(&ty, defs), None, "{name}");
            assert_eq!(c_abi_affine_user_enum_c_words(&ty, defs), None, "{name}");
        }
        // Scalar-payload user enum elements are scalar-tuple elements (D447):
        // `SE` is tag-only (1 leaf word), `SE2` has three payload fields
        // (4 leaf words), so `(SE, Int)` is 2 words and `(SE2, SE)` is 5.
        for (ty, words) in [
            (Ty::Tuple(vec![se.clone(), Ty::Int]), 2usize),
            (Ty::Tuple(vec![se2.clone(), se]), 5),
        ] {
            assert!(!is_c_abi_affine_tuple_type(&ty, defs), "{ty:?}");
            assert!(is_c_abi_scalar_tuple_type_with_defs(&ty, defs), "{ty:?}");
            assert_eq!(
                c_abi_class_with_defs(&ty, defs),
                CAbiClass::ScalarTuple,
                "{ty:?}"
            );
            assert_eq!(c_abi_tuple_c_words(&ty, defs), Some(words), "{ty:?}");
        }
    }

    #[test]
    fn classifies_scalar_tuple_vectors() {
        let defs = TypeDefs {
            structs: &[],
            enums: &[],
        };
        let int2 = || Ty::Vector(Box::new(Ty::Int), 2);
        let bool3 = || Ty::Vector(Box::new(Ty::Bool), 3);
        let bool2 = || Ty::Vector(Box::new(Ty::Bool), 2);
        let t3 = Ty::Tuple(vec![int2(), Ty::Int]);
        assert!(is_c_abi_scalar_tuple_type(&t3));
        assert!(is_c_abi_type(&t3));
        assert_eq!(c_abi_class(&t3), CAbiClass::ScalarTuple);
        assert_eq!(c_abi_scalar_tuple_arity(&t3, defs), 3);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&t3, defs),
            vec![false, false, false]
        );
        let t4 = Ty::Tuple(vec![Ty::Bool, bool3()]);
        assert!(is_c_abi_scalar_tuple_type(&t4));
        assert_eq!(c_abi_scalar_tuple_arity(&t4, defs), 4);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&t4, defs),
            vec![true, true, true, true]
        );
        let nested = Ty::Tuple(vec![Ty::Tuple(vec![int2(), Ty::Bool]), bool2()]);
        assert!(is_c_abi_scalar_tuple_type(&nested));
        assert_eq!(c_abi_scalar_tuple_arity(&nested, defs), 5);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&nested, defs),
            vec![false, false, true, true, true]
        );
        assert!(is_c_abi_scalar_tuple_payload_type(&t3));
        assert_eq!(c_abi_class(&option(t3.clone())), CAbiClass::TupleOption);
        assert_eq!(
            c_abi_tuple_option_c_words(&option(t3.clone()), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_class(&result(t3.clone(), t4.clone())),
            CAbiClass::TupleResult
        );
        assert_eq!(
            c_abi_tuple_result_c_words(&result(t3.clone(), t4.clone()), defs),
            Some(5)
        );
        assert_eq!(c_abi_class(&list(t3.clone())), CAbiClass::List);
        assert!(is_c_abi_type(&list(option(t3))));
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Tuple(vec![
            Ty::Vector(Box::new(Ty::Str), 2),
            Ty::Int
        ])));
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Tuple(vec![
            Ty::Vector(Box::new(Ty::Int), 17),
            Ty::Int
        ])));
        assert!(!is_c_abi_scalar_tuple_type(&Ty::Tuple(vec![int2()])));
    }

    #[test]
    fn classifies_scalar_tuple_structs() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let struct_def = |name: &str, fields: Vec<FieldDef>| StructDef {
            name: name.to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            fields,
        };
        let structs = vec![
            struct_def("Leaf", vec![field("a", Ty::Int), field("b", Ty::Bool)]),
            struct_def(
                "Wrap",
                vec![
                    field("p", Ty::Struct("Leaf".to_string())),
                    field("v", Ty::Vector(Box::new(Ty::Bool), 2)),
                ],
            ),
            struct_def("One", vec![field("a", Ty::Int)]),
            struct_def("Aff", vec![field("t", Ty::Str)]),
        ];
        let enums = vec![];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let leaf = Ty::Struct("Leaf".to_string());
        let wrap = Ty::Struct("Wrap".to_string());
        let one = Ty::Struct("One".to_string());
        let t3 = Ty::Tuple(vec![leaf.clone(), Ty::Int]);
        assert!(is_c_abi_scalar_tuple_type(&t3));
        assert!(is_c_abi_scalar_tuple_type_with_defs(&t3, defs));
        assert_eq!(c_abi_class(&t3), CAbiClass::ScalarTuple);
        assert_eq!(c_abi_scalar_tuple_arity(&t3, defs), 3);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&t3, defs),
            vec![false, true, false]
        );
        let nested = Ty::Tuple(vec![wrap.clone(), Ty::Bool]);
        assert!(is_c_abi_scalar_tuple_type_with_defs(&nested, defs));
        assert_eq!(c_abi_scalar_tuple_arity(&nested, defs), 5);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&nested, defs),
            vec![false, true, true, true, true]
        );
        let one_tuple = Ty::Tuple(vec![one.clone(), Ty::Int]);
        assert!(is_c_abi_scalar_tuple_type_with_defs(&one_tuple, defs));
        assert_eq!(c_abi_scalar_tuple_arity(&one_tuple, defs), 2);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&one_tuple, defs),
            vec![false, false]
        );
        assert!(is_c_abi_scalar_tuple_payload_type(&t3));
        assert_eq!(c_abi_class(&option(t3.clone())), CAbiClass::TupleOption);
        assert_eq!(
            c_abi_tuple_option_c_words(&option(t3.clone()), defs),
            Some(4)
        );
        assert_eq!(
            c_abi_tuple_result_c_words(&result(t3.clone(), nested.clone()), defs),
            Some(6)
        );
        assert_eq!(c_abi_class(&list(t3.clone())), CAbiClass::List);
        assert!(is_c_abi_type(&list(t3)));
        let deep = Ty::Tuple(vec![
            Ty::Tuple(vec![leaf.clone(), Ty::Vector(Box::new(Ty::Int), 2)]),
            one.clone(),
        ]);
        assert!(is_c_abi_scalar_tuple_type_with_defs(&deep, defs));
        assert_eq!(c_abi_scalar_tuple_arity(&deep, defs), 5);
        assert_eq!(
            c_abi_scalar_tuple_bool_leaves(&deep, defs),
            vec![false, true, false, false, false]
        );
        let affine = Ty::Struct("Aff".to_string());
        let affine_tuple = Ty::Tuple(vec![affine, Ty::Int]);
        assert!(is_c_abi_scalar_tuple_type(&affine_tuple));
        assert!(!is_c_abi_scalar_tuple_type_with_defs(&affine_tuple, defs));
        assert!(!is_c_abi_scalar_tuple_type_with_defs(
            &Ty::Tuple(vec![Ty::Struct("Missing".to_string()), Ty::Int]),
            defs
        ));
        assert!(!is_c_abi_scalar_tuple_type_with_defs(
            &Ty::Tuple(vec![Ty::Tuple(vec![Ty::Int]), Ty::Int]),
            defs
        ));
    }

    #[test]
    fn classifies_scalar_user_enum_embeddings() {
        use crate::hir::{FieldDef, StructDef};
        let field = |name: &str, ty: Ty| FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        };
        let variant = |name: &str, fields: Vec<Ty>| VariantDef {
            name: name.to_string(),
            fields,
            span: Span::new(0, 0),
        };
        let struct_def = |name: &str, fields: Vec<FieldDef>| StructDef {
            name: name.to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            fields,
        };
        let structs = vec![
            struct_def(
                "Pair",
                vec![
                    field("e", Ty::Enum("Tiny".to_string())),
                    field("x", Ty::Int),
                ],
            ),
            struct_def(
                "Holder",
                vec![
                    field("s", Ty::Enum("Small".to_string())),
                    field("n", Ty::Int),
                ],
            ),
            struct_def("RecS", vec![field("s", Ty::Struct("RecS".to_string()))]),
        ];
        let enums = vec![
            EnumDef {
                name: "Tiny".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("A", vec![])],
            },
            EnumDef {
                name: "Small".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("None", vec![]),
                    variant("One", vec![Ty::Int]),
                    variant("Two", vec![Ty::Bool, Ty::Int]),
                ],
            },
            EnumDef {
                name: "WrapTiny".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![
                    variant("Empty", vec![]),
                    variant("One", vec![Ty::Enum("Tiny".to_string())]),
                ],
            },
            EnumDef {
                name: "Rune".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("A", vec![Ty::Enum("Small".to_string())])],
            },
            EnumDef {
                name: "BadE".to_string(),
                module: "main".to_string(),
                visible: true,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: vec![variant("A", vec![Ty::List(Box::new(Ty::Int))])],
            },
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let tiny = Ty::Enum("Tiny".to_string());
        let small = Ty::Enum("Small".to_string());
        let wrap_tiny = Ty::Enum("WrapTiny".to_string());
        let rune = Ty::Enum("Rune".to_string());
        // Embedded scalar-enum width is the internal layout width
        // `1 + max_fields`; standalone C rows pad to at least two words.
        assert_eq!(c_abi_scalar_user_enum_max_fields(&tiny, defs), Some(0));
        assert_eq!(c_abi_scalar_user_enum_leaf_words(&tiny, defs), Some(1));
        assert_eq!(c_abi_scalar_user_enum_c_words(0), 2);
        assert_eq!(c_abi_scalar_user_enum_leaf_words(&small, defs), Some(3));
        assert_eq!(c_abi_scalar_user_enum_c_words(2), 3);
        assert_eq!(c_abi_scalar_user_enum_leaf_words(&wrap_tiny, defs), Some(2));
        assert_eq!(c_abi_scalar_user_enum_leaf_words(&rune, defs), Some(4));
        assert_eq!(c_abi_scalar_user_enum_c_words(3), 4);

        let pair = Ty::Struct("Pair".to_string());
        assert!(is_c_abi_scalar_struct_type(&pair, defs));
        assert_eq!(c_abi_scalar_struct_leaf_count(&pair, defs), Some(2));
        assert_eq!(c_abi_scalar_struct_row_c_words(&pair, defs), Some(2));
        let holder = Ty::Struct("Holder".to_string());
        assert!(is_c_abi_scalar_struct_type(&holder, defs));
        assert_eq!(c_abi_scalar_struct_leaf_count(&holder, defs), Some(4));
        assert_eq!(c_abi_scalar_struct_row_c_words(&holder, defs), Some(4));

        for (ty, arity) in [
            (Ty::Tuple(vec![tiny.clone(), Ty::Int]), 2usize),
            (Ty::Tuple(vec![small.clone(), Ty::Bool]), 4),
            (Ty::Tuple(vec![wrap_tiny.clone(), tiny.clone()]), 3),
        ] {
            assert!(is_c_abi_scalar_tuple_type_with_defs(&ty, defs), "{ty:?}");
            assert_eq!(c_abi_scalar_tuple_arity(&ty, defs), arity, "{ty:?}");
            assert_eq!(
                c_abi_class_with_defs(&ty, defs),
                CAbiClass::ScalarTuple,
                "{ty:?}"
            );
        }
        let small_int = Ty::Tuple(vec![small.clone(), Ty::Int]);
        assert_eq!(c_abi_tuple_c_words(&small_int, defs), Some(4));
        assert_eq!(
            c_abi_tuple_option_c_words(&option(small_int.clone()), defs),
            Some(5)
        );
        assert_eq!(
            c_abi_tuple_result_c_words(
                &result(small_int.clone(), Ty::Tuple(vec![tiny.clone(), Ty::Int])),
                defs
            ),
            Some(5)
        );
        assert_eq!(c_abi_class(&list(small_int.clone())), CAbiClass::List);
        assert!(is_c_abi_type(&list(small_int)));
        assert_eq!(
            c_abi_class_with_defs(&option(pair.clone()), defs),
            CAbiClass::StructOption
        );
        assert_eq!(
            c_abi_class_with_defs(&result(pair.clone(), holder.clone()), defs),
            CAbiClass::StructResult
        );
        assert_eq!(
            c_abi_struct_option_c_words(&option(pair.clone()), defs),
            Some(3)
        );
        assert_eq!(
            c_abi_struct_result_c_words(&result(pair, holder), defs),
            Some(5)
        );

        // By-value recursive definitions fail validation instead of looping.
        let bad_e = Ty::Enum("BadE".to_string());
        assert!(!is_c_abi_scalar_user_enum_type(&bad_e, defs));
        assert_eq!(c_abi_scalar_user_enum_leaf_words(&bad_e, defs), None);
        let rec_s = Ty::Struct("RecS".to_string());
        assert!(!is_c_abi_scalar_struct_type(&rec_s, defs));
        assert_eq!(c_abi_scalar_struct_leaf_count(&rec_s, defs), None);
    }
}
