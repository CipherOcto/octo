//! Shared type-layout and function-ABI descriptors for all backends (D377).
//!
//! Layout is decided once here from HIR/MIR type shapes into deterministic
//! qword slots: payload widths, struct/tuple/enum field offsets, affine
//! ownership flags, list element strides, and function return passing
//! (`Direct` vs `Sret`). Backends consume these descriptors instead of
//! growing local shape rules. Byte sizes remain eight-byte qword based to
//! match the current owned x86-64 SysV model and shared C-ABI wrappers.

use crate::hir::Ty;
use crate::mir;

/// Largest aggregate width representable by a signed 32-bit frame/stack
/// displacement (D379). Layouts above this limit are rejected as
/// unrepresentable; all smaller widths are computed per type and per
/// function instead of using a fixed inline stride.
pub(crate) const MAX_LAYOUT_QWORDS: usize = (i32::MAX as usize) / 8;

/// How a function return crosses the backend ABI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AbiPassing {
    Direct,
    Indirect,
}

/// Shared function-ABI return descriptor. The same descriptor drives owned
/// validation/codegen and is the contract future ABI expansion consults.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FnAbi {
    pub(crate) ret_ok: bool,
    pub(crate) ret_qwords: Option<usize>,
    pub(crate) ret_passing: AbiPassing,
}

/// True when the return type has a legal backend representation.
pub(crate) fn return_ok(program: &mir::Program, ty: &Ty) -> bool {
    match ty {
        Ty::Struct(name) => struct_layout(program, name).is_some(),
        Ty::Enum(_) | Ty::Option(_) | Ty::Result(_, _) => enum_info_ty(program, ty).is_some(),
        _ => true,
    }
}

/// True when an aggregate return crosses indirectly (hidden `sret` pointer):
/// structs over three qwords and enum-shaped values over four qwords.
pub(crate) fn return_uses_sret(program: &mir::Program, ty: &Ty) -> bool {
    match ty {
        Ty::Struct(name) => struct_layout(program, name).is_some_and(|layout| layout.qwords > 3),
        Ty::Enum(_) | Ty::Option(_) | Ty::Result(_, _) => {
            enum_info_ty(program, ty).is_some_and(|info| info.qwords > 4)
        }
        _ => false,
    }
}

