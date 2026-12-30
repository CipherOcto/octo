//! Deterministic MIR pass manager and verifier-minted program tokens (D403,
//! C7.1).
//!
//! Nothing in the canonical pipeline selects a transform by default. This
//! module provides the named-pass contract, a single verification entry that
//! mints the opaque [`VerifiedProgram`] token (no bypass constructor or flag),
//! validate-after-pass enforcement, and deterministic before/after
//! MIR/CFG/machine-IR dumps for repository corpora.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::hir::{BinOp, Callee, FunctionId, LocalId, UnaryOp};
use crate::mir;
use crate::prove::ProvedCheckFacts;

/// Repository opt-in pass order (D406): safe scalar constant folding, dead
/// code elimination, then proof-guided proved-check elimination.
pub const OPT_IN_PASS_ORDER: &[&str] = &[
    "constant-folding",
    "dead-code-elimination",
    "proved-check-elimination",
];

/// Stable rendering for the machine-IR view while the standalone S2 prototype
/// has no canonical MIR lowering (D274).
pub const MACHINE_IR_VIEW_UNAVAILABLE: &str =
    "none (standalone S2 prototype has no canonical MIR lowering)";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassError {
    Verification(String),
    MissingFacts(&'static str),
    PassFailed { pass: String, reason: String },
    DuplicatePass(String),
    UnknownPass(String),
    EmptyPassList,
}

impl PassError {
    pub fn render(&self) -> String {
        match self {
            PassError::Verification(reason) => format!("verification-failed: {reason}"),
            PassError::MissingFacts(pass) => {
                format!("missing-facts: pass `{pass}` requires minted proved-check facts")
            }
            PassError::PassFailed { pass, reason } => {
                format!("pass-failed: `{pass}`: {reason}")
            }
            PassError::DuplicatePass(name) => {
                format!("invalid-pass-list: duplicate pass `{name}`")
            }
            PassError::UnknownPass(name) => format!(
                "invalid-pass-list: unknown pass `{name}` (expected {})",
                OPT_IN_PASS_ORDER.join(", ")
            ),
            PassError::EmptyPassList => "invalid-pass-list: pass manager has no passes".to_string(),
        }
    }
}

/// Opaque verified MIR program token (D403). Constructible only by [`verify`];
/// there is no bypass flag or public field.
#[derive(Clone)]
pub struct VerifiedProgram {
    program: mir::Program,
}

impl std::fmt::Debug for VerifiedProgram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VerifiedProgram")
            .field("functions", &self.program.functions.len())
            .finish()
    }
}

impl VerifiedProgram {
    pub fn program(&self) -> &mir::Program {
        &self.program
    }

    pub fn into_program(self) -> mir::Program {
        self.program
    }
}

/// Verify structural/MIR/CFG/move-drop invariants and mint a
/// [`VerifiedProgram`]. This is the only constructor of the opaque token.
pub fn verify(program: mir::Program) -> Result<VerifiedProgram, PassError> {
    if !program.functions.is_empty() && program.main as usize >= program.functions.len() {
        return Err(PassError::Verification(format!(
            "main function id {} is out of range",
            program.main
        )));
    }
    for function in &program.functions {
        verify_function_mir(function, &program).map_err(PassError::Verification)?;
    }
    let cfgs = crate::cfg::build_program_cfgs(&program);
    if cfgs.len() != program.functions.len() {
        return Err(PassError::Verification(
            "CFG function count mismatch".to_string(),
        ));
    }
    for cfg in &cfgs {
        cfg.validate()
            .map_err(|reason| PassError::Verification(format!("CFG verifier: {reason}")))?;
        let liveness = cfg.liveness();
        if liveness.live_in.len() != cfg.blocks.len() || liveness.live_out.len() != cfg.blocks.len()
        {
            return Err(PassError::Verification(format!(
                "CFG liveness shape mismatch in `{}`",
                cfg.name
            )));
        }
        let move_states = cfg.move_states();
        if move_states.state_in.len() != cfg.blocks.len()
            || move_states.state_out.len() != cfg.blocks.len()
        {
            return Err(PassError::Verification(format!(
                "CFG move-state shape mismatch in `{}`",
                cfg.name
            )));
        }
    }
    Ok(VerifiedProgram { program })
}

struct MirVerifier<'a> {
    function: &'a mir::Function,
    program: &'a mir::Program,
}

impl<'a> MirVerifier<'a> {
    fn verify(&self) -> Result<(), String> {
        for param in &self.function.params {
            self.check_local(*param, "parameter")?;
        }
        self.check_stmts(&self.function.body)
    }

    fn check_local(&self, local: LocalId, context: &str) -> Result<(), String> {
        let locals = self.function.locals.len();
        if local as usize >= locals {
            Err(format!(
                "function `{}` {context} references local {local} out of range (locals={locals})",
                self.function.symbol
            ))
        } else {
            Ok(())
        }
    }

    fn check_operand(&self, operand: &mir::Operand, context: &str) -> Result<(), String> {
        if let mir::Operand::Local(local) = operand {
            self.check_local(*local, context)?;
        }
        Ok(())
    }

    fn check_owned(&self, owned: &mir::OwnedVal, context: &str) -> Result<(), String> {
        if let mir::OwnedVal::Local(local) = owned {
            self.check_local(*local, context)?;
        }
        Ok(())
    }

    fn check_init(&self, init: &mir::Init, context: &str) -> Result<(), String> {
        match init {
            mir::Init::Copy(operand) => self.check_operand(operand, context),
            mir::Init::Owned(owned) => self.check_owned(owned, context),
        }
    }

    fn check_place(&self, place: &mir::Place, context: &str) -> Result<(), String> {
        match place {
            mir::Place::Local(local) => self.check_local(*local, context),
            mir::Place::Field { base, .. } => self.check_place(base, context),
            mir::Place::Index { base, index, .. } | mir::Place::Lane { base, index, .. } => {
                self.check_place(base, context)?;
                self.check_operand(index, context)
            }
        }
    }

