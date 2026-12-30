# Agent instructions

> **Canonical role:** repository rules, canonical-document contract, and invariant summaries.

Read in this order before changing anything:

1. `docs/handover.md`
2. `docs/design.md`
3. `docs/plan.md`
4. `docs/forward-design.md` (when starting a gated epic)
5. `AGENTS.md` (this file)

`docs/design.md` is the current design authority. `docs/forward-design.md` is
design-only research input for gated epics; no direction there is authorized
semantics until a decision records it. If code and docs disagree, fix the docs
in the same change or raise the conflict explicitly; do not silently drift.

## Canonical document roles

Each canonical document carries the matching `> **Canonical role:** ...`
banner, and `octo-dev audit` enforces these roles (D124), extended with the
forward-engineering design role in D125. Keep each fact in
its canonical home and link or summarize elsewhere; do not bypass the gate by
adding archive/status chains or duplicate measured totals.

| Document | Canonical role |
| --- | --- |
| `README.md` | Overview, quick start, and repository map; no decision changelog or measured totals. |
| `docs/handover.md` | Current state, generated counts block, pitfalls, immediate next slice, and host environment; no milestone archive, roadmap duplication, or repeated totals. |
| `docs/design.md` | Current language semantics, ABI, pipeline, and non-goals; no implementation-status history or measured totals. |
| `docs/forward-design.md` | Research-backed forward-engineering directions, staging, and acceptance criteria for gated epics; design-only, no authorized semantics or implementation, and no status history or measured totals. |
| `docs/plan.md` | Milestone history, exit criteria, and forward roadmap; no per-decision rationale, test inventories, or measured totals. |
| `docs/decisions.md` | Decision rationale and decision history; the only home for per-decision details and historical verification. |
| `docs/ci-matrix.md` | Clang/LLVM gate command, supported environments, and current measured matrix; no per-slice diary or repeated totals. |
| `docs/benchmarks.md` | Measured development-loop timings only; no counts, decisions, or roadmap. |

`octo-dev audit` rejects missing/wrong role banners, missing README document
links, archived handover headings/subsections, design/plan status-history
markers, missing forward-design required sections or status-history markers,
`After DNNN` matrix diary entries, and duplicated suite-total labels outside
the handover counts block.

## Repository rules

- This is a from-scratch prototype. Modify only this repository. The sibling
  repositories `blood`, `ahsare`, `rattle`, `rust`, `ghc`, and `zig` are
  read-only references.
- Do not copy source code from the reference repositories without checking
  their licenses. Borrow architectural ideas, not files.
- Keep local scratch artifacts in git-ignored `scratch/`. Do not commit
  scratch files or reference-repository checkouts.
- Every new language feature needs at least one test at the stage it changes:
  parser/checker diagnostic tests, IR snapshot tests, end-to-end run tests,
  or interpreter-vs-native differential tests.
- Do not add an unimplemented CLI flag to `--help`.
- Record measured timings before enforcing any performance budget.
- Keep each fact in one canonical home and reference/summarize sparingly
  elsewhere: decision rationale in `docs/decisions.md`, language semantics in
  `docs/design.md`, milestone history in `docs/plan.md`, current state and
  pitfalls in `docs/handover.md`, matrix measurements in
  `docs/ci-matrix.md`, timings in `docs/benchmarks.md`. Do not copy full
  descriptions into every doc when a short link/summary suffices.

## Normative language and architecture decisions

- **Python-ish, not Python-compatible.** No `.py` execution mode, no dynamic
  typing, no `eval`, no dual semantics. Indentation-based blocks are fine;
  Python object semantics are not.
- **One canonical pipeline:**
  `tokens → AST → resolve/types → typed HIR → borrow → owner lowering →
  structured MIR (with contract Checks) → LLVM IR text → clang-19 → executable`.
