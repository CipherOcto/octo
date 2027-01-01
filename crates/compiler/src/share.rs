//! Centralized shareability and capture classification (D448/D449, C3.1/C5.2).
//!
//! Structured parallel regions and second-class closure captures both need one
//! deterministic answer for how a binding may cross a worker or closure
//! boundary. This module owns that classification and the capture-mode lattice
//! over [`TypeDefs`] so C3 workers and C5 closures do not each re-derive
//! copy/affine rules.
//!
//! The classification reuses the existing [`TypeDefs::is_copy`] predicate:
//! copy values (including copy aggregates) are shared by value, while any
//! affine/owned value (`Str`, `List`, or an aggregate containing one) must be
//! moved into a single worker or closure. Mutable indexed chunks are a place
//! property (disjoint index partition), not a bare type property, so
//! [`ShareClass::ExclusiveChunk`] is reserved for region partition analysis
//! and is never produced from a bare type here.

use crate::hir::{Ty, TypeDefs};

/// How a captured binding may cross a structured region or closure boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShareClass {
    /// Copy values that may be captured by immutable shared read.
    Share,
    /// Affine/owned values that must move ownership to one worker or closure.
    Move,
    /// A mutable indexed chunk proven disjoint by region partition analysis.
    /// Reserved for structured-region place analysis; not produced from a
    /// bare type.
    ExclusiveChunk,
}

/// Classify a bare value type for capture by a structured region or closure.
///
/// Copy types (including copy aggregates and vectors) are [`ShareClass::Share`];
/// every affine/owned type (`Str`, `List`, aggregates with non-copy fields,
/// unresolved generics, generic parameters, and missing definitions) is
/// [`ShareClass::Move`]. `Ty::None` is a return-only marker and is conservatively
/// classified [`ShareClass::Move`].
pub fn share_class(defs: TypeDefs<'_>, ty: &Ty) -> ShareClass {
    if *ty == Ty::None {
        return ShareClass::Move;
    }
    if defs.is_copy(ty) {
        ShareClass::Share
    } else {
        ShareClass::Move
    }
}

/// True when a capture may be shared across workers or closures without an
/// ownership move or an explicit exclusive-chunk partition.
///
/// `is_ref` marks an immutable shared borrow capture (`ref T`): the region
/// joins lexically before the referent's scope ends and the borrow forbids
/// mutation, so any value type may be shared through such a borrow. By-value
/// captures are shareable only when [`share_class`] is [`ShareClass::Share`];
/// affine/owned values must move instead, and mutable captures require a
/// disjoint indexed chunk proof rather than this predicate. `Ty::None` is
/// never shareable.
pub fn is_shareable(defs: TypeDefs<'_>, is_ref: bool, ty: &Ty) -> bool {
    if *ty == Ty::None {
        return false;
    }
    if is_ref {
        return true;
    }
    share_class(defs, ty) == ShareClass::Share
}

/// Capture mode for a binding used by a structured region or second-class
/// closure (D449, C5.2).
///
/// Modes form a total lattice ordered `Shared < Mutable < Move`: combining
/// captures of one binding takes [`CaptureMode::join`], the strongest mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CaptureMode {
    /// Read-only shared capture (copy value or immutable `ref` borrow).
    Shared,
    /// Mutable borrow capture (`mut ref` / in-place mutation).
    Mutable,
    /// Affine/owned value moved into one worker or closure.
    Move,
}

impl CaptureMode {
    /// Lattice join of two capture uses of the same binding: the stronger
    /// mode wins (`Shared < Mutable < Move`).
    pub fn join(self, other: CaptureMode) -> CaptureMode {
        self.max(other)
    }
}

