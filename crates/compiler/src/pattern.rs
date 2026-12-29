//! Standalone pattern reachability/exhaustiveness matrix analysis (D383).
//!
//! This module is independent of AST/HIR and lowering: callers supply a small
//! [`PatternTypes`] view for their type representation. Patterns are
//! normalized to wildcards and constructors; finite constructor signatures
//! (booleans, tuples, enums) are analyzed completely, while infinite scalar
//! signatures (`Int`/`Str`) rely on wildcard/default rows. [`witness`] returns
//! a deterministic uncovered pattern for diagnostics.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ctor {
    Tuple(usize),
    Bool(bool),
    Int(i64),
    Str(String),
    /// Variant constructor index for a closed enum type.
    Enum(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pat {
    Wild,
    Ctor(Ctor, Vec<Pat>),
}

pub trait PatternTypes {
    type Ty: Clone;
    /// All constructors of a finite closed type, or `None` for an infinite
    /// type (for example `Int`/`Str`).
    fn all_ctors(&self, ty: &Self::Ty) -> Option<Vec<Ctor>>;
    /// Field types of `ctor` when applied to a value of type `ty`.
    fn field_types(&self, ctor: &Ctor, ty: &Self::Ty) -> Vec<Self::Ty>;
}

fn specialize(matrix: &[Vec<Pat>], ctor: &Ctor, arity: usize) -> Vec<Vec<Pat>> {
    let mut out = Vec::new();
    for row in matrix {
        match &row[0] {
            Pat::Wild => {
                let mut next = vec![Pat::Wild; arity];
                next.extend_from_slice(&row[1..]);
                out.push(next);
            }
            Pat::Ctor(head, subs) if head == ctor => {
                let mut next = subs.clone();
                next.extend_from_slice(&row[1..]);
                out.push(next);
            }
            Pat::Ctor(..) => {}
        }
    }
    out
}

/// Maranget-style usefulness test: returns true when `vector` matches at
/// least one value not covered by any row of `matrix`.
pub fn is_useful<P: PatternTypes>(
    space: &P,
    matrix: &[Vec<Pat>],
    vector: &[Pat],
    types: &[P::Ty],
) -> bool {
    if vector.is_empty() {
        return matrix.is_empty();
    }
    let ty = &types[0];
    match &vector[0] {
        Pat::Ctor(ctor, subs) => {
            let fields = space.field_types(ctor, ty);
            let spec = specialize(matrix, ctor, fields.len());
            let mut next_types = fields;
            next_types.extend_from_slice(&types[1..]);
            let mut next_vec = subs.clone();
            next_vec.extend_from_slice(&vector[1..]);
            is_useful(space, &spec, &next_vec, &next_types)
        }
        Pat::Wild => {
            let all = space.all_ctors(ty);
            let present: Vec<Ctor> = matrix
                .iter()
                .filter_map(|row| match &row[0] {
                    Pat::Ctor(ctor, _) => Some(ctor.clone()),
                    Pat::Wild => None,
                })
                .collect();
            let complete = match &all {
                Some(all) => all.iter().all(|ctor| present.iter().any(|p| p == ctor)),
                None => false,
            };
            if complete {
                for ctor in all.expect("complete signature has constructors") {
                    let fields = space.field_types(&ctor, ty);
                    let arity = fields.len();
                    let spec = specialize(matrix, &ctor, arity);
                    let mut next_types = fields;
                    next_types.extend_from_slice(&types[1..]);
                    let mut next_vec = vec![Pat::Wild; arity];
                    next_vec.extend_from_slice(&vector[1..]);
                    if is_useful(space, &spec, &next_vec, &next_types) {
                        return true;
                    }
                }
                false
            } else {
                let default: Vec<Vec<Pat>> = matrix
                    .iter()
                    .filter_map(|row| match &row[0] {
                        Pat::Wild => Some(row[1..].to_vec()),
                        Pat::Ctor(..) => None,
                    })
                    .collect();
                is_useful(space, &default, &vector[1..], &types[1..])
            }
        }
    }
}

/// Return a deterministic uncovered pattern for the remaining space, or
/// `None` when `matrix` is exhaustive.
pub fn witness<P: PatternTypes>(
    space: &P,
    matrix: &[Vec<Pat>],
    types: &[P::Ty],
) -> Option<Vec<Pat>> {
    if types.is_empty() {
        return matrix.is_empty().then(Vec::new);
    }
    let ty = &types[0];
    if let Some(all) = space.all_ctors(ty) {
        for ctor in all {
            let fields = space.field_types(&ctor, ty);
            let spec = specialize(matrix, &ctor, fields.len());
            let mut next_types = fields.clone();
            next_types.extend_from_slice(&types[1..]);
            if let Some(rest) = witness(space, &spec, &next_types) {
                let (sub, tail) = rest.split_at(fields.len());
                let mut out = vec![Pat::Ctor(ctor, sub.to_vec())];
                out.extend_from_slice(tail);
                return Some(out);
            }
        }
        None
    } else {
        let default: Vec<Vec<Pat>> = matrix
            .iter()
            .filter_map(|row| match &row[0] {
                Pat::Wild => Some(row[1..].to_vec()),
                Pat::Ctor(..) => None,
            })
            .collect();
        let rest = witness(space, &default, &types[1..])?;
        let mut out = vec![Pat::Wild];
        out.extend(rest);
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum TestTy {
        Bool,
        Int,
        Tuple(Vec<TestTy>),
        Enum(Vec<Vec<TestTy>>),
    }

    struct TestSpace;

    impl PatternTypes for TestSpace {
        type Ty = TestTy;

        fn all_ctors(&self, ty: &TestTy) -> Option<Vec<Ctor>> {
            match ty {
                TestTy::Bool => Some(vec![Ctor::Bool(true), Ctor::Bool(false)]),
                TestTy::Int => None,
                TestTy::Tuple(elems) => Some(vec![Ctor::Tuple(elems.len())]),
                TestTy::Enum(variants) => {
                    Some((0..variants.len() as u32).map(Ctor::Enum).collect())
                }
            }
        }

        fn field_types(&self, ctor: &Ctor, ty: &TestTy) -> Vec<TestTy> {
            match (ctor, ty) {
                (Ctor::Tuple(_), TestTy::Tuple(elems)) => elems.clone(),
                (Ctor::Enum(index), TestTy::Enum(variants)) => {
                    variants.get(*index as usize).cloned().unwrap_or_default()
                }
                _ => Vec::new(),
            }
        }
    }

    fn row(pat: Pat) -> Vec<Pat> {
        vec![pat]
    }

    #[test]
    fn bool_matrix_reports_exhaustiveness_and_witness() {
        let space = TestSpace;
        let bool_ty = TestTy::Bool;
        let covered = [row(Pat::Ctor(Ctor::Bool(true), vec![]))];
        assert!(is_useful(
            &space,
            &covered,
            &[Pat::Wild],
            &[bool_ty.clone()]
        ));
        let missing = witness(&space, &covered, &[bool_ty.clone()]).expect("missing value");
        assert_eq!(missing, vec![Pat::Ctor(Ctor::Bool(false), vec![])]);

        let exhaustive = [
            row(Pat::Ctor(Ctor::Bool(true), vec![])),
            row(Pat::Ctor(Ctor::Bool(false), vec![])),
        ];
        assert!(!is_useful(
            &space,
            &exhaustive,
            &[Pat::Wild],
            &[bool_ty.clone()]
        ));
        assert_eq!(witness(&space, &exhaustive, &[bool_ty.clone()]), None);
    }

    #[test]
    fn tuple_matrix_finds_specific_missing_row() {
        let space = TestSpace;
        let ty = TestTy::Tuple(vec![TestTy::Int, TestTy::Bool]);
        let matrix = [
            vec![Pat::Ctor(
                Ctor::Tuple(2),
                vec![
                    Pat::Ctor(Ctor::Int(1), vec![]),
                    Pat::Ctor(Ctor::Bool(true), vec![]),
                ],
            )],
            vec![Pat::Ctor(
                Ctor::Tuple(2),
                vec![
                    Pat::Ctor(Ctor::Int(1), vec![]),
                    Pat::Ctor(Ctor::Bool(false), vec![]),
                ],
            )],
        ];
        let missing = witness(&space, &matrix, &[ty.clone()]).expect("missing tuple row");
        assert_eq!(
            missing,
            vec![Pat::Ctor(
                Ctor::Tuple(2),
                vec![Pat::Wild, Pat::Ctor(Ctor::Bool(true), vec![])]
            )]
        );
        assert!(is_useful(&space, &matrix, &[Pat::Wild], &[ty]));
    }

    #[test]
    fn enum_matrix_handles_variant_fields_and_missing_variant() {
        let space = TestSpace;
        let ty = TestTy::Enum(vec![vec![TestTy::Int], vec![]]);
        let matrix = [row(Pat::Ctor(
            Ctor::Enum(0),
            vec![Pat::Ctor(Ctor::Int(0), vec![])],
        ))];
        let missing = witness(&space, &matrix, &[ty.clone()]).expect("missing variant");
        assert_eq!(missing, vec![Pat::Ctor(Ctor::Enum(0), vec![Pat::Wild])]);

        let matrix = [row(Pat::Ctor(Ctor::Enum(0), vec![Pat::Wild]))];
        let missing = witness(&space, &matrix, &[ty.clone()]).expect("missing second variant");
        assert_eq!(missing, vec![Pat::Ctor(Ctor::Enum(1), vec![])]);
        assert!(is_useful(&space, &matrix, &[Pat::Wild], &[ty]));
    }

    #[test]
    fn infinite_scalar_requires_wild_and_witnesses_wild() {
        let space = TestSpace;
        let ty = TestTy::Int;
        let matrix = [row(Pat::Ctor(Ctor::Int(1), vec![]))];
        assert!(is_useful(&space, &matrix, &[Pat::Wild], &[ty.clone()]));
        assert_eq!(
            witness(&space, &matrix, &[ty.clone()]),
            Some(vec![Pat::Wild])
        );
        assert!(!is_useful(
            &space,
            &[row(Pat::Wild)],
            &[Pat::Ctor(Ctor::Int(42), vec![])],
            &[ty.clone()]
        ));
        assert_eq!(witness(&space, &[row(Pat::Wild)], &[ty]), None);
    }
}
