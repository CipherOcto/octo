# Handover

> **Canonical role:** current state, derived counts, pitfalls, immediate next slice, and host environment (no milestone archive or roadmap duplication).

Date: 2026-12-26
Repo: `/mnt/kingston/projects/tools/octo`

## Current state

M0, M1, M2, M3, and M4 are complete and green, together with the post-M3
Rust-interop slices (stable C ABI both directions, pinned native Rust ABI,
generated Rust crates), the freestanding wasm32 library exporter, packaging
and tooling (warm cache, filtered tests, check stripping, manifest, canonical
formatter, Clang/LLVM matrix, `octo-dev`), language/operator place and
method/associated-function slices, proof-lite slices, C-ABI list/`Option`/
`Result` mappings, named modules with separate compilation for multi-module
native executables, generic functions/members and explicit call-site type
arguments, pure compile-time constants and prelude-as-source, the typed
textual LLVM IR substrate with target/optimization profiles, fixed-width SIMD
vectors with indexing/lane places/length/reductions/printing/min-max/reverse,
structured `parallel_map` with optional context, the permanent canonical
document-role contract and audit gate (D124), the research-backed
forward-engineering design document and role extension (D125), generic
user structs/enums with concrete monomorphized instances (D126), and generic
operator methods over the forward/reverse/unary/in-place families (D127),
and custom indexing read/simple-assignment methods (D128), and the canonical
in-memory module interface/fingerprint foundation (D129), the derived
typed CFG analysis view over structured MIR (D130) with dominance analysis
queries (D209) and block-level liveness (D210), qualified module
access with import aliases (D131), explicit `pub import` re-exports with
visibility closure (D132), struct field visibility (D133), and
content-addressed caching for native static-library archives, freestanding
wasm library modules, and generated Rust crate archives (D134), semantic
module interface identities in separate-compilation module object/executable
cache keys (D135), reverse in-place compound operator methods (D136),
field/list-element overloaded compound targets (D137), and forward
short-circuit boolean operator calls (D138), proof-lite internal clause
provenance with deterministic unknown/budget causes (D139), proof-lite
divisor precision with constant path refinement (D140), bounded symbolic
list-index reads with conservative abstraction fallback (D141), exact
symbolic list-element writes with alias-havoc fallback (D142),
intra-program proved value-call summaries (D143), immutable-ref/
statement-call summaries (D144), repeated-match enum payload preservation
(D145), call-site `requires` assumptions with requires-only summary coverage
(D146), clause-free call summary coverage (D147), and `mut ref` call
summaries with preserved parameters and scalar statement effect transfer
(D148), and direct assignment/return mutating expression-call writeback
(D149), and struct/enum `mut ref` aggregate effect transfer
(D150), and static string/list literal templates inside aggregate effects
(D151), and mutable symbolic-environment evaluation for nested mutating
calls (D152), parameter-backed list element-write effects (D153), and
single symbolic-index list element-write effects (D154), parameter-backed
string effect templates (D155), container string effect templates (D156), and
list value-replacement effects (D157), nested element effects (D158), and
nested string effects (D159), struct-parameter field path symbols (D160),
derived struct-field path substitution (D161), literal-backed caller paths
(D162), value-parameter struct fields (D163), literal value-list arguments
(D164), constant-instantiated symbolic-index writes (D165), enum
parameter/field value transfer (D166), pure return-expression templates
(D167), conservative tainted-havoc fallback for unknown/uninstantiable
`mut ref` effects (D168), path-backed havoc lists with tainted element reads
(D169), reverse operator call summaries (D170), short-circuit operator call
summaries (D171), loop call-mutation havoc for invariant preservation (D172),
distinct constant-offset symbolic list write keys (D173), compound-
assignment RHS-before-target evaluation order (D174), built-in boolean
short-circuit side-effect gating (D175), deferred-operand local refresh
(D176), failed literal-field mutation gating (D177), contract-clause mutation
tracking (D178), list-literal item side-effect modeling (D179), and
discarded expression-statement side effects (D180), nested place-chain
index-read side effects (D181), nested fresh-list constant-index writes
(D182), deeper fresh-list constant-index writes (D183), multi-key
symbolic-list summary transfer (D184), linear equality path refinement
(D185), scaled-coefficient linear equality refinement (D186),
deterministic fresh nested-list element reads (D187), nested fresh-shape
list-template materialization in `mut ref` symbolic summaries (D188),
nested fresh-shape leaf-template materialization (D189), shared synthetic
template identity (D190), compatible aliasable symbolic writes (D191), and
nested summary sibling-fact preservation (D192), and summary pairing-metadata
propagation (D193), and compatible constant and symbolic list-write composition
(D194), path-disjoint list write keys (D195), and path-disjoint summary write
transfer (D196), caller-context summary writes (D197), expression-call
context propagation (D198), variable-divisor sign bounds (D199), nonlinear
multiplication sign bounds (D200), small-dividend division/remainder
identities (D201), nonzero-divisor remainder bounds (D202), unknown-sign
nonzero-divisor quotient magnitude bounds (D244), DNF cube
normalization/subsumption for repeated nested symbolic writes (D245),
unknown-sign nonzero-divisor shared identity and conditional remainder bounds
(D246), deferred plain-local refresh for nested place-chain index steps
(D247), shape-changing nested literal-list symbolic writes (D248), partial
tuple destructuring with unmodeled fields (D249), place-target operator
compound summaries and literal symbolic place reads (D250), partial parallel
assignment with unmodeled RHS targets (D251), vector length constants
(D252), vector literals and constant lane reads (D253), literal vector operations
(D254), lane-wise vector operators (D255), symbolic vector lane reads
(D256), constant vector lane writes (D257), branching aggregate return summaries (D258), zero-dividend
division/remainder identities (D203), structural tuple types/literals with numeric field places
(D204), the Octo 🐙 rebrand (`octo` CLI/tooling, `.octo` sources,
`octo_*` runtime/IR symbols, and `octo.toml` manifests, D205), and
parenthesized tuple destructuring statements (D206), tuple match patterns
with pattern-matrix reachability/exhaustiveness (D207), proof-lite structural
tuple modeling (D208), structural tuple equality/inequality (D211),
lexicographic tuple ordering (D212), tuple patterns in enum variant fields
(D213), CFG block liveness analysis (D210), CFG move/drop-state analysis
(D214), public contract signatures in canonical module interfaces (D215), and
canonical module interface text parsing/validation (D216), guarded tuple
match arms (D217), persisted/validated module interface cache artifacts
(D218), multi-module native static-library separate compilation (D219), and
multi-module freestanding wasm library separate compilation (D220), and
multi-module generated Rust crate module-archive reuse (D221), and canonical
nonlinear monomial identities in proof-lite (D222), and exact variable-divisor
quotient/remainder relations (D223), and unknown-dividend-sign relation
extensions (D224), and conditional remainder bounds for unknown-sign dividends
(D225), and literal-backed symbolic list reads (D226), and structural literal-backed
symbolic list reads (D227), and enum literal symbolic list reads (D228), and
string literal symbolic list reads (D229), and nested literal list symbolic
reads (D230), literal-backed symbolic list index writes (D231), and nested
literal-backed symbolic list index writes (D232), branching pure
return-expression summaries (D233), and branching `mut ref` effect summaries
(D234), branch-summary path conditions over struct/parameter fields (D235),
and enum/Option/Result discriminant condition mapping with exhaustive case
disjunctions (D236), and string-equality branch-condition predicate
instantiation (D237), struct-field/list-element string-condition predicate
mapping (D238), and direct enum-parameter payload template/condition mapping
with unrefined summary guards (D239), and nested enum payload mapping through
mapped struct/tuple fields and literal list elements (D240), nested enum
literal-list symbolic selection (D241), and ragged nested literal-list
symbolic selection (D242), and payload-free opaque enum conditional
discriminant relation (D243), and DNF cube normalization/subsumption for
repeated conditional nested symbolic writes (D245), and unknown-sign
nonzero-divisor shared identity and conditional remainder bounds (D246),
deferred plain-local nested place-chain index-step refresh (D247),
shape-changing nested literal-list symbolic writes (D248), partial tuple
destructuring with unmodeled fields (D249), and place-target operator
compound summaries and literal symbolic place reads (D250), and partial
parallel assignment with unmodeled RHS targets (D251), vector length
constants (D252), vector literals and constant lane reads (D253), and
literal vector operations (D254), lane-wise vector operators (D255), and
symbolic vector lane reads (D256), constant vector lane writes (D257), and
branching aggregate return summaries (D258).

The canonical pipeline is:

```text
source(s) + imports/prelude (+ extern "C" declarations / export "C" defs)
  -> lexer (source-tagged spans) -> per-file module ASTs + import edges
  -> resolve/types (per-module visible scopes) -> typed HIR
  -> borrow check -> owner lowering (contracts/asserts become Check stmts)
  -> structured MIR -> LLVM IR text (executable or library mode) -> clang-19
                    \-> trace interpreter            (--link libraries optional)
typed HIR -> proof-lite (`prove`) -> proved/unknown/failed report
```

Measured on the current host (2026-12-27, current D258 suite):
`cargo test --workspace` passes, `cargo fmt --all -- --check` is clean,
`octo-dev audit`, `counts --check`, and `refresh --check` are clean, and the
Clang matrix is green on Clang 19.1.7, 20.1.8, and 23.1.9 (see
`docs/ci-matrix.md`). The generated block below is the canonical home for
derived test/fixture/export totals; do not duplicate those numbers elsewhere.
The full workspace suite includes compiler library tests, CLI integration suites
(`m0`, `cache`, `modules`, `accel`, `parallel`, `interop`, `rust_to_octo`,
`rust_native`, `wasm`, `strip`, `manifest`, `fmt`, `baseline`, `oracle`,
`trace`, `prove`, `runner`), `octo-dev` unit/integration tests, and the
formatter fixture sweep.

## Derived counts

Generated by `cargo run -q -p octo-dev -- counts --write` (D105); do not edit
the block by hand. `octo-dev audit` fails when it is stale.

<!-- octo-dev counts begin -->
| fact | count |
|---|---|
| compiler unit tests | 260 |
| UI cases | 183 |
| run cases | 59 |
| oracle cases | 73 |
| trace cases | 41 |
| prove cases | 229 |
| wasm C exports | 32 |
<!-- octo-dev counts end -->

Self-contained verification commands:

```sh
./scripts/ci.sh                # fmt check + full workspace tests under clang-19
./scripts/ci.sh clang-19 clang-20 clang-23   # full Clang matrix
cargo test --workspace
cargo run -q -p octo-dev -- audit
cargo run -q -p octo-dev -- counts --check
cargo run -q -p octo-dev -- refresh --check
```