- **Struct/enum methods and associated functions (D037, D040, D041):**
  top-level `def Type.method(self: Type | ref Type | mut ref Type, ...):` on
  user structs or enums only; a leading `self` with the receiver struct/enum
  type makes an instance method, while no leading `self` makes an associated
  function called as `Type.name(args)` with no receiver. `self` in later
  parameter positions is rejected; members cannot be exported, `.clone()` is
  reserved, and associated names must not collide with instance methods
  (duplicate member) or enum variants (conflict while `Enum.Variant(args)`
  remains construction). Instances are called as `value.method(args)` and
  desugar to ordinary function calls with the receiver first (HIR
  `Type.method`, LLVM `@octo_fn_Type.method`); associated calls desugar to
  ordinary calls with no receiver. Value receivers copy/move, `ref`/`mut ref`
  receivers require a variable and reuse call-scoped borrowing, and a `mut
  ref` receiver may reassign `self`. Enum methods reuse existing match and
  move rules (matching a `ref` affine enum requires `.clone()` first).
  User structs/enums may overload `+ - * / % == != < <= > >=`, `and`/`or`,
  and unary `-`/`not` through ordinary instance methods named `op_add`,
  `op_sub`, `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`, `op_le`,
  `op_gt`, `op_ge`, `op_and`, `op_or`, `op_neg`, and `op_not` (D044, D050).
  Dispatch applies only when the left/unary operand is a user struct/enum and
  the method exists; built-in Int/Bool/Str rules take precedence, binary
  methods take self plus one operand, unary methods take self only, and
  comparison and boolean (`and`/`or`) methods must return `Bool`. Overloaded
  `and`/`or` with a `Bool` right operand parameter in value, `ref`, or
  `mut ref` mode short-circuit forward (D138): the left receiver evaluates
  once first, then the right Bool operand once; decisive `left and False` /
  `left or True` skips the method and returns the deciding Bool, otherwise
  the method receives `[receiver, operand]` (value move/copy or call-scoped
  ref); non-`Bool` right operands stay eager ordinary calls (D050). Reverse
  `op_rand`/`op_ror` handle a user right operand with a `Bool` left operand
  (D053) and, when that operand parameter is `Bool` in value, `ref`, or
  `mut ref` mode, short-circuit the receiver/call for decisive
  `False and value` / `True or value` while reading the Bool left once
  (D084/D087). Reverse
  instance methods `op_radd`, `op_rsub`, `op_rmul`, `op_rdiv`, `op_rmod`,
  `op_req`, `op_rne`, `op_rlt`, `op_rle`, `op_rgt`, `op_rge`, `op_rand`, and
  `op_ror` dispatch on
  a user struct/enum right operand after built-in and forward dispatch
  (D045, D053); HIR `ReverseCall` evaluates the left operand before the right
  receiver while the lowered MIR call passes receiver first, and a missing
  `!=` automatically negates an existing `op_eq`/`op_req` call (explicit
  `op_ne`/`op_rne` wins; forward `op_eq` fallback precedes reverse dispatch).
  For a user struct/enum target, `+=`, `-=`, `*=`, `/=`, `%=` dispatch to
  in-place instance methods `op_iadd`, `op_isub`, `op_imul`, `op_idiv`, and
  `op_imod` (D046) with exactly 2 params (`self: mut ref T` plus one
  operand) and return `None`; local targets desugar to an ordinary HIR call
  with args `[target, operand]`, while field/list-element place targets use
  HIR `OperatorCompoundPlace` with a call-scoped `mut ref` place (D137) and
  evaluate the RHS before target indices. When `op_i*` is missing, fall back
  to D044/D045 binary operator dispatch for `target op value` (D047) and
  desugar to local/place assignment when the binary method returns the target
  type (result mismatch is `E0004`; missing methods report `E0004` with
  `T.op_iadd`, `T.op_add`, and `x = x + value` hints). Reverse in-place
  methods `op_iradd`, `op_irsub`, `op_irmul`, `op_irdiv`, and `op_irmod` on a
  user RHS type (D136) take exactly 2 params (`self` in value/`ref`/`mut ref`
  receiver mode plus `target: mut ref L`), return `None`, and dispatch on
  local and field/list-element place targets after target-owned in-place/
  binary methods and before reverse binary fallback; local targets use an
  ordinary HIR call `[receiver, target]`, place targets use
  `OperatorCompoundPlace` reverse-in-place with one-time place computation
  (D137). For non-user targets where the built-in compound rule does not
  apply, reverse in-place methods take precedence over reverse binary methods
  `op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod` on a user RHS type, which
  desugar to `target = target op value` when they return the target type
  (D079); local and field/list-element place targets are accepted for both
  reverse forms (D137). Vector-lane overloaded compound targets are rejected
  (`E0004`) while built-in lane compound assignment is unchanged; affine
  by-value target parameters on places are `E0006` move-outs. Generic
  operator methods follow the same template validation and monomorphization,
  with `OperatorCompoundPlace` rewriting type args and method argument order.
  Operators desugar to ordinary HIR calls on locals with receiver first;
  place targets add HIR `OperatorCompoundPlace` and MIR `CallArg::PlaceRef`
  reusing LLVM place pointers and interpreter writeback (no new codegen path).
  Forward boolean short-circuit HIR `ShortCircuitForwardCall` reuses MIR
  `If`/call lowering, evaluates receiver then operand once, keeps borrow/move
  checking conservative as if the call runs, and reports `unknown` in
  proof-lite. Proof-lite models place-target operator compound calls through
  the operator-method summaries for all four forward/reverse in-place/binary
  shapes with one-time place writeback, and routes literal-backed symbolic
  place reads through exact conditional literal selection (D250). Missing
  methods are `E0004` with a `def Type.op_name(...)` hint.
  D391 adds nominal traits (`trait Name:` bodyless method signatures with
  `Self`/`ref Self`/`mut ref Self` receivers), `impl Trait for Type:` blocks
  for user structs/enums in the trait's or type's module (exact signature
  match, no extra methods), static type-parameter bounds `[T: TraitA + TraitB]`
  on functions/methods/structs/enums, and static bound-driven method
  resolution via HIR `Callee::TraitMethod` that monomorphization checks against
  bounds and lowers to concrete impl methods. D392 adds optional generic trait
  method signatures (`def method[U: Trait](...)`), trait-qualified calls
  `Trait.method(receiver, ...)`/`Trait.method[T](...)`, generic impl targets
  `impl[T: Trait] Trait for Type[T]:` (one impl per trait/base type; impl
  methods list header params first and inherit header bounds; monomorphization
  checks bounds recursively through generic impl targets and combines receiver
  type args with method type args), and interface v6
  (`octo-module-interface-v6`/`octo-iface-v6:`) rendering public traits/trait
  method generic params, public-trait impl membership with generic target
  params, and bounds. Do not add dynamic dispatch/trait objects/dictionaries,
  blanket/overlapping specialized impls, trait generics/associated types,
  primitive/operator impls, qualified impl headers, or generic ABI forms
  without a new recorded decision and tests. Do not add closures, dynamic
  dispatch, vector-lane overloaded compound targets, affine by-value place
  target moves, reverse unary operators, eager lowering of short-circuiting
  Bool operands, or built-in operator overloading without a new recorded
  decision and tests.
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
- **Custom indexing (D128):** for user struct/enum values with no built-in
  List/Vector rule, resolver desugars `value[index]` to an ordinary instance
  method call `value.op_index_get(index)` (2 parameters, non-`None` return,
  receiver mode as declared) and `value[index] = new` for a variable receiver
  to `value.op_index_set(index, new)` (3 parameters, `self: mut ref Owner`,
  `None` return), evaluating receiver then index then value. Generic methods/
  owners infer and monomorphize like other calls; key/value types are the
  method parameter types. Built-in list/vector indexing keeps precedence;
  reads require a place base, protocol arity/receiver/return templates are
  checked at use sites, and custom index results are values, not places:
  projections (`v[i].field`, `v[i][j]`, `.clone()`), compound assignment
  targets, and swap/parallel targets are rejected. Keep protocol diagnostics
  and tests in sync; do not add custom-index place chains or value-returning
  setters without a new recorded decision and tests.
- **Octo branding (D205):** the language, CLI binary (`octo`), manifest
  (`octo.toml`), source extension (`.octo`), crate packages (`octo-*`),
  runtime/IR symbol prefix (`octo_*`), environment variables (`OCTO_*`),
  fixture paths, and docs use Octo with mascot 🐙; keep new user-facing naming
  on that prefix and do not add legacy `snake` aliases.
