# Forward engineering design

> **Canonical role:** research-backed forward-engineering directions, staging, and acceptance criteria for gated epics (design-only; no authorized semantics or implementation).

This document turns the open epics listed in `docs/plan.md` into concrete,
research-informed engineering directions. It is deliberately a distinct
canonical role from `docs/design.md`:

- `docs/design.md` is the authority for **current** language semantics, ABI,
  pipeline, and non-goals.
- `docs/decisions.md` is the authority for **recorded decisions** and their
  rationale.
- `docs/plan.md` remains the authority for **milestone history and scheduling**.
- This document is **design input only**. Nothing here authorizes syntax,
  semantics, ABI, CLI surface, or implementation. A direction becomes binding
  only after a new decision in `docs/decisions.md` records the exact slice,
  and an implemented slice updates `docs/design.md` in the same change.

Where this document names a compiler file or helper, it describes an anchor or
extension point, not a promise that the current representation is sufficient.
Broader reset points that would invalidate the canonical pipeline are called out
and rejected.

## 1. Decision protocol

Every future slice that uses a direction here must record a decision with:

1. **Slice scope and non-goals:** the exact surface added, plus the adjacent
   cases explicitly left rejected.
2. **Syntax and static semantics:** spelling, typing, ownership/move/copy/drop,
   borrow and place rules, operator/method dispatch precedence, visibility.
3. **Diagnostics:** new or reused codes in `crates/compiler/src/diag.rs` with
   source-located spans and stable messages.
4. **Stage effects:** lexer/parser/AST, resolver/HIR, borrow/owner lowering,
   structured MIR, LLVM IR/ABI/linker, interpreter, proof-lite, formatter,
   `octo-dev outline`/`audit`, caches, and docs.
5. **Budgets and determinism:** recursion/instance/node/step/cap limits,
   canonical ordering, cache keys, and whether interpreter and native behavior
   stay observationally equivalent.
6. **Tests at the changed stage:** parser/checker diagnostics, IR snapshots,
   native run goldens, interpreter/native differential oracles, trace events,
   and proof-lite verdicts where applicable.
7. **Measurements before budgets:** no performance or token claim is written
   as a target without a measured baseline.
8. **Canonical document updates:** `docs/decisions.md` records rationale;
   `docs/design.md` records authorized semantics; `docs/handover.md` records
   current state and pitfalls; `docs/plan.md` records milestone outcome only;
   this document is revised when a direction is superseded.

### Direction status vocabulary

- **proposed direction** — the preferred engineering path in this document.
- **rejected alternative** — considered and intentionally not taken; listed so
  future slices do not rediscover it as a shortcut.
- **gated** — cannot start without a new decision and the stated prerequisites.
- **slice S1/S2/...** — suggested decomposition, not a schedule; `plan.md`
  owns priority and ordering.

### Invariants that every direction preserves

- One canonical pipeline: tokens → AST → resolve/types → typed HIR → borrow →
  owner lowering → structured MIR with contract checks → typed textual LLVM IR
  → `clang-19` (or `OCTO_CLANG`) → executable. Wasm reuses the same textual
  path and `#![no_std]` runtime.
- Downstream stages consume concrete typed forms; `Ty::Param` is a
  resolver-stage template artifact, not a representation for borrow, MIR,
  interpreter, ABI, or codegen.
- Ownership stays explicit: scalars copy, heap owners move, `.clone()` is
  explicit, references are parameter-only, drops are deterministic at scope
  exit. No GC, exceptions, unwinding, or dynamic typing.
- One backend and one interpreter: no second backend, JIT, LLVM FFI bindings,
  or alternate interpreter semantics.
- No third-party workspace dependencies without an explicit decision; the
  runtime remains `#![no_std]` with a narrow C ABI.
- Default native `-O0 -g` / wasm `-O0` IR snapshots and the development loop
  remain stable unless a decision intentionally changes them.
- Proof-lite reports only `proved`, `unknown`, or `failed`; stripping stays
  explicit and never removes unproved or failed checks.
- No unimplemented CLI flags in `--help`; no hidden source rewriting.
- Canonical document roles and `octo-dev audit` remain enforced.

## 2. Architecture invariants and extension points

The current implementation already isolates most future extension surfaces.
Future slices should extend these anchors rather than adding parallel machinery.

| Stage | Current anchor | Extension point | Constraint |
| --- | --- | --- | --- |
| Lexer/parser/AST | `lexer.rs`, `parser.rs`, `ast.rs` | New declaration/expression nodes and type-annotation forms | Parse-only; no type-dependent semantics; formatter and outline updated with syntax |
| Resolver/types | `resolve.rs`, `hir.rs` | Name resolution, visibility, type substitution, trait/interface tables, capability checks | All semantics settle here or in HIR; diagnostics carry stable codes/spans |
| Monomorphization | `mono.rs`, `hir.rs::Ty::substitute`, `contains_param` | Instance collection, canonical mangling, depth/instance budgets | Emits concrete HIR; no template placeholder reaches later stages |
| Borrow/ownership | `borrow.rs`, `hir.rs` | Copy/affine/drop predicates, place/borrow rules, shareability hooks | Helpers must stay centralized so recursive/generic types get one rule |
| Owner lowering / MIR | `lower.rs`, `mir.rs` | Structured statements, places, calls, checks, new control-flow forms | Structured MIR remains interpretable and snapshot-testable; any CFG view is derived or explicitly decided |
| Typed LLVM IR | `llvm_ir/ir.rs` | Types, instructions, attributes, linkage, atomics, aggregate calls | Emit through the typed model/printer; no ad-hoc IR text concatenation |
| ABI classification | `abi.rs` | C/native/wasm type mapping and wrapper ownership rules | One classification path; unsupported types reject, never widen silently |
| Target/toolchain | `target.rs`, `llvm_version.rs`, `driver.rs` | CPU features, optimization flags, target-specific validation and cache keys | Keep flags centralized; defaults and cache isolation preserved |
| Interpreter | `interp.rs` | Same typed HIR/MIR semantics, trace events, deterministic parallel model | Native remains source of truth; no second semantics |
| Proof-lite | `prove.rs` | Fragment rules, summaries, budgets, verdict provenance | Honest `unknown`; never claim an unproven fact |
| Driver/cache | `driver.rs`, `rust_crate.rs`, `manifest.rs` | Module interfaces, object/library/wasm/crate cache keys, link steps | Cache keys include everything semantic; bypass rules stay explicit |
| Repository gate | `crates/devtool` | Counts, snapshots, outline, audit roles/history/decision checks | New canonical docs or directions need explicit gate coverage and tests |

### Type and ownership centralization prerequisite

Before generic ADTs, traits, closures, or concurrency add new type forms,
extract and reuse:

- one type traversal/substitution/occurrence helper over `Ty` (including a
  guard for recursive nominal types);
- one copy/affine/drop classification helper driven by type and owner metadata,
  not scattered matches on `List`/`Option`/`Result`;
- one function-type/closure classification helper if closures or function
  values are introduced;
- one "shareable/portable" classification helper before threaded execution;
- one canonical type-spelling helper shared by mangling, diagnostics, outline,
  and cache keys.

This is a reuse requirement, not new semantics: the first slice that needs a
new type form pays for the shared helper instead of duplicating predicates.

## 3. Research inputs

Research was read-only across the sibling repositories and existing surveys.
No source code was copied; findings are architectural ideas only, and any
future direct reuse requires a license check first.

| Source | Findings that inform Octo | Adopt as direction | Reject or guard against |
| --- | --- | --- | --- |
| Blood (`docs/guide/language.md`, `docs/guide/ownership.md`, `docs/guide/concurrency.md`, `docs/guide/effects.md`, `compiler/comptime/`, `compiler/check/traits_tests.blood`, `compiler/own/thread_crossing_tests.blood`, `compiler/derive/`) | Generic functions and traits with operator traits; affine `Discard`-style bounds; second-class closures; `@derive` as sole AST extension; nominal origin tracking without surface lifetimes; capability-mediated effects; scoped tasks with `par_map`/`par_for` and disjoint chunk mutation; `Atomic`/`Mutex`/`Shared`/`Channel`; `Shareable`/`Portable`; deterministic engine; pure budgeted compile-time VM with cached keys and sealed derives; thread-crossing/capture evidence | Staged nominal generics and traits; second-class closures first; structured parallel regions with checked disjointness; capability-checked runtime services; pure budgeted meta evaluator; derive expansions as ordinary declarations | Do not copy the whole trait/effect system at once; no unsafe or unchecked thread crossings; no implicit task escape; no unbounded compile-time execution |
| Ahsare (`docs/DESIGN_V15.md`, `docs/SPECIFICATION.md`, `ROADMAP.md`) | Path-sensitive proof over a symbolic interpreter; modular call summaries; loop invariants; bounded solver/budgeting/caching; four explicit safe-stripping rules; declared-type trust boundary; false-proved bug and fuzz methodology; no cross-file proof yet | Bounded modular proof with explicit assumptions and provenance; deterministic budgets; soundness regressions for every new rule; conservative cross-module summaries | No unbounded solver, no proof from timeout, no implied trust in unproved callee contracts, no silent stripping |
| Rust (`src/doc/rustc-dev-guide/src/backend/monomorph.md`, `coherence.md`, `closure.md`, `borrow-check/`, `queries/incremental-compilation.md`, `compiler/rustc_monomorphize`, `rustc_trait_selection`, `rustc_resolve`, `rustc_privacy`, `rustc_borrowck`, `rustc_metadata`) | Monomorphization collection before lowering/codegen; coherence and orphan rules; trait-solver complexity and parameter environments; closure capture/borrow analysis; query/incremental dependency boundaries; metadata/privacy filtering | Collect generic instances deterministically before concrete HIR; simple coherence rules; privacy checked at module boundaries; explicit dependency keys | Do not import full trait solver, higher-ranked lifetimes, unsafe interior mutability, or query-engine machinery without measured need |
| GHC (`compiler/GHC/Llvm`, `compiler/GHC/Iface/Recomp.hs`, `compiler/GHC/Tc/{Solver,Instance,TyCl,Types,Utils,Deriv}`, `compiler/GHC/Rename/{Module,Expr,Pat,Splice}`, `compiler/GHC/Driver/Backpack`) | Typed LLVM syntax/printer; per-export/free-variable fingerprints and interface recompilation avoidance; renaming/typechecking/derivation separation; module/package units | Typed IR builder; canonical interface fingerprints for module/object caching; rename/resolve separated from expansion and typecheck | No Backpack-style module language or typeclass dictionary machinery in the prototype |
| Zig (`doc/langref.html.in`, `lib/std/atomic.zig`, `lib/std/Thread.zig`) | Comptime generics and destructuring; explicit atomic value wrappers with ordering; platform thread primitives | Explicit atomic orderings and ownership wrappers; staged compile-time evaluation without hidden host code | No runtime `eval`, no implicit comptime reflection leaking into runtime, no platform-thread API shape copied blindly |
| MLIR surveys (`docs/research-notes.md`) | Structured parallel regions (`scf.forall`/`scf.parallel`), reductions/shared outputs, inspectable mapping/schedule, legality separated from lowering, GPU as separate device pipeline | Structured regions with implicit joins; explicit mapping later; legality analysis separate from lowering; GPU behind its own decision | Do not adopt MLIR dialects/binaries or automatic vectorization/parallelization promises |
| Meta surveys (`docs/meta-survey-tern.md`, `docs/meta-survey-ax.md`, `docs/meta-survey-lnsl.md`) | One language staged early; typed syntax values; derives over declaration reflection; hygiene/provenance; canonical formatting; token measurement concerns | Typed quote/splice and derive in one source language; inspectable expansions; measured token/correctness gates | No second macro dialect, no textual token substitution, no agent-specific compression scheme before measurement |
| LLVM upstream vectorization (`llvm/docs/VectorizationPlan.md`, `SandboxVectorizer.md`, `SandboxIR.md`, `Vectorizers.md`, `Proposals/VectorPredication.md`) | VPlan Legal → Plan → Execute with recipes tying cost to lowering; transactional Sandbox IR with region-local accept/revert; mask + explicit vector length multi-stage roadmap; split SLP analyses; optimization remarks for skipped vectorization | Planning/legality discipline with inspectable alternatives and recipes; transactional region-scoped transforms; predication as an IR concept; target heuristics in tables; diagnostics that name skipped constructs | Do not adopt MLIR/LLVM internals; no automatic vectorization/parallelization promises without measurements; no new IR without a recorded decision |
| GPU direction precedents (`docs/research-notes.md`: Pareas, nCPU, Futhark, Rust `std::offload`, OctoFlow) | Pareas parallel Futhark compiler stages over table I/O; nCPU deterministic GPU-hosted self-hosting compiler with replay/cache; Futhark per-target pipelines and measured thresholds; Rust offload root-manifest separate device compile; OctoFlow runtime SPIR-V JIT rejected | Keep three distinct gated research tracks: A GPU-targeting (separate device pipeline, offload manifest, planning recipes), B GPU-executing (flat SoA bulk-pass spike, measured end-to-end gain), C GPU-resident toolchain (determinism/replay/cache first, far-horizon); each behind its own decision | No GPU-resident/default path or new dependency before measurements and decisions; no runtime JIT; do not conflate hosting, parallel passes, and GPU-targeting |

