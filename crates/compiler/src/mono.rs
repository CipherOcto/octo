//! Monomorphization of generic function templates (D111).
//!
//! The resolver type-checks generic templates with `Ty::Param` placeholders
//! and records generic call sites as calls to the template's HIR function id.
//! This pass substitutes each template's type arguments, recursively
//! instantiates callees, and emits only concrete `hir::Function`s so every
//! downstream stage sees concrete types.

use std::collections::{HashMap, VecDeque};

use crate::diag::{Code, Diagnostic, Span};
use crate::hir::{self, Callee, FunctionId, Ty};

const MAX_INSTANCE_DEPTH: usize = 16;
const MAX_INSTANCES: usize = 256;

/// Structurally unify a template type pattern with an actual type, extending
/// `subst`. Conflicts are reported as `Err(())`; callers decide diagnostics.
pub(crate) fn unify_pattern(
    pattern: &Ty,
    actual: &Ty,
    subst: &mut HashMap<String, Ty>,
) -> Result<(), ()> {
    match (pattern, actual) {
        (Ty::Param(name), actual) => {
            if *actual == Ty::None {
                return Err(());
            }
            if let Some(existing) = subst.get(name) {
                if existing == actual { Ok(()) } else { Err(()) }
            } else {
                subst.insert(name.clone(), actual.clone());
                Ok(())
            }
        }
        (Ty::List(pattern), Ty::List(actual)) | (Ty::Option(pattern), Ty::Option(actual)) => {
            unify_pattern(pattern, actual, subst)
        }
        (Ty::Result(pattern_ok, pattern_err), Ty::Result(actual_ok, actual_err)) => {
            unify_pattern(pattern_ok, actual_ok, subst)?;
            unify_pattern(pattern_err, actual_err, subst)
        }
        (Ty::Vector(pattern_elem, pattern_lanes), Ty::Vector(actual_elem, actual_lanes))
            if pattern_lanes == actual_lanes =>
        {
            unify_pattern(pattern_elem, actual_elem, subst)
        }
        (pattern, actual) if pattern == actual => Ok(()),
        _ => Err(()),
    }
}

/// Monomorphize a resolved HIR program. Programs without generic templates
/// are returned unchanged, preserving snapshots and function ids.
pub(crate) fn monomorphize(program: hir::Program) -> Result<hir::Program, Vec<Diagnostic>> {
    if program
        .functions
        .iter()
        .all(|function| function.type_params.is_empty())
    {
        return Ok(program);
    }
    let mut mono = Mono::new(&program);
    match mono.run(&program) {
        Ok(program) => Ok(program),
        Err(diagnostic) => Err(vec![diagnostic]),
    }
}

struct PendingInstance {
    new_id: FunctionId,
    template_id: FunctionId,
    subst: HashMap<String, Ty>,
    depth: usize,
    name: String,
    symbol: String,
}

struct Mono {
    templates: Vec<Option<hir::Function>>,
    old_to_new: HashMap<FunctionId, FunctionId>,
    slots: Vec<Option<hir::Function>>,
    pending: VecDeque<PendingInstance>,
    instances: HashMap<(FunctionId, Vec<Ty>), FunctionId>,
    seen_symbols: HashMap<String, Span>,
    instance_count: usize,
}

impl Mono {
    fn new(program: &hir::Program) -> Self {
        let mut templates = vec![None; program.functions.len()];
        let mut old_to_new = HashMap::new();
        let mut concrete_order = Vec::new();
        let mut slots = Vec::new();
        let mut seen_symbols = HashMap::new();
        for (old_id, function) in program.functions.iter().enumerate() {
            seen_symbols.insert(function.symbol.clone(), Span::new(1, 1));
            if function.type_params.is_empty() {
                let new_id = slots.len() as FunctionId;
                old_to_new.insert(old_id as FunctionId, new_id);
                slots.push(None);
                concrete_order.push((old_id as FunctionId, new_id));
            } else {
                templates[old_id] = Some(function.clone());
            }
        }
        Self {
            templates,
            old_to_new,
            slots,
            pending: VecDeque::new(),
            instances: HashMap::new(),
            seen_symbols,
            instance_count: 0,
        }
    }