- **Structural tuples (D204):** parenthesized structural tuple types
  `(T1, T2, ...)` and tuple literals `(e1, e2, ...)` require at least two
  elements with non-`None` value types and preserve left-to-right element
  order; a tuple is `Copy` iff every element is `Copy`, and moves, clones,
  and deterministic drops process elements left-to-right. Numeric field
  access `value.0` requires a place base and participates in D038/D039/D042/
  D043 place targets; numeric fields are not callable, non-numeric or
  out-of-range fields are `E0003`, and single-expression parentheses remain
  grouping. Tuples lower to structural MIR `RValue::TupleLit`, interpreter
  `Value::Tuple`, and LLVM named aggregate `%T.T_<key>` types with
  element-order drop/clone helpers; proof-lite (D208) models tuple
  parameters, literals, numeric fields, nested tuple/struct/list shapes,
  destructuring bindings, tuple return summaries, D207 tuple match guards,
  and D211 tuple equality/inequality through the shared symbolic field/path
  machinery while out-of-fragment elements such as vectors stay `unknown`;
  partial destructuring binds modeled targets and leaves only unmodeled
  bindings out of the environment without poisoning unrelated facts (D249);
  ABI/const forms stay rejected. D211 adds structural `==`/`!=` only for
  tuples whose elements are recursively `Int`/`Bool`/`Str`/tuples, lowering to
  existing field reads and scalar comparisons after evaluating both tuple
  operands once; D212 adds lexicographic `<`/`<=`/`>`/`>=` only for tuples
  whose elements are recursively `Int`/tuples of `Int`.
  Parenthesized tuple destructuring statements `(p1, p2, ...) = expr` (D206)
  require at least two pattern entries (identifiers, `_`, or nested tuple
  patterns), evaluate the RHS once, declare fresh locals left-to-right (reject
  duplicate/already-declared names), consume whole affine RHS tuples (moving
  elements and dropping wildcard affine leaves), and leave unparenthesized
  D042/D043 forms unchanged; partial place-chain moves stay rejected. D389
  adds explicit `let name [: Type] = expr` fresh-local bindings (inferred or
  exact annotated type, never assigning an existing visible name, rejecting
  `let _` and shadowing) and `let (p1, p2, ...) = expr` with D206 pattern/
  ownership rules, lowering both to existing HIR `Assign`/`Destructure`. Tuple
  `match` patterns (D207) accept tuple scrutinees with
  parenthesized patterns (at least two entries), `_` wildcards, identifier
  bindings, `Int`/`Bool`/`Str` literals, nested tuple patterns, and `|`
  or-patterns (D383, alternatives must bind the same names at the same tuple
  positions and coverage/witness diagnostics come from standalone
  `pattern.rs`); the
  scrutinee evaluates once into a hidden local, matrix-style reachability and
  exhaustiveness diagnostics (`E0007`) run before lowering, shape/literal
  type errors are `E0004`, and lowering reuses `Block`/`Assign`/`If`/
  `Destructure` with the final exhaustive arm as the unconditional `else`;
  D217 adds guarded tuple arms `case Pattern if expr:` whose guards may use
  pattern bindings, evaluate via a cloned scrutinee so failed guards fall
  through without consuming affine values, exclude guarded arms from arm
  reachability coverage/exhaustiveness, and reject non-Bool guards (`E0004`);
  D384 adds enum/Option/Result match guards through cloned field locals and
  scoped `If` chains, and regular-function tuple parameter patterns
  `(a, b): (T1, T2)` through hidden parameter locals plus body-prologue
  `Destructure` (rejected on exported/extern parameters and functions with
  clauses); D385 adds enum/Option/Result top-level `|` or-patterns expanded
  per variant with identical binding names/positions/types, explicitly rejects
  reference patterns, and keeps custom-index projections/compound/swap/parallel
  targets rejected; D390 adds enum/Option/Result variant patterns nested inside
  tuple match patterns (`None`, `Some(...)`, `Ok(...)`, `Err(...)` for
  builtins; `Enum.Variant(...)`/`Enum.Variant` for user enums with a qualify
  diagnostic for bare names), lowers tests through HIR/MIR `IsVariant`,
  extracts payloads via a synthesized per-slot variant `Match` with hidden
  field locals, renders variant names in `E0007` witnesses, and merges
  compatible or-pattern alternatives; enum/Option/Result matches stay
  variant-based outside tuple positions and reject wildcard/literal/tuple
  patterns as variant patterns. D213 allows
  irrefutable tuple patterns (nested tuples and `_`) in enum/Option/Result
  variant fields such as `case Pair.P((a, b)):`, lowering each tuple field to
  a hidden field local plus an arm-prefix `Destructure` with `E0004` shape/
  arity diagnostics and `E0003` duplicate names. Do not add tuple ordering for
  non-integer tuples, `print`/`len`, tuple `ref` elements, reference
  patterns, tuple/pattern destructuring with partial moves, or tuple
  const/ABI/extern/export forms without a new recorded decision and tests.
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
- **One LLVM backend.** LLVM IR is emitted as text and compiled by
  `clang-19` (or `OCTO_CLANG`). Do not add inkwell/llvm-sys, Cranelift, a JIT,
  or a C99 backend. The freestanding wasm32 library target is part of the
  design as of D029 and uses the same textual IR and `clang-19`/`wasm-ld`
  (`--library --target wasm32-unknown-unknown`, zero imports); do not add
  WASI, standalone wasm executables/`@main`, host imports, or a second wasm
  backend without a new recorded decision. D107 direction: keep the textual
  path and external Clang, but introduce a typed textual LLVM IR model/
  builder, Clang/LLVM version/feature gate, and centralized type/ABI/naming
  path before modules/generics; do not add LLVM C API bindings.