### Research conclusions that shape all epics

1. **Keep extensions inside the pipeline.** The sibling designs that scale
   separate front-end types from lowering, analyses, and codegen; Octo's typed
   IR, centralized ABI table, and concrete-HIR boundary are the right seams.
2. **Make budgets and determinism explicit early.** Monomorphization limits,
   meta fuel, proof budgets, and parallel scheduling all need fixed semantics
   before surface syntax grows around them.
3. **Prefer structured constructs over raw escapes.** Structured parallel
   regions, typed syntax values, and ordinary declaration expansions avoid the
   "second semantics" problem that closures/macros/threads can create.
4. **Prove less, honestly.** A bounded analysis with provenance and negative
   tests is more useful than a wider analyzer that can over-claim.

## 4. Epic — Generic data types and traits

Current state: built-in `List[T]`, `Option[T]`, `Result[T, E]`, `Vector[T, N]`;
top-level generic functions (D111), generic instance/associated functions
(D122), explicit call-site type arguments (D123), user-declared generic
structs/enums with methods/associated functions on generic owners (D126), and
generic operator methods over the existing operator families (D127).
Traits/bounds, generic exports/main, and generic ABI signatures are rejected
or absent.

### Goals

- User-declared generic structs and enums with concrete monomorphized use.
- Predictable inference from annotations, constructor context, methods, and
  explicit type arguments, without exposing templates downstream.
- Coherent nominal type identity, ownership/drop, and error messages.
- A small trait/bound layer only after generic ADTs and monomorphization
  naming/interface rules are stable.

### Non-goals

- Higher-kinded types, associated type families, GATs, const generics,
  existential/`dyn` trait objects, specialization, negative impls, variadics,
  arbitrary recursion without indirection, or type-dependent layout hashing.
- Universal boxed/type-erased generic representations in the first slices.
- Generic C/native/wasm ABI signatures, generic `export`, or generic `main`
  before a dedicated ABI decision.

### Proposed direction

**Representation and identity.** Add generic type applications in the AST and
resolver-stage HIR templates only. A nominal user type's identity is
`(module owner, type name, canonical ordered type arguments)`; arguments are
canonicalized deterministically (no HashMap iteration in mangling). The
existing function template mechanism in `mono.rs` is generalized to collect
type instances from annotations and expression contexts into a worklist,
deduplicating by canonical identity. Instances are elaborated to ordinary
concrete HIR where `Ty::Param` no longer occurs; borrow/lower/MIR/interpreter/
LLVM/ABI/proof only see concrete types.

**Recursion and size.** Self-referential generic or non-generic values must
pass through an indirection (at minimum the existing `List`/`Option`/`Result`
containers, or a pointer-like built-in only if a decision adds one). Direct
by-value cycles are rejected with a source-located infinite-size diagnostic.
Monomorphization rejects expansion beyond the existing depth/instance budgets
and reports the instantiation chain. The exact depth/instance limits may be
revisited only with measurements.

**Ownership and dispatch.** Copy/affine, drop order (field declaration order),
borrow rules, operator methods, and method dispatch are computed after
substitution through the centralized type helpers. Inherent methods are looked
up on the substituted nominal owner; duplicate names, method/variant
collisions, and wrong receiver modes keep existing diagnostics. `.clone()`
remains reserved and requires concrete `Copy`/clone behavior to be defined
before a generic type can be cloned implicitly; explicit user-defined clone
methods remain ordinary methods.

**ABI boundary.** Concrete monomorphized structs/enums follow the same ABI
classifier as non-generic user types. Until a decision extends ABI mappings,
only already-supported concrete shapes are accepted at C/native/wasm
boundaries; unsupported payloads reject with `E0009`, never erase or widen.
Generic `export`/`extern` declarations stay rejected until an ABI decision
specifies symbol ownership and instantiation transport.

**Traits and bounds (later stage).** Introduce nominal traits with method
signatures and explicit `impl Trait for Type` blocks, resolved statically at
monomorphization. Coherence rules start simple and checkable:

- an implementation must be in the trait's module or the type's module
  (or a module allowed by a recorded orphan policy);
- at most one implementation per `(trait, type)` pair; overlap and duplicate
  impls are rejected;
- public trait/impl signatures cannot expose private types;
- inherent methods take precedence over trait methods; ambiguity between
  multiple in-scope trait methods is a diagnostic, not a silent pick;
- blanket and conditional impls stay out until the first coherence slice and
  its tests are stable;
- bounds are checked from explicit and inferred type arguments; no dictionaries
  or runtime dispatch in the first slice.

Operator methods remain the existing `op_*`/`op_r*`/`op_i*` surface; a future
decision may let a trait satisfy operator dispatch, but must specify precedence
and diagnostics rather than changing current rules implicitly.

**Interpreter, proof-lite, and module interaction.** Since monomorphization
produces concrete HIR, the interpreter and proof-lite initially see ordinary
concrete structs/enums and functions. They must not special-case template
parameters. Interfaces for generic declarations (Epic 5) must agree with the
mangling/instantiation policy before parallel compilation is attempted.

### Rejected alternatives

- Keeping `Ty::Param` in MIR/codegen and resolving at use sites: leaks
  unresolved semantics into every stage and defeats snapshots/proofs.
- Type-erased/boxed instances: changes ownership, ABI, and performance with no
  evidence and hides concrete drop behavior.
- Zig-style comptime-only generics: makes static errors weaker and entangles
  this epic with the gated meta evaluator.
- Full trait solver/dictionary passing/dynamic dispatch in the first trait
  decision: disproportionate compiler complexity before static dispatch is
  exercised.
- Macros as a substitute for generic declarations: duplicates Epic 2 and
  encourages source rewriting.

### Staged slices and exit criteria

- **S1 — generic structs/enums + concrete monomorphization.** Syntax, type
  identity, substitution, field/variant layout, drop/copy classification,
  inference from annotations and constructors, recursion rejection, budgets.
  Exit: resolver unit tests; parser/checker diagnostics; run, oracle, and trace fixtures
  for generic products/sums and moves/drops; exact IR snapshots; ABI rejection
  fixtures; all existing snapshots unchanged.
- **S2 — generic methods, associated functions, and operator methods.** Method
  lookup after substitution, explicit/inferred combinations, operator
  precedence and arity/return checks. Exit: fixtures per operator family,
  diagnostics for ambiguous/missing/wrong-receiver methods, native/interpreter
  parity, monomorphization determinism test.
- **S3 — nominal traits and bounds.** Declaration/impl syntax, static bound
  checking, coherence/orphan rules, visibility, method resolution, no
  dynamic dispatch. Exit: positive/negative coherence fixtures, cross-module
  visibility diagnostics, interpreter/native parity, proof-lite behavior for
  trait methods documented, module interface digest coverage.
- **S4 — ABI/export decision (gated separately).** Decide whether generic
  concrete instantiations may cross C/Rust/native/wasm boundaries and how
  symbols/ownership transfer; do not start without measured demand.

### Open questions requiring a decision

- Are type parameters inferred in struct literal syntax or only from
  annotations/expected type in the first slice?
- Exact recursive-type rule and whether indirection is only prelude containers
  or also a future pointer type.
- Trait method call syntax and whether operator traits are spelled as traits or
  map onto existing `op_*` conventions.
- Cross-module monomorphization ownership and linkage (shared with Epic 5).

## 5. Epic — Higher meta-programming (levels 2–4)

Current state: D113 implements Level 1 pure scalar constants in the resolver,
prelude-as-source, and repository-only `octo-dev outline`. Higher levels are
gated by D107 prerequisites: typed syntax values with hygiene/provenance,
deterministic budgets/capabilities, inspectable expansions, caching, and a
measurement gate.

### Goals

- Declarative reflection/derive over declarations whose output is ordinary
  Octo declarations, never hidden codegen hooks.
- Typed quote/splice in the same language, with hygienic binding and explicit
  provenance, evaluated by a pure deterministic compile-time evaluator.
- Delimited syntax forms parsed into typed syntax values without turning the
  parser into an arbitrary grammar-rewriting host.
- Inspectable expansions and content-addressed caching that never affect
  correctness.

### Non-goals

- Textual token substitution, arbitrary `eval` at runtime, host FFI/plugin
  execution during compilation, a Rust proc-macro dialect, third-party derive
  crates, or implicit formatting rewrites.
- Compile-time I/O, network, environment reads, or wall-clock-dependent
  evaluation.
- Reflection into private function bodies or private declarations outside the
  explicit visibility/meta capability grant.
- Adding public `octo` CLI flags before a dedicated UX decision; repository
  tools stay under `octo-dev`.

### Proposed direction

**Typed syntax values.** Extend the compiler with a dedicated `syntax` (or
equivalent) type domain representing typed declaration/expression fragments as
structured nodes with stable node identity, source spans, and provenance
tags. A syntax value distinguishes definition-site and call-site binders.
Quote constructs create syntax values; splice constructs insert typed syntax
values only at explicitly permitted positions (initially declaration positions
and selected expression positions in a later slice). The evaluator operates on
this typed domain and ordinary pure language values; it cannot fabricate raw
text.

**Hygiene and provenance.** Every expanded declaration carries provenance from
the generating item and call site. Bound names introduced by a quote are
hygienic by default; capturing an existing name requires an explicit,
diagnosable mechanism rather than accidental textual capture. Generated
declarations participate in normal resolution/type checking; errors report both
the expansion call site and the quoted origin. Expansion output is stable and
independent of hash-map iteration or ambient time.

**Evaluator and capabilities.** Define a pure compile-time evaluator subset
(expressions, functions, matches, recursion, and the `syntax` operations
needed by the slice) with explicit capabilities for reading declaration
metadata. No host functions, filesystem, network, or unsafe operations. The
evaluator uses deterministic step/memory/output-node budgets and a recursion
limit; exceeding a budget is a diagnostic, not a hang or silent truncation.
Integers in the evaluator follow checked 64-bit rules consistent with Level 1
constants unless a decision defines wider meta arithmetic.

**Levels.** Keep D107's level split and make each level independently useful:

- **Level 2 — reflection and derive.** A closed, versioned declaration schema
  exposes fields, variants, method signatures, and explicit attributes to
  pure meta functions. Derive expansion runs before ordinary type checking and
  emits ordinary declarations that are typechecked normally. Derive output is
  sealed into the program (no further unconstrained derive recursion without a
  depth/node budget); a derive cannot mutate existing declarations.
- **Level 3 — typed quote/splice and declaration generation.** Add explicit
  quote/splice syntax and pure functions over syntax values, initially for
  declaration generation. Expansion is deterministic and inspectable; splice
  sites are typechecked. Expression-level splicing and compile-time
  specialization are separate decisions with their own budgets and proof/
  interpreter effects.
- **Level 4 — delimited syntax blocks.** Parse an explicitly delimited token
  tree into syntax values and pass it to a typed meta function that returns
  declarations/expressions. The parser recognizes only the delimiter and
  bounded token-tree syntax; it does not mutate operator precedence or accept
  arbitrary new grammar rules. Expansions are fully typechecked and reported
  with provenance.

**Inspection and caching.** Provide a repository-side expansion view through
`octo-dev` (name/flags to be decided only when the slice is recorded) and
emit a deterministic expansion manifest usable in tests. Cache compiled meta
evaluations keyed by source/compiler/ABI/prelude/evaluator version and
capability configuration; cache entries are never required for correctness and
cannot hide diagnostics. Cache writes must be atomic and respect existing cache
enable/disable controls.