    fn check_stmts(&self, stmts: &[mir::Stmt]) -> Result<(), String> {
        for stmt in stmts {
            match stmt {
                mir::Stmt::Assign { local, value } => {
                    self.check_local(*local, "assignment")?;
                    self.check_rvalue(value)?;
                }
                mir::Stmt::AssignPlace { place, value, .. } => {
                    self.check_place(place, "assignment place")?;
                    self.check_rvalue(value)?;
                }
                mir::Stmt::CompoundAssign { place, value, .. } => {
                    self.check_place(place, "compound assignment place")?;
                    self.check_rvalue(value)?;
                }
                mir::Stmt::Swap { left, right, .. } => {
                    self.check_place(left, "swap left")?;
                    self.check_place(right, "swap right")?;
                }
                mir::Stmt::Destructure { value, targets, .. } => {
                    self.check_rvalue(value)?;
                    for target in targets {
                        if let Some(local) = target.local {
                            self.check_local(local, "destructure target")?;
                        }
                    }
                }
                mir::Stmt::Expr(value) => self.check_rvalue(value)?,
                mir::Stmt::Drop(local) => self.check_local(*local, "drop")?,
                mir::Stmt::Return { value, .. } => {
                    if let Some(value) = value {
                        self.check_operand(value, "return")?;
                    }
                }
                mir::Stmt::If {
                    cond,
                    then_body,
                    else_body,
                } => {
                    self.check_operand(cond, "if condition")?;
                    self.check_stmts(then_body)?;
                    self.check_stmts(else_body)?;
                }
                mir::Stmt::Loop { body } => self.check_stmts(body)?,
                mir::Stmt::ForRange {
                    var,
                    start,
                    end,
                    body,
                    ..
                } => {
                    self.check_local(*var, "range loop variable")?;
                    self.check_operand(start, "range start")?;
                    self.check_operand(end, "range end")?;
                    self.check_stmts(body)?;
                }
                mir::Stmt::ForList {
                    var, list, body, ..
                } => {
                    self.check_local(*var, "list loop variable")?;
                    self.check_local(*list, "list loop source")?;
                    self.check_stmts(body)?;
                }
                mir::Stmt::Match {
                    scrutinee, arms, ..
                } => {
                    self.check_local(*scrutinee, "match scrutinee")?;
                    for arm in arms {
                        for binding in &arm.bindings {
                            self.check_local(*binding, "match binding")?;
                        }
                        self.check_stmts(&arm.body)?;
                    }
                }
                mir::Stmt::Break(_) | mir::Stmt::Continue(_) => {}
                mir::Stmt::Check(check) => {
                    self.check_operand(&check.cond, "check condition")?;
                    if check.function != self.function.name {
                        return Err(format!(
                            "function `{}` check names `{}` instead of itself",
                            self.function.name, check.function
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    fn check_rvalue(&self, value: &mir::RValue) -> Result<(), String> {
        use mir::RValue;
        match value {
            RValue::Copy(operand) | RValue::Print { arg: operand } | RValue::Len { operand } => {
                self.check_operand(operand, "operand")?
            }
            RValue::StrLit(_) => {}
            RValue::MoveLocal(local) => self.check_local(*local, "move")?,
            RValue::Clone { place, .. } => self.check_place(place, "clone place")?,
            RValue::Unary { operand, .. } => self.check_operand(operand, "unary operand")?,
            RValue::Binary { lhs, rhs, .. } => {
                self.check_operand(lhs, "binary lhs")?;
                self.check_operand(rhs, "binary rhs")?;
            }
            RValue::Call { callee, args, .. } => {
                self.check_callee(callee)?;
                for arg in args {
                    match arg {
                        mir::CallArg::Value(operand) => {
                            self.check_operand(operand, "call argument")?
                        }
                        mir::CallArg::Owned(owned) => self.check_owned(owned, "call argument")?,
                        mir::CallArg::Ref { local, .. } => {
                            self.check_local(*local, "call ref argument")?
                        }
                        mir::CallArg::PlaceRef { place, .. } => {
                            self.check_place(place, "call place-ref argument")?
                        }
                    }
                }
            }
            RValue::IsVariant { value, .. } => self.check_operand(value, "variant test")?,
            RValue::ParallelMap {
                worker,
                count,
                context,
                ..
            } => {
                if *worker as usize >= self.program.functions.len() {
                    return Err(format!(
                        "function `{}` parallel_map worker id {worker} is out of range",
                        self.function.symbol
                    ));
                }
                self.check_operand(count, "parallel_map count")?;
                if let Some(context) = context {
                    self.check_operand(context, "parallel_map context")?;
                }
            }
            RValue::ListLit { elems, .. }
            | RValue::TupleLit { elems, .. }
            | RValue::StructLit { fields: elems, .. }
            | RValue::EnumLit { fields: elems, .. } => {
                for elem in elems {
                    self.check_init(elem, "literal element")?;
                }
            }
            RValue::Field { base, .. } => self.check_place(base, "field base")?,
            RValue::Index { base, index, .. } => {
                self.check_place(base, "index base")?;
                self.check_operand(index, "index operand")?;
            }
            RValue::VectorLit { elems, .. } => {
                for elem in elems {
                    self.check_operand(elem, "vector element")?;
                }
            }
            RValue::VectorSplat { value, .. }
            | RValue::LaneExtract { vector: value, .. }
            | RValue::VectorReduceAdd { vector: value, .. }
            | RValue::VectorReduceMin { vector: value, .. }
            | RValue::VectorReduceMax { vector: value, .. }
            | RValue::VectorReverse { vector: value, .. } => {
                self.check_operand(value, "vector operand")?
            }
            RValue::LaneInsert {
                vector,
                index,
                value,
                ..
            } => {
                self.check_operand(vector, "lane insert vector")?;
                self.check_operand(index, "lane insert index")?;
                self.check_operand(value, "lane insert value")?;
            }
            RValue::VectorSelect {
                mask,
                if_true,
                if_false,
                ..
            } => {
                self.check_operand(mask, "vector select mask")?;
                self.check_operand(if_true, "vector select true")?;
                self.check_operand(if_false, "vector select false")?;
            }
            RValue::VectorAny { mask, .. } | RValue::VectorAll { mask, .. } => {
                self.check_operand(mask, "vector mask")?
            }
            RValue::VectorMin { lhs, rhs, .. } | RValue::VectorMax { lhs, rhs, .. } => {
                self.check_operand(lhs, "vector lhs")?;
                self.check_operand(rhs, "vector rhs")?;
            }
        }
        Ok(())
    }

    fn check_callee(&self, callee: &Callee) -> Result<(), String> {
        let check_function = |id: FunctionId, kind: &str| -> Result<(), String> {
            if id as usize >= self.program.functions.len() {
                Err(format!(
                    "function `{}` {kind} function id {id} is out of range",
                    self.function.symbol
                ))
            } else {
                Ok(())
            }
        };
        match callee {
            Callee::Function(id) => check_function(*id, "call"),
            Callee::ParallelMap(id) => check_function(*id, "parallel_map"),
            Callee::Extern(id) => {
                if *id as usize >= self.program.externs.len() {
                    Err(format!(
                        "function `{}` extern id {id} is out of range",
                        self.function.symbol
                    ))
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        }
    }
}

fn verify_function_mir(function: &mir::Function, program: &mir::Program) -> Result<(), String> {
    MirVerifier { function, program }.verify()
}

/// Minted proof/strip context supplied to passes (D403). Only proof-lite can
/// mint the facts token, so a pass can never trust caller-fabricated proofs.
#[derive(Default)]
pub struct PassContext<'a> {
    proved_checks: Option<&'a ProvedCheckFacts>,
}

impl<'a> PassContext<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_proved_checks(mut self, facts: &'a ProvedCheckFacts) -> Self {
        self.proved_checks = Some(facts);
        self
    }

    pub fn proved_checks(&self) -> Option<&ProvedCheckFacts> {
        self.proved_checks
    }
}

/// Named MIR pass contract (D403). Passes mutate only a candidate copy owned
/// by the pass manager; verification after the pass mints the next token.
pub trait MirPass {
    fn name(&self) -> &'static str;
    fn run(&self, program: &mut mir::Program, context: &PassContext<'_>) -> Result<(), PassError>;
}

/// Remove runtime `ensures` checks backed by minted proved facts (D401/D403).
/// This is never selected by default; callers must supply explicit facts.
pub struct ProvedCheckElimination;

impl MirPass for ProvedCheckElimination {
    fn name(&self) -> &'static str {
        "proved-check-elimination"
    }

    fn run(&self, program: &mut mir::Program, context: &PassContext<'_>) -> Result<(), PassError> {
        let facts = context
            .proved_checks()
            .ok_or(PassError::MissingFacts("proved-check-elimination"))?;
        let _ = crate::prove::strip_proved_check_facts(program, facts);
        Ok(())
    }
}

/// Safe scalar constant folding with conservative local constant propagation
/// and constant-condition branch simplification (D406).
///
/// Only literal-producing, non-trapping scalar operations are folded; a
/// trapping operation (overflow, division/remainder by zero) is preserved at
/// its original span so runtime trap behavior and evaluation order are
/// unchanged.
pub struct ConstantFolding;

impl MirPass for ConstantFolding {
    fn name(&self) -> &'static str {
        "constant-folding"
    }

    fn run(&self, program: &mut mir::Program, _context: &PassContext<'_>) -> Result<(), PassError> {
        for function in &mut program.functions {
            let mut env = BTreeMap::new();
            function.body = fold_stmts(std::mem::take(&mut function.body), &mut env);
        }
        Ok(())
    }
}

fn fold_stmts(stmts: Vec<mir::Stmt>, env: &mut BTreeMap<LocalId, mir::Operand>) -> Vec<mir::Stmt> {
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts {
        match stmt {
            mir::Stmt::Assign { local, value } => {
                let value = fold_rvalue(value, env);
                match &value {
                    mir::RValue::Copy(
                        constant @ (mir::Operand::Int(_)
                        | mir::Operand::Bool(_)
                        | mir::Operand::Unit),
                    ) => {
                        env.insert(local, constant.clone());
                    }
                    _ => {
                        env.remove(&local);
                    }
                }
                out.push(mir::Stmt::Assign { local, value });
            }
            mir::Stmt::AssignPlace { place, ty, value } => {
                let value = fold_rvalue(value, env);
                let place = fold_place(place, env);
                for id in place_base_locals(&place) {
                    env.remove(&id);
                }
                out.push(mir::Stmt::AssignPlace { place, ty, value });
            }
            mir::Stmt::CompoundAssign {
                place,
                ty,
                op,
                value,
                span,
            } => {
                let value = fold_rvalue(value, env);
                let place = fold_place(place, env);
                for id in place_base_locals(&place) {
                    env.remove(&id);
                }
                out.push(mir::Stmt::CompoundAssign {
                    place,
                    ty,
                    op,
                    value,
                    span,
                });
            }
            mir::Stmt::Swap { left, right, ty } => {
                let left = fold_place(left, env);
                let right = fold_place(right, env);
                for id in place_base_locals(&left)
                    .into_iter()
                    .chain(place_base_locals(&right))
                {
                    env.remove(&id);
                }
                out.push(mir::Stmt::Swap { left, right, ty });
            }
            mir::Stmt::Destructure { value, ty, targets } => {
                let value = fold_rvalue(value, env);
                for target in &targets {
                    if let Some(local) = target.local {
                        env.remove(&local);
                    }
                }
                out.push(mir::Stmt::Destructure { value, ty, targets });
            }
            mir::Stmt::Expr(value) => {
                out.push(mir::Stmt::Expr(fold_rvalue(value, env)));
            }
            mir::Stmt::Drop(local) => {
                env.remove(&local);
                out.push(mir::Stmt::Drop(local));
            }
            mir::Stmt::Return { value, span } => {
                out.push(mir::Stmt::Return {
                    value: value.map(|operand| fold_operand(env, operand)),
                    span,
                });
            }
            mir::Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond = fold_operand(env, cond);
                match cond {
                    mir::Operand::Bool(true) => {
                        out.extend(fold_stmts(then_body, env));
                    }
                    mir::Operand::Bool(false) => {
                        out.extend(fold_stmts(else_body, env));
                    }
                    _ => {
                        let mut then_env = env.clone();
                        let then_body = fold_stmts(then_body, &mut then_env);
                        let mut else_env = env.clone();
                        let else_body = fold_stmts(else_body, &mut else_env);
                        *env = intersect_env(&then_env, &else_env);
                        out.push(mir::Stmt::If {
                            cond,
                            then_body,
                            else_body,
                        });
                    }
                }
            }
            mir::Stmt::Loop { body } => {
                let mut written = BTreeSet::new();
                collect_written_stmts(&body, &mut written);
                let mut body_env = env.clone();
                for id in &written {
                    body_env.remove(id);
                }
                let body = fold_stmts(body, &mut body_env);
                for id in written {
                    env.remove(&id);
                }
                out.push(mir::Stmt::Loop { body });
            }
            mir::Stmt::ForRange {
                var,
                start,
                end,
                body,
                loop_id,
            } => {
                let start = fold_operand(env, start);
                let end = fold_operand(env, end);
                let mut written = BTreeSet::new();
                written.insert(var);
                collect_written_stmts(&body, &mut written);
                let mut body_env = env.clone();
                for id in &written {
                    body_env.remove(id);
                }
                let body = fold_stmts(body, &mut body_env);
                for id in written {
                    env.remove(&id);
                }
                out.push(mir::Stmt::ForRange {
                    var,
                    start,
                    end,
                    body,
                    loop_id,
                });
            }
            mir::Stmt::ForList {
                var,
                list,
                elem_ty,
                body,
                loop_id,
            } => {
                let mut written = BTreeSet::new();
                written.insert(var);
                collect_written_stmts(&body, &mut written);
                let mut body_env = env.clone();
                for id in &written {
                    body_env.remove(id);
                }
                let body = fold_stmts(body, &mut body_env);
                for id in written {
                    env.remove(&id);
                }
                out.push(mir::Stmt::ForList {
                    var,
                    list,
                    elem_ty,
                    body,
                    loop_id,
                });
            }
            mir::Stmt::Match {
                scrutinee,
                ty,
                arms,
                span,
            } => {
                let mut merged: Option<BTreeMap<LocalId, mir::Operand>> = None;
                let mut arms_out = Vec::with_capacity(arms.len());
                for arm in arms {
                    let mut arm_env = env.clone();
                    for binding in &arm.bindings {
                        arm_env.remove(binding);
                    }
                    let body = fold_stmts(arm.body, &mut arm_env);
                    merged = Some(match merged {
                        Some(previous) => intersect_env(&previous, &arm_env),
                        None => arm_env,
                    });
                    arms_out.push(mir::Arm {
                        variant: arm.variant,
                        bindings: arm.bindings,
                        body,
                    });
                }
                if let Some(merged) = merged {
                    *env = merged;
                }
                out.push(mir::Stmt::Match {
                    scrutinee,
                    ty,
                    arms: arms_out,
                    span,
                });
            }
            mir::Stmt::Break(span) => out.push(mir::Stmt::Break(span)),
            mir::Stmt::Continue(span) => out.push(mir::Stmt::Continue(span)),
            mir::Stmt::Check(mut check) => {
                check.cond = fold_operand(env, check.cond);
                out.push(mir::Stmt::Check(check));
            }
        }
    }
    out
}

fn intersect_env(
    left: &BTreeMap<LocalId, mir::Operand>,
    right: &BTreeMap<LocalId, mir::Operand>,
) -> BTreeMap<LocalId, mir::Operand> {
    left.iter()
        .filter(|(id, value)| right.get(id) == Some(*value))
        .map(|(id, value)| (*id, value.clone()))
        .collect()
}

fn fold_operand(env: &BTreeMap<LocalId, mir::Operand>, operand: mir::Operand) -> mir::Operand {
    match operand {
        mir::Operand::Local(id) => env.get(&id).cloned().unwrap_or(mir::Operand::Local(id)),
        other => other,
    }
}

fn fold_place(place: mir::Place, env: &BTreeMap<LocalId, mir::Operand>) -> mir::Place {
    match place {
        mir::Place::Local(id) => mir::Place::Local(id),
        mir::Place::Field {
            base,
            base_ty,
            field,
        } => mir::Place::Field {
            base: Box::new(fold_place(*base, env)),
            base_ty,
            field,
        },
        mir::Place::Index {
            base,
            base_ty,
            index,
            elem_ty,
            span,
        } => mir::Place::Index {
            base: Box::new(fold_place(*base, env)),
            base_ty,
            index: fold_operand(env, index),
            elem_ty,
            span,
        },
        mir::Place::Lane {
            base,
            base_ty,
            index,
            elem_ty,
            lanes,
            span,
        } => mir::Place::Lane {
            base: Box::new(fold_place(*base, env)),
            base_ty,
            index: fold_operand(env, index),
            elem_ty,
            lanes,
            span,
        },
    }
}

fn place_base_locals(place: &mir::Place) -> Vec<LocalId> {
    let mut out = Vec::new();
    collect_place_base_locals(place, &mut out);
    out
}

fn collect_place_base_locals(place: &mir::Place, out: &mut Vec<LocalId>) {
    match place {
        mir::Place::Local(id) => out.push(*id),
        mir::Place::Field { base, .. }
        | mir::Place::Index { base, .. }
        | mir::Place::Lane { base, .. } => collect_place_base_locals(base, out),
    }
}

fn fold_rvalue(value: mir::RValue, env: &mut BTreeMap<LocalId, mir::Operand>) -> mir::RValue {
    match value {
        mir::RValue::Copy(operand) => mir::RValue::Copy(fold_operand(env, operand)),
        mir::RValue::StrLit(value) => mir::RValue::StrLit(value),
        mir::RValue::MoveLocal(id) => mir::RValue::MoveLocal(id),
        mir::RValue::Clone { place, ty } => mir::RValue::Clone {
            place: fold_place(place, env),
            ty,
        },
        mir::RValue::Unary { op, operand, span } => {
            let operand = fold_operand(env, operand);
            if let Some(constant) = folded_unary(op, &operand) {
                mir::RValue::Copy(constant)
            } else {
                mir::RValue::Unary { op, operand, span }
            }
        }
        mir::RValue::Binary {
            op,
            lhs,
            rhs,
            span,
            ty,
        } => {
            let lhs = fold_operand(env, lhs);
            let rhs = fold_operand(env, rhs);
            if let Some(constant) = folded_binary(op, &lhs, &rhs) {
                mir::RValue::Copy(constant)
            } else {
                mir::RValue::Binary {
                    op,
                    lhs,
                    rhs,
                    span,
                    ty,
                }
            }
        }
        mir::RValue::Call {
            callee,
            args,
            ret_ty,
        } => {
            let mut folded_args = Vec::with_capacity(args.len());
            let mut mutated = false;
            for arg in args {
                match arg {
                    mir::CallArg::Value(operand) => {
                        folded_args.push(mir::CallArg::Value(fold_operand(env, operand)));
                    }
                    mir::CallArg::Owned(owned) => {
                        folded_args.push(mir::CallArg::Owned(owned));
                    }
                    mir::CallArg::Ref { local, mutable } => {
                        if mutable {
                            mutated = true;
                        }
                        folded_args.push(mir::CallArg::Ref { local, mutable });
                    }
                    mir::CallArg::PlaceRef { place, mutable } => {
                        if mutable {
                            mutated = true;
                        }
                        folded_args.push(mir::CallArg::PlaceRef {
                            place: fold_place(place, env),
                            mutable,
                        });
                    }
                }
            }
            if mutated {
                env.clear();
            }
            mir::RValue::Call {
                callee,
                args: folded_args,
                ret_ty,
            }
        }
        mir::RValue::Print { arg } => mir::RValue::Print {
            arg: fold_operand(env, arg),
        },
        mir::RValue::Len { operand } => mir::RValue::Len {
            operand: fold_operand(env, operand),
        },
        mir::RValue::IsVariant { value, ty, variant } => mir::RValue::IsVariant {
            value: fold_operand(env, value),
            ty,
            variant,
        },
        mir::RValue::ParallelMap {
            worker,
            count,
            context,
            span,
        } => mir::RValue::ParallelMap {
            worker,
            count: fold_operand(env, count),
            context: context.map(|operand| fold_operand(env, operand)),
            span,
        },
        mir::RValue::ListLit { elem_ty, elems } => mir::RValue::ListLit {
            elem_ty,
            elems: elems.into_iter().map(|init| fold_init(init, env)).collect(),
        },
        mir::RValue::TupleLit { ty, elems } => mir::RValue::TupleLit {
            ty,
            elems: elems.into_iter().map(|init| fold_init(init, env)).collect(),
        },
        mir::RValue::StructLit {
            struct_name,
            fields,
        } => mir::RValue::StructLit {
            struct_name,
            fields: fields
                .into_iter()
                .map(|init| fold_init(init, env))
                .collect(),
        },
        mir::RValue::EnumLit {
            ty,
            variant,
            fields,
        } => mir::RValue::EnumLit {
            ty,
            variant,
            fields: fields
                .into_iter()
                .map(|init| fold_init(init, env))
                .collect(),
        },
        mir::RValue::Field { base, field, ty } => mir::RValue::Field {
            base: fold_place(base, env),
            field,
            ty,
        },
        mir::RValue::Index {
            base,
            index,
            elem_ty,
            span,
        } => mir::RValue::Index {
            base: fold_place(base, env),
            index: fold_operand(env, index),
            elem_ty,
            span,
        },
        mir::RValue::VectorLit {
            elem_ty,
            lanes,
            elems,
        } => mir::RValue::VectorLit {
            elem_ty,
            lanes,
            elems: elems
                .into_iter()
                .map(|operand| fold_operand(env, operand))
                .collect(),
        },
        mir::RValue::VectorSplat {
            elem_ty,
            lanes,
            value,
        } => mir::RValue::VectorSplat {
            elem_ty,
            lanes,
            value: fold_operand(env, value),
        },
        mir::RValue::LaneExtract {
            vector,
            index,
            elem_ty,
            lanes,
            span,
        } => mir::RValue::LaneExtract {
            vector: fold_operand(env, vector),
            index: fold_operand(env, index),
            elem_ty,
            lanes,
            span,
        },
        mir::RValue::LaneInsert {
            vector,
            index,
            value,
            elem_ty,
            lanes,
            span,
        } => mir::RValue::LaneInsert {
            vector: fold_operand(env, vector),
            index: fold_operand(env, index),
            value: fold_operand(env, value),
            elem_ty,
            lanes,
            span,
        },
        mir::RValue::VectorSelect {
            mask,
            if_true,
            if_false,
            elem_ty,
            lanes,
        } => mir::RValue::VectorSelect {
            mask: fold_operand(env, mask),
            if_true: fold_operand(env, if_true),
            if_false: fold_operand(env, if_false),
            elem_ty,
            lanes,
        },
        mir::RValue::VectorAny { mask, lanes } => mir::RValue::VectorAny {
            mask: fold_operand(env, mask),
            lanes,
        },
        mir::RValue::VectorAll { mask, lanes } => mir::RValue::VectorAll {
            mask: fold_operand(env, mask),
            lanes,
        },
        mir::RValue::VectorReduceAdd {
            vector,
            lanes,
            span,
        } => mir::RValue::VectorReduceAdd {
            vector: fold_operand(env, vector),
            lanes,
            span,
        },
        mir::RValue::VectorReduceMin { vector, lanes } => mir::RValue::VectorReduceMin {
            vector: fold_operand(env, vector),
            lanes,
        },
        mir::RValue::VectorReduceMax { vector, lanes } => mir::RValue::VectorReduceMax {
            vector: fold_operand(env, vector),
            lanes,
        },
        mir::RValue::VectorMin { lhs, rhs, lanes } => mir::RValue::VectorMin {
            lhs: fold_operand(env, lhs),
            rhs: fold_operand(env, rhs),
            lanes,
        },
        mir::RValue::VectorMax { lhs, rhs, lanes } => mir::RValue::VectorMax {
            lhs: fold_operand(env, lhs),
            rhs: fold_operand(env, rhs),
            lanes,
        },
        mir::RValue::VectorReverse {
            vector,
            elem_ty,
            lanes,
        } => mir::RValue::VectorReverse {
            vector: fold_operand(env, vector),
            elem_ty,
            lanes,
        },
    }
}

fn fold_init(init: mir::Init, env: &BTreeMap<LocalId, mir::Operand>) -> mir::Init {
    match init {
        mir::Init::Copy(operand) => mir::Init::Copy(fold_operand(env, operand)),
        mir::Init::Owned(owned) => mir::Init::Owned(owned),
    }
}

fn folded_unary(op: UnaryOp, operand: &mir::Operand) -> Option<mir::Operand> {
    match (op, operand) {
        (UnaryOp::Not, mir::Operand::Bool(flag)) => Some(mir::Operand::Bool(!flag)),
        (UnaryOp::Neg, mir::Operand::Int(number)) => number.checked_neg().map(mir::Operand::Int),
        _ => None,
    }
}

fn folded_binary(op: BinOp, lhs: &mir::Operand, rhs: &mir::Operand) -> Option<mir::Operand> {
    match (op, lhs, rhs) {
        (BinOp::Add, mir::Operand::Int(a), mir::Operand::Int(b)) => {
            a.checked_add(*b).map(mir::Operand::Int)
        }
        (BinOp::Sub, mir::Operand::Int(a), mir::Operand::Int(b)) => {
            a.checked_sub(*b).map(mir::Operand::Int)
        }
        (BinOp::Mul, mir::Operand::Int(a), mir::Operand::Int(b)) => {
            a.checked_mul(*b).map(mir::Operand::Int)
        }
        (BinOp::Div, mir::Operand::Int(a), mir::Operand::Int(b)) if *b != 0 => {
            a.checked_div(*b).map(mir::Operand::Int)
        }
        (BinOp::Mod, mir::Operand::Int(a), mir::Operand::Int(b)) if *b != 0 => {
            a.checked_rem(*b).map(mir::Operand::Int)
        }
        (BinOp::Eq, mir::Operand::Int(a), mir::Operand::Int(b)) => Some(mir::Operand::Bool(a == b)),
        (BinOp::Ne, mir::Operand::Int(a), mir::Operand::Int(b)) => Some(mir::Operand::Bool(a != b)),
        (BinOp::Eq, mir::Operand::Bool(a), mir::Operand::Bool(b)) => {
            Some(mir::Operand::Bool(a == b))
        }
        (BinOp::Ne, mir::Operand::Bool(a), mir::Operand::Bool(b)) => {
            Some(mir::Operand::Bool(a != b))
        }
        (BinOp::Eq, mir::Operand::Unit, mir::Operand::Unit) => Some(mir::Operand::Bool(true)),
        (BinOp::Ne, mir::Operand::Unit, mir::Operand::Unit) => Some(mir::Operand::Bool(false)),
        (BinOp::Eq, mir::Operand::StrLit(a), mir::Operand::StrLit(b)) => {
            Some(mir::Operand::Bool(a == b))
        }
        (BinOp::Ne, mir::Operand::StrLit(a), mir::Operand::StrLit(b)) => {
            Some(mir::Operand::Bool(a != b))
        }
        (BinOp::Lt, mir::Operand::Int(a), mir::Operand::Int(b)) => Some(mir::Operand::Bool(a < b)),
        (BinOp::Le, mir::Operand::Int(a), mir::Operand::Int(b)) => Some(mir::Operand::Bool(a <= b)),
        (BinOp::Gt, mir::Operand::Int(a), mir::Operand::Int(b)) => Some(mir::Operand::Bool(a > b)),
        (BinOp::Ge, mir::Operand::Int(a), mir::Operand::Int(b)) => Some(mir::Operand::Bool(a >= b)),
        _ => None,
    }
}

fn collect_rvalue_writes(value: &mir::RValue, out: &mut BTreeSet<LocalId>) {
    if let mir::RValue::Call { args, .. } = value {
        for arg in args {
            match arg {
                mir::CallArg::Ref {
                    local,
                    mutable: true,
                } => {
                    out.insert(*local);
                }
                mir::CallArg::PlaceRef {
                    place,
                    mutable: true,
                } => {
                    for id in place_base_locals(place) {
                        out.insert(id);
                    }
                }
                _ => {}
            }
        }
    }
}

fn collect_written_stmts(stmts: &[mir::Stmt], out: &mut BTreeSet<LocalId>) {
    for stmt in stmts {
        match stmt {
            mir::Stmt::Assign { local, value } => {
                out.insert(*local);
                collect_rvalue_writes(value, out);
            }
            mir::Stmt::AssignPlace { place, value, .. } => {
                for id in place_base_locals(place) {
                    out.insert(id);
                }
                collect_rvalue_writes(value, out);
            }
            mir::Stmt::CompoundAssign { place, value, .. } => {
                for id in place_base_locals(place) {
                    out.insert(id);
                }
                collect_rvalue_writes(value, out);
            }
            mir::Stmt::Swap { left, right, .. } => {
                for id in place_base_locals(left)
                    .into_iter()
                    .chain(place_base_locals(right))
                {
                    out.insert(id);
                }
            }
            mir::Stmt::Destructure { value, targets, .. } => {
                for target in targets {
                    if let Some(local) = target.local {
                        out.insert(local);
                    }
                }
                collect_rvalue_writes(value, out);
            }
            mir::Stmt::Expr(value) => collect_rvalue_writes(value, out),
            mir::Stmt::Drop(local) => {
                out.insert(*local);
            }
            mir::Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_written_stmts(then_body, out);
                collect_written_stmts(else_body, out);
            }
            mir::Stmt::Loop { body } => collect_written_stmts(body, out),
            mir::Stmt::ForRange { var, body, .. } => {
                out.insert(*var);
                collect_written_stmts(body, out);
            }
            mir::Stmt::ForList { var, body, .. } => {
                out.insert(*var);
                collect_written_stmts(body, out);
            }
            mir::Stmt::Match { arms, .. } => {
                for arm in arms {
                    for binding in &arm.bindings {
                        out.insert(*binding);
                    }
                    collect_written_stmts(&arm.body, out);
                }
            }
            mir::Stmt::Return { .. }
            | mir::Stmt::Break(_)
            | mir::Stmt::Continue(_)
            | mir::Stmt::Check(_) => {}
        }
    }
}

/// Safe dead-code elimination (D406). Removes assignments to copy-typed locals
/// that are never read and have no drop, plus side-effect-free `Expr` copies,
/// iterating to a fixed point. Affine locals, parameters, and any trapping or
/// effectful rvalue are preserved.
pub struct DeadCodeElimination;

impl MirPass for DeadCodeElimination {
    fn name(&self) -> &'static str {
        "dead-code-elimination"
    }

    fn run(&self, program: &mut mir::Program, _context: &PassContext<'_>) -> Result<(), PassError> {
        let defs = crate::hir::TypeDefs {
            structs: &program.structs,
            enums: &program.enums,
        };
        for function in &mut program.functions {
            let params: BTreeSet<LocalId> = function.params.iter().copied().collect();
            loop {
                let mut reads = BTreeSet::new();
                collect_reads_stmts(&function.body, &mut reads);
                let mut changed = false;
                function.body = prune_stmts(
                    std::mem::take(&mut function.body),
                    &defs,
                    &function.locals,
                    &params,
                    &reads,
                    &mut changed,
                );
                if !changed {
                    break;
                }
            }
        }
        Ok(())
    }
}

fn prune_stmts(
    stmts: Vec<mir::Stmt>,
    defs: &crate::hir::TypeDefs<'_>,
    locals: &[mir::Local],
    params: &BTreeSet<LocalId>,
    reads: &BTreeSet<LocalId>,
    changed: &mut bool,
) -> Vec<mir::Stmt> {
    let mut out = Vec::with_capacity(stmts.len());
    for stmt in stmts {
        match stmt {
            mir::Stmt::Assign { local, value }
                if removable_dead_assign(local, &value, defs, locals, params, reads) =>
            {
                *changed = true;
            }
            mir::Stmt::Expr(value) if rvalue_is_pure_copy(&value) => {
                *changed = true;
            }
            mir::Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                out.push(mir::Stmt::If {
                    cond,
                    then_body: prune_stmts(then_body, defs, locals, params, reads, changed),
                    else_body: prune_stmts(else_body, defs, locals, params, reads, changed),
                });
            }
            mir::Stmt::Loop { body } => {
                out.push(mir::Stmt::Loop {
                    body: prune_stmts(body, defs, locals, params, reads, changed),
                });
            }
            mir::Stmt::ForRange {
                var,
                start,
                end,
                body,
                loop_id,
            } => {
                out.push(mir::Stmt::ForRange {
                    var,
                    start,
                    end,
                    body: prune_stmts(body, defs, locals, params, reads, changed),
                    loop_id,
                });
            }
            mir::Stmt::ForList {
                var,
                list,
                elem_ty,
                body,
                loop_id,
            } => {
                out.push(mir::Stmt::ForList {
                    var,
                    list,
                    elem_ty,
                    body: prune_stmts(body, defs, locals, params, reads, changed),
                    loop_id,
                });
            }
            mir::Stmt::Match {
                scrutinee,
                ty,
                arms,
                span,
            } => {
                let arms = arms
                    .into_iter()
                    .map(|arm| mir::Arm {
                        variant: arm.variant,
                        bindings: arm.bindings,
                        body: prune_stmts(arm.body, defs, locals, params, reads, changed),
                    })
                    .collect();
                out.push(mir::Stmt::Match {
                    scrutinee,
                    ty,
                    arms,
                    span,
                });
            }
            other => out.push(other),
        }
    }
    out
}

fn removable_dead_assign(
    local: LocalId,
    value: &mir::RValue,
    defs: &crate::hir::TypeDefs<'_>,
    locals: &[mir::Local],
    params: &BTreeSet<LocalId>,
    reads: &BTreeSet<LocalId>,
) -> bool {
    if params.contains(&local) || reads.contains(&local) {
        return false;
    }
    let Some(info) = locals.get(local as usize) else {
        return false;
    };
    defs.is_copy(&info.ty) && rvalue_is_pure_copy(value)
}

fn rvalue_is_pure_copy(value: &mir::RValue) -> bool {
    matches!(value, mir::RValue::Copy(_))
}

fn collect_reads_stmts(stmts: &[mir::Stmt], out: &mut BTreeSet<LocalId>) {
    for stmt in stmts {
        match stmt {
            mir::Stmt::Assign { value, .. } => collect_reads_rvalue(value, out),
            mir::Stmt::AssignPlace { place, value, .. } => {
                collect_reads_place(place, out);
                collect_reads_rvalue(value, out);
            }
            mir::Stmt::CompoundAssign { place, value, .. } => {
                collect_reads_place(place, out);
                collect_reads_rvalue(value, out);
            }
            mir::Stmt::Swap { left, right, .. } => {
                collect_reads_place(left, out);
                collect_reads_place(right, out);
            }
            mir::Stmt::Destructure { value, .. } => collect_reads_rvalue(value, out),
            mir::Stmt::Expr(value) => collect_reads_rvalue(value, out),
            mir::Stmt::Drop(local) => {
                out.insert(*local);
            }
            mir::Stmt::Return { value, .. } => {
                if let Some(operand) = value {
                    collect_reads_operand(operand, out);
                }
            }
            mir::Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                collect_reads_operand(cond, out);
                collect_reads_stmts(then_body, out);
                collect_reads_stmts(else_body, out);
            }
            mir::Stmt::Loop { body } => collect_reads_stmts(body, out),
            mir::Stmt::ForRange {
                start, end, body, ..
            } => {
                collect_reads_operand(start, out);
                collect_reads_operand(end, out);
                collect_reads_stmts(body, out);
            }
            mir::Stmt::ForList { list, body, .. } => {
                out.insert(*list);
                collect_reads_stmts(body, out);
            }
            mir::Stmt::Match {
                scrutinee, arms, ..
            } => {
                out.insert(*scrutinee);
                for arm in arms {
                    collect_reads_stmts(&arm.body, out);
                }
            }
            mir::Stmt::Check(check) => collect_reads_operand(&check.cond, out),
            mir::Stmt::Break(_) | mir::Stmt::Continue(_) => {}
        }
    }
}

