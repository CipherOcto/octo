//! S5 transactional apply/validate/score/revert prototype (D273, D280).
//!
//! This module implements the standalone transactional model required before
//! any automatic transform can be authorized. It never selects or emits a
//! transform through the canonical pipeline; explicit selection remains
//! disabled until a recorded selection decision and measured thresholds
//! exist. A transaction owns a full original snapshot and a staged clone of
//! one `mir::Program`, records deterministic change-log entries, validates
//! structural/CFG invariants and unrelated-function identity, gates scoring
//! on measured provenance plus an explicit recorded threshold, and reverts
//! atomically on every failure or budget/step-limit condition.

use std::fmt::Write as _;

use crate::diag::Span;
use crate::mir;
use crate::plan::{CandidateKey, CostValue};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransactionState {
    Staged,
    Validated,
    Committed,
    Reverted,
}

impl TransactionState {
    pub fn as_str(self) -> &'static str {
        match self {
            TransactionState::Staged => "staged",
            TransactionState::Validated => "validated",
            TransactionState::Committed => "committed",
            TransactionState::Reverted => "reverted",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransactionError {
    SelectionDisabled,
    LegalityRejected(String),
    ValidationFailed(String),
    CostUnknown(String),
    ThresholdMissing,
    ScoreboardMiss(String),
    BudgetExceeded,
    InvalidState(&'static str),
}

impl TransactionError {
    pub fn code(&self) -> &'static str {
        match self {
            TransactionError::SelectionDisabled => "selection-disabled",
            TransactionError::LegalityRejected(_) => "legality-rejected",
            TransactionError::ValidationFailed(_) => "validation-failed",
            TransactionError::CostUnknown(_) => "cost-unknown",
            TransactionError::ThresholdMissing => "threshold-missing",
            TransactionError::ScoreboardMiss(_) => "scoreboard-miss",
            TransactionError::BudgetExceeded => "budget-exceeded",
            TransactionError::InvalidState(_) => "invalid-state",
        }
    }

    pub fn render(&self) -> String {
        match self {
            TransactionError::SelectionDisabled => {
                "selection-disabled: no automatic transform selection is authorized".to_string()
            }
            TransactionError::LegalityRejected(reason) => {
                format!("legality-rejected: {reason}")
            }
            TransactionError::ValidationFailed(reason) => {
                format!("validation-failed: {reason}")
            }
            TransactionError::CostUnknown(reason) => format!("cost-unknown: {reason}"),
            TransactionError::ThresholdMissing => {
                "threshold-missing: no recorded benchmark decision supplies a threshold".to_string()
            }
            TransactionError::ScoreboardMiss(reason) => format!("scoreboard-miss: {reason}"),
            TransactionError::BudgetExceeded => {
                "budget-exceeded: transaction step limit reached".to_string()
            }
            TransactionError::InvalidState(reason) => format!("invalid-state: {reason}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangeEntry {
    pub pass: String,
    pub region: CandidateKey,
    pub spans: Vec<Span>,
    pub before: String,
    pub after: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostDirection {
    LowerIsBetter,
    HigherIsBetter,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreEntry {
    pub name: &'static str,
    pub before: CostValue,
    pub after: CostValue,
    pub direction: CostDirection,
    pub provenance: &'static str,
    pub benchmark: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scoreboard {
    pub entries: Vec<ScoreEntry>,
    /// Recorded decision/benchmark source supplying the acceptance margin;
    /// absent means selection refuses with `threshold-missing`.
    pub threshold: Option<&'static str>,
}

fn snapshot(program: &mir::Program) -> String {
    format!("{:?}", program.functions)
}

fn cost_int(value: &CostValue) -> Result<i64, TransactionError> {
    match value {
        CostValue::Int(value) => Ok(*value),
        other => Err(TransactionError::CostUnknown(format!(
            "non-integer cost value `{other:?}` cannot be compared"
        ))),
    }
}

fn known_provenance(provenance: &str) -> bool {
    matches!(
        provenance,
        "mir" | "target.rs" | "runtime-d115" | "lowering"
    )
}

fn candidate_positions(
    program: &mir::Program,
    region: &CandidateKey,
) -> Result<Vec<usize>, TransactionError> {
    let matches: Vec<usize> = program
        .functions
        .iter()
        .enumerate()
        .filter(|(_, function)| {
            function.name == region.function || function.symbol == region.function
        })
        .map(|(index, _)| index)
        .collect();
    if matches.len() != 1 {
        return Err(TransactionError::ValidationFailed(format!(
            "candidate region function `{}` matched {} functions",
            region.function,
            matches.len()
        )));
    }
    Ok(matches)
}

/// One staged transaction targeting one candidate region.
#[derive(Clone)]
pub struct Transaction {
    original: mir::Program,
    staged: mir::Program,
    region: CandidateKey,
    changes: Vec<ChangeEntry>,
    steps: usize,
    step_limit: usize,
    state: TransactionState,
    scored: bool,
}

impl Transaction {
    pub fn begin(program: &mir::Program, region: CandidateKey, step_limit: usize) -> Self {
        Transaction {
            original: program.clone(),
            staged: program.clone(),
            region,
            changes: Vec::new(),
            steps: 0,
            step_limit,
            state: TransactionState::Staged,
            scored: false,
        }
    }

    pub fn state(&self) -> TransactionState {
        self.state
    }

    pub fn staged(&self) -> &mir::Program {
        &self.staged
    }

    pub fn changes(&self) -> &[ChangeEntry] {
        &self.changes
    }

    /// Deterministic report for logs/tests; no timestamps or paths.
    pub fn render(&self) -> String {
        let mut out = format!(
            "transaction region={} kind={} state={} steps={}/{} changes={} scored={}",
            self.region.function,
            self.region.kind.as_str(),
            self.state.as_str(),
            self.steps,
            self.step_limit,
            self.changes.len(),
            self.scored
        );
        for entry in &self.changes {
            let spans: Vec<String> = entry
                .spans
                .iter()
                .map(|span| format!("{}:{}:{}", span.source, span.line, span.col))
                .collect();
            let _ = write!(
                out,
                "\n  change pass={} spans=[{}] before_bytes={} after_bytes={}",
                entry.pass,
                spans.join(","),
                entry.before.len(),
                entry.after.len()
            );
        }
        out
    }

    /// Apply a staged change to a clone of the current staged program. On
    /// failure, or when the deterministic step budget is exhausted, the
    /// transaction reverts atomically and records no partial changes.
    pub fn apply<F>(
        &mut self,
        pass: &str,
        spans: Vec<Span>,
        change: F,
    ) -> Result<(), TransactionError>
    where
        F: FnOnce(&mut mir::Program) -> Result<(), TransactionError>,
    {
        if self.state != TransactionState::Staged {
            return Err(TransactionError::InvalidState(
                "apply requires a staged transaction",
            ));
        }
        if self.steps >= self.step_limit {
            self.revert_internal();
            return Err(TransactionError::BudgetExceeded);
        }
        let before = snapshot(&self.staged);
        let mut candidate = self.staged.clone();
        if let Err(error) = change(&mut candidate) {
            self.revert_internal();
            return Err(error);
        }
        let after = snapshot(&candidate);
        self.staged = candidate;
        self.steps += 1;
        self.changes.push(ChangeEntry {
            pass: pass.to_string(),
            region: self.region.clone(),
            spans,
            before,
            after,
        });
        Ok(())
    }

    /// Validate structural/CFG invariants and candidate-region isolation.
    /// Any failure reverts the whole transaction.
    pub fn validate(&mut self) -> Result<(), TransactionError> {
        if !matches!(
            self.state,
            TransactionState::Staged | TransactionState::Validated
        ) {
            return Err(TransactionError::InvalidState(
                "validate requires a staged or validated transaction",
            ));
        }
        let result = self.validate_inner();
        match result {
            Ok(()) => {
                self.state = TransactionState::Validated;
                Ok(())
            }
            Err(error) => {
                self.revert_internal();
                Err(error)
            }
        }
    }

    fn validate_inner(&self) -> Result<(), TransactionError> {
        if crate::code_module_names(&self.original) != crate::code_module_names(&self.staged) {
            return Err(TransactionError::ValidationFailed(
                "code-bearing module set changed".to_string(),
            ));
        }
        if self.original.functions.len() != self.staged.functions.len() {
            return Err(TransactionError::ValidationFailed(
                "function count changed".to_string(),
            ));
        }
        for (before, after) in self
            .original
            .functions
            .iter()
            .zip(self.staged.functions.iter())
        {
            if before.symbol != after.symbol
                || before.name != after.name
                || before.module != after.module
            {
                return Err(TransactionError::ValidationFailed(format!(
                    "function identity changed: `{}` -> `{}`",
                    before.symbol, after.symbol
                )));
            }
        }
        let candidate = candidate_positions(&self.staged, &self.region)?;
        let candidate_index = candidate[0];
        for (index, (before, after)) in self
            .original
            .functions
            .iter()
            .zip(self.staged.functions.iter())
            .enumerate()
        {
            if index != candidate_index && before != after {
                return Err(TransactionError::ValidationFailed(format!(
                    "unrelated function `{}` changed",
                    after.symbol
                )));
            }
        }
        let cfgs = crate::cfg::build_program_cfgs(&self.staged);
        if cfgs.len() != self.staged.functions.len() {
            return Err(TransactionError::ValidationFailed(
                "CFG function count mismatch".to_string(),
            ));
        }
        for cfg in &cfgs {
            let _ = cfg.liveness();
            let _ = cfg.move_states();
        }
        Ok(())
    }

    /// Compare before/after costs with measured provenance and an explicit
    /// recorded threshold. Unknown provenance, missing benchmark references,
    /// non-integer costs, and absent thresholds fail with stable causes; a
    /// non-improving or worse scoreboard reverts.
    pub fn score(&mut self, scoreboard: &Scoreboard) -> Result<(), TransactionError> {
        if self.state != TransactionState::Validated {
            return Err(TransactionError::InvalidState(
                "score requires a validated transaction",
            ));
        }
        let result = self.score_inner(scoreboard);
        match result {
            Ok(()) => {
                self.scored = true;
                Ok(())
            }
            Err(error) => {
                self.revert_internal();
                Err(error)
            }
        }
    }

    fn score_inner(&self, scoreboard: &Scoreboard) -> Result<(), TransactionError> {
        if scoreboard
            .threshold
            .is_none_or(|source| source.trim().is_empty())
        {
            return Err(TransactionError::ThresholdMissing);
        }
        if scoreboard.entries.is_empty() {
            return Err(TransactionError::CostUnknown(
                "scoreboard has no cost entries".to_string(),
            ));
        }
        let mut improved = false;
        for entry in &scoreboard.entries {
            if !known_provenance(entry.provenance) {
                return Err(TransactionError::CostUnknown(format!(
                    "unknown cost provenance `{}` for `{}`",
                    entry.provenance, entry.name
                )));
            }
            if entry
                .benchmark
                .is_none_or(|reference| reference.trim().is_empty())
            {
                return Err(TransactionError::CostUnknown(format!(
                    "cost `{}` has no recorded benchmark reference",
                    entry.name
                )));
            }
            let before = cost_int(&entry.before)?;
            let after = cost_int(&entry.after)?;
            let better = match entry.direction {
                CostDirection::LowerIsBetter => after < before,
                CostDirection::HigherIsBetter => after > before,
            };
            let worse = match entry.direction {
                CostDirection::LowerIsBetter => after > before,
                CostDirection::HigherIsBetter => after < before,
            };
            if worse {
                return Err(TransactionError::ScoreboardMiss(format!(
                    "cost `{}` regressed from {before} to {after}",
                    entry.name
                )));
            }
            improved |= better;
        }
        if !improved {
            return Err(TransactionError::ScoreboardMiss(
                "scoreboard has no strict improvement".to_string(),
            ));
        }
        Ok(())
    }

    /// Commit atomically only after validation plus a passing scoreboard.
    pub fn commit(&mut self) -> Result<(), TransactionError> {
        if self.state != TransactionState::Validated || !self.scored {
            return Err(TransactionError::InvalidState(
                "commit requires validation and a passing scoreboard",
            ));
        }
        self.state = TransactionState::Committed;
        Ok(())
    }

    /// Idempotent revert restoring the original snapshot and discarding the
    /// change log. A committed transaction is left unchanged.
    pub fn revert(&mut self) -> bool {
        match self.state {
            TransactionState::Committed => false,
            TransactionState::Reverted => false,
            TransactionState::Staged | TransactionState::Validated => {
                self.revert_internal();
                true
            }
        }
    }

    fn revert_internal(&mut self) {
        self.staged = self.original.clone();
        self.changes.clear();
        self.steps = 0;
        self.scored = false;
        self.state = TransactionState::Reverted;
    }
}

/// Explicit automatic-selection entry point remains disabled (D273/D280).
pub fn select_automatic_transform() -> Result<(), TransactionError> {
    Err(TransactionError::SelectionDisabled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legality::CandidateKind;

    fn compile(source: &str) -> mir::Program {
        crate::compile_to_mir(source, "test.octo").expect("test source compiles")
    }

    fn region() -> CandidateKey {
        CandidateKey {
            function: "octo_fn_main".to_string(),
            kind: CandidateKind::Loop,
            span: Span::new(0, 0),
            shape: "mock-transaction".to_string(),
        }
    }

    fn scoreboard(after: i64) -> Scoreboard {
        Scoreboard {
            entries: vec![ScoreEntry {
                name: "scalar_ops",
                before: CostValue::Int(10),
                after: CostValue::Int(after),
                direction: CostDirection::LowerIsBetter,
                provenance: "mir",
                benchmark: Some("docs/benchmarks.md S3a"),
            }],
            threshold: Some("D280-test-threshold"),
        }
    }

    #[test]
    fn commits_after_validation_and_measured_scoreboard() {
        let program = compile("def main():\n    assert True\n    print(1)\n");
        let mut tx = Transaction::begin(&program, region(), 4);
        tx.apply("strip-check", vec![Span::new(1, 1)], |staged| {
            let main = &mut staged.functions[staged.main as usize];
            if let Some(index) = main
                .body
                .iter()
                .position(|stmt| matches!(stmt, mir::Stmt::Check(_)))
            {
                main.body.remove(index);
            }
            Ok(())
        })
        .expect("apply");
        assert_eq!(tx.changes().len(), 1);
        assert_eq!(tx.state(), TransactionState::Staged);
        tx.validate().expect("validate");
        assert_eq!(tx.state(), TransactionState::Validated);
        tx.score(&scoreboard(8)).expect("score");
        tx.commit().expect("commit");
        assert_eq!(tx.state(), TransactionState::Committed);
        assert!(!tx.revert());
        let report = tx.render();
        assert!(report.contains("state=committed"));
        assert!(report.contains("scored=true"));
        assert!(report.contains("change pass=strip-check"));
        assert_eq!(
            select_automatic_transform(),
            Err(TransactionError::SelectionDisabled)
        );
    }

    #[test]
    fn validation_failure_reverts_atomically() {
        let program = compile("def main():\n    print(1)\n");
        let mut tx = Transaction::begin(&program, region(), 4);
        tx.apply("rename-symbol", Vec::new(), |staged| {
            staged.functions[staged.main as usize].symbol = "octo_fn_other".to_string();
            Ok(())
        })
        .expect("apply");
        let error = tx.validate().expect_err("identity change rejected");
        assert_eq!(error.code(), "validation-failed");
        assert!(error.render().contains("validation-failed"));
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(tx.changes().is_empty());
        assert_eq!(tx.staged().functions[0].symbol, "octo_fn_main");
        assert!(!tx.revert());
    }

    #[test]
    fn scoreboard_requires_threshold_provenance_and_improvement() {
        let program = compile("def main():\n    print(1)\n");
        let noop = |_: &mut mir::Program| Ok(());
        let mut tx = Transaction::begin(&program, region(), 2);
        tx.apply("noop", Vec::new(), noop).expect("apply");
        tx.validate().expect("validate");
        let mut missing = scoreboard(8);
        missing.threshold = None;
        let error = tx.score(&missing).expect_err("threshold required");
        assert_eq!(error.code(), "threshold-missing");
        assert_eq!(tx.state(), TransactionState::Reverted);

        let mut tx = Transaction::begin(&program, region(), 2);
        tx.apply("noop", Vec::new(), noop).expect("apply");
        tx.validate().expect("validate");
        let mut unknown = scoreboard(8);
        unknown.entries[0].provenance = "guess";
        let error = tx.score(&unknown).expect_err("unknown provenance");
        assert_eq!(error.code(), "cost-unknown");
        assert_eq!(tx.state(), TransactionState::Reverted);

        let mut tx = Transaction::begin(&program, region(), 2);
        tx.apply("noop", Vec::new(), noop).expect("apply");
        tx.validate().expect("validate");
        let error = tx.score(&scoreboard(12)).expect_err("regression");
        assert_eq!(error.code(), "scoreboard-miss");
        assert_eq!(tx.state(), TransactionState::Reverted);

        let mut tx = Transaction::begin(&program, region(), 2);
        tx.apply("noop", Vec::new(), noop).expect("apply");
        tx.validate().expect("validate");
        let error = tx.score(&scoreboard(10)).expect_err("no improvement");
        assert_eq!(error.code(), "scoreboard-miss");
    }

    #[test]
    fn step_limit_reverts_and_apply_failure_discards_partial_state() {
        let program = compile("def main():\n    print(1)\n");
        let mut tx = Transaction::begin(&program, region(), 1);
        tx.apply("noop", Vec::new(), |_| Ok(()))
            .expect("first step");
        let error = tx
            .apply("noop-2", Vec::new(), |_| Ok(()))
            .expect_err("budget");
        assert_eq!(error.code(), "budget-exceeded");
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(tx.changes().is_empty());
        assert!(!tx.revert());

        let mut tx = Transaction::begin(&program, region(), 3);
        let error = tx
            .apply("failing", Vec::new(), |staged| {
                staged.functions[staged.main as usize].symbol = "octo_fn_bad".to_string();
                Err(TransactionError::LegalityRejected(
                    "mock legality failure".to_string(),
                ))
            })
            .expect_err("legality");
        assert_eq!(error.code(), "legality-rejected");
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert_eq!(tx.staged().functions[0].symbol, "octo_fn_main");
    }
}