**Measurement gate.** Before expanding the surface past derives, measure total
tokens (source + context + generated expansion + correction), first-pass
correctness, and repair cost on a documented corpus as required by D107;
record the method and results in `docs/benchmarks.md` or a dated research note.
Do not claim token savings without that measurement.

### Rejected alternatives

- **Textual macros:** break spans, hygiene, formatter stability, and type
  checking, and create a second language.
- **Proc-macro/external compiler plugins:** require unsafe/trusted native code,
  third-party dependency policy, and ABI decoupling that the prototype avoids.
- **Full Zig-style comptime execution of arbitrary runtime code:** conflates
  runtime calls/I/O with compilation; a restricted pure evaluator keeps
  determinism and budgets checkable.
- **Derive as direct compiler codegen hooks:** bypasses HIR snapshots,
  ownership checks, and module privacy.
- **Arbitrary grammar-rewriting syntax blocks:** destabilize parsing/tooling
  and formatter guarantees; delimited syntax values give most value first.

### Staged slices and exit criteria

- **S1 — reflection schema + derive level.** Closed declaration schema,
  attributes, sealed derive expansion, budgets, provenance. Exit: meta unit
  tests, UI diagnostics for bad attributes/expansion/recursion, run/oracle
  cases where derived declarations use normal semantics, formatter/outline
  stability, no existing IR snapshot changes.
- **S2 — pure meta evaluator + quote/splice declarations.** Typed syntax values,
  hygiene tests (shadowing/capture), step/memory/node budget tests, deterministic
  repeat tests, cache key-hit/miss equivalence tests, expansion inspection test.
  Exit: interpreter-level meta unit tests, diagnostics with dual spans,
  differential tests proving cached vs uncached output identical.
- **S3 — delimited syntax blocks + measurement.** Token-tree parsing, explicit
  splice positions, expansion manifest, measured corpus report before broader
  claims. Exit: parser diagnostics for malformed/non-value syntax, hygiene and
  provenance fixtures, formatter/outline behavior, CI gate and docs updated.
- **S4 — expression splicing/specialization (gated separately).** Only after
  S2/S3 budgets and measurement are stable; decide interactions with
  proof-lite (generated contracts), interpreter traces, and caching.

### Open questions requiring a decision

- Attribute syntax and which declarations/fields may opt into reflection.
- Whether derive expansions run before or after module visibility resolution
  and how generated `pub` items interact with imports.
- Expansion inspection interface naming and whether it stays repository-only
  until a public CLI UX decision.
- Exact capability vocabulary and whether user-authored meta functions can
  request extra declaration access.

## 6. Epic — Structured concurrency and acceleration

Current state: `parallel_map` with top-level `(Int) -> Int` and optional
immutable `Int` context (D115/D121), synchronized runtime printing/allocation,
bounded native pthreads, deterministic interpreter/wasm execution; typed SIMD
vectors and target profiles (D112/D114–D120). No language threads, atomics,
mutexes, channels, cancellation, wasm threads, floats/tensors, or GPU surfaces.

### Goals

- Structured parallel regions with lexical scope and implicit join, extending
  the existing `parallel_map` idea rather than exposing raw detached threads.
- Ownership/borrow-checked sharing rules that make data races static errors
  wherever possible, with explicit synchronization only where chosen.
- Deterministic reference behavior in interpreter and single-threaded wasm;
  native execution remains source of truth for race-free observable results.
- A typed IR and target profile path for atomic/synchronization operations.

### Non-goals

- Unsynchronized global mutable state, unsafe blocks, implicit parallelization,
  or automatic vectorization promises.
- Full Rust `Send`/`Sync`/lifetime machinery or async/await in the first
  decisions.
- Wasm threads before a dedicated host/shared-memory decision; GPU/Burn-style
  acceleration before float/tensor/device semantics and an external runtime/
  backend decision.
- Adding a third-party threading or GPU dependency to the compiler workspace.

### Proposed direction

**Structured regions first.** Generalize data-parallel workers into structured
regions with an explicit index space, private-by-default local state, explicit
shared read-only captures, and explicit reductions/outputs. Every region has a
single join point and cannot leak a task handle or borrowed reference outside
its lexical scope. `parallel_map` remains a specialized, compatible form; new
constructs such as a structured for/forEach form require their own decision
covering syntax, result ownership, nesting, traps, and trace naming.

**Shareability and capture rules.** Introduce centralized type predicates for
values that are safe to share immutably across workers, safely moved into a
worker, and safe for a worker to return. Copies/immutable scalars and
immutable strings may share; affine owners move unless explicitly cloned;
`ref`/`mut ref` parameters cannot escape into tasks; mutable access in a
parallel region is permitted only through disjoint indexed chunks whose
disjointness is checkable from the iteration space and place formation.
Worker closures eventually reuse the second-class closure rules from Epic 8;
until closures exist, worker tops stay top-level functions with explicit
arguments, as in D115/D121. Failure/trap policy is defined before spawning:
a trap aborts deterministically and does not leave detached workers running.

**Shared state and synchronization.** Keep shared mutation out of the first
structured-region slice. Add runtime-backed library types only behind a new
decision:

- `Atomic[T]` over supported scalar/vector lanes with explicit load/store/RMW/
  compare-exchange orderings. Start with the ordering subset expressible in
  the typed IR and runtime without unsafe user code; invalid ordering/type
  pairs are diagnosed.
- `Mutex[T]` guarding an owned value with a lexical/call-scoped guard that
  cannot escape; guard drop releases the lock. Ownership of the guarded value
  follows ordinary move/drop rules.
- `Shared[T]`/reference-counted immutable or mutex-protected sharing with
  deterministic drop when the last handle releases; no cycle collector.
- `Channel[T]` carrying owned values between structured tasks, with explicit
  bounded/unbounded policy and close/error semantics; send/receive ownership
  checks are static where possible.
- Cancellation, if added, must be structured (region-scoped) and specify
  whether a cancelled worker observes partial effects; no detached future
  objects in the first decision.

**Capabilities and runtime services.** Parallel workers may call only
operations whose runtime support is thread-safe. Keep synchronized allocation
and printing already present for `parallel_map`; extend runtime support only
as needed. If capability annotations (`needs`/`provide`-style) are introduced,
they are checked from effect summaries at resolved call boundaries rather than
passed as unchecked strings. Effects of runtime calls (allocation, printing,
traps, locking) are explicit in the metadata used by both the resolver and
proof-lite.

**Interpreter, wasm, and native.** Define one deterministic scheduling model
for the interpreter (for example, deterministic task order with explicit
synchronization observations) so trace/oracle tests are stable; programs that
depend on unsynchronized interleavings are rejected by ownership rules or
explicitly nondeterministic and excluded from deterministic oracle guarantees.
Freestanding wasm stays single-threaded until a decision adds shared memory,
atomics, and host requirements; reject threaded constructs on wasm before
that. Native uses the existing bounded worker pool/runtime pattern; extend it
to nested regions and new runtime primitives only with deterministic
join/trap behavior and bounded worker counts. Measure before choosing thread
counts or claiming speedups.

**Typed IR and target profile.** Add atomic/fence/thread-local primitives to
the typed LLVM IR model with explicit ordering enums and target validation;
lower through the typed printer. Extend `target.rs` with validated thread/
atomics features and include them in cache keys for objects/executables. Keep
wasm validation target-specific and explicit.

**Floats, tensors, and GPU (separate track).** Floating-point/tensor work is
not a prerequisite for CPU structured concurrency and should be a separate
decision: define IEEE/edge-case semantics, interpreter behavior, printing,
ABI mapping, and proof-lite treatment before adding language float/tensor
types. GPU/Burn-style acceleration requires an explicit external runtime/FFI
or backend decision, device memory/transfer semantics, and a separate target
path; do not route GPU through the native thread model or adopt MLIR/device
libraries implicitly. Auto-vectorization/parallelization remains a later
legality-analysis and measurement track after explicit vector/parallel
semantics are stable.

**GPU direction tracks (research only; details in `docs/research-notes.md`).**
Keep three independent questions separate and gated rather than collapsing
them into "GPU support":

- **A — GPU-targeting compiler.** Octo emits programs for a GPU while the
  compiler runs on CPU. This is a separate device pipeline beside the
  native owned-backend ladder, sharing the backend contract and cache keys.
  The first artifacts are design-only: a device-model note (int/bool subset
  until floats are decided, memory/transfer model, kernel roots from existing
  `parallel_map` workers, trap semantics) and a planning prototype over
  existing `Vector[T,N]`/`parallel_map` lowerings that follows the
  legality → plan → execute discipline with cost tied to lowering. A
  manifest-of-roots offload pipeline (host manifest → separate device compile
  → host embed via an external runtime) requires its own runtime/toolchain
  decision; no device syntax, dependency, or implicit offload without one.
- **B — GPU-executing compiler.** Octo's own bulk analysis/optimization
  passes run as GPU kernels over flat structure-of-arrays tables while the
  CPU keeps orchestration, I/O, and diagnostics. The spike is scratch-only:
  flatten one existing integer-indexed analysis (CFG reachability/liveness/
  move-state, D130/D209/D210/D214) and prototype a parallel version (for
  example in Futhark) against the real corpus; require measured end-to-end
  gain across cold, incremental, and batch builds, including dispatch and
  transfer overhead, plus scheduling-order-independent deterministic output.
  No GPU dependency enters the default workspace and nothing starts with
  register allocation or the whole compiler.
- **C — GPU-resident compiler toolchain.** Most of the compile pipeline runs
  on GPU hardware with the host reduced to I/O, OS services, and diagnostics
  transport (nCPU host-SVC and Direct GPU Compilation host-RPC patterns).
  This is far-horizon design/scratch research that would amend invariants:
  first produce a residency boundary/determinism/replay/trace spec, run a
  smallest honest deterministic feasibility spike with content-addressed
  caching (D110/D134/D135), measure residency economics against the CPU
  pipeline, and gate any platform/runtime choice and use case on recorded
  decisions. It is not required for self-hosting, the native backend ladder,
  or Direction A, and it is never runtime JIT or the default path without a
  decision.

### Rejected alternatives

- **Raw `spawn` + join handles with shared `&mut` access:** exposes data races
  before a shareability model exists.
- **Thread-per-call runtime API with implicit globals:** makes reasoning and
  trap behavior nondeterministic and hard to test.
- **Borrowing mutable data into workers without disjointness proof:** violates
  the borrow model; disjoint chunks must be expressible and checkable.
- **Wasm threads before toolchain/host decision:** shared memory/atomics
  requirements cross compiler, runtime, and host contracts.
- **Treating `parallel_map` as permission for arbitrary threads or GPU:** each
  surface needs its own ownership/ABI/runtime rules.
- **Importing an effect system wholesale:** capability checking should start
  from concrete runtime operations and summaries, not a general type effect
  calculus.

### Staged slices and exit criteria

- **S1 — structured parallel region with disjoint chunk mutation.** Extend the
  region model and ownership checks; top-level workers still allowed; no shared
  mutable state outside disjoint chunks. Exit: checker diagnostics for
  escaped/conflicting captures, disjointness and trap tests, deterministic
  trace/oracle fixtures, native bounded-worker tests, unchanged default IR.
- **S2 — atomics and fences.** Typed IR ops, target validation, runtime support,
  explicit ordering subset, type/ordering diagnostics. Exit: typed IR unit
  tests, run/oracle tests for synchronization patterns, wasm target rejection
  or single-thread behavior specified, cache-key tests for target features.
- **S3 — `Mutex`/`Shared`/`Channel` with ownership and drop.** Guard/capture
  escape rejection, last-handle drop, affine send/receive, bounded channel
  behavior. Exit: borrow/checker tests, run, oracle, and trace fixtures, leak/drop
  checks, no detached escape paths.
- **S4 — cancellation/nested regions/wasm threads/GPU gated separately.** Each
  needs its own decision and measurements; no implied authorization from S1–S3.

### Open questions requiring a decision

- Exact syntax and result ownership for structured regions beyond
  `parallel_map`.
- Which orderings and atomic widths are in the first surface, and how atomic
  operations are exposed (methods vs built-ins).
- Whether capability annotations are user-visible now or effect metadata stays
  internal until a concrete service boundary exists.
- Interpreter nondeterminism policy for synchronized programs.

## 7. Epic — Module interfaces and separate compilation