fn collect_reads_operand(operand: &mir::Operand, out: &mut BTreeSet<LocalId>) {
    if let mir::Operand::Local(id) = operand {
        out.insert(*id);
    }
}

fn collect_reads_owned(owned: &mir::OwnedVal, out: &mut BTreeSet<LocalId>) {
    if let mir::OwnedVal::Local(id) = owned {
        out.insert(*id);
    }
}

fn collect_reads_init(init: &mir::Init, out: &mut BTreeSet<LocalId>) {
    match init {
        mir::Init::Copy(operand) => collect_reads_operand(operand, out),
        mir::Init::Owned(owned) => collect_reads_owned(owned, out),
    }
}

fn collect_reads_place(place: &mir::Place, out: &mut BTreeSet<LocalId>) {
    match place {
        mir::Place::Local(id) => {
            out.insert(*id);
        }
        mir::Place::Field { base, .. } => collect_reads_place(base, out),
        mir::Place::Index { base, index, .. } | mir::Place::Lane { base, index, .. } => {
            collect_reads_place(base, out);
            collect_reads_operand(index, out);
        }
    }
}

fn collect_reads_rvalue(value: &mir::RValue, out: &mut BTreeSet<LocalId>) {
    match value {
        mir::RValue::Copy(operand) => collect_reads_operand(operand, out),
        mir::RValue::StrLit(_) => {}
        mir::RValue::MoveLocal(id) => {
            out.insert(*id);
        }
        mir::RValue::Clone { place, .. } => collect_reads_place(place, out),
        mir::RValue::Unary { operand, .. } => collect_reads_operand(operand, out),
        mir::RValue::Binary { lhs, rhs, .. } => {
            collect_reads_operand(lhs, out);
            collect_reads_operand(rhs, out);
        }
        mir::RValue::Call { args, .. } => {
            for arg in args {
                match arg {
                    mir::CallArg::Value(operand) => collect_reads_operand(operand, out),
                    mir::CallArg::Owned(owned) => collect_reads_owned(owned, out),
                    mir::CallArg::Ref { local, .. } => {
                        out.insert(*local);
                    }
                    mir::CallArg::PlaceRef { place, .. } => collect_reads_place(place, out),
                }
            }
        }
        mir::RValue::Print { arg } => collect_reads_operand(arg, out),
        mir::RValue::Len { operand } => collect_reads_operand(operand, out),
        mir::RValue::IsVariant { value, .. } => collect_reads_operand(value, out),
        mir::RValue::ParallelMap { count, context, .. } => {
            collect_reads_operand(count, out);
            if let Some(operand) = context {
                collect_reads_operand(operand, out);
            }
        }
        mir::RValue::ListLit { elems, .. }
        | mir::RValue::TupleLit { elems, .. }
        | mir::RValue::StructLit { fields: elems, .. }
        | mir::RValue::EnumLit { fields: elems, .. } => {
            for init in elems {
                collect_reads_init(init, out);
            }
        }
        mir::RValue::Field { base, .. } => collect_reads_place(base, out),
        mir::RValue::Index { base, index, .. } => {
            collect_reads_place(base, out);
            collect_reads_operand(index, out);
        }
        mir::RValue::VectorLit { elems, .. } => {
            for operand in elems {
                collect_reads_operand(operand, out);
            }
        }
        mir::RValue::VectorSplat { value, .. } => collect_reads_operand(value, out),
        mir::RValue::LaneExtract { vector, index, .. } => {
            collect_reads_operand(vector, out);
            collect_reads_operand(index, out);
        }
        mir::RValue::LaneInsert {
            vector,
            index,
            value,
            ..
        } => {
            collect_reads_operand(vector, out);
            collect_reads_operand(index, out);
            collect_reads_operand(value, out);
        }
        mir::RValue::VectorSelect {
            mask,
            if_true,
            if_false,
            ..
        } => {
            collect_reads_operand(mask, out);
            collect_reads_operand(if_true, out);
            collect_reads_operand(if_false, out);
        }
        mir::RValue::VectorAny { mask, .. } | mir::RValue::VectorAll { mask, .. } => {
            collect_reads_operand(mask, out);
        }
        mir::RValue::VectorReduceAdd { vector, .. }
        | mir::RValue::VectorReduceMin { vector, .. }
        | mir::RValue::VectorReduceMax { vector, .. }
        | mir::RValue::VectorReverse { vector, .. } => {
            collect_reads_operand(vector, out);
        }
        mir::RValue::VectorMin { lhs, rhs, .. } | mir::RValue::VectorMax { lhs, rhs, .. } => {
            collect_reads_operand(lhs, out);
            collect_reads_operand(rhs, out);
        }
    }
}