Host-specific manual interop/wasm examples are listed in `README.md`; timings
are recorded in `docs/benchmarks.md`; matrix details are in
`docs/ci-matrix.md`.

## Pitfalls and notes to carry forward

- **IR snapshots are exact and path-sensitive** (embedded source path in trap
  and check strings). Update them deliberately via `octo emit ... --emit=ll`
  after inspecting diffs; add new snapshots as fixtures under `tests/ui/`.
  Contract checks add `check_ok`/`check_fail` blocks and `.trap.N` strings
  before arithmetic traps in emission order.
- **Octo branding (D205):** use `octo`/`octo-*`/`octo_*`/`.octo`/`octo.toml`
  naming everywhere; do not reintroduce legacy naming or add compatibility
  aliases without a new recorded decision.
- **Tuples (D204):** tuple values are structural aggregates with
  left-to-right fields; `Copy` iff all elements are `Copy`, and generated
  LLVM drop/clone helpers process elements left-to-right. Numeric fields
  (`tuple.0`) are places and reuse D038/D039/D042/D043 place lowering; tuple
  patterns/destructuring, `print`/`len`, tuple `ref` elements, and tuple
  const/ABI/extern/export forms remain rejected; D211 adds structural tuple
  `==`/`!=` for recursively equality-comparable elements
  (`Int`/`Bool`/`Str`/tuples), and D212 adds lexicographic `<`/`<=`/`>`/`>=`
  for recursively `Int`/tuple-of-`Int` elements.
  Parenthesized destructuring statements `(p1, p2, ...) = expr` (D206) declare
  fresh locals (rejecting duplicate/already-declared names), flatten nested
  patterns and `_` wildcards into HIR/MIR `Destructure` targets, evaluate the
  RHS once, consume affine RHS tuples as a whole, and drop wildcard affine
  leaves; the LLVM path uses `extractvalue` chains and sets destination drop
  flags, and RHS traps are recorded in the CFG view. Keep
  D042/D043 unparenthesized forms unchanged. Tuple `match` patterns (D207)
  reuse parenthesized tuple syntax with literals, bindings, `_`, and nested
  tuples, run matrix reachability/exhaustiveness diagnostics before lowering,
  and lower to hidden-local `Block`/`Assign`/`If`/`Destructure` statements so
  existing borrow/MIR/interpreter/LLVM/CFG/proof paths stay in parity; enum
  matches remain variant-based and reject wildcard/literal patterns as
  variant patterns, while D213 allows tuple/destructure patterns (nested
  tuples and `_`) in variant fields such as `case Pair.P((a, b)):`. D217 adds
  guarded tuple arms (`case Pattern if expr:`): guards may reference arm
  bindings, evaluate against a cloned scrutinee so false guards fall through
  without consuming affine values, are excluded from reachability coverage
  and exhaustiveness, and reject non-Bool/enum guards (`E0004`). Partial
  moves out of place chains, `print`/`len`, tuple `ref` elements,
  tuple/pattern parameter or `let` syntax, or-patterns, reference patterns,
  enum patterns nested inside tuple patterns, and tuple
  const/ABI/extern/export forms remain rejected. Proof-lite (D208) models
  structural tuples through the shared symbolic field/path machinery
  (parameters, literals, numeric fields, nested tuple/struct/list shapes,
  destructuring bindings, tuple return summaries, D207 tuple match guards,
  D211 tuple equality/inequality, and D212 tuple ordering), while uses of
  tuple elements outside the fragment (vectors) stay `unknown`; partial
  destructuring binds modeled targets and leaves only unmodeled targets
  absent (D249). Keep tuple IR keys/helpers deterministic if extending the
  slice.
- **Runtime embedding:** both runtime archives are compiled by
  `crates/compiler/build.rs` and embedded with `include_bytes!`; do not turn
  `octo-runtime` into a normal Cargo dependency (test builds unwind and use
  `std`, conflicting with the `#![no_std]` panic handler). Keep the
  `rust_eh_personality` shim in the full runtime (`lib.rs`), and keep it out
  of `host.rs`; `runtime_core.rs` is shared and must stay `#![no_std]`-free
  internally (the crate root sets `#![no_std]`).
- **Ref syntax:** parameters are `name: ref T` / `name: mut ref T`; calls pass
  a variable directly (`bump(n)`), not `bump(ref n)`. Ref args must be a local
  variable or another ref parameter.
- **Struct/enum methods and associated functions (D037, D040, D041):**
  declarations are top-level `def Type.name(...):` on structs or enums only.
  A leading `self` parameter with the owner type declares an instance method
  (`value.name(args)`), while no leading `self` declares an associated
  function (`Type.name(args)`). Neither can be exported, `.clone()` is
  reserved, and the `(Type, name)` namespace is shared with enum variants
  (variant conflict is rejected). Calls desugar to `Callee::Function` with the
  receiver first for methods and no receiver for associated functions;
  HIR/LLVM names are `Type.name` / `@octo_fn_Type.name`. `ref`/`mut ref`
  receivers require a variable like ordinary ref arguments (no chained
  temporary receivers for those modes). Enum methods reuse existing match/move
  rules: matching a `ref` affine enum by value is rejected, so use
  `match self.clone():`. Do not add traits or dynamic dispatch without a new
  decision/tests.
- **Place assignment (D038):** target chains are rooted in a local or
  reference parameter (`p.x`, `p.inner.x`, `xs[i]`, `b.nums[1]`,
  `xs[i].field`, `self.x`); temporaries/call results and non-place targets
  are rejected. Evaluation order is RHS first, then target index expressions;
  old affine values are dropped before the new value is stored and copy
  places skip the drop. Assigning through an immutable `ref`, while the root
  is borrowed, or after it was moved is `E0006`. HIR `Stmt::AssignPlace`
  lowers to one MIR `Stmt::AssignPlace { place, ty, value }`; keep LLVM place
  pointers (`GEP` + bounds check) and the interpreter's shared-slot mutation
  in sync. Proof-lite treats place assignment as out of fragment (`unknown`).
  Do not add tuple/pattern destructuring, custom-index place chains, or
  mutation through temporaries without a new decision/tests.
- **Compound assignment (D039):** `x op= v` and `place op= v` for `+=`, `-=`,
  `*=`, `/=`, `%=` (`Int` all five, `Str +=` only). Lowering emits one MIR
  `Stmt::CompoundAssign { place, ty, op, value, span }` after evaluating the
  RHS and computing target indices; the old value is loaded once, the shared
  binary operation runs (traps at the compound operator span), the old affine
  value drops after computing the new value, and then the store happens. RHS
  operands are read non-moving like binary operands. Keep the lexer/formatter
  token spelling and the interpreter's local-vs-place trace logging in sync;
  proof-lite reports `unknown` for field/list-element and out-of-fragment
  compound targets, while D048 models built-in whole-local `+=`/`-=`/`*=` in
  the linear fragment. For user struct/enum targets, D046 dispatches
  to in-place `op_iadd`/`op_isub`/`op_imul`/`op_idiv`/`op_imod` methods
  (`self: mut ref T`, return `None`) as ordinary HIR calls on locals or D137
  `OperatorCompoundPlace` place calls on field/list-element targets, and
  D047 falls back to binary `op_*`/`op_r*` dispatch plus local/place
  assignment when the in-place method is absent (mismatched result type
  `E0004`; affine by-value target move-outs and vector-lane overload targets
  rejected). Place targets evaluate the RHS before target indices, evaluate
  indices once, pass `CallArg::PlaceRef` for `ref`/`mut ref` target
  parameters (LLVM place pointer; interpreter writeback), and lower binary
  fallbacks through `Stmt::AssignPlace`. Do not add tuple/pattern
  destructuring, custom-index compound targets, or compound assignment
  through temporaries without a new decision/tests.
- **Custom indexing (D128):** user structs/enums opt into existing `value[i]`
  reads and variable-only `value[i] = v` writes through ordinary instance
  methods `op_index_get` (2 params, non-`None` return) and `op_index_set`
  (3 params, `self: mut ref Owner`, `None` return); the resolver desugars
  them to normal `Callee::Function` calls with generic inference/
  monomorphization and receiver/index/value left-to-right evaluation, so
  borrow, MIR, interpreter, proof-lite, and LLVM stay unchanged. Built-in
  List/Vector indexing keeps precedence, reads require a place base, and
  custom index results are values rather than places: projections, `.clone()`,
  compound/swap/parallel targets, and field/list-element assignment receivers
  are rejected. Keep protocol diagnostics (`E0004`) and the resolver tests/
  fixtures in sync; do not add custom-index place chains or custom indexing on
  built-in types without a new decision/tests.
- **Module import aliases (D131):** `import "path" as alias` and
  `import prelude as alias` bind a module qualifier in the importing module's
  top-level namespace while preserving the existing unqualified public-name
  imports (user type names stay program-global and unqualified in annotations/
  patterns). Aliases collide with declarations/imports/other aliases/reserved
  or user type names (`E0008`); malformed aliases are `E0001`; locals shadow
  aliases; alias-as-value, missing members, and private members are `E0003`.
  Qualified lookup covers public top-level functions (including generic calls),
  constants, struct constructors, enum variants/unit variants, and associated
  functions, lowering to ordinary HIR calls/variants/literals with no new
  resolver/HIR/MIR/codegen path. Keep alias-only imports, qualified type
  annotations, qualified `parallel_map` workers, `module.name` syntax, globs,
  and field visibility deferred without a new decision; explicit re-exports
  are handled by D132 below.
- **Struct field visibility (D133):** struct fields are module-private unless
  marked `pub` (`pub name: Type`). Cross-module field access and positional
  struct construction require every accessed/constructed field to be public
  (`E0003` with distinct access/construction hints otherwise); the declaring
  module and its methods/associated functions keep access, public constructor
  functions/methods may expose private-field structs, re-exported types keep
  declaring-module field visibility, generic monomorphization preserves field
  visibility, and enum variants/fields keep existing public behavior. `pub`
  field markers participate in interface render/fingerprints (format/prefix
  v3) and `octo-dev outline`; keep resolver checks and docs/tests in sync.
- **Public re-exports (D132):** `pub import "path"` (optionally with a local
  `as alias` that is not re-exported) re-exports the target module's public
  names through the importing module. Re-export closure follows only explicit
  `pub import` edges transitively; public types carry their public methods/
  associated functions through normal name resolution, while private
  declarations, export-only private functions, and externs are not re-exported.
  Ordinary imports stay non-transitive and aliases stay module-local;
  re-exported names use normal import visibility/collision checks (`E0008`).
  Interfaces carry canonical `re_exports` (`source` + `InterfaceItem`) and use
  format/prefix v4 (`octo-module-interface-v4`/`octo-iface-v4:`, D215) so
  source public signature/name/contract-clause changes invalidate re-exporting
  module fingerprints; keep validation and tests in sync, and add globs only
  with a new decision/tests.
