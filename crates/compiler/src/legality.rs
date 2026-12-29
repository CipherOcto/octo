//! V1 legality analysis prototype (D263, extended D264/D269; policy D260).
//!
//! Pure, analysis-only candidate scan over structured MIR for the existing
//! explicit vector and `parallel_map` lowerings (D114–D121) plus structured
//! loop candidates. Loops report conservative effect/control/trap/place/move
//! barriers and syntactic loop-carried dependence causes. It reports
//! deterministic legal/rejected findings with stable cause identifiers; it is
//! not wired into the CLI or any transformation pipeline.

use std::collections::{BTreeMap, BTreeSet};

use crate::cfg::{self, BlockId, LocalAvailability};
use crate::diag::Span;
use crate::hir::{BinOp, FunctionId, LocalId, Ty, UnaryOp};
use crate::mir::{self, CallArg, Init, Operand, OwnedVal, Place, RValue, Stmt};
use crate::prove::{ClauseKind, ClauseProvenance, Report as ProofReport, Verdict};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateKind {
    Vector,
    ParallelMap,
    Loop,
}

impl CandidateKind {
    pub fn as_str(self) -> &'static str {
        match self {
            CandidateKind::Vector => "vector",
            CandidateKind::ParallelMap => "parallel-map",
            CandidateKind::Loop => "loop",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Legal,
    Rejected,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Legal => "legal",
            Status::Rejected => "rejected",
        }
    }
}

/// Optional proof-lite evidence attached to a function's legality findings
/// (D270). Evidence keeps the clause verdict, source span, and deterministic
/// rule/unknown-cause provenance instead of treating a fact as a bare boolean.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Evidence {
    pub function: String,
    pub span: Span,
    pub clause_kind: ClauseKind,
    pub text: String,
    pub verdict: Verdict,
    pub provenance: ClauseProvenance,
}