/// Deterministic before/after dump surfaces for one pass step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassDump {
    pub mir: String,
    pub cfg: String,
    pub machine_ir: String,
}

impl PassDump {
    pub fn capture(program: &mir::Program) -> Self {
        let cfgs = crate::cfg::build_program_cfgs(program);
        Self {
            mir: format!("{:?}", program.functions),
            cfg: format!("{cfgs:?}"),
            machine_ir: MACHINE_IR_VIEW_UNAVAILABLE.to_string(),
        }
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "mir: {}", self.mir);
        let _ = writeln!(out, "cfg: {}", self.cfg);
        let _ = writeln!(out, "machine-ir: {}", self.machine_ir);
        out
    }
}

/// One executed pass in the explicit order, with before/after dumps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassStep {
    pub name: String,
    pub before: PassDump,
    pub after: PassDump,
    pub changed: bool,
}

impl PassStep {
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "pass {} changed={}",
            self.name,
            if self.changed { "true" } else { "false" }
        );
        let _ = writeln!(out, "before:");
        out.push_str(&self.before.render());
        let _ = writeln!(out, "after:");
        out.push_str(&self.after.render());
        out
    }
}

/// Complete deterministic pass-run result with verified final program.
pub struct PassRun {
    pub program: VerifiedProgram,
    pub steps: Vec<PassStep>,
}