/// Build the shared function-ABI descriptor for a return type.
pub(crate) fn fn_abi(program: &mir::Program, ret_ty: &Ty) -> FnAbi {
    FnAbi {
        ret_ok: return_ok(program, ret_ty),
        ret_qwords: payload_qwords(program, ret_ty),
        ret_passing: if return_uses_sret(program, ret_ty) {
            AbiPassing::Indirect
        } else {
            AbiPassing::Direct
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StructLayout {
    /// Field type and its qword offset within the struct payload.
    pub(crate) fields: Vec<(Ty, usize)>,
    pub(crate) qwords: usize,
    pub(crate) affine: bool,
}

pub(crate) fn payload_qwords(program: &mir::Program, ty: &Ty) -> Option<usize> {
    match ty {
        Ty::Int | Ty::Bool | Ty::None => Some(1),
        Ty::Str => Some(3),
        Ty::List(_) if list_ty_value_ok(program, ty) => Some(2),
        Ty::Vector(..) if vector_parts(ty).is_some() => {
            let (_, lanes) = vector_parts(ty)?;
            let lanes = lanes as usize;
            (lanes <= MAX_LAYOUT_QWORDS).then_some(lanes)
        }
        Ty::Struct(name) => struct_layout(program, name).map(|layout| layout.qwords),
        Ty::Tuple(_) => tuple_qwords(program, ty),
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            enum_info_ty(program, ty).map(|info| info.qwords)
        }
        _ => None,
    }
}

pub(crate) fn vector_parts(ty: &Ty) -> Option<(Ty, u32)> {
    match ty {
        Ty::Vector(elem, lanes) if *lanes > 0 && matches!(elem.as_ref(), Ty::Int | Ty::Bool) => {
            Some((*elem.clone(), *lanes))
        }
        _ => None,
    }
}

/// Nested list elements (D316, D321, D323, D325, D338, D339): a list whose
/// element chain terminates in `Int`, `Bool`, `Str`, a struct leaf, or an
/// enum-shaped leaf (`Option`/`Result`/user enum, including nested affine
/// options and option/result list payloads). Each nesting level stores
/// two-qword `{ptr, len}` list values inline (or the enum-derived row at the
/// leaf) and owns every nested buffer recursively.
pub(crate) fn nested_list_shape(ty: &Ty) -> bool {
    match ty {
        Ty::List(inner) => match inner.as_ref() {
            Ty::Int
            | Ty::Bool
            | Ty::Str
            | Ty::Struct(_)
            | Ty::Option(_)
            | Ty::Result(_, _)
            | Ty::Enum(_)
            | Ty::Tuple(_) => true,
            v @ Ty::Vector(..) if vector_parts(v).is_some() => true,
            Ty::List(_) => nested_list_shape(inner),
            _ => false,
        },
        _ => false,
    }
}

pub(crate) fn struct_list_leaf_ok(program: &mir::Program, name: &str) -> bool {
    struct_layout(program, name)
        .map(|layout| !layout.affine || struct_clone_supported(program, name))
        .unwrap_or(false)
}

pub(crate) fn nested_list_ty_value_ok(program: &mir::Program, ty: &Ty) -> bool {
    match ty {
        Ty::List(inner) => match inner.as_ref() {
            Ty::Int | Ty::Bool | Ty::Str => true,
            Ty::Struct(name) => struct_list_leaf_ok(program, name),
            elem @ (Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_)) => {
                enum_info_ty(program, elem).is_some()
            }
            Ty::Tuple(_) => tuple_layout(program, inner.as_ref()).is_some(),
            v @ Ty::Vector(..) if vector_parts(v).is_some() => true,
            Ty::List(_) => nested_list_ty_value_ok(program, inner),
            _ => false,
        },
        _ => false,
    }
}

pub(crate) fn list_elem_ty(ty: &Ty) -> Option<Ty> {
    match ty {
        Ty::List(inner)
            if matches!(
                **inner,
                Ty::Int
                    | Ty::Bool
                    | Ty::Str
                    | Ty::Struct(_)
                    | Ty::Option(_)
                    | Ty::Result(_, _)
                    | Ty::Enum(_)
                    | Ty::Tuple(_)
            ) || vector_parts(inner).is_some()
                || nested_list_shape(inner) =>
        {
            Some((**inner).clone())
        }
        _ => None,
    }
}

pub(crate) fn list_ty(ty: &Ty) -> bool {
    list_elem_ty(ty).is_some()
}

pub(crate) fn list_ty_value_ok(program: &mir::Program, ty: &Ty) -> bool {
    match list_elem_ty(ty) {
        Some(Ty::Struct(name)) => struct_list_leaf_ok(program, &name),
        Some(elem @ Ty::Tuple(_)) => tuple_layout(program, &elem).is_some(),
        Some(Ty::List(_)) => nested_list_ty_value_ok(program, ty),
        Some(elem @ (Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_))) => {
            // D319/D320: enum-shaped elements cross as inline qword rows;
            // affine enum elements are deep-cloned/dropped per element.
            enum_info_ty(program, &elem).is_some()
        }
        Some(_) => true,
        None => false,
    }
}

pub(crate) fn list_elem_stride_bytes(program: &mir::Program, ty: &Ty) -> Option<usize> {
    let elem = list_elem_ty(ty)?;
    match &elem {
        Ty::Int | Ty::Bool => Some(8),
        Ty::Str => Some(24),
        Ty::List(_) => Some(16),
        Ty::Vector(..) => vector_parts(&elem).map(|(_, lanes)| lanes as usize * 8),
        Ty::Struct(name) => struct_layout(program, name).map(|layout| layout.qwords * 8),
        Ty::Tuple(_) => tuple_qwords(program, &elem).map(|qwords| qwords * 8),
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            enum_info_ty(program, &elem).map(|info| info.qwords * 8)
        }
        _ => None,
    }
}

