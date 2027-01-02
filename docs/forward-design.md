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
| Backend-ownership patterns (`docs/research-notes.md`: Zig `Air`/per-target codegen, GHC NCG plus optional LLVM backend, Rust `rustc_codegen_ssa` boundary, Blood textual-IR emitter, Ahsare proof check stripping) | Self-hosted per-target backends with explicit `Legalize`/`Liveness`/`Verify` passes; native codegen as default with LLVM optional; backend-agnostic codegen contract with multiple backends for differential comparison; symbolic proof facts strip runtime checks | Grow an Octo-owned native backend from the typed-MIR boundary via the S0–S7 ladder (see §11); keep LLVM as default and later optional backend; differential three-way oracle; proof-lite-guided optimizer later | Do not import Cranelift/JIT/LLVM C API/MLIR or third-party backend deps; no dual semantics; no copied sibling code; no replacement claim before measured parity |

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
them into "GPU support" (gate status recorded in D261):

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
| S1 backend contract and invariant decision before any owned-backend MIR/selection code; S0 boundary rules and differential corpus convention before prototype promotion | One backend contract prevents dual semantics and keeps ABI/trap/drop/order invariants comparable across interpreter, LLVM, and owned backend |
| Vectorization legality analysis and plan-recipe discipline before owned-backend optimizer passes or Direction A device planning | Cost/lowering discipline and measured thresholds must exist before optimization or separate device pipelines |
| Machine-IR verifier and per-stage coverage matrix before the first x86-64 slice; recorded timings before any default-backend flip | Rejected constructs must fail with diagnostics, never silent wrong code, and replacement needs measured parity |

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
| Owned native backend (S0–S7) | `mir.rs`, `abi.rs`, `target.rs`, `cfg.rs`, `trap.rs`, `driver.rs`, `llvm_ir/ir.rs`, runtime | Backend contract + invariant amendment (S1), promotion of machine IR from scratch (S2), first x86-64 slice (S3), default flip (S6) |
| Vectorization legality/planning (V1–V3) | `mir.rs`, `cfg.rs`, `prove.rs`, `target.rs`, `llvm_ir/ir.rs`, `octo-dev` | Diagnostic schema and legality predicates (V1), plan-recipe representation (V2), predication/EVL gate (V3) |
| Module interfaces | `hir.rs`, `driver.rs`, `rust_crate.rs`, cache/interface module | Interface content, fingerprints, cache invalidation and linkage |
| Closures/patterns/CFG | `parser.rs`, `ast.rs`, `hir.rs`, `borrow.rs`, `lower.rs`, `mir.rs`, `interp.rs` | Tuple/pattern syntax, capture modes, custom-index protocol, CFG view scope |
| Proof-lite | `prove.rs`, `hir.rs`, contracts in resolver/lower | Fragment/budget provenance, summary assumptions, invariant obligations |

## 11. Epic — Owned native backend and LLVM replacement (S0–S7)

Current state: the one textual LLVM backend driven by external Clang is the
only canonical native/wasm backend (D107/D108); the standalone owned
x86-64 scalar prototype (`x86_64.rs`) and S4 export-signature model remain
opt-in/unwired inspection slices (D275, D277). MIR is typed and backend-neutral
(D037, D038, D042, D043, D048, D049, D050, D053, D079, D128, D137, D138,
D204, D206, D207, D211, D212, D213, D214, D217, D250); `abi.rs` is the single
ABI classifier; `target.rs` and `llvm_version.rs` centralize target/profile
and toolchain gates; `cfg.rs` provides analysis-only CFG, liveness, dominance,
and move/drop-state views (D130, D209, D210, D214). The long-horizon goal is
an Octo-owned native backend that eventually replaces LLVM for native targets,
with the compiler itself eventually written in Octo and compiled by that
backend. Nothing in this epic authorizes implementation, syntax, IR, ABI,
CLI, or dependencies without a recorded decision; LLVM remains the default
native backend until the S6 decision gate. D259 records the accepted S1
backend contract and opt-in policy decisions; S2–S7 implementation slices
still require their own decisions and measured evidence.