impl Evidence {
    /// Deterministic one-line snapshot format for evidence dumps.
    pub fn render(&self) -> String {
        let rules = if self.provenance.rules.is_empty() {
            "none".to_string()
        } else {
            self.provenance
                .rules
                .iter()
                .map(|rule| rule.as_str())
                .collect::<Vec<_>>()
                .join(",")
        };
        let unknown = if self.provenance.unknown_causes.is_empty() {
            "none".to_string()
        } else {
            self.provenance
                .unknown_causes
                .iter()
                .map(|cause| cause.as_str())
                .collect::<Vec<_>>()
                .join(",")
        };
        let hints = self.provenance.hints();
        let hints_text = if hints.is_empty() {
            String::new()
        } else {
            format!(" hints={}", hints.join("; "))
        };
        format!(
            "evidence {} {} `{}` verdict={} span={} rules={} unknown={}{}",
            self.function,
            self.clause_kind.as_str(),
            self.text,
            self.verdict.as_str(),
            format_span(self.span),
            rules,
            unknown,
            hints_text
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub function: String,
    pub kind: CandidateKind,
    pub status: Status,
    pub causes: Vec<&'static str>,
    pub span: Span,
    pub evidence: Vec<Evidence>,
}

impl Finding {
    pub fn is_legal(&self) -> bool {
        self.status == Status::Legal
    }

    /// Deterministic one-line snapshot format for tests/analysis dumps.
    pub fn render(&self) -> String {
        let causes = if self.causes.is_empty() {
            "none".to_string()
        } else {
            self.causes.join(",")
        };
        format!(
            "{} {} {} causes={} @{}:{}:{}",
            self.function,
            self.kind.as_str(),
            self.status.as_str(),
            causes,
            self.span.source,
            self.span.line,
            self.span.col
        )
    }

    /// Deterministic finding line followed by any attached proof-lite
    /// evidence lines, indented two spaces.
    pub fn render_with_evidence(&self) -> String {
        let mut out = self.render();
        for evidence in &self.evidence {
            out.push('\n');
            out.push_str("  ");
            out.push_str(&evidence.render());
        }
        out
    }
}

/// CFG-derived natural-loop region (D269): one entry per CFG back edge in
/// deterministic function/back-edge order, carrying the natural loop blocks
/// and header liveness/move-state summaries for future widening analysis.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoopRegion {
    pub function: String,
    pub header: BlockId,
    pub tail: BlockId,
    pub blocks: Vec<BlockId>,
    pub span: Span,
    /// Constant `ForRange` trip count when both bounds are integer literals
    /// (clamped to zero when `end <= start`); `None` when unknown or too large.
    pub trip_count: Option<i64>,
    pub live_in_header: Vec<LocalId>,
    pub state_in_header: Vec<(LocalId, LocalAvailability)>,
}

impl LoopRegion {
    /// Deterministic one-line snapshot format for tests/analysis dumps.
    pub fn render(&self) -> String {
        let blocks: Vec<String> = self.blocks.iter().map(|b| format!("bb{b}")).collect();
        let trip = match self.trip_count {
            Some(count) => format!("const:{count}"),
            None => "unknown".to_string(),
        };
        format!(
            "{} loop header=bb{} tail=bb{} blocks=[{}] span={} trip={} live_in={} state_in={}",
            self.function,
            self.header,
            self.tail,
            blocks.join(","),
            format_span(self.span),
            trip,
            self.live_in_header.len(),
            self.state_in_header.len()
        )
    }
}

fn format_span(span: Span) -> String {
    format!("{}:{}:{}", span.source, span.line, span.col)
}

/// Compute the constant trip count of a `ForRange` with literal bounds.
/// Half-open ranges with `end <= start` are zero-trip; differences that cannot
/// fit in `i64` stay unknown rather than saturating.
fn for_range_trip_count(start: i64, end: i64) -> Option<i64> {
    if end <= start {
        return Some(0);
    }
    let diff = end as i128 - start as i128;
    if diff <= i64::MAX as i128 {
        Some(diff as i64)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConstValue {
    Int(i64),
    Bool(bool),
}

fn operand_const(operand: &Operand, env: &BTreeMap<LocalId, ConstValue>) -> Option<ConstValue> {
    match operand {
        Operand::Int(value) => Some(ConstValue::Int(*value)),
        Operand::Bool(value) => Some(ConstValue::Bool(*value)),
        Operand::Local(local) => env.get(local).copied(),
        Operand::StrLit(_) | Operand::Unit => None,
    }
}

fn rvalue_may_write_locals(value: &RValue) -> bool {
    matches!(value, RValue::Call { .. })
}

fn update_const_env(env: &mut BTreeMap<LocalId, ConstValue>, local: LocalId, value: &RValue) {
    if rvalue_may_write_locals(value) {
        env.clear();
        return;
    }
    let known = match value {
        RValue::Copy(operand) => operand_const(operand, env),
        _ => None,
    };
    match known {
        Some(value) => {
            env.insert(local, value);
        }
        None => {
            env.remove(&local);
        }
    }
}

fn merge_const_envs(
    left: &BTreeMap<LocalId, ConstValue>,
    right: &BTreeMap<LocalId, ConstValue>,
) -> BTreeMap<LocalId, ConstValue> {
    left.iter()
        .filter_map(|(local, value)| (right.get(local) == Some(value)).then_some((*local, *value)))
        .collect()
}

/// Collect constant `ForRange` trip counts keyed by MIR loop id using the same
/// conservative straight-line constant environment as legality analysis.
fn collect_trip_counts(function: &mir::Function) -> BTreeMap<u32, Option<i64>> {
    let mut out = BTreeMap::new();
    let mut env = BTreeMap::new();
    collect_body_trips(&function.body, &mut env, &mut out);
    out
}

fn collect_body_trips(
    stmts: &[Stmt],
    env: &mut BTreeMap<LocalId, ConstValue>,
    out: &mut BTreeMap<u32, Option<i64>>,
) {
    for stmt in stmts {
        match stmt {
            Stmt::Assign { local, value } => update_const_env(env, *local, value),
            Stmt::AssignPlace { .. }
            | Stmt::CompoundAssign { .. }
            | Stmt::Swap { .. }
            | Stmt::Destructure { .. } => env.clear(),
            Stmt::Expr(value) => {
                if rvalue_may_write_locals(value) {
                    env.clear();
                }
            }
            Stmt::Drop(local) => {
                env.remove(local);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let base = env.clone();
                match operand_const(cond, &base) {
                    Some(ConstValue::Bool(true)) => {
                        *env = base;
                        collect_body_trips(then_body, env, out);
                    }
                    Some(ConstValue::Bool(false)) => {
                        *env = base;
                        collect_body_trips(else_body, env, out);
                    }
                    _ => {
                        let mut then_env = base.clone();
                        collect_body_trips(then_body, &mut then_env, out);
                        let mut else_env = base;
                        collect_body_trips(else_body, &mut else_env, out);
                        *env = merge_const_envs(&then_env, &else_env);
                    }
                }
            }
            Stmt::Loop { body } => {
                env.clear();
                let mut inner = BTreeMap::new();
                collect_body_trips(body, &mut inner, out);
                env.clear();
            }
            Stmt::ForRange {
                start,
                end,
                body,
                loop_id,
                ..
            } => {
                let trip = match (operand_const(start, env), operand_const(end, env)) {
                    (Some(ConstValue::Int(start)), Some(ConstValue::Int(end))) => {
                        for_range_trip_count(start, end)
                    }
                    _ => None,
                };
                out.insert(*loop_id, trip);
                let mut inner = BTreeMap::new();
                collect_body_trips(body, &mut inner, out);
                env.clear();
            }
            Stmt::ForList { body, loop_id, .. } => {
                out.insert(*loop_id, None);
                let mut inner = BTreeMap::new();
                collect_body_trips(body, &mut inner, out);
                env.clear();
            }
            Stmt::Match { arms, .. } => {
                let base = env.clone();
                let mut merged: Option<BTreeMap<LocalId, ConstValue>> = None;
                for arm in arms {
                    let mut arm_env = base.clone();
                    collect_body_trips(&arm.body, &mut arm_env, out);
                    merged = Some(match merged {
                        None => arm_env,
                        Some(previous) => merge_const_envs(&previous, &arm_env),
                    });
                }
                *env = merged.unwrap_or(base);
            }
            Stmt::Return { .. } | Stmt::Break(_) | Stmt::Continue(_) | Stmt::Check(_) => {}
        }
    }
}

/// Derive natural-loop regions from the CFG view (D130/D209/D210/D214) in
/// deterministic function and back-edge order. Analysis-only: no MIR mutation.
pub fn loop_regions(program: &mir::Program) -> Vec<LoopRegion> {
    let mut regions = Vec::new();
    for (function, cfg) in program
        .functions
        .iter()
        .zip(cfg::build_program_cfgs(program))
    {
        let predecessors = cfg.predecessors();
        let liveness = cfg.liveness();
        let move_states = cfg.move_states();
        let trip_counts = collect_trip_counts(function);
        for (tail, header) in cfg.back_edges() {
            let mut blocks = BTreeSet::new();
            let mut stack = vec![tail];
            while let Some(node) = stack.pop() {
                if !blocks.insert(node) {
                    continue;
                }
                if node == header {
                    continue;
                }
                if let Some(preds) = predecessors.get(node) {
                    for pred in preds {
                        stack.push(*pred);
                    }
                }
            }
            blocks.insert(header);
            let blocks: Vec<BlockId> = blocks.into_iter().collect();
            let span = match cfg.blocks.get(header).map(|block| &block.terminator) {
                Some(
                    cfg::Terminator::ForRange { var, .. } | cfg::Terminator::ForList { var, .. },
                ) => function
                    .locals
                    .get(*var as usize)
                    .map(|local| local.span)
                    .unwrap_or(Span::new(0, 0)),
                _ => cfg
                    .blocks
                    .get(header)
                    .and_then(|block| first_span_in_stmts(&block.stmts))
                    .unwrap_or(Span::new(0, 0)),
            };
            let trip_count = match cfg.blocks.get(header).map(|block| &block.terminator) {
                Some(cfg::Terminator::ForRange { loop_id, .. }) => {
                    trip_counts.get(loop_id).copied().flatten()
                }
                _ => None,
            };
            let live_in_header = liveness
                .live_in
                .get(header)
                .map(|set| set.iter().copied().collect())
                .unwrap_or_default();
            let state_in_header = move_states
                .state_in
                .get(header)
                .and_then(|state| state.as_ref())
                .map(|state| {
                    state
                        .iter()
                        .map(|(local, avail)| (*local, *avail))
                        .collect()
                })
                .unwrap_or_default();
            regions.push(LoopRegion {
                function: function.symbol.clone(),
                header,
                tail,
                blocks,
                span,
                trip_count,
                live_in_header,
                state_in_header,
            });
        }
    }
    regions
}

/// Analyze every function in deterministic MIR order.
pub fn analyze(program: &mir::Program) -> Vec<Finding> {
    let mut findings = Vec::new();
    for function in &program.functions {
        let mut walker = Walker {
            functions: &program.functions,
            function,
            findings: &mut findings,
            const_env: BTreeMap::new(),
        };
        for stmt in &function.body {
            walker.stmt(stmt);
        }
    }
    findings
}

/// Analyze legality findings and attach proof-lite clause evidence (D270) to
/// findings in the same function symbol. Evidence ordering follows the proof
/// report's deterministic clause order; functions without clauses get none.
pub fn analyze_with_proof(program: &mir::Program, report: &ProofReport) -> Vec<Finding> {
    let mut findings = analyze(program);
    let mut by_symbol: BTreeMap<&str, Vec<Evidence>> = BTreeMap::new();
    for clause in &report.clauses {
        by_symbol
            .entry(clause.symbol.as_str())
            .or_default()
            .push(Evidence {
                function: clause.symbol.clone(),
                span: clause.span,
                clause_kind: clause.kind,
                text: clause.text.clone(),
                verdict: clause.verdict,
                provenance: clause.provenance.clone(),
            });
    }
    for finding in &mut findings {
        if let Some(evidence) = by_symbol.get(finding.function.as_str()) {
            finding.evidence = evidence.clone();
        }
    }
    findings
}

struct Walker<'a> {
    functions: &'a [mir::Function],
    function: &'a mir::Function,
    findings: &'a mut Vec<Finding>,
    const_env: BTreeMap<LocalId, ConstValue>,
}

impl Walker<'_> {
    fn push(&mut self, kind: CandidateKind, causes: Vec<&'static str>, span: Span) {
        let status = if causes.is_empty() {
            Status::Legal
        } else {
            Status::Rejected
        };
        self.findings.push(Finding {
            function: self.function.symbol.clone(),
            kind,
            status,
            causes,
            span,
            evidence: Vec::new(),
        });
    }

    fn vector(&mut self, elem_ty: Option<&Ty>, lanes: u32, span: Span) {
        let mut causes = Vec::new();
        if lanes == 0 {
            causes.push("vector-lanes-nonpositive");
        }
        if let Some(ty) = elem_ty
            && !is_supported_vector_elem(ty)
        {
            causes.push("vector-elem-unsupported");
        }
        self.push(CandidateKind::Vector, causes, span);
    }

    fn vector_lit(&mut self, elem_ty: &Ty, lanes: u32, elems: usize, span: Span) {
        let mut causes = Vec::new();
        if lanes == 0 {
            causes.push("vector-lanes-nonpositive");
        }
        if !is_supported_vector_elem(elem_ty) {
            causes.push("vector-elem-unsupported");
        }
        if elems != lanes as usize {
            causes.push("vector-elems-lanes-mismatch");
        }
        self.push(CandidateKind::Vector, causes, span);
    }

    fn parallel_map(&mut self, worker: FunctionId, context_present: bool, span: Span) {
        let mut causes = Vec::new();
        match self.functions.get(worker as usize) {
            None => causes.push("parallel-worker-missing"),
            Some(function) => {
                let param_types: Vec<&Ty> = function
                    .params
                    .iter()
                    .map(|param| &function.locals[*param as usize].ty)
                    .collect();
                if !param_types.iter().all(|ty| matches!(ty, Ty::Int))
                    || !matches!(function.ret_ty, Ty::Int)
                {
                    causes.push("parallel-worker-signature");
                }
                let expected = if context_present { 2 } else { 1 };
                if param_types.len() != expected {
                    causes.push(if context_present {
                        "parallel-context-arity"
                    } else {
                        "parallel-worker-arity"
                    });
                }
            }
        }
        self.push(CandidateKind::ParallelMap, causes, span);
    }

    fn loop_candidate(&mut self, stmt: &Stmt) {
        let mut scan = LoopScan::default();
        let mut trip_count = None;
        let span = match stmt {
            Stmt::Loop { body } => {
                scan.scan_stmts(body);
                first_span_in_stmts(body).unwrap_or(Span::new(0, 0))
            }
            Stmt::ForRange {
                var,
                start,
                end,
                body,
                ..
            } => {
                scan.read_operand(start);
                scan.read_operand(end);
                scan.written.insert(*var);
                trip_count = match (
                    operand_const(start, &self.const_env),
                    operand_const(end, &self.const_env),
                ) {
                    (Some(ConstValue::Int(start)), Some(ConstValue::Int(end))) => {
                        for_range_trip_count(start, end)
                    }
                    _ => None,
                };
                if trip_count != Some(0) {
                    scan.scan_stmts(body);
                }
                self.local_span(*var)
            }
            Stmt::ForList {
                var, list, body, ..
            } => {
                scan.read_local(*list);
                scan.written.insert(*var);
                scan.scan_stmts(body);
                self.local_span(*var)
            }
            _ => return,
        };
        self.push_loop_finding(&scan, span, trip_count);
    }

    fn local_span(&self, local: LocalId) -> Span {
        self.function
            .locals
            .get(local as usize)
            .map(|local| local.span)
            .unwrap_or(Span::new(0, 0))
    }

    fn push_loop_finding(&mut self, scan: &LoopScan, span: Span, trip_count: Option<i64>) {
        let mut causes = Vec::new();
        if scan.effect {
            causes.push("loop-effect-barrier");
        }
        if scan.control {
            causes.push("loop-control-barrier");
        }
        if scan.nested_loop {
            causes.push("loop-nested-loop");
        }
        if scan.early_exit {
            causes.push("loop-early-exit");
        }
        if scan.place_write {
            causes.push("loop-place-write-barrier");
        }
        if scan.move_drop {
            causes.push("loop-move-drop-barrier");
        }
        if scan.trap {
            causes.push("loop-trap-barrier");
        }
        if trip_count != Some(1)
            && scan
                .all_writes
                .iter()
                .any(|local| scan.read_before_write.contains(local))
        {
            causes.push("loop-carried-dependence");
        }
        self.push(CandidateKind::Loop, causes, span);
    }

    fn place(&mut self, place: &Place) {
        match place {
            Place::Local(_) => {}
            Place::Field { base, .. } => self.place(base),
            Place::Index { base, .. } => self.place(base),
            Place::Lane {
                base,
                elem_ty,
                lanes,
                span,
                ..
            } => {
                self.place(base);
                self.vector(Some(elem_ty), *lanes, *span);
            }
        }
    }

    fn rvalue(&mut self, value: &RValue) {
        match value {
            RValue::VectorLit {
                elem_ty,
                lanes,
                elems,
            } => self.vector_lit(elem_ty, *lanes, elems.len(), Span::new(0, 0)),
            RValue::VectorSplat { elem_ty, lanes, .. } => {
                self.vector(Some(elem_ty), *lanes, Span::new(0, 0))
            }
            RValue::LaneExtract {
                elem_ty,
                lanes,
                span,
                ..
            }
            | RValue::LaneInsert {
                elem_ty,
                lanes,
                span,
                ..
            } => self.vector(Some(elem_ty), *lanes, *span),
            RValue::VectorSelect { elem_ty, lanes, .. } => {
                self.vector(Some(elem_ty), *lanes, Span::new(0, 0));
            }
            RValue::VectorMin { lanes, .. } | RValue::VectorMax { lanes, .. } => {
                self.vector(None, *lanes, Span::new(0, 0));
            }
            RValue::VectorAny { lanes, .. } | RValue::VectorAll { lanes, .. } => {
                self.vector(None, *lanes, Span::new(0, 0));
            }
            RValue::VectorReduceAdd { lanes, span, .. } => {
                self.vector(None, *lanes, *span);
            }
            RValue::VectorReduceMin { lanes, .. } | RValue::VectorReduceMax { lanes, .. } => {
                self.vector(None, *lanes, Span::new(0, 0));
            }
            RValue::VectorReverse { elem_ty, lanes, .. } => {
                self.vector(Some(elem_ty), *lanes, Span::new(0, 0))
            }
            RValue::ParallelMap {
                worker,
                context,
                span,
                ..
            } => self.parallel_map(*worker, context.is_some(), *span),
            RValue::Unary { op, operand, span } => {
                if let Operand::Local(local) = operand
                    && let Some(definition) = self.function.locals.get(*local as usize)
                    && let Ty::Vector(elem_ty, lanes) = &definition.ty
                {
                    let _ = op;
                    self.vector(Some(elem_ty), *lanes, *span);
                }
            }
            RValue::Binary { ty, span, .. } => {
                if let Ty::Vector(elem_ty, lanes) = ty {
                    self.vector(Some(elem_ty), *lanes, *span);
                }
            }
            RValue::Clone { place, .. } | RValue::Field { base: place, .. } => self.place(place),
            RValue::Index { base, .. } => self.place(base),
            _ => {}
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Assign { local, value } => {
                self.rvalue(value);
                update_const_env(&mut self.const_env, *local, value);
            }
            Stmt::AssignPlace { place, value, .. } | Stmt::CompoundAssign { place, value, .. } => {
                self.place(place);
                self.rvalue(value);
                self.const_env.clear();
            }
            Stmt::Swap { left, right, .. } => {
                self.place(left);
                self.place(right);
                self.const_env.clear();
            }
            Stmt::Destructure { value, .. } | Stmt::Expr(value) => {
                self.rvalue(value);
                if rvalue_may_write_locals(value) {
                    self.const_env.clear();
                }
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let base = self.const_env.clone();
                self.const_env = base.clone();
                for nested in then_body {
                    self.stmt(nested);
                }
                let then_env = self.const_env.clone();
                self.const_env = base.clone();
                for nested in else_body {
                    self.stmt(nested);
                }
                let else_env = self.const_env.clone();
                self.const_env = match operand_const(cond, &base) {
                    Some(ConstValue::Bool(true)) => then_env,
                    Some(ConstValue::Bool(false)) => else_env,
                    _ => merge_const_envs(&then_env, &else_env),
                };
            }
            Stmt::Loop { .. } | Stmt::ForRange { .. } | Stmt::ForList { .. } => {
                self.loop_candidate(stmt);
                self.const_env.clear();
                match stmt {
                    Stmt::Loop { body }
                    | Stmt::ForRange { body, .. }
                    | Stmt::ForList { body, .. } => {
                        for nested in body {
                            self.stmt(nested);
                        }
                    }
                    _ => unreachable!(),
                }
                self.const_env.clear();
            }
            Stmt::Match { arms, .. } => {
                for arm in arms {
                    for nested in &arm.body {
                        self.stmt(nested);
                    }
                }
                self.const_env.clear();
            }
            Stmt::Drop(local) => {
                self.const_env.remove(local);
            }
            Stmt::Return { .. } | Stmt::Break(_) | Stmt::Continue(_) | Stmt::Check(_) => {}
        }
    }
}

fn is_supported_vector_elem(ty: &Ty) -> bool {
    matches!(ty, Ty::Int | Ty::Bool)
}

/// Conservative statement scan for one loop candidate. Local reads/writes are
/// tracked syntactically so a local written anywhere in the body and read
/// before any body write is treated as a possible loop-carried dependence.
#[derive(Default)]
struct LoopScan {
    consts: BTreeMap<LocalId, ConstValue>,
    written: BTreeSet<LocalId>,
    read_before_write: BTreeSet<LocalId>,
    all_writes: BTreeSet<LocalId>,
    effect: bool,
    control: bool,
    nested_loop: bool,
    early_exit: bool,
    place_write: bool,
    move_drop: bool,
    trap: bool,
}

impl LoopScan {
    fn read_local(&mut self, local: LocalId) {
        if !self.written.contains(&local) {
            self.read_before_write.insert(local);
        }
    }