- **Modules, visibility, and symbols (D109, D110):** a file may start with
  `module <name>` (else file stem); module names are unique ASCII identifiers
  and `prelude` is reserved. `pub` before top-level `def`/`struct`/`enum`/
  `const` (including methods) exposes names to direct importers; imports are
  non-transitive, and private/import collisions are diagnosed (`E0003`/
  `E0008`). User type names remain program-global; methods live in their
  owner type's module; public declarations cannot expose private user types;
  `main`/tests are entry-module-only; `extern` declarations stay
  program-global and unique; `export` is independent from `pub` and export
  symbols are unique program-wide. Entry-module functions keep
  `octo_fn_<name>`; non-entry functions use stable
  `octo_fn_m<len>_<module>_<name>` symbols stored in HIR/MIR `Function`
  (`module`, `symbol`) and collision-checked program-wide. Native executable
  `build`/`run` for programs with more than one code-bearing module compiles
  one scoped IR/object per module (`emit_module`/`emit_modules`), caches
  module objects as `obj-<digest>`, and caches executables as `exe-<digest>`
  under the D030 cache controls; module object and executable cache keys
  include each module's semantic cache identity (own interface fingerprint
  plus direct-import fingerprints, D135); `--link` builds bypass both caches
  (D110). Single-module programs, `emit`, libraries, wasm32, and generated
  Rust crates keep the whole-program path and existing cache format; D134 adds
  content-addressed whole-artifact caching for native static-library archives
  (`lib-<digest>`), freestanding wasm library modules (`wasm-<digest>`), and
  generated `--rust-crate` archives (reusing the library cache).
  `import "path" as alias` / `import prelude as alias` binds a module
  qualifier in the importing module's top-level namespace while retaining the
  unqualified public-name import (D131): qualified access covers public
  top-level functions/constants, struct constructors, enum variants/unit
  variants, and associated functions (`alias.func(...)`, `alias.CONST`,
  `alias.Type(...)`, `alias.Type.assoc(...)`, `alias.Enum.Variant(...)`),
  desugars to ordinary HIR calls/literals, local variables shadow aliases,
  malformed aliases are `E0001`, alias/collision conflicts are `E0008`, and
  missing/private members or alias-as-value are `E0003`. Do not add
  separate compilation for those other targets, alias-only imports, qualified
  type annotations, qualified `parallel_map` workers, `module.name` syntax, or
  globs without a new recorded decision and tests.
  `pub import "path"` (optionally `as alias`, where the alias stays local)
  re-exports the target module's public names through the importing module
  (D132): closure follows only explicit `pub import` edges transitively,
  carries public types and their public members, excludes private/export-only
  items and externs, uses ordinary visibility/collision checks (`E0008`), and
  ordinary imports remain non-transitive; interfaces emit canonical
  `re_exports` records and v3 format/fingerprint prefixes.
  Struct fields are module-private unless marked `pub field: Type` (D133):
  cross-module field access and positional construction require public fields
  (`E0003`), same-module methods/construction keep access, re-exported and
  monomorphized types retain field visibility, public enum variants/fields stay
  public, and interfaces/outline carry the field visibility marker; do not add
  field-level construction/privacy rules beyond this without a new recorded
  decision and tests.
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
- **Module interfaces (D129):** resolution derives a canonical
  `ModuleInterface` per source module before monomorphization and stores them
  in `Program::interfaces`; `crates/compiler/src/interface.rs` owns canonical
  ordering, renders, and versioned 128-bit FNV-1a fingerprints. Interfaces
  contain public declarations, exported ABI functions even when octo-private,
  extern declarations, sorted direct imports, and public function/method/
  associated-function contract clause texts (`requires`/`ensures`, D215);
  the canonical format is `octo-module-interface-v6`/`octo-iface-v6:` since
  D215/D391/D392; they exclude private declarations, tests, and synthetic monomorphized
  items, and are independent of bodies/comments/source paths. HIR carries
  declaring module/visibility metadata for grouping; MIR carries the
  interfaces onward (D135). Native multi-module libraries and generated Rust
  crate archives use scoped `lobj-`/`iface-`/`lib-` caches, and multi-module
  freestanding wasm libraries use scoped `wobj-`/`iface-`/`wasm-` caches with
  cross-module called functions external and other user functions/helpers
  internal (D219/D220/D221).
  `interface::cache_identity` combines a module's own fingerprint with its
  sorted direct-import fingerprints and feeds separate-compilation module
  object/executable cache keys (D135). `ModuleInterface::parse` accepts only
  byte-canonical current-version rendered text (optional final newline),
  reconstructs/validates items, and rejects tampered, unsorted, or malformed
  text without changing persistence/link behavior (D216). Do not consume
  interfaces for linking or other separate-compilation behavior without a new
  recorded decision and tests.
- **Pure compile-time constants (D113):** top-level `const NAME: Type = expr`
  and `pub const ...` support scalar `Int`/`Bool`/`Str` annotations only.
  Expressions are pure and acyclic: literals, unary `-`/`not`, binary
  arithmetic/comparison/equality/boolean/string-concatenation with ordinary
  typing rules, parentheses, and references to visible constants
  (own-module plus direct `pub const` imports); `and`/`or` short-circuit.
  Evaluation happens in the resolver with checked 64-bit arithmetic and
  div/mod-by-zero checks, then references are replaced by literal HIR
  expressions at use sites (no runtime constant symbols, no new downstream
  path); valid constants also remain as `hir::ConstDef` metadata. Constant
  names share the per-module top-level namespace (`E0003` duplicates/
  reserved, `E0008` import collisions). `E0010` covers invalid constant
  annotation types, non-constant expressions, unknown/non-visible constant
  references, cycles, checked overflow, and division/modulo by zero; type
  mismatches remain `E0004`. Do not add const generics/type parameters,
  collection/user-type/float constants, calls/control flow in constant
  expressions, runtime constant globals/ABI mappings, `comptime`/macro/
  reflection/derive/quote/splice syntax, or hidden source rewriting without
  a new recorded decision and tests.
- **Generic functions, members, and data types (D111, D122, D123, D126, D127):**
  top-level `def f[T](...)`, method/associated-function type parameters, and
  user-declared `struct Name[T, ...]`/`enum Name[T, ...]` declarations are
  validated against duplicate/built-in/user type names and resolved with
  resolver-stage `Ty::Param`/`Ty::Generic` templates. User generic type
  annotations (`Box[Int]`, `Pair[Int, Bool]`) require the declared arity;
  constructor/variant type arguments may be explicit (`Box[Int](x)`,
  `Maybe.Some[Int](x)`, `Maybe.Empty[Int]()`), inferred from field/variant
  arguments, or inferred from an expected annotation/return/argument type.
  Generic methods and associated functions on generic owners unify the
  receiver pattern; `.clone()` and move/copy/drop rules apply after concrete
  substitution. Generic operator methods (`op_*`, `op_r*`, `op_i*`) use the
  same receiver/operand/expected-result inference, carry concrete type
  arguments on reverse-call HIR for monomorphization (operator expressions
  have no explicit `[...]` syntax), and validate template arity/return/receiver
  rules before substitution (comparison/boolean methods return `Bool`,
  in-place methods take `mut ref` and return `None`); without traits/bounds,
  built-in operators on a bare type parameter remain `E0004`. Resolver-time
  monomorphization (`crates/compiler/src/mono.rs`)
  emits concrete HIR with reusable `name[Type, ...]` functions,
  `<template_symbol>__<mangle>` symbols, and concrete synthetic nominal
  structs/enums (`Name$<mangles>`) using depth 16 and 256 combined
  function/type instances per program; downstream stages never see
  `Ty::Param` or `Ty::Generic`. Direct recursive generic value cycles are
  rejected (`List[...]` indirection remains allowed), and generic ABI/export/
  extern/`main` signatures stay rejected (`E0009`). Static trait bounds exist
  through D392 (`[T: TraitA + TraitB]`, generic trait methods, trait-qualified
  calls, and generic impl targets), checked against concrete user-type impls
  and generic impl parameter bounds during monomorphization; blanket/overlapping
  impls, trait generics/associated types, primitive/operator impls, generic
  tuple/pattern generics, const generics, and type-erased/universal
  representations remain rejected. Do not add those, generic ABI signatures,
  or leak template placeholders downstream without a new recorded decision and
  tests.
