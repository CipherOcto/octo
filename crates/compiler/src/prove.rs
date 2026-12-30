//! M3 proof-lite for the bounded linear `Int`/`Bool` fragment.
//!
//! The analyzer symbolically executes a function's typed HIR into
//! path-sensitive verification conditions for `requires`/`ensures` clauses and
//! checks them with an in-tree integer linear-arithmetic solver. Verdicts are
//! `proved`, `failed`, or `unknown`; the analysis never claims a proof it did
//! not produce and never silently drops runtime checks.
//!
//! Fragment and honesty rules:
//! - Only `Int` and `Bool` locals/parameters/literals, unary `-`/`not`,
//!   linear `+`/`-` (and multiplication by a constant), comparisons,
//!   `and`/`or`, and division/modulo by constant `±1` (D066) or other
//!   non-zero constant divisors via linear quotient/remainder constraints
//!   with truncation-toward-zero sign rules (D077) are modeled. Calls,
//!   non-linear multiplication, variable or zero `/`/`%` divisors, unknown
//!   string contents beyond equal-origin equality (D080), and user-call
//!   effects are out of fragment;
//!   solver inequalities are normalized to primitive integer form with a
//!   floored right-hand side, which recovers quotient/remainder integrality
//!   for modeled division/modulo and related parity obligations (D078);
//!   obligations beyond the solver's expansion/node limits or beyond these
//!   single-row integer cuts may still report `unknown` (D077/D078);
//!   string values model byte length and concatenation (D060),
//!   literal-backed contents prove equality/inequality on literal strings
//!   (D062), and unknown-content strings carry structural content origins so
//!   equal origins (copies, clones, deterministic leaves, empty-string
//!   concatenation, and structurally identical concatenations) prove
//!   equality while different or mixed contents stay `unknown` (D080);
//!   concatenation origins are flattened with empty literals dropped and
//!   adjacent literals merged, preserving associativity and literal
//!   regrouping equivalences (D081); unknown or different-origin string
//!   equality is modeled as equal byte lengths plus an opaque content
//!   predicate, so length-implied string inequalities prove while any
//!   `failed` counterexample that still depends on an opaque content
//!   predicate is conservatively reported `unknown` (D082); opaque predicates
//!   are keyed by canonical origin pairs after canceling matching literal
//!   prefix/suffix characters and matching non-literal origin pieces from
//!   both origins, so repeated and symmetric comparisons share one predicate
//!   and concatenation equalities cancel to their non-literal cores
//!   (D083/D088/D090), equality congruence/
//!   transitivity axioms over up to twelve enrolled atomic/literal origins
//!   propagate chains and shared-literal equalities while subsuming the
//!   literal-conflict implications (D085/D086); concatenation origins
//!   outside that closure are related by component-wise concatenation
//!   congruence and targeted transitivity over up to twelve tracked
//!   concatenation origins, including mixed concat/atomic and
//!   concat-only chains (D092/D093);
//!   comparisons involving the empty literal, including a canonical
//!   core that becomes empty after cancellation, reduce to length equality
//!   because the empty string is uniquely determined by length zero
//!   (D089/D091); after cancellation, origins with fixed literal first or
//!   last characters that disagree are contradictory (`Const(false)`), so
//!   impossible concatenation equalities make the path unsatisfiable (D098).
//!   Constant-index reads of parameter lists produce deterministic
//!   arbitrary element symbols for modeled scalar element types (D061),
//!   `Option`/`Result`/enum elements use deterministic variant
//!   discriminants (D064), struct elements have deterministic field symbols
//!   (D065), and constant-index places write per-list overrides (D063). D075
//!   unifies these deterministic symbols into one path encoding: a base
//!   parameter-list element (index < 4096) plus up to four field/index path
//!   steps (each field or index < 256), so mixed paths such as
//!   `xs[0].pairs[0].x`, `xs[0].deep[0][0]`, nested lists of structs, and
//!   four-step struct chains are modeled while deeper paths, per-step indices
//!   >= 256, base indices >= 4096, and symbolic indices remain out of
//!   fragment. `match` on modeled enum/Option/Result values splits paths by
//!   variant and binds modeled payloads (D054). Struct literals and nested
//!   field reads/writes are modeled with field-symbol structs (D055). Pure
//!   list literals retain modeled element symbols for constant-index reads
//!   (D057), and constant-index places update literal-backed modeled lists
//!   (D058) and parameter-list overrides (D063/D065/D069/D070/D072/D073).
//!   Modeled list/string lengths live in a tagged variable namespace where
//!   the solver enforces `0 <= len` for parameter, fresh/havoc, and
//!   deterministic element/field lengths (D067/D068).
//! - On non-trapping executions, evaluating a constant-index read/write on a
//!   modeled list assumes `index + 1 <= len(list)` on the path; this covers
//!   expression reads, place chains, branches, loops, `print` arguments,
//!   `assert`, and `requires`/`ensures`/invariant clause evaluation (D076).
//!   Bounds from short-circuited `and`/`or` right operands are conditional on
//!   the left operand so skipped reads add no assumption; symbolic indices and
//!   out-of-fragment or out-of-range reads stay unknown.
//! - `Int` arithmetic is modeled as mathematical integers. `proved` therefore
//!   means the clause cannot evaluate to false on any non-trapping execution
//!   in the fragment; overflow traps are separately enforced at runtime.
//! - Whole-local built-in compound assignment (`+=`, `-=`, `*=`) and
//!   whole-local swap exchange modeled symbols; whole-local parallel
//!   assignment evaluates modeled RHS values against the pre-statement
//!   environment and then stores them left-to-right. Field-chain place
//!   assignment, compound assignment, swap, and parallel targets rooted at a
//!   local update modeled struct fields and constant-index list elements
//!   (D055/D056/D058); symbolic indices, variable/zero `/`/`%` divisors, and
//!   user-call effects remain out of fragment (`unknown`).
//! - `if`/`return` paths are split and tracked with path conditions.
//! - `while`, range-`for`, and `for ... in list` loops are analyzed only with
//!   explicit `invariant` clauses; entry and preservation obligations are
//!   checked and the invariant is assumed on loop exit. Range-`for` models the
//!   once-evaluated bounds and hidden iteration counter (body assignments to
//!   the loop variable do not affect iteration). `for ... in list` models list
//!   lengths (`len(list)`, list-literal lengths, and arbitrary parameter
//!   lengths) with an arbitrary fresh `Int`/`Bool` element symbol each
//!   iteration; list elements/indexing are modeled for pure list literals at
//!   constant indices (D057) and constant-index literal-backed place updates
//!   are modeled (D058), while loop element values remain arbitrary. A loop
//!   without invariants makes the function `unknown`. `match` on a known
//!   variant executes only that arm with its modeled payload; matching an
//!   unknown-variant enum splits one path per arm with a discriminant
//!   equality condition and arbitrary fresh modeled payload bindings. Repeated
//!   matches on the same enum value (same discriminant) reuse deterministic
//!   payload symbols keyed by discriminant, variant, and field index (D145).
//!   An out-of-fragment scrutinee makes the state `unknown`.
//! - No external SMT solver and no floating point are used; constants and
//!   coefficients use checked 128-bit integers and exact rationals. Top-level
//!   boolean unit conjuncts are propagated to a fixed point before DNF
//!   expansion, pruning cube expansion without changing satisfiability
//!   (D094). During DNF expansion, conjunction parts are ordered to process
//!   linear constraints and literals before disjunctions, and partial cubes
//!   whose accumulated linear constraints are infeasible are pruned before
//!   boolean expansion multiplies; `Unknown` feasibility is retained
//!   conservatively (D096). When DNF expansion exceeds the cube cap, a
//!   bounded deterministic DPLL-style fallback branches on Boolean variables
//!   and recomputes DNF per branch, returning `Sat`/`Unsat` only when the
//!   explored assignments decide it and `Unknown` at its depth/node limits
//!   (D099). Solver limits turn into `unknown` rather than an unsound answer.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use crate::diag::Span;
use crate::hir::{
    BinOp, Callee, Expr, ExprKind, Function, FunctionId, Program, Stmt, Ty, TypeDefs, UnaryOp,
};
use crate::mir::{CheckKind, Program as MirProgram};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Proved,
    Failed,
    Unknown,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Proved => "proved",
            Verdict::Failed => "failed",
            Verdict::Unknown => "unknown",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClauseKind {
    Requires,
    Ensures,
}

impl ClauseKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ClauseKind::Requires => "requires",
            ClauseKind::Ensures => "ensures",
        }
    }
}

/// Internal rule/fragment attribution for one proof-lite verdict (D139).
/// Provenance is exposed on `ClauseReport` for diagnostics and tests; the
/// user-facing `Report::render` format is unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProofRule {
    /// The bounded integer/boolean linear solver decided proved/failed.
    LinearIntBoolSolver,
    /// An opaque string-content counterexample prevented a failure verdict.
    OpaqueStringContent,
    /// Execution or clause evaluation left the modeled fragment.
    OutOfFragment,
    /// A deterministic analysis or solver budget was exhausted.
    BudgetExhausted,
    /// No reachable return state existed to check the clause.
    NoReturnStates,
}

impl ProofRule {
    /// Stable deterministic label for evidence rendering.
    pub fn as_str(self) -> &'static str {
        match self {
            ProofRule::LinearIntBoolSolver => "linear-int-bool-solver",
            ProofRule::OpaqueStringContent => "opaque-string-content",
            ProofRule::OutOfFragment => "out-of-fragment",
            ProofRule::BudgetExhausted => "budget-exhausted",
            ProofRule::NoReturnStates => "no-return-states",
        }
    }
}

/// Deterministic reason a proof-lite obligation stayed `unknown` (D139).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum UnknownCause {
    /// An evaluated expression, place, statement, or loop invariant left the
    /// modeled fragment.
    OutOfFragment,
    /// The deterministic statement-step budget (`MAX_STEPS`) was exhausted.
    StepBudget,
    /// The path-state cap (`MAX_STATES`) was exceeded at a branch.
    StateBudget,
    /// DNF cube expansion exceeded the cube cap with no boolean branch left.
    DnfBudget,
    /// DPLL fallback exceeded its depth or node cap.
    DpllBudget,
    /// Integer feasibility search exceeded its depth or node cap.
    IntegerSolverLimit,
    /// Integer solver arithmetic/row-cap fallback could not decide.
    IntegerSolverOverflow,
    /// String-origin/concatenation-origin interning cap dropped axioms.
    StringOriginBudget,
    /// A counterexample depended on an opaque string-content predicate.
    OpaqueStringContent,
    /// The function had no reachable return state for the ensures clause.
    NoReturnStates,
    /// A loop was analyzed without invariants or an invariant was not proved.
    LoopInvariant,
}

impl UnknownCause {
    /// Stable deterministic label for evidence rendering.
    pub fn as_str(self) -> &'static str {
        match self {
            UnknownCause::OutOfFragment => "out-of-fragment",
            UnknownCause::StepBudget => "step-budget",
            UnknownCause::StateBudget => "state-budget",
            UnknownCause::DnfBudget => "dnf-budget",
            UnknownCause::DpllBudget => "dpll-budget",
            UnknownCause::IntegerSolverLimit => "integer-solver-limit",
            UnknownCause::IntegerSolverOverflow => "integer-solver-overflow",
            UnknownCause::StringOriginBudget => "string-origin-budget",
            UnknownCause::OpaqueStringContent => "opaque-string-content",
            UnknownCause::NoReturnStates => "no-return-states",
            UnknownCause::LoopInvariant => "loop-invariant",
        }
    }

    fn rule(self) -> ProofRule {
        match self {
            UnknownCause::OutOfFragment | UnknownCause::LoopInvariant => ProofRule::OutOfFragment,
            UnknownCause::OpaqueStringContent => ProofRule::OpaqueStringContent,
            UnknownCause::NoReturnStates => ProofRule::NoReturnStates,
            UnknownCause::StepBudget
            | UnknownCause::StateBudget
            | UnknownCause::DnfBudget
            | UnknownCause::DpllBudget
            | UnknownCause::IntegerSolverLimit
            | UnknownCause::IntegerSolverOverflow
            | UnknownCause::StringOriginBudget => ProofRule::BudgetExhausted,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClauseProvenance {
    /// Rules/fragments that produced this verdict, sorted and deduplicated.
    pub rules: Vec<ProofRule>,
    /// Unknown causes for an `unknown` verdict, sorted and deduplicated.
    pub unknown_causes: Vec<UnknownCause>,
}

impl ClauseProvenance {
    fn for_verdict(verdict: Verdict, causes: &BTreeSet<UnknownCause>) -> Self {
        let unknown_causes: Vec<UnknownCause> = causes.iter().copied().collect();
        let mut rules = match verdict {
            Verdict::Proved | Verdict::Failed => vec![ProofRule::LinearIntBoolSolver],
            Verdict::Unknown => {
                let mut rules: Vec<ProofRule> =
                    unknown_causes.iter().map(|cause| cause.rule()).collect();
                rules.sort();
                rules.dedup();
                if rules.is_empty() {
                    rules.push(ProofRule::OutOfFragment);
                }
                rules
            }
        };
        rules.sort();
        rules.dedup();
        ClauseProvenance {
            rules,
            unknown_causes: if verdict == Verdict::Unknown {
                unknown_causes
            } else {
                Vec::new()
            },
        }
    }

    /// Deterministic prover-idiom hints for an `unknown` obligation (D387).
    /// Proved/failed obligations carry no hints; each unknown cause maps to a
    /// stable actionable suggestion, deduplicated in cause order.
    pub fn hints(&self) -> Vec<&'static str> {
        let mut hints = Vec::new();
        for cause in &self.unknown_causes {
            let hint = match cause {
                UnknownCause::OutOfFragment => {
                    "keep the obligation inside the modeled Int/Bool/struct/list/tuple fragment; order `requires` bounds before the body and prefer short-circuit `and`/`or`"
                }
                UnknownCause::LoopInvariant => {
                    "add an explicit `invariant` clause whose entry and preservation obligations are proved"
                }
                UnknownCause::OpaqueStringContent => {
                    "add an explicit string length/equality `requires` or compare literal-backed strings"
                }
                UnknownCause::NoReturnStates => {
                    "provide a reachable return path under the `requires` assumptions"
                }
                UnknownCause::StepBudget
                | UnknownCause::StateBudget
                | UnknownCause::DnfBudget
                | UnknownCause::DpllBudget
                | UnknownCause::IntegerSolverLimit
                | UnknownCause::IntegerSolverOverflow
                | UnknownCause::StringOriginBudget => {
                    "reduce branch, nested list-write, or arithmetic complexity and split the obligation into smaller helpers"
                }
            };
            if !hints.contains(&hint) {
                hints.push(hint);
            }
        }
        hints
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClauseReport {
    pub function: String,
    /// Stable MIR/LLVM symbol of the declaring function (D270 evidence).
    pub symbol: String,
    /// Span of the clause keyword (D270 evidence).
    pub span: Span,
    pub kind: ClauseKind,
    pub text: String,
    pub verdict: Verdict,
    pub provenance: ClauseProvenance,
}

impl ClauseReport {
    /// Deterministic prover-idiom hints for this clause (D387).
    pub fn hints(&self) -> Vec<&'static str> {
        self.provenance.hints()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub clauses: Vec<ClauseReport>,
}

impl Report {
    pub fn counts(&self) -> (usize, usize, usize) {
        let mut proved = 0;
        let mut failed = 0;
        let mut unknown = 0;
        for clause in &self.clauses {
            match clause.verdict {
                Verdict::Proved => proved += 1,
                Verdict::Failed => failed += 1,
                Verdict::Unknown => unknown += 1,
            }
        }
        (proved, failed, unknown)
    }

    pub fn has_failed(&self) -> bool {
        self.clauses
            .iter()
            .any(|clause| clause.verdict == Verdict::Failed)
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        for clause in &self.clauses {
            let _ = writeln!(
                out,
                "{}: {} `{}`: {}",
                clause.function,
                clause.kind.as_str(),
                clause.text,
                clause.verdict.as_str()
            );
        }
        let (proved, failed, unknown) = self.counts();
        let _ = writeln!(
            out,
            "summary: {proved} proved, {failed} failed, {unknown} unknown"
        );
        out
    }
}

/// One `ensures` clause that proof-lite actually proved (D401). Constructible
/// fields stay private so facts can only be minted by [`proved_check_facts`],
/// never fabricated by a consumer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvedCheckFact {
    function: String,
    symbol: String,
    span: Span,
    text: String,
    provenance: ClauseProvenance,
}

impl ProvedCheckFact {
    pub fn function(&self) -> &str {
        &self.function
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub fn span(&self) -> Span {
        self.span
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn provenance(&self) -> &ClauseProvenance {
        &self.provenance
    }
}

/// Verifier-minted set of proved `ensures` clauses (D401). Only
/// [`proved_check_facts`] can construct one; consumers such as the explicit
/// D032 check-stripping mode or future C7 transactions receive the token and
/// can remove only checks backed by `proved` verdicts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProvedCheckFacts {
    facts: Vec<ProvedCheckFact>,
}

impl ProvedCheckFacts {
    pub fn is_empty(&self) -> bool {
        self.facts.is_empty()
    }

    pub fn len(&self) -> usize {
        self.facts.len()
    }

    pub fn as_slice(&self) -> &[ProvedCheckFact] {
        &self.facts
    }

    pub fn iter(&self) -> impl Iterator<Item = &ProvedCheckFact> {
        self.facts.iter()
    }
}

/// Compute the proved `ensures` clauses for every function in one proof pass
/// (D401). `requires` clauses, assertions, invariants, and `unknown`/`failed`
/// `ensures` clauses never appear in the result.
pub fn proved_check_facts(program: &Program) -> ProvedCheckFacts {
    let mut facts = Vec::new();
    let defs = program.defs();
    let summaries = compute_function_summaries(program);
    let mut_ref_sites = collect_mut_ref_sites(program);
    for function in &program.functions {
        if function.ensures.is_empty() {
            continue;
        }
        let analysis = analyze_function(function, defs, &summaries, &mut_ref_sites);
        for (index, (clause, verdict)) in function
            .ensures
            .iter()
            .zip(analysis.ensures.iter())
            .enumerate()
        {
            if *verdict == Verdict::Proved {
                facts.push(ProvedCheckFact {
                    function: function.name.clone(),
                    symbol: function.symbol.clone(),
                    span: clause.span,
                    text: clause.text.clone(),
                    provenance: analysis.provenance[index].clone(),
                });
            }
        }
    }
    ProvedCheckFacts { facts }
}

/// Remove lowered runtime `ensures` checks backed by the minted proved facts
/// (D401). Checks for other clauses, `unknown`/`failed` ensures, and all
/// non-contract traps stay untouched. Returns the number of removed
/// `Stmt::Check`s.
pub fn strip_proved_check_facts(mir: &mut MirProgram, facts: &ProvedCheckFacts) -> usize {
    if facts.is_empty() {
        return 0;
    }
    let mut removed = 0;
    for function in &mut mir.functions {
        let name = function.name.clone();
        let spans: Vec<Span> = facts
            .facts
            .iter()
            .filter(|fact| fact.function == name)
            .map(|fact| fact.span)
            .collect();
        if spans.is_empty() {
            continue;
        }
        removed += crate::strip_checks_in_stmts(&mut function.body, &mut |check| {
            check.kind == CheckKind::Ensures
                && check.function == name
                && spans.contains(&check.span)
        });
    }
    removed
}

/// Remove lowered runtime `ensures` checks whose proof-lite verdict is
/// `proved` (D032). Only checks for clauses this analyzer actually proved are
/// removed: `requires`, invariants, assertions, and `unknown`/`failed`
/// `ensures` checks stay, as do arithmetic-overflow, bounds, and leak traps.
/// Returns the number of removed `Stmt::Check`s.
pub fn strip_proved_checks(hir: &Program, mir: &mut MirProgram) -> usize {
    let facts = proved_check_facts(hir);
    strip_proved_check_facts(mir, &facts)
}

/// Analyze every `requires`/`ensures` clause in the program.
pub fn prove(program: &Program) -> Report {
    let mut clauses = Vec::new();
    let defs = program.defs();
    let summaries = compute_function_summaries(program);
    let mut_ref_sites = collect_mut_ref_sites(program);
    for function in &program.functions {
        if function.requires.is_empty() && function.ensures.is_empty() {
            continue;
        }
        let analysis = analyze_function(function, defs, &summaries, &mut_ref_sites);
        for (index, clause) in function.ensures.iter().enumerate() {
            clauses.push(ClauseReport {
                function: function.name.clone(),
                symbol: function.symbol.clone(),
                span: clause.span,
                kind: ClauseKind::Ensures,
                text: clause.text.clone(),
                verdict: analysis.ensures[index],
                provenance: analysis.provenance[index].clone(),
            });
        }
    }
    Report { clauses }
}

struct FunctionAnalysis {
    ensures: Vec<Verdict>,
    provenance: Vec<ClauseProvenance>,
    /// Known `mut ref` parameter effects for summary instantiation (D148).
    mut_effects: BTreeMap<u32, MutRefEffect>,
    /// Exact modeled return-expression template over callee parameters (D167).
    result_template: Option<Sym>,
    /// Branching return cases with parameter-only path conditions (D233).
    return_cases: Vec<ReturnCase>,
    /// Opaque string-content equality predicates created while analyzing the
    /// function, keyed by predicate variable id (D237).
    opaque_predicates: BTreeMap<LinVar, (StrOrigin, StrOrigin)>,
    /// Deterministic enum payload symbols created while analyzing matches,
    /// keyed by `(discriminant, variant, field index)` (D239).
    enum_payloads: BTreeMap<(Lin, u32, usize), Option<Sym>>,
}

/// Variable ids in `Lin` are 64-bit so modeled length symbols can live in a
/// tagged namespace where the solver enforces `0 <= x` (D068).
type LinVar = u64;
/// High bit marking a variable id as a modeled list/string length.
const LENGTH_VAR_TAG: LinVar = 1 << 63;
/// Tag for opaque content-equality predicate variables (D082).
const OPAQUE_VAR_TAG: LinVar = 1 << 62;
/// Tag for unified deterministic path symbol ids (D075).
const PATH_VAR_TAG: LinVar = 1 << 61;
const PATH_PAYLOAD_MASK: LinVar = PATH_VAR_TAG - 1;
/// Path payload: `[offset:22][step-count:3][4 x step:9]` (bits 0..60).
const PATH_OFFSET_LIMIT: u32 = 1 << 22;
const PATH_OFFSET_MASK: LinVar = PATH_OFFSET_LIMIT as LinVar - 1;
const PATH_INDEX_LIMIT: u32 = 256;
const PATH_MAX_STEPS: usize = 4;
const PATH_STEP_COUNT_SHIFT: u32 = 22;
const PATH_STEP_COUNT_MASK: LinVar = 0b111;
const PATH_STEP_SHIFT: u32 = 25;
const PATH_STEP_BITS: u32 = 9;
const PATH_STEP_INDEX_MASK: u32 = 0xFF;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PathStep {
    Field(u32),
    Index(u32),
}

fn path_id(offset: u32, steps: &[PathStep]) -> Option<LinVar> {
    if offset >= PATH_OFFSET_LIMIT || steps.len() > PATH_MAX_STEPS {
        return None;
    }
    let mut payload = offset as LinVar | ((steps.len() as LinVar) << PATH_STEP_COUNT_SHIFT);
    for (slot, step) in steps.iter().enumerate() {
        let (kind, index) = match step {
            PathStep::Field(index) => (0u32, *index),
            PathStep::Index(index) => (1u32, *index),
        };
        if index >= PATH_INDEX_LIMIT {
            return None;
        }
        let code = (kind << 8) | index;
        let shift = PATH_STEP_SHIFT + PATH_STEP_BITS * slot as u32;
        payload |= (code as LinVar) << shift;
    }
    Some(PATH_VAR_TAG | payload)
}

fn decode_path(id: LinVar) -> Option<(u32, Vec<PathStep>)> {
    if id & LENGTH_VAR_TAG != 0 || id & PATH_VAR_TAG == 0 {
        return None;
    }
    if id & !(PATH_VAR_TAG | PATH_PAYLOAD_MASK) != 0 {
        return None;
    }
    let payload = id & PATH_PAYLOAD_MASK;
    let count = ((payload >> PATH_STEP_COUNT_SHIFT) & PATH_STEP_COUNT_MASK) as usize;
    if count > PATH_MAX_STEPS {
        return None;
    }
    let offset = (payload & PATH_OFFSET_MASK) as u32;
    if offset >= PATH_OFFSET_LIMIT {
        return None;
    }
    let mut steps = Vec::with_capacity(count);
    for slot in 0..count {
        let shift = PATH_STEP_SHIFT + PATH_STEP_BITS * slot as u32;
        let code = ((payload >> shift) & ((1 << PATH_STEP_BITS) - 1)) as u32;
        let index = code & PATH_STEP_INDEX_MASK;
        if index >= PATH_INDEX_LIMIT {
            return None;
        }
        match code >> 8 {
            0 => steps.push(PathStep::Field(index)),
            1 => steps.push(PathStep::Index(index)),
            _ => return None,
        }
    }
    Some((offset, steps))
}

fn path_append(id: LinVar, step: PathStep) -> Option<LinVar> {
    let (offset, mut steps) = decode_path(id)?;
    if steps.len() >= PATH_MAX_STEPS {
        return None;
    }
    steps.push(step);
    path_id(offset, &steps)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Lin {
    coeffs: BTreeMap<LinVar, i128>,
    constant: i128,
}

impl Lin {
    fn constant(value: i128) -> Self {
        Self {
            coeffs: BTreeMap::new(),
            constant: value,
        }
    }

    fn var(id: impl Into<LinVar>) -> Self {
        Self::var_id(id.into())
    }

    fn length_var(id: impl Into<LinVar>) -> Self {
        Self::var_id(LENGTH_VAR_TAG | id.into())
    }

    fn var_id(id: LinVar) -> Self {
        let mut coeffs = BTreeMap::new();
        coeffs.insert(id, 1);
        Self {
            coeffs,
            constant: 0,
        }
    }

    fn neg(&self) -> Option<Self> {
        let mut coeffs = BTreeMap::new();
        for (&id, &coef) in &self.coeffs {
            coeffs.insert(id, coef.checked_neg()?);
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_neg()?,
        })
    }

    fn add(&self, other: &Lin) -> Option<Self> {
        let mut coeffs = self.coeffs.clone();
        for (&id, &coef) in &other.coeffs {
            let entry = coeffs.entry(id).or_insert(0);
            *entry = entry.checked_add(coef)?;
            if *entry == 0 {
                coeffs.remove(&id);
            }
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_add(other.constant)?,
        })
    }

    fn sub(&self, other: &Lin) -> Option<Self> {
        self.add(&other.neg()?)
    }

    fn add_const(&self, value: i128) -> Option<Self> {
        Some(Self {
            coeffs: self.coeffs.clone(),
            constant: self.constant.checked_add(value)?,
        })
    }

    fn scale(&self, factor: i128) -> Option<Self> {
        if factor == 0 {
            return Some(Self::constant(0));
        }
        let mut coeffs = BTreeMap::new();
        for (&id, &coef) in &self.coeffs {
            coeffs.insert(id, coef.checked_mul(factor)?);
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_mul(factor)?,
        })
    }

    fn constant_value(&self) -> Option<i128> {
        if self.coeffs.is_empty() {
            Some(self.constant)
        } else {
            None
        }
    }

    fn substitute_lin_var(&self, var: LinVar, replacement: &Lin) -> Option<Self> {
        let mut out = self.clone();
        if let Some(coef) = out.coeffs.remove(&var) {
            let scaled = replacement.scale(coef)?;
            out = out.add(&scaled)?;
        }
        Some(out)
    }

    fn div_exact(&self, divisor: i128) -> Option<Self> {
        if divisor == 0 {
            return None;
        }
        let mut coeffs = BTreeMap::new();
        for (&id, &coef) in &self.coeffs {
            if coef.checked_rem(divisor)? != 0 {
                return None;
            }
            coeffs.insert(id, coef.checked_div(divisor)?);
        }
        if self.constant.checked_rem(divisor)? != 0 {
            return None;
        }
        Some(Self {
            coeffs,
            constant: self.constant.checked_div(divisor)?,
        })
    }
}

/// Primitive normalized linear factor used as a canonical monomial key
/// (D222): coefficients in deterministic `BTreeMap` order plus constant.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct LinFactor {
    coeffs: Vec<(LinVar, i128)>,
    constant: i128,
}

fn gcd_i128(mut a: i128, mut b: i128) -> Option<i128> {
    a = a.checked_abs()?;
    b = b.checked_abs()?;
    while b != 0 {
        let rem = a % b;
        a = b;
        b = rem;
    }
    Some(a)
}

/// Extract a primitive factor and scalar scale from a non-constant linear
/// expression (D222): divide all coefficients and the constant by their gcd and
/// normalize the first nonzero coefficient positive.
fn normalize_lin_factor(lin: &Lin) -> Option<(i128, LinFactor)> {
    if lin.coeffs.is_empty() {
        return None;
    }
    let mut gcd = 0i128;
    for &coef in lin.coeffs.values() {
        if coef != 0 {
            gcd = gcd_i128(gcd, coef)?;
        }
    }
    if lin.constant != 0 {
        gcd = gcd_i128(gcd, lin.constant)?;
    }
    if gcd == 0 {
        return None;
    }
    let first_negative = lin
        .coeffs
        .values()
        .find(|&&coef| coef != 0)
        .is_some_and(|&coef| coef < 0);
    let sign = if first_negative { -1i128 } else { 1i128 };
    let scale = sign.checked_mul(gcd)?;
    let mut coeffs = Vec::with_capacity(lin.coeffs.len());
    for (&var, &coef) in &lin.coeffs {
        let divided = coef.checked_div(gcd)?;
        let normalized = sign.checked_mul(divided)?;
        if normalized != 0 {
            coeffs.push((var, normalized));
        }
    }
    let constant = sign.checked_mul(lin.constant.checked_div(gcd)?)?;
    Some((scale, LinFactor { coeffs, constant }))
}

fn decompose_lin_factor(lin: &Lin, fresh: &Fresh) -> Option<(i128, Vec<LinFactor>)> {
    if lin.constant == 0
        && lin.coeffs.len() == 1
        && let Some((&var, &coef)) = lin.coeffs.iter().next()
        && let Some(factors) = fresh.product_terms.get(&var)
    {
        return Some((coef, factors.clone()));
    }
    let (scale, factor) = normalize_lin_factor(lin)?;
    Some((scale, vec![factor]))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BF {
    Const(bool),
    Var(LinVar),
    Le(Lin),
    And(Vec<BF>),
    Or(Vec<BF>),
    Not(Box<BF>),
}

fn bf_not(value: BF) -> BF {
    match value {
        BF::Const(flag) => BF::Const(!flag),
        BF::Not(inner) => *inner,
        other => BF::Not(Box::new(other)),
    }
}

fn bf_and(values: Vec<BF>) -> BF {
    let mut flat = Vec::new();
    for value in values {
        match value {
            BF::Const(true) => {}
            BF::Const(false) => return BF::Const(false),
            BF::And(inner) => flat.extend(inner),
            other => flat.push(other),
        }
    }
    if flat.is_empty() {
        BF::Const(true)
    } else if flat.len() == 1 {
        flat.pop().expect("single element")
    } else {
        BF::And(flat)
    }
}

fn bf_or(values: Vec<BF>) -> BF {
    let mut flat = Vec::new();
    for value in values {
        match value {
            BF::Const(false) => {}
            BF::Const(true) => return BF::Const(true),
            BF::Or(inner) => flat.extend(inner),
            other => flat.push(other),
        }
    }
    if flat.is_empty() {
        BF::Const(false)
    } else if flat.len() == 1 {
        flat.pop().expect("single element")
    } else {
        BF::Or(flat)
    }
}

fn bf_le(lin: Lin) -> BF {
    if let Some(value) = lin.constant_value() {
        BF::Const(value <= 0)
    } else {
        BF::Le(lin)
    }
}

fn bf_substitute_lin(value: &BF, var: LinVar, replacement: &Lin) -> Option<BF> {
    Some(match value {
        BF::Const(_) | BF::Var(_) => value.clone(),
        BF::Le(lin) => bf_le(lin.substitute_lin_var(var, replacement)?),
        BF::And(values) => bf_and(
            values
                .iter()
                .map(|item| bf_substitute_lin(item, var, replacement))
                .collect::<Option<Vec<_>>>()?,
        ),
        BF::Or(values) => bf_or(
            values
                .iter()
                .map(|item| bf_substitute_lin(item, var, replacement))
                .collect::<Option<Vec<_>>>()?,
        ),
        BF::Not(inner) => bf_not(bf_substitute_lin(inner, var, replacement)?),
    })
}

/// Symbolic variable ids for list lengths of parameters use ids in this range
/// so they never collide with HIR `LocalId`s (which start at 0) or havoc/fresh
/// ids (which start at `0x4000_0000`).
const LIST_LEN_BASE: u32 = 0x3000_0000;
/// Symbolic discriminant ids for unknown-variant enum parameters (D054).
const ENUM_DISC_BASE: u32 = 0x2000_0000;
/// Symbolic byte-length ids for string parameters (D060).
const STR_LEN_BASE: u32 = 0x2800_0000;
const LIST_PARAM_MAX: u32 = 512;
const LIST_INDEX_MAX: u32 = 4096;
/// Struct parameter path offsets start after list-parameter base ranges so
/// deterministic struct field paths never collide with list element paths
/// (D160).
const STRUCT_PARAM_BASE: u32 = 512;
const STRUCT_PARAM_MAX: u32 = 256;
/// Havocked lists use deterministic path bases after the struct-parameter
/// range so constant-index element reads/writes survive loop and call-effect
/// havoc while sharing the finite D075 path offset namespace (D169).
const HAVOC_LIST_BASE: u32 = STRUCT_PARAM_BASE + STRUCT_PARAM_MAX;
const HAVOC_LIST_MAX: u32 = 256;

#[derive(Clone, Debug, PartialEq)]
enum FieldShape {
    Leaf(Ty),
    List(Box<FieldShape>),
    Struct(Vec<FieldShape>),
}

#[derive(Clone, Debug)]
struct ListVal {
    /// Modeled list length.
    len: Lin,
    /// Modeled element symbols for pure list literals; `None` when element
    /// contents are unknown (parameters, havoc, out-of-fragment literals).
    items: Option<Vec<Option<Sym>>>,
    /// Recursive element shape for parameter-backed lists (D061/D075);
    /// unsupported or too-deep shapes leave this `None`.
    elem_shape: Option<FieldShape>,
    /// Constant-index override values stored into parameter-backed lists
    /// (D063); other indices keep their deterministic default symbols.
    writes: BTreeMap<usize, Sym>,
    /// Exact symbolic-index element overrides (D142); only active while there
    /// is no unresolved alias with another write.
    symbolic_writes: BTreeMap<Lin, Sym>,
    /// Set once a write was modeled in a way that could alias another write;
    /// symbolic reads then fall back to a fresh arbitrary tainted element and
    /// constant-index reads/writes leave the fragment.
    symbolic_havoc: bool,
    /// Initial arbitrary element template per symbolically written key, used
    /// to pair caller element identity on summary transfer (D192). Not part of
    /// value equality.
    symbolic_initial: BTreeMap<Lin, Sym>,
    /// True once a conflicting symbolic or constant key write was modeled
    /// with conditional partitions (D398). Partition facts live in proof
    /// bounds, so function summaries reject partitioned lists rather than
    /// dropping those facts across a call.
    symbolic_partitioned: bool,
}

impl PartialEq for ListVal {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len
            && self.items == other.items
            && self.elem_shape == other.elem_shape
            && self.writes == other.writes
            && self.symbolic_writes == other.symbolic_writes
            && self.symbolic_havoc == other.symbolic_havoc
            && self.symbolic_partitioned == other.symbolic_partitioned
    }
}

#[derive(Clone, Debug, PartialEq)]
struct StructVal {
    /// Modeled fields; `None` entries are out-of-fragment field values.
    fields: Vec<Option<Sym>>,
}

#[derive(Clone, Debug, PartialEq)]
struct EnumVal {
    /// Known variant index for enum literals; `None` when the variant is
    /// arbitrary (parameter or fresh havoc symbol).
    variant: Option<u32>,
    /// Symbolic discriminant for an unknown variant, constrained per match
    /// arm.
    disc: Option<Lin>,
    /// Modeled payload fields when the variant is known; `None` entries are
    /// out-of-fragment field values.
    fields: Vec<Option<Sym>>,
}

#[derive(Clone, Debug, PartialEq)]
enum Sym {
    Int(Lin),
    Bool(BF),
    /// List length plus optional modeled literal elements (D052/D057).
    List(ListVal),
    /// Enum/Option/Result discriminant and (for known variants) payloads
    /// (D054).
    Enum(EnumVal),
    /// Struct field symbols (D055).
    Struct(StructVal),
    /// String byte length plus optional literal contents for bounded
    /// equality reasoning (D060/D062).
    Str(StrVal),
    /// Fixed-lane vector payload modeled from literal elements (D253).
    Vector(VectorVal),
}

#[derive(Clone, Debug, PartialEq)]
struct VectorVal {
    items: Vec<Option<Sym>>,
}

/// Longest concatenated literal content retained for string equality.
const STR_CONTENT_CAP: usize = 256;

#[derive(Clone, Debug, PartialEq)]
struct StrVal {
    len: Lin,
    content: Option<String>,
    /// Structural content origin for unknown-content strings (D080). Two
    /// values with the same origin denote the same byte contents even when
    /// the exact bytes are unknown; different origins do not imply
    /// inequality.
    origin: Option<StrOrigin>,
}

/// Structural identity of a modeled string's byte contents (D080).
/// Concatenations are normalized into a flat component sequence with empty
/// literals dropped and adjacent literals merged, so associativity and
/// literal regrouping preserve the origin (D081).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum StrOrigin {
    /// Unique origin for an independently created unknown-content string
    /// (parameter, fresh symbol, or deterministic field/element leaf).
    Atom(u64),
    /// Known literal bytes used as one concatenation segment.
    Lit(String),
    /// Flattened concatenation of operand origins.
    Concat(Vec<StrOrigin>),
}

fn str_origin(value: &StrVal) -> Option<StrOrigin> {
    match &value.content {
        Some(content) => Some(StrOrigin::Lit(content.clone())),
        None => value.origin.clone(),
    }
}

fn push_str_origin(parts: &mut Vec<StrOrigin>, origin: StrOrigin) {
    match origin {
        StrOrigin::Lit(text) => {
            if text.is_empty() {
                return;
            }
            if let Some(StrOrigin::Lit(previous)) = parts.last_mut() {
                previous.push_str(&text);
            } else {
                parts.push(StrOrigin::Lit(text));
            }
        }
        StrOrigin::Concat(inner) => {
            for item in inner {
                push_str_origin(parts, item);
            }
        }
        other => parts.push(other),
    }
}

fn canonical_str_pair(left: &StrOrigin, right: &StrOrigin) -> (StrOrigin, StrOrigin) {
    if left <= right {
        (left.clone(), right.clone())
    } else {
        (right.clone(), left.clone())
    }
}

fn str_origin_pieces(origin: &StrOrigin) -> Vec<StrOrigin> {
    let mut parts = Vec::new();
    push_str_origin(&mut parts, origin.clone());
    parts
}

fn origin_from_pieces(parts: &[StrOrigin]) -> StrOrigin {
    match parts.len() {
        0 => StrOrigin::Lit(String::new()),
        1 => parts[0].clone(),
        _ => StrOrigin::Concat(parts.to_vec()),
    }
}

fn common_prefix_chars(a: &str, b: &str) -> usize {
    a.chars().zip(b.chars()).take_while(|(x, y)| x == y).count()
}

fn common_suffix_chars(a: &str, b: &str) -> usize {
    a.chars()
        .rev()
        .zip(b.chars().rev())
        .take_while(|(x, y)| x == y)
        .count()
}

/// Canonicalize an origin pair for equality by canceling matching literal
/// prefix/suffix characters and matching non-literal origin pieces from both
/// sides (D088/D090). For strings, `P + C == Q + C` and `C + P == C + Q`
/// hold exactly when `P == Q` (including when `C` is an unknown-content
/// origin shared by both sides), so the pair predicate can be interned for
/// the stripped core pair directly.
fn str_cancel_pair(left: &StrOrigin, right: &StrOrigin) -> (StrOrigin, StrOrigin) {
    let mut left_parts = str_origin_pieces(left);
    let mut right_parts = str_origin_pieces(right);
    loop {
        let mut changed = false;
        if let (Some(StrOrigin::Lit(l)), Some(StrOrigin::Lit(r))) =
            (left_parts.last().cloned(), right_parts.last().cloned())
        {
            let common = common_suffix_chars(&l, &r);
            if common > 0 {
                let l_len = l.chars().count();
                let r_len = r.chars().count();
                let new_l: String = l.chars().take(l_len - common).collect();
                let new_r: String = r.chars().take(r_len - common).collect();
                if new_l.is_empty() {
                    left_parts.pop();
                } else if let Some(last) = left_parts.last_mut() {
                    *last = StrOrigin::Lit(new_l);
                }
                if new_r.is_empty() {
                    right_parts.pop();
                } else if let Some(last) = right_parts.last_mut() {
                    *last = StrOrigin::Lit(new_r);
                }
                changed = true;
            }
        }
        if let (Some(l), Some(r)) = (left_parts.last(), right_parts.last())
            && l == r
            && matches!(l, StrOrigin::Atom(_))
        {
            left_parts.pop();
            right_parts.pop();
            changed = true;
        }
        if let (Some(StrOrigin::Lit(l)), Some(StrOrigin::Lit(r))) =
            (left_parts.first().cloned(), right_parts.first().cloned())
        {
            let common = common_prefix_chars(&l, &r);
            if common > 0 {
                let new_l: String = l.chars().skip(common).collect();
                let new_r: String = r.chars().skip(common).collect();
                if new_l.is_empty() {
                    left_parts.remove(0);
                } else if let Some(first) = left_parts.first_mut() {
                    *first = StrOrigin::Lit(new_l);
                }
                if new_r.is_empty() {
                    right_parts.remove(0);
                } else if let Some(first) = right_parts.first_mut() {
                    *first = StrOrigin::Lit(new_r);
                }
                changed = true;
            }
        }
        if let (Some(l), Some(r)) = (left_parts.first(), right_parts.first())
            && l == r
            && matches!(l, StrOrigin::Atom(_))
        {
            left_parts.remove(0);
            right_parts.remove(0);
            changed = true;
        }
        if !changed {
            break;
        }
    }
    (
        origin_from_pieces(&left_parts),
        origin_from_pieces(&right_parts),
    )
}

/// First character fixed by an origin's leading literal segment, if any.
fn str_origin_first_char(origin: &StrOrigin) -> Option<char> {
    let pieces = str_origin_pieces(origin);
    match pieces.first()? {
        StrOrigin::Lit(text) => text.chars().next(),
        _ => None,
    }
}

/// Last character fixed by an origin's trailing literal segment, if any.
fn str_origin_last_char(origin: &StrOrigin) -> Option<char> {
    let pieces = str_origin_pieces(origin);
    match pieces.last()? {
        StrOrigin::Lit(text) => text.chars().next_back(),
        _ => None,
    }
}

/// True when two normalized origins can never denote equal byte contents
/// because their fixed leading or trailing literal characters disagree.
fn str_origins_conflict(left: &StrOrigin, right: &StrOrigin) -> bool {
    let first_conflict = match (str_origin_first_char(left), str_origin_first_char(right)) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    };
    if first_conflict {
        return true;
    }
    match (str_origin_last_char(left), str_origin_last_char(right)) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    }
}

fn combine_str_origins(a: StrVal, b: StrVal) -> Option<StrOrigin> {
    let left = str_origin(&a)?;
    let right = str_origin(&b)?;
    let mut parts = Vec::new();
    push_str_origin(&mut parts, left);
    push_str_origin(&mut parts, right);
    match parts.len() {
        0 => None,
        1 => parts.pop(),
        _ => Some(StrOrigin::Concat(parts)),
    }
}

fn str_concat(a: StrVal, b: StrVal) -> Option<StrVal> {
    let len = a.len.add(&b.len)?;
    let content = match (&a.content, &b.content) {
        (Some(left), Some(right)) if left.len().saturating_add(right.len()) <= STR_CONTENT_CAP => {
            Some(left.clone() + right)
        }
        _ => None,
    };
    let origin = if content.is_some() {
        None
    } else {
        combine_str_origins(a, b)
    };
    Some(StrVal {
        len,
        content,
        origin,
    })
}

fn list_index_bound(list: &ListVal, index: usize, bounds: &mut Vec<BF>) -> Option<()> {
    let next = i128::try_from(index).ok()?.checked_add(1)?;
    let bound = Lin::constant(next).sub(&list.len)?;
    bounds.push(bf_le(bound));
    Some(())
}

/// Maximum number of distinct string content origins enrolled in the
/// equality-congruence axiom closure (D086). Origins beyond the cap still get
/// interned opaque pair predicates, but no transitive axioms are generated
/// for them, which is sound but leaves those obligations `unknown`.
const MAX_STR_ORIGINS: usize = 12;

/// Maximum number of distinct concatenation origins tracked for targeted
/// concat transitivity and all-concat transitivity axioms (D093). Origins
/// beyond the cap still get interned pair predicates and congruence, but
/// transitivity involving them is not emitted, which is sound but leaves
/// those obligations `unknown`.
const MAX_CONCAT_ORIGINS: usize = 12;

/// Fresh symbolic id allocator plus deterministic opaque string-content
/// predicates keyed by canonical origin pairs (D082/D083), the global
/// equality-congruence axioms over enrolled atomic/literal origins (D086),
/// the concatenation-congruence axioms for compared origin pairs, and the
/// targeted transitivity axioms over tracked concatenation origins
/// (D092/D093).
fn collect_lin_vars(lin: &Lin, out: &mut BTreeSet<LinVar>) {
    for &id in lin.coeffs.keys() {
        out.insert(id);
    }
}

fn collect_bf_vars(bf: &BF, out: &mut BTreeSet<LinVar>) {
    match bf {
        BF::Const(_) => {}
        BF::Var(id) => {
            out.insert(*id);
        }
        BF::Le(lin) => collect_lin_vars(lin, out),
        BF::And(values) | BF::Or(values) => {
            for value in values {
                collect_bf_vars(value, out);
            }
        }
        BF::Not(inner) => collect_bf_vars(inner, out),
    }
}

fn collect_sym_vars(sym: &Sym, out: &mut BTreeSet<LinVar>) {
    match sym {
        Sym::Int(lin) => collect_lin_vars(lin, out),
        Sym::Bool(bf) => collect_bf_vars(bf, out),
        Sym::Str(value) => collect_lin_vars(&value.len, out),
        Sym::List(list) => {
            collect_lin_vars(&list.len, out);
            if let Some(items) = &list.items {
                for item in items.iter().flatten() {
                    collect_sym_vars(item, out);
                }
            }
            for sym in list.writes.values() {
                collect_sym_vars(sym, out);
            }
            for (key, sym) in &list.symbolic_writes {
                collect_lin_vars(key, out);
                collect_sym_vars(sym, out);
            }
        }
        Sym::Struct(container) => {
            for field in container.fields.iter().flatten() {
                collect_sym_vars(field, out);
            }
        }
        Sym::Enum(value) => {
            if let Some(disc) = &value.disc {
                collect_lin_vars(disc, out);
            }
            for field in value.fields.iter().flatten() {
                collect_sym_vars(field, out);
            }
        }
        Sym::Vector(value) => {
            for item in value.items.iter().flatten() {
                collect_sym_vars(item, out);
            }
        }
    }
}

/// Collect only Boolean-variable occurrences (`BF::Var`) so path
/// substitution can target `bool_sub` instead of scalar `int_sub` (D162).
/// True when a modeled value contains a list with conditional partition
/// facts (D398). Those facts live only in proof bounds, so templates carrying
/// such a list must not be exported as function summaries.
fn sym_contains_partitioned_list(sym: &Sym) -> bool {
    match sym {
        Sym::List(list) => {
            list.symbolic_partitioned
                || list
                    .items
                    .as_ref()
                    .is_some_and(|items| items.iter().flatten().any(sym_contains_partitioned_list))
                || list.writes.values().any(sym_contains_partitioned_list)
                || list
                    .symbolic_writes
                    .values()
                    .any(sym_contains_partitioned_list)
        }
        Sym::Struct(container) => container
            .fields
            .iter()
            .flatten()
            .any(sym_contains_partitioned_list),
        Sym::Enum(value) => value
            .fields
            .iter()
            .flatten()
            .any(sym_contains_partitioned_list),
        Sym::Vector(value) => value
            .items
            .iter()
            .flatten()
            .any(sym_contains_partitioned_list),
        Sym::Int(_) | Sym::Bool(_) | Sym::Str(_) => false,
    }
}

fn collect_sym_bool_vars(sym: &Sym, out: &mut BTreeSet<LinVar>) {
    match sym {
        Sym::Bool(bf) => collect_bf_bool_vars(bf, out),
        Sym::Int(_) => {}
        Sym::Str(value) => {
            let _ = value;
        }
        Sym::List(list) => {
            if let Some(items) = &list.items {
                for item in items.iter().flatten() {
                    collect_sym_bool_vars(item, out);
                }
            }
            for value in list.writes.values() {
                collect_sym_bool_vars(value, out);
            }
            for value in list.symbolic_writes.values() {
                collect_sym_bool_vars(value, out);
            }
        }
        Sym::Struct(container) => {
            for field in container.fields.iter().flatten() {
                collect_sym_bool_vars(field, out);
            }
        }
        Sym::Enum(value) => {
            for field in value.fields.iter().flatten() {
                collect_sym_bool_vars(field, out);
            }
        }
        Sym::Vector(value) => {
            for item in value.items.iter().flatten() {
                collect_sym_bool_vars(item, out);
            }
        }
    }
}

fn collect_bf_bool_vars(bf: &BF, out: &mut BTreeSet<LinVar>) {
    match bf {
        BF::Const(_) | BF::Le(_) => {}
        BF::Var(id) => {
            out.insert(*id);
        }
        BF::And(values) | BF::Or(values) => {
            for value in values {
                collect_bf_bool_vars(value, out);
            }
        }
        BF::Not(inner) => collect_bf_bool_vars(inner, out),
    }
}

/// Caller-visible effect of a summarized `mut ref` parameter (D148).
#[derive(Clone, Debug, PartialEq)]
enum MutRefEffect {
    /// The parameter's final symbolic value equals its initial value, so the
    /// caller's variable is unchanged.
    Preserved,
    /// The parameter's final symbolic value is a template expressed in callee
    /// parameter locals and initial scalar field symbols; calls substitute
    /// caller arguments/fields and update the referenced caller local
    /// (D148/D150).
    Template { template: Sym, initial: Sym },
    /// Branching final parameter values guarded by parameter-only path
    /// conditions (D234).
    Cases {
        initial: Sym,
        cases: Vec<MutRefCase>,
    },
}

#[derive(Clone, Debug, PartialEq)]
struct MutRefCase {
    /// Callee execution path condition over marshallable parameters.
    condition: BF,
    /// Final parameter value template over callee parameters and initial
    /// scalar leaves of the parameter.
    template: Sym,
}

#[derive(Clone, Debug, PartialEq)]
struct ReturnCase {
    /// Callee path condition expressed only over marshallable callee parameter
    /// variables (D233).
    condition: BF,
    /// Return expression template over callee parameters (D167-style).
    template: Sym,
}

#[derive(Clone, Debug, PartialEq)]
struct FunctionSummary {
    /// Callee parameter local ids in declaration order.
    params: Vec<u32>,
    /// Hidden `result` local id, when present.
    result_local: Option<u32>,
    /// Shape used to create an arbitrary result symbol at call sites; `None`
    /// for `None`-returning functions, which can still summarize statement
    /// calls (D144).
    ret_shape: Option<FieldShape>,
    /// Exact modeled return-expression template over callee parameters when
    /// every return path produces the same instantiable value (D167).
    ret_template: Option<Sym>,
    /// Branching return cases with parameter-only path conditions (D233).
    ret_cases: Vec<ReturnCase>,
    /// Opaque string-content equality predicates referenced by summary
    /// conditions, keyed by predicate variable id (D237).
    opaque_predicates: BTreeMap<LinVar, (StrOrigin, StrOrigin)>,
    /// Deterministic enum payload symbols referenced by summary conditions or
    /// templates, keyed by `(discriminant, variant, field index)` (D239).
    enum_payloads: BTreeMap<(Lin, u32, usize), Option<Sym>>,
    /// Callee `requires` clause expressions, assumed at call sites on
    /// non-trapping paths (D146).
    requires: Vec<Expr>,
    /// Proved `ensures` clause expressions (exposed as assumptions at call
    /// sites, D143).
    ensures: Vec<Expr>,
    /// Callee `mut ref` parameter local ids (D148).
    mut_ref_params: Vec<u32>,
    /// Known per-parameter effects for `mut ref` parameters; a missing entry
    /// means the effect is unknown and summary calls with that parameter stay
    /// out of fragment (D148).
    mut_effects: BTreeMap<u32, MutRefEffect>,
}

struct Fresh {
    next: u32,
    opaque: BTreeMap<(StrOrigin, StrOrigin), LinVar>,
    origins: Vec<StrOrigin>,
    concat_origins: Vec<StrOrigin>,
    congruence: BTreeSet<(StrOrigin, StrOrigin)>,
    concat_transitivity: BTreeSet<(StrOrigin, StrOrigin, StrOrigin)>,
    axioms: Vec<BF>,
    origin_cap_hit: bool,
    concat_cap_hit: bool,
    /// Deterministic arbitrary element symbols for symbolic list-index reads,
    /// keyed by list identity and symbolic index expression (D141).
    symbolic_elems: BTreeMap<(LinVar, Lin), Sym>,
    /// Deterministic arbitrary element symbols for constant-index reads on
    /// freshly modeled nested lists, keyed by list length variable and index
    /// (D187).
    fresh_shape_elems: BTreeMap<(LinVar, usize), Sym>,
    /// Variable ids belonging to those arbitrary element abstractions. A
    /// counterexample depending on them is conservatively `unknown`.
    symbolic_vars: BTreeSet<LinVar>,
    /// Contract summaries of callable functions (D143/D146).
    summaries: BTreeMap<u32, FunctionSummary>,
    /// Deterministic arbitrary payload symbols for unknown-variant matches,
    /// keyed by `(discriminant, variant, field index)` so repeated matches on
    /// the same enum value reuse payload symbols (D145).
    enum_payloads: BTreeMap<(Lin, u32, usize), Option<Sym>>,
    /// Next unused path base for havocked lists (D169).
    havoc_list_next: u32,
    /// Path-base offsets of lists whose contents are tainted by an
    /// abstraction or unknown call effect; element reads under these bases
    /// taint their deterministic symbols (D168/D169).
    tainted_list_offsets: BTreeSet<u32>,
    /// Positions of `mut ref` parameters per function id, used to conservatively
    /// havoc caller locals mutated by calls in loop bodies/conditions (D172).
    mut_ref_sites: BTreeMap<u32, Vec<usize>>,
    /// Canonical multiplicative monomial -> deterministic product variable
    /// (D222). Products are keyed by sorted primitive linear factors after
    /// extracting constant scales, so commutative/associative/negated forms
    /// share one variable while unknown-sign products stay tainted.
    nonlinear_products: BTreeMap<Vec<LinFactor>, LinVar>,
    /// Product variable id -> its canonical factor list (D222).
    product_terms: BTreeMap<LinVar, Vec<LinFactor>>,
    /// Shared quotient/remainder variable pairs for exact variable-divisor
    /// division/remainder relations, keyed by dividend and divisor linear
    /// forms (D223).
    divmod_pairs: BTreeMap<(Lin, Lin), (LinVar, LinVar)>,
}

impl Fresh {
    fn new(next: u32) -> Self {
        Self {
            next,
            opaque: BTreeMap::new(),
            mut_ref_sites: BTreeMap::new(),
            origins: Vec::new(),
            concat_origins: Vec::new(),
            congruence: BTreeSet::new(),
            concat_transitivity: BTreeSet::new(),
            axioms: Vec::new(),
            origin_cap_hit: false,
            concat_cap_hit: false,
            symbolic_elems: BTreeMap::new(),
            fresh_shape_elems: BTreeMap::new(),
            symbolic_vars: BTreeSet::new(),
            summaries: BTreeMap::new(),
            enum_payloads: BTreeMap::new(),
            havoc_list_next: 0,
            tainted_list_offsets: BTreeSet::new(),
            nonlinear_products: BTreeMap::new(),
            product_terms: BTreeMap::new(),
            divmod_pairs: BTreeMap::new(),
        }
    }

    fn with_summaries(
        next: u32,
        summaries: BTreeMap<u32, FunctionSummary>,
        mut_ref_sites: BTreeMap<u32, Vec<usize>>,
    ) -> Self {
        let mut fresh = Self::new(next);
        fresh.summaries = summaries;
        fresh.mut_ref_sites = mut_ref_sites;
        fresh
    }

    fn unknown_causes(&self) -> Vec<UnknownCause> {
        if self.origin_cap_hit || self.concat_cap_hit {
            vec![UnknownCause::StringOriginBudget]
        } else {
            Vec::new()
        }
    }

    fn next_id(&mut self) -> LinVar {
        let id = self.next;
        self.next = self.next.wrapping_add(1);
        id as LinVar
    }

    fn fresh_for_shape(&mut self, shape: &FieldShape) -> Option<Sym> {
        match shape {
            FieldShape::Leaf(ty) => leaf_symbol(ty, self.next_id()),
            FieldShape::List(inner) => Some(Sym::List(ListVal {
                len: Lin::length_var(self.next_id()),
                items: None,
                elem_shape: Some((**inner).clone()),
                writes: BTreeMap::new(),
                symbolic_writes: BTreeMap::new(),
                symbolic_havoc: false,
                symbolic_initial: BTreeMap::new(),
                symbolic_partitioned: false,
            })),
            FieldShape::Struct(fields) => {
                let mut out = Vec::with_capacity(fields.len());
                for field in fields {
                    out.push(Some(self.fresh_for_shape(field)?));
                }
                Some(Sym::Struct(StructVal { fields: out }))
            }
        }
    }

    fn taint_sym(&mut self, sym: &Sym) {
        collect_sym_vars(sym, &mut self.symbolic_vars);
        collect_list_offsets(sym, &mut self.tainted_list_offsets);
    }

    fn havoc_list_len(&mut self) -> Lin {
        if self.havoc_list_next < HAVOC_LIST_MAX {
            let base = HAVOC_LIST_BASE + self.havoc_list_next;
            self.havoc_list_next += 1;
            if let Some(offset) = base.checked_mul(LIST_INDEX_MAX)
                && let Some(path) = path_id(offset, &[])
            {
                return Lin::length_var(path);
            }
        }
        Lin::length_var(self.next_id())
    }

    fn sym_tainted(&self, sym: &Sym) -> bool {
        let mut vars = BTreeSet::new();
        collect_sym_vars(sym, &mut vars);
        if !vars.is_disjoint(&self.symbolic_vars) {
            return true;
        }
        let mut offsets = BTreeSet::new();
        collect_list_offsets(sym, &mut offsets);
        !offsets.is_disjoint(&self.tainted_list_offsets)
    }

    fn read_list_element(&mut self, list: &ListVal, index: usize) -> Option<Sym> {
        let var = list_param_elem_var(&list.len, index)?;
        let sym = list_param_elem_value(list, var)?;
        if list_base_offset(&list.len)
            .is_some_and(|offset| self.tainted_list_offsets.contains(&offset))
        {
            self.taint_sym(&sym);
        }
        Some(sym)
    }

    /// Deterministic arbitrary element for a constant-index read on a
    /// freshly modeled nested list (D187). Repeated reads of the same list
    /// element share the symbol, and its abstraction variables are tainted
    /// so-dependent counterexamples stay `unknown`.
    fn read_fresh_shape_element(&mut self, list: &ListVal, index: usize) -> Option<Sym> {
        if !fresh_shape_list(&list.len) {
            return None;
        }
        let var = single_lin_var(&list.len)?;
        let key = (var, index);
        if let Some(sym) = self.fresh_shape_elems.get(&key) {
            return Some(sym.clone());
        }
        let shape = list.elem_shape.as_ref()?;
        let sym = self.fresh_for_shape(shape)?;
        self.taint_sym(&sym);
        self.fresh_shape_elems.insert(key, sym.clone());
        Some(sym)
    }

    fn fresh_like(&mut self, sym: &Sym) -> Sym {
        match sym {
            Sym::Int(_) => Sym::Int(Lin::var(self.next_id())),
            Sym::Bool(_) => Sym::Bool(BF::Var(self.next_id() as LinVar)),
            Sym::List(list) => Sym::List(ListVal {
                len: self.havoc_list_len(),
                items: None,
                elem_shape: list.elem_shape.clone(),
                writes: BTreeMap::new(),
                symbolic_writes: BTreeMap::new(),
                symbolic_havoc: false,
                symbolic_initial: BTreeMap::new(),
                symbolic_partitioned: false,
            }),
            Sym::Enum(_) => {
                let id = self.next_id();
                Sym::Enum(EnumVal {
                    variant: None,
                    disc: Some(Lin::var(id)),
                    fields: Vec::new(),
                })
            }
            Sym::Struct(value) => {
                let fields = value
                    .fields
                    .iter()
                    .map(|field| field.as_ref().map(|sym| self.fresh_like(sym)))
                    .collect();
                Sym::Struct(StructVal { fields })
            }
            Sym::Str(_) => {
                let id = self.next_id();
                Sym::Str(StrVal {
                    len: Lin::length_var(id),
                    content: None,
                    origin: Some(StrOrigin::Atom(id as u64)),
                })
            }
            Sym::Vector(value) => Sym::Vector(VectorVal {
                items: value
                    .items
                    .iter()
                    .map(|item| item.as_ref().map(|sym| self.fresh_like(sym)))
                    .collect(),
            }),
        }
    }

    /// Fresh arbitrary caller symbol with the same modeled shape as a callee
    /// template symbol (D239), used for opaque enum payload entries.
    fn fresh_for_template(&mut self, sym: &Sym) -> Option<Sym> {
        match sym {
            Sym::Int(_) => Some(Sym::Int(Lin::var(self.next_id()))),
            Sym::Bool(_) => Some(Sym::Bool(BF::Var(self.next_id() as LinVar))),
            Sym::List(list) => Some(Sym::List(ListVal {
                len: Lin::length_var(self.next_id()),
                items: None,
                elem_shape: list.elem_shape.clone(),
                writes: BTreeMap::new(),
                symbolic_writes: BTreeMap::new(),
                symbolic_havoc: false,
                symbolic_initial: BTreeMap::new(),
                symbolic_partitioned: false,
            })),
            Sym::Enum(_) => {
                let id = self.next_id();
                Some(Sym::Enum(EnumVal {
                    variant: None,
                    disc: Some(Lin::var(id)),
                    fields: Vec::new(),
                }))
            }
            Sym::Struct(value) => {
                let mut fields = Vec::with_capacity(value.fields.len());
                for field in &value.fields {
                    fields.push(Some(self.fresh_for_template(field.as_ref()?)?));
                }
                Some(Sym::Struct(StructVal { fields }))
            }
            Sym::Str(_) => {
                let id = self.next_id();
                Some(Sym::Str(StrVal {
                    len: Lin::length_var(id),
                    content: None,
                    origin: Some(StrOrigin::Atom(id as u64)),
                }))
            }
            Sym::Vector(value) => {
                let mut items = Vec::with_capacity(value.items.len());
                for item in &value.items {
                    items.push(Some(self.fresh_for_template(item.as_ref()?)?));
                }
                Some(Sym::Vector(VectorVal { items }))
            }
        }
    }

    /// Deterministic caller payload symbol for an opaque enum, shared with
    /// caller match arms through the same `(disc, variant, index)` cache key
    /// used by D145 (D239).
    fn enum_payload_like(
        &mut self,
        disc: &Lin,
        variant: u32,
        index: usize,
        template: &Sym,
    ) -> Option<Sym> {
        let key = (disc.clone(), variant, index);
        if let Some(cached) = self.enum_payloads.get(&key) {
            return cached.clone();
        }
        let sym = self.fresh_for_template(template)?;
        self.enum_payloads.insert(key, Some(sym.clone()));
        Some(sym)
    }

    /// Fresh result shape for D230 literal selection over nested list shapes.
    /// Unlike `fresh_like`, literal-backed lists keep their exact uniform
    /// length and recursively fresh item slots so conditional element equations
    /// can be attached to each slot; scalar/string/enum leaves use `fresh_like`.
    fn fresh_literal_like(&mut self, sym: &Sym) -> Option<Sym> {
        match sym {
            Sym::List(list) => {
                let items = list.items.as_ref()?;
                if items.len() > LITERAL_SYMBOLIC_READ_MAX {
                    return None;
                }
                let mut fresh_items = Vec::with_capacity(items.len());
                for item in items {
                    fresh_items.push(Some(self.fresh_literal_like(item.as_ref()?)?));
                }
                Some(Sym::List(ListVal {
                    len: Lin::constant(items.len() as i128),
                    items: Some(fresh_items),
                    elem_shape: None,
                    writes: BTreeMap::new(),
                    symbolic_writes: BTreeMap::new(),
                    symbolic_havoc: false,
                    symbolic_initial: BTreeMap::new(),
                    symbolic_partitioned: false,
                }))
            }
            Sym::Struct(value) => {
                let mut fields = Vec::with_capacity(value.fields.len());
                for field in &value.fields {
                    fields.push(Some(self.fresh_literal_like(field.as_ref()?)?));
                }
                Some(Sym::Struct(StructVal { fields }))
            }
            Sym::Vector(value) => {
                let mut items = Vec::with_capacity(value.items.len());
                for item in &value.items {
                    items.push(Some(self.fresh_literal_like(item.as_ref()?)?));
                }
                Some(Sym::Vector(VectorVal { items }))
            }
            _ => Some(self.fresh_like(sym)),
        }
    }

    /// Fresh result shape for D242 ragged literal selection over nested lists.
    /// Alternatives of compatible kinds share one fresh symbol shaped to the
    /// widest list alternative at every position: uniform list lengths keep a
    /// constant modeled length, while ragged lengths use a fresh length
    /// variable constrained per selection condition by the caller. Shared
    /// known literal string content stays exact; other leaves reuse
    /// `fresh_like`, structs recurse field-by-field, and enums stay opaque.
    fn fresh_literal_union(&mut self, alternatives: &[&Sym]) -> Option<Sym> {
        let first = *alternatives.first()?;
        match first {
            Sym::Int(_) | Sym::Bool(_) => Some(self.fresh_like(first)),
            Sym::Str(_) => {
                let mut chosen: Option<&str> = None;
                let mut homogeneous = true;
                for alternative in alternatives {
                    let Sym::Str(value) = alternative else {
                        return None;
                    };
                    let Some(content) = value.content.as_deref() else {
                        homogeneous = false;
                        break;
                    };
                    match chosen {
                        None => chosen = Some(content),
                        Some(previous) if previous == content => {}
                        Some(_) => {
                            homogeneous = false;
                            break;
                        }
                    }
                }
                if homogeneous && let Some(content) = chosen {
                    Some(Sym::Str(StrVal {
                        len: Lin::constant(content.len() as i128),
                        content: Some(content.to_string()),
                        origin: None,
                    }))
                } else {
                    Some(self.fresh_like(first))
                }
            }
            Sym::Struct(value) => {
                let mut fields = Vec::with_capacity(value.fields.len());
                for index in 0..value.fields.len() {
                    let mut nested = Vec::with_capacity(alternatives.len());
                    for alternative in alternatives {
                        let Sym::Struct(other) = alternative else {
                            return None;
                        };
                        nested.push(other.fields.get(index)?.as_ref()?);
                    }
                    fields.push(Some(self.fresh_literal_union(&nested)?));
                }
                Some(Sym::Struct(StructVal { fields }))
            }
            Sym::Enum(_) => Some(self.fresh_like(first)),
            Sym::Vector(value) => {
                let len = value.items.len();
                let mut items = Vec::with_capacity(len);
                for index in 0..len {
                    let mut nested = Vec::with_capacity(alternatives.len());
                    for alternative in alternatives {
                        let Sym::Vector(other) = alternative else {
                            return None;
                        };
                        if other.items.len() != len {
                            return None;
                        }
                        nested.push(other.items.get(index)?.as_ref()?);
                    }
                    items.push(Some(self.fresh_literal_union(&nested)?));
                }
                Some(Sym::Vector(VectorVal { items }))
            }
            Sym::List(_) => {
                let mut max_len = 0usize;
                let mut uniform = true;
                let mut first_len = None;
                for alternative in alternatives {
                    let Sym::List(list) = alternative else {
                        return None;
                    };
                    let items = list.items.as_ref()?;
                    if items.len() > LITERAL_SYMBOLIC_READ_MAX {
                        return None;
                    }
                    match first_len {
                        None => first_len = Some(items.len()),
                        Some(len) if len != items.len() => uniform = false,
                        Some(_) => {}
                    }
                    max_len = max_len.max(items.len());
                }
                let len = if uniform {
                    Lin::constant(max_len as i128)
                } else {
                    Lin::length_var(self.next_id())
                };
                let mut slots = Vec::with_capacity(max_len);
                for position in 0..max_len {
                    let mut nested = Vec::with_capacity(alternatives.len());
                    for alternative in alternatives {
                        let Sym::List(list) = alternative else {
                            return None;
                        };
                        let items = list.items.as_ref()?;
                        if let Some(Some(item)) = items.get(position) {
                            nested.push(item);
                        } else if items.len() > position {
                            return None;
                        }
                    }
                    slots.push(Some(self.fresh_literal_union(&nested)?));
                }
                Some(Sym::List(ListVal {
                    len,
                    items: Some(slots),
                    elem_shape: None,
                    writes: BTreeMap::new(),
                    symbolic_writes: BTreeMap::new(),
                    symbolic_havoc: false,
                    symbolic_initial: BTreeMap::new(),
                    symbolic_partitioned: false,
                }))
            }
        }
    }

    fn symbolic_index_depends(&self, formulas: &[&BF]) -> bool {
        if self.symbolic_vars.is_empty() {
            return false;
        }
        let mut vars = BTreeSet::new();
        for formula in formulas {
            collect_bf_vars(formula, &mut vars);
        }
        !vars.is_disjoint(&self.symbolic_vars)
    }

    fn opaque_var(&mut self, left: &StrOrigin, right: &StrOrigin) -> LinVar {
        let key = canonical_str_pair(left, right);
        if let Some(&id) = self.opaque.get(&key) {
            return id;
        }
        let id = OPAQUE_VAR_TAG | self.next_id();
        self.opaque.insert(key, id);
        id
    }

    /// Boolean equality formula for one origin pair: identical origins and
    /// equal literal contents are concrete constants, different literals are
    /// false, and any other pair is its interned opaque predicate (D083).
    fn pair_formula(&mut self, left: &StrOrigin, right: &StrOrigin) -> BF {
        if left == right {
            return BF::Const(true);
        }
        if let (StrOrigin::Lit(a), StrOrigin::Lit(b)) = (left, right) {
            return BF::Const(a == b);
        }
        BF::Var(self.opaque_var(left, right))
    }

    fn register_origin(&mut self, origin: &StrOrigin) -> bool {
        // Concatenation origins stay out of the global transitivity closure
        // so their comparisons do not multiply every atomic-origin triple
        // (D092); they are related by cancellation, concatenation congruence,
        // and targeted concat-to-atomic transitivity instead.
        if matches!(origin, StrOrigin::Concat(_)) {
            return false;
        }
        if self.origins.iter().any(|existing| existing == origin) {
            return false;
        }
        if self.origins.len() >= MAX_STR_ORIGINS {
            self.origin_cap_hit = true;
            return false;
        }
        self.origins.push(origin.clone());
        true
    }

    fn register_concat_origin(&mut self, origin: &StrOrigin) -> bool {
        if !matches!(origin, StrOrigin::Concat(_)) {
            return false;
        }
        if self
            .concat_origins
            .iter()
            .any(|existing| existing == origin)
        {
            return false;
        }
        if self.concat_origins.len() >= MAX_CONCAT_ORIGINS {
            self.concat_cap_hit = true;
            return false;
        }
        self.concat_origins.push(origin.clone());
        true
    }

    fn push_transitivity(&mut self, pij: &BF, pik: &BF, pjk: &BF) {
        let clauses = [
            (bf_and(vec![pij.clone(), pik.clone()]), pjk.clone()),
            (bf_and(vec![pij.clone(), pjk.clone()]), pik.clone()),
            (bf_and(vec![pik.clone(), pjk.clone()]), pij.clone()),
        ];
        for (premise, conclusion) in clauses {
            let clause = bf_or(vec![bf_not(premise), conclusion]);
            if !matches!(clause, BF::Const(_)) {
                self.axioms.push(clause);
            }
        }
    }

    /// Emit the concatenation-congruence implication for one compared origin
    /// pair (D092): when both cores are flattened concatenations with the same
    /// piece count, corresponding piece-content equality implies equal
    /// concatenation content. The converse is unsound because equal
    /// concatenations can split content at different boundaries, so only this
    /// forward implication is emitted, once per canonical pair.
    fn push_concat_congruence(&mut self, left: &StrOrigin, right: &StrOrigin) {
        let (StrOrigin::Concat(left_parts), StrOrigin::Concat(right_parts)) = (left, right) else {
            return;
        };
        if left_parts.len() != right_parts.len() || left_parts.len() < 2 {
            return;
        }
        let key = canonical_str_pair(left, right);
        if !self.congruence.insert(key) {
            return;
        }
        let mut premises = Vec::new();
        for (left_piece, right_piece) in left_parts.iter().zip(right_parts) {
            match self.pair_formula(left_piece, right_piece) {
                BF::Const(true) => {}
                BF::Const(false) => return,
                premise => premises.push(premise),
            }
        }
        if premises.is_empty() {
            return;
        }
        let conclusion = self.pair_formula(left, right);
        let clause = bf_or(vec![bf_not(bf_and(premises)), conclusion]);
        if !matches!(clause, BF::Const(_)) {
            self.axioms.push(clause);
        }
    }

    fn push_transitivity_triple(&mut self, a: &StrOrigin, b: &StrOrigin, c: &StrOrigin) {
        let mut items = [a.clone(), b.clone(), c.clone()];
        items.sort();
        if items[0] == items[1] || items[1] == items[2] {
            return;
        }
        let key = (items[0].clone(), items[1].clone(), items[2].clone());
        if !self.concat_transitivity.insert(key) {
            return;
        }
        let p01 = self.pair_formula(&items[0], &items[1]);
        let p02 = self.pair_formula(&items[0], &items[2]);
        let p12 = self.pair_formula(&items[1], &items[2]);
        self.push_transitivity(&p01, &p02, &p12);
    }

    /// Emit targeted transitivity axioms for one concatenation origin against
    /// every pair of other tracked origins (D092/D093), so chains such as
    /// `requires A == B; requires B == w` prove `A == w` even when `A`/`B` are
    /// concatenation origins. All triples are canonicalized and emitted once.
    fn push_concat_mixed_transitivity(&mut self, concat: &StrOrigin) {
        if !matches!(concat, StrOrigin::Concat(_)) {
            return;
        }
        let mut others = Vec::new();
        for origin in self.origins.iter().chain(self.concat_origins.iter()) {
            if origin != concat && !others.iter().any(|existing| existing == origin) {
                others.push(origin.clone());
            }
        }
        for i in 0..others.len() {
            for j in (i + 1)..others.len() {
                self.push_transitivity_triple(concat, &others[i], &others[j]);
            }
        }
    }

    /// Emit transitivity triples among tracked concatenation origins only
    /// (D093), so concat-to-concat-to-concat chains prove without generating
    /// mixed atomic-origin triples on every concat comparison.
    fn push_concat_concat_transitivity(&mut self) {
        let origins = self.concat_origins.clone();
        for i in 0..origins.len() {
            for j in (i + 1)..origins.len() {
                for k in (j + 1)..origins.len() {
                    self.push_transitivity_triple(&origins[i], &origins[j], &origins[k]);
                }
            }
        }
    }

    /// Return the equality predicate for `left`/`right`, first canceling
    /// matching literal prefix/suffix characters (D088), then enrolling the
    /// resulting atomic/literal core origins and emitting equality-congruence
    /// (transitivity) axioms for every newly formed origin triple (D086) plus
    /// on-demand concatenation congruence and targeted transitivity over
    /// tracked concatenation origins (D092/D093). Equality of string contents
    /// is an equivalence relation, agrees
    /// with literal contents, and is cancellative for shared literal
    /// prefixes/suffixes, so these invariants are universally valid; they
    /// make shared literal equalities and chained assumed equalities
    /// propagate, and subsume the D085 literal-conflict implications. If
    /// cancellation leaves the empty literal on one side, the remaining
    /// content equality is determined by length equality (D089/D091), so no
    /// opaque predicate or axiom is emitted and the caller's length conjunct
    /// decides the comparison. Origins whose fixed leading or trailing
    /// literal characters still disagree after cancellation are contradictory
    /// (D098).
    fn str_equality_predicate(&mut self, left: &StrOrigin, right: &StrOrigin) -> BF {
        let (left, right) = str_cancel_pair(left, right);
        if str_origins_conflict(&left, &right) {
            return BF::Const(false);
        }
        if matches!(&left, StrOrigin::Lit(text) if text.is_empty())
            || matches!(&right, StrOrigin::Lit(text) if text.is_empty())
        {
            return BF::Const(true);
        }
        self.push_concat_congruence(&left, &right);
        if matches!(&left, StrOrigin::Concat(_)) {
            self.register_concat_origin(&left);
        }
        if matches!(&right, StrOrigin::Concat(_)) {
            self.register_concat_origin(&right);
        }
        let old_len = self.origins.len();
        let mut grew = false;
        if self.register_origin(&left) {
            grew = true;
        }
        if self.register_origin(&right) {
            grew = true;
        }
        if grew && self.origins.len() >= 3 {
            let origins = self.origins.clone();
            for i in 0..origins.len() {
                for j in (i + 1)..origins.len() {
                    for k in (j + 1)..origins.len() {
                        if k < old_len {
                            continue;
                        }
                        let pij = self.pair_formula(&origins[i], &origins[j]);
                        let pik = self.pair_formula(&origins[i], &origins[k]);
                        let pjk = self.pair_formula(&origins[j], &origins[k]);
                        self.push_transitivity(&pij, &pik, &pjk);
                    }
                }
            }
        }
        match (&left, &right) {
            (StrOrigin::Concat(_), StrOrigin::Concat(_)) => {
                self.push_concat_concat_transitivity();
            }
            (concat @ StrOrigin::Concat(_), _) => {
                self.push_concat_mixed_transitivity(concat);
            }
            (_, concat @ StrOrigin::Concat(_)) => {
                self.push_concat_mixed_transitivity(concat);
            }
            _ => {}
        }
        self.pair_formula(&left, &right)
    }

    fn axioms_bf(&self) -> BF {
        bf_and(self.axioms.clone())
    }
}

/// Evaluate all arguments of a modeled vector operation left to right (D254).
/// Side-effect-free out-of-fragment arguments fail the operation; a failed
/// argument that may mutate locals is rejected after evaluating the remaining
/// arguments so the enclosing expression's mutation gate remains conservative.
fn eval_vector_operands(
    args: &[Expr],
    env: &mut BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Vec<Sym>> {
    let mut values = Vec::with_capacity(args.len());
    let mut complete = true;
    for arg in args {
        let mut arg_bounds = Vec::new();
        match eval_expr(arg, env, &mut arg_bounds, fresh, context) {
            Some(sym) => {
                bounds.extend(arg_bounds);
                values.push(Some(sym));
            }
            None => {
                if expr_may_mutate_locals(arg, &fresh.mut_ref_sites) {
                    return None;
                }
                values.push(None);
                complete = false;
            }
        }
    }
    if !complete {
        return None;
    }
    values.into_iter().collect()
}

fn vector_int_constants(vector: &VectorVal) -> Option<Vec<i128>> {
    let mut out = Vec::with_capacity(vector.items.len());
    for item in &vector.items {
        let Some(Sym::Int(value)) = item else {
            return None;
        };
        out.push(value.constant_value()?);
    }
    Some(out)
}

fn eval_vector_operation(callee: &Callee, values: Vec<Sym>) -> Option<Sym> {
    match callee {
        Callee::VectorReverse => {
            let [Sym::Vector(vector)] = values.as_slice() else {
                return None;
            };
            let mut items = vector.items.clone();
            items.reverse();
            Some(Sym::Vector(VectorVal { items }))
        }
        Callee::VectorWithLane => {
            let [Sym::Vector(vector), Sym::Int(index), value] = values.as_slice() else {
                return None;
            };
            let lane = index.constant_value()?;
            if lane < 0 {
                return None;
            }
            let lane = usize::try_from(lane).ok()?;
            let mut items = vector.items.clone();
            *items.get_mut(lane)? = Some(value.clone());
            Some(Sym::Vector(VectorVal { items }))
        }
        Callee::VectorReduceAdd => {
            let [Sym::Vector(vector)] = values.as_slice() else {
                return None;
            };
            let mut sum = Lin::constant(0);
            for item in &vector.items {
                let Some(Sym::Int(value)) = item else {
                    return None;
                };
                sum = sum.add(value)?;
            }
            Some(Sym::Int(sum))
        }
        Callee::VectorReduceMin | Callee::VectorReduceMax => {
            let [Sym::Vector(vector)] = values.as_slice() else {
                return None;
            };
            let constants = vector_int_constants(vector)?;
            let result = if matches!(callee, Callee::VectorReduceMin) {
                *constants.iter().min()?
            } else {
                *constants.iter().max()?
            };
            Some(Sym::Int(Lin::constant(result)))
        }
        Callee::VectorMin | Callee::VectorMax => {
            let [Sym::Vector(left), Sym::Vector(right)] = values.as_slice() else {
                return None;
            };
            if left.items.len() != right.items.len() {
                return None;
            }
            let left_values = vector_int_constants(left)?;
            let right_values = vector_int_constants(right)?;
            let mut items = Vec::with_capacity(left.items.len());
            for (a, b) in left_values.into_iter().zip(right_values) {
                let result = if matches!(callee, Callee::VectorMin) {
                    a.min(b)
                } else {
                    a.max(b)
                };
                items.push(Some(Sym::Int(Lin::constant(result))));
            }
            Some(Sym::Vector(VectorVal { items }))
        }
        Callee::VectorAny | Callee::VectorAll => {
            let [Sym::Vector(vector)] = values.as_slice() else {
                return None;
            };
            let mut flags = Vec::with_capacity(vector.items.len());
            for item in &vector.items {
                let Some(Sym::Bool(flag)) = item else {
                    return None;
                };
                flags.push(flag.clone());
            }
            let result = if matches!(callee, Callee::VectorAny) {
                bf_or(flags)
            } else {
                bf_and(flags)
            };
            Some(Sym::Bool(result))
        }
        Callee::VectorSelect => {
            let [Sym::Vector(mask), Sym::Vector(a), Sym::Vector(b)] = values.as_slice() else {
                return None;
            };
            if mask.items.len() != a.items.len() || mask.items.len() != b.items.len() {
                return None;
            }
            let mut items = Vec::with_capacity(mask.items.len());
            for (index, bit) in mask.items.iter().enumerate() {
                let Some(Sym::Bool(BF::Const(flag))) = bit else {
                    return None;
                };
                items.push(if *flag {
                    a.items[index].clone()
                } else {
                    b.items[index].clone()
                });
            }
            Some(Sym::Vector(VectorVal { items }))
        }
        _ => None,
    }
}

fn eval_expr(
    expr: &Expr,
    env: &mut BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    match &expr.kind {
        ExprKind::Int(value) => Some(Sym::Int(Lin::constant(*value as i128))),
        ExprKind::Bool(value) => Some(Sym::Bool(BF::Const(*value))),
        ExprKind::Local(id) => env.get(&(*id as u32)).cloned(),
        ExprKind::Call { callee, args, .. } => {
            if matches!(
                callee,
                Callee::VectorReverse
                    | Callee::VectorWithLane
                    | Callee::VectorReduceAdd
                    | Callee::VectorReduceMin
                    | Callee::VectorReduceMax
                    | Callee::VectorMin
                    | Callee::VectorMax
                    | Callee::VectorAny
                    | Callee::VectorAll
                    | Callee::VectorSelect
            ) {
                let values = eval_vector_operands(args, env, bounds, fresh, context)?;
                return eval_vector_operation(callee, values);
            }
            if matches!(callee, Callee::VectorLane) && args.len() == 2 {
                // D253: evaluate receiver then lane index and select a
                // constant lane from a modeled vector literal. Failed
                // mutating subexpressions stay conservative.
                let mut receiver_bounds = Vec::new();
                let receiver = eval_expr(&args[0], env, &mut receiver_bounds, fresh, context);
                if receiver.is_none() && expr_may_mutate_locals(&args[0], &fresh.mut_ref_sites) {
                    return None;
                }
                if receiver.is_some() {
                    bounds.extend(receiver_bounds);
                }
                let index_mutated = mutated_locals(&args[1], &fresh.mut_ref_sites);
                let index = eval_expr(&args[1], env, bounds, fresh, context)?;
                let receiver = match receiver {
                    Some(receiver) => {
                        refresh_deferred_local(&args[0], &index_mutated, env, receiver)?
                    }
                    None => return None,
                };
                let (Sym::Vector(vector), Sym::Int(value)) = (receiver, index) else {
                    return None;
                };
                if let Some(lane) = value.constant_value() {
                    if lane < 0 {
                        return None;
                    }
                    let lane = usize::try_from(lane).ok()?;
                    return vector.items.get(lane)?.clone();
                }
                let len = Lin::constant(vector.items.len() as i128);
                return literal_symbolic_element_with_len(
                    &vector.items,
                    &len,
                    &value,
                    bounds,
                    fresh,
                );
            }
            if matches!(callee, Callee::VectorLen) && args.len() == 1 {
                let Ty::Vector(_, lanes) = &args[0].ty else {
                    return None;
                };
                let mut value_bounds = Vec::new();
                let evaluated = eval_expr(&args[0], env, &mut value_bounds, fresh, context);
                if evaluated.is_none() && expr_may_mutate_locals(&args[0], &fresh.mut_ref_sites) {
                    return None;
                }
                if evaluated.is_some() {
                    bounds.extend(value_bounds);
                }
                return Some(Sym::Int(Lin::constant(*lanes as i128)));
            }
            if matches!(callee, Callee::Len) && args.len() == 1 {
                return match eval_expr(&args[0], env, bounds, fresh, context)? {
                    Sym::List(list) => Some(Sym::Int(list.len)),
                    Sym::Str(value) => Some(Sym::Int(value.len)),
                    _ => None,
                };
            }
            if let Callee::Function(id) = callee {
                let summary = fresh.summaries.get(&(*id as u32))?.clone();
                let prepared =
                    prepare_summary_call(&summary, args, env, bounds, fresh, true, context)?;
                for (local, value) in prepared.updates {
                    env.insert(local, value);
                }
                return prepared.result;
            }
            None
        }
        ExprKind::ListLit(items) => {
            if matches!(expr.ty, Ty::Vector(_, _)) {
                // D253: fixed-lane vector literals evaluate items left to
                // right with the same deferred-read refresh rules as lists.
                let mut values = Vec::with_capacity(items.len());
                for item in items {
                    let sym = eval_expr(item, env, bounds, fresh, context);
                    if sym.is_none() && expr_may_mutate_locals(item, &fresh.mut_ref_sites) {
                        return None;
                    }
                    values.push(sym);
                }
                let suffix = suffix_mutated_locals(items, &fresh.mut_ref_sites);
                for (index, item) in items.iter().enumerate() {
                    if let Some(sym) = values[index].clone() {
                        values[index] =
                            Some(refresh_deferred_local(item, &suffix[index], env, sym)?);
                    }
                }
                return Some(Sym::Vector(VectorVal { items: values }));
            }
            // D179: items evaluate left to right with their side effects, and
            // plain copy-local items are read at the final literal instruction
            // after later sibling items may mutate them (D176 refresh).
            let mut values = Vec::with_capacity(items.len());
            for item in items {
                let sym = eval_expr(item, env, bounds, fresh, context);
                if sym.is_none() && expr_may_mutate_locals(item, &fresh.mut_ref_sites) {
                    return None;
                }
                values.push(sym);
            }
            let suffix = suffix_mutated_locals(items, &fresh.mut_ref_sites);
            for (index, item) in items.iter().enumerate() {
                if let Some(sym) = values[index].clone() {
                    values[index] = Some(refresh_deferred_local(item, &suffix[index], env, sym)?);
                }
            }
            Some(Sym::List(ListVal {
                len: Lin::constant(items.len() as i128),
                items: Some(values),
                elem_shape: None,
                writes: BTreeMap::new(),
                symbolic_writes: BTreeMap::new(),
                symbolic_havoc: false,
                symbolic_initial: BTreeMap::new(),
                symbolic_partitioned: false,
            }))
        }
        ExprKind::TupleLit(items) => {
            let mut values = Vec::with_capacity(items.len());
            for item in items {
                let sym = eval_expr(item, env, bounds, fresh, context);
                if sym.is_none() && expr_may_mutate_locals(item, &fresh.mut_ref_sites) {
                    return None;
                }
                values.push(sym);
            }
            let suffix = suffix_mutated_locals(items, &fresh.mut_ref_sites);
            for (index, item) in items.iter().enumerate() {
                if let Some(sym) = values[index].clone() {
                    values[index] = Some(refresh_deferred_local(item, &suffix[index], env, sym)?);
                }
            }
            Some(Sym::Struct(StructVal { fields: values }))
        }
        ExprKind::Unary { op, expr } => {
            let inner = eval_expr(expr, env, bounds, fresh, context)?;
            match (op, inner) {
                (UnaryOp::Neg, Sym::Int(lin)) => Some(Sym::Int(lin.neg()?)),
                (UnaryOp::Not, Sym::Bool(bf)) => Some(Sym::Bool(bf_not(bf))),
                (UnaryOp::Neg, Sym::Vector(vector)) => {
                    let mut items = Vec::with_capacity(vector.items.len());
                    for item in &vector.items {
                        let Some(Sym::Int(value)) = item else {
                            return None;
                        };
                        items.push(Some(Sym::Int(value.neg()?)));
                    }
                    Some(Sym::Vector(VectorVal { items }))
                }
                (UnaryOp::Not, Sym::Vector(vector)) => {
                    let mut items = Vec::with_capacity(vector.items.len());
                    for item in &vector.items {
                        let Some(Sym::Bool(flag)) = item else {
                            return None;
                        };
                        items.push(Some(Sym::Bool(bf_not(flag.clone()))));
                    }
                    Some(Sym::Vector(VectorVal { items }))
                }
                _ => None,
            }
        }
        ExprKind::Binary { op, lhs, rhs } => {
            if matches!(op, BinOp::And | BinOp::Or) && expr.ty == Ty::Bool {
                let mut left_bounds = Vec::new();
                let left = eval_expr(lhs, env, &mut left_bounds, fresh, context)?;
                bounds.extend(left_bounds);
                let Sym::Bool(left_bf) = left else {
                    return None;
                };
                let decisive = matches!(
                    (&op, &left_bf),
                    (BinOp::And, BF::Const(false)) | (BinOp::Or, BF::Const(true))
                );
                if decisive {
                    // D175: the decisive operand skips the right expression
                    // entirely, so any side effects or traps there must not
                    // affect the proof state.
                    return Some(Sym::Bool(left_bf));
                }
                // D175: when the left operand is symbolic, the right operand
                // runs only on the non-decisive path. Evaluating a mutating
                // right expression unconditionally would apply side effects
                // that runtime may skip, so such expressions stay out of
                // fragment instead.
                let always_runs = matches!(&left_bf, BF::Const(_));
                if !always_runs && expr_may_mutate_locals(rhs, &fresh.mut_ref_sites) {
                    return None;
                }
                let mut right_bounds = Vec::new();
                let right = eval_expr(rhs, env, &mut right_bounds, fresh, context)?;
                for bound in right_bounds {
                    let implied = if matches!(op, BinOp::And) {
                        bf_or(vec![bf_not(left_bf.clone()), bound])
                    } else {
                        bf_or(vec![left_bf.clone(), bound])
                    };
                    bounds.push(implied);
                }
                eval_binary(*op, Sym::Bool(left_bf), right, bounds, fresh, context)
            } else {
                let left = eval_expr(lhs, env, bounds, fresh, context)?;
                let rhs_mutated = mutated_locals(rhs, &fresh.mut_ref_sites);
                let right = eval_expr(rhs, env, bounds, fresh, context)?;
                let left = refresh_deferred_local(lhs, &rhs_mutated, env, left)?;
                if matches!(
                    op,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
                ) && matches!(lhs.ty, Ty::Tuple(_))
                {
                    let (Sym::Struct(left_val), Sym::Struct(right_val)) = (&left, &right) else {
                        return None;
                    };
                    let bf = match op {
                        BinOp::Eq | BinOp::Ne => {
                            let eq = eval_tuple_equality(
                                &left_val.fields,
                                &right_val.fields,
                                &lhs.ty,
                                bounds,
                                fresh,
                                context,
                            )?;
                            if matches!(op, BinOp::Ne) {
                                bf_not(eq)
                            } else {
                                eq
                            }
                        }
                        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                            let (lt, eq) = eval_tuple_order(
                                &left_val.fields,
                                &right_val.fields,
                                &lhs.ty,
                                bounds,
                                fresh,
                                context,
                            )?;
                            match op {
                                BinOp::Lt => lt,
                                BinOp::Le => bf_or(vec![lt.clone(), eq]),
                                BinOp::Gt => bf_not(bf_or(vec![lt, eq])),
                                BinOp::Ge => bf_not(lt),
                                _ => unreachable!(),
                            }
                        }
                        _ => unreachable!(),
                    };
                    return Some(Sym::Bool(bf));
                }
                eval_binary(*op, left, right, bounds, fresh, context)
            }
        }
        ExprKind::EnumLit {
            variant, fields, ..
        } => {
            let mut values = Vec::with_capacity(fields.len());
            for field in fields {
                let sym = eval_expr(field, env, bounds, fresh, context);
                // D177: a failed field expression may have skipped `mut ref`
                // side effects (for example an unmodeled vector-returning
                // call). Keep the stale environment out of the proof state.
                if sym.is_none() && expr_may_mutate_locals(field, &fresh.mut_ref_sites) {
                    return None;
                }
                values.push(sym);
            }
            let suffix = suffix_mutated_locals(fields, &fresh.mut_ref_sites);
            for (index, field) in fields.iter().enumerate() {
                if let Some(sym) = values[index].clone() {
                    values[index] = Some(refresh_deferred_local(field, &suffix[index], env, sym)?);
                }
            }
            Some(Sym::Enum(EnumVal {
                variant: Some(*variant),
                disc: None,
                fields: values,
            }))
        }
        ExprKind::StructLit { fields, .. } => {
            let mut values = Vec::with_capacity(fields.len());
            for field in fields {
                let sym = eval_expr(field, env, bounds, fresh, context);
                // D177: see EnumLit; a failed field with possible `mut ref`
                // effects invalidates the modeled environment.
                if sym.is_none() && expr_may_mutate_locals(field, &fresh.mut_ref_sites) {
                    return None;
                }
                values.push(sym);
            }
            let suffix = suffix_mutated_locals(fields, &fresh.mut_ref_sites);
            for (index, field) in fields.iter().enumerate() {
                if let Some(sym) = values[index].clone() {
                    values[index] = Some(refresh_deferred_local(field, &suffix[index], env, sym)?);
                }
            }
            Some(Sym::Struct(StructVal { fields: values }))
        }
        ExprKind::Field { base, field } => {
            let Sym::Struct(value) = eval_expr(base, env, bounds, fresh, context)? else {
                return None;
            };
            value.fields.get(*field)?.clone()
        }
        ExprKind::Index { base, index } => {
            // D176/D181: lowering evaluates a base place's own index
            // expressions first, then the index expression, then reads the
            // base place. If the index expression can mutate locals, build
            // the whole place chain and read it from the post-index
            // environment; place_chain refreshes every plain-local index
            // step mutated by a later index expression (D247).
            if expr_may_mutate_locals(index, &fresh.mut_ref_sites) {
                let (root, path) = place_chain(expr, env, bounds, fresh, context)?;
                let base = env.get(&root).cloned()?;
                return read_place_path(&base, &path, bounds, fresh);
            }
            let Sym::List(list) = eval_expr(base, env, bounds, fresh, context)? else {
                return None;
            };
            let Sym::Int(value) = eval_expr(index, env, bounds, fresh, context)? else {
                return None;
            };
            let Some(index) = value.constant_value() else {
                if let Some(items) = &list.items {
                    // Symbolic index read on a literal-backed list (D226):
                    // select exactly through conditional element equations.
                    return literal_symbolic_element(items, &list, &value, bounds, fresh);
                }
                // Symbolic index read on a modeled parameter-backed list
                // (D141/D142): add the non-trapping bounds and use an exact
                // symbolic write or a deterministic arbitrary element symbol.
                let base_id = list_symbolic_base(&list.len)?;
                return symbolic_element_current(&list, base_id, &value, bounds, fresh);
            };
            if index < 0 {
                return None;
            }
            if list.symbolic_havoc {
                return None;
            }
            let index = usize::try_from(index).ok()?;
            if let Some(items) = &list.items {
                let item = items.get(index)?.clone();
                list_index_bound(&list, index, bounds)?;
                return item;
            }
            if let Some(value) = list.writes.get(&index) {
                list_index_bound(&list, index, bounds)?;
                return Some(value.clone());
            }
            if !list.symbolic_writes.is_empty() {
                return symbolic_constant_element_with_writes(&list, index, bounds, fresh);
            }
            let sym = fresh
                .read_list_element(&list, index)
                .or_else(|| fresh.read_fresh_shape_element(&list, index))?;
            list_index_bound(&list, index, bounds)?;
            Some(sym)
        }
        ExprKind::Str(value) => Some(Sym::Str(StrVal {
            len: Lin::constant(value.len() as i128),
            content: Some(value.clone()),
            origin: None,
        })),
        ExprKind::Clone { expr } => eval_expr(expr, env, bounds, fresh, context),
        ExprKind::IsVariant { value, variant } => {
            let Sym::Enum(inner) = eval_expr(value, env, bounds, fresh, context)? else {
                return None;
            };
            match inner.variant {
                Some(actual) => Some(Sym::Bool(BF::Const(actual == *variant))),
                None => Some(Sym::Bool(disc_eq(inner.disc.as_ref()?, *variant)?)),
            }
        }
        ExprKind::ReverseCall {
            callee,
            receiver,
            operand,
            ..
        } => {
            // D170: source order is left operand then receiver, while the
            // callee receives `[receiver, operand]`.
            let left = eval_expr(operand, env, bounds, fresh, context)?;
            let receiver_mutated = mutated_locals(receiver, &fresh.mut_ref_sites);
            let right = eval_expr(receiver, env, bounds, fresh, context)?;
            let left = refresh_deferred_local(operand, &receiver_mutated, env, left)?;
            let summary = fresh.summaries.get(callee)?.clone();
            let arg_syms = [right, left];
            let arg_locals = [
                match &receiver.kind {
                    ExprKind::Local(local) => Some(*local as u32),
                    _ => None,
                },
                match &operand.kind {
                    ExprKind::Local(local) => Some(*local as u32),
                    _ => None,
                },
            ];
            let prepared = prepare_summary_call_with_args(
                &summary,
                &arg_syms,
                &arg_locals,
                bounds,
                fresh,
                true,
                context,
            )?;
            for (local, value) in prepared.updates {
                env.insert(local, value);
            }
            prepared.result
        }
        ExprKind::ShortCircuitForwardCall {
            callee,
            receiver,
            operand,
            op,
            ..
        } => {
            // D171: receiver evaluates first, then the Bool operand once. A
            // decisive operand skips the method and returns the deciding Bool.
            let receiver_sym = eval_expr(receiver, env, bounds, fresh, context)?;
            let operand_sym = eval_expr(operand, env, bounds, fresh, context)?;
            let decisive = short_circuit_decisive(*op)?;
            if matches!(&operand_sym, Sym::Bool(bf) if *bf == BF::Const(decisive)) {
                return Some(Sym::Bool(BF::Const(decisive)));
            }
            let operand_mutated = mutated_locals(operand, &fresh.mut_ref_sites);
            let receiver_sym =
                refresh_deferred_local(receiver, &operand_mutated, env, receiver_sym)?;
            eval_short_circuit_method(
                *callee,
                *op,
                receiver,
                operand,
                receiver_sym,
                operand_sym,
                bounds,
                fresh,
                context,
            )
        }
        ExprKind::ShortCircuitReverseCall {
            callee,
            receiver,
            operand,
            op,
            ..
        } => {
            // D171: the left Bool operand evaluates first; a decisive left
            // value skips the receiver and method entirely. Otherwise the
            // receiver must be side-effect free because its evaluation is
            // conditional on the left operand in general.
            let left = eval_expr(operand, env, bounds, fresh, context)?;
            let decisive = short_circuit_decisive(*op)?;
            if matches!(&left, Sym::Bool(bf) if *bf == BF::Const(decisive)) {
                return Some(Sym::Bool(BF::Const(decisive)));
            }
            if !expr_has_no_user_call(receiver) {
                return None;
            }
            let receiver_sym = eval_expr(receiver, env, bounds, fresh, context)?;
            eval_short_circuit_method(
                *callee,
                *op,
                receiver,
                operand,
                receiver_sym,
                left,
                bounds,
                fresh,
                context,
            )
        }
    }
}

fn short_circuit_decisive(op: BinOp) -> Option<bool> {
    match op {
        BinOp::And => Some(false),
        BinOp::Or => Some(true),
        _ => None,
    }
}

/// Model a non-decisive short-circuit boolean operator call through the
/// callee summary (D171). Only side-effect-free methods without `mut ref`
/// parameters or contracts are modeled; the result combines the evaluated
/// Bool operand with the method result so the symbolic short-circuit rule
/// remains sound even when the operand is not a constant.
#[allow(clippy::too_many_arguments)]
fn eval_short_circuit_method(
    callee: FunctionId,
    op: BinOp,
    receiver: &Expr,
    operand: &Expr,
    receiver_sym: Sym,
    operand_sym: Sym,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    let Sym::Bool(operand_bf) = operand_sym.clone() else {
        return None;
    };
    let summary = fresh.summaries.get(&callee)?.clone();
    if summary.params.len() != 2
        || !summary.mut_ref_params.is_empty()
        || !summary.requires.is_empty()
        || !summary.ensures.is_empty()
    {
        return None;
    }
    let local_id = |expr: &Expr| match &expr.kind {
        ExprKind::Local(local) => Some(*local as u32),
        _ => None,
    };
    let arg_syms = [receiver_sym, operand_sym];
    let arg_locals = [local_id(receiver), local_id(operand)];
    let prepared = prepare_summary_call_with_args(
        &summary,
        &arg_syms,
        &arg_locals,
        bounds,
        fresh,
        true,
        context,
    )?;
    if !prepared.updates.is_empty() {
        return None;
    }
    let Some(Sym::Bool(method_bf)) = prepared.result else {
        return None;
    };
    let result = match op {
        BinOp::And => bf_and(vec![operand_bf, method_bf]),
        BinOp::Or => bf_or(vec![operand_bf, method_bf]),
        _ => return None,
    };
    Some(Sym::Bool(result))
}

/// Per-instantiation substitutions for unmapped callee-internal variables.
/// These map internal fresh symbols to fresh caller symbols with shared
/// identity within one effect template (D190) and taint the new symbols so
/// dependent counterexamples stay `unknown`.
struct SyntheticVars<'a> {
    fresh: &'a mut Fresh,
    bounds: &'a mut Vec<BF>,
    context: Option<BF>,
    ints: BTreeMap<LinVar, Lin>,
    bools: BTreeMap<LinVar, BF>,
    atoms: BTreeMap<u64, StrOrigin>,
}

impl<'a> SyntheticVars<'a> {
    fn new(fresh: &'a mut Fresh, bounds: &'a mut Vec<BF>, context: Option<&BF>) -> Self {
        Self {
            fresh,
            bounds,
            context: context.cloned(),
            ints: BTreeMap::new(),
            bools: BTreeMap::new(),
            atoms: BTreeMap::new(),
        }
    }

    fn int_var(&mut self, var: LinVar) -> Lin {
        if let Some(mapped) = self.ints.get(&var) {
            return mapped.clone();
        }
        let id = self.fresh.next_id();
        let mapped = if var & LENGTH_VAR_TAG != 0 {
            Lin::length_var(id)
        } else {
            Lin::var(id)
        };
        self.ints.insert(var, mapped.clone());
        self.fresh.taint_sym(&Sym::Int(mapped.clone()));
        mapped
    }

    fn bool_var(&mut self, var: LinVar) -> BF {
        if let Some(mapped) = self.bools.get(&var) {
            return mapped.clone();
        }
        let id = self.fresh.next_id();
        let mapped = BF::Var(id);
        self.bools.insert(var, mapped.clone());
        self.fresh.taint_sym(&Sym::Bool(mapped.clone()));
        mapped
    }

    fn atom_origin(&mut self, atom: u64) -> StrOrigin {
        if let Some(mapped) = self.atoms.get(&atom) {
            return mapped.clone();
        }
        let id = self.fresh.next_id();
        let mapped = StrOrigin::Atom(id);
        self.atoms.insert(atom, mapped.clone());
        mapped
    }
}

/// Pair template initial-element variables with the caller's current element
/// symbols so in-place nested summary updates preserve untouched sibling
/// fields/elements (D192).
fn pair_synthetic_initial(template: &Sym, caller: &Sym, syn: &mut SyntheticVars<'_>) {
    match (template, caller) {
        (Sym::Int(tlin), Sym::Int(clin)) => pair_synthetic_lin(tlin, clin, syn),
        (Sym::Bool(tbf), Sym::Bool(cbf)) => pair_synthetic_bf(tbf, cbf, syn),
        (Sym::Str(ts), Sym::Str(cs)) => {
            pair_synthetic_lin(&ts.len, &cs.len, syn);
            if let (Some(to), Some(co)) = (&ts.origin, &cs.origin)
                && let StrOrigin::Atom(atom) = to
            {
                syn.atoms.entry(*atom).or_insert_with(|| co.clone());
            }
        }
        (Sym::Struct(ts), Sym::Struct(cs)) => {
            for (tf, cf) in ts.fields.iter().zip(&cs.fields) {
                if let (Some(tf), Some(cf)) = (tf, cf) {
                    pair_synthetic_initial(tf, cf, syn);
                }
            }
        }
        (Sym::Enum(te), Sym::Enum(ce)) => {
            if let (Some(td), Some(cd)) = (&te.disc, &ce.disc) {
                pair_synthetic_lin(td, cd, syn);
            }
            if te.variant == ce.variant {
                for (tf, cf) in te.fields.iter().zip(&ce.fields) {
                    if let (Some(tf), Some(cf)) = (tf, cf) {
                        pair_synthetic_initial(tf, cf, syn);
                    }
                }
            }
        }
        (Sym::List(tl), Sym::List(cl)) => {
            pair_synthetic_lin(&tl.len, &cl.len, syn);
            if let (Some(titems), Some(citems)) = (&tl.items, &cl.items) {
                for (ti, ci) in titems.iter().zip(citems) {
                    if let (Some(ti), Some(ci)) = (ti, ci) {
                        pair_synthetic_initial(ti, ci, syn);
                    }
                }
            }
            for (index, value) in &tl.writes {
                if let Some(caller) = cl.writes.get(index) {
                    pair_synthetic_initial(value, caller, syn);
                }
            }
            for (index, value) in &tl.symbolic_writes {
                if let Some(caller) = cl.symbolic_writes.get(index) {
                    pair_synthetic_initial(value, caller, syn);
                }
            }
        }
        _ => {}
    }
}

fn pair_synthetic_lin(template: &Lin, caller: &Lin, syn: &mut SyntheticVars<'_>) {
    if let Some(var) = single_lin_var(template) {
        syn.ints.entry(var).or_insert_with(|| caller.clone());
    }
}

fn pair_synthetic_bf(template: &BF, caller: &BF, syn: &mut SyntheticVars<'_>) {
    if let BF::Var(var) = template {
        syn.bools.entry(*var).or_insert_with(|| caller.clone());
    }
}

/// Current caller element symbol for a symbolic or constant index (D192).
fn caller_synthetic_element(
    list: &ListVal,
    index: &Lin,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    if let Some(constant) = index.constant_value() {
        let slot = usize::try_from(constant).ok()?;
        if let Some(value) = list.writes.get(&slot) {
            return Some(value.clone());
        }
        return syn.fresh.read_list_element(list, slot);
    }
    let base = list_symbolic_base(&list.len)?;
    let SyntheticVars { fresh, bounds, .. } = syn;
    symbolic_element_current(list, base, index, bounds, fresh)
}

fn seed_symbolic_initial(
    template: &ListVal,
    template_index: &Lin,
    caller: &ListVal,
    index: &Lin,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    let initial = template.symbolic_initial.get(template_index)?;
    let caller_element = caller_synthetic_element(caller, index, syn)?;
    pair_synthetic_initial(initial, &caller_element, syn);
    Some(caller_element)
}

/// Substitute callee parameter locals and initial scalar field symbols in an
/// effect template with caller argument symbols (D148/D150).
fn instantiate_template(
    template: &Sym,
    initial: &Sym,
    caller: &Sym,
    param_syms: &BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    let maps = build_template_maps(template, Some((initial, caller)), param_syms)?;
    let mut syn = SyntheticVars::new(fresh, bounds, context);
    instantiate_template_sym(
        template,
        initial,
        caller,
        &maps.int_sub,
        &maps.bool_sub,
        &maps.str_sub,
        &maps.sym_sub,
        &mut syn,
    )
}

/// Instantiate an effect template using already-built substitutions.
fn instantiate_template_with_maps(
    template: &Sym,
    initial: &Sym,
    caller: &Sym,
    maps: &TemplateMaps,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    let mut syn = SyntheticVars::new(fresh, bounds, context);
    instantiate_template_sym(
        template,
        initial,
        caller,
        &maps.int_sub,
        &maps.bool_sub,
        &maps.str_sub,
        &maps.sym_sub,
        &mut syn,
    )
}

struct TemplateMaps {
    int_sub: BTreeMap<LinVar, Lin>,
    bool_sub: BTreeMap<LinVar, BF>,
    str_sub: BTreeMap<u64, StrOrigin>,
    sym_sub: BTreeMap<LinVar, Sym>,
}

/// Build substitutions for a template over callee parameters (D163/D164/D166).
/// When an initial/caller effect pair is supplied, scalar initial leaves and
/// literal caller list/struct paths are paired as well (D148/D162).
fn build_template_maps(
    template: &Sym,
    pair: Option<(&Sym, &Sym)>,
    param_syms: &BTreeMap<u32, Sym>,
) -> Option<TemplateMaps> {
    build_summary_maps(template, None, None, pair, param_syms)
}

/// Build substitutions for both a return/effect template and its guarding
/// path condition (D235), so conditions over struct fields or literal parameter
/// paths resolve through the same parameter mappings. Opaque string-content
/// predicate origins in the condition are mapped the same way (D238).
fn build_condition_template_maps(
    template: &Sym,
    condition: &BF,
    opaque_predicates: &BTreeMap<LinVar, (StrOrigin, StrOrigin)>,
    pair: Option<(&Sym, &Sym)>,
    param_syms: &BTreeMap<u32, Sym>,
) -> Option<TemplateMaps> {
    build_summary_maps(
        template,
        Some(condition),
        Some(opaque_predicates),
        pair,
        param_syms,
    )
}

fn build_summary_maps(
    template: &Sym,
    condition: Option<&BF>,
    opaque_predicates: Option<&BTreeMap<LinVar, (StrOrigin, StrOrigin)>>,
    pair: Option<(&Sym, &Sym)>,
    param_syms: &BTreeMap<u32, Sym>,
) -> Option<TemplateMaps> {
    let mut int_sub = BTreeMap::new();
    let mut bool_sub = BTreeMap::new();
    let mut str_sub = BTreeMap::new();
    let mut list_bases = BTreeMap::new();
    for (&id, sym) in param_syms {
        match sym {
            Sym::Int(lin) => {
                int_sub.insert(id as LinVar, lin.clone());
            }
            Sym::Bool(bf) => {
                bool_sub.insert(id as LinVar, bf.clone());
            }
            Sym::Str(value) => {
                let param_id = STR_LEN_BASE + id;
                int_sub.insert(LENGTH_VAR_TAG | param_id as LinVar, value.len.clone());
                let origin = str_origin(value)?;
                insert_str_origin(&mut str_sub, param_id as u64, origin)?;
            }
            Sym::List(list) => {
                let param_id = LIST_LEN_BASE + id;
                int_sub.insert(LENGTH_VAR_TAG | param_id as LinVar, list.len.clone());
                if id < LIST_PARAM_MAX {
                    list_bases.insert(id, list.len.clone());
                }
            }
            _ => {}
        }
    }
    let mut literal_bases = Vec::new();
    if let Some((initial, caller)) = pair {
        collect_initial_scalar_maps(initial, caller, &mut int_sub, &mut bool_sub, &mut str_sub)?;
        collect_literal_list_bases(initial, caller, &mut literal_bases);
    }
    // D163: root value-parameter struct fields at their deterministic
    // per-parameter path offset so template paths resolve against the caller
    // argument struct (symbolic or literal).
    for (&id, sym) in param_syms {
        if !matches!(sym, Sym::Struct(_)) {
            continue;
        }
        let Some(base_param) = id.checked_add(STRUCT_PARAM_BASE) else {
            continue;
        };
        if base_param >= STRUCT_PARAM_BASE + STRUCT_PARAM_MAX {
            continue;
        }
        let Some(offset) = base_param.checked_mul(LIST_INDEX_MAX) else {
            continue;
        };
        literal_bases.push(LiteralListBase {
            kind: LiteralBaseKind::Path {
                offset,
                steps: Vec::new(),
            },
            value: sym.clone(),
        });
    }
    // D164: literal list value parameters expose both element-block path
    // resolution and their container identity (for list value copies).
    let mut sym_sub = BTreeMap::new();
    for (&id, sym) in param_syms {
        if matches!(sym, Sym::Enum(_)) {
            let raw = ENUM_DISC_BASE as LinVar + id as LinVar;
            insert_sym_sub(&mut sym_sub, raw, sym.clone())?;
            // D236: branch-summary path conditions compare enum/Option/Result
            // discriminants as linear variables, so map the callee parameter
            // discriminant to the caller discriminant (or known variant index)
            // in addition to whole-value enum substitution.
            let disc = enum_discriminant_lin(sym)?;
            insert_lin_sub(&mut int_sub, raw, disc)?;
        }
    }
    for (&id, sym) in param_syms {
        let Sym::List(list) = sym else {
            continue;
        };
        let Some(base) = (id as u32).checked_mul(LIST_INDEX_MAX) else {
            continue;
        };
        insert_sym_sub(
            &mut sym_sub,
            LIST_LEN_BASE as LinVar + id as LinVar,
            sym.clone(),
        )?;
        if list.items.is_none() || list.symbolic_havoc || id >= LIST_PARAM_MAX {
            continue;
        }
        literal_bases.push(LiteralListBase {
            kind: LiteralBaseKind::ParamBlock { base },
            value: sym.clone(),
        });
    }
    add_template_path_maps(
        template,
        &list_bases,
        &mut int_sub,
        &mut bool_sub,
        &mut str_sub,
    )?;
    add_derived_path_maps(template, &mut int_sub, &mut bool_sub, &mut str_sub)?;
    add_literal_path_maps(
        template,
        &literal_bases,
        &mut int_sub,
        &mut bool_sub,
        &mut str_sub,
        &mut sym_sub,
    )?;
    if let Some(condition) = condition {
        let condition_sym = Sym::Bool(condition.clone());
        add_template_path_maps(
            &condition_sym,
            &list_bases,
            &mut int_sub,
            &mut bool_sub,
            &mut str_sub,
        )?;
        add_derived_path_maps(&condition_sym, &mut int_sub, &mut bool_sub, &mut str_sub)?;
        add_literal_path_maps(
            &condition_sym,
            &literal_bases,
            &mut int_sub,
            &mut bool_sub,
            &mut str_sub,
            &mut sym_sub,
        )?;
        if let Some(opaque_predicates) = opaque_predicates {
            let mut condition_vars = BTreeSet::new();
            collect_bf_vars(condition, &mut condition_vars);
            for id in condition_vars {
                if id & OPAQUE_VAR_TAG == 0 {
                    continue;
                }
                let Some((left, right)) = opaque_predicates.get(&id) else {
                    continue;
                };
                for origin in [left, right] {
                    let origin_sym = Sym::Str(StrVal {
                        len: Lin::constant(0),
                        content: None,
                        origin: Some(origin.clone()),
                    });
                    add_template_path_maps(
                        &origin_sym,
                        &list_bases,
                        &mut int_sub,
                        &mut bool_sub,
                        &mut str_sub,
                    )?;
                    add_derived_path_maps(&origin_sym, &mut int_sub, &mut bool_sub, &mut str_sub)?;
                    add_literal_path_maps(
                        &origin_sym,
                        &literal_bases,
                        &mut int_sub,
                        &mut bool_sub,
                        &mut str_sub,
                        &mut sym_sub,
                    )?;
                }
            }
        }
    }
    Some(TemplateMaps {
        int_sub,
        bool_sub,
        str_sub,
        sym_sub,
    })
}

/// Recognize callee enum-payload entries rooted at direct enum parameters and
/// map their template symbols to themselves during function analysis (D239),
/// so payload-derived templates and conditions are marshallable.
fn extend_enum_payload_identity_maps(
    enum_payloads: &BTreeMap<(Lin, u32, usize), Option<Sym>>,
    maps: &mut TemplateMaps,
) -> Option<()> {
    for (disc, entry) in enum_payloads {
        let Some(sym) = entry else { continue };
        let Some(var) = single_lin_var(&disc.0) else {
            continue;
        };
        let mapped_enum = matches!(maps.sym_sub.get(&var), Some(Sym::Enum(_)));
        let mapped_identity_path = var & PATH_VAR_TAG != 0
            && maps
                .int_sub
                .get(&var)
                .and_then(single_lin_var)
                .is_some_and(|mapped| mapped == var);
        if !mapped_enum && !mapped_identity_path {
            continue;
        }
        collect_initial_scalar_maps(
            sym,
            sym,
            &mut maps.int_sub,
            &mut maps.bool_sub,
            &mut maps.str_sub,
        )?;
    }
    Some(())
}

/// Map callee enum-payload entries to caller payload symbols for direct enum
/// parameters (D239): known literal variants use their caller payload field,
/// while opaque enum arguments reuse the deterministic caller payload keyed by
/// `(caller discriminant, variant, index)`.
fn extend_enum_payload_caller_maps(
    enum_payloads: &BTreeMap<(Lin, u32, usize), Option<Sym>>,
    maps: &mut TemplateMaps,
    fresh: &mut Fresh,
) -> Option<()> {
    for ((disc, variant, index), entry) in enum_payloads {
        let Some(template_sym) = entry else { continue };
        let Some(var) = single_lin_var(disc) else {
            continue;
        };
        let Some(Sym::Enum(caller_enum)) = maps.sym_sub.get(&var).cloned() else {
            continue;
        };
        let caller_payload = match caller_enum.variant {
            Some(known) if known == *variant => caller_enum
                .fields
                .get(*index)
                .and_then(|field| field.clone())?,
            _ => match &caller_enum.disc {
                Some(caller_disc) => {
                    fresh.enum_payload_like(caller_disc, *variant, *index, template_sym)?
                }
                None => fresh.fresh_for_template(template_sym)?,
            },
        };
        collect_initial_scalar_maps(
            template_sym,
            &caller_payload,
            &mut maps.int_sub,
            &mut maps.bool_sub,
            &mut maps.str_sub,
        )?;
    }
    Some(())
}

/// Instantiate a value template using already-built substitutions.
fn instantiate_value_template_with_maps(
    template: &Sym,
    maps: &TemplateMaps,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    let mut syn = SyntheticVars::new(fresh, bounds, context);
    instantiate_new_sym(
        template,
        &maps.int_sub,
        &maps.bool_sub,
        &maps.str_sub,
        &maps.sym_sub,
        &mut syn,
    )
}

/// Instantiate a pure return-value template over callee parameters (D167).
/// Exact parameter aliases pass through unchanged; all other modeled values
/// build fresh symbols while preserving caller list/struct/string identities.
fn instantiate_value_template(
    template: &Sym,
    param_syms: &BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    let maps = build_template_maps(template, None, param_syms)?;
    instantiate_value_template_with_maps(template, &maps, bounds, fresh, context)
}

/// Derive path substitutions for template symbols rooted at already-mapped
/// initial field/list path bases (D161). When an initial field or list path
/// base maps to a caller path base, any template path extending that base
/// (such as `self.items[1]` or the origin atom of a copied string element)
/// extends the mapped caller path by the same steps.
fn add_derived_path_maps(
    template: &Sym,
    int_sub: &mut BTreeMap<LinVar, Lin>,
    bool_sub: &mut BTreeMap<LinVar, BF>,
    str_sub: &mut BTreeMap<u64, StrOrigin>,
) -> Option<()> {
    let mut vars = BTreeSet::new();
    collect_sym_vars(template, &mut vars);
    let mut bool_vars = BTreeSet::new();
    collect_sym_bool_vars(template, &mut bool_vars);
    let int_bases: Vec<(LinVar, Lin)> = int_sub
        .iter()
        .filter(|(var, _)| **var & LENGTH_VAR_TAG != 0)
        .map(|(var, target)| (*var, target.clone()))
        .collect();
    let mut int_additions = Vec::new();
    for var in &vars {
        if int_sub.contains_key(var) || bool_sub.contains_key(var) {
            continue;
        }
        let is_len = *var & LENGTH_VAR_TAG != 0;
        let raw = *var & !LENGTH_VAR_TAG;
        if raw & PATH_VAR_TAG == 0 {
            continue;
        }
        let Some((offset, steps)) = decode_path(raw) else {
            continue;
        };
        for (base_var, target) in &int_bases {
            let Some(base_raw) = decode_path(base_var & !LENGTH_VAR_TAG) else {
                continue;
            };
            if base_raw.0 != offset || steps.len() <= base_raw.1.len() {
                continue;
            }
            if !steps.starts_with(&base_raw.1) {
                continue;
            }
            let Some(target_var) = single_lin_var(target) else {
                continue;
            };
            let Some((target_offset, mut target_steps)) = decode_path(target_var & !LENGTH_VAR_TAG)
            else {
                continue;
            };
            let mut mapped = true;
            for step in &steps[base_raw.1.len()..] {
                match step {
                    PathStep::Field(index) => target_steps.push(PathStep::Field(*index)),
                    PathStep::Index(index) => target_steps.push(PathStep::Index(*index)),
                }
                mapped = mapped && target_steps.len() <= PATH_MAX_STEPS;
            }
            if !mapped {
                continue;
            }
            let Some(path) = path_id(target_offset, &target_steps) else {
                continue;
            };
            if !is_len && bool_vars.contains(var) {
                bool_sub.insert(*var, BF::Var(path));
            } else {
                let mapped = if is_len {
                    Lin::length_var(path)
                } else {
                    Lin::var(path)
                };
                int_additions.push((*var, mapped));
            }
            break;
        }
    }
    for (var, mapped) in int_additions {
        int_sub.insert(var, mapped);
    }

    let mut atoms = BTreeSet::new();
    collect_sym_origin_atoms(template, &mut atoms);
    let str_bases: Vec<(u64, StrOrigin)> = str_sub
        .iter()
        .map(|(atom, origin)| (*atom, origin.clone()))
        .collect();
    let mut str_additions = Vec::new();
    for atom in &atoms {
        if str_sub.contains_key(atom) || atom & PATH_VAR_TAG == 0 {
            continue;
        }
        let Some((offset, steps)) = decode_path(*atom) else {
            continue;
        };
        for (base_atom, target) in &str_bases {
            if base_atom & PATH_VAR_TAG == 0 {
                continue;
            }
            let Some((base_offset, base_steps)) = decode_path(*base_atom) else {
                continue;
            };
            if base_offset != offset || steps.len() <= base_steps.len() {
                continue;
            }
            if !steps.starts_with(&base_steps) {
                continue;
            }
            let StrOrigin::Atom(target_atom) = target else {
                continue;
            };
            if target_atom & PATH_VAR_TAG == 0 {
                continue;
            }
            let Some((target_offset, mut target_steps)) = decode_path(*target_atom) else {
                continue;
            };
            let mut mapped = true;
            for step in &steps[base_steps.len()..] {
                target_steps.push(*step);
                mapped = mapped && target_steps.len() <= PATH_MAX_STEPS;
            }
            if !mapped {
                continue;
            }
            let Some(path) = path_id(target_offset, &target_steps) else {
                continue;
            };
            str_additions.push((*atom, StrOrigin::Atom(path)));
            break;
        }
    }
    // String elements of a mapped list field derive their origin from the
    // mapped list-length path base (D161).
    for atom in &atoms {
        if str_sub.contains_key(atom)
            || atom & PATH_VAR_TAG == 0
            || str_additions.iter().any(|(mapped, _)| mapped == atom)
        {
            continue;
        }
        let Some((offset, steps)) = decode_path(*atom) else {
            continue;
        };
        for (base_var, target) in &int_bases {
            let Some((base_offset, base_steps)) = decode_path(base_var & !LENGTH_VAR_TAG) else {
                continue;
            };
            if base_offset != offset || steps.len() <= base_steps.len() {
                continue;
            }
            if !steps.starts_with(&base_steps) {
                continue;
            }
            let Some(target_var) = single_lin_var(target) else {
                continue;
            };
            if target_var & PATH_VAR_TAG == 0 {
                continue;
            }
            let Some((target_offset, mut target_steps)) = decode_path(target_var & !LENGTH_VAR_TAG)
            else {
                continue;
            };
            let mut mapped = true;
            for step in &steps[base_steps.len()..] {
                target_steps.push(*step);
                mapped = mapped && target_steps.len() <= PATH_MAX_STEPS;
            }
            if !mapped {
                continue;
            }
            let Some(path) = path_id(target_offset, &target_steps) else {
                continue;
            };
            str_additions.push((*atom, StrOrigin::Atom(path)));
            break;
        }
    }
    for (atom, origin) in str_additions {
        insert_str_origin(str_sub, atom, origin)?;
    }
    Some(())
}

/// Substitute deterministic list/field path symbols derived from callee list
/// parameter lengths with path symbols derived from the corresponding caller
/// list lengths (D158). Unmapped non-path variables are left for downstream
/// instantiation to reject.
fn add_template_path_maps(
    template: &Sym,
    list_bases: &BTreeMap<u32, Lin>,
    int_sub: &mut BTreeMap<LinVar, Lin>,
    bool_sub: &mut BTreeMap<LinVar, BF>,
    str_sub: &mut BTreeMap<u64, StrOrigin>,
) -> Option<()> {
    if list_bases.is_empty() {
        return Some(());
    }
    let mut vars = BTreeSet::new();
    collect_sym_vars(template, &mut vars);
    let mut bool_vars = BTreeSet::new();
    collect_sym_bool_vars(template, &mut bool_vars);
    for var in vars {
        if int_sub.contains_key(&var) || bool_sub.contains_key(&var) {
            continue;
        }
        let is_len = var & LENGTH_VAR_TAG != 0;
        let raw = var & !LENGTH_VAR_TAG;
        if raw & PATH_VAR_TAG == 0 {
            continue;
        }
        let Some((offset, steps)) = decode_path(raw) else {
            continue;
        };
        let base_param = offset / LIST_INDEX_MAX;
        let base_index = offset % LIST_INDEX_MAX;
        let Some(caller_len) = list_bases.get(&base_param) else {
            continue;
        };
        let Some(mut current) = list_param_elem_var(caller_len, base_index as usize) else {
            continue;
        };
        let mut ok = true;
        for step in steps {
            match path_append(current, step) {
                Some(next) => current = next,
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        if !is_len && bool_vars.contains(&var) {
            bool_sub.insert(var, BF::Var(current));
        } else {
            let mapped = if is_len {
                Lin::length_var(current)
            } else {
                Lin::var(current)
            };
            int_sub.insert(var, mapped);
        }
    }
    let mut atoms = BTreeSet::new();
    collect_sym_origin_atoms(template, &mut atoms);
    for atom in atoms {
        if str_sub.contains_key(&atom) || atom & PATH_VAR_TAG == 0 {
            continue;
        }
        let Some((offset, steps)) = decode_path(atom) else {
            continue;
        };
        let base_param = offset / LIST_INDEX_MAX;
        let base_index = offset % LIST_INDEX_MAX;
        let Some(caller_len) = list_bases.get(&base_param) else {
            continue;
        };
        let Some(mut current) = list_param_elem_var(caller_len, base_index as usize) else {
            continue;
        };
        let mut ok = true;
        for step in steps {
            match path_append(current, step) {
                Some(next) => current = next,
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        insert_str_origin(str_sub, atom, StrOrigin::Atom(current))?;
    }
    Some(())
}

fn collect_sym_origin_atoms(sym: &Sym, out: &mut BTreeSet<u64>) {
    match sym {
        Sym::Str(value) => {
            if let Some(origin) = &value.origin {
                collect_origin_atoms(origin, out);
            }
        }
        Sym::List(list) => {
            if let Some(items) = &list.items {
                for item in items.iter().flatten() {
                    collect_sym_origin_atoms(item, out);
                }
            }
            for value in list.writes.values() {
                collect_sym_origin_atoms(value, out);
            }
            for value in list.symbolic_writes.values() {
                collect_sym_origin_atoms(value, out);
            }
        }
        Sym::Struct(container) => {
            for field in container.fields.iter().flatten() {
                collect_sym_origin_atoms(field, out);
            }
        }
        Sym::Enum(value) => {
            for field in value.fields.iter().flatten() {
                collect_sym_origin_atoms(field, out);
            }
        }
        Sym::Int(_) | Sym::Bool(_) => {}
        Sym::Vector(value) => {
            for item in value.items.iter().flatten() {
                collect_sym_origin_atoms(item, out);
            }
        }
    }
}

fn collect_origin_atoms(origin: &StrOrigin, out: &mut BTreeSet<u64>) {
    match origin {
        StrOrigin::Atom(atom) => {
            out.insert(*atom);
        }
        StrOrigin::Lit(_) => {}
        StrOrigin::Concat(parts) => {
            for part in parts {
                collect_origin_atoms(part, out);
            }
        }
    }
}

fn insert_str_origin(
    str_sub: &mut BTreeMap<u64, StrOrigin>,
    atom: u64,
    origin: StrOrigin,
) -> Option<()> {
    if let Some(previous) = str_sub.get(&atom)
        && previous != &origin
    {
        return None;
    }
    str_sub.insert(atom, origin);
    Some(())
}

fn single_lin_var(lin: &Lin) -> Option<LinVar> {
    if lin.constant != 0 || lin.coeffs.len() != 1 {
        return None;
    }
    let (&var, &coef) = lin.coeffs.iter().next()?;
    (coef == 1).then_some(var)
}

fn collect_initial_scalar_maps(
    initial: &Sym,
    caller: &Sym,
    int_sub: &mut BTreeMap<LinVar, Lin>,
    bool_sub: &mut BTreeMap<LinVar, BF>,
    str_sub: &mut BTreeMap<u64, StrOrigin>,
) -> Option<()> {
    match (initial, caller) {
        (Sym::Int(ilin), Sym::Int(clin)) => {
            let var = single_lin_var(ilin)?;
            int_sub.insert(var, clin.clone());
        }
        (Sym::Bool(ibf), Sym::Bool(cbf)) => {
            let BF::Var(var) = ibf else {
                return None;
            };
            bool_sub.insert(*var, cbf.clone());
        }
        (Sym::Struct(ist), Sym::Struct(cst)) => {
            if ist.fields.len() != cst.fields.len() {
                return None;
            }
            for (initial_field, caller_field) in ist.fields.iter().zip(&cst.fields) {
                match (initial_field, caller_field) {
                    (Some(initial_field), Some(caller_field)) => {
                        collect_initial_scalar_maps(
                            initial_field,
                            caller_field,
                            int_sub,
                            bool_sub,
                            str_sub,
                        )?;
                    }
                    (None, None) => {}
                    _ => return None,
                }
            }
        }
        (Sym::List(ilist), Sym::List(clist)) => {
            if let Some(var) = single_lin_var(&ilist.len) {
                int_sub.insert(var, clist.len.clone());
            }
        }
        (Sym::Str(istr), Sym::Str(cstr)) => {
            if let Some(var) = single_lin_var(&istr.len) {
                int_sub.insert(var, cstr.len.clone());
            }
            let initial_origin = str_origin(istr)?;
            if let StrOrigin::Atom(atom) = initial_origin {
                let caller_origin = str_origin(cstr)?;
                insert_str_origin(str_sub, atom, caller_origin)?;
            }
        }
        (Sym::Enum(_), Sym::Enum(_)) => {}
        _ => return None,
    }
    Some(())
}

/// A caller literal list paired with the callee-initial list path base it
/// replaces (D162). Template path variables extending that base resolve into
/// the literal's elements/fields.
struct LiteralListBase {
    kind: LiteralBaseKind,
    value: Sym,
}

enum LiteralBaseKind {
    /// Top-level list parameter: element indices occupy the offset's low
    /// `LIST_INDEX_MAX` block, with remaining steps after that index.
    ParamBlock { base: u32 },
    /// Struct-field list path base: template paths extend `steps`.
    Path { offset: u32, steps: Vec<PathStep> },
}

/// Collect callee-initial/caller list pairs where the caller list is a
/// modeled literal, walking aligned struct fields (D162). Nested list fields
/// inside structs are paired recursively; list elements are resolved on
/// demand by [`resolve_literal_base`].
fn collect_literal_list_bases(initial: &Sym, caller: &Sym, out: &mut Vec<LiteralListBase>) {
    match (initial, caller) {
        (Sym::Struct(ist), Sym::Struct(cst)) if ist.fields.len() == cst.fields.len() => {
            for (initial_field, caller_field) in ist.fields.iter().zip(&cst.fields) {
                if let (Some(initial_field), Some(caller_field)) = (initial_field, caller_field) {
                    collect_literal_list_bases(initial_field, caller_field, out);
                }
            }
        }
        (Sym::List(ilist), Sym::List(clist)) => {
            if clist.items.is_none() || clist.symbolic_havoc {
                return;
            }
            let Some(var) = single_lin_var(&ilist.len) else {
                return;
            };
            if var & LENGTH_VAR_TAG == 0 {
                return;
            }
            let raw = var & !LENGTH_VAR_TAG;
            let kind = if raw & PATH_VAR_TAG != 0 {
                let Some((offset, steps)) = decode_path(raw) else {
                    return;
                };
                LiteralBaseKind::Path { offset, steps }
            } else {
                let Some(param) = raw.checked_sub(LIST_LEN_BASE as LinVar) else {
                    return;
                };
                let Ok(param) = u32::try_from(param) else {
                    return;
                };
                if param >= LIST_PARAM_MAX {
                    return;
                }
                let Some(base) = param.checked_mul(LIST_INDEX_MAX) else {
                    return;
                };
                LiteralBaseKind::ParamBlock { base }
            };
            out.push(LiteralListBase {
                kind,
                value: caller.clone(),
            });
        }
        _ => {}
    }
}

/// Resolve a template path `(offset, steps)` against caller literal list
/// bases, choosing the most specific matching base prefix (D162).
fn resolve_literal_base(bases: &[LiteralListBase], offset: u32, steps: &[PathStep]) -> Option<Sym> {
    let mut best: Option<(&LiteralListBase, Vec<PathStep>)> = None;
    for base in bases {
        match &base.kind {
            LiteralBaseKind::ParamBlock { base: block } => {
                let Some(element) = offset.checked_sub(*block) else {
                    continue;
                };
                if element >= LIST_INDEX_MAX {
                    continue;
                }
                let mut path = Vec::with_capacity(steps.len() + 1);
                path.push(PathStep::Index(element));
                path.extend_from_slice(steps);
                // Top-level element paths are the most specific form.
                if best.is_none() {
                    best = Some((base, path));
                }
            }
            LiteralBaseKind::Path {
                offset: base_offset,
                steps: base_steps,
            } => {
                if *base_offset != offset || steps.len() < base_steps.len() {
                    continue;
                }
                if !steps.starts_with(base_steps) {
                    continue;
                }
                let better = best.as_ref().is_none_or(|(current, _)| {
                    matches!(current.kind, LiteralBaseKind::Path { .. })
                        && base_steps.len()
                            > match &current.kind {
                                LiteralBaseKind::Path { steps, .. } => steps.len(),
                                LiteralBaseKind::ParamBlock { .. } => 0,
                            }
                });
                if better {
                    best = Some((base, steps[base_steps.len()..].to_vec()));
                }
            }
        }
    }
    let (base, path) = best?;
    literal_path_value(&base.value, &path)
}

/// Walk constant field/index steps through a modeled literal caller value.
fn literal_path_value(sym: &Sym, steps: &[PathStep]) -> Option<Sym> {
    let Some((step, rest)) = steps.split_first() else {
        return Some(sym.clone());
    };
    match step {
        PathStep::Field(index) => {
            let Sym::Struct(container) = sym else {
                return None;
            };
            let index = usize::try_from(*index).ok()?;
            let field = container.fields.get(index)?.clone()?;
            literal_path_value(&field, rest)
        }
        PathStep::Index(index) => {
            let Sym::List(list) = sym else {
                return None;
            };
            if list.symbolic_havoc || !list.symbolic_writes.is_empty() {
                return None;
            }
            let index = usize::try_from(*index).ok()?;
            let item = if let Some(items) = &list.items {
                items.get(index)?.clone()?
            } else if let Some(value) = list.writes.get(&index) {
                value.clone()
            } else {
                let var = list_param_elem_var(&list.len, index)?;
                list_param_elem_value(list, var)?
            };
            literal_path_value(&item, rest)
        }
    }
}

fn insert_sym_sub(sym_sub: &mut BTreeMap<LinVar, Sym>, raw: LinVar, sym: Sym) -> Option<()> {
    if let Some(previous) = sym_sub.get(&raw)
        && previous != &sym
    {
        return None;
    }
    sym_sub.insert(raw, sym);
    Some(())
}

fn insert_lin_sub(int_sub: &mut BTreeMap<LinVar, Lin>, raw: LinVar, lin: Lin) -> Option<()> {
    if let Some(previous) = int_sub.get(&raw)
        && previous != &lin
    {
        return None;
    }
    int_sub.insert(raw, lin);
    Some(())
}

/// Caller-side linear discriminant for a modeled enum/Option/Result symbol:
/// known literals map to their variant index, while opaque values map to their
/// discriminant variable (D236).
fn enum_discriminant_lin(sym: &Sym) -> Option<Lin> {
    let Sym::Enum(value) = sym else {
        return None;
    };
    match (&value.variant, &value.disc) {
        (Some(variant), None) => Some(Lin::constant(*variant as i128)),
        (None, Some(disc)) => Some(disc.clone()),
        _ => None,
    }
}

/// Substitute template path leaves and container identities that resolve
/// through a caller literal list (D162), failing closed for unmodeled
/// literal fields or conflicting mappings.
fn add_literal_path_maps(
    template: &Sym,
    bases: &[LiteralListBase],
    int_sub: &mut BTreeMap<LinVar, Lin>,
    bool_sub: &mut BTreeMap<LinVar, BF>,
    str_sub: &mut BTreeMap<u64, StrOrigin>,
    sym_sub: &mut BTreeMap<LinVar, Sym>,
) -> Option<()> {
    if bases.is_empty() {
        return Some(());
    }
    let mut vars = BTreeSet::new();
    collect_sym_vars(template, &mut vars);
    for var in vars {
        if int_sub.contains_key(&var) || bool_sub.contains_key(&var) {
            continue;
        }
        let is_len = var & LENGTH_VAR_TAG != 0;
        let raw = var & !LENGTH_VAR_TAG;
        if raw & PATH_VAR_TAG == 0 {
            continue;
        }
        let Some((offset, steps)) = decode_path(raw) else {
            continue;
        };
        let Some(sym) = resolve_literal_base(bases, offset, &steps) else {
            continue;
        };
        match (&sym, is_len) {
            (Sym::List(list), true) => {
                int_sub.insert(var, list.len.clone());
                insert_sym_sub(sym_sub, raw, sym)?;
            }
            (Sym::Str(value), true) => {
                int_sub.insert(var, value.len.clone());
                insert_sym_sub(sym_sub, raw, sym)?;
            }
            (Sym::Int(lin), false) => {
                int_sub.insert(var, lin.clone());
                insert_sym_sub(sym_sub, raw, sym)?;
            }
            (Sym::Bool(bf), false) => {
                bool_sub.insert(var, bf.clone());
                insert_sym_sub(sym_sub, raw, sym)?;
            }
            (Sym::Str(value), false) => {
                let origin = str_origin(value)?;
                insert_str_origin(str_sub, raw, origin)?;
                insert_sym_sub(sym_sub, raw, sym)?;
            }
            (Sym::List(_) | Sym::Struct(_) | Sym::Enum(_), false) => {
                if matches!(sym, Sym::Enum(_))
                    && let Some(disc) = enum_discriminant_lin(&sym)
                {
                    // D236: a literal-path enum leaf exposes its discriminant
                    // to branch-summary path conditions as a linear value.
                    insert_lin_sub(int_sub, raw, disc)?;
                }
                insert_sym_sub(sym_sub, raw, sym)?;
            }
            _ => {}
        }
    }
    let mut atoms = BTreeSet::new();
    collect_sym_origin_atoms(template, &mut atoms);
    for atom in atoms {
        if str_sub.contains_key(&atom) || atom & PATH_VAR_TAG == 0 {
            continue;
        }
        let Some((offset, steps)) = decode_path(atom) else {
            continue;
        };
        let Some(Sym::Str(value)) = resolve_literal_base(bases, offset, &steps) else {
            continue;
        };
        let origin = str_origin(&value)?;
        insert_str_origin(str_sub, atom, origin)?;
        insert_sym_sub(sym_sub, atom, Sym::Str(value))?;
    }
    Some(())
}

fn instantiate_template_sym(
    template: &Sym,
    initial: &Sym,
    caller: &Sym,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    sym_sub: &BTreeMap<LinVar, Sym>,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    if template == initial {
        return Some(caller.clone());
    }
    match template {
        Sym::Int(lin) => Some(Sym::Int(instantiate_lin_synthetic(lin, int_sub, syn)?)),
        Sym::Bool(bf) => Some(Sym::Bool(instantiate_bf_synthetic(
            bf, int_sub, bool_sub, syn,
        )?)),
        Sym::Struct(ts) => {
            let (Sym::Struct(is), Sym::Struct(cs)) = (initial, caller) else {
                return None;
            };
            if ts.fields.len() != is.fields.len() || ts.fields.len() != cs.fields.len() {
                return None;
            }
            let mut fields = Vec::with_capacity(ts.fields.len());
            for ((tf, inf), cf) in ts.fields.iter().zip(&is.fields).zip(&cs.fields) {
                match (tf, inf, cf) {
                    (None, _, _) => fields.push(None),
                    (Some(tf), Some(inf), Some(cf)) => fields.push(Some(instantiate_template_sym(
                        tf, inf, cf, int_sub, bool_sub, str_sub, sym_sub, syn,
                    )?)),
                    _ => return None,
                }
            }
            Some(Sym::Struct(StructVal { fields }))
        }
        Sym::Enum(te) => instantiate_enum_value(te, int_sub, bool_sub, str_sub, sym_sub, syn),
        Sym::Str(value) => {
            let (Sym::Str(initial_str), Sym::Str(caller_str)) = (initial, caller) else {
                return None;
            };
            Some(Sym::Str(instantiate_str_template(
                value,
                initial_str,
                caller_str,
                int_sub,
                str_sub,
                syn,
            )?))
        }
        Sym::List(list) => instantiate_list_template(
            list, initial, caller, int_sub, bool_sub, str_sub, sym_sub, syn,
        ),
        Sym::Vector(value) => {
            let (Sym::Vector(initial_vec), Sym::Vector(caller_vec)) = (initial, caller) else {
                return None;
            };
            if value.items.len() != initial_vec.items.len()
                || value.items.len() != caller_vec.items.len()
            {
                return None;
            }
            let mut items = Vec::with_capacity(value.items.len());
            for ((item, initial_item), caller_item) in value
                .items
                .iter()
                .zip(&initial_vec.items)
                .zip(&caller_vec.items)
            {
                match (item, initial_item, caller_item) {
                    (None, _, _) => items.push(None),
                    (Some(item), Some(initial_item), Some(caller_item)) => {
                        items.push(Some(instantiate_template_sym(
                            item,
                            initial_item,
                            caller_item,
                            int_sub,
                            bool_sub,
                            str_sub,
                            sym_sub,
                            syn,
                        )?));
                    }
                    _ => return None,
                }
            }
            Some(Sym::Vector(VectorVal { items }))
        }
    }
}

fn instantiate_str_template(
    template: &StrVal,
    initial: &StrVal,
    caller: &StrVal,
    int_sub: &BTreeMap<LinVar, Lin>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    syn: &mut SyntheticVars<'_>,
) -> Option<StrVal> {
    if template == initial {
        return Some(caller.clone());
    }
    instantiate_str_value(template, int_sub, str_sub, syn)
}

fn instantiate_str_value(
    template: &StrVal,
    int_sub: &BTreeMap<LinVar, Lin>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    syn: &mut SyntheticVars<'_>,
) -> Option<StrVal> {
    if template.content.is_some() {
        if template.origin.is_some() || template.len.constant_value().is_none() {
            return None;
        }
        return Some(template.clone());
    }
    let origin = template.origin.as_ref()?;
    let len = instantiate_lin_synthetic(&template.len, int_sub, syn)?;
    let origin = instantiate_str_origin(origin, str_sub, syn)?;
    Some(str_val_from_origin(len, origin))
}

fn instantiate_str_origin(
    origin: &StrOrigin,
    str_sub: &BTreeMap<u64, StrOrigin>,
    syn: &mut SyntheticVars<'_>,
) -> Option<StrOrigin> {
    match origin {
        StrOrigin::Atom(atom) => match str_sub.get(atom) {
            Some(mapped) => Some(mapped.clone()),
            None => Some(syn.atom_origin(*atom)),
        },
        StrOrigin::Lit(text) => Some(StrOrigin::Lit(text.clone())),
        StrOrigin::Concat(parts) => {
            let mut out = Vec::new();
            for part in parts {
                let part = instantiate_str_origin(part, str_sub, syn)?;
                push_str_origin(&mut out, part);
            }
            Some(origin_from_pieces(&out))
        }
    }
}

fn str_val_from_origin(len: Lin, origin: StrOrigin) -> StrVal {
    if let StrOrigin::Lit(text) = &origin
        && len.constant_value() == Some(text.len() as i128)
        && text.len() <= STR_CONTENT_CAP
    {
        return StrVal {
            len,
            content: Some(text.clone()),
            origin: None,
        };
    }
    StrVal {
        len,
        content: None,
        origin: Some(origin),
    }
}

fn literal_list_base<'a>(
    list: &ListVal,
    sym_sub: &'a BTreeMap<LinVar, Sym>,
) -> Result<Option<&'a ListVal>, ()> {
    let Some(var) = single_lin_var(&list.len) else {
        return Ok(None);
    };
    if var & LENGTH_VAR_TAG == 0 {
        return Ok(None);
    }
    let raw = var & !LENGTH_VAR_TAG;
    let Some(Sym::List(base)) = sym_sub.get(&raw) else {
        return Ok(None);
    };
    if base.items.is_none() || base.symbolic_havoc || !base.symbolic_writes.is_empty() {
        return Ok(None);
    }
    Ok(Some(base))
}

/// Apply one constant-index write to a modeled list, updating literal items
/// or the constant writes map (D165). D194 allows mixed constant and symbolic
/// writes when every possibly aliasing entry stores the same value.
fn apply_constant_list_write(
    list: &ListVal,
    index: usize,
    value: Sym,
    context: Option<&BF>,
    fresh: &mut Fresh,
) -> Option<Sym> {
    if list.symbolic_havoc || !constant_key_compatible(list, index, &value, context) {
        return None;
    }
    let mut out = list.clone();
    if let Some(items) = &mut out.items {
        let slot = items.get_mut(index)?;
        *slot = Some(value);
    } else {
        out.writes.insert(index, value);
    }
    invalidate_symbolic_reads(fresh, &out);
    Some(Sym::List(out))
}

/// Apply a template list value whose path identity resolves to a literal
/// caller list, preserving the caller's modeled literal elements (D162).
fn instantiate_literal_list(
    list: &ListVal,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    sym_sub: &BTreeMap<LinVar, Sym>,
    syn: &mut SyntheticVars<'_>,
) -> Result<Option<Sym>, ()> {
    let Some(base) = literal_list_base(list, sym_sub)? else {
        return Ok(None);
    };
    let mut out = base.clone();
    if !list.symbolic_writes.is_empty() {
        // D184: multiple symbolic-index writes transfer onto a literal caller
        // list only when every instantiated index is a distinct non-negative
        // constant within the literal items. D194 also applies compatible
        // constant writes from the same template.
        if list.symbolic_havoc {
            return Err(());
        }
        let mut written = BTreeMap::new();
        for (&index, value) in &list.writes {
            let value =
                instantiate_new_sym(value, int_sub, bool_sub, str_sub, sym_sub, syn).ok_or(())?;
            let items = out.items.as_mut().ok_or(())?;
            let slot = items.get_mut(index).ok_or(())?;
            *slot = Some(value.clone());
            written.insert(index, value);
        }
        let mut seen = BTreeSet::new();
        for (template_index, template_value) in &list.symbolic_writes {
            let index = instantiate_lin(template_index, int_sub).ok_or(())?;
            let value =
                instantiate_new_sym(template_value, int_sub, bool_sub, str_sub, sym_sub, syn)
                    .ok_or(())?;
            let Some(constant) = index.constant_value() else {
                return Err(());
            };
            if constant < 0 {
                return Err(());
            }
            let index = usize::try_from(constant).map_err(|_| ())?;
            if let Some(existing) = written.get(&index) {
                if existing != &value {
                    return Err(());
                }
            } else if !seen.insert(index) {
                return Err(());
            }
            let items = out.items.as_mut().ok_or(())?;
            let slot = items.get_mut(index).ok_or(())?;
            *slot = Some(value.clone());
            written.insert(index, value);
        }
        return Ok(Some(Sym::List(out)));
    }
    if list.symbolic_havoc {
        return Err(());
    }
    for (&index, value) in &list.writes {
        let new_value =
            instantiate_new_sym(value, int_sub, bool_sub, str_sub, sym_sub, syn).ok_or(())?;
        let items = out.items.as_mut().ok_or(())?;
        let slot = items.get_mut(index).ok_or(())?;
        *slot = Some(new_value);
    }
    Ok(Some(Sym::List(out)))
}

fn instantiate_list_template(
    template: &ListVal,
    initial: &Sym,
    caller: &Sym,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    sym_sub: &BTreeMap<LinVar, Sym>,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    if template.items.is_some() {
        return instantiate_static_list(template, int_sub, bool_sub, str_sub, sym_sub, syn);
    }
    match instantiate_literal_list(template, int_sub, bool_sub, str_sub, sym_sub, syn) {
        Ok(Some(sym)) => return Some(sym),
        Err(()) => return None,
        Ok(None) => {}
    }
    let (Sym::List(ilist), Sym::List(clist)) = (initial, caller) else {
        return None;
    };
    if template.symbolic_havoc {
        return None;
    }
    if template.len != ilist.len {
        // D157: a changed length means the callee replaced the list value
        // (for example assigning another list parameter); instantiate the
        // replacement list as a fresh value instead of composing writes into
        // the caller's original list.
        return instantiate_list_value(template, int_sub, bool_sub, str_sub, sym_sub, syn);
    }
    let mut base_caller = clist.clone();
    if template.symbolic_writes.is_empty() {
        if base_caller.symbolic_havoc {
            return None;
        }
        for (&index, value) in &template.writes {
            let new_value = instantiate_new_sym(value, int_sub, bool_sub, str_sub, sym_sub, syn)?;
            if let Some(items) = &mut base_caller.items {
                let slot = items.get_mut(index)?;
                *slot = Some(new_value);
            } else {
                if !constant_key_compatible(&base_caller, index, &new_value, syn.context.as_ref()) {
                    return None;
                }
                base_caller.writes.insert(index, new_value);
            }
        }
        return Some(Sym::List(base_caller));
    }
    // D194: a mixed template may also carry constant writes alongside
    // compatible symbolic writes. Nested initial-element pairing remains
    // conservative for mixed templates.
    if !template.writes.is_empty() {
        if !template.symbolic_initial.is_empty() || base_caller.symbolic_havoc {
            return None;
        }
        for (&index, value) in &template.writes {
            let new_value = instantiate_new_sym(value, int_sub, bool_sub, str_sub, sym_sub, syn)?;
            if let Some(items) = &mut base_caller.items {
                let slot = items.get_mut(index)?;
                *slot = Some(new_value);
            } else {
                if !constant_key_compatible(&base_caller, index, &new_value, syn.context.as_ref()) {
                    return None;
                }
                base_caller.writes.insert(index, new_value);
            }
        }
    }
    let clist = &base_caller;
    // D154: a single exact symbolic-index write transfers only onto a
    // parameter-backed caller list, including an update of the
    // same already-tracked symbolic key (D142). D165: when substitution
    // makes the index constant, it becomes an ordinary constant write on a
    // caller list (literal or parameter-backed). D184 transfers
    // multiple symbolic-index writes when all instantiated keys are
    // non-constant, pairwise distinct, and disjoint from previously
    // tracked caller keys by nonzero constant offsets.
    if template.symbolic_writes.len() == 1 {
        let (template_index, template_value) = template.symbolic_writes.iter().next()?;
        let index = instantiate_lin(template_index, int_sub)?;
        let caller_initial = seed_symbolic_initial(template, template_index, clist, &index, syn);
        let value = instantiate_new_sym(template_value, int_sub, bool_sub, str_sub, sym_sub, syn)?;
        if let Some(constant) = index.constant_value() {
            if constant < 0 {
                return None;
            }
            let index = usize::try_from(constant).ok()?;
            return apply_constant_list_write(clist, index, value, syn.context.as_ref(), syn.fresh);
        }
        if clist.items.is_some() || clist.symbolic_havoc {
            return None;
        }
        let mut out = clist.clone();
        let had_write = out.symbolic_writes.contains_key(&index);
        if !symbolic_key_compatible(&out, &index, &value, syn.context.as_ref()) {
            return None;
        }
        out.symbolic_writes.insert(index.clone(), value);
        if !had_write
            && !out.symbolic_initial.contains_key(&index)
            && let Some(initial) = caller_initial
        {
            out.symbolic_initial.insert(index, initial);
        }
        return Some(Sym::List(out));
    }
    if clist.items.is_some() || clist.symbolic_havoc {
        return None;
    }
    let mut instantiated = Vec::with_capacity(template.symbolic_writes.len());
    let mut seen = BTreeSet::new();
    for (template_index, template_value) in &template.symbolic_writes {
        let index = instantiate_lin(template_index, int_sub)?;
        let caller_initial = seed_symbolic_initial(template, template_index, clist, &index, syn);
        let value = instantiate_new_sym(template_value, int_sub, bool_sub, str_sub, sym_sub, syn)?;
        if !seen.insert(index.clone()) {
            return None;
        }
        instantiated.push((index, value, caller_initial));
    }
    if instantiated
        .iter()
        .all(|(index, _, _)| index.constant_value().is_some())
    {
        let mut current = Sym::List(clist.clone());
        for (index, value, _) in instantiated {
            let constant = index.constant_value()?;
            if constant < 0 {
                return None;
            }
            let index = usize::try_from(constant).ok()?;
            let Sym::List(list) = current else {
                return None;
            };
            current =
                apply_constant_list_write(&list, index, value, syn.context.as_ref(), syn.fresh)?;
        }
        return Some(current);
    }
    if instantiated
        .iter()
        .any(|(index, _, _)| index.constant_value().is_some())
    {
        return None;
    }
    let mut out = clist.clone();
    for (index, value, caller_initial) in instantiated {
        let had_write = out.symbolic_writes.contains_key(&index);
        if !symbolic_key_compatible(&out, &index, &value, syn.context.as_ref()) {
            return None;
        }
        out.symbolic_writes.insert(index.clone(), value);
        if !had_write
            && !out.symbolic_initial.contains_key(&index)
            && let Some(initial) = caller_initial
        {
            out.symbolic_initial.insert(index, initial);
        }
    }
    Some(Sym::List(out))
}

fn list_alias_lookup(list: &ListVal, sym_sub: &BTreeMap<LinVar, Sym>) -> Option<Sym> {
    if list.items.is_some()
        || !list.writes.is_empty()
        || !list.symbolic_writes.is_empty()
        || list.symbolic_havoc
    {
        return None;
    }
    let var = single_lin_var(&list.len)?;
    if var & LENGTH_VAR_TAG == 0 {
        return None;
    }
    let raw = var & !LENGTH_VAR_TAG;
    match sym_sub.get(&raw)? {
        sym @ Sym::List(_) => Some(sym.clone()),
        _ => None,
    }
}

fn instantiate_list_value(
    list: &ListVal,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    sym_sub: &BTreeMap<LinVar, Sym>,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    if list.symbolic_havoc {
        return None;
    }
    if let Some(sym) = list_alias_lookup(list, sym_sub) {
        return Some(sym);
    }
    if list.items.is_some() {
        return instantiate_static_list(list, int_sub, bool_sub, str_sub, sym_sub, syn);
    }
    match instantiate_literal_list(list, int_sub, bool_sub, str_sub, sym_sub, syn) {
        Ok(Some(sym)) => return Some(sym),
        Err(()) => return None,
        Ok(None) => {}
    }
    let len = match instantiate_lin(&list.len, int_sub) {
        Some(len) => len,
        // D188/D192: a nested list template stored inside a callee `mut ref`
        // effect can carry an internal fresh-shape identity (for example the
        // inner list of `xs[i][0] = 5`). Materialize it from the paired caller
        // initial element identity when available, otherwise as a fresh
        // tainted caller list identity, so exact writes transfer while
        // arbitrary parts keep dependent counterexamples `unknown`.
        None if fresh_shape_list(&list.len) => {
            let var = single_lin_var(&list.len)?;
            syn.int_var(var)
        }
        None => return None,
    };
    let mut writes = BTreeMap::new();
    for (&index, value) in &list.writes {
        writes.insert(
            index,
            instantiate_new_sym(value, int_sub, bool_sub, str_sub, sym_sub, syn)?,
        );
    }
    let mut symbolic_writes = BTreeMap::new();
    for (index, value) in &list.symbolic_writes {
        let index = instantiate_lin(index, int_sub)?;
        let value = instantiate_new_sym(value, int_sub, bool_sub, str_sub, sym_sub, syn)?;
        if let Some(constant) = index.constant_value() {
            if constant < 0 {
                return None;
            }
            let slot = usize::try_from(constant).ok()?;
            if let Some(existing) = writes.get(&slot) {
                if existing != &value {
                    return None;
                }
            } else {
                writes.insert(slot, value);
            }
        } else if symbolic_writes.insert(index, value).is_some() {
            return None;
        }
    }
    if !writes.is_empty()
        && !symbolic_writes.is_empty()
        && (writes
            .values()
            .chain(symbolic_writes.values())
            .any(|value| symbolic_writes.values().any(|existing| existing != value)))
    {
        return None;
    }
    let sym = Sym::List(ListVal {
        len,
        items: None,
        elem_shape: list.elem_shape.clone(),
        writes,
        symbolic_writes,
        symbolic_havoc: false,
        symbolic_initial: BTreeMap::new(),
        symbolic_partitioned: false,
    });
    Some(sym)
}

fn instantiate_static_list(
    list: &ListVal,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    sym_sub: &BTreeMap<LinVar, Sym>,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    if !list.writes.is_empty() || !list.symbolic_writes.is_empty() || list.symbolic_havoc {
        return None;
    }
    let items = list.items.as_ref()?;
    if list.len.constant_value()? != items.len() as i128 {
        return None;
    }
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(Some(instantiate_new_sym(
            item.as_ref()?,
            int_sub,
            bool_sub,
            str_sub,
            sym_sub,
            syn,
        )?));
    }
    Some(Sym::List(ListVal {
        len: Lin::constant(out.len() as i128),
        items: Some(out),
        elem_shape: None,
        writes: BTreeMap::new(),
        symbolic_writes: BTreeMap::new(),
        symbolic_havoc: false,
        symbolic_initial: BTreeMap::new(),
        symbolic_partitioned: false,
    }))
}

/// Instantiate an enum template (D166): known variants rebuild modeled
/// payloads, while an opaque enum value whose discriminant variable is mapped
/// by `sym_sub` is copied from the caller argument verbatim, preserving its
/// caller-side discriminant and payload identity.
fn instantiate_enum_value(
    te: &EnumVal,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    sym_sub: &BTreeMap<LinVar, Sym>,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    if let Some(variant) = te.variant {
        if te.disc.is_some() {
            return None;
        }
        let mut fields = Vec::with_capacity(te.fields.len());
        for field in &te.fields {
            fields.push(match field {
                Some(sym) => Some(instantiate_new_sym(
                    sym, int_sub, bool_sub, str_sub, sym_sub, syn,
                )?),
                None => None,
            });
        }
        return Some(Sym::Enum(EnumVal {
            variant: Some(variant),
            disc: None,
            fields,
        }));
    }
    if !te.fields.is_empty() {
        return None;
    }
    let var = single_lin_var(te.disc.as_ref()?)?;
    if let Some(sym) = sym_sub.get(&var) {
        return match sym {
            sym @ Sym::Enum(_) => Some(sym.clone()),
            _ => None,
        };
    }
    let mapped = match int_sub.get(&var) {
        Some(mapped) => mapped.clone(),
        None => syn.int_var(var),
    };
    let mapped_var = single_lin_var(&mapped)?;
    Some(Sym::Enum(EnumVal {
        variant: None,
        disc: Some(Lin::var(mapped_var)),
        fields: Vec::new(),
    }))
}

fn instantiate_new_sym(
    template: &Sym,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    sym_sub: &BTreeMap<LinVar, Sym>,
    syn: &mut SyntheticVars<'_>,
) -> Option<Sym> {
    match template {
        Sym::Int(lin) => Some(match instantiate_lin_synthetic(lin, int_sub, syn) {
            Some(lin) => Sym::Int(lin),
            // D189: a multi-field element template carries unmodified sibling
            // fields as callee-internal fresh symbols. Materialize them as
            // tainted fresh caller symbols instead of rejecting the whole
            // effect, so exact assigned fields still transfer while dependent
            // sibling facts stay `unknown`. D190 reuses one synthetic map per
            // template so repeated internal variables keep shared identity.
            None => materialize_fresh_leaf(template, syn),
        }),
        Sym::Bool(bf) => Some(match instantiate_bf_synthetic(bf, int_sub, bool_sub, syn) {
            Some(bf) => Sym::Bool(bf),
            None => materialize_fresh_leaf(template, syn),
        }),
        Sym::Struct(ts) => {
            let mut fields = Vec::with_capacity(ts.fields.len());
            for field in &ts.fields {
                fields.push(match field {
                    Some(sym) => Some(instantiate_new_sym(
                        sym, int_sub, bool_sub, str_sub, sym_sub, syn,
                    )?),
                    None => None,
                });
            }
            Some(Sym::Struct(StructVal { fields }))
        }
        Sym::Enum(te) => {
            match instantiate_enum_value(te, int_sub, bool_sub, str_sub, sym_sub, syn) {
                Some(sym) => Some(sym),
                None => Some(materialize_fresh_leaf(template, syn)),
            }
        }
        Sym::Str(value) => Some(match instantiate_str_value(value, int_sub, str_sub, syn) {
            Some(value) => Sym::Str(value),
            None => materialize_fresh_leaf(template, syn),
        }),
        Sym::List(list) => instantiate_list_value(list, int_sub, bool_sub, str_sub, sym_sub, syn),
        Sym::Vector(value) => {
            let mut items = Vec::with_capacity(value.items.len());
            for item in &value.items {
                items.push(match item {
                    Some(item) => Some(instantiate_new_sym(
                        item, int_sub, bool_sub, str_sub, sym_sub, syn,
                    )?),
                    None => None,
                });
            }
            Some(Sym::Vector(VectorVal { items }))
        }
    }
}

/// Materialize an unmapped callee-internal leaf value as a fresh arbitrary
/// caller symbol and taint it so dependent counterexamples stay `unknown`
/// (D189).
fn materialize_fresh_leaf(template: &Sym, syn: &mut SyntheticVars<'_>) -> Sym {
    let sym = syn.fresh.fresh_like(template);
    syn.fresh.taint_sym(&sym);
    sym
}

fn instantiate_lin(lin: &Lin, int_sub: &BTreeMap<LinVar, Lin>) -> Option<Lin> {
    let mut out = Lin::constant(lin.constant);
    for (&var, &coef) in &lin.coeffs {
        let caller = int_sub.get(&var)?;
        out = out.add(&caller.scale(coef)?)?;
    }
    Some(out)
}

/// Strictly instantiate a condition BF template over mapped parameter
/// variables only (D233); unmapped internal/opaque variables reject the case
/// instead of introducing fresh abstraction variables.
/// Check that a summary path condition uses only mapped scalar variables and
/// interned opaque string-content predicates (D237).
fn bf_condition_marshallable(
    bf: &BF,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    opaque_ids: &BTreeSet<LinVar>,
) -> bool {
    match bf {
        BF::Const(_) => true,
        BF::Var(id) => {
            bool_sub.contains_key(id) || (*id & OPAQUE_VAR_TAG != 0 && opaque_ids.contains(id))
        }
        BF::Le(lin) => instantiate_lin(lin, int_sub).is_some(),
        BF::And(values) | BF::Or(values) => values
            .iter()
            .all(|value| bf_condition_marshallable(value, int_sub, bool_sub, opaque_ids)),
        BF::Not(inner) => bf_condition_marshallable(inner, int_sub, bool_sub, opaque_ids),
    }
}

/// Substitute template string-origin atoms through the parameter/path origin
/// map (D237). Literals pass through and concatenations are re-normalized.
fn substitute_str_origin(
    origin: &StrOrigin,
    str_sub: &BTreeMap<u64, StrOrigin>,
) -> Option<StrOrigin> {
    match origin {
        StrOrigin::Atom(atom) => str_sub.get(atom).cloned(),
        StrOrigin::Lit(_) => Some(origin.clone()),
        StrOrigin::Concat(parts) => {
            let mut out = Vec::new();
            for part in parts {
                push_str_origin(&mut out, substitute_str_origin(part, str_sub)?);
            }
            Some(origin_from_pieces(&out))
        }
    }
}

/// Instantiate a summary path condition, mapping scalar/length variables and
/// rebuilding opaque string-content predicates against caller origins (D237).
fn instantiate_bf_with_fresh(
    bf: &BF,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    str_sub: &BTreeMap<u64, StrOrigin>,
    opaque_predicates: &BTreeMap<LinVar, (StrOrigin, StrOrigin)>,
    fresh: &mut Fresh,
) -> Option<BF> {
    Some(match bf {
        BF::Const(value) => BF::Const(*value),
        BF::Var(id) => {
            if let Some(mapped) = bool_sub.get(id) {
                mapped.clone()
            } else if *id & OPAQUE_VAR_TAG != 0 {
                let (left, right) = opaque_predicates.get(id)?;
                let left = substitute_str_origin(left, str_sub)?;
                let right = substitute_str_origin(right, str_sub)?;
                fresh.str_equality_predicate(&left, &right)
            } else {
                return None;
            }
        }
        BF::Le(lin) => bf_le(instantiate_lin(lin, int_sub)?),
        BF::And(values) => {
            let mut out = Vec::with_capacity(values.len());
            for value in values {
                out.push(instantiate_bf_with_fresh(
                    value,
                    int_sub,
                    bool_sub,
                    str_sub,
                    opaque_predicates,
                    fresh,
                )?);
            }
            bf_and(out)
        }
        BF::Or(values) => {
            let mut out = Vec::with_capacity(values.len());
            for value in values {
                out.push(instantiate_bf_with_fresh(
                    value,
                    int_sub,
                    bool_sub,
                    str_sub,
                    opaque_predicates,
                    fresh,
                )?);
            }
            bf_or(out)
        }
        BF::Not(inner) => bf_not(instantiate_bf_with_fresh(
            inner,
            int_sub,
            bool_sub,
            str_sub,
            opaque_predicates,
            fresh,
        )?),
    })
}

/// Instantiate branching `mut ref` effect cases into a fresh final value with
/// `condition_i => final == value_i` facts (D234). Any non-marshallable
/// condition, tainted/internal template, or unsupported final shape returns
/// `None` so the caller falls back to the D168 tainted havoc.
fn instantiate_mut_ref_cases(
    initial: &Sym,
    cases: &[MutRefCase],
    caller: &Sym,
    param_syms: &BTreeMap<u32, Sym>,
    opaque_predicates: &BTreeMap<LinVar, (StrOrigin, StrOrigin)>,
    enum_payloads: &BTreeMap<(Lin, u32, usize), Option<Sym>>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    if cases.is_empty() {
        return None;
    }
    let mut staged_bounds = Vec::new();
    let mut instantiated = Vec::with_capacity(cases.len());
    for case in cases {
        let mut maps = build_condition_template_maps(
            &case.template,
            &case.condition,
            opaque_predicates,
            Some((initial, caller)),
            param_syms,
        )?;
        extend_enum_payload_caller_maps(enum_payloads, &mut maps, fresh)?;
        let condition = instantiate_bf_with_fresh(
            &case.condition,
            &maps.int_sub,
            &maps.bool_sub,
            &maps.str_sub,
            opaque_predicates,
            fresh,
        )?;
        let vars_before = fresh.symbolic_vars.len();
        let offsets_before = fresh.tainted_list_offsets.len();
        let mut case_bounds = Vec::new();
        let value = instantiate_template_with_maps(
            &case.template,
            initial,
            caller,
            &maps,
            &mut case_bounds,
            fresh,
            context,
        )?;
        if fresh.symbolic_vars.len() != vars_before
            || fresh.tainted_list_offsets.len() != offsets_before
        {
            return None;
        }
        staged_bounds.extend(case_bounds);
        instantiated.push((condition, value));
    }
    let result = match fresh.fresh_literal_like(&instantiated[0].1) {
        Some(result) => result,
        None => fresh.fresh_like(caller),
    };
    // D236: terminal states come from an exhaustive control-flow split (for
    // example match arms over an opaque enum discriminant), so at least one
    // case condition holds on every valid call path.
    staged_bounds.push(bf_or(
        instantiated
            .iter()
            .map(|(condition, _)| condition.clone())
            .collect(),
    ));
    for (condition, value) in &instantiated {
        conditional_symbol_equal(&result, value, condition, &mut staged_bounds, fresh)?;
    }
    bounds.extend(staged_bounds);
    Some(result)
}

/// Instantiate branching return cases into a fresh result symbol with
/// `condition_i => result == value_i` facts (D233). Returns `None` if any
/// case cannot be instantiated, allowing the existing arbitrary-result
/// fallback to stay conservative.
fn instantiate_return_cases(
    summary: &FunctionSummary,
    param_syms: &BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    if summary.ret_cases.is_empty() {
        return None;
    }
    let mut staged_bounds = Vec::new();
    let mut conditions = Vec::with_capacity(summary.ret_cases.len());
    let mut values = Vec::with_capacity(summary.ret_cases.len());
    for case in &summary.ret_cases {
        let mut maps = build_condition_template_maps(
            &case.template,
            &case.condition,
            &summary.opaque_predicates,
            None,
            param_syms,
        )?;
        extend_enum_payload_caller_maps(&summary.enum_payloads, &mut maps, fresh)?;
        let condition = instantiate_bf_with_fresh(
            &case.condition,
            &maps.int_sub,
            &maps.bool_sub,
            &maps.str_sub,
            &summary.opaque_predicates,
            fresh,
        )?;
        let value = instantiate_value_template_with_maps(
            &case.template,
            &maps,
            &mut staged_bounds,
            fresh,
            context,
        )?;
        conditions.push(condition);
        values.push(value);
    }
    // D258: materialize a caller result shape compatible with the aggregate
    // case values so conditional equalities can descend into literal list
    // slots. Scalars keep the same fresh-shape fallback behavior.
    let alternatives = values.iter().collect::<Vec<_>>();
    let result = fresh.fresh_literal_union(&alternatives).or_else(|| {
        summary
            .ret_shape
            .as_ref()
            .and_then(|shape| fresh.fresh_for_shape(shape))
    })?;
    for (condition, value) in conditions.iter().zip(&values) {
        conditional_symbol_equal(&result, value, condition, &mut staged_bounds, fresh)?;
    }
    // D236: exhaustive terminal return paths imply at least one case condition.
    staged_bounds.push(bf_or(conditions));
    bounds.extend(staged_bounds);
    Some(result)
}

/// Instantiate a linear template, allocating shared fresh tainted caller
/// variables for unmapped callee-internal variables (D190).
fn instantiate_lin_synthetic(
    lin: &Lin,
    int_sub: &BTreeMap<LinVar, Lin>,
    syn: &mut SyntheticVars<'_>,
) -> Option<Lin> {
    let mut out = Lin::constant(lin.constant);
    for (&var, &coef) in &lin.coeffs {
        let caller = match int_sub.get(&var) {
            Some(mapped) => mapped.clone(),
            None => syn.int_var(var),
        };
        out = out.add(&caller.scale(coef)?)?;
    }
    Some(out)
}

/// Instantiate a boolean template with shared fresh tainted caller variables
/// for unmapped internal variables (D190).
fn instantiate_bf_synthetic(
    bf: &BF,
    int_sub: &BTreeMap<LinVar, Lin>,
    bool_sub: &BTreeMap<LinVar, BF>,
    syn: &mut SyntheticVars<'_>,
) -> Option<BF> {
    Some(match bf {
        BF::Const(value) => BF::Const(*value),
        BF::Var(id) => match bool_sub.get(id) {
            Some(mapped) => mapped.clone(),
            None => syn.bool_var(*id),
        },
        BF::Le(lin) => bf_le(instantiate_lin_synthetic(lin, int_sub, syn)?),
        BF::And(values) => {
            let mut out = Vec::with_capacity(values.len());
            for value in values {
                out.push(instantiate_bf_synthetic(value, int_sub, bool_sub, syn)?);
            }
            bf_and(out)
        }
        BF::Or(values) => {
            let mut out = Vec::with_capacity(values.len());
            for value in values {
                out.push(instantiate_bf_synthetic(value, int_sub, bool_sub, syn)?);
            }
            bf_or(out)
        }
        BF::Not(inner) => bf_not(instantiate_bf_synthetic(inner, int_sub, bool_sub, syn)?),
    })
}

struct PreparedCall {
    result: Option<Sym>,
    updates: Vec<(u32, Sym)>,
}

/// Evaluate a summarized call's argument symbols, `requires` clauses on the
/// pre-call state, scalar `mut ref` effects, optional tainted result, and
/// `ensures` clauses on the post-call state (D148/D149).
fn prepare_summary_call(
    summary: &FunctionSummary,
    args: &[Expr],
    env: &mut BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    want_result: bool,
    context: Option<&BF>,
) -> Option<PreparedCall> {
    if args.len() != summary.params.len() {
        return None;
    }
    let mut arg_syms = Vec::with_capacity(args.len());
    for arg in args {
        arg_syms.push(eval_expr(arg, env, bounds, fresh, context)?);
    }
    let suffix = suffix_mutated_locals(args, &fresh.mut_ref_sites);
    for (index, arg) in args.iter().enumerate() {
        arg_syms[index] =
            refresh_deferred_local(arg, &suffix[index], env, arg_syms[index].clone())?;
    }
    let arg_locals: Vec<Option<u32>> = args
        .iter()
        .map(|arg| match &arg.kind {
            ExprKind::Local(local) => Some(*local as u32),
            _ => None,
        })
        .collect();
    prepare_summary_call_with_args(
        summary,
        &arg_syms,
        &arg_locals,
        bounds,
        fresh,
        want_result,
        context,
    )
}

/// Call-summary evaluation over already-evaluated argument symbols (D170);
/// `arg_locals` identifies caller locals for `mut ref` writeback. Reverse
/// operator calls use this to evaluate the left operand before the receiver
/// while still mapping callee parameters in receiver-first order.
fn prepare_summary_call_with_args(
    summary: &FunctionSummary,
    arg_syms: &[Sym],
    arg_locals: &[Option<u32>],
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    want_result: bool,
    caller_context: Option<&BF>,
) -> Option<PreparedCall> {
    if arg_syms.len() != summary.params.len() || arg_locals.len() != summary.params.len() {
        return None;
    }
    let args_tainted = arg_syms.iter().any(|sym| fresh.sym_tainted(sym));
    let pre_call: BTreeMap<u32, Sym> = summary
        .params
        .iter()
        .copied()
        .zip(arg_syms.iter().cloned())
        .collect();
    let mut requires_env = pre_call.clone();
    let mut post_callee = pre_call.clone();
    let mut updates: Vec<(u32, Sym)> = Vec::new();
    let mut exact_effects = true;
    // D196: evaluate callee `requires` before effect instantiation so the
    // assumed preconditions (together with caller argument bounds) form the
    // proof context used to prove template write keys disjoint.
    for clause in &summary.requires {
        let mut clause_bounds = Vec::new();
        let may_mutate = expr_may_mutate_locals(clause, &fresh.mut_ref_sites);
        match eval_expr(
            clause,
            &mut requires_env,
            &mut clause_bounds,
            fresh,
            caller_context,
        ) {
            Some(Sym::Bool(bf)) => {
                bounds.extend(clause_bounds);
                bounds.push(bf);
            }
            _ => {
                // D178: requires side effects at call sites are part of the
                // callee effect summary; a failed mutating clause must not be
                // ignored against a stale environment.
                if may_mutate {
                    return None;
                }
            }
        }
    }
    let mut context_parts = Vec::new();
    if let Some(caller_context) = caller_context {
        context_parts.push(caller_context.clone());
    }
    if !bounds.is_empty() {
        context_parts.push(bf_and(bounds.clone()));
    }
    let effect_context = bf_and(context_parts);
    for param in &summary.mut_ref_params {
        let arg_index = summary.params.iter().position(|id| id == param)?;
        let caller = pre_call.get(param)?.clone();
        let effect = summary.mut_effects.get(param);
        if matches!(effect, Some(MutRefEffect::Preserved)) {
            continue;
        }
        let local = arg_locals.get(arg_index).copied().flatten()?;
        let value = match effect {
            Some(MutRefEffect::Template { template, initial }) => instantiate_template(
                template,
                initial,
                &caller,
                &pre_call,
                bounds,
                fresh,
                Some(&effect_context),
            ),
            Some(MutRefEffect::Cases { initial, cases }) => instantiate_mut_ref_cases(
                initial,
                cases,
                &caller,
                &pre_call,
                &summary.opaque_predicates,
                &summary.enum_payloads,
                bounds,
                fresh,
                Some(&effect_context),
            ),
            Some(MutRefEffect::Preserved) | None => None,
        };
        let value = match value {
            Some(value) => value,
            None => {
                // D168: an effect that is unknown or cannot be instantiated
                // (for example a branching or fresh-result callee) still lets
                // the call return normally; conservatively havoc the mutated
                // argument with a tainted fresh value so unaffected facts and
                // tautologies can prove while dependent counterexamples stay
                // `unknown`.
                exact_effects = false;
                let value = fresh.fresh_like(&caller);
                fresh.taint_sym(&value);
                value
            }
        };
        if args_tainted {
            fresh.taint_sym(&value);
        }
        post_callee.insert(*param, value.clone());
        updates.push((local, value));
    }
    let result = if want_result {
        let result = if let Some(result) = summary.ret_template.as_ref().and_then(|template| {
            instantiate_value_template(template, &pre_call, bounds, fresh, Some(&effect_context))
        }) {
            result
        } else if let Some(result) =
            instantiate_return_cases(summary, &pre_call, bounds, fresh, Some(&effect_context))
        {
            result
        } else {
            let result = fresh.fresh_for_shape(summary.ret_shape.as_ref()?)?;
            fresh.taint_sym(&result);
            result
        };
        if args_tainted {
            fresh.taint_sym(&result);
        }
        if let Some(result_local) = summary.result_local {
            post_callee.insert(result_local, result.clone());
        }
        Some(result)
    } else {
        None
    };
    for clause in &summary.ensures {
        if !exact_effects {
            // Postconditions may relate the mutated parameter to its pre-call
            // value, which the havoc fallback no longer preserves.
            break;
        }
        if !want_result
            && summary
                .result_local
                .is_some_and(|result| expr_mentions_local(clause, result))
        {
            continue;
        }
        let mut clause_bounds = Vec::new();
        let may_mutate = expr_may_mutate_locals(clause, &fresh.mut_ref_sites);
        match eval_expr(
            clause,
            &mut post_callee,
            &mut clause_bounds,
            fresh,
            caller_context,
        ) {
            Some(Sym::Bool(bf)) => {
                bounds.extend(clause_bounds);
                bounds.push(bf);
            }
            _ => {
                if may_mutate {
                    return None;
                }
            }
        }
    }
    Some(PreparedCall { result, updates })
}

/// Evaluate a function-call expression statement through its call summary
/// (D144/D146/D148). Callee `requires` are assumed on non-trapping paths,
/// scalar `mut ref` effects update caller locals, and clauses that mention the
/// discarded result are skipped so the ignored result cannot taint later
/// proofs.
fn eval_statement_call(
    id: FunctionId,
    args: &[Expr],
    env: &mut BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<()> {
    let summary = fresh.summaries.get(&(id as u32))?.clone();
    let prepared = prepare_summary_call(&summary, args, env, bounds, fresh, false, context)?;
    for (local, value) in prepared.updates {
        env.insert(local, value);
    }
    Some(())
}

fn expr_mentions_local(expr: &Expr, id: u32) -> bool {
    match &expr.kind {
        ExprKind::Local(local) => *local == id,
        ExprKind::Unary { expr, .. }
        | ExprKind::Clone { expr }
        | ExprKind::IsVariant { value: expr, .. } => expr_mentions_local(expr, id),
        ExprKind::Binary { lhs, rhs, .. } => {
            expr_mentions_local(lhs, id) || expr_mentions_local(rhs, id)
        }
        ExprKind::Call { args, .. } => args.iter().any(|arg| expr_mentions_local(arg, id)),
        ExprKind::ReverseCall {
            receiver, operand, ..
        }
        | ExprKind::ShortCircuitReverseCall {
            receiver, operand, ..
        }
        | ExprKind::ShortCircuitForwardCall {
            receiver, operand, ..
        } => expr_mentions_local(receiver, id) || expr_mentions_local(operand, id),
        ExprKind::Field { base, .. } => expr_mentions_local(base, id),
        ExprKind::Index { base, index } => {
            expr_mentions_local(base, id) || expr_mentions_local(index, id)
        }
        ExprKind::ListLit(items) | ExprKind::TupleLit(items) => {
            items.iter().any(|item| expr_mentions_local(item, id))
        }
        ExprKind::StructLit { fields, .. } | ExprKind::EnumLit { fields, .. } => {
            fields.iter().any(|field| expr_mentions_local(field, id))
        }
        ExprKind::Int(_) | ExprKind::Bool(_) | ExprKind::Str(_) => false,
    }
}

fn leaf_symbol(ty: &Ty, var: LinVar) -> Option<Sym> {
    match ty {
        Ty::Int => Some(Sym::Int(Lin::var(var))),
        Ty::Bool => Some(Sym::Bool(BF::Var(var))),
        Ty::Str => Some(Sym::Str(StrVal {
            len: Lin::length_var(var),
            content: None,
            origin: Some(StrOrigin::Atom(var)),
        })),
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => Some(Sym::Enum(EnumVal {
            variant: None,
            disc: Some(Lin::var(var)),
            fields: Vec::new(),
        })),
        _ => None,
    }
}

fn field_shape(ty: &Ty, defs: TypeDefs<'_>, path_budget: usize) -> Option<FieldShape> {
    match ty {
        Ty::Int | Ty::Bool | Ty::Str | Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
            Some(FieldShape::Leaf(ty.clone()))
        }
        Ty::List(inner) => {
            if path_budget == 0 {
                return None;
            }
            Some(FieldShape::List(Box::new(field_shape(
                inner,
                defs,
                path_budget - 1,
            )?)))
        }
        Ty::Struct(name) => {
            if path_budget == 0 {
                return None;
            }
            let fields = defs
                .struct_def(name)?
                .fields
                .iter()
                .map(|field| field_shape(&field.ty, defs, path_budget - 1))
                .collect::<Option<Vec<_>>>()?;
            Some(FieldShape::Struct(fields))
        }
        Ty::Tuple(elems) => {
            if path_budget == 0 {
                return None;
            }
            let fields = elems
                .iter()
                .map(|elem| field_shape(elem, defs, path_budget - 1))
                .collect::<Option<Vec<_>>>()?;
            Some(FieldShape::Struct(fields))
        }
        _ => None,
    }
}

fn elem_shape_for_ty(ty: &Ty, defs: TypeDefs<'_>) -> Option<FieldShape> {
    field_shape(ty, defs, PATH_MAX_STEPS)
}

fn shape_value(shape: &FieldShape, path: LinVar) -> Option<Sym> {
    match shape {
        FieldShape::Leaf(ty) => leaf_symbol(ty, path),
        FieldShape::List(inner) => Some(Sym::List(ListVal {
            len: Lin::length_var(path),
            items: None,
            elem_shape: Some((**inner).clone()),
            writes: BTreeMap::new(),
            symbolic_writes: BTreeMap::new(),
            symbolic_havoc: false,
            symbolic_initial: BTreeMap::new(),
            symbolic_partitioned: false,
        })),
        FieldShape::Struct(fields) => {
            let mut out = Vec::with_capacity(fields.len());
            for (index, field) in fields.iter().enumerate() {
                let step = PathStep::Field(u32::try_from(index).ok()?);
                let child = path_append(path, step)?;
                out.push(Some(shape_value(field, child)?));
            }
            Some(Sym::Struct(StructVal { fields: out }))
        }
    }
}

/// Deterministic field/element symbols for a struct parameter rooted at a
/// per-parameter path offset (D160), so struct-field list elements have stable
/// identities that survive copying and summary transfer.
fn deterministic_param_sym(
    ty: &Ty,
    path: LinVar,
    defs: TypeDefs<'_>,
    budget: usize,
) -> Option<Sym> {
    match ty {
        Ty::Int => Some(Sym::Int(Lin::var(path))),
        Ty::Bool => Some(Sym::Bool(BF::Var(path))),
        Ty::Str => Some(Sym::Str(StrVal {
            len: Lin::length_var(path),
            content: None,
            origin: Some(StrOrigin::Atom(path)),
        })),
        Ty::List(inner) => Some(Sym::List(ListVal {
            len: Lin::length_var(path),
            items: None,
            elem_shape: elem_shape_for_ty(inner, defs),
            writes: BTreeMap::new(),
            symbolic_writes: BTreeMap::new(),
            symbolic_havoc: false,
            symbolic_initial: BTreeMap::new(),
            symbolic_partitioned: false,
        })),
        Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => leaf_symbol(ty, path),
        Ty::Struct(name) => {
            if budget == 0 {
                return None;
            }
            let def = defs.struct_def(name)?;
            let mut fields = Vec::with_capacity(def.fields.len());
            for (index, field) in def.fields.iter().enumerate() {
                let step = PathStep::Field(u32::try_from(index).ok()?);
                let child = path_append(path, step)?;
                fields.push(deterministic_param_sym(&field.ty, child, defs, budget - 1));
            }
            Some(Sym::Struct(StructVal { fields }))
        }
        Ty::Tuple(elems) => {
            if budget == 0 {
                return None;
            }
            let mut fields = Vec::with_capacity(elems.len());
            for (index, elem) in elems.iter().enumerate() {
                let step = PathStep::Field(u32::try_from(index).ok()?);
                let child = path_append(path, step)?;
                fields.push(deterministic_param_sym(elem, child, defs, budget - 1));
            }
            Some(Sym::Struct(StructVal { fields }))
        }
        _ => None,
    }
}

fn list_param_elem_value(list: &ListVal, var: LinVar) -> Option<Sym> {
    let shape = list.elem_shape.as_ref()?;
    shape_value(shape, var)
}

fn list_param_elem_var(len: &Lin, index: usize) -> Option<LinVar> {
    if len.constant != 0 || len.coeffs.len() != 1 {
        return None;
    }
    let (&var_id, &coef) = len.coeffs.iter().next()?;
    if coef != 1 || var_id & LENGTH_VAR_TAG == 0 {
        return None;
    }
    let index = u32::try_from(index).ok()?;
    let raw = var_id & !LENGTH_VAR_TAG;
    if raw & PATH_VAR_TAG != 0 {
        return path_append(raw, PathStep::Index(index));
    }
    let raw = u32::try_from(raw).ok()?;
    let param = raw.checked_sub(LIST_LEN_BASE)?;
    if param >= LIST_PARAM_MAX || index >= LIST_INDEX_MAX {
        return None;
    }
    let offset = param.checked_mul(LIST_INDEX_MAX)?.checked_add(index)?;
    path_id(offset, &[])
}

fn list_base_offset(len: &Lin) -> Option<u32> {
    let var = single_lin_var(len)?;
    if var & LENGTH_VAR_TAG == 0 {
        return None;
    }
    let raw = var & !LENGTH_VAR_TAG;
    decode_path(raw).map(|(offset, _)| offset)
}

fn collect_list_offsets(sym: &Sym, out: &mut BTreeSet<u32>) {
    match sym {
        Sym::List(list) => {
            if let Some(offset) = list_base_offset(&list.len) {
                out.insert(offset);
            }
            if let Some(items) = &list.items {
                for item in items.iter().flatten() {
                    collect_list_offsets(item, out);
                }
            }
            for value in list.writes.values() {
                collect_list_offsets(value, out);
            }
            for value in list.symbolic_writes.values() {
                collect_list_offsets(value, out);
            }
        }
        Sym::Struct(container) => {
            for field in container.fields.iter().flatten() {
                collect_list_offsets(field, out);
            }
        }
        Sym::Enum(value) => {
            for field in value.fields.iter().flatten() {
                collect_list_offsets(field, out);
            }
        }
        Sym::Int(_) | Sym::Bool(_) | Sym::Str(_) => {}
        Sym::Vector(value) => {
            for item in value.items.iter().flatten() {
                collect_list_offsets(item, out);
            }
        }
    }
}

/// Stable identity for a parameter/nested/deterministic parameter-backed list
/// whose modeled length is one tagged variable (D141).
fn list_symbolic_base(len: &Lin) -> Option<LinVar> {
    if len.constant != 0 || len.coeffs.len() != 1 {
        return None;
    }
    let (&var_id, &coef) = len.coeffs.iter().next()?;
    if coef != 1 || var_id & LENGTH_VAR_TAG == 0 {
        return None;
    }
    Some(var_id & !LENGTH_VAR_TAG)
}

/// Freshly created list value from a modeled shape/parameter element whose
/// length is an arbitrary fresh variable instead of a path/parameter identity
/// (D182). Such lists cannot produce deterministic element symbols, but exact
/// constant-index writes are representable in the `writes` map.
fn fresh_shape_list(len: &Lin) -> bool {
    if len.constant != 0 || len.coeffs.len() != 1 {
        return false;
    }
    let Some((&var_id, &coef)) = len.coeffs.iter().next() else {
        return false;
    };
    if coef != 1 || var_id & LENGTH_VAR_TAG == 0 {
        return false;
    }
    let raw = var_id & !LENGTH_VAR_TAG;
    if raw & PATH_VAR_TAG != 0 {
        return false;
    }
    let Ok(raw) = u32::try_from(raw) else {
        return false;
    };
    !(raw >= LIST_LEN_BASE && raw - LIST_LEN_BASE < LIST_PARAM_MAX)
}

/// Largest literal-backed list for which symbolic-index reads build explicit
/// conditional element equations (D226/D396); larger literals stay out of
/// fragment.
const LITERAL_SYMBOLIC_READ_MAX: usize = 128;

/// Deterministic total literal-node budget across one selected literal tree
/// (D396). Every scalar/string leaf and every list/struct/enum node counts;
/// selections whose alternatives exceed the budget stay out of fragment.
const LITERAL_SELECTION_NODE_BUDGET: usize = 256;

/// Exact symbolic-index read on a modeled literal-backed list (D226). The
/// non-trapping index bounds are added, then `Int`/`Bool`/string/structural/
/// enum elements are related to a fresh result symbol (or one shared literal
/// string content) by conditional equalities `index == k => result == item[k]`,
/// which keeps the model exact for any in-range symbolic index without
/// asserting a single chosen element.
fn literal_symbolic_element(
    items: &[Option<Sym>],
    list: &ListVal,
    index: &Lin,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<Sym> {
    literal_symbolic_element_with_len(items, &list.len, index, bounds, fresh)
}

fn literal_symbolic_element_with_len(
    items: &[Option<Sym>],
    len: &Lin,
    index: &Lin,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<Sym> {
    if items.is_empty() || items.len() > LITERAL_SYMBOLIC_READ_MAX {
        return None;
    }
    let mut nodes = LITERAL_SELECTION_NODE_BUDGET;
    let first = items.first()?.as_ref()?;
    if !literal_selectable_budget(first, &mut nodes) {
        return None;
    }
    // D230: prevalidate that every literal alternative has a compatible
    // fixed list/struct/enum shape before adding any facts. Ragged nested
    // lists or conflicting shapes return None and stay out of fragment
    // instead of making a non-matching position impossible.
    let mut shape = literal_shape(first)?;
    for item in items.iter().skip(1) {
        let item = item.as_ref()?;
        if !literal_selectable_budget(item, &mut nodes) {
            return None;
        }
        let item_shape = literal_shape(item)?;
        merge_literal_shape_ragged(&mut shape, &item_shape)?;
    }
    symbolic_index_bounds(len, index, bounds)?;
    let result = if let Some(text) = homogeneous_literal_string(items) {
        Sym::Str(StrVal {
            len: Lin::constant(text.len() as i128),
            content: Some(text),
            origin: None,
        })
    } else {
        let alternatives = items
            .iter()
            .map(|item| item.as_ref())
            .collect::<Option<Vec<_>>>()?;
        fresh.fresh_literal_union(&alternatives)?
    };
    for (position, item) in items.iter().enumerate() {
        let item = item.as_ref()?;
        let condition = lin_equality_bf(index, &Lin::constant(position as i128))?;
        conditional_symbol_equal(&result, item, &condition, bounds, fresh)?;
    }
    Some(result)
}

/// Scalar, string, structural, fixed-vector, and recursively uniform
/// literal-list element shapes currently selected exactly for symbolic-index
/// reads on literal-backed lists (D226/D227/D228/D229/D230/D410). Strings
/// require known literal content or a structural origin, enums must be
/// known-variant literals whose payloads are themselves selectable, nested
/// lists must be literal-backed within the selection cap, and vectors require
/// every modeled lane to be selectable within the shared node budget.
fn literal_selectable(sym: &Sym) -> bool {
    let mut budget = LITERAL_SELECTION_NODE_BUDGET;
    literal_selectable_budget(sym, &mut budget)
}

fn literal_selectable_budget(sym: &Sym, budget: &mut usize) -> bool {
    let Some(remaining) = budget.checked_sub(1) else {
        return false;
    };
    *budget = remaining;
    match sym {
        Sym::Int(_) | Sym::Bool(_) => true,
        Sym::Str(value) => value.content.is_some() || value.origin.is_some(),
        Sym::List(list) => list.items.as_ref().is_some_and(|items| {
            items.len() <= LITERAL_SYMBOLIC_READ_MAX
                && items.iter().all(|item| {
                    item.as_ref()
                        .is_some_and(|item| literal_selectable_budget(item, budget))
                })
        }),
        Sym::Struct(value) => value.fields.iter().all(|field| {
            field
                .as_ref()
                .is_some_and(|field| literal_selectable_budget(field, budget))
        }),
        Sym::Enum(value) => {
            (value.variant.is_some() || value.fields.is_empty())
                && value.fields.iter().all(|field| {
                    field
                        .as_ref()
                        .is_some_and(|field| literal_selectable_budget(field, budget))
                })
        }
        Sym::Vector(value) => value.items.iter().all(|item| {
            item.as_ref()
                .is_some_and(|item| literal_selectable_budget(item, budget))
        }),
    }
}

/// Fixed structural/list shape of a selectable literal value (D230). Scalars
/// and strings are `Leaf` because their lengths/contents are modeled through
/// fresh symbols and conditional facts rather than fixed list slots.
#[derive(Clone, Debug, PartialEq)]
enum LiteralShape {
    Leaf,
    List(Vec<LiteralShape>),
    Struct(Vec<LiteralShape>),
    Enum(BTreeMap<u32, Vec<LiteralShape>>),
    Vector(Vec<LiteralShape>),
}

fn literal_shape(sym: &Sym) -> Option<LiteralShape> {
    match sym {
        Sym::Int(_) | Sym::Bool(_) | Sym::Str(_) => Some(LiteralShape::Leaf),
        Sym::List(list) => {
            let items = list.items.as_ref()?;
            if items.len() > LITERAL_SYMBOLIC_READ_MAX {
                return None;
            }
            let mut shapes = Vec::with_capacity(items.len());
            for item in items {
                shapes.push(literal_shape(item.as_ref()?)?);
            }
            Some(LiteralShape::List(shapes))
        }
        Sym::Struct(value) => {
            let mut shapes = Vec::with_capacity(value.fields.len());
            for field in &value.fields {
                shapes.push(literal_shape(field.as_ref()?)?);
            }
            Some(LiteralShape::Struct(shapes))
        }
        Sym::Enum(value) => {
            let mut shapes = Vec::with_capacity(value.fields.len());
            for field in &value.fields {
                shapes.push(literal_shape(field.as_ref()?)?);
            }
            let mut variants = BTreeMap::new();
            if let Some(variant) = value.variant {
                variants.insert(variant, shapes);
            } else if !value.fields.is_empty() {
                return None;
            }
            Some(LiteralShape::Enum(variants))
        }
        Sym::Vector(value) => {
            let mut lanes = Vec::with_capacity(value.items.len());
            for item in &value.items {
                lanes.push(literal_shape(item.as_ref()?)?);
            }
            Some(LiteralShape::Vector(lanes))
        }
    }
}

/// Merge one alternative's ragged selection shape into an accumulated shape
/// (D242). Lists may have different lengths: common positions must merge
/// recursively and longer alternatives extend the shape with their remaining
/// slots, while struct arities, vector lane counts, and repeated enum variant
/// arities still match.
fn merge_literal_shape_ragged(into: &mut LiteralShape, next: &LiteralShape) -> Option<()> {
    match (into, next) {
        (LiteralShape::Leaf, LiteralShape::Leaf) => Some(()),
        (LiteralShape::List(into_items), LiteralShape::List(next_items)) => {
            let common = into_items.len().min(next_items.len());
            for index in 0..common {
                merge_literal_shape_ragged(&mut into_items[index], &next_items[index])?;
            }
            if into_items.len() < next_items.len() {
                into_items.extend(next_items[into_items.len()..].iter().cloned());
            }
            Some(())
        }
        (LiteralShape::Struct(into_fields), LiteralShape::Struct(next_fields)) => {
            if into_fields.len() != next_fields.len() {
                return None;
            }
            for (existing, incoming) in into_fields.iter_mut().zip(next_fields) {
                merge_literal_shape_ragged(existing, incoming)?;
            }
            Some(())
        }
        (LiteralShape::Enum(into_variants), LiteralShape::Enum(next_variants)) => {
            for (variant, next_fields) in next_variants {
                match into_variants.get_mut(variant) {
                    Some(existing_fields) => {
                        if existing_fields.len() != next_fields.len() {
                            return None;
                        }
                        for (existing, incoming) in existing_fields.iter_mut().zip(next_fields) {
                            merge_literal_shape_ragged(existing, incoming)?;
                        }
                    }
                    None => {
                        into_variants.insert(*variant, next_fields.clone());
                    }
                }
            }
            Some(())
        }
        (LiteralShape::Vector(into_lanes), LiteralShape::Vector(next_lanes)) => {
            if into_lanes.len() != next_lanes.len() {
                return None;
            }
            for (existing, incoming) in into_lanes.iter_mut().zip(next_lanes) {
                merge_literal_shape_ragged(existing, incoming)?;
            }
            Some(())
        }
        _ => None,
    }
}

/// If every literal item is a string with the same known literal content,
/// return that shared content so selection can model it exactly (D229).
fn homogeneous_literal_string(items: &[Option<Sym>]) -> Option<String> {
    let mut chosen: Option<String> = None;
    for item in items {
        let Sym::Str(value) = item.as_ref()? else {
            return None;
        };
        let text = value.content.as_ref()?;
        match &chosen {
            None => chosen = Some(text.clone()),
            Some(previous) if previous == text => {}
            _ => return None,
        }
    }
    chosen
}

/// Assert `condition => result == item` for modeled scalar, string, structural,
/// enum, and nested-list symbols by pushing conditional equality facts over
/// their leaves (D226/D227/D228/D229/D230). Enum discriminants and payloads
/// use the D145 payload cache keyed by the result's discriminant so later
/// matches see exact values.
fn conditional_symbol_equal(
    result: &Sym,
    item: &Sym,
    condition: &BF,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<()> {
    match (result, item) {
        (Sym::Int(r), Sym::Int(v)) => {
            let equal = lin_equality_bf(r, v)?;
            bounds.push(bf_or(vec![bf_not(condition.clone()), equal]));
            Some(())
        }
        (Sym::Bool(r), Sym::Bool(v)) => {
            let equal = bf_or(vec![
                bf_and(vec![r.clone(), v.clone()]),
                bf_and(vec![bf_not(r.clone()), bf_not(v.clone())]),
            ]);
            bounds.push(bf_or(vec![bf_not(condition.clone()), equal]));
            Some(())
        }
        (Sym::Struct(rs), Sym::Struct(is)) => {
            if rs.fields.len() != is.fields.len() {
                return None;
            }
            for (r, i) in rs.fields.iter().zip(&is.fields) {
                match (r, i) {
                    (Some(r), Some(i)) => {
                        conditional_symbol_equal(r, i, condition, bounds, fresh)?;
                    }
                    (None, None) => {}
                    _ => return None,
                }
            }
            Some(())
        }
        (Sym::Str(rs), Sym::Str(is)) => {
            let result_origin = str_origin(rs)?;
            let item_origin = str_origin(is)?;
            let len_equal = lin_equality_bf(&rs.len, &is.len)?;
            bounds.push(bf_or(vec![bf_not(condition.clone()), len_equal]));
            match fresh.str_equality_predicate(&result_origin, &item_origin) {
                BF::Const(true) => {}
                BF::Const(false) => bounds.push(bf_not(condition.clone())),
                predicate => bounds.push(bf_or(vec![bf_not(condition.clone()), predicate])),
            }
            Some(())
        }
        (Sym::List(rs), Sym::List(is)) => {
            if rs.items.is_none() && is.items.is_none() {
                // D400: parameter-backed and freshly modeled nested list
                // symbols carry a shape and constant-index writes rather than
                // explicit item slots. Conditional equality relates their
                // lengths and every constant slot written on either side;
                // unwritten arbitrary slots stay unrelated and symbolic /
                // partitioned inner lists stay out of fragment.
                if rs.elem_shape != is.elem_shape
                    || rs.symbolic_havoc
                    || is.symbolic_havoc
                    || !rs.symbolic_writes.is_empty()
                    || !is.symbolic_writes.is_empty()
                    || rs.symbolic_partitioned
                    || is.symbolic_partitioned
                {
                    return None;
                }
                let len_equal = lin_equality_bf(&rs.len, &is.len)?;
                bounds.push(bf_or(vec![bf_not(condition.clone()), len_equal]));
                let mut keys = BTreeSet::new();
                keys.extend(rs.writes.keys().copied());
                keys.extend(is.writes.keys().copied());
                for key in keys {
                    let result_item = shape_list_constant_element(rs, key, fresh)?;
                    let item = shape_list_constant_element(is, key, fresh)?;
                    conditional_symbol_equal(&result_item, &item, condition, bounds, fresh)?;
                }
                return Some(());
            }
            let result_items = rs.items.as_ref()?;
            let item_items = is.items.as_ref()?;
            // D242: ragged selection unions model up to the widest alternative
            // and relate the full length under the selection condition, so
            // shorter alternatives only constrain their common prefix while
            // extra result slots remain unobservable through the proved bounds.
            if result_items.len() < item_items.len() {
                return None;
            }
            let len_equal = lin_equality_bf(&rs.len, &is.len)?;
            bounds.push(bf_or(vec![bf_not(condition.clone()), len_equal]));
            for (result_item, item) in result_items.iter().zip(item_items) {
                let result_item = result_item.as_ref()?;
                let item = item.as_ref()?;
                conditional_symbol_equal(result_item, item, condition, bounds, fresh)?;
            }
            Some(())
        }
        (Sym::Vector(rv), Sym::Vector(iv)) => {
            if rv.items.len() != iv.items.len() {
                return None;
            }
            for (result_item, item) in rv.items.iter().zip(&iv.items) {
                match (result_item, item) {
                    (Some(result_item), Some(item)) => {
                        conditional_symbol_equal(result_item, item, condition, bounds, fresh)?;
                    }
                    (None, None) => {}
                    _ => return None,
                }
            }
            Some(())
        }
        (Sym::Enum(re), Sym::Enum(ie)) => {
            let disc = re.disc.as_ref()?.clone();
            if let Some(variant) = ie.variant {
                let variant_eq = disc_eq(&disc, variant)?;
                bounds.push(bf_or(vec![bf_not(condition.clone()), variant_eq]));
                for (field_index, field) in ie.fields.iter().enumerate() {
                    let field = field.as_ref()?;
                    if !literal_selectable(field) {
                        return None;
                    }
                    let key = (disc.clone(), variant, field_index);
                    let payload = match fresh.enum_payloads.get(&key).cloned() {
                        Some(Some(payload)) => payload,
                        Some(None) => return None,
                        None => {
                            let payload = fresh.fresh_literal_like(field)?;
                            fresh.enum_payloads.insert(key, Some(payload.clone()));
                            payload
                        }
                    };
                    conditional_symbol_equal(&payload, field, condition, bounds, fresh)?;
                }
                return Some(());
            }
            // D241: conditional equality between two opaque enum symbols
            // produced by nested literal selection. Discriminants are related
            // unconditionally under the selection condition, and the known
            // variant payload entries of the source enum are transferred to
            // the result payload cache under the combined condition.
            let item_disc = ie.disc.as_ref()?.clone();
            let disc_eq_bf = lin_equality_bf(&disc, &item_disc)?;
            bounds.push(bf_or(vec![bf_not(condition.clone()), disc_eq_bf]));
            let payload_keys: Vec<(LinVar, u32, usize)> = fresh
                .enum_payloads
                .keys()
                .filter(|(entry_disc, _, _)| entry_disc == &item_disc)
                .map(|(entry_disc, variant, index)| {
                    let var = single_lin_var(entry_disc)?;
                    Some((var, *variant, *index))
                })
                .collect::<Option<Vec<_>>>()?;
            if payload_keys.is_empty() {
                // D243: an opaque source with no cached payload entries (for
                // example a selection slot restricted to payload-free variants
                // like `Empty`) still relates discriminants under the
                // selection condition; any later payload access stays
                // arbitrary/unknown rather than making selection fail.
                return Some(());
            }
            for (var, variant, field_index) in payload_keys {
                let item_key = (Lin::var(var), variant, field_index);
                let Some(Some(item_payload)) = fresh.enum_payloads.get(&item_key).cloned() else {
                    return None;
                };
                let result_key = (disc.clone(), variant, field_index);
                let result_payload = match fresh.enum_payloads.get(&result_key).cloned() {
                    Some(Some(payload)) => payload,
                    Some(None) => return None,
                    None => {
                        let payload = fresh.fresh_literal_like(&item_payload)?;
                        fresh
                            .enum_payloads
                            .insert(result_key, Some(payload.clone()));
                        payload
                    }
                };
                let variant_eq = disc_eq(&item_disc, variant)?;
                let combined = bf_and(vec![condition.clone(), variant_eq]);
                conditional_symbol_equal(&result_payload, &item_payload, &combined, bounds, fresh)?;
            }
            Some(())
        }
        _ => None,
    }
}

fn symbolic_index_bounds(len: &Lin, index: &Lin, bounds: &mut Vec<BF>) -> Option<()> {
    // On a non-trapping path evaluating `xs[index]` or `v[index]` implies
    // 0 <= index and index + 1 <= length.
    let lower = index.neg()?;
    bounds.push(bf_le(lower));
    let upper = index.add_const(1)?.sub(len)?;
    bounds.push(bf_le(upper));
    Some(())
}

fn list_symbolic_index_bounds(list: &ListVal, index: &Lin, bounds: &mut Vec<BF>) -> Option<()> {
    symbolic_index_bounds(&list.len, index, bounds)
}

/// Current modeled element for a symbolic list index (D141/D142/D398): an
/// exact symbolic write value when that key is tracked, otherwise a
/// deterministic arbitrary element symbol tainted as abstraction-dependent.
/// When writes exist, conditional partition facts relate the read to every
/// tracked key/value pair so affected aliases stay exact.
fn symbolic_element_current(
    list: &ListVal,
    base: LinVar,
    index: &Lin,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<Sym> {
    if list.items.is_some() {
        return None;
    }
    let shape = list.elem_shape.clone()?;
    list_symbolic_index_bounds(list, index, bounds)?;
    if !list.symbolic_havoc
        && let Some(value) = list.symbolic_writes.get(index)
    {
        return Some(value.clone());
    }
    let key = (base, index.clone());
    let sym = match fresh.symbolic_elems.get(&key) {
        Some(sym) => sym.clone(),
        None => {
            let sym = fresh.fresh_for_shape(&shape)?;
            fresh.taint_sym(&sym);
            fresh.symbolic_elems.insert(key, sym.clone());
            sym
        }
    };
    if !list.symbolic_havoc && (!list.symbolic_writes.is_empty() || !list.writes.is_empty()) {
        let mut new_bounds = Vec::new();
        for (write_key, write_value) in &list.symbolic_writes {
            if symbolic_keys_disjoint(write_key, index, None) {
                continue;
            }
            let equal = lin_equality_bf(write_key, index)?;
            conditional_symbol_equal(&sym, write_value, &equal, &mut new_bounds, fresh)?;
        }
        for (slot, write_value) in &list.writes {
            let slot_lin = Lin::constant(*slot as i128);
            if symbolic_keys_disjoint(&slot_lin, index, None) {
                continue;
            }
            let equal = lin_equality_bf(&slot_lin, index)?;
            conditional_symbol_equal(&sym, write_value, &equal, &mut new_bounds, fresh)?;
        }
        bounds.extend(new_bounds);
    }
    Some(sym)
}

/// Current modeled element for a constant list index when conflicting
/// symbolic writes exist (D398). The result equals each symbolic key's value
/// under `key == index` and the deterministic base element when no key
/// matches, so constant reads remain exact across partitioned writes.
fn symbolic_constant_element_with_writes(
    list: &ListVal,
    index: usize,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<Sym> {
    if list.symbolic_havoc {
        return None;
    }
    let shape = list.elem_shape.clone()?;
    list_index_bound(list, index, bounds)?;
    let base_id = list_symbolic_base(&list.len)?;
    let slot_lin = Lin::constant(index as i128);
    let cache_key = (base_id, slot_lin.clone());
    let sym = match fresh.symbolic_elems.get(&cache_key) {
        Some(sym) => sym.clone(),
        None => {
            let sym = fresh.fresh_for_shape(&shape)?;
            fresh.symbolic_elems.insert(cache_key, sym.clone());
            sym
        }
    };
    let base = fresh
        .read_list_element(list, index)
        .or_else(|| fresh.read_fresh_shape_element(list, index))?;
    let mut new_bounds = Vec::new();
    for (key, value) in &list.symbolic_writes {
        let equal = lin_equality_bf(key, &slot_lin)?;
        conditional_symbol_equal(&sym, value, &equal, &mut new_bounds, fresh)?;
    }
    let mut none_conditions = Vec::with_capacity(list.symbolic_writes.len());
    for key in list.symbolic_writes.keys() {
        let equal = lin_equality_bf(key, &slot_lin)?;
        none_conditions.push(bf_not(equal));
    }
    let none = bf_and(none_conditions);
    conditional_symbol_equal(&sym, &base, &none, &mut new_bounds, fresh)?;
    bounds.extend(new_bounds);
    Some(sym)
}

/// Invalidate cached symbolic reads for a list base after any write changes
/// the list, so a read after the write cannot reuse a pre-write symbol and
/// acquire contradictory conditional facts.
fn invalidate_symbolic_reads(fresh: &mut Fresh, list: &ListVal) {
    if let Some(base) = list_symbolic_base(&list.len) {
        fresh.symbolic_elems.retain(|(entry, _), _| *entry != base);
    }
}

/// Constant-index element symbol used by shape-backed list conditional
/// equality (D400): an exact tracked write when present, otherwise the same
/// deterministic/cached arbitrary element read used by place reads.
fn shape_list_constant_element(list: &ListVal, index: usize, fresh: &mut Fresh) -> Option<Sym> {
    if let Some(value) = list.writes.get(&index) {
        return Some(value.clone());
    }
    fresh
        .read_list_element(list, index)
        .or_else(|| fresh.read_fresh_shape_element(list, index))
}

/// Fresh piecewise value symbol with the same modeled shape as `old`
/// (D398/D400). Literal-backed structures reuse the literal selection
/// constructors recursively; shape-backed parameter/nested lists get a fresh
/// bounded list shape whose constant slots are constrained by conditional
/// equality. Dynamic/partitioned inner lists stay out of fragment.
fn fresh_conditional_like(old: &Sym, fresh: &mut Fresh) -> Option<Sym> {
    match old {
        Sym::List(list) => {
            if let Some(items) = &list.items {
                if items.len() > LITERAL_SYMBOLIC_READ_MAX {
                    return None;
                }
                let mut fresh_items = Vec::with_capacity(items.len());
                for item in items {
                    fresh_items.push(Some(fresh_conditional_like(item.as_ref()?, fresh)?));
                }
                Some(Sym::List(ListVal {
                    len: Lin::constant(items.len() as i128),
                    items: Some(fresh_items),
                    elem_shape: None,
                    writes: BTreeMap::new(),
                    symbolic_writes: BTreeMap::new(),
                    symbolic_havoc: false,
                    symbolic_initial: BTreeMap::new(),
                    symbolic_partitioned: false,
                }))
            } else {
                if list.symbolic_havoc
                    || !list.symbolic_writes.is_empty()
                    || list.symbolic_partitioned
                {
                    return None;
                }
                let shape = list.elem_shape.clone()?;
                fresh.fresh_for_shape(&FieldShape::List(Box::new(shape)))
            }
        }
        Sym::Struct(container) => {
            let mut fields = Vec::with_capacity(container.fields.len());
            for field in &container.fields {
                fields.push(match field {
                    Some(field) => Some(fresh_conditional_like(field, fresh)?),
                    None => None,
                });
            }
            Some(Sym::Struct(StructVal { fields }))
        }
        _ => fresh.fresh_literal_like(old),
    }
}

/// Build a fresh symbol equal to `new_value` when `equal` holds and to `old`
/// otherwise (D398). Fails out of fragment if conditional equality for either
/// branch cannot be emitted.
fn conditional_update_value(
    old: &Sym,
    new_value: &Sym,
    equal: &BF,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<Sym> {
    if old == new_value {
        return Some(old.clone());
    }
    let updated = fresh_conditional_like(old, fresh)?;
    conditional_symbol_equal(&updated, new_value, equal, bounds, fresh)?;
    let different = bf_not(equal.clone());
    conditional_symbol_equal(&updated, old, &different, bounds, fresh)?;
    Some(updated)
}

/// Store an exact symbolic-index element value (D142/D173/D191/D194/D398).
/// An existing exact key is overwritten. Every other possibly aliasing key
/// (symbolic or constant) that stores a conflicting value becomes a fresh
/// piecewise symbol constrained by `key == index => new value` and
/// `key != index => old value`; provably disjoint keys are left untouched.
/// Incompatible shapes fail the write so the caller reports `unknown`.
fn symbolic_list_store(
    list: &mut ListVal,
    index: Lin,
    value: Sym,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> bool {
    if list.items.is_some() || list.symbolic_havoc {
        return false;
    }
    if list_symbolic_index_bounds(list, &index, bounds).is_none() {
        return false;
    }
    let check_context = context_with_bounds(context, bounds);
    let mut out = list.clone();
    let mut new_bounds = Vec::new();
    let mut partitioned = list.symbolic_partitioned;
    for (slot, old) in list.writes.clone() {
        let slot_lin = Lin::constant(slot as i128);
        if old == value || symbolic_keys_disjoint(&slot_lin, &index, check_context.as_ref()) {
            continue;
        }
        let Some(equal) = lin_equality_bf(&slot_lin, &index) else {
            return false;
        };
        let Some(updated) = conditional_update_value(&old, &value, &equal, &mut new_bounds, fresh)
        else {
            return false;
        };
        out.writes.insert(slot, updated);
        partitioned = true;
    }
    for (existing, old) in list.symbolic_writes.clone() {
        if existing == index {
            continue;
        }
        if old == value || symbolic_keys_disjoint(&existing, &index, check_context.as_ref()) {
            continue;
        }
        let Some(equal) = lin_equality_bf(&existing, &index) else {
            return false;
        };
        let Some(updated) = conditional_update_value(&old, &value, &equal, &mut new_bounds, fresh)
        else {
            return false;
        };
        out.symbolic_writes.insert(existing, updated);
        partitioned = true;
    }
    out.symbolic_writes.insert(index, value);
    out.symbolic_partitioned = partitioned;
    invalidate_symbolic_reads(fresh, &out);
    *list = out;
    bounds.extend(new_bounds);
    true
}

/// Store a constant-index element value (D398). Conflicting symbolic keys
/// that may alias the constant slot become piecewise symbols constrained by
/// `key == slot => new value` / `key != slot => old value`; the constant slot
/// itself is exact.
fn constant_list_store(
    list: &mut ListVal,
    index: usize,
    value: Sym,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> bool {
    if list.items.is_some() || list.symbolic_havoc {
        return false;
    }
    if list_index_bound(list, index, bounds).is_none() {
        return false;
    }
    let check_context = context_with_bounds(context, bounds);
    let slot_lin = Lin::constant(index as i128);
    let mut out = list.clone();
    let mut new_bounds = Vec::new();
    let mut partitioned = list.symbolic_partitioned;
    for (key, old) in list.symbolic_writes.clone() {
        if old == value || symbolic_keys_disjoint(&key, &slot_lin, check_context.as_ref()) {
            continue;
        }
        let Some(equal) = lin_equality_bf(&key, &slot_lin) else {
            return false;
        };
        let Some(updated) = conditional_update_value(&old, &value, &equal, &mut new_bounds, fresh)
        else {
            return false;
        };
        out.symbolic_writes.insert(key, updated);
        partitioned = true;
    }
    out.writes.insert(index, value);
    out.symbolic_partitioned = partitioned;
    invalidate_symbolic_reads(fresh, &out);
    *list = out;
    bounds.extend(new_bounds);
    true
}

/// Exact symbolic-index write into a literal-backed list (D231). Every literal
/// slot is rebuilt as a fresh selectable symbol constrained by
/// `index == k => slot' == updated value` and `index != k => slot' == old
/// slot`, where an empty `rest` uses the written value directly and a nested
/// place path updates a clone of each slot first. Shape compatibility across
/// the updated values and all old slots is validated before any facts are
/// committed, so unsupported shapes leave the write out of fragment without
/// adding partial constraints.
fn symbolic_literal_list_store(
    list: &mut ListVal,
    index: Lin,
    rest: &[PlaceStep],
    value: Sym,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> bool {
    let Some(items) = list.items.as_ref() else {
        return false;
    };
    if list.symbolic_havoc {
        return false;
    }
    let mut value_nodes = LITERAL_SELECTION_NODE_BUDGET;
    if rest.is_empty() && !literal_selectable_budget(&value, &mut value_nodes) {
        return false;
    }
    let value_shape = if rest.is_empty() {
        match literal_shape(&value) {
            Some(shape) => Some(shape),
            None => return false,
        }
    } else {
        None
    };
    let mut new_bounds = Vec::new();
    if list_symbolic_index_bounds(list, &index, &mut new_bounds).is_none() {
        return false;
    }
    let mut checked = Vec::with_capacity(items.len());
    let mut slot_nodes = LITERAL_SELECTION_NODE_BUDGET;
    for (position, item) in items.iter().enumerate() {
        let Some(item) = item.as_ref() else {
            return false;
        };
        if !literal_selectable_budget(item, &mut slot_nodes) {
            return false;
        }
        let Some(old_shape) = literal_shape(item) else {
            return false;
        };
        let updated = if rest.is_empty() {
            let value_shape = value_shape.as_ref().expect("value shape");
            if old_shape != *value_shape
                && merge_literal_shape_ragged(&mut old_shape.clone(), value_shape).is_none()
            {
                return false;
            }
            value.clone()
        } else {
            let mut updated = item.clone();
            if !write_place_path(
                &mut updated,
                rest,
                value.clone(),
                &mut new_bounds,
                fresh,
                context,
            ) {
                return false;
            }
            if !literal_selectable(&updated) {
                return false;
            }
            let Some(updated_shape) = literal_shape(&updated) else {
                return false;
            };
            if old_shape != updated_shape
                && merge_literal_shape_ragged(&mut updated_shape.clone(), &old_shape).is_none()
            {
                return false;
            }
            updated
        };
        let Some(condition) = lin_equality_bf(&index, &Lin::constant(position as i128)) else {
            return false;
        };
        let Some(updated_shape) = literal_shape(&updated) else {
            return false;
        };
        let shape_changed = old_shape != updated_shape;
        checked.push((item.clone(), updated, condition, shape_changed));
    }
    let mut new_items = Vec::with_capacity(checked.len());
    for (old, updated, condition, shape_changed) in checked {
        // D248: a shape-changing write (for example replacing a nested list
        // with a longer one) keeps each slot exact by building a ragged union
        // shape shared by the old and updated alternatives; equal-shape slots
        // keep the D231 fresh-literal representation.
        let Some(slot) = (if shape_changed {
            fresh.fresh_literal_union(&[&old, &updated])
        } else {
            fresh.fresh_literal_like(&old)
        }) else {
            return false;
        };
        if conditional_symbol_equal(&slot, &updated, &condition, &mut new_bounds, fresh).is_none() {
            return false;
        }
        let not_condition = bf_not(condition);
        if conditional_symbol_equal(&slot, &old, &not_condition, &mut new_bounds, fresh).is_none() {
            return false;
        }
        new_items.push(Some(slot));
    }
    list.items = Some(new_items);
    bounds.extend(new_bounds);
    true
}

fn lin_equality_bf(left: &Lin, right: &Lin) -> Option<BF> {
    let diff = left.sub(right)?;
    Some(bf_and(vec![bf_le(diff.clone()), bf_le(diff.neg()?)]))
}

/// Two linear keys are structurally disjoint when their difference is a
/// nonzero constant. D195 additionally proves them disjoint when their
/// equality is infeasible under the current proof context (path, assumptions,
/// and statement bounds), so `requires i < j` or `i >= 1` exposes disjoint
/// symbolic/constant write keys.
fn symbolic_keys_disjoint(left: &Lin, right: &Lin, context: Option<&BF>) -> bool {
    if left
        .sub(right)
        .and_then(|diff| diff.constant_value())
        .is_some_and(|value| value != 0)
    {
        return true;
    }
    let Some(context) = context else {
        return false;
    };
    let Some(equal) = lin_equality_bf(left, right) else {
        return false;
    };
    matches!(
        sat_bf(&bf_and(vec![context.clone(), equal])),
        SatResult::Unsat
    )
}

fn context_with_bounds(context: Option<&BF>, bounds: &[BF]) -> Option<BF> {
    let context = context?;
    let mut parts = vec![context.clone()];
    if !bounds.is_empty() {
        parts.push(bf_and(bounds.to_vec()));
    }
    Some(bf_and(parts))
}

/// A constant-index write is safe when every possibly aliasing symbolic entry
/// stores the same value or is provably disjoint under the current proof
/// context (D194/D195). A constant index can only alias the same slot; any
/// symbolic key may alias an arbitrary constant slot unless the context
/// proves inequality.
fn constant_key_compatible(
    list: &ListVal,
    index: usize,
    value: &Sym,
    context: Option<&BF>,
) -> bool {
    let slot = Lin::constant(index as i128);
    list.symbolic_writes
        .iter()
        .all(|(existing, existing_value)| {
            existing_value == value || symbolic_keys_disjoint(existing, &slot, context)
        })
}

/// A symbolic write entry is safe to add or overwrite when every existing key
/// that could alias it stores the same value or is provably disjoint under the
/// current proof context (D191/D194/D195). Exact-key overwrites are allowed
/// unless another still-aliasable key stores a conflicting value; constant
/// writes may alias a non-constant symbolic index.
fn symbolic_key_compatible(list: &ListVal, index: &Lin, value: &Sym, context: Option<&BF>) -> bool {
    if let Some(constant) = index.constant_value() {
        if let Ok(slot) = usize::try_from(constant)
            && let Some(existing) = list.writes.get(&slot)
            && existing != value
        {
            return false;
        }
    } else if list.writes.iter().any(|(slot, existing)| {
        existing != value && !symbolic_keys_disjoint(index, &Lin::constant(*slot as i128), context)
    }) {
        return false;
    }
    list.symbolic_writes
        .iter()
        .filter(|(existing, _)| *existing != index)
        .all(|(existing, existing_value)| {
            existing_value == value || symbolic_keys_disjoint(existing, index, context)
        })
}

/// If `dividend` is an exact constant multiple of a non-constant `divisor`
/// (`dividend == k * divisor`), return `k`. Used to model exact quotient and
/// zero remainder for variable divisors on non-trapping paths (D140).
fn divisible_multiple(dividend: &Lin, divisor: &Lin) -> Option<i128> {
    if divisor.coeffs.is_empty() {
        return None;
    }
    let first = *divisor.coeffs.keys().next()?;
    let div_coef = *divisor.coeffs.get(&first)?;
    let num_coef = dividend.coeffs.get(&first).copied().unwrap_or(0);
    if num_coef % div_coef != 0 {
        return None;
    }
    let factor = num_coef / div_coef;
    let mut keys: BTreeSet<LinVar> = dividend.coeffs.keys().copied().collect();
    keys.extend(divisor.coeffs.keys().copied());
    for key in keys {
        let lhs = dividend.coeffs.get(&key).copied().unwrap_or(0);
        let rhs = divisor
            .coeffs
            .get(&key)
            .copied()
            .unwrap_or(0)
            .checked_mul(factor)?;
        if lhs != rhs {
            return None;
        }
    }
    if dividend.constant != divisor.constant.checked_mul(factor)? {
        return None;
    }
    Some(factor)
}

/// Relate a constant-divisor quotient/remainder pair to the shared pairs of
/// its linear variable terms (D388). When every variable in `dividend` already
/// has a shared pair for the same constant divisor, `dividend = c * Q + R`
/// where `Q` and `R` are linear combinations of those pairs' quotient and
/// remainder symbols. The carry equation `R - r == c * h` and its magnitude
/// bounds tie the new pair's remainder to the terms so parity/divisibility
/// obligations resolve without unbounded branch-and-bound search.
fn add_constant_divisor_decomposition(
    dividend: &Lin,
    divisor_const: i128,
    r: &Lin,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<()> {
    let magnitude = divisor_const.abs();
    if magnitude <= 1 || magnitude > 64 || dividend.coeffs.len() > 16 {
        return None;
    }
    if dividend.constant == 0
        && dividend.coeffs.len() == 1
        && dividend.coeffs.values().next().copied() == Some(1)
    {
        return None;
    }
    let max_rem = magnitude - 1;
    let mut q_expr = Lin::constant(0);
    let mut r_expr = Lin::constant(dividend.constant);
    let mut remainder_bound = dividend.constant.abs();
    for (&var, &coef) in &dividend.coeffs {
        let key = (Lin::var(var), Lin::constant(divisor_const));
        let &(q_var, r_var) = fresh.divmod_pairs.get(&key)?;
        let q_var_lin = Lin::var(q_var);
        let r_var_lin = Lin::var(r_var);
        q_expr = q_expr.add(&q_var_lin.scale(coef)?)?;
        r_expr = r_expr.add(&r_var_lin.scale(coef)?)?;
        remainder_bound = remainder_bound.checked_add(coef.abs().checked_mul(max_rem)?)?;
    }
    let carry_var = fresh.next_id();
    let carry = Lin::var(carry_var);
    let right = r.add(&carry.scale(divisor_const)?)?;
    let equation = lin_equality_bf(&r_expr, &right)?;
    bounds.push(equation);
    let total_bound = remainder_bound.checked_add(max_rem)?;
    let carry_limit = total_bound / magnitude;
    bounds.push(bf_le(carry.add_const(-carry_limit)?));
    bounds.push(bf_le(carry.neg()?.add_const(-carry_limit)?));
    Some(())
}

fn eval_divmod(
    dividend: Lin,
    divisor: Lin,
    quotient: bool,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Lin> {
    if let Some(factor) = divisible_multiple(&dividend, &divisor) {
        // A zero divisor traps and is excluded from non-trapping proof paths;
        // otherwise dividend == factor * divisor divides exactly.
        return Some(if quotient {
            Lin::constant(factor)
        } else {
            Lin::constant(0)
        });
    }
    let Some(divisor_const) = divisor.constant_value() else {
        return eval_variable_divmod(dividend, divisor, quotient, bounds, fresh, context);
    };
    if divisor_const == 0 {
        return None;
    }
    if divisor_const == 1 {
        return Some(if quotient { dividend } else { Lin::constant(0) });
    }
    if divisor_const == -1 {
        return Some(if quotient {
            dividend.neg()?
        } else {
            Lin::constant(0)
        });
    }
    if let Some(value) = dividend.constant_value() {
        let result = if quotient {
            value / divisor_const
        } else {
            value % divisor_const
        };
        return Some(Lin::constant(result));
    }
    // Share the quotient/remainder pair across occurrences of the same
    // constant-divisor expression so `x / 2` and `x % 2` constrain one
    // another, matching the variable-divisor shared-pair rule (D388).
    let key = (dividend.clone(), Lin::constant(divisor_const));
    let (q_var, r_var) = if let Some(&(q_var, r_var)) = fresh.divmod_pairs.get(&key) {
        (q_var, r_var)
    } else {
        let q_var = fresh.next_id();
        let r_var = fresh.next_id();
        fresh.divmod_pairs.insert(key, (q_var, r_var));
        (q_var, r_var)
    };
    let q = Lin::var(q_var);
    let r = Lin::var(r_var);
    let scaled = q.scale(divisor_const)?;
    let diff = r.clone().sub(&dividend)?.add(&scaled)?;
    bounds.push(bf_le(diff.clone()));
    bounds.push(bf_le(diff.neg()?));
    let max_rem = divisor_const.abs().checked_sub(1)?;
    bounds.push(bf_le(r.clone().add_const(-max_rem)?));
    bounds.push(bf_le(r.neg()?.add_const(-max_rem)?));
    let dividend_negative = bf_le(dividend.clone().add_const(1)?);
    let remainder_nonnegative = bf_le(r.neg()?);
    bounds.push(bf_or(vec![dividend_negative, remainder_nonnegative]));
    let dividend_positive = bf_not(bf_le(dividend.clone()));
    let remainder_nonpositive = bf_le(r.clone());
    bounds.push(bf_or(vec![dividend_positive, remainder_nonpositive]));
    let _ = add_constant_divisor_decomposition(&dividend, divisor_const, &r, bounds, fresh);
    Some(if quotient { q } else { r })
}

/// True when the proof context plus solver axioms entail `goal` (D199/D200).
fn context_proves(context: &BF, goal: &BF, fresh: &Fresh) -> bool {
    let mut parts = vec![context.clone()];
    let axioms = fresh.axioms_bf();
    if axioms != BF::Const(true) {
        parts.push(axioms);
    }
    parts.push(bf_not(goal.clone()));
    sat_bf(&bf_and(parts)) == SatResult::Unsat
}

/// Model non-linear multiplication of two symbolic integers with canonical
/// monomial identity and sign/magnitude bounds (D200/D222).
///
/// Product factors are primitively normalized and multiplied as a canonical
/// sorted monomial, so commutative, associative, constant-scaled, and negated
/// product forms share one opaque variable. When the proof context proves
/// operand signs, sound sign and lower-bound facts are added; when signs stay
/// unknown the product variable is tainted so any dependent counterexample is
/// reported `unknown` instead of `failed`.
fn eval_nonlinear_mul(
    a: Lin,
    b: Lin,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Lin> {
    let context_opt = context_with_bounds(context, bounds);
    let (a_nonneg, a_nonpos, b_nonneg, b_nonpos, a_ge_one, b_ge_one, a_le_neg_one, b_le_neg_one) =
        if let Some(context) = context_opt.as_ref() {
            (
                context_proves(context, &bf_le(a.neg()?), fresh),
                context_proves(context, &bf_le(a.clone()), fresh),
                context_proves(context, &bf_le(b.neg()?), fresh),
                context_proves(context, &bf_le(b.clone()), fresh),
                context_proves(context, &bf_not(bf_le(a.clone())), fresh),
                context_proves(context, &bf_not(bf_le(b.clone())), fresh),
                context_proves(context, &bf_le(a.clone().add_const(1)?), fresh),
                context_proves(context, &bf_le(b.clone().add_const(1)?), fresh),
            )
        } else {
            (false, false, false, false, false, false, false, false)
        };
    if (a_nonneg && a_nonpos) || (b_nonneg && b_nonpos) {
        return Some(Lin::constant(0));
    }
    let same_linear = a == b;
    let opposite_linear = a == b.neg()? || b == a.neg()?;
    let nonnegative = same_linear || (a_nonneg && b_nonneg) || (a_nonpos && b_nonpos);
    let nonpositive = opposite_linear || (a_nonneg && b_nonpos) || (a_nonpos && b_nonneg);

    let (scale_a, mut factors) = decompose_lin_factor(&a, fresh)?;
    let (scale_b, factors_b) = decompose_lin_factor(&b, fresh)?;
    factors.extend(factors_b);
    factors.sort();
    let scale = scale_a.checked_mul(scale_b)?;
    if scale == 0 || factors.is_empty() {
        return Some(Lin::constant(0));
    }
    let var = if let Some(&var) = fresh.nonlinear_products.get(&factors) {
        var
    } else {
        let var = fresh.next_id();
        fresh.nonlinear_products.insert(factors.clone(), var);
        fresh.product_terms.insert(var, factors);
        var
    };
    let product = Lin::var(var).scale(scale)?;
    if nonnegative {
        bounds.push(bf_le(product.neg()?));
    }
    if nonpositive {
        bounds.push(bf_le(product.clone()));
    }
    if a_nonneg && b_ge_one {
        // a * b >= a
        bounds.push(bf_le(a.sub(&product)?));
    }
    if b_nonneg && a_ge_one {
        // a * b >= b
        bounds.push(bf_le(b.sub(&product)?));
    }
    if a_nonpos && b_le_neg_one {
        // a * b >= -a
        bounds.push(bf_le(product.clone().add(&a)?.neg()?));
    }
    if b_nonpos && a_le_neg_one {
        // a * b >= -b
        bounds.push(bf_le(product.clone().add(&b)?.neg()?));
    }
    if !nonnegative && !nonpositive {
        fresh.taint_sym(&Sym::Int(product.clone()));
    }
    Some(product)
}

/// Model a variable-divisor division or remainder with sign and magnitude
/// bounds when the current proof context proves the divisor sign (D199).
/// When the divisor and dividend signs are both proven, shared quotient and
/// remainder symbols are linked by the exact truncating identity
/// `q * d + r == x` through the canonical nonlinear product monomial (D222),
/// so related `/` and `%` expressions constrain each other (D223). With an
/// unknown-sign divisor whose nonzero-ness is context-proven, shared
/// quotient/remainder symbols and the same exact identity are modeled alongside
/// sound magnitude bounds, with remainder sign bounds conditional on the
/// dividend sign (D244/D246). Unproven nonzero cases stay out of fragment.
fn eval_variable_divmod(
    dividend: Lin,
    divisor: Lin,
    quotient: bool,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Lin> {
    let context = context_with_bounds(context, bounds)?;
    let proves = |goal: &BF, fresh: &Fresh| -> bool { context_proves(&context, goal, fresh) };
    let divisor_positive = proves(&bf_not(bf_le(divisor.clone())), fresh);
    let divisor_negative = if divisor_positive {
        false
    } else {
        proves(&bf_not(bf_le(divisor.neg()?)), fresh)
    };
    let divisor_nonzero = if divisor_positive || divisor_negative {
        true
    } else {
        proves(
            &bf_not(bf_and(vec![bf_le(divisor.clone()), bf_le(divisor.neg()?)])),
            fresh,
        )
    };
    let dividend_nonnegative = proves(&bf_le(dividend.neg()?), fresh);
    let dividend_nonpositive = proves(&bf_le(dividend.clone()), fresh);
    if divisor_nonzero && dividend_nonnegative && dividend_nonpositive {
        // Zero dividend divided by any nonzero divisor is exactly zero.
        return Some(Lin::constant(0));
    }
    if !divisor_positive && !divisor_negative {
        // The divisor sign is unknown, but a nonzero integer divisor satisfies
        // |d| >= 1, so truncating division has |q| <= |x| and the remainder
        // has the dividend's sign, magnitude |r| <= |x|, and |r| <= |d| - 1;
        // `/` and `%` share symbols linked by `q * d + r == x` (D244/D202/D246).
        if !divisor_nonzero {
            return None;
        }
        let key = (dividend.clone(), divisor.clone());
        let (q_var, r_var) = if let Some(&(q_var, r_var)) = fresh.divmod_pairs.get(&key) {
            (q_var, r_var)
        } else {
            let q_var = fresh.next_id();
            let r_var = fresh.next_id();
            fresh.divmod_pairs.insert(key, (q_var, r_var));
            (q_var, r_var)
        };
        let q = Lin::var(q_var);
        let r = Lin::var(r_var);
        if dividend_nonnegative {
            // -x <= q <= x
            bounds.push(bf_le(q.clone().add(&dividend)?.neg()?));
            bounds.push(bf_le(q.clone().sub(&dividend)?));
            // 0 <= r <= x
            bounds.push(bf_le(r.neg()?));
            bounds.push(bf_le(r.clone().sub(&dividend)?));
        } else if dividend_nonpositive {
            // x <= q <= -x
            bounds.push(bf_le(dividend.clone().sub(&q)?));
            bounds.push(bf_le(q.clone().add(&dividend)?));
            // x <= r <= 0
            bounds.push(bf_le(r.clone()));
            bounds.push(bf_le(dividend.clone().sub(&r)?));
        } else {
            let x_nonpos = bf_le(dividend.clone());
            let x_nonneg = bf_le(dividend.neg()?);
            // x >= 0 => -x <= q <= x and 0 <= r <= x.
            bounds.push(bf_or(vec![
                bf_not(x_nonneg.clone()),
                bf_le(q.clone().add(&dividend)?.neg()?),
            ]));
            bounds.push(bf_or(vec![
                bf_not(x_nonneg.clone()),
                bf_le(q.clone().sub(&dividend)?),
            ]));
            bounds.push(bf_or(vec![bf_not(x_nonneg.clone()), bf_le(r.neg()?)]));
            bounds.push(bf_or(vec![
                bf_not(x_nonneg),
                bf_le(r.clone().sub(&dividend)?),
            ]));
            // x <= 0 => x <= q <= -x and x <= r <= 0.
            bounds.push(bf_or(vec![
                bf_not(x_nonpos.clone()),
                bf_le(dividend.clone().sub(&q)?),
            ]));
            bounds.push(bf_or(vec![
                bf_not(x_nonpos.clone()),
                bf_le(q.clone().add(&dividend)?),
            ]));
            bounds.push(bf_or(vec![bf_not(x_nonpos.clone()), bf_le(r.clone())]));
            bounds.push(bf_or(vec![
                bf_not(x_nonpos),
                bf_le(dividend.clone().sub(&r)?),
            ]));
        }
        // |r| <= |d| - 1, conditional on the unknown divisor sign.
        let d_positive = bf_not(bf_le(divisor.clone()));
        let d_negative = bf_not(bf_le(divisor.neg()?));
        // d > 0 => 1 - d <= r <= d - 1.
        bounds.push(bf_or(vec![
            bf_not(d_positive.clone()),
            bf_le(Lin::constant(1).sub(&divisor)?.sub(&r)?),
        ]));
        bounds.push(bf_or(vec![
            bf_not(d_positive),
            bf_le(r.clone().sub(&divisor)?.add_const(1)?),
        ]));
        // d < 0 => 1 + d <= r <= -d - 1.
        bounds.push(bf_or(vec![
            bf_not(d_negative.clone()),
            bf_le(Lin::constant(1).add(&divisor)?.sub(&r)?),
        ]));
        bounds.push(bf_or(vec![
            bf_not(d_negative),
            bf_le(r.clone().add(&divisor)?.add_const(1)?),
        ]));
        // Exact truncating identity q * d + r == x; the product stays tainted
        // when its sign is unknown so dependent counterexamples remain unknown.
        let product_context = with_assumption_bounds(&context, bounds);
        let product = eval_nonlinear_mul(
            q.clone(),
            divisor.clone(),
            bounds,
            fresh,
            Some(&product_context),
        )?;
        let diff = product.add(&r)?.sub(&dividend)?;
        bounds.push(bf_le(diff.clone()));
        bounds.push(bf_le(diff.neg()?));
        return Some(if quotient { q } else { r });
    }
    let abs_less = if divisor_positive {
        if dividend_nonnegative {
            // 0 <= x < d
            proves(&bf_le(dividend.clone().sub(&divisor)?.add_const(1)?), fresh)
        } else if dividend_nonpositive {
            // d > 0 and -d < x <= 0
            proves(
                &bf_le(dividend.clone().add(&divisor)?.neg()?.add_const(1)?),
                fresh,
            )
        } else {
            false
        }
    } else if dividend_nonnegative {
        // d < 0 and 0 <= x < -d
        proves(&bf_le(dividend.clone().add(&divisor)?.add_const(1)?), fresh)
    } else if dividend_nonpositive {
        // x > d with d < 0
        proves(
            &bf_le(Lin::constant(1).sub(&dividend)?.add(&divisor)?),
            fresh,
        )
    } else {
        false
    };
    if abs_less {
        return Some(if quotient { Lin::constant(0) } else { dividend });
    }
    let key = (dividend.clone(), divisor.clone());
    let (q_var, r_var) = if let Some(&(q_var, r_var)) = fresh.divmod_pairs.get(&key) {
        (q_var, r_var)
    } else {
        let q_var = fresh.next_id();
        let r_var = fresh.next_id();
        fresh.divmod_pairs.insert(key, (q_var, r_var));
        (q_var, r_var)
    };
    let q = Lin::var(q_var);
    let r = Lin::var(r_var);
    if dividend_nonnegative {
        if divisor_positive {
            // 0 <= q <= x
            bounds.push(bf_le(q.neg()?));
            bounds.push(bf_le(q.clone().sub(&dividend)?));
        } else {
            // -x <= q <= 0
            bounds.push(bf_le(q.clone().add(&dividend)?.neg()?));
            bounds.push(bf_le(q.clone()));
        }
        // r has the dividend's sign and magnitude below |divisor|:
        // 0 <= r <= x and |r| <= |d| - 1.
        bounds.push(bf_le(r.neg()?));
        bounds.push(bf_le(r.clone().sub(&dividend)?));
    } else if dividend_nonpositive {
        if divisor_positive {
            // x <= q <= 0
            bounds.push(bf_le(dividend.clone().sub(&q)?));
            bounds.push(bf_le(q.clone()));
        } else {
            // 0 <= q <= -x
            bounds.push(bf_le(q.neg()?));
            bounds.push(bf_le(q.clone().add(&dividend)?));
        }
        // x <= r <= 0 and |r| <= |d| - 1.
        bounds.push(bf_le(r.clone()));
        bounds.push(bf_le(dividend.clone().sub(&r)?));
    } else if divisor_positive {
        // Dividend sign is unknown; encode the truncating quotient bounds
        // conditionally on the dividend sign (D224).
        let x_nonpos = bf_le(dividend.clone());
        let x_nonneg = bf_le(dividend.neg()?);
        // x >= 0 => 0 <= q <= x.
        bounds.push(bf_or(vec![bf_not(x_nonneg.clone()), bf_le(q.neg()?)]));
        bounds.push(bf_or(vec![
            bf_not(x_nonneg),
            bf_le(q.clone().sub(&dividend)?),
        ]));
        // x <= 0 => x <= q <= 0.
        bounds.push(bf_or(vec![bf_not(x_nonpos.clone()), bf_le(q.clone())]));
        bounds.push(bf_or(vec![
            bf_not(x_nonpos),
            bf_le(dividend.clone().sub(&q)?),
        ]));
    } else {
        // Dividend sign is unknown and divisor is negative: x >= 0 => -x <=
        // q <= 0; x <= 0 => 0 <= q <= -x.
        let x_nonpos = bf_le(dividend.clone());
        let x_nonneg = bf_le(dividend.neg()?);
        // x >= 0 => -x <= q <= 0.
        bounds.push(bf_or(vec![bf_not(x_nonneg.clone()), bf_le(q.clone())]));
        bounds.push(bf_or(vec![
            bf_not(x_nonneg),
            bf_le(q.clone().add(&dividend)?.neg()?),
        ]));
        // x <= 0 => 0 <= q <= -x.
        bounds.push(bf_or(vec![bf_not(x_nonpos.clone()), bf_le(q.neg()?)]));
        bounds.push(bf_or(vec![
            bf_not(x_nonpos),
            bf_le(q.clone().add(&dividend)?),
        ]));
    }
    if !dividend_nonnegative && !dividend_nonpositive {
        // Conditional remainder sign and magnitude bounds for unknown-sign
        // dividends (D225): x >= 0 => 0 <= r <= x; x <= 0 => x <= r <= 0.
        let x_nonpos = bf_le(dividend.clone());
        let x_nonneg = bf_le(dividend.neg()?);
        bounds.push(bf_or(vec![bf_not(x_nonneg.clone()), bf_le(r.neg()?)]));
        bounds.push(bf_or(vec![
            bf_not(x_nonneg),
            bf_le(r.clone().sub(&dividend)?),
        ]));
        bounds.push(bf_or(vec![bf_not(x_nonpos.clone()), bf_le(r.clone())]));
        bounds.push(bf_or(vec![
            bf_not(x_nonpos),
            bf_le(dividend.clone().sub(&r)?),
        ]));
    }
    if divisor_positive {
        // 1 - d <= r <= d - 1
        bounds.push(bf_le(Lin::constant(1).sub(&divisor)?.sub(&r)?));
        bounds.push(bf_le(r.clone().sub(&divisor)?.add_const(1)?));
    } else {
        // 1 + d <= r <= -d - 1
        bounds.push(bf_le(Lin::constant(1).add(&divisor)?.sub(&r)?));
        bounds.push(bf_le(r.clone().add(&divisor)?.add_const(1)?));
    }
    // Exact truncating identity q * d + r == x via the canonical nonlinear
    // product monomial (D222/D223/D224); unknown dividend sign keeps the
    // product tainted conservatively.
    let product_context = with_assumption_bounds(&context, bounds);
    let product = eval_nonlinear_mul(
        q.clone(),
        divisor.clone(),
        bounds,
        fresh,
        Some(&product_context),
    )?;
    let diff = product.add(&r)?.sub(&dividend)?;
    bounds.push(bf_le(diff.clone()));
    bounds.push(bf_le(diff.neg()?));
    Some(if quotient { q } else { r })
}

fn eval_tuple_order(
    left: &[Option<Sym>],
    right: &[Option<Sym>],
    ty: &Ty,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<(BF, BF)> {
    let Ty::Tuple(elems) = ty else {
        return None;
    };
    if left.len() != elems.len() || right.len() != elems.len() {
        return None;
    }
    let mut parts = Vec::with_capacity(elems.len());
    for (index, elem_ty) in elems.iter().enumerate() {
        let l = left[index].as_ref()?;
        let r = right[index].as_ref()?;
        let (lt, eq) = if matches!(elem_ty, Ty::Tuple(_)) {
            let (Sym::Struct(a), Sym::Struct(b)) = (l, r) else {
                return None;
            };
            eval_tuple_order(&a.fields, &b.fields, elem_ty, bounds, fresh, context)?
        } else {
            let Sym::Bool(lt) =
                eval_binary(BinOp::Lt, l.clone(), r.clone(), bounds, fresh, context)?
            else {
                return None;
            };
            let Sym::Bool(eq) =
                eval_binary(BinOp::Eq, l.clone(), r.clone(), bounds, fresh, context)?
            else {
                return None;
            };
            (lt, eq)
        };
        parts.push((lt, eq));
    }
    let mut iter = parts.into_iter();
    let (mut lt, mut eq) = iter.next()?;
    for (next_lt, next_eq) in iter {
        lt = bf_or(vec![lt, bf_and(vec![eq.clone(), next_lt])]);
        eq = bf_and(vec![eq, next_eq]);
    }
    Some((lt, eq))
}

fn eval_tuple_equality(
    left: &[Option<Sym>],
    right: &[Option<Sym>],
    ty: &Ty,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<BF> {
    let Ty::Tuple(elems) = ty else {
        return None;
    };
    if left.len() != elems.len() || right.len() != elems.len() {
        return None;
    }
    let mut parts = Vec::with_capacity(elems.len());
    for (index, elem_ty) in elems.iter().enumerate() {
        let l = left[index].as_ref()?;
        let r = right[index].as_ref()?;
        let bf = if matches!(elem_ty, Ty::Tuple(_)) {
            let (Sym::Struct(a), Sym::Struct(b)) = (l, r) else {
                return None;
            };
            eval_tuple_equality(&a.fields, &b.fields, elem_ty, bounds, fresh, context)?
        } else {
            let Sym::Bool(bf) =
                eval_binary(BinOp::Eq, l.clone(), r.clone(), bounds, fresh, context)?
            else {
                return None;
            };
            bf
        };
        parts.push(bf);
    }
    Some(bf_and(parts))
}

fn eval_binary(
    op: BinOp,
    left: Sym,
    right: Sym,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    if let (Sym::Vector(left_vec), Sym::Vector(right_vec)) = (&left, &right) {
        if left_vec.items.len() != right_vec.items.len() {
            return None;
        }
        let mut items = Vec::with_capacity(left_vec.items.len());
        for (left_item, right_item) in left_vec.items.iter().zip(&right_vec.items) {
            let (Some(left_item), Some(right_item)) = (left_item, right_item) else {
                return None;
            };
            let lane = eval_binary(
                op,
                left_item.clone(),
                right_item.clone(),
                bounds,
                fresh,
                context,
            )?;
            items.push(Some(lane));
        }
        return Some(Sym::Vector(VectorVal { items }));
    }
    match op {
        BinOp::Add => match (left, right) {
            (Sym::Int(a), Sym::Int(b)) => Some(Sym::Int(a.add(&b)?)),
            (Sym::Str(a), Sym::Str(b)) => Some(Sym::Str(str_concat(a, b)?)),
            _ => None,
        },
        BinOp::Sub => match (left, right) {
            (Sym::Int(a), Sym::Int(b)) => Some(Sym::Int(a.sub(&b)?)),
            _ => None,
        },
        BinOp::Mul => match (left, right) {
            (Sym::Int(a), Sym::Int(b)) => {
                if let Some(factor) = a.constant_value() {
                    Some(Sym::Int(b.scale(factor)?))
                } else if let Some(factor) = b.constant_value() {
                    Some(Sym::Int(a.scale(factor)?))
                } else {
                    Some(Sym::Int(eval_nonlinear_mul(a, b, bounds, fresh, context)?))
                }
            }
            _ => None,
        },
        BinOp::Div => match (left, right) {
            (Sym::Int(a), Sym::Int(b)) => {
                Some(Sym::Int(eval_divmod(a, b, true, bounds, fresh, context)?))
            }
            _ => None,
        },
        BinOp::Mod => match (left, right) {
            (Sym::Int(a), Sym::Int(b)) => {
                Some(Sym::Int(eval_divmod(a, b, false, bounds, fresh, context)?))
            }
            _ => None,
        },
        BinOp::And => match (left, right) {
            (Sym::Bool(a), Sym::Bool(b)) => Some(Sym::Bool(bf_and(vec![a, b]))),
            _ => None,
        },
        BinOp::Or => match (left, right) {
            (Sym::Bool(a), Sym::Bool(b)) => Some(Sym::Bool(bf_or(vec![a, b]))),
            _ => None,
        },
        BinOp::Eq | BinOp::Ne => match (left, right) {
            (Sym::Bool(a), Sym::Bool(b)) => {
                let eq = bf_or(vec![
                    bf_and(vec![a.clone(), b.clone()]),
                    bf_and(vec![bf_not(a.clone()), bf_not(b.clone())]),
                ]);
                let bf = if matches!(op, BinOp::Ne) {
                    bf_not(eq)
                } else {
                    eq
                };
                Some(Sym::Bool(bf))
            }
            (Sym::Int(a), Sym::Int(b)) => {
                let diff = a.sub(&b)?;
                let bf = if matches!(op, BinOp::Ne) {
                    bf_or(vec![
                        bf_le(diff.add_const(1)?),
                        bf_le(diff.neg()?.add_const(1)?),
                    ])
                } else {
                    bf_and(vec![bf_le(diff.clone()), bf_le(diff.neg()?)])
                };
                Some(Sym::Bool(bf))
            }
            (Sym::Str(a), Sym::Str(b)) => {
                let content_equal = match (&a.content, &b.content) {
                    (Some(left), Some(right)) => Some(left == right),
                    _ => match (&a.origin, &b.origin) {
                        (Some(left), Some(right)) if left == right => Some(true),
                        _ => None,
                    },
                };
                let equal_bf = match content_equal {
                    Some(equal) => BF::Const(equal),
                    None => {
                        let diff = a.len.sub(&b.len)?;
                        let len_equal = bf_and(vec![bf_le(diff.clone()), bf_le(diff.neg()?)]);
                        let empty_literal = matches!(&a.content, Some(text) if text.is_empty())
                            || matches!(&b.content, Some(text) if text.is_empty());
                        if empty_literal {
                            // The empty string is the unique string of length
                            // zero (D089), so no opaque content predicate is
                            // needed when either side is the empty literal.
                            // `str_equality_predicate` applies the same rule
                            // when cancellation leaves an empty core (D091).
                            len_equal
                        } else {
                            let opaque = match (str_origin(&a), str_origin(&b)) {
                                (Some(left), Some(right)) => {
                                    fresh.str_equality_predicate(&left, &right)
                                }
                                _ => BF::Var(OPAQUE_VAR_TAG | fresh.next_id()),
                            };
                            bf_and(vec![len_equal, opaque])
                        }
                    }
                };
                let bf = if matches!(op, BinOp::Ne) {
                    bf_not(equal_bf)
                } else {
                    equal_bf
                };
                Some(Sym::Bool(bf))
            }
            _ => None,
        },
        BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            let (Sym::Int(a), Sym::Int(b)) = (left, right) else {
                return None;
            };
            let diff = a.sub(&b)?;
            let bf = match op {
                BinOp::Le => bf_le(diff),
                BinOp::Lt => bf_le(diff.add_const(1)?),
                BinOp::Ge => bf_le(diff.neg()?),
                BinOp::Gt => bf_le(diff.neg()?.add_const(1)?),
                _ => unreachable!(),
            };
            Some(Sym::Bool(bf))
        }
    }
}

#[derive(Clone, Debug)]
enum PlaceStep {
    Field(usize),
    Index(usize),
    SymbolicIndex(Lin),
    /// Vector lane place step with a constant or symbolic index (D257).
    Lane(usize),
    SymbolicLane,
}

fn place_chain(
    expr: &Expr,
    env: &mut BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<(u32, Vec<PlaceStep>)> {
    let mut deferred_steps = Vec::new();
    let (root, mut path) =
        place_chain_inner(expr, env, bounds, fresh, context, &mut deferred_steps)?;
    // D176/D247: lowering keeps plain copy-local index operands deferred and
    // reads them only at final address evaluation, so a later sibling index
    // expression that mutates such a local changes the target. Refresh each
    // deferred plain-local step from the post-evaluation environment.
    for (step, local) in path.iter_mut().zip(deferred_steps) {
        let Some(local) = local else {
            continue;
        };
        let Some(Sym::Int(value)) = env.get(&local) else {
            return None;
        };
        let is_lane = matches!(step, PlaceStep::Lane(_) | PlaceStep::SymbolicLane);
        *step = if let Some(value) = value.constant_value() {
            if value < 0 {
                return None;
            }
            let index = usize::try_from(value).ok()?;
            if is_lane {
                PlaceStep::Lane(index)
            } else {
                PlaceStep::Index(index)
            }
        } else if is_lane {
            PlaceStep::SymbolicLane
        } else {
            PlaceStep::SymbolicIndex(value.clone())
        };
    }
    Some((root, path))
}

fn place_chain_inner(
    expr: &Expr,
    env: &mut BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
    deferred_steps: &mut Vec<Option<u32>>,
) -> Option<(u32, Vec<PlaceStep>)> {
    match &expr.kind {
        ExprKind::Local(id) => Some((*id as u32, Vec::new())),
        ExprKind::Field { base, field } => {
            let (root, mut path) =
                place_chain_inner(base, env, bounds, fresh, context, deferred_steps)?;
            path.push(PlaceStep::Field(*field));
            deferred_steps.push(None);
            Some((root, path))
        }
        ExprKind::Index { base, index } => {
            if matches!(base.ty, Ty::Vector(_, _)) {
                let (root, mut path) =
                    place_chain_inner(base, env, bounds, fresh, context, deferred_steps)?;
                let Sym::Int(value) = eval_expr(index, env, bounds, fresh, context)? else {
                    return None;
                };
                let deferred = match &index.kind {
                    ExprKind::Local(id) => Some(*id as u32),
                    _ => None,
                };
                if let Some(value) = value.constant_value() {
                    if value < 0 {
                        return None;
                    }
                    path.push(PlaceStep::Lane(usize::try_from(value).ok()?));
                } else {
                    path.push(PlaceStep::SymbolicLane);
                }
                deferred_steps.push(deferred);
                return Some((root, path));
            }
            let (root, mut path) =
                place_chain_inner(base, env, bounds, fresh, context, deferred_steps)?;
            let Sym::Int(value) = eval_expr(index, env, bounds, fresh, context)? else {
                return None;
            };
            let deferred = match &index.kind {
                ExprKind::Local(id) => Some(*id as u32),
                _ => None,
            };
            if let Some(value) = value.constant_value() {
                if value < 0 {
                    return None;
                }
                path.push(PlaceStep::Index(usize::try_from(value).ok()?));
            } else {
                path.push(PlaceStep::SymbolicIndex(value));
            }
            deferred_steps.push(deferred);
            Some((root, path))
        }
        _ => None,
    }
}

fn read_place_path(
    sym: &Sym,
    path: &[PlaceStep],
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
) -> Option<Sym> {
    let Some((step, rest)) = path.split_first() else {
        return Some(sym.clone());
    };
    match step {
        PlaceStep::Field(index) => {
            let Sym::Struct(container) = sym else {
                return None;
            };
            let index = usize::try_from(*index).ok()?;
            let field = container.fields.get(index)?.clone()?;
            read_place_path(&field, rest, bounds, fresh)
        }
        PlaceStep::Index(index) => {
            let Sym::List(list) = sym else {
                return None;
            };
            if let Some(items) = list.items.as_ref() {
                let item = items.get(*index)?.clone()?;
                list_index_bound(list, *index, bounds)?;
                return read_place_path(&item, rest, bounds, fresh);
            }
            if list.symbolic_havoc {
                return None;
            }
            if let Some(value) = list.writes.get(index) {
                list_index_bound(list, *index, bounds)?;
                return read_place_path(value, rest, bounds, fresh);
            }
            if !list.symbolic_writes.is_empty() {
                return None;
            }
            let element = fresh
                .read_list_element(list, *index)
                .or_else(|| fresh.read_fresh_shape_element(list, *index))?;
            list_index_bound(list, *index, bounds)?;
            read_place_path(&element, rest, bounds, fresh)
        }
        PlaceStep::Lane(index) => {
            let Sym::Vector(vector) = sym else {
                return None;
            };
            let item = vector.items.get(*index)?.clone()?;
            read_place_path(&item, rest, bounds, fresh)
        }
        PlaceStep::SymbolicLane => None,
        PlaceStep::SymbolicIndex(index) => {
            let Sym::List(list) = sym else {
                return None;
            };
            if let Some(items) = list.items.as_ref() {
                if list.symbolic_havoc {
                    return None;
                }
                // D250: literal-backed place reads use the same exact
                // conditional selection as expression reads (D226/D230).
                let element = literal_symbolic_element(items, list, index, bounds, fresh)?;
                return read_place_path(&element, rest, bounds, fresh);
            }
            let base = list_symbolic_base(&list.len)?;
            let element = symbolic_element_current(list, base, index, bounds, fresh)?;
            read_place_path(&element, rest, bounds, fresh)
        }
    }
}

fn write_place_path(
    sym: &mut Sym,
    path: &[PlaceStep],
    value: Sym,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> bool {
    let Some((step, rest)) = path.split_first() else {
        *sym = value;
        return true;
    };
    match step {
        PlaceStep::Field(index) => {
            let Sym::Struct(container) = sym else {
                return false;
            };
            let Some(slot) = container.fields.get_mut(*index) else {
                return false;
            };
            let Some(inner) = slot else {
                return false;
            };
            write_place_path(inner, rest, value, bounds, fresh, context)
        }
        PlaceStep::Index(index) => {
            let Sym::List(list) = sym else {
                return false;
            };
            if let Some(items) = list.items.as_mut() {
                let Some(slot) = items.get_mut(*index) else {
                    return false;
                };
                let Some(inner) = slot else {
                    return false;
                };
                return write_place_path(inner, rest, value, bounds, fresh, context);
            }
            if list.symbolic_havoc {
                return false;
            }
            // D182: an exact constant-index write only needs a bounded
            // modeled list, so freshly created nested lists (whose length is
            // an arbitrary variable rather than a parameter identity) can
            // record the written element. Reads of other indices stay
            // unknown because `read_list_element` still rejects them, and
            // parameter-backed lists keep the path depth/index guards.
            if fresh_shape_list(&list.len) {
                if rest.is_empty() {
                    return constant_list_store(list, *index, value, bounds, fresh, context);
                }
                // D183: an unwritten nested element on a fresh-shape list is
                // synthesized from the element shape and marked tainted so
                // counterexamples depending on its arbitrary parts stay
                // unknown, while exact writes below the synthesized element
                // remain tracked in its `writes` map.
                let existing = list.writes.get(index).cloned();
                let Some(mut element) =
                    existing.or_else(|| fresh.read_fresh_shape_element(list, *index))
                else {
                    return false;
                };
                if !write_place_path(&mut element, rest, value, bounds, fresh, context) {
                    return false;
                }
                return constant_list_store(list, *index, element, bounds, fresh, context);
            }
            if fresh.read_list_element(list, *index).is_none() {
                return false;
            }
            if rest.is_empty() {
                return constant_list_store(list, *index, value, bounds, fresh, context);
            }
            let current = match list.writes.get(index) {
                Some(existing) => Some(existing.clone()),
                None => fresh.read_list_element(list, *index),
            };
            let Some(mut element) = current else {
                return false;
            };
            if !write_place_path(&mut element, rest, value, bounds, fresh, context) {
                return false;
            }
            constant_list_store(list, *index, element, bounds, fresh, context)
        }
        PlaceStep::Lane(index) => {
            let Sym::Vector(vector) = sym else {
                return false;
            };
            let Some(slot) = vector.items.get_mut(*index) else {
                return false;
            };
            if rest.is_empty() {
                *slot = Some(value);
                return true;
            }
            let Some(inner) = slot else {
                return false;
            };
            write_place_path(inner, rest, value, bounds, fresh, context)
        }
        PlaceStep::SymbolicLane => false,
        PlaceStep::SymbolicIndex(index) => {
            let Sym::List(list) = sym else {
                return false;
            };
            if list.items.is_some() {
                return symbolic_literal_list_store(
                    list,
                    index.clone(),
                    rest,
                    value,
                    bounds,
                    fresh,
                    context,
                );
            }
            if rest.is_empty() {
                let stored =
                    symbolic_list_store(list, index.clone(), value, bounds, fresh, context);
                if stored {
                    list.symbolic_initial.remove(index);
                }
                return stored;
            }
            let Some(base) = list_symbolic_base(&list.len) else {
                return false;
            };
            let Some(mut element) = symbolic_element_current(list, base, index, bounds, fresh)
            else {
                return false;
            };
            let initial = element.clone();
            let had_write = list.symbolic_writes.contains_key(index);
            if !write_place_path(&mut element, rest, value, bounds, fresh, context) {
                return false;
            }
            if !symbolic_list_store(list, index.clone(), element, bounds, fresh, context) {
                return false;
            }
            if !had_write && !list.symbolic_initial.contains_key(index) {
                list.symbolic_initial.insert(index.clone(), initial);
            }
            true
        }
    }
}

fn eval_linear_int(expr: &Expr, env: &BTreeMap<u32, Sym>) -> Option<Lin> {
    match &expr.kind {
        ExprKind::Int(value) => Some(Lin::constant(*value as i128)),
        ExprKind::Local(id) => match env.get(&(*id as u32))? {
            Sym::Int(lin) => Some(lin.clone()),
            _ => None,
        },
        ExprKind::Unary {
            op: UnaryOp::Neg,
            expr,
        } => eval_linear_int(expr, env)?.neg(),
        ExprKind::Binary { op, lhs, rhs } => {
            let left = eval_linear_int(lhs, env)?;
            let right = eval_linear_int(rhs, env)?;
            match op {
                BinOp::Add => left.add(&right),
                BinOp::Sub => left.sub(&right),
                BinOp::Mul => {
                    if let Some(factor) = left.constant_value() {
                        right.scale(factor)
                    } else if let Some(factor) = right.constant_value() {
                        left.scale(factor)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Collect linear equality facts implied when `expr` has truth value
/// `truth` on the current path (D140/D185/D186). For a linear equality, the
/// first variable whose coefficient exactly divides every remaining
/// coefficient and the constant is refined to the negated rest divided by
/// that coefficient (subsuming single-variable constant refinement). Every
/// reported fact is a logical consequence of the branch condition, so
/// substitution into the environment is sound.
fn collect_refinements(
    expr: &Expr,
    truth: bool,
    env: &BTreeMap<u32, Sym>,
    out: &mut Vec<(LinVar, Lin)>,
) {
    match &expr.kind {
        ExprKind::Unary {
            op: UnaryOp::Not,
            expr,
        } => collect_refinements(expr, !truth, env, out),
        ExprKind::Binary { op, lhs, rhs } => match op {
            BinOp::Eq | BinOp::Ne => {
                let implies_equality = match op {
                    BinOp::Eq => truth,
                    BinOp::Ne => !truth,
                    _ => false,
                };
                if !implies_equality {
                    return;
                }
                let (Some(left), Some(right)) =
                    (eval_linear_int(lhs, env), eval_linear_int(rhs, env))
                else {
                    return;
                };
                let Some(diff) = left.sub(&right) else {
                    return;
                };
                for (&var, &coef) in &diff.coeffs {
                    if coef == 0 {
                        continue;
                    }
                    let mut rest = diff.clone();
                    rest.coeffs.remove(&var);
                    let Some(replacement) = rest.neg().and_then(|rest| rest.div_exact(coef)) else {
                        continue;
                    };
                    out.push((var, replacement));
                    return;
                }
            }
            BinOp::And if truth => {
                collect_refinements(lhs, true, env, out);
                collect_refinements(rhs, true, env, out);
            }
            BinOp::Or if !truth => {
                collect_refinements(lhs, false, env, out);
                collect_refinements(rhs, false, env, out);
            }
            _ => {}
        },
        _ => {}
    }
}

fn substitute_sym(sym: &Sym, var: LinVar, replacement: &Lin) -> Option<Sym> {
    Some(match sym {
        Sym::Int(lin) => Sym::Int(lin.substitute_lin_var(var, replacement)?),
        Sym::Bool(bf) => Sym::Bool(bf_substitute_lin(bf, var, replacement)?),
        Sym::Str(value) => Sym::Str(StrVal {
            len: value.len.substitute_lin_var(var, replacement)?,
            content: value.content.clone(),
            origin: value.origin.clone(),
        }),
        Sym::List(list) => Sym::List(ListVal {
            len: list.len.substitute_lin_var(var, replacement)?,
            items: match &list.items {
                Some(items) => Some(
                    items
                        .iter()
                        .map(|item| {
                            item.as_ref()
                                .map(|sym| substitute_sym(sym, var, replacement))
                        })
                        .collect::<Option<Vec<_>>>()?,
                ),
                None => None,
            },
            elem_shape: list.elem_shape.clone(),
            writes: list
                .writes
                .iter()
                .map(|(index, sym)| Some((*index, substitute_sym(sym, var, replacement)?)))
                .collect::<Option<BTreeMap<_, _>>>()?,
            symbolic_writes: {
                let mut out = BTreeMap::new();
                for (key, sym) in &list.symbolic_writes {
                    let key = key.substitute_lin_var(var, replacement)?;
                    let sym = substitute_sym(sym, var, replacement)?;
                    if out.insert(key, sym).is_some() {
                        return None;
                    }
                }
                out
            },
            symbolic_havoc: list.symbolic_havoc,
            symbolic_initial: {
                let mut out = BTreeMap::new();
                for (key, sym) in &list.symbolic_initial {
                    let key = key.substitute_lin_var(var, replacement)?;
                    let sym = substitute_sym(sym, var, replacement)?;
                    if out.insert(key, sym).is_some() {
                        return None;
                    }
                }
                out
            },
            symbolic_partitioned: list.symbolic_partitioned,
        }),
        Sym::Struct(container) => Sym::Struct(StructVal {
            fields: container
                .fields
                .iter()
                .map(|field| {
                    field
                        .as_ref()
                        .map(|sym| substitute_sym(sym, var, replacement))
                })
                .collect::<Option<Vec<_>>>()?,
        }),
        Sym::Enum(value) => Sym::Enum(EnumVal {
            variant: value.variant,
            disc: match &value.disc {
                Some(disc) => Some(disc.substitute_lin_var(var, replacement)?),
                None => None,
            },
            fields: value
                .fields
                .iter()
                .map(|field| {
                    field
                        .as_ref()
                        .map(|sym| substitute_sym(sym, var, replacement))
                })
                .collect::<Option<Vec<_>>>()?,
        }),
        Sym::Vector(value) => Sym::Vector(VectorVal {
            items: value
                .items
                .iter()
                .map(|item| {
                    item.as_ref()
                        .map(|sym| substitute_sym(sym, var, replacement))
                })
                .collect::<Option<Vec<_>>>()?,
        }),
    })
}

fn refine_state(state: &mut State, refinements: &[(LinVar, Lin)]) {
    let mut pending = refinements.to_vec();
    for index in 0..pending.len() {
        let (var, replacement) = pending[index].clone();
        for sym in state.env.values_mut() {
            if let Some(updated) = substitute_sym(sym, var, &replacement) {
                *sym = updated;
            }
        }
        if let Some(path) = bf_substitute_lin(&state.path, var, &replacement) {
            state.path = path;
        }
        // `summary_path` intentionally stays unrefined so exported summary
        // conditions retain the caller-visible branch guard (D239).
        for later in pending[index + 1..].iter_mut() {
            if let Some(updated) = later.1.substitute_lin_var(var, &replacement) {
                later.1 = updated;
            }
        }
    }
}

#[derive(Clone)]
struct State {
    env: BTreeMap<u32, Sym>,
    path: BF,
    /// Unrefined path conditions used when exporting branch-summary cases
    /// (D239): equality refinements simplify `path` for internal reasoning but
    /// must not erase caller-visible guards from summary conditions.
    summary_path: BF,
    ok: bool,
    unknown_causes: Vec<UnknownCause>,
}

impl State {
    fn unknown(mut self) -> Self {
        if self.ok {
            self.ok = false;
            self.unknown_causes = vec![UnknownCause::OutOfFragment];
        }
        self
    }

    fn budget(mut self, cause: UnknownCause) -> Self {
        if self.ok {
            self.ok = false;
            self.unknown_causes = vec![cause];
        }
        self
    }

    fn with_unknown_causes(mut self, causes: impl IntoIterator<Item = UnknownCause>) -> Self {
        let mut collected: Vec<UnknownCause> = causes.into_iter().collect();
        collected.sort();
        collected.dedup();
        if collected.is_empty() {
            collected.push(UnknownCause::OutOfFragment);
        }
        if self.ok {
            self.ok = false;
            self.unknown_causes = collected;
        }
        self
    }

    fn causes(&self) -> Vec<UnknownCause> {
        if self.unknown_causes.is_empty() {
            vec![UnknownCause::OutOfFragment]
        } else {
            self.unknown_causes.clone()
        }
    }
}

fn apply_bounds(state: &mut State, bounds: Vec<BF>) {
    if bounds.is_empty() {
        return;
    }
    let path = std::mem::replace(&mut state.path, BF::Const(true));
    let summary_path = std::mem::replace(&mut state.summary_path, BF::Const(true));
    let joined = bf_and(bounds);
    state.path = bf_and(vec![path, joined.clone()]);
    state.summary_path = bf_and(vec![summary_path, joined]);
}

fn with_assumption_bounds(assumptions: &BF, bounds: &[BF]) -> BF {
    if bounds.is_empty() {
        assumptions.clone()
    } else {
        bf_and(vec![assumptions.clone(), bf_and(bounds.to_vec())])
    }
}

#[derive(Default)]
struct Flow {
    normal: Vec<State>,
    breaks: Vec<State>,
    continues: Vec<State>,
}

enum LoopCondition<'a> {
    While(&'a Expr),
    ForRange { var: u32, end: Sym },
    ForList { var: u32, index: u32, len: Lin },
}

fn eval_loop_cond(
    cond: &LoopCondition<'_>,
    env: &mut BTreeMap<u32, Sym>,
    bounds: &mut Vec<BF>,
    fresh: &mut Fresh,
    context: Option<&BF>,
) -> Option<Sym> {
    match cond {
        LoopCondition::While(expr) => match eval_expr(expr, env, bounds, fresh, context)? {
            Sym::Bool(bf) => Some(Sym::Bool(bf)),
            _ => None,
        },
        LoopCondition::ForRange { var, end } => {
            let Sym::Int(index) = env.get(var)?.clone() else {
                return None;
            };
            eval_binary(
                BinOp::Lt,
                Sym::Int(index),
                end.clone(),
                bounds,
                fresh,
                context,
            )
        }
        LoopCondition::ForList { index, len, .. } => {
            let Sym::Int(index) = env.get(index)?.clone() else {
                return None;
            };
            eval_binary(
                BinOp::Lt,
                Sym::Int(index),
                Sym::Int(len.clone()),
                bounds,
                fresh,
                context,
            )
        }
    }
}

struct ExecCtx<'a> {
    function: &'a Function,
    defs: TypeDefs<'a>,
    requires_assumptions: BF,
    returns: Vec<State>,
    return_values: Vec<Option<Sym>>,
    fresh: Fresh,
    steps: usize,
}

const MAX_STATES: usize = 64;
const MAX_STEPS: usize = 200_000;

impl<'a> ExecCtx<'a> {
    fn fresh_var(&mut self) -> u32 {
        let id = self.fresh.next_id();
        id as u32
    }

    fn fresh_length_var(&mut self) -> Lin {
        Lin::length_var(self.fresh_var())
    }

    fn fresh_like(&mut self, sym: &Sym) -> Sym {
        self.fresh.fresh_like(sym)
    }

    fn fresh_unknown_enum(&mut self) -> Sym {
        let id = self.fresh_var();
        Sym::Enum(EnumVal {
            variant: None,
            disc: Some(Lin::var(id)),
            fields: Vec::new(),
        })
    }

    fn fresh_for_ty(&mut self, ty: &Ty) -> Option<Sym> {
        match ty {
            Ty::Int => Some(Sym::Int(Lin::var(self.fresh_var()))),
            Ty::Bool => Some(Sym::Bool(BF::Var(self.fresh_var() as LinVar))),
            Ty::List(inner) => Some(Sym::List(ListVal {
                len: self.fresh_length_var(),
                items: None,
                elem_shape: elem_shape_for_ty(inner, self.defs),
                writes: BTreeMap::new(),
                symbolic_writes: BTreeMap::new(),
                symbolic_havoc: false,
                symbolic_initial: BTreeMap::new(),
                symbolic_partitioned: false,
            })),
            Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => Some(self.fresh_unknown_enum()),
            Ty::Str => {
                let id = self.fresh_var();
                Some(Sym::Str(StrVal {
                    len: Lin::length_var(id),
                    content: None,
                    origin: Some(StrOrigin::Atom(id as u64)),
                }))
            }
            Ty::Struct(name) => {
                let field_tys: Vec<Ty> = self
                    .defs
                    .struct_def(name)?
                    .fields
                    .iter()
                    .map(|field| field.ty.clone())
                    .collect();
                let mut fields = Vec::with_capacity(field_tys.len());
                for field_ty in &field_tys {
                    fields.push(self.fresh_for_ty(field_ty));
                }
                Some(Sym::Struct(StructVal { fields }))
            }
            Ty::Tuple(elems) => {
                let mut fields = Vec::with_capacity(elems.len());
                for elem in elems {
                    fields.push(self.fresh_for_ty(elem));
                }
                Some(Sym::Struct(StructVal { fields }))
            }
            _ => None,
        }
    }

    fn fresh_local(&mut self, id: u32) -> Option<Sym> {
        let ty = self.function.locals.get(id as usize)?.ty.clone();
        self.fresh_for_ty(&ty)
    }

    fn enum_payload(
        &mut self,
        disc: &Lin,
        variant: u32,
        index: usize,
        binding: u32,
    ) -> Option<Sym> {
        let key = (disc.clone(), variant, index);
        if let Some(cached) = self.fresh.enum_payloads.get(&key) {
            return cached.clone();
        }
        let ty = self
            .function
            .locals
            .get(binding as usize)
            .map(|local| local.ty.clone());
        let sym = ty.and_then(|ty| self.fresh_for_ty(&ty));
        self.fresh.enum_payloads.insert(key, sym.clone());
        sym
    }

    fn bind_match_arm(
        &mut self,
        state: &mut State,
        arm: &crate::hir::MatchArm,
        payload: Option<&[Option<Sym>]>,
        disc: Option<&Lin>,
    ) {
        for (index, &binding) in arm.bindings.iter().enumerate() {
            let sym = match (payload, disc) {
                (Some(fields), _) => fields.get(index).and_then(|field| field.clone()),
                (None, Some(disc)) => self.enum_payload(disc, arm.variant, index, binding),
                (None, None) => None,
            };
            match sym {
                Some(sym) => {
                    state.env.insert(binding, sym);
                }
                None => {
                    state.env.remove(&binding);
                }
            }
        }
    }

    fn exec_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[crate::hir::MatchArm],
        states: Vec<State>,
    ) -> Flow {
        let mut normal = Vec::new();
        let mut breaks = Vec::new();
        let mut continues = Vec::new();
        for mut state in states {
            if !state.ok {
                normal.push(state.unknown());
                continue;
            }
            let mut bounds = Vec::new();
            let context = bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
            let Some(Sym::Enum(value)) = eval_expr(
                scrutinee,
                &mut state.env,
                &mut bounds,
                &mut self.fresh,
                Some(&context),
            ) else {
                normal.push(state.unknown());
                continue;
            };
            let mut state = state;
            apply_bounds(&mut state, bounds);
            match value.variant {
                Some(variant) => {
                    let Some(arm) = arms.iter().find(|arm| arm.variant == variant) else {
                        normal.push(state.unknown());
                        continue;
                    };
                    let mut arm_state = state;
                    self.bind_match_arm(&mut arm_state, arm, Some(&value.fields), None);
                    let flow = self.exec_stmts(&arm.body, vec![arm_state]);
                    normal.extend(flow.normal);
                    breaks.extend(flow.breaks);
                    continues.extend(flow.continues);
                }
                None => {
                    let Some(disc) = value.disc else {
                        normal.push(state.unknown());
                        continue;
                    };
                    // D386: refine concrete discriminant/tag reasoning from
                    // the current path and requires assumptions. When the
                    // constraints leave exactly one feasible variant, execute
                    // that arm directly instead of splitting impossible arms.
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let mut feasible = Vec::new();
                    let mut concrete_failed = false;
                    for arm in arms {
                        let Some(eq) = disc_eq(&disc, arm.variant) else {
                            concrete_failed = true;
                            break;
                        };
                        let possible = !matches!(
                            sat_bf(&bf_and(vec![context.clone(), eq.clone()])),
                            SatResult::Unsat
                        );
                        if possible {
                            feasible.push(arm);
                        }
                    }
                    if !concrete_failed && feasible.len() == 1 {
                        let arm = feasible[0];
                        let Some(eq) = disc_eq(&disc, arm.variant) else {
                            normal.push(state.unknown());
                            continue;
                        };
                        let mut arm_state = state;
                        arm_state.path = bf_and(vec![arm_state.path, eq.clone()]);
                        arm_state.summary_path = bf_and(vec![arm_state.summary_path, eq]);
                        self.bind_match_arm(&mut arm_state, arm, None, Some(&disc));
                        let flow = self.exec_stmts(&arm.body, vec![arm_state]);
                        normal.extend(flow.normal);
                        breaks.extend(flow.breaks);
                        continues.extend(flow.continues);
                    } else {
                        for arm in arms {
                            let Some(eq) = disc_eq(&disc, arm.variant) else {
                                normal.push(state.clone().unknown());
                                continue;
                            };
                            let mut arm_state = state.clone();
                            arm_state.path = bf_and(vec![arm_state.path, eq.clone()]);
                            arm_state.summary_path = bf_and(vec![arm_state.summary_path, eq]);
                            self.bind_match_arm(&mut arm_state, arm, None, Some(&disc));
                            let flow = self.exec_stmts(&arm.body, vec![arm_state]);
                            normal.extend(flow.normal);
                            breaks.extend(flow.breaks);
                            continues.extend(flow.continues);
                        }
                    }
                }
            }
        }
        Flow {
            normal,
            breaks,
            continues,
        }
    }

    fn exec_stmts(&mut self, stmts: &[Stmt], mut states: Vec<State>) -> Flow {
        let mut breaks = Vec::new();
        let mut continues = Vec::new();
        for stmt in stmts {
            if states.is_empty() {
                break;
            }
            let flow = self.exec_stmt(stmt, states);
            states = flow.normal;
            breaks.extend(flow.breaks);
            continues.extend(flow.continues);
        }
        Flow {
            normal: states,
            breaks,
            continues,
        }
    }

    fn exec_stmt(&mut self, stmt: &Stmt, states: Vec<State>) -> Flow {
        self.steps += 1;
        if self.steps > MAX_STEPS {
            return Flow {
                normal: states
                    .into_iter()
                    .map(|state| state.budget(UnknownCause::StepBudget))
                    .collect(),
                breaks: Vec::new(),
                continues: Vec::new(),
            };
        }
        match stmt {
            Stmt::Block { body, .. } => self.exec_stmts(body, states),
            Stmt::Assign { local, expr, .. } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    match eval_expr(
                        expr,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) {
                        Some(sym) => {
                            apply_bounds(&mut state, bounds);
                            state.env.insert(*local as u32, sym);
                            normal.push(state);
                        }
                        None => {
                            state.env.remove(&(*local as u32));
                            normal.push(state.unknown());
                        }
                    }
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::AssignPlace { target, value, .. } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let Some(value_sym) = eval_expr(
                        value,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        if let Some(root) = target.place_root_local() {
                            state.env.remove(&root);
                        }
                        normal.push(state.unknown());
                        continue;
                    };
                    let Some((root, path)) = place_chain(
                        target,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        if let Some(root) = target.place_root_local() {
                            state.env.remove(&root);
                        }
                        normal.push(state.unknown());
                        continue;
                    };
                    if path.is_empty() {
                        state.env.remove(&root);
                        normal.push(state.unknown());
                        continue;
                    }
                    let target_mutated = mutated_locals(target, &self.fresh.mut_ref_sites);
                    let Some(value_sym) =
                        refresh_deferred_local(value, &target_mutated, &state.env, value_sym)
                    else {
                        state.env.remove(&root);
                        normal.push(state.unknown());
                        continue;
                    };
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let updated = state.env.get(&root).cloned().and_then(|mut base| {
                        write_place_path(
                            &mut base,
                            &path,
                            value_sym,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        )
                        .then_some(base)
                    });
                    match updated {
                        Some(base) => {
                            apply_bounds(&mut state, bounds);
                            state.env.insert(root, base);
                            normal.push(state);
                        }
                        None => {
                            state.env.remove(&root);
                            normal.push(state.unknown());
                        }
                    }
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::CompoundAssign {
                target, op, value, ..
            } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    if let ExprKind::Local(id) = &target.kind {
                        let id = *id as u32;
                        // D174: compound assignment evaluates the RHS before
                        // reading the old target value, so a mutating RHS call
                        // updates the target that the operation then reads.
                        let mut bounds = Vec::new();
                        let context =
                            bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                        let Some(rhs) = eval_expr(
                            value,
                            &mut state.env,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        ) else {
                            state.env.remove(&id);
                            normal.push(state.unknown());
                            continue;
                        };
                        let Some(old) = state.env.get(&id).cloned() else {
                            state.env.remove(&id);
                            normal.push(state.unknown());
                            continue;
                        };
                        match eval_binary(
                            *op,
                            old,
                            rhs,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        ) {
                            Some(sym) => {
                                apply_bounds(&mut state, bounds);
                                state.env.insert(id, sym);
                                normal.push(state);
                            }
                            None => {
                                state.env.remove(&id);
                                normal.push(state.unknown());
                            }
                        }
                        continue;
                    }
                    // Field/list-element place chains update modeled symbols;
                    // symbolic indices and unmodeled places stay `unknown`
                    // (D055/D058).
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let Some(rhs) = eval_expr(
                        value,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        if let Some(root) = target.place_root_local() {
                            state.env.remove(&root);
                        }
                        normal.push(state.unknown());
                        continue;
                    };
                    let Some((root, path)) = place_chain(
                        target,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        if let Some(root) = target.place_root_local() {
                            state.env.remove(&root);
                        }
                        normal.push(state.unknown());
                        continue;
                    };
                    if path.is_empty() {
                        state.env.remove(&root);
                        normal.push(state.unknown());
                        continue;
                    }
                    let target_mutated = mutated_locals(target, &self.fresh.mut_ref_sites);
                    let Some(rhs) = refresh_deferred_local(value, &target_mutated, &state.env, rhs)
                    else {
                        state.env.remove(&root);
                        normal.push(state.unknown());
                        continue;
                    };
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let updated = state.env.get(&root).cloned().and_then(|mut base| {
                        let old = read_place_path(&base, &path, &mut bounds, &mut self.fresh)?;
                        let result = eval_binary(
                            *op,
                            old,
                            rhs,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        )?;
                        write_place_path(
                            &mut base,
                            &path,
                            result,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        )
                        .then_some(base)
                    });
                    match updated {
                        Some(base) => {
                            apply_bounds(&mut state, bounds);
                            state.env.insert(root, base);
                            normal.push(state);
                        }
                        None => {
                            state.env.remove(&root);
                            normal.push(state.unknown());
                        }
                    }
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::OperatorCompoundPlace {
                target,
                value,
                method,
                shape,
                ..
            } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let root_local = target.place_root_local();
                    let fail = |state: &mut State, normal: &mut Vec<State>| {
                        if let Some(root) = root_local {
                            state.env.remove(&root);
                        }
                        normal.push(state.clone().unknown());
                    };
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let mut bounds = Vec::new();
                    let Some(value_sym) = eval_expr(
                        value,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    let Some((root, path)) = place_chain(
                        target,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    let target_mutated = mutated_locals(target, &self.fresh.mut_ref_sites);
                    let Some(value_sym) =
                        refresh_deferred_local(value, &target_mutated, &state.env, value_sym)
                    else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    let Some(root_sym) = state.env.get(&root).cloned() else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    let Some(target_sym) =
                        read_place_path(&root_sym, &path, &mut bounds, &mut self.fresh)
                    else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    let Some(summary) = self.fresh.summaries.get(&method).cloned() else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    let shape = *shape;
                    let (args, target_index) = match shape {
                        crate::hir::CompoundPlaceShape::ForwardInPlace
                        | crate::hir::CompoundPlaceShape::ForwardBinary => {
                            ([target_sym.clone(), value_sym.clone()], 0usize)
                        }
                        crate::hir::CompoundPlaceShape::ReverseInPlace
                        | crate::hir::CompoundPlaceShape::ReverseBinary => {
                            ([value_sym.clone(), target_sym.clone()], 1usize)
                        }
                    };
                    let value_local = match &value.kind {
                        ExprKind::Local(id) => Some(*id as u32),
                        _ => None,
                    };
                    let arg_locals = if target_index == 0 {
                        [Some(root), value_local]
                    } else {
                        [value_local, Some(root)]
                    };
                    let want_result = matches!(
                        shape,
                        crate::hir::CompoundPlaceShape::ForwardBinary
                            | crate::hir::CompoundPlaceShape::ReverseBinary
                    );
                    let Some(prepared) = prepare_summary_call_with_args(
                        &summary,
                        &args,
                        &arg_locals,
                        &mut bounds,
                        &mut self.fresh,
                        want_result,
                        Some(&context),
                    ) else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    // D250: forward/reverse operator methods on a place
                    // target reuse the method summary; mut-ref receiver
                    // updates and binary results are written back to the
                    // one-time target place path.
                    let final_target = if want_result {
                        let Some(result) = prepared.result else {
                            fail(&mut state, &mut normal);
                            continue;
                        };
                        result
                    } else {
                        prepared
                            .updates
                            .iter()
                            .rev()
                            .find(|(local, _)| *local == root)
                            .map(|(_, value)| value.clone())
                            .unwrap_or(target_sym)
                    };
                    for (local, updated) in prepared.updates {
                        if local != root {
                            state.env.insert(local, updated);
                        }
                    }
                    let Some(mut base) = state.env.get(&root).cloned() else {
                        fail(&mut state, &mut normal);
                        continue;
                    };
                    if !write_place_path(
                        &mut base,
                        &path,
                        final_target,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) {
                        fail(&mut state, &mut normal);
                        continue;
                    }
                    apply_bounds(&mut state, bounds);
                    state.env.insert(root, base);
                    normal.push(state);
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::Swap { first, second, .. } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    // Whole-local, field-chain, and constant-index list places
                    // exchange modeled symbols; symbolic indices stay `unknown`
                    // (D048/D056/D058).
                    let roots = [first.place_root_local(), second.place_root_local()];
                    let remove_roots = |state: &mut State| {
                        for root in roots {
                            if let Some(id) = root {
                                state.env.remove(&id);
                            }
                        }
                    };
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let Some((root_a, path_a)) = place_chain(
                        first,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        remove_roots(&mut state);
                        normal.push(state.unknown());
                        continue;
                    };
                    let Some((root_b, path_b)) = place_chain(
                        second,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        remove_roots(&mut state);
                        normal.push(state.unknown());
                        continue;
                    };
                    let first_sym = state.env.get(&root_a).and_then(|base| {
                        read_place_path(base, &path_a, &mut bounds, &mut self.fresh)
                    });
                    let second_sym = state.env.get(&root_b).and_then(|base| {
                        read_place_path(base, &path_b, &mut bounds, &mut self.fresh)
                    });
                    let (Some(left), Some(right)) = (first_sym, second_sym) else {
                        remove_roots(&mut state);
                        normal.push(state.unknown());
                        continue;
                    };
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let mut ok = true;
                    for (root, path, value) in [
                        (root_a, &path_a, right.clone()),
                        (root_b, &path_b, left.clone()),
                    ] {
                        let Some(mut base) = state.env.get(&root).cloned() else {
                            ok = false;
                            break;
                        };
                        if !write_place_path(
                            &mut base,
                            path,
                            value,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        ) {
                            ok = false;
                            break;
                        }
                        state.env.insert(root, base);
                    }
                    if ok {
                        apply_bounds(&mut state, bounds);
                        normal.push(state);
                    } else {
                        remove_roots(&mut state);
                        normal.push(state.unknown());
                    }
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::ParallelAssign {
                targets, values, ..
            } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let roots: Vec<Option<u32>> =
                        targets.iter().map(Expr::place_root_local).collect();
                    let mut valid = true;
                    // Parallel semantics: evaluate every RHS against the
                    // pre-statement environment, then target indices
                    // left-to-right, then store left-to-right (D043/D049/
                    // D056/D058).
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let mut results = Vec::with_capacity(values.len());
                    for value in values {
                        // D251: a side-effect-free RHS that leaves the
                        // fragment leaves only its own target unmodeled;
                        // mutating failed RHS expressions keep the whole
                        // statement conservatively unknown.
                        let mut value_bounds = Vec::new();
                        match eval_expr(
                            value,
                            &mut state.env,
                            &mut value_bounds,
                            &mut self.fresh,
                            Some(&context),
                        ) {
                            Some(sym) => {
                                bounds.extend(value_bounds);
                                results.push(Some(sym));
                            }
                            None => {
                                if expr_may_mutate_locals(value, &self.fresh.mut_ref_sites) {
                                    valid = false;
                                    break;
                                }
                                results.push(None);
                            }
                        }
                    }
                    let mut places = Vec::with_capacity(targets.len());
                    if valid {
                        for target in targets {
                            match place_chain(
                                target,
                                &mut state.env,
                                &mut bounds,
                                &mut self.fresh,
                                Some(&context),
                            ) {
                                Some(place) => places.push(place),
                                None => {
                                    valid = false;
                                    break;
                                }
                            }
                        }
                    }
                    if !valid {
                        for root in &roots {
                            if let Some(id) = root {
                                state.env.remove(id);
                            }
                        }
                        normal.push(state.unknown());
                        continue;
                    }
                    let mut ok = true;
                    for ((root, path), sym) in places.into_iter().zip(results) {
                        let Some(sym) = sym else {
                            state.env.remove(&root);
                            continue;
                        };
                        let Some(mut base) = state.env.get(&root).cloned() else {
                            ok = false;
                            break;
                        };
                        if !write_place_path(
                            &mut base,
                            &path,
                            sym,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        ) {
                            ok = false;
                            break;
                        }
                        state.env.insert(root, base);
                    }
                    if ok {
                        apply_bounds(&mut state, bounds);
                        normal.push(state);
                    } else {
                        for root in &roots {
                            if let Some(id) = root {
                                state.env.remove(id);
                            }
                        }
                        normal.push(state.unknown());
                    }
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::Destructure { value, targets } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let root = eval_expr(
                        value,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    );
                    let Some(root) = root else {
                        for target in targets {
                            if let Some(local) = target.local {
                                state.env.remove(&(local as u32));
                            }
                        }
                        normal.push(state.unknown());
                        continue;
                    };
                    apply_bounds(&mut state, bounds);
                    // D249: destructuring a partially modeled tuple/struct
                    // binds each modeled target and leaves unmodeled targets
                    // (for example `Vector` elements) out of the environment
                    // instead of poisoning unrelated facts in the statement.
                    for target in targets {
                        let Some(local) = target.local else {
                            continue;
                        };
                        let mut current = Some(root.clone());
                        for &index in &target.path {
                            current = current.and_then(|sym| match sym {
                                Sym::Struct(container) => {
                                    container.fields.get(index).cloned().flatten()
                                }
                                _ => None,
                            });
                        }
                        match current {
                            Some(sym) => {
                                state.env.insert(local as u32, sym);
                            }
                            None => {
                                state.env.remove(&(local as u32));
                            }
                        }
                    }
                    normal.push(state);
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::Expr(expr) => {
                let mut normal = Vec::new();
                for mut state in states {
                    if let ExprKind::Call {
                        callee: Callee::Function(id),
                        args,
                        ..
                    } = &expr.kind
                    {
                        if !state.ok {
                            normal.push(state);
                            continue;
                        }
                        let mut bounds = Vec::new();
                        let context =
                            bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                        if eval_statement_call(
                            *id,
                            args,
                            &mut state.env,
                            &mut bounds,
                            &mut self.fresh,
                            Some(&context),
                        )
                        .is_some()
                        {
                            apply_bounds(&mut state, bounds);
                            normal.push(state);
                        } else {
                            normal.push(state.unknown());
                        }
                        continue;
                    }
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    // D180: discarded non-function expressions (print/len/
                    // other calls and literals) apply modeled argument and
                    // operand effects; a failed expression that may mutate
                    // locals stays out of fragment, while a failed
                    // side-effect-free expression leaves locals unchanged.
                    let may_mutate = expr_may_mutate_locals(expr, &self.fresh.mut_ref_sites);
                    let mut bounds = Vec::new();
                    let result = match &expr.kind {
                        ExprKind::Call {
                            callee: Callee::Print,
                            args,
                            ..
                        } => {
                            let mut ok = true;
                            let context =
                                bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                            for arg in args {
                                if eval_expr(
                                    arg,
                                    &mut state.env,
                                    &mut bounds,
                                    &mut self.fresh,
                                    Some(&context),
                                )
                                .is_none()
                                    && expr_may_mutate_locals(arg, &self.fresh.mut_ref_sites)
                                {
                                    ok = false;
                                    break;
                                }
                            }
                            ok
                        }
                        _ => {
                            let context =
                                bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                            eval_expr(
                                expr,
                                &mut state.env,
                                &mut bounds,
                                &mut self.fresh,
                                Some(&context),
                            )
                            .is_some()
                        }
                    };
                    if result || !may_mutate {
                        if result {
                            apply_bounds(&mut state, bounds);
                        }
                        normal.push(state);
                    } else {
                        normal.push(state.unknown());
                    }
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::Return { value, .. } => {
                for mut state in states {
                    let mut return_sym = None;
                    if let Some(expr) = value {
                        if state.ok {
                            let mut bounds = Vec::new();
                            let context =
                                bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                            match eval_expr(
                                expr,
                                &mut state.env,
                                &mut bounds,
                                &mut self.fresh,
                                Some(&context),
                            ) {
                                Some(sym) => {
                                    apply_bounds(&mut state, bounds);
                                    return_sym = Some(sym.clone());
                                    if let Some(result_local) = self.function.result_local {
                                        state.env.insert(result_local as u32, sym);
                                    }
                                }
                                None => {
                                    if let Some(result_local) = self.function.result_local {
                                        state.env.remove(&(result_local as u32));
                                    }
                                    state = state.unknown();
                                }
                            }
                        } else if let Some(result_local) = self.function.result_local {
                            state.env.remove(&(result_local as u32));
                        }
                    }
                    self.returns.push(state);
                    self.return_values.push(return_sym);
                }
                Flow::default()
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                if states.len() >= MAX_STATES {
                    return Flow {
                        normal: states
                            .into_iter()
                            .map(|state| state.budget(UnknownCause::StateBudget))
                            .collect(),
                        ..Flow::default()
                    };
                }
                let mut then_states = Vec::new();
                let mut else_states = Vec::new();
                for mut state in states {
                    if !state.ok {
                        then_states.push(state.clone());
                        else_states.push(state);
                        continue;
                    }
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    match eval_expr(
                        cond,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) {
                        Some(Sym::Bool(bf)) => {
                            let mut base = state;
                            apply_bounds(&mut base, bounds);
                            let mut then_refinements = Vec::new();
                            let mut else_refinements = Vec::new();
                            collect_refinements(cond, true, &base.env, &mut then_refinements);
                            collect_refinements(cond, false, &base.env, &mut else_refinements);
                            let mut then_state = base.clone();
                            then_state.path = bf_and(vec![then_state.path, bf.clone()]);
                            then_state.summary_path =
                                bf_and(vec![then_state.summary_path, bf.clone()]);
                            refine_state(&mut then_state, &then_refinements);
                            let mut else_state = base;
                            let negated = bf_not(bf);
                            else_state.path = bf_and(vec![else_state.path, negated.clone()]);
                            else_state.summary_path =
                                bf_and(vec![else_state.summary_path, negated]);
                            refine_state(&mut else_state, &else_refinements);
                            then_states.push(then_state);
                            else_states.push(else_state);
                        }
                        _ => {
                            let unknown = state.unknown();
                            then_states.push(unknown.clone());
                            else_states.push(unknown);
                        }
                    }
                }
                let then_flow = self.exec_stmts(then_body, then_states);
                let else_flow = match else_body {
                    Some(body) => self.exec_stmts(body, else_states),
                    None => Flow {
                        normal: else_states,
                        ..Flow::default()
                    },
                };
                let mut normal = then_flow.normal;
                normal.extend(else_flow.normal);
                let mut breaks = then_flow.breaks;
                breaks.extend(else_flow.breaks);
                let mut continues = then_flow.continues;
                continues.extend(else_flow.continues);
                Flow {
                    normal,
                    breaks,
                    continues,
                }
            }
            Stmt::While {
                cond,
                invariants,
                body,
            } => {
                if invariants.is_empty() {
                    return Flow {
                        normal: states
                            .into_iter()
                            .map(|state| state.budget(UnknownCause::LoopInvariant))
                            .collect(),
                        ..Flow::default()
                    };
                }
                let cond = LoopCondition::While(cond);
                let mut normal = Vec::new();
                for state in states {
                    normal.extend(self.exec_loop_invariants(&cond, invariants, body, state));
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::For {
                var,
                start,
                end,
                invariants,
                body,
                ..
            } => {
                if invariants.is_empty() {
                    return Flow {
                        normal: states
                            .into_iter()
                            .map(|state| state.budget(UnknownCause::LoopInvariant))
                            .collect(),
                        ..Flow::default()
                    };
                }
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let start_sym = eval_expr(
                        start,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    );
                    let end_sym = eval_expr(
                        end,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    );
                    let (Some(Sym::Int(start_sym)), Some(Sym::Int(end_sym))) = (start_sym, end_sym)
                    else {
                        normal.push(state.unknown());
                        continue;
                    };
                    apply_bounds(&mut state, bounds);
                    state.env.insert(*var as u32, Sym::Int(start_sym));
                    let cond = LoopCondition::ForRange {
                        var: *var as u32,
                        end: Sym::Int(end_sym),
                    };
                    normal.extend(self.exec_loop_invariants(&cond, invariants, body, state));
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::ForList {
                var,
                iterable,
                invariants,
                body,
                ..
            } => {
                if invariants.is_empty() {
                    return Flow {
                        normal: states
                            .into_iter()
                            .map(|state| state.budget(UnknownCause::LoopInvariant))
                            .collect(),
                        ..Flow::default()
                    };
                }
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    let Some(Sym::List(list)) = eval_expr(
                        iterable,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) else {
                        normal.push(state.unknown());
                        continue;
                    };
                    apply_bounds(&mut state, bounds);
                    let len = list.len;
                    let Some(element) = self.fresh_local(*var as u32) else {
                        normal.push(state.unknown());
                        continue;
                    };
                    state.env.insert(*var as u32, element);
                    let index = self.fresh_var();
                    state.env.insert(index, Sym::Int(Lin::var(index)));
                    let cond = LoopCondition::ForList {
                        var: *var as u32,
                        index,
                        len,
                    };
                    normal.extend(self.exec_loop_invariants(&cond, invariants, body, state));
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                if states.len() >= MAX_STATES {
                    return Flow {
                        normal: states
                            .into_iter()
                            .map(|state| state.budget(UnknownCause::StateBudget))
                            .collect(),
                        ..Flow::default()
                    };
                }
                self.exec_match(scrutinee, arms, states)
            }
            Stmt::Break(_) => Flow {
                breaks: states,
                ..Flow::default()
            },
            Stmt::Continue(_) => Flow {
                continues: states,
                ..Flow::default()
            },
            Stmt::Assert { cond, .. } => {
                let mut normal = Vec::new();
                for mut state in states {
                    if !state.ok {
                        normal.push(state);
                        continue;
                    }
                    let mut bounds = Vec::new();
                    let context =
                        bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
                    match eval_expr(
                        cond,
                        &mut state.env,
                        &mut bounds,
                        &mut self.fresh,
                        Some(&context),
                    ) {
                        Some(Sym::Bool(bf)) => {
                            apply_bounds(&mut state, bounds);
                            state.path = bf_and(vec![state.path, bf.clone()]);
                            state.summary_path = bf_and(vec![state.summary_path, bf]);
                            let mut refinements = Vec::new();
                            collect_refinements(cond, true, &mut state.env, &mut refinements);
                            refine_state(&mut state, &refinements);
                            normal.push(state);
                        }
                        _ => normal.push(state.unknown()),
                    }
                }
                Flow {
                    normal,
                    ..Flow::default()
                }
            }
        }
    }

    fn exec_loop_invariants(
        &mut self,
        cond: &LoopCondition<'_>,
        invariants: &[crate::hir::Clause],
        body: &[Stmt],
        mut state: State,
    ) -> Vec<State> {
        if !state.ok {
            return vec![state];
        }
        let mut entry_ok = true;
        let mut entry_causes = BTreeSet::new();
        let mut entry_invariants = Vec::new();
        let mut entry_bounds = Vec::new();
        let entry_context = bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
        for invariant in invariants {
            match eval_expr(
                &invariant.expr,
                &mut state.env,
                &mut entry_bounds,
                &mut self.fresh,
                Some(&entry_context),
            ) {
                Some(Sym::Bool(bf)) => entry_invariants.push(bf),
                _ => {
                    entry_causes.insert(UnknownCause::OutOfFragment);
                    entry_ok = false;
                    break;
                }
            }
        }
        if entry_ok {
            let assumptions = with_assumption_bounds(&self.requires_assumptions, &entry_bounds);
            let axioms = self.fresh.axioms_bf();
            for bf in &entry_invariants {
                match check_valid(&assumptions, &state.path, bf, &axioms, &self.fresh) {
                    CheckResult::Proved => {}
                    CheckResult::Failed => {
                        entry_causes.insert(UnknownCause::LoopInvariant);
                        entry_ok = false;
                        break;
                    }
                    CheckResult::Unknown(cause) => {
                        entry_causes.insert(cause);
                        entry_ok = false;
                        break;
                    }
                }
            }
        }
        if !entry_ok {
            return vec![state.with_unknown_causes(entry_causes)];
        }

        let mut modified = BTreeSet::new();
        collect_modified_stmts(body, &self.fresh.mut_ref_sites, &mut modified);
        for invariant in invariants {
            collect_mutated_expr(&invariant.expr, &self.fresh.mut_ref_sites, &mut modified);
        }
        match cond {
            LoopCondition::ForRange { var, .. } => {
                modified.insert(*var);
            }
            LoopCondition::ForList { var, index, .. } => {
                modified.insert(*var);
                modified.insert(*index);
            }
            LoopCondition::While(expr) => {
                collect_mutated_expr(expr, &self.fresh.mut_ref_sites, &mut modified);
            }
        }
        let mut havoc_env = state.env.clone();
        for id in modified {
            if let Some(current) = havoc_env.get(&id).cloned() {
                let fresh = self.fresh_like(&current);
                havoc_env.insert(id, fresh);
            }
        }
        // Range-for advances a hidden counter independent of the visible loop
        // variable, so remember the arbitrary iteration index before the body
        // can overwrite the visible variable.
        let for_counter = match cond {
            LoopCondition::ForRange { var, .. } => match havoc_env.get(var).cloned() {
                Some(Sym::Int(counter)) => Some((*var, counter)),
                _ => return vec![state.unknown()],
            },
            LoopCondition::While(_) | LoopCondition::ForList { .. } => None,
        };
        let mut havoc_invariants = Vec::new();
        let mut havoc_bounds = Vec::new();
        let havoc_context = bf_and(vec![self.requires_assumptions.clone(), state.path.clone()]);
        for invariant in invariants {
            match eval_expr(
                &invariant.expr,
                &mut havoc_env,
                &mut havoc_bounds,
                &mut self.fresh,
                Some(&havoc_context),
            ) {
                Some(Sym::Bool(bf)) => havoc_invariants.push(bf),
                _ => return vec![state.unknown()],
            }
        }
        let mut cond_bounds = Vec::new();
        let cond_bf = match eval_loop_cond(
            cond,
            &mut havoc_env,
            &mut cond_bounds,
            &mut self.fresh,
            Some(&havoc_context),
        ) {
            Some(Sym::Bool(bf)) => bf,
            _ => return vec![state.unknown()],
        };
        let mut assumptions_path = vec![state.path.clone()];
        let mut assumptions_summary_path = vec![state.summary_path.clone()];
        assumptions_path.extend(havoc_invariants.clone());
        assumptions_summary_path.extend(havoc_invariants.clone());
        assumptions_path.push(cond_bf.clone());
        assumptions_summary_path.push(cond_bf.clone());
        if !havoc_bounds.is_empty() {
            let joined = bf_and(havoc_bounds.clone());
            assumptions_path.push(joined.clone());
            assumptions_summary_path.push(joined);
        }
        if !cond_bounds.is_empty() {
            let joined = bf_and(cond_bounds.clone());
            assumptions_path.push(joined.clone());
            assumptions_summary_path.push(joined);
        }
        let body_start = State {
            env: havoc_env.clone(),
            path: bf_and(assumptions_path),
            summary_path: bf_and(assumptions_summary_path),
            ok: true,
            unknown_causes: Vec::new(),
        };
        let body_flow = self.exec_stmts(body, vec![body_start]);
        let mut loop_ok = true;
        let mut loop_causes = BTreeSet::new();
        let mut end_states = body_flow.normal;
        end_states.extend(body_flow.continues);
        for mut end_state in end_states {
            if !end_state.ok {
                loop_ok = false;
                for cause in end_state.causes() {
                    loop_causes.insert(cause);
                }
                continue;
            }
            if let Some((var, ref counter)) = for_counter {
                match counter.add_const(1) {
                    Some(next) => {
                        end_state.env.insert(var, Sym::Int(next));
                    }
                    None => {
                        loop_ok = false;
                        loop_causes.insert(UnknownCause::OutOfFragment);
                        continue;
                    }
                }
            }
            if let LoopCondition::ForList { var, .. } = cond {
                // The next iteration binds an arbitrary fresh element.
                match self.fresh_local(*var) {
                    Some(element) => {
                        end_state.env.insert(*var, element);
                    }
                    None => {
                        loop_ok = false;
                        loop_causes.insert(UnknownCause::OutOfFragment);
                        continue;
                    }
                }
            }
            let mut invariant_bounds = Vec::new();
            let invariant_context = bf_and(vec![
                self.requires_assumptions.clone(),
                end_state.path.clone(),
            ]);
            for invariant in invariants {
                match eval_expr(
                    &invariant.expr,
                    &mut end_state.env,
                    &mut invariant_bounds,
                    &mut self.fresh,
                    Some(&invariant_context),
                ) {
                    Some(Sym::Bool(bf)) => {
                        let assumptions =
                            with_assumption_bounds(&self.requires_assumptions, &invariant_bounds);
                        let axioms = self.fresh.axioms_bf();
                        match check_valid(&assumptions, &end_state.path, &bf, &axioms, &self.fresh)
                        {
                            CheckResult::Proved => {}
                            CheckResult::Failed => {
                                loop_ok = false;
                                loop_causes.insert(UnknownCause::LoopInvariant);
                            }
                            CheckResult::Unknown(cause) => {
                                loop_ok = false;
                                loop_causes.insert(cause);
                            }
                        }
                    }
                    _ => {
                        loop_ok = false;
                        loop_causes.insert(UnknownCause::OutOfFragment);
                    }
                }
            }
        }

        let mut exits = Vec::new();
        for mut break_state in body_flow.breaks {
            if !break_state.ok {
                exits.push(break_state);
                continue;
            }
            let mut break_ok = true;
            let mut break_causes = BTreeSet::new();
            let mut invariant_bounds = Vec::new();
            let invariant_context = bf_and(vec![
                self.requires_assumptions.clone(),
                break_state.path.clone(),
            ]);
            for invariant in invariants {
                match eval_expr(
                    &invariant.expr,
                    &mut break_state.env,
                    &mut invariant_bounds,
                    &mut self.fresh,
                    Some(&invariant_context),
                ) {
                    Some(Sym::Bool(bf)) => {
                        let assumptions =
                            with_assumption_bounds(&self.requires_assumptions, &invariant_bounds);
                        let axioms = self.fresh.axioms_bf();
                        match check_valid(
                            &assumptions,
                            &break_state.path,
                            &bf,
                            &axioms,
                            &self.fresh,
                        ) {
                            CheckResult::Proved => {}
                            CheckResult::Failed => {
                                break_ok = false;
                                break_causes.insert(UnknownCause::LoopInvariant);
                            }
                            CheckResult::Unknown(cause) => {
                                break_ok = false;
                                break_causes.insert(cause);
                            }
                        }
                    }
                    _ => {
                        break_ok = false;
                        break_causes.insert(UnknownCause::OutOfFragment);
                    }
                }
            }
            if break_ok {
                exits.push(break_state);
            } else {
                exits.push(break_state.with_unknown_causes(break_causes));
            }
        }
        let mut exit_path = vec![state.path.clone()];
        let mut exit_summary_path = vec![state.summary_path.clone()];
        let exit_tail = havoc_invariants
            .into_iter()
            .chain(
                (!havoc_bounds.is_empty())
                    .then(|| bf_and(havoc_bounds))
                    .into_iter(),
            )
            .chain(
                (!cond_bounds.is_empty())
                    .then(|| bf_and(cond_bounds))
                    .into_iter(),
            )
            .chain(std::iter::once(bf_not(cond_bf)))
            .collect::<Vec<_>>();
        exit_path.extend(exit_tail.clone());
        exit_summary_path.extend(exit_tail);
        let mut exit_state = State {
            env: havoc_env,
            path: bf_and(exit_path),
            summary_path: bf_and(exit_summary_path),
            ok: true,
            unknown_causes: Vec::new(),
        };
        if !loop_ok {
            if loop_causes.is_empty() {
                loop_causes.insert(UnknownCause::OutOfFragment);
            }
            exit_state = exit_state.with_unknown_causes(loop_causes);
        }
        exits.push(exit_state);
        exits
    }
}

fn disc_eq(disc: &Lin, variant: u32) -> Option<BF> {
    let diff = disc.add_const(-(variant as i128))?;
    Some(bf_and(vec![bf_le(diff.clone()), bf_le(diff.neg()?)]))
}

/// Collect caller locals that evaluating `expr` may mutate through any call or
/// operator whose callee takes a `mut ref` parameter bound to a variable
/// (D175/D176).
fn collect_mutated_locals(expr: &Expr, sites: &BTreeMap<u32, Vec<usize>>, out: &mut BTreeSet<u32>) {
    let mut args_mutate = |callee: FunctionId, args: &[&Expr]| {
        let Some(positions) = sites.get(&(callee as u32)) else {
            return;
        };
        for &position in positions {
            if let Some(arg) = args.get(position) {
                match &arg.kind {
                    ExprKind::Local(id) => {
                        out.insert(*id as u32);
                    }
                    _ => {
                        if let Some(root) = arg.place_root_local() {
                            out.insert(root as u32);
                        }
                    }
                }
            }
        }
    };
    match &expr.kind {
        ExprKind::Call { callee, args, .. } => {
            if let Callee::Function(id) = callee {
                let refs: Vec<&Expr> = args.iter().collect();
                args_mutate(*id, &refs);
            }
            for arg in args {
                collect_mutated_locals(arg, sites, out);
            }
        }
        ExprKind::ReverseCall {
            callee,
            receiver,
            operand,
            ..
        }
        | ExprKind::ShortCircuitReverseCall {
            callee,
            receiver,
            operand,
            ..
        }
        | ExprKind::ShortCircuitForwardCall {
            callee,
            receiver,
            operand,
            ..
        } => {
            let args = [receiver.as_ref(), operand.as_ref()];
            args_mutate(*callee, &args);
            collect_mutated_locals(receiver, sites, out);
            collect_mutated_locals(operand, sites, out);
        }
        ExprKind::Unary { expr, .. }
        | ExprKind::Clone { expr }
        | ExprKind::IsVariant { value: expr, .. } => {
            collect_mutated_locals(expr, sites, out);
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            collect_mutated_locals(lhs, sites, out);
            collect_mutated_locals(rhs, sites, out);
        }
        ExprKind::Field { base, .. } => collect_mutated_locals(base, sites, out),
        ExprKind::Index { base, index } => {
            collect_mutated_locals(base, sites, out);
            collect_mutated_locals(index, sites, out);
        }
        ExprKind::ListLit(items) | ExprKind::TupleLit(items) => {
            for item in items {
                collect_mutated_locals(item, sites, out);
            }
        }
        ExprKind::StructLit { fields, .. } | ExprKind::EnumLit { fields, .. } => {
            for field in fields {
                collect_mutated_locals(field, sites, out);
            }
        }
        ExprKind::Int(_) | ExprKind::Bool(_) | ExprKind::Str(_) | ExprKind::Local(_) => {}
    }
}

fn mutated_locals(expr: &Expr, sites: &BTreeMap<u32, Vec<usize>>) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    collect_mutated_locals(expr, sites, &mut out);
    out
}

/// True when evaluating `expr` may mutate caller locals through any call or
/// operator whose callee takes a `mut ref` parameter bound to a variable
/// (D175).
fn expr_may_mutate_locals(expr: &Expr, sites: &BTreeMap<u32, Vec<usize>>) -> bool {
    !mutated_locals(expr, sites).is_empty()
}

/// Per-position suffix sets: `suffix[index]` holds locals that evaluating any
/// later sibling expression may mutate (D176).
fn suffix_mutated_locals(exprs: &[Expr], sites: &BTreeMap<u32, Vec<usize>>) -> Vec<BTreeSet<u32>> {
    let mut suffix = vec![BTreeSet::new(); exprs.len()];
    let mut acc = BTreeSet::new();
    for index in (0..exprs.len()).rev() {
        suffix[index] = acc.clone();
        collect_mutated_locals(&exprs[index], sites, &mut acc);
    }
    suffix
}

/// Lowering keeps a plain copy-local operand as `Operand::Local(id)` and reads
/// it only when the final MIR instruction executes, after later sibling
/// expressions may have mutated the local. Refresh such a captured proof
/// symbol from the post-evaluation environment (D176).
fn refresh_deferred_local(
    expr: &Expr,
    later_mutated: &BTreeSet<u32>,
    env: &BTreeMap<u32, Sym>,
    sym: Sym,
) -> Option<Sym> {
    if let ExprKind::Local(id) = &expr.kind
        && later_mutated.contains(&(*id as u32))
    {
        return env.get(&(*id as u32)).cloned();
    }
    Some(sym)
}

fn expr_has_no_user_call(expr: &Expr) -> bool {
    match &expr.kind {
        ExprKind::Int(_) | ExprKind::Bool(_) | ExprKind::Str(_) | ExprKind::Local(_) => true,
        ExprKind::Unary { expr, .. }
        | ExprKind::Clone { expr }
        | ExprKind::IsVariant { value: expr, .. } => expr_has_no_user_call(expr),
        ExprKind::Binary { lhs, rhs, .. } => {
            expr_has_no_user_call(lhs) && expr_has_no_user_call(rhs)
        }
        ExprKind::Call { callee, args, .. } => {
            matches!(callee, Callee::Print | Callee::Len) && args.iter().all(expr_has_no_user_call)
        }
        ExprKind::ReverseCall { .. }
        | ExprKind::ShortCircuitReverseCall { .. }
        | ExprKind::ShortCircuitForwardCall { .. } => false,
        ExprKind::Field { base, .. } => expr_has_no_user_call(base),
        ExprKind::Index { base, index } => {
            expr_has_no_user_call(base) && expr_has_no_user_call(index)
        }
        ExprKind::ListLit(items) | ExprKind::TupleLit(items) => {
            items.iter().all(expr_has_no_user_call)
        }
        ExprKind::StructLit { fields, .. } | ExprKind::EnumLit { fields, .. } => {
            fields.iter().all(expr_has_no_user_call)
        }
    }
}

fn collect_mut_ref_sites(program: &Program) -> BTreeMap<u32, Vec<usize>> {
    let mut sites = BTreeMap::new();
    for (id, function) in program.functions.iter().enumerate() {
        let positions: Vec<usize> = function
            .params
            .iter()
            .enumerate()
            .filter_map(|(index, &param)| {
                function
                    .locals
                    .get(param as usize)
                    .filter(|local| local.kind.is_mut_ref())
                    .map(|_| index)
            })
            .collect();
        if !positions.is_empty() {
            sites.insert(id as u32, positions);
        }
    }
    sites
}

fn collect_call_mutated_locals(
    callee: FunctionId,
    args: &[&Expr],
    sites: &BTreeMap<u32, Vec<usize>>,
    out: &mut BTreeSet<u32>,
) {
    if let Some(positions) = sites.get(&callee) {
        for &position in positions {
            if let Some(arg) = args.get(position)
                && let Some(local) = arg.place_root_local()
            {
                out.insert(local);
            }
        }
    }
}

fn collect_mutated_expr(expr: &Expr, sites: &BTreeMap<u32, Vec<usize>>, out: &mut BTreeSet<u32>) {
    match &expr.kind {
        ExprKind::Call { callee, args, .. } => {
            if let Callee::Function(id) = callee {
                let arg_refs: Vec<&Expr> = args.iter().collect();
                collect_call_mutated_locals(*id, &arg_refs, sites, out);
            }
            for arg in args {
                collect_mutated_expr(arg, sites, out);
            }
        }
        ExprKind::ReverseCall {
            callee,
            receiver,
            operand,
            ..
        }
        | ExprKind::ShortCircuitReverseCall {
            callee,
            receiver,
            operand,
            ..
        }
        | ExprKind::ShortCircuitForwardCall {
            callee,
            receiver,
            operand,
            ..
        } => {
            collect_call_mutated_locals(
                *callee,
                &[receiver.as_ref(), operand.as_ref()],
                sites,
                out,
            );
            collect_mutated_expr(receiver, sites, out);
            collect_mutated_expr(operand, sites, out);
        }
        ExprKind::Unary { expr, .. }
        | ExprKind::Clone { expr }
        | ExprKind::IsVariant { value: expr, .. } => {
            collect_mutated_expr(expr, sites, out);
        }
        ExprKind::Binary { lhs, rhs, .. } => {
            collect_mutated_expr(lhs, sites, out);
            collect_mutated_expr(rhs, sites, out);
        }
        ExprKind::Field { base, .. } => collect_mutated_expr(base, sites, out),
        ExprKind::Index { base, index } => {
            collect_mutated_expr(base, sites, out);
            collect_mutated_expr(index, sites, out);
        }
        ExprKind::ListLit(items) | ExprKind::TupleLit(items) => {
            for item in items {
                collect_mutated_expr(item, sites, out);
            }
        }
        ExprKind::StructLit { fields, .. } | ExprKind::EnumLit { fields, .. } => {
            for field in fields {
                collect_mutated_expr(field, sites, out);
            }
        }
        ExprKind::Int(_) | ExprKind::Bool(_) | ExprKind::Str(_) | ExprKind::Local(_) => {}
    }
}

fn collect_modified_stmts(
    stmts: &[Stmt],
    sites: &BTreeMap<u32, Vec<usize>>,
    out: &mut BTreeSet<u32>,
) {
    for stmt in stmts {
        match stmt {
            Stmt::Block { body, .. } => collect_modified_stmts(body, sites, out),
            Stmt::Assign { local, expr, .. } => {
                out.insert(*local as u32);
                collect_mutated_expr(expr, sites, out);
            }
            Stmt::AssignPlace { target, value, .. } => {
                if let Some(local) = target.place_root_local() {
                    out.insert(local);
                }
                collect_mutated_expr(target, sites, out);
                collect_mutated_expr(value, sites, out);
            }
            Stmt::CompoundAssign { target, value, .. } => {
                if let Some(local) = target.place_root_local() {
                    out.insert(local);
                }
                collect_mutated_expr(target, sites, out);
                collect_mutated_expr(value, sites, out);
            }
            Stmt::OperatorCompoundPlace {
                target,
                value,
                method,
                shape,
                ..
            } => {
                if let Some(local) = target.place_root_local() {
                    out.insert(local);
                }
                let args: [&Expr; 2] = match shape {
                    crate::hir::CompoundPlaceShape::ForwardInPlace
                    | crate::hir::CompoundPlaceShape::ForwardBinary => [target, value],
                    crate::hir::CompoundPlaceShape::ReverseInPlace
                    | crate::hir::CompoundPlaceShape::ReverseBinary => [value, target],
                };
                collect_call_mutated_locals(*method, &args, sites, out);
                collect_mutated_expr(target, sites, out);
                collect_mutated_expr(value, sites, out);
            }
            Stmt::Swap { first, second, .. } => {
                if let Some(local) = first.place_root_local() {
                    out.insert(local);
                }
                if let Some(local) = second.place_root_local() {
                    out.insert(local);
                }
                collect_mutated_expr(first, sites, out);
                collect_mutated_expr(second, sites, out);
            }
            Stmt::ParallelAssign {
                targets, values, ..
            } => {
                for target in targets {
                    if let Some(local) = target.place_root_local() {
                        out.insert(local);
                    }
                    collect_mutated_expr(target, sites, out);
                }
                for value in values {
                    collect_mutated_expr(value, sites, out);
                }
            }
            Stmt::Destructure { value, targets } => {
                for target in targets {
                    if let Some(local) = target.local {
                        out.insert(local as u32);
                    }
                }
                collect_mutated_expr(value, sites, out);
            }
            Stmt::Expr(expr) => collect_mutated_expr(expr, sites, out),
            Stmt::Return { value, .. } => {
                if let Some(expr) = value {
                    collect_mutated_expr(expr, sites, out);
                }
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                collect_mutated_expr(cond, sites, out);
                collect_modified_stmts(then_body, sites, out);
                if let Some(body) = else_body {
                    collect_modified_stmts(body, sites, out);
                }
            }
            Stmt::While {
                cond,
                invariants,
                body,
            } => {
                collect_mutated_expr(cond, sites, out);
                for invariant in invariants {
                    collect_mutated_expr(&invariant.expr, sites, out);
                }
                collect_modified_stmts(body, sites, out);
            }
            Stmt::For {
                var,
                invariants,
                body,
                ..
            } => {
                out.insert(*var as u32);
                for invariant in invariants {
                    collect_mutated_expr(&invariant.expr, sites, out);
                }
                collect_modified_stmts(body, sites, out);
            }
            Stmt::ForList {
                var,
                invariants,
                body,
                ..
            } => {
                out.insert(*var as u32);
                for invariant in invariants {
                    collect_mutated_expr(&invariant.expr, sites, out);
                }
                collect_modified_stmts(body, sites, out);
            }
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                collect_mutated_expr(scrutinee, sites, out);
                for arm in arms {
                    collect_modified_stmts(&arm.body, sites, out);
                }
            }
            Stmt::Break(_) | Stmt::Continue(_) => {}
            Stmt::Assert { cond, .. } => collect_mutated_expr(cond, sites, out),
        }
    }
}

fn base_function_summary(function: &Function, defs: TypeDefs<'_>) -> Option<FunctionSummary> {
    let mut_ref_params = function
        .params
        .iter()
        .filter(|&&param| {
            function
                .locals
                .get(param as usize)
                .is_some_and(|local| local.kind.is_mut_ref())
        })
        .map(|param| *param as u32)
        .collect();
    let ret_shape = match &function.ret_ty {
        Ty::None => None,
        ty => Some(field_shape(ty, defs, PATH_MAX_STEPS)?),
    };
    Some(FunctionSummary {
        params: function.params.iter().map(|id| *id as u32).collect(),
        result_local: function.result_local.map(|id| id as u32),
        ret_shape,
        ret_template: None,
        ret_cases: Vec::new(),
        requires: function
            .requires
            .iter()
            .map(|clause| clause.expr.clone())
            .collect(),
        ensures: Vec::new(),
        mut_ref_params,
        mut_effects: BTreeMap::new(),
        opaque_predicates: BTreeMap::new(),
        enum_payloads: BTreeMap::new(),
    })
}

fn compute_function_summaries(program: &Program) -> BTreeMap<u32, FunctionSummary> {
    let defs = program.defs();
    let mut_ref_sites = collect_mut_ref_sites(program);
    let mut summaries: BTreeMap<u32, FunctionSummary> = BTreeMap::new();
    let max_rounds = program.functions.len()
        + program
            .functions
            .iter()
            .map(|function| function.ensures.len())
            .sum::<usize>()
        + 1;
    for _ in 0..max_rounds {
        let mut next = BTreeMap::new();
        for (id, function) in program.functions.iter().enumerate() {
            let Some(base) = base_function_summary(function, defs) else {
                continue;
            };
            let analysis = analyze_function(function, defs, &summaries, &mut_ref_sites);
            let ensures: Vec<Expr> = function
                .ensures
                .iter()
                .zip(analysis.ensures.iter())
                .filter(|(_, verdict)| **verdict == Verdict::Proved)
                .map(|(clause, _)| clause.expr.clone())
                .collect();
            next.insert(
                id as u32,
                FunctionSummary {
                    ensures,
                    ret_template: analysis.result_template,
                    ret_cases: analysis.return_cases,
                    opaque_predicates: analysis.opaque_predicates,
                    enum_payloads: analysis.enum_payloads,
                    mut_effects: analysis.mut_effects,
                    ..base
                },
            );
        }
        if next == summaries {
            summaries = next;
            break;
        }
        summaries = next;
    }
    summaries
}

fn analyze_function<'a>(
    function: &'a Function,
    defs: TypeDefs<'a>,
    summaries: &BTreeMap<u32, FunctionSummary>,
    mut_ref_sites: &BTreeMap<u32, Vec<usize>>,
) -> FunctionAnalysis {
    let mut ctx = ExecCtx {
        function,
        defs,
        requires_assumptions: BF::Const(true),
        returns: Vec::new(),
        return_values: Vec::new(),
        fresh: Fresh::with_summaries(0x4000_0000, summaries.clone(), mut_ref_sites.clone()),
        steps: 0,
    };
    let mut initial_env = BTreeMap::new();
    for &param in &function.params {
        let local = &function.locals[param as usize];
        match &local.ty {
            Ty::Int => {
                initial_env.insert(param, Sym::Int(Lin::var(param)));
            }
            Ty::Bool => {
                initial_env.insert(param, Sym::Bool(BF::Var(param as LinVar)));
            }
            Ty::List(inner) => {
                let len = Lin::length_var(LIST_LEN_BASE + param);
                initial_env.insert(
                    param,
                    Sym::List(ListVal {
                        len,
                        items: None,
                        elem_shape: elem_shape_for_ty(inner, defs),
                        writes: BTreeMap::new(),
                        symbolic_writes: BTreeMap::new(),
                        symbolic_havoc: false,
                        symbolic_initial: BTreeMap::new(),
                        symbolic_partitioned: false,
                    }),
                );
            }
            Ty::Str => {
                let id = STR_LEN_BASE + param;
                let len = Lin::length_var(id);
                initial_env.insert(
                    param,
                    Sym::Str(StrVal {
                        len,
                        content: None,
                        origin: Some(StrOrigin::Atom(id as u64)),
                    }),
                );
            }
            Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
                initial_env.insert(
                    param,
                    Sym::Enum(EnumVal {
                        variant: None,
                        disc: Some(Lin::var(ENUM_DISC_BASE + param)),
                        fields: Vec::new(),
                    }),
                );
            }
            Ty::Struct(_) | Ty::Tuple(_) => {
                let ty = local.ty.clone();
                let deterministic = (param as u32)
                    .checked_add(STRUCT_PARAM_BASE)
                    .filter(|base_param| *base_param < STRUCT_PARAM_BASE + STRUCT_PARAM_MAX)
                    .and_then(|base_param| base_param.checked_mul(LIST_INDEX_MAX))
                    .and_then(|offset| path_id(offset, &[]))
                    .and_then(|base| deterministic_param_sym(&ty, base, defs, PATH_MAX_STEPS));
                if let Some(sym) = deterministic.or_else(|| ctx.fresh_for_ty(&ty)) {
                    initial_env.insert(param, sym);
                }
            }
            _ => {}
        }
    }

    let mut_ref_params: Vec<u32> = function
        .params
        .iter()
        .filter(|&&param| {
            function
                .locals
                .get(param as usize)
                .is_some_and(|local| local.kind.is_mut_ref())
        })
        .map(|param| *param as u32)
        .collect();
    // D178: mut ref effects compare post-requires/body/ensures values against
    // the pre-call parameter values, before any requires clause can mutate
    // them.
    let initial_mut: BTreeMap<u32, Sym> = mut_ref_params
        .iter()
        .filter_map(|&param| initial_env.get(&param).map(|sym| (param, sym.clone())))
        .collect();
    let mut assumptions = BF::Const(true);
    let mut initial_refinements = Vec::new();
    let mut poisoned_requires = false;
    for clause in &function.requires {
        let mut bounds = Vec::new();
        match eval_expr(
            &clause.expr,
            &mut initial_env,
            &mut bounds,
            &mut ctx.fresh,
            None,
        ) {
            Some(Sym::Bool(bf)) => {
                assumptions = bf_and(vec![assumptions, bf]);
                if !bounds.is_empty() {
                    assumptions = bf_and(vec![assumptions, bf_and(bounds)]);
                }
            }
            _ => {
                // D178: a failed requires expression that may mutate locals
                // may have skipped `mut ref` side effects; do not keep the
                // pre-requires environment for the body or effects.
                if expr_may_mutate_locals(&clause.expr, &ctx.fresh.mut_ref_sites) {
                    poisoned_requires = true;
                    break;
                }
            }
        }
        collect_refinements(
            &clause.expr,
            true,
            &mut initial_env,
            &mut initial_refinements,
        );
    }
    ctx.requires_assumptions = assumptions.clone();
    if !poisoned_requires {
        let mut pending = initial_refinements;
        for index in 0..pending.len() {
            let (var, replacement) = pending[index].clone();
            for sym in initial_env.values_mut() {
                if let Some(updated) = substitute_sym(sym, var, &replacement) {
                    *sym = updated;
                }
            }
            for later in pending[index + 1..].iter_mut() {
                if let Some(updated) = later.1.substitute_lin_var(var, &replacement) {
                    later.1 = updated;
                }
            }
        }
    }
    let mut initial_states = Vec::new();
    // Initialize any directly declared root locals? They are unset until
    // assigned; symbolic reads of unset locals are out of fragment.
    // D386: seed the branch path with requires assumptions so equality
    // refinements stay consistent with the assumptions passed to the solver.
    let mut initial_state = State {
        env: initial_env,
        path: assumptions,
        summary_path: BF::Const(true),
        ok: true,
        unknown_causes: Vec::new(),
    };
    if poisoned_requires {
        initial_state = initial_state.unknown();
    }
    initial_states.push(initial_state);
    let flow = ctx.exec_stmts(&function.body, initial_states);
    let fell_through = !flow.normal.is_empty();
    let return_value_symbols = ctx.return_values;
    // A `None` function may fall through; treat fall-through as an implicit
    // return state so `ensures` is checked there too.
    let mut return_states = ctx.returns;
    return_states.extend(flow.normal);

    let mut ensures_verdicts = Vec::new();
    let mut ensures_provenance = Vec::new();
    for clause in &function.ensures {
        let mut failed = false;
        let mut saw_state = false;
        let mut unknown_causes = BTreeSet::new();
        for state in &mut return_states {
            saw_state = true;
            if !state.ok {
                for cause in state.causes() {
                    unknown_causes.insert(cause);
                }
                continue;
            }
            let may_mutate = expr_may_mutate_locals(&clause.expr, &ctx.fresh.mut_ref_sites);
            let mut bounds = Vec::new();
            match eval_expr(
                &clause.expr,
                &mut state.env,
                &mut bounds,
                &mut ctx.fresh,
                None,
            ) {
                Some(Sym::Bool(bf)) => {
                    let assumptions = with_assumption_bounds(&ctx.requires_assumptions, &bounds);
                    let axioms = ctx.fresh.axioms_bf();
                    match check_valid(&assumptions, &state.path, &bf, &axioms, &ctx.fresh) {
                        CheckResult::Proved => {}
                        CheckResult::Failed => failed = true,
                        CheckResult::Unknown(cause) => {
                            unknown_causes.insert(cause);
                        }
                    }
                }
                _ => {
                    unknown_causes.insert(UnknownCause::OutOfFragment);
                    if may_mutate {
                        // D178: later ensures clauses and mut ref effects must
                        // not observe a stale pre-mutation state.
                        state.ok = false;
                        state.unknown_causes = vec![UnknownCause::OutOfFragment];
                    }
                }
            }
        }
        if !saw_state {
            unknown_causes.insert(UnknownCause::NoReturnStates);
        }
        let verdict = if failed {
            Verdict::Failed
        } else if !unknown_causes.is_empty() {
            Verdict::Unknown
        } else {
            Verdict::Proved
        };
        if verdict == Verdict::Unknown {
            for cause in ctx.fresh.unknown_causes() {
                unknown_causes.insert(cause);
            }
        }
        ensures_verdicts.push(verdict);
        ensures_provenance.push(ClauseProvenance::for_verdict(verdict, &unknown_causes));
    }

    let mut result_template = None;
    if function.ret_ty != Ty::None
        && !fell_through
        && !return_states.is_empty()
        && return_states.iter().all(|state| state.ok)
        && return_value_symbols.len() == return_states.len()
    {
        let mut first = None;
        let mut same = true;
        for sym in &return_value_symbols {
            let Some(sym) = sym else {
                same = false;
                break;
            };
            if let Some(existing) = &first {
                if existing != sym {
                    same = false;
                    break;
                }
            } else {
                first = Some(sym.clone());
            }
        }
        if same
            && let Some(sym) = first
            && !sym_contains_partitioned_list(&sym)
        {
            let param_syms = identity_param_syms(function, defs);
            let mut result_bounds = Vec::new();
            if instantiate_value_template(
                &sym,
                &param_syms,
                &mut result_bounds,
                &mut ctx.fresh,
                None,
            )
            .is_some()
            {
                result_template = Some(sym);
            }
        }
    }

    // D237: conditions may mention interned opaque string-content predicates;
    // capture their origin pairs so callers can rebuild them against caller
    // string origins.
    let opaque_predicates: BTreeMap<LinVar, (StrOrigin, StrOrigin)> = ctx
        .fresh
        .opaque
        .iter()
        .map(|(pair, &id)| (id, pair.clone()))
        .collect();
    let opaque_ids: BTreeSet<LinVar> = opaque_predicates.keys().copied().collect();
    let enum_payloads: BTreeMap<(Lin, u32, usize), Option<Sym>> = ctx.fresh.enum_payloads.clone();
    let mut return_cases = Vec::new();
    if result_template.is_none()
        && function.ret_ty != Ty::None
        && !fell_through
        && !return_states.is_empty()
        && return_states.iter().all(|state| state.ok)
        && return_value_symbols.len() == return_states.len()
    {
        let param_syms = identity_param_syms(function, defs);
        let mut cases = Vec::new();
        let mut valid = true;
        for (state, value) in return_states.iter().zip(&return_value_symbols) {
            let Some(template) = value else {
                valid = false;
                break;
            };
            if sym_contains_partitioned_list(template) {
                valid = false;
                break;
            }
            let Some(mut maps) = build_condition_template_maps(
                template,
                &state.summary_path,
                &opaque_predicates,
                None,
                &param_syms,
            ) else {
                valid = false;
                break;
            };
            if extend_enum_payload_identity_maps(&enum_payloads, &mut maps).is_none() {
                valid = false;
                break;
            }
            if !bf_condition_marshallable(
                &state.summary_path,
                &maps.int_sub,
                &maps.bool_sub,
                &opaque_ids,
            ) {
                valid = false;
                break;
            }
            let mut case_bounds = Vec::new();
            let Some(instantiated) = instantiate_value_template_with_maps(
                template,
                &maps,
                &mut case_bounds,
                &mut ctx.fresh,
                None,
            ) else {
                valid = false;
                break;
            };
            // D233: only parameter-derived return templates are captured;
            // internal/opaque values fall back to the tainted arbitrary result.
            if ctx.fresh.sym_tainted(&instantiated) {
                valid = false;
                break;
            }
            cases.push(ReturnCase {
                condition: state.summary_path.clone(),
                template: template.clone(),
            });
        }
        if valid && !cases.is_empty() {
            return_cases = cases;
        }
    }

    let mut mut_effects = BTreeMap::new();
    let effect_param_syms = identity_param_syms(function, defs);
    for (&param, initial) in &initial_mut {
        if return_states.is_empty() || return_states.iter().any(|state| !state.ok) {
            continue;
        }
        let Some(first) = return_states[0].env.get(&param) else {
            continue;
        };
        if return_states
            .iter()
            .any(|state| state.env.get(&param) != Some(first))
        {
            // D234: branching final values become conditional effect cases
            // when every state's path condition and final template is strictly
            // parameter-derived.
            let mut cases = Vec::new();
            let mut valid = true;
            for state in &return_states {
                let Some(template) = state.env.get(&param) else {
                    valid = false;
                    break;
                };
                if sym_contains_partitioned_list(template) {
                    valid = false;
                    break;
                }
                let Some(mut maps) = build_condition_template_maps(
                    template,
                    &state.summary_path,
                    &opaque_predicates,
                    Some((initial, initial)),
                    &effect_param_syms,
                ) else {
                    valid = false;
                    break;
                };
                if extend_enum_payload_identity_maps(&enum_payloads, &mut maps).is_none() {
                    valid = false;
                    break;
                }
                if !bf_condition_marshallable(
                    &state.summary_path,
                    &maps.int_sub,
                    &maps.bool_sub,
                    &opaque_ids,
                ) {
                    valid = false;
                    break;
                }
                let mut temp_fresh = Fresh::new(0x6500_0000);
                let mut temp_bounds = Vec::new();
                let Some(instantiated) = instantiate_template_with_maps(
                    template,
                    initial,
                    initial,
                    &maps,
                    &mut temp_bounds,
                    &mut temp_fresh,
                    None,
                ) else {
                    valid = false;
                    break;
                };
                if temp_fresh.sym_tainted(&instantiated) {
                    valid = false;
                    break;
                }
                cases.push(MutRefCase {
                    condition: state.summary_path.clone(),
                    template: template.clone(),
                });
            }
            if valid && !cases.is_empty() {
                mut_effects.insert(
                    param,
                    MutRefEffect::Cases {
                        initial: initial.clone(),
                        cases,
                    },
                );
            }
            continue;
        }
        if first == initial {
            mut_effects.insert(param, MutRefEffect::Preserved);
        } else if template_valid_for_function(first, initial, function, defs) {
            mut_effects.insert(
                param,
                MutRefEffect::Template {
                    template: first.clone(),
                    initial: initial.clone(),
                },
            );
        }
    }

    let opaque_predicates = ctx
        .fresh
        .opaque
        .iter()
        .map(|(pair, &id)| (id, pair.clone()))
        .collect();
    FunctionAnalysis {
        ensures: ensures_verdicts,
        provenance: ensures_provenance,
        mut_effects,
        result_template,
        return_cases,
        opaque_predicates,
        enum_payloads,
    }
}

/// Identity symbols for a function's parameters, matching the initial
/// symbolic environment used by `analyze_function` (D148/D150/D163/D167).
fn identity_param_syms(function: &Function, defs: TypeDefs<'_>) -> BTreeMap<u32, Sym> {
    let mut param_syms = BTreeMap::new();
    for &param in &function.params {
        let Some(local) = function.locals.get(param as usize) else {
            continue;
        };
        match &local.ty {
            Ty::Int => {
                param_syms.insert(param as u32, Sym::Int(Lin::var(param as u32)));
            }
            Ty::Bool => {
                param_syms.insert(param as u32, Sym::Bool(BF::Var(param as LinVar)));
            }
            Ty::Str => {
                let id = STR_LEN_BASE + param as u32;
                param_syms.insert(
                    param as u32,
                    Sym::Str(StrVal {
                        len: Lin::length_var(id),
                        content: None,
                        origin: Some(StrOrigin::Atom(id as u64)),
                    }),
                );
            }
            Ty::List(inner) => {
                let id = LIST_LEN_BASE + param as u32;
                param_syms.insert(
                    param as u32,
                    Sym::List(ListVal {
                        len: Lin::length_var(id),
                        items: None,
                        elem_shape: elem_shape_for_ty(inner, defs),
                        writes: BTreeMap::new(),
                        symbolic_writes: BTreeMap::new(),
                        symbolic_havoc: false,
                        symbolic_initial: BTreeMap::new(),
                        symbolic_partitioned: false,
                    }),
                );
            }
            Ty::Option(_) | Ty::Result(_, _) | Ty::Enum(_) => {
                param_syms.insert(
                    param as u32,
                    Sym::Enum(EnumVal {
                        variant: None,
                        disc: Some(Lin::var(ENUM_DISC_BASE + param as u32)),
                        fields: Vec::new(),
                    }),
                );
            }
            Ty::Struct(_) | Ty::Tuple(_) => {
                let ty = local.ty.clone();
                let deterministic = (param as u32)
                    .checked_add(STRUCT_PARAM_BASE)
                    .filter(|base_param| *base_param < STRUCT_PARAM_BASE + STRUCT_PARAM_MAX)
                    .and_then(|base_param| base_param.checked_mul(LIST_INDEX_MAX))
                    .and_then(|offset| path_id(offset, &[]))
                    .and_then(|base| deterministic_param_sym(&ty, base, defs, PATH_MAX_STEPS));
                if let Some(sym) = deterministic {
                    param_syms.insert(param as u32, sym);
                }
            }
            _ => {}
        }
    }
    param_syms
}

/// Check that an effect template only references callee scalar parameters and
/// initial scalar leaves of the parameter itself (D148/D150).
fn template_valid_for_function(
    template: &Sym,
    initial: &Sym,
    function: &Function,
    defs: TypeDefs<'_>,
) -> bool {
    if sym_contains_partitioned_list(template) || sym_contains_partitioned_list(initial) {
        return false;
    }
    let param_syms = identity_param_syms(function, defs);
    let mut fresh = Fresh::new(0x6400_0000);
    let mut bounds = Vec::new();
    // D196: validate path-disjoint template keys under the callee's own
    // `requires` assumptions.
    let mut requires_env = param_syms.clone();
    let mut context_parts = Vec::new();
    for clause in &function.requires {
        let mut clause_bounds = Vec::new();
        if let Some(Sym::Bool(bf)) = eval_expr(
            &clause.expr,
            &mut requires_env,
            &mut clause_bounds,
            &mut fresh,
            None,
        ) {
            context_parts.extend(clause_bounds);
            context_parts.push(bf);
        }
    }
    let context = bf_and(context_parts);
    instantiate_template(
        template,
        initial,
        initial,
        &param_syms,
        &mut bounds,
        &mut fresh,
        Some(&context),
    )
    .is_some()
}

fn bf_has_opaque(bf: &BF) -> bool {
    match bf {
        BF::Const(_) | BF::Le(_) => false,
        BF::Var(id) => id & OPAQUE_VAR_TAG != 0,
        BF::And(values) | BF::Or(values) => values.iter().any(bf_has_opaque),
        BF::Not(inner) => bf_has_opaque(inner),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CheckResult {
    Proved,
    Failed,
    Unknown(UnknownCause),
}

fn check_valid(assumptions: &BF, path: &BF, goal: &BF, axioms: &BF, fresh: &Fresh) -> CheckResult {
    let input = bf_and(vec![
        assumptions.clone(),
        path.clone(),
        bf_not(goal.clone()),
    ]);
    let counterexample = bf_and(vec![input.clone(), axioms.clone()]);
    let (sat_result, refutation) = sat_bf_with_witness(&counterexample);
    match sat_result {
        // Every accepted obligation mints a zero-search witness that is replayed
        // before the proof is trusted (D414). A witness that cannot be minted
        // or replayed fails closed to `unknown`.
        SatResult::Unsat => match refutation {
            Some(refutation) => {
                let witness = ProofWitness {
                    counterexample,
                    refutation,
                };
                if replay_witness(&witness).is_ok() {
                    CheckResult::Proved
                } else {
                    CheckResult::Unknown(UnknownCause::OutOfFragment)
                }
            }
            None => CheckResult::Unknown(UnknownCause::OutOfFragment),
        },
        // An opaque content predicate is an over-approximation of the actual
        // string equality; a counterexample that still depends on it is not a
        // proven failure and must be reported unknown (D082).
        SatResult::Sat if bf_has_opaque(&input) => {
            CheckResult::Unknown(UnknownCause::OpaqueStringContent)
        }
        // A symbolic-index element is an arbitrary abstraction of a runtime
        // element; a counterexample depending on it is not a proven failure
        // (D141).
        SatResult::Sat if fresh.symbolic_index_depends(&[assumptions, path, goal, axioms]) => {
            CheckResult::Unknown(UnknownCause::OutOfFragment)
        }
        SatResult::Sat => CheckResult::Failed,
        SatResult::Unknown(cause) => CheckResult::Unknown(cause),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SatResult {
    Sat,
    Unsat,
    Unknown(UnknownCause),
}

// ---------------------------------------------------------------------------
// Deterministic formulas -> DNF cubes -> integer linear solver
// ---------------------------------------------------------------------------

enum Nnf {
    Const(bool),
    BoolLit(LinVar, bool),
    Le(Lin),
    And(Vec<Nnf>),
    Or(Vec<Nnf>),
}

fn to_nnf(bf: &BF, negate: bool) -> Nnf {
    match bf {
        BF::Const(value) => Nnf::Const(*value ^ negate),
        BF::Var(id) => Nnf::BoolLit(*id, !negate),
        BF::Le(lin) => {
            if !negate {
                Nnf::Le(lin.clone())
            } else {
                // not (lin <= 0) is lin >= 1, i.e. -lin + 1 <= 0
                match lin.neg().and_then(|l| l.add_const(1)) {
                    Some(l) => Nnf::Le(l),
                    None => Nnf::Const(false),
                }
            }
        }
        BF::And(values) => {
            let parts: Vec<Nnf> = values.iter().map(|v| to_nnf(v, negate)).collect();
            if negate {
                Nnf::Or(parts)
            } else {
                Nnf::And(parts)
            }
        }
        BF::Or(values) => {
            let parts: Vec<Nnf> = values.iter().map(|v| to_nnf(v, negate)).collect();
            if negate {
                Nnf::And(parts)
            } else {
                Nnf::Or(parts)
            }
        }
        BF::Not(inner) => to_nnf(inner, !negate),
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq)]
struct Cube {
    bools: BTreeMap<LinVar, bool>,
    lins: Vec<Lin>,
}

impl Cube {
    fn normalize(&mut self) {
        self.lins.sort();
        self.lins.dedup();
    }
}

/// A cube with a subset of another cube's constraints covers every model of
/// the stronger cube, so the stronger cube is redundant in a disjunction.
/// Keeping only minimal cubes collapses duplicate and weaker/stronger
/// encodings of the same case (for example `i <= 0` versus `i == 0` under
/// `0 <= i`), which repeated conditional nested-write facts otherwise
/// multiply past the DNF cube cap (D245).
fn cube_subsumes(weaker: &Cube, stronger: &Cube) -> bool {
    weaker
        .bools
        .iter()
        .all(|(id, value)| stronger.bools.get(id) == Some(value))
        && weaker.lins.iter().all(|lin| stronger.lins.contains(lin))
}

fn insert_cube(out: &mut Vec<Cube>, cube: Cube) {
    if out.iter().any(|existing| cube_subsumes(existing, &cube)) {
        return;
    }
    out.retain(|existing| !cube_subsumes(&cube, existing));
    out.push(cube);
}

fn product_cubes(left: Vec<Cube>, right: Vec<Cube>, cap: usize) -> Option<Vec<Cube>> {
    // Allow a bounded raw pair count above the cube cap so subsumption and
    // feasibility pruning can shrink the result back under it (D245).
    if left.len().saturating_mul(right.len()) > cap.saturating_mul(8) {
        return None;
    }
    let mut out = Vec::new();
    for a in &left {
        for b in &right {
            let mut cube = a.clone();
            let mut consistent = true;
            for (&id, &value) in &b.bools {
                if let Some(existing) = cube.bools.get(&id)
                    && *existing != value
                {
                    consistent = false;
                    break;
                }
                cube.bools.insert(id, value);
            }
            if !consistent {
                continue;
            }
            cube.lins.extend(b.lins.iter().cloned());
            // Linear feasibility is independent of the remaining boolean
            // choices, so an infeasible partial cube can never contribute a
            // model (D096). Keep unknown results so the final cube loop still
            // reports `unknown` conservatively.
            if !cube.lins.is_empty() {
                let constraints = linear_constraints(&cube);
                let mut nodes = 0usize;
                if matches!(
                    integer_feasible(&constraints, 0, &mut nodes),
                    IntResult::Infeasible(_)
                ) {
                    continue;
                }
            }
            cube.normalize();
            insert_cube(&mut out, cube);
            if out.len() > cap {
                return None;
            }
        }
    }
    Some(out)
}

fn dnf(nnf: &Nnf, cap: usize) -> Option<Vec<Cube>> {
    match nnf {
        Nnf::Const(true) => Some(vec![Cube::default()]),
        Nnf::Const(false) => Some(Vec::new()),
        Nnf::BoolLit(id, value) => {
            let mut cube = Cube::default();
            cube.bools.insert(*id, *value);
            Some(vec![cube])
        }
        Nnf::Le(lin) => Some(vec![Cube {
            bools: BTreeMap::new(),
            lins: vec![lin.clone()],
        }]),
        Nnf::And(parts) => {
            // Process linear constraints and literals before disjunctions so
            // infeasible linear cubes are pruned before boolean expansion
            // multiplies (D096).
            let mut ordered: Vec<&Nnf> = parts.iter().collect();
            ordered.sort_by_key(|part| match part {
                Nnf::Const(_) => 0,
                Nnf::Le(_) => 1,
                Nnf::BoolLit(..) => 2,
                Nnf::And(_) => 3,
                Nnf::Or(_) => 4,
            });
            let mut cubes = vec![Cube::default()];
            for part in ordered {
                let part_cubes = dnf(part, cap)?;
                cubes = product_cubes(cubes, part_cubes, cap)?;
                if cubes.is_empty() {
                    return Some(Vec::new());
                }
            }
            Some(cubes)
        }
        Nnf::Or(parts) => {
            let mut cubes = Vec::new();
            for part in parts {
                let mut part_cubes = dnf(part, cap)?;
                for mut cube in part_cubes.drain(..) {
                    cube.normalize();
                    insert_cube(&mut cubes, cube);
                    if cubes.len() > cap {
                        return None;
                    }
                }
            }
            Some(cubes)
        }
    }
}

const CUBE_CAP: usize = 256;

fn product_cubes_certified(
    left: &[Cube],
    right: &[Cube],
    cap: usize,
) -> Option<(Vec<Cube>, Vec<PrunedCube>)> {
    if left.len().saturating_mul(right.len()) > cap.saturating_mul(8) {
        return None;
    }
    let mut out = Vec::new();
    let mut pruned = Vec::new();
    let mut product_index = 0usize;
    for a in left {
        for b in right {
            let mut cube = a.clone();
            let mut consistent = true;
            for (&id, &value) in &b.bools {
                if let Some(existing) = cube.bools.get(&id)
                    && *existing != value
                {
                    consistent = false;
                    break;
                }
                cube.bools.insert(id, value);
            }
            if !consistent {
                continue;
            }
            cube.lins.extend(b.lins.iter().cloned());
            let index = product_index;
            product_index += 1;
            if !cube.lins.is_empty() {
                let constraints = linear_constraints(&cube);
                let mut nodes = 0usize;
                if let IntResult::Infeasible(witness) =
                    integer_feasible_captured(&constraints, 0, &mut nodes, true)
                {
                    pruned.push(PrunedCube {
                        index,
                        cube,
                        witness,
                    });
                    continue;
                }
            }
            cube.normalize();
            insert_cube(&mut out, cube);
            if out.len() > cap {
                return None;
            }
        }
    }
    Some((out, pruned))
}

fn dnf_with_cert(nnf: &Nnf, cap: usize) -> Option<(Vec<Cube>, DnfCertificate)> {
    match nnf {
        Nnf::Const(true) => Some((vec![Cube::default()], DnfCertificate::Const(true))),
        Nnf::Const(false) => Some((Vec::new(), DnfCertificate::Const(false))),
        Nnf::BoolLit(id, value) => {
            let mut cube = Cube::default();
            cube.bools.insert(*id, *value);
            Some((
                vec![cube],
                DnfCertificate::BoolLit {
                    var: *id,
                    value: *value,
                },
            ))
        }
        Nnf::Le(lin) => Some((
            vec![Cube {
                bools: BTreeMap::new(),
                lins: vec![lin.clone()],
            }],
            DnfCertificate::Le(lin.clone()),
        )),
        Nnf::And(parts) => {
            let mut ordered: Vec<&Nnf> = parts.iter().collect();
            ordered.sort_by_key(|part| match part {
                Nnf::Const(_) => 0,
                Nnf::Le(_) => 1,
                Nnf::BoolLit(..) => 2,
                Nnf::And(_) => 3,
                Nnf::Or(_) => 4,
            });
            let mut cubes = vec![Cube::default()];
            let mut cert_parts = Vec::new();
            let mut pruned_steps = Vec::new();
            for part in ordered {
                let (part_cubes, part_cert) = dnf_with_cert(part, cap)?;
                let (next, pruned) = product_cubes_certified(&cubes, &part_cubes, cap)?;
                cubes = next;
                cert_parts.push(part_cert);
                pruned_steps.push(pruned);
                if cubes.is_empty() {
                    return Some((
                        Vec::new(),
                        DnfCertificate::And {
                            parts: cert_parts,
                            pruned: pruned_steps,
                        },
                    ));
                }
            }
            Some((
                cubes,
                DnfCertificate::And {
                    parts: cert_parts,
                    pruned: pruned_steps,
                },
            ))
        }
        Nnf::Or(parts) => {
            let mut cubes = Vec::new();
            let mut cert_parts = Vec::new();
            for part in parts {
                let (part_cubes, part_cert) = dnf_with_cert(part, cap)?;
                for mut cube in part_cubes {
                    cube.normalize();
                    insert_cube(&mut cubes, cube);
                    if cubes.len() > cap {
                        return None;
                    }
                }
                cert_parts.push(part_cert);
            }
            Some((cubes, DnfCertificate::Or { parts: cert_parts }))
        }
    }
}

fn simplify_forced(bf: &BF, forced: &BTreeMap<LinVar, bool>) -> BF {
    match bf {
        BF::Const(value) => BF::Const(*value),
        BF::Le(lin) => BF::Le(lin.clone()),
        BF::Var(id) => match forced.get(id) {
            Some(&value) => BF::Const(value),
            None => BF::Var(*id),
        },
        BF::Not(inner) => bf_not(simplify_forced(inner, forced)),
        BF::And(values) => bf_and(
            values
                .iter()
                .map(|value| simplify_forced(value, forced))
                .collect(),
        ),
        BF::Or(values) => bf_or(
            values
                .iter()
                .map(|value| simplify_forced(value, forced))
                .collect(),
        ),
    }
}

/// Propagate top-level boolean unit conjuncts to a fixed point before DNF
/// expansion (D094). This is equivalence-preserving simplification: forced
/// literals are substituted into all conjuncts, which can turn clauses into
/// new units or false and prune formula expansion that would otherwise hit
/// the cube cap. Returns `None` when the formula is definitely unsatisfiable.
fn propagate_boolean_units(bf: &BF) -> Option<BF> {
    let mut forced: BTreeMap<LinVar, bool> = BTreeMap::new();
    loop {
        let simplified = simplify_forced(bf, &forced);
        let conjuncts = match simplified {
            BF::Const(false) => return None,
            BF::Const(true) => return Some(BF::Const(true)),
            BF::And(values) => values,
            other => vec![other],
        };
        let mut grew = false;
        for conjunct in &conjuncts {
            let unit = match conjunct {
                BF::Var(id) => Some((*id, true)),
                BF::Not(inner) => match inner.as_ref() {
                    BF::Var(id) => Some((*id, false)),
                    _ => None,
                },
                _ => None,
            };
            let Some((id, value)) = unit else {
                continue;
            };
            match forced.get(&id) {
                Some(&existing) if existing != value => return None,
                Some(_) => {}
                None => {
                    forced.insert(id, value);
                    grew = true;
                }
            }
        }
        if !grew {
            let kept: Vec<BF> = conjuncts
                .into_iter()
                .filter(|value| !matches!(value, BF::Const(true)))
                .collect();
            if kept.iter().any(|value| matches!(value, BF::Const(false))) {
                return None;
            }
            return Some(bf_and(kept));
        }
    }
}

const DPLL_DEPTH_LIMIT: u32 = 16;
const DPLL_NODE_LIMIT: u32 = 256;

fn collect_bool_vars(bf: &BF, vars: &mut BTreeSet<LinVar>) {
    match bf {
        BF::Const(_) | BF::Le(_) => {}
        BF::Var(id) => {
            vars.insert(*id);
        }
        BF::And(values) | BF::Or(values) => {
            for value in values {
                collect_bool_vars(value, vars);
            }
        }
        BF::Not(inner) => collect_bool_vars(inner, vars),
    }
}

fn sat_cubes(cubes: Vec<Cube>) -> SatResult {
    let mut unknown: Option<UnknownCause> = None;
    for cube in cubes {
        let constraints = linear_constraints(&cube);
        let mut nodes = 0usize;
        match integer_feasible(&constraints, 0, &mut nodes) {
            IntResult::Feasible => return SatResult::Sat,
            IntResult::Infeasible(_) => {}
            IntResult::Unknown(cause) => {
                unknown = Some(match unknown {
                    Some(existing) => existing.min(cause),
                    None => cause,
                });
            }
        }
    }
    match unknown {
        Some(cause) => SatResult::Unknown(cause),
        None => SatResult::Unsat,
    }
}

fn sat_cubes_captured(cubes: Vec<Cube>) -> (SatResult, Option<Vec<IntWitness>>) {
    let mut unknown: Option<UnknownCause> = None;
    let mut witnesses = Vec::with_capacity(cubes.len());
    for cube in cubes {
        let constraints = linear_constraints(&cube);
        let mut nodes = 0usize;
        match integer_feasible_captured(&constraints, 0, &mut nodes, true) {
            IntResult::Feasible => return (SatResult::Sat, None),
            IntResult::Infeasible(witness) => witnesses.push(witness),
            IntResult::Unknown(cause) => {
                unknown = Some(match unknown {
                    Some(existing) => existing.min(cause),
                    None => cause,
                });
            }
        }
    }
    match unknown {
        Some(cause) => (SatResult::Unknown(cause), None),
        None => (SatResult::Unsat, Some(witnesses)),
    }
}

/// Decide satisfiability with DNF cubes per branch; when DNF exceeds the cube
/// cap, branch deterministically on the smallest Boolean variable and retry
/// under each assignment (D099). Both branches must be `Unsat` to report
/// `Unsat`; any `Sat` branch decides `Sat`; unresolved branches keep `Unknown`.
/// When `capture` is set, an `Unsat` result also returns the structural
/// zero-search witness tree (D414).
fn sat_bf_limited_inner(
    bf: &BF,
    depth: u32,
    nodes: &mut u32,
    capture: bool,
) -> (SatResult, Option<FormulaRefutation>) {
    *nodes += 1;
    if depth > DPLL_DEPTH_LIMIT || *nodes > DPLL_NODE_LIMIT {
        return (SatResult::Unknown(UnknownCause::DpllBudget), None);
    }
    let Some(bf) = propagate_boolean_units(bf) else {
        let witness = capture.then_some(FormulaRefutation::UnitContradiction);
        return (SatResult::Unsat, witness);
    };
    let nnf = to_nnf(&bf, false);
    if capture {
        if let Some((cubes, certificate)) = dnf_with_cert(&nnf, CUBE_CAP) {
            let (result, cube_witnesses) = sat_cubes_captured(cubes);
            let witness = match (result, cube_witnesses) {
                (SatResult::Unsat, Some(cubes)) => {
                    Some(FormulaRefutation::Dnf { certificate, cubes })
                }
                _ => None,
            };
            return (result, witness);
        }
    } else if let Some(cubes) = dnf(&nnf, CUBE_CAP) {
        return (sat_cubes(cubes), None);
    }
    let mut vars = BTreeSet::new();
    collect_bool_vars(&bf, &mut vars);
    let Some(&var) = vars.iter().next() else {
        let _ = (depth, &nodes);
        return (SatResult::Unknown(UnknownCause::DnfBudget), None);
    };
    let when_true = bf_and(vec![bf.clone(), BF::Var(var)]);
    let (first, true_witness) = sat_bf_limited_inner(&when_true, depth + 1, nodes, capture);
    if first == SatResult::Sat {
        return (SatResult::Sat, None);
    }
    let when_false = bf_and(vec![bf, BF::Not(Box::new(BF::Var(var)))]);
    let (second, false_witness) = sat_bf_limited_inner(&when_false, depth + 1, nodes, capture);
    match (first, second) {
        (SatResult::Sat, _) | (_, SatResult::Sat) => (SatResult::Sat, None),
        (SatResult::Unsat, SatResult::Unsat) => {
            let witness = match (true_witness, false_witness) {
                (Some(when_true), Some(when_false)) => Some(FormulaRefutation::BoolSplit {
                    var,
                    when_true: Box::new(when_true),
                    when_false: Box::new(when_false),
                }),
                _ => None,
            };
            (SatResult::Unsat, witness)
        }
        (SatResult::Unknown(a), SatResult::Unknown(b)) => (SatResult::Unknown(a.min(b)), None),
        (SatResult::Unknown(cause), _) | (_, SatResult::Unknown(cause)) => {
            (SatResult::Unknown(cause), None)
        }
    }
}

fn sat_bf_limited(bf: &BF, depth: u32, nodes: &mut u32) -> SatResult {
    sat_bf_limited_inner(bf, depth, nodes, false).0
}

fn sat_bf(bf: &BF) -> SatResult {
    let mut nodes = 0u32;
    sat_bf_limited(bf, 0, &mut nodes)
}

fn sat_bf_with_witness(bf: &BF) -> (SatResult, Option<FormulaRefutation>) {
    let mut nodes = 0u32;
    sat_bf_limited_inner(bf, 0, &mut nodes, true)
}

// ---------------------------------------------------------------------------
// Zero-search witness replay (D414)
// ---------------------------------------------------------------------------

fn replay_normalize_row(mut row: CertRow) -> Option<CertRow> {
    row.coeffs.retain(|_, coeff| coeff.num != 0);
    let mut scale = 1i128;
    let mut any = false;
    for coeff in row.coeffs.values() {
        if coeff.num != 0 {
            any = true;
            let g = gcd(scale, coeff.den);
            scale = scale.checked_div(g)?.checked_mul(coeff.den)?;
        }
    }
    if !any {
        return Some(row);
    }
    let mut ints = BTreeMap::new();
    let mut g = 0i128;
    for (&id, coeff) in &row.coeffs {
        if coeff.num == 0 {
            continue;
        }
        let factor = scale.checked_div(coeff.den)?;
        let value = coeff.num.checked_mul(factor)?;
        if value != 0 {
            g = gcd(g, value.checked_abs()?);
            ints.insert(id, value);
        }
    }
    if g == 0 {
        return Some(row);
    }
    let mut coeffs = BTreeMap::new();
    for (id, value) in ints {
        if value != 0 {
            coeffs.insert(id, Rat::from_i128(value / g));
        }
    }
    let scaled = row.rhs.mul(Rat::from_i128(scale))?;
    let divided = scaled.div(Rat::from_i128(g))?;
    let rhs = Rat::from_i128(divided.floor()?);
    Some(CertRow { coeffs, rhs })
}

fn replay_normalize_lin(lin: &Lin) -> Option<CertRow> {
    let mut coeffs = BTreeMap::new();
    for (&id, &value) in &lin.coeffs {
        if value != 0 {
            coeffs.insert(id, Rat::from_i128(value));
        }
    }
    let rhs = Rat::from_i128(lin.constant.checked_neg()?);
    replay_normalize_row(CertRow { coeffs, rhs })
}

fn combine_cert_rows(
    left: &CertRow,
    left_scale: Rat,
    right: &CertRow,
    right_scale: Rat,
) -> Option<CertRow> {
    let mut coeffs = BTreeMap::new();
    for (&id, &coeff) in &left.coeffs {
        let term = coeff.mul(left_scale)?;
        let entry = coeffs.entry(id).or_insert_with(Rat::zero);
        *entry = (*entry).add(term)?;
    }
    for (&id, &coeff) in &right.coeffs {
        let term = coeff.mul(right_scale)?;
        let entry = coeffs.entry(id).or_insert_with(Rat::zero);
        *entry = (*entry).add(term)?;
    }
    let rhs = left.rhs.mul(left_scale)?.add(right.rhs.mul(right_scale)?)?;
    Some(CertRow { coeffs, rhs })
}

fn replay_int_witness(
    witness: &IntWitness,
    expected_constraints: &[Lin],
) -> Result<(), WitnessError> {
    match witness {
        IntWitness::Uncertified => Err(WitnessError::BadStep),
        IntWitness::Linear(linear) => {
            if linear.constraints.as_slice() != expected_constraints {
                return Err(WitnessError::BadConstraint);
            }
            if linear.conclusion >= linear.steps.len() {
                return Err(WitnessError::BadStep);
            }
            for (index, step) in linear.steps.iter().enumerate() {
                let expected = match &step.kind {
                    LinearStepKind::Leaf(constraint) => {
                        let lin = linear
                            .constraints
                            .get(*constraint)
                            .ok_or(WitnessError::BadConstraint)?;
                        replay_normalize_lin(lin).ok_or(WitnessError::ArithmeticOverflow)?
                    }
                    LinearStepKind::Combine {
                        left,
                        left_scale,
                        right,
                        right_scale,
                    } => {
                        if *left >= index
                            || *right >= index
                            || left_scale.num < 0
                            || right_scale.num < 0
                        {
                            return Err(WitnessError::BadCombination);
                        }
                        let combined = combine_cert_rows(
                            &linear.steps[*left].row,
                            *left_scale,
                            &linear.steps[*right].row,
                            *right_scale,
                        )
                        .ok_or(WitnessError::ArithmeticOverflow)?;
                        replay_normalize_row(combined).ok_or(WitnessError::ArithmeticOverflow)?
                    }
                };
                if expected != step.row {
                    return Err(WitnessError::BadStep);
                }
            }
            if !linear.steps[linear.conclusion].row.is_contradiction() {
                return Err(WitnessError::NotContradiction);
            }
            Ok(())
        }
        IntWitness::Split {
            constraints,
            var,
            floor,
            le,
            ge,
        } => {
            if constraints.as_slice() != expected_constraints {
                return Err(WitnessError::BadConstraint);
            }
            let ceil = floor
                .checked_add(1)
                .ok_or(WitnessError::ArithmeticOverflow)?;
            let le_bound = Lin {
                coeffs: BTreeMap::from([(*var, 1)]),
                constant: floor
                    .checked_neg()
                    .ok_or(WitnessError::ArithmeticOverflow)?,
            };
            let mut le_constraints = constraints.clone();
            le_constraints.push(le_bound);
            let ge_bound = Lin {
                coeffs: BTreeMap::from([(*var, -1)]),
                constant: ceil,
            };
            let mut ge_constraints = constraints.clone();
            ge_constraints.push(ge_bound);
            replay_int_witness(le, &le_constraints)?;
            replay_int_witness(ge, &ge_constraints)
        }
    }
}

fn replay_product_cubes(
    left: &[Cube],
    right: &[Cube],
    cap: usize,
    pruned: &[PrunedCube],
) -> Result<Vec<Cube>, WitnessError> {
    if left.len().saturating_mul(right.len()) > cap.saturating_mul(8) {
        return Err(WitnessError::SplitMismatch);
    }
    let mut out = Vec::new();
    let mut pruned_iter = pruned.iter();
    let mut pending = pruned_iter.next();
    let mut product_index = 0usize;
    for a in left {
        for b in right {
            let mut cube = a.clone();
            let mut consistent = true;
            for (&id, &value) in &b.bools {
                if let Some(existing) = cube.bools.get(&id)
                    && *existing != value
                {
                    consistent = false;
                    break;
                }
                cube.bools.insert(id, value);
            }
            if !consistent {
                continue;
            }
            cube.lins.extend(b.lins.iter().cloned());
            let index = product_index;
            product_index += 1;
            if let Some(entry) = pending {
                if entry.index < index {
                    return Err(WitnessError::BadStep);
                }
                if entry.index == index {
                    if cube.lins.is_empty() || entry.cube != cube {
                        return Err(WitnessError::BadStep);
                    }
                    let constraints = linear_constraints(&cube);
                    replay_int_witness(&entry.witness, &constraints)?;
                    pending = pruned_iter.next();
                    continue;
                }
            }
            cube.normalize();
            insert_cube(&mut out, cube);
            if out.len() > cap {
                return Err(WitnessError::SplitMismatch);
            }
        }
    }
    if pending.is_some() {
        return Err(WitnessError::BadStep);
    }
    Ok(out)
}

fn replay_dnf_certificate(
    nnf: &Nnf,
    certificate: &DnfCertificate,
) -> Result<Vec<Cube>, WitnessError> {
    match (nnf, certificate) {
        (Nnf::Const(value), DnfCertificate::Const(cert_value)) => {
            if value != cert_value {
                return Err(WitnessError::SplitMismatch);
            }
            Ok(if *value {
                vec![Cube::default()]
            } else {
                Vec::new()
            })
        }
        (
            Nnf::BoolLit(var, value),
            DnfCertificate::BoolLit {
                var: cert_var,
                value: cert_value,
            },
        ) => {
            if var != cert_var || value != cert_value {
                return Err(WitnessError::SplitMismatch);
            }
            let mut cube = Cube::default();
            cube.bools.insert(*var, *value);
            Ok(vec![cube])
        }
        (Nnf::Le(lin), DnfCertificate::Le(cert_lin)) => {
            if lin != cert_lin {
                return Err(WitnessError::SplitMismatch);
            }
            Ok(vec![Cube {
                bools: BTreeMap::new(),
                lins: vec![lin.clone()],
            }])
        }
        (
            Nnf::And(parts),
            DnfCertificate::And {
                parts: cert_parts,
                pruned,
            },
        ) => {
            let mut ordered: Vec<&Nnf> = parts.iter().collect();
            ordered.sort_by_key(|part| match part {
                Nnf::Const(_) => 0,
                Nnf::Le(_) => 1,
                Nnf::BoolLit(..) => 2,
                Nnf::And(_) => 3,
                Nnf::Or(_) => 4,
            });
            if cert_parts.len() > ordered.len() || pruned.len() != cert_parts.len() {
                return Err(WitnessError::SplitMismatch);
            }
            let mut cubes = vec![Cube::default()];
            for (index, (part, part_cert)) in ordered.iter().zip(cert_parts.iter()).enumerate() {
                let part_cubes = replay_dnf_certificate(part, part_cert)?;
                cubes = replay_product_cubes(&cubes, &part_cubes, CUBE_CAP, &pruned[index])?;
                if cubes.is_empty() && index + 1 != cert_parts.len() {
                    return Err(WitnessError::SplitMismatch);
                }
            }
            if cert_parts.len() < ordered.len() && !cubes.is_empty() {
                return Err(WitnessError::SplitMismatch);
            }
            Ok(cubes)
        }
        (Nnf::Or(parts), DnfCertificate::Or { parts: cert_parts }) => {
            if parts.len() != cert_parts.len() {
                return Err(WitnessError::SplitMismatch);
            }
            let mut cubes = Vec::new();
            for (part, part_cert) in parts.iter().zip(cert_parts.iter()) {
                let part_cubes = replay_dnf_certificate(part, part_cert)?;
                for mut cube in part_cubes {
                    cube.normalize();
                    insert_cube(&mut cubes, cube);
                    if cubes.len() > CUBE_CAP {
                        return Err(WitnessError::SplitMismatch);
                    }
                }
            }
            Ok(cubes)
        }
        _ => Err(WitnessError::SplitMismatch),
    }
}

fn replay_formula(formula: &BF, refutation: &FormulaRefutation) -> Result<(), WitnessError> {
    match refutation {
        FormulaRefutation::UnitContradiction => {
            if propagate_boolean_units(formula).is_none() {
                Ok(())
            } else {
                Err(WitnessError::FormulaMismatch)
            }
        }
        FormulaRefutation::Dnf { certificate, cubes } => {
            let propagated =
                propagate_boolean_units(formula).ok_or(WitnessError::FormulaMismatch)?;
            let nnf = to_nnf(&propagated, false);
            let computed = replay_dnf_certificate(&nnf, certificate)?;
            if computed.len() != cubes.len() {
                return Err(WitnessError::BadStep);
            }
            for (cube, witness) in computed.iter().zip(cubes.iter()) {
                let constraints = linear_constraints(cube);
                replay_int_witness(witness, &constraints)?;
            }
            Ok(())
        }
        FormulaRefutation::BoolSplit {
            var,
            when_true,
            when_false,
        } => {
            let propagated =
                propagate_boolean_units(formula).ok_or(WitnessError::FormulaMismatch)?;
            let true_formula = bf_and(vec![propagated.clone(), BF::Var(*var)]);
            replay_formula(&true_formula, when_true)?;
            let false_formula = bf_and(vec![propagated, BF::Not(Box::new(BF::Var(*var)))]);
            replay_formula(&false_formula, when_false)
        }
    }
}

fn replay_witness(witness: &ProofWitness) -> Result<(), WitnessError> {
    replay_formula(&witness.counterexample, &witness.refutation)
}

#[cfg(test)]
fn mint_witness(counterexample: &BF) -> Option<ProofWitness> {
    let (result, refutation) = sat_bf_with_witness(counterexample);
    if result != SatResult::Unsat {
        return None;
    }
    Some(ProofWitness {
        counterexample: counterexample.clone(),
        refutation: refutation?,
    })
}

const INT64_MIN_I128: i128 = i64::MIN as i128;
const INT64_MAX_I128: i128 = i64::MAX as i128;

fn linear_constraints(cube: &Cube) -> Vec<Lin> {
    let mut out = cube.lins.clone();
    let mut vars = BTreeSet::new();
    for lin in &out {
        for &id in lin.coeffs.keys() {
            vars.insert(id);
        }
    }
    for id in vars {
        // x <= INT64_MAX
        let mut upper = BTreeMap::new();
        upper.insert(id, 1);
        out.push(Lin {
            coeffs: upper,
            constant: -INT64_MAX_I128,
        });
        // x >= INT64_MIN  <=>  -x + INT64_MIN <= 0
        let mut lower = BTreeMap::new();
        lower.insert(id, -1);
        out.push(Lin {
            coeffs: lower,
            constant: INT64_MIN_I128,
        });
        if id & LENGTH_VAR_TAG != 0 {
            // Modeled list/string lengths are non-negative: -x <= 0 (D068).
            let mut length_lower = BTreeMap::new();
            length_lower.insert(id, -1);
            out.push(Lin {
                coeffs: length_lower,
                constant: 0,
            });
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rat {
    num: i128,
    den: i128,
}

impl Rat {
    fn new(num: i128, den: i128) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let (num, den) = if den < 0 {
            (num.checked_neg()?, den.checked_neg()?)
        } else {
            (num, den)
        };
        let g = gcd(num.abs(), den);
        let g = if g == 0 { 1 } else { g };
        Some(Self {
            num: num / g,
            den: den / g,
        })
    }

    fn from_i128(value: i128) -> Self {
        Self { num: value, den: 1 }
    }

    fn zero() -> Self {
        Self { num: 0, den: 1 }
    }

    fn is_int(&self) -> bool {
        self.den == 1
    }

    fn add(self, other: Rat) -> Option<Rat> {
        let num = self
            .num
            .checked_mul(other.den)?
            .checked_add(other.num.checked_mul(self.den)?)?;
        let den = self.den.checked_mul(other.den)?;
        Rat::new(num, den)
    }

    fn sub(self, other: Rat) -> Option<Rat> {
        self.add(other.neg()?)
    }

    fn mul(self, other: Rat) -> Option<Rat> {
        Rat::new(
            self.num.checked_mul(other.num)?,
            self.den.checked_mul(other.den)?,
        )
    }

    fn div(self, other: Rat) -> Option<Rat> {
        if other.num == 0 {
            return None;
        }
        Rat::new(
            self.num.checked_mul(other.den)?,
            self.den.checked_mul(other.num)?,
        )
    }

    fn neg(self) -> Option<Rat> {
        Some(Rat {
            num: self.num.checked_neg()?,
            den: self.den,
        })
    }

    fn cmp(self, other: Rat) -> Option<std::cmp::Ordering> {
        let left = self.num.checked_mul(other.den)?;
        let right = other.num.checked_mul(self.den)?;
        Some(left.cmp(&right))
    }

    fn floor(self) -> Option<i128> {
        if self.den == 1 {
            return Some(self.num);
        }
        let q = self.num / self.den;
        let r = self.num % self.den;
        if r != 0 && self.num < 0 {
            Some(q.checked_sub(1)?)
        } else {
            Some(q)
        }
    }
}

fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

/// Sparse normalized integer inequality `sum(coeffs[x] * x) <= rhs` used by
/// the zero-search witness replay path (D414).
#[derive(Clone, Debug, PartialEq, Eq)]
struct CertRow {
    coeffs: BTreeMap<LinVar, Rat>,
    rhs: Rat,
}

impl CertRow {
    fn is_contradiction(&self) -> bool {
        self.coeffs.is_empty() && self.rhs.num < 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum LinearStepKind {
    /// Normalized leaf from the certificate's input constraint at this index.
    Leaf(usize),
    /// Positive linear combination of two earlier steps before normalization.
    Combine {
        left: usize,
        left_scale: Rat,
        right: usize,
        right_scale: Rat,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LinearStep {
    kind: LinearStepKind,
    row: CertRow,
}

/// Linear-infeasibility certificate over a normalized integer constraint
/// system. Every step is justified by leaf normalization or a positive linear
/// combination followed by normalization.
#[derive(Clone, Debug, PartialEq, Eq)]
struct LinearWitness {
    constraints: Vec<Lin>,
    steps: Vec<LinearStep>,
    conclusion: usize,
}

/// Integer infeasibility certificate: either a linear proof or an integer
/// branch split `x <= floor` / `x >= floor + 1` with both branches refuted.
#[derive(Clone, Debug, PartialEq, Eq)]
enum IntWitness {
    /// Placeholder on solver paths that do not mint a witness (D414).
    Uncertified,
    Linear(LinearWitness),
    Split {
        constraints: Vec<Lin>,
        var: LinVar,
        floor: i128,
        le: Box<IntWitness>,
        ge: Box<IntWitness>,
    },
}

/// One product cube that the solver dropped as integer-infeasible while
/// expanding a DNF conjunction (D414). `index` is the deterministic position
/// of the non-conflicting product cube in that product step.
#[derive(Clone, Debug, PartialEq, Eq)]
struct PrunedCube {
    index: usize,
    cube: Cube,
    witness: IntWitness,
}

/// Structural DNF certificate mirroring the deterministic expansion of an NNF
/// formula. Replay recomputes cubes syntactically and verifies each recorded
/// infeasibility prune with its linear certificate, without calling the
/// solver search.
#[derive(Clone, Debug, PartialEq, Eq)]
enum DnfCertificate {
    Const(bool),
    BoolLit {
        var: LinVar,
        value: bool,
    },
    Le(Lin),
    And {
        parts: Vec<DnfCertificate>,
        pruned: Vec<Vec<PrunedCube>>,
    },
    Or {
        parts: Vec<DnfCertificate>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum FormulaRefutation {
    /// Deterministic unit propagation reached false.
    UnitContradiction,
    /// The prepared counterexample's DNF has a certified refutation for every
    /// final cube.
    Dnf {
        certificate: DnfCertificate,
        cubes: Vec<IntWitness>,
    },
    /// Deterministic boolean branch split with both branches refuted.
    BoolSplit {
        var: LinVar,
        when_true: Box<FormulaRefutation>,
        when_false: Box<FormulaRefutation>,
    },
}

/// Zero-search checkable proof of an accepted proof-lite obligation (D414).
/// The counterexample formula is the exact formula proved unsatisfiable; any
/// mismatch or broken certificate rejects the witness.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ProofWitness {
    counterexample: BF,
    refutation: FormulaRefutation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WitnessError {
    FormulaMismatch,
    SplitMismatch,
    BadConstraint,
    BadStep,
    BadCombination,
    NotContradiction,
    ArithmeticOverflow,
}

#[derive(Clone)]
struct Ineq {
    coeffs: Vec<Rat>,
    rhs: Rat,
    /// Index of this row's certificate step (D414).
    step: usize,
}

enum FmResult {
    Infeasible(IntWitness),
    Model(Vec<Rat>),
    Unknown,
}

/// Scale an inequality to primitive integer coefficients and floor its
/// right-hand side (D078). Every modeled variable is an integer, so for
/// `sum(c_i * x_i) <= rhs` with rational coefficients we may multiply by the
/// positive least common multiple of the denominators, divide by the gcd of
/// the integer coefficients, and floor the right-hand side without changing
/// the integer solution set.
fn normalize_ineq(c: &mut Ineq) -> Option<()> {
    let mut scale = 1i128;
    let mut any = false;
    for a in &c.coeffs {
        if a.num != 0 {
            any = true;
            let g = gcd(scale, a.den);
            scale = scale.checked_div(g)?.checked_mul(a.den)?;
        }
    }
    if !any {
        return Some(());
    }
    let mut ints = Vec::with_capacity(c.coeffs.len());
    for a in &c.coeffs {
        if a.num == 0 {
            ints.push(0i128);
        } else {
            let factor = scale.checked_div(a.den)?;
            ints.push(a.num.checked_mul(factor)?);
        }
    }
    let mut g = 0i128;
    for v in &ints {
        g = gcd(g, v.checked_abs()?);
    }
    if g == 0 {
        return Some(());
    }
    for (slot, &v) in c.coeffs.iter_mut().zip(ints.iter()) {
        *slot = Rat::from_i128(v / g);
    }
    let scaled = c.rhs.mul(Rat::from_i128(scale))?;
    let divided = scaled.div(Rat::from_i128(g))?;
    c.rhs = Rat::from_i128(divided.floor()?);
    Some(())
}

enum AddRow {
    Added,
    Redundant,
    Infeasible,
}

fn add_row(rows: &mut Vec<Ineq>, row: Ineq) -> AddRow {
    if row.coeffs.iter().all(|a| a.num == 0) {
        return if row.rhs.num < 0 {
            AddRow::Infeasible
        } else {
            AddRow::Redundant
        };
    }
    for existing in rows.iter_mut() {
        if existing.coeffs == row.coeffs {
            match row.rhs.cmp(existing.rhs) {
                Some(std::cmp::Ordering::Less) => {
                    existing.rhs = row.rhs;
                    existing.step = row.step;
                    return AddRow::Redundant;
                }
                Some(_) => return AddRow::Redundant,
                None => break,
            }
        }
    }
    rows.push(row);
    AddRow::Added
}

fn cert_row_from_ineq(ineq: &Ineq, var_ids: &[LinVar]) -> CertRow {
    let mut coeffs = BTreeMap::new();
    for (idx, coeff) in ineq.coeffs.iter().enumerate() {
        if coeff.num != 0 {
            coeffs.insert(var_ids[idx], *coeff);
        }
    }
    CertRow {
        coeffs,
        rhs: ineq.rhs,
    }
}

fn row_contradiction(ineq: &Ineq) -> bool {
    ineq.coeffs.iter().all(|a| a.num == 0) && ineq.rhs.num < 0
}

fn fm_model(constraints: &[Lin], capture: bool) -> FmResult {
    let mut var_ids = BTreeSet::new();
    for lin in constraints {
        for &id in lin.coeffs.keys() {
            var_ids.insert(id);
        }
    }
    let var_ids: Vec<LinVar> = var_ids.into_iter().collect();
    let n = var_ids.len();
    let index_of: BTreeMap<LinVar, usize> =
        var_ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
    let mut steps: Vec<LinearStep> = Vec::new();
    let mut current: Vec<Ineq> = Vec::new();
    for (constraint_index, lin) in constraints.iter().enumerate() {
        let Some(rhs) = lin.constant.checked_neg().map(Rat::from_i128) else {
            return FmResult::Unknown;
        };
        let mut coeffs = vec![Rat::zero(); n];
        for (&id, &coef) in &lin.coeffs {
            let Some(idx) = index_of.get(&id).copied() else {
                return FmResult::Unknown;
            };
            coeffs[idx] = Rat::from_i128(coef);
        }
        let mut row = Ineq {
            coeffs,
            rhs,
            step: 0,
        };
        if normalize_ineq(&mut row).is_none() {
            return FmResult::Unknown;
        }
        let mut step = 0usize;
        if capture {
            step = steps.len();
            steps.push(LinearStep {
                kind: LinearStepKind::Leaf(constraint_index),
                row: cert_row_from_ineq(&row, &var_ids),
            });
            row.step = step;
        }
        if row_contradiction(&row) {
            let witness = if capture {
                IntWitness::Linear(LinearWitness {
                    constraints: constraints.to_vec(),
                    steps,
                    conclusion: step,
                })
            } else {
                IntWitness::Uncertified
            };
            return FmResult::Infeasible(witness);
        }
        match add_row(&mut current, row) {
            AddRow::Infeasible => {
                let witness = if capture {
                    IntWitness::Linear(LinearWitness {
                        constraints: constraints.to_vec(),
                        steps,
                        conclusion: step,
                    })
                } else {
                    IntWitness::Uncertified
                };
                return FmResult::Infeasible(witness);
            }
            AddRow::Added | AddRow::Redundant => {}
        }
    }
    if n == 0 {
        return FmResult::Model(Vec::new());
    }
    let mut saved: Vec<(usize, Vec<Ineq>)> = Vec::with_capacity(n);
    let mut active: Vec<bool> = vec![true; n];
    for _ in 0..n {
        let Some(k) = (0..n).find(|&k| active[k]) else {
            return FmResult::Unknown;
        };
        active[k] = false;
        saved.push((k, current.clone()));
        let mut pos = Vec::new();
        let mut neg = Vec::new();
        let mut next = Vec::new();
        for c in &current {
            let a = c.coeffs[k];
            if a.num > 0 {
                pos.push(c.clone());
            } else if a.num < 0 {
                neg.push(c.clone());
            } else {
                next.push(c.clone());
            }
        }
        for p in &pos {
            let ap = p.coeffs[k];
            for q in &neg {
                let aq = q.coeffs[k];
                let Some(sp) = aq.neg() else {
                    return FmResult::Unknown;
                };
                let sq = ap;
                let mut coeffs = Vec::with_capacity(n);
                for i in 0..n {
                    let term1 = match sp.mul(p.coeffs[i]) {
                        Some(v) => v,
                        None => return FmResult::Unknown,
                    };
                    let term2 = match sq.mul(q.coeffs[i]) {
                        Some(v) => v,
                        None => return FmResult::Unknown,
                    };
                    match term1.add(term2) {
                        Some(v) => coeffs.push(v),
                        None => return FmResult::Unknown,
                    }
                }
                coeffs[k] = Rat::zero();
                let rhs = match sp
                    .mul(p.rhs)
                    .and_then(|a| sq.mul(q.rhs).and_then(|b| a.add(b)))
                {
                    Some(v) => v,
                    None => return FmResult::Unknown,
                };
                let mut row = Ineq {
                    coeffs,
                    rhs,
                    step: 0,
                };
                if normalize_ineq(&mut row).is_none() {
                    return FmResult::Unknown;
                }
                let mut step = 0usize;
                if capture {
                    step = steps.len();
                    steps.push(LinearStep {
                        kind: LinearStepKind::Combine {
                            left: p.step,
                            left_scale: sp,
                            right: q.step,
                            right_scale: sq,
                        },
                        row: cert_row_from_ineq(&row, &var_ids),
                    });
                    row.step = step;
                }
                if row_contradiction(&row) {
                    let witness = if capture {
                        IntWitness::Linear(LinearWitness {
                            constraints: constraints.to_vec(),
                            steps,
                            conclusion: step,
                        })
                    } else {
                        IntWitness::Uncertified
                    };
                    return FmResult::Infeasible(witness);
                }
                match add_row(&mut next, row) {
                    AddRow::Infeasible => {
                        let witness = if capture {
                            IntWitness::Linear(LinearWitness {
                                constraints: constraints.to_vec(),
                                steps,
                                conclusion: step,
                            })
                        } else {
                            IntWitness::Uncertified
                        };
                        return FmResult::Infeasible(witness);
                    }
                    AddRow::Added | AddRow::Redundant => {}
                }
                if next.len() > 512 {
                    return FmResult::Unknown;
                }
            }
        }
        current = next;
    }
    for c in &current {
        if c.coeffs.iter().any(|a| a.num != 0) {
            return FmResult::Unknown;
        }
        if c.rhs.num < 0 {
            let witness = if capture {
                IntWitness::Linear(LinearWitness {
                    constraints: constraints.to_vec(),
                    steps,
                    conclusion: c.step,
                })
            } else {
                IntWitness::Uncertified
            };
            return FmResult::Infeasible(witness);
        }
    }
    let mut assignment: Vec<Option<Rat>> = vec![None; n];
    for (k, rows) in saved.into_iter().rev() {
        let mut lower: Option<Rat> = None;
        let mut upper: Option<Rat> = None;
        for c in &rows {
            let a = c.coeffs[k];
            if a.num == 0 {
                continue;
            }
            let mut rest = Rat::zero();
            for i in 0..n {
                if i == k {
                    continue;
                }
                if c.coeffs[i].num == 0 {
                    continue;
                }
                let Some(value) = assignment[i] else {
                    return FmResult::Unknown;
                };
                let term = match c.coeffs[i].mul(value) {
                    Some(v) => v,
                    None => return FmResult::Unknown,
                };
                rest = match rest.add(term) {
                    Some(v) => v,
                    None => return FmResult::Unknown,
                };
            }
            let rhs_rest = match c.rhs.sub(rest) {
                Some(v) => v,
                None => return FmResult::Unknown,
            };
            let bound = match rhs_rest.div(a) {
                Some(v) => v,
                None => return FmResult::Unknown,
            };
            if a.num > 0 {
                // x_k <= bound
                match upper {
                    None => upper = Some(bound),
                    Some(existing) => match bound.cmp(existing) {
                        Some(std::cmp::Ordering::Less) => upper = Some(bound),
                        Some(_) => {}
                        None => return FmResult::Unknown,
                    },
                }
            } else {
                // x_k >= bound
                match lower {
                    None => lower = Some(bound),
                    Some(existing) => match bound.cmp(existing) {
                        Some(std::cmp::Ordering::Greater) => lower = Some(bound),
                        Some(_) => {}
                        None => return FmResult::Unknown,
                    },
                }
            }
        }
        let value = if let Some(l) = lower {
            l
        } else if let Some(u) = upper {
            u
        } else {
            Rat::zero()
        };
        assignment[k] = Some(value);
    }
    FmResult::Model(
        assignment
            .into_iter()
            .map(|v| v.unwrap_or_else(Rat::zero))
            .collect(),
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum IntResult {
    Feasible,
    Infeasible(IntWitness),
    Unknown(UnknownCause),
}

fn combine_int_branches_with(
    constraints: &[Lin],
    var: LinVar,
    floor: i128,
    le: IntResult,
    ge: IntResult,
    capture: bool,
) -> IntResult {
    match (le, ge) {
        (IntResult::Feasible, _) | (_, IntResult::Feasible) => IntResult::Feasible,
        (IntResult::Infeasible(le_witness), IntResult::Infeasible(ge_witness)) => {
            if capture {
                IntResult::Infeasible(IntWitness::Split {
                    constraints: constraints.to_vec(),
                    var,
                    floor,
                    le: Box::new(le_witness),
                    ge: Box::new(ge_witness),
                })
            } else {
                IntResult::Infeasible(IntWitness::Uncertified)
            }
        }
        (IntResult::Unknown(a), IntResult::Unknown(b)) => IntResult::Unknown(a.min(b)),
        (IntResult::Unknown(cause), _) | (_, IntResult::Unknown(cause)) => {
            IntResult::Unknown(cause)
        }
    }
}

#[cfg(test)]
fn combine_int_branches(
    constraints: &[Lin],
    var: LinVar,
    floor: i128,
    le: IntResult,
    ge: IntResult,
) -> IntResult {
    combine_int_branches_with(constraints, var, floor, le, ge, true)
}

fn integer_feasible(constraints: &[Lin], depth: usize, nodes: &mut usize) -> IntResult {
    integer_feasible_captured(constraints, depth, nodes, false)
}

fn integer_feasible_captured(
    constraints: &[Lin],
    depth: usize,
    nodes: &mut usize,
    capture: bool,
) -> IntResult {
    *nodes += 1;
    if depth > 24 || *nodes > 256 {
        return IntResult::Unknown(UnknownCause::IntegerSolverLimit);
    }
    match fm_model(constraints, capture) {
        FmResult::Infeasible(witness) => IntResult::Infeasible(witness),
        FmResult::Unknown => IntResult::Unknown(UnknownCause::IntegerSolverOverflow),
        FmResult::Model(values) => {
            let mut var_ids = BTreeSet::new();
            for lin in constraints {
                for &id in lin.coeffs.keys() {
                    var_ids.insert(id);
                }
            }
            let var_ids: Vec<LinVar> = var_ids.into_iter().collect();
            let mut fractional = None;
            for (idx, value) in values.iter().enumerate() {
                if !value.is_int() {
                    fractional = Some((idx, *value));
                    break;
                }
            }
            let Some((idx, value)) = fractional else {
                return IntResult::Feasible;
            };
            let var = var_ids[idx];
            let Some(floor) = value.floor() else {
                return IntResult::Unknown(UnknownCause::IntegerSolverOverflow);
            };
            let ceil = match floor.checked_add(1) {
                Some(v) => v,
                None => return IntResult::Unknown(UnknownCause::IntegerSolverOverflow),
            };
            // Branch x <= floor.
            let mut le_coeffs = BTreeMap::new();
            le_coeffs.insert(var, 1);
            let le = Lin {
                coeffs: le_coeffs,
                constant: -floor,
            };
            let mut le_constraints = constraints.to_vec();
            le_constraints.push(le);
            let le_result = integer_feasible_captured(&le_constraints, depth + 1, nodes, capture);
            if le_result == IntResult::Feasible {
                return IntResult::Feasible;
            }
            let mut ge_coeffs = BTreeMap::new();
            ge_coeffs.insert(var, -1);
            let ge = Lin {
                coeffs: ge_coeffs,
                constant: ceil,
            };
            let mut ge_constraints = constraints.to_vec();
            ge_constraints.push(ge);
            let ge_result = integer_feasible_captured(&ge_constraints, depth + 1, nodes, capture);
            combine_int_branches_with(constraints, var, floor, le_result, ge_result, capture)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report_for(source: &str) -> Report {
        let hir = crate::compile_to_hir(source, "prove_test.octo").expect("source compiles");
        prove(&hir)
    }

    fn clause<'a>(report: &'a Report, function: &str) -> &'a ClauseReport {
        report
            .clauses
            .iter()
            .find(|clause| clause.function == function)
            .unwrap_or_else(|| panic!("missing clause for `{function}`"))
    }

    fn literal_int_list(rows: &[Vec<i128>]) -> Sym {
        fn list(items: Vec<Option<Sym>>, len: i128) -> Sym {
            Sym::List(ListVal {
                len: Lin::constant(len),
                items: Some(items),
                elem_shape: None,
                writes: BTreeMap::new(),
                symbolic_writes: BTreeMap::new(),
                symbolic_havoc: false,
                symbolic_initial: BTreeMap::new(),
                symbolic_partitioned: false,
            })
        }
        if rows.len() == 1 {
            return list(
                rows[0]
                    .iter()
                    .map(|value| Some(Sym::Int(Lin::constant(*value))))
                    .collect(),
                rows[0].len() as i128,
            );
        }
        let outer: Vec<Option<Sym>> = rows
            .iter()
            .map(|row| {
                Some(list(
                    row.iter()
                        .map(|value| Some(Sym::Int(Lin::constant(*value))))
                        .collect(),
                    row.len() as i128,
                ))
            })
            .collect();
        list(outer, rows.len() as i128)
    }

    #[test]
    fn literal_selection_enforces_list_cap_and_total_node_budget() {
        let flat_ok = vec![vec![1i128; 128]];
        assert!(literal_selectable(&literal_int_list(&flat_ok)));
        let flat_over = vec![vec![1i128; 129]];
        assert!(!literal_selectable(&literal_int_list(&flat_over)));

        let nested_ok = vec![vec![1i128; 4]; 4];
        assert!(literal_selectable(&literal_int_list(&nested_ok)));
        // 4 rows * (1 list + 64 ints) + outer list = 261 nodes > 256 budget.
        let nested_budget = vec![vec![1i128; 64]; 4];
        assert!(!literal_selectable(&literal_int_list(&nested_budget)));
        // 3 rows * (1 list + 64 ints) + outer list = 196 nodes fits.
        let nested_fits = vec![vec![1i128; 64]; 3];
        assert!(literal_selectable(&literal_int_list(&nested_fits)));
    }

    #[test]
    fn literal_selection_models_vector_aggregate_leaves() {
        fn int(value: i128) -> Option<Sym> {
            Some(Sym::Int(Lin::constant(value)))
        }
        fn vector(values: &[i128]) -> Sym {
            Sym::Vector(VectorVal {
                items: values.iter().map(|value| int(*value)).collect(),
            })
        }
        fn list(items: Vec<Option<Sym>>) -> Sym {
            Sym::List(ListVal {
                len: Lin::constant(items.len() as i128),
                items: Some(items),
                elem_shape: None,
                writes: BTreeMap::new(),
                symbolic_writes: BTreeMap::new(),
                symbolic_havoc: false,
                symbolic_initial: BTreeMap::new(),
                symbolic_partitioned: false,
            })
        }

        assert!(literal_selectable(&list(vec![Some(vector(&[1, 2]))])));
        assert!(literal_selectable(&list(vec![
            Some(vector(&[1, 2])),
            Some(vector(&[3, 4])),
        ])));
        // Vectors count every lane against the same 256-node selection budget.
        assert!(literal_selectable(&list(vec![Some(vector(&vec![1; 253]))])));
        assert!(!literal_selectable(&list(vec![Some(vector(&vec![
            1;
            255
        ]))])));

        let two = literal_shape(&vector(&[1, 2])).expect("vector shape");
        let three = literal_shape(&vector(&[1, 2, 3])).expect("vector shape");
        assert!(merge_literal_shape_ragged(&mut two.clone(), &three).is_none());

        let left = vector(&[1, 2]);
        let right = vector(&[3, 4]);
        let mut fresh = Fresh::new(1);
        let merged = fresh
            .fresh_literal_union(&[&left, &right])
            .expect("vector union");
        let Sym::Vector(merged) = merged else {
            panic!("expected vector union");
        };
        assert_eq!(merged.items.len(), 2);
        let four = vector(&[1, 2, 3, 4]);
        assert!(fresh.fresh_literal_union(&[&left, &four]).is_none());
    }

    #[test]
    fn attributes_provenance_rules_and_unknown_causes() {
        let source = "def proved_fn(x: Int) -> Int:\n    ensures result == x\n    return x\n\ndef failed_fn() -> Bool:\n    ensures result == False\n    return True\n\ndef helper(x: Int) -> Int:\n    if x > 0:\n        return x\n    return 0 - x\n\ndef out_fn(x: Int) -> Int:\n    ensures result == x\n    return helper(x)\n\ndef opaque_fn(s: Str) -> Bool:\n    ensures result == True\n    return s == \"abc\"\n\ndef loop_fn(n: Int) -> Int:\n    requires n >= 0\n    ensures result >= 0\n    total = 0\n    i = 0\n    while i < n:\n        total = total + i\n        i = i + 1\n    return total\n\ndef main():\n    print(proved_fn(1))\n    print(failed_fn())\n    print(out_fn(2))\n    print(opaque_fn(\"abc\"))\n    print(loop_fn(3))\n";
        let report = report_for(source);
        let proved = clause(&report, "proved_fn");
        assert_eq!(proved.verdict, Verdict::Proved);
        assert_eq!(
            proved.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
        assert!(proved.provenance.unknown_causes.is_empty());

        let failed = clause(&report, "failed_fn");
        assert_eq!(failed.verdict, Verdict::Failed);
        assert_eq!(
            failed.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
        assert!(failed.provenance.unknown_causes.is_empty());

        let out = clause(&report, "out_fn");
        assert_eq!(out.verdict, Verdict::Failed);
        assert_eq!(out.provenance.rules, vec![ProofRule::LinearIntBoolSolver]);
        assert!(out.provenance.unknown_causes.is_empty());

        let opaque = clause(&report, "opaque_fn");
        assert_eq!(opaque.verdict, Verdict::Unknown);
        assert_eq!(
            opaque.provenance.rules,
            vec![ProofRule::OpaqueStringContent]
        );
        assert_eq!(
            opaque.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );

        let looped = clause(&report, "loop_fn");
        assert_eq!(looped.verdict, Verdict::Unknown);
        assert_eq!(looped.provenance.rules, vec![ProofRule::OutOfFragment]);
        assert_eq!(
            looped.provenance.unknown_causes,
            vec![UnknownCause::LoopInvariant]
        );

        assert_eq!(
            report.render(),
            "proved_fn: ensures `result == x`: proved\nfailed_fn: ensures `result == false`: failed\nout_fn: ensures `result == x`: failed\nopaque_fn: ensures `result == true`: unknown\nloop_fn: ensures `result >= 0`: unknown\nsummary: 1 proved, 2 failed, 2 unknown\n"
        );
    }

    #[test]
    fn budget_caps_report_deterministic_unknown_causes() {
        let mut state_source = String::from("def many(x: Int) -> Int:\n    ensures result == x\n");
        for _ in 0..7 {
            state_source.push_str("    if x > 0:\n        x = x\n");
        }
        state_source.push_str("    return x\n\ndef main():\n    print(many(1))\n");
        let state_report = report_for(&state_source);
        let many = clause(&state_report, "many");
        assert_eq!(many.verdict, Verdict::Unknown);
        assert_eq!(many.provenance.rules, vec![ProofRule::BudgetExhausted]);
        assert_eq!(
            many.provenance.unknown_causes,
            vec![UnknownCause::StateBudget]
        );

        let params = (0..25)
            .map(|index| format!("v{index}: Bool"))
            .collect::<Vec<_>>()
            .join(", ");
        let terms = (0..25)
            .map(|index| format!("(v{index} or not v{index})"))
            .collect::<Vec<_>>()
            .join(" and ");
        let args = (0..25).map(|_| "True").collect::<Vec<_>>().join(", ");
        let dpll_source = format!(
            "def big_limit({params}) -> Bool:\n    ensures result == False\n    return {terms}\n\ndef main():\n    print(big_limit({args}))\n"
        );
        let hir = crate::compile_to_hir(&dpll_source, "prove_test.octo").expect("source compiles");
        let first = prove(&hir);
        let second = prove(&hir);
        assert_eq!(first, second);
        assert_eq!(first.render(), second.render());
        let limit = clause(&first, "big_limit");
        assert_eq!(limit.verdict, Verdict::Unknown);
        assert_eq!(limit.provenance.rules, vec![ProofRule::BudgetExhausted]);
        assert_eq!(
            limit.provenance.unknown_causes,
            vec![UnknownCause::DpllBudget]
        );
    }

    #[test]
    fn solver_budget_causes_and_branch_combination() {
        let mut probe_nodes = 0usize;
        let infeasible = integer_feasible(&[Lin::constant(1)], 0, &mut probe_nodes);
        assert!(matches!(infeasible, IntResult::Infeasible(_)));
        let no_constraints: Vec<Lin> = Vec::new();
        assert_eq!(
            combine_int_branches(
                &no_constraints,
                0,
                0,
                IntResult::Unknown(UnknownCause::IntegerSolverLimit),
                infeasible.clone()
            ),
            IntResult::Unknown(UnknownCause::IntegerSolverLimit)
        );
        assert_eq!(
            combine_int_branches(
                &no_constraints,
                0,
                0,
                infeasible.clone(),
                IntResult::Unknown(UnknownCause::IntegerSolverOverflow)
            ),
            IntResult::Unknown(UnknownCause::IntegerSolverOverflow)
        );
        assert_eq!(
            combine_int_branches(
                &no_constraints,
                0,
                0,
                IntResult::Unknown(UnknownCause::IntegerSolverOverflow),
                IntResult::Unknown(UnknownCause::IntegerSolverLimit)
            ),
            IntResult::Unknown(UnknownCause::IntegerSolverLimit)
        );
        assert_eq!(
            combine_int_branches(
                &no_constraints,
                0,
                0,
                IntResult::Unknown(UnknownCause::IntegerSolverLimit),
                IntResult::Feasible
            ),
            IntResult::Feasible
        );
        assert_eq!(
            combine_int_branches(
                &no_constraints,
                0,
                0,
                infeasible.clone(),
                infeasible.clone()
            ),
            IntResult::Infeasible(IntWitness::Split {
                constraints: Vec::new(),
                var: 0,
                floor: 0,
                le: Box::new(match infeasible.clone() {
                    IntResult::Infeasible(witness) => witness,
                    _ => unreachable!(),
                }),
                ge: Box::new(match infeasible {
                    IntResult::Infeasible(witness) => witness,
                    _ => unreachable!(),
                }),
            })
        );

        let mut constraints = Vec::new();
        for index in 0..30i128 {
            let mut upper = BTreeMap::new();
            upper.insert(1u64, 1);
            upper.insert(2u64, 1000 * index + 1);
            constraints.push(Lin {
                coeffs: upper,
                constant: -index,
            });
            let mut lower = BTreeMap::new();
            lower.insert(1u64, -1);
            lower.insert(3u64, 1000 * index + 1);
            constraints.push(Lin {
                coeffs: lower,
                constant: -index,
            });
        }
        let mut nodes = 0usize;
        assert_eq!(
            integer_feasible(&constraints, 0, &mut nodes),
            IntResult::Unknown(UnknownCause::IntegerSolverOverflow)
        );

        let mut big = BF::Const(true);
        for index in 0..25u64 {
            let var = BF::Var(10_000 + index);
            big = bf_and(vec![big, bf_or(vec![var.clone(), bf_not(var)])]);
        }
        assert_eq!(sat_bf(&big), SatResult::Unknown(UnknownCause::DpllBudget));
        assert_eq!(sat_bf(&big), sat_bf(&big));

        let mut fresh = Fresh::new(0);
        for index in 0..MAX_STR_ORIGINS {
            assert!(fresh.register_origin(&StrOrigin::Atom(index as u64)));
        }
        assert!(!fresh.register_origin(&StrOrigin::Atom(99)));
        assert_eq!(
            fresh.unknown_causes(),
            vec![UnknownCause::StringOriginBudget]
        );
    }

    #[test]
    fn proved_obligations_mint_and_replay_zero_search_witnesses() {
        let x = Lin::var(1u64);
        let x_le_0 = bf_le(x.clone());
        let x_ge_1 = bf_le(x.neg().expect("neg").add_const(1).expect("add"));
        let x_ge_2 = bf_le(x.neg().expect("neg").add_const(2).expect("add"));
        let contradiction = BF::Le(Lin::constant(1));
        let witness = mint_witness(&contradiction).expect("linear witness");
        assert_eq!(replay_witness(&witness), Ok(()));

        let mut wrong_formula = witness.clone();
        wrong_formula.counterexample = x_le_0.clone();
        assert!(replay_witness(&wrong_formula).is_err());

        let mut bad_step = witness.clone();
        if let FormulaRefutation::Dnf { ref mut cubes, .. } = bad_step.refutation {
            let IntWitness::Linear(linear) = cubes.first_mut().expect("cube witness") else {
                panic!("expected linear cube witness");
            };
            let step = linear.steps.last_mut().expect("steps");
            step.row.rhs = Rat::zero();
        } else {
            panic!("expected DNF certificate");
        }
        assert_eq!(replay_witness(&bad_step), Err(WitnessError::BadStep));

        let mut nodes = 0usize;
        let combine_constraints = vec![x.clone(), x.neg().expect("neg").add_const(1).expect("add")];
        let mut combine_witness =
            match integer_feasible_captured(&combine_constraints, 0, &mut nodes, true) {
                IntResult::Infeasible(witness) => witness,
                other => panic!("expected combine infeasibility: {other:?}"),
            };
        let expected_combine = match &combine_witness {
            IntWitness::Linear(linear) => linear.constraints.clone(),
            _ => panic!("expected linear combine witness"),
        };
        if let IntWitness::Linear(ref mut linear) = combine_witness {
            let step = linear
                .steps
                .iter_mut()
                .find(|step| matches!(step.kind, LinearStepKind::Combine { .. }))
                .expect("combine step");
            if let LinearStepKind::Combine { left_scale, .. } = &mut step.kind {
                left_scale.num = -1;
            }
        }
        assert_eq!(
            replay_int_witness(&combine_witness, &expected_combine),
            Err(WitnessError::BadCombination)
        );

        let mut bad_conclusion = witness.clone();
        if let FormulaRefutation::Dnf { ref mut cubes, .. } = bad_conclusion.refutation {
            let IntWitness::Linear(linear) = cubes.first_mut().expect("cube witness") else {
                panic!("expected linear cube witness");
            };
            linear.conclusion = linear.steps.len();
        }
        assert_eq!(replay_witness(&bad_conclusion), Err(WitnessError::BadStep));

        let unit = bf_and(vec![BF::Var(7), bf_not(BF::Var(7))]);
        let unit_witness = mint_witness(&unit).expect("unit witness");
        assert_eq!(
            unit_witness.refutation,
            FormulaRefutation::UnitContradiction
        );
        assert_eq!(replay_witness(&unit_witness), Ok(()));
        let forged_unit = ProofWitness {
            counterexample: x_le_0.clone(),
            refutation: FormulaRefutation::UnitContradiction,
        };
        assert_eq!(
            replay_witness(&forged_unit),
            Err(WitnessError::FormulaMismatch)
        );

        let disjunction = bf_and(vec![
            x_le_0.clone(),
            bf_or(vec![x_ge_1.clone(), x_ge_2.clone()]),
        ]);
        let or_witness = mint_witness(&disjunction).expect("disjunction witness");
        assert_eq!(replay_witness(&or_witness), Ok(()));
        let mut broken_certificate = or_witness.clone();
        if let FormulaRefutation::Dnf {
            ref mut certificate,
            ..
        } = broken_certificate.refutation
        {
            if let DnfCertificate::And { parts, .. } = certificate
                && let Some(DnfCertificate::Or { parts: options }) = parts.last_mut()
            {
                options.pop();
            } else {
                panic!("expected DNF And/Or certificate");
            }
        } else {
            panic!("expected DNF certificate");
        }
        assert_eq!(
            replay_witness(&broken_certificate),
            Err(WitnessError::SplitMismatch)
        );

        let split_var = 99u64;
        let true_branch = bf_and(vec![disjunction.clone(), BF::Var(split_var)]);
        let false_branch = bf_and(vec![
            disjunction.clone(),
            BF::Not(Box::new(BF::Var(split_var))),
        ]);
        let split_witness = ProofWitness {
            counterexample: disjunction.clone(),
            refutation: FormulaRefutation::BoolSplit {
                var: split_var,
                when_true: Box::new(mint_witness(&true_branch).expect("true branch").refutation),
                when_false: Box::new(
                    mint_witness(&false_branch)
                        .expect("false branch")
                        .refutation,
                ),
            },
        };
        assert_eq!(replay_witness(&split_witness), Ok(()));
        let mut broken_split = split_witness.clone();
        if let FormulaRefutation::BoolSplit {
            ref mut when_false, ..
        } = broken_split.refutation
        {
            *when_false = Box::new(forged_unit.refutation.clone());
        }
        assert_eq!(
            replay_witness(&broken_split),
            Err(WitnessError::FormulaMismatch)
        );

        let parent_constraints = vec![Lin::constant(1)];
        let var = 3u64;
        let floor = 0i128;
        let mut le_constraints = parent_constraints.clone();
        le_constraints.push(Lin {
            coeffs: BTreeMap::from([(var, 1)]),
            constant: 0,
        });
        let mut ge_constraints = parent_constraints.clone();
        ge_constraints.push(Lin {
            coeffs: BTreeMap::from([(var, -1)]),
            constant: 1,
        });
        let mut nodes = 0usize;
        let le = match integer_feasible_captured(&le_constraints, 0, &mut nodes, true) {
            IntResult::Infeasible(witness) => witness,
            other => panic!("expected infeasible LE branch: {other:?}"),
        };
        let ge = match integer_feasible_captured(&ge_constraints, 0, &mut nodes, true) {
            IntResult::Infeasible(witness) => witness,
            other => panic!("expected infeasible GE branch: {other:?}"),
        };
        let split = IntWitness::Split {
            constraints: parent_constraints.clone(),
            var,
            floor,
            le: Box::new(le),
            ge: Box::new(ge),
        };
        assert_eq!(replay_int_witness(&split, &parent_constraints), Ok(()));
        let bad_split = IntWitness::Split {
            constraints: parent_constraints.clone(),
            var,
            floor: 1,
            le: match &split {
                IntWitness::Split { le, .. } => le.clone(),
                _ => unreachable!(),
            },
            ge: match &split {
                IntWitness::Split { ge, .. } => ge.clone(),
                _ => unreachable!(),
            },
        };
        assert_eq!(
            replay_int_witness(&bad_split, &parent_constraints),
            Err(WitnessError::BadConstraint)
        );
    }

    #[test]
    fn dnf_cube_subsumption_prunes_redundant_disjuncts() {
        let i = Lin::var(1u64);
        let le_zero = i.clone();
        let ge_zero = i.neg().expect("negatable");
        let stronger = Cube {
            bools: BTreeMap::new(),
            lins: vec![le_zero.clone(), ge_zero.clone()],
        };
        let weaker = Cube {
            bools: BTreeMap::new(),
            lins: vec![le_zero.clone()],
        };
        assert!(cube_subsumes(&weaker, &stronger));
        assert!(!cube_subsumes(&stronger, &weaker));
        let mut cubes = Vec::new();
        insert_cube(&mut cubes, stronger.clone());
        insert_cube(&mut cubes, weaker.clone());
        assert_eq!(cubes.len(), 1);
        assert!(cubes[0].bools.is_empty());
        assert_eq!(cubes[0].lins, vec![le_zero.clone()]);

        let nnf = Nnf::Or(vec![
            Nnf::Le(le_zero.clone()),
            Nnf::Le(ge_zero.clone()),
            Nnf::Le(le_zero.clone()),
            Nnf::And(vec![Nnf::Le(le_zero.clone()), Nnf::Le(ge_zero)]),
        ]);
        let cubes = dnf(&nnf, CUBE_CAP).expect("within cap");
        assert_eq!(cubes.len(), 2);
    }

    #[test]
    fn models_proportional_variable_divisors_and_refines_constant_paths() {
        let report = report_for(
            "def identity(x: Int) -> Int:\n    requires x != 0\n    ensures result == 1\n    return x / x\n\ndef scaled(x: Int, d: Int) -> Int:\n    requires d != 0\n    ensures result == 3\n    return (3 * d) / d\n\ndef refined(x: Int, d: Int) -> Int:\n    requires d == 2\n    ensures result == x / 2\n    return x / d\n\ndef branch(x: Int, d: Int) -> Int:\n    ensures result == x / 2\n    if d == 2:\n        return x / d\n    return x / 2\n\ndef unknown(x: Int, d: Int) -> Int:\n    ensures result == 0\n    return (d + 1) / d\n\ndef main():\n    return\n",
        );
        for function in ["identity", "scaled", "refined", "branch"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let unknown = clause(&report, "unknown");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_variable_divisor_sign_bounds() {
        let report = report_for(
            "def div_var_nonneg(x: Int, d: Int) -> Int:\n    requires x >= 0 and d > 0\n    ensures result >= 0\n    return x / d\n\ndef div_var_nonpos(x: Int, d: Int) -> Int:\n    requires x <= 0 and d > 0\n    ensures result <= 0\n    return x / d\n\ndef div_var_bound(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 10 and d > 0\n    ensures result <= 10\n    return x / d\n\ndef div_var_neg_divisor(x: Int, d: Int) -> Int:\n    requires x >= 0 and d < 0\n    ensures result <= 0\n    return x / d\n\ndef div_var_neg_both(x: Int, d: Int) -> Int:\n    requires x <= 0 and d < 0\n    ensures result >= 0\n    return x / d\n\ndef mod_var_nonneg(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 10 and d > 0\n    ensures result >= 0 and result <= 10 and result < d\n    return x % d\n\ndef mod_var_nonpos(x: Int, d: Int) -> Int:\n    requires x <= 0 and d > 0\n    ensures result <= 0\n    return x % d\n\ndef mod_var_neg_divisor(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 10 and d < 0\n    ensures result >= 0 and result <= 10 and result < 0 - d\n    return x % d\n\ndef mod_var_unknown_sign(x: Int, d: Int) -> Int:\n    requires x >= 0\n    ensures result >= 0\n    return x % d\n\ndef div_var_wrong(x: Int, d: Int) -> Int:\n    requires x >= 0 and d > 0\n    ensures result >= 1\n    return x / d\n\ndef main():\n    return\n",
        );
        for function in [
            "div_var_nonneg",
            "div_var_nonpos",
            "div_var_bound",
            "div_var_neg_divisor",
            "div_var_neg_both",
            "mod_var_nonneg",
            "mod_var_nonpos",
            "mod_var_neg_divisor",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "div_var_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "mod_var_unknown_sign");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_nonlinear_multiplication_sign_bounds() {
        let report = report_for(
            "def mul_nonneg(x: Int, y: Int) -> Int:\n    requires x >= 0 and y >= 0\n    ensures result >= 0\n    return x * y\n\ndef mul_nonpos_both(x: Int, y: Int) -> Int:\n    requires x <= 0 and y <= 0\n    ensures result >= 0\n    return x * y\n\ndef mul_mixed_nonneg_nonpos(x: Int, y: Int) -> Int:\n    requires x >= 0 and y <= 0\n    ensures result <= 0\n    return x * y\n\ndef mul_mixed_nonpos_nonneg(x: Int, y: Int) -> Int:\n    requires x <= 0 and y >= 0\n    ensures result <= 0\n    return x * y\n\ndef mul_zero_operand(x: Int, y: Int) -> Int:\n    requires x == 0\n    ensures result == 0\n    return x * y\n\ndef mul_square(x: Int) -> Int:\n    ensures result >= 0\n    return x * x\n\ndef mul_neg_square(x: Int) -> Int:\n    ensures result <= 0\n    return x * (0 - x)\n\ndef mul_magnitude(x: Int, y: Int) -> Int:\n    requires x >= 0 and y >= 1\n    ensures result >= x\n    return x * y\n\ndef mul_magnitude_neg(x: Int, y: Int) -> Int:\n    requires x <= 0 and y <= -1\n    ensures result >= 0 - x\n    return x * y\n\ndef mul_unknown(x: Int, y: Int) -> Int:\n    ensures result >= 0\n    return x * y\n\ndef mul_wrong(x: Int, y: Int) -> Int:\n    requires x >= 0 and y >= 0\n    ensures result >= 1\n    return x * y\n\ndef mul_commutes(x: Int, y: Int) -> Bool:\n    ensures result == True\n    return x * y == y * x\n\ndef mul_associates(x: Int, y: Int, z: Int) -> Bool:\n    ensures result == True\n    return (x * y) * z == x * (y * z)\n\ndef mul_scaled_commutes(x: Int, y: Int) -> Bool:\n    ensures result == True\n    return (2 * x) * y == x * (y * 2)\n\ndef mul_negation(x: Int, y: Int) -> Bool:\n    ensures result == True\n    return (0 - x) * y == 0 - (x * y)\n\ndef mul_unknown_equality(x: Int, y: Int, z: Int) -> Bool:\n    ensures result == True\n    return x * y == y * z\n\ndef main():\n    return\n",
        );
        for function in [
            "mul_nonneg",
            "mul_nonpos_both",
            "mul_mixed_nonneg_nonpos",
            "mul_mixed_nonpos_nonneg",
            "mul_zero_operand",
            "mul_square",
            "mul_neg_square",
            "mul_magnitude",
            "mul_magnitude_neg",
            "mul_commutes",
            "mul_associates",
            "mul_scaled_commutes",
            "mul_negation",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "mul_wrong").verdict, Verdict::Failed);
        for function in ["mul_unknown", "mul_unknown_equality"] {
            let unknown = clause(&report, function);
            assert_eq!(
                unknown.verdict,
                Verdict::Unknown,
                "{function} should be unknown"
            );
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn models_variable_divisor_quotient_remainder_relation() {
        let report = report_for(
            "def divmod_nonneg_pos(x: Int, d: Int) -> Bool:\n    requires x >= 0 and d > 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef divmod_nonpos_pos(x: Int, d: Int) -> Bool:\n    requires x <= 0 and d > 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef divmod_nonneg_neg(x: Int, d: Int) -> Bool:\n    requires x >= 0 and d < 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef divmod_nonpos_neg(x: Int, d: Int) -> Bool:\n    requires x <= 0 and d < 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef divmod_commuted(x: Int, d: Int) -> Bool:\n    requires x >= 0 and d > 0\n    ensures result == True\n    return d * (x / d) + x % d == x\n\ndef divmod_bindings(x: Int, d: Int) -> Bool:\n    requires x >= 0 and d > 0\n    ensures result == True\n    q = x / d\n    r = x % d\n    return q * d + r == x\n\ndef divmod_unknown_divisor(x: Int, d: Int) -> Bool:\n    requires x >= 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef divmod_missing_remainder(x: Int, d: Int) -> Bool:\n    requires x >= 0 and d > 0\n    ensures result == False\n    return (x / d) * d == x\n\ndef main():\n    return\n",
        );
        for function in [
            "divmod_nonneg_pos",
            "divmod_nonpos_pos",
            "divmod_nonneg_neg",
            "divmod_nonpos_neg",
            "divmod_commuted",
            "divmod_bindings",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "divmod_missing_remainder").verdict,
            Verdict::Failed
        );
        let unknown = clause(&report, "divmod_unknown_divisor");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_variable_divisor_relation_for_unknown_dividend_sign() {
        let report = report_for(
            "def identity_pos_div(x: Int, d: Int) -> Bool:\n    requires d > 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef identity_neg_div(x: Int, d: Int) -> Bool:\n    requires d < 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef identity_bind(x: Int, d: Int) -> Bool:\n    requires d > 0\n    ensures result == True\n    q = x / d\n    r = x % d\n    return q * d + r == x\n\ndef sign_conditional_pos(x: Int, d: Int) -> Bool:\n    requires d > 0\n    ensures result == True\n    q = x / d\n    if x >= 0:\n        return q >= 0 and q <= x\n    return q <= 0 and q >= x\n\ndef sign_conditional_neg(x: Int, d: Int) -> Bool:\n    requires d < 0\n    ensures result == True\n    q = x / d\n    if x >= 0:\n        return q <= 0 and q >= 0 - x\n    return q >= 0 and q <= 0 - x\n\ndef missing_remainder_unknown(x: Int, d: Int) -> Bool:\n    requires d > 0\n    ensures result == False\n    return (x / d) * d == x\n\ndef main():\n    return\n",
        );
        for function in [
            "identity_pos_div",
            "identity_neg_div",
            "identity_bind",
            "sign_conditional_pos",
            "sign_conditional_neg",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let unknown = clause(&report, "missing_remainder_unknown");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_conditional_remainder_bounds_for_unknown_dividend_sign() {
        let report = report_for(
            "def mod_sign_pos_div(x: Int, d: Int) -> Bool:\n    requires d > 0\n    ensures result == True\n    r = x % d\n    if x >= 0:\n        return r >= 0\n    return r <= 0\n\ndef mod_sign_pos_div_upper(x: Int, d: Int) -> Bool:\n    requires d > 0\n    ensures result == True\n    r = x % d\n    return r < d and r > 0 - d\n\ndef mod_sign_neg_div(x: Int, d: Int) -> Bool:\n    requires d < 0\n    ensures result == True\n    r = x % d\n    if x >= 0:\n        return r >= 0\n    return r <= 0\n\ndef mod_abs_bound(x: Int, d: Int) -> Bool:\n    requires d > 0\n    ensures result == True\n    r = x % d\n    if x >= 0:\n        return r <= x\n    return r >= x\n\ndef mod_unknown_sign_unguarded(x: Int, d: Int) -> Int:\n    requires d > 0\n    ensures result >= 0\n    return x % d\n\ndef main():\n    return\n",
        );
        for function in [
            "mod_sign_pos_div",
            "mod_sign_pos_div_upper",
            "mod_sign_neg_div",
            "mod_abs_bound",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let unknown = clause(&report, "mod_unknown_sign_unguarded");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_symbolic_index_reads_on_literal_lists() {
        let report = report_for(
            "def lit_int_inrange(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 10 and result <= 20\n    xs = [10, 20]\n    return xs[i]\n\ndef lit_int_same(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [10, 20]\n    return xs[i] == xs[i]\n\ndef lit_bool_true(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [True, True]\n    return xs[i]\n\ndef lit_bool_cond(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [True, False]\n    return xs[i] == (i == 0)\n\ndef from_params(a: Int, b: Int, i: Int) -> Int:\n    requires i >= 0 and i < 2 and a >= 0 and b >= 0\n    ensures result >= 0\n    xs = [a, b]\n    return xs[i]\n\ndef lit_int_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [10, 20]\n    return xs[i]\n\ndef str_elem(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [\"a\", \"b\"]\n    return xs[i] == \"a\"\n\ndef main():\n    return\n",
        );
        for function in [
            "lit_int_inrange",
            "lit_int_same",
            "lit_bool_true",
            "lit_bool_cond",
            "from_params",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "lit_int_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "str_elem");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_symbolic_index_reads_on_structural_literal_lists() {
        let report = report_for(
            "struct Point:\n    x: Int\n    y: Int\n\nstruct Named:\n    text: Str\n\ndef lit_struct_field(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1 and result <= 4\n    xs = [Point(1, 2), Point(3, 4)]\n    return xs[i].x\n\ndef lit_struct_sum_range(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 3 and result <= 7\n    xs = [Point(1, 2), Point(3, 4)]\n    return xs[i].x + xs[i].y\n\ndef lit_tuple(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1 and result <= 3\n    xs = [(1, 2), (3, 4)]\n    return xs[i].0\n\ndef lit_nested_tuple(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 2 and result <= 6\n    xs = [(1, (2, 3)), (4, (5, 6))]\n    return xs[i].1.0\n\ndef lit_struct_same(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [Point(1, 2), Point(3, 4)]\n    p = xs[i]\n    return p.x == xs[i].x\n\ndef lit_struct_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 3\n    xs = [Point(1, 2), Point(3, 4)]\n    return xs[i].x + xs[i].y\n\ndef lit_named_len(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [Named(\"a\"), Named(\"b\")]\n    return len(xs[i].text) == 1\n\ndef lit_named_mixed_eq(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [Named(\"a\"), Named(\"b\")]\n    return xs[i].text == \"a\"\n\ndef main():\n    return\n",
        );
        for function in [
            "lit_struct_field",
            "lit_struct_sum_range",
            "lit_tuple",
            "lit_nested_tuple",
            "lit_struct_same",
            "lit_named_len",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "lit_struct_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "lit_named_mixed_eq");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_symbolic_index_reads_on_enum_literal_lists() {
        let report = report_for(
            "enum Wrap:\n    Has(Int)\n    Empty\n\ndef lit_option_same(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 1\n    xs = [Some(1), Some(1)]\n    match xs[i]:\n        case Some(v):\n            return v\n        case None:\n            return 0\n\ndef lit_option_mixed(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 0 and result <= 2\n    xs = [Some(2), None]\n    match xs[i]:\n        case Some(v):\n            return v\n        case None:\n            return 0\n\ndef lit_wrap_mixed(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 10 and result <= 20\n    xs = [Wrap.Has(10), Wrap.Has(20)]\n    match xs[i]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 10\n\ndef lit_nested_option(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 7\n    xs = [Some(Some(7)), Some(Some(7))]\n    match xs[i]:\n        case Some(inner):\n            match inner:\n                case Some(v):\n                    return v\n                case None:\n                    return 0\n        case None:\n            return 0\n\ndef lit_wrap_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1\n    xs = [Wrap.Has(2), Wrap.Empty]\n    match xs[i]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef lit_option_str_len(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [Some(\"a\"), None]\n    match xs[i].clone():\n        case Some(s):\n            return len(s) == 1\n        case None:\n            return True\n\ndef lit_option_str_mixed(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [Some(\"a\"), Some(\"b\")]\n    match xs[i].clone():\n        case Some(s):\n            return s == \"a\"\n        case None:\n            return True\n\ndef main():\n    return\n",
        );
        for function in [
            "lit_option_same",
            "lit_option_mixed",
            "lit_wrap_mixed",
            "lit_nested_option",
            "lit_option_str_len",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "lit_wrap_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "lit_option_str_mixed");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_symbolic_index_reads_on_string_literal_lists() {
        let report = report_for(
            "def lit_str_same(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [\"ab\", \"ab\"]\n    return xs[i] == \"ab\"\n\ndef lit_str_concat(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [\"ab\", \"ab\"]\n    return xs[i] + \"c\" == \"abc\"\n\ndef lit_str_len_range(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1 and result <= 2\n    xs = [\"a\", \"bb\"]\n    return len(xs[i])\n\ndef lit_str_branch(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [\"a\", \"b\"]\n    if i == 0:\n        return xs[i] == \"a\"\n    return xs[i] == \"b\"\n\ndef lit_str_param(a: Str, b: Str, i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [a.clone(), b.clone()]\n    if i == 0:\n        return xs[i] == a\n    return xs[i] == b\n\ndef lit_str_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 3\n    xs = [\"aa\", \"aa\"]\n    return len(xs[i])\n\ndef lit_str_mixed_eq(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [\"a\", \"b\"]\n    return xs[i] == \"a\"\n\ndef main():\n    return\n",
        );
        for function in [
            "lit_str_same",
            "lit_str_concat",
            "lit_str_len_range",
            "lit_str_branch",
            "lit_str_param",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "lit_str_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "lit_str_mixed_eq");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_symbolic_index_reads_on_nested_literal_lists() {
        let report = report_for(
            "enum Wrap:\n    Has(Int)\n    Empty\n\nstruct Bag:\n    items: List[Int]\n\ndef nested_const(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1 and result <= 4\n    xs = [[1, 2], [3, 4]]\n    return xs[i][0]\n\ndef nested_symbolic(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result >= 1 and result <= 4\n    xs = [[1, 2], [3, 4]]\n    return xs[i][j]\n\ndef nested_same(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [[1, 2], [3, 4]]\n    return xs[i][0] == xs[i][0]\n\ndef nested_bool_cond(i: Int, j: Int) -> Bool:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == True\n    xs = [[True, False], [False, True]]\n    return xs[i][j] == (i == j)\n\ndef nested_len(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 2\n    xs = [[1, 2], [3, 4]]\n    return len(xs[i])\n\ndef nested_str_len(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 1\n    xs = [[\"a\", \"b\"], [\"c\", \"d\"]]\n    return len(xs[i][j])\n\ndef nested_struct(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result >= 1 and result <= 4\n    xs = [[(1, 2), (2, 3)], [(3, 4), (4, 1)]]\n    return xs[i][j].0\n\ndef nested_bag(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result >= 1 and result <= 4\n    xs = [Bag([1, 2]), Bag([3, 4])]\n    return xs[i].items[j]\n\ndef nested_depth3(i: Int, j: Int, k: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2 and k >= 0 and k < 2\n    ensures result >= 1 and result <= 8\n    xs = [[[1, 2], [3, 4]], [[5, 6], [7, 8]]]\n    return xs[i][j][k]\n\ndef nested_enum(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result >= 0 and result <= 3\n    xs = [[Wrap.Has(1), Wrap.Empty], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef nested_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 2\n    xs = [[1, 2], [3, 4]]\n    return xs[i][0]\n\ndef nested_ragged(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1 and result <= 4\n    xs = [[1], [2, 3]]\n    return len(xs[i])\n\ndef main():\n    return\n",
        );
        for function in [
            "nested_const",
            "nested_symbolic",
            "nested_same",
            "nested_bool_cond",
            "nested_len",
            "nested_str_len",
            "nested_struct",
            "nested_bag",
            "nested_depth3",
            "nested_enum",
            "nested_ragged",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "nested_wrong").verdict, Verdict::Failed);
    }

    #[test]
    fn models_ragged_nested_literal_symbolic_reads() {
        let report = report_for(
            "enum Wrap:\n    Has(Int)\n    Empty\n\ndef ragged_len(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1 and result <= 3\n    xs = [[1], [2, 3]]\n    return len(xs[i])\n\ndef ragged_const(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result >= 1 and result <= 3\n    xs = [[1], [2, 3]]\n    return xs[i][0]\n\ndef ragged_symbolic(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result >= 1 and result <= 3\n    xs = [[1], [2, 3]]\n    return xs[i][j]\n\ndef ragged_second(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 3\n    xs = [[1], [2, 3]]\n    return xs[i][1]\n\ndef ragged_enum(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 0 or result == 1 or result == 3\n    xs = [[Wrap.Has(1)], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef ragged_depth(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result >= 1 and result <= 3\n    xs = [[[1]], [[2, 3]]]\n    return xs[i][0][j]\n\ndef ragged_write(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 9\n    xs = [[1], [2, 3]]\n    xs[i][0] = 9\n    return xs[i][0]\n\ndef ragged_wrong(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 2\n    xs = [[1], [2, 3]]\n    return xs[i][j]\n\ndef ragged_enum_wrong(i: Int, j: Int) -> Int:\n    requires i == 0 and j == 0\n    ensures result == 3\n    xs = [[Wrap.Has(1)], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef ragged_oob_write(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 9\n    xs = [[1], [2, 3]]\n    xs[i][1] = 9\n    return xs[i][1]\n\ndef main():\n    return\n",
        );
        for function in [
            "ragged_len",
            "ragged_const",
            "ragged_symbolic",
            "ragged_second",
            "ragged_enum",
            "ragged_depth",
            "ragged_write",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["ragged_wrong", "ragged_enum_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
        let oob = clause(&report, "ragged_oob_write");
        assert_eq!(oob.verdict, Verdict::Unknown);
        assert_eq!(
            oob.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_symbolic_index_writes_into_literal_lists() {
        let report = report_for(
            "struct Point:\n    x: Int\n\ndef write_read(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [1, 2]\n    xs[i] = 5\n    return xs[i]\n\ndef write_param(x: Int, i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == x\n    xs = [1, 2]\n    xs[i] = x\n    return xs[i]\n\ndef write_two_same(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 6\n    xs = [1, 2]\n    xs[i] = 5\n    xs[i] = 6\n    return xs[i]\n\ndef write_two_distinct(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2 and i != j\n    ensures result == 5\n    xs = [1, 2]\n    xs[i] = 5\n    xs[j] = 6\n    return xs[i]\n\ndef write_constant_same(i: Int) -> Int:\n    requires i == 0\n    ensures result == 5\n    xs = [1, 2]\n    xs[i] = 5\n    return xs[0]\n\ndef write_other_slot(i: Int) -> Int:\n    requires i == 1\n    ensures result == 1\n    xs = [1, 2]\n    xs[i] = 5\n    return xs[0]\n\ndef write_bool(i: Int) -> Bool:\n    requires i >= 0 and i < 2\n    ensures result == True\n    xs = [True, False]\n    xs[i] = True\n    return xs[i]\n\ndef write_str(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 1\n    xs = [\"a\", \"bb\"]\n    xs[i] = \"c\"\n    return len(xs[i])\n\ndef write_struct(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 9\n    xs = [Point(1), Point(2)]\n    xs[i] = Point(9)\n    return xs[i].x\n\ndef write_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [1, 2]\n    xs[i] = 5\n    return xs[0]\n\ndef nested_write(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [[1], [2]]\n    xs[i][0] = 5\n    return xs[i][0]\n\ndef main():\n    return\n",
        );
        for function in [
            "write_read",
            "write_param",
            "write_two_same",
            "write_two_distinct",
            "write_constant_same",
            "write_other_slot",
            "write_bool",
            "write_str",
            "write_struct",
            "nested_write",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "write_wrong").verdict, Verdict::Failed);
    }

    #[test]
    fn models_nested_symbolic_index_writes_into_literal_lists() {
        let report = report_for(
            "struct Bag:\n    items: List[Int]\n\ndef nested_write(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [[1], [2]]\n    xs[i][0] = 5\n    return xs[i][0]\n\ndef nested_write_symbolic(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 5\n    xs = [[1, 2], [3, 4]]\n    xs[i][j] = 5\n    return xs[i][j]\n\ndef nested_write_constant(i: Int, j: Int) -> Int:\n    requires i == 0 and j == 1\n    ensures result == 5\n    xs = [[1, 2], [3, 4]]\n    xs[i][j] = 5\n    return xs[0][1]\n\ndef nested_write_read_other(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 1\n    xs = [[1, 2], [3, 4]]\n    xs[i][1] = 9\n    return xs[0][0]\n\ndef nested_write_struct(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [Bag([1, 2]), Bag([3, 4])]\n    xs[i].items[1] = 5\n    return xs[i].items[1]\n\ndef nested_write_two_const(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 7\n    xs = [[1, 2], [3, 4]]\n    xs[i][0] = 5\n    xs[i][0] = 7\n    return xs[i][0]\n\ndef nested_write_two(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 7\n    xs = [[1, 2], [3, 4]]\n    xs[i][j] = 5\n    xs[i][j] = 7\n    return xs[i][j]\n\ndef nested_write_three(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 9\n    xs = [[1, 2], [3, 4]]\n    xs[i][j] = 5\n    xs[i][j] = 7\n    xs[i][j] = 9\n    return xs[i][j]\n\ndef nested_write_two_wrong(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 5\n    xs = [[1, 2], [3, 4]]\n    xs[i][j] = 5\n    xs[i][j] = 7\n    return xs[i][j]\n\ndef nested_write_distinct_inner(i: Int, j: Int, k: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2 and k >= 0 and k < 2 and j != k\n    ensures result == 5\n    xs = [[1, 2], [3, 4]]\n    xs[i][j] = 5\n    xs[i][k] = 7\n    return xs[i][j]\n\ndef nested_write_may_alias_inner(i: Int, j: Int, k: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2 and k >= 0 and k < 2\n    ensures result == 5\n    xs = [[1, 2], [3, 4]]\n    xs[i][j] = 5\n    xs[i][k] = 7\n    return xs[i][j]\n\ndef nested_write_depth3(i: Int, j: Int, k: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2 and k >= 0 and k < 2\n    ensures result == 7\n    xs = [[[1, 2], [3, 4]], [[5, 6], [7, 8]]]\n    xs[i][j][k] = 7\n    return xs[i][j][k]\n\ndef nested_write_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [[1, 2], [3, 4]]\n    xs[i][0] = 5\n    return xs[1][0]\n\ndef nested_write_shape_change(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 4\n    xs = [[[1]], [[2]]]\n    xs[i][0] = [3, 4]\n    return xs[i][0][1]\n\ndef nested_write_shape_change_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [[[1]], [[2]]]\n    xs[i][0] = [3, 4]\n    return xs[i][0][1]\n\ndef nested_write_shape_shorter(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [[[1, 2]], [[3, 4]]]\n    xs[i][0] = [5]\n    return xs[i][0][0]\n\ndef nested_write_shape_outer(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 4\n    xs = [[1], [2]]\n    xs[i] = [3, 4]\n    return xs[i][1]\n\ndef nested_write_shape_struct(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 4\n    xs = [Bag([1]), Bag([2])]\n    xs[i] = Bag([3, 4])\n    return xs[i].items[1]\n\ndef main():\n    return\n",
        );
        for function in [
            "nested_write",
            "nested_write_symbolic",
            "nested_write_constant",
            "nested_write_read_other",
            "nested_write_struct",
            "nested_write_two_const",
            "nested_write_two",
            "nested_write_three",
            "nested_write_distinct_inner",
            "nested_write_depth3",
            "nested_write_shape_change",
            "nested_write_shape_shorter",
            "nested_write_shape_outer",
            "nested_write_shape_struct",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in [
            "nested_write_two_wrong",
            "nested_write_may_alias_inner",
            "nested_write_wrong",
            "nested_write_shape_change_wrong",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should have a counterexample"
            );
        }
    }

    #[test]
    fn models_small_dividend_divmod_identities() {
        let report = report_for(
            "def mod_small_var_pos(x: Int, d: Int) -> Int:\n    requires x >= 0 and d > 0 and x < d\n    ensures result == x\n    return x % d\n\ndef div_small_var_pos(x: Int, d: Int) -> Int:\n    requires x >= 0 and d > 0 and x < d\n    ensures result == 0\n    return x / d\n\ndef mod_small_var_neg_dividend(x: Int, d: Int) -> Int:\n    requires x <= 0 and d > 0 and 0 - x < d\n    ensures result == x\n    return x % d\n\ndef div_small_var_neg_dividend(x: Int, d: Int) -> Int:\n    requires x <= 0 and d > 0 and 0 - x < d\n    ensures result == 0\n    return x / d\n\ndef mod_small_var_neg_divisor(x: Int, d: Int) -> Int:\n    requires x >= 0 and d < 0 and x < 0 - d\n    ensures result == x\n    return x % d\n\ndef div_small_var_neg_divisor(x: Int, d: Int) -> Int:\n    requires x >= 0 and d < 0 and x < 0 - d\n    ensures result == 0\n    return x / d\n\ndef mod_small_var_both_neg(x: Int, d: Int) -> Int:\n    requires x <= 0 and d < 0 and x > d\n    ensures result == x\n    return x % d\n\ndef div_small_var_both_neg(x: Int, d: Int) -> Int:\n    requires x <= 0 and d < 0 and x > d\n    ensures result == 0\n    return x / d\n\ndef small_wrong(x: Int, d: Int) -> Int:\n    requires x >= 0 and d > 0 and x < d\n    ensures result == 1\n    return x % d\n\ndef main():\n    return\n",
        );
        for function in [
            "mod_small_var_pos",
            "div_small_var_pos",
            "mod_small_var_neg_dividend",
            "div_small_var_neg_dividend",
            "mod_small_var_neg_divisor",
            "div_small_var_neg_divisor",
            "mod_small_var_both_neg",
            "div_small_var_both_neg",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "small_wrong").verdict, Verdict::Failed);
    }

    #[test]
    fn models_nonzero_divisor_remainder_bounds() {
        let report = report_for(
            "def mod_nonzero_nonneg(x: Int, d: Int) -> Int:\n    requires x >= 0 and d != 0\n    ensures result >= 0 and result <= x\n    return x % d\n\ndef mod_nonzero_nonpos(x: Int, d: Int) -> Int:\n    requires x <= 0 and d != 0\n    ensures result <= 0 and result >= x\n    return x % d\n\ndef mod_nonzero_zero(x: Int, d: Int) -> Int:\n    requires x == 0 and d != 0\n    ensures result == 0\n    return x % d\n\ndef div_nonzero_unknown_sign(x: Int, d: Int) -> Int:\n    requires x >= 0 and d != 0\n    ensures result >= 0\n    return x / d\n\ndef mod_unknown_divisor_nonzero(x: Int, d: Int) -> Int:\n    requires x >= 0\n    ensures result >= 0\n    return x % d\n\ndef mod_nonzero_wrong(x: Int, d: Int) -> Int:\n    requires x >= 0 and d != 0\n    ensures result >= 1\n    return x % d\n\ndef main():\n    return\n",
        );
        for function in [
            "mod_nonzero_nonneg",
            "mod_nonzero_nonpos",
            "mod_nonzero_zero",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in [
            "mod_nonzero_wrong",
            "div_nonzero_unknown_sign",
            "mod_unknown_divisor_nonzero",
        ] {
            let unknown = clause(&report, function);
            assert_eq!(
                unknown.verdict,
                Verdict::Unknown,
                "{function} should be a conservative unknown"
            );
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
        let unknown = clause(&report, "mod_unknown_divisor_nonzero");
        assert_eq!(
            unknown.verdict,
            Verdict::Unknown,
            "zero divisor stays unknown"
        );
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_unknown_sign_divisor_quotient_bounds() {
        let report = report_for(
            "import prelude\n\ndef q_mag_nonneg(x: Int, d: Int) -> Int:\n    requires x >= 0 and d != 0\n    ensures result >= 0 - x and result <= x\n    return x / d\n\ndef q_mag_nonpos(x: Int, d: Int) -> Int:\n    requires x <= 0 and d != 0\n    ensures result >= x and result <= 0 - x\n    return x / d\n\ndef q_mag_small(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 5 and d != 0\n    ensures result >= 0 - 5 and result <= 5\n    return x / d\n\ndef q_mag_unknown_dividend(x: Int, d: Int) -> Int:\n    requires d != 0\n    ensures x >= 0 and result >= 0 - x and result <= x or x <= 0 and result >= x and result <= 0 - x\n    return x / d\n\ndef q_mag_wrong_sign(x: Int, d: Int) -> Int:\n    requires x >= 0 and d != 0\n    ensures result >= 0\n    return x / d\n\ndef q_mag_wrong_upper(x: Int, d: Int) -> Int:\n    requires x >= 0 and d != 0\n    ensures result <= x - 1\n    return x / d\n\ndef main():\n    return\n",
        );
        for function in [
            "q_mag_nonneg",
            "q_mag_nonpos",
            "q_mag_small",
            "q_mag_unknown_dividend",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["q_mag_wrong_sign", "q_mag_wrong_upper"] {
            let unknown = clause(&report, function);
            assert_eq!(
                unknown.verdict,
                Verdict::Unknown,
                "{function} should be conservatively unknown"
            );
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn models_unknown_sign_divisor_identity_and_remainder() {
        let report = report_for(
            "def identity_all_dividend(x: Int, d: Int) -> Bool:\n    requires d != 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef identity_nonneg(x: Int, d: Int) -> Bool:\n    requires x >= 0 and d != 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef identity_nonpos(x: Int, d: Int) -> Bool:\n    requires x <= 0 and d != 0\n    ensures result == True\n    return (x / d) * d + x % d == x\n\ndef identity_bind(x: Int, d: Int) -> Bool:\n    requires d != 0\n    ensures result == True\n    q = x / d\n    r = x % d\n    return q * d + r == x\n\ndef identity_commuted(x: Int, d: Int) -> Bool:\n    requires d != 0\n    ensures result == True\n    return d * (x / d) + x % d == x\n\ndef remainder_sign_branch(x: Int, d: Int) -> Bool:\n    requires d != 0\n    ensures result == True\n    r = x % d\n    if x >= 0:\n        return r >= 0 and r <= x\n    return r <= 0 and r >= x\n\ndef remainder_abs_branch(x: Int, d: Int) -> Bool:\n    requires d != 0\n    ensures result == True\n    r = x % d\n    if d > 0:\n        return r < d and r > 0 - d\n    return r > d and r < 0 - d\n\ndef wrong_missing_remainder(x: Int, d: Int) -> Bool:\n    requires d != 0\n    ensures result == False\n    return (x / d) * d == x\n\ndef wrong_quotient_claim(x: Int, d: Int) -> Int:\n    requires x == 5 and d != 0\n    ensures result != 5\n    return x / d\n\ndef wrong_remainder_sign(x: Int, d: Int) -> Int:\n    requires d != 0\n    ensures result >= 0\n    return x % d\n\ndef main():\n    return\n",
        );
        for function in [
            "identity_all_dividend",
            "identity_nonneg",
            "identity_nonpos",
            "identity_bind",
            "identity_commuted",
            "remainder_sign_branch",
            "remainder_abs_branch",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in [
            "wrong_missing_remainder",
            "wrong_quotient_claim",
            "wrong_remainder_sign",
        ] {
            let unknown = clause(&report, function);
            assert_eq!(
                unknown.verdict,
                Verdict::Unknown,
                "{function} should be conservatively unknown"
            );
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn models_zero_dividend_divmod_identities() {
        let report = report_for(
            "def div_zero_dividend(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 0 and d != 0\n    ensures result == 0\n    return x / d\n\ndef mod_zero_dividend(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 0 and d != 0\n    ensures result == 0\n    return x % d\n\ndef div_zero_dividend_known_sign(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 0 and d > 0\n    ensures result == 0\n    return x / d\n\ndef div_zero_dividend_unknown(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 0\n    ensures result == 0\n    return x / d\n\ndef div_zero_dividend_wrong(x: Int, d: Int) -> Int:\n    requires x >= 0 and x <= 0 and d != 0\n    ensures result == 1\n    return x / d\n\ndef main():\n    return\n",
        );
        for function in [
            "div_zero_dividend",
            "mod_zero_dividend",
            "div_zero_dividend_known_sign",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "div_zero_dividend_wrong").verdict,
            Verdict::Failed
        );
        let unknown = clause(&report, "div_zero_dividend_unknown");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_symbolic_list_indices_with_tainted_counterexample_fallback() {
        let report = report_for(
            "def alias(xs: List[Int], i: Int) -> Bool:\n    ensures xs[i] == xs[i]\n    return True\n\ndef bounds(xs: List[Int], i: Int) -> Bool:\n    ensures len(xs) >= 1\n    x = xs[i]\n    return True\n\ndef arbitrary(xs: List[Int], i: Int) -> Int:\n    ensures result >= 0\n    return xs[i]\n\ndef distinct(xs: List[Int], i: Int, j: Int) -> Bool:\n    ensures xs[i] == xs[j]\n    return True\n\ndef main():\n    return\n",
        );
        for function in ["alias", "bounds"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["arbitrary", "distinct"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should be unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn models_symbolic_list_writes_conservatively() {
        let report = report_for(
            "def store(xs: List[Int], i: Int) -> Int:\n    ensures result == 5\n    xs[i] = 5\n    return xs[i]\n\ndef two_keys(xs: List[Int], i: Int, j: Int) -> Int:\n    ensures result == 5\n    xs[i] = 5\n    xs[j] = 6\n    return xs[i]\n\ndef wrong(xs: List[Int], i: Int) -> Int:\n    ensures result == 6\n    xs[i] = 5\n    return xs[i]\n\ndef main():\n    return\n",
        );
        assert_eq!(clause(&report, "store").verdict, Verdict::Proved);
        assert_eq!(clause(&report, "wrong").verdict, Verdict::Failed);
        assert_eq!(
            clause(&report, "two_keys").verdict,
            Verdict::Failed,
            "the possible alias makes the stale read genuinely fail (D398)"
        );
    }

    #[test]
    fn models_fresh_nested_list_writes() {
        let report = report_for(
            "def nested_write(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    ensures result == 5\n    xs[i][0] = 5\n    return xs[i][0]\n\ndef second_write(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    ensures result == 9\n    xs[i][0] = 5\n    xs[i][0] = 9\n    return xs[i][0]\n\ndef overwrite_list(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    ensures result == 9\n    xs[i][0] = 5\n    xs[i] = [9, 8]\n    return xs[i][0]\n\ndef unwritten_index(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    ensures result == 5\n    xs[i][0] = 5\n    return xs[i][1]\n\ndef other_key(xs: List[List[Int]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 1\n    ensures result == 5\n    xs[i][0] = 5\n    return xs[j][0]\n\ndef wrong_value(xs: List[List[Int]]) -> Int:\n    ensures result == 6\n    xs[0][0] = 5\n    return xs[0][0]\n\ndef main():\n    return\n",
        );
        for function in ["nested_write", "second_write", "overwrite_list"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "wrong_value").verdict, Verdict::Failed);
        for function in ["unwritten_index", "other_key"] {
            let unknown = clause(&report, function);
            assert_eq!(unknown.verdict, Verdict::Unknown);
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment],
                "{function} should stay out of fragment"
            );
        }
    }

    #[test]
    fn models_deeper_fresh_nested_list_writes() {
        let report = report_for(
            "def deeper_write(xs: List[List[List[Int]]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    requires len(xs[i][0]) >= 1\n    ensures result == 5\n    xs[i][0][1] = 5\n    return xs[i][0][1]\n\ndef deeper_two_writes(xs: List[List[List[Int]]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    requires len(xs[i][0]) >= 2\n    ensures result == 12\n    xs[i][0][0] = 5\n    xs[i][0][1] = 7\n    return xs[i][0][0] + xs[i][0][1]\n\ndef deeper_unwritten(xs: List[List[List[Int]]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    requires len(xs[i][0]) >= 1\n    ensures result == 5\n    xs[i][0][1] = 5\n    return xs[i][0][0]\n\ndef deeper_wrong_constant(xs: List[List[List[Int]]]) -> Int:\n    ensures result == 6\n    xs[0][0][0] = 5\n    return xs[0][0][0]\n\ndef deeper_wrong_symbolic(xs: List[List[List[Int]]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    requires len(xs[i][0]) >= 1\n    ensures result == 6\n    xs[i][0][0] = 5\n    return xs[i][0][0]\n\ndef main():\n    return\n",
        );
        for function in ["deeper_write", "deeper_two_writes"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "deeper_wrong_constant").verdict,
            Verdict::Failed
        );
        for function in ["deeper_unwritten", "deeper_wrong_symbolic"] {
            let unknown = clause(&report, function);
            assert_eq!(unknown.verdict, Verdict::Unknown);
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment],
                "{function} should stay out of fragment"
            );
        }
    }

    #[test]
    fn transfers_multi_key_symbolic_list_summaries() {
        let report = report_for(
            "def set_one(xs: mut ref List[Int], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    xs[i] = 5\n    return 0\n\ndef set_two(xs: mut ref List[Int], i: Int) -> Int:\n    requires i >= 0 and i + 1 < len(xs)\n    xs[i] = 5\n    xs[i + 1] = 6\n    return 0\n\ndef caller_two(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i + 1 < len(xs)\n    ensures xs[i] == 5 and xs[i + 1] == 6\n    set_two(xs, i)\n    return 0\n\ndef overlapping_calls(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i + 2 < len(xs)\n    ensures xs[i] == 5 and xs[i + 1] == 5 and xs[i + 2] == 6\n    set_two(xs, i)\n    set_two(xs, i + 1)\n    return 0\n\ndef param_const_caller(xs: List[Int]) -> Int:\n    requires len(xs) >= 3\n    ensures xs[0] == 5 and xs[1] == 6\n    set_two(xs, 0)\n    return 0\n\ndef caller_literal() -> Int:\n    ensures result == 6\n    xs = [1, 2, 3]\n    set_two(xs, 0)\n    return xs[1]\n\ndef param_const_wrong(xs: List[Int]) -> Int:\n    requires len(xs) >= 3\n    ensures xs[1] == 5\n    set_two(xs, 0)\n    return 0\n\ndef alias_keys(xs: List[Int], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    ensures xs[i] == 5\n    set_one(xs, i)\n    set_one(xs, j)\n    return 0\n\ndef main():\n    return\n",
        );
        for function in [
            "caller_two",
            "overlapping_calls",
            "param_const_caller",
            "caller_literal",
            "alias_keys",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "param_const_wrong").verdict,
            Verdict::Failed
        );
    }

    #[test]
    fn supports_compatible_aliasable_symbolic_writes() {
        let report = report_for(
            "def direct_alias(xs: List[Int], i: Int, j: Int) -> Bool:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    ensures xs[i] == 5 and xs[j] == 5
    xs[i] = 5
    xs[j] = 5
    return True

def direct_wrong(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    ensures result == 6
    xs[i] = 5
    xs[j] = 5
    return xs[i]

def direct_conflict(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    ensures result == 6
    xs[i] = 5
    xs[j] = 5
    xs[i] = 6
    return xs[i]

def set_both_same(xs: mut ref List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    xs[i] = 5
    xs[j] = 5
    return 0

def after_both_same(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    ensures xs[i] == 5 and xs[j] == 5
    set_both_same(xs, i, j)
    return 0

def set_one(xs: mut ref List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i] = 5
    return 0

def set_other_same(xs: mut ref List[Int], j: Int) -> Int:
    requires j >= 0 and j < len(xs)
    xs[j] = 5
    return 0

def after_two_calls_same(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    ensures xs[i] == 5 and xs[j] == 5
    set_one(xs, i)
    set_other_same(xs, j)
    return 0

def set_other_diff(xs: mut ref List[Int], j: Int) -> Int:
    requires j >= 0 and j < len(xs)
    xs[j] = 6
    return 0

def after_two_calls_diff(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    ensures xs[i] == 5
    set_one(xs, i)
    set_other_diff(xs, j)
    return 0

def set_both_diff(xs: mut ref List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    xs[i] = 5
    xs[j] = 6
    return 0

def after_both_diff(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    ensures xs[i] == 5
    set_both_diff(xs, i, j)
    return 0

def main():
    return
",
        );
        for function in [
            "direct_alias",
            "after_both_same",
            "after_two_calls_same",
            "direct_conflict",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "direct_wrong").verdict, Verdict::Failed);
        for function in ["after_two_calls_diff", "after_both_diff"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should stay unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn supports_compatible_constant_and_symbolic_list_writes() {
        let report = report_for(
            "def direct_const_then_symbolic(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 5 and xs[0] == 5
    xs[0] = 5
    xs[i] = 5
    return 0

def direct_symbolic_then_const(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 5 and xs[0] == 5
    xs[i] = 5
    xs[0] = 5
    return 0

def direct_const_symbolic_wrong(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 6
    xs[0] = 5
    xs[i] = 5
    return 0

def direct_const_symbolic_conflict(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[0] == 5
    xs[0] = 5
    xs[i] = 8
    return 0

def direct_symbolic_const_conflict(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 5
    xs[i] = 5
    xs[0] = 8
    return 0

def direct_untracked_constant(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[0] == 5
    xs[i] = 5
    return 0

def set_both(xs: mut ref List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[0] = 5
    xs[i] = 5
    return 0

def after_set_both(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 5 and xs[0] == 5
    set_both(xs, i)
    return 0

def set_at(xs: mut ref List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i] = 5
    return 0

def caller_const_then_symbolic(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 5 and xs[0] == 5
    xs[0] = 5
    set_at(xs, i)
    return 0

def set_first(xs: mut ref List[Int]) -> Int:
    requires len(xs) >= 1
    xs[0] = 5
    return 0

def caller_symbolic_then_const(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 5 and xs[0] == 5
    xs[i] = 5
    set_first(xs)
    return 0

def set_first_eight(xs: mut ref List[Int]) -> Int:
    requires len(xs) >= 1
    xs[0] = 8
    return 0

def caller_symbolic_const_conflict(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i] == 5
    xs[i] = 5
    set_first_eight(xs)
    return 0

def main():
    return
",
        );
        for function in [
            "direct_const_then_symbolic",
            "direct_symbolic_then_const",
            "after_set_both",
            "caller_const_then_symbolic",
            "caller_symbolic_then_const",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in [
            "direct_const_symbolic_wrong",
            "direct_const_symbolic_conflict",
            "direct_symbolic_const_conflict",
            "direct_untracked_constant",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should report a genuine conflict counterexample"
            );
        }
        let unknown = clause(&report, "caller_symbolic_const_conflict");
        assert_eq!(
            unknown.verdict,
            Verdict::Unknown,
            "partitioned summaries stay conservative"
        );
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn uses_path_context_to_disprove_list_key_aliases() {
        let report = report_for(
            "def direct_disjoint_const_sym(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[0] == 5 and xs[i] == 6
    xs[0] = 5
    xs[i] = 6
    return 0

def direct_disjoint_sym_const(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[i] == 6 and xs[0] == 5
    xs[i] = 6
    xs[0] = 5
    return 0

def direct_disjoint_sym_keys(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[i] == 5 and xs[j] == 6
    xs[i] = 5
    xs[j] = 6
    return 0

def direct_disjoint_sym_keys_rev(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[j] == 6 and xs[i] == 5
    xs[j] = 6
    xs[i] = 5
    return 0

def direct_maybe_alias_conflict(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[0] == 5
    xs[0] = 5
    xs[i] = 6
    return 0

def direct_known_alias_branch(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[i] == 5
    xs[i] = 5
    if i == j:
        xs[j] = 6
    return 0

def main():
    return
",
        );
        for function in [
            "direct_disjoint_const_sym",
            "direct_disjoint_sym_const",
            "direct_disjoint_sym_keys",
            "direct_disjoint_sym_keys_rev",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "direct_known_alias_branch").verdict,
            Verdict::Proved,
            "requires i < j makes the i == j alias branch unreachable (D386)"
        );
        assert_eq!(
            clause(&report, "direct_maybe_alias_conflict").verdict,
            Verdict::Failed,
            "possible alias with a conflicting value fails the stale-read claim"
        );
    }

    #[test]
    fn transfers_path_disjoint_summary_writes() {
        let report = report_for(
            "def set_disjoint(xs: mut ref List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    xs[i] = 5
    xs[j] = 6
    return 0

def callee_self(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[i] == 5 and xs[j] == 6
    xs[i] = 5
    xs[j] = 6
    return 0

def caller_const(xs: List[Int]) -> Int:
    requires len(xs) >= 2
    ensures xs[0] == 5 and xs[1] == 6
    set_disjoint(xs, 0, 1)
    return 0

def caller_disjoint(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[i] == 5 and xs[j] == 6
    set_disjoint(xs, i, j)
    return 0

def caller_no_requires(xs: List[Int], i: Int, j: Int) -> Int:
    ensures xs[i] == 5 and xs[j] == 6
    set_disjoint(xs, i, j)
    return 0

def caller_wrong(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[j] == 5
    set_disjoint(xs, i, j)
    return 0

def set_bound(xs: mut ref List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    xs[0] = 5
    xs[i] = 6
    return 0

def caller_bound(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[0] == 5 and xs[i] == 6
    set_bound(xs, i)
    return 0

def set_alias_maybe(xs: mut ref List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i <= j and j < len(xs)
    xs[i] = 5
    xs[j] = 6
    return 0

def caller_alias_maybe(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i <= j and j < len(xs)
    ensures xs[i] == 5 and xs[j] == 6
    set_alias_maybe(xs, i, j)
    return 0

def main():
    return
",
        );
        for function in [
            "callee_self",
            "caller_const",
            "caller_disjoint",
            "caller_no_requires",
            "caller_bound",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "caller_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "caller_alias_maybe");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn transfers_caller_context_into_summary_writes() {
        let report = report_for(
            "def set_at(xs: mut ref List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i] = 5
    return 0

def caller_const_before(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[0] == 6 and xs[i] == 5
    xs[0] = 6
    set_at(xs, i)
    return 0

def caller_sym_before(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[i] == 6 and xs[j] == 5
    xs[i] = 6
    set_at(xs, j)
    return 0

def caller_maybe_alias(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[0] == 6 and xs[i] == 5
    xs[0] = 6
    set_at(xs, i)
    return 0

def caller_wrong(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[0] == 5
    xs[0] = 6
    set_at(xs, i)
    return 0

def main():
    return
",
        );
        for function in ["caller_const_before", "caller_sym_before"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "caller_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "caller_maybe_alias");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn transfers_caller_context_through_expression_calls() {
        let report = report_for(
            "def set_at(xs: mut ref List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i] = 5
    return 0

def expr_const(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[0] == 6 and xs[i] == 5
    xs[0] = 6
    y = set_at(xs, i)
    return y

def expr_sym(xs: List[Int], i: Int, j: Int) -> Int:
    requires i >= 0 and j >= 0 and i < j and j < len(xs)
    ensures xs[i] == 6 and xs[j] == 5
    xs[i] = 6
    y = set_at(xs, j)
    return y

def expr_nested(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[0] == 6 and xs[i] == 5 and result == 1
    xs[0] = 6
    y = set_at(xs, i) + 1
    return y

def expr_maybe(xs: List[Int], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[0] == 6 and xs[i] == 5
    xs[0] = 6
    y = set_at(xs, i)
    return y

def expr_wrong(xs: List[Int], i: Int) -> Int:
    requires i >= 1 and i < len(xs)
    ensures xs[0] == 5
    xs[0] = 6
    y = set_at(xs, i)
    return y

def main():
    return
",
        );
        for function in ["expr_const", "expr_sym", "expr_nested"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "expr_wrong").verdict, Verdict::Failed);
        let unknown = clause(&report, "expr_maybe");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn refines_linear_path_equalities() {
        let report = report_for(
            "def set_two_keys(xs: mut ref List[Int], a: Int, b: Int) -> Int:\n    requires a >= 0 and b == a + 1 and a < len(xs) and b < len(xs)\n    xs[a] = 5\n    xs[b] = 6\n    return 0\n\ndef caller_param_pair(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i + 1 < len(xs)\n    ensures xs[i] == 5 and xs[i + 1] == 6\n    set_two_keys(xs, i, i + 1)\n    return 0\n\ndef local_pair(xs: List[Int], a: Int, b: Int) -> Int:\n    requires a >= 0 and b == a + 1 and b < len(xs)\n    ensures result == 11\n    xs[a] = 5\n    xs[b] = 6\n    return xs[a] + xs[b]\n\ndef chained_eq(x: Int, y: Int, z: Int) -> Int:\n    requires x == y + 1 and y == z + 1\n    ensures result == 2\n    return x - z\n\ndef offset_first_minus(x: Int, y: Int) -> Int:\n    requires x + 1 == y\n    ensures x == y - 1\n    return 0\n\ndef offset_failed(x: Int, y: Int) -> Int:\n    requires x == y + 1\n    ensures result == 2\n    return x - y\n\ndef offset_wrong(xs: List[Int], a: Int, b: Int) -> Int:\n    requires a >= 0 and b == a + 2 and a + 1 < len(xs)\n    ensures result == 5\n    xs[a] = 5\n    xs[b] = 6\n    return xs[a + 1]\n\ndef main():\n    return\n",
        );
        for function in [
            "caller_param_pair",
            "local_pair",
            "chained_eq",
            "offset_first_minus",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "offset_failed").verdict, Verdict::Failed);
        assert_eq!(clause(&report, "offset_wrong").verdict, Verdict::Unknown);
    }

    #[test]
    fn refines_scaled_linear_equalities() {
        let report = report_for(
            "def scaled_same_key(xs: List[Int], a: Int, b: Int) -> Int:\n    requires a >= 0 and b >= 0 and a < len(xs) and b < len(xs) and 2 * a == 2 * b\n    ensures result == 6\n    xs[a] = 5\n    xs[b] = 6\n    return xs[b]\n\ndef scaled_offset(xs: List[Int], a: Int, b: Int) -> Int:\n    requires a >= 0 and b >= 0 and b + 1 < len(xs) and 2 * a == 2 * b + 2\n    ensures result == 11\n    xs[a] = 5\n    xs[b] = 6\n    return xs[a] + xs[b]\n\ndef scaled_chained(x: Int, y: Int, z: Int) -> Int:\n    requires 2 * x == 2 * y + 2 and 3 * y == 3 * z + 3\n    ensures result == 2\n    return x - z\n\ndef scaled_failed(x: Int, y: Int) -> Int:\n    requires 2 * x == 2 * y + 2\n    ensures x == y\n    return 0\n\ndef scaled_nondivisible(xs: List[Int], a: Int, b: Int) -> Int:\n    requires a >= 0 and b >= 0 and a < len(xs) and b < len(xs) and 2 * a == 3 * b\n    ensures result == 6\n    xs[a] = 5\n    xs[b] = 6\n    return xs[b]\n\ndef main():\n    return\n",
        );
        for function in [
            "scaled_same_key",
            "scaled_offset",
            "scaled_chained",
            "scaled_nondivisible",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "scaled_failed").verdict, Verdict::Failed);
    }

    #[test]
    fn models_fresh_nested_list_reads() {
        let report = report_for(
            "def nested_requires(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    requires xs[i][0] == 5\n    ensures result == 5\n    return xs[i][0]\n\ndef nested_reflexive(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    ensures xs[i][0] == xs[i][0]\n    return 0\n\ndef nested_distinct_outer(xs: List[List[Int]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 1\n    requires len(xs[j]) >= 1\n    requires xs[i][0] == 5\n    ensures xs[j][0] == 5\n    return 0\n\ndef nested_distinct_inner(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 2\n    requires xs[i][0] == 5\n    ensures xs[i][1] == 5\n    return 0\n\ndef nested_wrong_constant(xs: List[List[Int]]) -> Int:\n    requires len(xs) >= 1\n    requires len(xs[0]) >= 1\n    requires xs[0][0] == 5\n    ensures result == 6\n    return xs[0][0]\n\ndef nested_wrong_symbolic(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 1\n    requires xs[i][0] == 5\n    ensures result == 6\n    return xs[i][0]\n\ndef main():\n    return\n",
        );
        for function in ["nested_requires", "nested_reflexive"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "nested_wrong_constant").verdict,
            Verdict::Failed
        );
        for function in [
            "nested_distinct_outer",
            "nested_distinct_inner",
            "nested_wrong_symbolic",
        ] {
            let unknown = clause(&report, function);
            assert_eq!(unknown.verdict, Verdict::Unknown);
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment],
                "{function} should stay out of fragment"
            );
        }
    }

    #[test]
    fn models_nested_index_side_effects() {
        let report = report_for(
            "def bump_zero(k: mut ref Int) -> Int:\n    k = k + 1\n    return 0\n\ndef bump_one(k: mut ref Int) -> Int:\n    k = k + 1\n    return 1\n\ndef nested_unrelated(xs: List[List[Int]], k: Int) -> Int:\n    requires len(xs) >= 1 and len(xs[0]) >= 1 and k == 0\n    ensures result == 7\n    xs[0][0] = 7\n    return xs[0][bump_zero(k)]\n\ndef nested_unrelated_stale(xs: List[List[Int]], k: Int) -> Int:\n    requires len(xs) >= 1 and len(xs[0]) >= 1 and k == 0\n    ensures result == 1\n    xs[0][0] = 7\n    return xs[0][bump_zero(k)]\n\ndef nested_deferred_bad(xs: List[List[Int]], i: Int) -> Int:\n    requires len(xs) >= 2 and len(xs[1]) >= 2 and i == 0\n    ensures result == 7\n    xs[1][1] = 7\n    return xs[i][bump_one(i)]\n\ndef nested_base_mutation(xs: List[List[Int]], k: Int) -> Int:\n    requires len(xs) >= 1 and len(xs[0]) >= 2 and k == 0\n    ensures result == 7\n    xs[0][1] = 7\n    return xs[0][bump_one(k)]\n\ndef main():\n    return\n",
        );
        for function in [
            "nested_unrelated",
            "nested_deferred_bad",
            "nested_base_mutation",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "nested_unrelated_stale").verdict,
            Verdict::Failed
        );
    }

    #[test]
    fn models_discarded_expression_side_effects() {
        let report = report_for(
            "def bump_list(xs: mut ref List[Int]) -> List[Int]:\n    xs[0] = 5\n    return xs.clone()\n\ndef len_stmt_effect(xs: List[Int]) -> Int:\n    requires len(xs) == 1 and xs[0] == 1\n    ensures xs[0] == 5\n    z = len(xs)\n    w = len(bump_list(xs))\n    return 0\n\ndef print_wrong(x: Int) -> Int:\n    requires x == 1\n    ensures x == 1\n    print(bump_ret_helper(x))\n    return x\n\ndef bump_ret_helper(x: mut ref Int) -> Int:\n    x = x + 1\n    return 7\n\ndef mutating_failed_expr(x: Int) -> Int:\n    requires x == 1\n    ensures x == 1\n    make_vec(bump_ret_helper(x))\n    return x\n\ndef make_vec(v: Int) -> Vector[Int, 2]:\n    return [v, v]\n\ndef non_mutating_failed_expr(x: Int) -> Int:\n    requires x == 1\n    ensures x == 1\n    len([1, 2])\n    return x\n\ndef print_then_use(x: Int) -> Int:\n    requires x == 1\n    ensures x == 2\n    print(bump_ret_helper(x))\n    return x\n\ndef main():\n    return\n",
        );
        for function in [
            "len_stmt_effect",
            "non_mutating_failed_expr",
            "print_then_use",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "print_wrong").verdict,
            Verdict::Failed,
            "a discarded print argument must apply its mutating call"
        );
        let unknown = clause(&report, "mutating_failed_expr");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_list_literal_side_effects() {
        let report = report_for(
            "def bump_ret(x: mut ref Int) -> Int:\n    x = x + 1\n    return 7\n\ndef make_vec(v: Int) -> Vector[Int, 2]:\n    return [v, v]\n\ndef list_deferred_wrong(x: Int) -> Int:\n    requires x == 1\n    ensures result == 17\n    ys = [x, bump_ret(x)]\n    return ys[0] * 10 + ys[1]\n\ndef list_after_wrong(x: Int) -> Int:\n    requires x == 1\n    ensures result == 22\n    ys = [bump_ret(x), x]\n    return ys[0] * 10 + ys[1]\n\ndef sum_two(ys: List[Int]) -> Int:\n    ensures result == ys[0] * 10 + ys[1]\n    return ys[0] * 10 + ys[1]\n\ndef list_passed(x: Int) -> Int:\n    requires x == 1\n    ensures result == 27\n    return sum_two([x, bump_ret(x)])\n\ndef list_unmodeled_mutation(x: Int) -> Bool:\n    requires x == 1\n    ensures x == 1\n    ys = [make_vec(bump_ret(x)), make_vec(x)]\n    return len(ys) == 2\n\ndef list_partial_non_mutating(x: Int, v: Vector[Int, 2]) -> Int:\n    requires x == 1\n    ensures result == 17\n    ys = [x, 7, len(v)]\n    return ys[0] * 10 + ys[1]\n\ndef main():\n    return\n",
        );
        for function in ["list_passed", "sum_two", "list_partial_non_mutating"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["list_deferred_wrong", "list_after_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} must see the mutated list item"
            );
        }
        let unknown = clause(&report, "list_unmodeled_mutation");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_contract_clause_side_effects() {
        let report = report_for(
            "def bump(x: mut ref Int) -> Int:\n    x = x + 1\n    return 1\n\ndef bump_bool(x: mut ref Int) -> Bool:\n    x = x + 1\n    return True\n\ndef bump_vec(x: mut ref Int) -> Vector[Int, 2]:\n    x = x + 1\n    return [1, 2]\n\ndef via_requires(x: mut ref Int) -> Int:\n    requires bump(x) == 1\n    ensures result == 0\n    return x - x\n\ndef caller_requires_stale(y: Int) -> Int:\n    requires y == 1\n    ensures y == 1\n    z = via_requires(y)\n    return y\n\ndef caller_requires_actual(y: Int) -> Int:\n    requires y == 1\n    ensures y == 2\n    z = via_requires(y)\n    return y\n\ndef requires_sequence_stale(x: Int) -> Int:\n    requires x == 1\n    requires len(bump_vec(x)) == 2\n    ensures x == 1\n    return x\n\ndef via_ensures_unmodeled(x: mut ref Int) -> Int:\n    ensures len(bump_vec(x)) == 2\n    return 0\n\ndef caller_unmodeled_ensures(y: Int) -> Int:\n    requires y == 1\n    ensures y == 1\n    z = via_ensures_unmodeled(y)\n    return y\n\ndef via_ensures_modeled(x: mut ref Int) -> Int:\n    ensures bump_bool(x)\n    return 0\n\ndef caller_ensures_stale(y: Int) -> Int:\n    requires y == 1\n    ensures y == 1\n    z = via_ensures_modeled(y)\n    return y\n\ndef caller_ensures_actual(y: Int) -> Int:\n    requires y == 1\n    ensures y == 2\n    z = via_ensures_modeled(y)\n    return y\n\ndef return_template_requires(x: mut ref Int) -> Int:\n    requires bump(x) == 1\n    return x\n\ndef caller_template(y: Int) -> Int:\n    requires y == 1\n    ensures result == 2\n    return return_template_requires(y)\n\ndef two_ensures(x: Int) -> Int:\n    requires x == 1\n    ensures bump_bool(x)\n    ensures x == 2\n    return 0\n\ndef main():\n    return\n",
        );
        for function in [
            "via_requires",
            "caller_requires_actual",
            "caller_ensures_actual",
            "caller_template",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["caller_requires_stale", "caller_ensures_stale"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} must see the callee's contract-clause mutation"
            );
        }
        for function in ["requires_sequence_stale", "caller_unmodeled_ensures"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} must not keep stale locals after a failed mutating clause"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
        let two: Vec<_> = report
            .clauses
            .iter()
            .filter(|clause| clause.function == "two_ensures")
            .collect();
        assert_eq!(two.len(), 2);
        assert!(two.iter().all(|clause| clause.verdict == Verdict::Proved));
    }

    #[test]
    fn rejects_failed_literal_fields_with_mutating_calls() {
        let report = report_for(
            "def bump_vec(x: mut ref Int) -> Vector[Int, 2]:\n    x = x + 1\n    return [1, 2]\n\ndef make_vec(v: Int) -> Vector[Int, 2]:\n    return [v, v]\n\ndef bump_ret(x: mut ref Int) -> Int:\n    x = x + 1\n    return 7\n\nstruct Pair:\n    a: Int\n    b: Vector[Int, 2]\n\nenum EPair:\n    Make(Int, Vector[Int, 2])\n\ndef stale_struct(x: Int) -> Int:\n    requires x == 1\n    ensures x == 1\n    p = Pair(x, bump_vec(x))\n    return p.a\n\ndef stale_enum(x: Int) -> Int:\n    requires x == 1\n    ensures x == 1\n    p = EPair.Make(x, bump_vec(x))\n    match p:\n        case EPair.Make(a, b):\n            return a\n\ndef stale_arg(x: Int) -> Int:\n    requires x == 1\n    ensures x == 1\n    p = Pair(x, make_vec(bump_ret(x)))\n    return p.a\n\ndef partial_param(x: Int, v: Vector[Int, 2]) -> Int:\n    requires x == 1\n    ensures result == 1\n    p = Pair(x, v)\n    return p.a\n\ndef main():\n    return\n",
        );
        for function in ["stale_struct", "stale_enum", "stale_arg"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} must not keep stale locals after a failed mutating field"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
        assert_eq!(
            clause(&report, "partial_param").verdict,
            Verdict::Proved,
            "non-mutating unsupported field values still keep other fields' facts"
        );
    }

    #[test]
    fn models_deferred_operand_reads() {
        let report = report_for(
            "def bump_idx(ys: mut ref List[Int], k: Int) -> Int:\n    ys[0] = ys[0] + 10\n    return k\n\ndef read_after(xs: List[Int]) -> Int:\n    requires len(xs) >= 1 and xs[0] == 1\n    ensures result == 11\n    return xs[bump_idx(xs, 0)]\n\ndef read_after_wrong(xs: List[Int]) -> Int:\n    requires len(xs) >= 1 and xs[0] == 1\n    ensures result == 1\n    return xs[bump_idx(xs, 0)]\n\ndef bump_int(x: mut ref Int) -> Int:\n    x = x + 10\n    return 1\n\ndef add_after(x: Int) -> Int:\n    requires x == 1\n    ensures result == 12\n    return x + bump_int(x)\n\ndef add_after_wrong(x: Int) -> Int:\n    requires x == 1\n    ensures result == 2\n    return x + bump_int(x)\n\ndef cmp_after(x: Int) -> Bool:\n    requires x == 1\n    ensures result == True\n    return x > bump_int(x)\n\ndef bump_ret(x: mut ref Int) -> Int:\n    x = x + 1\n    return 7\n\ndef pair(a: Int, b: Int) -> Int:\n    return a * 10 + b\n\ndef call_deferred(x: Int) -> Int:\n    requires x == 1\n    ensures result == 27\n    return pair(x, bump_ret(x))\n\nstruct Pack:\n    a: Int\n    b: Int\n\ndef pack_deferred(x: Int) -> Int:\n    requires x == 1\n    ensures result == 27\n    p = Pack(x, bump_ret(x))\n    return p.a * 10 + p.b\n\ndef bump_ret2(x: mut ref Int) -> Int:\n    x = x + 1\n    return 0\n\ndef assign_place(xs: List[Int], x: Int) -> Int:\n    requires len(xs) >= 1 and xs[0] == 0 and x == 1\n    ensures result == 2\n    xs[bump_ret2(x)] = x\n    return xs[0]\n\ndef idx_mut(k: mut ref Int, v: Int) -> Int:\n    k = k + 1\n    return v\n\ndef nested_target(xs: List[List[Int]], i: Int) -> Int:\n    requires len(xs) >= 3 and i == 0 and len(xs[0]) >= 1 and len(xs[1]) >= 1\n    ensures xs[1][0] == 5\n    xs[i][idx_mut(i, 0)] = 5\n    return 0\n\ndef nested_target_literal() -> Int:\n    ensures result == 5\n    xs = [[1, 2], [3, 4]]\n    i = 0\n    xs[i][idx_mut(i, 0)] = 5\n    return xs[1][0]\n\ndef nested_target_wrong(xs: List[List[Int]], i: Int) -> Int:\n    requires len(xs) >= 2 and i == 0 and len(xs[0]) >= 1 and len(xs[1]) >= 1\n    ensures xs[0][0] == 5\n    xs[i][idx_mut(i, 0)] = 5\n    return 0\n\ndef nested_target_depth3(xs: List[List[List[Int]]], i: Int) -> Int:\n    requires len(xs) >= 2 and i == 0\n    requires len(xs[0]) >= 2 and len(xs[1]) >= 2 and len(xs[1][1]) >= 1\n    ensures xs[1][1][0] == 5\n    xs[i][i][idx_mut(i, 0)] = 5\n    return 0\n\ndef nested_compound() -> Int:\n    ensures result == 8\n    xs = [[1, 2], [3, 4]]\n    i = 0\n    xs[i][idx_mut(i, 0)] += 5\n    return xs[1][0]\n\ndef main():\n    return\n",
        );
        for function in [
            "read_after",
            "add_after",
            "cmp_after",
            "call_deferred",
            "pack_deferred",
            "assign_place",
            "nested_target",
            "nested_target_literal",
            "nested_target_depth3",
            "nested_compound",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["add_after_wrong", "nested_target_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
    }

    #[test]
    fn models_boolean_short_circuit_side_effects() {
        let report = report_for(
            "def clear(y: mut ref Int) -> Bool:\n    y = 0\n    return True\n\ndef skipped_mutation(y: mut ref Int) -> Bool:\n    requires y == 1\n    ensures y == 0\n    z = False and clear(y)\n    return True\n\ndef skipped_preserves(y: mut ref Int) -> Bool:\n    requires y == 1\n    ensures y == 1\n    z = False and clear(y)\n    return True\n\ndef always_runs(y: mut ref Int) -> Bool:\n    requires y == 1\n    ensures y == 0\n    z = True and clear(y)\n    return True\n\ndef symbolic_rhs(y: mut ref Int, c: Bool) -> Bool:\n    requires y == 1\n    ensures y == 0\n    z = c and clear(y)\n    return True\n\ndef harmless(y: Int, c: Bool) -> Bool:\n    requires y == 1\n    ensures result == (c and (y > 0))\n    return c and (y > 0)\n\ndef main():\n    return\n",
        );
        assert_eq!(
            clause(&report, "skipped_mutation").verdict,
            Verdict::Failed,
            "a decisive short-circuit must not apply skipped RHS mutations"
        );
        for function in ["skipped_preserves", "always_runs", "harmless"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let symbolic = clause(&report, "symbolic_rhs");
        assert_eq!(symbolic.verdict, Verdict::Unknown);
        assert_eq!(
            symbolic.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_distinct_symbolic_list_write_keys() {
        let report = report_for(
            "struct Pair:\n    x: Int\n    y: Int\n\ndef two_indices(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i + 2 < len(xs)\n    ensures result == 5\n    xs[i] = 5\n    xs[i + 1] = 7\n    return xs[i]\n\ndef three_indices(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i + 3 < len(xs)\n    ensures result == 7\n    xs[i] = 5\n    xs[i + 1] = 7\n    xs[i + 2] = 9\n    return xs[i + 1]\n\ndef same_key_update(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    ensures result == 9\n    xs[i] = 5\n    xs[i] = 9\n    return xs[i]\n\ndef nested_distinct(xs: List[Pair], i: Int) -> Int:\n    requires i >= 0 and i + 2 < len(xs)\n    ensures result == 5\n    xs[i] = Pair(5, 0)\n    xs[i + 1] = Pair(7, 0)\n    return xs[i].x\n\ndef wrong_value(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    ensures result == 6\n    xs[i] = 5\n    return xs[i]\n\ndef alias_unknown(xs: List[Int], i: Int, j: Int) -> Int:\n    requires i >= 0 and j >= 0 and i + 1 < len(xs) and j < len(xs)\n    ensures result == 5\n    xs[i] = 5\n    xs[j] = 7\n    return xs[i]\n\ndef main():\n    return\n",
        );
        for function in [
            "two_indices",
            "three_indices",
            "same_key_update",
            "nested_distinct",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "wrong_value").verdict,
            Verdict::Failed,
            "exact stored values report genuine failures"
        );
        assert_eq!(
            clause(&report, "alias_unknown").verdict,
            Verdict::Failed,
            "the possible alias makes the stale read genuinely fail (D398)"
        );
    }

    #[test]
    fn models_local_compound_rhs_mutation_order() {
        let report = report_for(
            "def bump(x: mut ref Int) -> Int:\n    x = x + 1\n    return 10\n\ndef stale(x: Int) -> Int:\n    ensures result == x + 10\n    y = x\n    y += bump(y)\n    return y\n\ndef actual(x: Int) -> Int:\n    ensures result == x + 11\n    y = x\n    y += bump(y)\n    return y\n\ndef main():\n    return\n",
        );
        assert_eq!(
            clause(&report, "stale").verdict,
            Verdict::Failed,
            "local compound assignment must read the target after the mutating RHS"
        );
        assert_eq!(
            clause(&report, "actual").verdict,
            Verdict::Proved,
            "local compound assignment must use the RHS-mutated target value"
        );
    }

    #[test]
    fn uses_proved_call_summaries_with_tainted_result_fallback() {
        let report = report_for(
            "def inc(x: Int) -> Int:\n    ensures result == x + 1\n    return x + 1\n\ndef use_inc(x: Int) -> Int:\n    ensures result == x + 1\n    return inc(x)\n\ndef nonneg(x: Int) -> Int:\n    requires x >= 0\n    ensures result >= 0\n    return x\n\ndef use_requires(x: Int) -> Int:\n    ensures result >= 0\n    return nonneg(x)\n\ndef base(x: Int) -> Int:\n    ensures result >= 0\n    return x - x\n\ndef middle(x: Int) -> Int:\n    ensures result >= 0\n    return base(x)\n\ndef top(x: Int) -> Int:\n    ensures result >= 0\n    return middle(x)\n\ndef ref_len(xs: ref List[Int]) -> Int:\n    ensures result >= 0\n    return len(xs)\n\ndef use_ref(xs: List[Int]) -> Int:\n    ensures result >= 0\n    return ref_len(xs)\n\ndef id(x: Int) -> Int:\n    ensures result == x\n    return x\n\ndef wrong(x: Int) -> Int:\n    ensures result == x + 1\n    return id(x)\n\ndef two(x: Int) -> Int:\n    if x > 0:\n        return 1\n    return 2\n\ndef wrong_two(x: Int) -> Int:\n    ensures result == 3\n    return two(x)\n\ndef two_str(s: Str) -> Int:\n    if s == \"a\":\n        return 1\n    return 2\n\ndef wrong_two_str(s: Str) -> Int:\n    ensures result == 3\n    return two_str(s)\n\ndef main():\n    return\n",
        );
        for function in [
            "inc",
            "use_inc",
            "nonneg",
            "use_requires",
            "base",
            "middle",
            "top",
            "use_ref",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "wrong").verdict,
            Verdict::Failed,
            "exact return templates report genuine failures"
        );
        let wrong_two = clause(&report, "wrong_two");
        assert_eq!(
            wrong_two.verdict,
            Verdict::Failed,
            "branch return cases refute impossible postconditions"
        );
        assert_eq!(
            wrong_two.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
        let wrong_two_str = clause(&report, "wrong_two_str");
        assert_eq!(
            wrong_two_str.verdict,
            Verdict::Unknown,
            "non-marshallable branch results stay tainted"
        );
        assert_eq!(
            wrong_two_str.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_immutable_ref_and_statement_call_summaries() {
        let report = report_for(
            "def inc(x: Int) -> Int:\n    ensures result == x + 1\n    return x + 1\n\ndef ref_inc(x: ref Int) -> Int:\n    ensures result == x + 1\n    return x + 1\n\ndef use_ref_inc(x: Int) -> Int:\n    ensures result == x + 1\n    return ref_inc(x)\n\ndef mut_inc(x: mut ref Int) -> Int:\n    ensures result == x\n    return x\n\ndef use_mut_inc(x: Int) -> Int:\n    ensures result == x\n    y = x\n    return mut_inc(y)\n\ndef ignore(x: Int, y: Int) -> Int:\n    ensures result == y\n    inc(x)\n    return y\n\ndef require_nonempty(xs: ref List[Int]) -> None:\n    requires len(xs) >= 1\n    ensures len(xs) >= 1\n    return\n\ndef after_require(xs: List[Int]) -> Int:\n    ensures len(xs) >= 1\n    require_nonempty(xs)\n    return len(xs)\n\ndef after_require_wrong(xs: List[Int]) -> Int:\n    ensures len(xs) >= 2\n    require_nonempty(xs)\n    return len(xs)\n\ndef missing(x: Int) -> Int:\n    return x\n\ndef unknown_statement(x: Int, y: Int) -> Int:\n    ensures result == y\n    missing(x)\n    return y\n\ndef main():\n    return\n",
        );
        for function in [
            "use_ref_inc",
            "ignore",
            "after_require",
            "unknown_statement",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "after_require_wrong").verdict,
            Verdict::Failed
        );
        assert_eq!(clause(&report, "use_mut_inc").verdict, Verdict::Proved);
    }

    #[test]
    fn summarizes_mut_ref_calls_and_scalar_effects() {
        let report = report_for(
            "def need_pos(x: mut ref Int) -> None:\n    requires x >= 0\n    return\n\ndef after_mut_require(x: Int) -> Int:\n    ensures x >= 0\n    y = x\n    need_pos(y)\n    return 0\n\ndef touch_len(xs: mut ref List[Int]) -> None:\n    requires len(xs) >= 1\n    return\n\ndef after_touch_len(xs: List[Int]) -> Int:\n    ensures len(xs) >= 1\n    touch_len(xs)\n    return len(xs)\n\ndef bump(x: mut ref Int):\n    x = x + 1\n\ndef post_bump(x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    bump(y)\n    return y\n\ndef post_bump_twice(x: Int) -> Int:\n    ensures result == x + 2\n    y = x\n    bump(y)\n    bump(y)\n    return y\n\ndef bump_call(x: mut ref Int):\n    bump(x)\n\ndef post_bump_call(x: Int) -> Int:\n    ensures result == x + 2\n    y = x\n    bump_call(y)\n    bump(y)\n    return y\n\ndef bump_inc_expr(x: mut ref Int) -> Int:\n    ensures result == x\n    x = x + 1\n    return x\n\ndef after_mut_expr(x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    z = bump_inc_expr(y)\n    return y\n\ndef after_mut_return(x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    return bump_inc_expr(y)\n\ndef after_mut_expr_wrong(x: Int) -> Int:\n    ensures result == x\n    y = x\n    z = bump_inc_expr(y)\n    return y\n\ndef after_nested_mut(x: Int) -> Int:\n    ensures result == x\n    y = x\n    z = bump_inc_expr(y) + 0\n    return y\n\ndef after_nested_mut_ok(x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    z = bump_inc_expr(y) + 0\n    return y\n\ndef after_cond_mut(x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    if bump_inc_expr(y) > x:\n        return y\n    return y\n\ndef twice(x: Int) -> Int:\n    ensures result == x + x\n    return x + x\n\ndef after_arg_mut(x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    z = twice(bump_inc_expr(y))\n    return y\n\ndef branch_mut(x: mut ref Int, c: Bool):\n    if c:\n        x = x + 1\n    else:\n        x = x + 2\n\ndef after_branch_mut(x: Int, c: Bool) -> Int:\n    ensures result == x\n    y = x\n    branch_mut(y, c)\n    return y\n\ndef after_branch_mut_true(x: Int, c: Bool) -> Int:\n    requires c == True\n    ensures result == x + 1\n    y = x\n    branch_mut(y, c)\n    return y\n\ndef flip(x: mut ref Bool):\n    x = not x\n\ndef after_flip(c: Bool) -> Bool:\n    ensures result != c\n    b = c\n    flip(b)\n    return b\n\ndef main():\n    return\n",
        );
        for function in [
            "after_mut_require",
            "after_touch_len",
            "post_bump",
            "post_bump_twice",
            "post_bump_call",
            "after_mut_expr",
            "after_mut_return",
            "after_nested_mut_ok",
            "after_cond_mut",
            "after_arg_mut",
            "after_flip",
            "after_branch_mut_true",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in [
            "after_mut_expr_wrong",
            "after_nested_mut",
            "after_branch_mut",
        ] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Failed,
                "{function} should be refuted"
            );
            assert_eq!(
                clause.provenance.rules,
                vec![ProofRule::LinearIntBoolSolver]
            );
            assert!(clause.provenance.unknown_causes.is_empty());
        }
        let branch = clause(&report, "after_branch_mut");
        assert_eq!(branch.verdict, Verdict::Failed);
        assert_eq!(
            branch.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
    }

    #[test]
    fn models_enum_equality_and_concrete_discriminant_refinement() {
        let report = report_for(
            "import prelude\n\nenum Mode:\n    A(Int)\n    B\n\ndef Mode.op_eq(self: ref Mode, other: ref Mode) -> Bool:\n    match self:\n        case Mode.A(x):\n            match other:\n                case Mode.A(y):\n                    return x == y\n                case Mode.B:\n                    return False\n        case Mode.B:\n            match other:\n                case Mode.A(y):\n                    return False\n                case Mode.B:\n                    return True\n\ndef eq_payload_exact(a: Mode, b: Mode) -> Int:\n    requires a == b\n    ensures result == 0\n    match a:\n        case Mode.A(x):\n            match b:\n                case Mode.A(y):\n                    if x != y:\n                        return 1\n                    return 0\n                case Mode.B:\n                    return 1\n        case Mode.B:\n            return 0\n\ndef neq_tag_branch(a: Mode, b: Mode) -> Int:\n    requires not (a == b)\n    ensures result == 0\n    match a:\n        case Mode.A(x):\n            return 0\n        case Mode.B:\n            match b:\n                case Mode.A(y):\n                    return 0\n                case Mode.B:\n                    return 1\n\ndef concrete_tag_after_match(m: Mode) -> Int:\n    ensures result == 0\n    match m:\n        case Mode.A(x):\n            match m:\n                case Mode.B:\n                    return 1\n                case Mode.A(y):\n                    return 0\n        case Mode.B:\n            return 0\n\nenum TagMode:\n    A(Int)\n    B\n\ndef TagMode.op_eq(self: ref TagMode, other: ref TagMode) -> Bool:\n    match self:\n        case TagMode.A(x):\n            match other:\n                case TagMode.A(y):\n                    return True\n                case TagMode.B:\n                    return False\n        case TagMode.B:\n            match other:\n                case TagMode.A(y):\n                    return False\n                case TagMode.B:\n                    return True\n\ndef tag_only_payload_unknown(a: TagMode, b: TagMode) -> Int:\n    requires a == b\n    ensures result == 0\n    match a:\n        case TagMode.A(x):\n            match b:\n                case TagMode.A(y):\n                    return x - y\n                case TagMode.B:\n                    return 0\n        case TagMode.B:\n            return 0\n\nenum Holder:\n    Has(Vector[Int, 4])\n    Empty\n\ndef Holder.op_eq(self: ref Holder, other: ref Holder) -> Bool:\n    match self:\n        case Holder.Has(v):\n            match other:\n                case Holder.Has(w):\n                    return (v == w).all()\n                case Holder.Empty:\n                    return False\n        case Holder.Empty:\n            match other:\n                case Holder.Has(w):\n                    return False\n                case Holder.Empty:\n                    return True\n\ndef opaque_payload_unknown(a: Holder, b: Holder) -> Bool:\n    requires a == b\n    ensures result == True\n    return a == b\n\ndef main():\n    return\n",
        );
        for function in [
            "eq_payload_exact",
            "neq_tag_branch",
            "concrete_tag_after_match",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "tag_only_payload_unknown").verdict,
            Verdict::Failed,
            "tag-only equality must not inject payload equality"
        );
        let opaque = clause(&report, "opaque_payload_unknown");
        assert_eq!(opaque.verdict, Verdict::Unknown);
        assert_eq!(
            opaque.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn preserves_enum_payloads_across_repeated_matches() {
        let report = report_for(
            "enum Boxed:\n    Full(Int, Int)\n    Empty\n\nenum Holder:\n    Has(Vector[Int, 4])\n    Empty\n\ndef same_option(o: Option[Int]) -> Int:\n    ensures result == 0\n    match o:\n        case Some(v):\n            match o:\n                case Some(w):\n                    return v - w\n                case None:\n                    return 0\n        case None:\n            return 0\n\ndef same_boxed(b: Boxed) -> Int:\n    ensures result == 0\n    match b:\n        case Boxed.Full(x, y):\n            match b:\n                case Boxed.Full(u, v):\n                    return x - u + y - v\n                case Boxed.Empty:\n                    return 0\n        case Boxed.Empty:\n            return 0\n\ndef nested_option(o: Option[Option[Int]]) -> Int:\n    ensures result == 0\n    match o:\n        case Some(inner):\n            match inner:\n                case Some(v):\n                    match o:\n                        case Some(other):\n                            match other:\n                                case Some(w):\n                                    return v - w\n                                case None:\n                                    return 0\n                        case None:\n                            return 0\n                case None:\n                    return 0\n        case None:\n            return 0\n\ndef copied_option(o: Option[Int]) -> Int:\n    ensures result == 0\n    p = o\n    match o:\n        case Some(v):\n            match p:\n                case Some(w):\n                    return v - w\n                case None:\n                    return 0\n        case None:\n            return 0\n\ndef list_element_option(xs: List[Option[Int]]) -> Int:\n    ensures result == 0\n    match xs[0]:\n        case Some(v):\n            match xs[0]:\n                case Some(w):\n                    return v - w\n                case None:\n                    return 0\n        case None:\n            return 0\n\ndef str_clone(o: Option[Str]) -> Bool:\n    ensures result == True\n    p = o.clone()\n    match o:\n        case Some(s):\n            match p:\n                case Some(t):\n                    return s == t\n                case None:\n                    return True\n        case None:\n            return True\n\ndef unsupported(h: Holder) -> Bool:\n    ensures result == True\n    match h:\n        case Holder.Has(v):\n            match h:\n                case Holder.Has(w):\n                    return (v == w).all()\n                case Holder.Empty:\n                    return True\n        case Holder.Empty:\n            return True\n\ndef main():\n    return\n",
        );
        for function in [
            "same_option",
            "same_boxed",
            "nested_option",
            "copied_option",
            "list_element_option",
            "str_clone",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let unsupported = clause(&report, "unsupported");
        assert_eq!(unsupported.verdict, Verdict::Unknown);
        assert_eq!(
            unsupported.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn assumes_call_preconditions_and_summarizes_requires_only_functions() {
        let report = report_for(
            "def need_pos(x: Int) -> Int:\n    requires x >= 0\n    return x\n\ndef after_need_pos(x: Int) -> Int:\n    ensures x >= 0\n    need_pos(x)\n    return 0\n\ndef after_need_pos_expr(x: Int) -> Int:\n    ensures x >= 0\n    y = need_pos(x)\n    return y - y\n\ndef need_nonempty(xs: ref List[Int]) -> None:\n    requires len(xs) >= 1\n    return\n\ndef after_need_nonempty(xs: List[Int]) -> Int:\n    ensures len(xs) >= 1\n    need_nonempty(xs)\n    return len(xs)\n\ndef checked_inc(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 1\n    return x + 1\n\ndef after_checked(x: Int) -> Int:\n    ensures x >= 0\n    checked_inc(x)\n    return 0\n\ndef plain(x: Int) -> Int:\n    return x\n\ndef after_plain(x: Int) -> Int:\n    ensures x >= 0\n    plain(x)\n    return 0\n\ndef mut_need(x: mut ref Int) -> None:\n    requires x >= 0\n    return\n\ndef after_mut(x: Int) -> Int:\n    ensures x >= 0\n    y = x\n    mut_need(y)\n    return 0\n\ndef main():\n    return\n",
        );
        for function in [
            "after_need_pos",
            "after_need_pos_expr",
            "after_need_nonempty",
            "after_checked",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "after_plain").verdict, Verdict::Failed);
        assert_eq!(clause(&report, "after_mut").verdict, Verdict::Proved);
    }

    #[test]
    fn summarizes_clause_free_functions_conservatively() {
        let report = report_for(
            "def identity(x: Int) -> Int:\n    return x\n\ndef branch_id(x: Int) -> Int:\n    if x > 0:\n        return x\n    return 0 - x\n\ndef identity_option(o: Option[Int]) -> Option[Int]:\n    return o\n\ndef after_identity(x: Int, y: Int) -> Int:\n    ensures result == y\n    identity(x)\n    return y\n\ndef classify_identity(o: Option[Int]) -> Int:\n    ensures result >= 0\n    p = identity_option(o)\n    match p:\n        case Some(v):\n            return 1\n        case None:\n            return 0\n\ndef dependent(x: Int) -> Int:\n    ensures result == x\n    return identity(x)\n\ndef dependent_unknown(x: Int) -> Int:\n    ensures result == x\n    return branch_id(x)\n\ndef branch_str(s: Str) -> Int:\n    if s == \"a\":\n        return 1\n    return 2\n\ndef dependent_unknown_str(s: Str) -> Int:\n    ensures result == 1\n    return branch_str(s)\n\ndef vec_id(v: Vector[Int, 4]) -> Vector[Int, 4]:\n    return v\n\ndef after_vec(v: Vector[Int, 4], y: Int) -> Int:\n    ensures result == y\n    vec_id(v)\n    return y\n\ndef main():\n    return\n",
        );
        for function in ["after_identity", "classify_identity", "dependent"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "dependent_unknown").verdict,
            Verdict::Failed,
            "branch return cases refute impossible postconditions"
        );
        let dependent_unknown_str = clause(&report, "dependent_unknown_str");
        assert_eq!(dependent_unknown_str.verdict, Verdict::Unknown);
        assert_eq!(
            dependent_unknown_str.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
        let after_vec = clause(&report, "after_vec");
        assert_eq!(after_vec.verdict, Verdict::Unknown);
        assert_eq!(
            after_vec.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn summarizes_mut_ref_aggregate_effects() {
        let report = report_for(
            "struct Point:\n    x: Int\n    y: Int\n\nstruct Flag:\n    on: Bool\n    n: Int\n\nstruct Bag:\n    items: List[Int]\n    flag: Bool\n\nstruct Label:\n    text: Str\n\nstruct Wrapper:\n    inner: Point\n\nenum Shape:\n    Circle(Int)\n    Empty\n\ndef Point.bump(self: mut ref Point, dx: Int):\n    self.x = self.x + dx\n\ndef Point.shift(self: mut ref Point):\n    self.y = self.x + self.y\n\ndef Point.reset(self: mut ref Point, v: Int):\n    self = Point(v, v)\n\ndef Flag.refresh(self: mut ref Flag):\n    self.on = self.n > 0\n\ndef Bag.reset(self: mut ref Bag):\n    self.items = [1, 2]\n\ndef Label.clear(self: mut ref Label):\n    self.text = \"\"\n\ndef Wrapper.bump(self: mut ref Wrapper, dx: Int):\n    self.inner.x = self.inner.x + dx\n\ndef Shape.clear(self: mut ref Shape):\n    self = Shape.Empty\n\ndef after_bump(p: Point, dx: Int) -> Int:\n    ensures result == p.x + dx\n    q = p\n    q.bump(dx)\n    return q.x\n\ndef after_shift(p: Point) -> Int:\n    ensures result == p.x + p.y\n    q = p\n    q.shift()\n    return q.y\n\ndef after_reset(p: Point, v: Int) -> Int:\n    ensures result == v\n    q = p\n    q.reset(v)\n    return q.x + q.y - v\n\ndef after_refresh(f: Flag) -> Bool:\n    ensures result == (f.n > 0)\n    g = f\n    g.refresh()\n    return g.on\n\ndef after_bag_reset(b: Bag) -> Int:\n    ensures result == 2\n    c = b\n    c.reset()\n    return len(c.items)\n\ndef after_label_clear(l: Label) -> Int:\n    ensures result == 0\n    m = l\n    m.clear()\n    return len(m.text)\n\ndef after_wrapper_bump(w: Wrapper, dx: Int) -> Int:\n    ensures result == w.inner.x + dx\n    q = w\n    q.bump(dx)\n    return q.inner.x\n\ndef after_clear(s: Shape) -> Int:\n    ensures result == 0\n    t = s\n    t.clear()\n    match t:\n        case Shape.Circle(r):\n            return r\n        case Shape.Empty:\n            return 0\n\ndef main():\n    return\n",
        );
        for function in [
            "after_bump",
            "after_shift",
            "after_reset",
            "after_refresh",
            "after_bag_reset",
            "after_label_clear",
            "after_wrapper_bump",
            "after_clear",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
    }

    #[test]
    fn summarizes_mut_ref_list_element_effects() {
        let report = report_for(
            "def set_zero(xs: mut ref List[Int]):\n    xs[0] = 0\n\ndef after_set_zero(xs: List[Int]) -> Int:\n    ensures result == 0\n    set_zero(xs)\n    return xs[0]\n\ndef set_param(xs: mut ref List[Int], v: Int):\n    xs[0] = v\n\ndef after_set_param(xs: List[Int], v: Int) -> Int:\n    ensures result == v\n    set_param(xs, v)\n    return xs[0]\n\ndef set_from_len(xs: mut ref List[Int]):\n    xs[0] = len(xs)\n\ndef after_set_len(xs: List[Int]) -> Int:\n    ensures result == len(xs)\n    set_from_len(xs)\n    return xs[0]\n\ndef twice_elem(xs: mut ref List[Int]):\n    xs[0] = 1\n    xs[1] = 2\n\ndef after_twice(xs: List[Int]) -> Int:\n    ensures result == 3\n    twice_elem(xs)\n    return xs[0] + xs[1]\n\ndef after_literal_preserve(v: Int) -> Int:\n    ensures result == 20\n    xs = [10, 20]\n    set_param(xs, v)\n    return xs[1]\n\ndef set_symbolic(xs: mut ref List[Int], i: Int):\n    xs[i] = 5\n\ndef after_symbolic(xs: List[Int], i: Int) -> Int:\n    ensures result == 5\n    set_symbolic(xs, i)\n    return xs[i]\n\ndef set_sym(xs: mut ref List[Int], i: Int, v: Int):\n    xs[i] = v\n\ndef after_sym(xs: List[Int], i: Int, v: Int) -> Int:\n    ensures result == v\n    set_sym(xs, i, v)\n    return xs[i]\n\ndef after_sym_update(xs: List[Int], i: Int) -> Int:\n    ensures result == 6\n    set_sym(xs, i, 5)\n    set_sym(xs, i, 6)\n    return xs[i]\n\ndef set_const(xs: mut ref List[Int]):\n    xs[0] = 1\n\ndef after_const_then_sym(xs: List[Int], i: Int, v: Int) -> Int:\n    ensures result == v\n    set_const(xs)\n    set_sym(xs, i, v)\n    return xs[0]\n\ndef set_from_elem(xs: mut ref List[Int]):\n    xs[0] = xs[1]\n\ndef after_from_elem(xs: List[Int]) -> Int:\n    ensures result == xs[1]\n    set_from_elem(xs)\n    return xs[0]\n\ndef main():\n    return\n",
        );
        for function in [
            "after_set_zero",
            "after_set_param",
            "after_set_len",
            "after_twice",
            "after_literal_preserve",
            "after_symbolic",
            "after_sym",
            "after_sym_update",
            "after_from_elem",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["after_const_then_sym"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should stay unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn summarizes_mut_ref_string_effects() {
        let report = report_for(
            "struct Label:\n    text: Str\n\nstruct PairStr:\n    a: Str\n    b: Str\n\ndef add_bang(s: mut ref Str):\n    s += \"!\"\n\ndef after_append(s: Str) -> Bool:\n    ensures result == True\n    before = len(s)\n    add_bang(s)\n    return len(s) == before + 1\n\ndef after_literal_append() -> Bool:\n    ensures result == True\n    s = \"ab\"\n    add_bang(s)\n    return len(s) == 3 and s == \"ab!\"\n\ndef copy_str(s: mut ref Str, t: Str):\n    s = t\n\ndef after_copy(s: Str, t: Str) -> Bool:\n    ensures result == True\n    copy_str(s, t.clone())\n    return s == t\n\ndef copy_append(s: mut ref Str, t: Str):\n    s = t + \"!\"\n\ndef after_copy_append(s: Str, t: Str) -> Bool:\n    ensures result == True\n    copy_append(s, t.clone())\n    return len(s) == len(t) + 1\n\ndef Label.add_bang(self: mut ref Label):\n    self.text += \"!\"\n\ndef after_label(l: Label) -> Bool:\n    ensures result == True\n    m = l.clone()\n    m.add_bang()\n    return len(m.text) == len(l.text) + 1\n\ndef PairStr.copy_both(self: mut ref PairStr):\n    self.a = self.a + self.b\n\ndef after_pair(p: PairStr) -> Bool:\n    ensures result == True\n    q = p.clone()\n    q.copy_both()\n    return len(q.a) == len(p.a) + len(p.b)\n\ndef fresh_str(c: Bool) -> Str:\n    if c:\n        return \"?\"\n    return \"!\"\n\ndef set_from_fresh(s: mut ref Str, c: Bool):\n    s = fresh_str(c)\n\ndef after_fresh(s: Str) -> Bool:\n    ensures result == True\n    set_from_fresh(s, True)\n    return len(s) == len(s)\n\ndef after_fresh_dep(s: Str, c: Bool) -> Bool:\n    ensures result == True\n    before = len(s)\n    set_from_fresh(s, c)\n    return len(s) == before + 1\n\ndef maybe_append(s: mut ref Str, c: Bool):\n    if c:\n        s += \"!\"\n\ndef after_maybe(s: Str, c: Bool) -> Bool:\n    ensures result == True\n    maybe_append(s, c)\n    return len(s) == len(s)\n\ndef after_maybe_dep(s: Str, c: Bool) -> Bool:\n    ensures result == True\n    before = len(s)\n    maybe_append(s, c)\n    return len(s) == before\n\ndef main():\n    return\n",
        );
        for function in [
            "after_append",
            "after_literal_append",
            "after_copy",
            "after_copy_append",
            "after_label",
            "after_pair",
            "after_fresh",
            "after_maybe",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let fresh_dep = clause(&report, "after_fresh_dep");
        assert_eq!(fresh_dep.verdict, Verdict::Unknown);
        assert_eq!(
            fresh_dep.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
        let maybe_dep = clause(&report, "after_maybe_dep");
        assert_eq!(maybe_dep.verdict, Verdict::Unknown);
        assert_eq!(
            maybe_dep.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn summarizes_mut_ref_container_string_effects() {
        let report = report_for(
            "enum TextBox:\n    Text(Str)\n    Empty\n\ndef set_item(xs: mut ref List[Str], s: Str):\n    xs[0] = s\n\ndef after_set_item(xs: List[Str], s: Str) -> Bool:\n    ensures result == True\n    t = s.clone()\n    set_item(xs, s)\n    return xs[0] == t\n\ndef append_item(xs: mut ref List[Str], s: Str):\n    xs[0] = s + \"!\"\n\ndef after_append_item(xs: List[Str], s: Str) -> Bool:\n    ensures result == True\n    t = s.clone() + \"!\"\n    append_item(xs, s)\n    return xs[0] == t\n\ndef reset_items(xs: mut ref List[Str], s: Str):\n    xs = [s]\n\ndef after_reset_items(s: Str) -> Bool:\n    ensures result == True\n    xs = [\"x\"]\n    reset_items(xs, s.clone())\n    return xs[0] == s\n\ndef reset_box(b: mut ref TextBox, s: Str):\n    b = TextBox.Text(s)\n\ndef after_box(b: TextBox, s: Str) -> Bool:\n    ensures result == True\n    t = s.clone()\n    reset_box(b, s)\n    match b:\n        case TextBox.Text(x):\n            return x == t\n        case TextBox.Empty:\n            return False\n\ndef fresh_str(c: Bool) -> Str:\n    if c:\n        return \"?\"\n    return \"!\"\n\ndef set_item_fresh(xs: mut ref List[Str], c: Bool):\n    xs[0] = fresh_str(c)\n\ndef after_fresh_item(xs: List[Str]) -> Bool:\n    ensures result == True\n    set_item_fresh(xs, True)\n    return len(xs[0]) == len(xs[0])\n\ndef after_fresh_item_dep(xs: List[Str], c: Bool) -> Bool:\n    ensures result == True\n    t = xs[0].clone()\n    set_item_fresh(xs, c)\n    return len(xs[0]) == len(t) + 1\n\ndef main():\n    return\n",
        );
        for function in [
            "after_set_item",
            "after_append_item",
            "after_reset_items",
            "after_box",
            "after_fresh_item",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let clause = clause(&report, "after_fresh_item_dep");
        assert_eq!(clause.verdict, Verdict::Unknown);
        assert_eq!(
            clause.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn summarizes_mut_ref_list_value_replacements() {
        let report = report_for(
            "struct Bag:\n    items: List[Int]\n\ndef replace(xs: mut ref List[Int], ys: List[Int]):\n    xs = ys\n\ndef after_replace(ys: List[Int]) -> Bool:\n    ensures result == True\n    xs = [9, 8, 7]\n    replace(xs, ys.clone())\n    return len(xs) == len(ys)\n\ndef after_replace_item(ys: List[Int]) -> Bool:\n    ensures result == True\n    xs = [9, 8, 7]\n    replace(xs, ys.clone())\n    return xs[0] == ys[0]\n\ndef replace_written(xs: mut ref List[Int], ys: List[Int]):\n    ys[0] = 42\n    xs = ys\n\ndef after_replace_written(ys: List[Int]) -> Bool:\n    ensures result == True\n    xs = [9]\n    replace_written(xs, ys.clone())\n    return xs[0] == 42 and len(xs) == len(ys)\n\ndef Bag.replace(self: mut ref Bag, ys: List[Int]):\n    self.items = ys\n\ndef after_bag_replace(b: Bag, ys: List[Int]) -> Bool:\n    ensures result == True\n    c = b\n    c.replace(ys.clone())\n    return len(c.items) == len(ys)\n\ndef fresh_list(c: Bool) -> List[Int]:\n    if c:\n        return [1]\n    return [2]\n\ndef replace_fresh(xs: mut ref List[Int], c: Bool):\n    xs = fresh_list(c)\n\ndef after_replace_fresh(xs: List[Int]) -> Bool:\n    ensures result == True\n    replace_fresh(xs, True)\n    return len(xs) == len(xs)\n\ndef after_replace_fresh_dep(xs: List[Int], c: Bool) -> Bool:\n    ensures result == True\n    before = len(xs)\n    replace_fresh(xs, c)\n    return len(xs) == before\n\ndef main():\n    return\n",
        );
        for function in [
            "after_replace",
            "after_replace_item",
            "after_replace_written",
            "after_bag_replace",
            "after_replace_fresh",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        // D258: `fresh_list` always returns a length-1 list, so the claimed
        // length equality is genuinely false for other input lengths.
        let clause = clause(&report, "after_replace_fresh_dep");
        assert_eq!(clause.verdict, Verdict::Failed);
    }

    #[test]
    fn summarizes_nested_symbolic_list_effects() {
        let report = report_for(
            "def set_cell(xs: mut ref List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1
    xs[i][0] = 5
    return 0

def after_cell(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1
    ensures xs[i][0] == 5
    set_cell(xs, i)
    return 0

def after_same_cell(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1
    ensures xs[i][0] == 5
    set_cell(xs, i)
    set_cell(xs, i)
    return 0

def set_pair(xs: mut ref List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    xs[i][0] = 5
    xs[i][1] = 6
    return 0

def after_pair(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    ensures xs[i][0] == 5 and xs[i][1] == 6
    set_pair(xs, i)
    return 0

def set_neighbor(xs: mut ref List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i + 1 < len(xs)
    requires len(xs[i]) >= 1 and len(xs[i + 1]) >= 1
    xs[i][0] = 5
    xs[i + 1][0] = 6
    return 0

def after_neighbor(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i + 1 < len(xs)
    requires len(xs[i]) >= 1 and len(xs[i + 1]) >= 1
    ensures xs[i][0] == 5 and xs[i + 1][0] == 6
    set_neighbor(xs, i)
    return 0

def set_deep(xs: mut ref List[List[List[Int]]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1 and len(xs[i][0]) >= 2
    xs[i][0][1] = 9
    return 0

def after_deep(xs: List[List[List[Int]]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1 and len(xs[i][0]) >= 2
    ensures xs[i][0][1] == 9
    set_deep(xs, i)
    return 0

def wrong_cell(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1
    ensures xs[i][0] == 9
    set_cell(xs, i)
    return 0

def alias_outer_cells(xs: List[List[Int]], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires len(xs[i]) >= 1 and len(xs[j]) >= 1
    ensures xs[i][0] == 5
    set_cell(xs, i)
    set_cell(xs, j)
    return 0

def copy_cell(xs: mut ref List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    xs[i][0] = xs[i][1]
    return 0

def after_copy_cell(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    ensures xs[i][0] == xs[i][1]
    copy_cell(xs, i)
    return 0

def main():
    return
",
        );
        for function in [
            "after_cell",
            "after_same_cell",
            "after_pair",
            "after_neighbor",
            "after_deep",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["wrong_cell", "alias_outer_cells", "after_copy_cell"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should stay unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn summarizes_nested_symbolic_struct_effects() {
        let report = report_for(
            "struct Point:
    x: Int
    y: Int

struct Item:
    n: Int
    flag: Bool
    text: Str

def set_x(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].x = 7
    return 0

def after_x(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].x == 7
    set_x(xs, i)
    return 0

def set_xy(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].x = 7
    xs[i].y = 8
    return 0

def after_xy(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].x == 7 and xs[i].y == 8
    set_xy(xs, i)
    return 0

def set_neighbor_xs(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i + 1 < len(xs)
    xs[i].x = 7
    xs[i + 1].x = 8
    return 0

def after_neighbor_xs(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i + 1 < len(xs)
    ensures xs[i].x == 7 and xs[i + 1].x == 8
    set_neighbor_xs(xs, i)
    return 0

def set_item_n(xs: mut ref List[Item], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].n = 5
    return 0

def after_item_n(xs: List[Item], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].n == 5
    set_item_n(xs, i)
    return 0

def wrong_x(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].x == 9
    set_x(xs, i)
    return 0

def sibling_y(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires xs[i].y == 3
    ensures xs[i].y == 3
    set_x(xs, i)
    return 0

def copy_field(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].x = xs[i].y
    return 0

def after_copy_field(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].x == xs[i].y
    copy_field(xs, i)
    return 0

def main():
    return
",
        );
        for function in [
            "after_x",
            "after_xy",
            "after_neighbor_xs",
            "after_item_n",
            "after_copy_field",
            "sibling_y",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "wrong_x").verdict,
            Verdict::Failed,
            "wrong_x should fail"
        );
    }

    #[test]
    fn shares_synthetic_template_identity() {
        let report = report_for(
            "struct Point:
    x: Int
    y: Int

def set_expr(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].x = xs[i].y + 1
    return 0

def after_expr(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].x == xs[i].y + 1
    set_expr(xs, i)
    return 0

struct Flags:
    on: Bool
    other: Bool

def set_flag(xs: mut ref List[Flags], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].on = xs[i].other
    return 0

def after_flag(xs: List[Flags], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].on == xs[i].other
    set_flag(xs, i)
    return 0

def set_not_flag(xs: mut ref List[Flags], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].on = not xs[i].other
    return 0

def after_not_flag(xs: List[Flags], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].on != xs[i].other
    set_not_flag(xs, i)
    return 0

struct Labels:
    a: Str
    b: Str

def set_text(xs: mut ref List[Labels], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].a = xs[i].b.clone()
    return 0

def after_text(xs: List[Labels], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    ensures xs[i].a == xs[i].b
    set_text(xs, i)
    return 0

def cross_copy(xs: mut ref List[List[Int]], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires len(xs[i]) >= 1 and len(xs[j]) >= 1
    xs[i][0] = xs[j][0]
    return 0

def after_cross_copy(xs: List[List[Int]], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires len(xs[i]) >= 1 and len(xs[j]) >= 1
    ensures xs[i][0] == xs[j][0]
    cross_copy(xs, i, j)
    return 0

def main():
    return
",
        );
        for function in ["after_expr", "after_flag", "after_not_flag", "after_text"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let clause = clause(&report, "after_cross_copy");
        assert_eq!(clause.verdict, Verdict::Unknown);
        assert_eq!(
            clause.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn preserves_sibling_facts_across_nested_summaries() {
        let report = report_for(
            "struct Point:
    x: Int
    y: Int

def set_x(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].x = 7
    return 0

def after_sibling(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires xs[i].y == 3
    ensures xs[i].x == 7 and xs[i].y == 3
    set_x(xs, i)
    return 0

def set_expr(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].x = xs[i].y + 1
    return 0

def after_expr_sibling(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires xs[i].y == 3
    ensures xs[i].x == 4 and xs[i].y == 3
    set_expr(xs, i)
    return 0

def set_cell(xs: mut ref List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    xs[i][0] = 5
    return 0

def after_sibling_cell(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    requires xs[i][1] == 4
    ensures xs[i][0] == 5 and xs[i][1] == 4
    set_cell(xs, i)
    return 0

def set_cell_param(xs: mut ref List[List[Int]], i: Int, v: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1
    xs[i][0] = v
    return 0

def after_cell_param(xs: List[List[Int]], i: Int, v: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 1
    ensures xs[i][0] == v
    set_cell_param(xs, i, v)
    return 0

def set_replace(xs: mut ref List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    xs[i] = xs[j]
    return 0

def after_replace_sibling(xs: List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires xs[i].y == 3
    requires xs[j].y == 4
    ensures xs[i].y == 4
    set_replace(xs, i, j)
    return 0

def after_replace_old(xs: List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires xs[i].y == 3
    requires xs[j].y == 4
    ensures xs[i].y == 3
    set_replace(xs, i, j)
    return 0

def main():
    return
",
        );
        for function in [
            "after_sibling",
            "after_expr_sibling",
            "after_sibling_cell",
            "after_cell_param",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["after_replace_sibling", "after_replace_old"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should stay unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn propagates_initial_element_metadata_across_summaries() {
        let report = report_for(
            "struct Point:
    x: Int
    y: Int

def set_x(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].x = 7
    return 0

def wrapper_x(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    set_x(xs, i)
    return 0

def caller_wrapper(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires xs[i].y == 3
    ensures xs[i].x == 7 and xs[i].y == 3
    wrapper_x(xs, i)
    return 0

def set_y(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    xs[i].y = 8
    return 0

def wrapper_xy(xs: mut ref List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    set_x(xs, i)
    set_y(xs, i)
    return 0

def caller_wrapper_xy(xs: List[Point], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires xs[i].y == 3
    ensures xs[i].x == 7 and xs[i].y == 8
    wrapper_xy(xs, i)
    return 0

def set_cell(xs: mut ref List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    xs[i][0] = 5
    return 0

def wrapper_cell(xs: mut ref List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    set_cell(xs, i)
    return 0

def caller_wrapper_cell(xs: List[List[Int]], i: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires len(xs[i]) >= 2
    requires xs[i][1] == 4
    ensures xs[i][0] == 5 and xs[i][1] == 4
    wrapper_cell(xs, i)
    return 0

def set_replace(xs: mut ref List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    xs[i] = xs[j]
    return 0

def wrapper_replace(xs: mut ref List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    set_replace(xs, i, j)
    return 0

def caller_wrapper_replace(xs: List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires xs[i].y == 3
    requires xs[j].y == 4
    ensures xs[i].y == 4
    wrapper_replace(xs, i, j)
    return 0

def caller_wrapper_replace_old(xs: List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires xs[i].y == 3
    requires xs[j].y == 4
    ensures xs[i].y == 3
    wrapper_replace(xs, i, j)
    return 0

def replace_then_x(xs: mut ref List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    set_replace(xs, i, j)
    set_x(xs, i)
    return 0

def caller_replace_then_x(xs: List[Point], i: Int, j: Int) -> Int:
    requires i >= 0 and i < len(xs)
    requires j >= 0 and j < len(xs)
    requires xs[i].y == 3
    requires xs[j].y == 4
    ensures xs[i].y == 3
    replace_then_x(xs, i, j)
    return 0

def main():
    return
",
        );
        for function in ["caller_wrapper", "caller_wrapper_xy", "caller_wrapper_cell"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in [
            "caller_wrapper_replace",
            "caller_wrapper_replace_old",
            "caller_replace_then_x",
        ] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should stay unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn summarizes_mut_ref_nested_element_effects() {
        let report = report_for(
            "struct Point:\n    x: Int\n\ndef set_nested(xs: mut ref List[List[Int]]):\n    xs[0][1] = 7\n\ndef after_nested(xs: List[List[Int]]) -> Int:\n    ensures result == 7\n    set_nested(xs)\n    return xs[0][1]\n\ndef set_deep(xs: mut ref List[List[List[Int]]]):\n    xs[0][1][2] = 9\n\ndef after_deep(xs: List[List[List[Int]]]) -> Int:\n    ensures result == 9\n    set_deep(xs)\n    return xs[0][1][2]\n\ndef set_point(xs: mut ref List[Point]):\n    xs[0].x = 5\n\ndef after_point(xs: List[Point]) -> Int:\n    ensures result == 5\n    set_point(xs)\n    return xs[0].x\n\ndef after_nested_literal() -> Int:\n    ensures result == 7\n    xs = [[1, 2]]\n    set_nested(xs)\n    return xs[0][1]\n\ndef main():\n    return\n",
        );
        for function in [
            "after_nested",
            "after_deep",
            "after_point",
            "after_nested_literal",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
    }

    #[test]
    fn summarizes_mut_ref_nested_string_effects() {
        let report = report_for(
            "struct Label:\n    text: Str\n\ndef copy_nested_str(xs: mut ref List[List[Str]]):\n    xs[0][1] = xs[0][0].clone()\n\ndef after_nested_str_copy(xs: List[List[Str]]) -> Bool:\n    ensures result == True\n    copy_nested_str(xs)\n    return xs[0][1] == xs[0][0]\n\ndef copy_label_str(xs: mut ref List[Label]):\n    xs[0].text = xs[1].text.clone()\n\ndef after_label_copy(xs: List[Label]) -> Bool:\n    ensures result == True\n    copy_label_str(xs)\n    return xs[0].text == xs[1].text\n\ndef after_nested_str_literal() -> Bool:\n    ensures result == True\n    xs = [[\"a\", \"b\"]]\n    copy_nested_str(xs)\n    return xs[0][1] == xs[0][0]\n\ndef main():\n    return\n",
        );
        for function in [
            "after_nested_str_copy",
            "after_label_copy",
            "after_nested_str_literal",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
    }

    #[test]
    fn summarizes_mut_ref_struct_field_list_effects() {
        let report = report_for(
            "struct Bag:\n    items: List[Int]\n\nstruct Outer:\n    bag: Bag\n\ndef direct(b: Bag) -> Int:\n    ensures result == 5\n    c = b.clone()\n    c.items[0] = 5\n    return c.items[0]\n\ndef Bag.set_item(self: mut ref Bag):\n    self.items[0] = 7\n\ndef after_field_item(b: Bag) -> Int:\n    ensures result == 7\n    c = b\n    c.set_item()\n    return c.items[0]\n\ndef Bag.set_from_len(self: mut ref Bag):\n    self.items[0] = len(self.items)\n\ndef after_field_len(b: Bag) -> Int:\n    ensures result == len(b.items)\n    c = b\n    c.set_from_len()\n    return c.items[0]\n\ndef after_field_literal() -> Int:\n    ensures result == 7\n    c = Bag([1, 2])\n    c.set_item()\n    return c.items[0]\n\ndef Outer.set_item(self: mut ref Outer):\n    self.bag.items[0] = 9\n\ndef after_nested_field(o: Outer) -> Int:\n    ensures result == 9\n    c = o\n    c.set_item()\n    return c.bag.items[0]\n\ndef Bag.copy_elem(self: mut ref Bag):\n    self.items[0] = self.items[1]\n\ndef after_copy_elem(b: Bag) -> Int:\n    ensures result == b.items[1]\n    c = b.clone()\n    c.copy_elem()\n    return c.items[0]\n\ndef main():\n    return\n",
        );
        for function in [
            "direct",
            "after_field_item",
            "after_field_len",
            "after_field_literal",
            "after_nested_field",
            "after_copy_elem",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
    }

    #[test]
    fn substitutes_struct_field_paths() {
        let report = report_for(
            "struct Bag:\n    items: List[Int]\n\nstruct Names:\n    texts: List[Str]\n\nstruct Outer:\n    bag: Bag\n\ndef Bag.copy_elem(self: mut ref Bag):\n    self.items[0] = self.items[1]\n\ndef after_copy_elem(b: Bag) -> Int:\n    ensures result == b.items[1]\n    c = b.clone()\n    c.copy_elem()\n    return c.items[0]\n\ndef after_copy_literal() -> Int:\n    ensures result == 2\n    c = Bag([1, 2])\n    c.copy_elem()\n    return c.items[0]\n\ndef Outer.copy_elem(self: mut ref Outer):\n    self.bag.items[0] = self.bag.items[1]\n\ndef after_nested_copy(o: Outer) -> Int:\n    ensures result == o.bag.items[1]\n    c = o\n    c.copy_elem()\n    return c.bag.items[0]\n\ndef Names.copy_text(self: mut ref Names):\n    self.texts[0] = self.texts[1].clone()\n\ndef after_copy_text(n: Names) -> Bool:\n    ensures result == True\n    c = n.clone()\n    c.copy_text()\n    return c.texts[0] == n.texts[1]\n\ndef main():\n    return\n",
        );
        for function in [
            "after_copy_elem",
            "after_nested_copy",
            "after_copy_text",
            "after_copy_literal",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
    }

    #[test]
    fn resolves_constant_instantiated_symbolic_writes() {
        let report = report_for(
            "struct Bag:\n    items: List[Int]\n\ndef set_at(xs: mut ref List[Int], i: Int):\n    xs[i] = 5\n\ndef after_const_index(xs: List[Int]) -> Int:\n    ensures result == 5\n    set_at(xs, 0)\n    return xs[0]\n\ndef after_const_index_literal() -> Int:\n    ensures result == 5\n    xs = [1, 2]\n    set_at(xs, 0)\n    return xs[0]\n\ndef after_const_index_expr(xs: List[Int], n: Int) -> Int:\n    ensures result == 5\n    set_at(xs, n - n)\n    return xs[0]\n\ndef Bag.set_at(self: mut ref Bag, i: Int):\n    self.items[i] = 5\n\ndef after_bag_const(b: Bag) -> Int:\n    ensures result == 5\n    r = b\n    r.set_at(0)\n    return r.items[0]\n\ndef after_bag_literal() -> Int:\n    ensures result == 5\n    b = Bag([1, 2])\n    b.set_at(1)\n    return b.items[1]\n\ndef set_nested_at(xs: mut ref List[List[Int]], i: Int):\n    xs[0][i] = 7\n\ndef after_nested_const(xs: List[List[Int]]) -> Int:\n    ensures result == 7\n    set_nested_at(xs, 1)\n    return xs[0][1]\n\ndef after_nested_literal() -> Int:\n    ensures result == 7\n    xs = [[1, 2]]\n    set_nested_at(xs, 1)\n    return xs[0][1]\n\ndef after_nonconst_literal(i: Int) -> Int:\n    ensures result == 5\n    xs = [1, 2]\n    set_at(xs, i)\n    return xs[0]\n\ndef after_const_out_of_range() -> Int:\n    ensures result == 1\n    xs = [1, 2]\n    set_at(xs, 5)\n    return xs[0]\n\ndef after_negative_index() -> Int:\n    ensures result == 1\n    xs = [1, 2]\n    set_at(xs, 0 - 1)\n    return xs[0]\n\ndef main():\n    return\n",
        );
        for function in [
            "after_const_index",
            "after_const_index_literal",
            "after_const_index_expr",
            "after_bag_const",
            "after_bag_literal",
            "after_nested_const",
            "after_nested_literal",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in [
            "after_nonconst_literal",
            "after_const_out_of_range",
            "after_negative_index",
        ] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should stay unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn substitutes_literal_value_list_arguments() {
        let report = report_for(
            "struct Point:\n    x: Int\n    y: Int\n\ndef copy_first(xs: mut ref List[Int], ys: List[Int]):\n    xs[0] = ys[1]\n\ndef after_literal_value_arg() -> Int:\n    ensures result == 2\n    xs = [9, 8]\n    ys = [1, 2]\n    copy_first(xs, ys)\n    return xs[0]\n\ndef replace(xs: mut ref List[Int], ys: List[Int]):\n    xs = ys\n\ndef after_literal_replace() -> Bool:\n    ensures result == True\n    xs = [9]\n    ys = [1, 2]\n    replace(xs, ys)\n    return len(xs) == 2 and xs[1] == 2\n\ndef copy_point_x(xs: mut ref List[Int], ps: List[Point]):\n    xs[0] = ps[1].x\n\ndef after_literal_point_list() -> Int:\n    ensures result == 3\n    xs = [0]\n    ps = [Point(1, 2), Point(3, 4)]\n    copy_point_x(xs, ps)\n    return xs[0]\n\ndef copy_texts(xs: mut ref List[Str], ys: List[Str]):\n    xs[0] = ys[1].clone()\n\ndef after_literal_text_list() -> Bool:\n    ensures result == True\n    xs = [\"x\"]\n    ys = [\"a\", \"b\"]\n    copy_texts(xs, ys)\n    return xs[0] == \"b\"\n\ndef copy_nested(xs: mut ref List[Int], ys: List[List[Int]]):\n    xs[0] = ys[0][1]\n\ndef after_literal_nested_list() -> Int:\n    ensures result == 6\n    xs = [0]\n    ys = [[5, 6], [7, 8]]\n    copy_nested(xs, ys)\n    return xs[0]\n\ndef out_of_range(xs: mut ref List[Int], ys: List[Int]):\n    xs[0] = ys[5]\n\ndef after_literal_out_of_range() -> Int:\n    ensures result == 0\n    xs = [0]\n    ys = [1, 2]\n    out_of_range(xs, ys)\n    return xs[0]\n\ndef main():\n    return\n",
        );
        for function in [
            "after_literal_value_arg",
            "after_literal_replace",
            "after_literal_point_list",
            "after_literal_text_list",
            "after_literal_nested_list",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let clause = clause(&report, "after_literal_out_of_range");
        assert_eq!(clause.verdict, Verdict::Unknown);
        assert_eq!(
            clause.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn substitutes_value_parameter_struct_fields() {
        let report = report_for(
            "struct Point:\n    x: Int\n    y: Int\n\nstruct Inner:\n    value: Int\n\nstruct Outer:\n    inner: Inner\n    flag: Bool\n    text: Str\n    items: List[Int]\n\nstruct Bag:\n    items: List[Int]\n\ndef Point.copy_from(self: mut ref Point, q: Point):\n    self.x = q.y\n\ndef after_symbolic(p: Point, q: Point) -> Int:\n    ensures result == q.y\n    r = p\n    r.copy_from(q)\n    return r.x\n\ndef after_literal_point() -> Int:\n    ensures result == 4\n    p = Point(1, 2)\n    q = Point(3, 4)\n    p.copy_from(q)\n    return p.x\n\ndef Point.add_ref(self: mut ref Point, other: ref Point):\n    self.x = self.x + other.x\n\ndef after_ref_param(p: Point, q: Point) -> Int:\n    ensures result == p.x + q.x\n    r = p\n    r.add_ref(q)\n    return r.x\n\ndef Point.copy_sum(self: mut ref Point, a: Point, b: Point):\n    self.x = a.x + b.y\n\ndef after_multi(p: Point, a: Point, b: Point) -> Int:\n    ensures result == a.x + b.y\n    r = p\n    r.copy_sum(a, b)\n    return r.x\n\ndef Outer.copy_from(self: mut ref Outer, q: Outer):\n    self.inner.value = q.inner.value\n    self.flag = q.flag\n    self.text = q.text.clone()\n    self.items[0] = q.items[1]\n\ndef after_symbolic_outer(o: Outer, q: Outer) -> Bool:\n    ensures result == True\n    r = o.clone()\n    r.copy_from(q.clone())\n    return r.inner.value == q.inner.value and r.flag == q.flag and r.text == q.text and r.items[0] == q.items[1]\n\ndef after_literal_outer() -> Int:\n    ensures result == 3\n    p = Outer(Inner(1), True, \"a\", [1, 2])\n    q = Outer(Inner(3), False, \"b\", [5, 6])\n    p.copy_from(q)\n    return p.inner.value\n\ndef Bag.copy_all(self: mut ref Bag, q: Bag):\n    self.items = q.items.clone()\n\ndef after_copy_all(b: Bag, q: Bag) -> Int:\n    ensures result == q.items[1]\n    r = b\n    r.copy_all(q)\n    return r.items[1]\n\ndef after_copy_all_literal() -> Int:\n    ensures result == 6\n    b = Bag([1])\n    q = Bag([5, 6])\n    b.copy_all(q)\n    return b.items[1]\n\nstruct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> None:\n    target = target + self.v\n\ndef after_reverse_inplace() -> Int:\n    ensures result == 4\n    a = Acc(2)\n    n = 2\n    n += a\n    return n\n\nenum Wrap:\n    Has(Int)\n    Empty\n\ndef Point.from_wrap(self: mut ref Point, w: Wrap):\n    match w:\n        case Wrap.Has(v):\n            self.x = v\n        case Wrap.Empty:\n            self.x = 0\n\ndef after_wrap(p: Point, w: Wrap) -> Int:\n    ensures result >= 0\n    r = p\n    r.from_wrap(w)\n    return r.x\n\ndef main():\n    return\n",
        );
        for function in [
            "after_symbolic",
            "after_literal_point",
            "after_ref_param",
            "after_multi",
            "after_symbolic_outer",
            "after_literal_outer",
            "after_copy_all",
            "after_copy_all_literal",
            "after_reverse_inplace",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "after_wrap").verdict, Verdict::Failed);
    }

    #[test]
    fn instantiates_pure_return_templates() {
        let report = report_for(
            "enum Maybe:\n    None\n    Some(Int)\n\nstruct Point:\n    x: Int\n    y: Int\n\ndef make_point() -> Point:\n    return Point(1, 2)\n\ndef id_int(x: Int) -> Int:\n    return x\n\ndef add_one(x: Int) -> Int:\n    return x + 1\n\ndef id_list(xs: List[Int]) -> List[Int]:\n    return xs\n\ndef id_point(p: Point) -> Point:\n    return p\n\ndef id_maybe(w: Maybe) -> Maybe:\n    return w\n\ndef pick(x: Int) -> Int:\n    if x > 0:\n        return 1\n    return 2\n\ndef via_call() -> Int:\n    ensures result == 1\n    p = make_point()\n    return p.x\n\ndef via_id(x: Int) -> Int:\n    ensures result == x\n    return id_int(x)\n\ndef via_nested(x: Int) -> Int:\n    ensures result == x + 2\n    return add_one(add_one(x))\n\ndef via_literal_list() -> Int:\n    ensures result == 2\n    xs = [1, 2]\n    ys = id_list(xs)\n    return ys[1]\n\ndef via_list_alias(xs: List[Int]) -> Int:\n    ensures result == xs[0]\n    ys = id_list(xs.clone())\n    return ys[0]\n\ndef via_struct(p: Point) -> Int:\n    ensures result == p.x\n    q = id_point(p.clone())\n    return q.x\n\ndef via_enum(w: Maybe) -> Int:\n    ensures result == 0\n    r = id_maybe(w.clone())\n    match w:\n        case Maybe.Some(v):\n            match r:\n                case Maybe.Some(u):\n                    return u - v\n                case Maybe.None:\n                    return 0\n        case Maybe.None:\n            return 0\n\ndef wrong_id(x: Int, y: Int) -> Int:\n    ensures result == y\n    return id_int(x)\n\ndef pick_str(s: Str) -> Int:\n    if s == \"a\":\n        return 1\n    return 2\n\ndef wrong_pick(x: Int) -> Int:\n    ensures result == 1\n    return pick(x)\n\ndef wrong_pick_str(s: Str) -> Int:\n    ensures result == 1\n    return pick_str(s)\n\ndef main():\n    return\n",
        );
        for function in [
            "via_call",
            "via_id",
            "via_nested",
            "via_literal_list",
            "via_list_alias",
            "via_struct",
            "via_enum",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "wrong_id").verdict,
            Verdict::Failed,
            "exact return templates report genuine failures"
        );
        let wrong_pick = clause(&report, "wrong_pick");
        assert_eq!(
            wrong_pick.verdict,
            Verdict::Failed,
            "branch return cases refute impossible postconditions"
        );
        assert_eq!(
            wrong_pick.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
        let wrong_pick_str = clause(&report, "wrong_pick_str");
        assert_eq!(
            wrong_pick_str.verdict,
            Verdict::Unknown,
            "branching returns with opaque conditions stay unknown"
        );
        assert_eq!(
            wrong_pick_str.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_branching_return_summaries() {
        let report = report_for(
            "import prelude\n\ndef sign(x: Int) -> Int:\n    if x > 0:\n        return 1\n    if x < 0:\n        return 0 - 1\n    return 0\n\ndef choose(flag: Bool, a: Int, b: Int) -> Int:\n    if flag:\n        return a\n    return b\n\ndef min_le_left(a: Int, b: Int) -> Int:\n    ensures result <= a\n    return min(a, b)\n\ndef max_ge_right(a: Int, b: Int) -> Int:\n    ensures result >= b\n    return max(a, b)\n\ndef abs_nonneg(x: Int) -> Int:\n    ensures result >= 0\n    return abs(x)\n\ndef sign_pos(x: Int) -> Int:\n    requires x > 0\n    ensures result == 1\n    return sign(x)\n\ndef choose_true(flag: Bool, a: Int, b: Int) -> Int:\n    requires flag == True\n    ensures result == a\n    return choose(flag, a, b)\n\ndef sign_wrong(x: Int) -> Int:\n    requires x > 0\n    ensures result == 0\n    return sign(x)\n\ndef choose_wrong(flag: Bool, a: Int, b: Int) -> Int:\n    requires flag == True\n    ensures result == b\n    return choose(flag, a, b)\n\ndef abs_wrong(x: Int) -> Int:\n    ensures result >= 1\n    return abs(x)\n\ndef main():\n    return\n",
        );
        for function in [
            "min_le_left",
            "max_ge_right",
            "abs_nonneg",
            "sign_pos",
            "choose_true",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["sign_wrong", "choose_wrong", "abs_wrong"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Failed,
                "{function} should be refuted"
            );
            assert_eq!(
                clause.provenance.rules,
                vec![ProofRule::LinearIntBoolSolver]
            );
        }
    }

    #[test]
    fn models_branching_mut_ref_effect_summaries() {
        let report = report_for(
            "struct Point:\n    x: Int\n\ndef bump_cond(x: mut ref Int, c: Bool):\n    if c:\n        x = x + 1\n    else:\n        x = x + 2\n\ndef use_true(x: Int, c: Bool) -> Int:\n    requires c == True\n    ensures result == x + 1\n    y = x\n    bump_cond(y, c)\n    return y\n\ndef use_false(x: Int, c: Bool) -> Int:\n    requires c == False\n    ensures result == x + 2\n    y = x\n    bump_cond(y, c)\n    return y\n\ndef use_wrong(x: Int, c: Bool) -> Int:\n    ensures result == x\n    y = x\n    bump_cond(y, c)\n    return y\n\ndef pick_str(s: Str, x: mut ref Int):\n    if s == \"a\":\n        x = x + 1\n    else:\n        x = x + 2\n\ndef use_str_unknown(s: Str, x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    pick_str(s, y)\n    return y\n\ndef bump_point(p: mut ref Point, c: Bool):\n    if c:\n        p.x = p.x + 1\n    else:\n        p.x = p.x + 2\n\ndef use_point(p: Point, c: Bool) -> Int:\n    requires c == True\n    ensures result == p.x + 1\n    q = p\n    bump_point(q, c)\n    return q.x\n\ndef branch_list(xs: mut ref List[Int], c: Bool):\n    if c:\n        xs = [1, 2]\n    else:\n        xs = [3, 4]\n\ndef use_list_elem(xs: List[Int], c: Bool) -> Int:\n    requires c == True\n    ensures result == 1\n    ys = xs.clone()\n    branch_list(ys, c)\n    return ys[0]\n\ndef use_list_wrong(xs: List[Int], c: Bool) -> Int:\n    requires c == True\n    ensures result == 3\n    ys = xs.clone()\n    branch_list(ys, c)\n    return ys[0]\n\ndef branch_str(s: mut ref Str, c: Bool):\n    if c:\n        s = \"ab\"\n    else:\n        s = \"cd\"\n\ndef use_str(s: Str, c: Bool) -> Int:\n    requires c == True\n    ensures result == 2\n    t = s.clone()\n    branch_str(t, c)\n    return len(t)\n\nstruct Pair:\n    a: Int\n    b: Int\n\ndef swap_cond(x: mut ref Int, y: mut ref Int, c: Bool):\n    if c:\n        tmp = x\n        x = y\n        y = tmp\n    else:\n        x = x + 1\n\ndef use_swap_true(x: Int, y: Int, c: Bool) -> Int:\n    requires c == True\n    ensures result == y\n    a = x\n    b = y\n    swap_cond(a, b, c)\n    return a\n\ndef use_swap_false(x: Int, y: Int, c: Bool) -> Int:\n    requires c == False\n    ensures result == y\n    a = x\n    b = y\n    swap_cond(a, b, c)\n    return a\n\ndef main():\n    return\n",
        );
        for function in [
            "use_true",
            "use_false",
            "use_point",
            "use_list_elem",
            "use_str",
            "use_swap_true",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["use_wrong", "use_list_wrong", "use_swap_false"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Failed,
                "{function} should be refuted"
            );
            assert_eq!(
                clause.provenance.rules,
                vec![ProofRule::LinearIntBoolSolver]
            );
        }
        let unknown = clause(&report, "use_str_unknown");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_struct_field_branch_conditions_in_summaries() {
        let report = report_for(
            "import prelude\n\nstruct Point:\n    x: Int\n    on: Bool\n\ndef bump_if_less(x: mut ref Int, p: Point):\n    if x < p.x:\n        x = p.x\n\ndef post_bump_less(p: Point, x: Int) -> Int:\n    requires x < p.x\n    ensures result == p.x\n    y = x\n    bump_if_less(y, p)\n    return y\n\ndef post_bump_less_wrong(p: Point, x: Int) -> Int:\n    ensures result == x\n    y = x\n    bump_if_less(y, p)\n    return y\n\ndef flip_if_on(flag: mut ref Bool, p: Point):\n    if p.on:\n        flag = not flag\n\ndef post_flip_on(p: Point, f: Bool) -> Bool:\n    requires p.on == True\n    ensures result != f\n    g = f\n    flip_if_on(g, p)\n    return g\n\ndef bump_if_list(x: mut ref Int, xs: List[Int]):\n    if xs[0] > 0:\n        x = x + 1\n\ndef post_literal_list(x: Int) -> Int:\n    ensures result == x + 1\n    xs = [1, 2]\n    y = x\n    bump_if_list(y, xs)\n    return y\n\ndef min_point(p: Point, q: Point) -> Point:\n    if p.x < q.x:\n        return p\n    return q\n\ndef use_min_point(p: Point, q: Point) -> Int:\n    ensures result == min(p.x, q.x)\n    r = min_point(p, q)\n    return r.x\n\ndef main():\n    return\n",
        );
        for function in [
            "post_bump_less",
            "post_flip_on",
            "post_literal_list",
            "use_min_point",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let wrong = clause(&report, "post_bump_less_wrong");
        assert_eq!(wrong.verdict, Verdict::Failed);
        assert_eq!(wrong.provenance.rules, vec![ProofRule::LinearIntBoolSolver]);
    }

    #[test]
    fn models_enum_discriminant_branch_conditions_in_summaries() {
        let report = report_for(
            "import prelude\n\nenum Shape:\n    Circle(Int)\n    Empty\n\nstruct Box:\n    m: Shape\n    x: Int\n\ndef is_empty(s: Shape) -> Bool:\n    match s:\n        case Shape.Circle(r):\n            return False\n        case Shape.Empty:\n            return True\n\ndef is_empty_known() -> Bool:\n    ensures result == True\n    s = Shape.Empty\n    return is_empty(s)\n\ndef is_empty_circle() -> Bool:\n    ensures result == False\n    s = Shape.Circle(3)\n    return is_empty(s)\n\ndef is_empty_wrong() -> Bool:\n    ensures result == True\n    s = Shape.Circle(3)\n    return is_empty(s)\n\ndef is_empty_narrowed(s: Shape) -> Bool:\n    ensures result == True\n    match s:\n        case Shape.Empty:\n            return is_empty(s)\n        case Shape.Circle(r):\n            return True\n\ndef bump_if_empty(s: mut ref Shape, x: mut ref Int):\n    match s:\n        case Shape.Circle(r):\n            return\n        case Shape.Empty:\n            x = x + 1\n\ndef post_bump_known(x: Int) -> Int:\n    ensures result == x + 1\n    y = x\n    s = Shape.Empty\n    bump_if_empty(s, y)\n    return y\n\ndef post_bump_noop(x: Int) -> Int:\n    ensures result == x\n    y = x\n    s = Shape.Circle(1)\n    bump_if_empty(s, y)\n    return y\n\ndef post_bump_unknown(s: Shape, x: Int) -> Int:\n    requires x < 100\n    ensures result >= x\n    y = x\n    bump_if_empty(s, y)\n    return y\n\ndef opt_empty(o: Option[Int]) -> Bool:\n    match o:\n        case Some(v):\n            return False\n        case None:\n            return True\n\ndef opt_known() -> Bool:\n    ensures result == True\n    return opt_empty(None)\n\ndef opt_some() -> Bool:\n    ensures result == False\n    return opt_empty(Some(4))\n\ndef classify(r: Result[Int, Int]) -> Int:\n    match r:\n        case Ok(v):\n            return 1\n        case Err(e):\n            return 2\n\ndef classify_known() -> Int:\n    ensures result == 2\n    return classify(Err(7))\n\ndef classify_range(r: Result[Int, Int]) -> Int:\n    ensures result >= 1\n    return classify(r)\n\ndef box_empty(b: Box) -> Bool:\n    match b.m:\n        case Shape.Circle(r):\n            return False\n        case Shape.Empty:\n            return True\n\ndef box_known() -> Bool:\n    ensures result == True\n    b = Box(Shape.Empty, 0)\n    return box_empty(b)\n\ndef box_narrowed(b: Box) -> Bool:\n    ensures result == True\n    match b.m:\n        case Shape.Empty:\n            return box_empty(b)\n        case Shape.Circle(r):\n            return True\n\ndef main():\n    return\n",
        );
        for function in [
            "is_empty_known",
            "is_empty_circle",
            "is_empty_narrowed",
            "post_bump_known",
            "post_bump_noop",
            "post_bump_unknown",
            "opt_known",
            "opt_some",
            "classify_known",
            "classify_range",
            "box_known",
            "box_narrowed",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let wrong = clause(&report, "is_empty_wrong");
        assert_eq!(wrong.verdict, Verdict::Failed);
        assert_eq!(wrong.provenance.rules, vec![ProofRule::LinearIntBoolSolver]);
    }

    #[test]
    fn models_string_equality_branch_conditions_in_summaries() {
        let report = report_for(
            "import prelude\n\ndef pick(s: Str) -> Int:\n    if s == \"a\":\n        return 1\n    if s == \"b\":\n        return 2\n    return 3\n\ndef pick_range(s: Str) -> Int:\n    ensures result >= 1 and result <= 3\n    return pick(s.clone())\n\ndef pick_wrong(s: Str) -> Int:\n    ensures result == 1\n    return pick(s.clone())\n\ndef pick_req(s: Str) -> Int:\n    requires s == \"a\"\n    ensures result == 1\n    return pick(s.clone())\n\ndef pick_req_wrong(s: Str) -> Int:\n    requires s == \"b\"\n    ensures result == 1\n    return pick(s.clone())\n\ndef pick_b() -> Int:\n    ensures result == 2\n    return pick(\"b\")\n\ndef pick_wrong_literal() -> Int:\n    ensures result == 1\n    return pick(\"b\")\n\ndef bump_if_a(x: mut ref Int, s: Str):\n    if s == \"a\":\n        x = x + 1\n\ndef bump_range(x: Int, s: Str) -> Int:\n    requires x < 100\n    ensures result >= x\n    y = x\n    bump_if_a(y, s.clone())\n    return y\n\ndef bump_req(x: Int, s: Str) -> Int:\n    requires s == \"a\" and x < 100\n    ensures result == x + 1\n    y = x\n    bump_if_a(y, s.clone())\n    return y\n\ndef bump_lit(x: Int) -> Int:\n    requires x < 100\n    ensures result == x + 1\n    y = x\n    bump_if_a(y, \"a\")\n    return y\n\ndef concat_if(x: mut ref Int, s: Str):\n    if s + \"!\" == \"a!\":\n        x = x + 1\n\ndef concat_req(x: Int, s: Str) -> Int:\n    requires s == \"a\" and x < 100\n    ensures result == x + 1\n    y = x\n    concat_if(y, s.clone())\n    return y\n\ndef main():\n    return\n",
        );
        for function in [
            "pick_range",
            "pick_req",
            "pick_b",
            "bump_range",
            "bump_req",
            "bump_lit",
            "concat_req",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let wrong_literal = clause(&report, "pick_wrong_literal");
        assert_eq!(wrong_literal.verdict, Verdict::Failed);
        assert_eq!(
            wrong_literal.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
        for function in ["pick_wrong", "pick_req_wrong"] {
            let unknown = clause(&report, function);
            assert_eq!(unknown.verdict, Verdict::Unknown);
            assert_eq!(
                unknown.provenance.unknown_causes,
                vec![UnknownCause::OpaqueStringContent]
            );
        }
    }

    #[test]
    fn models_string_field_branch_conditions_in_summaries() {
        let report = report_for(
            "import prelude\n\nstruct Box:\n    name: Str\n    n: Int\n\ndef pick_box(b: Box) -> Int:\n    if b.name == \"a\":\n        return 1\n    return 2\n\ndef pick_box_req(b: Box) -> Int:\n    requires b.name == \"a\"\n    ensures result == 1\n    return pick_box(b.clone())\n\ndef pick_box_lit() -> Int:\n    ensures result == 1\n    b = Box(\"a\", 0)\n    return pick_box(b)\n\ndef pick_box_wrong(b: Box) -> Int:\n    ensures result == 1\n    return pick_box(b.clone())\n\ndef pick_box_wrong_lit() -> Int:\n    ensures result == 1\n    b = Box(\"b\", 0)\n    return pick_box(b)\n\ndef pick_first(xs: List[Str]) -> Int:\n    if xs[0] == \"a\":\n        return 1\n    return 2\n\ndef pick_first_req(xs: List[Str]) -> Int:\n    requires len(xs) >= 1 and xs[0] == \"a\"\n    ensures result == 1\n    return pick_first(xs.clone())\n\ndef pick_first_lit() -> Int:\n    ensures result == 1\n    xs = [\"a\", \"b\"]\n    return pick_first(xs)\n\ndef pick_first_wrong_lit() -> Int:\n    ensures result == 1\n    xs = [\"b\", \"a\"]\n    return pick_first(xs)\n\ndef bump_box(b: mut ref Box, x: mut ref Int):\n    if b.name == \"a\":\n        x = x + 1\n\ndef bump_box_req(b: Box, x: Int) -> Int:\n    requires b.name == \"a\" and x < 100\n    ensures result == x + 1\n    y = x\n    c = b.clone()\n    bump_box(c, y)\n    return y\n\ndef bump_box_lit(x: Int) -> Int:\n    requires x < 100\n    ensures result == x + 1\n    y = x\n    b = Box(\"a\", 0)\n    bump_box(b, y)\n    return y\n\ndef main():\n    return\n",
        );
        for function in [
            "pick_box_req",
            "pick_box_lit",
            "pick_first_req",
            "pick_first_lit",
            "bump_box_req",
            "bump_box_lit",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["pick_box_wrong_lit", "pick_first_wrong_lit"] {
            let wrong = clause(&report, function);
            assert_eq!(wrong.verdict, Verdict::Failed);
            assert_eq!(wrong.provenance.rules, vec![ProofRule::LinearIntBoolSolver]);
        }
        let unknown = clause(&report, "pick_box_wrong");
        assert_eq!(unknown.verdict, Verdict::Unknown);
        assert_eq!(
            unknown.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
    }

    #[test]
    fn models_enum_payload_branch_conditions_in_summaries() {
        let report = report_for(
            "import prelude\n\nenum Maybe:\n    None\n    Some(Int)\n\nenum Flag:\n    Off\n    On(Bool)\n\ndef pick_payload(m: Maybe) -> Int:\n    match m:\n        case Maybe.Some(v):\n            return v\n        case Maybe.None:\n            return 0\n\ndef payload_lit() -> Int:\n    ensures result == 1\n    m = Maybe.Some(1)\n    return pick_payload(m)\n\ndef pick_payload_cond(m: Maybe) -> Int:\n    match m:\n        case Maybe.Some(v):\n            if v == 1:\n                return 10\n            return 20\n        case Maybe.None:\n            return 30\n\ndef payload_cond_other() -> Int:\n    ensures result == 20\n    m = Maybe.Some(2)\n    return pick_payload_cond(m)\n\ndef payload_cond_wrong() -> Int:\n    ensures result == 10\n    m = Maybe.Some(2)\n    return pick_payload_cond(m)\n\ndef pick_flag(f: Flag) -> Int:\n    match f:\n        case Flag.On(b):\n            if b:\n                return 1\n            return 2\n        case Flag.Off:\n            return 0\n\ndef flag_false_probe() -> Int:\n    ensures result == 2\n    f = Flag.On(False)\n    return pick_flag(f)\n\ndef bump_payload_cond(m: Maybe, x: mut ref Int):\n    match m:\n        case Maybe.Some(v):\n            if v == 1:\n                x = x + 1\n            else:\n                x = x + 2\n        case Maybe.None:\n            return\n\ndef bump_payload_lit() -> Int:\n    ensures result == 1\n    y = 0\n    m = Maybe.Some(1)\n    bump_payload_cond(m, y)\n    return y\n\ndef bump_payload_wrong() -> Int:\n    ensures result == 3\n    y = 0\n    m = Maybe.Some(1)\n    bump_payload_cond(m, y)\n    return y\n\ndef pick_nested_enum(w: (Maybe, Int)) -> Int:\n    match w.0:\n        case Maybe.Some(v):\n            if v == 1:\n                return 1\n            return 2\n        case Maybe.None:\n            return 3\n\ndef nested_enum_lit() -> Int:\n    ensures result == 1\n    w = (Maybe.Some(1), 0)\n    return pick_nested_enum(w)\n\ndef main():\n    return\n",
        );
        for function in [
            "payload_lit",
            "payload_cond_other",
            "flag_false_probe",
            "bump_payload_lit",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["payload_cond_wrong", "bump_payload_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
        assert_eq!(clause(&report, "nested_enum_lit").verdict, Verdict::Proved);
    }

    #[test]
    fn preserves_equality_branch_guards_in_summaries() {
        let report = report_for(
            "import prelude\n\ndef pick(x: Int) -> Int:\n    if x == 1:\n        return 1\n    return 2\n\ndef pick_lit_wrong() -> Int:\n    ensures result == 1\n    return pick(2)\n\ndef pick_lit_right() -> Int:\n    ensures result == 2\n    return pick(2)\n\ndef pick_param_wrong(x: Int) -> Int:\n    ensures result == 1\n    return pick(x)\n\ndef pick_requires(x: Int) -> Int:\n    requires x == 1\n    ensures result == 1\n    return pick(x)\n\ndef main():\n    return\n",
        );
        for function in ["pick_lit_right", "pick_requires"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["pick_lit_wrong", "pick_param_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
    }

    #[test]
    fn models_nested_enum_payload_branch_conditions_in_summaries() {
        let report = report_for(
            "import prelude\n\nenum Maybe:\n    None\n    Some(Int)\n\nstruct Box:\n    m: Maybe\n    tag: Str\n\ndef pick_field_payload(b: Box) -> Int:\n    match b.m:\n        case Maybe.Some(v):\n            if v == 1:\n                return 1\n            return 2\n        case Maybe.None:\n            return 0\n\ndef field_lit() -> Int:\n    ensures result == 1\n    b = Box(Maybe.Some(1), \"x\")\n    return pick_field_payload(b)\n\ndef field_wrong() -> Int:\n    ensures result == 1\n    b = Box(Maybe.Some(5), \"x\")\n    return pick_field_payload(b)\n\ndef bump_field_payload(b: Box, x: mut ref Int):\n    match b.m:\n        case Maybe.Some(v):\n            if v == 1:\n                x = x + 1\n        case Maybe.None:\n            return\n\ndef bump_field_lit() -> Int:\n    ensures result == 1\n    y = 0\n    b = Box(Maybe.Some(1), \"x\")\n    bump_field_payload(b, y)\n    return y\n\ndef pick_list_payload(xs: List[Maybe]) -> Int:\n    match xs[0]:\n        case Maybe.Some(v):\n            if v == 1:\n                return 1\n            return 2\n        case Maybe.None:\n            return 0\n\ndef list_lit() -> Int:\n    ensures result == 1\n    xs = [Maybe.Some(1)]\n    return pick_list_payload(xs)\n\ndef list_wrong() -> Int:\n    ensures result == 1\n    xs = [Maybe.Some(5)]\n    return pick_list_payload(xs)\n\ndef pick_tuple_payload(w: (Maybe, Int)) -> Int:\n    match w.0:\n        case Maybe.Some(v):\n            if v == 1:\n                return 1\n            return 2\n        case Maybe.None:\n            return 0\n\ndef tuple_lit() -> Int:\n    ensures result == 1\n    w = (Maybe.Some(1), 0)\n    return pick_tuple_payload(w)\n\ndef tuple_wrong() -> Int:\n    ensures result == 1\n    w = (Maybe.Some(4), 0)\n    return pick_tuple_payload(w)\n\ndef pick_symbolic_list_payload(xs: List[Maybe], i: Int) -> Int:\n    requires len(xs) >= 1 and i >= 0 and i < len(xs)\n    match xs[i]:\n        case Maybe.Some(v):\n            if v == 1:\n                return 1\n            return 2\n        case Maybe.None:\n            return 0\n\ndef symbolic_list_lit() -> Int:\n    ensures result == 1\n    xs = [Maybe.Some(1)]\n    return pick_symbolic_list_payload(xs, 0)\n\ndef main():\n    return\n",
        );
        for function in ["field_lit", "bump_field_lit", "list_lit", "tuple_lit"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["field_wrong", "list_wrong", "tuple_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
        let symbolic = clause(&report, "symbolic_list_lit");
        assert_eq!(symbolic.verdict, Verdict::Unknown);
        assert_eq!(
            symbolic.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_nested_enum_symbolic_index_reads() {
        let report = report_for(
            "import prelude\n\nenum Wrap:\n    Has(Int)\n    Empty\n\ndef nested_exact(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 1 or result == 3 or result == 0\n    xs = [[Wrap.Has(1), Wrap.Empty], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef nested_constrained(i: Int, j: Int) -> Int:\n    requires i == 0 and j == 0\n    ensures result == 1\n    xs = [[Wrap.Has(1), Wrap.Empty], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef nested_wrong_value(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 2\n    xs = [[Wrap.Has(1), Wrap.Empty], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef nested_wrong_claim(i: Int, j: Int) -> Int:\n    requires i == 0 and j == 1\n    ensures result == 1\n    xs = [[Wrap.Has(1), Wrap.Empty], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef main():\n    return\n",
        );
        for function in ["nested_exact", "nested_constrained"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["nested_wrong_value", "nested_wrong_claim"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
    }

    #[test]
    fn models_payload_free_nested_enum_symbolic_index_reads() {
        let report = report_for(
            "import prelude\n\nenum Wrap:\n    Has(Int)\n    Empty\n\nenum Color:\n    Red\n    Green\n\ndef nested_color(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 0 or result == 1\n    xs = [[Color.Red, Color.Green], [Color.Green, Color.Red]]\n    match xs[i][j]:\n        case Color.Red:\n            return 0\n        case Color.Green:\n            return 1\n\ndef nested_color_exact(i: Int, j: Int) -> Int:\n    requires i == 0 and j == 1\n    ensures result == 1\n    xs = [[Color.Red, Color.Green], [Color.Green, Color.Red]]\n    match xs[i][j]:\n        case Color.Red:\n            return 0\n        case Color.Green:\n            return 1\n\ndef nested_empty_slot(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 0\n    xs = [[Wrap.Empty, Wrap.Has(1)], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][0]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef nested_empty_all(i: Int, j: Int) -> Int:\n    requires i >= 0 and i < 2 and j >= 0 and j < 2\n    ensures result == 0\n    xs = [[Wrap.Empty, Wrap.Empty], [Wrap.Empty, Wrap.Empty]]\n    match xs[i][j]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef nested_empty_slot_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 1\n    xs = [[Wrap.Empty, Wrap.Has(1)], [Wrap.Empty, Wrap.Has(3)]]\n    match xs[i][0]:\n        case Wrap.Has(v):\n            return v\n        case Wrap.Empty:\n            return 0\n\ndef nested_color_wrong(i: Int, j: Int) -> Int:\n    requires i == 0 and j == 1\n    ensures result == 0\n    xs = [[Color.Red, Color.Green], [Color.Green, Color.Red]]\n    match xs[i][j]:\n        case Color.Red:\n            return 0\n        case Color.Green:\n            return 1\n\ndef main():\n    return\n",
        );
        for function in [
            "nested_color",
            "nested_color_exact",
            "nested_empty_slot",
            "nested_empty_all",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["nested_empty_slot_wrong", "nested_color_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
    }

    #[test]
    fn models_reverse_operator_calls_through_summaries() {
        let report = report_for(
            "struct Wrap:\n    v: Int\n\ndef Wrap.op_radd(self: Wrap, left: Int) -> Int:\n    return self.v + left\n\ndef Wrap.op_rmul(self: Wrap, left: Int) -> Int:\n    if left > 0:\n        return self.v * left\n    return 0\n\ndef add_reverse(w: Wrap) -> Int:\n    ensures result == w.v + 1\n    return 1 + w\n\ndef literal_reverse() -> Int:\n    ensures result == 2\n    return 1 + Wrap(1)\n\ndef wrong_reverse(w: Wrap) -> Int:\n    ensures result == w.v + 2\n    return 1 + w\n\ndef branching_reverse(w: Wrap) -> Int:\n    ensures result >= 0\n    return 2 * w\n\ndef main():\n    return\n",
        );
        for function in ["add_reverse", "literal_reverse"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "wrong_reverse").verdict,
            Verdict::Failed,
            "exact reverse call templates report genuine failures"
        );
        let branching = clause(&report, "branching_reverse");
        assert_eq!(
            branching.verdict,
            Verdict::Unknown,
            "branching reverse results stay unknown"
        );
        assert_eq!(
            branching.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_short_circuit_operator_calls_through_summaries() {
        let report = report_for(
            "struct Gate:\n    open: Bool\n\ndef Gate.op_and(self: ref Gate, other: Bool) -> Bool:\n    return self.open and other\n\ndef Gate.op_or(self: ref Gate, other: Bool) -> Bool:\n    return self.open or other\n\ndef Gate.op_rand(self: ref Gate, left: Bool) -> Bool:\n    return left and self.open\n\ndef Gate.op_ror(self: ref Gate, left: Bool) -> Bool:\n    return left or self.open\n\ndef forward_decisive_false(g: Gate) -> Bool:\n    ensures result == False\n    return g and False\n\ndef forward_decisive_true(g: Gate) -> Bool:\n    ensures result == True\n    return g or True\n\ndef forward_method(g: Gate) -> Bool:\n    requires g.open == True\n    ensures result == True\n    return g and True\n\ndef forward_symbolic(g: Gate, other: Bool) -> Bool:\n    ensures result == (g.open and other)\n    return g and other\n\ndef reverse_decisive_false(g: Gate) -> Bool:\n    ensures result == False\n    return False and g\n\ndef reverse_decisive_true(g: Gate) -> Bool:\n    ensures result == True\n    return True or g\n\ndef reverse_method(g: Gate) -> Bool:\n    requires g.open == True\n    ensures result == True\n    return True and g\n\ndef reverse_symbolic(g: Gate, left: Bool) -> Bool:\n    ensures result == (left and g.open)\n    return left and g\n\ndef forward_wrong(g: Gate) -> Bool:\n    ensures result == True\n    return g and True\n\nstruct BranchGate:\n    open: Bool\n\ndef BranchGate.op_and(self: ref BranchGate, other: Bool) -> Bool:\n    if self.open:\n        return other\n    return False\n\ndef forward_branching(g: BranchGate, other: Bool) -> Bool:\n    ensures result == True\n    return g and other\n\nstruct Odd:\n    open: Bool\n\ndef Odd.op_and(self: ref Odd, other: Bool) -> Bool:\n    requires self.open == True\n    return other\n\ndef odd_contract(g: Odd, other: Bool) -> Bool:\n    ensures result == True\n    return g and other\n\ndef main():\n    return\n",
        );
        for function in [
            "forward_decisive_false",
            "forward_decisive_true",
            "forward_method",
            "forward_symbolic",
            "reverse_decisive_false",
            "reverse_decisive_true",
            "reverse_method",
            "reverse_symbolic",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "forward_wrong").verdict,
            Verdict::Failed,
            "modeled short-circuit results expose genuine failures"
        );
        let branching = clause(&report, "forward_branching");
        assert_eq!(branching.verdict, Verdict::Failed);
        assert_eq!(
            branching.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
        let contract = clause(&report, "odd_contract");
        assert_eq!(
            contract.verdict,
            Verdict::Unknown,
            "operator methods with contracts stay out of fragment"
        );
        assert_eq!(
            contract.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn havocs_loop_call_mutated_locals() {
        let report = report_for(
            "struct Counter:\n    n: Int\n\ndef inc(x: mut ref Int):\n    x = x + 1\n\ndef Counter.advance(self: mut ref Counter):\n    self.n = self.n + 1\n\ndef bump_below(x: mut ref Int) -> Bool:\n    x = x + 1\n    return x < 100\n\ndef bad_call(x: Int, n: Int) -> Int:\n    requires x == 0 and n >= 0\n    ensures result <= 5\n    i = 0\n    while i < n:\n        invariant x >= 0 and x <= 5\n        inc(x)\n        i = i + 1\n    return x\n\ndef bad_method(c: Counter, n: Int) -> Int:\n    requires c.n == 0 and n >= 0\n    ensures result <= 5\n    i = 0\n    while i < n:\n        invariant c.n >= 0 and c.n <= 5\n        c.advance()\n        i = i + 1\n    return c.n\n\ndef bad_cond(x: Int) -> Int:\n    requires x == 0\n    ensures result <= 5\n    while bump_below(x):\n        invariant x <= 5\n        assert True\n    return x\n\ndef unaffected(x: Int, n: Int) -> Int:\n    requires n >= 0\n    ensures result == n\n    i = 0\n    while i < n:\n        invariant i >= 0 and i <= n\n        inc(x)\n        i = i + 1\n    return i\n\ndef main():\n    return\n",
        );
        assert_eq!(
            clause(&report, "unaffected").verdict,
            Verdict::Proved,
            "unaffected loop invariants still prove"
        );
        for function in ["bad_call", "bad_method", "bad_cond"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} must not prove an invariant from a stale pre-loop value"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::LoopInvariant]
            );
        }
    }

    #[test]
    fn substitutes_enum_parameter_and_field_values() {
        let report = report_for(
            "enum Maybe:\n    None\n    Some(Int)\n\nstruct Box:\n    m: Maybe\n    x: Int\n\nstruct Wrap:\n    b: Box\n\ndef Box.copy_from(self: mut ref Box, other: Box):\n    self.m = other.m\n    self.x = other.x\n\ndef Box.set_maybe(self: mut ref Box, w: Maybe):\n    self.m = w\n\ndef copy_list_first(out: mut ref Box, xs: List[Maybe]):\n    out.m = xs[0].clone()\n\ndef symbolic_copy_preserves(p: Box, q: Box) -> Int:\n    ensures result == 0\n    r = p.clone()\n    r.copy_from(q.clone())\n    match q.m:\n        case Maybe.Some(v):\n            match r.m:\n                case Maybe.Some(u):\n                    return u - v\n                case Maybe.None:\n                    return 0\n        case Maybe.None:\n            return 0\n\ndef direct_symbolic_preserves(p: Box, w: Maybe) -> Int:\n    ensures result == 0\n    r = p.clone()\n    r.set_maybe(w.clone())\n    match w:\n        case Maybe.Some(v):\n            match r.m:\n                case Maybe.Some(u):\n                    return u - v\n                case Maybe.None:\n                    return 0\n        case Maybe.None:\n            return 0\n\ndef list_symbolic_preserves(p: Box, xs: List[Maybe]) -> Int:\n    ensures result == 0\n    r = p.clone()\n    copy_list_first(r, xs.clone())\n    match xs[0]:\n        case Maybe.Some(v):\n            match r.m:\n                case Maybe.Some(u):\n                    return u - v\n                case Maybe.None:\n                    return 0\n        case Maybe.None:\n            return 0\n\ndef after_literal() -> Int:\n    ensures result == 5\n    r = Box(Maybe.None, 0)\n    q = Box(Maybe.Some(5), 1)\n    r.copy_from(q)\n    match r.m:\n        case Maybe.Some(v):\n            return v\n        case Maybe.None:\n            return 0\n\ndef after_literal_field() -> Int:\n    ensures result == 7\n    r = Box(Maybe.None, 0)\n    w = Wrap(Box(Maybe.Some(7), 1))\n    r.copy_from(w.b.clone())\n    match r.m:\n        case Maybe.Some(v):\n            return v\n        case Maybe.None:\n            return 0\n\ndef after_literal_list() -> Int:\n    ensures result == 9\n    r = Box(Maybe.None, 0)\n    xs = [Maybe.Some(9)]\n    copy_list_first(r, xs)\n    match r.m:\n        case Maybe.Some(v):\n            return v\n        case Maybe.None:\n            return 0\n\ndef Box.set_from_wrap(self: mut ref Box, w: Maybe):\n    match w:\n        case Maybe.Some(v):\n            self.x = v\n        case Maybe.None:\n            self.x = 0\n\ndef after_branching_unknown(p: Box, w: Maybe) -> Int:\n    ensures result >= 0\n    r = p.clone()\n    r.set_from_wrap(w.clone())\n    return r.x\n\ndef main():\n    return\n",
        );
        for function in [
            "symbolic_copy_preserves",
            "direct_symbolic_preserves",
            "list_symbolic_preserves",
            "after_literal",
            "after_literal_field",
            "after_literal_list",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        let clause = clause(&report, "after_branching_unknown");
        assert_eq!(clause.verdict, Verdict::Failed);
        assert_eq!(
            clause.provenance.rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
    }

    #[test]
    fn substitutes_literal_caller_paths() {
        let report = report_for(
            "struct Point:\n    x: Int\n    y: Int\n\nstruct Bag:\n    items: List[Int]\n\nstruct Names:\n    texts: List[Str]\n\ndef copy_elem(xs: mut ref List[Int]):\n    xs[0] = xs[1]\n\ndef after_literal_list() -> Int:\n    ensures result == 2\n    xs = [1, 2]\n    copy_elem(xs)\n    return xs[0]\n\ndef copy_text(xs: mut ref List[Str]):\n    xs[0] = xs[1].clone()\n\ndef after_literal_str() -> Bool:\n    ensures result == True\n    xs = [\"a\", \"b\"]\n    copy_text(xs)\n    return xs[0] == \"b\"\n\ndef copy_bools(xs: mut ref List[Bool]):\n    xs[0] = xs[1]\n\ndef after_literal_bool() -> Bool:\n    ensures result == False\n    xs = [True, False]\n    copy_bools(xs)\n    return xs[0]\n\ndef copy_point_xs(xs: mut ref List[Point]):\n    xs[0] = Point(xs[1].x, xs[1].y)\n\ndef after_literal_point() -> Int:\n    ensures result == 3\n    xs = [Point(1, 2), Point(3, 4)]\n    copy_point_xs(xs)\n    return xs[0].x\n\ndef Bag.copy_elem(self: mut ref Bag):\n    self.items[0] = self.items[1]\n\ndef after_literal_bag() -> Int:\n    ensures result == 2\n    c = Bag([1, 2])\n    c.copy_elem()\n    return c.items[0]\n\ndef Names.copy_text(self: mut ref Names):\n    self.texts[0] = self.texts[1].clone()\n\ndef after_literal_names() -> Bool:\n    ensures result == True\n    n = Names([\"a\", \"b\"])\n    n.copy_text()\n    return n.texts[0] == \"b\"\n\ndef set_at(xs: mut ref List[Int], i: Int):\n    xs[i] = 5\n\ndef after_literal_symbolic(i: Int) -> Int:\n    ensures result == 5\n    xs = [1, 2]\n    set_at(xs, i)\n    return xs[0]\n\ndef after_literal_out_of_range() -> Int:\n    ensures result == 0\n    xs = [1]\n    copy_elem(xs)\n    return xs[0]\n\ndef main():\n    return\n",
        );
        for function in [
            "after_literal_list",
            "after_literal_str",
            "after_literal_bool",
            "after_literal_point",
            "after_literal_bag",
            "after_literal_names",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["after_literal_symbolic", "after_literal_out_of_range"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should stay unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn step_budget_marks_unknown_cause() {
        let hir = crate::compile_to_hir(
            "def f(x: Int) -> Int:\n    return x\n\ndef main():\n    return\n",
            "prove_test.octo",
        )
        .expect("source compiles");
        let function = hir
            .functions
            .iter()
            .find(|function| function.name == "f")
            .expect("f exists");
        let defs = hir.defs();
        let mut ctx = ExecCtx {
            function,
            defs,
            requires_assumptions: BF::Const(true),
            returns: Vec::new(),
            return_values: Vec::new(),
            fresh: Fresh::new(0x4000_0000),
            steps: MAX_STEPS,
        };
        let state = State {
            env: BTreeMap::new(),
            path: BF::Const(true),
            summary_path: BF::Const(true),
            ok: true,
            unknown_causes: Vec::new(),
        };
        let flow = ctx.exec_stmt(&function.body[0], vec![state]);
        assert_eq!(flow.normal.len(), 1);
        assert!(!flow.normal[0].ok);
        assert_eq!(
            flow.normal[0].unknown_causes,
            vec![UnknownCause::StepBudget]
        );
    }
    #[test]
    fn models_tuple_literals_fields_destructuring_and_match_refinement() {
        let report = report_for(
            "struct Holder:\n    p: (Int, Bool)\n\ndef holder_field(h: Holder) -> Int:\n    ensures result == h.p.0\n    return h.p.0\n\ndef list_tuple(xs: List[(Int, Int)]) -> Int:\n    ensures result == xs[0].0\n    return xs[0].0\n\ndef absish(p: (Int, Bool)) -> Int:\n    ensures result >= 0\n    match p:\n        case (x, True):\n            return x - x\n        case (x, False):\n            return 0 - x + x\n\ndef zero() -> Int:\n    ensures result == 0\n    p = (3, True)\n    match p:\n        case (x, True):\n            return x - x\n        case (x, False):\n            return x - x\n\ndef field_fact(p: (Int, Int)) -> Int:\n    ensures result == p.0 + p.1\n    return p.0 + p.1\n\ndef destructure_fields(p: (Int, Bool)) -> Bool:\n    ensures result == True\n    (a, b) = p\n    return a == p.0 and b == p.1\n\ndef nested(p: ((Int, Bool), Bool)) -> Bool:\n    ensures result == True\n    match p:\n        case ((x, True), True):\n            return x == x\n        case ((x, False), False):\n            return x == x\n        case _:\n            return True\n\ndef make_pair(x: Int) -> (Int, Int):\n    return (x, x + 1)\n\ndef use_make(x: Int) -> Int:\n    ensures result == x + 1\n    p = make_pair(x)\n    return p.1\n\ndef unmodeled(p: (Vector[Int, 2], Bool)) -> Int:\n    ensures result == 1\n    match p:\n        case (v, True):\n            return 1\n        case (_, False):\n            return 1\n\ndef unmodeled_wrong(p: (Vector[Int, 2], Bool)) -> Int:\n    ensures result == 2\n    match p:\n        case (v, True):\n            return 1\n        case (_, False):\n            return 1\n\ndef mixed_fact(x: Int, v: Vector[Int, 2]) -> Int:\n    ensures result == x\n    (a, b) = (x, v)\n    return a\n\ndef use_unmodeled(x: Int, v: Vector[Int, 2]) -> Int:\n    ensures result == 0\n    (a, b) = (x, v)\n    return b[0]\n\ndef main():\n    return\n",
        );
        for function in [
            "holder_field",
            "list_tuple",
            "absish",
            "zero",
            "field_fact",
            "destructure_fields",
            "nested",
            "use_make",
            "unmodeled",
            "mixed_fact",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "unmodeled_wrong").verdict, Verdict::Failed);
        let clause = clause(&report, "use_unmodeled");
        assert_eq!(clause.verdict, Verdict::Unknown);
        assert_eq!(
            clause.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_enum_variant_tests_in_tuple_matches() {
        let report = report_for(
            "enum Shape:\n    Circle((Int, Int))\n    Square(Int)\n    Empty\n\ndef nonneg(p: (Option[Int], Int)) -> Int:\n    requires p.1 >= 0\n    ensures result >= 0\n    match p:\n        case (Some(x), n) if x > 0:\n            return x + n\n        case (Some(x), n):\n            return n\n        case (None, n):\n            return n\n\ndef user_enum_nonneg(p: (Shape, Int)) -> Int:\n    requires p.1 >= 0\n    ensures result >= 0\n    match p:\n        case (Shape.Circle((a, b)), n) if a >= 0 and b >= 0:\n            return a + b + n\n        case (Shape.Circle((_, _)), n):\n            return n\n        case (Shape.Square(x), n) if x >= 0:\n            return x + n\n        case (Shape.Square(_), n):\n            return n\n        case (Shape.Empty, n):\n            return n\n\ndef positive_bad(p: (Option[Int], Int)) -> Int:\n    ensures result > 0\n    match p:\n        case (Some(x), n):\n            return x + n\n        case (None, n):\n            return n\n\ndef user_enum_bad(p: (Shape, Int)) -> Int:\n    ensures result > 0\n    match p:\n        case (Shape.Circle((a, b)), n):\n            return a + b + n\n        case (Shape.Square(x), n):\n            return x + n\n        case (Shape.Empty, n):\n            return n\n\ndef main():\n    return\n",
        );
        for function in ["nonneg", "user_enum_nonneg"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["positive_bad", "user_enum_bad"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
    }

    #[test]
    fn models_place_target_operator_compound_summaries() {
        let report = report_for(
            "struct Point:\n    x: Int\n\ndef Point.op_iadd(self: mut ref Point, other: Point) -> None:\n    self.x = self.x + other.x\n\ndef Point.op_add(self: ref Point, other: Point) -> Point:\n    return Point(self.x + other.x)\n\nstruct Outer:\n    p: Point\n\ndef add() -> Int:\n    ensures result == 2\n    o = Outer(Point(1))\n    q = Point(1)\n    o.p += q\n    return o.p.x\n\ndef add_wrong() -> Int:\n    ensures result == 3\n    o = Outer(Point(1))\n    q = Point(1)\n    o.p += q\n    return o.p.x\n\ndef fallback() -> Int:\n    ensures result == 3\n    o = Outer(Point(1))\n    q = Point(2)\n    o.p += q\n    return o.p.x\n\ndef list_elem_range(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5 or result == 6\n    xs = [Point(1), Point(2)]\n    q = Point(4)\n    xs[i] += q\n    return xs[i].x\n\ndef list_elem_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 5\n    xs = [Point(1), Point(2)]\n    q = Point(4)\n    xs[i] += q\n    return xs[i].x\n\nstruct Acc:\n    v: Int\n\ndef Acc.op_iradd(self: ref Acc, target: mut ref Int) -> None:\n    if self.v > 0:\n        target = target + self.v\n\ndef Acc.op_radd(self: ref Acc, target: Int) -> Int:\n    return target + self.v\n\nstruct Box:\n    n: Int\n\ndef rev_place() -> Int:\n    ensures result == 4\n    b = Box(2)\n    a = Acc(2)\n    b.n += a\n    return b.n\n\ndef rev_binary() -> Int:\n    ensures result == 4\n    b = Box(2)\n    a = Acc(2)\n    b.n += a\n    return b.n\n\ndef rev_binary_wrong() -> Int:\n    ensures result == 3\n    b = Box(2)\n    a = Acc(2)\n    b.n += a\n    return b.n\n\ndef main():\n    return\n",
        );
        for function in [
            "add",
            "fallback",
            "list_elem_range",
            "rev_place",
            "rev_binary",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        for function in ["add_wrong", "list_elem_wrong", "rev_binary_wrong"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Failed,
                "{function} should fail"
            );
        }
    }

    #[test]
    fn models_partial_parallel_assignment() {
        let report = report_for(
            "def parallel_local_unknown(x: Int, y: Int) -> Int:\n    ensures result == x\n    x, y = x + 1, y / x\n    return x\n\ndef first_rhs_unmodeled(x: Int, y: Int, w: Int) -> Int:\n    requires w == x\n    ensures result == w + 1\n    x, y = y / x, w + 1\n    return y\n\ndef wrong_parallel(x: Int, y: Int) -> Int:\n    ensures result == 0\n    x, y = x + 1, y / x\n    return x\n\ndef unmodeled_target(x: Int, y: Int) -> Int:\n    ensures y == 0\n    x, y = x + 1, y / x\n    return 0\n\ndef bump_vec(x: mut ref Int) -> Vector[Int, 2]:\n    x = x + 1\n    return [1, 2]\n\ndef mutating_failed(z: Int) -> Int:\n    requires z == 1\n    ensures z == 1\n    xs: Vector[Int, 2] = [0, 0]\n    y: Int = 0\n    xs, y = bump_vec(z), z + 1\n    return z\n\ndef main():\n    return\n",
        );
        for function in ["parallel_local_unknown", "first_rhs_unmodeled"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "wrong_parallel").verdict, Verdict::Failed);
        for function in ["unmodeled_target", "mutating_failed"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should be unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment],
                "{function} should fail out of fragment"
            );
        }
    }

    #[test]
    fn models_vector_length_constants() {
        let report = report_for(
            "def vec_len_param(v: Vector[Int, 4]) -> Int:\n    ensures result == 4\n    return len(v)\n\ndef vec_len_wrong(v: Vector[Int, 4]) -> Int:\n    ensures result == 3\n    return len(v)\n\ndef make_vec(x: Int) -> Vector[Int, 2]:\n    return [x, x + 1]\n\ndef vec_len_call(x: Int) -> Int:\n    ensures result == 2\n    return len(make_vec(x))\n\ndef bump_ret(x: mut ref Int) -> Int:\n    x = x + 1\n    return 7\n\ndef vec_len_mutating_call(x: Int) -> Int:\n    requires x == 1\n    ensures x == 2\n    return len(make_vec(bump_ret(x)))\n\ndef main():\n    return\n",
        );
        for function in ["vec_len_param", "vec_len_call"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "vec_len_wrong").verdict, Verdict::Failed);
        let clause = clause(&report, "vec_len_mutating_call");
        assert_eq!(clause.verdict, Verdict::Unknown);
        assert_eq!(
            clause.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn models_vector_literals_and_lane_reads() {
        let report = report_for(
            "def first(v: Vector[Int, 4]) -> Int:\n    ensures result == 1\n    return v[0]\n\ndef literal_lane() -> Int:\n    ensures result == 2\n    v: Vector[Int, 2] = [1, 2]\n    return v[1]\n\ndef literal_lane_wrong() -> Int:\n    ensures result == 1\n    v: Vector[Int, 2] = [1, 2]\n    return v[1]\n\ndef lane_method() -> Int:\n    ensures result == 4\n    v: Vector[Int, 2] = [4, 5]\n    return v.lane(0)\n\ndef literal_lane_out_of_bounds() -> Int:\n    ensures result == 0\n    v: Vector[Int, 2] = [1, 2]\n    return v[2]\n\ndef main():\n    return\n",
        );
        for function in ["literal_lane", "lane_method"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(
            clause(&report, "literal_lane_wrong").verdict,
            Verdict::Failed
        );
        for function in ["first", "literal_lane_out_of_bounds"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should be unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn models_vector_literal_operations() {
        let report = report_for(
            "def sum_lit() -> Int:\n    ensures result == 10\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    return v.reduce_add()\n\ndef min_lit() -> Int:\n    ensures result == -1\n    v: Vector[Int, 4] = [3, -1, 4, 2]\n    return v.reduce_min()\n\ndef reverse_lane() -> Int:\n    ensures result == 3\n    v: Vector[Int, 3] = [1, 2, 3]\n    return v.reverse().lane(0)\n\ndef with_lane() -> Int:\n    ensures result == 9\n    v: Vector[Int, 3] = [1, 2, 3]\n    return v.with_lane(1, 9).lane(1)\n\ndef with_lane_out_of_bounds() -> Int:\n    ensures result == 9\n    v: Vector[Int, 2] = [1, 2]\n    return v.with_lane(5, 9).lane(1)\n\ndef lane_min() -> Int:\n    ensures result == 2\n    a: Vector[Int, 2] = [5, 2]\n    b: Vector[Int, 2] = [3, 4]\n    return a.min(b).lane(1)\n\ndef mask_ops() -> Bool:\n    ensures result == False\n    m: Vector[Bool, 3] = [True, False, False]\n    return m.any() and m.all()\n\ndef mask_select() -> Int:\n    ensures result == 7\n    m: Vector[Bool, 2] = [True, False]\n    a: Vector[Int, 2] = [7, 8]\n    b: Vector[Int, 2] = [1, 2]\n    return m.select(a, b).lane(0)\n\ndef sum_symbolic(x: Int) -> Int:\n    ensures result == x + x\n    v: Vector[Int, 2] = [x, x]\n    return v.reduce_add()\n\ndef min_symbolic(x: Int) -> Int:\n    ensures result == x\n    v: Vector[Int, 2] = [x, 1]\n    return v.reduce_min()\n\ndef wrong_sum() -> Int:\n    ensures result == 11\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    return v.reduce_add()\n\ndef main():\n    return\n",
        );
        for function in [
            "sum_lit",
            "min_lit",
            "reverse_lane",
            "with_lane",
            "lane_min",
            "mask_ops",
            "mask_select",
            "sum_symbolic",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "wrong_sum").verdict, Verdict::Failed);
        for function in ["with_lane_out_of_bounds", "min_symbolic"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should be unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn models_vector_lane_wise_operators() {
        let report = report_for(
            "def vec_add() -> Int:\n    ensures result == 10\n    a: Vector[Int, 2] = [1, 2]\n    b: Vector[Int, 2] = [3, 4]\n    return (a + b).reduce_add()\n\ndef vec_neg() -> Int:\n    ensures result == -3\n    a: Vector[Int, 2] = [1, 2]\n    return (-a).reduce_add()\n\ndef vec_eq_all() -> Bool:\n    ensures result == True\n    a: Vector[Int, 2] = [1, 2]\n    b: Vector[Int, 2] = [1, 2]\n    return (a == b).all()\n\ndef vec_lt_all() -> Bool:\n    ensures result == True\n    a: Vector[Int, 2] = [1, 2]\n    b: Vector[Int, 2] = [2, 3]\n    return (a < b).all()\n\ndef vec_bool_ops() -> Bool:\n    ensures result == False\n    a: Vector[Bool, 2] = [True, False]\n    b: Vector[Bool, 2] = [False, False]\n    return (a or b).all()\n\ndef vec_select_mask() -> Int:\n    ensures result == 3\n    a: Vector[Int, 2] = [1, 2]\n    b: Vector[Int, 2] = [2, 3]\n    return (a < b).select(a, b).reduce_add()\n\ndef vec_eq_sym(x: Int, y: Int) -> Bool:\n    requires x == y\n    ensures result == True\n    a: Vector[Int, 2] = [x, 1]\n    b: Vector[Int, 2] = [y, 1]\n    return (a == b).all()\n\ndef vec_add_wrong() -> Int:\n    ensures result == 11\n    a: Vector[Int, 2] = [1, 2]\n    b: Vector[Int, 2] = [3, 4]\n    return (a + b).reduce_add()\n\ndef main():\n    return\n",
        );
        for function in [
            "vec_add",
            "vec_neg",
            "vec_eq_all",
            "vec_lt_all",
            "vec_bool_ops",
            "vec_select_mask",
            "vec_eq_sym",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "vec_add_wrong").verdict, Verdict::Failed);
    }

    #[test]
    fn models_symbolic_vector_lane_reads() {
        let report = report_for(
            "def lane_sym(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 1 or result == 2\n    v: Vector[Int, 2] = [1, 2]\n    return v[i]\n\ndef lane_sym_method(i: Int) -> Int:\n    requires i == 1\n    ensures result == 2\n    v: Vector[Int, 2] = [5, 2]\n    return v.lane(i)\n\ndef lane_sym_wrong(i: Int) -> Int:\n    requires i >= 0 and i < 2\n    ensures result == 1\n    v: Vector[Int, 2] = [1, 2]\n    return v[i]\n\ndef main():\n    return\n",
        );
        for function in ["lane_sym", "lane_sym_method"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "lane_sym_wrong").verdict, Verdict::Failed);
    }

    #[test]
    fn models_vector_lane_place_writes() {
        let report = report_for(
            "struct Holder:\n    v: Vector[Int, 2]\n\ndef lane_set_lit() -> Int:\n    ensures result == 9\n    v: Vector[Int, 2] = [1, 2]\n    v[0] = 9\n    return v[0]\n\ndef lane_set_other() -> Int:\n    ensures result == 2\n    v: Vector[Int, 2] = [1, 2]\n    v[0] = 9\n    return v[1]\n\ndef lane_set_wrong() -> Int:\n    ensures result == 1\n    v: Vector[Int, 2] = [1, 2]\n    v[0] = 9\n    return v[0]\n\ndef lane_set_struct() -> Int:\n    ensures result == 9\n    h = Holder([1, 2])\n    h.v[0] = 9\n    return h.v[0]\n\ndef lane_set_then_sym(i: Int) -> Int:\n    requires i == 0\n    ensures result == 9\n    v: Vector[Int, 2] = [1, 2]\n    v[0] = 9\n    return v[i]\n\ndef lane_set_out_of_bounds() -> Int:\n    ensures result == 1\n    v: Vector[Int, 2] = [1, 2]\n    v[5] = 9\n    return v[0]\n\ndef param_lane(v: Vector[Int, 4]) -> Int:\n    ensures result == 9\n    v[0] = 9\n    return v[0]\n\ndef main():\n    return\n",
        );
        for function in [
            "lane_set_lit",
            "lane_set_other",
            "lane_set_struct",
            "lane_set_then_sym",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "lane_set_wrong").verdict, Verdict::Failed);
        for function in ["lane_set_out_of_bounds", "param_lane"] {
            let clause = clause(&report, function);
            assert_eq!(
                clause.verdict,
                Verdict::Unknown,
                "{function} should be unknown"
            );
            assert_eq!(
                clause.provenance.unknown_causes,
                vec![UnknownCause::OutOfFragment]
            );
        }
    }

    #[test]
    fn models_branching_aggregate_return_summaries() {
        let report = report_for(
            "def bl(x: Int) -> List[Int]:\n    if x > 0:\n        return [1]\n    return [2]\n\ndef bl_len(x: Int) -> Int:\n    ensures result == 1\n    return len(bl(x))\n\ndef bl_elem_pos(x: Int) -> Int:\n    requires x > 0\n    ensures result == 1\n    xs = bl(x)\n    return xs[0]\n\ndef bl_elem_wrong(x: Int) -> Int:\n    requires x > 0\n    ensures result == 2\n    xs = bl(x)\n    return xs[0]\n\ndef ragged(x: Int) -> List[Int]:\n    if x > 0:\n        return [1, 2]\n    return [3]\n\ndef ragged_len_pos(x: Int) -> Int:\n    requires x > 0\n    ensures result == 2\n    return len(ragged(x))\n\ndef ragged_elem_neg(x: Int) -> Int:\n    requires x <= 0\n    ensures result == 3\n    xs = ragged(x)\n    return xs[0]\n\ndef main():\n    return\n",
        );
        for function in ["bl_len", "bl_elem_pos", "ragged_len_pos", "ragged_elem_neg"] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "bl_elem_wrong").verdict, Verdict::Failed);
    }

    #[test]
    fn reports_deterministic_prover_idiom_hints() {
        let report = report_for(
            "def proved_fn(x: Int) -> Int:\n    requires x >= 0\n    ensures result >= 0\n    return x\n\ndef loop_fn(n: Int) -> Int:\n    requires n >= 0\n    ensures result >= 0\n    total = 0\n    i = 0\n    while i < n:\n        total = total + i\n        i = i + 1\n    return total\n\ndef opaque_fn(s: Str) -> Bool:\n    ensures result == True\n    return s == \"abc\"\n\ndef main():\n    print(proved_fn(1))\n    print(loop_fn(3))\n    print(opaque_fn(\"abc\"))\n",
        );
        let proved = clause(&report, "proved_fn");
        assert!(proved.hints().is_empty());

        let loop_clause = clause(&report, "loop_fn");
        assert_eq!(loop_clause.verdict, Verdict::Unknown);
        assert_eq!(
            loop_clause.provenance.unknown_causes,
            vec![UnknownCause::LoopInvariant]
        );
        let loop_hints = loop_clause.hints();
        assert_eq!(loop_hints.len(), 1);
        assert!(loop_hints[0].contains("`invariant` clause"));

        let opaque = clause(&report, "opaque_fn");
        assert_eq!(opaque.verdict, Verdict::Unknown);
        assert_eq!(
            opaque.provenance.unknown_causes,
            vec![UnknownCause::OpaqueStringContent]
        );
        let opaque_hints = opaque.hints();
        assert_eq!(opaque_hints.len(), 1);
        assert!(opaque_hints[0].contains("string length/equality"));
        assert_eq!(opaque.hints(), opaque_hints);

        // Budget causes also map deterministically and deduplicate.
        let budget = ClauseProvenance {
            rules: vec![ProofRule::BudgetExhausted],
            unknown_causes: vec![UnknownCause::StepBudget, UnknownCause::StateBudget],
        };
        assert_eq!(budget.hints().len(), 1);
        assert!(budget.hints()[0].contains("split the obligation"));
    }

    #[test]
    fn models_conflicting_symbolic_key_partitions() {
        let report = report_for(
            "struct Pair:\n    x: Int\n    y: Int\n\ndef second_written(xs: List[Int], i: Int, j: Int) -> Int:\n    ensures result == 7\n    xs[i] = 5\n    xs[j] = 7\n    return xs[j]\n\ndef alias_written(xs: List[Int], i: Int, j: Int) -> Int:\n    requires i == j\n    ensures result == 7\n    xs[i] = 5\n    xs[j] = 7\n    return xs[i]\n\ndef disjoint_written(xs: List[Int], i: Int, j: Int) -> Int:\n    requires i != j\n    ensures result == 5\n    xs[i] = 5\n    xs[j] = 7\n    return xs[i]\n\ndef partition_or(xs: List[Int], i: Int, j: Int) -> Int:\n    ensures result == 5 or i == j\n    xs[i] = 5\n    xs[j] = 7\n    return xs[i]\n\ndef const_read_partition(xs: List[Int], i: Int) -> Int:\n    ensures result == 5 or i != 0\n    xs[i] = 5\n    return xs[0]\n\ndef symbolic_after_const(xs: List[Int], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    ensures result == 7 or i != 0\n    xs[0] = 5\n    xs[i] = 7\n    return xs[0]\n\ndef struct_leaf(xs: List[Pair], i: Int, j: Int) -> Int:\n    requires i != j\n    ensures result == 1\n    xs[i] = Pair(1, 2)\n    xs[j] = Pair(3, 4)\n    return xs[i].x\n\ndef stale_read_invalidated(xs: List[Int], i: Int, j: Int) -> Int:\n    requires 0 <= i and i < len(xs) and 0 <= j and j < len(xs)\n    ensures result == 7 or i != j\n    a = xs[j]\n    xs[i] = 7\n    return xs[j]\n\ndef wrong_alias(xs: List[Int], i: Int, j: Int) -> Int:\n    requires i != j\n    ensures result == 7\n    xs[i] = 5\n    xs[j] = 7\n    return xs[i]\n\ndef fill_conflict(xs: mut ref List[Int], i: Int, j: Int) -> None:\n    xs[i] = 5\n    xs[j] = 7\n\ndef caller_alias(xs: mut ref List[Int], i: Int, j: Int) -> Int:\n    requires i == j\n    ensures result == 7\n    xs[i] = 1\n    fill_conflict(xs, i, j)\n    return xs[i]\n\ndef main():\n    return\n",
        );
        for function in [
            "second_written",
            "alias_written",
            "disjoint_written",
            "partition_or",
            "const_read_partition",
            "symbolic_after_const",
            "struct_leaf",
            "stale_read_invalidated",
        ] {
            assert_eq!(
                clause(&report, function).verdict,
                Verdict::Proved,
                "{function} should prove"
            );
        }
        assert_eq!(clause(&report, "wrong_alias").verdict, Verdict::Failed);
        let summary = clause(&report, "caller_alias");
        assert_eq!(summary.verdict, Verdict::Unknown);
        assert_eq!(
            summary.provenance.unknown_causes,
            vec![UnknownCause::OutOfFragment]
        );
    }

    #[test]
    fn exports_and_strips_only_proved_ensures() {
        let source = "def good(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 1\n    return x + 1\n\ndef unproved(x: Int) -> Int:\n    requires x >= 0\n    ensures result == x + 2\n    assert x >= 0\n    return x\n\ndef main():\n    return\n";
        let hir = crate::compile_to_hir(source, "facts.octo").expect("source compiles");
        let facts = proved_check_facts(&hir);
        assert_eq!(facts.len(), 1);
        let fact = &facts.as_slice()[0];
        assert_eq!(fact.function(), "good");
        assert!(!fact.symbol().is_empty());
        assert_eq!(fact.text(), "result == x + 1");
        assert_eq!(
            fact.provenance().rules,
            vec![ProofRule::LinearIntBoolSolver]
        );
        assert!(fact.provenance().unknown_causes.is_empty());

        let mut direct_mir = crate::lower::lower(&hir);
        let direct_removed = strip_proved_check_facts(&mut direct_mir, &facts);
        assert!(direct_removed > 0);
        let mut legacy_mir = crate::lower::lower(&hir);
        let legacy_removed = strip_proved_checks(&hir, &mut legacy_mir);
        assert_eq!(direct_removed, legacy_removed);

        let unproved = "def unproved(x: Int) -> Int:\n    ensures result == x + 2\n    return x\n\ndef main():\n    return\n";
        let hir = crate::compile_to_hir(unproved, "facts.octo").expect("source compiles");
        let facts = proved_check_facts(&hir);
        assert!(facts.is_empty());
        let mut mir = crate::lower::lower(&hir);
        assert_eq!(strip_proved_check_facts(&mut mir, &facts), 0);
    }

    #[test]
    fn models_nested_conflicting_symbolic_key_partitions() {
        let report = report_for(
            "struct Cell:\n    xs: List[Int]\n\ndef nested_alias_second(xs: List[List[Int]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 2\n    requires i == j\n    ensures result == 2\n    xs[i][0] = 1\n    xs[j][1] = 2\n    return xs[i][1]\n\ndef nested_alias_first(xs: List[List[Int]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 2\n    requires i == j\n    ensures result == 1\n    xs[i][0] = 1\n    xs[j][1] = 2\n    return xs[i][0]\n\ndef nested_disjoint_first(xs: List[List[Int]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 2\n    requires i != j\n    ensures result == 1\n    xs[i][0] = 1\n    xs[j][1] = 2\n    return xs[i][0]\n\ndef nested_same_slot(xs: List[List[Int]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 2\n    requires i == j\n    ensures result == 7\n    xs[i][0] = 1\n    xs[j][0] = 7\n    return xs[i][0]\n\ndef nested_field_alias(cs: List[Cell], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(cs)\n    requires j >= 0 and j < len(cs)\n    requires len(cs[i].xs) >= 2\n    requires i == j\n    ensures result == 2\n    cs[i].xs[0] = 1\n    cs[j].xs[1] = 2\n    return cs[i].xs[1]\n\ndef nested_depth3_alias(xs: List[List[List[Int]]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 2\n    requires len(xs[i][0]) >= 2\n    requires len(xs[i][1]) >= 2\n    requires i == j\n    ensures result == 2\n    xs[i][0][0] = 1\n    xs[j][1][1] = 2\n    return xs[i][1][1]\n\ndef nested_const_outer(xs: List[List[Int]], i: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires len(xs[i]) >= 2\n    ensures result == 2 or i != 0\n    xs[0][0] = 1\n    xs[i][1] = 2\n    return xs[0][1]\n\ndef nested_mut_fill(xs: mut ref List[List[Int]], i: Int, j: Int) -> None:\n    xs[i][0] = 1\n    xs[j][1] = 2\n\ndef nested_mut_caller(xs: mut ref List[List[Int]], i: Int, j: Int) -> Int:\n    requires i == j\n    ensures result == 2\n    xs[i][0] = 1\n    nested_mut_fill(xs, i, j)\n    return xs[i][1]\n\ndef wrong_constant(xs: List[List[Int]]) -> Int:\n    requires len(xs) >= 2\n    requires len(xs[0]) >= 2\n    requires len(xs[1]) >= 2\n    ensures result == 6\n    xs[0][0] = 1\n    xs[1][1] = 2\n    return xs[0][0]\n\ndef wrong_alias(xs: List[List[Int]], i: Int, j: Int) -> Int:\n    requires i >= 0 and i < len(xs)\n    requires j >= 0 and j < len(xs)\n    requires len(xs[i]) >= 2\n    requires i == j\n    ensures result == 7\n    xs[i][0] = 1\n    xs[j][1] = 2\n    return xs[i][1]\n\ndef main():\n    return\n",
        );
        for function in [
            "nested_alias_second",
            "nested_alias_first",
            "nested_disjoint_first",
            "nested_same_slot",
            "nested_field_alias",
            "nested_depth3_alias",
            "nested_const_outer",
        ] {
            let got = clause(&report, function);
            assert_eq!(got.verdict, Verdict::Proved, "{function}: {}", got.text);
        }
        assert_eq!(clause(&report, "wrong_constant").verdict, Verdict::Failed);
        assert_eq!(clause(&report, "wrong_alias").verdict, Verdict::Unknown);
        assert_eq!(
            clause(&report, "nested_mut_caller").verdict,
            Verdict::Unknown
        );
    }

    #[test]
    fn models_constant_divisor_congruence_and_rejects_false_claims() {
        let report = report_for(
            "def even_identity(x: Int) -> Bool:\n    requires x % 2 == 0\n    ensures result == True\n    return (x / 2) * 2 == x\n\ndef even_sum(x: Int, y: Int) -> Int:\n    requires x % 2 == 0 and y % 2 == 0\n    ensures result % 2 == 0\n    return x + y\n\ndef odd_sum_pos(x: Int, y: Int) -> Int:\n    requires x >= 0 and y >= 0 and x % 2 == 0 and y % 2 == 1\n    ensures result % 2 == 1\n    return x + y\n\ndef mod_four_sum(x: Int, y: Int) -> Int:\n    requires x % 4 == 0 and y % 4 == 0\n    ensures result % 4 == 0\n    return x + y\n\ndef scaled_even(x: Int) -> Int:\n    requires x % 2 == 0\n    ensures result % 2 == 0\n    return 3 * x\n\ndef offset_odd(x: Int) -> Int:\n    requires x % 2 == 0\n    ensures (x + 1) % 2 != 0\n    return x + 1\n\ndef sum_mod3(x: Int, y: Int) -> Int:\n    requires x >= 0 and y >= 0 and x % 3 == 2 and y % 3 == 2\n    ensures result % 3 == 1\n    return x + y\n\ndef sum_negative_mod3(x: Int, y: Int) -> Int:\n    requires x <= 0 and y <= 0 and x % 3 == -2 and y % 3 == -2\n    ensures result % 3 == -1\n    return x + y\n\ndef quotient_sum(x: Int, y: Int) -> Int:\n    requires x % 2 == 0 and y % 2 == 0\n    ensures result == x / 2 + y / 2\n    return (x + y) / 2\n\ndef wrong_even_sum(x: Int, y: Int) -> Int:\n    requires x % 2 == 0 and y % 2 == 0\n    ensures result % 2 == 1\n    return x + y\n\ndef wrong_offset_odd(x: Int) -> Bool:\n    requires x % 2 == 0\n    ensures (x + 1) % 2 == 1\n    return (x + 1) % 2 == 1\n\ndef odd_sum_unsigned_wrong(x: Int, y: Int) -> Int:\n    requires x % 2 == 0 and y % 2 == 1\n    ensures result % 2 == 1\n    return x + y\n\ndef main():\n    return\n",
        );
        for name in [
            "even_identity",
            "even_sum",
            "odd_sum_pos",
            "mod_four_sum",
            "scaled_even",
            "offset_odd",
            "sum_mod3",
            "sum_negative_mod3",
            "quotient_sum",
        ] {
            let got = clause(&report, name);
            assert_eq!(got.verdict, Verdict::Proved, "{name}: {}", got.text);
        }
        for name in [
            "wrong_even_sum",
            "wrong_offset_odd",
            "odd_sum_unsigned_wrong",
        ] {
            let got = clause(&report, name);
            assert_eq!(got.verdict, Verdict::Failed, "{name}: {}", got.text);
        }
    }
}