    fn write_local(&mut self, local: LocalId) {
        self.written.insert(local);
        self.all_writes.insert(local);
    }

    fn read_operand(&mut self, operand: &Operand) {
        if let Operand::Local(local) = operand {
            self.read_local(*local);
        }
    }

    fn read_owned(&mut self, value: &OwnedVal) {
        if let OwnedVal::Local(local) = value {
            self.read_local(*local);
        }
    }

    fn read_init(&mut self, init: &Init) {
        match init {
            Init::Copy(operand) => self.read_operand(operand),
            Init::Owned(value) => {
                if matches!(value, OwnedVal::Local(_)) {
                    self.move_drop = true;
                }
                self.read_owned(value);
            }
        }
    }

    fn read_place(&mut self, place: &Place) {
        match place {
            Place::Local(local) => self.read_local(*local),
            Place::Field { base, .. } => self.read_place(base),
            Place::Index { base, index, .. } => {
                self.read_place(base);
                self.read_operand(index);
                self.trap = true;
            }
            Place::Lane { base, index, .. } => {
                self.read_place(base);
                self.read_operand(index);
                self.trap = true;
            }
        }
    }

    fn write_place_root(&mut self, place: &Place) {
        match place {
            Place::Local(local) => self.write_local(*local),
            Place::Field { base, .. } | Place::Index { base, .. } | Place::Lane { base, .. } => {
                self.write_place_root(base);
            }
        }
    }