- **Acceleration substrate (D112):** target/CPU/optimization selection lives
  in `crates/compiler/src/target.rs` (`TargetProfile`); defaults remain native
  `-O0 -g` and wasm `-O0` (+ `-nostdlib`), and opt-in `--opt
  <0|1|2|3|s|z>` / `--cpu <generic|native|x86-64-v2|v3|v4|wasm-simd128>` on
  `build`/`run` are validated per target and hashed into cache keys. The typed
  textual IR model includes vector types (`<N x T>`), extra binary ops, and
  lane extract/insert instructions as the SIMD foundation with no language
  surface yet. Do not add language-level SIMD/float/tensor types or intrinsics,
  threads/parallel runtime APIs, GPU/Burn integration, LTO/PGO, or
  profile-override environment variables without a new recorded decision and
  tests; keep the default dev profile fast and default IR snapshots unchanged.
- **One interpreter, no second semantics.** The trace interpreter consumes the
  same typed HIR and enforces the same overflow, bounds, and contract checks.
  Native execution is the source of truth; the interpreter exists for
  `--trace`, fast checks, and differential testing.
- **Ownership:** scalars copy; heap owners move; `.clone()` is explicit.
  `ref T`/`mut ref T` are function-parameter-only in the initial borrow model;
  no escaping references, no surface lifetime syntax, no GC. Deterministic
  drop at scope exit.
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
  traps and interpreter paths always stay checked. Clause reports keep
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
  small literal-backed lists select exactly through conditional element and
  leaf-field equalities for scalar, tuple/struct, and known-variant enum/
  Option/Result shapes with conditional discriminant and cached payload facts
  plus non-trapping bounds (D226/D227/D228), known-content/origin string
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
  enum paths (D240), while larger literals, conflicting nested-list shapes,
  incompatible nested writes, ragged out-of-bounds writes, nested-list enum
  writes, DNF-budget-exhausted repeated nested
  symbolic writes beyond D245 cube subsumption, opaque conditions or
  internal/tainted branching return values, and opaque cross-literal string
  content stay out of fragment. When only the divisor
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
  from every tracked key by a nonzero constant (D173), and compatible
  aliasable keys with equal values are tracked (D191); incompatible aliasable
  keys, constant writes/reads, and conflicting keys leave the state `unknown`
  while genuine mismatches still fail (D142/D173).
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
- **No exceptions or unwinding.** Bugs, bounds failures, and failed contracts
  abort with a source-located message. No proof assistant, no dependent types,
  no verified backend, no self-hosting in the prototype.
- **Bootstrap:** Rust stable (1.96.0 on the current host), Cargo workspace,
  no Bazel. Runtime is a `#![no_std]` Rust staticlib with `panic = "abort"` and
  a C ABI (`extern "C"`), linked by Clang. Port the runtime to the new language
  only after the language stabilizes.