    fn run(&mut self, program: &hir::Program) -> Result<hir::Program, Diagnostic> {
        // Reserve the non-template slot ordering first, then rewrite every
        // concrete function (discovering generic instances) and drain the
        // pending-instance worklist in deterministic discovery order.
        let mut concrete = Vec::new();
        for (old_id, function) in program.functions.iter().enumerate() {
            let old_id = old_id as FunctionId;
            if self.old_to_new.contains_key(&old_id) {
                concrete.push((old_id, function.clone()));
            }
        }
        for (old_id, function) in concrete {
            let new_id = self.old_to_new[&old_id];
            let rewritten =
                self.rewrite_function(function, &HashMap::new(), None, 0, Span::new(1, 1))?;
            self.slots[new_id as usize] = Some(rewritten);
        }
        while let Some(pending) = self.pending.pop_front() {
            let template = self.templates[pending.template_id as usize]
                .as_ref()
                .expect("pending instance references a template")
                .clone();
            let rewritten = self.rewrite_function(
                template,
                &pending.subst,
                Some((pending.name, pending.symbol)),
                pending.depth,
                Span::new(1, 1),
            )?;
            self.slots[pending.new_id as usize] = Some(rewritten);
        }
        let mut functions = Vec::with_capacity(self.slots.len());
        for (index, slot) in self.slots.iter().enumerate() {
            let Some(function) = slot else {
                return Err(Diagnostic::new(
                    Code::Name,
                    Span::new(1, 1),
                    format!("internal error: monomorphized function slot {index} is empty"),
                ));
            };
            functions.push(function.clone());
        }
        let remap = |id: FunctionId| -> Result<FunctionId, Diagnostic> {
            self.old_to_new.get(&id).copied().ok_or_else(|| {
                Diagnostic::new(
                    Code::Name,
                    Span::new(1, 1),
                    "internal error: function id was not remapped by monomorphization",
                )
            })
        };
        let main = remap(program.main)?;
        let mut tests = Vec::with_capacity(program.tests.len());
        for test in &program.tests {
            let mut test = test.clone();
            test.function = remap(test.function)?;
            tests.push(test);
        }
        Ok(hir::Program {
            sources: program.sources.clone(),
            structs: program.structs.clone(),
            enums: program.enums.clone(),
            constants: program.constants.clone(),
            functions,
            externs: program.externs.clone(),
            main,
            tests,
        })
    }

    fn rewrite_function(
        &mut self,
        mut function: hir::Function,
        subst: &HashMap<String, Ty>,
        instance: Option<(String, String)>,
        depth: usize,
        _span: Span,
    ) -> Result<hir::Function, Diagnostic> {
        if let Some((name, symbol)) = instance {
            function.name = name;
            function.symbol = symbol;
            function.type_params.clear();
            function.export_abi = None;
        }
        function.ret_ty = function.ret_ty.substitute(subst);
        for local in &mut function.locals {
            local.ty = local.ty.substitute(subst);
        }
        function.requires = self.rewrite_clauses(function.requires, subst, depth)?;
        function.ensures = self.rewrite_clauses(function.ensures, subst, depth)?;
        function.body = self.rewrite_stmts(function.body, subst, depth)?;
        Ok(function)
    }

    fn rewrite_clauses(
        &mut self,
        clauses: Vec<hir::Clause>,
        subst: &HashMap<String, Ty>,
        depth: usize,
    ) -> Result<Vec<hir::Clause>, Diagnostic> {
        let mut out = Vec::with_capacity(clauses.len());
        for clause in clauses {
            out.push(hir::Clause {
                span: clause.span,
                text: clause.text,
                expr: self.rewrite_expr(clause.expr, subst, depth)?,
            });
        }
        Ok(out)
    }