Current state: named modules, non-transitive `pub` imports, stable symbols,
per-module object emission and caching for multi-module native executables
(D109/D110), and canonical in-memory per-module interfaces with deterministic
fingerprints captured before monomorphization (D129, validation only), plus
qualified module access with import aliases (D131), and explicit `pub import`
public re-exports with transitive visibility closure in resolver/interface
fingerprints (D132). Single-module programs and libraries, wasm32, generated
Rust crates, and `emit` use the whole-program path; multi-module native static
libraries use scoped per-module `-fPIC` objects and cached archives (D219),
multi-module freestanding wasm libraries use scoped wasm objects and cached
wasm modules (D220), and multi-module `--rust-crate` archive builds reuse the
scoped native module library path (D221); native static-library
archives, freestanding wasm library modules, and generated Rust crate archives
are content-addressed cached by IR, toolchain identity, profile flags, and
linked runtime identity (D134); separate-compilation module object and
executable cache keys now include each module's interface fingerprint plus
direct-import fingerprints (D135). Interface-driven cross-module linking and
globs remain deferred; struct field visibility (`pub` fields with
module-private unmarked fields) is implemented in D133; ordinary imports stay
non-transitive and type names stay program-global; public contract signatures
(`requires`/`ensures` clause texts rendered canonically in functions, methods,
and associated functions) are included in interfaces and fingerprints with
format/prefix v4 (D215), and canonical rendered interface text is parseable
through `ModuleInterface::parse` with format, ordering, fingerprint, and
canonical-text validation (D216); D218 persists the canonical interface text
alongside cached native module objects and validates it on object-cache hits,
D219 extends scoped object/interface caching and cached archives to
multi-module native static libraries, D220 does the same for freestanding
wasm32 libraries, and D221 reuses the native scoped module path for
multi-module generated Rust crate archives, while linker consumption and
interface-driven cross-module linking stay deferred.

### Goals

- A canonical module interface artifact and fingerprint mechanism so separate
  compilation is sound for more targets, not just native executables.
- Cache keys and invalidation driven by semantic interfaces rather than
  incidental source timestamps.
- Incremental language additions for qualified access/aliases/re-exports and
  field visibility that compose with existing privacy rules.

### Non-goals

- A package manager, build system, artifact registry, or manifest-driven Cargo
  automation.
- Arbitrary binary serialization formats or unstable on-disk formats that are
  not covered by versioned tests.
- Implicit upward manifest discovery or dependency resolution beyond current
  `octo.toml`.
- Splitting the compiler into a query engine or full incremental compiler
  without a measured need.

### Proposed direction

**Typed module interface.** For each module, derive a deterministic interface
from resolved HIR, not source text:

- module identity/name and compiler/semantics format version;
- public constants, functions, types (fields/variants and layout-relevant
  visibility), methods/associated functions, exported symbols, and their
  resolved signatures/types;
- public contract signatures if proof summaries cross modules (Epic 9);
  D215 includes canonical `requires`/`ensures` clause texts in interfaces and
  fingerprints, while cross-module proof-summary consumption stays deferred;
- import requirements needed by consumers, with non-transitive exports not
  silently re-exported;
- generic/template declarations with a digest of the typed template body when
  consumer-side monomorphization needs it;
- no private items/bodies and no absolute build paths unless the interface
  itself contains path-sensitive diagnostics data.

The interface is canonicalized (deterministic ordering, canonical type
spelling) and fingerprinted with a versioned hash covering compiler ABI/semantic
version, target-independent interface content where possible, and any
target-specific layout/ABI facts required by object consumers. Fingerprints are
stable across filesystem order and do not depend on wall-clock time.

**Invalidation and caches.** Separate semantic invalidation from build outputs:
source digest and imported interface fingerprints determine a module's
interface/output freshness; object cache keys include module IR digest, runtime
digest, Clang/LLVM identity, target/CPU/opt profile, flags, and dependency
interface fingerprints. Executable/library/wasm/crate cache keys include every
linked object/artifact key and toolchain identity. Any path embedded in
generated IR remains part of the relevant key so two source paths cannot
collide with different trap/check strings. Cache bypass rules stay explicit
(`--link` native executables remain uncached; D134 caches libraries, wasm, and
crate archives) and are revisited one target at a time with tests proving
hit/miss equivalence.

**Generic instantiations across modules.** Before cross-module generic
separate compilation, decide the ownership/linkage rule. Proposed direction:
providers export typed templates in interfaces; consumers emit concrete
instances using a canonical symbol/mangle that is identical across modules,
with linkage that permits safe deduplication at link time (or a recorded
provider-side instantiation protocol if link deduplication is unavailable on a
target). Until that rule is decided and tested, generic declarations across
separate object modules keep the whole-program fallback or reject; never emit
duplicate strong symbols that depend on link order. Rust's monomorphization
collection approach and GHC's interface fingerprints are the reference ideas;
the concrete linkage choice must be validated for native and wasm toolchains.

**Separate-compilation expansion stages.**

- **S1 — interface/fingerprint foundation.** Build canonical interfaces for all
  modules in the current pipeline without changing CLI/link behavior; use them
  to validate symbol/interface consistency and expose unit tests. Exit:
  interface determinism tests, privacy/type checks, no snapshot changes.
- **S2 — libraries and wasm/crate caching.** Extend object/module caching to
  static-library and wasm32 builds and generated Rust crates only where
  deterministic linking and toolchain identity are testable; keep whole-program
  fallback when disabled or unsupported. Exit: cache-hit/miss oracle tests with
  isolated `OCTO_CACHE_DIR`, byte-identical behavior, `--link`/manifest rules
  preserved, path-sensitive IR key tests.
- **S3 — qualified module access and aliases.** Add explicit module aliases and
  qualified resolution for module-scoped values/constants/functions/constructors
  while keeping program-global user type names unless a later decision changes
  type identity. Resolve against interfaces/scope data consistently; reject
  aliases that collide with imports/private names using existing visibility
  diagnostics. Exit: resolver tests, cross-module run and oracle fixtures, ambiguity
  diagnostics, formatter/outline support.
- **S4 — re-exports and field-level visibility.** Define `pub use`-style
  re-export syntax and transitive visibility closure only with explicit rules
  for fingerprinting and privacy; define field visibility (`pub field` or
  equivalent) with construction/pattern-matching/ABI implications. Globs are
  last or rejected if they make deterministic resolution/fingerprints
  ambiguous. Exit: interface digest changes covered by tests, privacy
  diagnostics for construction/matching/access, module interface compatibility
  tests.

### Rejected alternatives

- **Header/source-text hashing as the interface:** misses type substitutions,
  visibility normalization, and semantic equivalence; source hashes also
  invalidate on comments/formatting.
- **Whole-program AST recompilation presented as separate compilation:** defeats
  the target cache goal and hides dependency invalidation bugs.
- **Timestamp-based cache freshness:** non-deterministic and prone to stale
  artifacts; use content digests and version tags.
- **Qualified syntax that renames all types at once:** changes crate-wide type
  identity, mangling, and ABI compatibility in one step; stage value/module
  paths before type identity changes.
- **Globs/re-exports in the first visibility slice:** ambiguity and interface
  closure complexity need the base interface tests first.

### Open questions requiring a decision

- On-disk interface serialization format and whether interfaces are persisted
  artifacts or in-memory/cache-only initially; D216 provides canonical text
  round-trip parsing/validation and D218 persists/validates canonical text
  alongside cached native module objects and multi-module native library
  objects (D219), while linker consumption and broader persistence/artifact
  policy remain open.
- Whether cross-module generic instances use link-time deduplication or a
  provider-side instantiation strategy per target.
- Exact syntax for aliases/qualified names and whether user type names ever
  become module-qualified.
- Field visibility implications for matching privacy and generated Rust crates.

## 8. Epic — Closures, patterns, custom indexing, and CFG view

Current state: no closures or general pattern matrix; patterns are existing
match forms for enum/Option/Result types (D037/D109), while structural tuple
types, parenthesized tuple literals, numeric tuple field access (`tuple.0`,
D204), parenthesized irrefutable tuple destructuring statements
(`(p1, p2, ...) = expr`, D206), tuple `match` patterns with wildcard,
literal, binding, and nested tuple patterns plus matrix
reachability/exhaustiveness diagnostics (D207), and structural tuple
equality/inequality over recursively equality-comparable elements (D211),
lexicographic tuple ordering over tuples of `Int` (D212), and guarded tuple
match arms (D217) exist;
custom indexing read and simple variable-target assignment methods
(`op_index_get`/`op_index_set`) exist (D128), while custom-index projections,
`.clone()`, and compound/swap/parallel targets remain rejected;
reverse in-place compound operator methods (`op_iradd`-style, D136) and
overloaded compound targets for field/list elements (D137) exist; vector-lane
overloaded compound targets remain rejected; forward user `and`/`or` with a
`Bool` right operand short-circuit (D138) while non-`Bool` operands stay
eager; reverse unary operators are absent; structured MIR remains the
executable form, with a
derived validated CFG analysis view over control flow, checks, and trap sites
(D130), with deterministic predecessor/dominator/immediate-dominator/
dominance-frontier/back-edge analyses and differential path-enumeration tests
(D209), deterministic block-boundary liveness (D210), and an analysis-only
move/drop-state dataflow consumer (D214), while no codegen/interpreter/borrow
consumer is migrated onto the CFG view yet.

### Goals

- Add high-value semantics with clear ownership/drop rules and no second
  execution model.
- Keep parsing and existing assignment/swap/parallel-assignment surfaces
  unambiguous.
- Derive analysis views (CFG) without rewriting the working structured MIR
  until justified by measurements and tests.

### Non-goals

- Closures with GC/heap environments, dynamic dispatch, or escaping borrowed
  captures.
- Tuple/pattern destructuring with partial affine moves, or-patterns,
  guards, custom pattern syntax, or exhaustiveness over arbitrary user
  predicates in the first slice.
- Custom indexing that returns escaping references or projects inside place
  chains.
- Replacing structured MIR/interpreter with a CFG interpreter immediately.

### Proposed direction

**Operator surface completion.** Reverse in-place methods (`op_iradd`-style)
and field/list-element overloaded compound targets share dispatch precedence
with D045/D046/D047/D079/D136 and follow the D038/D039 place rules with
right-before-index evaluation and one-time index evaluation (D137): in-place
methods receive a call-scoped `mut ref` place, binary fallbacks store through
ordinary place assignment, affine by-value target moves are rejected, and
vector-lane overload targets stay rejected. Forward short-circuit user
`and`/`or` (D138) uses a dedicated HIR `ShortCircuitForwardCall` lowered to
the existing MIR `If`/call path: the left receiver evaluates once first, then
the right Bool operand once; decisive `False`/`True` skips the method and
returns the deciding Bool, otherwise the method receives `[receiver,
operand]` with value or call-scoped `ref`/`mut ref` arguments. Non-`Bool`
right operands remain eager ordinary calls, borrow/move checks stay
conservative as if the call runs, and proof-lite reports `unknown`;
interpreter, native, and trace events agree. Reverse unary
operators are likely unnecessary (a unary operand is already the receiver, and
forward `op_neg`/`op_not` dispatch on a user type); require a concrete use case
in a decision before adding them. Built-in operator overloading stays rejected
unless a decision defines coherence/identity for primitive types.

**Tuples and destructuring.** Introduce structural tuple types with
left-to-right field order, `Copy` iff all fields are `Copy`, and left-to-right
drop order. To avoid grammar conflicts with D043's parallel assignment
`p1, p2 = e1, e2` and D042 swaps, require parenthesized tuple syntax/patterns
in the first slice and preserve existing unparenthesized forms byte-for-byte.
D204 implements that bounded first slice for tuple types/literals, numeric
field reads and places, whole-value copy/move/clone/drop, interpreter/native
parity, and diagnostics; tuple values remain whole-value affine (no partial
moves). D206 adds irrefutable parenthesized tuple destructuring statements
with nested patterns and `_` wildcards that declare fresh locals, consume
whole affine RHS tuples, and drop wildcard affine leaves; partial moves out of
place chains stay rejected. D207 adds tuple `match` patterns with `_`,
bindings, `Int`/`Bool`/`Str` literals, and nested tuples, evaluating the
scrutinee once, lowering guards to existing `If`/`Destructure` statements,
and running matrix-level reachability/exhaustiveness diagnostics before
lowering while keeping enum/Option/Result matches variant-based. D211 adds
structural tuple `==`/`!=` for tuples whose elements are recursively `Int`,
`Bool`, `Str`, or tuples, lowering to existing field reads and scalar
comparisons with both tuple operands evaluated once. D212 adds lexicographic
`<`/`<=`/`>`/`>=` for tuples whose elements are recursively `Int` or tuples
of `Int`, using the same single-evaluation field/comparison lowering. D213
adds irrefutable tuple patterns in enum/Option/Result variant fields (for
example `case Pair.P((a, b)):`), lowered through hidden field locals and
arm-prefix `Destructure` statements. D217 adds guarded tuple arms
(`case Pattern if expr:`): guard expressions resolve with pattern bindings in
scope, guard bindings are evaluated from a cloned scrutinee so failed guards
fall through without consuming affine values, guarded arms do not cover
patterns for reachability/exhaustiveness, and non-Bool or enum guards are
rejected. Tuple function parameter patterns/`let` syntax, enum patterns
nested inside tuple patterns, or-patterns, reference patterns/`ref` bindings,
and enum match guards remain deferred unless their scoping, borrow-check, and
non-escaping semantics are specified.