pub(crate) fn struct_layout(program: &mir::Program, name: &str) -> Option<StructLayout> {
    let def = program.structs.iter().find(|def| def.name == name)?;
    if def.fields.is_empty() {
        return None;
    }
    let mut fields = Vec::new();
    let mut offset = 0usize;
    let mut affine = false;
    for field in &def.fields {
        let qwords = payload_qwords(program, &field.ty)?;
        offset = offset.checked_add(qwords)?;
        if offset > MAX_LAYOUT_QWORDS {
            return None;
        }
        if ty_is_affine(program, &field.ty) || enum_is_affine(program, &field.ty) {
            affine = true;
        }
        fields.push((field.ty.clone(), offset - qwords));
    }
    Some(StructLayout {
        fields,
        qwords: offset,
        affine,
    })
}

pub(crate) fn struct_field_tys(program: &mir::Program, name: &str) -> Option<Vec<Ty>> {
    struct_layout(program, name).map(|layout| layout.fields.into_iter().map(|(ty, _)| ty).collect())
}

pub(crate) fn struct_is_affine(program: &mir::Program, ty: &Ty) -> bool {
    matches!(
        ty,
        Ty::Struct(name) if struct_layout(program, name).map(|layout| layout.affine).unwrap_or(false)
    )
}

pub(crate) fn struct_clone_supported(program: &mir::Program, name: &str) -> bool {
    let Some(layout) = struct_layout(program, name) else {
        return false;
    };
    layout.fields.iter().all(|(field_ty, _)| match field_ty {
        Ty::Int | Ty::Bool | Ty::None | Ty::Str => true,
        Ty::Struct(inner) => struct_clone_supported(program, inner),
        Ty::Vector(..) if vector_parts(field_ty).is_some() => true,
        Ty::List(_) => list_ty_value_ok(program, field_ty),
        Ty::Tuple(_) => tuple_layout(program, field_ty).is_some(),
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => enum_info_ty(program, field_ty).is_some(),
        _ => false,
    })
}

pub(crate) fn tuple_elem_qwords(program: &mir::Program, ty: &Ty) -> Option<usize> {
    match ty {
        Ty::Int | Ty::Bool | Ty::None => Some(1),
        Ty::Str => Some(3),
        Ty::Tuple(elems) => {
            let mut total = 0usize;
            for elem in elems {
                total = total.checked_add(tuple_elem_qwords(program, elem)?)?;
                if total > MAX_LAYOUT_QWORDS {
                    return None;
                }
            }
            if elems.len() < 2 { None } else { Some(total) }
        }
        Ty::Struct(name) => struct_layout(program, name).map(|layout| layout.qwords),
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            enum_info_ty(program, ty).map(|info| info.qwords)
        }
        Ty::List(_) if list_ty_value_ok(program, ty) => Some(2),
        Ty::Vector(..) => {
            let (_, lanes) = vector_parts(ty)?;
            (lanes as usize <= MAX_LAYOUT_QWORDS).then_some(lanes as usize)
        }
        _ => None,
    }
}

pub(crate) fn tuple_layout(program: &mir::Program, ty: &Ty) -> Option<Vec<(Ty, usize)>> {
    let Ty::Tuple(elems) = ty else {
        return None;
    };
    if elems.len() < 2 {
        return None;
    }
    let mut fields = Vec::with_capacity(elems.len());
    let mut offset = 0usize;
    for elem in elems {
        let qwords = tuple_elem_qwords(program, elem)?;
        let next = offset.checked_add(qwords)?;
        if next > MAX_LAYOUT_QWORDS {
            return None;
        }
        fields.push((elem.clone(), offset));
        offset = next;
    }
    Some(fields)
}

pub(crate) fn tuple_qwords(program: &mir::Program, ty: &Ty) -> Option<usize> {
    let layout = tuple_layout(program, ty)?;
    let (_, last) = layout.last()?;
    tuple_elem_qwords(program, &layout.last()?.0).map(|q| last + q)
}

pub(crate) fn tuple_is_affine(program: &mir::Program, ty: &Ty) -> bool {
    let Ty::Tuple(elems) = ty else {
        return false;
    };
    elems
        .iter()
        .any(|elem| ty_is_affine(program, elem) || enum_is_affine(program, elem))
}

pub(crate) fn ty_is_affine(program: &mir::Program, ty: &Ty) -> bool {
    *ty == Ty::Str || list_ty(ty) || struct_is_affine(program, ty) || tuple_is_affine(program, ty)
}