- **Module interfaces (D129, D132, D133, D135, D215, D216):** resolution builds a
  canonical `ModuleInterface` per source module before monomorphization and
  attaches them to `Program::interfaces`; `crates/compiler/src/interface.rs`
  owns item ordering (`kind:name`), sorted unique imports, sorted unique
  re-export records, canonical render, and the versioned 128-bit FNV-1a
  fingerprint (`octo-module-interface-v4`/`octo-iface-v4:`). Only public
  declarations, exported ABI functions (even if private), and externs are
  included; private declarations, tests, and synthetic monomorphized items are
  excluded. Public functions/methods/associated functions carry canonical
  `requires`/`ensures` clause texts in render/fingerprint (D215); contract
  clauses on private functions do not affect interfaces, and bodies/comments
  remain excluded. `ModuleInterface::parse` accepts only canonical
  current-version rendered text (optional trailing newline), validates
  ordering/fingerprint/canonical spelling (D216). Native separate-compilation
  module object cache entries write `iface-<key>` canonical interface text and
  validate it with `parse` on hits; missing or corrupted artifacts recompile
  only that module object (D218), while linker consumption remains absent.
  Multi-module native static libraries (`build --library`) emit scoped
  library IR per code-bearing module: called cross-module user functions stay
  external, all other user functions and helpers stay `internal`, and export
  wrappers stay global; module objects compile with `-fPIC`, cache as
  `lobj-<key>` with validated `iface-<key>`, and archives cache as
  `lib-<key>` keyed by ordered module-object keys and Clang/`ar` identities
  (D219). Multi-module freestanding wasm32 libraries use the same scoped
  per-module path: only the defining module emits/anchors each export wrapper,
  wasm module objects compile with `--target=wasm32-unknown-unknown` into
  `wobj-<key>` plus validated `iface-<key>`, and the linked module caches as
  `wasm-<key>` keyed by ordered module-object keys and the embedded runtime
  digest (D220). Multi-module `--rust-crate` archive builds reuse the native
  scoped `lobj-`/`iface-`/`lib-` path (D221). Single-module libraries,
  `emit`, single-module Rust crates, and `--link` bypass rules stay unchanged.
  Re-export records contain only public items from source modules (no
  export-only/private/extern items). Struct fields render with a `pub ` marker
  when visible and carry visibility in the fingerprint. Bodies/comments/source
  paths do not affect fingerprints, while public signatures/fields/constants/
  imports and re-export targets do. HIR carries declaring module/visibility
  metadata for this grouping and `FieldDef::visible`; monomorphization carries
  it to concrete structs, and MIR carries the interfaces onward. D135 derives
  each code-bearing module's semantic cache identity from its own fingerprint
  plus sorted direct-import fingerprints (`interface::cache_identity`) and
  includes it in module object/executable cache keys; linking still does not
  consume interfaces. Keep validation and tests in sync and add further
  interface-driven behavior only with a new decision/tests.
- **CFG analysis view (D130):** `crates/compiler/src/cfg.rs` derives blocks and
  explicit terminators/edges from structured MIR for `If`, `Loop`,
  `ForRange`/`ForList`, `Match`, `Return`, `Break`/`Continue`, `Check`
  pass/trap splits, and statements with canonical trap sites (`Fallible`
  normal/trap edges; trap descriptions reuse `trap::Trap`). `Cfg::validate`
  checks block ids, edge targets, match-arm uniqueness, and trap-block shape;
  `successors`/`reachable`/`predecessors`/`trap_sites` expose queries, and
  D209 adds deterministic `dominators`, `immediate_dominators`,
  `dominance_frontier`, and `back_edges` over reachable blocks (unreachable
  blocks have empty dominator sets) with differential simple-path tests; D210
  adds `liveness()` returning per-block `live_in`/`live_out` local sets with
  match-arm bindings and loop variables treated as entry definitions; D214
  adds `move_states()` returning per-block `Empty`/`Full`/`Maybe` local
  availability with explicit move/drop/match-binding and loop-join transfer.
  Structured MIR remains executable; the CFG view is analysis-only, calls are
  opaque for interprocedural traps, unreachable MIR continuations may form
  disconnected blocks, and no dataflow consumer or codegen/interpreter path
  uses it yet. Keep it derived from MIR and update tests when MIR control flow
  changes; do not replace structured MIR with it without a new decision.
- **Swap statements (D042):** `place1, place2 = place2, place1` parses to
  `Stmt::Swap` only in the exact reversed two-place form; other multi-target
  forms parse to D043 `ParallelAssign`. Both places are evaluated once (left
  then right), values exchange without drops or move-state changes, and
  swapping the same place is a no-op. Lowering emits one MIR
  `Stmt::Swap { left, right, ty }`; LLVM loads both place pointers/values
  before storing so aliasing and affine payloads are safe; the interpreter
  evaluates both old values before writing back and logs
  `swap <left> <-> <right> | locals: ...`; proof-lite models whole-local swaps
  by exchanging modeled symbols (D048) and marks both roots modified and
  reports `unknown` for place-chain swaps. Keep resolver (`E0004` type mismatch), borrow checker
  (`E0006` immutable-ref/borrowed/moved roots), LLVM, interpreter, and
  proof-lite in sync.
- **Parallel assignment (D043):** `p1, p2, ... = e1, e2, ...` accepts existing
  locals and D038 place chains, one RHS expression per target; the reversed
  two-place form is still D042 `Swap`. Lowering evaluates all RHS expressions
  into hidden scoped temporaries (affine ones moved/registered for drops),
  computes all target places (indices once, left to right), then emits
  ordinary `Assign`/`AssignPlace` stores left to right—so old affine targets
  drop before storing and whole-local targets become live again. Borrow
  checking validates target roots before RHS, evaluates RHS left-to-right
  with per-target move mode, then checks chain roots/index expressions after
  RHS. Proof-lite models whole-local parallel assignment against the
  pre-statement environment and stores left-to-right (D049), while chain
  targets and out-of-fragment values mark all target roots modified and report
  `unknown`; a side-effect-free out-of-fragment RHS leaves only its own target
  unmodeled while sibling targets keep facts, and a failed mutating RHS still
  invalidates all target roots (D251). Trace shows each target assignment in
  order (hidden temps are filtered).
  Do not add tuple/pattern destructuring, assignment declaring locals, or
  swap expressions without a new decision/tests.
- **Operator overloading (D044):** user structs/enums dispatch `+ - * / %
  == != < <= > >=` and unary `-`/`not` to ordinary instance methods `op_add`,
  `op_sub`, `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`, `op_le`,
  `op_gt`, `op_ge`, `op_neg`, `op_not` only when the left/unary operand is a
  user struct/enum and the method exists. Built-in Int/Bool/Str rules take
  precedence, and `and`/`or`, indexing, and built-in types are not
  overloadable. Binary methods must take exactly 2 params
  (self + operand), unary exactly 1 (self); comparisons must return `Bool`,
  arithmetic/`op_neg`/`op_not` any non-`None`; receiver/operand modes reuse
  method rules. Resolver desugars to HIR `Callee::Function` calls with
  receiver first (`@octo_fn_Type.op_name`), so no MIR/LLVM/interpreter/
  proof-lite changes exist; trace logs calls and proof-lite reports `unknown`.
  Missing methods are `E0004` with a `def Type.op_name(...)` hint. Reverse
  methods `op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod`/`op_req`/`op_rne`/
  `op_rlt`/`op_rle`/`op_rgt`/`op_rge` dispatch on a user right operand after
  built-in and forward dispatch (D045); HIR `ReverseCall` evaluates the left
  operand before the right receiver while MIR passes `[receiver, operand]`.
  Missing `!=` auto-negates an existing `op_eq`/`op_req` call; explicit
  `op_ne`/`op_rne` wins, and forward `op_eq` fallback precedes reverse
  dispatch. In-place compound methods `op_iadd`/`op_isub`/`op_imul`/`op_idiv`/
  `op_imod` (`self: mut ref T`, 2 params, return `None`) handle user-type
  `target op= value` as ordinary HIR calls on locals or D137
  `OperatorCompoundPlace` place calls on field/list-element targets (D046);
  missing in-place methods fall back to binary `op_*`/`op_r*` dispatch plus
  local/place assignment (D047), and built-in compound rules stay unchanged.
  Reverse in-place methods `op_iradd`/`op_irsub`/`op_irmul`/`op_irdiv`/
  `op_irmod` on a user RHS type (D136) take `self` in value/`ref`/`mut ref`
  mode plus `target: mut ref L`, return `None`, and dispatch on locals and
  D137 field/list-element place targets; they run after target-owned
  in-place/binary methods and before reverse binary fallback (including
  D079), and monomorphize as generic operator methods when templated. Place
  targets `OperatorCompoundPlace` (D137) carry four shapes with method arg
  order and reject vector-lane overload targets plus affine by-value target
  move-outs. `and`/`or` overload via `op_and`/`op_or` (2 params, `Bool`
  return, user left operand); forward calls with a `Bool` right parameter
  (value, `ref`, or `mut ref`) short-circuit via HIR
  `ShortCircuitForwardCall` (D138): the left receiver evaluates once first,
  then the right Bool operand once, a deciding `False`/`True` skips the
  method and returns that Bool, and the call otherwise passes
  `[receiver, operand]` with value or call-scoped `ref`/`mut ref` arguments;
  non-`Bool` right operands stay eager ordinary calls (D050). Reverse
  `op_rand`/`op_ror` (user right operand) short-circuit with a `Bool` left
  parameter (value, `ref`, or `mut ref`) via HIR
  `ShortCircuitReverseCall` (D053, D084, D087). Borrow/move checking is
  conservative as if the call runs in source order, and proof-lite reports
  `unknown`. Do not add vector-lane overloaded compound targets, reverse unary
  operators, eager lowering of short-circuiting Bool operands, or built-in
  overloading without a new decision.
- **`.clone()` is place-only:** `x.clone()`, `obj.field.clone()`,
  `xs[i].clone()`. Literals/call results need a temporary variable. Moving an
  affine field/index requires `.clone()`; non-owning reads (print/len/
  comparison) lower to unregistered view temps and are not dropped.
- **List iteration by value** requires a `Copy` element type; for affine
  elements iterate `0..len(xs)` and use `xs[i].clone()`.
