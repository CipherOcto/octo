# Ownership, places, and CFG/dataflow (worker guide)

> **Canonical docs:** [docs/design.md](../../../docs/design.md), [docs/decisions.md](../../../docs/decisions.md), [docs/forward-design.md](../../../docs/forward-design.md). Read this guide before changing that area; the
> canonical documents above own semantics and measurements, and this guide
> records working invariants and decision pointers that must stay consistent
> with them. See the root [AGENTS.md](../../AGENTS.md) for repository rules and
> the other worker guides.

- **Places and assignment (D038):** `target = value` accepts field and
  list-element place chains rooted in a local or reference parameter
  (`p.x`, `p.inner.x`, `xs[i]`, `b.nums[1]`, `xs[i].field`, `self.x`).
  Evaluation order is RHS first, then target index expressions; old affine
  values are dropped before storing the new value and copy places skip the
  drop; affine RHS moves clear the source drop flag and the root
  local/parameter drops the stored value. Non-place targets are `E0001`;
  assigning through an immutable `ref`, while the root is borrowed, or after
  it moved is `E0006`; type mismatches are `E0004`; list-element bounds keep
  the `[`-span trap. HIR `Stmt::AssignPlace` lowers to one MIR
  `Stmt::AssignPlace { place, ty, value }`; LLVM computes place pointers
  (`GEP` + bounds check), the interpreter mutates shared slots and logs
  `assign <place> = <value>`, and proof-lite reports `unknown`. Swap
  statements (D042) accept exactly `place1, place2 = place2, place1` on locals
  and D038 place chains with equal types: each place is evaluated once (left
  then right), values exchange without drops or move-state changes,
  immutable-ref/borrowed/moved roots are `E0006`, type mismatches `E0004`, and
  non-place/non-reversed forms `E0001`; HIR `Stmt::Swap` lowers to one MIR
  `Stmt::Swap`, LLVM loads both places then stores them swapped, the
  interpreter logs `swap <left> <-> <right>`, and proof-lite models
  whole-local swaps by exchanging modeled symbols while reporting `unknown`
  for place-chain swaps and havocing both roots (D048). Multi-target parallel
  assignment (D043) accepts
  `p1, p2, ... = e1, e2, ...` on existing locals and D038 place chains with
  one value per target; all RHS expressions lower to hidden temporaries
  left-to-right, then target indices left-to-right, then stores left-to-right
  through ordinary `Assign`/`AssignPlace` drop/move semantics (no new MIR
  opcode), while the reversed two-place form stays D042 `Swap`. Proof-lite
  models whole-local parallel assignment against the pre-statement
  environment and stores left-to-right, while place-chain targets and
  out-of-fragment values report `unknown` and havoc all target roots (D049);
  a side-effect-free out-of-fragment RHS leaves only its own target unmodeled
  while modeled sibling targets keep facts, and a failed RHS that may mutate
  locals still invalidates every target root (D251).
  Do not add tuple/pattern
  destructuring, swap expressions, annotation on place targets, custom-index
  place chains, or assignment through temporaries/call results without a new
  recorded decision and tests.
