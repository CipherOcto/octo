//! S5 transactional apply/validate/score/revert prototype (D273, D280, D404).
//!
//! This module implements the standalone transactional model required before
//! any automatic transform can be authorized. It never selects or emits a
//! transform through the canonical pipeline; explicit selection remains
//! disabled until a recorded selection decision and measured thresholds
//! exist. A transaction begins from a verifier-minted [`VerifiedProgram`],
//! accepts only named [`MirPass`] steps, verifies after every pass, owns a
//! deterministic change log and staged clone of one `mir::Program`, validates
//! MIR/CFG/trap/drop/move/order invariants plus legality and proved-fact
//! check integrity, gates scoring on measured provenance plus an explicit
//! recorded threshold, and reverts atomically on every failure or
//! budget/step-limit condition.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::diag::Span;
use crate::legality::{self, Status};
use crate::mir;
use crate::pass::{self, MirPass, PassContext, PassError, VerifiedProgram};
use crate::plan::{CandidateKey, CostValue};
use crate::prove::ProvedCheckFacts;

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
    pub changed: bool,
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

fn check_kind_code(kind: mir::CheckKind) -> u8 {
    match kind {
        mir::CheckKind::Requires => 0,
        mir::CheckKind::Ensures => 1,
        mir::CheckKind::Invariant => 2,
        mir::CheckKind::Assert => 3,
    }
}

fn map_pass_error(error: &PassError) -> TransactionError {
    match error {
        PassError::Verification(reason) => TransactionError::ValidationFailed(reason.clone()),
        _ => TransactionError::LegalityRejected(error.render()),
    }
}

fn collect_place_spans(place: &mir::Place, out: &mut Vec<Span>) {
    match place {
        mir::Place::Local(_) => {}
        mir::Place::Field { base, .. } => collect_place_spans(base, out),
        mir::Place::Index { base, span, .. } | mir::Place::Lane { base, span, .. } => {
            collect_place_spans(base, out);
            out.push(*span);
        }
    }
}

fn collect_rvalue_spans(value: &mir::RValue, out: &mut Vec<Span>) {
    match value {
        mir::RValue::Clone { place, .. } | mir::RValue::Field { base: place, .. } => {
            collect_place_spans(place, out)
        }
        mir::RValue::Index { base, span, .. } => {
            collect_place_spans(base, out);
            out.push(*span);
        }
        mir::RValue::Unary { span, .. }
        | mir::RValue::Binary { span, .. }
        | mir::RValue::ParallelMap { span, .. }
        | mir::RValue::LaneExtract { span, .. }
        | mir::RValue::LaneInsert { span, .. }
        | mir::RValue::VectorReduceAdd { span, .. } => out.push(*span),
        mir::RValue::Call { args, .. } => {
            for arg in args {
                if let mir::CallArg::PlaceRef { place, .. } = arg {
                    collect_place_spans(place, out);
                }
            }
        }
        _ => {}
    }
}

fn collect_stmt_spans(stmts: &[mir::Stmt], out: &mut Vec<Span>) {
    for stmt in stmts {
        match stmt {
            mir::Stmt::Assign { value, .. } | mir::Stmt::Expr(value) => {
                collect_rvalue_spans(value, out)
            }
            mir::Stmt::AssignPlace { place, value, .. }
            | mir::Stmt::CompoundAssign { place, value, .. } => {
                collect_place_spans(place, out);
                collect_rvalue_spans(value, out);
            }
            mir::Stmt::Swap { left, right, .. } => {
                collect_place_spans(left, out);
                collect_place_spans(right, out);
            }
            mir::Stmt::Destructure { value, .. } => collect_rvalue_spans(value, out),
            mir::Stmt::Return { span, .. } | mir::Stmt::Break(span) | mir::Stmt::Continue(span) => {
                out.push(*span)
            }
            mir::Stmt::Check(check) => out.push(check.span),
            mir::Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_stmt_spans(then_body, out);
                collect_stmt_spans(else_body, out);
            }
            mir::Stmt::Loop { body }
            | mir::Stmt::ForRange { body, .. }
            | mir::Stmt::ForList { body, .. } => collect_stmt_spans(body, out),
            mir::Stmt::Match { arms, span, .. } => {
                out.push(*span);
                for arm in arms {
                    collect_stmt_spans(&arm.body, out);
                }
            }
            mir::Stmt::Drop(_) => {}
        }
    }
}