- **Drop flags and loop counters:** every non-Copy local (including params)
  gets a `%d<id>` flag; loop ids must be allocated as `%fl<loop_id>` for both
  `ForRange` and `ForList`.
- **Hidden locals:** lowering inserts hidden `_tN` locals and contract
  `result` locals; interpreter trace must exclude them or goldens change.
- **Contract `result`:** available in `ensures` only for `Int`/`Bool` returns;
  it is assigned from the return temp before `ensures` checks and before
  drops. Out-of-fragment clauses still execute runtime checks.
- **Proof-lite honesty:** do not widen the fragment without tests for
  `proved`/`failed`/`unknown`; solver limits must stay `unknown`. `requires`
  clauses are assumptions (no call-site proof in M3). `proved` assumes
  mathematical-integer evaluation on non-trapping paths; `failed` reports a
  solver counterexample model. Range-`for` loops and `for ... in list` loops
  with invariants are modeled by D051/D052; list element values/indexing and
  `match` remain out-of-fragment even with invariants. D139 records per-clause
  provenance (`ProofRule` and deterministic `UnknownCause` values for
  out-of-fragment, step/state/DNF/DPLL/integer-solver/string-origin budgets,
  opaque string content, and missing loop invariants) inside `ClauseReport`;
  the user-facing report format is unchanged. Solver caps and infeasible/
  unknown branch combinations must preserve `unknown` rather than claiming a
  proof; keep provenance and cause ordering deterministic. D140 models a
  non-constant divisor for `/`/`%` only when the dividend is an exact linear
  constant multiple (`x / x`, `(k * d) / d`, `0 / d`), giving quotient `k` and
  remainder `0` on non-trapping paths; zero-divisor traps stay excluded from
  those paths. D199 additionally models variable divisors when the current
  proof context proves a strictly positive or negative divisor sign, adding
  linear quotient/remainder sign and magnitude bounds derived from proven
  dividend signs without asserting the nonlinear quotient/remainder identity;
  unknown divisor signs stay out of fragment. Single-variable `var == constant`
  facts from `requires`, `if` branches, or `assert` refine the variable to that
  constant in later expressions and path conditions; D185/D186 additionally
  refine the first variable whose coefficient exactly divides every remaining
  coefficient and constant to the negated rest divided by that coefficient, and
  compose chained refinements through pending replacements. Do not refine from
  disjunctions or non-exact divisions, and keep unknown-sign variable divisors
  out of fragment. D200 models nonlinear `a * b` with a fresh product symbol
  and only context-proven sign/lower bounds (same/opposite signs, exact zero,
  `a * b >= a` when `a >= 0 and b >= 1`, `a * b >= -a` when `a <= 0 and
  b <= -1`) plus syntactic square/negated-square signs; D222 canonicalizes
  product factors into sorted primitive linear factors with scalar scales so
  commutative, associative, constant-scaled, and negated products share one
  opaque product variable while unknown-sign products taint the variable;
  do not assert general nonlinear product equalities or infer sign from
  unknown operands. D201
  additionally returns exact variable-divisor quotient `0` and remainder `x`
  when the proof context proves the divisor sign and `|x| < |d|`, while
  other variable-divisor results keep the D199 bounds model. D202 also models
  `%` with unknown divisor sign when the context proves `d != 0` and the
  dividend sign, adding dividend-sign bounds and `|r| <= |x|` (D202); D244 adds
  quotient magnitude bounds `|q| <= |x|` (conditioned on the dividend sign
  when unknown) for context-proven nonzero divisors with unknown sign without
  inferring a divisor sign (D244); D246 shares quotient/remainder symbols with
  the exact `q * d + r == x` identity and adds conditional dividend-sign
  bounds and `|r| <= |d| - 1` bounds conditional on the divisor sign, keeping
  the unknown-sign product tainted so dependent failures stay `unknown`; do
  not model divisors without nonzero evidence. Nested place-chain
  plain-local index steps are refreshed from the post-evaluation environment
  after later index expression side effects, so a later index expression
  mutating an earlier plain-local index updates the final place target
  (D247); a refreshed non-Int or negative plain-local index stays out of
  fragment. Place-target overloaded compound calls use operator-method
  summaries with one-time place writeback across all four forward/reverse
  in-place/binary shapes, and literal symbolic place reads route through
  exact conditional literal selection (D250); missing summaries and
  out-of-fragment path writes stay `unknown`. A side-effect-free
  out-of-fragment parallel-assignment RHS leaves only its own target
  unmodeled while modeled siblings keep facts, whereas a failed RHS that may
  mutate locals still invalidates every target root (D251). Vector
  `len(v)`/`v.len()` evaluates its argument for side effects and otherwise
  yields the compile-time lane count `N` (D252); vector literals retain
  modeled elements and constant in-bounds lane reads select them with
  receiver-first side-effect evaluation and deferred receiver refresh (D253);
  literal vector `reverse`, `with_lane`, `reduce_add`/`reduce_min`/`reduce_max`,
  lane-wise `min`/`max`, `any`/`all`, and `select` model symbolic sums and
  constant reductions (D254), and lane-wise vector unary/binary operators and
  comparisons combine modeled literal lanes with `all`/`any` reducing lane
  boolean formulas (D255), and symbolic lane indices on literal vectors use
  exact conditional literal selection with non-trapping bounds (D256), and
  constant lane place writes update modeled literal vector elements (D257),
  while symbolic min/max, constant out-of-bounds lanes, symbolic lane write
  targets, and parameter-backed vectors stay `unknown`. D258 builds
  branching return-case result shapes from compatible literal unions so
  literal list/aggregate conditional return facts transfer (including ragged
  branch lengths). D203
  returns exact `0` for `/`/`%` when the context proves both dividend bounds
  (`x <= 0 and x >= 0`) and a nonzero divisor, regardless of divisor sign.
  D223 links variable-divisor quotient and remainder symbols with the exact
  truncating identity `q * d + r == x` through the D222 canonical monomial
  product when divisor and dividend signs are proven, while unknown-sign
  divisors keep the D199/D202 bounds or out-of-fragment behavior. D224
  extends the same shared relation and conditional quotient bounds to
  unknown-sign dividends when the divisor sign is proven, keeping the
  nonlinear product tainted conservatively. D225 adds conditional remainder
  sign/magnitude bounds (`x >= 0 => 0 <= r <= x`, `x <= 0 => x <= r <= 0`) for
  unknown-sign dividends when the divisor sign is proven.
  D141 models symbolic list-index reads on parameter-backed lists with an
  element shape by adding non-trapping bounds (`0 <= index`, `index + 1 <=
  len(list)`) and using a deterministic arbitrary element keyed by list
  identity plus index expression; repeated identical reads alias, while a
  counterexample depending on such an arbitrary element is reported `unknown`
  rather than `failed`. D226 models symbolic-index reads on small scalar
  (`Int`/`Bool`, up to 64 elements) literal-backed lists through conditional
  element equality equations and the same non-trapping bounds; D227 extends
  exact recursive conditional selection to tuple/struct elements built from
  those scalars, connecting result leaves to each item's leaves. D228 extends
  exact selection to known-variant enum/Option/Result literal elements through
  conditional discriminant and cached payload facts, including nested enum
  payloads. D229 extends exact selection to string elements with known literal
  content or structural origin: homogeneous literal strings select one shared
  exact content and length, while mixed or parameter-backed strings add
  conditional length equality and string-origin equality implications, so
  branch-matched content, lengths, and concatenations prove while opaque
  cross-literal content equality stays `unknown` (OpaqueStringContent).
  D230 extends exact selection recursively to literal-backed nested lists
  whose list/struct/enum payload shapes are mutually compatible: fixed-slot
  list results use conditional element equations for constant and symbolic
  inner indices (including repeated reads, `len`, strings, struct/tuple fields,
  list-valued fields, and depth-3 nesting). Ragged/conflicting list shapes and
  nested-list enum elements stay out of fragment; larger lists stay out too.
  D231 models direct symbolic-index writes into literal-backed lists by
  validating value/slot shape compatibility and rebuilding each fixed slot as
  a fresh symbol with conditional `index == k => slot' == value` and
  `index != k => slot' == old slot` facts, so later constant/symbolic reads
  observe updates and multiple writes compose under context disjointness.
  D232 extends symbolic-index writes along nested literal-list paths (including
  struct-field list paths) by updating a clone of every candidate slot through
  the nested write path and conditionally selecting the updated slot; constant
  and symbolic inner indices and repeated constant-inner writes prove. D248
  extends those writes to ragged-compatible shape-changing replacements
  (longer/shorter nested lists, outer replacements, struct-field list changes)
  through ragged union slots sharing conditional old/new length and leaf
  equalities while incompatible shapes and out-of-bounds write targets stay
  out of fragment. D245 normalizes DNF
  cubes and prunes stronger cubes subsumed by weaker ones so repeated
  conditional facts from chained nested symbolic-index writes stay within the
  deterministic cube cap; repeated two-level writes, depth-3 writes, and
  context-disjoint inner write keys prove while conflicting overwrites and
  possible aliases remain genuine failed counterexamples.
  D233 extends clause-free pure call summaries to branching explicit returns:
  when every return path is modeled and both its path condition and return
  template are strictly parameter-derived, the call result carries
  `condition_i => result == value_i` facts (so prelude `min`/`max`/`abs` and
  similar helpers prove, and impossible postconditions report `failed`);
  non-marshallable opaque conditions or internal/tainted return values fall
  back to the tainted arbitrary result and stay `unknown`. D234 extends
  `mut ref` effect summaries to branching final values when every terminal
  state is modeled and both its path condition and final template are strictly
  parameter-derived, adding `condition_i => final == value_i` facts at call
  sites (including struct fields, double-parameter updates, literal
  list/string replacements, and operator calls); opaque conditions,
  tainted/internal templates, and unsupported final shapes keep the D168
  tainted havoc fallback, and branching string effects add opaque content
  predicates so content-dependent counterexamples stay `unknown`. D235 maps
  branch-summary path conditions through the same parameter/struct-field/
  literal-list path substitutions as their templates, so D233/D234 conditions
  may reference fields or literal elements of any parameter while opaque or
  non-marshallable condition variables still reject the case. D236 maps
  enum/Option/Result discriminant conditions to caller discriminants or known
  variant constants and adds the exhaustive disjunction of case conditions at
  call sites, so match-arm helpers and conditional `mut ref` updates prove for
  known literal values and narrowed/valid opaque discriminants; opaque
  non-marshallable conditions still reject the case. D237 carries interned
  opaque string-content equality predicates from branch-summary conditions
  and rebuilds them against caller string origins (including concatenated
  origins), proving string-equality branches for literal callers, matching
  caller-path/`requires` predicates, and balanced `mut ref` branches while
  unconstrained content mismatches stay `unknown`. D238 maps opaque
  string-content condition predicate origins through the same struct-field
  and list-element path substitutions as their templates, proving
  string-field and list-element branch helpers for `requires`-guarded and
  literal callers while unmapped origins stay `unknown`. D239 maps direct
  enum-parameter payload symbols in branch conditions and templates to caller
  literal payloads or deterministic caller payloads keyed by discriminant,
  variant, and field index, proving payload-extracting helpers and
  payload-guarded effects for known and opaque enum arguments while
  unsupported nested enum expressions stay `unknown`. Exporting summary
  conditions uses an unrefined path so equality branch guards survive
  equality refinement instead of being simplified away. D240 maps enum payload
  symbols through the existing mapped enum paths for struct fields, literal
  list elements, and tuple elements, while symbolic-index list matches stay
  `unknown`. D241 extends literal-backed nested-list symbolic selection to
  nested enum elements by conditionally relating opaque enum discriminants and
  transferring cached variant payload facts, while ragged shapes and
  nested-list enum writes stay `unknown`. D242 supports ragged nested literals
  by building widest-alternative union list results with a fresh length
  variable and conditional length/slot equations; conflicting shapes,
  nested-list enum writes, and ragged out-of-bounds writes stay `unknown`;
  D248 extends union slots to shape-changing nested literal-list symbolic
  writes. D244 adds quotient magnitude bounds for
  context-proven nonzero variable divisors with unknown sign. D246 shares
  quotient/remainder symbols with the exact `q * d + r == x` identity and adds
  conditional dividend/divisor-sign remainder bounds for context-proven
  nonzero unknown-sign divisors while keeping the unknown-sign product tainted
  so dependent failures stay `unknown`. D243 allows opaque-enum conditional
  equality without cached payload entries to relate discriminants while
  skipping payload transfer, enabling nested selections over payload-free
  variants and strengthening D233/D234 summary case instantiation; payload
  access for un-cached variants stays arbitrary/unknown. D245 normalizes DNF
  cubes and prunes stronger cubes subsumed by weaker ones so repeated
  conditional facts from chained nested symbolic-index writes stay within the
  deterministic cube cap (repeated two-level/depth-3 writes and
  context-disjoint inner keys prove; conflicting overwrites and possible
  aliases stay failed; shape-changing nested literal-list writes are modeled
  with ragged union slots by D248).
  Do not claim a failure from the parameter-list abstraction. D142 models symbolic list-element writes only on a pristine
  parameter-backed list (no constant/other symbolic writes) or as updates to
  the same already-tracked symbolic key, adding the same non-trapping bounds;
  reads at that exact `(list, index)` key return the stored value while
  unrelated symbolic reads use a tainted arbitrary element and alias-changing
  writes/constant reads leave the state `unknown`; D173 additionally tracks a
  new symbolic key only when its linear index differs from every tracked key
  by a nonzero constant (disjoint constant-offset writes compose exactly),
  keeping aliasable/conflicting keys unknown. Genuine mismatches after an
  exact symbolic write still report `failed`; do not relax the pristine /
  alias guard or drop taint tracking. D174 evaluates a local compound
