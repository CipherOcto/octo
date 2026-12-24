//! M0 name resolution and minimal type checking, lowering AST to typed HIR.

use std::collections::HashMap;

use crate::ast::{self, Expr, Function, Program, Stmt};
use crate::diag::{Code, Diagnostic, Span};
use crate::hir::{self, Callee, Ty};

/// Resolve names and check types, returning a typed HIR program or every
/// diagnostic found, sorted by source location.
pub fn resolve(program: &Program) -> Result<hir::Program, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let mut functions: HashMap<&str, &Function> = HashMap::new();

    for function in &program.functions {
        if function.name == "print" {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    function.name_span,
                    "`print` is a builtin and cannot be redefined",
                )
                .with_hint("rename the function"),
            );
            continue;
        }
        if functions.contains_key(function.name.as_str()) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    function.name_span,
                    format!("duplicate function `{}`", function.name),
                )
                .with_hint("function names must be unique in M0"),
            );
            continue;
        }
        functions.insert(function.name.as_str(), function);
    }

    if !functions.contains_key("main") {
        diags.push(
            Diagnostic::new(Code::Name, Span::new(1, 1), "missing `main` function")
                .with_hint("define `def main():`"),
        );
    }

    let mut hir_functions = Vec::new();
    for function in &program.functions {
        let mut body = Vec::new();
        for stmt in &function.body {
            match stmt {
                Stmt::Return(_) => body.push(hir::Stmt::Return),
                Stmt::Expr(expr) => {
                    if let Some(lowered) = lower_expr(expr, &functions, &mut diags) {
                        body.push(hir::Stmt::Expr(lowered));
                    }
                }
            }
        }
        hir_functions.push(hir::Function {
            name: function.name.clone(),
            body,
        });
    }

    if diags.is_empty() {
        Ok(hir::Program {
            functions: hir_functions,
        })
    } else {
        diags.sort_by_key(|d| (d.span, d.code.as_str()));
        Err(diags)
    }
}

fn lower_expr(
    expr: &Expr,
    functions: &HashMap<&str, &Function>,
    diags: &mut Vec<Diagnostic>,
) -> Option<hir::Expr> {
    match expr {
        Expr::Int(value, span) => Some(hir::Expr {
            kind: hir::ExprKind::Int(*value),
            ty: Ty::Int,
            span: *span,
        }),
        Expr::Str(value, span) => Some(hir::Expr {
            kind: hir::ExprKind::Str(value.clone()),
            ty: Ty::Str,
            span: *span,
        }),
        Expr::Ident(name, span) => {
            diags.push(
                Diagnostic::new(Code::Name, *span, format!("unknown value `{name}`"))
                    .with_hint("only literals and function calls are supported in M0"),
            );
            None
        }
        Expr::Call(call) => lower_call(call, functions, diags),
    }
}

fn lower_call(
    call: &ast::Call,
    functions: &HashMap<&str, &Function>,
    diags: &mut Vec<Diagnostic>,
) -> Option<hir::Expr> {
    let lowered_args: Vec<Option<hir::Expr>> = call
        .args
        .iter()
        .map(|arg| lower_expr(arg, functions, diags))
        .collect();

    if call.callee == "print" {
        if call.args.len() != 1 {
            diags.push(Diagnostic::new(
                Code::Type,
                call.callee_span,
                format!("`print` expects 1 argument, found {}", call.args.len()),
            ));
            return None;
        }
        let arg = lowered_args.into_iter().next().flatten()?;
        if arg.ty != Ty::Str {
            diags.push(
                Diagnostic::new(
                    Code::Type,
                    arg.span,
                    format!("argument 1 of `print` must be Str, found {}", arg.ty.name()),
                )
                .with_hint("M0 `print` accepts a string literal"),
            );
            return None;
        }
        return Some(hir::Expr {
            kind: hir::ExprKind::Call(hir::Call {
                callee: Callee::Print,
                args: vec![arg],
            }),
            ty: Ty::None,
            span: call.span,
        });
    }

    let known = functions.contains_key(call.callee.as_str());
    if !known {
        diags.push(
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
    } else if !call.args.is_empty() {
        diags.push(
            Diagnostic::new(
                Code::Type,
                call.callee_span,
                format!(
                    "function `{}` expects 0 arguments, found {}",
                    call.callee,
                    call.args.len()
                ),
            )
            .with_hint("M0 functions take no parameters"),
        );
    }

    if !known {
        return None;
    }
    let args = lowered_args.into_iter().collect::<Option<Vec<_>>>()?;
    Some(hir::Expr {
        kind: hir::ExprKind::Call(hir::Call {
            callee: Callee::Function(call.callee.clone()),
            args,
        }),
        ty: Ty::None,
        span: call.span,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use crate::parser;

    fn resolve_str(source: &str) -> Result<hir::Program, Vec<Diagnostic>> {
        let tokens = lexer::lex(source).unwrap_or_else(|e| panic!("lex failed: {e:?}"));
        let program = parser::parse(&tokens).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
        resolve(&program)
    }

    #[test]
    fn lowers_hello_to_hir() {
        let hir = resolve_str("def main():\n    print(\"hello\")\n").unwrap();
        assert_eq!(hir.functions.len(), 1);
        assert_eq!(hir.functions[0].name, "main");
        assert_eq!(hir.functions[0].body.len(), 1);
        match &hir.functions[0].body[0] {
            hir::Stmt::Expr(expr) => {
                assert_eq!(expr.ty, Ty::None);
                match &expr.kind {
                    hir::ExprKind::Call(call) => {
                        assert_eq!(call.callee, Callee::Print);
                        assert_eq!(call.args.len(), 1);
                        assert_eq!(call.args[0].ty, Ty::Str);
                    }
                    other => panic!("unexpected expr: {other:?}"),
                }
            }
            other => panic!("unexpected stmt: {other:?}"),
        }
    }

    #[test]
    fn reports_missing_main() {
        let diags = resolve_str("def helper():\n    return\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("main"))
        );
    }

    #[test]
    fn reports_unknown_function() {
        let diags = resolve_str("def main():\n    nope()\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("nope"))
        );
    }

    #[test]
    fn reports_print_arity_and_type() {
        let diags = resolve_str("def main():\n    print()\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("1 argument"))
        );
        let diags = resolve_str("def main():\n    print(1)\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("found Int"))
        );
    }

    #[test]
    fn reports_duplicate_and_builtin_redefinition() {
        let diags =
            resolve_str("def main():\n    return\n\ndef main():\n    return\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("duplicate"))
        );
        let diags =
            resolve_str("def print():\n    return\n\ndef main():\n    return\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Name && d.message.contains("builtin"))
        );
    }

    #[test]
    fn reports_unknown_value_and_collects_sorted() {
        let diags = resolve_str("def main():\n    print(x)\n    nope()\n").unwrap_err();
        assert_eq!(diags.len(), 2);
        assert!(diags[0].span < diags[1].span);
    }

    #[test]
    fn allows_user_function_calls_without_arguments() {
        let hir =
            resolve_str("def helper():\n    print(\"hi\")\n\ndef main():\n    helper()\n").unwrap();
        assert_eq!(hir.functions.len(), 2);
    }
}