    fn scan_rvalue(&mut self, value: &RValue) {
        match value {
            RValue::Copy(operand) => self.read_operand(operand),
            RValue::StrLit(_) => {}
            RValue::MoveLocal(local) => {
                self.move_drop = true;
                self.read_local(*local);
            }
            RValue::Clone { place, .. } => self.read_place(place),
            RValue::Unary { op, operand, .. } => {
                self.read_operand(operand);
                if matches!(op, UnaryOp::Neg) {
                    self.trap = true;
                }
            }
            RValue::Binary { op, lhs, rhs, .. } => {
                self.read_operand(lhs);
                self.read_operand(rhs);
                if matches!(
                    op,
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod
                ) {
                    self.trap = true;
                }
            }
            RValue::Call { args, .. } => {
                self.effect = true;
                for arg in args {
                    match arg {
                        CallArg::Value(operand) => self.read_operand(operand),
                        CallArg::Owned(value) => self.read_owned(value),
                        CallArg::Ref { local, mutable } => {
                            self.read_local(*local);
                            if *mutable {
                                self.write_local(*local);
                            }
                        }
                        CallArg::PlaceRef { place, .. } => self.read_place(place),
                    }
                }
            }
            RValue::Print { arg } => {
                self.effect = true;
                self.read_operand(arg);
            }
            RValue::Len { operand } => self.read_operand(operand),
            RValue::IsVariant { value, .. } => self.read_operand(value),
            RValue::ParallelMap { count, context, .. } => {
                self.effect = true;
                self.read_operand(count);
                if let Some(context) = context {
                    self.read_operand(context);
                }
            }
            RValue::ListLit { elems, .. }
            | RValue::TupleLit { elems, .. }
            | RValue::StructLit { fields: elems, .. }
            | RValue::EnumLit { fields: elems, .. } => {
                for init in elems {
                    self.read_init(init);
                }
            }
            RValue::Field { base, .. } => self.read_place(base),
            RValue::Index { base, index, .. } => {
                self.read_place(base);
                self.read_operand(index);
                self.trap = true;
            }
            RValue::VectorLit { elems, .. } => {
                for operand in elems {
                    self.read_operand(operand);
                }
            }
            RValue::VectorSplat { value, .. } => self.read_operand(value),
            RValue::LaneExtract { vector, index, .. } => {
                self.read_operand(vector);
                self.read_operand(index);
                self.trap = true;
            }
            RValue::LaneInsert {
                vector,
                index,
                value,
                ..
            } => {
                self.read_operand(vector);
                self.read_operand(index);
                self.read_operand(value);
                self.trap = true;
            }
            RValue::VectorSelect {
                mask,
                if_true,
                if_false,
                ..
            } => {
                self.read_operand(mask);
                self.read_operand(if_true);
                self.read_operand(if_false);
            }
            RValue::VectorAny { mask, .. }
            | RValue::VectorAll { mask, .. }
            | RValue::VectorReduceMin { vector: mask, .. }
            | RValue::VectorReduceMax { vector: mask, .. }
            | RValue::VectorReverse { vector: mask, .. } => self.read_operand(mask),
            RValue::VectorMin { lhs, rhs, .. } | RValue::VectorMax { lhs, rhs, .. } => {
                self.read_operand(lhs);
                self.read_operand(rhs);
            }
            RValue::VectorReduceAdd { vector, .. } => self.read_operand(vector),
        }
    }

