//! Textual LLVM IR emitter for M2 MIR.
//!
//! Value representation:
//! - `Int` -> `i64`, `Bool` -> `i1`, `None` -> void/no value
//! - `Str` -> `%T.Str = { ptr, i64, i1 }` where the flag says whether the
//!   buffer is owned (must be freed); string literals are static (`false`)
//! - `List[T]` -> `{ ptr, i64 }` owning a heap buffer allocated by
//!   `snake_alloc` and freed by `snake_free`
//! - structs/enums are LLVM aggregate values; enums are `{ i64 tag, payload0,
//!   payload1, ... }` with one identified payload struct per variant.
//!
//! Each affine type gets generated `snake_drop_<key>` and
//! `snake_clone_<key>` helpers. Deterministic drops are explicit MIR `Drop`
//! statements. A normal `@main` wrapper calls the user main body and then
//! `snake_runtime_finish`, which aborts on leaked runtime allocations.

use std::collections::HashSet;
use std::fmt::Write as _;

use crate::diag::Span;
use crate::hir::{self, BinOp, Callee, LocalId, LocalKind, Ty, TypeDefs, UnaryOp};
use crate::mir::{self, Arm, CallArg, Init, Operand, OwnedVal, Place, RValue, Stmt};
use crate::trap::{TrapKind, check_message, trap_message};

const TARGET_TRIPLE: &str = "x86_64-pc-linux-gnu";
/// Freestanding WebAssembly target (D029). The textual IR still uses the
/// native pointer-sized `ptr` type and `i64` lengths; the wasm32 data layout
/// is supplied by Clang instead of being embedded here.
const WASM_TARGET_TRIPLE: &str = "wasm32-unknown-unknown";
const INT64_MIN: &str = "-9223372036854775808";

/// Executable mode defines `@main` and keeps the historical global internal
/// symbol names. Library mode omits `@main` and marks all snake-internal
/// functions/helpers `internal`, leaving only explicit exports and the C
/// runtime ABI visible to a Rust host or other linked object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Executable,
    Library,
}

/// Target selected for generated textual IR.
///
/// `Wasm32` is a freestanding `wasm32-unknown-unknown` library module: export
/// wrappers get a `"wasm-export-name"` attribute, are anchored in
/// `@llvm.used`, and the module has no `@main` (D029).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Native,
    Wasm32,
}

pub fn emit(program: &mir::Program) -> String {
    emit_mode(program, Mode::Executable, Target::Native)
}

pub fn emit_library(program: &mir::Program) -> String {
    emit_mode(program, Mode::Library, Target::Native)
}

pub fn emit_wasm_library(program: &mir::Program) -> String {
    emit_mode(program, Mode::Library, Target::Wasm32)
}

fn emit_mode(program: &mir::Program, mode: Mode, target: Target) -> String {
    let defs = program.defs();
    let registry = collect_registry(program, defs);

    let mut codegen = Codegen {
        program,
        defs,
        mode,
        target,
        strings: Vec::new(),
        traps: Vec::new(),
        code: String::new(),
        current_block: String::new(),
        label_counter: 0,
        temp_counter: 0,
        cabi_slot_next: 0,
        loops: std::cell::RefCell::new(Vec::new()),
    };
    for function in &program.functions {
        codegen.emit_function(function);
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("Rust") {
            codegen.emit_export_wrapper_rust(function);
        } else if function.export_abi.is_some() {
            codegen.emit_export_wrapper_c(function);
        }
    }

    let mut out = String::new();
    out.push_str("; ModuleID = 'snake'\n");
    out.push_str("source_filename = \"snake\"\n");
    let triple = match target {
        Target::Native => TARGET_TRIPLE,
        Target::Wasm32 => WASM_TARGET_TRIPLE,
    };
    let _ = writeln!(out, "\ntarget triple = \"{triple}\"\n");
    out.push_str("%T.Str = type { ptr, i64, i1 }\n");
    let has_cstr = program.externs.iter().any(|function| function.abi == "C")
        || program
            .functions
            .iter()
            .any(|function| function.export_abi.as_deref() == Some("C"));
    if has_cstr {
        out.push_str("%T.CStr = type { ptr, i64 }\n");
    }
    let has_coption_list = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(is_c_abi_list_option_type)
                || is_c_abi_list_option_type(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| is_c_abi_list_option_type(&function.locals[*id as usize].ty))
                || is_c_abi_list_option_type(&function.ret_ty))
    });
    let has_clist = has_coption_list
        || program.externs.iter().any(|function| {
            function.abi == "C"
                && (function.params.iter().any(|ty| matches!(ty, Ty::List(_)))
                    || matches!(function.ret_ty, Ty::List(_)))
        })
        || program.functions.iter().any(|function| {
            function.export_abi.as_deref() == Some("C")
                && (function
                    .params
                    .iter()
                    .any(|id| matches!(function.locals[*id as usize].ty, Ty::List(_)))
                    || matches!(function.ret_ty, Ty::List(_)))
        });
    if has_clist {
        out.push_str("%T.CList = type { ptr, i64 }\n");
    }
    let has_coption = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(is_c_abi_scalar_option_type)
                || is_c_abi_scalar_option_type(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| is_c_abi_scalar_option_type(&function.locals[*id as usize].ty))
                || is_c_abi_scalar_option_type(&function.ret_ty))
    });
    if has_coption {
        out.push_str("%T.COption = type { i64, i64 }\n");
    }
    let has_coption_str = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(is_c_abi_str_option_type)
                || is_c_abi_str_option_type(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| is_c_abi_str_option_type(&function.locals[*id as usize].ty))
                || is_c_abi_str_option_type(&function.ret_ty))
    });
    if has_coption_str {
        out.push_str("%T.COptionStr = type { i64, %T.CStr }\n");
    }
    if has_coption_list {
        out.push_str("%T.COptionList = type { i64, %T.CList }\n");
    }
    let has_cresult = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(is_c_abi_scalar_result_type)
                || is_c_abi_scalar_result_type(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| is_c_abi_scalar_result_type(&function.locals[*id as usize].ty))
                || is_c_abi_scalar_result_type(&function.ret_ty))
    });
    if has_cresult {
        out.push_str("%T.CResult = type { i64, i64 }\n");
    }
    let has_cresult_str = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(is_c_abi_str_result_type)
                || is_c_abi_str_result_type(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| is_c_abi_str_result_type(&function.locals[*id as usize].ty))
                || is_c_abi_str_result_type(&function.ret_ty))
    });
    if has_cresult_str {
        out.push_str("%T.CResultStr = type { i64, %T.CStr }\n");
    }
    emit_type_defs(&registry, defs, &mut out);
    out.push('\n');
    emit_declarations(&mut out);
    emit_extern_declarations(&mut out, &program.externs, target);

    if !codegen.strings.is_empty() {
        out.push('\n');
        for (index, value) in codegen.strings.iter().enumerate() {
            let len = value.len();
            if len == 0 {
                let _ = writeln!(
                    out,
                    "@.str.{index} = private unnamed_addr constant [0 x i8] zeroinitializer, align 1"
                );
            } else {
                let _ = writeln!(
                    out,
                    "@.str.{index} = private unnamed_addr constant [{len} x i8] c\"{}\", align 1",
                    escape_bytes(value)
                );
            }
            let _ = writeln!(
                out,
                "@.str.val.{index} = private unnamed_addr constant %T.Str {{ ptr @.str.{index}, i64 {len}, i1 false }}, align 8"
            );
        }
    }

    if !codegen.traps.is_empty() {
        out.push('\n');
        for (index, message) in codegen.traps.iter().enumerate() {
            let _ = writeln!(
                out,
                "@.trap.{index} = private unnamed_addr constant [{} x i8] c\"{}\", align 1",
                message.len(),
                escape_bytes(message)
            );
        }
    }

    if target == Target::Wasm32 {
        // Keep every `export "C"` wrapper alive/exported through `--gc-sections`
        // and mark it for wasm-ld with `"wasm-export-name"` (D029), matching
        // the blood/rust wasm export pattern.
        let exports: Vec<&str> = program
            .functions
            .iter()
            .filter(|function| function.export_abi.as_deref() == Some("C"))
            .map(|function| function.name.as_str())
            .collect();
        if !exports.is_empty() {
            out.push('\n');
            let refs: Vec<String> = exports.iter().map(|name| format!("ptr @{name}")).collect();
            let _ = writeln!(
                out,
                "@llvm.used = appending global [{} x ptr] [{}], section \"llvm.metadata\"",
                exports.len(),
                refs.join(", ")
            );
        }
    }

    out.push('\n');
    for ty in &registry.ordered {
        if !defs.is_copy(ty) {
            out.push_str(&emit_drop_helper(ty, defs, mode));
            out.push_str(&emit_clone_helper(ty, defs, mode));
        }
    }
    out.push('\n');
    out.push_str(&codegen.code);
    if mode == Mode::Executable {
        out.push_str("\ndefine i32 @main() {\nentry:\n  call void @snake_fn_main()\n  call void @snake_runtime_finish()\n  ret i32 0\n}\n");
    }
    out
}

fn emit_declarations(out: &mut String) {
    out.push_str("declare void @snake_print(ptr, i64)\n");
    out.push_str("declare void @snake_print_int(i64)\n");
    out.push_str("declare void @snake_print_bool(i8)\n");
    out.push_str("declare ptr @snake_str_concat(ptr, i64, ptr, i64)\n");
    out.push_str("declare i8 @snake_str_eq(ptr, i64, ptr, i64)\n");
    out.push_str("declare ptr @snake_str_clone(ptr, i64)\n");
    out.push_str("declare ptr @snake_alloc(i64)\n");
    out.push_str("declare void @snake_free(ptr)\n");
    out.push_str("declare void @snake_abort(ptr, i64) noreturn\n");
    out.push_str("declare void @snake_runtime_finish()\n");
    out.push_str("declare { i64, i1 } @llvm.sadd.with.overflow.i64(i64, i64)\n");
    out.push_str("declare { i64, i1 } @llvm.ssub.with.overflow.i64(i64, i64)\n");
    out.push_str("declare { i64, i1 } @llvm.smul.with.overflow.i64(i64, i64)\n");
}

/// True for scalar `Option[Int]`/`Option[Bool]` values with a C ABI mapping
/// (D100).
fn is_c_abi_scalar_option_type(ty: &Ty) -> bool {
    matches!(ty, Ty::Option(inner) if matches!(**inner, Ty::Int | Ty::Bool))
}

/// True for affine `Option[Str]` values with a C ABI mapping (D101).
fn is_c_abi_str_option_type(ty: &Ty) -> bool {
    matches!(ty, Ty::Option(inner) if **inner == Ty::Str)
}

/// True for affine `Option[List[...]]` values with a C ABI mapping (D102).
fn is_c_abi_list_option_type(ty: &Ty) -> bool {
    matches!(ty, Ty::Option(inner) if matches!(**inner, Ty::List(_)))
}

/// True for affine options carried as 24-byte aggregates (D101, D102).
fn is_c_abi_large_option_type(ty: &Ty) -> bool {
    is_c_abi_str_option_type(ty) || is_c_abi_list_option_type(ty)
}

/// True for any option value with a C ABI mapping (D100, D101, D102).
fn is_c_abi_option_type(ty: &Ty) -> bool {
    is_c_abi_scalar_option_type(ty) || is_c_abi_large_option_type(ty)
}

/// LLVM type for a C-ABI option parameter or return (D100, D101, D102).
fn cabi_option_llvm(ty: &Ty) -> &'static str {
    if is_c_abi_str_option_type(ty) {
        "%T.COptionStr"
    } else if is_c_abi_list_option_type(ty) {
        "%T.COptionList"
    } else {
        "%T.COption"
    }
}

/// True for scalar `Result[ok, err]` values where both payloads are `Int` or
/// `Bool` (D103).
fn is_c_abi_scalar_result_type(ty: &Ty) -> bool {
    matches!(ty, Ty::Result(ok, err)
        if matches!(ok.as_ref(), Ty::Int | Ty::Bool)
            && matches!(err.as_ref(), Ty::Int | Ty::Bool))
}

/// True for affine `Result[Str, Str]` values with a C ABI mapping (D104).
fn is_c_abi_str_result_type(ty: &Ty) -> bool {
    matches!(ty, Ty::Result(ok, err) if **ok == Ty::Str && **err == Ty::Str)
}

/// True for affine results carried as 24-byte aggregates (D104).
fn is_c_abi_large_result_type(ty: &Ty) -> bool {
    is_c_abi_str_result_type(ty)
}

/// True for any result value with a C ABI mapping (D103, D104).
fn is_c_abi_result_type(ty: &Ty) -> bool {
    is_c_abi_scalar_result_type(ty) || is_c_abi_str_result_type(ty)
}

/// LLVM type for a C-ABI result parameter or return (D103, D104).
fn cabi_result_llvm(ty: &Ty) -> &'static str {
    if is_c_abi_str_result_type(ty) {
        "%T.CResultStr"
    } else {
        "%T.CResult"
    }
}

/// LLVM type for a C-ABI aggregate carried by memory on the native SysV ABI
/// (D101, D102, D104).
fn cabi_large_value_llvm(ty: &Ty) -> Option<&'static str> {
    if is_c_abi_large_option_type(ty) {
        Some(cabi_option_llvm(ty))
    } else if is_c_abi_large_result_type(ty) {
        Some(cabi_result_llvm(ty))
    } else {
        None
    }
}

fn extern_ret_llvm(ty: &Ty) -> String {
    match ty {
        Ty::Int => "i64".to_string(),
        Ty::Bool => "zeroext i1".to_string(),
        Ty::Str => "%T.CStr".to_string(),
        Ty::List(_) => "%T.CList".to_string(),
        Ty::Option(_) => cabi_option_llvm(ty).to_string(),
        Ty::Result(_, _) => cabi_result_llvm(ty).to_string(),
        Ty::None => "void".to_string(),
        _ => unreachable!("resolver restricts extern return types"),
    }
}

fn extern_param_llvm(ty: &Ty) -> String {
    match ty {
        Ty::Int => "i64".to_string(),
        Ty::Bool => "i1 zeroext".to_string(),
        Ty::Str => "%T.CStr".to_string(),
        Ty::List(_) => "%T.CList".to_string(),
        Ty::Option(_) => cabi_option_llvm(ty).to_string(),
        Ty::Result(_, _) => cabi_result_llvm(ty).to_string(),
        _ => unreachable!("resolver restricts extern parameter types"),
    }
}

/// Parameter type entries for an ABI declaration.
///
/// C maps `Str` to a single `%T.CStr` aggregate; the measured native Rust ABI
/// (rustc 1.96.0, x86-64 Linux) lowers `&str` to two separate arguments
/// (`ptr`, `i64`) (D026).
fn extern_param_entries(abi: &str, ty: &Ty) -> Vec<String> {
    match abi {
        "C" => vec![extern_param_llvm(ty)],
        "Rust" => match ty {
            Ty::Int => vec!["i64".to_string()],
            Ty::Bool => vec!["i1 zeroext".to_string()],
            Ty::Str => vec!["ptr".to_string(), "i64".to_string()],
            _ => unreachable!("resolver restricts Rust ABI parameter types"),
        },
        _ => unreachable!("resolver restricts extern ABIs"),
    }
}

fn emit_extern_declarations(out: &mut String, externs: &[mir::ExternFunction], target: Target) {
    if externs.is_empty() {
        return;
    }
    out.push('\n');
    for function in externs {
        let abi = function.abi.as_str();
        // On the native SysV ABI a 24-byte affine option aggregate
        // (`Option[Str]` D101, `Option[List[...]]` D102) crosses by memory:
        // the return uses a hidden `sret` pointer and parameters use `byval`
        // copies. The wasm32 target keeps the default aggregate lowering
        // already used for `Str`/list/option views.
        let native_large_ret = target == Target::Native
            && abi == "C"
            && cabi_large_value_llvm(&function.ret_ty).is_some();
        let ret = if native_large_ret {
            "void".to_string()
        } else {
            extern_ret_llvm(&function.ret_ty)
        };
        let mut params = Vec::new();
        if native_large_ret {
            let ty = cabi_large_value_llvm(&function.ret_ty).unwrap();
            params.push(format!("ptr sret({ty}) align 8"));
        }
        for ty in &function.params {
            if target == Target::Native && abi == "C" {
                if let Some(cabi_ty) = cabi_large_value_llvm(ty) {
                    params.push(format!("ptr byval({cabi_ty}) align 8"));
                    continue;
                }
            }
            params.extend(extern_param_entries(abi, ty));
        }
        let _ = writeln!(
            out,
            "declare {ret} @{}({})",
            function.name,
            params.join(", ")
        );
    }
}

struct Registry {
    types: HashSet<Ty>,
    ordered: Vec<Ty>,
}

fn collect_registry(program: &mir::Program, defs: TypeDefs<'_>) -> Registry {
    let mut types = HashSet::new();
    for function in &program.functions {
        collect_ty(&function.ret_ty, defs, &mut types);
        for local in &function.locals {
            collect_ty(&local.ty, defs, &mut types);
        }
    }
    // Also register types mentioned by declared structs/enums so helper
    // generation sees nested instantiations.
    for def in &program.structs {
        collect_ty(&Ty::Struct(def.name.clone()), defs, &mut types);
    }
    for def in &program.enums {
        collect_ty(&Ty::Enum(def.name.clone()), defs, &mut types);
    }
    for function in &program.externs {
        if function.abi == "C" {
            if is_c_abi_option_type(&function.ret_ty) || is_c_abi_result_type(&function.ret_ty) {
                collect_ty(&function.ret_ty, defs, &mut types);
            }
            for ty in &function.params {
                if is_c_abi_option_type(ty) || is_c_abi_result_type(ty) {
                    collect_ty(ty, defs, &mut types);
                }
            }
        }
    }
    let mut sorted: Vec<Ty> = types.iter().cloned().collect();
    sorted.sort_by_key(ty_key);
    let mut ordered = Vec::new();
    let mut visited = HashSet::new();
    let mut visiting = HashSet::new();
    for ty in sorted {
        order_type(&ty, defs, &types, &mut visited, &mut visiting, &mut ordered);
    }
    Registry { types, ordered }
}