- **Generics, meta-programming, and acceleration status (D106, D107, D108,
  D109, D110, D111, D112, D113, D122, D123, D126, D127, D128, D129, D130,
  D131, D132, D133, D134, D135, D136, D137, D138, D139, D140, D141, D142, D143, D144, D145, D146, D147, D148, D149, D150, D151, D152, D153, D154, D155, D156, D157, D158, D159, D160, D161, D162, D163, D164, D165, D166, D167, D168, D169, D170, D171, D172, D173, D174, D175, D176, D177, D178, D179, D180, D181, D182, D183, D184, D185, D186, D187, D188, D189, D190, D191, D192, D193, D194, D195, D196, D197, D198, D199, D200, D201, D202, D203, D204, D205, D206, D207, D208, D209, D210, D211, D212, D213, D214, D215, D216, D217, D218, D219, D220, D221, D222, D223, D224, D225, D226, D227, D228, D229, D230, D231, D232, D233, D234, D235, D236, D237, D238, D239, D240, D241, D242, D243, D244, D245, D246, D247, D248, D249, D250, D251, D252, D253, D254, D255, D256, D257, D258):** built-in
  `List[T]`/`Option[T]`/`Result[T, E]` generics, top-level generic functions
  and methods with monomorphization (D111/D122), explicit call-site type
  arguments (D123), user-declared generic structs/enums with concrete
  monomorphization (D126), generic operator methods (D127), reverse
  in-place compound operator methods (D136), field/list-element overloaded
  compound operator targets (D137), forward short-circuit boolean
  operator calls (D138), proof-lite internal provenance with deterministic
  unknown/budget causes (D139), proof-lite divisor precision with
  constant path refinement (D140), proof-lite bounded symbolic list-index
  reads (D141), proof-lite exact symbolic list-element writes (D142),
  literal-backed scalar, structural, enum, string, and nested-list symbolic
  list reads (including ragged nested lists D242 and payload-free opaque
  enum variants D243) and direct/nested symbolic-index list writes
  (D226/D227/D228/D229/D230/D231/D232), branching pure return-expression case
  summaries (D233),
  branching `mut ref` effect case summaries (D234), branch-summary condition
  struct/literal path resolution (D235), enum discriminant condition mapping
  with exhaustive case disjunctions (D236), string-equality branch predicate
  instantiation (D237), struct-field/list-element string-condition predicate
  mapping (D238), direct enum-parameter payload template/condition mapping
  with unrefined summary guards (D239), nested enum payload mapping through
  mapped enum paths (D240), nested enum literal-list symbolic selection
  (D241), ragged nested literal-list symbolic selection (D242), payload-free
  opaque enum conditional discriminant relation (D243), and
  proof-lite proved value-call summaries (D143), immutable-ref/statement-
  call summaries (D144), repeated-match enum payload preservation (D145), and
  call-site precondition assumptions with requires-only summary coverage
  (D146), clause-free call summary coverage (D147), `mut ref` call
  summaries with scalar statement effects (D148), mutating expression-call
  writeback for direct assignment/return (D149), struct/enum aggregate
  `mut ref` effect transfer (D150), and static string/list literal templates
  inside aggregate effects (D151), mutable-environment evaluation for nested
  mutating calls (D152), parameter-backed list element-write effects (D153),
  single symbolic-index list element-write effects (D154), and
  parameter-backed string length/origin effects (D155), and parameter-backed
  string container values (D156), list value-replacement effects (D157), and
  nested element write effects (D158), nested string effects (D159), and
  struct-parameter field path symbols (D160), derived struct-field path
  substitution (D161), literal-backed caller path resolution (D162), and
  value-parameter struct field resolution (D163), and literal value-list
  argument resolution (D164), constant-instantiated symbolic-index write
  resolution (D165), enum parameter/field value transfer (D166), pure
  return-expression templates (D167), branching pure return cases (D233),
  branching `mut ref` effect cases (D234), branch-summary condition
  struct/literal paths (D235), enum discriminant condition mapping (D236),
  string-equality branch-condition predicates (D237), struct-field/
  list-element string-condition predicates (D238), enum payload
  template/condition mapping with unrefined summary guards (D239), nested
  enum payload mapping through mapped enum paths (D240), nested enum
  literal-list symbolic selection (D241), ragged nested literal-list symbolic
  selection (D242), payload-free opaque enum conditional discriminant relation
  across selection and summary case instantiation (D243),
  tainted-havoc fallback for unknown
  `mut ref` effects (D168), path-backed havoc lists with tainted element reads
  (D169), reverse operator call summaries (D170), short-circuit operator call
  summaries (D171), loop call-mutation havoc (D172), distinct
  constant-offset symbolic list write keys (D173), compound-assignment
  RHS-before-target evaluation order (D174), built-in boolean short-circuit
  side-effect gating (D175), deferred-operand local refresh (D176),
  failed-mutating-literal-field gating (D177), contract-clause mutation
  tracking (D178), list-literal item side-effect modeling (D179), and
  discarded expression-statement side effects (D180), and nested place-chain
  index-read side effects (D181), nested fresh-list constant-index writes
  (D182), deeper fresh-list constant-index writes (D183), multi-key
  symbolic-list summary transfer (D184), linear equality path refinement
  (D185), scaled-coefficient linear equality refinement (D186),
  deterministic fresh nested-list element reads (D187), and nested
  fresh-shape list-template materialization in `mut ref` symbolic summaries
  (D188), nested fresh-shape leaf-template materialization (D189), and shared
  synthetic template identity (D190), compatible aliasable symbolic writes
  (D191), nested summary sibling-fact preservation (D192), summary
  pairing-metadata propagation (D193), compatible constant/symbolic
  list-write composition (D194), path-disjoint list write keys (D195), and
  path-disjoint summary write transfer (D196), caller-context summary
  writes (D197), expression-call context propagation (D198),
  variable-divisor sign bounds (D199), nonlinear multiplication sign bounds
  (D200), canonical nonlinear monomial identities (D222), variable-divisor
  quotient/remainder relations (D223), unknown-dividend-sign variable-divisor
  relations (D224), conditional remainder bounds for unknown-sign dividends
  (D225), unknown-sign nonzero-divisor quotient magnitude bounds (D244), DNF cube normalization/subsumption for repeated nested symbolic writes (D245), unknown-sign nonzero-divisor shared identity and conditional remainder bounds (D246), deferred plain-local nested place-chain index-step refresh (D247), shape-changing nested literal-list symbolic writes (D248), partial tuple destructuring with unmodeled fields (D249), place-target operator compound summaries and literal symbolic place reads (D250), partial parallel assignment with unmodeled RHS targets (D251), vector length constants (D252), vector literals and constant lane reads (D253), literal vector operations (D254), lane-wise vector operators (D255), symbolic vector lane reads (D256), constant vector lane writes (D257), branching aggregate return summaries (D258), literal-backed symbolic list reads (D226), small-dividend
  division/remainder identities (D201), and
  nonzero-divisor remainder bounds (D202), zero-dividend division/remainder
  identities (D203), structural tuple types/literals with numeric field
  places (D204), parenthesized tuple destructuring statements (D206), tuple
  match patterns with pattern-matrix reachability/exhaustiveness (D207),
  proof-lite structural tuple modeling (D208), structural tuple equality and
  inequality (D211), lexicographic tuple ordering (D212), tuple patterns in
  enum variant fields (D213), guarded tuple match arms (D217), CFG
  predecessor/dominance/frontier/back-edge
  analyses (D209), CFG block liveness analysis (D210), and CFG move/drop-state
  analysis (D214) exist;
  traits/bounds and generic ABI/export signatures remain future work ordered
  after named
  modules/separate compilation (D107; named module/visibility/stable symbols
  are implemented in D109, and separate compilation/module object caching for
  multi-module native executables in D110, generic functions in D111), the
  acceleration substrate (target/CPU/opt profiles plus typed SIMD IR
  primitives) is implemented in D112 with language SIMD/parallelism/GPU tracks
  gated behind later decisions, pure compile-time constants (D107 Level 1) are
  implemented in D113, and higher language-level meta-programming (macros/
  `comptime` beyond pure constants/reflection/derives/syntax extensions) is a
  gated future direction with no syntax/evaluator until a new decision (D107:
  typed staged evaluator, hygiene/provenance, budgets/capabilities, inspectable
  expansions, caching, measurement gate). While doing current slices,
  centralize type/ABI classification and generic recursion helpers rather
  than scattering new `List`/`Option`/`Result` matches, keep parser/resolver/
  backend stage boundaries, and do not add ad-hoc macro-like source rewriting
  or codegen hooks. See D106/D107 and the plan's “Future goals” section.
