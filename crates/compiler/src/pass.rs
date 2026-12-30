//! Deterministic MIR pass manager and verifier-minted program tokens (D403,
//! C7.1).
//!
//! Nothing in the canonical pipeline selects a transform by default. This
//! module provides the named-pass contract, a single verification entry that
//! mints the opaque [`VerifiedProgram`] token (no bypass constructor or flag),
//! validate-after-pass enforcement, and deterministic before/after
//! MIR/CFG/machine-IR dumps for repository corpora.

use std::fmt::Write as _;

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

/// Verify structural/CFG/move-drop invariants and mint a [`VerifiedProgram`].
/// This is the only constructor of the opaque token.
pub fn verify(program: mir::Program) -> Result<VerifiedProgram, PassError> {
    if !program.functions.is_empty() && program.main as usize >= program.functions.len() {
        return Err(PassError::Verification(format!(
            "main function id {} is out of range",
            program.main
        )));
    }
    let cfgs = crate::cfg::build_program_cfgs(&program);
    if cfgs.len() != program.functions.len() {
        return Err(PassError::Verification(
            "CFG function count mismatch".to_string(),
        ));
    }
    for cfg in &cfgs {
        let _ = cfg.liveness();
        let _ = cfg.move_states();
    }
    Ok(VerifiedProgram { program })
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
            if let Some(function) = program.functions.first_mut() {
                function.name.push_str(self.suffix);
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