    fn rewrite_stmts(
        &mut self,
        stmts: Vec<hir::Stmt>,
        subst: &HashMap<String, Ty>,
        depth: usize,
    ) -> Result<Vec<hir::Stmt>, Diagnostic> {
        let mut out = Vec::with_capacity(stmts.len());
        for stmt in stmts {
            out.push(self.rewrite_stmt(stmt, subst, depth)?);
        }
        Ok(out)
    }

    fn rewrite_stmt(
        &mut self,
        stmt: hir::Stmt,
        subst: &HashMap<String, Ty>,
        depth: usize,
    ) -> Result<hir::Stmt, Diagnostic> {
        Ok(match stmt {
            hir::Stmt::Block { locals, body } => hir::Stmt::Block {
                locals,
                body: self.rewrite_stmts(body, subst, depth)?,
            },
            hir::Stmt::Assign { local, expr, span } => hir::Stmt::Assign {
                local,
                expr: self.rewrite_expr(expr, subst, depth)?,
                span,
            },
            hir::Stmt::AssignPlace {
                target,
                value,
                span,
            } => hir::Stmt::AssignPlace {
                target: self.rewrite_expr(target, subst, depth)?,
                value: self.rewrite_expr(value, subst, depth)?,
                span,
            },
            hir::Stmt::CompoundAssign {
                target,
                op,
                value,
                span,
            } => hir::Stmt::CompoundAssign {
                target: self.rewrite_expr(target, subst, depth)?,
                op,
                value: self.rewrite_expr(value, subst, depth)?,
                span,
            },
            hir::Stmt::Swap {
                first,
                second,
                span,
            } => hir::Stmt::Swap {
                first: self.rewrite_expr(first, subst, depth)?,
                second: self.rewrite_expr(second, subst, depth)?,
                span,
            },
            hir::Stmt::ParallelAssign {
                targets,
                values,
                span,
            } => hir::Stmt::ParallelAssign {
                targets: targets
                    .into_iter()
                    .map(|target| self.rewrite_expr(target, subst, depth))
                    .collect::<Result<Vec<_>, _>>()?,
                values: values
                    .into_iter()
                    .map(|value| self.rewrite_expr(value, subst, depth))
                    .collect::<Result<Vec<_>, _>>()?,
                span,
            },
            hir::Stmt::Expr(expr) => hir::Stmt::Expr(self.rewrite_expr(expr, subst, depth)?),
            hir::Stmt::Return { value, span } => hir::Stmt::Return {
                value: value
                    .map(|value| self.rewrite_expr(value, subst, depth))
                    .transpose()?,
                span,
            },
            hir::Stmt::If {
                cond,
                then_body,
                else_body,
            } => hir::Stmt::If {
                cond: self.rewrite_expr(cond, subst, depth)?,
                then_body: self.rewrite_stmts(then_body, subst, depth)?,
                else_body: else_body
                    .map(|body| self.rewrite_stmts(body, subst, depth))
                    .transpose()?,
            },
            hir::Stmt::While {
                cond,
                invariants,
                body,
            } => hir::Stmt::While {
                cond: self.rewrite_expr(cond, subst, depth)?,
                invariants: self.rewrite_clauses(invariants, subst, depth)?,
                body: self.rewrite_stmts(body, subst, depth)?,
            },
            hir::Stmt::For {
                var,
                start,
                end,
                invariants,
                body,
                loop_id,
            } => hir::Stmt::For {
                var,
                start: self.rewrite_expr(start, subst, depth)?,
                end: self.rewrite_expr(end, subst, depth)?,
                invariants: self.rewrite_clauses(invariants, subst, depth)?,
                body: self.rewrite_stmts(body, subst, depth)?,
                loop_id,
            },
            hir::Stmt::ForList {
                var,
                iterable,
                invariants,
                body,
                loop_id,
            } => hir::Stmt::ForList {
                var,
                iterable: self.rewrite_expr(iterable, subst, depth)?,
                invariants: self.rewrite_clauses(invariants, subst, depth)?,
                body: self.rewrite_stmts(body, subst, depth)?,
                loop_id,
            },
            hir::Stmt::Match {
                scrutinee,
                arms,
                span,
            } => {
                let scrutinee = self.rewrite_expr(scrutinee, subst, depth)?;
                let mut new_arms = Vec::with_capacity(arms.len());
                for arm in arms {
                    new_arms.push(hir::MatchArm {
                        variant: arm.variant,
                        bindings: arm.bindings,
                        body: self.rewrite_stmts(arm.body, subst, depth)?,
                        span: arm.span,
                    });
                }
                hir::Stmt::Match {
                    scrutinee,
                    arms: new_arms,
                    span,
                }
            }
            hir::Stmt::Break(span) => hir::Stmt::Break(span),
            hir::Stmt::Continue(span) => hir::Stmt::Continue(span),
            hir::Stmt::Assert { cond, text, span } => hir::Stmt::Assert {
                cond: self.rewrite_expr(cond, subst, depth)?,
                text,
                span,
            },
        })
    }

