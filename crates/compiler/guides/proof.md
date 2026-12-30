# Contracts and proof-lite (worker guide)

> **Canonical docs:** [docs/design.md](../../../docs/design.md), [docs/decisions.md](../../../docs/decisions.md), [docs/handover.md](../../../docs/handover.md). Read this guide before changing that area; the
> canonical documents above own semantics and measurements, and this guide
> records working invariants and decision pointers that must stay consistent
> with them. See the root [AGENTS.md](../../AGENTS.md) for repository rules and
> the other worker guides.

- **Contracts are a compiler stage.** Runtime-checked first, carrying
  `file:line` constants. Static proof-lite is limited to a bounded
  linear-integer/boolean fragment and must report `proved`, `unknown`, or
  `failed`; never claim a proof the checker did not produce. Loops need
  explicit invariants before they can be proved. Unproved contracts are never
  dropped silently. Stripping is only ever explicit via
  `--strip-checks <proved|all>` on `build`/`run`/`emit` (D032): it must print
  `note: --strip-checks=<mode> removed <N> runtime check(s)` to stderr even
  when `N` is 0, `proved` may remove only proof-lite-proved `ensures` checks,
  `all` removes contract/invariant/assert `Check`s, and overflow/bounds/leak
  traps and interpreter paths always stay checked. Proved checks are exported
  as the opaque verifier-minted `ProvedCheckFacts` token (`ProvedCheckFact`
  accessors carry function/symbol/span/text/provenance); only proof-lite can
  mint it, and stripping consumes only those proved `ensures` facts (D401).
  The pass framework conveys facts only through `PassContext` carrying
  `&ProvedCheckFacts`; `ProvedCheckElimination` must fail with missing facts
  rather than stripping on a hint, and `VerifiedProgram` is minted only by
  `pass::verify` with no bypass (D403). Optimizer transactions (D404) start
  only from a `VerifiedProgram`, apply named `MirPass` steps, and reject any
  removed check that is not an `Ensures` check backed by minted
  `ProvedCheckFacts`; never allow raw MIR or fabricated facts into a
  transaction. D406 adds opt-in `constant-folding` and `dead-code-elimination`
  ahead of `proved-check-elimination` in the canonical pass order and exposes
  them only through `emit`/`build`/`run` `--mir-passes`; folding must keep
  trapping arithmetic/division/remainder and evaluation order intact, and DCE
  must preserve affine assignments/drops, parameters, reads, places, and
  effectful/trapping rvalues.
  Clause reports keep
  internal rule/unknown-cause provenance with deterministic budget caps while
  the user report format stays unchanged (D139); never turn a solver cap or
  unknown branch into `proved`. Variable `/`/`%` divisors are modeled for
  exact linear constant-multiple dividends on non-trapping paths, and D199
  adds sound sign/magnitude bounds when the context proves a strictly positive
  or negative divisor sign; single-variable constant facts implied by
  `requires`/branches/`assert` refine later expressions (D140), and linear
  equalities refine the first variable whose coefficient exactly divides every
  remaining coefficient and constant to the negated rest divided by that
  coefficient with chained substitution (D185/D186); keep unknown-sign or zero
  divisors unknown. Nonlinear multiplication adds a fresh product symbol with
  only context-proven sign/lower bounds and syntactic square/negated-square
  signs, never general nonlinear product equalities or unknown-sign inference
  (D200). Nonlinear products are canonicalized as sorted primitive linear
  factors with scalar scales so commutative, associative, scaled, and negated
  forms share one opaque variable, while unknown-sign products taint that
  variable and stay unknown (D222).
  Variable divisors return exact quotient `0`/remainder `x` when the context
  proves the divisor sign and `|x| < |d|`, keeping other variable-divisor
  cases on the D199 bounds model (D201). Remainder `%` with unknown divisor
  sign is modeled when the context proves `d != 0`, adding dividend-sign
  bounds and `|r| <= |x|` without ascribing a divisor sign (D202), conditional
  on the dividend sign when unknown (D246); D244 adds quotient magnitude
  bounds `|q| <= |x|` (conditioned on the dividend sign when unknown) for
  context-proven nonzero divisors with unknown sign, and D246 shares
  quotient/remainder symbols with the exact `q * d + r == x` identity and
  conditional `|r| <= |d| - 1` bounds while keeping the unknown-sign product
  tainted. Nested place-chain plain-local index steps refresh from the
  post-evaluation environment after later index expression side effects, so a
  later expression mutating an earlier plain-local index updates the final
  place target (D247); a refreshed non-Int or negative index stays out of
  fragment. Shape-changing nested literal-list symbolic writes validate
  ragged-compatible old/updated shapes and build changed slots with ragged
  union symbols under conditional old/new length and leaf equalities (D248),
  while incompatible shapes and out-of-bounds write targets stay out of
  fragment. A
  context-proven zero dividend
  returns exact `0` for `/` and `%` when the context proves a nonzero divisor,
  regardless of divisor sign (D203). Variable-divisor `/` and `%` share
  quotient and remainder symbols when divisor and dividend signs are proven,
  asserting the exact truncating identity `q * d + r == x` through the D222
  canonical monomial product while unknown-sign divisors stay on the
  D199/D202 bounds/out-of-fragment behavior (D223), extended by D246 to the
  shared identity and conditional remainder bounds with a tainted product.
  Symbolic-index reads on
  literal-backed lists (per-list cap 128 and total literal-node budget 256
  shared across alternatives/slots since D396) select exactly through
  conditional element and leaf-field equalities for scalar, tuple/struct, and
  known-variant enum/Option/Result shapes with conditional discriminant and
  cached payload facts plus non-trapping bounds (D226/D227/D228), known-content/origin string
  elements with shared content for homogeneous lists and conditional
  length/equality implications otherwise (D229), and recursively uniform or
  ragged literal-backed nested lists with fixed-slot/widest-union conditional
  element equations and conditional length facts (D230/D242), and nested enum
  elements through conditional discriminant/payload transfer (D241), and
  direct/nested symbolic-index writes into literal-backed lists
  with conditional old/new slot equations (D231/D232) and shape-changing
  ragged union slots (D248), and branching pure
  return-expression case summaries with parameter-only path conditions and
  conditional `path_i => result == value_i` facts (D233), and branch-summary
  path conditions resolve struct-field and literal parameter paths (D235), and
  enum/Option/Result discriminant conditions map to caller discriminants with
  exhaustive case disjunctions (D236), opaque string-content equality
  predicates map through caller string origins (D237), those origins map
  through struct-field/list-element paths (D238), direct enum-parameter
  payload symbols map through caller payloads with unrefined summary guards
  (D239), and payload mapping extends through mapped struct/tuple/list-element
  enum paths (D240), while literals over the 128-item / 256-node selection
  budget, conflicting nested-list shapes, incompatible nested writes, ragged
  out-of-bounds writes, DNF-budget-exhausted repeated nested symbolic writes
  beyond D245 cube subsumption, opaque conditions or internal/tainted
  branching return values, and opaque cross-literal string content stay out
  of fragment (DNF budget exhaustion reports `unknown` without stderr noise,
  D396). When only the divisor
  sign is proven, conditional quotient bounds and the shared `q * d + r == x`
  relation still cover unknown-sign dividends, with the nonlinear product
  tainted conservatively (D224). With a proven divisor sign and unknown
  dividend sign, remainder `%` adds conditional sign/magnitude bounds
  (`x >= 0 => 0 <= r <= x`, `x <= 0 => x <= r <= 0`) while the shared product
  stays tainted (D225). With an unknown-sign divisor and context-proven
  `d != 0`, quotient `/` adds magnitude bounds `|q| <= |x|` (conditional on the
  dividend sign when unknown) (D244), and `/`/`%` share symbols linked by the
  exact `q * d + r == x` identity plus conditional dividend-sign and
  divisor-sign remainder bounds while the unknown-sign product stays tainted
  so dependent counterexamples remain unknown (D246), D247 refreshes
  deferred plain-local nested place-chain index steps, D248 models
  shape-changing nested literal-list symbolic writes with ragged union slots,
  D249 binds modeled tuple-destructuring targets while leaving unmodeled
  targets absent, D250 models place-target operator compound summaries and
  literal symbolic place reads, D251 models partial parallel assignment
  with unmodeled RHS targets, D252 models `Vector[T, N]` length as the
  constant lane count with side-effect evaluation, D253 models vector
  literals and constant in-bounds lane reads with side effects, and D254
  models literal vector operations while keeping symbolic min/max unknown,
  D255 models lane-wise vector operators and comparisons, and D256 models
  symbolic lane reads on literal vectors through exact conditional selection,
  D257 models constant vector lane place writes, and D258 models branching
  aggregate return summaries through compatible literal result unions; DNF cubes normalize and
  prune subsumed stronger disjuncts so repeated nested symbolic-index write
  conditions stay within the deterministic cube cap (D245). Literal-backed
  string symbolic reads select shared
  exact content for homogeneous literal lists and conditional
  length/string-origin equality implications otherwise (D229), leaving opaque
  cross-literal content equality `unknown`. Recursively uniform literal-backed
  nested lists use fixed-slot conditional element equations (D230), ragged
  nested lists use widest-alternative union results with conditional length and
  slot equations (D242), nested enum elements use conditional discriminant
  and payload transfer (D241), payload-free opaque enum variants relate
  discriminants under selection conditions while payload access stays
  arbitrary/unknown (D243), and direct symbolic-index writes into
  literal-backed lists, including nested place paths, use conditional old/new
  slot equations (D231/D232), with shape-changing ragged-compatible
  replacements using ragged union slots (D248), leaving conflicting nested
  shapes, out-of-bounds ragged writes, nested-list enum writes, DNF-budget
  repeated nested symbolic writes, and opaque cross-literal content `unknown`.
  Branching pure return-expression summaries capture parameter-only path
  conditions and strictly parameter-derived return templates as conditional
  `path_i => result == value_i` call facts (D233); opaque/non-marshallable
  conditions or internal/tainted return values fall back to the tainted
  arbitrary result. Branching `mut ref` effect summaries capture
  parameter-only path conditions and strictly parameter-derived final-value
  templates as conditional `condition_i => final == value_i` call facts
  (D234), preserving literal list shapes; branch-summary path conditions for
  D233/D234 resolve struct-field and literal parameter paths (D235) and
  enum/Option/Result discriminant conditions with exhaustive case disjunctions
  (D236), opaque string-content predicates through caller string origins
  (D237), those predicate origins through struct-field/list-element path
  substitutions (D238), direct enum-parameter payload symbols through caller
  payloads with unrefined exported summary guards (D239), and nested enum
  payloads through mapped struct/tuple/literal-list-element paths (D240);
  opaque non-string conditions, tainted/internal templates, and unsupported
  final shapes keep the D168 tainted-havoc fallback.
  Symbolic list-index reads on modeled parameter-backed lists add non-trapping
  bounds and deterministic arbitrary elements keyed by list identity and index
  expression; counterexamples depending on that abstraction stay `unknown`
  (D141). Symbolic list-element writes are exact on pristine lists, updates of
  the same tracked symbolic key, or additional keys whose linear index differs
  from every tracked key by a nonzero constant (D173), compatible aliasable
  keys with equal values are tracked (D191), and conflicting aliasable
  symbolic/constant keys update every possibly aliasing entry to a fresh
  piecewise symbol (`key == new_index => new_value`,
  `key != new_index => old_value`); constant reads select the matching
  symbolic value or deterministic base and symbolic reads relate tracked
  non-disjoint entries conditionally (D398). Writes invalidate cached symbolic
  reads for the list base, and lists marked `symbolic_partitioned` are
  rejected from result/effect summaries so partition bounds are not dropped
  across calls. Shape-backed parameter/nested list conditional equality
  requires equal element shapes, relates lengths under the condition, and
  relates constant slots written on either side via exact writes or
  deterministic/cached base elements so nested conflicting keys partition at
  arbitrary shape depth and through struct fields, while inner havoc,
  symbolic-write, or partitioned lists and unwritten slots stay conservative
  (D400). Incompatible parameter-backed nested list element shapes and
  unrelated symbolic writes remain conservative `unknown`, while genuine
  mismatches still fail (D142/D173/D398/D400).
  Proved call summaries apply only to same-program value- or immutable-`ref`-
  parameter functions (no `mut ref`) in a monotone fixpoint; call results are
  tainted so dependent counterexamples stay `unknown`, return-`None` functions
  can summarize statement calls, and summary-handled function-call statements
  preserve caller state while assuming only proved `ensures` clauses that do
  not mention the discarded result; missing/`mut ref`/recursive summaries
  remain out of fragment (D143/D144). Repeated matches on the same
  unknown-variant enum value reuse deterministic arbitrary payload symbols
  keyed by discriminant, variant, and field index while unsupported payload
  types remain unmodeled (D145). Same-program functions with any
  `requires`/`ensures` clauses are summarized (even without proved `ensures`),
  and callee `requires` clauses are assumed at call sites on non-trapping
  paths, including statement calls; unmodeled return shapes and unmodeled call
  arguments remain out of fragment, and unsupported `requires` evaluation
  stays conservative (D146). All same-program value/`ref`/`mut ref` functions
  with modeled or `None` return shapes are summarized, including clause-free
  functions, but clause-free results stay arbitrary tainted symbols and give
  no postcondition assumptions (D147) unless every explicit return path yields
  the same modelable expression, which is stored as an exact untainted return
  template instantiated against caller arguments while non-uniform/fallthrough
  returns keep the fresh tainted fallback (D167). `mut ref` summaries track unchanged
  (preserved) parameters and straight-line scalar `Int`/`Bool` final values
  expressed in callee parameter locals, transferring those effects to caller
  locals on statement calls and evaluating post-call `ensures` under the
  transferred state; expression evaluation threads a mutable symbolic
  environment so nested/condition/argument mutating calls write back
  left-to-right, while branching/unknown effects stay out of fragment except
  D234/D235/D236/D237/D238/D239/D240/D241 parameter-derived branch cases (D148/D149/D152/D234/D235/D236/D237/D238/D239/D240/D241). Aggregate struct/enum templates
  pair initial scalar field symbols with caller argument fields so modeled
  `Int`/`Bool` field mutations transfer, unchanged non-scalar subfields pass
  through, and static string/list literal templates transfer while mutated
  parameter-backed containers stay unknown except parameter-backed list
  constant-index element writes that compose into caller list writes/items via
  length-variable substitution; a single exact symbolic-index list write
  transfers onto pristine parameter-backed caller lists including same-key
  updates, while constant-plus-symbolic composition, literal symbolic callers,
  conflicting keys, and initial-element-dependent writes from unmapped bases
  stay unknown (D150/D151/D153/D154); parameter-backed string effects substitute string
  lengths and origin atoms for `mut ref Str` parameters and struct string
  fields (including literal/string-parameter concatenation), while
  fresh-result strings, branching effects, and unmapped origins stay unknown
  (D155); the same origin substitution threads through new-value templates so
  parameter-backed strings compose into list element writes, list literal
  resets, and known enum payload literals (D156); changed-length list value
  templates instantiate as fresh lists with substituted length/element
  identity and writes for list-parameter replacement effects (D157); derived
  nested list/field path symbols substitute against caller list-parameter
  paths for constant-index nested element write effects and same-list element
  reads (D158), and path-tagged string origin atoms map through the same
  substitution for nested string element/field copies (D159), and struct
  parameters carry deterministic disjoint field paths so struct-field list
  elements read/write locally and through summaries (D160), and template
  paths/origins rooted at mapped struct-field list bases substitute through the
  mapped caller path for same-field element copies and string-element copies
  (D161), and caller literal lists/structs resolve template path leaves,
  container identities, and Bool/Str/Int path symbols through their literal
  elements/fields including nested literal lists and string/Bool/struct
  elements while preserving unchanged literal elements, keeping literal
  symbolic-index writes and out-of-range literal element paths unknown (D162),
  and value/immutable-`ref`-parameter struct fields, nested fields, and modeled list
  fields/elements resolve against symbolic or literal caller argument structs
  while value enum parameters remain unknown (D163), and literal value-list
  parameter elements/fields and container copies resolve through modeled
  literal items (struct/string/nested-list elements) while out-of-range
  literal value-list indices stay unknown (D164), and a single symbolic-index
  write whose instantiated index is a constant non-negative value transfers as
  a constant write onto literal or parameter-backed lists (including nested
  targets) while non-constant literal symbolic writes, out-of-range constants,
  and negative constants stay unknown (D165), and enum values copied from enum
  parameters, struct enum fields, or list-enum elements transfer to caller
  enum positions preserving caller discriminant and payload identity while
  enum-dependent branching effects stay unknown (D166, extended by D236
  parameter-derived enum/Option/Result discriminant branch cases), and uniform explicit
  return expressions in same-program call summaries instantiate as exact
  untainted result templates (constructors, identities, nested calls,
  literal/list aliases) while branching/fallthrough/unmodeled returns keep
  fresh tainted arbitrary results (D167), and unknown or uninstantiable
  summarized `mut ref` effects conservatively havoc the affected caller
  argument with a fresh tainted value unless captured as D234/D235/D236/D237/D238/D239/D240/D241
  parameter-derived branch cases, skipping post-call `ensures`
  assumptions while allowing clauses independent of the mutated value to prove
  and keeping dependent counterexamples `unknown` (D168/D234/D235/D236/D237/D238/D239/D240/D241), and havocked lists
  use deterministic path bases from a bounded range disjoint from
  parameter-list/struct-parameter offsets so constant-index reads/writes
  survive loop and call-effect havoc while element reads under tainted bases
  and summary effects/results from tainted arguments stay tainted (D169);
  ordinary reverse operator calls evaluate the left operand before the
  receiver while mapping callee parameters receiver-first and reuse summary
  exact/tainted results and `mut ref` effects (D170); short-circuit forward
  and reverse boolean operator calls model decisive constant operands without
  the method call and otherwise summarize contract-free, `mut ref`-free
  operator methods and combine the operand with the method result, while
  methods with contracts or `mut ref` parameters stay out of fragment (D171);
  loop-invariant analysis havocs every local mutated by direct statements or
  by calls/operators with `mut ref` arguments in loop conditions, invariants,
  and bodies (D172). Branch paths seed the function's `requires` assumptions;
  an unknown-variant enum match executes only the arm of the unique variant
  positively feasible under the current path (otherwise it keeps per-variant
  splits), and concrete enum equality/inequality refines payloads only for
  same-variant payload-exact comparisons while tag-only, arbitrary, and opaque
  comparisons preserve no-injectivity and stay `unknown`/`failed` as
  appropriate (D386). Unknown clauses map each recorded cause to a
  deterministic deduplicated prover-idiom hint via `ClauseProvenance::hints()`
  and `ClauseReport::hints()` (proved/failed clauses have none), and legality
  evidence appends ` hints=...` only for unknown clauses (D387). Constant
  divisor `/` and `%` share quotient/remainder pairs per dividend/divisor and
  add a bounded carry relation for linear combinations of pair terms only for
  divisors with `2 <= |c| <= 64` and at most 16 variable terms, preserving
  truncation-toward-zero sign bounds and failing wrong parity/remainder
  claims (D388).
  Every accepted proof-lite obligation mints a zero-search `ProofWitness` over
  the exact counterexample formula and replays it before reporting `proved`:
  replay verifies unit-propagation contradictions, structural DNF
  certificates (including recorded integer-infeasible prunes), final-cube
  linear-combination or integer-split certificates, or Boolean branch splits
  using only syntactic normalization/subsumption and checked arithmetic; it
  never calls `sat_bf`, `dnf`, `sat_cubes`, `integer_feasible`, `fm_model`, or
  DPLL search. Mint or replay failure fails closed to `unknown` with no bypass
  flag (D414). Nested loops preserve outer invariants only when inner
  invariants carry the needed facts, and mutated outer aggregates without
  inner preservation facts stay `unknown`; no unrolling or automatic invariant
  strengthening is allowed (D414).