impl PassRun {
    pub fn render(&self) -> String {
        let names: Vec<&str> = self.steps.iter().map(|step| step.name.as_str()).collect();
        let mut out = String::new();
        let _ = writeln!(
            out,
            "pass-run order=[{}] steps={} verified=true",
            names.join(","),
            self.steps.len()
        );
        for step in &self.steps {
            out.push_str(&step.render());
        }
        out
    }
}

/// Explicit ordered pass manager (D403). `canonical` names the current
/// repository pass order; callers may construct custom orders in tests.
pub struct PassManager {
    passes: Vec<Box<dyn MirPass>>,
}

impl PassManager {
    /// Current repository opt-in pass order (D406): constant folding, dead
    /// code elimination, then proved-check elimination.
    pub fn canonical() -> Self {
        Self::from_names(OPT_IN_PASS_ORDER).expect("canonical pass order is valid")
    }

    /// Build an explicit ordered pass list from registered opt-in names.
    pub fn from_names(names: &[&str]) -> Result<Self, PassError> {
        let mut passes: Vec<Box<dyn MirPass>> = Vec::with_capacity(names.len());
        for name in names {
            let pass: Box<dyn MirPass> = match *name {
                "constant-folding" => Box::new(ConstantFolding),
                "dead-code-elimination" => Box::new(DeadCodeElimination),
                "proved-check-elimination" => Box::new(ProvedCheckElimination),
                other => return Err(PassError::UnknownPass(other.to_string())),
            };
            passes.push(pass);
        }
        Self::with_passes(passes)
    }