    fn rewrite_expr(
        &mut self,
        expr: hir::Expr,
        subst: &HashMap<String, Ty>,
        depth: usize,
    ) -> Result<hir::Expr, Diagnostic> {
        let hir::Expr { kind, ty, span } = expr;
        let ty = ty.substitute(subst);
        let kind = match kind {
            hir::ExprKind::Int(value) => hir::ExprKind::Int(value),
            hir::ExprKind::Bool(value) => hir::ExprKind::Bool(value),
            hir::ExprKind::Str(value) => hir::ExprKind::Str(value),
            hir::ExprKind::Local(id) => hir::ExprKind::Local(id),
            hir::ExprKind::Unary { op, expr } => hir::ExprKind::Unary {
                op,
                expr: Box::new(self.rewrite_expr(*expr, subst, depth)?),
            },
            hir::ExprKind::Binary { op, lhs, rhs } => hir::ExprKind::Binary {
                op,
                lhs: Box::new(self.rewrite_expr(*lhs, subst, depth)?),
                rhs: Box::new(self.rewrite_expr(*rhs, subst, depth)?),
            },
            hir::ExprKind::Call {
                callee,
                type_args,
                args,
            } => {
                let explicit: Vec<Ty> = type_args
                    .into_iter()
                    .map(|type_arg| type_arg.substitute(subst))
                    .collect();
                let mut new_args = Vec::with_capacity(args.len());
                for arg in args {
                    new_args.push(self.rewrite_expr(arg, subst, depth)?);
                }
                let callee = match callee {
                    Callee::Function(id) => {
                        if self
                            .templates
                            .get(id as usize)
                            .and_then(|t| t.as_ref())
                            .is_some()
                        {
                            let template = self.templates[id as usize]
                                .as_ref()
                                .expect("checked template")
                                .clone();
                            if template.params.len() != new_args.len() {
                                return Err(Diagnostic::new(
                                    Code::Type,
                                    span,
                                    format!(
                                        "internal error: generic `{}` arity changed during monomorphization",
                                        template.name
                                    ),
                                ));
                            }
                            let mut callee_subst: HashMap<String, Ty> = if explicit.is_empty() {
                                let mut initial = HashMap::new();
                                let mut expected_subst = initial.clone();
                                if unify_pattern(&template.ret_ty, &ty, &mut expected_subst).is_ok()
                                {
                                    initial = expected_subst;
                                }
                                initial
                            } else {
                                if explicit.len() != template.type_params.len() {
                                    return Err(Diagnostic::new(
                                        Code::Type,
                                        span,
                                        format!(
                                            "internal error: explicit type argument count changed during monomorphization of `{}`",
                                            template.name
                                        ),
                                    ));
                                }
                                template
                                    .type_params
                                    .iter()
                                    .cloned()
                                    .zip(explicit.iter().cloned())
                                    .collect()
                            };
                            for (param_id, arg) in template.params.iter().zip(&new_args) {
                                let pattern = &template.locals[*param_id as usize].ty;
                                if unify_pattern(pattern, &arg.ty, &mut callee_subst).is_err() {
                                    let expected = pattern.substitute(&callee_subst);
                                    return Err(Diagnostic::new(
                                        Code::Type,
                                        arg.span,
                                        format!(
                                            "argument of `{}` must be `{}`, found `{}`",
                                            template.name,
                                            expected.display(),
                                            arg.ty.display()
                                        ),
                                    )
                                    .with_hint("no implicit conversions"));
                                }
                            }
                            let mut type_args = Vec::with_capacity(template.type_params.len());
                            for type_param in &template.type_params {
                                let Some(arg_ty) = callee_subst.get(type_param).cloned() else {
                                    return Err(Diagnostic::new(
                                        Code::Name,
                                        span,
                                        format!(
                                            "cannot infer type parameter `{type_param}` for generic function `{}`",
                                            template.name
                                        ),
                                    )
                                    .with_hint(format!(
                                        "pass an argument whose type determines `{type_param}`, annotate the result type, or pass explicit `[...]` type arguments"
                                    )));
                                };
                                if arg_ty.contains_param() {
                                    return Err(Diagnostic::new(
                                        Code::Name,
                                        span,
                                        format!(
                                            "internal error: unsubstituted type parameter `{type_param}` in instantiation of `{}`",
                                            template.name
                                        ),
                                    ));
                                }
                                type_args.push(arg_ty);
                            }
                            Callee::Function(self.instantiate(id, type_args, span, depth)?)
                        } else {
                            let new_id = *self.old_to_new.get(&id).ok_or_else(|| {
                                Diagnostic::new(
                                    Code::Name,
                                    Span::new(1, 1),
                                    "internal error: call target was not remapped by monomorphization",
                                )
                            })?;
                            Callee::Function(new_id)
                        }
                    }
                    other => other,
                };
                hir::ExprKind::Call {
                    callee,
                    type_args: Vec::new(),
                    args: new_args,
                }
            }
            hir::ExprKind::ReverseCall {
                callee,
                receiver,
                operand,
            } => hir::ExprKind::ReverseCall {
                callee: *self.old_to_new.get(&callee).ok_or_else(|| {
                    Diagnostic::new(
                        Code::Name,
                        Span::new(1, 1),
                        "internal error: reverse call target was not remapped by monomorphization",
                    )
                })?,
                receiver: Box::new(self.rewrite_expr(*receiver, subst, depth)?),
                operand: Box::new(self.rewrite_expr(*operand, subst, depth)?),
            },
            hir::ExprKind::ShortCircuitReverseCall {
                callee,
                receiver,
                operand,
                op,
            } => hir::ExprKind::ShortCircuitReverseCall {
                callee: *self.old_to_new.get(&callee).ok_or_else(|| {
                    Diagnostic::new(
                        Code::Name,
                        Span::new(1, 1),
                        "internal error: reverse call target was not remapped by monomorphization",
                    )
                })?,
                receiver: Box::new(self.rewrite_expr(*receiver, subst, depth)?),
                operand: Box::new(self.rewrite_expr(*operand, subst, depth)?),
                op,
            },
            hir::ExprKind::Clone { expr } => hir::ExprKind::Clone {
                expr: Box::new(self.rewrite_expr(*expr, subst, depth)?),
            },
            hir::ExprKind::Field { base, field } => hir::ExprKind::Field {
                base: Box::new(self.rewrite_expr(*base, subst, depth)?),
                field,
            },
            hir::ExprKind::Index { base, index } => hir::ExprKind::Index {
                base: Box::new(self.rewrite_expr(*base, subst, depth)?),
                index: Box::new(self.rewrite_expr(*index, subst, depth)?),
            },
            hir::ExprKind::ListLit(items) => {
                let mut new_items = Vec::with_capacity(items.len());
                for item in items {
                    new_items.push(self.rewrite_expr(item, subst, depth)?);
                }
                hir::ExprKind::ListLit(new_items)
            }
            hir::ExprKind::StructLit {
                struct_name,
                fields,
            } => {
                let mut new_fields = Vec::with_capacity(fields.len());
                for field in fields {
                    new_fields.push(self.rewrite_expr(field, subst, depth)?);
                }
                hir::ExprKind::StructLit {
                    struct_name,
                    fields: new_fields,
                }
            }
            hir::ExprKind::EnumLit {
                ty: lit_ty,
                variant,
                fields,
            } => {
                let mut new_fields = Vec::with_capacity(fields.len());
                for field in fields {
                    new_fields.push(self.rewrite_expr(field, subst, depth)?);
                }
                hir::ExprKind::EnumLit {
                    ty: lit_ty.substitute(subst),
                    variant,
                    fields: new_fields,
                }
            }
        };
        Ok(hir::Expr { kind, ty, span })
    }