pub(crate) fn enum_is_affine(program: &mir::Program, ty: &Ty) -> bool {
    enum_info_ty(program, ty)
        .map(|info| info.affine)
        .unwrap_or(false)
}

pub(crate) fn ty_is_affine_composite(program: &mir::Program, ty: &Ty) -> bool {
    struct_is_affine(program, ty)
        || tuple_is_affine(program, ty)
        || enum_is_affine(program, ty)
        || list_ty(ty)
}

pub(crate) fn field_info(program: &mir::Program, ty: &Ty, field: usize) -> Option<(Ty, usize)> {
    match ty {
        Ty::Struct(name) => struct_layout(program, name)?.fields.get(field).cloned(),
        Ty::Tuple(_) => tuple_layout(program, ty)?.get(field).cloned(),
        _ => None,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EnumInfo {
    /// Per variant: field type and qword offset from the enum base (tag is
    /// qword 0).
    pub(crate) variants: Vec<Vec<(Ty, usize)>>,
    pub(crate) qwords: usize,
    pub(crate) affine: bool,
}

pub(crate) fn enum_field_shape(program: &mir::Program, ty: &Ty) -> Option<(usize, bool)> {
    match ty {
        Ty::Int | Ty::Bool => Some((1, false)),
        Ty::Str => Some((3, true)),
        Ty::Vector(..) if vector_parts(ty).is_some() => {
            let (_, lanes) = vector_parts(ty)?;
            Some((lanes as usize, false))
        }
        Ty::List(_) if list_ty_value_ok(program, ty) => Some((2, true)),
        Ty::Tuple(_) => {
            let qwords = tuple_qwords(program, ty)?;
            Some((qwords, tuple_is_affine(program, ty)))
        }
        Ty::Struct(name) => {
            let layout = struct_layout(program, name)?;
            Some((layout.qwords, layout.affine))
        }
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            let info = enum_info_ty(program, ty)?;
            Some((info.qwords, info.affine))
        }
        _ => None,
    }
}

pub(crate) fn enum_info_from_variants(
    program: &mir::Program,
    variants: &[Vec<Ty>],
) -> Option<EnumInfo> {
    if variants.is_empty() {
        return None;
    }
    let mut fields_by_variant = Vec::new();
    let mut qwords = 1usize;
    let mut affine = false;
    for variant in variants {
        let mut fields = Vec::with_capacity(variant.len());
        let mut offset = 1usize;
        for field_ty in variant {
            let (width, field_affine) = enum_field_shape(program, field_ty)?;
            let next = offset.checked_add(width)?;
            if next > MAX_LAYOUT_QWORDS {
                return None;
            }
            if field_affine {
                affine = true;
            }
            fields.push((field_ty.clone(), offset));
            offset = next;
        }
        qwords = qwords.max(offset);
        fields_by_variant.push(fields);
    }
    Some(EnumInfo {
        variants: fields_by_variant,
        qwords,
        affine,
    })
}

pub(crate) fn enum_info(program: &mir::Program, name: &str) -> Option<EnumInfo> {
    let def = program.enums.iter().find(|def| def.name == name)?;
    let variants: Vec<Vec<Ty>> = def
        .variants
        .iter()
        .map(|variant| variant.fields.clone())
        .collect();
    enum_info_from_variants(program, &variants)
}

pub(crate) fn enum_info_ty(program: &mir::Program, ty: &Ty) -> Option<EnumInfo> {
    match ty {
        Ty::Enum(name) => enum_info(program, name),
        Ty::Option(inner) => {
            enum_info_from_variants(program, &[vec![(**inner).clone()], Vec::new()])
        }
        Ty::Result(ok, err) => {
            enum_info_from_variants(program, &[vec![(**ok).clone()], vec![(**err).clone()]])
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(source: &str) -> mir::Program {
        crate::compile_to_mir(source, "layout_test.octo").expect("source compiles")
    }

    #[test]
    fn computes_shared_struct_tuple_enum_layouts_and_affinity() {
        let program = program(
            "struct Pair:\n    a: Int\n    b: Int\n\nenum E:\n    A\n    B(Int, Str)\n\ndef main():\n    p = Pair(1, 2)\n    e = E.B(3, \"x\" + \"\")\n    t = (1, 2)\n",
        );
        let pair = struct_layout(&program, "Pair").expect("Pair layout");
        assert_eq!(pair.qwords, 2);
        assert!(!pair.affine);
        assert_eq!(pair.fields, vec![(Ty::Int, 0), (Ty::Int, 1)]);
        let info = enum_info(&program, "E").expect("E layout");
        assert_eq!(info.qwords, 1 + 1 + 3);
        assert!(info.affine);
        assert_eq!(
            tuple_layout(&program, &Ty::Tuple(vec![Ty::Int, Ty::Str])).unwrap(),
            vec![(Ty::Int, 0), (Ty::Str, 1)]
        );
        assert_eq!(
            tuple_qwords(&program, &Ty::Tuple(vec![Ty::Int, Ty::Str])),
            Some(4)
        );
    }

    #[test]
    fn computes_list_strides_and_fn_abi_return_passing() {
        let program = program(
            "struct Small:\n    a: Int\n\nstruct Large:\n    a: Int\n    b: Int\n    c: Int\n    d: Int\n\ndef main():\n    xs = [Small(1)]\n    ys = [Large(1, 2, 3, 4)]\n",
        );
        let small = Ty::Struct("Small".into());
        let large = Ty::Struct("Large".into());
        assert_eq!(
            list_elem_stride_bytes(&program, &Ty::List(Box::new(small.clone()))),
            Some(8)
        );
        assert_eq!(
            list_elem_stride_bytes(&program, &Ty::List(Box::new(large.clone()))),
            Some(32)
        );
        assert_eq!(
            list_elem_stride_bytes(&program, &Ty::List(Box::new(Ty::Str))),
            Some(24)
        );
        let small_abi = fn_abi(&program, &small);
        assert!(small_abi.ret_ok);
        assert_eq!(small_abi.ret_qwords, Some(1));
        assert_eq!(small_abi.ret_passing, AbiPassing::Direct);
        let large_abi = fn_abi(&program, &large);
        assert!(large_abi.ret_ok);
        assert_eq!(large_abi.ret_qwords, Some(4));
        assert_eq!(large_abi.ret_passing, AbiPassing::Indirect);
        assert_eq!(fn_abi(&program, &Ty::Int).ret_passing, AbiPassing::Direct);
    }

    #[test]
    fn computes_wide_layouts_beyond_legacy_inline_cap() {
        let fields: Vec<String> = (0..36).map(|i| format!("    f{i}: Int")).collect();
        let ctor: Vec<String> = (0..36).map(|i| i.to_string()).collect();
        let source = format!(
            "struct Wide:\n{}\n\nenum Big:\n    Small\n    Huge(Wide)\n\ndef main():\n    w = Wide({})\n    b = Big.Huge(w.clone())\n    t = (w.clone(), 1)\n",
            fields.join("\n"),
            ctor.join(", ")
        );
        let program = program(&source);
        let wide = struct_layout(&program, "Wide").expect("wide struct layout");
        assert_eq!(wide.qwords, 36);
        let big = enum_info(&program, "Big").expect("wide enum layout");
        assert_eq!(big.qwords, 37);
        let tuple_ty = Ty::Tuple(vec![Ty::Struct("Wide".into()), Ty::Int]);
        assert_eq!(tuple_qwords(&program, &tuple_ty), Some(37));
        let abi = fn_abi(&program, &Ty::Struct("Wide".into()));
        assert!(abi.ret_ok);
        assert_eq!(abi.ret_qwords, Some(36));
        assert_eq!(abi.ret_passing, AbiPassing::Indirect);
        assert_eq!(
            list_elem_stride_bytes(&program, &Ty::List(Box::new(Ty::Struct("Wide".into())))),
            Some(36 * 8)
        );
    }

    #[test]
    fn layout_and_abi_descriptors_are_deterministic() {
        let program = program("struct S:\n    x: Str\n\ndef main():\n    s = S(\"a\" + \"\")\n");
        let first = fn_abi(&program, &Ty::Struct("S".into()));
        let second = fn_abi(&program, &Ty::Struct("S".into()));
        assert_eq!(first, second);
        assert_eq!(first.ret_qwords, Some(3));
        assert_eq!(first.ret_passing, AbiPassing::Direct);
    }
}
