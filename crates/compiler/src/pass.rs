//! Deterministic MIR pass manager and verifier-minted program tokens (D403,
//! C7.1).
//!
//! Nothing in the canonical pipeline selects a transform by default. This
//! module provides the named-pass contract, a single verification entry that
//! mints the opaque [`VerifiedProgram`] token (no bypass constructor or flag),
//! validate-after-pass enforcement, and deterministic before/after
//! MIR/CFG/machine-IR dumps for repository corpora.

use std::fmt::Write as _;

use crate::hir::{Callee, FunctionId, LocalId};
use crate::mir;
use crate::prove::ProvedCheckFacts;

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
    /// Current repository pass order: proved-check elimination only.
    pub fn canonical() -> Self {
        Self {
            passes: vec![Box::new(ProvedCheckElimination)],
        }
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
        let manager = PassManager::canonical();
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
}
