//! M1 name resolution and type checking, lowering AST to typed HIR.
//!
//! Scoping rules (M1):
//! - Functions are resolved in two passes so calls may appear before the
//!   definition and recursion works.
//! - Parameters require type annotations; an omitted return annotation means
//!   `None`.
//! - Local bindings are declared by their first assignment in a block and are
//!   mutable by default. Assigning to a name visible in an enclosing scope
//!   reassigns that variable; there is no local shadowing (except that a
//!   `for` loop variable introduces a fresh binding in its own loop scope).
//! - Types never change after declaration (no implicit conversions).
//! - A non-`None` function must return on every path; loops are not treated as
//!   definitely returning.

use std::collections::HashMap;

use crate::ast::{self, BinOp as AstBinOp, Expr, Program, Stmt, TypeAnn, UnaryOp as AstUnaryOp};
use crate::diag::{Code, Diagnostic, Span};
use crate::hir::{self, BinOp, Callee, FunctionId, LocalId, Ty, UnaryOp};

struct FuncSig {
    name: String,
    params: Vec<Ty>,
    ret_ty: Ty,
    name_span: Span,
    param_spans: Vec<Span>,
    ret_span: Option<Span>,
}

/// Resolve names and check types, returning a typed HIR program or every
/// diagnostic found, sorted by source location.
pub fn resolve(program: &Program, source_name: &str) -> Result<hir::Program, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let mut sigs: Vec<FuncSig> = Vec::with_capacity(program.functions.len());
    let mut by_name: HashMap<String, FunctionId> = HashMap::new();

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
        } else if by_name.contains_key(&function.name) {
            diags.push(
                Diagnostic::new(
                    Code::Name,
                    function.name_span,
                    format!("duplicate function `{}`", function.name),
                )
                .with_hint("function names must be unique"),
            );
        } else {
            by_name.insert(function.name.clone(), sigs.len() as FunctionId);
        }

        let ret_ty = match &function.ret {
            Some(ann) => resolve_type(ann, &mut diags),
            None => Ty::None,
        };
        let mut params = Vec::new();
        let mut param_spans = Vec::new();
        for param in &function.params {
            let ty = resolve_type(&param.ty, &mut diags);
            if ty == Ty::None {
                diags.push(
                    Diagnostic::new(
                        Code::Type,
                        param.ty.span,
                        format!("parameter `{}` cannot have type None", param.name),
                    )
                    .with_hint("use `Int`, `Bool`, or `Str`"),
                );
            }
            params.push(ty);
            param_spans.push(param.name_span);
        }
        sigs.push(FuncSig {
            name: function.name.clone(),
            params,
            ret_ty,
            name_span: function.name_span,
            param_spans,
            ret_span: function.ret.as_ref().map(|ann| ann.span),
        });
    }

    let Some(&main_id) = by_name.get("main") else {
        diags.push(
            Diagnostic::new(Code::Name, Span::new(1, 1), "missing `main` function")
                .with_hint("define `def main():`"),
        );
        return Err(diags);
    };
    let main_sig = &sigs[main_id as usize];
    if !main_sig.params.is_empty() {
        diags.push(
            Diagnostic::new(
                Code::Name,
                main_sig.param_spans[0],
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

    let mut hir_functions = Vec::new();
    for (index, function) in program.functions.iter().enumerate() {
        let sig = &sigs[index];
        let diagnostics_before = diags.len();
        let mut ctx = FnCtx {
            ret_ty: sig.ret_ty,
            locals: Vec::new(),
            scopes: Vec::new(),
            loop_depth: 0,
            loop_counter: 0,
            diags: &mut diags,
            by_name: &by_name,
            sigs: &sigs,
        };

        let mut param_ids = Vec::new();
        let mut param_scope = HashMap::new();
        for (param_ast, &ty) in function.params.iter().zip(&sig.params) {
            if param_scope.contains_key(&param_ast.name) {
                ctx.diags.push(
                    Diagnostic::new(
                        Code::Name,
                        param_ast.name_span,
                        format!("duplicate parameter `{}`", param_ast.name),
                    )
                    .with_hint("parameter names must be unique"),
                );
                continue;
            }
            let id = ctx.locals.len() as LocalId;
            ctx.locals.push(hir::Local {
                name: param_ast.name.clone(),
                ty,
                span: param_ast.name_span,
            });
            param_scope.insert(param_ast.name.clone(), id);
            param_ids.push(id);
        }
        ctx.scopes.push(param_scope);
        let body = ctx.resolve_stmts(&function.body);
        let locals = ctx.locals;
        let loop_counter = ctx.loop_counter;
        let _ = loop_counter;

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

        hir_functions.push(hir::Function {
            name: function.name.clone(),
            params: param_ids,
            ret_ty: sig.ret_ty,
            locals,
            body,
        });
    }

    if diags.is_empty() {
        Ok(hir::Program {
            source_name: source_name.to_string(),
            functions: hir_functions,
            main: main_id,
        })
    } else {
        diags.sort_by_key(|d| (d.span, d.code.as_str()));
        Err(diags)
    }
}

struct FnCtx<'a> {
    ret_ty: Ty,
    locals: Vec<hir::Local>,
    scopes: Vec<HashMap<String, LocalId>>,
    loop_depth: usize,
    loop_counter: u32,
    diags: &'a mut Vec<Diagnostic>,
    by_name: &'a HashMap<String, FunctionId>,
    sigs: &'a [FuncSig],
}

impl FnCtx<'_> {
    fn lookup(&self, name: &str) -> Option<LocalId> {
        for scope in self.scopes.iter().rev() {
            if let Some(id) = scope.get(name) {
                return Some(*id);
            }
        }
        None
    }

    fn declare(&mut self, name: &str, ty: Ty, span: Span) -> LocalId {
        let id = self.locals.len() as LocalId;
        self.locals.push(hir::Local {
            name: name.to_string(),
            ty,
            span,
        });
        self.scopes
            .last_mut()
            .expect("scope stack is never empty")
            .insert(name.to_string(), id);
        id
    }

    fn resolve_block(&mut self, stmts: &[Stmt]) -> Vec<hir::Stmt> {
        self.scopes.push(HashMap::new());
        let out = self.resolve_stmts(stmts);
        self.scopes.pop();
        out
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
                value,
            } => {
                let expr = self.resolve_expr(value)?;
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
                if let Some(id) = self.lookup(name) {
                    let existing_ty = self.locals[id as usize].ty;
                    if existing_ty != expr.ty {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                *name_span,
                                format!(
                                    "cannot assign `{}` to variable `{name}` of type `{}`",
                                    expr.ty.name(),
                                    existing_ty.name()
                                ),
                            )
                            .with_hint("variables have a fixed type once declared"),
                        );
                        return None;
                    }
                    Some(hir::Stmt::Assign { local: id, expr })
                } else {
                    let id = self.declare(name, expr.ty, *name_span);
                    Some(hir::Stmt::Assign { local: id, expr })
                }
            }
            Stmt::Expr(expr) => Some(hir::Stmt::Expr(self.resolve_expr(expr)?)),
            Stmt::Return { value, span } => match self.ret_ty {
                Ty::None => {
                    if let Some(expr) = value {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                expr.span(),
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
                                    expected.name()
                                ),
                            )
                            .with_hint("write `return <expr>`"),
                        );
                        None
                    }
                    Some(expr_ast) => {
                        let expr = self.resolve_expr(expr_ast)?;
                        if expr.ty != expected {
                            self.diags.push(
                                Diagnostic::new(
                                    Code::Type,
                                    expr.span,
                                    format!(
                                        "return value has type `{}`, expected `{}`",
                                        expr.ty.name(),
                                        expected.name()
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
                let cond = self.resolve_expr(cond);
                if let Some(cond_expr) = &cond
                    && cond_expr.ty != Ty::Bool
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            cond_expr.span,
                            format!(
                                "`if` condition must be Bool, found `{}`",
                                cond_expr.ty.name()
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
            Stmt::While { cond, body } => {
                let cond = self.resolve_expr(cond);
                if let Some(cond_expr) = &cond
                    && cond_expr.ty != Ty::Bool
                {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            cond_expr.span,
                            format!(
                                "`while` condition must be Bool, found `{}`",
                                cond_expr.ty.name()
                            ),
                        )
                        .with_hint("comparisons and boolean operators produce Bool"),
                    );
                }
                self.loop_depth += 1;
                let lowered_body = self.resolve_block(body);
                self.loop_depth -= 1;
                cond.filter(|c| c.ty == Ty::Bool)
                    .map(|cond| hir::Stmt::While {
                        cond,
                        body: lowered_body,
                    })
            }
            Stmt::For {
                var,
                var_span,
                start,
                end,
                body,
            } => {
                let start = self.resolve_expr(start);
                let end = self.resolve_expr(end);
                for (expr, which) in [(&start, "start"), (&end, "end")] {
                    if let Some(e) = expr
                        && e.ty != Ty::Int
                    {
                        self.diags.push(
                            Diagnostic::new(
                                Code::Type,
                                e.span,
                                format!("`for` range {which} must be Int, found `{}`", e.ty.name()),
                            )
                            .with_hint("ranges use Int bounds, e.g. `0..n`"),
                        );
                    }
                }
                self.scopes.push(HashMap::new());
                let var_id = self.declare(var, Ty::Int, *var_span);
                self.loop_depth += 1;
                let lowered_body = self.resolve_stmts(body);
                self.loop_depth -= 1;
                self.scopes.pop();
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
                        body: lowered_body,
                        loop_id,
                    }),
                    _ => None,
                }
            }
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
        }
    }

    fn resolve_expr(&mut self, expr: &Expr) -> Option<hir::Expr> {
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
                    let ty = self.locals[id as usize].ty;
                    Some(hir::Expr {
                        kind: hir::ExprKind::Local(id),
                        ty,
                        span: *span,
                    })
                } else if name == "print" || self.by_name.contains_key(name) {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Name,
                            *span,
                            format!("function `{name}` is not a value"),
                        )
                        .with_hint(format!("call it with `{name}(...)`")),
                    );
                    None
                } else {
                    self.diags.push(
                        Diagnostic::new(Code::Name, *span, format!("unknown variable `{name}`"))
                            .with_hint("assign to it before use"),
                    );
                    None
                }
            }
            Expr::Unary { op, op_span, expr } => {
                let inner = self.resolve_expr(expr)?;
                let (op, result_ty, expected) = match op {
                    AstUnaryOp::Neg => (UnaryOp::Neg, Ty::Int, Ty::Int),
                    AstUnaryOp::Not => (UnaryOp::Not, Ty::Bool, Ty::Bool),
                };
                if inner.ty != expected {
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
                                expected.name(),
                                inner.ty.name()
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
                let lhs_hir = self.resolve_expr(lhs)?;
                let rhs_hir = self.resolve_expr(rhs)?;
                let op = map_binop(*op);
                let result_ty = self.check_binary(op, &lhs_hir, &rhs_hir, *op_span)?;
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
            Expr::Call(call) => self.resolve_call(call),
        }
    }

    fn check_binary(
        &mut self,
        op: BinOp,
        lhs: &hir::Expr,
        rhs: &hir::Expr,
        op_span: Span,
    ) -> Option<Ty> {
        let (l, r) = (lhs.ty, rhs.ty);
        let sym = op.symbol();
        match op {
            BinOp::And | BinOp::Or => {
                if l == Ty::Bool && r == Ty::Bool {
                    Some(Ty::Bool)
                } else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires Bool operands, found `{}` and `{}`",
                                l.name(),
                                r.name()
                            ),
                        )
                        .with_hint("no implicit conversions"),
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
                                "operator `+` cannot be applied to `{}` and `{}`",
                                l.name(),
                                r.name()
                            ),
                        )
                        .with_hint("`+` adds Ints or concatenates two Str values"),
                    );
                    None
                }
            },
            BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
                if l == Ty::Int && r == Ty::Int {
                    Some(Ty::Int)
                } else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires Int operands, found `{}` and `{}`",
                                l.name(),
                                r.name()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    None
                }
            }
            BinOp::Eq | BinOp::Ne => {
                if l == r {
                    Some(Ty::Bool)
                } else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires operands of the same type, found `{}` and `{}`",
                                l.name(),
                                r.name()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                    None
                }
            }
            BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                if l == Ty::Int && r == Ty::Int {
                    Some(Ty::Bool)
                } else {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            op_span,
                            format!(
                                "operator `{sym}` requires Int operands, found `{}` and `{}`",
                                l.name(),
                                r.name()
                            ),
                        )
                        .with_hint("Str and Bool only support `==` and `!=`"),
                    );
                    None
                }
            }
        }
    }

    fn resolve_call(&mut self, call: &ast::Call) -> Option<hir::Expr> {
        let lowered_args: Option<Vec<hir::Expr>> =
            call.args.iter().map(|arg| self.resolve_expr(arg)).collect();

        if call.callee == "print" {
            let Some(args) = lowered_args else {
                return None;
            };
            if args.len() != 1 {
                self.diags.push(Diagnostic::new(
                    Code::Type,
                    call.callee_span,
                    format!("`print` expects 1 argument, found {}", call.args.len()),
                ));
                return None;
            }
            if args[0].ty == Ty::None {
                self.diags.push(
                    Diagnostic::new(
                        Code::Type,
                        args[0].span,
                        "argument 1 of `print` cannot have type None",
                    )
                    .with_hint("`print` accepts an Int, Bool, or Str value"),
                );
                return None;
            }
            return Some(hir::Expr {
                kind: hir::ExprKind::Call {
                    callee: Callee::Print,
                    args,
                },
                ty: Ty::None,
                span: call.span,
            });
        }

        if call.callee == "main" {
            self.diags.push(
                Diagnostic::new(Code::Name, call.callee_span, "`main` cannot be called")
                    .with_hint("call a helper function instead"),
            );
            return None;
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
        let sig = &self.sigs[id as usize];
        if sig.params.len() != call.args.len() {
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
        }
        let args = lowered_args?;
        if sig.params.len() == args.len() {
            for (index, (arg, &expected)) in args.iter().zip(sig.params.iter()).enumerate() {
                if arg.ty != expected {
                    self.diags.push(
                        Diagnostic::new(
                            Code::Type,
                            arg.span,
                            format!(
                                "argument {} of `{}` must be `{}`, found `{}`",
                                index + 1,
                                call.callee,
                                expected.name(),
                                arg.ty.name()
                            ),
                        )
                        .with_hint("no implicit conversions"),
                    );
                }
            }
        }
        Some(hir::Expr {
            kind: hir::ExprKind::Call {
                callee: Callee::Function(id),
                args,
            },
            ty: sig.ret_ty,
            span: call.span,
        })
    }
}