- **No `unsafe` in programs written in the new language.** General C FFI is
  out of scope; the narrow Rust interop bridge in both directions is the only
  exception, and it must stay explicit and auditable:
  - stable C ABI: `extern "C":` + `--link`, `export "C"` + `--library` +
    `runtime --host` (design §3.5, D016–D025);
  - C ABI lists (D036, D095, D097): `List[T]` over `Int`, `Bool`, `Str`, and
    recursively nested lists maps to `%T.CList { ptr, i64 }` with ownership
    transfer in both directions (octo->Rust moves the local; Rust->octo
    wrapper takes ownership and octo drops/frees; returns are caller-owned
    and freed with `octo_free`; `Int` elements are contiguous `i64`, `Bool`
    elements one byte `0`/`1`, `Str` elements are `%T.CStr { ptr, i64 }` whose
    string buffers also transfer ownership with non-owned octo elements
    cloned via `octo_str_clone`, and nested-list elements are `%T.CList`
    converted recursively with every level's array ownership transferring;
    `%T.CList` is emitted only when used). Scalar `Option[Int]`/`Option[Bool]`
    map to `%T.COption { i64, i64 }` (tag 0 `Some`, 1 `None`, `i64` payload;
    copy values, D100), and affine `Option[Str]` maps to
    `%T.COptionStr { i64, %T.CStr }` (tag 0 `Some`, 1 `None`; string ownership
    transfers in both directions and non-owned octo strings are cloned via
    `octo_str_clone`; native SysV uses `sret`/`byval` for the 24-byte
    aggregate, wasm32 keeps flattened `(tag, ptr, len)` params and 24-byte
    sret returns, D101), affine `Option[List[T]]` maps to
    `%T.COptionList { i64, %T.CList }` over supported list element types with
    recursive list ownership transfer and the same native/wasm lowering
    (D102), and scalar `Result[ok, err]` over `Int`/`Bool` payloads maps to
    `%T.CResult { i64, i64 }` (tag 0 `Ok`, tag 1 `Err`, `i64`/normalized
    `Bool` payload; copy value, direct native lowering, flattened wasm32
    params with 16-byte sret return, D103), and affine `Result[Str, Str]` maps
    to `%T.CResultStr { i64, %T.CStr }` (tag 0 `Ok`, tag 1 `Err`;
    active-variant string ownership transfer with non-owned clones and
    inactive-payload normalization; native SysV `sret`/`byval` for the
    24-byte aggregate, flattened wasm32 params with 24-byte sret return,
    D104); list elements never include options or results and
    `Option[Result[...]]` stays rejected. Other element types/aggregates,
    nested options, mixed/non-scalar `Result` payloads, references, and all
    lists/options/results on the native Rust ABI stay rejected (`E0009`). The
    same wrappers apply to freestanding wasm32 C exports.
  - D393 replaces the C export/extern six-GP-slot wrapper limit with a shared
    SysV x86-64 argument placement planner in `abi.rs`: scalar/`Str`/list/
    option/result/struct/enum/tuple arguments fill six GP slots (hidden
    `sret` reserves slot 0), two-slot aggregates spill whole to the stack
    (`byval` on LLVM, inline words on owned) instead of splitting, memory
    aggregates are always stack-placed and do not consume GP slots, outgoing
    stack areas are 16-byte aligned, and signatures fail only when stack bytes
    exceed signed 32-bit displacements. The pinned Rust ABI profile stays
    six-slot.
  - pinned native Rust ABI: `extern "Rust":` / `export "Rust"` and
    `build --rust-crate` generated Rust crates (D026–D028), pinned to the
    measured `rust-1.96.0-x86_64-unknown-linux-gnu` profile (no aggregates or
    owned `Str` returns on the native ABI; C ABI remains the stable boundary).
  Library mode keeps octo internals `internal` and emits no `@main`; Rust
  `std` hosts link octo libraries plus one host-compatible runtime archive
  (never the full runtime). Callbacks, threads, and manifest-driven Cargo
  automation are deferred.
  - freestanding wasm32 library module: `--library --target
    wasm32-unknown-unknown` on `build`/`emit`, `export "C"` only (exactly one
    C export required; `extern` declarations, `export "Rust"`, `--link`, and
    `--rust-crate` rejected), `"wasm-export-name"` + `@llvm.used` exports,
    memory + `octo_alloc`/`octo_free`/`octo_runtime_finish` exported, and
    the zero-import `#![no_std]` runtime in `crates/runtime/src/wasm.rs`
    (D029). That runtime is compiled by `build.rs` with
    `rustc --target wasm32-unknown-unknown -C panic=abort`, so the compiler
    build requires the `wasm32-unknown-unknown` rustup target; runtime C ABI
    lengths must stay `i64` to match the IR declarations. Native IR snapshots
    must stay unchanged (wasm attributes/`@llvm.used` are gated on
    `Target::Wasm32`). Freestanding wasm has no stdout: `octo_print*` and
    `octo_abort` trap via `unreachable`.
- **Canonical formatter (`octo fmt [--check] [<file>]`, D034):** line-oriented;
  it must preserve comments (trailing/standalone), string semantics, the
  lexer token-kind stream, and be idempotent. `--check` never writes and exits
  1 with the documented stderr message when unformatted; invalid sources use
  the normal lexer/parser diagnostic and are untouched; success (and in-place
  formatting) is silent. `<file>` omitted resolves manifest `entry`. Keep the
  fixture sweep in `crates/cli/tests/fmt.rs` green; do not add reflow/wrapping,
  import traversal, or config without a new decision.
- **Forward-engineering design (`docs/forward-design.md`, D125):** the
  canonical research-backed, design-only staging document for gated epics
  (generics/traits, higher meta levels, structured concurrency/acceleration,
  module interfaces/separate compilation, closures/patterns/custom indexing/
  CFG view, proof-lite generalization). It records proposed directions,
  rejected alternatives, compiler extension points, staged slices, exit
  criteria, open questions, and cross-epic dependencies, but authorizes
  nothing by itself; each implementation slice still needs its own decision.
  Do not add status/milestone history or measured totals there.
- **Repository development tool (`octo-dev`, D105):** std-only workspace
  member `crates/devtool` built from `std` + `octo-compiler`; no third-party
  dependencies and no public `octo` CLI flags. `refresh [--check]` regenerates
  the exact UI/LLVM snapshots from the compiler library; `outline <file>`
  prints a deterministic single-file source outline without following imports
  (D113; usage errors exit 2, file/parse errors exit 1); `map <file>`
  prints a deterministic single-file module map without following imports,
  `show <file> <name>` prints one declaration's detail, and `deps <file>`
  prints transitive imports in dependency order with repository-relative paths
  and fails on import cycles (D387); `counts
  [--check|--write]` derives compiler unit tests, UI/run/oracle/trace/prove
  case counts, and wasm C exports, and keeps the block between
  `<!-- octo-dev counts begin -->` and `<!-- octo-dev counts end -->` in
  `docs/handover.md` fresh; `audit` checks decision headings/unique contiguous
  ids/references, `D001–DNNN` and `current DNNN suite` markers, diagnostic
  codes, fixture layout, snapshot presence, counts freshness, and the
  canonical document roles/duplication guard (D124/D125). `bench save
  <baseline> [fixture] [samples]` and `bench compare <baseline> [fixture]
  [samples] [tolerance-pct]` measure compiler self-profile medians through the
  library, record host/Rust/Clang/fixture/sample context, and exit 1 when a
  saved-baseline tolerance ratchet regresses (D386). Regenerate snapshots
  with `octo-dev refresh` and the counts block with `octo-dev counts
  --write`; `octo-dev audit` must pass. Decision file order is not enforced
  because backfilled decisions (D051/D052 after D053) may be out of order.
