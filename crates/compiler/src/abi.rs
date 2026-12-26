//! Centralized cross-stage ABI classification (D106/D107).
//!
//! The resolver and the LLVM emitter must agree on which types cross the C
//! ABI and the pinned native Rust ABI. Keep the classification here so a new
//! `Ty` shape or generic substitution has one place to extend.

use crate::hir::Ty;

/// The C-ABI mapping class for a snake type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CAbiClass {
    Int,
    Bool,
    Str,
    List,
    ScalarOption,
    StrOption,
    ListOption,
    ScalarResult,
    StrResult,
    None,
    Unsupported,
}

/// Element types allowed inside C-ABI lists (D036, D095, D097): `Int`, `Bool`,
/// `Str`, and recursively nested lists of those.
pub(crate) fn is_c_abi_list_element_type(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str => true,
        Ty::List(inner) => is_c_abi_list_element_type(inner),
        _ => false,
    }
}

/// Classify a snake type for the stable C ABI (D016–D104).
pub(crate) fn c_abi_class(ty: &Ty) -> CAbiClass {
    match ty {
        Ty::Int => CAbiClass::Int,
        Ty::Bool => CAbiClass::Bool,
        Ty::Str => CAbiClass::Str,
        Ty::None => CAbiClass::None,
        Ty::List(inner) if is_c_abi_list_element_type(inner) => CAbiClass::List,
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Int | Ty::Bool => CAbiClass::ScalarOption,
            Ty::Str => CAbiClass::StrOption,
            Ty::List(elem) if is_c_abi_list_element_type(elem) => CAbiClass::ListOption,
            _ => CAbiClass::Unsupported,
        },
        Ty::Result(ok, err) => {
            if matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool)
            {
                CAbiClass::ScalarResult
            } else if **ok == Ty::Str && **err == Ty::Str {
                CAbiClass::StrResult
            } else {
                CAbiClass::Unsupported
            }
        }
        _ => CAbiClass::Unsupported,
    }
}

/// Types with a defined snake-to-C ABI mapping (D017, D021, D036, D095, D097,
/// D100, D101, D102, D103, D104). `None` is only valid as a return type.
pub(crate) fn is_c_abi_type(ty: &Ty) -> bool {
    !matches!(c_abi_class(ty), CAbiClass::None | CAbiClass::Unsupported)
}

pub(crate) fn is_c_abi_scalar_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::ScalarOption
}

pub(crate) fn is_c_abi_str_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::StrOption
}

pub(crate) fn is_c_abi_list_option_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::ListOption
}

/// True for affine options carried as 24-byte aggregates (D101, D102).
pub(crate) fn is_c_abi_large_option_type(ty: &Ty) -> bool {
    matches!(
        c_abi_class(ty),
        CAbiClass::StrOption | CAbiClass::ListOption
    )
}

/// True for any option value with a C ABI mapping (D100, D101, D102).
pub(crate) fn is_c_abi_option_type(ty: &Ty) -> bool {
    matches!(
        c_abi_class(ty),
        CAbiClass::ScalarOption | CAbiClass::StrOption | CAbiClass::ListOption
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

/// True for affine results carried as 24-byte aggregates (D104).
pub(crate) fn is_c_abi_large_result_type(ty: &Ty) -> bool {
    c_abi_class(ty) == CAbiClass::StrResult
}

/// True for any result value with a C ABI mapping (D103, D104).
pub(crate) fn is_c_abi_result_type(ty: &Ty) -> bool {
    matches!(
        c_abi_class(ty),
        CAbiClass::ScalarResult | CAbiClass::StrResult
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
        assert_eq!(c_abi_class(&option(Ty::Bool)), CAbiClass::ScalarOption);
        assert_eq!(c_abi_class(&option(Ty::Str)), CAbiClass::StrOption);
        assert_eq!(c_abi_class(&option(list(Ty::Int))), CAbiClass::ListOption);
        assert_eq!(
            c_abi_class(&result(Ty::Int, Ty::Bool)),
            CAbiClass::ScalarResult
        );
        assert_eq!(c_abi_class(&result(Ty::Str, Ty::Str)), CAbiClass::StrResult);
        for ty in [
            Ty::Int,
            Ty::Bool,
            Ty::Str,
            list(Ty::Int),
            option(Ty::Str),
            result(Ty::Int, Ty::Bool),
        ] {
            assert!(is_c_abi_type(&ty), "{ty:?} should be C-ABI");
        }
    }

    #[test]
    fn rejects_unsupported_c_abi_shapes() {
        assert_eq!(c_abi_class(&Ty::None), CAbiClass::None);
        assert!(!is_c_abi_type(&Ty::None));
        let unsupported = [
            list(Ty::None),
            option(Ty::None),
            option(option(Ty::Int)),
            option(list(option(Ty::Int))),
            result(Ty::Int, Ty::Str),
            result(list(Ty::Int), list(Ty::Int)),
            Ty::Struct("User".to_string()),
            Ty::Enum("Choice".to_string()),
            Ty::Vector(Box::new(Ty::Int), 4),
            Ty::Vector(Box::new(Ty::Bool), 4),
            list(Ty::Vector(Box::new(Ty::Int), 4)),
        ];
        for ty in unsupported {
            assert_eq!(c_abi_class(&ty), CAbiClass::Unsupported, "{ty:?}");
            assert!(!is_c_abi_type(&ty), "{ty:?}");
            assert!(!is_c_abi_option_type(&ty), "{ty:?}");
            assert!(!is_c_abi_result_type(&ty), "{ty:?}");
        }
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