**Custom indexing.** Model indexing as explicit desugaring through ordinary
methods, not a new place form first. For reads, `x[i]` may desugar to a
call returning the element by value (copy/move/clone rules explicit). For
writes, a separate setter/call protocol evaluates receiver/index/value in a
fixed order and applies ordinary assignment drop semantics; projection through
a custom index result (`x[i].field`) is rejected until a place protocol that
does not escape references is decided. Built-in list/vector/string indexing
keeps its existing precedence and traps; user types opt in only when no
built-in rule applies. Custom indexing methods must preserve bounds/trap
location conventions and may not silently bypass overflow/borrow checks.

**Closures (second-class first).** Start with non-escaping function values
that have a concrete signature and explicit captures, usable for immediate
calls and as arguments to functions/structured parallel workers. Captures are
limited to values the surrounding borrow/ownership rules allow; mutable
capture requires an explicit borrow mode and cannot outlive the call scope;
affine captures move into the closure value or are cloned explicitly. The
representation can be a stack pair of environment/code pointer with no heap
allocation; returning/storing escaping closures is deferred until a closure
type/trait and ownership rule is recorded. Function item calls remain ordinary
monomorphized calls; no dynamic dispatch, `dyn Fn`, or callbacks across C/wasm
boundaries until an ABI decision.

**CFG MIR as a derived analysis view.** Define a typed CFG view with basic
blocks, terminators, places/operands reused from `mir.rs`, and explicit edges
for branches/joins/traps/checks. The structured MIR stays the executable form
initially; construct the CFG view from it, validate block/edge invariants, and
use it for analyses (liveness, move/drop state, dominance, proof-lite path
refinement) with differential tests against the structured interpreter/native
paths. Only if a future decision moves codegen/interpreter to CFG form should
structured MIR be retired; that decision needs byte-level snapshot migration,
interpreter parity, and proof updates.

### Rejected alternatives

- **Eager lowering for short-circuiting `and`/`or`:** violates short-circuit
  semantics and makes side effects observable differently between engines.
- **Partial moves inside tuples/patterns immediately:** expands drop-state and
  borrow complexity before basic destructuring is proven.
- **Returning references from custom indexing:** violates the parameter-only
  borrow model and invites escaping references.
- **Heap-allocated closures with GC/refcounting first:** adds runtime/ABI/drop
  machinery before non-escaping closures prove the design.
- **Replacing structured MIR with CFG before parity:** high rewrite risk with
  no demonstrated need; derive the CFG view first.
- **Forward short-circuit user `and`/`or` by changing call evaluation order:**
  would change unrelated call semantics; use a dedicated control-flow form.

### Staged slices and exit criteria

- **S1 — mechanical operator completion.** Reverse in-place/fallback and
  field/list-element compound targets (D136/D137). Exit: resolver/checker
  diagnostics, precedence fixtures, run/oracle/trace parity, proof-lite
  `unknown` behavior documented, no snapshot drift beyond new cases.
- **S2 — short-circuit `and`/`or` (D138).** HIR `ShortCircuitForwardCall`
  lowered through MIR `If`/calls: receiver evaluated once, right Bool operand
  evaluated once, return-Bool validation, value/`ref`/`mut ref` operand modes,
  interpreter/native/trace parity. Exit: side-effect ordering tests,
  branch/trace fixtures, proof-lite cases showing honest `unknown` where not
  modeled.
- **S3 — tuples and destructuring.** D204 delivers the bounded tuple base
  (structural tuple types/literals, numeric field places, whole-value
  copy/move/clone/drop, parser disambiguation, UI/run/oracle/trace fixtures,
  and outline support). D206 adds parenthesized irrefutable destructuring
  statements with nested patterns, `_` wildcards, fresh local bindings,
  whole-tuple affine consumption, wildcard affine drops, diagnostics, and
  run/oracle/trace/IR/proof fixtures. D207 completes the S3 pattern-matrix
  slice with tuple `match` patterns, wildcard/literal/binding/nested tuple
  patterns, and matrix reachability/exhaustiveness diagnostics lowered
  through existing control-flow/destructuring forms; D211 adds structural
  tuple `==`/`!=` over recursively equality-comparable elements, and D212 adds
  lexicographic tuple ordering over integer tuples; D213 adds tuple patterns
  in enum/Option/Result variant fields through hidden field locals and
  arm-prefix `Destructure` lowering; D217 adds guarded tuple match arms with
  binding scope, cloned-scrutinee non-consuming fallthrough, Bool-guard
  diagnostics, and coverage exclusion for guarded arms. Exit: parser
  disambiguation fixtures covering D042/D043 forms, move/drop tests, UI
  diagnostics, run, oracle, and trace fixtures, formatter/outline support;
  parameter/`let` patterns, or-patterns, enum match guards, enum patterns
  nested inside tuple patterns, and reference patterns remain deferred.
- **S4 — custom indexing read/write.** Explicit method protocol, evaluation
  order, place-write desugaring, rejection of projections. Exit: bounds/trap
  span tests, evaluation-order side-effect tests, borrow/move diagnostics,
  interpreter/native parity, proof-lite reporting.
- **S5 — second-class closures.** Capture modes, call-scoped lifetimes,
  structured-worker integration plan, no escaping heap closure. Exit: borrow/
  capture diagnostics, move/drop tests, run, oracle, and trace fixtures, formatter/
  outline support.
- **S6 — CFG analysis view.** D130 delivers the typed CFG builder/validator;
  D209 adds deterministic predecessor, dominator, immediate-dominator,
  dominance-frontier, and back-edge analyses with differential simple-path
  agreement tests over branch/loop/check/trap control flow; D210 adds
  block-boundary liveness with match-arm bindings and loop variables as entry
  definitions, and D214 adds a move/drop-state dataflow analysis over MIR
  locals with match/loop entry definitions and branch/loop joins. Remaining
  work: migrate an existing consumer (borrow/move-drop or dominance-driven
  refinement) onto the view with parity tests. Exit: CFG unit tests, agreement
  tests across branch/loop/check/trap fixtures, no change to default
  IR/interpreter output.

### Open questions requiring a decision

- Tuple destructuring syntax and whether tuple patterns reuse the
  parenthesized forms fixed by D204 for types, literals, and numeric fields.
- Exact custom-indexing method names/signatures and whether setter desugaring
  returns `None`.
- Closure capture syntax and whether closures can capture `ref` parameters
  (likely no in the first slice).
- Which analyses migrate to the CFG view first and what structured-MIR
  invariants remain guaranteed.

## 9. Epic — Proof-lite generalization

Current state: bounded proof-lite over typed HIR for a linear-integer/boolean
fragment, DNF/DPLL handling, string-origin boundary conflicts, contract checks,
runtime-check stripping only via explicit `--strip-checks` modes (D032/D096/
D098/D099 and earlier proof decisions), and internal clause provenance with
deterministic budget/unknown causes while the user-facing report format stays
unchanged (D139), variable-divisor proportional identities and single-
variable constant path refinement (D140), bounded symbolic list-index reads
with conservative abstraction fallback (D141), exact symbolic list-element
writes with alias-havoc fallback (D142), exact conditional scalar element
selection for symbolic indices on literal-backed scalar, structural, and
known-variant enum lists, known-origin string lists, recursively uniform and
ragged literal-backed nested lists including nested enum elements, direct
symbolic-index writes into literal-backed lists, and nested symbolic-index
writes into literal-backed nested lists with DNF cube normalization and
subsumption keeping repeated conditional writes within the deterministic cap
(D226/D227/D228/D229/D230/D231/D232/D241/D242/D243/D245),
shape-changing nested literal-list symbolic writes (D248), partial tuple
destructuring with unmodeled fields (D249), place-target operator compound
summaries and literal symbolic place reads (D250), partial parallel
assignment with unmodeled RHS targets (D251), vector length constants
(D252), vector literals and constant lane reads (D253), literal vector operations
(D254), lane-wise vector operators (D255), symbolic vector lane reads
(D256), constant vector lane writes (D257), branching aggregate return
summaries (D258), unknown-sign
nonzero-divisor shared identity and conditional remainder bounds (D246),
refreshed deferred plain-local nested place-chain index steps (D247),
branching pure return-expression case
summaries (D233), branching `mut ref` effect case summaries (D234), and
branch-summary path conditions over struct/parameter fields (D235), enum/
Option/Result discriminant condition mapping with exhaustive case disjunctions
(D236), string-equality branch-condition predicate instantiation (D237),
struct-field/list-element string-condition predicate mapping (D238), and
direct enum-parameter payload template/condition mapping with unrefined
summary guards (D239), nested enum payload mapping through struct/tuple
fields and literal list elements (D240), ragged nested literal-list
symbolic-index selection (D242), payload-free opaque enum conditional
discriminant relation across selection and summary case instantiation (D243),
intra-program proved value-call
summaries (D143), immutable-ref/return-`None`/statement-call summaries
(D144), deterministic repeated-match enum payload reuse keyed by
discriminant/variant/field (D145), call-site `requires` assumptions with
requires-only summary coverage (D146), clause-free summary coverage (D147),
`mut ref` summary coverage with preserved parameters and scalar statement
effect transfer (D148), direct assignment/return mutating expression-call
writeback (D149), struct/enum aggregate `mut ref` effect transfer over
initial scalar-field pairings (D150), static string/list literal templates
inside aggregate effects (D151), mutable symbolic-environment evaluation for
nested/condition/argument mutating calls (D152), parameter-backed list
constant-index element write effects (D153), single exact symbolic-index
list element write effects on pristine caller lists (D154), and
parameter-backed string length/origin effect templates for `mut ref Str` and
struct string fields (D155), and parameter-backed string values in list
element/list-literal resets and known enum payload templates (D156), and
changed-length list value replacements carrying substituted length/element
identity and writes (D157), nested list/field path substitution for
constant-index element write effects (D158), and path-tagged string origin
substitution for nested string copies (D159), and deterministic disjoint
struct-parameter field path symbols for struct-field list element effects
(D160), derived path/origin substitutions rooted at mapped struct-field
list bases (D161), and literal-backed caller list/struct path resolution for
element/field copies including nested lists, strings, and Bool elements (D162),
and value/immutable-`ref`-parameter struct field/list-field resolution against
symbolic or literal caller arguments (D163), and literal value-list argument
elements/fields and container copies (D164), constant-instantiated
symbolic-index list write transfer (D165), and enum parameter/field/list-element
value transfer preserving caller discriminant and payload identity (D166), and
pure return-expression templates for uniform explicit returns including nested
calls and identity/list-alias values (D167), and branching pure return cases
with parameter-only path conditions and conditional `path_i => result ==
value_i` facts, keeping opaque conditions and internal/tainted values on the
tainted arbitrary fallback (D233), branching `mut ref` effect cases with
parameter-only path conditions and conditional final-value facts, keeping
opaque conditions, tainted/internal templates, and unsupported final shapes on
the tainted havoc fallback (D234), branch-summary path conditions resolving
struct-field and literal parameter paths through shared parameter mappings
(D235), enum/Option/Result discriminant condition mapping with exhaustive
case-condition disjunctions (D236), string-equality branch-condition
predicate instantiation (D237), struct-field/list-element string-condition
predicate mapping (D238), direct enum-parameter payload template/condition
mapping (D239), nested enum payload mapping through mapped enum paths (D240),
nested enum literal-list symbolic-index selection (D241), ragged nested
literal-list symbolic-index selection (D242), payload-free opaque enum
discriminant-only conditional equality (D243), and a conservative tainted-havoc
fallback for unknown or uninstantiable `mut ref` effects that proves clauses
independent of the mutated value while dependent clauses stay `unknown`
(D168), and path-backed havocked list identities preserving constant-index
reads/writes across loop and call-effect havoc while tainting elements read
under tainted havoc bases and summary values derived from tainted arguments
(D169), ordinary reverse operator call summaries preserving left-before-
receiver evaluation order and receiver-first parameters (D170), and
short-circuit forward/reverse boolean operator calls modeling decisive
operands and contract-free, `mut ref`-free operator-method summaries while
contract-bearing or effectful operator methods stay out of fragment (D171),
and loop preservation havoc covering locals mutated by summarized or
unmodeled calls and operators with `mut ref` arguments in conditions,
invariants, and bodies (D172), distinct constant-offset symbolic list write
keys (D173), compound-assignment RHS-before-target evaluation order (D174),
built-in boolean short-circuit side-effect gating (D175), deferred-
operand copy-local refresh matching lowering evaluation order (D176), and
failed-literal-field mutation gating when field evaluation leaves the
fragment (D177), contract-clause side-effect tracking across `requires`/
`ensures` evaluation and call summaries (D178), list-literal item
side-effect modeling with deferred copy-local refresh (D179), discarded
expression-statement effect evaluation (D180), nested place-chain
index-read side-effect modeling (D181), constant-index writes on freshly
modeled nested lists with read-back (D182), deeper constant-index writes
through synthesized fresh-shape nested elements with taint conservatism
(D183), multi-key symbolic-list summary transfer with disjoint-key,
duplicate-key, alias, and mixed-constant boundaries (D184), and linear
equality path refinement with exact-coefficient division and chained
substitution (D185/D186), deterministic arbitrary element reads for
unwritten elements of freshly modeled nested lists (D187), and nested
fresh-shape list-template materialization in `mut ref` symbolic summaries
(D188), nested fresh-shape leaf-template materialization for multi-field
struct elements (D189), shared synthetic identity for repeated internal leaf
variables in one summary template (D190), and compatible aliasable symbolic
writes with equal stored values (D191), and initial-element pairing that
preserves untouched sibling facts across in-place nested summary updates
(D192), and propagation of paired initial-element metadata through chained
summary transfers (D193), compatible constant/symbolic list-write
composition for direct lists, reads, and summary transfers (D194), and
proof-context-disjoint constant/symbolic write keys such as `i >= 1` or
`i < j` (D195), and callee-requires-context template validation and
path-disjoint summary write transfer (D196), caller-context summary write
composition for statement calls (D197), caller-context propagation through
expression and operator summary calls (D198), context-proven sign and
magnitude bounds for variable divisors (D199), context-proven sign/lower
bounds and canonical monomial identities for nonlinear multiplication
(D200/D222), exact small-dividend
division/remainder identities (D201), nonzero-divisor remainder bounds with
context-proven nonzero divisors (D202), context-proven zero-dividend
exact identities (D203), exact shared quotient/remainder relations for
context-proven variable-divisor signs (D223) and the same identity for
unknown-sign dividends with a proven divisor sign (D224), and structural tuple parameter/literal/field/nested
modeling with destructuring bindings, tuple return summaries, D207 tuple
match guards, D211 structural tuple equality/inequality, D212 tuple
ordering, and partial destructuring with unmodeled fields (D208/D211/D212/D249).
Recorded gaps
include conflicting aliasable symbolic list keys, further symbolic-write
composition, deeper paths, zero or nonzero-unproven
divisors with unknown sign and general nonlinear quotient/remainder/product identities, unmapped
string-origin effects/complex symbolic list
writes/incompatible nested literal-list symbolic writes, repeated nested
symbolic writes beyond the subsumption cube representation, conflicting nested
literal-list shapes, out-of-bounds ragged writes, and opaque cross-literal
string content/effectful or interface-backed
separate-compilation summaries, loop
invariants, remaining
enum equality/discriminant reasoning beyond repeated-match payload identity,
and other explicit out-of-fragment cases.