fn affected_spans(before: &mir::Program, after: &mir::Program) -> Vec<Span> {
    let mut spans = Vec::new();
    for (before_function, after_function) in before.functions.iter().zip(after.functions.iter()) {
        if before_function != after_function {
            collect_stmt_spans(&before_function.body, &mut spans);
            collect_stmt_spans(&after_function.body, &mut spans);
        }
    }
    spans.sort();
    spans.dedup();
    spans
}

fn collect_check_counts(program: &mir::Program) -> BTreeMap<(String, u8, Span, String), usize> {
    fn walk(stmts: &[mir::Stmt], counts: &mut BTreeMap<(String, u8, Span, String), usize>) {
        for stmt in stmts {
            match stmt {
                mir::Stmt::Check(check) => {
                    *counts
                        .entry((
                            check.function.clone(),
                            check_kind_code(check.kind),
                            check.span,
                            check.clause.clone(),
                        ))
                        .or_default() += 1;
                }
                mir::Stmt::If {
                    then_body,
                    else_body,
                    ..
                } => {
                    walk(then_body, counts);
                    walk(else_body, counts);
                }
                mir::Stmt::Loop { body }
                | mir::Stmt::ForRange { body, .. }
                | mir::Stmt::ForList { body, .. } => walk(body, counts),
                mir::Stmt::Match { arms, .. } => {
                    for arm in arms {
                        walk(&arm.body, counts);
                    }
                }
                _ => {}
            }
        }
    }
    let mut counts = BTreeMap::new();
    for function in &program.functions {
        walk(&function.body, &mut counts);
    }
    counts
}

fn collect_drop_locals(stmts: &[mir::Stmt], out: &mut Vec<u32>) {
    for stmt in stmts {
        match stmt {
            mir::Stmt::Drop(local) => out.push(*local),
            mir::Stmt::If {
                then_body,
                else_body,
                ..
            } => {
                collect_drop_locals(then_body, out);
                collect_drop_locals(else_body, out);
            }
            mir::Stmt::Loop { body }
            | mir::Stmt::ForRange { body, .. }
            | mir::Stmt::ForList { body, .. } => collect_drop_locals(body, out),
            mir::Stmt::Match { arms, .. } => {
                for arm in arms {
                    collect_drop_locals(&arm.body, out);
                }
            }
            _ => {}
        }
    }
}

fn legality_key(finding: &legality::Finding) -> (String, &'static str, Span, String) {
    (
        finding.function.clone(),
        finding.kind.as_str(),
        finding.span,
        finding.causes.join(","),
    )
}

/// One staged transaction targeting one candidate region.
#[derive(Clone)]
pub struct Transaction {
    original: mir::Program,
    staged: VerifiedProgram,
    region: CandidateKey,
    changes: Vec<ChangeEntry>,
    steps: usize,
    step_limit: usize,
    state: TransactionState,
    scored: bool,
    baseline_legality: Vec<legality::Finding>,
    proved_facts: Vec<ProvedCheckFacts>,
}

impl Transaction {
    /// Begin a transaction from the verifier-minted program token. Raw MIR
    /// cannot enter a transaction without passing through [`pass::verify`].
    pub fn begin(initial: VerifiedProgram, region: CandidateKey, step_limit: usize) -> Self {
        let original = initial.program().clone();
        let baseline_legality = legality::analyze(&original);
        Transaction {
            original,
            staged: initial,
            region,
            changes: Vec::new(),
            steps: 0,
            step_limit,
            state: TransactionState::Staged,
            scored: false,
            baseline_legality,
            proved_facts: Vec::new(),
        }
    }