    fn scan_stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.scan_stmt(stmt);
        }
    }

    fn scan_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Assign { local, value } => {
                self.scan_rvalue(value);
                self.write_local(*local);
                update_const_env(&mut self.consts, *local, value);
            }
            Stmt::AssignPlace { place, value, .. } => {
                self.place_write = true;
                self.scan_rvalue(value);
                self.read_place(place);
                self.write_place_root(place);
                self.consts.clear();
            }
            Stmt::CompoundAssign { place, value, .. } => {
                self.place_write = true;
                self.scan_rvalue(value);
                self.read_place(place);
                self.write_place_root(place);
                self.consts.clear();
            }
            Stmt::Swap { left, right, .. } => {
                self.place_write = true;
                self.read_place(left);
                self.read_place(right);
                self.write_place_root(left);
                self.write_place_root(right);
                self.consts.clear();
            }
            Stmt::Destructure { value, targets, .. } => {
                self.control = true;
                self.scan_rvalue(value);
                for target in targets {
                    if let Some(local) = target.local {
                        self.write_local(local);
                    }
                }
                self.consts.clear();
            }
            Stmt::Expr(value) => {
                self.scan_rvalue(value);
                if rvalue_may_write_locals(value) {
                    self.consts.clear();
                }
            }
            Stmt::Drop(local) => {
                self.move_drop = true;
                self.read_local(*local);
                self.consts.remove(local);
            }
            Stmt::Return { value, .. } => {
                self.early_exit = true;
                if let Some(operand) = value {
                    self.read_operand(operand);
                }
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond_const = operand_const(cond, &self.consts);
                match cond_const {
                    Some(ConstValue::Bool(true)) => self.scan_stmts(then_body),
                    Some(ConstValue::Bool(false)) => self.scan_stmts(else_body),
                    _ => {
                        self.read_operand(cond);
                        let base_written = self.written.clone();
                        let base_consts = self.consts.clone();
                        self.scan_stmts(then_body);
                        let then_written = self.written.clone();
                        let then_consts = self.consts.clone();
                        self.written = base_written;
                        self.consts = base_consts.clone();
                        self.scan_stmts(else_body);
                        let else_written = self.written.clone();
                        let else_consts = self.consts.clone();
                        self.written = then_written.intersection(&else_written).copied().collect();
                        self.consts = merge_const_envs(&then_consts, &else_consts);
                    }
                }
            }
            Stmt::Loop { body } => {
                self.nested_loop = true;
                let base = self.written.clone();
                self.consts.clear();
                self.scan_stmts(body);
                self.written = base;
                self.consts.clear();
            }
            Stmt::ForRange {
                var,
                start,
                end,
                body,
                ..
            } => {
                self.nested_loop = true;
                self.read_operand(start);
                self.read_operand(end);
                let base = self.written.clone();
                self.consts.clear();
                self.write_local(*var);
                self.scan_stmts(body);
                self.written = base;
                self.consts.clear();
            }
            Stmt::ForList {
                var, list, body, ..
            } => {
                self.nested_loop = true;
                self.read_local(*list);
                let base = self.written.clone();
                self.consts.clear();
                self.write_local(*var);
                self.scan_stmts(body);
                self.written = base;
                self.consts.clear();
            }
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                self.control = true;
                self.read_local(*scrutinee);
                let base = self.written.clone();
                let base_consts = self.consts.clone();
                let mut definite: Option<BTreeSet<LocalId>> = None;
                for arm in arms {
                    self.written = base.clone();
                    self.consts = base_consts.clone();
                    for binding in &arm.bindings {
                        self.write_local(*binding);
                    }
                    self.scan_stmts(&arm.body);
                    let arm_written = self.written.clone();
                    definite = Some(match definite {
                        None => arm_written,
                        Some(previous) => previous.intersection(&arm_written).copied().collect(),
                    });
                }
                self.written = definite.unwrap_or(base);
                self.consts.clear();
            }
            Stmt::Break(_) | Stmt::Continue(_) => {
                self.early_exit = true;
                self.consts.clear();
            }
            Stmt::Check(check) => {
                self.effect = true;
                self.read_operand(&check.cond);
            }
        }
    }
}