### Goals

- Extend the proved fragment incrementally while keeping every unsupported
  case honestly `unknown`.
- Add bounded modular reasoning (call summaries, loop invariants) with explicit
  trust/provenance rules.
- Make budgets deterministic and results reproducible across runs.

### Non-goals

- Adding an SMT solver or third-party proof dependency to the workspace.
- Proving floating-point, concurrency interleavings, or arbitrary user
  predicates without their semantics.
- Treating timeouts, solver caps, or unproved callee contracts as proof.
- Changing stripping safety rules or removing checks marked `unknown`/`failed`.

### Proposed direction

**Fragment registry and provenance.** Organize proof-lite rules as named
fragments with explicit preconditions and conservative fallback. Every clause
verdict should be explainable (which rule/fragment produced `proved`, failed,
or `unknown`, and why). Preserve the existing user-facing `prove` report format
until a dedicated output/CLI change is decided; internal provenance can feed
diagnostics/tests first.

**Path and place precision.** Extend symbolic evaluation for field paths and
list/vector elements where index/length facts are in the linear fragment;
otherwise havoc the affected root and report `unknown`. Model assignment/swap/
parallel assignment consistently with MIR/ownership (including drop/move
effects where they affect values). Symbolic indices need bounded interval/
length reasoning; avoid inferring facts from comments or declared-only
invariants that the type system did not enforce.

**Divisors and arithmetic.** Add interval/divisibility facts so nonzero divisor
conditions can close some branches, but only when the checker proves the
condition; zero-by-constant and out-of-range cases keep existing trap behavior.
Checked arithmetic overflow reasoning follows the same fragment rules and
reports `unknown` outside them.

**Enum discriminants and equality.** Refine match paths with tag/discriminant
facts when the enum layout is concrete; model equality on user enums only
through the same concrete rules as runtime (no assumed injectivity beyond the
representation). Add negative tests where an encoder might wrongly prove.

**Call summaries and effects.** For top-level functions with recorded
contracts, compute bounded summaries (pre/post conditions plus observable
effects such as trap/print/allocation where relevant) from typed HIR. A caller
may use a callee summary as an assumption only with explicit provenance:

- prefer summaries that are themselves `proved` in the current compilation
  unit or an imported interface;
- reject/avoid cyclic summary dependencies by falling back to a conservative
  unknown/havoc model;
- never treat an unproved callee `ensures` as a fact merely because it was
  declared; if a declared-type/trusted-boundary mode is ever wanted, it must
  be an explicit recorded decision and visibly distinguished in reports;
- summaries for unknown calls/effects fall back to havoc/unknown.

Cross-module summaries depend on Epic 5 interface artifacts; until then keep
summaries intra-module or whole-program as appropriate and document the
boundary.

**Loop invariants.** Do not prove loop bodies without explicit invariants.
When invariants exist, check base/entry and preservation/step obligations with
the bounded fragment; a missing or out-of-fragment invariant yields `unknown`,
never unchecked substitution. Preservation havocs locals mutated through
calls or operators with `mut ref` arguments as conservatively as direct
assignments (D172), so a stale pre-loop value cannot prove an invariant. Bounded unrolling must be explicit and budgeted
if ever added, and must not claim a general loop property.

**Budgets, caching, and soundness discipline.** Use deterministic step/node/
clause/cube budgets so a run yields the same verdict; hitting a cap is
`unknown` with a reason. Memoize summaries/clauses keyed by canonical HIR/
options digest only if correctness under changed metadata is tested; caching
is optional and cannot hide diagnostics. Every new fragment rule needs:

- positive proofs pinned in `tests/prove/`;
- negative/edge cases that must stay `unknown` or `failed` (soundness
  regressions);
- a fuzz/differential harness over small formulas or a recorded false-proved
  bug test whenever an unsound rule is fixed;
- confirmation that runtime contract checks remain in place unless explicitly
  stripped with D032 semantics.

### Rejected alternatives

- **Unbounded SMT/Omega dependency:** violates dependency and deterministic
  budget constraints; a bounded internal fragment is the prototype direction.
- **Assuming all callee `ensures`:** circular/unsound across modules and calls.
- **Proving from a non-`unknown` timeout/cap:** no verdict without a rule.
- **Loop proving without invariants:** unsound/unbounded; require invariants.
- **Changing strip rules while widening proof:** stripping stays an explicit
  separate mode with the same safety conditions.

### Staged slices and exit criteria

- **S1 — provenance + deterministic budgets/unknown causes (D139).** Internal
  rule/fragment attribution, cap reasons, stable repeat outputs. Exit: prove
  report snapshots unchanged unless intentionally decided; budget/repeat unit
  tests.