fn collect_ty(ty: &Ty, defs: TypeDefs<'_>, set: &mut HashSet<Ty>) {
    match ty {
        Ty::Int | Ty::Bool | Ty::None => return,
        _ => {}
    }
    if !set.insert(ty.clone()) {
        return;
    }
    match ty {
        Ty::List(inner) => collect_ty(inner, defs, set),
        Ty::Option(inner) => collect_ty(inner, defs, set),
        Ty::Result(ok, err) => {
            collect_ty(ok, defs, set);
            collect_ty(err, defs, set);
        }
        Ty::Struct(name) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_ty(&field.ty, defs, set);
                }
            }
        }
        Ty::Enum(name) => {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_ty(field, defs, set);
                    }
                }
            }
        }
        Ty::Int | Ty::Bool | Ty::Str | Ty::None => {}
    }
}

fn order_type(
    ty: &Ty,
    defs: TypeDefs<'_>,
    types: &HashSet<Ty>,
    visited: &mut HashSet<Ty>,
    visiting: &mut HashSet<Ty>,
    ordered: &mut Vec<Ty>,
) {
    if visited.contains(ty) {
        return;
    }
    if !types.contains(ty) {
        return;
    }
    if !visiting.insert(ty.clone()) {
        return;
    }
    let deps: Vec<Ty> = match ty {
        Ty::Int | Ty::Bool | Ty::None | Ty::List(_) | Ty::Str => Vec::new(),
        Ty::Option(inner) => vec![(**inner).clone()],
        Ty::Result(ok, err) => vec![(**ok).clone(), (**err).clone()],
        Ty::Struct(name) => defs
            .struct_def(name)
            .map(|d| d.fields.iter().map(|f| f.ty.clone()).collect())
            .unwrap_or_default(),
        Ty::Enum(name) => defs
            .enum_def(name)
            .map(|d| {
                d.variants
                    .iter()
                    .flat_map(|v| v.fields.iter().cloned())
                    .collect()
            })
            .unwrap_or_default(),
    };
    for dep in &deps {
        order_type(dep, defs, types, visited, visiting, ordered);
    }
    visiting.remove(ty);
    if visited.insert(ty.clone()) {
        ordered.push(ty.clone());
    }
}