assignment's RHS before reading the old target value, so a mutating RHS call
updates the value the operation then reads; do not cache the old target
across RHS evaluation. D250 models field/list-element overloaded compound
place targets through forward/reverse operator-method summaries with
one-time place writeback, refreshing deferred plain-local RHS values against
target-index mutations, and routes literal-backed symbolic place reads
through exact conditional literal selection; do not bypass summary taint or
claim proofs for missing summaries. D175 skips the right operand of built-in boolean
`and`/`or` when the left constant operand decides the result, and treats a
symbolic left operand with a right expression that may mutate locals through
`mut ref` calls as out of fragment; do not evaluate conditional side effects
unconditionally or claim a proof from a skipped mutation. D176 refreshes
plain copy-local operands whose lowering read is deferred until after later
sibling expressions run, matching lowering for binary/call/reverse/literal
operands, index bases, and place-assignment RHS values; nested place steps
with earlier index locals mutated by later index expressions stay unknown.
D177 invalidates the proof state when a struct/enum literal field expression
evaluates out of fragment while able to mutate caller locals through `mut ref`
calls, so an unmodeled vector-returning call in a literal field cannot retain
stale locals; non-mutating failed field values still preserve other fields'
facts. D178 captures pre-call `mut ref` parameter values before `requires`,
poisons function states when a failed `requires`/`ensures` clause may have
skipped `mut ref` mutations, keeps pre-call arguments for summary effect and
return-template instantiation, evaluates call-site `requires` assumptions
sequentially, and rejects failed mutating `requires`/`ensures` assumptions in
summaries; modeled clause mutations transfer into caller locals and dependent
stale assertions report `failed`. D179 evaluates list-literal items left to
right with summaries, refreshes deferred plain copy-local items at the final
literal instruction, rejects failed items that may mutate locals, and retains
non-mutating unknown items (so `list_element_unknown/call_elem` now proves).
D180 evaluates discarded non-function expression statements (`print`, `len`,
other calls/literals) for modeled side effects and gates failed mutating
expressions out of fragment while side-effect-free failures keep locals.
D181 evaluates mutating-index reads through the full nested place chain and
post-index environment, proving unrelated nested mutations while keeping
earlier deferred index locals mutated by later indices unknown. D182 records
exact constant-index writes and read-back on freshly modeled nested lists
(fresh-shape lengths that are neither parameter nor path identities), keeping
unwritten indices, other symbolic keys, deeper uncached paths, `failed`
counterexamples for constant wrong values, and parameter-backed path-depth/
index guards at their existing unknown boundaries. D183 synthesizes tainted
intermediate elements from fresh-shape list element shapes so deeper
constant-index writes and field/list updates remain exact while unwritten
siblings, other outer keys, and tainted counterexamples stay unknown. D184
transfers multiple symbolic-index writes from `mut ref` list summaries onto
pristine parameter-backed caller lists (all-symbolic disjoint-by-constant
keys or all-constant keys) and literal caller lists (distinct constant
keys), keeping duplicate, incompatible aliasable, conflicting mixed
constant/symbolic, and incompatible non-pristine callers unknown (D194 adds
compatible mixed composition). D185 generalizes path refinement from
single-variable constants to multi-variable linear equalities with a `±1`
variable coefficient, updating later pending replacements for chained
equalities; equalities such as `b == a + 1` now make local symbolic keys
disjoint and flow through parameter-pair summary transfer, while
disjunctions, non-exact divisions, and unreliable unrelated index reads stay
unrefined or unknown. D186 generalizes coefficient selection to any variable
whose coefficient exactly divides the remaining linear coefficients and
constant, handling scaled equalities such as `2 * a == 2 * b + 2` and
negative scales while leaving non-divisible scaled equalities unrefined.
D187 gives unwritten constant-index reads on freshly modeled nested lists
deterministic arbitrary elements keyed by list length variable and index, so
repeated reads and `requires` assumptions about them survive while distinct
outer/inner keys and tainted symbolic counterexamples stay unknown. D188
threads the caller fresh allocator through `mut ref` template instantiation so
nested fresh-shape list templates materialize as fresh tainted caller list
identities while preserving their exact inner constant/symbolic writes;
nested writes such as `xs[i][0] = 5`, multi-key outer writes, and deeper nested
writes transfer through summaries, while mismatched, incompatible aliasable,
and copy-valued nested postconditions stay unknown. D189 materializes unmapped
callee-internal leaf values inside nested summary templates as fresh tainted
caller symbols, so exact assigned struct fields (including multi-key outer
writes and mixed Bool/Str sibling shapes) transfer while dependent sibling
facts and copy-valued field writes stay unknown. D190 shares one synthetic
caller symbol per unmapped internal leaf variable within a single template
instantiation, so copied fields and expression-derived fields preserve their
equalities while copies across distinct outer elements or keys stay unknown.
D191 tracks possibly aliasing symbolic writes when every possibly aliasing key
stores the same value and keeps conflicting alias values and later conflicting
overwrites unknown. D192 records the initial arbitrary element template for
in-place nested symbolic updates and pairs it with the caller's current element
during summary transfer, so untouched sibling fields and nested cells retain
caller facts; whole-element replacements clear the pairing metadata and stay
conservative. D193 propagates paired initial-element metadata when a summary
transfer adds a new symbolically written key, so sibling facts survive chained
wrapper summaries while replacement chains stay conservative. D194 composes
constant-index and symbolic-index list writes when every possibly aliasing
entry stores the same value, so exact constant reads and compatible mixed
summary transfers prove while conflicting values and untracked constant
reads stay unknown. D195 proves linear constant/symbolic write keys
disjoint when their equality is infeasible under the current proof context
(requires assumptions, path, statement bounds), so constrained writes with
differing values compose exactly while satisfiable-equal contexts remain
conservative. D196 validates and transfers `mut ref` summary templates with
an optional proof context built from evaluable callee `requires` clauses plus
caller argument/statement bounds, so path-disjoint defined effects cross
summary boundaries while satisfiable-alias effects stay unknown. D197 passes
caller `requires` and statement path context into statement-call summary
preparation so disjoint earlier caller writes compose with summarized `mut
ref` effects while possible aliases stay unknown. D198 propagates caller
`requires`/path context through recursive expression and operator call
evaluation so disjoint writes also compose for calls nested in expressions
while unconstrained aliases stay unknown. D199 adds sound sign and magnitude
bounds for variable `/`/`%` divisors when the current proof context proves
positive or negative operand signs, keeping unknown-sign divisors out of
fragment. D200 adds sound sign and lower-bound facts for nonlinear
multiplication from context-proven operand signs and syntactic square/negated
square factors while keeping unknown signs out of fragment; D222 adds shared
canonical monomial identities for commutative, associative, scaled, and
negated products while tainting unknown-sign products. D201 returns
exact quotient `0` and remainder `x` for variable divisors when the proof
context proves the divisor sign and `|x| < |d|`. D202 adds dividend-sign
remainder bounds and `|r| <= |x|` when the context proves a nonzero divisor
without its sign, leaving unknown-sign quotients out of fragment. D203
returns exact `0` for `/` and `%` on context-zero dividends with proven
nonzero divisors even when divisor sign is unknown. D223 shares quotient and
remainder symbols for proven-sign variable divisors and asserts the exact
truncating identity `q * d + r == x` via the D222 canonical monomial product.
D224 extends that relation and conditional quotient bounds to unknown-sign
dividends when the divisor sign is proven while keeping the product tainted
conservatively; D225 adds conditional remainder sign/magnitude bounds for
unknown-sign dividends when the divisor sign is proven. D143/D144
compute call summaries for same-program functions with value,
immutable `ref`, or `mut ref` parameters whose `ensures` clauses are proved in
a monotone fixpoint; at value call sites the result is a fresh tainted
arbitrary symbol and proved callee `ensures` clauses are assumed with
parameters mapped to evaluated argument symbols and `result` to the fresh
result; functions whose explicit return paths all yield the same modelable
expression instantiate that template exactly against caller arguments
(constructors, identities over scalars/structs/enums/lists, nested calls, and
literal/list aliases) and are untainted so genuine failures report `failed`,
while branching/fallthrough/unmodeled returns keep the fresh tainted fallback
(D167). Return-`None` functions can also carry summaries; a function-call
expression statement handled by a proved summary preserves caller state and
assumes only proved `ensures` clauses that do not mention the discarded
result, while clauses mentioning `result` are skipped so the ignored result
cannot taint later proofs. Functions without a proved summary,
recursive/cyclic summary dependencies, and calls with unmodeled arguments stay
`unknown`; when a summarized call has an unknown or uninstantiable `mut ref`
effect, the affected caller argument is conservatively havocked to a fresh
tainted value, call-site `requires` are still assumed, post-call `ensures`
assumptions are skipped, and clauses independent of the mutated value may
prove while dependent counterexamples stay `unknown` (D168). Havocked lists
get deterministic path bases from a bounded range after struct-parameter
offsets, so constant-index element reads/writes survive loop and call-effect
havoc; element reads under a tainted havoc base and summary effects/results
derived from tainted arguments are tainted so dependent counterexamples stay
`unknown` (D169). Ordinary reverse operator calls evaluate the left operand
before the receiver, map callee parameters receiver-first, and reuse summary
exact/tainted results and `mut ref` effects (D170). Short-circuit forward and
reverse boolean operator calls evaluate operands in source order, return a
decisive constant Bool without calling the method (and without evaluating the
reverse receiver), and otherwise summarize contract-free, `mut ref`-free
operator methods by combining the Bool operand with the method result; methods
with contracts or `mut ref` parameters stay out of fragment (D171). Loop
preservation havocs every local mutated by direct statements or by
calls/operators with `mut ref` arguments in loop conditions, invariants, and
bodies so a stale pre-loop value cannot prove an invariant (D172). A counterexample
depending on an arbitrary summary result or havoc is `unknown`, not `failed`;
only validated exact return templates are untainted. Do not use unproved
callee `ensures` as assumptions or bypass taint. D145 reuses
deterministic arbitrary payload symbols across repeated matches on the same
unknown-variant enum value, keyed by `(discriminant, variant, field index)`;
repeated/nested/copied/cloned/list-element matches therefore alias payloads,
while unsupported payload types stay unmodeled and yield `unknown`. Do not key
payloads only by variant/field or bypass the discriminant identity; arbitrary
payload counterexamples may still fail when they depend only on payload
values. D146 summarizes same-program functions with any `requires` or
`ensures` clauses (even when no `ensures` is proved), models their results as
arbitrary tainted symbols, and assumes callee `requires` expressions at call
sites on non-trapping paths (mapped through argument symbols, including in
statement calls); do not assume unproved `ensures`, and keep unsupported
`requires` evaluation conservative. D147 summarizes every same-program
function with a modeled or `None` return shape, including clause-free
functions, with empty clause assumptions and an arbitrary tainted result for
value calls; call arguments that cannot be modeled and unmodeled return shapes
still fall back to `unknown`. Do not drop result taint or treat a clause-free
call as having proved postconditions. D148 records per-parameter `mut ref`
effects: unchanged parameters are preserved, and straight-line scalar
`Int`/`Bool` final values expressed solely in callee parameter locals transfer
to caller locals on statement calls (with post-call `ensures` evaluated under
transferred state). Expression calls with scalar mutations and
branching/unknown effects remain `unknown`; direct assignment and `return`
call expressions transfer scalar effects into caller locals while nested
mutating expressions stay `unknown` (D149). D150 generalizes templates to
struct/enum values by pairing initial scalar field symbols with caller
argument fields, so field mutations (`self.x = self.x + dx`, cross-field
expressions, scalar constructor resets, known enum literals) transfer while
unchanged non-scalar subfields pass through structurally; changed strings/
lists and branching effects stay `unknown`; static string/list literal
assignment templates transfer inside struct/enum effects while mutated
parameter-backed containers stay `unknown` (D151). D152 threads the mutable
symbolic environment through `eval_expr`, so nested/condition/argument
mutating calls write back left-to-right and direct expression evaluation uses
one path; tainted arbitrary results still turn dependent counterexamples into
`unknown` (exact D167 return templates are untainted).
D153 models parameter-backed list constant-index writes as summary effects,
mapping the callee list length variable to the caller list length and composing
writes into caller list writes/literal items; D154 models a single exact
symbolic-index list write onto pristine parameter-backed caller lists with
same-key symbolic updates (D142), while constant-plus-symbolic composition,
symbolic writes onto literal callers or conflicting keys, and
initial-element-dependent writes from unmapped bases remain `unknown`. D155 models parameter-backed
string effects by substituting string lengths and origin atoms for `mut ref
Str` parameters and struct string fields, including concatenation with
literals and other string parameters; D156 threads string-origin substitution
through new-value templates so parameter-backed strings compose into list
element writes, list literal resets, and known enum payload literals, while
fresh-result strings, branching effects, and unmapped origins remain `unknown`.
D157 models list value replacements by instantiating changed-length list
templates as fresh lists whose length and element identities map to caller
list parameters and whose modeled writes instantiate through caller arguments;
fresh/tainted list results and symbolic havoc remain `unknown`. D158 maps
derived nested list/field path symbols from callee list parameters to caller
list argument paths, so constant-index nested element writes and same-list
element reads such as `xs[0] = xs[1]` compose/prove; D159 extends the same
mapping to path-tagged string origin atoms so nested string element/field
copies prove while literal-backed nested callers and unmapped bases remain
`unknown`. D160 gives struct parameters deterministic disjoint field paths, so
struct-field list elements model locally and through summaries (including
literal callers and nested struct fields); D161 derives template path/origin
substitutions rooted at mapped struct-field list bases, so same-field element
copies, nested field copies, and string-element copies prove; D162 resolves
template path leaves, container identities, and Bool/Str/Int path symbols
through caller literal lists/structs (including nested literal lists/structs
and string/Bool/struct elements), preserving unchanged literal elements while
keeping literal symbolic-index writes and out-of-range literal element paths
`unknown`; D163 resolves value/immutable-`ref`-parameter struct fields, nested fields, and
modeled list fields/elements against symbolic or literal caller argument
structs while value enum parameters and literal value-list element references
remain `unknown`; D164 resolves literal value-list parameter elements/fields
and container copies through modeled literal items while out-of-range literal
value-list indices stay `unknown`; D165 converts a single symbolic-index write
whose instantiated index is a constant non-negative value into an ordinary
constant write on literal or parameter-backed list targets (including nested
targets), while non-constant literal symbolic writes, out-of-range constants,
and negative constants stay `unknown`; D166 copies enum values from enum
parameters, struct enum fields, and literal/symbolic list-enum elements into
caller enum positions while preserving caller discriminant and payload
identity, keeping enum-dependent branching effects `unknown` (later D236
captures parameter-derived enum/Option/Result discriminant branch cases);
D167 captures
uniform explicit return expressions as exact call-result templates
(constructors, identities, nested calls, literal/list aliases), keeping
branching/fallthrough/unmodeled returns as tainted arbitrary results; D168
havocs caller arguments with tainted fresh values when a summarized `mut ref`
effect is unknown or uninstantiable, skipping post-call `ensures` assumptions
while proving tautologies and unaffected-local facts; D169 gives havocked
lists deterministic path bases so constant-index element reads/writes survive
loop and call havoc, tainting reads under tainted bases and summary values
derived from tainted arguments; D170 models ordinary reverse operator calls
through summaries in left-before-receiver order; D171 models short-circuit
forward/reverse boolean operator calls for decisive operands and
contract-free, `mut ref`-free summarized methods while rejecting contract or
effectful methods; D172 expands loop-preservation havoc to locals mutated
through calls/operators with `mut ref` arguments in conditions, invariants,
and bodies; D173 tracks multiple symbolic list write keys when pairwise
linear indices differ by nonzero constants while keeping aliasable keys
unknown; D174 evaluates local compound-assignment RHS expressions before
reading the old target value; D175 skips decisive constant short-circuit
right operands and keeps symbolic-left mutating right operands out of
fragment; D176 refreshes deferred plain copy-local operands after later
sibling mutations so proof reads match lowered instruction-time reads; D177
rejects struct/enum literal field evaluation that fails while potentially
mutating locals through `mut ref` arguments instead of keeping stale state;
D178 compares `mut ref` effects against pre-call values, applies sequential
`requires`/`ensures` mutations, and poisons states/summary calls on failed
mutating clauses instead of dropping their side effects; D179 models
list-literal user-call items with deferred copy-local refresh and rejects
failed mutating items while leaving vector literals out of fragment; D180
applies modeled side effects in discarded non-function expression statements
and keeps failed mutating statements out of fragment; D181 uses full
place-chain post-index reads for mutating index expressions, still rejecting
nested earlier index locals mutated by a later index; D182 records exact
constant-index writes into freshly modeled nested lists and reads the stored
value back, while unwritten indices, other symbolic keys, deeper uncached
paths, and parameter-backed path depth/index guards remain unknown; D183
synthesizes tainted fresh-shape intermediate elements so deeper constant-index
writes and field/list updates stay exact; D184 transfers multiple
symbolic-index writes from `mut ref` list summaries under distinct/disjoint
key rules, keeping incompatible aliases, duplicates, conflicting mixed keys,
and incompatible non-pristine callers unknown (compatible mixed writes
compose in D194); D191 tracks compatible equal-value aliasable
symbolic writes while conflicting alias values/updates stay unknown; D192
pairs template initial elements with caller elements so sibling fields/cells
retain caller facts across in-place nested updates while replacements stay
conservative; D193 propagates paired initial-element metadata for new
symbolic keys so pairing survives chained wrapper summaries; D185 generalizes path refinement to multi-variable linear
equalities with a `±1` variable coefficient and composes chained
substitutions and exact coefficient division (D185/D186); D187 keys fresh
nested-list element reads deterministically with taint conservatism; D188
materializes nested fresh-shape list templates in `mut ref` symbolic summaries
as fresh tainted caller identities preserving exact inner writes, without
pretending aliasable outer keys or copy-valued inner writes are exact; D189
materializes unmapped internal leaf values as fresh tainted caller symbols so
assigned struct fields transfer while sibling/copy-valued field facts stay
unknown; D190 shares synthetic caller symbols for repeated internal leaf
variables in one template, proving copied/expression-derived field equalities
while cross-element copies stay unknown; D191 tracks compatible equal-value
aliasable symbolic writes while conflicting alias values/updates stay unknown;
D192 pairs template initial elements with the caller's current element so
untouched sibling fields/cells retain caller facts across in-place nested
updates, while whole-element replacements clear the pairing metadata; D193
propagates that metadata for newly written symbolic keys so pairing survives
chained wrapper summaries while replacement chains stay conservative; D194
composes compatible constant and symbolic list writes/reads and mixed
summary transfers while conflicting values and untracked constant reads stay
unknown; D195 uses the current proof context to prove differing list write
keys disjoint when key equality is infeasible, keeping aliasing-equal
contexts unknown; D196 carries that context through callee-requires template
validation and summary effect transfer while unmodeled clauses stay
conservative; D197 additionally conjoins caller `requires` and statement path
into statement-call compatibility context; D198 propagates that caller context
through recursive expression/operator evaluation and statement expression
sites; D199 uses solver-proven context facts to bound variable-divisor `/`
and `%` results by sign and magnitude while keeping unknown signs unknown;
D200 adds context-proven sign and lower-bound facts for nonlinear
multiplication, and D222 shares canonical monomial product identities across
commutative, associative, scaled, and negated forms while tainting
unknown-sign products; D201 returns exact small-dividend quotient/remainder
identities when `|x| < |d|` is context-proven; D202 bounds remainders for
context-proven nonzero divisors with unknown sign; D203 returns exact zero
for context-zero dividends with context-proven nonzero divisors; D223 links
variable-divisor quotient and remainder symbols by the exact truncating
identity `q * d + r == x` when divisor and dividend signs are proven; D224
extends the shared relation and conditional quotient bounds to unknown-sign
dividends with a proven divisor sign, keeping the product tainted
conservatively; D225 adds conditional remainder sign and magnitude bounds for
unknown-sign dividends with a proven divisor sign; D244 adds unknown-sign
nonzero divisor quotient magnitude bounds (D244); D246 shares
quotient/remainder symbols with the exact truncating identity and conditional
dividend/divisor-sign remainder bounds for context-proven nonzero unknown-sign
divisors while keeping the unknown-sign product tainted so dependent
counterexamples stay unknown. Nested place-chain plain-local index steps are
refreshed from the post-evaluation environment after later index expression
side effects (D247). Do not
guess inconsistent effects, drop taint conservatism for arbitrary results, or
bypass initial-field pairing/static-literal checks for unsupported aggregates.
- **Imports:** per-file modules with direct `pub` imports (D109; no module
  qualifier syntax yet); deterministic DFS load order; repeated normalized
  paths load once; missing/absolute/empty/cycle/duplicate-module-name paths
  are `E0008`. Runtime/diagnostic paths use the source table, so
  imported-file errors point at the imported path. Multi-module native
  executables compile per-module objects with `internal` helpers and cached
  `obj-`/`exe-` entries (D110); single-module paths keep the whole-program
  IR cache format.