- **S2 — path/place/index and divisor precision (D140/D141 slices).**
  Symbolic index/length constraints, deeper places, nonzero divisor proofs
  with branch fallback. D140 adds exact constant-multiple variable-divisor
  identities and equality refinement into constants; D185/D186 generalize
  equality refinement to linear equalities using exact coefficient division
  and chained substitutions; D187 adds deterministic fresh-shape element
  reads keyed by list length variable and index with taint conservatism;
  D188 materializes nested fresh-shape list templates as fresh tainted caller
  identities so symbolic outer-index writes transfer their inner writes; D189
  materializes unmapped internal leaf values as fresh tainted caller symbols
  so exact assigned struct fields transfer while sibling facts stay unknown;
  D190 shares one synthetic caller symbol per internal leaf variable within a
  template so copied/expression-derived field equalities prove; D191 tracks
  possibly aliasing symbolic write keys when their stored values agree and
  keeps conflicting values/updates unknown; D192 pairs the template initial
  element with the caller's current element so untouched sibling fields/cells
  retain caller facts while whole-element replacements clear the metadata;
  D193 propagates paired initial-element metadata for newly written keys so
  pairing survives chained wrapper summaries; D194 composes constant-index and
  symbolic-index writes (and reads/summary transfers) when every possibly
  aliasing entry stores the same value while keeping conflicting values and
  untracked constant reads unknown; D195 proves linear constant/symbolic
  write keys disjoint when equality is infeasible under the current proof
  context (requires, path, statement bounds); D196 validates and transfers
  path-disjoint summary templates under instantiated callee requires and
  caller bounds; D197 also conjoins caller `requires` and statement path
  context into statement-call summary compatibility; D198 propagates that
  caller context through recursive expression and operator call evaluation;
  D199 adds sign and magnitude bounds for variable `/`/`%` divisors when the
  context proves positive or negative divisor/dividend signs; D200 adds
  context-proven sign and lower-bound facts for nonlinear multiplication;
  D222 canonicalizes scaled primitive linear factors into one shared monomial
  symbol so commutative, associative, scaled, and negated nonlinear products
  prove while unknown-sign products stay tainted; D201 returns exact quotient
  `0`/remainder `x` when the context proves
  divisor sign and `|x| < |d|`; D202 bounds remainders from dividend sign and
  `|r| <= |x|` when the context proves a nonzero divisor without its sign;
  D203 returns exact `0` for `/`/`%` on context-zero dividends with proven
  nonzero divisors regardless of divisor sign; D223 links variable-divisor
  quotient and remainder symbols with the exact truncating identity
  `q * d + r == x` when divisor and dividend signs are proven, using the D222
  canonical monomial product; D224 extends the exact relation and conditional
  quotient bounds to unknown-sign dividends when the divisor sign is proven,
  keeping the product tainted conservatively; D225 adds conditional remainder
  sign/magnitude bounds for unknown-sign dividends when the divisor sign is
  proven; D244 adds quotient magnitude bounds `|q| <= |x|` (conditional on the
  dividend sign when unknown) for context-proven nonzero divisors with unknown
  sign; D246 shares quotient/remainder symbols with the exact truncating
  identity and conditional dividend/divisor-sign remainder bounds while
  keeping the unknown-sign product tainted so dependent counterexamples stay
  unknown; D247 refreshes deferred plain-local nested place-chain index steps
  from the post-evaluation environment after later index expression side
  effects, so a later index expression mutating an earlier plain-local index
  targets the refreshed place instead of staying out of fragment; D248
  represents shape-changing nested literal-list symbolic writes with ragged
  union slots sharing conditional old/new length and leaf equalities; D249
  binds modeled tuple-destructuring targets while leaving unmodeled bindings
  out of the environment so unrelated facts still prove; D250 models
  field/list-element operator compound place targets through forward/reverse
  in-place/binary method summaries with one-time place writeback and routes
  literal-backed symbolic place reads through exact literal selection; D251
  leaves a side-effect-free out-of-fragment parallel-assignment RHS target
  unmodeled while keeping modeled sibling targets and facts, invalidating the
  statement only for failed RHS expressions that may mutate locals; D252
  models `Vector[T, N]` length as the constant lane count while evaluating the
  argument for side effects; D253 models vector literal elements and constant
  in-bounds lane reads with side-effect-aware evaluation and receiver refresh;
  D254 models literal vector reverse/with_lane/reductions/lane-wise min-max/
  masks/select with symbolic integer sums and constant reductions; D255
  models lane-wise vector arithmetic/comparisons/boolean operators and
  formula-combining `all`/`any`; D256 selects symbolic lane indices on literal
  vectors through exact conditional literal selection with non-trapping bounds;
  D257 updates literal vector lanes through constant lane place writes; D258
  builds branch-case result values as a compatible literal union so literal
  list/aggregate conditional return facts transfer; D226
  selects scalar `Int`/`Bool` literal-list elements for symbolic
  indices through conditional equality equations and non-trapping bounds, and
  D227 extends exact recursive conditional selection to tuple/struct elements
  built from those scalars, and D228 extends it to known-variant enum/Option/
  Result elements with conditional discriminant and cached payload facts,
  D229 extends exact selection to string elements with known literal content or
  structural origin (exact shared content for homogeneous literals; conditional
  length equality and string-origin equality implications for mixed or
  parameter-backed strings), D230 extends exact selection recursively to
  literal-backed nested lists whose list/struct/enum payload shapes are
  mutually compatible (fresh fixed-slot list results with conditional element
  equations for constant and symbolic inner indices), while conflicting
  literal-list shapes, out-of-bounds ragged writes, nested-list enum writes,
  larger literals, and opaque cross-literal string content stay out of
  fragment; D241 extends nested literal selection to nested enum elements
  through conditional discriminant and cached payload transfer, D242 allows
  ragged nested-list lengths through widest-alternative union results with
  conditional length and slot equations, D243 relates discriminants for opaque
  enums with no cached payload entries while leaving later payload access
  arbitrary/unknown, and D231 models direct
  symbolic-index writes into literal-backed lists by rebuilding every fixed
  slot as a fresh symbol with conditional
  `index == k => slot' == value` / `index != k => slot' == old slot` facts after
  validating value/slot shape compatibility, D232 extends those symbolic-index
  writes to nested literal-list paths by updating a clone of every slot along
  the nested path and conditionally selecting the updated slot, covering
  constant/symbolic inner indices, struct-field list paths, and repeated writes
  at constant inner indices; D248 extends those writes to shape-changing
  replacements by validating ragged-compatible old/updated shapes and building
  changed slots with ragged union symbols shared by conditional old/new
  length and leaf equalities, so longer, shorter, outer, and struct-field
  shape changes model exactly while out-of-bounds write targets stay out of
  fragment; D245 normalizes DNF cubes and prunes stronger cubes subsumed by
  weaker ones so repeated conditional facts from chained nested symbolic-index
  writes stay within the deterministic cube cap, enabling repeated two-level
  writes, depth-3 writes, and context-disjoint inner write keys while
  conflicting overwrites and possible aliases remain genuine failed
  counterexamples; D208
  models structural tuples
  (parameters, literals, fields, nested shapes, destructuring bindings, and
  tuple matches) through the shared symbolic field/path machinery while
  out-of-fragment elements stay unknown, extended by D249 so partial
  destructuring binds modeled targets and leaves only unmodeled targets
  absent;
  D141 adds bounded
  symbolic list-index reads with non-trapping bounds, alias keys, and
  tainted-counterexample fallback; D142 adds exact symbolic list-element
  writes for pristine/same-key cases with alias-havoc fallback; D173 tracks
  multiple symbolic keys when each new key differs from every existing key by
  a nonzero constant, and D191 allows possibly aliasing keys when stored
  values agree, keeping conflicting keys unknown; D226 models symbolic-index
  reads on small literal-backed lists exactly through conditional element and
  leaf-field equalities for scalar, string, tuple/struct, and known-variant
  enum shapes and recursively uniform or ragged nested literal-list shapes
  including nested enum elements and payload-free opaque variants (D241/D242/
  D243), while conflicting list shapes, out-of-bounds ragged writes,
  nested-list enum writes, larger lists, and opaque cross-literal string
  content stay out of fragment
  (D226/D227/D228/D229/D230/D241/D242/D243), and D231 models direct symbolic-index writes into
  literal-backed lists through conditional old/new slot equations, so constant
  and symbolic reads observe updated values and multiple writes compose under
  context disjointness; D232 extends that to nested literal-list paths by
  updating each conditional slot clone through the nested write path, D248
  adds shape-changing nested replacements through ragged union slots, and
  DNF-budget-exhausted repeated nested writes stay unknown.
  D233 extends pure return-expression summaries to branching explicit returns
  when every return state is modeled and each path condition and return
  template is strictly parameter-derived, adding `condition_i => result ==
  value_i` facts at call sites (covering prelude `min`/`max`/`abs`); branching
  returns with opaque/non-marshallable conditions or internal/tainted values
  keep the tainted arbitrary fallback. D234 extends summarized `mut ref`
  effects to branching final values when every terminal state is modeled and
  each path condition and final template is strictly parameter-derived,
  transferring conditional final-value facts (including struct fields and
  literal list/string replacements), while opaque conditions, tainted/internal
  templates, and unsupported final shapes keep the D168 tainted-havoc fallback.
  D235 maps branch-summary path conditions through the same parameter/struct-
  field/literal-list path substitutions as their templates for D233/D234
  cases, while unmapped or opaque condition variables still reject the case.
  D236 additionally maps enum/Option/Result discriminants in branch-summary
  conditions to caller discriminants or known variant constants and records
  the exhaustive disjunction of case conditions at call sites, covering
  match-arm helpers and conditional `mut ref` updates over enum/Option/Result
  values while opaque non-marshallable conditions still reject the case.
  D237 carries interned opaque string-content equality predicates from
  branch-summary conditions and rebuilds them against caller string origins
  (including concatenation origins), proving string-equality branches for
  literal callers, matching caller-path/`requires` predicates, and balanced
  `mut ref` branches, while unconstrained content mismatches stay `unknown`.
  D238 maps opaque string-content condition predicate origins through the
  same struct-field and list-element path substitutions as their templates,
  proving string-field and list-element branch helpers for `requires`-guarded
  and literal callers while unmapped origins stay `unknown`.
  D239 maps enum payload symbols from direct enum-parameter matches through
  caller literal payloads or the deterministic caller payload cache in both
  return/effect templates and conditions, so payload-extracting helpers and
  payload-guarded effects prove for known and opaque enum arguments while
  unsupported nested enum expressions stay `unknown`; it also keeps exported
  summary conditions on an unrefined path so equality branch guards cannot be
  simplified away. D240 extends payload mapping through already-mapped enum
  symbols for struct fields, literal list elements, and tuple elements,
  keeping symbolic-index list matches `unknown`. D244 adds unknown-sign
  nonzero divisor quotient magnitude bounds. D246 adds the shared
  quotient/remainder identity and conditional remainder bounds for
  context-proven nonzero unknown-sign divisors while keeping the
  unknown-sign product tainted. D242 adds ragged nested
  literal-list symbolic-index reads through widest-alternative union results
  with conditional length and slot equations while conflicting shapes and
  out-of-bounds ragged writes stay `unknown`; D248 extends conditional
  union slots to shape-changing nested literal-list symbolic writes. D243
  allows opaque-enum
  conditional equality without cached payload entries so discriminant facts
  still transfer while payload access stays conservative, enabling
  payload-free nested selections and strengthening D233/D234 summary case
  instantiation over opaque enum fields. D245 adds DNF cube normalization and
  subsumption pruning for repeated conditional nested symbolic-index writes,
  keeping the cube cap a measure of distinct minimal disjuncts while
  unsupported shapes stay unknown. D248 models shape-changing nested
  literal-list symbolic writes with ragged union slots. D247 refreshes
  deferred plain-local nested place-chain index steps from the
  post-evaluation environment, matching lowering when a later index
  expression mutates an earlier plain-local index.
  Remaining
  deeper-place/write precision stays open. Exit: new positive/negative prove
  fixtures, interpreter/native trap parity, no regressions in existing
  verdicts.
- **S3 — enum/discriminant/equality refinement.** Conservative tag modeling and
  equality implications with negatives. D145 reuses deterministic arbitrary
  payload symbols for repeated matches on the same unknown-variant enum value
  (keyed by discriminant, variant, and field index), covering repeated/nested/
  copy/clone/list-element matches while unsupported payload types stay
  `unknown`; broader enum equality/discriminant refinement remains open. Exit:
  prove fixtures plus differential runtime cases; unknown cases stay unknown.