This epic is research input from `docs/research-notes.md` ("Self-grown
backend" and "Three GPU directions" sections). GPU-targeting (Direction A)
is a separate device pipeline arriving later beside this backend and sharing
its contract; GPU-executing and GPU-resident compiler work (Directions B/C)
lives outside this epic.

### Goals

- Grow an Octo-owned native backend from the existing typed-MIR boundary,
  transferring ownership from LLVM in stages rather than rewriting the
  front end or pipeline.
- Preserve every observable invariant identically across interpreter, the
  LLVM path, and the owned backend: trap sites/kinds, drop order, evaluation
  order, place writeback, ABI, symbols, runtime call surfaces, and
  deterministic diagnostics.
- Keep LLVM working as the default during the transition and as an optional
  maintained backend/comparison path afterward; one default backend at a
  time, no dual semantics.
- Build a differential evidence discipline (interpreter vs LLVM vs owned
  backend) and a measurement table before any parity or replacement claim.
- Eventually self-host Octo compiler components through the owned backend
  after the surface language is stable enough for D113-gated meta-levels and
  the runtime has been ported.

### Non-goals

- Removing or breaking the textual LLVM backend, the wasm32 textual path
  (D029), the interpreter, the formatter, proof-lite, or the runtime archive
  during the ladder.
- A second interpreter or alternate semantics; backend-dependent language
  behavior; implicit fallback that changes observable behavior silently.
- Cranelift/JIT, LLVM C API bindings, MLIR adoption, or third-party backend
  dependencies without a recorded decision; runtime code generation; GPU
  lowering (Direction A track).
- Owning an assembler, linker, ELF writer, or debug-info pipeline in the
  early stages; toolchain reuse (external assembler/linker through the
  existing driver) comes before replacement.
- Copying code from sibling repositories; license checks before any direct
  reuse and architectural ideas only.
- Unimplemented CLI flags in `--help`, unmeasured performance claims, or
  replacing LLVM's optimizer before legality analysis, plan recipes, cost
  inputs, differential oracle, and target profiles exist.

### Proposed direction

**Backend contract (S1, the single source both backends implement).** The
owned backend consumes typed `mir::Program`/`mir::Function` and never
re-resolves names or types; monomorphization and borrow/owner lowering have
already produced concrete types, explicit drop/move statements, and canonical
trap descriptions (`trap::Trap`). `abi.rs` remains the only type-to-ABI
classifier; `target.rs` remains the only target/CPU/optimization-profile
owner; `llvm_version.rs` stays the LLVM-path-only feature gate. Add backend
identity to object/executable/interface cache keys (D110, D134, D135) before
a second backend can run, so cache entries never mix backends.

The contract fixes these observable rules for every backend:

- **Evaluation and mutation order:** RHS before target index expressions for
  assignment/compound/operator-place forms (D038, D039, D043, D137); swap
  places evaluated left then right once (D042); drops happen in MIR order
  with old affine values dropped before new stores (D038) and after new
  values are computed for compound stores (D039); call arguments evaluate
  left-to-right with value/owned/ref/place-ref argument modes (D137);
  short-circuit forward/reverse boolean operator rules (D084, D087, D138).
- **Traps:** every trap is a canonical `trap::Trap` site with its span-based
  kind (overflow, division, bounds with bracket span, explicit `trap`, etc.);
  trapping statements lower to explicit normal/trap edges in the backend's
  control-flow representation and must produce identical exit/trap
  observations.
- **ABI and symbols:** C ABI (D016–D024), pinned Rust ABI (D026–D028),
  export wrappers, `main`/tests entry rules, module symbol mangling and
  collision checks (D109, D110), `sret`/scalar/aggregate classification from
  `abi.rs`, and `%T.Str`/`%T.CStr` and list/option/result layouts as
  classified there; wasm32 keeps its current textual-LLVM/wasm-ld path
  (D029) untouched by this ladder.
- **Runtime call targets:** the embedded `no_std` runtime archive
  (`libocto_runtime.a`) and host archive contracts, allocation/printing
  synchronization, and the `parallel_map` runtime symbols
  (`@octo_parallel_map`, `@octo_parallel_map_ctx`, D115/D121) remain the
  linkage boundary.
- **Selection policy:** an opt-in backend selector is added only once a
  working slice exists and a decision approves its spelling; no selector is
  advertised in `--help` before it works. LLVM stays default until S6.

**Differential oracle and coverage convention (S0).** Every native fixture
class is treated as a future three-way comparison: interpreter, LLVM path,
owned backend. Compare exit status, stdout/stderr, trap kind and source
location where the oracle records them, ABI calls/returns for interop
fixtures, trace behavior where defined, and canonical textual dumps. Keep a
per-stage coverage matrix mapping MIR/type constructs to test directories
(`tests/run`, `tests/oracle`, `tests/prove`, `tests/ui`/snapshots, ABI/interop
fixtures); unsupported constructs on the owned backend fail with an explicit
diagnostic naming the construct, never silent wrong output. Negative tests
cover rejected constructs; seeded generators/fuzzing extend the corpus once
the slice is stable.

**Machine IR and verification (S2).** A per-function machine IR with basic
blocks, virtual registers, explicit checked operations and trap edges
(checked-first, with safe/wrap/saturating forms only if a decision adds
them), call/ABI placeholders, constant/string data, and a textual printer.
Verifier, liveness, and legalization passes are first-class; reuse the CFG
view, liveness, and move/drop-state notions (D130, D209, D210, D214) as
analysis inputs where types align. The IR and its printer are inspectable and
snapshot-tested; they are promoted from scratch only by decision.

**First target and toolchain reuse (S3).** One target first: x86-64 Linux
SysV, matching the pinned CI host in `docs/ci-matrix.md` (D035). Lower a
deliberately small MIR subset (Int/Bool scalars, checked arithmetic and trap
edges, branches/loops/calls/returns, struct/tuple layout, place assignment
and drop observable order, strings/collections via existing runtime ABI
calls) to textual assembly with naive register/stack allocation, assembled
and linked through the existing external toolchain driver/Clang path. The
owned backend replaces selection first; owning assembly/linking is a later
decision.

**Coverage, parity, and optimizer (S4–S5).** S4 extends to enums/match,
Option/Result, tuples/patterns, custom indexing/operators (D128), generics
after MIR monomorphization, module symbols/multi-module objects, traps/trace
parity, and `parallel_map` runtime calls, with caches keyed by backend
identity and interface fingerprints. S5 builds the Octo-owned
transformation layer under the §12 discipline: pure legality analysis, plan
recipes tying cost to lowering, transactional apply/revert with region-local
profitability, target heuristic tables, and proof-lite-guided check
elimination; each pass has isolated tests and a measured comparison against
the LLVM path recorded under the `docs/benchmarks.md` convention before it
is claimed.

**Hybrid composition policy (D276).** Four hybrid shapes are fixed: owned
read-only analysis feeding the unchanged LLVM path (authorized as
analysis-only), side-by-side interpreter/LLVM/owned differential execution
(authorized via `octo-dev differential`, never a shipped default), per-module
object linking with mixed backends (gated until ABI parity and backend-tagged
cache identity), and per-function mixing (gated until uniform calling
convention/trap/aggregate ABI and per-function selection). Explicit module
criteria must name every code-bearing module; partial criteria, unknown
modules, and mixed gated assignments are explicit diagnostics, and an
explicitly selected owned backend reports unsupported constructs rather than
falling back to LLVM. `OCTO_BACKEND` keeps `llvm` as the default and `owned`
as an explicit opt-in vocabulary; driver wiring remains gated.

**Default flip and self-hosting (S6–S7).** S6 is a decision that makes the
owned backend canonical for the chosen native target while LLVM remains an
optional maintained backend for remaining targets/comparison (GHC pattern)
and CI runs differential checks. S7 moves compiler components into Octo
(runtime first, then compiler passes using D113-gated meta-levels) with
stage0/stage1/stage2 differential artifacts once the surface language is
stable; the earlier self-hosting deferral stands until then.

**Patterns informing the ladder (see `docs/research-notes.md`).** Zig's
per-target codegen and explicit verify/legalize/liveness passes; GHC's own
native code generator as default with LLVM optional; Rust's
backend-agnostic codegen boundary and offload manifest-of-roots shape; Blood's
inspectable textual artifacts and single-binary workflow; Ahsare's honest
proved/FAILED/open check stripping and cross-engine differential testing;
Futhark's per-target pipelines and target heuristic tables; LLVM's VPlan
legality/plan/execute planning and Sandbox transactional pass discipline.

### Rejected alternatives

- **Fork LLVM or add a C++ pass/backend inside LLVM/MLIR:** adds a second
  toolchain and dependency policy; MLIR adoption stays rejected (D125
  conclusion) and LLVM types must not leak into MIR.
- **Drop LLVM first and rewrite all targets at once:** loses the default
  backend and differential oracle before replacements are proven.
- **Use Cranelift/GCC/libgccjit/LLVM C API or a JIT temporarily:** banned by
  the one-LLVM-backend, no-JIT, no-LLVM-binding rules (D107/D108) without a
  new recorded decision.
- **Generate C and call it an owned backend long-term:** hides ABI/trap/drop
  fidelity behind a C compiler's semantics and performance model; acceptable
  only as a throwaway prototype if a decision says so, never as the target
  design.
- **Own assember/linker/ELF/debug-info before selection/optimization:** large
  cost with little semantic value; reuse existing external tools first.
- **Second interpreter or backend-specific language semantics:** would make
  the oracle and contracts meaningless; one MIR and one contract only.
- **Backend-specific quick fixes in resolver/HIR:** keeps type/ABI/trap
  decisions where MIR already owns them; reject scattered `match` growth.

### Staged slices and exit criteria

- **S0 — Boundary freeze and evidence convention (no semantics).** Confirm
  backend seam rules (MIR input, `abi.rs`/`target.rs` ownership, textual
  snapshots), add backend identity to cache/interface keys, and define the
  three-way differential/coverage convention. Exit: documented rules, tests
  for key/cache isolation, no default snapshot changes.
- **S1 — Backend contract and invariant amendment (decision).** Record the
  decision allowing an opt-in owned backend while LLVM remains default,
  including this contract, non-goals, and selection policy. Exit: accepted
  decision in `docs/decisions.md`; docs updated in the same change.
- **S2 — Machine IR promotion (scratch prototype then decision).** Build the
  machine-IR model/printer/verifier and verify/legalize/liveness passes in
  scratch; promote with tests and snapshots only by decision. D262 promotes
  the standalone scalar prototype module (`machine_ir.rs`) with printer,
  verifier, and unit tests, still unwired from the pipeline; D266 extends it
  to `Str` and fixed-width vector types/ops with lane-bounds and
  checked-arithmetic trap rules and enforces that trapping instructions end
  fallible blocks; D268 adds tuple/struct/enum/list types and ops, exhaustive
  `match` terminators with arm bindings, and `place ref` call modes; D274
  closes the research-prototype scope at S2 and keeps concrete target
  lowering (S3) and full export/ABI signature attributes (S4) as gated
  implementation slices under this section, each with its own decision and
  differential measurements; D275 adds the C/Rust export-signature attribute
  model (including ownership mapping and reserved-name checks) to the
  standalone machine-IR module with tests; D281 adds explicit Option/Result
  types and completes the C-ABI scalar/string/list option and scalar/string
  result classification/ownership rules (`scalar-option`, `str-option`,
  `list-option`, `scalar-result`, `str-result`) with rejection tests; D282
  extends machine-IR `EnumLit`/`Match` verification and block-entry arm
  binding typing to Option (`Some`/`None`) and Result (`Ok`/`Err`) variant
  layouts with exhaustiveness and rejection tests. Exit: deterministic dumps,
  malformed-IR verifier tests, no changes to canonical pipeline outputs.
- **S3 — First x86-64 slice (decision).** Covered MIR subset lowering to
  textual assembly assembled/linked via the existing external toolchain;
  opt-in differential runs on the corpus; per-construct rejection
  diagnostics; record compile-time/run-time/size measurements. Exit:
  behavioral equivalence on the covered subset and ABI-compatible objects,
  coverage report, green default CI unchanged. D276 records the hybrid
  composition policy (read-only owned-analysis-then-LLVM, authorized
  side-by-side differential tooling, gated per-module/per-function mixing)
  and adds the `octo-dev differential` comparator; D277 implements the first
  owned x86-64 scalar subset (`x86_64.rs`, System V textual assembly via
  clang-19, checked arithmetic traps, stable rejection labels,
  `octo-dev x86-64`), measured against LLVM/interpreter with 1/59 `tests/run`
  coverage and explicit no-fallback diagnostics; D278 extends the same
  scalar slice with `ForRange`, local compound assignment, scalar drops,
  runtime `Check` traps, and string-literal `Print`, reaching 5/59 `tests/run`
  coverage with differential parity on extended and trapping fixtures; D283
  wires explicit `OCTO_BACKEND=owned` into native `build`/`run` with
  whole-program lowering, backend-tagged executable caching, explicit
  rejection/no-fallback diagnostics, and CLI parity/cache tests (initially
  library, wasm, Rust-crate, `--link`, and non-default profiles remained
  rejected under `owned`; D309 later enables library archives); D284 extends
  the owned emitter with canonical `Str` ownership
  values (`StrLit`/`MoveLocal`/`Clone`/`Drop`/`+=`), `Len`, `+`, `==`/`!=`,
  `Print`, and internal value-parameter/return calls through
  `octo_str_*`/`octo_free`/`octo_print`, adding a `parameter-mode` guard for
  `ref` parameters and differential/CLI tests; D285 adds Copy structs with
  1–3 `Int`/`Bool` fields plus `ref`/`mut ref` parameters and field
  reads/writes/compound assignment, reaching 8/59 `tests/run` coverage
  (`module_reexport`, `modules_public`, `operator_reverse`) with
  differential/CLI tests; D286 treats scalar `.clone()` on locals and
  supported struct fields as Copy reads, reaching 9/59 coverage
  (`reverse_inplace`); D287 adds affine structs with a single `Str` field
  (packed payload ≤3 qwords, owned move/drop/call transfer, Str field reads)
  reaching 12/59 coverage (`compound_reverse`,
  `reverse_boolean_ref_short_circuit`, `operator_compound_fallback`); D288
  adds fixed-width `Vector` values, lane places, vector operations,
  `print`/`len`, and vector-return calls via hidden sret, reaching 22/59
  coverage; D289 adds unit-variant enums with scalar tag values and
  exhaustive unit `match` lowering, reaching 27/59 coverage; D290 adds Copy
  payload enums with scalar `Int`/`Bool` fields, match bindings, multi-qword
  value transfer, ref reassignment, and affine `Str`-field compound
  assignment, reaching 30/59 coverage; D291 adds affine `Str`-field
  `.clone()` and `Str`-field assignment; D292 adds structural tuples,
  nested tuple field places, recursive `Str`-element clone/drop,
  destructuring, and tuple pattern/guard matches; D293 adds affine
  `Str`-payload enums, recursive enum clone/drop, and `Str` match bindings
  (with an enum-base layout correction); D294 adds owned `List[Int]`
  literals/locals, `len`, `ForList`, `parallel_map`/context calls, and owned
  drops; D295 adds `List[Int]` indexed reads and index place assignment with
  unsigned bounds checks and source-located traps; D296 adds owned
  `List[Int]` value parameters/call-argument transfer and scalar `.clone()`
  on indexed elements, and D297 adds variable-size struct frame-tail
  storage, `List[Int]` struct fields, and field-rooted list index reads,
  reaching 46/59 coverage; D298 adds built-in `Option`/`Result` enum
  lowering and scalar `List[Bool]`, reaching 47/59 coverage; D299 adds
  `ref`/`mut ref Str` parameters, reaching 48/59 coverage; D300 adds
  `ref`/`mut ref List[Int]` parameters and `Swap` places, reaching 49/59
  coverage; D301 adds nested struct fields with recursive layout, composite
  Copy/affine literal fields, nested field assignment/compound assignment,
  and recursive drops; D302 adds `List[Str]` literals/reads/writes/compound
  assignment/recursive drops (including ref/value parameters and struct
  fields) and compound index place assignment, reaching 52/59 coverage
  (`place_assign`, `compound_assign`, and `custom_index`); D303 adds owned
  `List[Int]`/`List[Str]` returns via hidden sret and nested non-affine enum
  payload fields such as `Option[Option[Int]]`, reaching 53/59 coverage
  (`generic_functions`); D304 adds frame-tail enum storage with tuple payload
  fields, affine tuple transfer/drop/clone, and tuple enum-pattern
  destructuring, reaching 54/59 coverage (`match_enum_tuple_pattern`);
  D305 adds non-affine struct list elements, hidden-sret wide struct returns,
  and recursive affine struct clones, reaching 55/59 coverage
  (`generic_adts`), and D306 adds wide struct scratch storage, by-reference
  `Str`/aggregate call arguments through `CallArg::PlaceRef`, struct-valued
  field/list-element place assignment with affine drops, and list/nested
  struct cloning, reaching 56/59 coverage (`place_compound`), and D307 adds
  vectors as non-affine struct/list aggregates with lane place chains,
  vector indexing/field reads, lane swap/compound/clone, and elementwise
  vector compound assignment, reaching 59/59 coverage (`vector_run`,
  `vector_index_run`, `vector_lane_assign_run`), and D308 adds the
  deterministic seeded three-way differential fuzz harness
  (`octo-dev differential-fuzz`). D309 adds owned x86-64 native `--library`
  archives with global `export "C"` wrappers for value `Int`/`Bool`/`Str`
  signatures (borrowed `Str` parameters, caller-owned/cloned `Str` returns,
  local octo internals, no `main` wrapper), explicit `export-abi`/`
  export-signature` rejection for Rust ABI and unsupported signatures, and a
  backend-tagged `lib-<digest>` archive cache. D310 adds owned x86-64 native
  `--link` builds and `extern "C"`/`extern "Rust"` calls for value
  `Int`/`Bool` parameters and borrowed `Str` parameters with `None`/`Int`/
  `Bool` returns (plus owned C `Str` returns), canonicalized link paths,
  shared-library rpaths, and runtime-ABI-only dynamic exports, with explicit
  `extern-abi`/`extern-signature` rejection for unsupported declarations.
  D311 expands owned x86-64 `export "C"` wrappers to scalar `List[Int]`/
  `List[Bool]` and scalar-payload `Option`/`Result` parameters/returns,
  converting `List[Bool]` between C byte elements and owned qwords with
  ownership transfer and normalizing scalar `Option`/`Result` tags and
  payloads; unsupported shapes remain explicit `export-signature`
  rejections. D312 adds owned x86-64 `extern "C"` calls for scalar
  `List[Int]`/`List[Bool]` and scalar-payload `Option`/`Result` parameters
  and returns with staged register preparation, `List[Bool]` byte/qword
  conversion and ownership transfer, scalar tag/payload normalization, and
  explicit `extern-signature` rejection for remaining unsupported shapes.
  D313 adds owned x86-64 C-ABI `List[Str]` export wrappers and extern calls
  in both parameter and return positions, converting between C `{ptr, len}`
  element arrays and owned 3-qword string elements, transferring owned string
  buffers, cloning borrowed literals, and freeing replaced buffers. D314 adds
  owned x86-64 C-ABI affine `Option[Str]`/`Result[Str, Str]` export wrappers
  and `extern "C"` calls using SysV stack-passed 24-byte `{tag, CStr}`
  aggregates, hidden `sret` returns with a five-GP argument limit, normalized
  `Some`/`Ok`/`None`/`Err` tags, and owned/borrowed string transfer or
  cloning. D315 adds owned internal `Option[List[...]]` enum payloads and
  owned C-ABI `Option[List[Int]]`/`Option[List[Bool]]`/`Option[List[Str]]`
  export wrappers and `extern "C"` calls with C-list/owned-list payload
  conversion and deep enum list clones. D316 adds owned internal nested
  scalar-list elements `List[List[...]]` down to `Int`/`Bool`/`Str` with
  two-qword inline list values, recursive deep clone/drop, chained indexing,
  nested literals, and list-valued place/field assignment; nested-list C ABI
  conversions (`List[List[...]]`/`Option[List[List[...]]]` exports/externs)
  and non-scalar nested chains remain explicit rejections. D317 adds owned
  C-ABI nested-list export wrappers and `extern "C"` calls for
  `List[List[...]]` scalar nests and `Option[List[List[...]]]`, with recursive
  depth-aware list conversions; `List[Option[...]]`, non-scalar nested chains,
  structs/enums/vectors/tuples, and other unsupported shapes remain explicit
  rejections. D318 adds owned `export "Rust"` wrappers for the pinned native
  Rust ABI profile (`Int`/`Bool`/borrowed `Str` parameters and `None`/`Int`/
  `Bool` returns, six GP slots), enables generated `--rust-crate` archives on
  the owned backend with the backend-tagged library cache, and keeps
  `extern "Rust"` limited to the same scalar/borrowed-`Str` profile. D319 adds
  owned internal list elements of Copy enum-shaped types (`Option`/`Result`/
  user enums whose payloads are Copy), storing inline `enum_info.qwords` rows
  with enum-derived strides and supporting literals, index reads, clone,
  index place writes, and value/ref list passing; D320 extends that to affine
  enum list elements (`List[Option[Str]]`, affine `Result`/user enums, and
  list/tuple payloads) with per-element variant-aware deep clone/drop, moved
  literals, indexed clone, and index place assignment; D321 widens C-ABI
  lists on both LLVM and owned to scalar-payload `Option`/`Result` elements
  (`List[Option[Int]]`, `List[Option[Bool]]`, scalar `List[Result[...]]`,
  recursive `List[List[Option[...]]]`/`Option[List[Option[...]]]`) with
  normalized 16-byte `%T.COption`/`%T.CResult` and internal enum rows; D322
  fixes affine match-scrutinee and borrow-view loop drop ownership on both
  LLVM and owned backends (scrutinee flags clear after field transfer to arm
  bindings; non-owning `Field`/`Index` view temps store flag false/0 and are
  never dropped on reuse), adding the `affine_match_loop_views` fixture; D323
  widens C-ABI lists on both LLVM and owned to immediate affine
  `Option[Str]`/`Result[Str, Str]` elements (`List[Option[Str]]`,
  `List[Result[Str, Str]]`) using 24-byte `%T.COptionStr`/`%T.CResultStr`
  rows, 32-byte owned internal enum rows, and affine string ownership
  transfer/cloning; D324 makes C-ABI `Option[List[...]]` compose with those
  affine enum list elements (`Option[List[Option[Str]]]`/
  `Option[List[Result[Str, Str]]]`); D325 extends nested list element chains
  to affine `Option[Str]`/`Result[Str, Str]` leaves
  (`List[List[Option[Str]]]`, `List[List[Result[Str, Str]]]`,
  `Option[List[List[Option[Str]]]]`); D326 allows `Option[List[...]]` as a
  C-ABI list element (`List[Option[List[Int]]]`, nested and affine-enum
  payload variants) using 24-byte `%T.COptionList` rows and recursive nested
  payload conversion; D327 adds direct C-ABI nested scalar options
  `Option[Option[Int]]`/`Option[Option[Bool]]` on LLVM, owned x86-64, and
  wasm32 with 24-byte `%T.COptionOption` values and normalized tags; D328
  adds direct nested scalar option C-ABI list rows and nested compositions
  on all three targets; D363 extends direct nested scalar options and rows to
  depth three (`Option[Option[Option[Int]]]`/`Option[Option[Option[Bool]]]`)
  with 32-byte `%T.COptionOptionOption` values on all three targets; D364
  extends direct nested scalar options and rows to depth four with 40-byte
  `%T.COptionOptionOptionOption` values on all three targets; D365 generalizes
  direct nested scalar options and rows to depths `2..=31` with dynamically
  named LLVM types, `depth+1` flattened wasm arguments, and dynamically sized
  owned frames/staging; D366 adds standalone
  `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values and
  `List[Option[Result[...]]]` rows as 32-byte `%T.COptionMixedResult`
  aggregates with outer-tag normalization, zeroed `None` payloads, and
  tag-branching string transfer/cloning on all three targets; D367 adds
  standalone `Option[Result[Str, Str]]` values and
  `List[Option[Result[Str, Str]]]` rows as 32-byte `%T.COptionStrResult`
  aggregates with outer-tag normalization, zeroed `None` payloads, and
  tag-branching string transfer/cloning on all three targets; D368 adds
  standalone `Option[Option[Str]]` values and
  `List[Option[Option[Str]]]` rows as 32-byte `%T.COptionOptionStr`
  aggregates with outer-tag normalization, zeroed `None` inner payloads, and
  tag-branching string transfer/cloning on all three targets; D369 adds
  standalone `Option[Option[Option[Str]]]` values and
  `List[Option[Option[Option[Str]]]]` rows as 40-byte
  `%T.COptionOptionOptionStr` aggregates with outer/mid-tag normalization,
  zeroed inner `None` payloads, and recursive string transfer/cloning on all
  three targets; D370 adds standalone
  `Option[Option[Option[Option[Str]]]]` values and
  `List[Option[Option[Option[Option[Str]]]]]` rows as 48-byte
  `%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag
  normalization, zeroed deeper `None` payloads, and recursive string
  transfer/cloning on all three targets; D371 generalizes direct nested
  affine `Str` options and list rows to depths `2..=31` with dynamically
  emitted `%T.COption...Str` chains, `8*(depth+2)`-byte C values/rows, and
  depth-generic recursive conversion on all three targets; D372 adds
  standalone `Result[Option[Str], Option[Str]]` values and list rows as
  32-byte `%T.CResultOptionStr` aggregates with independent result/option tag
  normalization, zeroed option `None` payloads, and string transfer/cloning
  on all three targets; D373 adds asymmetric `Result[Option[Str], Str]` and
  `Result[Str, Option[Str]]` values and list rows reusing that 32-byte
  aggregate with plain-`Str` option-tag canonicalization and ownership; D374
  adds `Option[Result[Option[Str], Option[Str]]]`,
  `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]`
  values and list rows as 40-byte `%T.COptionOptionStrResult` aggregates and
  48-byte internal rows with outer-tag normalization, zeroed `None` inner
  results, and D372/D373 inner conversion;
  D329 aligns
  owned x86-64 `Bool` payload normalization
  with LLVM non-zero-to-true semantics for scalar/nested `Option`/`Result`
  values and list rows; D330 adds owned x86-64 internal nested affine enum
  payload fields with recursive layout, clone, and drop; D331 adds owned
  hidden-sret returns for internal enums wider than four qwords; D332 adds
  owned struct fields holding scalar and affine enum-shaped values with
  inline qword layout, deep clone/drop, field assignment, and parameter/return
  support; D333 adds owned struct fields holding tuple values with inline
  tuple layout, recursive clone/drop, and tuple field assignment; D334 adds
  owned tuple elements holding lists, enum-shaped values, and vectors with
  recursive clone/drop, destructuring, and nested tuple-field assignment;
  D335 adds owned tuple elements holding affine struct values with recursive
  layout/clone/drop, destructuring, and nested tuple-field assignment; D336
  adds owned lists of affine struct elements with deep clone/drop, index
  assignment, and struct/tuple/enum/option compositions; D337 adds owned enum
  payload fields holding copy and affine struct values with inline layout,
  clone/drop, match bindings, and `Option`/`Result` compositions; D338 adds
  owned nested lists over copy and affine struct leaves with recursive deep
  clone/drop, inner-list index assignment, and struct/enum/option/tuple
  compositions; D339 adds owned nested lists over valid enum-shaped leaves
  including affine/copy user enums, nested affine options, and option/result
  list payloads; D340 adds owned enum payload fields holding fixed-width
  vectors; D341 adds owned lists of structural tuple elements including
  affine/nested tuples; D342 adds owned nested lists over fixed-width vector
  leaves with vector `.clone()`, vector list clone/drop, and nested
  vector-leaf compositions; D343 adds C-ABI lists of scalar-payload user-enum
  elements on LLVM and owned x86-64 with 16-byte `%T.CEnum` rows, nested and
  `Option[List[...]]` compositions, `Bool` payload normalization, and
  out-of-range tag normalization; D344 adds standalone C-ABI parameters and
  returns of scalar-payload user enums on both backends with the same 16-byte
  row and normalization; D345 extends the freestanding wasm32 C-export
  fixture and Node host to exercise scalar-payload user-enum list rows and
  standalone values through the shared LLVM path; D346 adds C-ABI lists of
  affine-payload user-enum elements on LLVM and owned x86-64 with 24-byte
  `%T.CEnumAffine` rows, string ownership transfer/cloning, `Bool` payload
  normalization, and out-of-range tag normalization; D347 extends the same
  row to standalone affine-payload user-enum parameters and returns on both
  backends with SysV `byval`/hidden-`sret` native passing and wasm aggregate
  lowering; D348 extends the freestanding wasm32 C-export fixture and Node
  host to exercise affine-payload user-enum standalone values and list rows
  through the shared LLVM path; D349 adds standalone two-element scalar
  structural tuple `(Int|Bool, Int|Bool)` C-ABI parameters and returns with
  16-byte `%T.CTuple2` rows, direct two-register SysV passing, wasm
  flattened aggregate calls, and `Bool` normalization; D350 adds scalar
  tuple C-ABI list elements (`List[T]`, nested lists, and
  `Option[List[...]]` compositions) with 16-byte normalized `%T.CTuple2`
  rows on LLVM, owned x86-64, and wasm; D351 adds standalone C-ABI
  `Option`/`Result` values of two-element scalar tuples as 24-byte
  `%T.COptionTuple`/`%T.CResultTuple` aggregates with tag/`Bool`
  normalization and zeroed inactive `Option` payloads on LLVM, owned
  x86-64, and wasm; D352 adds those tuple-backed `Option`/`Result` values
  as C-ABI list elements (`List[Option[...]]`, `List[Result[...]]`, nested
  lists, and `Option[List[...]]` compositions) with 24-byte normalized rows
  on all three targets; D353 adds standalone one- or two-field scalar user
  structs as 16-byte `%T.CStruct_<Name>` C-ABI values with `Bool`
  normalization, zeroed absent fields, and backend/wasm fixtures; D354 adds
  those scalar structs as C-ABI list rows (`List[S]`, nested lists, and
  `Option[List[S]]` compositions) with fixed 16-byte C rows, stride-aware
  internal conversion, `Bool` normalization, zeroed absent second words, and
  backend/wasm fixtures; D355 adds those scalar structs as standalone
  `Option[S]`/`Result[S1, S2]` C-ABI payloads with 24-byte
  `%T.COptionStruct`/`%T.CResultStruct` aggregates, tag/word normalization,
  zeroed inactive payloads, and backend/wasm fixtures; D356 adds those
  struct-payload `Option`/`Result` values as C-ABI list rows
  (`List[Option[S]]`/`List[Result[S1, S2]]`, nested lists, and
  `Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
  internal enum rows, tag/word normalization, zeroed inactive/absent words,
  and backend/wasm fixtures; D357 adds standalone `Option[E]`/`Result[E1,
  E2]` C-ABI values over scalar-payload user enums as 24-byte
  `%T.COptionEnum`/`%T.CResultEnum` aggregates with outer/inner tag and
  `Bool` normalization, zeroed inactive `None` payloads, SysV
  `byval`/hidden-`sret` passing, and backend/wasm fixtures; D358 adds those
  enum-payload `Option`/`Result` values as C-ABI list rows
  (`List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
  `Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
  internal enum rows, outer/inner tag and `Bool` normalization, zeroed
  inactive `None` inner words, and backend/wasm fixtures; D359 adds standalone
  mixed scalar/`Str` `Result` C-ABI values
  (`Result[Int|Bool, Str]`/`Result[Str, Int|Bool]`) as 24-byte
  `%T.CResultMixed` aggregates with normalized tags, zeroed inactive scalar
  words, tag-branching string transfer/cloning, SysV `byval`/hidden-`sret`
  passing, and backend/wasm fixtures; D360 adds those mixed scalar/`Str`
  `Result` values as C-ABI list rows
  (`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`, nested
  lists, and `Option[List[...]]` compositions) with fixed 24-byte
  `%T.CResultMixed` rows, stride-aware internal enum rows, tag and `Bool`
  normalization, zeroed inactive scalar words, tag-branching string
  transfer/cloning, and backend/wasm fixtures; D361 generalizes standalone
  enum-shaped `Option`/`Result` C-ABI values to built-in scalar
  `Option`/`Result` payloads (`Option[Result[...]]`,
  `Result[Option[...], ...]`, `Result[Result[...], ...]`) with the same
  24-byte `%T.COptionEnum`/`%T.CResultEnum` aggregates, inner tag/`Bool`/
  inactive-`None` normalization, and backend/wasm fixtures; D362 adds those
  built-in-payload `Option`/`Result` values as C-ABI list rows
  (`List[Option[Result[...]]]`, `List[Result[Option[...], ...]]`,
  combinations with user-enum payloads, nested lists, and `Option[List[...]]`
  compositions) with fixed 24-byte C rows, stride-aware internal enum rows,
  outer/inner tag and `Bool` normalization, zeroed inactive `None` inner
  words, and backend/wasm fixtures; D366 adds standalone
  `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` C-ABI
  values and their `List[Option[Result[...]]]` rows as 32-byte
  `%T.COptionMixedResult` aggregates with outer-tag normalization, zeroed
  `None` payloads, and tag-branching string transfer/cloning, and
  backend/wasm fixtures; D367 adds standalone `Option[Result[Str, Str]]`
  values and `List[Option[Result[Str, Str]]]` rows as 32-byte
  `%T.COptionStrResult` aggregates with outer-tag normalization, zeroed
  `None` payloads, tag-branching string transfer/cloning, and backend/wasm
  fixtures; D368 adds standalone `Option[Option[Str]]` values and
  `List[Option[Option[Str]]]` rows as 32-byte `%T.COptionOptionStr`
  aggregates with outer-tag normalization, zeroed `None` inner payloads,
  tag-branching string transfer/cloning, and backend/wasm fixtures; D369
  adds standalone `Option[Option[Option[Str]]]` values and
  `List[Option[Option[Option[Str]]]]` rows as 40-byte
  `%T.COptionOptionOptionStr` aggregates with outer/mid-tag normalization,
  zeroed inner `None` payloads, recursive string transfer/cloning, and
  backend/wasm fixtures; D370 adds standalone
  `Option[Option[Option[Option[Str]]]]` values and
  `List[Option[Option[Option[Option[Str]]]]]` rows as 48-byte
  `%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag
  normalization, zeroed deeper `None` payloads, recursive string
  transfer/cloning, and backend/wasm fixtures; D371 generalizes direct
  nested affine `Str` options and list rows to depths `2..=31` with
  dynamically emitted `%T.COption...Str` chains, `8*(depth+2)`-byte C
  values/rows, depth-generic recursive conversion, and backend/wasm fixtures;
  D372 adds standalone `Result[Option[Str], Option[Str]]` values and
  `List[Result[Option[Str], Option[Str]]]` rows as 32-byte
  `%T.CResultOptionStr` aggregates with independent result/option tag
  normalization, zeroed option `None` payloads, string transfer/cloning, and
  backend/wasm fixtures; D373 adds asymmetric `Result[Option[Str], Str]` and
  `Result[Str, Option[Str]]` values and list rows reusing that 32-byte
  aggregate with plain-`Str` option-tag canonicalization and ownership; D374
  adds `Option[Result[Option[Str], Option[Str]]]`,
  `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]`
  values and list rows as 40-byte `%T.COptionOptionStrResult` aggregates and
  48-byte internal rows with outer-tag normalization, zeroed `None` inner
  results, D372/D373 inner conversion, and backend/wasm fixtures.
  Full current native fixture coverage is reached; broader extern/library ABI
  parity, optimizer, and default-flip slices remain gated.
- **S4 — Full current-language coverage and runtime parity.** Enums/match,
  aggregates/patterns, generics through MIR, modules/multi-module objects,
  traps/trace, runtime/`parallel_map`; caches keyed by backend identity;
  fuzzed differential harness. D309 delivers the first owned native library
  archive path with a scoped `export "C"` ABI (scalar `Int`/`Bool` and `Str`
  wrappers); broader C-ABI export signatures (lists, options, results,
  nested lists), Rust-ABI exports, and wasm under `owned` remain explicit
  rejections. D310 adds owned `--link` native builds and scoped extern
  `C`/`Rust` calls over scalar/borrowed-`Str` declarations with runtime-ABI
  export scripts and rpaths; broader extern signatures remain explicit
  rejections. D311 adds owned C-ABI export wrappers for scalar `List[Int]`/
  `List[Bool]` and scalar-payload `Option`/`Result` with `List[Bool]` byte/
  qword conversion and ownership transfer, leaving `List[Str]`, nested
  lists, and affine `Option`/`Result` shapes explicit `export-signature`
  rejections. D312 adds the matching owned `extern "C"` call subset for
  scalar `List[Int]`/`List[Bool]` and scalar-payload `Option`/`Result`,
  keeping `extern "Rust"` limited to `Int`/`Bool`/borrowed `Str` and leaving
  other extern shapes explicit `extern-signature` rejections. D313 extends
  owned C-ABI export wrappers and `extern "C"` calls to `List[Str]` with C
  `{ptr, len}` element conversions and recursive ownership transfer. D314
  adds owned C-ABI export wrappers and `extern "C"` calls for affine
  `Option[Str]`/`Result[Str, Str]`, using SysV memory-stack parameters,
  hidden `sret` returns, five-GP signatures with `sret`, and normalized tag/
  ownership transfer; D315 adds owned internal `Option[List[...]]` enum
  payloads and owned C-ABI `Option[List[Int]]`/`Option[List[Bool]]`/
  `Option[List[Str]]` export wrappers and `extern "C"` calls; D316 adds
  owned internal nested scalar-list elements `List[List[...]]` (recursive
  clone/drop, chained indexing, nested literals, list-valued place/field
  assignment, `Option[List[List[...]]]` internal payloads); nested-list C
  ABI conversions (`List[List[...]]`/`Option[List[List[...]]]`
  exports/externs), `List[Option[...]]`, structs/enums/vectors/tuples, and
  other unsupported shapes remain explicit rejections; D317 adds owned
  C-ABI nested-list exports/externs and nested option-list conversions with
  recursive depth-aware conversions, leaving `List[Option[...]]`,
  non-scalar nested chains, and structs/enums/vectors/tuples explicit
  rejections; D318 adds owned native Rust ABI `export "Rust"` wrappers and
  generated `--rust-crate` archives for the pinned `Int`/`Bool`/borrowed
  `Str` profile, still rejecting wasm targets, `extern "Rust"` list/aggregate
  shapes, and non-default profiles under owned; D319 adds owned internal
  Copy enum-shaped list elements (`List[Option[Int]]`, `List[Option[Bool]]`,
  Copy `Result`/user enums, and Copy tuple payloads) with inline qword rows
  and enum-derived strides; D320 extends owned internal list elements to
  affine enum shapes (`Option[Str]`, affine `Result`/user enums, list and
  tuple payloads) with per-element variant-aware deep clone/drop, indexed
  clone, and index place assignment; D321 widens C-ABI lists on both LLVM and
  owned to scalar-payload `Option`/`Result` elements (`List[Option[Int]]`,
  `List[Option[Bool]]`, scalar `List[Result[...]]`, recursive
  `List[List[Option[...]]]` and `Option[List[Option[...]]]`) with normalized
  16-byte element rows, leaving affine user-enum elements, nested affine leaf
  lists, aggregate C ABI, and wasm under owned as explicit rejections; D322
  fixes affine match-scrutinee and borrow-view loop drop ownership on LLVM
  and owned (clearing scrutinee flags after field transfer and keeping
  read-view temps non-owning), with the `affine_match_loop_views` run
  fixture; D323 adds C-ABI lists of immediate affine
  `Option[Str]`/`Result[Str, Str]` elements on both backends using 24-byte
  `%T.COptionStr`/`%T.CResultStr` rows against 32-byte owned internal enum
  rows with ownership transfer/cloning; D324 composes C-ABI
  `Option[List[...]]` with those affine enum list elements; D325 extends
  nested list element chains to affine `Option[Str]`/`Result[Str, Str]`
  leaves; D326 adds `Option[List[...]]` list elements with 24-byte
  `%T.COptionList` rows and recursive nested payload conversion on both
  backends; D327 adds direct C-ABI nested scalar options
  `Option[Option[Int]]`/`Option[Option[Bool]]` on LLVM, owned x86-64, and
  wasm32 with 24-byte `%T.COptionOption` values; D328 adds direct nested
  scalar option C-ABI list rows and nested compositions on all three
  targets; D363 extends direct nested scalar options and rows to depth three
  with 32-byte `%T.COptionOptionOption` values on all three targets; D364
  extends direct nested scalar options and rows to depth four with 40-byte
  `%T.COptionOptionOptionOption` values on all three targets; D365 generalizes
  direct nested scalar options and rows to depths `2..=31` with dynamically
  named LLVM types, `depth+1` flattened wasm arguments, and dynamically sized
  owned frames/staging; D366 adds standalone
  `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values and
  `List[Option[Result[...]]]` rows as 32-byte `%T.COptionMixedResult`
  aggregates with outer-tag normalization, zeroed `None` payloads, and
  tag-branching string transfer/cloning on all three targets; D367 adds
  standalone `Option[Result[Str, Str]]` values and
  `List[Option[Result[Str, Str]]]` rows as 32-byte `%T.COptionStrResult`
  aggregates with outer-tag normalization, zeroed `None` payloads, and
  tag-branching string transfer/cloning on all three targets; D368 adds
  standalone `Option[Option[Str]]` values and
  `List[Option[Option[Str]]]` rows as 32-byte `%T.COptionOptionStr`
  aggregates with outer-tag normalization, zeroed `None` inner payloads, and
  tag-branching string transfer/cloning on all three targets; D369 adds
  standalone `Option[Option[Option[Str]]]` values and
  `List[Option[Option[Option[Str]]]]` rows as 40-byte
  `%T.COptionOptionOptionStr` aggregates with outer/mid-tag normalization,
  zeroed inner `None` payloads, and recursive string transfer/cloning on all
  three targets; D370 adds standalone
  `Option[Option[Option[Option[Str]]]]` values and
  `List[Option[Option[Option[Option[Str]]]]]` rows as 48-byte
  `%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag
  normalization, zeroed deeper `None` payloads, and recursive string
  transfer/cloning on all three targets; D371 generalizes direct nested
  affine `Str` options and list rows to depths `2..=31` with dynamically
  emitted `%T.COption...Str` chains, `8*(depth+2)`-byte C values/rows, and
  depth-generic recursive conversion on all three targets; D372 adds
  standalone `Result[Option[Str], Option[Str]]` values and list rows as
  32-byte `%T.CResultOptionStr` aggregates with independent result/option tag
  normalization, zeroed option `None` payloads, and string transfer/cloning
  on all three targets; D373 adds asymmetric `Result[Option[Str], Str]` and
  `Result[Str, Option[Str]]` values and list rows reusing that aggregate
  with plain-`Str` option-tag canonicalization and ownership; D374 adds
  `Option[Result[Option[Str], Option[Str]]]`,
  `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]`
  values and list rows as 40-byte `%T.COptionOptionStrResult` aggregates and
  48-byte internal rows with outer-tag normalization, zeroed `None` inner
  results, and D372/D373 inner conversion; D329 aligns
  owned x86-64 `Bool` payload normalization with LLVM
  non-zero-to-true semantics for scalar/nested `Option`/`Result` values and
  list rows; D330 adds owned x86-64 internal nested affine enum payload
  fields with recursive layout, clone, and drop; D331 adds owned hidden-sret
  returns for internal enums wider than four qwords; D332 adds owned struct
  fields holding scalar and affine enum-shaped values with inline qword
  layout, deep clone/drop, field assignment, and parameter/return support;
  D333 adds owned struct fields holding tuple values with inline layout,
  recursive clone/drop, and tuple field assignment; D334 adds owned tuple
  elements holding lists, enum-shaped values, and vectors with recursive
  clone/drop and destructuring; D335 adds owned tuple elements holding affine
  struct values with recursive layout/clone/drop, destructuring, and nested
  tuple-field assignment; D336 adds owned lists of affine struct elements with
  deep clone/drop, index assignment, and compositions; D337 adds owned enum
  payload fields holding copy and affine struct values; D338 adds owned
  nested lists over copy and affine struct leaves; D339 adds owned nested
  lists over valid enum-shaped leaves; D343 adds C-ABI lists of scalar-payload
  user-enum elements on LLVM and owned x86-64 with 16-byte `%T.CEnum` rows,
  nested and `Option[List[...]]` compositions, `Bool` payload normalization,
  and out-of-range tag normalization; D344 adds standalone C-ABI parameters
  and returns of scalar-payload user enums on both backends with the same
  16-byte row and normalization; D345 extends the freestanding wasm32 C-export
  fixture and Node host to exercise scalar-payload user-enum list rows and
  standalone values, still rejecting standalone affine user-enum C-ABI
  values, deeper or affine nested options beyond D330/D327 beyond internal
  list leaves, aggregate C ABI, and wasm under owned; D346 adds C-ABI lists
  of affine-payload user-enum elements on LLVM and owned x86-64 with 24-byte
  `%T.CEnumAffine` rows, nested and `Option[List[...]]` compositions, string
  ownership transfer/cloning, `Bool` payload normalization, and out-of-range
  tag normalization, still rejecting aggregate C ABI and wasm under owned;
  D347 adds standalone affine-payload user-enum parameters and returns on
  LLVM and owned x86-64 with the same 24-byte row, SysV `byval`/hidden-`sret`
  native passing, wasm aggregate lowering, string ownership transfer/cloning,
  and `Bool`/tag normalization; D348 extends the freestanding wasm32 C-export
  fixture and Node host to exercise affine-payload user-enum standalone
  values and list rows through the shared LLVM path; D349 adds standalone
  two-element scalar structural tuple `(Int|Bool, Int|Bool)` C-ABI
  parameters and returns with 16-byte `%T.CTuple2` rows, direct
  two-register SysV passing, wasm flattened aggregate calls, and `Bool`
  normalization; D350 adds scalar tuple C-ABI list elements (`List[T]`,
  nested lists, and `Option[List[...]]` compositions) with 16-byte
  normalized `%T.CTuple2` rows on LLVM, owned x86-64, and wasm; D351 adds
  standalone C-ABI `Option`/`Result` values of two-element scalar tuples as
  24-byte `%T.COptionTuple`/`%T.CResultTuple` aggregates with tag/`Bool`
  normalization and zeroed inactive payloads on LLVM, owned x86-64, and
  wasm; D352 adds those tuple-backed `Option`/`Result` values as C-ABI list
  elements (`List[Option[...]]`, `List[Result[...]]`, nested lists, and
  `Option[List[...]]` compositions) with 24-byte normalized rows on LLVM,
  owned x86-64, and wasm; D353 adds standalone one- or two-field scalar user
  structs as 16-byte `%T.CStruct_<Name>` C-ABI values with `Bool`
  normalization, zeroed absent fields, and backend/wasm fixtures; D354 adds
  those scalar structs as C-ABI list rows (`List[S]`, nested lists, and
  `Option[List[S]]` compositions) with fixed 16-byte C rows, stride-aware
  internal conversion, `Bool` normalization, zeroed absent second words, and
  backend/wasm fixtures; D355 adds those scalar structs as standalone
  `Option[S]`/`Result[S1, S2]` C-ABI payloads with 24-byte
  `%T.COptionStruct`/`%T.CResultStruct` aggregates, tag/word normalization,
  zeroed inactive payloads, and backend/wasm fixtures; D356 adds those
  struct-payload `Option`/`Result` values as C-ABI list rows
  (`List[Option[S]]`/`List[Result[S1, S2]]`, nested lists, and
  `Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
  internal enum rows, tag/word normalization, zeroed inactive/absent words,
  and backend/wasm fixtures; D357 adds standalone `Option[E]`/`Result[E1,
  E2]` C-ABI values over scalar-payload user enums as 24-byte
  `%T.COptionEnum`/`%T.CResultEnum` aggregates with outer/inner tag and
  `Bool` normalization, zeroed inactive `None` payloads, SysV
  `byval`/hidden-`sret` passing, and backend/wasm fixtures; D358 adds those
  enum-payload `Option`/`Result` values as C-ABI list rows
  (`List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
  `Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
  internal enum rows, outer/inner tag and `Bool` normalization, zeroed
  inactive `None` inner words, and backend/wasm fixtures; D359 adds standalone
  mixed scalar/`Str` `Result` C-ABI values
  (`Result[Int|Bool, Str]`/`Result[Str, Int|Bool]`) as 24-byte
  `%T.CResultMixed` aggregates with normalized tags, zeroed inactive scalar
  words, tag-branching string transfer/cloning, SysV `byval`/hidden-`sret`
  passing, and backend/wasm fixtures; D360 adds those mixed scalar/`Str`
  `Result` values as C-ABI list rows
  (`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`, nested
  lists, and `Option[List[...]]` compositions) with fixed 24-byte
  `%T.CResultMixed` rows, stride-aware internal enum rows, tag and `Bool`
  normalization, zeroed inactive scalar words, tag-branching string
  transfer/cloning, and backend/wasm fixtures; D361 generalizes standalone
  enum-shaped `Option`/`Result` C-ABI values to built-in scalar
  `Option`/`Result` payloads (`Option[Result[...]]`,
  `Result[Option[...], ...]`, `Result[Result[...], ...]`) with the same
  24-byte `%T.COptionEnum`/`%T.CResultEnum` aggregates, inner tag/`Bool`/
  inactive-`None` normalization, and backend/wasm fixtures; D362 adds those
  built-in enum-shaped `Option`/`Result` payloads as C-ABI list rows
  (`List[Option[Result[...]]]`, `List[Result[Option[...], ...]]`,
  combinations with user-enum payloads, nested lists, and `Option[List[...]]`
  compositions) with fixed 24-byte C rows, stride-aware internal enum rows,
  outer/inner tag and `Bool` normalization, and zeroed inactive `None` inner
  words on all three targets, and D366 adds standalone
  `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` C-ABI
  values and their `List[Option[Result[...]]]` rows as 32-byte
  `%T.COptionMixedResult` aggregates with outer-tag normalization, zeroed
  `None` payloads, and tag-branching string transfer/cloning on all three
  targets, and D367 adds standalone `Option[Result[Str, Str]]` values and
  `List[Option[Result[Str, Str]]]` rows as 32-byte `%T.COptionStrResult`
  aggregates with outer-tag normalization, zeroed `None` payloads, and
  tag-branching string transfer/cloning on all three targets, and D368 adds
  standalone `Option[Option[Str]]` values and `List[Option[Option[Str]]]`
  rows as 32-byte `%T.COptionOptionStr` aggregates with outer-tag
  normalization, zeroed `None` inner payloads, and tag-branching string
  transfer/cloning on all three targets, and D369 adds standalone
  `Option[Option[Option[Str]]]` values and
  `List[Option[Option[Option[Str]]]]` rows as 40-byte
  `%T.COptionOptionOptionStr` aggregates with outer/mid-tag normalization,
  zeroed inner `None` payloads, and recursive string transfer/cloning on all
  three targets, and D370 adds standalone
  `Option[Option[Option[Option[Str]]]]` values and
  `List[Option[Option[Option[Option[Str]]]]]` rows as 48-byte
  `%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag
  normalization, zeroed deeper `None` payloads, and recursive string
  transfer/cloning on all three targets, and D371 generalizes direct nested
  affine `Str` options and list rows to depths `2..=31` with dynamically
  emitted `%T.COption...Str` chains, `8*(depth+2)`-byte C values/rows, and
  depth-generic recursive conversion on all three targets, and D372 adds
  standalone `Result[Option[Str], Option[Str]]` values and list rows as
  32-byte `%T.CResultOptionStr` aggregates with independent result/option tag
  normalization, zeroed option `None` payloads, and string transfer/cloning
  on all three targets, and D373 adds asymmetric `Result[Option[Str], Str]`
  and `Result[Str, Option[Str]]` values and list rows reusing that aggregate
  with plain-`Str` option-tag canonicalization and ownership, and D374 adds
  `Option[Result[Option[Str], Option[Str]]]`,
  `Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]`
  values and list rows as 40-byte `%T.COptionOptionStrResult` aggregates and
  48-byte internal rows with outer-tag normalization, zeroed `None` inner
  results, and D372/D373 inner conversion, while still
  rejecting `Result` over mixed-result payloads, affine direct
  nested `Str` options deeper than depth thirty-one, multi-field user enums,
  and general aggregate C ABI.
  Exit:
  every existing native fixture passes on the owned backend; no silent
  fallback.
- **S5 — Octo-owned optimizer/planner.** Legality/plan/recipe/transaction
  passes under §12; first passes (simplification, DCE, inline candidates,
  proof-lite check elimination, then vector/parallel plan selection over
  existing legal lowerings); measurements against the LLVM path recorded.
  D280 promotes the standalone `optimizer.rs` transactional
  apply/validate/score/commit/revert prototype with deterministic snapshots,
  atomic revert on every failure/budget miss, structural/CFG validation, and
  provenance/threshold/benchmark-gated scoring, while automatic selection
  remains `selection-disabled` and no transform is activated; D404 upgrades it
  to verifier-minted `VerifiedProgram` transactions, named `MirPass` steps,
  strengthened MIR/CFG verification, legality/proof-fact re-checks,
  deterministic change-log spans, and failure-injection/idempotence tests.
  Exit: benchmark comparison table, cost thresholds backed by data, no
  unmeasured autotuner.
- **S6 — Default flip for the chosen native target (decision).** Owned
  backend becomes canonical for x86-64 Linux; LLVM remains optional
  maintained backend/comparison; CI runs both differentially; docs/audit
  updated. Exit: measured parity/superiority demonstrated, zero
  crash/fallback on the corpus, old path still green.
- **S7 — Self-hosting compiler components (decision).** Runtime then
  compiler components in Octo, compiled by the owned backend, with
  stage0/stage1/stage2 differential artifacts and reproducible bootstrap
  instructions. Exit: stage1/stage2 equivalence on the corpus and recorded
  bootstrap measurements.

### Open questions requiring a decision

- Exact opt-in selection surface (environment variable versus CLI flag and
  spelling) and the cache/artifact naming; no `--help` entry before working.
- Whether LLVM remains a permanently maintained optional backend or a
  fallback that may eventually be removed for a target.
- Machine-IR checked/wrap/saturating op set and whether source operators ever
  expose wrapping forms; exact trap-edge representation and debug mappings.
- Target order beyond x86-64 Linux and the wasm32 path's eventual status
  (D029 remains unchanged until a new decision).
- Optimizer pass list/order and proof-lite fact hand-off format; cost-model
  inputs and thresholds before any plan or check-stripping claim.
- Cache key/format versioning when backend identity joins module interfaces
  and object/executable digests.
- Self-host order of compiler components and runtime porting prerequisites.

## 12. Epic — Vectorization legality and planning (V1–V3)

Current state: explicit `Vector[Int|Bool, N]` values, lane indexing/places,
length/reductions/print/min/max/reverse (D112, D114, D116–D120), and
structured `parallel_map` with optional context (D115, D121) exist with
interpreter parity and LLVM textual lowering. Automatic vectorization,
automatic parallelization, predicates/masks, and a plan representation do
not exist. This epic is design-only; no item authorizes syntax, semantics,
transformation passes, or cost claims without a recorded decision and
measured baselines.

### Goals

- Define pure legality analysis over structured MIR and the derived CFG
  (D130, D209, D210, D214) that answers whether an existing construct or
  loop-like region can be legally widened or parallelized, and why not.
- Define an inspectable plan representation with recipes that tie cost
  estimation to the lowered result, covering alternatives that already exist
  as legal lowerings (lane widths/shapes over D114–D120; worker/chunking
  choices over D115/D121; scalar form).
- Provide deterministic, testable skip-cause diagnostics and a measurement
  protocol/corpus before any optimizer cost claim or automatic transform.
- Keep masks/vector-length predication as a research gate (V3) decided once
  at the IR boundary, not as an ad-hoc pass.

### Non-goals

- Automatic loop vectorization or auto-parallelization in user-visible
  behavior, or new language syntax for loops/masks/schedules.
- Changing existing explicit vector/`parallel_map` semantics, default IR
  snapshots, or wasm behavior.
- Runtime autotuners, unmeasured cost heuristics, or MLIR dialect adoption.
- A new transformation IR before a decision; plans are design-level in-memory
  models and analysis dumps first.
- GPU/device planning specifics beyond consuming the same plan-recipe
  discipline (Direction A has its own device-model gate).

### Proposed direction

**Legality analysis first (V1).** Add an analysis-only layer over MIR/CFG
with deterministic, pure queries and stable cause codes. Candidate classes:
vector lane/width opportunity around existing `Vector` operations, structured
`parallel_map` regions and chunking, loop-like CFG regions (using the CFG
view), and future region constructs behind their own decisions. Predicates
include: concrete type/shape support and lane width from target profiles;
affine move/drop availability and drops order (D214); place and index
evaluation order; trap presence and duplication semantics; alias/dependence
checks for places and worker result slots (including D047/D137 place writeback
rules); side-effect ordering (calls, printing, `parallel_map`); match/pattern
and custom-index effects (D128, D207, D213); proof-lite facts as optional
additional evidence with honest `proved`/`unknown` provenance (D250 and the
lane rules). Results are legal/rejected plus cause codes and explanations;
nothing mutates MIR. Diagnostics mirror LLVM's skipped-vectorization remark
categories but use Octo's own stable schema, surfaced through existing
`octo-dev`/inspectable output only once a decision fixes the format (no new
public CLI flag prematurely).

**Plan recipes (V2, design + prototype).** For each legal candidate, build
alternative plans only from lowerings that already exist: scalar versus
explicit vector shapes/widths, chunk/worker counts for `parallel_map`, and
later device alternatives (Direction A). Every recipe owns both cost
estimation and emission for its alternative (VPlan's "align cost & execute"),
so estimates cannot drift from lowered code. Plans are deterministic,
dumpable, and snapshot-testable; transactional save/apply/revert with
region-local profitability (Sandbox pattern) is the model for any future
auto-transform, not part of V1/V2. Target facts and heuristics live in
`target.rs` profiles/tables, never in core semantics; cost inputs are
recorded measurements from the corpus (compile time, code size, run time,
dispatch/transfer overhead) before thresholds or selection logic are
claimed. No runtime autotuning until static measured thresholds justify it.

**Predication research gate (V3).** Masks plus explicit vector length affect
IR, lowering, interpreter behavior, and tests across stages (VP-intrinsics
roadmap shape). D279 records a deliberate deferral: the current explicit
fixed-width `Vector` operations, lane places, `select`, `any`/`all`,
reductions, `min`/`max`, and `reverse` remain the whole vector surface, and
no implicit masks/EVL or surface syntax are introduced. Revisit only by a
new decision tied to a concrete legal candidate or measured workload, naming
the single IR-boundary representation, the `llvm_version.rs` feature gate,
interpreter and proof-lite semantics, and failure diagnostics.

**Measurement and acceptance.** Baseline measurements precede any plan:
dev-loop timings via the existing baseline harness (`docs/benchmarks.md`),
corpus map of vector/`parallel_map`/loop shapes, and snapshot tests for
diagnostics/plans. Evidence from V1/V2 feeds S5 in §11 and Direction A's
device planning; honest negative results (no legal opportunity, no measured
gain) are valid outcomes and close a track rather than prompting heuristic
tuning without data.

### Transactional apply/revert design (D273)

This is the required model if a future decision authorizes an automatic
transform; it is not implemented by V1/V2 (D280 provides a standalone Rust
transaction prototype with validation/scoring/revert tests, and D404 upgrades
it to verifier-minted tokens, named passes, strengthened MIR/CFG validation,
legality/proved-fact re-checks, and deterministic change-log spans while
keeping automatic selection disabled). A transaction targets one
`CandidateKey` region and owns a staged change log (deterministic pass/region
ordering, before/after snapshots or reversible edits, affected spans). Apply
mutates only the staged copy; validation must re-run legality/proof evidence,
CFG/MIR/machine-IR verifier rules, trap/check/drop/order invariants, and
unrelated-region/default-snapshot identity before scoring. The scoreboard
compares before/after cost inputs with their provenance and recorded
benchmark references from `docs/benchmarks.md`; thresholds or margins require
a recorded decision/benchmark source, otherwise selection refuses with
`threshold-missing`. Accept commits atomically only after validation and
scoreboard pass; any failure, unknown evidence, non-improving score, or budget
limit restores the saved snapshot and discards the log idempotently without
partial MIR/drop/move state, cache artifacts, or side effects. Stable revert
causes are `selection-disabled`, `legality-rejected`, `cost-unknown`,
`threshold-missing`, `scoreboard-miss`, and `validation-failed`. V2 keeps
`chosen=None` until a selection decision records transforms, thresholds,
tests, and measurements.

### Rejected alternatives

- **Run an automatic loop vectorizer immediately:** would change default
  output and require legality/cost/measurement discipline that does not exist
  yet; also risks violating default-snapshot and `-O0 -g` dev-loop
  guarantees.
- **Analyze generated LLVM IR text instead of MIR/CFG:** the textual LLVM IR
  is a backend artifact; legality and plans must live before lowering so
  interpreter, owned backend, and LLVM path share one truth.
- **Copy VPlan/Sandbox/VP structures into Octo verbatim:** they assume LLVM's
  C++ IR/type system and pass manager; only the design discipline transfers.
- **Cost heuristics without measurements or a runtime autotuner first:**
  rejected; thresholds must come from recorded corpus timings.
- **Expose masks/schedules/annotations as surface syntax now:** no surface
  until V1/V2 evidence and V3 representation decision.

### Staged slices and exit criteria

- **V0 — Baseline and inspectability (no semantics).** Confirm typed IR/MIR
  anchors, record baseline corpus/timings under the benchmarks convention,
  and confirm default snapshots stay unchanged. Exit: baseline data and
  corpus map (P4 items in `docs/research-notes.md`).
- **V1 — Pure legality diagnostics (decision).** Implement analysis-only
  legality over MIR/CFG with stable cause codes and deterministic snapshots;
  extend fixtures with negative and positive cases. D263 promotes a standalone
  prototype (`legality.rs`) covering vector and `parallel_map` candidates with
  deterministic cause reports and unit tests, unwired from the CLI/pipeline.
  D264 extends the same standalone prototype with structured loop candidates,
  effect/control/trap/place/move-drop barriers, and conservative
  loop-carried dependence causes with deterministic snapshots, still unwired;
  D267 exposes deterministic `octo-dev legality` inspection transport;
  D269 adds CFG-derived natural loop regions with deterministic header
  liveness/move-state summaries; D270 attaches proof-lite clause evidence
  with symbol/span/rule/unknown provenance and adds `octo-dev
  legality-evidence`; D271 adds conservative constant-predicate loop
  refinements (zero-trip skipping, single-iteration dependence suppression,
  constant branch folding) and constant `ForRange` trip-count summaries on
  loop regions. Exit: snapshot tests, no transformation/default differences,
  docs updated.
- **V2 — Plan-recipe design and prototype (decision).** Record the plan
  representation/recipe interface, implement design-level prototype dumps for
  existing legal alternatives (`Vector` widths/shapes, `parallel_map`
  chunking), and validate cost inputs against measurements. D265 promotes the
  standalone `plan.rs` model/recipes for legal vector and `parallel_map`
  findings with deterministic dumps and a measured 2026-12-28 cost-input
  baseline (still unwired, `chosen` always none); D267 adds `octo-dev plans`
  inspection output for the default native profile; D272 adds richer
  static cost inputs (`scalar_ops`/`result_kind`/`worker_arity`/
  `effective_workers`/`debug_info`) and records per-alternative runtime and
  code-size baselines in `docs/benchmarks.md`; D273 records the design-only
  staged transactional apply/validate/score/revert model (no implementation
  or selection yet). Exit: deterministic plan dumps and measured cost
  correlation; no runtime selection claimed without data.
- **V3 — Predication/EVL research decision (decision only).** Study mask +
  explicit vector length across typed LLVM IR gate, MIR, interpreter,
  proof-lite, and diagnostics; record a decision or a deliberate deferral.
  D279 records a deliberate deferral: no implicit masks, masked operations,
  variable-length vectors, or VP/EVL representation are added while explicit
  fixed-width `Vector`/`parallel_map` forms cover current legal candidates;
  any revisit requires a new decision naming the single IR-boundary
  representation, `llvm_version.rs` feature gate, interpreter/proof-lite
  semantics, and diagnostics, with triggers tied to a concrete legal
  candidate or measured workload. Exit: recorded decision with non-goals;
  no syntax before it.

### Open questions requiring a decision

- Diagnostic transport/format and whether skip-cause remarks are always
  computed or opt-in; interaction with `octo-dev outline`/audit.
- Plan dump format/command surface and whether plans are a Rust model, HIR
  metadata, or side-table; deterministic ordering rules.
- Exact legality predicate set and arithmetic/alias theory bounds; how
  proof-lite facts are consumed with provenance and budget limits.
- Cost-model inputs/thresholds and how native/wasm/profile differences enter
  `target.rs` without sharing cache keys incorrectly.
- Whether V1 diagnostics precede or accompany the owned backend's optimizer
  prototype (S5 ordering in §10).

## 13. Epic — Owned backend rejected-work bulk workstreams (deferred)

Current state: the owned x86-64 backend is opt-in (`OCTO_BACKEND=owned`) and
rejects unsupported programs with stable `unsupported: <construct>` labels
and no fallback. A survey of those labels separates genuine invariants
(invalid targets, resolver-rejected ownership shapes, unsupported ABI kinds)
from deferred work that LLVM/interpreter already accept. To accelerate S4,
deferred work is planned here as bulk workstreams and implemented as larger
decisions with shared differential fixtures instead of one minimal slice per
label.

### Workstream inventory and status vocabulary

- **OW1 — Owned language-construct parity (started in D376).** Language-legal
  constructs rejected only by owned validation/codegen: arbitrary enum variant
  field counts within the layout stride, `ForList` over copy aggregate
  elements, `Swap` over all value types, and native `run`/`build` acceptance
  of programs carrying test definitions. Remaining OW1 follow-up candidates:
  any new `rvalue-*`, `assign-*`, `compound-*`, `match`, `destructure`,
  `for-list`, `swap`, or `print-type` gap discovered by differential fuzzing,
  provided the shared semantics are unchanged.
- **OW2 — Structural capacity (deferred, gated).** The 34-qword
  `SCRATCH_STRIDE`/layout bound, hidden-`sret` parameter-slot budgets, and
  six-GP-slot budgets reject wide aggregate/vector/parameter shapes. Bulk
  direction: decouple per-function frame-tail sizing from fixed scratch blocks,
  compute spill/staging sizes from actual local types, and only then raise
  aggregate/parameter/ABI slot limits with deterministic diagnostics and
  measurement of frame size/stack use. Exit: fixtures above the old bounds
  pass on owned and LLVM with documented stack/frame measurements.
- **OW3 — Target/profile parity (deferred, gated).** Owned native
  `--opt`/`--cpu` profiles, `--link` profile threading, and wasm32 under
  owned are currently rejected. Profile work must forward `target.rs` flags to
  the external assembler/linker and include them in owned cache keys; wasm32
  under owned is a separate architecture decision and does not reuse the
  x86-64 emitter. Exit: each accepted profile has cache-isolation tests and
  differential parity; wasm32 stays rejected until a recorded decision.
- **OW4 — Native test execution (deferred, gated).** D376 lets owned native
  `run`/`build` accept programs with test definitions (matching LLVM, which
  ignores them for native execution). Running tests under owned or changing
  `octo test` requires a native test-runner ABI/exit-reporting decision and
  interpreter parity evidence.
- **OW5 — ABI expansion (deferred, gated, incremental).** Remaining C-ABI and
  pinned Rust ABI shapes (`export`/`extern` aggregate structs/enums/vectors/
  tuples, wider parameter lists, Rust ABI beyond the pinned
  `Int`/`Bool`/borrowed-`Str` profile) continue through the centralized
  `abi.rs` descriptors (`CAbiClass`, option/result shape descriptors) and
  shared Rust host/bridge test helpers; unsupported shapes must stay
  explicit rejections rather than fallback.
- **OW6 — Optimizer and default flip (deferred, gated).** S5 optimizer
  activation, S6 default-backend flip, and S7 self-hosting remain gated on
  measured parity and recorded decisions; no default snapshot changes follow
  from OW1.

### Pending for completeness

This is the complete remaining owned-backend completeness inventory. Each item
names the current rejection or gap, the implementation direction, and the exit
evidence required before a recorded decision closes it. Genuine invariants
(invalid place/type combinations, resolver-rejected ownership shapes such as
affine by-value `ForList`, copy of affine values, missing entry points, and
internal consistency labels) stay rejected unless a separate language decision
changes them.

1. **P1 — Decouple fixed frame scratch from aggregate width (OW2).**
   Implemented in D379: shared layout widths are computed per type with
   checked arithmetic up to the signed 32-bit frame displacement limit (no
   34-qword inline cap), `layout::MAX_LAYOUT_QWORDS` replaces the old
   `MAX_INLINE_QWORDS` ceiling, and the owned emitter computes a per-function
   scratch stride from the widest staged value (minimum seven staging fields)
   with a program signature-derived scratch block count. Exit evidence is the
   wide layout unit test, deterministic frame/scratch test (narrow 560-byte,
   wide 5376-byte frames), and owned/LLVM differential wide-aggregate fixture
   in `crates/cli/tests/backend.rs`.
2. **P2 — Widen parameter and return ABI slot budgets (OW2).** Implemented in
   D379 for internal calls: the owned emitter passes arguments beyond the six
   SysV GP slots (after any hidden `sret` slot) on 16-byte-aligned caller
   stack slots and callee prologues read them at `[rbp + 16 + 8*slot]`, while
   wide aggregate/enum/tuple/vector returns continue through the existing
   hidden `sret` path. The `parameter-count` rejection is removed; C/Rust
   export and extern wrapper signature budgets stayed explicit until D393
   replaced the C six-GP-slot wrapper limit with the shared SysV placement
   planner (keeping the pinned Rust ABI profile six-slot).
   Exit evidence is the updated wide-return/six-parameter unit test, the
   ten-parameter, mixed stack/sret, and wide-return differential fixture, and
   D393's wide C export/extern CLI differential tests.
3. **P3 — General aggregate and vector C ABI (OW5).** Owned C-ABI wrappers for
   exports and `extern "C"` calls cover the classified scalar/string/list/
   option/result/struct/enum/tuple shapes but still reject (`extern-signature`,
   `export-signature`, `call-arg-mode`) general aggregates: structs with affine
   or non-scalar fields, non-`Int`/`Bool` multi-field or nested-payload user
   enum variants, arbitrary structural tuples, lists of those shapes, and
   remaining nested
   option/result compositions (including nested affine string options beyond
   the depth limit). D415 adds fixed-width scalar vectors
   `Vector[Int|Bool, N]` (`1..=16`) as standalone C-ABI values and C-ABI list
   elements through centralized `abi.rs` descriptors, LLVM/owned conversions,
   and wasm exports; D416 generalizes standalone and list-element scalar user
   structs to any non-empty `Int`/`Bool` field count with memory-passed wide
   rows while keeping one-/two-field `Option`/`Result` payloads; D417
   generalizes standalone and list-element scalar structural tuples to any
   arity of at least two `Int`/`Bool` elements with `%T.CTuple<N>` rows,
   memory-passed three-or-more-element tuples, and two-element-only
   `Option`/`Result` payloads; D418 generalizes standalone and list-element
   scalar user enums to any number of `Int`/`Bool` fields per variant with
   per-wide-enum `%T.CEnum_<Name>` rows and memory-passed wide enums; D419
   lifts the `Option`/`Result` payload and list-row limit to any-width scalar
   user enums with widened `%T.COptionEnum_<Name>`/
   `%T.CResultEnum_<Ok>_<Err>` rows; D420 lifts the `Option`/`Result` payload
   and list-row limit to any-width scalar user structs and any-arity scalar
   structural tuples with widened `%T.COptionStruct_<Name>`/
   `%T.CResultStruct_<Ok>_<Err>`/`%T.COptionTuple_<N>`/
   `%T.CResultTuple_<Ok>_<Err>` rows; D421 lifts the `Option`/`Result` payload
   and list-row limit to scalar vectors `Vector[Int|Bool, N]` (`1..=16`) with
   `%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` rows and shared
   SysV memory placement; D422 raises the direct nested scalar/affine-string
   `Option` chain C-ABI depth bound from 31 to 63 via shared
   `MAX_NESTED_OPTION_CHAIN_DEPTH`; D423 admits recursively nested scalar
   structural tuples in standalone, list-element, and `Option`/`Result`
   payload/row C-ABI positions by flattening each tuple to its scalar leaves
   and widening nested-tuple payload rows by leaf count; D424 admits C-ABI
   `Result` values and list rows mixing plain `Int`/`Bool` sides with
   enum-shaped scalar sides, using two-word plain side rows and
   `%T.CResultEnum_<OkTag>_<ErrTag>` widened rows while reusing the
   `%T.CResultEnum` row family; D425 admits recursively nested safe
   enum-shaped scalar `Option`/`Result` compositions over nested scalar option
   chains and plain scalars as standalone values and `List[...]` rows with
   recursive per-side row widths and recursively tagged named rows; D426
   admits affine user structs with `Int`/`Bool`/`Str` fields and at least one
   `Str` field as standalone values and list elements with
   `%T.CStructAffine_<Name>` memory rows of `max(3, words)` words, shared
   `abi.rs` SysV `byval`/hidden-`sret` placement, LLVM/owned/wasm conversions,
   and differential/wasm fixtures while keeping `Option`/`Result` payloads
   over affine structs rejected; D427 admits affine-struct `Option`/`Result`
   payload values and `List[...]` rows with
   `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` rows, shared
   `abi.rs` SysV memory placement, LLVM/owned conversions, and
   differential/wasm fixtures; D428 admits affine structural tuples with
   `Int`/`Bool`/`Str` leaves and at least one `Str` leaf as standalone
   values, list elements, and `Option`/`Result` payload values and list rows
   with `%T.CTupleAffine<W>` and widened
   `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` rows, shared
   SysV memory placement, and LLVM/owned/wasm conversions; D429 admits
   affine-payload user enums as `Option`/`Result` payload values and list
   rows, including mixed scalar/affine-enum and plain `Int`/`Bool` `Result`
   sides, with widened `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>`
   rows, shared SysV memory placement, and LLVM/owned/wasm conversions;
   D430 extends mixed plain `Int`/`Bool` and user-struct `Result` C-ABI
   sides (scalar and affine structs) to standalone values and list rows with
   two-word plain side rows, widened `%T.CResultStruct` rows, and
   LLVM/owned/wasm conversions; D431 generalizes affine-payload user enum
   variants to any number of `Int`/`Bool`/`Str` fields (at least one `Str`
   field somewhere) with per-enum `%T.CEnumAffine_<Name>` flattened rows,
   widened `Option`/`Result` payload rows, and LLVM/owned/wasm conversions;
   D432 admits nested enum-shaped `Option`/`Result` compositions whose leaves
   are plain `Int`/`Bool`, scalar-payload user enums, or affine-payload user
   enums (such as `Option[Option[E]]`, `Option[Result[E, Int]]`,
   `Result[Option[E], E2]`, and `Result[Option[Unit], Option[Unit]]`) as
   standalone values, list rows, and extern/export signatures with recursive
   per-side widths, recursively tagged named rows, recursive owned
   conversion, and LLVM/owned/wasm conversions; D433 extends those nested
   compositions to scalar/affine user structs and structural tuples (such as
   `Option[Option[Aff]]`, `Result[Option[Small], (Int, Bool)]`,
   `Result[Option[(Int, Str)], (Bool, Int)]`, and
   `Option[Result[Option[Small], Option[Aff]]]`) as standalone values, list
   rows, and extern/export signatures with recursive per-side widths,
   struct/tuple-tagged named rows, recursive owned conversion, and
   LLVM/owned/wasm conversions; D434 extends those nested compositions to
   fixed-width scalar vector leaves (such as `Option[Option[Vector[Int, 4]]]`,
   `Result[Option[Vector[Bool, 1]], (Int, Bool)]`,
   `Option[Result[Vector[Int, 4], Vector[Bool, 2]]]`, and
   `Result[Option[Vector[Int, 4]], (Int, Str)]`) as standalone values, list
   rows, and extern/export signatures with recursive per-side widths,
   vector-tagged named rows, vector lane conversion with `Bool` normalization
   and padding zeroing, and LLVM/owned/wasm conversions; D435 extends scalar
   user structs to nested scalar user struct, scalar structural tuple, and
   fixed-width scalar vector fields flattened to one C word per scalar leaf
   (`max(2, leaf_count)` rows, leaf-count SysV placement, recursive leaf
   conversion) across LLVM/owned/wasm; D436 extends scalar-payload user enums
   to nested scalar user struct, scalar structural tuple, and fixed-width
   scalar vector variant fields flattened to one C word per scalar leaf
   (leaf-count `max_fields`, SysV placement, recursive field conversion)
   across LLVM/owned/wasm; D437 extends affine-payload user enums to nested
   scalar user struct, scalar structural tuple, and fixed-width scalar vector
   variant fields alongside `Str` fields flattened to one C word per scalar
   leaf (leaf-count `max_fields`, SysV placement, recursive field conversion)
   across LLVM/owned/wasm; D438 extends affine user structs to nested scalar
   user struct, scalar structural tuple, and fixed-width scalar vector fields
   alongside `Str` fields flattened to one C word per scalar leaf (leaf-count
   row words, SysV placement, recursive field conversion) across
   LLVM/owned/wasm; D439 extends affine structural tuples to nested scalar
   user struct, scalar structural tuple, and fixed-width scalar vector elements
   alongside `Str` elements flattened to one C word per scalar leaf (leaf-count
   row words, shared SysV memory placement, recursive element conversion)
   across LLVM/owned/wasm; D440 extends affine user structs to affine
   structural tuple fields alongside scalar aggregate and `Str` fields with
   `Str` leaf transfer/cloning and recursive tuple conversion across
   LLVM/owned/wasm; D441 extends affine-payload user enums to affine
   structural tuple variant fields alongside scalar aggregate and `Str` fields
   with widened enum row words, recursive tuple conversion, and `Str` leaf
   transfer/cloning across LLVM/owned/wasm; D442 extends affine user structs
   and affine-payload user enums to nested affine user struct and
   affine-payload user enum fields alongside scalar aggregate, affine tuple,
   and `Str` fields with recursive struct/enum row words and conversion across
   LLVM/owned/wasm; D443 extends affine structural tuples to nested affine user
   struct and affine-payload user enum elements alongside scalar aggregate,
   affine tuple, and `Str` elements with recursive
   struct/enum row words and conversion across LLVM/owned/wasm; D444 extends
   affine user structs, affine-payload user enums, and affine structural
   tuples to scalar-payload user enum fields/elements with scalar-enum row
   words, tag/`Bool` normalization, and zeroed inactive words across
   LLVM/owned/wasm; D445 admits fixed-width scalar vectors as elements of
   scalar structural tuples with lane-count row widths, vector C-row helpers,
   and `Bool` lane normalization across LLVM/owned/wasm; D446 admits scalar
   user structs as elements of scalar structural tuples with flattened struct
   leaf widths, struct C-row conversion, and `Bool` leaf normalization across
   LLVM/owned/wasm; D447 admits scalar-payload user enums as scalar user
   struct fields, scalar structural tuple elements, and scalar-payload user
   enum variant fields with embedded `1 + max_fields` leaf widths distinct
   from padded standalone rows, enum-aware `Bool`/tag normalization, and
   recursive scalar aggregate conversion across LLVM/owned/wasm.
   D393
   removes the six-GP
   parameter limit for the existing classified C shapes through the shared
   SysV planner (scalar stack arguments, memory aggregates, whole-value
   `byval`/inline stack spill for two-slot aggregates). Direction: extend the
   centralized `abi.rs` descriptors and parameter/return classification, share
   layout/normalization helpers in `x86_64.rs`, and add LLVM/owned (and wasm
   where applicable) differential fixtures per shape family. Exit: each newly
   classified family has round-trip export/extern fixtures, tag/`Bool`
   normalization, ownership-transfer tests, and no shape silently widens.
4. **P4 — Pinned Rust ABI profile expansion (OW5).** Owned `export "Rust"`
   wrappers cover only `Int`/`Bool`/borrowed-`Str` parameters and
   `None`/`Int`/`Bool` returns within six slots; other language-permitted Rust
   ABI shapes fail `export-signature`. Direction: only after a recorded Rust
   ABI profile decision, add list/aggregate/owned-string/return handling to
   `export_rust_abi_signature_ok`, wrapper generation, generated crate
   scaffolding, and host tests. Exit: Rust-host fixtures cover all accepted
   shapes with ownership and normalization parity on LLVM and owned. Decided
   in D412: keep the pinned profile and explicit rejections; no profile
   expansion is authorized.
5. **P5 — Native profile support under owned (OW3).** Implemented in D378:
   owned native `build`/`run`/`--library`/`--rust-crate`/`--link` forward
   `TargetProfile::clang_flags()` to the external assembler/linker, retain
   profile-tagged owned executable/library cache keys, and keep owned codegen
   baseline x86-64 with wasm32 rejection unchanged. Exit evidence is the
   profile acceptance, cache-isolation, and owned/LLVM differential parity
   tests in `crates/cli/tests/backend.rs`; future target-specific owned
   lowering remains separate.
6. **P6 — Wasm32 and target coverage under owned (OW3).** Owned selection
   rejects `--target wasm32-unknown-unknown` and only emits x86-64 Linux SysV
   assembly; any other target is also outside the owned emitter. Direction:
   a recorded target-architecture decision before adding a wasm32 owned
   emitter or reusing the textual path; keep the LLVM/wasm path canonical
   until then and keep rejection explicit with no fallback. Exit: only after
   a decision; otherwise this item stays closed as an explicit target
   boundary. Decided in D412: keep the explicit x86-64 Linux owned target
   boundary and LLVM/wasm path; no owned wasm emitter is authorized.
7. **P7 — Owned per-module separate compilation and module artifacts (OW3).**
   Implemented in D380: multi-module owned native executable and library
   builds emit scoped per-module x86-64 assembly in stable module order with
   shared semantic identities and interface texts, mark only cross-module
   called user symbols `.globl` (export wrappers stay global, other user code
   stays local), and emit `main` only in the entry module. Owned module objects
   cache under backend-tagged `oobj-`/`olobj-` keys with validated
   `iface-<key>` artifacts; module executables/libraries cache as `oexe-`/
   `olib-` with profile flags and clang/ar identities; linked builds bypass
   caches. Multi-module owned build/run/library/rust-crate paths use this
   pipeline while single-module owned programs keep the whole-program
   assembly path. Exit evidence is the scoped-global unit test, owned module
   cache-key test, and owned/LLVM executable-plus-library-host differential
   and cache-reuse backend test.
8. **P8 — Native test execution under owned (OW4).** Programs carrying test
   definitions are accepted for native `run`/`build` like LLVM, but
   `octo test` remains interpreter-only and there is no owned test runner or
   native test-filter/list/exit-reporting contract. Direction: decide a test
   runner entry/ABI and deterministic pass/fail output, emit test functions
   and runner dispatch for owned, and verify trap/exit parity with the
   interpreter. Exit: `octo test` (or an explicit native test command) matches
   interpreter selection/output on owned with differential fixtures.
   Implemented in D397: `octo test --native` runs each selected test as an
   uncached native executable with `Program::main` set to the test function
   on LLVM or `OCTO_BACKEND=owned`, preserving interpreter filter/list
   selection, status/summary output, body-stdout suppression, trap messages,
   and exit codes, with runner integration tests on both backends. A single
   in-process owned dispatch/runner ABI remains optional future work.
9. **P9 — Remaining owned language-lowering edge coverage (OW1).**
   Validation still has narrow labels that can surface for language-legal MIR:
   `rvalue-move`, `rvalue-clone`, `rvalue-len`, `rvalue-parallel-map`,
   `destructure`, `match`, `compound-operator`/`compound-place` shapes,
   `assign-place`, `for-list`, `expr-str-value`/`expr-struct-value`/
   `expr-vector-value`, `check-condition`, `callee`/`call-target`, and
   `print-type`. Partially implemented in D381: a full run-corpus sweep
   matched LLVM, and owned validation now accepts nested list-index and
   vector-lane place chains for assignment, compound assignment, and swap,
   with recursive nested-index operand/type validation and differential
   fixtures; residual labels stay explicit resolver/type, gated-ABI, or
   representation-boundary rejections with no fallback. Direction: continue
   systematic differential corpus generation over remaining type/operator/
   place combinations to distinguish unreachable invariants from deferred
   lowering gaps, then close real gaps in bulk with shared fixtures. Exit:
   every reachable label is either covered by parity tests or documented as a
   language/invariant rejection with a negative test. Implemented in D399:
   every `tests/run` fixture now declares an audited `backends` file (`owned`
   for all 80 supported fixtures, including the 56 previously unmarked ones
   verified by a three-way differential sweep, and `owned-unsupported` with a
   required `#` rationale for the pinned Rust ABI export fixture), and
   `octo-dev audit`/the `m0` harness reject missing, empty, repeated, unknown,
   combined, or unexplained directives; residual labels stay explicit
   rejection paths with no fallback.
10. **P10 — Owned optimizer and check optimization (S5).** The standalone
    transactional optimizer prototype exists with selection disabled; owned
    emission uses no simplification, dead-code elimination, inlining,
    proof-lite-guided check stripping in codegen, or vector/parallel plan
    selection. Direction: activate passes only under the §12 legality/plan/
    transactional discipline with measured cost inputs, deterministic
    snapshots, and revert on validation/budget failure; compare against the
    LLVM path before any claim. Exit: measured benchmark table, pass-level
    tests, no unmeasured thresholds, and selection remains opt-in until a
    recorded decision. Decided in D412: keep automatic selection, thresholds,
    and default pipeline transforms disabled; the explicit D406 `--mir-passes`
    opt-in remains the only active optimizer surface.
11. **P11 — Debug info, trace, and observability parity (completeness).**
    Owned assembly does not emit DWARF/line tables or `.loc` debug records,
    and `octo trace` stays interpreter-only; trap messages carry source spans
    through interned messages. Direction: decide whether S6 requires debug
    line tables, trace parity, or diagnostic provenance from owned artifacts;
    implement only if required by the flip decision. Exit: documented
    observability contract and tests if adopted.
12. **P12 — Verification, benchmarks, and rollout gates (S5–S7).** Full
    three-way differential fuzzing over the widened corpus, per-backend
    performance comparison against LLVM, S6 default-backend flip decision, and
    S7 self-hosting (runtime then compiler components with stage0/stage1/
    stage2 artifacts) remain gated on the above work and on recorded
    measurements. Exit: measured parity/superiority evidence, zero
    crash/fallback on the corpus, and recorded S6/S7 decisions; LLVM remains
    the default until then.

### Acceptance criteria for bulk workstreams

Each bulk decision records: the grouped rejection labels covered, the shared
semantics (unchanged unless decided), stable diagnostics for adjacent rejected
cases, compiler unit coverage, owned/LLVM differential fixtures (and wasm where
applicable), deterministic lowering checks, canonical doc updates, and a clean
full workspace matrix. Deferred non-goals stay rejected with their existing
labels until their own workstream decision.

## 14. Master remaining-work clusters (implementation-ready plan)

This section consolidates **all remaining planned work** into large,
implementation-ready clusters so slices can be executed in bulk without
redesigning semantics during coding. §13 remains the detailed inventory for
the owned x86-64 backend; this section integrates that inventory with the
remaining generic/trait, meta-programming, concurrency, module, closure,
pattern, proof-lite, vectorization/optimizer, ABI, tooling, and rollout work.

### Worker protocol for every cluster

1. Record one decision per cluster chunk in `docs/decisions.md` naming the
   exact syntax, semantics, diagnostics, limits, non-goals, and tests before
   code changes; update `docs/design.md` in the same slice.
2. Touch only the anchors listed for the chunk. Reuse centralized helpers
   (`Ty`, `TypeDefs`, `abi.rs`, `target.rs`, `cfg.rs`, `Mono`); do not add
   scattered `List`/`Option`/`Result` matches or backend-specific resolver
   shortcuts.
3. Implement parser/AST/formatter/outline first, then resolver/HIR, borrow,
   lower/MIR, interpreter, proof-lite, and codegen in that order. Every
   intermediate stage must keep the workspace compiling and existing snapshots
   unchanged.
4. Add tests in the same slice: stage diagnostics/UI where errors are added,
   positive and negative run/oracle fixtures, deterministic IR/MIR snapshots
   where lowering changes, differential interpreter/LLVM/owned (and wasm where
   applicable) fixtures, and negative tests for every adjacent rejected case.
5. Run `cargo fmt --all`, the full workspace tests, `octo-dev refresh` /
   `counts --write` if counts/snapshots change, `octo-dev audit`,
   `counts --check`, `refresh --check`, `git diff --check`, and the full
   `./scripts/ci.sh clang-19 clang-20 clang-23` matrix before committing.
6. Do not expand the chunk with unlisted syntax or semantics; record a new
   decision instead. Existing behavior and default `-O0 -g` IR snapshots stay
   unchanged unless the chunk explicitly changes them.

### Cross-cutting patterns adopted from sibling implementations

Review of the sibling `rust` and `blood` checkouts and the `scratch/ontology`
extracts (detailed in `docs/research-notes.md`) found these structural speedups;
their concrete obligations are folded into the clusters below.

| Pattern | Sources | Where applied |
| --- | --- | --- |
| One canonical schema/wire codec with ordered tags/fields and content digests | Blood `syntax/README.md` (`canon.blood`, `DefHash`), Rust metadata | W0 foundation; C2 schema/expansion manifests, C4 interface artifacts/cache keys, C10 dumps |
| Shared layout/`FnAbi` and a typed backend contract; frame budgets derived, emitted bytes preserved | Blood `codegen/{layout,abi,frame_layout}.blood` and `llvm/AGENTS.md`; Rust `rustc_abi` plus `rustc_codegen_ssa/src/traits` | W0 foundation; C8.1/C8.2/C9.1–C9.2; split `x86_64.rs` into layout/frame/ABI/emitter modules |
| Generic fixed-point dataflow framework with forward/backward, per-edge effects, and result cursors | Rust `rustc_mir_dataflow`, `rustc_borrowck` on MIR; Blood `compiler/own/flow.blood` and `compiler/cfg` | W0 foundation; C5.1 CFG borrow/move-drop migration, C6.2 loop invariants, C7 transactions |
| Deterministic obligation solver with overlap/coherence checks, bounds budgets, canonical keys | Rust `rustc_next_trait_solver`, `coherence.md`; Blood trait/effects docs | W0 foundation; C1 bounds/coherence, C3 shareability/discard predicates, C5 capture modes |
| Fail-closed verifier tokens, no bypass flags, zero-search witness replay, offline-only differential oracle | Blood `prove/README.md` (`VerifiedUnit`, witness replay, no SMT in CI) | C6.2/C6.5/C6.6, C7.2/C7.4, C8.5/C9 |
| Demand-driven memoization with ordered red-green dependency traces | Rust `query.md`/incremental guide; Blood warm store/query modules | C4.1/C4.2/C4.4, C7.1, C10.1 |
| Pass manager with validate-after-pass, deterministic before/after dumps, pre-monomorphization boundary | Rust `MirPass`/`run_optimization_passes`/mir-opt bless workflow | C7.1/C7.2/C7.4 |
| Capture-mode lattice, environment/function closure desugaring, standalone pattern matrix with witnesses | Rust `closure.md`, `rustc_pattern_analysis`; Blood second-class closure and guarded `catch` | C5.2 closures, C5.3 patterns, C3 workers |
| Concrete structured-concurrency ownership: lexical scope/join, linear tasks, moved-item returns from failed sends, lexical mutex leases, deterministic VM, explicit wasm turns | Blood `docs/guide/concurrency.md` | C3.1–C3.4 |
| Fast loop/tooling: replay tokens, seed ranges, traces, self-profile, baseline compare, package-local guides | Blood `compiler-workflow.md`; Rust test best practices/directives | C10.1–C10.4 |

### Cluster dependency and batch order

| Wave | Clusters | Dependency rationale |
| --- | --- | --- |
| W0 — shared foundations | Canonical schema/codec helper, shared layout/`FnAbi` descriptors and backend contract, generic dataflow framework with CFG borrow/move-drop migration, deterministic obligation engine | Pure shared modules with unit tests; unblock parallel C1/C3/C5/C6/C7/C8/C9 work and prevent duplicate rules |
| W1 — independent completeness | C8 owned-backend P1/P2/P3/P5/P7/P8/P9, C6 proof gaps, C9 ABI expansion, C10 tooling sweeps | Disjoint codegen/analysis surfaces; reuse W0 descriptors, contract checks, and existing helpers |
| W2 — type and module foundations | C1 traits/bounds, C4 module/linking/generic separate compilation, C5.3 pattern matrix, C5.4 custom-index decision | Need W0 obligation/dataflow/codec foundations and stable concrete HIR before cross-module/generic consumers |
| W3 — large surface additions | C2 meta levels 2–4, C3 structured concurrency/atomics/sync/floats, C5 closures, C7 optimizer/transaction activation | Depend on stable interfaces, W0 dataflow/obligation, typed IR atomics, legality/pass discipline, and measured baseline |
| W4 — rollout gates | C3 GPU directions, C10 self-hosting S7, S6 default flip | Depend on W1–W3 parity, measurements, and explicit recorded decisions |

### C1 — Traits, bounds, and generic completion

**Scope and prerequisites.** Complete Epic 4 beyond generic ADTs/functions:
nominal traits, explicit `impl Trait for Type` blocks, static bounds
`[T: Trait]`, method resolution through bounds, coherence/orphan checks,
cross-module trait/impl visibility, generic interface digests, and the
separate generic ABI decision. Existing generic structs/enums/functions/methods
and operator methods (D111/D122/D123/D126/D127) remain unchanged.

**Anchors.** `crates/compiler/src/ast.rs`, `parser.rs`, `resolve.rs`,
`hir.rs`, `mono.rs`, `borrow.rs`, `lower.rs`, `interp.rs`, `llvm_ir.rs`,
`x86_64.rs`, `abi.rs`, `crates/compiler/src/outline.rs` (or devtool outline
path), `crates/devtool/src/lib.rs` snapshots/audit.

**Proposed syntax and data model.**
- `trait Name:` contains `def method(self: ref Self, ...) -> Ret:` signatures
  only (no bodies, no fields); trait names are program-global like types and
  obey existing `pub`/visibility rules.
- `impl TraitName for TypeName:` contains method definitions matching the trait
  signatures exactly (arity, parameter modes, return type) and may contain no
  other items; impls are valid only in the trait's module or the type's module
  in the first coherence slice.
- Type parameter syntax becomes `[T: TraitA + TraitB]` on functions, methods,
  structs, enums, and associated functions; bounds are stored on `TypeParam`
  in AST and HIR.
- New HIR/AST records: `TraitDef { name, methods, module, visibility, span }`,
  `ImplBlock { trait_name, type_name, methods, module, span }`,
  `TypeParam { name, bounds }`, and `TraitMethodSig { name, receiver,
  params, ret_ty, span }`. Store `TraitId`/`ImplId` tables in resolver output;
  monomorphization checks each concrete type argument against all bounds after
  substitution and removes bounds from concrete HIR.
- Method resolution order: inherent methods on the concrete type first, then
  unique trait method from the bound set; two matching trait methods are an
  ambiguity diagnostic (reuse `E0004` with both trait names in the hint), and
  missing bound/method uses `E0004`; trait/impl visibility or orphan violations
  use `E0003`; generic ABI crossing stays `E0009`.
- Operator dispatch stays on `op_*`/`op_r*`/`op_i*` methods; trait satisfaction
  of operator names is not implied by this cluster without a separate decision.

**Reusable core.** Build one deterministic obligation engine (normalize,
select, satisfy, overlap/coherence check, canonical cache key, recursion-depth
budget) in a shared module before trait resolution. Reuse it for C1 bounds,
C3 shareability/discard predicates, and C5 closure capture-mode checks instead
of duplicating ad-hoc satisfiability logic.

**Ordered implementation steps.**
1. Add AST nodes, parser rules, formatter/outline rendering, and parser UI
   diagnostics for malformed trait/impl/bound syntax.
2. Resolve trait declarations and impl blocks: name uniqueness, module
   visibility, duplicate `(trait, type)` impls, orphan rule, method signature
   matching, and rejection of impls for primitive/built-in types until a
   coherence decision says otherwise.
3. Extend `mono.rs` instance collection/constraint checking to carry bounds
   through substitution; check each concrete instance against all bounds,
   report the instantiation chain and missing impl/bound on failure, and keep
   the existing depth/instance budgets.
4. Extend method call resolution for bounded parameters (`self`/`ref`/`mut ref`
   receiver modes) and for concrete trait-qualified calls if adopted in the
   decision; emit ordinary concrete calls in HIR (no dictionaries/runtime
   dispatch) and preserve evaluation order/borrow checking.
5. Extend module interfaces (C4) with public trait definitions and impl
   membership digests so cross-module bounds and coherence are deterministic;
   include template bodies only after the generic-linkage decision in C4.
6. Gate generic `export`/`extern`/ABI signatures behind the separate generic
   ABI decision: until then reject with `E0009` and keep concrete
   monomorphized user types accepted only where the existing ABI classifier
   accepts their shape.
7. Add UI diagnostics for duplicate/missing impls, orphan/visibility errors,
   wrong receiver/arity/return, ambiguous methods, and unsatisfiable bounds;
   add run/oracle/trace fixtures for static dispatch, moves/drops, and generics
   over traits; add module tests for trait/impl visibility and interface
   fingerprints; refresh outline/snapshots only for new syntax. Implemented in
   D391: trait signatures/`impl Trait for Type` blocks/`[T: A + B]` bounds,
   coherence/orphan/visibility/signature diagnostics, static bound dispatch
   rewritten during monomorphization with concrete-instance bound checks,
   interface v5 trait/impl/bound records, outline/map/show support, and
   run/oracle/trace/UI/unit coverage. Implemented in D392: generic trait method
   signatures, trait-qualified calls (`Trait.method(receiver, ...)` with
   optional explicit type arguments), generic impl targets
   (`impl[T: Trait] Trait for Type[T]:`) with recursive bound checking during
   monomorphization, generic impl-method dispatch, and interface v6
   trait/impl generic parameters with run/oracle/trace/UI/unit coverage.
   Remaining C1 item: the separate C9.4 generic ABI decision; trait/bound
   visibility and totals stay owned by the canonical docs above.

**Exit criteria.** Trait/bound syntax parses/formats/outlines; coherence and
bound failures are span-located with stable codes; static dispatch lowers to
ordinary concrete calls on interpreter/LLVM/owned; cross-module trait/impl
visibility and interface digests are deterministic; generic ABI remains
explicitly rejected until its decision; no existing snapshots change.

### C2 — Higher meta-programming levels 2–4 and expansion inspection

**Scope and prerequisites.** Complete Epic 5 beyond Level 1 constants: reflection
schema and derive expansion, a pure deterministic meta evaluator with typed
syntax values/hygiene/provenance, quote/splice declaration generation,
delimited syntax blocks, deterministic expansion inspection/caching, and the
measurement gate. Prerequisites: stable module interfaces (C4) and C1 generic
declaration identity.

**Anchors.** New `crates/compiler/src/meta.rs` (evaluator/schema/expansion),
`ast.rs`, `parser.rs`, `resolve.rs`, `hir.rs`, `lower.rs`, `interp.rs`,
`crates/devtool/src/lib.rs` (`octo-dev` inspection), `driver.rs` caches,
`crates/cli/tests/`.

**Proposed data model and syntax (first decision must adopt one concrete
spelling).**
- Attributes `@name` / `@name(args)` on top-level declarations and struct
  fields/enum variants; AST `Attribute { name, args, span }`.
- Closed versioned reflection schema: `DeclInfo`, `FieldInfo`, `VariantInfo`,
  `MethodInfo`, `AttrInfo` carrying names, types/spellings, visibility,
  spans, and declared attributes only (never private bodies). Schema version
  and field order are canonical and snapshot-tested.
- Meta evaluator uses a new pure IR/bytecode tree (`MetaExpr`) over
  `Int`/`Bool`/`Str`/list/tuple/record/syntax values with only pure builtins
  and declaration-metadata queries. Limits struct: `MetaLimits { steps,
  memory_cells, output_nodes, recursion_depth }`; exceeding a limit emits a
  diagnostic naming the limit and expansion stack.
- Typed syntax value domain `Syntax { kind, provenance, binders, spans }` with
  distinguish definition-site/call-site binders; quote creates values,
  splice inserts only at declaration positions (and later expression
  positions per separate decision). Hygienic fresh names derive from
  deterministic call-site/expansion counters; explicit capture uses a
  diagnosable form.
- Expansion pipeline order: parse → collect attributes/derive requests →
  run sealed meta evaluator with budgets/capabilities → produce ordinary AST
  declarations with dual provenance spans → resolve/typecheck normally →
  record deterministic expansion manifest. No compiler AST codegen hooks.
- Cache key: source digest + compiler/semantics version + prelude digest +
  evaluator/schema version + capability/limit configuration + declaration
  dependency digest; expansion output is identical on hit/miss and never
  required for correctness.

**Canonical schema reuse.** Define the reflection schema once through the W0
canonical schema/codec module so derive expansion, interface serialization,
cache keys, and `octo-dev` dumps share one ordered representation. Expansion
inspection (`octo-dev` manifest and expanded-source dump, repository-only)
must show call-site and quoted-origin spans before C2.3 measurement work.

**Ordered implementation steps.**
1. **C2.1 reflection + derive:** add attribute parsing/formatting/outline and
   schema types; implement derive collection and sealed expansion with node/
   recursion budgets; resolve/typecheck generated declarations normally; add
   `octo-dev` expansion manifest dump (repository-only, no public `octo` flag)
   and dual-span diagnostics (call site + quoted origin). D458 records the
   attribute syntax step only: `@name`/`@name(args)` parses, formats, and is
   outlined/shown on top-level declarations, struct fields, and enum variants
   while the resolver rejects every attribute with `E0001`; D459 adds the
   closed versioned reflection schema types and canonical encoding/digest for
   declarations, fields, variants, methods, and attributes (`octo-dev
   reflect <file>`, excluding bodies, constant values, and contract clauses).
   D520 extends attribute syntax to trait method signatures and impl methods
   while keeping resolver `E0001` rejection. Derive collection and sealed
   expansion remain pending in this step.
2. **C2.2 evaluator + quote/splice:** implement `meta.rs` pure evaluator and
   `Syntax` construction/splice, deterministic counters, capability checks for
   declaration metadata visibility, deep-clone/drop semantics for meta values
   where needed, and cache storage/validation using existing cache controls.
   If a native meta execution mode is ever added, require a differential
   interpreter/native mode that rejects mismatched outcomes (Blood
   `BLOOD_COMPTIME_DIFF` pattern); pure interpretation remains the default.
   D460 adds the pure evaluator foundation only: `MetaExpr`/`MetaValue`
   over scalar/list/tuple/record values with checked arithmetic,
   short-circuit booleans, branching, indexing/field access, structural
   equality, and deterministic `steps`/`memory_cells`/`output_nodes`/
   `recursion_depth` budgets whose errors include the limit name and eval
   stack; D461 adds capability-gated declaration-metadata queries
   (`MetaExpr::Decl` over `ReflectionSchema` with a closed field set and
   private-declaration capability, missing-context errors, and deterministic
   eval stacks). D462 adds arity/type-checked pure builtins
   (`MetaExpr::Builtin`: `len`, `abs`, `min`, `max`). D463 adds the typed
   `MetaSyntax { kind, provenance, binders, spans }` value domain with
   definition-site/call-site provenance and binders plus deterministic
   `MetaHygiene` fresh-name counters. D465 adds declaration-position splice
   validation (`MetaExpr::Splice`: `Decl`/`Field`/`Variant`/`Method` positions
   checking matching `MetaSyntaxKind`, with deterministic `SpliceMismatch`
   diagnostics). D466 adds deterministic hygienic binder renaming of syntax
   values (`MetaExpr::Hygiene`: per-evaluation `MetaHygiene` counters assign
   `Expansion(n)` provenance and fresh binder names without cross-expansion
   capture). D467 adds the versioned canonical expansion manifest
   (`octo-meta-manifest-v1`) over ordered declaration-position splice results
   with schema digest and content digest. D469 adds deterministic manifest
   validation against a reflection schema (`validate_against` with
   `SchemaDigestMismatch`/`PositionMismatch` diagnostics, schema digest checked
   before ordered position/kind checks). D470 adds manifest construction from
   ordered splice requests (`build_meta_expansion_manifest`) under one
   evaluator with schema context, shared hygiene counters, and cumulative
   budgets. D472 adds strict canonical record/value decoding
   (`CanonicalRecord::decode`/`CanonicalValue::decode` with deterministic
   offset diagnostics) as the wire-validation foundation for cached manifest
   artifacts. D473 adds canonical manifest decoding and file-backed manifest
   caching under the shared cache root (validated against the schema with
   corrupt/stale entries treated as misses). D475 adds canonical meta value
   encoding/decoding (`octo-meta-value-v1` for scalar/list/tuple/record/syntax
   values with strict structure diagnostics). D476 adds string conversion and
   search builtins (`to_str` for Int/Bool/Str, `contains` for two Str operands)
   with arity/type checks. D477 adds file-backed canonical meta value caching
   under the shared cache root with digest-keyed `meta-values/*.octo-value`
   entries and miss handling for missing/corrupt/digest-mismatched files.
   D479 adds canonical meta expression encoding/decoding (`octo-meta-expr-v1`)
   with digest-keyed cache material and strict structure diagnostics. D480 adds
   keyed meta evaluation caching (`octo-meta-eval-v1` records under
   `meta-evals/`) with expression/schema/limit keys and miss-triggered
   re-evaluation. D481 adds keyed expansion-manifest build caching
   (`octo-meta-manifest-build-v1` entries under `meta-manifest-builds/`)
   skipping evaluation on validated hits. D482 adds canonical reflection
   schema encoding/decoding (`octo-reflect-v1`) with strict structure
   diagnostics. D483 adds file-backed canonical reflection schema caching
   under the shared cache root with digest-keyed entries and miss handling.
   D484 adds `starts_with`/`ends_with` string predicate builtins.
   D486 adds `index_of`/`replace` string transform builtins.
   D488 adds `split`/`join` string builtins.
   D489 expands deterministic fuzzing from seventeen to eighteen families by
   adding the `booleans` generator covering boolean operators, short-circuit
   side effects, comparison chains, `if`/`elif`/`else` classification, and
   compound-condition loops across levels 0–3.
   D490 adds `trim`/`to_lower`/`to_upper` string normalization builtins.
   D491 expands deterministic fuzzing from eighteen to nineteen families by
   adding the `constants` generator covering top-level `const`
   integer/bool/string declarations, constant arithmetic, short-circuit
   constant evaluation, and constant-driven functions and loops across
   levels 0–3.
   D492 expands deterministic fuzzing from nineteen to twenty families by
   adding the `bindings` generator covering explicit typed and untyped `let`
   bindings, tuple and nested-tuple destructuring, local helper bindings, and
   affine string/list bindings across levels 0–3.
   D493 adds `field_names`/`variant_names`/`method_names` declaration-metadata
   queries.
   D494 adds `type_params`/`param_names`/`ret` declaration-metadata queries.
   D495 adds `ty`/`field_types`/`param_types`/`impl_trait`/`impl_target`
   declaration-metadata queries.
   D496 adds `attribute_args`/`variant_field_types` declaration-metadata
   queries.
   D497 adds `method_type_params`/`method_param_names`/`method_param_types`/
   `method_rets` declaration-metadata queries.
   D498 adds `repeat` and `is_empty` pure meta builtins.
   D499 adds `chars` and `parse_int` pure meta builtins.
   D500 adds the repository-only `octo-dev meta-eval` canonical expression
   inspection command.
   D501 adds `line`/`col`/`source` declaration-position metadata queries.
   D502 adds `field_attribute_names`/`field_attribute_args`/
   `variant_attribute_names`/`variant_attribute_args` member attribute queries.
   D503 adds `range` and `reverse` pure meta builtins.
   D504 adds `slice` and `concat` pure meta builtins.
   D505 extends `contains` and `index_of` builtins to `List` operands.
   D506 expands deterministic fuzzing from twenty to twenty-one families by
   adding the `comparisons` generator covering Int relational predicates,
   Bool/Str equality, custom operator-struct `op_eq`/`op_lt`, tuple equality
   and Int-tuple ordering, nested Int-tuple ordering, and vector lane-wise
   comparison masks across levels 0–3.
   D507 adds `sort` pure meta builtin.
   D508 extends `repeat` to `List` operands.
   D509 adds `sum` and `product` pure meta builtins.
   D510 adds `dedup` pure meta builtin.
   D511 adds `keys` and `values` pure meta builtins.
   D512 adds `flatten` pure meta builtin.
   D513 adds `zip` pure meta builtin.
   D514 adds `clamp` and `sign` pure meta builtins.
   D515 extends `slice` and `concat` to `Str` operands.
   D516 adds `first` and `last` pure meta builtins.
   D517 adds the repository-only `octo-dev meta-manifest` canonical
   splice-request manifest dump command.
   D518 expands deterministic fuzzing from twenty-one to twenty-two families
   by adding the `mixed` generator covering structs with `ref` methods and
   `mut ref` mutation, `List[Int]` loops, user enum shapes with patterns,
   `Option[Int]`, vectors in structs, tuple returns, `Result[Int, Str]`
   patterns, and lists of structs/enums across levels 0–3.
   D519 extends `starts_with` and `ends_with` to `List` operands.
   D521 adds `method_attribute_names` and `method_attribute_args`
   declaration-metadata queries.
   D522 adds `last_index_of` pure meta builtin.
   D523 adds `count` pure meta builtin.
   D524 adds `minimum` and `maximum` pure meta builtins.
   D525 expands deterministic fuzzing from twenty-two to twenty-three
   families by adding the `arithmetic` generator covering integer
   division/remainder tuples, mixed-precedence arithmetic, signed expressions
   with negative operands, ratio classification, bounded loop accumulation,
   and compound assignments across levels 0–3.
   D526 adds `trim_start` and `trim_end` pure meta builtins.
   D527 extends `replace` to `List` operands with structural from/to
   replacement.
   D528 extends `minimum` and `maximum` to homogeneous `Bool` and `Str` lists.
   D529 expands deterministic fuzzing from twenty-three to twenty-four
   families by adding the `lists` generator covering `List[Int]` literals,
   empty lists, length/indexing/loops, `mut ref` element writes, nested list
   rows, max-index scans, end swaps, row sums, list cloning, and `List[Str]`
   loops across levels 0–3.
   D530 extends `min` and `max` to `Bool` and `Str` operands.
   D531 adds `take` and `drop` pure meta builtins.
   D532 adds `has_key` and `get_or` pure meta builtins.
   D533 adds `minimum_index` and `maximum_index` pure meta builtins.
   D534 adds the `split_whitespace` pure meta builtin.
   D535 adds `is_digit` and `is_alpha` pure meta builtins.
   D536 expands deterministic fuzzing from twenty-four to twenty-five
   families by adding the `ownership` generator covering owned affine
   `List`/`Str` consumption, explicit `.clone()` before moves, move returns,
   affine struct/tuple parameters, reassignment drops, nested list clones, and
   branch-scoped moves across levels 0–3.
   D537 adds `chunks` and `windows` pure meta builtins.
   D538 adds the `find_all` pure meta builtin.
   D539 adds `pad_start` and `pad_end` pure meta builtins.
   D540 adds the `bytes` pure meta builtin.
   D541 adds the `from_bytes` pure meta builtin.
   D542 adds `field_lines`/`field_cols`/`variant_lines`/`variant_cols`/
   `method_lines`/`method_cols` member-position declaration-metadata queries.
   D543 adds `is_space` and `is_alnum` pure meta builtins.
   D544 adds `octo-dev meta-eval --cached` shared-cache evaluation with
   deterministic `cache:` hit/miss/disabled status output.
   D545 adds `compare` and `between` pure meta builtins.
   D546 expands deterministic fuzzing from twenty-five to twenty-six
   families by adding the `control` generator covering nested conditionals,
   early returns, while-loop guards with break/continue, method-level branch
   decisions, and counted predicate loops across levels 0–3.
   D547 adds `split_at` and `lines` pure meta builtins.
   D548 adds the `sort_desc` pure meta builtin.
   D549 adds `at` and `remove_at` pure meta builtins.
   D550 adds `is_sorted` and `is_sorted_desc` pure meta builtins.
   D551 adds `rotate_left` and `rotate_right` pure meta builtins.
   D552 adds `strip_prefix` and `strip_suffix` pure meta builtins.
   D553 adds the `enumerate` pure meta builtin.
   D554 adds the `transpose` pure meta builtin.
   D555 adds the `intersperse` pure meta builtin.
   D556 expands deterministic fuzzing from twenty-six to twenty-seven
   families by adding the `methods` generator covering ref/mut-ref struct
   methods, nested struct fields, method return values, and list-backed
   method aggregation across levels 0–3.
   D557 adds `ord` and `chr` pure meta builtins.
   D558 adds the `parse_bool` pure meta builtin.
   D560 adds `is_lower` and `is_upper` pure meta builtins.
   D562 adds the `is_ascii` pure meta builtin.
   D563 adds `gcd` and `lcm` pure meta builtins.
   D561 fixes guarded tuple-arm lowering to extract bindings only after its pattern tests pass.
   Quote/splice host expansion and compiler pipeline cache wiring remain
   pending.
3. **C2.3 delimited syntax blocks + measurement:** add bounded token-tree
   delimiter syntax to lexer/parser and splice positions; emit canonical
   expansion manifest; add a corpus measurement note/protocol for tokens
   (source + context + expansion + repair), first-pass correctness, and repair
   cost before expanding beyond declaration generation; record measurements in
   `docs/benchmarks.md` or `docs/research-notes.md`.
4. **C2.4 expression splicing/specialization (separate decision):** only start
   after the measurement gate; define proof-lite/interpreter-trace/caching
   effects and reject unsupported splice positions with stable diagnostics.

**Tests and exit criteria.** Meta unit tests for schema determinism, hygiene
(shadowing/capture), budget hits, recursion limits, and repeat determinism;
UI fixtures for malformed attributes/derive output/budget messages; run/oracle
fixtures where derived declarations execute under normal ownership semantics;
cache hit/miss output equivalence; formatter/outline stability; no existing
IR snapshots changed. C2.1/C2.2/C2.3 each need their own recorded decision.

### C3 — Structured concurrency, synchronization primitives, floats/tensors, and GPU gates

**Scope and prerequisites.** Complete Epic 6 beyond `parallel_map`: structured
parallel regions with disjoint chunk mutation, centralized shareability/capture
rules, atomics/fences in typed IR and runtime, `Mutex`/`Shared`/`Channel`
types, cancellation/nested-region decision, plus separate gated tracks for
floats/tensors and GPU Directions A/B/C. Prerequisites: W0 dataflow/shared
predicates and C7 plan/legality discipline with typed IR extensions for
atomics; structured regions start with existing named worker functions so C3
does not wait for C5 closures (closures join after C5.2 under the same capture
rules).

**Anchors.** `hir.rs`/`TypeDefs` (shareability predicate), `borrow.rs`,
`parser.rs`/`ast.rs` for structured region syntax, `lower.rs`, `mir.rs`,
`interp.rs`, `llvm_ir/ir.rs`, `llvm_ir.rs`, `x86_64.rs`, `target.rs`,
`crates/runtime/src/lib.rs` (or runtime modules), `llvm_version.rs`,
`driver.rs` cache keys, `crates/compiler/src/cfg.rs`.

**Ordered chunks.**
1. **C3.1 shareability/capture helpers + structured region.** Add centralized
   `ShareClass { Share, Move, ExclusiveChunk }` and `is_shareable(is_ref, ty)`
   helpers over `TypeDefs` (reuse copy/affine/drop classification), then a
   structured region HIR/MIR form (proposed syntax fixed by decision, e.g.
   `parallel for i in start..end:` with an explicit join and private locals)
   whose captures are immutable shared values, moved affine values, or
   checkably disjoint indexed chunks. Reject escaping tasks/refs, conflicting
   captures, implicit mutable sharing, and unsupported nested regions with
   `E0006` ownership/borrow diagnostics. Model scoped regions after Blood's
   concrete contract: lexical scope/join with linear task handles, `all`-like
   join-on-first-failure and `race`-like cancel-and-join, and explicit timeout
   cancellation tokens. Implemented in D448 (shared helpers only):
   `crates/compiler/src/share.rs` adds `ShareClass { Share, Move,
   ExclusiveChunk }`, `share_class(defs, ty)`, and `is_shareable(defs,
   is_ref, ty)` over `TypeDefs::is_copy` with unit tests (copy values `Share`,
   affine/owned values `Move`, immutable `ref` captures shareable, `None` and
   mutable captures not shareable; `ExclusiveChunk` reserved for region
   partition analysis); the structured region HIR/MIR form remains for later
   C3.1 slices. Interpreter executes deterministically in index order
   with virtual-time waits where applicable; native lowers to bounded existing
   worker pool; wasm rejects until C3.4 explicitly enables threads. Trap policy
   aborts the region deterministically with no detached workers.
2. **C3.2 atomics/fences.** Add typed IR atomic instructions (load/store/RMW/
   compare-exchange/fence with explicit ordering enum subset) and printer/
   verifier support; add target feature validation in `target.rs`; lower
   `Atomic[T]` methods over `Int`/`Bool`/supported vector lanes (unsupported
   widths/orderings diagnosed); implement synchronized runtime operations and
   memory ordering mapping per target; include feature/profile facts in cache
   keys; reject wasm atomics until shared-memory decision; add typed IR unit
   tests and interp/LLVM/owned synchronization fixtures.
3. **C3.3 `Mutex`/`Shared`/`Channel`.** Represent as prelude/runtime-owned
   types (or language intrinsics if decision says so) with handle ownership:
   `Mutex[T]` lease/guard cannot escape its lexical/call scope and releases on
   drop (lexical `with`-style borrow, re-entry/poison traps, unlock on failure);
   `Shared[T]` reference-counted with deterministic last-handle drop and a
   linear release path; `Channel[T]` carries owned values with explicit
   bounded/unbounded and close/send/receive ownership rules, and a failed send
   returns the moved item (`Full { item }` / `Closed { item }` pattern) so
   ownership is never lost. Extend borrow checker for guard/lease scopes and
   affine sends (including linear channel-item restrictions); runtime symbols
   synchronized under the existing pool; interpreter deterministic ordering;
   leak/drop tests; wasm rejects threading primitives.
4. **C3.4 nested/cancellation/wasm-thread decision.** Only after C3.1–C3.3
   evidence; define nested region semantics and structured cancellation (no
   detached futures), and separately decide wasm shared-memory/threads and
   host contract. Keep rejection explicit until decided. Decided in D412:
   stay deferred until C3.1–C3.3 exist; no nested/cancellation or wasm-thread
   semantics are added.
5. **C3.5 floats/tensors (separate decision).** Define IEEE-754 edge-case
   semantics, printing, equality/ordering/traps, interpreter behavior,
   LLVM/wasm/owned mapping, proof-lite treatment (`unknown` outside simple
   bounds), and any tensor shape syntax; add `Ty::Float`/`Ty::Tensor` only
   through centralized type helpers and add parser/checker/IR/backend fixtures;
   no floats before the decision. Decided in D412: floats and tensors stay
   deferred with no type, syntax, proof, or backend mapping.
6. **C3.6 GPU directions (design/scratch gates).** Direction A: write a
   device-model note over the existing integer/bool/vector/parallel_map subset
   (kernel roots, memory/transfer model, traps) and a design-only offload plan
   prototype reusing C7 recipes before any syntax/runtime; Direction B: keep
   scratch-only SoA analysis spike with measured end-to-end corpus gain
   (cold/incremental/batch, deterministic ordering) before any GPU dependency;
   Direction C: require residency boundary/determinism/replay/trace spec and
   caching design before any platform decision; none enters the default
   pipeline without its own decision. Decided in D412: Directions A/B/C stay
   design/scratch-only and deferred with no syntax, runtime, dependency, or
   pipeline entry.

### C4 — Module interfaces, linking, globs, and generic separate compilation

**Scope and prerequisites.** Complete Epic 7 beyond D129/D131–D135/D215/
D216/D218–D221: interface-driven cross-module linking and linker
consumption, cross-module generic instantiations/template linkage, glob/import
expansions and qualified type identity decision, persisted interface artifact
policy, and owned per-module artifacts (cross-reference C8 P7).

**Anchors.** `crates/compiler/src/interface.rs` (or current module-interface
module), `hir.rs`, `driver.rs`, `rust_crate.rs`, `crates/compiler/src/llvm_ir.rs`,
`x86_64.rs`, `crates/devtool/src/lib.rs`, cache/object code paths, parser/
resolve for import forms.

**Ordered chunks.**
1. **C4.1 interface artifact/linker consumption.** Use the W0 canonical
   schema/codec for the interface format (ordered tag/field encoding, canonical
   digest, version bump only on incompatible change); extend it with explicit
   sections for public traits/impls, generic templates (declaration parameter
   list + canonical body digest + public signatures), exported symbols, and
   contract clauses. Implement deterministic parse/validate and persisted
   artifact lookup in `driver.rs`; when a module object is reused, validate the
   interface artifact digest and imported-interface closure before linking.
   Add per-module query keys with ordered dependency traces and red-green hash
   reuse checks (mirroring Rust's try-mark-green and Blood's warm store) so
   unchanged modules skip recompilation without reading dependency order out
   of order. Add cache-hit/miss, read-order, and tampered-interface rejection
   tests; keep `--link` bypass rules and load-order determinism tests.
   Partially implemented in D395: persisted `iface-<key>` artifacts are
   canonical `octo-interface-artifact-v1` records with an embedded rendered
   interface, ordered imported-interface closure trace, and
   `schema::canonical_digest_128` digest; `dependency_trace`/`module_query_key`
   provide ordered dependency traces with cycle/missing detection; cache
   identity includes the ordered closure; module reuse requires the artifact
   to match the current interface and closure (missing/corrupted/digest/
   closure mismatches recompile only that module) with unit and CLI cache
   fixture coverage. Public traits/impls/bounds, symbols, and contract clauses
   already appear in interface v6; generic template body digests and
   interface consumption for linking remain for C4.1/C4.2. Decided in D413:
   interfaces stay cache/fingerprint and `iface-<key>` artifact-validation
   metadata and are not consumed for linking; generic template bodies,
   template body digests, and proof-summary sections stay out of interfaces,
   while source builds and whole-program monomorphization remain canonical.
2. **C4.2 cross-module generic instantiation/linkage.** Choose and record one
   linkage rule (proposed: consumers emit concrete instances with canonical
   `octo_fn_m<len>_<module>_<name>`-style mangling and link-time deduplication
   via weak/linkonce symbols for native; wasm object/archive counterpart),
   then extend interfaces to carry template bodies/digests, collect instance
   symbols across module objects in the driver, detect collisions, and make
   executable/library/wasm/crate cache keys include all instantiated object
   keys. Weak/linkonce emission and linker consumption must be accepted on LLVM
   and owned native paths (and the wasm object counterpart) with duplicate-
   symbol rejection tests; until decided, generic declarations crossing
   separate object modules stay whole-program fallback or explicit rejection
   with no duplicate strong symbols. Decided in D412: choose the whole-program
   monomorphization fallback; the template's defining module owns each
   concrete instance symbol and emits its body, callers declare/call that
   symbol with no duplicate strong symbols across module objects, and
   interfaces carry no generic template bodies/digests or weak/linkonce
   deduplication. Source-free interface-only generic instantiation stays gated
   on a future interface-consumption-for-linking decision; the LLVM/owned
   module-cache integration test pins object ownership and reuse. Decided in
   D413: close the interface-consumption/template-digest question by keeping
   interfaces cache-only; generic body edits stay fingerprint-neutral when
   public signatures/contracts are unchanged, and no source-free instantiation
   or interface linker input is added.
3. **C4.3 globs and module/type qualification decision.** If adopted, add
   `import "path" as *`-style glob syntax only with deterministic sorted
   expansion, non-transitive visibility, collision diagnostics, and interface
   fingerprint ordering; decide whether user type names become module-qualified
   (current program-global rule stays unless decided) and update mangling/
   interfaces/tests in one slice. Decided in D409: glob syntax stays rejected
   with an explicit parser `E0001` diagnostic and user type names stay
   program-global/unqualified; no interface/mangling change.
4. **C4.4 cross-module proof summaries.** Once interfaces carry canonical
   `requires`/`ensures` and proof summaries, define summary eligibility across
   module boundaries (only proved summaries or explicit interface entries,
   cycle detection, provenance) and implement consumer-side instantiation in
   `prove.rs` with imported-summary fixtures. No trusted/declared assumptions
   without a separate decision.
5. **C4.5 owned module artifacts.** Implement owned per-module assembly/object
   emission and interface-keyed caches for multi-module native builds/libraries
   per C8 P7; preserve single-module whole-program path.

### C5 — Closures, remaining patterns, custom-index policy, and CFG consumer migration

**Scope and prerequisites.** Complete Epic 8 beyond tuples/guards/custom
index D128: second-class closures, remaining pattern surface (tuple parameter
patterns/`let`, or-patterns, enum guards, enum patterns in tuples, reference
patterns), explicit custom-index projection policy, and migrating an actual
consumer to the CFG analysis view. Prerequisites: C1 type/ownership helper
centralization, C4 interface visibility, CFG view D130/D209/D210/D214 already
available.

**Anchors.** `ast.rs`, `parser.rs`, `resolve.rs`, `hir.rs`, `borrow.rs`,
`lower.rs`, `mir.rs`, `interp.rs`, `llvm_ir.rs`, `x86_64.rs`, `cfg.rs`,
`prove.rs`, `docs` formatter/outline paths.

**Ordered chunks.**
1. **C5.1 shared dataflow and CFG borrow/move-drop migration.** Build a generic
   fixed-point dataflow framework over `cfg.rs` (lattice/join, forward and
   backward direction, statement/terminator and per-edge transfer effects,
   entry values, convergence checks, and reusable result cursors). Express
   liveness, move/drop availability, and part of borrow/path analysis as
   transfer functions; migrate one analysis consumer (proposed: borrow/
   move-drop validation or proof-lite branch/loop path analysis) to consume
   CFG block/edge facts. Run it differentially against the existing structured
   traversal over the full run/oracle/prove corpus, gate on exact agreement,
   then make it the sole implementation for that analysis with fallback removed
   only after parity tests. Add CFG unit tests for discovered discrepancies;
   no change to default IR/interpreter output. This chunk is a prerequisite
   for C3.1/C5.2/C6.2/C7.2 and lands before new ownership-heavy syntax.
   Implemented in D454 (partial): `dataflow.rs` adds the `MustSet`
   meet-semilattice, `dominators(successors, entry)`, and
   `iterate(initial, transfer)`; `Cfg::dominators`, the machine-IR verifier
   dominators, and the borrow checker's while/for/for-list fixed points use
   those shared helpers with unchanged results and diagnostics. Remaining
   C5.1 work is migrating a borrow/proof-lite consumer onto CFG block/edge
   facts with differential parity.
2. **C5.2 non-escaping second-class closures.** Proposed surface: typed
   closure expression syntax containing parameter names/types, return type,
   and a block/expression body (spelling fixed by decision); capture set is
   inferred or explicitly listed, limited to immediate call-scope use. Add
   `Ty::Closure { params, ret, captures }` or a canonical structural function
   type in HIR; represent values as stack environment/value + code pointer,
   no heap allocation, no escape into return/storage/globals, no C/wasm
   `extern` boundary. Implemented in D449 (shared lattice only):
   `crates/compiler/src/share.rs` adds `CaptureMode { Shared, Mutable, Move }`
   with strongest-wins `join` (`Shared < Mutable < Move`) and
   `capture_mode(defs, ty, is_mut, by_value)` (mutating uses `Mutable`,
   by-value affine/owned captures `Move`, copy values and immutable borrows
   `Shared`, `None` no mode) with unit tests; closure syntax/lowering remains
   for later C5.2 slices. Compute capture modes through a shared capture lattice
   (read/shared, write/mut, move) reused by C3 workers and C1 callables;
   enforce capture modes (`Copy` value, affine move, call-scoped `ref`/`mut
   ref`, no borrowed escape); lower closures to an environment struct plus
   ordinary function with an explicit environment parameter and preserve
   evaluation order/drops; interpreter/LLVM/owned parity; structured
   `parallel_map`/region workers may accept closures after shareability rules
   in C3.1. Add capture/move/borrow diagnostics and formatter/outline support.
   Escaping/closure-in-struct/dyn dispatch stays rejected until separate
   decisions.
3. **C5.3 pattern completeness.** First factor pattern reachability,
   exhaustiveness, and usefulness into a standalone matrix analysis module with
   witness-producing diagnostics and its own unit corpus (Rust
   `rustc_pattern_analysis` shape), separate from lowering. Then add
   or-patterns (nested alternatives over existing literal/enum/tuple patterns),
   enum match guards (reuse cloned-scrutinee guard lowering from D217), tuple
   parameter/`let` patterns (only irrefutable patterns with fresh-local/
   whole-tuple ownership rules), enum patterns nested inside tuple patterns
   with matrix flattening, and reference patterns only if a recorded decision
   defines non-escaping binding semantics. Lower through existing hidden-
   local/`If`/`Destructure`/`Match` forms; reject partial affine moves unless
   explicitly decided; add UI matrix diagnostics and run/oracle/trace fixtures
   for each form. Implemented in D383: standalone `pattern.rs` usefulness
   matrix with `PatternTypes`, deterministic witness diagnostics, and tuple
   `|` or-patterns with identical-binding validation and coverage.
   Implemented in D384: enum/Option/Result match guards through cloned field
   locals and scoped `If` chains, and regular-function tuple parameter
   patterns through hidden parameter locals plus body-prologue `Destructure`
   (clauses and ABI signatures reject them). Implemented in D385: enum/
   Option/Result [`|` alternatives with per-variant expansion and binding name/
   position/type compatibility checks, explicit parser rejection of reference
   patterns, and the C5.4 decision to keep projections/compound/swap/parallel
   custom-index targets rejected without adding `op_index_get_ref`. Remaining
   gated C5.3 forms: partial affine moves.
   D389 adds explicit `let name [: Type] = expr` fresh-local bindings and
   `let (p1, p2, ...) = expr` tuple patterns (D206 rules), rejecting `let _`
   and shadowing; D206 destructuring remains available. Implemented in D390:
   enum/Option/Result variant patterns nested inside tuple patterns with
   discriminant tests, synthesized per-slot payload extraction, variant-aware
   `E0007` witnesses, and or-pattern merging; partial affine moves and
   reference patterns remain the only gated C5.3 forms.
4. **C5.4 custom-index extension decision.** Keep projections/compound/swap/
   parallel targets rejected unless a place-returning protocol decision exists;
   if adopted, define a non-escaping method protocol (`op_index_get_ref` with
   call-scoped borrow or a new place form), evaluation/borrow/trap rules,
   proof-lite behavior, and backend lowering, then extend resolver/lower/tests
   in one slice. Do not silently widen D128 assignment over values. Decided in
   D385: keep projections, compound assignment targets, and swap/parallel
   targets rejected; D128 value-returning `op_index_get`/`op_index_set`
   desugaring stays the only custom-index protocol (no `op_index_get_ref` or
   new place form until a concrete non-escaping consumer and borrowing/trap
   design are recorded).
5. **C5.5 CFG codegen/interpreter migration gate (separate decision).** Only
   if measurements justify it; requires byte-level snapshot migration,
   interpreter parity, proof updates, and a recorded decision. Decided in
   D412: structured MIR remains the canonical executable/interpreter form and
   typed CFG views stay analysis-only; no migration is authorized.

### C6 — Proof-lite remaining precision, loop invariants, cross-module summaries

**Scope and prerequisites.** Complete Epic 9 recorded gaps: deeper/symbolic
write precision and larger literal shapes, remaining nested enum writes,
loop invariant base/step obligations with mutated-locals havoc, broader enum
equality/discriminant reasoning, interface-backed cross-module summaries,
bounded interval/divisibility arithmetic extensions, and integration with
optimizer/check elimination (C7) while preserving D032 strip strictness.
Prerequisites: the W0/C5.1 dataflow engine for loop-region facts, and
verification-token discipline from C7 so proved facts cannot be assumed
without a rule.

**Anchors.** `crates/compiler/src/prove.rs` (symbolic environment, fragment
registry, summary tables, budgets), `hir.rs`/`lower.rs` contract/clause
metadata, `interface.rs` (C4), `tests/prove/`, `octo-dev` legality evidence.

**Ordered chunks.**
1. **C6.1 symbolic write/read completion.** Add conditional partition
   representation for conflicting symbolic list-element keys (completed case
   lines) with cube/DNF budget accounting; extend literal-backed exact
   selection to larger lists under deterministic node budgets; support
   nested-list enum writes and additional aggregate leaf shapes where shape
   compatibility can be validated; keep shape mismatches, out-of-bounds
   ragged writes, and opaque content out of fragment. Add positive/negative
   prove fixtures and soundness regressions for every new rule. Implemented
   in D396: symbolic literal selection accepts up to 128 items per list under
   a shared 256-node literal-tree budget (over-cap/over-budget selections stay
   `unknown`), nested-list known-variant enum writes have positive/negative
   fixture coverage, and DNF budget exhaustion returns `unknown` without
   stderr debug output. Implemented in D398: conflicting parameter-backed
   symbolic and constant list keys update possibly aliasing entries to fresh
   piecewise conditional symbols (`key == new_index => new_value` /
   `key != new_index => old_value`), constant and symbolic reads select
   through those partitions, cached reads are invalidated on writes, vector
   leaves support conditional equality, and partitioned lists are rejected
   from summary export. Implemented in D400: shape-backed parameter/nested
   list symbols participate in piecewise conditional equality (equal element
   shapes relate lengths and constant slots written on either side), so
   conflicting nested outer keys over inner constant slots, struct-field
   lists, and depth-3 nested lists partition with positive/negative/unknown
   fixture coverage while inner havoc, symbolic-write, or partitioned lists
   and unwritten slots stay conservative. Implemented in D410: fixed-lane
   vector literals are selectable aggregate leaves in literal selection
   (`literal_selectable_budget` charges lanes against the shared node budget,
   shape validation/merging requires exact lane arity, `fresh_literal_like`/
   `fresh_literal_union` recurse lane-by-lane, and conditional lane equality
   covers list/vector reads and symbolic list-element/lane writes plus nested
   lists, struct fields, and enum payloads), with positive/negative/unknown
   fixture coverage. Every currently modeled `Sym` aggregate shape is
   selectable; opaque, parameter-backed, over-budget, or shape-mismatched
   leaves remain out of fragment.
2. **C6.2 loop invariants and summary preservation.** Implement explicit
   invariant base/entry and step/preservation obligation checking in
   `prove.rs` using CFG loop regions and the C5.1 dataflow engine; havoc locals
   mutated by calls/operators/`mut ref` arguments in both conditions and
   bodies; keep missing or out-of-fragment invariants `unknown`; add invariant
   fixtures with calls, nested loops, and mutated aggregates; never unroll/
   claim without a rule. Add a zero-search witness replay path for accepted
   loop/arith obligations (Blood witness-checker pattern) and structured
   `unknown` reason codes plus prover-idiom hints (ordered `requires`, early
   bounds, short-circuit `&&`) instead of silently dropping out-of-fragment
   facts. Document provable idioms alongside negative fixtures. Implemented
   in D387: each unknown cause maps to a deterministic deduplicated hint via
   `ClauseProvenance::hints()`/`ClauseReport::hints()`, rendered only on
   unknown legality evidence lines, with a proved-idiom fixture. Implemented
   in D414: every accepted proof-lite obligation mints a zero-search
   `ProofWitness` (unit-propagation contradiction, structural DNF certificate
   with pruned-cube certificates, final-cube linear or integer-split
   infeasibility proofs, or Boolean branch tree) and replays it before
   reporting `proved`, failing closed to `unknown` on mint/replay failure;
   replay performs only syntactic normalization/subsumption with
   checked arithmetic and never calls solver search. The
   `loop_nested_mutated` prove fixture pins nested-loop call/aggregate
   invariants and conservative missing-inner-fact/entry failures; explicit
   loop invariants remain required with no unrolling or automatic
   strengthening.
3. **C6.3 enum equality/discriminant refinement.** Extend concrete
   discriminant/tag reasoning and equality implications beyond current
   payload-cache cases, preserving no-injectivity assumptions beyond runtime
   representation; add negative tests that must stay `unknown`/`failed`.
   Implemented in D386: branch paths seed the function's `requires`
   assumptions, unknown-variant matches execute the unique feasible variant
   arm under the current path (falling back to per-arm splits otherwise), and
   payload-exact same-variant equality refines payloads while tag-only,
   arbitrary, and opaque comparisons keep no-injectivity.
4. **C6.4 cross-module summaries.** Consume C4 interface contract/summary
   entries with provenance and cycle detection; only proved or recorded
   interface summaries become assumptions; add cross-module fixtures for
   pass-through, calls with effects, recursion cycles, and rejected unproved
   `ensures`; keep trust/declared assumption mode undecided. Decided in
   D411: source builds use whole-program HIR summary eligibility across
   module boundaries (proved `ensures` only, exact return/`mut ref` summary
   transfer, cyclic summaries `unknown`), pinned by the multi-module
   `cross_module_proof_summaries` fixture; interface proof-summary entries and
   source-free summary consumption stay gated on an interface-linking
   decision, with no trusted/declared assumption mode. Decided in D413:
   interfaces remain cache-only (not linker input) and carry no proof-summary
   section, so D411's whole-program cross-module summary eligibility is the
   canonical rule.
5. **C6.5 bounded arithmetic extensions.** Add interval/divisibility facts for
   remaining variable-divisor/overflow cases only where the bounded solver
   proves them; document budget/pruning rules and add soundness tests against
   false-proved shortcuts; never expand into an unbounded SMT substitute. Any
   external SMT differential check stays an offline transfer-function oracle
   in scratch, never a CI or compiler dependency; BIR/proof-lite has no
   `assume`/bypass flag. Implemented in D388: constant-divisor `/` and `%`
   share quotient/remainder pairs and add a bounded carry decomposition for
   linear combinations of pair terms (divisor magnitude `2..=64`, up to 16
   terms), proving parity/divisibility/quotient-sum congruence while keeping
   wrong parity/remainder claims `failed` and leaving larger shapes on the
   existing model.
6. **C6.6 proof/optimizer check integration.** Expose proved-check facts to
   C7 transaction passes; stripping still requires explicit D032 mode and must
   remove only `proved` checks; add differential tests that stripped and
   unstripped behavior agree where proof claims hold. Implemented in D401:
   proof-lite mints the opaque `ProvedCheckFacts` token (function, symbol,
   span, text, provenance; private construction) consumed by D032
   `strip_proved_check_facts`/`strip_proved_checks`, and the new interpreter/
   LLVM/owned stripped-vs-unstripped behavior test covers proved claims;
   actual C7 transaction pass wiring remains with C7.1/C7.2 activation.

### C7 — Vectorization planning and optimizer activation (V1–V3 / S5)

**Scope and prerequisites.** Wire the standalone legality/plan/optimizer
prototypes (`legality.rs`, `plan.rs`, `optimizer.rs`) into real pipeline
transactions under recorded decisions: recipe emission tied to lowering,
measured cost tables, transactional apply/validate/score/commit/revert over
MIR, opt-in pass selection (simplification, DCE, candidate inlining,
proof-lite check elimination, vector/parallel plan selection), and V3
predication revisit gate. Prerequisites: W0 dataflow/verification helpers and
C5.1 CFG facts. No default transform changes without a decision.

**Anchors.** `crates/compiler/src/legality.rs`, `plan.rs`, `optimizer.rs`,
`machine_ir.rs`, `mir.rs`, `cfg.rs`, `prove.rs`, `target.rs`, `driver.rs`,
`crates/devtool/src/lib.rs` (`octo-dev legality`/`plans`), `docs/benchmarks.md`.

**Ordered chunks.**
1. **C7.1 pass framework, pipeline wiring, and report stability.** Define a
   deterministic pass-manager contract (named pass objects, explicit pass list
   and order, validate-after-pass hook, before/after MIR/CFG/machine-IR dump
   and repair of expected dumps only through a repository `octo-dev` bless
   path, no manual snapshot editing). Promote legality/plan modules from
   standalone/devtool transport into driver-owned analysis queries keyed by
   profile/target and memoized with canonical keys; keep default dump formats
   deterministic; add corpus snapshots and ensure zero default IR/code changes.
   Passes and consumers require a verifier-minted token (opaque `Verified*`
   type) and have no bypass flag. Implemented in D402/D403: driver-owned
   `query::AnalysisQueries` memoizes legality/plan (and proof-evidence) results
   under canonical `octo-query-v1:<kind>:<target>:<opt>/<cpu>:<digest>` keys,
   and `octo-dev` legality/evidence/plans report through that session with
   unchanged output and default IR/code; `pass::PassManager` defines named
   passes in explicit order, verify-after-pass minting of opaque
   `VerifiedProgram` tokens with no bypass, `PassContext` carrying only
   proof-lite-minted `ProvedCheckFacts`, deterministic before/after MIR/CFG/
   machine-IR dumps, and `octo-dev pass-dump [--bless]` with `tests/pass`
   corpus snapshots. Default pipeline IR/code remains unchanged; pipeline
   wiring and transactional optimizer activation remain under C7.2/C7.3.
2. **C7.2 real MIR transactional apply/revert.** Replace prototype stages with
   MIR transactions over one candidate region: deterministic change log,
   clone/validate via MIR/CFG/machine-IR verifiers, re-run legality/proof
   checks, validate trap/drop/move/order invariants, score against recorded
   benchmark cost inputs, and atomically commit or revert by existing reason
   codes (`selection-disabled`, `legality-rejected`, `cost-unknown`,
   `threshold-missing`, `scoreboard-miss`, `validation-failed`). Only
   verifier-minted modules/passes may enter the transaction. Add failure
   injection/idempotence tests. Implemented in D404: transactions begin only
   from `pass::VerifiedProgram`, apply named `MirPass` steps through
   `PassContext`, re-verify after each pass, record deterministic change-log
   spans/changed flags, strengthen MIR verification (locals, callees, checks,
   CFG/liveness/move-state shapes), validate metadata/function identity,
   candidate-region isolation, trap/drop/move/order invariants, re-run
   legality and proved-fact check-integrity checks, and revert atomically on
   every failure/budget miss with failure-injection/idempotence tests. The
   machine-IR verification view stays unavailable until a canonical MIR
   lowering exists (D274/D403); automatic selection and concrete recipe
   transforms remain with C7.3/C7.4.
3. **C7.3 recipe emission + cost inputs.** Implement each recipe's emitter
   alongside its cost estimator for existing legal alternatives (vector
   widths/shapes over D114–D120, `parallel_map` worker/chunking over D115/
   D121, scalar form), record target-profile facts/tables in `target.rs`, and
   add measured before/after runtime/code-size/debug-info baselines before any
   threshold or selection. Implemented in D407: `TargetProfile::facts()`
   declares vector/parallel/debug target facts, every vector recipe carries an
   `llvm-vector`/`interpreter-lanes`/native `scalar-form` emitter and every
   `parallel_map` recipe carries a `native-pthreads`/`sequential-parallel`/
   `wasm-sequential` emitter tied to actual lowering types/symbols, cost
   inputs consume the target facts with `target.rs` provenance, and
   `docs/benchmarks.md` records measured runtime/code-size/debug-info
   baselines; `chosen` stays `None` and no threshold, selection, or default
   pipeline change is introduced.
4. **C7.4 opt-in pass activation.** Decide pass list/order and opt-in surface
   (likely repository/dev flag or explicit profile after UX decision); start
   with safe simplification/DCE/proof-guided check elimination, require
   snapshot and differential parity tests, and keep `--opt` default snapshots
   unchanged unless the decision changes them. Evaluate whether each pass runs
   on pre-monomorphization generic MIR (so all concrete instances benefit) or
   only post-mono, recording the boundary; keep evaluation order and trap/drop
   semantics explicit. Implemented in D406: the repository opt-in order is
   `constant-folding`, `dead-code-elimination`, `proved-check-elimination`
   over post-monomorphization MIR (resolver monomorphizes before lowering),
   with an explicit ordered `--mir-passes <list>` surface on `emit`/`build`/
   `run`, stderr reporting, no default pass selection or `--opt` snapshot
   change, conservative trap/drop/effect preservation, refreshed `tests/pass`
   snapshots, and interpreter/LLVM/owned differential parity tests; recipe
   emitters, measured cost thresholds, and automatic selection remain under
   C7.3/later work.
5. **C7.5 V3 predication gate.** Revisit masks/EVL only with a concrete legal
   candidate or measured workload; define one IR-boundary representation,
   `llvm_version.rs` feature gate, interpreter/proof semantics, and
   diagnostics in a recorded decision; otherwise keep D279 deferral. Decided
   in D409: keep the D279 deferral; D272/D407 measurements show no legal
   predicate-mask/EVL candidate or measured workload, so no syntax, IR
   representation, feature gate, or semantics is added.

### C8 — Owned x86-64 backend completeness (P1–P12 execution view)

**Scope and prerequisites.** Execute every item under “Pending for
completeness” in §13 as larger chunks, reusing centralized `abi.rs` shape
descriptors, D375 host/bridge test helpers, and owned/LLVM differential
fixtures. Prerequisites: the W0 shared layout/`FnAbi` descriptors and backend
contract; owned lowering must consume them instead of growing local layout
rules. Detailed item definitions and acceptance criteria live in §13; this is
the worker execution breakdown.

**Anchors.** `crates/compiler/src/x86_64.rs`, `abi.rs`, `machine_ir.rs`,
`driver.rs`, `target.rs`, `crates/cli/src/main.rs`, `crates/cli/tests/backend.rs`,
`crates/runtime/`, `crates/devtool/tests/devtool.rs`.

**Worker chunks.**
1. **C8.1 frame/layout capacity (P1/P2).** Split the owned emitter into
   layout/frame, ABI/wrapper, and instruction-emission modules on the W0
   layout/`FnAbi` descriptors (Blood `codegen/layout.blood` + `FnAbi` and
   `Emit`/`FnEmit` split). Replace fixed `SCRATCH_STRIDE` assumptions in
   `payload_qwords`, `struct_layout`, `tuple_elem_qwords`, `tuple_layout`,
   `enum_info_from_variants`, `emit_function` frame math, `scratch_slot`,
   `list_temp_slot`, `conv_temp_base`, and `enum_temp_base` with computed
   per-function layout/scratch/conv/enum/staging sizes derived from
   type/locals/temp demand; add SysV stack argument/return lowering in
   call/entry paths and widen parameter-count limits; measure frame sizes and
   add determinism/large-aggregate fixtures. Add golden emitted-byte tests
   that stay unchanged when refactoring paths. Keep 64-bit costs and
   addressing safe; reject only truly unrepresentable sizes with stable
   labels.
2. **C8.2 C ABI and Rust profile expansion for owned (P3/P4/C9).** Extend the
   shared `abi.rs`/`FnAbi` descriptors (not owned-local copies) for general
   structs/enums/tuples/vectors and nested lists/options/results; implement
   wrapper/extern conversion/normalization in `x86_64.rs` mirroring LLVM;
   extend pinned Rust profile only after its decision; share host/bridge
   fixtures via `host_runtime`/`compile_host_exe`/`compile_bridge_cdylib`;
   add wasm fixtures where the shape crosses wasm. Represent ABI modes and
   policies with typed enums, not boolean parameters. D415 covers fixed-width
   scalar vector values and list elements in the shared descriptors, owned
   x86-64 conversions, and wasm exports with LLVM/owned parity; D416 extends
   scalar user structs to arbitrary non-empty `Int`/`Bool` field counts for
   standalone/list values with shared SysV memory placement for wide rows;
   D417 extends scalar structural tuples to arbitrary arities of at least two
   `Int`/`Bool` elements with shared `%T.CTuple<N>` rows and SysV memory
   placement for three-or-more-element tuples while keeping two-element-only
   `Option`/`Result` payloads; D418 extends scalar user enums to any number
   of `Int`/`Bool` fields per variant for standalone/list values with shared
   `%T.CEnum_<Name>` rows and SysV memory placement for multi-field enums;
   D419 widens `Option`/`Result` payload values and list rows over any-width
   scalar user enums with per-shape widened rows and shared SysV memory
   placement; D420 widens `Option`/`Result` payload values and list rows over
   any-width scalar user structs and any-arity scalar structural tuples with
   per-shape widened rows and shared SysV memory placement; D421 widens
   `Option`/`Result` payload values and list rows over scalar vectors
   `Vector[Int|Bool, N]` (`1..=16`) with per-shape widened rows and shared
   SysV memory placement; D422 raises the shared direct nested
   scalar/affine-string `Option` chain C-ABI depth bound from 31 to 63 with
   depth-63 unit/backend coverage and wasm depth-32 fixtures; D423 admits
   recursively nested scalar structural tuples in standalone, list-element,
   and `Option`/`Result` payload/row C-ABI positions by flattening each tuple
   to its scalar leaves and widening nested-tuple payload rows by leaf count;
   D424 admits `Result` C-ABI values and list rows that mix plain `Int`/`Bool`
   sides with enum-shaped scalar sides, using two-word plain side rows and
   `%T.CResultEnum_<OkTag>_<ErrTag>` widened rows; D425 admits recursively
   nested safe enum-shaped scalar `Option`/`Result` compositions over nested
   scalar option chains and plain scalars as standalone values and list rows
   with recursive per-side widths and recursively tagged named rows; D426
   admits affine user structs with `Int`/`Bool`/`Str` fields and at least one
   `Str` field as standalone values and list rows with `%T.CStructAffine_<Name>`
   memory rows, shared SysV placement, and LLVM/owned/wasm conversions;
   D427 extends that classification, row layout, and conversion to
   affine-struct `Option`/`Result` values and list rows; D428 extends it to
   affine structural tuples with `Int`/`Bool`/`Str` leaves and at least one
   `Str` leaf as standalone values, list elements, and `Option`/`Result`
   payload values and list rows with `%T.CTupleAffine<W>` and widened
   `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` rows, shared
   SysV memory placement, and LLVM/owned/wasm conversions; D429 extends the
   same classification, row sizing, ownership transfer/cloning, and list-row
   conversion to `Option`/`Result` values and list rows over affine-payload
   user enums, including mixed scalar/affine-enum and plain `Int`/`Bool`
   `Result` sides; D430 extends mixed plain `Int`/`Bool` and scalar/affine
   user-struct `Result` sides to standalone values and list rows with
   two-word plain side rows, `Bool` normalization, padding/zeroing, and
   LLVM/owned/wasm conversions; D431 generalizes affine-payload user enum
   variants to any number of `Int`/`Bool`/`Str` fields with flattened
   per-field C rows (`%T.CEnumAffine_<Name>` when wider than three words),
   widened `Option`/`Result` payload rows, and LLVM/owned/wasm conversions;
   D432 admits nested enum-shaped `Option`/`Result` compositions over plain
   `Int`/`Bool`, scalar-payload user enums, and affine-payload user enums as
   standalone values and list rows with recursive per-side widths,
   recursively tagged named rows, and LLVM/owned/wasm conversions; D433
   extends those nested compositions to scalar/affine user structs and
   structural tuples as standalone values and list rows with recursive
   per-side widths, struct/tuple-tagged named rows, affine struct/tuple
   ownership and branching, and LLVM/owned/wasm conversions; D434 extends
   those nested compositions to fixed-width scalar vector leaves as
   standalone values and list rows with vector-tagged named rows, vector lane
   conversion with `Bool` normalization and padding zeroing, and
   LLVM/owned/wasm conversions; D435 extends scalar user structs to nested
   scalar user struct, scalar structural tuple, and fixed-width scalar vector
   fields flattened to one C word per scalar leaf with leaf-count C rows,
   SysV placement, and recursive leaf conversion across LLVM/owned/wasm; D436
   extends scalar-payload user enums to nested scalar user struct, scalar
   structural tuple, and fixed-width scalar vector variant fields flattened to
   one C word per scalar leaf with leaf-count rows, SysV placement, and
   recursive field conversion across LLVM/owned/wasm; D437 extends
   affine-payload user enums to nested scalar user struct, scalar structural
   tuple, and fixed-width scalar vector variant fields alongside `Str` fields
   flattened to one C word per scalar leaf with leaf-count rows, SysV
   placement, and recursive field conversion across LLVM/owned/wasm.
3. **C8.3 profiles, targets, modules, native tests (P5–P8).** Forward
   `TargetProfile::clang_flags()` through owned assembly exe/library/link/
   rust-crate paths in `driver.rs` and remove owned profile gates in
   `crates/cli/src/main.rs`, keeping rejected spellings/cache isolation;
   implement owned per-module object emission/cache keys matching LLVM module
   identities; add owned native test runner contract after its decision; keep
   wasm32 owned rejection until a target decision. D397 adds `octo test
   --native` per-test native executables with interpreter-parity output on
   LLVM and owned.
4. **C8.4 language edges and observability (P9/P11).** Use the differential
   corpus/fuzzer to enumerate reachable residual labels (`rvalue-*`,
   `assign-*`, `compound-*`, `match`, `destructure`, `for-list`, `expr-*`,
   `callee`, `call-target`), close each real gap with fixtures, and document
   unreachable invariants. Define one debug-info/trace contract shared by
   LLVM and owned (source lines, locals, struct fields, build id; Blood
   `--symbols` shape) before S6 and add an end-to-end debug-info test corpus,
   not only IR snapshots. Decided in D409: the contract is the shared
   source-located runtime error/contract message
   `<source>:<line>:<col>: runtime error: <description>` plus toolchain
   symbols, pinned by `trap.rs` unit tests and run-corpus `expected.stderr`
   parity across interpreter/LLVM/owned; DWARF line tables, `.loc` records,
   local/struct debug info, and build-id artifacts remain deferred until an
   S6 flip decision, and `octo trace` stays interpreter-only. P9 residual
   labels stay explicit rejection paths per D399.
5. **C8.5 optimizer/rollout (P10/P12).** Keep optimizer selection disabled
   until C7 transactions/cost decisions; then share legality/plan passes with
   owned emission; complete three-way fuzzing/benchmarks, S6 default flip
   decision, and S7 self-hosting prerequisites after W1–W3 parity. Decided in
   D412: automatic selection, cost thresholds, and default pipeline transforms
   stay disabled; only the explicit D406 `--mir-passes` opt-in is active.

### C9 — Cross-backend ABI and Rust interop completion

**Scope and prerequisites.** Expand LLVM/wasm/owned C ABI and Rust ABI
together so shape classification stays single-source in `abi.rs`: general
aggregate structs/enums/tuples/vectors as standalone/list/option/result
values and extern/export parameters/returns, SysV stack argument/return
budgets, nested option/result depth beyond the current affine cap, expanded
pinned Rust ABI profile, generic-instantiation ABI decision, and generated
Rust crate/host-runtime parity. Owned implementation work is C8.2; this cluster
owns the shared classifier, layout/`FnAbi` descriptors, LLVM/wasm mappings,
and fixture matrix; no backend-local ABI rules or boolean mode flags.

**Anchors.** `crates/compiler/src/abi.rs`, `llvm_ir.rs`, `x86_64.rs`,
`resolve.rs` (ABI diagnostics/hints), `driver.rs`, `rust_crate.rs`,
`tests/wasm/{library.octo,host.mjs,expected.*}`, `crates/cli/tests/{backend,wasm,m0}.rs`,
`docs/design.md` ABI section, `crates/devtool` snapshots/counts.

**Worker chunks.**
1. **C9.1 classify and map general aggregate families.** Extend
   `CAbiClass`/descriptors and shared layout/`FnAbi` for arbitrary-field
   structs/enums, arbitrary structural tuples, fixed vectors, and nested
   lists/options/results over them; define C layout/normalization/nested
   ownership per family once; update resolver hints and `E0009` messages; add
   LLVM/wasm/owned differential fixtures in matched groups (classifier unit
   tests + backend round-trips). D415 implements fixed-width scalar vectors
   `Vector[Int|Bool, N]` (`1..=16`) as standalone extern/export values and
   recursive C-ABI list elements, with LLVM/owned/wasm mappings and
   classifier/backend tests; other vector element types, out-of-range lanes,
   `Option`/`Result` over vectors, and Rust-ABI vectors stay rejected. D416
   upgrades scalar user structs with arbitrary non-empty `Int`/`Bool` field
   counts as standalone extern/export values and recursive C-ABI list
   elements, using `%T.CStruct_<Name>` rows of `max(2, field_count)` words and
   SysV `byval`/hidden-`sret` placement for three-or-more-field structs;
   one-/two-field structs remain the only `Option`/`Result` payloads. D417
   upgrades scalar structural tuples to any arity of at least two
   `Int`/`Bool` elements as standalone extern/export values and recursive
   C-ABI list elements, using `%T.CTuple<N>` rows of one word per element and
   SysV `byval`/hidden-`sret` placement for three-or-more-element tuples;
   exactly-two-element tuples remain the only `Option`/`Result` payloads.
   D418 upgrades scalar user enums with any number of `Int`/`Bool` fields
   per variant as standalone extern/export values and recursive C-ABI list
   elements, using `%T.CEnum_<Name>` rows of `(1 + max_fields).max(2)` words
   and SysV `byval`/hidden-`sret` placement for multi-field enums; D419
   extends `Option`/`Result` payload values and recursive list rows to
   any-width scalar user enums with `%T.COptionEnum_<Name>`/
   `%T.CResultEnum_<Ok>_<Err>` rows of `1 + max(payload C words)` words and
   shared SysV memory placement; D420 extends `Option`/`Result` payload
   values and recursive list rows to any-width scalar user structs and
   any-arity scalar structural tuples with
   `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>`/
   `%T.COptionTuple_<N>`/`%T.CResultTuple_<Ok>_<Err>` rows of
   `1 + max(payload C words)` words and shared SysV memory placement; D421
   extends `Option`/`Result` payload values and recursive list rows to
   fixed-width scalar vectors `Vector[Int|Bool, N]` (`1..=16`) with
   `%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` rows of
   `1 + max(payload C words)` words and shared SysV memory placement; D422
   raises the shared direct nested scalar/affine-string `Option` chain C-ABI
   depth bound from 31 to 63 (`MAX_NESTED_OPTION_CHAIN_DEPTH`), updating
   boundary acceptance/rejection tests and wasm depth-32 fixtures; D423
   admits recursively nested scalar structural tuples in standalone,
   list-element, and `Option`/`Result` payload/row C-ABI positions by
   flattening each tuple to its scalar leaves and widening nested-tuple
   payload rows by leaf count; D424 admits mixed plain `Int`/`Bool` and
   enum-shaped scalar `Result` C-ABI values and list rows with two-word
   plain side rows, `%T.CResultEnum_<OkTag>_<ErrTag>` widened named rows, and
   shared `abi.rs` SysV placement; D425 extends `abi.rs`/LLVM/owned/wasm
   classification, recursion, and row normalization to nested safe
   enum-shaped scalar `Option`/`Result` compositions; D426 adds shared
   affine user-struct classification/width/passing descriptors and admits
   `Int`/`Bool`/`Str` structs with at least one `Str` field as standalone and
   list-element C-ABI values across `abi.rs`/LLVM/owned/wasm; D427 extends
   shared `abi.rs`/LLVM/owned/wasm classification, row sizing, ownership
   transfer/cloning, and list-row conversion to `Option`/`Result` values and
   rows over affine user structs; D428 extends the same classification,
   `%T.CTupleAffine<W>` row layout, widened tuple-payload rows, ownership
   transfer/cloning, and list-row conversion to affine structural tuples
   with `Int`/`Bool`/`Str` leaves and at least one `Str` leaf; D429 extends
   the same `Option`/`Result` payload/row classification, row sizing,
   ownership transfer/cloning, and list-row conversion to affine-payload
   user enums, including mixed scalar/affine-enum and plain `Int`/`Bool`
   `Result` sides; D430 extends those mixed plain `Int`/`Bool` and
   scalar/affine user-struct `Result` sides to standalone values and list
   rows with two-word plain sides, `Bool` normalization, padding/zeroing, and
   LLVM/owned/wasm conversions; D431 generalizes affine-payload user enum
   variants to any number of `Int`/`Bool`/`Str` fields with flattened
   per-field C rows and widened `Option`/`Result` payload rows across
   LLVM/owned/wasm; D432 admits nested enum-shaped `Option`/`Result`
   compositions over nested scalar option chains, plain scalars, and
   scalar/affine-payload user enums with recursive width/tag/ownership
   handling across LLVM/owned/wasm; D433 extends those nested compositions
   to scalar/affine user structs and structural tuples with struct/tuple C
   rows, recursive width/tag/ownership handling, and generic owned
   struct/tuple-side conversions across LLVM/owned/wasm; D434 extends those
   nested compositions to fixed-width scalar vector leaves with vector-tagged
   named rows, vector lane conversion with `Bool` normalization and padding
   zeroing, and generic owned vector-side conversion across LLVM/owned/wasm;
   D435 extends scalar user structs to nested scalar user struct, scalar
   structural tuple, and fixed-width scalar vector fields flattened to one C
   word per scalar leaf with leaf-count rows, SysV placement, and recursive
   leaf conversion across LLVM/owned/wasm; D436 extends scalar-payload user
   enums to nested scalar user struct, scalar structural tuple, and fixed-width
   scalar vector variant fields flattened to one C word per scalar leaf with
   leaf-count rows, SysV placement, and recursive field conversion across
   LLVM/owned/wasm; D437 extends affine-payload user enums to nested scalar
   user struct, scalar structural tuple, and fixed-width scalar vector variant
   fields alongside `Str` fields flattened to one C word per scalar leaf with
   leaf-count rows, SysV placement, and recursive field conversion across
   LLVM/owned/wasm; D438 extends affine user structs to nested scalar user
   struct, scalar structural tuple, and fixed-width scalar vector fields
   alongside `Str` fields flattened to one C word per scalar leaf with
   leaf-count rows, SysV placement, and recursive field conversion across
   LLVM/owned/wasm; D439 extends affine structural tuples to nested scalar
   user struct, scalar structural tuple, and fixed-width scalar vector elements
   alongside `Str` elements flattened to one C word per scalar leaf with
   leaf-count rows, shared SysV memory placement, and recursive element
   conversion across LLVM/owned/wasm; D440 extends affine user structs to
   affine structural tuple fields alongside scalar aggregate and `Str` fields
   with `Str` leaf transfer/cloning, widened struct row words, and recursive
   tuple conversion across LLVM/owned/wasm; D441 extends affine-payload user
   enums to affine structural tuple variant fields alongside scalar aggregate
   and `Str` fields with `Str` leaf transfer/cloning, widened enum row words,
   and recursive tuple conversion across LLVM/owned/wasm; D442 extends affine
   user structs and affine-payload user enums to nested affine user struct and
   affine-payload user enum fields alongside scalar aggregate, affine tuple,
   and `Str` fields with recursive struct/enum row words and conversion across
   LLVM/owned/wasm; D443 extends affine structural tuples to nested affine user
   struct and affine-payload user enum elements alongside scalar aggregate,
   affine tuple, and `Str` elements with recursive struct/enum row words and
   conversion across LLVM/owned/wasm; D444 extends affine user structs,
   affine-payload user enums, and affine structural tuples to scalar-payload
   user enum fields/elements with scalar-enum row words, tag/`Bool`
   normalization, and zeroed inactive words across LLVM/owned/wasm; D445
   admits fixed-width scalar vectors as elements of scalar structural tuples
   (standalone values, list elements, and `Option`/`Result` payloads and rows
   over those payloads) with lane-count row widths, vector C-row helpers, and
   `Bool` lane normalization across LLVM/owned/wasm; D446 admits scalar user
   structs as elements of scalar structural tuples (standalone values, list
   elements, and `Option`/`Result` payloads and rows over those payloads) with
   flattened struct leaf widths, struct C-row conversion, and `Bool` leaf
   normalization across LLVM/owned/wasm; D447 admits scalar-payload user
   enums as scalar user struct fields, scalar structural tuple elements, and
   scalar-payload user enum variant fields (including `Option`/`Result`
   payloads and list rows over those shapes) with embedded `1 + max_fields`
   leaf widths, enum-aware normalization, and scalar aggregate conversion
   across LLVM/owned/wasm.; D452 extends those
   nested enum-shaped compositions to direct `Str` and `Option[Str]` sides
   such as `Option[Option[Result[Str, Str]]]`,
   `Option[Option[Result[Int, Str]]]`,
   `Option[Option[Result[Option[Str], Str]]]`,
   `Option[Result[Option[Str], Int]]`, and
   `Option[Result[Result[Int, Str], Result[Int, Str]]]`, including list rows,
   with canonical nested `Str`/`Option[Str]` row layouts and recursive
   widths across LLVM/owned/wasm; D453 lifts the dedicated-class restriction
   so direct `Str` sides in generic `Result` pairs and depth-two-through-
   sixty-three affine `Str` option-chain sides compose inside generic
   `EnumOption`/`EnumResult` rows (for example
   `Option[Result[Option[Option[Str]], Str]]`,
   `Result[Option[Option[Str]], Option[Option[Str]]]`,
   `Option[Option[Result[Option[Option[Option[Str]]], Int]]]`,
   `Result[Shape, Str]`, `Result[Rec, Str]`, and
   `Result[Vector[Int, 4], Str]`), including list rows, with single-path
   nested `Option` `None` construction and linear conversion across
   LLVM/owned/wasm; D455 admits `Option[List[T]]` composite sides over
   C-ABI-safe list elements such as `Result[Option[List[Int]], Str]`,
   `Option[Result[Option[List[Int]], Str]]`,
   `Result[Option[Str], Option[List[Int]]]`, and
   `Result[Option[List[Str]], Option[List[Str]]]`, including list rows, with
   two-word list payloads, recursive affine-side/list emission, active-side
   LLVM enum conversion, and owned list-depth threading; D456 extends list
   composite sides to bare `List[T]` over C-ABI-safe list elements such as
   `Result[List[Int], Str]`, `Result[List[Str], List[Int]]`,
   `Option[Result[List[Int], Str]]`, `Result[Option[Str], List[Int]]`, and
   `Option[Result[List[Str], Option[List[Int]]]]`, including list rows, with
   two-word list payloads and owned/LLVM/wasm parity.
2. **C9.2 widen parameter/return budgets across backends.** Add SysV stack
   argument/return handling through shared `FnAbi` descriptors in LLVM and
   owned wrappers/calls, keep wasm flattening consistent, and remove
   artificial slot limits only with deterministic fixtured shapes; cache
   keys/interfaces unaffected by ABI unless declared types change. Implemented
   in D393 for C export/extern argument placement: `abi.rs` owns the shared
   SysV GP/stack planner, owned x86-64 and LLVM wrappers/calls consume it
   (LLVM emits stack-placed aggregates as `byval`), signatures beyond the six
   GP slots are accepted unless stack bytes exceed the signed 32-bit
   displacement, and wide export/extern differential fixtures cover scalar,
   `Bool`, mixed `Str`, stack `Option[Str]`, and `sret` shapes. The pinned
   Rust ABI profile stays six-slot; deeper/general aggregate families remain
   C9.1/C9.5 work.
3. **C9.3 Rust ABI profile expansion.** After an explicit profile decision,
   extend `export "Rust"`/generated crate host ABI to newly approved shapes
   (lists/aggregates/owned/borrowed strings/returns), update
   `rust_crate.rs` host wrappers/build.rs, add Rust-host compile/run fixtures
   and ownership/normalization tests on both backends. Decided in D412: keep
   the pinned profile and explicit rejections; no expansion is authorized.
4. **C9.4 generic ABI/export decision.** Only after C1 traits/generics
   stable; specify symbol ownership, instantiation transport, monomorphized
   name mangling across modules, and C/Rust boundary rules; until then keep
   `E0009` rejection. Update `docs/design.md`, `abi.rs`, wrappers, interfaces,
   and fixtures in one decision slice. Decided in D409: keep `E0009` rejection
   until concrete-instance transport/linkage (C4.2) and general aggregate
   families (C9.1) are decided; `generic_export` and `generic_adt_abi` pin the
   rejection, with no mangling/interface/wrapper change.
5. **C9.5 wasm fixture maintenance.** For every accepted family, add wasm
   export metadata/host checks and refresh `expected.ll`/`expected.stdout`
   through the documented tooling; keep C-export counts in the generated
   handover counts block only. D415 adds `wasm_vec4_sum`, `wasm_vec4_make`,
   `wasm_vec_b2_norm`, and `wasm_vec_rows_echo` exports with host checks and
   refreshed snapshots; D416 adds `wasm_struct4_next`, `wasm_struct4_make`,
   `wasm_struct4_rows_echo`, and `wasm_struct4_rows_make` exports for
   four-field scalar structs with host checks and refreshed snapshots; D417
   adds `wasm_tuple3_next`, `wasm_tuple3_make`, `wasm_tuple4_make`,
   `wasm_tuple4_rows_echo`, and `wasm_tuple3_rows_make` exports for
   three- and four-element scalar tuples with host checks and refreshed
   snapshots; D418 adds `wasm_wide_next`, `wasm_wide_make`,
   `wasm_wide_rows_echo`, and `wasm_wide_rows_make` exports for multi-field
   scalar user enums with host checks and refreshed snapshots; D419 adds
   `wasm_wide_opt_echo`, `wasm_wide_opt_make`, `wasm_wide_opt_none`,
   `wasm_wide_res_echo`, `wasm_wide_res_ok`, `wasm_wide_res_err`,
   `wasm_wide_opt_rows_echo`, `wasm_wide_opt_rows_make`,
   `wasm_wide_res_rows_echo`, and `wasm_wide_res_rows_make` exports for
   wide scalar user-enum `Option`/`Result` values and list rows with host
   checks and refreshed snapshots; D420 adds `wasm_wstruct_opt_echo`,
   `wasm_wstruct_opt_make`, `wasm_wstruct_opt_none`, `wasm_wstruct_res_echo`,
   `wasm_wstruct_res_ok`, `wasm_wstruct_res_err`, `wasm_wstruct_opt_rows_echo`,
   `wasm_wstruct_opt_rows_make`, `wasm_wstruct_res_rows_echo`,
   `wasm_wstruct_res_rows_make`, `wasm_wtuple_opt_echo`, `wasm_wtuple_opt_make`,
   `wasm_wtuple_opt_none`, `wasm_wtuple_res_echo`, `wasm_wtuple_res_ok`,
   `wasm_wtuple_res_err`, `wasm_wtuple_opt_rows_echo`,
   `wasm_wtuple_opt_rows_make`, `wasm_wtuple_res_rows_echo`, and
   `wasm_wtuple_res_rows_make` exports for wide scalar struct and structural
   tuple `Option`/`Result` values and list rows with host checks and
   refreshed snapshots; D421 adds `wasm_vopt_echo`, `wasm_vopt_make`,
   `wasm_vopt_none`, `wasm_vbool_echo`, `wasm_vbool_none`, `wasm_vres_echo`,
   `wasm_vres_ok`, `wasm_vres_err`, `wasm_vres11_echo`, `wasm_vres11_ok`,
   `wasm_vres11_err`, `wasm_vopt_rows_echo`, `wasm_vopt_rows_make`,
   `wasm_vbool_rows_echo`, `wasm_vbool_rows_make`, `wasm_vres_rows_echo`,
   `wasm_vres_rows_make`, `wasm_vres11_rows_echo`, and `wasm_vres11_rows_make`
   exports for scalar-vector `Option`/`Result` values and list rows with host
   checks and refreshed snapshots; D422 adds `wasm_opt32_echo` and
   `wasm_opt32_rows_echo` exports for depth-32 nested scalar `Option` values
   and 33-word list rows with host checks and refreshed snapshots; D423 adds
   `wasm_ntup_echo`, `wasm_ntup_make`, `wasm_ntup_rows_echo`,
   `wasm_ntup_rows_make`, `wasm_ntup_opt_echo`, `wasm_ntup_opt_make`,
   `wasm_ntup_opt_none`, `wasm_ntup_res_echo`, `wasm_ntup_res_ok`,
   `wasm_ntup_res_err`, `wasm_ntup_opt_rows_echo`, `wasm_ntup_opt_rows_make`,
   `wasm_ntup_res_rows_echo`, and `wasm_ntup_res_rows_make` exports for
   nested scalar structural-tuple values, `Option`/`Result` payloads, and
   list rows with host checks and refreshed snapshots; D424 adds
   `wasm_mixed_res_echo`, `wasm_mixed_res_ok`, `wasm_mixed_res_none`,
   `wasm_mixed_res_err`, `wasm_mixed_wide_echo`, `wasm_mixed_wide_ok`,
   `wasm_mixed_wide_err`, `wasm_mixed_wide_err_false`,
   `wasm_mixed_int_wide_echo`, `wasm_mixed_int_wide_ok`,
   `wasm_mixed_int_wide_err`, `wasm_mixed_wide_rows_echo`,
   `wasm_mixed_wide_rows_make`, `wasm_mixed_int_rows_echo`,
   `wasm_mixed_int_rows_make`, `wasm_mixed_res_rows_echo`, and
   `wasm_mixed_res_rows_make` exports for mixed plain/enum-shaped scalar
   `Result` values and list rows with host checks and refreshed snapshots;
   D425 adds `wasm_nested_res_opt2_echo`, `wasm_nested_res_opt2_some`,
   `wasm_nested_res_opt2_none_inner`, `wasm_nested_res_opt2_err`,
   `wasm_nested_opt_res_echo`, `wasm_nested_opt_res_ok`,
   `wasm_nested_opt_res_err`, `wasm_nested_opt_res_none`,
   `wasm_nested_opt_over_res_echo`, `wasm_nested_opt_over_res_ok`,
   `wasm_nested_opt_over_res_none`, `wasm_nested_res_res_echo`,
   `wasm_nested_res_res_okerr`, `wasm_nested_opt2_result_echo`,
   `wasm_nested_opt2_result_some`, `wasm_nested_opt2_result_some_err`,
   `wasm_nested_bool_echo`, `wasm_nested_bool_ok`, `wasm_nested_bool_err`,
   `wasm_nested_res_opt2_rows_echo`, `wasm_nested_res_opt2_rows_make`,
   `wasm_nested_opt_res_rows_echo`, `wasm_nested_opt_res_rows_make`,
   `wasm_nested_opt_over_res_rows_echo`,
   `wasm_nested_opt_over_res_rows_make`,
   `wasm_nested_opt2_result_rows_echo`, and
   `wasm_nested_opt2_result_rows_make` exports for nested enum-shaped scalar
   `Option`/`Result` values and list rows with host checks and refreshed
   snapshots; D426 adds `wasm_rec_echo`, `wasm_rec_make`, `wasm_rec_lit`,
   `wasm_rec_len`, `wasm_rec_rows_echo`, `wasm_rec_rows_make`, and
   `wasm_rec_rows_sum` exports for affine user-struct values and list rows
   with host checks and refreshed snapshots; D427 adds
   `wasm_rec_opt_echo`, `wasm_rec_opt_make`, `wasm_rec_opt_none`,
   `wasm_rec_res_echo`, `wasm_rec_res_make`, `wasm_rec_opt_rows_echo`,
   `wasm_rec_opt_rows_make`, `wasm_rec_res_rows_echo`, and
   `wasm_rec_res_rows_make` exports for affine-struct `Option`/`Result`
   values and list rows with host checks and refreshed snapshots; D428 adds
   `wasm_tup_echo`, `wasm_tup_make`, `wasm_tup_lit`,
   `wasm_tup_nested_echo`, `wasm_tup_rows_echo`, `wasm_tup_rows_make`,
   `wasm_tup_sum`, `wasm_tup_opt_echo`, `wasm_tup_opt_make`,
   `wasm_tup_opt_lit`, `wasm_tup_opt_rows_echo`, `wasm_tup_opt_rows_make`,
   `wasm_tup_res_echo`, `wasm_tup_res_make`, `wasm_tup_res_rows_echo`, and
   `wasm_tup_res_rows_make` exports for affine structural tuple values,
   `Option`/`Result` payloads, and list rows with host checks and refreshed
   snapshots; D429 adds `wasm_payload_opt_echo`, `wasm_payload_opt_make`,
   `wasm_payload_opt_lit`, `wasm_payload_res_echo`, `wasm_payload_res_make`,
   `wasm_payload_res_lit`, `wasm_payload_res_rev_echo`,
   `wasm_payload_res_rev_make`, `wasm_payload_res_mixed_echo`,
   `wasm_payload_res_bool_echo`, `wasm_payload_opt_rows_echo`,
   `wasm_payload_opt_rows_make`, `wasm_payload_res_rows_echo`,
   `wasm_payload_res_rows_make`, `wasm_payload_res_rev_rows_echo`, and
   `wasm_payload_res_mixed_rows_echo` exports for affine user-enum
   `Option`/`Result` payload values and list rows with host checks and
   refreshed snapshots; D430 adds `wasm_mixed_struct_echo`,
   `wasm_mixed_struct_ok`, `wasm_mixed_struct_err`,
   `wasm_mixed_struct_big_echo`, `wasm_mixed_struct_big_ok`,
   `wasm_mixed_struct_big_err`, `wasm_mixed_struct_int_big_echo`,
   `wasm_mixed_struct_int_big_ok`, `wasm_mixed_struct_int_big_err`,
   `wasm_mixed_struct_aff_echo`, `wasm_mixed_struct_aff_make`,
   `wasm_mixed_struct_aff_rev_echo`, `wasm_mixed_struct_aff_rev_make`,
   `wasm_mixed_struct_small_rows_echo`, `wasm_mixed_struct_small_rows_make`,
   `wasm_mixed_struct_big_rows_echo`, `wasm_mixed_struct_big_rows_make`,
   `wasm_mixed_struct_aff_rows_echo`, and `wasm_mixed_struct_aff_rows_make`
   exports for mixed plain/user-struct `Result` values and list rows with
   host checks and refreshed snapshots; D431 adds `wasm_mf_val_echo`,
   `wasm_mf_val_pair`, `wasm_mf_val_wide`, `wasm_mf_val_empty`,
   `wasm_mf_opt_echo`, `wasm_mf_opt_some`, `wasm_mf_opt_none`,
   `wasm_mf_res_echo`, `wasm_mf_res_ok`, `wasm_mf_res_err`,
   `wasm_mf_rows_echo`, and `wasm_mf_rows_make` exports for multi-field
   affine-payload user enum values, `Option`/`Result` payloads, and list
   rows with host checks and refreshed snapshots; D432 adds
   `wasm_nested_oo_echo`, `wasm_nested_oo_make_some`,
   `wasm_nested_oo_make_nested_none`, `wasm_nested_oo_make_none`,
   `wasm_nested_rop_echo`, `wasm_nested_rop_make_ok`,
   `wasm_nested_rop_make_err`, `wasm_nested_os_echo`,
   `wasm_nested_os_make_some`, `wasm_nested_os_make_none`,
   `wasm_nested_ru_echo`, `wasm_nested_ru_make_ok`,
   `wasm_nested_ru_make_err`, `wasm_nested_oo_rows_echo`,
   `wasm_nested_oo_rows_make`, `wasm_nested_rop_rows_echo`,
   `wasm_nested_rop_rows_make`, `wasm_nested_ru_rows_echo`, and
   `wasm_nested_ru_rows_make` exports for nested enum-shaped `Option`/`Result`
   compositions over user enums; D433 adds `wasm_nested_struct_oo_echo`,
   `wasm_nested_struct_oo_make_some`,
   `wasm_nested_struct_oo_make_nested_none`,
   `wasm_nested_struct_oo_make_none`,
   `wasm_nested_struct_rop_small_echo`,
   `wasm_nested_struct_rop_small_make_ok`,
   `wasm_nested_struct_rop_small_make_ok_none`,
   `wasm_nested_struct_rop_small_make_err`, `wasm_nested_struct_atup_echo`,
   `wasm_nested_struct_atup_make_ok`, `wasm_nested_struct_atup_make_err`,
   `wasm_nested_struct_deep_echo`, `wasm_nested_struct_deep_make_ok`,
   `wasm_nested_struct_deep_make_err`, `wasm_nested_struct_deep_make_none`,
   `wasm_nested_struct_oo_rows_echo`, `wasm_nested_struct_oo_rows_make`,
   `wasm_nested_struct_rop_rows_echo`, `wasm_nested_struct_rop_rows_make`,
   `wasm_nested_struct_atup_rows_echo`, and
   `wasm_nested_struct_atup_rows_make` exports for nested enum-shaped
   `Option`/`Result` compositions over scalar/affine user structs and
   structural tuples; D434 adds `wasm_nested_vec_oo_echo`,
   `wasm_nested_vec_oo_make_some`, `wasm_nested_vec_oo_make_nested_none`,
   `wasm_nested_vec_oo_make_none`, `wasm_nested_vec_rop_echo`,
   `wasm_nested_vec_rop_make_ok`, `wasm_nested_vec_rop_make_ok_none`,
   `wasm_nested_vec_rop_make_err`, `wasm_nested_vec_deep_echo`,
   `wasm_nested_vec_deep_make_ok`, `wasm_nested_vec_deep_make_err`,
   `wasm_nested_vec_deep_make_none`, `wasm_nested_vec_aff_echo`,
   `wasm_nested_vec_aff_make_ok`, `wasm_nested_vec_aff_make_err`,
   `wasm_nested_vec_oo_rows_echo`, `wasm_nested_vec_oo_rows_make`,
   `wasm_nested_vec_rop_rows_echo`, and `wasm_nested_vec_rop_rows_make`
   exports for nested enum-shaped `Option`/`Result` compositions over
   fixed-width scalar vectors with host checks and refreshed snapshots; D435
   adds `wasm_struct_nested_echo`, `wasm_struct_nested_make`,
   `wasm_struct_nested_sum`, `wasm_struct_nested_opt_echo`,
   `wasm_struct_nested_opt_make`, `wasm_struct_nested_opt_none`,
   `wasm_struct_nested_rows_echo`, `wasm_struct_nested_rows_make`,
   `wasm_struct_nested_one_echo`, `wasm_struct_nested_one_make`,
   `wasm_struct_nested_one_opt_echo`, `wasm_struct_nested_two_echo`,
   `wasm_struct_nested_two_make`, `wasm_struct_nested_bools_echo`,
   `wasm_struct_nested_bools_opt_echo`, and
   `wasm_struct_nested_bools_rows_echo` exports for scalar user structs with
   nested scalar struct, tuple, and vector fields with host checks and
   refreshed snapshots; D436 adds `wasm_enum_nested_echo`,
   `wasm_enum_nested_make_big`, `wasm_enum_nested_make_flat`,
   `wasm_enum_nested_desc`, `wasm_enum_nested_opt_echo`,
   `wasm_enum_nested_opt_make_some`, `wasm_enum_nested_opt_make_none`,
   `wasm_enum_nested_rows_echo`, `wasm_enum_nested_rows_make`,
   `wasm_enum_nested_opt_rows_echo`, `wasm_enum_nested_narrow_echo`, and
   `wasm_enum_nested_narrow_make` exports for scalar-payload user enums with
   nested scalar struct, tuple, and vector variant fields with host checks and
   refreshed snapshots; D437 adds `wasm_aff_enum_nested_echo`,
   `wasm_aff_enum_nested_make_big`, `wasm_aff_enum_nested_make_flat`,
   `wasm_aff_enum_nested_desc`, `wasm_aff_enum_nested_opt_echo`,
   `wasm_aff_enum_nested_opt_make_some`,
   `wasm_aff_enum_nested_opt_make_none`, `wasm_aff_enum_nested_res_echo`,
   `wasm_aff_enum_nested_res_make_ok`, `wasm_aff_enum_nested_rows_echo`,
   `wasm_aff_enum_nested_rows_make`, and `wasm_aff_enum_nested_opt_rows_echo`
   exports for affine-payload user enums with nested scalar struct, tuple, and
   vector fields alongside `Str` fields with host checks and refreshed
   snapshots; D438 adds `wasm_aff_struct_nested_echo`,
   `wasm_aff_struct_nested_make_big`, `wasm_aff_struct_nested_make_nest`,
   `wasm_aff_struct_nested_desc`, `wasm_aff_struct_nested_opt_echo`,
   `wasm_aff_struct_nested_opt_make_some`,
   `wasm_aff_struct_nested_opt_make_none`,
   `wasm_aff_struct_nested_res_echo`, `wasm_aff_struct_nested_res_make_ok`,
   `wasm_aff_struct_nested_rows_echo`, `wasm_aff_struct_nested_rows_make`,
   and `wasm_aff_struct_nested_opt_rows_echo` exports for affine user structs
   with nested scalar struct, tuple, and vector fields alongside `Str` fields
   with host checks and refreshed snapshots; D439 adds
   `wasm_aff_tuple_nested_nest_echo`, `wasm_aff_tuple_nested_nest_make`,
   `wasm_aff_tuple_nested_stup_echo`, `wasm_aff_tuple_nested_stup_make`,
   `wasm_aff_tuple_nested_vec_echo`, `wasm_aff_tuple_nested_vec_make`,
   `wasm_aff_tuple_nested_nested_echo`, `wasm_aff_tuple_nested_nested_make`,
   `wasm_aff_tuple_nested_big_echo`, `wasm_aff_tuple_nested_big_make`,
   `wasm_aff_tuple_nested_desc`, `wasm_aff_tuple_nested_opt_echo`,
   `wasm_aff_tuple_nested_opt_make_some`,
   `wasm_aff_tuple_nested_opt_make_none`, `wasm_aff_tuple_nested_res_echo`,
   `wasm_aff_tuple_nested_res_make_ok`, `wasm_aff_tuple_nested_res_make_err`,
   `wasm_aff_tuple_nested_rows_echo`, `wasm_aff_tuple_nested_rows_make`, and
   `wasm_aff_tuple_nested_opt_rows_echo` exports for affine structural tuples
   with nested scalar struct, tuple, and vector elements alongside `Str`
   elements with host checks and refreshed snapshots; D440 adds
   `wasm_aff_struct_tuple_rec_make`, `wasm_aff_struct_tuple_rec_echo`,
   `wasm_aff_struct_tuple_deep_make`, `wasm_aff_struct_tuple_deep_echo`,
   `wasm_aff_struct_tuple_mix_make`, `wasm_aff_struct_tuple_mix_echo`,
   `wasm_aff_struct_tuple_opt_echo`, `wasm_aff_struct_tuple_opt_none`,
   `wasm_aff_struct_tuple_res_echo`, `wasm_aff_struct_tuple_rows_make`, and
   `wasm_aff_struct_tuple_rows_echo` exports for affine user structs with
   nested affine structural tuple fields with host checks and refreshed
   snapshots; D441 adds `wasm_aff_enum_tuple_echo`,
   `wasm_aff_enum_tuple_make_empty`, `wasm_aff_enum_tuple_make_text`,
   `wasm_aff_enum_tuple_make_pair`, `wasm_aff_enum_tuple_make_tup`,
   `wasm_aff_enum_tuple_make_deep`, `wasm_aff_enum_tuple_make_mix`,
   `wasm_aff_enum_tuple_desc`, `wasm_aff_enum_tuple_opt_echo`,
   `wasm_aff_enum_tuple_opt_some`, `wasm_aff_enum_tuple_opt_none`,
   `wasm_aff_enum_tuple_res_echo`, `wasm_aff_enum_tuple_res_ok`,
   `wasm_aff_enum_tuple_res_err`, `wasm_aff_enum_tuple_rows_make`,
   `wasm_aff_enum_tuple_rows_echo`, and
   `wasm_aff_enum_tuple_opt_rows_echo` exports for affine-payload user enums
   with nested affine structural tuple variant fields with host checks and
   refreshed snapshots; D442 adds 21 `wasm_aff_nested_*` exports for affine
   user structs and affine-payload user enums with nested affine user struct
   and affine-payload user enum fields with host checks and refreshed
   snapshots; D443 adds 16 `wasm_aff_tuple_*` exports for affine structural
   tuples with affine user struct and affine-payload user enum elements with
   host checks and refreshed snapshots; D444 adds 12
   `wasm_aff_scalar_enum_*` exports for scalar-payload user enums as affine
   user struct fields, affine-payload user enum fields, and affine structural
   tuple elements with host checks and refreshed snapshots; D445 adds 14
   `wasm_scalar_tuple_vec_*` exports for fixed-width scalar vectors as
   elements of scalar structural tuples (standalone, `Option`/`Result`
   payloads and list rows) with host checks and refreshed snapshots; D446 adds
   14 `wasm_scalar_tuple_struct_*` exports for scalar user structs as elements
   of scalar structural tuples (standalone, `Option`/`Result` payloads and
   list rows) with host checks and refreshed snapshots; D447 adds 21
   `wasm_scalar_enum_embed_*` exports for scalar-payload user enums as scalar
   user struct fields, scalar structural tuple elements, and scalar-payload
   user enum variant fields (standalone, `Option`/`Result` payloads and list
   rows) with host checks and refreshed snapshots; D452 adds 20
   `wasm_opt2strres_*`, `wasm_opt2mixedres_*`, `wasm_opt2optstrres_*`, and
   `wasm_optres2mixedres_*` exports (echo/make/wrap/rows_echo/rows_make for
   nested enum-shaped `Option`/`Result` compositions over direct
   `Str`/`Option[Str]` sides) with host checks and refreshed snapshots; D453
   adds 5 `wasm_d453_a_*`/`wasm_d453_b_*`/`wasm_d453_c_*` exports
   (echo/make/rows_echo for `Option[Result[Option[Option[Str]], Str]]`,
   echo for `Result[Option[Option[Str]], Option[Option[Str]]]`, and echo for
   `Option[Option[Result[Option[Option[Option[Str]]], Int]]]`) with host
   checks and refreshed snapshots; D455 adds 18 `wasm_d455_*` exports
   (echo/make for `Result[Option[List[Int]], Str]`,
   `Result[Option[Str], Option[List[Int]]]`,
   `Option[Result[Option[List[Int]], Str]]`,
   `Option[Result[Option[Option[Str]], Option[List[Int]]]]`,
   `Result[Shape, Option[List[Int]]]`, `Option[Option[List[Int]]]`, and
   `Result[Option[List[Str]], Option[List[Str]]]`, plus list-row echo/make
   for the mixed `Result` shapes) with host checks and refreshed snapshots;
   D456 adds 14 `wasm_d456_*` exports (echo/make for
   `Result[List[Int], Str]`, `Result[List[Str], List[Int]]`,
   `Option[Result[List[Int], Str]]`, `Result[Option[Str], List[Int]]`,
   `Option[Result[List[Str], Option[List[Int]]]]`, plus list-row echo/make
   for the first and fourth shapes) with host checks and refreshed
   snapshots.

### C10 — Tooling, context interfaces, verification, benchmarks, and rollout

**Scope and prerequisites.** Repository tooling and measurement infrastructure
for all clusters: formatter/outline/audit extensions for new syntax, expansion/
plan/legality inspection, agent-facing context interface after measurements,
expanded fuzz/differential corpus, benchmark baseline harness, and S6/S7
rollout prerequisites. Prerequisites: each feature cluster lands its own
stage diagnostics/tests; this cluster adds cross-cutting tooling once syntax
stabilizes.

**Anchors.** `crates/devtool/src/lib.rs` and `main.rs`, `crates/devtool/tests/`,
`crates/compiler/src/format.rs` (or formatter module), outline code,
`crates/cli/src/main.rs`, `scripts/ci.sh`, `docs/benchmarks.md`,
`docs/research-notes.md`, `docs/handover.md`, `README.md`.

**Worker chunks.**
1. **C10.1 tooling for new syntax/semantics and worker context map.** Ensure
   every new parser form has canonical formatter and `octo-dev outline`
   rendering and audit/snapshot coverage; extend `octo-dev` inspection
   commands only after a recorded UX decision (no unimplemented `octo --help`
   flags). Add deterministic expansion/plan/legality dump tests and audit
   rules for new canonical doc facts. Split the oversized root agent guide
   into short package-local worker guides (compiler front end, ownership/
   dataflow, proof, backends, tooling) that link canonical docs without
   duplicating invariants, and keep the root file within the runtime context
   budget; add repository-side `octo-dev` map/show/dependency queries before
   any token-compression surface. Implemented in D387: repository-only
   `octo-dev map`, `show`, and `deps` single-file deterministic queries
   (module map, declaration detail, transitive post-order imports with cycle
   errors and repository-relative paths). Implemented in D394: the root
   `AGENTS.md` is a concise index within the 32 KiB runtime context budget,
   detailed invariants live in package-local worker guides
   (`crates/compiler/guides/{frontend,ownership-dataflow,proof,backends}.md`
   and `crates/devtool/guides/tooling.md`) linking canonical docs, and
   `octo-dev audit` enforces the budget, guide presence/links, and
   guide-content constraints with unit and integration tests. Implemented in
   D408: repository-only single-file syntactic context queries
   `octo-dev callers <file> <name>` (call sites for exact, `Type.method`,
   trait-qualified in-file impl, and `*.method` suffix targets) and
   `octo-dev reaching-tests <file> <name>` (declared tests reaching a target
   with the shortest deterministic callee path), with deterministic output,
   usage exit 2, unknown-target exit 1, and unit/integration coverage. The
   token-compression interface and C10.2 measurement harness remain deferred.
2. **C10.2 agent-facing context interface (deferred, measured).** Before any
   token-compression/context/delta CLI surface, build a documented measurement
   harness over a corpus measuring total tokens (generation + context +
   correction), first-pass correctness, and repair cost; adopt only a measured
   repository-side `octo-dev` interface first; record method/results in
   `docs/benchmarks.md` or `docs/research-notes.md`. Low-risk query/debug
   helpers (map/show/callers/reaching tests, expanded/plan dumps, trace and
   filtered test listing) may land first under C10.1 without the compression
   surface. Decided in D412: keep C10.2 deferred until a corpus protocol and
   measured results are recorded; no token-compression surface is added.
3. **C10.3 differential/fuzz expansion.** Extend `octo-dev differential` and
   `differential-fuzz` coverage over generics/traits, tuples/patterns,
   concurrency-safe subsets, proof fixtures, and new ABI families; keep seeded
   determinism, `OCTO_CACHE=0` for parity runs, and three-way interpreter/LLVM/
   owned comparisons; treat failures as slice blockers. Add deterministic
   fuzz replay tokens, seed-range runs, failure minimization, and fixture
   directive/revision conventions so one fixture can express multi-backend or
   negative expectations without duplication (Rust test-best-practice and
   Blood replay-token patterns); every discovered failure becomes a regression
   fixture. Implemented in D382: deterministic `octo-fuzz-v1` replay tokens,
   inclusive seed-range runs, level-based failure minimization, five generated
   feature families (scalar/vector, structs/methods/operators, enums/patterns/
   match, generics, contracts/loops), and optional `tests/run/*/backends`
   directives (`owned`, `owned-unsupported`) with audit validation and
   regression fixtures; D399 makes those declarations required for every run
   fixture with enforced `owned` parity or explained `owned-unsupported`.
   D405 expands deterministic fuzzing from five to seven families by adding
   trait/impl/bound/qualified-dispatch (`traits`) and tuple/or-pattern/guard/
   let-destructuring (`patterns`) generators, keeping `octo-fuzz-v1` replay
   tokens, level-based minimization, deterministic generation, and compile/
   three-way replay coverage across seeds. D450 expands deterministic fuzzing
   from seven to eight families by adding the `aggregates` generator for
   nested copy/affine structs, tuples, fixed vectors, user enums with affine
   tuple/string payloads, methods, patterns, `Option`/`Result`, and list
   iteration, keeping `octo-fuzz-v1` replay tokens, level minimization, and
   compile/three-way replay parity across seeds. D451 expands deterministic
   fuzzing from eight to nine families by adding the `parallel` generator for
   `parallel_map` and context-worker execution with deterministic result
   printing, empty counts, and accumulated results across seeds. D457
   expands deterministic fuzzing from nine to ten families by adding the
   `nested` generator for nested enum-shaped `Option`/`Result`/`List`
   values and list rows (option-over-lists, result-of-lists,
   option-over-result, result-over-option-and-list, deep option/result/list
   compositions, and affine list rows), keeping `octo-fuzz-v1` replay
   tokens, level minimization, and compile/three-way replay parity across
   seeds. D464 expands deterministic fuzzing from ten to eleven families by
   adding the `strings` generator covering owned string concatenation/equality/
   byte length, string-payload structs/enums, `List[Str]` loops,
   `Option[Str]`/`Result[Str, Int]` patterns, and string-bearing item rows
   across levels 0–3. D468 expands deterministic fuzzing from eleven to
   twelve families by adding the `tuples` generator covering structural tuple
   returns/indexing/destructuring, nested tuples, tuple fields, tuple match
   patterns, `List[(Int, Int)]` rows, and `Option[(Int, Int)]` patterns across
   levels 0–3. D471 expands deterministic fuzzing from twelve to thirteen
   families by adding the `vectors` generator covering fixed-width vector
   creation/indexing/length/reductions/negation/elementwise arithmetic and
   min/max/reverse, mutable lane writes/swaps, vector comparisons, struct and
   enum vector fields, splat, and `List[Vector[Int, 4]]` loops across levels
   0–3. D474 expands deterministic fuzzing from thirteen to fourteen families
   by adding the `loops` generator covering contract-annotated `while` loops
   with invariants, `continue`/`break` inside loops, nested loops, `for` range
   and list loops, `mut ref` method loop mutation, and early-exit list scans
   across levels 0–3. D478 expands deterministic fuzzing from fourteen to
   fifteen families by adding the `operators` generator covering custom
   `op_add`/`op_sub`/`op_mul`/`op_neg`/`op_eq` operator methods,
   `op_iadd`/`op_isub` compound assignments, `op_radd`/`op_rsub` reverse
   operators, and a second owner struct across levels 0–3. D485 expands
   deterministic fuzzing from fifteen to sixteen families by adding the
   `refs` generator covering `ref`/`mut ref` function and method parameters,
   chained mutating calls, counter swaps, and list element writes/swaps
   across levels 0–3. D487 expands deterministic fuzzing from sixteen to
   seventeen families by adding the `recursion` generator covering
   self-recursive contract-annotated functions over `Int` and
   `ref List[Int]`, accumulator recursion, and alternating-sign recursion
   across levels 0–3.
4. **C10.4 benchmark and gate discipline.** Keep baseline harness timings in
   `docs/benchmarks.md`; add measured comparisons before any optimizer/profile
   claim; keep Clang 19/20/23 matrix marker and generated counts refreshed
   through `octo-dev` only; never hand-edit counts. Record compiler self-profile
   timings alongside program timings and support baseline save/compare (Blood
   `--self-profile`/`bench --compare` shape) with host/toolchain context on
   every number; keep a lint/audit ratchet style check for new regressions.
   Implemented in D386: `octo check`/`octo emit --self-profile` reports
   in-process compiler phase timings to stderr, and `octo-dev bench
   save|compare` stores host/toolchain/fixture/sample context with median
   timings and exits 1 on tolerance-ratchet regressions.
5. **C10.5 S6/S7 rollout.** After C8/C9 parity and C7 measurements record an
   S6 default-backend decision (LLVM remains maintained optional/comparison
   path; CI differential both ways) and S7 self-hosting plan (runtime first,
   then compiler passes; stage0/stage1/stage2 reproducible artifacts and
   equivalence measurements). No default flip/self-hosting before those
   decisions and evidence. Decided in D409: LLVM stays the default and owned
   x86-64 stays opt-in via `OCTO_BACKEND=owned`; no S6 flip or S7 bootstrap
   starts before C8/C9 parity, C7 measured selection evidence, and the C10.2
   measurement harness exist.