- **Test runner:** tests are hidden synthetic functions appended after user
  functions; the runner uses the interpreter (same MIR checks/traps), discards
  test stdout, prints declaration-order lines and a summary, and returns 1 on
  failure. Test-only files get a synthetic empty `main`.
- **Leak detection** runs only in the `@main` wrapper after the user main
  returns normally; traps (including contract failures) abort before it. The
  interpreter does not model the leak counter.
- **Defaults to preserve:** integer literals must fit `i64` (`INT64_MIN` via
  arithmetic); `/`/`%` truncate toward zero; comparisons do not chain; loops
  are not treated as definitely returning; trace is `octo trace`; no
  `unsafe` in octo programs beyond the narrow `extern "C"`/`export "C"` C-ABI
  bridge in §3.5 of the design.
- **Rust interop pitfalls (octo -> Rust):** use a Rust `cdylib` (not a
  `std` `staticlib`) so the bridge has its own Rust runtime without colliding
  with octo's runtime; linking must keep user libraries before the octo
  runtime archive and add the export-dynamic/version-script/rpath handling for
  `.so` (D025). Never pass raw `--export-dynamic` without the version script:
  it exposes octo internals, `rust_eh_personality`, and `core` symbols into
  the dynamic table. Keep `RUNTIME_EXPORT_SYMBOLS` in `driver.rs` in sync
  with `runtime_core.rs` and `llvm_ir::emit_declarations`. Extern names
  must be real unmangled linker symbols (`#[unsafe(no_mangle)] pub extern
  "C"`). A `Str` return must be allocated with `octo_alloc`, or octo will
  later free the wrong memory; borrowed `Str` arguments are only valid during
  the call. The interpreter intentionally cannot execute externs (argument
  evaluation happens first, then `TrapKind::ExternalCall`), and extern calls
  keep proof-lite clauses `unknown`. Adding an extern makes
  `%T.CStr`/declarations appear in IR; do not add them unconditionally or
  existing snapshots will churn. Export-only files also add `%T.CStr` and
  wrappers; existing IR snapshots stay unchanged only while export-free.
