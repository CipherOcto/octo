//! Textual LLVM IR emitter for M2 MIR.
//!
//! Value representation:
//! - `Int` -> `i64`, `Bool` -> `i1`, `None` -> void/no value
//! - `Str` -> `%T.Str = { ptr, i64, i1 }` where the flag says whether the
//!   buffer is owned (must be freed); string literals are static (`false`)
//! - `List[T]` -> `{ ptr, i64 }` owning a heap buffer allocated by
//!   `octo_alloc` and freed by `octo_free`
//! - structs/enums are LLVM aggregate values; enums are `{ i64 tag, payload0,
//!   payload1, ... }` with one identified payload struct per variant.
//!
//! Each affine type gets generated `octo_drop_<key>` and
//! `octo_clone_<key>` helpers. Deterministic drops are explicit MIR `Drop`
//! statements. A normal `@main` wrapper calls the user main body and then
//! `octo_runtime_finish`, which aborts on leaked runtime allocations.

mod ir;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use crate::abi::{
    CAbiArgLocation, CAbiArgPassing, MAX_NESTED_OPTION_CHAIN_DEPTH, c_abi_affine_struct_c_words,
    c_abi_affine_struct_passing, c_abi_affine_tuple_passing, c_abi_affine_user_enum_c_words,
    c_abi_affine_user_enum_passing, c_abi_enum_option_c_words, c_abi_enum_payload_c_words,
    c_abi_enum_result_c_words, c_abi_large_bytes_with_defs, c_abi_nested_scalar_option_depth,
    c_abi_nested_str_option_depth, c_abi_scalar_struct_field_leaf_count,
    c_abi_scalar_struct_leaf_count, c_abi_scalar_struct_row_c_words,
    c_abi_scalar_struct_type_is_memory, c_abi_scalar_struct_type_passing, c_abi_scalar_tuple_arity,
    c_abi_scalar_tuple_is_memory, c_abi_scalar_tuple_passing, c_abi_scalar_user_enum_c_words,
    c_abi_scalar_user_enum_is_memory, c_abi_scalar_user_enum_leaf_words,
    c_abi_scalar_user_enum_max_fields, c_abi_scalar_user_enum_passing, c_abi_struct_option_c_words,
    c_abi_struct_result_c_words, c_abi_tuple_option_c_words, c_abi_tuple_result_c_words,
    c_abi_vector_option_c_words, c_abi_vector_payload_c_words, c_abi_vector_result_c_words,
    is_c_abi_affine_struct_type, is_c_abi_affine_tuple_type, is_c_abi_affine_user_enum_type,
    is_c_abi_enum_option_type, is_c_abi_enum_result_type, is_c_abi_large_option_type,
    is_c_abi_large_result_type, is_c_abi_list_element_type, is_c_abi_list_option_type,
    is_c_abi_mixed_result_option_type, is_c_abi_mixed_str_result_type,
    is_c_abi_nested_scalar_option_type, is_c_abi_nested_str_option_type,
    is_c_abi_option_str_result_option_type, is_c_abi_option_str_result_type, is_c_abi_option_type,
    is_c_abi_result_type, is_c_abi_scalar_option_bool_leaf, is_c_abi_scalar_option_type,
    is_c_abi_scalar_result_type, is_c_abi_scalar_struct_type, is_c_abi_scalar_tuple_payload_type,
    is_c_abi_scalar_tuple_type, is_c_abi_scalar_tuple_type_with_defs,
    is_c_abi_scalar_user_enum_type, is_c_abi_scalar_vector_type, is_c_abi_str_option_type,
    is_c_abi_str_result_option_type, is_c_abi_str_result_type, is_c_abi_struct_option_type,
    is_c_abi_struct_result_type, is_c_abi_tuple_option_type, is_c_abi_tuple_result_type,
    is_c_abi_tuple_type, is_c_abi_vector_option_type, is_c_abi_vector_result_type,
    sysv_call_layout,
};
use crate::diag::Span;
use crate::hir::{self, BinOp, Callee, FunctionId, LocalId, LocalKind, Ty, TypeDefs, UnaryOp};
use crate::mir::{self, Arm, CallArg, Init, Operand, OwnedVal, Place, RValue, Stmt};
use crate::trap::{TrapKind, check_message, trap_message};
use ir::{BinaryOp, CmpPred, Instruction, Linkage, Module, NamedType, Param, RetType, Type, Value};

const TARGET_TRIPLE: &str = "x86_64-pc-linux-gnu";
/// Freestanding WebAssembly target (D029). The textual IR still uses the
/// native pointer-sized `ptr` type and `i64` lengths; the wasm32 data layout
/// is supplied by Clang instead of being embedded here.
const WASM_TARGET_TRIPLE: &str = "wasm32-unknown-unknown";
const INT64_MIN: &str = "-9223372036854775808";

/// Executable mode defines `@main` and keeps the historical global internal
/// symbol names. Library mode omits `@main` and marks all octo-internal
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
    emit_mode(program, Mode::Executable, Target::Native, None)
}

pub fn emit_library(program: &mir::Program) -> String {
    emit_mode(program, Mode::Library, Target::Native, None)
}

pub fn emit_wasm_library(program: &mir::Program) -> String {
    emit_mode(program, Mode::Library, Target::Wasm32, None)
}

/// Emit separate-compilation library IR for one freestanding wasm32 module
/// (D220): no `@main`, only this module's `export "C"` wrappers are anchored
/// in `@llvm.used`, and cross-module called functions stay external while
/// helpers and other user functions are internal.
pub fn emit_wasm_library_module(program: &mir::Program, module_name: &str) -> String {
    emit_mode(program, Mode::Library, Target::Wasm32, Some(module_name))
}

/// Emit separate-compilation IR for native executable modules (D110): defines
/// only functions belonging to `module_name`, declares octo functions owned
/// by other modules, marks drop/clone helpers internal, and emits `@main` only
/// in the entry module. Whole-program [`emit`] remains the default for
/// single-module programs and IR snapshots.
pub fn emit_module(program: &mir::Program, module_name: &str) -> String {
    emit_mode(program, Mode::Executable, Target::Native, Some(module_name))
}

/// Emit separate-compilation library IR for one native static-library module
/// (D219): no `@main`, per-module helpers internal, and only functions
/// actually called from another module (plus `export "C"` wrappers) keep
/// external linkage so cross-module references resolve inside the archive.
pub fn emit_library_module(program: &mir::Program, module_name: &str) -> String {
    emit_mode(program, Mode::Library, Target::Native, Some(module_name))
}

/// Code-bearing module names in stable program order (first appearance in MIR
/// functions; entry module first).
pub fn module_names(program: &mir::Program) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for function in &program.functions {
        if !names.contains(&function.module) {
            names.push(function.module.clone());
        }
    }
    names
}

/// Emit one separate-compilation IR module per code-bearing module in stable
/// program order (D110): `(module name, IR text, semantic cache identity,
/// canonical interface text)`, where the identity carries the module interface
/// fingerprint and direct import fingerprints (D135/D218).
pub fn emit_modules(program: &mir::Program) -> Vec<(String, String, String, String)> {
    emit_modules_for(program, Mode::Executable, Target::Native)
}

/// Emit one separate-compilation library IR module per code-bearing module in
/// stable program order (D219), using the same four-element tuple shape as
/// [`emit_modules`].
pub fn emit_library_modules(program: &mir::Program) -> Vec<(String, String, String, String)> {
    emit_modules_for(program, Mode::Library, Target::Native)
}

/// Emit one separate-compilation freestanding wasm32 library IR module per
/// code-bearing module in stable program order (D220).
pub fn emit_wasm_library_modules(program: &mir::Program) -> Vec<(String, String, String, String)> {
    emit_modules_for(program, Mode::Library, Target::Wasm32)
}

fn emit_modules_for(
    program: &mir::Program,
    mode: Mode,
    target: Target,
) -> Vec<(String, String, String, String)> {
    module_names(program)
        .into_iter()
        .map(|name| {
            let ir = match target {
                Target::Native => match mode {
                    Mode::Executable => emit_module(program, &name),
                    Mode::Library => emit_library_module(program, &name),
                },
                Target::Wasm32 => emit_wasm_library_module(program, &name),
            };
            let identity = crate::interface::cache_identity(&program.interfaces, &name);
            let interface_text = program
                .interfaces
                .iter()
                .find(|interface| interface.module == name)
                .map(crate::interface::ModuleInterface::render)
                .unwrap_or_default();
            (name, ir, identity, interface_text)
        })
        .collect()
}

/// Function symbols defined in `module_name` that are referenced by another
/// module's MIR. Scoped library modules keep only these user functions
/// external; all other user functions stay `internal` (D219).
pub(crate) fn cross_module_called_symbols(
    program: &mir::Program,
    module_name: &str,
) -> HashSet<String> {
    let mut called: HashSet<FunctionId> = HashSet::new();
    for function in &program.functions {
        if function.module == module_name {
            continue;
        }
        collect_called_functions(&function.body, &mut called);
    }
    called
        .into_iter()
        .filter_map(|id| program.functions.get(id as usize))
        .filter(|function| function.module == module_name)
        .map(|function| function.symbol.clone())
        .collect()
}

fn collect_called_functions(stmts: &[Stmt], out: &mut HashSet<FunctionId>) {
    for stmt in stmts {
        match stmt {
            Stmt::Assign { value, .. }
            | Stmt::AssignPlace { value, .. }
            | Stmt::CompoundAssign { value, .. }
            | Stmt::Destructure { value, .. }
            | Stmt::Expr(value) => collect_rvalue_functions(value, out),
            Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_called_functions(then_body, out);
                collect_called_functions(else_body, out);
            }
            Stmt::Loop { body } | Stmt::ForRange { body, .. } | Stmt::ForList { body, .. } => {
                collect_called_functions(body, out)
            }
            Stmt::Match { arms, .. } => {
                for arm in arms {
                    collect_called_functions(&arm.body, out);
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

fn collect_rvalue_functions(value: &RValue, out: &mut HashSet<FunctionId>) {
    match value {
        RValue::Call {
            callee: Callee::Function(id),
            ..
        } => {
            out.insert(*id);
        }
        RValue::ParallelMap { worker, .. } => {
            out.insert(*worker);
        }
        _ => {}
    }
}

fn emit_mode(program: &mir::Program, mode: Mode, target: Target, scope: Option<&str>) -> String {
    let defs = program.defs();
    let registry = collect_registry(program, defs);
    let cross_module_external = match (mode, scope) {
        (Mode::Library, Some(module_name)) => cross_module_called_symbols(program, module_name),
        _ => HashSet::new(),
    };

    let mut codegen = Codegen {
        program,
        defs,
        mode,
        target,
        strings: Vec::new(),
        traps: Vec::new(),
        blocks: Vec::new(),
        functions: Vec::new(),
        current_block: String::new(),
        label_counter: 0,
        temp_counter: 0,
        cabi_slot_next: 0,
        vector_ovf_intrinsics: Vec::new(),
        vector_print_used: false,
        parallel_map_used: false,
        parallel_map_ctx_used: false,
        loops: std::cell::RefCell::new(Vec::new()),
        cross_module_external,
    };
    for function in &program.functions {
        if scope.is_some_and(|module| function.module != module) {
            continue;
        }
        codegen.emit_function(function);
    }
    for function in &program.functions {
        if scope.is_some_and(|module| function.module != module) {
            continue;
        }
        if function.export_abi.as_deref() == Some("Rust") {
            codegen.emit_export_wrapper_rust(function);
        } else if function.export_abi.is_some() {
            codegen.emit_export_wrapper_c(function);
        }
    }

    let triple = match target {
        Target::Native => TARGET_TRIPLE,
        Target::Wasm32 => WASM_TARGET_TRIPLE,
    };
    let mut module = Module::new(triple);
    module.types.push(NamedType::new(
        "%T.Str",
        Type::Struct(vec![Type::Ptr, Type::I64, Type::I1]),
    ));
    let has_cstr = program.externs.iter().any(|function| function.abi == "C")
        || program
            .functions
            .iter()
            .any(|function| function.export_abi.as_deref() == Some("C"));
    if has_cstr {
        module.types.push(NamedType::new(
            "%T.CStr",
            Type::Struct(vec![Type::Ptr, Type::I64]),
        ));
    }
    let has_coption_list = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(c_abi_uses_list_option)
                || c_abi_uses_list_option(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_list_option(&function.locals[*id as usize].ty))
                || c_abi_uses_list_option(&function.ret_ty))
    });
    let has_clist = has_coption_list
        || program.externs.iter().any(|function| {
            function.abi == "C"
                && (function.params.iter().any(c_abi_uses_list)
                    || c_abi_uses_list(&function.ret_ty))
        })
        || program.functions.iter().any(|function| {
            function.export_abi.as_deref() == Some("C")
                && (function
                    .params
                    .iter()
                    .any(|id| c_abi_uses_list(&function.locals[*id as usize].ty))
                    || c_abi_uses_list(&function.ret_ty))
        });
    if has_clist {
        module.types.push(NamedType::new(
            "%T.CList",
            Type::Struct(vec![Type::Ptr, Type::I64]),
        ));
    }
    let mut max_nested_scalar_option_depth = 0usize;
    for function in &program.externs {
        if function.abi == "C" {
            for ty in &function.params {
                max_nested_scalar_option_depth =
                    max_nested_scalar_option_depth.max(c_abi_nested_scalar_option_max_depth(ty));
            }
            max_nested_scalar_option_depth = max_nested_scalar_option_depth
                .max(c_abi_nested_scalar_option_max_depth(&function.ret_ty));
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                max_nested_scalar_option_depth = max_nested_scalar_option_depth.max(
                    c_abi_nested_scalar_option_max_depth(&function.locals[*id as usize].ty),
                );
            }
            max_nested_scalar_option_depth = max_nested_scalar_option_depth
                .max(c_abi_nested_scalar_option_max_depth(&function.ret_ty));
        }
    }
    let has_coption = max_nested_scalar_option_depth >= 2
        || program.externs.iter().any(|function| {
            function.abi == "C"
                && (function
                    .params
                    .iter()
                    .any(|ty| c_abi_uses_scalar_option(ty))
                    || c_abi_uses_scalar_option(&function.ret_ty))
        })
        || program.functions.iter().any(|function| {
            function.export_abi.as_deref() == Some("C")
                && (function
                    .params
                    .iter()
                    .any(|id| c_abi_uses_scalar_option(&function.locals[*id as usize].ty))
                    || c_abi_uses_scalar_option(&function.ret_ty))
        });
    if has_coption {
        module.types.push(NamedType::new(
            "%T.COption",
            Type::Struct(vec![Type::I64, Type::I64]),
        ));
    }
    if max_nested_scalar_option_depth >= 2 {
        let mut prev = "%T.COption".to_string();
        for depth in 2..=max_nested_scalar_option_depth {
            let name = cabi_nested_scalar_option_llvm_name(depth);
            module.types.push(NamedType::new(
                name.clone(),
                Type::Struct(vec![Type::I64, Type::named(prev)]),
            ));
            prev = name;
        }
    }
    let has_coption_str = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(c_abi_uses_str_option)
                || c_abi_uses_str_option(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_str_option(&function.locals[*id as usize].ty))
                || c_abi_uses_str_option(&function.ret_ty))
    });
    if has_coption_str {
        module.types.push(NamedType::new(
            "%T.COptionStr",
            Type::Struct(vec![Type::I64, Type::named("%T.CStr")]),
        ));
    }
    let mut nested_str_option_max_depth = 0usize;
    for function in &program.externs {
        if function.abi == "C" {
            for ty in function
                .params
                .iter()
                .chain(std::iter::once(&function.ret_ty))
            {
                nested_str_option_max_depth =
                    nested_str_option_max_depth.max(c_abi_nested_str_option_max_depth(ty));
            }
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                nested_str_option_max_depth = nested_str_option_max_depth.max(
                    c_abi_nested_str_option_max_depth(&function.locals[*id as usize].ty),
                );
            }
            nested_str_option_max_depth = nested_str_option_max_depth
                .max(c_abi_nested_str_option_max_depth(&function.ret_ty));
        }
    }
    for depth in 2..=nested_str_option_max_depth {
        let prev = if depth == 2 {
            "%T.COptionStr".to_string()
        } else {
            c_abi_nested_str_option_llvm_name(depth - 1)
        };
        module.types.push(NamedType::new(
            c_abi_nested_str_option_llvm_name(depth),
            Type::Struct(vec![Type::I64, Type::named(prev)]),
        ));
    }
    if has_coption_list {
        module.types.push(NamedType::new(
            "%T.COptionList",
            Type::Struct(vec![Type::I64, Type::named("%T.CList")]),
        ));
    }
    let has_cresult = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function
                .params
                .iter()
                .any(|ty| c_abi_uses_scalar_result(ty))
                || c_abi_uses_scalar_result(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_scalar_result(&function.locals[*id as usize].ty))
                || c_abi_uses_scalar_result(&function.ret_ty))
    });
    if has_cresult {
        module.types.push(NamedType::new(
            "%T.CResult",
            Type::Struct(vec![Type::I64, Type::I64]),
        ));
    }
    let has_cresult_str = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(c_abi_uses_str_result)
                || c_abi_uses_str_result(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_str_result(&function.locals[*id as usize].ty))
                || c_abi_uses_str_result(&function.ret_ty))
    });
    if has_cresult_str {
        module.types.push(NamedType::new(
            "%T.CResultStr",
            Type::Struct(vec![Type::I64, Type::named("%T.CStr")]),
        ));
    }
    let mut has_cenum = false;
    let mut wide_cenums: BTreeSet<(String, usize)> = BTreeSet::new();
    for function in &program.externs {
        if function.abi == "C" {
            for ty in &function.params {
                collect_scalar_user_enum_uses(ty, defs, &mut has_cenum, &mut wide_cenums);
            }
            collect_scalar_user_enum_uses(&function.ret_ty, defs, &mut has_cenum, &mut wide_cenums);
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                collect_scalar_user_enum_uses(
                    &function.locals[*id as usize].ty,
                    defs,
                    &mut has_cenum,
                    &mut wide_cenums,
                );
            }
            collect_scalar_user_enum_uses(&function.ret_ty, defs, &mut has_cenum, &mut wide_cenums);
        }
    }
    if has_cenum {
        module.types.push(NamedType::new(
            "%T.CEnum",
            Type::Struct(vec![Type::I64, Type::I64]),
        ));
    }
    for (name, max_fields) in &wide_cenums {
        module.types.push(NamedType::new(
            &format!("%T.CEnum_{name}"),
            Type::Struct(vec![Type::I64; c_abi_scalar_user_enum_c_words(*max_fields)]),
        ));
    }
    let mut has_cenum_affine = false;
    let mut wide_cenum_affines: BTreeMap<String, usize> = BTreeMap::new();
    for function in &program.externs {
        if function.abi == "C" {
            for ty in &function.params {
                collect_affine_user_enum_uses(
                    ty,
                    defs,
                    &mut has_cenum_affine,
                    &mut wide_cenum_affines,
                );
            }
            collect_affine_user_enum_uses(
                &function.ret_ty,
                defs,
                &mut has_cenum_affine,
                &mut wide_cenum_affines,
            );
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                collect_affine_user_enum_uses(
                    &function.locals[*id as usize].ty,
                    defs,
                    &mut has_cenum_affine,
                    &mut wide_cenum_affines,
                );
            }
            collect_affine_user_enum_uses(
                &function.ret_ty,
                defs,
                &mut has_cenum_affine,
                &mut wide_cenum_affines,
            );
        }
    }
    if has_cenum_affine {
        module.types.push(NamedType::new(
            "%T.CEnumAffine",
            Type::Struct(vec![Type::I64, Type::I64, Type::I64]),
        ));
    }
    for (name, words) in &wide_cenum_affines {
        module.types.push(NamedType::new(
            &format!("%T.CEnumAffine_{name}"),
            Type::Struct(vec![Type::I64; *words]),
        ));
    }
    let mut has_coption_tuple = false;
    let mut wide_coption_tuples: BTreeMap<String, usize> = BTreeMap::new();
    let mut has_cresult_tuple = false;
    let mut wide_cresult_tuples: BTreeMap<String, usize> = BTreeMap::new();
    for function in &program.externs {
        if function.abi == "C" {
            for ty in &function.params {
                collect_tuple_option_type_uses(
                    ty,
                    &mut has_coption_tuple,
                    &mut wide_coption_tuples,
                    defs,
                );
                collect_tuple_result_type_uses(
                    ty,
                    &mut has_cresult_tuple,
                    &mut wide_cresult_tuples,
                    defs,
                );
            }
            collect_tuple_option_type_uses(
                &function.ret_ty,
                &mut has_coption_tuple,
                &mut wide_coption_tuples,
                defs,
            );
            collect_tuple_result_type_uses(
                &function.ret_ty,
                &mut has_cresult_tuple,
                &mut wide_cresult_tuples,
                defs,
            );
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                let ty = &function.locals[*id as usize].ty;
                collect_tuple_option_type_uses(
                    ty,
                    &mut has_coption_tuple,
                    &mut wide_coption_tuples,
                    defs,
                );
                collect_tuple_result_type_uses(
                    ty,
                    &mut has_cresult_tuple,
                    &mut wide_cresult_tuples,
                    defs,
                );
            }
            collect_tuple_option_type_uses(
                &function.ret_ty,
                &mut has_coption_tuple,
                &mut wide_coption_tuples,
                defs,
            );
            collect_tuple_result_type_uses(
                &function.ret_ty,
                &mut has_cresult_tuple,
                &mut wide_cresult_tuples,
                defs,
            );
        }
    }
    let mut c_scalar_tuples = HashSet::new();
    for function in &program.externs {
        if function.abi == "C" {
            collect_c_abi_scalar_tuples(&function.ret_ty, defs, &mut c_scalar_tuples);
            for ty in &function.params {
                collect_c_abi_scalar_tuples(ty, defs, &mut c_scalar_tuples);
            }
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            collect_c_abi_scalar_tuples(&function.ret_ty, defs, &mut c_scalar_tuples);
            for &id in &function.params {
                collect_c_abi_scalar_tuples(
                    &function.locals[id as usize].ty,
                    defs,
                    &mut c_scalar_tuples,
                );
            }
        }
    }
    let mut c_scalar_tuple_arities: Vec<usize> = c_scalar_tuples.into_iter().collect();
    c_scalar_tuple_arities.sort_unstable();
    for arity in c_scalar_tuple_arities {
        module.types.push(NamedType::new(
            format!("%T.CTuple{arity}"),
            Type::Struct(vec![Type::I64; arity]),
        ));
    }
    let mut c_affine_tuples = HashSet::new();
    for function in &program.externs {
        if function.abi == "C" {
            collect_c_abi_affine_tuples(&function.ret_ty, defs, &mut c_affine_tuples);
            for ty in &function.params {
                collect_c_abi_affine_tuples(ty, defs, &mut c_affine_tuples);
            }
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            collect_c_abi_affine_tuples(&function.ret_ty, defs, &mut c_affine_tuples);
            for &id in &function.params {
                collect_c_abi_affine_tuples(
                    &function.locals[id as usize].ty,
                    defs,
                    &mut c_affine_tuples,
                );
            }
        }
    }
    let mut c_affine_tuple_words: Vec<usize> = c_affine_tuples.into_iter().collect();
    c_affine_tuple_words.sort_unstable();
    for words in c_affine_tuple_words {
        module.types.push(NamedType::new(
            format!("%T.CTupleAffine{words}"),
            Type::Struct(vec![Type::I64; words]),
        ));
    }
    let mut c_scalar_vectors = HashSet::new();
    for function in &program.externs {
        if function.abi == "C" {
            collect_c_abi_scalar_vectors(&function.ret_ty, defs, &mut c_scalar_vectors);
            for ty in &function.params {
                collect_c_abi_scalar_vectors(ty, defs, &mut c_scalar_vectors);
            }
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            collect_c_abi_scalar_vectors(&function.ret_ty, defs, &mut c_scalar_vectors);
            for &id in &function.params {
                collect_c_abi_scalar_vectors(
                    &function.locals[id as usize].ty,
                    defs,
                    &mut c_scalar_vectors,
                );
            }
        }
    }
    let mut c_scalar_vector_lanes: Vec<u32> = c_scalar_vectors.into_iter().collect();
    c_scalar_vector_lanes.sort_unstable();
    for lanes in c_scalar_vector_lanes {
        module.types.push(NamedType::new(
            format!("%T.CVector_{lanes}"),
            Type::Struct(vec![Type::I64; lanes as usize]),
        ));
    }
    if has_coption_tuple {
        module.types.push(NamedType::new(
            "%T.COptionTuple",
            Type::Struct(vec![Type::I64, Type::named("%T.CTuple2")]),
        ));
    }
    for (name, words) in &wide_coption_tuples {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    if has_cresult_tuple {
        module.types.push(NamedType::new(
            "%T.CResultTuple",
            Type::Struct(vec![Type::I64, Type::named("%T.CTuple2")]),
        ));
    }
    for (name, words) in &wide_cresult_tuples {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    let mut wide_coption_vectors: BTreeMap<String, usize> = BTreeMap::new();
    let mut wide_cresult_vectors: BTreeMap<String, usize> = BTreeMap::new();
    for function in &program.externs {
        if function.abi == "C" {
            for ty in &function.params {
                collect_vector_option_type_uses(ty, &mut wide_coption_vectors);
                collect_vector_result_type_uses(ty, &mut wide_cresult_vectors);
            }
            collect_vector_option_type_uses(&function.ret_ty, &mut wide_coption_vectors);
            collect_vector_result_type_uses(&function.ret_ty, &mut wide_cresult_vectors);
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                let ty = &function.locals[*id as usize].ty;
                collect_vector_option_type_uses(ty, &mut wide_coption_vectors);
                collect_vector_result_type_uses(ty, &mut wide_cresult_vectors);
            }
            collect_vector_option_type_uses(&function.ret_ty, &mut wide_coption_vectors);
            collect_vector_result_type_uses(&function.ret_ty, &mut wide_cresult_vectors);
        }
    }
    for (name, words) in &wide_coption_vectors {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    for (name, words) in &wide_cresult_vectors {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    let mut has_coption_struct = false;
    let mut wide_coption_structs: BTreeMap<String, usize> = BTreeMap::new();
    let mut has_cresult_struct = false;
    let mut wide_cresult_structs: BTreeMap<String, usize> = BTreeMap::new();
    for function in &program.externs {
        if function.abi == "C" {
            for ty in &function.params {
                collect_struct_option_type_uses(
                    ty,
                    defs,
                    &mut has_coption_struct,
                    &mut wide_coption_structs,
                );
                collect_struct_result_type_uses(
                    ty,
                    defs,
                    &mut has_cresult_struct,
                    &mut wide_cresult_structs,
                );
            }
            collect_struct_option_type_uses(
                &function.ret_ty,
                defs,
                &mut has_coption_struct,
                &mut wide_coption_structs,
            );
            collect_struct_result_type_uses(
                &function.ret_ty,
                defs,
                &mut has_cresult_struct,
                &mut wide_cresult_structs,
            );
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                let ty = &function.locals[*id as usize].ty;
                collect_struct_option_type_uses(
                    ty,
                    defs,
                    &mut has_coption_struct,
                    &mut wide_coption_structs,
                );
                collect_struct_result_type_uses(
                    ty,
                    defs,
                    &mut has_cresult_struct,
                    &mut wide_cresult_structs,
                );
            }
            collect_struct_option_type_uses(
                &function.ret_ty,
                defs,
                &mut has_coption_struct,
                &mut wide_coption_structs,
            );
            collect_struct_result_type_uses(
                &function.ret_ty,
                defs,
                &mut has_cresult_struct,
                &mut wide_cresult_structs,
            );
        }
    }
    if has_coption_struct {
        module.types.push(NamedType::new(
            "%T.COptionStruct",
            Type::Struct(vec![Type::I64, Type::I64, Type::I64]),
        ));
    }
    for (name, words) in &wide_coption_structs {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    if has_cresult_struct {
        module.types.push(NamedType::new(
            "%T.CResultStruct",
            Type::Struct(vec![Type::I64, Type::I64, Type::I64]),
        ));
    }
    for (name, words) in &wide_cresult_structs {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    let mut has_coption_enum = false;
    let mut wide_coption_enums: BTreeMap<String, usize> = BTreeMap::new();
    let mut has_cresult_enum = false;
    let mut wide_cresult_enums: BTreeMap<String, usize> = BTreeMap::new();
    for function in &program.externs {
        if function.abi == "C" {
            for ty in &function.params {
                collect_enum_option_type_uses(
                    ty,
                    defs,
                    &mut has_coption_enum,
                    &mut wide_coption_enums,
                );
                collect_enum_result_type_uses(
                    ty,
                    defs,
                    &mut has_cresult_enum,
                    &mut wide_cresult_enums,
                );
            }
            collect_enum_option_type_uses(
                &function.ret_ty,
                defs,
                &mut has_coption_enum,
                &mut wide_coption_enums,
            );
            collect_enum_result_type_uses(
                &function.ret_ty,
                defs,
                &mut has_cresult_enum,
                &mut wide_cresult_enums,
            );
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            for id in &function.params {
                let ty = &function.locals[*id as usize].ty;
                collect_enum_option_type_uses(
                    ty,
                    defs,
                    &mut has_coption_enum,
                    &mut wide_coption_enums,
                );
                collect_enum_result_type_uses(
                    ty,
                    defs,
                    &mut has_cresult_enum,
                    &mut wide_cresult_enums,
                );
            }
            collect_enum_option_type_uses(
                &function.ret_ty,
                defs,
                &mut has_coption_enum,
                &mut wide_coption_enums,
            );
            collect_enum_result_type_uses(
                &function.ret_ty,
                defs,
                &mut has_cresult_enum,
                &mut wide_cresult_enums,
            );
        }
    }
    if has_coption_enum {
        module.types.push(NamedType::new(
            "%T.COptionEnum",
            Type::Struct(vec![Type::I64, Type::I64, Type::I64]),
        ));
    }
    for (name, words) in &wide_coption_enums {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    if has_cresult_enum {
        module.types.push(NamedType::new(
            "%T.CResultEnum",
            Type::Struct(vec![Type::I64, Type::I64, Type::I64]),
        ));
    }
    for (name, words) in &wide_cresult_enums {
        module
            .types
            .push(NamedType::new(name, Type::Struct(vec![Type::I64; *words])));
    }
    let has_cresult_mixed = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(c_abi_uses_mixed_str_result)
                || c_abi_uses_mixed_str_result(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_mixed_str_result(&function.locals[*id as usize].ty))
                || c_abi_uses_mixed_str_result(&function.ret_ty))
    });
    if has_cresult_mixed {
        module.types.push(NamedType::new(
            "%T.CResultMixed",
            Type::Struct(vec![Type::I64, Type::I64, Type::I64]),
        ));
    }
    let has_coption_mixed_result = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(c_abi_uses_mixed_result_option)
                || c_abi_uses_mixed_result_option(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_mixed_result_option(&function.locals[*id as usize].ty))
                || c_abi_uses_mixed_result_option(&function.ret_ty))
    });
    if has_coption_mixed_result {
        module.types.push(NamedType::new(
            "%T.COptionMixedResult",
            Type::Struct(vec![Type::I64, Type::named("%T.CResultMixed")]),
        ));
    }
    let has_coption_str_result = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(c_abi_uses_str_result_option)
                || c_abi_uses_str_result_option(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_str_result_option(&function.locals[*id as usize].ty))
                || c_abi_uses_str_result_option(&function.ret_ty))
    });
    if has_coption_str_result {
        module.types.push(NamedType::new(
            "%T.COptionStrResult",
            Type::Struct(vec![Type::I64, Type::named("%T.CResultStr")]),
        ));
    }
    let has_cresult_option_str = program.externs.iter().any(|function| {
        function.abi == "C"
            && (function.params.iter().any(c_abi_uses_option_str_result)
                || c_abi_uses_option_str_result(&function.ret_ty))
    }) || program.functions.iter().any(|function| {
        function.export_abi.as_deref() == Some("C")
            && (function
                .params
                .iter()
                .any(|id| c_abi_uses_option_str_result(&function.locals[*id as usize].ty))
                || c_abi_uses_option_str_result(&function.ret_ty))
    });
    if has_cresult_option_str {
        module.types.push(NamedType::new(
            "%T.CResultOptionStr",
            Type::Struct(vec![Type::I64, Type::named("%T.COptionStr")]),
        ));
    }
    let has_coption_option_str_result =
        program.externs.iter().any(|function| {
            function.abi == "C"
                && (function
                    .params
                    .iter()
                    .any(c_abi_uses_option_str_result_option)
                    || c_abi_uses_option_str_result_option(&function.ret_ty))
        }) || program.functions.iter().any(|function| {
            function.export_abi.as_deref() == Some("C")
                && (function.params.iter().any(|id| {
                    c_abi_uses_option_str_result_option(&function.locals[*id as usize].ty)
                }) || c_abi_uses_option_str_result_option(&function.ret_ty))
        });
    if has_coption_option_str_result {
        module.types.push(NamedType::new(
            "%T.COptionOptionStrResult",
            Type::Struct(vec![Type::I64, Type::named("%T.CResultOptionStr")]),
        ));
    }
    let mut c_scalar_structs = HashSet::new();
    for function in &program.externs {
        if function.abi == "C" {
            collect_c_abi_scalar_structs(&function.ret_ty, defs, &mut c_scalar_structs);
            for ty in &function.params {
                collect_c_abi_scalar_structs(ty, defs, &mut c_scalar_structs);
            }
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            collect_c_abi_scalar_structs(&function.ret_ty, defs, &mut c_scalar_structs);
            for &id in &function.params {
                collect_c_abi_scalar_structs(
                    &function.locals[id as usize].ty,
                    defs,
                    &mut c_scalar_structs,
                );
            }
        }
    }
    let mut c_scalar_struct_names: Vec<String> = c_scalar_structs.into_iter().collect();
    c_scalar_struct_names.sort();
    for name in c_scalar_struct_names {
        let ty = Ty::Struct(name.clone());
        let words = c_abi_scalar_struct_row_c_words(&ty, defs)
            .expect("validated C-ABI scalar struct definition");
        module.types.push(NamedType::new(
            format!("%T.CStruct_{name}"),
            Type::Struct(vec![Type::I64; words]),
        ));
    }
    let mut c_affine_structs = HashSet::new();
    for function in &program.externs {
        if function.abi == "C" {
            collect_c_abi_affine_structs(&function.ret_ty, defs, &mut c_affine_structs);
            for ty in &function.params {
                collect_c_abi_affine_structs(ty, defs, &mut c_affine_structs);
            }
        }
    }
    for function in &program.functions {
        if function.export_abi.as_deref() == Some("C") {
            collect_c_abi_affine_structs(&function.ret_ty, defs, &mut c_affine_structs);
            for &id in &function.params {
                collect_c_abi_affine_structs(
                    &function.locals[id as usize].ty,
                    defs,
                    &mut c_affine_structs,
                );
            }
        }
    }
    let mut c_affine_struct_names: Vec<String> = c_affine_structs.into_iter().collect();
    c_affine_struct_names.sort();
    for name in c_affine_struct_names {
        let ty = Ty::Struct(name.clone());
        let words = c_abi_affine_struct_c_words(&ty, defs).expect("validated affine struct");
        module.types.push(NamedType::new(
            format!("%T.CStructAffine_{name}"),
            Type::Struct(vec![Type::I64; words]),
        ));
    }
    emit_type_defs(&registry, defs, &mut module.types);
    module.runtime_declarations = runtime_declarations();
    if codegen.vector_print_used {
        module.runtime_declarations.push(ir::Declaration::new(
            "@octo_print_vector",
            RetType::plain(Type::Void),
            vec![
                Param::unnamed(Type::Ptr),
                Param::unnamed(Type::I64),
                Param::unnamed(Type::I8),
            ],
        ));
    }
    if target == Target::Native && codegen.parallel_map_used {
        module.runtime_declarations.push(ir::Declaration::new(
            "@octo_parallel_map",
            RetType::plain(Type::Ptr),
            vec![Param::unnamed(Type::Ptr), Param::unnamed(Type::I64)],
        ));
    }
    if target == Target::Native && codegen.parallel_map_ctx_used {
        module.runtime_declarations.push(ir::Declaration::new(
            "@octo_parallel_map_ctx",
            RetType::plain(Type::Ptr),
            vec![
                Param::unnamed(Type::Ptr),
                Param::unnamed(Type::I64),
                Param::unnamed(Type::I64),
            ],
        ));
    }
    for (intrinsic, lanes) in &codegen.vector_ovf_intrinsics {
        module
            .runtime_declarations
            .push(vector_ovf_declaration(intrinsic, *lanes));
    }
    module.extern_declarations = extern_declarations(&program.externs, target, defs);
    if let Some(module_name) = scope {
        module.octo_declarations = program
            .functions
            .iter()
            .filter(|function| function.module != module_name)
            .map(emit_octo_declaration)
            .collect();
    }

    for (index, value) in codegen.strings.iter().enumerate() {
        let len = value.len();
        module.string_globals.push(ir::Global::private_constant(
            format!("@.str.{index}"),
            Type::array(len, Type::I8),
            ir::Const::string_initializer(value.as_bytes()),
            Some(1),
        ));
        module.string_globals.push(ir::Global::private_constant(
            format!("@.str.val.{index}"),
            Type::named("%T.Str"),
            ir::Const::Aggregate(vec![
                (Type::Ptr, ir::Const::GlobalRef(format!("@.str.{index}"))),
                (Type::I64, ir::Const::Int(len as i64)),
                (Type::I1, ir::Const::Bool(false)),
            ]),
            Some(8),
        ));
    }
    for (index, message) in codegen.traps.iter().enumerate() {
        module.trap_globals.push(ir::Global::private_constant(
            format!("@.trap.{index}"),
            Type::array(message.len(), Type::I8),
            ir::Const::CString(message.as_bytes().to_vec()),
            Some(1),
        ));
    }

    if target == Target::Wasm32 {
        // Keep every `export "C"` wrapper alive/exported through `--gc-sections`
        // and mark it for wasm-ld with `"wasm-export-name"` (D029), matching
        // the blood/rust wasm export pattern.
        let exports: Vec<&str> = program
            .functions
            .iter()
            .filter(|function| function.export_abi.as_deref() == Some("C"))
            .filter(|function| scope.is_none_or(|module| function.module == module))
            .map(|function| function.name.as_str())
            .collect();
        if !exports.is_empty() {
            module.used_global = Some(ir::Global::appending_global(
                "@llvm.used",
                Type::array(exports.len(), Type::Ptr),
                ir::Const::Array(
                    exports
                        .iter()
                        .map(|name| (Type::Ptr, ir::Const::GlobalRef(format!("@{name}"))))
                        .collect(),
                ),
                "llvm.metadata",
            ));
        }
    }

    let internal_helpers = mode == Mode::Library || scope.is_some();
    for ty in &registry.ordered {
        if !defs.is_copy(ty) {
            module
                .helpers
                .push(emit_drop_helper(ty, defs, internal_helpers));
            module
                .helpers
                .push(emit_clone_helper(ty, defs, internal_helpers));
        }
    }
    module.functions = codegen.functions;
    let entry_module = program
        .functions
        .get(program.main as usize)
        .map(|function| function.module.as_str());
    let emit_main = mode == Mode::Executable
        && match scope {
            None => true,
            Some(module_name) => entry_module == Some(module_name),
        };
    if emit_main {
        let main_symbol = program
            .functions
            .get(program.main as usize)
            .map(|function| function.symbol.as_str())
            .unwrap_or("octo_fn_main");
        let mut main = ir::Function::new("@main", RetType::plain(Type::I32));
        let mut entry = ir::Block::new("entry");
        entry.instructions.push(Instruction::call(
            None,
            RetType::plain(Type::Void),
            Value::global(main_symbol),
            vec![],
        ));
        entry.instructions.push(Instruction::call(
            None,
            RetType::plain(Type::Void),
            Value::global("octo_runtime_finish"),
            vec![],
        ));
        entry
            .instructions
            .push(Instruction::ret(Type::I32, Some(Value::int(0))));
        main.blocks.push(entry);
        module.main = Some(main);
    }
    module.print()
}

fn emit_octo_declaration(function: &mir::Function) -> ir::Declaration {
    let ret = if function.ret_ty == Ty::None {
        RetType::plain(Type::Void)
    } else {
        RetType::plain(Type::from(llvm_ty(&function.ret_ty)))
    };
    let mut params = Vec::new();
    for (index, &local_id) in function.params.iter().enumerate() {
        let local = &function.locals[local_id as usize];
        if local.kind.is_ref() {
            params.push(Param::named(Type::Ptr, format!("%arg{index}")));
        } else {
            params.push(Param::named(
                Type::from(llvm_ty(&local.ty)),
                format!("%arg{index}"),
            ));
        }
    }
    ir::Declaration::new(format!("@{}", function.symbol), ret, params)
}

fn runtime_declarations() -> Vec<ir::Declaration> {
    let mut declarations = Vec::new();
    declarations.push(ir::Declaration::new(
        "@octo_print",
        RetType::plain(Type::Void),
        vec![Param::unnamed(Type::Ptr), Param::unnamed(Type::I64)],
    ));
    declarations.push(ir::Declaration::new(
        "@octo_print_int",
        RetType::plain(Type::Void),
        vec![Param::unnamed(Type::I64)],
    ));
    declarations.push(ir::Declaration::new(
        "@octo_print_bool",
        RetType::plain(Type::Void),
        vec![Param::unnamed(Type::I8)],
    ));
    declarations.push(ir::Declaration::new(
        "@octo_str_concat",
        RetType::plain(Type::Ptr),
        vec![
            Param::unnamed(Type::Ptr),
            Param::unnamed(Type::I64),
            Param::unnamed(Type::Ptr),
            Param::unnamed(Type::I64),
        ],
    ));
    declarations.push(ir::Declaration::new(
        "@octo_str_eq",
        RetType::plain(Type::I8),
        vec![
            Param::unnamed(Type::Ptr),
            Param::unnamed(Type::I64),
            Param::unnamed(Type::Ptr),
            Param::unnamed(Type::I64),
        ],
    ));
    declarations.push(ir::Declaration::new(
        "@octo_str_clone",
        RetType::plain(Type::Ptr),
        vec![Param::unnamed(Type::Ptr), Param::unnamed(Type::I64)],
    ));
    declarations.push(ir::Declaration::new(
        "@octo_alloc",
        RetType::plain(Type::Ptr),
        vec![Param::unnamed(Type::I64)],
    ));
    declarations.push(ir::Declaration::new(
        "@octo_free",
        RetType::plain(Type::Void),
        vec![Param::unnamed(Type::Ptr)],
    ));
    declarations.push(ir::Declaration {
        attrs: vec![ir::FunctionAttr::NoReturn],
        ..ir::Declaration::new(
            "@octo_abort",
            RetType::plain(Type::Void),
            vec![Param::unnamed(Type::Ptr), Param::unnamed(Type::I64)],
        )
    });
    declarations.push(ir::Declaration::new(
        "@octo_runtime_finish",
        RetType::plain(Type::Void),
        vec![],
    ));
    for intrinsic in ["sadd", "ssub", "smul"] {
        declarations.push(ir::Declaration::new(
            format!("@llvm.{intrinsic}.with.overflow.i64"),
            RetType::plain(Type::Struct(vec![Type::I64, Type::I1])),
            vec![Param::unnamed(Type::I64), Param::unnamed(Type::I64)],
        ));
    }
    declarations
}

fn vector_ovf_declaration(intrinsic: &str, lanes: u32) -> ir::Declaration {
    let vector_ty = Type::vector(lanes, Type::I64);
    let mask_ty = Type::vector(lanes, Type::I1);
    ir::Declaration::new(
        format!("@llvm.{intrinsic}.with.overflow.v{lanes}i64"),
        RetType::plain(Type::Struct(vec![vector_ty.clone(), mask_ty])),
        vec![Param::unnamed(vector_ty.clone()), Param::unnamed(vector_ty)],
    )
}

fn cabi_nested_scalar_option_llvm_name(depth: usize) -> String {
    assert!(depth >= 2, "nested scalar option depth must be at least 2");
    format!("%T.COption{}", "Option".repeat(depth - 1))
}

fn cabi_nested_scalar_option_llvm(ty: &Ty) -> String {
    let depth = c_abi_nested_scalar_option_depth(ty)
        .expect("nested scalar option conversion requires depth at least 2");
    cabi_nested_scalar_option_llvm_name(depth)
}

fn c_abi_nested_str_option_llvm_name(depth: usize) -> String {
    assert!(
        (2..=MAX_NESTED_OPTION_CHAIN_DEPTH).contains(&depth),
        "nested str option depth must be between 2 and MAX_NESTED_OPTION_CHAIN_DEPTH"
    );
    format!("%T.COption{}Str", "Option".repeat(depth - 1))
}

/// Short shape token for one enum-shaped payload inside a named wide
/// enum-payload `Option`/`Result` row (D419, D425): nested `Option`/`Result`
/// sides encode their inner structure recursively so distinct nested row
/// widths never share a named type unless their layouts match.
fn cabi_enum_payload_type_tag(ty: &Ty, defs: TypeDefs<'_>) -> String {
    match ty {
        Ty::Int => "Int".to_string(),
        Ty::Bool => "Bool".to_string(),
        Ty::Str => "Str".to_string(),
        Ty::Vector(_, lanes) if is_c_abi_scalar_vector_type(ty) => format!("Vector_{lanes}"),
        Ty::Enum(name) => name.clone(),
        Ty::Struct(name) => format!("Struct_{name}"),
        Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, defs) => {
            let words = crate::abi::c_abi_tuple_c_words(ty, defs).expect("affine tuple words");
            format!("ATuple_{words}")
        }
        Ty::Tuple(_) => {
            format!("Tuple_{}", crate::abi::c_abi_scalar_tuple_arity(ty, defs))
        }
        Ty::Option(inner) if matches!(inner.as_ref(), Ty::Int | Ty::Bool) => "Option".to_string(),
        Ty::Option(inner) => format!("Option_{}", cabi_enum_payload_type_tag(inner, defs)),
        Ty::Result(ok, err) => format!(
            "Result_{}_{}",
            cabi_enum_payload_type_tag(ok, defs),
            cabi_enum_payload_type_tag(err, defs)
        ),
        Ty::List(inner) => format!("List_{}", cabi_enum_payload_type_tag(inner, defs)),
        _ => unreachable!("enum-shaped payload expected"),
    }
}

/// Named C-ABI row type of an enum-payload `Option[P]` (D357, D419): the
/// legacy `%T.COptionEnum` three-word row for zero-/one-field payloads, or a
/// wider `%T.COptionEnum_<Name>` row whose size is `1 + payload C words`.
fn cabi_enum_option_llvm_name(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let words = c_abi_enum_option_c_words(ty, defs).expect("enum-shaped option");
    if words == 3 {
        "%T.COptionEnum".to_string()
    } else {
        let Ty::Option(inner) = ty else {
            unreachable!("enum-shaped option expected")
        };
        format!("%T.COptionEnum_{}", cabi_enum_payload_type_tag(inner, defs))
    }
}

/// Named C-ABI row type of an enum-payload `Result[P, Q]` (D357, D419): the
/// legacy `%T.CResultEnum` three-word row for zero-/one-field payloads, or a
/// wider `%T.CResultEnum_<Ok>_<Err>` row whose size is
/// `1 + max(ok C words, err C words)`.
fn cabi_enum_result_llvm_name(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let words = c_abi_enum_result_c_words(ty, defs).expect("enum-shaped result");
    if words == 3 {
        "%T.CResultEnum".to_string()
    } else {
        let Ty::Result(ok, err) = ty else {
            unreachable!("enum-shaped result expected")
        };
        format!(
            "%T.CResultEnum_{}_{}",
            cabi_enum_payload_type_tag(ok, defs),
            cabi_enum_payload_type_tag(err, defs)
        )
    }
}

/// Short shape token for one scalar structural tuple payload inside a named
/// wide tuple-payload `Option`/`Result` row (D420, D423): its flattened
/// scalar-leaf count.
fn cabi_tuple_payload_type_tag(ty: &Ty, defs: TypeDefs<'_>) -> String {
    match ty {
        Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, defs) => {
            format!(
                "A{}",
                crate::abi::c_abi_tuple_c_words(ty, defs).expect("affine tuple words")
            )
        }
        Ty::Tuple(_) if is_c_abi_scalar_tuple_payload_type(ty) => {
            crate::abi::c_abi_scalar_tuple_arity(ty, defs).to_string()
        }
        _ => unreachable!("tuple payload expected"),
    }
}

/// Short shape token for one scalar user struct payload inside a named wide
/// struct-payload `Option`/`Result` row (D420): its type name.
fn cabi_struct_payload_type_tag(ty: &Ty) -> String {
    match ty {
        Ty::Int => "Int".to_string(),
        Ty::Bool => "Bool".to_string(),
        Ty::Struct(name) => name.clone(),
        _ => unreachable!("struct or plain scalar payload expected"),
    }
}

/// Named C-ABI row type of a tuple-payload `Option[T]` (D351, D420): the
/// legacy `%T.COptionTuple { i64, %T.CTuple2 }` row for two-element
/// payloads, or a wider flattened `%T.COptionTuple_<N>` row whose size is
/// `1 + N` words.
fn cabi_tuple_option_llvm_name(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let words = c_abi_tuple_option_c_words(ty, defs).expect("tuple shaped option");
    if words == 3 {
        "%T.COptionTuple".to_string()
    } else {
        let Ty::Option(inner) = ty else {
            unreachable!("tuple shaped option expected")
        };
        format!(
            "%T.COptionTuple_{}",
            cabi_tuple_payload_type_tag(inner, defs)
        )
    }
}

/// Named C-ABI row type of a tuple-payload `Result[T1, T2]` (D351, D420):
/// the legacy `%T.CResultTuple { i64, %T.CTuple2 }` row for two-element
/// payloads, or a wider flattened `%T.CResultTuple_<Ok>_<Err>` row whose size
/// is `1 + max(ok words, err words)`.
fn cabi_tuple_result_llvm_name(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let words = c_abi_tuple_result_c_words(ty, defs).expect("tuple shaped result");
    if words == 3 {
        "%T.CResultTuple".to_string()
    } else {
        let Ty::Result(ok, err) = ty else {
            unreachable!("tuple shaped result expected")
        };
        format!(
            "%T.CResultTuple_{}_{}",
            cabi_tuple_payload_type_tag(ok, defs),
            cabi_tuple_payload_type_tag(err, defs)
        )
    }
}

/// Named C-ABI row type of a struct-payload `Option[S]` (D355, D420): the
/// legacy `%T.COptionStruct` three-word row for one-/two-field payloads, or a
/// wider `%T.COptionStruct_<Name>` row whose size is `1 + struct C words`.
fn cabi_struct_option_llvm_name(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let words = c_abi_struct_option_c_words(ty, defs).expect("struct shaped option");
    if words == 3 {
        "%T.COptionStruct".to_string()
    } else {
        let Ty::Option(inner) = ty else {
            unreachable!("struct shaped option expected")
        };
        format!("%T.COptionStruct_{}", cabi_struct_payload_type_tag(inner))
    }
}

/// Named C-ABI row type of a struct-payload `Result[S1, S2]` (D355, D420):
/// the legacy `%T.CResultStruct` three-word row for one-/two-field payloads,
/// or a wider `%T.CResultStruct_<Ok>_<Err>` row whose size is
/// `1 + max(ok C words, err C words)`.
fn cabi_struct_result_llvm_name(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let words = c_abi_struct_result_c_words(ty, defs).expect("struct shaped result");
    if words == 3 {
        "%T.CResultStruct".to_string()
    } else {
        let Ty::Result(ok, err) = ty else {
            unreachable!("struct shaped result expected")
        };
        format!(
            "%T.CResultStruct_{}_{}",
            cabi_struct_payload_type_tag(ok),
            cabi_struct_payload_type_tag(err)
        )
    }
}

/// Short shape token for one scalar vector payload inside a named
/// vector-payload `Option`/`Result` row (D421): its lane count.
fn cabi_vector_payload_type_tag(ty: &Ty) -> String {
    match ty {
        Ty::Vector(_, lanes) if is_c_abi_scalar_vector_type(ty) => lanes.to_string(),
        _ => unreachable!("scalar vector payload expected"),
    }
}

/// Named C-ABI row type of a vector-payload `Option[V]` (D421):
/// `%T.COptionVector_<N> = { i64, ... }` with `1 + max(2, N)` words.
fn cabi_vector_option_llvm_name(ty: &Ty) -> String {
    let Ty::Option(inner) = ty else {
        unreachable!("vector shaped option expected")
    };
    format!("%T.COptionVector_{}", cabi_vector_payload_type_tag(inner))
}

/// Named C-ABI row type of a vector-payload `Result[V1, V2]` (D421):
/// `%T.CResultVector_<Ok>_<Err> = { i64, ... }` with
/// `1 + max(max(2, Ok lanes), max(2, Err lanes))` words.
fn cabi_vector_result_llvm_name(ty: &Ty) -> String {
    let Ty::Result(ok, err) = ty else {
        unreachable!("vector shaped result expected")
    };
    format!(
        "%T.CResultVector_{}_{}",
        cabi_vector_payload_type_tag(ok),
        cabi_vector_payload_type_tag(err)
    )
}

fn cabi_option_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    if is_c_abi_nested_scalar_option_type(ty) {
        cabi_nested_scalar_option_llvm(ty)
    } else if is_c_abi_tuple_option_type(ty) {
        cabi_tuple_option_llvm_name(ty, defs)
    } else if is_c_abi_struct_option_type(ty) {
        cabi_struct_option_llvm_name(ty, defs)
    } else if is_c_abi_vector_option_type(ty) {
        cabi_vector_option_llvm_name(ty)
    } else if is_c_abi_mixed_result_option_type(ty) {
        "%T.COptionMixedResult".to_string()
    } else if is_c_abi_str_result_option_type(ty) {
        "%T.COptionStrResult".to_string()
    } else if is_c_abi_option_str_result_option_type(ty) {
        "%T.COptionOptionStrResult".to_string()
    } else if is_c_abi_enum_option_type(ty) {
        cabi_enum_option_llvm_name(ty, defs)
    } else if is_c_abi_nested_str_option_type(ty) {
        c_abi_nested_str_option_llvm_name(
            c_abi_nested_str_option_depth(ty).expect("nested str option depth"),
        )
    } else if is_c_abi_str_option_type(ty) {
        "%T.COptionStr".to_string()
    } else if is_c_abi_list_option_type(ty) {
        "%T.COptionList".to_string()
    } else {
        "%T.COption".to_string()
    }
}

fn cabi_result_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    if is_c_abi_str_result_type(ty) {
        "%T.CResultStr".to_string()
    } else if is_c_abi_mixed_str_result_type(ty) {
        "%T.CResultMixed".to_string()
    } else if is_c_abi_tuple_result_type(ty) {
        cabi_tuple_result_llvm_name(ty, defs)
    } else if is_c_abi_struct_result_type(ty) {
        cabi_struct_result_llvm_name(ty, defs)
    } else if is_c_abi_vector_result_type(ty) {
        cabi_vector_result_llvm_name(ty)
    } else if is_c_abi_enum_result_type(ty) {
        cabi_enum_result_llvm_name(ty, defs)
    } else if is_c_abi_option_str_result_type(ty) {
        "%T.CResultOptionStr".to_string()
    } else {
        "%T.CResult".to_string()
    }
}

/// Named C-ABI row type for a scalar user enum (D343, D418): zero/one-field
/// enums keep `%T.CEnum = { i64, i64 }`, while multi-field enums use
/// `%T.CEnum_<Name> = { i64, ... }` with one tag word plus one word per
/// widest-variant field.
fn cabi_scalar_user_enum_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let max_fields = c_abi_scalar_user_enum_max_fields(ty, defs)
        .expect("C ABI scalar user enum conversion requires a scalar user enum");
    if c_abi_scalar_user_enum_is_memory(max_fields) {
        let Ty::Enum(name) = ty else { unreachable!() };
        format!("%T.CEnum_{name}")
    } else {
        "%T.CEnum".to_string()
    }
}

/// Named C-ABI aggregate type for a scalar enum-shaped payload (D361, D419,
/// D425): a user enum uses `%T.CEnum` or its wide `%T.CEnum_<Name>` row,
/// scalar `Option[Int|Bool]` uses `%T.COption`, nested scalar option chains
/// use their `%T.COption...` chain rows, enum-shaped `Option`/`Result`
/// compositions use their named enum-payload rows, and scalar
/// `Result[Int|Bool, Int|Bool]` uses `%T.CResult`.
fn cabi_enum_payload_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    match ty {
        Ty::Str => "%T.CStr".to_string(),
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => cabi_scalar_vector_llvm(ty),
        Ty::Option(_) if is_c_abi_vector_option_type(ty) => cabi_vector_option_llvm_name(ty),
        Ty::Result(_, _) if is_c_abi_vector_result_type(ty) => cabi_vector_result_llvm_name(ty),
        Ty::Enum(_) if is_c_abi_affine_user_enum_type(ty, defs) => {
            cabi_affine_user_enum_llvm(ty, defs)
        }
        Ty::Enum(_) => cabi_scalar_user_enum_llvm(ty, defs),
        Ty::Struct(_) if is_c_abi_affine_struct_type(ty, defs) => cabi_affine_struct_llvm(ty),
        Ty::Struct(_) => cabi_scalar_struct_llvm(ty),
        Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, defs) => cabi_affine_tuple_llvm(ty, defs),
        Ty::Tuple(_) => cabi_scalar_tuple_llvm(ty, defs),
        Ty::Option(_) if is_c_abi_scalar_option_type(ty) => "%T.COption".to_string(),
        Ty::Option(_) if is_c_abi_nested_scalar_option_type(ty) => {
            cabi_nested_scalar_option_llvm(ty)
        }
        Ty::Option(_) if is_c_abi_struct_option_type(ty) => cabi_struct_option_llvm_name(ty, defs),
        Ty::Option(_) if is_c_abi_tuple_option_type(ty) => cabi_tuple_option_llvm_name(ty, defs),
        Ty::Option(_) if is_c_abi_str_option_type(ty) => "%T.COptionStr".to_string(),
        Ty::Option(_) if is_c_abi_nested_str_option_type(ty) => c_abi_nested_str_option_llvm_name(
            c_abi_nested_str_option_depth(ty).expect("nested str option depth"),
        ),
        Ty::Option(_) if is_c_abi_list_option_type(ty) => "%T.COptionList".to_string(),
        Ty::List(inner) if is_c_abi_list_element_type(inner) => "%T.CList".to_string(),
        Ty::Option(_) if is_c_abi_mixed_result_option_type(ty) => {
            "%T.COptionMixedResult".to_string()
        }
        Ty::Option(_) if is_c_abi_str_result_option_type(ty) => "%T.COptionStrResult".to_string(),
        Ty::Option(_) if is_c_abi_option_str_result_option_type(ty) => {
            "%T.COptionOptionStrResult".to_string()
        }
        Ty::Option(_) if is_c_abi_enum_option_type(ty) => cabi_enum_option_llvm_name(ty, defs),
        Ty::Result(_, _) if is_c_abi_scalar_result_type(ty) => "%T.CResult".to_string(),
        Ty::Result(_, _) if is_c_abi_str_result_type(ty) => "%T.CResultStr".to_string(),
        Ty::Result(_, _) if is_c_abi_mixed_str_result_type(ty) => "%T.CResultMixed".to_string(),
        Ty::Result(_, _) if is_c_abi_option_str_result_type(ty) => {
            "%T.CResultOptionStr".to_string()
        }
        Ty::Result(_, _) if is_c_abi_struct_result_type(ty) => {
            cabi_struct_result_llvm_name(ty, defs)
        }
        Ty::Result(_, _) if is_c_abi_tuple_result_type(ty) => cabi_tuple_result_llvm_name(ty, defs),
        Ty::Result(_, _) if is_c_abi_enum_result_type(ty) => cabi_enum_result_llvm_name(ty, defs),
        _ => unreachable!(
            "C ABI enum-shaped payload requires a user enum, Option, or Result composition"
        ),
    }
}

/// Named C-ABI row type for a scalar structural tuple (D417, D423):
/// `%T.CTuple<N> = { i64, ... }` with one word per flattened scalar leaf and
/// `Bool` leaves normalized to 0/1.
fn cabi_scalar_tuple_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    match ty {
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type_with_defs(ty, defs) => {
            format!(
                "%T.CTuple{}",
                crate::abi::c_abi_scalar_tuple_arity(ty, defs)
            )
        }
        _ => unreachable!("C ABI scalar tuple conversion requires a scalar tuple type"),
    }
}

/// Named C-ABI row type for an affine structural tuple (D428):
/// `%T.CTupleAffine<W> = { i64, ... }` with `W` C words (`Int`/`Bool` one
/// word, `Str` `{ptr, len}` two words) and `Bool` leaves normalized to 0/1.
fn cabi_affine_tuple_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    match ty {
        Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, defs) => {
            let words = crate::abi::c_abi_tuple_c_words(ty, defs).expect("affine tuple words");
            format!("%T.CTupleAffine{words}")
        }
        _ => unreachable!("C ABI affine tuple conversion requires an affine tuple type"),
    }
}

/// Named C-ABI type for a scalar-field user struct (D353, D416).
fn cabi_scalar_struct_llvm(ty: &Ty) -> String {
    match ty {
        Ty::Struct(name) => format!("%T.CStruct_{name}"),
        _ => unreachable!("C ABI scalar struct conversion requires a struct type"),
    }
}

/// Named C-ABI row type for an affine user struct (D426).
fn cabi_affine_struct_llvm(ty: &Ty) -> String {
    match ty {
        Ty::Struct(name) => format!("%T.CStructAffine_{name}"),
        _ => unreachable!("C ABI affine struct conversion requires a struct type"),
    }
}

/// C-row word count of a validated scalar user struct (D416, D435): one word
/// per flattened scalar leaf, padded to at least two words.
fn cabi_scalar_struct_row_words(ty: &Ty, defs: TypeDefs<'_>) -> Option<usize> {
    c_abi_scalar_struct_row_c_words(ty, defs)
}

/// Named C-ABI row type for a fixed-width scalar vector (D415):
/// `%T.CVector_<lanes> = { i64, ... }` with `Bool` lanes normalized to 0/1.
fn cabi_scalar_vector_llvm(ty: &Ty) -> String {
    match ty {
        Ty::Vector(_, lanes) => format!("%T.CVector_{lanes}"),
        _ => unreachable!("C ABI scalar vector conversion requires a vector type"),
    }
}

fn cabi_large_value_llvm(ty: &Ty, defs: TypeDefs<'_>) -> Option<String> {
    if is_c_abi_large_option_type(ty) {
        Some(cabi_option_llvm(ty, defs))
    } else if is_c_abi_large_result_type(ty) {
        Some(cabi_result_llvm(ty, defs))
    } else if is_c_abi_affine_user_enum_type(ty, defs) {
        Some(cabi_affine_user_enum_llvm(ty, defs))
    } else if is_c_abi_affine_struct_type(ty, defs) {
        Some(cabi_affine_struct_llvm(ty))
    } else if is_c_abi_affine_tuple_type(ty, defs) {
        Some(cabi_affine_tuple_llvm(ty, defs))
    } else if is_c_abi_scalar_vector_type(ty) && crate::abi::c_abi_scalar_vector_is_memory(ty) {
        Some(cabi_scalar_vector_llvm(ty))
    } else if is_c_abi_scalar_tuple_type_with_defs(ty, defs)
        && c_abi_scalar_tuple_is_memory(c_abi_scalar_tuple_arity(ty, defs))
    {
        Some(cabi_scalar_tuple_llvm(ty, defs))
    } else if c_abi_scalar_struct_type_is_memory(ty, defs) {
        Some(cabi_scalar_struct_llvm(ty))
    } else if is_c_abi_scalar_user_enum_type(ty, defs)
        && c_abi_scalar_user_enum_max_fields(ty, defs)
            .is_some_and(|fields| c_abi_scalar_user_enum_is_memory(fields))
    {
        Some(cabi_scalar_user_enum_llvm(ty, defs))
    } else {
        None
    }
}

/// SysV C-ABI classification of one argument for the shared placement
/// planner (D393): scalars and 16-byte aggregates use GP slots, 24+ byte
/// aggregates cross by memory.
fn c_abi_llvm_arg_passing(ty: &Ty, defs: TypeDefs<'_>) -> CAbiArgPassing {
    match ty {
        Ty::Int | Ty::Bool => CAbiArgPassing::Gp(1),
        Ty::Str | Ty::List(_) => CAbiArgPassing::Gp(2),
        Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => {
            crate::abi::c_abi_scalar_vector_passing(ty)
        }
        Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, defs) => {
            c_abi_affine_tuple_passing(ty, defs)
        }
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type(ty) => {
            c_abi_scalar_tuple_passing(c_abi_scalar_tuple_arity(ty, defs))
        }
        Ty::Enum(_) if is_c_abi_scalar_user_enum_type(ty, defs) => {
            let fields = c_abi_scalar_user_enum_max_fields(ty, defs).expect("validated enum");
            c_abi_scalar_user_enum_passing(fields)
        }
        Ty::Enum(_) if is_c_abi_affine_user_enum_type(ty, defs) => {
            c_abi_affine_user_enum_passing(ty, defs)
        }
        Ty::Struct(_) if is_c_abi_affine_struct_type(ty, defs) => {
            c_abi_affine_struct_passing(ty, defs)
        }
        _ if cabi_large_value_llvm(ty, defs).is_some() => {
            let bytes = cabi_scalar_struct_row_words(ty, defs)
                .map(|words| words * 8)
                .unwrap_or_else(|| c_abi_large_bytes_with_defs(ty, defs));
            CAbiArgPassing::Memory(bytes)
        }
        Ty::Struct(_) => c_abi_scalar_struct_type_passing(ty, defs),
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => CAbiArgPassing::Gp(2),
        _ => unreachable!("resolver restricts C ABI parameter types"),
    }
}

/// LLVM type of one C-ABI parameter before `byval` wrapping.
fn c_abi_llvm_param_ty(ty: &Ty, defs: TypeDefs<'_>) -> Type {
    match ty {
        Ty::Int => Type::I64,
        Ty::Bool => Type::I1,
        Ty::Str => Type::named("%T.CStr"),
        Ty::List(_) => Type::named("%T.CList"),
        Ty::Option(_) => Type::from(cabi_option_llvm(ty, defs)),
        Ty::Result(_, _) => Type::from(cabi_result_llvm(ty, defs)),
        Ty::Enum(_) => Type::named(if is_c_abi_affine_user_enum_type(ty, defs) {
            cabi_affine_user_enum_llvm(ty, defs)
        } else {
            cabi_scalar_user_enum_llvm(ty, defs)
        }),
        Ty::Tuple(_) => Type::named(if is_c_abi_affine_tuple_type(ty, defs) {
            cabi_affine_tuple_llvm(ty, defs)
        } else {
            cabi_scalar_tuple_llvm(ty, defs)
        }),
        Ty::Struct(_) => Type::named(if is_c_abi_affine_struct_type(ty, defs) {
            cabi_affine_struct_llvm(ty)
        } else {
            cabi_scalar_struct_llvm(ty)
        }),
        Ty::Vector(..) => Type::named(cabi_scalar_vector_llvm(ty)),
        _ => unreachable!("resolver restricts C ABI parameter types"),
    }
}

/// Per-parameter `byval` flags on native SysV C signatures (D393). Memory
/// aggregates and small aggregates that do not fit the remaining GP slots
/// cross as `byval` pointers; register-placed aggregates and scalars do not.
fn c_abi_native_byval_params(
    param_tys: &[&Ty],
    defs: TypeDefs<'_>,
    target: Target,
    sret_gp: bool,
) -> Vec<bool> {
    if target != Target::Native {
        return vec![false; param_tys.len()];
    }
    let passings: Vec<CAbiArgPassing> = param_tys
        .iter()
        .map(|ty| c_abi_llvm_arg_passing(ty, defs))
        .collect();
    let layout = sysv_call_layout(&passings, sret_gp);
    param_tys
        .iter()
        .zip(layout.args.iter())
        .map(|(ty, location)| {
            !matches!(ty, Ty::Int | Ty::Bool) && matches!(location, CAbiArgLocation::Stack { .. })
        })
        .collect()
}

fn extern_ret_type(ty: &Ty, defs: TypeDefs<'_>) -> RetType {
    match ty {
        Ty::Int => RetType::plain(Type::I64),
        Ty::Bool => RetType::zeroext_i1(),
        Ty::Str => RetType::plain(Type::named("%T.CStr")),
        Ty::List(_) => RetType::plain(Type::named("%T.CList")),
        Ty::Option(_) => RetType::plain(Type::from(cabi_option_llvm(ty, defs))),
        Ty::Result(_, _) => RetType::plain(Type::from(cabi_result_llvm(ty, defs))),
        Ty::Enum(_) => RetType::plain(Type::named(if is_c_abi_affine_user_enum_type(ty, defs) {
            cabi_affine_user_enum_llvm(ty, defs)
        } else {
            cabi_scalar_user_enum_llvm(ty, defs)
        })),
        Ty::Tuple(_) => RetType::plain(Type::named(if is_c_abi_affine_tuple_type(ty, defs) {
            cabi_affine_tuple_llvm(ty, defs)
        } else {
            cabi_scalar_tuple_llvm(ty, defs)
        })),
        Ty::Struct(_) => RetType::plain(Type::named(if is_c_abi_affine_struct_type(ty, defs) {
            cabi_affine_struct_llvm(ty)
        } else {
            cabi_scalar_struct_llvm(ty)
        })),
        Ty::Vector(..) => RetType::plain(Type::named(cabi_scalar_vector_llvm(ty))),
        Ty::None => RetType::plain(Type::Void),
        _ => unreachable!("resolver restricts extern return types"),
    }
}

fn extern_ret_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    extern_ret_type(ty, defs).to_string()
}

fn extern_params(abi: &str, ty: &Ty, defs: TypeDefs<'_>) -> Vec<Param> {
    match abi {
        "C" => match ty {
            Ty::Int => vec![Param::unnamed(Type::I64)],
            Ty::Bool => vec![Param::unnamed(Type::I1).zeroext()],
            Ty::Str => vec![Param::unnamed(Type::named("%T.CStr"))],
            Ty::List(_) => vec![Param::unnamed(Type::named("%T.CList"))],
            Ty::Option(_) => vec![Param::unnamed(Type::from(cabi_option_llvm(ty, defs)))],
            Ty::Result(_, _) => vec![Param::unnamed(Type::from(cabi_result_llvm(ty, defs)))],
            Ty::Enum(_) => vec![Param::unnamed(Type::named(
                if is_c_abi_affine_user_enum_type(ty, defs) {
                    cabi_affine_user_enum_llvm(ty, defs)
                } else {
                    cabi_scalar_user_enum_llvm(ty, defs)
                },
            ))],
            Ty::Tuple(_) => vec![Param::unnamed(Type::named(
                if is_c_abi_affine_tuple_type(ty, defs) {
                    cabi_affine_tuple_llvm(ty, defs)
                } else {
                    cabi_scalar_tuple_llvm(ty, defs)
                },
            ))],
            Ty::Struct(_) => vec![Param::unnamed(Type::named(
                if is_c_abi_affine_struct_type(ty, defs) {
                    cabi_affine_struct_llvm(ty)
                } else {
                    cabi_scalar_struct_llvm(ty)
                },
            ))],
            Ty::Vector(..) => vec![Param::unnamed(Type::named(cabi_scalar_vector_llvm(ty)))],
            _ => unreachable!("resolver restricts extern parameter types"),
        },
        "Rust" => match ty {
            Ty::Int => vec![Param::unnamed(Type::I64)],
            Ty::Bool => vec![Param::unnamed(Type::I1).zeroext()],
            Ty::Str => vec![Param::unnamed(Type::Ptr), Param::unnamed(Type::I64)],
            _ => unreachable!("resolver restricts Rust ABI parameter types"),
        },
        _ => unreachable!("resolver restricts extern ABIs"),
    }
}

fn extern_declarations(
    externs: &[mir::ExternFunction],
    target: Target,
    defs: TypeDefs<'_>,
) -> Vec<ir::Declaration> {
    let mut declarations = Vec::new();
    for function in externs {
        let abi = function.abi.as_str();
        // On the native SysV ABI a 24-byte affine aggregate (`Option[Str]`
        // D101, `Option[List[...]]` D102, affine-payload user enums D347)
        // crosses by memory: the return uses a hidden `sret` pointer and
        // parameters use `byval` copies. The wasm32 target keeps the default
        // aggregate lowering already used for `Str`/list/option views.
        let native_large_ret = target == Target::Native
            && abi == "C"
            && cabi_large_value_llvm(&function.ret_ty, defs).is_some();
        let ret = if native_large_ret {
            RetType::plain(Type::Void)
        } else {
            extern_ret_type(&function.ret_ty, defs)
        };
        let mut params = Vec::new();
        if native_large_ret {
            let ty = Type::from(cabi_large_value_llvm(&function.ret_ty, defs).unwrap());
            params.push(Param::sret(ty));
        }
        let byval = if abi == "C" {
            let param_refs: Vec<&Ty> = function.params.iter().collect();
            c_abi_native_byval_params(&param_refs, defs, target, native_large_ret)
        } else {
            vec![false; function.params.len()]
        };
        for (index, ty) in function.params.iter().enumerate() {
            if target == Target::Native && abi == "C" && byval[index] {
                params.push(Param::byval(c_abi_llvm_param_ty(ty, defs)));
                continue;
            }
            params.extend(extern_params(abi, ty, defs));
        }
        declarations.push(ir::Declaration::new(
            format!("@{}", function.name),
            ret,
            params,
        ));
    }
    declarations
}

struct Registry {
    types: HashSet<Ty>,
    ordered: Vec<Ty>,
}

/// True when a C-ABI signature (or nested list/option shape) uses scalar
/// `Option` (`Int`/`Bool` payload), requiring the `%T.COption` named type
/// (D321 covers option elements inside C-ABI lists).
fn c_abi_uses_scalar_option(ty: &Ty) -> bool {
    match ty {
        Ty::Option(inner) => {
            matches!(inner.as_ref(), Ty::Int | Ty::Bool) || c_abi_uses_scalar_option(inner)
        }
        Ty::List(inner) => c_abi_uses_scalar_option(inner),
        Ty::Result(ok, err) => c_abi_uses_scalar_option(ok) || c_abi_uses_scalar_option(err),
        _ => false,
    }
}

/// Maximum nested scalar option depth (`Option^d(Int|Bool)` for `d` in
/// `2..=4`) appearing in a C-ABI signature, requiring `%T.COptionOption`,
/// `%T.COptionOptionOption`, and at depth 4
/// `%T.COptionOptionOptionOption` (D327, D328, D363, D364).
fn c_abi_nested_scalar_option_max_depth(ty: &Ty) -> usize {
    match ty {
        Ty::Option(inner) => c_abi_nested_scalar_option_depth(ty)
            .unwrap_or(0)
            .max(c_abi_nested_scalar_option_max_depth(inner)),
        Ty::List(inner) => c_abi_nested_scalar_option_max_depth(inner),
        Ty::Result(ok, err) => {
            c_abi_nested_scalar_option_max_depth(ok).max(c_abi_nested_scalar_option_max_depth(err))
        }
        _ => 0,
    }
}

/// True when a C-ABI signature (or nested list/option shape) uses scalar
/// `Result` (`Int`/`Bool` payloads), requiring the `%T.CResult` named type
/// (D321 covers result elements inside C-ABI lists).
fn c_abi_uses_scalar_result(ty: &Ty) -> bool {
    match ty {
        Ty::Result(ok, err) => {
            (matches!(ok.as_ref(), Ty::Int | Ty::Bool)
                && matches!(err.as_ref(), Ty::Int | Ty::Bool))
                || c_abi_uses_scalar_result(ok)
                || c_abi_uses_scalar_result(err)
        }
        Ty::List(inner) | Ty::Option(inner) => c_abi_uses_scalar_result(inner),
        _ => false,
    }
}

/// True when a C-ABI signature or nested list/option/result shape contains
/// any `List[...]` (D036, D455), requiring the `%T.CList` named type.
fn c_abi_uses_list(ty: &Ty) -> bool {
    match ty {
        Ty::List(_) => true,
        Ty::Option(inner) => c_abi_uses_list(inner),
        Ty::Result(ok, err) => c_abi_uses_list(ok) || c_abi_uses_list(err),
        _ => false,
    }
}

/// True when a C-ABI signature or nested list/option shape contains
/// `Option[List[...]]` (D102, D326), requiring the `%T.COptionList` named
/// type.
fn c_abi_uses_list_option(ty: &Ty) -> bool {
    match ty {
        Ty::Option(inner) => is_c_abi_list_option_type(ty) || c_abi_uses_list_option(inner),
        Ty::List(inner) => c_abi_uses_list_option(inner),
        Ty::Result(ok, err) => c_abi_uses_list_option(ok) || c_abi_uses_list_option(err),
        _ => false,
    }
}

/// True when a C-ABI signature or list element shape uses affine
/// `Option[Str]` (D101, D323), requiring the `%T.COptionStr` named type.
fn c_abi_uses_str_option(ty: &Ty) -> bool {
    match ty {
        Ty::Option(inner) => inner.as_ref() == &Ty::Str || c_abi_uses_str_option(inner),
        Ty::List(inner) => c_abi_uses_str_option(inner),
        Ty::Result(ok, err) => c_abi_uses_str_option(ok) || c_abi_uses_str_option(err),
        _ => false,
    }
}

/// Maximum nested affine option depth (`Option^d(Str)` for `d` in
/// `2..=MAX_NESTED_OPTION_CHAIN_DEPTH`) appearing in a C-ABI signature or
/// nested list/result shape,
/// requiring dynamically emitted `%T.COption...Str` named types
/// (D368–D371).
fn c_abi_nested_str_option_max_depth(ty: &Ty) -> usize {
    match ty {
        Ty::Option(inner) => c_abi_nested_str_option_depth(ty)
            .unwrap_or(0)
            .max(c_abi_nested_str_option_max_depth(inner)),
        Ty::List(inner) => c_abi_nested_str_option_max_depth(inner),
        Ty::Result(ok, err) => {
            c_abi_nested_str_option_max_depth(ok).max(c_abi_nested_str_option_max_depth(err))
        }
        _ => 0,
    }
}

/// True when a C-ABI signature or list element shape uses affine
/// `Result[Str, Str]` (D104, D323), requiring the `%T.CResultStr` named type.
fn c_abi_uses_str_result(ty: &Ty) -> bool {
    match ty {
        Ty::Result(ok, err) => {
            (**ok == Ty::Str && **err == Ty::Str)
                || c_abi_uses_str_result(ok)
                || c_abi_uses_str_result(err)
        }
        Ty::List(inner) | Ty::Option(inner) => c_abi_uses_str_result(inner),
        _ => false,
    }
}

/// True when a C-ABI signature uses a mixed scalar/`Str` `Result` (D359),
/// requiring the `%T.CResultMixed` named type.
fn c_abi_uses_mixed_str_result(ty: &Ty) -> bool {
    if is_c_abi_mixed_str_result_type(ty) {
        return true;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => c_abi_uses_mixed_str_result(inner),
        Ty::Result(ok, err) => c_abi_uses_mixed_str_result(ok) || c_abi_uses_mixed_str_result(err),
        _ => false,
    }
}

/// True when a C-ABI signature uses `Option[Result[Int|Bool, Str]]` or
/// `Option[Result[Str, Int|Bool]]` (D366), requiring the
/// `%T.COptionMixedResult` named type.
fn c_abi_uses_mixed_result_option(ty: &Ty) -> bool {
    if is_c_abi_mixed_result_option_type(ty) {
        return true;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => c_abi_uses_mixed_result_option(inner),
        Ty::Result(ok, err) => {
            c_abi_uses_mixed_result_option(ok) || c_abi_uses_mixed_result_option(err)
        }
        _ => false,
    }
}

/// True when a C-ABI signature uses `Option[Result[Str, Str]]` (D367),
/// requiring the `%T.COptionStrResult` named type.
fn c_abi_uses_str_result_option(ty: &Ty) -> bool {
    if is_c_abi_str_result_option_type(ty) {
        return true;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => c_abi_uses_str_result_option(inner),
        Ty::Result(ok, err) => {
            c_abi_uses_str_result_option(ok) || c_abi_uses_str_result_option(err)
        }
        _ => false,
    }
}

/// True when a C-ABI signature uses `Result[Option[Str], Option[Str]]`
/// (D372), requiring the `%T.CResultOptionStr` named type.
fn c_abi_uses_option_str_result(ty: &Ty) -> bool {
    if is_c_abi_option_str_result_type(ty) {
        return true;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => c_abi_uses_option_str_result(inner),
        Ty::Result(ok, err) => {
            c_abi_uses_option_str_result(ok) || c_abi_uses_option_str_result(err)
        }
        _ => false,
    }
}

/// True when a C-ABI signature uses
/// `Option[Result[Option[Str], Str]]`,
/// `Option[Result[Str, Option[Str]]]`, or
/// `Option[Result[Option[Str], Option[Str]]]` (D374), requiring the
/// `%T.COptionOptionStrResult` named type.
fn c_abi_uses_option_str_result_option(ty: &Ty) -> bool {
    if is_c_abi_option_str_result_option_type(ty) {
        return true;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => c_abi_uses_option_str_result_option(inner),
        Ty::Result(ok, err) => {
            c_abi_uses_option_str_result_option(ok) || c_abi_uses_option_str_result_option(err)
        }
        _ => false,
    }
}

/// Collect scalar user-enum named-type uses (D418): zero/one-field enums use
/// the legacy `%T.CEnum` row, while multi-field enums use `%T.CEnum_<Name>`
/// sized to `1 + max_fields` words.
fn collect_scalar_user_enum_uses(
    ty: &Ty,
    defs: TypeDefs<'_>,
    legacy: &mut bool,
    wide: &mut BTreeSet<(String, usize)>,
) {
    match ty {
        Ty::Enum(_) if is_c_abi_scalar_user_enum_type(ty, defs) => {
            let max_fields = c_abi_scalar_user_enum_max_fields(ty, defs).expect("validated enum");
            if c_abi_scalar_user_enum_is_memory(max_fields) {
                let Ty::Enum(name) = ty else { unreachable!() };
                wide.insert((name.clone(), max_fields));
            } else {
                *legacy = true;
            }
        }
        Ty::Struct(name)
            if is_c_abi_affine_struct_type(ty, defs) || is_c_abi_scalar_struct_type(ty, defs) =>
        {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_scalar_user_enum_uses(&field.ty, defs, legacy, wide);
                }
            }
        }
        Ty::Enum(name)
            if is_c_abi_affine_user_enum_type(ty, defs)
                || is_c_abi_scalar_user_enum_type(ty, defs) =>
        {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_scalar_user_enum_uses(field, defs, legacy, wide);
                    }
                }
            }
        }
        Ty::Tuple(elems)
            if is_c_abi_affine_tuple_type(ty, defs)
                || is_c_abi_scalar_tuple_type_with_defs(ty, defs) =>
        {
            for elem in elems {
                collect_scalar_user_enum_uses(elem, defs, legacy, wide);
            }
        }
        Ty::List(inner) | Ty::Option(inner) => {
            collect_scalar_user_enum_uses(inner, defs, legacy, wide);
        }
        Ty::Result(ok, err) => {
            collect_scalar_user_enum_uses(ok, defs, legacy, wide);
            collect_scalar_user_enum_uses(err, defs, legacy, wide);
        }
        _ => {}
    }
}

/// Named C-ABI row type for an affine user enum (D346, D431): rows that fit
/// the legacy three-word `%T.CEnumAffine` shape keep that name, while wider
/// multi-field rows use `%T.CEnumAffine_<Name> = { i64, ... }` sized to
/// `1 + max flattened payload words`.
fn cabi_affine_user_enum_llvm(ty: &Ty, defs: TypeDefs<'_>) -> String {
    let words = c_abi_affine_user_enum_c_words(ty, defs)
        .expect("C ABI affine user enum conversion requires an affine user enum");
    if words == 3 {
        "%T.CEnumAffine".to_string()
    } else {
        let Ty::Enum(name) = ty else {
            unreachable!("affine user enum type expected")
        };
        format!("%T.CEnumAffine_{name}")
    }
}

/// True when an enum-shaped payload side contains an affine user enum
/// anywhere in its nested `Option`/`Result` structure (D432): forward
/// conversions must then branch with `cond_br` so an inactive `None` or
/// short-side payload is never cloned or consumed.
fn enum_payload_side_contains_affine(ty: &Ty, defs: TypeDefs<'_>) -> bool {
    match ty {
        Ty::Str => true,
        Ty::Enum(_) => is_c_abi_affine_user_enum_type(ty, defs),
        Ty::Struct(_) => is_c_abi_affine_struct_type(ty, defs),
        Ty::Tuple(_) => is_c_abi_affine_tuple_type(ty, defs),
        Ty::List(_) => true,
        Ty::Option(inner) => enum_payload_side_contains_affine(inner, defs),
        Ty::Result(ok, err) => {
            enum_payload_side_contains_affine(ok, defs)
                || enum_payload_side_contains_affine(err, defs)
        }
        _ => false,
    }
}

/// Collect affine user-enum C-row named-type uses (D431): rows that fit the
/// legacy three-word `%T.CEnumAffine` row mark `legacy`, while wider rows
/// record `%T.CEnumAffine_<Name>` sized to their C word count.
fn collect_affine_user_enum_uses(
    ty: &Ty,
    defs: TypeDefs<'_>,
    legacy: &mut bool,
    wide: &mut BTreeMap<String, usize>,
) {
    match ty {
        Ty::Enum(name) if is_c_abi_affine_user_enum_type(ty, defs) => {
            let words = c_abi_affine_user_enum_c_words(ty, defs).expect("validated affine enum");
            if words == 3 {
                *legacy = true;
            } else {
                wide.insert(name.clone(), words);
            }
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_affine_user_enum_uses(field, defs, legacy, wide);
                    }
                }
            }
        }
        Ty::Enum(name) if is_c_abi_scalar_user_enum_type(ty, defs) => {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_affine_user_enum_uses(field, defs, legacy, wide);
                    }
                }
            }
        }
        Ty::Struct(name) if is_c_abi_affine_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_affine_user_enum_uses(&field.ty, defs, legacy, wide);
                }
            }
        }
        Ty::Struct(name) if is_c_abi_scalar_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_affine_user_enum_uses(&field.ty, defs, legacy, wide);
                }
            }
        }
        Ty::Tuple(elems) if is_c_abi_affine_tuple_type(ty, defs) => {
            for elem in elems {
                collect_affine_user_enum_uses(elem, defs, legacy, wide);
            }
        }
        Ty::List(inner) | Ty::Option(inner) => {
            collect_affine_user_enum_uses(inner, defs, legacy, wide);
        }
        Ty::Result(ok, err) => {
            collect_affine_user_enum_uses(ok, defs, legacy, wide);
            collect_affine_user_enum_uses(err, defs, legacy, wide);
        }
        _ => {}
    }
}

/// Collect tuple-payload `Option[T]` named-type uses (D351, D420): narrow
/// two-element payloads use the legacy `%T.COptionTuple` row, while wider
/// scalar tuples use `%T.COptionTuple_<N>` sized to `1 + N` words.
fn collect_tuple_option_type_uses(
    ty: &Ty,
    legacy: &mut bool,
    wide: &mut BTreeMap<String, usize>,
    defs: TypeDefs<'_>,
) {
    if is_c_abi_tuple_option_type(ty) {
        if let Some(words) = c_abi_tuple_option_c_words(ty, defs) {
            if words == 3 {
                *legacy = true;
            } else {
                wide.insert(cabi_tuple_option_llvm_name(ty, defs), words);
            }
        }
        return;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_tuple_option_type_uses(inner, legacy, wide, defs);
        }
        Ty::Result(ok, err) => {
            collect_tuple_option_type_uses(ok, legacy, wide, defs);
            collect_tuple_option_type_uses(err, legacy, wide, defs);
        }
        _ => {}
    }
}

/// Collect tuple-payload `Result[T1, T2]` named-type uses (D351, D420):
/// narrow two-element payloads use the legacy `%T.CResultTuple` row, while
/// wider scalar tuples use `%T.CResultTuple_<Ok>_<Err>` sized to
/// `1 + max(ok words, err words)`.
fn collect_tuple_result_type_uses(
    ty: &Ty,
    legacy: &mut bool,
    wide: &mut BTreeMap<String, usize>,
    defs: TypeDefs<'_>,
) {
    if is_c_abi_tuple_result_type(ty) {
        if let Some(words) = c_abi_tuple_result_c_words(ty, defs) {
            if words == 3 {
                *legacy = true;
            } else {
                wide.insert(cabi_tuple_result_llvm_name(ty, defs), words);
            }
        }
        return;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_tuple_result_type_uses(inner, legacy, wide, defs);
        }
        Ty::Result(ok, err) => {
            collect_tuple_result_type_uses(ok, legacy, wide, defs);
            collect_tuple_result_type_uses(err, legacy, wide, defs);
        }
        _ => {}
    }
}

/// Collect vector-payload `Option[V]` named-type uses (D421): every scalar
/// vector payload uses `%T.COptionVector_<N>` sized to
/// `1 + max(2, N)` words.
fn collect_vector_option_type_uses(ty: &Ty, wide: &mut BTreeMap<String, usize>) {
    if is_c_abi_vector_option_type(ty) {
        if let Some(words) = c_abi_vector_option_c_words(ty) {
            wide.insert(cabi_vector_option_llvm_name(ty), words);
        }
        return;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_vector_option_type_uses(inner, wide);
        }
        Ty::Result(ok, err) => {
            collect_vector_option_type_uses(ok, wide);
            collect_vector_option_type_uses(err, wide);
        }
        _ => {}
    }
}

/// Collect vector-payload `Result[V1, V2]` named-type uses (D421): every
/// scalar vector payload uses `%T.CResultVector_<Ok>_<Err>` sized to
/// `1 + max(max(2, ok lanes), max(2, err lanes))` words.
fn collect_vector_result_type_uses(ty: &Ty, wide: &mut BTreeMap<String, usize>) {
    if is_c_abi_vector_result_type(ty) {
        if let Some(words) = c_abi_vector_result_c_words(ty) {
            wide.insert(cabi_vector_result_llvm_name(ty), words);
        }
        return;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_vector_result_type_uses(inner, wide);
        }
        Ty::Result(ok, err) => {
            collect_vector_result_type_uses(ok, wide);
            collect_vector_result_type_uses(err, wide);
        }
        _ => {}
    }
}

/// Collect struct-payload `Option[S]` named-type uses (D355, D420): narrow
/// one-/two-field payloads use the legacy `%T.COptionStruct` row, while wider
/// scalar structs use `%T.COptionStruct_<Name>` sized to `1 + struct C words`.
fn collect_struct_option_type_uses(
    ty: &Ty,
    defs: TypeDefs<'_>,
    legacy: &mut bool,
    wide: &mut BTreeMap<String, usize>,
) {
    if is_c_abi_struct_option_type(ty) {
        if let Some(words) = c_abi_struct_option_c_words(ty, defs) {
            if words == 3 {
                *legacy = true;
            } else {
                wide.insert(cabi_struct_option_llvm_name(ty, defs), words);
            }
        }
        return;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_struct_option_type_uses(inner, defs, legacy, wide);
        }
        Ty::Result(ok, err) => {
            collect_struct_option_type_uses(ok, defs, legacy, wide);
            collect_struct_option_type_uses(err, defs, legacy, wide);
        }
        _ => {}
    }
}

/// Collect struct-payload `Result[S1, S2]` named-type uses (D355, D420):
/// narrow payloads use the legacy `%T.CResultStruct` row, while wider scalar
/// structs use `%T.CResultStruct_<Ok>_<Err>` sized to
/// `1 + max(ok C words, err C words)`.
fn collect_struct_result_type_uses(
    ty: &Ty,
    defs: TypeDefs<'_>,
    legacy: &mut bool,
    wide: &mut BTreeMap<String, usize>,
) {
    if is_c_abi_struct_result_type(ty) {
        if let Some(words) = c_abi_struct_result_c_words(ty, defs) {
            if words == 3 {
                *legacy = true;
            } else {
                wide.insert(cabi_struct_result_llvm_name(ty, defs), words);
            }
        }
        return;
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_struct_result_type_uses(inner, defs, legacy, wide);
        }
        Ty::Result(ok, err) => {
            collect_struct_result_type_uses(ok, defs, legacy, wide);
            collect_struct_result_type_uses(err, defs, legacy, wide);
        }
        _ => {}
    }
}

/// Collect enum-payload `Option[P]` named-type uses (D357, D419, D425):
/// narrow payloads use the legacy `%T.COptionEnum` three-word row, while
/// wider payloads use `%T.COptionEnum_<tag>` sized to `1 + payload C words`.
/// Nested enum-shaped payloads are collected recursively so inner row types
/// are declared whenever the outer conversion references them.
fn collect_enum_option_type_uses(
    ty: &Ty,
    defs: TypeDefs<'_>,
    legacy: &mut bool,
    wide: &mut BTreeMap<String, usize>,
) {
    if is_c_abi_enum_option_type(ty) {
        if let Some(words) = c_abi_enum_option_c_words(ty, defs) {
            if words == 3 {
                *legacy = true;
            } else {
                wide.insert(cabi_enum_option_llvm_name(ty, defs), words);
            }
        }
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_enum_option_type_uses(inner, defs, legacy, wide);
        }
        Ty::Result(ok, err) => {
            collect_enum_option_type_uses(ok, defs, legacy, wide);
            collect_enum_option_type_uses(err, defs, legacy, wide);
        }
        _ => {}
    }
}

/// Collect enum-payload `Result[P, Q]` named-type uses (D357, D419, D425):
/// narrow payloads use the legacy `%T.CResultEnum` three-word row, while
/// wider payloads use `%T.CResultEnum_<Ok>_<Err>` sized to
/// `1 + max(ok C words, err C words)`. Nested enum-shaped payloads are
/// collected recursively so inner row types are declared whenever needed.
fn collect_enum_result_type_uses(
    ty: &Ty,
    defs: TypeDefs<'_>,
    legacy: &mut bool,
    wide: &mut BTreeMap<String, usize>,
) {
    if is_c_abi_enum_result_type(ty) {
        if let Some(words) = c_abi_enum_result_c_words(ty, defs) {
            if words == 3 {
                *legacy = true;
            } else {
                wide.insert(cabi_enum_result_llvm_name(ty, defs), words);
            }
        }
    }
    match ty {
        Ty::List(inner) | Ty::Option(inner) => {
            collect_enum_result_type_uses(inner, defs, legacy, wide);
        }
        Ty::Result(ok, err) => {
            collect_enum_result_type_uses(ok, defs, legacy, wide);
            collect_enum_result_type_uses(err, defs, legacy, wide);
        }
        _ => {}
    }
}

/// Collect every scalar-field user struct name used by a C-ABI type.
fn collect_c_abi_scalar_structs(ty: &Ty, defs: TypeDefs<'_>, set: &mut HashSet<String>) {
    match ty {
        Ty::Struct(name) if is_c_abi_scalar_struct_type(ty, defs) => {
            if set.insert(name.clone()) {
                if let Some(def) = defs.struct_def(name) {
                    for field in &def.fields {
                        collect_c_abi_scalar_structs(&field.ty, defs, set);
                    }
                }
            }
        }
        Ty::Struct(name) if is_c_abi_affine_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_scalar_structs(&field.ty, defs, set);
                }
            }
        }
        Ty::Enum(name)
            if is_c_abi_scalar_user_enum_type(ty, defs)
                || is_c_abi_affine_user_enum_type(ty, defs) =>
        {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_c_abi_scalar_structs(field, defs, set);
                    }
                }
            }
        }
        Ty::Tuple(elems)
            if is_c_abi_affine_tuple_type(ty, defs)
                || is_c_abi_scalar_tuple_type_with_defs(ty, defs) =>
        {
            for elem in elems {
                collect_c_abi_scalar_structs(elem, defs, set);
            }
        }
        Ty::List(inner) | Ty::Option(inner) => collect_c_abi_scalar_structs(inner, defs, set),
        Ty::Result(ok, err) => {
            collect_c_abi_scalar_structs(ok, defs, set);
            collect_c_abi_scalar_structs(err, defs, set);
        }
        _ => {}
    }
}

/// Collect every affine user struct name used by a C-ABI type (D426).
fn collect_c_abi_affine_structs(ty: &Ty, defs: TypeDefs<'_>, set: &mut HashSet<String>) {
    match ty {
        Ty::Struct(name) if is_c_abi_affine_struct_type(ty, defs) => {
            set.insert(name.clone());
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_affine_structs(&field.ty, defs, set);
                }
            }
        }
        Ty::Struct(name) if is_c_abi_scalar_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_affine_structs(&field.ty, defs, set);
                }
            }
        }
        Ty::Enum(name)
            if is_c_abi_scalar_user_enum_type(ty, defs)
                || is_c_abi_affine_user_enum_type(ty, defs) =>
        {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_c_abi_affine_structs(field, defs, set);
                    }
                }
            }
        }
        Ty::Tuple(elems) if is_c_abi_affine_tuple_type(ty, defs) => {
            for elem in elems {
                collect_c_abi_affine_structs(elem, defs, set);
            }
        }
        Ty::List(inner) | Ty::Option(inner) => collect_c_abi_affine_structs(inner, defs, set),
        Ty::Result(ok, err) => {
            collect_c_abi_affine_structs(ok, defs, set);
            collect_c_abi_affine_structs(err, defs, set);
        }
        _ => {}
    }
}

/// Collect every scalar structural tuple flattened width used by a C-ABI
/// type (D417, D423).
fn collect_c_abi_scalar_tuples(ty: &Ty, defs: TypeDefs<'_>, set: &mut HashSet<usize>) {
    match ty {
        Ty::Tuple(_) if is_c_abi_scalar_tuple_type_with_defs(ty, defs) => {
            set.insert(crate::abi::c_abi_scalar_tuple_arity(ty, defs));
        }
        Ty::Struct(name) if is_c_abi_scalar_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_scalar_tuples(&field.ty, defs, set);
                }
            }
        }
        Ty::Struct(name) if is_c_abi_affine_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_scalar_tuples(&field.ty, defs, set);
                }
            }
        }
        Ty::Enum(name)
            if is_c_abi_scalar_user_enum_type(ty, defs)
                || is_c_abi_affine_user_enum_type(ty, defs) =>
        {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_c_abi_scalar_tuples(field, defs, set);
                    }
                }
            }
        }
        Ty::Tuple(elems) if is_c_abi_affine_tuple_type(ty, defs) => {
            for elem in elems {
                collect_c_abi_scalar_tuples(elem, defs, set);
            }
        }
        Ty::List(inner) | Ty::Option(inner) => collect_c_abi_scalar_tuples(inner, defs, set),
        Ty::Result(ok, err) => {
            collect_c_abi_scalar_tuples(ok, defs, set);
            collect_c_abi_scalar_tuples(err, defs, set);
        }
        _ => {}
    }
}

/// Collect every affine structural tuple flattened C word count used by a
/// C-ABI type (D428, D441).
fn collect_c_abi_affine_tuples(ty: &Ty, defs: TypeDefs<'_>, set: &mut HashSet<usize>) {
    match ty {
        Ty::Tuple(elems) if is_c_abi_affine_tuple_type(ty, defs) => {
            set.insert(crate::abi::c_abi_tuple_c_words(ty, defs).expect("affine tuple words"));
            for elem in elems {
                collect_c_abi_affine_tuples(elem, defs, set);
            }
        }
        Ty::Struct(name) if is_c_abi_affine_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_affine_tuples(&field.ty, defs, set);
                }
            }
        }
        Ty::Enum(name)
            if is_c_abi_scalar_user_enum_type(ty, defs)
                || is_c_abi_affine_user_enum_type(ty, defs) =>
        {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_c_abi_affine_tuples(field, defs, set);
                    }
                }
            }
        }
        Ty::List(inner) | Ty::Option(inner) => collect_c_abi_affine_tuples(inner, defs, set),
        Ty::Result(ok, err) => {
            collect_c_abi_affine_tuples(ok, defs, set);
            collect_c_abi_affine_tuples(err, defs, set);
        }
        _ => {}
    }
}

/// Collect every scalar-vector lane count used by a C-ABI type (D415).
fn collect_c_abi_scalar_vectors(ty: &Ty, defs: TypeDefs<'_>, set: &mut HashSet<u32>) {
    match ty {
        Ty::Vector(_, lanes) if is_c_abi_scalar_vector_type(ty) => {
            set.insert(*lanes);
        }
        Ty::Struct(name) if is_c_abi_scalar_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_scalar_vectors(&field.ty, defs, set);
                }
            }
        }
        Ty::Struct(name) if is_c_abi_affine_struct_type(ty, defs) => {
            if let Some(def) = defs.struct_def(name) {
                for field in &def.fields {
                    collect_c_abi_scalar_vectors(&field.ty, defs, set);
                }
            }
        }
        Ty::Enum(name)
            if is_c_abi_scalar_user_enum_type(ty, defs)
                || is_c_abi_affine_user_enum_type(ty, defs) =>
        {
            if let Some(def) = defs.enum_def(name) {
                for variant in &def.variants {
                    for field in &variant.fields {
                        collect_c_abi_scalar_vectors(field, defs, set);
                    }
                }
            }
        }
        Ty::Tuple(elems)
            if is_c_abi_affine_tuple_type(ty, defs)
                || is_c_abi_scalar_tuple_type_with_defs(ty, defs) =>
        {
            for elem in elems {
                collect_c_abi_scalar_vectors(elem, defs, set);
            }
        }
        Ty::List(inner) | Ty::Option(inner) => collect_c_abi_scalar_vectors(inner, defs, set),
        Ty::Result(ok, err) => {
            collect_c_abi_scalar_vectors(ok, defs, set);
            collect_c_abi_scalar_vectors(err, defs, set);
        }
        _ => {}
    }
}

fn collect_c_abi_list_enum_elems(ty: &Ty, defs: TypeDefs<'_>, set: &mut HashSet<Ty>) {
    let Ty::List(inner) = ty else {
        return;
    };
    match inner.as_ref() {
        Ty::Option(_) | Ty::Result(_, _) if is_c_abi_list_element_type(inner) => {
            collect_ty(inner, defs, set)
        }
        Ty::Tuple(_) if is_c_abi_tuple_type(inner) => collect_ty(inner, defs, set),
        Ty::List(_) => collect_c_abi_list_enum_elems(inner, defs, set),
        _ => {}
    }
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
            } else {
                collect_c_abi_list_enum_elems(&function.ret_ty, defs, &mut types);
            }
            for ty in &function.params {
                if is_c_abi_option_type(ty) || is_c_abi_result_type(ty) {
                    collect_ty(ty, defs, &mut types);
                } else {
                    collect_c_abi_list_enum_elems(ty, defs, &mut types);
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
        Ty::Int | Ty::Bool | Ty::None | Ty::Vector(_, _) => return,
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
        Ty::Tuple(elems) => {
            for elem in elems {
                collect_ty(elem, defs, set);
            }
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
        Ty::Int | Ty::Bool | Ty::Str | Ty::None | Ty::Vector(_, _) => {}
        Ty::Generic(name, _) => unreachable!("generic type `{name}` escaped monomorphization"),
        Ty::Param(name) => unreachable!("type parameter `{name}` escaped monomorphization"),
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
        Ty::Int | Ty::Bool | Ty::None | Ty::List(_) | Ty::Str | Ty::Vector(_, _) => Vec::new(),
        Ty::Generic(name, _) => unreachable!("generic type `{name}` escaped monomorphization"),
        Ty::Param(name) => unreachable!("type parameter `{name}` escaped monomorphization"),
        Ty::Option(inner) => vec![(**inner).clone()],
        Ty::Result(ok, err) => vec![(**ok).clone(), (**err).clone()],
        Ty::Tuple(elems) => elems.clone(),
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

fn emit_type_defs(registry: &Registry, defs: TypeDefs<'_>, out: &mut Vec<NamedType>) {
    let _ = registry.types.len();
    for ty in &registry.ordered {
        match ty {
            Ty::List(_) => {
                out.push(NamedType::new(
                    llvm_ty_name(ty),
                    Type::Struct(vec![Type::Ptr, Type::I64]),
                ));
            }
            Ty::Option(inner) => {
                let key = ty_key(ty);
                let inner_ll = octo_type(inner);
                out.push(NamedType::new(
                    format!("%T.P_{key}_0"),
                    Type::Struct(vec![inner_ll]),
                ));
                out.push(NamedType::new(
                    format!("%T.P_{key}_1"),
                    Type::Struct(vec![]),
                ));
                out.push(NamedType::new(
                    llvm_ty_name(ty),
                    Type::Struct(vec![
                        Type::I64,
                        Type::named(format!("%T.P_{key}_0")),
                        Type::named(format!("%T.P_{key}_1")),
                    ]),
                ));
            }
            Ty::Result(ok, err) => {
                let key = ty_key(ty);
                let ok_ll = octo_type(ok);
                let err_ll = octo_type(err);
                out.push(NamedType::new(
                    format!("%T.P_{key}_0"),
                    Type::Struct(vec![ok_ll]),
                ));
                out.push(NamedType::new(
                    format!("%T.P_{key}_1"),
                    Type::Struct(vec![err_ll]),
                ));
                out.push(NamedType::new(
                    llvm_ty_name(ty),
                    Type::Struct(vec![
                        Type::I64,
                        Type::named(format!("%T.P_{key}_0")),
                        Type::named(format!("%T.P_{key}_1")),
                    ]),
                ));
            }
            Ty::Tuple(elems) => {
                let fields = elems.iter().map(octo_type).collect::<Vec<_>>();
                out.push(NamedType::new(llvm_ty_name(ty), Type::Struct(fields)));
            }
            Ty::Struct(name) => {
                let fields = defs
                    .struct_def(name)
                    .map(|d| {
                        d.fields
                            .iter()
                            .map(|f| octo_type(&f.ty))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default();
                out.push(NamedType::new(llvm_ty_name(ty), Type::Struct(fields)));
            }
            Ty::Enum(name) => {
                let key = ty_key(ty);
                let variants = defs.variants(ty).unwrap_or_default();
                for (index, (_, fields)) in variants.iter().enumerate() {
                    let fields_ll = fields.iter().map(octo_type).collect::<Vec<_>>();
                    out.push(NamedType::new(
                        format!("%T.P_{key}_{index}"),
                        Type::Struct(fields_ll),
                    ));
                }
                let payloads = (0..variants.len())
                    .map(|i| Type::named(format!("%T.P_{key}_{i}")))
                    .collect::<Vec<_>>();
                let mut fields = vec![Type::I64];
                fields.extend(payloads);
                debug_assert!(!name.is_empty());
                out.push(NamedType::new(llvm_ty_name(ty), Type::Struct(fields)));
            }
            Ty::Int | Ty::Bool | Ty::Str | Ty::None | Ty::Vector(_, _) => {}
            Ty::Generic(name, _) => unreachable!("generic type `{name}` escaped monomorphization"),
            Ty::Param(name) => unreachable!("type parameter `{name}` escaped monomorphization"),
        }
    }
}

struct HelperBuilder {
    function: ir::Function,
    temp: u64,
    label: u64,
}

impl HelperBuilder {
    fn new(name: String, ret: ir::RetType, param_ty: ir::Type, internal: bool) -> Self {
        let mut function = ir::Function::new(name, ret);
        if internal {
            function.linkage = ir::Linkage::Internal;
        }
        function.params.push(ir::Param::named(param_ty, "%v"));
        Self {
            function,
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
    fn ins(&mut self, instruction: ir::Instruction) {
        self.function
            .blocks
            .last_mut()
            .expect("helper instruction outside block")
            .instructions
            .push(instruction);
    }
    fn begin(&mut self, label: &str) {
        self.function.blocks.push(ir::Block::new(label));
    }
    fn finish(self) -> ir::Function {
        self.function
    }
}

fn octo_type(ty: &Ty) -> ir::Type {
    match ty {
        Ty::Vector(inner, lanes) => {
            let elem = match inner.as_ref() {
                Ty::Int => ir::Type::I64,
                Ty::Bool => ir::Type::I1,
                _ => unreachable!("resolver restricts vector element types"),
            };
            ir::Type::vector(*lanes, elem)
        }
        _ => ir::Type::from(llvm_ty_name(ty)),
    }
}

fn vector_elem_ir_type(elem: &Ty) -> ir::Type {
    match elem {
        Ty::Int => ir::Type::I64,
        Ty::Bool => ir::Type::I1,
        _ => unreachable!("resolver restricts vector element types"),
    }
}

fn vector_ir_type(elem: &Ty, lanes: u32) -> ir::Type {
    ir::Type::vector(lanes, vector_elem_ir_type(elem))
}

/// Canonical textual LLVM vector type used by both lowering and D407 recipe
/// emissions so plans cannot drift from emitted IR.
pub(crate) fn vector_type_text(elem: &Ty, lanes: u32) -> String {
    let elem = match elem {
        Ty::Int => "i64",
        Ty::Bool => "i1",
        _ => unreachable!("resolver restricts vector element types"),
    };
    format!("<{lanes} x {elem}>")
}

fn emit_drop_helper(ty: &Ty, defs: TypeDefs<'_>, internal: bool) -> ir::Function {
    let key = ty_key(ty);
    let ty_ll = octo_type(ty);
    let mut b = HelperBuilder::new(
        format!("@octo_drop_{key}"),
        ir::RetType::plain(ir::Type::Void),
        ty_ll.clone(),
        internal,
    );
    b.begin("entry");
    match ty {
        Ty::Str => {
            let owned = b.temp();
            b.ins(ir::Instruction::extract_value(
                owned.clone(),
                ir::Type::named("%T.Str"),
                Value::local("%v"),
                2,
            ));
            let yes = b.label("owned");
            let done = b.label("done");
            b.ins(ir::Instruction::cond_br(owned, yes.clone(), done.clone()));
            b.begin(&yes);
            let ptr = b.temp();
            b.ins(ir::Instruction::extract_value(
                ptr.clone(),
                ir::Type::named("%T.Str"),
                Value::local("%v"),
                0,
            ));
            b.ins(ir::Instruction::call(
                None,
                ir::RetType::plain(ir::Type::Void),
                Value::global("octo_free"),
                vec![ir::CallArg::new(ir::Type::Ptr, ptr)],
            ));
            b.ins(ir::Instruction::br(done.clone()));
            b.begin(&done);
            b.ins(ir::Instruction::ret(ir::Type::Void, None));
        }
        Ty::List(inner) => {
            let ptr = b.temp();
            b.ins(ir::Instruction::extract_value(
                ptr.clone(),
                ty_ll.clone(),
                Value::local("%v"),
                0,
            ));
            if defs.is_copy(inner) {
                b.ins(ir::Instruction::call(
                    None,
                    ir::RetType::plain(ir::Type::Void),
                    Value::global("octo_free"),
                    vec![ir::CallArg::new(ir::Type::Ptr, ptr)],
                ));
                b.ins(ir::Instruction::ret(ir::Type::Void, None));
            } else {
                let len = b.temp();
                b.ins(ir::Instruction::extract_value(
                    len.clone(),
                    ty_ll.clone(),
                    Value::local("%v"),
                    1,
                ));
                let idx = b.temp();
                b.ins(ir::Instruction::alloca(idx.clone(), ir::Type::I64));
                b.ins(ir::Instruction::store(
                    ir::Type::I64,
                    Value::int(0),
                    idx.clone(),
                ));
                let loop_label = b.label("loop");
                b.ins(ir::Instruction::br(loop_label.clone()));
                b.begin(&loop_label);
                let i = b.temp();
                b.ins(ir::Instruction::load(i.clone(), ir::Type::I64, idx.clone()));
                let cond = b.temp();
                b.ins(ir::Instruction::icmp(
                    cond.clone(),
                    ir::CmpPred::Slt,
                    ir::Type::I64,
                    i.clone(),
                    len,
                ));
                let body = b.label("body");
                let done = b.label("done");
                b.ins(ir::Instruction::cond_br(cond, body.clone(), done.clone()));
                b.begin(&body);
                let elem_ll = octo_type(inner);
                let ep = b.temp();
                b.ins(ir::Instruction::gep(
                    ep.clone(),
                    elem_ll.clone(),
                    ptr.clone(),
                    vec![(ir::Type::I64, Value::from(i.clone()))],
                ));
                let elem = b.temp();
                b.ins(ir::Instruction::load(elem.clone(), elem_ll.clone(), ep));
                b.ins(ir::Instruction::call(
                    None,
                    ir::RetType::plain(ir::Type::Void),
                    Value::global(format!("@octo_drop_{}", ty_key(inner))),
                    vec![ir::CallArg::new(elem_ll, elem)],
                ));
                let next = b.temp();
                b.ins(ir::Instruction::binary(
                    next.clone(),
                    ir::BinaryOp::Add,
                    ir::Type::I64,
                    i,
                    Value::int(1),
                ));
                b.ins(ir::Instruction::store(ir::Type::I64, next, idx.clone()));
                b.ins(ir::Instruction::br(loop_label));
                b.begin(&done);
                b.ins(ir::Instruction::call(
                    None,
                    ir::RetType::plain(ir::Type::Void),
                    Value::global("octo_free"),
                    vec![ir::CallArg::new(ir::Type::Ptr, ptr)],
                ));
                b.ins(ir::Instruction::ret(ir::Type::Void, None));
            }
        }
        Ty::Tuple(elems) => {
            for (index, field_ty) in elems.iter().enumerate() {
                if !defs.is_copy(field_ty) {
                    let field_ll = octo_type(field_ty);
                    let fv = b.temp();
                    b.ins(ir::Instruction::extract_value(
                        fv.clone(),
                        ty_ll.clone(),
                        Value::local("%v"),
                        index as u32,
                    ));
                    b.ins(ir::Instruction::call(
                        None,
                        ir::RetType::plain(ir::Type::Void),
                        Value::global(format!("@octo_drop_{}", ty_key(field_ty))),
                        vec![ir::CallArg::new(field_ll, fv)],
                    ));
                }
            }
            b.ins(ir::Instruction::ret(ir::Type::Void, None));
        }
        Ty::Struct(name) => {
            if let Some(def) = defs.struct_def(name) {
                for (index, field) in def.fields.iter().enumerate() {
                    if !defs.is_copy(&field.ty) {
                        let field_ll = octo_type(&field.ty);
                        let fv = b.temp();
                        b.ins(ir::Instruction::extract_value(
                            fv.clone(),
                            ty_ll.clone(),
                            Value::local("%v"),
                            index as u32,
                        ));
                        b.ins(ir::Instruction::call(
                            None,
                            ir::RetType::plain(ir::Type::Void),
                            Value::global(format!("@octo_drop_{}", ty_key(&field.ty))),
                            vec![ir::CallArg::new(field_ll, fv)],
                        ));
                    }
                }
            }
            b.ins(ir::Instruction::ret(ir::Type::Void, None));
        }
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            let variants = defs.variants(ty).unwrap_or_default();
            let tag = b.temp();
            b.ins(ir::Instruction::extract_value(
                tag.clone(),
                ty_ll.clone(),
                Value::local("%v"),
                0,
            ));
            let done = b.label("done");
            let last = variants.len().saturating_sub(1);
            for (index, (_, fields)) in variants.iter().enumerate() {
                let case = b.label("case");
                if index < last {
                    let cmp = b.temp();
                    b.ins(ir::Instruction::icmp(
                        cmp.clone(),
                        ir::CmpPred::Eq,
                        ir::Type::I64,
                        tag.clone(),
                        Value::from(index.clone()),
                    ));
                    let next = b.label("next");
                    b.ins(ir::Instruction::cond_br(cmp, case.clone(), next.clone()));
                    b.begin(&case);
                    emit_enum_drop_fields(&mut b, ty, &ty_ll, index, fields, defs);
                    b.ins(ir::Instruction::br(done.clone()));
                    b.begin(&next);
                } else {
                    b.ins(ir::Instruction::br(case.clone()));
                    b.begin(&case);
                    emit_enum_drop_fields(&mut b, ty, &ty_ll, index, fields, defs);
                    b.ins(ir::Instruction::br(done.clone()));
                }
            }
            b.begin(&done);
            b.ins(ir::Instruction::ret(ir::Type::Void, None));
        }
        Ty::Int | Ty::Bool | Ty::None | Ty::Vector(_, _) => {
            b.ins(ir::Instruction::ret(ir::Type::Void, None));
        }
        Ty::Generic(name, _) => unreachable!("generic type `{name}` escaped monomorphization"),
        Ty::Param(name) => unreachable!("type parameter `{name}` escaped monomorphization"),
    }
    b.finish()
}

fn emit_enum_drop_fields(
    b: &mut HelperBuilder,
    ty: &Ty,
    ty_ll: &ir::Type,
    variant: usize,
    fields: &[Ty],
    defs: TypeDefs<'_>,
) {
    let key = ty_key(ty);
    let payload_ll = ir::Type::named(format!("%T.P_{key}_{variant}"));
    let payload = b.temp();
    b.ins(ir::Instruction::extract_value(
        payload.clone(),
        ty_ll.clone(),
        Value::local("%v"),
        (variant + 1) as u32,
    ));
    for (index, field_ty) in fields.iter().enumerate() {
        if !defs.is_copy(field_ty) {
            let field_ll = octo_type(field_ty);
            let fv = b.temp();
            b.ins(ir::Instruction::extract_value(
                fv.clone(),
                payload_ll.clone(),
                payload.clone(),
                index as u32,
            ));
            b.ins(ir::Instruction::call(
                None,
                ir::RetType::plain(ir::Type::Void),
                Value::global(format!("@octo_drop_{}", ty_key(field_ty))),
                vec![ir::CallArg::new(field_ll, fv)],
            ));
        }
    }
}

fn emit_clone_helper(ty: &Ty, defs: TypeDefs<'_>, internal: bool) -> ir::Function {
    let key = ty_key(ty);
    let ty_ll = octo_type(ty);
    let mut b = HelperBuilder::new(
        format!("@octo_clone_{key}"),
        ir::RetType::plain(ty_ll.clone()),
        ty_ll.clone(),
        internal,
    );
    b.begin("entry");
    match ty {
        Ty::Str => {
            let ptr = b.temp();
            b.ins(ir::Instruction::extract_value(
                ptr.clone(),
                ir::Type::named("%T.Str"),
                Value::local("%v"),
                0,
            ));
            let len = b.temp();
            b.ins(ir::Instruction::extract_value(
                len.clone(),
                ir::Type::named("%T.Str"),
                Value::local("%v"),
                1,
            ));
            let new_ptr = b.temp();
            b.ins(ir::Instruction::call(
                Some(new_ptr.clone()),
                ir::RetType::plain(ir::Type::Ptr),
                Value::global("octo_str_clone"),
                vec![
                    ir::CallArg::new(ir::Type::Ptr, ptr),
                    ir::CallArg::new(ir::Type::I64, len.clone()),
                ],
            ));
            let s0 = b.temp();
            b.ins(ir::Instruction::insert_value(
                s0.clone(),
                ir::Type::named("%T.Str"),
                Value::Undef,
                ir::Type::Ptr,
                new_ptr,
                0,
            ));
            let s1 = b.temp();
            b.ins(ir::Instruction::insert_value(
                s1.clone(),
                ir::Type::named("%T.Str"),
                s0,
                ir::Type::I64,
                len,
                1,
            ));
            let s2 = b.temp();
            b.ins(ir::Instruction::insert_value(
                s2.clone(),
                ir::Type::named("%T.Str"),
                s1,
                ir::Type::I1,
                Value::bool(true),
                2,
            ));
            b.ins(ir::Instruction::ret(
                ir::Type::named("%T.Str"),
                Some(Value::from(s2)),
            ));
        }
        Ty::List(inner) => {
            let elem_ll = octo_type(inner);
            let ptr = b.temp();
            b.ins(ir::Instruction::extract_value(
                ptr.clone(),
                ty_ll.clone(),
                Value::local("%v"),
                0,
            ));
            let len = b.temp();
            b.ins(ir::Instruction::extract_value(
                len.clone(),
                ty_ll.clone(),
                Value::local("%v"),
                1,
            ));
            let sz_ptr = b.temp();
            b.ins(ir::Instruction::gep(
                sz_ptr.clone(),
                elem_ll.clone(),
                Value::Null,
                vec![(ir::Type::I64, Value::from(len.clone()))],
            ));
            let sz = b.temp();
            b.ins(ir::Instruction::ptrtoint(sz.clone(), sz_ptr, ir::Type::I64));
            let new_ptr = b.temp();
            b.ins(ir::Instruction::call(
                Some(new_ptr.clone()),
                ir::RetType::plain(ir::Type::Ptr),
                Value::global("octo_alloc"),
                vec![ir::CallArg::new(ir::Type::I64, sz)],
            ));
            let idx = b.temp();
            b.ins(ir::Instruction::alloca(idx.clone(), ir::Type::I64));
            b.ins(ir::Instruction::store(
                ir::Type::I64,
                Value::int(0),
                idx.clone(),
            ));
            let loop_label = b.label("loop");
            b.ins(ir::Instruction::br(loop_label.clone()));
            b.begin(&loop_label);
            let i = b.temp();
            b.ins(ir::Instruction::load(i.clone(), ir::Type::I64, idx.clone()));
            let cond = b.temp();
            b.ins(ir::Instruction::icmp(
                cond.clone(),
                ir::CmpPred::Slt,
                ir::Type::I64,
                i.clone(),
                len.clone(),
            ));
            let body = b.label("body");
            let done = b.label("done");
            b.ins(ir::Instruction::cond_br(cond, body.clone(), done.clone()));
            b.begin(&body);
            let src = b.temp();
            b.ins(ir::Instruction::gep(
                src.clone(),
                elem_ll.clone(),
                ptr.clone(),
                vec![(ir::Type::I64, Value::from(i.clone()))],
            ));
            let elem = b.temp();
            b.ins(ir::Instruction::load(elem.clone(), elem_ll.clone(), src));
            let cloned = if defs.is_copy(inner) {
                elem.clone()
            } else {
                let c = b.temp();
                b.ins(ir::Instruction::call(
                    Some(c.clone()),
                    ir::RetType::plain(elem_ll.clone()),
                    Value::global(format!("@octo_clone_{}", ty_key(inner))),
                    vec![ir::CallArg::new(elem_ll.clone(), elem)],
                ));
                c
            };
            let dst = b.temp();
            b.ins(ir::Instruction::gep(
                dst.clone(),
                elem_ll.clone(),
                new_ptr.clone(),
                vec![(ir::Type::I64, Value::from(i.clone()))],
            ));
            b.ins(ir::Instruction::store(elem_ll, cloned, dst));
            let next = b.temp();
            b.ins(ir::Instruction::binary(
                next.clone(),
                ir::BinaryOp::Add,
                ir::Type::I64,
                i,
                Value::int(1),
            ));
            b.ins(ir::Instruction::store(ir::Type::I64, next, idx.clone()));
            b.ins(ir::Instruction::br(loop_label));
            b.begin(&done);
            let r0 = b.temp();
            b.ins(ir::Instruction::insert_value(
                r0.clone(),
                ty_ll.clone(),
                Value::Undef,
                ir::Type::Ptr,
                new_ptr,
                0,
            ));
            let r1 = b.temp();
            b.ins(ir::Instruction::insert_value(
                r1.clone(),
                ty_ll.clone(),
                r0,
                ir::Type::I64,
                len,
                1,
            ));
            b.ins(ir::Instruction::ret(ty_ll.clone(), Some(Value::from(r1))));
        }
        Ty::Struct(_) | Ty::Tuple(_) => {
            let fields: Vec<Ty> = match ty {
                Ty::Struct(name) => defs
                    .struct_def(name)
                    .map(|d| d.fields.iter().map(|f| f.ty.clone()).collect())
                    .unwrap_or_default(),
                Ty::Tuple(elems) => elems.clone(),
                _ => unreachable!(),
            };
            let mut current: Option<String> = None;
            for (index, field_ty) in fields.iter().enumerate() {
                let field_ll = octo_type(field_ty);
                let fv = b.temp();
                b.ins(ir::Instruction::extract_value(
                    fv.clone(),
                    ty_ll.clone(),
                    Value::local("%v"),
                    index as u32,
                ));
                let cloned = if defs.is_copy(field_ty) {
                    fv
                } else {
                    let c = b.temp();
                    b.ins(ir::Instruction::call(
                        Some(c.clone()),
                        ir::RetType::plain(field_ll.clone()),
                        Value::global(format!("@octo_clone_{}", ty_key(field_ty))),
                        vec![ir::CallArg::new(field_ll.clone(), fv)],
                    ));
                    c
                };
                let next = b.temp();
                let aggregate = current.clone().map(Value::from).unwrap_or(Value::Undef);
                b.ins(ir::Instruction::insert_value(
                    next.clone(),
                    ty_ll.clone(),
                    aggregate,
                    field_ll,
                    cloned,
                    index as u32,
                ));
                current = Some(next);
            }
            let result = current.unwrap_or_else(|| "undef".to_string());
            b.ins(ir::Instruction::ret(
                ty_ll.clone(),
                Some(Value::from(result)),
            ));
        }
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            let variants = defs.variants(ty).unwrap_or_default();
            let out = b.temp();
            b.ins(ir::Instruction::alloca(out.clone(), ty_ll.clone()));
            let tag = b.temp();
            b.ins(ir::Instruction::extract_value(
                tag.clone(),
                ty_ll.clone(),
                Value::local("%v"),
                0,
            ));
            let done = b.label("done");
            let last = variants.len().saturating_sub(1);
            for (index, (_, fields)) in variants.iter().enumerate() {
                let case = b.label("case");
                if index < last {
                    let cmp = b.temp();
                    b.ins(ir::Instruction::icmp(
                        cmp.clone(),
                        ir::CmpPred::Eq,
                        ir::Type::I64,
                        tag.clone(),
                        Value::from(index.clone()),
                    ));
                    let next = b.label("next");
                    b.ins(ir::Instruction::cond_br(cmp, case.clone(), next.clone()));
                    b.begin(&case);
                    emit_enum_clone_case(&mut b, ty, &ty_ll, index, fields, &out, defs);
                    b.ins(ir::Instruction::br(done.clone()));
                    b.begin(&next);
                } else {
                    b.ins(ir::Instruction::br(case.clone()));
                    b.begin(&case);
                    emit_enum_clone_case(&mut b, ty, &ty_ll, index, fields, &out, defs);
                    b.ins(ir::Instruction::br(done.clone()));
                }
            }
            b.begin(&done);
            let result = b.temp();
            b.ins(ir::Instruction::load(result.clone(), ty_ll.clone(), out));
            b.ins(ir::Instruction::ret(
                ty_ll.clone(),
                Some(Value::from(result)),
            ));
        }
        Ty::Int | Ty::Bool | Ty::None | Ty::Vector(_, _) => {
            b.ins(ir::Instruction::ret(
                ty_ll.clone(),
                Some(Value::local("%v")),
            ));
        }
        Ty::Generic(name, _) => unreachable!("generic type `{name}` escaped monomorphization"),
        Ty::Param(name) => unreachable!("type parameter `{name}` escaped monomorphization"),
    }
    b.finish()
}

fn emit_enum_clone_case(
    b: &mut HelperBuilder,
    ty: &Ty,
    ty_ll: &ir::Type,
    variant: usize,
    fields: &[Ty],
    out: &str,
    defs: TypeDefs<'_>,
) {
    let key = ty_key(ty);
    let payload_ll = ir::Type::named(format!("%T.P_{key}_{variant}"));
    let mut current_payload: Option<String> = None;
    if !fields.is_empty() {
        let payload = b.temp();
        b.ins(ir::Instruction::extract_value(
            payload.clone(),
            ty_ll.clone(),
            Value::local("%v"),
            (variant + 1) as u32,
        ));
        for (index, field_ty) in fields.iter().enumerate() {
            let field_ll = octo_type(field_ty);
            let fv = b.temp();
            b.ins(ir::Instruction::extract_value(
                fv.clone(),
                payload_ll.clone(),
                payload.clone(),
                index as u32,
            ));
            let cloned = if defs.is_copy(field_ty) {
                fv
            } else {
                let c = b.temp();
                b.ins(ir::Instruction::call(
                    Some(c.clone()),
                    ir::RetType::plain(field_ll.clone()),
                    Value::global(format!("@octo_clone_{}", ty_key(field_ty))),
                    vec![ir::CallArg::new(field_ll.clone(), fv)],
                ));
                c
            };
            let next = b.temp();
            let aggregate = current_payload
                .clone()
                .map(Value::from)
                .unwrap_or(Value::Undef);
            b.ins(ir::Instruction::insert_value(
                next.clone(),
                payload_ll.clone(),
                aggregate,
                field_ll,
                cloned,
                index as u32,
            ));
            current_payload = Some(next);
        }
    }
    let e0 = b.temp();
    b.ins(ir::Instruction::insert_value(
        e0.clone(),
        ty_ll.clone(),
        Value::Undef,
        ir::Type::I64,
        Value::from(variant.clone()),
        0,
    ));
    let result = if let Some(payload_val) = current_payload {
        let e1 = b.temp();
        b.ins(ir::Instruction::insert_value(
            e1.clone(),
            ty_ll.clone(),
            e0,
            payload_ll,
            payload_val,
            (variant + 1) as u32,
        ));
        e1
    } else {
        e0
    };
    b.ins(ir::Instruction::store(
        ty_ll.clone(),
        result,
        Value::local(out),
    ));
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
        Ty::Vector(inner, lanes) => format!("V{lanes}_{}", ty_key(inner)),
        Ty::Tuple(elems) => format!(
            "T_{}_{}",
            elems.len(),
            elems.iter().map(ty_key).collect::<Vec<_>>().join("__")
        ),
        Ty::Struct(name) => format!("S_{name}"),
        Ty::Enum(name) => format!("E_{name}"),
        Ty::Generic(name, _) => unreachable!("generic type `{name}` escaped monomorphization"),
        Ty::Param(name) => unreachable!("type parameter `{name}` escaped monomorphization"),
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
        Ty::Vector(inner, lanes) => vector_type_text(inner, *lanes),
        Ty::Tuple(_) => {
            let key = ty_key(ty);
            format!("%T.T_{}", key.strip_prefix("T_").unwrap_or(&key))
        }
        Ty::Struct(name) => format!("%T.S_{name}"),
        Ty::Enum(name) => format!("%T.E_{name}"),
        Ty::Generic(name, _) => unreachable!("generic type `{name}` escaped monomorphization"),
        Ty::Param(name) => unreachable!("type parameter `{name}` escaped monomorphization"),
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
    blocks: Vec<ir::Block>,
    functions: Vec<ir::Function>,
    current_block: String,
    label_counter: u64,
    temp_counter: u64,
    cabi_slot_next: usize,
    /// Vector with-overflow intrinsics used in this module (D114); declared
    /// only when used so default IR snapshots stay unchanged.
    vector_ovf_intrinsics: Vec<(String, u32)>,
    /// Vector print helper used in this module (D119); declared only when used.
    vector_print_used: bool,
    /// True when this module uses the native `@octo_parallel_map` helper
    /// (D115); its declaration is emitted only when used.
    parallel_map_used: bool,
    /// True when this module uses the native `@octo_parallel_map_ctx` helper
    /// (D121); its declaration is emitted only when used.
    parallel_map_ctx_used: bool,
    loops: std::cell::RefCell<Vec<LoopTargets>>,
    /// User-function symbols kept external in scoped library mode because
    /// another module calls them (D219).
    cross_module_external: HashSet<String>,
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
        self.blocks.push(ir::Block::new(label));
        self.current_block = label.to_string();
    }
    fn ins(&mut self, instruction: ir::Instruction) {
        self.blocks
            .last_mut()
            .expect("instruction emitted outside a block")
            .instructions
            .push(instruction);
    }
    fn finish_function(&mut self, mut function: ir::Function) {
        function.blocks = std::mem::take(&mut self.blocks);
        self.functions.push(function);
    }
    fn next_cabi_slot(&mut self) -> String {
        let index = self.cabi_slot_next;
        self.cabi_slot_next += 1;
        format!("%cabi{index}")
    }
    fn rvalue_cabi_slots(&self, rv: &RValue, slots: &mut Vec<String>) {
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
        let native_large_ret = cabi_large_value_llvm(ret_ty, self.defs);
        if let Some(cabi_ty) = &native_large_ret {
            slots.push(cabi_ty.clone());
        }
        let param_refs: Vec<&Ty> = function.params.iter().collect();
        let byval = c_abi_native_byval_params(
            &param_refs,
            self.defs,
            self.target,
            native_large_ret.is_some(),
        );
        for (index, ty) in function.params.iter().enumerate() {
            if byval[index] {
                slots.push(c_abi_llvm_param_ty(ty, self.defs).to_string());
            }
        }
    }
    fn stmt_cabi_slots(&self, stmts: &[Stmt], slots: &mut Vec<String>) {
        for stmt in stmts {
            match stmt {
                Stmt::Assign { value, .. }
                | Stmt::AssignPlace { value, .. }
                | Stmt::CompoundAssign { value, .. }
                | Stmt::Destructure { value, .. }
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
        self.ins(Instruction::call(
            None,
            RetType::plain(Type::Void),
            Value::global("@octo_abort"),
            vec![
                ir::CallArg::new(Type::Ptr, Value::from(format!("@.trap.{}", index))),
                ir::CallArg::new(Type::I64, Value::from(len.clone())),
            ],
        ));
    }
    fn emit_str_lit(&mut self, value: &str) -> Val {
        let index = self.intern_string(value);
        let temp = self.new_temp();
        self.ins(Instruction::load(
            temp.clone(),
            Type::named("%T.Str"),
            Value::from(format!("@.str.val.{}", index)),
        ));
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
            self.ins(Instruction::load(
                ptr.clone(),
                Type::Ptr,
                Value::from(format!("%l{}", id)),
            ));
            let value = self.new_temp();
            self.ins(Instruction::load(
                value.clone(),
                Type::from(ll.clone()),
                Value::from(ptr.clone()),
            ));
            Val {
                ty: local.ty,
                value,
            }
        } else {
            let value = self.new_temp();
            self.ins(Instruction::load(
                value.clone(),
                Type::from(ll.clone()),
                Value::from(format!("%l{}", id)),
            ));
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
                    self.ins(Instruction::store(
                        Type::I1,
                        Value::from("false"),
                        Value::from(format!("%d{}", id)),
                    ));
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
            self.ins(Instruction::load(
                ptr.clone(),
                Type::Ptr,
                Value::from(format!("%l{}", id)),
            ));
            ptr
        } else {
            format!("%l{id}")
        }
    }
    fn emit_value_drop(&mut self, ty: &Ty, value: &str) {
        if !self.defs.is_copy(ty) {
            let ll = llvm_ty(ty);
            self.ins(Instruction::call(
                None,
                RetType::plain(Type::Void),
                Value::global(format!("@octo_drop_{}", ty_key(ty))),
                vec![ir::CallArg::new(Type::from(ll.clone()), Value::from(value))],
            ));
        }
    }
    fn emit_cloned_value(&mut self, ty: &Ty, value: &str) -> String {
        if self.defs.is_copy(ty) {
            value.to_string()
        } else {
            let ll = llvm_ty(ty);
            let temp = self.new_temp();
            self.ins(Instruction::call(
                Some(temp.clone()),
                RetType::plain(Type::from(ll.clone())),
                Value::global(format!("@octo_clone_{}", ty_key(ty))),
                vec![ir::CallArg::new(Type::from(ll.clone()), Value::from(value))],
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
        self.ins(Instruction::load(
            flag.clone(),
            Type::I1,
            Value::from(format!("%d{}", id)),
        ));
        let drop_label = self.new_label("drop");
        let done_label = self.new_label("drop_done");
        self.ins(Instruction::cond_br(
            Value::from(flag.clone()),
            drop_label.clone(),
            done_label.clone(),
        ));
        self.begin_block(&drop_label);
        self.ins(Instruction::store(
            Type::I1,
            Value::from("false"),
            Value::from(format!("%d{}", id)),
        ));
        let value = self.new_temp();
        let ll = llvm_ty(&local.ty);
        self.ins(Instruction::load(
            value.clone(),
            Type::from(ll.clone()),
            Value::from(format!("%l{}", id)),
        ));
        self.emit_value_drop(&local.ty, &value);
        self.ins(Instruction::br(done_label.clone()));
        self.begin_block(&done_label);
    }
    fn emit_function(&mut self, function: &mir::Function) {
        let llvm_name = format!("@{}", function.symbol);
        let default_ret = if function.ret_ty == Ty::None {
            RetType::plain(Type::Void)
        } else {
            RetType::plain(Type::from(llvm_ty(&function.ret_ty)))
        };
        let mut header = ir::Function::new(llvm_name, default_ret);
        for (index, &local_id) in function.params.iter().enumerate() {
            let local = &function.locals[local_id as usize];
            let param = if local.kind.is_ref() {
                Param::named(Type::Ptr, format!("%arg{index}"))
            } else {
                Param::named(Type::from(llvm_ty(&local.ty)), format!("%arg{index}"))
            };
            header.params.push(param);
        }
        if self.mode == Mode::Library && !self.cross_module_external.contains(&function.symbol) {
            header.linkage = Linkage::Internal;
        }
        self.begin_block("entry");
        for (id, local) in function.locals.iter().enumerate() {
            if local.kind.is_ref() {
                self.ins(Instruction::alloca(format!("%l{id}"), Type::Ptr));
            } else {
                self.ins(Instruction::alloca(
                    format!("%l{id}"),
                    Type::from(llvm_ty(&local.ty)),
                ));
            }
        }
        let mut loop_ids = Vec::new();
        collect_for_list_ids(&function.body, &mut loop_ids);
        for id in &loop_ids {
            self.ins(Instruction::alloca(format!("%fl{id}"), Type::I64));
        }
        for (id, local) in function.locals.iter().enumerate() {
            if !local.kind.is_ref() && !self.defs.is_copy(&local.ty) {
                self.ins(Instruction::alloca(format!("%d{id}"), Type::I1));
                self.ins(Instruction::store(
                    Type::I1,
                    Value::bool(false),
                    Value::local(format!("%d{id}")),
                ));
            }
        }
        let mut cabi_slots = Vec::new();
        self.stmt_cabi_slots(&function.body, &mut cabi_slots);
        for (index, slot_ty) in cabi_slots.iter().enumerate() {
            self.ins(Instruction::alloca_aligned(
                format!("%cabi{index}"),
                Type::from(slot_ty.clone()),
                8,
            ));
        }
        self.cabi_slot_next = 0;
        for (index, &local_id) in function.params.iter().enumerate() {
            let local = function.locals[local_id as usize].clone();
            if local.kind.is_ref() {
                self.ins(Instruction::store(
                    Type::Ptr,
                    Value::from(format!("%arg{}", index)),
                    Value::from(format!("%l{}", local_id)),
                ));
            } else {
                let ll = llvm_ty(&local.ty);
                self.ins(Instruction::store(
                    Type::from(ll.clone()),
                    Value::from(format!("%arg{}", index)),
                    Value::from(format!("%l{}", local_id)),
                ));
                if !self.defs.is_copy(&local.ty) {
                    self.ins(Instruction::store(
                        Type::I1,
                        Value::from("true"),
                        Value::from(format!("%d{}", local_id)),
                    ));
                }
            }
        }
        // Dummy use to silence type variable name collision.
        let terminated = self.emit_stmts(&function.body, function);
        if !terminated {
            if function.ret_ty == Ty::None {
                self.ins(Instruction::ret(Type::Void, None));
            } else {
                self.ins(Instruction::Unreachable);
            }
        }
        self.finish_function(header);
    }
    /// Convert an internal scalar structural tuple (D349, D417, D423) to its
    /// flattened C-ABI `%T.CTuple<N> { i64, ... }` row, zero-extending `Bool`
    /// leaves through nested tuples.
    fn emit_cabi_scalar_tuple_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let cabi = cabi_scalar_tuple_llvm(ty, self.defs);
        let fields = self.emit_cabi_scalar_tuple_fields(ty, value);
        self.emit_build_cabi_flat_row(&cabi, &fields)
    }

    /// Convert a C-ABI `%T.CTuple<N> { i64, ... }` row to an internal scalar
    /// structural tuple (D349, D417, D423), normalizing non-zero `Bool` leaves
    /// to `true` while rebuilding nested tuple structs.
    fn emit_octo_scalar_tuple_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let cabi = cabi_scalar_tuple_llvm(ty, self.defs);
        let arity = crate::abi::c_abi_scalar_tuple_arity(ty, self.defs);
        let mut words = Vec::with_capacity(arity);
        for index in 0..arity {
            words.push(self.emit_extract_cabi_flat_word(&cabi, value, index));
        }
        let mut offset = 0usize;
        self.emit_octo_scalar_tuple_from_words(ty, &words, &mut offset)
    }

    /// Rebuild an internal scalar structural tuple from its flattened C-ABI
    /// words (D423, D445), normalizing `Bool` leaves, recursing into nested
    /// tuples, and rebuilding fixed-width scalar vector elements from their
    /// lanes.
    fn emit_octo_scalar_tuple_from_words(
        &mut self,
        ty: &Ty,
        words: &[String],
        offset: &mut usize,
    ) -> String {
        let Ty::Tuple(elems) = ty else {
            unreachable!("C ABI scalar tuple conversion requires a tuple type");
        };
        let ll = llvm_ty(ty);
        let mut current = "undef".to_string();
        for (index, elem) in elems.iter().enumerate() {
            let (field_ty, field) = match elem {
                Ty::Bool => {
                    let raw = words[*offset].clone();
                    *offset += 1;
                    let flag = self.new_temp();
                    self.ins(Instruction::icmp(
                        flag.clone(),
                        CmpPred::Ne,
                        Type::I64,
                        Value::from(raw),
                        Value::from("0"),
                    ));
                    (Type::I1, flag)
                }
                Ty::Int => {
                    let raw = words[*offset].clone();
                    *offset += 1;
                    (Type::I64, raw)
                }
                Ty::Enum(_) => {
                    let enum_words = c_abi_scalar_user_enum_leaf_words(elem, self.defs)
                        .expect("validated scalar enum tuple element");
                    let slice: Vec<String> = words[*offset..*offset + enum_words].to_vec();
                    *offset += enum_words;
                    let value = self.emit_octo_scalar_user_enum_from_words(elem, &slice);
                    (Type::from(llvm_ty(elem)), value)
                }
                Ty::Tuple(_) => {
                    let nested = self.emit_octo_scalar_tuple_from_words(elem, words, offset);
                    (Type::from(llvm_ty(elem)), nested)
                }
                Ty::Struct(_) => {
                    let leaves = c_abi_scalar_struct_leaf_count(elem, self.defs)
                        .expect("validated scalar struct tuple element");
                    let row_words = cabi_scalar_struct_row_words(elem, self.defs)
                        .expect("validated scalar struct tuple element");
                    let mut row: Vec<String> = words[*offset..*offset + leaves].to_vec();
                    *offset += leaves;
                    while row.len() < row_words {
                        row.push(String::from("0"));
                    }
                    let cabi = cabi_scalar_struct_llvm(elem);
                    let built = self.emit_build_cabi_flat_row(&cabi, &row);
                    (
                        Type::from(llvm_ty(elem)),
                        self.emit_octo_scalar_struct_from_cabi(elem, &built),
                    )
                }
                Ty::Vector(..) => {
                    let lanes = crate::abi::c_abi_scalar_vector_lanes(elem);
                    let slice: Vec<String> = words[*offset..*offset + lanes].to_vec();
                    *offset += lanes;
                    let vector = self.emit_octo_scalar_vector_from_words(elem, &slice);
                    (Type::from(llvm_ty(elem)), vector)
                }
                _ => unreachable!("validated scalar tuple element"),
            };
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::from(ll.clone()),
                Value::from(current),
                field_ty,
                Value::from(field),
                index as u32,
            ));
            current = next;
        }
        current
    }

    /// Extract the flattened C-ABI `i64` words of an internal affine
    /// structural tuple (D428, D439): `Int` passes through, `Bool`
    /// zero-extends, nested scalar aggregates (nested scalar user structs,
    /// scalar structural tuples, fixed-width scalar vectors) flatten through
    /// their scalar leaf words, nested affine tuples recurse, and each `Str`
    /// leaf yields a `(ptr, len)` word pair. An owned `Str` transfers its
    /// buffer while a borrowed literal clones through `octo_str_clone`.
    fn emit_cabi_affine_tuple_fields(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        let Ty::Tuple(elems) = ty else {
            unreachable!("C ABI affine tuple conversion requires a tuple type");
        };
        let ll = llvm_ty(ty);
        let mut fields = Vec::new();
        for (index, elem) in elems.iter().enumerate() {
            let raw = self.new_temp();
            self.ins(Instruction::extract_value(
                raw.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                index as u32,
            ));
            match elem {
                Ty::Int => fields.push(raw),
                Ty::Bool => {
                    let extended = self.new_temp();
                    self.ins(Instruction::zext(
                        extended.clone(),
                        Type::I1,
                        Value::from(raw),
                        Type::I64,
                    ));
                    fields.push(extended);
                }
                Ty::Str => {
                    let ptr = self.new_temp();
                    self.ins(Instruction::extract_value(
                        ptr.clone(),
                        Type::named("%T.Str"),
                        Value::from(raw.clone()),
                        0,
                    ));
                    let len = self.new_temp();
                    self.ins(Instruction::extract_value(
                        len.clone(),
                        Type::named("%T.Str"),
                        Value::from(raw.clone()),
                        1,
                    ));
                    let owned = self.new_temp();
                    self.ins(Instruction::extract_value(
                        owned.clone(),
                        Type::named("%T.Str"),
                        Value::from(raw),
                        2,
                    ));
                    let owned_label = self.new_label("cabi_afftuple_owned");
                    let clone_label = self.new_label("cabi_afftuple_clone");
                    let merge_label = self.new_label("cabi_afftuple_merge");
                    self.ins(Instruction::cond_br(
                        Value::from(owned),
                        owned_label.clone(),
                        clone_label.clone(),
                    ));
                    self.begin_block(&owned_label);
                    let ptr_int = self.new_temp();
                    self.ins(Instruction::ptrtoint(
                        ptr_int.clone(),
                        Value::from(ptr.clone()),
                        Type::I64,
                    ));
                    let owned_pred = self.current_block.clone();
                    self.ins(Instruction::br(merge_label.clone()));
                    self.begin_block(&clone_label);
                    let cloned = self.new_temp();
                    self.ins(Instruction::call(
                        Some(cloned.clone()),
                        RetType::plain(Type::Ptr),
                        Value::global("@octo_str_clone"),
                        vec![
                            ir::CallArg::new(Type::Ptr, Value::from(ptr)),
                            ir::CallArg::new(Type::I64, Value::from(len.clone())),
                        ],
                    ));
                    let cloned_int = self.new_temp();
                    self.ins(Instruction::ptrtoint(
                        cloned_int.clone(),
                        Value::from(cloned),
                        Type::I64,
                    ));
                    let clone_pred = self.current_block.clone();
                    self.ins(Instruction::br(merge_label.clone()));
                    self.begin_block(&merge_label);
                    let word = self.new_temp();
                    self.ins(Instruction::phi(
                        word.clone(),
                        Type::I64,
                        vec![
                            (Value::from(ptr_int), owned_pred),
                            (Value::from(cloned_int), clone_pred),
                        ],
                    ));
                    fields.push(word);
                    fields.push(len);
                }
                Ty::Tuple(_) if is_c_abi_affine_tuple_type(elem, self.defs) => {
                    fields.extend(self.emit_cabi_affine_tuple_fields(elem, &raw))
                }
                field_ty if is_c_abi_affine_struct_type(field_ty, self.defs) => {
                    let converted = self.emit_cabi_affine_struct_from_octo(field_ty, &raw);
                    let cabi_struct = cabi_affine_struct_llvm(field_ty);
                    let struct_words = c_abi_affine_struct_c_words(field_ty, self.defs)
                        .expect("validated affine struct element");
                    for index in 0..struct_words {
                        fields.push(self.emit_extract_cabi_flat_word(
                            &cabi_struct,
                            &converted,
                            index,
                        ));
                    }
                }
                field_ty if is_c_abi_affine_user_enum_type(field_ty, self.defs) => {
                    let converted = self.emit_cabi_affine_user_enum_from_octo(field_ty, &raw);
                    let cabi_enum = cabi_affine_user_enum_llvm(field_ty, self.defs);
                    let enum_words = c_abi_affine_user_enum_c_words(field_ty, self.defs)
                        .expect("validated affine enum element");
                    for index in 0..enum_words {
                        fields
                            .push(self.emit_extract_cabi_flat_word(&cabi_enum, &converted, index));
                    }
                }
                field_ty if is_c_abi_scalar_user_enum_type(field_ty, self.defs) => {
                    fields.extend(self.emit_cabi_scalar_user_enum_field_words(field_ty, &raw));
                }
                field_ty @ (Ty::Struct(_) | Ty::Tuple(_) | Ty::Vector(..)) => {
                    fields.extend(self.emit_cabi_scalar_struct_field_words(field_ty, &raw))
                }
                _ => unreachable!("validated affine tuple element"),
            }
        }
        fields
    }

    /// Convert an internal affine structural tuple (D428, D439) to its
    /// flattened C-ABI `%T.CTupleAffine<W>` row, transferring owned `Str`
    /// buffers and cloning borrowed ones.
    fn emit_cabi_affine_tuple_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let cabi = cabi_affine_tuple_llvm(ty, self.defs);
        let fields = self.emit_cabi_affine_tuple_fields(ty, value);
        self.emit_build_cabi_flat_row(&cabi, &fields)
    }

    /// Convert a C-ABI `%T.CTupleAffine<W>` row to an internal affine
    /// structural tuple (D428, D439): every `Str` leaf transfers its
    /// `ptr`/`len` pair into an owning `%T.Str`, `Bool` leaves normalize
    /// non-zero to `true`, nested scalar aggregates rebuild through their
    /// scalar leaf words, and nested affine tuples recurse.
    fn emit_octo_affine_tuple_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let cabi = cabi_affine_tuple_llvm(ty, self.defs);
        let words = crate::abi::c_abi_tuple_c_words(ty, self.defs).expect("validated affine tuple");
        let mut fields = Vec::with_capacity(words);
        for index in 0..words {
            fields.push(self.emit_extract_cabi_flat_word(&cabi, value, index));
        }
        let mut offset = 0usize;
        self.emit_octo_affine_tuple_from_words(ty, &fields, &mut offset)
    }

    /// Rebuild an internal affine structural tuple from its flattened C-ABI
    /// words (D428, D439), normalizing `Bool` leaves, expanding `Str` pairs
    /// into owning `%T.Str`, rebuilding nested scalar aggregates from their
    /// leaf slices, and recursing into nested affine tuples.
    fn emit_octo_affine_tuple_from_words(
        &mut self,
        ty: &Ty,
        words: &[String],
        offset: &mut usize,
    ) -> String {
        let Ty::Tuple(elems) = ty else {
            unreachable!("C ABI affine tuple conversion requires a tuple type");
        };
        let ll = llvm_ty(ty);
        let mut current = "undef".to_string();
        for (index, elem) in elems.iter().enumerate() {
            let (field_ty, field) = match elem {
                Ty::Bool => {
                    let raw = words[*offset].clone();
                    *offset += 1;
                    let flag = self.new_temp();
                    self.ins(Instruction::icmp(
                        flag.clone(),
                        CmpPred::Ne,
                        Type::I64,
                        Value::from(raw),
                        Value::from("0"),
                    ));
                    (Type::I1, flag)
                }
                Ty::Int => {
                    let raw = words[*offset].clone();
                    *offset += 1;
                    (Type::I64, raw)
                }
                Ty::Str => {
                    let raw_ptr = words[*offset].clone();
                    *offset += 1;
                    let raw_len = words[*offset].clone();
                    *offset += 1;
                    let ptr = self.new_temp();
                    self.ins(Instruction::inttoptr(
                        ptr.clone(),
                        Value::from(raw_ptr),
                        Type::Ptr,
                    ));
                    let s0 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s0.clone(),
                        Type::named("%T.Str"),
                        Value::from("undef"),
                        Type::Ptr,
                        Value::from(ptr),
                        0,
                    ));
                    let s1 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s1.clone(),
                        Type::named("%T.Str"),
                        Value::from(s0),
                        Type::I64,
                        Value::from(raw_len),
                        1,
                    ));
                    let s2 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s2.clone(),
                        Type::named("%T.Str"),
                        Value::from(s1),
                        Type::I1,
                        Value::from("true"),
                        2,
                    ));
                    (Type::named("%T.Str"), s2)
                }
                Ty::Tuple(_) if is_c_abi_affine_tuple_type(elem, self.defs) => {
                    let nested = self.emit_octo_affine_tuple_from_words(elem, words, offset);
                    (Type::from(llvm_ty(elem)), nested)
                }
                field_ty if is_c_abi_affine_struct_type(field_ty, self.defs) => {
                    let struct_words = c_abi_affine_struct_c_words(field_ty, self.defs)
                        .expect("validated affine struct element");
                    let slice: Vec<String> = words[*offset..*offset + struct_words].to_vec();
                    *offset += struct_words;
                    let struct_cabi = cabi_affine_struct_llvm(field_ty);
                    let built = self.emit_build_cabi_flat_row(&struct_cabi, &slice);
                    let value = self.emit_octo_affine_struct_from_cabi(field_ty, &built);
                    (Type::from(llvm_ty(elem)), value)
                }
                field_ty if is_c_abi_affine_user_enum_type(field_ty, self.defs) => {
                    let enum_words = c_abi_affine_user_enum_c_words(field_ty, self.defs)
                        .expect("validated affine enum element");
                    let slice: Vec<String> = words[*offset..*offset + enum_words].to_vec();
                    *offset += enum_words;
                    let enum_cabi = cabi_affine_user_enum_llvm(field_ty, self.defs);
                    let built = self.emit_build_cabi_flat_row(&enum_cabi, &slice);
                    let value = self.emit_octo_affine_user_enum_from_cabi(field_ty, &built);
                    (Type::from(llvm_ty(elem)), value)
                }
                field_ty if is_c_abi_scalar_user_enum_type(field_ty, self.defs) => {
                    let enum_words = c_abi_scalar_user_enum_c_words(
                        c_abi_scalar_user_enum_max_fields(field_ty, self.defs)
                            .expect("validated scalar enum element"),
                    );
                    let slice: Vec<String> = words[*offset..*offset + enum_words].to_vec();
                    *offset += enum_words;
                    let value = self.emit_octo_scalar_user_enum_from_words(field_ty, &slice);
                    (Type::from(llvm_ty(elem)), value)
                }
                field_ty @ (Ty::Struct(_) | Ty::Tuple(_) | Ty::Vector(..)) => {
                    let leaves = c_abi_scalar_struct_field_leaf_count(field_ty, self.defs)
                        .expect("validated affine tuple scalar element");
                    let slice: Vec<String> = words[*offset..*offset + leaves].to_vec();
                    *offset += leaves;
                    let field = self.emit_octo_scalar_struct_field_from_words(field_ty, &slice);
                    (Type::from(llvm_ty(elem)), field)
                }
                _ => unreachable!("validated affine tuple element"),
            };
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::from(ll.clone()),
                Value::from(current),
                field_ty,
                Value::from(field),
                index as u32,
            ));
            current = next;
        }
        current
    }

    /// Convert an internal fixed-width scalar vector (D415) to its C-ABI
    /// `%T.CVector_<N> { i64, ... }` row, zero-extending `Bool` lanes.
    fn emit_cabi_scalar_vector_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Vector(elem, lanes) = ty else {
            unreachable!("C ABI scalar vector conversion requires a vector type");
        };
        let ll = llvm_ty(ty);
        let cabi = cabi_scalar_vector_llvm(ty);
        let mut current = "undef".to_string();
        for lane in 0..*lanes {
            let raw = self.new_temp();
            self.ins(Instruction::extract_element(
                raw.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                lane,
            ));
            let word = if **elem == Ty::Bool {
                let extended = self.new_temp();
                self.ins(Instruction::zext(
                    extended.clone(),
                    Type::I1,
                    Value::from(raw),
                    Type::I64,
                ));
                extended
            } else {
                raw
            };
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(cabi.clone()),
                Value::from(current.clone()),
                Type::I64,
                Value::from(word),
                lane,
            ));
            current = next;
        }
        current
    }

    /// Convert a C-ABI `%T.CVector_<N>` row to an internal fixed-width scalar
    /// vector (D415), normalizing non-zero `Bool` lanes to `true`.
    fn emit_octo_scalar_vector_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Vector(elem, lanes) = ty else {
            unreachable!("C ABI scalar vector conversion requires a vector type");
        };
        let ll = llvm_ty(ty);
        let cabi = cabi_scalar_vector_llvm(ty);
        let mut current = "undef".to_string();
        for lane in 0..*lanes {
            let raw = self.new_temp();
            self.ins(Instruction::extract_value(
                raw.clone(),
                Type::named(cabi.clone()),
                Value::from(value),
                lane,
            ));
            let (elem_ty, elem_value) = if **elem == Ty::Bool {
                let flag = self.new_temp();
                self.ins(Instruction::icmp(
                    flag.clone(),
                    CmpPred::Ne,
                    Type::I64,
                    Value::from(raw),
                    Value::from("0"),
                ));
                (Type::I1, flag)
            } else {
                (Type::I64, raw)
            };
            let next = self.new_temp();
            self.ins(Instruction::insert_element(
                next.clone(),
                Type::from(ll.clone()),
                Value::from(current.clone()),
                elem_ty,
                Value::from(elem_value),
                lane,
            ));
            current = next;
        }
        current
    }

    /// Convert one admissible scalar-struct field to its flattened C-row
    /// scalar leaf words (D435): plain scalars zero-extend `Bool`; nested
    /// scalar structs, scalar tuples, and fixed-width scalar vectors convert
    /// through their own C-row conversion and contribute their flattened leaf
    /// words.
    fn emit_cabi_scalar_struct_field_words(&mut self, field_ty: &Ty, value: &str) -> Vec<String> {
        match field_ty {
            Ty::Int => vec![value.to_string()],
            Ty::Bool => {
                let extended = self.new_temp();
                self.ins(Instruction::zext(
                    extended.clone(),
                    Type::I1,
                    Value::from(value),
                    Type::I64,
                ));
                vec![extended]
            }
            Ty::Struct(_) => {
                let converted = self.emit_cabi_scalar_struct_from_octo(field_ty, value);
                let cabi = cabi_scalar_struct_llvm(field_ty);
                let leaves = c_abi_scalar_struct_leaf_count(field_ty, self.defs)
                    .expect("validated scalar struct field");
                (0..leaves)
                    .map(|index| self.emit_extract_cabi_flat_word(&cabi, &converted, index))
                    .collect()
            }
            Ty::Enum(_) => {
                let converted = self.emit_cabi_scalar_user_enum_from_octo(field_ty, value);
                let cabi = cabi_scalar_user_enum_llvm(field_ty, self.defs);
                let words = c_abi_scalar_user_enum_leaf_words(field_ty, self.defs)
                    .expect("validated scalar enum field");
                (0..words)
                    .map(|index| self.emit_extract_cabi_flat_word(&cabi, &converted, index))
                    .collect()
            }
            Ty::Tuple(_) => {
                let converted = self.emit_cabi_scalar_tuple_from_octo(field_ty, value);
                let cabi = cabi_scalar_tuple_llvm(field_ty, self.defs);
                let arity = crate::abi::c_abi_scalar_tuple_arity(field_ty, self.defs);
                (0..arity)
                    .map(|index| self.emit_extract_cabi_flat_word(&cabi, &converted, index))
                    .collect()
            }
            Ty::Vector(..) => {
                let converted = self.emit_cabi_scalar_vector_from_octo(field_ty, value);
                let cabi = cabi_scalar_vector_llvm(field_ty);
                let lanes = crate::abi::c_abi_scalar_vector_lanes(field_ty);
                (0..lanes)
                    .map(|index| self.emit_extract_cabi_flat_word(&cabi, &converted, index))
                    .collect()
            }
            _ => unreachable!("validated scalar struct field"),
        }
    }

    /// Rebuild one admissible scalar-struct field from its flattened C-row
    /// scalar leaf words (D435): `Bool` words normalize non-zero to `i1`;
    /// nested scalar structs, scalar tuples, and fixed-width scalar vectors
    /// rebuild their named C row and delegate to the reverse conversion.
    fn emit_octo_scalar_struct_field_from_words(
        &mut self,
        field_ty: &Ty,
        words: &[String],
    ) -> String {
        match field_ty {
            Ty::Int => words[0].clone(),
            Ty::Bool => {
                let flag = self.new_temp();
                self.ins(Instruction::icmp(
                    flag.clone(),
                    CmpPred::Ne,
                    Type::I64,
                    Value::from(words[0].clone()),
                    Value::from("0"),
                ));
                flag
            }
            Ty::Struct(_) => {
                let leaves = c_abi_scalar_struct_leaf_count(field_ty, self.defs)
                    .expect("validated scalar struct field");
                let row_words = cabi_scalar_struct_row_words(field_ty, self.defs)
                    .expect("validated scalar struct field");
                let mut row: Vec<String> = words[..leaves].to_vec();
                while row.len() < row_words {
                    row.push(String::from("0"));
                }
                let cabi = cabi_scalar_struct_llvm(field_ty);
                let built = self.emit_build_cabi_flat_row(&cabi, &row);
                self.emit_octo_scalar_struct_from_cabi(field_ty, &built)
            }
            Ty::Enum(_) => {
                let enum_words = c_abi_scalar_user_enum_leaf_words(field_ty, self.defs)
                    .expect("validated scalar enum field");
                self.emit_octo_scalar_user_enum_from_words(field_ty, &words[..enum_words])
            }
            Ty::Tuple(_) => {
                let arity = crate::abi::c_abi_scalar_tuple_arity(field_ty, self.defs);
                let mut offset = 0usize;
                self.emit_octo_scalar_tuple_from_words(field_ty, &words[..arity], &mut offset)
            }
            Ty::Vector(..) => {
                let lanes = crate::abi::c_abi_scalar_vector_lanes(field_ty);
                self.emit_octo_scalar_vector_from_words(field_ty, &words[..lanes])
            }
            _ => unreachable!("validated scalar struct field"),
        }
    }

    /// Convert an internal scalar-field user struct (D353, D416, D435) to the
    /// C-ABI `%T.CStruct_<Name> { i64, ... }` row, recursively flattening
    /// nested scalar struct/tuple/vector fields to scalar leaf words,
    /// zero-extending `Bool` leaves, and zeroing pad words for one-leaf
    /// structs.
    fn emit_cabi_scalar_struct_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Struct(name) = ty else {
            unreachable!("C ABI scalar struct conversion requires a struct type");
        };
        let def = self
            .defs
            .struct_def(name)
            .expect("validated scalar struct definition");
        let ll = llvm_ty(ty);
        let row_words =
            cabi_scalar_struct_row_words(ty, self.defs).expect("validated scalar struct");
        let mut words = Vec::with_capacity(row_words);
        for (index, field) in def.fields.iter().enumerate() {
            let extracted = self.new_temp();
            self.ins(Instruction::extract_value(
                extracted.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                index as u32,
            ));
            words.extend(self.emit_cabi_scalar_struct_field_words(&field.ty, &extracted));
        }
        while words.len() < row_words {
            words.push("0".to_string());
        }
        let cabi = cabi_scalar_struct_llvm(ty);
        self.emit_build_cabi_flat_row(&cabi, &words)
    }

    /// Convert a C-ABI `%T.CStruct_<Name> { i64, ... }` row to an internal
    /// scalar-field user struct (D353, D416, D435), normalizing non-zero
    /// `Bool` leaves and rebuilding nested scalar struct/tuple/vector fields
    /// from their flattened leaf words while ignoring one-leaf pad words.
    fn emit_octo_scalar_struct_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Struct(name) = ty else {
            unreachable!("C ABI scalar struct conversion requires a struct type");
        };
        let def = self
            .defs
            .struct_def(name)
            .expect("validated scalar struct definition");
        let ll = llvm_ty(ty);
        let cabi = cabi_scalar_struct_llvm(ty);
        let mut current: Option<String> = None;
        let mut word_offset = 0usize;
        for (index, field) in def.fields.iter().enumerate() {
            let leaves = crate::abi::c_abi_scalar_struct_field_leaf_count(&field.ty, self.defs)
                .expect("validated scalar struct field");
            let words: Vec<String> = (0..leaves)
                .map(|leaf| self.emit_extract_cabi_flat_word(&cabi, value, word_offset + leaf))
                .collect();
            word_offset += leaves;
            let field_value = self.emit_octo_scalar_struct_field_from_words(&field.ty, &words);
            let field_ll = self.new_temp();
            let base = current.clone().unwrap_or_else(|| "undef".to_string());
            self.ins(Instruction::insert_value(
                field_ll.clone(),
                Type::from(ll.clone()),
                Value::from(base),
                Type::from(llvm_ty(&field.ty)),
                Value::from(field_value),
                index as u32,
            ));
            current = Some(field_ll);
        }
        current.unwrap_or_else(|| "undef".to_string())
    }

    /// Convert an internal affine user struct (D426) to its variable-width
    /// `%T.CStructAffine_<Name>` memory row: one word per `Int`/`Bool` field
    /// and two words (`ptr`, `len`) per `Str` field, padded to at least three
    /// words. `Bool` zero-extends; an owned `Str` transfers its buffer while
    /// a borrowed literal clones through `octo_str_clone`.
    fn emit_cabi_affine_struct_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Struct(name) = ty else {
            unreachable!("C ABI affine struct conversion requires a struct type");
        };
        let def = self
            .defs
            .struct_def(name)
            .expect("validated affine struct definition");
        let ll = llvm_ty(ty);
        let cabi = cabi_affine_struct_llvm(ty);
        let c_words = c_abi_affine_struct_c_words(ty, self.defs).expect("validated affine struct");
        let mut words = Vec::new();
        for (index, field) in def.fields.iter().enumerate() {
            let extracted = self.new_temp();
            self.ins(Instruction::extract_value(
                extracted.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                index as u32,
            ));
            match &field.ty {
                Ty::Int => words.push(extracted),
                Ty::Bool => {
                    let extended = self.new_temp();
                    self.ins(Instruction::zext(
                        extended.clone(),
                        Type::I1,
                        Value::from(extracted),
                        Type::I64,
                    ));
                    words.push(extended);
                }
                Ty::Str => {
                    let ptr = self.new_temp();
                    self.ins(Instruction::extract_value(
                        ptr.clone(),
                        Type::named("%T.Str"),
                        Value::from(extracted.clone()),
                        0,
                    ));
                    let len = self.new_temp();
                    self.ins(Instruction::extract_value(
                        len.clone(),
                        Type::named("%T.Str"),
                        Value::from(extracted.clone()),
                        1,
                    ));
                    let owned = self.new_temp();
                    self.ins(Instruction::extract_value(
                        owned.clone(),
                        Type::named("%T.Str"),
                        Value::from(extracted),
                        2,
                    ));
                    let owned_label = self.new_label("cabi_affstruct_owned");
                    let clone_label = self.new_label("cabi_affstruct_clone");
                    let merge_label = self.new_label("cabi_affstruct_merge");
                    self.ins(Instruction::cond_br(
                        Value::from(owned),
                        owned_label.clone(),
                        clone_label.clone(),
                    ));
                    self.begin_block(&owned_label);
                    let ptr_int = self.new_temp();
                    self.ins(Instruction::ptrtoint(
                        ptr_int.clone(),
                        Value::from(ptr.clone()),
                        Type::I64,
                    ));
                    let owned_pred = self.current_block.clone();
                    self.ins(Instruction::br(merge_label.clone()));
                    self.begin_block(&clone_label);
                    let cloned = self.new_temp();
                    self.ins(Instruction::call(
                        Some(cloned.clone()),
                        RetType::plain(Type::Ptr),
                        Value::global("@octo_str_clone"),
                        vec![
                            ir::CallArg::new(Type::Ptr, Value::from(ptr)),
                            ir::CallArg::new(Type::I64, Value::from(len.clone())),
                        ],
                    ));
                    let cloned_int = self.new_temp();
                    self.ins(Instruction::ptrtoint(
                        cloned_int.clone(),
                        Value::from(cloned),
                        Type::I64,
                    ));
                    let clone_pred = self.current_block.clone();
                    self.ins(Instruction::br(merge_label.clone()));
                    self.begin_block(&merge_label);
                    let word = self.new_temp();
                    self.ins(Instruction::phi(
                        word.clone(),
                        Type::I64,
                        vec![
                            (Value::from(ptr_int), owned_pred),
                            (Value::from(cloned_int), clone_pred),
                        ],
                    ));
                    words.push(word);
                    words.push(len);
                }
                field_ty if is_c_abi_affine_tuple_type(field_ty, self.defs) => {
                    let converted = self.emit_cabi_affine_tuple_from_octo(field_ty, &extracted);
                    let cabi_tuple = cabi_affine_tuple_llvm(field_ty, self.defs);
                    let tuple_words = crate::abi::c_abi_tuple_c_words(field_ty, self.defs)
                        .expect("validated affine tuple field");
                    for index in 0..tuple_words {
                        words.push(self.emit_extract_cabi_flat_word(
                            &cabi_tuple,
                            &converted,
                            index,
                        ));
                    }
                }
                field_ty if is_c_abi_affine_struct_type(field_ty, self.defs) => {
                    let converted = self.emit_cabi_affine_struct_from_octo(field_ty, &extracted);
                    let cabi_struct = cabi_affine_struct_llvm(field_ty);
                    let struct_words = c_abi_affine_struct_c_words(field_ty, self.defs)
                        .expect("validated affine struct field");
                    for index in 0..struct_words {
                        words.push(self.emit_extract_cabi_flat_word(
                            &cabi_struct,
                            &converted,
                            index,
                        ));
                    }
                }
                field_ty if is_c_abi_affine_user_enum_type(field_ty, self.defs) => {
                    let converted = self.emit_cabi_affine_user_enum_from_octo(field_ty, &extracted);
                    let cabi_enum = cabi_affine_user_enum_llvm(field_ty, self.defs);
                    let enum_words = c_abi_affine_user_enum_c_words(field_ty, self.defs)
                        .expect("validated affine enum field");
                    for index in 0..enum_words {
                        words.push(self.emit_extract_cabi_flat_word(&cabi_enum, &converted, index));
                    }
                }
                field_ty if is_c_abi_scalar_user_enum_type(field_ty, self.defs) => {
                    words.extend(self.emit_cabi_scalar_user_enum_field_words(field_ty, &extracted));
                }
                field_ty @ (Ty::Struct(_) | Ty::Tuple(_) | Ty::Vector(..)) => {
                    words.extend(self.emit_cabi_scalar_struct_field_words(field_ty, &extracted));
                }
                _ => unreachable!("resolver restricts C ABI affine struct fields"),
            }
        }
        while words.len() < c_words {
            words.push("0".to_string());
        }
        let mut current = "undef".to_string();
        for (index, word) in words.iter().enumerate() {
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(cabi.clone()),
                Value::from(current.clone()),
                Type::I64,
                Value::from(word.clone()),
                index as u32,
            ));
            current = next;
        }
        current
    }

    /// Convert a `%T.CStructAffine_<Name>` memory row to an internal affine
    /// user struct (D426): `Bool` fields normalize non-zero to `true`, and
    /// every `Str` field transfers its `ptr`/`len` pair into an owning
    /// `%T.Str`. Trailing padding words are ignored.
    fn emit_octo_affine_struct_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Struct(name) = ty else {
            unreachable!("C ABI affine struct conversion requires a struct type");
        };
        let def = self
            .defs
            .struct_def(name)
            .expect("validated affine struct definition");
        let ll = llvm_ty(ty);
        let cabi = cabi_affine_struct_llvm(ty);
        let mut current: Option<String> = None;
        let mut word = 0usize;
        for (index, field) in def.fields.iter().enumerate() {
            let base = current.clone().unwrap_or_else(|| "undef".to_string());
            let next = self.new_temp();
            match &field.ty {
                Ty::Int => {
                    let raw = self.new_temp();
                    self.ins(Instruction::extract_value(
                        raw.clone(),
                        Type::named(cabi.clone()),
                        Value::from(value),
                        word as u32,
                    ));
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::I64,
                        Value::from(raw),
                        index as u32,
                    ));
                    word += 1;
                }
                Ty::Bool => {
                    let raw = self.new_temp();
                    self.ins(Instruction::extract_value(
                        raw.clone(),
                        Type::named(cabi.clone()),
                        Value::from(value),
                        word as u32,
                    ));
                    let flag = self.new_temp();
                    self.ins(Instruction::icmp(
                        flag.clone(),
                        CmpPred::Ne,
                        Type::I64,
                        Value::from(raw),
                        Value::from("0"),
                    ));
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::I1,
                        Value::from(flag),
                        index as u32,
                    ));
                    word += 1;
                }
                Ty::Str => {
                    let raw_ptr = self.new_temp();
                    self.ins(Instruction::extract_value(
                        raw_ptr.clone(),
                        Type::named(cabi.clone()),
                        Value::from(value),
                        word as u32,
                    ));
                    let raw_len = self.new_temp();
                    self.ins(Instruction::extract_value(
                        raw_len.clone(),
                        Type::named(cabi.clone()),
                        Value::from(value),
                        (word + 1) as u32,
                    ));
                    let ptr = self.new_temp();
                    self.ins(Instruction::inttoptr(
                        ptr.clone(),
                        Value::from(raw_ptr),
                        Type::Ptr,
                    ));
                    let s0 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s0.clone(),
                        Type::named("%T.Str"),
                        Value::from("undef"),
                        Type::Ptr,
                        Value::from(ptr),
                        0,
                    ));
                    let s1 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s1.clone(),
                        Type::named("%T.Str"),
                        Value::from(s0),
                        Type::I64,
                        Value::from(raw_len),
                        1,
                    ));
                    let s2 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s2.clone(),
                        Type::named("%T.Str"),
                        Value::from(s1),
                        Type::I1,
                        Value::from("true"),
                        2,
                    ));
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::named("%T.Str"),
                        Value::from(s2),
                        index as u32,
                    ));
                    word += 2;
                }
                field_ty if is_c_abi_affine_tuple_type(field_ty, self.defs) => {
                    let tuple_words = crate::abi::c_abi_tuple_c_words(field_ty, self.defs)
                        .expect("validated affine tuple field");
                    let words: Vec<String> = (0..tuple_words)
                        .map(|leaf| self.emit_extract_cabi_flat_word(&cabi, value, word + leaf))
                        .collect();
                    word += tuple_words;
                    let tuple_cabi = cabi_affine_tuple_llvm(field_ty, self.defs);
                    let built = self.emit_build_cabi_flat_row(&tuple_cabi, &words);
                    let field_value = self.emit_octo_affine_tuple_from_cabi(field_ty, &built);
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::from(llvm_ty(field_ty)),
                        Value::from(field_value),
                        index as u32,
                    ));
                }
                field_ty if is_c_abi_affine_struct_type(field_ty, self.defs) => {
                    let struct_words = c_abi_affine_struct_c_words(field_ty, self.defs)
                        .expect("validated affine struct field");
                    let words: Vec<String> = (0..struct_words)
                        .map(|leaf| self.emit_extract_cabi_flat_word(&cabi, value, word + leaf))
                        .collect();
                    word += struct_words;
                    let struct_cabi = cabi_affine_struct_llvm(field_ty);
                    let built = self.emit_build_cabi_flat_row(&struct_cabi, &words);
                    let field_value = self.emit_octo_affine_struct_from_cabi(field_ty, &built);
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::from(llvm_ty(field_ty)),
                        Value::from(field_value),
                        index as u32,
                    ));
                }
                field_ty if is_c_abi_affine_user_enum_type(field_ty, self.defs) => {
                    let enum_words = c_abi_affine_user_enum_c_words(field_ty, self.defs)
                        .expect("validated affine enum field");
                    let words: Vec<String> = (0..enum_words)
                        .map(|leaf| self.emit_extract_cabi_flat_word(&cabi, value, word + leaf))
                        .collect();
                    word += enum_words;
                    let enum_cabi = cabi_affine_user_enum_llvm(field_ty, self.defs);
                    let built = self.emit_build_cabi_flat_row(&enum_cabi, &words);
                    let field_value = self.emit_octo_affine_user_enum_from_cabi(field_ty, &built);
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::from(llvm_ty(field_ty)),
                        Value::from(field_value),
                        index as u32,
                    ));
                }
                field_ty if is_c_abi_scalar_user_enum_type(field_ty, self.defs) => {
                    let enum_words = c_abi_scalar_user_enum_c_words(
                        c_abi_scalar_user_enum_max_fields(field_ty, self.defs)
                            .expect("validated scalar enum field"),
                    );
                    let words: Vec<String> = (0..enum_words)
                        .map(|leaf| self.emit_extract_cabi_flat_word(&cabi, value, word + leaf))
                        .collect();
                    word += enum_words;
                    let field_value = self.emit_octo_scalar_user_enum_from_words(field_ty, &words);
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::from(llvm_ty(field_ty)),
                        Value::from(field_value),
                        index as u32,
                    ));
                }
                field_ty @ (Ty::Struct(_) | Ty::Tuple(_) | Ty::Vector(..)) => {
                    let leaves =
                        crate::abi::c_abi_scalar_struct_field_leaf_count(field_ty, self.defs)
                            .expect("validated affine struct field");
                    let words: Vec<String> = (0..leaves)
                        .map(|leaf| self.emit_extract_cabi_flat_word(&cabi, value, word + leaf))
                        .collect();
                    word += leaves;
                    let field_value =
                        self.emit_octo_scalar_struct_field_from_words(field_ty, &words);
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(ll.clone()),
                        Value::from(base),
                        Type::from(llvm_ty(field_ty)),
                        Value::from(field_value),
                        index as u32,
                    ));
                }
                _ => unreachable!("resolver restricts C ABI affine struct fields"),
            }
            current = Some(next);
        }
        current.unwrap_or_else(|| "undef".to_string())
    }

    /// Convert an internal scalar-payload user enum (`Ty::Enum`, D343,
    /// D418, D436) to its C-ABI row (`%T.CEnum` for zero/one-word enums,
    /// `%T.CEnum_<Name>` for multi-word enums). Word 0 is the variant index;
    /// each variant field flattens to scalar leaves (plain `Int`/`Bool`,
    /// nested scalar struct/tuple/vector recursively), and each payload word
    /// selects the active variant's leaf, zeroing absent/inactive words.
    fn emit_cabi_scalar_user_enum_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Enum(name) = ty else {
            unreachable!("C ABI scalar user enum conversion requires an enum type");
        };
        let variants = self
            .defs
            .enum_def(name)
            .expect("validated enum")
            .variants
            .clone();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let max_fields = c_abi_scalar_user_enum_max_fields(ty, self.defs).expect("validated enum");
        let c_words = c_abi_scalar_user_enum_c_words(max_fields);
        let payload_words = c_words - 1;
        let c_ll = Type::named(cabi_scalar_user_enum_llvm(ty, self.defs));
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let mut variant_words: Vec<Vec<String>> = Vec::with_capacity(variants.len());
        for (variant_index, variant) in variants.iter().enumerate() {
            let payload_struct = if variant.fields.is_empty() {
                None
            } else {
                let payload_struct = self.new_temp();
                self.ins(Instruction::extract_value(
                    payload_struct.clone(),
                    Type::from(ll.clone()),
                    Value::from(value),
                    (variant_index + 1) as u32,
                ));
                Some(payload_struct)
            };
            let mut words = Vec::with_capacity(payload_words);
            if let Some(payload_struct) = &payload_struct {
                for (field_index, field_ty) in variant.fields.iter().enumerate() {
                    let field = self.new_temp();
                    self.ins(Instruction::extract_value(
                        field.clone(),
                        Type::from(format!("%T.P_{key}_{variant_index}")),
                        Value::from(payload_struct.clone()),
                        field_index as u32,
                    ));
                    words.extend(self.emit_cabi_scalar_struct_field_words(field_ty, &field));
                }
            }
            while words.len() < payload_words {
                words.push("0".to_string());
            }
            variant_words.push(words);
        }
        let last = variant_words.len() - 1;
        let mut selected_words = Vec::with_capacity(payload_words);
        for field_index in 0..payload_words {
            let mut payload = variant_words[last][field_index].clone();
            for variant_index in (0..last).rev() {
                let cond = self.new_temp();
                self.ins(Instruction::icmp(
                    cond.clone(),
                    CmpPred::Eq,
                    Type::I64,
                    Value::from(tag.clone()),
                    Value::from(variant_index.to_string()),
                ));
                let selected = self.new_temp();
                self.ins(Instruction::select(
                    selected.clone(),
                    Value::from(cond),
                    Type::I64,
                    Value::from(variant_words[variant_index][field_index].clone()),
                    Value::from(payload),
                ));
                payload = selected;
            }
            selected_words.push(payload);
        }
        let mut current = self.new_temp();
        self.ins(Instruction::insert_value(
            current.clone(),
            c_ll.clone(),
            Value::from("undef"),
            Type::I64,
            Value::from(tag),
            0,
        ));
        for (word_index, payload) in selected_words.into_iter().enumerate() {
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                c_ll.clone(),
                Value::from(current),
                Type::I64,
                Value::from(payload),
                (word_index + 1) as u32,
            ));
            current = next;
        }
        current
    }

    /// Convert a C-ABI scalar user-enum row to an internal user enum (D343,
    /// D418, D436). Tags `0..variant_count-1` select their variant; other
    /// tags normalize to the last variant. Each active field's flattened
    /// leaf words rebuild the field (with `Bool` normalization and nested
    /// scalar struct/tuple/vector reconstruction); inactive payload words
    /// are ignored.
    fn emit_octo_scalar_user_enum_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Enum(name) = ty else {
            unreachable!("C ABI scalar user enum conversion requires an enum type");
        };
        let variants = self
            .defs
            .enum_def(name)
            .expect("validated enum")
            .variants
            .clone();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let max_fields = c_abi_scalar_user_enum_max_fields(ty, self.defs).expect("validated enum");
        let c_words = c_abi_scalar_user_enum_c_words(max_fields);
        let c_ll = Type::named(cabi_scalar_user_enum_llvm(ty, self.defs));
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            c_ll.clone(),
            Value::from(value),
            0,
        ));
        let mut raw_words = Vec::with_capacity(c_words - 1);
        for word_index in 1..c_words {
            let raw_word = self.new_temp();
            self.ins(Instruction::extract_value(
                raw_word.clone(),
                c_ll.clone(),
                Value::from(value),
                word_index as u32,
            ));
            raw_words.push(raw_word);
        }
        let mut candidates = Vec::with_capacity(variants.len());
        for (variant_index, variant) in variants.iter().enumerate() {
            let e0 = self.new_temp();
            self.ins(Instruction::insert_value(
                e0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from(variant_index.to_string()),
                0,
            ));
            let candidate = if variant.fields.is_empty() {
                e0
            } else {
                let payload_ll = format!("%T.P_{key}_{variant_index}");
                let mut payload = "undef".to_string();
                let mut word_offset = 0usize;
                for (field_index, field_ty) in variant.fields.iter().enumerate() {
                    let leaves = c_abi_scalar_struct_field_leaf_count(field_ty, self.defs)
                        .expect("validated scalar enum field");
                    let words: Vec<String> = raw_words[word_offset..word_offset + leaves].to_vec();
                    word_offset += leaves;
                    let field_value =
                        self.emit_octo_scalar_struct_field_from_words(field_ty, &words);
                    let next = self.new_temp();
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::from(payload_ll.clone()),
                        Value::from(payload),
                        Type::from(llvm_ty(field_ty)),
                        Value::from(field_value),
                        field_index as u32,
                    ));
                    payload = next;
                }
                let e1 = self.new_temp();
                self.ins(Instruction::insert_value(
                    e1.clone(),
                    Type::from(ll.clone()),
                    Value::from(e0),
                    Type::from(payload_ll),
                    Value::from(payload),
                    (variant_index + 1) as u32,
                ));
                e1
            };
            candidates.push(candidate);
        }
        let last = candidates.len() - 1;
        let mut current = candidates[last].clone();
        for variant_index in (0..last).rev() {
            let cond = self.new_temp();
            self.ins(Instruction::icmp(
                cond.clone(),
                CmpPred::Eq,
                Type::I64,
                Value::from(raw_tag.clone()),
                Value::from(variant_index.to_string()),
            ));
            let selected = self.new_temp();
            self.ins(Instruction::select(
                selected.clone(),
                Value::from(cond),
                Type::from(ll.clone()),
                Value::from(candidates[variant_index].clone()),
                Value::from(current),
            ));
            current = selected;
        }
        current
    }

    /// Flatten one scalar-payload user enum (`Ty::Enum`, D343, D418, D444)
    /// into its fixed-width C-ABI row words (`%T.CEnum` for zero/one-field
    /// enums, `%T.CEnum_<Name>` otherwise): word 0 is the variant tag and
    /// each later word is one flattened scalar leaf of the active variant,
    /// zeroing inactive words.
    fn emit_cabi_scalar_user_enum_field_words(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        let converted = self.emit_cabi_scalar_user_enum_from_octo(ty, value);
        let cabi = cabi_scalar_user_enum_llvm(ty, self.defs);
        let max_fields =
            c_abi_scalar_user_enum_max_fields(ty, self.defs).expect("validated scalar enum");
        let words = c_abi_scalar_user_enum_c_words(max_fields);
        (0..words)
            .map(|index| self.emit_extract_cabi_flat_word(&cabi, &converted, index))
            .collect()
    }

    /// Rebuild one scalar-payload user enum (`Ty::Enum`, D343, D418, D444)
    /// from its fixed-width C-ABI row words, normalizing out-of-range tags to
    /// the last variant and `Bool` leaves to `0`/`1`.
    fn emit_octo_scalar_user_enum_from_words(&mut self, ty: &Ty, words: &[String]) -> String {
        let cabi = cabi_scalar_user_enum_llvm(ty, self.defs);
        let c_words = c_abi_scalar_user_enum_c_words(
            c_abi_scalar_user_enum_max_fields(ty, self.defs).expect("validated scalar enum"),
        );
        let mut padded: Vec<String> = words.to_vec();
        while padded.len() < c_words {
            padded.push(String::from("0"));
        }
        let built = self.emit_build_cabi_flat_row(&cabi, &padded);
        self.emit_octo_scalar_user_enum_from_cabi(ty, &built)
    }

    /// Emit the flattened C payload words for one affine user-enum variant
    /// from the internal enum value (D346, D431, D437, D441), zero-padding
    /// through `payload_words`. Unit variants produce all zeros, each active
    /// `Str` field transfers an owned buffer or clones a borrowed literal
    /// through `octo_str_clone`, every scalar field (`Int`/`Bool` or nested
    /// scalar user struct/tuple/vector) flattens through the D435 helper, and
    /// every affine structural tuple field converts through the D439 tuple
    /// helper and splices its flattened words.
    #[allow(clippy::too_many_arguments)]
    fn emit_cabi_affine_user_enum_variant_words(
        &mut self,
        ty_ll: &str,
        key: &str,
        value: &str,
        variant_index: usize,
        fields: &[Ty],
        payload_words: usize,
    ) -> Vec<String> {
        let payload_struct = if fields.is_empty() {
            None
        } else {
            let payload_struct = self.new_temp();
            self.ins(Instruction::extract_value(
                payload_struct.clone(),
                Type::from(ty_ll.to_string()),
                Value::from(value),
                (variant_index + 1) as u32,
            ));
            Some(payload_struct)
        };
        let payload_ll = format!("%T.P_{key}_{variant_index}");
        let mut words = Vec::with_capacity(payload_words);
        for (field_index, field_ty) in fields.iter().enumerate() {
            let payload_struct = payload_struct.as_ref().expect("non-empty variant");
            let field = self.new_temp();
            self.ins(Instruction::extract_value(
                field.clone(),
                Type::from(payload_ll.clone()),
                Value::from(payload_struct.clone()),
                field_index as u32,
            ));
            if *field_ty == Ty::Str {
                let ptr = self.new_temp();
                self.ins(Instruction::extract_value(
                    ptr.clone(),
                    Type::named("%T.Str"),
                    Value::from(field.clone()),
                    0,
                ));
                let len = self.new_temp();
                self.ins(Instruction::extract_value(
                    len.clone(),
                    Type::named("%T.Str"),
                    Value::from(field.clone()),
                    1,
                ));
                let owned = self.new_temp();
                self.ins(Instruction::extract_value(
                    owned.clone(),
                    Type::named("%T.Str"),
                    Value::from(field),
                    2,
                ));
                let owned_label = self.new_label("cabi_affenum_owned");
                let clone_label = self.new_label("cabi_affenum_clone");
                let merge_label = self.new_label("cabi_affenum_str");
                self.ins(Instruction::cond_br(
                    Value::from(owned),
                    owned_label.clone(),
                    clone_label.clone(),
                ));
                self.begin_block(&owned_label);
                let ptr_int = self.new_temp();
                self.ins(Instruction::ptrtoint(
                    ptr_int.clone(),
                    Value::from(ptr.clone()),
                    Type::I64,
                ));
                let owned_pred = self.current_block.clone();
                self.ins(Instruction::br(merge_label.clone()));
                self.begin_block(&clone_label);
                let cloned = self.new_temp();
                self.ins(Instruction::call(
                    Some(cloned.clone()),
                    RetType::plain(Type::Ptr),
                    Value::global("@octo_str_clone"),
                    vec![
                        ir::CallArg::new(Type::Ptr, Value::from(ptr)),
                        ir::CallArg::new(Type::I64, Value::from(len.clone())),
                    ],
                ));
                let cloned_int = self.new_temp();
                self.ins(Instruction::ptrtoint(
                    cloned_int.clone(),
                    Value::from(cloned),
                    Type::I64,
                ));
                let clone_pred = self.current_block.clone();
                self.ins(Instruction::br(merge_label.clone()));
                self.begin_block(&merge_label);
                let word = self.new_temp();
                self.ins(Instruction::phi(
                    word.clone(),
                    Type::I64,
                    vec![
                        (Value::from(ptr_int), owned_pred),
                        (Value::from(cloned_int), clone_pred),
                    ],
                ));
                words.push(word);
                words.push(len);
            } else if is_c_abi_affine_tuple_type(field_ty, self.defs) {
                let converted = self.emit_cabi_affine_tuple_from_octo(field_ty, &field);
                let cabi_tuple = cabi_affine_tuple_llvm(field_ty, self.defs);
                let tuple_words = crate::abi::c_abi_tuple_c_words(field_ty, self.defs)
                    .expect("validated affine tuple field");
                for index in 0..tuple_words {
                    words.push(self.emit_extract_cabi_flat_word(&cabi_tuple, &converted, index));
                }
            } else if is_c_abi_affine_struct_type(field_ty, self.defs) {
                let converted = self.emit_cabi_affine_struct_from_octo(field_ty, &field);
                let cabi_struct = cabi_affine_struct_llvm(field_ty);
                let struct_words = c_abi_affine_struct_c_words(field_ty, self.defs)
                    .expect("validated affine struct field");
                for index in 0..struct_words {
                    words.push(self.emit_extract_cabi_flat_word(&cabi_struct, &converted, index));
                }
            } else if is_c_abi_affine_user_enum_type(field_ty, self.defs) {
                let converted = self.emit_cabi_affine_user_enum_from_octo(field_ty, &field);
                let cabi_enum = cabi_affine_user_enum_llvm(field_ty, self.defs);
                let enum_words = c_abi_affine_user_enum_c_words(field_ty, self.defs)
                    .expect("validated affine enum field");
                for index in 0..enum_words {
                    words.push(self.emit_extract_cabi_flat_word(&cabi_enum, &converted, index));
                }
            } else if is_c_abi_scalar_user_enum_type(field_ty, self.defs) {
                words.extend(self.emit_cabi_scalar_user_enum_field_words(field_ty, &field));
            } else {
                words.extend(self.emit_cabi_scalar_struct_field_words(field_ty, &field));
            }
        }
        while words.len() < payload_words {
            words.push("0".to_string());
        }
        words
    }

    /// Convert an internal affine-payload user enum (`Ty::Enum`, D346, D431,
    /// D437) to its C-ABI row (`%T.CEnumAffine` or `%T.CEnumAffine_<Name>`).
    /// Word 0 is the variant index; payload words flatten each variant's
    /// fields in declaration order (one word per scalar leaf, two per `Str`),
    /// zeroing absent/inactive words. Tags outside `0..variant_count-1`
    /// normalize to the last variant.
    fn emit_cabi_affine_user_enum_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Enum(name) = ty else {
            unreachable!("C ABI affine user enum conversion requires an enum type");
        };
        let variants = self
            .defs
            .enum_def(name)
            .expect("validated enum")
            .variants
            .clone();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let cabi = cabi_affine_user_enum_llvm(ty, self.defs);
        let payload_words =
            c_abi_affine_user_enum_c_words(ty, self.defs).expect("validated affine enum") - 1;
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let last = variants.len() - 1;
        let variant_labels: Vec<String> = (0..variants.len())
            .map(|index| self.new_label(&format!("cabi_affenum_v{index}")))
            .collect();
        for index in 0..last {
            let next = if index + 1 == last {
                variant_labels[last].clone()
            } else {
                self.new_label(&format!("cabi_affenum_check_{index}"))
            };
            let cond = self.new_temp();
            self.ins(Instruction::icmp(
                cond.clone(),
                CmpPred::Eq,
                Type::I64,
                Value::from(tag.clone()),
                Value::from(index.to_string()),
            ));
            self.ins(Instruction::cond_br(
                Value::from(cond),
                variant_labels[index].clone(),
                next.clone(),
            ));
            self.begin_block(&next);
        }
        let merge_label = self.new_label("cabi_affenum_merge");
        let mut incoming: Vec<(String, Vec<String>, String)> = Vec::with_capacity(variants.len());
        let words = self.emit_cabi_affine_user_enum_variant_words(
            &ll,
            &key,
            value,
            last,
            &variants[last].fields,
            payload_words,
        );
        self.ins(Instruction::br(merge_label.clone()));
        incoming.push((last.to_string(), words, self.current_block.clone()));
        for index in 0..last {
            self.begin_block(&variant_labels[index]);
            let words = self.emit_cabi_affine_user_enum_variant_words(
                &ll,
                &key,
                value,
                index,
                &variants[index].fields,
                payload_words,
            );
            self.ins(Instruction::br(merge_label.clone()));
            incoming.push((index.to_string(), words, self.current_block.clone()));
        }
        self.begin_block(&merge_label);
        let tag_phi = self.new_temp();
        self.ins(Instruction::phi(
            tag_phi.clone(),
            Type::I64,
            incoming
                .iter()
                .map(|(tag, _, from)| (Value::from(tag.clone()), from.clone()))
                .collect(),
        ));
        let mut word_phis = Vec::with_capacity(payload_words);
        for word_index in 0..payload_words {
            let phi = self.new_temp();
            self.ins(Instruction::phi(
                phi.clone(),
                Type::I64,
                incoming
                    .iter()
                    .map(|(_, words, from)| (Value::from(words[word_index].clone()), from.clone()))
                    .collect(),
            ));
            word_phis.push(phi);
        }
        let mut current = "undef".to_string();
        for (field, word) in std::iter::once(tag_phi)
            .chain(word_phis.into_iter())
            .enumerate()
        {
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(cabi.clone()),
                Value::from(current),
                Type::I64,
                Value::from(word),
                field as u32,
            ));
            current = next;
        }
        current
    }

    /// Convert a C-ABI `%T.CEnumAffine` or `%T.CEnumAffine_<Name>` row to an
    /// internal affine-payload user enum (D346, D431, D437, D441). Tags
    /// `0..variant_count-1` select their variant; other tags normalize to the
    /// last variant. Each variant reads its fields from the flattened C
    /// payload words: scalar fields (`Int`/`Bool` or nested scalar user
    /// struct/tuple/vector) rebuild through the D435 helper, affine structural
    /// tuple fields rebuild through the D439 tuple helper, and each active
    /// `Str` field transfers its ptr/len pair into an owning `%T.Str`.
    fn emit_octo_affine_user_enum_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Enum(name) = ty else {
            unreachable!("C ABI affine user enum conversion requires an enum type");
        };
        let variants = self
            .defs
            .enum_def(name)
            .expect("validated enum")
            .variants
            .clone();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let cabi = cabi_affine_user_enum_llvm(ty, self.defs);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(cabi.clone()),
            Value::from(value),
            0,
        ));
        let mut candidates = Vec::with_capacity(variants.len());
        for (variant_index, variant) in variants.iter().enumerate() {
            let e0 = self.new_temp();
            self.ins(Instruction::insert_value(
                e0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from(variant_index.to_string()),
                0,
            ));
            if variant.fields.is_empty() {
                candidates.push(e0);
                continue;
            }
            let payload_ll = format!("%T.P_{key}_{variant_index}");
            let mut payload = "undef".to_string();
            let mut word = 0usize;
            for (field_index, field_ty) in variant.fields.iter().enumerate() {
                let (field_ll, field_value) = if *field_ty == Ty::Str {
                    let raw_ptr = self.new_temp();
                    self.ins(Instruction::extract_value(
                        raw_ptr.clone(),
                        Type::named(cabi.clone()),
                        Value::from(value),
                        (1 + word) as u32,
                    ));
                    let raw_len = self.new_temp();
                    self.ins(Instruction::extract_value(
                        raw_len.clone(),
                        Type::named(cabi.clone()),
                        Value::from(value),
                        (2 + word) as u32,
                    ));
                    word += 2;
                    let ptr = self.new_temp();
                    self.ins(Instruction::inttoptr(
                        ptr.clone(),
                        Value::from(raw_ptr),
                        Type::Ptr,
                    ));
                    let s0 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s0.clone(),
                        Type::named("%T.Str"),
                        Value::from("undef"),
                        Type::Ptr,
                        Value::from(ptr),
                        0,
                    ));
                    let s1 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s1.clone(),
                        Type::named("%T.Str"),
                        Value::from(s0),
                        Type::I64,
                        Value::from(raw_len),
                        1,
                    ));
                    let s2 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        s2.clone(),
                        Type::named("%T.Str"),
                        Value::from(s1),
                        Type::I1,
                        Value::from("true"),
                        2,
                    ));
                    (Type::named("%T.Str"), s2)
                } else if is_c_abi_affine_tuple_type(field_ty, self.defs) {
                    let tuple_words = crate::abi::c_abi_tuple_c_words(field_ty, self.defs)
                        .expect("validated affine tuple field");
                    let raw_words: Vec<String> = (0..tuple_words)
                        .map(|leaf| {
                            let raw = self.new_temp();
                            self.ins(Instruction::extract_value(
                                raw.clone(),
                                Type::named(cabi.clone()),
                                Value::from(value),
                                (1 + word + leaf) as u32,
                            ));
                            raw
                        })
                        .collect();
                    word += tuple_words;
                    let tuple_cabi = cabi_affine_tuple_llvm(field_ty, self.defs);
                    let built = self.emit_build_cabi_flat_row(&tuple_cabi, &raw_words);
                    let rebuilt = self.emit_octo_affine_tuple_from_cabi(field_ty, &built);
                    (Type::from(llvm_ty(field_ty)), rebuilt)
                } else if is_c_abi_affine_struct_type(field_ty, self.defs) {
                    let struct_words = c_abi_affine_struct_c_words(field_ty, self.defs)
                        .expect("validated affine struct field");
                    let raw_words: Vec<String> = (0..struct_words)
                        .map(|leaf| {
                            let raw = self.new_temp();
                            self.ins(Instruction::extract_value(
                                raw.clone(),
                                Type::named(cabi.clone()),
                                Value::from(value),
                                (1 + word + leaf) as u32,
                            ));
                            raw
                        })
                        .collect();
                    word += struct_words;
                    let struct_cabi = cabi_affine_struct_llvm(field_ty);
                    let built = self.emit_build_cabi_flat_row(&struct_cabi, &raw_words);
                    let rebuilt = self.emit_octo_affine_struct_from_cabi(field_ty, &built);
                    (Type::from(llvm_ty(field_ty)), rebuilt)
                } else if is_c_abi_affine_user_enum_type(field_ty, self.defs) {
                    let enum_words = c_abi_affine_user_enum_c_words(field_ty, self.defs)
                        .expect("validated affine enum field");
                    let raw_words: Vec<String> = (0..enum_words)
                        .map(|leaf| {
                            let raw = self.new_temp();
                            self.ins(Instruction::extract_value(
                                raw.clone(),
                                Type::named(cabi.clone()),
                                Value::from(value),
                                (1 + word + leaf) as u32,
                            ));
                            raw
                        })
                        .collect();
                    word += enum_words;
                    let enum_cabi = cabi_affine_user_enum_llvm(field_ty, self.defs);
                    let built = self.emit_build_cabi_flat_row(&enum_cabi, &raw_words);
                    let rebuilt = self.emit_octo_affine_user_enum_from_cabi(field_ty, &built);
                    (Type::from(llvm_ty(field_ty)), rebuilt)
                } else if is_c_abi_scalar_user_enum_type(field_ty, self.defs) {
                    let enum_words = c_abi_scalar_user_enum_c_words(
                        c_abi_scalar_user_enum_max_fields(field_ty, self.defs)
                            .expect("validated scalar enum field"),
                    );
                    let raw_words: Vec<String> = (0..enum_words)
                        .map(|leaf| {
                            let raw = self.new_temp();
                            self.ins(Instruction::extract_value(
                                raw.clone(),
                                Type::named(cabi.clone()),
                                Value::from(value),
                                (1 + word + leaf) as u32,
                            ));
                            raw
                        })
                        .collect();
                    word += enum_words;
                    let rebuilt = self.emit_octo_scalar_user_enum_from_words(field_ty, &raw_words);
                    (Type::from(llvm_ty(field_ty)), rebuilt)
                } else {
                    let leaves = c_abi_scalar_struct_field_leaf_count(field_ty, self.defs)
                        .expect("validated affine user enum scalar field");
                    let raw_words: Vec<String> = (0..leaves)
                        .map(|leaf| {
                            let raw = self.new_temp();
                            self.ins(Instruction::extract_value(
                                raw.clone(),
                                Type::named(cabi.clone()),
                                Value::from(value),
                                (1 + word + leaf) as u32,
                            ));
                            raw
                        })
                        .collect();
                    word += leaves;
                    let rebuilt =
                        self.emit_octo_scalar_struct_field_from_words(field_ty, &raw_words);
                    (Type::from(llvm_ty(field_ty)), rebuilt)
                };
                let next = self.new_temp();
                self.ins(Instruction::insert_value(
                    next.clone(),
                    Type::from(payload_ll.clone()),
                    Value::from(payload),
                    field_ll,
                    Value::from(field_value),
                    field_index as u32,
                ));
                payload = next;
            }
            let e1 = self.new_temp();
            self.ins(Instruction::insert_value(
                e1.clone(),
                Type::from(ll.clone()),
                Value::from(e0),
                Type::from(payload_ll),
                Value::from(payload),
                (variant_index + 1) as u32,
            ));
            candidates.push(e1);
        }
        let last = candidates.len() - 1;
        let mut current = candidates[last].clone();
        for variant_index in (0..last).rev() {
            let cond = self.new_temp();
            self.ins(Instruction::icmp(
                cond.clone(),
                CmpPred::Eq,
                Type::I64,
                Value::from(raw_tag.clone()),
                Value::from(variant_index.to_string()),
            ));
            let selected = self.new_temp();
            self.ins(Instruction::select(
                selected.clone(),
                Value::from(cond),
                Type::from(ll.clone()),
                Value::from(candidates[variant_index].clone()),
                Value::from(current),
            ));
            current = selected;
        }
        current
    }

    /// Convert an internal octo list to the C-ABI `%T.CList` view (D036,
    /// D095, D097). Scalar lists transfer their existing buffer; `List[Str]`
    /// allocates a `%T.CStr` element array, transfers owned string buffers,
    /// clones non-owned strings, and frees the old internal element array;
    /// nested lists recursively convert each element into a `%T.CList` array
    /// before freeing the old outer internal array.
    fn emit_cabi_list_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::List(inner) = ty else {
            unreachable!("C ABI list conversion requires a list type");
        };
        let inner_ty = inner.as_ref();
        let list_ll = llvm_ty(ty);
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::from(list_ll.clone()),
            Value::from(value),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::from(list_ll.clone()),
            Value::from(value),
            1,
        ));
        if matches!(inner_ty, Ty::Int | Ty::Bool) {
            let v0 = self.new_temp();
            self.ins(Instruction::insert_value(
                v0.clone(),
                Type::named("%T.CList"),
                Value::from("undef"),
                Type::Ptr,
                Value::from(ptr.clone()),
                0,
            ));
            let v1 = self.new_temp();
            self.ins(Instruction::insert_value(
                v1.clone(),
                Type::named("%T.CList"),
                Value::from(v0.clone()),
                Type::I64,
                Value::from(len.clone()),
                1,
            ));
            return v1;
        }
        let is_str = matches!(inner_ty, Ty::Str);
        let is_option = is_c_abi_option_type(inner_ty);
        let is_result = is_c_abi_result_type(inner_ty);
        let is_scalar_user_enum = is_c_abi_scalar_user_enum_type(inner_ty, self.defs);
        let is_affine_user_enum = is_c_abi_affine_user_enum_type(inner_ty, self.defs);
        let is_scalar_tuple = is_c_abi_scalar_tuple_type_with_defs(inner_ty, self.defs);
        let is_affine_tuple = is_c_abi_affine_tuple_type(inner_ty, self.defs);
        let is_scalar_struct = is_c_abi_scalar_struct_type(inner_ty, self.defs);
        let is_affine_struct = is_c_abi_affine_struct_type(inner_ty, self.defs);
        let is_scalar_vector = is_c_abi_scalar_vector_type(inner_ty);
        let scalar_struct_ll = if is_scalar_struct {
            Some(cabi_scalar_struct_llvm(inner_ty))
        } else {
            None
        };
        let affine_struct_ll = if is_affine_struct {
            Some(cabi_affine_struct_llvm(inner_ty))
        } else {
            None
        };
        let c_elem_ll: String = if is_str {
            "%T.CStr".to_string()
        } else if is_c_abi_nested_str_option_type(inner_ty) {
            c_abi_nested_str_option_llvm_name(
                c_abi_nested_str_option_depth(inner_ty).expect("nested str option depth"),
            )
        } else if is_c_abi_str_option_type(inner_ty) {
            "%T.COptionStr".to_string()
        } else if is_c_abi_nested_scalar_option_type(inner_ty) {
            cabi_nested_scalar_option_llvm(inner_ty)
        } else if is_c_abi_scalar_option_type(inner_ty) {
            "%T.COption".to_string()
        } else if is_c_abi_list_option_type(inner_ty) {
            "%T.COptionList".to_string()
        } else if is_c_abi_tuple_option_type(inner_ty) {
            cabi_tuple_option_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_struct_option_type(inner_ty) {
            cabi_struct_option_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_vector_option_type(inner_ty) {
            cabi_vector_option_llvm_name(inner_ty)
        } else if is_c_abi_mixed_result_option_type(inner_ty) {
            "%T.COptionMixedResult".to_string()
        } else if is_c_abi_str_result_option_type(inner_ty) {
            "%T.COptionStrResult".to_string()
        } else if is_c_abi_option_str_result_option_type(inner_ty) {
            "%T.COptionOptionStrResult".to_string()
        } else if is_c_abi_enum_option_type(inner_ty) {
            cabi_enum_option_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_str_result_type(inner_ty) {
            "%T.CResultStr".to_string()
        } else if is_c_abi_mixed_str_result_type(inner_ty) {
            "%T.CResultMixed".to_string()
        } else if is_c_abi_scalar_result_type(inner_ty) {
            "%T.CResult".to_string()
        } else if is_c_abi_tuple_result_type(inner_ty) {
            cabi_tuple_result_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_struct_result_type(inner_ty) {
            cabi_struct_result_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_vector_result_type(inner_ty) {
            cabi_vector_result_llvm_name(inner_ty)
        } else if is_c_abi_enum_result_type(inner_ty) {
            cabi_enum_result_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_option_str_result_type(inner_ty) {
            "%T.CResultOptionStr".to_string()
        } else if is_scalar_user_enum {
            cabi_scalar_user_enum_llvm(inner_ty, self.defs)
        } else if is_affine_user_enum {
            cabi_affine_user_enum_llvm(inner_ty, self.defs)
        } else if is_scalar_tuple {
            cabi_scalar_tuple_llvm(inner_ty, self.defs)
        } else if is_affine_tuple {
            cabi_affine_tuple_llvm(inner_ty, self.defs)
        } else if is_scalar_struct {
            scalar_struct_ll
                .as_deref()
                .unwrap_or("%T.CList")
                .to_string()
        } else if is_affine_struct {
            affine_struct_ll
                .as_deref()
                .unwrap_or("%T.CList")
                .to_string()
        } else if is_scalar_vector {
            cabi_scalar_vector_llvm(inner_ty)
        } else {
            "%T.CList".to_string()
        };
        let internal_elem_ll = llvm_ty(inner_ty);
        let sz_ptr = self.new_temp();
        self.ins(Instruction::gep(
            sz_ptr.clone(),
            Type::from(c_elem_ll.clone()),
            Value::from("null"),
            vec![(Type::I64, Value::from(len.clone()))],
        ));
        let sz = self.new_temp();
        self.ins(Instruction::ptrtoint(
            sz.clone(),
            Value::from(sz_ptr.clone()),
            Type::I64,
        ));
        let cbase = self.new_temp();
        self.ins(Instruction::call(
            Some(cbase.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_alloc"),
            vec![ir::CallArg::new(Type::I64, Value::from(sz.clone()))],
        ));
        let pre_label = self.new_label("cabi_list_pre");
        let loop_label = self.new_label("cabi_list_loop");
        let body = self.new_label("cabi_list_body");
        let done = self.new_label("cabi_list_done");
        let merge_label = self.new_label("cabi_list_merge");
        let i = self.new_temp();
        let next = self.new_temp();
        self.ins(Instruction::br(pre_label.clone()));
        self.begin_block(&pre_label);
        self.ins(Instruction::br(loop_label.clone()));
        self.begin_block(&loop_label);
        self.ins(Instruction::phi(
            i.clone(),
            Type::I64,
            vec![
                (Value::from("0"), (pre_label.clone())),
                (Value::from(next.clone()), (merge_label.clone())),
            ],
        ));
        let cond = self.new_temp();
        self.ins(Instruction::icmp(
            cond.clone(),
            CmpPred::Slt,
            Type::I64,
            Value::from(i.clone()),
            Value::from(len.clone()),
        ));
        self.ins(Instruction::cond_br(
            Value::from(cond.clone()),
            body.clone(),
            done.clone(),
        ));
        self.begin_block(&body);
        let src = self.new_temp();
        self.ins(Instruction::gep(
            src.clone(),
            Type::from(internal_elem_ll.clone()),
            Value::from(ptr.clone()),
            vec![(Type::I64, Value::from(i.clone()))],
        ));
        let elem = self.new_temp();
        self.ins(Instruction::load(
            elem.clone(),
            Type::from(internal_elem_ll.clone()),
            Value::from(src.clone()),
        ));
        let stored_value = if is_str {
            let eptr = self.new_temp();
            self.ins(Instruction::extract_value(
                eptr.clone(),
                Type::named("%T.Str"),
                Value::from(elem.clone()),
                0,
            ));
            let elen = self.new_temp();
            self.ins(Instruction::extract_value(
                elen.clone(),
                Type::named("%T.Str"),
                Value::from(elem.clone()),
                1,
            ));
            let owned = self.new_temp();
            self.ins(Instruction::extract_value(
                owned.clone(),
                Type::named("%T.Str"),
                Value::from(elem.clone()),
                2,
            ));
            let own_label = self.new_label("cabi_str_owned");
            let clone_label = self.new_label("cabi_str_clone");
            self.ins(Instruction::cond_br(
                Value::from(owned.clone()),
                own_label.clone(),
                clone_label.clone(),
            ));
            self.begin_block(&own_label);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&clone_label);
            let cloned = self.new_temp();
            self.ins(Instruction::call(
                Some(cloned.clone()),
                RetType::plain(Type::Ptr),
                Value::global("@octo_str_clone"),
                vec![
                    ir::CallArg::new(Type::Ptr, Value::from(eptr.clone())),
                    ir::CallArg::new(Type::I64, Value::from(elen.clone())),
                ],
            ));
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let out_ptr = self.new_temp();
            self.ins(Instruction::phi(
                out_ptr.clone(),
                Type::Ptr,
                vec![
                    (Value::from(eptr.clone()), (own_label.clone())),
                    (Value::from(cloned.clone()), (clone_label.clone())),
                ],
            ));
            let c0 = self.new_temp();
            self.ins(Instruction::insert_value(
                c0.clone(),
                Type::named("%T.CStr"),
                Value::from("undef"),
                Type::Ptr,
                Value::from(out_ptr.clone()),
                0,
            ));
            let c1 = self.new_temp();
            self.ins(Instruction::insert_value(
                c1.clone(),
                Type::named("%T.CStr"),
                Value::from(c0.clone()),
                Type::I64,
                Value::from(elen.clone()),
                1,
            ));
            c1
        } else if is_option {
            let converted = self.emit_cabi_option_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_result {
            let converted = self.emit_cabi_result_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_scalar_user_enum {
            let converted = self.emit_cabi_scalar_user_enum_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_affine_user_enum {
            let converted = self.emit_cabi_affine_user_enum_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_scalar_tuple {
            let converted = self.emit_cabi_scalar_tuple_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_affine_tuple {
            let converted = self.emit_cabi_affine_tuple_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_scalar_struct {
            let converted = self.emit_cabi_scalar_struct_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_affine_struct {
            let converted = self.emit_cabi_affine_struct_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else if is_scalar_vector {
            let converted = self.emit_cabi_scalar_vector_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        } else {
            let converted = self.emit_cabi_list_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        };
        let dst = self.new_temp();
        self.ins(Instruction::gep(
            dst.clone(),
            Type::from(c_elem_ll.clone()),
            Value::from(cbase.clone()),
            vec![(Type::I64, Value::from(i.clone()))],
        ));
        self.ins(Instruction::store(
            Type::from(c_elem_ll.clone()),
            Value::from(stored_value.clone()),
            Value::from(dst.clone()),
        ));
        self.ins(Instruction::binary(
            next.clone(),
            BinaryOp::Add,
            Type::I64,
            Value::from(i.clone()),
            Value::from("1"),
        ));
        self.ins(Instruction::br(loop_label.clone()));
        self.begin_block(&done);
        self.ins(Instruction::call(
            None,
            RetType::plain(Type::Void),
            Value::global("@octo_free"),
            vec![ir::CallArg::new(Type::Ptr, Value::from(ptr.clone()))],
        ));
        let v0 = self.new_temp();
        self.ins(Instruction::insert_value(
            v0.clone(),
            Type::named("%T.CList"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(cbase.clone()),
            0,
        ));
        let v1 = self.new_temp();
        self.ins(Instruction::insert_value(
            v1.clone(),
            Type::named("%T.CList"),
            Value::from(v0.clone()),
            Type::I64,
            Value::from(len.clone()),
            1,
        ));
        v1
    }

    /// Convert a C-ABI `%T.CList` view to an internal octo list (D036, D095,
    /// D097). Scalar lists reuse the transferred buffer; `List[Str]` moves each
    /// `%T.CStr` string buffer into an owning `%T.Str` element array and frees
    /// the incoming C element array; nested lists recursively convert each
    /// `%T.CList` element into an internal list before freeing the incoming
    /// outer C array.
    fn emit_octo_list_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::List(inner) = ty else {
            unreachable!("C ABI list conversion requires a list type");
        };
        let inner_ty = inner.as_ref();
        let list_ll = llvm_ty(ty);
        let cbase = self.new_temp();
        self.ins(Instruction::extract_value(
            cbase.clone(),
            Type::named("%T.CList"),
            Value::from(value),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.CList"),
            Value::from(value),
            1,
        ));
        if matches!(inner_ty, Ty::Int | Ty::Bool) {
            let v0 = self.new_temp();
            self.ins(Instruction::insert_value(
                v0.clone(),
                Type::from(list_ll.clone()),
                Value::from("undef"),
                Type::Ptr,
                Value::from(cbase.clone()),
                0,
            ));
            let v1 = self.new_temp();
            self.ins(Instruction::insert_value(
                v1.clone(),
                Type::from(list_ll.clone()),
                Value::from(v0.clone()),
                Type::I64,
                Value::from(len.clone()),
                1,
            ));
            return v1;
        }
        let is_str = matches!(inner_ty, Ty::Str);
        let is_option = is_c_abi_option_type(inner_ty);
        let is_result = is_c_abi_result_type(inner_ty);
        let is_scalar_user_enum = is_c_abi_scalar_user_enum_type(inner_ty, self.defs);
        let is_affine_user_enum = is_c_abi_affine_user_enum_type(inner_ty, self.defs);
        let is_scalar_tuple = is_c_abi_scalar_tuple_type_with_defs(inner_ty, self.defs);
        let is_affine_tuple = is_c_abi_affine_tuple_type(inner_ty, self.defs);
        let is_scalar_struct = is_c_abi_scalar_struct_type(inner_ty, self.defs);
        let is_affine_struct = is_c_abi_affine_struct_type(inner_ty, self.defs);
        let is_scalar_vector = is_c_abi_scalar_vector_type(inner_ty);
        let scalar_struct_ll = if is_scalar_struct {
            Some(cabi_scalar_struct_llvm(inner_ty))
        } else {
            None
        };
        let affine_struct_ll = if is_affine_struct {
            Some(cabi_affine_struct_llvm(inner_ty))
        } else {
            None
        };
        let c_elem_ll: String = if is_str {
            "%T.CStr".to_string()
        } else if is_c_abi_nested_str_option_type(inner_ty) {
            c_abi_nested_str_option_llvm_name(
                c_abi_nested_str_option_depth(inner_ty).expect("nested str option depth"),
            )
        } else if is_c_abi_str_option_type(inner_ty) {
            "%T.COptionStr".to_string()
        } else if is_c_abi_nested_scalar_option_type(inner_ty) {
            cabi_nested_scalar_option_llvm(inner_ty)
        } else if is_c_abi_scalar_option_type(inner_ty) {
            "%T.COption".to_string()
        } else if is_c_abi_list_option_type(inner_ty) {
            "%T.COptionList".to_string()
        } else if is_c_abi_tuple_option_type(inner_ty) {
            cabi_tuple_option_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_struct_option_type(inner_ty) {
            cabi_struct_option_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_vector_option_type(inner_ty) {
            cabi_vector_option_llvm_name(inner_ty)
        } else if is_c_abi_mixed_result_option_type(inner_ty) {
            "%T.COptionMixedResult".to_string()
        } else if is_c_abi_str_result_option_type(inner_ty) {
            "%T.COptionStrResult".to_string()
        } else if is_c_abi_option_str_result_option_type(inner_ty) {
            "%T.COptionOptionStrResult".to_string()
        } else if is_c_abi_enum_option_type(inner_ty) {
            cabi_enum_option_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_str_result_type(inner_ty) {
            "%T.CResultStr".to_string()
        } else if is_c_abi_mixed_str_result_type(inner_ty) {
            "%T.CResultMixed".to_string()
        } else if is_c_abi_scalar_result_type(inner_ty) {
            "%T.CResult".to_string()
        } else if is_c_abi_tuple_result_type(inner_ty) {
            cabi_tuple_result_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_struct_result_type(inner_ty) {
            cabi_struct_result_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_vector_result_type(inner_ty) {
            cabi_vector_result_llvm_name(inner_ty)
        } else if is_c_abi_enum_result_type(inner_ty) {
            cabi_enum_result_llvm_name(inner_ty, self.defs)
        } else if is_c_abi_option_str_result_type(inner_ty) {
            "%T.CResultOptionStr".to_string()
        } else if is_scalar_user_enum {
            cabi_scalar_user_enum_llvm(inner_ty, self.defs)
        } else if is_affine_user_enum {
            cabi_affine_user_enum_llvm(inner_ty, self.defs)
        } else if is_scalar_tuple {
            cabi_scalar_tuple_llvm(inner_ty, self.defs)
        } else if is_affine_tuple {
            cabi_affine_tuple_llvm(inner_ty, self.defs)
        } else if is_scalar_struct {
            scalar_struct_ll
                .as_deref()
                .unwrap_or("%T.CList")
                .to_string()
        } else if is_affine_struct {
            affine_struct_ll
                .as_deref()
                .unwrap_or("%T.CList")
                .to_string()
        } else if is_scalar_vector {
            cabi_scalar_vector_llvm(inner_ty)
        } else {
            "%T.CList".to_string()
        };
        let internal_elem_ll = llvm_ty(inner_ty);
        let sz_ptr = self.new_temp();
        self.ins(Instruction::gep(
            sz_ptr.clone(),
            Type::from(internal_elem_ll.clone()),
            Value::from("null"),
            vec![(Type::I64, Value::from(len.clone()))],
        ));
        let sz = self.new_temp();
        self.ins(Instruction::ptrtoint(
            sz.clone(),
            Value::from(sz_ptr.clone()),
            Type::I64,
        ));
        let base = self.new_temp();
        self.ins(Instruction::call(
            Some(base.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_alloc"),
            vec![ir::CallArg::new(Type::I64, Value::from(sz.clone()))],
        ));
        let pre_label = self.new_label("octo_list_pre");
        let loop_label = self.new_label("octo_list_loop");
        let body = self.new_label("octo_list_body");
        let done = self.new_label("octo_list_done");
        let merge_label = self.new_label("octo_list_merge");
        let i = self.new_temp();
        let next = self.new_temp();
        self.ins(Instruction::br(pre_label.clone()));
        self.begin_block(&pre_label);
        self.ins(Instruction::br(loop_label.clone()));
        self.begin_block(&loop_label);
        self.ins(Instruction::phi(
            i.clone(),
            Type::I64,
            vec![
                (Value::from("0"), (pre_label.clone())),
                (Value::from(next.clone()), (merge_label.clone())),
            ],
        ));
        let cond = self.new_temp();
        self.ins(Instruction::icmp(
            cond.clone(),
            CmpPred::Slt,
            Type::I64,
            Value::from(i.clone()),
            Value::from(len.clone()),
        ));
        self.ins(Instruction::cond_br(
            Value::from(cond.clone()),
            body.clone(),
            done.clone(),
        ));
        self.begin_block(&body);
        let src = self.new_temp();
        self.ins(Instruction::gep(
            src.clone(),
            Type::from(c_elem_ll.clone()),
            Value::from(cbase.clone()),
            vec![(Type::I64, Value::from(i.clone()))],
        ));
        let elem = self.new_temp();
        self.ins(Instruction::load(
            elem.clone(),
            Type::from(c_elem_ll.clone()),
            Value::from(src.clone()),
        ));
        let internal_value = if is_str {
            let eptr = self.new_temp();
            self.ins(Instruction::extract_value(
                eptr.clone(),
                Type::named("%T.CStr"),
                Value::from(elem.clone()),
                0,
            ));
            let elen = self.new_temp();
            self.ins(Instruction::extract_value(
                elen.clone(),
                Type::named("%T.CStr"),
                Value::from(elem.clone()),
                1,
            ));
            let s0 = self.new_temp();
            self.ins(Instruction::insert_value(
                s0.clone(),
                Type::named("%T.Str"),
                Value::from("undef"),
                Type::Ptr,
                Value::from(eptr.clone()),
                0,
            ));
            let s1 = self.new_temp();
            self.ins(Instruction::insert_value(
                s1.clone(),
                Type::named("%T.Str"),
                Value::from(s0.clone()),
                Type::I64,
                Value::from(elen.clone()),
                1,
            ));
            let s2 = self.new_temp();
            self.ins(Instruction::insert_value(
                s2.clone(),
                Type::named("%T.Str"),
                Value::from(s1.clone()),
                Type::I1,
                Value::from("true"),
                2,
            ));
            s2
        } else if is_option {
            self.emit_octo_option_from_cabi(inner_ty, &elem)
        } else if is_result {
            self.emit_octo_result_from_cabi(inner_ty, &elem)
        } else if is_scalar_user_enum {
            self.emit_octo_scalar_user_enum_from_cabi(inner_ty, &elem)
        } else if is_affine_user_enum {
            self.emit_octo_affine_user_enum_from_cabi(inner_ty, &elem)
        } else if is_scalar_tuple {
            self.emit_octo_scalar_tuple_from_cabi(inner_ty, &elem)
        } else if is_affine_tuple {
            self.emit_octo_affine_tuple_from_cabi(inner_ty, &elem)
        } else if is_scalar_struct {
            self.emit_octo_scalar_struct_from_cabi(inner_ty, &elem)
        } else if is_affine_struct {
            self.emit_octo_affine_struct_from_cabi(inner_ty, &elem)
        } else if is_scalar_vector {
            self.emit_octo_scalar_vector_from_cabi(inner_ty, &elem)
        } else {
            self.emit_octo_list_from_cabi(inner_ty, &elem)
        };
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let dst = self.new_temp();
        self.ins(Instruction::gep(
            dst.clone(),
            Type::from(internal_elem_ll.clone()),
            Value::from(base.clone()),
            vec![(Type::I64, Value::from(i.clone()))],
        ));
        self.ins(Instruction::store(
            Type::from(internal_elem_ll.clone()),
            Value::from(internal_value.clone()),
            Value::from(dst.clone()),
        ));
        self.ins(Instruction::binary(
            next.clone(),
            BinaryOp::Add,
            Type::I64,
            Value::from(i.clone()),
            Value::from("1"),
        ));
        self.ins(Instruction::br(loop_label.clone()));
        self.begin_block(&done);
        self.ins(Instruction::call(
            None,
            RetType::plain(Type::Void),
            Value::global("@octo_free"),
            vec![ir::CallArg::new(Type::Ptr, Value::from(cbase.clone()))],
        ));
        let v0 = self.new_temp();
        self.ins(Instruction::insert_value(
            v0.clone(),
            Type::from(list_ll.clone()),
            Value::from("undef"),
            Type::Ptr,
            Value::from(base.clone()),
            0,
        ));
        let v1 = self.new_temp();
        self.ins(Instruction::insert_value(
            v1.clone(),
            Type::from(list_ll.clone()),
            Value::from(v0.clone()),
            Type::I64,
            Value::from(len.clone()),
            1,
        ));
        v1
    }

    /// Convert an internal affine `Option[List[...]]` to the C-ABI
    /// `%T.COptionList { i64, %T.CList }` value (D102). Tag 0 is `Some` and
    /// tag 1 is `None`; `Some` converts the inner list (transferring ownership
    /// recursively) and `None` normalizes the payload to `{null, 0}`.
    fn emit_cabi_list_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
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
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let list_value = self.new_temp();
        self.ins(Instruction::extract_value(
            list_value.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload.clone()),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag.clone()),
            Value::from("0"),
        ));
        let some_label = self.new_label("cabi_optlist_some");
        let none_label = self.new_label("cabi_optlist_none");
        let merge_label = self.new_label("cabi_optlist_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some.clone()),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let converted = self.emit_cabi_list_from_octo(inner_ty, &list_value);
        let some_pred = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let none0 = self.new_temp();
        self.ins(Instruction::insert_value(
            none0.clone(),
            Type::named("%T.CList"),
            Value::from("undef"),
            Type::Ptr,
            Value::from("null"),
            0,
        ));
        let none1 = self.new_temp();
        self.ins(Instruction::insert_value(
            none1.clone(),
            Type::named("%T.CList"),
            Value::from(none0.clone()),
            Type::I64,
            Value::from("0"),
            1,
        ));
        let none_pred = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_c = self.new_temp();
        self.ins(Instruction::phi(
            payload_c.clone(),
            Type::named("%T.CList"),
            vec![
                (Value::from(converted.clone()), (some_pred.clone())),
                (Value::from(none1.clone()), (none_pred.clone())),
            ],
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionList"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionList"),
            Value::from(c0.clone()),
            Type::named("%T.CList"),
            Value::from(payload_c.clone()),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionList { i64, %T.CList }` value to an internal
    /// affine octo `Option[List[...]]` (D102). Tag 0 is `Some` with the list
    /// converted recursively; any other tag becomes `None` with an empty
    /// zero-initialized payload.
    fn emit_octo_list_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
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
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.COptionList"),
            Value::from(value),
            0,
        ));
        let raw_list = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_list.clone(),
            Type::named("%T.COptionList"),
            Value::from(value),
            1,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag.clone()),
            Value::from("0"),
        ));
        let some_label = self.new_label("octo_optlist_some");
        let none_label = self.new_label("octo_optlist_none");
        let merge_label = self.new_label("octo_optlist_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some.clone()),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let converted = self.emit_octo_list_from_cabi(inner_ty, &raw_list);
        let some_pred = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let none_pred = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let list_value = self.new_temp();
        self.ins(Instruction::phi(
            list_value.clone(),
            Type::from(list_ll.clone()),
            vec![
                (Value::from(converted.clone()), (some_pred.clone())),
                (Value::from("zeroinitializer"), (none_pred.clone())),
            ],
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(list_ll.clone()),
            Value::from(list_value.clone()),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0.clone()),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0.clone()),
            1,
        ));
        r1
    }

    /// Convert an internal affine `Option[Str]` to the C-ABI
    /// `%T.COptionStr { i64, %T.CStr }` value (D101). Tag 0 is `Some` and tag 1
    /// is `None`; `Some` transfers an owned string buffer or clones a
    /// non-owned one, while `None` normalizes the payload to a null/zero view.
    fn emit_cabi_str_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let str_value = self.new_temp();
        self.ins(Instruction::extract_value(
            str_value.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload.clone()),
            0,
        ));
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.Str"),
            Value::from(str_value.clone()),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.Str"),
            Value::from(str_value.clone()),
            1,
        ));
        let owned = self.new_temp();
        self.ins(Instruction::extract_value(
            owned.clone(),
            Type::named("%T.Str"),
            Value::from(str_value.clone()),
            2,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag.clone()),
            Value::from("0"),
        ));
        let some_label = self.new_label("cabi_optstr_some");
        let none_label = self.new_label("cabi_optstr_none");
        let owned_label = self.new_label("cabi_optstr_owned");
        let clone_label = self.new_label("cabi_optstr_clone");
        let merge_label = self.new_label("cabi_optstr_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some.clone()),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        self.ins(Instruction::cond_br(
            Value::from(owned.clone()),
            owned_label.clone(),
            clone_label.clone(),
        ));
        self.begin_block(&owned_label);
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&clone_label);
        let cloned = self.new_temp();
        self.ins(Instruction::call(
            Some(cloned.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_str_clone"),
            vec![
                ir::CallArg::new(Type::Ptr, Value::from(ptr.clone())),
                ir::CallArg::new(Type::I64, Value::from(len.clone())),
            ],
        ));
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let out_ptr = self.new_temp();
        self.ins(Instruction::phi(
            out_ptr.clone(),
            Type::Ptr,
            vec![
                (Value::from(ptr.clone()), (owned_label.clone())),
                (Value::from(cloned.clone()), (clone_label.clone())),
                (Value::from("null"), (none_label.clone())),
            ],
        ));
        let out_len = self.new_temp();
        self.ins(Instruction::select(
            out_len.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from(len.clone()),
            Value::from("0"),
        ));
        let cstr0 = self.new_temp();
        self.ins(Instruction::insert_value(
            cstr0.clone(),
            Type::named("%T.CStr"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(out_ptr.clone()),
            0,
        ));
        let cstr1 = self.new_temp();
        self.ins(Instruction::insert_value(
            cstr1.clone(),
            Type::named("%T.CStr"),
            Value::from(cstr0.clone()),
            Type::I64,
            Value::from(out_len.clone()),
            1,
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionStr"),
            Value::from(c0.clone()),
            Type::named("%T.CStr"),
            Value::from(cstr1.clone()),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionStr { i64, %T.CStr }` value to an internal
    /// affine octo `Option[Str]` (D101). Tag 0 is `Some` with the string
    /// buffer transferred into an owning `%T.Str`; any other tag becomes
    /// `None` with an empty non-owned payload.
    fn emit_octo_str_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.COptionStr"),
            Value::from(value),
            0,
        ));
        let raw_cstr = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_cstr.clone(),
            Type::named("%T.COptionStr"),
            Value::from(value),
            1,
        ));
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.CStr"),
            Value::from(raw_cstr.clone()),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.CStr"),
            Value::from(raw_cstr.clone()),
            1,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag.clone()),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let sel_ptr = self.new_temp();
        self.ins(Instruction::select(
            sel_ptr.clone(),
            Value::from(is_some.clone()),
            Type::Ptr,
            Value::from(ptr.clone()),
            Value::from("null"),
        ));
        let sel_len = self.new_temp();
        self.ins(Instruction::select(
            sel_len.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from(len.clone()),
            Value::from("0"),
        ));
        let s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            s0.clone(),
            Type::named("%T.Str"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(sel_ptr.clone()),
            0,
        ));
        let s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            s1.clone(),
            Type::named("%T.Str"),
            Value::from(s0.clone()),
            Type::I64,
            Value::from(sel_len.clone()),
            1,
        ));
        let s2 = self.new_temp();
        self.ins(Instruction::insert_value(
            s2.clone(),
            Type::named("%T.Str"),
            Value::from(s1.clone()),
            Type::I1,
            Value::from(is_some.clone()),
            2,
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::named("%T.Str"),
            Value::from(s2.clone()),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0.clone()),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0.clone()),
            1,
        ));
        r1
    }

    /// Extract the flat qword/tag sequence `[tag0, ..., tag_{d-1}, payload]`
    /// from a C-ABI nested scalar option aggregate (D327, D363).
    fn emit_cabi_nested_scalar_option_fields(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI nested option conversion requires an option type");
        };
        let ll = cabi_option_llvm(ty, self.defs);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        if matches!(inner.as_ref(), Ty::Int | Ty::Bool) {
            let payload = self.new_temp();
            self.ins(Instruction::extract_value(
                payload.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                1,
            ));
            vec![tag, payload]
        } else {
            let inner_value = self.new_temp();
            self.ins(Instruction::extract_value(
                inner_value.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                1,
            ));
            let mut fields = vec![tag];
            fields.extend(self.emit_cabi_nested_scalar_option_fields(inner, &inner_value));
            fields
        }
    }

    /// Build a C-ABI nested scalar option aggregate from flat fields
    /// `[tag0, ..., tag_{d-1}, payload]` (D327, D363).
    fn emit_build_cabi_nested_scalar_option(&mut self, ty: &Ty, fields: &[String]) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI nested option conversion requires an option type");
        };
        let ll = cabi_option_llvm(ty, self.defs);
        if matches!(inner.as_ref(), Ty::Int | Ty::Bool) {
            let s0 = self.new_temp();
            self.ins(Instruction::insert_value(
                s0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from(fields[0].clone()),
                0,
            ));
            let s1 = self.new_temp();
            self.ins(Instruction::insert_value(
                s1.clone(),
                Type::from(ll.clone()),
                Value::from(s0),
                Type::I64,
                Value::from(fields[1].clone()),
                1,
            ));
            s1
        } else {
            let inner_value = self.emit_build_cabi_nested_scalar_option(inner, &fields[1..]);
            let inner_ll = cabi_option_llvm(inner, self.defs);
            let s0 = self.new_temp();
            self.ins(Instruction::insert_value(
                s0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from(fields[0].clone()),
                0,
            ));
            let s1 = self.new_temp();
            self.ins(Instruction::insert_value(
                s1.clone(),
                Type::from(ll.clone()),
                Value::from(s0),
                Type::from(inner_ll.clone()),
                Value::from(inner_value),
                1,
            ));
            s1
        }
    }

    /// Extract the flat [tag0, ..., tag_{d-1}, payload] sequence from an
    /// internal nested scalar option value (D327, D363).
    fn emit_internal_nested_scalar_option_fields(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        let Ty::Option(inner) = ty else {
            unreachable!("nested scalar option conversion requires an option type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let payload_ty = format!("%T.P_{}_0", key);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload_struct = self.new_temp();
        self.ins(Instruction::extract_value(
            payload_struct.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let inner_value = self.new_temp();
        self.ins(Instruction::extract_value(
            inner_value.clone(),
            Type::from(payload_ty),
            Value::from(payload_struct),
            0,
        ));
        if matches!(inner.as_ref(), Ty::Int | Ty::Bool) {
            vec![tag, inner_value]
        } else {
            let mut fields = vec![tag];
            fields.extend(self.emit_internal_nested_scalar_option_fields(inner, &inner_value));
            fields
        }
    }

    /// Build an internal nested scalar option value from flat fields
    /// [tag0, ..., tag_{d-1}, payload] (D327, D363).
    fn emit_build_internal_nested_scalar_option(&mut self, ty: &Ty, fields: &[String]) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("nested scalar option conversion requires an option type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let payload_ty = format!("%T.P_{}_0", key);
        let inner_ll = llvm_ty(inner);
        let inner_value = if matches!(inner.as_ref(), Ty::Int | Ty::Bool) {
            fields[1].clone()
        } else {
            self.emit_build_internal_nested_scalar_option(inner, &fields[1..])
        };
        let p0 = self.new_temp();
        self.ins(Instruction::insert_value(
            p0.clone(),
            Type::from(payload_ty.clone()),
            Value::from("undef"),
            Type::from(inner_ll.clone()),
            Value::from(inner_value),
            0,
        ));
        let s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            s0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(fields[0].clone()),
            0,
        ));
        let s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            s1.clone(),
            Type::from(ll.clone()),
            Value::from(s0),
            Type::from(payload_ty),
            Value::from(p0),
            1,
        ));
        s1
    }

    /// Convert an internal nested scalar option `Option^d(T)` (`d >= 2`,
    /// `T` `Int`/`Bool`) to the C-ABI aggregate (D327, D363–D365). Tags
    /// normalize to `0` Some/`1` None; once a level is `None`, deeper tags
    /// and the payload zero out, and `Bool` payloads are zero-extended.
    fn emit_cabi_nested_scalar_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let depth = c_abi_nested_scalar_option_depth(ty)
            .expect("C ABI nested scalar option conversion requires depth at least 2");
        let internal_fields = self.emit_internal_nested_scalar_option_fields(ty, value);
        let bool_leaf = is_c_abi_scalar_option_bool_leaf(ty);
        let mut c_fields = Vec::with_capacity(depth + 1);
        let mut active: Option<String> = None;
        for raw_tag in internal_fields.iter().take(depth) {
            let level_some = self.new_temp();
            self.ins(Instruction::icmp(
                level_some.clone(),
                CmpPred::Eq,
                Type::I64,
                Value::from(raw_tag.clone()),
                Value::from("0"),
            ));
            let c_tag_base = self.new_temp();
            self.ins(Instruction::select(
                c_tag_base.clone(),
                Value::from(level_some.clone()),
                Type::I64,
                Value::from("0"),
                Value::from("1"),
            ));
            let (c_tag, new_active) = match &active {
                None => (c_tag_base, level_some),
                Some(prev) => {
                    let selected_tag = self.new_temp();
                    self.ins(Instruction::select(
                        selected_tag.clone(),
                        Value::from(prev.clone()),
                        Type::I64,
                        Value::from(c_tag_base),
                        Value::from("0"),
                    ));
                    let selected_active = self.new_temp();
                    self.ins(Instruction::select(
                        selected_active.clone(),
                        Value::from(prev.clone()),
                        Type::I1,
                        Value::from(level_some),
                        Value::from("false"),
                    ));
                    (selected_tag, selected_active)
                }
            };
            c_fields.push(c_tag);
            active = Some(new_active);
        }
        let active = active.expect("nested scalar option depth >= 2");
        let mut payload = internal_fields[depth].clone();
        if bool_leaf {
            let extended = self.new_temp();
            self.ins(Instruction::zext(
                extended.clone(),
                Type::I1,
                Value::from(payload),
                Type::I64,
            ));
            payload = extended;
        }
        let selected_payload = self.new_temp();
        self.ins(Instruction::select(
            selected_payload.clone(),
            Value::from(active),
            Type::I64,
            Value::from(payload),
            Value::from("0"),
        ));
        c_fields.push(selected_payload);
        self.emit_build_cabi_nested_scalar_option(ty, &c_fields)
    }

    /// Convert a C-ABI nested scalar option aggregate to its internal
    /// `Option^d(T)` value (D327, D363–D365). Non-zero tags become `None`; once a
    /// level is `None`, deeper internal tags become `None` and the payload
    /// zeroes, and `Bool` payloads normalize through `icmp ne 0`.
    fn emit_octo_nested_scalar_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let depth = c_abi_nested_scalar_option_depth(ty)
            .expect("C ABI nested scalar option conversion requires depth at least 2");
        let c_fields = self.emit_cabi_nested_scalar_option_fields(ty, value);
        let bool_leaf = is_c_abi_scalar_option_bool_leaf(ty);
        let mut internal_fields = Vec::with_capacity(depth + 1);
        let mut active: Option<String> = None;
        for raw_tag in c_fields.iter().take(depth) {
            let level_some = self.new_temp();
            self.ins(Instruction::icmp(
                level_some.clone(),
                CmpPred::Eq,
                Type::I64,
                Value::from(raw_tag.clone()),
                Value::from("0"),
            ));
            let new_active = match &active {
                None => level_some,
                Some(prev) => {
                    let selected_active = self.new_temp();
                    self.ins(Instruction::select(
                        selected_active.clone(),
                        Value::from(prev.clone()),
                        Type::I1,
                        Value::from(level_some),
                        Value::from("false"),
                    ));
                    selected_active
                }
            };
            let norm_tag = self.new_temp();
            self.ins(Instruction::select(
                norm_tag.clone(),
                Value::from(new_active.clone()),
                Type::I64,
                Value::from("0"),
                Value::from("1"),
            ));
            internal_fields.push(norm_tag);
            active = Some(new_active);
        }
        let active = active.expect("nested scalar option depth >= 2");
        let selected = self.new_temp();
        self.ins(Instruction::select(
            selected.clone(),
            Value::from(active),
            Type::I64,
            Value::from(c_fields[depth].clone()),
            Value::from("0"),
        ));
        let payload = if bool_leaf {
            let flag = self.new_temp();
            self.ins(Instruction::icmp(
                flag.clone(),
                CmpPred::Ne,
                Type::I64,
                Value::from(selected),
                Value::from("0"),
            ));
            flag
        } else {
            selected
        };
        internal_fields.push(payload);
        self.emit_build_internal_nested_scalar_option(ty, &internal_fields)
    }

    /// Extract the normalized flattened `i64` fields of an internal scalar
    /// structural tuple (D351, D420, D423, D445): `Int` leaves pass through,
    /// `Bool` leaves are zero-extended from `i1`, nested tuples recurse in
    /// flattening order, and fixed-width scalar vector elements flatten lane
    /// by lane through the scalar vector row conversion.
    fn emit_cabi_scalar_tuple_fields(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        let Ty::Tuple(elems) = ty else {
            unreachable!("C ABI scalar tuple conversion requires a tuple type");
        };
        let ll = llvm_ty(ty);
        let mut fields = Vec::with_capacity(crate::abi::c_abi_scalar_tuple_arity(ty, self.defs));
        for (index, elem) in elems.iter().enumerate() {
            let raw = self.new_temp();
            self.ins(Instruction::extract_value(
                raw.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                index as u32,
            ));
            match elem {
                Ty::Bool => {
                    let extended = self.new_temp();
                    self.ins(Instruction::zext(
                        extended.clone(),
                        Type::I1,
                        Value::from(raw),
                        Type::I64,
                    ));
                    fields.push(extended);
                }
                Ty::Int => fields.push(raw),
                Ty::Enum(_) => {
                    let converted = self.emit_cabi_scalar_user_enum_from_octo(elem, &raw);
                    let cabi = cabi_scalar_user_enum_llvm(elem, self.defs);
                    let leaves = c_abi_scalar_user_enum_leaf_words(elem, self.defs)
                        .expect("validated scalar enum tuple element");
                    for leaf in 0..leaves {
                        fields.push(self.emit_extract_cabi_flat_word(&cabi, &converted, leaf));
                    }
                }
                Ty::Tuple(_) => fields.extend(self.emit_cabi_scalar_tuple_fields(elem, &raw)),
                Ty::Struct(_) => {
                    let converted = self.emit_cabi_scalar_struct_from_octo(elem, &raw);
                    let cabi = cabi_scalar_struct_llvm(elem);
                    let leaves = c_abi_scalar_struct_leaf_count(elem, self.defs)
                        .expect("validated scalar struct tuple element");
                    for leaf in 0..leaves {
                        fields.push(self.emit_extract_cabi_flat_word(&cabi, &converted, leaf));
                    }
                }
                Ty::Vector(..) => {
                    let converted = self.emit_cabi_scalar_vector_from_octo(elem, &raw);
                    let cabi = cabi_scalar_vector_llvm(elem);
                    let lanes = crate::abi::c_abi_scalar_vector_lanes(elem);
                    for lane in 0..lanes {
                        fields.push(self.emit_extract_cabi_flat_word(&cabi, &converted, lane));
                    }
                }
                _ => unreachable!("validated scalar tuple element"),
            }
        }
        fields
    }

    /// Build a flat `i64`-word C-ABI row from normalized words (D420).
    fn emit_build_cabi_flat_row(&mut self, row_ll: &str, words: &[String]) -> String {
        let mut current = "undef".to_string();
        for (index, word) in words.iter().enumerate() {
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(row_ll.to_string()),
                Value::from(current),
                Type::I64,
                Value::from(word.clone()),
                index as u32,
            ));
            current = next;
        }
        current
    }

    /// Build a struct-payload `Result` C-ABI row from one active side's
    /// words (D420, D427): word 0 is the normalized tag and the active words
    /// are zero-padded to `max_words`.
    fn emit_build_cabi_struct_result_row(
        &mut self,
        row_ll: &str,
        tag: &str,
        fields: &[String],
        max_words: usize,
    ) -> String {
        let mut words = Vec::with_capacity(max_words + 1);
        words.push(tag.to_string());
        for index in 0..max_words {
            words.push(
                fields
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| "0".to_string()),
            );
        }
        self.emit_build_cabi_flat_row(row_ll, &words)
    }

    /// Extract one word from a flat `i64`-word C-ABI row (D420).
    fn emit_extract_cabi_flat_word(&mut self, row_ll: &str, value: &str, index: usize) -> String {
        let word = self.new_temp();
        self.ins(Instruction::extract_value(
            word.clone(),
            Type::named(row_ll.to_string()),
            Value::from(value),
            index as u32,
        ));
        word
    }

    /// Build a `%T.CTuple<N>` aggregate from normalized C-ABI words (D420).
    fn emit_build_cabi_tuple_row(&mut self, arity: usize, words: &[String]) -> String {
        let row_ll = format!("%T.CTuple{arity}");
        let mut current = "undef".to_string();
        for (index, word) in words.iter().enumerate() {
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(row_ll.clone()),
                Value::from(current),
                Type::I64,
                Value::from(word.clone()),
                index as u32,
            ));
            current = next;
        }
        current
    }

    /// Build a `%T.CStruct_<Name>` aggregate from C-ABI words.
    fn emit_build_cabi_struct_row(&mut self, ty: &Ty, words: &[String]) -> String {
        let row_ll = cabi_scalar_struct_llvm(ty);
        let mut current = "undef".to_string();
        for (index, word) in words.iter().enumerate() {
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(row_ll.clone()),
                Value::from(current),
                Type::I64,
                Value::from(word.clone()),
                index as u32,
            ));
            current = next;
        }
        current
    }

    /// Extract the normalized `i64` lanes of an internal fixed-width scalar
    /// vector (D421): `Int` lanes pass through and `Bool` lanes are
    /// zero-extended from `i1`.
    fn emit_cabi_scalar_vector_words(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        let Ty::Vector(elem, lanes) = ty else {
            unreachable!("C ABI scalar vector conversion requires a vector type");
        };
        let ll = llvm_ty(ty);
        let mut words = Vec::with_capacity(*lanes as usize);
        for lane in 0..*lanes {
            let raw = self.new_temp();
            self.ins(Instruction::extract_element(
                raw.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                lane,
            ));
            if **elem == Ty::Bool {
                let extended = self.new_temp();
                self.ins(Instruction::zext(
                    extended.clone(),
                    Type::I1,
                    Value::from(raw),
                    Type::I64,
                ));
                words.push(extended);
            } else {
                words.push(raw);
            }
        }
        words
    }

    /// Rebuild an internal fixed-width scalar vector from C-ABI `i64` lane
    /// words (D421), normalizing non-zero `Bool` lanes to `true`.
    fn emit_octo_scalar_vector_from_words(&mut self, ty: &Ty, words: &[String]) -> String {
        let Ty::Vector(elem, lanes) = ty else {
            unreachable!("C ABI scalar vector conversion requires a vector type");
        };
        let ll = llvm_ty(ty);
        let mut current = "undef".to_string();
        for lane in 0..*lanes {
            let raw = words[lane as usize].clone();
            let (elem_ty, elem_value) = if **elem == Ty::Bool {
                let flag = self.new_temp();
                self.ins(Instruction::icmp(
                    flag.clone(),
                    CmpPred::Ne,
                    Type::I64,
                    Value::from(raw),
                    Value::from("0"),
                ));
                (Type::I1, flag)
            } else {
                (Type::I64, raw)
            };
            let next = self.new_temp();
            self.ins(Instruction::insert_element(
                next.clone(),
                Type::from(ll.clone()),
                Value::from(current),
                elem_ty,
                Value::from(elem_value),
                lane,
            ));
            current = next;
        }
        current
    }

    /// Convert an internal scalar-vector-payload `Option[Vector[Int|Bool, N]]`
    /// to its flat C-ABI row (D421), `%T.COptionVector_<N> { i64, ... }` with
    /// `1 + max(2, N)` words. Tag 0 is `Some` and tag 1 is `None`; an inactive
    /// `None` payload and any one-lane padding word are zeroed.
    fn emit_cabi_vector_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI vector option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let row_ll = cabi_vector_option_llvm_name(ty);
        let payload_words = c_abi_vector_payload_c_words(inner_ty).expect("vector payload");
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let vector = self.new_temp();
        self.ins(Instruction::extract_value(
            vector.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let mut fields = self.emit_cabi_scalar_vector_words(inner_ty, &vector);
        while fields.len() < payload_words {
            fields.push("0".to_string());
        }
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut words = Vec::with_capacity(payload_words + 1);
        words.push(norm_tag);
        for field in &fields {
            let word = self.new_temp();
            self.ins(Instruction::select(
                word.clone(),
                Value::from(is_some.clone()),
                Type::I64,
                Value::from(field.clone()),
                Value::from("0"),
            ));
            words.push(word);
        }
        self.emit_build_cabi_flat_row(&row_ll, &words)
    }

    /// Convert a C-ABI vector-payload `Option[Vector[Int|Bool, N]]` row to
    /// an internal `Option[Vector[...]]` (D421). Non-zero tags become `None`;
    /// any one-lane padding word is ignored.
    fn emit_octo_vector_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI vector option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let Ty::Vector(_, lanes) = inner_ty else {
            unreachable!("vector payload expected");
        };
        let row_ll = cabi_vector_option_llvm_name(ty);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(row_ll.clone()),
            Value::from(value),
            0,
        ));
        let mut words = Vec::with_capacity(*lanes as usize);
        for lane in 0..*lanes {
            words.push(self.emit_extract_cabi_flat_word(&row_ll, value, 1 + lane as usize));
        }
        let inner_vector = self.emit_octo_scalar_vector_from_words(inner_ty, &words);
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(inner_vector),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Convert an internal scalar-vector-payload
    /// `Result[Vector[..], Vector[..]]` to its flat C-ABI row (D421),
    /// `%T.CResultVector_<Ok>_<Err> { i64, ... }` with
    /// `1 + max(max(2, Ok lanes), max(2, Err lanes))` words. Tag 0 is `Ok`
    /// and tag 1 is `Err`; inactive and short-side words are zeroed.
    fn emit_cabi_vector_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI vector result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let ok_words = c_abi_vector_payload_c_words(ok_ty).expect("vector payload");
        let err_words = c_abi_vector_payload_c_words(err_ty).expect("vector payload");
        let max_words = ok_words.max(err_words);
        let row_ll = cabi_vector_result_llvm_name(ty);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let ok_vector = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_vector.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload),
            0,
        ));
        let err_vector = self.new_temp();
        self.ins(Instruction::extract_value(
            err_vector.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload),
            0,
        ));
        let ok_fields = self.emit_cabi_scalar_vector_words(ok_ty, &ok_vector);
        let err_fields = self.emit_cabi_scalar_vector_words(err_ty, &err_vector);
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut words = Vec::with_capacity(max_words + 1);
        words.push(norm_tag);
        for index in 0..max_words {
            let ok_word = ok_fields
                .get(index)
                .cloned()
                .unwrap_or_else(|| "0".to_string());
            let err_word = err_fields
                .get(index)
                .cloned()
                .unwrap_or_else(|| "0".to_string());
            let word = self.new_temp();
            self.ins(Instruction::select(
                word.clone(),
                Value::from(is_ok.clone()),
                Type::I64,
                Value::from(ok_word),
                Value::from(err_word),
            ));
            words.push(word);
        }
        self.emit_build_cabi_flat_row(&row_ll, &words)
    }

    /// Convert a C-ABI vector-payload `Result[Vector[..], Vector[..]]` row
    /// to an internal `Result[...]` (D421). Tag 0 is `Ok` and any non-zero
    /// tag is `Err`; each side reads its own leading lane words.
    fn emit_octo_vector_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI vector result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let Ty::Vector(_, ok_lanes) = ok_ty else {
            unreachable!("vector payload expected");
        };
        let Ty::Vector(_, err_lanes) = err_ty else {
            unreachable!("vector payload expected");
        };
        let ok_words = c_abi_vector_payload_c_words(ok_ty).expect("vector payload");
        let err_words = c_abi_vector_payload_c_words(err_ty).expect("vector payload");
        let max_words = ok_words.max(err_words);
        let row_ll = cabi_vector_result_llvm_name(ty);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(row_ll.clone()),
            Value::from(value),
            0,
        ));
        let mut ok_fields = Vec::with_capacity(*ok_lanes as usize);
        let mut err_fields = Vec::with_capacity(*err_lanes as usize);
        for index in 0..max_words {
            let word = self.emit_extract_cabi_flat_word(&row_ll, value, 1 + index);
            if index < *ok_lanes as usize {
                ok_fields.push(word.clone());
            }
            if index < *err_lanes as usize {
                err_fields.push(word);
            }
        }
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_vector = self.emit_octo_scalar_vector_from_words(ok_ty, &ok_fields);
        let err_vector = self.emit_octo_scalar_vector_from_words(err_ty, &err_fields);
        let ok_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(ok_ty)),
            Value::from(ok_vector),
            0,
        ));
        let err_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_payload0.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::from(llvm_ty(err_ty)),
            Value::from(err_vector),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload0),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll.clone()),
            Value::from(r1),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload0),
            2,
        ));
        r2
    }

    /// Extract the C-ABI `i64` words of a scalar or affine structural tuple
    /// (D428): scalar tuples use their flattened scalar leaves; affine tuples
    /// expand `Str` leaves into `(ptr, len)` pairs with borrow cloning.
    fn emit_cabi_tuple_fields(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        if is_c_abi_affine_tuple_type(ty, self.defs) {
            self.emit_cabi_affine_tuple_fields(ty, value)
        } else {
            self.emit_cabi_scalar_tuple_fields(ty, value)
        }
    }

    /// Rebuild an internal scalar or affine structural tuple from flattened
    /// C-ABI words (D428).
    fn emit_octo_tuple_from_words(
        &mut self,
        ty: &Ty,
        words: &[String],
        offset: &mut usize,
    ) -> String {
        if is_c_abi_affine_tuple_type(ty, self.defs) {
            self.emit_octo_affine_tuple_from_words(ty, words, offset)
        } else {
            self.emit_octo_scalar_tuple_from_words(ty, words, offset)
        }
    }

    /// Convert an internal `Option[T]` for a scalar or affine structural
    /// tuple (D351, D420, D428) to its C-ABI row. Legacy scalar two-element
    /// payloads keep `%T.COptionTuple { i64, %T.CTuple2 }`, while wider
    /// payloads use the flattened `%T.COptionTuple_<Tag> { i64, ... }` row of
    /// `1 + N` words. Tag 0 is `Some` and tag 1 is `None`; an inactive `None`
    /// payload is zeroed. Affine tuple payloads branch on activity so an
    /// inactive payload never clones or transfers a `Str` buffer.
    fn emit_cabi_tuple_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI tuple option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let row_ll = cabi_tuple_option_llvm_name(ty, self.defs);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let tuple = self.new_temp();
        self.ins(Instruction::extract_value(
            tuple.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        if is_c_abi_affine_tuple_type(inner_ty, self.defs) {
            let payload_words =
                crate::abi::c_abi_tuple_c_words(inner_ty, self.defs).expect("affine tuple words");
            let some_label = self.new_label("cabi_opttuple_affine_some");
            let none_label = self.new_label("cabi_opttuple_affine_none");
            let merge_label = self.new_label("cabi_opttuple_affine_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_some),
                some_label.clone(),
                none_label.clone(),
            ));
            self.begin_block(&some_label);
            let fields = self.emit_cabi_affine_tuple_fields(inner_ty, &tuple);
            let mut some_words = Vec::with_capacity(payload_words + 1);
            some_words.push(String::from("0"));
            some_words.extend(fields);
            while some_words.len() < payload_words + 1 {
                some_words.push(String::from("0"));
            }
            let some_row = self.emit_build_cabi_flat_row(&row_ll, &some_words);
            let some_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&none_label);
            let mut none_words = Vec::with_capacity(payload_words + 1);
            none_words.push(String::from("1"));
            for _ in 0..payload_words {
                none_words.push(String::from("0"));
            }
            let none_row = self.emit_build_cabi_flat_row(&row_ll, &none_words);
            let none_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let row = self.new_temp();
            self.ins(Instruction::phi(
                row.clone(),
                Type::named(row_ll.clone()),
                vec![
                    (Value::from(some_row), some_exit),
                    (Value::from(none_row), none_exit),
                ],
            ));
            return row;
        }
        let arity = crate::abi::c_abi_scalar_tuple_arity(inner_ty, self.defs);
        let flat =
            crate::abi::c_abi_tuple_option_c_words(ty, self.defs).expect("tuple option") != 3;
        let fields = self.emit_cabi_scalar_tuple_fields(inner_ty, &tuple);
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut selected = Vec::with_capacity(fields.len());
        for field in &fields {
            let word = self.new_temp();
            self.ins(Instruction::select(
                word.clone(),
                Value::from(is_some.clone()),
                Type::I64,
                Value::from(field.clone()),
                Value::from("0"),
            ));
            selected.push(word);
        }
        if flat {
            let mut words = Vec::with_capacity(selected.len() + 1);
            words.push(norm_tag);
            words.extend(selected);
            return self.emit_build_cabi_flat_row(&row_ll, &words);
        }
        let tuple_row = self.emit_build_cabi_tuple_row(arity, &selected);
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named(row_ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named(row_ll),
            Value::from(c0),
            Type::named(format!("%T.CTuple{arity}")),
            Value::from(tuple_row),
            1,
        ));
        c1
    }

    /// Convert a C-ABI tuple-payload `Option[T]` value to an internal
    /// `Option[T]` (D351, D420, D428). Legacy two-element scalar rows read
    /// `%T.CTuple2`; wider flattened rows read the stored words. Non-zero
    /// tags become `None`; an inactive affine payload is zeroed by the ABI so
    /// its rebuilt `Str` leaves hold a null pointer and zero length.
    fn emit_octo_tuple_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI tuple option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let row_ll = cabi_tuple_option_llvm_name(ty, self.defs);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(row_ll.clone()),
            Value::from(value),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let inner_tuple = if is_c_abi_affine_tuple_type(inner_ty, self.defs) {
            let payload_words =
                crate::abi::c_abi_tuple_c_words(inner_ty, self.defs).expect("affine tuple words");
            let mut fields = Vec::with_capacity(payload_words);
            for index in 0..payload_words {
                fields.push(self.emit_extract_cabi_flat_word(&row_ll, value, 1 + index));
            }
            let mut offset = 0usize;
            self.emit_octo_affine_tuple_from_words(inner_ty, &fields, &mut offset)
        } else {
            let arity = crate::abi::c_abi_scalar_tuple_arity(inner_ty, self.defs);
            let flat =
                crate::abi::c_abi_tuple_option_c_words(ty, self.defs).expect("tuple option") != 3;
            let raw_tuple = if flat {
                let mut words = Vec::with_capacity(arity);
                for index in 0..arity {
                    words.push(self.emit_extract_cabi_flat_word(&row_ll, value, 1 + index));
                }
                self.emit_build_cabi_tuple_row(arity, &words)
            } else {
                let raw = self.new_temp();
                self.ins(Instruction::extract_value(
                    raw.clone(),
                    Type::named(row_ll.clone()),
                    Value::from(value),
                    1,
                ));
                raw
            };
            self.emit_octo_scalar_tuple_from_cabi(inner_ty, &raw_tuple)
        };
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(inner_tuple),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Convert an internal `Result[T1, T2]` for scalar or affine structural
    /// tuples (D351, D420, D428) to its C-ABI row. Legacy scalar two-element
    /// payloads keep `%T.CResultTuple { i64, %T.CTuple2 }`, while wider
    /// payloads use the flattened `%T.CResultTuple_<Ok>_<Err> { i64, ... }`
    /// row of `1 + max(ok words, err words)` words, zeroing short-side and
    /// inactive words. Tag 0 is `Ok` and tag 1 is `Err`. When either side is
    /// an affine tuple the conversion branches on the active side so an
    /// inactive payload never clones or transfers a `Str` buffer.
    fn emit_cabi_tuple_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI tuple result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let row_ll = cabi_tuple_result_llvm_name(ty, self.defs);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let ok_tuple = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_tuple.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload),
            0,
        ));
        let err_tuple = self.new_temp();
        self.ins(Instruction::extract_value(
            err_tuple.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload),
            0,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let ok_words =
            crate::abi::c_abi_tuple_payload_c_words(ok_ty, self.defs).expect("tuple payload");
        let err_words =
            crate::abi::c_abi_tuple_payload_c_words(err_ty, self.defs).expect("tuple payload");
        let max_words = ok_words.max(err_words);
        if is_c_abi_affine_tuple_type(ok_ty, self.defs)
            || is_c_abi_affine_tuple_type(err_ty, self.defs)
        {
            let ok_label = self.new_label("cabi_restuple_affine_ok");
            let err_label = self.new_label("cabi_restuple_affine_err");
            let merge_label = self.new_label("cabi_restuple_affine_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_ok),
                ok_label.clone(),
                err_label.clone(),
            ));
            self.begin_block(&ok_label);
            let ok_fields = self.emit_cabi_tuple_fields(ok_ty, &ok_tuple);
            let ok_row =
                self.emit_build_cabi_struct_result_row(&row_ll, "0", &ok_fields, max_words);
            let ok_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&err_label);
            let err_fields = self.emit_cabi_tuple_fields(err_ty, &err_tuple);
            let err_row =
                self.emit_build_cabi_struct_result_row(&row_ll, "1", &err_fields, max_words);
            let err_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let row = self.new_temp();
            self.ins(Instruction::phi(
                row.clone(),
                Type::named(row_ll.clone()),
                vec![
                    (Value::from(ok_row), ok_exit),
                    (Value::from(err_row), err_exit),
                ],
            ));
            return row;
        }
        let ok_arity = crate::abi::c_abi_scalar_tuple_arity(ok_ty, self.defs);
        let flat =
            crate::abi::c_abi_tuple_result_c_words(ty, self.defs).expect("tuple result") != 3;
        let ok_fields = self.emit_cabi_scalar_tuple_fields(ok_ty, &ok_tuple);
        let err_fields = self.emit_cabi_scalar_tuple_fields(err_ty, &err_tuple);
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut selected = Vec::with_capacity(max_words);
        for index in 0..max_words {
            let ok_word = ok_fields
                .get(index)
                .cloned()
                .unwrap_or_else(|| "0".to_string());
            let err_word = err_fields
                .get(index)
                .cloned()
                .unwrap_or_else(|| "0".to_string());
            let word = self.new_temp();
            self.ins(Instruction::select(
                word.clone(),
                Value::from(is_ok.clone()),
                Type::I64,
                Value::from(ok_word),
                Value::from(err_word),
            ));
            selected.push(word);
        }
        if flat {
            let mut words = Vec::with_capacity(selected.len() + 1);
            words.push(norm_tag);
            words.extend(selected);
            return self.emit_build_cabi_flat_row(&row_ll, &words);
        }
        let tuple_row = self.emit_build_cabi_tuple_row(ok_arity, &selected);
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named(row_ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named(row_ll),
            Value::from(c0),
            Type::named(format!("%T.CTuple{ok_arity}")),
            Value::from(tuple_row),
            1,
        ));
        c1
    }

    /// Convert a C-ABI tuple-payload `Result[T1, T2]` value to an internal
    /// `Result[T1, T2]` (D351, D420, D428). Legacy scalar rows read
    /// `%T.CTuple2`; wider flattened rows read the shared words. Tag 0 is
    /// `Ok` and any non-zero tag is `Err`.
    fn emit_octo_tuple_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI tuple result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let row_ll = cabi_tuple_result_llvm_name(ty, self.defs);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(row_ll.clone()),
            Value::from(value),
            0,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_words =
            crate::abi::c_abi_tuple_payload_c_words(ok_ty, self.defs).expect("tuple payload");
        let err_words =
            crate::abi::c_abi_tuple_payload_c_words(err_ty, self.defs).expect("tuple payload");
        let max_words = ok_words.max(err_words);
        let (ok_tuple, err_tuple) = if is_c_abi_affine_tuple_type(ok_ty, self.defs)
            || is_c_abi_affine_tuple_type(err_ty, self.defs)
        {
            let mut ok_fields = Vec::with_capacity(ok_words);
            let mut err_fields = Vec::with_capacity(err_words);
            for index in 0..max_words {
                let word = self.emit_extract_cabi_flat_word(&row_ll, value, 1 + index);
                if index < ok_words {
                    ok_fields.push(word.clone());
                }
                if index < err_words {
                    err_fields.push(word);
                }
            }
            let mut ok_offset = 0usize;
            let ok_tuple = self.emit_octo_tuple_from_words(ok_ty, &ok_fields, &mut ok_offset);
            let mut err_offset = 0usize;
            let err_tuple = self.emit_octo_tuple_from_words(err_ty, &err_fields, &mut err_offset);
            (ok_tuple, err_tuple)
        } else {
            let ok_arity = crate::abi::c_abi_scalar_tuple_arity(ok_ty, self.defs);
            let err_arity = crate::abi::c_abi_scalar_tuple_arity(err_ty, self.defs);
            let flat =
                crate::abi::c_abi_tuple_result_c_words(ty, self.defs).expect("tuple result") != 3;
            let (ok_row, err_row) = if flat {
                let mut ok_fields = Vec::with_capacity(ok_words);
                let mut err_fields = Vec::with_capacity(err_words);
                for index in 0..max_words {
                    let word = self.emit_extract_cabi_flat_word(&row_ll, value, 1 + index);
                    if index < ok_words {
                        ok_fields.push(word.clone());
                    }
                    if index < err_words {
                        err_fields.push(word);
                    }
                }
                (
                    self.emit_build_cabi_tuple_row(ok_arity, &ok_fields),
                    self.emit_build_cabi_tuple_row(err_arity, &err_fields),
                )
            } else {
                let raw = self.new_temp();
                self.ins(Instruction::extract_value(
                    raw.clone(),
                    Type::named(row_ll.clone()),
                    Value::from(value),
                    1,
                ));
                (raw.clone(), raw)
            };
            let ok_tuple = self.emit_octo_scalar_tuple_from_cabi(ok_ty, &ok_row);
            let err_tuple = self.emit_octo_scalar_tuple_from_cabi(err_ty, &err_row);
            (ok_tuple, err_tuple)
        };
        let ok_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(ok_ty)),
            Value::from(ok_tuple),
            0,
        ));
        let err_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_payload0.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::from(llvm_ty(err_ty)),
            Value::from(err_tuple),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload0),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll.clone()),
            Value::from(r1),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload0),
            2,
        ));
        r2
    }

    /// Extract the C-ABI `i64` words of a scalar or affine user struct value
    /// or a plain `Int`/`Bool` `Result` side (D355, D420, D427, D430):
    /// converts the internal struct to its `%T.CStruct_<Name>` or
    /// `%T.CStructAffine_<Name>` row and reads every word in declaration
    /// order, while plain `Int`/`Bool` sides occupy the two-word
    /// `{value, 0}` row with `Bool` zero-extended from `i1`.
    fn emit_struct_c_words(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        match ty {
            Ty::Int => return vec![value.to_string(), String::from("0")],
            Ty::Bool => {
                let extended = self.new_temp();
                self.ins(Instruction::zext(
                    extended.clone(),
                    Type::I1,
                    Value::from(value),
                    Type::I64,
                ));
                return vec![extended, String::from("0")];
            }
            _ => {}
        }
        if is_c_abi_affine_struct_type(ty, self.defs) {
            let cstruct = self.emit_cabi_affine_struct_from_octo(ty, value);
            let cabi = cabi_affine_struct_llvm(ty);
            let c_words =
                c_abi_affine_struct_c_words(ty, self.defs).expect("validated affine struct");
            let mut words = Vec::with_capacity(c_words);
            for index in 0..c_words {
                let word = self.new_temp();
                self.ins(Instruction::extract_value(
                    word.clone(),
                    Type::named(cabi.clone()),
                    Value::from(cstruct.clone()),
                    index as u32,
                ));
                words.push(word);
            }
            return words;
        }
        let cstruct = self.emit_cabi_scalar_struct_from_octo(ty, value);
        let cabi = cabi_scalar_struct_llvm(ty);
        let c_words = cabi_scalar_struct_row_words(ty, self.defs).expect("scalar struct");
        let mut words = Vec::with_capacity(c_words);
        for index in 0..c_words {
            let word = self.new_temp();
            self.ins(Instruction::extract_value(
                word.clone(),
                Type::named(cabi.clone()),
                Value::from(cstruct.clone()),
                index as u32,
            ));
            words.push(word);
        }
        words
    }

    /// Convert C-ABI `i64` words to an internal scalar or affine user struct
    /// value or a plain `Int`/`Bool` `Result` side (D355, D420, D427, D430):
    /// plain sides copy word 0 or normalize non-zero `Bool` word 0 to `i1`;
    /// struct sides build the matching `%T.CStruct_<Name>` or
    /// `%T.CStructAffine_<Name>` row and delegate to the struct conversion.
    fn emit_struct_from_c_words(&mut self, ty: &Ty, words: &[String]) -> String {
        match ty {
            Ty::Int => return words[0].clone(),
            Ty::Bool => {
                let normalized = self.new_temp();
                self.ins(Instruction::icmp(
                    normalized.clone(),
                    CmpPred::Ne,
                    Type::I64,
                    Value::from(words[0].clone()),
                    Value::from("0"),
                ));
                return normalized;
            }
            _ => {}
        }
        if is_c_abi_affine_struct_type(ty, self.defs) {
            let cabi = cabi_affine_struct_llvm(ty);
            let c_words =
                c_abi_affine_struct_c_words(ty, self.defs).expect("validated affine struct");
            let mut row = String::from("undef");
            for index in 0..c_words {
                let word = words.get(index).cloned().unwrap_or_else(|| "0".to_string());
                let next = self.new_temp();
                self.ins(Instruction::insert_value(
                    next.clone(),
                    Type::named(cabi.clone()),
                    Value::from(row),
                    Type::I64,
                    Value::from(word),
                    index as u32,
                ));
                row = next;
            }
            return self.emit_octo_affine_struct_from_cabi(ty, &row);
        }
        let cabi = self.emit_build_cabi_struct_row(ty, words);
        self.emit_octo_scalar_struct_from_cabi(ty, &cabi)
    }

    /// Convert an internal `Option[S]` for a one-/two-field scalar user
    /// struct to the 24-byte C-ABI `%T.COptionStruct { i64, i64, i64 }` value
    /// (D355). Tag 0 is `Some` and tag 1 is `None`; an inactive `None`
    /// payload is zeroed in both words.
    /// Convert an internal `Option[S]` for a scalar user struct to its C-ABI
    /// row (D355, D420). One-/two-field payloads keep the legacy
    /// `%T.COptionStruct { i64, i64, i64 }` row; wider structs use
    /// `%T.COptionStruct_<Name> { i64, ... }` with `1 + struct C words`
    /// words. Tag 0 is `Some` and tag 1 is `None`; inactive `None` payloads
    /// are zeroed.
    fn emit_cabi_struct_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI struct option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let row_ll = cabi_struct_option_llvm_name(ty, self.defs);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let inner_struct = self.new_temp();
        self.ins(Instruction::extract_value(
            inner_struct.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        if is_c_abi_affine_struct_type(inner_ty, self.defs) {
            let c_words =
                c_abi_affine_struct_c_words(inner_ty, self.defs).expect("validated affine struct");
            let some_label = self.new_label("cabi_optstruct_affine_some");
            let none_label = self.new_label("cabi_optstruct_affine_none");
            let merge_label = self.new_label("cabi_optstruct_affine_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_some),
                some_label.clone(),
                none_label.clone(),
            ));
            self.begin_block(&some_label);
            let fields = self.emit_struct_c_words(inner_ty, &inner_struct);
            let mut some_words = Vec::with_capacity(c_words + 1);
            some_words.push(String::from("0"));
            some_words.extend(fields);
            while some_words.len() < c_words + 1 {
                some_words.push(String::from("0"));
            }
            let some_row = self.emit_build_cabi_flat_row(&row_ll, &some_words);
            let some_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&none_label);
            let mut none_words = Vec::with_capacity(c_words + 1);
            none_words.push(String::from("1"));
            for _ in 0..c_words {
                none_words.push(String::from("0"));
            }
            let none_row = self.emit_build_cabi_flat_row(&row_ll, &none_words);
            let none_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let row = self.new_temp();
            self.ins(Instruction::phi(
                row.clone(),
                Type::named(row_ll.clone()),
                vec![
                    (Value::from(some_row), some_exit),
                    (Value::from(none_row), none_exit),
                ],
            ));
            return row;
        }
        let fields = self.emit_struct_c_words(inner_ty, &inner_struct);
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut words = Vec::with_capacity(fields.len() + 1);
        words.push(norm_tag);
        for field in &fields {
            let word = self.new_temp();
            self.ins(Instruction::select(
                word.clone(),
                Value::from(is_some.clone()),
                Type::I64,
                Value::from(field.clone()),
                Value::from("0"),
            ));
            words.push(word);
        }
        self.emit_build_cabi_flat_row(&row_ll, &words)
    }

    /// Convert a C-ABI `%T.COptionStruct` value to an internal `Option[S]`
    /// (D355). Non-zero tags become `None`; the active struct words normalize
    /// `Bool` fields and ignore an absent second word.
    /// Convert a C-ABI struct-payload `Option[S]` value to an internal
    /// `Option[S]` (D355, D420). Non-zero tags become `None`; the active
    /// struct words normalize `Bool` fields and ignore absent pad words.
    fn emit_octo_struct_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI struct option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let row_ll = cabi_struct_option_llvm_name(ty, self.defs);
        let c_words = crate::abi::c_abi_struct_payload_c_words(inner_ty, self.defs)
            .expect("validated scalar struct payload");
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(row_ll.clone()),
            Value::from(value),
            0,
        ));
        let mut words = Vec::with_capacity(c_words);
        for index in 0..c_words {
            words.push(self.emit_extract_cabi_flat_word(&row_ll, value, 1 + index));
        }
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let inner_struct = self.emit_struct_from_c_words(inner_ty, &words);
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(inner_struct),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Convert an internal scalar enum-shaped payload (D361, D425) to its
    /// named C-ABI aggregate: user enum `%T.CEnum`, scalar `Option`/`Result`,
    /// nested scalar option chain, or nested enum-shaped `Option`/`Result`
    /// composition.
    fn emit_cabi_enum_shape_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        match ty {
            Ty::Str => self.emit_cabi_cstr_from_octo(value),
            Ty::List(_) => self.emit_cabi_list_from_octo(ty, value),
            Ty::Option(_) if is_c_abi_list_option_type(ty) => {
                self.emit_cabi_list_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_str_option_type(ty) => {
                self.emit_cabi_str_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_nested_str_option_type(ty) => {
                self.emit_cabi_nested_str_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_mixed_result_option_type(ty) => {
                self.emit_cabi_mixed_result_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_str_result_option_type(ty) => {
                self.emit_cabi_str_result_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_option_str_result_option_type(ty) => {
                self.emit_cabi_option_str_result_option_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_str_result_type(ty) => {
                self.emit_cabi_str_result_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_mixed_str_result_type(ty) => {
                self.emit_cabi_mixed_str_result_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_option_str_result_type(ty) => {
                self.emit_cabi_option_str_result_from_octo(ty, value)
            }
            Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => {
                self.emit_cabi_scalar_vector_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_vector_option_type(ty) => {
                self.emit_cabi_vector_option_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_vector_result_type(ty) => {
                self.emit_cabi_vector_result_from_octo(ty, value)
            }
            Ty::Enum(_) if is_c_abi_affine_user_enum_type(ty, self.defs) => {
                self.emit_cabi_affine_user_enum_from_octo(ty, value)
            }
            Ty::Enum(_) => self.emit_cabi_scalar_user_enum_from_octo(ty, value),
            Ty::Struct(_) if is_c_abi_affine_struct_type(ty, self.defs) => {
                self.emit_cabi_affine_struct_from_octo(ty, value)
            }
            Ty::Struct(_) => self.emit_cabi_scalar_struct_from_octo(ty, value),
            Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, self.defs) => {
                self.emit_cabi_affine_tuple_from_octo(ty, value)
            }
            Ty::Tuple(_) => self.emit_cabi_scalar_tuple_from_octo(ty, value),
            Ty::Option(_) if is_c_abi_scalar_option_type(ty) => {
                self.emit_cabi_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_nested_scalar_option_type(ty) => {
                self.emit_cabi_nested_scalar_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_struct_option_type(ty) => {
                self.emit_cabi_struct_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_tuple_option_type(ty) => {
                self.emit_cabi_tuple_option_from_octo(ty, value)
            }
            Ty::Option(_) if is_c_abi_enum_option_type(ty) => {
                self.emit_cabi_enum_option_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_scalar_result_type(ty) => {
                self.emit_cabi_result_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_struct_result_type(ty) => {
                self.emit_cabi_struct_result_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_tuple_result_type(ty) => {
                self.emit_cabi_tuple_result_from_octo(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_enum_result_type(ty) => {
                self.emit_cabi_enum_result_from_octo(ty, value)
            }
            _ => unreachable!("C ABI enum-shaped payload conversion"),
        }
    }

    /// Convert one scalar enum-shaped payload side to its C-row words
    /// (D424): enum/Option/Result sides produce their named C-row words,
    /// while plain `Int` and `Bool` sides occupy the conceptual two-word
    /// side row `{value, 0}` (with `Bool` zero-extended from `i1`).
    fn emit_cabi_enum_side_words_from_octo(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        match ty {
            Ty::Int => vec![value.to_string(), String::from("0")],
            Ty::Bool => {
                let extended = self.new_temp();
                self.ins(Instruction::zext(
                    extended.clone(),
                    Type::I1,
                    Value::from(value),
                    Type::I64,
                ));
                vec![extended, String::from("0")]
            }
            Ty::Str => {
                let cstr = self.emit_cabi_cstr_from_octo(value);
                self.emit_cabi_cstr_words(&cstr)
            }
            Ty::List(_) => {
                let converted = self.emit_cabi_list_from_octo(ty, value);
                self.emit_cabi_clist_words(&converted)
            }
            Ty::Option(_) if is_c_abi_list_option_type(ty) => {
                let converted = self.emit_cabi_list_option_from_octo(ty, value);
                self.emit_cabi_coption_list_words(&converted)
            }
            Ty::Option(_) if is_c_abi_str_option_type(ty) => {
                let converted = self.emit_cabi_str_option_from_octo(ty, value);
                self.emit_cabi_coption_str_words(&converted)
            }
            Ty::Option(_) if is_c_abi_nested_str_option_type(ty) => {
                let converted = self.emit_cabi_nested_str_option_from_octo(ty, value);
                self.emit_cabi_nested_str_option_words(ty, &converted)
            }
            Ty::Option(_) if is_c_abi_mixed_result_option_type(ty) => {
                let converted = self.emit_cabi_mixed_result_option_from_octo(ty, value);
                self.emit_cabi_option_mixed_result_words(&converted)
            }
            Ty::Option(_) if is_c_abi_str_result_option_type(ty) => {
                let converted = self.emit_cabi_str_result_option_from_octo(ty, value);
                self.emit_cabi_option_str_result_words(&converted)
            }
            Ty::Option(_) if is_c_abi_option_str_result_option_type(ty) => {
                let converted = self.emit_cabi_option_str_result_option_from_octo(ty, value);
                self.emit_cabi_option_option_str_result_words(&converted)
            }
            Ty::Result(_, _) if is_c_abi_str_result_type(ty) => {
                let converted = self.emit_cabi_str_result_from_octo(ty, value);
                self.emit_cabi_result_str_words(&converted)
            }
            Ty::Result(_, _) if is_c_abi_option_str_result_type(ty) => {
                let converted = self.emit_cabi_option_str_result_from_octo(ty, value);
                self.emit_cabi_result_option_str_words(&converted)
            }
            Ty::Option(_) if is_c_abi_nested_scalar_option_type(ty) => {
                let converted = self.emit_cabi_enum_shape_from_octo(ty, value);
                self.emit_cabi_nested_scalar_option_fields(ty, &converted)
            }
            Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => {
                let mut words = self.emit_cabi_scalar_vector_words(ty, value);
                let count = c_abi_enum_payload_c_words(ty, self.defs)
                    .expect("validated enum-shaped payload");
                while words.len() < count {
                    words.push(String::from("0"));
                }
                words
            }
            Ty::Enum(_) | Ty::Struct(_) | Ty::Tuple(_) | Ty::Option(_) | Ty::Result(_, _) => {
                let converted = self.emit_cabi_enum_shape_from_octo(ty, value);
                let c_ll = cabi_enum_payload_llvm(ty, self.defs);
                let words = c_abi_enum_payload_c_words(ty, self.defs)
                    .expect("validated enum-shaped payload");
                (0..words)
                    .map(|word_index| {
                        let word = self.new_temp();
                        self.ins(Instruction::extract_value(
                            word.clone(),
                            Type::named(c_ll.clone()),
                            Value::from(converted.clone()),
                            word_index as u32,
                        ));
                        word
                    })
                    .collect()
            }
            _ => unreachable!("C ABI enum-shaped payload words require a scalar payload"),
        }
    }

    /// Rebuild one scalar enum-shaped payload side from its C-row words
    /// (D424): plain `Int` copies word 0 and `Bool` normalizes non-zero word
    /// 0 to `i1`; enum/Option/Result sides rebuild their named C row and use
    /// the existing reverse conversion.
    fn emit_octo_enum_side_from_words(&mut self, ty: &Ty, words: &[String]) -> String {
        match ty {
            Ty::Int => words[0].clone(),
            Ty::Bool => {
                let normalized = self.new_temp();
                self.ins(Instruction::icmp(
                    normalized.clone(),
                    CmpPred::Ne,
                    Type::I64,
                    Value::from(words[0].clone()),
                    Value::from("0"),
                ));
                normalized
            }
            Ty::Str => {
                let ptr = self.new_temp();
                self.ins(Instruction::inttoptr(
                    ptr.clone(),
                    Value::from(words[0].clone()),
                    Type::Ptr,
                ));
                let s0 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s0.clone(),
                    Type::named("%T.Str"),
                    Value::from("undef"),
                    Type::Ptr,
                    Value::from(ptr),
                    0,
                ));
                let s1 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s1.clone(),
                    Type::named("%T.Str"),
                    Value::from(s0),
                    Type::I64,
                    Value::from(words[1].clone()),
                    1,
                ));
                let s2 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s2.clone(),
                    Type::named("%T.Str"),
                    Value::from(s1),
                    Type::I1,
                    Value::from("true"),
                    2,
                ));
                s2
            }
            Ty::List(_) => self.emit_octo_list_from_enum_words(ty, words),
            Ty::Option(_) if is_c_abi_list_option_type(ty) => {
                self.emit_octo_list_option_from_enum_words(ty, words)
            }
            Ty::Option(_) if is_c_abi_str_option_type(ty) => {
                let built = self.emit_coption_str_from_words(words);
                self.emit_octo_str_option_from_cabi(ty, &built)
            }
            Ty::Option(_) if is_c_abi_nested_str_option_type(ty) => {
                let built = self.emit_build_cabi_nested_str_option(ty, words);
                self.emit_octo_nested_str_option_from_cabi(ty, &built)
            }
            Ty::Option(_) if is_c_abi_mixed_result_option_type(ty) => {
                let built = self.emit_option_mixed_result_from_words(words);
                self.emit_octo_mixed_result_option_from_cabi(ty, &built)
            }
            Ty::Option(_) if is_c_abi_str_result_option_type(ty) => {
                let built = self.emit_option_str_result_from_words(words);
                self.emit_octo_str_result_option_from_cabi(ty, &built)
            }
            Ty::Option(_) if is_c_abi_option_str_result_option_type(ty) => {
                let built = self.emit_option_option_str_result_from_words(words);
                self.emit_octo_option_str_result_option_from_cabi(ty, &built)
            }
            Ty::Result(_, _) if is_c_abi_str_result_type(ty) => {
                let built = self.emit_result_str_from_words(words);
                self.emit_octo_str_result_from_cabi(ty, &built)
            }
            Ty::Result(_, _) if is_c_abi_option_str_result_type(ty) => {
                let built = self.emit_result_option_str_from_words(words);
                self.emit_octo_option_str_result_from_cabi(ty, &built)
            }
            Ty::Option(_) if is_c_abi_nested_scalar_option_type(ty) => {
                let built = self.emit_build_cabi_nested_scalar_option(ty, words);
                self.emit_octo_enum_shape_from_cabi(ty, &built)
            }
            Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => {
                let lanes = crate::abi::c_abi_scalar_vector_lanes(ty);
                self.emit_octo_scalar_vector_from_words(ty, &words[..lanes])
            }
            Ty::Enum(_) | Ty::Struct(_) | Ty::Tuple(_) | Ty::Option(_) | Ty::Result(_, _) => {
                let c_ll = cabi_enum_payload_llvm(ty, self.defs);
                let count = c_abi_enum_payload_c_words(ty, self.defs)
                    .expect("validated enum-shaped payload");
                let mut row = String::from("undef");
                for word_index in 0..count {
                    let next = self.new_temp();
                    self.ins(Instruction::insert_value(
                        next.clone(),
                        Type::named(c_ll.clone()),
                        Value::from(row),
                        Type::I64,
                        Value::from(words[word_index].clone()),
                        word_index as u32,
                    ));
                    row = next;
                }
                self.emit_octo_enum_shape_from_cabi(ty, &row)
            }
            _ => unreachable!("C ABI enum-shaped payload words require a scalar payload"),
        }
    }

    /// Convert a C-ABI enum-shaped aggregate back to its internal value
    /// (D361, D425): `%T.CEnum` user enum, scalar `Option`/`Result`, nested
    /// scalar option chain, or nested enum-shaped `Option`/`Result`.
    fn emit_octo_enum_shape_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        match ty {
            Ty::Str => {
                let ptr = self.new_temp();
                self.ins(Instruction::extract_value(
                    ptr.clone(),
                    Type::named("%T.CStr"),
                    Value::from(value),
                    0,
                ));
                let len = self.new_temp();
                self.ins(Instruction::extract_value(
                    len.clone(),
                    Type::named("%T.CStr"),
                    Value::from(value),
                    1,
                ));
                let s0 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s0.clone(),
                    Type::named("%T.Str"),
                    Value::from("undef"),
                    Type::Ptr,
                    Value::from(ptr),
                    0,
                ));
                let s1 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s1.clone(),
                    Type::named("%T.Str"),
                    Value::from(s0),
                    Type::I64,
                    Value::from(len),
                    1,
                ));
                let s2 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s2.clone(),
                    Type::named("%T.Str"),
                    Value::from(s1),
                    Type::I1,
                    Value::from("true"),
                    2,
                ));
                s2
            }
            Ty::List(_) => self.emit_octo_list_from_cabi(ty, value),
            Ty::Option(_) if is_c_abi_list_option_type(ty) => {
                self.emit_octo_list_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_str_option_type(ty) => {
                self.emit_octo_str_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_nested_str_option_type(ty) => {
                self.emit_octo_nested_str_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_mixed_result_option_type(ty) => {
                self.emit_octo_mixed_result_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_str_result_option_type(ty) => {
                self.emit_octo_str_result_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_option_str_result_option_type(ty) => {
                self.emit_octo_option_str_result_option_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_str_result_type(ty) => {
                self.emit_octo_str_result_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_mixed_str_result_type(ty) => {
                self.emit_octo_mixed_str_result_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_option_str_result_type(ty) => {
                self.emit_octo_option_str_result_from_cabi(ty, value)
            }
            Ty::Vector(..) if is_c_abi_scalar_vector_type(ty) => {
                self.emit_octo_scalar_vector_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_vector_option_type(ty) => {
                self.emit_octo_vector_option_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_vector_result_type(ty) => {
                self.emit_octo_vector_result_from_cabi(ty, value)
            }
            Ty::Enum(_) if is_c_abi_affine_user_enum_type(ty, self.defs) => {
                self.emit_octo_affine_user_enum_from_cabi(ty, value)
            }
            Ty::Enum(_) => self.emit_octo_scalar_user_enum_from_cabi(ty, value),
            Ty::Struct(_) if is_c_abi_affine_struct_type(ty, self.defs) => {
                self.emit_octo_affine_struct_from_cabi(ty, value)
            }
            Ty::Struct(_) => self.emit_octo_scalar_struct_from_cabi(ty, value),
            Ty::Tuple(_) if is_c_abi_affine_tuple_type(ty, self.defs) => {
                self.emit_octo_affine_tuple_from_cabi(ty, value)
            }
            Ty::Tuple(_) => self.emit_octo_scalar_tuple_from_cabi(ty, value),
            Ty::Option(_) if is_c_abi_scalar_option_type(ty) => {
                self.emit_octo_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_nested_scalar_option_type(ty) => {
                self.emit_octo_nested_scalar_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_struct_option_type(ty) => {
                self.emit_octo_struct_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_tuple_option_type(ty) => {
                self.emit_octo_tuple_option_from_cabi(ty, value)
            }
            Ty::Option(_) if is_c_abi_enum_option_type(ty) => {
                self.emit_octo_enum_option_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_scalar_result_type(ty) => {
                self.emit_octo_result_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_struct_result_type(ty) => {
                self.emit_octo_struct_result_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_tuple_result_type(ty) => {
                self.emit_octo_tuple_result_from_cabi(ty, value)
            }
            Ty::Result(_, _) if is_c_abi_enum_result_type(ty) => {
                self.emit_octo_enum_result_from_cabi(ty, value)
            }
            _ => unreachable!("C ABI enum-shaped payload conversion"),
        }
    }

    /// Convert an internal `Option[E]` for a scalar enum-shaped payload
    /// (D357 user enum; D361 built-in scalar `Option`/`Result`; D419 any-width
    /// scalar user enum) to the C-ABI `%T.COptionEnum` or widened
    /// `%T.COptionEnum_<Name>` row: word 0 is the normalized outer tag (`0`
    /// Some, `1` None), followed by the inner payload's C row words
    /// (`{inner tag, fields...}`), zeroed for an inactive `None`.
    fn emit_cabi_enum_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI enum option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let outer_ll = cabi_enum_option_llvm_name(ty, self.defs);
        let inner_words =
            c_abi_enum_payload_c_words(inner_ty, self.defs).expect("validated enum-shaped payload");
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let inner_enum = self.new_temp();
        self.ins(Instruction::extract_value(
            inner_enum.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        if enum_payload_side_contains_affine(inner_ty, self.defs) {
            let some_label = self.new_label("cabi_optenum_affine_some");
            let none_label = self.new_label("cabi_optenum_affine_none");
            let merge_label = self.new_label("cabi_optenum_affine_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_some),
                some_label.clone(),
                none_label.clone(),
            ));
            self.begin_block(&some_label);
            let words = self.emit_cabi_enum_side_words_from_octo(inner_ty, &inner_enum);
            let mut some_words = Vec::with_capacity(inner_words + 1);
            some_words.push(String::from("0"));
            some_words.extend(words);
            while some_words.len() < inner_words + 1 {
                some_words.push(String::from("0"));
            }
            let some_row = self.emit_build_cabi_flat_row(&outer_ll, &some_words);
            let some_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&none_label);
            let mut none_words = Vec::with_capacity(inner_words + 1);
            none_words.push(String::from("1"));
            for _ in 0..inner_words {
                none_words.push(String::from("0"));
            }
            let none_row = self.emit_build_cabi_flat_row(&outer_ll, &none_words);
            let none_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let row = self.new_temp();
            self.ins(Instruction::phi(
                row.clone(),
                Type::named(outer_ll.clone()),
                vec![
                    (Value::from(some_row), some_exit),
                    (Value::from(none_row), none_exit),
                ],
            ));
            return row;
        }
        let inner_side_words = self.emit_cabi_enum_side_words_from_octo(inner_ty, &inner_enum);
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut current = self.new_temp();
        self.ins(Instruction::insert_value(
            current.clone(),
            Type::named(outer_ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        for word_index in 0..inner_words {
            let word = inner_side_words[word_index].clone();
            let selected = self.new_temp();
            self.ins(Instruction::select(
                selected.clone(),
                Value::from(is_some.clone()),
                Type::I64,
                Value::from(word),
                Value::from("0"),
            ));
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(outer_ll.clone()),
                Value::from(current),
                Type::I64,
                Value::from(selected),
                (1 + word_index) as u32,
            ));
            current = next;
        }
        current
    }

    /// Convert a C-ABI `%T.COptionEnum` or widened
    /// `%T.COptionEnum_<Name>` value to an internal `Option[E]` (D357, D419).
    /// Non-zero outer tags become `None`; the active inner enum normalizes its
    /// tag and `Bool` fields.
    fn emit_octo_enum_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI enum option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let outer_ll = cabi_enum_option_llvm_name(ty, self.defs);
        let inner_words =
            c_abi_enum_payload_c_words(inner_ty, self.defs).expect("validated enum-shaped payload");
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(outer_ll.clone()),
            Value::from(value),
            0,
        ));
        let mut raw_words = Vec::with_capacity(inner_words);
        for word_index in 0..inner_words {
            let word = self.new_temp();
            self.ins(Instruction::extract_value(
                word.clone(),
                Type::named(outer_ll.clone()),
                Value::from(value),
                (1 + word_index) as u32,
            ));
            raw_words.push(word);
        }
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        if enum_payload_side_contains_affine(inner_ty, self.defs) {
            let some_label = self.new_label("octo_enumopt_some");
            let none_label = self.new_label("octo_enumopt_none");
            let merge_label = self.new_label("octo_enumopt_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_some.clone()),
                some_label.clone(),
                none_label.clone(),
            ));
            self.begin_block(&some_label);
            let inner_enum = self.emit_octo_enum_side_from_words(inner_ty, &raw_words);
            let some_payload = self.new_temp();
            self.ins(Instruction::insert_value(
                some_payload.clone(),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from("undef"),
                Type::from(llvm_ty(inner_ty)),
                Value::from(inner_enum),
                0,
            ));
            let some_r0 = self.new_temp();
            self.ins(Instruction::insert_value(
                some_r0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from("0"),
                0,
            ));
            let some_row = self.new_temp();
            self.ins(Instruction::insert_value(
                some_row.clone(),
                Type::from(ll.clone()),
                Value::from(some_r0),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from(some_payload),
                1,
            ));
            let some_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&none_label);
            let none_payload = self.new_temp();
            self.ins(Instruction::insert_value(
                none_payload.clone(),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from("undef"),
                Type::from(llvm_ty(inner_ty)),
                Value::from("zeroinitializer"),
                0,
            ));
            let none_r0 = self.new_temp();
            self.ins(Instruction::insert_value(
                none_r0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from("1"),
                0,
            ));
            let none_row = self.new_temp();
            self.ins(Instruction::insert_value(
                none_row.clone(),
                Type::from(ll.clone()),
                Value::from(none_r0),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from(none_payload),
                1,
            ));
            let none_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let value = self.new_temp();
            self.ins(Instruction::phi(
                value.clone(),
                Type::from(ll),
                vec![
                    (Value::from(some_row), some_exit),
                    (Value::from(none_row), none_exit),
                ],
            ));
            return value;
        }
        let inner_enum = self.emit_octo_enum_side_from_words(inner_ty, &raw_words);
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(inner_enum),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Convert an internal `Option[Result[Int|Bool, Str]]` (or symmetric
    /// `Option[Result[Str, Int|Bool]]`) to the 32-byte C-ABI
    /// `%T.COptionMixedResult { i64, %T.CResultMixed }` value (D366). A `None`
    /// outer option zeroes the whole inner mixed-result payload without
    /// transferring or cloning strings; a `Some` outer option delegates to the
    /// D359 mixed-result conversion (which handles string ownership).
    fn emit_cabi_mixed_result_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI mixed result option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let inner_result = self.new_temp();
        self.ins(Instruction::extract_value(
            inner_result.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let some_label = self.new_label("cabi_optresmixed_some");
        let none_label = self.new_label("cabi_optresmixed_none");
        let merge_label = self.new_label("cabi_optresmixed_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_c = self.emit_cabi_mixed_str_result_from_octo(inner_ty, &inner_result);
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let z0 = self.new_temp();
        self.ins(Instruction::insert_value(
            z0.clone(),
            Type::named("%T.CResultMixed"),
            Value::from("undef"),
            Type::I64,
            Value::from("0"),
            0,
        ));
        let z1 = self.new_temp();
        self.ins(Instruction::insert_value(
            z1.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(z0),
            Type::I64,
            Value::from("0"),
            1,
        ));
        let z2 = self.new_temp();
        self.ins(Instruction::insert_value(
            z2.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(z1),
            Type::I64,
            Value::from("0"),
            2,
        ));
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_c = self.new_temp();
        self.ins(Instruction::phi(
            payload_c.clone(),
            Type::named("%T.CResultMixed"),
            vec![
                (Value::from(inner_c), some_exit),
                (Value::from(z2), none_exit),
            ],
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from(c0),
            Type::named("%T.CResultMixed"),
            Value::from(payload_c),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionMixedResult` value to an internal
    /// `Option[Result[Int|Bool, Str]]` (D366). Non-zero outer tags normalize
    /// to `None` and their payload is ignored (no string ownership transfer);
    /// `Some` delegates to the D359 mixed-result incoming conversion.
    fn emit_octo_mixed_result_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI mixed result option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from(value),
            0,
        ));
        let raw_inner = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_inner.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from(value),
            1,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let some_label = self.new_label("octo_optresmixed_some");
        let none_label = self.new_label("octo_optresmixed_none");
        let merge_label = self.new_label("octo_optresmixed_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_some = self.emit_octo_mixed_str_result_from_cabi(inner_ty, &raw_inner);
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let z0 = self.new_temp();
        self.ins(Instruction::insert_value(
            z0.clone(),
            Type::named("%T.CResultMixed"),
            Value::from("undef"),
            Type::I64,
            Value::from("0"),
            0,
        ));
        let z1 = self.new_temp();
        self.ins(Instruction::insert_value(
            z1.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(z0),
            Type::I64,
            Value::from("0"),
            1,
        ));
        let z2 = self.new_temp();
        self.ins(Instruction::insert_value(
            z2.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(z1),
            Type::I64,
            Value::from("0"),
            2,
        ));
        let inner_none = self.emit_octo_mixed_str_result_from_cabi(inner_ty, &z2);
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_value = self.new_temp();
        self.ins(Instruction::phi(
            payload_value.clone(),
            Type::from(llvm_ty(inner_ty)),
            vec![
                (Value::from(inner_some), some_exit),
                (Value::from(inner_none), none_exit),
            ],
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(payload_value),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    fn nested_str_option_llvm_tag(depth: usize) -> String {
        format!("{}str", "opt".repeat(depth))
    }

    /// Build a canonical zeroed C aggregate for `Option^depth(Str)` (`depth >=
    /// 1`) with `top_tag` in the outermost tag slot and `0` in every deeper
    /// tag slot; an inactive `Option[Str]` leaf carries a zero `CStr`.
    fn emit_zero_c_nested_str_option(&mut self, depth: usize, top_tag: &str) -> String {
        if depth == 1 {
            let zero_cstr = self.emit_zero_cstr();
            let z0 = self.new_temp();
            self.ins(Instruction::insert_value(
                z0.clone(),
                Type::named("%T.COptionStr"),
                Value::from("undef"),
                Type::I64,
                Value::from(top_tag),
                0,
            ));
            let z1 = self.new_temp();
            self.ins(Instruction::insert_value(
                z1.clone(),
                Type::named("%T.COptionStr"),
                Value::from(z0),
                Type::named("%T.CStr"),
                Value::from(zero_cstr),
                1,
            ));
            z1
        } else {
            let inner = self.emit_zero_c_nested_str_option(depth - 1, "0");
            let name = c_abi_nested_str_option_llvm_name(depth);
            let prev_name = if depth == 2 {
                "%T.COptionStr".to_string()
            } else {
                c_abi_nested_str_option_llvm_name(depth - 1)
            };
            let c0 = self.new_temp();
            self.ins(Instruction::insert_value(
                c0.clone(),
                Type::named(name.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from(top_tag),
                0,
            ));
            let c1 = self.new_temp();
            self.ins(Instruction::insert_value(
                c1.clone(),
                Type::named(name),
                Value::from(c0),
                Type::named(prev_name),
                Value::from(inner),
                1,
            ));
            c1
        }
    }

    /// Convert an internal nested affine string option `Option^depth(Str)`
    /// (depth `2..=MAX_NESTED_OPTION_CHAIN_DEPTH`) to its
    /// `8*(depth+2)`-byte C-ABI aggregate. An outer
    /// `None` zeroes every deeper C aggregate without transferring or cloning
    /// strings; outer `Some` delegates recursively (down to the D101
    /// `Option[Str]` conversion), which transfers or clones an active string,
    /// zeroes inactive payloads, and normalizes every tag.
    fn emit_cabi_nested_str_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI nested str option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let depth = c_abi_nested_str_option_depth(ty).expect("nested str option depth");
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let c_name = c_abi_nested_str_option_llvm_name(depth);
        let inner_c_name = if depth == 2 {
            "%T.COptionStr".to_string()
        } else {
            c_abi_nested_str_option_llvm_name(depth - 1)
        };
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll),
            Value::from(value),
            1,
        ));
        let inner_option = self.new_temp();
        self.ins(Instruction::extract_value(
            inner_option.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let label_tag = Self::nested_str_option_llvm_tag(depth);
        let some_label = self.new_label(&format!("cabi_{label_tag}_some"));
        let none_label = self.new_label(&format!("cabi_{label_tag}_none"));
        let merge_label = self.new_label(&format!("cabi_{label_tag}_merge"));
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_c = if depth == 2 {
            self.emit_cabi_str_option_from_octo(inner_ty, &inner_option)
        } else {
            self.emit_cabi_nested_str_option_from_octo(inner_ty, &inner_option)
        };
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let zero_c = self.emit_zero_c_nested_str_option(depth - 1, "0");
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_c = self.new_temp();
        self.ins(Instruction::phi(
            payload_c.clone(),
            Type::named(inner_c_name.clone()),
            vec![
                (Value::from(inner_c), some_exit),
                (Value::from(zero_c), none_exit),
            ],
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named(c_name.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named(c_name),
            Value::from(c0),
            Type::named(inner_c_name),
            Value::from(payload_c),
            1,
        ));
        c1
    }

    /// Convert a C-ABI nested affine string option aggregate
    /// `Option^depth(Str)` (depth `2..=MAX_NESTED_OPTION_CHAIN_DEPTH`) to the
    /// internal owned option.
    /// Non-zero outer tags normalize to internal `None`; outer `Some`
    /// delegates recursively, while an outer `None` builds a `None` inner
    /// aggregate (outer tag `1`, deeper zero tags) and converts it without
    /// taking ownership of any string bytes.
    /// Build an internal owned `Option^d(Str)` `None` aggregate directly
    /// (D453): outer tag `1`, every nested payload built as an internal
    /// `None` down to a zeroed `%T.Str` leaf. Single-path recursion keeps
    /// deep option-chain conversion linear in the chain depth.
    fn emit_internal_none_str_option(&mut self, ty: &Ty) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI nested str option none requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let payload_ty = format!("%T.P_{}_0", key);
        let inner_value = if matches!(inner_ty, Ty::Str) {
            let s0 = self.new_temp();
            self.ins(Instruction::insert_value(
                s0.clone(),
                Type::named("%T.Str"),
                Value::from("undef"),
                Type::Ptr,
                Value::from("null"),
                0,
            ));
            let s1 = self.new_temp();
            self.ins(Instruction::insert_value(
                s1.clone(),
                Type::named("%T.Str"),
                Value::from(s0),
                Type::I64,
                Value::from("0"),
                1,
            ));
            let s2 = self.new_temp();
            self.ins(Instruction::insert_value(
                s2.clone(),
                Type::named("%T.Str"),
                Value::from(s1),
                Type::I1,
                Value::from("false"),
                2,
            ));
            s2
        } else {
            self.emit_internal_none_str_option(inner_ty)
        };
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(payload_ty.clone()),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(inner_value),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from("1"),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll),
            Value::from(r0),
            Type::from(payload_ty),
            Value::from(payload0),
            1,
        ));
        r1
    }

    fn emit_octo_nested_str_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI nested str option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let depth = c_abi_nested_str_option_depth(ty).expect("nested str option depth");
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let c_name = c_abi_nested_str_option_llvm_name(depth);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(c_name.clone()),
            Value::from(value),
            0,
        ));
        let raw_inner = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_inner.clone(),
            Type::named(c_name),
            Value::from(value),
            1,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let label_tag = Self::nested_str_option_llvm_tag(depth);
        let some_label = self.new_label(&format!("octo_{label_tag}_some"));
        let none_label = self.new_label(&format!("octo_{label_tag}_none"));
        let merge_label = self.new_label(&format!("octo_{label_tag}_merge"));
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_some = if depth == 2 {
            self.emit_octo_str_option_from_cabi(inner_ty, &raw_inner)
        } else {
            self.emit_octo_nested_str_option_from_cabi(inner_ty, &raw_inner)
        };
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let inner_none = self.emit_internal_none_str_option(inner_ty);
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_value = self.new_temp();
        self.ins(Instruction::phi(
            payload_value.clone(),
            Type::from(llvm_ty(inner_ty)),
            vec![
                (Value::from(inner_some), some_exit),
                (Value::from(inner_none), none_exit),
            ],
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(payload_value),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Convert an internal `Option[Result[Str, Str]]` to the 32-byte C-ABI
    /// `%T.COptionStrResult { i64, %T.CResultStr }` value (D367). A `None`
    /// outer option zeroes the inner affine string result without transferring
    /// or cloning strings; a `Some` outer option delegates to the D104
    /// `Result[Str, Str]` conversion, which transfers or clones the active
    /// buffer.
    fn emit_cabi_str_result_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI string result option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let inner_result = self.new_temp();
        self.ins(Instruction::extract_value(
            inner_result.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let some_label = self.new_label("cabi_optresstr_some");
        let none_label = self.new_label("cabi_optresstr_none");
        let merge_label = self.new_label("cabi_optresstr_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_c = self.emit_cabi_str_result_from_octo(inner_ty, &inner_result);
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let zero_cstr = self.emit_zero_cstr();
        let z0 = self.new_temp();
        self.ins(Instruction::insert_value(
            z0.clone(),
            Type::named("%T.CResultStr"),
            Value::from("undef"),
            Type::I64,
            Value::from("0"),
            0,
        ));
        let z1 = self.new_temp();
        self.ins(Instruction::insert_value(
            z1.clone(),
            Type::named("%T.CResultStr"),
            Value::from(z0),
            Type::named("%T.CStr"),
            Value::from(zero_cstr),
            1,
        ));
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_c = self.new_temp();
        self.ins(Instruction::phi(
            payload_c.clone(),
            Type::named("%T.CResultStr"),
            vec![
                (Value::from(inner_c), some_exit),
                (Value::from(z1), none_exit),
            ],
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from(c0),
            Type::named("%T.CResultStr"),
            Value::from(payload_c),
            1,
        ));
        c1
    }

    /// Build a zero `%T.CStr { ptr null, i64 0 }` value (D367).
    fn emit_zero_cstr(&mut self) -> String {
        let s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            s0.clone(),
            Type::named("%T.CStr"),
            Value::from("undef"),
            Type::Ptr,
            Value::from("null"),
            0,
        ));
        let s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            s1.clone(),
            Type::named("%T.CStr"),
            Value::from(s0),
            Type::I64,
            Value::from("0"),
            1,
        ));
        s1
    }

    /// Build a zeroed internal `%T.Str { null, 0, false }` value (D373).
    fn emit_zero_octo_str(&mut self) -> String {
        let s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            s0.clone(),
            Type::named("%T.Str"),
            Value::from("undef"),
            Type::Ptr,
            Value::from("null"),
            0,
        ));
        let s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            s1.clone(),
            Type::named("%T.Str"),
            Value::from(s0),
            Type::I64,
            Value::from("0"),
            1,
        ));
        let s2 = self.new_temp();
        self.ins(Instruction::insert_value(
            s2.clone(),
            Type::named("%T.Str"),
            Value::from(s1),
            Type::I1,
            Value::from("false"),
            2,
        ));
        s2
    }

    /// Convert an internal `%T.Str` value to a `%T.CStr { ptr, i64 }` row
    /// (D452), transferring an owned buffer or cloning a borrowed literal
    /// through `octo_str_clone` so nested affine `Str` payload sides keep
    /// the same ownership rule as standalone strings.
    fn emit_cabi_cstr_from_octo(&mut self, value: &str) -> String {
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.Str"),
            Value::from(value),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.Str"),
            Value::from(value),
            1,
        ));
        let owned = self.new_temp();
        self.ins(Instruction::extract_value(
            owned.clone(),
            Type::named("%T.Str"),
            Value::from(value),
            2,
        ));
        let owned_label = self.new_label("cabi_cstr_owned");
        let clone_label = self.new_label("cabi_cstr_clone");
        let merge_label = self.new_label("cabi_cstr_merge");
        self.ins(Instruction::cond_br(
            Value::from(owned),
            owned_label.clone(),
            clone_label.clone(),
        ));
        self.begin_block(&owned_label);
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&clone_label);
        let cloned = self.new_temp();
        self.ins(Instruction::call(
            Some(cloned.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_str_clone"),
            vec![
                ir::CallArg::new(Type::Ptr, Value::from(ptr.clone())),
                ir::CallArg::new(Type::I64, Value::from(len.clone())),
            ],
        ));
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let out_ptr = self.new_temp();
        self.ins(Instruction::phi(
            out_ptr.clone(),
            Type::Ptr,
            vec![
                (Value::from(ptr.clone()), owned_label.clone()),
                (Value::from(cloned.clone()), clone_label.clone()),
            ],
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CStr"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(out_ptr),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CStr"),
            Value::from(c0),
            Type::I64,
            Value::from(len),
            1,
        ));
        c1
    }

    /// Flatten a `%T.CList { ptr, i64 }` row into a pointer word `(ptrtoint)`
    /// plus its length word (D455).
    fn emit_cabi_clist_words(&mut self, clist: &str) -> Vec<String> {
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.CList"),
            Value::from(clist),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.CList"),
            Value::from(clist),
            1,
        ));
        let ptr_word = self.new_temp();
        self.ins(Instruction::ptrtoint(
            ptr_word.clone(),
            Value::from(ptr),
            Type::I64,
        ));
        vec![ptr_word, len]
    }

    /// Build a `%T.CList { ptr, i64 }` row from a pointer word (via
    /// `inttoptr`) plus its length word (D455).
    fn emit_clist_from_words(&mut self, words: &[String]) -> String {
        let ptr = self.new_temp();
        self.ins(Instruction::inttoptr(
            ptr.clone(),
            Value::from(words[0].clone()),
            Type::Ptr,
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CList"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(ptr),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CList"),
            Value::from(c0),
            Type::I64,
            Value::from(words[1].clone()),
            1,
        ));
        c1
    }

    /// Flatten a `%T.COptionList { i64, %T.CList }` row into `[tag, ptr, len]`
    /// words (D455).
    fn emit_cabi_coption_list_words(&mut self, value: &str) -> Vec<String> {
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named("%T.COptionList"),
            Value::from(value),
            0,
        ));
        let clist = self.new_temp();
        self.ins(Instruction::extract_value(
            clist.clone(),
            Type::named("%T.COptionList"),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        words.extend(self.emit_cabi_clist_words(&clist));
        words
    }

    /// Rebuild an internal list from flat C-list pointer/length words of an
    /// enum-shaped payload side (D455), delegating directly to the same C-list
    /// conversion used for list parameters. Callers convert only the active
    /// `Option`/`Result` side, so inactive zeroed sides never reach this path.
    fn emit_octo_list_from_enum_words(&mut self, list_ty: &Ty, words: &[String]) -> String {
        let clist = self.emit_clist_from_words(words);
        self.emit_octo_list_from_cabi(list_ty, &clist)
    }

    /// Rebuild an internal `Option[List[...]]` from `[tag, ptr, len]` words of
    /// an enum-shaped payload side (D455), delegating the list payload to the
    /// zero-length-safe `emit_octo_list_from_enum_words`.
    fn emit_octo_list_option_from_enum_words(&mut self, ty: &Ty, words: &[String]) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI list option side conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let list_ll = llvm_ty(inner_ty);
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(words[0].clone()),
            Value::from("0"),
        ));
        let some_label = self.new_label("octo_listside_opt_some");
        let none_label = self.new_label("octo_listside_opt_none");
        let merge_label = self.new_label("octo_listside_opt_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some.clone()),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let converted = self.emit_octo_list_from_enum_words(inner_ty, &words[1..3]);
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let list_value = self.new_temp();
        self.ins(Instruction::phi(
            list_value.clone(),
            Type::from(list_ll),
            vec![
                (Value::from(converted), some_exit),
                (Value::from("zeroinitializer"), none_exit),
            ],
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(list_value),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Flatten a `%T.CStr { ptr, i64 }` row into a pointer word `(ptrtoint)`
    /// plus its length word (D452).
    fn emit_cabi_cstr_words(&mut self, cstr: &str) -> Vec<String> {
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.CStr"),
            Value::from(cstr),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.CStr"),
            Value::from(cstr),
            1,
        ));
        let ptr_word = self.new_temp();
        self.ins(Instruction::ptrtoint(
            ptr_word.clone(),
            Value::from(ptr),
            Type::I64,
        ));
        vec![ptr_word, len]
    }

    /// Build a `%T.CStr { ptr, i64 }` row from its flat pointer and length
    /// words (D452).
    fn emit_cstr_from_words(&mut self, words: &[String]) -> String {
        let ptr = self.new_temp();
        self.ins(Instruction::inttoptr(
            ptr.clone(),
            Value::from(words[0].clone()),
            Type::Ptr,
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CStr"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(ptr),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CStr"),
            Value::from(c0),
            Type::I64,
            Value::from(words[1].clone()),
            1,
        ));
        c1
    }

    /// Flatten a `%T.COptionStr { i64, %T.CStr }` row into `[tag, ptr, len]`
    /// words (D452).
    fn emit_cabi_coption_str_words(&mut self, value: &str) -> Vec<String> {
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named("%T.COptionStr"),
            Value::from(value),
            0,
        ));
        let cstr = self.new_temp();
        self.ins(Instruction::extract_value(
            cstr.clone(),
            Type::named("%T.COptionStr"),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        words.extend(self.emit_cabi_cstr_words(&cstr));
        words
    }

    /// Flatten a nested affine string option chain `Option^depth(Str)`
    /// (D453) into `[tag, ..., ptr, len]` C words, recursing through the
    /// named `%T.COption...Str` chain and converting the terminal `CStr`.
    fn emit_cabi_nested_str_option_words(&mut self, ty: &Ty, value: &str) -> Vec<String> {
        let depth = c_abi_nested_str_option_depth(ty).expect("nested str option depth");
        self.emit_cabi_nested_str_option_words_at(depth, value)
    }

    fn emit_cabi_nested_str_option_words_at(&mut self, depth: usize, value: &str) -> Vec<String> {
        let c_name = c_abi_nested_str_option_llvm_name(depth);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named(c_name.clone()),
            Value::from(value),
            0,
        ));
        let inner = self.new_temp();
        self.ins(Instruction::extract_value(
            inner.clone(),
            Type::named(c_name),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        if depth == 2 {
            let inner_tag = self.new_temp();
            self.ins(Instruction::extract_value(
                inner_tag.clone(),
                Type::named("%T.COptionStr"),
                Value::from(inner.clone()),
                0,
            ));
            let cstr = self.new_temp();
            self.ins(Instruction::extract_value(
                cstr.clone(),
                Type::named("%T.COptionStr"),
                Value::from(inner),
                1,
            ));
            words.push(inner_tag);
            words.extend(self.emit_cabi_cstr_words(&cstr));
        } else {
            words.extend(self.emit_cabi_nested_str_option_words_at(depth - 1, &inner));
        }
        words
    }

    /// Build a nested affine string option chain `Option^depth(Str)` from
    /// `[tag, ..., ptr, len]` C words (D453).
    fn emit_build_cabi_nested_str_option(&mut self, ty: &Ty, words: &[String]) -> String {
        let depth = c_abi_nested_str_option_depth(ty).expect("nested str option depth");
        self.emit_build_cabi_nested_str_option_at(depth, words)
    }

    fn emit_build_cabi_nested_str_option_at(&mut self, depth: usize, words: &[String]) -> String {
        let c_name = c_abi_nested_str_option_llvm_name(depth);
        let inner_name = if depth == 2 {
            "%T.COptionStr".to_string()
        } else {
            c_abi_nested_str_option_llvm_name(depth - 1)
        };
        let inner = if depth == 2 {
            let cstr = self.emit_cstr_from_words(&words[2..4]);
            let i0 = self.new_temp();
            self.ins(Instruction::insert_value(
                i0.clone(),
                Type::named("%T.COptionStr"),
                Value::from("undef"),
                Type::I64,
                Value::from(words[1].clone()),
                0,
            ));
            let i1 = self.new_temp();
            self.ins(Instruction::insert_value(
                i1.clone(),
                Type::named("%T.COptionStr"),
                Value::from(i0),
                Type::named("%T.CStr"),
                Value::from(cstr),
                1,
            ));
            i1
        } else {
            self.emit_build_cabi_nested_str_option_at(depth - 1, &words[1..])
        };
        let o0 = self.new_temp();
        self.ins(Instruction::insert_value(
            o0.clone(),
            Type::named(c_name.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(words[0].clone()),
            0,
        ));
        let o1 = self.new_temp();
        self.ins(Instruction::insert_value(
            o1.clone(),
            Type::named(c_name),
            Value::from(o0),
            Type::named(inner_name),
            Value::from(inner),
            1,
        ));
        o1
    }

    /// Build a `%T.COptionStr { i64, %T.CStr }` row from `[tag, ptr, len]`
    /// words (D452).
    fn emit_coption_str_from_words(&mut self, words: &[String]) -> String {
        let cstr = self.emit_cstr_from_words(&words[1..3]);
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from(words[0].clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionStr"),
            Value::from(c0),
            Type::named("%T.CStr"),
            Value::from(cstr),
            1,
        ));
        c1
    }

    /// Flatten a `%T.CResultStr { i64, %T.CStr }` row into
    /// `[tag, ptr, len]` words (D452).
    fn emit_cabi_result_str_words(&mut self, value: &str) -> Vec<String> {
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named("%T.CResultStr"),
            Value::from(value),
            0,
        ));
        let cstr = self.new_temp();
        self.ins(Instruction::extract_value(
            cstr.clone(),
            Type::named("%T.CResultStr"),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        words.extend(self.emit_cabi_cstr_words(&cstr));
        words
    }

    /// Build a `%T.CResultStr { i64, %T.CStr }` row from `[tag, ptr, len]`
    /// words (D452).
    fn emit_result_str_from_words(&mut self, words: &[String]) -> String {
        let cstr = self.emit_cstr_from_words(&words[1..3]);
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CResultStr"),
            Value::from("undef"),
            Type::I64,
            Value::from(words[0].clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CResultStr"),
            Value::from(c0),
            Type::named("%T.CStr"),
            Value::from(cstr),
            1,
        ));
        c1
    }

    /// Flatten a `%T.CResultOptionStr { i64, %T.COptionStr }` row into
    /// `[tag, opt_tag, ptr, len]` words (D452).
    fn emit_cabi_result_option_str_words(&mut self, value: &str) -> Vec<String> {
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from(value),
            0,
        ));
        let opt = self.new_temp();
        self.ins(Instruction::extract_value(
            opt.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        words.extend(self.emit_cabi_coption_str_words(&opt));
        words
    }

    /// Build a `%T.CResultOptionStr { i64, %T.COptionStr }` row from
    /// `[tag, opt_tag, ptr, len]` words (D452).
    fn emit_result_option_str_from_words(&mut self, words: &[String]) -> String {
        let opt = self.emit_coption_str_from_words(&words[1..4]);
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from(words[0].clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from(c0),
            Type::named("%T.COptionStr"),
            Value::from(opt),
            1,
        ));
        c1
    }

    /// Flatten an outer-option `%T.COptionStrResult { i64, %T.CResultStr }`
    /// row into `[tag, res_tag, ptr, len]` words (D452).
    fn emit_cabi_option_str_result_words(&mut self, value: &str) -> Vec<String> {
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from(value),
            0,
        ));
        let inner = self.new_temp();
        self.ins(Instruction::extract_value(
            inner.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        words.extend(self.emit_cabi_result_str_words(&inner));
        words
    }

    /// Build an outer-option `%T.COptionStrResult { i64, %T.CResultStr }` row
    /// from `[tag, res_tag, ptr, len]` words (D452).
    fn emit_option_str_result_from_words(&mut self, words: &[String]) -> String {
        let inner = self.emit_result_str_from_words(&words[1..4]);
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from("undef"),
            Type::I64,
            Value::from(words[0].clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from(c0),
            Type::named("%T.CResultStr"),
            Value::from(inner),
            1,
        ));
        c1
    }

    /// Flatten a `%T.COptionMixedResult { i64, %T.CResultMixed }` row into
    /// four words (D452).
    fn emit_cabi_option_mixed_result_words(&mut self, value: &str) -> Vec<String> {
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from(value),
            0,
        ));
        let inner = self.new_temp();
        self.ins(Instruction::extract_value(
            inner.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        for index in 0..3 {
            let word = self.new_temp();
            self.ins(Instruction::extract_value(
                word.clone(),
                Type::named("%T.CResultMixed"),
                Value::from(inner.clone()),
                index,
            ));
            words.push(word);
        }
        words
    }

    /// Build a `%T.COptionMixedResult { i64, %T.CResultMixed }` row from four
    /// words (D452).
    fn emit_option_mixed_result_from_words(&mut self, words: &[String]) -> String {
        let mut inner = String::from("undef");
        for index in 0..3usize {
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named("%T.CResultMixed"),
                Value::from(inner),
                Type::I64,
                Value::from(words[1 + index].clone()),
                index as u32,
            ));
            inner = next;
        }
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from("undef"),
            Type::I64,
            Value::from(words[0].clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionMixedResult"),
            Value::from(c0),
            Type::named("%T.CResultMixed"),
            Value::from(inner),
            1,
        ));
        c1
    }

    /// Flatten a `%T.COptionOptionStrResult { i64, %T.CResultOptionStr }` row
    /// into `[tag, res_tag, opt_tag, ptr, len]` words (D452).
    fn emit_cabi_option_option_str_result_words(&mut self, value: &str) -> Vec<String> {
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from(value),
            0,
        ));
        let inner = self.new_temp();
        self.ins(Instruction::extract_value(
            inner.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from(value),
            1,
        ));
        let mut words = vec![tag];
        words.extend(self.emit_cabi_result_option_str_words(&inner));
        words
    }

    /// Build a `%T.COptionOptionStrResult { i64, %T.CResultOptionStr }` row
    /// from `[tag, res_tag, opt_tag, ptr, len]` words (D452).
    fn emit_option_option_str_result_from_words(&mut self, words: &[String]) -> String {
        let inner = self.emit_result_option_str_from_words(&words[1..5]);
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from("undef"),
            Type::I64,
            Value::from(words[0].clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from(c0),
            Type::named("%T.CResultOptionStr"),
            Value::from(inner),
            1,
        ));
        c1
    }

    /// Convert an internal `%T.Str` value to a canonical `%T.COptionStr`
    /// with tag 0 (active string) for the plain-`Str` side of an asymmetric
    /// option-string result (D373), transferring an owned buffer or cloning a
    /// borrowed literal through `octo_str_clone`.
    fn emit_cabi_coption_str_from_plain(&mut self, str_value: &str) -> String {
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.Str"),
            Value::from(str_value),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.Str"),
            Value::from(str_value),
            1,
        ));
        let owned = self.new_temp();
        self.ins(Instruction::extract_value(
            owned.clone(),
            Type::named("%T.Str"),
            Value::from(str_value),
            2,
        ));
        let owned_label = self.new_label("cabi_optstrres_plain_owned");
        let clone_label = self.new_label("cabi_optstrres_plain_clone");
        let merge_label = self.new_label("cabi_optstrres_plain_merge");
        self.ins(Instruction::cond_br(
            Value::from(owned),
            owned_label.clone(),
            clone_label.clone(),
        ));
        self.begin_block(&owned_label);
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&clone_label);
        let cloned = self.new_temp();
        self.ins(Instruction::call(
            Some(cloned.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_str_clone"),
            vec![
                ir::CallArg::new(Type::Ptr, Value::from(ptr.clone())),
                ir::CallArg::new(Type::I64, Value::from(len.clone())),
            ],
        ));
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let out_ptr = self.new_temp();
        self.ins(Instruction::phi(
            out_ptr.clone(),
            Type::Ptr,
            vec![
                (Value::from(ptr.clone()), owned_label.clone()),
                (Value::from(cloned.clone()), clone_label.clone()),
            ],
        ));
        let cstr0 = self.new_temp();
        self.ins(Instruction::insert_value(
            cstr0.clone(),
            Type::named("%T.CStr"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(out_ptr),
            0,
        ));
        let cstr1 = self.new_temp();
        self.ins(Instruction::insert_value(
            cstr1.clone(),
            Type::named("%T.CStr"),
            Value::from(cstr0),
            Type::I64,
            Value::from(len),
            1,
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from("0"),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionStr"),
            Value::from(c0),
            Type::named("%T.CStr"),
            Value::from(cstr1),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionStr` payload to an internal owned `%T.Str`
    /// for the plain-`Str` side of an asymmetric option-string result (D373):
    /// the option tag is ignored and the payload buffer is taken as owned.
    fn emit_octo_plain_str_from_coption_cabi(&mut self, value: &str) -> String {
        let raw_cstr = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_cstr.clone(),
            Type::named("%T.COptionStr"),
            Value::from(value),
            1,
        ));
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.CStr"),
            Value::from(raw_cstr.clone()),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.CStr"),
            Value::from(raw_cstr),
            1,
        ));
        let s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            s0.clone(),
            Type::named("%T.Str"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(ptr),
            0,
        ));
        let s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            s1.clone(),
            Type::named("%T.Str"),
            Value::from(s0),
            Type::I64,
            Value::from(len),
            1,
        ));
        let s2 = self.new_temp();
        self.ins(Instruction::insert_value(
            s2.clone(),
            Type::named("%T.Str"),
            Value::from(s1),
            Type::I1,
            Value::from("true"),
            2,
        ));
        s2
    }

    /// Build a canonical C-ABI `None` affine string option
    /// `%T.COptionStr { i64 1, %T.CStr { null, 0 } }` (D372).
    fn emit_zero_coption_str_none(&mut self) -> String {
        let zero_cstr = self.emit_zero_cstr();
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from("1"),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionStr"),
            Value::from(c0),
            Type::named("%T.CStr"),
            Value::from(zero_cstr),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionStrResult { i64, %T.CResultStr }` value to
    /// an internal `Option[Result[Str, Str]]` (D367). Non-zero outer tags
    /// normalize to `None` and the inner mixed result is zeroed without taking
    /// ownership; `Some` delegates to the D104 `Result[Str, Str]` conversion.
    fn emit_octo_str_result_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI string result option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from(value),
            0,
        ));
        let raw_inner = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_inner.clone(),
            Type::named("%T.COptionStrResult"),
            Value::from(value),
            1,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let some_label = self.new_label("octo_optresstr_some");
        let none_label = self.new_label("octo_optresstr_none");
        let merge_label = self.new_label("octo_optresstr_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_some = self.emit_octo_str_result_from_cabi(inner_ty, &raw_inner);
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let zero_cstr = self.emit_zero_cstr();
        let z0 = self.new_temp();
        self.ins(Instruction::insert_value(
            z0.clone(),
            Type::named("%T.CResultStr"),
            Value::from("undef"),
            Type::I64,
            Value::from("0"),
            0,
        ));
        let z1 = self.new_temp();
        self.ins(Instruction::insert_value(
            z1.clone(),
            Type::named("%T.CResultStr"),
            Value::from(z0),
            Type::named("%T.CStr"),
            Value::from(zero_cstr),
            1,
        ));
        let inner_none = self.emit_octo_str_result_from_cabi(inner_ty, &z1);
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_value = self.new_temp();
        self.ins(Instruction::phi(
            payload_value.clone(),
            Type::from(llvm_ty(inner_ty)),
            vec![
                (Value::from(inner_some), some_exit),
                (Value::from(inner_none), none_exit),
            ],
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(payload_value),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Build a zero `%T.CResultOptionStr { i64, %T.COptionStr }` value (D374).
    fn emit_zero_cresult_option_str(&mut self) -> String {
        let zero_cstr = self.emit_zero_cstr();
        let o0 = self.new_temp();
        self.ins(Instruction::insert_value(
            o0.clone(),
            Type::named("%T.COptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from("0"),
            0,
        ));
        let o1 = self.new_temp();
        self.ins(Instruction::insert_value(
            o1.clone(),
            Type::named("%T.COptionStr"),
            Value::from(o0),
            Type::named("%T.CStr"),
            Value::from(zero_cstr),
            1,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from("0"),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from(r0),
            Type::named("%T.COptionStr"),
            Value::from(o1),
            1,
        ));
        r1
    }

    /// Convert an internal `Option[Result[Option[Str], Str]]` (or symmetric /
    /// err-option variant) to the 40-byte C-ABI
    /// `%T.COptionOptionStrResult { i64, %T.CResultOptionStr }` value (D374).
    /// A `None` outer option zeroes the inner option-string result without
    /// transferring or cloning strings; `Some` delegates to the D372/D373
    /// conversion.
    fn emit_cabi_option_str_result_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option-str result option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let inner_result = self.new_temp();
        self.ins(Instruction::extract_value(
            inner_result.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload),
            0,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let some_label = self.new_label("cabi_optoptstrres_some");
        let none_label = self.new_label("cabi_optoptstrres_none");
        let merge_label = self.new_label("cabi_optoptstrres_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_c = self.emit_cabi_option_str_result_from_octo(inner_ty, &inner_result);
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let zero_c = self.emit_zero_cresult_option_str();
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_c = self.new_temp();
        self.ins(Instruction::phi(
            payload_c.clone(),
            Type::named("%T.CResultOptionStr"),
            vec![
                (Value::from(inner_c), some_exit),
                (Value::from(zero_c), none_exit),
            ],
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from(c0),
            Type::named("%T.CResultOptionStr"),
            Value::from(payload_c),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.COptionOptionStrResult { i64, %T.CResultOptionStr }`
    /// value to an internal `Option[Result[Option[Str], Str]]` (or symmetric /
    /// err-option variant) (D374). Non-zero outer tags normalize to `None` and
    /// the inner result is zeroed without taking ownership; `Some` delegates
    /// to the D372/D373 conversion.
    fn emit_octo_option_str_result_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option-str result option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from(value),
            0,
        ));
        let raw_inner = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_inner.clone(),
            Type::named("%T.COptionOptionStrResult"),
            Value::from(value),
            1,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let some_label = self.new_label("octo_optoptstrres_some");
        let none_label = self.new_label("octo_optoptstrres_none");
        let merge_label = self.new_label("octo_optoptstrres_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_some),
            some_label.clone(),
            none_label.clone(),
        ));
        self.begin_block(&some_label);
        let inner_some = self.emit_octo_option_str_result_from_cabi(inner_ty, &raw_inner);
        let some_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&none_label);
        let zero_c = self.emit_zero_cresult_option_str();
        let inner_none = self.emit_octo_option_str_result_from_cabi(inner_ty, &zero_c);
        let none_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_value = self.new_temp();
        self.ins(Instruction::phi(
            payload_value.clone(),
            Type::from(llvm_ty(inner_ty)),
            vec![
                (Value::from(inner_some), some_exit),
                (Value::from(inner_none), none_exit),
            ],
        ));
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(inner_ty)),
            Value::from(payload_value),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        r1
    }

    /// Convert an internal `Result[Option[Str], Option[Str]]` (or the
    /// asymmetric D373 `Result[Option[Str], Str]`/`Result[Str, Option[Str]]`)
    /// to the 32-byte C-ABI `%T.CResultOptionStr { i64, %T.COptionStr }` value.
    /// Tag 0 is `Ok` and tag 1 is `Err`; an `Option[Str]` side delegates to
    /// the D101 `Option[Str]` conversion while a plain `Str` side emits tag 0
    /// with the active string, transferring or cloning the buffer.
    fn emit_cabi_option_str_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI option-str result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let ok_inner = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_inner.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload),
            0,
        ));
        let err_inner = self.new_temp();
        self.ins(Instruction::extract_value(
            err_inner.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload),
            0,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_label = self.new_label("cabi_optstrres_ok");
        let err_label = self.new_label("cabi_optstrres_err");
        let merge_label = self.new_label("cabi_optstrres_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_ok),
            ok_label.clone(),
            err_label.clone(),
        ));
        self.begin_block(&ok_label);
        let ok_c = if matches!(ok_ty, Ty::Option(_)) {
            self.emit_cabi_str_option_from_octo(ok_ty, &ok_inner)
        } else {
            self.emit_cabi_coption_str_from_plain(&ok_inner)
        };
        let ok_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&err_label);
        let err_c = if matches!(err_ty, Ty::Option(_)) {
            self.emit_cabi_str_option_from_octo(err_ty, &err_inner)
        } else {
            self.emit_cabi_coption_str_from_plain(&err_inner)
        };
        let err_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload_c = self.new_temp();
        self.ins(Instruction::phi(
            payload_c.clone(),
            Type::named("%T.COptionStr"),
            vec![(Value::from(ok_c), ok_exit), (Value::from(err_c), err_exit)],
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from(c0),
            Type::named("%T.COptionStr"),
            Value::from(payload_c),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.CResultOptionStr { i64, %T.COptionStr }` value to
    /// an internal `Result[Option[Str], Option[Str]]` (or the asymmetric D373
    /// `Result[Option[Str], Str]`/`Result[Str, Option[Str]]`). Tag 0 is `Ok`
    /// and any non-zero tag is `Err`; the active side takes ownership of the
    /// active string buffer while the inactive payload becomes canonical
    /// `None` for an `Option[Str]` side or a zeroed string for a plain `Str`
    /// side.
    fn emit_octo_option_str_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI option-str result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from(value),
            0,
        ));
        let raw_opt = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_opt.clone(),
            Type::named("%T.CResultOptionStr"),
            Value::from(value),
            1,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let zero_none = self.emit_zero_coption_str_none();
        let ok_label = self.new_label("octo_optstrres_ok");
        let err_label = self.new_label("octo_optstrres_err");
        let merge_label = self.new_label("octo_optstrres_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_ok),
            ok_label.clone(),
            err_label.clone(),
        ));
        self.begin_block(&ok_label);
        let ok_value = if matches!(ok_ty, Ty::Option(_)) {
            self.emit_octo_str_option_from_cabi(ok_ty, &raw_opt)
        } else {
            self.emit_octo_plain_str_from_coption_cabi(&raw_opt)
        };
        let err_none = if matches!(err_ty, Ty::Option(_)) {
            self.emit_octo_str_option_from_cabi(err_ty, &zero_none)
        } else {
            self.emit_zero_octo_str()
        };
        let ok_p0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_p0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(ok_ty)),
            Value::from(ok_value),
            0,
        ));
        let ok_p1 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_p1.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::from(llvm_ty(err_ty)),
            Value::from(err_none),
            0,
        ));
        let ok_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&err_label);
        let ok_none = if matches!(ok_ty, Ty::Option(_)) {
            self.emit_octo_str_option_from_cabi(ok_ty, &zero_none)
        } else {
            self.emit_zero_octo_str()
        };
        let err_value = if matches!(err_ty, Ty::Option(_)) {
            self.emit_octo_str_option_from_cabi(err_ty, &raw_opt)
        } else {
            self.emit_octo_plain_str_from_coption_cabi(&raw_opt)
        };
        let err_p0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_p0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(ok_ty)),
            Value::from(ok_none),
            0,
        ));
        let err_p1 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_p1.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::from(llvm_ty(err_ty)),
            Value::from(err_value),
            0,
        ));
        let err_exit = self.current_block.clone();
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let payload0 = self.new_temp();
        self.ins(Instruction::phi(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            vec![
                (Value::from(ok_p0), ok_exit.clone()),
                (Value::from(err_p0), err_exit.clone()),
            ],
        ));
        let payload1 = self.new_temp();
        self.ins(Instruction::phi(
            payload1.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            vec![
                (Value::from(ok_p1), ok_exit),
                (Value::from(err_p1), err_exit),
            ],
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll),
            Value::from(r1),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(payload1),
            2,
        ));
        r2
    }

    /// Convert an internal `Result[E1, E2]` for scalar enum-shaped payloads
    /// (D357 user enums; D361 built-in scalar `Option`/`Result`; D419
    /// any-width scalar user enums) to the C-ABI `%T.CResultEnum` or widened
    /// `%T.CResultEnum_<Ok>_<Err>` row: word 0 is the normalized outer tag
    /// (`0` Ok, `1` Err), followed by the active side's payload C row words
    /// with inactive/short-side words zeroed.
    fn emit_cabi_enum_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI enum result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let outer_ll = cabi_enum_result_llvm_name(ty, self.defs);
        let row_words =
            c_abi_enum_result_c_words(ty, self.defs).expect("validated enum-shaped result");
        let max_words = row_words - 1;
        let ok_words = c_abi_enum_payload_c_words(ok_ty, self.defs)
            .expect("validated enum-shaped result payload");
        let err_words = c_abi_enum_payload_c_words(err_ty, self.defs)
            .expect("validated enum-shaped result payload");
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        if enum_payload_side_contains_affine(ok_ty, self.defs)
            || enum_payload_side_contains_affine(err_ty, self.defs)
        {
            let ok_label = self.new_label("cabi_resenum_affine_ok");
            let err_label = self.new_label("cabi_resenum_affine_err");
            let merge_label = self.new_label("cabi_resenum_affine_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_ok),
                ok_label.clone(),
                err_label.clone(),
            ));
            self.begin_block(&ok_label);
            let ok_payload = self.new_temp();
            self.ins(Instruction::extract_value(
                ok_payload.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                1,
            ));
            let ok_enum = self.new_temp();
            self.ins(Instruction::extract_value(
                ok_enum.clone(),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from(ok_payload),
                0,
            ));
            let ok_side = self.emit_cabi_enum_side_words_from_octo(ok_ty, &ok_enum);
            let ok_row =
                self.emit_build_cabi_struct_result_row(&outer_ll, "0", &ok_side, max_words);
            let ok_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&err_label);
            let err_payload = self.new_temp();
            self.ins(Instruction::extract_value(
                err_payload.clone(),
                Type::from(ll.clone()),
                Value::from(value),
                2,
            ));
            let err_enum = self.new_temp();
            self.ins(Instruction::extract_value(
                err_enum.clone(),
                Type::from(format!("%T.P_{}_1", key)),
                Value::from(err_payload),
                0,
            ));
            let err_side = self.emit_cabi_enum_side_words_from_octo(err_ty, &err_enum);
            let err_row =
                self.emit_build_cabi_struct_result_row(&outer_ll, "1", &err_side, max_words);
            let err_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let row = self.new_temp();
            self.ins(Instruction::phi(
                row.clone(),
                Type::named(outer_ll.clone()),
                vec![
                    (Value::from(ok_row), ok_exit),
                    (Value::from(err_row), err_exit),
                ],
            ));
            return row;
        }
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let ok_enum = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_enum.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload),
            0,
        ));
        let err_enum = self.new_temp();
        self.ins(Instruction::extract_value(
            err_enum.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload),
            0,
        ));
        let ok_side = self.emit_cabi_enum_side_words_from_octo(ok_ty, &ok_enum);
        let err_side = self.emit_cabi_enum_side_words_from_octo(err_ty, &err_enum);
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut current = self.new_temp();
        self.ins(Instruction::insert_value(
            current.clone(),
            Type::named(outer_ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let _ = (ok_words, err_words);
        for word_index in 0..max_words {
            let ok_word = ok_side
                .get(word_index)
                .cloned()
                .unwrap_or_else(|| String::from("0"));
            let err_word = err_side
                .get(word_index)
                .cloned()
                .unwrap_or_else(|| String::from("0"));
            let selected = self.new_temp();
            self.ins(Instruction::select(
                selected.clone(),
                Value::from(is_ok.clone()),
                Type::I64,
                Value::from(ok_word),
                Value::from(err_word),
            ));
            let next = self.new_temp();
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::named(outer_ll.clone()),
                Value::from(current),
                Type::I64,
                Value::from(selected),
                (1 + word_index) as u32,
            ));
            current = next;
        }
        current
    }

    /// Convert a C-ABI `%T.CResultEnum` or widened
    /// `%T.CResultEnum_<Ok>_<Err>` value to an internal `Result[E1, E2]`
    /// (D357; D361 built-in scalar payloads; D419 wide scalar enums). Tag `0`
    /// is `Ok` and any non-zero tag is `Err`; each side normalizes its own
    /// inner profile from the shared row words.
    fn emit_octo_enum_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI enum result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let outer_ll = cabi_enum_result_llvm_name(ty, self.defs);
        let row_words =
            c_abi_enum_result_c_words(ty, self.defs).expect("validated enum-shaped result");
        let max_words = row_words - 1;
        let ok_words = c_abi_enum_payload_c_words(ok_ty, self.defs)
            .expect("validated enum-shaped result payload");
        let err_words = c_abi_enum_payload_c_words(err_ty, self.defs)
            .expect("validated enum-shaped result payload");
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(outer_ll.clone()),
            Value::from(value),
            0,
        ));
        let mut raw_words = Vec::with_capacity(max_words);
        for word_index in 0..max_words {
            let word = self.new_temp();
            self.ins(Instruction::extract_value(
                word.clone(),
                Type::named(outer_ll.clone()),
                Value::from(value),
                (1 + word_index) as u32,
            ));
            raw_words.push(word);
        }
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        if enum_payload_side_contains_affine(ok_ty, self.defs)
            || enum_payload_side_contains_affine(err_ty, self.defs)
        {
            let ok_label = self.new_label("octo_enumres_ok");
            let err_label = self.new_label("octo_enumres_err");
            let merge_label = self.new_label("octo_enumres_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_ok),
                ok_label.clone(),
                err_label.clone(),
            ));
            self.begin_block(&ok_label);
            let ok_enum = self.emit_octo_enum_side_from_words(ok_ty, &raw_words[..ok_words]);
            let ok_payload0 = self.new_temp();
            self.ins(Instruction::insert_value(
                ok_payload0.clone(),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from("undef"),
                Type::from(llvm_ty(ok_ty)),
                Value::from(ok_enum),
                0,
            ));
            let ok_err_payload0 = self.new_temp();
            self.ins(Instruction::insert_value(
                ok_err_payload0.clone(),
                Type::from(format!("%T.P_{}_1", key)),
                Value::from("undef"),
                Type::from(llvm_ty(err_ty)),
                Value::from("zeroinitializer"),
                0,
            ));
            let ok_r0 = self.new_temp();
            self.ins(Instruction::insert_value(
                ok_r0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from("0"),
                0,
            ));
            let ok_r1 = self.new_temp();
            self.ins(Instruction::insert_value(
                ok_r1.clone(),
                Type::from(ll.clone()),
                Value::from(ok_r0),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from(ok_payload0),
                1,
            ));
            let ok_row = self.new_temp();
            self.ins(Instruction::insert_value(
                ok_row.clone(),
                Type::from(ll.clone()),
                Value::from(ok_r1),
                Type::from(format!("%T.P_{}_1", key)),
                Value::from(ok_err_payload0),
                2,
            ));
            let ok_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&err_label);
            let err_enum = self.emit_octo_enum_side_from_words(err_ty, &raw_words[..err_words]);
            let err_ok_payload0 = self.new_temp();
            self.ins(Instruction::insert_value(
                err_ok_payload0.clone(),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from("undef"),
                Type::from(llvm_ty(ok_ty)),
                Value::from("zeroinitializer"),
                0,
            ));
            let err_payload0 = self.new_temp();
            self.ins(Instruction::insert_value(
                err_payload0.clone(),
                Type::from(format!("%T.P_{}_1", key)),
                Value::from("undef"),
                Type::from(llvm_ty(err_ty)),
                Value::from(err_enum),
                0,
            ));
            let err_r0 = self.new_temp();
            self.ins(Instruction::insert_value(
                err_r0.clone(),
                Type::from(ll.clone()),
                Value::from("undef"),
                Type::I64,
                Value::from("1"),
                0,
            ));
            let err_r1 = self.new_temp();
            self.ins(Instruction::insert_value(
                err_r1.clone(),
                Type::from(ll.clone()),
                Value::from(err_r0),
                Type::from(format!("%T.P_{}_0", key)),
                Value::from(err_ok_payload0),
                1,
            ));
            let err_row = self.new_temp();
            self.ins(Instruction::insert_value(
                err_row.clone(),
                Type::from(ll.clone()),
                Value::from(err_r1),
                Type::from(format!("%T.P_{}_1", key)),
                Value::from(err_payload0),
                2,
            ));
            let err_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let value = self.new_temp();
            self.ins(Instruction::phi(
                value.clone(),
                Type::from(ll),
                vec![
                    (Value::from(ok_row), ok_exit),
                    (Value::from(err_row), err_exit),
                ],
            ));
            return value;
        }
        let ok_enum = self.emit_octo_enum_side_from_words(ok_ty, &raw_words[..ok_words]);
        let err_enum = self.emit_octo_enum_side_from_words(err_ty, &raw_words[..err_words]);
        let ok_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(ok_ty)),
            Value::from(ok_enum),
            0,
        ));
        let err_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_payload0.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::from(llvm_ty(err_ty)),
            Value::from(err_enum),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload0),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll.clone()),
            Value::from(r1),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload0),
            2,
        ));
        r2
    }

    /// Convert an internal `Result[S1, S2]` for scalar-field user structs to
    /// the 24-byte C-ABI `%T.CResultStruct { i64, i64, i64 }` value (D355).
    /// Tag 0 is `Ok` and tag 1 is `Err`; the active side's normalized two
    /// words fill fields 1/2.
    /// Convert an internal `Result[S1, S2]` for scalar user structs to its
    /// C-ABI row (D355, D420). One-/two-field payloads keep the legacy
    /// `%T.CResultStruct { i64, i64, i64 }` row; wider structs use
    /// `%T.CResultStruct_<Ok>_<Err> { i64, ... }` with
    /// `1 + max(ok C words, err C words)` words, zeroing short-side/inactive
    /// words. Tag 0 is `Ok` and tag 1 is `Err`.
    fn emit_cabi_struct_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI struct result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let row_ll = cabi_struct_result_llvm_name(ty, self.defs);
        let ok_words = crate::abi::c_abi_struct_payload_c_words(ok_ty, self.defs)
            .expect("validated scalar struct payload");
        let err_words = crate::abi::c_abi_struct_payload_c_words(err_ty, self.defs)
            .expect("validated scalar struct payload");
        let max_words = ok_words.max(err_words);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let ok_struct = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_struct.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload),
            0,
        ));
        let err_struct = self.new_temp();
        self.ins(Instruction::extract_value(
            err_struct.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload),
            0,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        if is_c_abi_affine_struct_type(ok_ty, self.defs)
            || is_c_abi_affine_struct_type(err_ty, self.defs)
        {
            let ok_label = self.new_label("cabi_resstruct_affine_ok");
            let err_label = self.new_label("cabi_resstruct_affine_err");
            let merge_label = self.new_label("cabi_resstruct_affine_merge");
            self.ins(Instruction::cond_br(
                Value::from(is_ok),
                ok_label.clone(),
                err_label.clone(),
            ));
            self.begin_block(&ok_label);
            let ok_fields = self.emit_struct_c_words(ok_ty, &ok_struct);
            let ok_row =
                self.emit_build_cabi_struct_result_row(&row_ll, "0", &ok_fields, max_words);
            let ok_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&err_label);
            let err_fields = self.emit_struct_c_words(err_ty, &err_struct);
            let err_row =
                self.emit_build_cabi_struct_result_row(&row_ll, "1", &err_fields, max_words);
            let err_exit = self.current_block.clone();
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            let row = self.new_temp();
            self.ins(Instruction::phi(
                row.clone(),
                Type::named(row_ll.clone()),
                vec![
                    (Value::from(ok_row), ok_exit),
                    (Value::from(err_row), err_exit),
                ],
            ));
            return row;
        }
        let ok_fields = self.emit_struct_c_words(ok_ty, &ok_struct);
        let err_fields = self.emit_struct_c_words(err_ty, &err_struct);
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let mut words = Vec::with_capacity(max_words + 1);
        words.push(norm_tag);
        for index in 0..max_words {
            let ok_word = ok_fields
                .get(index)
                .cloned()
                .unwrap_or_else(|| "0".to_string());
            let err_word = err_fields
                .get(index)
                .cloned()
                .unwrap_or_else(|| "0".to_string());
            let word = self.new_temp();
            self.ins(Instruction::select(
                word.clone(),
                Value::from(is_ok.clone()),
                Type::I64,
                Value::from(ok_word),
                Value::from(err_word),
            ));
            words.push(word);
        }
        self.emit_build_cabi_flat_row(&row_ll, &words)
    }

    /// Convert a C-ABI `%T.CResultStruct` value to an internal
    /// `Result[S1, S2]` (D355). Tag 0 is `Ok` and any non-zero tag is `Err`.
    /// Convert a C-ABI struct-payload `Result[S1, S2]` value to an internal
    /// `Result[S1, S2]` (D355, D420). Tag 0 is `Ok` and any non-zero tag is
    /// `Err`; each side reads its own leading words from the shared row.
    fn emit_octo_struct_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI struct result conversion requires a result type");
        };
        let ok_ty = ok.as_ref();
        let err_ty = err.as_ref();
        let row_ll = cabi_struct_result_llvm_name(ty, self.defs);
        let ok_words = crate::abi::c_abi_struct_payload_c_words(ok_ty, self.defs)
            .expect("validated scalar struct payload");
        let err_words = crate::abi::c_abi_struct_payload_c_words(err_ty, self.defs)
            .expect("validated scalar struct payload");
        let max_words = ok_words.max(err_words);
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named(row_ll.clone()),
            Value::from(value),
            0,
        ));
        let mut ok_fields = Vec::with_capacity(ok_words);
        let mut err_fields = Vec::with_capacity(err_words);
        for index in 0..max_words {
            let word = self.emit_extract_cabi_flat_word(&row_ll, value, 1 + index);
            if index < ok_words {
                ok_fields.push(word.clone());
            }
            if index < err_words {
                err_fields.push(word);
            }
        }
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_struct = self.emit_struct_from_c_words(ok_ty, &ok_fields);
        let err_struct = self.emit_struct_from_c_words(err_ty, &err_fields);
        let ok_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(llvm_ty(ok_ty)),
            Value::from(ok_struct),
            0,
        ));
        let err_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_payload0.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::from(llvm_ty(err_ty)),
            Value::from(err_struct),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload0),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll.clone()),
            Value::from(r1),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload0),
            2,
        ));
        r2
    }

    /// Convert an internal scalar octo `Option[T]` to the C-ABI
    /// `%T.COption { i64, i64 }` value (D100). Tag 0 is `Some` and tag 1 is
    /// `None`; the payload slot is zero for `None` and the payload (`i64` or
    /// zero-extended `Bool`) for `Some`.
    fn emit_cabi_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        if is_c_abi_tuple_option_type(ty) {
            return self.emit_cabi_tuple_option_from_octo(ty, value);
        }
        if is_c_abi_struct_option_type(ty) {
            return self.emit_cabi_struct_option_from_octo(ty, value);
        }
        if is_c_abi_vector_option_type(ty) {
            return self.emit_cabi_vector_option_from_octo(ty, value);
        }
        if is_c_abi_mixed_result_option_type(ty) {
            return self.emit_cabi_mixed_result_option_from_octo(ty, value);
        }
        if is_c_abi_str_result_option_type(ty) {
            return self.emit_cabi_str_result_option_from_octo(ty, value);
        }
        if is_c_abi_option_str_result_option_type(ty) {
            return self.emit_cabi_option_str_result_option_from_octo(ty, value);
        }
        if is_c_abi_nested_str_option_type(ty) {
            return self.emit_cabi_nested_str_option_from_octo(ty, value);
        }
        if is_c_abi_enum_option_type(ty) {
            return self.emit_cabi_enum_option_from_octo(ty, value);
        }
        if is_c_abi_nested_scalar_option_type(ty) {
            return self.emit_cabi_nested_scalar_option_from_octo(ty, value);
        }
        if *inner_ty == Ty::Str {
            return self.emit_cabi_str_option_from_octo(ty, value);
        }
        if matches!(inner_ty, Ty::List(_)) {
            return self.emit_cabi_list_option_from_octo(ty, value);
        }
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let payload = self.new_temp();
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let field = self.new_temp();
        self.ins(Instruction::extract_value(
            field.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload.clone()),
            0,
        ));
        let payload_c = match inner_ty {
            Ty::Int => field,
            Ty::Bool => {
                let extended = self.new_temp();
                self.ins(Instruction::zext(
                    extended.clone(),
                    Type::I1,
                    Value::from(field.clone()),
                    Type::I64,
                ));
                extended
            }
            _ => unreachable!("resolver restricts C ABI option payloads"),
        };
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag.clone()),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let norm_payload = self.new_temp();
        self.ins(Instruction::select(
            norm_payload.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from(payload_c.clone()),
            Value::from("0"),
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.COption"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.COption"),
            Value::from(c0.clone()),
            Type::I64,
            Value::from(norm_payload.clone()),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.COption { i64, i64 }` value to an internal scalar
    /// octo `Option[T]` (D100). Non-zero tags become `None`; the payload is
    /// `i64` for `Option[Int]` and normalized to `i1` for `Option[Bool]`.
    fn emit_octo_option_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
        if is_c_abi_tuple_option_type(ty) {
            return self.emit_octo_tuple_option_from_cabi(ty, value);
        }
        if is_c_abi_struct_option_type(ty) {
            return self.emit_octo_struct_option_from_cabi(ty, value);
        }
        if is_c_abi_vector_option_type(ty) {
            return self.emit_octo_vector_option_from_cabi(ty, value);
        }
        if is_c_abi_mixed_result_option_type(ty) {
            return self.emit_octo_mixed_result_option_from_cabi(ty, value);
        }
        if is_c_abi_str_result_option_type(ty) {
            return self.emit_octo_str_result_option_from_cabi(ty, value);
        }
        if is_c_abi_option_str_result_option_type(ty) {
            return self.emit_octo_option_str_result_option_from_cabi(ty, value);
        }
        if is_c_abi_nested_str_option_type(ty) {
            return self.emit_octo_nested_str_option_from_cabi(ty, value);
        }
        if is_c_abi_enum_option_type(ty) {
            return self.emit_octo_enum_option_from_cabi(ty, value);
        }
        if is_c_abi_nested_scalar_option_type(ty) {
            return self.emit_octo_nested_scalar_option_from_cabi(ty, value);
        }
        if *inner_ty == Ty::Str {
            return self.emit_octo_str_option_from_cabi(ty, value);
        }
        if matches!(inner_ty, Ty::List(_)) {
            return self.emit_octo_list_option_from_cabi(ty, value);
        }
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.COption"),
            Value::from(value),
            0,
        ));
        let raw_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_payload.clone(),
            Type::named("%T.COption"),
            Value::from(value),
            1,
        ));
        let is_some = self.new_temp();
        self.ins(Instruction::icmp(
            is_some.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag.clone()),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let selected = self.new_temp();
        self.ins(Instruction::select(
            selected.clone(),
            Value::from(is_some.clone()),
            Type::I64,
            Value::from(raw_payload.clone()),
            Value::from("0"),
        ));
        let field_ll = llvm_ty(inner_ty);
        let inner_value = match inner_ty {
            Ty::Int => selected,
            Ty::Bool => {
                let flag = self.new_temp();
                self.ins(Instruction::icmp(
                    flag.clone(),
                    CmpPred::Ne,
                    Type::I64,
                    Value::from(selected.clone()),
                    Value::from("0"),
                ));
                flag
            }
            _ => unreachable!("resolver restricts C ABI option payloads"),
        };
        let payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(field_ll.clone()),
            Value::from(inner_value.clone()),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0.clone()),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(payload0.clone()),
            1,
        ));
        r1
    }

    /// Convert an internal scalar octo `Result[ok, err]` to the C-ABI
    /// `%T.CResult { i64, i64 }` value (D103). Tag `0` is `Ok` and tag `1` is
    /// `Err`; the payload slot holds the active variant's `Int` or normalized
    /// `Bool` payload (`0`/`1`).
    fn emit_cabi_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        if is_c_abi_tuple_result_type(ty) {
            return self.emit_cabi_tuple_result_from_octo(ty, value);
        }
        if is_c_abi_struct_result_type(ty) {
            return self.emit_cabi_struct_result_from_octo(ty, value);
        }
        if is_c_abi_vector_result_type(ty) {
            return self.emit_cabi_vector_result_from_octo(ty, value);
        }
        if is_c_abi_enum_result_type(ty) {
            return self.emit_cabi_enum_result_from_octo(ty, value);
        }
        if is_c_abi_mixed_str_result_type(ty) {
            return self.emit_cabi_mixed_str_result_from_octo(ty, value);
        }
        if is_c_abi_str_result_type(ty) {
            return self.emit_cabi_str_result_from_octo(ty, value);
        }
        if is_c_abi_option_str_result_type(ty) {
            return self.emit_cabi_option_str_result_from_octo(ty, value);
        }
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI result conversion requires a result type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let ok_field = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_field.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload.clone()),
            0,
        ));
        let err_field = self.new_temp();
        self.ins(Instruction::extract_value(
            err_field.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload.clone()),
            0,
        ));
        let ok_c = if matches!(ok.as_ref(), Ty::Bool) {
            let extended = self.new_temp();
            self.ins(Instruction::zext(
                extended.clone(),
                Type::I1,
                Value::from(ok_field.clone()),
                Type::I64,
            ));
            extended
        } else {
            ok_field
        };
        let err_c = if matches!(err.as_ref(), Ty::Bool) {
            let extended = self.new_temp();
            self.ins(Instruction::zext(
                extended.clone(),
                Type::I1,
                Value::from(err_field.clone()),
                Type::I64,
            ));
            extended
        } else {
            err_field
        };
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag.clone()),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let payload_c = self.new_temp();
        self.ins(Instruction::select(
            payload_c.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from(ok_c.clone()),
            Value::from(err_c.clone()),
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CResult"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CResult"),
            Value::from(c0.clone()),
            Type::I64,
            Value::from(payload_c.clone()),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.CResult { i64, i64 }` value to an internal scalar
    /// octo `Result[ok, err]` (D103). Tag `0` is `Ok` and any non-zero tag is
    /// `Err`; `Bool` payloads normalize to `i1`.
    fn emit_octo_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        if is_c_abi_tuple_result_type(ty) {
            return self.emit_octo_tuple_result_from_cabi(ty, value);
        }
        if is_c_abi_struct_result_type(ty) {
            return self.emit_octo_struct_result_from_cabi(ty, value);
        }
        if is_c_abi_vector_result_type(ty) {
            return self.emit_octo_vector_result_from_cabi(ty, value);
        }
        if is_c_abi_enum_result_type(ty) {
            return self.emit_octo_enum_result_from_cabi(ty, value);
        }
        if is_c_abi_mixed_str_result_type(ty) {
            return self.emit_octo_mixed_str_result_from_cabi(ty, value);
        }
        if is_c_abi_str_result_type(ty) {
            return self.emit_octo_str_result_from_cabi(ty, value);
        }
        if is_c_abi_option_str_result_type(ty) {
            return self.emit_octo_option_str_result_from_cabi(ty, value);
        }
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI result conversion requires a result type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.CResult"),
            Value::from(value),
            0,
        ));
        let raw_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_payload.clone(),
            Type::named("%T.CResult"),
            Value::from(value),
            1,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag.clone()),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_ll = llvm_ty(ok);
        let err_ll = llvm_ty(err);
        let ok_value = if matches!(ok.as_ref(), Ty::Bool) {
            let flag = self.new_temp();
            self.ins(Instruction::icmp(
                flag.clone(),
                CmpPred::Ne,
                Type::I64,
                Value::from(raw_payload.clone()),
                Value::from("0"),
            ));
            flag
        } else {
            raw_payload.clone()
        };
        let err_value = if matches!(err.as_ref(), Ty::Bool) {
            let flag = self.new_temp();
            self.ins(Instruction::icmp(
                flag.clone(),
                CmpPred::Ne,
                Type::I64,
                Value::from(raw_payload.clone()),
                Value::from("0"),
            ));
            flag
        } else {
            raw_payload
        };
        let ok_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::from(ok_ll.clone()),
            Value::from(ok_value.clone()),
            0,
        ));
        let err_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_payload0.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::from(err_ll.clone()),
            Value::from(err_value.clone()),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0.clone()),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload0.clone()),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll.clone()),
            Value::from(r1.clone()),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload0.clone()),
            2,
        ));
        r2
    }

    /// Convert one internal mixed scalar/`Str` result payload to the two
    /// `%T.CResultMixed` payload words (D359). A scalar side normalizes its
    /// `Bool` payload and zeroes the length word; a `Str` side transfers an
    /// owned buffer or clones a borrowed literal and returns the pointer and
    /// length words with the corresponding predecessor label.
    fn emit_mixed_result_c_fields(
        &mut self,
        side: &Ty,
        payload_ll: &str,
        payload_value: &str,
        merge_label: &str,
    ) -> Vec<(String, String, String)> {
        match side {
            Ty::Int | Ty::Bool => {
                let field = self.new_temp();
                self.ins(Instruction::extract_value(
                    field.clone(),
                    Type::from(payload_ll.to_string()),
                    Value::from(payload_value),
                    0,
                ));
                let word0 = if *side == Ty::Bool {
                    let extended = self.new_temp();
                    self.ins(Instruction::zext(
                        extended.clone(),
                        Type::I1,
                        Value::from(field),
                        Type::I64,
                    ));
                    extended
                } else {
                    field
                };
                self.ins(Instruction::br(merge_label.to_string()));
                vec![(word0, "0".to_string(), self.current_block.clone())]
            }
            Ty::Str => {
                let str_value = self.new_temp();
                self.ins(Instruction::extract_value(
                    str_value.clone(),
                    Type::from(payload_ll.to_string()),
                    Value::from(payload_value),
                    0,
                ));
                let ptr = self.new_temp();
                self.ins(Instruction::extract_value(
                    ptr.clone(),
                    Type::named("%T.Str"),
                    Value::from(str_value.clone()),
                    0,
                ));
                let len = self.new_temp();
                self.ins(Instruction::extract_value(
                    len.clone(),
                    Type::named("%T.Str"),
                    Value::from(str_value.clone()),
                    1,
                ));
                let owned = self.new_temp();
                self.ins(Instruction::extract_value(
                    owned.clone(),
                    Type::named("%T.Str"),
                    Value::from(str_value),
                    2,
                ));
                let owned_label = self.new_label("cabi_resmixed_owned");
                let clone_label = self.new_label("cabi_resmixed_clone");
                self.ins(Instruction::cond_br(
                    Value::from(owned),
                    owned_label.clone(),
                    clone_label.clone(),
                ));
                self.begin_block(&owned_label);
                let ptr_int = self.new_temp();
                self.ins(Instruction::ptrtoint(
                    ptr_int.clone(),
                    Value::from(ptr.clone()),
                    Type::I64,
                ));
                let owned_pred = self.current_block.clone();
                self.ins(Instruction::br(merge_label.to_string()));
                self.begin_block(&clone_label);
                let cloned = self.new_temp();
                self.ins(Instruction::call(
                    Some(cloned.clone()),
                    RetType::plain(Type::Ptr),
                    Value::global("@octo_str_clone"),
                    vec![
                        ir::CallArg::new(Type::Ptr, Value::from(ptr)),
                        ir::CallArg::new(Type::I64, Value::from(len.clone())),
                    ],
                ));
                let cloned_int = self.new_temp();
                self.ins(Instruction::ptrtoint(
                    cloned_int.clone(),
                    Value::from(cloned),
                    Type::I64,
                ));
                let clone_pred = self.current_block.clone();
                self.ins(Instruction::br(merge_label.to_string()));
                vec![
                    (ptr_int, len.clone(), owned_pred),
                    (cloned_int, len, clone_pred),
                ]
            }
            _ => unreachable!("resolver restricts mixed C ABI result payloads"),
        }
    }

    /// Convert an internal mixed scalar/`Str` `Result[T, E]` to the 24-byte
    /// C-ABI `%T.CResultMixed { i64, i64, i64 }` value (D359). Field 0 is the
    /// normalized tag (`0` Ok, `1` Err); only the active payload side is
    /// converted, so an inactive `Str` field is never transferred or cloned.
    fn emit_cabi_mixed_str_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI mixed result conversion requires a result type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_label = self.new_label("cabi_resmixed_ok");
        let err_label = self.new_label("cabi_resmixed_err");
        let merge_label = self.new_label("cabi_resmixed_merge");
        self.ins(Instruction::cond_br(
            Value::from(is_ok),
            ok_label.clone(),
            err_label.clone(),
        ));
        self.begin_block(&ok_label);
        let mut incoming = self.emit_mixed_result_c_fields(
            ok,
            &format!("%T.P_{key}_0"),
            &ok_payload,
            &merge_label,
        );
        self.begin_block(&err_label);
        incoming.extend(self.emit_mixed_result_c_fields(
            err,
            &format!("%T.P_{key}_1"),
            &err_payload,
            &merge_label,
        ));
        self.begin_block(&merge_label);
        let word0 = self.new_temp();
        self.ins(Instruction::phi(
            word0.clone(),
            Type::I64,
            incoming
                .iter()
                .map(|(first, _, from)| (Value::from(first.clone()), from.clone()))
                .collect(),
        ));
        let word1 = self.new_temp();
        self.ins(Instruction::phi(
            word1.clone(),
            Type::I64,
            incoming
                .iter()
                .map(|(_, second, from)| (Value::from(second.clone()), from.clone()))
                .collect(),
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CResultMixed"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(c0),
            Type::I64,
            Value::from(word0),
            1,
        ));
        let c2 = self.new_temp();
        self.ins(Instruction::insert_value(
            c2.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(c1),
            Type::I64,
            Value::from(word1),
            2,
        ));
        c2
    }

    /// Build one internal payload struct for a mixed result side from the two
    /// `%T.CResultMixed` payload words (D359). A scalar side normalizes
    /// `Bool` non-zero values and a `Str` side takes ownership of the buffer.
    fn emit_mixed_result_payload_from_c(
        &mut self,
        side: &Ty,
        payload_ll: &str,
        word0: &str,
        word1: &str,
    ) -> String {
        match side {
            Ty::Int => {
                let payload = self.new_temp();
                self.ins(Instruction::insert_value(
                    payload.clone(),
                    Type::from(payload_ll.to_string()),
                    Value::from("undef"),
                    Type::I64,
                    Value::from(word0),
                    0,
                ));
                payload
            }
            Ty::Bool => {
                let flag = self.new_temp();
                self.ins(Instruction::icmp(
                    flag.clone(),
                    CmpPred::Ne,
                    Type::I64,
                    Value::from(word0),
                    Value::from("0"),
                ));
                let payload = self.new_temp();
                self.ins(Instruction::insert_value(
                    payload.clone(),
                    Type::from(payload_ll.to_string()),
                    Value::from("undef"),
                    Type::I1,
                    Value::from(flag),
                    0,
                ));
                payload
            }
            Ty::Str => {
                let ptr = self.new_temp();
                self.ins(Instruction::inttoptr(
                    ptr.clone(),
                    Value::from(word0),
                    Type::Ptr,
                ));
                let s0 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s0.clone(),
                    Type::named("%T.Str"),
                    Value::from("undef"),
                    Type::Ptr,
                    Value::from(ptr),
                    0,
                ));
                let s1 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s1.clone(),
                    Type::named("%T.Str"),
                    Value::from(s0),
                    Type::I64,
                    Value::from(word1),
                    1,
                ));
                let s2 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s2.clone(),
                    Type::named("%T.Str"),
                    Value::from(s1),
                    Type::I1,
                    Value::from("true"),
                    2,
                ));
                let payload = self.new_temp();
                self.ins(Instruction::insert_value(
                    payload.clone(),
                    Type::from(payload_ll.to_string()),
                    Value::from("undef"),
                    Type::named("%T.Str"),
                    Value::from(s2),
                    0,
                ));
                payload
            }
            _ => unreachable!("resolver restricts mixed C ABI result payloads"),
        }
    }

    /// Build a deterministic zero payload struct for the inactive mixed
    /// result side (D359): `0`/`false` for scalar sides and an empty
    /// non-owned string for a `Str` side.
    fn emit_mixed_result_zero_payload(&mut self, side: &Ty, payload_ll: &str) -> String {
        match side {
            Ty::Int | Ty::Bool => {
                let (ty, value) = if *side == Ty::Bool {
                    (Type::I1, "false")
                } else {
                    (Type::I64, "0")
                };
                let payload = self.new_temp();
                self.ins(Instruction::insert_value(
                    payload.clone(),
                    Type::from(payload_ll.to_string()),
                    Value::from("undef"),
                    ty,
                    Value::from(value),
                    0,
                ));
                payload
            }
            Ty::Str => {
                let s0 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s0.clone(),
                    Type::named("%T.Str"),
                    Value::from("undef"),
                    Type::Ptr,
                    Value::from("null"),
                    0,
                ));
                let s1 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s1.clone(),
                    Type::named("%T.Str"),
                    Value::from(s0),
                    Type::I64,
                    Value::from("0"),
                    1,
                ));
                let s2 = self.new_temp();
                self.ins(Instruction::insert_value(
                    s2.clone(),
                    Type::named("%T.Str"),
                    Value::from(s1),
                    Type::I1,
                    Value::from("false"),
                    2,
                ));
                let payload = self.new_temp();
                self.ins(Instruction::insert_value(
                    payload.clone(),
                    Type::from(payload_ll.to_string()),
                    Value::from("undef"),
                    Type::named("%T.Str"),
                    Value::from(s2),
                    0,
                ));
                payload
            }
            _ => unreachable!("resolver restricts mixed C ABI result payloads"),
        }
    }

    /// Convert a C-ABI `%T.CResultMixed { i64, i64, i64 }` value to an
    /// internal mixed scalar/`Str` `Result[T, E]` (D359). Tag `0` is `Ok` and
    /// any non-zero tag is `Err`; only the active side consumes the payload
    /// words and the inactive side is a deterministic zero payload.
    fn emit_octo_mixed_str_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Result(ok, err) = ty else {
            unreachable!("C ABI mixed result conversion requires a result type");
        };
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(value),
            0,
        ));
        let raw_word0 = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_word0.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(value),
            1,
        ));
        let raw_word1 = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_word1.clone(),
            Type::named("%T.CResultMixed"),
            Value::from(value),
            2,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_label = self.new_label("octo_resmixed_ok");
        let err_label = self.new_label("octo_resmixed_err");
        let merge_label = self.new_label("octo_resmixed_merge");
        let ok_payload_ll = format!("%T.P_{key}_0");
        let err_payload_ll = format!("%T.P_{key}_1");
        self.ins(Instruction::cond_br(
            Value::from(is_ok),
            ok_label.clone(),
            err_label.clone(),
        ));
        self.begin_block(&ok_label);
        let ok_real =
            self.emit_mixed_result_payload_from_c(ok, &ok_payload_ll, &raw_word0, &raw_word1);
        let err_zero = self.emit_mixed_result_zero_payload(err, &err_payload_ll);
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&err_label);
        let ok_zero = self.emit_mixed_result_zero_payload(ok, &ok_payload_ll);
        let err_real =
            self.emit_mixed_result_payload_from_c(err, &err_payload_ll, &raw_word0, &raw_word1);
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let ok_payload = self.new_temp();
        self.ins(Instruction::phi(
            ok_payload.clone(),
            Type::from(ok_payload_ll.clone()),
            vec![
                (Value::from(ok_real), ok_label.clone()),
                (Value::from(ok_zero), err_label.clone()),
            ],
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::phi(
            err_payload.clone(),
            Type::from(err_payload_ll.clone()),
            vec![
                (Value::from(err_zero), ok_label),
                (Value::from(err_real), err_label),
            ],
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0),
            Type::from(ok_payload_ll),
            Value::from(ok_payload),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll.clone()),
            Value::from(r1),
            Type::from(err_payload_ll),
            Value::from(err_payload),
            2,
        ));
        r2
    }

    /// Convert an internal affine `Result[Str, Str]` to the C-ABI
    /// `%T.CResultStr { i64, %T.CStr }` value (D104). Tag 0 is `Ok` and tag 1
    /// is `Err`; the active variant transfers an owned string buffer or clones
    /// a non-owned one.
    fn emit_cabi_str_result_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            0,
        ));
        let ok_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            1,
        ));
        let err_payload = self.new_temp();
        self.ins(Instruction::extract_value(
            err_payload.clone(),
            Type::from(ll.clone()),
            Value::from(value),
            2,
        ));
        let ok_str = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_str.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload.clone()),
            0,
        ));
        let err_str = self.new_temp();
        self.ins(Instruction::extract_value(
            err_str.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload.clone()),
            0,
        ));
        let ok_ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_ptr.clone(),
            Type::named("%T.Str"),
            Value::from(ok_str.clone()),
            0,
        ));
        let ok_len = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_len.clone(),
            Type::named("%T.Str"),
            Value::from(ok_str.clone()),
            1,
        ));
        let ok_owned = self.new_temp();
        self.ins(Instruction::extract_value(
            ok_owned.clone(),
            Type::named("%T.Str"),
            Value::from(ok_str.clone()),
            2,
        ));
        let err_ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            err_ptr.clone(),
            Type::named("%T.Str"),
            Value::from(err_str.clone()),
            0,
        ));
        let err_len = self.new_temp();
        self.ins(Instruction::extract_value(
            err_len.clone(),
            Type::named("%T.Str"),
            Value::from(err_str.clone()),
            1,
        ));
        let err_owned = self.new_temp();
        self.ins(Instruction::extract_value(
            err_owned.clone(),
            Type::named("%T.Str"),
            Value::from(err_str.clone()),
            2,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(tag.clone()),
            Value::from("0"),
        ));
        let active_ptr = self.new_temp();
        self.ins(Instruction::select(
            active_ptr.clone(),
            Value::from(is_ok.clone()),
            Type::Ptr,
            Value::from(ok_ptr.clone()),
            Value::from(err_ptr.clone()),
        ));
        let active_len = self.new_temp();
        self.ins(Instruction::select(
            active_len.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from(ok_len.clone()),
            Value::from(err_len.clone()),
        ));
        let active_owned = self.new_temp();
        self.ins(Instruction::select(
            active_owned.clone(),
            Value::from(is_ok.clone()),
            Type::I1,
            Value::from(ok_owned.clone()),
            Value::from(err_owned.clone()),
        ));
        let owned_label = self.new_label("cabi_resstr_owned");
        let clone_label = self.new_label("cabi_resstr_clone");
        let merge_label = self.new_label("cabi_resstr_merge");
        self.ins(Instruction::cond_br(
            Value::from(active_owned.clone()),
            owned_label.clone(),
            clone_label.clone(),
        ));
        self.begin_block(&owned_label);
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&clone_label);
        let cloned = self.new_temp();
        self.ins(Instruction::call(
            Some(cloned.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_str_clone"),
            vec![
                ir::CallArg::new(Type::Ptr, Value::from(active_ptr.clone())),
                ir::CallArg::new(Type::I64, Value::from(active_len.clone())),
            ],
        ));
        self.ins(Instruction::br(merge_label.clone()));
        self.begin_block(&merge_label);
        let out_ptr = self.new_temp();
        self.ins(Instruction::phi(
            out_ptr.clone(),
            Type::Ptr,
            vec![
                (Value::from(active_ptr.clone()), (owned_label.clone())),
                (Value::from(cloned.clone()), (clone_label.clone())),
            ],
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let cstr0 = self.new_temp();
        self.ins(Instruction::insert_value(
            cstr0.clone(),
            Type::named("%T.CStr"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(out_ptr.clone()),
            0,
        ));
        let cstr1 = self.new_temp();
        self.ins(Instruction::insert_value(
            cstr1.clone(),
            Type::named("%T.CStr"),
            Value::from(cstr0.clone()),
            Type::I64,
            Value::from(active_len.clone()),
            1,
        ));
        let c0 = self.new_temp();
        self.ins(Instruction::insert_value(
            c0.clone(),
            Type::named("%T.CResultStr"),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let c1 = self.new_temp();
        self.ins(Instruction::insert_value(
            c1.clone(),
            Type::named("%T.CResultStr"),
            Value::from(c0.clone()),
            Type::named("%T.CStr"),
            Value::from(cstr1.clone()),
            1,
        ));
        c1
    }

    /// Convert a C-ABI `%T.CResultStr { i64, %T.CStr }` value to an internal
    /// affine octo `Result[Str, Str]` (D104). Tag 0 is `Ok` and any non-zero
    /// tag is `Err`; the active string buffer becomes owned and the inactive
    /// payload is an empty non-owned string.
    fn emit_octo_str_result_from_cabi(&mut self, ty: &Ty, value: &str) -> String {
        let ll = llvm_ty(ty);
        let key = ty_key(ty);
        let raw_tag = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_tag.clone(),
            Type::named("%T.CResultStr"),
            Value::from(value),
            0,
        ));
        let raw_cstr = self.new_temp();
        self.ins(Instruction::extract_value(
            raw_cstr.clone(),
            Type::named("%T.CResultStr"),
            Value::from(value),
            1,
        ));
        let ptr = self.new_temp();
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::named("%T.CStr"),
            Value::from(raw_cstr.clone()),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::named("%T.CStr"),
            Value::from(raw_cstr.clone()),
            1,
        ));
        let is_ok = self.new_temp();
        self.ins(Instruction::icmp(
            is_ok.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(raw_tag.clone()),
            Value::from("0"),
        ));
        let norm_tag = self.new_temp();
        self.ins(Instruction::select(
            norm_tag.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from("1"),
        ));
        let ok_ptr = self.new_temp();
        self.ins(Instruction::select(
            ok_ptr.clone(),
            Value::from(is_ok.clone()),
            Type::Ptr,
            Value::from(ptr.clone()),
            Value::from("null"),
        ));
        let ok_len = self.new_temp();
        self.ins(Instruction::select(
            ok_len.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from(len.clone()),
            Value::from("0"),
        ));
        let err_ptr = self.new_temp();
        self.ins(Instruction::select(
            err_ptr.clone(),
            Value::from(is_ok.clone()),
            Type::Ptr,
            Value::from("null"),
            Value::from(ptr.clone()),
        ));
        let err_len = self.new_temp();
        self.ins(Instruction::select(
            err_len.clone(),
            Value::from(is_ok.clone()),
            Type::I64,
            Value::from("0"),
            Value::from(len.clone()),
        ));
        let ok_owned = self.new_temp();
        self.ins(Instruction::select(
            ok_owned.clone(),
            Value::from(is_ok.clone()),
            Type::I1,
            Value::from("true"),
            Value::from("false"),
        ));
        let err_owned = self.new_temp();
        self.ins(Instruction::select(
            err_owned.clone(),
            Value::from(is_ok.clone()),
            Type::I1,
            Value::from("false"),
            Value::from("true"),
        ));
        let ok_s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_s0.clone(),
            Type::named("%T.Str"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(ok_ptr.clone()),
            0,
        ));
        let ok_s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_s1.clone(),
            Type::named("%T.Str"),
            Value::from(ok_s0.clone()),
            Type::I64,
            Value::from(ok_len.clone()),
            1,
        ));
        let ok_s2 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_s2.clone(),
            Type::named("%T.Str"),
            Value::from(ok_s1.clone()),
            Type::I1,
            Value::from(ok_owned.clone()),
            2,
        ));
        let err_s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_s0.clone(),
            Type::named("%T.Str"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(err_ptr.clone()),
            0,
        ));
        let err_s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_s1.clone(),
            Type::named("%T.Str"),
            Value::from(err_s0.clone()),
            Type::I64,
            Value::from(err_len.clone()),
            1,
        ));
        let err_s2 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_s2.clone(),
            Type::named("%T.Str"),
            Value::from(err_s1.clone()),
            Type::I1,
            Value::from(err_owned.clone()),
            2,
        ));
        let ok_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            ok_payload0.clone(),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from("undef"),
            Type::named("%T.Str"),
            Value::from(ok_s2.clone()),
            0,
        ));
        let err_payload0 = self.new_temp();
        self.ins(Instruction::insert_value(
            err_payload0.clone(),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from("undef"),
            Type::named("%T.Str"),
            Value::from(err_s2.clone()),
            0,
        ));
        let r0 = self.new_temp();
        self.ins(Instruction::insert_value(
            r0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(norm_tag.clone()),
            0,
        ));
        let r1 = self.new_temp();
        self.ins(Instruction::insert_value(
            r1.clone(),
            Type::from(ll.clone()),
            Value::from(r0.clone()),
            Type::from(format!("%T.P_{}_0", key)),
            Value::from(ok_payload0.clone()),
            1,
        ));
        let r2 = self.new_temp();
        self.ins(Instruction::insert_value(
            r2.clone(),
            Type::from(ll.clone()),
            Value::from(r1.clone()),
            Type::from(format!("%T.P_{}_1", key)),
            Value::from(err_payload0.clone()),
            2,
        ));
        r2
    }

    fn emit_export_wrapper_c(&mut self, function: &mir::Function) {
        let native_large_ret = self.target == Target::Native
            && cabi_large_value_llvm(&function.ret_ty, self.defs).is_some();
        let mut params: Vec<Param> = Vec::new();
        if native_large_ret {
            let ret_cabi = Type::from(cabi_large_value_llvm(&function.ret_ty, self.defs).unwrap());
            params.push(Param::sret(ret_cabi).with_name("%sret"));
        }
        let param_tys: Vec<&Ty> = function
            .params
            .iter()
            .map(|&local_id| &function.locals[local_id as usize].ty)
            .collect();
        let byval = c_abi_native_byval_params(&param_tys, self.defs, self.target, native_large_ret);
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            let base = c_abi_llvm_param_ty(ty, self.defs);
            let param = if byval[index] {
                Param::byval(base).with_name(format!("%arg{index}"))
            } else if *ty == Ty::Bool {
                Param::named(base, format!("%arg{index}")).zeroext()
            } else {
                Param::named(base, format!("%arg{index}"))
            };
            params.push(param);
        }
        let ret_decl = if native_large_ret {
            RetType::plain(Type::Void)
        } else {
            match &function.ret_ty {
                Ty::None => RetType::plain(Type::Void),
                Ty::Int => RetType::plain(Type::I64),
                Ty::Bool => RetType::zeroext_i1(),
                Ty::Str => RetType::plain(Type::named("%T.CStr")),
                Ty::List(_) => RetType::plain(Type::named("%T.CList")),
                Ty::Option(_) => {
                    RetType::plain(Type::from(cabi_option_llvm(&function.ret_ty, self.defs)))
                }
                Ty::Result(_, _) => {
                    RetType::plain(Type::from(cabi_result_llvm(&function.ret_ty, self.defs)))
                }
                Ty::Enum(_) if is_c_abi_affine_user_enum_type(&function.ret_ty, self.defs) => {
                    RetType::plain(Type::named(cabi_affine_user_enum_llvm(
                        &function.ret_ty,
                        self.defs,
                    )))
                }
                Ty::Enum(_) => RetType::plain(Type::named(cabi_scalar_user_enum_llvm(
                    &function.ret_ty,
                    self.defs,
                ))),
                Ty::Tuple(_) => {
                    let cabi = if is_c_abi_affine_tuple_type(&function.ret_ty, self.defs) {
                        cabi_affine_tuple_llvm(&function.ret_ty, self.defs)
                    } else {
                        cabi_scalar_tuple_llvm(&function.ret_ty, self.defs)
                    };
                    RetType::plain(Type::named(cabi))
                }
                Ty::Struct(_) => RetType::plain(Type::named(
                    if is_c_abi_affine_struct_type(&function.ret_ty, self.defs) {
                        cabi_affine_struct_llvm(&function.ret_ty)
                    } else {
                        cabi_scalar_struct_llvm(&function.ret_ty)
                    },
                )),
                Ty::Vector(..) => {
                    RetType::plain(Type::named(cabi_scalar_vector_llvm(&function.ret_ty)))
                }
                _ => unreachable!("resolver restricts export return types"),
            }
        };
        let mut header = ir::Function::new(format!("@{}", function.name), ret_decl);
        header.params = params;
        if self.target == Target::Wasm32 {
            header
                .attrs
                .push(ir::FunctionAttr::WasmExportName(function.name.clone()));
        }
        self.begin_block("entry");
        let mut call_args = Vec::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            match ty {
                Ty::Int => call_args.push(ir::CallArg::new(Type::I64, format!("%arg{index}"))),
                Ty::Bool => call_args.push(ir::CallArg::new(Type::I1, format!("%arg{index}"))),
                Ty::Str => {
                    // Borrowed view from the Rust caller: non-owned octo
                    // `Str`, so octo's drop helper does not free it. Stack
                    // spill arguments arrive as `byval` pointers (D393).
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::named("%T.CStr"),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let ptr = self.new_temp();
                    self.ins(Instruction::extract_value(
                        ptr.clone(),
                        Type::named("%T.CStr"),
                        Value::from(raw.clone()),
                        0,
                    ));
                    let len = self.new_temp();
                    self.ins(Instruction::extract_value(
                        len.clone(),
                        Type::named("%T.CStr"),
                        Value::from(raw),
                        1,
                    ));
                    let v0 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        v0.clone(),
                        Type::named("%T.Str"),
                        Value::from("undef"),
                        Type::Ptr,
                        Value::from(ptr.clone()),
                        0,
                    ));
                    let v1 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        v1.clone(),
                        Type::named("%T.Str"),
                        Value::from(v0.clone()),
                        Type::I64,
                        Value::from(len.clone()),
                        1,
                    ));
                    let v2 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        v2.clone(),
                        Type::named("%T.Str"),
                        Value::from(v1.clone()),
                        Type::I1,
                        Value::from("false"),
                        2,
                    ));
                    call_args.push(ir::CallArg::new(Type::named("%T.Str"), v2));
                }
                Ty::List(_) => {
                    // Ownership of the C-ABI list transfers to octo (D036):
                    // build an ordinary owning octo list from the view so
                    // octo drops and frees it at normal scope exit. For
                    // `List[Str]`, each CStr buffer transfers into an owning
                    // internal element and the C element array is released.
                    let list_ll = llvm_ty(ty);
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::named("%T.CList"),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_octo_list_from_cabi(ty, &raw);
                    call_args.push(ir::CallArg::new(Type::from(list_ll), value));
                }
                Ty::Option(_) => {
                    let option_ll = llvm_ty(ty);
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        let cabi_ty = cabi_option_llvm(ty, self.defs);
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::from(cabi_ty),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_octo_option_from_cabi(ty, &raw);
                    call_args.push(ir::CallArg::new(Type::from(option_ll), value));
                }
                Ty::Result(_, _) => {
                    let result_ll = llvm_ty(ty);
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        let cabi_ty = cabi_result_llvm(ty, self.defs);
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::from(cabi_ty),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_octo_result_from_cabi(ty, &raw);
                    call_args.push(ir::CallArg::new(Type::from(result_ll), value));
                }
                Ty::Enum(_) if is_c_abi_affine_user_enum_type(ty, self.defs) => {
                    let enum_ll = llvm_ty(ty);
                    let cabi = cabi_affine_user_enum_llvm(ty, self.defs);
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::named(cabi.clone()),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_octo_affine_user_enum_from_cabi(ty, &raw);
                    call_args.push(ir::CallArg::new(Type::from(enum_ll), value));
                }
                Ty::Enum(_) => {
                    let enum_ll = llvm_ty(ty);
                    let cabi = cabi_scalar_user_enum_llvm(ty, self.defs);
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::from(cabi.clone()),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_octo_scalar_user_enum_from_cabi(ty, &raw);
                    call_args.push(ir::CallArg::new(Type::from(enum_ll), value));
                }
                Ty::Tuple(_) => {
                    let tuple_ll = llvm_ty(ty);
                    let is_affine = is_c_abi_affine_tuple_type(ty, self.defs);
                    let cabi = if is_affine {
                        cabi_affine_tuple_llvm(ty, self.defs)
                    } else {
                        cabi_scalar_tuple_llvm(ty, self.defs)
                    };
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::named(cabi),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = if is_affine {
                        self.emit_octo_affine_tuple_from_cabi(ty, &raw)
                    } else {
                        self.emit_octo_scalar_tuple_from_cabi(ty, &raw)
                    };
                    call_args.push(ir::CallArg::new(Type::from(tuple_ll), value));
                }
                Ty::Vector(..) => {
                    let vec_ll = llvm_ty(ty);
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::named(cabi_scalar_vector_llvm(ty)),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = self.emit_octo_scalar_vector_from_cabi(ty, &raw);
                    call_args.push(ir::CallArg::new(Type::from(vec_ll), value));
                }
                Ty::Struct(_) => {
                    let struct_ll = llvm_ty(ty);
                    let is_affine = is_c_abi_affine_struct_type(ty, self.defs);
                    let cabi = if is_affine {
                        cabi_affine_struct_llvm(ty)
                    } else {
                        cabi_scalar_struct_llvm(ty)
                    };
                    let raw = if byval[index] {
                        let loaded = self.new_temp();
                        self.ins(Instruction::load(
                            loaded.clone(),
                            Type::named(cabi),
                            Value::from(format!("%arg{}", index)),
                        ));
                        loaded
                    } else {
                        format!("%arg{index}")
                    };
                    let value = if is_affine {
                        self.emit_octo_affine_struct_from_cabi(ty, &raw)
                    } else {
                        self.emit_octo_scalar_struct_from_cabi(ty, &raw)
                    };
                    call_args.push(ir::CallArg::new(Type::from(struct_ll), value));
                }
                _ => unreachable!("resolver restricts export parameter types"),
            }
        }
        match &function.ret_ty {
            Ty::None => {
                self.ins(Instruction::call(
                    None,
                    RetType::plain(Type::Void),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                self.ins(Instruction::ret(Type::Void, None));
            }
            Ty::Int => {
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::I64),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                self.ins(Instruction::ret(
                    Type::I64,
                    Some(Value::from(result.clone())),
                ));
            }
            Ty::Bool => {
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::zeroext_i1(),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                self.ins(Instruction::ret(
                    Type::I1,
                    Some(Value::from(result.clone())),
                ));
            }
            Ty::Str => {
                // Exported `Str` returns are always caller-owned and allocated
                // through the octo runtime, so the Rust host frees them with
                // `octo_free` uniformly (literals are cloned first).
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::named("%T.Str")),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                let ptr = self.new_temp();
                self.ins(Instruction::extract_value(
                    ptr.clone(),
                    Type::named("%T.Str"),
                    Value::from(result.clone()),
                    0,
                ));
                let len = self.new_temp();
                self.ins(Instruction::extract_value(
                    len.clone(),
                    Type::named("%T.Str"),
                    Value::from(result.clone()),
                    1,
                ));
                let owned = self.new_temp();
                self.ins(Instruction::extract_value(
                    owned.clone(),
                    Type::named("%T.Str"),
                    Value::from(result.clone()),
                    2,
                ));
                let owned_label = self.new_label("export_owned");
                let clone_label = self.new_label("export_clone");
                let done_label = self.new_label("export_done");
                self.ins(Instruction::cond_br(
                    Value::from(owned.clone()),
                    owned_label.clone(),
                    clone_label.clone(),
                ));
                self.begin_block(&owned_label);
                self.ins(Instruction::br(done_label.clone()));
                self.begin_block(&clone_label);
                let cloned = self.new_temp();
                self.ins(Instruction::call(
                    Some(cloned.clone()),
                    RetType::plain(Type::Ptr),
                    Value::global("@octo_str_clone"),
                    vec![
                        ir::CallArg::new(Type::Ptr, Value::from(ptr.clone())),
                        ir::CallArg::new(Type::I64, Value::from(len.clone())),
                    ],
                ));
                self.ins(Instruction::br(done_label.clone()));
                self.begin_block(&done_label);
                let out_ptr = self.new_temp();
                self.ins(Instruction::phi(
                    out_ptr.clone(),
                    Type::Ptr,
                    vec![
                        (Value::from(ptr.clone()), (owned_label.clone())),
                        (Value::from(cloned.clone()), (clone_label.clone())),
                    ],
                ));
                let v0 = self.new_temp();
                self.ins(Instruction::insert_value(
                    v0.clone(),
                    Type::named("%T.CStr"),
                    Value::from("undef"),
                    Type::Ptr,
                    Value::from(out_ptr.clone()),
                    0,
                ));
                let v1 = self.new_temp();
                self.ins(Instruction::insert_value(
                    v1.clone(),
                    Type::named("%T.CStr"),
                    Value::from(v0.clone()),
                    Type::I64,
                    Value::from(len.clone()),
                    1,
                ));
                self.ins(Instruction::ret(
                    Type::named("%T.CStr"),
                    Some(Value::from(v1.clone())),
                ));
            }
            Ty::List(_) => {
                // Octo lists are always owning heap buffers, so an exported
                // list return is already caller-owned (D036). `List[Str]`
                // converts to owned CStr elements and releases the internal
                // element array (D095).
                let list_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::from(list_ll)),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                let converted = self.emit_cabi_list_from_octo(&function.ret_ty, &result);
                self.ins(Instruction::ret(
                    Type::named("%T.CList"),
                    Some(Value::from(converted.clone())),
                ));
            }
            Ty::Option(_) => {
                let option_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::from(option_ll)),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                let converted = self.emit_cabi_option_from_octo(&function.ret_ty, &result);
                if native_large_ret {
                    let cabi_ret = cabi_option_llvm(&function.ret_ty, self.defs);
                    self.ins(Instruction::store(
                        Type::from(cabi_ret),
                        Value::from(converted.clone()),
                        Value::from("%sret"),
                    ));
                    self.ins(Instruction::ret(Type::Void, None));
                } else {
                    let cabi_ret = cabi_option_llvm(&function.ret_ty, self.defs);
                    self.ins(Instruction::ret(
                        Type::from(cabi_ret),
                        Some(Value::from(converted.clone())),
                    ));
                }
            }
            Ty::Result(_, _) => {
                let result_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::from(result_ll)),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                let converted = self.emit_cabi_result_from_octo(&function.ret_ty, &result);
                let cabi_ret = cabi_result_llvm(&function.ret_ty, self.defs);
                if native_large_ret {
                    self.ins(Instruction::store(
                        Type::from(cabi_ret),
                        Value::from(converted.clone()),
                        Value::from("%sret"),
                    ));
                    self.ins(Instruction::ret(Type::Void, None));
                } else {
                    self.ins(Instruction::ret(
                        Type::from(cabi_ret),
                        Some(Value::from(converted.clone())),
                    ));
                }
            }
            Ty::Enum(_) => {
                let enum_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::from(enum_ll)),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                if is_c_abi_affine_user_enum_type(&function.ret_ty, self.defs) {
                    let converted =
                        self.emit_cabi_affine_user_enum_from_octo(&function.ret_ty, &result);
                    let cabi = Type::named(cabi_affine_user_enum_llvm(&function.ret_ty, self.defs));
                    if native_large_ret {
                        self.ins(Instruction::store(
                            cabi,
                            Value::from(converted.clone()),
                            Value::from("%sret"),
                        ));
                        self.ins(Instruction::ret(Type::Void, None));
                    } else {
                        self.ins(Instruction::ret(cabi, Some(Value::from(converted.clone()))));
                    }
                } else {
                    let converted =
                        self.emit_cabi_scalar_user_enum_from_octo(&function.ret_ty, &result);
                    let cabi = Type::named(cabi_scalar_user_enum_llvm(&function.ret_ty, self.defs));
                    if native_large_ret {
                        self.ins(Instruction::store(
                            cabi,
                            Value::from(converted.clone()),
                            Value::from("%sret"),
                        ));
                        self.ins(Instruction::ret(Type::Void, None));
                    } else {
                        self.ins(Instruction::ret(cabi, Some(Value::from(converted.clone()))));
                    }
                }
            }
            Ty::Tuple(_) => {
                let tuple_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::from(tuple_ll)),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                let is_affine = is_c_abi_affine_tuple_type(&function.ret_ty, self.defs);
                let converted = if is_affine {
                    self.emit_cabi_affine_tuple_from_octo(&function.ret_ty, &result)
                } else {
                    self.emit_cabi_scalar_tuple_from_octo(&function.ret_ty, &result)
                };
                let cabi = if is_affine {
                    cabi_affine_tuple_llvm(&function.ret_ty, self.defs)
                } else {
                    cabi_scalar_tuple_llvm(&function.ret_ty, self.defs)
                };
                if native_large_ret {
                    self.ins(Instruction::store(
                        Type::named(cabi),
                        Value::from(converted.clone()),
                        Value::from("%sret"),
                    ));
                    self.ins(Instruction::ret(Type::Void, None));
                } else {
                    self.ins(Instruction::ret(
                        Type::named(cabi),
                        Some(Value::from(converted.clone())),
                    ));
                }
            }
            Ty::Vector(..) => {
                let vec_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::from(vec_ll)),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                let converted = self.emit_cabi_scalar_vector_from_octo(&function.ret_ty, &result);
                let cabi = cabi_scalar_vector_llvm(&function.ret_ty);
                if native_large_ret {
                    self.ins(Instruction::store(
                        Type::named(cabi),
                        Value::from(converted.clone()),
                        Value::from("%sret"),
                    ));
                    self.ins(Instruction::ret(Type::Void, None));
                } else {
                    self.ins(Instruction::ret(
                        Type::named(cabi),
                        Some(Value::from(converted.clone())),
                    ));
                }
            }
            Ty::Struct(_) => {
                let struct_ll = llvm_ty(&function.ret_ty);
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::from(struct_ll)),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                let is_affine = is_c_abi_affine_struct_type(&function.ret_ty, self.defs);
                let converted = if is_affine {
                    self.emit_cabi_affine_struct_from_octo(&function.ret_ty, &result)
                } else {
                    self.emit_cabi_scalar_struct_from_octo(&function.ret_ty, &result)
                };
                let cabi = if is_affine {
                    cabi_affine_struct_llvm(&function.ret_ty)
                } else {
                    cabi_scalar_struct_llvm(&function.ret_ty)
                };
                if native_large_ret {
                    self.ins(Instruction::store(
                        Type::named(cabi),
                        Value::from(converted.clone()),
                        Value::from("%sret"),
                    ));
                    self.ins(Instruction::ret(Type::Void, None));
                } else {
                    self.ins(Instruction::ret(
                        Type::named(cabi),
                        Some(Value::from(converted.clone())),
                    ));
                }
            }
            _ => unreachable!("resolver restricts export return types"),
        }
        self.finish_function(header);
    }
    fn emit_export_wrapper_rust(&mut self, function: &mir::Function) {
        let mut params: Vec<Param> = Vec::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            match ty {
                Ty::Int => params.push(Param::named(Type::I64, format!("%arg{index}"))),
                Ty::Bool => params.push(Param::named(Type::I1, format!("%arg{index}")).zeroext()),
                Ty::Str => {
                    // Rust `&str` lowers to two arguments (ptr, len).
                    params.push(Param::named(Type::Ptr, format!("%argp{index}")));
                    params.push(Param::named(Type::I64, format!("%argl{index}")));
                }
                _ => unreachable!("resolver restricts Rust ABI export parameter types"),
            }
        }
        let ret_decl = match &function.ret_ty {
            Ty::None => RetType::plain(Type::Void),
            Ty::Int => RetType::plain(Type::I64),
            Ty::Bool => RetType::zeroext_i1(),
            _ => unreachable!("resolver restricts Rust ABI export return types"),
        };
        let mut header = ir::Function::new(format!("@{}", function.name), ret_decl);
        header.params = params;
        self.begin_block("entry");
        let mut call_args = Vec::new();
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            match ty {
                Ty::Int => call_args.push(ir::CallArg::new(Type::I64, format!("%arg{index}"))),
                Ty::Bool => call_args.push(ir::CallArg::new(Type::I1, format!("%arg{index}"))),
                Ty::Str => {
                    // Borrowed `&str` becomes a non-owned octo `Str`.
                    let v0 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        v0.clone(),
                        Type::named("%T.Str"),
                        Value::from("undef"),
                        Type::Ptr,
                        Value::from(format!("%argp{}", index)),
                        0,
                    ));
                    let v1 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        v1.clone(),
                        Type::named("%T.Str"),
                        Value::from(v0.clone()),
                        Type::I64,
                        Value::from(format!("%argl{}", index)),
                        1,
                    ));
                    let v2 = self.new_temp();
                    self.ins(Instruction::insert_value(
                        v2.clone(),
                        Type::named("%T.Str"),
                        Value::from(v1.clone()),
                        Type::I1,
                        Value::from("false"),
                        2,
                    ));
                    call_args.push(ir::CallArg::new(Type::named("%T.Str"), v2));
                }
                _ => unreachable!("resolver restricts Rust ABI export parameter types"),
            }
        }
        match &function.ret_ty {
            Ty::None => {
                self.ins(Instruction::call(
                    None,
                    RetType::plain(Type::Void),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                self.ins(Instruction::ret(Type::Void, None));
            }
            Ty::Int => {
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::plain(Type::I64),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                self.ins(Instruction::ret(
                    Type::I64,
                    Some(Value::from(result.clone())),
                ));
            }
            Ty::Bool => {
                let result = self.new_temp();
                self.ins(Instruction::call(
                    Some(result.clone()),
                    RetType::zeroext_i1(),
                    Value::global(format!("@{}", function.symbol)),
                    call_args,
                ));
                self.ins(Instruction::ret(
                    Type::I1,
                    Some(Value::from(result.clone())),
                ));
            }
            _ => unreachable!("resolver restricts Rust ABI export return types"),
        }
        self.finish_function(header);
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
                if let Place::Lane {
                    base,
                    base_ty,
                    index,
                    elem_ty,
                    lanes,
                    span,
                } = place
                {
                    let (base_ptr, old_vec, index_32) =
                        self.emit_lane_context(base, base_ty, index, *lanes, *span, function);
                    self.emit_lane_store_updated(
                        &base_ptr,
                        base_ty,
                        &old_vec,
                        &index_32,
                        elem_ty,
                        *lanes,
                        &new_val.value,
                    );
                    return false;
                }
                let ptr = self.emit_place_ptr(place, function);
                if !self.defs.is_copy(ty) {
                    let ll = llvm_ty(ty);
                    let old = self.new_temp();
                    self.ins(Instruction::load(
                        old.clone(),
                        Type::from(ll.clone()),
                        Value::from(ptr.clone()),
                    ));
                    self.emit_value_drop(ty, &old);
                }
                let ll = llvm_ty(ty);
                self.ins(Instruction::store(
                    Type::from(ll.clone()),
                    Value::from(new_val.value.clone()),
                    Value::from(ptr.clone()),
                ));
                false
            }
            Stmt::Destructure { value, ty, targets } => {
                self.emit_destructure(value, ty, targets, function);
                false
            }
            Stmt::Swap { left, right, ty } => {
                if matches!(left, Place::Lane { .. }) || matches!(right, Place::Lane { .. }) {
                    let left_val = self.emit_place(left, function);
                    let right_val = self.emit_place(right, function);
                    self.emit_store_place(left, &right_val, function);
                    self.emit_store_place(right, &left_val, function);
                    return false;
                }
                let left_ptr = self.emit_place_ptr(left, function);
                let right_ptr = self.emit_place_ptr(right, function);
                let ll = llvm_ty(ty);
                let left_val = self.new_temp();
                self.ins(Instruction::load(
                    left_val.clone(),
                    Type::from(ll.clone()),
                    Value::from(left_ptr.clone()),
                ));
                let right_val = self.new_temp();
                self.ins(Instruction::load(
                    right_val.clone(),
                    Type::from(ll.clone()),
                    Value::from(right_ptr.clone()),
                ));
                self.ins(Instruction::store(
                    Type::from(ll.clone()),
                    Value::from(right_val.clone()),
                    Value::from(left_ptr.clone()),
                ));
                self.ins(Instruction::store(
                    Type::from(ll.clone()),
                    Value::from(left_val.clone()),
                    Value::from(right_ptr.clone()),
                ));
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
                if let Place::Lane {
                    base,
                    base_ty,
                    index,
                    elem_ty,
                    lanes,
                    span: lane_span,
                } = place
                {
                    let (base_ptr, old_vec, index_32) =
                        self.emit_lane_context(base, base_ty, index, *lanes, *lane_span, function);
                    let old_lane = self.new_temp();
                    self.ins(Instruction::extract_element_dynamic(
                        old_lane.clone(),
                        vector_ir_type(elem_ty, *lanes),
                        Value::from(old_vec.clone()),
                        Value::from(index_32.clone()),
                    ));
                    let old_val = Val {
                        ty: ty.clone(),
                        value: old_lane,
                    };
                    let new_val = self.emit_binary_vals(*op, &old_val, &rhs, *span, ty);
                    self.emit_lane_store_updated(
                        &base_ptr,
                        base_ty,
                        &old_vec,
                        &index_32,
                        elem_ty,
                        *lanes,
                        &new_val.value,
                    );
                    return false;
                }
                let ptr = self.emit_place_ptr(place, function);
                let ll = llvm_ty(ty);
                let old = self.new_temp();
                self.ins(Instruction::load(
                    old.clone(),
                    Type::from(ll.clone()),
                    Value::from(ptr.clone()),
                ));
                let old_val = Val {
                    ty: ty.clone(),
                    value: old.clone(),
                };
                let new_val = self.emit_binary_vals(*op, &old_val, &rhs, *span, ty);
                if !self.defs.is_copy(ty) {
                    self.emit_value_drop(ty, &old);
                }
                self.ins(Instruction::store(
                    Type::from(ll.clone()),
                    Value::from(new_val.value.clone()),
                    Value::from(ptr.clone()),
                ));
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
                    self.ins(Instruction::ret(
                        Type::from(ll.clone()),
                        Some(Value::from(val.value.clone())),
                    ));
                } else {
                    self.ins(Instruction::ret(Type::Void, None));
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
                self.ins(Instruction::cond_br(
                    Value::from(cond_val.value.clone()),
                    then_label.clone(),
                    else_label.clone(),
                ));
                self.begin_block(&then_label);
                let then_terminated = self.emit_stmts(then_body, function);
                if !then_terminated {
                    self.ins(Instruction::br(merge_label.clone()));
                }
                self.begin_block(&else_label);
                let else_terminated = self.emit_stmts(else_body, function);
                if !else_terminated {
                    self.ins(Instruction::br(merge_label.clone()));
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
                self.ins(Instruction::br(start_label.clone()));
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
                    self.ins(Instruction::br(start_label.clone()));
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
                self.ins(Instruction::store(
                    Type::from(var_ll.clone()),
                    Value::from(start_val.value.clone()),
                    Value::from(format!("%l{}", var)),
                ));
                self.ins(Instruction::store(
                    Type::I64,
                    Value::from(start_val.value.clone()),
                    Value::from(format!("%fl{}", loop_id)),
                ));
                let cond_label = self.new_label("for_cond");
                let body_label = self.new_label("for_body");
                let step_label = self.new_label("for_step");
                let end_label = self.new_label("for_end");
                self.ins(Instruction::br(cond_label.clone()));
                self.begin_block(&cond_label);
                let current = self.new_temp();
                self.ins(Instruction::load(
                    current.clone(),
                    Type::I64,
                    Value::from(format!("%fl{}", loop_id)),
                ));
                let keep = self.new_temp();
                self.ins(Instruction::icmp(
                    keep.clone(),
                    CmpPred::Slt,
                    Type::I64,
                    Value::from(current.clone()),
                    Value::from(end_val.value.clone()),
                ));
                self.ins(Instruction::cond_br(
                    Value::from(keep.clone()),
                    body_label.clone(),
                    end_label.clone(),
                ));
                self.begin_block(&body_label);
                self.ins(Instruction::store(
                    Type::from(var_ll.clone()),
                    Value::from(current.clone()),
                    Value::from(format!("%l{}", var)),
                ));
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
                    self.ins(Instruction::br(step_label.clone()));
                }
                self.begin_block(&step_label);
                let old = self.new_temp();
                self.ins(Instruction::load(
                    old.clone(),
                    Type::I64,
                    Value::from(format!("%fl{}", loop_id)),
                ));
                let next = self.new_temp();
                self.ins(Instruction::binary(
                    next.clone(),
                    BinaryOp::Add,
                    Type::I64,
                    Value::from(old.clone()),
                    Value::from("1"),
                ));
                self.ins(Instruction::store(
                    Type::I64,
                    Value::from(next.clone()),
                    Value::from(format!("%fl{}", loop_id)),
                ));
                self.ins(Instruction::br(cond_label.clone()));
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
                self.ins(Instruction::extract_value(
                    ptr.clone(),
                    Type::from(list_ll.clone()),
                    Value::from(list_val.value.clone()),
                    0,
                ));
                let len = self.new_temp();
                self.ins(Instruction::extract_value(
                    len.clone(),
                    Type::from(list_ll.clone()),
                    Value::from(list_val.value.clone()),
                    1,
                ));
                self.ins(Instruction::store(
                    Type::I64,
                    Value::from("0"),
                    Value::from(format!("%fl{}", loop_id)),
                ));
                let cond_label = self.new_label("forl_cond");
                let body_label = self.new_label("forl_body");
                let step_label = self.new_label("forl_step");
                let end_label = self.new_label("forl_end");
                self.ins(Instruction::br(cond_label.clone()));
                self.begin_block(&cond_label);
                let current = self.new_temp();
                self.ins(Instruction::load(
                    current.clone(),
                    Type::I64,
                    Value::from(format!("%fl{}", loop_id)),
                ));
                let keep = self.new_temp();
                self.ins(Instruction::icmp(
                    keep.clone(),
                    CmpPred::Slt,
                    Type::I64,
                    Value::from(current.clone()),
                    Value::from(len.clone()),
                ));
                self.ins(Instruction::cond_br(
                    Value::from(keep.clone()),
                    body_label.clone(),
                    end_label.clone(),
                ));
                self.begin_block(&body_label);
                let elem_ll = llvm_ty(elem_ty);
                let ep = self.new_temp();
                self.ins(Instruction::gep(
                    ep.clone(),
                    Type::from(elem_ll.clone()),
                    Value::from(ptr.clone()),
                    vec![(Type::I64, Value::from(current.clone()))],
                ));
                let elem = self.new_temp();
                self.ins(Instruction::load(
                    elem.clone(),
                    Type::from(elem_ll.clone()),
                    Value::from(ep.clone()),
                ));
                let var_ll = llvm_ty(&function.locals[*var as usize].ty);
                self.ins(Instruction::store(
                    Type::from(var_ll.clone()),
                    Value::from(elem.clone()),
                    Value::from(format!("%l{}", var)),
                ));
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
                    self.ins(Instruction::br(step_label.clone()));
                }
                self.begin_block(&step_label);
                let old = self.new_temp();
                self.ins(Instruction::load(
                    old.clone(),
                    Type::I64,
                    Value::from(format!("%fl{}", loop_id)),
                ));
                let next = self.new_temp();
                self.ins(Instruction::binary(
                    next.clone(),
                    BinaryOp::Add,
                    Type::I64,
                    Value::from(old.clone()),
                    Value::from("1"),
                ));
                self.ins(Instruction::store(
                    Type::I64,
                    Value::from(next.clone()),
                    Value::from(format!("%fl{}", loop_id)),
                ));
                self.ins(Instruction::br(cond_label.clone()));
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
                self.ins(Instruction::br(target.clone()));
                true
            }
            Stmt::Continue(_) => {
                let target = self
                    .loop_targets()
                    .map(|t| t.continue_label.clone())
                    .expect("resolver guarantees continue inside a loop");
                self.ins(Instruction::br(target.clone()));
                true
            }
            Stmt::Check(check) => {
                let cond = self.emit_operand(&check.cond, function);
                let ok_label = self.new_label("check_ok");
                let fail_label = self.new_label("check_fail");
                self.ins(Instruction::cond_br(
                    Value::from(cond.value.clone()),
                    ok_label.clone(),
                    fail_label.clone(),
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
                self.ins(Instruction::call(
                    None,
                    RetType::plain(Type::Void),
                    Value::global("@octo_abort"),
                    vec![
                        ir::CallArg::new(Type::Ptr, Value::from(format!("@.trap.{}", index))),
                        ir::CallArg::new(Type::I64, Value::from(len.clone())),
                    ],
                ));
                self.ins(Instruction::Unreachable);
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

    fn emit_destructure(
        &mut self,
        value: &RValue,
        ty: &Ty,
        targets: &[hir::DestructureTarget],
        function: &mir::Function,
    ) {
        let root = self
            .emit_rvalue(value, function)
            .expect("destructure RHS produces a value");
        for target in targets {
            let mut current_ty = ty.clone();
            let mut current_val = root.value.clone();
            for &index in &target.path {
                let Ty::Tuple(elems) = &current_ty else {
                    unreachable!("resolver validates tuple destructure paths");
                };
                let elem_ty = elems
                    .get(index)
                    .cloned()
                    .expect("resolver validates tuple destructure indices");
                let ll = llvm_ty(&current_ty);
                let next = self.new_temp();
                self.ins(Instruction::extract_value(
                    next.clone(),
                    Type::from(ll.clone()),
                    Value::from(current_val),
                    index as u32,
                ));
                current_val = next;
                current_ty = elem_ty;
            }
            match target.local {
                Some(local_id) => {
                    let local = function.locals[local_id as usize].clone();
                    let ll = llvm_ty(&local.ty);
                    self.ins(Instruction::store(
                        Type::from(ll.clone()),
                        Value::from(current_val),
                        Value::from(format!("%l{local_id}")),
                    ));
                    if !self.defs.is_copy(&local.ty) {
                        self.ins(Instruction::store(
                            Type::I1,
                            Value::from("true"),
                            Value::from(format!("%d{local_id}")),
                        ));
                    }
                }
                None => self.emit_value_drop(&current_ty, &current_val),
            }
        }
    }

    fn emit_assign(&mut self, local_id: LocalId, rv: &RValue, function: &mir::Function) {
        let local = function.locals[local_id as usize].clone();
        let value = self
            .emit_rvalue(rv, function)
            .expect("assignment RHS produces a value");
        let borrow_view = matches!(rv, RValue::Field { .. } | RValue::Index { .. });
        let ll = llvm_ty(&local.ty);
        if local.kind.is_ref() {
            let ptr = self.new_temp();
            self.ins(Instruction::load(
                ptr.clone(),
                Type::Ptr,
                Value::from(format!("%l{}", local_id)),
            ));
            if !self.defs.is_copy(&local.ty) {
                let old = self.new_temp();
                self.ins(Instruction::load(
                    old.clone(),
                    Type::from(ll.clone()),
                    Value::from(ptr.clone()),
                ));
                self.emit_value_drop(&local.ty, &old);
            }
            self.ins(Instruction::store(
                Type::from(ll.clone()),
                Value::from(value.value.clone()),
                Value::from(ptr.clone()),
            ));
        } else if self.defs.is_copy(&local.ty) {
            self.ins(Instruction::store(
                Type::from(ll.clone()),
                Value::from(value.value.clone()),
                Value::from(format!("%l{}", local_id)),
            ));
        } else {
            if !borrow_view {
                self.emit_drop_slot(local_id, function);
            }
            self.ins(Instruction::store(
                Type::from(ll.clone()),
                Value::from(value.value.clone()),
                Value::from(format!("%l{}", local_id)),
            ));
            self.ins(Instruction::store(
                Type::I1,
                Value::from(if borrow_view { "false" } else { "true" }),
                Value::from(format!("%d{}", local_id)),
            ));
        }
    }

    fn intern_vector_ovf(&mut self, intrinsic: &str, lanes: u32) {
        if !self
            .vector_ovf_intrinsics
            .iter()
            .any(|(name, n)| name == intrinsic && *n == lanes)
        {
            self.vector_ovf_intrinsics
                .push((intrinsic.to_string(), lanes));
        }
    }

    fn emit_vector_splat_scalar(&mut self, elem: &Ty, lanes: u32, scalar: Value) -> String {
        let elem_ll = vector_elem_ir_type(elem);
        let vec_ty = vector_ir_type(elem, lanes);
        let mut current = Value::Undef;
        for lane in 0..lanes {
            let next = self.new_temp();
            self.ins(Instruction::insert_element(
                next.clone(),
                vec_ty.clone(),
                current,
                elem_ll.clone(),
                scalar.clone(),
                lane,
            ));
            current = Value::from(next);
        }
        current.to_string()
    }

    fn emit_vector_literal(
        &mut self,
        elem: &Ty,
        lanes: u32,
        elems: &[Operand],
        function: &mir::Function,
    ) -> Val {
        let elem_ll = vector_elem_ir_type(elem);
        let vec_ty = vector_ir_type(elem, lanes);
        let mut current = Value::Undef;
        for (lane, elem_operand) in elems.iter().enumerate() {
            let lane_val = self.emit_operand(elem_operand, function);
            let next = self.new_temp();
            self.ins(Instruction::insert_element(
                next.clone(),
                vec_ty.clone(),
                current,
                elem_ll.clone(),
                Value::from(lane_val.value),
                lane as u32,
            ));
            current = Value::from(next);
        }
        Val {
            ty: Ty::Vector(Box::new(elem.clone()), lanes),
            value: current.to_string(),
        }
    }

    fn emit_vector_bounds_check(&mut self, index: &str, lanes: u32, span: Span) {
        let ok = self.new_temp();
        self.ins(Instruction::icmp(
            ok.clone(),
            CmpPred::Ult,
            Type::I64,
            Value::from(index.to_string()),
            Value::from(format!("{lanes}")),
        ));
        let trap_label = self.new_label("lane_trap");
        let ok_label = self.new_label("lane_ok");
        self.ins(Instruction::cond_br(
            Value::from(ok),
            ok_label.clone(),
            trap_label.clone(),
        ));
        self.begin_block(&trap_label);
        self.emit_trap(TrapKind::LaneOutOfBounds, span);
        self.ins(Instruction::Unreachable);
        self.begin_block(&ok_label);
    }

    fn emit_vector_binary_vals(
        &mut self,
        op: BinOp,
        lhs_val: &Val,
        rhs_val: &Val,
        span: Span,
        elem: &Ty,
        lanes: u32,
    ) -> Val {
        let vec_ty = vector_ir_type(elem, lanes);
        match elem {
            Ty::Int => match op {
                BinOp::Add | BinOp::Sub | BinOp::Mul => {
                    let (intrinsic, kind) = match op {
                        BinOp::Add => ("sadd", TrapKind::OverflowAdd),
                        BinOp::Sub => ("ssub", TrapKind::OverflowSub),
                        BinOp::Mul => ("smul", TrapKind::OverflowMul),
                        _ => unreachable!(),
                    };
                    self.intern_vector_ovf(intrinsic, lanes);
                    let mask_ty = Type::vector(lanes, Type::I1);
                    let pair_ty = Type::Struct(vec![vec_ty.clone(), mask_ty.clone()]);
                    let pair = self.new_temp();
                    self.ins(Instruction::call(
                        Some(pair.clone()),
                        RetType::plain(pair_ty.clone()),
                        Value::global(format!("@llvm.{intrinsic}.with.overflow.v{lanes}i64")),
                        vec![
                            ir::CallArg::new(vec_ty.clone(), Value::from(lhs_val.value.clone())),
                            ir::CallArg::new(vec_ty.clone(), Value::from(rhs_val.value.clone())),
                        ],
                    ));
                    let result = self.new_temp();
                    self.ins(Instruction::extract_value(
                        result.clone(),
                        pair_ty.clone(),
                        Value::from(pair.clone()),
                        0,
                    ));
                    let mask = self.new_temp();
                    self.ins(Instruction::extract_value(
                        mask.clone(),
                        pair_ty.clone(),
                        Value::from(pair.clone()),
                        1,
                    ));
                    let mut acc = self.new_temp();
                    self.ins(Instruction::extract_element(
                        acc.clone(),
                        mask_ty.clone(),
                        Value::from(mask.clone()),
                        0,
                    ));
                    for lane in 1..lanes {
                        let bit = self.new_temp();
                        self.ins(Instruction::extract_element(
                            bit.clone(),
                            mask_ty.clone(),
                            Value::from(mask.clone()),
                            lane,
                        ));
                        let next = self.new_temp();
                        self.ins(Instruction::binary(
                            next.clone(),
                            BinaryOp::Or,
                            Type::I1,
                            Value::from(acc.clone()),
                            Value::from(bit),
                        ));
                        acc = next;
                    }
                    let trap_label = self.new_label("vec_ovf");
                    let ok_label = self.new_label("vec_ok");
                    self.ins(Instruction::cond_br(
                        Value::from(acc),
                        trap_label.clone(),
                        ok_label.clone(),
                    ));
                    self.begin_block(&trap_label);
                    self.emit_trap(kind, span);
                    self.ins(Instruction::Unreachable);
                    self.begin_block(&ok_label);
                    Val {
                        ty: Ty::Vector(Box::new(Ty::Int), lanes),
                        value: result,
                    }
                }
                BinOp::Div | BinOp::Mod => {
                    let is_mod = op == BinOp::Mod;
                    let (zero_kind, overflow_kind, instruction) = if is_mod {
                        (TrapKind::RemByZero, TrapKind::OverflowRem, BinaryOp::SRem)
                    } else {
                        (TrapKind::DivByZero, TrapKind::OverflowDiv, BinaryOp::SDiv)
                    };
                    let mut current = Value::Undef;
                    for lane in 0..lanes {
                        let a = self.new_temp();
                        self.ins(Instruction::extract_element(
                            a.clone(),
                            vec_ty.clone(),
                            Value::from(lhs_val.value.clone()),
                            lane,
                        ));
                        let b = self.new_temp();
                        self.ins(Instruction::extract_element(
                            b.clone(),
                            vec_ty.clone(),
                            Value::from(rhs_val.value.clone()),
                            lane,
                        ));
                        let is_zero = self.new_temp();
                        self.ins(Instruction::icmp(
                            is_zero.clone(),
                            CmpPred::Eq,
                            Type::I64,
                            Value::from(b.clone()),
                            Value::from("0"),
                        ));
                        let zero_label = self.new_label("lane_zero");
                        let check_label = self.new_label("lane_check");
                        self.ins(Instruction::cond_br(
                            Value::from(is_zero),
                            zero_label.clone(),
                            check_label.clone(),
                        ));
                        self.begin_block(&zero_label);
                        self.emit_trap(zero_kind, span);
                        self.ins(Instruction::Unreachable);
                        self.begin_block(&check_label);
                        let lhs_is_min = self.new_temp();
                        self.ins(Instruction::icmp(
                            lhs_is_min.clone(),
                            CmpPred::Eq,
                            Type::I64,
                            Value::from(a.clone()),
                            Value::from(INT64_MIN),
                        ));
                        let rhs_is_neg_one = self.new_temp();
                        self.ins(Instruction::icmp(
                            rhs_is_neg_one.clone(),
                            CmpPred::Eq,
                            Type::I64,
                            Value::from(b.clone()),
                            Value::from("-1"),
                        ));
                        let is_overflow = self.new_temp();
                        self.ins(Instruction::binary(
                            is_overflow.clone(),
                            BinaryOp::And,
                            Type::I1,
                            Value::from(lhs_is_min),
                            Value::from(rhs_is_neg_one),
                        ));
                        let overflow_label = self.new_label("lane_overflow");
                        let calc_label = self.new_label("lane_calc");
                        self.ins(Instruction::cond_br(
                            Value::from(is_overflow),
                            overflow_label.clone(),
                            calc_label.clone(),
                        ));
                        self.begin_block(&overflow_label);
                        self.emit_trap(overflow_kind, span);
                        self.ins(Instruction::Unreachable);
                        self.begin_block(&calc_label);
                        let quotient = self.new_temp();
                        self.ins(Instruction::binary(
                            quotient.clone(),
                            instruction,
                            Type::I64,
                            Value::from(a),
                            Value::from(b),
                        ));
                        let next = self.new_temp();
                        self.ins(Instruction::insert_element(
                            next.clone(),
                            vec_ty.clone(),
                            current,
                            Type::I64,
                            Value::from(quotient),
                            lane,
                        ));
                        current = Value::from(next);
                    }
                    Val {
                        ty: Ty::Vector(Box::new(Ty::Int), lanes),
                        value: current.to_string(),
                    }
                }
                BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                    let predicate = match op {
                        BinOp::Lt => CmpPred::Slt,
                        BinOp::Le => CmpPred::Sle,
                        BinOp::Gt => CmpPred::Sgt,
                        BinOp::Ge => CmpPred::Sge,
                        _ => unreachable!(),
                    };
                    let temp = self.new_temp();
                    self.ins(Instruction::icmp(
                        temp.clone(),
                        predicate,
                        vec_ty,
                        Value::from(lhs_val.value.clone()),
                        Value::from(rhs_val.value.clone()),
                    ));
                    Val {
                        ty: Ty::Vector(Box::new(Ty::Bool), lanes),
                        value: temp,
                    }
                }
                BinOp::Eq | BinOp::Ne => {
                    let predicate = if op == BinOp::Eq {
                        CmpPred::Eq
                    } else {
                        CmpPred::Ne
                    };
                    let temp = self.new_temp();
                    self.ins(Instruction::icmp(
                        temp.clone(),
                        predicate,
                        vec_ty,
                        Value::from(lhs_val.value.clone()),
                        Value::from(rhs_val.value.clone()),
                    ));
                    Val {
                        ty: Ty::Vector(Box::new(Ty::Bool), lanes),
                        value: temp,
                    }
                }
                BinOp::And | BinOp::Or => unreachable!("bool ops dispatch on bool vectors"),
            },
            Ty::Bool => match op {
                BinOp::And | BinOp::Or => {
                    let binary_op = if op == BinOp::And {
                        BinaryOp::And
                    } else {
                        BinaryOp::Or
                    };
                    let temp = self.new_temp();
                    self.ins(Instruction::binary(
                        temp.clone(),
                        binary_op,
                        vec_ty,
                        Value::from(lhs_val.value.clone()),
                        Value::from(rhs_val.value.clone()),
                    ));
                    Val {
                        ty: Ty::Vector(Box::new(Ty::Bool), lanes),
                        value: temp,
                    }
                }
                BinOp::Eq | BinOp::Ne => {
                    let predicate = if op == BinOp::Eq {
                        CmpPred::Eq
                    } else {
                        CmpPred::Ne
                    };
                    let temp = self.new_temp();
                    self.ins(Instruction::icmp(
                        temp.clone(),
                        predicate,
                        vec_ty,
                        Value::from(lhs_val.value.clone()),
                        Value::from(rhs_val.value.clone()),
                    ));
                    Val {
                        ty: Ty::Vector(Box::new(Ty::Bool), lanes),
                        value: temp,
                    }
                }
                _ => unreachable!("resolver restricts Bool vector operators"),
            },
            _ => unreachable!("resolver restricts vector element types"),
        }
    }

    fn emit_vector_any_all(&mut self, mask: &str, lanes: u32, is_any: bool) -> Val {
        let mask_ty = Type::vector(lanes, Type::I1);
        let mut acc = self.new_temp();
        self.ins(Instruction::extract_element(
            acc.clone(),
            mask_ty.clone(),
            Value::from(mask.to_string()),
            0,
        ));
        let op = if is_any { BinaryOp::Or } else { BinaryOp::And };
        for lane in 1..lanes {
            let bit = self.new_temp();
            self.ins(Instruction::extract_element(
                bit.clone(),
                mask_ty.clone(),
                Value::from(mask.to_string()),
                lane,
            ));
            let next = self.new_temp();
            self.ins(Instruction::binary(
                next.clone(),
                op,
                Type::I1,
                Value::from(acc.clone()),
                Value::from(bit),
            ));
            acc = next;
        }
        Val {
            ty: Ty::Bool,
            value: acc,
        }
    }

    fn emit_vector_reduce_add(&mut self, vector: &str, lanes: u32, span: Span) -> Val {
        let vec_ty = Type::vector(lanes, Type::I64);
        let mut total = self.new_temp();
        self.ins(Instruction::extract_element(
            total.clone(),
            vec_ty.clone(),
            Value::from(vector.to_string()),
            0,
        ));
        for lane in 1..lanes {
            let lane_val = self.new_temp();
            self.ins(Instruction::extract_element(
                lane_val.clone(),
                vec_ty.clone(),
                Value::from(vector.to_string()),
                lane,
            ));
            let sum = self.emit_checked_arith(
                "sadd",
                &Val {
                    ty: Ty::Int,
                    value: total,
                },
                &Val {
                    ty: Ty::Int,
                    value: lane_val,
                },
                TrapKind::OverflowAdd,
                span,
            );
            total = sum.value;
        }
        Val {
            ty: Ty::Int,
            value: total,
        }
    }

    fn emit_vector_reduce_min_max(&mut self, vector: &str, lanes: u32, want_min: bool) -> Val {
        let vec_ty = Type::vector(lanes, Type::I64);
        let mut best = self.new_temp();
        self.ins(Instruction::extract_element(
            best.clone(),
            vec_ty.clone(),
            Value::from(vector.to_string()),
            0,
        ));
        for lane in 1..lanes {
            let lane_val = self.new_temp();
            self.ins(Instruction::extract_element(
                lane_val.clone(),
                vec_ty.clone(),
                Value::from(vector.to_string()),
                lane,
            ));
            let take_best = self.new_temp();
            self.ins(Instruction::icmp(
                take_best.clone(),
                if want_min { CmpPred::Slt } else { CmpPred::Sgt },
                Type::I64,
                Value::from(best.clone()),
                Value::from(lane_val.clone()),
            ));
            let chosen = self.new_temp();
            self.ins(Instruction::select(
                chosen.clone(),
                Value::from(take_best),
                Type::I64,
                Value::from(best.clone()),
                Value::from(lane_val),
            ));
            best = chosen;
        }
        Val {
            ty: Ty::Int,
            value: best,
        }
    }

    fn emit_vector_min_max(&mut self, lhs: &str, rhs: &str, lanes: u32, want_min: bool) -> Val {
        let vec_ty = Type::vector(lanes, Type::I64);
        let mask_ty = Type::vector(lanes, Type::I1);
        let mask = self.new_temp();
        self.ins(Instruction::icmp(
            mask.clone(),
            if want_min { CmpPred::Slt } else { CmpPred::Sgt },
            vec_ty.clone(),
            Value::from(lhs.to_string()),
            Value::from(rhs.to_string()),
        ));
        let result = self.new_temp();
        self.ins(Instruction::select_typed(
            result.clone(),
            mask_ty,
            Value::from(mask),
            vec_ty,
            Value::from(lhs.to_string()),
            Value::from(rhs.to_string()),
        ));
        Val {
            ty: Ty::Vector(Box::new(Ty::Int), lanes),
            value: result,
        }
    }

    fn emit_vector_reverse(&mut self, vector: &str, elem: &Ty, lanes: u32) -> Val {
        let vec_ty = vector_ir_type(elem, lanes);
        let elem_ty = vector_elem_ir_type(elem);
        let mut current = Value::Undef;
        for lane in 0..lanes {
            let source = self.new_temp();
            self.ins(Instruction::extract_element(
                source.clone(),
                vec_ty.clone(),
                Value::from(vector.to_string()),
                lanes - 1 - lane,
            ));
            let next = self.new_temp();
            self.ins(Instruction::insert_element(
                next.clone(),
                vec_ty.clone(),
                current,
                elem_ty.clone(),
                Value::from(source),
                lane,
            ));
            current = Value::from(next);
        }
        Val {
            ty: Ty::Vector(Box::new(elem.clone()), lanes),
            value: current.to_string(),
        }
    }

    fn emit_print_vector(&mut self, value: &Val, elem: &Ty, lanes: u32) {
        let vec_ty = vector_ir_type(elem, lanes);
        let arr_ty = Type::array(lanes as usize, Type::I64);
        let slot = self.new_temp();
        self.ins(Instruction::alloca(slot.clone(), arr_ty.clone()));
        for lane in 0..lanes {
            let raw = self.new_temp();
            self.ins(Instruction::extract_element(
                raw.clone(),
                vec_ty.clone(),
                Value::from(value.value.clone()),
                lane,
            ));
            let widened = if *elem == Ty::Bool {
                let z = self.new_temp();
                self.ins(Instruction::zext(
                    z.clone(),
                    Type::I1,
                    Value::from(raw),
                    Type::I64,
                ));
                z
            } else {
                raw
            };
            let ep = self.new_temp();
            self.ins(Instruction::gep(
                ep.clone(),
                arr_ty.clone(),
                Value::from(slot.clone()),
                vec![
                    (Type::I64, Value::from("0")),
                    (Type::I64, Value::from(lane.to_string())),
                ],
            ));
            self.ins(Instruction::store(
                Type::I64,
                Value::from(widened),
                Value::from(ep),
            ));
        }
        let is_bool = if *elem == Ty::Bool { "1" } else { "0" };
        self.ins(Instruction::call(
            None,
            RetType::plain(Type::Void),
            Value::global("@octo_print_vector"),
            vec![
                ir::CallArg::new(Type::Ptr, Value::from(slot)),
                ir::CallArg::new(Type::I64, Value::from(lanes.to_string())),
                ir::CallArg::new(Type::I8, Value::from(is_bool)),
            ],
        ));
        self.vector_print_used = true;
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
                if let Ty::Vector(elem, lanes) = inner.ty.clone() {
                    match (op, elem.as_ref()) {
                        (UnaryOp::Not, Ty::Bool) => {
                            let true_vec =
                                self.emit_vector_splat_scalar(&Ty::Bool, lanes, Value::Bool(true));
                            let temp = self.new_temp();
                            self.ins(Instruction::binary(
                                temp.clone(),
                                BinaryOp::Xor,
                                vector_ir_type(&Ty::Bool, lanes),
                                Value::from(inner.value.clone()),
                                Value::from(true_vec),
                            ));
                            return Some(Val {
                                ty: Ty::Vector(Box::new(Ty::Bool), lanes),
                                value: temp,
                            });
                        }
                        (UnaryOp::Neg, Ty::Int) => {
                            let vec_ty = vector_ir_type(&Ty::Int, lanes);
                            let mut current = Value::Undef;
                            for lane in 0..lanes {
                                let lane_val = self.new_temp();
                                self.ins(Instruction::extract_element(
                                    lane_val.clone(),
                                    vec_ty.clone(),
                                    Value::from(inner.value.clone()),
                                    lane,
                                ));
                                let negated = self.emit_checked_arith(
                                    "ssub",
                                    &Val {
                                        ty: Ty::Int,
                                        value: "0".to_string(),
                                    },
                                    &Val {
                                        ty: Ty::Int,
                                        value: lane_val,
                                    },
                                    TrapKind::OverflowNeg,
                                    *span,
                                );
                                let next = self.new_temp();
                                self.ins(Instruction::insert_element(
                                    next.clone(),
                                    vec_ty.clone(),
                                    current,
                                    Type::I64,
                                    Value::from(negated.value),
                                    lane,
                                ));
                                current = Value::from(next);
                            }
                            return Some(Val {
                                ty: Ty::Vector(Box::new(Ty::Int), lanes),
                                value: current.to_string(),
                            });
                        }
                        _ => unreachable!("resolver restricts vector unary operators"),
                    }
                }
                match op {
                    UnaryOp::Not => {
                        let temp = self.new_temp();
                        self.ins(Instruction::binary(
                            temp.clone(),
                            BinaryOp::Xor,
                            Type::I1,
                            Value::from(inner.value.clone()),
                            Value::from("true"),
                        ));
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
            RValue::VectorLit {
                elem_ty,
                lanes,
                elems,
            } => Some(self.emit_vector_literal(elem_ty, *lanes, elems, function)),
            RValue::VectorSplat {
                elem_ty,
                lanes,
                value,
            } => {
                let scalar = self.emit_operand(value, function);
                let result =
                    self.emit_vector_splat_scalar(elem_ty, *lanes, Value::from(scalar.value));
                Some(Val {
                    ty: Ty::Vector(Box::new(elem_ty.clone()), *lanes),
                    value: result,
                })
            }
            RValue::LaneExtract {
                vector,
                index,
                elem_ty,
                lanes,
                span,
            } => {
                let vector_val = self.emit_operand(vector, function);
                let index_val = self.emit_operand(index, function);
                self.emit_vector_bounds_check(&index_val.value, *lanes, *span);
                let index_32 = self.new_temp();
                self.ins(Instruction::trunc(
                    index_32.clone(),
                    Type::I64,
                    Value::from(index_val.value.clone()),
                    Type::I32,
                ));
                let lane = self.new_temp();
                self.ins(Instruction::extract_element_dynamic(
                    lane.clone(),
                    vector_ir_type(elem_ty, *lanes),
                    Value::from(vector_val.value.clone()),
                    Value::from(index_32),
                ));
                Some(Val {
                    ty: elem_ty.clone(),
                    value: lane,
                })
            }
            RValue::LaneInsert {
                vector,
                index,
                value,
                elem_ty,
                lanes,
                span,
            } => {
                let vector_val = self.emit_operand(vector, function);
                let index_val = self.emit_operand(index, function);
                let value_val = self.emit_operand(value, function);
                self.emit_vector_bounds_check(&index_val.value, *lanes, *span);
                let index_32 = self.new_temp();
                self.ins(Instruction::trunc(
                    index_32.clone(),
                    Type::I64,
                    Value::from(index_val.value.clone()),
                    Type::I32,
                ));
                let result = self.new_temp();
                self.ins(Instruction::insert_element_dynamic(
                    result.clone(),
                    vector_ir_type(elem_ty, *lanes),
                    Value::from(vector_val.value.clone()),
                    vector_elem_ir_type(elem_ty),
                    Value::from(value_val.value.clone()),
                    Value::from(index_32),
                ));
                Some(Val {
                    ty: Ty::Vector(Box::new(elem_ty.clone()), *lanes),
                    value: result,
                })
            }
            RValue::VectorSelect {
                mask,
                if_true,
                if_false,
                elem_ty,
                lanes,
            } => {
                let mask_val = self.emit_operand(mask, function);
                let true_val = self.emit_operand(if_true, function);
                let false_val = self.emit_operand(if_false, function);
                let result = self.new_temp();
                self.ins(Instruction::select_typed(
                    result.clone(),
                    Type::vector(*lanes, Type::I1),
                    Value::from(mask_val.value.clone()),
                    vector_ir_type(elem_ty, *lanes),
                    Value::from(true_val.value.clone()),
                    Value::from(false_val.value.clone()),
                ));
                Some(Val {
                    ty: Ty::Vector(Box::new(elem_ty.clone()), *lanes),
                    value: result,
                })
            }
            RValue::VectorAny { mask, lanes } => {
                let mask_val = self.emit_operand(mask, function);
                Some(self.emit_vector_any_all(&mask_val.value, *lanes, true))
            }
            RValue::VectorAll { mask, lanes } => {
                let mask_val = self.emit_operand(mask, function);
                Some(self.emit_vector_any_all(&mask_val.value, *lanes, false))
            }
            RValue::VectorReduceAdd {
                vector,
                lanes,
                span,
            } => {
                let vector_val = self.emit_operand(vector, function);
                Some(self.emit_vector_reduce_add(&vector_val.value, *lanes, *span))
            }
            RValue::VectorReduceMin { vector, lanes } => {
                let vector_val = self.emit_operand(vector, function);
                Some(self.emit_vector_reduce_min_max(&vector_val.value, *lanes, true))
            }
            RValue::VectorReduceMax { vector, lanes } => {
                let vector_val = self.emit_operand(vector, function);
                Some(self.emit_vector_reduce_min_max(&vector_val.value, *lanes, false))
            }
            RValue::VectorMin { lhs, rhs, lanes } => {
                let lhs_val = self.emit_operand(lhs, function);
                let rhs_val = self.emit_operand(rhs, function);
                Some(self.emit_vector_min_max(&lhs_val.value, &rhs_val.value, *lanes, true))
            }
            RValue::VectorMax { lhs, rhs, lanes } => {
                let lhs_val = self.emit_operand(lhs, function);
                let rhs_val = self.emit_operand(rhs, function);
                Some(self.emit_vector_min_max(&lhs_val.value, &rhs_val.value, *lanes, false))
            }
            RValue::VectorReverse {
                vector,
                elem_ty,
                lanes,
            } => {
                let vector_val = self.emit_operand(vector, function);
                Some(self.emit_vector_reverse(&vector_val.value, elem_ty, *lanes))
            }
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
                        self.ins(Instruction::extract_value(
                            ptr.clone(),
                            Type::named("%T.Str"),
                            Value::from(value.value.clone()),
                            0,
                        ));
                        let len = self.new_temp();
                        self.ins(Instruction::extract_value(
                            len.clone(),
                            Type::named("%T.Str"),
                            Value::from(value.value.clone()),
                            1,
                        ));
                        self.ins(Instruction::call(
                            None,
                            RetType::plain(Type::Void),
                            Value::global("@octo_print"),
                            vec![
                                ir::CallArg::new(Type::Ptr, Value::from(ptr.clone())),
                                ir::CallArg::new(Type::I64, Value::from(len.clone())),
                            ],
                        ));
                    }
                    Ty::Int => {
                        self.ins(Instruction::call(
                            None,
                            RetType::plain(Type::Void),
                            Value::global("@octo_print_int"),
                            vec![ir::CallArg::new(
                                Type::I64,
                                Value::from(value.value.clone()),
                            )],
                        ));
                    }
                    Ty::Bool => {
                        let byte = self.new_temp();
                        self.ins(Instruction::zext(
                            byte.clone(),
                            Type::I1,
                            Value::from(value.value.clone()),
                            Type::I8,
                        ));
                        self.ins(Instruction::call(
                            None,
                            RetType::plain(Type::Void),
                            Value::global("@octo_print_bool"),
                            vec![ir::CallArg::new(Type::I8, Value::from(byte.clone()))],
                        ));
                    }
                    Ty::Vector(elem, lanes) => {
                        self.emit_print_vector(&value, &elem, lanes);
                    }
                    _ => unreachable!("resolver restricts print argument types"),
                }
                None
            }
            RValue::IsVariant { value, ty, variant } => {
                let inner = self.emit_operand(value, function);
                let ll = llvm_ty(ty);
                let tag = self.new_temp();
                self.ins(Instruction::extract_value(
                    tag.clone(),
                    Type::from(ll),
                    Value::from(inner.value),
                    0,
                ));
                let cmp = self.new_temp();
                self.ins(Instruction::icmp(
                    cmp.clone(),
                    CmpPred::Eq,
                    Type::I64,
                    Value::from(tag),
                    Value::from(variant.to_string()),
                ));
                Some(Val {
                    ty: Ty::Bool,
                    value: cmp,
                })
            }
            RValue::Len { operand } => {
                let ty = self.operand_ty(operand, function);
                let value = self.emit_operand(operand, function);
                let ll = llvm_ty(&ty);
                let temp = self.new_temp();
                self.ins(Instruction::extract_value(
                    temp.clone(),
                    Type::from(ll.clone()),
                    Value::from(value.value.clone()),
                    1,
                ));
                Some(Val {
                    ty: Ty::Int,
                    value: temp,
                })
            }
            RValue::ParallelMap {
                worker,
                count,
                context,
                span,
            } => Some(self.emit_parallel_map(*worker, count, context.as_ref(), *span, function)),
            RValue::ListLit { elem_ty, elems } => {
                Some(self.emit_list_lit(elem_ty, elems, function))
            }
            RValue::TupleLit { ty, elems } => Some(self.emit_tuple_lit(ty, elems, function)),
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
                self.ins(Instruction::extract_value(
                    temp.clone(),
                    Type::from(ll.clone()),
                    Value::from(base_val.value.clone()),
                    (*field) as u32,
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
        if let Ty::Vector(elem, lanes) = &lhs_val.ty {
            return self.emit_vector_binary_vals(op, lhs_val, rhs_val, span, elem, *lanes);
        }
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
                    BinOp::Lt => CmpPred::Slt,
                    BinOp::Le => CmpPred::Sle,
                    BinOp::Gt => CmpPred::Sgt,
                    BinOp::Ge => CmpPred::Sge,
                    _ => unreachable!(),
                };
                let temp = self.new_temp();
                self.ins(Instruction::icmp(
                    temp.clone(),
                    predicate,
                    Type::I64,
                    lhs_val.value.clone(),
                    rhs_val.value.clone(),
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
        self.ins(Instruction::call(
            Some(pair.clone()),
            RetType::plain(Type::Struct(vec![Type::I64, Type::I1])),
            Value::global(format!("@llvm.{}.with.overflow.i64", intrinsic)),
            vec![
                ir::CallArg::new(Type::from(lhs_ll.clone()), Value::from(lhs.value.clone())),
                ir::CallArg::new(Type::from(rhs_ll.clone()), Value::from(rhs.value.clone())),
            ],
        ));
        let value = self.new_temp();
        self.ins(Instruction::extract_value(
            value.clone(),
            Type::Struct(vec![Type::I64, Type::I1]),
            Value::from(pair.clone()),
            0,
        ));
        let overflow = self.new_temp();
        self.ins(Instruction::extract_value(
            overflow.clone(),
            Type::Struct(vec![Type::I64, Type::I1]),
            Value::from(pair.clone()),
            1,
        ));
        let trap_label = self.new_label("trap");
        let ok_label = self.new_label("ok");
        self.ins(Instruction::cond_br(
            Value::from(overflow.clone()),
            trap_label.clone(),
            ok_label.clone(),
        ));
        self.begin_block(&trap_label);
        self.emit_trap(kind, span);
        self.ins(Instruction::Unreachable);
        self.begin_block(&ok_label);
        Val { ty: Ty::Int, value }
    }

    fn emit_div_mod(&mut self, is_mod: bool, lhs: &Val, rhs: &Val, span: Span) -> Val {
        let (zero_kind, overflow_kind, instruction) = if is_mod {
            (TrapKind::RemByZero, TrapKind::OverflowRem, BinaryOp::SRem)
        } else {
            (TrapKind::DivByZero, TrapKind::OverflowDiv, BinaryOp::SDiv)
        };
        let is_zero = self.new_temp();
        self.ins(Instruction::icmp(
            is_zero.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(rhs.value.clone()),
            Value::from("0"),
        ));
        let zero_label = self.new_label("zero");
        let check_label = self.new_label("div_check");
        self.ins(Instruction::cond_br(
            Value::from(is_zero.clone()),
            zero_label.clone(),
            check_label.clone(),
        ));
        self.begin_block(&zero_label);
        self.emit_trap(zero_kind, span);
        self.ins(Instruction::Unreachable);
        self.begin_block(&check_label);
        let lhs_is_min = self.new_temp();
        self.ins(Instruction::icmp(
            lhs_is_min.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(lhs.value.clone()),
            Value::from(INT64_MIN),
        ));
        let rhs_is_neg_one = self.new_temp();
        self.ins(Instruction::icmp(
            rhs_is_neg_one.clone(),
            CmpPred::Eq,
            Type::I64,
            Value::from(rhs.value.clone()),
            Value::from("-1"),
        ));
        let is_overflow = self.new_temp();
        self.ins(Instruction::binary(
            is_overflow.clone(),
            BinaryOp::And,
            Type::I1,
            Value::from(lhs_is_min.clone()),
            Value::from(rhs_is_neg_one.clone()),
        ));
        let overflow_label = self.new_label("div_overflow");
        let calc_label = self.new_label("div_calc");
        self.ins(Instruction::cond_br(
            Value::from(is_overflow.clone()),
            overflow_label.clone(),
            calc_label.clone(),
        ));
        self.begin_block(&overflow_label);
        self.emit_trap(overflow_kind, span);
        self.ins(Instruction::Unreachable);
        self.begin_block(&calc_label);
        let result = self.new_temp();
        self.ins(Instruction::binary(
            result.clone(),
            instruction,
            Type::I64,
            lhs.value.clone(),
            rhs.value.clone(),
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
                let predicate = if negate { CmpPred::Ne } else { CmpPred::Eq };
                self.ins(Instruction::icmp(
                    temp.clone(),
                    predicate,
                    Type::I64,
                    lhs.value.clone(),
                    rhs.value.clone(),
                ));
                Val {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
            Ty::Bool => {
                let temp = self.new_temp();
                let predicate = if negate { CmpPred::Ne } else { CmpPred::Eq };
                self.ins(Instruction::icmp(
                    temp.clone(),
                    predicate,
                    Type::I1,
                    lhs.value.clone(),
                    rhs.value.clone(),
                ));
                Val {
                    ty: Ty::Bool,
                    value: temp,
                }
            }
            Ty::Str => {
                let lptr = self.new_temp();
                self.ins(Instruction::extract_value(
                    lptr.clone(),
                    Type::named("%T.Str"),
                    Value::from(lhs.value.clone()),
                    0,
                ));
                let llen = self.new_temp();
                self.ins(Instruction::extract_value(
                    llen.clone(),
                    Type::named("%T.Str"),
                    Value::from(lhs.value.clone()),
                    1,
                ));
                let rptr = self.new_temp();
                self.ins(Instruction::extract_value(
                    rptr.clone(),
                    Type::named("%T.Str"),
                    Value::from(rhs.value.clone()),
                    0,
                ));
                let rlen = self.new_temp();
                self.ins(Instruction::extract_value(
                    rlen.clone(),
                    Type::named("%T.Str"),
                    Value::from(rhs.value.clone()),
                    1,
                ));
                let eq = self.new_temp();
                self.ins(Instruction::call(
                    Some(eq.clone()),
                    RetType::plain(Type::I8),
                    Value::global("@octo_str_eq"),
                    vec![
                        ir::CallArg::new(Type::Ptr, Value::from(lptr.clone())),
                        ir::CallArg::new(Type::I64, Value::from(llen.clone())),
                        ir::CallArg::new(Type::Ptr, Value::from(rptr.clone())),
                        ir::CallArg::new(Type::I64, Value::from(rlen.clone())),
                    ],
                ));
                let result = self.new_temp();
                let predicate = if negate { CmpPred::Eq } else { CmpPred::Ne };
                self.ins(Instruction::icmp(
                    result.clone(),
                    predicate,
                    Type::I8,
                    eq,
                    Value::int(0),
                ));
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
        self.ins(Instruction::extract_value(
            lptr.clone(),
            Type::named("%T.Str"),
            Value::from(lhs.value.clone()),
            0,
        ));
        let llen = self.new_temp();
        self.ins(Instruction::extract_value(
            llen.clone(),
            Type::named("%T.Str"),
            Value::from(lhs.value.clone()),
            1,
        ));
        let rptr = self.new_temp();
        self.ins(Instruction::extract_value(
            rptr.clone(),
            Type::named("%T.Str"),
            Value::from(rhs.value.clone()),
            0,
        ));
        let rlen = self.new_temp();
        self.ins(Instruction::extract_value(
            rlen.clone(),
            Type::named("%T.Str"),
            Value::from(rhs.value.clone()),
            1,
        ));
        let total = self.new_temp();
        self.ins(Instruction::binary(
            total.clone(),
            BinaryOp::Add,
            Type::I64,
            Value::from(llen.clone()),
            Value::from(rlen.clone()),
        ));
        let bytes = self.new_temp();
        self.ins(Instruction::call(
            Some(bytes.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_str_concat"),
            vec![
                ir::CallArg::new(Type::Ptr, Value::from(lptr.clone())),
                ir::CallArg::new(Type::I64, Value::from(llen.clone())),
                ir::CallArg::new(Type::Ptr, Value::from(rptr.clone())),
                ir::CallArg::new(Type::I64, Value::from(rlen.clone())),
            ],
        ));
        let s0 = self.new_temp();
        self.ins(Instruction::insert_value(
            s0.clone(),
            Type::named("%T.Str"),
            Value::from("undef"),
            Type::Ptr,
            Value::from(bytes.clone()),
            0,
        ));
        let s1 = self.new_temp();
        self.ins(Instruction::insert_value(
            s1.clone(),
            Type::named("%T.Str"),
            Value::from(s0.clone()),
            Type::I64,
            Value::from(total.clone()),
            1,
        ));
        let s2 = self.new_temp();
        self.ins(Instruction::insert_value(
            s2.clone(),
            Type::named("%T.Str"),
            Value::from(s1.clone()),
            Type::I1,
            Value::from("true"),
            2,
        ));
        Val {
            ty: Ty::Str,
            value: s2,
        }
    }

    fn emit_parallel_count_check(&mut self, count: &str, span: Span) {
        // Unsigned `< 2^60` accepts `0..=i64::MAX / 8` and rejects negatives
        // (which appear as large unsigned values).
        let ok = self.new_temp();
        self.ins(Instruction::icmp(
            ok.clone(),
            CmpPred::Ult,
            Type::I64,
            Value::from(count),
            Value::from("1152921504606846976"),
        ));
        let trap_label = self.new_label("parallel_trap");
        let ok_label = self.new_label("parallel_ok");
        self.ins(Instruction::cond_br(
            Value::from(ok),
            ok_label.clone(),
            trap_label.clone(),
        ));
        self.begin_block(&trap_label);
        self.emit_trap(TrapKind::ParallelCount, span);
        self.ins(Instruction::Unreachable);
        self.begin_block(&ok_label);
    }

    fn emit_parallel_map(
        &mut self,
        worker: hir::FunctionId,
        count: &Operand,
        context: Option<&Operand>,
        span: Span,
        function: &mir::Function,
    ) -> Val {
        let count_val = self.emit_operand(count, function);
        let context_val = context.map(|context| self.emit_operand(context, function));
        self.emit_parallel_count_check(&count_val.value, span);
        if context_val.is_some() {
            self.parallel_map_ctx_used = true;
        } else {
            self.parallel_map_used = true;
        }
        let worker_symbol = format!("@{}", self.program.functions[worker as usize].symbol);
        let list_ty = Ty::List(Box::new(Ty::Int));
        let list_ll = llvm_ty(&list_ty);
        let base = if self.target == Target::Wasm32 {
            // Freestanding wasm has no threads/host imports: run the same
            // deterministic index loop sequentially in generated IR.
            let size = self.new_temp();
            self.ins(Instruction::binary(
                size.clone(),
                BinaryOp::Mul,
                Type::I64,
                Value::from(count_val.value.clone()),
                Value::int(8),
            ));
            let base = self.new_temp();
            self.ins(Instruction::call(
                Some(base.clone()),
                RetType::plain(Type::Ptr),
                Value::global("@octo_alloc"),
                vec![ir::CallArg::new(Type::I64, Value::from(size))],
            ));
            let index_slot = self.new_temp();
            self.ins(Instruction::alloca(index_slot.clone(), Type::I64));
            self.ins(Instruction::store(
                Type::I64,
                Value::int(0),
                Value::from(index_slot.clone()),
            ));
            let cond_label = self.new_label("parallel_cond");
            let body_label = self.new_label("parallel_body");
            let done_label = self.new_label("parallel_done");
            self.ins(Instruction::br(cond_label.clone()));
            self.begin_block(&cond_label);
            let current = self.new_temp();
            self.ins(Instruction::load(
                current.clone(),
                Type::I64,
                Value::from(index_slot.clone()),
            ));
            let keep = self.new_temp();
            self.ins(Instruction::icmp(
                keep.clone(),
                CmpPred::Slt,
                Type::I64,
                Value::from(current.clone()),
                Value::from(count_val.value.clone()),
            ));
            self.ins(Instruction::cond_br(
                Value::from(keep.clone()),
                body_label.clone(),
                done_label.clone(),
            ));
            self.begin_block(&body_label);
            let worker_value = self.new_temp();
            let mut worker_args = vec![ir::CallArg::new(Type::I64, Value::from(current.clone()))];
            if let Some(context_val) = &context_val {
                worker_args.push(ir::CallArg::new(
                    Type::I64,
                    Value::from(context_val.value.clone()),
                ));
            }
            self.ins(Instruction::call(
                Some(worker_value.clone()),
                RetType::plain(Type::I64),
                Value::global(worker_symbol.clone()),
                worker_args,
            ));
            let elem_ptr = self.new_temp();
            self.ins(Instruction::gep(
                elem_ptr.clone(),
                Type::I64,
                Value::from(base.clone()),
                vec![(Type::I64, Value::from(current.clone()))],
            ));
            self.ins(Instruction::store(
                Type::I64,
                Value::from(worker_value.clone()),
                Value::from(elem_ptr.clone()),
            ));
            let next = self.new_temp();
            self.ins(Instruction::binary(
                next.clone(),
                BinaryOp::Add,
                Type::I64,
                Value::from(current.clone()),
                Value::int(1),
            ));
            self.ins(Instruction::store(
                Type::I64,
                Value::from(next.clone()),
                Value::from(index_slot.clone()),
            ));
            self.ins(Instruction::br(cond_label.clone()));
            self.begin_block(&done_label);
            base
        } else if let Some(context_val) = &context_val {
            let base = self.new_temp();
            self.ins(Instruction::call(
                Some(base.clone()),
                RetType::plain(Type::Ptr),
                Value::global("@octo_parallel_map_ctx"),
                vec![
                    ir::CallArg::new(Type::Ptr, Value::global(worker_symbol)),
                    ir::CallArg::new(Type::I64, Value::from(count_val.value.clone())),
                    ir::CallArg::new(Type::I64, Value::from(context_val.value.clone())),
                ],
            ));
            base
        } else {
            let base = self.new_temp();
            self.ins(Instruction::call(
                Some(base.clone()),
                RetType::plain(Type::Ptr),
                Value::global("@octo_parallel_map"),
                vec![
                    ir::CallArg::new(Type::Ptr, Value::global(worker_symbol)),
                    ir::CallArg::new(Type::I64, Value::from(count_val.value.clone())),
                ],
            ));
            base
        };
        let l0 = self.new_temp();
        self.ins(Instruction::insert_value(
            l0.clone(),
            Type::from(list_ll.clone()),
            Value::from("undef"),
            Type::Ptr,
            Value::from(base),
            0,
        ));
        let l1 = self.new_temp();
        self.ins(Instruction::insert_value(
            l1.clone(),
            Type::from(list_ll.clone()),
            Value::from(l0.clone()),
            Type::I64,
            Value::from(count_val.value.clone()),
            1,
        ));
        Val {
            ty: list_ty,
            value: l1,
        }
    }

    fn emit_list_lit(&mut self, elem_ty: &Ty, elems: &[Init], function: &mir::Function) -> Val {
        let elem_ll = llvm_ty(elem_ty);
        let len = elems.len();
        let sz_ptr = self.new_temp();
        self.ins(Instruction::gep(
            sz_ptr.clone(),
            Type::from(elem_ll.clone()),
            Value::from("null"),
            vec![(Type::I64, Value::from(len.clone()))],
        ));
        let sz = self.new_temp();
        self.ins(Instruction::ptrtoint(
            sz.clone(),
            Value::from(sz_ptr.clone()),
            Type::I64,
        ));
        let base = self.new_temp();
        self.ins(Instruction::call(
            Some(base.clone()),
            RetType::plain(Type::Ptr),
            Value::global("@octo_alloc"),
            vec![ir::CallArg::new(Type::I64, Value::from(sz.clone()))],
        ));
        for (index, init) in elems.iter().enumerate() {
            let value = self.emit_init(init, elem_ty, function);
            let ep = self.new_temp();
            self.ins(Instruction::gep(
                ep.clone(),
                Type::from(elem_ll.clone()),
                Value::from(base.clone()),
                vec![(Type::I64, Value::from(index.clone()))],
            ));
            self.ins(Instruction::store(
                Type::from(elem_ll.clone()),
                Value::from(value.value.clone()),
                Value::from(ep.clone()),
            ));
        }
        let list_ty = Ty::List(Box::new(elem_ty.clone()));
        let list_ll = llvm_ty(&list_ty);
        let l0 = self.new_temp();
        self.ins(Instruction::insert_value(
            l0.clone(),
            Type::from(list_ll.clone()),
            Value::from("undef"),
            Type::Ptr,
            Value::from(base.clone()),
            0,
        ));
        let l1 = self.new_temp();
        self.ins(Instruction::insert_value(
            l1.clone(),
            Type::from(list_ll.clone()),
            Value::from(l0.clone()),
            Type::I64,
            Value::from(len.clone()),
            1,
        ));
        Val {
            ty: list_ty,
            value: l1,
        }
    }

    fn emit_tuple_lit(&mut self, ty: &Ty, elems: &[Init], function: &mir::Function) -> Val {
        let elem_tys = match ty {
            Ty::Tuple(elems) => elems.clone(),
            _ => Vec::new(),
        };
        let ll = llvm_ty(ty);
        let mut current: Option<String> = None;
        for (index, (init, elem_ty)) in elems.iter().zip(elem_tys.iter()).enumerate() {
            let value = self.emit_init(init, elem_ty, function);
            let elem_ll = llvm_ty(elem_ty);
            let next = self.new_temp();
            let aggregate = current
                .clone()
                .map(Value::from)
                .unwrap_or(Value::from("undef"));
            self.ins(Instruction::insert_value(
                next.clone(),
                Type::from(ll.clone()),
                aggregate,
                Type::from(elem_ll.clone()),
                Value::from(value.value.clone()),
                index as u32,
            ));
            current = Some(next);
        }
        Val {
            ty: ty.clone(),
            value: current.unwrap_or_else(|| "undef".to_string()),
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
                None => self.ins(Instruction::insert_value(
                    next.clone(),
                    Type::from(ll.clone()),
                    Value::from("undef"),
                    Type::from(field_ll.clone()),
                    Value::from(value.value.clone()),
                    (index) as u32,
                )),
                Some(prev) => self.ins(Instruction::insert_value(
                    next.clone(),
                    Type::from(ll.clone()),
                    Value::from(prev.clone()),
                    Type::from(field_ll.clone()),
                    Value::from(value.value.clone()),
                    (index) as u32,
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
                None => self.ins(Instruction::insert_value(
                    next.clone(),
                    Type::from(payload_ll.clone()),
                    Value::from("undef"),
                    Type::from(field_ll.clone()),
                    Value::from(value.value.clone()),
                    (index) as u32,
                )),
                Some(prev) => self.ins(Instruction::insert_value(
                    next.clone(),
                    Type::from(payload_ll.clone()),
                    Value::from(prev.clone()),
                    Type::from(field_ll.clone()),
                    Value::from(value.value.clone()),
                    (index) as u32,
                )),
            }
            payload_current = Some(next);
        }
        let e0 = self.new_temp();
        self.ins(Instruction::insert_value(
            e0.clone(),
            Type::from(ll.clone()),
            Value::from("undef"),
            Type::I64,
            Value::from(variant.clone()),
            0,
        ));
        let result = if let Some(payload) = payload_current {
            let e1 = self.new_temp();
            self.ins(Instruction::insert_value(
                e1.clone(),
                Type::from(ll.clone()),
                Value::from(e0.clone()),
                Type::from(payload_ll.clone()),
                Value::from(payload.clone()),
                (variant + 1) as u32,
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
        self.ins(Instruction::extract_value(
            ptr.clone(),
            Type::from(base_ll.clone()),
            Value::from(base_val.value.clone()),
            0,
        ));
        let len = self.new_temp();
        self.ins(Instruction::extract_value(
            len.clone(),
            Type::from(base_ll.clone()),
            Value::from(base_val.value.clone()),
            1,
        ));
        let idx_val = self.emit_operand(index, function);
        let idx = idx_val.value;
        let ok = self.new_temp();
        self.ins(Instruction::icmp(
            ok.clone(),
            CmpPred::Ult,
            Type::I64,
            Value::from(idx.clone()),
            Value::from(len.clone()),
        ));
        let trap_label = self.new_label("bounds_trap");
        let ok_label = self.new_label("bounds_ok");
        self.ins(Instruction::cond_br(
            Value::from(ok.clone()),
            ok_label.clone(),
            trap_label.clone(),
        ));
        self.begin_block(&trap_label);
        self.emit_trap(TrapKind::IndexOutOfBounds, span);
        self.ins(Instruction::Unreachable);
        self.begin_block(&ok_label);
        let elem_ll = llvm_ty(elem_ty);
        let ep = self.new_temp();
        self.ins(Instruction::gep(
            ep.clone(),
            Type::from(elem_ll.clone()),
            Value::from(ptr.clone()),
            vec![(Type::I64, Value::from(idx.clone()))],
        ));
        let loaded = self.new_temp();
        self.ins(Instruction::load(
            loaded.clone(),
            Type::from(elem_ll.clone()),
            Value::from(ep.clone()),
        ));
        Val {
            ty: elem_ty.clone(),
            value: loaded,
        }
    }

    fn emit_lane_index_checked(&mut self, index: &str, lanes: u32, span: Span) -> String {
        self.emit_vector_bounds_check(index, lanes, span);
        let index_32 = self.new_temp();
        self.ins(Instruction::trunc(
            index_32.clone(),
            Type::I64,
            Value::from(index.to_string()),
            Type::I32,
        ));
        index_32
    }

    fn emit_lane_context(
        &mut self,
        base: &Place,
        base_ty: &Ty,
        index: &Operand,
        lanes: u32,
        span: Span,
        function: &mir::Function,
    ) -> (String, String, String) {
        let base_ptr = self.emit_place_ptr(base, function);
        let base_ll = llvm_ty(base_ty);
        let old_vec = self.new_temp();
        self.ins(Instruction::load(
            old_vec.clone(),
            Type::from(base_ll),
            Value::from(base_ptr.clone()),
        ));
        let index_val = self.emit_operand(index, function);
        let index_32 = self.emit_lane_index_checked(&index_val.value, lanes, span);
        (base_ptr, old_vec, index_32)
    }

    fn emit_lane_store_updated(
        &mut self,
        base_ptr: &str,
        base_ty: &Ty,
        old_vec: &str,
        index_32: &str,
        elem_ty: &Ty,
        lanes: u32,
        new_value: &str,
    ) {
        let updated = self.new_temp();
        self.ins(Instruction::insert_element_dynamic(
            updated.clone(),
            vector_ir_type(elem_ty, lanes),
            Value::from(old_vec.to_string()),
            vector_elem_ir_type(elem_ty),
            Value::from(new_value.to_string()),
            Value::from(index_32.to_string()),
        ));
        self.ins(Instruction::store(
            Type::from(llvm_ty(base_ty)),
            Value::from(updated),
            Value::from(base_ptr.to_string()),
        ));
    }

    fn emit_store_place(&mut self, place: &Place, value: &Val, function: &mir::Function) {
        match place {
            Place::Lane {
                base,
                base_ty,
                index,
                elem_ty,
                lanes,
                span,
            } => {
                let (base_ptr, old_vec, index_32) =
                    self.emit_lane_context(base, base_ty, index, *lanes, *span, function);
                self.emit_lane_store_updated(
                    &base_ptr,
                    base_ty,
                    &old_vec,
                    &index_32,
                    elem_ty,
                    *lanes,
                    &value.value,
                );
            }
            _ => {
                let ptr = self.emit_place_ptr(place, function);
                let ll = llvm_ty(&value.ty);
                self.ins(Instruction::store(
                    Type::from(ll.clone()),
                    Value::from(value.value.clone()),
                    Value::from(ptr),
                ));
            }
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
                self.ins(Instruction::gep(
                    ptr.clone(),
                    Type::from(base_ll),
                    base_ptr,
                    vec![
                        (Type::I32, Value::int(0)),
                        (Type::I32, Value::int(*field as i64)),
                    ],
                ));
                ptr
            }
            Place::Lane { .. } => {
                unreachable!("vector lane places use value read-modify-write lowering")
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
                self.ins(Instruction::load(
                    list_val.clone(),
                    Type::from(base_ll.clone()),
                    Value::from(base_ptr.clone()),
                ));
                let data = self.new_temp();
                self.ins(Instruction::extract_value(
                    data.clone(),
                    Type::from(base_ll.clone()),
                    Value::from(list_val.clone()),
                    0,
                ));
                let len = self.new_temp();
                self.ins(Instruction::extract_value(
                    len.clone(),
                    Type::from(base_ll.clone()),
                    Value::from(list_val.clone()),
                    1,
                ));
                let idx_val = self.emit_operand(index, function);
                let idx = idx_val.value;
                let ok = self.new_temp();
                self.ins(Instruction::icmp(
                    ok.clone(),
                    CmpPred::Ult,
                    Type::I64,
                    Value::from(idx.clone()),
                    Value::from(len.clone()),
                ));
                let trap_label = self.new_label("bounds_trap");
                let ok_label = self.new_label("bounds_ok");
                self.ins(Instruction::cond_br(
                    Value::from(ok.clone()),
                    ok_label.clone(),
                    trap_label.clone(),
                ));
                self.begin_block(&trap_label);
                self.emit_trap(TrapKind::IndexOutOfBounds, *span);
                self.ins(Instruction::Unreachable);
                self.begin_block(&ok_label);
                let elem_ll = llvm_ty(elem_ty);
                let ep = self.new_temp();
                self.ins(Instruction::gep(
                    ep.clone(),
                    Type::from(elem_ll.clone()),
                    Value::from(data.clone()),
                    vec![(Type::I64, Value::from(idx.clone()))],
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
                    Ty::Tuple(elems) => elems.get(*field).cloned().unwrap_or(Ty::Int),
                    _ => Ty::Int,
                };
                let temp = self.new_temp();
                self.ins(Instruction::extract_value(
                    temp.clone(),
                    Type::from(base_ll.clone()),
                    Value::from(base_val.value.clone()),
                    (*field) as u32,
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
            Place::Lane {
                base,
                base_ty,
                index,
                elem_ty,
                lanes,
                span,
            } => {
                let mut base_val = self.emit_place(base, function);
                base_val.ty = base_ty.clone();
                let index_val = self.emit_operand(index, function);
                let index_32 = self.emit_lane_index_checked(&index_val.value, *lanes, *span);
                let lane = self.new_temp();
                self.ins(Instruction::extract_element_dynamic(
                    lane.clone(),
                    vector_ir_type(elem_ty, *lanes),
                    Value::from(base_val.value),
                    Value::from(index_32),
                ));
                Val {
                    ty: elem_ty.clone(),
                    value: lane,
                }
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
            Callee::VectorSplat
            | Callee::VectorLane
            | Callee::VectorWithLane
            | Callee::VectorSelect
            | Callee::VectorAny
            | Callee::VectorAll
            | Callee::VectorReduceAdd
            | Callee::VectorReduceMin
            | Callee::VectorReduceMax
            | Callee::VectorMin
            | Callee::VectorMax
            | Callee::VectorReverse
            | Callee::VectorLen => {
                unreachable!("vector builtins lower to dedicated MIR rvalues")
            }
            Callee::ParallelMap(_) => {
                unreachable!("parallel_map lowers to a dedicated MIR rvalue")
            }
            Callee::Print | Callee::Len => {
                // These are lowered to RValue::Print/Len directly; keep a
                // defensive fallback.
                let _ = ret_ty;
                let _ = args;
                None
            }
            Callee::Function(function_id) => {
                let callee_fn = &self.program.functions[*function_id as usize];
                let params: Vec<(Ty, LocalKind)> = callee_fn
                    .params
                    .iter()
                    .map(|param| {
                        let local = &callee_fn.locals[*param as usize];
                        (local.ty.clone(), local.kind)
                    })
                    .collect();
                let mut call_args = Vec::new();
                for (arg, (param_ty, param_kind)) in args.iter().zip(params.iter()) {
                    if param_kind.is_ref() {
                        let ptr = match arg {
                            CallArg::Ref { local, .. } => self.emit_ref_ptr(*local, function),
                            CallArg::PlaceRef { place, .. } => self.emit_place_ptr(place, function),
                            _ => unreachable!("ref parameter requires a reference argument"),
                        };
                        call_args.push(ir::CallArg::new(Type::Ptr, ptr));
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
                            CallArg::PlaceRef { place, .. } => {
                                let val = self.emit_place(place, function);
                                Val {
                                    ty: param_ty.clone(),
                                    value: val.value,
                                }
                            }
                        };
                        call_args
                            .push(ir::CallArg::new(Type::from(llvm_ty(param_ty)), value.value));
                    }
                }
                let callee_value = Value::global(format!("@{}", callee_fn.symbol));
                if *ret_ty == Ty::None {
                    self.ins(Instruction::call(
                        None,
                        RetType::plain(Type::Void),
                        callee_value,
                        call_args,
                    ));
                    None
                } else {
                    let temp = self.new_temp();
                    self.ins(Instruction::call(
                        Some(temp.clone()),
                        RetType::plain(Type::from(llvm_ty(ret_ty))),
                        callee_value,
                        call_args,
                    ));
                    Some(Val {
                        ty: ret_ty.clone(),
                        value: temp,
                    })
                }
            }
            Callee::TraitMethod { .. } => {
                unreachable!("trait method calls are monomorphized before LLVM emission")
            }
            Callee::Extern(extern_id) => {
                let extern_fn = &self.program.externs[*extern_id as usize];
                let extern_name = extern_fn.name.clone();
                let abi = extern_fn.abi.clone();
                let param_tys = extern_fn.params.clone();
                let ret_ty = extern_fn.ret_ty.clone();
                let ret_ll = extern_ret_llvm(&ret_ty, self.defs);
                let native_large_ret = self.target == Target::Native
                    && abi == "C"
                    && cabi_large_value_llvm(&ret_ty, self.defs).is_some();
                let sret_slot = if native_large_ret {
                    Some(self.next_cabi_slot())
                } else {
                    None
                };
                let mut call_args = Vec::new();
                if let Some(slot) = &sret_slot {
                    call_args.push(ir::CallArg::sret(Type::from(ret_ll.clone()), slot.clone()));
                }
                let param_refs: Vec<&Ty> = param_tys.iter().collect();
                let byval = if abi == "C" {
                    c_abi_native_byval_params(&param_refs, self.defs, self.target, native_large_ret)
                } else {
                    vec![false; param_tys.len()]
                };
                for (index, (arg, param_ty)) in args.iter().zip(param_tys.iter()).enumerate() {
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
                        CallArg::PlaceRef { place, .. } => {
                            let val = self.emit_place(place, function);
                            Val {
                                ty: param_ty.clone(),
                                value: val.value,
                            }
                        }
                    };
                    match param_ty {
                        Ty::Int => call_args.push(ir::CallArg::new(Type::I64, value.value)),
                        Ty::Bool => call_args.push(ir::CallArg::zeroext(Type::I1, value.value)),
                        Ty::Str => {
                            let ptr = self.new_temp();
                            self.ins(Instruction::extract_value(
                                ptr.clone(),
                                Type::named("%T.Str"),
                                Value::from(value.value.clone()),
                                0,
                            ));
                            let len = self.new_temp();
                            self.ins(Instruction::extract_value(
                                len.clone(),
                                Type::named("%T.Str"),
                                Value::from(value.value.clone()),
                                1,
                            ));
                            if abi == "Rust" {
                                call_args.push(ir::CallArg::new(Type::Ptr, ptr));
                                call_args.push(ir::CallArg::new(Type::I64, len));
                            } else {
                                let view0 = self.new_temp();
                                self.ins(Instruction::insert_value(
                                    view0.clone(),
                                    Type::named("%T.CStr"),
                                    Value::from("undef"),
                                    Type::Ptr,
                                    Value::from(ptr.clone()),
                                    0,
                                ));
                                let view1 = self.new_temp();
                                self.ins(Instruction::insert_value(
                                    view1.clone(),
                                    Type::named("%T.CStr"),
                                    Value::from(view0.clone()),
                                    Type::I64,
                                    Value::from(len.clone()),
                                    1,
                                ));
                                if byval[index] {
                                    let slot = self.next_cabi_slot();
                                    self.ins(Instruction::store(
                                        Type::named("%T.CStr"),
                                        Value::from(view1.clone()),
                                        Value::from(slot.clone()),
                                    ));
                                    call_args.push(ir::CallArg::byval(
                                        Type::named("%T.CStr"),
                                        slot.clone(),
                                    ));
                                } else {
                                    call_args.push(ir::CallArg::new(Type::named("%T.CStr"), view1));
                                }
                            }
                        }
                        Ty::List(_) => {
                            // C-ABI list arguments transfer ownership (D036);
                            // lowering already cleared the drop flag.
                            // `List[Str]` is converted to owned CStr elements
                            // and its internal element array is released
                            // (D095).
                            let converted = self.emit_cabi_list_from_octo(param_ty, &value.value);
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    Type::named("%T.CList"),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(
                                    Type::named("%T.CList"),
                                    slot.clone(),
                                ));
                            } else {
                                call_args
                                    .push(ir::CallArg::new(Type::named("%T.CList"), converted));
                            }
                        }
                        Ty::Option(_) => {
                            let converted = self.emit_cabi_option_from_octo(param_ty, &value.value);
                            let cabi_param = cabi_option_llvm(param_ty, self.defs);
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    Type::from(cabi_param.clone()),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(
                                    Type::from(cabi_param.clone()),
                                    slot.clone(),
                                ));
                            } else {
                                call_args.push(ir::CallArg::new(
                                    Type::from(cabi_param.clone()),
                                    converted,
                                ));
                            }
                        }
                        Ty::Result(_, _) => {
                            let converted = self.emit_cabi_result_from_octo(param_ty, &value.value);
                            let cabi_param = cabi_result_llvm(param_ty, self.defs);
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    Type::from(cabi_param.clone()),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(
                                    Type::from(cabi_param.clone()),
                                    slot.clone(),
                                ));
                            } else {
                                call_args.push(ir::CallArg::new(
                                    Type::from(cabi_param.clone()),
                                    converted,
                                ));
                            }
                        }
                        Ty::Enum(_) if is_c_abi_affine_user_enum_type(param_ty, self.defs) => {
                            let converted =
                                self.emit_cabi_affine_user_enum_from_octo(param_ty, &value.value);
                            let cabi = Type::named(cabi_affine_user_enum_llvm(param_ty, self.defs));
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    cabi.clone(),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(cabi, slot.clone()));
                            } else {
                                call_args.push(ir::CallArg::new(cabi, converted));
                            }
                        }
                        Ty::Enum(_) => {
                            let converted =
                                self.emit_cabi_scalar_user_enum_from_octo(param_ty, &value.value);
                            let cabi = cabi_scalar_user_enum_llvm(param_ty, self.defs);
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    Type::from(cabi.clone()),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(Type::from(cabi), slot.clone()));
                            } else {
                                call_args.push(ir::CallArg::new(Type::from(cabi), converted));
                            }
                        }
                        Ty::Tuple(_) => {
                            let is_affine = is_c_abi_affine_tuple_type(param_ty, self.defs);
                            let converted = if is_affine {
                                self.emit_cabi_affine_tuple_from_octo(param_ty, &value.value)
                            } else {
                                self.emit_cabi_scalar_tuple_from_octo(param_ty, &value.value)
                            };
                            let cabi = if is_affine {
                                cabi_affine_tuple_llvm(param_ty, self.defs)
                            } else {
                                cabi_scalar_tuple_llvm(param_ty, self.defs)
                            };
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    Type::named(cabi.clone()),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(
                                    Type::named(cabi.clone()),
                                    slot.clone(),
                                ));
                            } else {
                                call_args.push(ir::CallArg::new(Type::named(cabi), converted));
                            }
                        }
                        Ty::Struct(_) => {
                            let is_affine = is_c_abi_affine_struct_type(param_ty, self.defs);
                            let converted = if is_affine {
                                self.emit_cabi_affine_struct_from_octo(param_ty, &value.value)
                            } else {
                                self.emit_cabi_scalar_struct_from_octo(param_ty, &value.value)
                            };
                            let cabi = if is_affine {
                                cabi_affine_struct_llvm(param_ty)
                            } else {
                                cabi_scalar_struct_llvm(param_ty)
                            };
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    Type::named(cabi.clone()),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(
                                    Type::named(cabi.clone()),
                                    slot.clone(),
                                ));
                            } else {
                                call_args.push(ir::CallArg::new(Type::named(cabi), converted));
                            }
                        }
                        Ty::Vector(..) => {
                            let converted =
                                self.emit_cabi_scalar_vector_from_octo(param_ty, &value.value);
                            let cabi = cabi_scalar_vector_llvm(param_ty);
                            if byval[index] {
                                let slot = self.next_cabi_slot();
                                self.ins(Instruction::store(
                                    Type::named(cabi.clone()),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args.push(ir::CallArg::byval(
                                    Type::named(cabi.clone()),
                                    slot.clone(),
                                ));
                            } else {
                                call_args.push(ir::CallArg::new(Type::named(cabi), converted));
                            }
                        }
                        _ => unreachable!("resolver restricts extern parameter types"),
                    }
                }
                let callee_value = Value::global(format!("@{extern_name}"));
                match &ret_ty {
                    Ty::None => {
                        self.ins(Instruction::call(
                            None,
                            RetType::plain(Type::Void),
                            callee_value,
                            call_args,
                        ));
                        None
                    }
                    Ty::Int | Ty::Bool => {
                        let temp = self.new_temp();
                        self.ins(Instruction::call(
                            Some(temp.clone()),
                            extern_ret_type(&ret_ty, self.defs),
                            callee_value,
                            call_args,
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
                        // Extern-returned strings are owned by octo. The Rust
                        // bridge must allocate them through `octo_alloc`.
                        let raw = self.new_temp();
                        self.ins(Instruction::call(
                            Some(raw.clone()),
                            RetType::plain(Type::named("%T.CStr")),
                            callee_value,
                            call_args,
                        ));
                        let ptr = self.new_temp();
                        self.ins(Instruction::extract_value(
                            ptr.clone(),
                            Type::named("%T.CStr"),
                            Value::from(raw.clone()),
                            0,
                        ));
                        let len = self.new_temp();
                        self.ins(Instruction::extract_value(
                            len.clone(),
                            Type::named("%T.CStr"),
                            Value::from(raw.clone()),
                            1,
                        ));
                        let value0 = self.new_temp();
                        self.ins(Instruction::insert_value(
                            value0.clone(),
                            Type::named("%T.Str"),
                            Value::from("undef"),
                            Type::Ptr,
                            Value::from(ptr.clone()),
                            0,
                        ));
                        let value1 = self.new_temp();
                        self.ins(Instruction::insert_value(
                            value1.clone(),
                            Type::named("%T.Str"),
                            Value::from(value0.clone()),
                            Type::I64,
                            Value::from(len.clone()),
                            1,
                        ));
                        let value2 = self.new_temp();
                        self.ins(Instruction::insert_value(
                            value2.clone(),
                            Type::named("%T.Str"),
                            Value::from(value1.clone()),
                            Type::I1,
                            Value::from("true"),
                            2,
                        ));
                        Some(Val {
                            ty: Ty::Str,
                            value: value2,
                        })
                    }
                    Ty::List(_) => {
                        // Extern-returned lists are caller-owned buffers that
                        // the bridge allocated through `octo_alloc` (D036).
                        // `List[Str]` moves each CStr buffer into owned internal
                        // elements and releases the C element array (D095).
                        let raw = self.new_temp();
                        self.ins(Instruction::call(
                            Some(raw.clone()),
                            RetType::plain(Type::named("%T.CList")),
                            callee_value,
                            call_args,
                        ));
                        let value = self.emit_octo_list_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Option(_) => {
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(Instruction::call(
                                None,
                                RetType::plain(Type::Void),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            let loaded = self.new_temp();
                            self.ins(Instruction::load(
                                loaded.clone(),
                                Type::from(ret_ll.clone()),
                                slot.clone(),
                            ));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(Instruction::call(
                                Some(raw.clone()),
                                extern_ret_type(&ret_ty, self.defs),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = self.emit_octo_option_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Result(_, _) => {
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(Instruction::call(
                                None,
                                RetType::plain(Type::Void),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            let loaded = self.new_temp();
                            self.ins(Instruction::load(
                                loaded.clone(),
                                Type::from(ret_ll.clone()),
                                slot.clone(),
                            ));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(Instruction::call(
                                Some(raw.clone()),
                                extern_ret_type(&ret_ty, self.defs),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = self.emit_octo_result_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Enum(_) if is_c_abi_affine_user_enum_type(&ret_ty, self.defs) => {
                        let cabi = Type::named(cabi_affine_user_enum_llvm(&ret_ty, self.defs));
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(Instruction::call(
                                None,
                                RetType::plain(Type::Void),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            let loaded = self.new_temp();
                            self.ins(Instruction::load(loaded.clone(), cabi, slot.clone()));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(Instruction::call(
                                Some(raw.clone()),
                                RetType::plain(cabi),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = self.emit_octo_affine_user_enum_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Enum(_) => {
                        let cabi = cabi_scalar_user_enum_llvm(&ret_ty, self.defs);
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(Instruction::call(
                                None,
                                RetType::plain(Type::Void),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            let loaded = self.new_temp();
                            self.ins(Instruction::load(
                                loaded.clone(),
                                Type::from(cabi),
                                slot.clone(),
                            ));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(Instruction::call(
                                Some(raw.clone()),
                                extern_ret_type(&ret_ty, self.defs),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = self.emit_octo_scalar_user_enum_from_cabi(&ret_ty, &raw);
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Tuple(_) => {
                        let is_affine = is_c_abi_affine_tuple_type(&ret_ty, self.defs);
                        let cabi = if is_affine {
                            cabi_affine_tuple_llvm(&ret_ty, self.defs)
                        } else {
                            cabi_scalar_tuple_llvm(&ret_ty, self.defs)
                        };
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(Instruction::call(
                                None,
                                RetType::plain(Type::Void),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            let loaded = self.new_temp();
                            self.ins(Instruction::load(
                                loaded.clone(),
                                Type::named(cabi),
                                slot.clone(),
                            ));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(Instruction::call(
                                Some(raw.clone()),
                                RetType::plain(Type::named(cabi)),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = if is_affine {
                            self.emit_octo_affine_tuple_from_cabi(&ret_ty, &raw)
                        } else {
                            self.emit_octo_scalar_tuple_from_cabi(&ret_ty, &raw)
                        };
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Struct(_) => {
                        let is_affine = is_c_abi_affine_struct_type(&ret_ty, self.defs);
                        let cabi = if is_affine {
                            cabi_affine_struct_llvm(&ret_ty)
                        } else {
                            cabi_scalar_struct_llvm(&ret_ty)
                        };
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(Instruction::call(
                                None,
                                RetType::plain(Type::Void),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            let loaded = self.new_temp();
                            self.ins(Instruction::load(
                                loaded.clone(),
                                Type::named(cabi.clone()),
                                slot.clone(),
                            ));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(Instruction::call(
                                Some(raw.clone()),
                                RetType::plain(Type::named(cabi)),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = if is_affine {
                            self.emit_octo_affine_struct_from_cabi(&ret_ty, &raw)
                        } else {
                            self.emit_octo_scalar_struct_from_cabi(&ret_ty, &raw)
                        };
                        Some(Val { ty: ret_ty, value })
                    }
                    Ty::Vector(..) => {
                        let cabi = cabi_scalar_vector_llvm(&ret_ty);
                        let raw = if let Some(slot) = &sret_slot {
                            self.ins(Instruction::call(
                                None,
                                RetType::plain(Type::Void),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            let loaded = self.new_temp();
                            self.ins(Instruction::load(
                                loaded.clone(),
                                Type::named(cabi.clone()),
                                slot.clone(),
                            ));
                            loaded
                        } else {
                            let raw = self.new_temp();
                            self.ins(Instruction::call(
                                Some(raw.clone()),
                                RetType::plain(Type::named(cabi.clone())),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = self.emit_octo_scalar_vector_from_cabi(&ret_ty, &raw);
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
        if !self.defs.is_copy(ty) {
            // Arm bindings take ownership of every variant field, so the
            // scrutinee local must not be dropped again on reuse (D322).
            self.ins(Instruction::store(
                Type::I1,
                Value::from("false"),
                Value::from(format!("%d{}", scrutinee)),
            ));
        }
        let ll = llvm_ty(ty);
        let tag = self.new_temp();
        self.ins(Instruction::extract_value(
            tag.clone(),
            Type::from(ll.clone()),
            Value::from(scrutinee_val.value.clone()),
            0,
        ));
        let variants = self.defs.variants(ty).unwrap_or_default();
        let merge_label = self.new_label("match_end");
        let last = arms.len().saturating_sub(1);
        let mut any_fallthrough = false;
        for (index, arm) in arms.iter().enumerate() {
            let arm_label = self.new_label("match_arm");
            if index < last {
                let cmp = self.new_temp();
                self.ins(Instruction::icmp(
                    cmp.clone(),
                    CmpPred::Eq,
                    Type::I64,
                    Value::from(tag.clone()),
                    Value::from(arm.variant.clone()),
                ));
                let next_label = self.new_label("match_next");
                self.ins(Instruction::cond_br(
                    Value::from(cmp.clone()),
                    arm_label.clone(),
                    next_label.clone(),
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
                    self.ins(Instruction::br(merge_label.clone()));
                }
                self.begin_block(&next_label);
            } else {
                self.ins(Instruction::br(arm_label.clone()));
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
                    self.ins(Instruction::br(merge_label.clone()));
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
        self.ins(Instruction::extract_value(
            payload.clone(),
            Type::from(ll),
            Value::from(scrutinee_val.value.clone()),
            (arm.variant + 1) as u32,
        ));
        for (index, binding) in arm.bindings.iter().enumerate() {
            let field_ty = fields.get(index).cloned().unwrap_or(Ty::Int);
            let field_ll = llvm_ty(&field_ty);
            let fv = self.new_temp();
            self.ins(Instruction::extract_value(
                fv.clone(),
                Type::from(payload_ll.clone()),
                Value::from(payload.clone()),
                (index) as u32,
            ));
            self.ins(Instruction::store(
                Type::from(field_ll.clone()),
                Value::from(fv.clone()),
                Value::from(format!("%l{}", binding)),
            ));
            if !self.defs.is_copy(&field_ty) {
                self.ins(Instruction::store(
                    Type::I1,
                    Value::from("true"),
                    Value::from(format!("%d{}", binding)),
                ));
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

#[allow(dead_code)]
fn _ty_marker(_: hir::Ty) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mangles_type_keys() {
        assert_eq!(ty_key(&Ty::List(Box::new(Ty::Int))), "L_Int");
        assert_eq!(
            ty_key(&Ty::Result(Box::new(Ty::Int), Box::new(Ty::Str))),
            "R_Int_Str"
        );
        let tuple = Ty::Tuple(vec![Ty::Int, Ty::Str]);
        assert_eq!(ty_key(&tuple), "T_2_Int__Str");
        assert_eq!(llvm_ty_name(&tuple), "%T.T_2_Int__Str");
    }

    #[test]
    fn executable_entry_wrapper_calls_selected_main_symbol() {
        let mut program = crate::compile_to_mir(
            "def main():\n    print(1)\n\ntest \"case\":\n    assert True\n",
            "test.octo",
        )
        .expect("compile test definition");
        let test_function = program.tests[0].function;
        program.main = test_function;
        let symbol = program.functions[test_function as usize].symbol.clone();
        let ir = emit(&program);
        assert!(
            ir.contains(&format!("call void @{symbol}()")),
            "entry wrapper must call the selected main symbol `{symbol}`:\n{ir}"
        );
        assert!(!ir.contains("call void @octo_fn_main()"));
    }

    #[test]
    fn emit_modules_scopes_definitions_and_cross_module_declarations() {
        let program = crate::compile_to_mir(
            "module app\nimport prelude\ndef main():\n    s: Str = \"hi\"\n    print(max(1, 2))\n    print(s)\n",
            "test.octo",
        )
        .expect("compile module importing prelude");
        assert_eq!(
            module_names(&program),
            vec!["app".to_string(), "prelude".to_string()]
        );
        let modules = emit_modules(&program);
        let app = &modules[0].1;
        let prelude = &modules[1].1;
        assert!(modules[0].2.contains("iface octo-iface-v6:"));
        assert!(modules[0].2.contains("import prelude octo-iface-v6:"));
        assert!(modules[1].2.contains("iface octo-iface-v6:"));
        assert!(
            modules[0]
                .3
                .starts_with("octo-module-interface-v6\nmodule app\n")
        );
        assert!(
            modules[1]
                .3
                .starts_with("octo-module-interface-v6\nmodule prelude\n")
        );
        assert!(app.contains("define i32 @main() {"));
        assert!(!prelude.contains("define i32 @main()"));
        assert!(app.contains("declare i64 @octo_fn_m7_prelude_max("));
        assert!(prelude.contains("declare void @octo_fn_main("));
        assert!(prelude.contains("define i64 @octo_fn_m7_prelude_max("));
        assert!(!prelude.contains("define void @octo_fn_main("));
        assert!(app.contains("define internal void @octo_drop_"));
        assert!(prelude.contains("define internal void @octo_drop_"));
    }

    #[test]
    fn emit_library_modules_keeps_cross_module_calls_external_and_helpers_internal() {
        let program = crate::compile_to_mir(
            "module app\nimport prelude\nexport \"C\" def picked() -> Int:\n    return max(1, 2)\n",
            "test.octo",
        )
        .expect("compile multi-module library");
        assert_eq!(
            module_names(&program),
            vec!["app".to_string(), "prelude".to_string()]
        );
        let modules = emit_library_modules(&program);
        let app = &modules[0].1;
        let prelude = &modules[1].1;
        assert!(!app.contains("define i32 @main()"));
        assert!(!prelude.contains("define i32 @main()"));
        assert!(app.contains("define i64 @picked()"));
        assert!(app.contains("define internal i64 @octo_fn_picked()"));
        assert!(app.contains("declare i64 @octo_fn_m7_prelude_max("));
        assert!(prelude.contains("define i64 @octo_fn_m7_prelude_max("));
        assert!(!prelude.contains("define internal i64 @octo_fn_m7_prelude_max("));
        assert!(app.contains("define internal "));
        assert!(prelude.contains("define internal "));
    }

    #[test]
    fn emit_wasm_library_modules_scopes_exports_and_cross_module_calls() {
        let program = crate::compile_to_mir(
            "module app\nimport prelude\nexport \"C\" def picked() -> Int:\n    return max(1, 2)\n",
            "test.octo",
        )
        .expect("compile multi-module wasm library");
        let modules = emit_wasm_library_modules(&program);
        let app = &modules[0].1;
        let prelude = &modules[1].1;
        assert!(app.contains("target triple = \"wasm32-unknown-unknown\""));
        assert!(prelude.contains("target triple = \"wasm32-unknown-unknown\""));
        assert!(!app.contains("define i32 @main()"));
        assert!(!prelude.contains("define i32 @main()"));
        assert!(app.contains("define i64 @picked()"));
        assert!(app.contains("\"wasm-export-name\"=\"picked\""));
        assert!(app.contains("@llvm.used = appending global"));
        assert!(app.contains("@picked"));
        assert!(!app.contains("@octo_fn_m7_prelude_max\""));
        assert!(!prelude.contains("@llvm.used ="));
        assert!(prelude.contains("define i64 @octo_fn_m7_prelude_max("));
        assert!(!prelude.contains("define internal i64 @octo_fn_m7_prelude_max("));
        assert!(app.contains("define internal "));
        assert!(prelude.contains("define internal "));
    }

    #[test]
    fn emits_c_abi_lists_with_scalar_option_and_result_element_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def take_opts(xs: List[Option[Int]]) -> List[Option[Bool]]:\n    return [Some(True)]\n\nextern \"C\":\n    def host_res(xs: List[Result[Int, Bool]]) -> List[Result[Bool, Int]]\n\ndef main():\n    r: List[Result[Int, Bool]] = [Ok(1)]\n    out: List[Result[Bool, Int]] = host_res(r)\n    print(len(out))\n",
            "test.octo",
        )
        .expect("compile scalar-enum list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COption = type { i64, i64 }"));
        assert!(library.contains("%T.O_Bool = type"));
        assert!(library.contains("%T.L_O_Bool = type"));
        assert!(
            library
                .lines()
                .any(|line| line.contains("getelementptr %T.COption, ptr null")),
            "option element array allocation missing"
        );
        assert!(
            library
                .lines()
                .any(|line| line.contains("getelementptr %T.O_Bool, ptr null")),
            "internal option element array allocation missing"
        );
        let executable = emit(&program);
        assert!(executable.contains("%T.CResult = type { i64, i64 }"));
        assert!(executable.contains("%T.R_Int_Bool = type"));
        assert!(executable.contains("%T.R_Bool_Int = type"));
        assert!(
            executable
                .lines()
                .any(|line| line.contains("getelementptr %T.CResult, ptr null")),
            "result element array allocation missing"
        );
        assert!(
            executable
                .lines()
                .any(|line| line.contains("getelementptr %T.R_Int_Bool, ptr null")),
            "internal result element array allocation missing"
        );
    }

    #[test]
    fn emits_c_abi_lists_of_scalar_user_enums() {
        let program = crate::compile_to_mir(
            "enum Shape:\n    Dot\n    Circle(Int)\n    Flag(Bool)\n\nenum Unit:\n    A\n    B\n\nextern \"C\":\n    def host_shapes(xs: List[Shape]) -> List[Shape]\n    def host_nested(xs: List[List[Shape]]) -> List[List[Shape]]\n    def host_opt(x: Option[List[Shape]]) -> Option[List[Shape]]\n    def host_units(xs: List[Unit]) -> List[Unit]\n\nexport \"C\" def echo_shapes(xs: List[Shape]) -> List[Shape]:\n    return xs\n\nexport \"C\" def echo_units(xs: List[Unit]) -> List[Unit]:\n    return xs\n\ndef main():\n    xs: List[Shape] = [Shape.Dot, Shape.Circle(3), Shape.Flag(True)]\n    ys: List[Shape] = host_shapes(xs)\n    print(len(ys))\n    us: List[Unit] = [Unit.A, Unit.B]\n    us2: List[Unit] = host_units(us)\n    print(len(us2))\n",
            "test.octo",
        )
        .expect("compile scalar user enum list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CEnum = type { i64, i64 }"));
        assert!(library.contains("%T.E_Shape = type"));
        assert!(library.contains("%T.E_Unit = type"));
        for elem in ["%T.CEnum", "%T.E_Shape", "%T.E_Unit"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        for symbol in ["host_shapes", "host_nested", "host_units"] {
            assert!(
                library.contains(&format!("declare %T.CList @{symbol}(%T.CList)")),
                "missing extern declaration for {symbol}"
            );
        }
        assert!(library.contains("host_opt"), "missing host_opt extern");
        assert!(library.contains("call %T.CList @host_shapes(%T.CList"));
        assert!(library.contains("call %T.CList @host_units(%T.CList"));
    }

    #[test]
    fn emits_c_abi_wide_scalar_user_enums_and_lists() {
        let program = crate::compile_to_mir(
            "enum Wide:\n    Empty\n    Pair(Int, Bool)\n    Triple(Bool, Int, Int)\n    Quad(Int, Bool, Int, Bool)\n\nextern \"C\":\n    def host_wide(w: Wide) -> Wide\n    def host_wides(xs: List[Wide]) -> List[Wide]\n\nexport \"C\" def echo_wide(w: Wide) -> Wide:\n    return w\n\nexport \"C\" def make_wides() -> List[Wide]:\n    return [Wide.Empty, Wide.Pair(1, True), Wide.Triple(False, 2, 3), Wide.Quad(4, True, 5, False)]\n\ndef main():\n    w: Wide = host_wide(Wide.Pair(1, True))\n    print(1)\n    xs: List[Wide] = host_wides([Wide.Quad(1, True, 2, False)])\n    print(len(xs))\n",
            "test.octo",
        )
        .expect("compile wide scalar user enum C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CEnum_Wide = type { i64, i64, i64, i64, i64 }"));
        assert!(!library.contains("%T.CEnum = type { i64, i64 }"));
        assert!(library.contains("%T.E_Wide = type"));
        assert!(library.contains("declare void @host_wide(ptr sret(%T.CEnum_Wide)"));
        assert!(library.contains("byval(%T.CEnum_Wide)"));
        assert!(library.contains(
            "define void @echo_wide(ptr sret(%T.CEnum_Wide) align 8 %sret, ptr byval(%T.CEnum_Wide)"
        ));
        assert!(library.contains("call void @host_wide(ptr sret(%T.CEnum_Wide)"));
        assert!(library.contains("call %T.CList @host_wides(%T.CList"));
        assert!(
            library
                .lines()
                .any(|line| line.contains("getelementptr %T.CEnum_Wide, ptr null"))
        );
        let executable = emit(&program);
        assert!(executable.contains("%T.CEnum_Wide = type { i64, i64, i64, i64, i64 }"));
        assert!(executable.contains("call void @host_wide(ptr sret(%T.CEnum_Wide)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CEnum_Wide = type { i64, i64, i64, i64, i64 }"));
    }

    #[test]
    fn emits_c_abi_lists_of_affine_user_enums() {
        let program = crate::compile_to_mir(
            "enum Msg:\n    Blank\n    Count(Int)\n    Flag(Bool)\n    Text(Str)\n\nextern \"C\":\n    def host_msgs(xs: List[Msg]) -> List[Msg]\n    def host_nested(xs: List[List[Msg]]) -> List[List[Msg]]\n    def host_opt(x: Option[List[Msg]]) -> Option[List[Msg]]\n\nexport \"C\" def echo_msgs(xs: List[Msg]) -> List[Msg]:\n    return xs\n\nexport \"C\" def make_msgs() -> List[Msg]:\n    return [Msg.Text(\"ab\" + \"c\"), Msg.Count(4), Msg.Flag(True), Msg.Blank]\n\ndef main():\n    xs: List[Msg] = [Msg.Text(\"x\" + \"y\"), Msg.Blank]\n    ys: List[Msg] = host_msgs(xs)\n    print(len(ys))\n",
            "test.octo",
        )
        .expect("compile affine user enum list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CEnumAffine = type { i64, i64, i64 }"));
        assert!(!library.contains("%T.CEnum = type"));
        assert!(library.contains("%T.E_Msg = type"));
        for elem in ["%T.CEnumAffine", "%T.E_Msg"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("inttoptr i64"));
        assert!(library.contains("ptrtoint ptr"));
        assert!(library.contains("call ptr @octo_str_clone"));
        for symbol in ["host_msgs", "host_nested", "echo_msgs", "make_msgs"] {
            assert!(library.contains(symbol), "missing symbol {symbol}");
        }
        assert!(library.contains("declare %T.CList @host_msgs(%T.CList)"));
        assert!(library.contains("call %T.CList @host_msgs(%T.CList"));
        assert!(library.contains("define %T.CList @echo_msgs(%T.CList %arg0)"));
    }

    #[test]
    fn emits_c_abi_scalar_user_enum_values() {
        let program = crate::compile_to_mir(
            "enum Shape:\n    Dot\n    Circle(Int)\n    Flag(Bool)\n\nextern \"C\":\n    def host_shape(x: Shape) -> Shape\n\nexport \"C\" def echo_shape(x: Shape) -> Shape:\n    return x\n\ndef main():\n    y: Shape = host_shape(Shape.Circle(1))\n    match y:\n        case Shape.Dot:\n            print(0)\n        case Shape.Circle(v):\n            print(v)\n        case Shape.Flag(b):\n            if b:\n                print(1)\n            else:\n                print(2)\n",
            "test.octo",
        )
        .expect("compile scalar user enum value C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CEnum = type { i64, i64 }"));
        assert!(library.contains("%T.E_Shape = type"));
        assert!(library.contains("declare %T.CEnum @host_shape(%T.CEnum)"));
        assert!(library.contains("define %T.CEnum @echo_shape(%T.CEnum %arg0)"));
        assert!(library.contains("call %T.CEnum @host_shape(%T.CEnum"));
    }

    #[test]
    fn emits_c_abi_scalar_tuple_values() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_pair(x: (Int, Bool)) -> (Bool, Int)\n    def host_triple(x: (Int, Bool, Int)) -> (Bool, Int, Bool)\n    def host_quad(x: (Int, Bool, Int, Bool)) -> (Int, Bool, Int, Bool)\n\nexport \"C\" def echo_pair(x: (Int, Bool)) -> (Int, Bool):\n    return x\n\nexport \"C\" def flip_pair(x: (Bool, Bool)) -> (Bool, Bool):\n    return (x.1, x.0)\n\nexport \"C\" def echo_triple(x: (Int, Bool, Int)) -> (Int, Bool, Int):\n    return x\n\nexport \"C\" def echo_quad(x: (Int, Bool, Int, Bool)) -> (Int, Bool, Int, Bool):\n    return x\n\ndef main():\n    y: (Bool, Int) = host_pair((1, True))\n    if y.0:\n        print(y.1)\n    t: (Bool, Int, Bool) = host_triple((1, True, 2))\n    print(t.1)\n    q: (Int, Bool, Int, Bool) = host_quad((1, True, 2, False))\n    print(q.2)\n",
            "test.octo",
        )
        .expect("compile scalar tuple C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CTuple4 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.T_2_Int__Bool = type { i64, i1 }"));
        assert!(library.contains("%T.T_3_Int__Bool__Int = type"));
        assert!(library.contains("%T.T_4_Int__Bool__Int__Bool = type"));
        assert!(!library.contains("%T.CEnum"));
        assert!(!library.contains("sret(%T.CTuple2)"));
        assert!(!library.contains("byval(%T.CTuple2)"));
        assert!(library.contains("declare %T.CTuple2 @host_pair(%T.CTuple2)"));
        assert!(library.contains("define %T.CTuple2 @echo_pair(%T.CTuple2 %arg0)"));
        assert!(library.contains("call %T.CTuple2 @host_pair(%T.CTuple2"));
        assert!(library.contains("declare void @host_triple(ptr sret(%T.CTuple3)"));
        assert!(library.contains("declare void @host_quad(ptr sret(%T.CTuple4)"));
        assert!(library.contains("byval(%T.CTuple3)"));
        assert!(library.contains("byval(%T.CTuple4)"));
        assert!(library.contains(
            "define void @echo_triple(ptr sret(%T.CTuple3) align 8 %sret, ptr byval(%T.CTuple3)"
        ));
        assert!(library.contains(
            "define void @echo_quad(ptr sret(%T.CTuple4) align 8 %sret, ptr byval(%T.CTuple4)"
        ));
        assert!(library.contains("call void @host_triple(ptr sret(%T.CTuple3)"));
        assert!(library.contains("call void @host_quad(ptr sret(%T.CTuple4)"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(executable.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(executable.contains("%T.CTuple4 = type { i64, i64, i64, i64 }"));
        assert!(executable.contains("call void @host_triple(ptr sret(%T.CTuple3)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(wasm_library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CTuple4 = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CTuple2 @host_pair(%T.CTuple2)"));
        assert!(wasm_library.contains("define %T.CTuple2 @echo_pair(%T.CTuple2 %arg0)"));
        assert!(wasm_library.contains("declare %T.CTuple3 @host_triple(%T.CTuple3)"));
        assert!(wasm_library.contains("define %T.CTuple3 @echo_triple(%T.CTuple3 %arg0)"));
        assert!(wasm_library.contains("declare %T.CTuple4 @host_quad(%T.CTuple4)"));
        assert!(wasm_library.contains("define %T.CTuple4 @echo_quad(%T.CTuple4 %arg0)"));
    }

    #[test]
    fn emits_c_abi_nested_scalar_tuple_values() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_nested(x: (Int, (Bool, Int))) -> ((Bool, Int), Int)\n    def host_nested_rows(xs: List[(Int, (Bool, Int))]) -> List[((Bool, Int), Int)]\n    def host_nested_opt(x: Option[(Int, (Bool, Int))]) -> Option[((Bool, Int), Int)]\n    def host_nested_res(x: Result[(Int, (Bool, Int)), ((Bool, Int), Int)]) -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]\n\nexport \"C\" def echo_nested(x: (Int, (Bool, Int))) -> (Int, (Bool, Int)):\n    return x\n\nexport \"C\" def make_nested() -> ((Int, Bool), (Bool, Int)):\n    return ((1, True), (False, 7))\n\nexport \"C\" def echo_nested_rows(xs: List[(Int, (Bool, Int))]) -> List[(Int, (Bool, Int))]:\n    return xs\n\nexport \"C\" def echo_nested_opt(x: Option[(Int, (Bool, Int))]) -> Option[(Int, (Bool, Int))]:\n    return x\n\nexport \"C\" def echo_nested_res(x: Result[(Int, (Bool, Int)), ((Bool, Int), Int)]) -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]:\n    return x\n\nexport \"C\" def echo_nested4_opt(x: Option[((Int, Bool), (Bool, Int))]) -> Option[((Int, Bool), (Bool, Int))]:\n    return x\n\ndef main():\n    y: ((Bool, Int), Int) = host_nested((1, (True, 2)))\n    print(y.1)\n",
            "test.octo",
        )
        .expect("compile nested scalar tuple C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CTuple4 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.T_2_Int__T_2_Bool__Int = type { i64, %T.T_2_Bool__Int }"));
        assert!(library.contains("%T.T_2_Bool__Int = type { i1, i64 }"));
        assert!(library.contains("%T.T_2_T_2_Int__Bool__T_2_Bool__Int"));
        assert!(library.contains("%T.COptionTuple_3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionTuple_4 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_3_3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("declare void @host_nested(ptr sret(%T.CTuple3)"));
        assert!(library.contains("byval(%T.CTuple3)"));
        assert!(library.contains("define void @echo_nested(ptr sret(%T.CTuple3)"));
        assert!(library.contains("byval(%T.CTuple3)"));
        assert!(library.contains("define void @make_nested(ptr sret(%T.CTuple4)"));
        assert!(library.contains("declare %T.CList @host_nested_rows(%T.CList)"));
        assert!(library.contains("define %T.CList @echo_nested_rows(%T.CList %arg0)"));
        assert!(library.contains("define void @echo_nested_opt(ptr sret(%T.COptionTuple_3)"));
        assert!(library.contains("define void @echo_nested_res(ptr sret(%T.CResultTuple_3_3)"));
        assert!(library.contains("define void @echo_nested4_opt(ptr sret(%T.COptionTuple_4)"));
        assert!(library.contains("extractvalue %T.T_2_Int__T_2_Bool__Int"));
        assert!(library.contains("extractvalue %T.T_2_Bool__Int"));
        assert!(library.contains("insertvalue %T.T_2_Bool__Int"));
        assert!(library.contains("insertvalue %T.T_2_Int__T_2_Bool__Int"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(executable.contains("call void @host_nested(ptr sret(%T.CTuple3)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CTuple4 = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.COptionTuple_3 = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CTuple3 @host_nested(%T.CTuple3)"));
        assert!(wasm_library.contains("define %T.CTuple3 @echo_nested(%T.CTuple3 %arg0)"));
        assert!(wasm_library.contains("define %T.CTuple4 @make_nested()"));
    }

    #[test]
    fn emits_c_abi_scalar_struct_values() {
        let program = crate::compile_to_mir(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nstruct Triple:\n    a: Int\n    b: Bool\n    c: Int\n\nstruct Quad:\n    a: Int\n    b: Bool\n    c: Int\n    d: Bool\n\nextern \"C\":\n    def host_point(p: Point) -> Point\n    def host_triple(t: Triple) -> Triple\n    def host_quad(q: Quad) -> Quad\n\nexport \"C\" def echo_point(p: Point) -> Point:\n    return p\n\nexport \"C\" def make_flag(f: Flag) -> Flag:\n    return f\n\nexport \"C\" def echo_triple(t: Triple) -> Triple:\n    return t\n\nexport \"C\" def echo_quad(q: Quad) -> Quad:\n    return q\n\ndef main():\n    p: Point = host_point(Point(1, True))\n    print(p.x)\n    t: Triple = host_triple(Triple(1, True, 2))\n    print(t.a)\n    q: Quad = host_quad(Quad(1, True, 2, False))\n    print(q.c)\n",
            "test.octo",
        )
        .expect("compile scalar struct C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(library.contains("%T.CStruct_Flag = type { i64, i64 }"));
        assert!(library.contains("%T.CStruct_Triple = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CStruct_Quad = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.S_Point = type { i64, i1 }"));
        assert!(library.contains("%T.S_Flag = type { i1 }"));
        assert!(library.contains("%T.S_Triple = type { i64, i1, i64 }"));
        assert!(library.contains("%T.S_Quad = type { i64, i1, i64, i1 }"));
        assert!(!library.contains("sret(%T.CStruct_Point)"));
        assert!(!library.contains("byval(%T.CStruct_Point)"));
        assert!(library.contains("declare %T.CStruct_Point @host_point(%T.CStruct_Point)"));
        assert!(library.contains("call %T.CStruct_Point @host_point(%T.CStruct_Point"));
        assert!(library.contains("define %T.CStruct_Point @echo_point(%T.CStruct_Point %arg0)"));
        assert!(library.contains("define %T.CStruct_Flag @make_flag(%T.CStruct_Flag %arg0)"));
        assert!(library.contains("declare void @host_triple(ptr sret(%T.CStruct_Triple)"));
        assert!(library.contains("declare void @host_quad(ptr sret(%T.CStruct_Quad)"));
        assert!(library.contains("byval(%T.CStruct_Triple)"));
        assert!(library.contains("byval(%T.CStruct_Quad)"));
        assert!(library.contains(
            "define void @echo_triple(ptr sret(%T.CStruct_Triple) align 8 %sret, ptr byval(%T.CStruct_Triple)"
        ));
        assert!(library.contains(
            "define void @echo_quad(ptr sret(%T.CStruct_Quad) align 8 %sret, ptr byval(%T.CStruct_Quad)"
        ));
        assert!(library.contains("call void @host_triple(ptr sret(%T.CStruct_Triple)"));
        assert!(library.contains("call void @host_quad(ptr sret(%T.CStruct_Quad)"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(executable.contains("%T.CStruct_Triple = type { i64, i64, i64 }"));
        assert!(executable.contains("%T.CStruct_Quad = type { i64, i64, i64, i64 }"));
        assert!(executable.contains("call %T.CStruct_Point @host_point(%T.CStruct_Point"));
        assert!(executable.contains("call void @host_triple(ptr sret(%T.CStruct_Triple)"));
        assert!(executable.contains("call void @host_quad(ptr sret(%T.CStruct_Quad)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(wasm_library.contains("%T.CStruct_Triple = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CStruct_Quad = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CStruct_Point @host_point(%T.CStruct_Point)"));
        assert!(
            wasm_library.contains("define %T.CStruct_Point @echo_point(%T.CStruct_Point %arg0)")
        );
        assert!(wasm_library.contains("define %T.CStruct_Flag @make_flag(%T.CStruct_Flag %arg0)"));
        assert!(wasm_library.contains("declare %T.CStruct_Triple @host_triple(%T.CStruct_Triple)"));
        assert!(
            wasm_library.contains("define %T.CStruct_Triple @echo_triple(%T.CStruct_Triple %arg0)")
        );
        assert!(wasm_library.contains("declare %T.CStruct_Quad @host_quad(%T.CStruct_Quad)"));
        assert!(wasm_library.contains("define %T.CStruct_Quad @echo_quad(%T.CStruct_Quad %arg0)"));
    }

    #[test]
    fn emits_c_abi_nested_scalar_struct_field_values_and_rows() {
        let program = crate::compile_to_mir(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct Pair:\n    x: (Int, Bool)\n    y: Vector[Int, 3]\n\nstruct S:\n    p: Pair\n    q: Bool\n    z: Int\n\nstruct S1:\n    o: Inner\n\nstruct S2:\n    o: Inner\n    t: (Int, Bool)\n\nstruct S3:\n    v: Vector[Bool, 2]\n\nextern \"C\":\n    def host_s(x: S) -> S\n    def host_opt(x: Option[S]) -> Option[S]\n    def host_res(x: Result[S, S]) -> Result[S, S]\n    def host_rows(xs: List[S]) -> List[S]\n    def host_s1(x: S1) -> S1\n    def host_s2(x: S2) -> S2\n    def host_s3(x: S3) -> S3\n\nexport \"C\" def s_echo(x: S) -> S:\n    return x\n\nexport \"C\" def s_make() -> S:\n    return S(Pair((7, True), [1, 2, 3]), False, 9)\n\nexport \"C\" def s_sum(x: S) -> Int:\n    t: Int = x.p.x.0\n    if x.p.x.1:\n        t += 10\n    t += x.p.y[0] + x.p.y[1] + x.p.y[2]\n    return t + x.z\n\nexport \"C\" def os_echo(x: Option[S]) -> Option[S]:\n    return x\n\nexport \"C\" def rs_echo(x: Result[S, S]) -> Result[S, S]:\n    return x\n\nexport \"C\" def rows_echo(xs: List[S]) -> List[S]:\n    return xs\n\nexport \"C\" def s1_echo(x: S1) -> S1:\n    return x\n\nexport \"C\" def s2_echo(x: S2) -> S2:\n    return x\n\nexport \"C\" def s3_echo(x: S3) -> S3:\n    return x\n\nexport \"C\" def s3_make() -> S3:\n    return S3([True, False])\n\ndef main():\n    s: S = host_s(S(Pair((1, True), [2, 3, 4]), False, 5))\n    print(s_sum(s))\n    o: Option[S] = host_opt(Some(S(Pair((1, True), [2, 3, 4]), False, 5)))\n    match o:\n        case Some(v):\n            print(v.z)\n        case None:\n            print(-1)\n    r: Result[S, S] = host_res(Ok(S(Pair((1, True), [2, 3, 4]), False, 5)))\n    match r:\n        case Ok(v):\n            print(v.z)\n        case Err(e):\n            print(e.z)\n    rows: List[S] = host_rows([S(Pair((1, True), [2, 3, 4]), False, 5)])\n    print(len(rows))\n    a: S1 = host_s1(S1(Inner(1, True)))\n    print(a.o.a)\n    b: S2 = host_s2(S2(Inner(1, True), (2, False)))\n    print(b.o.a)\n    c: S3 = host_s3(S3([True, False]))\n    if c.v[0]:\n        print(1)\n",
            "test.octo",
        )
        .expect("compile nested scalar struct fields C ABI fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CStruct_Inner = type { i64, i64 }",
            "%T.CStruct_Pair = type { i64, i64, i64, i64, i64 }",
            "%T.CStruct_S = type { i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStruct_S1 = type { i64, i64 }",
            "%T.CStruct_S2 = type { i64, i64, i64, i64 }",
            "%T.CStruct_S3 = type { i64, i64 }",
            "%T.CTuple2 = type { i64, i64 }",
            "%T.CVector_2 = type { i64, i64 }",
            "%T.CVector_3 = type { i64, i64, i64 }",
            "%T.COptionStruct_S = type { i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultStruct_S_S = type { i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.S_Inner = type { i64, i1 }",
            "%T.S_Pair = type { %T.T_2_Int__Bool, <3 x i64> }",
            "%T.S_S = type { %T.S_Pair, i1, i64 }",
            "%T.S_S1 = type { %T.S_Inner }",
            "%T.S_S2 = type { %T.S_Inner, %T.T_2_Int__Bool }",
            "%T.S_S3 = type { <2 x i1> }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(library.contains(
            "declare void @host_s(ptr sret(%T.CStruct_S) align 8, ptr byval(%T.CStruct_S) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_s2(ptr sret(%T.CStruct_S2) align 8, ptr byval(%T.CStruct_S2) align 8)"
        ));
        assert!(library.contains("declare %T.CStruct_S1 @host_s1(%T.CStruct_S1)"));
        assert!(library.contains("declare %T.CStruct_S3 @host_s3(%T.CStruct_S3)"));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains(
            "define void @s_echo(ptr sret(%T.CStruct_S) align 8 %sret, ptr byval(%T.CStruct_S) align 8 %arg0)"
        ));
        assert!(library.contains("define i64 @s_sum(ptr byval(%T.CStruct_S) align 8 %arg0)"));
        assert!(library.contains("define %T.CStruct_S1 @s1_echo(%T.CStruct_S1 %arg0)"));
        assert!(library.contains(
            "define void @s2_echo(ptr sret(%T.CStruct_S2) align 8 %sret, ptr byval(%T.CStruct_S2) align 8 %arg0)"
        ));
        assert!(library.contains("define %T.CStruct_S3 @s3_echo(%T.CStruct_S3 %arg0)"));
        assert!(library.contains("define %T.CStruct_S3 @s3_make()"));
        assert!(library.contains("call void @host_s(ptr sret(%T.CStruct_S)"));
        assert!(library.contains("call void @host_s2(ptr sret(%T.CStruct_S2)"));
        assert!(library.contains("%T.CStruct_S1 @host_s1("));
        assert!(library.contains("%T.CStruct_S3 @host_s3("));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CStruct_S = type { i64, i64, i64, i64, i64, i64, i64 }"));
        assert!(executable.contains("call void @host_s(ptr sret(%T.CStruct_S)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CStruct_S = type { i64, i64, i64, i64, i64, i64, i64 }"));
        assert!(wasm_library.contains(
            "define %T.CStruct_S1 @s1_echo(%T.CStruct_S1 %arg0) \"wasm-export-name\"=\"s1_echo\""
        ));
        assert!(wasm_library.contains(
            "define %T.CStruct_S2 @s2_echo(%T.CStruct_S2 %arg0) \"wasm-export-name\"=\"s2_echo\""
        ));
        assert!(wasm_library.contains(
            "define %T.CStruct_S3 @s3_echo(%T.CStruct_S3 %arg0) \"wasm-export-name\"=\"s3_echo\""
        ));
    }

    #[test]
    fn emits_c_abi_nested_scalar_enum_field_values() {
        let program = crate::compile_to_mir(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct Pair:\n    x: (Int, Bool)\n    y: Vector[Int, 3]\n\nstruct S:\n    p: Pair\n    z: Bool\n\nenum E:\n    Empty\n    Flat(Int, Bool)\n    Nested(Inner, Int)\n    Tup((Int, Bool, Int))\n    Vec(Vector[Bool, 2])\n    Big(S, Bool)\n\nextern \"C\":\n    def host_e(x: E) -> E\n    def host_opt(x: Option[E]) -> Option[E]\n    def host_res(x: Result[E, E]) -> Result[E, E]\n    def host_rows(xs: List[E]) -> List[E]\n\nexport \"C\" def e_echo(x: E) -> E:\n    return x\n\nexport \"C\" def e_make() -> E:\n    return E.Big(S(Pair((7, True), [1, 2, 3]), False), True)\n\nexport \"C\" def e_sum(x: E) -> Int:\n    match x:\n        case E.Empty:\n            return 0\n        case E.Flat(a, b):\n            if b:\n                return a + 1\n            return a\n        case E.Nested(i, n):\n            return i.a + n\n        case E.Tup(t):\n            return t.0 + t.2\n        case E.Vec(v):\n            if v[0]:\n                return 1\n            return 0\n        case E.Big(s, f):\n            t: Int = s.p.x.0 + s.p.y[0] + s.p.y[1] + s.p.y[2]\n            if s.z:\n                t += 10\n            if f:\n                t += 100\n            return t\n\nexport \"C\" def oe_echo(x: Option[E]) -> Option[E]:\n    return x\n\nexport \"C\" def re_echo(x: Result[E, E]) -> Result[E, E]:\n    return x\n\nexport \"C\" def rows_echo(xs: List[E]) -> List[E]:\n    return xs\n\ndef main():\n    e: E = host_e(E.Big(S(Pair((1, True), [2, 3, 4]), False), True))\n    print(e_sum(e))\n    o: Option[E] = host_opt(Some(E.Flat(5, True)))\n    match o:\n        case Some(v):\n            print(e_sum(v))\n        case None:\n            print(-1)\n    r: Result[E, E] = host_res(Ok(E.Flat(5, False)))\n    match r:\n        case Ok(v):\n            print(e_sum(v))\n        case Err(err):\n            print(-2)\n    rows: List[E] = host_rows([E.Vec([True, False])])\n    print(len(rows))\n",
            "test.octo",
        )
        .expect("compile nested scalar enum fields C ABI fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CEnum_E = type { i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_E = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_E_E = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStruct_Inner = type { i64, i64 }",
            "%T.CStruct_Pair = type { i64, i64, i64, i64, i64 }",
            "%T.CStruct_S = type { i64, i64, i64, i64, i64, i64 }",
            "%T.CTuple2 = type { i64, i64 }",
            "%T.CTuple3 = type { i64, i64, i64 }",
            "%T.CVector_2 = type { i64, i64 }",
            "%T.CVector_3 = type { i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(library.contains(
            "declare void @host_e(ptr sret(%T.CEnum_E) align 8, ptr byval(%T.CEnum_E) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_opt(ptr sret(%T.COptionEnum_E) align 8, ptr byval(%T.COptionEnum_E) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_res(ptr sret(%T.CResultEnum_E_E) align 8, ptr byval(%T.CResultEnum_E_E) align 8)"
        ));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains(
            "define void @e_echo(ptr sret(%T.CEnum_E) align 8 %sret, ptr byval(%T.CEnum_E) align 8 %arg0)"
        ));
        assert!(library.contains("define void @e_make(ptr sret(%T.CEnum_E) align 8 %sret)"));
        assert!(library.contains("define i64 @e_sum(ptr byval(%T.CEnum_E) align 8 %arg0)"));
        assert!(library.contains("define void @oe_echo(ptr sret(%T.COptionEnum_E)"));
        assert!(library.contains("define void @re_echo(ptr sret(%T.CResultEnum_E_E)"));
        assert!(library.contains("define %T.CList @rows_echo(%T.CList %arg0)"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(
            executable.contains("%T.CEnum_E = type { i64, i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(executable.contains("call void @host_e(ptr sret(%T.CEnum_E)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library.contains("%T.CEnum_E = type { i64, i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(wasm_library.contains("\"wasm-export-name\"=\"e_echo\""));
    }

    #[test]
    fn emits_c_abi_scalar_vector_values() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_v1(x: Vector[Int, 1]) -> Vector[Int, 1]\n    def host_v2(x: Vector[Bool, 2]) -> Vector[Bool, 2]\n    def host_v4(x: Vector[Int, 4]) -> Vector[Int, 4]\n\nexport \"C\" def echo_v1(x: Vector[Int, 1]) -> Vector[Int, 1]:\n    return x\n\nexport \"C\" def echo_v4(x: Vector[Int, 4]) -> Vector[Int, 4]:\n    return x\n\nexport \"C\" def flip_b4(x: Vector[Bool, 4]) -> Vector[Bool, 4]:\n    return x\n\ndef main():\n    a: Vector[Int, 1] = host_v1([5])\n    print(a.lane(0))\n    b: Vector[Bool, 2] = host_v2([True, False])\n    if b.lane(0):\n        print(1)\n    c: Vector[Int, 4] = host_v4([1, 2, 3, 4])\n    print(c.lane(3))\n",
            "test.octo",
        )
        .expect("compile scalar vector C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CVector_1 = type { i64 }"));
        assert!(library.contains("%T.CVector_2 = type { i64, i64 }"));
        assert!(library.contains("%T.CVector_4 = type { i64, i64, i64, i64 }"));
        assert!(!library.contains("%T.CTuple2 = type"));
        assert!(!library.contains("%T.CStruct_"));
        assert!(library.contains("declare %T.CVector_1 @host_v1(%T.CVector_1)"));
        assert!(library.contains("declare %T.CVector_2 @host_v2(%T.CVector_2)"));
        assert!(library.contains("declare void @host_v4(ptr sret(%T.CVector_4)"));
        assert!(library.contains("byval(%T.CVector_4)"));
        assert!(library.contains("define %T.CVector_1 @echo_v1(%T.CVector_1 %arg0)"));
        assert!(library.contains(
            "define void @echo_v4(ptr sret(%T.CVector_4) align 8 %sret, ptr byval(%T.CVector_4)"
        ));
        assert!(library.contains(
            "define void @flip_b4(ptr sret(%T.CVector_4) align 8 %sret, ptr byval(%T.CVector_4)"
        ));
        assert!(library.contains("call %T.CVector_2 @host_v2(%T.CVector_2"));
        assert!(library.contains("call void @host_v4(ptr sret(%T.CVector_4)"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CVector_4 = type { i64, i64, i64, i64 }"));
        assert!(executable.contains("call void @host_v4(ptr sret(%T.CVector_4)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CVector_1 = type { i64 }"));
        assert!(wasm_library.contains("declare %T.CVector_2 @host_v2(%T.CVector_2)"));
    }

    #[test]
    fn emits_c_abi_lists_of_scalar_vectors() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_vecs(xs: List[Vector[Int, 3]]) -> List[Vector[Int, 3]]\n    def host_nested(xs: List[List[Vector[Bool, 2]]]) -> List[List[Vector[Bool, 2]]]\n\nexport \"C\" def echo_vecs(xs: List[Vector[Int, 3]]) -> List[Vector[Int, 3]]:\n    return xs\n\nexport \"C\" def make_bools() -> List[Vector[Bool, 2]]:\n    return [[True, False], [False, True]]\n\ndef main():\n    xs: List[Vector[Int, 3]] = [[1, 2, 3]]\n    ys: List[Vector[Int, 3]] = host_vecs(xs)\n    print(len(ys))\n    ns: List[List[Vector[Bool, 2]]] = [[[True, False]]]\n    n2: List[List[Vector[Bool, 2]]] = host_nested(ns)\n    print(len(n2))\n",
            "test.octo",
        )
        .expect("compile scalar vector list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CVector_2 = type { i64, i64 }"));
        assert!(library.contains("%T.CVector_3 = type { i64, i64, i64 }"));
        for elem in ["%T.CVector_2", "%T.CVector_3"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_vecs(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_nested(%T.CList)"));
        assert!(library.contains("define %T.CList @echo_vecs(%T.CList %arg0)"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CVector_3 = type { i64, i64, i64 }"));
        assert!(executable.contains("call %T.CList @host_vecs(%T.CList"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CVector_2 = type { i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CList @host_vecs(%T.CList)"));
    }

    #[test]
    fn emits_c_abi_lists_of_scalar_structs() {
        let program = crate::compile_to_mir(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nstruct Triple:\n    a: Int\n    b: Bool\n    c: Int\n\nextern \"C\":\n    def host_points(xs: List[Point]) -> List[Point]\n    def host_flags(xs: List[Flag]) -> List[Flag]\n    def host_nested(xs: List[List[Point]]) -> List[List[Point]]\n    def host_opt(x: Option[List[Point]]) -> Option[List[Point]]\n    def host_triples(xs: List[Triple]) -> List[Triple]\n\nexport \"C\" def echo_points(xs: List[Point]) -> List[Point]:\n    return xs\n\nexport \"C\" def make_points() -> List[Point]:\n    return [Point(4, True), Point(-2, False)]\n\nexport \"C\" def echo_triples(xs: List[Triple]) -> List[Triple]:\n    return xs\n\ndef main():\n    xs: List[Point] = [Point(1, True)]\n    ys: List[Point] = host_points(xs)\n    print(len(ys))\n    fs: List[Flag] = host_flags([Flag(True)])\n    print(len(fs))\n    ns: List[List[Point]] = [[Point(1, False)]]\n    n2: List[List[Point]] = host_nested(ns)\n    print(len(n2))\n    os: Option[List[Point]] = Some([Point(2, True)])\n    o2: Option[List[Point]] = host_opt(os)\n    match o2:\n        case Some(vs):\n            print(len(vs))\n        case None:\n            print(-1)\n    ts: List[Triple] = [Triple(1, True, 2)]\n    t2: List[Triple] = host_triples(ts)\n    print(len(t2))\n",
            "test.octo",
        )
        .expect("compile scalar struct list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(library.contains("%T.CStruct_Flag = type { i64, i64 }"));
        assert!(library.contains("%T.CStruct_Triple = type { i64, i64, i64 }"));
        assert!(library.contains("%T.S_Point = type { i64, i1 }"));
        assert!(library.contains("%T.S_Flag = type { i1 }"));
        assert!(library.contains("%T.S_Triple = type { i64, i1, i64 }"));
        assert!(library.contains("%T.COptionList = type"));
        for elem in [
            "%T.CStruct_Point",
            "%T.CStruct_Flag",
            "%T.CStruct_Triple",
            "%T.S_Point",
            "%T.S_Flag",
            "%T.S_Triple",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_points(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_flags(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_nested(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_triples(%T.CList)"));
        assert!(library.contains("@host_opt"));
        assert!(library.contains("define %T.CList @echo_points(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @echo_triples(%T.CList %arg0)"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(executable.contains("%T.CStruct_Triple = type { i64, i64, i64 }"));
        assert!(executable.contains("call %T.CList @host_points(%T.CList"));
        assert!(executable.contains("call %T.CList @host_triples(%T.CList"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CList @host_points(%T.CList)"));
        assert!(wasm_library.contains("declare %T.CList @host_triples(%T.CList)"));
    }

    #[test]
    fn emits_c_abi_lists_of_scalar_tuples() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_pairs(xs: List[(Int, Bool)]) -> List[(Bool, Int)]\n    def host_triples(xs: List[(Int, Bool, Int)]) -> List[(Bool, Int, Bool)]\n    def host_nested(xs: List[List[(Bool, Bool)]]) -> List[List[(Bool, Bool)]]\n    def host_opt(x: Option[List[(Int, Int)]]) -> Option[List[(Int, Int)]]\n\nexport \"C\" def echo_pairs(xs: List[(Int, Bool)]) -> List[(Int, Bool)]:\n    return xs\n\nexport \"C\" def echo_triples(xs: List[(Int, Bool, Int)]) -> List[(Int, Bool, Int)]:\n    return xs\n\nexport \"C\" def make_pairs() -> List[(Bool, Int)]:\n    return [(True, 7), (False, 2)]\n\ndef main():\n    xs: List[(Int, Bool)] = [(1, True)]\n    ys: List[(Bool, Int)] = host_pairs(xs)\n    print(len(ys))\n    ts: List[(Int, Bool, Int)] = [(1, True, 2)]\n    t2: List[(Bool, Int, Bool)] = host_triples(ts)\n    print(len(t2))\n    ns: List[List[(Bool, Bool)]] = [[(True, False)]]\n    n2: List[List[(Bool, Bool)]] = host_nested(ns)\n    print(len(n2))\n    os: Option[List[(Int, Int)]] = Some([(1, 2)])\n    o2: Option[List[(Int, Int)]] = host_opt(os)\n    match o2:\n        case Some(vs):\n            print(len(vs))\n        case None:\n            print(-1)\n",
            "test.octo",
        )
        .expect("compile scalar tuple list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.T_3_Int__Bool__Int = type"));
        assert!(
            library
                .lines()
                .any(|line| line.contains("getelementptr %T.CTuple3, ptr null")),
            "missing list element array allocation for %T.CTuple3"
        );
        assert!(library.contains("declare %T.CList @host_triples(%T.CList)"));
        assert!(library.contains("define %T.CList @echo_triples(%T.CList %arg0)"));
        assert!(library.contains("%T.T_2_Int__Bool = type { i64, i1 }"));
        assert!(library.contains("%T.T_2_Bool__Int = type { i1, i64 }"));
        assert!(library.contains("%T.T_2_Bool__Bool = type { i1, i1 }"));
        assert!(!library.contains("%T.CEnum = type"));
        assert!(!library.contains("%T.CEnumAffine = type"));
        for elem in [
            "%T.CTuple2",
            "%T.T_2_Int__Bool",
            "%T.T_2_Bool__Int",
            "%T.T_2_Bool__Bool",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_pairs(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_nested(%T.CList)"));
        assert!(library.contains("@host_opt"));
        assert!(library.contains("%T.COptionList"));
        assert!(library.contains("define %T.CList @echo_pairs(%T.CList %arg0)"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(executable.contains("call %T.CList @host_pairs(%T.CList"));
    }

    #[test]
    fn emits_c_abi_tuple_option_and_result_values() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_opt(x: Option[(Int, Bool)]) -> Option[(Bool, Int)]\n    def host_res(x: Result[(Int, Bool), (Bool, Int)]) -> Result[(Int, Int), (Int, Int)]\n\nexport \"C\" def echo_opt(x: Option[(Int, Bool)]) -> Option[(Int, Bool)]:\n    return x\n\nexport \"C\" def make_opt() -> Option[(Bool, Int)]:\n    return Some((True, 7))\n\nexport \"C\" def echo_res(x: Result[(Int, Bool), (Bool, Int)]) -> Result[(Int, Bool), (Bool, Int)]:\n    return x\n\nexport \"C\" def make_res() -> Result[(Bool, Int), (Int, Bool)]:\n    return Err((5, True))\n\ndef main():\n    o: Option[(Int, Bool)] = Some((1, True))\n    p: Option[(Bool, Int)] = host_opt(o)\n    match p:\n        case Some(v):\n            print(v.1)\n        case None:\n            print(-1)\n    r: Result[(Int, Bool), (Bool, Int)] = Ok((2, False))\n    q: Result[(Int, Int), (Int, Int)] = host_res(r)\n    match q:\n        case Ok(v):\n            print(v.1 + 1)\n        case Err(e):\n            print(e.0)\n",
            "test.octo",
        )
        .expect("compile tuple option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(library.contains("%T.COptionTuple = type { i64, %T.CTuple2 }"));
        assert!(library.contains("%T.CResultTuple = type { i64, %T.CTuple2 }"));
        assert!(library.contains("%T.T_2_Int__Bool = type { i64, i1 }"));
        assert!(library.contains("%T.O_T_2_Int__Bool = type"));
        assert!(library.contains("%T.R_T_2_Int__Bool_T_2_Bool__Int = type"));
        assert!(!library.contains("%T.COption = type"));
        assert!(!library.contains("%T.CResult = type"));
        assert!(library.contains("sret(%T.COptionTuple)"));
        assert!(library.contains("byval(%T.COptionTuple)"));
        assert!(library.contains("sret(%T.CResultTuple)"));
        assert!(library.contains("byval(%T.CResultTuple)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionTuple)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionTuple)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultTuple)"));
        assert!(library.contains("call void @host_res(ptr sret(%T.CResultTuple)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.COptionTuple)"));
        assert!(library.contains("define void @make_opt(ptr sret(%T.COptionTuple)"));
        assert!(library.contains("define void @echo_res(ptr sret(%T.CResultTuple)"));
        assert!(library.contains("define void @make_res(ptr sret(%T.CResultTuple)"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionTuple = type { i64, %T.CTuple2 }"));
        assert!(executable.contains("%T.CResultTuple = type { i64, %T.CTuple2 }"));
        assert!(executable.contains("call void @host_opt(ptr sret(%T.COptionTuple)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(wasm_library.contains("%T.COptionTuple = type { i64, %T.CTuple2 }"));
        assert!(wasm_library.contains("%T.CResultTuple = type { i64, %T.CTuple2 }"));
        assert!(wasm_library.contains("declare %T.COptionTuple @host_opt(%T.COptionTuple)"));
        assert!(wasm_library.contains("declare %T.CResultTuple @host_res(%T.CResultTuple)"));
        assert!(wasm_library.contains("define %T.COptionTuple @echo_opt(%T.COptionTuple %arg0)"));
        assert!(wasm_library.contains("define %T.CResultTuple @echo_res(%T.CResultTuple %arg0)"));
    }

    #[test]
    fn emits_c_abi_struct_option_and_result_values() {
        let program = crate::compile_to_mir(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nextern \"C\":\n    def host_opt(x: Option[Point]) -> Option[Flag]\n    def host_res(x: Result[Point, Flag]) -> Result[Flag, Point]\n\nexport \"C\" def echo_opt(x: Option[Point]) -> Option[Point]:\n    return x\n\nexport \"C\" def make_opt() -> Option[Flag]:\n    return Some(Flag(True))\n\nexport \"C\" def echo_res(x: Result[Point, Flag]) -> Result[Point, Flag]:\n    return x\n\nexport \"C\" def make_res() -> Result[Flag, Point]:\n    return Err(Point(5, True))\n\ndef main():\n    o: Option[Point] = Some(Point(1, True))\n    p: Option[Flag] = host_opt(o)\n    match p:\n        case Some(v):\n            print(1)\n        case None:\n            print(-1)\n    r: Result[Point, Flag] = Ok(Point(2, False))\n    q: Result[Flag, Point] = host_res(r)\n    match q:\n        case Ok(v):\n            print(2)\n        case Err(e):\n            print(e.x)\n",
            "test.octo",
        )
        .expect("compile struct option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStruct = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(library.contains("%T.CStruct_Flag = type { i64, i64 }"));
        assert!(library.contains("%T.S_Point = type { i64, i1 }"));
        assert!(library.contains("%T.S_Flag = type { i1 }"));
        assert!(!library.contains("%T.COption = type"));
        assert!(!library.contains("%T.CResult = type"));
        assert!(library.contains("sret(%T.COptionStruct)"));
        assert!(library.contains("byval(%T.COptionStruct)"));
        assert!(library.contains("sret(%T.CResultStruct)"));
        assert!(library.contains("byval(%T.CResultStruct)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionStruct)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionStruct)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultStruct)"));
        assert!(library.contains("call void @host_res(ptr sret(%T.CResultStruct)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.COptionStruct)"));
        assert!(library.contains("define void @make_opt(ptr sret(%T.COptionStruct)"));
        assert!(library.contains("define void @echo_res(ptr sret(%T.CResultStruct)"));
        assert!(library.contains("define void @make_res(ptr sret(%T.CResultStruct)"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionStruct = type { i64, i64, i64 }"));
        assert!(executable.contains("%T.CResultStruct = type { i64, i64, i64 }"));
        assert!(executable.contains("call void @host_opt(ptr sret(%T.COptionStruct)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionStruct = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultStruct = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.COptionStruct @host_opt(%T.COptionStruct)"));
        assert!(wasm_library.contains("declare %T.CResultStruct @host_res(%T.CResultStruct)"));
        assert!(wasm_library.contains("define %T.COptionStruct @echo_opt(%T.COptionStruct %arg0)"));
        assert!(wasm_library.contains("define %T.CResultStruct @echo_res(%T.CResultStruct %arg0)"));
    }

    #[test]
    fn emits_c_abi_enum_option_and_result_values() {
        let program = crate::compile_to_mir(
            "enum Shape:\n    Dot\n    Circle(Int)\n    Flag(Bool)\n\nenum Unit:\n    A\n    B\n\nextern \"C\":\n    def host_opt(x: Option[Shape]) -> Option[Shape]\n    def host_res(x: Result[Shape, Unit]) -> Result[Unit, Shape]\n\nexport \"C\" def echo_opt(x: Option[Shape]) -> Option[Shape]:\n    return x\n\nexport \"C\" def make_opt() -> Option[Shape]:\n    return Some(Shape.Flag(True))\n\nexport \"C\" def echo_res(x: Result[Shape, Unit]) -> Result[Shape, Unit]:\n    return x\n\nexport \"C\" def make_res() -> Result[Unit, Shape]:\n    return Err(Shape.Circle(5))\n\ndef main():\n    o: Option[Shape] = Some(Shape.Circle(1))\n    p: Option[Shape] = host_opt(o)\n    match p:\n        case Some(s):\n            print(1)\n        case None:\n            print(-1)\n    r: Result[Shape, Unit] = Ok(Shape.Flag(False))\n    q: Result[Unit, Shape] = host_res(r)\n    match q:\n        case Ok(u):\n            print(2)\n        case Err(s):\n            print(3)\n",
            "test.octo",
        )
        .expect("compile enum option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CEnum = type { i64, i64 }"));
        assert!(library.contains("%T.E_Shape = type"));
        assert!(library.contains("%T.E_Unit = type"));
        assert!(!library.contains("%T.COption = type"));
        assert!(!library.contains("%T.CResult = type"));
        assert!(library.contains("sret(%T.COptionEnum)"));
        assert!(library.contains("byval(%T.COptionEnum)"));
        assert!(library.contains("sret(%T.CResultEnum)"));
        assert!(library.contains("byval(%T.CResultEnum)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("call void @host_res(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("define void @make_opt(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("define void @echo_res(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("define void @make_res(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(executable.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(executable.contains("call void @host_opt(ptr sret(%T.COptionEnum)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.COptionEnum @host_opt(%T.COptionEnum)"));
        assert!(wasm_library.contains("declare %T.CResultEnum @host_res(%T.CResultEnum)"));
        assert!(wasm_library.contains("define %T.COptionEnum @echo_opt(%T.COptionEnum %arg0)"));
        assert!(wasm_library.contains("define %T.CResultEnum @echo_res(%T.CResultEnum %arg0)"));
    }

    #[test]
    fn emits_c_abi_wide_scalar_struct_and_tuple_option_result_values_and_rows() {
        let program = crate::compile_to_mir(
            "struct Wide:\n    a: Int\n    b: Bool\n    c: Int\n    d: Bool\n\nstruct Narrow:\n    a: Int\n    b: Bool\n    c: Int\n\nextern \"C\":\n    def host_opt(x: Option[Wide]) -> Option[Wide]\n    def host_res(x: Result[Wide, Narrow]) -> Result[Wide, Narrow]\n    def host_opt_rows(xs: List[Option[Wide]]) -> List[Option[Wide]]\n    def host_res_rows(xs: List[Result[Wide, Narrow]]) -> List[Result[Wide, Narrow]]\n    def host_tup_opt(x: Option[(Int, Bool, Int)]) -> Option[(Int, Bool, Int)]\n    def host_tup_res(x: Result[(Int, Bool, Int), (Bool, Int)]) -> Result[(Int, Bool, Int), (Bool, Int)]\n    def host_tup_opt_rows(xs: List[Option[(Int, Bool, Int)]]) -> List[Option[(Int, Bool, Int)]]\n    def host_tup_res_rows(xs: List[Result[(Int, Bool, Int), (Bool, Int)]]) -> List[Result[(Int, Bool, Int), (Bool, Int)]]\n\nexport \"C\" def echo_opt(x: Option[Wide]) -> Option[Wide]:\n    return x\n\nexport \"C\" def make_opt() -> Option[Wide]:\n    return Some(Wide(7, True, -3, False))\n\nexport \"C\" def make_none() -> Option[Wide]:\n    none_opt: Option[Wide] = None\n    return none_opt\n\nexport \"C\" def echo_res(x: Result[Wide, Narrow]) -> Result[Wide, Narrow]:\n    return x\n\nexport \"C\" def make_res_ok() -> Result[Wide, Narrow]:\n    return Ok(Wide(1, False, 2, True))\n\nexport \"C\" def make_res_err() -> Result[Wide, Narrow]:\n    return Err(Narrow(-4, True, 9))\n\nexport \"C\" def echo_opt_rows(xs: List[Option[Wide]]) -> List[Option[Wide]]:\n    return xs\n\nexport \"C\" def make_opt_rows() -> List[Option[Wide]]:\n    return [Some(Wide(1, True, 2, False)), None]\n\nexport \"C\" def echo_res_rows(xs: List[Result[Wide, Narrow]]) -> List[Result[Wide, Narrow]]:\n    return xs\n\nexport \"C\" def make_res_rows() -> List[Result[Wide, Narrow]]:\n    return [Ok(Wide(2, False, -3, True)), Err(Narrow(7, True, 0))]\n\nexport \"C\" def tup_echo_opt(x: Option[(Int, Bool, Int)]) -> Option[(Int, Bool, Int)]:\n    return x\n\nexport \"C\" def tup_make_opt() -> Option[(Int, Bool, Int)]:\n    return Some((7, True, -3))\n\nexport \"C\" def tup_echo_res(x: Result[(Int, Bool, Int), (Bool, Int)]) -> Result[(Int, Bool, Int), (Bool, Int)]:\n    return x\n\nexport \"C\" def tup_make_res() -> Result[(Int, Bool, Int), (Bool, Int)]:\n    return Ok((1, False, 2))\n\ndef main():\n    o: Option[Wide] = host_opt(Some(Wide(1, True, 2, False)))\n    match o:\n        case Some(w):\n            print(w.a)\n        case None:\n            print(-1)\n    r: Result[Wide, Narrow] = host_res(Ok(Wide(1, True, 2, False)))\n    match r:\n        case Ok(w):\n            print(2)\n        case Err(e):\n            print(3)\n    os: List[Option[Wide]] = host_opt_rows([None, Some(Wide(1, True, 2, False))])\n    print(len(os))\n    rs: List[Result[Wide, Narrow]] = host_res_rows([Err(Narrow(1, True, 2))])\n    print(len(rs))\n    to: Option[(Int, Bool, Int)] = host_tup_opt(Some((1, True, 2)))\n    match to:\n        case Some(p):\n            print(p.0)\n        case None:\n            print(-1)\n    tr: Result[(Int, Bool, Int), (Bool, Int)] = host_tup_res(Ok((1, True, 2)))\n    match tr:\n        case Ok(p):\n            print(4)\n        case Err(q):\n            print(5)\n    tos: List[Option[(Int, Bool, Int)]] = host_tup_opt_rows([None])\n    print(len(tos))\n    trs: List[Result[(Int, Bool, Int), (Bool, Int)]] = host_tup_res_rows([Err((True, 2))])\n    print(len(trs))\n",
            "test.octo",
        )
        .expect("compile wide struct/tuple option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CStruct_Wide = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CStruct_Narrow = type { i64, i64, i64 }"));
        assert!(library.contains("%T.COptionStruct_Wide = type { i64, i64, i64, i64, i64 }"));
        assert!(
            library.contains("%T.CResultStruct_Wide_Narrow = type { i64, i64, i64, i64, i64 }")
        );
        assert!(!library.contains("%T.COptionStruct = type"));
        assert!(!library.contains("%T.CResultStruct = type"));
        assert!(library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CTuple2 = type { i64, i64 }"));
        assert!(library.contains("%T.COptionTuple_3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_3_2 = type { i64, i64, i64, i64 }"));
        assert!(!library.contains("%T.COptionTuple = type"));
        assert!(!library.contains("%T.CResultTuple = type"));
        assert!(library.contains("sret(%T.COptionStruct_Wide)"));
        assert!(library.contains("byval(%T.COptionStruct_Wide)"));
        assert!(library.contains("sret(%T.CResultStruct_Wide_Narrow)"));
        assert!(library.contains("byval(%T.CResultStruct_Wide_Narrow)"));
        assert!(library.contains("sret(%T.COptionTuple_3)"));
        assert!(library.contains("byval(%T.COptionTuple_3)"));
        assert!(library.contains("sret(%T.CResultTuple_3_2)"));
        assert!(library.contains("byval(%T.CResultTuple_3_2)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionStruct_Wide)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultStruct_Wide_Narrow)"));
        assert!(library.contains("declare void @host_tup_opt(ptr sret(%T.COptionTuple_3)"));
        assert!(library.contains("declare void @host_tup_res(ptr sret(%T.CResultTuple_3_2)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.COptionStruct_Wide)"));
        assert!(library.contains("define void @tup_echo_opt(ptr sret(%T.COptionTuple_3)"));
        assert!(library.contains("define void @tup_echo_res(ptr sret(%T.CResultTuple_3_2)"));
        for line in [
            "getelementptr %T.COptionStruct_Wide, ptr null",
            "getelementptr %T.CResultStruct_Wide_Narrow, ptr null",
            "getelementptr %T.COptionTuple_3, ptr null",
            "getelementptr %T.CResultTuple_3_2, ptr null",
        ] {
            assert!(
                library.lines().any(|candidate| candidate.contains(line)),
                "missing list element array allocation for {line}"
            );
        }
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionStruct_Wide = type { i64, i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.COptionTuple_3 = type { i64, i64, i64, i64 }"));
        assert!(
            wasm_library.contains("declare %T.COptionStruct_Wide @host_opt(%T.COptionStruct_Wide)")
        );
        assert!(
            wasm_library.contains("declare %T.COptionTuple_3 @host_tup_opt(%T.COptionTuple_3)")
        );
    }

    #[test]
    fn emits_c_abi_scalar_vector_option_result_values_and_rows() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_opt(x: Option[Vector[Int, 4]]) -> Option[Vector[Int, 4]]\n    def host_bool_opt(x: Option[Vector[Bool, 1]]) -> Option[Vector[Bool, 1]]\n    def host_res(x: Result[Vector[Int, 4], Vector[Bool, 2]]) -> Result[Vector[Int, 4], Vector[Bool, 2]]\n    def host_res11(x: Result[Vector[Bool, 1], Vector[Bool, 1]]) -> Result[Vector[Bool, 1], Vector[Bool, 1]]\n    def host_opt_rows(xs: List[Option[Vector[Int, 4]]]) -> List[Option[Vector[Int, 4]]]\n    def host_bool_rows(xs: List[Option[Vector[Bool, 1]]]) -> List[Option[Vector[Bool, 1]]]\n    def host_res_rows(xs: List[Result[Vector[Int, 4], Vector[Bool, 2]]]) -> List[Result[Vector[Int, 4], Vector[Bool, 2]]]\n    def host_res11_rows(xs: List[Result[Vector[Bool, 1], Vector[Bool, 1]]]) -> List[Result[Vector[Bool, 1], Vector[Bool, 1]]]\n\nexport \"C\" def echo_opt(x: Option[Vector[Int, 4]]) -> Option[Vector[Int, 4]]:\n    return x\n\nexport \"C\" def make_opt() -> Option[Vector[Int, 4]]:\n    return Some([7, -2, 3, 4])\n\nexport \"C\" def make_none() -> Option[Vector[Int, 4]]:\n    none_opt: Option[Vector[Int, 4]] = None\n    return none_opt\n\nexport \"C\" def bool_echo_opt(x: Option[Vector[Bool, 1]]) -> Option[Vector[Bool, 1]]:\n    return x\n\nexport \"C\" def bool_make_none() -> Option[Vector[Bool, 1]]:\n    none_opt: Option[Vector[Bool, 1]] = None\n    return none_opt\n\nexport \"C\" def echo_res(x: Result[Vector[Int, 4], Vector[Bool, 2]]) -> Result[Vector[Int, 4], Vector[Bool, 2]]:\n    return x\n\nexport \"C\" def make_res_ok() -> Result[Vector[Int, 4], Vector[Bool, 2]]:\n    return Ok([1, 2, 3, 4])\n\nexport \"C\" def make_res_err() -> Result[Vector[Int, 4], Vector[Bool, 2]]:\n    return Err([True, False])\n\nexport \"C\" def res11_echo(x: Result[Vector[Bool, 1], Vector[Bool, 1]]) -> Result[Vector[Bool, 1], Vector[Bool, 1]]:\n    return x\n\nexport \"C\" def res11_make_ok() -> Result[Vector[Bool, 1], Vector[Bool, 1]]:\n    v: Vector[Bool, 1] = [True]\n    return Ok(v)\n\nexport \"C\" def echo_opt_rows(xs: List[Option[Vector[Int, 4]]]) -> List[Option[Vector[Int, 4]]]:\n    return xs\n\nexport \"C\" def make_opt_rows() -> List[Option[Vector[Int, 4]]]:\n    none_opt: Option[Vector[Int, 4]] = None\n    return [Some([1, 2, 3, 4]), none_opt]\n\nexport \"C\" def bool_echo_rows(xs: List[Option[Vector[Bool, 1]]]) -> List[Option[Vector[Bool, 1]]]:\n    return xs\n\nexport \"C\" def res_echo_rows(xs: List[Result[Vector[Int, 4], Vector[Bool, 2]]]) -> List[Result[Vector[Int, 4], Vector[Bool, 2]]]:\n    return xs\n\nexport \"C\" def res11_echo_rows(xs: List[Result[Vector[Bool, 1], Vector[Bool, 1]]]) -> List[Result[Vector[Bool, 1], Vector[Bool, 1]]]:\n    return xs\n\ndef main():\n    o: Option[Vector[Int, 4]] = host_opt(Some([1, 2, 3, 4]))\n    match o:\n        case Some(v):\n            print(v[0])\n        case None:\n            print(-1)\n    bo: Option[Vector[Bool, 1]] = host_bool_opt(Some([True]))\n    match bo:\n        case Some(v):\n            print(1)\n        case None:\n            print(2)\n    r: Result[Vector[Int, 4], Vector[Bool, 2]] = host_res(Ok([1, 2, 3, 4]))\n    match r:\n        case Ok(v):\n            print(v[0])\n        case Err(m):\n            print(-2)\n    r11: Result[Vector[Bool, 1], Vector[Bool, 1]] = host_res11(Err([False]))\n    match r11:\n        case Ok(v):\n            print(3)\n        case Err(m):\n            print(4)\n    os: List[Option[Vector[Int, 4]]] = host_opt_rows([None])\n    print(len(os))\n    bs: List[Option[Vector[Bool, 1]]] = host_bool_rows([None])\n    print(len(bs))\n    rs: List[Result[Vector[Int, 4], Vector[Bool, 2]]] = host_res_rows([Err([True, False])])\n    print(len(rs))\n    r11s: List[Result[Vector[Bool, 1], Vector[Bool, 1]]] = host_res11_rows([Err([False])])\n    print(len(r11s))\n",
            "test.octo",
        )
        .expect("compile scalar vector option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionVector_4 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionVector_1 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultVector_4_2 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultVector_1_1 = type { i64, i64, i64 }"));
        assert!(library.contains("sret(%T.COptionVector_4)"));
        assert!(library.contains("byval(%T.COptionVector_4)"));
        assert!(library.contains("sret(%T.COptionVector_1)"));
        assert!(library.contains("sret(%T.CResultVector_4_2)"));
        assert!(library.contains("sret(%T.CResultVector_1_1)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionVector_4)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultVector_4_2)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.COptionVector_4)"));
        assert!(library.contains("define void @echo_res(ptr sret(%T.CResultVector_4_2)"));
        for line in [
            "getelementptr %T.COptionVector_4, ptr null",
            "getelementptr %T.COptionVector_1, ptr null",
            "getelementptr %T.CResultVector_4_2, ptr null",
            "getelementptr %T.CResultVector_1_1, ptr null",
        ] {
            assert!(
                library.lines().any(|candidate| candidate.contains(line)),
                "missing list element array allocation for {line}"
            );
        }
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionVector_4 = type { i64, i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultVector_4_2 = type { i64, i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.COptionVector_4 @host_opt(%T.COptionVector_4)"));
        assert!(
            wasm_library.contains("declare %T.CResultVector_4_2 @host_res(%T.CResultVector_4_2)")
        );
    }

    #[test]
    fn emits_c_abi_wide_scalar_user_enum_option_result_values_and_rows() {
        let program = crate::compile_to_mir(
            "enum Wide:\n    Empty\n    Pair(Int, Bool)\n    Triple(Bool, Int, Int)\n    Quad(Int, Bool, Int, Bool)\n\nenum Wide3:\n    Empty\n    Pair(Int, Bool)\n    Triple(Bool, Int, Int)\n\nextern \"C\":\n    def host_opt(x: Option[Wide]) -> Option[Wide]\n    def host_res(x: Result[Wide, Wide3]) -> Result[Wide, Wide3]\n    def host_opt_rows(xs: List[Option[Wide]]) -> List[Option[Wide]]\n    def host_res_rows(xs: List[Result[Wide, Wide3]]) -> List[Result[Wide, Wide3]]\n\nexport \"C\" def echo_opt(x: Option[Wide]) -> Option[Wide]:\n    return x\n\nexport \"C\" def make_opt() -> Option[Wide]:\n    return Some(Wide.Quad(7, True, -3, False))\n\nexport \"C\" def make_none() -> Option[Wide]:\n    o: Option[Wide] = None\n    return o\n\nexport \"C\" def echo_res(x: Result[Wide, Wide3]) -> Result[Wide, Wide3]:\n    return x\n\nexport \"C\" def make_res_ok() -> Result[Wide, Wide3]:\n    return Ok(Wide.Triple(True, -2, 8))\n\nexport \"C\" def make_res_err() -> Result[Wide, Wide3]:\n    return Err(Wide3.Triple(True, -4, 9))\n\nexport \"C\" def echo_opt_rows(xs: List[Option[Wide]]) -> List[Option[Wide]]:\n    return xs\n\nexport \"C\" def make_opt_rows() -> List[Option[Wide]]:\n    return [Some(Wide.Pair(1, True)), None, Some(Wide.Quad(4, True, 5, False))]\n\nexport \"C\" def echo_res_rows(xs: List[Result[Wide, Wide3]]) -> List[Result[Wide, Wide3]]:\n    return xs\n\nexport \"C\" def make_res_rows() -> List[Result[Wide, Wide3]]:\n    return [Ok(Wide.Quad(2, False, -3, True)), Err(Wide3.Pair(7, True)), Err(Wide3.Triple(False, 8, 9))]\n\ndef main():\n    o: Option[Wide] = host_opt(Some(Wide.Triple(False, 1, 2)))\n    match o:\n        case Some(w):\n            print(1)\n        case None:\n            print(-1)\n    r: Result[Wide, Wide3] = host_res(Ok(Wide.Quad(1, True, 2, False)))\n    match r:\n        case Ok(w):\n            print(2)\n        case Err(e):\n            print(3)\n    os: List[Option[Wide]] = host_opt_rows([None, Some(Wide.Pair(1, True))])\n    print(len(os))\n    rs: List[Result[Wide, Wide3]] = host_res_rows([Err(Wide3.Triple(True, 2, 3))])\n    print(len(rs))\n",
            "test.octo",
        )
        .expect("compile wide enum option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CEnum_Wide = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CEnum_Wide3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionEnum_Wide = type { i64, i64, i64, i64, i64, i64 }"));
        assert!(
            library.contains("%T.CResultEnum_Wide_Wide3 = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(!library.contains("%T.COptionEnum = type"));
        assert!(!library.contains("%T.CResultEnum = type"));
        assert!(library.contains("sret(%T.COptionEnum_Wide)"));
        assert!(library.contains("byval(%T.COptionEnum_Wide)"));
        assert!(library.contains("sret(%T.CResultEnum_Wide_Wide3)"));
        assert!(library.contains("byval(%T.CResultEnum_Wide_Wide3)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionEnum_Wide)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionEnum_Wide)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultEnum_Wide_Wide3)"));
        assert!(library.contains("call void @host_res(ptr sret(%T.CResultEnum_Wide_Wide3)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.COptionEnum_Wide)"));
        assert!(library.contains("define void @make_opt(ptr sret(%T.COptionEnum_Wide)"));
        assert!(library.contains("define void @make_none(ptr sret(%T.COptionEnum_Wide)"));
        assert!(library.contains("define void @echo_res(ptr sret(%T.CResultEnum_Wide_Wide3)"));
        assert!(library.contains("define void @make_res_ok(ptr sret(%T.CResultEnum_Wide_Wide3)"));
        assert!(library.contains("define void @make_res_err(ptr sret(%T.CResultEnum_Wide_Wide3)"));
        assert!(
            library
                .lines()
                .any(|line| line.contains("getelementptr %T.COptionEnum_Wide, ptr null"))
        );
        assert!(
            library
                .lines()
                .any(|line| line.contains("getelementptr %T.CResultEnum_Wide_Wide3, ptr null"))
        );
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionEnum_Wide = type { i64, i64, i64, i64, i64, i64 }"));
        assert!(
            executable
                .contains("%T.CResultEnum_Wide_Wide3 = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(executable.contains("call void @host_opt(ptr sret(%T.COptionEnum_Wide)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library.contains("%T.COptionEnum_Wide = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(
            wasm_library
                .contains("%T.CResultEnum_Wide_Wide3 = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(
            wasm_library.contains("declare %T.COptionEnum_Wide @host_opt(%T.COptionEnum_Wide)")
        );
        assert!(
            wasm_library
                .contains("declare %T.CResultEnum_Wide_Wide3 @host_res(%T.CResultEnum_Wide_Wide3)")
        );
        assert!(
            wasm_library
                .contains("define %T.COptionEnum_Wide @echo_opt(%T.COptionEnum_Wide %arg0)")
        );
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Wide_Wide3 @echo_res(%T.CResultEnum_Wide_Wide3 %arg0)"
        ));
    }

    #[test]
    fn emits_c_abi_enum_options_and_results_with_builtin_payloads() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_opt(x: Option[Result[Int, Bool]]) -> Option[Result[Bool, Int]]\n    def host_res(x: Result[Option[Int], Result[Bool, Int]]) -> Result[Option[Bool], Result[Int, Bool]]\n\nexport \"C\" def echo_opt(x: Option[Result[Int, Bool]]) -> Option[Result[Int, Bool]]:\n    return x\n\nexport \"C\" def make_none() -> Option[Result[Bool, Int]]:\n    o: Option[Result[Bool, Int]] = None\n    return o\n\nexport \"C\" def echo_res(x: Result[Option[Int], Result[Bool, Int]]) -> Result[Option[Int], Result[Bool, Int]]:\n    return x\n\nexport \"C\" def make_res() -> Result[Option[Bool], Result[Int, Bool]]:\n    return Err(Ok(1))\n\ndef main():\n    o: Option[Result[Int, Bool]] = Some(Ok(5))\n    p: Option[Result[Bool, Int]] = host_opt(o)\n    match p:\n        case Some(r):\n            match r:\n                case Ok(b):\n                    print(1)\n                case Err(v):\n                    print(v)\n        case None:\n            print(-1)\n    r: Result[Option[Int], Result[Bool, Int]] = Ok(Some(2))\n    q: Result[Option[Bool], Result[Int, Bool]] = host_res(r)\n    match q:\n        case Ok(v):\n            match v:\n                case Some(b):\n                    print(2)\n                case None:\n                    print(0)\n        case Err(e):\n            print(3)\n",
            "test.octo",
        )
        .expect("compile built-in payload enum option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.COption = type { i64, i64 }"));
        assert!(library.contains("%T.CResult = type { i64, i64 }"));
        assert!(library.contains("sret(%T.COptionEnum)"));
        assert!(library.contains("byval(%T.COptionEnum)"));
        assert!(library.contains("sret(%T.CResultEnum)"));
        assert!(library.contains("byval(%T.CResultEnum)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("call void @host_res(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("define void @make_none(ptr sret(%T.COptionEnum)"));
        assert!(library.contains("define void @echo_res(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("define void @make_res(ptr sret(%T.CResultEnum)"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(executable.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(executable.contains("call void @host_opt(ptr sret(%T.COptionEnum)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.COptionEnum @host_opt(%T.COptionEnum)"));
        assert!(wasm_library.contains("declare %T.CResultEnum @host_res(%T.CResultEnum)"));
        assert!(wasm_library.contains("define %T.COptionEnum @echo_opt(%T.COptionEnum %arg0)"));
        assert!(wasm_library.contains("define %T.CResultEnum @echo_res(%T.CResultEnum %arg0)"));
    }

    #[test]
    fn emits_c_abi_mixed_plain_enum_shaped_results() {
        let program = crate::compile_to_mir(
            "enum Wide:\n    Empty\n    Pair(Int, Bool)\n    Triple(Bool, Int, Int)\n    Quad(Int, Bool, Int, Bool)\n\nenum Unit:\n    A\n    B\n\nextern \"C\":\n    def host_opt(x: Result[Option[Int], Int]) -> Result[Option[Int], Int]\n    def host_wide(x: Result[Wide, Bool]) -> Result[Wide, Bool]\n    def host_int(x: Result[Int, Wide]) -> Result[Int, Wide]\n\nexport \"C\" def echo_opt(x: Result[Option[Int], Int]) -> Result[Option[Int], Int]:\n    return x\n\nexport \"C\" def make_opt() -> Result[Option[Bool], Int]:\n    return Ok(Some(True))\n\nexport \"C\" def echo_wide(x: Result[Wide, Bool]) -> Result[Wide, Bool]:\n    return x\n\nexport \"C\" def make_int() -> Result[Int, Wide]:\n    return Err(Wide.Quad(4, True, -5, False))\n\nexport \"C\" def echo_rows(xs: List[Result[Wide, Int]]) -> List[Result[Wide, Int]]:\n    return xs\n\nexport \"C\" def echo_unit_rows(xs: List[Result[Unit, Int]]) -> List[Result[Unit, Int]]:\n    return xs\n\ndef main():\n    r: Result[Option[Int], Int] = Ok(Some(5))\n    q: Result[Option[Int], Int] = host_opt(r)\n    match q:\n        case Ok(o):\n            match o:\n                case Some(v):\n                    print(v)\n                case None:\n                    print(0)\n        case Err(e):\n            print(e)\n    w: Result[Wide, Bool] = Ok(Wide.Pair(1, True))\n    z: Result[Wide, Bool] = host_wide(w)\n    print(1)\n    v: Result[Int, Wide] = Err(Wide.Pair(2, False))\n    u: Result[Int, Wide] = host_int(v)\n    print(2)\n",
            "test.octo",
        )
        .expect("compile mixed plain/enum-shaped result fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(
            library.contains("%T.CResultEnum_Wide_Bool = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(
            library.contains("%T.CResultEnum_Int_Wide = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(library.contains("%T.COption = type { i64, i64 }"));
        assert!(library.contains("sret(%T.CResultEnum)"));
        assert!(library.contains("byval(%T.CResultEnum)"));
        assert!(library.contains("sret(%T.CResultEnum_Wide_Bool)"));
        assert!(library.contains("byval(%T.CResultEnum_Wide_Bool)"));
        assert!(library.contains("sret(%T.CResultEnum_Int_Wide)"));
        assert!(library.contains("byval(%T.CResultEnum_Int_Wide)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("declare void @host_wide(ptr sret(%T.CResultEnum_Wide_Bool)"));
        assert!(library.contains("declare void @host_int(ptr sret(%T.CResultEnum_Int_Wide)"));
        assert!(library.contains("define void @echo_opt(ptr sret(%T.CResultEnum)"));
        assert!(library.contains("define void @echo_wide(ptr sret(%T.CResultEnum_Wide_Bool)"));
        assert!(library.contains("define %T.CList @echo_rows(%T.CList %arg0)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(
            wasm_library
                .contains("%T.CResultEnum_Wide_Bool = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(wasm_library.contains("declare %T.CResultEnum @host_opt(%T.CResultEnum)"));
        assert!(wasm_library.contains("define %T.CResultEnum @echo_opt(%T.CResultEnum %arg0)"));
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Wide_Bool @echo_wide(%T.CResultEnum_Wide_Bool %arg0)"
        ));
    }

    #[test]
    fn emits_c_abi_mixed_str_results() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_mixed(x: Result[Int, Str]) -> Result[Bool, Str]\n    def host_mixed_rev(x: Result[Str, Bool]) -> Result[Str, Int]\n\nexport \"C\" def echo_is(x: Result[Int, Str]) -> Result[Int, Str]:\n    return x\n\nexport \"C\" def echo_rev(x: Result[Str, Bool]) -> Result[Str, Bool]:\n    return x\n\nexport \"C\" def make_ok() -> Result[Int, Str]:\n    return Ok(7)\n\nexport \"C\" def make_err() -> Result[Str, Bool]:\n    return Err(True)\n\ndef main():\n    a: Result[Int, Str] = Ok(3)\n    b: Result[Bool, Str] = host_mixed(a)\n    match b:\n        case Ok(v):\n            print(1)\n        case Err(s):\n            print(len(s))\n    c: Result[Str, Bool] = Err(True)\n    d: Result[Str, Int] = host_mixed_rev(c)\n    match d:\n        case Ok(s):\n            print(len(s))\n        case Err(v):\n            print(v)\n",
            "test.octo",
        )
        .expect("compile mixed result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CResultMixed = type { i64, i64, i64 }"));
        assert!(library.contains("%T.R_Int_Str = type"));
        assert!(library.contains("%T.R_Str_Bool = type"));
        assert!(library.contains("sret(%T.CResultMixed)"));
        assert!(library.contains("byval(%T.CResultMixed)"));
        assert!(library.contains("declare void @host_mixed(ptr sret(%T.CResultMixed)"));
        assert!(library.contains("call void @host_mixed(ptr sret(%T.CResultMixed)"));
        assert!(library.contains("declare void @host_mixed_rev(ptr sret(%T.CResultMixed)"));
        assert!(library.contains("define void @echo_is(ptr sret(%T.CResultMixed)"));
        assert!(library.contains("define void @echo_rev(ptr sret(%T.CResultMixed)"));
        assert!(library.contains("define void @make_ok(ptr sret(%T.CResultMixed)"));
        assert!(library.contains("define void @make_err(ptr sret(%T.CResultMixed)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("inttoptr i64"));
        assert!(library.contains("ptrtoint ptr"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CResultMixed = type { i64, i64, i64 }"));
        assert!(executable.contains("call void @host_mixed(ptr sret(%T.CResultMixed)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CResultMixed = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CResultMixed @host_mixed(%T.CResultMixed)"));
        assert!(wasm_library.contains("declare %T.CResultMixed @host_mixed_rev(%T.CResultMixed)"));
        assert!(wasm_library.contains("define %T.CResultMixed @echo_is(%T.CResultMixed %arg0)"));
        assert!(wasm_library.contains("define %T.CResultMixed @echo_rev(%T.CResultMixed %arg0)"));
    }

    #[test]
    fn emits_c_abi_lists_of_mixed_str_results() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_rows_is(xs: List[Result[Int, Str]]) -> List[Result[Bool, Str]]\n    def host_rows_sb(xs: List[Result[Str, Bool]]) -> List[Result[Str, Int]]\n\nexport \"C\" def echo_rows_is(xs: List[Result[Int, Str]]) -> List[Result[Int, Str]]:\n    return xs\n\nexport \"C\" def make_rows_si() -> List[Result[Str, Int]]:\n    rows: List[Result[Str, Int]] = [Ok(\"a\" + \"b\"), Err(4)]\n    return rows\n\nexport \"C\" def opt_rows(x: Option[List[Result[Int, Str]]]) -> Option[List[Result[Int, Str]]]:\n    return x\n\ndef main():\n    xs: List[Result[Int, Str]] = [Ok(1), Err(\"e\")]\n    ys: List[Result[Bool, Str]] = host_rows_is(xs)\n    print(len(ys))\n    rs: List[Result[Str, Bool]] = [Ok(\"k\"), Err(True)]\n    out: List[Result[Str, Int]] = host_rows_sb(rs)\n    print(len(out))\n",
            "test.octo",
        )
        .expect("compile mixed result list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CResultMixed = type { i64, i64, i64 }"));
        assert!(library.contains("%T.R_Int_Str = type"));
        assert!(library.contains("%T.R_Bool_Str = type"));
        assert!(library.contains("%T.R_Str_Bool = type"));
        assert!(library.contains("%T.R_Str_Int = type"));
        for elem in ["%T.CResultMixed", "%T.R_Int_Str", "%T.R_Str_Int"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null, i64"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_rows_is(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_rows_sb(%T.CList)"));
        assert!(library.contains("call %T.CList @host_rows_is(%T.CList"));
        assert!(library.contains("define %T.CList @echo_rows_is(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @make_rows_si()"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("inttoptr i64"));
        assert!(library.contains("ptrtoint ptr"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CResultMixed = type { i64, i64, i64 }"));
        assert!(executable.contains("call %T.CList @host_rows_is(%T.CList"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CResultMixed = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CList @host_rows_is(%T.CList)"));
        assert!(wasm_library.contains("define %T.CList @echo_rows_is(%T.CList %arg0)"));
    }

    #[test]
    fn emits_c_abi_lists_of_struct_options_and_results() {
        let program = crate::compile_to_mir(
            "struct Point:\n    x: Int\n    y: Bool\n\nstruct Flag:\n    on: Bool\n\nextern \"C\":\n    def host_opts(xs: List[Option[Point]]) -> List[Option[Flag]]\n    def host_res(xs: List[Result[Point, Flag]]) -> List[Result[Flag, Point]]\n\nexport \"C\" def echo_opts(xs: List[Option[Point]]) -> List[Option[Point]]:\n    return xs\n\nexport \"C\" def make_opts() -> List[Option[Flag]]:\n    rows: List[Option[Flag]] = [Some(Flag(True)), None]\n    return rows\n\nexport \"C\" def echo_res(xs: List[Result[Point, Flag]]) -> List[Result[Point, Flag]]:\n    return xs\n\nexport \"C\" def make_res() -> List[Result[Flag, Point]]:\n    rows: List[Result[Flag, Point]] = [Ok(Flag(True)), Err(Point(3, False))]\n    return rows\n\nexport \"C\" def echo_nested(xs: List[List[Option[Point]]]) -> List[List[Option[Point]]]:\n    return xs\n\nexport \"C\" def opt_wrap(x: Option[List[Option[Point]]]) -> Option[List[Option[Point]]]:\n    return x\n\ndef main():\n    xs: List[Option[Point]] = [Some(Point(1, True)), None]\n    p: List[Option[Flag]] = host_opts(xs)\n    print(len(p))\n    r: List[Result[Point, Flag]] = [Ok(Point(2, False))]\n    q: List[Result[Flag, Point]] = host_res(r)\n    print(len(q))\n",
            "test.octo",
        )
        .expect("compile struct option/result list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStruct = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CStruct_Point = type { i64, i64 }"));
        assert!(library.contains("%T.CStruct_Flag = type { i64, i64 }"));
        assert!(library.contains("%T.O_S_Point = type"));
        assert!(library.contains("%T.O_S_Flag = type"));
        assert!(library.contains("%T.R_S_Point_S_Flag = type"));
        assert!(library.contains("%T.R_S_Flag_S_Point = type"));
        for elem in [
            "%T.COptionStruct",
            "%T.CResultStruct",
            "%T.O_S_Point",
            "%T.O_S_Flag",
            "%T.R_S_Point_S_Flag",
            "%T.R_S_Flag_S_Point",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_opts(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_res(%T.CList)"));
        assert!(library.contains("call %T.CList @host_opts(%T.CList"));
        assert!(library.contains("call %T.CList @host_res(%T.CList"));
        assert!(library.contains("define %T.CList @echo_opts(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @echo_res(%T.CList %arg0)"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionStruct = type { i64, i64, i64 }"));
        assert!(executable.contains("call %T.CList @host_opts(%T.CList"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionStruct = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultStruct = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CList @host_opts(%T.CList)"));
        assert!(wasm_library.contains("define %T.CList @echo_opts(%T.CList %arg0)"));
    }

    #[test]
    fn emits_c_abi_lists_of_enum_options_and_results() {
        let program = crate::compile_to_mir(
            "enum Shape:\n    Dot\n    Circle(Int)\n    Flag(Bool)\n\nenum Unit:\n    A\n    B\n\nextern \"C\":\n    def host_opts(xs: List[Option[Shape]]) -> List[Option[Shape]]\n    def host_res(xs: List[Result[Shape, Unit]]) -> List[Result[Unit, Shape]]\n\nexport \"C\" def echo_opts(xs: List[Option[Shape]]) -> List[Option[Shape]]:\n    return xs\n\nexport \"C\" def make_opts() -> List[Option[Shape]]:\n    rows: List[Option[Shape]] = [Some(Shape.Flag(True)), None]\n    return rows\n\nexport \"C\" def echo_res(xs: List[Result[Shape, Unit]]) -> List[Result[Shape, Unit]]:\n    return xs\n\nexport \"C\" def make_res() -> List[Result[Shape, Unit]]:\n    rows: List[Result[Shape, Unit]] = [Ok(Shape.Circle(5)), Err(Unit.B)]\n    return rows\n\nexport \"C\" def echo_nested(xs: List[List[Option[Shape]]]) -> List[List[Option[Shape]]]:\n    return xs\n\nexport \"C\" def opt_wrap(x: Option[List[Option[Shape]]]) -> Option[List[Option[Shape]]]:\n    return x\n\ndef main():\n    xs: List[Option[Shape]] = [Some(Shape.Circle(1)), None]\n    ys: List[Option[Shape]] = host_opts(xs)\n    print(len(ys))\n    rs: List[Result[Shape, Unit]] = [Ok(Shape.Flag(False))]\n    out: List[Result[Unit, Shape]] = host_res(rs)\n    print(len(out))\n",
            "test.octo",
        )
        .expect("compile enum option/result list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.E_Shape = type"));
        assert!(library.contains("%T.E_Unit = type"));
        assert!(library.contains("%T.O_E_Shape = type"));
        assert!(library.contains("%T.R_E_Shape_E_Unit = type"));
        assert!(library.contains("%T.R_E_Unit_E_Shape = type"));
        for elem in ["%T.COptionEnum", "%T.CResultEnum"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing C list element array allocation for {elem}"
            );
        }
        for elem in ["%T.O_E_Shape", "%T.R_E_Shape_E_Unit", "%T.R_E_Unit_E_Shape"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing internal list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_opts(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_res(%T.CList)"));
        assert!(library.contains("call %T.CList @host_opts(%T.CList"));
        assert!(library.contains("call %T.CList @host_res(%T.CList"));
        assert!(library.contains("define %T.CList @echo_opts(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @echo_res(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @make_opts()"));
        assert!(library.contains("define %T.CList @make_res()"));
        assert!(library.contains("define %T.CList @echo_nested(%T.CList %arg0)"));
        assert!(library.contains("define void @opt_wrap(ptr sret(%T.COptionList)"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(executable.contains("call %T.CList @host_opts(%T.CList"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CList @host_opts(%T.CList)"));
        assert!(wasm_library.contains("define %T.CList @echo_opts(%T.CList %arg0)"));
    }

    #[test]
    fn emits_c_abi_lists_of_builtin_enum_option_and_result_rows() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_opt_rows(xs: List[Option[Result[Int, Bool]]]) -> List[Option[Result[Bool, Int]]]\n    def host_res_rows(xs: List[Result[Option[Int], Option[Bool]]]) -> List[Result[Option[Bool], Option[Int]]]\n\nexport \"C\" def echo_opt_rows(xs: List[Option[Result[Int, Bool]]]) -> List[Option[Result[Int, Bool]]]:\n    return xs\n\nexport \"C\" def make_opt_rows() -> List[Option[Result[Int, Bool]]]:\n    rows: List[Option[Result[Int, Bool]]] = [Some(Ok(1)), None, Some(Err(True))]\n    return rows\n\nexport \"C\" def echo_res_rows(xs: List[Result[Option[Int], Option[Bool]]]) -> List[Result[Option[Int], Option[Bool]]]:\n    return xs\n\nexport \"C\" def make_res_rows() -> List[Result[Option[Int], Option[Bool]]]:\n    rows: List[Result[Option[Int], Option[Bool]]] = [Ok(Some(2)), Err(None)]\n    return rows\n\nexport \"C\" def echo_nested(xs: List[List[Option[Result[Int, Bool]]]]) -> List[List[Option[Result[Int, Bool]]]]:\n    return xs\n\nexport \"C\" def opt_wrap(x: Option[List[Option[Result[Int, Bool]]]]) -> Option[List[Option[Result[Int, Bool]]]]:\n    return x\n\ndef main():\n    xs: List[Option[Result[Int, Bool]]] = [Some(Ok(1)), None]\n    ys: List[Option[Result[Bool, Int]]] = host_opt_rows(xs)\n    print(len(ys))\n    rs: List[Result[Option[Int], Option[Bool]]] = [Ok(Some(2))]\n    out: List[Result[Option[Bool], Option[Int]]] = host_res_rows(rs)\n    print(len(out))\n",
            "test.octo",
        )
        .expect("compile built-in enum option/result row C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(library.contains("%T.O_R_Int_Bool = type"));
        assert!(library.contains("%T.R_Int_Bool = type"));
        assert!(library.contains("%T.O_R_Bool_Int = type"));
        assert!(library.contains("%T.R_O_Int_O_Bool = type"));
        assert!(library.contains("%T.O_Bool = type"));
        assert!(library.contains("%T.O_Int = type"));
        for elem in [
            "%T.COptionEnum",
            "%T.CResultEnum",
            "%T.O_R_Int_Bool",
            "%T.R_O_Int_O_Bool",
            "%T.O_R_Bool_Int",
            "%T.R_O_Bool_O_Int",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_opt_rows(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_res_rows(%T.CList)"));
        assert!(library.contains("call %T.CList @host_opt_rows(%T.CList"));
        assert!(library.contains("call %T.CList @host_res_rows(%T.CList"));
        for symbol in [
            "echo_opt_rows",
            "make_opt_rows",
            "echo_res_rows",
            "make_res_rows",
            "echo_nested",
        ] {
            assert!(
                library.contains(&format!("define %T.CList @{symbol}(")),
                "missing export {symbol}"
            );
        }
        assert!(library.contains("define void @opt_wrap(ptr sret(%T.COptionList)"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(executable.contains("call %T.CList @host_opt_rows(%T.CList"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionEnum = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultEnum = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CList @host_opt_rows(%T.CList)"));
        assert!(wasm_library.contains("define %T.CList @echo_opt_rows(%T.CList %arg0)"));
    }

    #[test]
    fn emits_c_abi_affine_user_struct_values() {
        let program = crate::compile_to_mir(
            "struct Rec:\n    id: Int\n    name: Str\n\nstruct Packed:\n    id: Int\n    flag: Bool\n    tag: Str\n    note: Str\n\nextern \"C\":\n    def host_rec(x: Rec) -> Rec\n    def host_packed(x: Packed) -> Packed\n\nexport \"C\" def echo_rec(x: Rec) -> Rec:\n    return x\n\nexport \"C\" def make_rec(n: Int) -> Rec:\n    return Rec(n, \"ab\" + \"cd\")\n\nexport \"C\" def echo_packed(x: Packed) -> Packed:\n    return x\n\ndef main():\n    r: Rec = host_rec(Rec(3, \"x\" + \"y\"))\n    print(r.id + len(r.name))\n    p: Packed = host_packed(Packed(1, True, \"a\" + \"b\", \"c\" + \"d\"))\n    print(p.id + len(p.tag))\n",
            "test.octo",
        )
        .expect("compile affine user struct value C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CStructAffine_Rec = type { i64, i64, i64 }"));
        assert!(
            library.contains("%T.CStructAffine_Packed = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(library.contains("%T.S_Rec = type { i64, %T.Str }"));
        assert!(library.contains("%T.S_Packed = type { i64, i1, %T.Str, %T.Str }"));
        assert!(library.contains("declare void @host_rec(ptr sret(%T.CStructAffine_Rec) align 8, ptr byval(%T.CStructAffine_Rec) align 8)"));
        assert!(library.contains("declare void @host_packed(ptr sret(%T.CStructAffine_Packed) align 8, ptr byval(%T.CStructAffine_Packed) align 8)"));
        assert!(library.contains("call void @host_rec(ptr sret(%T.CStructAffine_Rec)"));
        assert!(library.contains("call void @host_packed(ptr sret(%T.CStructAffine_Packed)"));
        assert!(library.contains("define void @echo_rec(ptr sret(%T.CStructAffine_Rec) align 8 %sret, ptr byval(%T.CStructAffine_Rec) align 8 %arg0)"));
        assert!(library.contains(
            "define void @make_rec(ptr sret(%T.CStructAffine_Rec) align 8 %sret, i64 %arg0)"
        ));
        assert!(library.contains("define void @echo_packed(ptr sret(%T.CStructAffine_Packed) align 8 %sret, ptr byval(%T.CStructAffine_Packed) align 8 %arg0)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CStructAffine_Rec = type { i64, i64, i64 }"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CStructAffine_Rec = type { i64, i64, i64 }"));
        assert!(
            wasm_library
                .contains("%T.CStructAffine_Packed = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(
            wasm_library.contains("declare %T.CStructAffine_Rec @host_rec(%T.CStructAffine_Rec)")
        );
        assert!(
            wasm_library
                .contains("define %T.CStructAffine_Rec @echo_rec(%T.CStructAffine_Rec %arg0)")
        );
        assert!(wasm_library.contains(
            "define %T.CStructAffine_Packed @echo_packed(%T.CStructAffine_Packed %arg0)"
        ));
        assert!(
            wasm_library
                .contains("declare %T.CStructAffine_Packed @host_packed(%T.CStructAffine_Packed)")
        );
    }

    #[test]
    fn emits_c_abi_lists_with_affine_user_struct_elements() {
        let program = crate::compile_to_mir(
            "struct Rec:\n    id: Int\n    name: Str\n\nstruct Packed:\n    id: Int\n    flag: Bool\n    tag: Str\n    note: Str\n\nexport \"C\" def echo_recs(xs: List[Rec]) -> List[Rec]:\n    return xs\n\nexport \"C\" def make_recs() -> List[Rec]:\n    return [Rec(0, \"a\" + \"b\"), Rec(1, \"lit\")]\n\nexport \"C\" def echo_deep(xs: List[List[Packed]]) -> List[List[Packed]]:\n    return xs\n\nexport \"C\" def echo_opt(x: Option[List[Rec]]) -> Option[List[Rec]]:\n    return x\n\nextern \"C\":\n    def host_recs(xs: List[Rec]) -> List[Rec]\n\ndef main():\n    xs: List[Rec] = [Rec(0, \"a\" + \"b\")]\n    ys: List[Rec] = host_recs(xs)\n    print(len(ys))\n",
            "test.octo",
        )
        .expect("compile affine user struct list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CStructAffine_Rec = type { i64, i64, i64 }"));
        assert!(
            library.contains("%T.CStructAffine_Packed = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(library.contains("%T.S_Rec = type { i64, %T.Str }"));
        assert!(library.contains("%T.S_Packed = type { i64, i1, %T.Str, %T.Str }"));
        assert!(library.contains("%T.L_S_Rec = type { ptr, i64 }"));
        assert!(library.contains("%T.L_S_Packed = type { ptr, i64 }"));
        assert!(library.contains("%T.L_L_S_Packed = type { ptr, i64 }"));
        assert!(library.contains("%T.O_L_S_Rec = type"));
        for elem in [
            "%T.CStructAffine_Rec",
            "%T.CStructAffine_Packed",
            "%T.S_Rec",
            "%T.S_Packed",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_recs(%T.CList)"));
        assert!(library.contains("call %T.CList @host_recs(%T.CList"));
        assert!(library.contains("call ptr @octo_str_clone"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CStructAffine_Rec = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CList @host_recs(%T.CList)"));
    }

    #[test]
    fn emits_c_abi_affine_user_struct_option_result_values() {
        let program = crate::compile_to_mir(
            "struct Rec:\n    id: Int\n    name: Str\n\nstruct Packed:\n    id: Int\n    flag: Bool\n    tag: Str\n\nextern \"C\":\n    def host_opt(x: Option[Rec]) -> Option[Rec]\n    def host_res(x: Result[Rec, Packed]) -> Result[Rec, Packed]\n\nexport \"C\" def opt_echo(x: Option[Rec]) -> Option[Rec]:\n    return x\n\nexport \"C\" def opt_make(n: Int) -> Option[Rec]:\n    if n < 0:\n        none: Option[Rec] = None\n        return none\n    return Some(Rec(n, \"a\" + \"b\"))\n\nexport \"C\" def res_echo(x: Result[Rec, Packed]) -> Result[Rec, Packed]:\n    return x\n\nexport \"C\" def res_make(ok: Bool) -> Result[Rec, Packed]:\n    if ok:\n        return Ok(Rec(1, \"k\"))\n    return Err(Packed(2, False, \"e\" + \"r\"))\n\ndef main():\n    o: Option[Rec] = host_opt(Some(Rec(1, \"x\" + \"y\")))\n    match o:\n        case Some(r):\n            print(r.id + len(r.name))\n        case None:\n            print(0)\n    r: Result[Rec, Packed] = host_res(Ok(Rec(2, \"p\" + \"q\")))\n    match r:\n        case Ok(v):\n            print(v.id)\n        case Err(p):\n            print(p.id + len(p.tag))\n",
            "test.octo",
        )
        .expect("compile affine user struct option/result value C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStruct_Rec = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Rec_Packed = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CStructAffine_Rec = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CStructAffine_Packed = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.O_S_Rec = type"));
        assert!(library.contains("%T.R_S_Rec_S_Packed = type"));
        assert!(!library.contains("%T.COptionStruct = type"));
        assert!(!library.contains("%T.CResultStruct = type"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionStruct_Rec) align 8, ptr byval(%T.COptionStruct_Rec) align 8)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultStruct_Rec_Packed) align 8, ptr byval(%T.CResultStruct_Rec_Packed) align 8)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionStruct_Rec)"));
        assert!(library.contains("call void @host_res(ptr sret(%T.CResultStruct_Rec_Packed)"));
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionStruct_Rec) align 8 %sret, ptr byval(%T.COptionStruct_Rec) align 8 %arg0)"));
        assert!(library.contains(
            "define void @opt_make(ptr sret(%T.COptionStruct_Rec) align 8 %sret, i64 %arg0)"
        ));
        assert!(library.contains("define void @res_echo(ptr sret(%T.CResultStruct_Rec_Packed) align 8 %sret, ptr byval(%T.CResultStruct_Rec_Packed) align 8 %arg0)"));
        assert!(library.contains(
            "define void @res_make(ptr sret(%T.CResultStruct_Rec_Packed) align 8 %sret, i1 zeroext %arg0)"
        ));
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionStruct_Rec = type { i64, i64, i64, i64 }"));
        assert!(
            executable.contains("%T.CResultStruct_Rec_Packed = type { i64, i64, i64, i64, i64 }")
        );
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionStruct_Rec = type { i64, i64, i64, i64 }"));
        assert!(
            wasm_library.contains("%T.CResultStruct_Rec_Packed = type { i64, i64, i64, i64, i64 }")
        );
        assert!(
            wasm_library
                .contains("define %T.COptionStruct_Rec @opt_echo(%T.COptionStruct_Rec %arg0)")
        );
        assert!(wasm_library.contains("define %T.COptionStruct_Rec @opt_make(i64 %arg0)"));
        assert!(wasm_library.contains(
            "define %T.CResultStruct_Rec_Packed @res_echo(%T.CResultStruct_Rec_Packed %arg0)"
        ));
        assert!(
            wasm_library.contains("define %T.CResultStruct_Rec_Packed @res_make(i1 zeroext %arg0)")
        );
        assert!(
            wasm_library.contains("declare %T.COptionStruct_Rec @host_opt(%T.COptionStruct_Rec)")
        );
        assert!(wasm_library.contains(
            "declare %T.CResultStruct_Rec_Packed @host_res(%T.CResultStruct_Rec_Packed)"
        ));
    }

    #[test]
    fn emits_c_abi_affine_user_struct_option_result_rows() {
        let program = crate::compile_to_mir(
            "struct Rec:\n    id: Int\n    name: Str\n\nstruct Packed:\n    id: Int\n    flag: Bool\n    tag: Str\n\nstruct Small:\n    v: Int\n\nstruct RecB:\n    id: Int\n    flag: Bool\n    name: Str\n\nextern \"C\":\n    def host_opt_rows(xs: List[Option[Rec]]) -> List[Option[Rec]]\n\nexport \"C\" def opt_rows_echo(xs: List[Option[Rec]]) -> List[Option[Rec]]:\n    return xs\n\nexport \"C\" def opt_rows_make() -> List[Option[Rec]]:\n    none: Option[Rec] = None\n    return [Some(Rec(1, \"a\" + \"b\")), none]\n\nexport \"C\" def res_rows_echo(xs: List[Result[Rec, Packed]]) -> List[Result[Rec, Packed]]:\n    return xs\n\nexport \"C\" def res_rows_make() -> List[Result[Rec, Packed]]:\n    return [Ok(Rec(2, \"c\")), Err(Packed(3, True, \"d\" + \"e\"))]\n\nexport \"C\" def mixed_echo(x: Result[Rec, Small]) -> Result[Rec, Small]:\n    return x\n\nexport \"C\" def rev_echo(x: Result[Packed, Rec]) -> Result[Packed, Rec]:\n    return x\n\nexport \"C\" def recb_opt_make(flag: Bool) -> Option[RecB]:\n    return Some(RecB(4, flag, \"f\" + \"g\"))\n\nexport \"C\" def nested_rows_make() -> List[List[Option[Rec]]]:\n    none_row: Option[Rec] = None\n    return [[Some(Rec(5, \"h\" + \"i\")), none_row]]\n\nexport \"C\" def opt_rows_opt_make(flag: Bool) -> Option[List[Option[Rec]]]:\n    if not flag:\n        none: Option[List[Option[Rec]]] = None\n        return none\n    none_row: Option[Rec] = None\n    return Some([Some(Rec(6, \"j\" + \"k\")), none_row])\n\ndef main():\n    xs: List[Option[Rec]] = [Some(Rec(1, \"a\" + \"b\"))]\n    ys: List[Option[Rec]] = host_opt_rows(xs)\n    print(len(ys))\n",
            "test.octo",
        )
        .expect("compile affine user struct option/result rows C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStruct_Rec = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Rec_Packed = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Rec_Small = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Packed_Rec = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionStruct_RecB = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionList = type { i64, %T.CList }"));
        assert!(library.contains("%T.L_O_S_Rec = type"));
        assert!(library.contains("%T.L_R_S_Rec_S_Packed = type"));
        assert!(library.contains("%T.L_L_O_S_Rec = type"));
        assert!(library.contains("%T.O_S_Rec = type"));
        assert!(library.contains("%T.O_S_RecB = type"));
        assert!(!library.contains("%T.COptionStruct = type"));
        assert!(!library.contains("%T.CResultStruct = type"));
        for elem in [
            "%T.COptionStruct_Rec",
            "%T.CResultStruct_Rec_Packed",
            "%T.O_S_Rec",
            "%T.R_S_Rec_S_Packed",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array GEP for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_opt_rows(%T.CList)"));
        assert!(library.contains("call %T.CList @host_opt_rows(%T.CList"));
        assert!(library.contains("define %T.CList @opt_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @opt_rows_make()"));
        assert!(library.contains("define %T.CList @res_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @res_rows_make()"));
        assert!(library.contains("define %T.CList @nested_rows_make()"));
        assert!(library.contains("define void @mixed_echo(ptr sret(%T.CResultStruct_Rec_Small) align 8 %sret, ptr byval(%T.CResultStruct_Rec_Small) align 8 %arg0)"));
        assert!(library.contains("define void @rev_echo(ptr sret(%T.CResultStruct_Packed_Rec) align 8 %sret, ptr byval(%T.CResultStruct_Packed_Rec) align 8 %arg0)"));
        assert!(library.contains(
            "define void @recb_opt_make(ptr sret(%T.COptionStruct_RecB) align 8 %sret, i1 zeroext %arg0)"
        ));
        assert!(library.contains(
            "define void @opt_rows_opt_make(ptr sret(%T.COptionList) align 8 %sret, i1 zeroext %arg0)"
        ));
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionStruct_Rec = type { i64, i64, i64, i64 }"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("define %T.CList @opt_rows_echo(%T.CList %arg0)"));
        assert!(wasm_library.contains("define %T.CList @opt_rows_make()"));
        assert!(wasm_library.contains("define %T.CList @nested_rows_make()"));
        assert!(wasm_library.contains(
            "define %T.CResultStruct_Rec_Small @mixed_echo(%T.CResultStruct_Rec_Small %arg0)"
        ));
        assert!(wasm_library.contains("declare %T.CList @host_opt_rows(%T.CList)"));
    }

    #[test]
    fn emits_c_abi_mixed_plain_scalar_user_struct_results() {
        let program = crate::compile_to_mir(
            "struct Small:\n    v: Int\n\nstruct Rec:\n    id: Int\n    flag: Bool\n\nstruct Big:\n    a: Int\n    b: Bool\n    c: Int\n\nstruct Aff:\n    id: Int\n    name: Str\n\nstruct AffBig:\n    id: Int\n    flag: Bool\n    tag: Str\n\nextern \"C\":\n    def host_small(x: Result[Small, Int]) -> Result[Small, Int]\n    def host_big(x: Result[Big, Bool]) -> Result[Big, Bool]\n    def host_int_big(x: Result[Int, Big]) -> Result[Int, Big]\n    def host_aff(x: Result[Aff, Int]) -> Result[Aff, Int]\n    def host_aff_big(x: Result[AffBig, Bool]) -> Result[AffBig, Bool]\n    def host_rows(xs: List[Result[Big, Int]]) -> List[Result[Big, Int]]\n\nexport \"C\" def echo_small(x: Result[Small, Int]) -> Result[Small, Int]:\n    return x\n\nexport \"C\" def make_small(ok: Bool) -> Result[Small, Int]:\n    if ok:\n        return Ok(Small(5))\n    return Err(-3)\n\nexport \"C\" def echo_big(x: Result[Big, Bool]) -> Result[Big, Bool]:\n    return x\n\nexport \"C\" def make_big(ok: Bool) -> Result[Big, Bool]:\n    if ok:\n        return Ok(Big(1, True, 3))\n    return Err(False)\n\nexport \"C\" def echo_aff(x: Result[Aff, Int]) -> Result[Aff, Int]:\n    return x\n\nexport \"C\" def make_aff(ok: Bool) -> Result[Aff, Int]:\n    if ok:\n        return Ok(Aff(2, \"a\" + \"b\"))\n    return Err(4)\n\nexport \"C\" def echo_aff_big(x: Result[AffBig, Bool]) -> Result[AffBig, Bool]:\n    return x\n\nexport \"C\" def rows_echo(xs: List[Result[Big, Int]]) -> List[Result[Big, Int]]:\n    return xs\n\nexport \"C\" def rows_make() -> List[Result[Big, Int]]:\n    return [Ok(Big(1, True, 3)), Err(7)]\n\ndef main():\n    r: Result[Small, Int] = host_small(Ok(Small(1)))\n    match r:\n        case Ok(v):\n            print(v.v)\n        case Err(e):\n            print(e)\n",
            "test.octo",
        )
        .expect("compile mixed plain/user-struct result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CResultStruct = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Big_Bool = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Big_Int = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Int_Big = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultStruct_Aff_Int = type { i64, i64, i64, i64 }"));
        assert!(
            library.contains("%T.CResultStruct_AffBig_Bool = type { i64, i64, i64, i64, i64 }")
        );
        assert!(!library.contains("%T.CResultStruct_Small_Int"));
        assert!(!library.contains("%T.CResultStruct_Rec_Int"));
        assert!(library.contains("declare void @host_small(ptr sret(%T.CResultStruct) align 8, ptr byval(%T.CResultStruct) align 8)"));
        assert!(library.contains("declare void @host_big(ptr sret(%T.CResultStruct_Big_Bool) align 8, ptr byval(%T.CResultStruct_Big_Bool) align 8)"));
        assert!(library.contains("declare void @host_int_big(ptr sret(%T.CResultStruct_Int_Big) align 8, ptr byval(%T.CResultStruct_Int_Big) align 8)"));
        assert!(library.contains("declare void @host_aff(ptr sret(%T.CResultStruct_Aff_Int) align 8, ptr byval(%T.CResultStruct_Aff_Int) align 8)"));
        assert!(library.contains("declare void @host_aff_big(ptr sret(%T.CResultStruct_AffBig_Bool) align 8, ptr byval(%T.CResultStruct_AffBig_Bool) align 8)"));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains("define void @echo_small(ptr sret(%T.CResultStruct) align 8 %sret, ptr byval(%T.CResultStruct) align 8 %arg0)"));
        assert!(library.contains(
            "define void @make_small(ptr sret(%T.CResultStruct) align 8 %sret, i1 zeroext %arg0)"
        ));
        assert!(library.contains("define void @echo_big(ptr sret(%T.CResultStruct_Big_Bool) align 8 %sret, ptr byval(%T.CResultStruct_Big_Bool) align 8 %arg0)"));
        assert!(library.contains("define void @make_big(ptr sret(%T.CResultStruct_Big_Bool) align 8 %sret, i1 zeroext %arg0)"));
        assert!(library.contains("define void @echo_aff(ptr sret(%T.CResultStruct_Aff_Int) align 8 %sret, ptr byval(%T.CResultStruct_Aff_Int) align 8 %arg0)"));
        assert!(library.contains("define void @echo_aff_big(ptr sret(%T.CResultStruct_AffBig_Bool) align 8 %sret, ptr byval(%T.CResultStruct_AffBig_Bool) align 8 %arg0)"));
        assert!(library.contains("define %T.CList @rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @rows_make()"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(
            library
                .lines()
                .any(|line| line.contains("getelementptr %T.CResultStruct_Big_Int, ptr null"))
        );
        let executable = emit(&program);
        assert!(executable.contains("%T.CResultStruct_Big_Bool = type { i64, i64, i64, i64 }"));
        assert!(executable.contains("call void @host_small(ptr sret(%T.CResultStruct)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library.contains("define %T.CResultStruct @echo_small(%T.CResultStruct %arg0)")
        );
        assert!(wasm_library.contains("define %T.CResultStruct @make_small(i1 zeroext %arg0)"));
        assert!(wasm_library.contains(
            "define %T.CResultStruct_Big_Bool @echo_big(%T.CResultStruct_Big_Bool %arg0)"
        ));
        assert!(wasm_library.contains(
            "declare %T.CResultStruct_AffBig_Bool @host_aff_big(%T.CResultStruct_AffBig_Bool)"
        ));
        assert!(
            wasm_library.contains(
                "define %T.CResultStruct_Aff_Int @echo_aff(%T.CResultStruct_Aff_Int %arg0)"
            )
        );
        assert!(wasm_library.contains("define %T.CList @rows_echo(%T.CList %arg0)"));
    }

    #[test]
    fn emits_c_abi_affine_tuple_values() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_pair(x: (Int, Str)) -> (Int, Str)\n    def host_opt(x: Option[(Int, Str)]) -> Option[(Int, Str)]\n    def host_res(x: Result[(Int, Str), (Bool, Str)]) -> Result[(Int, Str), (Bool, Str)]\n\nexport \"C\" def pair_echo(x: (Int, Str)) -> (Int, Str):\n    return x\n\nexport \"C\" def pair_make(n: Int) -> (Int, Str):\n    return (n, \"a\" + \"b\")\n\nexport \"C\" def nested_echo(x: ((Int, Str), Bool, Int)) -> ((Int, Str), Bool, Int):\n    return x\n\nexport \"C\" def opt_echo(x: Option[(Int, Str)]) -> Option[(Int, Str)]:\n    return x\n\nexport \"C\" def opt_make(n: Int) -> Option[(Int, Str)]:\n    if n < 0:\n        none: Option[(Int, Str)] = None\n        return none\n    return Some((n, \"ok\"))\n\nexport \"C\" def res_echo(x: Result[(Int, Str), (Bool, Str)]) -> Result[(Int, Str), (Bool, Str)]:\n    return x\n\nexport \"C\" def res_make(ok: Bool) -> Result[(Int, Str), (Bool, Str)]:\n    if ok:\n        return Ok((1, \"ab\"))\n    return Err((False, \"e\" + \"r\"))\n\ndef main():\n    a: (Int, Str) = host_pair((1, \"x\" + \"y\"))\n    print(a.0 + len(a.1))\n    o: Option[(Int, Str)] = host_opt(Some((2, \"p\" + \"q\")))\n    match o:\n        case Some(v):\n            print(v.0 + len(v.1))\n        case None:\n            print(0)\n    r: Result[(Int, Str), (Bool, Str)] = host_res(Ok((3, \"m\")))\n    match r:\n        case Ok(v):\n            print(v.0)\n        case Err(e):\n            print(len(e.1))\n",
            "test.octo",
        )
        .expect("compile affine structural tuple value C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CTupleAffine3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CTupleAffine5 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionTuple_A3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_A3_A3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.T_2_Int__Str = type { i64, %T.Str }"));
        assert!(library.contains("%T.O_T_2_Int__Str = type"));
        assert!(library.contains("%T.R_T_2_Int__Str_T_2_Bool__Str = type"));
        assert!(!library.contains("%T.COptionTuple = type"));
        assert!(!library.contains("%T.CResultTuple = type"));
        assert!(library.contains("declare void @host_pair(ptr sret(%T.CTupleAffine3) align 8, ptr byval(%T.CTupleAffine3) align 8)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionTuple_A3) align 8, ptr byval(%T.COptionTuple_A3) align 8)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultTuple_A3_A3) align 8, ptr byval(%T.CResultTuple_A3_A3) align 8)"));
        assert!(library.contains("call void @host_pair(ptr sret(%T.CTupleAffine3)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionTuple_A3)"));
        assert!(library.contains("call void @host_res(ptr sret(%T.CResultTuple_A3_A3)"));
        assert!(library.contains("define void @pair_echo(ptr sret(%T.CTupleAffine3) align 8 %sret, ptr byval(%T.CTupleAffine3) align 8 %arg0)"));
        assert!(library.contains(
            "define void @pair_make(ptr sret(%T.CTupleAffine3) align 8 %sret, i64 %arg0)"
        ));
        assert!(library.contains("define void @nested_echo(ptr sret(%T.CTupleAffine5) align 8 %sret, ptr byval(%T.CTupleAffine5) align 8 %arg0)"));
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionTuple_A3) align 8 %sret, ptr byval(%T.COptionTuple_A3) align 8 %arg0)"));
        assert!(library.contains(
            "define void @opt_make(ptr sret(%T.COptionTuple_A3) align 8 %sret, i64 %arg0)"
        ));
        assert!(library.contains("define void @res_echo(ptr sret(%T.CResultTuple_A3_A3) align 8 %sret, ptr byval(%T.CResultTuple_A3_A3) align 8 %arg0)"));
        assert!(library.contains(
            "define void @res_make(ptr sret(%T.CResultTuple_A3_A3) align 8 %sret, i1 zeroext %arg0)"
        ));
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CTupleAffine3 = type { i64, i64, i64 }"));
        assert!(executable.contains("%T.COptionTuple_A3 = type { i64, i64, i64, i64 }"));
        assert!(executable.contains("%T.CResultTuple_A3_A3 = type { i64, i64, i64, i64 }"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CTupleAffine3 = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.COptionTuple_A3 = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultTuple_A3_A3 = type { i64, i64, i64, i64 }"));
        assert!(
            wasm_library.contains("define %T.CTupleAffine3 @pair_echo(%T.CTupleAffine3 %arg0)")
        );
        assert!(wasm_library.contains("define %T.CTupleAffine3 @pair_make(i64 %arg0)"));
        assert!(
            wasm_library.contains("define %T.CTupleAffine5 @nested_echo(%T.CTupleAffine5 %arg0)")
        );
        assert!(
            wasm_library.contains("define %T.COptionTuple_A3 @opt_echo(%T.COptionTuple_A3 %arg0)")
        );
        assert!(wasm_library.contains("define %T.COptionTuple_A3 @opt_make(i64 %arg0)"));
        assert!(
            wasm_library
                .contains("define %T.CResultTuple_A3_A3 @res_echo(%T.CResultTuple_A3_A3 %arg0)")
        );
        assert!(wasm_library.contains("define %T.CResultTuple_A3_A3 @res_make(i1 zeroext %arg0)"));
        assert!(wasm_library.contains("declare %T.CTupleAffine3 @host_pair(%T.CTupleAffine3)"));
        assert!(wasm_library.contains("declare %T.COptionTuple_A3 @host_opt(%T.COptionTuple_A3)"));
        assert!(
            wasm_library.contains("declare %T.CResultTuple_A3_A3 @host_res(%T.CResultTuple_A3_A3)")
        );
    }

    #[test]
    fn emits_c_abi_affine_tuple_rows() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_pair_rows(xs: List[(Int, Str)]) -> List[(Int, Str)]\n    def host_opt_rows(xs: List[Option[(Int, Str)]]) -> List[Option[(Int, Str)]]\n    def host_res_rows(xs: List[Result[(Int, Str), (Bool, Str)]]) -> List[Result[(Int, Str), (Bool, Str)]]\n\nexport \"C\" def pair_rows_echo(xs: List[(Int, Str)]) -> List[(Int, Str)]:\n    return xs\n\nexport \"C\" def pair_rows_make() -> List[(Int, Str)]:\n    return [(1, \"a\" + \"b\"), (2, \"lit\")]\n\nexport \"C\" def opt_rows_echo(xs: List[Option[(Int, Str)]]) -> List[Option[(Int, Str)]]:\n    return xs\n\nexport \"C\" def opt_rows_make() -> List[Option[(Int, Str)]]:\n    none: Option[(Int, Str)] = None\n    return [Some((1, \"ab\")), none, Some((2, \"lit\"))]\n\nexport \"C\" def res_rows_echo(xs: List[Result[(Int, Str), (Bool, Str)]]) -> List[Result[(Int, Str), (Bool, Str)]]:\n    return xs\n\nexport \"C\" def res_rows_make() -> List[Result[(Int, Str), (Bool, Str)]]:\n    return [Ok((3, \"c\")), Err((False, \"d\"))]\n\nexport \"C\" def nested_rows_echo(xs: List[(Int, (Str, Bool))]) -> List[(Int, (Str, Bool))]:\n    return xs\n\nexport \"C\" def mixed_echo(x: Result[(Int, Str), (Bool, Int)]) -> Result[(Int, Str), (Bool, Int)]:\n    return x\n\nexport \"C\" def wide_make() -> Result[(Int, Str), (Str, Bool, Int)]:\n    return Ok((1, \"x\" + \"y\"))\n\ndef main():\n    xs: List[(Int, Str)] = [(1, \"a\" + \"b\")]\n    ys: List[(Int, Str)] = host_pair_rows(xs)\n    print(len(ys))\n",
            "test.octo",
        )
        .expect("compile affine structural tuple rows C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CTupleAffine3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CTupleAffine4 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionTuple_A3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_A3_2 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_A3_A3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_A3_A4 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.T_2_Int__Str = type { i64, %T.Str }"));
        assert!(library.contains("%T.O_T_2_Int__Str = type"));
        assert!(library.contains("%T.R_T_2_Int__Str_T_2_Bool__Str = type"));
        assert!(library.contains("%T.T_2_Int__T_2_Str__Bool = type"));
        assert!(!library.contains("%T.COptionTuple = type"));
        assert!(!library.contains("%T.CResultTuple = type"));
        for elem in [
            "%T.CTupleAffine3",
            "%T.COptionTuple_A3",
            "%T.CResultTuple_A3_A3",
            "%T.CTupleAffine4",
            "%T.T_2_Int__Str",
            "%T.O_T_2_Int__Str",
            "%T.R_T_2_Int__Str_T_2_Bool__Str",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array GEP for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_pair_rows(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_opt_rows(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_res_rows(%T.CList)"));
        assert!(library.contains("call %T.CList @host_pair_rows(%T.CList"));
        assert!(library.contains("define %T.CList @pair_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @pair_rows_make()"));
        assert!(library.contains("define %T.CList @opt_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @opt_rows_make()"));
        assert!(library.contains("define %T.CList @res_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @res_rows_make()"));
        assert!(library.contains("define %T.CList @nested_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define void @mixed_echo(ptr sret(%T.CResultTuple_A3_2) align 8 %sret, ptr byval(%T.CResultTuple_A3_2) align 8 %arg0)"));
        assert!(
            library
                .contains("define void @wide_make(ptr sret(%T.CResultTuple_A3_A4) align 8 %sret)")
        );
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CTupleAffine3 = type { i64, i64, i64 }"));
        assert!(executable.contains("%T.CResultTuple_A3_A4 = type { i64, i64, i64, i64, i64 }"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("define %T.CList @pair_rows_echo(%T.CList %arg0)"));
        assert!(wasm_library.contains("define %T.CList @pair_rows_make()"));
        assert!(wasm_library.contains("define %T.CList @opt_rows_echo(%T.CList %arg0)"));
        assert!(
            wasm_library
                .contains("define %T.CResultTuple_A3_2 @mixed_echo(%T.CResultTuple_A3_2 %arg0)")
        );
        assert!(wasm_library.contains("define %T.CResultTuple_A3_A4 @wide_make()"));
        assert!(wasm_library.contains("declare %T.CList @host_pair_rows(%T.CList)"));
    }

    #[test]
    fn emits_c_abi_affine_user_enum_values() {
        let program = crate::compile_to_mir(
            "enum Msg:\n    Text(Str)\n    Count(Int)\n    Flag(Bool)\n    Blank\n\nextern \"C\":\n    def host_msg(x: Msg) -> Msg\n\nexport \"C\" def echo_msg(x: Msg) -> Msg:\n    return x\n\nexport \"C\" def make_msg() -> Msg:\n    return Msg.Text(\"ab\" + \"c\")\n\ndef main():\n    y: Msg = host_msg(Msg.Text(\"x\" + \"y\"))\n    match y:\n        case Msg.Text(s):\n            print(len(s))\n        case Msg.Count(v):\n            print(v)\n        case Msg.Flag(b):\n            if b:\n                print(1)\n            else:\n                print(0)\n        case Msg.Blank:\n            print(-1)\n",
            "test.octo",
        )
        .expect("compile affine user enum value C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CEnumAffine = type { i64, i64, i64 }"));
        assert!(!library.contains("%T.CEnum = type"));
        assert!(library.contains("%T.E_Msg = type"));
        assert!(library.contains("sret(%T.CEnumAffine)"));
        assert!(library.contains("byval(%T.CEnumAffine)"));
        assert!(library.contains("declare void @host_msg(ptr sret(%T.CEnumAffine)"));
        assert!(library.contains("call void @host_msg(ptr sret(%T.CEnumAffine)"));
        assert!(library.contains("define void @echo_msg(ptr sret(%T.CEnumAffine)"));
        assert!(library.contains("define void @make_msg(ptr sret(%T.CEnumAffine)"));
        assert!(library.contains("inttoptr i64"));
        assert!(library.contains("ptrtoint ptr"));
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CEnumAffine = type { i64, i64, i64 }"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CEnumAffine = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CEnumAffine @host_msg(%T.CEnumAffine)"));
        assert!(wasm_library.contains("define %T.CEnumAffine @echo_msg(%T.CEnumAffine %arg0)"));
        assert!(wasm_library.contains("define %T.CEnumAffine @make_msg()"));
        assert!(!wasm_library.contains("@echo_msg(%T.CEnum %arg0)"));
    }

    #[test]
    fn emits_c_abi_multifield_affine_user_enum_values() {
        let program = crate::compile_to_mir(
            "enum Payload:\n    Empty\n    Pair(Str, Int)\n    Wide(Bool, Str, Int, Str)\n\nextern \"C\":\n    def host_val(x: Payload) -> Payload\n    def host_opt(x: Option[Payload]) -> Option[Payload]\n    def host_res(x: Result[Payload, Int]) -> Result[Payload, Int]\n    def host_rows(xs: List[Payload]) -> List[Payload]\n\nexport \"C\" def echo_val(x: Payload) -> Payload:\n    return x\n\nexport \"C\" def make_pair() -> Payload:\n    return Payload.Pair(\"a\" + \"b\", 7)\n\nexport \"C\" def make_wide(flag: Bool) -> Payload:\n    return Payload.Wide(flag, \"c\" + \"d\", 9, \"e\")\n\nexport \"C\" def opt_echo(x: Option[Payload]) -> Option[Payload]:\n    return x\n\nexport \"C\" def res_echo(x: Result[Payload, Int]) -> Result[Payload, Int]:\n    return x\n\nexport \"C\" def rows_echo(xs: List[Payload]) -> List[Payload]:\n    return xs\n\ndef main():\n    y: Payload = host_val(Payload.Pair(\"x\" + \"y\", 1))\n    match y:\n        case Payload.Empty:\n            print(0)\n        case Payload.Pair(s, n):\n            print(len(s) + n)\n        case Payload.Wide(b, s, n, t):\n            if b:\n                print(len(s) + n + len(t))\n            else:\n                print(n)\n    rows: List[Payload] = [Payload.Pair(\"z\" + \"w\", 2)]\n    out_rows: List[Payload] = host_rows(rows)\n    print(len(out_rows))\n",
            "test.octo",
        )
        .expect("compile multi-field affine user enum fixture");
        let library = emit_library(&program);
        // Wide flattening: Wide(Bool, Str, Int, Str) = 1 + 2 + 1 + 2 = 6
        // payload words plus the tag word → 7-word C row.
        assert!(
            library.contains("%T.CEnumAffine_Payload = type { i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(!library.contains("%T.CEnumAffine = type"));
        assert!(
            library.contains(
                "%T.COptionEnum_Payload = type { i64, i64, i64, i64, i64, i64, i64, i64 }"
            )
        );
        assert!(library.contains(
            "%T.CResultEnum_Payload_Int = type { i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(library.contains("sret(%T.CEnumAffine_Payload)"));
        assert!(library.contains("byval(%T.CEnumAffine_Payload)"));
        assert!(library.contains("declare void @host_val(ptr sret(%T.CEnumAffine_Payload)"));
        assert!(library.contains("call void @host_val(ptr sret(%T.CEnumAffine_Payload)"));
        assert!(library.contains("define void @echo_val(ptr sret(%T.CEnumAffine_Payload)"));
        assert!(library.contains("define void @make_pair(ptr sret(%T.CEnumAffine_Payload)"));
        assert!(library.contains("define void @make_wide(ptr sret(%T.CEnumAffine_Payload)"));
        assert!(library.contains("sret(%T.COptionEnum_Payload)"));
        assert!(library.contains("sret(%T.CResultEnum_Payload_Int)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("call %T.CList @host_rows(%T.CList"));
        let executable = emit(&program);
        assert!(
            executable
                .contains("%T.CEnumAffine_Payload = type { i64, i64, i64, i64, i64, i64, i64 }")
        );
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library
                .contains("%T.CEnumAffine_Payload = type { i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(
            wasm_library
                .contains("declare %T.CEnumAffine_Payload @host_val(%T.CEnumAffine_Payload)")
        );
        assert!(
            wasm_library
                .contains("define %T.CEnumAffine_Payload @echo_val(%T.CEnumAffine_Payload %arg0)")
        );
        assert!(wasm_library.contains("define %T.CEnumAffine_Payload @make_pair()"));
        assert!(
            wasm_library.contains("define %T.CEnumAffine_Payload @make_wide(i1 zeroext %arg0)")
        );
    }

    #[test]
    fn emits_c_abi_nested_scalar_affine_user_enum_field_values() {
        let program = crate::compile_to_mir(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct S:\n    p: (Int, Bool)\n    y: Vector[Int, 3]\n\nenum AE:\n    Empty\n    Text(Str)\n    Flat(Int, Bool, Str)\n    Nested(Inner, Str)\n    Tup((Int, Bool, Int), Str)\n    Vec(Vector[Bool, 2], Str)\n    Big(S, Str, Bool)\n\nextern \"C\":\n    def host_ae(x: AE) -> AE\n    def host_opt(x: Option[AE]) -> Option[AE]\n    def host_res(x: Result[AE, Int]) -> Result[AE, Int]\n    def host_rows(xs: List[AE]) -> List[AE]\n\nexport \"C\" def ae_echo(x: AE) -> AE:\n    return x\n\nexport \"C\" def ae_make() -> AE:\n    return AE.Big(S((7, True), [1, 2, 3]), \"a\" + \"b\", True)\n\nexport \"C\" def ae_make_flat() -> AE:\n    return AE.Flat(5, True, \"c\" + \"d\")\n\nexport \"C\" def ae_desc(x: AE) -> Int:\n    match x:\n        case AE.Empty:\n            return 0\n        case AE.Text(s):\n            return len(s)\n        case AE.Flat(a, b, s):\n            return a + len(s)\n        case AE.Nested(i, s):\n            return i.a + len(s)\n        case AE.Tup(t, s):\n            return t.0 + len(s)\n        case AE.Vec(v, s):\n            return len(s)\n        case AE.Big(st, s, f):\n            return st.p.0 + len(s)\n\nexport \"C\" def opt_echo(x: Option[AE]) -> Option[AE]:\n    return x\n\nexport \"C\" def res_echo(x: Result[AE, Int]) -> Result[AE, Int]:\n    return x\n\nexport \"C\" def rows_echo(xs: List[AE]) -> List[AE]:\n    return xs\n\ndef main():\n    y: AE = host_ae(AE.Big(S((7, True), [1, 2, 3]), \"e\" + \"f\", True))\n    print(ae_desc(y))\n    o: Option[AE] = host_opt(Some(AE.Flat(5, True, \"g\" + \"h\")))\n    match o:\n        case Some(v):\n            print(ae_desc(v))\n        case None:\n            print(-1)\n    rows: List[AE] = [AE.Vec([True, False], \"i\" + \"j\")]\n    out_rows: List[AE] = host_rows(rows)\n    print(len(out_rows))\n",
            "test.octo",
        )
        .expect("compile nested scalar affine user enum fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CEnumAffine_AE = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_AE = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_AE_Int = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStruct_Inner = type { i64, i64 }",
            "%T.CStruct_S = type { i64, i64, i64, i64, i64 }",
            "%T.CTuple2 = type { i64, i64 }",
            "%T.CTuple3 = type { i64, i64, i64 }",
            "%T.CVector_2 = type { i64, i64 }",
            "%T.CVector_3 = type { i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(!library.contains("%T.CEnumAffine = type"));
        assert!(library.contains(
            "declare void @host_ae(ptr sret(%T.CEnumAffine_AE) align 8, ptr byval(%T.CEnumAffine_AE) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_opt(ptr sret(%T.COptionEnum_AE) align 8, ptr byval(%T.COptionEnum_AE) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_res(ptr sret(%T.CResultEnum_AE_Int) align 8, ptr byval(%T.CResultEnum_AE_Int) align 8)"
        ));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains(
            "define void @ae_echo(ptr sret(%T.CEnumAffine_AE) align 8 %sret, ptr byval(%T.CEnumAffine_AE) align 8 %arg0)"
        ));
        assert!(
            library.contains("define void @ae_make(ptr sret(%T.CEnumAffine_AE) align 8 %sret)")
        );
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionEnum_AE)"));
        assert!(library.contains("define void @res_echo(ptr sret(%T.CResultEnum_AE_Int)"));
        assert!(library.contains("define %T.CList @rows_echo(%T.CList %arg0)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(
            executable.contains(
                "%T.CEnumAffine_AE = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
            )
        );
        assert!(executable.contains("call void @host_ae(ptr sret(%T.CEnumAffine_AE)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library.contains(
                "%T.CEnumAffine_AE = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
            )
        );
        assert!(wasm_library.contains("\"wasm-export-name\"=\"ae_echo\""));
    }

    #[test]
    fn emits_c_abi_nested_scalar_affine_struct_field_values() {
        let program = crate::compile_to_mir(
            "struct Inner:\n    a: Int\n    b: Bool\n\nstruct AffNest:\n    inr: Inner\n    tag: Str\n\nstruct AffTup:\n    pr: (Int, Bool, Int)\n    tag: Str\n\nstruct AffVec:\n    v: Vector[Bool, 2]\n    tag: Str\n\nstruct AffBig:\n    x: Int\n    inr: Inner\n    pr: (Int, Bool, Int)\n    v: Vector[Bool, 2]\n    tag: Str\n    flag: Bool\n\nextern \"C\":\n    def host_nest(x: AffNest) -> AffNest\n    def host_big(x: AffBig) -> AffBig\n    def host_opt(x: Option[AffBig]) -> Option[AffBig]\n    def host_res(x: Result[AffBig, AffNest]) -> Result[AffBig, AffNest]\n    def host_rows(xs: List[AffBig]) -> List[AffBig]\n\nexport \"C\" def big_echo(x: AffBig) -> AffBig:\n    return x\n\nexport \"C\" def big_make() -> AffBig:\n    return AffBig(1, Inner(2, True), (3, False, 4), [True, False], \"a\" + \"b\", True)\n\nexport \"C\" def big_desc(x: AffBig) -> Int:\n    t: Int = x.x + x.inr.a + x.pr.0 + len(x.tag)\n    if x.inr.b:\n        t += 1\n    if x.v[0]:\n        t += 2\n    if x.flag:\n        t += 3\n    return t\n\nexport \"C\" def opt_echo(x: Option[AffBig]) -> Option[AffBig]:\n    return x\n\nexport \"C\" def res_echo(x: Result[AffBig, AffNest]) -> Result[AffBig, AffNest]:\n    return x\n\nexport \"C\" def tup_echo(x: AffTup) -> AffTup:\n    return x\n\nexport \"C\" def vec_echo(x: AffVec) -> AffVec:\n    return x\n\nexport \"C\" def rows_echo(xs: List[AffBig]) -> List[AffBig]:\n    return xs\n\ndef main():\n    y: AffBig = host_big(AffBig(1, Inner(2, True), (3, False, 4), [True, False], \"e\" + \"f\", True))\n    print(big_desc(y))\n    o: Option[AffBig] = host_opt(Some(AffBig(1, Inner(2, True), (3, False, 4), [True, False], \"g\" + \"h\", True)))\n    match o:\n        case Some(v):\n            print(v.x)\n        case None:\n            print(-1)\n    rows: List[AffBig] = host_rows([AffBig(1, Inner(2, True), (3, False, 4), [True, False], \"i\" + \"j\", True)])\n    print(len(rows))\n",
            "test.octo",
        )
        .expect("compile nested scalar affine struct fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CStructAffine_AffNest = type { i64, i64, i64, i64 }",
            "%T.CStructAffine_AffTup = type { i64, i64, i64, i64, i64 }",
            "%T.CStructAffine_AffVec = type { i64, i64, i64, i64 }",
            "%T.CStructAffine_AffBig = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionStruct_AffBig = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultStruct_AffBig_AffNest = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStruct_Inner = type { i64, i64 }",
            "%T.CTuple3 = type { i64, i64, i64 }",
            "%T.CVector_2 = type { i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(library.contains(
            "declare void @host_big(ptr sret(%T.CStructAffine_AffBig) align 8, ptr byval(%T.CStructAffine_AffBig) align 8)"
        ));
        assert!(library.contains(
            "define void @big_echo(ptr sret(%T.CStructAffine_AffBig) align 8 %sret, ptr byval(%T.CStructAffine_AffBig) align 8 %arg0)"
        ));
        assert!(
            library
                .contains("define void @big_make(ptr sret(%T.CStructAffine_AffBig) align 8 %sret)")
        );
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionStruct_AffBig)"));
        assert!(
            library.contains("define void @res_echo(ptr sret(%T.CResultStruct_AffBig_AffNest)")
        );
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(executable.contains(
            "%T.CStructAffine_AffBig = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(executable.contains("call void @host_big(ptr sret(%T.CStructAffine_AffBig)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains(
            "%T.CStructAffine_AffBig = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(wasm_library.contains("\"wasm-export-name\"=\"big_echo\""));
    }

    #[test]
    fn emits_c_abi_nested_enum_payload_compositions() {
        let program = crate::compile_to_mir(
            "enum Unit:\n    A\n    B\n\nenum Small:\n    Empty\n    One(Int)\n    Two(Bool, Int)\n\nenum Payload:\n    Empty\n    Pair(Str, Int)\n    Wide(Bool, Str, Int, Str)\n\nextern \"C\":\n    def host_oo(x: Option[Option[Payload]]) -> Option[Option[Payload]]\n    def host_rop(x: Result[Option[Payload], Small]) -> Result[Option[Payload], Small]\n    def host_rso(x: Result[Small, Option[Payload]]) -> Result[Small, Option[Payload]]\n    def host_opt_res(x: Option[Result[Small, Payload]]) -> Option[Result[Small, Payload]]\n    def host_os(x: Option[Small]) -> Option[Small]\n    def host_oos(x: Option[Option[Small]]) -> Option[Option[Small]]\n    def host_ru(x: Result[Option[Unit], Option[Unit]]) -> Result[Option[Unit], Option[Unit]]\n    def host_oo_rows(xs: List[Option[Option[Payload]]]) -> List[Option[Option[Payload]]]\n    def host_rop_rows(xs: List[Result[Option[Payload], Small]]) -> List[Result[Option[Payload], Small]]\n\nexport \"C\" def oo_echo(x: Option[Option[Payload]]) -> Option[Option[Payload]]:\n    return x\n\nexport \"C\" def rop_echo(x: Result[Option[Payload], Small]) -> Result[Option[Payload], Small]:\n    return x\n\nexport \"C\" def rso_echo(x: Result[Small, Option[Payload]]) -> Result[Small, Option[Payload]]:\n    return x\n\nexport \"C\" def opt_res_echo(x: Option[Result[Small, Payload]]) -> Option[Result[Small, Payload]]:\n    return x\n\nexport \"C\" def os_echo(x: Option[Small]) -> Option[Small]:\n    return x\n\nexport \"C\" def oos_echo(x: Option[Option[Small]]) -> Option[Option[Small]]:\n    return x\n\nexport \"C\" def ru_echo(x: Result[Option[Unit], Option[Unit]]) -> Result[Option[Unit], Option[Unit]]:\n    return x\n\nexport \"C\" def oo_rows_echo(xs: List[Option[Option[Payload]]]) -> List[Option[Option[Payload]]]:\n    return xs\n\nexport \"C\" def rop_rows_echo(xs: List[Result[Option[Payload], Small]]) -> List[Result[Option[Payload], Small]]:\n    return xs\n\ndef main():\n    inner: Option[Payload] = None\n    oo: Option[Option[Payload]] = Some(inner)\n    oo_out: Option[Option[Payload]] = host_oo(oo)\n    os: Option[Small] = Some(Small.Two(True, 1))\n    os_out: Option[Small] = host_os(os)\n    inner2: Option[Payload] = None\n    row0: Option[Option[Payload]] = Some(inner2)\n    row1: Option[Option[Payload]] = None\n    rows: List[Option[Option[Payload]]] = [row0, row1]\n    rows_out: List[Option[Option[Payload]]] = host_oo_rows(rows)\n    print(len(rows_out))\n",
            "test.octo",
        )
        .expect("compile nested enum payload composition fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.COptionEnum_Option_Payload = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_Option_Small = type { i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_Option_Payload_Small = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_Small_Option_Payload = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_Result_Small_Payload = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_Small = type { i64, i64, i64, i64 }",
            "%T.CResultEnum_Option_Unit_Option_Unit = type { i64, i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing named C row {ty}");
        }
        for ty in [
            "%T.O_O_E_Payload = type",
            "%T.O_O_E_Small = type",
            "%T.R_O_E_Payload_E_Small = type",
            "%T.R_E_Small_O_E_Payload = type",
            "%T.O_R_E_Small_E_Payload = type",
            "%T.O_E_Small = type",
            "%T.R_O_E_Unit_O_E_Unit = type",
        ] {
            assert!(library.contains(ty), "missing internal enum row {ty}");
        }
        for elem in [
            "%T.COptionEnum_Option_Payload",
            "%T.O_O_E_Payload",
            "%T.CResultEnum_Option_Payload_Small",
            "%T.R_O_E_Payload_E_Small",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array GEP for {elem}"
            );
        }
        for name in [
            "host_oo",
            "host_rop",
            "host_oos",
            "host_rso",
            "host_opt_res",
            "host_os",
            "host_ru",
            "host_oo_rows",
            "host_rop_rows",
        ] {
            assert!(library.contains(name), "missing extern {name}");
        }
        for row in [
            "%T.COptionEnum_Option_Payload",
            "%T.CResultEnum_Option_Payload_Small",
            "%T.CResultEnum_Small_Option_Payload",
            "%T.COptionEnum_Result_Small_Payload",
            "%T.COptionEnum_Small",
            "%T.CResultEnum_Option_Unit_Option_Unit",
        ] {
            assert!(
                library.contains(&format!("sret({row})")),
                "missing sret for {row}"
            );
            assert!(
                library.contains(&format!("byval({row})")),
                "missing byval for {row}"
            );
        }
        assert!(library.contains("define void @oo_echo(ptr sret(%T.COptionEnum_Option_Payload)"));
        assert!(
            library.contains("define void @rop_echo(ptr sret(%T.CResultEnum_Option_Payload_Small)")
        );
        assert!(
            library.contains("define void @rso_echo(ptr sret(%T.CResultEnum_Small_Option_Payload)")
        );
        assert!(
            library.contains(
                "define void @opt_res_echo(ptr sret(%T.COptionEnum_Result_Small_Payload)"
            )
        );
        assert!(library.contains("define void @os_echo(ptr sret(%T.COptionEnum_Small)"));
        assert!(library.contains("define void @oos_echo(ptr sret(%T.COptionEnum_Option_Small)"));
        assert!(
            library
                .contains("define void @ru_echo(ptr sret(%T.CResultEnum_Option_Unit_Option_Unit)")
        );
        assert!(library.contains("define %T.CList @oo_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @rop_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("call void @host_oo(ptr sret(%T.COptionEnum_Option_Payload)"));
        assert!(library.contains("call %T.CList @host_oo_rows(%T.CList"));
        assert!(library.contains("cabi_optenum_affine_some"));
        assert!(library.contains("cabi_resenum_affine_ok"));
        let executable = emit(&program);
        assert!(executable.contains(
            "%T.COptionEnum_Option_Payload = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(executable.contains("call void @host_oo(ptr sret(%T.COptionEnum_Option_Payload)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains(
            "%T.COptionEnum_Option_Payload = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(wasm_library.contains(
            "define %T.COptionEnum_Option_Payload @oo_echo(%T.COptionEnum_Option_Payload %arg0)"
        ));
        assert!(wasm_library.contains(
            "declare %T.COptionEnum_Option_Payload @host_oo(%T.COptionEnum_Option_Payload)"
        ));
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Option_Payload_Small @rop_echo(%T.CResultEnum_Option_Payload_Small %arg0)"
        ));
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Option_Unit_Option_Unit @ru_echo(%T.CResultEnum_Option_Unit_Option_Unit %arg0)"
        ));
    }

    #[test]
    fn emits_c_abi_nested_vector_payload_compositions() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_oo(x: Option[Option[Vector[Int, 4]]]) -> Option[Option[Vector[Int, 4]]]\n    def host_rop(x: Result[Option[Vector[Bool, 1]], (Int, Bool)]) -> Result[Option[Vector[Bool, 1]], (Int, Bool)]\n    def host_deep(x: Option[Result[Vector[Int, 4], Vector[Bool, 2]]]) -> Option[Result[Vector[Int, 4], Vector[Bool, 2]]]\n    def host_aff(x: Result[Option[Vector[Int, 4]], (Int, Str)]) -> Result[Option[Vector[Int, 4]], (Int, Str)]\n    def host_rows(xs: List[Option[Option[Vector[Int, 4]]]]) -> List[Option[Option[Vector[Int, 4]]]]\n\nexport \"C\" def oo_vec_echo(x: Option[Option[Vector[Int, 4]]]) -> Option[Option[Vector[Int, 4]]]:\n    return x\n\nexport \"C\" def rop_vec_echo(x: Result[Option[Vector[Bool, 1]], (Int, Bool)]) -> Result[Option[Vector[Bool, 1]], (Int, Bool)]:\n    return x\n\nexport \"C\" def deep_vec_echo(x: Option[Result[Vector[Int, 4], Vector[Bool, 2]]]) -> Option[Result[Vector[Int, 4], Vector[Bool, 2]]]:\n    return x\n\nexport \"C\" def aff_vec_echo(x: Result[Option[Vector[Int, 4]], (Int, Str)]) -> Result[Option[Vector[Int, 4]], (Int, Str)]:\n    return x\n\nexport \"C\" def oo_vec_rows_echo(xs: List[Option[Option[Vector[Int, 4]]]]) -> List[Option[Option[Vector[Int, 4]]]]:\n    return xs\n\ndef main():\n    inner: Option[Vector[Int, 4]] = None\n    oo: Option[Option[Vector[Int, 4]]] = Some(inner)\n    out: Option[Option[Vector[Int, 4]]] = host_oo(oo)\n    r: Result[Option[Vector[Bool, 1]], (Int, Bool)] = host_rop(Ok(Some([True])))\n    match r:\n        case Ok(v):\n            print(1)\n        case Err(p):\n            print(2)\n    d: Option[Result[Vector[Int, 4], Vector[Bool, 2]]] = host_deep(Some(Ok([9, 8, 7, 6])))\n    match d:\n        case Some(v):\n            print(3)\n        case None:\n            print(4)\n    t: (Int, Str) = (3, \"lit\")\n    a: Result[Option[Vector[Int, 4]], (Int, Str)] = host_aff(Err(t))\n    match a:\n        case Ok(v):\n            print(5)\n        case Err(p):\n            print(len(p.1))\n    rs: List[Option[Option[Vector[Int, 4]]]] = host_rows([Some(inner)])\n    print(len(rs))\n",
            "test.octo",
        )
        .expect("compile nested vector payload composition fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CVector_1 = type { i64 }",
            "%T.CVector_2 = type { i64, i64 }",
            "%T.CVector_4 = type { i64, i64, i64, i64 }",
            "%T.COptionVector_1 = type { i64, i64, i64 }",
            "%T.COptionVector_4 = type { i64, i64, i64, i64, i64 }",
            "%T.CResultVector_4_2 = type { i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_Option_Vector_4 = type { i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_Result_Vector_4_Vector_2 = type { i64, i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_Option_Vector_1_Tuple_2 = type { i64, i64, i64, i64 }",
            "%T.CResultEnum_Option_Vector_4_ATuple_3 = type { i64, i64, i64, i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing named C row {ty}");
        }
        for ty in [
            "%T.O_O_V4_Int = type",
            "%T.R_V4_Int_V2_Bool = type",
            "%T.O_R_V4_Int_V2_Bool = type",
            "%T.O_V1_Bool = type",
            "%T.R_O_V1_Bool_T_2_Int__Bool = type",
            "%T.R_O_V4_Int_T_2_Int__Str = type",
        ] {
            assert!(library.contains(ty), "missing internal row {ty}");
        }
        for elem in ["%T.COptionEnum_Option_Vector_4", "%T.O_O_V4_Int"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array GEP for {elem}"
            );
        }
        for row in [
            "%T.COptionEnum_Option_Vector_4",
            "%T.CResultEnum_Option_Vector_1_Tuple_2",
            "%T.COptionEnum_Result_Vector_4_Vector_2",
            "%T.CResultEnum_Option_Vector_4_ATuple_3",
        ] {
            assert!(
                library.contains(&format!("sret({row})")),
                "missing sret for {row}"
            );
            assert!(
                library.contains(&format!("byval({row})")),
                "missing byval for {row}"
            );
        }
        assert!(
            library.contains("define void @oo_vec_echo(ptr sret(%T.COptionEnum_Option_Vector_4)")
        );
        assert!(library.contains(
            "define void @rop_vec_echo(ptr sret(%T.CResultEnum_Option_Vector_1_Tuple_2)"
        ));
        assert!(library.contains(
            "define void @deep_vec_echo(ptr sret(%T.COptionEnum_Result_Vector_4_Vector_2)"
        ));
        assert!(library.contains(
            "define void @aff_vec_echo(ptr sret(%T.CResultEnum_Option_Vector_4_ATuple_3)"
        ));
        assert!(library.contains("define %T.CList @oo_vec_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("call void @host_oo(ptr sret(%T.COptionEnum_Option_Vector_4)"));
        assert!(
            library
                .contains("call void @host_aff(ptr sret(%T.CResultEnum_Option_Vector_4_ATuple_3)")
        );
        assert!(library.contains("call %T.CList @host_rows(%T.CList"));
        assert!(library.contains("cabi_resenum_affine_ok"));
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(
            executable
                .contains("%T.COptionEnum_Option_Vector_4 = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(executable.contains("call void @host_oo(ptr sret(%T.COptionEnum_Option_Vector_4)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library
                .contains("%T.COptionEnum_Option_Vector_4 = type { i64, i64, i64, i64, i64, i64 }")
        );
        assert!(wasm_library.contains(
            "define %T.COptionEnum_Option_Vector_4 @oo_vec_echo(%T.COptionEnum_Option_Vector_4 %arg0)"
        ));
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Option_Vector_1_Tuple_2 @rop_vec_echo(%T.CResultEnum_Option_Vector_1_Tuple_2 %arg0)"
        ));
        assert!(wasm_library.contains(
            "define %T.COptionEnum_Result_Vector_4_Vector_2 @deep_vec_echo(%T.COptionEnum_Result_Vector_4_Vector_2 %arg0)"
        ));
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Option_Vector_4_ATuple_3 @aff_vec_echo(%T.CResultEnum_Option_Vector_4_ATuple_3 %arg0)"
        ));
    }

    #[test]
    fn emits_c_abi_nested_struct_tuple_payload_compositions() {
        let program = crate::compile_to_mir(
            "struct Small:\n    a: Int\n    b: Bool\n\nstruct Aff:\n    name: Str\n    n: Int\n\nextern \"C\":\n    def host_oo(x: Option[Option[Aff]]) -> Option[Option[Aff]]\n    def host_rop(x: Result[Option[Small], (Int, Bool)]) -> Result[Option[Small], (Int, Bool)]\n    def host_atup(x: Result[Option[(Int, Str)], (Bool, Int)]) -> Result[Option[(Int, Str)], (Bool, Int)]\n    def host_oo_rows(xs: List[Option[Option[Aff]]]) -> List[Option[Option[Aff]]]\n    def host_deep(x: Option[Result[Option[Small], Option[Aff]]]) -> Option[Result[Option[Small], Option[Aff]]]\n\nexport \"C\" def oo_echo(x: Option[Option[Aff]]) -> Option[Option[Aff]]:\n    return x\n\nexport \"C\" def rop_echo(x: Result[Option[Small], (Int, Bool)]) -> Result[Option[Small], (Int, Bool)]:\n    return x\n\nexport \"C\" def atup_echo(x: Result[Option[(Int, Str)], (Bool, Int)]) -> Result[Option[(Int, Str)], (Bool, Int)]:\n    return x\n\nexport \"C\" def oo_rows_echo(xs: List[Option[Option[Aff]]]) -> List[Option[Option[Aff]]]:\n    return xs\n\nexport \"C\" def deep_echo(x: Option[Result[Option[Small], Option[Aff]]]) -> Option[Result[Option[Small], Option[Aff]]]:\n    return x\n\ndef main():\n    inner: Option[Aff] = None\n    oo: Option[Option[Aff]] = Some(inner)\n    out: Option[Option[Aff]] = host_oo(oo)\n    s: Small = Small(1, True)\n    r: Result[Option[Small], (Int, Bool)] = Ok(Some(s))\n    r2: Result[Option[Small], (Int, Bool)] = host_rop(r)\n    t: (Int, Str) = (3, \"lit\")\n    at: Result[Option[(Int, Str)], (Bool, Int)] = Ok(Some(t))\n    at2: Result[Option[(Int, Str)], (Bool, Int)] = host_atup(at)\n    inner3: Option[Small] = None\n    deep: Option[Result[Option[Small], Option[Aff]]] = Some(Ok(inner3))\n    deep_out: Option[Result[Option[Small], Option[Aff]]] = host_deep(deep)\n    rows_out: List[Option[Option[Aff]]] = host_oo_rows([None])\n    print(len(rows_out))\n",
            "test.octo",
        )
        .expect("compile nested struct/tuple payload composition fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.COptionStruct_Aff = type { i64, i64, i64, i64 }",
            "%T.COptionEnum_Option_Struct_Aff = type { i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_Option_Struct_Small_Tuple_2 = type { i64, i64, i64, i64 }",
            "%T.COptionEnum_Result_Option_Struct_Small_Option_Struct_Aff = type { i64, i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_Option_ATuple_3_Tuple_2 = type { i64, i64, i64, i64, i64 }",
            "%T.COptionTuple_A3 = type { i64, i64, i64, i64 }",
            "%T.CTupleAffine3 = type { i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing named C row {ty}");
        }
        for ty in [
            "%T.O_O_S_Aff = type",
            "%T.R_O_S_Small_O_S_Aff = type",
            "%T.O_R_O_S_Small_O_S_Aff = type",
            "%T.O_S_Small = type",
            "%T.O_T_2_Int__Str = type",
        ] {
            assert!(library.contains(ty), "missing internal row {ty}");
        }
        for elem in ["%T.COptionEnum_Option_Struct_Aff", "%T.O_O_S_Aff"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array GEP for {elem}"
            );
        }
        for row in [
            "%T.COptionEnum_Option_Struct_Aff",
            "%T.CResultEnum_Option_Struct_Small_Tuple_2",
            "%T.CResultEnum_Option_ATuple_3_Tuple_2",
            "%T.COptionEnum_Result_Option_Struct_Small_Option_Struct_Aff",
        ] {
            assert!(
                library.contains(&format!("sret({row})")),
                "missing sret for {row}"
            );
            assert!(
                library.contains(&format!("byval({row})")),
                "missing byval for {row}"
            );
        }
        assert!(
            library.contains("define void @oo_echo(ptr sret(%T.COptionEnum_Option_Struct_Aff)")
        );
        assert!(library.contains(
            "define void @rop_echo(ptr sret(%T.CResultEnum_Option_Struct_Small_Tuple_2)"
        ));
        assert!(
            library.contains(
                "define void @atup_echo(ptr sret(%T.CResultEnum_Option_ATuple_3_Tuple_2)"
            )
        );
        assert!(library.contains(
            "define void @deep_echo(ptr sret(%T.COptionEnum_Result_Option_Struct_Small_Option_Struct_Aff)"
        ));
        assert!(library.contains("define %T.CList @oo_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("call void @host_oo(ptr sret(%T.COptionEnum_Option_Struct_Aff)"));
        assert!(library.contains("call %T.CList @host_oo_rows(%T.CList"));
        assert!(library.contains("cabi_optenum_affine_some"));
        assert!(library.contains("cabi_resenum_affine_ok"));
        let executable = emit(&program);
        assert!(
            executable
                .contains("%T.COptionEnum_Option_Struct_Aff = type { i64, i64, i64, i64, i64 }")
        );
        assert!(
            executable.contains("call void @host_oo(ptr sret(%T.COptionEnum_Option_Struct_Aff)")
        );
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library
                .contains("%T.COptionEnum_Option_Struct_Aff = type { i64, i64, i64, i64, i64 }")
        );
        assert!(wasm_library.contains(
            "define %T.COptionEnum_Option_Struct_Aff @oo_echo(%T.COptionEnum_Option_Struct_Aff %arg0)"
        ));
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Option_Struct_Small_Tuple_2 @rop_echo(%T.CResultEnum_Option_Struct_Small_Tuple_2 %arg0)"
        ));
        assert!(wasm_library.contains(
            "define %T.CResultEnum_Option_ATuple_3_Tuple_2 @atup_echo(%T.CResultEnum_Option_ATuple_3_Tuple_2 %arg0)"
        ));
    }

    #[test]
    fn emits_c_abi_affine_user_enum_option_result_values() {
        let program = crate::compile_to_mir(
            "enum Msg:\n    Text(Str)\n    Count(Int)\n    Flag(Bool)\n    Blank\n\nenum Small:\n    Empty\n    One(Int)\n    Two(Bool)\n\nextern \"C\":\n    def host_opt(x: Option[Msg]) -> Option[Msg]\n    def host_res(x: Result[Msg, Int]) -> Result[Msg, Int]\n    def host_res_rev(x: Result[Int, Msg]) -> Result[Int, Msg]\n    def host_res_mixed(x: Result[Msg, Small]) -> Result[Msg, Small]\nexport \"C\" def opt_echo(x: Option[Msg]) -> Option[Msg]:\n    return x\n\nexport \"C\" def opt_make(n: Int) -> Option[Msg]:\n    if n < 0:\n        none: Option[Msg] = None\n        return none\n    return Some(Msg.Text(\"a\" + \"b\"))\n\nexport \"C\" def res_echo(x: Result[Msg, Int]) -> Result[Msg, Int]:\n    return x\n\nexport \"C\" def res_make(ok: Bool) -> Result[Msg, Int]:\n    if ok:\n        return Ok(Msg.Text(\"k\"))\n    return Err(4)\n\nexport \"C\" def res_rev_echo(x: Result[Int, Msg]) -> Result[Int, Msg]:\n    return x\n\nexport \"C\" def res_rev_make(ok: Bool) -> Result[Int, Msg]:\n    if ok:\n        return Ok(1)\n    return Err(Msg.Text(\"e\" + \"r\"))\n\nexport \"C\" def res_mixed_echo(x: Result[Msg, Small]) -> Result[Msg, Small]:\n    return x\n\nexport \"C\" def res_msg_msg_echo(x: Result[Msg, Msg]) -> Result[Msg, Msg]:\n    return x\n\ndef main():\n    o: Option[Msg] = host_opt(Some(Msg.Text(\"x\" + \"y\")))\n    match o:\n        case Some(m):\n            print(1)\n        case None:\n            print(0)\n    r: Result[Msg, Int] = host_res(Ok(Msg.Count(2)))\n    match r:\n        case Ok(m):\n            print(2)\n        case Err(n):\n            print(n)\n    rr: Result[Int, Msg] = host_res_rev(Err(Msg.Flag(True)))\n    match rr:\n        case Ok(n):\n            print(n)\n        case Err(m):\n            print(3)\n    rm: Result[Msg, Small] = host_res_mixed(Ok(Msg.Blank))\n    match rm:\n        case Ok(m):\n            print(4)\n        case Err(s):\n            print(5)\n",
            "test.octo",
        )
        .expect("compile affine user enum option/result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CEnumAffine = type { i64, i64, i64 }"));
        assert!(library.contains("%T.COptionEnum_Msg = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum_Msg_Int = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum_Int_Msg = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum_Msg_Small = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum_Msg_Msg = type { i64, i64, i64, i64 }"));
        assert!(!library.contains("%T.COptionEnum = type"));
        assert!(!library.contains("%T.CResultEnum = type"));
        assert!(library.contains("sret(%T.COptionEnum_Msg)"));
        assert!(library.contains("byval(%T.COptionEnum_Msg)"));
        assert!(library.contains("sret(%T.CResultEnum_Msg_Int)"));
        assert!(library.contains("sret(%T.CResultEnum_Int_Msg)"));
        assert!(library.contains("sret(%T.CResultEnum_Msg_Small)"));
        assert!(library.contains("sret(%T.CResultEnum_Msg_Msg)"));
        assert!(library.contains("declare void @host_opt(ptr sret(%T.COptionEnum_Msg)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionEnum_Msg)"));
        assert!(library.contains("declare void @host_res(ptr sret(%T.CResultEnum_Msg_Int)"));
        assert!(library.contains("declare void @host_res_rev(ptr sret(%T.CResultEnum_Int_Msg)"));
        assert!(
            library.contains("declare void @host_res_mixed(ptr sret(%T.CResultEnum_Msg_Small)")
        );
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionEnum_Msg)"));
        assert!(library.contains("define void @opt_make(ptr sret(%T.COptionEnum_Msg)"));
        assert!(library.contains("define void @res_echo(ptr sret(%T.CResultEnum_Msg_Int)"));
        assert!(library.contains("define void @res_make(ptr sret(%T.CResultEnum_Msg_Int)"));
        assert!(library.contains("define void @res_rev_echo(ptr sret(%T.CResultEnum_Int_Msg)"));
        assert!(library.contains("define void @res_rev_make(ptr sret(%T.CResultEnum_Int_Msg)"));
        assert!(library.contains("define void @res_mixed_echo(ptr sret(%T.CResultEnum_Msg_Small)"));
        assert!(library.contains("define void @res_msg_msg_echo(ptr sret(%T.CResultEnum_Msg_Msg)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("cabi_optenum_affine_some"));
        assert!(library.contains("cabi_resenum_affine_ok"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionEnum_Msg = type { i64, i64, i64, i64 }"));
        assert!(executable.contains("call void @host_res(ptr sret(%T.CResultEnum_Msg_Int)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.COptionEnum_Msg = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CResultEnum_Msg_Int = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.COptionEnum_Msg @host_opt(%T.COptionEnum_Msg)"));
        assert!(
            wasm_library
                .contains("declare %T.CResultEnum_Msg_Int @host_res(%T.CResultEnum_Msg_Int)")
        );
        assert!(
            wasm_library.contains("define %T.COptionEnum_Msg @opt_echo(%T.COptionEnum_Msg %arg0)")
        );
        assert!(
            wasm_library
                .contains("define %T.CResultEnum_Msg_Int @res_echo(%T.CResultEnum_Msg_Int %arg0)")
        );
    }

    #[test]
    fn emits_c_abi_affine_user_enum_option_result_rows() {
        let program = crate::compile_to_mir(
            "enum Msg:\n    Text(Str)\n    Count(Int)\n    Flag(Bool)\n    Blank\n\nenum Small:\n    Empty\n    One(Int)\n    Two(Bool)\n\nextern \"C\":\n    def host_opt_rows(xs: List[Option[Msg]]) -> List[Option[Msg]]\n    def host_res_rows(xs: List[Result[Msg, Int]]) -> List[Result[Msg, Int]]\n    def host_res_rev_rows(xs: List[Result[Int, Msg]]) -> List[Result[Int, Msg]]\n    def host_res_mixed_rows(xs: List[Result[Msg, Small]]) -> List[Result[Msg, Small]]\n\nexport \"C\" def opt_rows_echo(xs: List[Option[Msg]]) -> List[Option[Msg]]:\n    return xs\n\nexport \"C\" def opt_rows_make() -> List[Option[Msg]]:\n    none: Option[Msg] = None\n    return [Some(Msg.Text(\"a\" + \"b\")), none]\n\nexport \"C\" def res_rows_echo(xs: List[Result[Msg, Int]]) -> List[Result[Msg, Int]]:\n    return xs\n\nexport \"C\" def res_rows_make() -> List[Result[Msg, Int]]:\n    return [Ok(Msg.Text(\"c\")), Err(5)]\n\nexport \"C\" def res_rev_rows_echo(xs: List[Result[Int, Msg]]) -> List[Result[Int, Msg]]:\n    return xs\n\nexport \"C\" def res_mixed_rows_echo(xs: List[Result[Msg, Small]]) -> List[Result[Msg, Small]]:\n    return xs\n\nexport \"C\" def opt_rows_opt_make(flag: Bool) -> Option[List[Option[Msg]]]:\n    if not flag:\n        none: Option[List[Option[Msg]]] = None\n        return none\n    none_row: Option[Msg] = None\n    return Some([Some(Msg.Text(\"d\")), none_row])\n\ndef main():\n    xs: List[Option[Msg]] = [Some(Msg.Text(\"a\" + \"b\")), None]\n    ys: List[Option[Msg]] = host_opt_rows(xs)\n    print(len(ys))\n    rs: List[Result[Msg, Int]] = [Ok(Msg.Blank), Err(6)]\n    out: List[Result[Msg, Int]] = host_res_rows(rs)\n    print(len(out))\n    rev: List[Result[Int, Msg]] = [Ok(1), Err(Msg.Text(\"e\" + \"r\"))]\n    rev_out: List[Result[Int, Msg]] = host_res_rev_rows(rev)\n    print(len(rev_out))\n    mixed: List[Result[Msg, Small]] = [Ok(Msg.Count(2)), Err(Small.Two(True))]\n    mixed_out: List[Result[Msg, Small]] = host_res_mixed_rows(mixed)\n    print(len(mixed_out))\n",
            "test.octo",
        )
        .expect("compile affine user enum option/result rows C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionEnum_Msg = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum_Msg_Int = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum_Int_Msg = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultEnum_Msg_Small = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.COptionList = type { i64, %T.CList }"));
        assert!(library.contains("%T.L_O_E_Msg = type"));
        assert!(library.contains("%T.L_R_E_Msg_Int = type"));
        assert!(library.contains("%T.O_E_Msg = type"));
        for elem in [
            "%T.COptionEnum_Msg",
            "%T.CResultEnum_Msg_Int",
            "%T.O_E_Msg",
            "%T.R_E_Msg_Int",
        ] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array GEP for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_opt_rows(%T.CList)"));
        assert!(library.contains("call %T.CList @host_opt_rows(%T.CList"));
        assert!(library.contains("declare %T.CList @host_res_rows(%T.CList)"));
        assert!(library.contains("declare %T.CList @host_res_rev_rows(%T.CList)"));
        assert!(library.contains("define %T.CList @opt_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @opt_rows_make()"));
        assert!(library.contains("define %T.CList @res_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @res_rows_make()"));
        assert!(library.contains("define %T.CList @res_rev_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("define %T.CList @res_mixed_rows_echo(%T.CList %arg0)"));
        assert!(library.contains(
            "define void @opt_rows_opt_make(ptr sret(%T.COptionList) align 8 %sret, i1 zeroext %arg0)"
        ));
        assert!(library.contains("call ptr @octo_str_clone"));
        let executable = emit(&program);
        assert!(executable.contains("%T.COptionEnum_Msg = type { i64, i64, i64, i64 }"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("define %T.CList @opt_rows_echo(%T.CList %arg0)"));
        assert!(wasm_library.contains("define %T.CList @res_rows_make()"));
        assert!(wasm_library.contains("declare %T.CList @host_opt_rows(%T.CList)"));
    }

    #[test]
    fn emits_c_abi_lists_with_affine_enum_element_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opts(xs: List[Option[Str]]) -> List[Option[Str]]:\n    return xs\n\nexport \"C\" def echo_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]:\n    return xs\n\nextern \"C\":\n    def host_opts(xs: List[Option[Str]]) -> List[Option[Str]]\n    def host_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]\n\ndef main():\n    xs: List[Option[Str]] = [Some(\"a\" + \"b\"), None]\n    out: List[Option[Str]] = host_opts(xs)\n    print(len(out))\n    rs: List[Result[Str, Str]] = [Ok(\"k\"), Err(\"e\")]\n    ro: List[Result[Str, Str]] = host_res(rs)\n    print(len(ro))\n",
            "test.octo",
        )
        .expect("compile affine-enum list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.CResultStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.O_Str = type"));
        assert!(library.contains("%T.R_Str_Str = type"));
        for elem in ["%T.COptionStr", "%T.O_Str", "%T.CResultStr", "%T.R_Str_Str"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing list element array allocation for {elem}"
            );
        }
        let executable = emit_library(&program);
        assert!(executable.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(executable.contains("%T.CResultStr = type { i64, %T.CStr }"));
        for symbol in ["host_opts", "host_res"] {
            assert!(
                library.contains(&format!("declare %T.CList @{symbol}(%T.CList)")),
                "missing extern declaration for {symbol}"
            );
        }
        assert!(library.contains("call %T.CList @host_opts(%T.CList"));
        assert!(library.contains("call %T.CList @host_res(%T.CList"));
    }

    #[test]
    fn emits_c_abi_option_lists_of_affine_enum_elements() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt_opts(x: Option[List[Option[Str]]]) -> Option[List[Option[Str]]]:\n    return x\n\nexport \"C\" def echo_opt_res(x: Option[List[Result[Str, Str]]]) -> Option[List[Result[Str, Str]]]:\n    return x\n\nextern \"C\":\n    def host_opt_opts(x: Option[List[Option[Str]]]) -> Option[List[Option[Str]]]\n    def host_opt_res(x: Option[List[Result[Str, Str]]]) -> Option[List[Result[Str, Str]]]\n\ndef main():\n    xs: List[Option[Str]] = [Some(\"a\" + \"b\"), None]\n    x: Option[List[Option[Str]]] = Some(xs)\n    y: Option[List[Option[Str]]] = host_opt_opts(x)\n    match y:\n        case Some(rows):\n            print(len(rows))\n        case None:\n            print(-1)\n    rs: List[Result[Str, Str]] = [Ok(\"k\"), Err(\"e\")]\n    r: Option[List[Result[Str, Str]]] = Some(rs)\n    o: Option[List[Result[Str, Str]]] = host_opt_res(r)\n    match o:\n        case Some(rows):\n            print(len(rows))\n        case None:\n            print(-1)\n",
            "test.octo",
        )
        .expect("compile option-list affine-enum C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionList = type { i64, %T.CList }"));
        assert!(library.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.CResultStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.O_Str = type"));
        assert!(library.contains("%T.R_Str_Str = type"));
        for elem in ["%T.COptionStr", "%T.CResultStr", "%T.O_Str", "%T.R_Str_Str"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing option-list element allocation for {elem}"
            );
        }
        for symbol in ["host_opt_opts", "host_opt_res"] {
            assert!(library.contains(symbol), "missing extern symbol {symbol}");
        }
    }

    #[test]
    fn emits_c_abi_nested_lists_with_affine_enum_elements() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_nested_opts(xs: List[List[Option[Str]]]) -> List[List[Option[Str]]]:\n    return xs\n\nexport \"C\" def echo_nested_res(xs: List[List[Result[Str, Str]]]) -> List[List[Result[Str, Str]]]:\n    return xs\n\nexport \"C\" def echo_opt_deep(x: Option[List[List[Option[Str]]]]) -> Option[List[List[Option[Str]]]]:\n    return x\n\nextern \"C\":\n    def host_nested_opts(xs: List[List[Option[Str]]]) -> List[List[Option[Str]]]\n    def host_opt_deep(x: Option[List[List[Option[Str]]]]) -> Option[List[List[Option[Str]]]]\n\ndef main():\n    grid: List[List[Option[Str]]] = [[Some(\"a\" + \"b\"), None]]\n    g2: List[List[Option[Str]]] = host_nested_opts(grid)\n    print(len(g2))\n    opt: Option[List[List[Option[Str]]]] = Some([[Some(\"p\" + \"q\")]])\n    o2: Option[List[List[Option[Str]]]] = host_opt_deep(opt)\n    match o2:\n        case Some(rows):\n            print(len(rows))\n        case None:\n            print(-1)\n",
            "test.octo",
        )
        .expect("compile nested affine-enum list C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.CResultStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.COptionList = type { i64, %T.CList }"));
        assert!(library.contains("%T.O_Str = type"));
        assert!(library.contains("%T.R_Str_Str = type"));
        assert!(library.contains("%T.L_O_Str = type"));
        assert!(library.contains("%T.L_L_O_Str = type"));
        assert!(library.contains("%T.L_R_Str_Str = type"));
        for elem in ["%T.COptionStr", "%T.CResultStr", "%T.O_Str", "%T.R_Str_Str"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing nested element allocation for {elem}"
            );
        }
        for symbol in ["host_nested_opts", "host_opt_deep"] {
            assert!(library.contains(symbol), "missing extern symbol {symbol}");
        }
    }

    #[test]
    fn emits_c_abi_lists_of_option_lists() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_rows(xs: List[Option[List[Int]]]) -> List[Option[List[Int]]]:\n    return xs\n\nexport \"C\" def make_rows() -> List[Option[List[Str]]]:\n    rows: List[Option[List[Str]]] = [Some([\"a\" + \"b\"]), None]\n    return rows\n\nextern \"C\":\n    def host_rows(xs: List[Option[List[Int]]]) -> List[Option[List[Int]]]\n\ndef main():\n    xs: List[Option[List[Int]]] = [Some([1])]\n    ys: List[Option[List[Int]]] = host_rows(xs)\n    print(len(ys))\n",
            "test.octo",
        )
        .expect("compile option-list element C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionList = type { i64, %T.CList }"));
        assert!(library.contains("%T.O_L_Int = type"));
        assert!(library.contains("%T.O_L_Str = type"));
        assert!(library.contains("%T.L_O_L_Int = type"));
        assert!(library.contains("%T.L_O_L_Str = type"));
        assert!(library.contains("%T.CList = type { ptr, i64 }"));
        for elem in ["%T.COptionList", "%T.O_L_Int", "%T.O_L_Str"] {
            assert!(
                library
                    .lines()
                    .any(|line| line.contains(&format!("getelementptr {elem}, ptr null"))),
                "missing option-list element array allocation for {elem}"
            );
        }
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains("call %T.CList @host_rows(%T.CList"));
    }

    #[test]
    fn emits_c_abi_nested_scalar_options() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt2(x: Option[Option[Int]]) -> Option[Option[Int]]:\n    return x\n\nexport \"C\" def echo_flag2(x: Option[Option[Bool]]) -> Option[Option[Bool]]:\n    return x\n\nextern \"C\":\n    def host_opt2(x: Option[Option[Int]]) -> Option[Option[Int]]\n\ndef main():\n    v: Option[Option[Int]] = Some(Some(1))\n    w: Option[Option[Int]] = host_opt2(v)\n    match w:\n        case Some(inner):\n            match inner:\n                case Some(x):\n                    print(x)\n                case None:\n                    print(0)\n        case None:\n            print(-1)\n",
            "test.octo",
        )
        .expect("compile nested scalar option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COption = type { i64, i64 }"));
        assert!(library.contains("%T.COptionOption = type { i64, %T.COption }"));
        assert!(library.contains("%T.O_O_Int = type"));
        assert!(library.contains("%T.O_O_Bool = type"));
        assert!(library.contains("sret(%T.COptionOption)"));
        assert!(library.contains("byval(%T.COptionOption)"));
        assert!(library.contains("@host_opt2("));
        assert!(library.contains("call void @host_opt2"));
        let scalar_only = crate::compile_to_mir(
            "export \"C\" def echo_opt(x: Option[Int]) -> Option[Int]:\n    return x\n",
            "scalar.octo",
        )
        .expect("compile scalar option fixture");
        let scalar_ir = emit_library(&scalar_only);
        assert!(scalar_ir.contains("%T.COption = type { i64, i64 }"));
        assert!(!scalar_ir.contains("%T.COptionOption"));
    }

    #[test]
    fn emits_c_abi_lists_of_nested_scalar_options() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt2_rows(xs: List[Option[Option[Int]]]) -> List[Option[Option[Int]]]:\n    return xs\n\nexport \"C\" def echo_opt2_flags(xs: List[Option[Option[Bool]]]) -> List[Option[Option[Bool]]]:\n    return xs\n\nextern \"C\":\n    def host_opt2_flags(xs: List[Option[Option[Bool]]]) -> List[Option[Option[Bool]]]\n\ndef main():\n    xs: List[Option[Option[Int]]] = [Some(Some(1)), Some(None), None]\n    print(len(xs))\n    flags: List[Option[Option[Bool]]] = host_opt2_flags([Some(Some(True)), None])\n    print(len(flags))\n",
            "test.octo",
        )
        .expect("compile nested scalar option list fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionOption = type { i64, %T.COption }"));
        assert!(library.contains("%T.O_O_Int = type"));
        assert!(library.contains("%T.O_O_Bool = type"));
        assert!(library.contains("@host_opt2_flags("));
        assert!(library.contains("call %T.CList @host_opt2_flags("));
        assert!(library.contains("store %T.COptionOption"));
        assert!(library.contains("load %T.O_O_Int"));
    }

    #[test]
    fn emits_c_abi_triple_nested_scalar_options() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt3(x: Option[Option[Option[Int]]]) -> Option[Option[Option[Int]]]:\n    return x\n\nexport \"C\" def echo_opt3_rows(xs: List[Option[Option[Option[Int]]]]) -> List[Option[Option[Option[Int]]]]:\n    return xs\n\nextern \"C\":\n    def host_opt3(x: Option[Option[Option[Int]]]) -> Option[Option[Option[Int]]]\n    def host_opt3_flags(xs: List[Option[Option[Option[Bool]]]]) -> List[Option[Option[Option[Bool]]]]\n\ndef main():\n    v: Option[Option[Option[Int]]] = Some(Some(Some(1)))\n    w: Option[Option[Option[Int]]] = host_opt3(v)\n    print(0)\n    xs: List[Option[Option[Option[Int]]]] = [Some(Some(Some(1))), None]\n    print(len(xs))\n    flags: List[Option[Option[Option[Bool]]]] = host_opt3_flags([Some(Some(Some(True))), None])\n    print(len(flags))\n",
            "test.octo",
        )
        .expect("compile triple nested scalar option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COption = type { i64, i64 }"));
        assert!(library.contains("%T.COptionOption = type { i64, %T.COption }"));
        assert!(library.contains("%T.COptionOptionOption = type { i64, %T.COptionOption }"));
        assert!(library.contains("%T.O_O_O_Int = type"));
        assert!(library.contains("%T.O_O_O_Bool = type"));
        assert!(library.contains("sret(%T.COptionOptionOption)"));
        assert!(library.contains("byval(%T.COptionOptionOption)"));
        assert!(library.contains("store %T.COptionOptionOption"));
        assert!(library.contains("load %T.O_O_O_Int"));
        assert!(library.contains("@host_opt3("));
        assert!(library.contains("call %T.CList @host_opt3_flags("));
        let scalar_only = crate::compile_to_mir(
            "export \"C\" def echo_opt2(x: Option[Option[Int]]) -> Option[Option[Int]]:\n    return x\n",
            "opt2.octo",
        )
        .expect("compile depth2 option fixture");
        let opt2_ir = emit_library(&scalar_only);
        assert!(opt2_ir.contains("%T.COptionOption = type { i64, %T.COption }"));
        assert!(!opt2_ir.contains("%T.COptionOptionOption"));
    }

    #[test]
    fn emits_c_abi_depth_four_nested_scalar_options() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt4(x: Option[Option[Option[Option[Int]]]]) -> Option[Option[Option[Option[Int]]]]:\n    return x\n\nexport \"C\" def echo_opt4_rows(xs: List[Option[Option[Option[Option[Int]]]]]) -> List[Option[Option[Option[Option[Int]]]]]:\n    return xs\n\nextern \"C\":\n    def host_opt4(x: Option[Option[Option[Option[Int]]]]) -> Option[Option[Option[Option[Int]]]]\n    def host_opt4_flags(xs: List[Option[Option[Option[Option[Bool]]]]]) -> List[Option[Option[Option[Option[Bool]]]]]\n\ndef main():\n    v: Option[Option[Option[Option[Int]]]] = Some(Some(Some(Some(1))))\n    w: Option[Option[Option[Option[Int]]]] = host_opt4(v)\n    print(0)\n    xs: List[Option[Option[Option[Option[Int]]]]] = [Some(Some(Some(Some(1)))), None]\n    print(len(xs))\n    flags: List[Option[Option[Option[Option[Bool]]]]] = host_opt4_flags([Some(Some(Some(Some(True)))), None])\n    print(len(flags))\n",
            "test.octo",
        )
        .expect("compile depth four nested scalar option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionOptionOption = type { i64, %T.COptionOption }"));
        assert!(
            library.contains("%T.COptionOptionOptionOption = type { i64, %T.COptionOptionOption }")
        );
        assert!(library.contains("%T.O_O_O_O_Int = type"));
        assert!(library.contains("%T.O_O_O_O_Bool = type"));
        assert!(library.contains("sret(%T.COptionOptionOptionOption)"));
        assert!(library.contains("byval(%T.COptionOptionOptionOption)"));
        assert!(library.contains("store %T.COptionOptionOptionOption"));
        assert!(library.contains("load %T.O_O_O_O_Int"));
        assert!(library.contains("@host_opt4("));
        assert!(library.contains("call %T.CList @host_opt4_flags("));
        let depth3_only = crate::compile_to_mir(
            "export \"C\" def echo_opt3(x: Option[Option[Option[Int]]]) -> Option[Option[Option[Int]]]:\n    return x\n",
            "opt3.octo",
        )
        .expect("compile depth3 option fixture");
        let opt3_ir = emit_library(&depth3_only);
        assert!(opt3_ir.contains("%T.COptionOptionOption = type { i64, %T.COptionOption }"));
        assert!(!opt3_ir.contains("%T.COptionOptionOptionOption"));
    }

    #[test]
    fn emits_c_abi_depth_five_nested_scalar_options() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt5(x: Option[Option[Option[Option[Option[Int]]]]]) -> Option[Option[Option[Option[Option[Int]]]]]:\n    return x\n\nexport \"C\" def echo_opt5_rows(xs: List[Option[Option[Option[Option[Option[Int]]]]]]) -> List[Option[Option[Option[Option[Option[Int]]]]]]:\n    return xs\n\nextern \"C\":\n    def host_opt5(x: Option[Option[Option[Option[Option[Int]]]]]) -> Option[Option[Option[Option[Option[Int]]]]]\n\ndef main():\n    v: Option[Option[Option[Option[Option[Int]]]]] = Some(Some(Some(Some(Some(1)))))\n    w: Option[Option[Option[Option[Option[Int]]]]] = host_opt5(v)\n    print(0)\n    xs: List[Option[Option[Option[Option[Option[Int]]]]]] = [Some(Some(Some(Some(Some(1))))), None]\n    print(len(xs))\n",
            "test.octo",
        )
        .expect("compile depth five nested scalar option C ABI fixture");
        let library = emit_library(&program);
        assert!(
            library.contains("%T.COptionOptionOptionOption = type { i64, %T.COptionOptionOption }")
        );
        assert!(library.contains(
            "%T.COptionOptionOptionOptionOption = type { i64, %T.COptionOptionOptionOption }"
        ));
        assert!(library.contains("%T.O_O_O_O_O_Int = type"));
        assert!(library.contains("sret(%T.COptionOptionOptionOptionOption)"));
        assert!(library.contains("byval(%T.COptionOptionOptionOptionOption)"));
        assert!(library.contains("store %T.COptionOptionOptionOptionOption"));
        assert!(library.contains("@host_opt5("));
        assert!(library.contains("call void @host_opt5("));
    }

    #[test]
    fn emits_match_scrutinee_and_borrow_view_drop_flags_without_ownership() {
        let program = crate::compile_to_mir(
            "struct S:\n    name: Str\n\ndef main():\n    for i in 0..2:\n        o: Option[Str] = Some(\"x\" + \"y\")\n        match o.clone():\n            case Some(s):\n                print(len(s))\n            case None:\n                print(0)\n        s = S(\"a\" + \"b\")\n        print(len(s.name))\n",
            "test.octo",
        )
        .expect("compile affine match/view fixture");
        let ir = emit(&program);
        let lines: Vec<&str> = ir.lines().collect();

        let mut match_cleared = false;
        for i in 0..lines.len().saturating_sub(2) {
            if !lines[i].starts_with("  %t") || !lines[i].contains(" = load %T.O_Str, ptr %l") {
                continue;
            }
            let local = lines[i].rsplit("ptr %l").next().expect("local id");
            if lines[i + 1] == format!("  store i1 false, ptr %d{local}")
                && lines[i + 2].contains("extractvalue %T.O_Str")
                && lines[i + 2].ends_with(", 0")
            {
                match_cleared = true;
            }
        }
        assert!(
            match_cleared,
            "match scrutinee drop flag must clear before tag dispatch"
        );

        let mut view_flag = None;
        for i in 1..lines.len().saturating_sub(1) {
            if !lines[i - 1].contains("extractvalue %T.S_S")
                || !lines[i].starts_with("  store %T.Str %t")
            {
                continue;
            }
            let Some((_, local)) = lines[i].rsplit_once("ptr %l") else {
                continue;
            };
            let local = local.trim();
            if lines[i + 1] == format!("  store i1 false, ptr %d{local}") {
                view_flag = Some(format!("%d{local}"));
            }
        }
        let view_flag = view_flag.expect("borrow view temp is assigned from a field read");
        assert!(
            !lines
                .iter()
                .any(|line| line.contains(&format!("load i1, ptr {view_flag}"))),
            "borrow view temp must never acquire drop ownership"
        );
    }

    #[test]
    fn emits_c_abi_mixed_result_option_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt_mix(x: Option[Result[Int, Str]]) -> Option[Result[Int, Str]]:\n    return x\n\nexport \"C\" def echo_opt_mix_rows(xs: List[Option[Result[Str, Bool]]]) -> List[Option[Result[Str, Bool]]]:\n    return xs\n\nextern \"C\":\n    def host_opt_mix(x: Option[Result[Int, Str]]) -> Option[Result[Int, Str]]\n\ndef main():\n    v: Option[Result[Int, Str]] = Some(Ok(1))\n    w: Option[Result[Int, Str]] = host_opt_mix(v)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile mixed result option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CResultMixed = type { i64, i64, i64 }"));
        assert!(library.contains("%T.COptionMixedResult = type { i64, %T.CResultMixed }"));
        assert!(library.contains("sret(%T.COptionMixedResult)"));
        assert!(library.contains("byval(%T.COptionMixedResult)"));
        assert!(library.contains("@host_opt_mix("));
        assert!(library.contains("call void @host_opt_mix"));
        assert!(library.contains("store %T.COptionMixedResult"));
    }

    #[test]
    fn emits_c_abi_nested_str_option_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt_opt_str(x: Option[Option[Str]]) -> Option[Option[Str]]:\n    return x\n\nexport \"C\" def echo_opt_opt_str_rows(xs: List[Option[Option[Str]]]) -> List[Option[Option[Str]]]:\n    return xs\n\nextern \"C\":\n    def host_opt_opt_str(x: Option[Option[Str]]) -> Option[Option[Str]]\n\ndef main():\n    v: Option[Option[Str]] = Some(Some(\"a\" + \"b\"))\n    w: Option[Option[Str]] = host_opt_opt_str(v)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile nested str option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.COptionOptionStr = type { i64, %T.COptionStr }"));
        assert!(library.contains("sret(%T.COptionOptionStr)"));
        assert!(library.contains("byval(%T.COptionOptionStr)"));
        assert!(library.contains("@host_opt_opt_str("));
        assert!(library.contains("call void @host_opt_opt_str"));
        assert!(library.contains("store %T.COptionOptionStr"));
    }

    #[test]
    fn emits_c_abi_depth3_str_option_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt3(x: Option[Option[Option[Str]]]) -> Option[Option[Option[Str]]]:\n    return x\n\nexport \"C\" def echo_opt3_rows(xs: List[Option[Option[Option[Str]]]]) -> List[Option[Option[Option[Str]]]]:\n    return xs\n\nextern \"C\":\n    def host_opt3(x: Option[Option[Option[Str]]]) -> Option[Option[Option[Str]]]\n\ndef main():\n    v: Option[Option[Option[Str]]] = Some(Some(Some(\"a\" + \"b\")))\n    w: Option[Option[Option[Str]]] = host_opt3(v)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile depth-3 str option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionOptionOptionStr = type { i64, %T.COptionOptionStr }"));
        assert!(library.contains("sret(%T.COptionOptionOptionStr)"));
        assert!(library.contains("byval(%T.COptionOptionOptionStr)"));
        assert!(library.contains("@host_opt3("));
        assert!(library.contains("call void @host_opt3"));
        assert!(library.contains("store %T.COptionOptionOptionStr"));
    }

    #[test]
    fn emits_c_abi_depth4_str_option_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt4(x: Option[Option[Option[Option[Str]]]]) -> Option[Option[Option[Option[Str]]]]:\n    return x\n\nexport \"C\" def echo_opt4_rows(xs: List[Option[Option[Option[Option[Str]]]]]) -> List[Option[Option[Option[Option[Str]]]]]:\n    return xs\n\nextern \"C\":\n    def host_opt4(x: Option[Option[Option[Option[Str]]]]) -> Option[Option[Option[Option[Str]]]]\n\ndef main():\n    v: Option[Option[Option[Option[Str]]]] = Some(Some(Some(Some(\"a\" + \"b\"))))\n    w: Option[Option[Option[Option[Str]]]] = host_opt4(v)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile depth-4 str option C ABI fixture");
        let library = emit_library(&program);
        assert!(
            library.contains(
                "%T.COptionOptionOptionOptionStr = type { i64, %T.COptionOptionOptionStr }"
            )
        );
        assert!(library.contains("sret(%T.COptionOptionOptionOptionStr)"));
        assert!(library.contains("byval(%T.COptionOptionOptionOptionStr)"));
        assert!(library.contains("@host_opt4("));
        assert!(library.contains("call void @host_opt4"));
        assert!(library.contains("store %T.COptionOptionOptionOptionStr"));
    }

    #[test]
    fn emits_c_abi_deep_str_option_values_and_rows() {
        let ty5 = format!("{}Str{}", "Option[".repeat(5), "]".repeat(5));
        let ty63 = format!("{}Str{}", "Option[".repeat(63), "]".repeat(63));
        let source = format!(
            "export \"C\" def echo_opt5(x: {ty5}) -> {ty5}:\n    return x\n\nexport \"C\" def echo_opt5_rows(xs: List[{ty5}]) -> List[{ty5}]:\n    return xs\n\nextern \"C\":\n    def host_opt63(x: {ty63}) -> {ty63}\n\ndef main():\n    v: {ty5} = Some(Some(Some(Some(Some(\"a\" + \"b\")))))\n    print(0)\n"
        );
        let program = crate::compile_to_mir(&source, "test.octo")
            .expect("compile deep str option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains(
            "%T.COptionOptionOptionOptionOptionStr = type { i64, %T.COptionOptionOptionOptionStr }"
        ));
        assert!(library.contains("sret(%T.COptionOptionOptionOptionOptionStr)"));
        assert!(library.contains("cabi_optoptoptoptoptstr_some"));
        assert!(library.contains("octo_optoptoptoptoptstr_some"));
        let name63 = format!("%T.COption{}Str", "Option".repeat(62));
        let prev63 = format!("%T.COption{}Str", "Option".repeat(61));
        assert!(library.contains(&format!("{name63} = type {{ i64, {prev63} }}")));
        let decl_line = library
            .lines()
            .find(|line| line.contains("declare") && line.contains("@host_opt63"))
            .expect("host_opt63 declaration");
        assert!(decl_line.contains("sret"));
        assert!(decl_line.contains(&format!("byval({name63})")));
    }

    #[test]
    fn emits_c_abi_str_result_option_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt_str_res(x: Option[Result[Str, Str]]) -> Option[Result[Str, Str]]:\n    return x\n\nexport \"C\" def echo_opt_str_res_rows(xs: List[Option[Result[Str, Str]]]) -> List[Option[Result[Str, Str]]]:\n    return xs\n\nextern \"C\":\n    def host_opt_str_res(x: Option[Result[Str, Str]]) -> Option[Result[Str, Str]]\n\ndef main():\n    v: Option[Result[Str, Str]] = Some(Ok(\"a\" + \"b\"))\n    w: Option[Result[Str, Str]] = host_opt_str_res(v)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile str result option C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CResultStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.COptionStrResult = type { i64, %T.CResultStr }"));
        assert!(library.contains("sret(%T.COptionStrResult)"));
        assert!(library.contains("byval(%T.COptionStrResult)"));
        assert!(library.contains("@host_opt_str_res("));
        assert!(library.contains("call void @host_opt_str_res"));
        assert!(library.contains("store %T.COptionStrResult"));
    }

    #[test]
    fn emits_c_abi_option_str_result_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt_str_res(x: Result[Option[Str], Option[Str]]) -> Result[Option[Str], Option[Str]]:\n    return x\n\nexport \"C\" def echo_opt_str_res_rows(xs: List[Result[Option[Str], Option[Str]]]) -> List[Result[Option[Str], Option[Str]]]:\n    return xs\n\nextern \"C\":\n    def host_opt_str_res(x: Result[Option[Str], Option[Str]]) -> Result[Option[Str], Option[Str]]\n\ndef main():\n    v: Result[Option[Str], Option[Str]] = Ok(Some(\"a\" + \"b\"))\n    w: Result[Option[Str], Option[Str]] = host_opt_str_res(v)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile option str result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.CResultOptionStr = type { i64, %T.COptionStr }"));
        assert!(library.contains("sret(%T.CResultOptionStr)"));
        assert!(library.contains("byval(%T.CResultOptionStr)"));
        assert!(library.contains("@host_opt_str_res("));
        assert!(library.contains("call void @host_opt_str_res"));
        assert!(library.contains("store %T.CResultOptionStr"));
    }

    #[test]
    fn emits_c_abi_asymmetric_option_str_result_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_ok_plain(x: Result[Option[Str], Str]) -> Result[Option[Str], Str]:\n    return x\n\nexport \"C\" def echo_plain_err(x: Result[Str, Option[Str]]) -> Result[Str, Option[Str]]:\n    return x\n\nexport \"C\" def echo_ok_plain_rows(xs: List[Result[Option[Str], Str]]) -> List[Result[Option[Str], Str]]:\n    return xs\n\nexport \"C\" def echo_plain_err_rows(xs: List[Result[Str, Option[Str]]]) -> List[Result[Str, Option[Str]]]:\n    return xs\n\nextern \"C\":\n    def host_ok_plain(x: Result[Option[Str], Str]) -> Result[Option[Str], Str]\n    def host_plain_err(x: Result[Str, Option[Str]]) -> Result[Str, Option[Str]]\n\ndef main():\n    v: Result[Option[Str], Str] = Ok(Some(\"a\" + \"b\"))\n    w: Result[Option[Str], Str] = host_ok_plain(v)\n    p: Result[Str, Option[Str]] = Err(Some(\"c\" + \"d\"))\n    q: Result[Str, Option[Str]] = host_plain_err(p)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile asymmetric option str result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.CResultOptionStr = type { i64, %T.COptionStr }"));
        assert!(library.contains("sret(%T.CResultOptionStr)"));
        assert!(library.contains("byval(%T.CResultOptionStr)"));
        assert!(library.contains("@host_ok_plain("));
        assert!(library.contains("@host_plain_err("));
        assert!(library.contains("call void @host_ok_plain"));
        assert!(library.contains("call void @host_plain_err"));
        assert!(library.contains("store %T.CResultOptionStr"));
        assert!(library.contains("octo_str_clone"));
    }

    #[test]
    fn emits_c_abi_option_option_str_result_values_and_rows() {
        let program = crate::compile_to_mir(
            "export \"C\" def echo_opt_ok_plain(x: Option[Result[Option[Str], Str]]) -> Option[Result[Option[Str], Str]]:\n    return x\n\nexport \"C\" def echo_opt_plain_err(x: Option[Result[Str, Option[Str]]]) -> Option[Result[Str, Option[Str]]]:\n    return x\n\nexport \"C\" def echo_opt_ok_plain_rows(xs: List[Option[Result[Option[Str], Str]]]) -> List[Option[Result[Option[Str], Str]]]:\n    return xs\n\nexport \"C\" def echo_opt_plain_err_rows(xs: List[Option[Result[Str, Option[Str]]]]) -> List[Option[Result[Str, Option[Str]]]]:\n    return xs\n\nextern \"C\":\n    def host_opt_ok_plain(x: Option[Result[Option[Str], Str]]) -> Option[Result[Option[Str], Str]]\n    def host_opt_plain_err(x: Option[Result[Str, Option[Str]]]) -> Option[Result[Str, Option[Str]]]\n\ndef main():\n    v: Option[Result[Option[Str], Str]] = Some(Ok(Some(\"a\" + \"b\")))\n    w: Option[Result[Option[Str], Str]] = host_opt_ok_plain(v)\n    p: Option[Result[Str, Option[Str]]] = Some(Err(Some(\"c\" + \"d\")))\n    q: Option[Result[Str, Option[Str]]] = host_opt_plain_err(p)\n    print(0)\n",
            "test.octo",
        )
        .expect("compile option option-str result C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.COptionStr = type { i64, %T.CStr }"));
        assert!(library.contains("%T.CResultOptionStr = type { i64, %T.COptionStr }"));
        assert!(library.contains("%T.COptionOptionStrResult = type { i64, %T.CResultOptionStr }"));
        assert!(library.contains("sret(%T.COptionOptionStrResult)"));
        assert!(library.contains("byval(%T.COptionOptionStrResult)"));
        assert!(library.contains("@host_opt_ok_plain("));
        assert!(library.contains("@host_opt_plain_err("));
        assert!(library.contains("call void @host_opt_ok_plain"));
        assert!(library.contains("call void @host_opt_plain_err"));
        assert!(library.contains("store %T.COptionOptionStrResult"));
        assert!(library.contains("cabi_optoptstrres_some"));
        assert!(library.contains("octo_optoptstrres_some"));
        assert!(library.contains("octo_str_clone"));
    }
    #[test]
    fn places_c_abi_stack_arguments_and_byval_aggregates() {
        let program = crate::compile_to_mir(
            "export \"C\" def stack_str(a: Int, b: Int, c: Int, d: Int, e: Int, s: Str, f: Int) -> Int:\n    return len(s)\n\nexport \"C\" def reg_str(s: Str) -> Int:\n    return len(s)\n\nexport \"C\" def stack_ints(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int, h: Int) -> Int:\n    return a + h\n\nextern \"C\":\n    def host_mix(a: Int, b: Int, c: Int, d: Int, e: Int, s: Str, f: Int) -> Int\n\ndef main():\n    print(host_mix(1, 2, 3, 4, 5, \"abc\", 6))\n",
            "test.octo",
        )
        .expect("compile SysV stack C ABI fixture");
        let library = emit_library(&program);
        // Five GP slots leave room for one scalar but not the two-slot `Str`,
        // so the aggregate spills to the stack as a `byval` copy.
        assert!(library.contains(
            "define i64 @stack_str(i64 %arg0, i64 %arg1, i64 %arg2, i64 %arg3, i64 %arg4, ptr byval(%T.CStr) align 8 %arg5, i64 %arg6)"
        ));
        assert!(library.contains("define i64 @reg_str(%T.CStr %arg0)"));
        assert!(library.contains("load %T.CStr, ptr %arg5"));
        // Scalars beyond the sixth register stay plain i64 stack arguments.
        assert!(library.contains(
            "define i64 @stack_ints(i64 %arg0, i64 %arg1, i64 %arg2, i64 %arg3, i64 %arg4, i64 %arg5, i64 %arg6, i64 %arg7)"
        ));
        // Extern calls use the same placement: declaration and call-site
        // `byval` temp slot.
        assert!(library.contains(
            "declare i64 @host_mix(i64, i64, i64, i64, i64, ptr byval(%T.CStr) align 8, i64)"
        ));
        assert!(library.contains("call i64 @host_mix("));
        assert!(library.contains("ptr byval(%T.CStr) align 8 %cabi0"));
    }

    #[test]
    fn emits_c_abi_nested_scalar_affine_tuple_fields() {
        let program = crate::compile_to_mir(
            r#"struct Inner:
    a: Int
    b: Bool

extern "C":
    def host_nest(x: (Inner, Str)) -> (Inner, Str)
    def host_big(x: (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)) -> (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)
    def host_opt(x: Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]) -> Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]
    def host_res(x: Result[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool), (Inner, Str)]) -> Result[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool), (Inner, Str)]
    def host_rows(xs: List[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]) -> List[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]

export "C" def nest_echo(x: (Inner, Str)) -> (Inner, Str):
    return x

export "C" def big_echo(x: (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)) -> (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool):
    return x

export "C" def big_make() -> (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool):
    return (1, Inner(2, True), (3, False), [True, False], "a" + "b", True)

export "C" def big_desc(x: (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)) -> Int:
    t: Int = x.0 + x.1.a + x.2.0 + len(x.4)
    if x.1.b:
        t += 1
    if x.3[0]:
        t += 2
    if x.5:
        t += 3
    return t

export "C" def opt_echo(x: Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]) -> Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]:
    return x

export "C" def res_echo(x: Result[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool), (Inner, Str)]) -> Result[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool), (Inner, Str)]:
    return x

export "C" def rows_echo(xs: List[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]) -> List[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)]:
    return xs

def main():
    nn: (Inner, Str) = host_nest((Inner(2, True), "n" + "l"))
    print(nn.0.a)
    y: (Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool) = host_big((1, Inner(2, True), (3, False), [True, False], "e" + "f", True))
    print(big_desc(y))
    o: Option[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)] = host_opt(Some((1, Inner(2, True), (3, False), [True, False], "g" + "h", True)))
    match o:
        case Some(v):
            print(v.0)
        case None:
            print(-1)
    rows: List[(Int, Inner, (Int, Bool), Vector[Bool, 2], Str, Bool)] = host_rows([(1, Inner(2, True), (3, False), [True, False], "i" + "j", True)])
    print(len(rows))
"#,
            "test.octo",
        )
        .expect("compile nested scalar affine tuple fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CTupleAffine4 = type { i64, i64, i64, i64 }",
            "%T.CTupleAffine10 = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionTuple_A10 = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultTuple_A10_A4 = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStruct_Inner = type { i64, i64 }",
            "%T.CTuple2 = type { i64, i64 }",
            "%T.CVector_2 = type { i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(library.contains(
            "declare void @host_nest(ptr sret(%T.CTupleAffine4) align 8, ptr byval(%T.CTupleAffine4) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_big(ptr sret(%T.CTupleAffine10) align 8, ptr byval(%T.CTupleAffine10) align 8)"
        ));
        assert!(library.contains(
            "define void @nest_echo(ptr sret(%T.CTupleAffine4) align 8 %sret, ptr byval(%T.CTupleAffine4) align 8 %arg0)"
        ));
        assert!(library.contains(
            "define void @big_echo(ptr sret(%T.CTupleAffine10) align 8 %sret, ptr byval(%T.CTupleAffine10) align 8 %arg0)"
        ));
        assert!(
            library.contains("define void @big_make(ptr sret(%T.CTupleAffine10) align 8 %sret)")
        );
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionTuple_A10)"));
        assert!(library.contains("define void @res_echo(ptr sret(%T.CResultTuple_A10_A4)"));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("%T.CStruct_Inner"));
        assert!(library.contains("%T.CTuple2"));
        assert!(library.contains("%T.CVector_2 %"));
        let executable = emit(&program);
        assert!(executable.contains(
            "%T.CTupleAffine10 = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(executable.contains("call void @host_big(ptr sret(%T.CTupleAffine10)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains(
            "%T.CTupleAffine10 = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(wasm_library.contains("\"wasm-export-name\"=\"big_echo\""));
    }

    #[test]
    fn emits_c_abi_nested_affine_tuple_struct_fields() {
        let program = crate::compile_to_mir(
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
    def host_rec(x: Rec) -> Rec
    def host_opt(x: Option[Rec]) -> Option[Rec]
    def host_res(x: Result[Deep, Rec]) -> Result[Deep, Rec]
    def host_rows(xs: List[Rec]) -> List[Rec]

export "C" def rec_echo(x: Rec) -> Rec:
    return x

export "C" def rec_make() -> Rec:
    return Rec(3, (Inner(4, True), "a" + "b"), "c" + "d")

export "C" def deep_echo(x: Deep) -> Deep:
    return x

export "C" def mix_echo(x: Mix) -> Mix:
    return x

export "C" def opt_echo(x: Option[Rec]) -> Option[Rec]:
    return x

export "C" def res_echo(x: Result[Deep, Rec]) -> Result[Deep, Rec]:
    return x

export "C" def rows_echo(xs: List[Rec]) -> List[Rec]:
    return xs

def main():
    y: Rec = host_rec(Rec(1, (Inner(2, True), "e" + "f"), "g" + "h"))
    print(y.x)
    o: Option[Rec] = host_opt(Some(Rec(1, (Inner(2, True), "i" + "j"), "k" + "l")))
    match o:
        case Some(v):
            print(v.x)
        case None:
            print(-1)
    rows: List[Rec] = host_rows([Rec(1, (Inner(2, True), "m" + "n"), "o" + "p")])
    print(len(rows))
"#,
            "test.octo",
        )
        .expect("compile nested affine tuple struct fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CStructAffine_Rec = type { i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStructAffine_Deep = type { i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStructAffine_Mix = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CTupleAffine4 = type { i64, i64, i64, i64 }",
            "%T.CTupleAffine5 = type { i64, i64, i64, i64, i64 }",
            "%T.CTupleAffine6 = type { i64, i64, i64, i64, i64, i64 }",
            "%T.COptionStruct_Rec = type { i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultStruct_Deep_Rec = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStruct_Inner = type { i64, i64 }",
            "%T.CTuple2 = type { i64, i64 }",
            "%T.CVector_2 = type { i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(library.contains(
            "declare void @host_rec(ptr sret(%T.CStructAffine_Rec) align 8, ptr byval(%T.CStructAffine_Rec) align 8)"
        ));
        assert!(library.contains(
            "define void @rec_echo(ptr sret(%T.CStructAffine_Rec) align 8 %sret, ptr byval(%T.CStructAffine_Rec) align 8 %arg0)"
        ));
        assert!(
            library.contains("define void @rec_make(ptr sret(%T.CStructAffine_Rec) align 8 %sret)")
        );
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionStruct_Rec)"));
        assert!(library.contains("define void @res_echo(ptr sret(%T.CResultStruct_Deep_Rec)"));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(
            executable
                .contains("%T.CStructAffine_Rec = type { i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(executable.contains("call void @host_rec(ptr sret(%T.CStructAffine_Rec)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library
                .contains("%T.CStructAffine_Rec = type { i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(wasm_library.contains("\"wasm-export-name\"=\"rec_echo\""));
    }

    #[test]
    fn emits_c_abi_nested_affine_tuple_enum_field_values() {
        let program = crate::compile_to_mir(
            r#"struct Inner:
    a: Int
    b: Bool

enum Ev:
    Empty
    Text(Str)
    Pair(Int, Bool, Str)
    Tup(Str, (Int, Str))
    Deep((Bool, (Inner, Str)), Str)
    Mix(Str, ((Int, Bool), (Vector[Bool, 2], Str)))

extern "C":
    def host_ev(x: Ev) -> Ev
    def host_opt(x: Option[Ev]) -> Option[Ev]
    def host_res(x: Result[Ev, Ev]) -> Result[Ev, Ev]
    def host_rows(xs: List[Ev]) -> List[Ev]

export "C" def ev_echo(x: Ev) -> Ev:
    return x

export "C" def ev_make_mix() -> Ev:
    return Ev.Mix("a" + "b", ((1, True), ([True, False], "c" + "d")))

export "C" def ev_desc(x: Ev) -> Int:
    match x:
        case Ev.Empty:
            return 0
        case Ev.Text(s):
            return len(s)
        case Ev.Pair(a, b, s):
            return a + len(s)
        case Ev.Tup(s, t):
            return len(s) + t.0 + len(t.1)
        case Ev.Deep(t, s):
            return len(s) + len(t.1.1)
        case Ev.Mix(s, t):
            return len(s) + t.0.0 + len(t.1.1)

export "C" def opt_echo(x: Option[Ev]) -> Option[Ev]:
    return x

export "C" def res_echo(x: Result[Ev, Ev]) -> Result[Ev, Ev]:
    return x

export "C" def rows_echo(xs: List[Ev]) -> List[Ev]:
    return xs

def main():
    y: Ev = host_ev(Ev.Mix("e" + "f", ((2, True), ([True, False], "g" + "h"))))
    print(ev_desc(y))
    o: Option[Ev] = host_opt(Some(Ev.Tup("i" + "j", (3, "k" + "l"))))
    match o:
        case Some(v):
            print(ev_desc(v))
        case None:
            print(-1)
    rows: List[Ev] = [Ev.Pair(1, True, "m" + "n")]
    out_rows: List[Ev] = host_rows(rows)
    print(len(out_rows))
    r: Result[Ev, Ev] = host_res(Ok(Ev.Tup("q" + "r", (4, "s" + "t"))))
    match r:
        case Ok(v):
            print(ev_desc(v))
        case Err(e):
            print(ev_desc(e))
"#,
            "test.octo",
        )
        .expect("compile nested affine tuple enum fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CEnumAffine_Ev = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_Ev = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_Ev_Ev = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CTupleAffine3 = type { i64, i64, i64 }",
            "%T.CTupleAffine5 = type { i64, i64, i64, i64, i64 }",
            "%T.CTupleAffine6 = type { i64, i64, i64, i64, i64, i64 }",
            "%T.CStruct_Inner = type { i64, i64 }",
            "%T.CVector_2 = type { i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(!library.contains("%T.CEnumAffine = type"));
        assert!(library.contains(
            "declare void @host_ev(ptr sret(%T.CEnumAffine_Ev) align 8, ptr byval(%T.CEnumAffine_Ev) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_opt(ptr sret(%T.COptionEnum_Ev) align 8, ptr byval(%T.COptionEnum_Ev) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_res(ptr sret(%T.CResultEnum_Ev_Ev) align 8, ptr byval(%T.CResultEnum_Ev_Ev) align 8)"
        ));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains(
            "define void @ev_echo(ptr sret(%T.CEnumAffine_Ev) align 8 %sret, ptr byval(%T.CEnumAffine_Ev) align 8 %arg0)"
        ));
        assert!(
            library.contains("define void @ev_make_mix(ptr sret(%T.CEnumAffine_Ev) align 8 %sret)")
        );
        assert!(library.contains("define void @opt_echo(ptr sret(%T.COptionEnum_Ev)"));
        assert!(library.contains("define void @res_echo(ptr sret(%T.CResultEnum_Ev_Ev)"));
        assert!(library.contains("define %T.CList @rows_echo(%T.CList %arg0)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("zext i1"));
        assert!(library.contains("icmp ne i64"));
        let executable = emit(&program);
        assert!(
            executable.contains(
                "%T.CEnumAffine_Ev = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
            )
        );
        assert!(executable.contains("call void @host_ev(ptr sret(%T.CEnumAffine_Ev)"));
        assert!(executable.contains("call void @host_res(ptr sret(%T.CResultEnum_Ev_Ev)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library.contains(
                "%T.CEnumAffine_Ev = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
            )
        );
        assert!(wasm_library.contains("\"wasm-export-name\"=\"ev_echo\""));
    }

    #[test]
    fn emits_c_abi_nested_affine_struct_enum_values() {
        let program = crate::compile_to_mir(
            r#"struct Small:
    a: Int
    b: Bool

struct Leaf:
    tag: Int
    name: Str
    small: Small

enum Tone:
    Silent
    Sound(Str)
    Duo(Int, Str)

struct Box:
    tone: Tone
    leaf: Leaf
    flag: Bool
    label: Str
    pair: (Int, Str)

enum Tree:
    Nil
    One(Box)
    Two(Tone, Leaf)
    Three(Str, (Bool, Str))

extern "C":
    def host_box(x: Box) -> Box
    def host_tree(x: Tree) -> Tree
    def host_opt(x: Option[Box]) -> Option[Box]
    def host_opt_tree(x: Option[Tree]) -> Option[Tree]
    def host_res(x: Result[Tree, Tree]) -> Result[Tree, Tree]
    def host_rows(xs: List[Box]) -> List[Box]

export "C" def box_echo(x: Box) -> Box:
    return x

export "C" def tree_echo(x: Tree) -> Tree:
    return x

export "C" def box_make() -> Box:
    return Box(Tone.Sound("sn"), Leaf(7, "lf", Small(3, True)), True, "bx", (9, "pr"))

export "C" def tree_make_one() -> Tree:
    return Tree.One(Box(Tone.Duo(2, "db"), Leaf(1, "r2", Small(1, False)), False, "b2", (3, "qr")))

export "C" def tree_desc(x: Tree) -> Int:
    match x:
        case Tree.Nil:
            return 0
        case Tree.One(b):
            return b.leaf.tag
        case Tree.Two(t, l):
            return l.tag
        case Tree.Three(s, p):
            return len(s) + len(p.1)

export "C" def opt_box_echo(x: Option[Box]) -> Option[Box]:
    return x

export "C" def res_tree_echo(x: Result[Tree, Tree]) -> Result[Tree, Tree]:
    return x

export "C" def box_rows_echo(xs: List[Box]) -> List[Box]:
    return xs

def main():
    b: Box = host_box(box_make())
    print(b.leaf.tag)
    t: Tree = host_tree(tree_make_one())
    print(tree_desc(t))
"#,
            "test.octo",
        )
        .expect("compile nested affine struct enum fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CStruct_Small = type { i64, i64 }",
            "%T.CStructAffine_Leaf = type { i64, i64, i64, i64, i64 }",
            "%T.CEnumAffine_Tone = type { i64, i64, i64, i64 }",
            "%T.CStructAffine_Box = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CEnumAffine_Tree = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionStruct_Box = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionEnum_Tree = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CResultEnum_Tree_Tree = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CTupleAffine3 = type { i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(!library.contains("%T.CEnumAffine = type"));
        assert!(library.contains(
            "declare void @host_box(ptr sret(%T.CStructAffine_Box) align 8, ptr byval(%T.CStructAffine_Box) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_tree(ptr sret(%T.CEnumAffine_Tree) align 8, ptr byval(%T.CEnumAffine_Tree) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_opt(ptr sret(%T.COptionStruct_Box) align 8, ptr byval(%T.COptionStruct_Box) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_opt_tree(ptr sret(%T.COptionEnum_Tree) align 8, ptr byval(%T.COptionEnum_Tree) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_res(ptr sret(%T.CResultEnum_Tree_Tree) align 8, ptr byval(%T.CResultEnum_Tree_Tree) align 8)"
        ));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains(
            "define void @box_echo(ptr sret(%T.CStructAffine_Box) align 8 %sret, ptr byval(%T.CStructAffine_Box) align 8 %arg0)"
        ));
        assert!(library.contains(
            "define void @tree_echo(ptr sret(%T.CEnumAffine_Tree) align 8 %sret, ptr byval(%T.CEnumAffine_Tree) align 8 %arg0)"
        ));
        assert!(
            library.contains("define void @box_make(ptr sret(%T.CStructAffine_Box) align 8 %sret)")
        );
        assert!(library.contains("define void @opt_box_echo(ptr sret(%T.COptionStruct_Box)"));
        assert!(library.contains("define void @res_tree_echo(ptr sret(%T.CResultEnum_Tree_Tree)"));
        assert!(library.contains("define %T.CList @box_rows_echo(%T.CList %arg0)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains(
            "%T.CEnumAffine_Tree = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(executable.contains("call void @host_box(ptr sret(%T.CStructAffine_Box)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains(
            "%T.CStructAffine_Box = type { i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64, i64 }"
        ));
        assert!(wasm_library.contains("\"wasm-export-name\"=\"box_echo\""));
    }

    #[test]
    fn emits_c_abi_affine_tuple_affine_struct_enum_elements() {
        let program = crate::compile_to_mir(
            r#"struct Label:
    text: Str

enum Tone:
    Silent
    Sound(Str)
    Duo(Int, Str)

struct Shelf:
    pair: (Label, Tone)
    tag: Str

extern "C":
    def host_lt(x: (Label, Tone)) -> (Label, Tone)
    def host_opt(x: Option[(Label, Tone)]) -> Option[(Label, Tone)]
    def host_rows(xs: List[(Label, Tone)]) -> List[(Label, Tone)]
    def host_shelf(x: Shelf) -> Shelf

export "C" def lt_echo(x: (Label, Tone)) -> (Label, Tone):
    return x

export "C" def lt_make() -> (Label, Tone):
    return (Label("a" + "b"), Tone.Duo(2, "c" + "d"))

export "C" def opt_echo(x: Option[(Label, Tone)]) -> Option[(Label, Tone)]:
    return x

export "C" def rows_echo(xs: List[(Label, Tone)]) -> List[(Label, Tone)]:
    return xs

export "C" def shelf_echo(x: Shelf) -> Shelf:
    return x

def main():
    t: (Label, Tone) = host_lt((Label("e" + "f"), Tone.Sound("g" + "h")))
    print(t.0.text)
    o: Option[(Label, Tone)] = host_opt(Some((Label("i" + "j"), Tone.Duo(3, "k" + "l"))))
    match o:
        case Some(v):
            print(v.0.text)
        case None:
            print(-1)
    rows: List[(Label, Tone)] = [(Label("m" + "n"), Tone.Silent)]
    out_rows: List[(Label, Tone)] = host_rows(rows)
    print(len(out_rows))
    s: Shelf = host_shelf(Shelf((Label("o" + "p"), Tone.Duo(4, "q" + "r")), "s" + "t"))
    print(s.tag)
"#,
            "test.octo",
        )
        .expect("compile affine tuple affine struct/enum element fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CStructAffine_Label = type { i64, i64, i64 }",
            "%T.CEnumAffine_Tone = type { i64, i64, i64, i64 }",
            "%T.CTupleAffine7 = type { i64, i64, i64, i64, i64, i64, i64 }",
            "%T.COptionTuple_A7 = type { i64, i64, i64, i64, i64, i64, i64, i64 }",
            "%T.CStructAffine_Shelf = type { i64, i64, i64, i64, i64, i64, i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        assert!(library.contains(
            "declare void @host_lt(ptr sret(%T.CTupleAffine7) align 8, ptr byval(%T.CTupleAffine7) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_opt(ptr sret(%T.COptionTuple_A7) align 8, ptr byval(%T.COptionTuple_A7) align 8)"
        ));
        assert!(library.contains(
            "declare void @host_shelf(ptr sret(%T.CStructAffine_Shelf) align 8, ptr byval(%T.CStructAffine_Shelf) align 8)"
        ));
        assert!(library.contains("declare %T.CList @host_rows(%T.CList)"));
        assert!(library.contains(
            "define void @lt_echo(ptr sret(%T.CTupleAffine7) align 8 %sret, ptr byval(%T.CTupleAffine7) align 8 %arg0)"
        ));
        assert!(library.contains("define void @lt_make(ptr sret(%T.CTupleAffine7) align 8 %sret)"));
        assert!(library.contains(
            "define void @opt_echo(ptr sret(%T.COptionTuple_A7) align 8 %sret, ptr byval(%T.COptionTuple_A7) align 8 %arg0)"
        ));
        assert!(library.contains("define %T.CList @rows_echo(%T.CList %arg0)"));
        assert!(library.contains(
            "define void @shelf_echo(ptr sret(%T.CStructAffine_Shelf) align 8 %sret, ptr byval(%T.CStructAffine_Shelf) align 8 %arg0)"
        ));
        assert!(library.contains("call void @host_lt(ptr sret(%T.CTupleAffine7)"));
        assert!(library.contains("call void @host_opt(ptr sret(%T.COptionTuple_A7)"));
        assert!(library.contains("call void @host_shelf(ptr sret(%T.CStructAffine_Shelf)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("icmp eq i64"));
        let executable = emit(&program);
        assert!(
            executable.contains("%T.CTupleAffine7 = type { i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(executable.contains("call void @host_lt(ptr sret(%T.CTupleAffine7)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(
            wasm_library.contains("%T.CTupleAffine7 = type { i64, i64, i64, i64, i64, i64, i64 }")
        );
        assert!(wasm_library.contains("\"wasm-export-name\"=\"lt_echo\""));
    }

    #[test]
    fn emits_c_abi_affine_scalar_user_enum_fields_and_elements() {
        let program = crate::compile_to_mir(
            r#"enum SE:
    A

enum SE2:
    Empty
    Pair(Int, Bool)
    Wide(Int, Int, Int)

struct Slot:
    text: Str
    e: SE2

enum Choice:
    A(Str)
    B(SE2, Int)

extern "C":
    def host_slot(x: Slot) -> Slot
    def host_choice(x: Choice) -> Choice
    def host_sec(x: (SE2, Str)) -> (SE2, Str)
    def host_mix(x: (SE, Int, Str)) -> (SE, Int, Str)
    def host_opt(x: Option[(SE2, Str)]) -> Option[(SE2, Str)]
    def host_rows(xs: List[(SE2, Str)]) -> List[(SE2, Str)]

export "C" def slot_echo(x: Slot) -> Slot:
    return x

export "C" def choice_echo(x: Choice) -> Choice:
    return x

export "C" def sec_echo(x: (SE2, Str)) -> (SE2, Str):
    return x

export "C" def mix_echo(x: (SE, Int, Str)) -> (SE, Int, Str):
    return x

export "C" def opt_echo(x: Option[(SE2, Str)]) -> Option[(SE2, Str)]:
    return x

export "C" def rows_echo(xs: List[(SE2, Str)]) -> List[(SE2, Str)]:
    return xs

def main():
    s: Slot = host_slot(Slot("a" + "b", SE2.Wide(1, 2, 3)))
    print(s.text)
    c: Choice = host_choice(Choice.B(SE2.Pair(4, True), 5))
    print(0)
    t: (SE2, Str) = host_sec((SE2.Wide(6, 7, 8), "c" + "d"))
    print(t.1)
    m: (SE, Int, Str) = host_mix((SE.A, 9, "e" + "f"))
    print(m.2)
    o: Option[(SE2, Str)] = host_opt(Some((SE2.Empty, "g" + "h")))
    print(0)
    rows: List[(SE2, Str)] = [(SE2.Empty, "i" + "j")]
    out_rows: List[(SE2, Str)] = host_rows(rows)
    print(len(out_rows))
"#,
            "test.octo",
        )
        .expect("compile affine scalar enum field fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CEnum = type { i64, i64 }",
            "%T.CEnum_SE2 = type { i64, i64, i64, i64 }",
            "%T.CStructAffine_Slot = type { i64, i64, i64, i64, i64, i64 }",
            "%T.CEnumAffine_Choice = type { i64, i64, i64, i64, i64, i64 }",
            "%T.CTupleAffine6 = type { i64, i64, i64, i64, i64, i64 }",
            "%T.CTupleAffine5 = type { i64, i64, i64, i64, i64 }",
            "%T.COptionTuple_A6 = type { i64, i64, i64, i64, i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        for decl in [
            "declare void @host_slot(ptr sret(%T.CStructAffine_Slot) align 8, ptr byval(%T.CStructAffine_Slot) align 8)",
            "declare void @host_choice(ptr sret(%T.CEnumAffine_Choice) align 8, ptr byval(%T.CEnumAffine_Choice) align 8)",
            "declare void @host_sec(ptr sret(%T.CTupleAffine6) align 8, ptr byval(%T.CTupleAffine6) align 8)",
            "declare void @host_mix(ptr sret(%T.CTupleAffine5) align 8, ptr byval(%T.CTupleAffine5) align 8)",
            "declare void @host_opt(ptr sret(%T.COptionTuple_A6) align 8, ptr byval(%T.COptionTuple_A6) align 8)",
        ] {
            assert!(library.contains(decl), "missing {decl}");
        }
        assert!(library.contains("define %T.CList @rows_echo(%T.CList %arg0)"));
        assert!(library.contains("call ptr @octo_str_clone"));
        assert!(library.contains("icmp eq i64"));
        let executable = emit(&program);
        assert!(
            executable.contains("%T.CStructAffine_Slot = type { i64, i64, i64, i64, i64, i64 }")
        );
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CEnum_SE2 = type { i64, i64, i64, i64 }"));
        assert!(wasm_library.contains("\"wasm-export-name\"=\"slot_echo\""));
    }

    #[test]
    fn emits_c_abi_scalar_tuple_vectors() {
        let program = crate::compile_to_mir(
            "extern \"C\":\n    def host_tv(x: (Vector[Int, 2], Int)) -> (Vector[Int, 2], Int)\n    def host_tv_bool(x: (Bool, Vector[Bool, 3])) -> (Bool, Vector[Bool, 3])\n    def host_tv_nested(x: ((Vector[Int, 2], Bool), Vector[Bool, 2])) -> ((Vector[Int, 2], Bool), Vector[Bool, 2])\n    def host_tv_opt(x: Option[(Vector[Int, 2], Int)]) -> Option[(Vector[Int, 2], Int)]\n    def host_tv_res(x: Result[(Vector[Int, 2], Int), (Bool, Vector[Bool, 3])]) -> Result[(Vector[Int, 2], Int), (Bool, Vector[Bool, 3])]\n    def host_tv_rows(xs: List[(Vector[Bool, 2], Int)]) -> List[(Vector[Bool, 2], Int)]\n\nexport \"C\" def echo_tv(x: (Vector[Int, 2], Int)) -> (Vector[Int, 2], Int):\n    return x\n\nexport \"C\" def make_tv() -> (Vector[Int, 2], Int):\n    return ([1, 2], 3)\n\nexport \"C\" def echo_tv_bool(x: (Bool, Vector[Bool, 3])) -> (Bool, Vector[Bool, 3]):\n    return x\n\nexport \"C\" def echo_tv_nested(x: ((Vector[Int, 2], Bool), Vector[Bool, 2])) -> ((Vector[Int, 2], Bool), Vector[Bool, 2]):\n    return x\n\nexport \"C\" def echo_tv_opt(x: Option[(Vector[Int, 2], Int)]) -> Option[(Vector[Int, 2], Int)]:\n    return x\n\nexport \"C\" def echo_tv_res(x: Result[(Vector[Int, 2], Int), (Bool, Vector[Bool, 3])]) -> Result[(Vector[Int, 2], Int), (Bool, Vector[Bool, 3])]:\n    return x\n\nexport \"C\" def echo_tv_rows(xs: List[(Vector[Bool, 2], Int)]) -> List[(Vector[Bool, 2], Int)]:\n    return xs\n\ndef main():\n    y: (Vector[Int, 2], Int) = host_tv(([1, 2], 3))\n    print(y.1)\n",
            "test.octo",
        )
        .expect("compile scalar tuple vector C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CTuple4 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CTuple5 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CVector_2 = type { i64, i64 }"));
        assert!(library.contains("%T.CVector_3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.COptionTuple_3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_3_4 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("declare void @host_tv(ptr sret(%T.CTuple3)"));
        assert!(library.contains("byval(%T.CTuple3)"));
        assert!(library.contains("declare void @host_tv_bool(ptr sret(%T.CTuple4)"));
        assert!(library.contains("byval(%T.CTuple4)"));
        assert!(library.contains("declare void @host_tv_nested(ptr sret(%T.CTuple5)"));
        assert!(library.contains("byval(%T.CTuple5)"));
        assert!(library.contains("declare void @host_tv_opt(ptr sret(%T.COptionTuple_3)"));
        assert!(library.contains("declare void @host_tv_res(ptr sret(%T.CResultTuple_3_4)"));
        assert!(library.contains("declare %T.CList @host_tv_rows(%T.CList)"));
        assert!(library.contains("define %T.CList @echo_tv_rows(%T.CList %arg0)"));
        assert!(library.contains("extractelement <2 x i64>"));
        assert!(library.contains("extractelement <3 x i1>"));
        assert!(library.contains("insertelement <2 x i64>"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(executable.contains("call void @host_tv(ptr sret(%T.CTuple3)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CVector_2 = type { i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CTuple3 @host_tv(%T.CTuple3)"));
        assert!(wasm_library.contains("define %T.CTuple3 @echo_tv(%T.CTuple3 %arg0)"));
    }

    #[test]
    fn emits_c_abi_scalar_tuple_structs() {
        let program = crate::compile_to_mir(
            "struct Leaf:\n    a: Int\n    b: Bool\n\nstruct Wrap:\n    p: Leaf\n    v: Vector[Bool, 2]\n\nextern \"C\":\n    def host_ts(x: (Leaf, Int)) -> (Leaf, Int)\n    def host_ts_nested(x: (Wrap, Bool)) -> (Wrap, Bool)\n    def host_ts_opt(x: Option[(Leaf, Int)]) -> Option[(Leaf, Int)]\n    def host_ts_res(x: Result[(Leaf, Int), (Wrap, Bool)]) -> Result[(Leaf, Int), (Wrap, Bool)]\n    def host_ts_rows(xs: List[(Leaf, Int)]) -> List[(Leaf, Int)]\n\nexport \"C\" def echo_ts(x: (Leaf, Int)) -> (Leaf, Int):\n    return x\n\nexport \"C\" def make_ts() -> (Leaf, Int):\n    return (Leaf(1, True), 2)\n\nexport \"C\" def echo_ts_nested(x: (Wrap, Bool)) -> (Wrap, Bool):\n    return x\n\nexport \"C\" def echo_ts_opt(x: Option[(Leaf, Int)]) -> Option[(Leaf, Int)]:\n    return x\n\nexport \"C\" def echo_ts_res(x: Result[(Leaf, Int), (Wrap, Bool)]) -> Result[(Leaf, Int), (Wrap, Bool)]:\n    return x\n\nexport \"C\" def echo_ts_rows(xs: List[(Leaf, Int)]) -> List[(Leaf, Int)]:\n    return xs\n\ndef main():\n    y: (Leaf, Int) = host_ts((Leaf(1, True), 2))\n    print(y.1)\n",
            "test.octo",
        )
        .expect("compile scalar tuple struct C ABI fixture");
        let library = emit_library(&program);
        assert!(library.contains("%T.CStruct_Leaf = type { i64, i64 }"));
        assert!(library.contains("%T.CStruct_Wrap = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(library.contains("%T.CTuple5 = type { i64, i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CVector_2 = type { i64, i64 }"));
        assert!(library.contains("%T.COptionTuple_3 = type { i64, i64, i64, i64 }"));
        assert!(library.contains("%T.CResultTuple_3_5 = type { i64, i64, i64, i64, i64, i64 }"));
        assert!(library.contains("declare void @host_ts(ptr sret(%T.CTuple3)"));
        assert!(library.contains("byval(%T.CTuple3)"));
        assert!(library.contains("declare void @host_ts_nested(ptr sret(%T.CTuple5)"));
        assert!(library.contains("byval(%T.CTuple5)"));
        assert!(library.contains("declare void @host_ts_opt(ptr sret(%T.COptionTuple_3)"));
        assert!(library.contains("declare void @host_ts_res(ptr sret(%T.CResultTuple_3_5)"));
        assert!(library.contains("declare %T.CList @host_ts_rows(%T.CList)"));
        assert!(library.contains("define %T.CList @echo_ts_rows(%T.CList %arg0)"));
        assert!(library.contains("extractvalue %T.S_Leaf"));
        assert!(library.contains("insertvalue %T.S_Leaf"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(executable.contains("call void @host_ts(ptr sret(%T.CTuple3)"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CTuple3 = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("%T.CStruct_Leaf = type { i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CTuple3 @host_ts(%T.CTuple3)"));
        assert!(wasm_library.contains("define %T.CTuple3 @echo_ts(%T.CTuple3 %arg0)"));
    }

    #[test]
    fn emits_c_abi_scalar_enum_embeddings() {
        let program = crate::compile_to_mir(
            r#"enum Tiny:
    A

enum Small:
    None
    One(Int)
    Two(Bool, Int)

enum WrapTiny:
    Empty
    One(Tiny)

enum Rune:
    A(Small)

struct Pair:
    e: Tiny
    x: Int

struct Holder:
    s: Small
    n: Int

extern "C":
    def host_pair(x: Pair) -> Pair
    def host_holder(x: Holder) -> Holder
    def host_tiny(x: (Tiny, Int)) -> (Tiny, Int)
    def host_small(x: (Small, Bool)) -> (Small, Bool)
    def host_wrap(x: WrapTiny) -> WrapTiny
    def host_rune(x: Rune) -> Rune
    def host_opt(x: Option[(Small, Int)]) -> Option[(Small, Int)]
    def host_res(x: Result[(Small, Int), (Tiny, Int)]) -> Result[(Small, Int), (Tiny, Int)]
    def host_rows(xs: List[(Small, Int)]) -> List[(Small, Int)]
    def host_so(x: Option[Pair]) -> Option[Pair]
    def host_sr(x: Result[Pair, Holder]) -> Result[Pair, Holder]

export "C" def echo_pair(x: Pair) -> Pair:
    return x

export "C" def echo_holder(x: Holder) -> Holder:
    return x

export "C" def echo_tiny(x: (Tiny, Int)) -> (Tiny, Int):
    return x

export "C" def echo_small(x: (Small, Bool)) -> (Small, Bool):
    return x

export "C" def echo_wrap(x: WrapTiny) -> WrapTiny:
    return x

export "C" def echo_rune(x: Rune) -> Rune:
    return x

export "C" def echo_opt(x: Option[(Small, Int)]) -> Option[(Small, Int)]:
    return x

export "C" def echo_res(x: Result[(Small, Int), (Tiny, Int)]) -> Result[(Small, Int), (Tiny, Int)]:
    return x

export "C" def echo_rows(xs: List[(Small, Int)]) -> List[(Small, Int)]:
    return xs

export "C" def echo_so(x: Option[Pair]) -> Option[Pair]:
    return x

export "C" def echo_sr(x: Result[Pair, Holder]) -> Result[Pair, Holder]:
    return x

def main():
    p: Pair = host_pair(Pair(Tiny.A, 2))
    h: Holder = host_holder(Holder(Small.Two(True, 3), 4))
    t: (Tiny, Int) = host_tiny((Tiny.A, 5))
    s: (Small, Bool) = host_small((Small.One(6), True))
    w: WrapTiny = host_wrap(WrapTiny.One(Tiny.A))
    r: Rune = host_rune(Rune.A(Small.None))
    o: Option[(Small, Int)] = host_opt(Some((Small.Two(False, 7), 8)))
    rr: Result[(Small, Int), (Tiny, Int)] = host_res(Ok((Small.None, 9)))
    rows: List[(Small, Int)] = host_rows([(Small.One(1), 2)])
    so: Option[Pair] = host_so(Some(p))
    sr: Result[Pair, Holder] = host_sr(Ok(Pair(Tiny.A, 10)))
    if s.1:
        print(1)
    print(h.n + t.1)
    match w:
        case WrapTiny.Empty:
            print(0)
        case WrapTiny.One(e):
            print(1)
    match r:
        case Rune.A(e):
            print(2)
    match o:
        case Some(x):
            print(x.1)
        case None:
            print(-1)
    match rr:
        case Ok(x):
            print(x.1)
        case Err(e):
            print(-2)
    print(len(rows))
    match so:
        case Some(x):
            print(x.x)
        case None:
            print(-3)
    match sr:
        case Ok(x):
            print(x.x)
        case Err(e):
            print(-4)
"#,
            "test.octo",
        )
        .expect("compile scalar enum embedding C ABI fixture");
        let library = emit_library(&program);
        for ty in [
            "%T.CEnum = type { i64, i64 }",
            "%T.CEnum_Small = type { i64, i64, i64 }",
            "%T.CEnum_Rune = type { i64, i64, i64, i64 }",
            "%T.CStruct_Pair = type { i64, i64 }",
            "%T.CStruct_Holder = type { i64, i64, i64, i64 }",
            "%T.CTuple2 = type { i64, i64 }",
            "%T.CTuple4 = type { i64, i64, i64, i64 }",
            "%T.COptionTuple_4 = type { i64, i64, i64, i64, i64 }",
            "%T.CResultTuple_4_2 = type { i64, i64, i64, i64, i64 }",
            "%T.COptionStruct = type { i64, i64, i64 }",
            "%T.CResultStruct_Pair_Holder = type { i64, i64, i64, i64, i64 }",
        ] {
            assert!(library.contains(ty), "missing {ty}");
        }
        for decl in [
            "declare %T.CStruct_Pair @host_pair(%T.CStruct_Pair)",
            "declare void @host_holder(ptr sret(%T.CStruct_Holder) align 8, ptr byval(%T.CStruct_Holder) align 8)",
            "declare %T.CTuple2 @host_tiny(%T.CTuple2)",
            "declare void @host_small(ptr sret(%T.CTuple4) align 8, ptr byval(%T.CTuple4) align 8)",
            "declare %T.CEnum @host_wrap(%T.CEnum)",
            "declare void @host_rune(ptr sret(%T.CEnum_Rune) align 8, ptr byval(%T.CEnum_Rune) align 8)",
            "declare void @host_opt(ptr sret(%T.COptionTuple_4)",
            "declare void @host_res(ptr sret(%T.CResultTuple_4_2)",
            "declare void @host_so(ptr sret(%T.COptionStruct)",
            "declare void @host_sr(ptr sret(%T.CResultStruct_Pair_Holder)",
        ] {
            assert!(library.contains(decl), "missing {decl}");
        }
        assert!(library.contains("define %T.CStruct_Pair @echo_pair(%T.CStruct_Pair %arg0)"));
        assert!(library.contains("define %T.CTuple2 @echo_tiny(%T.CTuple2 %arg0)"));
        assert!(library.contains("define %T.CEnum @echo_wrap(%T.CEnum %arg0)"));
        assert!(library.contains("define %T.CList @echo_rows(%T.CList %arg0)"));
        assert!(library.contains("extractvalue %T.E_Small"));
        assert!(library.contains("insertvalue %T.E_Small"));
        assert!(library.contains("icmp ne i64"));
        assert!(library.contains("zext i1"));
        let executable = emit(&program);
        assert!(executable.contains("%T.CStruct_Pair = type { i64, i64 }"));
        assert!(executable.contains("%T.CEnum_Small = type { i64, i64, i64 }"));
        let wasm_library = crate::emit_wasm_library_ll(&program);
        assert!(wasm_library.contains("%T.CStruct_Pair = type { i64, i64 }"));
        assert!(wasm_library.contains("%T.CEnum_Small = type { i64, i64, i64 }"));
        assert!(wasm_library.contains("declare %T.CTuple2 @host_tiny(%T.CTuple2)"));
        assert!(wasm_library.contains("define %T.CTuple2 @echo_tiny(%T.CTuple2 %arg0)"));
    }
}