    pub fn with_passes(passes: Vec<Box<dyn MirPass>>) -> Result<Self, PassError> {
        if passes.is_empty() {
            return Err(PassError::EmptyPassList);
        }
        let mut names = std::collections::BTreeSet::new();
        for pass in &passes {
            if !names.insert(pass.name()) {
                return Err(PassError::DuplicatePass(pass.name().to_string()));
            }
        }
        Ok(Self { passes })
    }

    pub fn pass_names(&self) -> Vec<&'static str> {
        self.passes.iter().map(|pass| pass.name()).collect()
    }

    /// Run passes in the explicit order, verifying and minting a fresh token
    /// after each pass. Any pass error or failed verification returns without
    /// exposing a partially processed program.
    pub fn run(
        &self,
        initial: VerifiedProgram,
        context: &PassContext<'_>,
    ) -> Result<PassRun, PassError> {
        let mut current = initial;
        let mut steps = Vec::with_capacity(self.passes.len());
        for pass in &self.passes {
            let before = PassDump::capture(current.program());
            let mut candidate = current.program.clone();
            pass.run(&mut candidate, context)?;
            let after = PassDump::capture(&candidate);
            let verified = verify(candidate).map_err(|error| {
                PassError::Verification(format!("after pass `{}`: {}", pass.name(), error.render()))
            })?;
            let changed = before != after;
            steps.push(PassStep {
                name: pass.name().to_string(),
                before,
                after,
                changed,
            });
            current = verified;
        }
        Ok(PassRun {
            program: current,
            steps,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source_program(source: &str) -> (crate::hir::Program, mir::Program) {
        let hir = crate::compile_to_hir(source, "pass_test.octo").expect("source compiles");
        let program = crate::lower::lower(&hir);
        (hir, program)
    }

    struct RenameStub {
        name: &'static str,
        suffix: &'static str,
    }

    impl MirPass for RenameStub {
        fn name(&self) -> &'static str {
            self.name
        }

        fn run(
            &self,
            program: &mut mir::Program,
            _context: &PassContext<'_>,
        ) -> Result<(), PassError> {
            fn rename(stmts: &mut [mir::Stmt], from: &str, to: &str) {
                for stmt in stmts {
                    match stmt {
                        mir::Stmt::Check(check) => {
                            if check.function == from {
                                check.function = to.to_string();
                            }
                        }
                        mir::Stmt::If {
                            then_body,
                            else_body,
                            ..
                        } => {
                            rename(then_body, from, to);
                            rename(else_body, from, to);
                        }
                        mir::Stmt::Loop { body } => rename(body, from, to),
                        mir::Stmt::ForRange { body, .. } | mir::Stmt::ForList { body, .. } => {
                            rename(body, from, to)
                        }
                        mir::Stmt::Match { arms, .. } => {
                            for arm in arms {
                                rename(&mut arm.body, from, to);
                            }
                        }
                        _ => {}
                    }
                }
            }
            if let Some(function) = program.functions.first_mut() {
                let from = function.name.clone();
                function.name.push_str(self.suffix);
                let to = function.name.clone();
                rename(&mut function.body, &from, &to);
            }
            Ok(())
        }
    }

    #[test]
    fn verifies_tokens_enforces_order_and_records_dumps() {
        let (_, program) = source_program(
            "def good(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 1\n    return x + 1\n\ndef main():\n    print(good(1))\n",
        );
        let verified = verify(program).expect("program verifies");
        assert_eq!(verified.program().functions.len(), 2);
        let token_names = verify(verified.program().clone())
            .expect("clone verifies")
            .into_program();
        assert_eq!(token_names.functions.len(), 2);

        let manager = PassManager::with_passes(vec![
            Box::new(RenameStub {
                name: "first",
                suffix: "_a",
            }),
            Box::new(RenameStub {
                name: "second",
                suffix: "_b",
            }),
        ])
        .expect("unique pass names");
        assert_eq!(manager.pass_names(), vec!["first", "second"]);
        let context = PassContext::new();
        let run = manager
            .run(verified, &context)
            .expect("passes run in order");
        assert_eq!(run.steps.len(), 2);
        assert_eq!(run.steps[0].name, "first");
        assert_eq!(run.steps[1].name, "second");
        assert!(run.steps.iter().all(|step| step.changed));
        assert!(run.steps[0].after.mir.contains("name: \"good_a\""));
        assert!(run.steps[1].after.mir.contains("name: \"good_a_b\""));
        assert_eq!(run.program.program().functions[0].name, "good_a_b");
        let rendered = run.render();
        assert!(rendered.starts_with("pass-run order=[first,second] steps=2 verified=true\n"));
        assert!(rendered.contains("machine-ir: none"));

        let duplicate = PassManager::with_passes(vec![
            Box::new(RenameStub {
                name: "same",
                suffix: "_a",
            }),
            Box::new(RenameStub {
                name: "same",
                suffix: "_b",
            }),
        ]);
        assert_eq!(
            duplicate.err(),
            Some(PassError::DuplicatePass("same".to_string()))
        );
        assert!(matches!(
            PassManager::with_passes(Vec::new()),
            Err(PassError::EmptyPassList)
        ));
    }

    #[test]
    fn verifier_rejects_invalid_local_callee_and_check_references() {
        let source = "def main():\n    x: Int = 1\n    print(x)\n";
        let (_, program) = source_program(source);

        let mut invalid_local = program.clone();
        invalid_local.functions[0].body.push(mir::Stmt::Assign {
            local: 99,
            value: mir::RValue::Copy(mir::Operand::Int(1)),
        });
        let error = verify(invalid_local).err().expect("local rejected");
        assert!(error.render().contains("references local 99 out of range"));

        let mut invalid_callee = program.clone();
        invalid_callee.functions[0].body.push(mir::Stmt::Assign {
            local: 0,
            value: mir::RValue::Call {
                callee: Callee::Function(99),
                args: Vec::new(),
                ret_ty: crate::hir::Ty::None,
            },
        });
        let error = verify(invalid_callee).err().expect("callee rejected");
        assert!(error.render().contains("function id 99 is out of range"));

        let mut invalid_check = program.clone();
        let function_name = invalid_check.functions[0].name.clone();
        invalid_check.functions[0]
            .body
            .push(mir::Stmt::Check(mir::Check {
                kind: mir::CheckKind::Assert,
                cond: mir::Operand::Bool(true),
                span: crate::diag::Span::new(1, 1),
                function: format!("{function_name}_other"),
                clause: "True".to_string(),
            }));
        let error = verify(invalid_check).err().expect("check rejected");
        assert!(error.render().contains("check names"));
    }

    #[test]
    fn proved_check_elimination_requires_minted_facts_and_changes_only_proved_checks() {
        let source = "def good(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 1\n    return x + 1\n\ndef maybe(x: Int) -> Int:\n    ensures result == x + 2\n    assert x >= 0\n    return x\n\ndef main():\n    print(good(1))\n";
        let (hir, program) = source_program(source);
        let manager =
            PassManager::from_names(&["proved-check-elimination"]).expect("valid single pass");
        let context_without = PassContext::new();
        let error = manager
            .run(verify(program.clone()).expect("verifies"), &context_without)
            .err()
            .expect("minted facts required");
        assert_eq!(error, PassError::MissingFacts("proved-check-elimination"));
        assert_eq!(
            error.render(),
            "missing-facts: pass `proved-check-elimination` requires minted proved-check facts"
        );

        let facts = crate::prove::proved_check_facts(&hir);
        assert_eq!(facts.len(), 1);
        let context = PassContext::new().with_proved_checks(&facts);
        let run = manager
            .run(verify(program.clone()).expect("verifies"), &context)
            .expect("proved pass runs");
        assert_eq!(run.steps.len(), 1);
        assert_eq!(run.steps[0].name, "proved-check-elimination");
        assert!(run.steps[0].changed);
        assert!(
            !run.steps[0]
                .after
                .mir
                .contains("clause: \"result == x + 1\""),
            "proved ensures remained in after dump"
        );
        assert!(
            run.steps[0]
                .before
                .mir
                .contains("clause: \"result == x + 1\"")
        );
        assert!(
            run.steps[0]
                .after
                .mir
                .contains("clause: \"result == x + 2\"")
        );
        assert!(run.steps[0].after.mir.contains("clause: \"x >= 0\""));
        assert!(run.steps[0].after.mir.contains("kind: Assert"));
        assert!(run.steps[0].after.mir.contains("kind: Requires"));
        let final_program = run.program.into_program();
        let mut expected = program;
        let _ = crate::prove::strip_proved_check_facts(&mut expected, &facts);
        assert_eq!(
            PassDump::capture(&final_program),
            PassDump::capture(&expected)
        );
    }

    #[test]
    fn opt_in_pass_names_validate_and_canonical_order_is_explicit() {
        assert_eq!(
            PassManager::canonical().pass_names(),
            OPT_IN_PASS_ORDER.to_vec()
        );
        assert_eq!(
            PassManager::from_names(&["dead-code-elimination", "constant-folding"])
                .expect("custom order")
                .pass_names(),
            vec!["dead-code-elimination", "constant-folding"]
        );
        assert!(matches!(
            PassManager::from_names(&[]),
            Err(PassError::EmptyPassList)
        ));
        assert_eq!(
            PassManager::from_names(&["constant-folding", "constant-folding"])
                .err()
                .expect("duplicate rejected"),
            PassError::DuplicatePass("constant-folding".to_string())
        );
        let unknown = PassManager::from_names(&["mystery"])
            .err()
            .expect("unknown rejected");
        assert_eq!(unknown, PassError::UnknownPass("mystery".to_string()));
        assert!(unknown.render().contains("unknown pass `mystery`"));
        assert!(unknown.render().contains("constant-folding"));
    }

    #[test]
    fn constant_folding_simplifies_safe_scalars_and_preserves_traps() {
        let source = "def main():\n    x: Int = 2 + 3 * 4\n    y: Bool = 1 < 2\n    if y:\n        print(x)\n    else:\n        print(0)\n    if True:\n        print(7)\n    else:\n        print(8)\n    z: Int = 1 / 0\n    if z == 0:\n        print(9)\n    q: Int = 9223372036854775807 + 1\n    print(q)\n";
        let (_, program) = source_program(source);
        let manager = PassManager::from_names(&["constant-folding"]).expect("valid pass name");
        let run = manager
            .run(verify(program).expect("verifies"), &PassContext::new())
            .expect("constant folding runs");
        assert!(run.steps[0].changed);
        let after = &run.steps[0].after.mir;
        assert!(after.contains("Copy(Int(14))"), "folded arithmetic missing");
        assert!(
            after.contains("Copy(Bool(true))"),
            "folded comparison missing"
        );
        assert!(!after.contains("op: Mul"), "mul was not folded");
        assert!(!after.contains("op: Lt"), "comparison was not folded");
        assert!(!after.contains("Print { arg: Int(0) }"), "dead branch kept");
        assert!(!after.contains("Print { arg: Int(8) }"), "dead branch kept");
        assert!(after.contains("Print { arg: Int(7) }"), "live branch lost");
        assert!(
            after.contains("Binary { op: Div, lhs: Int(1), rhs: Int(0)"),
            "division-by-zero trap was folded away"
        );
        assert!(
            after.contains("Binary { op: Add, lhs: Int(9223372036854775807), rhs: Int(1)"),
            "overflow trap was folded away"
        );
    }

    #[test]
    fn dead_code_elimination_removes_dead_copy_chains_and_keeps_affine_drops() {
        let source = "def main():\n    a: Int = 1\n    b: Int = a\n    c: Int = b\n    s: Str = \"hi\"\n    print(0)\n";
        let (_, program) = source_program(source);
        let manager = PassManager::from_names(&["dead-code-elimination"]).expect("valid pass name");
        let run = manager
            .run(verify(program).expect("verifies"), &PassContext::new())
            .expect("DCE runs");
        assert!(run.steps[0].changed);
        let after = &run.steps[0].after.mir;
        assert!(!after.contains("Copy(Int(1))"), "dead chain kept: {after}");
        assert!(!after.contains("local: 0, value: Copy(Local(1))"));
        assert!(
            after.contains("StrLit(\"hi\")"),
            "affine string assignment was removed"
        );
        assert!(
            after.contains("Drop(3)"),
            "affine string drop was removed: {after}"
        );
        assert!(after.contains("Print { arg: Int(0) }"));
    }
}
