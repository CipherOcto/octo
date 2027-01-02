//! M2 name resolution, type checking, and lowering from AST to typed HIR.
//!
//! Scoping rules:
//! - Top-level functions, structs, enums, constants, and prelude
//!   type/constructor names share one namespace and must be unique per module;
//!   user type names stay program-global.
//! - Pure compile-time constants (D113) are evaluated and type-checked before
//!   function bodies; references to them are substituted with literal values.
//! - Functions are resolved in two passes so calls may precede definitions
//!   and recursion works.
//! - Parameters require type annotations; an omitted return annotation means
//!   `None`. `ref T` / `mut ref T` are allowed only on parameters.
//! - Local bindings are declared by their first assignment (optionally with
//!   `name: Type = expr`) and are mutable by default. Assigning a visible
//!   outer variable reassigns it; local shadowing is not allowed (loop
//!   variables and match bindings introduce fresh bindings in their own
//!   scopes).
//! - `match` patterns are checked for variant validity and exhaustiveness.
//! - A non-`None` function must return on every path; exhaustive `match` arms
//!   count when all arms return, loops do not.

use std::collections::{HashMap, HashSet};

use crate::abi::{
    is_c_abi_affine_struct_type, is_c_abi_affine_tuple_type, is_c_abi_affine_user_enum_type,
    is_c_abi_scalar_struct_type, is_c_abi_scalar_tuple_type, is_c_abi_scalar_tuple_type_with_defs,
    is_c_abi_scalar_user_enum_type, is_c_abi_scalar_vector_type, is_c_abi_struct_payload_type,
    is_c_abi_type, is_c_abi_user_enum_list_payload_type, is_c_abi_user_enum_payload_type,
    is_rust_abi_ret_type, is_rust_abi_type,
};
use crate::ast::{
    self, BinOp as AstBinOp, Expr, Program, Stmt, TypeAnn, TypeAnnKind, UnaryOp as AstUnaryOp,
};
use crate::diag::{Code, Diagnostic, Span};
use crate::hir::{
    self, BinOp, Callee, ExternId, FunctionId, LocalId, LocalKind, Ty, TypeDefs, UnaryOp,
};
use crate::mono::{monomorphize, unify_pattern};
use crate::pattern::{self, Ctor as PatCtor, Pat, PatternTypes};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamMode {
    Value,
    Ref,
    MutRef,
}

#[derive(Clone)]
struct ParamSig {
    name: String,
    ty: Ty,
    mode: ParamMode,
    span: Span,
}

#[derive(Clone)]
struct FuncSig {
    name: String,
    params: Vec<ParamSig>,
    ret_ty: Ty,
    type_params: Vec<String>,
    name_span: Span,
    ret_span: Option<Span>,
}

/// True when every user enum mentioned inside a C-ABI type satisfies its
/// profile: standalone and list-element user enums accept the D343/D344/D418
/// scalar profile (every variant field `Int`/`Bool`, nested scalar user
/// struct, scalar structural tuple, or fixed-width scalar vector, any arity)
/// or the D346/D347/D431/D437/D441/D442 affine profile (each field `Str`, an
/// admissible scalar user-struct field, a nested affine user struct or
/// affine-payload user enum, or an affine structural tuple per variant with
/// at least one `Str` leaf), and standalone and list-row
/// `Option`/`Result` payloads accept scalar enums of any width or affine
/// enums (D419, D429). Keys off the shared classification checks so the
/// resolver, LLVM emitter, and owned backend agree.
fn c_abi_user_enums_ok(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    match ty {
        Ty::Enum(_) => {
            is_c_abi_scalar_user_enum_type(ty, defs) || is_c_abi_affine_user_enum_type(ty, defs)
        }
        Ty::Struct(_) => {
            is_c_abi_scalar_struct_type(ty, defs) || is_c_abi_affine_struct_type(ty, defs)
        }
        Ty::List(inner) => c_abi_list_elem_enums_ok(inner, defs),
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Enum(_) => is_c_abi_user_enum_payload_type(inner, defs),
            Ty::Struct(_) => is_c_abi_struct_payload_type(inner, defs),
            _ => c_abi_user_enums_ok(inner, defs),
        },
        Ty::Result(ok, err) => {
            let ok_ok = match ok.as_ref() {
                Ty::Enum(_) => is_c_abi_user_enum_payload_type(ok, defs),
                Ty::Struct(_) => is_c_abi_struct_payload_type(ok, defs),
                _ => c_abi_user_enums_ok(ok, defs),
            };
            let err_ok = match err.as_ref() {
                Ty::Enum(_) => is_c_abi_user_enum_payload_type(err, defs),
                Ty::Struct(_) => is_c_abi_struct_payload_type(err, defs),
                _ => c_abi_user_enums_ok(err, defs),
            };
            ok_ok && err_ok
        }
        _ => true,
    }
}

/// True when every user enum inside a C-ABI list element position (including
/// nested lists and `Option[List[...]]` elements) has a supported scalar or
/// affine profile.
fn c_abi_list_elem_enums_ok(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    match ty {
        Ty::Enum(_) => {
            is_c_abi_scalar_user_enum_type(ty, defs) || is_c_abi_affine_user_enum_type(ty, defs)
        }
        Ty::Struct(_) => {
            is_c_abi_scalar_struct_type(ty, defs) || is_c_abi_affine_struct_type(ty, defs)
        }
        Ty::List(inner) => c_abi_list_elem_enums_ok(inner, defs),
        Ty::Option(inner) => match inner.as_ref() {
            Ty::Enum(_) => is_c_abi_user_enum_list_payload_type(inner, defs),
            Ty::Struct(_) => is_c_abi_struct_payload_type(inner, defs),
            _ => c_abi_list_elem_enums_ok(inner, defs),
        },
        Ty::Result(ok, err) => {
            let ok_ok = match ok.as_ref() {
                Ty::Enum(_) => is_c_abi_user_enum_list_payload_type(ok, defs),
                Ty::Struct(_) => is_c_abi_struct_payload_type(ok, defs),
                _ => c_abi_list_elem_enums_ok(ok, defs),
            };
            let err_ok = match err.as_ref() {
                Ty::Enum(_) => is_c_abi_user_enum_list_payload_type(err, defs),
                Ty::Struct(_) => is_c_abi_struct_payload_type(err, defs),
                _ => c_abi_list_elem_enums_ok(err, defs),
            };
            ok_ok && err_ok
        }
        _ => true,
    }
}

/// True when every affine structural tuple mentioned inside a C-ABI type
/// has only admissible elements (D439, D441, D443, D444): `Int`, `Bool`,
/// `Str`, an eligible scalar or affine user struct, a scalar- or
/// affine-payload user enum, a fixed-width scalar vector, or a nested scalar
/// or affine structural tuple with the same element profile and at least one
/// real `Str` leaf recursively. Lists and `Option`/`Result` tuple elements
/// remain rejected; nested affine user structs, affine-payload user enums,
/// and scalar-payload user enums are recursed through their fields and
/// variant fields (D442).
fn c_abi_tuple_profiles_ok(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    match ty {
        Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, defs) => {
            c_abi_affine_tuple_elements_ok(ty, defs)
        }
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type(ty) => {
            is_c_abi_scalar_tuple_type_with_defs(ty, defs)
        }
        Ty::Struct(name) if is_c_abi_affine_struct_type(ty, defs) => {
            defs.struct_def(name).is_some_and(|def| {
                def.fields
                    .iter()
                    .all(|field| c_abi_tuple_profiles_ok(&field.ty, defs))
            })
        }
        Ty::Enum(name) if is_c_abi_affine_user_enum_type(ty, defs) => {
            defs.enum_def(name).is_some_and(|def| {
                def.variants.iter().all(|variant| {
                    variant
                        .fields
                        .iter()
                        .all(|field| c_abi_tuple_profiles_ok(field, defs))
                })
            })
        }
        Ty::List(inner) | Ty::Option(inner) => c_abi_tuple_profiles_ok(inner, defs),
        Ty::Result(ok, err) => {
            c_abi_tuple_profiles_ok(ok, defs) && c_abi_tuple_profiles_ok(err, defs)
        }
        Ty::Tuple(_) => false,
        _ => true,
    }
}

/// True when every element of a structural affine tuple satisfies the
/// D439/D443/D444 profile and the tuple carries at least one real `Str` leaf
/// recursively.
fn c_abi_affine_tuple_elements_ok(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    let Ty::Tuple(elems) = ty else {
        return true;
    };
    elems.iter().all(|elem| match elem {
        Ty::Int | Ty::Bool | Ty::Str => true,
        Ty::Struct(_) => {
            is_c_abi_scalar_struct_type(elem, defs) || is_c_abi_affine_struct_type(elem, defs)
        }
        Ty::Enum(_) => {
            is_c_abi_affine_user_enum_type(elem, defs) || is_c_abi_scalar_user_enum_type(elem, defs)
        }
        Ty::Vector(..) => is_c_abi_scalar_vector_type(elem),
        Ty::Tuple(_) => {
            is_c_abi_scalar_tuple_type_with_defs(elem, defs)
                || (is_c_abi_affine_tuple_type(elem, defs)
                    && c_abi_affine_tuple_elements_ok(elem, defs))
        }
        _ => false,
    }) && crate::abi::c_abi_tuple_c_words(ty, defs).is_some()
}

/// True when a C-ABI export/extern signature type is supported: either a
/// syntactic C-ABI shape (lists/options/results), a standalone scalar- or
/// affine-payload user enum (D344/D347), a standalone scalar-field user
/// struct (D353, D416), or a standalone/list-element scalar structural
/// tuple with `Int`/`Bool`, scalar vector, nested scalar tuple, or scalar
/// user struct elements flattened into C words (D349/D350, D417, D423,
/// D445, D446), with every nested user enum and affine
/// user struct satisfying its profile, affine user structs and affine-payload
/// user enums allowed as fields of each other (D442), and every affine
/// structural tuple element satisfying the D439 scalar-aggregate profile.
fn c_abi_signature_type_ok(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    (is_c_abi_type(ty)
        || is_c_abi_scalar_user_enum_type(ty, defs)
        || is_c_abi_affine_user_enum_type(ty, defs)
        || is_c_abi_scalar_struct_type(ty, defs)
        || is_c_abi_affine_struct_type(ty, defs))
        && c_abi_user_enums_ok(ty, defs)
        && c_abi_tuple_profiles_ok(ty, defs)
}

struct ExternSig {
    params: Vec<ParamSig>,
    ret_ty: Ty,
}

/// Rust keywords that cannot be used as generated crate item names.
fn is_rust_keyword(name: &str) -> bool {
    matches!(
        name,
        "as" | "async"
            | "await"
            | "break"
            | "const"
            | "continue"
            | "crate"
            | "dyn"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
    )
}

/// One direct import edge from a module to another loaded module (D109).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleImport {
    pub module: String,
    /// Optional qualifier alias from `import ... as alias` (D131).
    pub alias: Option<String>,
    /// Declared as `pub import`, re-exporting the target's public names (D132).
    pub visible: bool,
    pub span: Span,
}

/// One loaded source module handed to [`resolve_modules`] (D109).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleInput {
    pub name: String,
    pub source: u32,
    pub is_entry: bool,
    pub program: Program,
    pub imports: Vec<ModuleImport>,
}

/// Resolve a single-module program (used by compiler unit tests and the
/// interpreter's direct AST pipeline).
pub fn resolve(program: &Program, sources: &[String]) -> Result<hir::Program, Vec<Diagnostic>> {
    let modules = vec![ModuleInput {
        name: "main".to_string(),
        source: 0,
        is_entry: true,
        program: program.clone(),
        imports: Vec::new(),
    }];
    resolve_modules(&modules, sources)
}

fn insert_imported_name(
    visible_names: &mut [HashMap<String, VisKind>],
    module_idx: usize,
    name: &str,
    kind: VisKind,
    imported_module: &str,
    import_span: Span,
    diags: &mut Vec<Diagnostic>,
) {
    if let Some(existing) = visible_names[module_idx].get(name) {
        if *existing == kind {
            return;
        }
        diags.push(
            Diagnostic::new(
                Code::Import,
                import_span,
                format!(
                    "imported name `{name}` from module `{imported_module}` conflicts with another declaration"
                ),
            )
            .with_hint("rename the declaration or avoid importing both names"),
        );
        return;
    }
    visible_names[module_idx].insert(name.to_string(), kind);
}

fn validate_type_params(
    type_params: &[ast::TypeParam],
    reserved: &HashSet<&str>,
    type_info: &HashMap<String, TypeInfo>,
    diags: &mut Vec<Diagnostic>,
) -> bool {
    let mut seen = HashSet::new();
    let mut ok = true;
    for tp in type_params {
        if !seen.insert(tp.name.clone()) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    tp.span,
                    format!("duplicate type parameter `{}`", tp.name),
                )
                .with_hint("type parameter names must be unique within a declaration"),
            );
            ok = false;
        } else if reserved.contains(tp.name.as_str()) || type_info.contains_key(&tp.name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    tp.span,
                    format!(
                        "type parameter `{}` conflicts with a built-in or user type name",
                        tp.name
                    ),
                )
                .with_hint("rename the type parameter"),
            );
            ok = false;
        }
    }
    ok
}

fn validate_type_param_bounds(
    type_params: &[ast::TypeParam],
    traits: &HashSet<String>,
    diags: &mut Vec<Diagnostic>,
) -> bool {
    let mut ok = true;
    for tp in type_params {
        let mut seen = HashSet::new();
        for bound in &tp.bounds {
            if !seen.insert(bound.name.clone()) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        bound.span,
                        format!(
                            "duplicate trait bound `{}` on type parameter `{}`",
                            bound.name, tp.name
                        ),
                    )
                    .with_hint("list each trait bound once"),
                );
                ok = false;
            } else if !traits.contains(&bound.name) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        bound.span,
                        format!(
                            "unknown trait `{}` in bound for type parameter `{}`",
                            bound.name, tp.name
                        ),
                    )
                    .with_hint("declare the trait in this module or import its module"),
                );
                ok = false;
            }
        }
    }
    ok
}

fn receiver_matches_owner(ty: &Ty, owner: &str) -> bool {
    match ty {
        Ty::Struct(name) | Ty::Enum(name) | Ty::Generic(name, _) => name == owner,
        _ => false,
    }
}

fn exposed_private_type(ty: &Ty, type_info: &HashMap<String, TypeInfo>) -> Option<String> {
    match ty {
        Ty::Struct(name) | Ty::Enum(name) => type_info
            .get(name)
            .filter(|info| !info.public)
            .map(|_| name.clone()),
        Ty::List(inner) | Ty::Option(inner) | Ty::Vector(inner, _) => {
            exposed_private_type(inner, type_info)
        }
        Ty::Result(ok, err) => {
            exposed_private_type(ok, type_info).or_else(|| exposed_private_type(err, type_info))
        }
        Ty::Tuple(elems) => elems
            .iter()
            .find_map(|elem| exposed_private_type(elem, type_info)),
        Ty::Generic(name, args) => type_info
            .get(name)
            .filter(|info| !info.public)
            .map(|_| name.clone())
            .or_else(|| {
                args.iter()
                    .find_map(|arg| exposed_private_type(arg, type_info))
            }),
        Ty::Int | Ty::Bool | Ty::Str | Ty::None | Ty::Param(_) => None,
    }
}

fn check_symbol_collision(
    seen: &mut HashMap<String, Span>,
    symbol: &str,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) {
    if let Some(previous) = seen.get(symbol) {
        diags.push(
            Diagnostic::new(
                Code::Name,
                span,
                format!("generated symbol `{symbol}` collides with another function"),
            )
            .with_hint(format!(
                "rename one of the functions so emitted LLVM symbols are unique (already used at line {})",
                previous.line
            )),
        );
    } else {
        seen.insert(symbol.to_string(), span);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConstState {
    Unvisited,
    Visiting,
    Done,
    Failed,
}

struct ConstEval<'a, 'd> {
    all_consts: &'a [(&'d ast::ConstDecl, usize)],
    accepted: &'a [bool],
    module_const_names: &'a [HashMap<String, usize>],
    states: Vec<ConstState>,
    values: Vec<Option<hir::ConstValue>>,
    diags: &'a mut Vec<Diagnostic>,
}

fn evaluate_constants(
    all_consts: &[(&ast::ConstDecl, usize)],
    accepted: &[bool],
    module_const_names: &[HashMap<String, usize>],
    diags: &mut Vec<Diagnostic>,
) -> Vec<Option<hir::ConstValue>> {
    let mut eval = ConstEval {
        all_consts,
        accepted,
        module_const_names,
        states: vec![ConstState::Unvisited; all_consts.len()],
        values: vec![None; all_consts.len()],
        diags,
    };
    for index in 0..all_consts.len() {
        if accepted[index] {
            eval.eval_const(index);
        }
    }
    eval.values
}

fn const_annotation_type(ann: &TypeAnn, name: &str, diags: &mut Vec<Diagnostic>) -> Option<Ty> {
    if let TypeAnnKind::Name(type_name) = &ann.kind {
        match type_name.as_str() {
            "Int" => return Some(Ty::Int),
            "Bool" => return Some(Ty::Bool),
            "Str" => return Some(Ty::Str),
            _ => {}
        }
    }
    diags.push(
        Diagnostic::new(
            Code::Const,
            ann.span,
            format!("constant `{name}` must have type Int, Bool, or Str"),
        )
        .with_hint("constant annotations are restricted to scalar Int, Bool, and Str types"),
    );
    None
}

impl<'a, 'd> ConstEval<'a, 'd> {
    fn eval_const(&mut self, index: usize) -> Option<hir::ConstValue> {
        match self.states[index] {
            ConstState::Done => return self.values[index].clone(),
            ConstState::Failed | ConstState::Visiting => return None,
            ConstState::Unvisited => {}
        }
        self.states[index] = ConstState::Visiting;
        let (decl, module_idx) = self.all_consts[index];
        let Some(expected) = const_annotation_type(&decl.ty, &decl.name, self.diags) else {
            self.states[index] = ConstState::Failed;
            return None;
        };
        let Some(value) = self.eval_expr(&decl.value, module_idx) else {
            self.states[index] = ConstState::Failed;
            return None;
        };
        if value.ty() != expected {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    decl.value.span(),
                    format!(
                        "constant `{}` has type `{}`, but its value has type `{}`",
                        decl.name,
                        expected.display(),
                        value.ty().display()
                    ),
                )
                .with_hint(
                    "annotate the constant with the expression's type or change the expression",
                ),
            );
            self.states[index] = ConstState::Failed;
            return None;
        }
        self.states[index] = ConstState::Done;
        self.values[index] = Some(value.clone());
        Some(value)
    }

    fn eval_expr(&mut self, expr: &Expr, module_idx: usize) -> Option<hir::ConstValue> {
        match expr {
            Expr::Int(value, _) => Some(hir::ConstValue::Int(*value)),
            Expr::Bool(value, _) => Some(hir::ConstValue::Bool(*value)),
            Expr::Str(value, _) => Some(hir::ConstValue::Str(value.clone())),
            Expr::Ident(name, span) => {
                let Some(&index) = self.module_const_names[module_idx].get(name) else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Const,
                            *span,
                            format!("`{name}` is not a visible constant"),
                        )
                        .with_hint(
                            "constant expressions may use only literals, operators, and visible constants",
                        ),
                    );
                    return None;
                };
                if !self.accepted[index] {
                    return None;
                }
                if self.states[index] == ConstState::Visiting {
                    let decl = self.all_consts[index].0;
                    self.diags.push(
                        Diagnostic::new(
                            Code::Const,
                            *span,
                            format!("constant `{}` has a cyclic definition", decl.name),
                        )
                        .with_hint(
                            "constants must form an acyclic graph; remove the recursive reference",
                        ),
                    );
                    return None;
                }
                self.eval_const(index)
            }
            Expr::Unary { op, op_span, expr } => {
                let (symbol, expected) = match op {
                    AstUnaryOp::Neg => ("-", Ty::Int),
                    AstUnaryOp::Not => ("not", Ty::Bool),
                };
                let value = self.eval_expr(expr, module_idx)?;
                if value.ty() != expected {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *op_span,
                            format!(
                                "unary `{symbol}` expects {}, found `{}`",
                                expected.display(),
                                value.ty().display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                match (op, value) {
                    (AstUnaryOp::Neg, hir::ConstValue::Int(value)) => match value.checked_neg() {
                        Some(result) => Some(hir::ConstValue::Int(result)),
                        None => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Const,
                                    *op_span,
                                    "constant expression overflows Int in unary `-`",
                                )
                                .with_hint("the negated value does not fit in 64-bit signed Int"),
                            );
                            None
                        }
                    },
                    (AstUnaryOp::Not, hir::ConstValue::Bool(value)) => {
                        Some(hir::ConstValue::Bool(!value))
                    }
                    _ => None,
                }
            }
            Expr::Binary {
                op,
                op_span,
                lhs,
                rhs,
            } => {
                if matches!(op, AstBinOp::And | AstBinOp::Or) {
                    let lhs_value = self.eval_expr(lhs, module_idx)?;
                    let lhs_bool = match lhs_value {
                        hir::ConstValue::Bool(value) => value,
                        other => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *op_span,
                                    format!(
                                        "operator `{}` requires Bool operands, found `{}` and `Bool`",
                                        ast_binop_symbol(*op),
                                        other.ty().display()
                                    ),
                                )
                                .with_hint("`and`/`or` require Bool operands"),
                            );
                            return None;
                        }
                    };
                    if (*op == AstBinOp::And && !lhs_bool) || (*op == AstBinOp::Or && lhs_bool) {
                        return Some(hir::ConstValue::Bool(lhs_bool));
                    }
                    let rhs_value = self.eval_expr(rhs, module_idx)?;
                    let rhs_bool = match rhs_value {
                        hir::ConstValue::Bool(value) => value,
                        other => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *op_span,
                                    format!(
                                        "operator `{}` requires Bool operands, found `Bool` and `{}`",
                                        ast_binop_symbol(*op),
                                        other.ty().display()
                                    ),
                                )
                                .with_hint("`and`/`or` require Bool operands"),
                            );
                            return None;
                        }
                    };
                    return Some(hir::ConstValue::Bool(rhs_bool));
                }
                let lhs_value = self.eval_expr(lhs, module_idx)?;
                let rhs_value = self.eval_expr(rhs, module_idx)?;
                let (lhs_ty, rhs_ty) = (lhs_value.ty(), rhs_value.ty());
                let symbol = ast_binop_symbol(*op);
                match op {
                    AstBinOp::Add => match (lhs_value, rhs_value) {
                        (hir::ConstValue::Int(a), hir::ConstValue::Int(b)) => {
                            const_checked_int(*op, a, b, *op_span, self.diags)
                                .map(hir::ConstValue::Int)
                        }
                        (hir::ConstValue::Str(a), hir::ConstValue::Str(b)) => {
                            Some(hir::ConstValue::Str(format!("{a}{b}")))
                        }
                        _ => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *op_span,
                                    format!(
                                        "operator `{symbol}` cannot be applied to `{}` and `{}`",
                                        lhs_ty.display(),
                                        rhs_ty.display()
                                    ),
                                )
                                .with_hint("`+` adds Ints or concatenates two Str values"),
                            );
                            None
                        }
                    },
                    AstBinOp::Sub | AstBinOp::Mul | AstBinOp::Div | AstBinOp::Mod => {
                        match (lhs_value, rhs_value) {
                            (hir::ConstValue::Int(a), hir::ConstValue::Int(b)) => {
                                const_checked_int(*op, a, b, *op_span, self.diags)
                                    .map(hir::ConstValue::Int)
                            }
                            _ => {
                                self.diags.push(
                                    Diagnostic::new(
                                        Code::Type,
                                        *op_span,
                                        format!(
                                            "operator `{symbol}` requires Int operands, found `{}` and `{}`",
                                            lhs_ty.display(),
                                            rhs_ty.display()
                                        ),
                                    )
                                    .with_hint("no implicit conversions"),
                                );
                                None
                            }
                        }
                    }
                    AstBinOp::Eq | AstBinOp::Ne => {
                        if lhs_ty != rhs_ty {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *op_span,
                                    format!(
                                        "operator `{symbol}` requires operands of the same type, found `{}` and `{}`",
                                        lhs_ty.display(),
                                        rhs_ty.display()
                                    ),
                                )
                                .with_hint("no implicit conversions"),
                            );
                            None
                        } else {
                            let equal = lhs_value == rhs_value;
                            Some(hir::ConstValue::Bool(if *op == AstBinOp::Eq {
                                equal
                            } else {
                                !equal
                            }))
                        }
                    }
                    AstBinOp::Lt | AstBinOp::Le | AstBinOp::Gt | AstBinOp::Ge => {
                        match (lhs_value, rhs_value) {
                            (hir::ConstValue::Int(a), hir::ConstValue::Int(b)) => {
                                let result = match op {
                                    AstBinOp::Lt => a < b,
                                    AstBinOp::Le => a <= b,
                                    AstBinOp::Gt => a > b,
                                    AstBinOp::Ge => a >= b,
                                    _ => unreachable!(),
                                };
                                Some(hir::ConstValue::Bool(result))
                            }
                            _ => {
                                self.diags.push(
                                    Diagnostic::new(
                                        Code::Type,
                                        *op_span,
                                        format!(
                                            "operator `{symbol}` requires Int operands, found `{}` and `{}`",
                                            lhs_ty.display(),
                                            rhs_ty.display()
                                        ),
                                    )
                                    .with_hint("no implicit conversions"),
                                );
                                None
                            }
                        }
                    }
                    AstBinOp::And | AstBinOp::Or => unreachable!("handled above"),
                }
            }
            _ => {
                self.diags.push(
                    Diagnostic::new(
                        Code::Const,
                        expr.span(),
                        "expression is not allowed in a compile-time constant",
                    )
                    .with_hint(
                        "constants support only literals, unary/binary operators, and references to visible constants",
                    ),
                );
                None
            }
        }
    }
}

fn ast_binop_symbol(op: AstBinOp) -> &'static str {
    match op {
        AstBinOp::Add => "+",
        AstBinOp::Sub => "-",
        AstBinOp::Mul => "*",
        AstBinOp::Div => "/",
        AstBinOp::Mod => "%",
        AstBinOp::Eq => "==",
        AstBinOp::Ne => "!=",
        AstBinOp::Lt => "<",
        AstBinOp::Le => "<=",
        AstBinOp::Gt => ">",
        AstBinOp::Ge => ">=",
        AstBinOp::And => "and",
        AstBinOp::Or => "or",
    }
}

fn const_checked_int(
    op: AstBinOp,
    lhs: i64,
    rhs: i64,
    span: Span,
    diags: &mut Vec<Diagnostic>,
) -> Option<i64> {
    let (result, overflow_message) = match op {
        AstBinOp::Add => (
            lhs.checked_add(rhs),
            "constant expression overflows Int in `+`",
        ),
        AstBinOp::Sub => (
            lhs.checked_sub(rhs),
            "constant expression overflows Int in `-`",
        ),
        AstBinOp::Mul => (
            lhs.checked_mul(rhs),
            "constant expression overflows Int in `*`",
        ),
        AstBinOp::Div => {
            if rhs == 0 {
                diags.push(
                    Diagnostic::new(Code::Const, span, "division by zero in constant expression")
                        .with_hint("constant division requires a non-zero divisor"),
                );
                return None;
            }
            (lhs.checked_div(rhs), "constant division overflows Int")
        }
        AstBinOp::Mod => {
            if rhs == 0 {
                diags.push(
                    Diagnostic::new(Code::Const, span, "modulo by zero in constant expression")
                        .with_hint("constant modulo requires a non-zero divisor"),
                );
                return None;
            }
            (lhs.checked_rem(rhs), "constant modulo overflows Int")
        }
        _ => unreachable!("non-integer constant operator"),
    };
    match result {
        Some(value) => Some(value),
        None => {
            diags.push(
                Diagnostic::new(Code::Const, span, overflow_message).with_hint(
                    "constant arithmetic is checked at compile time and uses 64-bit signed Int",
                ),
            );
            None
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TypeKind {
    Struct,
    Enum,
}

struct TypeInfo {
    #[allow(dead_code)]
    kind: TypeKind,
    module: usize,
    public: bool,
}

/// Public top-level exports of one module for qualified `alias.member` access (D131).
#[derive(Default)]
struct ModuleExports {
    functions: HashMap<String, FunctionId>,
    constants: HashMap<String, hir::ConstValue>,
    types: HashMap<String, TypeKind>,
    private: HashSet<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisKind {
    Struct,
    Enum,
    Trait,
    Function(FunctionId),
    Const(usize),
    Extern,
    Module,
}

#[derive(Clone, PartialEq, Eq)]
struct ModuleExportEntry {
    name: String,
    kind: VisKind,
    origin: usize,
}

fn collect_module_exports(
    idx: usize,
    own: &[Vec<ModuleExportEntry>],
    modules: &[ModuleInput],
    module_index_by_name: &HashMap<&str, usize>,
    states: &mut [u8],
    cache: &mut [Option<Vec<ModuleExportEntry>>],
) -> Vec<ModuleExportEntry> {
    if states[idx] == 2 {
        return cache[idx].clone().unwrap_or_default();
    }
    if states[idx] == 1 {
        return Vec::new();
    }
    states[idx] = 1;
    let mut entries = own[idx].clone();
    for edge in &modules[idx].imports {
        if !edge.visible {
            continue;
        }
        let Some(&target_idx) = module_index_by_name.get(edge.module.as_str()) else {
            continue;
        };
        let target_entries = collect_module_exports(
            target_idx,
            own,
            modules,
            module_index_by_name,
            states,
            cache,
        );
        for entry in target_entries {
            if let Some(existing) = entries.iter().find(|item| item.name == entry.name) {
                if existing.kind == entry.kind && existing.origin == entry.origin {
                    continue;
                }
                continue;
            }
            entries.push(entry);
        }
    }
    states[idx] = 2;
    cache[idx] = Some(entries.clone());
    entries
}

/// Resolve names and check types across one or more modules, returning a
/// typed HIR program or every diagnostic found, sorted by source location.
fn reject_attributes(attributes: &[ast::Attribute], diags: &mut Vec<Diagnostic>) {
    for attribute in attributes {
        diags.push(
            Diagnostic::new(
                Code::Syntax,
                attribute.span,
                format!("attribute `@{}` is not supported yet", attribute.name),
            )
            .with_hint(
                "C2 attribute/derive expansion has not landed; remove the attribute and write the declaration explicitly",
            ),
        );
    }
}

fn reject_declared_attributes(program: &Program, diags: &mut Vec<Diagnostic>) {
    for constant in &program.constants {
        reject_attributes(&constant.attributes, diags);
    }
    for decl in &program.structs {
        reject_attributes(&decl.attributes, diags);
        for field in &decl.fields {
            reject_attributes(&field.attributes, diags);
        }
    }
    for decl in &program.enums {
        reject_attributes(&decl.attributes, diags);
        for variant in &decl.variants {
            reject_attributes(&variant.attributes, diags);
        }
    }
    for decl in &program.traits {
        reject_attributes(&decl.attributes, diags);
        for method in &decl.methods {
            reject_attributes(&method.attributes, diags);
        }
    }
    for decl in &program.impls {
        reject_attributes(&decl.attributes, diags);
        for method in &decl.methods {
            reject_attributes(&method.attributes, diags);
        }
    }
    for function in &program.functions {
        reject_attributes(&function.attributes, diags);
    }
    for test in &program.tests {
        reject_attributes(&test.attributes, diags);
    }
}

pub fn resolve_modules(
    modules: &[ModuleInput],
    sources: &[String],
) -> Result<hir::Program, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let module_count = modules.len();
    let entry_module = modules
        .iter()
        .position(|module| module.is_entry)
        .unwrap_or(0);
    let module_names: Vec<&str> = modules.iter().map(|module| module.name.as_str()).collect();
    let module_index_by_name: HashMap<&str, usize> = module_names
        .iter()
        .enumerate()
        .map(|(index, name)| (*name, index))
        .collect();
    if module_count == 0 {
        diags.push(Diagnostic::new(
            Code::Import,
            Span::new(1, 1),
            "program has no modules",
        ));
        return Err(diags);
    }

    for module in modules {
        reject_declared_attributes(&module.program, &mut diags);
    }

    let reserved: HashSet<&str> = [
        "print",
        "len",
        "parallel_map",
        "Some",
        "None",
        "Ok",
        "Err",
        "Int",
        "Bool",
        "Str",
        "List",
        "Option",
        "Result",
        "Vector",
    ]
    .into_iter()
    .collect();

    let mut all_structs: Vec<(&ast::StructDecl, usize)> = Vec::new();
    let mut all_enums: Vec<(&ast::EnumDecl, usize)> = Vec::new();
    let mut all_traits: Vec<(&ast::TraitDecl, usize)> = Vec::new();
    let mut all_impls: Vec<(&ast::ImplDecl, usize)> = Vec::new();
    let mut all_consts: Vec<(&ast::ConstDecl, usize)> = Vec::new();
    let mut all_functions: Vec<(&ast::Function, usize)> = Vec::new();
    let mut impl_member: Vec<Option<usize>> = Vec::new();
    let mut impl_members: Vec<Vec<usize>> = vec![Vec::new(); 0];
    let mut extern_decls: Vec<(&ast::ExternBlock, &ast::ExternFunction, usize)> = Vec::new();
    for (module_idx, module) in modules.iter().enumerate() {
        all_structs.extend(module.program.structs.iter().map(|decl| (decl, module_idx)));
        all_enums.extend(module.program.enums.iter().map(|decl| (decl, module_idx)));
        all_traits.extend(module.program.traits.iter().map(|decl| (decl, module_idx)));
        all_impls.extend(module.program.impls.iter().map(|decl| (decl, module_idx)));
        all_consts.extend(
            module
                .program
                .constants
                .iter()
                .map(|decl| (decl, module_idx)),
        );
        for function in &module.program.functions {
            all_functions.push((function, module_idx));
            impl_member.push(None);
        }
        for (impl_idx, (decl, impl_module)) in all_impls.iter().enumerate() {
            if *impl_module != module_idx {
                continue;
            }
            if impl_members.len() <= impl_idx {
                impl_members.resize(impl_idx + 1, Vec::new());
            }
            for method in &decl.methods {
                let fn_index = all_functions.len();
                all_functions.push((method, module_idx));
                impl_member.push(Some(impl_idx));
                impl_members[impl_idx].push(fn_index);
            }
        }
        for block in &module.program.externs {
            extern_decls.extend(
                block
                    .functions
                    .iter()
                    .map(|function| (block, function, module_idx)),
            );
        }
    }

    if impl_members.len() < all_impls.len() {
        impl_members.resize(all_impls.len(), Vec::new());
    }
    // Type names are program-global (D109), while function names occupy the
    // per-module top-level namespace together with local type and extern names.
    let mut module_seen: Vec<HashMap<String, ()>> = vec![HashMap::new(); module_count];
    let mut type_info: HashMap<String, TypeInfo> = HashMap::new();
    let mut trait_info: HashMap<String, (usize, bool)> = HashMap::new();
    let mut accepted_traits: Vec<bool> = vec![true; all_traits.len()];
    let mut export_symbols: HashMap<String, Span> = HashMap::new();
    let mut accepted_structs: Vec<(&ast::StructDecl, usize)> = Vec::new();
    let mut accepted_enums: Vec<(&ast::EnumDecl, usize)> = Vec::new();
    let mut accepted_consts: Vec<bool> = vec![true; all_consts.len()];
    let mut accepted_functions: Vec<bool> = vec![true; all_functions.len()];
    let mut accepted_externs: Vec<bool> = vec![true; extern_decls.len()];

    let check_reserved = |name: &str, span: Span, diags: &mut Vec<Diagnostic>| -> bool {
        if reserved.contains(name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    span,
                    format!("`{name}` is reserved and cannot be used as a top-level name"),
                )
                .with_hint("rename the declaration"),
            );
            return false;
        }
        true
    };

    for &(decl, module_idx) in &all_structs {
        if !check_reserved(&decl.name, decl.name_span, &mut diags) {
            continue;
        }
        if let Some(existing) = type_info.get(&decl.name) {
            if existing.module == module_idx {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.name_span,
                        format!("duplicate top-level name `{}`", decl.name),
                    )
                    .with_hint("function, struct, and enum names must be unique"),
                );
            } else {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.name_span,
                        format!("duplicate type name `{}` across modules", decl.name),
                    )
                    .with_hint(
                        "user type names are program-global in this prototype; rename one of the types",
                    ),
                );
            }
            continue;
        }
        module_seen[module_idx].insert(decl.name.clone(), ());
        type_info.insert(
            decl.name.clone(),
            TypeInfo {
                kind: TypeKind::Struct,
                module: module_idx,
                public: decl.visible,
            },
        );
        accepted_structs.push((decl, module_idx));
    }
    for &(decl, module_idx) in &all_enums {
        if !check_reserved(&decl.name, decl.name_span, &mut diags) {
            continue;
        }
        if let Some(existing) = type_info.get(&decl.name) {
            if existing.module == module_idx {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.name_span,
                        format!("duplicate top-level name `{}`", decl.name),
                    )
                    .with_hint("function, struct, and enum names must be unique"),
                );
            } else {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.name_span,
                        format!("duplicate type name `{}` across modules", decl.name),
                    )
                    .with_hint(
                        "user type names are program-global in this prototype; rename one of the types",
                    ),
                );
            }
            continue;
        }
        module_seen[module_idx].insert(decl.name.clone(), ());
        type_info.insert(
            decl.name.clone(),
            TypeInfo {
                kind: TypeKind::Enum,
                module: module_idx,
                public: decl.visible,
            },
        );
        accepted_enums.push((decl, module_idx));
    }
    for (index, &(decl, module_idx)) in all_traits.iter().enumerate() {
        if !check_reserved(&decl.name, decl.name_span, &mut diags) {
            accepted_traits[index] = false;
            continue;
        }
        if trait_info.contains_key(&decl.name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    decl.name_span,
                    format!("duplicate trait name `{}`", decl.name),
                )
                .with_hint("trait names are program-global and must be unique"),
            );
            accepted_traits[index] = false;
            continue;
        }
        if type_info.contains_key(&decl.name) || module_seen[module_idx].contains_key(&decl.name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    decl.name_span,
                    format!(
                        "trait name `{}` conflicts with another declaration",
                        decl.name
                    ),
                )
                .with_hint("rename the trait so type and trait names stay unique"),
            );
            accepted_traits[index] = false;
            continue;
        }
        module_seen[module_idx].insert(decl.name.clone(), ());
        trait_info.insert(decl.name.clone(), (module_idx, decl.visible));
    }
    for (index, &(decl, module_idx)) in all_consts.iter().enumerate() {
        let mut accepted = check_reserved(&decl.name, decl.name_span, &mut diags);
        if accepted && module_seen[module_idx].contains_key(&decl.name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    decl.name_span,
                    format!("duplicate top-level name `{}`", decl.name),
                )
                .with_hint(
                    "function, struct, enum, constant, and extern names must be unique within a module",
                ),
            );
            accepted = false;
        }
        if accepted {
            module_seen[module_idx].insert(decl.name.clone(), ());
        }
        accepted_consts[index] = accepted;
    }
    let type_arities: HashMap<String, usize> = accepted_structs
        .iter()
        .map(|(decl, _)| (decl.name.clone(), decl.type_params.len()))
        .chain(
            accepted_enums
                .iter()
                .map(|(decl, _)| (decl.name.clone(), decl.type_params.len())),
        )
        .collect();
    let enum_variant_names: HashMap<String, HashSet<String>> = accepted_enums
        .iter()
        .map(|(decl, _)| {
            (
                decl.name.clone(),
                decl.variants
                    .iter()
                    .map(|variant| variant.name.clone())
                    .collect(),
            )
        })
        .collect();
    let mut method_names: HashSet<(String, String)> = HashSet::new();
    for (index, &(function, module_idx)) in all_functions.iter().enumerate() {
        if !function.type_params.is_empty() {
            if !validate_type_params(&function.type_params, &reserved, &type_info, &mut diags) {
                accepted_functions[index] = false;
            }
            if let Some(export) = &function.export {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        export.span,
                        format!("exported function `{}` cannot be generic", function.name),
                    )
                    .with_hint("export a concrete wrapper that calls a generic instance"),
                );
                accepted_functions[index] = false;
            }
            if function.name == "main" {
                diags.push(
                    Diagnostic::new(Code::Name, function.name_span, "`main` cannot be generic")
                        .with_hint("remove the type parameters from `main`"),
                );
                accepted_functions[index] = false;
            }
        }
        if let Some(owner) = &function.method_of {
            let mut accepted = accepted_functions[index];
            match type_info.get(owner) {
                None => {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            function.name_span,
                            format!("unknown type `{owner}` for method `{}`", function.name),
                        )
                        .with_hint(
                            "methods are declared on structs or enums with `def Type.name(self: ...):`",
                        ),
                    );
                    accepted = false;
                }
                Some(info) if info.module != module_idx => {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            function.name_span,
                            format!(
                                "method `{}` must be declared in the module that defines `{owner}`",
                                function.name
                            ),
                        )
                        .with_hint(format!(
                            "move `{}` next to the definition of `{owner}`",
                            function.name
                        )),
                    );
                    accepted = false;
                }
                Some(info) if function.visible && !info.public => {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            function.name_span,
                            format!(
                                "public method `{}` requires public type `{owner}`",
                                function.name
                            ),
                        )
                        .with_hint(format!(
                            "mark `{owner}` with `pub` or keep the method private"
                        )),
                    );
                    accepted = false;
                }
                Some(_) => {}
            }
            if let Some(export) = &function.export {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        export.span,
                        format!("`{}` cannot be exported", function.name),
                    )
                    .with_hint(
                        r#"define a top-level `export "C" def`/`export "Rust" def` wrapper that calls it"#,
                    ),
                );
                accepted = false;
            }
            let method_name = function
                .name
                .strip_prefix(&format!("{owner}."))
                .unwrap_or(&function.name)
                .to_string();
            let has_self_first = function
                .params
                .first()
                .is_some_and(|param| param.name == "self");
            if method_name == "clone" {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        function.name_span,
                        "`clone` is a reserved method name",
                    )
                    .with_hint("`.clone()` is built in; rename the member"),
                );
                accepted = false;
            }
            if !has_self_first
                && let Some(variants) = enum_variant_names.get(owner)
                && variants.contains(&method_name)
            {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        function.name_span,
                        format!(
                            "associated function `{}` conflicts with enum variant `{method_name}`",
                            function.name
                        ),
                    )
                    .with_hint(
                        "enum variants and associated functions share the `Type.name` namespace",
                    ),
                );
                accepted = false;
            }
            if !method_names.insert((owner.clone(), method_name)) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        function.name_span,
                        format!("duplicate member `{}`", function.name),
                    )
                    .with_hint(
                        "method and associated-function names must be unique per struct or enum",
                    ),
                );
                accepted = false;
            }
            accepted_functions[index] = accepted;
            continue;
        }

        let mut accepted = accepted_functions[index];
        if !check_reserved(&function.name, function.name_span, &mut diags) {
            accepted = false;
        }
        if accepted && module_seen[module_idx].contains_key(&function.name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    function.name_span,
                    format!("duplicate top-level name `{}`", function.name),
                )
                .with_hint(
                    "function, struct, enum, constant, and extern names must be unique within a module",
                ),
            );
            accepted = false;
        }
        if accepted && module_idx != entry_module && function.name == "main" {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    function.name_span,
                    "`main` is only allowed in the entry module",
                )
                .with_hint("move `def main():` to the entry file or rename the function"),
            );
            accepted = false;
        }
        if accepted {
            module_seen[module_idx].insert(function.name.clone(), ());
        }
        if let Some(export) = &function.export {
            if export.abi != "C" && export.abi != "Rust" {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        export.span,
                        format!("unsupported export ABI `{}`", export.abi),
                    )
                    .with_hint(
                        "only `export \"C\"` and `export \"Rust\"` are supported; use `\"C\"` for C ABI or `\"Rust\"` for the native Rust ABI",
                    ),
                );
                accepted = false;
            }
            if export.abi == "Rust" && is_rust_keyword(&function.name) {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        function.name_span,
                        format!(
                            "export name `{}` is a Rust keyword and cannot be a native Rust function name",
                            function.name
                        ),
                    )
                    .with_hint("rename the octo function so generated Rust code is valid"),
                );
                accepted = false;
            }
            if function.name == "main" {
                let message = if export.abi == "Rust" {
                    "`main` cannot be exported as a native Rust symbol"
                } else {
                    "`main` cannot be exported as a C-ABI symbol"
                };
                diags.push(
                    Diagnostic::new(Code::Extern, function.name_span, message)
                        .with_hint("export a separate function and call it from the Rust host"),
                );
                accepted = false;
            } else if function.name.starts_with("octo_") {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        function.name_span,
                        format!(
                            "export symbol `{}` uses the reserved `octo_` prefix",
                            function.name
                        ),
                    )
                    .with_hint(
                        "rename the function so the symbol does not collide with runtime symbols",
                    ),
                );
                accepted = false;
            }
        }
        if accepted && function.export.is_some() {
            if let Some(previous) = export_symbols.get(&function.name) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        function.name_span,
                        format!("duplicate export symbol `{}`", function.name),
                    )
                    .with_hint(format!(
                        "export names must be unique across the program (already exported at line {})",
                        previous.line
                    )),
                );
                accepted = false;
            } else {
                export_symbols.insert(function.name.clone(), function.name_span);
            }
        }
        accepted_functions[index] = accepted;
    }
    let mut extern_name_spans: HashMap<String, Span> = HashMap::new();
    for (index, &(_, function, _module_idx)) in extern_decls.iter().enumerate() {
        let mut accepted = check_reserved(&function.name, function.name_span, &mut diags);
        if accepted
            && (module_seen
                .iter()
                .any(|seen| seen.contains_key(&function.name))
                || extern_name_spans.contains_key(&function.name))
        {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    function.name_span,
                    format!("duplicate top-level name `{}`", function.name),
                )
                .with_hint(
                    "function, struct, enum, and extern names must be unique (extern declarations are program-global)",
                ),
            );
            accepted = false;
        }
        if function.name == "main" {
            diags.push(
                Diagnostic::new(
                    Code::Extern,
                    function.name_span,
                    "`main` cannot be declared extern",
                )
                .with_hint("keep `def main():` in octo and call extern functions from it"),
            );
            accepted = false;
        } else if function.name.starts_with("octo_") {
            diags.push(
                Diagnostic::new(
                    Code::Extern,
                    function.name_span,
                    format!(
                        "extern symbol `{}` uses the reserved `octo_` prefix",
                        function.name
                    ),
                )
                .with_hint("rename the Rust symbol or add a thin bridge wrapper"),
            );
            accepted = false;
        }
        if accepted {
            extern_name_spans.insert(function.name.clone(), function.name_span);
        }
        accepted_externs[index] = accepted;
    }
    for module in modules {
        for block in &module.program.externs {
            if block.abi != "C" && block.abi != "Rust" {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        block.abi_span,
                        format!("unsupported extern ABI `{}`", block.abi),
                    )
                    .with_hint(
                        "only `extern \"C\":` and `extern \"Rust\":` are supported; wrap other ABIs in a C-ABI helper",
                    ),
                );
            }
        }
    }

    // Build each module's visible top-level namespace: local declarations,
    // program-global externs, and `pub` declarations from direct imports.
    let mut visible_names: Vec<HashMap<String, VisKind>> = vec![HashMap::new(); module_count];
    for &(decl, module_idx) in &accepted_structs {
        visible_names[module_idx].insert(decl.name.clone(), VisKind::Struct);
    }
    for &(decl, module_idx) in &accepted_enums {
        visible_names[module_idx].insert(decl.name.clone(), VisKind::Enum);
    }
    for (index, &(decl, module_idx)) in all_traits.iter().enumerate() {
        if accepted_traits[index] {
            visible_names[module_idx].insert(decl.name.clone(), VisKind::Trait);
        }
    }
    for (index, &(decl, module_idx)) in all_consts.iter().enumerate() {
        if accepted_consts[index] {
            visible_names[module_idx].insert(decl.name.clone(), VisKind::Const(index));
        }
    }
    for (index, &(function, module_idx)) in all_functions.iter().enumerate() {
        if accepted_functions[index] && function.method_of.is_none() {
            visible_names[module_idx].insert(
                function.name.clone(),
                VisKind::Function(index as FunctionId),
            );
        }
    }
    for (index, &(_, function, _)) in extern_decls.iter().enumerate() {
        if accepted_externs[index] {
            for names in &mut visible_names {
                names.insert(function.name.clone(), VisKind::Extern);
            }
        }
    }
    let mut own_exports: Vec<Vec<ModuleExportEntry>> = vec![Vec::new(); module_count];
    for &(decl, module_idx) in &accepted_structs {
        if decl.visible {
            own_exports[module_idx].push(ModuleExportEntry {
                name: decl.name.clone(),
                kind: VisKind::Struct,
                origin: module_idx,
            });
        }
    }
    for &(decl, module_idx) in &accepted_enums {
        if decl.visible {
            own_exports[module_idx].push(ModuleExportEntry {
                name: decl.name.clone(),
                kind: VisKind::Enum,
                origin: module_idx,
            });
        }
    }
    for (index, &(decl, module_idx)) in all_traits.iter().enumerate() {
        if accepted_traits[index] && decl.visible {
            own_exports[module_idx].push(ModuleExportEntry {
                name: decl.name.clone(),
                kind: VisKind::Trait,
                origin: module_idx,
            });
        }
    }
    for (index, &(decl, module_idx)) in all_consts.iter().enumerate() {
        if accepted_consts[index] && decl.visible {
            own_exports[module_idx].push(ModuleExportEntry {
                name: decl.name.clone(),
                kind: VisKind::Const(index),
                origin: module_idx,
            });
        }
    }
    for (index, &(function, module_idx)) in all_functions.iter().enumerate() {
        if accepted_functions[index] && function.method_of.is_none() && function.visible {
            own_exports[module_idx].push(ModuleExportEntry {
                name: function.name.clone(),
                kind: VisKind::Function(index as FunctionId),
                origin: module_idx,
            });
        }
    }
    let mut export_states = vec![0u8; module_count];
    let mut export_cache: Vec<Option<Vec<ModuleExportEntry>>> = vec![None; module_count];
    let mut module_export_names: Vec<Vec<ModuleExportEntry>> = Vec::with_capacity(module_count);
    for module_idx in 0..module_count {
        module_export_names.push(collect_module_exports(
            module_idx,
            &own_exports,
            modules,
            &module_index_by_name,
            &mut export_states,
            &mut export_cache,
        ));
    }
    let mut module_aliases: Vec<HashMap<String, usize>> = vec![HashMap::new(); module_count];
    for module_idx in 0..module_count {
        let mut imported_modules: HashSet<usize> = HashSet::new();
        for edge in &modules[module_idx].imports {
            let Some(&target_idx) = module_index_by_name.get(edge.module.as_str()) else {
                diags.push(
                    Diagnostic::new(
                        Code::Import,
                        edge.span,
                        format!("unknown imported module `{}`", edge.module),
                    )
                    .with_hint("check the import path and module declarations"),
                );
                continue;
            };
            if let Some(alias) = &edge.alias {
                let conflicts = reserved.contains(alias.as_str())
                    || alias == "prelude"
                    || type_info.contains_key(alias)
                    || visible_names[module_idx].contains_key(alias)
                    || module_aliases[module_idx].contains_key(alias);
                if conflicts {
                    diags.push(
                        Diagnostic::new(
                            Code::Import,
                            edge.span,
                            format!("module alias `{alias}` conflicts with another declaration"),
                        )
                        .with_hint("rename the module alias to a distinct identifier"),
                    );
                } else {
                    module_aliases[module_idx].insert(alias.clone(), target_idx);
                    visible_names[module_idx].insert(alias.clone(), VisKind::Module);
                }
            }
            if !imported_modules.insert(target_idx) {
                continue;
            }
            for entry in &module_export_names[target_idx] {
                insert_imported_name(
                    &mut visible_names,
                    module_idx,
                    &entry.name,
                    entry.kind,
                    &edge.module,
                    edge.span,
                    &mut diags,
                );
            }
        }
    }
    struct ModuleScopes {
        struct_names: HashSet<String>,
        enum_names: HashSet<String>,
        traits: HashSet<String>,
        by_name: HashMap<String, FunctionId>,
        constants: HashMap<String, usize>,
    }
    let mut scopes: Vec<ModuleScopes> = Vec::with_capacity(module_count);
    for names in &visible_names {
        let mut scope = ModuleScopes {
            struct_names: HashSet::new(),
            enum_names: HashSet::new(),
            traits: HashSet::new(),
            by_name: HashMap::new(),
            constants: HashMap::new(),
        };
        for (name, kind) in names {
            match kind {
                VisKind::Struct => {
                    scope.struct_names.insert(name.clone());
                }
                VisKind::Enum => {
                    scope.enum_names.insert(name.clone());
                }
                VisKind::Trait => {
                    scope.traits.insert(name.clone());
                }
                VisKind::Function(id) => {
                    scope.by_name.insert(name.clone(), *id);
                }
                VisKind::Const(index) => {
                    scope.constants.insert(name.clone(), *index);
                }
                VisKind::Extern => {}
                VisKind::Module => {}
            }
        }
        scopes.push(scope);
    }

    // Resolve trait method signatures (D391) using the declaring module's
    // visible types; `Self` is the receiver type placeholder.
    let mut trait_defs: HashMap<String, hir::TraitDef> = HashMap::new();
    for (index, &(decl, module_idx)) in all_traits.iter().enumerate() {
        if !accepted_traits[index] {
            continue;
        }
        let scope = &scopes[module_idx];
        let mut methods = Vec::new();
        let mut seen_methods = HashSet::new();
        for method in &decl.methods {
            let mut accepted = true;
            let mut self_params: HashMap<String, Ty> = HashMap::new();
            self_params.insert("Self".to_string(), Ty::Param("Self".to_string()));
            if !method.type_params.is_empty() {
                if !validate_type_params(&method.type_params, &reserved, &type_info, &mut diags)
                    || !validate_type_param_bounds(&method.type_params, &scope.traits, &mut diags)
                {
                    accepted = false;
                }
                if decl.visible {
                    for bound in method.type_params.iter().flat_map(|tp| tp.bounds.iter()) {
                        if trait_info
                            .get(&bound.name)
                            .is_some_and(|(_, visible)| !*visible)
                        {
                            diags.push(
                                Diagnostic::new(
                                    Code::Name,
                                    bound.span,
                                    format!(
                                        "public trait `{}` method `{}` exposes private trait `{}`",
                                        decl.name, method.name, bound.name
                                    ),
                                )
                                .with_hint(format!(
                                    "mark `{}` with `pub` or keep the bound private",
                                    bound.name
                                )),
                            );
                            accepted = false;
                        }
                    }
                }
                for tp in &method.type_params {
                    self_params.insert(tp.name.clone(), Ty::Param(tp.name.clone()));
                }
            }
            if !seen_methods.insert(method.name.clone()) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        method.name_span,
                        format!(
                            "duplicate trait method `{}` in trait `{}`",
                            method.name, decl.name
                        ),
                    )
                    .with_hint("trait method names must be unique within a trait"),
                );
                accepted = false;
            }
            let mut params = Vec::new();
            for (param_index, param) in method.params.iter().enumerate() {
                if param.pattern.is_some() {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            param.name_span,
                            "trait method signatures do not accept parameter patterns",
                        )
                        .with_hint("declare a plain `name: Type` parameter"),
                    );
                    accepted = false;
                }
                let (ty, mode) = resolve_param_type(
                    &param.ty,
                    &scope.struct_names,
                    &scope.enum_names,
                    &type_arities,
                    &self_params,
                    &mut diags,
                );
                let kind = match mode {
                    ParamMode::Value => LocalKind::ParamValue,
                    ParamMode::Ref => LocalKind::ParamRef { mutable: false },
                    ParamMode::MutRef => LocalKind::ParamRef { mutable: true },
                };
                if param_index == 0 {
                    if param.name != "self" {
                        diags.push(
                            Diagnostic::new(
                                Code::Type,
                                param.name_span,
                                format!(
                                    "trait method `{}` must take `self` as its first parameter",
                                    method.name
                                ),
                            )
                            .with_hint("write `def method(self: ref Self, ...) -> Ret:`"),
                        );
                        accepted = false;
                    } else if !matches!(&ty, Ty::Param(name) if name == "Self") {
                        diags.push(
                            Diagnostic::new(
                                Code::Type,
                                param.ty.span,
                                format!(
                                    "trait method `{}` receiver must be `Self`, `ref Self`, or `mut ref Self`",
                                    method.name
                                ),
                            )
                            .with_hint("name the receiver type `Self`"),
                        );
                        accepted = false;
                    }
                } else if param.name == "self" {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            param.name_span,
                            format!(
                                "`self` may only be the first parameter of trait method `{}`",
                                method.name
                            ),
                        )
                        .with_hint("move `self` to the first parameter or rename it"),
                    );
                    accepted = false;
                }
                params.push((param.name.clone(), kind, ty));
            }
            if method.params.is_empty() {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        method.name_span,
                        format!(
                            "trait method `{}` must take `self` as its first parameter",
                            method.name
                        ),
                    )
                    .with_hint("write `def method(self: ref Self, ...) -> Ret:`"),
                );
                accepted = false;
            }
            let ret_ty = match &method.ret {
                Some(ann) => resolve_type_ann(
                    ann,
                    false,
                    &scope.struct_names,
                    &scope.enum_names,
                    &type_arities,
                    &self_params,
                    &mut diags,
                ),
                None => Ty::None,
            };
            if !accepted {
                accepted_traits[index] = false;
            }
            methods.push(hir::TraitMethodSig {
                name: method.name.clone(),
                type_params: method
                    .type_params
                    .iter()
                    .map(|tp| tp.name.clone())
                    .collect(),
                type_param_bounds: method
                    .type_params
                    .iter()
                    .map(|tp| tp.bounds.iter().map(|b| b.name.clone()).collect())
                    .collect(),
                params,
                ret_ty,
                span: method.name_span,
            });
        }
        trait_defs.insert(
            decl.name.clone(),
            hir::TraitDef {
                name: decl.name.clone(),
                module: module_names[module_idx].to_string(),
                visible: decl.visible,
                methods,
                span: decl.span,
            },
        );
    }

    // Validate impl headers: trait/type visibility, user-type targets, module
    // placement (trait module or type module), and duplicate impl detection.
    let mut accepted_impls: Vec<bool> = vec![true; all_impls.len()];
    let mut impl_keys: HashSet<(String, String)> = HashSet::new();
    for (index, &(decl, module_idx)) in all_impls.iter().enumerate() {
        let scope = &scopes[module_idx];
        let mut accepted = true;
        if !decl.type_params.is_empty()
            && (!validate_type_params(&decl.type_params, &reserved, &type_info, &mut diags)
                || !validate_type_param_bounds(&decl.type_params, &scope.traits, &mut diags))
        {
            accepted = false;
        }
        if !scope.traits.contains(&decl.trait_name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    decl.trait_span,
                    format!("unknown or private trait `{}` in impl", decl.trait_name),
                )
                .with_hint("declare the trait in this module or import its module"),
            );
            accepted = false;
        }
        let target_visible = scope.struct_names.contains(&decl.type_name)
            || scope.enum_names.contains(&decl.type_name);
        if !type_info.contains_key(&decl.type_name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    decl.type_span,
                    format!(
                        "impl target `{}` must be a user struct or enum type",
                        decl.type_name
                    ),
                )
                .with_hint("implement traits only for types declared in this program"),
            );
            accepted = false;
        } else if !target_visible {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    decl.type_span,
                    format!(
                        "impl target `{}` is not visible in this module",
                        decl.type_name
                    ),
                )
                .with_hint("import the module that defines the type"),
            );
            accepted = false;
        }
        if accepted {
            let arity = type_arities.get(&decl.type_name).copied().unwrap_or(0);
            if decl.type_params.len() != arity {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.type_span,
                        format!(
                            "impl target `{}` expects {} type argument{}, found {}",
                            decl.type_name,
                            arity,
                            if arity == 1 { "" } else { "s" },
                            decl.type_params.len()
                        ),
                    )
                    .with_hint(if arity == 0 {
                        "implement traits for a concrete struct or enum type".to_string()
                    } else {
                        format!(
                            "implement traits for `{}` with all {} type parameters",
                            decl.type_name, arity
                        )
                    }),
                );
                accepted = false;
            }
        }
        if accepted {
            let type_module = type_info[&decl.type_name].module;
            let trait_module = trait_info[&decl.trait_name].0;
            if module_idx != type_module && module_idx != trait_module {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.span,
                        format!(
                            "impl `{} for {}` must be declared in the trait's module or the type's module",
                            decl.trait_name, decl.type_name
                        ),
                    )
                    .with_hint("move the impl block next to the trait or the type"),
                );
                accepted = false;
            } else if trait_info
                .get(&decl.trait_name)
                .is_some_and(|(_, visible)| *visible)
                && !type_info[&decl.type_name].public
            {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.type_span,
                        format!(
                            "impl of public trait `{}` for private type `{}`",
                            decl.trait_name, decl.type_name
                        ),
                    )
                    .with_hint("mark the target type with `pub` or keep the trait private"),
                );
                accepted = false;
            } else if trait_info
                .get(&decl.trait_name)
                .is_some_and(|(_, visible)| *visible)
                && decl
                    .type_params
                    .iter()
                    .flat_map(|tp| tp.bounds.iter())
                    .any(|bound| {
                        trait_info
                            .get(&bound.name)
                            .is_some_and(|(_, visible)| !*visible)
                    })
            {
                let bound = decl
                    .type_params
                    .iter()
                    .flat_map(|tp| tp.bounds.iter())
                    .find(|bound| {
                        trait_info
                            .get(&bound.name)
                            .is_some_and(|(_, visible)| !*visible)
                    })
                    .unwrap();
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        bound.span,
                        format!(
                            "impl of public trait `{}` for `{}` exposes private trait `{}`",
                            decl.trait_name, decl.type_name, bound.name
                        ),
                    )
                    .with_hint(format!(
                        "mark `{}` with `pub` or keep the impl bound private",
                        bound.name
                    )),
                );
                accepted = false;
            } else if !impl_keys.insert((decl.trait_name.clone(), decl.type_name.clone())) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        decl.trait_span,
                        format!(
                            "duplicate impl of trait `{}` for type `{}`",
                            decl.trait_name, decl.type_name
                        ),
                    )
                    .with_hint("each trait/type pair may have exactly one impl block"),
                );
                accepted = false;
            }
        }
        accepted_impls[index] = accepted;
    }

    // Evaluate pure compile-time constants after namespaces/scopes are built
    // and before any function body can reference them (D113).
    let module_const_names: Vec<HashMap<String, usize>> =
        scopes.iter().map(|scope| scope.constants.clone()).collect();
    let evaluated_consts = evaluate_constants(
        &all_consts,
        &accepted_consts,
        &module_const_names,
        &mut diags,
    );
    let resolved_constants: Vec<HashMap<String, hir::ConstValue>> = (0..module_count)
        .map(|module_idx| {
            let mut map = HashMap::new();
            for (name, &index) in &module_const_names[module_idx] {
                if let Some(value) = &evaluated_consts[index] {
                    map.insert(name.clone(), value.clone());
                }
            }
            map
        })
        .collect();

    // Validate generic type parameters on struct/enum declarations (D126).
    for &(decl, module_idx) in &accepted_structs {
        validate_type_params(&decl.type_params, &reserved, &type_info, &mut diags);
        validate_type_param_bounds(&decl.type_params, &scopes[module_idx].traits, &mut diags);
        if decl.visible {
            for bound in decl.type_params.iter().flat_map(|tp| tp.bounds.iter()) {
                if trait_info
                    .get(&bound.name)
                    .is_some_and(|(_, visible)| !*visible)
                {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            bound.span,
                            format!(
                                "public struct `{}` exposes private trait `{}`",
                                decl.name, bound.name
                            ),
                        )
                        .with_hint(format!(
                            "mark `{}` with `pub` or keep the struct private",
                            bound.name
                        )),
                    );
                }
            }
        }
    }
    for &(decl, module_idx) in &accepted_enums {
        validate_type_params(&decl.type_params, &reserved, &type_info, &mut diags);
        validate_type_param_bounds(&decl.type_params, &scopes[module_idx].traits, &mut diags);
        if decl.visible {
            for bound in decl.type_params.iter().flat_map(|tp| tp.bounds.iter()) {
                if trait_info
                    .get(&bound.name)
                    .is_some_and(|(_, visible)| !*visible)
                {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            bound.span,
                            format!(
                                "public enum `{}` exposes private trait `{}`",
                                decl.name, bound.name
                            ),
                        )
                        .with_hint(format!(
                            "mark `{}` with `pub` or keep the enum private",
                            bound.name
                        )),
                    );
                }
            }
        }
    }

    // Resolve struct and enum definitions using the declaring module's
    // visible types; public types may not expose private user types.
    let empty_type_params: HashMap<String, Ty> = HashMap::new();
    let mut structs: Vec<hir::StructDef> = Vec::new();
    let mut struct_spans: HashMap<String, Span> = HashMap::new();
    for &(decl, module_idx) in &accepted_structs {
        struct_spans.insert(decl.name.clone(), decl.name_span);
        let scope = &scopes[module_idx];
        let decl_type_params: HashMap<String, Ty> = decl
            .type_params
            .iter()
            .map(|tp| (tp.name.clone(), Ty::Param(tp.name.clone())))
            .collect();
        let mut fields = Vec::new();
        let mut seen_fields = HashSet::new();
        for field in &decl.fields {
            if !seen_fields.insert(field.name.clone()) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        field.name_span,
                        format!("duplicate field `{}`", field.name),
                    )
                    .with_hint("field names must be unique within a struct"),
                );
            }
            let ty = resolve_type_ann(
                &field.ty,
                false,
                &scope.struct_names,
                &scope.enum_names,
                &type_arities,
                &decl_type_params,
                &mut diags,
            );
            if ty == Ty::None {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        field.ty.span,
                        format!("field `{}` cannot have type None", field.name),
                    )
                    .with_hint("use `Int`, `Bool`, `Str`, a struct, an enum, or `List[T]`"),
                );
            } else if decl.visible
                && let Some(leaked) = exposed_private_type(&ty, &type_info)
            {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        field.ty.span,
                        format!(
                            "public struct `{}` exposes private type `{leaked}`",
                            decl.name
                        ),
                    )
                    .with_hint(format!(
                        "mark `{leaked}` with `pub` or keep the struct private"
                    )),
                );
            }
            fields.push(hir::FieldDef {
                name: field.name.clone(),
                ty,
                span: field.name_span,
                visible: field.visible,
            });
        }
        structs.push(hir::StructDef {
            name: decl.name.clone(),
            module: module_names[module_idx].to_string(),
            visible: decl.visible,
            type_params: decl.type_params.iter().map(|tp| tp.name.clone()).collect(),
            type_param_bounds: decl
                .type_params
                .iter()
                .map(|tp| tp.bounds.iter().map(|b| b.name.clone()).collect())
                .collect(),
            fields,
        });
    }

    let mut enums: Vec<hir::EnumDef> = Vec::new();
    let mut enum_spans: HashMap<String, Span> = HashMap::new();
    for &(decl, module_idx) in &accepted_enums {
        enum_spans.insert(decl.name.clone(), decl.name_span);
        let scope = &scopes[module_idx];
        let decl_type_params: HashMap<String, Ty> = decl
            .type_params
            .iter()
            .map(|tp| (tp.name.clone(), Ty::Param(tp.name.clone())))
            .collect();
        let mut variants = Vec::new();
        let mut seen_variants = HashSet::new();
        for variant in &decl.variants {
            if !seen_variants.insert(variant.name.clone()) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        variant.name_span,
                        format!("duplicate variant `{}`", variant.name),
                    )
                    .with_hint("variant names must be unique within an enum"),
                );
            }
            let mut field_tys = Vec::new();
            for field_ann in &variant.fields {
                let ty = resolve_type_ann(
                    field_ann,
                    false,
                    &scope.struct_names,
                    &scope.enum_names,
                    &type_arities,
                    &decl_type_params,
                    &mut diags,
                );
                if ty == Ty::None {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            field_ann.span,
                            format!("variant field cannot have type None"),
                        )
                        .with_hint("use `Int`, `Bool`, `Str`, a struct, an enum, or `List[T]`"),
                    );
                } else if decl.visible
                    && let Some(leaked) = exposed_private_type(&ty, &type_info)
                {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            field_ann.span,
                            format!(
                                "public enum `{}` exposes private type `{leaked}`",
                                decl.name
                            ),
                        )
                        .with_hint(format!(
                            "mark `{leaked}` with `pub` or keep the enum private"
                        )),
                    );
                }
                field_tys.push(ty);
            }
            variants.push(hir::VariantDef {
                name: variant.name.clone(),
                fields: field_tys,
                span: variant.name_span,
            });
        }
        enums.push(hir::EnumDef {
            name: decl.name.clone(),
            module: module_names[module_idx].to_string(),
            visible: decl.visible,
            type_params: decl.type_params.iter().map(|tp| tp.name.clone()).collect(),
            type_param_bounds: decl
                .type_params
                .iter()
                .map(|tp| tp.bounds.iter().map(|b| b.name.clone()).collect())
                .collect(),
            variants,
        });
    }

    check_type_cycles(&structs, &enums, &struct_spans, &enum_spans, &mut diags);

    let defs = TypeDefs {
        structs: &structs,
        enums: &enums,
    };

    // Function signatures.
    let mut sigs: Vec<FuncSig> = Vec::with_capacity(all_functions.len());
    let mut methods_by_key: HashMap<(String, String), FunctionId> = HashMap::new();
    let mut associated_by_key: HashMap<(String, String), FunctionId> = HashMap::new();
    for (index, &(function, module_idx)) in all_functions.iter().enumerate() {
        let scope = &scopes[module_idx];
        if !validate_type_param_bounds(&function.type_params, &scope.traits, &mut diags) {
            accepted_functions[index] = false;
        }
        if function.visible {
            for bound in function.type_params.iter().flat_map(|tp| tp.bounds.iter()) {
                if trait_info
                    .get(&bound.name)
                    .is_some_and(|(_, visible)| !*visible)
                {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            bound.span,
                            format!(
                                "public function `{}` exposes private trait `{}`",
                                function.name, bound.name
                            ),
                        )
                        .with_hint(format!(
                            "mark `{}` with `pub` or keep the function private",
                            bound.name
                        )),
                    );
                    accepted_functions[index] = false;
                }
            }
        }
        let type_params_map: HashMap<String, Ty> = function
            .type_params
            .iter()
            .map(|tp| (tp.name.clone(), Ty::Param(tp.name.clone())))
            .collect();
        let ret_ty = match &function.ret {
            Some(ann) => resolve_type_ann(
                ann,
                false,
                &scope.struct_names,
                &scope.enum_names,
                &type_arities,
                &type_params_map,
                &mut diags,
            ),
            None => Ty::None,
        };
        let exported = function.export.is_some() && function.type_params.is_empty();
        let rust_export = exported
            && function
                .export
                .as_ref()
                .is_some_and(|export| export.abi == "Rust");
        let ret_span = function
            .ret
            .as_ref()
            .map(|ann| ann.span)
            .unwrap_or(function.name_span);
        if exported && rust_export && ret_ty != Ty::None && !is_rust_abi_ret_type(&ret_ty) {
            let (message, hint) = if ret_ty == Ty::Str {
                (
                    "export return type `Str` is not supported by the native Rust ABI",
                    "return `Int` or `Bool`, or use `export \"C\"` for owned `Str` returns",
                )
            } else {
                (
                    &format!(
                        "export return type `{}` is not supported by the native Rust ABI",
                        ret_ty.display()
                    )[..],
                    "supported Rust ABI types are `Int`, `Bool`, and borrowed `Str` parameters",
                )
            };
            diags.push(Diagnostic::new(Code::Extern, ret_span, message).with_hint(hint));
        } else if exported
            && !rust_export
            && ret_ty != Ty::None
            && !c_abi_signature_type_ok(&ret_ty, defs)
        {
            diags.push(
                Diagnostic::new(
                    Code::Extern,
                    ret_span,
                    format!(
                        "export return type `{}` is not supported by the C ABI bridge",
                        ret_ty.display()
                    ),
                )
                .with_hint(
                    "supported C ABI types are `Int`, `Bool`, `Str`, `Option[Int]`, `Option[Bool]`, `Option[Option[Int]]`, `Option[Option[Bool]]`, `Option[Option[Option[Int]]]`, `Option[Option[Option[Bool]]]`, `Option[Option[Option[Option[Int]]]]`, `Option[Option[Option[Option[Bool]]]]`, `Option[Str]`, `Option[List[T]]`, `Result[T, E]` with `Int`/`Bool` payloads, `Result[Str, Str]`, or mixed scalar/`Str` payloads (standalone, `List[Result[...]]` rows, and `Option[...]`/`List[Option[...]]` compositions), `Option[Result[Str, Str]]`, `Result[Option[Str], Option[Str]]`, `Result[Option[Str], Str]`, and `Result[Str, Option[Str]]` (values, `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), `Option[Result[Option[Str], Option[Str]]]`, `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]` (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), and depth-two-through-sixty-three `Option[Option[Str]]` values and `List[Option[...]]` rows, nested `List[T]` of the scalar/string types, `List[T]` of scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf, standalone scalar- or affine-payload user enums, `Option`/`Result` over scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf (standalone and `List[Option[...]]`/`List[Result[...]]` rows), `Option`/`Result` over built-in scalar `Option`/`Result` payloads (standalone and `List[Option[...]]`/`List[Result[...]]` rows), mixed plain `Int`/`Bool` and enum-shaped scalar `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), mixed plain `Int`/`Bool` and user-struct `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), nested enum-shaped `Option`/`Result` compositions over nested scalar option chains, plain scalars and `Str`, nested `Option[...]` string chains up to depth 63, `List[T]` of C-ABI-safe element types, scalar/affine-payload user enums, user structs, structural tuples, or fixed-width scalar vectors as enum-shaped sides (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), scalar user structs with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or scalar-payload user enum fields (flattened to one C word per scalar leaf or embedded enum row word; standalone values and list elements, scalar-field structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, and `Option[List[...]]` compositions), affine user structs with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields and at least one `Str` leaf (standalone values and list elements, including nested lists, and affine user structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), fixed-width scalar vectors `Vector[Int|Bool, N]` with `1 <= N <= 16` (standalone values, list elements, nested lists, and scalar vectors also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), scalar structural tuples with `Int`/`Bool`, nested scalar tuple, fixed-width scalar vector, scalar user struct, or scalar-payload user enum elements (at least two elements per tuple, flattened to one C word per scalar leaf or vector lane; standalone values and list elements, scalar structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), and affine structural tuples with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum elements and at least one `Str` element (at least two elements per tuple; standalone values and list elements, affine structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads)",
                ),
            );
        }
        let mut params = Vec::new();
        for param in &function.params {
            let (ty, mode) = resolve_param_type(
                &param.ty,
                &scope.struct_names,
                &scope.enum_names,
                &type_arities,
                &type_params_map,
                &mut diags,
            );
            if exported && param.pattern.is_some() {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        param.name_span,
                        "exported parameter patterns are not supported",
                    )
                    .with_hint("bind tuple parameters in a regular function before exporting"),
                );
            }
            if exported {
                if mode != ParamMode::Value {
                    let hint = if rust_export {
                        "native Rust ABI exports pass values by value; copy or return a value instead"
                    } else {
                        "C ABI exports pass values by value; copy or return a value instead"
                    };
                    diags.push(
                        Diagnostic::new(
                            Code::Extern,
                            param.ty.span,
                            format!("exported parameter `{}` cannot be a reference", param.name),
                        )
                        .with_hint(hint),
                    );
                } else if ty != Ty::None
                    && if rust_export {
                        !is_rust_abi_type(&ty)
                    } else {
                        !c_abi_signature_type_ok(&ty, defs)
                    }
                {
                    let (message, hint) = if rust_export {
                        (
                            format!(
                                "exported parameter `{}` has unsupported Rust ABI type `{}`",
                                param.name,
                                ty.display()
                            ),
                            "supported Rust ABI types are `Int`, `Bool`, and `Str`",
                        )
                    } else {
                        (
                            format!(
                                "exported parameter `{}` has unsupported C ABI type `{}`",
                                param.name,
                                ty.display()
                            ),
                            "supported C ABI types are `Int`, `Bool`, `Str`, `Option[Int]`, `Option[Bool]`, `Option[Option[Int]]`, `Option[Option[Bool]]`, `Option[Option[Option[Int]]]`, `Option[Option[Option[Bool]]]`, `Option[Option[Option[Option[Int]]]]`, `Option[Option[Option[Option[Bool]]]]`, `Option[Str]`, `Option[List[T]]`, `Result[T, E]` with `Int`/`Bool` payloads, `Result[Str, Str]`, or mixed scalar/`Str` payloads (standalone, `List[Result[...]]` rows, and `Option[...]`/`List[Option[...]]` compositions), `Option[Result[Str, Str]]`, `Result[Option[Str], Option[Str]]`, `Result[Option[Str], Str]`, and `Result[Str, Option[Str]]` (values, `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), `Option[Result[Option[Str], Option[Str]]]`, `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]` (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), and depth-two-through-sixty-three `Option[Option[Str]]` values and `List[Option[...]]` rows, nested `List[T]` of the scalar/string types, `List[T]` of scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf, standalone scalar- or affine-payload user enums, `Option`/`Result` over scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf (standalone and `List[Option[...]]`/`List[Result[...]]` rows), `Option`/`Result` over built-in scalar `Option`/`Result` payloads (standalone and `List[Option[...]]`/`List[Result[...]]` rows), mixed plain `Int`/`Bool` and enum-shaped scalar `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), mixed plain `Int`/`Bool` and user-struct `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), nested enum-shaped `Option`/`Result` compositions over nested scalar option chains, plain scalars and `Str`, nested `Option[...]` string chains up to depth 63, `List[T]` of C-ABI-safe element types, scalar/affine-payload user enums, user structs, structural tuples, or fixed-width scalar vectors as enum-shaped sides (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), scalar user structs with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or scalar-payload user enum fields (flattened to one C word per scalar leaf or embedded enum row word; standalone values and list elements, scalar-field structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, and `Option[List[...]]` compositions), affine user structs with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields and at least one `Str` leaf (standalone values and list elements, including nested lists, and affine user structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), fixed-width scalar vectors `Vector[Int|Bool, N]` with `1 <= N <= 16` (standalone values, list elements, nested lists, and scalar vectors also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), scalar structural tuples with `Int`/`Bool`, nested scalar tuple, fixed-width scalar vector, scalar user struct, or scalar-payload user enum elements (at least two elements per tuple, flattened to one C word per scalar leaf or vector lane; standalone values and list elements, scalar structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), and affine structural tuples with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum elements and at least one `Str` element (at least two elements per tuple; standalone values and list elements, affine structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads)",
                        )
                    };
                    diags.push(
                        Diagnostic::new(Code::Extern, param.ty.span, message).with_hint(hint),
                    );
                }
            }
            if ty == Ty::None {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        param.ty.span,
                        format!("parameter `{}` cannot have type None", param.name),
                    )
                    .with_hint("use `Int`, `Bool`, `Str`, a struct, an enum, or `List[T]`"),
                );
            }
            params.push(ParamSig {
                name: param.name.clone(),
                ty,
                mode,
                span: param.name_span,
            });
        }
        let mut has_self_first = false;
        if let Some(owner) = &function.method_of {
            if let Some(first) = params.first()
                && first.name == "self"
            {
                has_self_first = true;
                if !receiver_matches_owner(&first.ty, owner) {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            first.span,
                            format!(
                                "receiver `self` of method `{}` must have type `{owner}` (or `ref {owner}` / `mut ref {owner}`), found `{}`",
                                function.name,
                                first.ty.display()
                            ),
                        )
                        .with_hint(
                            "methods can only be declared on their receiver struct or enum type",
                        ),
                    );
                    accepted_functions[index] = false;
                }
            } else if let Some(param) = params.iter().find(|param| param.name == "self") {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        param.span,
                        format!(
                            "`self` may only be the first parameter of method `{}`",
                            function.name
                        ),
                    )
                    .with_hint("move `self` to the first parameter or rename it"),
                );
                accepted_functions[index] = false;
            }
        }
        if function.visible && accepted_functions[index] {
            let decl_kind = if function.method_of.is_some() {
                "method"
            } else {
                "function"
            };
            for (param_ast, param_sig) in function.params.iter().zip(params.iter()) {
                if let Some(leaked) = exposed_private_type(&param_sig.ty, &type_info) {
                    diags.push(
                        Diagnostic::new(
                            Code::Name,
                            param_ast.ty.span,
                            format!(
                                "public {decl_kind} `{}` exposes private type `{leaked}`",
                                function.name
                            ),
                        )
                        .with_hint(format!(
                            "mark `{leaked}` with `pub` or keep the {decl_kind} private"
                        )),
                    );
                }
            }
            if let Some(leaked) = exposed_private_type(&ret_ty, &type_info) {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        ret_span,
                        format!(
                            "public {decl_kind} `{}` exposes private type `{leaked}`",
                            function.name
                        ),
                    )
                    .with_hint(format!(
                        "mark `{leaked}` with `pub` or keep the {decl_kind} private"
                    )),
                );
            }
        }
        if accepted_functions[index]
            && let Some(owner) = &function.method_of
        {
            let member_name = function
                .name
                .strip_prefix(&format!("{owner}."))
                .unwrap_or(&function.name)
                .to_string();
            if has_self_first {
                methods_by_key.insert((owner.clone(), member_name), index as FunctionId);
            } else {
                associated_by_key.insert((owner.clone(), member_name), index as FunctionId);
            }
        }
        sigs.push(FuncSig {
            name: function.name.clone(),
            params,
            ret_ty,
            type_params: function
                .type_params
                .iter()
                .map(|tp| tp.name.clone())
                .collect(),
            name_span: function.name_span,
            ret_span: function.ret.as_ref().map(|ann| ann.span),
        });
    }

    // Validate impl methods against the trait signatures they implement (D391).
    for (impl_idx, &(decl, _module_idx)) in all_impls.iter().enumerate() {
        if !accepted_impls[impl_idx] {
            continue;
        }
        let Some(trait_def) = trait_defs.get(&decl.trait_name) else {
            accepted_impls[impl_idx] = false;
            continue;
        };
        let target_is_struct = type_info
            .get(&decl.type_name)
            .is_some_and(|info| info.kind == TypeKind::Struct);
        let target_ty = if decl.type_params.is_empty() {
            if target_is_struct {
                Ty::Struct(decl.type_name.clone())
            } else {
                Ty::Enum(decl.type_name.clone())
            }
        } else {
            let args: Vec<Ty> = decl
                .type_params
                .iter()
                .map(|tp| Ty::Param(tp.name.clone()))
                .collect();
            Ty::Generic(decl.type_name.clone(), args)
        };
        let mut subst = HashMap::new();
        subst.insert("Self".to_string(), target_ty.clone());
        let impl_header_len = decl.type_params.len();
        let expected: HashMap<&str, &hir::TraitMethodSig> = trait_def
            .methods
            .iter()
            .map(|m| (m.name.as_str(), m))
            .collect();
        let mut seen = HashSet::new();
        for &member_index in &impl_members[impl_idx] {
            let member = all_functions[member_index].0;
            let member_name = member
                .name
                .strip_prefix(&format!("{}.", decl.type_name))
                .unwrap_or(&member.name)
                .to_string();
            if !seen.insert(member_name.clone()) {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        member.name_span,
                        format!(
                            "duplicate impl method `{}` for trait `{}`",
                            member.name, decl.trait_name
                        ),
                    )
                    .with_hint("implement each trait method once"),
                );
                accepted_impls[impl_idx] = false;
                continue;
            }
            let Some(expected_sig) = expected.get(member_name.as_str()).copied() else {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        member.name_span,
                        format!(
                            "method `{}` is not declared by trait `{}`",
                            member.name, decl.trait_name
                        ),
                    )
                    .with_hint("remove the extra method or add it to the trait signature"),
                );
                accepted_impls[impl_idx] = false;
                continue;
            };
            let sig = &sigs[member_index];
            let method_type_params = member.type_params.get(impl_header_len..).unwrap_or(&[]);
            if method_type_params.len() != expected_sig.type_params.len() {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        member.name_span,
                        format!(
                            "method `{}` has {} type parameters, but trait `{}` signature `{}` expects {}",
                            member.name,
                            method_type_params.len(),
                            decl.trait_name,
                            expected_sig.name,
                            expected_sig.type_params.len()
                        ),
                    )
                    .with_hint("match the trait method type parameters exactly"),
                );
                accepted_impls[impl_idx] = false;
            } else {
                let mut type_params_ok = true;
                for (index, (impl_tp, expected_tp)) in method_type_params
                    .iter()
                    .zip(expected_sig.type_params.iter())
                    .enumerate()
                {
                    let impl_bounds: Vec<String> = impl_tp
                        .bounds
                        .iter()
                        .map(|bound| bound.name.clone())
                        .collect();
                    let expected_bounds = expected_sig
                        .type_param_bounds
                        .get(index)
                        .cloned()
                        .unwrap_or_default();
                    if impl_tp.name != *expected_tp || impl_bounds != expected_bounds {
                        let expected_text = if expected_bounds.is_empty() {
                            expected_tp.clone()
                        } else {
                            format!("{expected_tp}: {}", expected_bounds.join(" + "))
                        };
                        diags.push(
                            Diagnostic::new(
                                Code::Type,
                                impl_tp.span,
                                format!(
                                    "method `{}` type parameter `{}` does not match trait `{}` signature `{}`",
                                    member.name, impl_tp.name, decl.trait_name, expected_sig.name
                                ),
                            )
                            .with_hint(format!("expected `{expected_text}`")),
                        );
                        type_params_ok = false;
                    }
                }
                if !type_params_ok {
                    accepted_impls[impl_idx] = false;
                }
            }
            if sig.params.len() != expected_sig.params.len() {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        member.name_span,
                        format!(
                            "method `{}` has {} parameters, but trait `{}` signature `{}` expects {}",
                            member.name,
                            sig.params.len(),
                            decl.trait_name,
                            expected_sig.name,
                            expected_sig.params.len()
                        ),
                    )
                    .with_hint("match the trait method signature exactly"),
                );
                accepted_impls[impl_idx] = false;
                continue;
            }
            let mut signature_ok = true;
            for (param, (expected_name, expected_kind, expected_ty)) in
                sig.params.iter().zip(expected_sig.params.iter())
            {
                let expected_ty = expected_ty.substitute(&subst);
                let mode_ok = match (param.mode, expected_kind) {
                    (ParamMode::Value, LocalKind::ParamValue) => true,
                    (ParamMode::Ref, LocalKind::ParamRef { mutable: false }) => true,
                    (ParamMode::MutRef, LocalKind::ParamRef { mutable: true }) => true,
                    _ => false,
                };
                if !mode_ok || param.ty != expected_ty {
                    let expected_text = match expected_kind {
                        LocalKind::ParamValue => expected_ty.display(),
                        LocalKind::ParamRef { mutable: false } => {
                            format!("ref {}", expected_ty.display())
                        }
                        LocalKind::ParamRef { mutable: true } => {
                            format!("mut ref {}", expected_ty.display())
                        }
                        LocalKind::Local => expected_ty.display(),
                    };
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            param.span,
                            format!(
                                "method `{}` parameter `{}` does not match trait `{}` signature `{}`",
                                member.name, param.name, decl.trait_name, expected_sig.name
                            ),
                        )
                        .with_hint(format!(
                            "expected `{} : {}`",
                            expected_name, expected_text
                        )),
                    );
                    signature_ok = false;
                }
            }
            let expected_ret = expected_sig.ret_ty.substitute(&subst);
            if sig.ret_ty != expected_ret {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        sig.ret_span.unwrap_or(member.name_span),
                        format!(
                            "method `{}` return type `{}` does not match trait `{}` signature `{}` (`{}`)",
                            member.name,
                            sig.ret_ty.display(),
                            decl.trait_name,
                            expected_sig.name,
                            expected_ret.display()
                        ),
                    )
                    .with_hint("match the trait method return type exactly"),
                );
                signature_ok = false;
            }
            if !signature_ok {
                accepted_impls[impl_idx] = false;
            }
        }
        for expected_sig in &trait_def.methods {
            if !seen.contains(&expected_sig.name) {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        decl.trait_span,
                        format!(
                            "impl `{} for {}` is missing trait method `{}`",
                            decl.trait_name, decl.type_name, expected_sig.name
                        ),
                    )
                    .with_hint(format!(
                        "add `def {}.{}(...)` matching the trait signature",
                        decl.type_name, expected_sig.name
                    )),
                );
                accepted_impls[impl_idx] = false;
            }
        }
    }

    // Extern signatures use the same type resolution, but only ABI-safe value
    // types are accepted. The C ABI symbol name is the octo declaration name.
    let mut extern_sigs: Vec<ExternSig> = Vec::with_capacity(extern_decls.len());
    let mut extern_by_name: HashMap<String, ExternId> = HashMap::new();
    for (index, &(block, function, module_idx)) in extern_decls.iter().enumerate() {
        let scope = &scopes[module_idx];
        let ret_ty = match &function.ret {
            Some(ann) => resolve_type_ann(
                ann,
                false,
                &scope.struct_names,
                &scope.enum_names,
                &type_arities,
                &empty_type_params,
                &mut diags,
            ),
            None => Ty::None,
        };
        let rust_extern = block.abi == "Rust";
        let ret_span = function
            .ret
            .as_ref()
            .map(|ann| ann.span)
            .unwrap_or(function.name_span);
        if rust_extern && ret_ty != Ty::None && !is_rust_abi_ret_type(&ret_ty) {
            let (message, hint) = if ret_ty == Ty::Str {
                (
                    "extern return type `Str` is not supported by the native Rust ABI".to_string(),
                    "return `Int` or `Bool`, or use `extern \"C\"` for owned `Str` returns",
                )
            } else {
                (
                    format!(
                        "extern return type `{}` is not supported by the native Rust ABI",
                        ret_ty.display()
                    ),
                    "supported Rust ABI types are `Int`, `Bool`, and borrowed `Str` parameters",
                )
            };
            diags.push(Diagnostic::new(Code::Extern, ret_span, message).with_hint(hint));
        } else if !rust_extern && ret_ty != Ty::None && !c_abi_signature_type_ok(&ret_ty, defs) {
            diags.push(
                Diagnostic::new(
                    Code::Extern,
                    ret_span,
                    format!(
                        "extern return type `{}` is not supported by the C ABI bridge",
                        ret_ty.display()
                    ),
                )
                .with_hint(
                    "supported C ABI types are `Int`, `Bool`, `Str`, `Option[Int]`, `Option[Bool]`, `Option[Option[Int]]`, `Option[Option[Bool]]`, `Option[Option[Option[Int]]]`, `Option[Option[Option[Bool]]]`, `Option[Option[Option[Option[Int]]]]`, `Option[Option[Option[Option[Bool]]]]`, `Option[Str]`, `Option[List[T]]`, `Result[T, E]` with `Int`/`Bool` payloads, `Result[Str, Str]`, or mixed scalar/`Str` payloads (standalone, `List[Result[...]]` rows, and `Option[...]`/`List[Option[...]]` compositions), `Option[Result[Str, Str]]`, `Result[Option[Str], Option[Str]]`, `Result[Option[Str], Str]`, and `Result[Str, Option[Str]]` (values, `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), `Option[Result[Option[Str], Option[Str]]]`, `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]` (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), and depth-two-through-sixty-three `Option[Option[Str]]` values and `List[Option[...]]` rows, nested `List[T]` of the scalar/string types, `List[T]` of scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf, standalone scalar- or affine-payload user enums, `Option`/`Result` over scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf (standalone and `List[Option[...]]`/`List[Result[...]]` rows), `Option`/`Result` over built-in scalar `Option`/`Result` payloads (standalone and `List[Option[...]]`/`List[Result[...]]` rows), mixed plain `Int`/`Bool` and enum-shaped scalar `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), mixed plain `Int`/`Bool` and user-struct `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), nested enum-shaped `Option`/`Result` compositions over nested scalar option chains, plain scalars and `Str`, nested `Option[...]` string chains up to depth 63, `List[T]` of C-ABI-safe element types, scalar/affine-payload user enums, user structs, structural tuples, or fixed-width scalar vectors as enum-shaped sides (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), scalar user structs with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or scalar-payload user enum fields (flattened to one C word per scalar leaf or embedded enum row word; standalone values and list elements, scalar-field structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, and `Option[List[...]]` compositions), affine user structs with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields and at least one `Str` leaf (standalone values and list elements, including nested lists, and affine user structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), fixed-width scalar vectors `Vector[Int|Bool, N]` with `1 <= N <= 16` (standalone values, list elements, nested lists, and scalar vectors also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), scalar structural tuples with `Int`/`Bool`, nested scalar tuple, fixed-width scalar vector, scalar user struct, or scalar-payload user enum elements (at least two elements per tuple, flattened to one C word per scalar leaf or vector lane; standalone values and list elements, scalar structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), and affine structural tuples with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum elements and at least one `Str` element (at least two elements per tuple; standalone values and list elements, affine structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads)",
                ),
            );
        }
        let mut params = Vec::new();
        for param in &function.params {
            let (ty, mode) = resolve_param_type(
                &param.ty,
                &scope.struct_names,
                &scope.enum_names,
                &type_arities,
                &empty_type_params,
                &mut diags,
            );
            if param.pattern.is_some() {
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        param.name_span,
                        "extern parameter patterns are not supported",
                    )
                    .with_hint("extern declarations require plain `name: Type` parameters"),
                );
            }
            if mode != ParamMode::Value {
                let hint = if rust_extern {
                    "native Rust ABI passes values by value; copy or pass an owned aggregate"
                } else {
                    "pass values by value; use a Rust bridge for mutable state"
                };
                diags.push(
                    Diagnostic::new(
                        Code::Extern,
                        param.ty.span,
                        format!("extern parameter `{}` cannot be a reference", param.name),
                    )
                    .with_hint(hint),
                );
            } else if if rust_extern {
                !is_rust_abi_type(&ty)
            } else {
                !c_abi_signature_type_ok(&ty, defs)
            } {
                let (message, hint) = if rust_extern {
                    (
                        format!(
                            "extern parameter `{}` has unsupported Rust ABI type `{}`",
                            param.name,
                            ty.display()
                        ),
                        "supported Rust ABI types are `Int`, `Bool`, and `Str`",
                    )
                } else {
                    (
                        format!(
                            "extern parameter `{}` has unsupported C ABI type `{}`",
                            param.name,
                            ty.display()
                        ),
                        "supported C ABI types are `Int`, `Bool`, `Str`, `Option[Int]`, `Option[Bool]`, `Option[Option[Int]]`, `Option[Option[Bool]]`, `Option[Option[Option[Int]]]`, `Option[Option[Option[Bool]]]`, `Option[Option[Option[Option[Int]]]]`, `Option[Option[Option[Option[Bool]]]]`, `Option[Str]`, `Option[List[T]]`, `Result[T, E]` with `Int`/`Bool` payloads, `Result[Str, Str]`, or mixed scalar/`Str` payloads (standalone, `List[Result[...]]` rows, and `Option[...]`/`List[Option[...]]` compositions), `Option[Result[Str, Str]]`, `Result[Option[Str], Option[Str]]`, `Result[Option[Str], Str]`, and `Result[Str, Option[Str]]` (values, `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), `Option[Result[Option[Str], Option[Str]]]`, `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]` (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), and depth-two-through-sixty-three `Option[Option[Str]]` values and `List[Option[...]]` rows, nested `List[T]` of the scalar/string types, `List[T]` of scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf, standalone scalar- or affine-payload user enums, `Option`/`Result` over scalar-payload user enums with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or nested scalar-payload user enum fields per variant (flattened to one C word per scalar leaf or embedded enum row word) or affine-payload user enums with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields per variant and at least one `Str` leaf (standalone and `List[Option[...]]`/`List[Result[...]]` rows), `Option`/`Result` over built-in scalar `Option`/`Result` payloads (standalone and `List[Option[...]]`/`List[Result[...]]` rows), mixed plain `Int`/`Bool` and enum-shaped scalar `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), mixed plain `Int`/`Bool` and user-struct `Result` payloads (standalone and `List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), nested enum-shaped `Option`/`Result` compositions over nested scalar option chains, plain scalars and `Str`, nested `Option[...]` string chains up to depth 63, `List[T]` of C-ABI-safe element types, scalar/affine-payload user enums, user structs, structural tuples, or fixed-width scalar vectors as enum-shaped sides (standalone and `List[...]` rows, nested lists, and `Option[List[...]]` compositions), scalar user structs with `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, or scalar-payload user enum fields (flattened to one C word per scalar leaf or embedded enum row word; standalone values and list elements, scalar-field structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, and `Option[List[...]]` compositions), affine user structs with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum fields and at least one `Str` leaf (standalone values and list elements, including nested lists, and affine user structs also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows, nested lists, and `Option[List[...]]` compositions), fixed-width scalar vectors `Vector[Int|Bool, N]` with `1 <= N <= 16` (standalone values, list elements, nested lists, and scalar vectors also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), scalar structural tuples with `Int`/`Bool`, nested scalar tuple, fixed-width scalar vector, scalar user struct, or scalar-payload user enum elements (at least two elements per tuple, flattened to one C word per scalar leaf or vector lane; standalone values and list elements, scalar structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads), and affine structural tuples with `Str`, `Int`/`Bool`, nested scalar user struct, scalar structural tuple, fixed-width scalar vector, nested affine user struct, affine-payload user enum, or scalar-payload user enum elements and at least one `Str` element (at least two elements per tuple; standalone values and list elements, affine structural tuples also as `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]` rows over those payloads)",
                    )
                };
                diags.push(Diagnostic::new(Code::Extern, param.ty.span, message).with_hint(hint));
            }
            params.push(ParamSig {
                name: param.name.clone(),
                ty,
                mode,
                span: param.name_span,
            });
        }
        if accepted_externs[index] {
            extern_by_name.insert(function.name.clone(), index as ExternId);
        }
        extern_sigs.push(ExternSig { params, ret_ty });
    }

    let function_modules: Vec<usize> = all_functions.iter().map(|(_, module)| *module).collect();
    let function_public: Vec<bool> = all_functions
        .iter()
        .enumerate()
        .map(|(index, (function, _))| {
            function.visible
                || impl_member[index].is_some_and(|impl_idx| {
                    let decl = all_impls[impl_idx].0;
                    trait_info
                        .get(&decl.trait_name)
                        .is_some_and(|(_, visible)| *visible)
                })
        })
        .collect();
    let mut module_methods: Vec<HashMap<(String, String), FunctionId>> =
        vec![HashMap::new(); module_count];
    let mut module_associated: Vec<HashMap<(String, String), FunctionId>> =
        vec![HashMap::new(); module_count];
    for module_idx in 0..module_count {
        let scope = &scopes[module_idx];
        for ((owner, member), &id) in &methods_by_key {
            let fid = id as usize;
            if (function_modules[fid] == module_idx || function_public[fid])
                && (scope.struct_names.contains(owner) || scope.enum_names.contains(owner))
            {
                module_methods[module_idx].insert((owner.clone(), member.clone()), id);
            }
        }
        for ((owner, member), &id) in &associated_by_key {
            let fid = id as usize;
            if (function_modules[fid] == module_idx || function_public[fid])
                && (scope.struct_names.contains(owner) || scope.enum_names.contains(owner))
            {
                module_associated[module_idx].insert((owner.clone(), member.clone()), id);
            }
        }
    }

    let mut module_exports: Vec<ModuleExports> = (0..module_count)
        .map(|_| ModuleExports::default())
        .collect();
    for (name, info) in &type_info {
        if info.public {
            module_exports[info.module]
                .types
                .insert(name.clone(), info.kind);
        } else {
            module_exports[info.module].private.insert(name.clone());
        }
    }
    for (index, &(decl, module_idx)) in all_consts.iter().enumerate() {
        if !accepted_consts[index] {
            continue;
        }
        if decl.visible {
            if let Some(value) = &evaluated_consts[index] {
                module_exports[module_idx]
                    .constants
                    .insert(decl.name.clone(), value.clone());
            }
        } else {
            module_exports[module_idx].private.insert(decl.name.clone());
        }
    }
    for (index, &(function, module_idx)) in all_functions.iter().enumerate() {
        if !accepted_functions[index] || function.method_of.is_some() {
            continue;
        }
        if function.visible {
            module_exports[module_idx]
                .functions
                .insert(function.name.clone(), index as FunctionId);
        } else {
            module_exports[module_idx]
                .private
                .insert(function.name.clone());
        }
    }

    for (module_idx, module) in modules.iter().enumerate() {
        if module_idx == entry_module {
            continue;
        }
        for test in &module.program.tests {
            diags.push(
                Diagnostic::new(
                    Code::Import,
                    test.name_span,
                    "tests are only allowed in the entry module",
                )
                .with_hint("move `test` declarations to the entry file"),
            );
        }
    }

    let entry_module_name = modules[entry_module].name.clone();
    let entry_source = modules[entry_module].source;
    let entry_tests = &modules[entry_module].program.tests;
    let entry_by_name = &scopes[entry_module].by_name;
    let has_exports = all_functions
        .iter()
        .any(|(function, _)| function.export.is_some());
    let synthetic_main =
        !entry_by_name.contains_key("main") && (!entry_tests.is_empty() || has_exports);
    let main_id = match entry_by_name.get("main") {
        Some(&id) => {
            let main_sig = &sigs[id as usize];
            if !main_sig.params.is_empty() {
                diags.push(
                    Diagnostic::new(
                        Code::Name,
                        main_sig.params[0].span,
                        "`main` must take no parameters",
                    )
                    .with_hint("define `def main():`"),
                );
            }
            if main_sig.ret_ty != Ty::None {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        main_sig.ret_span.unwrap_or(main_sig.name_span),
                        "`main` must return None",
                    )
                    .with_hint("remove the return annotation from `main`"),
                );
            }
            id
        }
        None if synthetic_main => u32::MAX,
        None => {
            diags.push(
                Diagnostic::new(Code::Name, Span::new(1, 1), "missing `main` function")
                    .with_hint("define `def main():`"),
            );
            return Err(diags);
        }
    };

    let function_symbols: Vec<String> = all_functions
        .iter()
        .map(|(function, module_idx)| {
            if *module_idx == entry_module {
                format!("octo_fn_{}", function.name)
            } else {
                let module_name = module_names[*module_idx];
                format!(
                    "octo_fn_m{}_{}_{}",
                    module_name.len(),
                    module_name,
                    function.name
                )
            }
        })
        .collect();
    let mut seen_symbols: HashMap<String, Span> = HashMap::new();
    let mut hir_functions = Vec::new();
    for (index, &(function, module_idx)) in all_functions.iter().enumerate() {
        let sig = &sigs[index];
        let scope = &scopes[module_idx];
        let diagnostics_before = diags.len();
        let type_params_map: HashMap<String, Ty> = function
            .type_params
            .iter()
            .map(|tp| (tp.name.clone(), Ty::Param(tp.name.clone())))
            .collect();
        let type_param_bounds: HashMap<String, Vec<String>> = function
            .type_params
            .iter()
            .map(|tp| {
                (
                    tp.name.clone(),
                    tp.bounds.iter().map(|b| b.name.clone()).collect(),
                )
            })
            .collect();
        let mut ctx = FnCtx {
            ret_ty: sig.ret_ty.clone(),
            locals: Vec::new(),
            scopes: vec![Scope::default()],
            loop_depth: 0,
            loop_counter: 0,
            diags: &mut diags,
            by_name: &scope.by_name,
            methods: &module_methods[module_idx],
            associated: &module_associated[module_idx],
            sigs: &sigs,
            extern_by_name: &extern_by_name,
            extern_sigs: &extern_sigs,
            defs,
            struct_names: &scope.struct_names,
            enum_names: &scope.enum_names,
            type_arities: &type_arities,
            constants: &resolved_constants[module_idx],
            module_aliases: &module_aliases[module_idx],
            module_exports: &module_exports,
            current_module: module_names[module_idx].to_string(),
            type_params: type_params_map,
            type_param_bounds,
            trait_defs: &trait_defs,
            in_scope_traits: &scope.traits,
            in_ensures: false,
            has_result: false,
        };

        let mut param_ids = Vec::new();
        let mut seen_params = HashSet::new();
        let mut param_prologue: Vec<hir::Stmt> = Vec::new();
        for (param_ast, param_sig) in function.params.iter().zip(&sig.params) {
            let kind = match param_sig.mode {
                ParamMode::Value => LocalKind::ParamValue,
                ParamMode::Ref => LocalKind::ParamRef { mutable: false },
                ParamMode::MutRef => LocalKind::ParamRef { mutable: true },
            };
            if let Some(pattern) = &param_ast.pattern {
                if !function.requires.is_empty() || !function.ensures.is_empty() {
                    ctx.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            param_ast.name_span,
                            "tuple parameter patterns are not supported on functions with requires/ensures clauses",
                        )
                        .with_hint("use a plain parameter and destructure it in the body"),
                    );
                }
                let id = ctx.declare(
                    &param_ast.name,
                    param_sig.ty.clone(),
                    param_ast.name_span,
                    kind,
                    true,
                );
                param_ids.push(id);
                let mut entries = Vec::new();
                let mut path = Vec::new();
                let ok = ctx.collect_destructure_pattern(
                    pattern,
                    &param_sig.ty,
                    &mut path,
                    &mut entries,
                );
                if ok {
                    let mut targets = Vec::with_capacity(entries.len());
                    for (path, binding, ty) in entries {
                        let local = match binding {
                            None => None,
                            Some((name, span)) => {
                                let duplicate = !seen_params.insert(name.clone());
                                if duplicate {
                                    ctx.diags.push(
                                        Diagnostic::new(
                                            Code::Name,
                                            span,
                                            format!("duplicate pattern binding `{name}`"),
                                        )
                                        .with_hint("use distinct binding names"),
                                    );
                                }
                                Some(ctx.declare(&name, ty, span, LocalKind::Local, duplicate))
                            }
                        };
                        targets.push(hir::DestructureTarget { path, local });
                    }
                    param_prologue.push(hir::Stmt::Destructure {
                        value: hir::Expr {
                            kind: hir::ExprKind::Local(id),
                            ty: param_sig.ty.clone(),
                            span: param_ast.name_span,
                        },
                        targets,
                    });
                }
                continue;
            }
            let duplicate = !seen_params.insert(param_ast.name.clone());
            if duplicate {
                ctx.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        param_ast.name_span,
                        format!("duplicate parameter `{}`", param_ast.name),
                    )
                    .with_hint("parameter names must be unique"),
                );
            }
            let id = ctx.declare(
                &param_ast.name,
                param_sig.ty.clone(),
                param_ast.name_span,
                kind,
                duplicate,
            );
            param_ids.push(id);
        }
        let requires = ctx.resolve_clauses(&function.requires, "requires");

        let result_local =
            if !function.ensures.is_empty() && matches!(sig.ret_ty, Ty::Int | Ty::Bool) {
                let id = ctx.declare(
                    "result",
                    sig.ret_ty.clone(),
                    function.name_span,
                    LocalKind::Local,
                    true,
                );
                ctx.push_scope();
                ctx.scopes
                    .last_mut()
                    .expect("scope stack is never empty")
                    .names
                    .insert("result".to_string(), id);
                Some(id)
            } else {
                None
            };
        ctx.in_ensures = true;
        ctx.has_result = result_local.is_some();
        let ensures = ctx.resolve_clauses(&function.ensures, "ensures");
        ctx.in_ensures = false;
        ctx.has_result = false;
        if result_local.is_some() {
            ctx.pop_scope();
        }

        let body = ctx.resolve_stmts(&function.body);
        let root_locals = ctx
            .scopes
            .first()
            .map(|scope| scope.locals.clone())
            .unwrap_or_default();
        let locals = ctx.locals;
        let loop_counter = ctx.loop_counter;
        let _ = loop_counter;

        let mut body_stmts = param_prologue;
        body_stmts.extend(body);
        let body = vec![hir::Stmt::Block {
            locals: root_locals,
            body: body_stmts,
        }];

        if sig.ret_ty != Ty::None && ctx.diags.len() == diagnostics_before && !always_returns(&body)
        {
            ctx.diags.push(
                Diagnostic::new(
                    Code::Type,
                    sig.name_span,
                    format!(
                        "function `{}` can finish without returning a value",
                        sig.name
                    ),
                )
                .with_hint("add a `return` on every path"),
            );
        }

        if accepted_functions[index] {
            check_symbol_collision(
                &mut seen_symbols,
                &function_symbols[index],
                function.name_span,
                &mut diags,
            );
        }
        hir_functions.push(hir::Function {
            name: function.name.clone(),
            module: module_names[module_idx].to_string(),
            visible: function.visible,
            symbol: function_symbols[index].clone(),
            type_params: function
                .type_params
                .iter()
                .map(|tp| tp.name.clone())
                .collect(),
            type_param_bounds: function
                .type_params
                .iter()
                .map(|tp| tp.bounds.iter().map(|b| b.name.clone()).collect())
                .collect(),
            export_abi: function.export.as_ref().map(|spec| spec.abi.clone()),
            params: param_ids,
            ret_ty: sig.ret_ty.clone(),
            result_local,
            requires,
            ensures,
            locals,
            body,
        });
    }

    let main_id = if synthetic_main {
        let id = hir_functions.len() as FunctionId;
        let symbol = "octo_fn_main".to_string();
        check_symbol_collision(
            &mut seen_symbols,
            &symbol,
            Span::with_source(entry_source, 1, 1),
            &mut diags,
        );
        hir_functions.push(hir::Function {
            name: "main".to_string(),
            module: entry_module_name.clone(),
            visible: false,
            symbol,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            export_abi: None,
            params: Vec::new(),
            ret_ty: Ty::None,
            result_local: None,
            requires: Vec::new(),
            ensures: Vec::new(),
            locals: Vec::new(),
            body: Vec::new(),
        });
        id
    } else {
        main_id
    };

    let entry_scope = &scopes[entry_module];
    let mut hir_tests = Vec::new();
    let mut seen_tests = HashSet::new();
    for (index, test) in entry_tests.iter().enumerate() {
        if !seen_tests.insert(test.name.clone()) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    test.name_span,
                    format!("duplicate test name `{}`", test.name),
                )
                .with_hint("test names must be unique within a program"),
            );
        }
        let mut ctx = FnCtx {
            ret_ty: Ty::None,
            locals: Vec::new(),
            scopes: vec![Scope::default()],
            loop_depth: 0,
            loop_counter: 0,
            diags: &mut diags,
            by_name: &entry_scope.by_name,
            methods: &module_methods[entry_module],
            associated: &module_associated[entry_module],
            sigs: &sigs,
            extern_by_name: &extern_by_name,
            extern_sigs: &extern_sigs,
            defs,
            struct_names: &entry_scope.struct_names,
            enum_names: &entry_scope.enum_names,
            type_arities: &type_arities,
            constants: &resolved_constants[entry_module],
            module_aliases: &module_aliases[entry_module],
            module_exports: &module_exports,
            current_module: module_names[entry_module].to_string(),
            type_params: HashMap::new(),
            type_param_bounds: HashMap::new(),
            trait_defs: &trait_defs,
            in_scope_traits: &entry_scope.traits,
            in_ensures: false,
            has_result: false,
        };
        let body = ctx.resolve_stmts(&test.body);
        let root_locals = ctx
            .scopes
            .first()
            .map(|scope| scope.locals.clone())
            .unwrap_or_default();
        let locals = ctx.locals;
        let function_id = hir_functions.len() as FunctionId;
        let symbol = format!("octo_fn___octo_test_{index}");
        check_symbol_collision(&mut seen_symbols, &symbol, test.name_span, &mut diags);
        hir_functions.push(hir::Function {
            name: format!("__octo_test_{index}"),
            module: entry_module_name.clone(),
            visible: false,
            symbol,
            type_params: Vec::new(),
            type_param_bounds: Vec::new(),
            export_abi: None,
            params: Vec::new(),
            ret_ty: Ty::None,
            result_local: None,
            requires: Vec::new(),
            ensures: Vec::new(),
            locals,
            body: vec![hir::Stmt::Block {
                locals: root_locals,
                body,
            }],
        });
        hir_tests.push(hir::TestDef {
            name: test.name.clone(),
            name_span: test.name_span,
            function: function_id,
        });
    }

    let hir_externs = extern_decls
        .iter()
        .enumerate()
        .map(
            |(index, &(block, function, module_idx))| hir::ExternFunction {
                name: function.name.clone(),
                abi: block.abi.clone(),
                module: module_names[module_idx].to_string(),
                params: extern_sigs[index]
                    .params
                    .iter()
                    .map(|param| param.ty.clone())
                    .collect(),
                ret_ty: extern_sigs[index].ret_ty.clone(),
                span: function.name_span,
            },
        )
        .collect();
    let hir_constants: Vec<hir::ConstDef> = all_consts
        .iter()
        .enumerate()
        .filter_map(|(index, &(decl, module_idx))| {
            if !accepted_consts[index] {
                return None;
            }
            let value = evaluated_consts[index].clone()?;
            Some(hir::ConstDef {
                name: decl.name.clone(),
                module: module_names[module_idx].to_string(),
                visible: decl.visible,
                ty: value.ty(),
                value,
                span: decl.name_span,
            })
        })
        .collect();

    if diags.is_empty() {
        let module_names_owned: Vec<String> = module_names
            .iter()
            .map(|name| (*name).to_string())
            .collect();
        let module_imports: Vec<Vec<(String, bool)>> = modules
            .iter()
            .map(|module| {
                module
                    .imports
                    .iter()
                    .map(|edge| (edge.module.clone(), edge.visible))
                    .collect()
            })
            .collect();
        let mut program = hir::Program {
            sources: sources.to_vec(),
            interfaces: Vec::new(),
            structs,
            enums,
            traits: all_traits
                .iter()
                .enumerate()
                .filter(|(index, _)| accepted_traits[*index])
                .filter_map(|(_, (decl, _))| trait_defs.get(&decl.name).cloned())
                .collect(),
            impls: all_impls
                .iter()
                .enumerate()
                .filter(|(index, _)| accepted_impls[*index])
                .map(|(_, (decl, module_idx))| hir::ImplDef {
                    trait_name: decl.trait_name.clone(),
                    type_name: decl.type_name.clone(),
                    type_params: decl.type_params.iter().map(|tp| tp.name.clone()).collect(),
                    type_param_bounds: decl
                        .type_params
                        .iter()
                        .map(|tp| tp.bounds.iter().map(|b| b.name.clone()).collect())
                        .collect(),
                    module: module_names[*module_idx].to_string(),
                    span: decl.span,
                })
                .collect(),
            constants: hir_constants,
            functions: hir_functions,
            externs: hir_externs,
            main: main_id,
            tests: hir_tests,
        };
        program.interfaces =
            crate::interface::build(&program, &module_names_owned, &module_imports).map_err(
                |message| {
                    vec![Diagnostic::new(
                        Code::Name,
                        Span::new(1, 1),
                        format!("internal error: {message}"),
                    )]
                },
            )?;
        monomorphize(program).map_err(|mut errors| {
            errors.sort_by_key(|d| (d.span, d.code.as_str()));
            errors
        })
    } else {
        diags.sort_by_key(|d| (d.span, d.code.as_str()));
        Err(diags)
    }
}

#[derive(Default)]
struct Scope {
    names: HashMap<String, LocalId>,
    locals: Vec<LocalId>,
}

struct FnCtx<'a> {
    ret_ty: Ty,
    locals: Vec<hir::Local>,
    scopes: Vec<Scope>,
    loop_depth: usize,
    loop_counter: u32,
    diags: &'a mut Vec<Diagnostic>,
    by_name: &'a HashMap<String, FunctionId>,
    methods: &'a HashMap<(String, String), FunctionId>,
    associated: &'a HashMap<(String, String), FunctionId>,
    sigs: &'a [FuncSig],
    extern_by_name: &'a HashMap<String, ExternId>,
    extern_sigs: &'a [ExternSig],
    defs: TypeDefs<'a>,
    struct_names: &'a HashSet<String>,
    enum_names: &'a HashSet<String>,
    type_arities: &'a HashMap<String, usize>,
    constants: &'a HashMap<String, hir::ConstValue>,
    module_aliases: &'a HashMap<String, usize>,
    module_exports: &'a [ModuleExports],
    current_module: String,
    type_params: HashMap<String, Ty>,
    type_param_bounds: HashMap<String, Vec<String>>,
    trait_defs: &'a HashMap<String, hir::TraitDef>,
    in_scope_traits: &'a HashSet<String>,
    in_ensures: bool,
    has_result: bool,
}

impl<'a> FnCtx<'a> {
    fn resolve_clauses(&mut self, clauses: &[ast::Clause], keyword: &str) -> Vec<hir::Clause> {
        let mut out = Vec::new();
        for clause in clauses {
            let Some(expr) = self.resolve_expr(&clause.expr, Some(&Ty::Bool)) else {
                continue;
            };
            if expr.ty != Ty::Bool {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        format!(
                            "`{keyword}` clause must be Bool, found `{}`",
                            expr.ty.display()
                        ),
                    )
                    .with_hint("contracts and invariants are boolean expressions"),
                );
                continue;
            }
            out.push(hir::Clause {
                span: clause.span,
                text: format_clause(&clause.expr),
                expr,
            });
        }
        out
    }

    fn lookup(&self, name: &str) -> Option<LocalId> {
        for scope in self.scopes.iter().rev() {
            if let Some(id) = scope.names.get(name) {
                return Some(*id);
            }
        }
        None
    }

    /// Resolve a module alias qualifier, respecting local-variable shadowing (D131).
    fn alias_target(&self, expr: &Expr) -> Option<(String, usize)> {
        if let Expr::Ident(name, _) = expr
            && self.lookup(name).is_none()
            && let Some(&target) = self.module_aliases.get(name)
        {
            return Some((name.clone(), target));
        }
        None
    }

    fn emit_alias_member_diag(&mut self, alias: &str, member: &str, target: usize, span: Span) {
        let message = if self.module_exports[target].private.contains(member) {
            format!(
                "member `{member}` is private and cannot be accessed through module alias `{alias}`"
            )
        } else {
            format!("module alias `{alias}` has no member `{member}`")
        };
        let hint = if self.module_exports[target].private.contains(member) {
            "mark the declaration `pub` in the imported module or move the use into that module"
        } else {
            "only public functions, constants, and types of the imported module are accessible as `alias.name`"
        };
        self.diags
            .push(Diagnostic::new(Code::Name, span, message).with_hint(hint));
    }

    fn const_literal(value: &hir::ConstValue, span: Span) -> hir::Expr {
        let (kind, ty) = match value {
            hir::ConstValue::Int(value) => (hir::ExprKind::Int(*value), Ty::Int),
            hir::ConstValue::Bool(value) => (hir::ExprKind::Bool(*value), Ty::Bool),
            hir::ConstValue::Str(value) => (hir::ExprKind::Str(value.clone()), Ty::Str),
        };
        hir::Expr { kind, ty, span }
    }

    fn check_struct_constructible(&mut self, name: &str, def: &hir::StructDef, span: Span) -> bool {
        if def.module.as_str() == self.current_module.as_str() {
            return true;
        }
        if let Some(field) = def.fields.iter().find(|field| !field.visible) {
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    span,
                    format!(
                        "cannot construct struct `{name}` from outside module `{}`: field `{}` is private",
                        def.module, field.name
                    ),
                )
                .with_hint(format!(
                    "mark the field `pub` in module `{}` or provide a public constructor function",
                    def.module
                )),
            );
            return false;
        }
        true
    }

    fn declare(
        &mut self,
        name: &str,
        ty: Ty,
        span: Span,
        kind: LocalKind,
        hidden: bool,
    ) -> LocalId {
        let id = self.locals.len() as LocalId;
        self.locals.push(hir::Local {
            name: name.to_string(),
            ty,
            span,
            hidden,
            kind,
        });
        let scope = self.scopes.last_mut().expect("scope stack is never empty");
        scope.locals.push(id);
        if !hidden {
            scope.names.insert(name.to_string(), id);
        }
        id
    }

    fn push_scope(&mut self) {
        self.scopes.push(Scope::default());
    }

    fn pop_scope(&mut self) -> Vec<LocalId> {
        self.scopes
            .pop()
            .expect("scope stack is never empty")
            .locals
    }

    fn resolve_block(&mut self, stmts: &[Stmt]) -> Vec<hir::Stmt> {
        self.push_scope();
        let body = self.resolve_stmts(stmts);
        let locals = self.pop_scope();
        vec![hir::Stmt::Block { locals, body }]
    }

    fn resolve_stmts(&mut self, stmts: &[Stmt]) -> Vec<hir::Stmt> {
        let mut out = Vec::new();
        for stmt in stmts {
            if let Some(lowered) = self.resolve_stmt(stmt) {
                out.push(lowered);
            }
        }
        out
    }

    fn resolve_stmt(&mut self, stmt: &Stmt) -> Option<hir::Stmt> {
        match stmt {
            Stmt::Assign {
                name,
                name_span,
                annotation,
                value,
            } => {
                let existing = self.lookup(name);
                let mut declared_ty: Option<Ty> = None;
                if let Some(ann) = annotation {
                    let ty = resolve_type_ann(
                        ann,
                        false,
                        self.struct_names,
                        self.enum_names,
                        self.type_arities,
                        &self.type_params,
                        self.diags,
                    );
                    if ty == Ty::None {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                ann.span,
                                format!("variable `{name}` cannot have type None"),
                            )
                            .with_hint("use a value type"),
                        );
                    }
                    if existing.is_some() {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *name_span,
                                format!("variable `{name}` is already declared"),
                            )
                            .with_hint("assign without a type annotation"),
                        );
                    } else {
                        declared_ty = Some(ty);
                    }
                }
                let expected = declared_ty
                    .clone()
                    .or_else(|| existing.map(|id| self.locals[id as usize].ty.clone()));
                let expr = self.resolve_expr(value, expected.as_ref())?;
                if expr.ty == Ty::None {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            expr.span,
                            "cannot assign a value of type None",
                        )
                        .with_hint("call statements returning None cannot be used as values"),
                    );
                    return None;
                }
                if let Some(target_ty) = declared_ty {
                    if expr.ty != target_ty {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                expr.span,
                                format!(
                                    "cannot assign `{}` to variable `{name}` of type `{}`",
                                    expr.ty.display(),
                                    target_ty.display()
                                ),
                            )
                            .with_hint("variables have a fixed type once declared"),
                        );
                        return None;
                    }
                    let id = self.declare(name, target_ty, *name_span, LocalKind::Local, false);
                    Some(hir::Stmt::Assign {
                        local: id,
                        expr,
                        span: *name_span,
                    })
                } else if let Some(id) = existing {
                    let existing_ty = self.locals[id as usize].ty.clone();
                    if existing_ty != expr.ty {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *name_span,
                                format!(
                                    "cannot assign `{}` to variable `{name}` of type `{}`",
                                    expr.ty.display(),
                                    existing_ty.display()
                                ),
                            )
                            .with_hint("variables have a fixed type once declared"),
                        );
                        return None;
                    }
                    Some(hir::Stmt::Assign {
                        local: id,
                        expr,
                        span: *name_span,
                    })
                } else {
                    let id =
                        self.declare(name, expr.ty.clone(), *name_span, LocalKind::Local, false);
                    Some(hir::Stmt::Assign {
                        local: id,
                        expr,
                        span: *name_span,
                    })
                }
            }
            Stmt::AssignPlace {
                target,
                value,
                span,
            } => {
                if let Expr::Index {
                    base,
                    index,
                    span: idx_span,
                } = target
                {
                    let base_hir = self.resolve_expr(base, None)?;
                    if let Some(owner) = user_owner(&base_hir.ty) {
                        if let Some(&id) = self
                            .methods
                            .get(&(owner.clone(), "op_index_set".to_string()))
                        {
                            return self.resolve_custom_index_set(
                                base, base_hir, index, value, *idx_span, &owner, id,
                            );
                        }
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *idx_span,
                                format!(
                                    "custom indexing on `{owner}` cannot be assigned; type `{owner}` has no `op_index_set` method"
                                ),
                            )
                            .with_hint(format!(
                                "define `def {owner}.op_index_set(self: mut ref {owner}, index: ..., value: ...):`"
                            )),
                        );
                        return None;
                    }
                    let target_hir =
                        self.resolve_index_place_target(base, base_hir, index, *idx_span)?;
                    return self.finish_assign_place_target(target, target_hir, value, *span);
                }
                let target_hir = self.resolve_place_target(target)?;
                self.finish_assign_place_target(target, target_hir, value, *span)
            }
            Stmt::CompoundAssign {
                target,
                op,
                op_span,
                value,
            } => {
                let target_hir = self.resolve_place_target(target)?;
                let Some(root_id) = target_hir.place_root_local() else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            target.span(),
                            "assignment target must be a variable, field, or list element",
                        )
                        .with_hint("compound assignment cannot target call results or literals"),
                    );
                    return None;
                };
                let root = target_hir.place_root().expect("place root checked above");
                let root_span = root.span;
                let root_local = self.locals[root_id as usize].clone();
                if matches!(root_local.kind, LocalKind::ParamRef { mutable: false }) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Ownership,
                            root_span,
                            format!(
                                "cannot assign to `{}`: it is an immutable reference",
                                root_local.name
                            ),
                        )
                        .with_hint("declare the parameter as `mut ref T`"),
                    );
                    return None;
                }
                let target_ty = target_hir.ty.clone();
                if target_ty == Ty::None {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            target.span(),
                            "cannot assign to a value of type None",
                        )
                        .with_hint("call statements returning None cannot be used as values"),
                    );
                    return None;
                }
                let op_hir = map_binop(*op);
                let sym = compound_symbol(op_hir);
                if !matches!(target, Expr::Ident(..)) {
                    return self.resolve_operator_compound_place(
                        target,
                        &target_hir,
                        op_hir,
                        &sym,
                        value,
                        *op_span,
                    );
                }
                if let Some(owner) = user_owner(&target_ty) {
                    let method =
                        compound_operator_method(op_hir).expect("compound operator method");
                    let Some(&id) = self.methods.get(&(owner.clone(), method.to_string())) else {
                        let symbol = op_hir.symbol();
                        let mut call = None;
                        if let Some(bin_method) = operator_method(op_hir)
                            && let Some(&id) =
                                self.methods.get(&(owner.clone(), bin_method.to_string()))
                        {
                            if !matches!(target, Expr::Ident(..)) {
                                self.diags.push(
                                    Diagnostic::new(
                                        Code::Type,
                                        target.span(),
                                        format!(
                                            "compound assignment `{sym}` requires a variable target"
                                        ),
                                    )
                                    .with_hint(format!(
                                        "bind the target to a variable or write `x = x {symbol} value`"
                                    )),
                                );
                                return None;
                            }
                            call = Some(self.resolve_binary_operator(
                                op_hir,
                                bin_method,
                                &owner,
                                id,
                                target,
                                target_hir.clone(),
                                value,
                                *op_span,
                                Some(&target_ty),
                            )?);
                        }
                        if call.is_none() {
                            let value_hir = self.resolve_expr(value, None)?;
                            if value_hir.ty == Ty::None {
                                self.diags.push(
                                    Diagnostic::new(
                                        Code::Type,
                                        value_hir.span,
                                        "cannot assign a value of type None",
                                    )
                                    .with_hint(
                                        "call statements returning None cannot be used as values",
                                    ),
                                );
                                return None;
                            }
                            if let Some(in_place_method) = reverse_compound_operator_method(op_hir)
                                && let Some(rhs_owner) = user_owner(&value_hir.ty)
                                && let Some(&id) = self
                                    .methods
                                    .get(&(rhs_owner.clone(), in_place_method.to_string()))
                            {
                                if !matches!(target, Expr::Ident(..)) {
                                    self.diags.push(
                                        Diagnostic::new(
                                            Code::Type,
                                            target.span(),
                                            format!(
                                                "compound assignment `{sym}` requires a variable target"
                                            ),
                                        )
                                        .with_hint(format!(
                                            "bind the target to a variable or write `x = x {symbol} value`"
                                        )),
                                    );
                                    return None;
                                }
                                return self.resolve_reverse_in_place_operator(
                                    &sym,
                                    &rhs_owner,
                                    id,
                                    target,
                                    &target_hir,
                                    value,
                                    value_hir,
                                    *op_span,
                                );
                            }
                            if let Some(rev_method) = reverse_operator_method(op_hir)
                                && let Some(rhs_owner) = user_owner(&value_hir.ty)
                                && let Some(&id) = self
                                    .methods
                                    .get(&(rhs_owner.clone(), rev_method.to_string()))
                            {
                                if !matches!(target, Expr::Ident(..)) {
                                    self.diags.push(
                                        Diagnostic::new(
                                            Code::Type,
                                            target.span(),
                                            format!(
                                                "compound assignment `{sym}` requires a variable target"
                                            ),
                                        )
                                        .with_hint(format!(
                                            "bind the target to a variable or write `x = x {symbol} value`"
                                        )),
                                    );
                                    return None;
                                }
                                call = Some(self.resolve_reverse_binary_operator(
                                    op_hir,
                                    rev_method,
                                    &rhs_owner,
                                    id,
                                    target,
                                    target_hir.clone(),
                                    value,
                                    value_hir,
                                    *op_span,
                                    Some(&target_ty),
                                )?);
                            }
                        }
                        let Some(call) = call else {
                            let bin_method = operator_method(op_hir).unwrap_or(method);
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *op_span,
                                    format!("operator `{sym}` is not defined for `{owner}`"),
                                )
                                .with_hint(format!(
                                    "define `def {owner}.{method}(self: mut ref {owner}, other: ...):` or `def {owner}.{bin_method}(self: ..., other: ...):` or write `target = target {symbol} value`"
                                )),
                            );
                            return None;
                        };
                        if call.ty != target_ty {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *op_span,
                                    format!(
                                        "compound assignment result `{}` does not match target type `{}`",
                                        call.ty.display(),
                                        target_ty.display()
                                    ),
                                )
                                .with_hint("compound assignment must keep the target type"),
                            );
                            return None;
                        }
                        if !matches!(target, Expr::Ident(..)) {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    target.span(),
                                    format!(
                                        "compound assignment `{sym}` requires a variable target"
                                    ),
                                )
                                .with_hint(format!(
                                    "bind the target to a variable or write `x = x {symbol} value`"
                                )),
                            );
                            return None;
                        }
                        let hir::ExprKind::Local(local_id) = target_hir.kind else {
                            unreachable!("variable target resolves to a local")
                        };
                        return Some(hir::Stmt::Assign {
                            local: local_id,
                            expr: call,
                            span: *op_span,
                        });
                    };
                    return self.resolve_in_place_operator(
                        op_hir,
                        &sym,
                        &owner,
                        id,
                        target,
                        &target_hir,
                        value,
                        *op_span,
                    );
                }
                let value_hir = self.resolve_expr(value, Some(&target_ty))?;
                if value_hir.ty == Ty::None {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            value_hir.span,
                            "cannot assign a value of type None",
                        )
                        .with_hint("call statements returning None cannot be used as values"),
                    );
                    return None;
                }
                if builtin_binary_result(op_hir, &target_hir.ty, &value_hir.ty).is_none()
                    && let Some(in_place_method) = reverse_compound_operator_method(op_hir)
                    && let Some(rhs_owner) = user_owner(&value_hir.ty)
                    && let Some(&id) = self
                        .methods
                        .get(&(rhs_owner.clone(), in_place_method.to_string()))
                {
                    if !matches!(target, Expr::Ident(..)) {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                target.span(),
                                format!("compound assignment `{sym}` requires a variable target"),
                            )
                            .with_hint(format!(
                                "bind the target to a variable or write `x = x {} value`",
                                op_hir.symbol()
                            )),
                        );
                        return None;
                    }
                    return self.resolve_reverse_in_place_operator(
                        &sym,
                        &rhs_owner,
                        id,
                        target,
                        &target_hir,
                        value,
                        value_hir,
                        *op_span,
                    );
                }
                if builtin_binary_result(op_hir, &target_hir.ty, &value_hir.ty).is_none()
                    && let Some(rev_method) = reverse_operator_method(op_hir)
                    && let Some(rhs_owner) = user_owner(&value_hir.ty)
                    && let Some(&id) = self
                        .methods
                        .get(&(rhs_owner.clone(), rev_method.to_string()))
                {
                    if !matches!(target, Expr::Ident(..)) {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                target.span(),
                                format!("compound assignment `{sym}` requires a variable target"),
                            )
                            .with_hint(format!(
                                "bind the target to a variable or write `x = x {} value`",
                                op_hir.symbol()
                            )),
                        );
                        return None;
                    }
                    let call = self.resolve_reverse_binary_operator(
                        op_hir,
                        rev_method,
                        &rhs_owner,
                        id,
                        target,
                        target_hir.clone(),
                        value,
                        value_hir,
                        *op_span,
                        Some(&target_ty),
                    )?;
                    if call.ty != target_ty {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *op_span,
                                format!(
                                    "compound assignment result `{}` does not match target type `{}`",
                                    call.ty.display(),
                                    target_ty.display()
                                ),
                            )
                            .with_hint("compound assignment must keep the target type"),
                        );
                        return None;
                    }
                    let hir::ExprKind::Local(local_id) = target_hir.kind else {
                        unreachable!("variable target resolves to a local")
                    };
                    return Some(hir::Stmt::Assign {
                        local: local_id,
                        expr: call,
                        span: *op_span,
                    });
                }
                let result_ty =
                    self.check_binary(op_hir, &target_hir, &value_hir, *op_span, sym)?;
                if result_ty != target_ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *op_span,
                            format!(
                                "compound assignment result `{}` does not match target type `{}`",
                                result_ty.display(),
                                target_ty.display()
                            ),
                        )
                        .with_hint("compound assignment must keep the target type"),
                    );
                    return None;
                }
                Some(hir::Stmt::CompoundAssign {
                    target: target_hir,
                    op: op_hir,
                    value: value_hir,
                    span: *op_span,
                })
            }
            Stmt::Swap {
                first,
                second,
                span,
            } => {
                let first_hir = self.resolve_place_target(first)?;
                let second_hir = self.resolve_place_target(second)?;
                for (target_hir, target_ast) in [(&first_hir, first), (&second_hir, second)] {
                    let Some(root_id) = target_hir.place_root_local() else {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                target_ast.span(),
                                "swap target must be a variable, field, or list element",
                            )
                            .with_hint("write `a, b = b, a`"),
                        );
                        return None;
                    };
                    let root = target_hir.place_root().expect("place root checked above");
                    let root_local = self.locals[root_id as usize].clone();
                    if matches!(root_local.kind, LocalKind::ParamRef { mutable: false }) {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Ownership,
                                root.span,
                                format!(
                                    "cannot assign to `{}`: it is an immutable reference",
                                    root_local.name
                                ),
                            )
                            .with_hint("declare the parameter as `mut ref T`"),
                        );
                        return None;
                    }
                    if target_hir.ty == Ty::None {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                target_ast.span(),
                                "cannot swap a value of type None",
                            )
                            .with_hint("call statements returning None cannot be used as values"),
                        );
                        return None;
                    }
                }
                if first_hir.ty != second_hir.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            second.span(),
                            format!(
                                "cannot swap values of types `{}` and `{}`",
                                first_hir.ty.display(),
                                second_hir.ty.display()
                            ),
                        )
                        .with_hint("both swap targets must have the same type"),
                    );
                    return None;
                }
                Some(hir::Stmt::Swap {
                    first: first_hir,
                    second: second_hir,
                    span: *span,
                })
            }
            Stmt::ParallelAssign {
                targets,
                values,
                span,
            } => {
                let mut target_hirs = Vec::with_capacity(targets.len());
                for target in targets {
                    let target_hir = self.resolve_place_target(target)?;
                    let Some(root_id) = target_hir.place_root_local() else {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                target.span(),
                                "parallel assignment target must be a variable, field, or list element",
                            )
                            .with_hint("write `p1, p2 = e1, e2`"),
                        );
                        return None;
                    };
                    let root = target_hir.place_root().expect("place root checked above");
                    let root_local = self.locals[root_id as usize].clone();
                    if matches!(root_local.kind, LocalKind::ParamRef { mutable: false }) {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Ownership,
                                root.span,
                                format!(
                                    "cannot assign to `{}`: it is an immutable reference",
                                    root_local.name
                                ),
                            )
                            .with_hint("declare the parameter as `mut ref T`"),
                        );
                        return None;
                    }
                    if target_hir.ty == Ty::None {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                target.span(),
                                "cannot assign to a value of type None",
                            )
                            .with_hint("call statements returning None cannot be used as values"),
                        );
                        return None;
                    }
                    target_hirs.push(target_hir);
                }
                let mut value_hirs = Vec::with_capacity(values.len());
                for (value, target_hir) in values.iter().zip(target_hirs.iter()) {
                    let target_ty = target_hir.ty.clone();
                    let value_hir = self.resolve_expr(value, Some(&target_ty))?;
                    if value_hir.ty == Ty::None {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                value_hir.span,
                                "cannot assign a value of type None",
                            )
                            .with_hint("call statements returning None cannot be used as values"),
                        );
                        return None;
                    }
                    if value_hir.ty != target_ty {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                value_hir.span,
                                format!(
                                    "cannot assign `{}` to target of type `{}`",
                                    value_hir.ty.display(),
                                    target_ty.display()
                                ),
                            )
                            .with_hint("variables have a fixed type once declared"),
                        );
                        return None;
                    }
                    value_hirs.push(value_hir);
                }
                Some(hir::Stmt::ParallelAssign {
                    targets: target_hirs,
                    values: value_hirs,
                    span: *span,
                })
            }
            Stmt::Destructure {
                pattern,
                value,
                span: _,
            } => self.resolve_destructure(pattern, value),
            Stmt::Let {
                name,
                name_span,
                annotation,
                value,
                span: _,
            } => {
                let existing = self.lookup(name);
                let mut declared_ty: Option<Ty> = None;
                if let Some(ann) = annotation {
                    let ty = resolve_type_ann(
                        ann,
                        false,
                        self.struct_names,
                        self.enum_names,
                        self.type_arities,
                        &self.type_params,
                        self.diags,
                    );
                    if ty == Ty::None {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                ann.span,
                                format!("variable `{name}` cannot have type None"),
                            )
                            .with_hint("use a value type"),
                        );
                    } else {
                        declared_ty = Some(ty);
                    }
                }
                if existing.is_some() {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Name,
                            *name_span,
                            format!("variable `{name}` is already declared"),
                        )
                        .with_hint("use a distinct name or assign without `let`"),
                    );
                }
                let expected = declared_ty.clone();
                let expr = self.resolve_expr(value, expected.as_ref())?;
                if expr.ty == Ty::None {
                    self.diags.push(
                        Diagnostic::new(Code::Type, expr.span, "cannot bind a value of type None")
                            .with_hint("call statements returning None cannot be used as values"),
                    );
                    return None;
                }
                let binding_ty = match declared_ty {
                    Some(target_ty) => {
                        if expr.ty != target_ty {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *name_span,
                                    format!(
                                        "cannot bind `{}` to variable `{name}` of type `{}`",
                                        expr.ty.display(),
                                        target_ty.display()
                                    ),
                                )
                                .with_hint(
                                    "annotate with the expression's type or remove the type",
                                ),
                            );
                            return None;
                        }
                        target_ty
                    }
                    None => expr.ty.clone(),
                };
                let id = self.declare(
                    name,
                    binding_ty,
                    *name_span,
                    LocalKind::Local,
                    existing.is_some(),
                );
                Some(hir::Stmt::Assign {
                    local: id,
                    expr,
                    span: *name_span,
                })
            }
            Stmt::LetDestructure {
                pattern,
                value,
                span: _,
            } => self.resolve_destructure(pattern, value),
            Stmt::Expr(expr) => Some(hir::Stmt::Expr(self.resolve_expr(expr, None)?)),
            Stmt::Return { value, span } => match self.ret_ty.clone() {
                Ty::None => {
                    if let Some(expr_ast) = value {
                        let _ = self.resolve_expr(expr_ast, None);
                        let err_span = expr_ast.span();
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                err_span,
                                "cannot return a value from a function returning None",
                            )
                            .with_hint("use bare `return`"),
                        );
                        None
                    } else {
                        Some(hir::Stmt::Return {
                            value: None,
                            span: *span,
                        })
                    }
                }
                expected => match value {
                    None => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *span,
                                format!(
                                    "missing return value for function returning `{}`",
                                    expected.display()
                                ),
                            )
                            .with_hint("write `return <expr>`"),
                        );
                        None
                    }
                    Some(expr_ast) => {
                        let expr = self.resolve_expr(expr_ast, Some(&expected))?;
                        if expr.ty != expected {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    expr.span,
                                    format!(
                                        "return value has type `{}`, expected `{}`",
                                        expr.ty.display(),
                                        expected.display()
                                    ),
                                )
                                .with_hint("no implicit conversions"),
                            );
                            return None;
                        }
                        Some(hir::Stmt::Return {
                            value: Some(expr),
                            span: *span,
                        })
                    }
                },
            },
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond = self.resolve_expr(cond, None);
                if let Some(cond_expr) = &cond
                    && cond_expr.ty != Ty::Bool
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            cond_expr.span,
                            format!(
                                "`if` condition must be Bool, found `{}`",
                                cond_expr.ty.display()
                            ),
                        )
                        .with_hint("comparisons and boolean operators produce Bool"),
                    );
                }
                let then_lowered = self.resolve_block(then_body);
                let else_lowered = else_body.as_ref().map(|body| self.resolve_block(body));
                cond.filter(|c| c.ty == Ty::Bool).map(|cond| hir::Stmt::If {
                    cond,
                    then_body: then_lowered,
                    else_body: else_lowered,
                })
            }
            Stmt::While {
                cond,
                invariants,
                body,
            } => {
                let cond = self.resolve_expr(cond, None);
                if let Some(cond_expr) = &cond
                    && cond_expr.ty != Ty::Bool
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            cond_expr.span,
                            format!(
                                "`while` condition must be Bool, found `{}`",
                                cond_expr.ty.display()
                            ),
                        )
                        .with_hint("comparisons and boolean operators produce Bool"),
                    );
                }
                let invariants = self.resolve_clauses(invariants, "invariant");
                self.loop_depth += 1;
                let lowered_body = self.resolve_block(body);
                self.loop_depth -= 1;
                cond.filter(|c| c.ty == Ty::Bool)
                    .map(|cond| hir::Stmt::While {
                        cond,
                        invariants,
                        body: lowered_body,
                    })
            }
            Stmt::ForRange {
                var,
                var_span,
                start,
                end,
                invariants,
                body,
            } => {
                let start = self.resolve_expr(start, None);
                let end = self.resolve_expr(end, None);
                for (expr, which) in [(&start, "start"), (&end, "end")] {
                    if let Some(e) = expr
                        && e.ty != Ty::Int
                    {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                e.span,
                                format!(
                                    "`for` range {which} must be Int, found `{}`",
                                    e.ty.display()
                                ),
                            )
                            .with_hint("ranges use Int bounds, e.g. `0..n`"),
                        );
                    }
                }
                self.push_scope();
                let var_id = self.declare(var, Ty::Int, *var_span, LocalKind::Local, false);
                let invariants = self.resolve_clauses(invariants, "invariant");
                self.loop_depth += 1;
                let lowered_body = self.resolve_block(body);
                self.loop_depth -= 1;
                self.pop_scope();
                let loop_id = self.loop_counter;
                self.loop_counter += 1;
                match (
                    start.filter(|e| e.ty == Ty::Int),
                    end.filter(|e| e.ty == Ty::Int),
                ) {
                    (Some(start), Some(end)) => Some(hir::Stmt::For {
                        var: var_id,
                        start,
                        end,
                        invariants,
                        body: lowered_body,
                        loop_id,
                    }),
                    _ => None,
                }
            }
            Stmt::ForList {
                var,
                var_span,
                iterable,
                invariants,
                body,
            } => {
                let iterable = self.resolve_expr(iterable, None);
                let mut elem_ty = Ty::Int;
                let mut iterable_ok = false;
                if let Some(expr) = &iterable {
                    match &expr.ty {
                        Ty::List(inner) => {
                            iterable_ok = true;
                            elem_ty = (**inner).clone();
                            if !self.defs.is_copy(&elem_ty) {
                                self.diags.push(
                                    Diagnostic::new(
                                        Code::Ownership,
                                        expr.span,
                                        format!(
                                            "cannot iterate `List[{}]` by value: elements are owned",
                                            elem_ty.display()
                                        ),
                                    )
                                    .with_hint(
                                        "iterate `0..len(xs)` and use `xs[i].clone()` instead",
                                    ),
                                );
                            }
                        }
                        other => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    expr.span,
                                    format!(
                                        "`for ... in` expects a List, found `{}`",
                                        other.display()
                                    ),
                                )
                                .with_hint("integer ranges use `for i in start..end:`"),
                            );
                        }
                    }
                }
                self.push_scope();
                let var_id = self.declare(var, elem_ty.clone(), *var_span, LocalKind::Local, false);
                let invariants = self.resolve_clauses(invariants, "invariant");
                self.loop_depth += 1;
                let lowered_body = self.resolve_block(body);
                self.loop_depth -= 1;
                self.pop_scope();
                let loop_id = self.loop_counter;
                self.loop_counter += 1;
                if iterable_ok {
                    iterable.map(|iterable| hir::Stmt::ForList {
                        var: var_id,
                        iterable,
                        invariants,
                        body: lowered_body,
                        loop_id,
                    })
                } else {
                    None
                }
            }
            Stmt::Match {
                scrutinee,
                arms,
                span,
            } => self.resolve_match(scrutinee, arms, *span),
            Stmt::Break(span) => {
                if self.loop_depth == 0 {
                    self.diags.push(
                        Diagnostic::new(Code::Control, *span, "`break` outside a loop")
                            .with_hint("`break` is only allowed inside `while` or `for`"),
                    );
                    None
                } else {
                    Some(hir::Stmt::Break(*span))
                }
            }
            Stmt::Continue(span) => {
                if self.loop_depth == 0 {
                    self.diags.push(
                        Diagnostic::new(Code::Control, *span, "`continue` outside a loop")
                            .with_hint("`continue` is only allowed inside `while` or `for`"),
                    );
                    None
                } else {
                    Some(hir::Stmt::Continue(*span))
                }
            }
            Stmt::Assert { cond, span } => {
                let text = format_clause(cond);
                let cond = self.resolve_expr(cond, Some(&Ty::Bool));
                if let Some(expr) = &cond
                    && expr.ty != Ty::Bool
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            expr.span,
                            format!("`assert` requires Bool, found `{}`", expr.ty.display()),
                        )
                        .with_hint("assertions are boolean expressions"),
                    );
                    return None;
                }
                cond.filter(|e| e.ty == Ty::Bool)
                    .map(|cond| hir::Stmt::Assert {
                        cond,
                        text,
                        span: *span,
                    })
            }
        }
    }

    fn collect_destructure_pattern(
        &mut self,
        pattern: &ast::DestructurePattern,
        expected: &Ty,
        path: &mut Vec<usize>,
        entries: &mut Vec<(Vec<usize>, Option<(String, Span)>, Ty)>,
    ) -> bool {
        match pattern {
            ast::DestructurePattern::Bind { name, span } => {
                let binding = if name == "_" {
                    None
                } else {
                    Some((name.clone(), *span))
                };
                entries.push((path.clone(), binding, expected.clone()));
                true
            }
            ast::DestructurePattern::Wildcard { .. } => {
                entries.push((path.clone(), None, expected.clone()));
                true
            }
            ast::DestructurePattern::Tuple { elems, span } => {
                let Ty::Tuple(elem_tys) = expected else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "tuple pattern expects a tuple value, found `{}`",
                                expected.display()
                            ),
                        )
                        .with_hint("match the tuple shape of the value"),
                    );
                    return false;
                };
                if elems.len() != elem_tys.len() {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "tuple pattern expects {} element(s), found {}",
                                elem_tys.len(),
                                elems.len()
                            ),
                        )
                        .with_hint(format!(
                            "match the {}-element tuple shape of the value",
                            elem_tys.len()
                        )),
                    );
                    return false;
                }
                let mut ok = true;
                for (index, (elem, elem_ty)) in elems.iter().zip(elem_tys.iter()).enumerate() {
                    path.push(index);
                    ok = self.collect_destructure_pattern(elem, elem_ty, path, entries) && ok;
                    path.pop();
                }
                ok
            }
        }
    }

    fn resolve_destructure(
        &mut self,
        pattern: &ast::DestructurePattern,
        value: &Expr,
    ) -> Option<hir::Stmt> {
        let value_hir = self.resolve_expr(value, None)?;
        if value_hir.ty == Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    value_hir.span,
                    "cannot assign a value of type None",
                )
                .with_hint("call statements returning None cannot be used as values"),
            );
            return None;
        }
        if !matches!(value_hir.ty, Ty::Tuple(_)) {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    value_hir.span,
                    format!(
                        "tuple destructuring requires a tuple value, found `{}`",
                        value_hir.ty.display()
                    ),
                )
                .with_hint("write `(a, b) = (e1, e2)` or assign the value to one local"),
            );
            return None;
        }
        let mut entries: Vec<(Vec<usize>, Option<(String, Span)>, Ty)> = Vec::new();
        let mut path = Vec::new();
        if !self.collect_destructure_pattern(pattern, &value_hir.ty, &mut path, &mut entries) {
            return None;
        }
        let mut seen: HashSet<String> = HashSet::new();
        let mut duplicates: Vec<bool> = Vec::with_capacity(entries.len());
        for (_, binding, _) in &entries {
            let duplicate = match binding {
                Some((name, span)) => {
                    if seen.insert(name.clone()) {
                        false
                    } else {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Name,
                                *span,
                                format!("duplicate tuple pattern binding `{name}`"),
                            )
                            .with_hint("use distinct binding names or `_`"),
                        );
                        true
                    }
                }
                None => false,
            };
            duplicates.push(duplicate);
        }
        let mut targets = Vec::with_capacity(entries.len());
        for ((path, binding, ty), duplicate) in entries.into_iter().zip(duplicates) {
            let local = match binding {
                None => None,
                Some((name, span)) => {
                    let existing = self.lookup(&name);
                    if duplicate {
                        Some(self.declare(&name, ty, span, LocalKind::Local, true))
                    } else if existing.is_some() {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                span,
                                format!("variable `{name}` is already declared"),
                            )
                            .with_hint("use a distinct binding name or `_`"),
                        );
                        Some(self.declare(&name, ty, span, LocalKind::Local, true))
                    } else {
                        Some(self.declare(&name, ty, span, LocalKind::Local, false))
                    }
                }
            };
            targets.push(hir::DestructureTarget { path, local });
        }
        Some(hir::Stmt::Destructure {
            value: value_hir,
            targets,
        })
    }

    fn lower_enum_bindings(
        &mut self,
        plan: &EnumArmPlan,
        sources: &[LocalId],
        span: Span,
    ) -> Vec<hir::Stmt> {
        let mut out = Vec::new();
        for (field_index, entries) in plan.fields.iter().enumerate() {
            if entries.is_empty() {
                continue;
            }
            let Some(&source) = sources.get(field_index) else {
                continue;
            };
            let ty = self
                .locals
                .get(source as usize)
                .map(|local| local.ty.clone())
                .unwrap_or(Ty::Int);
            let source_expr = hir::Expr {
                kind: hir::ExprKind::Local(source),
                ty: ty.clone(),
                span,
            };
            if entries.len() == 1 && entries[0].path.is_empty() {
                if let Some((name, binding_span)) = &entries[0].binding {
                    let local = self.declare(
                        name,
                        entries[0].ty.clone(),
                        *binding_span,
                        LocalKind::Local,
                        entries[0].hidden,
                    );
                    out.push(hir::Stmt::Assign {
                        local,
                        expr: source_expr,
                        span,
                    });
                }
                continue;
            }
            let mut targets = Vec::with_capacity(entries.len());
            for entry in entries {
                let local = match &entry.binding {
                    None => None,
                    Some((name, binding_span)) => Some(self.declare(
                        name,
                        entry.ty.clone(),
                        *binding_span,
                        LocalKind::Local,
                        entry.hidden,
                    )),
                };
                targets.push(hir::DestructureTarget {
                    path: entry.path.clone(),
                    local,
                });
            }
            out.push(hir::Stmt::Destructure {
                value: source_expr,
                targets,
            });
        }
        out
    }

    fn resolve_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[ast::MatchArm],
        span: Span,
    ) -> Option<hir::Stmt> {
        if arms
            .iter()
            .any(|arm| arm.guard.is_some() || pattern_contains_or(&arm.pattern))
        {
            return self.resolve_guarded_enum_match(scrutinee, arms, span);
        }
        self.resolve_unguarded_enum_match(scrutinee, arms, span)
    }

    fn resolve_guarded_enum_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[ast::MatchArm],
        span: Span,
    ) -> Option<hir::Stmt> {
        let scrutinee = self.resolve_expr(scrutinee, None)?;
        if matches!(scrutinee.ty, Ty::Tuple(_)) {
            return self.resolve_tuple_match(scrutinee, arms, span);
        }
        let Some(variants) = self.defs.variants(&scrutinee.ty) else {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    scrutinee.span,
                    format!(
                        "`match` requires an enum or tuple value, found `{}`",
                        scrutinee.ty.display()
                    ),
                )
                .with_hint("match works on tuples and enum, Option, and Result values"),
            );
            return None;
        };
        let variant_fields: Vec<Vec<Ty>> =
            variants.iter().map(|(_, fields)| fields.clone()).collect();
        let mut expanded: Vec<(&ast::MatchArm, &ast::Pattern)> = Vec::new();
        let mut or_groups: Vec<(usize, usize, Span)> = Vec::new();
        for arm in arms {
            let mut alternatives = Vec::new();
            collect_or_patterns(&arm.pattern, &mut alternatives);
            if alternatives.len() > 1 {
                let start = expanded.len();
                for alternative in alternatives {
                    expanded.push((arm, alternative));
                }
                or_groups.push((start, expanded.len(), arm.pattern.span()));
            } else {
                expanded.push((arm, &arm.pattern));
            }
        }
        let mut covered = vec![false; variants.len()];
        let mut per_variant: Vec<Vec<usize>> = vec![Vec::new(); variants.len()];
        let mut arm_plans: Vec<Option<EnumArmPlan>> = Vec::with_capacity(expanded.len());
        for (arm, pattern) in expanded.iter().copied() {
            let (qualifier, name, name_span, bindings) = match pattern {
                ast::Pattern::Variant {
                    qualifier,
                    name,
                    name_span,
                    bindings,
                    ..
                } => (
                    qualifier.as_deref(),
                    name.as_str(),
                    *name_span,
                    bindings.as_slice(),
                ),
                ast::Pattern::Ident { name, span } => (None, name.as_str(), *span, &[][..]),
                ast::Pattern::Wildcard { span } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            "wildcard patterns are only supported for tuple matches",
                        )
                        .with_hint("list every enum variant explicitly"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    arm_plans.push(None);
                    continue;
                }
                ast::Pattern::Int { span, .. }
                | ast::Pattern::Bool { span, .. }
                | ast::Pattern::Str { span, .. } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            "literal patterns are only supported for tuple matches",
                        )
                        .with_hint("enum patterns name a variant, e.g. `Some(v)`"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    arm_plans.push(None);
                    continue;
                }
                ast::Pattern::Tuple { span, .. } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "tuple patterns require a tuple scrutinee, found `{}`",
                                scrutinee.ty.display()
                            ),
                        )
                        .with_hint("match a tuple value with parenthesized patterns"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    arm_plans.push(None);
                    continue;
                }
                ast::Pattern::Or { span, .. } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            "nested or-patterns are not supported in enum match arms",
                        )
                        .with_hint("write a single `|` list of variant patterns"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    arm_plans.push(None);
                    continue;
                }
            };
            let mut variant_index: Option<usize> = None;
            if let Some(qualifier) = qualifier {
                match &scrutinee.ty {
                    Ty::Enum(enum_name) if qualifier == enum_name => {
                        variant_index = variants.iter().position(|(vname, _)| vname == name);
                    }
                    Ty::Generic(enum_name, _) if qualifier == enum_name => {
                        variant_index = variants.iter().position(|(vname, _)| vname == name);
                    }
                    _ => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                name_span,
                                format!(
                                    "pattern `{}.{}` does not match scrutinee type `{}`",
                                    qualifier,
                                    name,
                                    scrutinee.ty.display()
                                ),
                            )
                            .with_hint(format!("match a variant of `{}`", scrutinee.ty.display())),
                        );
                    }
                }
            } else {
                match &scrutinee.ty {
                    Ty::Option(_) | Ty::Result(_, _) => {
                        variant_index = variants.iter().position(|(vname, _)| vname == name);
                    }
                    Ty::Enum(enum_name) | Ty::Generic(enum_name, _) => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                name_span,
                                format!(
                                    "qualify pattern variant `{}` as `{enum_name}.{}`",
                                    name, name
                                ),
                            )
                            .with_hint("user enum patterns are written `Enum.Variant(...)`"),
                        );
                    }
                    _ => {}
                }
            }
            let Some(index) = variant_index else {
                if qualifier.is_none() && matches!(scrutinee.ty, Ty::Option(_) | Ty::Result(_, _)) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            name_span,
                            format!(
                                "type `{}` has no variant `{}`",
                                scrutinee.ty.display(),
                                name
                            ),
                        )
                        .with_hint("check the variant name"),
                    );
                }
                // Still resolve the arm body with a fresh scope to collect
                // further diagnostics.
                self.push_scope();
                let _ = self.resolve_block(&arm.body);
                self.pop_scope();
                arm_plans.push(None);
                continue;
            };
            if covered[index] {
                self.diags.push(
                    Diagnostic::new(
                        Code::Match,
                        name_span,
                        format!("duplicate match arm for variant `{name}`"),
                    )
                    .with_hint("remove the duplicate case"),
                );
            }
            if arm.guard.is_none() {
                covered[index] = true;
            }
            let field_tys = &variant_fields[index];
            if bindings.len() != field_tys.len() {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        name_span,
                        format!(
                            "variant `{name}` has {} fields, pattern binds {}",
                            field_tys.len(),
                            bindings.len()
                        ),
                    )
                    .with_hint(format!(
                        "bind {} value(s), e.g. `{}(v1, ...)`",
                        field_tys.len(),
                        name
                    )),
                );
            }
            let mut seen_names = HashSet::new();
            let mut plan_fields = Vec::with_capacity(bindings.len());
            for (binding_index, binding) in bindings.iter().enumerate() {
                let ty = field_tys.get(binding_index).cloned().unwrap_or(Ty::Int);
                let mut entries = Vec::new();
                let mut path = Vec::new();
                let _ = self.collect_destructure_pattern(binding, &ty, &mut path, &mut entries);
                let mut planned = Vec::with_capacity(entries.len());
                for (path, binding, entry_ty) in entries {
                    let hidden = match &binding {
                        None => true,
                        Some((binding_name, binding_span)) => {
                            let duplicate = !seen_names.insert(binding_name.clone());
                            if duplicate {
                                self.diags.push(
                                    Diagnostic::new(
                                        Code::Name,
                                        *binding_span,
                                        format!("duplicate pattern binding `{binding_name}`"),
                                    )
                                    .with_hint("use distinct binding names"),
                                );
                            }
                            duplicate
                        }
                    };
                    planned.push(EnumBindingEntry {
                        path,
                        binding,
                        ty: entry_ty,
                        hidden,
                    });
                }
                plan_fields.push(planned);
            }
            per_variant[index].push(arm_plans.len());
            arm_plans.push(Some(EnumArmPlan {
                fields: plan_fields,
            }));
        }
        for (start, end, group_span) in or_groups {
            let plans: Vec<&EnumArmPlan> = arm_plans[start..end]
                .iter()
                .filter_map(|plan| plan.as_ref())
                .collect();
            if plans.len() != end - start {
                continue;
            }
            let first = enum_named_bindings(plans[0]);
            if plans
                .iter()
                .skip(1)
                .any(|plan| enum_named_bindings(plan) != first)
            {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        group_span,
                        "or-pattern alternatives must bind the same names and types at the same positions",
                    )
                    .with_hint(
                        "use identical binding names, field positions, and types in every alternative, or `_`",
                    ),
                );
            }
        }
        let mut lowered_arms = Vec::new();
        for (variant_index, arm_indices) in per_variant.iter().enumerate() {
            if arm_indices.is_empty() {
                continue;
            }
            let field_tys = &variant_fields[variant_index];
            self.push_scope();
            let field_locals: Vec<LocalId> = field_tys
                .iter()
                .map(|ty| self.declare("__match_field", ty.clone(), span, LocalKind::Local, true))
                .collect();
            let mut chain: Vec<hir::Stmt> = Vec::new();
            for &arm_index in arm_indices.iter().rev() {
                let (arm, _) = expanded[arm_index];
                let Some(plan) = arm_plans[arm_index].as_ref() else {
                    continue;
                };
                self.push_scope();
                let destructures = self.lower_enum_bindings(plan, &field_locals, arm.span);
                let body = self.resolve_block(&arm.body);
                let arm_locals = self.pop_scope();
                let mut wrapped = destructures;
                wrapped.extend(body);
                let then_body = vec![hir::Stmt::Block {
                    locals: arm_locals,
                    body: wrapped,
                }];
                if let Some(guard_ast) = &arm.guard {
                    self.push_scope();
                    let mut assigns = Vec::with_capacity(field_tys.len());
                    let mut sources = Vec::with_capacity(field_tys.len());
                    for (field_local, field_ty) in field_locals.iter().zip(field_tys.iter()) {
                        let src = self.declare(
                            "__guard_src",
                            field_ty.clone(),
                            arm.span,
                            LocalKind::Local,
                            true,
                        );
                        let field_expr = hir::Expr {
                            kind: hir::ExprKind::Local(*field_local),
                            ty: field_ty.clone(),
                            span: arm.span,
                        };
                        let clone = hir::Expr {
                            kind: hir::ExprKind::Clone {
                                expr: Box::new(field_expr),
                            },
                            ty: field_ty.clone(),
                            span: arm.span,
                        };
                        assigns.push(hir::Stmt::Assign {
                            local: src,
                            expr: clone,
                            span: arm.span,
                        });
                        sources.push(src);
                    }
                    let guard_destructures = self.lower_enum_bindings(plan, &sources, arm.span);
                    let cond = match self.resolve_expr(guard_ast, Some(&Ty::Bool)) {
                        Some(expr) if expr.ty == Ty::Bool => expr,
                        Some(expr) => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    expr.span,
                                    format!(
                                        "match guard requires Bool, found `{}`",
                                        expr.ty.display()
                                    ),
                                )
                                .with_hint("match guards are boolean expressions"),
                            );
                            hir::Expr {
                                kind: hir::ExprKind::Bool(false),
                                ty: Ty::Bool,
                                span: expr.span,
                            }
                        }
                        None => hir::Expr {
                            kind: hir::ExprKind::Bool(false),
                            ty: Ty::Bool,
                            span: guard_ast.span(),
                        },
                    };
                    let guard_locals = self.pop_scope();
                    let mut guard_body = assigns;
                    guard_body.extend(guard_destructures);
                    guard_body.push(hir::Stmt::If {
                        cond,
                        then_body,
                        else_body: if chain.is_empty() { None } else { Some(chain) },
                    });
                    chain = vec![hir::Stmt::Block {
                        locals: guard_locals,
                        body: guard_body,
                    }];
                } else {
                    chain = then_body;
                }
            }
            self.pop_scope();
            lowered_arms.push(hir::MatchArm {
                variant: variant_index as u32,
                bindings: field_locals,
                body: chain,
                span: expanded[arm_indices[0]].1.span(),
            });
        }
        // Exhaustiveness.
        if let Some((_, missing)) = variants
            .iter()
            .enumerate()
            .find(|(index, _)| !covered[*index])
        {
            let pattern = match &scrutinee.ty {
                Ty::Enum(name) | Ty::Generic(name, _) => format!("{name}.{}", missing.0),
                _ => missing.0.clone(),
            };
            self.diags.push(
                Diagnostic::new(
                    Code::Match,
                    span,
                    format!("non-exhaustive match: missing variant `{}`", missing.0),
                )
                .with_hint(format!("add a `case {pattern}:` arm")),
            );
        }
        Some(hir::Stmt::Match {
            scrutinee,
            arms: lowered_arms,
            span,
        })
    }

    fn resolve_unguarded_enum_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[ast::MatchArm],
        span: Span,
    ) -> Option<hir::Stmt> {
        let scrutinee = self.resolve_expr(scrutinee, None)?;
        if matches!(scrutinee.ty, Ty::Tuple(_)) {
            return self.resolve_tuple_match(scrutinee, arms, span);
        }
        let Some(variants) = self.defs.variants(&scrutinee.ty) else {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    scrutinee.span,
                    format!(
                        "`match` requires an enum or tuple value, found `{}`",
                        scrutinee.ty.display()
                    ),
                )
                .with_hint("match works on tuples and enum, Option, and Result values"),
            );
            return None;
        };
        let mut covered = vec![false; variants.len()];
        let mut lowered_arms = Vec::new();
        for arm in arms {
            if let Some(guard) = &arm.guard {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        guard.span(),
                        "match guards are only supported for tuple matches",
                    )
                    .with_hint("remove the guard or match a tuple value"),
                );
            }
            let pattern = &arm.pattern;
            let (qualifier, name, name_span, bindings) = match pattern {
                ast::Pattern::Variant {
                    qualifier,
                    name,
                    name_span,
                    bindings,
                    ..
                } => (
                    qualifier.as_deref(),
                    name.as_str(),
                    *name_span,
                    bindings.as_slice(),
                ),
                ast::Pattern::Ident { name, span } => (None, name.as_str(), *span, &[][..]),
                ast::Pattern::Wildcard { span } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            "wildcard patterns are only supported for tuple matches",
                        )
                        .with_hint("list every enum variant explicitly"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    continue;
                }
                ast::Pattern::Int { span, .. }
                | ast::Pattern::Bool { span, .. }
                | ast::Pattern::Str { span, .. } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            "literal patterns are only supported for tuple matches",
                        )
                        .with_hint("enum patterns name a variant, e.g. `Some(v)`"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    continue;
                }
                ast::Pattern::Tuple { span, .. } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "tuple patterns require a tuple scrutinee, found `{}`",
                                scrutinee.ty.display()
                            ),
                        )
                        .with_hint("match a tuple value with parenthesized patterns"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    continue;
                }
                ast::Pattern::Or { span, .. } => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            "or-patterns are only supported for tuple matches",
                        )
                        .with_hint("match a tuple value with `case (p1 | p2, ...):`"),
                    );
                    let _ = self.resolve_block(&arm.body);
                    continue;
                }
            };
            let mut variant_index: Option<usize> = None;
            if let Some(qualifier) = qualifier {
                match &scrutinee.ty {
                    Ty::Enum(enum_name) if qualifier == enum_name => {
                        variant_index = variants.iter().position(|(vname, _)| vname == name);
                    }
                    Ty::Generic(enum_name, _) if qualifier == enum_name => {
                        variant_index = variants.iter().position(|(vname, _)| vname == name);
                    }
                    _ => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                name_span,
                                format!(
                                    "pattern `{}.{}` does not match scrutinee type `{}`",
                                    qualifier,
                                    name,
                                    scrutinee.ty.display()
                                ),
                            )
                            .with_hint(format!("match a variant of `{}`", scrutinee.ty.display())),
                        );
                    }
                }
            } else {
                match &scrutinee.ty {
                    Ty::Option(_) | Ty::Result(_, _) => {
                        variant_index = variants.iter().position(|(vname, _)| vname == name);
                    }
                    Ty::Enum(enum_name) | Ty::Generic(enum_name, _) => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                name_span,
                                format!(
                                    "qualify pattern variant `{}` as `{enum_name}.{}`",
                                    name, name
                                ),
                            )
                            .with_hint("user enum patterns are written `Enum.Variant(...)`"),
                        );
                    }
                    _ => {}
                }
            }
            let Some(index) = variant_index else {
                if qualifier.is_none() && matches!(scrutinee.ty, Ty::Option(_) | Ty::Result(_, _)) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            name_span,
                            format!(
                                "type `{}` has no variant `{}`",
                                scrutinee.ty.display(),
                                name
                            ),
                        )
                        .with_hint("check the variant name"),
                    );
                }
                // Still resolve the arm body with a fresh scope to collect
                // further diagnostics.
                self.push_scope();
                let _ = self.resolve_block(&arm.body);
                self.pop_scope();
                continue;
            };
            if covered[index] {
                self.diags.push(
                    Diagnostic::new(
                        Code::Match,
                        name_span,
                        format!("duplicate match arm for variant `{name}`"),
                    )
                    .with_hint("remove the duplicate case"),
                );
            }
            covered[index] = true;
            let field_tys = &variants[index].1;
            if bindings.len() != field_tys.len() {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        name_span,
                        format!(
                            "variant `{name}` has {} fields, pattern binds {}",
                            field_tys.len(),
                            bindings.len()
                        ),
                    )
                    .with_hint(format!(
                        "bind {} value(s), e.g. `{}(v1, ...)`",
                        field_tys.len(),
                        name
                    )),
                );
            }
            self.push_scope();
            let mut lowered_bindings = Vec::new();
            let mut seen_names = HashSet::new();
            let mut tuple_locals: Vec<LocalId> = Vec::new();
            let mut destructures: Vec<hir::Stmt> = Vec::new();
            for (binding_index, binding) in bindings.iter().enumerate() {
                let ty = field_tys.get(binding_index).cloned().unwrap_or(Ty::Int);
                match binding {
                    ast::DestructurePattern::Bind { name, span } => {
                        let is_wildcard = name == "_";
                        let duplicate = !is_wildcard && !seen_names.insert(name.clone());
                        if duplicate {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Name,
                                    *span,
                                    format!("duplicate pattern binding `{name}`"),
                                )
                                .with_hint("use distinct binding names"),
                            );
                        }
                        let id = self.declare(
                            name,
                            ty,
                            *span,
                            LocalKind::Local,
                            is_wildcard || duplicate,
                        );
                        lowered_bindings.push(id);
                    }
                    ast::DestructurePattern::Wildcard { span } => {
                        let id = self.declare("_", ty, *span, LocalKind::Local, true);
                        lowered_bindings.push(id);
                    }
                    ast::DestructurePattern::Tuple { span, .. } => {
                        let mut entries: Vec<(Vec<usize>, Option<(String, Span)>, Ty)> = Vec::new();
                        let mut path = Vec::new();
                        let ok =
                            self.collect_destructure_pattern(binding, &ty, &mut path, &mut entries);
                        let field_local = self.declare(
                            "__match_field",
                            ty.clone(),
                            *span,
                            LocalKind::Local,
                            true,
                        );
                        lowered_bindings.push(field_local);
                        if ok {
                            let mut targets = Vec::with_capacity(entries.len());
                            for (path, binding, entry_ty) in entries {
                                let local = match binding {
                                    None => None,
                                    Some((name, binding_span)) => {
                                        let duplicate =
                                            !name.eq("_") && !seen_names.insert(name.clone());
                                        if duplicate {
                                            self.diags.push(
                                                Diagnostic::new(
                                                    Code::Name,
                                                    binding_span,
                                                    format!("duplicate pattern binding `{name}`"),
                                                )
                                                .with_hint("use distinct binding names"),
                                            );
                                        }
                                        let id = self.declare(
                                            &name,
                                            entry_ty,
                                            binding_span,
                                            LocalKind::Local,
                                            duplicate,
                                        );
                                        tuple_locals.push(id);
                                        Some(id)
                                    }
                                };
                                targets.push(hir::DestructureTarget { path, local });
                            }
                            let value = hir::Expr {
                                kind: hir::ExprKind::Local(field_local),
                                ty: ty.clone(),
                                span: *span,
                            };
                            destructures.push(hir::Stmt::Destructure { value, targets });
                        }
                    }
                }
            }
            let body = self.resolve_block(&arm.body);
            self.pop_scope();
            let body = if destructures.is_empty() {
                body
            } else {
                let mut wrapped = destructures;
                wrapped.extend(body);
                vec![hir::Stmt::Block {
                    locals: tuple_locals,
                    body: wrapped,
                }]
            };
            lowered_arms.push(hir::MatchArm {
                variant: index as u32,
                bindings: lowered_bindings,
                body,
                span: arm.span,
            });
        }
        // Exhaustiveness.
        if let Some((_, missing)) = variants
            .iter()
            .enumerate()
            .find(|(index, _)| !covered[*index])
        {
            let pattern = match &scrutinee.ty {
                Ty::Enum(name) | Ty::Generic(name, _) => format!("{name}.{}", missing.0),
                _ => missing.0.clone(),
            };
            self.diags.push(
                Diagnostic::new(
                    Code::Match,
                    span,
                    format!("non-exhaustive match: missing variant `{}`", missing.0),
                )
                .with_hint(format!("add a `case {pattern}:` arm")),
            );
        }
        Some(hir::Stmt::Match {
            scrutinee,
            arms: lowered_arms,
            span,
        })
    }

    fn resolve_tuple_match(
        &mut self,
        scrutinee: hir::Expr,
        arms: &[ast::MatchArm],
        span: Span,
    ) -> Option<hir::Stmt> {
        let scrutinee_ty = scrutinee.ty.clone();
        let mut patterns_ok = true;
        let defs = self.defs;
        let checker = TyPatterns { defs };
        let types = std::slice::from_ref(&scrutinee_ty);
        let mut plans = Vec::with_capacity(arms.len());
        for arm in arms {
            let mut path = Vec::new();
            let planned = self.plan_tuple_match_pattern(
                &arm.pattern,
                &scrutinee_ty,
                &mut path,
                &mut patterns_ok,
            );
            let mut seen = HashSet::new();
            let mut duplicate_names = HashSet::new();
            for entry in &planned.bindings {
                if let Some((name, binding_span)) = &entry.binding
                    && !seen.insert(name.clone())
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Name,
                            *binding_span,
                            format!("duplicate pattern binding `{name}`"),
                        )
                        .with_hint("use distinct binding names or `_`"),
                    );
                    patterns_ok = false;
                    duplicate_names.insert(name.clone());
                }
            }
            let mut targets = Vec::with_capacity(planned.targets.len());
            for target in planned.targets {
                let (binding, enum_slot) = match target.kind {
                    RawTargetKind::Direct => {
                        let binding = target.binding.map(|(name, binding_span)| {
                            let duplicate = duplicate_names.contains(&name);
                            (name, binding_span, duplicate)
                        });
                        (binding, false)
                    }
                    RawTargetKind::EnumSlot => (None, true),
                };
                targets.push(PlannedTupleTarget {
                    path: target.path,
                    binding,
                    ty: target.ty,
                    enum_slot,
                });
            }
            plans.push(TupleMatchArmPlan {
                pats: planned.pats,
                targets,
                tests: planned.tests,
                enum_slots: planned.enum_slots,
                duplicate_names,
            });
        }
        if patterns_ok && !plans.is_empty() {
            // Guarded arms do not cover their pattern space for later-arm
            // reachability or whole-match exhaustiveness (D217).
            let coverage_rows: Vec<Vec<Pat>> = arms
                .iter()
                .zip(plans.iter())
                .filter(|(arm, _)| arm.guard.is_none())
                .flat_map(|(_, plan)| plan.pats.iter().map(|pat| vec![pat.clone()]))
                .collect();
            for (index, arm) in arms.iter().enumerate() {
                let prior_rows: Vec<Vec<Pat>> = arms[..index]
                    .iter()
                    .zip(plans[..index].iter())
                    .filter(|(arm, _)| arm.guard.is_none())
                    .flat_map(|(_, plan)| plan.pats.iter().map(|pat| vec![pat.clone()]))
                    .collect();
                let reachable = plans[index].pats.iter().any(|pat| {
                    pattern::is_useful(&checker, &prior_rows, std::slice::from_ref(pat), types)
                });
                if !reachable {
                    self.diags.push(
                        Diagnostic::new(Code::Match, arm.span, "unreachable match arm")
                            .with_hint("remove this arm or reorder earlier patterns"),
                    );
                }
            }
            if pattern::is_useful(&checker, &coverage_rows, &[Pat::Wild], types) {
                let message = match pattern::witness(&checker, &coverage_rows, types) {
                    Some(witness) => format!(
                        "non-exhaustive match: missing pattern `{}`",
                        witness
                            .first()
                            .map(|pat| render_pattern_witness(pat, &scrutinee_ty, defs))
                            .unwrap_or_else(|| "_".to_string())
                    ),
                    None => "non-exhaustive match: missing pattern".to_string(),
                };
                self.diags.push(
                    Diagnostic::new(Code::Match, span, message)
                        .with_hint("cover every tuple element case or add a `case _:` arm"),
                );
            }
        }
        // Evaluate the scrutinee once into a hidden local; each arm then
        // consumes the whole tuple through an ordinary Destructure.
        self.push_scope();
        let hidden = self.declare(
            "__match_scrutinee",
            scrutinee_ty.clone(),
            span,
            LocalKind::Local,
            true,
        );
        let hidden_expr = hir::Expr {
            kind: hir::ExprKind::Local(hidden),
            ty: scrutinee_ty.clone(),
            span,
        };
        let mut lowered_arms = Vec::with_capacity(arms.len());
        for (arm, plan) in arms.iter().zip(plans.iter()) {
            let guard_parts = if arm.guard.is_some() {
                self.push_scope();
                let src = self.declare(
                    "__guard_src",
                    scrutinee_ty.clone(),
                    arm.span,
                    LocalKind::Local,
                    true,
                );
                let src_expr = hir::Expr {
                    kind: hir::ExprKind::Local(src),
                    ty: scrutinee_ty.clone(),
                    span: arm.span,
                };
                let prep = self.build_tuple_arm_extraction(
                    &src_expr,
                    &plan.targets,
                    &plan.enum_slots,
                    &plan.duplicate_names,
                    arm.span,
                );
                let guard_ast = arm.guard.as_ref().expect("guarded arm");
                let cond = match self.resolve_expr(guard_ast, Some(&Ty::Bool)) {
                    Some(expr) if expr.ty == Ty::Bool => expr,
                    Some(expr) => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                expr.span,
                                format!("match guard requires Bool, found `{}`", expr.ty.display()),
                            )
                            .with_hint("match guards are boolean expressions"),
                        );
                        hir::Expr {
                            kind: hir::ExprKind::Bool(false),
                            ty: Ty::Bool,
                            span: expr.span,
                        }
                    }
                    None => hir::Expr {
                        kind: hir::ExprKind::Bool(false),
                        ty: Ty::Bool,
                        span: guard_ast.span(),
                    },
                };
                let locals = self.pop_scope();
                Some(TupleGuardParts {
                    locals,
                    src,
                    prep,
                    cond,
                })
            } else {
                None
            };
            self.push_scope();
            let prep = self.build_tuple_arm_extraction(
                &hidden_expr,
                &plan.targets,
                &plan.enum_slots,
                &plan.duplicate_names,
                span,
            );
            let body = self.resolve_block(&arm.body);
            let binding_locals = self.pop_scope();
            let mut then_body = prep;
            then_body.push(hir::Stmt::Block {
                locals: binding_locals,
                body,
            });
            let condition =
                build_tuple_match_condition(&plan.tests, &hidden_expr, &scrutinee_ty, span);
            lowered_arms.push(LoweredTupleArm {
                condition,
                then_body,
                guard: guard_parts,
            });
        }
        let hidden_locals = self.pop_scope();
        let assign = hir::Stmt::Assign {
            local: hidden,
            expr: scrutinee,
            span,
        };
        // Build the arm test chain backwards. The final unguarded arm becomes
        // the unconditional `else` because exhaustiveness was checked over the
        // unguarded matrix above; earlier irrefutable arms stop the chain.
        let mut chain: Vec<hir::Stmt> = Vec::new();
        let total = lowered_arms.len();
        for (index, arm) in lowered_arms.into_iter().enumerate().rev() {
            let is_last = index + 1 == total;
            let tests = arm.condition;
            if let Some(guard_parts) = arm.guard {
                let clone = hir::Expr {
                    kind: hir::ExprKind::Clone {
                        expr: Box::new(hidden_expr.clone()),
                    },
                    ty: scrutinee_ty.clone(),
                    span,
                };
                let assign_src = hir::Stmt::Assign {
                    local: guard_parts.src,
                    expr: clone,
                    span,
                };
                let mut guarded_body = vec![assign_src];
                guarded_body.extend(guard_parts.prep);
                if let Some(tests) = tests {
                    // Extract guard bindings only after the pattern tests pass:
                    // otherwise a guarded arm whose variant tests fail would
                    // read payload fields from another variant and later drop
                    // undef owned values.
                    let else_body = if chain.is_empty() {
                        None
                    } else {
                        Some(chain.clone())
                    };
                    guarded_body.push(hir::Stmt::If {
                        cond: guard_parts.cond,
                        then_body: arm.then_body,
                        else_body: if chain.is_empty() { None } else { Some(chain) },
                    });
                    let guarded = hir::Stmt::Block {
                        locals: guard_parts.locals,
                        body: guarded_body,
                    };
                    chain = vec![hir::Stmt::If {
                        cond: tests,
                        then_body: vec![guarded],
                        else_body,
                    }];
                } else {
                    let else_body = if chain.is_empty() { None } else { Some(chain) };
                    guarded_body.push(hir::Stmt::If {
                        cond: guard_parts.cond,
                        then_body: arm.then_body,
                        else_body,
                    });
                    let guarded = hir::Stmt::Block {
                        locals: guard_parts.locals,
                        body: guarded_body,
                    };
                    chain = vec![guarded];
                }
            } else if is_last || tests.is_none() {
                chain = arm.then_body;
            } else {
                chain = vec![hir::Stmt::If {
                    cond: tests.expect("refutable unguarded arm"),
                    then_body: arm.then_body,
                    else_body: if chain.is_empty() { None } else { Some(chain) },
                }];
            }
        }
        let mut body = vec![assign];
        body.extend(chain);
        Some(hir::Stmt::Block {
            locals: hidden_locals,
            body,
        })
    }

    fn build_tuple_arm_extraction(
        &mut self,
        source: &hir::Expr,
        targets: &[PlannedTupleTarget],
        enum_slots: &[EnumSlotPlan],
        duplicate_names: &HashSet<String>,
        span: Span,
    ) -> Vec<hir::Stmt> {
        let mut slot_locals: Vec<(Vec<usize>, Ty, LocalId)> = Vec::new();
        for target in targets {
            if target.enum_slot {
                let local = self.declare(
                    "__match_slot",
                    target.ty.clone(),
                    span,
                    LocalKind::Local,
                    true,
                );
                slot_locals.push((target.path.clone(), target.ty.clone(), local));
            }
        }
        let mut user_locals: Vec<((usize, usize, Vec<usize>), LocalId)> = Vec::new();
        for (slot_index, slot) in enum_slots.iter().enumerate() {
            for variant in &slot.variants {
                for (field_index, field) in variant.fields.iter().enumerate() {
                    match field {
                        EnumFieldRecipe::Bind {
                            binding: Some((name, binding_span)),
                            ty,
                        } => {
                            let key = (slot_index, field_index, Vec::new());
                            if !user_locals.iter().any(|(item, _)| *item == key) {
                                let duplicate = duplicate_names.contains(name);
                                let local = self.declare(
                                    name,
                                    ty.clone(),
                                    *binding_span,
                                    LocalKind::Local,
                                    duplicate,
                                );
                                user_locals.push((key, local));
                            }
                        }
                        EnumFieldRecipe::Tuple { entries, .. } => {
                            for entry in entries {
                                if let Some((name, binding_span)) = &entry.binding {
                                    let key = (slot_index, field_index, entry.path.clone());
                                    if !user_locals.iter().any(|(item, _)| *item == key) {
                                        let duplicate = duplicate_names.contains(name);
                                        let local = self.declare(
                                            name,
                                            entry.ty.clone(),
                                            *binding_span,
                                            LocalKind::Local,
                                            duplicate,
                                        );
                                        user_locals.push((key, local));
                                    }
                                }
                            }
                        }
                        EnumFieldRecipe::Bind { binding: None, .. } => {}
                    }
                }
            }
        }
        let mut dest_targets = Vec::with_capacity(targets.len());
        for target in targets {
            if target.enum_slot {
                let local = slot_locals
                    .iter()
                    .find(|(path, _, _)| *path == target.path)
                    .map(|(_, _, local)| *local);
                dest_targets.push(hir::DestructureTarget {
                    path: target.path.clone(),
                    local,
                });
            } else {
                let local = match &target.binding {
                    None => None,
                    Some((name, binding_span, duplicate)) => Some(self.declare(
                        name,
                        target.ty.clone(),
                        *binding_span,
                        LocalKind::Local,
                        *duplicate,
                    )),
                };
                dest_targets.push(hir::DestructureTarget {
                    path: target.path.clone(),
                    local,
                });
            }
        }
        let mut stmts = vec![hir::Stmt::Destructure {
            value: source.clone(),
            targets: dest_targets,
        }];
        for (slot_index, slot) in enum_slots.iter().enumerate() {
            let Some(slot_local) = slot_locals
                .iter()
                .find(|(path, _, _)| *path == slot.path)
                .map(|(_, _, local)| *local)
            else {
                continue;
            };
            let scrutinee = hir::Expr {
                kind: hir::ExprKind::Local(slot_local),
                ty: slot.ty.clone(),
                span: slot.span,
            };
            let mut arms = Vec::with_capacity(slot.variants.len());
            for variant in &slot.variants {
                self.push_scope();
                let mut bindings = Vec::with_capacity(variant.fields.len());
                let mut body = Vec::new();
                for (field_index, field) in variant.fields.iter().enumerate() {
                    let field_ty = field.ty().clone();
                    let binding_local = self.declare(
                        "__match_field",
                        field_ty.clone(),
                        span,
                        LocalKind::Local,
                        true,
                    );
                    bindings.push(binding_local);
                    let source_expr = hir::Expr {
                        kind: hir::ExprKind::Local(binding_local),
                        ty: field_ty,
                        span,
                    };
                    match field {
                        EnumFieldRecipe::Bind {
                            binding: Some((_, binding_span)),
                            ..
                        } => {
                            let key = (slot_index, field_index, Vec::new());
                            if let Some((_, local)) =
                                user_locals.iter().find(|(item, _)| *item == key)
                            {
                                body.push(hir::Stmt::Assign {
                                    local: *local,
                                    expr: source_expr,
                                    span: *binding_span,
                                });
                            }
                        }
                        EnumFieldRecipe::Bind { binding: None, .. } => {}
                        EnumFieldRecipe::Tuple { entries, .. } => {
                            let mut destructure_targets = Vec::with_capacity(entries.len());
                            for entry in entries {
                                let local = if entry.binding.is_some() {
                                    let key = (slot_index, field_index, entry.path.clone());
                                    user_locals
                                        .iter()
                                        .find(|(item, _)| *item == key)
                                        .map(|(_, local)| *local)
                                } else {
                                    None
                                };
                                destructure_targets.push(hir::DestructureTarget {
                                    path: entry.path.clone(),
                                    local,
                                });
                            }
                            body.push(hir::Stmt::Destructure {
                                value: source_expr,
                                targets: destructure_targets,
                            });
                        }
                    }
                }
                let _ = self.pop_scope();
                arms.push(hir::MatchArm {
                    variant: variant.variant,
                    bindings,
                    body,
                    span: slot.span,
                });
            }
            if !arms.is_empty() {
                stmts.push(hir::Stmt::Match {
                    scrutinee,
                    arms,
                    span,
                });
            }
        }
        stmts
    }

    fn plan_tuple_match_pattern(
        &mut self,
        pattern: &ast::Pattern,
        expected: &Ty,
        path: &mut Vec<usize>,
        ok: &mut bool,
    ) -> PlannedPattern {
        match pattern {
            ast::Pattern::Wildcard { .. } => wildcard_pattern(path, expected),
            ast::Pattern::Ident { name, span } => {
                let builtin_variant = match (expected, name.as_str()) {
                    (Ty::Option(_), "Some") => Some(0u32),
                    (Ty::Option(_), "None") => Some(1u32),
                    (Ty::Result(_, _), "Ok") => Some(0u32),
                    (Ty::Result(_, _), "Err") => Some(1u32),
                    _ => None,
                };
                if let Some(variant) = builtin_variant {
                    let defs = self.defs;
                    let field_count = defs
                        .variants(expected)
                        .and_then(|variants| {
                            variants
                                .get(variant as usize)
                                .map(|(variant_name, fields)| (variant_name.clone(), fields.len()))
                        })
                        .unwrap_or((name.clone(), 0));
                    if field_count.1 != 0 {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *span,
                                format!(
                                    "variant `{}` has {} fields, pattern binds 0",
                                    field_count.0, field_count.1
                                ),
                            )
                            .with_hint(format!(
                                "bind {} value(s), e.g. `{}(...)`",
                                field_count.1, field_count.0
                            )),
                        );
                        *ok = false;
                        return wildcard_pattern(path, expected);
                    }
                    return PlannedPattern {
                        pats: vec![Pat::Ctor(PatCtor::Enum(variant), Vec::new())],
                        tests: vec![vec![TupleMatchTest::Variant {
                            path: path.clone(),
                            variant,
                            span: *span,
                        }]],
                        targets: vec![RawPatternTarget {
                            path: path.clone(),
                            binding: None,
                            ty: expected.clone(),
                            kind: RawTargetKind::Direct,
                        }],
                        bindings: vec![RawBindingEntry {
                            location: tuple_location(path),
                            binding: None,
                            ty: expected.clone(),
                        }],
                        enum_slots: Vec::new(),
                    };
                }
                PlannedPattern {
                    pats: vec![Pat::Wild],
                    tests: vec![vec![]],
                    targets: vec![RawPatternTarget {
                        path: path.clone(),
                        binding: Some((name.clone(), *span)),
                        ty: expected.clone(),
                        kind: RawTargetKind::Direct,
                    }],
                    bindings: vec![RawBindingEntry {
                        location: tuple_location(path),
                        binding: Some((name.clone(), *span)),
                        ty: expected.clone(),
                    }],
                    enum_slots: Vec::new(),
                }
            }
            ast::Pattern::Int { value, span } => {
                if *expected != Ty::Int {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "literal pattern has type `Int`, expected `{}`",
                                expected.display()
                            ),
                        )
                        .with_hint("tuple patterns must match the element type"),
                    );
                    *ok = false;
                    return wildcard_pattern(path, expected);
                }
                PlannedPattern {
                    pats: vec![Pat::Ctor(PatCtor::Int(*value), Vec::new())],
                    tests: vec![vec![TupleMatchTest::Literal {
                        path: path.clone(),
                        literal: TupleMatchLiteral::Int(*value),
                        span: *span,
                    }]],
                    targets: vec![RawPatternTarget {
                        path: path.clone(),
                        binding: None,
                        ty: expected.clone(),
                        kind: RawTargetKind::Direct,
                    }],
                    bindings: vec![RawBindingEntry {
                        location: tuple_location(path),
                        binding: None,
                        ty: expected.clone(),
                    }],
                    enum_slots: Vec::new(),
                }
            }
            ast::Pattern::Bool { value, span } => {
                if *expected != Ty::Bool {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "literal pattern has type `Bool`, expected `{}`",
                                expected.display()
                            ),
                        )
                        .with_hint("tuple patterns must match the element type"),
                    );
                    *ok = false;
                    return wildcard_pattern(path, expected);
                }
                PlannedPattern {
                    pats: vec![Pat::Ctor(PatCtor::Bool(*value), Vec::new())],
                    tests: vec![vec![TupleMatchTest::Literal {
                        path: path.clone(),
                        literal: TupleMatchLiteral::Bool(*value),
                        span: *span,
                    }]],
                    targets: vec![RawPatternTarget {
                        path: path.clone(),
                        binding: None,
                        ty: expected.clone(),
                        kind: RawTargetKind::Direct,
                    }],
                    bindings: vec![RawBindingEntry {
                        location: tuple_location(path),
                        binding: None,
                        ty: expected.clone(),
                    }],
                    enum_slots: Vec::new(),
                }
            }
            ast::Pattern::Str { value, span } => {
                if *expected != Ty::Str {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "literal pattern has type `Str`, expected `{}`",
                                expected.display()
                            ),
                        )
                        .with_hint("tuple patterns must match the element type"),
                    );
                    *ok = false;
                    return wildcard_pattern(path, expected);
                }
                PlannedPattern {
                    pats: vec![Pat::Ctor(PatCtor::Str(value.clone()), Vec::new())],
                    tests: vec![vec![TupleMatchTest::Literal {
                        path: path.clone(),
                        literal: TupleMatchLiteral::Str(value.clone()),
                        span: *span,
                    }]],
                    targets: vec![RawPatternTarget {
                        path: path.clone(),
                        binding: None,
                        ty: expected.clone(),
                        kind: RawTargetKind::Direct,
                    }],
                    bindings: vec![RawBindingEntry {
                        location: tuple_location(path),
                        binding: None,
                        ty: expected.clone(),
                    }],
                    enum_slots: Vec::new(),
                }
            }
            ast::Pattern::Tuple { elems, span } => {
                let Ty::Tuple(elem_tys) = expected else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "tuple pattern expects a tuple value, found `{}`",
                                expected.display()
                            ),
                        )
                        .with_hint("match the tuple shape of the value"),
                    );
                    *ok = false;
                    return wildcard_pattern(path, expected);
                };
                if elems.len() != elem_tys.len() {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "tuple pattern expects {} element(s), found {}",
                                elem_tys.len(),
                                elems.len()
                            ),
                        )
                        .with_hint(format!(
                            "match the {}-element tuple shape of the value",
                            elem_tys.len()
                        )),
                    );
                    *ok = false;
                    return wildcard_pattern(path, expected);
                }
                let mut targets = Vec::new();
                let mut bindings = Vec::new();
                let mut enum_slots = Vec::new();
                let mut combinations: Vec<(Vec<Pat>, Vec<TupleMatchTest>)> =
                    vec![(Vec::new(), Vec::new())];
                for (index, (elem, elem_ty)) in elems.iter().zip(elem_tys.iter()).enumerate() {
                    path.push(index);
                    let child = self.plan_tuple_match_pattern(elem, elem_ty, path, ok);
                    path.pop();
                    targets.extend(child.targets);
                    bindings.extend(child.bindings);
                    enum_slots.extend(child.enum_slots);
                    let child_alts: Vec<(Pat, Vec<TupleMatchTest>)> =
                        child.pats.into_iter().zip(child.tests).collect();
                    let mut next = Vec::new();
                    for (base_pats, base_tests) in combinations {
                        for (child_pat, child_tests) in &child_alts {
                            let mut pats = base_pats.clone();
                            pats.push(child_pat.clone());
                            let mut tests = base_tests.clone();
                            tests.extend(child_tests.clone());
                            next.push((pats, tests));
                        }
                    }
                    combinations = next;
                }
                let mut pats = Vec::with_capacity(combinations.len());
                let mut tests = Vec::with_capacity(combinations.len());
                for (subs, group) in combinations {
                    pats.push(Pat::Ctor(PatCtor::Tuple(elems.len()), subs));
                    tests.push(group);
                }
                PlannedPattern {
                    pats,
                    tests,
                    targets,
                    bindings,
                    enum_slots,
                }
            }
            ast::Pattern::Variant {
                qualifier,
                name,
                name_span,
                bindings,
                span,
            } => {
                let defs = self.defs;
                let Some(variants) = defs.variants(expected) else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "variant pattern `{name}` requires an enum, Option, or Result value, found `{}`",
                                expected.display()
                            ),
                        )
                        .with_hint(
                            "tuple patterns use variant patterns for enum, Option, and Result elements",
                        ),
                    );
                    *ok = false;
                    return wildcard_pattern(path, expected);
                };
                let mut variant_index: Option<usize> = None;
                let mut qualified_mismatch = false;
                if let Some(qualifier) = qualifier {
                    match expected {
                        Ty::Enum(enum_name) if qualifier == enum_name => {
                            variant_index = variants.iter().position(|(vname, _)| vname == name);
                        }
                        Ty::Generic(enum_name, _) if qualifier == enum_name => {
                            variant_index = variants.iter().position(|(vname, _)| vname == name);
                        }
                        _ => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *name_span,
                                    format!(
                                        "pattern `{qualifier}.{name}` does not match element type `{}`",
                                        expected.display()
                                    ),
                                )
                                .with_hint(format!("match a variant of `{}`", expected.display())),
                            );
                            qualified_mismatch = true;
                        }
                    }
                } else {
                    match expected {
                        Ty::Option(_) | Ty::Result(_, _) => {
                            variant_index = variants.iter().position(|(vname, _)| vname == name);
                        }
                        Ty::Enum(enum_name) | Ty::Generic(enum_name, _) => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *name_span,
                                    format!(
                                        "qualify pattern variant `{name}` as `{enum_name}.{name}`"
                                    ),
                                )
                                .with_hint("user enum patterns are written `Enum.Variant(...)`"),
                            );
                            qualified_mismatch = true;
                        }
                        _ => {}
                    }
                }
                let Some(index) = variant_index else {
                    if !qualified_mismatch {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *name_span,
                                format!("type `{}` has no variant `{name}`", expected.display()),
                            )
                            .with_hint("check the variant name"),
                        );
                    }
                    *ok = false;
                    return wildcard_pattern(path, expected);
                };
                let (variant_name, field_tys) = &variants[index];
                if bindings.len() != field_tys.len() {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *name_span,
                            format!(
                                "variant `{variant_name}` has {} fields, pattern binds {}",
                                field_tys.len(),
                                bindings.len()
                            ),
                        )
                        .with_hint(format!(
                            "bind {} value(s), e.g. `{variant_name}(...)`",
                            field_tys.len()
                        )),
                    );
                    *ok = false;
                    return wildcard_pattern(path, expected);
                }
                let mut field_recipes = Vec::with_capacity(bindings.len());
                let mut binding_entries = vec![RawBindingEntry {
                    location: tuple_location(path),
                    binding: None,
                    ty: expected.clone(),
                }];
                let mut has_named = false;
                let mut fields_ok = true;
                for (field_index, (binding, field_ty)) in
                    bindings.iter().zip(field_tys.iter()).enumerate()
                {
                    let mut field_location = tuple_location(path);
                    field_location.push(BindingStep::Field(field_index));
                    match binding {
                        ast::DestructurePattern::Bind {
                            name: binding_name,
                            span: binding_span,
                        } => {
                            let binding_opt = if binding_name == "_" {
                                None
                            } else {
                                Some((binding_name.clone(), *binding_span))
                            };
                            if binding_opt.is_some() {
                                has_named = true;
                                binding_entries.push(RawBindingEntry {
                                    location: field_location,
                                    binding: binding_opt.clone(),
                                    ty: field_ty.clone(),
                                });
                            }
                            field_recipes.push(EnumFieldRecipe::Bind {
                                binding: binding_opt,
                                ty: field_ty.clone(),
                            });
                        }
                        ast::DestructurePattern::Wildcard { .. } => {
                            field_recipes.push(EnumFieldRecipe::Bind {
                                binding: None,
                                ty: field_ty.clone(),
                            });
                        }
                        ast::DestructurePattern::Tuple { span: tspan, .. } => {
                            let mut entries = Vec::new();
                            let mut entry_path = Vec::new();
                            let field_ok = self.collect_destructure_pattern(
                                binding,
                                field_ty,
                                &mut entry_path,
                                &mut entries,
                            );
                            if !field_ok {
                                fields_ok = false;
                                break;
                            }
                            for (entry_path, entry_binding, entry_ty) in &entries {
                                if entry_binding.is_some() {
                                    has_named = true;
                                    let mut location = field_location.clone();
                                    location.extend(tuple_location(entry_path));
                                    binding_entries.push(RawBindingEntry {
                                        location,
                                        binding: entry_binding.clone(),
                                        ty: entry_ty.clone(),
                                    });
                                }
                            }
                            let _ = tspan;
                            field_recipes.push(EnumFieldRecipe::Tuple {
                                entries: entries
                                    .into_iter()
                                    .map(|(path, binding, ty)| EnumTupleEntry { path, binding, ty })
                                    .collect(),
                                ty: field_ty.clone(),
                            });
                        }
                    }
                }
                if !fields_ok {
                    *ok = false;
                    return wildcard_pattern(path, expected);
                }
                let pat = Pat::Ctor(
                    PatCtor::Enum(index as u32),
                    vec![Pat::Wild; field_tys.len()],
                );
                let tests = vec![vec![TupleMatchTest::Variant {
                    path: path.clone(),
                    variant: index as u32,
                    span: *span,
                }]];
                let (targets, enum_slots) = if has_named {
                    (
                        vec![RawPatternTarget {
                            path: path.clone(),
                            binding: None,
                            ty: expected.clone(),
                            kind: RawTargetKind::EnumSlot,
                        }],
                        vec![EnumSlotPlan {
                            path: path.clone(),
                            ty: expected.clone(),
                            span: *span,
                            variants: vec![EnumVariantRecipe {
                                variant: index as u32,
                                fields: field_recipes,
                            }],
                        }],
                    )
                } else {
                    (
                        vec![RawPatternTarget {
                            path: path.clone(),
                            binding: None,
                            ty: expected.clone(),
                            kind: RawTargetKind::Direct,
                        }],
                        Vec::new(),
                    )
                };
                PlannedPattern {
                    pats: vec![pat],
                    tests,
                    targets,
                    bindings: binding_entries,
                    enum_slots,
                }
            }
            ast::Pattern::Or { alternatives, span } => {
                let mut first_targets: Option<Vec<RawPatternTarget>> = None;
                let mut first_bindings: Option<Vec<RawBindingEntry>> = None;
                let mut merged_slots: Vec<EnumSlotPlan> = Vec::new();
                let mut consistent = true;
                let mut pats = Vec::new();
                let mut tests = Vec::new();
                for alt in alternatives {
                    let planned = self.plan_tuple_match_pattern(alt, expected, path, ok);
                    let compatible = match &first_bindings {
                        None => true,
                        Some(first) => raw_bindings_compatible(first, &planned.bindings),
                    };
                    if first_bindings.is_none() {
                        first_bindings = Some(planned.bindings.clone());
                        first_targets = Some(planned.targets.clone());
                    } else if !compatible {
                        consistent = false;
                    }
                    if compatible && first_bindings.is_some() {
                        merge_enum_slots(&mut merged_slots, &planned.enum_slots);
                    }
                    pats.extend(planned.pats);
                    tests.extend(planned.tests);
                }
                if !consistent {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            "or-pattern alternatives must bind the same names at the same positions",
                        )
                        .with_hint(
                            "use identical binding names and tuple positions in every alternative, or `_`",
                        ),
                    );
                    *ok = false;
                }
                if pats.is_empty() {
                    return wildcard_pattern(path, expected);
                }
                let fallback = wildcard_pattern(path, expected);
                PlannedPattern {
                    pats,
                    tests,
                    targets: first_targets.unwrap_or(fallback.targets),
                    bindings: first_bindings.unwrap_or(fallback.bindings),
                    enum_slots: merged_slots,
                }
            }
        }
    }

    fn resolve_expr(&mut self, expr: &Expr, expected: Option<&Ty>) -> Option<hir::Expr> {
        match expr {
            Expr::Int(value, span) => Some(hir::Expr {
                kind: hir::ExprKind::Int(*value),
                ty: Ty::Int,
                span: *span,
            }),
            Expr::Bool(value, span) => Some(hir::Expr {
                kind: hir::ExprKind::Bool(*value),
                ty: Ty::Bool,
                span: *span,
            }),
            Expr::Str(value, span) => Some(hir::Expr {
                kind: hir::ExprKind::Str(value.clone()),
                ty: Ty::Str,
                span: *span,
            }),
            Expr::Ident(name, span) => {
                if let Some(id) = self.lookup(name) {
                    let ty = self.locals[id as usize].ty.clone();
                    Some(hir::Expr {
                        kind: hir::ExprKind::Local(id),
                        ty,
                        span: *span,
                    })
                } else if let Some(value) = self.constants.get(name) {
                    Some(Self::const_literal(value, *span))
                } else if self.module_aliases.contains_key(name) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Name,
                            *span,
                            format!("module alias `{name}` is not a value"),
                        )
                        .with_hint(format!(
                            "access a public member as `{name}.name` or `{name}.Type(...)`"
                        )),
                    );
                    None
                } else if name == "None" {
                    match expected {
                        Some(Ty::Option(inner)) => Some(hir::Expr {
                            kind: hir::ExprKind::EnumLit {
                                ty: Ty::Option(inner.clone()),
                                variant: 1,
                                fields: Vec::new(),
                            },
                            ty: Ty::Option(inner.clone()),
                            span: *span,
                        }),
                        _ => {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *span,
                                    "cannot infer the type of `None`",
                                )
                                .with_hint("annotate the binding, e.g. `x: Option[Int] = None`"),
                            );
                            None
                        }
                    }
                } else if matches!(
                    name.as_str(),
                    "Some" | "Ok" | "Err" | "print" | "len" | "parallel_map"
                ) {
                    self.diags.push(
                        Diagnostic::new(Code::Name, *span, format!("`{name}` is not a value"))
                            .with_hint(format!("call it with `{name}(...)`")),
                    );
                    None
                } else if name == "Vector" {
                    self.diags.push(
                        Diagnostic::new(Code::Type, *span, "type `Vector` is not a value")
                            .with_hint(
                                "write `Vector[T, N]` as a type or `Vector.splat(x)` to build one",
                            ),
                    );
                    None
                } else if self.by_name.contains_key(name) || self.extern_by_name.contains_key(name)
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Name,
                            *span,
                            format!("function `{name}` is not a value"),
                        )
                        .with_hint(format!("call it with `{name}(...)`")),
                    );
                    None
                } else if self.struct_names.contains(name) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!("struct `{name}` is a type, not a value"),
                        )
                        .with_hint(format!("construct it with `{name}(...)`")),
                    );
                    None
                } else if self.enum_names.contains(name) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!("enum `{name}` is a type, not a value"),
                        )
                        .with_hint(format!("construct a variant with `{name}.Variant(...)`")),
                    );
                    None
                } else {
                    if name == "result" && self.in_ensures && !self.has_result {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *span,
                                "`result` is only available in `ensures` when the return type is Int or Bool",
                            )
                            .with_hint("use `result` only in Int/Bool functions"),
                        );
                    } else {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Name,
                                *span,
                                format!("unknown variable `{name}`"),
                            )
                            .with_hint("assign to it before use"),
                        );
                    }
                    None
                }
            }
            Expr::Unary { op, op_span, expr } => {
                let (op, result_ty, expected_inner) = match op {
                    AstUnaryOp::Neg => (UnaryOp::Neg, Ty::Int, Ty::Int),
                    AstUnaryOp::Not => (UnaryOp::Not, Ty::Bool, Ty::Bool),
                };
                let inner = self.resolve_expr(expr, None)?;
                if let Some(owner) = user_owner(&inner.ty) {
                    let method = unary_operator_method(op);
                    if let Some(&id) = self.methods.get(&(owner.clone(), method.to_string())) {
                        return self.resolve_unary_operator(
                            op, method, &owner, id, expr, inner, *op_span, expected,
                        );
                    }
                    let symbol = match op {
                        UnaryOp::Neg => "-",
                        UnaryOp::Not => "not",
                    };
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *op_span,
                            format!("operator `{symbol}` is not defined for `{owner}`"),
                        )
                        .with_hint(format!(
                            "define `def {owner}.{method}(self: ...):` or use a named method"
                        )),
                    );
                    return None;
                }
                if let Ty::Vector(elem, _) = &inner.ty {
                    let supported = matches!(
                        (op, elem.as_ref()),
                        (UnaryOp::Neg, Ty::Int) | (UnaryOp::Not, Ty::Bool)
                    );
                    let symbol = match op {
                        UnaryOp::Neg => "-",
                        UnaryOp::Not => "not",
                    };
                    if !supported {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *op_span,
                                format!(
                                    "unary `{symbol}` is not defined for `{}`",
                                    inner.ty.display()
                                ),
                            )
                            .with_hint(match op {
                                UnaryOp::Neg => "unary `-` requires `Vector[Int, N]`",
                                UnaryOp::Not => "`not` requires `Vector[Bool, N]`",
                            }),
                        );
                        return None;
                    }
                    let ty = inner.ty.clone();
                    return Some(hir::Expr {
                        kind: hir::ExprKind::Unary {
                            op,
                            expr: Box::new(inner),
                        },
                        ty,
                        span: *op_span,
                    });
                }
                if inner.ty != expected_inner {
                    let symbol = match op {
                        UnaryOp::Neg => "-",
                        UnaryOp::Not => "not",
                    };
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *op_span,
                            format!(
                                "unary `{symbol}` expects {}, found `{}`",
                                expected_inner.display(),
                                inner.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Unary {
                        op,
                        expr: Box::new(inner),
                    },
                    ty: result_ty,
                    span: *op_span,
                })
            }
            Expr::Binary {
                op,
                op_span,
                lhs,
                rhs,
            } => {
                let lhs_hir = self.resolve_expr(lhs, None)?;
                let op = map_binop(*op);
                if let Some(method) = operator_method(op)
                    && let Some(owner) = user_owner(&lhs_hir.ty)
                {
                    if let Some(&id) = self.methods.get(&(owner.clone(), method.to_string())) {
                        return self.resolve_binary_operator(
                            op, method, &owner, id, lhs, lhs_hir, rhs, *op_span, expected,
                        );
                    }
                    if op == BinOp::Ne {
                        let eq_method = operator_method(BinOp::Eq).expect("eq method");
                        if let Some(&id) = self.methods.get(&(owner.clone(), eq_method.to_string()))
                        {
                            let call = self.resolve_binary_operator(
                                BinOp::Eq,
                                eq_method,
                                &owner,
                                id,
                                lhs,
                                lhs_hir,
                                rhs,
                                *op_span,
                                expected,
                            )?;
                            return Some(negate_operator_call(call, *op_span));
                        }
                    }
                }
                let rhs_expected = if matches!(lhs_hir.ty, Ty::Vector(_, _)) {
                    Some(&lhs_hir.ty)
                } else {
                    None
                };
                let rhs_hir = self.resolve_expr(rhs, rhs_expected)?;
                if let Some(result_ty) = builtin_binary_result(op, &lhs_hir.ty, &rhs_hir.ty) {
                    return Some(hir::Expr {
                        kind: hir::ExprKind::Binary {
                            op,
                            lhs: Box::new(lhs_hir),
                            rhs: Box::new(rhs_hir),
                        },
                        ty: result_ty,
                        span: *op_span,
                    });
                }
                if let Some(method) = reverse_operator_method(op)
                    && let Some(owner) = user_owner(&rhs_hir.ty)
                {
                    if let Some(&id) = self.methods.get(&(owner.clone(), method.to_string())) {
                        return self.resolve_reverse_binary_operator(
                            op, method, &owner, id, lhs, lhs_hir, rhs, rhs_hir, *op_span, expected,
                        );
                    }
                    if op == BinOp::Ne {
                        let eq_method = reverse_operator_method(BinOp::Eq).expect("req method");
                        if let Some(&id) = self.methods.get(&(owner.clone(), eq_method.to_string()))
                        {
                            let call = self.resolve_reverse_binary_operator(
                                BinOp::Eq,
                                eq_method,
                                &owner,
                                id,
                                lhs,
                                lhs_hir,
                                rhs,
                                rhs_hir,
                                *op_span,
                                expected,
                            )?;
                            return Some(negate_operator_call(call, *op_span));
                        }
                    }
                }
                if let Some(method) = operator_method(op)
                    && let Some(owner) = user_owner(&lhs_hir.ty)
                {
                    let hint = if op == BinOp::Ne {
                        format!(
                            "define `def {owner}.op_ne(self: ..., other: ...):` or `op_eq` for automatic !=, or use a named method"
                        )
                    } else {
                        format!(
                            "define `def {owner}.{method}(self: ..., other: ...):` or use a named method"
                        )
                    };
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *op_span,
                            format!("operator `{}` is not defined for `{owner}`", op.symbol()),
                        )
                        .with_hint(hint),
                    );
                    return None;
                }
                let result_ty = self.check_binary(op, &lhs_hir, &rhs_hir, *op_span, op.symbol())?;
                Some(hir::Expr {
                    kind: hir::ExprKind::Binary {
                        op,
                        lhs: Box::new(lhs_hir),
                        rhs: Box::new(rhs_hir),
                    },
                    ty: result_ty,
                    span: *op_span,
                })
            }
            Expr::Call(call) => self.resolve_call(call, expected),
            Expr::MethodCall {
                receiver,
                method,
                method_span,
                type_args,
                args,
                span,
            } => self.resolve_method_call(
                receiver,
                method,
                *method_span,
                type_args,
                args,
                *span,
                expected,
            ),
            Expr::Field {
                base,
                field,
                field_span,
                span,
            } => self.resolve_field(base, field, *field_span, *span, expected),
            Expr::Index { base, index, span } => {
                let base_hir = self.resolve_expr(base, None)?;
                if let Ty::Vector(elem, _) = base_hir.ty.clone() {
                    let index_hir = self.resolve_lane_index(index)?;
                    return Some(hir::Expr {
                        kind: hir::ExprKind::Call {
                            callee: Callee::VectorLane,
                            type_args: Vec::new(),
                            args: vec![base_hir, index_hir],
                        },
                        ty: *elem,
                        span: *span,
                    });
                }
                if let Some(owner) = user_owner(&base_hir.ty) {
                    if let Some(&id) = self
                        .methods
                        .get(&(owner.clone(), "op_index_get".to_string()))
                    {
                        return self.resolve_custom_index_get(
                            base, base_hir, index, *span, expected, &owner, id,
                        );
                    }
                    self.reject_non_place_hir_index(base, &base_hir)?;
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "cannot index value of type `{}`; type `{owner}` has no `op_index_get` method",
                                base_hir.ty.display()
                            ),
                        )
                        .with_hint(format!(
                            "define `def {owner}.op_index_get(self: ..., index: ...):` or index a `List[T]`/`Vector[T, N]` value"
                        )),
                    );
                    return None;
                }
                self.resolve_list_index(base, base_hir, index, *span)
            }
            Expr::ListLit { items, span } => self.resolve_list_lit(items, *span, expected),
            Expr::TupleLit { items, span } => self.resolve_tuple_lit(items, *span, expected),
        }
    }

    fn resolve_tuple_lit(
        &mut self,
        items: &[Expr],
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        let expected_elems = match expected {
            Some(Ty::Tuple(elems)) if elems.len() == items.len() => Some(elems.clone()),
            Some(Ty::Tuple(elems)) => {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        span,
                        format!(
                            "tuple literal has {} element(s), expected {}",
                            items.len(),
                            elems.len()
                        ),
                    )
                    .with_hint("provide exactly one value per tuple element"),
                );
                None
            }
            _ => None,
        };
        let mut lowered = Vec::with_capacity(items.len());
        let mut tys = Vec::with_capacity(items.len());
        let mut ok = expected_elems.is_some() || !matches!(expected, Some(Ty::Tuple(_)));
        for (index, item) in items.iter().enumerate() {
            let expected_item = expected_elems.as_ref().map(|elems| &elems[index]);
            let Some(expr) = self.resolve_expr(item, expected_item) else {
                ok = false;
                continue;
            };
            if expr.ty == Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        "tuple elements cannot have type None",
                    )
                    .with_hint("use value elements"),
                );
                ok = false;
                continue;
            }
            if let Some(elem_ty) = expected_item {
                if expr.ty != *elem_ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            expr.span,
                            format!(
                                "tuple element has type `{}`, expected `{}`",
                                expr.ty.display(),
                                elem_ty.display()
                            ),
                        )
                        .with_hint("tuple element types must match the annotation"),
                    );
                    ok = false;
                    continue;
                }
            }
            tys.push(expr.ty.clone());
            lowered.push(expr);
        }
        if !ok || lowered.len() != items.len() {
            return None;
        }
        Some(hir::Expr {
            kind: hir::ExprKind::TupleLit(lowered),
            ty: Ty::Tuple(tys),
            span,
        })
    }

    fn resolve_vector_lit(
        &mut self,
        items: &[Expr],
        elem_ty: Ty,
        lanes: u32,
        span: Span,
    ) -> Option<hir::Expr> {
        let vector_ty = Ty::Vector(Box::new(elem_ty.clone()), lanes);
        let mut lowered = Vec::with_capacity(items.len());
        let mut ok = items.len() == lanes as usize;
        if !ok {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "vector literal for `{}` requires {lanes} element(s), found {}",
                        vector_ty.display(),
                        items.len()
                    ),
                )
                .with_hint("provide exactly one element per lane"),
            );
        }
        for item in items {
            let Some(expr) = self.resolve_expr(item, Some(&elem_ty)) else {
                ok = false;
                continue;
            };
            if expr.ty != elem_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        format!(
                            "vector element has type `{}`, expected `{}`",
                            expr.ty.display(),
                            elem_ty.display()
                        ),
                    )
                    .with_hint("all vector lanes must have the same element type"),
                );
                ok = false;
                continue;
            }
            lowered.push(expr);
        }
        if !ok {
            return None;
        }
        Some(hir::Expr {
            kind: hir::ExprKind::ListLit(lowered),
            ty: vector_ty,
            span,
        })
    }

    fn resolve_list_lit(
        &mut self,
        items: &[Expr],
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        if let Some(Ty::Vector(elem, lanes)) = expected {
            return self.resolve_vector_lit(items, (**elem).clone(), *lanes, span);
        }
        let expected_elem = match expected {
            Some(Ty::List(inner)) => Some((**inner).clone()),
            _ => None,
        };
        if items.is_empty() {
            let Some(elem) = expected_elem else {
                self.diags.push(
                    Diagnostic::new(Code::Type, span, "cannot infer element type of empty list")
                        .with_hint("annotate the binding, e.g. `xs: List[Int] = []`"),
                );
                return None;
            };
            return Some(hir::Expr {
                kind: hir::ExprKind::ListLit(Vec::new()),
                ty: Ty::List(Box::new(elem)),
                span,
            });
        }
        let first = self.resolve_expr(&items[0], expected_elem.as_ref())?;
        if first.ty == Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    first.span,
                    "list elements cannot have type None",
                )
                .with_hint("use value elements"),
            );
            return None;
        }
        let elem_ty = expected_elem.unwrap_or_else(|| first.ty.clone());
        if first.ty != elem_ty {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    first.span,
                    format!(
                        "list element has type `{}`, expected `{}`",
                        first.ty.display(),
                        elem_ty.display()
                    ),
                )
                .with_hint("all list elements must have the same type"),
            );
            return None;
        }
        let mut lowered = vec![first];
        for item in &items[1..] {
            let expr = self.resolve_expr(item, Some(&elem_ty))?;
            if expr.ty != elem_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        format!(
                            "list element has type `{}`, expected `{}`",
                            expr.ty.display(),
                            elem_ty.display()
                        ),
                    )
                    .with_hint("all list elements must have the same type"),
                );
                return None;
            }
            lowered.push(expr);
        }
        Some(hir::Expr {
            kind: hir::ExprKind::ListLit(lowered),
            ty: Ty::List(Box::new(elem_ty)),
            span,
        })
    }

    fn resolve_field(
        &mut self,
        base: &Expr,
        field: &str,
        field_span: Span,
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        // Qualified member access through a module alias (D131).
        if let Expr::Field {
            base: inner_base,
            field: type_name,
            span: type_span,
            ..
        } = base
            && let Some((alias, target)) = self.alias_target(inner_base)
        {
            if let Some(kind) = self.module_exports[target].types.get(type_name).copied() {
                if kind == TypeKind::Enum {
                    let receiver = Expr::Ident(type_name.clone(), *type_span);
                    return self.resolve_field(&receiver, field, field_span, span, expected);
                }
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        field_span,
                        format!(
                            "cannot access member `{field}` on type `{type_name}` through module alias `{alias}`"
                        ),
                    )
                    .with_hint(format!(
                        "construct a `{type_name}` value first; associated functions are called as `{alias}.{type_name}.name(...)`"
                    )),
                );
                return None;
            }
            self.emit_alias_member_diag(&alias, type_name, target, *type_span);
            return None;
        }
        if let Some((alias, target)) = self.alias_target(base) {
            if let Some(value) = self.module_exports[target].constants.get(field) {
                return Some(Self::const_literal(value, span));
            }
            if self.module_exports[target].types.contains_key(field) {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        field_span,
                        format!("`{alias}.{field}` is a type, not a value"),
                    )
                    .with_hint(format!("construct it with `{alias}.{field}(...)`")),
                );
                return None;
            }
            if self.module_exports[target].functions.contains_key(field) {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        field_span,
                        format!("`{alias}.{field}` is a function, not a value"),
                    )
                    .with_hint(format!("call it with `{alias}.{field}(...)`")),
                );
                return None;
            }
            self.emit_alias_member_diag(&alias, field, target, field_span);
            return None;
        }
        // Unit enum variant construction: `Enum.Variant`.
        if let Expr::Ident(name, _) = base
            && self.lookup(name).is_none()
            && self.enum_names.contains(name)
            && let Some(def) = self.defs.enum_def(name)
        {
            if let Some(index) = def.variants.iter().position(|v| v.name == field) {
                let variant = &def.variants[index];
                if !variant.fields.is_empty() {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            field_span,
                            format!(
                                "variant `{name}.{field}` has {} fields",
                                variant.fields.len()
                            ),
                        )
                        .with_hint(format!(
                            "construct it with `{name}.{field}(...)` and bind all fields"
                        )),
                    );
                    // Still resolve synthetic arguments? Return None.
                    return None;
                }
                return self.resolve_enum_variant(
                    name,
                    index,
                    &[],
                    &[],
                    field_span,
                    span,
                    expected,
                );
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    field_span,
                    format!("enum `{name}` has no variant `{field}`"),
                )
                .with_hint("check the variant name"),
            );
            return None;
        }
        if !base.is_place() {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    base.span(),
                    "field access requires a variable, field, or list element",
                )
                .with_hint("bind the value to a variable first"),
            );
            return None;
        }
        let base_hir = self.resolve_expr(base, None)?;
        if let Ty::Tuple(elems) = base_hir.ty.clone() {
            let Some(index) = field.parse::<usize>().ok() else {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        field_span,
                        format!("tuple has no field `{field}`"),
                    )
                    .with_hint(format!(
                        "tuple fields are numeric: `.0` through `.{}`",
                        elems.len().saturating_sub(1)
                    )),
                );
                return None;
            };
            let Some(field_ty) = elems.get(index).cloned() else {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        field_span,
                        format!(
                            "tuple field `{index}` is out of range for `{}`",
                            base_hir.ty.display()
                        ),
                    )
                    .with_hint(format!(
                        "valid tuple fields are `.0` through `.{}`",
                        elems.len().saturating_sub(1)
                    )),
                );
                return None;
            };
            return Some(hir::Expr {
                kind: hir::ExprKind::Field {
                    base: Box::new(base_hir),
                    field: index,
                },
                ty: field_ty,
                span,
            });
        }
        let (struct_name, field_args) = match &base_hir.ty {
            Ty::Struct(name) => (name.clone(), Vec::new()),
            Ty::Generic(name, args) if self.struct_names.contains(name) => {
                (name.clone(), args.clone())
            }
            _ => {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        field_span,
                        format!(
                            "cannot access field `{field}` on type `{}`",
                            base_hir.ty.display()
                        ),
                    )
                    .with_hint("field access works on struct values"),
                );
                return None;
            }
        };
        let Some(def) = self.defs.struct_def(&struct_name) else {
            return None;
        };
        let Some(index) = def.fields.iter().position(|f| f.name == field) else {
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    field_span,
                    format!("struct `{struct_name}` has no field `{field}`"),
                )
                .with_hint("check the field name"),
            );
            return None;
        };
        if !def.fields[index].visible && def.module.as_str() != self.current_module.as_str() {
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    field_span,
                    format!(
                        "field `{field}` of struct `{struct_name}` is private to module `{}`",
                        def.module
                    ),
                )
                .with_hint(format!(
                    "mark the field `pub` in module `{}` or access it through a method",
                    def.module
                )),
            );
            return None;
        }
        let ast_subst: HashMap<String, Ty> = def
            .type_params
            .iter()
            .cloned()
            .zip(field_args.iter().cloned())
            .collect();
        let field_ty = def.fields[index].ty.substitute(&ast_subst);
        Some(hir::Expr {
            kind: hir::ExprKind::Field {
                base: Box::new(base_hir),
                field: index,
            },
            ty: field_ty,
            span,
        })
    }

    /// Resolve one positional argument against a function/method parameter,
    /// enforcing value type checking and reference-variable rules.
    fn resolve_direct_arg(
        &mut self,
        arg_ast: &Expr,
        param: &ParamSig,
        callee: &str,
    ) -> Option<hir::Expr> {
        match param.mode {
            ParamMode::Value => {
                let expr = self.resolve_expr(arg_ast, Some(&param.ty))?;
                if expr.ty != param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            expr.span,
                            format!(
                                "argument of `{callee}` must be `{}`, found `{}`",
                                param.ty.display(),
                                expr.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                Some(expr)
            }
            ParamMode::Ref | ParamMode::MutRef => {
                let Expr::Ident(name, span) = arg_ast else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg_ast.span(),
                            format!(
                                "parameter `{}` of `{callee}` is a reference; pass a variable",
                                param.name
                            ),
                        )
                        .with_hint("bind the value to a variable and pass it"),
                    );
                    return None;
                };
                let Some(local_id) = self.lookup(name) else {
                    self.diags.push(
                        Diagnostic::new(Code::Name, *span, format!("unknown variable `{name}`"))
                            .with_hint("assign to it before using it as a reference"),
                    );
                    return None;
                };
                let local = &self.locals[local_id as usize];
                if local.ty != param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "argument of `{callee}` must be `{}`, found `{}`",
                                param.ty.display(),
                                local.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                if param.mode == ParamMode::MutRef
                    && matches!(local.kind, LocalKind::ParamRef { mutable: false })
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Ownership,
                            *span,
                            format!(
                                "cannot pass `{name}` as `mut ref`: it is an immutable reference"
                            ),
                        )
                        .with_hint("declare the parameter as `mut ref`"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Local(local_id),
                    ty: local.ty.clone(),
                    span: *span,
                })
            }
        }
    }

    fn nominal_pattern(name: &str, type_params: &[String]) -> Ty {
        Ty::Generic(
            name.to_string(),
            type_params
                .iter()
                .map(|param| Ty::Param(param.clone()))
                .collect(),
        )
    }

    fn finish_type_param_inference(
        &mut self,
        type_params: &[String],
        subst: &HashMap<String, Ty>,
        span: Span,
        type_name: &str,
        callee: &str,
        kind: &str,
    ) -> Option<Ty> {
        for type_param in type_params {
            if !subst.contains_key(type_param) {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        span,
                        format!(
                            "cannot infer type parameter `{type_param}` for generic {kind} `{callee}`"
                        ),
                    )
                    .with_hint(if kind == "variant" {
                        format!(
                            "annotate the value as `{type_name}[...]` or pass explicit `{callee}[...](...)` type arguments"
                        )
                    } else {
                        format!(
                            "annotate the value with `{callee}[...]`, pass an argument whose type determines `{type_param}`, or use explicit `[...]` type arguments"
                        )
                    }),
                );
                return None;
            }
        }
        let args: Vec<Ty> = type_params.iter().map(|p| subst[p].clone()).collect();
        Some(Ty::Generic(type_name.to_string(), args))
    }

    fn resolve_enum_variant(
        &mut self,
        name: &str,
        index: usize,
        type_args: &[TypeAnn],
        args: &[Expr],
        type_arg_span: Span,
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        let def = self.defs.enum_def(name)?.clone();
        let variant = def.variants.get(index)?.clone();
        if def.type_params.is_empty() {
            if !type_args.is_empty() {
                self.reject_type_args(
                    type_args,
                    &format!("variant `{name}.{}`", variant.name),
                    type_arg_span,
                );
                return None;
            }
            if variant.fields.len() != args.len() {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        type_arg_span,
                        format!(
                            "variant `{name}.{}` expects {} arguments, found {}",
                            variant.name,
                            variant.fields.len(),
                            args.len()
                        ),
                    )
                    .with_hint("pass one argument per variant field"),
                );
                return None;
            }
            let mut fields = Vec::new();
            for (arg, expected_ty) in args.iter().zip(&variant.fields) {
                let expr = self.resolve_expr(arg, Some(expected_ty))?;
                if expr.ty != *expected_ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            expr.span,
                            format!(
                                "variant field has type `{}`, expected `{}`",
                                expr.ty.display(),
                                expected_ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                fields.push(expr);
            }
            let ty = Ty::Enum(name.to_string());
            return Some(hir::Expr {
                kind: hir::ExprKind::EnumLit {
                    ty: ty.clone(),
                    variant: index as u32,
                    fields,
                },
                ty,
                span,
            });
        }
        let mut subst = if !type_args.is_empty() {
            self.resolve_explicit_type_args(
                type_args,
                &def.type_params,
                &format!("{name}.{}", variant.name),
                "variant",
                type_arg_span,
            )?
        } else {
            let mut subst = HashMap::new();
            if let Some(expected) = expected {
                let pattern = Self::nominal_pattern(name, &def.type_params);
                let mut trial = subst.clone();
                if unify_pattern(&pattern, expected, &mut trial).is_ok() {
                    subst = trial;
                }
            }
            subst
        };
        if variant.fields.len() != args.len() {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    type_arg_span,
                    format!(
                        "variant `{name}.{}` expects {} arguments, found {}",
                        variant.name,
                        variant.fields.len(),
                        args.len()
                    ),
                )
                .with_hint("pass one argument per variant field"),
            );
            return None;
        }
        let mut fields = Vec::new();
        for (arg, field_ty) in args.iter().zip(&variant.fields) {
            let partial = field_ty.substitute(&subst);
            let arg_expected = if partial.contains_param() {
                None
            } else {
                Some(&partial)
            };
            let expr = self.resolve_expr(arg, arg_expected)?;
            let mut trial = subst.clone();
            if unify_pattern(field_ty, &expr.ty, &mut trial).is_err() {
                let expected_ty = field_ty.substitute(&subst);
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        format!(
                            "variant field has type `{}`, expected `{}`",
                            expr.ty.display(),
                            expected_ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            subst = trial;
            fields.push(expr);
        }
        let callee = format!("{name}.{}", variant.name);
        let ty = self.finish_type_param_inference(
            &def.type_params,
            &subst,
            type_arg_span,
            name,
            &callee,
            "variant",
        )?;
        for (expr, field_ty) in fields.iter().zip(&variant.fields) {
            let expected_ty = field_ty.substitute(&subst);
            if expr.ty != expected_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        format!(
                            "variant field has type `{}`, expected `{}`",
                            expr.ty.display(),
                            expected_ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
        }
        Some(hir::Expr {
            kind: hir::ExprKind::EnumLit {
                ty: ty.clone(),
                variant: index as u32,
                fields,
            },
            ty,
            span,
        })
    }

    fn resolve_struct_variant(
        &mut self,
        name: &str,
        def: &hir::StructDef,
        call: &ast::Call,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        if def.fields.len() != call.args.len() {
            for arg in &call.args {
                let _ = self.resolve_expr(arg, None);
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    call.callee_span,
                    format!(
                        "struct `{name}` expects {} arguments, found {}",
                        def.fields.len(),
                        call.args.len()
                    ),
                )
                .with_hint("pass one argument per field in declaration order"),
            );
            return None;
        }
        let mut subst = if !call.type_args.is_empty() {
            self.resolve_explicit_type_args(
                &call.type_args,
                &def.type_params,
                name,
                "struct",
                call.callee_span,
            )?
        } else {
            let mut subst = HashMap::new();
            if let Some(expected) = expected {
                let pattern = Self::nominal_pattern(name, &def.type_params);
                let mut trial = subst.clone();
                if unify_pattern(&pattern, expected, &mut trial).is_ok() {
                    subst = trial;
                }
            }
            subst
        };
        let mut fields = Vec::new();
        for (arg, field) in call.args.iter().zip(&def.fields) {
            let partial = field.ty.substitute(&subst);
            let arg_expected = if partial.contains_param() {
                None
            } else {
                Some(&partial)
            };
            let expr = self.resolve_expr(arg, arg_expected)?;
            let mut trial = subst.clone();
            if unify_pattern(&field.ty, &expr.ty, &mut trial).is_err() {
                let expected_ty = field.ty.substitute(&subst);
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        format!(
                            "field `{}` of `{name}` expects `{}`, found `{}`",
                            field.name,
                            expected_ty.display(),
                            expr.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            subst = trial;
            fields.push(expr);
        }
        let ty = self.finish_type_param_inference(
            &def.type_params,
            &subst,
            call.callee_span,
            name,
            name,
            "struct",
        )?;
        for (expr, field) in fields.iter().zip(&def.fields) {
            let expected_ty = field.ty.substitute(&subst);
            if expr.ty != expected_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        expr.span,
                        format!(
                            "field `{}` of `{name}` expects `{}`, found `{}`",
                            field.name,
                            expected_ty.display(),
                            expr.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
        }
        Some(hir::Expr {
            kind: hir::ExprKind::StructLit {
                struct_name: name.to_string(),
                fields,
            },
            ty,
            span: call.span,
        })
    }

    fn resolve_associated_call(
        &mut self,
        owner: &str,
        method: &str,
        type_args: &[TypeAnn],
        args: &[Expr],
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        let id = *self
            .associated
            .get(&(owner.to_string(), method.to_string()))
            .expect("associated call checked by caller");
        let sig = &self.sigs[id as usize];
        if sig.type_params.is_empty() && !type_args.is_empty() {
            self.reject_type_args(
                type_args,
                &format!("associated function `{}`", sig.name),
                span,
            );
            return None;
        }
        let expected_args = sig.params.len();
        if args.len() != expected_args {
            for arg in args {
                let _ = self.resolve_expr(arg, None);
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "associated function `{}` expects {} arguments, found {}",
                        sig.name,
                        expected_args,
                        args.len()
                    ),
                )
                .with_hint("pass one argument per parameter"),
            );
            return None;
        }
        let mut all_args = Vec::with_capacity(expected_args);
        if sig.type_params.is_empty() {
            for (arg_ast, param) in args.iter().zip(&sig.params) {
                all_args.push(self.resolve_direct_arg(arg_ast, param, &sig.name)?);
            }
            return Some(hir::Expr {
                kind: hir::ExprKind::Call {
                    callee: Callee::Function(id),
                    type_args: Vec::new(),
                    args: all_args,
                },
                ty: sig.ret_ty.clone(),
                span,
            });
        }
        let mut subst = if type_args.is_empty() {
            Self::generic_subst(sig, expected)
        } else {
            self.resolve_explicit_type_args(
                type_args,
                &sig.type_params,
                &sig.name,
                "associated function",
                span,
            )?
        };
        for (arg_ast, param) in args.iter().zip(&sig.params) {
            all_args.push(self.resolve_generic_arg(arg_ast, param, &mut subst, &sig.name)?);
        }
        let ret_ty =
            self.finish_generic_call(sig, &subst, span, &sig.name, "associated function")?;
        let explicit: Vec<Ty> = sig
            .type_params
            .iter()
            .map(|param| subst[param].clone())
            .collect();
        Some(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::Function(id),
                type_args: explicit,
                args: all_args,
            },
            ty: ret_ty,
            span,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_in_place_operator(
        &mut self,
        op: BinOp,
        compound_sym: &str,
        owner: &str,
        id: FunctionId,
        target_ast: &Expr,
        target_hir: &hir::Expr,
        value_ast: &Expr,
        op_span: Span,
    ) -> Option<hir::Stmt> {
        let sig = self.sigs[id as usize].clone();
        let sym = compound_sym;
        if sig.params.len() != 2 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{sym}` method `{}` must take 2 parameters (self and one operand), found {}",
                        sig.name,
                        sig.params.len()
                    ),
                )
                .with_hint(format!(
                    "define `def {owner}.{}(self: mut ref {owner}, other: ...):`",
                    sig.name
                        .strip_prefix(&format!("{owner}."))
                        .unwrap_or(&sig.name)
                )),
            );
            return None;
        }
        if sig.params[0].mode != ParamMode::MutRef {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{sym}` method `{}` must take `self` as `mut ref {owner}`",
                        sig.name
                    ),
                )
                .with_hint("in-place operator methods mutate the target in place"),
            );
            return None;
        }
        if sig.ret_ty != Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{sym}` method `{}` must return `None`, found `{}`",
                        sig.name,
                        sig.ret_ty.display()
                    ),
                )
                .with_hint("in-place operator methods mutate `self` and return None"),
            );
            return None;
        }
        if !matches!(target_ast, Expr::Ident(..)) {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    target_ast.span(),
                    format!(
                        "compound assignment `{sym}` requires a variable target for `{}`",
                        sig.name
                    ),
                )
                .with_hint(format!(
                    "bind the target to a variable or write `target = target {} value`",
                    op.symbol()
                )),
            );
            return None;
        }
        let (receiver_arg, operand_arg, type_args) = if sig.type_params.is_empty() {
            let receiver_param = sig.params[0].clone();
            let operand_param = sig.params[1].clone();
            let receiver_arg = self.resolve_direct_arg(target_ast, &receiver_param, &sig.name)?;
            let operand_arg = self.resolve_direct_arg(value_ast, &operand_param, &sig.name)?;
            (receiver_arg, operand_arg, Vec::new())
        } else {
            let mut subst = HashMap::new();
            let receiver_param = sig.params[0].clone();
            let receiver_arg = self.resolve_generic_operator_receiver(
                &sig,
                &receiver_param,
                target_ast,
                target_hir.clone(),
                &mut subst,
            )?;
            let operand_arg =
                self.resolve_generic_arg(value_ast, &sig.params[1], &mut subst, &sig.name)?;
            let ret_ty =
                self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
            if ret_ty != Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        op_span,
                        format!(
                            "operator `{sym}` method `{}` must return `None`, found `{}`",
                            sig.name,
                            ret_ty.display()
                        ),
                    )
                    .with_hint("in-place operator methods mutate `self` and return None"),
                );
                return None;
            }
            let type_args = Self::operator_type_args(&sig, &subst);
            (receiver_arg, operand_arg, type_args)
        };
        Some(hir::Stmt::Expr(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: hir::Callee::Function(id),
                type_args,
                args: vec![receiver_arg, operand_arg],
            },
            ty: Ty::None,
            span: op_span,
        }))
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_operator_compound_place(
        &mut self,
        target_ast: &Expr,
        target_hir: &hir::Expr,
        op: BinOp,
        sym: &str,
        value: &Expr,
        span: Span,
    ) -> Option<hir::Stmt> {
        let target_ty = target_hir.ty.clone();
        let lane = place_contains_lane(target_hir);
        if let Some(owner) = user_owner(&target_ty) {
            let method = compound_operator_method(op).expect("compound operator method");
            if let Some(&id) = self.methods.get(&(owner.clone(), method.to_string())) {
                if lane {
                    return self.reject_lane_compound_target(target_ast, sym);
                }
                return self.resolve_forward_in_place_place_call(
                    op, sym, &owner, id, target_hir, value, span,
                );
            }
            if let Some(bin_method) = operator_method(op)
                && let Some(&id) = self.methods.get(&(owner.clone(), bin_method.to_string()))
            {
                if lane {
                    return self.reject_lane_compound_target(target_ast, sym);
                }
                return self.resolve_forward_binary_place_call(
                    op, sym, &owner, bin_method, id, target_hir, value, span,
                );
            }
            let value_hir = self.resolve_expr(value, None)?;
            if value_hir.ty == Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        value_hir.span,
                        "cannot assign a value of type None",
                    )
                    .with_hint("call statements returning None cannot be used as values"),
                );
                return None;
            }
            if let Some(in_place_method) = reverse_compound_operator_method(op)
                && let Some(rhs_owner) = user_owner(&value_hir.ty)
                && let Some(&id) = self
                    .methods
                    .get(&(rhs_owner.clone(), in_place_method.to_string()))
            {
                if lane {
                    return self.reject_lane_compound_target(target_ast, sym);
                }
                return self.resolve_reverse_in_place_place_call(
                    op, sym, &rhs_owner, id, target_hir, value, &value_hir, span,
                );
            }
            if let Some(rev_method) = reverse_operator_method(op)
                && let Some(rhs_owner) = user_owner(&value_hir.ty)
                && let Some(&id) = self
                    .methods
                    .get(&(rhs_owner.clone(), rev_method.to_string()))
            {
                if lane {
                    return self.reject_lane_compound_target(target_ast, sym);
                }
                return self.resolve_reverse_binary_place_call(
                    op, sym, &rhs_owner, rev_method, id, target_hir, value, &value_hir, span,
                );
            }
            let bin_method = operator_method(op).unwrap_or(method);
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!("operator `{sym}` is not defined for `{owner}`"),
                )
                .with_hint(format!(
                    "define `def {owner}.{method}(self: mut ref {owner}, other: ...):` or `def {owner}.{bin_method}(self: ..., other: ...):` or write `target = target {} value`",
                    op.symbol()
                )),
            );
            return None;
        }
        let value_hir = self.resolve_expr(value, Some(&target_ty))?;
        if value_hir.ty == Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    value_hir.span,
                    "cannot assign a value of type None",
                )
                .with_hint("call statements returning None cannot be used as values"),
            );
            return None;
        }
        if builtin_binary_result(op, &target_hir.ty, &value_hir.ty).is_some() {
            let result_ty = self.check_binary(op, target_hir, &value_hir, span, sym)?;
            if result_ty != target_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        span,
                        format!(
                            "compound assignment result `{}` does not match target type `{}`",
                            result_ty.display(),
                            target_ty.display()
                        ),
                    )
                    .with_hint("compound assignment must keep the target type"),
                );
                return None;
            }
            return Some(hir::Stmt::CompoundAssign {
                target: target_hir.clone(),
                op,
                value: value_hir,
                span,
            });
        }
        if let Some(in_place_method) = reverse_compound_operator_method(op)
            && let Some(rhs_owner) = user_owner(&value_hir.ty)
            && let Some(&id) = self
                .methods
                .get(&(rhs_owner.clone(), in_place_method.to_string()))
        {
            if lane {
                return self.reject_lane_compound_target(target_ast, sym);
            }
            return self.resolve_reverse_in_place_place_call(
                op, sym, &rhs_owner, id, target_hir, value, &value_hir, span,
            );
        }
        if let Some(rev_method) = reverse_operator_method(op)
            && let Some(rhs_owner) = user_owner(&value_hir.ty)
            && let Some(&id) = self
                .methods
                .get(&(rhs_owner.clone(), rev_method.to_string()))
        {
            if lane {
                return self.reject_lane_compound_target(target_ast, sym);
            }
            return self.resolve_reverse_binary_place_call(
                op, sym, &rhs_owner, rev_method, id, target_hir, value, &value_hir, span,
            );
        }
        let result_ty = self.check_binary(op, target_hir, &value_hir, span, sym)?;
        if result_ty != target_ty {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "compound assignment result `{}` does not match target type `{}`",
                        result_ty.display(),
                        target_ty.display()
                    ),
                )
                .with_hint("compound assignment must keep the target type"),
            );
            return None;
        }
        Some(hir::Stmt::CompoundAssign {
            target: target_hir.clone(),
            op,
            value: value_hir,
            span,
        })
    }

    fn reject_lane_compound_target(&mut self, target_ast: &Expr, sym: &str) -> Option<hir::Stmt> {
        self.diags.push(
            Diagnostic::new(
                Code::Type,
                target_ast.span(),
                format!("overloaded compound assignment `{sym}` cannot target a vector lane"),
            )
            .with_hint("bind the lane value to a variable, mutate it, and assign it back"),
        );
        None
    }

    fn unify_place_receiver(
        &mut self,
        sig: &FuncSig,
        param: &ParamSig,
        target_hir: &hir::Expr,
        subst: &mut HashMap<String, Ty>,
    ) -> Option<()> {
        let mut trial = subst.clone();
        if unify_pattern(&param.ty, &target_hir.ty, &mut trial).is_err() {
            let expected = param.ty.substitute(subst);
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    target_hir.span,
                    format!(
                        "receiver of method `{}` must be `{}`, found `{}`",
                        sig.name,
                        expected.display(),
                        target_hir.ty.display()
                    ),
                )
                .with_hint("no implicit conversions"),
            );
            return None;
        }
        *subst = trial;
        Some(())
    }

    fn unify_place_arg(
        &mut self,
        sig: &FuncSig,
        param: &ParamSig,
        target_hir: &hir::Expr,
        subst: &mut HashMap<String, Ty>,
    ) -> Option<()> {
        let mut trial = subst.clone();
        if unify_pattern(&param.ty, &target_hir.ty, &mut trial).is_err() {
            let expected = param.ty.substitute(subst);
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    target_hir.span,
                    format!(
                        "argument of `{}` must be `{}`, found `{}`",
                        sig.name,
                        expected.display(),
                        target_hir.ty.display()
                    ),
                )
                .with_hint("no implicit conversions"),
            );
            return None;
        }
        *subst = trial;
        Some(())
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_forward_in_place_place_call(
        &mut self,
        op: BinOp,
        compound_sym: &str,
        owner: &str,
        id: FunctionId,
        target_hir: &hir::Expr,
        value_ast: &Expr,
        op_span: Span,
    ) -> Option<hir::Stmt> {
        let sig = self.sigs[id as usize].clone();
        let method_name = sig
            .name
            .strip_prefix(&format!("{owner}."))
            .unwrap_or(&sig.name)
            .to_string();
        if sig.params.len() != 2 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must take 2 parameters (self and one operand), found {}",
                        sig.name,
                        sig.params.len()
                    ),
                )
                .with_hint(format!(
                    "define `def {owner}.{method_name}(self: mut ref {owner}, other: ...):`"
                )),
            );
            return None;
        }
        if sig.params[0].mode != ParamMode::MutRef {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must take `self` as `mut ref {owner}`",
                        sig.name
                    ),
                )
                .with_hint("in-place operator methods mutate the target in place"),
            );
            return None;
        }
        if sig.ret_ty != Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must return `None`, found `{}`",
                        sig.name,
                        sig.ret_ty.display()
                    ),
                )
                .with_hint("in-place operator methods mutate `self` and return None"),
            );
            return None;
        }
        let (value_expr, type_args) = if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            if target_hir.ty != receiver_param.ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        target_hir.span,
                        format!(
                            "receiver of method `{}` must be `{}`, found `{}`",
                            sig.name,
                            receiver_param.ty.display(),
                            target_hir.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            let value_expr = self.resolve_direct_arg(value_ast, &sig.params[1], &sig.name)?;
            (value_expr, Vec::new())
        } else {
            let mut subst = HashMap::new();
            self.unify_place_receiver(&sig, &sig.params[0], target_hir, &mut subst)?;
            let value_expr =
                self.resolve_generic_arg(value_ast, &sig.params[1], &mut subst, &sig.name)?;
            let ret_ty =
                self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
            if ret_ty != Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        op_span,
                        format!(
                            "operator `{compound_sym}` method `{}` must return `None`, found `{}`",
                            sig.name,
                            ret_ty.display()
                        ),
                    )
                    .with_hint("in-place operator methods mutate `self` and return None"),
                );
                return None;
            }
            (value_expr, Self::operator_type_args(&sig, &subst))
        };
        Some(hir::Stmt::OperatorCompoundPlace {
            target: target_hir.clone(),
            op,
            value: value_expr,
            method: id,
            type_args,
            shape: hir::CompoundPlaceShape::ForwardInPlace,
            span: op_span,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_forward_binary_place_call(
        &mut self,
        op: BinOp,
        compound_sym: &str,
        owner: &str,
        method: &str,
        id: FunctionId,
        target_hir: &hir::Expr,
        value_ast: &Expr,
        op_span: Span,
    ) -> Option<hir::Stmt> {
        self.validate_binary_operator(op, method, owner, id, op_span)?;
        let sig = self.sigs[id as usize].clone();
        let (value_expr, type_args, ret_ty) = if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            if target_hir.ty != receiver_param.ty {
                let (message, hint) = if receiver_param.mode == ParamMode::Value {
                    (
                        format!(
                            "receiver of method `{}` must be `{}`, found `{}`",
                            sig.name,
                            receiver_param.ty.display(),
                            target_hir.ty.display()
                        ),
                        "no implicit conversions",
                    )
                } else {
                    (
                        format!(
                            "argument of `{}` must be `{}`, found `{}`",
                            sig.name,
                            receiver_param.ty.display(),
                            target_hir.ty.display()
                        ),
                        "no implicit conversions",
                    )
                };
                self.diags
                    .push(Diagnostic::new(Code::Type, target_hir.span, message).with_hint(hint));
                return None;
            }
            let value_expr = self.resolve_direct_arg(value_ast, &sig.params[1], &sig.name)?;
            (value_expr, Vec::new(), sig.ret_ty.clone())
        } else {
            let mut subst = Self::generic_subst(&sig, Some(&target_hir.ty));
            self.unify_place_receiver(&sig, &sig.params[0], target_hir, &mut subst)?;
            let value_expr =
                self.resolve_generic_arg(value_ast, &sig.params[1], &mut subst, &sig.name)?;
            let ret_ty =
                self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
            (value_expr, Self::operator_type_args(&sig, &subst), ret_ty)
        };
        if ret_ty != target_hir.ty {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "compound assignment result `{}` does not match target type `{}`",
                        ret_ty.display(),
                        target_hir.ty.display()
                    ),
                )
                .with_hint("compound assignment must keep the target type"),
            );
            return None;
        }
        let _ = (compound_sym, owner, method);
        Some(hir::Stmt::OperatorCompoundPlace {
            target: target_hir.clone(),
            op,
            value: value_expr,
            method: id,
            type_args,
            shape: hir::CompoundPlaceShape::ForwardBinary,
            span: op_span,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_reverse_in_place_place_call(
        &mut self,
        op: BinOp,
        compound_sym: &str,
        owner: &str,
        id: FunctionId,
        target_hir: &hir::Expr,
        value_ast: &Expr,
        value_hir: &hir::Expr,
        op_span: Span,
    ) -> Option<hir::Stmt> {
        let sig = self.sigs[id as usize].clone();
        let method_name = sig
            .name
            .strip_prefix(&format!("{owner}."))
            .unwrap_or(&sig.name)
            .to_string();
        if sig.params.len() != 2 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must take 2 parameters (self and one target), found {}",
                        sig.name,
                        sig.params.len()
                    ),
                )
                .with_hint(format!(
                    "define `def {owner}.{method_name}(self: ..., target: mut ref {}):`",
                    target_hir.ty.display()
                )),
            );
            return None;
        }
        if sig.params[1].mode != ParamMode::MutRef {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must take its target as `mut ref`",
                        sig.name
                    ),
                )
                .with_hint(
                    "reverse in-place operator methods mutate the left target through a `mut ref` parameter",
                ),
            );
            return None;
        }
        if sig.ret_ty != Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must return `None`, found `{}`",
                        sig.name,
                        sig.ret_ty.display()
                    ),
                )
                .with_hint("in-place operator methods mutate the target and return None"),
            );
            return None;
        }
        let (value_expr, type_args) = if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            let receiver_expr = if receiver_param.mode == ParamMode::Value {
                if value_hir.ty != receiver_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            value_hir.span,
                            format!(
                                "receiver of method `{}` must be `{}`, found `{}`",
                                sig.name,
                                receiver_param.ty.display(),
                                value_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                value_hir.clone()
            } else {
                self.resolve_direct_arg(value_ast, receiver_param, &sig.name)?
            };
            let target_param = &sig.params[1];
            if target_hir.ty != target_param.ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        target_hir.span,
                        format!(
                            "argument of `{}` must be `{}`, found `{}`",
                            sig.name,
                            target_param.ty.display(),
                            target_hir.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            (receiver_expr, Vec::new())
        } else {
            let mut subst = HashMap::new();
            let receiver_expr = self.resolve_generic_operator_receiver(
                &sig,
                &sig.params[0],
                value_ast,
                value_hir.clone(),
                &mut subst,
            )?;
            self.unify_place_arg(&sig, &sig.params[1], target_hir, &mut subst)?;
            let ret_ty =
                self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
            if ret_ty != Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        op_span,
                        format!(
                            "operator `{compound_sym}` method `{}` must return `None`, found `{}`",
                            sig.name,
                            ret_ty.display()
                        ),
                    )
                    .with_hint("in-place operator methods mutate the target and return None"),
                );
                return None;
            }
            (receiver_expr, Self::operator_type_args(&sig, &subst))
        };
        Some(hir::Stmt::OperatorCompoundPlace {
            target: target_hir.clone(),
            op,
            value: value_expr,
            method: id,
            type_args,
            shape: hir::CompoundPlaceShape::ReverseInPlace,
            span: op_span,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_reverse_binary_place_call(
        &mut self,
        op: BinOp,
        compound_sym: &str,
        owner: &str,
        method: &str,
        id: FunctionId,
        target_hir: &hir::Expr,
        value_ast: &Expr,
        value_hir: &hir::Expr,
        op_span: Span,
    ) -> Option<hir::Stmt> {
        self.validate_binary_operator(op, method, owner, id, op_span)?;
        let sig = self.sigs[id as usize].clone();
        let (value_expr, type_args, ret_ty) = if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            let receiver_expr = if receiver_param.mode == ParamMode::Value {
                if value_hir.ty != receiver_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            value_hir.span,
                            format!(
                                "receiver of method `{}` must be `{}`, found `{}`",
                                sig.name,
                                receiver_param.ty.display(),
                                value_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                value_hir.clone()
            } else {
                self.resolve_direct_arg(value_ast, receiver_param, &sig.name)?
            };
            let operand_param = &sig.params[1];
            if target_hir.ty != operand_param.ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        target_hir.span,
                        format!(
                            "argument of `{}` must be `{}`, found `{}`",
                            sig.name,
                            operand_param.ty.display(),
                            target_hir.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            (receiver_expr, Vec::new(), sig.ret_ty.clone())
        } else {
            let mut subst = Self::generic_subst(&sig, Some(&target_hir.ty));
            let receiver_expr = self.resolve_generic_operator_receiver(
                &sig,
                &sig.params[0],
                value_ast,
                value_hir.clone(),
                &mut subst,
            )?;
            self.unify_place_arg(&sig, &sig.params[1], target_hir, &mut subst)?;
            let ret_ty =
                self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
            (
                receiver_expr,
                Self::operator_type_args(&sig, &subst),
                ret_ty,
            )
        };
        if ret_ty != target_hir.ty {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "compound assignment result `{}` does not match target type `{}`",
                        ret_ty.display(),
                        target_hir.ty.display()
                    ),
                )
                .with_hint("compound assignment must keep the target type"),
            );
            return None;
        }
        let _ = (compound_sym, owner, method);
        Some(hir::Stmt::OperatorCompoundPlace {
            target: target_hir.clone(),
            op,
            value: value_expr,
            method: id,
            type_args,
            shape: hir::CompoundPlaceShape::ReverseBinary,
            span: op_span,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_reverse_in_place_operator(
        &mut self,
        compound_sym: &str,
        owner: &str,
        id: FunctionId,
        target_ast: &Expr,
        target_hir: &hir::Expr,
        value_ast: &Expr,
        value_hir: hir::Expr,
        op_span: Span,
    ) -> Option<hir::Stmt> {
        let sig = self.sigs[id as usize].clone();
        let method_name = sig
            .name
            .strip_prefix(&format!("{owner}."))
            .unwrap_or(&sig.name)
            .to_string();
        if sig.params.len() != 2 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must take 2 parameters (self and one target), found {}",
                        sig.name,
                        sig.params.len()
                    ),
                )
                .with_hint(format!(
                    "define `def {owner}.{method_name}(self: ..., target: mut ref {}):`",
                    target_hir.ty.display()
                )),
            );
            return None;
        }
        if sig.params[1].mode != ParamMode::MutRef {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must take its target as `mut ref`",
                        sig.name
                    ),
                )
                .with_hint(
                    "reverse in-place operator methods mutate the left target through a `mut ref` parameter",
                ),
            );
            return None;
        }
        if sig.ret_ty != Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{compound_sym}` method `{}` must return `None`, found `{}`",
                        sig.name,
                        sig.ret_ty.display()
                    ),
                )
                .with_hint("in-place operator methods mutate the target and return None"),
            );
            return None;
        }
        let (receiver_arg, operand_arg, type_args) = if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            let receiver_arg = if receiver_param.mode == ParamMode::Value {
                if value_hir.ty != receiver_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            value_hir.span,
                            format!(
                                "receiver of method `{}` must be `{}`, found `{}`",
                                sig.name,
                                receiver_param.ty.display(),
                                value_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                value_hir
            } else {
                self.resolve_direct_arg(value_ast, receiver_param, &sig.name)?
            };
            let operand_arg = self.resolve_direct_arg(target_ast, &sig.params[1], &sig.name)?;
            (receiver_arg, operand_arg, Vec::new())
        } else {
            let mut subst = HashMap::new();
            let receiver_param = sig.params[0].clone();
            let receiver_arg = self.resolve_generic_operator_receiver(
                &sig,
                &receiver_param,
                value_ast,
                value_hir,
                &mut subst,
            )?;
            let operand_arg =
                self.resolve_generic_arg(target_ast, &sig.params[1], &mut subst, &sig.name)?;
            let ret_ty =
                self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
            if ret_ty != Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        op_span,
                        format!(
                            "operator `{compound_sym}` method `{}` must return `None`, found `{}`",
                            sig.name,
                            ret_ty.display()
                        ),
                    )
                    .with_hint("in-place operator methods mutate the target and return None"),
                );
                return None;
            }
            let type_args = Self::operator_type_args(&sig, &subst);
            (receiver_arg, operand_arg, type_args)
        };
        Some(hir::Stmt::Expr(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::Function(id),
                type_args,
                args: vec![receiver_arg, operand_arg],
            },
            ty: Ty::None,
            span: op_span,
        }))
    }

    fn validate_binary_operator(
        &mut self,
        op: BinOp,
        method: &str,
        owner: &str,
        id: FunctionId,
        op_span: Span,
    ) -> Option<()> {
        let (sig_name, params_len, ret_ty) = {
            let sig = &self.sigs[id as usize];
            (sig.name.clone(), sig.params.len(), sig.ret_ty.clone())
        };
        let sym = op.symbol();
        if params_len != 2 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{sym}` method `{sig_name}` must take 2 parameters (self and one operand), found {params_len}"
                    ),
                )
                .with_hint(format!(
                    "define `def {owner}.{method}(self: ..., other: ...):`"
                )),
            );
            return None;
        }
        let is_comparison = matches!(
            op,
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
        );
        let is_boolean = matches!(op, BinOp::And | BinOp::Or);
        let requires_bool = is_comparison || is_boolean;
        if requires_bool && ret_ty != Ty::Bool {
            let hint = if is_boolean {
                "boolean operator methods must return Bool"
            } else {
                "comparison operator methods must return Bool"
            };
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{sym}` method `{sig_name}` must return `Bool`, found `{}`",
                        ret_ty.display()
                    ),
                )
                .with_hint(hint),
            );
            return None;
        }
        if !requires_bool && ret_ty == Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!("operator `{sym}` method `{sig_name}` must return a value"),
                )
                .with_hint("add a return type other than None"),
            );
            return None;
        }
        Some(())
    }

    fn operator_type_args(sig: &FuncSig, subst: &HashMap<String, Ty>) -> Vec<Ty> {
        sig.type_params
            .iter()
            .map(|param| subst[param].clone())
            .collect()
    }

    fn resolve_generic_operator_receiver(
        &mut self,
        sig: &FuncSig,
        receiver_param: &ParamSig,
        receiver_ast: &Expr,
        receiver_hir: hir::Expr,
        subst: &mut HashMap<String, Ty>,
    ) -> Option<hir::Expr> {
        let mut trial = subst.clone();
        if unify_pattern(&receiver_param.ty, &receiver_hir.ty, &mut trial).is_err() {
            let expected_ty = receiver_param.ty.substitute(subst);
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    receiver_hir.span,
                    format!(
                        "receiver of method `{}` must be `{}`, found `{}`",
                        sig.name,
                        expected_ty.display(),
                        receiver_hir.ty.display()
                    ),
                )
                .with_hint("no implicit conversions"),
            );
            return None;
        }
        *subst = trial;
        let receiver_ty = receiver_param.ty.substitute(subst);
        if receiver_param.mode == ParamMode::Value {
            if receiver_hir.ty != receiver_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        receiver_hir.span,
                        format!(
                            "receiver of method `{}` must be `{}`, found `{}`",
                            sig.name,
                            receiver_ty.display(),
                            receiver_hir.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            return Some(receiver_hir);
        }
        let substituted = ParamSig {
            name: receiver_param.name.clone(),
            ty: receiver_ty,
            mode: receiver_param.mode,
            span: receiver_param.span,
        };
        self.resolve_direct_arg(receiver_ast, &substituted, &sig.name)
    }

    fn resolve_binary_operator(
        &mut self,
        op: BinOp,
        method: &str,
        owner: &str,
        id: FunctionId,
        lhs_ast: &Expr,
        lhs_hir: hir::Expr,
        rhs_ast: &Expr,
        op_span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        self.validate_binary_operator(op, method, owner, id, op_span)?;
        let sig = self.sigs[id as usize].clone();
        if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            let receiver_arg = if receiver_param.mode == ParamMode::Value {
                if lhs_hir.ty != receiver_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            lhs_hir.span,
                            format!(
                                "receiver of method `{}` must be `{}`, found `{}`",
                                sig.name,
                                receiver_param.ty.display(),
                                lhs_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                lhs_hir
            } else {
                self.resolve_direct_arg(lhs_ast, receiver_param, &sig.name)?
            };
            let operand_param = &sig.params[1];
            let operand_arg = self.resolve_direct_arg(rhs_ast, operand_param, &sig.name)?;
            let ret_ty = sig.ret_ty.clone();
            let operand_short_circuits = operand_param.ty == Ty::Bool
                && matches!(
                    operand_param.mode,
                    ParamMode::Value | ParamMode::Ref | ParamMode::MutRef
                );
            let kind = if matches!(op, BinOp::And | BinOp::Or) && operand_short_circuits {
                hir::ExprKind::ShortCircuitForwardCall {
                    callee: id,
                    type_args: Vec::new(),
                    receiver: Box::new(receiver_arg),
                    operand: Box::new(operand_arg),
                    op,
                }
            } else {
                hir::ExprKind::Call {
                    callee: Callee::Function(id),
                    type_args: Vec::new(),
                    args: vec![receiver_arg, operand_arg],
                }
            };
            return Some(hir::Expr {
                kind,
                ty: ret_ty,
                span: op_span,
            });
        }
        let mut subst = Self::generic_subst(&sig, expected);
        let receiver_param = sig.params[0].clone();
        let receiver_arg = self.resolve_generic_operator_receiver(
            &sig,
            &receiver_param,
            lhs_ast,
            lhs_hir,
            &mut subst,
        )?;
        let operand_arg =
            self.resolve_generic_arg(rhs_ast, &sig.params[1], &mut subst, &sig.name)?;
        let ret_ty =
            self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
        let type_args = Self::operator_type_args(&sig, &subst);
        let operand_ty = sig.params[1].ty.substitute(&subst);
        let operand_short_circuits = operand_ty == Ty::Bool
            && matches!(
                sig.params[1].mode,
                ParamMode::Value | ParamMode::Ref | ParamMode::MutRef
            );
        let kind = if matches!(op, BinOp::And | BinOp::Or) && operand_short_circuits {
            hir::ExprKind::ShortCircuitForwardCall {
                callee: id,
                type_args,
                receiver: Box::new(receiver_arg),
                operand: Box::new(operand_arg),
                op,
            }
        } else {
            hir::ExprKind::Call {
                callee: Callee::Function(id),
                type_args,
                args: vec![receiver_arg, operand_arg],
            }
        };
        Some(hir::Expr {
            kind,
            ty: ret_ty,
            span: op_span,
        })
    }

    fn resolve_reverse_binary_operator(
        &mut self,
        op: BinOp,
        method: &str,
        owner: &str,
        id: FunctionId,
        lhs_ast: &Expr,
        lhs_hir: hir::Expr,
        rhs_ast: &Expr,
        rhs_hir: hir::Expr,
        op_span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        self.validate_binary_operator(op, method, owner, id, op_span)?;
        let sig = self.sigs[id as usize].clone();
        if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            let receiver_arg = if receiver_param.mode == ParamMode::Value {
                if rhs_hir.ty != receiver_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            rhs_hir.span,
                            format!(
                                "receiver of method `{}` must be `{}`, found `{}`",
                                sig.name,
                                receiver_param.ty.display(),
                                rhs_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                rhs_hir
            } else {
                self.resolve_direct_arg(rhs_ast, receiver_param, &sig.name)?
            };
            let operand_param = &sig.params[1];
            let operand_is_value = operand_param.mode == ParamMode::Value;
            let operand_arg = if operand_is_value {
                if lhs_hir.ty != operand_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            lhs_hir.span,
                            format!(
                                "argument of `{}` must be `{}`, found `{}`",
                                sig.name,
                                operand_param.ty.display(),
                                lhs_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                lhs_hir
            } else {
                self.resolve_direct_arg(lhs_ast, operand_param, &sig.name)?
            };
            let ret_ty = sig.ret_ty.clone();
            let operand_short_circuits = operand_param.ty == Ty::Bool
                && matches!(
                    operand_param.mode,
                    ParamMode::Value | ParamMode::Ref | ParamMode::MutRef
                );
            let kind = if matches!(op, BinOp::And | BinOp::Or) && operand_short_circuits {
                hir::ExprKind::ShortCircuitReverseCall {
                    callee: id,
                    type_args: Vec::new(),
                    receiver: Box::new(receiver_arg),
                    operand: Box::new(operand_arg),
                    op,
                }
            } else {
                hir::ExprKind::ReverseCall {
                    callee: id,
                    type_args: Vec::new(),
                    receiver: Box::new(receiver_arg),
                    operand: Box::new(operand_arg),
                }
            };
            return Some(hir::Expr {
                kind,
                ty: ret_ty,
                span: op_span,
            });
        }
        let mut subst = Self::generic_subst(&sig, expected);
        let receiver_param = sig.params[0].clone();
        let receiver_arg = self.resolve_generic_operator_receiver(
            &sig,
            &receiver_param,
            rhs_ast,
            rhs_hir,
            &mut subst,
        )?;
        let operand_param = sig.params[1].clone();
        let mut trial = subst.clone();
        if unify_pattern(&operand_param.ty, &lhs_hir.ty, &mut trial).is_err() {
            let expected_ty = operand_param.ty.substitute(&subst);
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    lhs_hir.span,
                    format!(
                        "argument of `{}` must be `{}`, found `{}`",
                        sig.name,
                        expected_ty.display(),
                        lhs_hir.ty.display()
                    ),
                )
                .with_hint("no implicit conversions"),
            );
            return None;
        }
        subst = trial;
        let operand_ty = operand_param.ty.substitute(&subst);
        let operand_arg = if operand_param.mode == ParamMode::Value {
            if lhs_hir.ty != operand_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        lhs_hir.span,
                        format!(
                            "argument of `{}` must be `{}`, found `{}`",
                            sig.name,
                            operand_ty.display(),
                            lhs_hir.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            lhs_hir
        } else {
            let substituted = ParamSig {
                name: operand_param.name.clone(),
                ty: operand_ty.clone(),
                mode: operand_param.mode,
                span: operand_param.span,
            };
            self.resolve_direct_arg(lhs_ast, &substituted, &sig.name)?
        };
        let ret_ty =
            self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
        let type_args = Self::operator_type_args(&sig, &subst);
        let operand_short_circuits = operand_ty == Ty::Bool
            && matches!(
                operand_param.mode,
                ParamMode::Value | ParamMode::Ref | ParamMode::MutRef
            );
        let kind = if matches!(op, BinOp::And | BinOp::Or) && operand_short_circuits {
            hir::ExprKind::ShortCircuitReverseCall {
                callee: id,
                type_args,
                receiver: Box::new(receiver_arg),
                operand: Box::new(operand_arg),
                op,
            }
        } else {
            hir::ExprKind::ReverseCall {
                callee: id,
                type_args,
                receiver: Box::new(receiver_arg),
                operand: Box::new(operand_arg),
            }
        };
        Some(hir::Expr {
            kind,
            ty: ret_ty,
            span: op_span,
        })
    }

    fn resolve_unary_operator(
        &mut self,
        op: UnaryOp,
        method: &str,
        owner: &str,
        id: FunctionId,
        operand_ast: &Expr,
        operand_hir: hir::Expr,
        op_span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        let sig = self.sigs[id as usize].clone();
        let sym = match op {
            UnaryOp::Neg => "-",
            UnaryOp::Not => "not",
        };
        if sig.params.len() != 1 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!(
                        "operator `{sym}` method `{}` must take 1 parameter (self), found {}",
                        sig.name,
                        sig.params.len()
                    ),
                )
                .with_hint(format!("define `def {owner}.{method}(self: ...):`")),
            );
            return None;
        }
        if sig.ret_ty == Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    op_span,
                    format!("operator `{sym}` method `{}` must return a value", sig.name),
                )
                .with_hint("add a return type other than None"),
            );
            return None;
        }
        if sig.type_params.is_empty() {
            let receiver_param = &sig.params[0];
            let receiver_arg = if receiver_param.mode == ParamMode::Value {
                if operand_hir.ty != receiver_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            operand_hir.span,
                            format!(
                                "receiver of method `{}` must be `{}`, found `{}`",
                                sig.name,
                                receiver_param.ty.display(),
                                operand_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                operand_hir
            } else {
                self.resolve_direct_arg(operand_ast, receiver_param, &sig.name)?
            };
            let ret_ty = sig.ret_ty.clone();
            return Some(hir::Expr {
                kind: hir::ExprKind::Call {
                    callee: Callee::Function(id),
                    type_args: Vec::new(),
                    args: vec![receiver_arg],
                },
                ty: ret_ty,
                span: op_span,
            });
        }
        let mut subst = Self::generic_subst(&sig, expected);
        let receiver_param = sig.params[0].clone();
        let receiver_arg = self.resolve_generic_operator_receiver(
            &sig,
            &receiver_param,
            operand_ast,
            operand_hir,
            &mut subst,
        )?;
        let ret_ty =
            self.finish_generic_call(&sig, &subst, op_span, &sig.name, "operator method")?;
        let type_args = Self::operator_type_args(&sig, &subst);
        Some(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::Function(id),
                type_args,
                args: vec![receiver_arg],
            },
            ty: ret_ty,
            span: op_span,
        })
    }

    fn resolve_vector_select_arg(&mut self, expr: &Expr, lanes: u32) -> Option<hir::Expr> {
        match expr {
            Expr::ListLit { items, span } => {
                if items.is_empty() {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!("vector literal requires {lanes} element(s), found 0"),
                        )
                        .with_hint("provide exactly one element per lane"),
                    );
                    return None;
                }
                let first = self.resolve_expr(&items[0], None)?;
                let elem = first.ty.clone();
                if !matches!(elem, Ty::Int | Ty::Bool) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            first.span,
                            format!(
                                "vector element type must be Int or Bool, found `{}`",
                                elem.display()
                            ),
                        )
                        .with_hint("write `Vector[Int, 4]` or `Vector[Bool, 4]`"),
                    );
                    return None;
                }
                let mut ok = items.len() == lanes as usize;
                if !ok {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "vector literal for `Vector[{}, {}]` requires {lanes} element(s), found {}",
                                elem.display(),
                                lanes,
                                items.len()
                            ),
                        )
                        .with_hint("provide exactly one element per lane"),
                    );
                }
                let mut lowered = vec![first];
                for item in &items[1..] {
                    let item_hir = self.resolve_expr(item, Some(&elem))?;
                    if item_hir.ty != elem {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                item_hir.span,
                                format!(
                                    "vector element has type `{}`, expected `{}`",
                                    item_hir.ty.display(),
                                    elem.display()
                                ),
                            )
                            .with_hint("all vector lanes must have the same element type"),
                        );
                        ok = false;
                        continue;
                    }
                    lowered.push(item_hir);
                }
                if !ok {
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::ListLit(lowered),
                    ty: Ty::Vector(Box::new(elem), lanes),
                    span: *span,
                })
            }
            Expr::MethodCall {
                receiver,
                method,
                type_args,
                args,
                span,
                ..
            } if method == "splat"
                && type_args.is_empty()
                && args.len() == 1
                && matches!(receiver.as_ref(), Expr::Ident(name, _) if name == "Vector" && self.lookup(name).is_none()) =>
            {
                let arg = self.resolve_expr(&args[0], None)?;
                let elem = arg.ty.clone();
                if !matches!(elem, Ty::Int | Ty::Bool) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg.span,
                            format!(
                                "vector element type must be Int or Bool, found `{}`",
                                elem.display()
                            ),
                        )
                        .with_hint("write `Vector[Int, 4]` or `Vector[Bool, 4]`"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::VectorSplat,
                        type_args: Vec::new(),
                        args: vec![arg],
                    },
                    ty: Ty::Vector(Box::new(elem), lanes),
                    span: *span,
                })
            }
            _ => {
                let hir = self.resolve_expr(expr, None)?;
                let Ty::Vector(_, arg_lanes) = hir.ty else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            hir.span,
                            format!(
                                "`select` arguments must be vectors, found `{}`",
                                hir.ty.display()
                            ),
                        )
                        .with_hint("pass two vectors with the same element type and lane count"),
                    );
                    return None;
                };
                if arg_lanes != lanes {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            hir.span,
                            format!("`select` argument has {arg_lanes} lane(s), expected {lanes}"),
                        )
                        .with_hint("match the mask lane count"),
                    );
                    return None;
                }
                Some(hir)
            }
        }
    }

    fn finish_assign_place_target(
        &mut self,
        target: &Expr,
        target_hir: hir::Expr,
        value: &Expr,
        span: Span,
    ) -> Option<hir::Stmt> {
        let Some(root_id) = target_hir.place_root_local() else {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    target.span(),
                    "assignment target must be a variable, field, or list element",
                )
                .with_hint("place assignment cannot target call results or literals"),
            );
            return None;
        };
        if matches!(
            target_hir.kind,
            hir::ExprKind::Local(_) | hir::ExprKind::EnumLit { .. }
        ) {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    target.span(),
                    "assignment target must be a variable, field, or list element",
                )
                .with_hint("place assignment cannot target call results or literals"),
            );
            return None;
        }
        let root = target_hir.place_root().expect("place root checked above");
        let root_span = root.span;
        let root_local = self.locals[root_id as usize].clone();
        if matches!(root_local.kind, LocalKind::ParamRef { mutable: false }) {
            self.diags.push(
                Diagnostic::new(
                    Code::Ownership,
                    root_span,
                    format!(
                        "cannot assign to `{}`: it is an immutable reference",
                        root_local.name
                    ),
                )
                .with_hint("declare the parameter as `mut ref T`"),
            );
            return None;
        }
        let target_ty = target_hir.ty.clone();
        let value_hir = self.resolve_expr(value, Some(&target_ty))?;
        if value_hir.ty == Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    value_hir.span,
                    "cannot assign a value of type None",
                )
                .with_hint("call statements returning None cannot be used as values"),
            );
            return None;
        }
        if value_hir.ty != target_ty {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    value_hir.span,
                    format!(
                        "cannot assign `{}` to target of type `{}`",
                        value_hir.ty.display(),
                        target_ty.display()
                    ),
                )
                .with_hint("variables have a fixed type once declared"),
            );
            return None;
        }
        Some(hir::Stmt::AssignPlace {
            target: target_hir,
            value: value_hir,
            span,
        })
    }

    /// Resolve an assignment/swap/parallel target. Vector lane targets use
    /// the place `ExprKind::Index` shape (D117) while reads stay `VectorLane`.
    fn resolve_place_target(&mut self, target: &Expr) -> Option<hir::Expr> {
        if let Expr::Index { base, index, span } = target {
            let base_hir = self.resolve_expr(base, None)?;
            return self.resolve_index_place_target(base, base_hir, index, *span);
        }
        self.resolve_expr(target, None)
    }

    fn resolve_index_place_target(
        &mut self,
        base: &Expr,
        base_hir: hir::Expr,
        index: &Expr,
        span: Span,
    ) -> Option<hir::Expr> {
        self.reject_non_place_hir_index(base, &base_hir)?;
        if let Ty::Vector(elem, _) = base_hir.ty.clone() {
            let index_hir = self.resolve_lane_index(index)?;
            return Some(hir::Expr {
                kind: hir::ExprKind::Index {
                    base: Box::new(base_hir),
                    index: Box::new(index_hir),
                },
                ty: *elem,
                span,
            });
        }
        self.resolve_list_index(base, base_hir, index, span)
    }

    fn reject_non_place_index(&mut self, base: &Expr) -> Option<()> {
        if base.is_place() {
            return Some(());
        }
        self.emit_non_place_index(base);
        None
    }

    fn reject_non_place_hir_index(&mut self, base: &Expr, base_hir: &hir::Expr) -> Option<()> {
        if base.is_place() && base_hir.place_root().is_some() {
            return Some(());
        }
        self.emit_non_place_index(base);
        None
    }

    fn emit_non_place_index(&mut self, base: &Expr) {
        self.diags.push(
            Diagnostic::new(
                Code::Type,
                base.span(),
                "indexing requires a list variable, field, or list element",
            )
            .with_hint("bind the value to a variable first"),
        );
    }

    fn validate_custom_index_get_protocol(
        &mut self,
        owner: &str,
        id: FunctionId,
        span: Span,
    ) -> Option<()> {
        let (sig_name, params_len, ret_none) = {
            let sig = &self.sigs[id as usize];
            (sig.name.clone(), sig.params.len(), sig.ret_ty == Ty::None)
        };
        if params_len != 2 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "indexing method `{sig_name}` must take 2 parameters (self and one index), found {params_len}"
                    ),
                )
                .with_hint(format!(
                    "define `def {owner}.op_index_get(self: ..., index: ...):`"
                )),
            );
            return None;
        }
        if ret_none {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!("indexing method `{sig_name}` must return a value"),
                )
                .with_hint("return the indexed element from `op_index_get`"),
            );
            return None;
        }
        Some(())
    }

    fn validate_custom_index_set_protocol(
        &mut self,
        owner: &str,
        id: FunctionId,
        span: Span,
    ) -> Option<()> {
        let (sig_name, params_len, receiver_mode, ret_ty) = {
            let sig = &self.sigs[id as usize];
            (
                sig.name.clone(),
                sig.params.len(),
                sig.params.first().map(|param| param.mode),
                sig.ret_ty.clone(),
            )
        };
        if params_len != 3 {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "indexing method `{sig_name}` must take 3 parameters (self, index, and value), found {params_len}"
                    ),
                )
                .with_hint(format!(
                    "define `def {owner}.op_index_set(self: mut ref {owner}, index: ..., value: ...):`"
                )),
            );
            return None;
        }
        if receiver_mode != Some(ParamMode::MutRef) {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!("indexing method `{sig_name}` must take `self` as `mut ref {owner}`"),
                )
                .with_hint("indexing assignment mutates the receiver in place"),
            );
            return None;
        }
        if ret_ty != Ty::None {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "indexing method `{sig_name}` must return `None`, found `{}`",
                        ret_ty.display()
                    ),
                )
                .with_hint("indexing assignment returns no value"),
            );
            return None;
        }
        Some(())
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_custom_index_get(
        &mut self,
        base_ast: &Expr,
        base_hir: hir::Expr,
        index_ast: &Expr,
        span: Span,
        expected: Option<&Ty>,
        owner: &str,
        id: FunctionId,
    ) -> Option<hir::Expr> {
        self.reject_non_place_hir_index(base_ast, &base_hir)?;
        self.validate_custom_index_get_protocol(owner, id, span)?;
        let args = [index_ast];
        self.resolve_method_call_with_receiver(
            base_ast,
            base_hir,
            "op_index_get",
            span,
            &[],
            &args,
            span,
            expected,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_custom_index_set(
        &mut self,
        base_ast: &Expr,
        base_hir: hir::Expr,
        index_ast: &Expr,
        value_ast: &Expr,
        span: Span,
        owner: &str,
        id: FunctionId,
    ) -> Option<hir::Stmt> {
        if !matches!(base_ast, Expr::Ident(..)) {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    base_ast.span(),
                    "custom indexing assignment target must be a variable",
                )
                .with_hint(format!(
                    "assign through a variable of type `{owner}`; field and list-element receivers are not supported"
                )),
            );
            return None;
        }
        self.validate_custom_index_set_protocol(owner, id, span)?;
        let args = [index_ast, value_ast];
        let call = self.resolve_method_call_with_receiver(
            base_ast,
            base_hir,
            "op_index_set",
            span,
            &[],
            &args,
            span,
            None,
        )?;
        Some(hir::Stmt::Expr(call))
    }

    fn resolve_list_index(
        &mut self,
        base: &Expr,
        base_hir: hir::Expr,
        index: &Expr,
        span: Span,
    ) -> Option<hir::Expr> {
        self.reject_non_place_index(base)?;
        let elem_ty = match &base_hir.ty {
            Ty::List(inner) => {
                self.reject_non_place_hir_index(base, &base_hir)?;
                (**inner).clone()
            }
            other => {
                if let Some(owner) = user_owner(other) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            base_hir.span,
                            format!("custom indexing on `{owner}` does not produce a place"),
                        )
                        .with_hint(
                            "custom indexing supports reads and simple variable `x[i] = value` assignment; compound/swap/parallel targets, `.clone()`, and projections are not supported",
                        ),
                    );
                    return None;
                }
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        base_hir.span,
                        format!(
                            "cannot index value of type `{}`; only List[T] and Vector[T, N] support indexing",
                            other.display()
                        ),
                    )
                    .with_hint("index a `List[T]` or `Vector[T, N]` value"),
                );
                return None;
            }
        };
        let index_hir = self.resolve_expr(index, Some(&Ty::Int))?;
        if index_hir.ty != Ty::Int {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    index_hir.span,
                    format!("list index must be Int, found `{}`", index_hir.ty.display()),
                )
                .with_hint("use an Int index"),
            );
            return None;
        }
        Some(hir::Expr {
            kind: hir::ExprKind::Index {
                base: Box::new(base_hir),
                index: Box::new(index_hir),
            },
            ty: elem_ty,
            span,
        })
    }

    fn resolve_lane_index(&mut self, index: &Expr) -> Option<hir::Expr> {
        let index = self.resolve_expr(index, Some(&Ty::Int))?;
        if index.ty != Ty::Int {
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    index.span,
                    format!("lane index must be Int, found `{}`", index.ty.display()),
                )
                .with_hint("use an Int lane index"),
            );
            return None;
        }
        Some(index)
    }

    fn resolve_vector_method(
        &mut self,
        receiver_hir: hir::Expr,
        method: &str,
        method_span: Span,
        type_args: &[TypeAnn],
        args: &[&Expr],
        span: Span,
    ) -> Option<hir::Expr> {
        if !type_args.is_empty() {
            self.reject_type_args(type_args, &format!("vector method `{method}`"), method_span);
            return None;
        }
        let vector_ty = receiver_hir.ty.clone();
        let Ty::Vector(elem, lanes) = vector_ty.clone() else {
            unreachable!("caller checks vector receiver");
        };
        match method {
            "lane" => {
                if args.len() != 1 {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!("method `lane` expects 1 argument, found {}", args.len()),
                        )
                        .with_hint("write `v.lane(i)`"),
                    );
                    return None;
                }
                let index = self.resolve_lane_index(&args[0])?;
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::VectorLane,
                        type_args: Vec::new(),
                        args: vec![receiver_hir, index],
                    },
                    ty: (*elem).clone(),
                    span,
                })
            }
            "with_lane" => {
                if args.len() != 2 {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!(
                                "method `with_lane` expects 2 arguments, found {}",
                                args.len()
                            ),
                        )
                        .with_hint("write `v.with_lane(i, x)`"),
                    );
                    return None;
                }
                let index = self.resolve_lane_index(&args[0])?;
                let value = self.resolve_expr(&args[1], Some(elem.as_ref()))?;
                if value.ty != *elem {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            value.span,
                            format!(
                                "lane value has type `{}`, expected `{}`",
                                value.ty.display(),
                                elem.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::VectorWithLane,
                        type_args: Vec::new(),
                        args: vec![receiver_hir, index, value],
                    },
                    ty: vector_ty,
                    span,
                })
            }
            "len" => {
                if !args.is_empty() {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!("method `len` takes no arguments, found {}", args.len()),
                        )
                        .with_hint("write `v.len()`"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::VectorLen,
                        type_args: Vec::new(),
                        args: vec![receiver_hir],
                    },
                    ty: Ty::Int,
                    span,
                })
            }
            "any" | "all" => {
                if !args.is_empty() {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!("method `{method}` takes no arguments, found {}", args.len()),
                        )
                        .with_hint(format!("write `v.{method}()`")),
                    );
                    return None;
                }
                if *elem != Ty::Bool {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            receiver_hir.span,
                            format!(
                                "method `{method}` requires `Vector[Bool, N]`, found `{}`",
                                vector_ty.display()
                            ),
                        )
                        .with_hint("call `any`/`all` on a Bool vector mask"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: if method == "any" {
                            Callee::VectorAny
                        } else {
                            Callee::VectorAll
                        },
                        type_args: Vec::new(),
                        args: vec![receiver_hir],
                    },
                    ty: Ty::Bool,
                    span,
                })
            }
            "reduce_add" | "reduce_min" | "reduce_max" => {
                if !args.is_empty() {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!("method `{method}` takes no arguments, found {}", args.len()),
                        )
                        .with_hint(format!("write `v.{method}()`")),
                    );
                    return None;
                }
                if *elem != Ty::Int {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            receiver_hir.span,
                            format!(
                                "method `{method}` requires `Vector[Int, N]`, found `{}`",
                                vector_ty.display()
                            ),
                        )
                        .with_hint(format!("call `{method}` on an Int vector")),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: match method {
                            "reduce_add" => Callee::VectorReduceAdd,
                            "reduce_min" => Callee::VectorReduceMin,
                            _ => Callee::VectorReduceMax,
                        },
                        type_args: Vec::new(),
                        args: vec![receiver_hir],
                    },
                    ty: Ty::Int,
                    span,
                })
            }
            "min" | "max" => {
                if args.len() != 1 {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!("method `{method}` expects 1 argument, found {}", args.len()),
                        )
                        .with_hint(format!("write `a.{method}(b)`")),
                    );
                    return None;
                }
                if *elem != Ty::Int {
                    let _ = self.resolve_expr(&args[0], None);
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            receiver_hir.span,
                            format!(
                                "method `{method}` requires `Vector[Int, N]`, found `{}`",
                                vector_ty.display()
                            ),
                        )
                        .with_hint("call `min`/`max` on Int vectors"),
                    );
                    return None;
                }
                let other = self.resolve_expr(&args[0], Some(&vector_ty))?;
                if other.ty != vector_ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            other.span,
                            format!(
                                "`{method}` argument has type `{}`, expected `{}`",
                                other.ty.display(),
                                vector_ty.display()
                            ),
                        )
                        .with_hint("both vectors must have the same type"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: if method == "min" {
                            Callee::VectorMin
                        } else {
                            Callee::VectorMax
                        },
                        type_args: Vec::new(),
                        args: vec![receiver_hir, other],
                    },
                    ty: vector_ty,
                    span,
                })
            }
            "reverse" => {
                if !args.is_empty() {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!("method `reverse` takes no arguments, found {}", args.len()),
                        )
                        .with_hint("write `v.reverse()`"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::VectorReverse,
                        type_args: Vec::new(),
                        args: vec![receiver_hir],
                    },
                    ty: vector_ty,
                    span,
                })
            }
            "select" => {
                if args.len() != 2 {
                    for arg in args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            span,
                            format!("method `select` expects 2 arguments, found {}", args.len()),
                        )
                        .with_hint("write `mask.select(a, b)`"),
                    );
                    return None;
                }
                if *elem != Ty::Bool {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            receiver_hir.span,
                            format!(
                                "method `select` requires a `Vector[Bool, N]` mask, found `{}`",
                                vector_ty.display()
                            ),
                        )
                        .with_hint("call `select` on a comparison mask"),
                    );
                    return None;
                }
                let a = self.resolve_vector_select_arg(&args[0], lanes)?;
                let a_ty = a.ty.clone();
                let b = self.resolve_expr(&args[1], Some(&a_ty))?;
                if b.ty != a_ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            b.span,
                            format!(
                                "`select` argument has type `{}`, expected `{}`",
                                b.ty.display(),
                                a_ty.display()
                            ),
                        )
                        .with_hint("both value vectors must have the same type"),
                    );
                    return None;
                }
                Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::VectorSelect,
                        type_args: Vec::new(),
                        args: vec![receiver_hir, a, b],
                    },
                    ty: a_ty,
                    span,
                })
            }
            _ => {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        method_span,
                        format!("type `{}` has no method `{method}`", vector_ty.display()),
                    )
                    .with_hint(
                        "vector methods are `lane`, `with_lane`, `select`, `any`, `all`, `reduce_add`, `reduce_min`, `reduce_max`, `min`, `max`, `reverse`, and `len`",
                    ),
                );
                None
            }
        }
    }

    fn resolve_method_call(
        &mut self,
        receiver: &Expr,
        method: &str,
        method_span: Span,
        type_args: &[TypeAnn],
        args: &[Expr],
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        // Qualified call or constructor through a module alias (D131).
        if let Expr::Field {
            base: inner_base,
            field: type_name,
            span: type_span,
            ..
        } = receiver
            && let Some((alias, target)) = self.alias_target(inner_base)
        {
            if self.module_exports[target].types.contains_key(type_name) {
                let type_receiver = Expr::Ident(type_name.clone(), *type_span);
                return self.resolve_method_call(
                    &type_receiver,
                    method,
                    method_span,
                    type_args,
                    args,
                    span,
                    expected,
                );
            }
            self.emit_alias_member_diag(&alias, type_name, target, *type_span);
            return None;
        }
        if let Some((alias, target)) = self.alias_target(receiver) {
            if self.module_exports[target].functions.contains_key(method) {
                let call = ast::Call {
                    callee: method.to_string(),
                    callee_span: method_span,
                    type_args: type_args.to_vec(),
                    args: args.to_vec(),
                    span,
                };
                return self.resolve_call(&call, expected);
            }
            if let Some(kind) = self.module_exports[target].types.get(method).copied() {
                match kind {
                    TypeKind::Struct => {
                        let call = ast::Call {
                            callee: method.to_string(),
                            callee_span: method_span,
                            type_args: type_args.to_vec(),
                            args: args.to_vec(),
                            span,
                        };
                        return self.resolve_call(&call, expected);
                    }
                    TypeKind::Enum => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                method_span,
                                format!(
                                    "enum `{method}` must be constructed through a variant, e.g. `{alias}.{method}.Variant(...)`"
                                ),
                            )
                            .with_hint("construct a value with `alias.Enum.Variant(...)`"),
                        );
                        return None;
                    }
                }
            }
            if self.module_exports[target].constants.contains_key(method) {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        method_span,
                        format!("`{alias}.{method}` is a constant, not a function"),
                    )
                    .with_hint("write the constant name without parentheses"),
                );
                return None;
            }
            self.emit_alias_member_diag(&alias, method, target, method_span);
            return None;
        }
        // Trait-qualified static call: `Trait.method(receiver, args...)`.
        if let Expr::Ident(name, name_span) = receiver
            && self.lookup(name).is_none()
            && let Some(def) = self.trait_defs.get(name)
        {
            if !self.in_scope_traits.contains(name) {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        *name_span,
                        format!("trait `{name}` is not visible in this module"),
                    )
                    .with_hint("import the module that declares the trait"),
                );
                return None;
            }
            let Some(method_sig) = def.methods.iter().find(|m| m.name == method).cloned() else {
                let hint = format!(
                    "trait `{name}` declares: {}",
                    def.methods
                        .iter()
                        .map(|m| m.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        method_span,
                        format!("trait `{name}` has no method `{method}`"),
                    )
                    .with_hint(hint),
                );
                return None;
            };
            if args.is_empty() {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        span,
                        format!(
                            "trait method `{name}.{method}` expects an explicit receiver argument"
                        ),
                    )
                    .with_hint(format!(
                        "write `{name}.{method}(value, ...)` passing the receiver first"
                    )),
                );
                return None;
            }
            let receiver_ast = &args[0];
            let receiver_hir = self.resolve_expr(receiver_ast, None)?;
            let rest: Vec<&Expr> = args[1..].iter().collect();
            return self.resolve_trait_method_call(
                receiver_ast,
                receiver_hir,
                name,
                &method_sig,
                method,
                method_span,
                type_args,
                &rest,
                span,
                expected,
            );
        }
        // Qualified enum variant construction: `Enum.Variant(args)`.
        if let Expr::Ident(name, _) = receiver
            && self.lookup(name).is_none()
            && self.enum_names.contains(name)
            && let Some(def) = self.defs.enum_def(name)
        {
            let Some(index) = def.variants.iter().position(|v| v.name == method) else {
                if self
                    .associated
                    .contains_key(&(name.clone(), method.to_string()))
                {
                    return self
                        .resolve_associated_call(name, method, type_args, args, span, expected);
                }
                if self
                    .methods
                    .contains_key(&(name.clone(), method.to_string()))
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Name,
                            span,
                            format!(
                                "method `{name}.{method}` requires a receiver; call it on a value"
                            ),
                        )
                        .with_hint(format!("write `value.{method}(...)`")),
                    );
                    return None;
                }
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        method_span,
                        format!("enum `{name}` has no variant or associated function `{method}`"),
                    )
                    .with_hint(format!(
                        "check the variant name or define `def {name}.{method}(...):`"
                    )),
                );
                return None;
            };
            return self.resolve_enum_variant(
                name,
                index,
                type_args,
                args,
                method_span,
                span,
                expected,
            );
        }

        if let Expr::Ident(name, _) = receiver
            && self.lookup(name).is_none()
            && self.struct_names.contains(name)
        {
            if self
                .associated
                .contains_key(&(name.clone(), method.to_string()))
            {
                return self.resolve_associated_call(name, method, type_args, args, span, expected);
            }
            if self
                .methods
                .contains_key(&(name.clone(), method.to_string()))
            {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        span,
                        format!("method `{name}.{method}` requires a receiver; call it on a value"),
                    )
                    .with_hint(format!("write `value.{method}(...)`")),
                );
                return None;
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    method_span,
                    format!("struct `{name}` has no associated function `{method}`"),
                )
                .with_hint(format!(
                    "define `def {name}.{method}(...):` or check the spelling"
                )),
            );
            return None;
        }

        if let Expr::Ident(name, _) = receiver
            && self.lookup(name).is_none()
            && name == "Vector"
        {
            if method != "splat" {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        method_span,
                        format!("type `Vector` has no associated function `{method}`"),
                    )
                    .with_hint("write `Vector.splat(x)` to build a vector from a scalar"),
                );
                return None;
            }
            if !type_args.is_empty() {
                self.reject_type_args(type_args, "`Vector.splat`", method_span);
                return None;
            }
            if args.len() != 1 {
                for arg in args {
                    let _ = self.resolve_expr(arg, None);
                }
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        span,
                        format!("`Vector.splat` expects 1 argument, found {}", args.len()),
                    )
                    .with_hint("write `Vector.splat(x)`"),
                );
                return None;
            }
            let Some(Ty::Vector(elem, lanes)) = expected.cloned() else {
                let _ = self.resolve_expr(&args[0], None);
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        span,
                        "cannot infer the element type and lane count of `Vector.splat`",
                    )
                    .with_hint("annotate the binding, e.g. `v: Vector[Int, 4] = Vector.splat(0)`"),
                );
                return None;
            };
            let arg = self.resolve_expr(&args[0], Some(elem.as_ref()))?;
            if arg.ty != *elem {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        arg.span,
                        format!(
                            "`Vector.splat` argument has type `{}`, expected `{}`",
                            arg.ty.display(),
                            elem.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            return Some(hir::Expr {
                kind: hir::ExprKind::Call {
                    callee: Callee::VectorSplat,
                    type_args: Vec::new(),
                    args: vec![arg],
                },
                ty: Ty::Vector(elem, lanes),
                span,
            });
        }

        if method == "clone" {
            if !type_args.is_empty() {
                self.reject_type_args(type_args, "`.clone()`", method_span);
                return None;
            }
            if !args.is_empty() {
                self.diags.push(
                    Diagnostic::new(Code::Type, method_span, "`.clone()` takes no arguments")
                        .with_hint("write `value.clone()`"),
                );
                return None;
            }
            if !receiver.is_place() {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        receiver.span(),
                        "`.clone()` requires a variable, field, or list element",
                    )
                    .with_hint("clone a variable, field, or `xs[i].clone()`"),
                );
                return None;
            }
            let inner = self.resolve_place_target(receiver)?;
            if inner.ty == Ty::None {
                self.diags.push(
                    Diagnostic::new(Code::Type, inner.span, "cannot clone a None value")
                        .with_hint("clone an owned value"),
                );
                return None;
            }
            let ty = inner.ty.clone();
            return Some(hir::Expr {
                kind: hir::ExprKind::Clone {
                    expr: Box::new(inner),
                },
                ty,
                span: method_span,
            });
        }

        let receiver_hir = self.resolve_expr(receiver, None)?;
        let arg_refs: Vec<&Expr> = args.iter().collect();
        self.resolve_method_call_with_receiver(
            receiver,
            receiver_hir,
            method,
            method_span,
            type_args,
            &arg_refs,
            span,
            expected,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    fn resolve_bound_method_call(
        &mut self,
        receiver: &Expr,
        receiver_hir: hir::Expr,
        param_name: &str,
        method: &str,
        method_span: Span,
        type_args: &[TypeAnn],
        args: &[&Expr],
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        let bounds = self
            .type_param_bounds
            .get(param_name)
            .cloned()
            .unwrap_or_default();
        let mut matches: Vec<(String, hir::TraitMethodSig)> = Vec::new();
        for trait_name in &bounds {
            if let Some(def) = self.trait_defs.get(trait_name) {
                for sig in &def.methods {
                    if sig.name == method {
                        matches.push((trait_name.clone(), sig.clone()));
                    }
                }
            }
        }
        if matches.is_empty() {
            let hint = if bounds.is_empty() {
                format!("add a trait bound `[{param_name}: Trait]` whose trait declares `{method}`")
            } else {
                format!(
                    "none of the bounds `{}` declare `{method}`",
                    bounds.join(", ")
                )
            };
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    method_span,
                    format!(
                        "type parameter `{param_name}` has no method `{method}` through its trait bounds"
                    ),
                )
                .with_hint(hint),
            );
            return None;
        }
        if matches.len() > 1 {
            let names: Vec<String> = matches
                .iter()
                .map(|(trait_name, _)| format!("`{trait_name}`"))
                .collect();
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    method_span,
                    format!(
                        "ambiguous method `{method}` for type parameter `{param_name}`: provided by traits {}",
                        names.join(" and ")
                    ),
                )
                .with_hint("remove one bound or qualify the call as `Trait.method(value)`"),
            );
            return None;
        }
        let (trait_name, sig) = matches.remove(0);
        self.resolve_trait_method_call(
            receiver,
            receiver_hir,
            &trait_name,
            &sig,
            method,
            method_span,
            type_args,
            args,
            span,
            expected,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_trait_method_call(
        &mut self,
        receiver: &Expr,
        receiver_hir: hir::Expr,
        trait_name: &str,
        sig: &hir::TraitMethodSig,
        method: &str,
        method_span: Span,
        type_args: &[TypeAnn],
        args: &[&Expr],
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        let trait_sig = FuncSig {
            name: format!("{trait_name}.{method}"),
            params: sig
                .params
                .iter()
                .map(|(name, kind, ty)| {
                    let mode = match kind {
                        LocalKind::ParamValue => ParamMode::Value,
                        LocalKind::ParamRef { mutable: false } => ParamMode::Ref,
                        LocalKind::ParamRef { mutable: true } => ParamMode::MutRef,
                        LocalKind::Local => ParamMode::Value,
                    };
                    ParamSig {
                        name: name.clone(),
                        ty: ty.clone(),
                        mode,
                        span: method_span,
                    }
                })
                .collect(),
            ret_ty: sig.ret_ty.clone(),
            type_params: sig.type_params.clone(),
            name_span: method_span,
            ret_span: None,
        };
        let expected_args = trait_sig.params.len().saturating_sub(1);
        if args.len() != expected_args {
            for arg in args {
                let _ = self.resolve_expr(arg, None);
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "method `{method}` expects {expected_args} arguments, found {}",
                        args.len()
                    ),
                )
                .with_hint("the receiver is implicit; arguments are never optional"),
            );
            return None;
        }
        let callee_text = format!("trait method `{trait_name}.{method}`");
        let mut subst = if type_args.is_empty() {
            Self::generic_subst(&trait_sig, expected)
        } else {
            self.resolve_explicit_type_args(
                type_args,
                &sig.type_params,
                &callee_text,
                "trait method",
                span,
            )?
        };
        let receiver_param = &trait_sig.params[0];
        if unify_pattern(&receiver_param.ty, &receiver_hir.ty, &mut subst).is_err() {
            let expected_ty = receiver_param.ty.substitute(&subst);
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    receiver_hir.span,
                    format!(
                        "receiver of trait method `{trait_name}.{method}` must be `{}`, found `{}`",
                        expected_ty.display(),
                        receiver_hir.ty.display()
                    ),
                )
                .with_hint("no implicit conversions"),
            );
            return None;
        }
        let receiver_ty = receiver_param.ty.substitute(&subst);
        let receiver_arg = if receiver_param.mode == ParamMode::Value {
            if receiver_hir.ty != receiver_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        receiver_hir.span,
                        format!(
                            "receiver of trait method `{trait_name}.{method}` must be `{}`, found `{}`",
                            receiver_ty.display(),
                            receiver_hir.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            receiver_hir
        } else {
            let param_sig = ParamSig {
                name: receiver_param.name.clone(),
                ty: receiver_ty,
                mode: receiver_param.mode,
                span: method_span,
            };
            self.resolve_direct_arg(receiver, &param_sig, &callee_text)?
        };
        let mut all_args = Vec::with_capacity(args.len() + 1);
        all_args.push(receiver_arg);
        for (arg_ast, param) in args.iter().zip(trait_sig.params[1..].iter()) {
            all_args.push(self.resolve_generic_arg(*arg_ast, param, &mut subst, &callee_text)?);
        }
        let ret_ty =
            self.finish_generic_call(&trait_sig, &subst, span, &callee_text, "trait method")?;
        let explicit: Vec<Ty> = sig
            .type_params
            .iter()
            .map(|param| subst[param].clone())
            .collect();
        Some(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::TraitMethod {
                    trait_name: trait_name.to_string(),
                    method: method.to_string(),
                },
                type_args: explicit,
                args: all_args,
            },
            ty: ret_ty,
            span,
        })
    }

    fn resolve_method_call_with_receiver(
        &mut self,
        receiver: &Expr,
        receiver_hir: hir::Expr,
        method: &str,
        method_span: Span,
        type_args: &[TypeAnn],
        args: &[&Expr],
        span: Span,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        if let Ty::Param(param_name) = &receiver_hir.ty {
            let param_name = param_name.clone();
            return self.resolve_bound_method_call(
                receiver,
                receiver_hir,
                &param_name,
                method,
                method_span,
                type_args,
                args,
                span,
                expected,
            );
        }
        if matches!(receiver_hir.ty, Ty::Vector(_, _)) {
            return self.resolve_vector_method(
                receiver_hir,
                method,
                method_span,
                type_args,
                args,
                span,
            );
        }
        let (owner, owner_kind) = match &receiver_hir.ty {
            Ty::Struct(name) => (name.clone(), "struct"),
            Ty::Enum(name) => (name.clone(), "enum"),
            Ty::Generic(name, _) => (
                name.clone(),
                if self.struct_names.contains(name) {
                    "struct"
                } else {
                    "enum"
                },
            ),
            other => {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        method_span,
                        format!("type `{}` has no methods", other.display()),
                    )
                    .with_hint(
                        "methods are declared on structs or enums with `def Type.name(self: ...):`",
                    ),
                );
                return None;
            }
        };
        let Some(&id) = self.methods.get(&(owner.clone(), method.to_string())) else {
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    method_span,
                    format!("{owner_kind} `{owner}` has no method `{method}`"),
                )
                .with_hint(format!(
                    "define `def {owner}.{method}(self: ref {owner}, ...):` or check the spelling"
                )),
            );
            return None;
        };
        let sig = &self.sigs[id as usize];
        if sig.type_params.is_empty() && !type_args.is_empty() {
            self.reject_type_args(type_args, &format!("method `{}`", sig.name), span);
            return None;
        }
        let expected_args = sig.params.len().saturating_sub(1);
        if args.len() != expected_args {
            for arg in args {
                let _ = self.resolve_expr(arg, None);
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "method `{}` expects {} arguments, found {}",
                        sig.name,
                        expected_args,
                        args.len()
                    ),
                )
                .with_hint("the receiver is implicit; arguments are never optional"),
            );
            return None;
        }
        let receiver_param = &sig.params[0];
        if sig.type_params.is_empty() {
            let receiver_arg = if receiver_param.mode == ParamMode::Value {
                if receiver_hir.ty != receiver_param.ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            receiver_hir.span,
                            format!(
                                "receiver of method `{}` must be `{}`, found `{}`",
                                sig.name,
                                receiver_param.ty.display(),
                                receiver_hir.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                receiver_hir
            } else {
                self.resolve_direct_arg(receiver, receiver_param, &sig.name)?
            };
            let mut all_args = Vec::with_capacity(args.len() + 1);
            all_args.push(receiver_arg);
            for (arg_ast, param) in args.iter().zip(&sig.params[1..]) {
                all_args.push(self.resolve_direct_arg(*arg_ast, param, &sig.name)?);
            }
            return Some(hir::Expr {
                kind: hir::ExprKind::Call {
                    callee: Callee::Function(id),
                    type_args: Vec::new(),
                    args: all_args,
                },
                ty: sig.ret_ty.clone(),
                span,
            });
        }
        let mut subst = if type_args.is_empty() {
            Self::generic_subst(&sig, expected)
        } else {
            self.resolve_explicit_type_args(type_args, &sig.type_params, &sig.name, "method", span)?
        };
        let mut trial = subst.clone();
        if unify_pattern(&receiver_param.ty, &receiver_hir.ty, &mut trial).is_err() {
            let expected_ty = receiver_param.ty.substitute(&subst);
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    receiver_hir.span,
                    format!(
                        "receiver of method `{}` must be `{}`, found `{}`",
                        sig.name,
                        expected_ty.display(),
                        receiver_hir.ty.display()
                    ),
                )
                .with_hint("no implicit conversions"),
            );
            return None;
        }
        subst = trial;
        let receiver_ty = receiver_param.ty.substitute(&subst);
        let receiver_arg = if receiver_param.mode == ParamMode::Value {
            if receiver_hir.ty != receiver_ty {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        receiver_hir.span,
                        format!(
                            "receiver of method `{}` must be `{}`, found `{}`",
                            sig.name,
                            receiver_ty.display(),
                            receiver_hir.ty.display()
                        ),
                    )
                    .with_hint("no implicit conversions"),
                );
                return None;
            }
            receiver_hir
        } else {
            let substituted = ParamSig {
                name: receiver_param.name.clone(),
                ty: receiver_ty,
                mode: receiver_param.mode,
                span: receiver_param.span,
            };
            self.resolve_direct_arg(receiver, &substituted, &sig.name)?
        };
        let mut all_args = Vec::with_capacity(args.len() + 1);
        all_args.push(receiver_arg);
        for (arg_ast, param) in args.iter().zip(&sig.params[1..]) {
            all_args.push(self.resolve_generic_arg(*arg_ast, param, &mut subst, &sig.name)?);
        }
        let ret_ty = self.finish_generic_call(&sig, &subst, span, &sig.name, "method")?;
        let explicit: Vec<Ty> = sig
            .type_params
            .iter()
            .map(|param| subst[param].clone())
            .collect();
        Some(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::Function(id),
                type_args: explicit,
                args: all_args,
            },
            ty: ret_ty,
            span,
        })
    }

    fn resolve_call(&mut self, call: &ast::Call, expected: Option<&Ty>) -> Option<hir::Expr> {
        if !call.type_args.is_empty() {
            let generic_callee = self
                .by_name
                .get(&call.callee)
                .is_some_and(|id| !self.sigs[*id as usize].type_params.is_empty());
            if !generic_callee && !self.struct_names.contains(&call.callee) {
                let known = self.by_name.contains_key(&call.callee)
                    || self.extern_by_name.contains_key(&call.callee)
                    || self.struct_names.contains(&call.callee)
                    || matches!(
                        call.callee.as_str(),
                        "print" | "len" | "parallel_map" | "Some" | "Ok" | "Err" | "None" | "main"
                    );
                if known {
                    let description = if self.extern_by_name.contains_key(&call.callee) {
                        format!("extern function `{}`", call.callee)
                    } else if self.struct_names.contains(&call.callee) {
                        format!("struct `{}`", call.callee)
                    } else if self.by_name.contains_key(&call.callee) {
                        format!("function `{}`", call.callee)
                    } else {
                        format!("`{}`", call.callee)
                    };
                    self.reject_type_args(&call.type_args, &description, call.callee_span);
                    return None;
                }
            }
        }
        match call.callee.as_str() {
            "print" => {
                if call.args.len() != 1 {
                    for arg in &call.args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(Diagnostic::new(
                        Code::Type,
                        call.callee_span,
                        format!("`print` expects 1 argument, found {}", call.args.len()),
                    ));
                    return None;
                }
                let arg = self.resolve_expr(&call.args[0], None)?;
                match arg.ty {
                    Ty::Int | Ty::Bool | Ty::Str | Ty::Vector(_, _) => {}
                    other => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                arg.span,
                                format!(
                                    "argument 1 of `print` must be Int, Bool, Str, or Vector, found `{}`",
                                    other.display()
                                ),
                            )
                            .with_hint("`print` accepts Int, Bool, Str, or Vector values"),
                        );
                        return None;
                    }
                }
                return Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::Print,
                        type_args: Vec::new(),
                        args: vec![arg],
                    },
                    ty: Ty::None,
                    span: call.span,
                });
            }
            "len" => {
                if call.args.len() != 1 {
                    for arg in &call.args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(Diagnostic::new(
                        Code::Type,
                        call.callee_span,
                        format!("`len` expects 1 argument, found {}", call.args.len()),
                    ));
                    return None;
                }
                let arg = self.resolve_expr(&call.args[0], None)?;
                let callee = match &arg.ty {
                    Ty::List(_) | Ty::Str => Callee::Len,
                    Ty::Vector(_, _) => Callee::VectorLen,
                    other => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                arg.span,
                                format!(
                                    "`len` expects a List, Str, or Vector, found `{}`",
                                    other.display()
                                ),
                            )
                            .with_hint("`len` supports `List[T]`, `Str`, and `Vector[T, N]`"),
                        );
                        return None;
                    }
                };
                return Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee,
                        type_args: Vec::new(),
                        args: vec![arg],
                    },
                    ty: Ty::Int,
                    span: call.span,
                });
            }
            "parallel_map" => {
                if call.args.len() != 2 && call.args.len() != 3 {
                    // The first argument is a worker name, not an expression;
                    // do not resolve arguments as expressions on arity errors.
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            call.callee_span,
                            format!(
                                "`parallel_map` expects 2 or 3 arguments, found {}",
                                call.args.len()
                            ),
                        )
                        .with_hint(
                            "write `parallel_map(worker, count)` or `parallel_map(worker, count, context)` with a top-level worker function",
                        ),
                    );
                    return None;
                }
                let context_form = call.args.len() == 3;
                let count = self.resolve_expr(&call.args[1], Some(&Ty::Int));
                let context = if context_form {
                    Some(self.resolve_expr(&call.args[2], Some(&Ty::Int)))
                } else {
                    None
                };
                let worker_ast = &call.args[0];
                let worker = match worker_ast {
                    Expr::Ident(name, span) => {
                        if self.lookup(name).is_some() {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *span,
                                    format!(
                                        "`parallel_map` worker `{name}` must be a top-level function, not a local"
                                    ),
                                )
                                .with_hint(format!(
                                    "pass the function name `{name}` directly instead of a local variable"
                                )),
                            );
                            None
                        } else if let Some(&ext_id) = self.extern_by_name.get(name.as_str()) {
                            let _ = ext_id;
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    *span,
                                    format!(
                                        "`parallel_map` worker `{name}` must be an octo function, not an extern"
                                    ),
                                )
                                .with_hint(
                                    "define a top-level `def worker(i: Int) -> Int:` function",
                                ),
                            );
                            None
                        } else if let Some(&id) = self.by_name.get(name.as_str()) {
                            let sig = self.sigs[id as usize].clone();
                            if !sig.type_params.is_empty() {
                                self.diags.push(
                                    Diagnostic::new(
                                        Code::Type,
                                        *span,
                                        format!(
                                            "`parallel_map` worker `{name}` must not be generic"
                                        ),
                                    )
                                    .with_hint(if context_form {
                                        "define a concrete `def worker(i: Int, context: Int) -> Int:` function"
                                    } else {
                                        "define a concrete `def worker(i: Int) -> Int:` function"
                                    }),
                                );
                                None
                            } else {
                                let expected_params = if context_form { 2 } else { 1 };
                                let params_ok = sig.params.len() == expected_params
                                    && sig.params.iter().all(|param| {
                                        param.mode == ParamMode::Value && param.ty == Ty::Int
                                    })
                                    && sig.ret_ty == Ty::Int;
                                if !params_ok {
                                    let (signature, hint) = if context_form {
                                        (
                                            "(Int, Int) -> Int",
                                            format!(
                                                "define `def {name}(i: Int, context: Int) -> Int:` with two value parameters"
                                            ),
                                        )
                                    } else {
                                        (
                                            "(Int) -> Int",
                                            format!(
                                                "define `def {name}(i: Int) -> Int:` with one value parameter"
                                            ),
                                        )
                                    };
                                    self.diags.push(
                                        Diagnostic::new(
                                            Code::Type,
                                            *span,
                                            format!(
                                                "`parallel_map` worker `{name}` must have signature `{signature}`"
                                            ),
                                        )
                                        .with_hint(hint),
                                    );
                                    None
                                } else if sig.name == "main" {
                                    self.diags.push(
                                        Diagnostic::new(
                                            Code::Type,
                                            *span,
                                            "`parallel_map` worker must not be `main`",
                                        )
                                        .with_hint(
                                            "define a separate top-level `def worker(i: Int) -> Int:` function",
                                        ),
                                    );
                                    None
                                } else {
                                    Some(id)
                                }
                            }
                        } else {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Name,
                                    *span,
                                    format!("unknown worker function `{name}`"),
                                )
                                .with_hint(if context_form {
                                    format!(
                                        "define `def {name}(i: Int, context: Int) -> Int:` or check the spelling"
                                    )
                                } else {
                                    format!(
                                        "define `def {name}(i: Int) -> Int:` or check the spelling"
                                    )
                                }),
                            );
                            None
                        }
                    }
                    other => {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                other.span(),
                                "`parallel_map` first argument must be a top-level function name",
                            )
                            .with_hint(if context_form {
                                "write `parallel_map(worker, count, context)` where `worker` names `def worker(i: Int, context: Int) -> Int:`"
                            } else {
                                "write `parallel_map(worker, count)` where `worker` names `def worker(i: Int) -> Int:`"
                            }),
                        );
                        None
                    }
                };
                let Some(worker) = worker else {
                    return None;
                };
                let Some(count) = count else {
                    return None;
                };
                let mut failed = false;
                if count.ty != Ty::Int {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            count.span,
                            format!(
                                "`parallel_map` count must be Int, found `{}`",
                                count.ty.display()
                            ),
                        )
                        .with_hint("pass a non-negative count expression"),
                    );
                    failed = true;
                }
                let context = match context {
                    None => None,
                    Some(Some(context)) => {
                        if context.ty != Ty::Int {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    context.span,
                                    format!(
                                        "`parallel_map` context must be Int, found `{}`",
                                        context.ty.display()
                                    ),
                                )
                                .with_hint("pass an Int context value"),
                            );
                            failed = true;
                        }
                        Some(context)
                    }
                    Some(None) => {
                        failed = true;
                        None
                    }
                };
                if failed {
                    return None;
                }
                let mut args = vec![count];
                if let Some(context) = context {
                    args.push(context);
                }
                return Some(hir::Expr {
                    kind: hir::ExprKind::Call {
                        callee: Callee::ParallelMap(worker),
                        type_args: Vec::new(),
                        args,
                    },
                    ty: Ty::List(Box::new(Ty::Int)),
                    span: call.span,
                });
            }
            "Some" => {
                if call.args.len() != 1 {
                    self.diags.push(Diagnostic::new(
                        Code::Type,
                        call.callee_span,
                        format!("`Some` expects 1 argument, found {}", call.args.len()),
                    ));
                    return None;
                }
                let expected_inner = match expected {
                    Some(Ty::Option(inner)) => Some((**inner).clone()),
                    _ => None,
                };
                let arg = self.resolve_expr(&call.args[0], expected_inner.as_ref())?;
                if arg.ty == Ty::None {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg.span,
                            "`Some` argument cannot have type None",
                        )
                        .with_hint("wrap a value, e.g. `Some(1)`"),
                    );
                    return None;
                }
                if let Some(inner) = &expected_inner
                    && arg.ty != *inner
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg.span,
                            format!(
                                "`Some` argument has type `{}`, expected `{}`",
                                arg.ty.display(),
                                inner.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                let ty = Ty::Option(Box::new(arg.ty.clone()));
                return Some(hir::Expr {
                    kind: hir::ExprKind::EnumLit {
                        ty: ty.clone(),
                        variant: 0,
                        fields: vec![arg],
                    },
                    ty,
                    span: call.span,
                });
            }
            "Ok" | "Err" => {
                let is_ok = call.callee == "Ok";
                if call.args.len() != 1 {
                    self.diags.push(Diagnostic::new(
                        Code::Type,
                        call.callee_span,
                        format!(
                            "`{}` expects 1 argument, found {}",
                            call.callee,
                            call.args.len()
                        ),
                    ));
                    return None;
                }
                let Some(Ty::Result(ok_ty, err_ty)) = expected.cloned() else {
                    let _ = self.resolve_expr(&call.args[0], None);
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            call.callee_span,
                            format!(
                                "cannot infer the full type of `{}`; annotate with `Result[T, E]`",
                                call.callee
                            ),
                        )
                        .with_hint("add a type annotation, e.g. `r: Result[Int, Str] = Ok(1)`"),
                    );
                    return None;
                };
                let field_ty: Ty = if is_ok {
                    (*ok_ty).clone()
                } else {
                    (*err_ty).clone()
                };
                let arg = self.resolve_expr(&call.args[0], Some(&field_ty))?;
                if arg.ty != field_ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg.span,
                            format!(
                                "`{}` argument has type `{}`, expected `{}`",
                                call.callee,
                                arg.ty.display(),
                                field_ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                let ty = Ty::Result(ok_ty, err_ty);
                return Some(hir::Expr {
                    kind: hir::ExprKind::EnumLit {
                        ty: ty.clone(),
                        variant: if is_ok { 0 } else { 1 },
                        fields: vec![arg],
                    },
                    ty,
                    span: call.span,
                });
            }
            "None" => {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        call.callee_span,
                        "`None` is a value, not a function",
                    )
                    .with_hint("write `None` without parentheses"),
                );
                return None;
            }
            name if self.struct_names.contains(name) => {
                let Some(def) = self.defs.struct_def(name) else {
                    return None;
                };
                let def = def.clone();
                if !self.check_struct_constructible(name, &def, call.callee_span) {
                    return None;
                }
                if !def.type_params.is_empty() {
                    return self.resolve_struct_variant(name, &def, call, expected);
                }
                if !call.type_args.is_empty() {
                    self.reject_type_args(
                        &call.type_args,
                        &format!("struct `{name}`"),
                        call.callee_span,
                    );
                    return None;
                }
                if def.fields.len() != call.args.len() {
                    for arg in &call.args {
                        let _ = self.resolve_expr(arg, None);
                    }
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            call.callee_span,
                            format!(
                                "struct `{name}` expects {} arguments, found {}",
                                def.fields.len(),
                                call.args.len()
                            ),
                        )
                        .with_hint("pass one argument per field in declaration order"),
                    );
                    return None;
                }
                let mut fields = Vec::new();
                for (arg, field) in call.args.iter().zip(&def.fields) {
                    let expr = self.resolve_expr(arg, Some(&field.ty))?;
                    if expr.ty != field.ty {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                expr.span,
                                format!(
                                    "field `{}` of `{name}` expects `{}`, found `{}`",
                                    field.name,
                                    field.ty.display(),
                                    expr.ty.display()
                                ),
                            )
                            .with_hint("no implicit conversions"),
                        );
                        return None;
                    }
                    fields.push(expr);
                }
                return Some(hir::Expr {
                    kind: hir::ExprKind::StructLit {
                        struct_name: name.to_string(),
                        fields,
                    },
                    ty: Ty::Struct(name.to_string()),
                    span: call.span,
                });
            }
            _ => {}
        }

        if call.callee == "main" {
            self.diags.push(
                Diagnostic::new(Code::Name, call.callee_span, "`main` cannot be called")
                    .with_hint("call a helper function instead"),
            );
            return None;
        }

        if let Some(&id) = self.extern_by_name.get(call.callee.as_str()) {
            let sig = &self.extern_sigs[id as usize];
            let param_tys: Vec<Ty> = sig.params.iter().map(|param| param.ty.clone()).collect();
            let ret_ty = sig.ret_ty.clone();
            if param_tys.len() != call.args.len() {
                for arg in &call.args {
                    let _ = self.resolve_expr(arg, None);
                }
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        call.callee_span,
                        format!(
                            "extern function `{}` expects {} arguments, found {}",
                            call.callee,
                            param_tys.len(),
                            call.args.len()
                        ),
                    )
                    .with_hint("arguments are never optional"),
                );
                return None;
            }
            let mut args = Vec::with_capacity(call.args.len());
            let mut ok = true;
            for (arg_ast, param_ty) in call.args.iter().zip(&param_tys) {
                let expr = self.resolve_expr(arg_ast, Some(param_ty))?;
                if expr.ty != *param_ty {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            expr.span,
                            format!(
                                "argument of extern `{}` must be `{}`, found `{}`",
                                call.callee,
                                param_ty.display(),
                                expr.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    ok = false;
                    continue;
                }
                args.push(expr);
            }
            if !ok {
                return None;
            }
            return Some(hir::Expr {
                kind: hir::ExprKind::Call {
                    callee: Callee::Extern(id),
                    type_args: Vec::new(),
                    args,
                },
                ty: ret_ty,
                span: call.span,
            });
        }

        let Some(&id) = self.by_name.get(call.callee.as_str()) else {
            self.diags.push(
                Diagnostic::new(
                    Code::Name,
                    call.callee_span,
                    format!("unknown function `{}`", call.callee),
                )
                .with_hint(format!(
                    "define `def {}():` or check the spelling",
                    call.callee
                )),
            );
            return None;
        };
        if !self.sigs[id as usize].type_params.is_empty() {
            return self.resolve_generic_call(id, call, expected);
        }
        let sig = &self.sigs[id as usize];
        if sig.params.len() != call.args.len() {
            for arg in &call.args {
                let _ = self.resolve_expr(arg, None);
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    call.callee_span,
                    format!(
                        "function `{}` expects {} arguments, found {}",
                        call.callee,
                        sig.params.len(),
                        call.args.len()
                    ),
                )
                .with_hint("arguments are never optional"),
            );
            return None;
        }
        let mut args = Vec::with_capacity(call.args.len());
        for (arg_ast, param) in call.args.iter().zip(&sig.params) {
            args.push(self.resolve_direct_arg(arg_ast, param, &call.callee)?);
        }
        Some(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::Function(id),
                type_args: Vec::new(),
                args,
            },
            ty: sig.ret_ty.clone(),
            span: call.span,
        })
    }

    fn reject_type_args(&mut self, type_args: &[TypeAnn], description: &str, span: Span) {
        if type_args.is_empty() {
            return;
        }
        self.diags.push(
            Diagnostic::new(
                Code::Type,
                span,
                format!("{description} does not take type arguments"),
            )
            .with_hint("remove the `[...]` type arguments"),
        );
    }

    fn resolve_explicit_type_args(
        &mut self,
        type_args: &[TypeAnn],
        type_params: &[String],
        callee: &str,
        kind: &str,
        span: Span,
    ) -> Option<HashMap<String, Ty>> {
        if type_args.len() != type_params.len() {
            let noun = if type_params.len() == 1 {
                "type argument"
            } else {
                "type arguments"
            };
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "generic {kind} `{callee}` expects {} {noun}, found {}",
                        type_params.len(),
                        type_args.len()
                    ),
                )
                .with_hint("pass every type parameter in declaration order"),
            );
            return None;
        }
        let mut subst = HashMap::new();
        for (param, ann) in type_params.iter().zip(type_args) {
            let ty = resolve_type_ann(
                ann,
                false,
                self.struct_names,
                self.enum_names,
                self.type_arities,
                &self.type_params,
                self.diags,
            );
            if ty == Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        ann.span,
                        "None cannot be used as a type argument",
                    )
                    .with_hint("use a value type"),
                );
                return None;
            }
            subst.insert(param.clone(), ty);
        }
        Some(subst)
    }

    fn generic_subst(sig: &FuncSig, expected: Option<&Ty>) -> HashMap<String, Ty> {
        let mut subst = HashMap::new();
        if let Some(expected) = expected {
            let mut trial = subst.clone();
            if unify_pattern(&sig.ret_ty, expected, &mut trial).is_ok() {
                subst = trial;
            }
        }
        subst
    }

    fn finish_generic_call(
        &mut self,
        sig: &FuncSig,
        subst: &HashMap<String, Ty>,
        span: Span,
        callee: &str,
        kind: &str,
    ) -> Option<Ty> {
        for type_param in &sig.type_params {
            if !subst.contains_key(type_param) {
                self.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        span,
                        format!(
                            "cannot infer type parameter `{type_param}` for generic {kind} `{callee}`"
                        ),
                    )
                    .with_hint(format!(
                        "pass an argument whose type determines `{type_param}`, annotate the result type, or pass explicit `[...]` type arguments"
                    )),
                );
                return None;
            }
        }
        Some(sig.ret_ty.substitute(subst))
    }

    fn resolve_generic_arg(
        &mut self,
        arg_ast: &Expr,
        param: &ParamSig,
        subst: &mut HashMap<String, Ty>,
        callee: &str,
    ) -> Option<hir::Expr> {
        match param.mode {
            ParamMode::Value => {
                let partial = param.ty.substitute(&*subst);
                let arg_expected = if partial.contains_param() {
                    None
                } else {
                    Some(&partial)
                };
                let expr = self.resolve_expr(arg_ast, arg_expected)?;
                let mut trial = (*subst).clone();
                if unify_pattern(&param.ty, &expr.ty, &mut trial).is_err() {
                    let expected_ty = param.ty.substitute(&*subst);
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            expr.span,
                            format!(
                                "argument of `{callee}` must be `{}`, found `{}`",
                                expected_ty.display(),
                                expr.ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                *subst = trial;
                Some(expr)
            }
            ParamMode::Ref | ParamMode::MutRef => {
                let Expr::Ident(name, span) = arg_ast else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg_ast.span(),
                            format!(
                                "parameter `{}` of `{callee}` is a reference; pass a variable",
                                param.name
                            ),
                        )
                        .with_hint("bind the value to a variable and pass it"),
                    );
                    return None;
                };
                let Some(local_id) = self.lookup(name) else {
                    self.diags.push(
                        Diagnostic::new(Code::Name, *span, format!("unknown variable `{name}`"))
                            .with_hint("assign to it before using it as a reference"),
                    );
                    return None;
                };
                let local = &self.locals[local_id as usize];
                let local_ty = local.ty.clone();
                let mut trial = (*subst).clone();
                if unify_pattern(&param.ty, &local_ty, &mut trial).is_err() {
                    let expected_ty = param.ty.substitute(&*subst);
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            *span,
                            format!(
                                "argument of `{callee}` must be `{}`, found `{}`",
                                expected_ty.display(),
                                local_ty.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    return None;
                }
                if param.mode == ParamMode::MutRef
                    && matches!(local.kind, LocalKind::ParamRef { mutable: false })
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Ownership,
                            *span,
                            format!(
                                "cannot pass `{name}` as `mut ref`: it is an immutable reference"
                            ),
                        )
                        .with_hint("declare the parameter as `mut ref`"),
                    );
                    return None;
                }
                *subst = trial;
                Some(hir::Expr {
                    kind: hir::ExprKind::Local(local_id),
                    ty: local_ty,
                    span: *span,
                })
            }
        }
    }

    fn resolve_generic_call(
        &mut self,
        id: FunctionId,
        call: &ast::Call,
        expected: Option<&Ty>,
    ) -> Option<hir::Expr> {
        let sig = self.sigs[id as usize].clone();
        if sig.params.len() != call.args.len() {
            for arg in &call.args {
                let _ = self.resolve_expr(arg, None);
            }
            self.diags.push(
                Diagnostic::new(
                    Code::Type,
                    call.callee_span,
                    format!(
                        "function `{}` expects {} arguments, found {}",
                        call.callee,
                        sig.params.len(),
                        call.args.len()
                    ),
                )
                .with_hint("arguments are never optional"),
            );
            return None;
        }
        let mut subst = if call.type_args.is_empty() {
            Self::generic_subst(&sig, expected)
        } else {
            self.resolve_explicit_type_args(
                &call.type_args,
                &sig.type_params,
                &call.callee,
                "function",
                call.callee_span,
            )?
        };
        let mut args = Vec::with_capacity(call.args.len());
        for (arg_ast, param) in call.args.iter().zip(&sig.params) {
            args.push(self.resolve_generic_arg(arg_ast, param, &mut subst, &call.callee)?);
        }
        let ret_ty =
            self.finish_generic_call(&sig, &subst, call.callee_span, &call.callee, "function")?;
        let explicit: Vec<Ty> = sig
            .type_params
            .iter()
            .map(|param| subst[param].clone())
            .collect();
        Some(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::Function(id),
                type_args: explicit,
                args,
            },
            ty: ret_ty,
            span: call.span,
        })
    }

    fn check_binary(
        &mut self,
        op: BinOp,
        lhs: &hir::Expr,
        rhs: &hir::Expr,
        op_span: Span,
        sym: &str,
    ) -> Option<Ty> {
        let (l, r) = (&lhs.ty, &rhs.ty);
        if let Some(result_ty) = builtin_binary_result(op, l, r) {
            return Some(result_ty);
        }
        if matches!(l, Ty::Vector(_, _)) || matches!(r, Ty::Vector(_, _)) {
            let (message, hint) = match (l, r) {
                (Ty::Vector(le, ll), Ty::Vector(re, rl)) if le == re && ll == rl => {
                    let elem = le.as_ref();
                    let message = format!(
                        "operator `{sym}` is not defined for `{}` and `{}`",
                        l.display(),
                        r.display()
                    );
                    let hint = match op {
                        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                            "arithmetic on vectors requires `Vector[Int, N]`".to_string()
                        }
                        BinOp::And | BinOp::Or => {
                            "boolean `and`/`or` on vectors requires `Vector[Bool, N]`".to_string()
                        }
                        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                            "ordering comparisons on vectors require `Vector[Int, N]`; use `all(a == b)` for whole-vector equality"
                                .to_string()
                        }
                        BinOp::Eq | BinOp::Ne => {
                            if *elem == Ty::Int || *elem == Ty::Bool {
                                format!("vector `{sym}` requires matching Vector operands")
                            } else {
                                "no implicit conversions".to_string()
                            }
                        }
                    };
                    (message, hint)
                }
                _ => (
                    format!(
                        "operator `{sym}` requires matching Vector operand types, found `{}` and `{}`",
                        l.display(),
                        r.display()
                    ),
                    "both operands must be `Vector[T, N]` with the same element type and lane count; no implicit conversions between vectors and scalars"
                        .to_string(),
                ),
            };
            self.diags
                .push(Diagnostic::new(Code::Type, op_span, message).with_hint(hint));
            return None;
        }
        match op {
            BinOp::And | BinOp::Or => {
                if *l == Ty::Bool && *r == Ty::Bool {
                    Some(Ty::Bool)
                } else {
                    let hint = match (user_owner(r), reverse_operator_method(op)) {
                        (Some(owner), Some(method)) => format!(
                            "define `def {owner}.{method}(self: ..., other: Bool):` or use a named method"
                        ),
                        _ => "no implicit conversions".to_string(),
                    };
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires Bool operands, found `{}` and `{}`",
                                l.display(),
                                r.display()
                            ),
                        )
                        .with_hint(hint),
                    );
                    None
                }
            }
            BinOp::Add => match (l, r) {
                (Ty::Int, Ty::Int) => Some(Ty::Int),
                (Ty::Str, Ty::Str) => Some(Ty::Str),
                _ => {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` cannot be applied to `{}` and `{}`",
                                l.display(),
                                r.display()
                            ),
                        )
                        .with_hint(format!("`{sym}` adds Ints or concatenates two Str values")),
                    );
                    None
                }
            },
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                if *l == Ty::Int && *r == Ty::Int {
                    Some(Ty::Int)
                } else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires Int operands, found `{}` and `{}`",
                                l.display(),
                                r.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    None
                }
            }
            BinOp::Eq | BinOp::Ne => {
                if l != r {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires operands of the same type, found `{}` and `{}`",
                                l.display(),
                                r.display()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    None
                } else if !equality_supported(l) {
                    let hint = if matches!(l, Ty::Tuple(_)) {
                        "tuple equality requires Int, Bool, Str, or nested tuple elements"
                    } else {
                        "equality is defined for Int, Bool, Str, and tuples of those types"
                    };
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` is not supported for type `{}`",
                                l.display()
                            ),
                        )
                        .with_hint(hint),
                    );
                    None
                } else {
                    Some(Ty::Bool)
                }
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if *l == Ty::Int && *r == Ty::Int {
                    Some(Ty::Bool)
                } else if l == r && matches!(l, Ty::Tuple(_)) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` is not supported for type `{}`",
                                l.display()
                            ),
                        )
                        .with_hint("tuple ordering requires Int or nested tuple-of-Int elements"),
                    );
                    None
                } else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires Int operands, found `{}` and `{}`",
                                l.display(),
                                r.display()
                            ),
                        )
                        .with_hint("Str and Bool only support `==` and `!=`"),
                    );
                    None
                }
            }
        }
    }
}

fn resolve_param_type(
    ann: &TypeAnn,
    struct_names: &HashSet<String>,
    enum_names: &HashSet<String>,
    type_arities: &HashMap<String, usize>,
    type_params: &HashMap<String, Ty>,
    diags: &mut Vec<Diagnostic>,
) -> (Ty, ParamMode) {
    if let TypeAnnKind::Ref { mutable, inner } = &ann.kind {
        if matches!(&inner.kind, TypeAnnKind::Ref { .. }) {
            diags.push(
                Diagnostic::new(
                    Code::Type,
                    inner.span,
                    "nested references are not supported",
                )
                .with_hint("use a single `ref T` or `mut ref T` parameter"),
            );
        }
        let ty = resolve_type_ann(
            inner,
            false,
            struct_names,
            enum_names,
            type_arities,
            type_params,
            diags,
        );
        let mode = if *mutable {
            ParamMode::MutRef
        } else {
            ParamMode::Ref
        };
        (ty, mode)
    } else {
        (
            resolve_type_ann(
                ann,
                false,
                struct_names,
                enum_names,
                type_arities,
                type_params,
                diags,
            ),
            ParamMode::Value,
        )
    }
}

fn resolve_type_ann(
    ann: &TypeAnn,
    allow_ref: bool,
    struct_names: &HashSet<String>,
    enum_names: &HashSet<String>,
    type_arities: &HashMap<String, usize>,
    type_params: &HashMap<String, Ty>,
    diags: &mut Vec<Diagnostic>,
) -> Ty {
    match &ann.kind {
        TypeAnnKind::Name(name) => match name.as_str() {
            "Int" => Ty::Int,
            "Bool" => Ty::Bool,
            "Str" => Ty::Str,
            "None" => Ty::None,
            "List" => {
                diags.push(
                    Diagnostic::new(Code::Type, ann.span, "type `List` expects a type argument")
                        .with_hint("write `List[Int]`"),
                );
                Ty::List(Box::new(Ty::Int))
            }
            "Option" => {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        ann.span,
                        "type `Option` expects a type argument",
                    )
                    .with_hint("write `Option[Int]`"),
                );
                Ty::Option(Box::new(Ty::Int))
            }
            "Result" => {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        ann.span,
                        "type `Result` expects two type arguments",
                    )
                    .with_hint("write `Result[Int, Str]`"),
                );
                Ty::Result(Box::new(Ty::Int), Box::new(Ty::Str))
            }
            "Vector" => {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        ann.span,
                        "type `Vector` expects an element type and a lane count",
                    )
                    .with_hint("write `Vector[Int, 4]`"),
                );
                Ty::Vector(Box::new(Ty::Int), 4)
            }
            "ref" | "mut" => {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        ann.span,
                        format!("`{name}` must be followed by a type"),
                    )
                    .with_hint("write `ref T` or `mut ref T`"),
                );
                Ty::Int
            }
            other if type_params.contains_key(other) => type_params[other].clone(),
            other if struct_names.contains(other) || enum_names.contains(other) => {
                let arity = type_arities.get(other).copied().unwrap_or(0);
                if arity > 0 {
                    let noun = if arity == 1 {
                        "type argument"
                    } else {
                        "type arguments"
                    };
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            ann.span,
                            format!("type `{other}` expects {arity} {noun}"),
                        )
                        .with_hint(format!("write `{other}[...]`")),
                    );
                }
                if arity > 0 {
                    Ty::Generic(other.to_string(), vec![Ty::Int; arity])
                } else if struct_names.contains(other) {
                    Ty::Struct(other.to_string())
                } else {
                    Ty::Enum(other.to_string())
                }
            }
            other => {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        ann.span,
                        format!("unknown type `{other}`"),
                    )
                    .with_hint(
                        "expected `Int`, `Bool`, `Str`, `None`, `List[T]`, `Option[T]`, `Result[T, E]`, a struct, or an enum",
                    ),
                );
                Ty::Int
            }
        },
        TypeAnnKind::Tuple { elems } => {
            let mut resolved = Vec::with_capacity(elems.len());
            for elem in elems {
                let ty = resolve_type_ann(
                    elem,
                    false,
                    struct_names,
                    enum_names,
                    type_arities,
                    type_params,
                    diags,
                );
                if ty == Ty::None {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            elem.span,
                            "None cannot be a tuple element type",
                        )
                        .with_hint("use a value type"),
                    );
                }
                resolved.push(ty);
            }
            Ty::Tuple(resolved)
        }
        TypeAnnKind::Generic { name, args } => {
            let mut resolved = Vec::new();
            for arg in args {
                let ty = resolve_type_ann(
                    arg,
                    false,
                    struct_names,
                    enum_names,
                    type_arities,
                    type_params,
                    diags,
                );
                if ty == Ty::None {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg.span,
                            "None cannot be used as a type argument",
                        )
                        .with_hint("use a value type"),
                    );
                }
                resolved.push(ty);
            }
            match name.as_str() {
                "List" if resolved.len() == 1 => Ty::List(Box::new(resolved.remove(0))),
                "Option" if resolved.len() == 1 => Ty::Option(Box::new(resolved.remove(0))),
                "Result" if resolved.len() == 2 => {
                    let err = resolved.pop().expect("checked two args");
                    let ok = resolved.pop().expect("checked two args");
                    Ty::Result(Box::new(ok), Box::new(err))
                }
                "List" => {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            ann.span,
                            format!("`List` expects 1 type argument, found {}", args.len()),
                        )
                        .with_hint("write `List[Int]`"),
                    );
                    Ty::List(Box::new(Ty::Int))
                }
                "Option" => {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            ann.span,
                            format!("`Option` expects 1 type argument, found {}", args.len()),
                        )
                        .with_hint("write `Option[Int]`"),
                    );
                    Ty::Option(Box::new(Ty::Int))
                }
                "Result" => {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            ann.span,
                            format!("`Result` expects 2 type arguments, found {}", args.len()),
                        )
                        .with_hint("write `Result[Int, Str]`"),
                    );
                    Ty::Result(Box::new(Ty::Int), Box::new(Ty::Str))
                }
                "Int" | "Bool" | "Str" | "None" => {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            ann.span,
                            format!("type `{name}` does not take type arguments"),
                        )
                        .with_hint("remove the `[...]`"),
                    );
                    match name.as_str() {
                        "Int" => Ty::Int,
                        "Bool" => Ty::Bool,
                        "Str" => Ty::Str,
                        _ => Ty::None,
                    }
                }
                other if type_params.contains_key(other) => {
                    diags.push(
                        Diagnostic::new(
                            Code::Type,
                            ann.span,
                            format!("type parameter `{other}` does not take type arguments"),
                        )
                        .with_hint("remove the `[...]`"),
                    );
                    type_params[other].clone()
                }
                other if struct_names.contains(other) || enum_names.contains(other) => {
                    let arity = type_arities.get(other).copied().unwrap_or(0);
                    let is_struct = struct_names.contains(other);
                    let fallback = if is_struct {
                        Ty::Struct(other.to_string())
                    } else {
                        Ty::Enum(other.to_string())
                    };
                    let generic_fallback = Ty::Generic(other.to_string(), vec![Ty::Int; arity]);
                    if arity == 0 {
                        diags.push(
                            Diagnostic::new(
                                Code::Type,
                                ann.span,
                                format!("type `{other}` does not take type arguments"),
                            )
                            .with_hint("remove the `[...]`"),
                        );
                        fallback
                    } else if resolved.len() != arity {
                        let noun = if arity == 1 {
                            "type argument"
                        } else {
                            "type arguments"
                        };
                        diags.push(
                            Diagnostic::new(
                                Code::Type,
                                ann.span,
                                format!(
                                    "type `{other}` expects {arity} {noun}, found {}",
                                    args.len()
                                ),
                            )
                            .with_hint(format!("pass every type argument for `{other}`")),
                        );
                        generic_fallback
                    } else {
                        Ty::Generic(other.to_string(), resolved)
                    }
                }
                other => {
                    diags.push(
                        Diagnostic::new(Code::Type, ann.span, format!("unknown type `{other}`"))
                            .with_hint(
                                "expected `Int`, `Bool`, `Str`, `None`, `List[T]`, `Option[T]`, `Result[T, E]`, a struct, or an enum",
                            ),
                    );
                    Ty::Int
                }
            }
        }
        TypeAnnKind::Vector { elem, lanes } => {
            let elem_ty = resolve_type_ann(
                elem,
                false,
                struct_names,
                enum_names,
                type_arities,
                type_params,
                diags,
            );
            let valid_elem = matches!(elem_ty, Ty::Int | Ty::Bool);
            if !valid_elem {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        elem.span,
                        format!(
                            "vector element type must be Int or Bool, found `{}`",
                            elem_ty.display()
                        ),
                    )
                    .with_hint("write `Vector[Int, 4]` or `Vector[Bool, 4]`"),
                );
            }
            let valid_lanes = (1..=16).contains(lanes);
            if !valid_lanes {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        ann.span,
                        format!("vector lane count must be between 1 and 16, found {lanes}"),
                    )
                    .with_hint("use `Vector[Int, 4]` with 1 to 16 lanes"),
                );
            }
            let elem_ty = if valid_elem { elem_ty } else { Ty::Int };
            let lanes = if valid_lanes { *lanes } else { 4 };
            Ty::Vector(Box::new(elem_ty), lanes)
        }
        TypeAnnKind::Ref { mutable, inner } => {
            if allow_ref {
                let inner_ty = resolve_type_ann(
                    inner,
                    false,
                    struct_names,
                    enum_names,
                    type_arities,
                    type_params,
                    diags,
                );
                return inner_ty;
            }
            diags.push(
                Diagnostic::new(
                    Code::Type,
                    ann.span,
                    format!(
                        "`{}` is only allowed on function parameters",
                        if *mutable { "mut ref" } else { "ref" }
                    ),
                )
                .with_hint("references cannot be stored, returned, or used in fields/elements"),
            );
            resolve_type_ann(
                inner,
                false,
                struct_names,
                enum_names,
                type_arities,
                type_params,
                diags,
            )
        }
    }
}

fn check_type_cycles(
    structs: &[hir::StructDef],
    enums: &[hir::EnumDef],
    struct_spans: &HashMap<String, Span>,
    enum_spans: &HashMap<String, Span>,
    diags: &mut Vec<Diagnostic>,
) {
    #[allow(clippy::too_many_arguments)]
    fn visit_ty(
        ty: &Ty,
        subst: &HashMap<String, Ty>,
        stack: &mut Vec<String>,
        done: &mut HashSet<String>,
        reported: &mut HashSet<String>,
        root: &str,
        structs: &[hir::StructDef],
        enums: &[hir::EnumDef],
        struct_spans: &HashMap<String, Span>,
        enum_spans: &HashMap<String, Span>,
        diags: &mut Vec<Diagnostic>,
    ) {
        let ty = ty.substitute(subst);
        match ty {
            Ty::Int
            | Ty::Bool
            | Ty::Str
            | Ty::None
            | Ty::Param(_)
            | Ty::Vector(_, _)
            | Ty::List(_) => {}
            Ty::Tuple(elems) => {
                for elem in &elems {
                    visit_ty(
                        elem,
                        &HashMap::new(),
                        stack,
                        done,
                        reported,
                        root,
                        structs,
                        enums,
                        struct_spans,
                        enum_spans,
                        diags,
                    );
                }
            }
            Ty::Option(inner) => visit_ty(
                &inner,
                &HashMap::new(),
                stack,
                done,
                reported,
                root,
                structs,
                enums,
                struct_spans,
                enum_spans,
                diags,
            ),
            Ty::Result(ok, err) => {
                visit_ty(
                    &ok,
                    &HashMap::new(),
                    stack,
                    done,
                    reported,
                    root,
                    structs,
                    enums,
                    struct_spans,
                    enum_spans,
                    diags,
                );
                visit_ty(
                    &err,
                    &HashMap::new(),
                    stack,
                    done,
                    reported,
                    root,
                    structs,
                    enums,
                    struct_spans,
                    enum_spans,
                    diags,
                );
            }
            Ty::Struct(name) => visit_named(
                &name,
                &[],
                stack,
                done,
                reported,
                root,
                structs,
                enums,
                struct_spans,
                enum_spans,
                diags,
            ),
            Ty::Enum(name) => visit_named(
                &name,
                &[],
                stack,
                done,
                reported,
                root,
                structs,
                enums,
                struct_spans,
                enum_spans,
                diags,
            ),
            Ty::Generic(name, args) => visit_named(
                &name,
                &args,
                stack,
                done,
                reported,
                root,
                structs,
                enums,
                struct_spans,
                enum_spans,
                diags,
            ),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn visit_named(
        name: &str,
        args: &[Ty],
        stack: &mut Vec<String>,
        done: &mut HashSet<String>,
        reported: &mut HashSet<String>,
        root: &str,
        structs: &[hir::StructDef],
        enums: &[hir::EnumDef],
        struct_spans: &HashMap<String, Span>,
        enum_spans: &HashMap<String, Span>,
        diags: &mut Vec<Diagnostic>,
    ) {
        let key = if args.is_empty() {
            match structs.iter().find(|s| s.name == name) {
                Some(_) => Ty::Struct(name.to_string()).mangle_key(),
                None => Ty::Enum(name.to_string()).mangle_key(),
            }
        } else {
            Ty::Generic(name.to_string(), args.to_vec()).mangle_key()
        };
        if done.contains(&key) {
            return;
        }
        // A by-value cycle is infinite regardless of how type arguments
        // transform along the cycle (for example `Node[T]` containing
        // `Node[List[T]]`), so track nominal owner names on the stack. The
        // argument-qualified key still guards the completed-state cache.
        if stack.iter().any(|entry| entry == name) {
            if reported.insert(root.to_string()) {
                let span = struct_spans
                    .get(root)
                    .or_else(|| enum_spans.get(root))
                    .copied()
                    .unwrap_or(Span::new(1, 1));
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        span,
                        format!("recursive type `{root}` has infinite size"),
                    )
                    .with_hint(format!("break the cycle with `List[{root}]` (heap-backed)")),
                );
            }
            return;
        }
        stack.push(name.to_string());
        if let Some(def) = structs.iter().find(|s| s.name == name) {
            let def_subst: HashMap<String, Ty> = def
                .type_params
                .iter()
                .cloned()
                .zip(args.iter().cloned())
                .collect();
            for field in &def.fields {
                visit_ty(
                    &field.ty,
                    &def_subst,
                    stack,
                    done,
                    reported,
                    root,
                    structs,
                    enums,
                    struct_spans,
                    enum_spans,
                    diags,
                );
            }
        } else if let Some(def) = enums.iter().find(|e| e.name == name) {
            let def_subst: HashMap<String, Ty> = def
                .type_params
                .iter()
                .cloned()
                .zip(args.iter().cloned())
                .collect();
            for variant in &def.variants {
                for field in &variant.fields {
                    visit_ty(
                        field,
                        &def_subst,
                        stack,
                        done,
                        reported,
                        root,
                        structs,
                        enums,
                        struct_spans,
                        enum_spans,
                        diags,
                    );
                }
            }
        }
        stack.pop();
        done.insert(key);
    }

    let mut done = HashSet::new();
    let mut reported = HashSet::new();
    for def in structs {
        let root_ty = if def.type_params.is_empty() {
            Ty::Struct(def.name.clone())
        } else {
            Ty::Generic(
                def.name.clone(),
                def.type_params
                    .iter()
                    .map(|name| Ty::Param(name.clone()))
                    .collect(),
            )
        };
        let mut stack = Vec::new();
        visit_ty(
            &root_ty,
            &HashMap::new(),
            &mut stack,
            &mut done,
            &mut reported,
            &def.name,
            structs,
            enums,
            struct_spans,
            enum_spans,
            diags,
        );
    }
    for def in enums {
        let root_ty = if def.type_params.is_empty() {
            Ty::Enum(def.name.clone())
        } else {
            Ty::Generic(
                def.name.clone(),
                def.type_params
                    .iter()
                    .map(|name| Ty::Param(name.clone()))
                    .collect(),
            )
        };
        let mut stack = Vec::new();
        visit_ty(
            &root_ty,
            &HashMap::new(),
            &mut stack,
            &mut done,
            &mut reported,
            &def.name,
            structs,
            enums,
            struct_spans,
            enum_spans,
            diags,
        );
    }
}

fn user_owner(ty: &Ty) -> Option<String> {
    match ty {
        Ty::Struct(name) | Ty::Enum(name) | Ty::Generic(name, _) => Some(name.clone()),
        _ => None,
    }
}

fn equality_supported(ty: &Ty) -> bool {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str => true,
        Ty::Tuple(elems) => elems.iter().all(equality_supported),
        _ => false,
    }
}

fn ordering_supported(ty: &Ty) -> bool {
    match ty {
        Ty::Int => true,
        Ty::Tuple(elems) => elems.iter().all(ordering_supported),
        _ => false,
    }
}

fn builtin_binary_result(op: BinOp, l: &Ty, r: &Ty) -> Option<Ty> {
    match op {
        BinOp::And | BinOp::Or => {
            if *l == Ty::Bool && *r == Ty::Bool {
                Some(Ty::Bool)
            } else if let (Ty::Vector(le, ll), Ty::Vector(re, rl)) = (l, r)
                && le == re
                && ll == rl
                && **le == Ty::Bool
            {
                Some(Ty::Vector(le.clone(), *ll))
            } else {
                None
            }
        }
        BinOp::Add => match (l, r) {
            (Ty::Int, Ty::Int) => Some(Ty::Int),
            (Ty::Str, Ty::Str) => Some(Ty::Str),
            (Ty::Vector(le, ll), Ty::Vector(re, rl)) if le == re && ll == rl && **le == Ty::Int => {
                Some(Ty::Vector(le.clone(), *ll))
            }
            _ => None,
        },
        BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
            if *l == Ty::Int && *r == Ty::Int {
                Some(Ty::Int)
            } else if let (Ty::Vector(le, ll), Ty::Vector(re, rl)) = (l, r)
                && le == re
                && ll == rl
                && **le == Ty::Int
            {
                Some(Ty::Vector(le.clone(), *ll))
            } else {
                None
            }
        }
        BinOp::Eq | BinOp::Ne => {
            if l == r && equality_supported(l) {
                Some(Ty::Bool)
            } else if let (Ty::Vector(le, ll), Ty::Vector(re, rl)) = (l, r)
                && le == re
                && ll == rl
            {
                Some(Ty::Vector(Box::new(Ty::Bool), *ll))
            } else {
                None
            }
        }
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            if *l == Ty::Int && *r == Ty::Int {
                Some(Ty::Bool)
            } else if l == r && ordering_supported(l) {
                Some(Ty::Bool)
            } else if let (Ty::Vector(le, ll), Ty::Vector(re, rl)) = (l, r)
                && le == re
                && ll == rl
                && **le == Ty::Int
            {
                Some(Ty::Vector(Box::new(Ty::Bool), *ll))
            } else {
                None
            }
        }
    }
}

fn reverse_operator_method(op: BinOp) -> Option<&'static str> {
    match op {
        BinOp::Add => Some("op_radd"),
        BinOp::Sub => Some("op_rsub"),
        BinOp::Mul => Some("op_rmul"),
        BinOp::Div => Some("op_rdiv"),
        BinOp::Mod => Some("op_rmod"),
        BinOp::Eq => Some("op_req"),
        BinOp::Ne => Some("op_rne"),
        BinOp::Lt => Some("op_rlt"),
        BinOp::Le => Some("op_rle"),
        BinOp::Gt => Some("op_rgt"),
        BinOp::Ge => Some("op_rge"),
        BinOp::And => Some("op_rand"),
        BinOp::Or => Some("op_ror"),
    }
}

fn negate_operator_call(call: hir::Expr, span: Span) -> hir::Expr {
    hir::Expr {
        kind: hir::ExprKind::Unary {
            op: UnaryOp::Not,
            expr: Box::new(call),
        },
        ty: Ty::Bool,
        span,
    }
}

fn operator_method(op: BinOp) -> Option<&'static str> {
    match op {
        BinOp::Add => Some("op_add"),
        BinOp::Sub => Some("op_sub"),
        BinOp::Mul => Some("op_mul"),
        BinOp::Div => Some("op_div"),
        BinOp::Mod => Some("op_mod"),
        BinOp::Eq => Some("op_eq"),
        BinOp::Ne => Some("op_ne"),
        BinOp::Lt => Some("op_lt"),
        BinOp::Le => Some("op_le"),
        BinOp::Gt => Some("op_gt"),
        BinOp::Ge => Some("op_ge"),
        BinOp::And => Some("op_and"),
        BinOp::Or => Some("op_or"),
    }
}

fn unary_operator_method(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "op_neg",
        UnaryOp::Not => "op_not",
    }
}

fn compound_symbol(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+=",
        BinOp::Sub => "-=",
        BinOp::Mul => "*=",
        BinOp::Div => "/=",
        BinOp::Mod => "%=",
        _ => "?=",
    }
}

fn compound_operator_method(op: BinOp) -> Option<&'static str> {
    match op {
        BinOp::Add => Some("op_iadd"),
        BinOp::Sub => Some("op_isub"),
        BinOp::Mul => Some("op_imul"),
        BinOp::Div => Some("op_idiv"),
        BinOp::Mod => Some("op_imod"),
        _ => None,
    }
}

fn place_contains_lane(expr: &hir::Expr) -> bool {
    match &expr.kind {
        hir::ExprKind::Field { base, .. } => place_contains_lane(base),
        hir::ExprKind::Index { base, .. } => {
            matches!(base.ty, Ty::Vector(_, _)) || place_contains_lane(base)
        }
        _ => false,
    }
}

fn reverse_compound_operator_method(op: BinOp) -> Option<&'static str> {
    match op {
        BinOp::Add => Some("op_iradd"),
        BinOp::Sub => Some("op_irsub"),
        BinOp::Mul => Some("op_irmul"),
        BinOp::Div => Some("op_irdiv"),
        BinOp::Mod => Some("op_irmod"),
        _ => None,
    }
}

fn map_binop(op: AstBinOp) -> BinOp {
    match op {
        AstBinOp::Add => BinOp::Add,
        AstBinOp::Sub => BinOp::Sub,
        AstBinOp::Mul => BinOp::Mul,
        AstBinOp::Div => BinOp::Div,
        AstBinOp::Mod => BinOp::Mod,
        AstBinOp::Eq => BinOp::Eq,
        AstBinOp::Ne => BinOp::Ne,
        AstBinOp::Lt => BinOp::Lt,
        AstBinOp::Le => BinOp::Le,
        AstBinOp::Gt => BinOp::Gt,
        AstBinOp::Ge => BinOp::Ge,
        AstBinOp::And => BinOp::And,
        AstBinOp::Or => BinOp::Or,
    }
}

fn format_clause(expr: &Expr) -> String {
    format_ast_expr(expr, 0)
}

fn ast_binop_parts(op: &AstBinOp) -> (u8, &'static str) {
    match op {
        AstBinOp::Or => (1, "or"),
        AstBinOp::And => (2, "and"),
        AstBinOp::Eq => (3, "=="),
        AstBinOp::Ne => (3, "!="),
        AstBinOp::Lt => (3, "<"),
        AstBinOp::Le => (3, "<="),
        AstBinOp::Gt => (3, ">"),
        AstBinOp::Ge => (3, ">="),
        AstBinOp::Add => (4, "+"),
        AstBinOp::Sub => (4, "-"),
        AstBinOp::Mul => (5, "*"),
        AstBinOp::Div => (5, "/"),
        AstBinOp::Mod => (5, "%"),
    }
}

fn format_ast_type_ann(ann: &TypeAnn) -> String {
    match &ann.kind {
        TypeAnnKind::Name(name) => name.clone(),
        TypeAnnKind::Generic { name, args } => {
            let args: Vec<String> = args.iter().map(format_ast_type_ann).collect();
            format!("{name}[{}]", args.join(", "))
        }
        TypeAnnKind::Vector { elem, lanes } => {
            format!("Vector[{}, {lanes}]", format_ast_type_ann(elem))
        }
        TypeAnnKind::Tuple { elems } => {
            let elems: Vec<String> = elems.iter().map(format_ast_type_ann).collect();
            format!("({})", elems.join(", "))
        }
        TypeAnnKind::Ref { mutable, inner } => {
            if *mutable {
                format!("mut ref {}", format_ast_type_ann(inner))
            } else {
                format!("ref {}", format_ast_type_ann(inner))
            }
        }
    }
}

fn format_ast_expr(expr: &Expr, parent_prec: u8) -> String {
    let (text, prec) = match expr {
        Expr::Int(value, _) => (value.to_string(), 8),
        Expr::Bool(value, _) => (value.to_string(), 8),
        Expr::Str(value, _) => (format!("{value:?}"), 8),
        Expr::Ident(name, _) => (name.clone(), 8),
        Expr::Unary { op, expr, .. } => match op {
            AstUnaryOp::Neg => {
                let inner = format_ast_expr(expr, 6);
                (format!("-{inner}"), 6)
            }
            AstUnaryOp::Not => {
                let inner = format_ast_expr(expr, 6);
                (format!("not {inner}"), 6)
            }
        },
        Expr::Binary { op, lhs, rhs, .. } => {
            let (p, symbol) = ast_binop_parts(op);
            let left = format_ast_expr(lhs, p);
            let right_prec = if matches!(op, AstBinOp::Sub | AstBinOp::Div | AstBinOp::Mod) {
                p
            } else {
                p.saturating_add(1)
            };
            let right = format_ast_expr(rhs, right_prec);
            (format!("{left} {symbol} {right}"), p)
        }
        Expr::Call(call) => {
            let args: Vec<String> = call
                .args
                .iter()
                .map(|arg| format_ast_expr(arg, 0))
                .collect();
            let callee = if call.type_args.is_empty() {
                call.callee.clone()
            } else {
                let type_args: Vec<String> =
                    call.type_args.iter().map(format_ast_type_ann).collect();
                format!("{}[{}]", call.callee, type_args.join(", "))
            };
            (format!("{callee}({})", args.join(", ")), 7)
        }
        Expr::MethodCall {
            receiver,
            method,
            type_args,
            args,
            ..
        } => {
            let base = format_ast_expr(receiver, 7);
            let args: Vec<String> = args.iter().map(|arg| format_ast_expr(arg, 0)).collect();
            let method = if type_args.is_empty() {
                method.clone()
            } else {
                let type_args: Vec<String> = type_args.iter().map(format_ast_type_ann).collect();
                format!("{method}[{}]", type_args.join(", "))
            };
            (format!("{base}.{method}({})", args.join(", ")), 7)
        }
        Expr::Field { base, field, .. } => {
            let base = format_ast_expr(base, 7);
            (format!("{base}.{field}"), 7)
        }
        Expr::Index { base, index, .. } => {
            let base = format_ast_expr(base, 7);
            let index = format_ast_expr(index, 0);
            (format!("{base}[{index}]"), 7)
        }
        Expr::ListLit { items, .. } => {
            let items: Vec<String> = items.iter().map(|item| format_ast_expr(item, 0)).collect();
            (format!("[{}]", items.join(", ")), 8)
        }
        Expr::TupleLit { items, .. } => {
            let items: Vec<String> = items.iter().map(|item| format_ast_expr(item, 0)).collect();
            (format!("({})", items.join(", ")), 8)
        }
    };
    if prec < parent_prec {
        format!("({text})")
    } else {
        text
    }
}

fn always_returns(stmts: &[hir::Stmt]) -> bool {
    stmts.iter().any(stmt_returns)
}

fn stmt_returns(stmt: &hir::Stmt) -> bool {
    match stmt {
        hir::Stmt::Block { body, .. } => always_returns(body),
        hir::Stmt::Return { .. } => true,
        hir::Stmt::If {
            then_body,
            else_body: Some(else_body),
            ..
        } => always_returns(then_body) && always_returns(else_body),
        hir::Stmt::Match { arms, .. } => {
            !arms.is_empty() && arms.iter().all(|arm| always_returns(&arm.body))
        }
        _ => false,
    }
}

struct TyPatterns<'a> {
    defs: hir::TypeDefs<'a>,
}

impl PatternTypes for TyPatterns<'_> {
    type Ty = Ty;

    fn all_ctors(&self, ty: &Ty) -> Option<Vec<PatCtor>> {
        match ty {
            Ty::Bool => Some(vec![PatCtor::Bool(true), PatCtor::Bool(false)]),
            Ty::Tuple(elems) => Some(vec![PatCtor::Tuple(elems.len())]),
            Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) | Ty::Generic(_, _) => {
                self.defs.variants(ty).map(|variants| {
                    variants
                        .into_iter()
                        .enumerate()
                        .map(|(index, _)| PatCtor::Enum(index as u32))
                        .collect()
                })
            }
            _ => None,
        }
    }

    fn field_types(&self, ctor: &PatCtor, ty: &Ty) -> Vec<Ty> {
        match ctor {
            PatCtor::Tuple(arity) => match ty {
                Ty::Tuple(elems) => elems.clone(),
                _ => vec![Ty::Int; *arity],
            },
            PatCtor::Enum(index) => self
                .defs
                .variants(ty)
                .and_then(|variants| {
                    variants
                        .get(*index as usize)
                        .map(|(_, fields)| fields.clone())
                })
                .unwrap_or_default(),
            _ => Vec::new(),
        }
    }
}

#[derive(Clone)]
enum TupleMatchLiteral {
    Int(i64),
    Bool(bool),
    Str(String),
}

#[derive(Clone)]
enum TupleMatchTest {
    Literal {
        path: Vec<usize>,
        literal: TupleMatchLiteral,
        span: Span,
    },
    Variant {
        path: Vec<usize>,
        variant: u32,
        span: Span,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BindingStep {
    Tuple(usize),
    Field(usize),
}

#[derive(Clone)]
struct RawBindingEntry {
    location: Vec<BindingStep>,
    binding: Option<(String, Span)>,
    ty: Ty,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RawTargetKind {
    Direct,
    EnumSlot,
}

#[derive(Clone)]
struct RawPatternTarget {
    path: Vec<usize>,
    binding: Option<(String, Span)>,
    ty: Ty,
    kind: RawTargetKind,
}

#[derive(Clone)]
struct EnumTupleEntry {
    path: Vec<usize>,
    binding: Option<(String, Span)>,
    ty: Ty,
}

#[derive(Clone)]
enum EnumFieldRecipe {
    Bind {
        binding: Option<(String, Span)>,
        ty: Ty,
    },
    Tuple {
        entries: Vec<EnumTupleEntry>,
        ty: Ty,
    },
}

impl EnumFieldRecipe {
    fn ty(&self) -> &Ty {
        match self {
            EnumFieldRecipe::Bind { ty, .. } | EnumFieldRecipe::Tuple { ty, .. } => ty,
        }
    }
}

#[derive(Clone)]
struct EnumVariantRecipe {
    variant: u32,
    fields: Vec<EnumFieldRecipe>,
}

#[derive(Clone)]
struct EnumSlotPlan {
    path: Vec<usize>,
    ty: Ty,
    span: Span,
    variants: Vec<EnumVariantRecipe>,
}

struct PlannedPattern {
    pats: Vec<Pat>,
    tests: Vec<Vec<TupleMatchTest>>,
    targets: Vec<RawPatternTarget>,
    bindings: Vec<RawBindingEntry>,
    enum_slots: Vec<EnumSlotPlan>,
}

struct PlannedTupleTarget {
    path: Vec<usize>,
    binding: Option<(String, Span, bool)>,
    ty: Ty,
    enum_slot: bool,
}

struct TupleMatchArmPlan {
    pats: Vec<Pat>,
    targets: Vec<PlannedTupleTarget>,
    tests: Vec<Vec<TupleMatchTest>>,
    enum_slots: Vec<EnumSlotPlan>,
    duplicate_names: HashSet<String>,
}

fn pattern_contains_or(pattern: &ast::Pattern) -> bool {
    match pattern {
        ast::Pattern::Or { .. } => true,
        ast::Pattern::Tuple { elems, .. } => elems.iter().any(pattern_contains_or),
        _ => false,
    }
}

fn collect_or_patterns<'a>(pattern: &'a ast::Pattern, out: &mut Vec<&'a ast::Pattern>) {
    if let ast::Pattern::Or { alternatives, .. } = pattern {
        for alternative in alternatives {
            collect_or_patterns(alternative, out);
        }
    } else {
        out.push(pattern);
    }
}

fn enum_named_bindings(plan: &EnumArmPlan) -> Vec<(usize, Vec<usize>, String, Ty)> {
    let mut out = Vec::new();
    for (field_index, entries) in plan.fields.iter().enumerate() {
        for entry in entries {
            if let Some((name, _)) = &entry.binding {
                out.push((
                    field_index,
                    entry.path.clone(),
                    name.clone(),
                    entry.ty.clone(),
                ));
            }
        }
    }
    out
}

struct EnumBindingEntry {
    path: Vec<usize>,
    binding: Option<(String, Span)>,
    ty: Ty,
    hidden: bool,
}

struct EnumArmPlan {
    fields: Vec<Vec<EnumBindingEntry>>,
}

struct TupleGuardParts {
    locals: Vec<LocalId>,
    src: LocalId,
    prep: Vec<hir::Stmt>,
    cond: hir::Expr,
}

struct LoweredTupleArm {
    condition: Option<hir::Expr>,
    then_body: Vec<hir::Stmt>,
    guard: Option<TupleGuardParts>,
}

fn combine_bool_tests(tests: Vec<hir::Expr>, op: BinOp, span: Span) -> Option<hir::Expr> {
    let mut iter = tests.into_iter();
    let first = iter.next()?;
    Some(iter.fold(first, |lhs, rhs| hir::Expr {
        kind: hir::ExprKind::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        },
        ty: Ty::Bool,
        span,
    }))
}

fn build_tuple_match_condition(
    alternatives: &[Vec<TupleMatchTest>],
    hidden: &hir::Expr,
    scrutinee_ty: &Ty,
    span: Span,
) -> Option<hir::Expr> {
    if alternatives.is_empty() || alternatives.iter().any(|group| group.is_empty()) {
        return None;
    }
    let mut conditions = Vec::with_capacity(alternatives.len());
    for group in alternatives {
        let mut tests = Vec::with_capacity(group.len());
        for test in group {
            tests.push(match test {
                TupleMatchTest::Literal {
                    path,
                    literal,
                    span: test_span,
                } => {
                    let lhs = tuple_match_field_expr(hidden, scrutinee_ty, path, *test_span);
                    let rhs = match literal {
                        TupleMatchLiteral::Int(value) => hir::Expr {
                            kind: hir::ExprKind::Int(*value),
                            ty: Ty::Int,
                            span: *test_span,
                        },
                        TupleMatchLiteral::Bool(value) => hir::Expr {
                            kind: hir::ExprKind::Bool(*value),
                            ty: Ty::Bool,
                            span: *test_span,
                        },
                        TupleMatchLiteral::Str(value) => hir::Expr {
                            kind: hir::ExprKind::Str(value.clone()),
                            ty: Ty::Str,
                            span: *test_span,
                        },
                    };
                    hir::Expr {
                        kind: hir::ExprKind::Binary {
                            op: BinOp::Eq,
                            lhs: Box::new(lhs),
                            rhs: Box::new(rhs),
                        },
                        ty: Ty::Bool,
                        span: *test_span,
                    }
                }
                TupleMatchTest::Variant {
                    path,
                    variant,
                    span: test_span,
                } => {
                    let value = tuple_match_field_expr(hidden, scrutinee_ty, path, *test_span);
                    hir::Expr {
                        kind: hir::ExprKind::IsVariant {
                            value: Box::new(value),
                            variant: *variant,
                        },
                        ty: Ty::Bool,
                        span: *test_span,
                    }
                }
            });
        }
        conditions.push(combine_bool_tests(tests, BinOp::And, span).expect("non-empty group"));
    }
    combine_bool_tests(conditions, BinOp::Or, span)
}

fn tuple_match_field_expr(base: &hir::Expr, ty: &Ty, path: &[usize], span: Span) -> hir::Expr {
    let mut current = base.clone();
    let mut current_ty = ty.clone();
    for &index in path {
        let elem_ty = match &current_ty {
            Ty::Tuple(elems) => elems.get(index).cloned().unwrap_or(Ty::Int),
            _ => Ty::Int,
        };
        current = hir::Expr {
            kind: hir::ExprKind::Field {
                base: Box::new(current),
                field: index,
            },
            ty: elem_ty.clone(),
            span,
        };
        current_ty = elem_ty;
    }
    current
}

fn tuple_location(path: &[usize]) -> Vec<BindingStep> {
    path.iter()
        .map(|&index| BindingStep::Tuple(index))
        .collect()
}

fn wildcard_pattern(path: &[usize], expected: &Ty) -> PlannedPattern {
    PlannedPattern {
        pats: vec![Pat::Wild],
        tests: vec![vec![]],
        targets: vec![RawPatternTarget {
            path: path.to_vec(),
            binding: None,
            ty: expected.clone(),
            kind: RawTargetKind::Direct,
        }],
        bindings: vec![RawBindingEntry {
            location: tuple_location(path),
            binding: None,
            ty: expected.clone(),
        }],
        enum_slots: Vec::new(),
    }
}

fn raw_bindings_compatible(a: &[RawBindingEntry], b: &[RawBindingEntry]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b.iter()).all(|(left, right)| {
            left.location == right.location
                && left.ty == right.ty
                && match (&left.binding, &right.binding) {
                    (None, None) => true,
                    (Some((left_name, _)), Some((right_name, _))) => left_name == right_name,
                    _ => false,
                }
        })
}

fn merge_enum_slots(acc: &mut Vec<EnumSlotPlan>, incoming: &[EnumSlotPlan]) {
    for slot in incoming {
        if let Some(existing) = acc.iter_mut().find(|item| item.path == slot.path) {
            for variant in &slot.variants {
                if !existing
                    .variants
                    .iter()
                    .any(|item| item.variant == variant.variant)
                {
                    existing.variants.push(variant.clone());
                }
            }
        } else {
            acc.push(slot.clone());
        }
    }
}

fn render_pattern_witness(pat: &Pat, ty: &Ty, defs: hir::TypeDefs<'_>) -> String {
    match pat {
        Pat::Wild => "_".to_string(),
        Pat::Ctor(PatCtor::Tuple(_), subs) => {
            let elem_tys = match ty {
                Ty::Tuple(elems) => elems.as_slice(),
                _ => &[],
            };
            let parts: Vec<String> = subs
                .iter()
                .enumerate()
                .map(|(index, sub)| {
                    let sub_ty = elem_tys.get(index).unwrap_or(&Ty::Int);
                    render_pattern_witness(sub, sub_ty, defs)
                })
                .collect();
            format!("({})", parts.join(", "))
        }
        Pat::Ctor(PatCtor::Bool(value), _) => if *value { "True" } else { "False" }.to_string(),
        Pat::Ctor(PatCtor::Int(value), _) => value.to_string(),
        Pat::Ctor(PatCtor::Str(value), _) => format!("{value:?}"),
        Pat::Ctor(PatCtor::Enum(index), subs) => {
            let Some(variants) = defs.variants(ty) else {
                return format!("variant#{index}");
            };
            let Some((name, field_tys)) = variants.get(*index as usize) else {
                return format!("variant#{index}");
            };
            let qualified = match ty {
                Ty::Enum(enum_name) | Ty::Generic(enum_name, _) => {
                    format!("{enum_name}.{name}")
                }
                _ => name.clone(),
            };
            if subs.is_empty() && field_tys.is_empty() {
                qualified
            } else {
                let parts: Vec<String> = subs
                    .iter()
                    .enumerate()
                    .map(|(field_index, sub)| {
                        let sub_ty = field_tys.get(field_index).unwrap_or(&Ty::Int);
                        render_pattern_witness(sub, sub_ty, defs)
                    })
                    .collect();
                format!("{qualified}({})", parts.join(", "))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use crate::parser;

    fn resolve_str(source: &str) -> Result<hir::Program, Vec<Diagnostic>> {
        let tokens = lexer::lex(source).unwrap_or_else(|e| panic!("lex failed: {e:?}"));
        let program = parser::parse(&tokens).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
        resolve(&program, &["<test>".to_string()])
    }

    fn option_str_type(depth: usize) -> String {
        format!("{}Str{}", "Option[".repeat(depth), "]".repeat(depth))
    }

    fn resolve_alias_modules(
        app: &str,
        util: &str,
        alias: &str,
    ) -> Result<hir::Program, Vec<Diagnostic>> {
        let parse_source = |source: &str, source_id: u32| {
            let tokens = lexer::lex_with_source(source, source_id)
                .unwrap_or_else(|e| panic!("lex failed: {e:?}"));
            parser::parse(&tokens).unwrap_or_else(|e| panic!("parse failed: {e:?}"))
        };
        let modules = vec![
            ModuleInput {
                name: "app".to_string(),
                source: 0,
                is_entry: true,
                program: parse_source(app, 0),
                imports: vec![ModuleImport {
                    module: "util".to_string(),
                    alias: Some(alias.to_string()),
                    visible: false,
                    span: Span::with_source(0, 1, 1),
                }],
            },
            ModuleInput {
                name: "util".to_string(),
                source: 1,
                is_entry: false,
                program: parse_source(util, 1),
                imports: Vec::new(),
            },
        ];
        resolve_modules(&modules, &["app.octo".to_string(), "util.octo".to_string()])
    }

    fn resolve_graph(
        modules: &[(&str, bool, &str, &[(&str, bool)])],
    ) -> Result<hir::Program, Vec<Diagnostic>> {
        let sources: Vec<String> = (0..modules.len())
            .map(|index| format!("m{index}.octo"))
            .collect();
        let inputs: Vec<ModuleInput> = modules
            .iter()
            .enumerate()
            .map(|(index, (name, is_entry, source, edges))| {
                let source_id = index as u32;
                let tokens = lexer::lex_with_source(source, source_id)
                    .unwrap_or_else(|e| panic!("lex failed: {e:?}"));
                let program =
                    parser::parse(&tokens).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
                ModuleInput {
                    name: (*name).to_string(),
                    source: source_id,
                    is_entry: *is_entry,
                    program,
                    imports: edges
                        .iter()
                        .map(|(module, visible)| ModuleImport {
                            module: (*module).to_string(),
                            alias: None,
                            visible: *visible,
                            span: Span::with_source(source_id, 1, 1),
                        })
                        .collect(),
                }
            })
            .collect();
        resolve_modules(&inputs, &sources)
    }

    #[test]
    fn resolves_public_import_reexports_transitively_and_diagnoses_conflicts() {
        let base = r#"module base
pub const LIMIT: Int = 4
pub struct Bag:
    n: Int
pub def make(n: Int) -> Bag:
    return Bag(n)
pub def Bag.total(self: ref Bag) -> Int:
    return self.n + LIMIT
def secret() -> Int:
    return 99
"#;
        let mid = r#"module mid
pub import "base.octo"
pub def own(x: Int) -> Int:
    return x + LIMIT
"#;
        let top = r#"module top
pub import "mid.octo"
"#;
        let app = r#"module app
import "top.octo"
def main():
    b = make(2)
    print(b.total())
    print(own(1))
"#;
        let programs = [
            ("app", true, app, &[("top", false)][..]),
            ("top", false, top, &[("mid", true)][..]),
            ("mid", false, mid, &[("base", true)][..]),
            ("base", false, base, &[][..]),
        ];
        let hir = resolve_graph(&programs).expect("transitive public re-exports compile");
        assert!(
            hir.functions
                .iter()
                .any(|function| function.name == "Bag.total")
        );
        assert!(
            hir.constants
                .iter()
                .any(|constant| constant.name == "LIMIT")
        );

        let non_reexport = [
            ("app", true, app, &[("top", false)][..]),
            ("top", false, top, &[("mid", false)][..]),
            ("mid", false, mid, &[("base", true)][..]),
            ("base", false, base, &[][..]),
        ];
        let diags = resolve_graph(&non_reexport).unwrap_err();
        assert!(diags.iter().any(
            |diag| diag.code == Code::Name && diag.message.contains("unknown function `make`")
        ));

        let private_app = r#"module app
import "top.octo"
def main():
    print(secret())
"#;
        let private_programs = [
            ("app", true, private_app, &[("top", false)][..]),
            ("top", false, top, &[("mid", true)][..]),
            ("mid", false, mid, &[("base", true)][..]),
            ("base", false, base, &[][..]),
        ];
        let diags = resolve_graph(&private_programs).unwrap_err();
        assert!(
            diags.iter().any(|diag| diag.code == Code::Name
                && diag.message.contains("unknown function `secret`"))
        );

        let conflict = r#"module mid
pub import "base.octo"
pub def LIMIT(x: Int) -> Int:
    return x
"#;
        let conflict_programs = [
            (
                "app",
                true,
                "module app\nimport \"mid.octo\"\ndef main():\n    print(0)\n",
                &[("mid", false)][..],
            ),
            ("mid", false, conflict, &[("base", true)][..]),
            ("base", false, base, &[][..]),
        ];
        let diags = resolve_graph(&conflict_programs).unwrap_err();
        assert!(diags.iter().any(
            |diag| diag.code == Code::Import && diag.message.contains("imported name `LIMIT`")
        ));
    }

    #[test]
    fn enforces_struct_field_visibility_across_modules() {
        let base = r#"module base
pub struct Point:
    pub x: Int
    pub y: Int

pub struct Locked:
    pub x: Int
    hidden: Int

pub struct Box[T]:
    value: T

pub def make(x: Int) -> Locked:
    return Locked(x, x + 1)

pub def Locked.secret(self: ref Locked) -> Int:
    return self.hidden

pub def make_box[T](x: T) -> Box[T]:
    return Box(x)

pub def Box.get[T](self: ref Box[T]) -> T:
    return self.value.clone()
"#;
        let ok_app = r#"module app
import "base.octo"
def main():
    p = Point(1, 2)
    print(p.x + p.y)
    b = make(3)
    print(b.x)
    print(b.secret())
    g = make_box(4)
    print(g.get())
"#;
        let modules = [
            ("app", true, ok_app, &[("base", false)][..]),
            ("base", false, base, &[][..]),
        ];
        resolve_graph(&modules).expect("public fields and private-field methods compile");

        let private_access = r#"module app
import "base.octo"
def main():
    b = make(3)
    print(b.hidden)
"#;
        let modules = [
            ("app", true, private_access, &[("base", false)][..]),
            ("base", false, base, &[][..]),
        ];
        let diags = resolve_graph(&modules).unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Name
                && diag
                    .message
                    .contains("field `hidden` of struct `Locked` is private")
        }));

        let private_construct = r#"module app
import "base.octo"
def main():
    b = Locked(1, 2)
    print(b.x)
"#;
        let modules = [
            ("app", true, private_construct, &[("base", false)][..]),
            ("base", false, base, &[][..]),
        ];
        let diags = resolve_graph(&modules).unwrap_err();
        assert!(diags.iter().any(|diag| diag.code == Code::Name
            && diag.message.contains("cannot construct struct `Locked`")
            && diag.message.contains("field `hidden` is private")));

        let generic_private = r#"module app
import "base.octo"
def main():
    g = Box(1)
    print(g.value)
"#;
        let modules = [
            ("app", true, generic_private, &[("base", false)][..]),
            ("base", false, base, &[][..]),
        ];
        let diags = resolve_graph(&modules).unwrap_err();
        assert!(diags.iter().any(|diag| diag.code == Code::Name
            && diag.message.contains("cannot construct struct `Box`")
            && diag.message.contains("field `value` is private")));
    }

    #[test]
    fn resolves_qualified_module_alias_members() {
        let util = r#"module util
pub const BASE: Int = 7

pub struct Pair:
    pub a: Int
    pub b: Int

pub enum Color:
    Red
    Rgb(Int, Int, Int)

pub def Pair.make(a: Int) -> Pair:
    return Pair(a, a)

pub def Pair.total(self: Pair) -> Int:
    return self.a + self.b

pub def add(a: Int, b: Int) -> Int:
    return a + b

pub def id[T](x: T) -> T:
    return x

def secret() -> Int:
    return 1
"#;
        let app = r#"module app
import "util.octo" as u

def main():
    p = u.Pair(1, 2)
    q = u.Pair.make(3)
    print(u.BASE + u.add(p.total(), q.total()))
    print(u.id[Int](9))
    c = u.Color.Rgb(1, 2, 3)
    match c:
        case Color.Red:
            print(0)
        case Color.Rgb(r, g, b):
            print(r + g + b)
    d = u.Color.Red
    match d:
        case Color.Red:
            print(5)
        case Color.Rgb(r, g, b):
            print(r + g + b)
"#;
        let hir = resolve_alias_modules(app, util, "u").expect("alias module compiles");
        assert!(hir.functions.iter().any(|f| f.name == "add"));
        assert!(hir.functions.iter().any(|f| f.name == "Pair.make"));

        let shadow =
            "module app\nimport \"util.octo\" as u\n\ndef main():\n    u = 3\n    print(u)\n";
        resolve_alias_modules(shadow, util, "u").expect("local shadows module alias");
    }

    #[test]
    fn diagnoses_invalid_qualified_module_alias_access() {
        let util = r#"module util
pub const BASE: Int = 7

pub struct Box:
    n: Int

pub enum Color:
    Red

pub def make(n: Int) -> Box:
    return Box(n)

def secret() -> Int:
    return 1
"#;
        let cases = [
            (
                "module app\nimport \"util.octo\" as u\n\ndef main():\n    print(u.secret())\n",
                "private",
            ),
            (
                "module app\nimport \"util.octo\" as u\n\ndef main():\n    print(u.nope)\n",
                "has no member",
            ),
            (
                "module app\nimport \"util.octo\" as u\n\ndef main():\n    x = u\n    print(x)\n",
                "is not a value",
            ),
            (
                "module app\nimport \"util.octo\" as u\n\ndef main():\n    print(u.Color(1))\n",
                "must be constructed through a variant",
            ),
            (
                "module app\nimport \"util.octo\" as u\nconst u: Int = 1\n\ndef main():\n    print(u.BASE)\n",
                "conflicts with another declaration",
            ),
        ];
        for (app, message) in cases {
            let diags = resolve_alias_modules(app, util, "u").unwrap_err();
            assert!(
                diags.iter().any(|diag| diag.message.contains(message)),
                "missing diagnostic containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn lowers_hello_to_hir() {
        let hir = resolve_str("def main():\n    print(\"hello\")\n").unwrap();
        assert_eq!(hir.functions.len(), 1);
        assert_eq!(hir.functions[0].name, "main");
        assert_eq!(hir.main, 0);
    }

    #[test]
    fn lowers_typed_functions_and_recursion() {
        let hir = resolve_str(
            "def fact(n: Int) -> Int:\n    if n <= 1:\n        return 1\n    return n * fact(n - 1)\n\ndef main():\n    print(fact(5))\n",
        )
        .unwrap();
        assert_eq!(hir.functions.len(), 2);
        assert_eq!(hir.functions[0].ret_ty, Ty::Int);
        assert_eq!(hir.main, 1);
    }

    #[test]
    fn checks_generics_structs_enums_and_match() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n    y: Int\n\nenum Shape:\n    Circle(Int)\n    Empty\n\ndef main():\n    p = Point(1, 2)\n    s = Shape.Circle(p.x)\n    o: Option[Int] = Some(3)\n    match s:\n        case Shape.Circle(r):\n            print(r)\n        case Shape.Empty:\n            print(0)\n    match o:\n        case Some(v):\n            print(v)\n        case None:\n            print(0)\n",
        )
        .unwrap();
        assert_eq!(hir.structs.len(), 1);
        assert_eq!(hir.enums.len(), 1);
    }

    #[test]
    fn rejects_non_exhaustive_match_and_bad_moves_out() {
        let diags = resolve_str(
            "enum E:\n    A\n    B\n\ndef main():\n    x = E.A\n    match x:\n        case E.A:\n            print(1)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| d.code == Code::Match));

        let diags =
            resolve_str("def f(s: Str) -> Int:\n    return\n\ndef main():\n    print(f(\"x\"))\n")
                .unwrap_err();
        assert!(!diags.is_empty());
    }

    #[test]
    fn resolves_vectors_and_generic_vector_instances() {
        let hir = resolve_str(
            "def id[T](x: T) -> T:\n    return x\n\ndef main():\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    w: Vector[Int, 4] = id(v)\n    print(w.lane(0))\n",
        )
        .unwrap();
        let vector_ty = Ty::Vector(Box::new(Ty::Int), 4);
        let main = &hir.functions[hir.main as usize];
        assert_eq!(main.locals[0].ty, vector_ty);
        let instance = hir
            .functions
            .iter()
            .find(|function| function.name.starts_with("id["))
            .expect("monomorphized generic function");
        assert_eq!(instance.ret_ty, vector_ty);
        assert_eq!(instance.type_params.len(), 0);
        assert!(hir.defs().is_copy(&Ty::Vector(Box::new(Ty::Bool), 4)));
    }

    #[test]
    fn resolves_vector_index_and_rejects_invalid_targets() {
        let hir = resolve_str(
            "struct Boxed:\n    v: Vector[Int, 4]\n\ndef pick(v: Vector[Int, 4], i: Int) -> Int:\n    return v[i]\n\ndef main():\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    b: Vector[Int, 4] = Vector.splat(2)\n    c: Vector[Int, 4] = a + b\n    m: Vector[Bool, 4] = a < c\n    xs: List[Vector[Int, 4]] = [a, c]\n    box = Boxed(c)\n    print(pick(c, 2))\n    print(c[1])\n    print((a - b)[0])\n    print(m[2])\n    print(xs[1][3])\n    print(box.v[1])\n",
        )
        .unwrap();
        let pick = hir
            .functions
            .iter()
            .find(|function| function.name == "pick")
            .expect("pick function");
        assert_eq!(pick.ret_ty, Ty::Int);

        let diags = resolve_str(
            "def main():\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    a = v[True]\n    b = 1[0]\n    c = v[0][1]\n",
        )
        .unwrap_err();
        for expected in ["lane index must be Int", "cannot index value of type `Int`"] {
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == Code::Type && diag.message.contains(expected)),
                "missing `{expected}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_vector_lane_assignments_and_rejects_invalid_targets() {
        let hir = resolve_str(
            "struct Boxed:\n    v: Vector[Int, 4]\n\ndef update(v: mut ref Vector[Int, 4], i: Int):\n    v[i] = 5\n    v[i] += 2\n\ndef main():\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    m: Vector[Bool, 4] = a < a\n    xs: List[Vector[Int, 4]] = [a]\n    box = Boxed(a)\n    a[0] = 9\n    a[1] += 1\n    m[2] = True\n    xs[0][3] = 7\n    box.v[1] = 8\n    print(a[0].clone())\n    a[0], a[1] = a[1], a[0]\n    a[2], a[3] = 8, 9\n",
        )
        .unwrap();
        let main = &hir.functions[hir.main as usize];
        fn count_lane_targets(stmts: &[hir::Stmt]) -> usize {
            fn is_lane(target: &hir::Expr) -> bool {
                matches!(&target.kind, hir::ExprKind::Index { base, .. } if matches!(base.ty, Ty::Vector(_, _)))
            }
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::AssignPlace { target, .. }
                    | hir::Stmt::CompoundAssign { target, .. } => is_lane(target) as usize,
                    hir::Stmt::Swap { first, second, .. } => {
                        is_lane(first) as usize + is_lane(second) as usize
                    }
                    hir::Stmt::ParallelAssign { targets, .. } => {
                        targets.iter().filter(|target| is_lane(target)).count()
                    }
                    hir::Stmt::Block { body, .. } => count_lane_targets(body),
                    _ => 0,
                })
                .sum()
        }
        assert_eq!(count_lane_targets(&main.body), 9);

        let update = hir
            .functions
            .iter()
            .find(|function| function.name == "update")
            .expect("update function");
        assert_eq!(count_lane_targets(&update.body), 2);

        let diags = resolve_str(
            "def bad_ref(v: ref Vector[Int, 4]):\n    v[0] = 1\n\ndef main():\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    v[True] = 1\n    v[0] = True\n    v[1] += True\n    v[0], v[1] = v[1], v[0]\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Ownership && diag.message.contains("immutable reference")
        }));
        assert!(
            diags
                .iter()
                .any(|diag| diag.code == Code::Type
                    && diag.message.contains("lane index must be Int"))
        );
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("cannot assign `Bool` to target of type `Int`")
        }));
        assert!(
            diags
                .iter()
                .any(|diag| diag.code == Code::Type && diag.message.contains("operator `+=`"))
        );
        let swap_diags = resolve_str(
            "def main():\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    w: Vector[Bool, 4] = v < v\n    v[0], w[0] = w[0], v[0]\n",
        )
        .unwrap_err();
        assert!(swap_diags.iter().any(|diag| {
            diag.code == Code::Type && diag.message.contains("cannot swap values of types")
        }));
    }

    #[test]
    fn resolves_vector_print_and_rejects_non_printable_values() {
        resolve_str(
            "def main():\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    m: Vector[Bool, 4] = v < v\n    print(v)\n    print(m)\n    print(v + v)\n",
        )
        .unwrap();

        let diags = resolve_str(
            "struct P:\n    x: Int\n\ndef main():\n    print(P(1))\n    print([1, 2])\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("argument 1 of `print` must be Int, Bool, Str, or Vector")
        }));
    }

    #[test]
    fn resolves_vector_len_and_reductions_and_rejects_invalid_uses() {
        let hir = resolve_str(
            "def pick(v: Vector[Int, 4], m: Vector[Bool, 4]) -> Int:\n    a = len(v)\n    b = v.len()\n    c = m.len()\n    d = v.reduce_min()\n    e = v.reduce_max()\n    return a + b + c + d + e\n\ndef main():\n    v: Vector[Int, 4] = [3, 1, 4, 2]\n    m: Vector[Bool, 4] = v < v\n    print(len(v))\n    print(v.len())\n    print(m.len())\n    print(v.reduce_min())\n    print(v.reduce_max())\n",
        )
        .unwrap();
        let pick = hir
            .functions
            .iter()
            .find(|function| function.name == "pick")
            .expect("pick function");
        assert_eq!(pick.ret_ty, Ty::Int);

        let diags = resolve_str(
            "def main():\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    m: Vector[Bool, 4] = v < v\n    print(m.reduce_min())\n    print(m.reduce_max())\n    print(v.reduce_max(1))\n    print(v.len(1))\n    print(len(1))\n",
        )
        .unwrap_err();
        for expected in [
            "method `reduce_min` requires `Vector[Int, N]`",
            "method `reduce_max` requires `Vector[Int, N]`",
            "method `reduce_max` takes no arguments, found 1",
            "method `len` takes no arguments, found 1",
            "`len` expects a List, Str, or Vector, found `Int`",
        ] {
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == Code::Type && diag.message.contains(expected)),
                "missing `{expected}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_vector_min_max_and_reverse_and_rejects_invalid_uses() {
        let hir = resolve_str(
            "def blend(a: Vector[Int, 4], b: Vector[Int, 4], m: Vector[Bool, 4]) -> Int:\n    lo = a.min(b)\n    hi = a.max(b)\n    lo = lo.reverse()\n    hi = hi.reverse()\n    mr = m.reverse()\n    print(mr)\n    return lo.reduce_max() + hi.reduce_min()\n\ndef main():\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    b: Vector[Int, 4] = [4, 3, 2, 1]\n    m: Vector[Bool, 4] = a < b\n    print(blend(a, b, m))\n",
        )
        .unwrap();
        let blend = hir
            .functions
            .iter()
            .find(|function| function.name == "blend")
            .expect("blend function");
        assert_eq!(blend.ret_ty, Ty::Int);

        let diags = resolve_str(
            "def main():\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    m: Vector[Bool, 4] = v < v\n    w: Vector[Int, 3] = [1, 2, 3]\n    print(m.min(m))\n    print(m.max(m))\n    print(v.min(m))\n    print(v.max(w))\n    print(v.min())\n    print(v.max(v, v))\n    print(v.reverse(1))\n",
        )
        .unwrap_err();
        for expected in [
            "method `min` requires `Vector[Int, N]`",
            "method `max` requires `Vector[Int, N]`",
            "`min` argument has type `Vector[Bool, 4]`, expected `Vector[Int, 4]`",
            "`max` argument has type `Vector[Int, 3]`, expected `Vector[Int, 4]`",
            "method `min` expects 1 argument, found 0",
            "method `max` expects 1 argument, found 2",
            "method `reverse` takes no arguments, found 1",
        ] {
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == Code::Type && diag.message.contains(expected)),
                "missing `{expected}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_parallel_map_and_rejects_invalid_workers() {
        let hir = resolve_str(
            "def work(i: Int) -> Int:\n    return i + 1\n\ndef main():\n    xs: List[Int] = parallel_map(work, 3)\n    print(len(xs))\n",
        )
        .unwrap();
        let main = &hir.functions[hir.main as usize];
        assert_eq!(main.locals[0].ty, Ty::List(Box::new(Ty::Int)));
        let worker = hir
            .functions
            .iter()
            .position(|function| function.name == "work")
            .expect("worker function");
        let mut found = false;
        for stmt in &main.body {
            if let hir::Stmt::Block { body, .. } = stmt {
                for inner in body {
                    if let hir::Stmt::Assign { expr, .. } = inner
                        && let hir::ExprKind::Call { callee, args, .. } = &expr.kind
                    {
                        assert_eq!(*callee, Callee::ParallelMap(worker as FunctionId));
                        assert_eq!(args.len(), 1);
                        assert_eq!(args[0].ty, Ty::Int);
                        found = true;
                    }
                }
            }
        }
        assert!(found, "parallel_map call missing from main");

        let cases: [(&str, Code, &str); 8] = [
            (
                "def main():\n    xs: List[Int] = parallel_map(missing, 1)\n",
                Code::Name,
                "unknown worker function `missing`",
            ),
            (
                "def g[T](i: T) -> T:\n    return i\ndef main():\n    xs: List[Int] = parallel_map(g, 1)\n",
                Code::Type,
                "must not be generic",
            ),
            (
                "def bad(i: Str) -> Int:\n    return 0\ndef main():\n    xs: List[Int] = parallel_map(bad, 1)\n",
                Code::Type,
                "must have signature `(Int) -> Int`",
            ),
            (
                "def bad(i: ref Int) -> Int:\n    return 0\ndef main():\n    n = 0\n    xs: List[Int] = parallel_map(bad, n)\n",
                Code::Type,
                "must have signature `(Int) -> Int`",
            ),
            (
                "extern \"C\":\n    def ext(i: Int) -> Int\ndef main():\n    xs: List[Int] = parallel_map(ext, 1)\n",
                Code::Type,
                "must be an octo function, not an extern",
            ),
            (
                "def work(i: Int) -> Int:\n    return i\ndef main():\n    work = 1\n    xs: List[Int] = parallel_map(work, 1)\n",
                Code::Type,
                "must be a top-level function, not a local",
            ),
            (
                "def work(i: Int) -> Int:\n    return i\ndef main():\n    xs: List[Int] = parallel_map(work, True)\n",
                Code::Type,
                "count must be Int",
            ),
            (
                "def work(i: Int) -> Int:\n    return i\ndef main():\n    xs: List[Int] = parallel_map(work)\n",
                Code::Type,
                "expects 2 or 3 arguments, found 1",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
        let diags = resolve_str(
            "def parallel_map(i: Int) -> Int:\n    return i\ndef main():\n    return\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|diag| diag.code == Code::Name && diag.message.contains("reserved")),
            "reserved parallel_map not diagnosed: {diags:?}"
        );
    }

    #[test]
    fn resolves_parallel_map_context_and_rejects_invalid_workers() {
        let hir = resolve_str(
            "def scale(i: Int, factor: Int) -> Int:\n    return i * factor\n\ndef main():\n    xs: List[Int] = parallel_map(scale, 3, 10)\n    print(len(xs))\n",
        )
        .unwrap();
        let scale = hir
            .functions
            .iter()
            .position(|function| function.name == "scale")
            .expect("worker function");
        let main = hir
            .functions
            .iter()
            .find(|function| function.name == "main")
            .expect("main function");
        let mut found = false;
        for stmt in &main.body {
            if let hir::Stmt::Block { body, .. } = stmt {
                for inner in body {
                    if let hir::Stmt::Assign { expr, .. } = inner
                        && let hir::ExprKind::Call { callee, args, .. } = &expr.kind
                    {
                        assert_eq!(*callee, Callee::ParallelMap(scale as FunctionId));
                        assert_eq!(args.len(), 2);
                        assert_eq!(args[0].ty, Ty::Int);
                        assert_eq!(args[1].ty, Ty::Int);
                        found = true;
                    }
                }
            }
        }
        assert!(found, "parallel_map context call missing from main");

        let cases: [(&str, Code, &str); 6] = [
            (
                "def one(i: Int) -> Int:\n    return i\ndef main():\n    xs: List[Int] = parallel_map(one, 2, 3)\n",
                Code::Type,
                "must have signature `(Int, Int) -> Int`",
            ),
            (
                "def two(i: Int, factor: Int) -> Int:\n    return i * factor\ndef main():\n    xs: List[Int] = parallel_map(two, 2)\n",
                Code::Type,
                "must have signature `(Int) -> Int`",
            ),
            (
                "def bad(i: Int, factor: ref Int) -> Int:\n    return i\ndef main():\n    n = 2\n    xs: List[Int] = parallel_map(bad, 1, n)\n",
                Code::Type,
                "must have signature `(Int, Int) -> Int`",
            ),
            (
                "def two(i: Int, factor: Int) -> Int:\n    return i * factor\ndef main():\n    xs: List[Int] = parallel_map(two, 1, True)\n",
                Code::Type,
                "context must be Int, found `Bool`",
            ),
            (
                "def two(i: Int, factor: Int) -> Int:\n    return i * factor\ndef main():\n    xs: List[Int] = parallel_map(two)\n",
                Code::Type,
                "expects 2 or 3 arguments, found 1",
            ),
            (
                "def two(i: Int, factor: Int) -> Int:\n    return i * factor\ndef main():\n    xs: List[Int] = parallel_map(two, 1, 2, 3)\n",
                Code::Type,
                "expects 2 or 3 arguments, found 4",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn rejects_recursive_types() {
        let diags =
            resolve_str("struct Node:\n    next: Option[Node]\n\ndef main():\n    return\n")
                .unwrap_err();
        assert!(diags.iter().any(|d| d.message.contains("recursive type")));
    }

    #[test]
    fn resolves_contracts_invariants_asserts_and_tests() {
        let hir = resolve_str(
            "def inc(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 1\n    while x < 0:\n        invariant x <= 0\n        x = x + 1\n    assert x >= 0\n    return x + 1\n\ntest \"inc works\":\n    assert inc(1) == 2\n",
        )
        .unwrap();
        let f = &hir.functions[0];
        assert_eq!(f.requires.len(), 1);
        assert_eq!(f.requires[0].text, "x >= 0");
        assert_eq!(f.ensures.len(), 1);
        assert_eq!(f.ensures[0].text, "result == x + 1");
        assert!(f.result_local.is_some());
        assert_eq!(hir.tests.len(), 1);
        assert_eq!(hir.tests[0].name, "inc works");
        assert_eq!(
            hir.functions[hir.tests[0].function as usize].name,
            "__octo_test_0"
        );
    }

    #[test]
    fn rejects_non_bool_contracts_and_result_outside_int_ensures() {
        let diags = resolve_str(
            "def f(x: Int) -> Int:\n    requires x + 1\n    return x\n\ndef main():\n    print(f(1))\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("must be Bool"))
        );

        let diags = resolve_str(
            "def f(s: Str) -> Str:\n    ensures result == s\n    return s\n\ndef main():\n    print(f(\"a\"))\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("`result` is only available"))
        );

        let diags = resolve_str(
            "def main():\n    return\n\ntest \"a\":\n    assert True\n\ntest \"a\":\n    assert True\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("duplicate test name"))
        );
    }

    #[test]
    fn resolves_exports_and_allows_export_only_files() {
        let hir = resolve_str(
            "export \"C\" def add(a: Int, b: Int) -> Int:\n    return a + b\nexport \"C\" def greet(name: Str) -> Str:\n    return name\nexport \"C\" def notify():\n    return\n",
        )
        .unwrap();
        assert_eq!(hir.functions[0].export_abi.as_deref(), Some("C"));
        assert_eq!(hir.functions[1].export_abi.as_deref(), Some("C"));
        assert_eq!(hir.functions[2].export_abi.as_deref(), Some("C"));
        // Export-only files receive a synthetic main; it is not exportable.
        let main = hir
            .functions
            .iter()
            .find(|function| function.name == "main")
            .expect("synthetic main");
        assert!(main.export_abi.is_none());
    }

    #[test]
    fn rejects_unsupported_exports() {
        let diags =
            resolve_str("export \"System\" def f(x: Int) -> Int:\n    return x\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported export ABI"))
        );
        let diags = resolve_str("export \"C\" def main():\n    print(0)\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("`main` cannot be exported"))
        );
        let diags =
            resolve_str("export \"C\" def octo_add(a: Int, b: Int) -> Int:\n    return a + b\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("reserved `octo_` prefix"))
        );
        let diags = resolve_str(
            "struct Label:\n    xs: List[Str]\n\nexport \"C\" def bad(x: ref Int) -> List[Label]:\n    return []\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("cannot be a reference"))
        );
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("not supported by the C ABI"))
        );
        let diags = resolve_str(
            "struct Label:\n    xs: List[Str]\n\nexport \"C\" def bad(xs: List[Label]) -> Int:\n    return 0\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
        );
    }

    #[test]
    fn resolves_c_abi_string_lists() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_strs(xs: List[Str]) -> List[Str]\n\nexport \"C\" def give_strs(xs: List[Str]) -> List[Str]:\n    return xs\n",
        )
        .unwrap();
        assert_eq!(hir.externs[0].params, vec![Ty::List(Box::new(Ty::Str))]);
        assert_eq!(hir.externs[0].ret_ty, Ty::List(Box::new(Ty::Str)));
        let param_id = hir.functions[0].params[0];
        assert_eq!(
            hir.functions[0].locals[param_id as usize].ty,
            Ty::List(Box::new(Ty::Str))
        );
        assert_eq!(hir.functions[0].ret_ty, Ty::List(Box::new(Ty::Str)));
        let diags = resolve_str("export \"Rust\" def bad(xs: List[Str]) -> Int:\n    return 0\n")
            .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported Rust ABI type"))
        );
    }

    #[test]
    fn resolves_c_abi_nested_lists() {
        let hir = resolve_str(
            "extern \"C\":\n    def nested(xs: List[List[Int]]) -> List[List[Str]]\n    def deep(ys: List[List[List[Bool]]]) -> Int\n\nexport \"C\" def give_nested(xs: List[List[Int]]) -> List[List[Int]]:\n    return xs\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Int))))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::List(Box::new(Ty::List(Box::new(Ty::Str))))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::List(Box::new(
                Ty::Bool
            ))))))]
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::List(Box::new(Ty::List(Box::new(Ty::Int))))
        );
        let diags =
            resolve_str("export \"Rust\" def bad(xs: List[List[Int]]) -> Int:\n    return 0\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported Rust ABI type"))
        );
        let diags = resolve_str(
            "struct Label:\n    xs: List[Str]\n\nstruct Bad:\n    xs: List[Label]\n\nextern \"C\":\n    def bad(xs: List[Label]) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
        );
    }

    #[test]
    fn resolves_c_abi_scalar_options() {
        let hir = resolve_str(
            "extern \"C\":\n    def opt_inc(x: Option[Int]) -> Option[Int]\n    def opt_flag(x: Option[Bool]) -> Option[Bool]\n    def opt_str(x: Option[Str]) -> Option[Str]\n    def opt_list(x: Option[List[Int]]) -> Option[List[Str]]\n\nexport \"C\" def give_opt(x: Option[Int]) -> Option[Int]:\n    return x\n",
        )
        .unwrap();
        assert_eq!(hir.externs[0].params, vec![Ty::Option(Box::new(Ty::Int))]);
        assert_eq!(hir.externs[0].ret_ty, Ty::Option(Box::new(Ty::Int)));
        assert_eq!(hir.externs[1].params, vec![Ty::Option(Box::new(Ty::Bool))]);
        assert_eq!(hir.externs[1].ret_ty, Ty::Option(Box::new(Ty::Bool)));
        assert_eq!(hir.externs[2].params, vec![Ty::Option(Box::new(Ty::Str))]);
        assert_eq!(hir.externs[2].ret_ty, Ty::Option(Box::new(Ty::Str)));
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Int))))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::Option(Box::new(Ty::List(Box::new(Ty::Str))))
        );
        assert_eq!(hir.functions[0].ret_ty, Ty::Option(Box::new(Ty::Int)));
        let too_deep = option_str_type(64);
        for bad in [
            format!(
                "extern \"C\":\n    def bad(x: {too_deep}) -> Int\n\ndef main():\n    print(0)\n"
            ),
            format!(
                "extern \"C\":\n    def bad(x: List[{too_deep}]) -> Int\n\ndef main():\n    print(0)\n"
            ),
        ] {
            let diags = resolve_str(&bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
            );
        }
        let diags = resolve_str("export \"Rust\" def bad(x: Option[Int]) -> Int:\n    return 0\n")
            .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported Rust ABI type"))
        );
    }

    #[test]
    fn resolves_c_abi_nested_scalar_options() {
        let hir = resolve_str(
            "extern \"C\":\n    def opt2_inc(x: Option[Option[Int]]) -> Option[Option[Int]]\n    def opt2_flag(x: Option[Option[Bool]]) -> Option[Option[Bool]]\n    def opt2_rows(xs: List[Option[Option[Int]]]) -> List[Option[Option[Int]]]\n    def opt2_flags(xs: List[Option[Option[Bool]]]) -> List[Option[Option[Bool]]]\n    def opt3_inc(x: Option[Option[Option[Int]]]) -> Option[Option[Option[Int]]]\n    def opt3_flag(x: Option[Option[Option[Bool]]]) -> Option[Option[Option[Bool]]]\n    def opt3_rows(xs: List[Option[Option[Option[Int]]]]) -> List[Option[Option[Option[Int]]]]\n    def opt4_inc(x: Option[Option[Option[Option[Int]]]]) -> Option[Option[Option[Option[Int]]]]\n    def opt4_flag(x: Option[Option[Option[Option[Bool]]]]) -> Option[Option[Option[Option[Bool]]]]\n    def opt4_rows(xs: List[Option[Option[Option[Option[Int]]]]]) -> List[Option[Option[Option[Option[Int]]]]]\n    def opt5_inc(x: Option[Option[Option[Option[Option[Int]]]]]) -> Option[Option[Option[Option[Option[Int]]]]]\n    def opt5_rows(xs: List[Option[Option[Option[Option[Option[Bool]]]]]]) -> List[Option[Option[Option[Option[Option[Bool]]]]]]\n\nexport \"C\" def give_opt2(x: Option[Option[Int]]) -> Option[Option[Bool]]:\n    return Some(Some(True))\n\nexport \"C\" def give_opt2_rows(xs: List[Option[Option[Int]]]) -> List[Option[Option[Bool]]]:\n    return [Some(Some(True))]\n\nexport \"C\" def give_opt3(x: Option[Option[Option[Int]]]) -> Option[Option[Option[Bool]]]:\n    return Some(Some(Some(True)))\n\nexport \"C\" def give_opt4(x: Option[Option[Option[Option[Int]]]]) -> Option[Option[Option[Option[Bool]]]]:\n    return Some(Some(Some(Some(True))))\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Option(Box::new(Ty::Option(Box::new(Ty::Int))))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Option(Box::new(Ty::Option(Box::new(Ty::Int))))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Option(Box::new(Ty::Option(Box::new(Ty::Bool))))]
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Option(Box::new(Ty::Option(Box::new(Ty::Bool))))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(
                Box::new(Ty::Int)
            )))))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Bool
            ))))))
        );
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Bool
            ))))))
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Option(Box::new(Ty::Option(Box::new(Ty::Option(
                Box::new(Ty::Int)
            )))))]
        );
        assert_eq!(
            hir.externs[5].ret_ty,
            Ty::Option(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Bool
            ))))))
        );
        let opt3_int = Ty::Option(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
            Ty::Int,
        ))))));
        assert_eq!(hir.externs[6].params, vec![Ty::List(Box::new(opt3_int))]);
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::Option(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Bool
            ))))))
        );
        let opt4_int = Ty::Option(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
            Ty::Option(Box::new(Ty::Int)),
        ))))));
        assert_eq!(hir.externs[7].params, vec![opt4_int.clone()]);
        assert_eq!(hir.externs[8].ret_ty, hir.externs[8].params[0]);
        assert_eq!(
            hir.externs[9].params,
            vec![Ty::List(Box::new(opt4_int.clone()))]
        );
        let opt5_int = Ty::Option(Box::new(opt4_int));
        assert_eq!(hir.externs[10].params, vec![opt5_int.clone()]);
        assert_eq!(hir.externs[10].ret_ty, opt5_int);
        assert_eq!(
            hir.externs[11].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Option(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                    Ty::Bool
                ))))))
            ))))))
        );
        assert_eq!(
            hir.functions[3].ret_ty,
            Ty::Option(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Option(Box::new(Ty::Bool))
            ))))))
        );
        let too_deep = option_str_type(64);
        for bad in [
            format!(
                "extern \"C\":\n    def bad(x: {too_deep}) -> Int\n\ndef main():\n    print(0)\n"
            ),
            format!(
                "extern \"C\":\n    def bad(x: List[{too_deep}]) -> Int\n\ndef main():\n    print(0)\n"
            ),
        ] {
            let diags = resolve_str(&bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_results() {
        let hir = resolve_str(
            "extern \"C\":\n    def res_inc(x: Result[Int, Int]) -> Result[Int, Int]\n    def res_not(x: Result[Bool, Bool]) -> Result[Bool, Bool]\n\nexport \"C\" def give_res(x: Result[Int, Bool]) -> Result[Int, Bool]:\n    return x\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Result(Box::new(Ty::Int), Box::new(Ty::Int))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Result(Box::new(Ty::Int), Box::new(Ty::Int))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Result(Box::new(Ty::Bool), Box::new(Ty::Bool))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::Result(Box::new(Ty::Bool), Box::new(Ty::Bool))
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Result(Box::new(Ty::Int), Box::new(Ty::Bool))
        );
        for bad in [
            "extern \"C\":\n    def bad(x: Result[Str, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Result[List[Int], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
            );
        }
        let diags =
            resolve_str("export \"Rust\" def bad(x: Result[Int, Int]) -> Int:\n    return 0\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported Rust ABI type"))
        );
    }

    #[test]
    fn resolves_c_abi_mixed_string_results() {
        let hir = resolve_str(
            "extern \"C\":\n    def inc(x: Result[Int, Str]) -> Result[Bool, Str]\n    def flip(x: Result[Str, Bool]) -> Result[Str, Int]\n    def rows_is(xs: List[Result[Int, Str]]) -> List[Result[Int, Str]]\n    def rows_sb(xs: List[List[Result[Str, Bool]]]) -> List[List[Result[Str, Bool]]]\n    def opt_mix(x: Option[Result[Int, Str]]) -> Option[Result[Int, Str]]\n    def opt_mix_rows(xs: List[Option[Result[Str, Bool]]]) -> List[Option[Result[Str, Bool]]]\n    def nested_mix(x: Result[Option[Result[Int, Str]], Option[Result[Int, Str]]]) -> Result[Option[Result[Int, Str]], Option[Result[Int, Str]]]\n\nexport \"C\" def give_int_str(x: Result[Int, Str]) -> Result[Int, Str]:\n    return x\n\nexport \"C\" def give_str_bool(x: Result[Str, Bool]) -> Result[Str, Bool]:\n    return x\n\nexport \"C\" def give_rows(xs: List[Result[Str, Int]]) -> List[Result[Str, Int]]:\n    return xs\n\nexport \"C\" def give_opt_mix(x: Option[Result[Str, Int]]) -> Option[Result[Str, Int]]:\n    return x\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Result(Box::new(Ty::Int), Box::new(Ty::Str))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Result(Box::new(Ty::Bool), Box::new(Ty::Str))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Result(Box::new(Ty::Str), Box::new(Ty::Bool))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::Result(Box::new(Ty::Str), Box::new(Ty::Int))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(Ty::Str)
            )))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::List(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Bool)
            )))))
        );
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::List(Box::new(Ty::Result(Box::new(Ty::Str), Box::new(Ty::Int))))
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(Ty::Str)
            )))]
        );
        assert_eq!(
            hir.externs[5].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Bool)
            )))))
        );
        assert_eq!(
            hir.functions[3].ret_ty,
            Ty::Option(Box::new(Ty::Result(Box::new(Ty::Str), Box::new(Ty::Int))))
        );
        let nested_mix = Ty::Result(
            Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(Ty::Str),
            )))),
            Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(Ty::Str),
            )))),
        );
        assert_eq!(hir.externs[6].params, vec![nested_mix.clone()]);
        assert_eq!(hir.externs[6].ret_ty, nested_mix);
        for bad in [
            "extern \"C\":\n    def bad(x: Result[Str, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: List[Result[Str, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
            );
        }
    }

    #[test]
    fn resolves_c_abi_string_results() {
        let hir = resolve_str(
            "extern \"C\":\n    def res_echo(x: Result[Str, Str]) -> Result[Str, Str]\n    def opt_res(x: Option[Result[Str, Str]]) -> Option[Result[Str, Str]]\n    def opt_res_rows(xs: List[Option[Result[Str, Str]]]) -> List[Option[Result[Str, Str]]]\n    def opt_opt_str(x: Option[Option[Str]]) -> Option[Option[Str]]\n    def opt_opt_str_rows(xs: List[Option[Option[Str]]]) -> List[Option[Option[Str]]]\n    def opt_opt_str3(x: Option[Option[Option[Str]]]) -> Option[Option[Option[Str]]]\n    def opt_opt_str3_rows(xs: List[Option[Option[Option[Str]]]]) -> List[Option[Option[Option[Str]]]]\n    def opt_opt_str4(x: Option[Option[Option[Option[Str]]]]) -> Option[Option[Option[Option[Str]]]]\n    def opt_opt_str4_rows(xs: List[Option[Option[Option[Option[Str]]]]]) -> List[Option[Option[Option[Option[Str]]]]]\n\nexport \"C\" def give_res(x: Result[Str, Str]) -> Result[Str, Str]:\n    return x\n\nexport \"C\" def give_opt_res(x: Option[Result[Str, Str]]) -> Option[Result[Str, Str]]:\n    return x\n\nexport \"C\" def give_opt_res_rows(xs: List[Option[Result[Str, Str]]]) -> List[Option[Result[Str, Str]]]:\n    return xs\n\nexport \"C\" def give_opt_opt_str(x: Option[Option[Str]]) -> Option[Option[Str]]:\n    return x\n\nexport \"C\" def give_opt_opt_str_rows(xs: List[Option[Option[Str]]]) -> List[Option[Option[Str]]]:\n    return xs\n\nexport \"C\" def give_opt_opt_str3(x: Option[Option[Option[Str]]]) -> Option[Option[Option[Str]]]:\n    return x\n\nexport \"C\" def give_opt_opt_str3_rows(xs: List[Option[Option[Option[Str]]]]) -> List[Option[Option[Option[Str]]]]:\n    return xs\n\nexport \"C\" def give_opt_opt_str4(x: Option[Option[Option[Option[Str]]]]) -> Option[Option[Option[Option[Str]]]]:\n    return x\n\nexport \"C\" def give_opt_opt_str4_rows(xs: List[Option[Option[Option[Option[Str]]]]]) -> List[Option[Option[Option[Option[Str]]]]]:\n    return xs\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Str)
            )))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Str)
            )))))
        );
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::Option(Box::new(Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str))))
        );
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Str)
            )))))
        );
        let opt_opt_str = Ty::Option(Box::new(Ty::Option(Box::new(Ty::Str))));
        assert_eq!(hir.externs[3].params, vec![opt_opt_str.clone()]);
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(opt_opt_str.clone()))]
        );
        assert_eq!(
            hir.externs[4].ret_ty,
            Ty::List(Box::new(opt_opt_str.clone()))
        );
        assert_eq!(hir.functions[3].ret_ty, opt_opt_str);
        assert_eq!(
            hir.functions[4].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Str
            ))))))
        );
        let opt_opt_str3 = Ty::Option(Box::new(opt_opt_str.clone()));
        assert_eq!(hir.externs[5].params, vec![opt_opt_str3.clone()]);
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::List(Box::new(opt_opt_str3.clone()))]
        );
        assert_eq!(
            hir.externs[6].ret_ty,
            Ty::List(Box::new(opt_opt_str3.clone()))
        );
        assert_eq!(hir.functions[5].ret_ty, opt_opt_str3);
        assert_eq!(
            hir.functions[6].ret_ty,
            Ty::List(Box::new(opt_opt_str3.clone()))
        );
        let opt_opt_str4 = Ty::Option(Box::new(opt_opt_str3));
        assert_eq!(hir.externs[7].params, vec![opt_opt_str4.clone()]);
        assert_eq!(
            hir.externs[8].params,
            vec![Ty::List(Box::new(opt_opt_str4.clone()))]
        );
        assert_eq!(
            hir.externs[8].ret_ty,
            Ty::List(Box::new(opt_opt_str4.clone()))
        );
        assert_eq!(hir.functions[7].ret_ty, opt_opt_str4);
        assert_eq!(
            hir.functions[8].ret_ty,
            Ty::List(Box::new(opt_opt_str4.clone()))
        );
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str))
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str))
        );
        let opt_opt_str5 = Ty::Option(Box::new(opt_opt_str4.clone()));
        let mut opt_opt_str63 = Ty::Str;
        for _ in 0..63 {
            opt_opt_str63 = Ty::Option(Box::new(opt_opt_str63));
        }
        let deep5 = option_str_type(5);
        let deep63 = option_str_type(63);
        let deep_hir = resolve_str(&format!(
            "extern \"C\":\n    def opt_opt_str5(x: {deep5}) -> {deep5}\n    def opt_opt_str5_rows(xs: List[{deep5}]) -> List[{deep5}]\n    def opt_opt_str63(x: {deep63}) -> {deep63}\n    def opt_opt_str63_rows(xs: List[{deep63}]) -> List[{deep63}]\n\nexport \"C\" def give_opt_opt_str5(x: {deep5}) -> {deep5}:\n    return x\n"
        ))
        .unwrap();
        assert_eq!(deep_hir.externs[0].params, vec![opt_opt_str5.clone()]);
        assert_eq!(deep_hir.externs[0].ret_ty, opt_opt_str5.clone());
        assert_eq!(
            deep_hir.externs[1].params,
            vec![Ty::List(Box::new(opt_opt_str5.clone()))]
        );
        assert_eq!(
            deep_hir.externs[1].ret_ty,
            Ty::List(Box::new(opt_opt_str5.clone()))
        );
        assert_eq!(deep_hir.functions[0].ret_ty, opt_opt_str5);
        assert_eq!(deep_hir.externs[2].params, vec![opt_opt_str63.clone()]);
        assert_eq!(deep_hir.externs[2].ret_ty, opt_opt_str63.clone());
        assert_eq!(
            deep_hir.externs[3].params,
            vec![Ty::List(Box::new(opt_opt_str63.clone()))]
        );
        assert_eq!(
            deep_hir.externs[3].ret_ty,
            Ty::List(Box::new(opt_opt_str63))
        );
        let too_deep = option_str_type(64);
        for bad in [
            format!(
                "extern \"C\":\n    def bad(x: List[List[{too_deep}]]) -> Int\n\ndef main():\n    print(0)\n"
            ),
            format!(
                "extern \"C\":\n    def bad(x: {too_deep}) -> Int\n\ndef main():\n    print(0)\n"
            ),
        ] {
            let diags = resolve_str(&bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
            );
        }
        let diags =
            resolve_str("export \"Rust\" def bad(x: Result[Str, Str]) -> Int:\n    return 0\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported Rust ABI type"))
        );
    }

    #[test]
    fn resolves_c_abi_option_str_results() {
        let hir = resolve_str(
            "extern \"C\":\n    def take(x: Result[Option[Str], Option[Str]]) -> Result[Option[Str], Option[Str]]\n    def take_rows(xs: List[Result[Option[Str], Option[Str]]]) -> List[Result[Option[Str], Option[Str]]]\n    def take_nested(xs: List[List[Result[Option[Str], Option[Str]]]]) -> List[List[Result[Option[Str], Option[Str]]]]\n    def take_opt_list(x: Option[List[Result[Option[Str], Option[Str]]]]) -> Option[List[Result[Option[Str], Option[Str]]]]\n\nexport \"C\" def give(x: Result[Option[Str], Option[Str]]) -> Result[Option[Str], Option[Str]]:\n    return x\n\nexport \"C\" def give_rows(xs: List[Result[Option[Str], Option[Str]]]) -> List[Result[Option[Str], Option[Str]]]:\n    return xs\n",
        )
        .unwrap();
        let row = Ty::Result(
            Box::new(Ty::Option(Box::new(Ty::Str))),
            Box::new(Ty::Option(Box::new(Ty::Str))),
        );
        assert_eq!(hir.externs[0].params, vec![row.clone()]);
        assert_eq!(hir.externs[0].ret_ty, row.clone());
        assert_eq!(hir.externs[1].params, vec![Ty::List(Box::new(row.clone()))]);
        assert_eq!(hir.externs[1].ret_ty, Ty::List(Box::new(row.clone())));
        let nested = Ty::List(Box::new(Ty::List(Box::new(row.clone()))));
        assert_eq!(hir.externs[2].params, vec![nested.clone()]);
        assert_eq!(hir.externs[2].ret_ty, nested.clone());
        let opt_list = Ty::Option(Box::new(Ty::List(Box::new(row.clone()))));
        assert_eq!(hir.externs[3].params, vec![opt_list.clone()]);
        assert_eq!(hir.externs[3].ret_ty, opt_list);
        assert_eq!(hir.functions[0].ret_ty, row.clone());
        assert_eq!(hir.functions[1].ret_ty, Ty::List(Box::new(row.clone())));
        let ok_plain = Ty::Result(Box::new(Ty::Option(Box::new(Ty::Str))), Box::new(Ty::Str));
        let plain_err = Ty::Result(Box::new(Ty::Str), Box::new(Ty::Option(Box::new(Ty::Str))));
        let asymmetric = resolve_str(
            "extern \"C\":\n    def take_ok(x: Result[Option[Str], Str]) -> Result[Option[Str], Str]\n    def take_err(x: Result[Str, Option[Str]]) -> Result[Str, Option[Str]]\n    def take_rows(xs: List[Result[Option[Str], Str]]) -> List[Result[Str, Option[Str]]]\n    def take_nested(xs: List[List[Result[Str, Option[Str]]]]) -> Option[List[Result[Option[Str], Str]]]\n\nexport \"C\" def give_ok(x: Result[Option[Str], Str]) -> Result[Option[Str], Str]:\n    return x\n\nexport \"C\" def give_err(x: Result[Str, Option[Str]]) -> Result[Str, Option[Str]]:\n    return x\n",
        )
        .unwrap();
        assert_eq!(asymmetric.externs[0].params, vec![ok_plain.clone()]);
        assert_eq!(asymmetric.externs[0].ret_ty, ok_plain.clone());
        assert_eq!(asymmetric.externs[1].params, vec![plain_err.clone()]);
        assert_eq!(asymmetric.externs[1].ret_ty, plain_err.clone());
        assert_eq!(
            asymmetric.externs[2].params,
            vec![Ty::List(Box::new(ok_plain.clone()))]
        );
        assert_eq!(
            asymmetric.externs[2].ret_ty,
            Ty::List(Box::new(plain_err.clone()))
        );
        let opt_list = Ty::Option(Box::new(Ty::List(Box::new(ok_plain.clone()))));
        assert_eq!(
            asymmetric.externs[3].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(plain_err.clone()))))]
        );
        assert_eq!(asymmetric.externs[3].ret_ty, opt_list);
        assert_eq!(asymmetric.functions[0].ret_ty, ok_plain);
        assert_eq!(asymmetric.functions[1].ret_ty, plain_err);
        for bad in [
            "extern \"C\":\n    def bad(x: Result[Option[Str], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(xs: List[Result[Option[Str], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type")),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_option_str_result_options() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_ok(x: Option[Result[Option[Str], Str]]) -> Option[Result[Option[Str], Str]]\n    def take_err(x: Option[Result[Str, Option[Str]]]) -> Option[Result[Str, Option[Str]]]\n    def take_sym(x: Option[Result[Option[Str], Option[Str]]]) -> Option[Result[Option[Str], Option[Str]]]\n    def take_rows(xs: List[Option[Result[Option[Str], Str]]]) -> List[Option[Result[Str, Option[Str]]]]\n    def take_nested(xs: List[List[Option[Result[Option[Str], Str]]]]) -> List[List[Option[Result[Option[Str], Str]]]]\n    def take_opt_list(x: Option[List[Option[Result[Option[Str], Str]]]]) -> Option[List[Option[Result[Option[Str], Str]]]]\n\nexport \"C\" def give_ok(x: Option[Result[Option[Str], Str]]) -> Option[Result[Option[Str], Str]]:\n    return x\n\nexport \"C\" def give_rows(xs: List[Option[Result[Str, Option[Str]]]]) -> List[Option[Result[Str, Option[Str]]]]:\n    return xs\n",
        )
        .unwrap();
        let ok_ty = Ty::Option(Box::new(Ty::Result(
            Box::new(Ty::Option(Box::new(Ty::Str))),
            Box::new(Ty::Str),
        )));
        let err_ty = Ty::Option(Box::new(Ty::Result(
            Box::new(Ty::Str),
            Box::new(Ty::Option(Box::new(Ty::Str))),
        )));
        let sym_ty = Ty::Option(Box::new(Ty::Result(
            Box::new(Ty::Option(Box::new(Ty::Str))),
            Box::new(Ty::Option(Box::new(Ty::Str))),
        )));
        assert_eq!(hir.externs[0].params, vec![ok_ty.clone()]);
        assert_eq!(hir.externs[0].ret_ty, ok_ty.clone());
        assert_eq!(hir.externs[1].params, vec![err_ty.clone()]);
        assert_eq!(hir.externs[1].ret_ty, err_ty.clone());
        assert_eq!(hir.externs[2].params, vec![sym_ty.clone()]);
        assert_eq!(hir.externs[2].ret_ty, sym_ty.clone());
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::List(Box::new(ok_ty.clone()))]
        );
        assert_eq!(hir.externs[3].ret_ty, Ty::List(Box::new(err_ty.clone())));
        let nested = Ty::List(Box::new(Ty::List(Box::new(ok_ty.clone()))));
        assert_eq!(hir.externs[4].params, vec![nested.clone()]);
        assert_eq!(hir.externs[4].ret_ty, nested);
        let opt_list = Ty::Option(Box::new(Ty::List(Box::new(ok_ty.clone()))));
        assert_eq!(hir.externs[5].params, vec![opt_list.clone()]);
        assert_eq!(hir.externs[5].ret_ty, opt_list);
        assert_eq!(hir.functions[0].ret_ty, ok_ty);
        assert_eq!(hir.functions[1].ret_ty, Ty::List(Box::new(err_ty)));
        for bad in [
            "extern \"C\":\n    def bad(x: Option[Result[Option[Str], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(xs: List[Option[Result[Option[Str], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type")),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_lists() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_ints(xs: List[Int]) -> List[Bool]\n\nexport \"C\" def give_ints(flags: List[Bool]) -> List[Int]:\n    return [1]\n",
        )
        .unwrap();
        assert_eq!(hir.externs[0].params, vec![Ty::List(Box::new(Ty::Int))]);
        assert_eq!(hir.externs[0].ret_ty, Ty::List(Box::new(Ty::Bool)));
        let param_id = hir.functions[0].params[0];
        assert_eq!(
            hir.functions[0].locals[param_id as usize].ty,
            Ty::List(Box::new(Ty::Bool))
        );
        assert_eq!(hir.functions[0].ret_ty, Ty::List(Box::new(Ty::Int)));
    }

    #[test]
    fn resolves_native_rust_abi_declarations_and_exports() {
        let hir = resolve_str(
            "extern \"Rust\":\n    def native_len(text: Str) -> Int\n\nexport \"Rust\" def native_not(flag: Bool) -> Bool:\n    return not flag\n",
        )
        .unwrap();
        assert_eq!(hir.externs.len(), 1);
        assert_eq!(hir.externs[0].abi, "Rust");
        assert_eq!(hir.externs[0].params, vec![Ty::Str]);
        assert_eq!(hir.externs[0].ret_ty, Ty::Int);
        assert_eq!(hir.functions[0].export_abi.as_deref(), Some("Rust"));
        assert_eq!(hir.functions[0].ret_ty, Ty::Bool);
        assert!(
            hir.functions.iter().any(|function| function.name == "main"),
            "export-only Rust ABI file receives a synthetic main"
        );
    }

    #[test]
    fn rejects_unsupported_native_rust_abi_declarations() {
        let diags = resolve_str(
            "extern \"Rust\":\n    def bad(x: Str) -> Str\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| d.code == Code::Extern
            && d.message.contains("not supported by the native Rust ABI")));
        let diags = resolve_str("export \"Rust\" def bad(text: Str) -> Str:\n    return text\n")
            .unwrap_err();
        assert!(diags.iter().any(|d| d.code == Code::Extern
            && d.message.contains("not supported by the native Rust ABI")));
        let diags =
            resolve_str("export \"Rust\" def fn(x: Int) -> Int:\n    return x\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("Rust keyword"))
        );
        let diags = resolve_str(
            "extern \"Rust\":\n    def bad(x: ref Int) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("cannot be a reference"))
        );
        let diags = resolve_str("export \"Rust\" def bad(xs: List[Int]) -> Int:\n    return 0\n")
            .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported Rust ABI type"))
        );
    }

    #[test]
    fn resolves_extern_declarations_and_calls() {
        let hir = resolve_str(
            "extern \"C\":\n    def rs_add(a: Int, b: Int) -> Int\n    def rs_greet(name: Str) -> Str\n\ndef main():\n    print(rs_add(1, 2))\n    s = rs_greet(\"x\")\n    print(s)\n",
        )
        .unwrap();
        assert_eq!(hir.externs.len(), 2);
        assert_eq!(hir.externs[0].name, "rs_add");
        assert_eq!(hir.externs[0].params, vec![Ty::Int, Ty::Int]);
        assert_eq!(hir.externs[0].ret_ty, Ty::Int);
        assert_eq!(hir.externs[1].name, "rs_greet");
        assert_eq!(hir.externs[1].params, vec![Ty::Str]);
        assert_eq!(hir.externs[1].ret_ty, Ty::Str);
    }

    #[test]
    fn rejects_unsupported_extern_declarations() {
        let diags =
            resolve_str("extern \"System\":\n    def bad() -> Int\n\ndef main():\n    print(0)\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported extern ABI"))
        );
        let diags = resolve_str(
            "extern \"C\":\n    def bad(x: ref Int) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("cannot be a reference"))
        );
        let diags = resolve_str(
            "struct Label:\n    xs: List[Str]\n\nextern \"C\":\n    def bad(xs: List[Label]) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
        );
        let too_deep = option_str_type(64);
        for bad in [format!(
            "extern \"C\":\n    def bad(xs: List[{too_deep}]) -> Int\n\ndef main():\n    print(0)\n"
        )] {
            let diags = resolve_str(&bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type"))
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_enum_lists() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_opts(xs: List[Option[Int]]) -> List[Option[Bool]]\n    def take_res(xs: List[Result[Int, Bool]]) -> List[Result[Bool, Int]]\n    def deep(xs: List[List[Option[Int]]]) -> List[List[Option[Bool]]]\n    def opt_deep(x: Option[List[Option[Int]]]) -> Option[List[Option[Bool]]]\n\nexport \"C\" def give_opts(xs: List[Option[Int]]) -> List[Option[Int]]:\n    return xs\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Int))))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Bool))))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(Ty::Bool)
            )))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::List(Box::new(Ty::Result(Box::new(Ty::Bool), Box::new(Ty::Int))))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::Int)
            )))))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::Int)
            )))))]
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Int))))
        );
    }

    #[test]
    fn resolves_c_abi_scalar_user_enum_lists() {
        let hir = resolve_str(
            "enum Shape:\n    Dot\n    Circle(Int)\n    Flag(Bool)\n\nenum Empty:\n    None\n\nextern \"C\":\n    def take_shapes(xs: List[Shape]) -> List[Shape]\n    def take_nested(xs: List[List[Shape]]) -> List[List[Shape]]\n    def take_opt(x: Option[List[Shape]]) -> Option[List[Shape]]\n    def take_empty(xs: List[Empty]) -> List[Empty]\n\nexport \"C\" def give_shapes(xs: List[Shape]) -> List[Shape]:\n    return xs\n\nexport \"C\" def give_made() -> List[Shape]:\n    return [Shape.Circle(1), Shape.Flag(True), Shape.Dot]\n",
        )
        .unwrap();
        let shape = Ty::Enum("Shape".to_string());
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::List(Box::new(shape.clone()))]
        );
        assert_eq!(hir.functions[0].ret_ty, Ty::List(Box::new(shape.clone())));
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(shape.clone()))))]
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(shape.clone()))))]
        );
        for bad in [
            "enum Shape:\n    Nested(List[Str])\n\nexport \"C\" def bad() -> List[Shape]:\n    return []\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }

        // D344: standalone scalar-payload user-enum parameters and returns.
        let standalone = resolve_str(
            "enum Shape:\n    Dot\n    Circle(Int)\n    Flag(Bool)\n\nextern \"C\":\n    def take(x: Shape) -> Shape\n\nexport \"C\" def give(x: Shape) -> Shape:\n    return x\n",
        )
        .unwrap();
        let shape = Ty::Enum("Shape".to_string());
        assert_eq!(standalone.externs[0].params, vec![shape.clone()]);
        assert_eq!(standalone.externs[0].ret_ty, shape.clone());
        let param_id = standalone.functions[0].params[0];
        assert_eq!(
            standalone.functions[0].locals[param_id as usize].ty,
            shape.clone()
        );
        assert_eq!(standalone.functions[0].ret_ty, shape);

        // D418/D419: multi-field scalar user-enum variants are standalone,
        // list, and Option/Result payload values with widened rows.
        let wide = resolve_str(
            "enum Wide:\n    Empty\n    Pair(Int, Bool)\n    Triple(Bool, Int, Int)\n\nenum Tiny:\n    Zero\n\nextern \"C\":\n    def take(x: Wide) -> Wide\n    def take_list(xs: List[Wide]) -> List[Wide]\n    def take_nested(xs: List[List[Wide]]) -> List[List[Wide]]\n    def take_opt_list(x: Option[List[Wide]]) -> Option[List[Wide]]\n    def take_opt(x: Option[Wide]) -> Option[Wide]\n    def take_res(x: Result[Wide, Tiny]) -> Result[Tiny, Wide]\n    def take_opt_rows(xs: List[Option[Wide]]) -> List[Option[Wide]]\n    def take_res_rows(xs: List[Result[Wide, Wide]]) -> List[Result[Wide, Wide]]\n\nexport \"C\" def give(x: Wide) -> Wide:\n    return x\n\nexport \"C\" def give_list(xs: List[Wide]) -> List[Wide]:\n    return xs\n\nexport \"C\" def give_opt(x: Option[Wide]) -> Option[Wide]:\n    return x\n",
        )
        .unwrap();
        let wide_ty = Ty::Enum("Wide".to_string());
        assert_eq!(wide.externs[0].params, vec![wide_ty.clone()]);
        assert_eq!(wide.externs[0].ret_ty, wide_ty.clone());
        assert_eq!(
            wide.externs[1].params,
            vec![Ty::List(Box::new(wide_ty.clone()))]
        );
        assert_eq!(
            wide.externs[2].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(wide_ty.clone()))))]
        );
        assert_eq!(
            wide.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(wide_ty.clone()))))]
        );
        assert_eq!(
            wide.externs[4].params,
            vec![Ty::Option(Box::new(wide_ty.clone()))]
        );
        assert_eq!(
            wide.externs[4].ret_ty,
            Ty::Option(Box::new(wide_ty.clone()))
        );
        let tiny_ty = Ty::Enum("Tiny".to_string());
        assert_eq!(
            wide.externs[5].params,
            vec![Ty::Result(
                Box::new(wide_ty.clone()),
                Box::new(tiny_ty.clone())
            )]
        );
        assert_eq!(
            wide.externs[5].ret_ty,
            Ty::Result(Box::new(tiny_ty), Box::new(wide_ty.clone()))
        );
        assert_eq!(
            wide.externs[6].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(wide_ty.clone()))))]
        );
        assert_eq!(
            wide.externs[7].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(wide_ty.clone()),
                Box::new(wide_ty.clone())
            )))]
        );
        assert_eq!(wide.functions[0].ret_ty, wide_ty.clone());
        assert_eq!(wide.functions[2].ret_ty, Ty::Option(Box::new(wide_ty)));
        for bad in [
            "enum Bad:\n    Nested(List[Str])\n\nextern \"C\":\n    def bad(x: Option[Bad]) -> Int\n\ndef main():\n    print(0)\n",
            "enum Bad:\n    Nested(List[Str])\n\nextern \"C\":\n    def bad(xs: List[Option[Bad]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_enum_option_and_result_values() {
        let hir = resolve_str(
            "enum Shape:\n    Dot\n    Circle(Int)\n    Flag(Bool)\n\nenum Unit:\n    A\n    B\n\nextern \"C\":\n    def take_opt(x: Option[Shape]) -> Option[Shape]\n    def take_res(x: Result[Shape, Unit]) -> Result[Unit, Shape]\n    def take_opt_rows(xs: List[Option[Shape]]) -> List[Option[Shape]]\n    def take_res_rows(xs: List[Result[Shape, Unit]]) -> List[Result[Unit, Shape]]\n    def take_opt_list(x: Option[List[Option[Shape]]]) -> Option[List[Option[Shape]]]\n    def take_builtin_opt(x: Option[Result[Int, Bool]]) -> Option[Result[Bool, Int]]\n    def take_builtin_res(x: Result[Option[Int], Result[Bool, Int]]) -> Result[Option[Bool], Result[Int, Bool]]\n    def take_builtin_opt_rows(xs: List[Option[Result[Int, Bool]]]) -> List[Option[Result[Bool, Int]]]\n    def take_builtin_res_rows(xs: List[Result[Option[Int], Option[Bool]]]) -> List[Result[Option[Bool], Option[Int]]]\n    def take_builtin_nested(xs: List[List[Option[Result[Int, Bool]]]]) -> List[List[Option[Result[Bool, Int]]]]\n    def take_builtin_opt_list(x: Option[List[Option[Result[Int, Bool]]]]) -> Option[List[Option[Result[Bool, Int]]]]\n\nexport \"C\" def give_opt(x: Option[Unit]) -> Option[Unit]:\n    return x\n\nexport \"C\" def give_res(x: Result[Shape, Shape]) -> Result[Shape, Shape]:\n    return x\n\nexport \"C\" def give_builtin_opt(x: Option[Option[Int]]) -> Option[Option[Int]]:\n    return x\n",
        )
        .unwrap();
        let shape = Ty::Enum("Shape".to_string());
        let unit = Ty::Enum("Unit".to_string());
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Option(Box::new(shape.clone()))]
        );
        assert_eq!(hir.externs[0].ret_ty, Ty::Option(Box::new(shape.clone())));
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Result(Box::new(shape.clone()), Box::new(unit.clone()))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::Result(Box::new(unit.clone()), Box::new(shape.clone()))
        );
        assert_eq!(hir.functions[0].ret_ty, Ty::Option(Box::new(unit.clone())));
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::Result(Box::new(shape.clone()), Box::new(shape.clone()))
        );
        let opt_shape = Ty::Option(Box::new(shape.clone()));
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(opt_shape.clone()))]
        );
        assert_eq!(hir.externs[2].ret_ty, Ty::List(Box::new(opt_shape.clone())));
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(shape.clone()),
                Box::new(unit.clone())
            )))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(unit.clone()),
                Box::new(shape.clone())
            )))
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(opt_shape.clone()))))]
        );
        assert_eq!(
            hir.externs[4].ret_ty,
            Ty::Option(Box::new(Ty::List(Box::new(opt_shape))))
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(Ty::Bool)
            )))]
        );
        assert_eq!(
            hir.externs[5].ret_ty,
            Ty::Option(Box::new(Ty::Result(Box::new(Ty::Bool), Box::new(Ty::Int))))
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::Result(
                Box::new(Ty::Option(Box::new(Ty::Int))),
                Box::new(Ty::Result(Box::new(Ty::Bool), Box::new(Ty::Int)))
            )]
        );
        assert_eq!(
            hir.externs[6].ret_ty,
            Ty::Result(
                Box::new(Ty::Option(Box::new(Ty::Bool))),
                Box::new(Ty::Result(Box::new(Ty::Int), Box::new(Ty::Bool)))
            )
        );
        assert_eq!(
            hir.externs[7].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(Ty::Bool)
            )))))]
        );
        assert_eq!(
            hir.externs[7].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Bool),
                Box::new(Ty::Int)
            )))))
        );
        assert_eq!(
            hir.externs[8].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Option(Box::new(Ty::Int))),
                Box::new(Ty::Option(Box::new(Ty::Bool)))
            )))]
        );
        assert_eq!(
            hir.externs[8].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Option(Box::new(Ty::Bool))),
                Box::new(Ty::Option(Box::new(Ty::Int)))
            )))
        );
        assert_eq!(
            hir.externs[9].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::Result(Box::new(Ty::Int), Box::new(Ty::Bool)))
            )))))]
        );
        assert_eq!(
            hir.externs[10].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::Result(Box::new(Ty::Int), Box::new(Ty::Bool)))
            )))))]
        );
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::Option(Box::new(Ty::Option(Box::new(Ty::Int))))
        );
        for bad in [
            "enum Bad:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(x: Option[Option[Bad]]) -> Int\n\ndef main():\n    print(0)\n",
            "enum Msg:\n    Text(Str)\n    Blank\n\nextern \"C\":\n    def bad(x: Result[Msg, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "struct Label:\n    text: Str\n    items: List[Int]\n\nenum Pair:\n    Two(Int, (Label, Str))\n\nextern \"C\":\n    def bad(x: Option[Pair]) -> Option[Pair]\n\ndef main():\n    print(0)\n",
            "enum Bad:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(xs: List[Option[Option[Bad]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_mixed_plain_enum_shaped_results() {
        let hir = resolve_str(
            "enum Wide:\n    A(Int, Bool)\n    B(Int, Int, Bool)\n\nextern \"C\":\n    def take_mixed(x: Result[Option[Int], Int]) -> Result[Int, Option[Bool]]\n    def take_mixed2(x: Result[Wide, Bool]) -> Result[Bool, Wide]\n    def take_rows(xs: List[Result[Option[Int], Int]]) -> List[Result[Int, Option[Bool]]]\n    def take_rows2(xs: List[Result[Wide, Int]]) -> List[Result[Int, Wide]]\n    def take_optlist(x: Option[List[Result[Wide, Bool]]]) -> Option[List[Result[Bool, Wide]]]\n\nexport \"C\" def give_mixed(x: Result[Wide, Int]) -> Result[Wide, Int]:\n    return x\n",
        )
        .unwrap();
        let wide = Ty::Enum("Wide".to_string());
        let opt_int = Ty::Option(Box::new(Ty::Int));
        let opt_bool = Ty::Option(Box::new(Ty::Bool));
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Result(Box::new(opt_int.clone()), Box::new(Ty::Int))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Result(Box::new(Ty::Int), Box::new(opt_bool.clone()))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Result(Box::new(wide.clone()), Box::new(Ty::Bool))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::Result(Box::new(Ty::Bool), Box::new(wide.clone()))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(opt_int),
                Box::new(Ty::Int)
            )))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::List(Box::new(Ty::Result(Box::new(Ty::Int), Box::new(opt_bool))))
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(wide.clone()),
                Box::new(Ty::Int)
            )))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(wide.clone())
            )))
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(wide.clone()),
                Box::new(Ty::Bool)
            )))))]
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Result(Box::new(wide), Box::new(Ty::Int))
        );
        for bad in [] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_nested_enum_shaped_compositions() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_nested(x: Result[Option[Option[Int]], Int]) -> Option[Result[Option[Int], Int]]\n    def take_nested2(x: List[Result[Option[Option[Int]], Option[Option[Bool]]]]) -> List[Option[Option[Result[Int, Bool]]]]\n    def take_nested3(x: Result[Result[Int, Bool], Option[Option[Int]]]) -> Result[Option[Option[Int]], Result[Bool, Int]]\n\nexport \"C\" def give_nested(x: Option[Result[Option[Option[Int]], Int]]) -> Option[Result[Option[Option[Int]], Int]]:\n    return x\n",
        )
        .unwrap();
        let opt2_int = Ty::Option(Box::new(Ty::Option(Box::new(Ty::Int))));
        let opt2_bool = Ty::Option(Box::new(Ty::Option(Box::new(Ty::Bool))));
        let opt_int = Ty::Option(Box::new(Ty::Int));
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Result(Box::new(opt2_int.clone()), Box::new(Ty::Int))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Option(Box::new(Ty::Result(
                Box::new(opt_int.clone()),
                Box::new(Ty::Int)
            )))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(opt2_int.clone()),
                Box::new(opt2_bool.clone())
            )))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(Box::new(
                Ty::Result(Box::new(Ty::Int), Box::new(Ty::Bool))
            ))))))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Result(
                Box::new(Ty::Result(Box::new(Ty::Int), Box::new(Ty::Bool))),
                Box::new(opt2_int.clone())
            )]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::Result(
                Box::new(opt2_int.clone()),
                Box::new(Ty::Result(Box::new(Ty::Bool), Box::new(Ty::Int)))
            )
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Option(Box::new(Ty::Result(Box::new(opt2_int), Box::new(Ty::Int))))
        );
    }

    #[test]
    fn resolves_c_abi_nested_enum_payload_compositions() {
        let hir = resolve_str(
            "enum Scalar:\n    Empty\n    Pair(Int, Bool)\n\nenum Aff:\n    Blank\n    Text(Str)\n    Mix(Int, Str, Bool)\n\nextern \"C\":\n    def take_opt2(x: Option[Option[Scalar]]) -> Result[Option[Aff], Scalar]\n    def take_res(x: Result[Option[Aff], Scalar]) -> Option[Result[Aff, Int]]\n    def take_rows(xs: List[Option[Option[Aff]]]) -> List[Result[Option[Scalar], Aff]]\n    def take_opt_list(x: Option[List[Option[Aff]]]) -> Option[List[Result[Scalar, Aff]]]\n\nexport \"C\" def give(x: Result[Option[Aff], Scalar]) -> Result[Option[Aff], Scalar]:\n    return x\n",
        )
        .unwrap();
        let scalar = Ty::Enum("Scalar".to_string());
        let aff = Ty::Enum("Aff".to_string());
        let opt_aff = Ty::Option(Box::new(aff.clone()));
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Option(Box::new(Ty::Option(Box::new(scalar.clone()))))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Result(Box::new(opt_aff.clone()), Box::new(scalar.clone()))
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::Option(Box::new(Ty::Result(
                Box::new(aff.clone()),
                Box::new(Ty::Int)
            )))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(
                Box::new(aff.clone())
            )))))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Option(Box::new(scalar.clone()))),
                Box::new(aff.clone())
            )))
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Result(Box::new(opt_aff), Box::new(scalar))
        );
    }

    #[test]
    fn resolves_c_abi_nested_affine_enum_side_compositions() {
        let hir = resolve_str(
            "extern \"C\":\n    def up_str(x: Option[Option[Result[Str, Str]]]) -> Option[Option[Result[Str, Str]]]\n    def up_mixed(x: Option[Option[Result[Int, Str]]]) -> Option[Option[Result[Int, Str]]]\n    def up_opt(x: Option[Option[Result[Option[Str], Str]]]) -> Option[Option[Result[Option[Str], Str]]]\n    def up_rows(xs: List[Option[Option[Result[Str, Str]]]]) -> List[Option[Option[Result[Str, Str]]]]\n    def opt_int(x: Option[Result[Option[Str], Int]]) -> Option[Result[Option[Str], Int]]\n    def rows_opt_int(xs: List[Result[Option[Int], Option[Str]]]) -> List[Result[Option[Int], Option[Str]]]\n    def rows_int_opt(xs: List[Result[Int, Option[Str]]]) -> List[Result[Int, Option[Str]]]\n\nexport \"C\" def give_up_str(x: Option[Option[Result[Str, Str]]]) -> Option[Option[Result[Str, Str]]]:\n    return x\n\nexport \"C\" def give_up_opt(x: Option[Option[Result[Option[Str], Str]]]) -> Option[Option[Result[Option[Str], Str]]]:\n    return x\n",
        )
        .unwrap();
        let str_res = Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str));
        let mixed_res = Ty::Result(Box::new(Ty::Int), Box::new(Ty::Str));
        let opt_str_res = Ty::Result(Box::new(Ty::Option(Box::new(Ty::Str))), Box::new(Ty::Str));
        let up_str = Ty::Option(Box::new(Ty::Option(Box::new(str_res.clone()))));
        let up_mixed = Ty::Option(Box::new(Ty::Option(Box::new(mixed_res.clone()))));
        let up_opt = Ty::Option(Box::new(Ty::Option(Box::new(opt_str_res.clone()))));
        let up_rows = Ty::List(Box::new(up_str.clone()));
        assert_eq!(hir.externs[0].params, vec![up_str.clone()]);
        assert_eq!(hir.externs[0].ret_ty, up_str.clone());
        assert_eq!(hir.externs[1].params, vec![up_mixed.clone()]);
        assert_eq!(hir.externs[2].params, vec![up_opt.clone()]);
        assert_eq!(hir.externs[2].ret_ty, up_opt.clone());
        assert_eq!(hir.externs[3].params, vec![up_rows.clone()]);
        assert_eq!(hir.externs[3].ret_ty, up_rows);
        let opt_int = Ty::Option(Box::new(Ty::Result(
            Box::new(Ty::Option(Box::new(Ty::Str))),
            Box::new(Ty::Int),
        )));
        assert_eq!(hir.externs[4].params, vec![opt_int.clone()]);
        assert_eq!(hir.externs[4].ret_ty, opt_int);
        let row_opt_int = Ty::List(Box::new(Ty::Result(
            Box::new(Ty::Option(Box::new(Ty::Int))),
            Box::new(Ty::Option(Box::new(Ty::Str))),
        )));
        assert_eq!(hir.externs[5].params, vec![row_opt_int.clone()]);
        assert_eq!(hir.externs[5].ret_ty, row_opt_int);
        let row_int_opt = Ty::List(Box::new(Ty::Result(
            Box::new(Ty::Int),
            Box::new(Ty::Option(Box::new(Ty::Str))),
        )));
        assert_eq!(hir.externs[6].params, vec![row_int_opt.clone()]);
        assert_eq!(hir.externs[6].ret_ty, row_int_opt);
        assert_eq!(hir.functions[0].ret_ty, up_str);
        assert_eq!(hir.functions[1].ret_ty, up_opt);
        for bad in [
            "extern \"C\":\n    def bad(x: Option[Result[Str, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|d| d.code == Code::Extern && d.message.contains("unsupported C ABI type")),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_d453_str_side_compositions() {
        let hir = resolve_str(
            "enum Shape:\n    Dot\n\nstruct Rec:\n    id: Int\n    name: Str\n\nextern \"C\":\n    def take_a(x: Result[Option[Option[Str]], Option[Str]]) -> Result[Str, Option[Option[Str]]]\n    def take_b(x: Option[Result[Option[Option[Str]], Str]]) -> Result[Option[Option[Int]], Str]\n    def take_c(xs: List[Result[Shape, Str]]) -> List[Result[Rec, Str]]\n    def take_d(x: Option[Result[Vector[Int, 4], Str]]) -> Option[Option[Result[Vector[Int, 4], Str]]]\n    def take_e(xs: List[Result[Vector[Int, 4], Str]]) -> List[Result[Option[Option[Int]], Str]]\n\nexport \"C\" def give(x: Result[Rec, Str]) -> Result[Shape, Str]:\n    return Ok(Shape.Dot)\n",
        )
        .unwrap();
        assert_eq!(hir.externs.len(), 5);
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Result(
                Box::new(Ty::Option(Box::new(Ty::Option(Box::new(Ty::Str))))),
                Box::new(Ty::Option(Box::new(Ty::Str))),
            )]
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Option(Box::new(Ty::Option(Box::new(Ty::Str))))),
                Box::new(Ty::Str),
            )))]
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Enum("Shape".to_string())),
                Box::new(Ty::Str),
            )))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::Option(Box::new(Ty::Option(Box::new(Ty::Result(
                Box::new(Ty::Vector(Box::new(Ty::Int), 4)),
                Box::new(Ty::Str),
            )))))
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Result(Box::new(Ty::Enum("Shape".to_string())), Box::new(Ty::Str))
        );
    }

    #[test]
    fn resolves_c_abi_d455_list_side_compositions() {
        let hir = resolve_str(
            "enum Shape:\n    Dot\n\nextern \"C\":\n    def take_a(x: Result[Option[List[Int]], Str]) -> Result[Option[List[Int]], Str]\n    def take_b(x: Result[Option[Str], Option[List[Int]]]) -> Result[Option[Str], Option[List[Int]]]\n    def take_c(x: Option[Result[Option[List[Int]], Str]]) -> Option[Result[Option[List[Int]], Str]]\n    def take_d(x: Option[Result[Option[Option[Str]], Option[List[Int]]]]) -> Option[Result[Option[Option[Str]], Option[List[Int]]]]\n    def take_e(x: Result[Shape, Option[List[Int]]]) -> Result[Shape, Option[List[Int]]]\n    def take_f(xs: List[Result[Option[Str], Option[List[Int]]]]) -> List[Result[Option[Str], Option[List[Int]]]]\n    def take_g(x: Option[Option[List[Int]]]) -> Option[Option[List[Int]]]\n    def take_h(x: Result[Option[List[Str]], Option[List[Str]]]) -> Result[Option[List[Str]], Option[List[Str]]]\n\nexport \"C\" def give(x: Option[Result[Option[List[Int]], Str]]) -> Option[Result[Option[List[Int]], Str]]:\n    return x\n",
        )
        .unwrap();
        let str_ty = Box::new(Ty::Str);
        let int_ty = Box::new(Ty::Int);
        let opt_list_int = || Ty::Option(Box::new(Ty::List(int_ty.clone())));
        let opt_str = || Ty::Option(Box::new(Ty::Str));
        let result_a = Ty::Result(Box::new(opt_list_int()), Box::new(Ty::Str));
        let result_b = Ty::Result(Box::new(opt_str()), Box::new(opt_list_int()));
        let opt_result_c = Ty::Option(Box::new(result_a.clone()));
        let nested_d = Ty::Option(Box::new(Ty::Result(
            Box::new(Ty::Option(Box::new(opt_str()))),
            Box::new(opt_list_int()),
        )));
        let result_e = Ty::Result(
            Box::new(Ty::Enum("Shape".to_string())),
            Box::new(opt_list_int()),
        );
        let list_f = Ty::List(Box::new(result_b.clone()));
        let opt_opt_list = Ty::Option(Box::new(opt_list_int()));
        let opt_list_str = || Ty::Option(Box::new(Ty::List(Box::new(Ty::Str))));
        let result_h = Ty::Result(Box::new(opt_list_str()), Box::new(opt_list_str()));
        assert_eq!(hir.externs[0].params, vec![result_a.clone()]);
        assert_eq!(hir.externs[0].ret_ty, result_a);
        assert_eq!(hir.externs[1].params, vec![result_b.clone()]);
        assert_eq!(hir.externs[1].ret_ty, result_b);
        assert_eq!(hir.externs[2].params, vec![opt_result_c.clone()]);
        assert_eq!(hir.externs[2].ret_ty, opt_result_c);
        assert_eq!(hir.externs[3].params, vec![nested_d.clone()]);
        assert_eq!(hir.externs[3].ret_ty, nested_d);
        assert_eq!(hir.externs[4].params, vec![result_e.clone()]);
        assert_eq!(hir.externs[4].ret_ty, result_e);
        assert_eq!(hir.externs[5].params, vec![list_f.clone()]);
        assert_eq!(hir.externs[5].ret_ty, list_f);
        assert_eq!(hir.externs[6].params, vec![opt_opt_list.clone()]);
        assert_eq!(hir.externs[6].ret_ty, opt_opt_list);
        assert_eq!(hir.externs[7].params, vec![result_h.clone()]);
        assert_eq!(hir.externs[7].ret_ty, result_h);
        assert_eq!(hir.functions[0].ret_ty, opt_result_c);
        let _ = str_ty;
        for bad in [
            "extern \"C\":\n    def bad(x: Result[List[Int], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Result[Option[List[Int]], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Option[Result[Str, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: List[Result[Str, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && d.message.contains("unsupported C ABI type")),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_d456_bare_list_side_compositions() {
        let hir = resolve_str(
            "enum Shape:\n    Dot\n\nextern \"C\":\n    def take_a(x: Result[List[Int], Str]) -> Result[List[Int], Str]\n    def take_b(x: Result[List[Str], List[Int]]) -> Result[List[Str], List[Int]]\n    def take_c(x: Option[Result[List[Int], Str]]) -> Option[Result[List[Int], Str]]\n    def take_d(x: Result[Option[Str], List[Int]]) -> Result[Option[Str], List[Int]]\n    def take_e(x: Option[Result[List[Str], Option[List[Int]]]]) -> Option[Result[List[Str], Option[List[Int]]]]\n    def take_f(xs: List[Result[List[Int], Str]]) -> List[Result[List[Int], Str]]\n    def take_g(x: Result[List[Shape], Str]) -> Result[List[Shape], Str]\n\nexport \"C\" def give(x: Result[Option[Str], List[Int]]) -> Result[Option[Str], List[Int]]:\n    return x\n",
        )
        .unwrap();
        let list_int = || Ty::List(Box::new(Ty::Int));
        let list_str = || Ty::List(Box::new(Ty::Str));
        let result_a = Ty::Result(Box::new(list_int()), Box::new(Ty::Str));
        let result_b = Ty::Result(Box::new(list_str()), Box::new(list_int()));
        let opt_result_c = Ty::Option(Box::new(result_a.clone()));
        let result_d = Ty::Result(
            Box::new(Ty::Option(Box::new(Ty::Str))),
            Box::new(list_int()),
        );
        let opt_result_e = Ty::Option(Box::new(Ty::Result(
            Box::new(list_str()),
            Box::new(Ty::Option(Box::new(list_int()))),
        )));
        let list_f = Ty::List(Box::new(result_a.clone()));
        let result_g = Ty::Result(
            Box::new(Ty::List(Box::new(Ty::Enum("Shape".to_string())))),
            Box::new(Ty::Str),
        );
        assert_eq!(hir.externs[0].params, vec![result_a.clone()]);
        assert_eq!(hir.externs[0].ret_ty, result_a);
        assert_eq!(hir.externs[1].params, vec![result_b.clone()]);
        assert_eq!(hir.externs[1].ret_ty, result_b);
        assert_eq!(hir.externs[2].params, vec![opt_result_c.clone()]);
        assert_eq!(hir.externs[2].ret_ty, opt_result_c);
        assert_eq!(hir.externs[3].params, vec![result_d.clone()]);
        assert_eq!(hir.externs[3].ret_ty, result_d);
        assert_eq!(hir.externs[4].params, vec![opt_result_e.clone()]);
        assert_eq!(hir.externs[4].ret_ty, opt_result_e);
        assert_eq!(hir.externs[5].params, vec![list_f.clone()]);
        assert_eq!(hir.externs[5].ret_ty, list_f);
        assert_eq!(hir.externs[6].params, vec![result_g.clone()]);
        assert_eq!(hir.externs[6].ret_ty, result_g);
        assert_eq!(hir.functions[0].ret_ty, result_d);
        for bad in [
            "extern \"C\":\n    def bad(x: Result[List[Int], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Option[Result[List[Str], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(xs: List[Result[List[Int], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && d.message.contains("unsupported C ABI type")),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_nested_struct_tuple_payload_compositions() {
        let hir = resolve_str(
            "struct Small:\n    a: Int\n    b: Bool\n\nstruct Aff:\n    name: Str\n    n: Int\n\nextern \"C\":\n    def take_oo(x: Option[Option[Small]]) -> Result[Option[Aff], Small]\n    def take_res(x: Result[Option[Aff], Small]) -> Option[Result[(Int, Bool), (Int, Str)]]\n    def take_rows(xs: List[Option[Option[Aff]]]) -> List[Result[Option[(Int, Str)], Aff]]\n    def take_opt_list(x: Option[List[Option[(Bool, Int)]]]) -> Option[List[Result[Small, (Int, Str)]]]\n\nexport \"C\" def give(x: Result[Option[Aff], (Int, Str)]) -> Result[Option[Aff], (Int, Str)]:\n    return x\n",
        )
        .unwrap();
        let small = Ty::Struct("Small".to_string());
        let aff = Ty::Struct("Aff".to_string());
        let opt_aff = Ty::Option(Box::new(aff.clone()));
        let pair = Ty::Tuple(vec![Ty::Int, Ty::Bool]);
        let affine_pair = Ty::Tuple(vec![Ty::Int, Ty::Str]);
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Option(Box::new(Ty::Option(Box::new(small.clone()))))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Result(Box::new(opt_aff.clone()), Box::new(small.clone()))
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::Option(Box::new(Ty::Result(
                Box::new(pair.clone()),
                Box::new(affine_pair.clone())
            )))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Option(
                Box::new(aff.clone())
            )))))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Option(Box::new(affine_pair.clone()))),
                Box::new(aff.clone())
            )))
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int]))
            )))))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::Option(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(small),
                Box::new(affine_pair)
            )))))
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Result(
                Box::new(opt_aff),
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Str]))
            )
        );
    }

    #[test]
    fn resolves_c_abi_nested_vector_payload_compositions() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_oo(x: Option[Option[Vector[Int, 4]]]) -> Result[Option[Vector[Bool, 1]], (Int, Bool)]\n    def take_res(x: Result[Option[Vector[Bool, 1]], (Int, Bool)]) -> Option[Result[Vector[Int, 4], Vector[Bool, 2]]]\n    def take_rows(xs: List[Option[Option[Vector[Int, 4]]]]) -> List[Result[Option[Vector[Bool, 1]], (Int, Bool)]]\n    def take_nested(x: Option[List[Option[Vector[Int, 16]]]]) -> Option[List[Result[Vector[Bool, 16], Int]]]\n    def take_mixed(x: Result[Vector[Int, 4], Int]) -> List[Option[Option[Vector[Int, 4]]]]\n\nexport \"C\" def give(x: Option[Result[Vector[Int, 4], Vector[Bool, 2]]]) -> Option[Result[Vector[Int, 4], Vector[Bool, 2]]]:\n    return x\n",
        )
        .unwrap();
        let int4 = Ty::Vector(Box::new(Ty::Int), 4);
        let bool1 = Ty::Vector(Box::new(Ty::Bool), 1);
        let bool2 = Ty::Vector(Box::new(Ty::Bool), 2);
        let opt_int4 = Ty::Option(Box::new(int4.clone()));
        let opt_bool1 = Ty::Option(Box::new(bool1.clone()));
        let pair = Ty::Tuple(vec![Ty::Int, Ty::Bool]);
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Option(Box::new(opt_int4.clone()))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::Result(Box::new(opt_bool1.clone()), Box::new(pair.clone()))
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::Option(Box::new(Ty::Result(
                Box::new(int4.clone()),
                Box::new(bool2.clone())
            )))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(opt_int4.clone()))))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(opt_bool1.clone()),
                Box::new(pair)
            )))
        );
        let int16 = Ty::Vector(Box::new(Ty::Int), 16);
        let bool16 = Ty::Vector(Box::new(Ty::Bool), 16);
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(int16)
            )))))]
        );
        assert_eq!(
            hir.externs[3].ret_ty,
            Ty::Option(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(bool16),
                Box::new(Ty::Int)
            )))))
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Result(Box::new(int4.clone()), Box::new(Ty::Int))]
        );
        assert_eq!(
            hir.externs[4].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(opt_int4.clone()))))
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::Option(Box::new(Ty::Result(Box::new(int4), Box::new(bool2))))
        );
        for bad in [
            "extern \"C\":\n    def bad(x: Option[Option[Vector[Str, 2]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Result[Option[Vector[Int, 0]], Int]) -> Int\n\ndef main():\n    print(0)\n",
            "export \"C\" def bad(x: List[Option[Option[Vector[Bool, 17]]]]) -> Int:\n    return 0\n",
        ] {
            assert!(resolve_str(bad).is_err(), "expected rejection: {bad}");
        }
    }

    #[test]
    fn resolves_c_abi_affine_user_enum_lists() {
        let hir = resolve_str(
            "enum Msg:\n    Blank\n    Count(Int)\n    Flag(Bool)\n    Text(Str)\n\nextern \"C\":\n    def take(xs: List[Msg]) -> List[Msg]\n    def take_nested(xs: List[List[Msg]]) -> List[List[Msg]]\n    def take_opt(x: Option[List[Msg]]) -> Option[List[Msg]]\n\nexport \"C\" def give(xs: List[Msg]) -> List[Msg]:\n    return xs\n",
        )
        .unwrap();
        let msg = Ty::Enum("Msg".to_string());
        assert_eq!(hir.externs[0].params, vec![Ty::List(Box::new(msg.clone()))]);
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(msg.clone()))))]
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(msg.clone()))))]
        );
        assert_eq!(hir.functions[0].ret_ty, Ty::List(Box::new(msg)));
        for bad in [
            "enum Msg:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(xs: List[Msg]) -> List[Msg]\n\ndef main():\n    print(0)\n",
            "enum Msg:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(xs: List[Option[Option[Msg]]]) -> Int\n\ndef main():\n    print(0)\n",
            "enum Msg:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(x: Msg) -> Msg\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }

        // D347: standalone affine-payload user-enum parameters and returns.
        let standalone = resolve_str(
            "enum Msg:\n    Text(Str)\n    Blank\n\nextern \"C\":\n    def take(x: Msg) -> Msg\n\nexport \"C\" def give(x: Msg) -> Msg:\n    return x\n",
        )
        .unwrap();
        let msg = Ty::Enum("Msg".to_string());
        assert_eq!(standalone.externs[0].params, vec![msg.clone()]);
        assert_eq!(standalone.externs[0].ret_ty, msg.clone());
        let param_id = standalone.functions[0].params[0];
        assert_eq!(
            standalone.functions[0].locals[param_id as usize].ty,
            msg.clone()
        );
        assert_eq!(standalone.functions[0].ret_ty, msg);

        // D429: affine-payload user enums are Option/Result payloads and
        // list rows, including mixed scalar/affine enum Result sides.
        let hir = resolve_str(
            "enum Msg:\n    Blank\n    Count(Int)\n    Flag(Bool)\n    Text(Str)\n\nextern \"C\":\n    def take_opt(x: Option[Msg]) -> Option[Msg]\n    def take_res(x: Result[Msg, Int]) -> Result[Msg, Int]\n    def take_res_rev(x: Result[Int, Msg]) -> Result[Int, Msg]\n    def take_res_enums(x: Result[Msg, Msg]) -> Result[Msg, Msg]\n    def take_opt_rows(xs: List[Option[Msg]]) -> List[Option[Msg]]\n    def take_res_rows(xs: List[Result[Msg, Int]]) -> List[Result[Msg, Int]]\n    def take_opt_nested(x: Option[List[Option[Msg]]]) -> Option[List[Option[Msg]]]\n\nexport \"C\" def give_opt(x: Option[Msg]) -> Option[Msg]:\n    return x\n\nexport \"C\" def give_res(x: Result[Msg, Int]) -> Result[Msg, Int]:\n    return x\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        let msg = Ty::Enum("Msg".to_string());
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Option(Box::new(msg.clone()))]
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Result(Box::new(msg.clone()), Box::new(Ty::Int))]
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Result(Box::new(Ty::Int), Box::new(msg.clone()))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Result(Box::new(msg.clone()), Box::new(msg.clone()))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(msg.clone()))))]
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(msg.clone()),
                Box::new(Ty::Int)
            )))]
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(msg.clone())
            )))))]
        );
        let give_opt = hir
            .functions
            .iter()
            .find(|f| f.name == "give_opt")
            .expect("give_opt");
        assert_eq!(give_opt.ret_ty, Ty::Option(Box::new(msg.clone())));
        let give_res = hir
            .functions
            .iter()
            .find(|f| f.name == "give_res")
            .expect("give_res");
        assert_eq!(
            give_res.ret_ty,
            Ty::Result(Box::new(msg), Box::new(Ty::Int))
        );
        for bad in [
            "enum Msg:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(x: Option[Option[Msg]]) -> Int\n\ndef main():\n    print(0)\n",
            "enum Msg:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(x: Option[Msg]) -> Int\n\ndef main():\n    print(0)\n",
            "enum Msg:\n    Nested(List[Str])\n    Blank\n\nextern \"C\":\n    def bad(x: Result[Msg, Int]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }

        // D431: multi-field affine-payload user enum variants (any number of
        // `Int`/`Bool`/`Str` fields per variant, at least one `Str` field).
        let multi = resolve_str(
            "enum Payload:\n    Empty\n    Pair(Str, Int)\n    Wide(Bool, Str, Int, Str)\n\nextern \"C\":\n    def take_p(x: Payload) -> Payload\n    def take_p_opt(x: Option[Payload]) -> Option[Payload]\n    def take_p_res(x: Result[Payload, Int]) -> Result[Payload, Int]\n    def take_p_rows(xs: List[Payload]) -> List[Payload]\n    def take_p_opt_rows(xs: List[Option[Payload]]) -> List[Option[Payload]]\n\nexport \"C\" def give_p(x: Payload) -> Payload:\n    return x\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        let payload = Ty::Enum("Payload".to_string());
        assert_eq!(multi.externs[0].params, vec![payload.clone()]);
        assert_eq!(multi.externs[0].ret_ty, payload.clone());
        assert_eq!(
            multi.externs[1].params,
            vec![Ty::Option(Box::new(payload.clone()))]
        );
        assert_eq!(
            multi.externs[2].params,
            vec![Ty::Result(Box::new(payload.clone()), Box::new(Ty::Int))]
        );
        assert_eq!(
            multi.externs[3].params,
            vec![Ty::List(Box::new(payload.clone()))]
        );
        assert_eq!(
            multi.externs[4].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(payload.clone()))))]
        );
        let give_p = multi
            .functions
            .iter()
            .find(|f| f.name == "give_p")
            .expect("give_p");
        assert_eq!(give_p.ret_ty, payload);
    }

    #[test]
    fn resolves_c_abi_nested_scalar_affine_enum_fields() {
        let hir = resolve_str(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct S:\n    p: (Int, Bool)\n    y: Vector[Int, 3]\n\nenum AE:\n    Empty\n    Text(Str)\n    Flat(Int, Bool, Str)\n    Nested(Inner, Str)\n    Tup((Int, Bool, Int), Str)\n    AffTup(Str, (Int, Str))\n    DeepTup((Bool, (Inner, Str)), Str)\n    Vec(Vector[Bool, 2], Str)\n    Big(S, Str, Bool)\n\nextern \"C\":\n    def take_ae(x: AE) -> AE\n    def take_opt(x: Option[AE]) -> Option[AE]\n    def take_res(x: Result[AE, AE]) -> Result[AE, AE]\n    def take_rows(xs: List[AE]) -> List[AE]\n    def take_opt_rows(xs: List[Option[AE]]) -> List[Option[AE]]\n\nexport \"C\" def give_ae(x: AE) -> AE:\n    return x\n\nexport \"C\" def give_rows(xs: List[AE]) -> List[AE]:\n    return xs\n",
        )
        .unwrap();
        let ae = Ty::Enum("AE".to_string());
        assert_eq!(hir.externs[0].params, vec![ae.clone()]);
        assert_eq!(hir.externs[0].ret_ty, ae.clone());
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Option(Box::new(ae.clone()))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::Result(Box::new(ae.clone()), Box::new(ae.clone()))
        );
        assert_eq!(hir.externs[3].params, vec![Ty::List(Box::new(ae.clone()))]);
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(ae.clone()))))]
        );
        assert_eq!(hir.functions[0].ret_ty, ae);
        for bad in [
            // List field on an affine enum rejected.
            "enum Bad:\n    S(Str, List[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Affine structural tuple with an invalid struct element rejected.
            "struct Label:\n    text: Str\n    items: List[Int]\n\nenum Bad:\n    T(Str, (Label, Str))\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Nested Option/List fields rejected.
            "enum Bad:\n    O(Str, Option[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Nested invalid user enum field rejected.
            "enum Inner:\n    A(Option[Int])\n\nenum Bad:\n    N(Str, Inner)\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_nested_affine_tuple_enum_fields() {
        let hir = resolve_str(
            "struct Inner:\n    a: Int\n    b: Bool\n\nenum Ev:\n    Empty\n    Text(Str)\n    Pair(Int, Bool, Str)\n    Tup(Str, (Int, Str))\n    Deep((Bool, (Inner, Str)), Str)\n    Mix(Str, ((Int, Bool), (Vector[Bool, 2], Str)))\n\nextern \"C\":\n    def take(x: Ev) -> Ev\n    def take_opt(x: Option[Ev]) -> Option[Ev]\n    def take_res(x: Result[Ev, Ev]) -> Result[Ev, Ev]\n    def take_rows(xs: List[Ev]) -> List[Ev]\n    def take_opt_rows(xs: List[Option[Ev]]) -> List[Option[Ev]]\n    def take_nested(xs: List[List[Ev]]) -> List[List[Ev]]\n\nexport \"C\" def give(x: Ev) -> Ev:\n    return x\n\nexport \"C\" def give_rows(xs: List[Ev]) -> List[Ev]:\n    return xs\n",
        )
        .unwrap();
        let ev = Ty::Enum("Ev".to_string());
        assert_eq!(hir.externs[0].params, vec![ev.clone()]);
        assert_eq!(hir.externs[0].ret_ty, ev.clone());
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Option(Box::new(ev.clone()))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::Result(Box::new(ev.clone()), Box::new(ev.clone()))
        );
        assert_eq!(hir.externs[3].params, vec![Ty::List(Box::new(ev.clone()))]);
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(ev.clone()))))]
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(ev.clone()))))]
        );
        assert_eq!(hir.functions[0].ret_ty, ev);
        for bad in [
            // Option field rejected.
            "enum Bad:\n    S(Str, Option[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Invalid affine struct inside an affine tuple element rejected.
            "struct Label:\n    text: Str\n    items: List[Int]\n\nenum Bad:\n    T(Str, (Label, Str))\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // List inside an affine tuple element rejected.
            "enum Bad:\n    T(Str, (List[Int], Str))\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Invalid user enum inside an affine tuple element rejected.
            "enum Inner:\n    A(Option[Int])\n\nenum Bad:\n    T(Str, (Inner, Str))\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // List field on an affine enum rejected.
            "enum Bad:\n    T(Str, List[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_nested_scalar_affine_struct_fields() {
        let hir = resolve_str(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct Aff:\n    inr: Inner\n    pr: (Int, Bool, Int)\n    v: Vector[Bool, 2]\n    label: Str\n    flag: Bool\n\nextern \"C\":\n    def take(x: Aff) -> Aff\n    def take_list(xs: List[Aff]) -> List[Aff]\n    def take_opt(x: Option[Aff]) -> Option[Aff]\n    def take_res(x: Result[Aff, Inner]) -> Result[Aff, Inner]\n    def take_opt_rows(xs: List[Option[Aff]]) -> List[Option[Aff]]\n\nexport \"C\" def give(x: Aff) -> Aff:\n    return x\n\nexport \"C\" def give_list(xs: List[Aff]) -> List[Aff]:\n    return xs\n",
        )
        .unwrap();
        let aff = Ty::Struct("Aff".to_string());
        let inner = Ty::Struct("Inner".to_string());
        assert_eq!(hir.externs[0].params, vec![aff.clone()]);
        assert_eq!(hir.externs[0].ret_ty, aff.clone());
        assert_eq!(hir.externs[1].params, vec![Ty::List(Box::new(aff.clone()))]);
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Option(Box::new(aff.clone()))]
        );
        assert_eq!(hir.externs[2].ret_ty, Ty::Option(Box::new(aff.clone())));
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Result(Box::new(aff.clone()), Box::new(inner))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(aff.clone()))))]
        );
        assert_eq!(hir.functions[0].ret_ty, aff.clone());
        assert_eq!(hir.functions[1].ret_ty, Ty::List(Box::new(aff)));
        for bad in [
            // Option field rejected.
            "struct Bad:\n    opt: Option[Str]\n    tag: Str\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Affine structural tuple with an invalid struct element rejected.
            "struct Label:\n    text: Str\n    items: List[Int]\n\nstruct Bad:\n    pr: (Label, Str)\n    tag: Str\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // List field rejected.
            "struct Bad:\n    items: List[Int]\n    tag: Str\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Invalid user enum field rejected.
            "enum Inner:\n    A(Option[Int])\n\nstruct Bad:\n    e: Inner\n    tag: Str\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_affine_user_struct_values() {
        let hir = resolve_str(
            "struct Rec:\n    id: Int\n    name: Str\n\nstruct Packed:\n    flag: Bool\n    text: Str\n    extra: Str\n\nextern \"C\":\n    def take(x: Rec) -> Rec\n    def take_list(xs: List[Rec]) -> List[Rec]\n    def take_nested(xs: List[List[Packed]]) -> List[List[Packed]]\n    def take_opt_list(x: Option[List[Rec]]) -> Option[List[Rec]]\n    def take_opt(x: Option[Rec]) -> Option[Rec]\n    def take_res(x: Result[Rec, Packed]) -> Result[Rec, Packed]\n    def take_opt_rows(xs: List[Option[Rec]]) -> List[Option[Rec]]\n    def take_res_rows(xs: List[Result[Rec, Packed]]) -> List[Result[Rec, Packed]]\n    def take_opt_nested(x: Option[List[Option[Rec]]]) -> Option[List[Option[Rec]]]\n\nexport \"C\" def give(x: Rec) -> Rec:\n    return x\n\nexport \"C\" def give_opt(x: Option[Rec]) -> Option[Rec]:\n    return x\n\nexport \"C\" def give_list(xs: List[Rec]) -> List[Rec]:\n    return xs\n",
        )
        .unwrap();
        let rec = Ty::Struct("Rec".to_string());
        let packed = Ty::Struct("Packed".to_string());
        assert_eq!(hir.externs[0].params, vec![rec.clone()]);
        assert_eq!(hir.externs[0].ret_ty, rec.clone());
        assert_eq!(hir.externs[1].params, vec![Ty::List(Box::new(rec.clone()))]);
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(packed.clone()))))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(rec.clone()))))]
        );
        let param_id = hir.functions[0].params[0];
        assert_eq!(hir.functions[0].locals[param_id as usize].ty, rec.clone());
        assert_eq!(hir.functions[0].ret_ty, rec.clone());
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Option(Box::new(rec.clone()))]
        );
        assert_eq!(hir.externs[4].ret_ty, Ty::Option(Box::new(rec.clone())));
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::Result(Box::new(rec.clone()), Box::new(packed.clone()))]
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(rec.clone()))))]
        );
        assert_eq!(
            hir.externs[7].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(rec.clone()),
                Box::new(packed)
            )))]
        );
        assert_eq!(
            hir.externs[8].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(rec.clone())
            )))))]
        );
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::Option(Box::new(Ty::Struct("Rec".to_string())))
        );
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::List(Box::new(Ty::Struct("Rec".to_string())))
        );
        for bad in [
            "struct Rec:\n    id: Int\n    name: Str\n\nstruct Bad:\n    xs: List[Int]\n\nextern \"C\":\n    def bad(xs: List[Option[Option[Bad]]]) -> Int\n\ndef main():\n    print(0)\n",
            "struct Rec:\n    id: Int\n    names: List[Str]\n\nextern \"C\":\n    def bad(x: Rec) -> Rec\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_mixed_plain_user_struct_results() {
        let hir = resolve_str(
            "struct Rec:\n    id: Int\n    name: Str\n\nstruct Small:\n    v: Int\n\nextern \"C\":\n    def take_a(x: Result[Rec, Int]) -> Result[Rec, Int]\n    def take_b(x: Result[Bool, Small]) -> Result[Bool, Small]\n    def take_c(x: Result[Small, Bool]) -> Result[Small, Bool]\n    def take_rows(xs: List[Result[Small, Int]]) -> List[Result[Small, Int]]\n    def take_nested(xs: List[List[Result[Rec, Bool]]]) -> List[List[Result[Rec, Bool]]]\n    def take_opt_list(x: Option[List[Result[Int, Small]]]) -> Option[List[Result[Int, Small]]]\n    def take_d(x: Result[Option[List[Int]], Rec]) -> Result[Option[List[Int]], Rec]\n\nexport \"C\" def give_a(x: Result[Rec, Int]) -> Result[Rec, Int]:\n    return x\n\nexport \"C\" def give_rows(xs: List[Result[Bool, Small]]) -> List[Result[Bool, Small]]:\n    return xs\n",
        )
        .unwrap();
        let rec = Ty::Struct("Rec".to_string());
        let small = Ty::Struct("Small".to_string());
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Result(Box::new(rec.clone()), Box::new(Ty::Int))]
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Result(Box::new(Ty::Bool), Box::new(small.clone()))]
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Result(Box::new(small.clone()), Box::new(Ty::Bool))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(small.clone()),
                Box::new(Ty::Int)
            )))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(rec.clone()),
                Box::new(Ty::Bool)
            )))))]
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Int),
                Box::new(small)
            )))))]
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::Result(
                Box::new(Ty::Option(Box::new(Ty::List(Box::new(Ty::Int))))),
                Box::new(rec.clone())
            )]
        );
        for bad in [
            "struct Rec:\n    id: Int\n    name: Str\n\nextern \"C\":\n    def bad(x: Result[Rec, Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "struct Rec:\n    id: Int\n    name: Str\n\nextern \"C\":\n    def bad(x: Result[List[Int], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_vector_option_and_result_values() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_opt(x: Option[Vector[Int, 4]]) -> Option[Vector[Int, 4]]\n    def take_res(x: Result[Vector[Int, 4], Vector[Bool, 2]]) -> Result[Vector[Int, 4], Vector[Bool, 2]]\n    def take_opt_rows(xs: List[Option[Vector[Int, 4]]]) -> List[Option[Vector[Int, 4]]]\n    def take_res_rows(xs: List[Result[Vector[Int, 4], Vector[Bool, 2]]]) -> List[Result[Vector[Int, 4], Vector[Bool, 2]]]\n    def take_nested_rows(xs: List[List[Option[Vector[Bool, 1]]]]) -> List[List[Option[Vector[Bool, 1]]]]\n\nexport \"C\" def give_opt(x: Option[Vector[Int, 4]]) -> Option[Vector[Int, 4]]:\n    return x\n\nexport \"C\" def give_res(x: Result[Vector[Int, 4], Vector[Bool, 2]]) -> Result[Vector[Int, 4], Vector[Bool, 2]]:\n    return x\n",
        )
        .unwrap();
        let vec4 = Ty::Vector(Box::new(Ty::Int), 4);
        let vec2 = Ty::Vector(Box::new(Ty::Bool), 2);
        let vec1 = Ty::Vector(Box::new(Ty::Bool), 1);
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Option(Box::new(vec4.clone()))]
        );
        assert_eq!(hir.externs[0].ret_ty, Ty::Option(Box::new(vec4.clone())));
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Result(Box::new(vec4.clone()), Box::new(vec2.clone()))]
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(vec4.clone()))))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(vec4.clone()),
                Box::new(vec2.clone())
            )))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(vec1.clone())
            )))))]
        );
        let opt_param = hir.functions[0].params[0];
        assert_eq!(
            hir.functions[0].locals[opt_param as usize].ty,
            Ty::Option(Box::new(vec4.clone()))
        );
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::Result(Box::new(vec4), Box::new(vec2))
        );
        for bad in [
            "extern \"C\":\n    def bad(x: Result[Vector[Int, 4], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Option[Result[Vector[Int, 4], Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_tuple_values() {
        let wide = resolve_str(
            "extern \"C\":\n    def wide(x: (Int, Bool, Int)) -> (Bool, Int, Bool)\n    def wide_list(xs: List[(Int, Bool, Int)]) -> List[(Bool, Int, Bool)]\n    def wide_nested(xs: List[List[(Int, Int, Int)]]) -> List[List[(Int, Int, Int)]]\n    def wide_opt_list(x: Option[List[(Int, Bool, Int)]]) -> Option[List[(Int, Bool, Int)]]\n\nexport \"C\" def echo_wide(x: (Int, Bool, Int)) -> (Int, Bool, Int):\n    return x\n\nexport \"C\" def make_wide() -> (Bool, Int, Bool):\n    return (True, 2, False)\n",
        )
        .unwrap();
        let triple = Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int]);
        let out_triple = Ty::Tuple(vec![Ty::Bool, Ty::Int, Ty::Bool]);
        assert_eq!(wide.externs[0].params, vec![triple.clone()]);
        assert_eq!(wide.externs[0].ret_ty, out_triple);
        assert_eq!(
            wide.externs[1].params,
            vec![Ty::List(Box::new(triple.clone()))]
        );
        assert_eq!(
            wide.externs[1].ret_ty,
            Ty::List(Box::new(out_triple.clone()))
        );
        assert_eq!(
            wide.externs[2].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::Int,
                Ty::Int
            ])))))]
        );
        assert_eq!(
            wide.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(triple.clone()))))]
        );
        let param_id = wide.functions[0].params[0];
        assert_eq!(wide.functions[0].locals[param_id as usize].ty, triple);
        assert_eq!(
            wide.functions[0].ret_ty,
            Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int])
        );
        assert_eq!(wide.functions[1].ret_ty, out_triple);
        // D420: wide scalar tuples are accepted as Option/Result payloads and
        // list rows.
        let wide_payloads = resolve_str(
            "extern \"C\":\n    def take_opt(x: Option[(Int, Bool, Int)]) -> Option[(Int, Bool, Int)]\n    def take_res(x: Result[(Int, Bool, Int), (Bool, Int)]) -> Result[(Int, Bool, Int), (Bool, Int)]\n    def take_opt_rows(xs: List[Option[(Int, Bool, Int)]]) -> List[Option[(Int, Bool, Int)]]\n    def take_res_rows(xs: List[Result[(Int, Bool, Int), (Bool, Int)]]) -> List[Result[(Int, Bool, Int), (Bool, Int)]]\n\nexport \"C\" def give_opt(x: Option[(Int, Bool, Int)]) -> Option[(Int, Bool, Int)]:\n    return x\n\nexport \"C\" def give_res(x: Result[(Int, Bool, Int), (Bool, Int)]) -> Result[(Int, Bool, Int), (Bool, Int)]:\n    return x\n",
        )
        .unwrap();
        let triple = Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int]);
        let bool_int = Ty::Tuple(vec![Ty::Bool, Ty::Int]);
        assert_eq!(
            wide_payloads.externs[0].params,
            vec![Ty::Option(Box::new(triple.clone()))]
        );
        assert_eq!(
            wide_payloads.externs[1].params,
            vec![Ty::Result(
                Box::new(triple.clone()),
                Box::new(bool_int.clone())
            )]
        );
        assert_eq!(
            wide_payloads.externs[2].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(triple.clone()))))]
        );
        assert_eq!(
            wide_payloads.externs[3].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(triple.clone()),
                Box::new(bool_int.clone())
            )))]
        );
        assert_eq!(
            wide_payloads.functions[0].ret_ty,
            Ty::Option(Box::new(triple))
        );
        assert_eq!(
            wide_payloads.functions[1].ret_ty,
            Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Int])),
                Box::new(bool_int)
            )
        );
        for bad in [
            "extern \"C\":\n    def bad(x: Option[(Int, List[Str])]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(xs: List[Option[(Int, List[Str])]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Result[(Int, List[Str]), Int]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: (Int, (Bool, List[Str]))) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Option[(Int, (List[Str], Int))]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
        // D428: affine structural tuples are C-ABI values, list elements,
        // and Option/Result payloads/rows.
        let affine_hir = resolve_str(
            "extern \"C\":\n    def take(x: (Int, Str)) -> (Str, Int)\n    def take_mix(x: (Int, (Str, Bool))) -> (Bool, (Str, Int))\n    def take_list(xs: List[(Int, Str)]) -> List[(Str, Int)]\n    def take_opt(x: Option[(Int, Str)]) -> Option[(Str, Int)]\n    def take_opt_list(x: Option[List[Option[(Int, Str)]]]) -> Option[List[Option[(Str, Int)]]]\n    def take_res(x: Result[(Int, Str), (Bool, Str, Int)]) -> Result[(Str, Int), (Int, Bool, Str)]\n    def take_res_rows(xs: List[Result[(Int, Str), (Bool, Str, Int)]]) -> List[Result[(Int, Str), (Bool, Str, Int)]]\n\nexport \"C\" def give(x: (Int, Str)) -> (Int, Str):\n    return x\n\nexport \"C\" def give_opt(x: Option[(Int, Str)]) -> Option[(Int, Str)]:\n    return x\n",
        )
        .unwrap();
        let int_str = Ty::Tuple(vec![Ty::Int, Ty::Str]);
        let str_int = Ty::Tuple(vec![Ty::Str, Ty::Int]);
        let nested_mix = Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Str, Ty::Bool])]);
        let nested_out = Ty::Tuple(vec![Ty::Bool, Ty::Tuple(vec![Ty::Str, Ty::Int])]);
        let wide_res = Ty::Tuple(vec![Ty::Bool, Ty::Str, Ty::Int]);
        let wide_res_out = Ty::Tuple(vec![Ty::Int, Ty::Bool, Ty::Str]);
        assert_eq!(affine_hir.externs[0].params, vec![int_str.clone()]);
        assert_eq!(affine_hir.externs[0].ret_ty, str_int.clone());
        assert_eq!(affine_hir.externs[1].params, vec![nested_mix.clone()]);
        assert_eq!(affine_hir.externs[1].ret_ty, nested_out.clone());
        assert_eq!(
            affine_hir.externs[2].params,
            vec![Ty::List(Box::new(int_str.clone()))]
        );
        assert_eq!(
            affine_hir.externs[2].ret_ty,
            Ty::List(Box::new(str_int.clone()))
        );
        assert_eq!(
            affine_hir.externs[3].params,
            vec![Ty::Option(Box::new(int_str.clone()))]
        );
        assert_eq!(
            affine_hir.externs[3].ret_ty,
            Ty::Option(Box::new(str_int.clone()))
        );
        assert_eq!(
            affine_hir.externs[4].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(int_str.clone())
            )))))]
        );
        assert_eq!(
            affine_hir.externs[5].params,
            vec![Ty::Result(
                Box::new(int_str.clone()),
                Box::new(wide_res.clone())
            )]
        );
        assert_eq!(
            affine_hir.externs[5].ret_ty,
            Ty::Result(Box::new(str_int.clone()), Box::new(wide_res_out.clone()))
        );
        assert_eq!(affine_hir.functions[0].ret_ty, int_str.clone());
        assert_eq!(
            affine_hir.functions[1].ret_ty,
            Ty::Option(Box::new(int_str.clone()))
        );
        // D423: nested scalar structural tuples are C-ABI values, list
        // elements, and Option/Result payloads.
        let nested_hir = resolve_str(
            "extern \"C\":\n    def take_nested(x: (Int, (Bool, Int))) -> ((Bool, Int), Int)\n    def take_nested_rows(xs: List[(Int, (Bool, Int))]) -> List[((Bool, Int), Int)]\n    def take_nested_opt(x: Option[(Int, (Bool, Int))]) -> Option[((Bool, Int), Int)]\n    def take_nested_res(x: Result[(Int, (Bool, Int)), ((Bool, Int), Int)]) -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]\n\nexport \"C\" def give_nested(x: (Int, (Bool, Int))) -> (Int, (Bool, Int)):\n    return x\n\nexport \"C\" def give_nested_opt(x: Option[(Int, (Bool, Int))]) -> Option[(Int, (Bool, Int))]:\n    return x\n",
        )
        .unwrap();
        let nested = Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, Ty::Int])]);
        let nested_out = Ty::Tuple(vec![Ty::Tuple(vec![Ty::Bool, Ty::Int]), Ty::Int]);
        assert_eq!(nested_hir.externs[0].params, vec![nested.clone()]);
        assert_eq!(nested_hir.externs[0].ret_ty, nested_out.clone());
        assert_eq!(
            nested_hir.externs[1].params,
            vec![Ty::List(Box::new(nested.clone()))]
        );
        assert_eq!(
            nested_hir.externs[1].ret_ty,
            Ty::List(Box::new(nested_out.clone()))
        );
        assert_eq!(
            nested_hir.externs[2].params,
            vec![Ty::Option(Box::new(nested.clone()))]
        );
        assert_eq!(
            nested_hir.externs[2].ret_ty,
            Ty::Option(Box::new(nested_out.clone()))
        );
        assert_eq!(
            nested_hir.externs[3].params,
            vec![Ty::Result(
                Box::new(nested.clone()),
                Box::new(nested_out.clone())
            )]
        );
        assert_eq!(nested_hir.functions[0].ret_ty, nested);
        assert_eq!(
            nested_hir.functions[1].ret_ty,
            Ty::Option(Box::new(nested.clone()))
        );
        let hir = resolve_str(
            "extern \"C\":\n    def take(x: (Int, Bool)) -> (Bool, Int)\n    def take_list(xs: List[(Int, Bool)]) -> List[(Bool, Int)]\n    def take_nested(xs: List[List[(Bool, Bool)]]) -> List[List[(Bool, Bool)]]\n    def take_opt_list(x: Option[List[(Int, Int)]]) -> Option[List[(Int, Int)]]\n    def take_opt_tup(x: Option[(Int, Bool)]) -> Option[(Bool, Int)]\n    def take_res_tup(x: Result[(Int, Bool), (Bool, Int)]) -> Result[(Bool, Bool), (Int, Int)]\n    def take_opt_tup_list(xs: List[Option[(Int, Bool)]]) -> List[Option[(Bool, Int)]]\n    def take_res_tup_list(xs: List[Result[(Int, Bool), (Bool, Int)]]) -> List[Result[(Bool, Bool), (Int, Int)]]\n    def take_opt_res_tup_list(x: Option[List[Result[(Int, Bool), (Bool, Int)]]]) -> Option[List[Result[(Bool, Bool), (Int, Int)]]]\n\nexport \"C\" def give(x: (Bool, Bool)) -> (Int, Bool):\n    return (1, True)\n\nexport \"C\" def give_list(xs: List[(Bool, Int)]) -> List[(Int, Bool)]:\n    return [(1, True)]\n\nexport \"C\" def give_opt_tup(x: Option[(Bool, Bool)]) -> Option[(Int, Bool)]:\n    return Some((1, True))\n\nexport \"C\" def give_res_tup(x: Result[(Int, Bool), (Bool, Int)]) -> Result[(Bool, Int), (Int, Bool)]:\n    return Ok((True, 2))\n\nexport \"C\" def give_opt_tup_list(xs: List[Option[(Bool, Bool)]]) -> List[Option[(Int, Bool)]]:\n    return [Some((1, True)), None]\n\nexport \"C\" def give_res_tup_list(xs: List[Result[(Int, Bool), (Bool, Int)]]) -> List[Result[(Bool, Int), (Int, Bool)]]:\n    return [Ok((True, 2)), Err((1, False))]\n",
        )
        .unwrap();
        let bool_int = Ty::Tuple(vec![Ty::Bool, Ty::Int]);
        let bool_bool = Ty::Tuple(vec![Ty::Bool, Ty::Bool]);
        let int_out = Ty::Tuple(vec![Ty::Int, Ty::Bool]);
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::Tuple(vec![Ty::Int, Ty::Bool])]
        );
        assert_eq!(hir.externs[0].ret_ty, bool_int);
        let param_id = hir.functions[0].params[0];
        assert_eq!(
            hir.functions[0].locals[param_id as usize].ty,
            bool_bool.clone()
        );
        assert_eq!(hir.functions[0].ret_ty, int_out);
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::List(Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int])))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(bool_bool.clone()))))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::Int
            ])))))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Option(Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])))]
        );
        assert_eq!(
            hir.externs[4].ret_ty,
            Ty::Option(Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int])))
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int]))
            )]
        );
        assert_eq!(
            hir.externs[5].ret_ty,
            Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Int]))
            )
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::Bool
            ])))))]
        );
        assert_eq!(
            hir.externs[6].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Bool,
                Ty::Int
            ])))))
        );
        assert_eq!(
            hir.externs[7].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int]))
            )))]
        );
        assert_eq!(
            hir.externs[7].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Int]))
            )))
        );
        assert_eq!(
            hir.externs[8].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int]))
            )))))]
        );
        assert_eq!(
            hir.externs[8].ret_ty,
            Ty::Option(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Int]))
            )))))
        );
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::List(Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])))
        );
        let opt_param = hir.functions[2].params[0];
        assert_eq!(
            hir.functions[2].locals[opt_param as usize].ty,
            Ty::Option(Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Bool])))
        );
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::Option(Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])))
        );
        let res_param = hir.functions[3].params[0];
        assert_eq!(
            hir.functions[3].locals[res_param as usize].ty,
            Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int]))
            )
        );
        assert_eq!(
            hir.functions[3].ret_ty,
            Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int])),
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool]))
            )
        );
        let opt_list_param = hir.functions[4].params[0];
        assert_eq!(
            hir.functions[4].locals[opt_list_param as usize].ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Bool,
                Ty::Bool
            ])))))
        );
        assert_eq!(
            hir.functions[4].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Tuple(vec![
                Ty::Int,
                Ty::Bool
            ])))))
        );
        let res_list_param = hir.functions[5].params[0];
        assert_eq!(
            hir.functions[5].locals[res_list_param as usize].ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool])),
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int]))
            )))
        );
        assert_eq!(
            hir.functions[5].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Tuple(vec![Ty::Bool, Ty::Int])),
                Box::new(Ty::Tuple(vec![Ty::Int, Ty::Bool]))
            )))
        );
        for bad in [
            "extern \"C\":\n    def bad(x: List[(Int, List[Str])]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: (Int, List[Str])) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: List[Option[(Int, List[Str])]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: List[Result[(Int, List[Str]), Int]]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Option[(Int, List[Str])]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Result[(Int, List[Str]), Int]) -> Int\n\ndef main():\n    print(0)\n",
            "export \"C\" def bad() -> List[Option[(Int, List[Str])]]:\n    return []\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_struct_values() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nstruct Triple:\n    a: Int\n    b: Int\n    c: Bool\n\nextern \"C\":\n    def take_point(p: Point) -> Point\n    def take_flag(f: Flag) -> Flag\n    def take_triple(t: Triple) -> Triple\n\nexport \"C\" def give_point(p: Point) -> Point:\n    return p\n\nexport \"C\" def give_flag(f: Flag) -> Flag:\n    return f\n\nexport \"C\" def give_triple(t: Triple) -> Triple:\n    return t\n",
        )
        .unwrap();
        let point = Ty::Struct("Point".to_string());
        let flag = Ty::Struct("Flag".to_string());
        let triple = Ty::Struct("Triple".to_string());
        assert_eq!(hir.externs[0].params, vec![point.clone()]);
        assert_eq!(hir.externs[0].ret_ty, point);
        assert_eq!(hir.externs[1].params, vec![flag.clone()]);
        assert_eq!(hir.externs[1].ret_ty, flag);
        assert_eq!(hir.externs[2].params, vec![triple.clone()]);
        assert_eq!(hir.externs[2].ret_ty, triple);
        assert_eq!(hir.functions[0].ret_ty, point);
        assert_eq!(hir.functions[1].ret_ty, flag);
        assert_eq!(hir.functions[2].ret_ty, triple);
        let hir_lists = resolve_str(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nstruct Triple:\n    a: Int\n    b: Int\n    c: Bool\n\nextern \"C\":\n    def take_list(xs: List[Point]) -> List[Point]\n    def take_nested(xs: List[List[Point]]) -> List[List[Flag]]\n    def take_opt_list(x: Option[List[Point]]) -> Option[List[Flag]]\n    def take_triples(xs: List[Triple]) -> List[Triple]\n\nexport \"C\" def give_list(xs: List[Point]) -> List[Point]:\n    return xs\n\nexport \"C\" def give_opt_list(x: Option[List[Point]]) -> Option[List[Point]]:\n    return x\n",
        )
        .unwrap();
        assert_eq!(
            hir_lists.externs[0].params,
            vec![Ty::List(Box::new(Ty::Struct("Point".to_string())))]
        );
        assert_eq!(
            hir_lists.externs[0].ret_ty,
            Ty::List(Box::new(Ty::Struct("Point".to_string())))
        );
        assert_eq!(
            hir_lists.externs[1].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Struct(
                "Point".to_string()
            )))))]
        );
        assert_eq!(
            hir_lists.externs[1].ret_ty,
            Ty::List(Box::new(Ty::List(Box::new(Ty::Struct("Flag".to_string())))))
        );
        assert_eq!(
            hir_lists.externs[2].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Struct(
                "Point".to_string()
            )))))]
        );
        assert_eq!(
            hir_lists.functions[1].ret_ty,
            Ty::Option(Box::new(Ty::List(Box::new(Ty::Struct(
                "Point".to_string()
            )))))
        );
        assert_eq!(
            hir_lists.externs[3].params,
            vec![Ty::List(Box::new(Ty::Struct("Triple".to_string())))]
        );
        assert_eq!(
            hir_lists.externs[3].ret_ty,
            Ty::List(Box::new(Ty::Struct("Triple".to_string())))
        );
        let hir_payloads = resolve_str(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nextern \"C\":\n    def take_opt(p: Option[Point]) -> Option[Point]\n    def take_res(r: Result[Point, Flag]) -> Result[Flag, Point]\n\nexport \"C\" def give_opt(p: Option[Flag]) -> Option[Flag]:\n    return p\n\nexport \"C\" def give_res(r: Result[Point, Point]) -> Result[Point, Point]:\n    return r\n",
        )
        .unwrap();
        assert_eq!(
            hir_payloads.externs[0].params,
            vec![Ty::Option(Box::new(Ty::Struct("Point".to_string())))]
        );
        assert_eq!(
            hir_payloads.externs[1].ret_ty,
            Ty::Result(
                Box::new(Ty::Struct("Flag".to_string())),
                Box::new(Ty::Struct("Point".to_string()))
            )
        );
        assert_eq!(
            hir_payloads.functions[0].ret_ty,
            Ty::Option(Box::new(Ty::Struct("Flag".to_string())))
        );
        assert_eq!(
            hir_payloads.functions[1].ret_ty,
            Ty::Result(
                Box::new(Ty::Struct("Point".to_string())),
                Box::new(Ty::Struct("Point".to_string()))
            )
        );
        let hir_rows = resolve_str(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nextern \"C\":\n    def take_opts(xs: List[Option[Point]]) -> List[Option[Flag]]\n    def take_nested(xs: List[List[Option[Point]]]) -> List[List[Option[Point]]]\n    def take_opt_list(x: Option[List[Option[Point]]]) -> Option[List[Option[Point]]]\n    def take_res(xs: List[Result[Point, Flag]]) -> List[Result[Flag, Point]]\n    def take_opt_res_list(x: Option[List[Result[Point, Flag]]]) -> Option[List[Result[Point, Flag]]]\n\nexport \"C\" def give_opts(xs: List[Option[Point]]) -> List[Option[Point]]:\n    return xs\n\nexport \"C\" def give_res(xs: List[Result[Point, Flag]]) -> List[Result[Point, Flag]]:\n    return xs\n",
        )
        .unwrap();
        assert_eq!(
            hir_rows.externs[0].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Struct(
                "Point".to_string()
            )))))]
        );
        assert_eq!(
            hir_rows.externs[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Struct(
                "Flag".to_string()
            )))))
        );
        assert_eq!(
            hir_rows.externs[3].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Struct("Point".to_string())),
                Box::new(Ty::Struct("Flag".to_string()))
            )))]
        );
        assert_eq!(
            hir_rows.functions[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Struct(
                "Point".to_string()
            )))))
        );
        assert_eq!(
            hir_rows.functions[1].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Struct("Point".to_string())),
                Box::new(Ty::Struct("Flag".to_string()))
            )))
        );
        // D420: wide scalar structs are accepted as Option/Result payloads
        // and list rows.
        let wide_payloads = resolve_str(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Triple:\n    a: Int\n    b: Bool\n    c: Int\n\nextern \"C\":\n    def take_opt(p: Option[Triple]) -> Option[Triple]\n    def take_res(r: Result[Triple, Point]) -> Result[Point, Triple]\n    def take_opt_rows(xs: List[Option[Triple]]) -> List[Option[Triple]]\n    def take_res_rows(xs: List[Result[Triple, Point]]) -> List[Result[Point, Triple]]\n\nexport \"C\" def give_opt(p: Option[Triple]) -> Option[Triple]:\n    return p\n\nexport \"C\" def give_res(r: Result[Triple, Point]) -> Result[Triple, Point]:\n    return r\n",
        )
        .unwrap();
        let point_ty = Ty::Struct("Point".to_string());
        let triple_ty = Ty::Struct("Triple".to_string());
        assert_eq!(
            wide_payloads.externs[0].params,
            vec![Ty::Option(Box::new(triple_ty.clone()))]
        );
        assert_eq!(
            wide_payloads.externs[1].ret_ty,
            Ty::Result(Box::new(point_ty.clone()), Box::new(triple_ty.clone()))
        );
        assert_eq!(
            wide_payloads.externs[2].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(triple_ty.clone()))))]
        );
        assert_eq!(
            wide_payloads.externs[3].ret_ty,
            Ty::List(Box::new(Ty::Result(
                Box::new(point_ty.clone()),
                Box::new(triple_ty.clone())
            )))
        );
        assert_eq!(
            wide_payloads.functions[0].ret_ty,
            Ty::Option(Box::new(triple_ty.clone()))
        );
        assert_eq!(
            wide_payloads.functions[1].ret_ty,
            Ty::Result(Box::new(triple_ty), Box::new(point_ty))
        );
        for bad in [
            "struct Label:\n    xs: List[Str]\n\nextern \"C\":\n    def bad(p: Label) -> Int\n\ndef main():\n    print(0)\n",
            "struct Label:\n    xs: List[Str]\n\nexport \"C\" def bad() -> List[Label]:\n    return []\n",
            "struct Label:\n    xs: List[Str]\n\nextern \"C\":\n    def bad(xs: List[Label]) -> Int\n\ndef main():\n    print(0)\n",
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Label:\n    xs: List[Str]\n\nextern \"C\":\n    def bad(xs: List[Option[Label]]) -> Int\n\ndef main():\n    print(0)\n",
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Label:\n    xs: List[Str]\n\nextern \"C\":\n    def bad(xs: List[Result[Point, Label]]) -> Int\n\ndef main():\n    print(0)\n",
            "struct Label:\n    xs: List[Str]\n\nextern \"C\":\n    def bad(p: Option[Label]) -> Int\n\ndef main():\n    print(0)\n",
            "struct Label:\n    xs: List[Str]\n\nextern \"C\":\n    def bad(r: Result[Label, Label]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_nested_scalar_struct_fields() {
        let hir = resolve_str(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct Pair:\n    x: (Int, Bool)\n    y: Vector[Int, 3]\n\nstruct S:\n    p: Pair\n    q: Bool\n    z: Int\n\nstruct One:\n    v: Int\n\nstruct S1:\n    o: One\n\nextern \"C\":\n    def take_s(p: S) -> S\n    def take_opt(x: Option[S]) -> Option[S]\n    def take_res(x: Result[S, S]) -> Result[S, S]\n    def take_rows(xs: List[S]) -> List[S]\n    def take_s1(x: S1) -> S1\n\nexport \"C\" def give_s(p: S) -> S:\n    return p\n\nexport \"C\" def give_rows(xs: List[S]) -> List[S]:\n    return xs\n\nexport \"C\" def give_opt(x: Option[S]) -> Option[S]:\n    return x\n\nexport \"C\" def give_s1(x: S1) -> S1:\n    return x\n",
        )
        .unwrap();
        let s_ty = Ty::Struct("S".to_string());
        let s1_ty = Ty::Struct("S1".to_string());
        assert_eq!(hir.externs[0].params, vec![s_ty.clone()]);
        assert_eq!(hir.externs[0].ret_ty, s_ty);
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Option(Box::new(s_ty.clone()))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::Result(Box::new(s_ty.clone()), Box::new(s_ty.clone()))
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::List(Box::new(s_ty.clone()))]
        );
        assert_eq!(hir.externs[4].params, vec![s1_ty.clone()]);
        assert_eq!(hir.externs[4].ret_ty, s1_ty);
        assert_eq!(hir.functions[0].ret_ty, s_ty);
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::List(Box::new(Ty::Struct("S".to_string())))
        );
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::Option(Box::new(Ty::Struct("S".to_string())))
        );
        let scalar_hir = resolve_str(
            "enum SE:\n    A\n\nstruct Wrap:\n    e: SE\n\nextern \"C\":\n    def take(x: Wrap) -> Wrap\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        assert_eq!(
            scalar_hir.externs[0].params,
            vec![Ty::Struct("Wrap".to_string())]
        );
        for bad in [
            // Nested Option/Result field rejected.
            "struct Inner:\n    a: Int\n\nstruct Wrap:\n    o: Option[Int]\n\nextern \"C\":\n    def bad(x: Wrap) -> Int\n\ndef main():\n    print(0)\n",
            "struct Inner:\n    a: Int\n\nstruct Wrap:\n    r: Result[Inner, Inner]\n\nextern \"C\":\n    def bad(x: Wrap) -> Int\n\ndef main():\n    print(0)\n",
            // Nested affine structural tuple with invalid struct element rejected.
            "struct Label:\n    xs: Str\n    items: List[Int]\n\nstruct Wrap:\n    t: (Label, Str)\n\nextern \"C\":\n    def bad(x: Wrap) -> Int\n\ndef main():\n    print(0)\n",
            // Nested list field rejected.
            "struct Wrap:\n    xs: List[Int]\n\nextern \"C\":\n    def bad(xs: List[Wrap]) -> Int\n\ndef main():\n    print(0)\n",
            // Nested list field in Option/Result payload rejected.
            "struct Wrap:\n    items: List[Int]\n\nextern \"C\":\n    def bad(x: Option[Wrap]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_nested_scalar_enum_fields() {
        let hir = resolve_str(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct S:\n    p: (Int, Bool)\n    y: Vector[Int, 3]\n\nenum E:\n    Empty\n    Flat(Int, Bool)\n    Nested(Inner, Int)\n    Tup((Int, Bool, Int))\n    Vec(Vector[Bool, 2])\n    Big(S, Bool)\n\nextern \"C\":\n    def take_e(x: E) -> E\n    def take_opt(x: Option[E]) -> Option[E]\n    def take_res(x: Result[E, E]) -> Result[E, E]\n    def take_rows(xs: List[E]) -> List[E]\n    def take_opt_rows(xs: List[Option[E]]) -> List[Option[E]]\n\nexport \"C\" def give_e(x: E) -> E:\n    return x\n\nexport \"C\" def give_rows(xs: List[E]) -> List[E]:\n    return xs\n",
        )
        .unwrap();
        let e_ty = Ty::Enum("E".to_string());
        assert_eq!(hir.externs[0].params, vec![e_ty.clone()]);
        assert_eq!(hir.externs[0].ret_ty, e_ty);
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::Option(Box::new(e_ty.clone()))]
        );
        assert_eq!(
            hir.externs[2].ret_ty,
            Ty::Result(Box::new(e_ty.clone()), Box::new(e_ty.clone()))
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::List(Box::new(e_ty.clone()))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(e_ty.clone()))))]
        );
        assert_eq!(hir.functions[0].ret_ty, e_ty);
        let scalar_hir = resolve_str(
            "enum Inner:\n    A\n\nenum Bad:\n    N(Inner)\n\nextern \"C\":\n    def take(x: Bad) -> Bad\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        assert_eq!(
            scalar_hir.externs[0].params,
            vec![Ty::Enum("Bad".to_string())]
        );
        for bad in [
            // Struct with a list field as an enum variant field rejected.
            "struct Label:\n    text: Str\n    items: List[Int]\n\nenum Bad:\n    S(Label)\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Affine structural tuple with an affine struct element rejected.
            "struct Label:\n    text: Str\n    items: List[Int]\n\nenum Bad:\n    T((Label, Str))\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Nested Option/List fields rejected.
            "enum Bad:\n    O(Option[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            "enum Bad:\n    L(List[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Nested aggregate enum rejected inside an Option payload.
            "struct Label:\n    text: Str\n    items: List[Int]\n\nenum Bad:\n    S(Label)\n\nextern \"C\":\n    def bad(x: Option[Bad]) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_affine_enum_lists() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_opts(xs: List[Option[Str]]) -> List[Option[Str]]\n    def take_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]\n    def take_opt_opts(x: Option[List[Option[Str]]]) -> Option[List[Option[Str]]]\n    def take_opt_res(x: Option[List[Result[Str, Str]]]) -> Option[List[Result[Str, Str]]]\n    def take_deep_opts(xs: List[List[Option[Str]]]) -> List[List[Option[Str]]]\n    def take_deep_res(xs: List[List[Result[Str, Str]]]) -> List[List[Result[Str, Str]]]\n    def take_opt_deep(x: Option[List[List[Option[Str]]]]) -> Option[List[List[Option[Str]]]]\n\nexport \"C\" def give_opts(xs: List[Option[Str]]) -> List[Option[Str]]:\n    return xs\n\nexport \"C\" def give_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]:\n    return xs\n\nexport \"C\" def give_opt_opts(x: Option[List[Option[Str]]]) -> Option[List[Option[Str]]]:\n    return x\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::Str))))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Str))))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Str)
            )))]
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::Str)
            )))))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Str)
            )))))]
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::Str))))
        );
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::List(Box::new(Ty::Result(Box::new(Ty::Str), Box::new(Ty::Str))))
        );
        assert_eq!(
            hir.functions[2].ret_ty,
            Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(Box::new(Ty::Str))))))
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::Str)
            )))))]
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Result(
                Box::new(Ty::Str),
                Box::new(Ty::Str)
            )))))]
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::List(
                Box::new(Ty::Option(Box::new(Ty::Str)))
            )))))]
        );
    }

    #[test]
    fn resolves_c_abi_option_list_elements() {
        let hir = resolve_str(
            "extern \"C\":\n    def take_rows(xs: List[Option[List[Int]]]) -> List[Option[List[Str]]]\n    def take_deep(xs: List[List[Option[List[Int]]]]) -> List[Option[List[Option[Str]]]]\n    def take_opt(x: Option[List[Option[List[Int]]]]) -> Option[List[Option[List[Str]]]]\n\nexport \"C\" def give(xs: List[Option[List[Int]]]) -> List[Option[List[Int]]]:\n    return xs\n",
        )
        .unwrap();
        assert_eq!(
            hir.externs[0].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(Ty::List(
                Box::new(Ty::Int)
            )))))]
        );
        assert_eq!(
            hir.externs[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::List(Box::new(Ty::Str))))))
        );
        assert_eq!(
            hir.externs[1].params,
            vec![Ty::List(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::List(Box::new(Ty::Int)))
            )))))]
        );
        assert_eq!(
            hir.externs[1].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::List(Box::new(
                Ty::Option(Box::new(Ty::Str))
            ))))))
        );
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Option(Box::new(Ty::List(Box::new(Ty::Option(
                Box::new(Ty::List(Box::new(Ty::Int)))
            )))))]
        );
        assert_eq!(
            hir.functions[0].ret_ty,
            Ty::List(Box::new(Ty::Option(Box::new(Ty::List(Box::new(Ty::Int))))))
        );
    }

    #[test]
    fn resolves_struct_methods_and_receiver_modes() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef Point.norm(self: ref Point) -> Int:\n    return self.x + self.y\n\ndef Point.bump(self: mut ref Point, dx: Int):\n    self = Point(self.x + dx, self.y)\n\ndef Point.zero(self: Point) -> Point:\n    return Point(0, 0)\n\ndef main():\n    p = Point(1, 2)\n    print(p.norm())\n    p.bump(3)\n    q = p.zero()\n    print(q.norm())\n",
        )
        .unwrap();
        assert_eq!(hir.functions.len(), 4);
        assert_eq!(hir.functions[0].name, "Point.norm");
        assert_eq!(hir.functions[1].name, "Point.bump");
        assert_eq!(
            hir.functions[1].locals[0].kind,
            LocalKind::ParamRef { mutable: true }
        );
        assert_eq!(hir.functions[2].locals[0].kind, LocalKind::ParamValue);
        let main = &hir.functions[3];
        match &main.body[0] {
            hir::Stmt::Block { body, .. } => {
                let mut found_call = false;
                for stmt in body {
                    if let hir::Stmt::Expr(expr) = stmt
                        && let hir::ExprKind::Call {
                            callee: Callee::Print,
                            args,
                            ..
                        } = &expr.kind
                        && let hir::ExprKind::Call { args: inner, .. } = &args[0].kind
                    {
                        assert_eq!(inner.len(), 1, "receiver becomes the first argument");
                        found_call = true;
                    }
                }
                assert!(found_call, "expected a resolved method call");
            }
            other => panic!("unexpected main body: {other:?}"),
        }
    }

    #[test]
    fn rejects_invalid_method_declarations_and_calls() {
        let diags = resolve_str(
            "def Point.norm(self: ref Point) -> Int:\n    return 0\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("unknown type `Point`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.bad(self: ref Int) -> Int:\n    return 0\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("receiver `self`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.bad(x: Int, self: Point) -> Int:\n    return 0\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("only be the first parameter"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.norm(self: ref Point) -> Int:\n    return 0\n\ndef Point.norm(self: ref Point) -> Int:\n    return 1\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("duplicate member"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.clone(self: ref Point) -> Point:\n    return self.clone()\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("reserved method name"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\nexport \"C\" def Point.add(self: Point) -> Int:\n    return self.x\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("cannot be exported"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.norm(self: ref Point) -> Int:\n    return self.x\n\ndef main():\n    p = Point(1)\n    print(p.missing())\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("has no method `missing`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.norm(self: ref Point) -> Int:\n    return self.x\n\ndef main():\n    print((1).norm())\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("has no methods"))
        );
    }

    #[test]
    fn resolves_enum_methods_and_rejects_invalid() {
        let hir = resolve_str(
            "enum Shape:\n    Circle(Int)\n    Empty\n\ndef Shape.area(self: ref Shape) -> Int:\n    match self:\n        case Shape.Circle(r):\n            return r\n        case Shape.Empty:\n            return 0\n\ndef Shape.reset(self: mut ref Shape):\n    self = Shape.Empty\n\ndef Shape.mag(self: Shape) -> Int:\n    return 7\n\ndef main():\n    s = Shape.Circle(2)\n    print(s.area())\n    print(s.mag())\n    s.reset()\n    print(s.area())\n",
        )
        .unwrap();
        let area = hir
            .functions
            .iter()
            .find(|f| f.name == "Shape.area")
            .expect("Shape.area lowered");
        assert!(matches!(
            area.locals[0].kind,
            LocalKind::ParamRef { mutable: false }
        ));
        let reset = hir
            .functions
            .iter()
            .find(|f| f.name == "Shape.reset")
            .expect("Shape.reset lowered");
        assert!(matches!(
            reset.locals[0].kind,
            LocalKind::ParamRef { mutable: true }
        ));
        let mag = hir
            .functions
            .iter()
            .find(|f| f.name == "Shape.mag")
            .expect("Shape.mag lowered");
        assert_eq!(mag.locals[0].kind, LocalKind::ParamValue);

        let diags = resolve_str(
            "enum Shape:\n    A\n\ndef Shape.bad(self: ref Int) -> Int:\n    return 0\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("receiver `self`"))
        );

        let diags = resolve_str(
            "enum Shape:\n    A\n\ndef Shape.bad(self: ref Shape) -> Int:\n    return 0\n\ndef Shape.bad(self: ref Shape) -> Int:\n    return 1\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("duplicate member"))
        );

        let diags = resolve_str(
            "enum Shape:\n    A\n\ndef Shape.ok(self: ref Shape) -> Int:\n    return 0\n\ndef main():\n    s = Shape.A\n    print(s.missing())\n",
        )
        .unwrap_err();
        assert!(
            diags.iter().any(|d| d.code == Code::Name
                && d.message.contains("enum `Shape` has no method `missing`"))
        );

        let diags = resolve_str(
            "enum Shape:\n    A\n\nexport \"C\" def Shape.bad(self: Shape) -> Int:\n    return 0\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Extern && d.message.contains("cannot be exported"))
        );
    }

    #[test]
    fn resolves_associated_functions_and_rejects_invalid() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n\nenum Shape:\n    Circle(Int)\n    Empty\n\ndef Point.origin() -> Point:\n    return Point(0)\n\ndef Point.from_sum(total: Int) -> Point:\n    return Point(total)\n\ndef Shape.make_circle(r: Int) -> Shape:\n    return Shape.Circle(r)\n\ndef Shape.area(s: ref Shape) -> Int:\n    match s:\n        case Shape.Circle(r):\n            return r\n        case Shape.Empty:\n            return 0\n\ndef main():\n    p = Point.origin()\n    q = Point.from_sum(2)\n    s = Shape.make_circle(3)\n    print(p.x + q.x + Shape.area(s))\n",
        )
        .unwrap();
        let area = hir
            .functions
            .iter()
            .find(|f| f.name == "Shape.area")
            .expect("Shape.area lowered");
        assert!(matches!(
            area.locals[0].kind,
            LocalKind::ParamRef { mutable: false }
        ));
        let origin = hir
            .functions
            .iter()
            .find(|f| f.name == "Point.origin")
            .expect("Point.origin lowered");
        assert_eq!(origin.locals.len(), 0);

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.norm(self: ref Point) -> Int:\n    return self.x\n\ndef main():\n    print(Point.norm())\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("requires a receiver"))
        );

        let diags =
            resolve_str("struct Point:\n    x: Int\n\ndef main():\n    print(Point.missing())\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("has no associated function"))
        );

        let diags =
            resolve_str("enum Shape:\n    Empty\n\ndef main():\n    print(Shape.missing())\n")
                .unwrap_err();
        assert!(
            diags.iter().any(|d| d.code == Code::Name
                && d.message.contains("has no variant or associated function"))
        );

        let diags = resolve_str(
            "enum Shape:\n    Circle(Int)\n\ndef Shape.Circle(r: Int) -> Shape:\n    return Shape.Circle(r)\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("conflicts with enum variant"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.make() -> Point:\n    return Point(1)\n\ndef Point.make(self: ref Point) -> Int:\n    return self.x\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("duplicate member"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.bad(x: Int, self: Point) -> Int:\n    return 0\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("only be the first parameter"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.origin() -> Point:\n    return Point(0)\n\ndef main():\n    print(Point.origin(1))\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("expects 0 arguments"))
        );
    }

    #[test]
    fn resolves_place_assignment_and_rejects_invalid_targets() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef Point.move_x(self: mut ref Point, dx: Int):\n    self.x = self.x + dx\n\ndef main():\n    p = Point(1, 2)\n    p.x = 5\n    xs = [1, 2]\n    xs[0] = p.x\n    print(xs[0])\n",
        )
        .unwrap();
        let mut found_method_place = false;
        let mut found_main_place = false;
        for function in &hir.functions {
            fn has_place(stmts: &[hir::Stmt]) -> bool {
                stmts.iter().any(|stmt| match stmt {
                    hir::Stmt::AssignPlace { .. } => true,
                    hir::Stmt::Block { body, .. }
                    | hir::Stmt::If {
                        then_body: body, ..
                    } => has_place(body),
                    _ => false,
                })
            }
            if function.name == "Point.move_x" {
                found_method_place = has_place(&function.body);
                assert!(matches!(
                    &function.locals[0].kind,
                    LocalKind::ParamRef { mutable: true }
                ));
            }
            if function.name == "main" {
                found_main_place = has_place(&function.body);
            }
        }
        assert!(found_method_place);
        assert!(found_main_place);

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef f(p: ref Point):\n    p.x = 1\n\ndef main():\n    p = Point(1)\n    f(p)\n    print(p.x)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Ownership && d.message.contains("immutable reference"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.bad(self: ref Point):\n    self.x = 1\n\ndef main():\n    p = Point(1)\n    print(p.x)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Ownership && d.message.contains("immutable reference"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef main():\n    p = Point(1)\n    p.x = \"oops\"\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("cannot assign `Str`"))
        );
    }

    #[test]
    fn resolves_compound_assignment_and_rejects_invalid_targets() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.add_x(self: mut ref Point, dx: Int):\n    self.x += dx\n\ndef main():\n    p = Point(1)\n    p.x += 2\n    xs = [1, 2]\n    xs[0] += 3\n    s = \"a\" + \"\"\n    s += \"b\"\n    print(p.x + xs[0] + len(s))\n",
        )
        .unwrap();
        let mut found_method = false;
        let mut found_main = false;
        for function in &hir.functions {
            fn count_compound(stmts: &[hir::Stmt]) -> usize {
                stmts
                    .iter()
                    .map(|stmt| match stmt {
                        hir::Stmt::CompoundAssign { .. } => 1,
                        hir::Stmt::Block { body, .. }
                        | hir::Stmt::If {
                            then_body: body, ..
                        } => count_compound(body),
                        _ => 0,
                    })
                    .sum()
            }
            if function.name == "Point.add_x" {
                found_method = count_compound(&function.body) == 1;
            }
            if function.name == "main" {
                found_main = count_compound(&function.body) == 3;
            }
        }
        assert!(found_method);
        assert!(found_main);

        let diags = resolve_str("def main():\n    x = 1\n    x += True\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("operator `+=`"))
        );

        let diags =
            resolve_str("def f(p: ref Int):\n    p += 1\n\ndef main():\n    x = 0\n    f(x)\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Ownership && d.message.contains("immutable reference"))
        );
    }

    #[test]
    fn resolves_compound_operator_overloading_and_rejects_invalid_methods() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_iadd(self: mut ref Point, other: ref Point) -> None:\n    self.x = self.x + other.x\n\ndef main():\n    p = Point(1)\n    q = Point(2)\n    p += q\n    p.op_iadd(q)\n    print(p.x)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        fn count_function_calls(stmts: &[hir::Stmt]) -> usize {
            fn expr_calls(expr: &hir::Expr) -> usize {
                match &expr.kind {
                    hir::ExprKind::Call { callee, args, .. } => {
                        matches!(callee, Callee::Function(_)) as usize
                            + args.iter().map(expr_calls).sum::<usize>()
                    }
                    hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                        expr_calls(expr)
                    }
                    _ => 0,
                }
            }
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::Expr(e) => expr_calls(e),
                    hir::Stmt::Block { body, .. } => count_function_calls(body),
                    _ => 0,
                })
                .sum()
        }
        assert_eq!(count_function_calls(&main.body), 2);
        let has_compound = main
            .body
            .iter()
            .any(|stmt| matches!(stmt, hir::Stmt::CompoundAssign { .. }));
        assert!(!has_compound, "user compound operator desugars to a call");

        let diags =
            resolve_str("struct Point:\n    x: Int\n\ndef main():\n    p = Point(1)\n    p += p\n")
                .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("is not defined for `Point`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_iadd(self: mut ref Point) -> None:\n    return\n\ndef main():\n    p = Point(1)\n    p += p\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("must take 2 parameters"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_iadd(self: ref Point, other: ref Point) -> None:\n    return\n\ndef main():\n    p = Point(1)\n    q = Point(2)\n    p += q\n",
        )
        .unwrap_err();
        assert!(
            diags.iter().any(|d| d.code == Code::Type
                && d.message.contains("must take `self` as `mut ref Point`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_iadd(self: mut ref Point, other: Int) -> Int:\n    return 1\n\ndef main():\n    p = Point(1)\n    p += 2\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("must return `None`"))
        );

        let hir = resolve_str(
            "struct Point:\n    x: Int\n\nstruct Outer:\n    inner: Point\n\ndef Point.op_iadd(self: mut ref Point, other: ref Point) -> None:\n    self.x = self.x + other.x\n\ndef main():\n    o = Outer(Point(1))\n    q = Point(2)\n    o.inner += q\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::OperatorCompoundPlace {
                shape: hir::CompoundPlaceShape::ForwardInPlace,
                method,
                ..
            } if hir.functions[*method as usize].name == "Point.op_iadd"
        )));

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_iadd(self: mut ref Point, other: ref Point) -> None:\n    self.x = self.x + other.x\n\ndef main():\n    p = Point(1)\n    n = 2\n    p += n\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("argument of `Point.op_iadd` must be `Point`")
        }));
    }

    #[test]
    fn resolves_compound_fallback_to_binary_operator_methods() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_add(self: ref Point, other: ref Point) -> Point:\n    return Point(self.x + other.x)\n\ndef main():\n    p = Point(1)\n    q = Point(2)\n    p += q\n    print(p.x)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        let assign_name = |stmt: &hir::Stmt| -> Option<String> {
            match stmt {
                hir::Stmt::Assign { expr, .. } => match &expr.kind {
                    hir::ExprKind::Call {
                        callee: Callee::Function(id),
                        ..
                    } => Some(hir.functions[*id as usize].name.clone()),
                    _ => None,
                },
                _ => None,
            }
        };
        let names: Vec<String> = main_body.iter().filter_map(assign_name).collect();
        assert_eq!(names, vec!["Point.op_add".to_string()]);
        assert!(
            !main_body
                .iter()
                .any(|stmt| matches!(stmt, hir::Stmt::CompoundAssign { .. }))
        );

        let hir = resolve_str(
            "struct Left:\n    x: Int\n\nstruct Right:\n    v: Int\n\ndef Right.op_radd(self: ref Right, left: ref Left) -> Left:\n    return Left(left.x + self.v)\n\ndef main():\n    l = Left(1)\n    r = Right(2)\n    l += r\n    print(l.x)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        let reverse_name = main_body.iter().find_map(|stmt| match stmt {
            hir::Stmt::Assign { expr, .. } => match &expr.kind {
                hir::ExprKind::ReverseCall { callee, .. } => {
                    Some(hir.functions[*callee as usize].name.clone())
                }
                _ => None,
            },
            _ => None,
        });
        assert_eq!(reverse_name.as_deref(), Some("Right.op_radd"));

        let hir = resolve_str(
            "struct Prio:\n    x: Int\n\ndef Prio.op_iadd(self: mut ref Prio, other: ref Prio) -> None:\n    self.x = self.x + other.x\n\ndef Prio.op_add(self: ref Prio, other: ref Prio) -> Prio:\n    return Prio(self.x + other.x)\n\ndef main():\n    p = Prio(1)\n    q = Prio(2)\n    p += q\n    print(p.x)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        let in_place = main_body.iter().any(|stmt| match stmt {
            hir::Stmt::Expr(expr) => match &expr.kind {
                hir::ExprKind::Call {
                    callee: Callee::Function(id),
                    ..
                } => hir.functions[*id as usize].name == "Prio.op_iadd",
                _ => false,
            },
            _ => false,
        });
        assert!(in_place, "in-place method takes precedence over fallback");

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_add(self: ref Point, other: ref Point) -> Int:\n    return 1\n\ndef main():\n    p = Point(1)\n    q = Point(2)\n    p += q\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("compound assignment result `Int` does not match target type `Point`")
        }));

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef main():\n    p = Point(1)\n    q = Point(2)\n    p += q\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `+=` is not defined for `Point`")
        }));

        let hir = resolve_str(
            "struct Point:\n    x: Int\n\nstruct Outer:\n    inner: Point\n\ndef Point.op_add(self: ref Point, other: ref Point) -> Point:\n    return Point(self.x + other.x)\n\ndef main():\n    o = Outer(Point(1))\n    q = Point(2)\n    o.inner += q\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::OperatorCompoundPlace {
                shape: hir::CompoundPlaceShape::ForwardBinary,
                method,
                ..
            } if hir.functions[*method as usize].name == "Point.op_add"
        )));
    }

    #[test]
    fn resolves_reverse_compound_fallback_for_builtin_targets() {
        let hir = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: Wrap, left: Int) -> Int:\n    return self.v + left\n\ndef main():\n    w = Wrap(5)\n    n = 10\n    n += w\n    print(n)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        let reverse_name = main_body.iter().find_map(|stmt| match stmt {
            hir::Stmt::Assign { expr, .. } => match &expr.kind {
                hir::ExprKind::ReverseCall { callee, .. } => {
                    Some(hir.functions[*callee as usize].name.clone())
                }
                _ => None,
            },
            _ => None,
        });
        assert_eq!(reverse_name.as_deref(), Some("Wrap.op_radd"));
        assert!(
            !main_body
                .iter()
                .any(|stmt| matches!(stmt, hir::Stmt::CompoundAssign { .. }))
        );

        let hir = resolve_str(
            "struct Suffix:\n    s: Str\n\ndef Suffix.op_radd(self: ref Suffix, left: Str) -> Str:\n    return left + self.s\n\ndef main():\n    t = \"ab\"\n    suf = Suffix(\"cd\")\n    t += suf\n    print(t)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::Assign { expr, .. }
                if matches!(&expr.kind, hir::ExprKind::ReverseCall { .. })
        )));

        let hir = resolve_str(
            "struct Grow:\n    v: Int\n\ndef Grow.op_radd(self: ref Grow, left: List[Int]) -> List[Int]:\n    return left\n\ndef main():\n    xs = [1]\n    g = Grow(2)\n    xs += g\n    print(len(xs))\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::Assign { expr, .. }
                if matches!(&expr.kind, hir::ExprKind::ReverseCall { .. })
        )));

        let diags = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: ref Wrap, left: Int) -> Str:\n    return \"x\"\n\ndef main():\n    n = 1\n    w = Wrap(2)\n    n += w\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("compound assignment result `Str` does not match target type `Int`")
        }));

        let hir = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: ref Wrap, left: Int) -> Int:\n    return left\n\ndef main():\n    n = 1\n    w = Wrap(2)\n    n += w\n    h = Wrap(3)\n    h.v += w\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::OperatorCompoundPlace {
                shape: hir::CompoundPlaceShape::ReverseBinary,
                method,
                ..
            } if hir.functions[*method as usize].name == "Wrap.op_radd"
        )));

        let diags = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef main():\n    n = 1\n    w = Wrap(2)\n    n += w\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `+=` cannot be applied to `Int` and `Wrap`")
        }));

        let diags = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: ref Wrap) -> Int:\n    return 1\n\ndef main():\n    n = 1\n    w = Wrap(2)\n    n += w\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| { d.code == Code::Type && d.message.contains("must take 2 parameters") })
        );
    }

    #[test]
    fn resolves_reverse_in_place_operator_methods_and_reports_diagnostics() {
        let hir = resolve_str(
            "struct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> None:\n    target = target + self.v\n\ndef main():\n    a = Acc(2)\n    n = 10\n    n += a\n    print(n)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        let call = main_body.iter().find_map(|stmt| match stmt {
            hir::Stmt::Expr(expr) => match &expr.kind {
                hir::ExprKind::Call {
                    callee: Callee::Function(id),
                    args,
                    ..
                } => Some((
                    hir.functions[*id as usize].name.clone(),
                    args.len(),
                    expr.ty.clone(),
                )),
                _ => None,
            },
            _ => None,
        });
        assert_eq!(call, Some(("Acc.op_iradd".to_string(), 2, Ty::None)));
        assert!(
            !main_body
                .iter()
                .any(|stmt| matches!(stmt, hir::Stmt::CompoundAssign { .. }))
        );

        let hir = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_iradd(self: ref Wrap, target: mut ref Int) -> None:\n    target = target + self.v + 100\n\ndef Wrap.op_radd(self: ref Wrap, left: Int) -> Int:\n    return left + self.v\n\ndef main():\n    w = Wrap(5)\n    n = 1\n    n += w\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::Expr(expr)
                if matches!(
                    &expr.kind,
                    hir::ExprKind::Call { callee: Callee::Function(id), .. }
                        if hir.functions[*id as usize].name == "Wrap.op_iradd"
                )
        )));
        assert!(!main_body.iter().any(|stmt| match stmt {
            hir::Stmt::Expr(expr) => matches!(expr.kind, hir::ExprKind::ReverseCall { .. }),
            _ => false,
        }));

        let hir = resolve_str(
            "struct Left:\n    x: Int\n\nstruct Right:\n    v: Int\n\ndef Left.op_add(self: ref Left, other: ref Right) -> Left:\n    return Left(self.x + other.v)\n\ndef Right.op_iradd(self: ref Right, target: mut ref Left) -> None:\n    target.x = target.x + self.v\n\ndef main():\n    l = Left(1)\n    r = Right(2)\n    l += r\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::Assign { expr, .. }
                if matches!(
                    &expr.kind,
                    hir::ExprKind::Call { callee: Callee::Function(id), .. }
                        if hir.functions[*id as usize].name == "Left.op_add"
                )
        )));
        assert!(!main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::Expr(expr)
                if matches!(
                    &expr.kind,
                    hir::ExprKind::Call { callee: Callee::Function(id), .. }
                        if hir.functions[*id as usize].name == "Right.op_iradd"
                )
        )));

        let hir = resolve_str(
            "struct Box[T]:\n    value: T\n\ndef Box.op_irmul[T](self: ref Box[T], target: mut ref T) -> None:\n    target = self.value.clone()\n\ndef main():\n    b = Box(7)\n    n = 5\n    n *= b\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        assert!(names.0.contains(&"Box.op_irmul[Int]"), "names: {names:?}");
        assert!(
            names.1.contains(&"octo_fn_Box.op_irmul__I"),
            "symbols: {names:?}"
        );

        let hir = resolve_str(
            "struct Acc:\n    v: Int\n\nstruct Holder:\n    n: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> None:\n    target = target + self.v\n\ndef main():\n    h = Holder(1)\n    a = Acc(2)\n    h.n += a\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let main_body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        assert!(main_body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::OperatorCompoundPlace {
                shape: hir::CompoundPlaceShape::ReverseInPlace,
                method,
                ..
            } if hir.functions[*method as usize].name == "Acc.op_iradd"
        )));

        let cases: [(&str, Code, &str); 6] = [
            (
                "struct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc) -> None:\n    return\n\ndef main():\n    a = Acc(1)\n    n = 1\n    n += a\n",
                Code::Type,
                "operator `+=` method `Acc.op_iradd` must take 2 parameters (self and one target), found 1",
            ),
            (
                "struct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: ref Int) -> None:\n    return\n\ndef main():\n    a = Acc(1)\n    n = 1\n    n += a\n",
                Code::Type,
                "operator `+=` method `Acc.op_iradd` must take its target as `mut ref`",
            ),
            (
                "struct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> Int:\n    return 1\n\ndef main():\n    a = Acc(1)\n    n = 1\n    n += a\n",
                Code::Type,
                "operator `+=` method `Acc.op_iradd` must return `None`, found `Int`",
            ),
            (
                "struct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> None:\n    target = target + self.v\n\ndef main():\n    a = Acc(2)\n    s = \"x\" + \"\"\n    s += a\n",
                Code::Type,
                "argument of `Acc.op_iradd` must be `Int`, found `Str`",
            ),
            (
                "struct Acc:\n    v: Int\n\ndef Acc.op_irsub[T](self: ref Acc, target: mut ref Int) -> None:\n    return\n\ndef main():\n    a = Acc(2)\n    n = 1\n    n -= a\n",
                Code::Name,
                "cannot infer type parameter `T` for generic operator method `Acc.op_irsub`",
            ),
            (
                "struct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> None:\n    target = target + self.v\n\ndef make_acc() -> Acc:\n    return Acc(1)\n\ndef main():\n    n = 1\n    n += make_acc()\n",
                Code::Type,
                "parameter `self` of `Acc.op_iradd` is a reference; pass a variable",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_place_compound_operator_dispatch_and_reports_diagnostics() {
        fn main_body(hir: &hir::Program) -> &[hir::Stmt] {
            let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
            match main.body.as_slice() {
                [hir::Stmt::Block { body, .. }] => body.as_slice(),
                _ => main.body.as_slice(),
            }
        }

        let hir = resolve_str(
            "struct Point:\n    x: Int\n\nstruct Outer:\n    inner: Point\n\ndef Point.op_iadd(self: mut ref Point, other: ref Point) -> None:\n    self.x = self.x + other.x\n\ndef Point.op_add(self: ref Point, other: ref Point) -> Point:\n    return Point(self.x + other.x)\n\ndef main():\n    o = Outer(Point(1))\n    q = Point(2)\n    o.inner += q\n",
        )
        .unwrap();
        let body = main_body(&hir);
        assert!(body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::OperatorCompoundPlace {
                shape: hir::CompoundPlaceShape::ForwardInPlace,
                method,
                ..
            } if hir.functions[*method as usize].name == "Point.op_iadd"
        )));
        assert!(
            !body
                .iter()
                .any(|stmt| matches!(stmt, hir::Stmt::CompoundAssign { .. }))
        );

        let hir = resolve_str(
            "struct Point:\n    x: Int\n\nstruct Outer:\n    xs: List[Point]\n\ndef Point.op_add(self: ref Point, other: ref Point) -> Point:\n    return Point(self.x + other.x)\n\ndef main():\n    o = Outer([Point(1)])\n    q = Point(2)\n    o.xs[0] += q\n",
        )
        .unwrap();
        let body = main_body(&hir);
        assert!(body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::OperatorCompoundPlace {
                shape: hir::CompoundPlaceShape::ForwardBinary,
                method,
                ..
            } if hir.functions[*method as usize].name == "Point.op_add"
        )));

        let hir = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: ref Wrap, left: Int) -> Int:\n    return left + self.v\n\nstruct Holder:\n    n: Int\n\ndef main():\n    h = Holder(1)\n    w = Wrap(2)\n    h.n += w\n",
        )
        .unwrap();
        let body = main_body(&hir);
        assert!(body.iter().any(|stmt| matches!(
            stmt,
            hir::Stmt::OperatorCompoundPlace {
                shape: hir::CompoundPlaceShape::ReverseBinary,
                method,
                ..
            } if hir.functions[*method as usize].name == "Wrap.op_radd"
        )));

        let hir = resolve_str(
            "struct Ctr[T]:\n    n: Int\n\ndef Ctr.op_iadd[T](self: mut ref Ctr[T], other: ref Ctr[T]) -> None:\n    self.n = self.n + other.n\n\nstruct CtrOuter:\n    c: Ctr[Int]\n\ndef main():\n    c0: Ctr[Int] = Ctr(10)\n    co = CtrOuter(c0)\n    c2: Ctr[Int] = Ctr(5)\n    co.c += c2\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        assert!(names.0.contains(&"Ctr.op_iadd[Int]"), "names: {names:?}");
        assert!(
            names.1.contains(&"octo_fn_Ctr.op_iadd__I"),
            "symbols: {names:?}"
        );

        let hir = resolve_str(
            "struct GAdd[T]:\n    n: Int\n\ndef GAdd.op_add[T](self: ref GAdd[T], other: ref GAdd[T]) -> GAdd[T]:\n    return GAdd(self.n + other.n)\n\nstruct GAddOuter:\n    g: GAdd[Bool]\n\ndef main():\n    g0: GAdd[Bool] = GAdd(4)\n    o = GAddOuter(g0)\n    g1: GAdd[Bool] = GAdd(1)\n    o.g += g1\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        assert!(names.0.contains(&"GAdd.op_add[Bool]"), "names: {names:?}");
        assert!(
            names.1.contains(&"octo_fn_GAdd.op_add__B"),
            "symbols: {names:?}"
        );

        let hir = resolve_str(
            "struct Box[T]:\n    value: T\n\ndef Box.op_irmul[T](self: ref Box[T], target: mut ref T) -> None:\n    target = self.value.clone()\n\nstruct IntBox:\n    n: Int\n\ndef main():\n    ib = IntBox(9)\n    b: Box[Int] = Box(8)\n    ib.n *= b\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        assert!(names.0.contains(&"Box.op_irmul[Int]"), "names: {names:?}");
        assert!(
            names.1.contains(&"octo_fn_Box.op_irmul__I"),
            "symbols: {names:?}"
        );

        let diags = resolve_str(
            "struct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> None:\n    target = target + self.v\n\nstruct VH:\n    v: Vector[Int, 2]\n\ndef main():\n    vh = VH([1, 2])\n    a = Acc(3)\n    vh.v[0] += a\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type && d.message.contains("cannot target a vector lane")
        }));

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\nstruct Outer:\n    inner: Point\n\ndef main():\n    o = Outer(Point(1))\n    q = Point(2)\n    o.inner += q\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `+=` is not defined for `Point`")
                && d.hint
                    .as_deref()
                    .is_some_and(|hint| hint.contains("target = target + value"))
        }));

        let diags = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: ref Wrap, left: Int) -> Str:\n    return \"x\"\n\nstruct Holder:\n    n: Int\n\ndef main():\n    h = Holder(1)\n    w = Wrap(2)\n    h.n += w\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("compound assignment result `Str` does not match target type `Int`")
        }));

        let diags = resolve_str(
            "struct BadPoint:\n    x: Int\n\ndef BadPoint.op_iadd(self: ref BadPoint, other: BadPoint) -> None:\n    return\n\nstruct BadOuter:\n    p: BadPoint\n\ndef main():\n    o = BadOuter(BadPoint(1))\n    q = BadPoint(2)\n    o.p += q\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type && d.message.contains("must take `self` as `mut ref BadPoint`")
        }));
    }

    #[test]
    fn resolves_tuple_destructuring_and_rejects_invalid_patterns() {
        let hir = resolve_str(
            "def main():\n    (a, (b, _)) = (1, (True, \"x\" + \"\"))\n    print(a)\n    print(b)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let body = match main.body.as_slice() {
            [hir::Stmt::Block { body, .. }] => body.as_slice(),
            _ => main.body.as_slice(),
        };
        let hir::Stmt::Destructure { value, targets } = &body[0] else {
            panic!("expected destructure statement: {:?}", body[0]);
        };
        assert_eq!(
            value.ty,
            Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, Ty::Str])])
        );
        assert_eq!(targets.len(), 3);
        assert_eq!(targets[0].path, vec![0]);
        assert_eq!(targets[1].path, vec![1, 0]);
        assert_eq!(targets[2].path, vec![1, 1]);
        assert!(targets[2].local.is_none());
        let names: Vec<String> = targets
            .iter()
            .filter_map(|target| target.local)
            .map(|id| main.locals[id as usize].name.clone())
            .collect();
        assert_eq!(names, vec!["a", "b"]);
        let types: Vec<Ty> = targets
            .iter()
            .filter_map(|target| target.local)
            .map(|id| main.locals[id as usize].ty.clone())
            .collect();
        assert_eq!(types, vec![Ty::Int, Ty::Bool]);

        let cases: [(&str, Code, &str); 6] = [
            (
                "def main():\n    (a, b) = 1\n",
                Code::Type,
                "tuple destructuring requires a tuple value, found `Int`",
            ),
            (
                "def main():\n    (a, b) = (1, 2, 3)\n",
                Code::Type,
                "tuple pattern expects 3 element(s), found 2",
            ),
            (
                "def main():\n    (a, (b, c)) = (1, 2)\n",
                Code::Type,
                "tuple pattern expects a tuple value, found `Int`",
            ),
            (
                "def main():\n    (a, a) = (1, 2)\n",
                Code::Name,
                "duplicate tuple pattern binding `a`",
            ),
            (
                "def main():\n    a = 1\n    (a, b) = (2, 3)\n",
                Code::Type,
                "variable `a` is already declared",
            ),
            (
                "def f() -> Int:\n    return 1\n\ndef main():\n    (a, b) = f()\n",
                Code::Type,
                "tuple destructuring requires a tuple value, found `Int`",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_swap_and_rejects_invalid_targets() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef Point.flip(self: mut ref Point):\n    self.x, self.y = self.y, self.x\n\ndef main():\n    a = 1\n    b = 2\n    a, b = b, a\n    p = Point(1, 2)\n    p.x, p.y = p.y, p.x\n    xs = [1, 2]\n    xs[0], xs[1] = xs[1], xs[0]\n    print(a + b + p.x + xs[0])\n",
        )
        .unwrap();
        fn count_swaps(stmts: &[hir::Stmt]) -> usize {
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::Swap { .. } => 1,
                    hir::Stmt::Block { body, .. }
                    | hir::Stmt::If {
                        then_body: body, ..
                    } => count_swaps(body),
                    _ => 0,
                })
                .sum()
        }
        let method = hir
            .functions
            .iter()
            .find(|f| f.name == "Point.flip")
            .unwrap();
        assert_eq!(count_swaps(&method.body), 1);
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        assert_eq!(count_swaps(&main.body), 3);

        let diags = resolve_str("def main():\n    a = 1\n    s = \"x\" + \"\"\n    a, s = s, a\n")
            .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("cannot swap values of types"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef f(p: ref Point):\n    y = 1\n    p.x, y = y, p.x\n\ndef main():\n    p = Point(1)\n    f(p)\n    print(p.x)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Ownership && d.message.contains("immutable reference"))
        );
    }

    #[test]
    fn resolves_parallel_assignment_and_rejects_invalid_targets() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n\ndef f(a: Int, b: Int, c: Int) -> Int:\n    a, b, c = c, a, b\n    return a + b + c\n\ndef main():\n    x = 1\n    y = 2\n    x, y = y, x + 1\n    p = Point(3)\n    p.x, x = x + 1, p.x\n    print(x + y + p.x + f(1, 2, 3))\n",
        )
        .unwrap();
        fn count_parallel(stmts: &[hir::Stmt]) -> usize {
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::ParallelAssign { .. } => 1,
                    hir::Stmt::Block { body, .. }
                    | hir::Stmt::If {
                        then_body: body, ..
                    } => count_parallel(body),
                    _ => 0,
                })
                .sum()
        }
        let f = hir.functions.iter().find(|f| f.name == "f").unwrap();
        assert_eq!(count_parallel(&f.body), 1);
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        assert_eq!(count_parallel(&main.body), 2);

        let diags = resolve_str("def main():\n    a = 1\n    b = 2\n    a, b = b, \"x\" + \"\"\n")
            .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("cannot assign `Str`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef f(p: ref Point):\n    y = 1\n    p.x, y = y, y\n\ndef main():\n    p = Point(1)\n    f(p)\n    print(p.x)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Ownership && d.message.contains("immutable reference"))
        );
    }

    #[test]
    fn resolves_operator_overloading_and_rejects_invalid_methods() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef Point.op_add(self: ref Point, other: ref Point) -> Point:\n    return Point(self.x + other.x, self.y + other.y)\n\ndef Point.op_neg(self: ref Point) -> Point:\n    return Point(-self.x, -self.y)\n\ndef Point.op_eq(self: ref Point, other: ref Point) -> Bool:\n    return self.x == other.x and self.y == other.y\n\ndef main():\n    p = Point(1, 2)\n    q = Point(3, 4)\n    r = p + q\n    n = -r\n    print(p == q)\n    print(n.x)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        fn count_calls(stmts: &[hir::Stmt]) -> usize {
            fn expr_calls(expr: &hir::Expr) -> usize {
                match &expr.kind {
                    hir::ExprKind::Call { callee, args, .. } => {
                        let own = matches!(callee, Callee::Function(_));
                        own as usize + args.iter().map(expr_calls).sum::<usize>()
                    }
                    hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                        expr_calls(expr)
                    }
                    hir::ExprKind::Binary { lhs, rhs, .. } => expr_calls(lhs) + expr_calls(rhs),
                    hir::ExprKind::Field { base, .. } => expr_calls(base),
                    hir::ExprKind::Index { base, index, .. } => {
                        expr_calls(base) + expr_calls(index)
                    }
                    hir::ExprKind::ListLit(items) | hir::ExprKind::TupleLit(items) => {
                        items.iter().map(expr_calls).sum()
                    }
                    hir::ExprKind::StructLit { fields, .. }
                    | hir::ExprKind::EnumLit { fields, .. } => fields.iter().map(expr_calls).sum(),
                    _ => 0,
                }
            }
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::Assign { expr, .. } => expr_calls(expr),
                    hir::Stmt::AssignPlace { target, value, .. } => {
                        expr_calls(target) + expr_calls(value)
                    }
                    hir::Stmt::CompoundAssign { target, value, .. } => {
                        expr_calls(target) + expr_calls(value)
                    }
                    hir::Stmt::Swap { first, second, .. } => expr_calls(first) + expr_calls(second),
                    hir::Stmt::ParallelAssign {
                        targets, values, ..
                    } => {
                        targets.iter().map(expr_calls).sum::<usize>()
                            + values.iter().map(expr_calls).sum::<usize>()
                    }
                    hir::Stmt::Expr(e) => expr_calls(e),
                    hir::Stmt::Block { body, .. } => count_calls(body),
                    hir::Stmt::If {
                        then_body,
                        else_body,
                        ..
                    } => {
                        count_calls(then_body) + else_body.as_deref().map(count_calls).unwrap_or(0)
                    }
                    hir::Stmt::Return { value, .. } => value.as_ref().map(expr_calls).unwrap_or(0),
                    hir::Stmt::Assert { cond, .. } => expr_calls(cond),
                    _ => 0,
                })
                .sum()
        }
        assert_eq!(count_calls(&main.body), 3);

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef main():\n    p = Point(1)\n    q = Point(2)\n    r = p + q\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("is not defined for `Point`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_add(self: ref Point) -> Point:\n    return self\n\ndef main():\n    p = Point(1)\n    r = p + p\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("must take 2 parameters"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_eq(self: ref Point, other: ref Point) -> Int:\n    return 1\n\ndef main():\n    p = Point(1)\n    print(p == p)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type
                    && d.message.contains("must return `Bool`, found `Int`"))
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_add(self: ref Point, other: ref Point) -> Point:\n    return self\n\ndef main():\n    p = Point(1)\n    r = p + Point(2)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type
                    && d.message.contains("is a reference; pass a variable"))
        );

        let diags = resolve_str(
            "enum Flag:\n    On\n\ndef Flag.op_not(self: Flag):\n    return\n\ndef main():\n    f = not Flag.On\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `not` method `Flag.op_not` must return a value")
        }));
    }

    #[test]
    fn resolves_boolean_operator_overloading_and_rejects_invalid_methods() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_and(self: ref Point, other: Bool) -> Bool:\n    return self.x > 0 and other\n\ndef Point.op_or(self: ref Point, other: Bool) -> Bool:\n    return self.x > 0 or other\n\ndef main():\n    p = Point(1)\n    print(p and True)\n    print(p or False)\n",
        )
        .unwrap();
        fn count_calls(expr: &hir::Expr) -> usize {
            match &expr.kind {
                hir::ExprKind::Call { callee, args, .. } => {
                    let own = matches!(callee, Callee::Function(_)) as usize;
                    own + args.iter().map(count_calls).sum::<usize>()
                }
                hir::ExprKind::ShortCircuitForwardCall {
                    receiver, operand, ..
                } => 1 + count_calls(receiver) + count_calls(operand),
                hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                    count_calls(expr)
                }
                hir::ExprKind::Binary { lhs, rhs, .. } => count_calls(lhs) + count_calls(rhs),
                hir::ExprKind::Field { base, .. } => count_calls(base),
                hir::ExprKind::Index { base, index, .. } => count_calls(base) + count_calls(index),
                hir::ExprKind::ListLit(items) | hir::ExprKind::TupleLit(items) => {
                    items.iter().map(count_calls).sum()
                }
                hir::ExprKind::StructLit { fields, .. } | hir::ExprKind::EnumLit { fields, .. } => {
                    fields.iter().map(count_calls).sum()
                }
                _ => 0,
            }
        }
        fn count_bool_binary(expr: &hir::Expr) -> usize {
            match &expr.kind {
                hir::ExprKind::Binary { op, lhs, rhs } => {
                    matches!(op, BinOp::And | BinOp::Or) as usize
                        + count_bool_binary(lhs)
                        + count_bool_binary(rhs)
                }
                hir::ExprKind::Call { args, .. } => args.iter().map(count_bool_binary).sum(),
                hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                    count_bool_binary(expr)
                }
                hir::ExprKind::Field { base, .. } => count_bool_binary(base),
                hir::ExprKind::Index { base, index, .. } => {
                    count_bool_binary(base) + count_bool_binary(index)
                }
                hir::ExprKind::ListLit(items) | hir::ExprKind::TupleLit(items) => {
                    items.iter().map(count_bool_binary).sum()
                }
                hir::ExprKind::StructLit { fields, .. } | hir::ExprKind::EnumLit { fields, .. } => {
                    fields.iter().map(count_bool_binary).sum()
                }
                _ => 0,
            }
        }
        fn main_calls(stmts: &[hir::Stmt]) -> usize {
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::Expr(expr) => count_calls(expr),
                    hir::Stmt::Return { value, .. } => value.as_ref().map(count_calls).unwrap_or(0),
                    hir::Stmt::Block { body, .. } => main_calls(body),
                    _ => 0,
                })
                .sum()
        }
        fn main_bool_binary(stmts: &[hir::Stmt]) -> usize {
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::Expr(expr) => count_bool_binary(expr),
                    hir::Stmt::Return { value, .. } => {
                        value.as_ref().map(count_bool_binary).unwrap_or(0)
                    }
                    hir::Stmt::Block { body, .. } => main_bool_binary(body),
                    _ => 0,
                })
                .sum()
        }
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        assert_eq!(main_calls(&main.body), 2);
        assert_eq!(main_bool_binary(&main.body), 0);

        let hir = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_and(self: ref Point, other: Int) -> Bool:\n    return self.x > other\n\ndef main():\n    p = Point(1)\n    print(p and 2)\n",
        )
        .unwrap();
        fn has_short_circuit(expr: &hir::Expr) -> bool {
            match &expr.kind {
                hir::ExprKind::ShortCircuitForwardCall { .. } => true,
                hir::ExprKind::Call { args, .. } => args.iter().any(has_short_circuit),
                hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                    has_short_circuit(expr)
                }
                hir::ExprKind::Binary { lhs, rhs, .. } => {
                    has_short_circuit(lhs) || has_short_circuit(rhs)
                }
                hir::ExprKind::Field { base, .. } => has_short_circuit(base),
                hir::ExprKind::Index { base, index } => {
                    has_short_circuit(base) || has_short_circuit(index)
                }
                hir::ExprKind::ListLit(items) | hir::ExprKind::TupleLit(items) => {
                    items.iter().any(has_short_circuit)
                }
                hir::ExprKind::StructLit { fields, .. } | hir::ExprKind::EnumLit { fields, .. } => {
                    fields.iter().any(has_short_circuit)
                }
                _ => false,
            }
        }
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        assert_eq!(main_calls(&main.body), 1);
        assert!(
            !main.body.iter().any(|stmt| match stmt {
                hir::Stmt::Expr(expr) | hir::Stmt::Assign { expr, .. } => has_short_circuit(expr),
                _ => false,
            }),
            "non-Bool operand keeps the eager call form"
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef main():\n    p = Point(1)\n    print(p and True)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `and` is not defined for `Point`")
        }));

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_and(self: ref Point, other: Bool) -> Int:\n    return 1\n\ndef main():\n    p = Point(1)\n    print(p and True)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message.contains(
                    "operator `and` method `Point.op_and` must return `Bool`, found `Int`",
                )
                && d.hint
                    .as_deref()
                    .is_some_and(|hint| hint.contains("boolean operator methods must return Bool"))
        }));

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_or(self: ref Point) -> Bool:\n    return True\n\ndef main():\n    p = Point(1)\n    print(p or False)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| { d.code == Code::Type && d.message.contains("must take 2 parameters") })
        );

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_and(self: ref Point, other: Bool) -> Bool:\n    return True\n\ndef main():\n    p = Point(1)\n    print(True and p)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type && d.message.contains("operator `and` requires Bool operands")
        }));
    }

    #[test]
    fn resolves_reverse_boolean_operators_and_rejects_invalid_methods() {
        let hir = resolve_str(
            "struct Gate:\n    open: Bool\n\ndef Gate.op_rand(self: ref Gate, left: Bool) -> Bool:\n    return left and self.open\n\ndef Gate.op_ror(self: ref Gate, left: Bool) -> Bool:\n    return left or self.open\n\ndef main():\n    g = Gate(True)\n    print(True and g)\n    print(False or g)\n",
        )
        .unwrap();
        fn count_expr(expr: &hir::Expr) -> (usize, usize) {
            match &expr.kind {
                hir::ExprKind::ReverseCall {
                    receiver, operand, ..
                }
                | hir::ExprKind::ShortCircuitReverseCall {
                    receiver, operand, ..
                } => {
                    let (r, b) = count_expr(receiver);
                    let (o, ob) = count_expr(operand);
                    (1 + r + o, b + ob)
                }
                hir::ExprKind::Binary { op, lhs, rhs } => {
                    let (l, lb) = count_expr(lhs);
                    let (r, rb) = count_expr(rhs);
                    let is_bool = matches!(op, BinOp::And | BinOp::Or) as usize;
                    (l + r, lb + rb + is_bool)
                }
                hir::ExprKind::Call { args, .. } => {
                    let mut calls = 0;
                    let mut bools = 0;
                    for arg in args {
                        let (c, b) = count_expr(arg);
                        calls += c;
                        bools += b;
                    }
                    (calls, bools)
                }
                hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                    count_expr(expr)
                }
                hir::ExprKind::Field { base, .. } => count_expr(base),
                hir::ExprKind::Index { base, index } => {
                    let (a, ab) = count_expr(base);
                    let (b, bb) = count_expr(index);
                    (a + b, ab + bb)
                }
                hir::ExprKind::ListLit(items) | hir::ExprKind::TupleLit(items) => {
                    let mut calls = 0;
                    let mut bools = 0;
                    for item in items {
                        let (c, b) = count_expr(item);
                        calls += c;
                        bools += b;
                    }
                    (calls, bools)
                }
                hir::ExprKind::StructLit { fields, .. } | hir::ExprKind::EnumLit { fields, .. } => {
                    let mut calls = 0;
                    let mut bools = 0;
                    for field in fields {
                        let (c, b) = count_expr(field);
                        calls += c;
                        bools += b;
                    }
                    (calls, bools)
                }
                _ => (0, 0),
            }
        }
        fn count_stmts(stmts: &[hir::Stmt]) -> (usize, usize) {
            let mut calls = 0;
            let mut bools = 0;
            for stmt in stmts {
                match stmt {
                    hir::Stmt::Assign { expr, .. } => {
                        let (c, b) = count_expr(expr);
                        calls += c;
                        bools += b;
                    }
                    hir::Stmt::Expr(expr) => {
                        let (c, b) = count_expr(expr);
                        calls += c;
                        bools += b;
                    }
                    hir::Stmt::Block { body, .. } => {
                        let (c, b) = count_stmts(body);
                        calls += c;
                        bools += b;
                    }
                    hir::Stmt::Return { value, .. } => {
                        if let Some(expr) = value {
                            let (c, b) = count_expr(expr);
                            calls += c;
                            bools += b;
                        }
                    }
                    _ => {}
                }
            }
            (calls, bools)
        }
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let (reverse_calls, bool_binaries) = count_stmts(&main.body);
        assert_eq!(reverse_calls, 2);
        assert_eq!(bool_binaries, 0);

        let diags = resolve_str(
            "struct Gate:\n    open: Bool\n\ndef main():\n    g = Gate(True)\n    print(True and g)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("requires Bool operands, found `Bool` and `Gate`")
                && d.hint
                    .as_deref()
                    .is_some_and(|hint| hint.contains("Gate.op_rand"))
        }));

        let diags = resolve_str(
            "struct Gate:\n    open: Bool\n\ndef Gate.op_rand(self: ref Gate, left: Bool) -> Int:\n    return 1\n\ndef main():\n    g = Gate(True)\n    print(True and g)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message.contains(
                    "operator `and` method `Gate.op_rand` must return `Bool`, found `Int`",
                )
                && d.hint
                    .as_deref()
                    .is_some_and(|hint| hint.contains("boolean operator methods must return Bool"))
        }));

        let diags = resolve_str(
            "struct Gate:\n    open: Bool\n\ndef Gate.op_ror(self: ref Gate) -> Bool:\n    return True\n\ndef main():\n    g = Gate(True)\n    print(False or g)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| { d.code == Code::Type && d.message.contains("must take 2 parameters") })
        );
    }

    #[test]
    fn classifies_reverse_boolean_short_circuit_by_left_param() {
        let hir = resolve_str(
            "struct RefBox:\n    label: Str\n\ndef RefBox.op_rand(self: RefBox, left: ref Bool) -> Bool:\n    return left\n\ndef RefBox.op_ror(self: RefBox, left: ref Bool) -> Bool:\n    return left\n\nstruct MutBox:\n    label: Str\n\ndef MutBox.op_rand(self: MutBox, left: mut ref Bool) -> Bool:\n    return left\n\ndef MutBox.op_ror(self: MutBox, left: mut ref Bool) -> Bool:\n    return left\n\nstruct Num:\n    value: Int\n\ndef Num.op_rand(self: Num, left: Int) -> Bool:\n    return left > 0\n\ndef make_ref() -> RefBox:\n    return RefBox(\"r\")\n\ndef make_mut() -> MutBox:\n    return MutBox(\"m\")\n\ndef main():\n    a = False\n    b = True\n    print(a and make_ref())\n    print(b or make_ref())\n    print(a and make_mut())\n    print(b or make_mut())\n    print(1 and Num(1))\n",
        )
        .unwrap();
        fn count_expr(expr: &hir::Expr) -> (usize, usize) {
            match &expr.kind {
                hir::ExprKind::ShortCircuitReverseCall {
                    receiver, operand, ..
                } => {
                    let (r, extra) = count_expr(receiver);
                    let (o, operand_extra) = count_expr(operand);
                    (1 + r + o + extra + operand_extra, 0)
                }
                hir::ExprKind::ReverseCall {
                    receiver, operand, ..
                } => {
                    let (r, extra) = count_expr(receiver);
                    let (o, operand_extra) = count_expr(operand);
                    (r + o + extra + operand_extra, 1)
                }
                hir::ExprKind::Call { args, .. } => {
                    let mut short = 0;
                    let mut reverse = 0;
                    for arg in args {
                        let (s, r) = count_expr(arg);
                        short += s;
                        reverse += r;
                    }
                    (short, reverse)
                }
                hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                    count_expr(expr)
                }
                hir::ExprKind::Field { base, .. } => count_expr(base),
                hir::ExprKind::Binary { lhs, rhs, .. } => {
                    let (l, lr) = count_expr(lhs);
                    let (r, rr) = count_expr(rhs);
                    (l + r, lr + rr)
                }
                _ => (0, 0),
            }
        }
        fn count_stmts(stmts: &[hir::Stmt]) -> (usize, usize) {
            let mut short = 0;
            let mut reverse = 0;
            for stmt in stmts {
                match stmt {
                    hir::Stmt::Assign { expr, .. } | hir::Stmt::Expr(expr) => {
                        let (s, r) = count_expr(expr);
                        short += s;
                        reverse += r;
                    }
                    hir::Stmt::Block { body, .. } => {
                        let (s, r) = count_stmts(body);
                        short += s;
                        reverse += r;
                    }
                    _ => {}
                }
            }
            (short, reverse)
        }
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let (short, reverse) = count_stmts(&main.body);
        assert_eq!(short, 4);
        assert_eq!(reverse, 1);
    }

    #[test]
    fn resolves_reverse_operators_and_automatic_ne() {
        let hir = resolve_str(
            "struct Vec2:\n    x: Int\n    y: Int\n\nstruct Wrap:\n    v: Int\n\ndef Vec2.op_rmul(self: ref Vec2, k: Int) -> Vec2:\n    return Vec2(self.x * k, self.y * k)\n\ndef Vec2.op_eq(self: ref Vec2, other: ref Vec2) -> Bool:\n    return self.x == other.x\n\ndef Wrap.op_radd(self: Wrap, left: Int) -> Int:\n    return self.v + left\n\ndef main():\n    v = Vec2(2, 3)\n    w = 4 * v\n    a = Vec2(1, 2)\n    b = Vec2(2, 3)\n    print(a != b)\n    print(1 + Wrap(5))\n",
        )
        .unwrap();
        fn count_reverse_in_expr(expr: &hir::Expr) -> usize {
            match &expr.kind {
                hir::ExprKind::ReverseCall {
                    receiver, operand, ..
                } => 1 + count_reverse_in_expr(receiver) + count_reverse_in_expr(operand),
                hir::ExprKind::Call { args, .. } => args.iter().map(count_reverse_in_expr).sum(),
                hir::ExprKind::Unary { expr, .. } | hir::ExprKind::Clone { expr } => {
                    count_reverse_in_expr(expr)
                }
                hir::ExprKind::Binary { lhs, rhs, .. } => {
                    count_reverse_in_expr(lhs) + count_reverse_in_expr(rhs)
                }
                hir::ExprKind::Field { base, .. } => count_reverse_in_expr(base),
                hir::ExprKind::Index { base, index, .. } => {
                    count_reverse_in_expr(base) + count_reverse_in_expr(index)
                }
                hir::ExprKind::ListLit(items) | hir::ExprKind::TupleLit(items) => {
                    items.iter().map(count_reverse_in_expr).sum()
                }
                hir::ExprKind::StructLit { fields, .. } | hir::ExprKind::EnumLit { fields, .. } => {
                    fields.iter().map(count_reverse_in_expr).sum()
                }
                _ => 0,
            }
        }
        fn count_reverse_stmts(stmts: &[hir::Stmt]) -> usize {
            stmts
                .iter()
                .map(|stmt| match stmt {
                    hir::Stmt::Assign { expr, .. } => count_reverse_in_expr(expr),
                    hir::Stmt::Expr(expr) => count_reverse_in_expr(expr),
                    hir::Stmt::Block { body, .. } => count_reverse_stmts(body),
                    hir::Stmt::If {
                        then_body,
                        else_body,
                        ..
                    } => {
                        count_reverse_stmts(then_body)
                            + else_body.as_deref().map(count_reverse_stmts).unwrap_or(0)
                    }
                    _ => 0,
                })
                .sum()
        }
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        assert_eq!(count_reverse_stmts(&main.body), 2);

        // The forward method takes precedence when both exist.
        let hir = resolve_str(
            "struct Both:\n    x: Int\n\ndef Both.op_add(self: ref Both, other: ref Both) -> Int:\n    return 1\n\ndef Both.op_radd(self: ref Both, other: ref Both) -> Int:\n    return 2\n\ndef main():\n    b = Both(1)\n    print(b + b)\n",
        )
        .unwrap();
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        assert_eq!(count_reverse_stmts(&main.body), 0);

        let diags = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: ref Wrap) -> Int:\n    return 1\n\ndef main():\n    print(1 + Wrap(5))\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `+` method `Wrap.op_radd` must take 2 parameters")
        }));

        let diags = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_req(self: ref Wrap, left: Int) -> Int:\n    return 1\n\ndef main():\n    w = Wrap(5)\n    print(1 == w)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `==` method `Wrap.op_req` must return `Bool`")
        }));

        let diags = resolve_str(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: ref Wrap, left: ref Int) -> Int:\n    return 1\n\ndef main():\n    w = Wrap(5)\n    print(1 + w)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("parameter `left` of `Wrap.op_radd` is a reference")
        }));

        let diags = resolve_str(
            "struct Point:\n    x: Int\n\ndef Point.op_eq(self: ref Point, other: ref Point) -> Int:\n    return 1\n\ndef main():\n    p = Point(1)\n    print(p != p)\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("operator `==` method `Point.op_eq` must return `Bool`")
        }));
    }

    #[test]
    fn monomorphizes_generic_functions_and_reuses_instances() {
        let hir = resolve_str(
            "struct Point:\n    x: Int\n    y: Int\n\ndef id[T](x: T) -> T:\n    return x\n\ndef pair[A, B](a: A, b: B) -> B:\n    return b\n\ndef nothing[T]() -> Option[T]:\n    return None\n\ndef first[T](xs: List[T]) -> T:\n    return xs[0]\n\ndef main():\n    print(id(1))\n    print(id(True))\n    print(id(2))\n    print(pair(1, 2))\n    print(first([3, 4]))\n    p = first([Point(1, 2), Point(3, 4)])\n    print(p.x)\n    o: Option[Int] = nothing()\n    print(0)\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        assert_eq!(names.0.iter().filter(|name| **name == "id[Int]").count(), 1);
        assert!(names.0.contains(&"id[Bool]"));
        assert!(names.0.contains(&"pair[Int, Int]"));
        assert!(names.0.contains(&"first[Int]"));
        assert!(names.0.contains(&"first[Point]"));
        assert!(names.0.contains(&"nothing[Int]"));
        assert!(names.1.contains(&"octo_fn_id__I"));
        assert!(names.1.contains(&"octo_fn_id__B"));
        assert!(names.1.contains(&"octo_fn_pair__I__I"));
        assert!(names.1.contains(&"octo_fn_first__S5_Point"));
        assert!(names.1.contains(&"octo_fn_nothing__I"));
        assert_eq!(
            hir.main,
            names.0.iter().position(|n| *n == "main").unwrap() as u32
        );
    }

    #[test]
    fn resolves_generic_methods_and_associated_functions_and_rejects_invalid_uses() {
        let hir = resolve_str(
            "struct Box:\n    v: Int\n\ndef Box.get[T](self: ref Box, x: T) -> T:\n    return x\n\ndef Box.choose[T](self: ref Box, x: ref T) -> T:\n    return x.clone()\n\ndef Box.make[T](x: T) -> Option[T]:\n    return Some(x)\n\ndef Box.empty[T]() -> Option[T]:\n    return None\n\ndef Box.passthrough[T](self: ref Box, x: T) -> T:\n    return self.get(x)\n\nenum Crate:\n    Full\n\ndef Crate.value[T](self: ref Crate, x: T) -> T:\n    return x\n\ndef main():\n    b = Box(1)\n    print(b.get(7))\n    print(b.get(True))\n    print(b.passthrough(9))\n    s = \"k\" + \"\"\n    print(b.choose(s))\n    m = Box.make(5)\n    o: Option[Int] = Box.empty()\n    c = Crate.Full()\n    print(c.value(3))\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        for expected in [
            "Box.get[Int]",
            "Box.get[Bool]",
            "Box.choose[Str]",
            "Box.make[Int]",
            "Box.empty[Int]",
            "Box.passthrough[Int]",
            "Crate.value[Int]",
        ] {
            assert!(
                names.0.contains(&expected),
                "missing `{expected}` in {names:?}"
            );
        }
        for expected in [
            "octo_fn_Box.get__I",
            "octo_fn_Box.get__B",
            "octo_fn_Box.choose__S",
            "octo_fn_Box.make__I",
            "octo_fn_Box.empty__I",
            "octo_fn_Box.passthrough__I",
            "octo_fn_Crate.value__I",
        ] {
            assert!(
                names.1.contains(&expected),
                "missing `{expected}` in {names:?}"
            );
        }

        let diags = resolve_str(
            "struct Box:\n    v: Int\n\ndef Box.only[T]() -> Option[T]:\n    return None\n\ndef main():\n    x = Box.only()\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Name
                && diag.message.contains(
                    "cannot infer type parameter `T` for generic associated function `Box.only`",
                )
        }));

        let diags = resolve_str(
            "struct Box:\n    v: Int\n\ndef Box.count[T](self: ref Box) -> Int:\n    return 1\n\ndef main():\n    b = Box(1)\n    print(b.count())\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Name
                && diag
                    .message
                    .contains("cannot infer type parameter `T` for generic method `Box.count`")
        }));

        let diags = resolve_str(
            "struct Box:\n    v: Int\n\ndef Box.same[T](self: ref Box, a: T, b: T) -> T:\n    return a\n\ndef main():\n    b = Box(1)\n    print(b.same(1, True))\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("argument of `Box.same` must be `Int`, found `Bool`")
        }));
    }

    #[test]
    fn resolves_generic_operator_methods_and_reports_diagnostics() {
        let hir = resolve_str(
            "struct Box[T]:\n    value: T\n\nstruct Gate[T]:\n    flag: Bool\n\nstruct Acc:\n    v: Int\n\ndef Box.op_add[T](self: ref Box[T], other: ref Box[T]) -> Box[T]:\n    return Box(self.value.clone())\n\ndef Box.op_eq[T](self: ref Box[T], other: ref Box[T]) -> Bool:\n    return True\n\ndef Box.op_neg[T](self: ref Box[T]) -> Box[T]:\n    return Box(self.value.clone())\n\ndef Box.op_iadd[T](self: mut ref Box[T], other: ref Box[T]):\n    self.value = other.value.clone()\n\ndef Box.op_radd[T](self: ref Box[T], left: T) -> T:\n    return left.clone()\n\ndef Gate.op_rand[T](self: ref Gate[T], left: Bool) -> Bool:\n    return left and self.flag\n\ndef Acc.op_add[T](self: ref Acc, other: T) -> Int:\n    return self.v\n\ndef twice[T](x: Box[T]) -> Box[T]:\n    return x + x\n\ndef main():\n    a = Box(2)\n    b = Box(3)\n    c = a + b\n    print(c.value)\n    print(a == b)\n    print(a != b)\n    n = -a\n    print(n.value)\n    a += b\n    print(a.value)\n    r = 5 + a\n    print(r)\n    g: Gate[Int] = Gate(True)\n    print(False and g)\n    acc = Acc(9)\n    print(acc + True)\n    print(acc + (\"x\" + \"\"))\n    s = Box(\"hi\" + \"\")\n    d = twice(s)\n    print(d.value)\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        for expected in [
            "Box.op_add[Int]",
            "Box.op_eq[Int]",
            "Box.op_neg[Int]",
            "Box.op_iadd[Int]",
            "Box.op_radd[Int]",
            "Gate.op_rand[Int]",
            "Acc.op_add[Bool]",
            "Acc.op_add[Str]",
            "twice[Str]",
        ] {
            assert!(
                names.0.contains(&expected),
                "missing `{expected}` in {names:?}"
            );
        }
        for expected in [
            "octo_fn_Box.op_add__I",
            "octo_fn_Box.op_eq__I",
            "octo_fn_Box.op_neg__I",
            "octo_fn_Box.op_iadd__I",
            "octo_fn_Box.op_radd__I",
            "octo_fn_Gate.op_rand__I",
            "octo_fn_Acc.op_add__B",
            "octo_fn_Acc.op_add__S",
            "octo_fn_twice__S",
        ] {
            assert!(
                names.1.contains(&expected),
                "missing `{expected}` in {names:?}"
            );
        }
        assert_eq!(hir.functions.len(), names.0.len());
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));

        let cases: [(&str, Code, &str); 8] = [
            (
                "struct AddBad[T]:\n    v: T\n\ndef AddBad.op_add[T](self: ref AddBad[T]) -> Int:\n    return 0\n\ndef main():\n    a = AddBad(1)\n    print(a + a)\n",
                Code::Type,
                "operator `+` method `AddBad.op_add` must take 2 parameters (self and one operand), found 1",
            ),
            (
                "struct EqBad[T]:\n    v: T\n\ndef EqBad.op_eq[T](self: ref EqBad[T], other: ref EqBad[T]) -> Int:\n    return 1\n\ndef main():\n    a = EqBad(1)\n    print(a == a)\n",
                Code::Type,
                "operator `==` method `EqBad.op_eq` must return `Bool`, found `Int`",
            ),
            (
                "struct InPlaceBad[T]:\n    v: T\n\ndef InPlaceBad.op_iadd[T](self: ref InPlaceBad[T], other: ref InPlaceBad[T]):\n    return\n\ndef main():\n    a = InPlaceBad(1)\n    a += a\n",
                Code::Type,
                "operator `+=` method `InPlaceBad.op_iadd` must take `self` as `mut ref InPlaceBad`",
            ),
            (
                "struct RetBad[T]:\n    v: T\n\ndef RetBad.op_iadd[T](self: mut ref RetBad[T], other: ref RetBad[T]) -> Int:\n    return 1\n\ndef main():\n    a = RetBad(1)\n    a += a\n",
                Code::Type,
                "operator `+=` method `RetBad.op_iadd` must return `None`, found `Int`",
            ),
            (
                "struct InferBad:\n    v: Int\n\ndef InferBad.op_not[T](self: ref InferBad) -> Bool:\n    return True\n\ndef main():\n    a = InferBad(1)\n    print(not a)\n",
                Code::Name,
                "cannot infer type parameter `T` for generic operator method `InferBad.op_not`",
            ),
            (
                "struct ArgBad[T]:\n    v: T\n\ndef ArgBad.op_add[T](self: ref ArgBad[T], other: ref ArgBad[T]) -> ArgBad[T]:\n    return ArgBad(self.v.clone())\n\ndef main():\n    a: ArgBad[Int] = ArgBad(1)\n    b: ArgBad[Str] = ArgBad(\"x\" + \"\")\n    print(a + b)\n",
                Code::Type,
                "argument of `ArgBad.op_add` must be `ArgBad[Int]`, found `ArgBad[Str]`",
            ),
            (
                "struct RevBad[T]:\n    v: T\n\ndef RevBad.op_radd[T](self: ref RevBad[T], left: T) -> T:\n    return left.clone()\n\ndef main():\n    b: RevBad[Int] = RevBad(1)\n    print(\"x\" + b)\n",
                Code::Type,
                "argument of `RevBad.op_radd` must be `Int`, found `Str`",
            ),
            (
                "struct Box[T]:\n    value: T\n\ndef Box.op_add[T](self: ref Box[T], other: ref Box[T]) -> Box[T]:\n    return Box(self.value + other.value)\n\ndef main():\n    return\n",
                Code::Type,
                "operator `+` cannot be applied to `T` and `T`",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_custom_indexing_methods_and_reports_diagnostics() {
        let hir = resolve_str(
            "struct Bag:\n    items: List[Int]\n\ndef Bag.op_index_get(self: ref Bag, index: Int) -> Int:\n    return self.items[index]\n\ndef Bag.op_index_set(self: mut ref Bag, index: Int, value: Int):\n    self.items[index] = value\n\nstruct Box[T]:\n    value: T\n    tag: Int\n\ndef Box.op_index_get[T](self: ref Box[T], index: Int) -> T:\n    return self.value.clone()\n\ndef Box.op_index_set[T](self: mut ref Box[T], index: Int, value: T):\n    self.value = value\n\ndef first[T](x: ref Box[T]) -> T:\n    return x[0]\n\nstruct Dict:\n    keys: List[Str]\n    vals: List[Int]\n\ndef Dict.op_index_get(self: ref Dict, key: Str) -> Int:\n    return self.vals[0]\n\ndef Dict.op_index_set(self: mut ref Dict, key: Str, value: Int):\n    self.vals[0] = value\n\nstruct Echo:\n    n: Int\n\ndef Echo.op_index_get[K](self: ref Echo, key: K) -> Int:\n    return self.n\n\ndef Echo.op_index_set[K](self: mut ref Echo, key: K, value: Int):\n    self.n = value\n\nenum Store:\n    One(Int)\n    Two\n\ndef Store.op_index_get(self: ref Store, index: Int) -> Int:\n    return 1\n\ndef main():\n    b = Bag([3, 4])\n    print(b[1])\n    b[0] = 9\n    x = Box(5, 1)\n    print(x[0])\n    x[1] = 7\n    print(first(x))\n    s = Box(\"hi\" + \"\", 1)\n    print(first(s))\n    d = Dict([\"a\" + \"\"], [11])\n    print(d[\"a\" + \"\"])\n    d[\"a\" + \"\"] = 12\n    e = Echo(8)\n    print(e[True])\n    print(e[\"k\" + \"\"])\n    e[False] = 3\n    st = Store.One(1)\n    print(st[0])\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: (Vec<&str>, Vec<&str>) = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .unzip();
        for expected in [
            "Bag.op_index_get",
            "Bag.op_index_set",
            "Box.op_index_get[Int]",
            "Box.op_index_get[Str]",
            "Box.op_index_set[Int]",
            "first[Int]",
            "first[Str]",
            "Dict.op_index_get",
            "Dict.op_index_set",
            "Echo.op_index_get[Bool]",
            "Echo.op_index_get[Str]",
            "Echo.op_index_set[Bool]",
            "Store.op_index_get",
        ] {
            assert!(
                names.0.contains(&expected),
                "missing `{expected}` in {names:?}"
            );
        }
        for expected in [
            "octo_fn_Bag.op_index_get",
            "octo_fn_Bag.op_index_set",
            "octo_fn_Box.op_index_get__I",
            "octo_fn_Box.op_index_get__S",
            "octo_fn_Box.op_index_set__I",
            "octo_fn_first__I",
            "octo_fn_first__S",
            "octo_fn_Dict.op_index_get",
            "octo_fn_Dict.op_index_set",
            "octo_fn_Echo.op_index_get__B",
            "octo_fn_Echo.op_index_get__S",
            "octo_fn_Echo.op_index_set__B",
            "octo_fn_Store.op_index_get",
        ] {
            assert!(
                names.1.contains(&expected),
                "missing `{expected}` in {names:?}"
            );
        }

        let cases: [(&str, Code, &str); 13] = [
            (
                "struct NoGet:\n    x: Int\n\ndef main():\n    n = NoGet(1)\n    print(n[0])\n",
                Code::Type,
                "cannot index value of type `NoGet`; type `NoGet` has no `op_index_get` method",
            ),
            (
                "struct ArityGet:\n    x: Int\n\ndef ArityGet.op_index_get(self: ref ArityGet) -> Int:\n    return self.x\n\ndef main():\n    a = ArityGet(1)\n    print(a[0])\n",
                Code::Type,
                "indexing method `ArityGet.op_index_get` must take 2 parameters (self and one index), found 1",
            ),
            (
                "struct NoneGet:\n    x: Int\n\ndef NoneGet.op_index_get(self: ref NoneGet, index: Int):\n    return\n\ndef main():\n    a = NoneGet(1)\n    print(a[0])\n",
                Code::Type,
                "indexing method `NoneGet.op_index_get` must return a value",
            ),
            (
                "struct NoSet:\n    x: Int\n\ndef NoSet.op_index_get(self: ref NoSet, index: Int) -> Int:\n    return self.x\n\ndef main():\n    a = NoSet(1)\n    a[0] = 2\n",
                Code::Type,
                "custom indexing on `NoSet` cannot be assigned; type `NoSet` has no `op_index_set` method",
            ),
            (
                "struct BadSetMode:\n    x: Int\n\ndef BadSetMode.op_index_set(self: ref BadSetMode, index: Int, value: Int):\n    return\n\ndef main():\n    a = BadSetMode(1)\n    a[0] = 2\n",
                Code::Type,
                "indexing method `BadSetMode.op_index_set` must take `self` as `mut ref BadSetMode`",
            ),
            (
                "struct BadSetRet:\n    x: Int\n\ndef BadSetRet.op_index_set(self: mut ref BadSetRet, index: Int, value: Int) -> Int:\n    return 0\n\ndef main():\n    a = BadSetRet(1)\n    a[0] = 2\n",
                Code::Type,
                "indexing method `BadSetRet.op_index_set` must return `None`, found `Int`",
            ),
            (
                "struct BadSetArity:\n    x: Int\n\ndef BadSetArity.op_index_set(self: mut ref BadSetArity, value: Int):\n    return\n\ndef main():\n    a = BadSetArity(1)\n    a[0] = 2\n",
                Code::Type,
                "indexing method `BadSetArity.op_index_set` must take 3 parameters (self, index, and value), found 2",
            ),
            (
                "struct Bag:\n    x: Int\n\ndef Bag.op_index_get(self: ref Bag, index: Int) -> Int:\n    return self.x\n\ndef Bag.op_index_set(self: mut ref Bag, index: Int, value: Int):\n    self.x = value\n\ndef main():\n    b = Bag(1)\n    b[0] += 1\n",
                Code::Type,
                "custom indexing on `Bag` does not produce a place",
            ),
            (
                "struct Bag:\n    x: Int\n\ndef Bag.op_index_get(self: ref Bag, index: Int) -> Int:\n    return self.x\n\ndef Bag.op_index_set(self: mut ref Bag, index: Int, value: Int):\n    self.x = value\n\nstruct Holder:\n    bag: Bag\n\ndef main():\n    h = Holder(Bag(1))\n    h.bag[0] = 2\n",
                Code::Type,
                "custom indexing assignment target must be a variable",
            ),
            (
                "struct Wrap:\n    x: Int\n\ndef Wrap.op_index_get(self: ref Wrap, index: Int) -> Wrap:\n    return Wrap(self.x)\n\ndef main():\n    w = Wrap(1)\n    print(w[0][0])\n",
                Code::Type,
                "indexing requires a list variable, field, or list element",
            ),
            (
                "struct Bag:\n    x: Int\n\ndef Bag.op_index_get(self: ref Bag, index: Int) -> Int:\n    return self.x\n\ndef main():\n    b = Bag(1)\n    print(b[True])\n",
                Code::Type,
                "argument of `Bag.op_index_get` must be `Int`, found `Bool`",
            ),
            (
                "struct Bag:\n    x: Int\n\ndef Bag.op_index_set(self: mut ref Bag, index: Int, value: Int):\n    self.x = value\n\ndef main():\n    b = Bag(1)\n    b[0] = True\n",
                Code::Type,
                "argument of `Bag.op_index_set` must be `Int`, found `Bool`",
            ),
            (
                "struct RefSet:\n    x: Int\n\ndef RefSet.op_index_set(self: mut ref RefSet, index: Int, value: Int):\n    self.x = value\n\ndef write(a: ref RefSet):\n    a[0] = 2\n\ndef main():\n    return\n",
                Code::Ownership,
                "cannot pass `a` as `mut ref`: it is an immutable reference",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_explicit_call_type_arguments_and_rejects_invalid_uses() {
        let hir = resolve_str(
            "struct Box:\n    v: Int\n\ndef Box.get[T](self: ref Box, x: T) -> T:\n    return x\n\ndef Box.only[T]() -> Option[T]:\n    return None\n\nenum Crate:\n    Full\n\ndef Crate.value[T](self: ref Crate, x: T) -> T:\n    return x\n\ndef tag[T]() -> Int:\n    return 3\n\ndef pair[A, B](a: A, b: B) -> Int:\n    return 1\n\ndef id[T](x: T) -> T:\n    return x\n\ndef wrap[T](x: T) -> Int:\n    return tag[T]()\n\ndef main():\n    print(tag[Int]())\n    print(tag[Bool]())\n    print(pair[Int, Bool](1, True))\n    print(id[Int](2))\n    b = Box(1)\n    print(b.get[Int](3))\n    o: Option[Int] = Box.only[Int]()\n    c = Crate.Full()\n    print(c.value[Bool](False))\n    print(wrap[Int](5))\n    xs = [1, 2]\n    print(xs[1])\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        let names: Vec<&str> = hir.functions.iter().map(|f| f.name.as_str()).collect();
        for expected in [
            "tag[Int]",
            "tag[Bool]",
            "pair[Int, Bool]",
            "id[Int]",
            "Box.get[Int]",
            "Box.only[Int]",
            "Crate.value[Bool]",
            "wrap[Int]",
        ] {
            assert!(
                names.contains(&expected),
                "missing `{expected}` in {names:?}"
            );
        }

        let diags = resolve_str(
            "def tag[T]() -> Int:\n    return 1\n\ndef main():\n    print(tag[None]())\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("None cannot be used as a type argument")
        }));

        let diags = resolve_str(
            "def tag[T]() -> Int:\n    return 1\n\ndef main():\n    print(tag[Int, Bool]())\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("generic function `tag` expects 1 type argument, found 2")
        }));

        let diags = resolve_str(
            "def tag[T]() -> Int:\n    return 1\n\ndef main():\n    print(tag[Missing]())\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|diag| diag.code == Code::Type
                    && diag.message.contains("unknown type `Missing`"))
        );

        let diags = resolve_str(
            "def id[T](x: T) -> T:\n    return x\n\ndef main():\n    print(id[Bool](1))\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("argument of `id` must be `Bool`, found `Int`")
        }));

        let diags = resolve_str(
            "def add(a: Int, b: Int) -> Int:\n    return a + b\n\ndef main():\n    print(add[Int](1, 2))\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("function `add` does not take type arguments")
        }));

        let diags = resolve_str(
            "struct Box:\n    v: Int\n\ndef Box.pick(self: ref Box, x: Int) -> Int:\n    return x\n\ndef Box.count() -> Int:\n    return 1\n\ndef main():\n    b = Box(1)\n    print(b.pick[Int](1))\n    print(Box.count[Int]())\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("method `Box.pick` does not take type arguments")
        }));
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("associated function `Box.count` does not take type arguments")
        }));

        let diags =
            resolve_str("enum Crate:\n    Full\n\ndef main():\n    print(Crate.Full[Int]())\n")
                .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("variant `Crate.Full` does not take type arguments")
        }));

        let diags = resolve_str(
            "def tag[T]() -> Int:\n    return 1\n\ndef main():\n    v: Vector[Int, 4] = Vector.splat(0)\n    print(v.len[Int]())\n    print(Vector.splat[Int](1))\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("vector method `len` does not take type arguments")
        }));
        assert!(diags.iter().any(|diag| {
            diag.code == Code::Type
                && diag
                    .message
                    .contains("`Vector.splat` does not take type arguments")
        }));
    }

    #[test]
    fn diagnoses_generic_inference_conflicts_and_limits() {
        let diags = resolve_str(
            "def same[T](a: T, b: T) -> T:\n    return a\n\ndef main():\n    print(same(1, True))\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Type
                && d.message
                    .contains("argument of `same` must be `Int`, found `Bool`")
        }));

        let diags = resolve_str(
            "def empty[T]() -> Option[T]:\n    return None\n\ndef main():\n    x = empty()\n    return\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Name
                && d.message
                    .contains("cannot infer type parameter `T` for generic function `empty`")
        }));

        let diags = resolve_str(
            "def grow[T](x: Option[T]) -> Int:\n    return grow(Some(x))\n\ndef main():\n    print(grow(Some(1)))\n",
        )
        .unwrap_err();
        assert!(diags.iter().any(|d| {
            d.code == Code::Name
                && d.message
                    .contains("generic instantiation depth limit (16) exceeded for `grow`")
        }));
    }

    #[test]
    fn resolves_compile_time_constants_and_inlines_literals() {
        let hir = resolve_str(
            "pub const BASE: Int = 2\nconst TOTAL: Int = BASE * 3 + 1\nconst FLAG: Bool = TOTAL == 7 and not False\nconst LABEL: Str = \"oc\" + \"to\"\nconst SAFE: Bool = False and (1 / 0 == 0)\nconst GUARD: Bool = True or (1 / 0 == 0)\ndef main():\n    print(TOTAL)\n    print(FLAG)\n    print(LABEL)\n    print(SAFE)\n    print(GUARD)\n",
        )
        .unwrap();
        let values: Vec<&hir::ConstValue> = hir.constants.iter().map(|c| &c.value).collect();
        assert_eq!(
            values,
            vec![
                &hir::ConstValue::Int(2),
                &hir::ConstValue::Int(7),
                &hir::ConstValue::Bool(true),
                &hir::ConstValue::Str("octo".to_string()),
                &hir::ConstValue::Bool(false),
                &hir::ConstValue::Bool(true),
            ]
        );
        assert!(hir.constants[0].visible);
        assert_eq!(hir.constants[0].ty, Ty::Int);
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        let mut args = Vec::new();
        for stmt in &main.body {
            if let hir::Stmt::Block { body, .. } = stmt {
                for inner in body {
                    if let hir::Stmt::Expr(expr) = inner
                        && let hir::ExprKind::Call {
                            args: call_args, ..
                        } = &expr.kind
                    {
                        args.push(call_args[0].kind.clone());
                    }
                }
            }
        }
        assert_eq!(
            args,
            vec![
                hir::ExprKind::Int(7),
                hir::ExprKind::Bool(true),
                hir::ExprKind::Str("octo".to_string()),
                hir::ExprKind::Bool(false),
                hir::ExprKind::Bool(true),
            ]
        );
    }

    #[test]
    fn diagnoses_invalid_constants() {
        let cases: [(&str, Code, &str); 9] = [
            (
                "const X: List[Int] = []\ndef main():\n    print(0)\n",
                Code::Const,
                "constant `X` must have type Int, Bool, or Str",
            ),
            (
                "const X: Int = len(\"a\")\ndef main():\n    print(0)\n",
                Code::Const,
                "expression is not allowed in a compile-time constant",
            ),
            (
                "const X: Bool = 1\ndef main():\n    print(0)\n",
                Code::Type,
                "constant `X` has type `Bool`, but its value has type `Int`",
            ),
            (
                "const A: Int = B\nconst B: Int = A\ndef main():\n    print(0)\n",
                Code::Const,
                "constant `A` has a cyclic definition",
            ),
            (
                "const X: Int = 9223372036854775807 + 1\ndef main():\n    print(0)\n",
                Code::Const,
                "constant expression overflows Int in `+`",
            ),
            (
                "const X: Int = 1 / 0\ndef main():\n    print(0)\n",
                Code::Const,
                "division by zero in constant expression",
            ),
            (
                "const X: Int = MISSING\ndef main():\n    print(0)\n",
                Code::Const,
                "`MISSING` is not a visible constant",
            ),
            (
                "const X: Int = 1\ndef X():\n    return\ndef main():\n    print(0)\n",
                Code::Name,
                "duplicate top-level name `X`",
            ),
            (
                "const Int: Int = 1\ndef main():\n    print(0)\n",
                Code::Name,
                "`Int` is reserved",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn rejects_bad_constant_operands() {
        let cases = [
            "const X: Int = not 1\ndef main():\n    print(0)\n",
            "const X: Int = \"a\" - \"b\"\ndef main():\n    print(0)\n",
            "const X: Bool = 1 < \"a\"\ndef main():\n    print(0)\n",
            "const X: Bool = 1 and True\ndef main():\n    print(0)\n",
            "const X: Int = -9223372036854775807 - 1\nconst Y: Int = -X - 1\ndef main():\n    print(0)\n",
        ];
        for source in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .all(|diag| matches!(diag.code, Code::Type | Code::Const)),
                "unexpected diagnostics for `{source}`: {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_refs_and_list_loop() {
        let hir = resolve_str(
            "def inc(x: mut ref Int):\n    x = x + 1\n\ndef main():\n    n = 0\n    inc(n)\n    xs = [1, 2]\n    for x in xs:\n        print(x)\n",
        )
        .unwrap();
        assert_eq!(hir.functions.len(), 2);
        assert_eq!(
            hir.functions[0].locals[0].kind,
            LocalKind::ParamRef { mutable: true }
        );
    }

    #[test]
    fn monomorphizes_generic_structs_and_enums() {
        let hir = resolve_str(
            "struct Holder:\n    boxed: Box[Int]\n    items: List[Box[Int]]\n\nstruct Box[T]:\n    value: T\n\nstruct Pair[A, B]:\n    first: A\n    second: B\n\nenum Maybe[T]:\n    Some(T)\n    Empty\n\ndef Box.get[T](self: ref Box[T]) -> T:\n    return self.value.clone()\n\ndef make_pair[T](x: T, y: T) -> Pair[T, T]:\n    return Pair(x, y)\n\ndef maybe_or[T](self: ref Maybe[T], fallback: T) -> T:\n    match self.clone():\n        case Maybe.Some(v):\n            return v\n        case Maybe.Empty:\n            return fallback\n\ndef main():\n    b = Box(4)\n    print(b.get())\n    s = Box(\"x\" + \"\")\n    print(s.get())\n    p: Pair[Int, Bool] = Pair(1, True)\n    print(p.first)\n    q = make_pair(2, 3)\n    print(q.second)\n    m: Maybe[Int] = Maybe.Some(5)\n    print(maybe_or(m, 0))\n    e: Maybe[Int] = Maybe.Empty[Int]()\n    print(maybe_or(e, 1))\n    sm: Maybe[Str] = Maybe.Empty\n    print(maybe_or(sm, \"f\" + \"\"))\n    boxes: List[Box[Int]] = [Box(1), Box(2)]\n    holder = Holder(Box(3), boxes)\n    print(holder.boxed.value)\n    first = holder.items[0]\n    print(first.value)\n",
        )
        .unwrap();
        assert!(hir.functions.iter().all(|f| f.type_params.is_empty()));
        assert!(hir.structs.iter().all(|s| s.type_params.is_empty()));
        assert!(hir.enums.iter().all(|e| e.type_params.is_empty()));
        fn contains_template(ty: &Ty) -> bool {
            match ty {
                Ty::Param(_) | Ty::Generic(_, _) => true,
                Ty::List(inner) | Ty::Option(inner) | Ty::Vector(inner, _) => {
                    contains_template(inner)
                }
                Ty::Tuple(elems) => elems.iter().any(contains_template),
                Ty::Result(ok, err) => contains_template(ok) || contains_template(err),
                Ty::Int | Ty::Bool | Ty::Str | Ty::None | Ty::Struct(_) | Ty::Enum(_) => false,
            }
        }
        for def in &hir.structs {
            assert!(def.fields.iter().all(|field| !contains_template(&field.ty)));
        }
        for def in &hir.enums {
            assert!(
                def.variants
                    .iter()
                    .all(|variant| variant.fields.iter().all(|ty| !contains_template(ty)))
            );
        }
        for function in &hir.functions {
            assert!(!contains_template(&function.ret_ty));
            assert!(
                function
                    .locals
                    .iter()
                    .all(|local| !contains_template(&local.ty))
            );
        }
        let struct_names: Vec<&str> = hir.structs.iter().map(|s| s.name.as_str()).collect();
        assert!(struct_names.contains(&"Box$I"));
        assert!(struct_names.contains(&"Box$S"));
        assert!(struct_names.contains(&"Pair$I$B"));
        assert!(struct_names.contains(&"Pair$I$I"));
        let enum_names: Vec<&str> = hir.enums.iter().map(|e| e.name.as_str()).collect();
        assert!(enum_names.contains(&"Maybe$I"));
        assert!(enum_names.contains(&"Maybe$S"));
        let box_i = hir.structs.iter().find(|s| s.name == "Box$I").unwrap();
        assert_eq!(box_i.fields[0].ty, Ty::Int);
        let pair = hir.structs.iter().find(|s| s.name == "Pair$I$B").unwrap();
        assert_eq!(pair.fields[0].ty, Ty::Int);
        assert_eq!(pair.fields[1].ty, Ty::Bool);
        let maybe_s = hir.enums.iter().find(|e| e.name == "Maybe$S").unwrap();
        assert_eq!(maybe_s.variants[0].fields, vec![Ty::Str]);
        let functions: Vec<(&str, &str)> = hir
            .functions
            .iter()
            .map(|f| (f.name.as_str(), f.symbol.as_str()))
            .collect();
        for expected in [
            "Box.get[Int]",
            "Box.get[Str]",
            "make_pair[Int]",
            "maybe_or[Int]",
            "maybe_or[Str]",
        ] {
            assert!(
                functions.iter().any(|(name, _)| *name == expected),
                "missing `{expected}` in {functions:?}"
            );
        }
        for expected in [
            "octo_fn_Box.get__I",
            "octo_fn_Box.get__S",
            "octo_fn_make_pair__I",
            "octo_fn_maybe_or__I",
            "octo_fn_maybe_or__S",
        ] {
            assert!(
                functions.iter().any(|(_, symbol)| *symbol == expected),
                "missing `{expected}` in {functions:?}"
            );
        }
    }

    #[test]
    fn diagnoses_invalid_generic_structs_and_enums() {
        let cases: [(&str, Code, &str); 13] = [
            (
                "struct Box[T]:\n    value: T\n\ndef main():\n    a: Box = Box(1)\n",
                Code::Type,
                "type `Box` expects 1 type argument",
            ),
            (
                "struct Box[T]:\n    value: T\n\ndef main():\n    a: Box[Int, Bool] = Box(1)\n",
                Code::Type,
                "type `Box` expects 1 type argument, found 2",
            ),
            (
                "struct Node[T]:\n    next: Node[T]\n\ndef main():\n    return\n",
                Code::Type,
                "recursive type `Node` has infinite size",
            ),
            (
                "struct Dup[T, T]:\n    value: T\n\ndef main():\n    return\n",
                Code::Name,
                "duplicate type parameter `T`",
            ),
            (
                "struct Clash[Int]:\n    value: Int\n\ndef main():\n    return\n",
                Code::Name,
                "type parameter `Int` conflicts with a built-in or user type name",
            ),
            (
                "struct Tag[T]:\n    value: Int\n\ndef main():\n    x = Tag(1)\n",
                Code::Name,
                "cannot infer type parameter `T` for generic struct `Tag`",
            ),
            (
                "enum Maybe[T]:\n    Some(T)\n    Empty\n\ndef main():\n    x = Maybe.Empty\n",
                Code::Name,
                "cannot infer type parameter `T` for generic variant `Maybe.Empty`",
            ),
            (
                "enum Maybe[T]:\n    Some(T)\n    Empty\n\ndef main():\n    x: Maybe[Int] = Maybe.Some(True)\n",
                Code::Type,
                "variant field has type `Bool`, expected `Int`",
            ),
            (
                "struct Box[T]:\n    value: T\n\ndef Box.pick[T](self: ref Box[T], other: T) -> T:\n    return other\n\ndef main():\n    b = Box(1)\n    print(b.pick[Bool](True))\n",
                Code::Type,
                "receiver of method `Box.pick` must be `Box[Bool]`, found `Box[Int]`",
            ),
            (
                "struct Box[T]:\n    value: T\n\ndef Box.op_add[T](self: ref Box[T]) -> Box[T]:\n    return Box(self.value.clone())\n\ndef main():\n    a = Box(1)\n    print(a + a)\n",
                Code::Type,
                "operator `+` method `Box.op_add` must take 2 parameters",
            ),
            (
                "struct Node[T]:\n    next: Node[List[T]]\n\ndef main():\n    return\n",
                Code::Type,
                "recursive type `Node` has infinite size",
            ),
            (
                "enum Tree[T]:\n    Leaf\n    Branch(Tree[List[T]])\n\ndef main():\n    return\n",
                Code::Type,
                "recursive type `Tree` has infinite size",
            ),
            (
                "struct A[T]:\n    b: B[List[T]]\n\nstruct B[U]:\n    a: A[U]\n\ndef main():\n    return\n",
                Code::Type,
                "recursive type `A` has infinite size",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_tuple_types_literals_and_numeric_fields() {
        let hir = resolve_str(
            "def pair(a: Int, b: Str) -> (Int, Str):\n    return (a, b)\n\ndef main():\n    p: (Int, Str) = pair(1, \"x\" + \"\")\n    print(p.1)\n    p.0 = 4\n    c: (Int, Bool) = (2, True)\n    d = c\n    t: (Int, (Bool, Str)) = (5, (False, \"y\" + \"\"))\n    print(t.1.0)\n",
        )
        .unwrap();
        let defs = hir.defs();
        assert!(defs.is_copy(&Ty::Tuple(vec![Ty::Int, Ty::Bool])));
        assert!(!defs.is_copy(&Ty::Tuple(vec![Ty::Int, Ty::Str])));
        assert_eq!(hir.functions[0].ret_ty, Ty::Tuple(vec![Ty::Int, Ty::Str]));
        let main = hir.functions.iter().find(|f| f.name == "main").unwrap();
        assert!(
            main.locals
                .iter()
                .any(|local| local.name == "p" && local.ty == Ty::Tuple(vec![Ty::Int, Ty::Str]))
        );
        assert!(main.locals.iter().any(|local| local.name == "t"
            && local.ty == Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![Ty::Bool, Ty::Str]),])));

        let cases: [(&str, Code, &str); 4] = [
            (
                "def main():\n    p: (Int, Str) = (1, \"x\" + \"\")\n    print(p.2)\n",
                Code::Name,
                "tuple field `2` is out of range",
            ),
            (
                "def main():\n    p: (Int, Str) = (1, \"x\" + \"\")\n    print(p.name)\n",
                Code::Name,
                "tuple has no field `name`",
            ),
            (
                "def main():\n    x: (Int, Bool) = (1, 2)\n",
                Code::Type,
                "tuple element has type `Int`, expected `Bool`",
            ),
            (
                "def main():\n    x: (Int, Bool) = (1, True, 2)\n",
                Code::Type,
                "tuple literal has 3 element(s), expected 2",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }
    #[test]
    fn resolves_tuple_match_patterns_and_matrix_diagnostics() {
        let hir = resolve_str(
            "def f(p: ((Int, Str), Bool)) -> Str:\n    match p:\n        case ((1, \"a\"), True):\n            return \"leaf\"\n        case ((n, s), True):\n            return s\n        case (_, False):\n            return \"false\"\n\ndef main():\n    print(f(((1, \"a\"), True)))\n",
        )
        .unwrap();
        let f = hir.functions.iter().find(|f| f.name == "f").unwrap();
        assert!(
            f.locals
                .iter()
                .any(|local| local.hidden && local.name == "__match_scrutinee")
        );
        let hir::Stmt::Block { body, .. } = &f.body[0] else {
            panic!("expected root block");
        };
        let hir::Stmt::Block {
            locals: hidden_locals,
            body: match_body,
        } = &body[0]
        else {
            panic!("expected lowered match block");
        };
        assert_eq!(hidden_locals.len(), 1);
        assert!(matches!(match_body[0], hir::Stmt::Assign { .. }));
        assert!(matches!(match_body[1], hir::Stmt::If { .. }));
        assert!(
            !format!("{:?}", f.body).contains("Stmt::Match"),
            "tuple match should lower to If/Destructure"
        );

        let cases: [(&str, Code, &str); 5] = [
            (
                "def f(x: Int) -> Int:\n    match (x, True):\n        case (1, True):\n            return 1\n        case (_, False):\n            return 2\n    return 0\n\ndef main():\n    print(f(1))\n",
                Code::Match,
                "non-exhaustive match: missing pattern",
            ),
            (
                "def f(x: Int) -> Int:\n    match (x, True):\n        case (_, True):\n            return 1\n        case (1, True):\n            return 2\n        case (_, False):\n            return 3\n\ndef main():\n    print(f(1))\n",
                Code::Match,
                "unreachable match arm",
            ),
            (
                "def f(p: (Int, Bool)) -> Int:\n    match p:\n        case (True, 1):\n            return 1\n\ndef main():\n    return\n",
                Code::Type,
                "literal pattern has type `Bool`, expected `Int`",
            ),
            (
                "def f(p: (Int, Bool)) -> Int:\n    match p:\n        case (1, True, 2):\n            return 1\n\ndef main():\n    return\n",
                Code::Type,
                "tuple pattern expects 2 element(s), found 3",
            ),
            (
                "def f(p: (Int, Int)) -> Int:\n    match p:\n        case (x, x):\n            return x\n\ndef main():\n    return\n",
                Code::Name,
                "duplicate pattern binding `x`",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_or_patterns_with_matrix_diagnostics() {
        let hir = resolve_str(
            "def f(p: (Int, Int)) -> Int:\n    match p:\n        case (1, x) | (2, x):\n            return x\n        case (y, _):\n            return y\n\ndef main():\n    print(f((1, 9)))\n",
        )
        .unwrap();
        let f = hir.functions.iter().find(|f| f.name == "f").unwrap();
        assert!(
            format!("{:?}", f.body).contains("Or"),
            "or-pattern condition should lower to an Or test"
        );

        let cases: [(&str, Code, &str); 4] = [
            (
                "def f(p: (Int, Int)) -> Int:\n    match p:\n        case (1, x) | (2, y):\n            return x\n        case (_, _):\n            return 0\n\ndef main():\n    print(f((1, 2)))\n",
                Code::Type,
                "or-pattern alternatives must bind the same names at the same positions",
            ),
            (
                "def f(p: (Int, Bool)) -> Int:\n    match p:\n        case (_, True):\n            return 1\n        case (1 | 2, True):\n            return 2\n        case (_, False):\n            return 3\n\ndef main():\n    print(f((1, True)))\n",
                Code::Match,
                "unreachable match arm",
            ),
            (
                "def f(x: Int) -> Int:\n    match (x, True):\n        case (1, True):\n            return 1\n        case (_, False):\n            return 2\n    return 0\n\ndef main():\n    print(f(1))\n",
                Code::Match,
                "missing pattern `(_, True)`",
            ),
            (
                "def f(o: Option[Int]) -> Int:\n    match o:\n        case Some(v) | None:\n            return 0\n\ndef main():\n    print(f(Some(1)))\n",
                Code::Type,
                "or-pattern alternatives must bind the same names and types at the same positions",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_enum_or_patterns_with_guards_and_diagnostics() {
        let source = r#"enum Mode:
    Big(Int)
    Small(Int)
    Zero

def mode_value(m: Mode) -> Int:
    match m:
        case Mode.Big(x) | Mode.Small(x) if x > 0:
            return x + 100
        case Mode.Big(x) | Mode.Small(x):
            return -x
        case Mode.Zero:
            return 0

def main():
    print(mode_value(Mode.Big(6)))
"#;
        let hir = resolve_str(source).expect("enum or-patterns resolve");
        let f = hir
            .functions
            .iter()
            .find(|function| function.name == "mode_value")
            .unwrap();
        let hir::Stmt::Block { body, .. } = &f.body[0] else {
            panic!("expected root block");
        };
        let hir::Stmt::Match { arms, .. } = &body[0] else {
            panic!("expected enum Match");
        };
        assert_eq!(
            arms.len(),
            3,
            "or alternatives expand to one arm per variant"
        );
        assert!(format!("{:?}", arms).contains("Clone {"));
        assert!(format!("{:?}", arms).contains("If {"));

        let cases: [(&str, Code, &str); 4] = [
            (
                "def f(o: Option[Int]) -> Int:\n    match o:\n        case Some(v) | None:\n            return 0\n\ndef main():\n    print(f(Some(1)))\n",
                Code::Type,
                "or-pattern alternatives must bind the same names and types at the same positions",
            ),
            (
                "enum E:\n    A(Int)\n    B(Str)\n    C\n\ndef f(e: E) -> Int:\n    match e:\n        case E.A(x) | E.B(x):\n            return 0\n        case E.C:\n            return 1\n\ndef main():\n    print(f(E.C))\n",
                Code::Type,
                "or-pattern alternatives must bind the same names and types at the same positions",
            ),
            (
                "enum E:\n    A\n    B\n\ndef f(e: E) -> Int:\n    match e:\n        case E.A | E.A:\n            return 1\n        case E.B:\n            return 2\n\ndef main():\n    print(f(E.A))\n",
                Code::Match,
                "duplicate match arm for variant `A`",
            ),
            (
                "enum E:\n    A(Int)\n    B\n\ndef f(e: E) -> Int:\n    match e:\n        case E.A(x) | E.B if x > 0:\n            return x\n        case E.A(x):\n            return x\n        case E.B:\n            return 0\n\ndef main():\n    print(f(E.B))\n",
                Code::Type,
                "or-pattern alternatives must bind the same names and types at the same positions",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_tuple_match_guards_and_diagnostics() {
        let source = r#"def classify(p: (Int, Str)) -> Int:
    requires p.0 >= 0
    ensures result >= 0
    match p:
        case (0, s) if s == "zero":
            return 10
        case (0, s):
            return 20
        case (x, s) if x > 5:
            return x
        case (x, _):
            return x

def main():
    print(classify((0, "zero")))
"#;
        let hir = resolve_str(source).unwrap();
        let classify = hir
            .functions
            .iter()
            .find(|function| function.name == "classify")
            .unwrap();
        assert!(
            classify
                .locals
                .iter()
                .any(|local| local.hidden && local.name == "__guard_src")
        );
        assert!(
            !format!("{:?}", classify.body).contains("Stmt::Match"),
            "guarded tuple match lowers to If/Clone/Destructure"
        );

        let later_reachable = "def f(p: (Int, Int)) -> Int:\n    match p:\n        case (x, y) if x > 0:\n            return x\n        case (x, y):\n            return y\n\ndef main():\n    print(f((1, 2)))\n";
        resolve_str(later_reachable).expect("guarded arm does not cover later arms");

        let cases: [(&str, Code, &str); 2] = [
            (
                "def f(p: (Int, Int)) -> Int:\n    match p:\n        case (x, y) if x:\n            return x\n        case (x, y):\n            return y\n\ndef main():\n    print(f((1, 2)))\n",
                Code::Type,
                "match guard requires Bool, found `Int`",
            ),
            (
                "def f(p: (Int, Int)):\n    match p:\n        case (x, y) if x > 0:\n            print(x)\n\ndef main():\n    f((1, 2))\n",
                Code::Match,
                "non-exhaustive match: missing pattern",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn guarded_tuple_arm_extracts_bindings_after_pattern_tests() {
        let source = r#"def pick(p: (Option[Str], Int)) -> Str:
    match p:
        case (Some(s), _) if s == "a":
            return s + "!"
        case (Some(s), _):
            return s + "?"
        case (None, _):
            return "none"

def main():
    print(pick((None, 1)))
"#;
        let hir = resolve_str(source).expect("guarded tuple match resolves");
        let pick = hir
            .functions
            .iter()
            .find(|function| function.name == "pick")
            .unwrap();
        fn has_clone(stmts: &[hir::Stmt]) -> bool {
            stmts.iter().any(|stmt| match stmt {
                hir::Stmt::Assign { expr, .. } => {
                    matches!(expr.kind, hir::ExprKind::Clone { .. })
                }
                hir::Stmt::Block { body, .. } => has_clone(body),
                hir::Stmt::If {
                    then_body,
                    else_body,
                    ..
                } => has_clone(then_body) || else_body.as_ref().is_some_and(|body| has_clone(body)),
                hir::Stmt::Match { arms, .. } => arms.iter().any(|arm| has_clone(&arm.body)),
                _ => false,
            })
        }
        fn unconditional_clone(stmts: &[hir::Stmt]) -> bool {
            stmts.iter().any(|stmt| match stmt {
                hir::Stmt::Assign { expr, .. } => {
                    matches!(expr.kind, hir::ExprKind::Clone { .. })
                }
                hir::Stmt::Block { body, .. } => unconditional_clone(body),
                _ => false,
            })
        }
        assert!(has_clone(&pick.body), "guard still clones the scrutinee");
        assert!(
            !unconditional_clone(&pick.body),
            "guarded arm must extract bindings only inside its pattern-test branch"
        );
    }

    #[test]
    fn resolves_enum_match_guards_and_tuple_parameter_patterns() {
        let guarded = r#"enum Shape:
    Circle((Int, Int))
    Empty

def score(e: Option[Int]) -> Int:
    match e:
        case Some(v) if v > 10:
            return 100 + v
        case Some(v):
            return v
        case None:
            return 0

def shape(s: Shape) -> Int:
    match s:
        case Shape.Circle((a, b)) if a == b:
            return a * b
        case Shape.Circle((a, b)):
            return a + b
        case Shape.Empty:
            return -1

def main():
    print(score(Some(12)))
    print(shape(Shape.Circle((3, 3))))
"#;
        let hir = resolve_str(guarded).expect("enum guards resolve");
        let score = hir
            .functions
            .iter()
            .find(|function| function.name == "score")
            .unwrap();
        assert!(
            score
                .locals
                .iter()
                .any(|local| local.hidden && local.name == "__match_field")
        );
        assert!(
            score
                .locals
                .iter()
                .any(|local| local.hidden && local.name == "__guard_src")
        );
        assert!(
            format!("{:?}", score.body).contains("Match {"),
            "enum guards stay inside Match lowering"
        );
        assert!(
            format!("{:?}", score.body).contains("Clone {"),
            "enum guards clone field locals before testing guards"
        );

        let tuple_params = r#"def sum_pair((a, b): (Int, Int)) -> Int:
    return a + b

def nested(((x, y), z): ((Int, Int), Int)) -> Int:
    return x * 100 + y * 10 + z

def affine((s, n): (Str, Int)) -> Int:
    print(s)
    return n

def main():
    print(sum_pair((2, 3)))
    print(nested(((4, 5), 6)))
    print(affine(("hi" + "", 7)))
"#;
        let hir = resolve_str(tuple_params).expect("tuple parameter patterns resolve");
        let sum_pair = hir
            .functions
            .iter()
            .find(|function| function.name == "sum_pair")
            .unwrap();
        assert_eq!(sum_pair.params.len(), 1);
        let param = &sum_pair.locals[sum_pair.params[0] as usize];
        assert!(param.hidden);
        assert_eq!(param.ty, Ty::Tuple(vec![Ty::Int, Ty::Int]));
        assert!(
            sum_pair
                .locals
                .iter()
                .any(|local| local.name == "a" && local.ty == Ty::Int)
        );
        assert!(
            sum_pair
                .locals
                .iter()
                .any(|local| local.name == "b" && local.ty == Ty::Int)
        );
        assert!(
            format!("{:?}", sum_pair.body).contains("Destructure {"),
            "tuple parameter patterns lower through a body-prologue Destructure"
        );

        let cases: [(&str, Code, &str); 6] = [
            (
                "def f(e: Option[Int]) -> Int:\n    match e:\n        case Some(v) if v:\n            return v\n        case Some(v):\n            return 0\n        case None:\n            return 0\n\ndef main():\n    print(f(Some(1)))\n",
                Code::Type,
                "match guard requires Bool, found `Int`",
            ),
            (
                "def f(e: Option[Int]) -> Int:\n    match e:\n        case Some(v) if v > 0:\n            return v\n        case None:\n            return 0\n\ndef main():\n    print(f(Some(1)))\n",
                Code::Match,
                "non-exhaustive match: missing variant `Some`",
            ),
            (
                "def f(e: Option[Int]) -> Int:\n    match e:\n        case Some(v):\n            return v\n        case Some(v):\n            return 0\n        case None:\n            return 0\n\ndef main():\n    print(f(Some(1)))\n",
                Code::Match,
                "duplicate match arm for variant `Some`",
            ),
            (
                "def f((a, b): (Int, Int)) -> Int:\n    requires a >= 0\n    return a + b\n\ndef main():\n    print(f((1, 2)))\n",
                Code::Type,
                "tuple parameter patterns are not supported on functions with requires/ensures clauses",
            ),
            (
                "export \"C\" def f((a, b): (Int, Int)) -> Int:\n    return a + b\n\ndef main():\n    print(f((1, 2)))\n",
                Code::Extern,
                "exported parameter patterns are not supported",
            ),
            (
                "def f((a, b): (Int, Int, Int)) -> Int:\n    return a + b\n\ndef main():\n    print(f((1, 2, 3)))\n",
                Code::Type,
                "tuple pattern expects 3 element(s), found 2",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_tuple_equality_and_rejects_unsupported_elements() {
        let hir = resolve_str(
            "def same(a: (Int, Str), b: (Int, Str)) -> Bool:\n    return a == b\n\ndef diff(a: ((Int, Bool), Str)) -> Bool:\n    return a != ((1, True), \"x\" + \"\")\n\ndef main():\n    print(same((1, \"a\" + \"\"), (1, \"a\" + \"\")))\n",
        )
        .unwrap();
        for name in ["same", "diff"] {
            let function = hir.functions.iter().find(|f| f.name == name).unwrap();
            assert_eq!(function.ret_ty, Ty::Bool);
        }
        let same = hir.functions.iter().find(|f| f.name == "same").unwrap();
        assert!(
            format!("{:?}", same.body).contains("op: Eq"),
            "tuple equality should stay a Binary Eq in HIR"
        );

        let cases: [(&str, Code, &str); 3] = [
            (
                "def main():\n    print((1, [1]) == (1, [1]))\n",
                Code::Type,
                "operator `==` is not supported for type `(Int, List[Int])`",
            ),
            (
                "def main():\n    a: (Int, Str) = (1, \"x\" + \"\")\n    b: (Bool, Str) = (True, \"x\" + \"\")\n    print(a == b)\n",
                Code::Type,
                "operator `==` requires operands of the same type",
            ),
            (
                "def main():\n    print((1, True) < (2, False))\n",
                Code::Type,
                "operator `<` is not supported for type `(Int, Bool)`",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_tuple_ordering_and_rejects_unsupported_elements() {
        let hir = resolve_str(
            "def before(a: (Int, (Int, Int)), b: (Int, (Int, Int))) -> Bool:\n    return a < b or a <= b or a > b or a >= b\n\ndef main():\n    print(before((1, (2, 3)), (1, (2, 4))))\n",
        )
        .unwrap();
        let before = hir.functions.iter().find(|f| f.name == "before").unwrap();
        assert_eq!(before.ret_ty, Ty::Bool);
        assert!(
            format!("{:?}", before.body).contains("op: Lt"),
            "tuple ordering should stay Binary in HIR"
        );

        let cases: [(&str, Code, &str); 2] = [
            (
                "def main():\n    print((1, \"x\" + \"\") < (1, \"y\" + \"\"))\n",
                Code::Type,
                "operator `<` is not supported for type `(Int, Str)`",
            ),
            (
                "def main():\n    print((1, [1]) <= (1, [1]))\n",
                Code::Type,
                "operator `<=` is not supported for type `(Int, List[Int])`",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_tuple_patterns_in_enum_variant_fields() {
        let hir = resolve_str(
            "enum Pair:\n    Two((Int, Str))\n    Empty\n\ndef f(p: Pair) -> Int:\n    match p:\n        case Pair.Two((a, s)):\n            print(s)\n            return a\n        case Pair.Empty:\n            return 0\n\ndef g(o: Option[(Int, Int)]) -> Int:\n    match o:\n        case Some((a, _)):\n            return a\n        case None:\n            return 0\n\ndef main():\n    return\n",
        )
        .unwrap();
        let f = hir.functions.iter().find(|f| f.name == "f").unwrap();
        let hir::Stmt::Block { body, .. } = &f.body[0] else {
            panic!("expected root block");
        };
        let hir::Stmt::Match { arms, .. } = &body[0] else {
            panic!("expected HIR match");
        };
        assert_eq!(arms[0].bindings.len(), 1);
        let field_local = arms[0].bindings[0];
        assert!(f.locals[field_local as usize].hidden);
        assert!(matches!(
            arms[0].body.as_slice(),
            [hir::Stmt::Block { body, .. }] if matches!(body[0], hir::Stmt::Destructure { .. })
        ));

        let cases: [(&str, Code, &str); 3] = [
            (
                "enum E:\n    P((Int, Int))\n\ndef main():\n    match E.P((1, 2)):\n        case E.P((a, b, c)):\n            print(a)\n",
                Code::Type,
                "tuple pattern expects 2 element(s), found 3",
            ),
            (
                "enum E:\n    A(Int)\n\ndef main():\n    match E.A(1):\n        case E.A((a, b)):\n            print(a)\n",
                Code::Type,
                "tuple pattern expects a tuple value, found `Int`",
            ),
            (
                "enum E:\n    P((Int, Int))\n\ndef main():\n    match E.P((1, 2)):\n        case E.P((a, a)):\n            print(a)\n",
                Code::Name,
                "duplicate pattern binding `a`",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_enum_patterns_nested_in_tuple_matches() {
        let hir = resolve_str(
            "enum Shape:\n    Circle((Int, Int))\n    Empty\n\ndef f(p: (Option[Int], Int)) -> Int:\n    match p:\n        case (Some(v), n) if v > 0:\n            return v + n\n        case (Some(v), n):\n            return v\n        case (None, n):\n            return n\n\ndef g(p: (Shape, Bool)) -> Int:\n    match p:\n        case (Shape.Circle((a, b)), True):\n            return a + b\n        case (Shape.Circle((a, b)), False):\n            return a * b\n        case (Shape.Empty, _):\n            return 0\n\ndef h(p: (Option[Int], Result[Int, Str])) -> Int:\n    match p:\n        case (Some(a), Ok(b)):\n            return a + b\n        case (Some(a), Err(_)):\n            return a\n        case (None, Ok(b)):\n            return b\n        case (None, Err(_)):\n            return -1\n\ndef main():\n    return\n",
        )
        .expect("enum patterns nested in tuple patterns resolve");
        let f = hir.functions.iter().find(|f| f.name == "f").unwrap();
        let f_debug = format!("{:?}", f.body);
        assert!(f_debug.contains("IsVariant"));
        assert!(f_debug.contains("Match {"), "payload extraction match");
        let g = hir.functions.iter().find(|f| f.name == "g").unwrap();
        let g_debug = format!("{:?}", g.body);
        assert!(g_debug.contains("IsVariant"));
        assert!(g_debug.contains("Match {"));
        let h = hir.functions.iter().find(|f| f.name == "h").unwrap();
        let h_debug = format!("{:?}", h.body);
        assert!(h_debug.contains("IsVariant"));
        assert!(h_debug.contains("Match {"));

        let cases: [(&str, Code, &str); 9] = [
            (
                "def f(p: (Option[Int], Int)) -> Int:\n    match p:\n        case (Some(x), _):\n            return x\n",
                Code::Match,
                "missing pattern `(None, _)`",
            ),
            (
                "def f(p: (Option[Int], Int)) -> Int:\n    match p:\n        case (None, _):\n            return 0\n",
                Code::Match,
                "missing pattern `(Some(_), _)`",
            ),
            (
                "def f(p: (Option[Int], Int)) -> Int:\n    match p:\n        case (Some(x), _):\n            return x\n        case (None, _):\n            return 0\n        case (Some(y), _):\n            return y\n",
                Code::Match,
                "unreachable match arm",
            ),
            (
                "def f(p: (Option[Int], Int)) -> Int:\n    match p:\n        case (Some(x), x):\n            return x\n        case (None, _):\n            return 0\n",
                Code::Name,
                "duplicate pattern binding `x`",
            ),
            (
                "def f(p: (Option[Int], Int)) -> Int:\n    match p:\n        case (Some(x, y), _):\n            return x\n        case _:\n            return 0\n",
                Code::Type,
                "variant `Some` has 1 fields, pattern binds 2",
            ),
            (
                "enum Shape:\n    Circle(Int)\n\ndef f(p: (Shape, Bool)) -> Int:\n    match p:\n        case (Circle(_), _):\n            return 0\n",
                Code::Type,
                "qualify pattern variant `Circle` as `Shape.Circle`",
            ),
            (
                "def f(p: (Option[Int], Int)) -> Int:\n    match p:\n        case (Some(x) | None, _):\n            return x\n",
                Code::Type,
                "or-pattern alternatives must bind the same names at the same positions",
            ),
            (
                "def f(p: (Int, Int)) -> Int:\n    match p:\n        case (Some(x), _):\n            return x\n        case _:\n            return 0\n",
                Code::Type,
                "variant pattern `Some` requires an enum, Option, or Result value, found `Int`",
            ),
            (
                "enum Shape:\n    Circle(Int)\n    Empty\n\ndef f(p: (Shape, Bool)) -> Int:\n    match p:\n        case (Shape.Circle(_), _):\n            return 0\n",
                Code::Match,
                "missing pattern `(Shape.Empty, True)`",
            ),
        ];
        for (source, code, message) in cases {
            let source = format!("{source}\ndef main():\n    return\n");
            let diags = resolve_str(&source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_let_bindings_with_fresh_names_and_annotations() {
        resolve_str(
            "def main():\n    let x = 1\n    let y: Int = x + 1\n    let (a, b) = (x, y)\n    print(a + b)\n",
        )
        .expect("let bindings resolve");
        let cases = [
            (
                "def main():\n    let x = 1\n    let x = 2\n",
                Code::Name,
                "variable `x` is already declared",
            ),
            (
                "def main():\n    x = 1\n    let x = 2\n",
                Code::Name,
                "variable `x` is already declared",
            ),
            (
                "def main():\n    let x: Str = 3\n",
                Code::Type,
                "cannot bind `Int` to variable `x` of type `Str`",
            ),
            (
                "def main():\n    let (a, b) = (1, 2)\n    let (a, c) = (3, 4)\n",
                Code::Type,
                "variable `a` is already declared",
            ),
        ];
        for (source, code, message) in cases {
            let diags = resolve_str(source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }

    #[test]
    fn resolves_traits_bounds_and_static_dispatch() {
        let hir = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct Point:\n    x: Int\n\nimpl Show for Point:\n    def show(self: ref Point) -> Int:\n        return self.x\n\nstruct Label:\n    text: Str\n\nimpl Show for Label:\n    def Label.show(self: ref Label) -> Int:\n        return len(self.text)\n\ndef describe[T: Show](v: ref T) -> Int:\n    return v.show() + 1\n\ndef main():\n    p = Point(4)\n    l = Label(\"hi\" + \"\")\n    print(describe(p))\n    print(describe(l))\n",
        )
        .expect("trait program resolves");
        assert_eq!(hir.traits.len(), 1);
        assert_eq!(hir.traits[0].name, "Show");
        assert_eq!(hir.impls.len(), 2);
        let display_names: Vec<&str> = hir.functions.iter().map(|f| f.name.as_str()).collect();
        assert!(display_names.iter().any(|n| n.starts_with("describe[")));
        assert!(
            display_names
                .iter()
                .filter(|n| n.starts_with("describe["))
                .count()
                == 2
        );

        let cases = [
            (
                "trait Show:\n    def show(self: ref Self) -> Int:\n\ndef f[T: Nope](x: ref T) -> Int:\n    return 0\n\ndef main():\n    return\n",
                Code::Name,
                "unknown trait `Nope` in bound for type parameter `T`",
            ),
            (
                "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct P:\n    x: Int\n\ndef f[T: Show](x: ref T) -> Int:\n    return x.show()\n\ndef main():\n    p = P(1)\n    print(f(p))\n",
                Code::Type,
                "cannot instantiate `f`: type `P` does not implement trait `Show`",
            ),
            (
                "trait Show:\n    def show(self: ref Self, n: Int) -> Int:\n\nstruct P:\n    x: Int\n\nimpl Show for P:\n    def P.show(self: ref P) -> Int:\n        return self.x\n\ndef main():\n    return\n",
                Code::Type,
                "method `P.show` has 1 parameters, but trait `Show` signature `show` expects 2",
            ),
            (
                "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct P:\n    x: Int\n\nimpl Show for P:\n    def P.show(self: ref P) -> Int:\n        return self.x\n    def P.extra(self: ref P) -> Int:\n        return 1\n\ndef main():\n    return\n",
                Code::Name,
                "method `P.extra` is not declared by trait `Show`",
            ),
            (
                "trait A:\n    def go(self: ref Self) -> Int:\ntrait B:\n    def go(self: ref Self) -> Int:\ndef f[T: A + B](x: ref T) -> Int:\n    return x.go()\n\ndef main():\n    return\n",
                Code::Type,
                "ambiguous method `go` for type parameter `T`: provided by traits `A` and `B`",
            ),
        ];
        for (source, code, message) in cases {
            let source = source.to_string();
            let diags = resolve_str(&source).unwrap_err();
            assert!(
                diags
                    .iter()
                    .any(|diag| diag.code == code && diag.message.contains(message)),
                "missing {code:?} containing `{message}` in {diags:?}"
            );
        }
    }
    #[test]
    fn resolves_generic_trait_methods_qualified_calls_and_generic_impls() {
        let hir = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\ntrait Pick:\n    def pick[U: Show](self: ref Self, fallback: U) -> U:\n\nstruct Point:\n    x: Int\n\nstruct Label:\n    n: Int\n\nimpl Show for Point:\n    def Point.show(self: ref Point) -> Int:\n        return self.x\n\nimpl Show for Label:\n    def Label.show(self: ref Label) -> Int:\n        return self.n\n\nimpl Pick for Point:\n    def Point.pick[U: Show](self: ref Point, fallback: U) -> U:\n        return fallback\n\nstruct Box[T: Show]:\n    value: T\n\nimpl[T: Show] Show for Box[T]:\n    def Box.show(self: ref Box[T]) -> Int:\n        inner = self.value.clone()\n        return Show.show(inner) + 10\n\ndef use_pick[T: Pick](v: ref T, fallback: Label) -> Label:\n    return v.pick(fallback)\n\ndef use_show[T: Show](v: ref T) -> Int:\n    return Show.show(v)\n\ndef main():\n    p = Point(7)\n    l = Label(4)\n    print(p.show())\n    q = Pick.pick[Label](p, l)\n    print(q.show())\n    q2 = use_pick(p, l)\n    print(q2.show())\n    print(Show.show(p))\n    print(use_show(p))\n    bp = Box(p)\n    print(bp.show())\n    print(Show.show(bp))\n    print(use_show(bp))\n",
        )
        .expect("generic trait program resolves and monomorphizes");
        assert_eq!(hir.traits.len(), 2);
        assert_eq!(hir.impls.len(), 4);
        assert_eq!(hir.traits[1].methods[0].type_params, vec!["U".to_string()]);
        assert_eq!(
            hir.traits[1].methods[0].type_param_bounds,
            vec![vec!["Show".to_string()]]
        );
        let impl_def = hir
            .impls
            .iter()
            .find(|imp| imp.type_name == "Box")
            .expect("generic impl recorded");
        assert_eq!(impl_def.type_params, vec!["T".to_string()]);
        assert_eq!(impl_def.type_param_bounds, vec![vec!["Show".to_string()]]);
        let display_names: Vec<&str> = hir.functions.iter().map(|f| f.name.as_str()).collect();
        assert!(display_names.iter().any(|n| n.starts_with("Box.show[")));
        assert!(display_names.iter().any(|n| n.starts_with("Point.pick[")));
        assert!(display_names.iter().any(|n| n.starts_with("use_show[")));

        let ok = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct Box[T]:\n    value: T\n\nimpl[T] Show for Box[T]:\n    def Box.show(self: ref Box[T]) -> Int:\n        return 1\n\ndef main():\n    return\n",
        );
        assert!(ok.is_ok());

        let diags = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct Box[T]:\n    value: T\n\nimpl[T: Show] Show for Box[T]:\n    def Box.show(self: ref Box[T]) -> Int:\n        return 1\n\ndef f[T: Show](b: ref Box[T]) -> Int:\n    return b.show()\n\ndef main():\n    b = Box(1)\n    print(f(b))\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type
                    && d.message.contains("does not implement trait `Show`")),
            "{diags:?}"
        );

        let diags = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct Box[T]:\n    value: T\n\nimpl[T] Show for Box[T]:\n    def Box.show(self: ref Box[T], extra: Int) -> Int:\n        return 1\n\ndef main():\n    return\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("expects 1")),
            "{diags:?}"
        );

        let diags = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct P:\n    x: Int\n\nimpl Show for P:\n    def P.show(self: ref P) -> Int:\n        return self.x\n\ndef main():\n    p = P(1)\n    print(Show.missing(p))\n",
        )
        .unwrap_err();
        assert!(
            diags.iter().any(|d| d.code == Code::Name
                && d.message.contains("trait `Show` has no method `missing`")),
            "{diags:?}"
        );

        let diags = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct P:\n    x: Int\n\ndef main():\n    p = P(1)\n    print(Show.show())\n",
        )
        .unwrap_err();
        assert!(
            diags.iter().any(|d| d.code == Code::Type
                && d.message.contains("expects an explicit receiver argument")),
            "{diags:?}"
        );

        let diags = resolve_str(
            "trait Show:\n    def show(self: ref Self) -> Int:\n\nstruct P:\n    x: Int\n\nimpl Show for P:\n    def P.show(self: ref P) -> Int:\n        return self.x\n\nimpl Show for P:\n    def P.show(self: ref P) -> Int:\n        return self.x\n\ndef main():\n    return\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name
                    && d.message.contains("duplicate impl of trait `Show`")),
            "{diags:?}"
        );
    }

    #[test]
    fn resolves_c_abi_nested_scalar_affine_tuple_fields() {
        let hir = resolve_str(
            r#"struct Inner:
    a: Int
    b: Bool

extern "C":
    def take(x: (Inner, Str)) -> (Inner, Str)
    def take_stup(x: ((Int, Bool), Str)) -> ((Int, Bool), Str)
    def take_vec(x: (Vector[Bool, 2], Str)) -> (Vector[Bool, 2], Str)
    def take_big(x: (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)) -> (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)
    def take_nested(x: (Int, (Inner, Str))) -> (Int, (Inner, Str))
    def take_list(xs: List[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]) -> List[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]
    def take_opt(x: Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]) -> Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]
    def take_res(x: Result[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool), (Inner, Str)]) -> Result[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool), (Inner, Str)]

export "C" def give(x: (Inner, Str)) -> (Inner, Str):
    return x

export "C" def give_opt(x: Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]) -> Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]:
    return x
"#,
        )
        .unwrap();
        let inner = Ty::Struct("Inner".to_string());
        let nest = Ty::Tuple(vec![inner.clone(), Ty::Str]);
        let stup = Ty::Tuple(vec![Ty::Tuple(vec![Ty::Int, Ty::Bool]), Ty::Str]);
        let vec_t = Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Bool), 2), Ty::Str]);
        let big = Ty::Tuple(vec![
            Ty::Int,
            inner.clone(),
            Ty::Tuple(vec![Ty::Int, Ty::Bool]),
            Ty::Vector(Box::new(Ty::Bool), 2),
            Ty::Str,
            Ty::Bool,
        ]);
        let nested = Ty::Tuple(vec![Ty::Int, Ty::Tuple(vec![inner.clone(), Ty::Str])]);
        assert_eq!(hir.externs[0].params, vec![nest.clone()]);
        assert_eq!(hir.externs[0].ret_ty, nest.clone());
        assert_eq!(hir.externs[1].params, vec![stup.clone()]);
        assert_eq!(hir.externs[1].ret_ty, stup.clone());
        assert_eq!(hir.externs[2].params, vec![vec_t.clone()]);
        assert_eq!(hir.externs[2].ret_ty, vec_t.clone());
        assert_eq!(hir.externs[3].params, vec![big.clone()]);
        assert_eq!(hir.externs[3].ret_ty, big.clone());
        assert_eq!(hir.externs[4].params, vec![nested.clone()]);
        assert_eq!(hir.externs[4].ret_ty, nested.clone());
        assert_eq!(hir.externs[5].params, vec![Ty::List(Box::new(big.clone()))]);
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::Option(Box::new(big.clone()))]
        );
        assert_eq!(
            hir.externs[7].params,
            vec![Ty::Result(Box::new(big.clone()), Box::new(nest.clone()))]
        );
        assert_eq!(hir.functions[0].ret_ty, nest);
        assert_eq!(hir.functions[1].ret_ty, Ty::Option(Box::new(big)));
        let scalar_hir = resolve_str(
            "enum Aff:\n    T(Int)\n\nenum E:\n    A\n\nextern \"C\":\n    def take_aff(x: (Aff, Int)) -> (Aff, Int)\n    def take_e(x: (E, Int)) -> (E, Int)\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        assert_eq!(scalar_hir.externs.len(), 2);
        assert_eq!(
            scalar_hir.externs[0].params,
            vec![Ty::Tuple(vec![Ty::Enum("Aff".to_string()), Ty::Int])]
        );
        assert_eq!(
            scalar_hir.externs[1].params,
            vec![Ty::Tuple(vec![Ty::Enum("E".to_string()), Ty::Int])]
        );
        for bad in [
            "struct Label:\n    text: Str\n    items: List[Int]\n\nextern \"C\":\n    def bad(x: (Label, Str)) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: (List[Int], Str)) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: (Option[Int], Str)) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: (Result[Int, Bool], Str)) -> Int\n\ndef main():\n    print(0)\n",
            "struct Label:\n    text: Str\n    items: List[Int]\n\nextern \"C\":\n    def bad(x: (Int, (Label, Str))) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
        // Invalid vector shapes are rejected earlier by the resolver's vector
        // rules, before the C ABI tuple profile check runs.
        let diags = resolve_str(
            "extern \"C\":\n    def bad(x: (Vector[Str, 2], Str)) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("vector element type")),
            "{diags:?}"
        );
        let diags = resolve_str(
            "extern \"C\":\n    def bad(x: (Vector[Int, 17], Str)) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("vector lane count")),
            "{diags:?}"
        );
    }

    #[test]
    fn resolves_c_abi_nested_affine_tuple_struct_fields() {
        let hir = resolve_str(
            r#"struct Inner:
    a: Int
    b: Bool

struct Rec:
    x: Int
    t: (Inner, Str)
    s: Str

struct Deep:
    y: Bool
    p: (Int, (Inner, Str))
    q: Str

struct Mix:
    n: Int
    t: ((Int, Bool), (Vector[Bool, 2], Str))
    s: Str

extern "C":
    def take_rec(x: Rec) -> Rec
    def take_deep(x: Deep) -> Deep
    def take_mix(x: Mix) -> Mix
    def take_opt(x: Option[Rec]) -> Option[Rec]
    def take_res(x: Result[Deep, Rec]) -> Result[Deep, Rec]
    def take_rows(xs: List[Rec]) -> List[Rec]
    def take_opt_rows(xs: List[Option[Rec]]) -> List[Option[Rec]]

export "C" def give(x: Rec) -> Rec:
    return x

export "C" def give_opt(x: Option[Rec]) -> Option[Rec]:
    return x

export "C" def give_mix(x: Mix) -> Mix:
    return x
"#,
        )
        .unwrap();
        let inner = Ty::Struct("Inner".to_string());
        let rec = Ty::Struct("Rec".to_string());
        let deep = Ty::Struct("Deep".to_string());
        let mix = Ty::Struct("Mix".to_string());
        assert_eq!(hir.externs[0].params, vec![rec.clone()]);
        assert_eq!(hir.externs[0].ret_ty, rec.clone());
        assert_eq!(hir.externs[1].params, vec![deep.clone()]);
        assert_eq!(hir.externs[1].ret_ty, deep.clone());
        assert_eq!(hir.externs[2].params, vec![mix.clone()]);
        assert_eq!(hir.externs[2].ret_ty, mix.clone());
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(rec.clone()))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Result(Box::new(deep.clone()), Box::new(rec.clone()))]
        );
        assert_eq!(hir.externs[5].params, vec![Ty::List(Box::new(rec.clone()))]);
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(rec.clone()))))]
        );
        assert_eq!(hir.functions[0].ret_ty, rec);
        assert_eq!(
            hir.functions[1].ret_ty,
            Ty::Option(Box::new(Ty::Struct("Rec".to_string())))
        );
        assert_eq!(hir.functions[2].ret_ty, Ty::Struct("Mix".to_string()));
        assert_eq!(hir.externs.len(), 7);
        let _ = inner;
        for bad in [
            "struct Label:\n    text: Str\n    items: List[Int]\n\nstruct Bad:\n    x: Int\n    t: (Label, Str)\n    s: Str\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            "struct Bad:\n    x: Int\n    t: (List[Int], Str)\n    s: Str\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            "struct Label:\n    text: Str\n    items: List[Int]\n\nstruct Bad:\n    x: Int\n    t: ((Label, Str), Int)\n    s: Str\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_nested_affine_struct_enum_fields() {
        let hir = resolve_str(
            "struct Small:\n    a: Int\n    b: Bool\n\nstruct Leaf:\n    tag: Int\n    name: Str\n    small: Small\n\nenum Tone:\n    Silent\n    Sound(Str)\n    Duo(Int, Str)\n\nstruct Box:\n    tone: Tone\n    leaf: Leaf\n    flag: Bool\n    label: Str\n    pair: (Int, Str)\n\nenum Tree:\n    Nil\n    One(Box)\n    Two(Tone, Leaf)\n    Three(Str, (Bool, Str))\n\nextern \"C\":\n    def take_leaf(x: Leaf) -> Leaf\n    def take_tone(x: Tone) -> Tone\n    def take_box(x: Box) -> Box\n    def take_tree(x: Tree) -> Tree\n    def take_opt_box(x: Option[Box]) -> Option[Box]\n    def take_opt_tree(x: Option[Tree]) -> Option[Tree]\n    def take_res_tree(x: Result[Tree, Tree]) -> Result[Tree, Tree]\n    def take_rows(xs: List[Box]) -> List[Box]\n    def take_opt_rows(xs: List[Option[Tree]]) -> List[Option[Tree]]\n\nexport \"C\" def give_box(x: Box) -> Box:\n    return x\n\nexport \"C\" def give_tree(x: Tree) -> Tree:\n    return x\n\nexport \"C\" def give_rows(xs: List[Box]) -> List[Box]:\n    return xs\n",
        )
        .unwrap();
        let leaf = Ty::Struct("Leaf".to_string());
        let tone = Ty::Enum("Tone".to_string());
        let box_ty = Ty::Struct("Box".to_string());
        let tree = Ty::Enum("Tree".to_string());
        assert_eq!(hir.externs[0].params, vec![leaf.clone()]);
        assert_eq!(hir.externs[1].params, vec![tone.clone()]);
        assert_eq!(hir.externs[2].params, vec![box_ty.clone()]);
        assert_eq!(hir.externs[3].params, vec![tree.clone()]);
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Option(Box::new(box_ty.clone()))]
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::Option(Box::new(tree.clone()))]
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::Result(Box::new(tree.clone()), Box::new(tree.clone()))]
        );
        assert_eq!(
            hir.externs[7].params,
            vec![Ty::List(Box::new(box_ty.clone()))]
        );
        assert_eq!(
            hir.externs[8].params,
            vec![Ty::List(Box::new(Ty::Option(Box::new(tree.clone()))))]
        );
        assert_eq!(hir.functions[0].ret_ty, box_ty);
        assert_eq!(hir.functions[1].ret_ty, tree);
        for bad in [
            // Option field on affine struct rejected.
            "enum SE:\n    A\n\nstruct Bad:\n    s: Str\n    o: Option[Str]\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // List field on affine struct rejected.
            "struct Bad:\n    s: Str\n    items: List[Str]\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Option field on affine enum rejected.
            "enum Bad:\n    T(Str, Option[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Invalid affine struct inside an affine tuple field rejected.
            "struct Label:\n    text: Str\n    items: List[Int]\n\nstruct Bad:\n    tag: Str\n    pr: (Label, Str)\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            // Invalid user enum field on affine struct rejected.
            "enum SE:\n    A(Option[Int])\n\nstruct Bad:\n    tag: Str\n    e: SE\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
        // Recursive affine types in C-ABI signatures report the type-cycle
        // diagnostic without looping in the profile predicates.
        for recursive in [
            "struct Node:\n    text: Str\n    next: Node\n\nextern \"C\":\n    def bad(x: Node) -> Int\n\ndef main():\n    print(0)\n",
            "struct A:\n    text: Str\n    b: B\n\nstruct B:\n    a: A\n\nextern \"C\":\n    def bad(x: A) -> Int\n\ndef main():\n    print(0)\n",
            "struct A:\n    text: Str\n\nenum E:\n    Wrap(A, E)\n\nextern \"C\":\n    def bad(x: E) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(recursive).unwrap_err();
            assert!(
                diags.iter().any(|d| d.message.contains("recursive type")),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_affine_tuple_affine_struct_enum_elements() {
        let hir = resolve_str(
            "struct Small:\n    a: Int\n    b: Bool\n\nstruct Label:\n    text: Str\n\nenum Tone:\n    Silent\n    Sound(Str)\n    Duo(Int, Str)\n\nenum SE:\n    A\n\nextern \"C\":\n    def take_li(x: (Label, Int)) -> (Label, Int)\n    def take_lt(x: (Label, Tone)) -> (Label, Tone)\n    def take_ts(x: (Tone, Str)) -> (Tone, Str)\n    def take_opt(x: Option[(Label, Tone)]) -> Option[(Label, Tone)]\n    def take_res(x: Result[(Label, Tone), (Tone, Str)]) -> Result[(Label, Tone), (Tone, Str)]\n    def take_rows(xs: List[(Label, Tone)]) -> List[(Label, Tone)]\n\nexport \"C\" def give(x: (Label, Tone)) -> (Label, Tone):\n    return x\n",
        )
        .unwrap();
        let label = Ty::Struct("Label".to_string());
        let tone = Ty::Enum("Tone".to_string());
        let li = Ty::Tuple(vec![label.clone(), Ty::Int]);
        let lt = Ty::Tuple(vec![label, tone.clone()]);
        let ts = Ty::Tuple(vec![tone, Ty::Str]);
        assert_eq!(hir.externs[0].params, vec![li.clone()]);
        assert_eq!(hir.externs[0].ret_ty, li);
        assert_eq!(hir.externs[1].params, vec![lt.clone()]);
        assert_eq!(hir.externs[1].ret_ty, lt.clone());
        assert_eq!(hir.externs[2].params, vec![ts.clone()]);
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(lt.clone()))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Result(Box::new(lt.clone()), Box::new(ts))]
        );
        assert_eq!(hir.externs[5].params, vec![Ty::List(Box::new(lt.clone()))]);
        assert_eq!(hir.functions[0].ret_ty, lt);
        let scalar_hir = resolve_str(
            "enum SE:\n    A\n\nextern \"C\":\n    def take_se(x: (SE, Int)) -> (SE, Int)\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        assert_eq!(
            scalar_hir.externs[0].params,
            vec![Ty::Tuple(vec![Ty::Enum("SE".to_string()), Ty::Int])]
        );
        for bad in [
            // Invalid affine struct element rejected.
            "struct Bad:\n    text: Str\n    items: List[Int]\n\nextern \"C\":\n    def bad(x: (Bad, Str)) -> Int\n\ndef main():\n    print(0)\n",
            // List element rejected.
            "extern \"C\":\n    def bad(x: (List[Int], Str)) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
        // Recursive types through an affine tuple element report the type
        // cycle diagnostic without looping in the profile predicates.
        let diags = resolve_str(
            "struct Node:\n    text: Str\n    next: (Node, Str)\n\nextern \"C\":\n    def bad(x: Node) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags.iter().any(|d| d.message.contains("recursive type")),
            "{diags:?}"
        );
    }

    #[test]
    fn resolves_c_abi_affine_scalar_user_enum_fields_and_elements() {
        let hir = resolve_str(
            "enum SE:\n    A\n\nenum SE2:\n    Empty\n    Pair(Int, Bool)\n    Wide(Int, Int, Int)\n\nenum Tone:\n    Silent\n    Sound(Str)\n\nstruct Slot:\n    text: Str\n    e: SE2\n\nenum Choice:\n    A(Str)\n    B(SE2, Int)\n\nextern \"C\":\n    def take_slot(x: Slot) -> Slot\n    def take_choice(x: Choice) -> Choice\n    def take_sec(x: (SE2, Str)) -> (SE2, Str)\n    def take_mix(x: (SE, Int, Str)) -> (SE, Int, Str)\n    def take_te(x: (SE2, Tone)) -> (SE2, Tone)\n    def take_opt(x: Option[(SE2, Str)]) -> Option[(SE2, Str)]\n    def take_res(x: Result[(SE2, Str), (SE, Int, Str)]) -> Result[(SE2, Str), (SE, Int, Str)]\n    def take_rows(xs: List[(SE2, Str)]) -> List[(SE2, Str)]\n\nexport \"C\" def give(x: (SE2, Str)) -> (SE2, Str):\n    return x\n",
        )
        .unwrap();
        let se = Ty::Enum("SE".to_string());
        let se2 = Ty::Enum("SE2".to_string());
        let tone = Ty::Enum("Tone".to_string());
        let sec = Ty::Tuple(vec![se2.clone(), Ty::Str]);
        let mix = Ty::Tuple(vec![se.clone(), Ty::Int, Ty::Str]);
        let te = Ty::Tuple(vec![se2.clone(), tone]);
        assert_eq!(hir.externs[0].params, vec![Ty::Struct("Slot".to_string())]);
        assert_eq!(hir.externs[1].params, vec![Ty::Enum("Choice".to_string())]);
        assert_eq!(hir.externs[2].params, vec![sec.clone()]);
        assert_eq!(hir.externs[3].params, vec![mix.clone()]);
        assert_eq!(hir.externs[4].params, vec![te]);
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::Option(Box::new(sec.clone()))]
        );
        assert_eq!(
            hir.externs[6].params,
            vec![Ty::Result(Box::new(sec.clone()), Box::new(mix))]
        );
        assert_eq!(hir.externs[7].params, vec![Ty::List(Box::new(sec.clone()))]);
        assert_eq!(hir.functions[0].ret_ty, sec);
        // Scalar-only aggregates without a `Str` leaf are scalar structs,
        // scalar user enums, and scalar tuples (D447).
        let plain_hir = resolve_str(
            "enum SE2:\n    A(Int, Bool)\n\nstruct Plain:\n    e: SE2\n    n: Int\n\nenum PlainE:\n    A(SE2)\n\nextern \"C\":\n    def take_plain(x: Plain) -> Plain\n    def take_enum(x: PlainE) -> PlainE\n    def take_tuple(x: (SE2, Int)) -> (SE2, Int)\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        assert_eq!(
            plain_hir.externs[0].params,
            vec![Ty::Struct("Plain".to_string())]
        );
        assert_eq!(
            plain_hir.externs[1].params,
            vec![Ty::Enum("PlainE".to_string())]
        );
        assert_eq!(
            plain_hir.externs[2].params,
            vec![Ty::Tuple(vec![Ty::Enum("SE2".to_string()), Ty::Int])]
        );
    }

    #[test]
    fn resolves_c_abi_scalar_tuple_vectors() {
        let hir = resolve_str(
            "extern \"C\":\n    def host_tv(x: (Vector[Int, 2], Int)) -> (Vector[Int, 2], Int)\n    def host_tv_bool(x: (Bool, Vector[Bool, 3])) -> (Bool, Vector[Bool, 3])\n    def host_tv_nested(x: ((Vector[Int, 2], Bool), Vector[Bool, 2])) -> ((Vector[Int, 2], Bool), Vector[Bool, 2])\n    def host_tv_opt(x: Option[(Vector[Int, 2], Int)]) -> Option[(Vector[Int, 2], Int)]\n    def host_tv_res(x: Result[(Vector[Int, 2], Int), (Bool, Vector[Bool, 3])]) -> Result[(Vector[Int, 2], Int), (Bool, Vector[Bool, 3])]\n    def host_tv_rows(xs: List[(Vector[Bool, 2], Int)]) -> List[(Vector[Bool, 2], Int)]\n\nexport \"C\" def give_tv(x: (Vector[Int, 2], Int)) -> (Vector[Int, 2], Int):\n    return x\n\nexport \"C\" def make_tv() -> (Vector[Int, 2], Int):\n    return ([1, 2], 3)\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        let t3 = Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Int), 2), Ty::Int]);
        let t4 = Ty::Tuple(vec![Ty::Bool, Ty::Vector(Box::new(Ty::Bool), 3)]);
        let nested = Ty::Tuple(vec![
            Ty::Tuple(vec![Ty::Vector(Box::new(Ty::Int), 2), Ty::Bool]),
            Ty::Vector(Box::new(Ty::Bool), 2),
        ]);
        assert_eq!(hir.externs[0].params, vec![t3.clone()]);
        assert_eq!(hir.externs[1].params, vec![t4.clone()]);
        assert_eq!(hir.externs[2].params, vec![nested]);
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Option(Box::new(t3.clone()))]
        );
        assert_eq!(
            hir.externs[4].params,
            vec![Ty::Result(Box::new(t3.clone()), Box::new(t4.clone()))]
        );
        assert_eq!(
            hir.externs[5].params,
            vec![Ty::List(Box::new(Ty::Tuple(vec![
                Ty::Vector(Box::new(Ty::Bool), 2),
                Ty::Int
            ])))]
        );
        assert_eq!(hir.functions[0].ret_ty, t3.clone());
        assert_eq!(hir.functions[1].ret_ty, t3);
        for bad in [
            "extern \"C\":\n    def bad(x: (Vector[Int, 2], List[Int])) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: Option[(Vector[Int, 2], List[Int])]) -> Int\n\ndef main():\n    print(0)\n",
            "extern \"C\":\n    def bad(x: (Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Str]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]], Int)) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| {
                    (d.code == Code::Extern
                        && (d.message.contains("unsupported C ABI type")
                            || d.message.contains("not supported by the C ABI")))
                        || (d.code == Code::Type && d.message.contains("vector lane count"))
                }),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_tuple_structs() {
        let hir = resolve_str(
            "struct Leaf:\n    a: Int\n    b: Bool\n\nstruct Wrap:\n    p: Leaf\n    v: Vector[Bool, 2]\n\nextern \"C\":\n    def host_ts(x: (Leaf, Int)) -> (Leaf, Int)\n    def host_ts_nested(x: (Wrap, Bool)) -> (Wrap, Bool)\n    def host_ts_opt(x: Option[(Leaf, Int)]) -> Option[(Leaf, Int)]\n    def host_ts_res(x: Result[(Leaf, Int), (Wrap, Bool)]) -> Result[(Leaf, Int), (Wrap, Bool)]\n    def host_ts_rows(xs: List[(Leaf, Int)]) -> List[(Leaf, Int)]\n\nexport \"C\" def give_ts(x: (Leaf, Int)) -> (Leaf, Int):\n    return x\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        let leaf = Ty::Struct("Leaf".to_string());
        let wrap = Ty::Struct("Wrap".to_string());
        let t3 = Ty::Tuple(vec![leaf.clone(), Ty::Int]);
        let nested = Ty::Tuple(vec![wrap.clone(), Ty::Bool]);
        assert_eq!(hir.externs[0].params, vec![t3.clone()]);
        assert_eq!(hir.externs[1].params, vec![nested.clone()]);
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Option(Box::new(t3.clone()))]
        );
        assert_eq!(
            hir.externs[3].params,
            vec![Ty::Result(Box::new(t3.clone()), Box::new(nested))]
        );
        assert_eq!(hir.externs[4].params, vec![Ty::List(Box::new(t3.clone()))]);
        assert_eq!(hir.functions[0].ret_ty, t3);
        // An affine user struct in a tuple remains an affine tuple (D443,
        // D444); only the scalar-tuple profile rejects it.
        let affine_hir = resolve_str(
            "struct Aff:\n    t: Str\n\nextern \"C\":\n    def take_aff(x: (Aff, Int)) -> (Aff, Int)\n    def take_aff_opt(x: Option[(Aff, Int)]) -> Option[(Aff, Int)]\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        assert_eq!(
            affine_hir.externs[0].params,
            vec![Ty::Tuple(vec![Ty::Struct("Aff".to_string()), Ty::Int])]
        );
        let scalar_enum_hir = resolve_str(
            "enum E:\n    A\n\nextern \"C\":\n    def take_e(x: (E, Int)) -> (E, Int)\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        assert_eq!(
            scalar_enum_hir.externs[0].params,
            vec![Ty::Tuple(vec![Ty::Enum("E".to_string()), Ty::Int])]
        );
        for bad in [
            "extern \"C\":\n    def bad(x: (List[Int], Int)) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| {
                    (d.code == Code::Extern
                        && (d.message.contains("unsupported C ABI type")
                            || d.message.contains("not supported by the C ABI")))
                        || (d.code == Code::Type
                            && (d.message.contains("unknown type") || d.message.contains("scalar")))
                }),
                "{diags:?}"
            );
        }
    }

    #[test]
    fn resolves_c_abi_scalar_enum_embeddings() {
        let hir = resolve_str(
            "enum Tiny:\n    A\n\nenum Small:\n    None\n    One(Int)\n    Two(Bool, Int)\n\nenum WrapTiny:\n    Empty\n    One(Tiny)\n\nenum Rune:\n    A(Small)\n\nstruct Pair:\n    e: Tiny\n    x: Int\n\nstruct Holder:\n    s: Small\n    n: Int\n\nextern \"C\":\n    def take_pair(x: Pair) -> Pair\n    def take_holder(x: Holder) -> Holder\n    def take_wrap(x: WrapTiny) -> WrapTiny\n    def take_rune(x: Rune) -> Rune\n    def take_tiny(x: (Tiny, Int)) -> (Tiny, Int)\n    def take_small(x: (Small, Bool)) -> (Small, Bool)\n    def take_mix(x: (WrapTiny, Tiny)) -> (WrapTiny, Tiny)\n    def take_opt(x: Option[(Small, Int)]) -> Option[(Small, Int)]\n    def take_res(x: Result[(Small, Int), (Tiny, Int)]) -> Result[(Small, Int), (Tiny, Int)]\n    def take_rows(xs: List[(Small, Int)]) -> List[(Small, Int)]\n    def take_struct_opt(x: Option[Pair]) -> Option[Pair]\n    def take_struct_res(x: Result[Pair, Holder]) -> Result[Pair, Holder]\n\nexport \"C\" def give_pair(x: Pair) -> Pair:\n    return x\n\nexport \"C\" def give_rows(xs: List[(Small, Int)]) -> List[(Small, Int)]:\n    return xs\n\ndef main():\n    print(0)\n",
        )
        .unwrap();
        let tiny = Ty::Enum("Tiny".to_string());
        let small = Ty::Enum("Small".to_string());
        let wrap_tiny = Ty::Enum("WrapTiny".to_string());
        let rune = Ty::Enum("Rune".to_string());
        let pair = Ty::Struct("Pair".to_string());
        let holder = Ty::Struct("Holder".to_string());
        let tiny_tuple = Ty::Tuple(vec![tiny.clone(), Ty::Int]);
        let small_tuple = Ty::Tuple(vec![small.clone(), Ty::Bool]);
        let mix_tuple = Ty::Tuple(vec![wrap_tiny, tiny]);
        let small_int = Ty::Tuple(vec![small, Ty::Int]);
        assert_eq!(hir.externs[0].params, vec![pair.clone()]);
        assert_eq!(hir.externs[1].params, vec![holder.clone()]);
        assert_eq!(
            hir.externs[2].params,
            vec![Ty::Enum("WrapTiny".to_string())]
        );
        assert_eq!(hir.externs[3].params, vec![rune]);
        assert_eq!(hir.externs[4].params, vec![tiny_tuple.clone()]);
        assert_eq!(hir.externs[5].params, vec![small_tuple]);
        assert_eq!(hir.externs[6].params, vec![mix_tuple]);
        assert_eq!(
            hir.externs[7].params,
            vec![Ty::Option(Box::new(small_int.clone()))]
        );
        assert_eq!(
            hir.externs[8].params,
            vec![Ty::Result(
                Box::new(small_int.clone()),
                Box::new(tiny_tuple)
            )]
        );
        assert_eq!(
            hir.externs[9].params,
            vec![Ty::List(Box::new(small_int.clone()))]
        );
        assert_eq!(
            hir.externs[10].params,
            vec![Ty::Option(Box::new(pair.clone()))]
        );
        assert_eq!(
            hir.externs[11].params,
            vec![Ty::Result(Box::new(pair.clone()), Box::new(holder))]
        );
        assert_eq!(hir.functions[0].ret_ty, pair);
        assert_eq!(hir.functions[1].ret_ty, Ty::List(Box::new(small_int)));
        // Recursive enum/struct embedding reports the type cycle diagnostic.
        let diags = resolve_str(
            "enum Loop:\n    A(Loop)\n\nextern \"C\":\n    def bad(x: Loop) -> Int\n\ndef main():\n    print(0)\n",
        )
        .unwrap_err();
        assert!(
            diags.iter().any(|d| d.message.contains("recursive type")),
            "{diags:?}"
        );
        for bad in [
            "enum Bad:\n    A(List[Int])\n\nstruct W:\n    e: Bad\n\nextern \"C\":\n    def bad(x: W) -> Int\n\ndef main():\n    print(0)\n",
            "enum Bad:\n    A(Option[Int])\n\nextern \"C\":\n    def bad(x: Bad) -> Int\n\ndef main():\n    print(0)\n",
            "enum Bad:\n    A(Result[Int, Bool])\n\nextern \"C\":\n    def bad(x: (Bad, Int)) -> Int\n\ndef main():\n    print(0)\n",
        ] {
            let diags = resolve_str(bad).unwrap_err();
            assert!(
                diags.iter().any(|d| d.code == Code::Extern
                    && (d.message.contains("unsupported C ABI type")
                        || d.message.contains("not supported by the C ABI"))),
                "{diags:?}"
            );
        }
    }
}