- **Package manifest (`octo.toml`, D033):** current directory only and only
  when `<file>` is omitted; `[package] name` (ASCII letters/digits/`_`/`-`)
  and `entry` (relative path) are the only supported keys; the parser is
  dependency-free and strict (`#` comments and `\"`/`\\` escapes allowed;
  unknown sections/keys, duplicates, malformed strings, invalid names, and
  missing fields are line-located exit-1 errors). With a manifest, `build`
  default outputs use `name` (`<name>`, `lib<name>.a`, `<name>.wasm`), `-o`
  wins, and `--rust-crate` uses `name` as the package stem; explicit files
  keep the old defaults and ignore the manifest. Do not add dependencies,
  workspaces, profiles, or upward discovery without a new decision.
- **No unmeasured claims.** In docs or comments, distinguish measured facts
  from targets or expectations.

## Toolchain

- `rust-toolchain.toml`: Rust 1.96.0.
- Reference backend: `/usr/bin/clang-19`. Also available:
  `/usr/lib/llvm-19/bin/{clang,llc,opt,wasm-ld}`.
- The compiler driver resolves Clang in this order: `OCTO_CLANG` environment
  variable, then `clang-19`, then a clear diagnostic. Never silently fall back
  to `clang` 10 on this host.
- llvm-19 is the pinned reference. Newer LLVM versions are tested through the
  same textual-IR tests; upgrading is a driver change, not a compiler rewrite.
- Clang/LLVM CI matrix (D035): `scripts/ci.sh [clang ...]` is the local gate
  (`cargo fmt --all -- --check`, then `OCTO_CLANG=<clang> cargo test
  --workspace` per executable, default `clang-19`);
  `.github/workflows/ci.yml` runs the same gate on Ubuntu 24.04 with Clang
  19/20/23 from `apt.llvm.org/noble` plus `lld-<N>`, Rust 1.96.0 with the
  wasm target, and Node 22. Every CLI test helper must keep inheriting
  `OCTO_CLANG` (never remove it) so each matrix leg exercises the selected
  compiler; `OCTO_RUNTIME` stays removed. Measured legs and the honest
  "workflow not run on GitHub" note are in `docs/ci-matrix.md` and D035.
- `clang-19 --target=wasm32-unknown-unknown` drives `wasm-ld`; the
  `wasm32-unknown-unknown` Rust target must be installed for `build.rs` to
  compile the freestanding wasm runtime (D029). Node 22 is the wasm host used
  by tests/examples (`tests/wasm/host.mjs`, `examples/wasm_host.mjs`).
- Native `build`/`run` without `--link` use a warm executable cache (D030)
  keyed by IR, Clang path/version, runtime digest, and compile flags; entries
  live under `$XDG_CACHE_HOME/octo` or `$HOME/.cache/octo`. `OCTO_CACHE=0`
  disables the cache, `OCTO_CACHE_DIR` overrides the directory (empty is an
  error), and tests should isolate caches with `OCTO_CACHE_DIR`. `--link`
  builds bypass the cache; D134 caches native static-library archives
  (`lib-<digest>`, keyed by IR, Clang path/version, `ar` path/version, and
  flags), freestanding wasm library modules (`wasm-<digest>`, keyed by target
  triple, IR, Clang path/version, embedded wasm runtime digest, flags, and
  runtime export symbols), and generated `--rust-crate` archives (library
  cache). `crates/compiler/build.rs` exposes the embedded runtime digests as
  `OCTO_RUNTIME_DIGEST` and `OCTO_WASM_RUNTIME_DIGEST`; keep its digest
  helper in sync with `driver::cache_digest`.
- Record development-loop timings with
  `cargo test -p octo-cli --test baseline -- --ignored --nocapture` and
  append dated results to `docs/benchmarks.md`; the harness makes no timing
  assertions and no performance budgets are enforced. Compiler phase timings
  are printed to stderr by `octo check|emit --self-profile` and can be saved
  and compared with `octo-dev bench save|compare` (host/toolchain context is
  always recorded; no test asserts timings) (D386).
- `octo test <file> [-k <text>] [--list]` (D031): `-k` is a case-sensitive
  substring filter on test names applied to both running and listing;
  `--list` prints matching names one per line in declaration order with no
  summary; a filter matching zero tests exits 2 with an explicit error on
  stderr and empty stdout; usage errors exit 2. Keep this behavior stable
  unless a new decision extends it (no regex/tags/seeds/parallelism yet).

## Token-efficient code rules

- Prefer one generic / `impl Trait` (or equivalent) API over near-copies;
  extract shared logic when it appears twice.
- Prefer derives and existing macros over hand-rolled trait impls; do not
  paste macro-expanded output into chat or the repo.
- Prefer iterators, `?`, and early returns over nested match boilerplate.
- Let types and bounds document the code; do not restate them in comments.
  Name a standard pattern when it fits instead of re-explaining it.
- Change the smallest surface: the generic/helper, not every call site;
  edit unexpanded source only.
- After each change, typecheck/compile before rewriting; fix the error do not
  regenerate the whole file.
- Per task: state the goal and reuse constraint, verify with the check/build
  and named tests, and leave drive-by refactors outside that API out of scope.
- Do not copy-paste functions to tweak types, hand-write trait impls when a
  derive/generic impl exists, or rewrite for clarity without a reuse
  constraint.

## Working style

- Start with the smallest end-to-end slice. Get `main → LLVM IR text → clang-19
  → executed binary` working before expanding the language.
- Prefer `cargo test`; keep the test harness self-contained and dependency-light.
- When a design question is unresolved during implementation, choose the
  reversible option consistent with `docs/design.md` and record the decision
  in `docs/handover.md` or the relevant doc.
- Leave the working tree clean after commits; do not commit generated build
  artifacts.