- **Rust interop pitfalls (Rust -> octo):** exported names are raw linker
  symbols; `main` and the `octo_` prefix are rejected (`E0009`), but other
  names can still collide with host/libc symbols. Library mode must keep all
  octo internals `internal` and omit `@main`; never bundle runtime objects in
  library archives. A Rust `std` host must link octo libraries before the
  host-compatible runtime archive and link that runtime exactly once; do not
  link the full `libocto_runtime.a` into a Rust `std` host (panic-handler and
  `rust_eh_personality` clashes). Exported `Str` parameters are borrowed for
  the call only; every exported `Str` return is caller-owned, including
  literals (wrapped with `octo_str_clone`), and must be freed with
  `octo_free`; call `octo_runtime_finish` after freeing all returns. Library
  builds require `-fPIC` for Rust PIE hosts and use deterministic archive
  member `octo.o`.
- **Native Rust ABI pitfalls:** the Rust calling convention is not a stable
  ABI. The native mode is pinned to `rust-1.96.0-x86_64-unknown-linux-gnu`;
  do not add aggregates/enums/`String` without re-measuring the pinned
  compiler and documenting the layout/ownership contract. `&str` is two LLVM
  args `(ptr, i64)`, not a `%T.CStr` struct; `Bool` uses `zeroext i1`; owned
  `Str` returns are rejected on `"Rust"` and stay on `"C"`. Exported Rust ABI
  names are generated Rust item names, so Rust keywords are rejected. The
  generated crate links both its octo archive and a copy of
  `libocto_runtime_host.a`; multiple generated crates in one Cargo host were
  measured to link cleanly (archive extraction pulls one runtime object).
  `--rust-crate` is standalone (`[workspace]`) and must not be nested inside
  the consuming host's workspace directory (sibling path dependency works;
  `examples/rust_native_crate/` is git-ignored). The compiler does not invoke
  Cargo outside tests.
- **C-ABI list pitfalls (D036, D095, D097):** `List[T]` over `Int`, `Bool`,
  `Str`, and recursively nested lists crosses the C ABI, and only in `"C"`
  mode; other element types/aggregates remain unsupported. Keep
  `is_c_abi_type` and `is_rust_abi_type` separate so the native Rust ABI never
  accepts lists. Nested lists use `%T.CList` elements converted recursively;
  internal nested list types are named with a single `strip_prefix` strip
  (`%T.L_L_Int`) because `trim_start_matches` collides names. Every level's
  element array and each `Str` leaf buffer transfers ownership. `%T.CList` is emitted only when used; do not
  emit it unconditionally or existing IR snapshots churn. List parameters and
  returns transfer ownership (unlike borrowed `Str` views): octo->Rust calls
  move the local in `borrow.rs` and lower via `CallArg::Owned` (clearing the
  drop flag), Rust->octo wrappers take ownership into an octo list dropped
  at scope exit, and exported returns are caller-owned. For `List[Str]`, the
  element array holds `%T.CStr { ptr, i64 }` entries and ownership of **each
  string buffer as well as the array** transfers in both directions: bridges
  must free every element buffer and the array with `octo_free`; octo clones
  non-owned elements (literals/borrowed `Str` params) with `octo_str_clone`
  when converting to C and marks incoming CStr buffers owning when converting
  from C; wrapper conversions free the replaced element array and use SSA
  `phi` loop indices (no per-call `alloca`). Empty lists may be `{null, 0}`
  (`octo_free` ignores null); host buffers (including zero-length strings)
  must come from `octo_alloc` so the leak counter stays balanced. `Bool`
  elements are one byte (`0`/`1`, not a packed bit array or Rust `bool` pointer
  unless the bridge guarantees `0`/`1`). Wasm32 flattens `%T.CList` params
  like `%T.CStr` and returns via a 16-byte sret buffer; `List[Str]` elements
  are 16 bytes each (`ptr` i32 at offset 0, `i64` len at offset 8).
- **WASM pitfalls (D029):** octo's runtime C ABI declarations use `i64`
  lengths/sizes (`octo_alloc(i64)`, `octo_str_concat(ptr, i64, ptr, i64)`),
  while wasm32 Rust `usize` is 32-bit: the wasm runtime must export `i64`
  lengths or wasm-ld warns about a function signature mismatch. `clang-19`'s
  wasm32 datalayout is `e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-n32:64-S128-ni:1:10:20`
  (newer LLVM used by blood includes `i128:128`), so octo emits no datalayout
  for wasm and lets Clang supply it. `%T.CStr {ptr, i64}` on wasm32 lowers to
  a flattened `(ptr i32, len i64)` param and a 16-byte sret out buffer for
  returns (`ptr` at offset 0, `i64` len at offset 8); JS passes `i64` as
  BigInt. Exports need `"wasm-export-name"` and `@llvm.used` to survive wasm
  linker GC; runtime exports are passed as `-Wl,--export=...`. Freestanding
  wasm has no stdout/message channel: `octo_print*` and `octo_abort` trap
  with `unreachable`; there are no imports (non-`--allow-undefined`). Building
  the compiler requires the `wasm32-unknown-unknown` rustup target installed
  because `build.rs` compiles `crates/runtime/src/wasm.rs` unconditionally.
  Native IR must stay byte-identical: wasm-only attributes/`@llvm.used` are
  gated on `Target::Wasm32`. `--target` requires `--library`; do not add
  `run`/WASI/host imports without a new decision.
