//! Textual LLVM IR emitter for M0 typed HIR.
//!
//! The emitted module is deterministic and uses opaque pointers (LLVM 15+).
//! The target triple matches the host Clang 19 default
//! (`x86_64-pc-linux-gnu`), so Clang does not warn about overriding the
//! module triple when it compiles the `.ll` file.
//!
//! ABI: `snake_print(ptr, i64)` writes the bytes and a trailing newline to
//! stdout; `snake_abort(ptr, i64)` is declared for runtime failure paths.

use std::fmt::Write as _;

use crate::hir::{self, Callee, ExprKind, Stmt};

const TARGET_TRIPLE: &str = "x86_64-pc-linux-gnu";

pub fn emit(program: &hir::Program) -> String {
    let mut strings = Strings::default();
    for function in &program.functions {
        for stmt in &function.body {
            if let Stmt::Expr(expr) = stmt {
                collect_strings(expr, &mut strings);
            }
        }
    }

    let mut out = String::new();
    out.push_str("; ModuleID = 'snake'\n");
    out.push_str("source_filename = \"snake\"\n");
    out.push_str(&format!("\ntarget triple = \"{TARGET_TRIPLE}\"\n\n"));
    out.push_str("declare void @snake_print(ptr, i64)\n");
    out.push_str("declare void @snake_abort(ptr, i64) noreturn\n");

    if !strings.values.is_empty() {
        out.push('\n');
        for (index, value) in strings.values.iter().enumerate() {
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
        }
    }

    for function in &program.functions {
        out.push('\n');
        emit_function(&mut out, function, &strings);
    }
    out
}

fn collect_strings(expr: &hir::Expr, strings: &mut Strings) {
    match &expr.kind {
        ExprKind::Str(value) => {
            strings.intern(value);
        }
        ExprKind::Call(call) => {
            for arg in &call.args {
                collect_strings(arg, strings);
            }
        }
        ExprKind::Int(_) => {}
    }
}

fn emit_function(out: &mut String, function: &hir::Function, strings: &Strings) {
    let is_main = function.name == "main";
    let llvm_name = if is_main {
        "main".to_string()
    } else {
        format!("snake_fn_{}", function.name)
    };
    let return_ty = if is_main { "i32" } else { "void" };
    let _ = writeln!(out, "define {return_ty} @{llvm_name}() {{");
    out.push_str("entry:\n");

    let mut terminated = false;
    for stmt in &function.body {
        match stmt {
            hir::Stmt::Return => {
                emit_return(out, is_main);
                terminated = true;
                // No basic blocks exist in M0, so instructions after `ret`
                // would be invalid IR; stop emitting this function's body.
                break;
            }
            hir::Stmt::Expr(expr) => {
                if let ExprKind::Call(call) = &expr.kind {
                    match &call.callee {
                        Callee::Print => {
                            let arg = &call.args[0];
                            let ExprKind::Str(value) = &arg.kind else {
                                unreachable!("resolver guarantees print's argument is a string");
                            };
                            let index = strings
                                .get(value)
                                .expect("every string literal was interned");
                            let _ = writeln!(
                                out,
                                "  call void @snake_print(ptr @.str.{index}, i64 {})",
                                value.len()
                            );
                        }
                        Callee::Function(name) => {
                            let _ = writeln!(out, "  call void @snake_fn_{name}()");
                        }
                    }
                }
            }
        }
    }

    if !terminated {
        emit_return(out, is_main);
    }
    out.push_str("}\n");
}

fn emit_return(out: &mut String, is_main: bool) {
    if is_main {
        out.push_str("  ret i32 0\n");
    } else {
        out.push_str("  ret void\n");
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

#[derive(Default)]
struct Strings {
    values: Vec<String>,
}

impl Strings {
    fn intern(&mut self, value: &str) -> usize {
        if let Some(index) = self.get(value) {
            index
        } else {
            self.values.push(value.to_string());
            self.values.len() - 1
        }
    }

    fn get(&self, value: &str) -> Option<usize> {
        self.values.iter().position(|v| v == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_non_printable_bytes() {
        assert_eq!(escape_bytes("a\"b\\c\n"), "a\\22b\\5Cc\\0A");
        assert_eq!(escape_bytes("é"), "\\C3\\A9");
    }
}
