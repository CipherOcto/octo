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

use std::collections::HashSet;

use crate::abi::{
    is_c_abi_large_option_type, is_c_abi_large_result_type, is_c_abi_list_option_type,
    is_c_abi_option_type, is_c_abi_result_type, is_c_abi_scalar_option_type,
    is_c_abi_scalar_result_type, is_c_abi_str_option_type, is_c_abi_str_result_type,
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
fn cross_module_called_symbols(program: &mir::Program, module_name: &str) -> HashSet<String> {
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
        module.types.push(NamedType::new(
            "%T.CList",
            Type::Struct(vec![Type::Ptr, Type::I64]),
        ));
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
        module.types.push(NamedType::new(
            "%T.COption",
            Type::Struct(vec![Type::I64, Type::I64]),
        ));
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
        module.types.push(NamedType::new(
            "%T.COptionStr",
            Type::Struct(vec![Type::I64, Type::named("%T.CStr")]),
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
        module.types.push(NamedType::new(
            "%T.CResult",
            Type::Struct(vec![Type::I64, Type::I64]),
        ));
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
        module.types.push(NamedType::new(
            "%T.CResultStr",
            Type::Struct(vec![Type::I64, Type::named("%T.CStr")]),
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
    module.extern_declarations = extern_declarations(&program.externs, target);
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
        let mut main = ir::Function::new("@main", RetType::plain(Type::I32));
        let mut entry = ir::Block::new("entry");
        entry.instructions.push(Instruction::call(
            None,
            RetType::plain(Type::Void),
            Value::global("octo_fn_main"),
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

fn cabi_option_llvm(ty: &Ty) -> &'static str {
    if is_c_abi_str_option_type(ty) {
        "%T.COptionStr"
    } else if is_c_abi_list_option_type(ty) {
        "%T.COptionList"
    } else {
        "%T.COption"
    }
}

fn cabi_result_llvm(ty: &Ty) -> &'static str {
    if is_c_abi_str_result_type(ty) {
        "%T.CResultStr"
    } else {
        "%T.CResult"
    }
}

fn cabi_large_value_llvm(ty: &Ty) -> Option<&'static str> {
    if is_c_abi_large_option_type(ty) {
        Some(cabi_option_llvm(ty))
    } else if is_c_abi_large_result_type(ty) {
        Some(cabi_result_llvm(ty))
    } else {
        None
    }
}

fn extern_ret_type(ty: &Ty) -> RetType {
    match ty {
        Ty::Int => RetType::plain(Type::I64),
        Ty::Bool => RetType::zeroext_i1(),
        Ty::Str => RetType::plain(Type::named("%T.CStr")),
        Ty::List(_) => RetType::plain(Type::named("%T.CList")),
        Ty::Option(_) => RetType::plain(Type::from(cabi_option_llvm(ty))),
        Ty::Result(_, _) => RetType::plain(Type::from(cabi_result_llvm(ty))),
        Ty::None => RetType::plain(Type::Void),
        _ => unreachable!("resolver restricts extern return types"),
    }
}

fn extern_ret_llvm(ty: &Ty) -> String {
    extern_ret_type(ty).to_string()
}

fn extern_params(abi: &str, ty: &Ty) -> Vec<Param> {
    match abi {
        "C" => match ty {
            Ty::Int => vec![Param::unnamed(Type::I64)],
            Ty::Bool => vec![Param::unnamed(Type::I1).zeroext()],
            Ty::Str => vec![Param::unnamed(Type::named("%T.CStr"))],
            Ty::List(_) => vec![Param::unnamed(Type::named("%T.CList"))],
            Ty::Option(_) => vec![Param::unnamed(Type::from(cabi_option_llvm(ty)))],
            Ty::Result(_, _) => vec![Param::unnamed(Type::from(cabi_result_llvm(ty)))],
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

fn extern_declarations(externs: &[mir::ExternFunction], target: Target) -> Vec<ir::Declaration> {
    let mut declarations = Vec::new();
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
            RetType::plain(Type::Void)
        } else {
            extern_ret_type(&function.ret_ty)
        };
        let mut params = Vec::new();
        if native_large_ret {
            let ty = Type::from(cabi_large_value_llvm(&function.ret_ty).unwrap());
            params.push(Param::sret(ty));
        }
        for ty in &function.params {
            if target == Target::Native && abi == "C" {
                if let Some(cabi_ty) = cabi_large_value_llvm(ty) {
                    params.push(Param::byval(Type::from(cabi_ty)));
                    continue;
                }
            }
            params.extend(extern_params(abi, ty));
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
        Ty::Vector(inner, lanes) => {
            let elem = match inner.as_ref() {
                Ty::Int => "i64",
                Ty::Bool => "i1",
                _ => unreachable!("resolver restricts vector element types"),
            };
            format!("<{lanes} x {elem}>")
        }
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
                Type::from(*slot_ty),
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
        let c_elem_ll = if is_str { "%T.CStr" } else { "%T.CList" };
        let internal_elem_ll = llvm_ty(inner_ty);
        let sz_ptr = self.new_temp();
        self.ins(Instruction::gep(
            sz_ptr.clone(),
            Type::from(c_elem_ll),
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
        } else {
            let converted = self.emit_cabi_list_from_octo(inner_ty, &elem);
            self.ins(Instruction::br(merge_label.clone()));
            self.begin_block(&merge_label);
            converted
        };
        let dst = self.new_temp();
        self.ins(Instruction::gep(
            dst.clone(),
            Type::from(c_elem_ll),
            Value::from(cbase.clone()),
            vec![(Type::I64, Value::from(i.clone()))],
        ));
        self.ins(Instruction::store(
            Type::from(c_elem_ll),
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
        let c_elem_ll = if is_str { "%T.CStr" } else { "%T.CList" };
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
            Type::from(c_elem_ll),
            Value::from(cbase.clone()),
            vec![(Type::I64, Value::from(i.clone()))],
        ));
        let elem = self.new_temp();
        self.ins(Instruction::load(
            elem.clone(),
            Type::from(c_elem_ll),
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

    /// Convert an internal scalar octo `Option[T]` to the C-ABI
    /// `%T.COption { i64, i64 }` value (D100). Tag 0 is `Some` and tag 1 is
    /// `None`; the payload slot is zero for `None` and the payload (`i64` or
    /// zero-extended `Bool`) for `Some`.
    fn emit_cabi_option_from_octo(&mut self, ty: &Ty, value: &str) -> String {
        let Ty::Option(inner) = ty else {
            unreachable!("C ABI option conversion requires an option type");
        };
        let inner_ty = inner.as_ref();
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
        if is_c_abi_str_result_type(ty) {
            return self.emit_cabi_str_result_from_octo(ty, value);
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
        if is_c_abi_str_result_type(ty) {
            return self.emit_octo_str_result_from_cabi(ty, value);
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
        let native_large_ret =
            self.target == Target::Native && cabi_large_value_llvm(&function.ret_ty).is_some();
        let mut params: Vec<Param> = Vec::new();
        if native_large_ret {
            let ret_cabi = Type::from(cabi_large_value_llvm(&function.ret_ty).unwrap());
            params.push(Param::sret(ret_cabi).with_name("%sret"));
        }
        for (index, &local_id) in function.params.iter().enumerate() {
            let ty = &function.locals[local_id as usize].ty;
            let param = match ty {
                Ty::Int => Param::named(Type::I64, format!("%arg{index}")),
                Ty::Bool => Param::named(Type::I1, format!("%arg{index}")).zeroext(),
                Ty::Str => Param::named(Type::named("%T.CStr"), format!("%arg{index}")),
                Ty::List(_) => Param::named(Type::named("%T.CList"), format!("%arg{index}")),
                Ty::Option(_)
                    if self.target == Target::Native && is_c_abi_large_option_type(ty) =>
                {
                    Param::byval(Type::from(cabi_option_llvm(ty))).with_name(format!("%arg{index}"))
                }
                Ty::Option(_) => {
                    Param::named(Type::from(cabi_option_llvm(ty)), format!("%arg{index}"))
                }
                Ty::Result(_, _)
                    if self.target == Target::Native && is_c_abi_large_result_type(ty) =>
                {
                    Param::byval(Type::from(cabi_result_llvm(ty))).with_name(format!("%arg{index}"))
                }
                Ty::Result(_, _) => {
                    Param::named(Type::from(cabi_result_llvm(ty)), format!("%arg{index}"))
                }
                _ => unreachable!("resolver restricts export parameter types"),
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
                Ty::Option(_) => RetType::plain(Type::from(cabi_option_llvm(&function.ret_ty))),
                Ty::Result(_, _) => RetType::plain(Type::from(cabi_result_llvm(&function.ret_ty))),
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
                    // `Str`, so octo's drop helper does not free it.
                    let ptr = self.new_temp();
                    self.ins(Instruction::extract_value(
                        ptr.clone(),
                        Type::named("%T.CStr"),
                        Value::from(format!("%arg{}", index)),
                        0,
                    ));
                    let len = self.new_temp();
                    self.ins(Instruction::extract_value(
                        len.clone(),
                        Type::named("%T.CStr"),
                        Value::from(format!("%arg{}", index)),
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
                    let value = self.emit_octo_list_from_cabi(ty, &format!("%arg{index}"));
                    call_args.push(ir::CallArg::new(Type::from(list_ll), value));
                }
                Ty::Option(_) => {
                    let option_ll = llvm_ty(ty);
                    let raw = if self.target == Target::Native && is_c_abi_large_option_type(ty) {
                        let loaded = self.new_temp();
                        let cabi_ty = cabi_option_llvm(ty);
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
                    let raw = if self.target == Target::Native && is_c_abi_large_result_type(ty) {
                        let loaded = self.new_temp();
                        let cabi_ty = cabi_result_llvm(ty);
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
                    let cabi_ret = cabi_option_llvm(&function.ret_ty);
                    self.ins(Instruction::store(
                        Type::from(cabi_ret),
                        Value::from(converted.clone()),
                        Value::from("%sret"),
                    ));
                    self.ins(Instruction::ret(Type::Void, None));
                } else {
                    let cabi_ret = cabi_option_llvm(&function.ret_ty);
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
                let cabi_ret = cabi_result_llvm(&function.ret_ty);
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
                    Type::from(ll),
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
                        Type::from(ll),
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
            self.emit_drop_slot(local_id, function);
            self.ins(Instruction::store(
                Type::from(ll.clone()),
                Value::from(value.value.clone()),
                Value::from(format!("%l{}", local_id)),
            ));
            self.ins(Instruction::store(
                Type::I1,
                Value::from("true"),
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
                    Type::from(ll),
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
                let mut call_args = Vec::new();
                if let Some(slot) = &sret_slot {
                    call_args.push(ir::CallArg::sret(Type::from(ret_ll.clone()), slot.clone()));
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
                                call_args.push(ir::CallArg::new(Type::named("%T.CStr"), view1));
                            }
                        }
                        Ty::List(_) => {
                            // C-ABI list arguments transfer ownership (D036);
                            // lowering already cleared the drop flag.
                            // `List[Str]` is converted to owned CStr elements
                            // and its internal element array is released
                            // (D095).
                            let converted = self.emit_cabi_list_from_octo(param_ty, &value.value);
                            call_args.push(ir::CallArg::new(Type::named("%T.CList"), converted));
                        }
                        Ty::Option(_) => {
                            let converted = self.emit_cabi_option_from_octo(param_ty, &value.value);
                            if self.target == Target::Native && is_c_abi_large_option_type(param_ty)
                            {
                                let slot = self.next_cabi_slot();
                                let cabi_param = cabi_option_llvm(param_ty);
                                self.ins(Instruction::store(
                                    Type::from(cabi_param),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args
                                    .push(ir::CallArg::byval(Type::from(cabi_param), slot.clone()));
                            } else {
                                let cabi_param = cabi_option_llvm(param_ty);
                                call_args.push(ir::CallArg::new(Type::from(cabi_param), converted));
                            }
                        }
                        Ty::Result(_, _) => {
                            let converted = self.emit_cabi_result_from_octo(param_ty, &value.value);
                            if self.target == Target::Native && is_c_abi_large_result_type(param_ty)
                            {
                                let slot = self.next_cabi_slot();
                                let cabi_param = cabi_result_llvm(param_ty);
                                self.ins(Instruction::store(
                                    Type::from(cabi_param),
                                    Value::from(converted.clone()),
                                    Value::from(slot.clone()),
                                ));
                                call_args
                                    .push(ir::CallArg::byval(Type::from(cabi_param), slot.clone()));
                            } else {
                                let cabi_param = cabi_result_llvm(param_ty);
                                call_args.push(ir::CallArg::new(Type::from(cabi_param), converted));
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
                            extern_ret_type(&ret_ty),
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
                                extern_ret_type(&ret_ty),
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
                                extern_ret_type(&ret_ty),
                                callee_value.clone(),
                                call_args.clone(),
                            ));
                            raw
                        };
                        let value = self.emit_octo_result_from_cabi(&ret_ty, &raw);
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
        assert!(modules[0].2.contains("iface octo-iface-v4:"));
        assert!(modules[0].2.contains("import prelude octo-iface-v4:"));
        assert!(modules[1].2.contains("iface octo-iface-v4:"));
        assert!(
            modules[0]
                .3
                .starts_with("octo-module-interface-v4\nmodule app\n")
        );
        assert!(
            modules[1]
                .3
                .starts_with("octo-module-interface-v4\nmodule prelude\n")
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
}