    fn instantiate(
        &mut self,
        template_id: FunctionId,
        type_args: Vec<Ty>,
        span: Span,
        depth: usize,
    ) -> Result<FunctionId, Diagnostic> {
        let template = self.templates[template_id as usize]
            .as_ref()
            .expect("instantiate called only for a template")
            .clone();
        if type_args.len() != template.type_params.len() {
            return Err(Diagnostic::new(
                Code::Name,
                span,
                format!(
                    "internal error: generic `{}` expects {} type arguments, found {}",
                    template.name,
                    template.type_params.len(),
                    type_args.len()
                ),
            ));
        }
        let key = (template_id, type_args.clone());
        if let Some(&new_id) = self.instances.get(&key) {
            return Ok(new_id);
        }
        if depth >= MAX_INSTANCE_DEPTH {
            return Err(Diagnostic::new(
                Code::Name,
                span,
                format!(
                    "generic instantiation depth limit ({MAX_INSTANCE_DEPTH}) exceeded for `{}`",
                    template.name
                ),
            )
            .with_hint("reduce generic recursion or specialize a smaller helper"));
        }
        if self.instance_count >= MAX_INSTANCES {
            return Err(Diagnostic::new(
                Code::Name,
                span,
                format!(
                    "generic instantiation limit ({MAX_INSTANCES}) exceeded for `{}`",
                    template.name
                ),
            )
            .with_hint("reduce generic recursion or specialize a smaller helper"));
        }
        let mut subst = HashMap::new();
        for (name, arg) in template.type_params.iter().zip(&type_args) {
            subst.insert(name.clone(), arg.clone());
        }
        let displayed_args: Vec<String> = type_args.iter().map(Ty::display).collect();
        let name = format!("{}[{}]", template.name, displayed_args.join(", "));
        let mangled_args: Vec<String> = type_args.iter().map(Ty::mangle_key).collect();
        let symbol = format!("{}__{}", template.symbol, mangled_args.join("__"));
        if let Some(previous) = self.seen_symbols.get(&symbol) {
            return Err(Diagnostic::new(
                Code::Name,
                span,
                format!("generated symbol `{symbol}` collides with another function"),
            )
            .with_hint(format!(
                "rename one of the functions so emitted LLVM symbols are unique (already used at line {})",
                previous.line
            )));
        }
        self.seen_symbols.insert(symbol.clone(), span);
        let new_id = self.slots.len() as FunctionId;
        self.slots.push(None);
        self.instances.insert(key, new_id);
        self.instance_count += 1;
        self.pending.push_back(PendingInstance {
            new_id,
            template_id,
            subst,
            depth: depth + 1,
            name,
            symbol,
        });
        Ok(new_id)
    }
}
