//! Monomorphization of generic function templates (D111).
//!
//! The resolver type-checks generic templates with `Ty::Param` placeholders
//! and records generic call sites as calls to the template's HIR function id.
//! This pass substitutes each template's type arguments, recursively
//! instantiates callees, and emits only concrete `hir::Function`s so every
//! downstream stage sees concrete types.

use std::collections::{HashMap, HashSet, VecDeque};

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
        (Ty::Tuple(pattern), Ty::Tuple(actual)) if pattern.len() == actual.len() => {
            for (pattern_elem, actual_elem) in pattern.iter().zip(actual) {
                unify_pattern(pattern_elem, actual_elem, subst)?;
            }
            Ok(())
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
        (Ty::Generic(pattern_name, pattern_args), Ty::Generic(actual_name, actual_args))
            if pattern_name == actual_name && pattern_args.len() == actual_args.len() =>
        {
            for (pattern_arg, actual_arg) in pattern_args.iter().zip(actual_args) {
                unify_pattern(pattern_arg, actual_arg, subst)?;
            }
            Ok(())
        }
        (pattern, actual) if pattern == actual => Ok(()),
        _ => Err(()),
    }
}

/// Unify a template type pattern with an already-instantiated type. Concrete
/// generic instances are synthetic nominal names, so recover the template
/// application from `type_names` before matching arguments.
fn unify_instantiated(
    pattern: &Ty,
    actual: &Ty,
    subst: &mut HashMap<String, Ty>,
    type_names: &HashMap<String, (String, Vec<Ty>)>,
) -> Result<(), ()> {
    match (pattern, actual) {
        (Ty::Generic(name, pattern_args), Ty::Struct(concrete))
        | (Ty::Generic(name, pattern_args), Ty::Enum(concrete)) => {
            let Some((template, args)) = type_names.get(concrete) else {
                return Err(());
            };
            if template != name || args.len() != pattern_args.len() {
                return Err(());
            }
            for (pattern_arg, actual_arg) in pattern_args.iter().zip(args) {
                unify_instantiated(pattern_arg, actual_arg, subst, type_names)?;
            }
            Ok(())
        }
        (Ty::List(pattern), Ty::List(actual)) | (Ty::Option(pattern), Ty::Option(actual)) => {
            unify_instantiated(pattern, actual, subst, type_names)
        }
        (Ty::Tuple(pattern), Ty::Tuple(actual)) if pattern.len() == actual.len() => {
            for (pattern_elem, actual_elem) in pattern.iter().zip(actual) {
                unify_instantiated(pattern_elem, actual_elem, subst, type_names)?;
            }
            Ok(())
        }
        (Ty::Result(pattern_ok, pattern_err), Ty::Result(actual_ok, actual_err)) => {
            unify_instantiated(pattern_ok, actual_ok, subst, type_names)?;
            unify_instantiated(pattern_err, actual_err, subst, type_names)
        }
        (Ty::Vector(pattern_elem, pattern_lanes), Ty::Vector(actual_elem, actual_lanes))
            if pattern_lanes == actual_lanes =>
        {
            unify_instantiated(pattern_elem, actual_elem, subst, type_names)
        }
        (Ty::Generic(pattern_name, pattern_args), Ty::Generic(actual_name, actual_args))
            if pattern_name == actual_name && pattern_args.len() == actual_args.len() =>
        {
            for (pattern_arg, actual_arg) in pattern_args.iter().zip(actual_args) {
                unify_instantiated(pattern_arg, actual_arg, subst, type_names)?;
            }
            Ok(())
        }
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
        && program.structs.iter().all(|def| def.type_params.is_empty())
        && program.enums.iter().all(|def| def.type_params.is_empty())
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

type TypeInstanceKey = (bool, String, Vec<Ty>);

struct Mono {
    templates: Vec<Option<hir::Function>>,
    old_to_new: HashMap<FunctionId, FunctionId>,
    slots: Vec<Option<hir::Function>>,
    pending: VecDeque<PendingInstance>,
    instances: HashMap<(FunctionId, Vec<Ty>), FunctionId>,
    seen_symbols: HashMap<String, Span>,
    instance_count: usize,
    struct_templates: HashMap<String, hir::StructDef>,
    enum_templates: HashMap<String, hir::EnumDef>,
    concrete_structs: Vec<hir::StructDef>,
    concrete_enums: Vec<hir::EnumDef>,
    extra_structs: Vec<hir::StructDef>,
    extra_enums: Vec<hir::EnumDef>,
    type_instances: HashMap<TypeInstanceKey, Ty>,
    type_in_progress: HashSet<TypeInstanceKey>,
    type_names: HashMap<String, (String, Vec<Ty>)>,
    seen_type_names: HashSet<String>,
    impls: HashMap<(String, String), Vec<Vec<String>>>,
    methods: HashMap<(String, String), FunctionId>,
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
        let mut struct_templates = HashMap::new();
        let mut enum_templates = HashMap::new();
        let mut concrete_structs = Vec::new();
        let mut concrete_enums = Vec::new();
        let mut seen_type_names = HashSet::new();
        for def in &program.structs {
            if def.type_params.is_empty() {
                seen_type_names.insert(def.name.clone());
                concrete_structs.push(def.clone());
            } else {
                struct_templates.insert(def.name.clone(), def.clone());
            }
        }
        for def in &program.enums {
            if def.type_params.is_empty() {
                seen_type_names.insert(def.name.clone());
                concrete_enums.push(def.clone());
            } else {
                enum_templates.insert(def.name.clone(), def.clone());
            }
        }
        let impls: HashMap<(String, String), Vec<Vec<String>>> = program
            .impls
            .iter()
            .map(|decl| {
                (
                    (decl.trait_name.clone(), decl.type_name.clone()),
                    decl.type_param_bounds.clone(),
                )
            })
            .collect();
        let mut methods: HashMap<(String, String), FunctionId> = HashMap::new();
        for (old_id, function) in program.functions.iter().enumerate() {
            if let Some((owner, member)) = function.name.split_once('.') {
                methods.insert(
                    (owner.to_string(), member.to_string()),
                    old_id as FunctionId,
                );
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
            struct_templates,
            enum_templates,
            concrete_structs,
            concrete_enums,
            extra_structs: Vec::new(),
            extra_enums: Vec::new(),
            type_instances: HashMap::new(),
            type_in_progress: HashSet::new(),
            type_names: HashMap::new(),
            seen_type_names,
            impls,
            methods,
        }
    }

    fn run(&mut self, program: &hir::Program) -> Result<hir::Program, Diagnostic> {
        // Rewrite concrete declarations first, then functions. Type instances
        // are appended in deterministic discovery order.
        let initial_structs = std::mem::take(&mut self.concrete_structs);
        for mut def in initial_structs {
            for field in &mut def.fields {
                field.ty = self.translate_ty(&field.ty, field.span)?;
            }
            self.concrete_structs.push(def);
        }
        let initial_enums = std::mem::take(&mut self.concrete_enums);
        for mut def in initial_enums {
            for variant in &mut def.variants {
                for field in &mut variant.fields {
                    *field = self.translate_ty(field, variant.span)?;
                }
            }
            self.concrete_enums.push(def);
        }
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
        let mut structs = std::mem::take(&mut self.concrete_structs);
        structs.extend(std::mem::take(&mut self.extra_structs));
        let mut enums = std::mem::take(&mut self.concrete_enums);
        enums.extend(std::mem::take(&mut self.extra_enums));
        let mut externs = Vec::with_capacity(program.externs.len());
        for mut ext in program.externs.clone() {
            ext.ret_ty = self.translate_ty(&ext.ret_ty, ext.span)?;
            for param in &mut ext.params {
                *param = self.translate_ty(param, ext.span)?;
            }
            externs.push(ext);
        }
        Ok(hir::Program {
            sources: program.sources.clone(),
            interfaces: program.interfaces.clone(),
            structs,
            enums,
            traits: program.traits.clone(),
            impls: program.impls.clone(),
            constants: program.constants.clone(),
            functions,
            externs,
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
            function.type_param_bounds.clear();
            function.export_abi = None;
        }
        function.ret_ty = self.instantiate_ty(&function.ret_ty, subst, Span::new(1, 1))?;
        for local in &mut function.locals {
            local.ty = self.instantiate_ty(&local.ty, subst, local.span)?;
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
            hir::Stmt::OperatorCompoundPlace {
                target,
                op,
                value,
                method,
                type_args,
                shape,
                span,
            } => {
                let mut explicit: Vec<Ty> = Vec::with_capacity(type_args.len());
                for type_arg in type_args {
                    explicit.push(self.instantiate_ty(&type_arg, subst, span)?);
                }
                let target = self.rewrite_expr(target, subst, depth)?;
                let value = self.rewrite_expr(value, subst, depth)?;
                let result_ty = match shape {
                    hir::CompoundPlaceShape::ForwardInPlace
                    | hir::CompoundPlaceShape::ReverseInPlace => Ty::None,
                    hir::CompoundPlaceShape::ForwardBinary
                    | hir::CompoundPlaceShape::ReverseBinary => target.ty.clone(),
                };
                let ordered = match shape {
                    hir::CompoundPlaceShape::ForwardInPlace
                    | hir::CompoundPlaceShape::ForwardBinary => [&target, &value],
                    hir::CompoundPlaceShape::ReverseInPlace
                    | hir::CompoundPlaceShape::ReverseBinary => [&value, &target],
                };
                let method = self.rewrite_call_callee_function(
                    method, explicit, &ordered, &result_ty, span, depth,
                )?;
                hir::Stmt::OperatorCompoundPlace {
                    target,
                    op,
                    value,
                    method,
                    type_args: Vec::new(),
                    shape,
                    span,
                }
            }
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
            hir::Stmt::Destructure { value, targets } => hir::Stmt::Destructure {
                value: self.rewrite_expr(value, subst, depth)?,
                targets,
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
        let ty = self.instantiate_ty(&ty, subst, span)?;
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
                let mut explicit: Vec<Ty> = Vec::with_capacity(type_args.len());
                for type_arg in type_args {
                    explicit.push(self.instantiate_ty(&type_arg, subst, span)?);
                }
                let mut new_args = Vec::with_capacity(args.len());
                for arg in args {
                    new_args.push(self.rewrite_expr(arg, subst, depth)?);
                }
                let arg_refs: Vec<&hir::Expr> = new_args.iter().collect();
                let callee =
                    self.rewrite_call_callee(callee, explicit, &arg_refs, &ty, span, depth)?;
                hir::ExprKind::Call {
                    callee,
                    type_args: Vec::new(),
                    args: new_args,
                }
            }
            hir::ExprKind::ReverseCall {
                callee,
                type_args,
                receiver,
                operand,
            } => {
                let mut explicit: Vec<Ty> = Vec::with_capacity(type_args.len());
                for type_arg in type_args {
                    explicit.push(self.instantiate_ty(&type_arg, subst, span)?);
                }
                let receiver = Box::new(self.rewrite_expr(*receiver, subst, depth)?);
                let operand = Box::new(self.rewrite_expr(*operand, subst, depth)?);
                let callee = self.rewrite_call_callee_function(
                    callee,
                    explicit,
                    &[receiver.as_ref(), operand.as_ref()],
                    &ty,
                    span,
                    depth,
                )?;
                hir::ExprKind::ReverseCall {
                    callee,
                    type_args: Vec::new(),
                    receiver,
                    operand,
                }
            }
            hir::ExprKind::ShortCircuitReverseCall {
                callee,
                type_args,
                receiver,
                operand,
                op,
            } => {
                let mut explicit: Vec<Ty> = Vec::with_capacity(type_args.len());
                for type_arg in type_args {
                    explicit.push(self.instantiate_ty(&type_arg, subst, span)?);
                }
                let receiver = Box::new(self.rewrite_expr(*receiver, subst, depth)?);
                let operand = Box::new(self.rewrite_expr(*operand, subst, depth)?);
                let callee = self.rewrite_call_callee_function(
                    callee,
                    explicit,
                    &[receiver.as_ref(), operand.as_ref()],
                    &ty,
                    span,
                    depth,
                )?;
                hir::ExprKind::ShortCircuitReverseCall {
                    callee,
                    type_args: Vec::new(),
                    receiver,
                    operand,
                    op,
                }
            }
            hir::ExprKind::ShortCircuitForwardCall {
                callee,
                type_args,
                receiver,
                operand,
                op,
            } => {
                let mut explicit: Vec<Ty> = Vec::with_capacity(type_args.len());
                for type_arg in type_args {
                    explicit.push(self.instantiate_ty(&type_arg, subst, span)?);
                }
                let receiver = Box::new(self.rewrite_expr(*receiver, subst, depth)?);
                let operand = Box::new(self.rewrite_expr(*operand, subst, depth)?);
                let callee = self.rewrite_call_callee_function(
                    callee,
                    explicit,
                    &[receiver.as_ref(), operand.as_ref()],
                    &ty,
                    span,
                    depth,
                )?;
                hir::ExprKind::ShortCircuitForwardCall {
                    callee,
                    type_args: Vec::new(),
                    receiver,
                    operand,
                    op,
                }
            }
            hir::ExprKind::Clone { expr } => hir::ExprKind::Clone {
                expr: Box::new(self.rewrite_expr(*expr, subst, depth)?),
            },
            hir::ExprKind::IsVariant { value, variant } => hir::ExprKind::IsVariant {
                value: Box::new(self.rewrite_expr(*value, subst, depth)?),
                variant,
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
            hir::ExprKind::TupleLit(items) => {
                let mut new_items = Vec::with_capacity(items.len());
                for item in items {
                    new_items.push(self.rewrite_expr(item, subst, depth)?);
                }
                hir::ExprKind::TupleLit(new_items)
            }
            hir::ExprKind::StructLit {
                struct_name,
                fields,
            } => {
                let mut new_fields = Vec::with_capacity(fields.len());
                for field in fields {
                    new_fields.push(self.rewrite_expr(field, subst, depth)?);
                }
                if let Ty::Struct(concrete_name) = &ty {
                    hir::ExprKind::StructLit {
                        struct_name: concrete_name.clone(),
                        fields: new_fields,
                    }
                } else {
                    hir::ExprKind::StructLit {
                        struct_name,
                        fields: new_fields,
                    }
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
                    ty: self.instantiate_ty(&lit_ty, subst, span)?,
                    variant,
                    fields: new_fields,
                }
            }
        };
        Ok(hir::Expr { kind, ty, span })
    }

    fn rewrite_call_callee_function(
        &mut self,
        id: FunctionId,
        explicit: Vec<Ty>,
        new_args: &[&hir::Expr],
        result_ty: &Ty,
        span: Span,
        depth: usize,
    ) -> Result<FunctionId, Diagnostic> {
        match self.rewrite_call_callee(
            Callee::Function(id),
            explicit,
            new_args,
            result_ty,
            span,
            depth,
        )? {
            Callee::Function(new_id) => Ok(new_id),
            _ => Err(Diagnostic::new(
                Code::Name,
                Span::new(1, 1),
                "internal error: reverse call target was not remapped by monomorphization",
            )),
        }
    }

    fn rewrite_call_callee(
        &mut self,
        callee: Callee,
        explicit: Vec<Ty>,
        new_args: &[&hir::Expr],
        result_ty: &Ty,
        span: Span,
        depth: usize,
    ) -> Result<Callee, Diagnostic> {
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
                        if unify_instantiated(
                            &template.ret_ty,
                            result_ty,
                            &mut expected_subst,
                            &self.type_names,
                        )
                        .is_ok()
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
                    for (param_id, arg) in template.params.iter().zip(new_args) {
                        let pattern = &template.locals[*param_id as usize].ty;
                        if unify_instantiated(pattern, &arg.ty, &mut callee_subst, &self.type_names)
                            .is_err()
                        {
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
            Callee::TraitMethod { trait_name, method } => {
                let receiver = new_args.first().ok_or_else(|| {
                    Diagnostic::new(
                        Code::Name,
                        span,
                        format!("internal error: trait method `{method}` has no receiver argument"),
                    )
                })?;
                let (owner, target_args) = match &receiver.ty {
                    Ty::Struct(name) | Ty::Enum(name) => {
                        if let Some((template, args)) = self.type_names.get(name) {
                            (template.clone(), args.clone())
                        } else {
                            (name.clone(), Vec::new())
                        }
                    }
                    other => {
                        return Err(Diagnostic::new(
                            Code::Type,
                            span,
                            format!(
                                "trait method `{trait_name}.{method}` cannot be called on `{}`",
                                other.display()
                            ),
                        ));
                    }
                };
                if !self
                    .impls
                    .contains_key(&(trait_name.clone(), owner.clone()))
                {
                    return Err(Diagnostic::new(
                        Code::Type,
                        span,
                        format!(
                            "type `{owner}` does not implement trait `{trait_name}` required to call `{method}`"
                        ),
                    )
                    .with_hint(format!(
                        "implement it with `impl {trait_name} for {owner}:`"
                    )));
                }
                let method_id = *self
                    .methods
                    .get(&(owner.clone(), method.clone()))
                    .ok_or_else(|| {
                        Diagnostic::new(
                            Code::Name,
                            span,
                            format!(
                                "internal error: missing impl method `{owner}.{method}` for trait `{trait_name}`"
                            ),
                        )
                    })?;
                if let Some(template) = self
                    .templates
                    .get(method_id as usize)
                    .and_then(|t| t.as_ref())
                    .cloned()
                {
                    let mut type_args = target_args;
                    type_args.extend(explicit);
                    if type_args.len() != template.type_params.len() {
                        return Err(Diagnostic::new(
                            Code::Type,
                            span,
                            format!(
                                "internal error: impl method `{owner}.{method}` expects {} type arguments, found {}",
                                template.type_params.len(),
                                type_args.len()
                            ),
                        ));
                    }
                    let new_id = self.instantiate(method_id, type_args, span, depth)?;
                    Callee::Function(new_id)
                } else {
                    if !target_args.is_empty() || !explicit.is_empty() {
                        return Err(Diagnostic::new(
                            Code::Type,
                            span,
                            format!(
                                "internal error: non-generic impl method `{owner}.{method}` received type arguments"
                            ),
                        ));
                    }
                    let new_id = *self.old_to_new.get(&method_id).ok_or_else(|| {
                        Diagnostic::new(
                            Code::Name,
                            Span::new(1, 1),
                            format!(
                                "internal error: impl method `{owner}.{method}` was not remapped by monomorphization"
                            ),
                        )
                    })?;
                    Callee::Function(new_id)
                }
            }
            other => other,
        };
        Ok(callee)
    }

    fn instantiate_ty(
        &mut self,
        ty: &Ty,
        subst: &HashMap<String, Ty>,
        span: Span,
    ) -> Result<Ty, Diagnostic> {
        let ty = ty.substitute(subst);
        self.translate_ty(&ty, span)
    }

    fn translate_ty(&mut self, ty: &Ty, span: Span) -> Result<Ty, Diagnostic> {
        match ty {
            Ty::Generic(name, args) => {
                let mut translated_args = Vec::with_capacity(args.len());
                for arg in args {
                    translated_args.push(self.translate_ty(arg, span)?);
                }
                if let Some(def) = self.struct_templates.get(name).cloned() {
                    self.check_type_bounds(
                        name,
                        &def.type_params,
                        &def.type_param_bounds,
                        &translated_args,
                        span,
                    )?;
                    return self.instantiate_named_type(
                        true,
                        name,
                        &def.module,
                        def.visible,
                        &def.type_params,
                        &def.fields,
                        &[],
                        false,
                        translated_args,
                        span,
                    );
                }
                if let Some(def) = self.enum_templates.get(name).cloned() {
                    self.check_type_bounds(
                        name,
                        &def.type_params,
                        &def.type_param_bounds,
                        &translated_args,
                        span,
                    )?;
                    return self.instantiate_named_type(
                        false,
                        name,
                        &def.module,
                        def.visible,
                        &def.type_params,
                        &[],
                        &def.variants,
                        true,
                        translated_args,
                        span,
                    );
                }
                Err(Diagnostic::new(
                    Code::Type,
                    span,
                    format!("internal error: unknown generic type `{name}`"),
                ))
            }
            Ty::Param(name) => Err(Diagnostic::new(
                Code::Name,
                span,
                format!("internal error: unsubstituted type parameter `{name}`"),
            )),
            Ty::List(inner) => Ok(Ty::List(Box::new(self.translate_ty(inner, span)?))),
            Ty::Option(inner) => Ok(Ty::Option(Box::new(self.translate_ty(inner, span)?))),
            Ty::Result(ok, err) => Ok(Ty::Result(
                Box::new(self.translate_ty(ok, span)?),
                Box::new(self.translate_ty(err, span)?),
            )),
            Ty::Vector(inner, lanes) => Ok(Ty::Vector(
                Box::new(self.translate_ty(inner, span)?),
                *lanes,
            )),
            Ty::Tuple(elems) => {
                let mut translated = Vec::with_capacity(elems.len());
                for elem in elems {
                    translated.push(self.translate_ty(elem, span)?);
                }
                Ok(Ty::Tuple(translated))
            }
            other => Ok(other.clone()),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn instantiate_named_type(
        &mut self,
        is_struct: bool,
        name: &str,
        module: &str,
        visible: bool,
        type_params: &[String],
        struct_fields: &[hir::FieldDef],
        enum_variants: &[hir::VariantDef],
        is_enum: bool,
        args: Vec<Ty>,
        span: Span,
    ) -> Result<Ty, Diagnostic> {
        if type_params.len() != args.len() {
            return Err(Diagnostic::new(
                Code::Type,
                span,
                format!(
                    "internal error: generic type `{name}` expects {} type arguments, found {}",
                    type_params.len(),
                    args.len()
                ),
            ));
        }
        let key: TypeInstanceKey = (is_struct, name.to_string(), args.clone());
        if let Some(ty) = self.type_instances.get(&key) {
            return Ok(ty.clone());
        }
        if !self.type_in_progress.insert(key.clone()) {
            return Err(Diagnostic::new(
                Code::Type,
                span,
                format!("recursive type `{name}` has infinite size"),
            )
            .with_hint(format!("break the cycle with `List[{name}]` (heap-backed)")));
        }
        if self.extra_structs.len() + self.extra_enums.len() >= MAX_INSTANCES {
            return Err(Diagnostic::new(
                Code::Type,
                span,
                format!("generic type instantiation limit ({MAX_INSTANCES}) exceeded for `{name}`"),
            )
            .with_hint("reduce generic nesting or specialize a smaller type"));
        }
        let mangled_args: Vec<String> = args.iter().map(Ty::mangle_key).collect();
        let concrete_name = format!("{name}${}", mangled_args.join("$"));
        if !self.seen_type_names.insert(concrete_name.clone()) {
            return Err(Diagnostic::new(
                Code::Type,
                span,
                format!("generated generic type name `{concrete_name}` collides with another type"),
            ));
        }
        let subst: HashMap<String, Ty> = type_params
            .iter()
            .cloned()
            .zip(args.iter().cloned())
            .collect();
        let result_ty = if is_struct {
            Ty::Struct(concrete_name.clone())
        } else {
            Ty::Enum(concrete_name.clone())
        };
        self.type_instances.insert(key.clone(), result_ty.clone());
        self.type_names
            .insert(concrete_name.clone(), (name.to_string(), args.clone()));
        if is_struct {
            let index = self.extra_structs.len();
            self.extra_structs.push(hir::StructDef {
                name: concrete_name.clone(),
                module: module.to_string(),
                visible,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields: Vec::new(),
            });
            let mut fields = Vec::with_capacity(struct_fields.len());
            for field in struct_fields {
                let field_ty = self.instantiate_ty(&field.ty, &subst, field.span)?;
                fields.push(hir::FieldDef {
                    name: field.name.clone(),
                    ty: field_ty,
                    span: field.span,
                    visible: field.visible,
                });
            }
            self.extra_structs[index] = hir::StructDef {
                name: concrete_name,
                module: module.to_string(),
                visible,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                fields,
            };
        } else {
            debug_assert!(is_enum);
            let index = self.extra_enums.len();
            self.extra_enums.push(hir::EnumDef {
                name: concrete_name.clone(),
                module: module.to_string(),
                visible,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants: Vec::new(),
            });
            let mut variants = Vec::with_capacity(enum_variants.len());
            for variant in enum_variants {
                let mut fields = Vec::with_capacity(variant.fields.len());
                for field_ty in &variant.fields {
                    fields.push(self.instantiate_ty(field_ty, &subst, variant.span)?);
                }
                variants.push(hir::VariantDef {
                    name: variant.name.clone(),
                    fields,
                    span: variant.span,
                });
            }
            self.extra_enums[index] = hir::EnumDef {
                name: concrete_name,
                module: module.to_string(),
                visible,
                type_params: Vec::new(),
                type_param_bounds: Vec::new(),
                variants,
            };
        }
        self.type_in_progress.remove(&key);
        Ok(result_ty)
    }

    fn type_implements(&self, trait_name: &str, ty: &Ty, depth: usize) -> bool {
        if depth > MAX_INSTANCE_DEPTH {
            return false;
        }
        match ty {
            Ty::Struct(name) | Ty::Enum(name) => {
                let (base, args): (&str, &[Ty]) =
                    if let Some((template, args)) = self.type_names.get(name) {
                        (template.as_str(), args.as_slice())
                    } else {
                        (name.as_str(), &[])
                    };
                let Some(bounds) = self.impls.get(&(trait_name.to_string(), base.to_string()))
                else {
                    return false;
                };
                if args.len() != bounds.len() {
                    return false;
                }
                bounds.iter().zip(args).all(|(param_bounds, arg)| {
                    param_bounds
                        .iter()
                        .all(|bound| self.type_implements(bound, arg, depth + 1))
                })
            }
            _ => false,
        }
    }

    fn check_type_bounds(
        &self,
        owner: &str,
        type_params: &[String],
        bounds: &[Vec<String>],
        type_args: &[Ty],
        span: Span,
    ) -> Result<(), Diagnostic> {
        for ((param, param_bounds), arg) in
            type_params.iter().zip(bounds.iter()).zip(type_args.iter())
        {
            for trait_name in param_bounds {
                if self.type_implements(trait_name, arg, 0) {
                    continue;
                }
                let hint = match arg {
                    Ty::Struct(name) | Ty::Enum(name) => {
                        let base = self
                            .type_names
                            .get(name)
                            .map(|(template, _)| template.clone())
                            .unwrap_or_else(|| name.clone());
                        let template_params = self
                            .struct_templates
                            .get(&base)
                            .map(|template| template.type_params.clone())
                            .or_else(|| {
                                self.enum_templates
                                    .get(&base)
                                    .map(|template| template.type_params.clone())
                            })
                            .unwrap_or_default();
                        if template_params.is_empty() {
                            format!("implement it with `impl {trait_name} for {base}:`")
                        } else {
                            let params = template_params.join(", ");
                            format!(
                                "implement it with `impl[{params}] {trait_name} for {base}[{params}]:`"
                            )
                        }
                    }
                    _ => "only user struct and enum types can implement traits in this slice"
                        .to_string(),
                };
                return Err(Diagnostic::new(
                    Code::Type,
                    span,
                    format!(
                        "cannot instantiate `{owner}`: type `{}` does not implement trait `{trait_name}` required by bound `{param}: {trait_name}`",
                        arg.display()
                    ),
                )
                .with_hint(hint));
            }
        }
        Ok(())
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
        self.check_type_bounds(
            &template.name,
            &template.type_params,
            &template.type_param_bounds,
            &type_args,
            span,
        )?;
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