fn resolve_type(ann: &TypeAnn, diags: &mut Vec<Diagnostic>) -> Ty {
    match ann.name.as_str() {
        "Int" => Ty::Int,
        "Bool" => Ty::Bool,
        "Str" => Ty::Str,
        "None" => Ty::None,
        other => {
            diags.push(
                Diagnostic::new(Code::Type, ann.span, format!("unknown type `{other}`"))
                    .with_hint("expected `Int`, `Bool`, `Str`, or `None`"),
            );
            Ty::Int
        }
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

fn always_returns(stmts: &[hir::Stmt]) -> bool {
    for stmt in stmts {
        let returns = match stmt {
            hir::Stmt::Return { .. } => true,
            hir::Stmt::If {
                then_body,
                else_body: Some(else_body),
                ..
            } => always_returns(then_body) && always_returns(else_body),
            _ => false,
        };
        if returns {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer;
    use crate::parser;

    fn resolve_str(source: &str) -> Result<hir::Program, Vec<Diagnostic>> {
        let tokens = lexer::lex(source).unwrap_or_else(|e| panic!("lex failed: {e:?}"));
        let program = parser::parse(&tokens).unwrap_or_else(|e| panic!("parse failed: {e:?}"));
        resolve(&program, "<test>")
    }

    #[test]
    fn lowers_hello_to_hir() {
        let hir = resolve_str("def main():\n    print(\"hello\")\n").unwrap();
        assert_eq!(hir.functions.len(), 1);
        assert_eq!(hir.functions[0].name, "main");
        assert_eq!(hir.main, 0);
        match &hir.functions[0].body[0] {
            hir::Stmt::Expr(expr) => {
                assert_eq!(expr.ty, Ty::None);
                match &expr.kind {
                    hir::ExprKind::Call { callee, args } => {
                        assert_eq!(*callee, Callee::Print);
                        assert_eq!(args.len(), 1);
                        assert_eq!(args[0].ty, Ty::Str);
                    }
                    other => panic!("unexpected expr: {other:?}"),
                }
            }
            other => panic!("unexpected stmt: {other:?}"),
        }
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
        let call = match &hir.functions[1].body[0] {
            hir::Stmt::Expr(expr) => &expr.kind,
            other => panic!("unexpected stmt: {other:?}"),
        };
        match call {
            hir::ExprKind::Call { args, .. } => match &args[0].kind {
                hir::ExprKind::Call { callee, .. } => {
                    assert_eq!(*callee, Callee::Function(0));
                }
                other => panic!("unexpected arg: {other:?}"),
            },
            other => panic!("unexpected expr: {other:?}"),
        }
    }

    #[test]
    fn infers_local_types_and_checks_reassignment() {
        let hir = resolve_str("def main():\n    x = 1\n    x = x + 2\n    print(x)\n").unwrap();
        assert_eq!(hir.functions[0].locals.len(), 1);
        assert_eq!(hir.functions[0].locals[0].name, "x");
        assert_eq!(hir.functions[0].locals[0].ty, Ty::Int);

        let diags = resolve_str("def main():\n    x = 1\n    x = \"s\"\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("cannot assign"))
        );
    }

    #[test]
    fn checks_operator_and_condition_types() {
        let diags = resolve_str("def main():\n    x = 1 + \"s\"\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("cannot be applied"))
        );
        let diags = resolve_str("def main():\n    if 1:\n        print(\"x\")\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("must be Bool"))
        );
        let diags = resolve_str("def main():\n    print(\"a\" < \"b\")\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.code == Code::Type && d.message.contains("Int operands"))
        );
    }

    #[test]
    fn reports_missing_return_and_break_outside_loop() {
        let diags =
            resolve_str("def f() -> Int:\n    print(1)\n\ndef main():\n    f()\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("can finish without returning"))
        );
        let diags = resolve_str("def main():\n    break\n").unwrap_err();
        assert!(diags.iter().any(|d| d.code == Code::Control));
    }

    #[test]
    fn reports_missing_main_and_call_errors() {
        let diags = resolve_str("def helper():\n    return\n").unwrap_err();
        assert!(diags.iter().any(|d| d.message.contains("main")));
        let diags = resolve_str("def main():\n    nope()\n").unwrap_err();
        assert!(diags.iter().any(|d| d.message.contains("nope")));
        let diags = resolve_str("def main():\n    print()\n").unwrap_err();
        assert!(diags.iter().any(|d| d.message.contains("1 argument")));
        let diags = resolve_str("def main():\n    print()\n    print()\n").unwrap_err();
        assert_eq!(diags.len(), 2);
    }

    #[test]
    fn rejects_calling_main_and_bad_main_signature() {
        let diags = resolve_str("def main():\n    main()\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("`main` cannot be called"))
        );
        let diags = resolve_str("def main(x: Int):\n    return\n").unwrap_err();
        assert!(
            diags
                .iter()
                .any(|d| d.message.contains("must take no parameters"))
        );
        let diags = resolve_str("def main() -> Int:\n    return 1\n").unwrap_err();
        assert!(diags.iter().any(|d| d.message.contains("must return None")));
    }

    #[test]
    fn resolves_for_loop_and_short_circuit_shapes() {
        let hir = resolve_str(
            "def main():\n    total = 0\n    for i in 0..3:\n        total = total + i\n    if True and False or not True:\n        print(total)\n",
        )
        .unwrap();
        let f = &hir.functions[0];
        assert_eq!(f.locals.len(), 2);
        assert_eq!(f.locals[1].name, "i");
    }
}