- **Compound assignment (D039):** `target op= value` supports `+=`, `-=`,
  `*=`, `/=`, `%=` on locals and D038 place chains (`Int` all five, `Str`
  `+=` only). RHS is evaluated before target index expressions, target
  indices are evaluated once, the old affine value is dropped after the new
  value is computed and before the store, and RHS operands are read
  non-moving like binary operands. Traps use the compound operator span and
  the underlying binary operator's overflow/div/bounds rules. Wrong types are
  `E0004` with the compound spelling; immutable-ref/borrowed/moved roots are
  `E0006`; non-place targets are `E0001`. Lowering emits MIR
  `Stmt::CompoundAssign { place, ty, op, value, span }`; LLVM reuses the
  binary operation path; the interpreter logs local/place assignment events;
  proof-lite reports `unknown` for field/list-element and out-of-fragment
  compound assignment, while D048 models built-in whole-local `+=`/`-=`/`*=`
  in the linear fragment and D174 evaluates the RHS before reading the old
  local target so a mutating RHS call updates the value the operation reads;
  built-in boolean `and`/`or` evaluation skips decisive constant right
  operands entirely and keeps symbolic-left right operands with `mut ref`
  call effects out of fragment (D175); proof-lite refreshes plain copy-local
  operands whose deferred read happens after later sibling expressions may
  mutate them, matching lowering for binary/call/reverse/literal operands,
  index reads, and place assignment RHS values, while nested deferred-index
  place steps stay out of fragment (D176); a struct/enum literal field expression
  that fails to evaluate and may mutate caller locals through `mut ref` calls
  invalidates the proof state instead of preserving stale locals (D177);
  contract-clause evaluation tracks sequential `requires`/`ensures` mutations,
  compares `mut ref` effects against pre-call values, and poisons states or
  summary calls when a failed clause may have skipped `mut ref` side effects
  (D178); list literals evaluate user-call items left-to-right, refresh
  deferred plain copy-local items, and keep failed mutating items out of
  fragment while accepting non-mutating unknown items (D179); discarded
  non-function expression statements evaluate modeled argument effects and
  gate failed mutating expressions while side-effect-free failures still
  preserve locals (D180); mutating-index reads build the full nested place
  chain and read from the post-index environment, while nested earlier index
  locals mutated by later indices stay out of fragment (D181); exact
  constant-index writes on freshly modeled nested lists record and read back
  stored values while unwritten indices, other keys, deeper uncached paths,
  and parameter-backed path guards stay out of fragment (D182); deeper
  constant-index writes below synthesized tainted fresh-shape elements stay
  exact while unwritten sibling indices and tainted counterexamples remain
  `unknown` (D183); constant-index reads of unwritten fresh-shape nested
  elements use deterministic arbitrary symbols keyed by list length variable
  and index with taint conservatism, keeping distinct outer/inner keys
  independent (D187); nested fresh-shape list templates inside `mut ref`
  symbolic-index effects materialize as fresh tainted caller list identities
  preserving exact inner constant/symbolic writes while mismatched, aliasable,
  and copy-valued nested postconditions stay `unknown` (D188); unmapped
  callee-internal leaf values in nested summary templates materialize as
  fresh tainted caller symbols so exact assigned struct fields transfer while
  sibling facts and copy-valued field writes stay `unknown` (D189); repeated
  internal leaf variables in one summary template share a synthetic caller
  symbol so copied/expression-derived field equalities prove while cross-element
  copies stay `unknown` (D190); compatible aliasable symbolic writes storing
  equal values are tracked while conflicting values/updates stay `unknown`
  (D191); in-place nested summary updates pair the template initial element
  with the caller's current element so untouched sibling fields/cells keep
  caller facts while whole-element replacements stay conservative (D192);
  summary transfers propagate paired initial-element metadata for newly
  written keys so pairing survives chained wrappers while replacement chains
  stay conservative (D193); constant-index and symbolic-index list writes
  compose when every possibly aliasing entry stores the same value, keeping
  exact constant reads and compatible mixed summary transfers while
  conflicting values or untracked constant reads stay `unknown` (D194);
  write keys are also disjoint when equality of their linear indices is
  infeasible under the current proof context (requires, path, statement
  bounds), so constrained constant/symbolic writes with differing values
  compose exactly while satisfiable-equal contexts stay conservative
  (D195); `mut ref` summary templates validate and transfer with an optional
  proof context built from evaluable callee `requires` clauses plus caller
  argument/statement bounds, so path-disjoint defined effects transfer through
  summaries while satisfiable-alias effects stay conservative (D196);
  statement calls additionally feed caller `requires` assumptions and the
  current path into summary compatibility, composing disjoint earlier caller
  writes with summarized `mut ref` effects while unconstrained aliases stay
  conservative (D197); expression and operator calls propagate the same caller
  context through recursive evaluation and statement expression sites, so
  disjoint writes also compose for calls nested in expressions (D198);
  variable `/`/`%` divisors with context-proven positive or negative signs
  gain sound sign/magnitude bounds while unknown-sign divisors stay out of
  fragment (D199); nonlinear multiplication gains context-proven sign and
  lower-bound facts without nonlinear product equalities (D200), and D222
  canonicalizes scaled primitive linear factors into one shared monomial
  symbol so commutative, associative, scaled, and negated nonlinear products
  prove while unknown-sign products stay tainted; variable
  divisors also return exact quotient `0`/remainder `x` when the context
  proves `|x| < |d|` (D201); remainders add dividend-sign and `|r| <= |x|`
  bounds for context-proven nonzero divisors with unknown sign (D202);
  context-proven zero dividends divide and remain exactly zero for nonzero
  divisors regardless of divisor sign (D203), and D223 links variable-divisor
  quotient and remainder symbols with the exact truncating identity
  `q * d + r == x` through the canonical nonlinear product monomial when
  divisor and dividend signs are proven, and D224 extends the shared relation
  and conditional quotient bounds to unknown-sign dividends when only the
  divisor sign is proven while keeping the product tainted conservatively,
  and D225 adds conditional remainder sign and magnitude bounds for
  unknown-sign dividends when the divisor sign is proven, and D244 adds
  quotient magnitude bounds for context-proven nonzero divisors with unknown
  sign, D245 normalizes DNF cubes and prunes subsumed stronger cubes so
  repeated conditional facts from chained nested symbolic-index writes stay
  within the deterministic cube cap, and D246 shares quotient/remainder
  symbols with the exact `q * d + r == x` identity and conditional
  dividend/divisor-sign remainder bounds for context-proven nonzero
  unknown-sign divisors while keeping the unknown-sign product tainted so
  dependent counterexamples stay unknown, D247 refreshes deferred
  plain-local nested place-chain index steps from the post-evaluation
  environment after later index expression side effects, D248 models
  shape-changing nested literal-list symbolic writes through ragged union
  slots sharing conditional old/new length and leaf equalities, D249
  binds modeled tuple-destructuring targets while leaving unmodeled bindings
  absent, and D250 models place-target operator compound calls through
  forward/reverse operator-method summaries with one-time place writeback and
  literal symbolic place reads through exact conditional selection;
  `mut ref` list
  summaries transfer multiple symbolic-index
  writes onto parameter-backed or literal caller lists under
  distinct/disjoint key rules; incompatible aliases, duplicates, conflicting
  mixed constant/symbolic keys, and incompatible non-pristine callers stay out
  of fragment (D184, with compatible mixed writes in D194); compatible
  equal-value aliasable keys are tracked (D191). User struct/enum targets use D046 in-place
  `op_i*` methods or D047 binary-method fallback plus assignment; local
  targets use ordinary calls/`Stmt::Assign`, while field/list-element targets
  use D137 `OperatorCompoundPlace` with one-time place computation and
  `Stmt::AssignPlace` for binary fallbacks (affine by-value target move-outs
  and vector-lane overload targets are rejected). Do not add tuple/pattern
  destructuring, custom-index compound targets, or compound assignment
  through temporaries/call results without a new recorded decision and
  tests.