- **Warm executable cache pitfalls (D030, D134):** cache entries are keyed by
  format version, emitted textual IR, resolved Clang path and `--version`
  output, runtime identity where linked, and `CLANG_COMPILE_FLAGS`. Native
  static-library archives use `octo-lib-cache-v1`/`lib-<digest>` with the
  resolved `ar` path and `--version` added to the key; freestanding wasm
  libraries use `octo-wasm-lib-cache-v1`/`wasm-<digest>` with the target
  triple, embedded wasm runtime digest, and runtime export symbols added;
  generated `--rust-crate` builds reuse the cached library archive. The
  embedded runtime digests are computed once in `crates/compiler/build.rs`
  (`cargo:rustc-env=OCTO_RUNTIME_DIGEST` and
  `OCTO_WASM_RUNTIME_DIGEST`) using the same two-pass digest as
  `driver::cache_digest`; keep those helpers in sync when changing the digest.
  Separate-compilation module object/executable keys also include each
  module's `cache_identity` text (own `iface` fingerprint plus `import <name>
  <fingerprint>` lines), so a public interface change invalidates direct
  importers even when their emitted IR is unchanged (D135).
  Do not hash the multi-MB embedded archive per lookup (measured: warm builds
  regressed from ~18 ms to ~74 ms when it was hashed per run). An external
  `OCTO_RUNTIME` is content-hashed. `OCTO_CACHE_DIR=""` must stay an explicit
  error, not a silent fallback. Linked (`--link`) builds intentionally bypass
  the cache; `run` executes a cache hit directly, so do not delete the cached
  path on exit (only temporary uncached executables are removed). Tests use
  logging wrappers passed via `OCTO_CLANG`/`AR` that record args to
  `OCTO_CLANG_LOG`/`OCTO_AR_LOG`.
- **Formatter pitfalls (D034):** `octo fmt` is deliberately line-oriented
  because the parser accepts one statement/declaration header per physical
  line; it must preserve the lexer token-kind stream and be idempotent
  (`format(format(s)) == format(s)`). Never drop comments: trailing comments
  get a two-space gap, standalone comments map their original indentation to
  the nearest enclosing code depth, and `#` inside strings is not a comment.
  Do not add reflow/wrapping/import traversal/config without a new decision.
  `--check` must not write and exits 1 with the documented stderr message when
  the file would change; invalid sources use the normal lexer/parser
  diagnostics and are untouched. `fmt` resolves `octo.toml` `entry` when
  `<file>` is omitted. Every parseable fixture under `examples/`/`tests/` plus
  `PRELUDE_SOURCE` is swept by `tests/fmt.rs`; keep that sweep green.
- **Manifest pitfalls (D033):** `octo.toml` is read from the current working
  directory only (no upward search) and only when `<file>` is omitted; an
  explicit file ignores the manifest entirely, even if invalid. The format is
  deliberately tiny (`[package] name`/`entry`, `#` comments, `\"`/`\\`
  escapes) and strict: unknown sections/keys, duplicates, malformed strings,
  invalid names, and missing fields are line-located exit-1 errors. With a
  manifest, default build outputs are `<name>`, `lib<name>.a`, `<name>.wasm`,
  and the `--rust-crate` package stem; explicit `-o` wins. File-based
  defaults remain `a.out`/`lib<stem>.a`/`<stem>.wasm`. Missing manifest and
  file is exit 2. Do not add dependencies, profiles, workspaces, or upward
  discovery without a new decision; multi-module native executables use the
  content-addressed module object cache (D110), while single-module programs
  remain one translation unit (D030 caches executables; D134 caches library,
  wasm, and generated crate artifacts).
- **Check-stripping pitfalls (D032):** `--strip-checks <proved|all>` is only
  on `build`/`run`/`emit`; `proved` runs proof-lite on typed HIR before
  lowering and removes `Ensures` MIR checks matching a proved clause by
  `(function, clause span)`. Never widen it to require/invariant/assert or
  overflow/bounds/leak traps, and never strip automatically from proof
  verdicts: the flag must be explicit and always print
  `note: --strip-checks=<mode> removed <N> runtime check(s)` to stderr (even
  when `N` is 0; `emit` stdout stays pure IR). `N` counts lowered MIR `Check`
  statements, which can exceed the clause count because an `ensures` clause is
  checked at each `return` and at fall-through (measured: 2 for one proved
  clause). `check`/`trace`/`test` reject the flag and stay fully checked.
  Missing/unknown/duplicate modes are exit-2 usage errors. Stripped IR has a
  distinct D030 cache key automatically.
- **Test filter/listing pitfalls (D031):** `octo test` accepts options in any
  order after `test`; `-k` is a case-sensitive substring match on the declared
  test name and applies to both running and `--list`. `--list` prints only
  names (one per line, declaration order, no summary, no stderr) and exits 0.
  A filter that matches nothing is exit 2 with
  `error: no tests match filter \`<text>\`` and empty stdout; without `-k` a
  zero-test file keeps the old `0 tests, 0 passed, 0 failed` exit 0. Summary
  counts cover only selected tests. Do not add regex/tags/seeds/parallelism
  without a new decision.
- **CI matrix pitfalls (D035):** `scripts/ci.sh [clang ...]` is the local gate
  (`cargo fmt --all -- --check`, then `OCTO_CLANG=<clang> cargo test
  --workspace` per executable, default `clang-19`); `.github/workflows/ci.yml`
  is a thin `ubuntu-24.04` matrix (Clang 19/20/23 from `apt.llvm.org/noble`
  with `lld-<N>`, Rust 1.96.0 + rustfmt + wasm target, Node 22) wrapping it.
  All CLI test helpers now inherit `OCTO_CLANG` instead of removing it:
  unset resolves the documented `clang-19` default, set exercises that
  compiler across IR snapshots, run goldens, wasm, and Rust interop. Do not
  reintroduce `env_remove("OCTO_CLANG")` in test helpers; `cache.rs`'s
  logging wrapper and dummy shared library must be built by the selected
  Clang (`underlying_clang()` reads `OCTO_CLANG`, else `clang-19`).
  `OCTO_RUNTIME` stays removed so the embedded runtime is deterministic.
  Measured green legs: host `clang-19` 19.1.7, `clang-20` 20.1.8, and
  `clang-23` 23.1.9 from apt.llvm.org focal (`docs/ci-matrix.md`). The workflow
  was validated with `actionlint 1.7.7` but has not run on GitHub (no
  remote); do not claim hosted-CI results.
- **Forward-design role (D125):** `docs/forward-design.md` is design-only
  research/staging for gated epics; it authorizes no syntax or implementation
  and must not accumulate status history, milestone archives, or measured
  totals. Each slice still records its own decision before implementation.
- **Generic data-type pitfalls (D126):** user `struct Name[T]`/`enum
  Name[T]` declarations are resolver-stage templates using
  `Ty::Generic`/`Ty::Param`; monomorphization rewrites them into concrete
  synthetic nominal types named `Name$<canonical mangles>` (for example
  `Box$I`, `Maybe$S`, `Pair$I$B`), which appear in `%T.S_Box$I`/trace output
  and are internal names, not source syntax. Keep `mono.rs::unify_instantiated`
  aware of this synthetic-type map when unifying template signatures against
  already-instantiated call arguments; downstream stages must never see
  `Ty::Generic`/`Ty::Param`. Methods/associated functions on generic owners
  unify the receiver pattern (`ref Box[T]` with `Box[Int]`), constructor/
  variant inference uses explicit, field/variant, or expected types, and
  recursive generic value cycles are rejected even when type arguments
  transform (`Node[T]` containing `Node[List[T]]`), while `List[...]`
  indirection is allowed. The cycle checker tracks nominal owner names on its
  active stack, and `mono.rs::translate_ty` recurses through `List`/`Option`/
  `Result`/`Vector` so nested generic applications inside containers
  instantiate instead of leaking templates. Generic operator methods (D127)
  reuse the same receiver/operand/expected-result inference and monomorphize
  into ordinary operator method instances; HIR `ReverseCall`/
  `ShortCircuitReverseCall`/`ShortCircuitForwardCall` carry concrete
  `type_args` for mono (operator
  expressions have no explicit `[...]` syntax), template arity/return/receiver
  checks run before substitution (comparison/boolean methods return `Bool`,
  in-place methods take `mut ref` and return `None`), and dispatch precedence,
  reverse evaluation order, and boolean short-circuiting stay unchanged.
  Without traits/bounds, built-in operators on a bare type parameter remain
  `E0004`. Traits/bounds, generic exports/`main`, externs, and ABI signatures
  stay rejected (`E0009` for ABI payloads, existing generic-export
  diagnostics); do not widen the C/native/wasm classifier for concrete
  generic instances without an ABI decision.
- **Measured vs target:** counts above are measured; timing results are
  measured in `docs/benchmarks.md` (no timing budgets are asserted), and
  matrix results are measured in `docs/ci-matrix.md`. Do not state unmeasured
  claims.

## Immediate next slice

D258 is the latest recorded slice (proof-lite branching aggregate return
summaries); no further implementation slice is active.
Choose
the next slice from the forward roadmap in `docs/plan.md`, using the
researched staging and acceptance criteria in `docs/forward-design.md` as
design input (for example remaining proof-lite enum/discriminant or
interface-backed summaries, CFG dataflow-consumer migration or closures in
Epic 8, or another gated epic), record a new decision (D259+) covering
syntax/semantics, tests,
and measurements before implementation, then update the affected canonical
documents and run the full gate. Keep deferred
lists and per-decision rationale in `docs/plan.md` and `docs/decisions.md`; do
not expand this handover into a milestone archive.

## Host and environment

- OS: Ubuntu 20.04.6 (glibc 2.31), kernel 5.15, x86-64, AVX2 only,
  i9-9900K, 31 GiB RAM.
- Rust: 1.96.0 (`/home/mmacedoeu/.cargo/bin/{rustc,cargo}`).
- Clang: `/usr/bin/clang-19` (19.1.7); LLVM 19 tools in
  `/usr/lib/llvm-19/bin`. Default `/usr/bin/clang` is 10.0 — do not use it.
- `wasm-ld` is only at `/usr/lib/llvm-19/bin/wasm-ld`, not in `/usr/bin`;
  `clang-19 --target=wasm32-unknown-unknown` invokes it successfully.
- Rust target `wasm32-unknown-unknown` is installed for Rust 1.96.0 and is
  required by `crates/compiler/build.rs` (D029). Node 22.22.3 is available for
  the wasm host tests (`tests/wasm/host.mjs`, `examples/wasm_host.mjs`).
- No Bazel; no passwordless sudo. Tools in the host user's `~/.cargo/bin`.