- **S4 — modular call summaries and loop invariants (D143 first slice).**
  Intra-module first, then interface-backed summaries once Epic 5 interfaces
  exist; explicit provenance/cycle handling. D143 adds a monotone summary
  fixpoint for value-parameter functions with proved `ensures`, mapped
  argument/result assumptions, tainted counterexamples, and conservative
  unknown fallbacks for missing/ref/recursive summaries; D144 extends summary
  eligibility to immutable `ref` and return-`None` functions and models
  summary-backed call statements while preserving caller state and skipping
  result-dependent clauses; D146 summarizes `requires`/`ensures` functions
  even without proved `ensures` and assumes callee `requires` at call sites on
  non-trapping paths; D147 extends summary coverage to clause-free
  value/immutable-`ref` functions with modeled or `None` returns, keeping
  call results arbitrary/tainted and statement state preservation; D148 adds
  `mut ref` summaries that preserve unchanged parameters and transfer
  straight-line scalar `Int`/`Bool` effects into caller locals for statement
  calls, while mutating expression calls and branching/unknown effects stay
  unknown unless captured as D234 parameter-derived branch cases; D149
  extends scalar effect writeback to direct assignment and
  return calls while nested mutating expressions stay unknown; D150 extends
  templates to struct/enum values with modeled scalar-field effects paired
  against caller argument fields; D151 adds static string/list literal
  templates while mutated parameter-backed containers stay unknown; D152
  threads a mutable symbolic environment through expression evaluation so
  nested, condition, and argument mutating calls write back consistently with
  tainted-result conservatism; D153 adds parameter-backed list constant-index
  element write effects with length-variable substitution and caller
  list-write/items composition; D154 adds a single exact symbolic-index list
  write onto pristine parameter-backed caller lists with same-key symbolic
  updates, keeping constant-plus-symbolic composition, literal symbolic
  callers, conflicting keys, and initial-element-dependent writes from
  unmapped bases unknown;
  D155 adds parameter-backed string length/origin effect templates for
  `mut ref Str` parameters and struct string fields, including literal and
  string-parameter concatenation, keeping fresh-result strings, branching
  effects, and unmapped origins unknown; D156 threads string-origin
  substitution into list element/list-literal resets and known enum payload
  templates for parameter-backed strings; D157 adds changed-length list value
  replacements from list parameters or substituted list values with preserved
  length/element identity and modeled writes; D158 substitutes derived nested
  list/field path symbols against caller list parameter paths for nested
  element write effects and same-list element reads, keeping literal-backed
  nested callers unknown; D159 maps path-tagged string origin atoms through the
  same substitution for nested string element/field copies; D160 gives struct
  parameters deterministic disjoint field paths so struct-field list elements
  read/write locally and through summaries; D161 derives path/origin
  substitutions rooted at mapped struct-field list bases for same-field
  element copies, nested field copies, and string-element copies; D162
  resolves summary-template path leaves, container identities, and Bool/Str/Int
  path symbols through caller literal lists/structs (including nested literal
  lists and string/Bool/struct elements), preserving unchanged literal
  elements while keeping literal symbolic-index writes and out-of-range
  literal element paths unknown; D163 resolves value-parameter struct fields,
  nested fields, and modeled list fields/elements against symbolic or literal
  caller argument structs while keeping enum value parameters unknown; D164
  resolves literal value-list parameter elements/fields and container copies
  through modeled literal items (struct/string/nested-list elements) while
  keeping out-of-range literal value-list indices unknown; D165 converts a
  single symbolic-index write whose instantiated index is a constant
  non-negative value into an ordinary constant write on literal or
  parameter-backed list targets, keeping non-constant literal symbolic writes,
  out-of-range constants, and negative constants unknown; D166 copies enum
  values from enum parameters, struct fields, and literal/symbolic list
  elements into caller enum positions while preserving caller discriminant
  and payload identity, keeping enum-dependent branching effects unknown;
  D234 later captures non-enum parameter-derived branching final values as
  conditional effect cases; D236 later captures parameter-derived
  enum/Option/Result discriminant branch cases with exhaustive case
  disjunctions; D167 captures uniform explicit return expressions as exact call-result
  templates (constructors, identities, nested calls, literal/list aliases),
  keeping branching/fallthrough/unmodeled returns as tainted arbitrary results;
  D168 conservatively havocs caller arguments with tainted fresh values when a
  summarized `mut ref` effect is unknown or uninstantiable, skipping post-call
  `ensures` assumptions while proving tautologies and unaffected-local facts;
  D169 gives havocked lists deterministic path bases so constant-index
  element reads/writes survive loop and call havoc, with tainted element reads
  and argument-derived summary taint preserving the unknown boundary; D170
  evaluates ordinary reverse operator calls through summaries with
  left-before-receiver evaluation order and receiver-first parameters; D171
  models short-circuit forward/reverse boolean operator calls, returning
  decisive constant operands without the method call and summarizing
  contract-free, `mut ref`-free operator methods while rejecting contract or
  effectful methods conservatively; D172 expands loop-preservation havoc to
  locals mutated by calls/operators with `mut ref` arguments in conditions,
  invariants, and bodies, preventing stale pre-loop values from proving
  invariants; D173 tracks multiple symbolic list write keys by nonzero
  constant offsets; D174 evaluates local compound-assignment RHS before
  reading the old target; D175 skips decisive constant short-circuit right
  operands and keeps symbolic-left mutating right operands out of fragment;
  D176 refreshes plain copy-local operands whose lowering read is deferred
  after later sibling expressions may mutate them; D177 invalidates proof
  state when a failed struct/enum literal field expression may have skipped
  `mut ref` mutations; D178 tracks sequential contract-clause mutations,
  compares `mut ref` effects against pre-call values, and rejects/poisons
  failed mutating clauses in function analysis and summaries; D179 models
  list literals with user-call items, deferred plain copy-local item refresh,
  and failed-mutating-item gating while keeping vector literals out of
  fragment; D180 evaluates discarded non-function expression statements for
  modeled side effects with failed-mutation gating; D181 reads nested
  mutating-index place chains from the post-index environment with deferred
  index-mutation rejection; D182 records exact constant-index writes and
  read-back on freshly modeled nested lists while keeping unwritten indices,
  other symbolic keys, deeper uncached paths, and parameter-backed guards
  unknown; D183 synthesizes tainted fresh-shape intermediate elements so
  deeper constant-index writes and field/list updates stay exact; D184
  transfers multiple symbolic-index summary writes onto pristine
  parameter-backed caller lists with disjoint/constant key rules and literal
  callers with distinct constant keys, rejecting duplicates, aliases, and
  mixed keys; D188 materializes nested fresh-shape list templates in
  symbolic summary writes as fresh tainted caller identities, preserving
  exact inner constant writes across outer symbolic keys; D189 materializes
  unmapped internal leaf values in nested templates as fresh tainted caller
  symbols, preserving exact assigned struct fields while sibling and
  copy-valued field facts stay unknown; D190 shares synthetic caller symbols
  for repeated internal leaf variables in one template, proving copied and
  expression-derived field equalities while cross-element copies stay unknown;
  D191 tracks compatible aliasable symbolic writes with equal values while
  conflicting alias writes/updates stay unknown; D192 pairs template initial
  elements with caller elements for in-place nested updates, preserving
  untouched sibling fields/cells while whole-element replacements stay
  conservative; D193 propagates paired initial-element metadata for newly
  written keys so sibling facts survive chained wrapper summaries while
  replacement chains stay conservative; D194 composes compatible constant and
  symbolic writes/reads and mixed summary transfers while conflicting values
  and untracked constant reads stay unknown; D195 uses current proof context
  to prove differing constant/symbolic write keys disjoint under constraints
  such as `i >= 1` or `i < j` while aliasing-equal contexts stay unknown;
  D196 threads callee-requires and caller-bound context through summary
  template validation and effect transfer so path-disjoint differing writes
  cross `mut ref` summary boundaries while satisfiable-alias effects stay
  unknown; D197 passes caller `requires`/path context into statement-call
  summary preparation so disjoint caller writes compose with summarized
  `mut ref` effects while unconstrained aliases stay unknown; D198 propagates
  that context through expression and operator summary calls while unconstrained
  aliases stay unknown; D199 adds solver-proven sign/magnitude bounds for
  variable divisors while unknown-sign divisions remain unknown; D200 adds
  solver-proven sign/lower bounds for nonlinear multiplication while unknown
  operand signs stay unknown, and D222 adds canonical primitive-factor
  monomial identity for commutative, associative, scaled, and negated
  products while keeping unknown-sign products tainted; D201 adds exact
  small-dividend quotient/
  remainder identities when `|x| < |d|` is context-proven; D202 adds
  dividend-sign remainder bounds for context-proven nonzero divisors with
  unknown sign while unknown nonzero evidence stays unknown; D203 adds exact
  zero quotient/remainder for context-zero dividends with proven nonzero
  divisors regardless of divisor sign; D223 links quotient and remainder
  symbols for proven-sign variable divisors by the exact truncating identity
  `q * d + r == x` through the D222 canonical monomial product, while
  unknown-sign divisors keep the D199/D202 bounds or out-of-fragment
  behavior; D224 extends the shared relation and conditional quotient bounds
  to unknown-sign dividends when the divisor sign is proven, with the product
  kept conservatively tainted; D225 adds conditional remainder sign and
  magnitude bounds (`x >= 0 => 0 <= r <= x`, `x <= 0 => x <= r <= 0`) for
  unknown-sign dividends with a proven divisor sign; D244 adds quotient
  magnitude bounds for context-proven nonzero divisors with unknown sign;
  D246 shares quotient/remainder symbols with the exact truncating identity
  and conditional dividend/divisor-sign remainder bounds for context-proven
  nonzero unknown-sign divisors while keeping the unknown-sign product
  tainted so dependent counterexamples stay unknown. D247 refreshes every
  deferred plain-local nested place-chain index step from the post-evaluation
  environment, matching lowering's final-address evaluation after later index
  expressions may mutate earlier plain-local indices. D248 uses ragged union
  slots for shape-changing nested literal-list symbolic writes while keeping
  out-of-bounds ragged write targets conservative. D249 binds modeled tuple
  destructuring targets while leaving unmodeled bindings conservative. D250
  models place-target operator compound calls through method summaries with
  place writeback and extends literal symbolic place reads to exact selection.
  D251 keeps modeled sibling targets of parallel assignment when a
  side-effect-free RHS leaves the fragment, while failed mutating RHS
  expressions still invalidate all targets. D252 models vector length as the
  compile-time lane count while preserving argument side-effect rules. D253
  retains literal vector lanes for constant in-bounds lane reads while leaving
  dynamic/out-of-bounds lanes and parameter-backed vectors unknown. D254
  models immutable vector literal operations (reverse, with_lane, reductions,
  lane-wise min/max, masks, select) while keeping symbolic min/max and
  parameter-backed vectors unknown. D255 models lane-wise vector unary/binary
  operators and comparisons on literal lanes, with `all`/`any` combining lane
  boolean formulas. D256 uses exact conditional literal selection for
  symbolic lane indices on literal vectors under non-trapping bounds. D257
  models constant lane place writes on literal vectors while keeping symbolic
  lane writes and parameter-backed vectors conservative. D258 extends
  branching return cases to aggregate literal results through compatible result
  unions and conditional slot equalities.
  Loop-invariant and
  interface-backed/effectful summaries remain open. Exit: summary assumption fixtures,
  cyclic/unknown fallbacks, invariant base/step fixtures, docs updated,
  stripping tests confirm only proved checks can be removed.
- **S5 — cross-module strings/effects/other recorded gaps (each decision).**
  Only with interface integration and budget tests.

### Open questions requiring a decision

- Whether internal provenance is ever surfaced in the user report or only
  used for diagnostics/tests.
- Exact summary format for interfaces and how contract clauses with source
  spans are compared across modules.
- Which arithmetic theory extensions remain bounded without becoming an SMT
  substitute.
- Whether trusted/declared assumptions are ever allowed and how they appear in
  reports.

## 10. Cross-epic sequencing and measurement gates

`docs/plan.md` owns scheduling, but the directions have real dependencies that
future decisions must respect:

| Dependency | Why it matters |
| --- | --- |
| Shared type/ownership/substitution helpers before generic ADTs, closures, or concurrency type forms | Prevents scattered matches and divergent copy/drop/shareability rules |
| Generic ADTs + concrete monomorphization before traits and generic interfaces | Trait resolution and cross-module instances need canonical nominal type identity |
| Module interface fingerprints before cross-module proof summaries, expanded object caching, or cross-module generic instantiation | Interfaces are the semantic invalidation and privacy boundary |
| Second-class closures/capture rules before worker closures or richer structured regions | Capture/borrow/shareability checks reuse closure and ownership analysis |
| Typed IR atomics/target profile before any thread-runtime primitive beyond existing `parallel_map` | Keeps codegen typed and cache keys correct |
| Pure meta evaluator/hygiene/budgets before Level 3/4 syntax or expression splicing | Prevents untrusted/unbounded compilation and preserves inspectability |
| CFG analysis view before new dataflow-dependent checks if structured traversal becomes unwieldy | Provide analysis precision without an early MIR rewrite |
| Plan/legality recipes and target-profile metadata before Direction A device planning or offload manifest | Cost/lowering discipline and cache keys must exist before a separate device pipeline can be honest |
| Deterministic CFG/analysis tables and batch measurements before Direction B kernel work; dependency decision before any GPU-executing toolchain | Flat-table representation and measured end-to-end gain justify any GPU kernel; overhead dominates small compiles |
| Residency boundary spec, determinism/replay, and content-addressed caching before Direction C; separate platform/invariant decisions | Residency is far-horizon research and must not disturb the canonical CPU pipeline or self-hosting ladder |

### Measurement and acceptance discipline

- Record development-loop timings with the existing baseline harness when a
  compiler-stage change could affect the loop; append dated results to
  `docs/benchmarks.md`. No budgets are enforced without measured baselines.
- For meta levels, record token/correctness/repair measurements before broader
  surface claims.
- For concurrency/acceleration, record target/Clang matrix results and
  interpreter/native parity; never state speedups from unmeasured runs.
- Every slice updates `docs/design.md` for authorized semantics,
  `docs/decisions.md` for rationale/verification, `docs/handover.md` for
  current state/pitfalls, and `docs/plan.md` for milestone outcome; this
  document is updated when a proposed direction changes.
- `octo-dev audit`, `counts --check`, `refresh --check`, `cargo fmt --all --
  --check`, and the Clang 19/20/23 workspace matrix are the exit gate for
  implementation slices.

### Traceability summary

| Epic | Primary anchors | First decision should settle |
| --- | --- | --- |
| Generic ADTs/traits | `ast.rs`, `resolve.rs`, `hir.rs`, `mono.rs`, `borrow.rs`, `abi.rs` | Generic declaration syntax, identity/mangling, recursion limit, inference |
| Higher meta | `resolve.rs`, new meta module, `crates/devtool` | Reflection schema, derive sealing, evaluator purity/budgets/hygiene |
| Concurrency/accel | `hir.rs`, `borrow.rs`, `mir.rs`, `llvm_ir/ir.rs`, `target.rs`, runtime | Structured region semantics, shareability/capture rules, atomics subset |
| GPU directions A/B/C | `docs/research-notes.md`, `mir.rs`, `cfg.rs`, `target.rs`, `llvm_ir/ir.rs` | Device-model note (A), single-pass SoA measurement report (B), residency boundary spec (C); each own decision |
| Module interfaces | `hir.rs`, `driver.rs`, `rust_crate.rs`, cache/interface module | Interface content, fingerprints, cache invalidation and linkage |
| Closures/patterns/CFG | `parser.rs`, `ast.rs`, `hir.rs`, `borrow.rs`, `lower.rs`, `mir.rs`, `interp.rs` | Tuple/pattern syntax, capture modes, custom-index protocol, CFG view scope |
| Proof-lite | `prove.rs`, `hir.rs`, contracts in resolver/lower | Fragment/budget provenance, summary assumptions, invariant obligations |