fn rvalue_span(value: &RValue) -> Option<Span> {
    match value {
        RValue::Unary { span, .. }
        | RValue::Binary { span, .. }
        | RValue::ParallelMap { span, .. }
        | RValue::Index { span, .. }
        | RValue::LaneExtract { span, .. }
        | RValue::LaneInsert { span, .. }
        | RValue::VectorReduceAdd { span, .. } => Some(*span),
        RValue::Clone { place, .. } | RValue::Field { base: place, .. } => place_span(place),
        _ => None,
    }
}

fn place_span(place: &Place) -> Option<Span> {
    match place {
        Place::Local(_) => None,
        Place::Field { base, .. } => place_span(base),
        Place::Index { span, .. } | Place::Lane { span, .. } => Some(*span),
    }
}

fn first_span_in_stmts(stmts: &[Stmt]) -> Option<Span> {
    stmts.iter().find_map(first_span_in_stmt)
}

fn first_span_in_stmt(stmt: &Stmt) -> Option<Span> {
    match stmt {
        Stmt::Assign { value, .. } => rvalue_span(value),
        Stmt::AssignPlace { place, value, .. } => rvalue_span(value).or_else(|| place_span(place)),
        Stmt::CompoundAssign { span, .. } => Some(*span),
        Stmt::Swap { left, right, .. } => place_span(left).or_else(|| place_span(right)),
        Stmt::Destructure { value, .. } => rvalue_span(value),
        Stmt::Expr(value) => rvalue_span(value),
        Stmt::Return { span, .. } => Some(*span),
        Stmt::If {
            then_body,
            else_body,
            ..
        } => first_span_in_stmts(then_body).or_else(|| first_span_in_stmts(else_body)),
        Stmt::Loop { body } | Stmt::ForRange { body, .. } | Stmt::ForList { body, .. } => {
            first_span_in_stmts(body)
        }
        Stmt::Match { span, .. } => Some(*span),
        Stmt::Break(span) | Stmt::Continue(span) => Some(*span),
        Stmt::Check(check) => Some(check.span),
        Stmt::Drop(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn compile(source: &str) -> mir::Program {
        crate::compile_to_mir(source, "test.octo").expect("test source compiles")
    }

    const VECTOR_SOURCE: &str = "def main():\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    b: Vector[Int, 4] = Vector.splat(2)\n    c: Vector[Int, 4] = a + b\n    d: Vector[Int, 4] = c.with_lane(0, 9)\n    print(d[0])\n";

    const PARALLEL_SOURCE: &str = "def worker(i: Int) -> Int:\n    return i + 1\n\ndef main():\n    xs: List[Int] = parallel_map(worker, 8)\n    print(len(xs))\n";

    const PARALLEL_CTX_SOURCE: &str = "def worker(i: Int, ctx: Int) -> Int:\n    return i + ctx\n\ndef main():\n    xs: List[Int] = parallel_map(worker, 8, 3)\n    print(len(xs))\n";

    #[test]
    fn analyzes_vector_candidates_deterministically() {
        let program = compile(VECTOR_SOURCE);
        let first = analyze(&program);
        let second = analyze(&program);
        assert_eq!(first, second);
        assert!(!first.is_empty());
        assert!(
            first
                .iter()
                .all(|finding| finding.kind == CandidateKind::Vector && finding.is_legal())
        );
        let rendered: Vec<String> = first.iter().map(Finding::render).collect();
        assert!(rendered[0].starts_with("octo_fn_main vector legal causes=none"));
    }

    #[test]
    fn analyzes_parallel_map_candidates() {
        let program = compile(PARALLEL_SOURCE);
        let findings = analyze(&program);
        let parallel: Vec<&Finding> = findings
            .iter()
            .filter(|f| f.kind == CandidateKind::ParallelMap)
            .collect();
        assert_eq!(parallel.len(), 1);
        assert!(parallel[0].is_legal());
        assert!(
            parallel[0]
                .render()
                .contains("parallel-map legal causes=none")
        );
    }

    #[test]
    fn detects_vector_rejection_causes() {
        let mut program = compile(VECTOR_SOURCE);
        let main = program
            .functions
            .iter_mut()
            .find(|f| f.name == "main")
            .expect("main");
        let mut mutated = false;
        for stmt in &mut main.body {
            if let Stmt::Assign {
                value: RValue::VectorLit { elem_ty, lanes, .. },
                ..
            } = stmt
            {
                *lanes = 0;
                *elem_ty = Ty::Str;
                mutated = true;
                break;
            }
        }
        assert!(mutated, "expected a VectorLit assignment");
        let findings = analyze(&program);
        let rejected = findings
            .iter()
            .find(|f| f.status == Status::Rejected)
            .expect("rejected vector finding");
        assert!(rejected.causes.contains(&"vector-lanes-nonpositive"));
        assert!(rejected.causes.contains(&"vector-elem-unsupported"));
    }

    const LOOP_LEGAL_SOURCE: &str =
        "def main():\n    x: Int = 0\n    for i in 0..4:\n        x = i\n    print(x)\n";

    fn loop_findings(program: &mir::Program) -> Vec<Finding> {
        analyze(program)
            .into_iter()
            .filter(|finding| finding.kind == CandidateKind::Loop)
            .collect()
    }

    #[test]
    fn derives_cfg_loop_regions_for_structured_loops() {
        let source = "def main():\n    x: Int = 0\n    for i in 0..4:\n        for j in 0..4:\n            x = j\n    while x < 2:\n        x = x + 1\n    print(x)\n";
        let program = compile(source);
        let first = loop_regions(&program);
        let second = loop_regions(&program);
        assert_eq!(first, second);
        assert_eq!(first.len(), 3);
        for region in &first {
            assert_eq!(region.function, "octo_fn_main");
            assert!(region.blocks.contains(&region.header));
            assert!(region.blocks.contains(&region.tail));
            assert!(region.blocks.windows(2).all(|pair| pair[0] < pair[1]));
        }
        assert!(first.iter().any(|region| !region.live_in_header.is_empty()));
        assert!(
            first
                .iter()
                .any(|region| !region.state_in_header.is_empty())
        );
        for r in &first {
            eprintln!("REGION {:?}", r);
        }
        eprintln!("MIR {:?}", program.functions[0].body);
        assert!(first.iter().any(|region| region.trip_count == Some(4)));
        assert!(first.iter().any(|region| region.trip_count.is_none()));
        let rendered: Vec<String> = first.iter().map(LoopRegion::render).collect();
        assert!(
            rendered
                .iter()
                .all(|line| line.starts_with("octo_fn_main loop header="))
        );
        assert!(rendered.iter().any(|line| line.contains("span=0:3:")));
        assert!(rendered.iter().any(|line| line.contains("span=0:4:")));
        let unique: BTreeSet<&String> = rendered.iter().collect();
        assert_eq!(unique.len(), 3);
    }

    #[test]
    fn analyzes_loop_candidates_deterministically() {
        let program = compile(LOOP_LEGAL_SOURCE);
        let first = analyze(&program);
        let second = analyze(&program);
        assert_eq!(first, second);
        let loops: Vec<&Finding> = first
            .iter()
            .filter(|finding| finding.kind == CandidateKind::Loop)
            .collect();
        assert_eq!(loops.len(), 1);
        assert!(loops[0].is_legal());
        assert_eq!(
            loops[0].render(),
            "octo_fn_main loop legal causes=none @0:3:9"
        );
    }

    #[test]
    fn detects_loop_effect_and_trap_barriers() {
        let call_source = "def bump(x: Int) -> Int:\n    return x + 1\n\ndef main():\n    y: Int = 0\n    for i in 0..4:\n        y = bump(i)\n    print(y)\n";
        let program = compile(call_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert!(loops[0].causes.contains(&"loop-effect-barrier"));

        let print_source = "def main():\n    for i in 0..4:\n        print(i)\n";
        let program = compile(print_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert!(loops[0].causes.contains(&"loop-effect-barrier"));

        let trap_source =
            "def main():\n    x: Int = 0\n    for i in 0..4:\n        x = i + 1\n    print(x)\n";
        let program = compile(trap_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert!(loops[0].causes.contains(&"loop-trap-barrier"));
        assert!(!loops[0].is_legal());
    }

    #[test]
    fn detects_loop_carried_dependence_and_trap() {
        let source = "def main():\n    total: Int = 0\n    for i in 0..4:\n        total = total + i\n    print(total)\n";
        let program = compile(source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert_eq!(
            loops[0].causes,
            vec!["loop-trap-barrier", "loop-carried-dependence"]
        );
    }

    #[test]
    fn detects_loop_control_and_nested_barriers() {
        let match_source = "enum Flag:\n    On\n    Off\n\ndef main():\n    x: Int = 0\n    for i in 0..4:\n        f: Flag = Flag.On\n        match f:\n            case Flag.On:\n                x = 1\n            case Flag.Off:\n                x = 2\n    print(x)\n";
        let program = compile(match_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert!(loops[0].causes.contains(&"loop-control-barrier"));

        let nested_source = "def main():\n    x: Int = 0\n    for i in 0..4:\n        for j in 0..4:\n            x = j\n    print(x)\n";
        let program = compile(nested_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 2);
        assert!(loops[0].causes.contains(&"loop-nested-loop"));
        assert!(loops[1].is_legal());
    }

    #[test]
    fn detects_loop_place_write_and_move_drop_barriers() {
        let place_source = "struct S:\n    x: Int\n\ndef main():\n    s: S = S(0)\n    for i in 0..4:\n        s.x = i\n    print(s.x)\n";
        let program = compile(place_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert!(loops[0].causes.contains(&"loop-place-write-barrier"));
        assert!(loops[0].causes.contains(&"loop-carried-dependence"));

        let mut program = compile(LOOP_LEGAL_SOURCE);
        let main = program
            .functions
            .iter_mut()
            .find(|function| function.name == "main")
            .expect("main");
        let mut mutated = false;
        for stmt in &mut main.body {
            if let Stmt::ForRange { body, .. } = stmt {
                body.push(Stmt::Drop(0));
                mutated = true;
            }
        }
        assert!(mutated);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert!(loops[0].causes.contains(&"loop-move-drop-barrier"));
    }

    #[test]
    fn detects_loop_early_exit_and_index_traps() {
        let break_source =
            "def main():\n    for i in 0..4:\n        if i == 2:\n            break\n";
        let program = compile(break_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].causes, vec!["loop-early-exit"]);

        let index_source = "def main():\n    xs: List[Int] = [1, 2, 3]\n    x: Int = 0\n    for i in 0..3:\n        x = xs[i]\n    print(x)\n";
        let program = compile(index_source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].causes, vec!["loop-trap-barrier"]);
    }

    #[test]
    fn analyzes_vector_operator_candidates() {
        let source = "def main():\n    a: Vector[Int, 4] = [1, 2, 3, 4]\n    b: Vector[Int, 4] = Vector.splat(2)\n    c: Vector[Int, 4] = a + b\n    d: Vector[Int, 4] = -c\n    print(d.reduce_add())\n";
        let program = compile(source);
        let findings = analyze(&program);
        let vectors: Vec<&Finding> = findings
            .iter()
            .filter(|finding| finding.kind == CandidateKind::Vector)
            .collect();
        assert!(vectors.len() >= 5);
        assert!(vectors.iter().all(|finding| finding.is_legal()));
    }

    #[test]
    fn detects_parallel_worker_and_context_mismatches() {
        let mut program = compile(PARALLEL_CTX_SOURCE);
        let worker = program
            .functions
            .iter_mut()
            .find(|f| f.name == "worker")
            .expect("worker");
        worker.ret_ty = Ty::Str;
        worker.params.truncate(1);
        let findings = analyze(&program);
        let rejected = findings
            .iter()
            .find(|f| f.kind == CandidateKind::ParallelMap && f.status == Status::Rejected)
            .expect("rejected parallel_map finding");
        assert!(rejected.causes.contains(&"parallel-worker-signature"));
        assert!(rejected.causes.contains(&"parallel-context-arity"));

        let mut missing = compile(PARALLEL_SOURCE);
        let main = missing
            .functions
            .iter_mut()
            .find(|f| f.name == "main")
            .expect("main");
        for stmt in &mut main.body {
            if let Stmt::Assign {
                value: RValue::ParallelMap { worker, .. },
                ..
            } = stmt
            {
                *worker = 999;
            }
        }
        let findings = analyze(&missing);
        assert!(
            findings
                .iter()
                .any(|f| f.causes.contains(&"parallel-worker-missing"))
        );
    }

    #[test]
    fn attaches_proof_evidence_with_provenance_deterministically() {
        let source = "def proved(x: Int) -> Int:\n    ensures result == x\n    v: Vector[Int, 4] = [x, x, x, x]\n    return x\n\ndef opaque(s: Str) -> Bool:\n    ensures result == True\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    return s == \"abc\"\n\ndef main():\n    print(proved(1))\n    print(opaque(\"abc\"))\n";
        let hir = crate::compile_to_hir(source, "test.octo").expect("test source compiles");
        let report = crate::prove::prove(&hir);
        assert_eq!(report.clauses.len(), 2);
        assert!(
            report
                .clauses
                .iter()
                .all(|clause| !clause.symbol.is_empty())
        );
        let program = compile(source);
        let first = analyze_with_proof(&program, &report);
        let second = analyze_with_proof(&program, &report);
        assert_eq!(first, second);

        let proved = first
            .iter()
            .find(|finding| finding.function == "octo_fn_proved")
            .expect("proved finding");
        assert_eq!(proved.evidence.len(), 1);
        assert_eq!(proved.evidence[0].function, "octo_fn_proved");
        assert_eq!(proved.evidence[0].clause_kind, ClauseKind::Ensures);
        assert_eq!(proved.evidence[0].verdict, Verdict::Proved);
        assert_eq!(proved.evidence[0].text, "result == x");
        assert_eq!(proved.evidence[0].span.source, 0);
        assert!(!proved.evidence[0].provenance.rules.is_empty());
        assert!(proved.evidence[0].provenance.unknown_causes.is_empty());
        let rendered = proved.render_with_evidence();
        assert!(
            rendered
                .contains("evidence octo_fn_proved ensures `result == x` verdict=proved span=0:")
        );
        assert!(rendered.contains("rules=linear-int-bool-solver unknown=none"));
        assert!(!rendered.contains(" hints="));
        assert!(proved.evidence[0].provenance.hints().is_empty());

        let opaque = first
            .iter()
            .find(|finding| finding.function == "octo_fn_opaque")
            .expect("opaque finding");
        assert_eq!(opaque.evidence.len(), 1);
        assert_eq!(opaque.evidence[0].verdict, Verdict::Unknown);
        assert!(
            opaque.evidence[0]
                .provenance
                .unknown_causes
                .contains(&crate::prove::UnknownCause::OpaqueStringContent)
        );
        assert!(opaque.render_with_evidence().contains("verdict=unknown"));
        assert!(
            opaque
                .render_with_evidence()
                .contains("unknown=opaque-string-content")
        );
        let opaque_hints = opaque.evidence[0].provenance.hints();
        assert_eq!(opaque_hints.len(), 1);
        assert!(opaque_hints[0].contains("string length/equality"));
        assert!(
            opaque
                .render_with_evidence()
                .contains("hints=add an explicit string length/equality `requires` or compare literal-backed strings")
        );
    }

    #[test]
    fn refines_loop_predicates_and_trip_counts() {
        let source = "def main():\n    x: Int = 0\n    for i in 0..0:\n        print(i)\n    for j in 0..1:\n        x = x\n    for k in 0..2:\n        x = x\n    for m in 0..4:\n        if False:\n            print(m)\n    print(x)\n";
        let program = compile(source);
        let loops = loop_findings(&program);
        assert_eq!(loops.len(), 4);
        assert!(loops[0].is_legal(), "zero-trip loop body is unreachable");
        assert!(
            loops[1].is_legal(),
            "single-iteration loop has no next iteration"
        );
        assert_eq!(loops[2].causes, vec!["loop-carried-dependence"]);
        assert!(loops[3].is_legal(), "constant-false branch is dead");

        let regions = loop_regions(&program);
        let trips: Vec<Option<i64>> = regions.iter().map(|region| region.trip_count).collect();
        assert_eq!(trips, vec![Some(0), Some(1), Some(2), Some(4)]);
        let rendered: Vec<String> = regions.iter().map(LoopRegion::render).collect();
        for expected in [
            "trip=const:0",
            "trip=const:1",
            "trip=const:2",
            "trip=const:4",
        ] {
            assert!(rendered.iter().any(|line| line.contains(expected)));
        }

        let taken =
            compile("def main():\n    for i in 0..4:\n        if True:\n            print(i)\n");
        let loops = loop_findings(&taken);
        assert_eq!(loops.len(), 1);
        assert!(loops[0].causes.contains(&"loop-effect-barrier"));
    }

    #[test]
    fn proof_evidence_is_absent_without_clauses_or_matches() {
        let program = compile(VECTOR_SOURCE);
        let hir = crate::compile_to_hir(VECTOR_SOURCE, "test.octo").expect("test source compiles");
        let report = crate::prove::prove(&hir);
        assert!(report.clauses.is_empty());
        assert_eq!(analyze_with_proof(&program, &report), analyze(&program));
        let findings = analyze(&program);
        assert!(findings.iter().all(|finding| finding.evidence.is_empty()));
        assert!(
            findings
                .iter()
                .all(|finding| !finding.render_with_evidence().contains("evidence "))
        );
    }
}