/// Compute the capture mode for one use of a binding.
///
/// `is_mut` marks a mutating use (`mut ref` or in-place write) and always
/// requires [`CaptureMode::Mutable`]. Otherwise a `by_value` capture of an
/// affine/owned value ([`ShareClass::Move`]) moves it into one worker or
/// closure ([`CaptureMode::Move`]); copy values and immutable borrows are
/// [`CaptureMode::Shared`]. `Ty::None` has no capture mode.
pub fn capture_mode(
    defs: TypeDefs<'_>,
    ty: &Ty,
    is_mut: bool,
    by_value: bool,
) -> Option<CaptureMode> {
    if *ty == Ty::None {
        return None;
    }
    if is_mut {
        return Some(CaptureMode::Mutable);
    }
    if by_value && share_class(defs, ty) == ShareClass::Move {
        Some(CaptureMode::Move)
    } else {
        Some(CaptureMode::Shared)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diag::Span;
    use crate::hir::{EnumDef, FieldDef, StructDef, VariantDef};

    fn field(name: &str, ty: Ty) -> FieldDef {
        FieldDef {
            name: name.to_string(),
            ty,
            span: Span::new(0, 0),
            visible: true,
        }
    }

    fn struct_def(name: &str, type_params: &[&str], fields: Vec<FieldDef>) -> StructDef {
        StructDef {
            name: name.to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: type_params.iter().map(|p| p.to_string()).collect(),
            type_param_bounds: vec![Vec::new(); type_params.len()],
            fields,
        }
    }

    fn enum_def(name: &str, variants: &[(&str, Vec<Ty>)]) -> EnumDef {
        EnumDef {
            name: name.to_string(),
            module: "main".to_string(),
            visible: true,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            variants: variants
                .iter()
                .map(|(name, fields)| VariantDef {
                    name: name.to_string(),
                    fields: fields.clone(),
                    span: Span::new(0, 0),
                })
                .collect(),
        }
    }

    #[test]
    fn share_classifies_copy_and_affine_types() {
        let structs = vec![
            struct_def(
                "Point",
                &[],
                vec![field("x", Ty::Int), field("y", Ty::Bool)],
            ),
            struct_def("Label", &[], vec![field("text", Ty::Str)]),
            struct_def(
                "Mixed",
                &[],
                vec![
                    field("p", Ty::Struct("Point".into())),
                    field("xs", Ty::List(Box::new(Ty::Int))),
                ],
            ),
        ];
        let enums = vec![
            enum_def("Choice", &[("A", vec![]), ("B", vec![Ty::Int, Ty::Bool])]),
            enum_def("Msg", &[("Empty", vec![]), ("Text", vec![Ty::Str])]),
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &enums,
        };
        let point = Ty::Struct("Point".into());
        let label = Ty::Struct("Label".into());
        let mixed = Ty::Struct("Mixed".into());
        let choice = Ty::Enum("Choice".into());
        let msg = Ty::Enum("Msg".into());
        for ty in [
            Ty::Int,
            Ty::Bool,
            Ty::Vector(Box::new(Ty::Bool), 4),
            point.clone(),
            choice.clone(),
            Ty::Tuple(vec![Ty::Int, point.clone()]),
            Ty::Option(Box::new(choice.clone())),
            Ty::Result(Box::new(Ty::Bool), Box::new(point.clone())),
        ] {
            assert_eq!(share_class(defs, &ty), ShareClass::Share, "{ty:?}");
            assert!(is_shareable(defs, false, &ty), "{ty:?}");
            assert!(is_shareable(defs, true, &ty), "{ty:?}");
        }
        for ty in [
            Ty::Str,
            Ty::List(Box::new(Ty::Int)),
            label.clone(),
            mixed.clone(),
            msg.clone(),
            Ty::Tuple(vec![Ty::Int, Ty::Str]),
            Ty::Option(Box::new(Ty::List(Box::new(Ty::Bool)))),
            Ty::Result(Box::new(Ty::Str), Box::new(Ty::Int)),
            Ty::Struct("Missing".into()),
            Ty::Enum("Missing".into()),
            Ty::Param("T".into()),
        ] {
            assert_eq!(share_class(defs, &ty), ShareClass::Move, "{ty:?}");
            assert!(!is_shareable(defs, false, &ty), "{ty:?}");
            assert!(is_shareable(defs, true, &ty), "{ty:?}");
        }
        assert_eq!(share_class(defs, &Ty::None), ShareClass::Move);
        assert!(!is_shareable(defs, false, &Ty::None));
        assert!(!is_shareable(defs, true, &Ty::None));
    }

    #[test]
    fn share_classifies_generic_instances_conservatively() {
        let structs = vec![struct_def(
            "Box",
            &["T"],
            vec![field("value", Ty::Param("T".into()))],
        )];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        let box_int = Ty::Generic("Box".into(), vec![Ty::Int]);
        let box_str = Ty::Generic("Box".into(), vec![Ty::Str]);
        let box_missing = Ty::Generic("Box".into(), vec![Ty::Int, Ty::Bool]);
        assert_eq!(share_class(defs, &box_int), ShareClass::Share);
        assert!(is_shareable(defs, false, &box_int));
        for ty in [box_str, box_missing] {
            assert_eq!(share_class(defs, &ty), ShareClass::Move, "{ty:?}");
            assert!(!is_shareable(defs, false, &ty), "{ty:?}");
            assert!(is_shareable(defs, true, &ty), "{ty:?}");
        }
        assert_eq!(share_class(defs, &Ty::Int), ShareClass::Share);
    }

    #[test]
    fn capture_mode_lattice_joins_to_the_strongest_mode() {
        let modes = [CaptureMode::Shared, CaptureMode::Mutable, CaptureMode::Move];
        for a in modes {
            assert_eq!(a.join(a), a);
            for b in modes {
                assert_eq!(a.join(b), b.join(a), "{a:?} {b:?}");
                assert_eq!(a.join(b), a.max(b), "{a:?} {b:?}");
            }
        }
        assert_eq!(
            CaptureMode::Shared.join(CaptureMode::Mutable),
            CaptureMode::Mutable
        );
        assert_eq!(
            CaptureMode::Mutable.join(CaptureMode::Move),
            CaptureMode::Move
        );
        assert_eq!(
            CaptureMode::Shared.join(CaptureMode::Move),
            CaptureMode::Move
        );
        assert!(CaptureMode::Shared < CaptureMode::Mutable);
        assert!(CaptureMode::Mutable < CaptureMode::Move);
    }

    #[test]
    fn capture_mode_selects_shared_mutable_and_move_uses() {
        let structs = vec![
            struct_def("Point", &[], vec![field("x", Ty::Int)]),
            struct_def("Label", &[], vec![field("text", Ty::Str)]),
        ];
        let defs = TypeDefs {
            structs: &structs,
            enums: &[],
        };
        let point = Ty::Struct("Point".into());
        let label = Ty::Struct("Label".into());
        for ty in [Ty::Int, Ty::Bool, point, Ty::Vector(Box::new(Ty::Bool), 2)] {
            assert_eq!(
                capture_mode(defs, &ty, false, false),
                Some(CaptureMode::Shared),
                "{ty:?}"
            );
            assert_eq!(
                capture_mode(defs, &ty, false, true),
                Some(CaptureMode::Shared),
                "{ty:?}"
            );
            assert_eq!(
                capture_mode(defs, &ty, true, false),
                Some(CaptureMode::Mutable),
                "{ty:?}"
            );
            assert_eq!(
                capture_mode(defs, &ty, true, true),
                Some(CaptureMode::Mutable),
                "{ty:?}"
            );
        }
        for ty in [
            Ty::Str,
            Ty::List(Box::new(Ty::Int)),
            label.clone(),
            Ty::Option(Box::new(Ty::Str)),
        ] {
            assert_eq!(
                capture_mode(defs, &ty, false, false),
                Some(CaptureMode::Shared),
                "{ty:?}"
            );
            assert_eq!(
                capture_mode(defs, &ty, false, true),
                Some(CaptureMode::Move),
                "{ty:?}"
            );
            assert_eq!(
                capture_mode(defs, &ty, true, false),
                Some(CaptureMode::Mutable),
                "{ty:?}"
            );
            assert_eq!(
                capture_mode(defs, &ty, true, true),
                Some(CaptureMode::Mutable),
                "{ty:?}"
            );
        }
        assert_eq!(capture_mode(defs, &Ty::None, false, false), None);
        assert_eq!(capture_mode(defs, &Ty::None, true, true), None);
        assert_eq!(
            CaptureMode::Shared.join(CaptureMode::Mutable),
            capture_mode(defs, &Ty::Str, true, false).unwrap()
        );
    }
}