fn emit_type_defs(registry: &Registry, defs: TypeDefs<'_>, out: &mut String) {
    let _ = registry.types.len();
    for ty in &registry.ordered {
        match ty {
            Ty::List(_) => {
                let _ = writeln!(out, "{} = type {{ ptr, i64 }}", llvm_ty_name(ty));
            }
            Ty::Option(inner) => {
                let key = ty_key(ty);
                let inner_ll = llvm_ty_name(inner);
                let _ = writeln!(out, "%T.P_{key}_0 = type {{ {inner_ll} }}");
                let _ = writeln!(out, "%T.P_{key}_1 = type {{}}");
                let _ = writeln!(
                    out,
                    "{} = type {{ i64, %T.P_{key}_0, %T.P_{key}_1 }}",
                    llvm_ty_name(ty)
                );
            }
            Ty::Result(ok, err) => {
                let key = ty_key(ty);
                let ok_ll = llvm_ty_name(ok);
                let err_ll = llvm_ty_name(err);
                let _ = writeln!(out, "%T.P_{key}_0 = type {{ {ok_ll} }}");
                let _ = writeln!(out, "%T.P_{key}_1 = type {{ {err_ll} }}");
                let _ = writeln!(
                    out,
                    "{} = type {{ i64, %T.P_{key}_0, %T.P_{key}_1 }}",
                    llvm_ty_name(ty)
                );
            }
            Ty::Struct(name) => {
                let fields = defs
                    .struct_def(name)
                    .map(|d| {
                        d.fields
                            .iter()
                            .map(|f| llvm_ty_name(&f.ty))
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                let _ = writeln!(out, "{} = type {{ {fields} }}", llvm_ty_name(ty));
            }
            Ty::Enum(name) => {
                let key = ty_key(ty);
                let variants = defs.variants(ty).unwrap_or_default();
                for (index, (_, fields)) in variants.iter().enumerate() {
                    let fields_ll = fields
                        .iter()
                        .map(llvm_ty_name)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let _ = writeln!(out, "%T.P_{key}_{index} = type {{ {fields_ll} }}");
                }
                let payloads = (0..variants.len())
                    .map(|i| format!("%T.P_{key}_{i}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(out, "{} = type {{ i64, {payloads} }}", llvm_ty_name(ty));
                let _ = name;
            }
            Ty::Int | Ty::Bool | Ty::Str | Ty::None => {}
        }
    }
}

struct HelperBuilder {
    code: String,
    temp: u64,
    label: u64,
}

impl HelperBuilder {
    fn new() -> Self {
        Self {
            code: String::new(),
            temp: 0,
            label: 0,
        }
    }
    fn temp(&mut self) -> String {
        let n = self.temp;
        self.temp += 1;
        format!("%h{n}")
    }
    fn label(&mut self, prefix: &str) -> String {
        let n = self.label;
        self.label += 1;
        format!("{prefix}{n}")
    }
    fn ins(&mut self, instruction: &str) {
        self.code.push_str("  ");
        self.code.push_str(instruction);
        self.code.push('\n');
    }
    fn begin(&mut self, label: &str) {
        let _ = writeln!(self.code, "{label}:");
    }
}

fn emit_drop_helper(ty: &Ty, defs: TypeDefs<'_>, mode: Mode) -> String {
    let key = ty_key(ty);
    let ty_ll = llvm_ty_name(ty);
    let linkage = if mode == Mode::Library {
        "internal "
    } else {
        ""
    };
    let mut b = HelperBuilder::new();
    let _ = writeln!(
        b.code,
        "define {linkage}void @snake_drop_{key}({ty_ll} %v) {{"
    );
    b.begin("entry");
    match ty {
        Ty::Str => {
            let owned = b.temp();
            b.ins(&format!("{owned} = extractvalue %T.Str %v, 2"));
            let yes = b.label("owned");
            let done = b.label("done");
            b.ins(&format!("br i1 {owned}, label %{yes}, label %{done}"));
            b.begin(&yes);
            let ptr = b.temp();
            b.ins(&format!("{ptr} = extractvalue %T.Str %v, 0"));
            b.ins(&format!("call void @snake_free(ptr {ptr})"));
            b.ins(&format!("br label %{done}"));
            b.begin(&done);
            b.ins("ret void");
        }
        Ty::List(inner) => {
            let ptr = b.temp();
            b.ins(&format!("{ptr} = extractvalue {ty_ll} %v, 0"));
            if defs.is_copy(inner) {
                b.ins(&format!("call void @snake_free(ptr {ptr})"));
                b.ins("ret void");
            } else {
                let len = b.temp();
                b.ins(&format!("{len} = extractvalue {ty_ll} %v, 1"));
                let idx = b.temp();
                b.ins(&format!("{idx} = alloca i64"));
                b.ins(&format!("store i64 0, ptr {idx}"));
                let loop_label = b.label("loop");
                b.ins(&format!("br label %{loop_label}"));
                b.begin(&loop_label);
                let i = b.temp();
                b.ins(&format!("{i} = load i64, ptr {idx}"));
                let cond = b.temp();
                b.ins(&format!("{cond} = icmp slt i64 {i}, {len}"));
                let body = b.label("body");
                let done = b.label("done");
                b.ins(&format!("br i1 {cond}, label %{body}, label %{done}"));
                b.begin(&body);
                let elem_ll = llvm_ty_name(inner);
                let ep = b.temp();
                b.ins(&format!(
                    "{ep} = getelementptr {elem_ll}, ptr {ptr}, i64 {i}"
                ));
                let elem = b.temp();
                b.ins(&format!("{elem} = load {elem_ll}, ptr {ep}"));
                b.ins(&format!(
                    "call void @snake_drop_{}({elem_ll} {elem})",
                    ty_key(inner)
                ));
                let next = b.temp();
                b.ins(&format!("{next} = add i64 {i}, 1"));
                b.ins(&format!("store i64 {next}, ptr {idx}"));
                b.ins(&format!("br label %{loop_label}"));
                b.begin(&done);
                b.ins(&format!("call void @snake_free(ptr {ptr})"));
                b.ins("ret void");
            }
        }
        Ty::Struct(name) => {
            if let Some(def) = defs.struct_def(name) {
                for (index, field) in def.fields.iter().enumerate() {
                    if !defs.is_copy(&field.ty) {
                        let field_ll = llvm_ty_name(&field.ty);
                        let fv = b.temp();
                        b.ins(&format!("{fv} = extractvalue {ty_ll} %v, {index}"));
                        b.ins(&format!(
                            "call void @snake_drop_{}({field_ll} {fv})",
                            ty_key(&field.ty)
                        ));
                    }
                }
            }
            b.ins("ret void");
        }
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            let variants = defs.variants(ty).unwrap_or_default();
            let tag = b.temp();
            b.ins(&format!("{tag} = extractvalue {ty_ll} %v, 0"));
            let done = b.label("done");
            let last = variants.len().saturating_sub(1);
            for (index, (_, fields)) in variants.iter().enumerate() {
                let case = b.label("case");
                if index < last {
                    let cmp = b.temp();
                    b.ins(&format!("{cmp} = icmp eq i64 {tag}, {index}"));
                    let next = b.label("next");
                    b.ins(&format!("br i1 {cmp}, label %{case}, label %{next}"));
                    b.begin(&case);
                    emit_enum_drop_fields(&mut b, ty, &ty_ll, index, fields, defs);
                    b.ins(&format!("br label %{done}"));
                    b.begin(&next);
                } else {
                    b.ins(&format!("br label %{case}"));
                    b.begin(&case);
                    emit_enum_drop_fields(&mut b, ty, &ty_ll, index, fields, defs);
                    b.ins(&format!("br label %{done}"));
                }
            }
            b.begin(&done);
            b.ins("ret void");
        }
        Ty::Int | Ty::Bool | Ty::None => {
            b.ins("ret void");
        }
    }
    b.code.push_str("}\n");
    b.code
}

fn emit_enum_drop_fields(
    b: &mut HelperBuilder,
    ty: &Ty,
    ty_ll: &str,
    variant: usize,
    fields: &[Ty],
    defs: TypeDefs<'_>,
) {
    let key = ty_key(ty);
    let payload_ll = format!("%T.P_{key}_{variant}");
    let payload = b.temp();
    b.ins(&format!(
        "{payload} = extractvalue {ty_ll} %v, {}",
        variant + 1
    ));
    for (index, field_ty) in fields.iter().enumerate() {
        if !defs.is_copy(field_ty) {
            let field_ll = llvm_ty_name(field_ty);
            let fv = b.temp();
            b.ins(&format!(
                "{fv} = extractvalue {payload_ll} {payload}, {index}"
            ));
            b.ins(&format!(
                "call void @snake_drop_{}({field_ll} {fv})",
                ty_key(field_ty)
            ));
        }
    }
}

fn emit_clone_helper(ty: &Ty, defs: TypeDefs<'_>, mode: Mode) -> String {
    let key = ty_key(ty);
    let ty_ll = llvm_ty_name(ty);
    let linkage = if mode == Mode::Library {
        "internal "
    } else {
        ""
    };
    let mut b = HelperBuilder::new();
    let _ = writeln!(
        b.code,
        "define {linkage}{ty_ll} @snake_clone_{key}({ty_ll} %v) {{"
    );
    b.begin("entry");
    match ty {
        Ty::Str => {
            let ptr = b.temp();
            b.ins(&format!("{ptr} = extractvalue %T.Str %v, 0"));
            let len = b.temp();
            b.ins(&format!("{len} = extractvalue %T.Str %v, 1"));
            let new_ptr = b.temp();
            b.ins(&format!(
                "{new_ptr} = call ptr @snake_str_clone(ptr {ptr}, i64 {len})"
            ));
            let s0 = b.temp();
            b.ins(&format!(
                "{s0} = insertvalue %T.Str undef, ptr {new_ptr}, 0"
            ));
            let s1 = b.temp();
            b.ins(&format!("{s1} = insertvalue %T.Str {s0}, i64 {len}, 1"));
            let s2 = b.temp();
            b.ins(&format!("{s2} = insertvalue %T.Str {s1}, i1 true, 2"));
            b.ins(&format!("ret %T.Str {s2}"));
        }
        Ty::List(inner) => {
            let elem_ll = llvm_ty_name(inner);
            let ptr = b.temp();
            b.ins(&format!("{ptr} = extractvalue {ty_ll} %v, 0"));
            let len = b.temp();
            b.ins(&format!("{len} = extractvalue {ty_ll} %v, 1"));
            let sz_ptr = b.temp();
            b.ins(&format!(
                "{sz_ptr} = getelementptr {elem_ll}, ptr null, i64 {len}"
            ));
            let sz = b.temp();
            b.ins(&format!("{sz} = ptrtoint ptr {sz_ptr} to i64"));
            let new_ptr = b.temp();
            b.ins(&format!("{new_ptr} = call ptr @snake_alloc(i64 {sz})"));
            let idx = b.temp();
            b.ins(&format!("{idx} = alloca i64"));
            b.ins(&format!("store i64 0, ptr {idx}"));
            let loop_label = b.label("loop");
            b.ins(&format!("br label %{loop_label}"));
            b.begin(&loop_label);
            let i = b.temp();
            b.ins(&format!("{i} = load i64, ptr {idx}"));
            let cond = b.temp();
            b.ins(&format!("{cond} = icmp slt i64 {i}, {len}"));
            let body = b.label("body");
            let done = b.label("done");
            b.ins(&format!("br i1 {cond}, label %{body}, label %{done}"));
            b.begin(&body);
            let src = b.temp();
            b.ins(&format!(
                "{src} = getelementptr {elem_ll}, ptr {ptr}, i64 {i}"
            ));
            let elem = b.temp();
            b.ins(&format!("{elem} = load {elem_ll}, ptr {src}"));
            let cloned = if defs.is_copy(inner) {
                elem.clone()
            } else {
                let c = b.temp();
                b.ins(&format!(
                    "{c} = call {elem_ll} @snake_clone_{}({elem_ll} {elem})",
                    ty_key(inner)
                ));
                c
            };
            let dst = b.temp();
            b.ins(&format!(
                "{dst} = getelementptr {elem_ll}, ptr {new_ptr}, i64 {i}"
            ));
            b.ins(&format!("store {elem_ll} {cloned}, ptr {dst}"));
            let next = b.temp();
            b.ins(&format!("{next} = add i64 {i}, 1"));
            b.ins(&format!("store i64 {next}, ptr {idx}"));
            b.ins(&format!("br label %{loop_label}"));
            b.begin(&done);
            let r0 = b.temp();
            b.ins(&format!(
                "{r0} = insertvalue {ty_ll} undef, ptr {new_ptr}, 0"
            ));
            let r1 = b.temp();
            b.ins(&format!("{r1} = insertvalue {ty_ll} {r0}, i64 {len}, 1"));
            b.ins(&format!("ret {ty_ll} {r1}"));
        }
        Ty::Struct(name) => {
            let fields = defs
                .struct_def(name)
                .map(|d| d.fields.clone())
                .unwrap_or_default();
            let mut current: Option<String> = None;
            for (index, field) in fields.iter().enumerate() {
                let field_ll = llvm_ty_name(&field.ty);
                let fv = b.temp();
                b.ins(&format!("{fv} = extractvalue {ty_ll} %v, {index}"));
                let cloned = if defs.is_copy(&field.ty) {
                    fv
                } else {
                    let c = b.temp();
                    b.ins(&format!(
                        "{c} = call {field_ll} @snake_clone_{}({field_ll} {fv})",
                        ty_key(&field.ty)
                    ));
                    c
                };
                let next = b.temp();
                match &current {
                    None => b.ins(&format!(
                        "{next} = insertvalue {ty_ll} undef, {field_ll} {cloned}, {index}"
                    )),
                    Some(prev) => b.ins(&format!(
                        "{next} = insertvalue {ty_ll} {prev}, {field_ll} {cloned}, {index}"
                    )),
                }
                current = Some(next);
            }
            let result = current.unwrap_or_else(|| "undef".to_string());
            b.ins(&format!("ret {ty_ll} {result}"));
        }
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            let variants = defs.variants(ty).unwrap_or_default();
            let out = b.temp();
            b.ins(&format!("{out} = alloca {ty_ll}"));
            let tag = b.temp();
            b.ins(&format!("{tag} = extractvalue {ty_ll} %v, 0"));
            let done = b.label("done");
            let last = variants.len().saturating_sub(1);
            for (index, (_, fields)) in variants.iter().enumerate() {
                let case = b.label("case");
                if index < last {
                    let cmp = b.temp();
                    b.ins(&format!("{cmp} = icmp eq i64 {tag}, {index}"));
                    let next = b.label("next");
                    b.ins(&format!("br i1 {cmp}, label %{case}, label %{next}"));
                    b.begin(&case);
                    emit_enum_clone_case(&mut b, ty, &ty_ll, index, fields, &out, defs);
                    b.ins(&format!("br label %{done}"));
                    b.begin(&next);
                } else {
                    b.ins(&format!("br label %{case}"));
                    b.begin(&case);
                    emit_enum_clone_case(&mut b, ty, &ty_ll, index, fields, &out, defs);
                    b.ins(&format!("br label %{done}"));
                }
            }
            b.begin(&done);
            let result = b.temp();
            b.ins(&format!("{result} = load {ty_ll}, ptr {out}"));
            b.ins(&format!("ret {ty_ll} {result}"));
        }
        Ty::Int | Ty::Bool | Ty::None => {
            b.ins(&format!("ret {ty_ll} %v"));
        }
    }
    b.code.push_str("}\n");
    b.code
}

fn emit_enum_clone_case(
    b: &mut HelperBuilder,
    ty: &Ty,
    ty_ll: &str,
    variant: usize,
    fields: &[Ty],
    out: &str,
    defs: TypeDefs<'_>,
) {
    let key = ty_key(ty);
    let payload_ll = format!("%T.P_{key}_{variant}");
    let mut current_payload: Option<String> = None;
    if !fields.is_empty() {
        let payload = b.temp();
        b.ins(&format!(
            "{payload} = extractvalue {ty_ll} %v, {}",
            variant + 1
        ));
        for (index, field_ty) in fields.iter().enumerate() {
            let field_ll = llvm_ty_name(field_ty);
            let fv = b.temp();
            b.ins(&format!(
                "{fv} = extractvalue {payload_ll} {payload}, {index}"
            ));
            let cloned = if defs.is_copy(field_ty) {
                fv
            } else {
                let c = b.temp();
                b.ins(&format!(
                    "{c} = call {field_ll} @snake_clone_{}({field_ll} {fv})",
                    ty_key(field_ty)
                ));
                c
            };
            let next = b.temp();
            match &current_payload {
                None => b.ins(&format!(
                    "{next} = insertvalue {payload_ll} undef, {field_ll} {cloned}, {index}"
                )),
                Some(prev) => b.ins(&format!(
                    "{next} = insertvalue {payload_ll} {prev}, {field_ll} {cloned}, {index}"
                )),
            }
            current_payload = Some(next);
        }
    }
    let e0 = b.temp();
    b.ins(&format!(
        "{e0} = insertvalue {ty_ll} undef, i64 {variant}, 0"
    ));
    let result = if let Some(payload_val) = current_payload {
        let e1 = b.temp();
        b.ins(&format!(
            "{e1} = insertvalue {ty_ll} {e0}, {payload_ll} {payload_val}, {}",
            variant + 1
        ));
        e1
    } else {
        e0
    };
    b.ins(&format!("store {ty_ll} {result}, ptr {out}"));
}

fn ty_key(ty: &Ty) -> String {
    match ty {
        Ty::Int => "Int".to_string(),
        Ty::Bool => "Bool".to_string(),
        Ty::Str => "Str".to_string(),
        Ty::None => "None".to_string(),
        Ty::List(inner) => format!("L_{}", ty_key(inner)),
        Ty::Option(inner) => format!("O_{}", ty_key(inner)),
        Ty::Result(ok, err) => format!("R_{}_{}", ty_key(ok), ty_key(err)),
        Ty::Struct(name) => format!("S_{name}"),
        Ty::Enum(name) => format!("E_{name}"),
    }
}

fn llvm_ty_name(ty: &Ty) -> String {
    match ty {
        Ty::Int => "i64".to_string(),
        Ty::Bool => "i1".to_string(),
        Ty::None => "void".to_string(),
        Ty::Str => "%T.Str".to_string(),
        Ty::List(_) => {
            let key = ty_key(ty);
            format!("%T.L_{}", key.strip_prefix("L_").unwrap_or(&key))
        }
        Ty::Option(_) => {
            let key = ty_key(ty);
            format!("%T.O_{}", key.strip_prefix("O_").unwrap_or(&key))
        }
        Ty::Result(_, _) => {
            let key = ty_key(ty);
            format!("%T.R_{}", key.strip_prefix("R_").unwrap_or(&key))
        }
        Ty::Struct(name) => format!("%T.S_{name}"),
        Ty::Enum(name) => format!("%T.E_{name}"),
    }
}

fn llvm_ty(ty: &Ty) -> String {
    llvm_ty_name(ty)
}

struct Val {
    ty: Ty,
    value: String,
}

#[derive(Clone)]
struct LoopTargets {
    break_label: String,
    continue_label: String,
}

struct Codegen<'a> {
    program: &'a mir::Program,
    defs: TypeDefs<'a>,
    mode: Mode,
    target: Target,
    strings: Vec<String>,
    traps: Vec<String>,
    code: String,
    current_block: String,
    label_counter: u64,
    temp_counter: u64,
    cabi_slot_next: usize,
    loops: std::cell::RefCell<Vec<LoopTargets>>,
}

impl Codegen<'_> {
    fn new_label(&mut self, prefix: &str) -> String {
        let n = self.label_counter;
        self.label_counter += 1;
        format!("{prefix}{n}")
    }
    fn new_temp(&mut self) -> String {
        let n = self.temp_counter;
        self.temp_counter += 1;
        format!("%t{n}")
    }
    fn begin_block(&mut self, label: &str) {
        let _ = writeln!(self.code, "{label}:");
        self.current_block = label.to_string();
    }
    fn ins(&mut self, instruction: &str) {
        self.code.push_str("  ");
        self.code.push_str(instruction);
        self.code.push('\n');
    }
    fn next_cabi_slot(&mut self) -> String {
        let index = self.cabi_slot_next;
        self.cabi_slot_next += 1;
        format!("%cabi{index}")
    }
    fn rvalue_cabi_slots(&self, rv: &RValue, slots: &mut Vec<&'static str>) {
        let RValue::Call {
            callee: Callee::Extern(id),
            ret_ty,
            ..
        } = rv
        else {
            return;
        };
        let function = &self.program.externs[*id as usize];
        if function.abi != "C" || self.target != Target::Native {
            return;
        }
        if let Some(cabi_ty) = cabi_large_value_llvm(ret_ty) {
            slots.push(cabi_ty);
        }
        for ty in &function.params {
            if let Some(cabi_ty) = cabi_large_value_llvm(ty) {
                slots.push(cabi_ty);
            }
        }
    }
    fn stmt_cabi_slots(&self, stmts: &[Stmt], slots: &mut Vec<&'static str>) {
        for stmt in stmts {
            match stmt {
                Stmt::Assign { value, .. }
                | Stmt::AssignPlace { value, .. }
                | Stmt::CompoundAssign { value, .. }
                | Stmt::Expr(value) => self.rvalue_cabi_slots(value, slots),
                Stmt::If {
                    then_body,
                    else_body,
                    ..
                } => {
                    self.stmt_cabi_slots(then_body, slots);
                    self.stmt_cabi_slots(else_body, slots);
                }
                Stmt::Loop { body } | Stmt::ForRange { body, .. } | Stmt::ForList { body, .. } => {
                    self.stmt_cabi_slots(body, slots)
                }
                Stmt::Match { arms, .. } => {
                    for arm in arms {
                        self.stmt_cabi_slots(&arm.body, slots);
                    }
                }
                Stmt::Swap { .. }
                | Stmt::Drop(_)
                | Stmt::Return { .. }
                | Stmt::Break(_)
                | Stmt::Continue(_)
                | Stmt::Check(_) => {}
            }
        }
    }
    fn intern_string(&mut self, value: &str) -> usize {
        if let Some(index) = self.strings.iter().position(|s| s == value) {
            index
        } else {
            self.strings.push(value.to_string());
            self.strings.len() - 1
        }
    }
    fn intern_trap(&mut self, message: &str) -> usize {
        if let Some(index) = self.traps.iter().position(|s| s == message) {
            index
        } else {
            self.traps.push(message.to_string());
            self.traps.len() - 1
        }
    }
    fn emit_trap(&mut self, kind: TrapKind, span: Span) {
        let message = trap_message(self.program.source_for(span), span, kind);
        let len = message.len();
        let index = self.intern_trap(&message);
        self.ins(&format!(
            "call void @snake_abort(ptr @.trap.{index}, i64 {len})"
        ));
    }
    fn emit_str_lit(&mut self, value: &str) -> Val {
        let index = self.intern_string(value);
        let temp = self.new_temp();
        self.ins(&format!("{temp} = load %T.Str, ptr @.str.val.{index}"));
        Val {
            ty: Ty::Str,
            value: temp,
        }
    }
    fn operand_ty(&self, operand: &Operand, function: &mir::Function) -> Ty {
        match operand {
            Operand::Int(_) => Ty::Int,
            Operand::Bool(_) => Ty::Bool,
            Operand::StrLit(_) => Ty::Str,
            Operand::Local(id) => function.locals[*id as usize].ty.clone(),
            Operand::Unit => Ty::None,
        }
    }
    fn emit_load_local(&mut self, id: LocalId, function: &mir::Function) -> Val {
        let local = function.locals[id as usize].clone();
        let ll = llvm_ty(&local.ty);
        if local.kind.is_ref() {
            let ptr = self.new_temp();
            self.ins(&format!("{ptr} = load ptr, ptr %l{id}"));
            let value = self.new_temp();
            self.ins(&format!("{value} = load {ll}, ptr {ptr}"));
            Val {
                ty: local.ty,
                value,
            }
        } else {
            let value = self.new_temp();
            self.ins(&format!("{value} = load {ll}, ptr %l{id}"));
            Val {
                ty: local.ty,
                value,
            }
        }
    }
    fn emit_operand(&mut self, operand: &Operand, function: &mir::Function) -> Val {
        match operand {
            Operand::Int(value) => Val {
                ty: Ty::Int,
                value: value.to_string(),
            },
            Operand::Bool(value) => Val {
                ty: Ty::Bool,
                value: if *value { "true" } else { "false" }.to_string(),
            },
            Operand::StrLit(value) => self.emit_str_lit(value),
            Operand::Local(id) => self.emit_load_local(*id, function),
            Operand::Unit => Val {
                ty: Ty::None,
                value: String::new(),
            },
        }
    }
    fn emit_owned_val(&mut self, owned: &OwnedVal, function: &mir::Function) -> Val {
        match owned {
            OwnedVal::StrLit(value) => self.emit_str_lit(value),
            OwnedVal::Local(id) => {
                let local = function.locals[*id as usize].clone();
                let value = self.emit_load_local(*id, function);
                if !local.kind.is_ref() && !self.defs.is_copy(&local.ty) {
                    self.ins(&format!("store i1 false, ptr %d{id}"));
                }
                value
            }
        }
    }
    fn emit_init(&mut self, init: &Init, ty: &Ty, function: &mir::Function) -> Val {
        match init {
            Init::Copy(operand) => self.emit_operand(operand, function),
            Init::Owned(owned) => {
                let value = self.emit_owned_val(owned, function);
                Val {
                    ty: ty.clone(),
                    value: value.value,
                }
            }
        }
    }
    fn emit_ref_ptr(&mut self, id: LocalId, function: &mir::Function) -> String {
        let local = &function.locals[id as usize];
        if local.kind.is_ref() {
            let ptr = self.new_temp();
            self.ins(&format!("{ptr} = load ptr, ptr %l{id}"));
            ptr
        } else {
            format!("%l{id}")
        }
    }
    fn emit_value_drop(&mut self, ty: &Ty, value: &str) {
        if !self.defs.is_copy(ty) {
            let ll = llvm_ty(ty);
            self.ins(&format!(
                "call void @snake_drop_{}({ll} {value})",
                ty_key(ty)
            ));
        }
    }
    fn emit_cloned_value(&mut self, ty: &Ty, value: &str) -> String {
        if self.defs.is_copy(ty) {
            value.to_string()
        } else {
            let ll = llvm_ty(ty);
            let temp = self.new_temp();
            self.ins(&format!(
                "{temp} = call {ll} @snake_clone_{}({ll} {value})",
                ty_key(ty)
            ));
            temp
        }
    }
    fn emit_drop_slot(&mut self, id: LocalId, function: &mir::Function) {
        let local = function.locals[id as usize].clone();
        if local.kind.is_ref() || self.defs.is_copy(&local.ty) {
            return;
        }
        let flag = self.new_temp();
        self.ins(&format!("{flag} = load i1, ptr %d{id}"));
        let drop_label = self.new_label("drop");
        let done_label = self.new_label("drop_done");
        self.ins(&format!(
            "br i1 {flag}, label %{drop_label}, label %{done_label}"
        ));
        self.begin_block(&drop_label);
        self.ins(&format!("store i1 false, ptr %d{id}"));
        let value = self.new_temp();
        let ll = llvm_ty(&local.ty);
        self.ins(&format!("{value} = load {ll}, ptr %l{id}"));
        self.emit_value_drop(&local.ty, &value);
        self.ins(&format!("br label %{done_label}"));
        self.begin_block(&done_label);
    }
    fn emit_function(&mut self, function: &mir::Function) {
        let _ = function;
        let llvm_name = format!("@snake_fn_{}", function.name);
        let default_ret = if function.ret_ty == Ty::None {
            "void".to_string()
        } else {
            llvm_ty(&function.ret_ty)
        };
        let mut params = String::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            if index > 0 {
                params.push_str(", ");
            }
            let local = &function.locals[local_id as usize];
            if local.kind.is_ref() {
                let _ = write!(params, "ptr %arg{index}");
            } else {
                let ll = llvm_ty(&local.ty);
                let _ = write!(params, "{ll} %arg{index}");
            }
        }
        let linkage = if self.mode == Mode::Library {
            "internal "
        } else {
            ""
        };
        let _ = writeln!(
            self.code,
            "define {linkage}{default_ret} {llvm_name}({params}) {{"
        );
        self.begin_block("entry");
        for (id, local) in function.locals.iter().enumerate() {
            if local.kind.is_ref() {
                let _ = writeln!(self.code, "  %l{id} = alloca ptr");
            } else {
                let ll = llvm_ty(&local.ty);
                let _ = writeln!(self.code, "  %l{id} = alloca {ll}");
            }
        }
        let mut loop_ids = Vec::new();
        collect_for_list_ids(&function.body, &mut loop_ids);
        for id in &loop_ids {
            let _ = writeln!(self.code, "  %fl{id} = alloca i64");
        }
        for (id, local) in function.locals.iter().enumerate() {
            if !local.kind.is_ref() && !self.defs.is_copy(&local.ty) {
                let _ = writeln!(self.code, "  %d{id} = alloca i1");
                let _ = writeln!(self.code, "  store i1 false, ptr %d{id}");
            }
        }
        let mut cabi_slots = Vec::new();
        self.stmt_cabi_slots(&function.body, &mut cabi_slots);
        for (index, slot_ty) in cabi_slots.iter().enumerate() {
            let _ = writeln!(self.code, "  %cabi{index} = alloca {slot_ty}, align 8");
        }
        self.cabi_slot_next = 0;
        for (index, &local_id) in function.params.iter().enumerate() {
            let local = function.locals[local_id as usize].clone();
            if local.kind.is_ref() {
                self.ins(&format!("store ptr %arg{index}, ptr %l{local_id}"));
            } else {
                let ll = llvm_ty(&local.ty);
                self.ins(&format!("store {ll} %arg{index}, ptr %l{local_id}"));
                if !self.defs.is_copy(&local.ty) {
                    self.ins(&format!("store i1 true, ptr %d{local_id}"));
                }
            }
        }
        // Dummy use to silence type variable name collision.
        let terminated = self.emit_stmts(&function.body, function);
        if !terminated {
            if function.ret_ty == Ty::None {
                self.ins("ret void");
            } else {
                self.ins("unreachable");
            }
        }
        self.code.push_str("}\n");
    }
    /// Convert an internal snake list to the C-ABI `%T.CList` view (D036,
    /// D095, D097). Scalar lists transfer their existing buffer; `List[Str]`
    /// allocates a `%T.CStr` element array, transfers owned string buffers,
    /// clones non-owned strings, and frees the old internal element array;
    /// nested lists recursively convert each element into a `%T.CList` array
    /// before freeing the old outer internal array.
    fn emit_cabi_list_from_snake(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::List(inner) = ty else {
            unreachable!("C ABI list conversion requires a list type");
        };
        let inner_ty = inner.as_ref();
        let list_ll = llvm_ty(ty);
        let ptr = self.new_temp();
        self.ins(&format!("{ptr} = extractvalue {list_ll} {value}, 0"));
        let len = self.new_temp();
        self.ins(&format!("{len} = extractvalue {list_ll} {value}, 1"));
        if matches!(inner_ty, Ty::Int | Ty::Bool) {
            let v0 = self.new_temp();
            self.ins(&format!("{v0} = insertvalue %T.CList undef, ptr {ptr}, 0"));
            let v1 = self.new_temp();
            self.ins(&format!("{v1} = insertvalue %T.CList {v0}, i64 {len}, 1"));
            return v1;
        }
        let is_str = matches!(inner_ty, Ty::Str);
        let c_elem_ll = if is_str { "%T.CStr" } else { "%T.CList" };
        let internal_elem_ll = llvm_ty(inner_ty);
        let sz_ptr = self.new_temp();
        self.ins(&format!(
            "{sz_ptr} = getelementptr {c_elem_ll}, ptr null, i64 {len}"
        ));
        let sz = self.new_temp();
        self.ins(&format!("{sz} = ptrtoint ptr {sz_ptr} to i64"));
        let cbase = self.new_temp();
        self.ins(&format!("{cbase} = call ptr @snake_alloc(i64 {sz})"));
        let pre_label = self.new_label("cabi_list_pre");
        let loop_label = self.new_label("cabi_list_loop");
        let body = self.new_label("cabi_list_body");
        let done = self.new_label("cabi_list_done");
        let merge_label = self.new_label("cabi_list_merge");
        let i = self.new_temp();
        let next = self.new_temp();
        self.ins(&format!("br label %{pre_label}"));
        self.begin_block(&pre_label);
        self.ins(&format!("br label %{loop_label}"));
        self.begin_block(&loop_label);
        self.ins(&format!(
            "{i} = phi i64 [ 0, %{pre_label} ], [ {next}, %{merge_label} ]"
        ));
        let cond = self.new_temp();
        self.ins(&format!("{cond} = icmp slt i64 {i}, {len}"));
        self.ins(&format!("br i1 {cond}, label %{body}, label %{done}"));
        self.begin_block(&body);
        let src = self.new_temp();
        self.ins(&format!(
            "{src} = getelementptr {internal_elem_ll}, ptr {ptr}, i64 {i}"
        ));
        let elem = self.new_temp();
        self.ins(&format!("{elem} = load {internal_elem_ll}, ptr {src}"));
        let stored_value = if is_str {
            let eptr = self.new_temp();
            self.ins(&format!("{eptr} = extractvalue %T.Str {elem}, 0"));
            let elen = self.new_temp();
            self.ins(&format!("{elen} = extractvalue %T.Str {elem}, 1"));
            let owned = self.new_temp();
            self.ins(&format!("{owned} = extractvalue %T.Str {elem}, 2"));
            let own_label = self.new_label("cabi_str_owned");
            let clone_label = self.new_label("cabi_str_clone");
            self.ins(&format!(
                "br i1 {owned}, label %{own_label}, label %{clone_label}"
            ));
            self.begin_block(&own_label);
            self.ins(&format!("br label %{merge_label}"));
            self.begin_block(&clone_label);
            let cloned = self.new_temp();
            self.ins(&format!(
                "{cloned} = call ptr @snake_str_clone(ptr {eptr}, i64 {elen})"
            ));
            self.ins(&format!("br label %{merge_label}"));
            self.begin_block(&merge_label);
            let out_ptr = self.new_temp();
            self.ins(&format!(
                "{out_ptr} = phi ptr [ {eptr}, %{own_label} ], [ {cloned}, %{clone_label} ]"
            ));
            let c0 = self.new_temp();
            self.ins(&format!(
                "{c0} = insertvalue %T.CStr undef, ptr {out_ptr}, 0"
            ));
            let c1 = self.new_temp();
            self.ins(&format!("{c1} = insertvalue %T.CStr {c0}, i64 {elen}, 1"));
            c1
        } else {
            let converted = self.emit_cabi_list_from_snake(inner_ty, &elem);
            self.ins(&format!("br label %{merge_label}"));
            self.begin_block(&merge_label);
            converted
        };
        let dst = self.new_temp();
        self.ins(&format!(
            "{dst} = getelementptr {c_elem_ll}, ptr {cbase}, i64 {i}"
        ));
        self.ins(&format!("store {c_elem_ll} {stored_value}, ptr {dst}"));
        self.ins(&format!("{next} = add i64 {i}, 1"));
        self.ins(&format!("br label %{loop_label}"));
        self.begin_block(&done);
        self.ins(&format!("call void @snake_free(ptr {ptr})"));
        let v0 = self.new_temp();
        self.ins(&format!(
            "{v0} = insertvalue %T.CList undef, ptr {cbase}, 0"
        ));
        let v1 = self.new_temp();
        self.ins(&format!("{v1} = insertvalue %T.CList {v0}, i64 {len}, 1"));
        v1
    }

    /// Convert a C-ABI `%T.CList` view to an internal snake list (D036, D095,
    /// D097). Scalar lists reuse the transferred buffer; `List[Str]` moves each
    /// `%T.CStr` string buffer into an owning `%T.Str` element array and frees
    /// the incoming C element array; nested lists recursively convert each
    /// `%T.CList` element into an internal list before freeing the incoming
    /// outer C array.
    fn emit_snake_list_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::List(inner) = ty else {
            unreachable!("C ABI list conversion requires a list type");
        };
        let inner_ty = inner.as_ref();
        let list_ll = llvm_ty(ty);
        let cbase = self.new_temp();
        self.ins(&format!("{cbase} = extractvalue %T.CList {value}, 0"));
        let len = self.new_temp();
        self.ins(&format!("{len} = extractvalue %T.CList {value}, 1"));
        if matches!(inner_ty, Ty::Int | Ty::Bool) {
            let v0 = self.new_temp();
            self.ins(&format!(
                "{v0} = insertvalue {list_ll} undef, ptr {cbase}, 0"
            ));
            let v1 = self.new_temp();
            self.ins(&format!("{v1} = insertvalue {list_ll} {v0}, i64 {len}, 1"));
            return v1;
        }
        let is_str = matches!(inner_ty, Ty::Str);
        let c_elem_ll = if is_str { "%T.CStr" } else { "%T.CList" };
        let internal_elem_ll = llvm_ty(inner_ty);
        let sz_ptr = self.new_temp();
        self.ins(&format!(
            "{sz_ptr} = getelementptr {internal_elem_ll}, ptr null, i64 {len}"
        ));
        let sz = self.new_temp();
        self.ins(&format!("{sz} = ptrtoint ptr {sz_ptr} to i64"));
        let base = self.new_temp();
        self.ins(&format!("{base} = call ptr @snake_alloc(i64 {sz})"));
        let pre_label = self.new_label("snake_list_pre");
        let loop_label = self.new_label("snake_list_loop");
        let body = self.new_label("snake_list_body");
        let done = self.new_label("snake_list_done");
        let merge_label = self.new_label("snake_list_merge");
        let i = self.new_temp();
        let next = self.new_temp();
        self.ins(&format!("br label %{pre_label}"));
        self.begin_block(&pre_label);
        self.ins(&format!("br label %{loop_label}"));
        self.begin_block(&loop_label);
        self.ins(&format!(
            "{i} = phi i64 [ 0, %{pre_label} ], [ {next}, %{merge_label} ]"
        ));
        let cond = self.new_temp();
        self.ins(&format!("{cond} = icmp slt i64 {i}, {len}"));
        self.ins(&format!("br i1 {cond}, label %{body}, label %{done}"));
        self.begin_block(&body);
        let src = self.new_temp();
        self.ins(&format!(
            "{src} = getelementptr {c_elem_ll}, ptr {cbase}, i64 {i}"
        ));
        let elem = self.new_temp();
        self.ins(&format!("{elem} = load {c_elem_ll}, ptr {src}"));
        let internal_value = if is_str {
            let eptr = self.new_temp();
            self.ins(&format!("{eptr} = extractvalue %T.CStr {elem}, 0"));
            let elen = self.new_temp();
            self.ins(&format!("{elen} = extractvalue %T.CStr {elem}, 1"));
            let s0 = self.new_temp();
            self.ins(&format!("{s0} = insertvalue %T.Str undef, ptr {eptr}, 0"));
            let s1 = self.new_temp();
            self.ins(&format!("{s1} = insertvalue %T.Str {s0}, i64 {elen}, 1"));
            let s2 = self.new_temp();
            self.ins(&format!("{s2} = insertvalue %T.Str {s1}, i1 true, 2"));
            s2
        } else {
            self.emit_snake_list_from_cabi(inner_ty, &elem)
        };
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&merge_label);
        let dst = self.new_temp();
        self.ins(&format!(
            "{dst} = getelementptr {internal_elem_ll}, ptr {base}, i64 {i}"
        ));
        self.ins(&format!(
            "store {internal_elem_ll} {internal_value}, ptr {dst}"
        ));
        self.ins(&format!("{next} = add i64 {i}, 1"));
        self.ins(&format!("br label %{loop_label}"));
        self.begin_block(&done);
        self.ins(&format!("call void @snake_free(ptr {cbase})"));
        let v0 = self.new_temp();
        self.ins(&format!(
            "{v0} = insertvalue {list_ll} undef, ptr {base}, 0"
        ));
        let v1 = self.new_temp();
        self.ins(&format!("{v1} = insertvalue {list_ll} {v0}, i64 {len}, 1"));
        v1
    }

    /// Convert an internal affine `Option[List[...]]` to the C-ABI
    /// `%T.COptionList { i64, %T.CList }` value (D102). Tag 0 is `Some` and
    /// tag 1 is `None`; `Some` converts the inner list (transferring ownership
    /// recursively) and `None` normalizes the payload to `{null, 0}`.
    fn emit_cabi_list_option_from_snake(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let Ty::List(_) = inner_ty else {
            unreachable!("C ABI list option conversion requires a list payload");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(&format!("{tag} = extractvalue {ll} {value}, 0"));
        let payload = self.new_temp();
        self.ins(&format!("{payload} = extractvalue {ll} {value}, 1"));
        let list_value = self.new_temp();
        self.ins(&format!(
            "{list_value} = extractvalue %T.P_{key}_0 {payload}, 0"
        ));
        let is_some = self.new_temp();
        self.ins(&format!("{is_some} = icmp eq i64 {tag}, 0"));
        let some_label = self.new_label("cabi_optlist_some");
        let none_label = self.new_label("cabi_optlist_none");
        let merge_label = self.new_label("cabi_optlist_merge");
        self.ins(&format!(
            "br i1 {is_some}, label %{some_label}, label %{none_label}"
        ));
        self.begin_block(&some_label);
        let converted = self.emit_cabi_list_from_snake(inner_ty, &list_value);
        let some_pred = self.current_block.clone();
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&none_label);
        let none0 = self.new_temp();
        self.ins(&format!(
            "{none0} = insertvalue %T.CList undef, ptr null, 0"
        ));
        let none1 = self.new_temp();
        self.ins(&format!("{none1} = insertvalue %T.CList {none0}, i64 0, 1"));
        let none_pred = self.current_block.clone();
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&merge_label);
        let payload_c = self.new_temp();
        self.ins(&format!(
            "{payload_c} = phi %T.CList [ {converted}, %{some_pred} ], [ {none1}, %{none_pred} ]"
        ));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_some}, i64 0, i64 1"));
        let c0 = self.new_temp();
        self.ins(&format!(
            "{c0} = insertvalue %T.COptionList undef, i64 {norm_tag}, 0"
        ));
        let c1 = self.new_temp();
        self.ins(&format!(
            "{c1} = insertvalue %T.COptionList {c0}, %T.CList {payload_c}, 1"
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionList { i64, %T.CList }` value to an internal
    /// affine snake `Option[List[...]]` (D102). Tag 0 is `Some` with the list
    /// converted recursively; any other tag becomes `None` with an empty
    /// zero-initialized payload.
    fn emit_snake_list_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let Ty::List(_) = inner_ty else {
            unreachable!("C ABI list option conversion requires a list payload");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let list_ll = llvm_ty(inner_ty);
        let raw_tag = self.new_temp();
        self.ins(&format!(
            "{raw_tag} = extractvalue %T.COptionList {value}, 0"
        ));
        let raw_list = self.new_temp();
        self.ins(&format!(
            "{raw_list} = extractvalue %T.COptionList {value}, 1"
        ));
        let is_some = self.new_temp();
        self.ins(&format!("{is_some} = icmp eq i64 {raw_tag}, 0"));
        let some_label = self.new_label("snake_optlist_some");
        let none_label = self.new_label("snake_optlist_none");
        let merge_label = self.new_label("snake_optlist_merge");
        self.ins(&format!(
            "br i1 {is_some}, label %{some_label}, label %{none_label}"
        ));
        self.begin_block(&some_label);
        let converted = self.emit_snake_list_from_cabi(inner_ty, &raw_list);
        let some_pred = self.current_block.clone();
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&none_label);
        let none_pred = self.current_block.clone();
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&merge_label);
        let list_value = self.new_temp();
        self.ins(&format!(
            "{list_value} = phi {list_ll} [ {converted}, %{some_pred} ], [ zeroinitializer, %{none_pred} ]"
        ));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_some}, i64 0, i64 1"));
        let payload0 = self.new_temp();
        self.ins(&format!(
            "{payload0} = insertvalue %T.P_{key}_0 undef, {list_ll} {list_value}, 0"
        ));
        let r0 = self.new_temp();
        self.ins(&format!("{r0} = insertvalue {ll} undef, i64 {norm_tag}, 0"));
        let r1 = self.new_temp();
        self.ins(&format!(
            "{r1} = insertvalue {ll} {r0}, %T.P_{key}_0 {payload0}, 1"
        ));
        r1
    }

    /// Convert an internal affine `Option[Str]` to the C-ABI
    /// `%T.COptionStr { i64, %T.CStr }` value (D101). Tag 0 is `Some` and tag 1
    /// is `None`; `Some` transfers an owned string buffer or clones a
    /// non-owned one, while `None` normalizes the payload to a null/zero view.
    fn emit_cabi_str_option_from_snake(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(&format!("{tag} = extractvalue {ll} {value}, 0"));
        let payload = self.new_temp();
        self.ins(&format!("{payload} = extractvalue {ll} {value}, 1"));
        let str_value = self.new_temp();
        self.ins(&format!(
            "{str_value} = extractvalue %T.P_{key}_0 {payload}, 0"
        ));
        let ptr = self.new_temp();
        self.ins(&format!("{ptr} = extractvalue %T.Str {str_value}, 0"));
        let len = self.new_temp();
        self.ins(&format!("{len} = extractvalue %T.Str {str_value}, 1"));
        let owned = self.new_temp();
        self.ins(&format!("{owned} = extractvalue %T.Str {str_value}, 2"));
        let is_some = self.new_temp();
        self.ins(&format!("{is_some} = icmp eq i64 {tag}, 0"));
        let some_label = self.new_label("cabi_optstr_some");
        let none_label = self.new_label("cabi_optstr_none");
        let owned_label = self.new_label("cabi_optstr_owned");
        let clone_label = self.new_label("cabi_optstr_clone");
        let merge_label = self.new_label("cabi_optstr_merge");
        self.ins(&format!(
            "br i1 {is_some}, label %{some_label}, label %{none_label}"
        ));
        self.begin_block(&some_label);
        self.ins(&format!(
            "br i1 {owned}, label %{owned_label}, label %{clone_label}"
        ));
        self.begin_block(&owned_label);
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&clone_label);
        let cloned = self.new_temp();
        self.ins(&format!(
            "{cloned} = call ptr @snake_str_clone(ptr {ptr}, i64 {len})"
        ));
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&none_label);
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&merge_label);
        let out_ptr = self.new_temp();
        self.ins(&format!(
            "{out_ptr} = phi ptr [ {ptr}, %{owned_label} ], [ {cloned}, %{clone_label} ], [ null, %{none_label} ]"
        ));
        let out_len = self.new_temp();
        self.ins(&format!(
            "{out_len} = select i1 {is_some}, i64 {len}, i64 0"
        ));
        let cstr0 = self.new_temp();
        self.ins(&format!(
            "{cstr0} = insertvalue %T.CStr undef, ptr {out_ptr}, 0"
        ));
        let cstr1 = self.new_temp();
        self.ins(&format!(
            "{cstr1} = insertvalue %T.CStr {cstr0}, i64 {out_len}, 1"
        ));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_some}, i64 0, i64 1"));
        let c0 = self.new_temp();
        self.ins(&format!(
            "{c0} = insertvalue %T.COptionStr undef, i64 {norm_tag}, 0"
        ));
        let c1 = self.new_temp();
        self.ins(&format!(
            "{c1} = insertvalue %T.COptionStr {c0}, %T.CStr {cstr1}, 1"
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionStr { i64, %T.CStr }` value to an internal
    /// affine snake `Option[Str]` (D101). Tag 0 is `Some` with the string
    /// buffer transferred into an owning `%T.Str`; any other tag becomes
    /// `None` with an empty non-owned payload.
    fn emit_snake_str_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(&format!(
            "{raw_tag} = extractvalue %T.COptionStr {value}, 0"
        ));
        let raw_cstr = self.new_temp();
        self.ins(&format!(
            "{raw_cstr} = extractvalue %T.COptionStr {value}, 1"
        ));
        let ptr = self.new_temp();
        self.ins(&format!("{ptr} = extractvalue %T.CStr {raw_cstr}, 0"));
        let len = self.new_temp();
        self.ins(&format!("{len} = extractvalue %T.CStr {raw_cstr}, 1"));
        let is_some = self.new_temp();
        self.ins(&format!("{is_some} = icmp eq i64 {raw_tag}, 0"));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_some}, i64 0, i64 1"));
        let sel_ptr = self.new_temp();
        self.ins(&format!(
            "{sel_ptr} = select i1 {is_some}, ptr {ptr}, ptr null"
        ));
        let sel_len = self.new_temp();
        self.ins(&format!(
            "{sel_len} = select i1 {is_some}, i64 {len}, i64 0"
        ));
        let s0 = self.new_temp();
        self.ins(&format!(
            "{s0} = insertvalue %T.Str undef, ptr {sel_ptr}, 0"
        ));
        let s1 = self.new_temp();
        self.ins(&format!("{s1} = insertvalue %T.Str {s0}, i64 {sel_len}, 1"));
        let s2 = self.new_temp();
        self.ins(&format!("{s2} = insertvalue %T.Str {s1}, i1 {is_some}, 2"));
        let payload0 = self.new_temp();
        self.ins(&format!(
            "{payload0} = insertvalue %T.P_{key}_0 undef, %T.Str {s2}, 0"
        ));
        let r0 = self.new_temp();
        self.ins(&format!("{r0} = insertvalue {ll} undef, i64 {norm_tag}, 0"));
        let r1 = self.new_temp();
        self.ins(&format!(
            "{r1} = insertvalue {ll} {r0}, %T.P_{key}_0 {payload0}, 1"
        ));
        r1
    }

    /// Convert an internal scalar snake `Option[T]` to the C-ABI
    /// `%T.COption { i64, i64 }` value (D100). Tag 0 is `Some` and tag 1 is
    /// `None`; the payload slot is zero for `None` and the payload (`i64` or
    /// zero-extended `Bool`) for `Some`.
    fn emit_cabi_option_from_snake(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        if *inner_ty == Ty::Str {
            return self.emit_cabi_str_option_from_snake(ty, value);
        }
        if matches!(inner_ty, Ty::List(_)) {
            return self.emit_cabi_list_option_from_snake(ty, value);
        }
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(&format!("{tag} = extractvalue {ll} {value}, 0"));
        let payload = self.new_temp();
        self.ins(&format!("{payload} = extractvalue {ll} {value}, 1"));
        let field = self.new_temp();
        self.ins(&format!("{field} = extractvalue %T.P_{key}_0 {payload}, 0"));
        let payload_c = match inner_ty {
            Ty::Int => field,
            Ty::Bool => {
                let extended = self.new_temp();
                self.ins(&format!("{extended} = zext i1 {field} to i64"));
                extended
            }
            _ => unreachable!("resolver restricts C ABI option payloads"),
        };
        let is_some = self.new_temp();
        self.ins(&format!("{is_some} = icmp eq i64 {tag}, 0"));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_some}, i64 0, i64 1"));
        let norm_payload = self.new_temp();
        self.ins(&format!(
            "{norm_payload} = select i1 {is_some}, i64 {payload_c}, i64 0"
        ));
        let c0 = self.new_temp();
        self.ins(&format!(
            "{c0} = insertvalue %T.COption undef, i64 {norm_tag}, 0"
        ));
        let c1 = self.new_temp();
        self.ins(&format!(
            "{c1} = insertvalue %T.COption {c0}, i64 {norm_payload}, 1"
        ));
        c1
    }

    /// Convert a C-ABI `%T.COption { i64, i64 }` value to an internal scalar
    /// snake `Option[T]` (D100). Non-zero tags become `None`; the payload is
    /// `i64` for `Option[Int]` and normalized to `i1` for `Option[Bool]`.
    fn emit_snake_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        if *inner_ty == Ty::Str {
            return self.emit_snake_str_option_from_cabi(ty, value);
        }
        if matches!(inner_ty, Ty::List(_)) {
            return self.emit_snake_list_option_from_cabi(ty, value);
        }
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(&format!("{raw_tag} = extractvalue %T.COption {value}, 0"));
        let raw_payload = self.new_temp();
        self.ins(&format!(
            "{raw_payload} = extractvalue %T.COption {value}, 1"
        ));
        let is_some = self.new_temp();
        self.ins(&format!("{is_some} = icmp eq i64 {raw_tag}, 0"));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_some}, i64 0, i64 1"));
        let selected = self.new_temp();
        self.ins(&format!(
            "{selected} = select i1 {is_some}, i64 {raw_payload}, i64 0"
        ));
        let field_ll = llvm_ty(inner_ty);
        let inner_value = match inner_ty {
            Ty::Int => selected,
            Ty::Bool => {
                let flag = self.new_temp();
                self.ins(&format!("{flag} = icmp ne i64 {selected}, 0"));
                flag
            }
            _ => unreachable!("resolver restricts C ABI option payloads"),
        };
        let payload0 = self.new_temp();
        self.ins(&format!(
            "{payload0} = insertvalue %T.P_{key}_0 undef, {field_ll} {inner_value}, 0"
        ));
        let r0 = self.new_temp();
        self.ins(&format!("{r0} = insertvalue {ll} undef, i64 {norm_tag}, 0"));
        let r1 = self.new_temp();
        self.ins(&format!(
            "{r1} = insertvalue {ll} {r0}, %T.P_{key}_0 {payload0}, 1"
        ));
        r1
    }

    /// Convert an internal scalar snake `Result[ok, err]` to the C-ABI
    /// `%T.CResult { i64, i64 }` value (D103). Tag `0` is `Ok` and tag `1` is
    /// `Err`; the payload slot holds the active variant's `Int` or normalized
    /// `Bool` payload (`0`/`1`).
    fn emit_cabi_result_from_snake(&mut self, ty: &Ty, value: &str) -> String {
        if is_c_abi_str_result_type(ty) {
            return self.emit_cabi_str_result_from_snake(ty, value);
        }
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI result conversion requires a result type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(&format!("{tag} = extractvalue {ll} {value}, 0"));
        let ok_payload = self.new_temp();
        self.ins(&format!("{ok_payload} = extractvalue {ll} {value}, 1"));
        let err_payload = self.new_temp();
        self.ins(&format!("{err_payload} = extractvalue {ll} {value}, 2"));
        let ok_field = self.new_temp();
        self.ins(&format!(
            "{ok_field} = extractvalue %T.P_{key}_0 {ok_payload}, 0"
        ));
        let err_field = self.new_temp();
        self.ins(&format!(
            "{err_field} = extractvalue %T.P_{key}_1 {err_payload}, 0"
        ));
        let ok_c = if matches!(ok.as_ref(), Ty::Bool) {
            let extended = self.new_temp();
            self.ins(&format!("{extended} = zext i1 {ok_field} to i64"));
            extended
        } else {
            ok_field
        };
        let err_c = if matches!(err.as_ref(), Ty::Bool) {
            let extended = self.new_temp();
            self.ins(&format!("{extended} = zext i1 {err_field} to i64"));
            extended
        } else {
            err_field
        };
        let is_ok = self.new_temp();
        self.ins(&format!("{is_ok} = icmp eq i64 {tag}, 0"));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_ok}, i64 0, i64 1"));
        let payload_c = self.new_temp();
        self.ins(&format!(
            "{payload_c} = select i1 {is_ok}, i64 {ok_c}, i64 {err_c}"
        ));
        let c0 = self.new_temp();
        self.ins(&format!(
            "{c0} = insertvalue %T.CResult undef, i64 {norm_tag}, 0"
        ));
        let c1 = self.new_temp();
        self.ins(&format!(
            "{c1} = insertvalue %T.CResult {c0}, i64 {payload_c}, 1"
        ));
        c1
    }

    /// Convert a C-ABI `%T.CResult { i64, i64 }` value to an internal scalar
    /// snake `Result[ok, err]` (D103). Tag `0` is `Ok` and any non-zero tag is
    /// `Err`; `Bool` payloads normalize to `i1`.
    fn emit_snake_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        if is_c_abi_str_result_type(ty) {
            return self.emit_snake_str_result_from_cabi(ty, value);
        }
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI result conversion requires a result type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(&format!("{raw_tag} = extractvalue %T.CResult {value}, 0"));
        let raw_payload = self.new_temp();
        self.ins(&format!(
            "{raw_payload} = extractvalue %T.CResult {value}, 1"
        ));
        let is_ok = self.new_temp();
        self.ins(&format!("{is_ok} = icmp eq i64 {raw_tag}, 0"));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_ok}, i64 0, i64 1"));
        let ok_ll = llvm_ty(ok);
        let err_ll = llvm_ty(err);
        let ok_value = if matches!(ok.as_ref(), Ty::Bool) {
            let flag = self.new_temp();
            self.ins(&format!("{flag} = icmp ne i64 {raw_payload}, 0"));
            flag
        } else {
            raw_payload.clone()
        };
        let err_value = if matches!(err.as_ref(), Ty::Bool) {
            let flag = self.new_temp();
            self.ins(&format!("{flag} = icmp ne i64 {raw_payload}, 0"));
            flag
        } else {
            raw_payload
        };
        let ok_payload0 = self.new_temp();
        self.ins(&format!(
            "{ok_payload0} = insertvalue %T.P_{key}_0 undef, {ok_ll} {ok_value}, 0"
        ));
        let err_payload0 = self.new_temp();
        self.ins(&format!(
            "{err_payload0} = insertvalue %T.P_{key}_1 undef, {err_ll} {err_value}, 0"
        ));
        let r0 = self.new_temp();
        self.ins(&format!("{r0} = insertvalue {ll} undef, i64 {norm_tag}, 0"));
        let r1 = self.new_temp();
        self.ins(&format!(
            "{r1} = insertvalue {ll} {r0}, %T.P_{key}_0 {ok_payload0}, 1"
        ));
        let r2 = self.new_temp();
        self.ins(&format!(
            "{r2} = insertvalue {ll} {r1}, %T.P_{key}_1 {err_payload0}, 2"
        ));
        r2
    }

    /// Convert an internal affine `Result[Str, Str]` to the C-ABI
    /// `%T.CResultStr { i64, %T.CStr }` value (D104). Tag 0 is `Ok` and tag 1
    /// is `Err`; the active variant transfers an owned string buffer or clones
    /// a non-owned one.
    fn emit_cabi_str_result_from_snake(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(&format!("{tag} = extractvalue {ll} {value}, 0"));
        let ok_payload = self.new_temp();
        self.ins(&format!("{ok_payload} = extractvalue {ll} {value}, 1"));
        let err_payload = self.new_temp();
        self.ins(&format!("{err_payload} = extractvalue {ll} {value}, 2"));
        let ok_str = self.new_temp();
        self.ins(&format!(
            "{ok_str} = extractvalue %T.P_{key}_0 {ok_payload}, 0"
        ));
        let err_str = self.new_temp();
        self.ins(&format!(
            "{err_str} = extractvalue %T.P_{key}_1 {err_payload}, 0"
        ));
        let ok_ptr = self.new_temp();
        self.ins(&format!("{ok_ptr} = extractvalue %T.Str {ok_str}, 0"));
        let ok_len = self.new_temp();
        self.ins(&format!("{ok_len} = extractvalue %T.Str {ok_str}, 1"));
        let ok_owned = self.new_temp();
        self.ins(&format!("{ok_owned} = extractvalue %T.Str {ok_str}, 2"));
        let err_ptr = self.new_temp();
        self.ins(&format!("{err_ptr} = extractvalue %T.Str {err_str}, 0"));
        let err_len = self.new_temp();
        self.ins(&format!("{err_len} = extractvalue %T.Str {err_str}, 1"));
        let err_owned = self.new_temp();
        self.ins(&format!("{err_owned} = extractvalue %T.Str {err_str}, 2"));
        let is_ok = self.new_temp();
        self.ins(&format!("{is_ok} = icmp eq i64 {tag}, 0"));
        let active_ptr = self.new_temp();
        self.ins(&format!(
            "{active_ptr} = select i1 {is_ok}, ptr {ok_ptr}, ptr {err_ptr}"
        ));
        let active_len = self.new_temp();
        self.ins(&format!(
            "{active_len} = select i1 {is_ok}, i64 {ok_len}, i64 {err_len}"
        ));
        let active_owned = self.new_temp();
        self.ins(&format!(
            "{active_owned} = select i1 {is_ok}, i1 {ok_owned}, i1 {err_owned}"
        ));
        let owned_label = self.new_label("cabi_resstr_owned");
        let clone_label = self.new_label("cabi_resstr_clone");
        let merge_label = self.new_label("cabi_resstr_merge");
        self.ins(&format!(
            "br i1 {active_owned}, label %{owned_label}, label %{clone_label}"
        ));
        self.begin_block(&owned_label);
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&clone_label);
        let cloned = self.new_temp();
        self.ins(&format!(
            "{cloned} = call ptr @snake_str_clone(ptr {active_ptr}, i64 {active_len})"
        ));
        self.ins(&format!("br label %{merge_label}"));
        self.begin_block(&merge_label);
        let out_ptr = self.new_temp();
        self.ins(&format!(
            "{out_ptr} = phi ptr [ {active_ptr}, %{owned_label} ], [ {cloned}, %{clone_label} ]"
        ));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_ok}, i64 0, i64 1"));
        let cstr0 = self.new_temp();
        self.ins(&format!(
            "{cstr0} = insertvalue %T.CStr undef, ptr {out_ptr}, 0"
        ));
        let cstr1 = self.new_temp();
        self.ins(&format!(
            "{cstr1} = insertvalue %T.CStr {cstr0}, i64 {active_len}, 1"
        ));
        let c0 = self.new_temp();
        self.ins(&format!(
            "{c0} = insertvalue %T.CResultStr undef, i64 {norm_tag}, 0"
        ));
        let c1 = self.new_temp();
        self.ins(&format!(
            "{c1} = insertvalue %T.CResultStr {c0}, %T.CStr {cstr1}, 1"
        ));
        c1
    }

    /// Convert a C-ABI `%T.CResultStr { i64, %T.CStr }` value to an internal
    /// affine snake `Result[Str, Str]` (D104). Tag 0 is `Ok` and any non-zero
    /// tag is `Err`; the active string buffer becomes owned and the inactive
    /// payload is an empty non-owned string.
    fn emit_snake_str_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(&format!(
            "{raw_tag} = extractvalue %T.CResultStr {value}, 0"
        ));
        let raw_cstr = self.new_temp();
        self.ins(&format!(
            "{raw_cstr} = extractvalue %T.CResultStr {value}, 1"
        ));
        let ptr = self.new_temp();
        self.ins(&format!("{ptr} = extractvalue %T.CStr {raw_cstr}, 0"));
        let len = self.new_temp();
        self.ins(&format!("{len} = extractvalue %T.CStr {raw_cstr}, 1"));
        let is_ok = self.new_temp();
        self.ins(&format!("{is_ok} = icmp eq i64 {raw_tag}, 0"));
        let norm_tag = self.new_temp();
        self.ins(&format!("{norm_tag} = select i1 {is_ok}, i64 0, i64 1"));
        let ok_ptr = self.new_temp();
        self.ins(&format!(
            "{ok_ptr} = select i1 {is_ok}, ptr {ptr}, ptr null"
        ));
        let ok_len = self.new_temp();
        self.ins(&format!("{ok_len} = select i1 {is_ok}, i64 {len}, i64 0"));
        let err_ptr = self.new_temp();
        self.ins(&format!(
            "{err_ptr} = select i1 {is_ok}, ptr null, ptr {ptr}"
        ));
        let err_len = self.new_temp();
        self.ins(&format!("{err_len} = select i1 {is_ok}, i64 0, i64 {len}"));
        let ok_owned = self.new_temp();
        self.ins(&format!(
            "{ok_owned} = select i1 {is_ok}, i1 true, i1 false"
        ));
        let err_owned = self.new_temp();
        self.ins(&format!(
            "{err_owned} = select i1 {is_ok}, i1 false, i1 true"
        ));
        let ok_s0 = self.new_temp();
        self.ins(&format!(
            "{ok_s0} = insertvalue %T.Str undef, ptr {ok_ptr}, 0"
        ));
        let ok_s1 = self.new_temp();
        self.ins(&format!(
            "{ok_s1} = insertvalue %T.Str {ok_s0}, i64 {ok_len}, 1"
        ));
        let ok_s2 = self.new_temp();
        self.ins(&format!(
            "{ok_s2} = insertvalue %T.Str {ok_s1}, i1 {ok_owned}, 2"
        ));
        let err_s0 = self.new_temp();
        self.ins(&format!(
            "{err_s0} = insertvalue %T.Str undef, ptr {err_ptr}, 0"
        ));
        let err_s1 = self.new_temp();
        self.ins(&format!(
            "{err_s1} = insertvalue %T.Str {err_s0}, i64 {err_len}, 1"
        ));
        let err_s2 = self.new_temp();
        self.ins(&format!(
            "{err_s2} = insertvalue %T.Str {err_s1}, i1 {err_owned}, 2"
        ));
        let ok_payload0 = self.new_temp();
        self.ins(&format!(
            "{ok_payload0} = insertvalue %T.P_{key}_0 undef, %T.Str {ok_s2}, 0"
        ));
        let err_payload0 = self.new_temp();
        self.ins(&format!(
            "{err_payload0} = insertvalue %T.P_{key}_1 undef, %T.Str {err_s2}, 0"
        ));
        let r0 = self.new_temp();
        self.ins(&format!("{r0} = insertvalue {ll} undef, i64 {norm_tag}, 0"));
        let r1 = self.new_temp();
        self.ins(&format!(
            "{r1} = insertvalue {ll} {r0}, %T.P_{key}_0 {ok_payload0}, 1"
        ));
        let r2 = self.new_temp();
        self.ins(&format!(
            "{r2} = insertvalue {ll} {r1}, %T.P_{key}_1 {err_payload0}, 2"
        ));
        r2
    }

    fn emit_export_wrapper_c(&mut self, function: &mir::Function) {
        let native_large_ret =
            self.target == Target::Native && cabi_large_value_llvm(&function.ret_ty).is_some();
        let mut param_decls = Vec::new();
        if native_large_ret {
            let ret_cabi = cabi_large_value_llvm(&function.ret_ty).unwrap();
            param_decls.push(format!("ptr sret({ret_cabi}) align 8 %sret"));
        }
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            let decl = match ty {
                Ty::Int => format!("i64 %arg{index}"),
                Ty::Bool => format!("i1 zeroext %arg{index}"),
                Ty::Str => format!("%T.CStr %arg{index}"),
                Ty::List(_) => format!("%T.CList %arg{index}"),
                Ty::Option(_)
                    if self.target == Target::Native && is_c_abi_large_option_type(ty) =>
                {
                    let cabi_ty = cabi_option_llvm(ty);
                    format!("ptr byval({cabi_ty}) align 8 %arg{index}")
                }
                Ty::Option(_) => {
                    format!("{} %arg{index}", cabi_option_llvm(ty))
                }
                Ty::Result(_, _)
                    if self.target == Target::Native && is_c_abi_large_result_type(ty) =>
                {
                    let cabi_ty = cabi_result_llvm(ty);
                    format!("ptr byval({cabi_ty}) align 8 %arg{index}")
                }
                Ty::Result(_, _) => format!("{} %arg{index}", cabi_result_llvm(ty)),
                _ => unreachable!("resolver restricts export parameter types"),
            };
            param_decls.push(decl);
        }
        let ret_decl = if native_large_ret {
            "void".to_string()
        } else {
            match &function.ret_ty {
                Ty::None => "void".to_string(),
                Ty::Int => "i64".to_string(),
                Ty::Bool => "zeroext i1".to_string(),
                Ty::Str => "%T.CStr".to_string(),
                Ty::List(_) => "%T.CList".to_string(),
                Ty::Option(_) => cabi_option_llvm(&function.ret_ty).to_string(),
                Ty::Result(_, _) => cabi_result_llvm(&function.ret_ty).to_string(),
                _ => unreachable!("resolver restricts export return types"),
            }
        };
        let wasm_attr = match self.target {
            Target::Native => String::new(),
            Target::Wasm32 => format!(" \"wasm-export-name\"=\"{}\"", function.name),
        };
        let _ = writeln!(
            self.code,
            "define {ret_decl} @{}({}){wasm_attr} {{",
            function.name,
            param_decls.join(", ")
        );
        self.begin_block("entry");
        let mut call_args = Vec::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            match ty {
                Ty::Int => call_args.push(format!("i64 %arg{index}")),
                Ty::Bool => call_args.push(format!("i1 %arg{index}")),
                Ty::Str => {
                    // Borrowed view from the Rust caller: non-owned snake
                    // `Str`, so snake's drop helper does not free it.
                    let ptr = self.new_temp();
                    self.ins(&format!("{ptr} = extractvalue %T.CStr %arg{index}, 0"));
                    let len = self.new_temp();
                    self.ins(&format!("{len} = extractvalue %T.CStr %arg{index}, 1"));
                    let v0 = self.new_temp();
                    self.ins(&format!("{v0} = insertvalue %T.Str undef, ptr {ptr}, 0"));
                    let v1 = self.new_temp();
                    self.ins(&format!("{v1} = insertvalue %T.Str {v0}, i64 {len}, 1"));
                    let v2 = self.new_temp();
                    self.ins(&format!("{v2} = insertvalue %T.Str {v1}, i1 false, 2"));
                    call_args.push(format!("%T.Str {v2}"));
                }
                Ty::List(_) => {
                    // Ownership of the C-ABI list transfers to snake (D036):
                    // build an ordinary owning snake list from the view so
                    // snake drops and frees it at normal scope exit. For
                    // `List[Str]`, each CStr buffer transfers into an owning
                    // internal element and the C element array is released.
                    let list_ll = llvm_ty(ty);
                    let value = self.emit_snake_list_from_cabi(ty, &format!("%arg{index}"));
                    call_args.push(format!("{list_ll} {value}"));
                }
                Ty::Option(_) => {
                    let option_ll = llvm_ty(ty);
                    let raw = if self.target == Target::Native && is_c_abi_large_option_type(ty) {
                        let loaded = self.new_temp();
                        let cabi_ty = cabi_option_llvm(ty);
                        self.ins(&format!("{loaded} = load {cabi_ty}, ptr %arg{index}"));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_snake_option_from_cabi(ty, &raw);
                    call_args.push(format!("{option_ll} {value}"));
                }
                Ty::Result(_, _) => {
                    let result_ll = llvm_ty(ty);
                    let raw = if self.target == Target::Native && is_c_abi_large_result_type(ty) {
                        let loaded = self.new_temp();
                        let cabi_ty = cabi_result_llvm(ty);
                        self.ins(&format!("{loaded} = load {cabi_ty}, ptr %arg{index}"));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_snake_result_from_cabi(ty, &raw);
                    call_args.push(format!("{result_ll} {value}"));
                }
                _ => unreachable!("resolver restricts export parameter types"),
            }
        }
        let args_text = call_args.join(", ");
        let inner = format!("@snake_fn_{}", function.name);
        match &function.ret_ty {
            Ty::None => {
                self.ins(&format!("call void {inner}({args_text})"));
                self.ins("ret void");
            }
            Ty::Int => {
                let result = self.new_temp();
                self.ins(&format!("{result} = call i64 {inner}({args_text})"));
                self.ins(&format!("ret i64 {result}"));
            }
            Ty::Bool => {
                let result = self.new_temp();
                self.ins(&format!("{result} = call zeroext i1 {inner}({args_text})"));
                self.ins(&format!("ret i1 {result}"));
            }
            Ty::Str => {
                // Exported `Str` returns are always caller-owned and allocated
                // through the snake runtime, so the Rust host frees them with
                // `snake_free` uniformly (literals are cloned first).
                let result = self.new_temp();
                self.ins(&format!("{result} = call %T.Str {inner}({args_text})"));
                let ptr = self.new_temp();
                self.ins(&format!("{ptr} = extractvalue %T.Str {result}, 0"));
                let len = self.new_temp();
                self.ins(&format!("{len} = extractvalue %T.Str {result}, 1"));
                let owned = self.new_temp();
                self.ins(&format!("{owned} = extractvalue %T.Str {result}, 2"));
                let owned_label = self.new_label("export_owned");
                let clone_label = self.new_label("export_clone");
                let done_label = self.new_label("export_done");
                self.ins(&format!(
                    "br i1 {owned}, label %{owned_label}, label %{clone_label}"
                ));
                self.begin_block(&owned_label);
                self.ins(&format!("br label %{done_label}"));
                self.begin_block(&clone_label);
                let cloned = self.new_temp();
                self.ins(&format!(
                    "{cloned} = call ptr @snake_str_clone(ptr {ptr}, i64 {len})"
                ));
                self.ins(&format!("br label %{done_label}"));
                self.begin_block(&done_label);
                let out_ptr = self.new_temp();
                self.ins(&format!(
                    "{out_ptr} = phi ptr [ {ptr}, %{owned_label} ], [ {cloned}, %{clone_label} ]"
                ));
                let v0 = self.new_temp();
                self.ins(&format!(
                    "{v0} = insertvalue %T.CStr undef, ptr {out_ptr}, 0"
                ));
                let v1 = self.new_temp();
                self.ins(&format!("{v1} = insertvalue %T.CStr {v0}, i64 {len}, 1"));
                self.ins(&format!("ret %T.CStr {v1}"));
            }
            Ty::List(_) => {
                // Snake lists are always owning heap buffers, so an exported
                // list return is already caller-owned (D036). `List[Str]`
                // converts to owned CStr elements and releases the internal
                // element array (D095).
                let list_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(&format!("{result} = call {list_ll} {inner}({args_text})"));
                let converted = self.emit_cabi_list_from_snake(&function.ret_ty, &result);
                self.ins(&format!("ret %T.CList {converted}"));
            }
            Ty::Option(_) => {
                let option_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(&format!("{result} = call {option_ll} {inner}({args_text})"));
                let converted = self.emit_cabi_option_from_snake(&function.ret_ty, &result);
                if native_large_ret {
                    let cabi_ret = cabi_option_llvm(&function.ret_ty);
                    self.ins(&format!("store {cabi_ret} {converted}, ptr %sret"));
                    self.ins("ret void");
                } else {
                    let cabi_ret = cabi_option_llvm(&function.ret_ty);
                    self.ins(&format!("ret {cabi_ret} {converted}"));
                }
            }
            Ty::Result(_, _) => {
                let result_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(&format!("{result} = call {result_ll} {inner}({args_text})"));
                let converted = self.emit_cabi_result_from_snake(&function.ret_ty, &result);
                let cabi_ret = cabi_result_llvm(&function.ret_ty);
                if native_large_ret {
                    self.ins(&format!("store {cabi_ret} {converted}, ptr %sret"));
                    self.ins("ret void");
                } else {
                    self.ins(&format!("ret {cabi_ret} {converted}"));
                }
            }
            _ => unreachable!("resolver restricts export return types"),
        }
        self.code.push_str("}\n");
    }
    fn emit_export_wrapper_rust(&mut self, function: &mir::Function) {
        let mut param_decls = Vec::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            match ty {
                Ty::Int => param_decls.push(format!("i64 %arg{index}")),
                Ty::Bool => param_decls.push(format!("i1 zeroext %arg{index}")),
                Ty::Str => {
                    // Rust `&str` lowers to two arguments (ptr, len).
                    param_decls.push(format!("ptr %argp{index}"));
                    param_decls.push(format!("i64 %argl{index}"));
                }
                _ => unreachable!("resolver restricts Rust ABI export parameter types"),
            }
        }
        let ret_decl = match &function.ret_ty {
            Ty::None => "void".to_string(),
            Ty::Int => "i64".to_string(),
            Ty::Bool => "zeroext i1".to_string(),
            _ => unreachable!("resolver restricts Rust ABI export return types"),
        };
        let _ = writeln!(
            self.code,
            "define {ret_decl} @{}({}) {{",
            function.name,
            param_decls.join(", ")
        );
        self.begin_block("entry");
        let mut call_args = Vec::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            match ty {
                Ty::Int => call_args.push(format!("i64 %arg{index}")),
                Ty::Bool => call_args.push(format!("i1 %arg{index}")),
                Ty::Str => {
                    // Borrowed `&str` becomes a non-owned snake `Str`.
                    let v0 = self.new_temp();
                    self.ins(&format!(
                        "{v0} = insertvalue %T.Str undef, ptr %argp{index}, 0"
                    ));
                    let v1 = self.new_temp();
                    self.ins(&format!(
                        "{v1} = insertvalue %T.Str {v0}, i64 %argl{index}, 1"
                    ));
                    let v2 = self.new_temp();
                    self.ins(&format!("{v2} = insertvalue %T.Str {v1}, i1 false, 2"));
                    call_args.push(format!("%T.Str {v2}"));
                }
                _ => unreachable!("resolver restricts Rust ABI export parameter types"),
            }
        }
        let args_text = call_args.join(", ");
        let inner = format!("@snake_fn_{}", function.name);
        match &function.ret_ty {
            Ty::None => {
                self.ins(&format!("call void {inner}({args_text})"));
                self.ins("ret void");
            }
            Ty::Int => {
                let result = self.new_temp();
                self.ins(&format!("{result} = call i64 {inner}({args_text})"));
                self.ins(&format!("ret i64 {result}"));
            }
            Ty::Bool => {
                let result = self.new_temp();
                self.ins(&format!("{result} = call zeroext i1 {inner}({args_text})"));
                self.ins(&format!("ret i1 {result}"));
            }
            _ => unreachable!("resolver restricts Rust ABI export return types"),
        }
        self.code.push_str("}\n");
    }
    fn emit_stmts(&mut self, stmts: &[Stmt], function: &mir::Function) -> bool {
        for stmt in stmts {
            if self.emit_stmt(stmt, function) {
                return true;
            }
        }
        false
    }
    fn emit_stmt(&mut self, stmt: &Stmt, function: &mir::Function) -> bool {
        match stmt {
            Stmt::Assign { local, value } => {
                self.emit_assign(*local, value, function);
                false
            }
            Stmt::AssignPlace { place, ty, value } => {
                let new_val = self
                    .emit_rvalue(value, function)
                    .expect("place assignment RHS produces a value");
                let ptr = self.emit_place_ptr(place, function);
                if !self.defs.is_copy(ty) {
                    let ll = llvm_ty(ty);
                    let old = self.new_temp();
                    self.ins(&format!("{old} = load {ll}, ptr {ptr}"));
                    self.emit_value_drop(ty, &old);
                }
                let ll = llvm_ty(ty);
                self.ins(&format!("store {ll} {}, ptr {ptr}", new_val.value));
                false
            }
            Stmt::Swap { left, right, ty } => {
                let left_ptr = self.emit_place_ptr(left, function);
                let right_ptr = self.emit_place_ptr(right, function);
                let ll = llvm_ty(ty);
                let left_val = self.new_temp();
                self.ins(&format!("{left_val} = load {ll}, ptr {left_ptr}"));
                let right_val = self.new_temp();
                self.ins(&format!("{right_val} = load {ll}, ptr {right_ptr}"));
                self.ins(&format!("store {ll} {right_val}, ptr {left_ptr}"));
                self.ins(&format!("store {ll} {left_val}, ptr {right_ptr}"));
                false
            }
            Stmt::CompoundAssign {
                place,
                ty,
                op,
                value,
                span,
            } => {
                let rhs = self
                    .emit_rvalue(value, function)
                    .expect("compound assignment RHS produces a value");
                let ptr = self.emit_place_ptr(place, function);
                let ll = llvm_ty(ty);
                let old = self.new_temp();
                self.ins(&format!("{old} = load {ll}, ptr {ptr}"));
                let old_val = Val {
                    ty: ty.clone(),
                    value: old.clone(),
                };
                let new_val = self.emit_binary_vals(*op, &old_val, &rhs, *span, ty);
                if !self.defs.is_copy(ty) {
                    self.emit_value_drop(ty, &old);
                }
                self.ins(&format!("store {ll} {}, ptr {ptr}", new_val.value));
                false
            }
            Stmt::Expr(rv) => {
                let _ = self.emit_rvalue(rv, function);
                false
            }
            Stmt::Drop(id) => {
                self.emit_drop_slot(*id, function);
                false
            }
            Stmt::Return { value, .. } => {
                if let Some(operand) = value {
                    let val = self.emit_operand(operand, function);
                    let ll = llvm_ty(&function.ret_ty);
                    self.ins(&format!("ret {ll} {}", val.value));
                } else {
                    self.ins("ret void");
                }
                true
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond_val = self.emit_operand(cond, function);
                let then_label = self.new_label("if_then");
                let else_label = self.new_label("if_else");
                let merge_label = self.new_label("if_end");
                self.ins(&format!(
                    "br i1 {}, label %{then_label}, label %{else_label}",
                    cond_val.value
                ));
                self.begin_block(&then_label);
                let then_terminated = self.emit_stmts(then_body, function);
                if !then_terminated {
                    self.ins(&format!("br label %{merge_label}"));
                }
                self.begin_block(&else_label);
                let else_terminated = self.emit_stmts(else_body, function);
                if !else_terminated {
                    self.ins(&format!("br label %{merge_label}"));
                }
                if then_terminated && else_terminated {
                    true
                } else {
                    self.begin_block(&merge_label);
                    false
                }
            }
            Stmt::Loop { body } => {
                let start_label = self.new_label("loop_start");
                let end_label = self.new_label("loop_end");
                self.ins(&format!("br label %{start_label}"));
                self.begin_block(&start_label);
                let mut targets = self.loop_stack_snapshot();
                targets.push(LoopTargets {
                    break_label: end_label.clone(),
                    continue_label: start_label.clone(),
                });
                let saved = self.swap_loop_stack(targets);
                let terminated = self.emit_stmts(body, function);
                self.swap_loop_stack(saved);
                if !terminated {
                    self.ins(&format!("br label %{start_label}"));
                }
                self.begin_block(&end_label);
                false
            }
            Stmt::ForRange {
                var,
                start,
                end,
                body,
                loop_id,
            } => {
                let start_val = self.emit_operand(start, function);
                let end_val = self.emit_operand(end, function);
                let var_ty = function.locals[*var as usize].ty.clone();
                let var_ll = llvm_ty(&var_ty);
                self.ins(&format!("store {var_ll} {}, ptr %l{var}", start_val.value));
                self.ins(&format!("store i64 {}, ptr %fl{loop_id}", start_val.value));
                let cond_label = self.new_label("for_cond");
                let body_label = self.new_label("for_body");
                let step_label = self.new_label("for_step");
                let end_label = self.new_label("for_end");
                self.ins(&format!("br label %{cond_label}"));
                self.begin_block(&cond_label);
                let current = self.new_temp();
                self.ins(&format!("{current} = load i64, ptr %fl{loop_id}"));
                let keep = self.new_temp();
                self.ins(&format!(
                    "{keep} = icmp slt i64 {current}, {}",
                    end_val.value
                ));
                self.ins(&format!(
                    "br i1 {keep}, label %{body_label}, label %{end_label}"
                ));
                self.begin_block(&body_label);
                self.ins(&format!("store {var_ll} {current}, ptr %l{var}"));
                let targets = self.loop_stack_snapshot();
                let mut next_targets = targets;
                next_targets.push(LoopTargets {
                    break_label: end_label.clone(),
                    continue_label: step_label.clone(),
                });
                let saved = self.swap_loop_stack(next_targets);
                let terminated = self.emit_stmts(body, function);
                self.swap_loop_stack(saved);
                if !terminated {
                    self.ins(&format!("br label %{step_label}"));
                }
                self.begin_block(&step_label);
                let old = self.new_temp();
                self.ins(&format!("{old} = load i64, ptr %fl{loop_id}"));
                let next = self.new_temp();
                self.ins(&format!("{next} = add i64 {old}, 1"));
                self.ins(&format!("store i64 {next}, ptr %fl{loop_id}"));
                self.ins(&format!("br label %{cond_label}"));
                self.begin_block(&end_label);
                false
            }
            Stmt::ForList {
                var,
                list,
                elem_ty,
                body,
                loop_id,
            } => {
                let list_val = self.emit_load_local(*list, function);
                let list_ll = llvm_ty(&list_val.ty);
                let ptr = self.new_temp();
                self.ins(&format!(
                    "{ptr} = extractvalue {list_ll} {}, 0",
                    list_val.value
                ));
                let len = self.new_temp();
                self.ins(&format!(
                    "{len} = extractvalue {list_ll} {}, 1",
                    list_val.value
                ));
                self.ins(&format!("store i64 0, ptr %fl{loop_id}"));
                let cond_label = self.new_label("forl_cond");
                let body_label = self.new_label("forl_body");
                let step_label = self.new_label("forl_step");
                let end_label = self.new_label("forl_end");
                self.ins(&format!("br label %{cond_label}"));
                self.begin_block(&cond_label);
                let current = self.new_temp();
                self.ins(&format!("{current} = load i64, ptr %fl{loop_id}"));
                let keep = self.new_temp();
                self.ins(&format!("{keep} = icmp slt i64 {current}, {len}"));
                self.ins(&format!(
                    "br i1 {keep}, label %{body_label}, label %{end_label}"
                ));
                self.begin_block(&body_label);
                let elem_ll = llvm_ty(elem_ty);
                let ep = self.new_temp();
                self.ins(&format!(
                    "{ep} = getelementptr {elem_ll}, ptr {ptr}, i64 {current}"
                ));
                let elem = self.new_temp();
                self.ins(&format!("{elem} = load {elem_ll}, ptr {ep}"));
                let var_ll = llvm_ty(&function.locals[*var as usize].ty);
                self.ins(&format!("store {var_ll} {elem}, ptr %l{var}"));
                let targets = self.loop_stack_snapshot();
                let mut next_targets = targets;
                next_targets.push(LoopTargets {
                    break_label: end_label.clone(),
                    continue_label: step_label.clone(),
                });
                let saved = self.swap_loop_stack(next_targets);
                let terminated = self.emit_stmts(body, function);
                self.swap_loop_stack(saved);
                if !terminated {
                    self.ins(&format!("br label %{step_label}"));
                }
                self.begin_block(&step_label);
                let old = self.new_temp();
                self.ins(&format!("{old} = load i64, ptr %fl{loop_id}"));
                let next = self.new_temp();
                self.ins(&format!("{next} = add i64 {old}, 1"));
                self.ins(&format!("store i64 {next}, ptr %fl{loop_id}"));
                self.ins(&format!("br label %{cond_label}"));
                self.begin_block(&end_label);
                false
            }
            Stmt::Match {
                scrutinee,
                ty,
                arms,
                ..
            } => self.emit_match(*scrutinee, ty, arms, function),
            Stmt::Break(_) => {
                let target = self
                    .loop_targets()
                    .map(|t| t.break_label.clone())
                    .expect("resolver guarantees break inside a loop");
                self.ins(&format!("br label %{target}"));
                true
            }
            Stmt::Continue(_) => {
                let target = self
                    .loop_targets()
                    .map(|t| t.continue_label.clone())
                    .expect("resolver guarantees continue inside a loop");
                self.ins(&format!("br label %{target}"));
                true
            }
            Stmt::Check(check) => {
                let cond = self.emit_operand(&check.cond, function);
                let ok_label = self.new_label("check_ok");
                let fail_label = self.new_label("check_fail");
                self.ins(&format!(
                    "br i1 {}, label %{ok_label}, label %{fail_label}",
                    cond.value
                ));
                self.begin_block(&fail_label);
                let message = check_message(
                    self.program.source_for(check.span),
                    check.span,
                    check.kind,
                    &check.function,
                    &check.clause,
                );
                let len = message.len();
                let index = self.intern_trap(&message);
                self.ins(&format!(
                    "call void @snake_abort(ptr @.trap.{index}, i64 {len})"
                ));
                self.ins("unreachable");
                self.begin_block(&ok_label);
                false
            }
        }
    }

    // Loop target tracking without adding a field to Codegen: store in a
    // thread-local-free way by keeping a parallel vector is simpler; instead
    // we use a dedicated field below via helper accessors. To keep the struct
    // definition minimal, these methods are backed by `loop_targets_stack`.
    fn loop_stack_snapshot(&self) -> Vec<LoopTargets> {
        self.loops.borrow().clone()
    }
    fn swap_loop_stack(&self, targets: Vec<LoopTargets>) -> Vec<LoopTargets> {
        let mut loops = self.loops.borrow_mut();
        std::mem::replace(&mut *loops, targets)
    }
    fn loop_targets(&self) -> Option<LoopTargets> {
        self.loops.borrow().last().cloned()
    }

    fn emit_assign(&mut self, local_id: LocalId, rv: &RValue, function: &mir::Function) {
        let local = function.locals[local_id as usize].clone();
        let value = self
            .emit_rvalue(rv, function)
            .expect("assignment RHS produces a value");
        let ll = llvm_ty(&local.ty);
        if local.kind.is_ref() {
            let ptr = self.new_temp();
            self.ins(&format!("{ptr} = load ptr, ptr %l{local_id}"));
            if !self.defs.is_copy(&local.ty) {
                let old = self.new_temp();
                self.ins(&format!("{old} = load {ll}, ptr {ptr}"));
                self.emit_value_drop(&local.ty, &old);
            }
            self.ins(&format!("store {ll} {}, ptr {ptr}", value.value));
        } else if self.defs.is_copy(&local.ty) {
            self.ins(&format!("store {ll} {}, ptr %l{local_id}", value.value));
        } else {
            self.emit_drop_slot(local_id, function);
            self.ins(&format!("store {ll} {}, ptr %l{local_id}", value.value));
            self.ins(&format!("store i1 true, ptr %d{local_id}"));
        }
    }

    fn emit_rvalue(&mut self, rv: &RValue, function: &mir::Function) -> Option<Val> {
        match rv {
            RValue::Copy(operand) => Some(self.emit_operand(operand, function)),
            RValue::StrLit(value) => Some(self.emit_str_lit(value)),
            RValue::MoveLocal(id) => Some(self.emit_owned_val(&OwnedVal::Local(*id), function)),
            RValue::Clone { place, ty } => {
                let value = self.emit_place(place, function);
                let cloned = self.emit_cloned_value(ty, &value.value);
                Some(Val {
                    ty: ty.clone(),
                    value: cloned,
                })
            }
            RValue::Unary { op, operand, span } => {
                let inner = self.emit_operand(operand, function);
                match op {
                    UnaryOp::Not => {
                        let temp = self.new_temp();
                        self.ins(&format!("{temp} = xor i1 {}, true", inner.value));
                        Some(Val {
                            ty: Ty::Bool,
                            value: temp,
                        })
                    }
                    UnaryOp::Neg => Some(self.emit_checked_arith(
                        "ssub",
                        &Val {
                            ty: Ty::Int,
                            value: "0".to_string(),
                        },
                        &inner,
                        TrapKind::OverflowNeg,
                        *span,
                    )),
                }
            }
            RValue::Binary {
                op,
                lhs,
                rhs,
                span,
                ty,
            } => Some(self.emit_binary(*op, lhs, rhs, *span, ty, function)),
            RValue::Call {
                callee,
                args,
                ret_ty,
            } => self.emit_call(callee, args, ret_ty, function),
            RValue::Print { arg } => {
                let arg_ty = self.operand_ty(arg, function);
                let value = self.emit_operand(arg, function);
                match arg_ty {
                    Ty::Str => {
                        let ptr = self.new_temp();
                        self.ins(&format!("{ptr} = extractvalue %T.Str {}, 0", value.value));
                        let len = self.new_temp();
                        self.ins(&format!("{len} = extractvalue %T.Str {}, 1", value.value));
                        self.ins(&format!("call void @snake_print(ptr {ptr}, i64 {len})"));
                    }
                    Ty::Int => {
                        self.ins(&format!("call void @snake_print_int(i64 {})", value.value));
                    }
                    Ty::Bool => {
                        let byte = self.new_temp();
                        self.ins(&format!("{byte} = zext i1 {} to i8", value.value));
                        self.ins(&format!("call void @snake_print_bool(i8 {byte})"));
                    }
                    _ => unreachable!("resolver restricts print argument types"),
                }
                None
            }
            RValue::Len { operand } => {
                let ty = self.operand_ty(operand, function);
                let value = self.emit_operand(operand, function);
                let ll = llvm_ty(&ty);
                let temp = self.new_temp();
                self.ins(&format!("{temp} = extractvalue {ll} {}, 1", value.value));
                Some(Val {
                    ty: Ty::Int,
                    value: temp,
                })
            }
            RValue::ListLit { elem_ty, elems } => {
                Some(self.emit_list_lit(elem_ty, elems, function))
            }
            RValue::StructLit {
                struct_name,
                fields,
            } => Some(self.emit_struct_lit(struct_name, fields, function)),
            RValue::EnumLit {
                ty,
                variant,
                fields,
            } => Some(self.emit_enum_lit(ty, *variant, fields, function)),
            RValue::Field { base, field, ty } => {
                let base_val = self.emit_place(base, function);
                let ll = llvm_ty(&base_val.ty);
                let temp = self.new_temp();
                self.ins(&format!(
                    "{temp} = extractvalue {ll} {}, {field}",
                    base_val.value
                ));
                Some(Val {
                    ty: ty.clone(),
                    value: temp,
                })
            }
            RValue::Index {
                base,
                index,
                elem_ty,
                span,
            } => {
                let base_val = self.emit_place(base, function);
                Some(self.emit_index_load(base_val, index, elem_ty, *span, function))
            }
        }
    }

    fn emit_binary(
        &mut self,
        op: BinOp,
        lhs: &Operand,
        rhs: &Operand,
        span: Span,
        ty: &Ty,
        function: &mir::Function,
    ) -> Val {
        let lhs_val = self.emit_operand(lhs, function);
        let rhs_val = self.emit_operand(rhs, function);
        self.emit_binary_vals(op, &lhs_val, &rhs_val, span, ty)
    }

    fn emit_binary_vals(
        &mut self,
        op: BinOp,
        lhs_val: &Val,
        rhs_val: &Val,
        span: Span,
        ty: &Ty,
    ) -> Val {
        match op {
            BinOp::Add => {
                if *ty == Ty::Str {
                    self.emit_str_concat(lhs_val, rhs_val)
                } else {
                    self.emit_checked_arith("sadd", lhs_val, rhs_val, TrapKind::OverflowAdd, span)
                }
            }
            BinOp::Sub | BinOp::Mul => {
                let (intrinsic, kind) = if op == BinOp::Sub {
                    ("ssub", TrapKind::OverflowSub)
                } else {
                    ("smul", TrapKind::OverflowMul)
                };
                self.emit_checked_arith(intrinsic, lhs_val, rhs_val, kind, span)
            }
            BinOp::Div | BinOp::Mod => self.emit_div_mod(op == BinOp::Mod, lhs_val, rhs_val, span),
            BinOp::Eq | BinOp::Ne => self.emit_equality(op == BinOp::Ne, lhs_val, rhs_val),
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                let predicate = match op {
                    BinOp::Lt => "slt",
                    BinOp::Le => "sle",
                    BinOp::Gt => "sgt",
                    BinOp::Ge => "sge",
                    _ => unreachable!(),
                };
                let temp = self.new_temp();
                self.ins(&format!(
                    "{temp} = icmp {predicate} i64 {}, {}",
                    lhs_val.value, rhs_val.value
                ));
                Val {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
            BinOp::And | BinOp::Or => unreachable!("short-circuit operators are lowered"),
        }
    }

    fn emit_checked_arith(
        &mut self,
        intrinsic: &str,
        lhs: &Val,
        rhs: &Val,
        kind: TrapKind,
        span: Span,
    ) -> Val {
        let lhs_ll = llvm_ty(&lhs.ty);
        let rhs_ll = llvm_ty(&rhs.ty);
        let pair = self.new_temp();
        self.ins(&format!(
            "{pair} = call {{ i64, i1 }} @llvm.{intrinsic}.with.overflow.i64({lhs_ll} {}, {rhs_ll} {})",
            lhs.value, rhs.value
        ));
        let value = self.new_temp();
        self.ins(&format!("{value} = extractvalue {{ i64, i1 }} {pair}, 0"));
        let overflow = self.new_temp();
        self.ins(&format!(
            "{overflow} = extractvalue {{ i64, i1 }} {pair}, 1"
        ));
        let trap_label = self.new_label("trap");
        let ok_label = self.new_label("ok");
        self.ins(&format!(
            "br i1 {overflow}, label %{trap_label}, label %{ok_label}"
        ));
        self.begin_block(&trap_label);
        self.emit_trap(kind, span);
        self.ins("unreachable");
        self.begin_block(&ok_label);
        Val { ty: Ty::Int, value }
    }

    fn emit_div_mod(&mut self, is_mod: bool, lhs: &Val, rhs: &Val, span: Span) -> Val {
        let (zero_kind, overflow_kind, instruction) = if is_mod {
            (TrapKind::RemByZero, TrapKind::OverflowRem, "srem")
        } else {
            (TrapKind::DivByZero, TrapKind::OverflowDiv, "sdiv")
        };
        let is_zero = self.new_temp();
        self.ins(&format!("{is_zero} = icmp eq i64 {}, 0", rhs.value));
        let zero_label = self.new_label("zero");
        let check_label = self.new_label("div_check");
        self.ins(&format!(
            "br i1 {is_zero}, label %{zero_label}, label %{check_label}"
        ));
        self.begin_block(&zero_label);
        self.emit_trap(zero_kind, span);
        self.ins("unreachable");
        self.begin_block(&check_label);
        let lhs_is_min = self.new_temp();
        self.ins(&format!(
            "{lhs_is_min} = icmp eq i64 {}, {INT64_MIN}",
            lhs.value
        ));
        let rhs_is_neg_one = self.new_temp();
        self.ins(&format!("{rhs_is_neg_one} = icmp eq i64 {}, -1", rhs.value));
        let is_overflow = self.new_temp();
        self.ins(&format!(
            "{is_overflow} = and i1 {lhs_is_min}, {rhs_is_neg_one}"
        ));
        let overflow_label = self.new_label("div_overflow");
        let calc_label = self.new_label("div_calc");
        self.ins(&format!(
            "br i1 {is_overflow}, label %{overflow_label}, label %{calc_label}"
        ));
        self.begin_block(&overflow_label);
        self.emit_trap(overflow_kind, span);
        self.ins("unreachable");
        self.begin_block(&calc_label);
        let result = self.new_temp();
        self.ins(&format!(
            "{result} = {instruction} i64 {}, {}",
            lhs.value, rhs.value
        ));
        Val {
            ty: Ty::Int,
            value: result,
        }
    }

    fn emit_equality(&mut self, negate: bool, lhs: &Val, rhs: &Val) -> Val {
        match lhs.ty {
            Ty::Int => {
                let temp = self.new_temp();
                let predicate = if negate { "ne" } else { "eq" };
                self.ins(&format!(
                    "{temp} = icmp {predicate} i64 {}, {}",
                    lhs.value, rhs.value
                ));
                Val {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
            Ty::Bool => {
                let temp = self.new_temp();
                let predicate = if negate { "ne" } else { "eq" };
                self.ins(&format!(
                    "{temp} = icmp {predicate} i1 {}, {}",
                    lhs.value, rhs.value
                ));
                Val {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
            Ty::Str => {
                let lptr = self.new_temp();
                self.ins(&format!("{lptr} = extractvalue %T.Str {}, 0", lhs.value));
                let llen = self.new_temp();
                self.ins(&format!("{llen} = extractvalue %T.Str {}, 1", lhs.value));
                let rptr = self.new_temp();
                self.ins(&format!("{rptr} = extractvalue %T.Str {}, 0", rhs.value));
                let rlen = self.new_temp();
                self.ins(&format!("{rlen} = extractvalue %T.Str {}, 1", rhs.value));
                let eq = self.new_temp();
                self.ins(&format!(
                    "{eq} = call i8 @snake_str_eq(ptr {lptr}, i64 {llen}, ptr {rptr}, i64 {rlen})"
                ));
                let result = self.new_temp();
                let predicate = if negate { "eq" } else { "ne" };
                self.ins(&format!("{result} = icmp {predicate} i8 {eq}, 0"));
                Val {
                    ty: Ty::Bool,
                    value: result,
                }
            }
            _ => unreachable!("resolver restricts equality operands"),
        }
    }

    fn emit_str_concat(&mut self, lhs: &Val, rhs: &Val) -> Val {
        let lptr = self.new_temp();
        self.ins(&format!("{lptr} = extractvalue %T.Str {}, 0", lhs.value));
        let llen = self.new_temp();
        self.ins(&format!("{llen} = extractvalue %T.Str {}, 1", lhs.value));
        let rptr = self.new_temp();
        self.ins(&format!("{rptr} = extractvalue %T.Str {}, 0", rhs.value));
        let rlen = self.new_temp();
        self.ins(&format!("{rlen} = extractvalue %T.Str {}, 1", rhs.value));
        let total = self.new_temp();
        self.ins(&format!("{total} = add i64 {llen}, {rlen}"));
        let bytes = self.new_temp();
        self.ins(&format!(
            "{bytes} = call ptr @snake_str_concat(ptr {lptr}, i64 {llen}, ptr {rptr}, i64 {rlen})"
        ));
        let s0 = self.new_temp();
        self.ins(&format!("{s0} = insertvalue %T.Str undef, ptr {bytes}, 0"));
        let s1 = self.new_temp();
        self.ins(&format!("{s1} = insertvalue %T.Str {s0}, i64 {total}, 1"));
        let s2 = self.new_temp();
        self.ins(&format!("{s2} = insertvalue %T.Str {s1}, i1 true, 2"));
        Val {
            ty: Ty::Str,
            value: s2,
        }
    }

    fn emit_list_lit(&mut self, elem_ty: &Ty, elems: &[Init], function: &mir::Function) -> Val {
        let elem_ll = llvm_ty(elem_ty);
        let len = elems.len();
        let sz_ptr = self.new_temp();
        self.ins(&format!(
            "{sz_ptr} = getelementptr {elem_ll}, ptr null, i64 {len}"
        ));
        let sz = self.new_temp();
        self.ins(&format!("{sz} = ptrtoint ptr {sz_ptr} to i64"));
        let base = self.new_temp();
        self.ins(&format!("{base} = call ptr @snake_alloc(i64 {sz})"));
        for (index, init) in elems.iter().enumerate() {
            let value = self.emit_init(init, elem_ty, function);
            let ep = self.new_temp();
            self.ins(&format!(
                "{ep} = getelementptr {elem_ll}, ptr {base}, i64 {index}"
            ));
            self.ins(&format!("store {elem_ll} {}, ptr {ep}", value.value));
        }
        let list_ty = Ty::List(Box::new(elem_ty.clone()));
        let list_ll = llvm_ty(&list_ty);
        let l0 = self.new_temp();
        self.ins(&format!(
            "{l0} = insertvalue {list_ll} undef, ptr {base}, 0"
        ));
        let l1 = self.new_temp();
        self.ins(&format!("{l1} = insertvalue {list_ll} {l0}, i64 {len}, 1"));
        Val {
            ty: list_ty,
            value: l1,
        }
    }

    fn emit_struct_lit(
        &mut self,
        struct_name: &str,
        fields: &[Init],
        function: &mir::Function,
    ) -> Val {
        let defs = self.defs;
        let field_tys: Vec<Ty> = defs
            .struct_def(struct_name)
            .map(|d| d.fields.iter().map(|f| f.ty.clone()).collect())
            .unwrap_or_default();
        let ty = Ty::Struct(struct_name.to_string());
        let ll = llvm_ty(&ty);
        let mut current: Option<String> = None;
        for (index, (init, field_ty)) in fields.iter().zip(field_tys.iter()).enumerate() {
            let value = self.emit_init(init, field_ty, function);
            let field_ll = llvm_ty(field_ty);
            let next = self.new_temp();
            match &current {
                None => self.ins(&format!(
                    "{next} = insertvalue {ll} undef, {field_ll} {}, {index}",
                    value.value
                )),
                Some(prev) => self.ins(&format!(
                    "{next} = insertvalue {ll} {prev}, {field_ll} {}, {index}",
                    value.value
                )),
            }
            current = Some(next);
        }
        Val {
            ty,
            value: current.unwrap_or_else(|| "undef".to_string()),
        }
    }

    fn emit_enum_lit(
        &mut self,
        ty: &Ty,
        variant: u32,
        fields: &[Init],
        function: &mir::Function,
    ) -> Val {
        let defs = self.defs;
        let variants = defs.variants(ty).unwrap_or_default();
        let field_tys: Vec<Ty> = variants
            .get(variant as usize)
            .map(|v| v.1.clone())
            .unwrap_or_default();
        let key = ty_key(ty);
        let payload_ll = format!("%T.P_{key}_{variant}");
        let ll = llvm_ty(ty);
        let mut payload_current: Option<String> = None;
        for (index, (init, field_ty)) in fields.iter().zip(field_tys.iter()).enumerate() {
            let value = self.emit_init(init, field_ty, function);
            let field_ll = llvm_ty(field_ty);
            let next = self.new_temp();
            match &payload_current {
                None => self.ins(&format!(
                    "{next} = insertvalue {payload_ll} undef, {field_ll} {}, {index}",
                    value.value
                )),
                Some(prev) => self.ins(&format!(
                    "{next} = insertvalue {payload_ll} {prev}, {field_ll} {}, {index}",
                    value.value
                )),
            }
            payload_current = Some(next);
        }
        let e0 = self.new_temp();
        self.ins(&format!("{e0} = insertvalue {ll} undef, i64 {variant}, 0"));
        let result = if let Some(payload) = payload_current {
            let e1 = self.new_temp();
            self.ins(&format!(
                "{e1} = insertvalue {ll} {e0}, {payload_ll} {payload}, {}",
                variant + 1
            ));
            e1
        } else {
            e0
        };
        Val {
            ty: ty.clone(),
            value: result,
        }
    }

    fn emit_index_load(
        &mut self,
        base_val: Val,
        index: &Operand,
        elem_ty: &Ty,
        span: Span,
        function: &mir::Function,
    ) -> Val {
        let base_ll = llvm_ty(&base_val.ty);
        let ptr = self.new_temp();
        self.ins(&format!(
            "{ptr} = extractvalue {base_ll} {}, 0",
            base_val.value
        ));
        let len = self.new_temp();
        self.ins(&format!(
            "{len} = extractvalue {base_ll} {}, 1",
            base_val.value
        ));
        let idx_val = self.emit_operand(index, function);
        let idx = idx_val.value;
        let ok = self.new_temp();
        self.ins(&format!("{ok} = icmp ult i64 {idx}, {len}"));
        let trap_label = self.new_label("bounds_trap");
        let ok_label = self.new_label("bounds_ok");
        self.ins(&format!(
            "br i1 {ok}, label %{ok_label}, label %{trap_label}"
        ));
        self.begin_block(&trap_label);
        self.emit_trap(TrapKind::IndexOutOfBounds, span);
        self.ins("unreachable");
        self.begin_block(&ok_label);
        let elem_ll = llvm_ty(elem_ty);
        let ep = self.new_temp();
        self.ins(&format!(
            "{ep} = getelementptr {elem_ll}, ptr {ptr}, i64 {idx}"
        ));
        let loaded = self.new_temp();
        self.ins(&format!("{loaded} = load {elem_ll}, ptr {ep}"));
        Val {
            ty: elem_ty.clone(),
            value: loaded,
        }
    }

    fn emit_place_ptr(&mut self, place: &Place, function: &mir::Function) -> String {
        match place {
            Place::Local(id) => self.emit_ref_ptr(*id, function),
            Place::Field {
                base,
                base_ty,
                field,
            } => {
                let base_ptr = self.emit_place_ptr(base, function);
                let base_ll = llvm_ty(base_ty);
                let ptr = self.new_temp();
                self.ins(&format!(
                    "{ptr} = getelementptr {base_ll}, ptr {base_ptr}, i32 0, i32 {field}"
                ));
                ptr
            }
            Place::Index {
                base,
                base_ty,
                index,
                elem_ty,
                span,
            } => {
                let base_ptr = self.emit_place_ptr(base, function);
                let base_ll = llvm_ty(base_ty);
                let list_val = self.new_temp();
                self.ins(&format!("{list_val} = load {base_ll}, ptr {base_ptr}"));
                let data = self.new_temp();
                self.ins(&format!("{data} = extractvalue {base_ll} {list_val}, 0"));
                let len = self.new_temp();
                self.ins(&format!("{len} = extractvalue {base_ll} {list_val}, 1"));
                let idx_val = self.emit_operand(index, function);
                let idx = idx_val.value;
                let ok = self.new_temp();
                self.ins(&format!("{ok} = icmp ult i64 {idx}, {len}"));
                let trap_label = self.new_label("bounds_trap");
                let ok_label = self.new_label("bounds_ok");
                self.ins(&format!(
                    "br i1 {ok}, label %{ok_label}, label %{trap_label}"
                ));
                self.begin_block(&trap_label);
                self.emit_trap(TrapKind::IndexOutOfBounds, *span);
                self.ins("unreachable");
                self.begin_block(&ok_label);
                let elem_ll = llvm_ty(elem_ty);
                let ep = self.new_temp();
                self.ins(&format!(
                    "{ep} = getelementptr {elem_ll}, ptr {data}, i64 {idx}"
                ));
                ep
            }
        }
    }

    fn emit_place(&mut self, place: &Place, function: &mir::Function) -> Val {
        match place {
            Place::Local(id) => self.emit_load_local(*id, function),
            Place::Field {
                base,
                base_ty,
                field,
            } => {
                let base_val = self.emit_place(base, function);
                let base_ll = llvm_ty(base_ty);
                let field_ty = match base_ty {
                    Ty::Struct(name) => self
                        .defs
                        .struct_def(name)
                        .and_then(|d| d.fields.get(*field))
                        .map(|f| f.ty.clone())
                        .unwrap_or(Ty::Int),
                    _ => Ty::Int,
                };
                let temp = self.new_temp();
                self.ins(&format!(
                    "{temp} = extractvalue {base_ll} {}, {field}",
                    base_val.value
                ));
                Val {
                    ty: field_ty,
                    value: temp,
                }
            }
            Place::Index {
                base,
                base_ty,
                index,
                elem_ty,
                span,
            } => {
                let base_val = self.emit_place(base, function);
                let mut adjusted = base_val;
                adjusted.ty = base_ty.clone();
                self.emit_index_load(adjusted, index, elem_ty, *span, function)
            }
        }
    }

    fn emit_call(
        &mut self,
        callee: &Callee,
        args: &[CallArg],
        ret_ty: &Ty,
        function: &mir::Function,
    ) -> Option<Val> {
        match callee {
            Callee::Print | Callee::Len => {
                // These are lowered to RValue::Print/Len directly; keep a
                // defensive fallback.
                let _ = ret_ty;
                let _ = args;
                None
            }
            Callee::Function(function_id) => {
                let callee_fn = &self.program.functions[*function_id as usize];
                let callee_name = callee_fn.name.clone();
                let params: Vec<(Ty, LocalKind)> = callee_fn
                    .params
                    .iter()
                    .map(|param| {
                        let local = &callee_fn.locals[*param as usize];
                        (local.ty.clone(), local.kind)
                    })
                    .collect();
                let mut arg_texts = Vec::new();
                for (arg, (param_ty, param_kind)) in args.iter().zip(params.iter()) {
                    if param_kind.is_ref() {
                        if let CallArg::Ref { local, .. } = arg {
                            let ptr = self.emit_ref_ptr(*local, function);
                            arg_texts.push(format!("ptr {ptr}"));
                        }
                    } else {
                        let value = match arg {
                            CallArg::Value(operand) => self.emit_operand(operand, function),
                            CallArg::Owned(owned) => {
                                let val = self.emit_owned_val(owned, function);
                                Val {
                                    ty: param_ty.clone(),
                                    value: val.value,
                                }
                            }
                            CallArg::Ref { local, .. } => {
                                let val = self.emit_load_local(*local, function);
                                Val {
                                    ty: param_ty.clone(),
                                    value: val.value,
                                }
                            }
                        };
                        let ll = llvm_ty(param_ty);
                        arg_texts.push(format!("{ll} {}", value.value));
                    }
                }
                let args_text = arg_texts.join(", ");
                if *ret_ty == Ty::None {
                    self.ins(&format!("call void @snake_fn_{callee_name}({args_text})"));
                    None
                } else {
                    let ll = llvm_ty(ret_ty);
                    let temp = self.new_temp();
                    self.ins(&format!(
                        "{temp} = call {ll} @snake_fn_{callee_name}({args_text})"
                    ));
                    Some(Val {
                        ty: ret_ty.clone(),
                        value: temp,
                    })
                }
            }
            Callee::Extern(extern_id) => {
                let extern_fn = &self.program.externs[*extern_id as usize];
                let extern_name = extern_fn.name.clone();
                let abi = extern_fn.abi.clone();
                let param_tys = extern_fn.params.clone();
                let ret_ty = extern_fn.ret_ty.clone();
                let ret_ll = extern_ret_llvm(&ret_ty);
                let native_large_ret = self.target == Target::Native
                    && abi == "C"
                    && cabi_large_value_llvm(&ret_ty).is_some();
                let sret_slot = if native_large_ret {
                    Some(self.next_cabi_slot())
                } else {
                    None
                };
                let mut arg_texts = Vec::new();
                if let Some(slot) = &sret_slot {
                    arg_texts.push(format!("ptr sret({ret_ll}) align 8 {slot}"));
                }
                for (arg, param_ty) in args.iter().zip(param_tys.iter()) {
                    let value = match arg {
                        CallArg::Value(operand) => self.emit_operand(operand, function),
                        CallArg::Owned(owned) => {
                            let val = self.emit_owned_val(owned, function);
                            Val {
                                ty: param_ty.clone(),
                                value: val.value,
                            }
                        }
                        CallArg::Ref { local, .. } => {
                            let val = self.emit_load_local(*local, function);
                            Val {
                                ty: param_ty.clone(),
                                value: val.value,
                            }
                        }
                    };
                    match param_ty {
                        Ty::Int => arg_texts.push(format!("i64 {}", value.value)),
                        Ty::Bool => arg_texts.push(format!("i1 zeroext {}", value.value)),
                        Ty::Str => {
                            let ptr = self.new_temp();
                            self.ins(&format!("{ptr} = extractvalue %T.Str {}, 0", value.value));
                            let len = self.new_temp();
                            self.ins(&format!("{len} = extractvalue %T.Str {}, 1", value.value));
                            if abi == "Rust" {
                                arg_texts.push(format!("ptr {ptr}"));
                                arg_texts.push(format!("i64 {len}"));
                            } else {
                                let view0 = self.new_temp();
                                self.ins(&format!(
                                    "{view0} = insertvalue %T.CStr undef, ptr {ptr}, 0"
                                ));
                                let view1 = self.new_temp();
                                self.ins(&format!(
                                    "{view1} = insertvalue %T.CStr {view0}, i64 {len}, 1"
                                ));
                                arg_texts.push(format!("%T.CStr {view1}"));
                            }
                        }
                        Ty::List(_) => {
                            // C-ABI list arguments transfer ownership (D036);
                            // lowering already cleared the drop flag.
                            // `List[Str]` is converted to owned CStr elements
                            // and its internal element array is released
                            // (D095).
                            let converted = self.emit_cabi_list_from_snake(param_ty, &value.value);
                            arg_texts.push(format!("%T.CList {converted}"));
                        }
                        Ty::Option(_) => {
                            let converted =
                                self.emit_cabi_option_from_snake(param_ty, &value.value);
                            if self.target == Target::Native && is_c_abi_large_option_type(param_ty)
                            {
                                let slot = self.next_cabi_slot();
                                let cabi_param = cabi_option_llvm(param_ty);
                                self.ins(&format!("store {cabi_param} {converted}, ptr {slot}"));
                                arg_texts.push(format!("ptr byval({cabi_param}) align 8 {slot}"));
                            } else {
                                let cabi_param = cabi_option_llvm(param_ty);
                                arg_texts.push(format!("{cabi_param} {converted}"));
                            }
                        }
                        Ty::Result(_, _) => {
                            let converted =
                                self.emit_cabi_result_from_snake(param_ty, &value.value);
                            if self.target == Target::Native && is_c_abi_large_result_type(param_ty)
                            {
                                let slot = self.next_cabi_slot();
                                let cabi_param = cabi_result_llvm(param_ty);
                                self.ins(&format!("store {cabi_param} {converted}, ptr {slot}"));
                                arg_texts.push(format!("ptr byval({cabi_param}) align 8 {slot}"));
                            } else {
                                let cabi_param = cabi_result_llvm(param_ty);
                                arg_texts.push(format!("{cabi_param} {converted}"));
                            }
                        }
                        _ => unreachable!("resolver restricts extern parameter types"),
                    }
                }
                let args_text = arg_texts.join(", ");
                match &ret_ty {
                    Ty::None => {
                        self.ins(&format!("call void @{extern_name}({args_text})"));
                        None
                    }
                    Ty::Int | Ty::Bool => {
                        let temp = self.new_temp();
                        self.ins(&format!(
                            "{temp} = call {ret_ll} @{extern_name}({args_text})"
                        ));
                        Some(Val {
                            ty: ret_ty.clone(),
                            value: temp,
                        })
                    }
                    Ty::Str if abi == "Rust" => {
                        unreachable!("resolver rejects owned Str returns for Rust ABI")
                    }
                    Ty::Str => {
                        // Extern-returned strings are owned by snake. The Rust
                        // bridge must allocate them through `snake_alloc`.
                        let raw = self.new_temp();
                        self.ins(&format!("{raw} = call %T.CStr @{extern_name}({args_text})"));
                        let ptr = self.new_temp();
                        self.ins(&format!("{ptr} = extractvalue %T.CStr {raw}, 0"));
                        let len = self.new_temp();
                        self.ins(&format!("{len} = extractvalue %T.CStr {raw}, 1"));
                        let value0 = self.new_temp();
                        self.ins(&format!(
                            "{value0} = insertvalue %T.Str undef, ptr {ptr}, 0"
                        ));
                        let value1 = self.new_temp();
                        self.ins(&format!(
                            "{value1} = insertvalue %T.Str {value0}, i64 {len}, 1"
                        ));
                        let value2 = self.new_temp();
                        self.ins(&format!(
                            "{value2} = insertvalue %T.Str {value1}, i1 true, 2"
                        ));
                        Some(Val {
                            ty: Ty::Str,
                            value: value2,
                        })
                    }
                    Ty::List(_) => {
                        // Extern-returned lists are caller-owned buffers that
                        // the bridge allocated through `snake_alloc` (D036).
                        // `List[Str]` moves each CStr buffer into owned internal
                        // elements and releases the C element array (D095).
                        let raw = self.new_temp();
                        self.ins(&format!(
                            "{raw} = call %T.CList @{extern_name}({args_text})"
                        ));
                        let value = self.emit_snake_list_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Option(_) => {
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(&format!("call void @{extern_name}({args_text})"));
                            let loaded = self.new_temp();
                            self.ins(&format!("{loaded} = load {ret_ll}, ptr {slot}"));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(&format!(
                                "{raw} = call {ret_ll} @{extern_name}({args_text})"
                            ));
                            raw
                        };
                        let value = self.emit_snake_option_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Result(_, _) => {
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(&format!("call void @{extern_name}({args_text})"));
                            let loaded = self.new_temp();
                            self.ins(&format!("{loaded} = load {ret_ll}, ptr {slot}"));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(&format!(
                                "{raw} = call {ret_ll} @{extern_name}({args_text})"
                            ));
                            raw
                        };
                        let value = self.emit_snake_result_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    _ => unreachable!("resolver restricts extern return types"),
                }
            }
        }
    }

    fn emit_match(
        &mut self,
        scrutinee: LocalId,
        ty: &Ty,
        arms: &[Arm],
        function: &mir::Function,
    ) -> bool {
        let scrutinee_val = self.emit_load_local(scrutinee, function);
        let ll = llvm_ty(ty);
        let tag = self.new_temp();
        self.ins(&format!(
            "{tag} = extractvalue {ll} {}, 0",
            scrutinee_val.value
        ));
        let variants = self.defs.variants(ty).unwrap_or_default();
        let merge_label = self.new_label("match_end");
        let last = arms.len().saturating_sub(1);
        let mut any_fallthrough = false;
        for (index, arm) in arms.iter().enumerate() {
            let arm_label = self.new_label("match_arm");
            if index < last {
                let cmp = self.new_temp();
                self.ins(&format!("{cmp} = icmp eq i64 {tag}, {}", arm.variant));
                let next_label = self.new_label("match_next");
                self.ins(&format!(
                    "br i1 {cmp}, label %{arm_label}, label %{next_label}"
                ));
                self.begin_block(&arm_label);
                self.emit_arm_bindings(
                    &scrutinee_val,
                    ty,
                    &ll,
                    arm,
                    variants.get(arm.variant as usize).map(|v| &v.1),
                    function,
                );
                let terminated = self.emit_stmts(&arm.body, function);
                if !terminated {
                    any_fallthrough = true;
                    self.ins(&format!("br label %{merge_label}"));
                }
                self.begin_block(&next_label);
            } else {
                self.ins(&format!("br label %{arm_label}"));
                self.begin_block(&arm_label);
                self.emit_arm_bindings(
                    &scrutinee_val,
                    ty,
                    &ll,
                    arm,
                    variants.get(arm.variant as usize).map(|v| &v.1),
                    function,
                );
                let terminated = self.emit_stmts(&arm.body, function);
                if !terminated {
                    any_fallthrough = true;
                    self.ins(&format!("br label %{merge_label}"));
                }
            }
        }
        if any_fallthrough {
            self.begin_block(&merge_label);
            false
        } else {
            true
        }
    }

    fn emit_arm_bindings(
        &mut self,
        scrutinee_val: &Val,
        ty: &Ty,
        ll: &str,
        arm: &Arm,
        variant_fields: Option<&Vec<Ty>>,
        function: &mir::Function,
    ) {
        let fields = variant_fields.cloned().unwrap_or_default();
        let key = ty_key(ty);
        let payload_ll = format!("%T.P_{key}_{}", arm.variant);
        if fields.is_empty() {
            return;
        }
        let payload = self.new_temp();
        self.ins(&format!(
            "{payload} = extractvalue {ll} {}, {}",
            scrutinee_val.value,
            arm.variant + 1
        ));
        for (index, binding) in arm.bindings.iter().enumerate() {
            let field_ty = fields.get(index).cloned().unwrap_or(Ty::Int);
            let field_ll = llvm_ty(&field_ty);
            let fv = self.new_temp();
            self.ins(&format!(
                "{fv} = extractvalue {payload_ll} {payload}, {index}"
            ));
            self.ins(&format!("store {field_ll} {fv}, ptr %l{binding}"));
            if !self.defs.is_copy(&field_ty) {
                self.ins(&format!("store i1 true, ptr %d{binding}"));
            }
        }
        let _ = function;
    }
}

// Track active loop targets inside Codegen via a RefCell-free approach: since
// Codegen is not Send/Sync bound and loop state is only needed during
// emission, keep a plain field. We add it in the struct definition below by
// using a wrapper trick is not possible; instead the struct has no field, so
// define it as an owned RefCell field. (Kept explicit for clarity.)

fn collect_for_list_ids(stmts: &[Stmt], out: &mut Vec<u32>) {
    for stmt in stmts {
        match stmt {
            Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_for_list_ids(then_body, out);
                collect_for_list_ids(else_body, out);
            }
            Stmt::Loop { body } => collect_for_list_ids(body, out),
            Stmt::ForRange { body, loop_id, .. } => {
                out.push(*loop_id);
                collect_for_list_ids(body, out);
            }
            Stmt::ForList { body, loop_id, .. } => {
                out.push(*loop_id);
                collect_for_list_ids(body, out);
            }
            Stmt::Match { arms, .. } => {
                for arm in arms {
                    collect_for_list_ids(&arm.body, out);
                }
            }
            _ => {}
        }
    }
}

fn escape_bytes(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for byte in value.bytes() {
        if (0x20..=0x7e).contains(&byte) && byte != b'"' && byte != b'\\' {
            escaped.push(byte as char);
        } else {
            let _ = write!(escaped, "\\{byte:02X}");
        }
    }
    escaped
}

#[allow(dead_code)]
fn _ty_marker(_: hir::Ty) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_non_printable_bytes() {
        assert_eq!(escape_bytes("a\"b\\c\n"), "a\\22b\\5Cc\\0A");
        assert_eq!(escape_bytes("é"), "\\C3\\A9");
    }

    #[test]
    fn mangles_type_keys() {
        assert_eq!(ty_key(&Ty::List(Box::new(Ty::Int))), "L_Int");
        assert_eq!(
            ty_key(&Ty::Result(Box::new(Ty::Int), Box::new(Ty::Str))),
            "R_Int_Str"
        );
    }
}