    pub fn state(&self) -> TransactionState {
        self.state
    }

    pub fn staged(&self) -> &mir::Program {
        self.staged.program()
    }

    /// Verifier-minted token for the current staged program. Only a committed
    /// transaction's token may be consumed by downstream verified consumers.
    pub fn verified(&self) -> &VerifiedProgram {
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
                "\n  change pass={} changed={} spans=[{}] before_bytes={} after_bytes={}",
                entry.pass,
                entry.changed,
                spans.join(","),
                entry.before.len(),
                entry.after.len()
            );
        }
        out
    }

    /// Apply one named pass to a candidate copy, verify and re-mint the
    /// staged token, and record a deterministic change-log entry. On any pass
    /// failure, verification failure, or budget exhaustion the transaction
    /// reverts atomically and records no partial changes.
    pub fn apply_pass(
        &mut self,
        pass: &dyn MirPass,
        context: &PassContext<'_>,
    ) -> Result<(), TransactionError> {
        if self.state != TransactionState::Staged {
            return Err(TransactionError::InvalidState(
                "apply requires a staged transaction",
            ));
        }
        if self.steps >= self.step_limit {
            self.revert_internal();
            return Err(TransactionError::BudgetExceeded);
        }
        let before_program = self.staged.program().clone();
        let before = snapshot(&before_program);
        let mut candidate = before_program.clone();
        if let Err(error) = pass.run(&mut candidate, context) {
            let mapped = map_pass_error(&error);
            self.revert_internal();
            return Err(mapped);
        }
        let after = snapshot(&candidate);
        let verified = match pass::verify(candidate) {
            Ok(verified) => verified,
            Err(error) => {
                let mapped = TransactionError::ValidationFailed(error.render());
                self.revert_internal();
                return Err(mapped);
            }
        };
        let spans = affected_spans(&before_program, verified.program());
        let changed = before != after;
        if let Some(facts) = context.proved_checks() {
            self.proved_facts.push(facts.clone());
        }
        self.staged = verified;
        self.steps += 1;
        self.changes.push(ChangeEntry {
            pass: pass.name().to_string(),
            region: self.region.clone(),
            spans,
            before,
            after,
            changed,
        });
        Ok(())
    }

    /// Validate MIR/CFG/trap/drop/move/order invariants, candidate-region
    /// isolation, deterministic change log, and re-run legality plus
    /// proved-fact check-integrity checks. Any failure reverts the whole
    /// transaction.
    pub fn validate(&mut self) -> Result<(), TransactionError> {
        if !matches!(
            self.state,
            TransactionState::Staged | TransactionState::Validated
        ) {
            return Err(TransactionError::InvalidState(
                "validate requires a staged or validated transaction",
            ));
        }
        match self.validate_inner() {
            Ok(verified) => {
                self.staged = verified;
                self.state = TransactionState::Validated;
                Ok(())
            }
            Err(error) => {
                self.revert_internal();
                Err(error)
            }
        }
    }

    fn validate_inner(&self) -> Result<VerifiedProgram, TransactionError> {
        let verified = pass::verify(self.staged.program().clone())
            .map_err(|error| TransactionError::ValidationFailed(error.render()))?;
        let before = &self.original;
        let after = verified.program();
        if crate::code_module_names(before) != crate::code_module_names(after) {
            return Err(TransactionError::ValidationFailed(
                "code-bearing module set changed".to_string(),
            ));
        }
        if before.sources != after.sources
            || before.interfaces != after.interfaces
            || before.structs != after.structs
            || before.enums != after.enums
            || before.externs != after.externs
            || before.main != after.main
            || before.tests != after.tests
        {
            return Err(TransactionError::ValidationFailed(
                "program metadata or type declarations changed".to_string(),
            ));
        }
        if before.functions.len() != after.functions.len() {
            return Err(TransactionError::ValidationFailed(
                "function count changed".to_string(),
            ));
        }
        for (before_function, after_function) in before.functions.iter().zip(after.functions.iter())
        {
            if before_function.symbol != after_function.symbol
                || before_function.name != after_function.name
                || before_function.module != after_function.module
            {
                return Err(TransactionError::ValidationFailed(format!(
                    "function identity changed: `{}` -> `{}`",
                    before_function.symbol, after_function.symbol
                )));
            }
        }
        let candidate = candidate_positions(after, &self.region)?;
        let candidate_index = candidate[0];
        for (index, (before_function, after_function)) in before
            .functions
            .iter()
            .zip(after.functions.iter())
            .enumerate()
        {
            if index != candidate_index && before_function != after_function {
                return Err(TransactionError::ValidationFailed(format!(
                    "unrelated function `{}` changed",
                    after_function.symbol
                )));
            }
        }
        for entry in &self.changes {
            if entry.region != self.region {
                return Err(TransactionError::ValidationFailed(
                    "change log region does not match transaction region".to_string(),
                ));
            }
            if entry.pass.is_empty() {
                return Err(TransactionError::ValidationFailed(
                    "change log entry has an empty pass name".to_string(),
                ));
            }
            if entry.spans.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(TransactionError::ValidationFailed(
                    "change log spans are not in deterministic order".to_string(),
                ));
            }
        }
        let cfgs = crate::cfg::build_program_cfgs(after);
        if cfgs.len() != after.functions.len() {
            return Err(TransactionError::ValidationFailed(
                "CFG function count mismatch".to_string(),
            ));
        }
        for (function, cfg) in after.functions.iter().zip(cfgs.iter()) {
            cfg.validate().map_err(|reason| {
                TransactionError::ValidationFailed(format!("CFG verifier: {reason}"))
            })?;
            let local_count = function.locals.len();
            let liveness = cfg.liveness();
            if liveness.live_in.len() != cfg.blocks.len()
                || liveness.live_out.len() != cfg.blocks.len()
            {
                return Err(TransactionError::ValidationFailed(format!(
                    "CFG liveness shape mismatch in `{}`",
                    function.symbol
                )));
            }
            for live in liveness.live_in.iter().chain(liveness.live_out.iter()) {
                if live.iter().any(|local| *local as usize >= local_count) {
                    return Err(TransactionError::ValidationFailed(format!(
                        "CFG liveness references out-of-range local in `{}`",
                        function.symbol
                    )));
                }
            }
            let move_states = cfg.move_states();
            if move_states.state_in.len() != cfg.blocks.len()
                || move_states.state_out.len() != cfg.blocks.len()
            {
                return Err(TransactionError::ValidationFailed(format!(
                    "CFG move-state shape mismatch in `{}`",
                    function.symbol
                )));
            }
            for state in move_states
                .state_in
                .iter()
                .chain(move_states.state_out.iter())
                .flatten()
            {
                if state.keys().any(|local| *local as usize >= local_count) {
                    return Err(TransactionError::ValidationFailed(format!(
                        "CFG move-state references out-of-range local in `{}`",
                        function.symbol
                    )));
                }
            }
            for trap in cfg.trap_sites() {
                if trap.span.source as usize >= after.sources.len() {
                    return Err(TransactionError::ValidationFailed(format!(
                        "trap site references out-of-range source {} in `{}`",
                        trap.span.source, function.symbol
                    )));
                }
            }
            let mut drops = Vec::new();
            collect_drop_locals(&function.body, &mut drops);
            let defs = after.defs();
            for local in drops {
                let Some(local_def) = function.locals.get(local as usize) else {
                    return Err(TransactionError::ValidationFailed(format!(
                        "drop references out-of-range local {local} in `{}`",
                        function.symbol
                    )));
                };
                if defs.is_copy(&local_def.ty) {
                    return Err(TransactionError::ValidationFailed(format!(
                        "drop targets copy local `{}` in `{}`",
                        local_def.name, function.symbol
                    )));
                }
            }
        }
        self.validate_legality(after)?;
        self.validate_check_integrity(after)?;
        Ok(verified)
    }

    fn validate_legality(&self, staged: &mir::Program) -> Result<(), TransactionError> {
        let staged_findings = legality::analyze(staged);
        let baseline_keys: BTreeSet<_> = self
            .baseline_legality
            .iter()
            .filter(|finding| finding.function == self.region.function)
            .map(legality_key)
            .collect();
        for finding in staged_findings
            .iter()
            .filter(|finding| finding.function == self.region.function)
        {
            if finding.status == Status::Rejected && !baseline_keys.contains(&legality_key(finding))
            {
                return Err(TransactionError::LegalityRejected(format!(
                    "legality re-check rejected candidate region: {}",
                    finding.render()
                )));
            }
        }
        Ok(())
    }

    fn validate_check_integrity(&self, staged: &mir::Program) -> Result<(), TransactionError> {
        let before = collect_check_counts(&self.original);
        let after = collect_check_counts(staged);
        for (key, before_count) in &before {
            let after_count = after.get(key).copied().unwrap_or(0);
            if before_count <= &after_count {
                continue;
            }
            let (function, kind, span, clause) = key;
            let backed = *kind == check_kind_code(mir::CheckKind::Ensures)
                && self.proved_facts.iter().any(|facts| {
                    facts.iter().any(|fact| {
                        fact.function() == function.as_str()
                            && fact.span() == *span
                            && fact.text() == clause.as_str()
                    })
                });
            if !backed {
                return Err(TransactionError::LegalityRejected(format!(
                    "removed check is not backed by minted proof facts: {function} `{clause}` @{}:{}:{}",
                    span.source, span.line, span.col
                )));
            }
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
        self.staged = pass::verify(self.original.clone())
            .expect("original transaction snapshot remains verified");
        self.changes.clear();
        self.steps = 0;
        self.scored = false;
        self.proved_facts.clear();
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

    fn compile_hir(source: &str) -> (crate::hir::Program, VerifiedProgram) {
        let hir = crate::compile_to_hir(source, "test.octo").expect("test source compiles");
        let program = crate::lower::lower(&hir);
        let verified = pass::verify(program).expect("lowered program verifies");
        (hir, verified)
    }

    fn compile(source: &str) -> VerifiedProgram {
        compile_hir(source).1
    }

    fn region() -> CandidateKey {
        CandidateKey {
            function: "octo_fn_main".to_string(),
            kind: CandidateKind::Loop,
            span: Span::new(0, 0),
            shape: "mock-transaction".to_string(),
        }
    }

    fn good_region() -> CandidateKey {
        CandidateKey {
            function: "octo_fn_good".to_string(),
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

    struct NoopPass {
        name: &'static str,
    }

    impl MirPass for NoopPass {
        fn name(&self) -> &'static str {
            self.name
        }

        fn run(
            &self,
            _program: &mut mir::Program,
            _context: &PassContext<'_>,
        ) -> Result<(), PassError> {
            Ok(())
        }
    }

    struct FailPass;

    impl MirPass for FailPass {
        fn name(&self) -> &'static str {
            "fail-pass"
        }

        fn run(
            &self,
            _program: &mut mir::Program,
            _context: &PassContext<'_>,
        ) -> Result<(), PassError> {
            Err(PassError::PassFailed {
                pass: "fail-pass".to_string(),
                reason: "injected failure".to_string(),
            })
        }
    }

    struct RenameSymbolPass;

    impl MirPass for RenameSymbolPass {
        fn name(&self) -> &'static str {
            "rename-symbol"
        }

        fn run(
            &self,
            program: &mut mir::Program,
            _context: &PassContext<'_>,
        ) -> Result<(), PassError> {
            program.functions[program.main as usize].symbol = "octo_fn_other".to_string();
            Ok(())
        }
    }

    struct ChangeUnrelatedPass;

    impl MirPass for ChangeUnrelatedPass {
        fn name(&self) -> &'static str {
            "change-unrelated"
        }

        fn run(
            &self,
            program: &mut mir::Program,
            _context: &PassContext<'_>,
        ) -> Result<(), PassError> {
            program.functions[0].locals[0].name = "changed_unrelated".to_string();
            Ok(())
        }
    }

    struct RemoveAssertPass;

    impl MirPass for RemoveAssertPass {
        fn name(&self) -> &'static str {
            "remove-assert"
        }

        fn run(
            &self,
            program: &mut mir::Program,
            _context: &PassContext<'_>,
        ) -> Result<(), PassError> {
            let main = &mut program.functions[program.main as usize];
            if let Some(index) = main
                .body
                .iter()
                .position(|stmt| matches!(stmt, mir::Stmt::Check(_)))
            {
                main.body.remove(index);
            }
            Ok(())
        }
    }

    #[test]
    fn commits_after_verified_pass_validation_and_measured_scoreboard() {
        let source = "def good(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 1\n    return x + 1\n\ndef main():\n    print(good(1))\n";
        let (hir, verified) = compile_hir(source);
        let facts = crate::prove::proved_check_facts(&hir);
        assert_eq!(facts.len(), 1);
        let mut tx = Transaction::begin(verified, good_region(), 4);
        let context = PassContext::new().with_proved_checks(&facts);
        tx.apply_pass(&pass::ProvedCheckElimination, &context)
            .expect("apply");
        assert_eq!(tx.changes().len(), 1);
        assert!(tx.changes()[0].changed);
        assert_eq!(tx.changes()[0].pass, "proved-check-elimination");
        assert!(tx.changes()[0].spans.iter().any(|span| span.line == 3));
        assert_eq!(tx.state(), TransactionState::Staged);
        tx.validate().expect("validate");
        assert_eq!(tx.state(), TransactionState::Validated);
        assert!(pass::verify(tx.verified().program().clone()).is_ok());
        tx.score(&scoreboard(8)).expect("score");
        tx.commit().expect("commit");
        assert_eq!(tx.state(), TransactionState::Committed);
        assert!(!tx.revert());
        let report = tx.render();
        assert!(report.contains("state=committed"));
        assert!(report.contains("scored=true"));
        assert!(report.contains("change pass=proved-check-elimination changed=true"));
        assert_eq!(
            select_automatic_transform(),
            Err(TransactionError::SelectionDisabled)
        );
    }

    #[test]
    fn validation_failure_reverts_atomically() {
        let source = "def main():\n    print(1)\n";
        let mut tx = Transaction::begin(compile(source), region(), 4);
        tx.apply_pass(&RenameSymbolPass, &PassContext::new())
            .expect("apply verifies");
        let error = tx.validate().expect_err("identity change rejected");
        assert_eq!(error.code(), "validation-failed");
        assert!(error.render().contains("validation-failed"));
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(tx.changes().is_empty());
        assert_eq!(tx.staged().functions[0].symbol, "octo_fn_main");
        assert!(!tx.revert());

        let source =
            "def helper(x: Int) -> Int:\n    return x\n\ndef main():\n    print(helper(1))\n";
        let mut tx = Transaction::begin(compile(source), region(), 4);
        tx.apply_pass(&ChangeUnrelatedPass, &PassContext::new())
            .expect("apply verifies");
        let error = tx.validate().expect_err("unrelated function rejected");
        assert_eq!(error.code(), "validation-failed");
        assert!(error.render().contains("unrelated function"));
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(tx.changes().is_empty());
    }

    #[test]
    fn scoreboard_requires_threshold_provenance_and_improvement() {
        let source = "def main():\n    print(1)\n";
        let noop = NoopPass { name: "noop" };
        let mut tx = Transaction::begin(compile(source), region(), 2);
        tx.apply_pass(&noop, &PassContext::new()).expect("apply");
        tx.validate().expect("validate");
        let mut missing = scoreboard(8);
        missing.threshold = None;
        let error = tx.score(&missing).expect_err("threshold required");
        assert_eq!(error.code(), "threshold-missing");
        assert_eq!(tx.state(), TransactionState::Reverted);

        let mut tx = Transaction::begin(compile(source), region(), 2);
        tx.apply_pass(&noop, &PassContext::new()).expect("apply");
        tx.validate().expect("validate");
        let mut unknown = scoreboard(8);
        unknown.entries[0].provenance = "guess";
        let error = tx.score(&unknown).expect_err("unknown provenance");
        assert_eq!(error.code(), "cost-unknown");
        assert_eq!(tx.state(), TransactionState::Reverted);

        let mut tx = Transaction::begin(compile(source), region(), 2);
        tx.apply_pass(&noop, &PassContext::new()).expect("apply");
        tx.validate().expect("validate");
        let error = tx.score(&scoreboard(12)).expect_err("regression");
        assert_eq!(error.code(), "scoreboard-miss");
        assert_eq!(tx.state(), TransactionState::Reverted);

        let mut tx = Transaction::begin(compile(source), region(), 2);
        tx.apply_pass(&noop, &PassContext::new()).expect("apply");
        tx.validate().expect("validate");
        let error = tx.score(&scoreboard(10)).expect_err("no improvement");
        assert_eq!(error.code(), "scoreboard-miss");
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(!tx.revert());
    }

    #[test]
    fn step_limit_reverts_and_apply_failure_discards_partial_state() {
        let source = "def main():\n    print(1)\n";
        let mut tx = Transaction::begin(compile(source), region(), 1);
        tx.apply_pass(&NoopPass { name: "noop" }, &PassContext::new())
            .expect("first step");
        let error = tx
            .apply_pass(&NoopPass { name: "noop-2" }, &PassContext::new())
            .expect_err("budget");
        assert_eq!(error.code(), "budget-exceeded");
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(tx.changes().is_empty());
        assert!(!tx.revert());

        let mut tx = Transaction::begin(compile(source), region(), 3);
        let error = tx
            .apply_pass(&FailPass, &PassContext::new())
            .expect_err("pass failure");
        assert_eq!(error.code(), "legality-rejected");
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert_eq!(tx.staged().functions[0].symbol, "octo_fn_main");
        assert!(tx.changes().is_empty());
    }

    #[test]
    fn missing_facts_and_unproved_check_removal_are_rejected() {
        let source = "def good(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 1\n    return x + 1\n\ndef main():\n    print(good(1))\n";
        let (_hir, verified) = compile_hir(source);
        let mut tx = Transaction::begin(verified, good_region(), 3);
        let error = tx
            .apply_pass(&pass::ProvedCheckElimination, &PassContext::new())
            .expect_err("facts required");
        assert_eq!(error.code(), "legality-rejected");
        assert!(error.render().contains("missing-facts"));
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(tx.changes().is_empty());

        let assert_source = "def main():\n    assert True\n    print(1)\n";
        let mut tx = Transaction::begin(compile(assert_source), region(), 3);
        tx.apply_pass(&RemoveAssertPass, &PassContext::new())
            .expect("apply verifies");
        let error = tx.validate().expect_err("unproved check removal rejected");
        assert_eq!(error.code(), "legality-rejected");
        assert!(error.render().contains("not backed by minted proof facts"));
        assert_eq!(tx.state(), TransactionState::Reverted);
        assert!(tx.changes().is_empty());
        assert!(matches!(
            tx.staged().functions[tx.staged().main as usize]
                .body
                .first(),
            Some(mir::Stmt::Check(_))
        ));
    }
}