- **CFG analysis view (D130):** `crates/compiler/src/cfg.rs` derives a typed
  CFG over structured MIR with explicit terminators/edges for branches, loops,
  matches, returns, break/continue, Check pass/trap splits, and `Fallible`
  statements carrying canonical `trap::Trap` sites. Structured MIR stays the
  executable/interpreter form; the CFG is analysis-only with validation,
  `successors`/`reachable`/`predecessors`/`trap_sites`, deterministic
  dominator/immediate-dominator/dominance-frontier/back-edge queries over
  reachable blocks with empty dominator sets for unreachable blocks (D209),
  block-boundary liveness over MIR locals with match-arm bindings and loop
  variables as entry definitions (D210), and move/drop-state availability
  (`Empty`/`Full`/`Maybe`) with explicit move/drop/match/loop-join transfer
  (D214),
  opaque calls (no interprocedural trap edges), and disconnected blocks
  permitted for unreachable statements after a terminator. Do not migrate
  codegen/interpreter/dataflow consumers onto it without a new recorded
  decision and tests.
- **Shared dataflow (D454):** `dataflow.rs` owns `solve` (forward/backward
  graph solver with per-node/per-edge transfer), `MustSet` (meet-semilattice
  whose join is intersection), `dominators(successors, entry)` (entry dominates
  only itself, unreachable nodes empty, out-of-range ignored), and `iterate`
  (monotone state fixed point). CFG liveness/move states, `Cfg::dominators`,
  machine-IR verifier dominators, and borrow-checker while/for/for-list fixed
  points all use these helpers; do not add new hand-rolled fixed-point loops.
  Remaining C5.1 work is migrating borrow/proof-lite consumers onto CFG
  block/edge facts with differential parity.
- **One interpreter, no second semantics.** The trace interpreter consumes the
  same typed HIR and enforces the same overflow, bounds, and contract checks.
  Native execution is the source of truth; the interpreter exists for
  `--trace`, fast checks, and differential testing.
- **Ownership:** scalars copy; heap owners move; `.clone()` is explicit.
  `ref T`/`mut ref T` are function-parameter-only in the initial borrow model;
  no escaping references, no surface lifetime syntax, no GC. Deterministic
  drop at scope exit.
- **Shareability/capture classification (D448):** `share.rs` owns the centralized
  `ShareClass { Share, Move, ExclusiveChunk }`, `share_class(defs, ty)`, and
  `is_shareable(defs, is_ref, ty)` helpers over `TypeDefs::is_copy` for future
  structured parallel regions and closures. Copy value types are `Share`;
  `Str`, `List`, affine/non-copy aggregates, unresolved generics/params,
  missing definitions, and `None` are `Move`; immutable `ref` captures are
  shareable for any value type; `ExclusiveChunk` is reserved for region
  partition analysis and mutable captures are not shareable through
  `is_shareable`. D449 adds `CaptureMode { Shared, Mutable, Move }` with
  strongest-wins `join` (`Shared < Mutable < Move`) and
  `capture_mode(defs, ty, is_mut, by_value)` (mutating uses `Mutable`,
  by-value affine/owned captures `Move`, copy values and immutable borrows
  `Shared`, `None` no mode). Do not duplicate capture rules elsewhere;
  region/closure syntax remains later C3.1/C5.2 work.
