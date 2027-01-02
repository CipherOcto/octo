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
branching aggregate return summaries (D258), the S2 machine-IR scalar
model/printer/verifier prototype module (D262), the standalone V1
legality-analysis prototype for vector/`parallel_map` candidates (D263), the
V1 loop/barrier/dependence legality extensions (D264), the V2 plan-recipe
prototype for legal vector/`parallel_map` candidates (D265), the S2
machine-IR string/vector coverage extension (D266), and the deterministic
`octo-dev legality`/`plans` inspection transport (D267), and the S2
machine-IR aggregate/match/list/ABI-placeholder coverage extension (D268),
the CFG-derived natural loop-region slice (D269), the proof-lite
evidence-with-provenance slice (D270), and the loop-predicate/trip-count
refinement slice (D271), and the V2 richer cost-input/measurement baseline
slice (D272), the transactional apply/revert design decision (D273), and the S2
prototype scope closure/S3-S4 gating decision (D274), D386 adds proof-lite
enum equality/discriminant refinement and compiler self-profile/benchmark
tooling, D387 adds proof-lite prover-idiom hints on unknown verdicts and
repository-only `octo-dev map`/`show`/`deps` inspection queries, and D388 adds
constant-divisor quotient/remainder pair sharing and bounded congruence
decomposition in proof-lite, D389 adds explicit `let` bindings and `let`
tuple destructuring, D390 adds enum/Option/Result variant patterns nested
inside tuple match patterns with an `IsVariant` discriminant test across HIR/
MIR/backends/proof-lite, and D391 adds nominal traits, `impl` blocks, static
type-parameter bounds, static bound-driven method dispatch through
monomorphization, and interface v5 trait/impl/bound records; D392 adds
generic trait method signatures, trait-qualified calls
`Trait.method(receiver, ...)`, generic impl targets `impl[T: Trait] Trait for
Type[T]:`, recursive bound checking through generic impl targets, and
interface v6 trait/impl generic parameters, and D393 adds shared SysV C-ABI
argument placement in `abi.rs` driving LLVM and owned x86-64 export/extern
wrappers and calls (six-GP-slot stack arguments, 16-byte-aligned stack areas,
`byval`/inline stack-spilled aggregates, signed 32-bit stack budget, pinned
Rust ABI kept six-slot), D394 splits the root `AGENTS.md` into a concise
index under the 32 KiB runtime context budget with package-local
compiler/tooling worker guides linked from it and `octo-dev audit`
enforcement, and D395 wraps persisted `iface-<key>` module artifacts in
canonical `octo-interface-artifact-v1` records with an embedded interface,
ordered imported-interface closure trace, and digest, adds ordered
dependency-trace query keys and cache-identity closure lines, and validates
artifacts/closures before module-object reuse, and D396 raises proof-lite
symbolic literal selection to 128 items per list under a shared 256-node
literal-tree budget, adds nested-list enum write and budget-boundary fixtures,
and silences DNF budget debug stderr output, and D397 adds explicit `octo
test --native` execution of each selected test as an uncached native
executable on the selected backend with interpreter-parity selection/output/
trap/exit behavior and a selected-entry-symbol fix in the LLVM `@main`
wrapper, and D398 models conflicting parameter-backed list keys as fresh
piecewise conditional symbols with exact constant/symbolic partition reads,
cache invalidation on writes, vector conditional equality, and summary-export
rejection for partitioned lists, and D399 requires every `tests/run` fixture
to declare an audited `backends` directive (`owned` parity for all 80
supported fixtures and explained `owned-unsupported` for the pinned Rust ABI
export fixture), with audit and `m0` harness enforcement, and D400 extends
proof-lite conditional partitions to shape-backed nested/parameter-backed list
symbols by relating lengths and tracked constant slots under conditions for
nested conflicting keys, struct-field lists, and depth-3 lists while keeping
inner symbolic-write/partitioned lists and unwritten slots conservative, and
D401 exposes opaque verifier-minted proof-lite `ProvedCheckFacts` consumed by
explicit `--strip-checks proved` with stripped/unstripped behavior parity
across the interpreter and both native backends, and D402 promotes legality/
plan analysis to driver-owned memoized queries keyed canonically by query
kind, target/profile, and checked-program digest while keeping `octo-dev`
report output unchanged, and D403 adds a deterministic named MIR pass framework
with explicit pass order, verify-after-pass minting of an opaque
`VerifiedProgram` token (no bypass), proof-lite-fact-gated proved-check
elimination, deterministic MIR/CFG/machine-IR dumps, and `octo-dev pass-dump
[--bless]` over audited `tests/pass` corpus snapshots with no default IR/code
change, and D404 upgrades optimizer transactions to consume only
verifier-minted `VerifiedProgram` tokens and named `MirPass` steps,
strengthens MIR/CFG/trap/drop/move/order verification, re-checks legality and
proved-fact check removal, records deterministic change-log spans, and reverts
atomically with failure-injection/idempotence tests while automatic selection
and default IR/code stay unchanged, and D405 expands deterministic
differential fuzzing from five to seven families by adding trait/impl/bound/
qualified-dispatch and tuple/or-pattern/guard/let-destructuring generators
with compile and replay parity coverage, and D406 adds safe post-monomorphization
constant-folding and dead-code-elimination MIR passes with an explicit
`--mir-passes` opt-in surface on `emit`/`build`/`run`, trap/drop parity tests,
and refreshed `tests/pass` snapshots while default IR/code remains unchanged,
and D407 adds centralized target-profile vector/parallel/debug facts, per-
recipe deterministic emitters tied to actual lowering types/symbols (including
native owned `scalar-form`), target-derived cost inputs, and measured runtime/
code-size/debug-info baselines while `chosen=none` and no threshold or
selection is introduced, and D408 adds repository-only single-file syntactic
`octo-dev callers` and `octo-dev reaching-tests` context queries with
deterministic call-site and shortest test-path output and no compiler or
public-CLI change, and D409 records the gate review (explicit parser rejection
of `as *` glob imports with program-global type names, kept V3 predication
deferral, shared source-located runtime observability contract with DWARF
still deferred, kept generic ABI `E0009` rejection, and gated S6/S7 rollout
with LLVM default), and D410 extends proof-lite literal selection to
fixed-lane vector aggregate leaves (shared 256-node budget, exact lane-arity
shape checks, lane-wise fresh union and conditional equality, symbolic
list-element vector/lane reads and writes across nested list/struct/enum
shapes) with a prove fixture and unit coverage, and D411 records
whole-program cross-module proof-summary eligibility (proved `ensures` only,
exact return/`mut ref` summary transfer, cyclic summary dependencies
`unknown`, no interface proof-summary section or trusted/declared assumption
mode) with the multi-module `cross_module_proof_summaries` fixture, and D412
records the remaining forward-design gates and the C4.2 whole-program
monomorphization fallback (defining-module-owned concrete instance symbols,
no interface template bodies or weak/linkonce, pinned by LLVM/owned
module-object cache and linkage tests) with explicit deferrals for
floats/tensors, GPU directions, nested/wasm structured concurrency, CFG codegen
migration, Rust ABI profile expansion, owned wasm targeting, automatic
optimizer selection, and the C10.2 measurement harness, and D413 fixes the
interface boundary as cache/fingerprint/artifact-validation metadata only
(never linker input, no template body/digest or proof-summary sections, with
generic body edits fingerprint-neutral when public signatures/contracts stay
unchanged), and D414 adds fail-closed zero-search proof-lite witness
minting/replay for every accepted obligation (unit-propagation contradiction,
structural DNF certificates with pruned-cube certificates, linear/integer-split
cube infeasibility certificates, and Boolean branch trees) plus the
`loop_nested_mutated` nested-loop prove fixture, and D415 adds fixed-width
scalar vector C-ABI values and list elements
(`Vector[Int|Bool, N]`, `1..=16`) through shared `abi.rs` classification and
SysV placement, named `%T.CVector_<N>` LLVM/wasm aggregates,
owned x86-64 conversions/wrappers, resolver hints, and classifier/backend/wasm
tests, D416 generalizes standalone and list-element scalar user structs
to any non-empty `Int`/`Bool` field count with `max(2, field_count)`-word C
rows, memory-passed wide structs, and unchanged one-/two-field
`Option`/`Result` payload bounds, and D417 generalizes standalone and
list-element scalar structural tuples to any arity of at least two
`Int`/`Bool` elements with `%T.CTuple<N>` rows, memory-passed
three-or-more-element tuples, and unchanged two-element `Option`/`Result`
payload bounds, and D418 generalizes standalone and list-element
scalar-payload user enums to any number of `Int`/`Bool` fields per variant
with per-wide-enum `%T.CEnum_<Name>` rows, shared `abi.rs` SysV memory
placement for multi-field enums, LLVM/owned/wasm conversions, and unchanged
zero-/one-field `Option`/`Result` payload bounds, and D419 extends C-ABI
`Option`/`Result` payload values and list rows over scalar user enums to any
number of `Int`/`Bool` fields per variant with widened
`%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows, shared `abi.rs`
`byval`/hidden-`sret` memory placement, LLVM/owned/wasm conversions,
differential and wasm fixtures, and updated C-ABI hints, and D420 extends
C-ABI `Option`/`Result` payload values and list rows over scalar user structs
and scalar structural tuples to any field/element count with widened
`%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>`/
`%T.COptionTuple_<N>`/`%T.CResultTuple_<Ok>_<Err>` rows, shared `abi.rs`
`byval`/hidden-`sret` memory placement, LLVM/owned/wasm conversions,
differential and wasm fixtures, and updated C-ABI hints, and D421 extends
C-ABI `Option`/`Result` payload values and list rows over fixed-width scalar
vectors `Vector[Int|Bool, N]` (`1..=16`) with
`%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` rows of
`1 + max(payload C words)` `i64` words, shared `abi.rs` `byval`/hidden-`sret`
memory placement, LLVM/owned/wasm conversions, and differential/wasm fixtures,
and D422 raises the shared direct nested scalar/affine-string `Option` C-ABI
chain depth bound from 31 to 63 via `MAX_NESTED_OPTION_CHAIN_DEPTH` with
depth-63 unit/backend coverage and wasm depth-32 fixtures, and D423 admits
recursively nested scalar structural tuples in standalone, list-element, and
`Option`/`Result` payload/row C-ABI positions by flattening each tuple to its
scalar leaves (depth-first, one C word per leaf) and widening nested-tuple
payload rows by leaf count with shared `abi.rs` boolean-leaf and SysV memory
placement plus LLVM/owned/wasm conversions, differential tests, and wasm
fixtures, and D424 admits C-ABI `Result` values and list rows mixing plain
`Int`/`Bool` sides with enum-shaped scalar sides: plain sides occupy
conceptual two-word `{value, 0}` rows with `Bool` normalization, narrow
both-enum-shaped pairs keep `%T.CResultEnum`, wider pairs use
`%T.CResultEnum_<OkTag>_<ErrTag>` rows sized `1 + max(payload C words)`, and
shared `abi.rs` SysV placement plus LLVM/owned/wasm conversions, differential
tests, and wasm fixtures cover the mixed shapes, and D425 admits recursively
nested safe enum-shaped scalar `Option`/`Result` compositions over nested
scalar option chains and plain scalars as standalone values and `List[...]`
rows with recursive per-side C widths, recursively tagged named LLVM rows,
owned recursive row normalization, differential fixtures, and 27
`wasm_nested_*` exports with host checks, and D426 admits affine user structs
with `Int`/`Bool`/`Str` fields and at least one `Str` field as standalone
values and list elements with `%T.CStructAffine_<Name>` rows (minimum three
words), shared `abi.rs` SysV memory placement, LLVM/owned/wasm conversions,
differential tests, and 7 `wasm_rec_*` exports, and D427 admits affine
user-struct `Option`/`Result` payload values and list rows with
`%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` rows, shared `abi.rs`
SysV placement, LLVM/owned/wasm conversions, differential tests, and 9
`wasm_rec_*` exports, and D428 admits affine structural tuples with
`Int`/`Bool`/`Str` leaves and at least one `Str` leaf as standalone values,
list elements, `Option`/`Result` payload values, and list rows with
`%T.CTupleAffine<W>` and widened `%T.COptionTuple_A<W>`/
`%T.CResultTuple_<OkTag>_<ErrTag>` rows, shared `abi.rs` SysV placement,
LLVM/owned/wasm conversions, differential tests, and 16 `wasm_tup_*`
exports, and D429 admits affine user-enum `Option`/`Result` payload values
and list rows with `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows,
shared `abi.rs` SysV placement, LLVM/owned/wasm conversions, differential
tests, and 16 `wasm_payload_*` exports, and D430 extends mixed plain
`Int`/`Bool` and scalar/affine user-struct `Result` C-ABI sides as standalone
values and list rows with two-word plain side rows, `Bool` normalization,
widened `%T.CResultStruct_<Ok>_<Err>` rows, shared `abi.rs` SysV placement,
LLVM/owned/wasm conversions, differential tests, and 19
`wasm_mixed_struct_*` exports, and D431 generalizes affine-payload user enum
variants to any number of `Int`/`Bool`/`Str` fields (at least one `Str` field
somewhere) with flattened per-field C rows (`%T.CEnumAffine_<Name>` when
wider than three words), widened `%T.COptionEnum_<Name>`/
`%T.CResultEnum_<Ok>_<Err>` payload rows, shared `abi.rs` SysV placement,
LLVM/owned/wasm conversions, differential tests, and 12 `wasm_mf_*`
exports, and D432 admits nested enum-shaped `Option`/`Result` compositions
whose leaves are plain `Int`/`Bool`, scalar-payload user enums, or
affine-payload user enums (for example `Option[Option[E]]`,
`Option[Result[E, Int]]`, `Result[Option[E], E2]`, and
`Result[Option[Unit], Option[Unit]]`) as standalone values, list rows, and
extern/export signatures with recursive per-side widths, recursively tagged
named rows, recursive owned conversion, and 19 `wasm_nested_*` exports, and
D433 extends nested enum-shaped `Option`/`Result` compositions to
scalar/affine user structs and structural tuples (for example
`Option[Option[Aff]]`, `Result[Option[Small], (Int, Bool)]`,
`Result[Option[(Int, Str)], (Bool, Int)]`, and
`Option[Result[Option[Small], Option[Aff]]]`) as standalone values, list
rows, and extern/export signatures with recursive per-side widths,
struct/tuple-tagged named rows, generic owned struct/tuple-side conversion,
and 21 `wasm_nested_struct_*` exports, and D434 extends nested enum-shaped
`Option`/`Result` compositions to fixed-width scalar vector leaves (for
example `Option[Option[Vector[Int, 4]]]`,
`Result[Option[Vector[Bool, 1]], (Int, Bool)]`,
`Option[Result[Vector[Int, 4], Vector[Bool, 2]]]`, and
`Result[Option[Vector[Int, 4]], (Int, Str)]`) as standalone values, list
rows, and extern/export signatures with recursive per-side widths,
vector-tagged named rows, vector lane conversion with `Bool` normalization
and padding zeroing, and 19 `wasm_nested_vec_*` exports, and D435 extends
scalar user structs to nested scalar user struct, scalar structural tuple, and
fixed-width scalar vector fields (flattened to one C word per scalar leaf with
`max(2, leaf_count)` C rows, leaf-count SysV placement, and recursive leaf
conversion in LLVM/owned/wasm) with 16 `wasm_struct_nested_*` exports, and
D436 extends scalar-payload user enums to nested scalar user struct, scalar
structural tuple, and fixed-width scalar vector variant fields flattened to
one C word per scalar leaf (leaf-count `%T.CEnum_<Name>` rows, shared SysV
placement, recursive LLVM field conversion, leaf-flag owned normalization and
list strides, resolver acceptance and updated hints, LLVM/owned differential
fixtures) with 12 `wasm_enum_nested_*` exports, and D437 extends
affine-payload user enums to nested scalar user struct, scalar structural
tuple, and fixed-width scalar vector variant fields alongside `Str` fields
flattened to one C word per scalar leaf (leaf-count
`%T.CEnumAffine_<Name>` rows, shared SysV placement, recursive LLVM field
conversion, leaf-flag owned normalization and list strides, resolver
acceptance and updated hints, LLVM/owned differential fixtures) with 12
`wasm_aff_enum_nested_*` exports, and D438 extends affine user structs to
nested scalar user struct, scalar structural tuple, and fixed-width scalar
vector fields alongside `Str` fields flattened to one C word per scalar leaf
(leaf-count `%T.CStructAffine_<Name>` rows, shared SysV placement, recursive
LLVM field conversion, leaf-flag owned normalization and list strides,
resolver acceptance and updated hints, LLVM/owned differential fixtures) with
12 `wasm_aff_struct_nested_*` exports, and D439 extends affine structural
tuples to nested scalar user struct, scalar structural tuple, or fixed-width
scalar vector elements alongside `Str` elements flattened to one C word per
scalar leaf (leaf-count `%T.CTupleAffine<W>` rows, shared SysV memory
placement, recursive LLVM element conversion, leaf-flag owned normalization
and list strides, resolver acceptance and updated hints, LLVM/owned
differential fixtures) with 20 `wasm_aff_tuple_nested_*` exports, and D440
extends affine user structs to nested affine structural tuple fields alongside
scalar aggregate and `Str` fields (widened `%T.CStructAffine_<Name>` row words,
shared SysV memory placement, recursive LLVM tuple conversion, `Str` leaf
transfer/cloning, leaf-flag owned normalization and list strides, resolver
acceptance and updated hints, LLVM/owned differential fixtures) with 11
`wasm_aff_struct_tuple_*` exports, and D441 extends affine-payload user enums
to nested affine structural tuple variant fields alongside scalar aggregate
and `Str` fields (widened `%T.CEnumAffine_<Name>` row words, shared SysV memory
placement, recursive LLVM tuple conversion, `Str` leaf transfer/cloning,
leaf-flag owned normalization and list strides, resolver acceptance and
updated hints, LLVM/owned differential fixtures) with 17
`wasm_aff_enum_tuple_*` exports, and D442 extends affine user structs and
affine-payload user enums to nested affine user struct and affine-payload user
enum fields alongside scalar aggregate, affine tuple, and `Str` fields
(recursive `%T.CStructAffine_<Name>`/`%T.CEnumAffine_<Name>` row words, shared
SysV memory placement, recursive LLVM struct/enum conversion, `Str` leaf
transfer/cloning, leaf-flag owned normalization and list strides, resolver
acceptance and updated hints, LLVM/owned differential fixtures) with 21
`wasm_aff_nested_*` exports, and D443 extends affine structural tuples to
nested affine user struct and affine-payload user enum elements alongside
scalar aggregate, affine tuple, and `Str` elements (recursive
`%T.CStructAffine_<Name>`/`%T.CEnumAffine_<Name>` row words contributing to
`%T.CTupleAffine<W>` and widened `Option`/`Result` rows, recursive LLVM and
owned struct/enum/tuple conversion, `Str` transfer/cloning, `Bool`
normalization, list strides, resolver acceptance and updated hints, LLVM/owned
differential fixtures) with 16 `wasm_aff_tuple_*` exports, and D444 admits
scalar-payload user enums as affine user struct fields, affine-payload user
enum variant fields, and affine structural tuple elements alongside `Str` and
scalar aggregate fields (scalar enum `%T.CEnum`/`%T.CEnum_<Name>` row words in
widened affine rows, tag and `Bool` normalization, zeroed inactive words,
recursive LLVM and owned conversion, resolver acceptance and updated hints,
LLVM/owned differential fixtures) with 12 `wasm_aff_scalar_enum_*` exports, and
D445 admits fixed-width scalar vectors as scalar structural tuple elements
across standalone, list-element, and `Option`/`Result` payload/row C-ABI
positions (lane-count `%T.CTuple<N>` row widths, vector C-row conversion,
`Bool` lane normalization, recursive collector use, resolver acceptance and
updated hints, LLVM/owned differential fixtures) with 14
`wasm_scalar_tuple_vec_*` exports, and D446 admits scalar user structs as
elements of scalar structural tuples across standalone, list-element, and
`Option`/`Result` payload/row C-ABI positions (flattened D435 struct leaf
counts in `%T.CTuple<N>` row widths, struct C-row conversion, `Bool` leaf
normalization, recursive collector and profile predicates, resolver acceptance
and updated hints, LLVM/owned differential fixtures) with 14
`wasm_scalar_tuple_struct_*` exports, and D447 admits scalar-payload user
enums as scalar user struct fields, scalar structural tuple elements, and
scalar-payload user enum variant fields alongside `Int`/`Bool`, scalar user
struct, scalar structural tuple, and fixed-width scalar vector positions
(embedded `1 + max_fields` leaf words distinct from padded standalone rows,
enum-aware tag/`Bool` normalization and inactive-word zeroing through
structure-aware scalar aggregate staging, profile-aware predicates and
resolver acceptance with updated hints, LLVM/owned differential fixtures)
with 21 `wasm_scalar_enum_embed_*` exports, and D448 adds the centralized
`crates/compiler/src/share.rs` shareability/capture classification
(`ShareClass { Share, Move, ExclusiveChunk }`, `share_class(defs, ty)`, and
`is_shareable(defs, is_ref, ty)` over `TypeDefs::is_copy`) with unit tests
for future structured regions and closures and no syntax/pipeline/backend
change, and D449 adds the shared `CaptureMode { Shared, Mutable, Move }`
lattice (`join` ordered `Shared < Mutable < Move`) and
`capture_mode(defs, ty, is_mut, by_value)` over the same classification with
unit tests and no syntax/pipeline/backend change, and D450 expands
deterministic differential fuzzing from seven to eight families with an
`aggregates` generator (nested copy/affine structs, tuples, vectors, user
enums, methods, patterns, `Option`/`Result`, list iteration) under
`octo-fuzz-v1` replay-token and compile/three-way parity coverage, and D451
expands deterministic differential fuzzing from eight to nine families with a
`parallel` generator for `parallel_map`/context-worker execution under
`octo-fuzz-v1` replay-token and three-way parity coverage, and D452 admits
nested enum-shaped `Option`/`Result` C-ABI compositions over direct
`Str`/`Option[Str]` payload sides (standalone values and list rows) with
canonical nested `Str`/`Option[Str]` row layouts, owned/LLVM parity, and 20
`wasm_opt2strres_*`/`wasm_opt2mixedres_*`/`wasm_opt2optstrres_*`/
`wasm_optres2mixedres_*` exports, and D453 lifts that nested
`Str`/`Option[Str]` class restriction to admit direct `Str` sides in generic
`Result` pairs and depth-two-through-sixty-three affine `Str` option-chain
sides with generic `EnumOption`/`EnumResult` rows (`Option[Result[Option[Option[Str]], Str]]`,
`Result[Option[Option[Str]], Option[Option[Str]]]`,
`Option[Option[Result[Option[Option[Option[Str]]], Int]]]`, `Result[Shape, Str]`,
`Result[Rec, Str]`, and `Result[Vector[Int, 4], Str]`), owned/LLVM
differential fixtures, five `wasm_d453_*` exports, and refreshed snapshots,
and D454 adds the shared `MustSet` meet-semilattice, reusable
`dominators(successors, entry)` solver, and monotone `iterate(initial, transfer)`
helper to `dataflow.rs`, migrating `Cfg::dominators`, the machine-IR verifier
dominators, and the three borrow-checker loop fixed points onto the shared
framework with unit tests and no behavior change, and D455 admits
`Option[List[T]]` composite sides over C-ABI-safe list elements in nested
enum-shaped `Option`/`Result` C-ABI rows (two-word list payloads, recursive
affine-side and `%T.CList` emission, active-side LLVM enum conversion, owned
list-depth threading, owned/LLVM parity, and 18 `wasm_d455_*` exports), and
D456 admits bare `List[T]` composite sides over C-ABI-safe list elements in
nested enum-shaped `Option`/`Result` C-ABI rows (two-word list payloads,
recursive list-side conversions, owned/LLVM parity, and 14 `wasm_d456_*`
exports), and D457 expands deterministic differential fuzzing from nine
to ten families with a `nested` generator covering nested enum-shaped
`Option`/`Result`/`List` values and list rows, and D458 adds
declaration/field/variant attribute syntax `@name`/`@name(args)` parsed,
formatted, outlined/shown, and explicitly rejected at resolve time until C2
expansion lands, and D459 adds the closed versioned C2.1 reflection schema
(`octo-reflect-v1`: `DeclInfo`/`FieldInfo`/`VariantInfo`/`MethodInfo`/
`AttrInfo`, canonical `CanonicalRecord` encoding/digest over declaration
metadata only, and `octo-dev reflect <file>`), and D460 adds the pure
`MetaExpr`/`MetaValue` meta-evaluator foundation with checked arithmetic,
short-circuit booleans, branching, indexing/field access, structural
equality, and deterministic `steps`/`memory_cells`/`output_nodes`/
`recursion_depth` budgets, and D461 adds capability-gated
declaration-metadata queries (`MetaExpr::Decl` over `ReflectionSchema` with a
closed field set, private-declaration capability, and deterministic
missing-context errors), and D462 adds arity/type-checked pure meta
builtins (`MetaExpr::Builtin`: `len`, `abs`, `min`, `max`) with checked
arithmetic, and D463 adds typed meta syntax values (`MetaSyntax` with
kind/provenance/binders/spans) and deterministic `MetaHygiene` fresh-name
counters, and D464 expands deterministic differential fuzzing from ten to
eleven families with a `strings` generator covering owned string operations,
string-payload structs/enums, `List[Str]`, `Option[Str]`/`Result[Str, Int]`
patterns, and string-bearing item rows, and D465 adds declaration-position
meta splice validation (`MetaExpr::Splice` over `Decl`/`Field`/`Variant`/
`Method` with matching-kind checks and deterministic `SpliceMismatch`
errors), and D466 adds deterministic hygienic binder renaming of meta syntax
values (`MetaExpr::Hygiene` with per-evaluation `MetaHygiene` counters,
`Expansion(n)` provenance, and capture-free fresh binder names), and D467 adds
the versioned canonical meta expansion manifest
(`MetaExpansion`/`MetaExpansionManifest` over ordered declaration-position
splice results with schema and content digests), and D468 expands
deterministic differential fuzzing from eleven to twelve families with a
`tuples` generator covering tuple returns/indexing/destructuring, nested
tuples, tuple fields, tuple match patterns, tuple list rows, and
`Option[(Int, Int)]` patterns, and D469 adds deterministic meta expansion
manifest validation against reflection schemas
(`SchemaDigestMismatch`/`PositionMismatch` diagnostics, schema digest checked
before ordered position/kind checks), and D470 adds manifest construction from
ordered declaration-position splice requests under one schema-context
evaluator with shared hygiene counters and cumulative budgets, and D471
expands deterministic differential fuzzing from twelve to thirteen families
with a `vectors` generator covering fixed-width vector operations, lane
writes/swaps, comparisons, struct/enum vector fields, splat, and vector lists,
and D472 adds strict canonical record/value decoding with deterministic offset
diagnostics for cache-artifact validation, and D473 adds canonical meta
expansion manifest decoding and schema-validated file-backed manifest caching
under the shared cache root, and D474 expands deterministic differential
fuzzing from thirteen to fourteen families with a `loops` generator covering
contract-annotated while loops, break/continue, nested loops, for range/list
loops, method loop mutation, and early exits, and D475 adds canonical meta
value encoding/decoding (`octo-meta-value-v1`) with strict structure
diagnostics, and D476 adds arity/type-checked meta string builtins (`to_str`,
`contains`), and D477 adds file-backed canonical meta value caching under the
shared cache root with digest-keyed `meta-values/*.octo-value` entries and
miss handling, and D478 expands deterministic differential fuzzing from
fourteen to fifteen families with an `operators` generator covering custom
binary/unary/comparison operator methods, compound assignments, and reverse
operators, and D479 adds canonical meta expression encoding/decoding
(`octo-meta-expr-v1`) with strict structure diagnostics, and D480 adds keyed
meta evaluation caching (`octo-meta-eval-v1`) under the shared cache root
with expression/schema/limit keys and miss-triggered re-evaluation, and D481
adds keyed expansion-manifest build caching (`octo-meta-manifest-build-v1`)
with module/schema/request/limit keys, and D482 adds canonical reflection
schema encoding/decoding (`octo-reflect-v1`) with strict structure
diagnostics, and D483 adds file-backed canonical reflection schema caching
under the shared cache root with digest-keyed entries and miss handling,
and D484 adds `starts_with`/`ends_with` meta string predicate builtins, and
D485 expands deterministic differential fuzzing from fifteen to sixteen
families with a `refs` generator covering `ref`/`mut ref` functions/methods,
counter swaps, and list element writes/swaps, and D486 adds
`index_of`/`replace` meta string transform builtins, and D487 expands
deterministic differential fuzzing from sixteen to seventeen families with a
`recursion` generator covering self-recursive contract-annotated functions,
ref-list recursive traversal, accumulator recursion, and alternating-sign
recursion, and D488 adds `split`/`join` meta string builtins, and D489
expands deterministic differential fuzzing from seventeen to eighteen
families with a `booleans` generator covering boolean operators, short-circuit
side effects, comparison chains, `if`/`elif`/`else` classification, and
compound-condition loops, and D490 adds `trim`/`to_lower`/`to_upper` meta
string normalization builtins, and D491 expands deterministic differential
fuzzing from eighteen to nineteen families with a `constants` generator
covering top-level `const` integer/bool/string declarations, constant
arithmetic, short-circuit constant evaluation, and constant-driven functions
and loops, and D492 expands deterministic differential fuzzing from nineteen
to twenty families with a `bindings` generator covering explicit typed and
untyped `let` bindings, tuple and nested-tuple destructuring, local helper
bindings, and affine string/list bindings, and D493 adds
`field_names`/`variant_names`/`method_names` meta declaration-metadata
queries, and D494 adds `type_params`/`param_names`/`ret` meta
declaration-metadata queries, D495 adds
`ty`/`field_types`/`param_types`/`impl_trait`/`impl_target` meta
declaration-metadata queries, and D496 adds
`attribute_args`/`variant_field_types` meta declaration-metadata queries, and
D497 adds `method_type_params`/`method_param_names`/`method_param_types`/
`method_rets` meta declaration-metadata queries, and D498 adds `repeat` and
`is_empty` pure meta builtins, D499 adds `chars` and `parse_int` pure meta
builtins, and D500 adds the repository-only `octo-dev meta-eval` canonical
expression inspection command, and D501 adds `line`/`col`/`source`
declaration-position metadata queries, and D502 adds `field_attribute_names`/
`field_attribute_args`/`variant_attribute_names`/`variant_attribute_args`
member attribute metadata queries, D503 adds `range` and `reverse` pure meta
builtins, D504 adds `slice` and `concat` pure meta builtins, and D505 extends
`contains`/`index_of` pure meta builtins to `List` operands, and D506 expands
deterministic differential fuzzing from twenty to twenty-one families with a
`comparisons` generator covering Int relational predicates, Bool/Str
equality, custom operator-struct `op_eq`/`op_lt`, tuple equality and
Int-tuple ordering, nested Int-tuple ordering, and vector lane-wise
comparison masks, and D507 adds `sort` pure meta builtin sorting homogeneous
Int/Bool/Str lists ascending after predicted memory-cell checking, and D508
extends `repeat` pure meta builtin to `List` operands, and D509 adds
`sum`/`product` pure meta builtins evaluating checked Int list folds, and
D510 adds `dedup` pure meta builtin, and D511 adds `keys`/`values` pure meta
record access builtins, and D512 adds `flatten` pure meta builtin, and D513
adds `zip` pure meta builtin, and D514 adds `clamp`/`sign` pure meta Int
builtins, and D515 extends `slice`/`concat` pure meta builtins to `Str`
operands, and D516 adds `first`/`last` pure meta builtins, and D517 adds the
repository-only `octo-dev meta-manifest` canonical splice-request manifest
dump command, and D518 expands deterministic differential fuzzing from
twenty-one to twenty-two families with a `mixed` generator covering
structs, `ref`/`mut ref` methods, list loops, user enum patterns,
`Option`/`Result`, vectors, tuples, and struct/enum row lists, and D519
extends `starts_with`/`ends_with` pure meta builtins to `List` operands, and
D520 extends attribute syntax to trait method signatures and impl methods
while keeping resolver `E0001` rejection, and D521 adds
`method_attribute_names`/`method_attribute_args` meta declaration-metadata
queries, and D522 adds `last_index_of` pure meta builtin, and D523 adds
`count` pure meta builtin, and D524 adds `minimum`/`maximum` pure meta
builtins, and D525 expands deterministic differential fuzzing from
twenty-two to twenty-three families with an `arithmetic` generator covering
integer division/remainder tuples, mixed-precedence arithmetic, signed
operands, ratio classification, bounded loop accumulation, and compound
assignments, and D526 adds `trim_start`/`trim_end` pure meta builtins, and
D527 extends `replace` pure meta builtin to `List` operands, and D528
extends `minimum`/`maximum` pure meta builtins to `Bool` and `Str` lists,
and D529 expands deterministic differential fuzzing from twenty-three to
twenty-four families with a `lists` generator covering list literals, empty
lists, element writes, nested rows, max-index scans, swaps, row sums, clones,
and `List[Str]` loops, and D530 extends `min`/`max` pure meta builtins to
`Bool` and `Str` operands, and D531 adds `take`/`drop` pure meta builtins,
and D532 adds `has_key`/`get_or` pure meta builtins, and D533 adds
`minimum_index`/`maximum_index` pure meta builtins, and D534 adds the
`split_whitespace` pure meta builtin, and D535 adds `is_digit`/`is_alpha`
pure meta builtins, and D536 expands deterministic differential fuzzing from
twenty-four to twenty-five families with an `ownership` generator covering
owned affine moves, explicit clones, move returns, affine
struct/tuple parameters, reassignment drops, nested list clones, and
branch-scoped moves, and D537 adds `chunks`/`windows` pure meta builtins,
and D538 adds the `find_all` pure meta builtin, and D539 adds
`pad_start`/`pad_end` pure meta builtins, and D540 adds the `bytes` pure meta
builtin, and D541 adds the `from_bytes` pure meta builtin, and D542 adds
member-position meta declaration-metadata queries, and D543 adds
`is_space`/`is_alnum` pure meta builtins, and D544 adds `octo-dev meta-eval
--cached` shared-cache evaluation status output, and D545 adds
`compare`/`between` pure meta builtins, and D546 expands deterministic
differential fuzzing from twenty-five to twenty-six families with a
`control` generator covering nested conditionals, early returns, while-loop
guards with break/continue, method-level branch decisions, and counted
predicate loops, and D547 adds `split_at`/`lines` pure meta builtins, and
D548 adds the `sort_desc` pure meta builtin, and D549 adds
`at`/`remove_at` pure meta builtins, and D550 adds
`is_sorted`/`is_sorted_desc` pure meta builtins, and D551 adds
`rotate_left`/`rotate_right` pure meta builtins, and D552 adds
`strip_prefix`/`strip_suffix` pure meta builtins, and D553 adds the
`enumerate` pure meta builtin, and D554 adds the `transpose` pure meta
builtin, and D555 adds the `intersperse` pure meta builtin, and D556
expands deterministic differential fuzzing from twenty-six to twenty-seven
families with a `methods` generator covering ref/mut-ref struct methods,
nested struct fields, method return values, and list-backed method
aggregation, and D557 adds `ord`/`chr` pure meta builtins, and D558 adds
the `parse_bool` pure meta builtin, and D559 makes the multi-module
rust-crate archive assertion select the generated package archive instead of
whatever `.a` member directory iteration finds first, D560 adds
`is_lower`/`is_upper` pure meta builtins, and D561 gates guarded tuple-arm
binding extraction behind the arm's pattern tests so failed variant tests
never read or later drop undef affine payload bindings, D562 adds the
`is_ascii` pure meta builtin, and D563 adds `gcd`/`lcm` pure meta builtins,
with no language or semantic change.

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

Measured on the current host (2027-01-02, current D563 suite):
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
| compiler unit tests | 728 |
| UI cases | 205 |
| run cases | 81 |
| oracle cases | 80 |
| trace cases | 48 |
| prove cases | 240 |
| wasm C exports | 709 |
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
- **Meta splice positions are declaration-only (D465):** `MetaSplicePosition`
  closes to `Decl`/`Field`/`Variant`/`Method`, and `MetaExpr::Splice` requires
  a `Syntax` value whose `MetaSyntaxKind` matches; keep `SpliceMismatch`
  expected/actual kinds and eval stack deterministic. Do not add expression
  positions or host expansion insertion without a new C2.2 decision.
- **Meta hygiene renaming consumes evaluator counters (D466):**
  `MetaExpr::Hygiene` requires a `Syntax` value, stamps
  `Expansion(next_counter())` as provenance and then calls `fresh_name` per
  binder in order using each binder's origin; counters live on the evaluator
  and reset per top-level evaluation, so sibling expansions get disjoint
  binder names. Keep kind/spans preserved and do not add host insertion
  without a new C2.2 decision.
- **Meta expansion manifests are canonical and digest-keyed (D467):**
  `MetaExpansionManifest` encodes module, schema digest, and ordered
  expansions (`position`, `kind`, `provenance`, `expansion_id` with `-1` for
  non-expansion provenance, ordered `binders`, ordered `spans`) under
  `octo-meta-manifest-v1`; keep field order and encodings stable because
  `digest_hex` is the intended cache-key material.
- **Meta manifest validation checks digest then positions (D469):**
  `MetaExpansionManifest::validate_against` compares the manifest schema
  digest with `ReflectionSchema::digest_hex` first, then checks each expansion
  in order for a matching position/kind pair; keep error fields and rendering
  (`manifest schema digest mismatch: ...`; `manifest expansion N at ...`)
  stable and do not add storage/cache wiring without a new C2.2 decision.
- **Meta manifest construction shares one evaluator (D470):**
  `build_meta_expansion_manifest` uses one schema-backed evaluator across
  ordered `MetaSpliceRequest`s, so hygiene counters are monotonic across
  entries and step/memory/recursion/output budgets are cumulative; output-node
  limit errors render stack `["<manifest>"]`. Keep this cumulative semantics
  and request ordering when adding storage/cache wiring.
- **Canonical wire grammar has a strict decoder (D472):**
  `CanonicalRecord::decode`/`CanonicalValue::decode` mirror the encoder
  (`octo-canonical-v1`: `v:`, `i:`, `b:`, `s:`, `x:`, `l:`, `r:`, `f:`) and
  reject malformed, truncated, non-UTF-8, overflow, and trailing input with
  `CanonicalDecodeError { offset, message }`. Keep encoder/decoder grammar in
  lockstep and update round-trip/rejection tests when adding canonical fields.
- **Meta manifest cache entries are canonical and schema-validated (D473):**
  `<root>/meta-manifests/<manifest-digest>.octo-meta` stores the canonical
  manifest record encoded by `canonical_record().encode()`; decoding treats an
  empty module string as absent, stores reject invalid manifests before
  writing, and loads treat missing/corrupt/digest-mismatched/schema-stale
  entries as `None` (invalid digest arguments error). Use the shared cache
  root helper (`OCTO_CACHE`/`OCTO_CACHE_DIR`/`XDG_CACHE_HOME`/`HOME`).
- **Canonical meta values are versioned and tagged (D475):**
  `octo-meta-value-v1` records carry a `kind` tag (`int`/`bool`/`str`/`list`/
  `tuple`/`record`/`syntax`), preserve record field order, and share syntax
  provenance/binder/span conventions with manifests; `decode_canonical`
  validates fields, enum spellings, provenance/expansion-id pairing, span
  ranges, and re-encode equality, returning `MetaValueDecodeError`.
- **Canonical meta value cache entries validate by re-digest (D477):**
  `store_meta_value_in` writes `<root>/meta-values/<digest>.octo-value` with
  canonical `octo-meta-value-v1` text; `load_meta_value_from` treats missing,
  corrupt, or digest-mismatched entries as `None` and rejects malformed digest
  arguments. Resolve roots through the shared cache helper
  (`OCTO_CACHE`/`OCTO_CACHE_DIR`/`XDG_CACHE_HOME`/`HOME`).
- **Canonical meta expressions validate structurally (D479):**
  `octo-meta-expr-v1` records tag every `MetaExpr` variant (`int`/`bool`/
  `str`/`list`/`tuple`/`record`/`unary`/`binary`/`if`/`list_index`/
  `tuple_index`/`record_field`/`decl`/`builtin`/`syntax`/`splice`/
  `hygiene`), store tuple indices as decimal text, and embed syntax values
  with the D475 syntax record; `decode_canonical` validates field order,
  enum spellings, nested syntax kinds, and re-encode equality, returning
  `MetaExprDecodeError`.
- **Meta evaluation cache keys include schema and limits (D480):**
  `octo-meta-eval-v1` entries under `<root>/meta-evals/<key>.octo-eval`
  embed key fields (`expr_digest`, `schema_digest`, `private_declarations`,
  all four limits) plus the D475 meta value; loads verify exact key-field
  equality, decode the value, and require re-encode equality, treating
  missing/corrupt/stale entries as misses. Evaluation failures are never
  cached.
- **Meta manifest build cache keys requests and limits (D481):**
  `octo-meta-manifest-build-v1` entries under
  `<root>/meta-manifest-builds/<key>.octo-build` embed module, schema
  digest, ordered request `position`/`expr_digest` pairs, all four limits,
  and the encoded canonical manifest text; stores validate against the
  schema first, loads require exact key-field equality, canonical manifest
  decoding, and schema validation, treating misses/corruption/mismatches as
  rebuilds.
- **Canonical reflection schemas encode absent optionals as empty strings
  (D482):** `octo-reflect-v1` records store `module` and declaration/method
  `ret`/`ty`/`impl_trait`/`impl_target` as text with `""` meaning `None`,
  preserve fixed field order, and decode with enum-spelling, bool/span
  validation, and re-encode equality returning
  `ReflectionSchemaDecodeError`.
- **Reflection schema cache entries validate canonical round-trips (D483):**
  stores decode the encoded `octo-reflect-v1` text and reject schemas whose
  optional-field representation does not round-trip before writing
  `<root>/reflection-schemas/<digest>.octo-reflect`; loads reject malformed
  digests and treat missing/corrupt/digest-mismatched files as `None`.
- **Meta string predicates stay arity-checked (D484):** `starts_with` and
  `ends_with` require two `Str` operands, return `Bool`, and keep the
  `octo-meta-expr-v1` builtin spellings in sync; add builtins only under a
  recorded C2.2 decision with arity checked before arguments.
- **Meta string transforms stay arity-checked (D486, D527):** `index_of`
  takes two `Str` operands and returns the first byte offset or `-1` (empty
  needle `0`); `replace` takes three `Str` operands with non-overlapping
  left-to-right replacement and empty-pattern pass-through or a `List` plus
  from/to values replacing structurally equal elements after predicted
  `memory_cells` checking; keep canonical expression spellings in sync.
- **Meta string split/join stay arity-checked (D488):** `split` takes two
  `Str` operands and preserves empty fields with empty-separator single
  element pass-through; `join` requires a `List[Str]` and `Str` separator
  with empty-list `""`; keep canonical expression spellings in sync.
- **Meta string normalization stays arity-checked (D490, D526):**
  `trim`/`trim_start`/`trim_end` strip leading/trailing, leading-only, or
  trailing-only Unicode whitespace and `to_lower`/`to_upper` apply Unicode
  case mapping over one `Str` operand; arity is checked before arguments and
  canonical expression spellings stay in sync.
- **Meta syntax hygiene is deterministic (D463):** `MetaSyntax` carries
  kind/provenance/binders/spans with separate definition-site and call-site
  binder origins; `MetaHygiene` counters are monotonic per instance and fresh
  names use the valid `__octo_<def|call>_<base>_<counter>` spelling. Keep
  syntax cell/node accounting (`2 + binders + spans` cells,
  `1 + binders + spans` nodes) stable when adding quote/splice.
- **Meta builtins are closed and arity-checked (D462):** `MetaExpr::Builtin`
  supports `len` (Str byte length; List/Tuple/Record element count), `abs`
  (checked `Int`), `min`/`max` (two `Int`s, `Bool`s false before true, or
  `Str`s in UTF-8 byte order), `to_str` (Int decimal, Bool
  `true`/`false`, Str pass-through), `contains` (two Str byte substring
  search), `repeat` (Str or List plus Int count; zero/negative yields
  `""`/`[]`; predicted memory cells and List size overflow checked before
  allocation), `is_empty`
  (Str/List/Tuple/Record emptiness), `chars` (Str to ordered single-character
  Str list), and `parse_int` (signed decimal Str to Int; malformed spellings
  are type errors, out-of-range values are `ArithmeticOverflow`). Check arity
  before evaluating arguments and keep `ArityMismatch`/type/overflow errors
  deterministic with eval stacks; add builtins only under a recorded C2.2
  decision.
- **Meta metadata queries are capability-gated (D461):** `MetaExpr::Decl`
  queries `ReflectionSchema` through `MetaContext`; private declarations are
  visible only with `MetaCapabilities { private_declarations: true }`, missing
  declarations return absent values, and a query without schema context is a
  `MissingContext` error. D493 adds ordered `field_names`/`variant_names`/
  `method_names` list queries returning `List[Str]` (empty lists for absent
  declarations or empty sets), and D494 adds ordered `type_params`/
  `param_names` list queries plus `ret` (`Str`, empty when absent), and D495
  adds ordered `field_types`/`param_types` list queries plus
  `ty`/`impl_trait`/`impl_target` (`Str`, empty when absent), and D496 adds
  ordered `attribute_args`/`variant_field_types` nested `List[List[Str]]`
  queries, and D497 adds ordered per-method `method_type_params`/
  `method_param_names`/`method_param_types` nested `List[List[Str]]` and
  `method_rets` `List[Str]` queries, and D501 adds `line`/`col`/`source`
  (`Int` 1-based source position and source-table index, 0 when absent)
  declaration-position queries, and D502 adds ordered per-member
  `field_attribute_names`/`field_attribute_args`/
  `variant_attribute_names`/`variant_attribute_args` attribute queries, and
  D521 adds ordered per-method `method_attribute_names`/
  `method_attribute_args` attribute queries, and D542 adds ordered per-member
  `field_lines`/`field_cols`/`variant_lines`/`variant_cols`/`method_lines`/
  `method_cols` source-position `List[Int]` queries, and D543 adds
  `is_space`/`is_alnum` (non-empty Str containing only Unicode whitespace or
  ASCII alphanumeric characters), and D545 adds `compare` (two same-kind
  Int/Bool/Str operands to -1/0/1 ordering) and `between` (value plus
  same-kind inclusive bounds to Bool), and D547 adds `split_at` (Str or List
  plus Int index to left/right Tuple with out-of-range `IndexOutOfBounds` and
  predicted memory-cell checking) and `lines` (Str to ordered line list
  splitting on newline with trailing CR stripped and no final empty line after
  a trailing newline, with predicted memory-cell checking), and D548 adds
  `sort_desc` (descending sorted List of Int/Bool/Str values with predicted
  memory-cell checking), and D549 adds `at` (List or Str plus Int index to
  element or one-char Str with out-of-range `IndexOutOfBounds`) and
  `remove_at` (List or Str plus Int index to value without that element or
  character with out-of-range `IndexOutOfBounds` and predicted memory-cell
  checking), and D550 adds `is_sorted` (homogeneous Int/Bool/Str list
  non-decreasing order Bool) and `is_sorted_desc` (non-increasing order Bool),
  and D551 adds `rotate_left`/`rotate_right` (List plus Int count rotated
  left/right by the count modulo length with predicted memory-cell checking),
  and D552 adds `strip_prefix`/`strip_suffix` (two Str operands removing a
  matching leading or trailing affix with predicted memory-cell checking),
  and D553 adds `enumerate` (List to ordered index-element Tuple list with
  predicted memory-cell checking), and D554 adds `transpose` (List of
  equal-length Lists to column Lists with predicted memory-cell checking),
  and D555 adds `intersperse` (List plus separator value inserted between
  adjacent elements with predicted memory-cell checking), and D557 adds `ord`
  (single-character Str to Unicode scalar Int) and `chr` (valid Unicode scalar
  Int to one-character Str with predicted memory-cell checking), and D558
  adds `parse_bool` (exact `true`/`false` Str to Bool), and D559 makes the
  multi-module rust-crate cache test locate its package archive by name, and
  D560 adds `is_lower` and `is_upper` (non-empty Str whose characters are all
  Unicode lowercase or uppercase), and D561 fixes guarded tuple-arm lowering
  to extract pattern bindings only after the arm's pattern tests succeed, and
  D562 adds `is_ascii` (non-empty Str whose characters are all ASCII), and
  D563 adds `gcd`/`lcm` (non-negative Int greatest common divisor and least
  common multiple with overflow checks), and
  D503 adds `range` (two Ints to an exclusive ordered Int list after predicted
  memory-cell checking) and `reverse` (Str scalar or List element reversal)
  builtins, and D504 adds `slice` (List plus two Int bounds; invalid bounds
  report `IndexOutOfBounds`) and `concat` (two Lists with predicted memory-cell
  checking) builtins, and D505 extends `contains`/`index_of` to `List` operands
  using structural equality (first index or `-1`), and D506 adds a
  `comparisons` differential fuzz family, and D507 adds `sort` (List of Int,
  Bool, or Str to a new ascending list after predicted memory-cell checking)
  builtin, and D508 extends `repeat` to `List` operands (zero/negative count
  or empty list yields `[]`; predicted memory-cell and size-overflow guards),
  and D509 adds `sum`/`product` (List of Int to checked Int folds; empty list
  yields `0`/`1`), and D510 adds `dedup` (List preserving first occurrence of
  structurally equal elements), and D511 adds `keys`/`values` (Record to
  ordered field-name `List[Str]` or field-value `List`), and D512 adds
  `flatten` (List of List to one concatenated List; predicted memory-cell
  checking), and D513 adds `zip` (two equal-length Lists to a List of
  two-element Tuples), and D514 adds `clamp` (Int bounded to `[lo, hi]`) and
  `sign` (-1/0/1), and D515 extends `slice` to character-index `Str`
  substrings and `concat` to `Str` pairs, and D516 adds `first`/`last`
  (first/last List element or Str character; empty reports
  `IndexOutOfBounds`), and D519 extends `starts_with`/`ends_with` to `List`
  structural prefix/suffix matching, and D522 adds `last_index_of` (last Str
  byte offset or List element index; `-1` when absent; empty needle byte
  length), and D523 adds `count` (non-overlapping Str substring count with
  empty needle `0`; structurally equal List element count), and D524 adds
  `minimum`/`maximum` (homogeneous List of Int/Bool/Str extremes using sort
  ordering; empty reports `IndexOutOfBounds`), and D531 adds `take`/`drop`
  (first or remaining List elements or Str characters clamped to length with
  predicted memory-cell checking), and D532 adds `has_key`/`get_or` (Record
  key presence and field-or-default access), and D533 adds
  `minimum_index`/`maximum_index` (first index of a homogeneous List of
  Int/Bool/Str extreme using sort ordering; empty reports
  `IndexOutOfBounds`), and D534 adds `split_whitespace` (Str to ordered
  non-empty Unicode-whitespace-separated words with predicted memory-cell
  checking), and D535 adds `is_digit`/`is_alpha` (non-empty Str containing
  only ASCII digits or ASCII letters), and D537 adds `chunks`/`windows` (List
  plus positive Int size producing ordered non-overlapping or overlapping
  chunk/window lists with predicted memory-cell checking), and D538 adds
  `find_all` (two Str non-overlapping match byte offsets or List plus value
  structurally equal indices with predicted memory-cell checking), and D539
  adds `pad_start`/`pad_end` (Str, Int width, and Str fill producing left or
  right padded text with repeated fill and predicted memory-cell checking), and
  D540 adds `bytes` (Str to ordered UTF-8 byte-value Int list with predicted
  memory-cell checking), and D541 adds `from_bytes` (Int byte list in 0..=255
  to validated UTF-8 Str with predicted memory-cell checking). Keep the closed
  `MetaDeclField`
  set and capability behavior stable when adding syntax values or
  quote/splice.
- **Meta evaluator budgets are deterministic (D460):** `evaluate_meta`
  interprets `MetaExpr` over `MetaValue` with checked 64-bit arithmetic and
  short-circuit `and`/`or`; `steps`, `memory_cells`, `output_nodes`, and
  `recursion_depth` failures must name the limit and include the deterministic
  eval stack. Keep cell/node accounting and stack labels unchanged when
  extending the evaluator, and add syntax values/metadata queries in separate
  C2.2 decisions.
- **Reflection schema is declaration metadata only (D459):** `meta.rs` owns
  the closed `octo-reflect-v1` schema encoded through `schema::CanonicalRecord`
  with fixed field order; it records names, type spellings, visibility, spans,
  and declared attributes, never function/test bodies, constant expressions,
  or contract clauses. Declarations are ordered by source span. Keep
  `octo-dev reflect` output deterministic and update the digest snapshot when
  the schema version changes deliberately. `octo-dev meta-eval <file> <expr>
  [--private] [--cached]` decodes one canonical `octo-meta-expr-v1` expression,
  evaluates it against that schema with default `MetaLimits`, and prints
  deterministic `schema:`/`module:`/`private:`/`value:` lines (D500), with
  `--cached` adding a deterministic `cache:` hit/miss/disabled status line
  through the shared cache root (D544); decode and evaluation failures exit 1
  with rendered diagnostics and usage errors exit 2.
  `octo-dev meta-manifest <file> <position:expr>...` decodes ordered
  canonical splice requests (`decl`/`field`/`variant`/`method`), builds and
  validates the canonical `octo-meta-manifest-v1` manifest against the file's
  reflection schema under default `MetaLimits`, and prints deterministic
  `manifest:`/`schema:`/`module:`/`schema_digest:`/`expansions:`/`digest:`/
  `canonical:` lines (D517) with exit-1 diagnostics and exit-2 usage errors.
- **Attributes are syntax-only until C2 (D458, D520):** `@name`/`@name(args)`
  on top-level declarations, struct fields, enum variants, trait method
  signatures, or impl methods must be parsed by the lexer/parser, formatted,
  outlined/shown, reflected from metadata, and rejected with `E0001` by the
  resolver; do not silently ignore them, attach them to `module`, `import`,
  `extern`, or other targets, or drop the D520 method positions. Derive
  expansion and resolver acceptance require their own recorded decision.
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
  enum patterns nested inside tuple patterns and tuple const/ABI/extern/export
  forms remain rejected; D383 allows tuple-scrutinee `|` or-patterns with
  identical bindings and reports deterministic missing-witness diagnostics
  from the standalone `pattern.rs` matrix, D384 allows enum match guards plus
  regular-function tuple parameter patterns (rejected with clauses or on
  exported/extern parameters), and D385 adds enum/Option/Result or-patterns
  with per-variant expansion and explicit parser rejection of reference
  patterns while keeping custom-index projections/compound/swap/parallel
  targets rejected. Proof-lite (D208) models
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
  format/prefix v6 (`octo-module-interface-v6`/`octo-iface-v6:`, D215/D391/D392) so
  source public signature/name/contract-clause changes invalidate re-exporting
  module fingerprints; keep validation and tests in sync, and add globs only
  with a new decision/tests.
- **Module interfaces (D129, D132, D133, D135, D215, D216):** resolution builds a
  canonical `ModuleInterface` per source module before monomorphization and
  attaches them to `Program::interfaces`; `crates/compiler/src/interface.rs`
  owns item ordering (`kind:name`), sorted unique imports, sorted unique
  re-export records, canonical render, and the versioned 128-bit FNV-1a
  fingerprint (`octo-module-interface-v6`/`octo-iface-v6:`). Only public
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
- **Affine loop drops (D322):** match scrutinee hidden temps transfer every
  variant field into arm bindings, so both backends clear the scrutinee drop
  flag before dispatch; otherwise the next loop iteration's assign to the
  same hidden temp drops the already-freed payload. Borrow-view assignments
  (`RValue::Field`/`RValue::Index` to hidden temps) must skip dropping the
  old destination and store the drop flag false/0 (owned enum flag stays 0);
  otherwise field/index reads (`len(s.name)`, `len(p.0)`, `len(xs[i])`) in
  loops double free on the next iteration. Owned affine enum fields in match
  bindings must also set their binding enum flag when copied.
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
  member `octo.o`. Owned x86-64 `export "C"` wrappers (D311) cover scalar
  `Int`/`Bool`/`Str`, scalar `List[Int]`/`List[Bool]`, and scalar-payload
  `Option`/`Result`; the C ABI `List[Bool]` buffer is one byte per element
  while owned lists store qwords, so wrappers convert in both directions,
  free the replaced buffer, and transfer ownership; later slices add
  `List[Str]`, nested lists, affine `Option`/`Result`, affine enum list
  elements, nested affine enum leaf lists, scalar-payload user-enum list
  elements with any number of `Int`/`Bool` fields per variant (D343/D418),
  standalone scalar-payload user-enum values (D344/D418), `Option`/`Result`
  values and list rows over scalar user enums of any width (D419), mixed
  plain `Int`/`Bool` and enum-shaped scalar `Result` values and list rows
  (D424), nested safe enum-shaped scalar `Option`/`Result` compositions over
  nested scalar option chains and plain scalars as values and list rows
  (D425), affine user structs with `Int`/`Bool`/`Str` fields and at least one
  `Str` field as values and list rows (D426), their `Option`/`Result` values
  and list rows (D427), affine structural tuples with `Int`/`Bool`/`Str`
  leaves and at least one `Str` leaf as values, list rows, and `Option`/
  `Result` payload values and list rows (D428), affine-payload user enums
  as `Option`/`Result` payload values and list rows including mixed
  scalar/affine-enum and plain `Int`/`Bool` `Result` sides (D429), mixed
  plain `Int`/`Bool` and scalar/affine user-struct `Result` sides (D430),
  multi-field affine-payload user enum variants (D431),
  struct- and tuple-payload `Option`/`Result` values and list rows over any
  scalar struct field count or scalar tuple arity, including recursively
  nested scalar structured tuples flattened to their scalar leaves (D420/D423),
  scalar-vector
  `Option`/`Result` values and list rows over `Vector[Int|Bool, N]`
  (`1..=16`, D421), affine-payload
  user-enum list elements (D346), standalone affine-payload
  user-enum values (D347), scalar structural tuples with at least two
  `Int`/`Bool` elements as standalone values or list elements (D349/D350,
  D417), standalone tuple-backed `Option`/`Result` values (D351), list rows
  of those tuple-backed `Option`/`Result` values (D352), standalone one- or
  two-field scalar user structs (D353), those
  scalar structs as C-ABI list rows (D354: `List[S]`, nested lists, and
  `Option[List[S]]` compositions with fixed 16-byte C rows and stride-aware
  internal conversion), standalone `Option[S]`/`Result[S1, S2]` values
  with scalar-struct payloads (D355: 24-byte
  `%T.COptionStruct`/`%T.CResultStruct` aggregates), and those struct-payload
  `Option`/`Result` values as C-ABI list rows (D356: `List[Option[S]]`/
  `List[Result[S1, S2]]`, nested lists, and `Option[List[...]]` compositions),
  standalone `Option[E]`/`Result[E1, E2]` values over scalar-payload
  user enums (D357: 24-byte `%T.COptionEnum`/`%T.CResultEnum` aggregates),
  those enum-payload `Option`/`Result` values as C-ABI list rows (D358:
  `List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
  `Option[List[...]]` compositions), and standalone mixed scalar/`Str`
  `Result` values (D359: `Result[Int|Bool, Str]`/`Result[Str, Int|Bool]` as
  24-byte `%T.CResultMixed` aggregates), and those mixed scalar/`Str`
  `Result` values as C-ABI list rows (D360: `List[Result[Int|Bool, Str]]`/
  `List[Result[Str, Int|Bool]]`, nested lists, and `Option[List[...]]`
  compositions with fixed 24-byte `%T.CResultMixed` rows and stride-aware
  internal enum rows), and standalone enum-shaped `Option`/`Result` values
  over built-in scalar `Option`/`Result` payloads (D361: the same 24-byte
  `%T.COptionEnum`/`%T.CResultEnum` aggregates with inner tag/`Bool`/
  inactive-`None` normalization), and those built-in-payload `Option`/`Result`
  values as C-ABI list rows (D362: `List[Option[...]]`/`List[Result[...]]`,
  combinations with user-enum payloads, nested lists, and `Option[List[...]]`
  compositions with fixed 24-byte C rows and stride-aware internal enum rows),
  standalone `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]`
  values and their `List[Option[Result[...]]]` rows (D366: 32-byte
  `%T.COptionMixedResult` aggregates with outer-tag `None` normalization and
  stride-aware 40-byte internal rows), standalone `Option[Result[Str, Str]]`
  values and their `List[Option[Result[Str, Str]]]` rows (D367: 32-byte
  `%T.COptionStrResult` aggregates with outer-tag `None` normalization and
  stride-aware 40-byte internal rows), standalone `Option[Option[Str]]` values
  and their `List[Option[Option[Str]]]` rows (D368: 32-byte
  `%T.COptionOptionStr` aggregates with outer-tag `None` normalization, zeroed
  `None` inner payloads, D101 option conversion, and stride-aware 40-byte
  internal rows), standalone `Option[Option[Option[Str]]]` values and their
  `List[Option[Option[Option[Str]]]]` rows (D369: 40-byte
  `%T.COptionOptionOptionStr` aggregates with outer/mid-tag `None`
  normalization, zeroed inner payloads, D368 conversion delegation, and
  stride-aware 48-byte internal rows), standalone
  `Option[Option[Option[Option[Str]]]]` values and their
  `List[Option[Option[Option[Option[Str]]]]]` rows (D370: 48-byte
  `%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag `None`
  normalization, zeroed deeper payloads, D369 conversion delegation, and
  stride-aware 56-byte internal rows), generalized by D371 to direct nested
  affine `Str` option chains of depths two through sixty-three (D422 raises
  the bound from thirty-one) with dynamically emitted `%T.COption...Str`
  aggregates (`8*(depth+2)` bytes), depth-generic
  recursive conversion delegating down to the D101 `Option[Str]` conversion,
  and stride-aware `8*(depth+3)`-byte internal rows, standalone
  `Result[Option[Str], Option[Str]]` values and their
  `List[Result[Option[Str], Option[Str]]]` rows (D372: 32-byte
  `%T.CResultOptionStr = { i64, %T.COptionStr }` aggregates with result-tag
  and active-option-tag normalization, zeroed inactive `None` payloads, D101
  string transfer/cloning, and stride-aware 40-byte internal rows),
  asymmetric `Result[Option[Str], Str]`/`Result[Str, Option[Str]]` values and
  list rows (D373: same 32-byte aggregate and 40-byte internal rows, plain
  `Str` sides canonicalizing option tag `0` and taking ownership while
  ignoring incoming option tags), outer-option
  `Option[Result[Option[Str], Option[Str]]]`,
  `Option[Result[Option[Str], Str]]`, and
  `Option[Result[Str, Option[Str]]]` values and list rows (D374: 40-byte
  `%T.COptionOptionStrResult = { i64, %T.CResultOptionStr }` aggregates and
  stride-aware 48-byte internal rows with outer-tag normalization, zeroed
  `None` inner results, and D372/D373 inner conversion), and their
  corresponding `extern "C"` call/return conversions, while structs outside
  that profile, other general aggregates, and affine
  direct nested `Str` options deeper than depth sixty-three (D371/D422) or
  scalar nested options deeper than depth sixty-three stay explicit
  `export-signature` rejections. Owned x86-64 `extern "C"` calls (D312) mirror
  the scalar `List[Int]`/`List[Bool]` and scalar-payload `Option`/`Result`
  subset: list arguments transfer ownership and clear the local drop flag,
  `List[Bool]` converts owned qwords to C bytes (freeing the replaced
  buffer), scalar `Option`/`Result` arguments and returns normalize tags and
  `Bool` payloads, and all argument values are staged in scratch blocks
  before loading argument registers so `octo_alloc`/`octo_free` conversions
  cannot clobber them. D313 adds owned C-ABI `List[Str]` export wrappers and
  `extern "C"` calls: C element arrays hold two-qword `{ptr, len}` strings
  while owned arrays hold three-qword owned strings, so conversions allocate
  the target array, transfer owned buffers, clone borrowed literals through
  `octo_str_clone`, free the replaced array, and preserve ownership in both
  directions (including empty lists and list-copy returns). D314 adds affine
  C-ABI `Option[Str]`/`Result[Str, Str]` for both export wrappers and
  `extern "C"` calls: these are 24-byte `{tag, CStr}` aggregates passed on
  the caller stack (SysV memory class) and returned through a hidden `sret`
  pointer in `rdi`, which shifts GP argument registers and limits wrappers/
  externs with a large return to five GP eightbytes. Conversions normalize
  tags (`0` `Some`/`Ok`, `1` `None`/`Err`), transfer owned string buffers or
  clone borrowed literals, zero inactive `None` payloads, and keep four-qword
  staging blocks for the internal tag plus owned 3-qword string layout. D315
  adds owned internal `Option[List[...]]` enum payloads (two-qword affine list
  fields with recursive drop and deep clone) and C-ABI
  `Option[List[Int]]`/`Option[List[Bool]]`/`Option[List[Str]]` export wrappers
  and `extern "C"` calls, converting C list payloads to owned list storage
  (including `List[Bool]` bytes/qwords and `List[Str]` CStr/owned-string
  conversions) and back in both directions; wrapper headroom grows to 160
  bytes with eight conversion temp slots. D316 adds owned internal nested
  scalar-list elements `List[List[...]]` whose leaf chain ends in `Int`/
  `Bool`/`Str`: two-qword inline list values with a 16-byte element stride,
  per-depth frame temps, recursive deep clone (cloning `Str` leaves and
  nested buffers), recursive drop, chained nested indexing, nested list
  literals, list-valued place/field assignment, and internal
  `Option[List[List[...]]]` payloads; nested-list C ABI conversions and
  non-scalar nested chains remain explicit rejections. D317 adds owned
  C-ABI nested-list export wrappers and `extern "C"` calls for
  `List[List[...]]` scalar nests and `Option[List[List[...]]]`, using
  depth-aware recursive conversions with per-depth frame scratch; the C
  layout keeps 16-byte CList outer elements, qword `Int` leaves, byte `Bool`
  leaves, and 16-byte CStr `Str` leaves with recursive ownership transfer.
  `List[Option[...]]`, non-scalar nested chains, and structs/enums/vectors/
  tuples remain explicit rejections. D318 adds owned `export "Rust"`
  wrappers for the pinned native Rust ABI profile (`Int`/`Bool`/borrowed
  `Str` parameters and `None`/`Int`/`Bool` returns, limited to six GP argument
  slots) and lets `build --rust-crate` use the owned library archive with the
  backend-tagged library cache, keeping the generated crate files identical
  to the LLVM path. D319 adds owned internal list elements of Copy
  enum-shaped types (`Option`, `Result`, and user enums whose enum info is
  non-affine), stored inline as `enum_info.qwords` qword rows with
  enum-derived strides; literals copy enum qwords, index reads clone/copy
  into enum locals, list clone/drop use the existing qword-copy/no-element
  paths, and index place assignment stages the enum RHS through the enum
  block path. D320 extends internal list elements to affine enum-shaped types
  (`Option[Str]`, affine `Result`/user enums, and list/tuple payloads) with
  per-element variant-aware deep clone/drop, moved enum literals, indexed
  `.clone()`, and index place assignment that drops the replaced element
  first. D321 widens C-ABI lists on both LLVM and owned to scalar-payload
  `Option`/`Result` elements (`List[Option[Int]]`, `List[Option[Bool]]`,
  scalar `List[Result[...]]`, recursive `List[List[Option[...]]]` and
  `Option[List[Option[...]]]`) using normalized 16-byte
  `%T.COption`/`%T.CResult` or internal `[tag, payload]` rows; owned nested
  scalar lists also accept scalar-enum leaves. D322 fixes affine ownership
  drops in loops on both LLVM and owned: `Stmt::Match` clears the affine
  scrutinee drop/enum flag after the arm bindings take ownership of its
  fields, and non-owning `Field`/`Index` read views assigned to hidden
  temporaries never drop the previous view or acquire ownership (`%d`/slot 3
  stores `false`/`0`, affine enum flag stays `0`); `emit_enum_arm_bindings`
  also sets affine enum-field binding flags on owned. D323 widens C-ABI lists
  on both LLVM and owned to immediate affine `Option[Str]`/`Result[Str, Str]`
  elements (`List[Option[Str]]`, `List[Result[Str, Str]]`) using 24-byte C
  rows (`%T.COptionStr`/`%T.CResultStr`), 32-byte owned internal enum rows,
  and the existing affine string ownership transfer/cloning rules; D324 makes
  C-ABI `Option[List[...]]` compose with D323 affine enum list elements
  (`Option[List[Option[Str]]]`, `Option[List[Result[Str, Str]]]`); D325
  extends recursive nested list element chains to affine
  `Option[Str]`/`Result[Str, Str]` leaves (`List[List[Option[Str]]]`,
  `List[List[Result[Str, Str]]]`, `Option[List[List[Option[Str]]]]`,
  `Option[List[List[Result[Str, Str]]]]`) on both LLVM and owned; D326 adds
  `Option[List[...]]` as a list element on both backends
  (`List[Option[List[Int]]]`, `List[Option[List[Str]]]`, nested
  `List[List[Option[List[Int]]]]`, `List[Option[List[Option[Str]]]]`) with
  24-byte `%T.COptionList` C rows and recursive nested payload conversion;
  D327 adds direct C-ABI nested scalar options
  `Option[Option[Int]]`/`Option[Option[Bool]]` on LLVM, owned x86-64, and
  wasm32 with 24-byte `%T.COptionOption { i64, %T.COption }` values,
  normalized outer/inner tags, zeroed `None` payloads, and `Bool` payload
  masking; D328 adds direct nested scalar option list rows
  (`List[Option[Option[Int]]]`, `List[Option[Option[Bool]]]`, and nested
  compositions) on all three targets with 24-byte `%T.COptionOption` rows
  and in-place normalization. D343 adds C-ABI lists of scalar-payload user
  enum elements (zero or one `Int`/`Bool` payload per variant; `List[E]`,
  nested `List[List[E]]`, `Option[List[E]]`, and compositions with existing
  list element types) on LLVM and owned x86-64 using 16-byte
  `%T.CEnum { tag, payload }` rows, unit-variant zero payloads, `Bool`
  non-zero-to-true normalization, and out-of-range tag normalization to the
  last variant; D344 extends the same 16-byte row to standalone scalar-payload
  user-enum parameters/returns, D418 generalizes standalone and list-element
  scalar-payload user enums to any number of `Int`/`Bool` fields per variant
  with per-wide-enum `%T.CEnum_<Name>` rows, shared `abi.rs` SysV memory
  placement for multi-field enums, D419 extends C-ABI `Option`/`Result`
  payload values and list rows over scalar user enums to any number of
  `Int`/`Bool` fields per variant with widened
  `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows, shared `abi.rs`
  `byval`/hidden-`sret` memory placement, LLVM/owned/wasm conversions, and
  differential/wasm tests, D421 extends C-ABI `Option`/`Result` payload
  values and list rows over fixed-width scalar vectors to
  `%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` rows of
  `1 + max(payload C words)` `i64` words with shared `abi.rs` memory
  placement, LLVM/owned/wasm conversions, and differential/wasm tests, D346
  extends the C-ABI list path to
  affine-payload user enums with a 24-byte `%T.CEnumAffine` row and string
  ownership transfer/cloning, D347 extends the same row to standalone
  affine-payload user-enum parameters/returns on LLVM and owned x86-64, and
  D349 adds standalone two-element scalar structural tuples
  `(Int|Bool, Int|Bool)` with 16-byte `%T.CTuple2 { i64, i64 }` values,
  direct two-register SysV passing, wasm flattened aggregate calls, and
  `Bool` zero/one normalization, D350 adds those tuples as C-ABI list
  elements (`List[T]`, nested lists, `Option[List[...]]`) with normalized
  16-byte rows on LLVM, owned x86-64, and wasm, D417 generalizes
  standalone and list-element scalar structural tuples to any arity of at
  least two `Int`/`Bool` elements with `%T.CTuple<N>` rows, shared
  `abi.rs` SysV memory placement for three-or-more-element tuples, and
  both-backend/wasm differential coverage, D351 adds standalone
  `Option[(Int|Bool, Int|Bool)]` and
  `Result[(Int|Bool, Int|Bool), (Int|Bool, Int|Bool)]` C-ABI values as
  24-byte `%T.COptionTuple`/`%T.CResultTuple { i64, %T.CTuple2 }` aggregates
  with tag and `Bool` normalization, zeroed inactive `Option` payloads,
  native `byval`/hidden-`sret` passing, wasm sret-plus-three-flattened-`i64`
  calls, backend differential fixtures, and wasm fixture/Node host coverage,
  and D352 adds those tuple-backed `Option`/`Result` values as C-ABI list
  elements (`List[Option[...]]`, `List[Result[...]]`, nested lists, and
  `Option[List[...]]` compositions) with 24-byte normalized rows on LLVM,
  owned x86-64, and wasm plus backend/wasm fixtures, D353 adds standalone
  one- or two-field scalar user structs as 16-byte `%T.CStruct_<Name>`
  C-ABI values with `Bool` normalization, zeroed absent words, backend
  differential fixtures, and wasm fixture/Node host coverage, D354 adds
  those scalar user structs as C-ABI list rows (`List[S]`, nested lists, and
  `Option[List[S]]` compositions) with fixed 16-byte C rows, stride-aware
  internal conversion (8/16-byte owned struct rows), `Bool` normalization,
  zeroed absent second words, backend differential fixtures, and wasm
  fixture/Node host coverage, and D355 adds standalone
  `Option[S]`/`Result[S1, S2]` values over those scalar structs as 24-byte
  `%T.COptionStruct`/`%T.CResultStruct` aggregates with tag and struct-word
  normalization, zeroed inactive payloads, SysV `byval`/hidden-`sret`
  passing, wasm sret-plus-three-flattened-`i64` calls, backend differential
  fixtures, and wasm fixture/Node host coverage, and D356 adds those
  struct-payload `Option`/`Result` values as C-ABI list rows
  (`List[Option[S]]`/`List[Result[S1, S2]]`, nested lists, and
  `Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
  internal enum rows (16/24 bytes), tag/word normalization, zeroed
  inactive/absent words, backend differential fixtures, and wasm fixture/Node
  host coverage, and D357 adds standalone `Option[E]`/`Result[E1, E2]` C-ABI
  values over scalar-payload user enums as 24-byte
  `%T.COptionEnum`/`%T.CResultEnum` aggregates with outer/inner tag and
  `Bool` normalization, zeroed inactive `None` payloads, SysV
  `byval`/hidden-`sret` passing, wasm sret-plus-three-flattened-`i64` calls,
  backend differential fixtures, and wasm fixture/Node host coverage, and
  D358 adds those enum-payload `Option`/`Result` values as C-ABI list rows
  (`List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
  `Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
  internal enum rows (16/24 bytes), outer/inner tag and `Bool` normalization,
  zeroed inactive `None` inner words, backend differential fixtures, and wasm
  fixture/Node host coverage, D359 adds standalone mixed scalar/`Str`
  `Result` values (`Result[Int|Bool, Str]`/`Result[Str, Int|Bool]`) as 24-byte
  `%T.CResultMixed` aggregates with normalized tags, zeroed inactive scalar
  words, tag-branching string transfer/cloning, SysV `byval`/hidden-`sret`
  passing, wasm sret-plus-three-flattened-`i64` calls, backend differential
  fixtures, and wasm fixture/Node host coverage, and D360 adds those mixed
  scalar/`Str` `Result` values as C-ABI list rows
  (`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`, nested lists,
  and `Option[List[...]]` compositions) with fixed 24-byte `%T.CResultMixed`
  rows, stride-aware 32-byte internal enum rows, tag and `Bool`
  normalization, zeroed inactive scalar words, tag-branching string
  transfer/cloning, backend differential fixtures, and wasm fixture/Node host
  coverage, and D361 generalizes standalone enum-shaped `Option`/`Result`
  values to built-in scalar `Option`/`Result` payloads
  (`Option[Result[...]]`, `Result[Option[...], ...]`,
  `Result[Result[...], ...]`) with the same 24-byte
  `%T.COptionEnum`/`%T.CResultEnum` aggregates, inner tag/`Bool`/
  inactive-`None` normalization, backend differential fixtures, and wasm
  fixture/Node host coverage, and D362 adds those built-in-payload
  `Option`/`Result` values as C-ABI list rows (`List[Option[Result[...]]]`,
  `List[Result[Option[...], ...]]`, combinations with user-enum payloads,
  recursively nested lists, and `Option[List[...]]` compositions) with fixed
  24-byte C rows, stride-aware internal enum rows derived from the
  two-qword payload layout, outer/inner tag and `Bool` normalization, zeroed
  inactive `None` inner words, backend differential fixtures, and wasm
  fixture/Node host coverage.
  D329
  aligns owned x86-64 C-ABI `Bool` payload
  normalization with LLVM's non-zero-to-true rule (`icmp ne 0`) for scalar
  and nested scalar `Option`/`Result` values and list rows (`test`/`setne`),
  while direct scalar `Bool` and `List[Bool]` element byte/qword conversions
  keep low-bit `i1` semantics. D330 adds owned x86-64 internal nested affine
  enum payload fields (for example `Option[Option[Str]]`, `Option[Box]`,
  `Result[Option[Str], Option[Str]]`, and lists of those): recursive qword
  layout sizing, nested field move/flag clearing, deep clone and recursive
  drop using dedicated per-depth temp slots, and match binding support. D331
  adds hidden-sret returns for internal enum values wider than four qwords
  (for example `Option[Option[Str]]` and `Option[Box]`), shifting the hidden
  sret pointer into `rdi` and limiting such functions and calls to five GP
  parameters, matching the existing tuple/list/wide-struct sret convention.
  D332 adds owned struct fields holding scalar and affine enum-shaped values
  (`Option`/`Result`/user enums, including nested fields and
  `List[Option[Str]]`): fields occupy inline enum qwords within
  `SCRATCH_STRIDE`, structs with affine enum fields are affine values, struct
  clone/drop and field assignment recurse through the enum helpers, and
  `ref`/`mut ref` parameters and struct returns carry them unchanged. Lists of
  affine structs remain `rvalue-list`/`local-type` rejections. D333 adds owned
  struct fields holding tuple values (`tuple_qwords` shapes including nested
  tuples and affine `Str` leaves): struct clone/drop recurse through the tuple
  helpers and tuple field assignment drops the previous affine tuple before
  storing, including nested tuple-field places. D334 extends owned tuple
  elements to lists, enum-shaped values (including affine options/results and
  nested payloads), and vectors with recursive clone/drop, destructuring, and
  nested tuple-field assignment. D335 extends owned tuple elements to affine
  struct values with recursive layout/clone/drop, destructuring, and nested
  tuple-field assignment. D336 extends owned lists to affine struct elements
  with owned literal moves, deep clone/drop per element, index assignment
  dropping the replaced value, and struct/tuple/enum/option compositions.
  D337 extends owned enum payload fields to struct values (copy or affine)
  with inline layout, deep clone/drop, match bindings, and `Option`/`Result`
  compositions. D338 extends owned nested lists to copy and affine struct
  leaves (including nested `Option[Struct]`/`Result[Struct, Struct]` leaves)
  with recursive deep clone/drop, inner-list index assignment, and
  struct/enum/option/tuple compositions; nested non-struct enum leaves and
  nested `Option[Option[Str]]` leaves remain `rvalue-list`/`local-type`
  rejections.
  `extern "Rust"` remains limited to `Int`/`Bool`/borrowed `Str`; unsupported
  extern shapes stay explicit `extern-signature` rejections.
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
  Cargo outside tests. Under `OCTO_BACKEND=owned`, `export "Rust"` uses the
  same pinned profile with wrappers limited to six GP argument slots (else
  `export-signature`), and `--rust-crate` archives the owned library assembly
  through the backend-tagged library cache while generating identical crate
  files to the LLVM path; wasm targets and non-default profiles stay
  rejected.
- **Owned internal nested enum pitfalls (D330):** affine enum fields may nest
  recursively (`Option[Option[Str]]`, `Option[Box]`,
  `Result[Option[Str], Option[Str]]`); `enum_field_shape` accepts affine
  nested enum info, `enum_is_affine` participates in `EnumLit` field
  validation, and nested field moves clear the source enum flag. Deep clone
  and recursive drop use the dedicated `enum_temp_base` per-depth slots
  (`enum_temp_slot`, four qwords per depth) because list temp slots are
  reserved for list recursion; keep the scratch-field address direction
  (`scratch_lea(dest) + 8*offset`) when building nested destination pointers.
  Enum returns wider than four qwords use a hidden `sret` pointer in `rdi`
  (D331) and therefore cap the function/call at five GP parameters; do not
  route them through the four-register `rax`/`rdx`/`rcx`/`r8` enum return
  path.
- **Owned struct enum-field pitfalls (D332):** `payload_qwords` accepts
  enum-shaped struct fields through `enum_info_ty`, and `struct_layout`
  marks a struct affine when any field is `ty_is_affine` or
  `enum_is_affine`; keep that pairing when extending field shapes, otherwise
  affine enum fields would be copied/dropped as scalar. Affine enum field
  `.clone()` is platform `Place::Field`-based (validation and both enum
  rvalue emitters), field assignment drops the previous affine enum through
  `emit_drop_enum_at` before storing, and struct clone/drop use the existing
  `emit_clone_enum_at`/`emit_drop_enum_at` helpers with the per-depth
  `enum_temp_slot` area. Struct fields of `Tuple`/`Vector` remain as before;
  lists of affine structs were later enabled by D336.
- **Owned struct tuple-field pitfalls (D333):** `payload_qwords` accepts tuple
  fields through `tuple_qwords`, and `struct_clone_supported` requires a valid
  `tuple_layout`. Struct clone/deep-drop reuse `emit_tuple_clone_from_place` /
  `emit_drop_tuple_at` rather than new tuple code paths; `emit_drop_tuple_at`
  takes a place/struct base pointer slot plus a qword base offset, so keep
  the root pointer stable per field when dropping struct tuple fields.
  Tuple-field `AssignPlace` must drop the old affine tuple before storing
  (both struct-field and nested tuple-field targets) and mark the owning root
  flag; lists of affine structs were later enabled by D336.
- **Owned tuple container-element pitfalls (D334):** `tuple_elem_qwords`
  accepts owned lists, every valid enum-shaped type, and vectors within
  `SCRATCH_STRIDE`, and `tuple_is_affine` includes `enum_is_affine`. Tuple
  clone/drop helpers thread a `depth` for list/enum temp slots; keep nested
  tuple recursion on the same depth and only increment on enum recursion.
  When passing a pointer slot into `emit_drop_tuple_at` from struct-field
  drop, use `extra_slot` rather than `enum_temp_slot(0, 0)`, because nested
  enum tuple elements reuse `enum_temp_slot(depth, 0)` and would clobber the
  base pointer. Tuple destructuring must handle list/enum/vector/struct locals
  and wildcard affine drops; nested tuple-place assignment through a tuple
  base handles list/enum/vector values and drops replaced affine values.
  D335 lifts the non-affine struct filter in `tuple_elem_qwords`; affine
  struct tuple elements use the address-based `emit_clone_struct_fields_at` /
  `emit_drop_struct_at` helpers with `enum_temp_slot(depth, 0)`/`(depth, 1)`
  per struct field and recursion, and composite depth accounting
  (`type_list_depth`/`type_temp_depth`) includes struct/enum/tuple nesting so
  nested leaf helpers never address unallocated slots.
- **Owned enum struct-field pitfalls (D337):** `enum_field_shape` accepts
  `Ty::Struct` layouts with inline qwords and `layout.affine`; literal
  emission clears the affine struct source flag only for owned moves, match
  bindings copy qwords and set the struct local flag, and clone/drop use
  `emit_clone_struct_fields_at`/`emit_drop_struct_at` with enum temp slots
  (`depth` slots 0/1, recursion at `depth + 1`). Keep `Option[Struct]` and
  `Result[Struct, Struct]` on the same enum field path; wide struct payloads
  inherit D331's hidden-sret return cap.
- **Owned tuple-list pitfalls (D341):** `list_elem_ty` accepts `Ty::Tuple(_)`
  and `list_ty_value_ok` checks `tuple_layout`; strides are
  `tuple_qwords * 8`. Affine tuple list literals use `Init::Owned` locals and
  clear the source drop flag, clone/drop loop through
  `emit_clone_tuple_at`/`emit_drop_tuple_at` with list depth slots 5/6, and
  `Place::Index` tuple assignment drops the replaced affine tuple before
  storing qwords. `emit_tuple_rvalue_to_block` handles `RValue::Index` tuple
  reads; nested lists ending in tuple leaves reuse the list nesting loop.
- **Owned scalar user-enum C-ABI value pitfalls (D344/D418):**
  `c_abi_scalar_user_enum_value_ty` gates standalone `Ty::Enum` owned C-ABI
  values; `c_abi_param_slots`/`c_abi_export_ret_ok` now take `program` so the
  definition-aware scalar profile is checked. D418 admits any number of
  `Int`/`Bool` fields per variant: zero-/one-field enums remain two-GP-slot
  16-byte `{tag, payload}` rows, while multi-field enums use
  `(1 + max_fields).max(2)`-word rows (`%T.CEnum_<Name>`) passed in memory
  (`byval` parameter and hidden `sret` return through shared `abi.rs`
  `c_abi_scalar_user_enum_passing`); active `Int` copies, active `Bool`
  normalizes `0`/`1`, and inactive field words zero. `emit_user_enum_normalize`
  shares tag/payload normalization between export/extern arguments and
  returns; owned export wrappers stage the raw C row in 32-byte blocks (like
  scalar `Option`/`Result`), and extern calls return it in `rax`/`rdx`
  (multi-field rows spill through the same staging/sret paths sized by
  `c_abi_scalar_user_enum_c_qwords`). Scalar user-enum values are non-affine,
  so conversion allocates nothing and never calls `octo_alloc`/`octo_free`/
  `octo_str_clone`.
- **Scalar user-enum `Option`/`Result` C-ABI value and list pitfalls
  (D357/D358/D419):**
  `c_abi_user_enums_ok`/`c_abi_type_enums_ok` require the scalar user-enum
  profile (zero or one `Int`/`Bool` field per variant through D357/D358;
  any number of fields per variant from D419) for both payload enums of
  standalone `Option[E]`/`Result[E1, E2]` and, in the list element
  recurrences, for `Option[E]`/`Result[E1, E2]` rows too (affine enum
  payloads inside list `Option`/`Result` stay rejected even though bare
  `List[Enum]` accepts affine enums). LLVM emits
  `%T.COptionEnum`/`%T.CResultEnum = { i64, i64, i64 }` only when used and
  dispatches through the existing option/result conversion entries, reusing
  `emit_cabi_scalar_user_enum_from_octo`/`emit_octo_scalar_user_enum_from_cabi`
  for the inner enum; field 0 is the normalized outer tag, field 1 the
  normalized inner variant tag, field 2 the normalized inner payload, and an
  inactive `None` zeroes fields 1/2. Native SysV uses `byval`/hidden `sret`
  (24-byte aggregate); wasm32 uses an out-pointer plus three flattened `i64`
  arguments. Owned x86-64 classifies both as 24-byte large aggregates,
  excludes them from the generic large-aggregate arm while keeping them in
  the scalar-`Value` extern-call argument validation branch (otherwise owned
  reports `unsupported: call-arg-mode`), reuses
  `emit_user_enum_normalize`, and returns via the hidden `sret` path.
  D358 also admits these values as C-ABI list rows (`List[Option[E]]`/
  `List[Result[E1, E2]]`, nested lists, and `Option[List[...]]`
  compositions): LLVM selects `%T.COptionEnum`/`%T.CResultEnum` in both
  `c_elem_ll` list conversions; owned x86-64 adds
  `c_abi_enum_option_list_ty`/`c_abi_enum_result_list_ty`, includes them in
  all four extern/export list guard chains and allocation stride branches,
  and uses stride-aware `emit_c_enum_enum_list_row`/
  `emit_internal_enum_enum_list_row` (fixed 24-byte C rows versus 16/24-byte
  internal enum rows) with outer/inner tag normalization via
  `emit_user_enum_normalize` and zeroed inactive `None` inner words.
  D419 widens rows whose payload scalar user enums have multi-field variants:
  `abi.rs` adds defs-aware `c_abi_enum_payload_c_words`,
  `c_abi_enum_option_c_words` (`1 + payload words`),
  `c_abi_enum_result_c_words` (`1 + max(ok, err)` words), and
  `c_abi_large_bytes_with_defs`; LLVM emits
  `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` only for wide rows and
  loops payload words with inactive/short-side zeroing, keeping legacy
  `%T.COptionEnum`/`%T.CResultEnum` for zero-/one-field payloads; owned
  x86-64 classifies enum-payload rows as memory aggregates sized by those
  helper words (`sret`/`byval`), normalizes wide rows through
  `emit_wide_enum_option_row`/`emit_wide_enum_result_row` (outer tag `0`/`1`,
  inner enum tag/field normalization, zeroed inactive/short-side words), and
  uses row-specific C and internal list strides (48 bytes for `Option[Wide]`
  and `Result[Wide, Wide3]` in the D419 fixtures). wasm32 flattens widened
  rows as an out-pointer plus one `i64` per C row word and uses matching wide
  list strides.
- **Mixed scalar/`Str` `Result` C-ABI pitfalls (D359/D360):**
  `c_abi_class` maps each standalone `Result[Int|Bool, Str]`/
  `Result[Str, Int|Bool]` direction to `MixedStrResult` (LLVM
  `%T.CResultMixed = { i64, i64, i64 }`, owned `c_abi_mixed_str_result_ty`).
  D360 additionally admits these values inside `List[Result[...]]` (and
  nested/`Option[List[...]]` compositions). D366 admits standalone
  `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values and
  `List[Option[Result[...]]]` rows as 32-byte `%T.COptionMixedResult = { i64,
  %T.CResultMixed }`: the outer tag normalizes `0`=`Some`/non-zero=`None`,
  `None` zeroes the inner mixed result without transferring or cloning a
  string, and `Some` delegates to the D359 conversion; internal owned rows
  are 40 bytes (five qwords), native SysV passes 32-byte values via
  `byval`/hidden `sret`, and wasm32 passes four flattened `i64` arguments
  plus a 32-byte out buffer. D367 adds standalone `Option[Result[Str, Str]]`
  values and `List[Option[Result[Str, Str]]]` rows as 32-byte
  `%T.COptionStrResult = { i64, %T.CResultStr }`: the outer tag normalizes
  `0`=`Some`/non-zero=`None`, `None` zeroes the inner str result without
  transferring or cloning, and `Some` delegates to the D104 conversion;
  internal owned rows are the same 40-byte five-qword layout (outer tag,
  inner tag, ptr, len, owned flag), native SysV uses `byval`/hidden `sret`,
  and wasm32 passes flattened outer/inner tag, 32-bit pointer, and length
  fields plus a 32-byte out buffer. D368 adds standalone
  `Option[Option[Str]]` values and `List[Option[Option[Str]]]` rows as
  32-byte `%T.COptionOptionStr = { i64, %T.COptionStr }`: outer tag
  normalization `0`=`Some`/non-zero=`None`, outer `None` zeroes the inner
  option without transferring or cloning, and outer `Some` delegates to the
  D101 `Option[Str]` conversion; internal owned rows are the same 40-byte
  five-qword layout (outer tag, inner tag, ptr, len, owned flag), native SysV
  uses `byval`/hidden `sret`, and wasm32 uses a 32-byte out buffer plus
  flattened outer/inner tag, 32-bit pointer, and length fields. D369 adds
  standalone `Option[Option[Option[Str]]]` values and
  `List[Option[Option[Option[Str]]]]` rows as 40-byte
  `%T.COptionOptionOptionStr = { i64, %T.COptionOptionStr }`: outer/mid tag
  normalization, zeroed inner `None` payloads, and delegation to the D368
  conversion for transfer/cloning; internal owned rows are 48-byte six-qword
  layouts (outer tag, mid tag, inner tag, ptr, len, owned flag), native SysV
  uses `byval`/hidden `sret`, and wasm32 uses a 40-byte out buffer plus
  flattened outer/mid/inner tag, 32-bit pointer, and length fields. D370 adds
  standalone `Option[Option[Option[Option[Str]]]]` values and
  `List[Option[Option[Option[Option[Str]]]]]` rows as 48-byte
  `%T.COptionOptionOptionOptionStr = { i64, %T.COptionOptionOptionStr }`:
  outer/mid/inner-tag normalization, zeroed deeper `None` payloads, and
  delegation to the D369 conversion for transfer/cloning; internal owned rows
  are 56-byte seven-qword layouts (outer tag, tag2, tag3, inner tag, ptr, len,
  owned flag), native SysV uses `byval`/hidden `sret`, and wasm32 uses a
  48-byte out buffer plus flattened four tags, 32-bit pointer, and length
  fields. D371 generalizes the affine nested `Str` option profile to depths
  two through sixty-three (D422 raises the bound from thirty-one): LLVM emits
  the `%T.COption...Str = { i64, prev }` chain dynamically up to the deepest
  depth in use, conversions recurse per depth down to the D101 `Option[Str]`
  base (any inactive tag zeroes all deeper aggregates without transferring or
  cloning; all-`Some` transfers or clones once), owned x86-64 widens the
  depth predicate to `2..=63` and sizes wrapper frames/staging dynamically
  for `depth+3` qwords (D379 removed the old 34-qword scratch stride), and
  wasm32 uses `8*(depth+2)`-byte out buffers/rows with `depth` flattened tags,
  32-bit pointer, and length. D372 adds standalone
  `Result[Option[Str], Option[Str]]` values and
  `List[Result[Option[Str], Option[Str]]]` rows (including nested lists and
  `Option[List[...]]` compositions) as 32-byte
  `%T.CResultOptionStr = { i64, %T.COptionStr }`: the result tag and the
  active option tag normalize independently to `0`/`1`, an active `Some`
  transfers an owned buffer or clones a borrowed literal through
  `octo_str_clone`, and option `None` zeroes the payload without ownership;
  internal owned rows are 40-byte five-qword layouts, owned x86-64 adds
  standalone extern/export conversions and
  `emit_c_option_str_result_list_row`/
  `emit_internal_option_str_result_list_row`, and wasm32 uses 32-byte out
  buffers/rows. D373 extends the same 32-byte aggregate and 40-byte internal
  rows to asymmetric `Result[Option[Str], Str]`/`Result[Str, Option[Str]]`
  values and list rows: an `Option[Str]` side normalizes its option tag and
  transfers or clones the active string, while a plain `Str` side ignores any
  incoming option tag, emits canonical tag `0`, takes ownership of the active
  buffer, and places the plain string at the shared payload start in internal
  rows. D375 keeps the shape predicates centralized (`abi.rs`
  `c_abi_class_predicates!` and `CAbiOptionStrResultShape`; `x86_64.rs`
  aliases them instead of re-matching `Ty::Result`), and adds shared
  `backend.rs` host/bridge compilation helpers for future differential
  fixtures. D374 extends the profile to outer-option
  `Option[Result[Option[Str], Option[Str]]]`,
  `Option[Result[Option[Str], Str]]`, and
  `Option[Result[Str, Option[Str]]]` values and `List[...]` rows (including
  nested lists and `Option[List[...]]` compositions) as 40-byte
  `%T.COptionOptionStrResult = { i64, %T.CResultOptionStr }` aggregates and
  stride-aware 48-byte internal rows: the outer tag normalizes `0`=`Some`/
  non-zero `1`=`None`, `None` zeroes the inner result, option tag, `ptr`, and
  `len` without transfer or clone, and `Some` delegates to the D372/D373
  conversion. `Result`
  over mixed-result payloads, `Result[Option[Str], Option[List[...]]]`,
  deeper option nesting inside `Result`, `Option[Option[Result[...]]]`,
  `Option[Result[Option[Option[Str]], Str]]`,
  `Option[Result[Option[Str], Int]]`, and
  `Option[Result[Option[Str], Option[List[...]]]]` stay rejected; affine
  direct nested `Str` options deeper than depth sixty-three stay rejected
  (D371/D422).
  Field 0
  is the normalized tag (`0` `Ok`, non-zero `1` `Err`);
  field 1/2 are the active scalar in field 1 with zeroed field 2, or
  `(ptr, len)` for an active `Str`. Convert directions with tag branches so an
  inactive `Str` side is never cloned/transferred; octo->C clones non-owned
  strings via `octo_str_clone` and C->octo takes ownership of the active
  incoming buffer (`owned = true`) and builds an empty non-owned string for
  the inactive side. For list rows the C stride is fixed 24 bytes while
  internal owned rows are 32-byte enum layouts (`{tag, ptr, len, owned}` on
  the `Str` side); owned x86-64 adds mixed-result list guards to all eight
  extern/export list guard chains, allocation/loop stride branches, and both
  conversion directions (`emit_c_mixed_str_result_list_row`/
  `emit_internal_mixed_str_result_list_row` with tag/`Bool` normalization and
  zeroed inactive words). When extending the mixed `Result` classifier, update
  every negative assertion in `abi.rs`/`resolve.rs`/`machine_ir.rs` that uses a
  now-admitted shape. Owned x86-64
  includes `c_abi_mixed_str_result_ty` in `c_abi_large_ty` and must handle it
  in both export-wrapper and extern-call argument/return conversion branches
  (a missed branch reports `unsupported: extern-signature`/
  `call-arg-mode`); wasm32 flattens to an out-pointer plus three `i64`
  arguments. When extending the mixed `Result` classifier, update every
  negative assertion in `abi.rs`/`resolve.rs`/`machine_ir.rs` that uses a now
  admitted shape.
- **Built-in scalar `Option`/`Result` payload enum-shaped C-ABI pitfalls
  (D361):**
  `abi.rs`, `machine_ir.rs`, and `x86_64.rs` share a scalar enum-shaped
  payload predicate accepting a scalar-payload user enum, a scalar
  `Option[Int|Bool]`, or a scalar `Result[Int|Bool, Int|Bool]` as the payload
  of a standalone `Option`/`Result` (`EnumOption`/`EnumResult`). Keep
  `Option[Option[Int|Bool]]` on its `NestedScalarOption`/`%T.COptionOption`
  path: `abi.rs`/`machine_ir.rs` rely on arm order while the owned
  `c_abi_enum_option_ty` must explicitly exclude
  `c_abi_nested_scalar_option_ty` and `c_abi_scalar_option_ty`; owned
  `c_abi_enum_result_ty` likewise excludes `c_abi_scalar_result_ty` so
  plain/plain `Result[Int|Bool, Int|Bool]` keeps `%T.CResult`. D424 admits
  `Result` sides mixing plain `Int`/`Bool` with enum-shaped scalar sides:
  plain sides use conceptual two-word `{value, 0}` side rows (`Bool`
  normalized non-zero-to-true, padding zeroed), narrow both-enum-shaped
  pairs keep the 24-byte `%T.CResultEnum`, wider mixed pairs use
  `%T.CResultEnum_<OkTag>_<ErrTag>` rows sized
  `1 + max(payload C words)` with `Int`/`Bool`/enum-name/`Option`/`Result`
  tags, and LLVM helper side conversions (`emit_cabi_enum_side_words_from_octo`/
  `emit_octo_enum_side_from_words`) feed the same named-row conversion in
  both directions. Nested built-in options such as
  `Result[Option[Option[Int]], Int]` stay rejected (superseded by D425:
  nested safe enum-shaped scalar `Option`/`Result` compositions over nested
  scalar option chains and plain scalars are accepted as `Result` sides,
  standalone values, and list rows, while user enums inside nested composites
  and non-scalar sides stay rejected). D425 guards pure scalar `Option`
  chains of depth 64+ from being reclassified as enum-shaped sides via
  `is_c_abi_pure_scalar_option_chain` in `abi.rs`/`machine_ir.rs`/`x86_64.rs`,
  recurses `c_abi_enum_payload_c_words`, and tags nested LLVM rows as
  `Option_<inner>`/`Result_<ok>_<err>`. LLVM dispatches inner
  conversions through `emit_cabi_enum_shape_from_octo`/
  `emit_octo_enum_shape_from_cabi`, selecting `%T.CEnum`/`%T.COption`/
  `%T.CResult` extraction via `cabi_enum_payload_llvm`, and
  `c_abi_uses_scalar_option` recurses through `Result` so `%T.COption` is
  declared when nested in an inner result payload. D425 side-word conversion
  special-cases nested scalar `Option` chains whose LLVM C type is a nested
  `{ i64, %T.COption... }` struct rather than a flat `i64` row: use
  `emit_cabi_nested_scalar_option_fields` to extract flat words and
  `emit_build_cabi_nested_scalar_option` plus
  `emit_octo_nested_scalar_option_from_cabi` to rebuild before extracting
  words. Owned x86-64 reuses
  `emit_user_enum_normalize` because `enum_info_ty` already models scalar
  `Option` (Some/None) and `Result` (Ok/Err) as two-qword enums, and D425
  extends `emit_enum_payload_row_norm` into offset-based recursion over
  nested `Option`/`Result` rows (`emit_wide_scalar_user_enum_row_at` keeps
  base pointer registers unmodified and preserves `rax`). D362
  generalizes both `abi.rs`/`machine_ir.rs` list-element predicates and the
  owned `c_abi_enum_option_list_ty`/`c_abi_enum_result_list_ty` predicates to
  the same scalar enum-shaped payload predicate, so built-in-payload list
  rows reuse the D358 `enumopt` row conversion/normalization and
  `enum_info_ty`-derived stride (24 bytes for a two-qword scalar payload).
  Mixed scalar/`Str` `Result` payload rows remain rejected, and
  `Option[Option[...]]` list rows stay on their D328 path. D363 generalizes
  the nested scalar option predicates to depths 2–3 over `Int`/`Bool`,
  emitting `%T.COptionOptionOption = { i64, %T.COptionOption }` (32 bytes)
  only when used; SysV passes/returns 32 bytes via `byval`/hidden `sret`,
  wasm uses a 32-byte sret out buffer plus four flattened `i64` arguments,
  and owned x86-64 uses 32-byte stack staging and 32-byte list-row strides.
  D364 generalizes the nested scalar option predicates to depths 2–4 over
  `Int`/`Bool`, emitting
  `%T.COptionOptionOptionOption = { i64, %T.COptionOptionOption }` (40 bytes)
  only when used; SysV passes/returns 40 bytes via `byval`/hidden `sret`,
  wasm uses a 40-byte sret out buffer plus five flattened `i64` arguments,
  and owned x86-64 uses 40-byte wrapper staging blocks/list-row strides and a
  five-qword hidden-sret buffer (`[rbp - 160]`) for wide internal enum
  returns. D365 removes the fixed depth-four cap: the predicates accept
  depths `2..=63` over `Int`/`Bool` (D422 raises the shared bound from 31;
  owned scratch is dynamically sized since D379), LLVM emits `%T.COption...` named
  types recursively for every depth
  in use, wasm uses an `8*(depth+1)`-byte sret out buffer plus `depth+1`
  flattened `i64` arguments, and owned x86-64 dynamically sizes wrapper
  frames (`top_base = max(160, 64 + 8*(depth+1))`), staging blocks
  (`max(4, depth+1)` qwords), hidden-sret buffers, normalization slots, and
  list-row strides. Depth sixty-four or deeper remains rejected. When
  admitting a new payload shape, update negative assertions across
  `abi.rs`/`resolve.rs`/`machine_ir.rs`.
- **Owned scalar user-enum C-ABI list pitfalls (D343/D418):**
  `c_abi_scalar_user_enum_ty` gates user enums whose variants have any number
  of `Int`/`Bool` fields; `c_abi_type_enums_ok`/`c_abi_list_elem_enums_ok`
  check every parameter/return shape in owned export and extern signature
  validation, while `Option`/`Result` payload and list-row checks admit
  any-width scalar user enums through the shared payload predicates (D419).
  Zero-/one-field rows are
  `{ i64 tag, i64 payload }` (16 bytes) against enum-derived internal rows;
  multi-field rows use `%T.CEnum_<Name>` with `(1 + max_fields).max(2)` words
  (tag plus one word per widest-variant field). Conversion helpers
  `emit_c_user_enum_list_row`/`emit_internal_user_enum_list_row` dispatch
  through `emit_wide_scalar_user_enum_row` for multi-field enums, normalize
  out-of-range C tags to the last variant, copy active `Int` words, normalize
  active `Bool` words via `setne`/`movzx`, and zero inactive words. Dispatch
  on `c_abi_user_enum_list_ty` must stay present in all four conversion sites
  (export arg/return, extern arg/return), and both list allocation branches
  must stride scalar user-enum rows by `c_abi_scalar_user_enum_c_qwords * 8`
  (not the 16-byte fallback) or multi-word row writes corrupt the heap; scalar
  user-enum lists are non-affine, so no string cloning or payload ownership is
  involved.
- **Owned affine user-enum C-ABI value pitfalls (D347):**
  `c_abi_type_enums_ok` admits standalone affine user enums alongside the
  scalar profile, and `c_abi_large_ty` now takes `program` so standalone
  affine enums join 24-byte aggregates (counting a memory parameter and
  hidden `sret`). Export wrappers stage the incoming stack row into the
  four-qword staging block via `emit_c_affine_user_enum_dispatch` (raw tag
  `r9`, payload `r10`, len `r11`, destination `rdx`) and convert returns from
  internal `rax`/`rdx`/`rcx`/`r8` via `emit_affine_user_enum_internal_dispatch`
  into temp slots `[rbp-104/-96/-88]` before storing through the saved
  `[rbp-56]` sret pointer; `emit_affine_user_enum_c_row_case` saves the
  destination and length in `[rbp-112]`/`[rbp-120]` across `octo_str_clone`.
  Extern calls convert arguments through `emit_affine_user_enum_internal_dispatch`
  (3-qword scratch block, clearing the local drop flag) and returns through
  `emit_c_affine_user_enum_dispatch` (owned flag set for `Str`). The native
  LLVM signature uses `ptr byval(%T.CEnumAffine)`/`ptr sret(%T.CEnumAffine)`;
  wasm32 keeps the `%T.CEnumAffine` aggregate. C-ABI extern argument lowering
  uses `!self.is_copy(param_ty)` for the ownership-transfer condition after
  the borrowed-`Str` special case.
- **Owned affine user-enum C-ABI list pitfalls (D346):**
  `c_abi_affine_user_enum_ty` gates user enums whose variants have zero or one
  `Int`/`Bool`/`Str` field with at least one `Str` variant;
  `c_abi_type_enums_ok` checks positional profiles (standalone enums stay
  scalar-only, list elements admit scalar or affine) and
  `c_abi_affine_user_enum_list_ty` selects the affine row path before the
  syntactic `c_abi_user_enum_list_ty` scalar dispatch in both conversion
  directions. C rows are 24 bytes `{tag, payload/ptr, len}` while owned
  internal enum rows are 32 bytes `{tag, payload/ptr, len, owned}`; the
  internal-to-C allocation branch must use 24-byte stride (otherwise affine
  user-enum lists fall through to the 16-byte scalar stride). Conversion
  helpers `emit_c_affine_user_enum_list_row`/`emit_internal_affine_user_enum_list_row`
  dispatch per variant: unit zeroes payload words, `Int` copies, `Bool`
  normalizes non-zero-to-true, and `Str` transfers an owned buffer or clones a
  borrowed literal with `octo_str_clone` while saving destination row/length
  in depth slots 5/6. Out-of-range tags normalize to the last variant (so a
  scalar/unit last variant ignores incoming payload pointers).
- **Owned affine user-struct C-ABI pitfalls (D426):**
  `c_abi_affine_struct_ty`/`c_abi_affine_struct_fields`/
  `c_abi_affine_struct_c_qwords` mirror `abi.rs`; `c_abi_affine_struct_list_ty`
  must be selected in every `c_abi_list_elem_ty`/nested-list branch and the
  conversion dispatchers before the scalar struct/list fallthroughs. C rows are
  `max(3, words)` qwords (`Int`/`Bool` one word each, `Str` two words) while
  internal owned rows use the internal struct layout stride (`Str` is three
  qwords with the owned flag), so list allocation and row loops must use
  `c_abi_affine_struct_c_qwords * 8` for C rows and `struct_layout.qwords * 8`
  for internal rows (for example 24 vs 32 bytes for
  `Rec { id: Int; name: Str }`). Standalone affine structs are always
  memory-passed even at three words, so the export wrapper must route them
  before the generic `c_abi_large_ty` arm (which assumes 24-byte enum-shaped
  rows); export returns up to three qwords store from `rax`/`rdx`/`rcx`
  through `emit_internal_affine_struct_row`, extern arguments stage via
  `emit_internal_affine_struct_row` (clearing the local drop flag), and
  extern returns copy the C row into another scratch block before expanding in
  place to avoid overlap. `emit_internal_affine_struct_row` saves
  destination/source pointer registers in depth slots 5/6 across
  `octo_str_clone`, and `Bool` words normalize both directions.
- **Owned affine user-struct `Option`/`Result` C-ABI pitfalls (D427):**
  machine IR and owned code classify `Option`/`Result` values and list rows
  over affine user structs as non-Copy owned/caller-owned (scalar-struct
  payloads stay Copy); therefore extern arguments lower to
  `CallArg::Owned(OwnedVal::Local)` in MIR, owned call validation must accept
  Owned for affine payloads (still rejecting `ref` locals), and codegen must
  clear the affine enum drop flag (`enum_flag_slot`) after converting the
  owned argument. Use the direction-aware helpers
  (`emit_struct_option_row_from_c`/`to_c`,
  `emit_struct_result_row_from_c`/`to_c`, `emit_struct_side_from_c`/`to_c`)
  for wide/affine payloads: `to_c` converts only the active side via a branch
  so stale inactive `Str` pointers are never cloned, clones borrowed literals
  through `emit_internal_affine_struct_row_padded`, and pads active words to
  the wider C side; `from_c` expands C `Str` `{ptr, len}` to owned internal
  three-word strings and zeroes inactive/remaining words. `Result` `to_c`
  passes distinct `{prefix}_ok`/`{prefix}_err` prefixes to avoid label
  collisions. Extern return conversion stages C words block0→block1 before
  converting into block0 to avoid overlap. List rows use the padded C stride
  (`c_abi_struct_option_qwords`/`c_abi_struct_result_qwords * 8`) against the
  internal enum layout stride, and `emit_internal_struct_enum_list_row` must
  forward `base`/`depth` to the affine helpers; scalar payloads keep the
  legacy symmetric helpers.
- **Owned affine structural tuple C-ABI pitfalls (D428):** `abi.rs`
  classifies a tuple shape with at least two elements, all leaves recursively
  `Int`/`Bool`/`Str`, and at least one `Str` leaf as `AffineTuple`; C words
  count `Int`/`Bool` one and `Str` two recursively and affine tuples always
  pass by memory (`%T.CTupleAffine<W>`). Tuple-payload `Option`/`Result` rows
  use `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` where affine
  sides are tagged `A<W>` and scalar sides keep their flattened arity, sized
  `1 + max(side C words)`. `machine_ir.rs` and owned code classify affine
  tuple values and `Option`/`Result` values over affine tuple payloads as
  non-Copy owned/caller-owned, so extern arguments lower to
  `CallArg::Owned(OwnedVal::Local)`; owned call validation must include
  `c_abi_tuple_option_ty`/`c_abi_tuple_result_ty` in the tuple branch so
  those arguments reach Owned handling instead of failing `call-arg-mode`,
  and codegen must clear the enum/tuple drop flag after conversion. Owned
  conversion helpers are offset-aware and recursive (nested tuples, `Bool`
  normalization both ways, internal `Str` is three qwords `{ptr,len,owned}`
  while C `Str` is two words) and save/restore base pointers in conv slots
  5/6 across `octo_str_clone`. C list rows use the flattened C word stride
  against `list_elem_stride_bytes`; extern returns copy C words block0→block1
  before converting to avoid overlap; `Result` `to_c` passes distinct
  `{prefix}_ok`/`{prefix}_err` prefixes to avoid label collisions. Wasm
  explicit `Str` export parameters are CStr `(ptr i32 Number, len i64 BigInt)`
  while flattened aggregate/tuple fields and row words are `i64` BigInt
  arguments; host code must free caller output buffers it allocates but must
  not free input row buffers/strings transferred to echo/sum exports (Octo
  consumes and frees them), while explicit borrowed `Str` argument buffers
  are host-freed after the call.
- **Owned affine user-enum `Option`/`Result` C-ABI pitfalls (D429):**
  `abi.rs` admits affine-payload user enums as `Option`/`Result` payloads
  and list rows through `is_c_abi_user_enum_payload_type`/
  `is_c_abi_user_enum_list_payload_type` (scalar enum OR affine enum); an
  affine enum contributes a three-word `%T.CEnumAffine` C row, so
  `c_abi_enum_payload_c_words` returns three and rows widen to
  `1 + max(payload C words)` while internal affine-enum rows are four
  qwords `{tag, ptr/val, len, owned}` and can be wider than C payloads
  (`Option[Msg]` internal 5 qwords vs C 4). Mixed scalar/affine-enum and
  plain `Int`/`Bool` `Result` sides use per-side C words (`2` for plain
  `Int`/`Bool`, scalar-enum row width, or `3` for affine enum) with padding
  and zeroing. Machine IR and owned code classify affine-enum payload
  `Option`/`Result` values as non-Copy owned/caller-owned, so extern
  arguments lower to `CallArg::Owned(OwnedVal::Local)` (owned validation
  must include `c_abi_enum_payload_has_affine` in the `CallArg::Owned`
  guard) and owned codegen clears the enum drop flag after conversion. LLVM
  forward conversions must branch with `cond_br` (not eager
  extract/select) so an inactive `None`/short-side affine payload is never
  cloned or consumed; reverse conversions stay branchless because inactive
  payloads are not dropped. Owned conversions use
  `emit_enum_side_from_c`/`to_c`, `emit_enum_option_row_from_c`/`to_c`, and
  `emit_enum_result_row_from_c`/`to_c`: `from_c` carries the C side base in
  `r8` and internal side base in `rdx`, `to_c` carries internal base in `r8`
  and C base in `rdx`, affine dispatch saves `r8`/`rdx` in its two scratch
  slots across `octo_str_clone`, and each row helper restores its
  destination register. D431 replaced the fixed one-field cases with
  `emit_affine_user_enum_c_case_body`/`emit_affine_user_enum_c_row_case_body`
  walking flattened C words against `enum_info_ty` field offsets and zeroing
  inactive/trailing words; `emit_internal_enum_enum_list_row` threads
  `base`/`depth` into conv slots 5/6 for list-row dispatch saves. Wasm32 exposes affine-enum `Option`/`Result` values
  as out-buffer pointers plus flattened row-word `i64` BigInt arguments and
  list rows through `%T.CList`, while explicit `Str` export params remain
  borrowed CStr `(ptr i32 Number, len i64 BigInt)`; hosts free returned
  output buffers/cloned strings but not transferred input row
  buffers/strings.
- **Owned mixed plain/user-struct `Result` C-ABI pitfalls (D430):**
  `abi.rs::is_c_abi_struct_result_shape` admits each `Result` side as plain
  `Int`/`Bool` (two `{value, 0}` C words, `Bool` normalized in both
  directions) or an eligible scalar/affine user struct, with at least one
  struct side and plain/plain kept as `ScalarResult`. Result rows keep
  `1 + max(ok C words, err C words)` width: narrow struct rows reuse
  `%T.CResultStruct` (for example `Result[Small, Int]` is three words), wider
  rows use `%T.CResultStruct_<Ok>_<Err>` with plain-side tags `Int`/`Bool`
  and struct-side tags; active-side words pad and inactive/short-side words
  zero in both directions. `machine_ir.rs::is_c_abi_struct_result_sides` and
  `x86_64.rs::c_abi_struct_result_sides_ty` must stay aligned on per-side
  widths, and all legacy extern/export/list-row result sites normalize payload
  words structurally (`emit_gp_agg_norm`/`emit_legacy_payload_norm_to`, D447)
  rather than through deleted flat `Bool`-flag helpers. Any affine struct side
  makes the value non-Copy
  owned/caller-owned, so extern arguments lower to
  `CallArg::Owned(OwnedVal::Local)` and owned codegen clears the enum drop
  flag after conversion while transferring/cloning only the active `Str`
  side.
- **Owned multi-field affine user-enum pitfalls (D431):**
  `abi.rs::is_c_abi_affine_user_enum_type` accepts any variant field list of
  `Int`/`Bool`/`Str` with at least one `Str` field somewhere;
  `c_abi_affine_user_enum_c_words` is `max(3, 1 + widest variant C payload
  words)` (one word per `Int`/`Bool`, two per `Str`) and
  `c_abi_affine_user_enum_passing` always uses memory placement. Rows that
  fit three words keep `%T.CEnumAffine`; wider rows use
  `%T.CEnumAffine_<Name>` and `llvm_ir.rs::cabi_affine_user_enum_llvm` is the
  single type selector. Owned `x86_64.rs::c_abi_affine_user_enum_c_qwords`
  must agree with the shared width; `type_scratch_qwords` reserves
  `c_words + 2` qwords per scratch block so dispatch save slots fit;
  `emit_c_affine_user_enum_dispatch` takes the C row base in `r8` and the
  internal base in `rdx`, while
  `emit_affine_user_enum_internal_dispatch` takes the internal base in `r8`
  and the C base in `rdx` and saves both across `octo_str_clone`. C-stride
  list rows use `c_words * 8` against internal stride
  `enum_info_ty(...).qwords * 8`; option/result side helpers thread two
  dispatch save slots and pad trailing C words to the wider sibling side.
  All existing D346/D347 three-word fixtures stay on `%T.CEnumAffine`.
- **Nested enum-shaped composition pitfalls (D432):**
  `abi.rs`/`machine_ir.rs` recurse nested `Option`/`Result` leaves over
  plain `Int`/`Bool`, scalar-payload user enums, and affine-payload user
  enums via `is_c_abi_safe_enum_option_side`/`is_c_abi_safe_enum_composite_side`
  and `is_c_abi_affine_user_enum_payload` (`side_contains_affine`), so any
  affine user enum anywhere makes the whole composition non-Copy
  owned/caller-owned (extern args lower to `CallArg::Owned(OwnedVal::Local)`
  and owned codegen clears the enum drop flag).
  `c_abi_enum_payload_c_words` recurses as `1 + max(side C words)` with
  scalar user enum C width `max(2, 1 + max_fields)` and affine user enum
  width from D431; nested C rows are tagged recursively (for example
  `%T.COptionEnum_Option_<Name>` and `%T.CResultEnum_<Ok>_<Err>`) and
  internal rows use `enum_info_ty` recursion (`%T.O_...`/`%T.R_...`). LLVM
  forward conversions branch with `cond_br` whenever a side contains an
  affine enum anywhere (`enum_payload_side_contains_affine`), while reverse
  conversions stay branchless. Owned `x86_64.rs` uses generic directional
  `emit_enum_side_from_c`/`emit_enum_side_to_c` helpers with compile-time
  offsets and per-depth temp slots: `Option`/`Result` recurse with
  `pad_words - 1`, scalar enums normalize via `emit_wide_scalar_user_enum_row_at`
  and zero from `1 + max_fields`, affine enums dispatch while saving/restoring
  `rdi`/`rsi`; `from_c` writes internal capacity and ignores extra C padding,
  `to_c` writes C capacity and zero-fills. All wide standalone/export/extern/
  list-row conversions route through `emit_enum_option_row_from_c`/`to_c` and
  `emit_enum_result_row_from_c`/`to_c`; extern wide returns copy C scratch
  row before converting; `type_scratch_qwords` and `max_temp_depth` cover
  recursive widths and extern signature types. C list strides are the padded
  C width (for example 72 bytes for 9-word nested rows, 32 bytes for 4-word
  unit rows) against internal layout strides (88 and 24 bytes respectively).
- **Nested struct/tuple composition pitfalls (D433):**
  nested `Option`/`Result` leaves over scalar/affine user structs and
  structural tuples use the same recursive predicates and width formula in
  `abi.rs`/`machine_ir.rs`, adding `c_abi_struct_payload_c_words` and
  `c_abi_tuple_payload_c_words` for leaves; named rows tag struct leaves
  `Struct_<Name>` and tuple leaves `Tuple_<arity>`/`ATuple_<words>`, and
  LLVM conversions branch whenever a side contains an affine struct/tuple
  (`enum_payload_side_contains_affine`). Owned `x86_64.rs` routes
  `Ty::Struct`/`Ty::Tuple` leaves through `emit_struct_side_from_c`/`to_c`
  and `emit_tuple_side_from_c`/`to_c`, saving base registers in
  `enum_temp_slot(depth, 0/1)` and passing saved slots 2/3 as clone-save
  slots, with zero padding to the side width (`struct_payload_internal_qwords`
  / `tuple_payload_internal_qwords`). `c_abi_enum_option_ty`/
  `c_abi_enum_result_ty` exclude struct/tuple payload/result classes so the
  dedicated top-level struct/tuple option/result paths keep handling those
  outer shapes. C list strides are 40/32/48 bytes for 5/4/6-word rows
  against matching internal layout strides.
- **Scalar structural tuple scalar-user-struct pitfalls (D446):**
  scalar structural tuple elements may now be `Int`, `Bool`, a nested scalar
  structural tuple, a fixed-width scalar vector, or a scalar user struct
  satisfying the D435 profile. `is_c_abi_scalar_tuple_type` is deliberately
  syntactic (accepting `Ty::Struct(_)`), so any decision between scalar and
  affine tuple profiles must use `is_c_abi_scalar_tuple_type_with_defs` or a
  profile-aware affine check; using the syntactic predicate first
  misclassifies `(Aff, Int)` as scalar (and panics `c_abi_scalar_tuple_arity`
  when a struct leaf count is `None`). `is_c_abi_affine_tuple_type` now takes
  `TypeDefs<'_>` and requires a real recursive `Str` leaf, so `(Leaf, Int)`
  with scalar struct `Leaf` is scalar while `(Aff, Int)` stays affine; all
  LLVM/owned/resolver sites thread `defs`/`self.defs`/`program.defs()`.
  `c_abi_scalar_tuple_arity` and `c_abi_scalar_tuple_bool_leaves` take
  `TypeDefs<'_>`; `c_abi_class` stays syntactic (tests needing the exact
  scalar/affine tuple class use the test-only `c_abi_class_with_defs`).
  Affine predicate recursion shares a `HashSet<String>` visited set through
  struct/enum fields and tuple-element checks or by-value recursive types
  overflow the stack.
- **Scalar user enum embedding pitfalls (D447):**
  scalar-payload user enums may now be scalar user struct fields, scalar
  structural tuple elements, and scalar-payload user enum variant fields.
  Embedded width is `1 + max_fields` (`c_abi_scalar_user_enum_leaf_words` in
  `abi.rs`, `c_abi_scalar_user_enum_leaf_qwords` in `x86_64.rs`) matching the
  internal enum layout, while standalone scalar user enum C rows keep the D418
  padded `max(2, 1 + max_fields)` width and D444 affine-family aggregates
  continue embedding the padded C-row width; mixing those widths corrupts
  narrow/tag-only embedded enums (for example `Tiny` embeds as one word but
  its standalone `%T.CEnum` row is two words). LLVM
  `emit_cabi_scalar_struct_field_words` emits exactly the embedded enum leaf
  words for an enum field and converts through
  `emit_cabi_scalar_user_enum_from_octo`. Owned `x86_64.rs` no longer uses
  flat `Bool`-leaf flag lists: `emit_scalar_agg_row_at`,
  `emit_gp_agg_norm`, and `emit_legacy_payload_norm_to` convert aggregate
  tails structurally, staging words through reserved `scalar_temp_slot` 0..3
  (saving/restoring `r9`/`r10`/`r11` around nested conversions), and
  `emit_scalar_user_enum_payload` normalizes single flattened variant fields
  through `emit_scalar_agg_row_at`. `c_abi_scalar_tuple_bool_leaves`,
  `c_abi_scalar_struct_leaf_bools`, and `c_abi_scalar_struct_field_leaf_bools`
  are `#[cfg(test)]`-only shape descriptors retained for `abi.rs` unit tests.
  Adding scalar temp slots increases owned frame sizes by 32 bytes; update
  deterministic frame-size expectations when those scratch slots change.
- **Scalar structural tuple vector element pitfalls (D445):**
  scalar structural tuple elements may be `Int`, `Bool`, a nested scalar
  structural tuple, or a fixed-width scalar vector `Vector[Int|Bool, N]` with
  `1 <= N <= 16`; `Vector[Str, N]`, `Option`/`Result`/`List` elements, and
  out-of-range lanes remain rejected (out-of-range lanes fail with the resolver
  `Type` `vector lane count` diagnostic, so negative tests accept either
  diagnostic). A vector element contributes its lane count to
  `c_abi_scalar_tuple_arity` and each `Bool` lane to
  `c_abi_scalar_tuple_bool_leaves`, so `%T.CTuple<N>` rows widen to one word
  per scalar leaf or vector lane and `Option`/`Result` rows widen accordingly.
  LLVM `collect_c_abi_scalar_vectors` must recurse into scalar tuple elements
  (`is_c_abi_affine_tuple_type(ty) || is_c_abi_scalar_tuple_type(ty)`) or
  `%T.CVector_<N>` rows are missing. Owned needs no D445-specific row arm
  because vectors already lower as inline qword lanes; do not assert absence
  of `octo_free@PLT` in list-allocating owned fixtures.
- **Affine scalar-payload user enum field/element pitfalls (D444):**
  scalar-payload user enums are admitted only as affine user struct fields,
  affine-payload user enum variant fields, and affine structural tuple
  elements; scalar user structs, scalar structural tuples, fixed-width scalar
  vectors, and `Option`/`Result`/`List` fields/elements still reject them.
  They are non-`Str` carriers, so an affine aggregate still needs a real `Str`
  leaf (`(SE, Str)` is accepted, `(SE, Int)` is rejected). Each contributes
  `c_abi_scalar_user_enum_c_words(max_fields) = max(2, 1 + max_fields)` C row
  words (one tag plus the widest variant's scalar leaves). LLVM converts them
  through `emit_cabi_scalar_user_enum_field_words`/
  `emit_octo_scalar_user_enum_from_words`, normalizing tags to the last variant
  on out-of-range input and normalizing `Bool` leaves. Owned `x86_64.rs`
  `emit_nested_scalar_user_enum_row_at` must use only `r9`/`r11` scratch so
  `r8`/`rdx` base registers survive nested affine conversions, and it zeroes
  inactive/pad words while emitting `setne r9b`/`movzx r9d, r9b` `Bool`
  normalization; stale rejection fixtures were rewritten to still-invalid
  shapes (`Option[Int]`-bearing enums, scalar-only aggregates without `Str`,
  `(SE, Int)` tuples) rather than removed.
- **Affine structural tuple affine struct/enum element pitfalls (D443):**
  affine structural tuple elements may be `Str`, `Int`/`Bool`, a scalar or
  affine user struct (D440 profile), an affine-payload user enum (D441
  profile), a fixed-width scalar vector, or a nested scalar/affine structural
  tuple, and at least one `Str` leaf must be present recursively; scalar-payload
  user enums and `Option`/`Result`/`List` elements remain rejected. Nested
  affine user struct/enum elements contribute their own full recursive C row
  words to `%T.CTupleAffine<W>`; `abi.rs` `c_abi_tuple_c_words` delegates to a
  visited-set `_inner` helper, and the tuple arm of
  `c_abi_affine_struct_field_has_str`/`c_abi_affine_user_enum_field_has_str`
  must require `is_c_abi_affine_tuple_type(ty) && c_abi_tuple_c_words(...).is_some()`
  so scalar tuples inside scalar structs do not become affine. Owned
  `x86_64.rs` `emit_affine_user_enum_c_row_case_body`'s `Str` clone path must
  load the pointer and length into scratch `r9`/`r10` and save the base
  registers before assigning `rdi`/`rsi`; emitting `mov rdi,[rdi+...]` then
  `mov rsi,[rdi+...]` clobbers the base when the tuple/option conversion passes
  `rdi`/`rsi` as `src`/`dst` and passes string bytes as the length (caught by
  the owned CLI differential test, pinned by a unit-test assertion). Nested
  affine struct/enum arms use the offset-aware `emit_c_affine_struct_row_at`/
  `emit_c_affine_user_enum_dispatch_at` and internal padded/dispatch mirrors.
- **Nested affine struct/enum field pitfalls (D442):**
  affine user struct and affine-payload user enum fields may be `Str`, any
  `is_c_abi_scalar_struct_field_type` scalar aggregate, an affine structural
  tuple satisfying the D439 profile, a nested affine user struct, or a nested
  affine-payload user enum, with at least one `Str` leaf recursively; nested
  affine struct/enum fields contribute their own full recursive C row words
  (structs keep `max(3, words)`, enums keep `max(3, 1 + widest variant
  payload)`). `abi.rs` profile predicates use a per-call `HashSet` visited set
  keyed `S:<name>`/`E:<name>` (insert/remove) so by-value recursive type
  definitions fail classification instead of looping; the resolver's
  `check_type_cycles` still emits the user-facing recursive-type diagnostic.
  `machine_ir.rs` and owned `x86_64.rs` mirror predicates recurse without
  visited sets on resolver-validated MIR types. LLVM converts nested fields
  with `emit_cabi_affine_struct_from_octo`/`emit_cabi_affine_user_enum_*` and
  splices their flattened words, and rebuilds via
  `emit_build_cabi_flat_row`/`emit_octo_affine_struct_from_cabi`/
  `emit_octo_affine_user_enum_from_cabi`; both collectors recurse into nested
  struct/enum fields. Owned `x86_64.rs` uses the offset-aware
  `emit_c_affine_struct_row_at`/`emit_c_affine_user_enum_dispatch_at` and
  internal padded counterparts. `Option`/`Result`/`List` fields and
  scalar-payload user-enum fields remain rejected with `E0009`, and affine
  user structs remain rejected as affine structural tuple elements.
- **Nested affine tuple affine enum field pitfalls (D441):**
  affine user enum variant fields may be `Str`, any
  `is_c_abi_scalar_struct_field_type` scalar aggregate, or an affine
  structural tuple whose elements satisfy the D439 profile, with at least one
  `Str` leaf recursively and at least two elements in each tuple; payload
  width sums per-field words (`Str` two, scalar aggregates their leaf count,
  affine tuples their recursive `c_abi_tuple_c_words`). Both `abi.rs` and the
  owned `x86_64.rs` enum predicate/width helpers must accept the tuple field,
  and `c_abi_affine_user_enum_c_words` sums tuple words fallibly. LLVM
  flattens tuple fields via `emit_cabi_affine_tuple_from_octo` and rebuilds
  them via `emit_octo_affine_tuple_from_cabi`; `collect_c_abi_affine_tuples`
  must recurse through affine enum variant fields so every
  `%T.CTupleAffine<W>` row is emitted. Owned `x86_64.rs` converts tuple
  fields with the offset-aware `emit_c_affine_tuple_row_at`/
  `emit_internal_affine_tuple_row_padded_at` helpers. Affine user struct,
  user enum, `Option`/`Result`, or list fields inside affine user enums stay
  rejected with `E0009`.
- **Nested affine tuple affine struct field pitfalls (D440):**
  affine user struct fields may be `Str`, any
  `is_c_abi_scalar_struct_field_type` scalar aggregate, or an affine
  structural tuple whose elements satisfy the D439 profile, with at least one
  `Str` leaf recursively and at least two elements in each tuple; row width
  sums per-field words (`Str` two, scalar aggregates their leaf count, affine
  tuples their recursive `c_abi_tuple_c_words`). Both `abi.rs` and the owned
  `x86_64.rs` struct predicate/width helpers must accept the tuple field, and
  `c_abi_affine_struct_c_words` sums tuple words fallibly. LLVM flattens tuple
  fields via `emit_cabi_affine_tuple_from_octo` and rebuilds them via
  `emit_octo_affine_tuple_from_cabi`; `collect_c_abi_affine_tuples` must
  recurse through affine struct fields and nested tuple elements so every
  `%T.CTupleAffine<W>` row is emitted. Owned `x86_64.rs` converts tuple fields
  with the offset-aware `emit_c_affine_tuple_row_at`/
  `emit_internal_affine_tuple_row_padded_at` helpers. Affine user struct,
  user enum, `Option`/`Result`, or list fields and tuples without `Str` leaves
  stay rejected with `E0009`.
- **Nested scalar affine tuple element pitfalls (D439):**
  affine structural tuple elements may be `Int`, `Bool`, `Str`, or any
  `is_c_abi_scalar_struct_field_type` scalar aggregate (nested scalar user
  struct, scalar structural tuple, fixed-width scalar vector `1..=16`), or a
  nested affine tuple, with at least one `Str` leaf recursively and at least two
  elements; row width sums per-element words (`Str` two, scalar struct its
  `c_abi_scalar_struct_field_leaf_count`, vector its lanes, nested tuple
  recursive). `c_abi_tuple_c_words(ty, defs)` is fallible and threads `defs`
  through tuple/option/result/affine-enum payload sizing; `c_abi_large_bytes_with_defs`
  must report affine tuple row widths before its legacy fallback. LLVM threads
  `defs` into the tuple row helpers, recurses the scalar struct/tuple/vector
  collectors into affine tuple elements so nested named helper rows are
  emitted, and flattens/rebuilds nested scalar aggregate elements through the
  D435 scalar field helpers; owned `x86_64.rs` copies/normalizes flattened
  leaves at tuple layout offsets through `emit_scalar_agg_row_at` (D447
  replaced the deleted flat `Bool`-flag helper with structure-aware scalar
  aggregate staging).
  Affine user struct, user enum, `Option`/`Result`, list, or out-of-range
  elements stay rejected with `E0009` (invalid vector element/lane shapes are
  rejected earlier by the resolver's vector rules).
- **Nested scalar affine struct field pitfalls (D438):**
  affine user struct fields may be `Str` or any
  `is_c_abi_scalar_struct_field_type` scalar field (nested scalar user struct,
  scalar structural tuple, fixed-width scalar vector `1..=16`), with at least
  one direct `Str` field; row width is `(max(3, words))` where `Str` counts two
  words and each scalar field its leaf count. LLVM flattens/rebuilds nested
  fields through the D435 scalar field helpers and recurses the
  struct/tuple/vector collectors into affine struct fields; owned `x86_64.rs`
  copies flattened leaf words directly at layout offsets using per-field leaf
  `Bool` flags to normalize nested `Bool` leaves, and
  `c_abi_large_bytes_with_defs` must include `c_abi_affine_struct_c_words` so
  wide rows report their real memory size. Affine struct/tuple,
  `Option`/`Result`, list, user-enum, or out-of-range fields stay rejected with
  `E0009`.
- **Nested scalar affine enum field pitfalls (D437):**
  affine user enum variant fields may be `Str` or any
  `is_c_abi_scalar_struct_field_type` scalar field (nested scalar user struct,
  scalar structural tuple, fixed-width scalar vector `1..=16`), with at least
  one `Str` field somewhere; row width is
  `(1 + max flattened payload words).max(3)` where `Str` counts two words and
  each scalar leaf one. LLVM flattens/rebuilds nested fields through the D435
  scalar field helpers and recurses the struct/tuple/vector collectors into
  affine enum variant fields; owned `x86_64.rs` copies flattened leaf words
  directly (no structural conversion) using leaf `Bool` flags to normalize
  nested `Bool` leaves, and export wrappers rebase `enum_temp_base` to
  `conv_base + 8 * conv_depth` with `32 * (enum_depth + 1)` extra frame bytes
  so wide affine-enum wrappers do not scribble the spill area. Affine
  struct/tuple, `Option`/`Result`, list, user-enum, or out-of-range fields stay
  rejected with `E0009`.
- **Nested scalar enum field pitfalls (D436):**
  scalar user enum variant fields may be `Int`, `Bool`, nested scalar user
  structs, scalar structural tuples, or fixed-width scalar vectors (`1..=16`)
  via the shared `is_c_abi_scalar_struct_field_type` predicate, and `max_fields`
  is the widest variant's flattened leaf count so `%T.CEnum_<Name>` rows use
  `(1 + max_fields).max(2)` words with `max_fields > 1` memory `byval`/`sret`.
  Internal enum payload qwords match flattened C leaf order, so owned wide-row
  normalization just copies/normalizes each leaf using a per-variant leaf
  `Bool` vector (`c_abi_scalar_user_enum_variant_leaf_bools`); narrow paths use
  the single leaf's `Bool` flag. LLVM recurses field conversions through the
  D435 scalar field helpers, and the struct/tuple/vector collectors must
  recurse into scalar enum variant fields so nested named helper rows are
  emitted; `Str`, `List`, `Option`/`Result`, enum, affine, or out-of-range
  fields stay rejected with `E0009`.
- **Nested scalar struct field pitfalls (D435):**
  scalar user struct fields may be `Int`, `Bool`, nested scalar user structs,
  scalar structural tuples, or fixed-width scalar vectors (`1..=16`), and all
  flatten recursively depth-first so `leaf_count` matches the internal
  LLVM/owned qword order; `%T.CStruct_<Name>` uses `max(2, leaf_count)` words
  and SysV placement keys on leaf count (`<= 2` GP, `>= 3` memory `byval`/
  `sret`). LLVM needs recursive field conversion helpers while the owned
  backend copies/normalizes leaves at matching offsets using a leaf `Bool`
  flag vector and zero-fills `bools.len()..pad_words` toward C. The scalar
  struct/tuple/vector collectors recurse through struct fields so nested
  `%T.CTuple<N>`/`%T.CVector_<N>` helper rows are emitted; `Str`, `List`,
  `Option`/`Result`, enum, affine, empty, or out-of-range vector fields stay
  rejected with `E0009`.
- **Nested vector composition pitfalls (D434):**
  nested `Option`/`Result` leaves over fixed-width scalar vectors reuse the
  nested predicates in `abi.rs`/`machine_ir.rs` with
  `is_c_abi_scalar_vector_type`; vector leaves contribute
  `max(lanes, 2)` payload C words and tags `Vector_<N>` in named rows while
  internal rows keep `<N x i64>`/`<N x i1>` payload fields. Scalar vectors are
  Copy, so nested compositions are owned/caller-owned only when another leaf
  is affine. LLVM forward conversions pad vector words to the side C capacity
  and reverse conversions slice the first `lanes` words; owned
  `emit_enum_side_from_c`/`to_c` vector arms normalize `Bool` lanes to `0`/`1`
  and zero-fill `lanes..pad_words`. `c_abi_enum_option_ty`/
  `c_abi_enum_result_ty` exclude vector payload/result classes so the
  dedicated D421 top-level `Option[Vector]`/`Result[Vector, Vector]` paths are
  unchanged. C list strides are 48 and 32 bytes for 6-word and 4-word nested
  vector rows.
- **Owned nested vector-list pitfalls (D342):** `nested_list_shape` and
  `nested_list_ty_value_ok` accept fixed-width vector leaves when
  `vector_parts` succeeds, with strides `lanes * 8`; vector leaves are copy
  values so clone/drop copy qwords and ignore drops, while vector list clone
  still deep-copies nested list storage. `RValue::Clone` accepts vector places
  on locals, fields, and list indexes and `emit_vector_rvalue_to_buffer`
  copies lanes via `emit_vector_place_to_buffer`; over-width tuple list shapes
  remain the stable rejection probe.
- **Owned vector enum-field pitfalls (D340):** `enum_field_shape` accepts
  fixed-width integer/bool vectors with inline lanes and `affine = false`;
  match bindings copy lanes from the enum base into the binding local's
  `emit_vector_local_lea` buffer, literals copy from
  `emit_vector_operand_base` into enum local/scratch storage, and
  `emit_enum_clone_fields` copies all lanes (not just one qword). Vector fields
  are copy values, so drop ignores them and `emit_clone_enum_fields_at` relies
  on the whole-enum qword copy.
- **Owned affine struct-list pitfalls (D336):** `list_ty_value_ok` accepts
  affine structs when `struct_clone_supported` holds; affine struct list
  literals move owned locals and clear their drop flags, list clone/drop loop
  over elements through `emit_clone_struct_at`/`emit_drop_struct_at` with the
  list depth group's slot 5/6 element pointer and depth+1 helper slots, and
  `Place::Index` struct assignment drops the old affine value at the element
  address before storing. `RValue::Clone` struct places include
  `Place::Index` so `items[i].clone()` works; nested lists ending in struct
  leaves were later enabled by D338.
- **Owned nested struct-list pitfalls (D338):** `list_elem_ty` uses the
  structural `nested_list_shape` so nested list element types resolve, while
  `list_ty_value_ok` uses the program-aware `nested_list_ty_value_ok`,
  `struct_list_leaf_ok`, and `struct_clone_supported` to gate struct leaves.
  Keep `Option[Struct]`/`Result[Struct, Struct]` leaves on the D337 enum
  path; nested list clone/drop recursion reuses the list depth groups and
  struct/enum helper slots. D339 later enables enum-shaped nested leaves
  (including `Option[Option[Str]]`) through `enum_info_ty`, leaving nested
  tuple/vector leaves rejected; D341 later enables nested tuple leaves while
  nested vector leaves remain rejected until D342.
- **C-ABI list pitfalls (D036, D095, D097, D321, D323, D324, D325, D326, D327, D328, D329, D343, D344, D346, D347, D418, D419, D421):**
  `List[T]` over `Int`, `Bool`, `Str`, scalar-payload `Option`/`Result`,
  scalar- or affine-payload user enums, direct nested scalar
  `Option[Option[Int]]`/`Option[Option[Bool]]`, affine `Option[Str]`/
  `Result[Str, Str]` at any element or nested leaf position,
  `Option[List[...]]` elements, and recursively nested lists over those
  elements crosses the C ABI, and only in `"C"` mode; standalone affine
  multi-field/nested-payload user enums, affine nested options deeper than
  `Option[Option[Str]]`, and aggregates remain unsupported.
  Scalar-payload user-enum values and list rows (D343/D344/D418):
  zero-/one-field enums are 16-byte `%T.CEnum = { i64, i64 }` values, while
  multi-field enums use per-wide-enum `%T.CEnum_<Name>` rows of
  `(1 + max_fields).max(2)` `i64` words, emitted only when used; active `Int`
  fields copy, active `Bool` payloads normalize non-zero-to-true, inactive
  words zero, and out-of-range tags normalize to the last variant in both
  directions. Standalone scalar-payload user enums are also accepted in
  parameter and return positions (D344/D418), and `machine_ir` classifies them
  as `ScalarUserEnum` copy values for S2/S4 parity.
  `is_c_abi_scalar_user_enum_type` (resolver/LLVM) and the owned
  `c_abi_scalar_user_enum_ty` mirror the same profile, while
  `is_c_abi_scalar_user_enum_payload_type`/`is_c_abi_scalar_user_enum_list_payload_type`
  admit any-width scalar user enums for `Option`/`Result` payloads and list
  rows (D419), which widen rows to `1 + max(payload C words)` words. Affine-payload
  user-enum list elements (D346) use 24-byte `%T.CEnumAffine = { i64, i64,
  i64 }` rows (tag, payload/ptr, len) against 32-byte owned internal enum
  rows and LLVM `%T.E_<Name>` payload structs; `Str` variants transfer or
  clone string buffers through pointer/integer conversions (`ptrtoint`/
  `inttoptr` on LLVM), `Bool` payloads mask to `0`/`1`, inactive variants
  zero payload words, and out-of-range tags normalize to the last variant.
  `is_c_abi_affine_user_enum_type` (resolver/LLVM) and owned
  `c_abi_affine_user_enum_ty` mirror the same zero-or-one `Int`/`Bool`/`Str`
  field profile with at least one `Str` variant; D347 also admits standalone
  affine user-enum parameters and returns with the same 24-byte row,
  `byval`/hidden-`sret` native passing, wasm aggregate lowering, and
  `Str` ownership transfer/cloning. Direct nested scalar options
  `Option[Option[Int]]`/`Option[Option[Bool]]` are supported as C-ABI
  signatures (D327) and 24-byte list rows (D328) using a 24-byte
  `%T.COptionOption = { i64, %T.COption }` layout (outer tag, inner tag,
  payload), normalizing both tags (`0`=`Some`, `1`=`None`), zeroing the inner
  option on outer `None` and the payload on inner `None`, and normalizing
  `Bool` payloads non-zero-to-true in both directions (D329); depth-three
  scalar options `Option[Option[Option[Int]]]`/`Option[Option[Option[Bool]]]`
  use 32-byte `%T.COptionOptionOption = { i64, %T.COptionOption }` values and
  list rows on all three targets (D363) with the same tag/payload
  normalization; scalar option chains of depth `2..=63` over `Int`/`Bool`
  use dynamically named `%T.COption...` values and rows of `8*(depth+1)`
  bytes on all three targets with the same normalization (D364 depth four is
  the 40-byte `%T.COptionOptionOptionOption` case; D365 removes the fixed
  cap through depth sixty-three, D422 raising the shared bound from 31),
  while depth sixty-four or deeper, affine inner options, and nested options
  beyond depth sixty-three stay rejected.
  D368 additionally admits nested affine `Option[Option[Str]]` values and
  list rows with a 32-byte `%T.COptionOptionStr = { i64, %T.COptionStr }`
  layout, outer/inner tag normalization, zeroed `None` inner payloads, and
  D101 string transfer/cloning, D369 extends this to depth-three
  `Option[Option[Option[Str]]]` values and rows with a 40-byte
  `%T.COptionOptionOptionStr = { i64, %T.COptionOptionStr }` layout,
  outer/mid/inner tag normalization, zeroed inner `None` payloads, and the
  same string transfer/cloning, and D370 extends it to depth-four
  `Option[Option[Option[Option[Str]]]]` values and rows with a 48-byte
  `%T.COptionOptionOptionOptionStr = { i64, %T.COptionOptionOptionStr }`
  layout, outer/mid/inner-tag normalization, zeroed deeper `None` payloads,
  and the same string transfer/cloning, and D371 generalizes this profile to
  direct nested affine `Str` option chains of depths two through sixty-three
  (D422 raises the bound from thirty-one) with dynamically emitted
  `%T.COption...Str` chains, `8*(depth+2)`-byte C aggregates,
  `8*(depth+3)`-byte owned internal rows, recursive per-depth conversion,
  and depth-sixty-four rejection, while affine nested options deeper than
  sixty-three levels stay rejected.
  `Option[List[T]]` accepts the same list element set, including immediate
  and nested affine enum elements; as a list element it uses a 24-byte
  `%T.COptionList` row with normalized tags and recursive nested list payload
  conversion (D326). The freestanding wasm32 C-export fixture covers the
  affine enum list, `Option[List[...]]` element shapes, and scalar- and
  affine-payload user-enum list rows and standalone values (D343–D348)
  through the shared LLVM path; JS hosts call 16-byte `%T.CEnum` values via
  the flattened out-pointer-plus-two-i64 convention and 24-byte
  `%T.CEnumAffine` values via the flattened out-pointer-plus-three-i64
  convention (Node host uses `octo_alloc`/`octo_free` for out buffers and
  frees returned list buffers and `Str` payloads). D348 also fixes the wasm
  export wrapper parameter declaration for affine user enums to use
  `%T.CEnumAffine` rather than `%T.CEnum`. Scalar
  `Option`/`Result` elements use 16-byte `%T.COption`/`%T.CResult` rows on C
  and two-qword `[tag, payload]` rows internally; normalize tags
  (`0`=`Some`/`Ok`, `1`=`None`/`Err`), zero `None` payloads, and normalize
  `Bool` payloads non-zero-to-true in both directions (D329); direct scalar
  `Bool` and `List[Bool]` elements keep low-bit `i1` byte/qword semantics.
  Affine `Option[Str]`/`Result[Str, Str]` list
  elements use 24-byte `%T.COptionStr`/`%T.CResultStr { tag, CStr }` rows
  against 32-byte owned internal enum rows (and LLVM `%T.O_Str`/
  `%T.R_Str_Str` rows), transferring owned string buffers or cloning borrowed
  literals with `octo_str_clone`, zeroing `None` payloads, normalizing
  non-zero tags to `None`/`Err`, and always owning active result strings. Keep `is_c_abi_type` and `is_rust_abi_type`
  separate so the native Rust ABI never accepts lists. Nested lists use `%T.CList` elements converted recursively;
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
- **C-ABI scalar tuple pitfalls (D349–D352/D417):**
  `is_c_abi_scalar_tuple_type` (resolver/LLVM) and owned
  `c_abi_scalar_tuple_ty` accept scalar structural tuples with at least two
  `Int`/`Bool` elements and recursively nested scalar tuples (D423: each level
  at least two `Int`/`Bool`/nested-tuple fields, flattened to one C word per
  scalar leaf) as standalone parameters, returns, and list elements
  (`List[T]`, nested lists, `Option[List[...]]` compositions);
  `is_c_abi_scalar_tuple_payload_type` and owned
  `c_abi_scalar_tuple_payload_ty` accept any scalar tuple arity and recursive
  nested scalar tuples for standalone `Option`/`Result` payloads
  (D351/D420/D423) and list rows of tuple-backed `Option`/`Result` elements
  (D352/D420/D423); flat two-element payloads keep the legacy 24-byte rows
  and wider or nested tuples widen to
  `%T.COptionTuple_<leaves>`/`%T.CResultTuple_<OkLeaves>_<ErrLeaves>` rows
  keyed by flattened scalar-leaf count of `1 + max(payload words)` `i64` words
  (D420/D423; nested tuples always have at least three leaves). Other tuple
  positions, one-element nested tuples, and non-scalar leaves remain rejected.
  Native LLVM emits named `%T.CTuple<N> = { i64, ... }` rows (one word per
  flattened scalar leaf) only when used; nested tuples flatten depth-first on
  the C side and rebuild recursively into internal LLVM structs on the octo
  side; tuples with two flattened leaves pass directly in two GP slots (no
  `byval`/`sret`) while tuples with three or more flattened leaves (including
  all nested tuples) use memory placement (`byval` parameter and hidden `sret`
  return) through the shared `abi.rs` helpers `c_abi_scalar_tuple_arity`,
  `c_abi_scalar_tuple_c_words`, `c_abi_scalar_tuple_passing`,
  `c_abi_scalar_tuple_is_memory`; `c_abi_scalar_tuple_bool_leaves` remains a
  test-only `abi.rs` shape descriptor since D447, while LLVM and owned x86-64
  normalize tuple/struct words structurally through enum-aware scalar
  aggregate conversions. Owned x86-64 stages extern/export
  conversions through scratch staging blocks sized to the tuple arity and
  internal wide-return buffers; list conversions use `N`-word row loops and
  allocation strides (`list_elem_stride_bytes` / `c_abi_scalar_tuple_c_words
  * 8`). Both owned C-to-internal and internal-to-C list allocation branches
  must size scalar tuple rows at `N * 8`, not the 16-byte fallback, or
  multi-word row writes corrupt the heap. `Bool` fields normalize to `0`/`1`
  in both directions (`zext i1` outward, non-zero-to-true inward).
  Every owned extern/export list conversion dispatch chain must include
  `c_abi_scalar_tuple_list_ty` in its non-`List[Str]` guard, including the
  extern argument chain whose fallthrough assumes `List[Str]` (missing it
  corrupts rows and can trap before the call). `Bool` fields normalize to
  `0`/`1` in both directions (`zext i1` outward, non-zero-to-true inward),
  and `%T.CTuple2` is emitted only when used. Tuple-backed `Option`/`Result`
  values (D351) are 24-byte `%T.COptionTuple`/`%T.CResultTuple` aggregates:
  normalize tags to `0`/`1`, zero an inactive `Option` `None` payload in
  both directions, convert `Ok` and `Err` docs against their own tuple
  types (they may differ), and use native `byval`/hidden-`sret`/wasm
  sret-plus-flattened fields. Their owned extern-call arguments are
  `CallArg::Value` operands (copy types), not affine `CallArg::Owned`
  locals; keep the validation branch that requires owned locals (and the
  matching conversion arms) keyed to affine aggregates only. D352 reuses the
  same 24-byte `%T.COptionTuple`/`%T.CResultTuple` layout as C-ABI list rows
  (`List[Option[...]]`, `List[Result[...]]`, nested lists, and
  `Option[List[...]]` compositions): extend LLVM's `c_elem_ll` selection in
  both list conversions, owned x86-64's `c_abi_nested_list_elem_ty`/
  `c_abi_list_elem_ty`, 24-byte stride branches, `emit_tuple_enum_list_row`
  dispatch, and all four extern/export list guard chains (including the
  extern argument chain whose fallthrough assumes `List[Str]`). Rows
  normalize tags and active `Bool` fields in both directions and zero
  inactive `Option` payloads; `Result` rows use the active variant's tuple
  shape.
- **C-ABI scalar struct pitfalls (D353/D354/D355/D356/D416):**
  `is_c_abi_scalar_struct_type` (resolver/LLVM) and owned
  `c_abi_scalar_struct_ty` accept a user struct with any non-empty count of
  `Int`/`Bool` fields as a standalone extern/export parameter or return and
  as a C-ABI list element, nested list element, or `Option[List[S]]`
  composition (D353/D354/D416); scalar structs of any field count are also
  admitted as a standalone `Option[S]`/`Result[S1, S2]` payload
  (D355/D420) and inside C-ABI list rows `List[Option[S]]`/
  `List[Result[S1, S2]]` including nested and `Option[List[...]]`
  compositions (D356/D420); zero-field and non-scalar-field positions remain
  rejected. One-/two-field struct payloads keep the legacy 24-byte
  `%T.COptionStruct`/`%T.CResultStruct` rows while wider structs widen to
  `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` rows of
  `1 + max(struct C words)` `i64` words (D420). LLVM emits one `%T.CStruct_<Name> = { i64, ... }` named type with `max(2, field_count)` words per
  used struct (sorted by name, only when used, collected through
  list/`Option` signatures too); field 0 goes in word 0, field 1 (when
  present) in word 1, and an absent second word is zeroed in both directions.
  `Bool` fields normalize to `0`/`1` in both directions (`zext i1` outward,
  non-zero-to-true inward). Native SysV passes/returns standalone two words
  directly in GP registers with no `byval`/`sret`; wasm32 flattens to an
  out-pointer plus two `i64` JS arguments. Owned x86-64 classifies scalar
  structs as two GP slots, stages extern arguments/exports through scratch
  blocks, and treats extern call results as `CallArg::Value` copy operands
  (the extern struct rvalue arm in `emit_struct_rvalue_to_block` copies the
  scratch block). One-field structs must still emit/consume the fixed two-word
  C layout: zero the second argument word on extern calls and export returns,
  and ignore the incoming second word on export parameters. For struct lists
  (D354), C rows are always 16-byte strided while internal owned rows use the
  struct layout stride (8 bytes for one-field, 16 bytes for two-field); list
  conversion allocation and row emitters must use the internal stride on one
  side and 16 bytes on the C side, add `c_abi_scalar_struct_list_ty` to all
  four extern/export list guard chains (the extern-argument chain fallthrough
  assumes `List[Str]`), and ignore/zero the absent second C word for one-field
  structs. LLVM list `c_elem_ll` selection must include the scalar struct
  named type or rows are typed `%T.CList`.
  For struct-payload `Option`/`Result` values (D355), LLVM emits one
  `%T.COptionStruct`/`%T.CResultStruct = { i64, i64, i64 }` named type per
  class only when used, dispatches through the existing
  `emit_cabi_option_from_octo`/`emit_octo_option_from_cabi`/
  `emit_cabi_result_from_octo`/`emit_octo_result_from_cabi` entries, extracts
  the inner `%T.S_<Name>` from the payload struct and reuses the scalar
  struct word conversion helpers (`emit_struct_c_words`/
  `emit_struct_from_c_words`), normalizes tag `0` vs non-zero to `1`, and
  zeroes inactive payload words in both directions. Native SysV uses
  `byval`/hidden `sret` (24-byte memory aggregate); wasm32 flattens to an
  out-pointer plus three `i64` arguments `(tag, word0, word1)`. Owned x86-64
  must exclude these classes from the generic large-aggregate arm while
  keeping them in the scalar/aggregate value arm, use the internal enum
  return convention (`rax` tag, `rdx` word0, `rcx` word1) and hidden `sret`
  for returns, zero absent/inactive words, and add
  `c_abi_struct_option_list_ty`/`c_abi_struct_result_list_ty` to all four
  extern/export list guard chains (D356). For struct-payload `Option`/`Result`
  list rows (D356), C rows are fixed 24-byte strided while internal owned rows
  use the enum layout stride (16 bytes when the widest variant payload is a
  one-field struct, 24 bytes for two-field payloads); list conversion
  allocation and row emitters must use the C 24-byte stride on one side and
  the internal enum stride on the other, normalize tags and active `Bool`
  words, zero absent second struct words and inactive payload words, and
  avoid writing a third qword past a 16-byte internal row. LLVM list
  `c_elem_ll` selection must include `%T.COptionStruct`/`%T.CResultStruct`.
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
  gated on `Target::Wasm32`. Affine user-enum wasm wrappers (
  D348) declare both parameters and returns as `%T.CEnumAffine`; the
  parameter match must check `is_c_abi_affine_user_enum_type` for non-native
  targets too. JS hosts allocate 24-byte out buffers and pass flattened
  three-i64 `(tag, payload, len)` rows, with `Str` payload pointers owned by
  the callee and freed by the host on returns. At `--opt 2`/`3` LLVM can
  lower zero-initialized row stores to `memset`/`memcpy`/`memmove`/`memcmp`
  libcalls; the freestanding runtime defines volatile byte-loop versions of
  those symbols (D348) without exporting them to JS, so optimized wasm links
  stay libc-free (`-nostdlib`). Standalone scalar tuples (D349) use
  `%T.CTuple2 { i64, i64 }`, flatten to an out-pointer plus two `i64` JS
  arguments, and normalize non-canonical `Bool` inputs on entry; scalar tuple
  list exports (D350) use 16-byte `%T.CTuple2` rows behind `%T.CList` and
  normalize non-canonical `Bool` inputs in both directions; standalone
  tuple-backed `Option`/`Result` exports (D351) use 24-byte out buffers and
  flattened `(tag, field0, field1)` JS arguments with zeroed `None` payloads;
  tuple option/result list exports (D352) use 24-byte rows behind `%T.CList`
  and normalize tags, `Bool` fields, and inactive `None` payloads in both
  directions; standalone scalar user-struct exports (D353) use 16-byte
  `%T.CStruct_<Name>` out buffers and flattened two-`i64` arguments,
  normalizing non-canonical `Bool` inputs and zeroing absent words;
  standalone struct-payload `Option`/`Result` exports (D355) use 24-byte out
  buffers and flattened `(tag, word0, word1)` JS arguments with normalized
  tags/struct words and zeroed inactive payloads; struct-payload `Option`/
  `Result` list rows (D356) use 24-byte fixed C rows behind `%T.CList` and
  normalize tags/words and zero inactive/absent words in both directions;
  standalone scalar-user-enum-payload `Option`/`Result` exports (D357) use
  24-byte out buffers and flattened `(tag, inner tag, payload)` JS arguments,
  normalizing the outer tag, inner variant tag, and `Bool` payload and
  zeroing inactive `None` inner words; enum-payload `Option`/`Result` list
  rows (D358) use fixed 24-byte C rows behind `%T.CList` and normalize
  outer/inner tags and `Bool` payloads and zero inactive `None` inner words
  in both directions; standalone mixed scalar/`Str` `Result` exports (D359)
  use 24-byte out buffers and flattened `(tag, word0, word1)` JS arguments,
  normalizing tags and `Bool` scalar words and zeroing inactive words;
  mixed scalar/`Str` `Result` list rows (D360) use fixed 24-byte
  `%T.CResultMixed` rows behind `%T.CList` and normalize tags and `Bool`
  payloads, transfer/clone the active string, and zero inactive words in both
  directions; standalone enum-shaped `Option`/`Result` exports over built-in
  scalar `Option`/`Result` payloads (D361), mixed plain/enum-shaped scalar
  `Result` exports (D424: three-word or widened out buffers with two-word
  plain side rows), nested safe enum-shaped scalar `Option`/`Result`
  exports and list rows (D425: 4/5-word out buffers and matching C list-row
  strides with recursive normalization), standalone affine user-struct values
  and list rows (D426: `%T.CStructAffine_<Name>` out rows of at least 24
  bytes plus flattened row-word arguments and matching C list strides),
  affine-struct `Option`/`Result` exports and list rows (D427:
  `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` out rows of at
  least 32/40 bytes plus flattened row-word arguments and matching C list
  strides; standalone `Str` export params are borrowed and cloned by the
  callee, so hosts free host-allocated argument buffers after calls while
  struct-typed params flatten to `i64` fields), affine structural tuple
  values, `Option`/`Result` payloads, and list rows (D428:
  `%T.CTupleAffine<W>` rows of at least 24 bytes and widened
  `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` rows of at least
  32/40 bytes plus flattened row-word arguments and matching C list strides;
  nested tuple params flatten to `i64` fields while explicit `Str` params
  use `(ptr i32, len i64)`), affine user-enum `Option`/`Result` payload
  values and list rows (D429: `%T.COptionEnum_<Name>`/
  `%T.CResultEnum_<Ok>_<Err>` rows of at least 32 bytes plus flattened
  row-word arguments and matching C list strides; mixed scalar/affine-enum
  and plain `Int`/`Bool` `Result` sides flatten each payload word while
  explicit `Str` params use `(ptr i32, len i64)`), mixed plain `Int`/`Bool`
  and scalar/affine user-struct `Result` values and list rows (D430:
  `%T.CResultStruct_<Ok>_<Err>` rows of 3/4/5 words for narrow/wide/affine
  structs with two-word plain sides, flattened row-word arguments and
  matching C list strides while explicit `Str` params use `(ptr i32, len
  i64)`), multi-field affine user-enum values, `Option`/`Result` payloads,
  and list rows (D431: 56-byte `%T.CEnumAffine_<Name>` / 64-byte
  `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` out buffers plus
  flattened row-word arguments and matching C list strides while explicit
  `Str` params use `(ptr i32, len i64)`), nested enum-shaped
  `Option`/`Result` compositions (D432: 9-word/4-word nested rows and
  72/32-byte C list strides with 88/24-byte internal strides, flattened
  row-word arguments, and explicit `Str` params as `(ptr i32, len i64)`),
  nested struct/tuple `Option`/`Result` compositions (D433: 5-word/4-word/
  6-word nested rows and 40/32/48-byte C list strides with flattened
  row-word arguments), nested vector `Option`/`Result` compositions (D434:
  6-word/4-word nested rows and 48/32-byte C list strides with flattened
  row-word arguments), and scalar user structs with nested scalar struct,
  tuple, and vector fields (D435: leaf-count rows and 8-byte C list strides
  per leaf with flattened out-pointer-plus-row-word arguments), and
  scalar-payload user enums with nested scalar struct, tuple, and vector
  variant fields (D436: leaf-count rows and 64/72-byte C list strides with
  flattened out-pointer-plus-row-word arguments), and affine-payload user enums
  with nested scalar struct, tuple, vector, and `Str` fields (D437: per-shape
  leaf-count rows and 72/80/88-byte C list strides with flattened
  out-pointer-plus-row-word arguments), and affine user structs with nested
  scalar struct, tuple, vector, and `Str` fields (D438: 4/5/11-word values and
  12-word `Option`/`Result` rows with 88/96-byte C list strides and flattened
  out-pointer-plus-row-word arguments), and affine structural tuples with
  nested scalar struct, tuple, vector, and `Str` elements (D439: 4/5/10-word
  values and 11-word `Option`/`Result` rows with 80/88-byte C list strides and
  flattened out-pointer-plus-row-word arguments), and affine user structs with
  nested affine tuple, scalar struct, tuple, vector, and `Str` fields (D440:
  7/8/9-word values and 8/9-word `Option`/`Result` rows with 56/64-byte C list
  strides and flattened out-pointer-plus-row-word arguments), and
  affine-payload user enums with nested affine structural tuple, scalar struct,
  tuple, vector, and `Str` variant fields (D441: 9-word values and 10-word
  `Option`/`Result` rows with 72/80-byte C list strides and flattened
  out-pointer-plus-row-word arguments), and affine user structs and
  affine-payload user enums with nested affine user struct, affine-payload user
  enum, affine tuple, scalar struct, tuple, vector, and `Str` fields (D442:
  5/15/16-word values and 16/17-word `Option`/`Result` rows with 120/136-byte
  C list strides and flattened out-pointer-plus-row-word arguments), and
  affine structural tuples with affine user struct and affine-payload user
  enum elements (D443: 6/7/8/9-word values and 8-word `Option`/`Result` rows
  with 56-byte C list strides and flattened out-pointer-plus-row-word
  arguments), and scalar-payload user enum fields/elements in affine user
  structs, affine-payload user enums, and affine structural tuples (D444:
  3-word `%T.CEnum` rows, 5-word affine struct slots, 6-word affine enum and
  tuple rows, 7-word `Option` rows, and 40-byte C list strides for
  `(scalar enum, Str)` rows with flattened out-pointer-plus-row-word
  arguments), and scalar structural tuples with fixed-width scalar vector
  elements (D445: 3/4/5-word `%T.CTuple<N>` values, 4/5-word
  `Option`/`Result` rows, and 24-byte C list strides with flattened
  out-pointer-plus-row-word arguments), and scalar user struct elements in
  scalar structural tuples (D446: 3-word `(Leaf, Int)` values, 5-word
  `(Wrap, Bool)` values, 4/6-word `Option`/`Result` rows, and 24-byte C list
  strides with flattened out-pointer-plus-row-word arguments), and
  embedded scalar-payload user enums in scalar user structs, scalar
  structural tuples, and scalar user enums (D447: 2-word `Pair` and `WrapTiny`
  rows, 4-word `Holder` and `(Small, Int)` rows, 3/5-word `Option`/`Result`
  rows, and 32-byte `(Small, Int)` C list rows with flattened
  out-pointer-plus-row-word arguments), use
  the same 24-byte or widened out buffer convention and
  flattened `(tag, inner tag, payload)` JS arguments, normalizing outer/inner
  tags and `Bool` payloads and zeroing inactive `None` inner words in both
  directions; built-in-payload `Option`/`Result` list rows (D362) use fixed
  24-byte C rows behind `%T.CList` and normalize outer/inner tags and `Bool`
  payloads and zero inactive `None` inner words in both directions;
  standalone `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]`
  values and their `List[Option[Result[...]]]` rows (D366) use 32-byte
  `%T.COptionMixedResult` out buffers/rows with four flattened `i64`
  arguments (outer tag, inner tag, word0, word1), normalizing tags and `Bool`
  words, zeroing `None` inner words, and transferring/cloning the active
  string in both directions; standalone `Option[Result[Str, Str]]` values and
  their `List[Option[Result[Str, Str]]]` rows (D367) use 32-byte out
  buffers/rows laid out as `{i64 outer tag, i64 inner tag, i32 pointer with
  padding, i64 length}` (wasm32 pointers are 32-bit, so the flattened JS
  argument order is outer tag, inner tag, pointer number, and length BigInt),
  normalizing outer/inner tags, zeroing `None` inner fields, and
  transferring/cloning the active string in both directions; standalone
  `Option[Option[Str]]` values and their `List[Option[Option[Str]]]` rows
  (D368) use the same 32-byte out buffers/rows laid out as `{i64 outer tag,
  i64 inner tag, i32 pointer with padding, i64 length}` with normalized
  outer/inner tags, zeroed `None` inner fields, and D101 string
  transfer/cloning in both directions; standalone `Option[Option[Option[Str]]]`
  values and their `List[Option[Option[Option[Str]]]]` rows (D369) use
  40-byte out buffers/rows laid out as `{i64 outer tag, i64 mid tag, i64
  inner tag, i32 pointer with padding, i64 length}` (JS argument order outer
  tag, mid tag, inner tag, pointer number, length BigInt) with normalized
  outer/mid/inner tags, zeroed `None` inner fields, and string
  transfer/cloning in both directions; standalone
  `Option[Option[Option[Option[Str]]]]` values and their
  `List[Option[Option[Option[Option[Str]]]]]` rows (D370) use 48-byte out
  buffers/rows laid out as `{i64 outer tag, i64 second tag, i64 third tag,
  i64 inner tag, i32 pointer with padding, i64 length}` (JS argument order
  four tags, pointer number, length BigInt) with normalized tags, zeroed
  inactive deeper fields, and string transfer/cloning in both directions;
  D371 generalizes affine nested `Str` options to depths two through
  sixty-three (D422 raises the bound from thirty-one), so out buffers/rows
  are `8*(depth+2)` bytes laid out as
  `depth` `i64` tags, an `i32` pointer with padding, and an `i64` length (JS
  argument order is `depth` tags, pointer number, length BigInt), with the
  same normalization, zeroing, and transfer/cloning. D372 adds standalone
  `Result[Option[Str], Option[Str]]` values and their
  `List[Result[Option[Str], Option[Str]]]` rows as 32-byte out buffers/rows
  laid out as `{i64 result tag, i64 option tag, i32 pointer with padding,
  i64 length}` (JS argument order result tag, option tag, pointer number,
  length BigInt) with independent result/option tag normalization, zeroed
  option `None` fields, and D101 string transfer/cloning in both directions.
  D373 extends the same 32-byte out buffers/rows to asymmetric
  `Result[Option[Str], Str]`/`Result[Str, Option[Str]]` values and list rows,
  where plain `Str` sides take ownership of the active buffer, ignore any
  incoming option tag, and emit canonical option tag `0`.
  D374 extends the same wasm32 out buffers/rows to
  40-byte `{i64 outer tag, i64 result tag, i64 option tag, i32 pointer with
  padding, i64 length}` values and list rows (JS argument order outer tag,
  result tag, option tag, pointer number, length BigInt), zeroing the inner
  result on outer `None` and delegating `Some` to D372/D373.
  `--target`
  requires `--library`; do not add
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
- **Proof path/enum refinement and self-profile pitfalls (D386):** proof-lite
  function paths start from the enclosing `requires` assumptions, so a branch
  path and solver assumptions agree; an unknown-variant enum match executes
  only the arm of the unique variant positively feasible under the current
  path and otherwise keeps the per-arm split. Concrete enum equality refines
  payloads only for same-variant payload-exact comparisons: tag-only equality
  must not imply payload equality, arbitrary equality must not imply a tag,
  and opaque payload equality stays `unknown`. `octo check`/`emit
  --self-profile` is in-process phase timing written to stderr (never stdout);
  `octo-dev bench save|compare` always embeds host/Rust/Clang/fixture/sample
  context with median timings and exits 1 when a metric exceeds the tolerance
  percentage, but no test asserts timings or enforces a budget.
- **Proof hints and inspection-query pitfalls (D387):** prover-idiom hints
  exist only for `unknown` clauses and come from the recorded unknown causes
  in stable deduplicated order; proved/failed clauses have none, `octo prove`
  stdout is unchanged, and legality evidence appends ` hints=...` only when
  hints are non-empty. `octo-dev map`, `show`, and `deps` are repository-only
  single-file queries: `map` does not follow imports, `show` exits 1 on an
  unknown declaration name, and `deps` prints repository-relative paths in
  post-order (dependencies before importers) and fails on import cycles.
  Keep hint text and query output formatting deterministic and test-pinned.
- **Constant-divisor congruence pitfalls (D388):** proof-lite shares `/` and
  `%` quotient/remainder symbols per `(dividend, constant divisor)` and adds a
  bounded carry relation linking a constant-divisor remainder to linear
  combinations of already-modeled pair remainders only when `2 <= |c| <= 64`
  and at most 16 variable terms; larger divisors or expressions keep the
  prior model. Remainders stay truncation-toward-zero signed, so unsigned odd
  sums or negative-dividend remainder claims must stay failed/unknown when a
  counterexample exists. Do not widen these bounds or add general modular
  arithmetic without a new decision and soundness tests.
- **`let` binding pitfalls (D389):** `let` is a keyword and always declares a
  fresh local; it rejects an already-visible name (`E0003`), rejects `let _`
  at parse time, and requires exact annotation types (`E0004`). `let (a, b) =
  expr` reuses D206 tuple pattern semantics (at least two entries, fresh names,
  whole-tuple affine consumption) and does not accept a pattern annotation.
  The resolver lowers both forms to existing HIR `Assign`/`Destructure`; do not
  add shadowing, expression-position `let`, or new backend/proof forms without
  a new decision and tests.
- **Enum-in-tuple pattern pitfalls (D390):** builtin Option/Result variants
  are written bare (`None`, `Some(...)`, `Ok(...)`, `Err(...)`) while user enum
  variants require `Enum.Variant(...)` / `Enum.Variant` (bare names report
  `E0004` with a qualify hint). Matching tests lower through the new HIR/MIR
  `IsVariant` discriminant read; payload bindings are extracted via a
  synthesized HIR `Match` per enum slot with hidden field locals, and guards
  clone the scrutinee and extract before evaluating so failed guards never
  consume affine payloads. Non-exhaustive witnesses render variant names;
  token-based and owned backends must stay byte-for-byte parity on the same
  fixtures. Do not add partial affine moves, reference patterns, or
  custom-index place chains without a new decision and tests.
- **Trait and bound pitfalls (D391/D392):** trait signatures are bodyless
  `def` lines ending in a colon, optionally generic
  (`def method[U: Trait](self: ..., ...) -> Ret:`); impls target concrete or
  generic user structs/enums in the trait's or type's module, stay one per
  `(trait, base type)` pair, and must match trait signatures exactly
  (including method type-parameter names/bounds) with no extra methods. A
  generic impl header `impl[T: A] Trait for Type[T]:` requires target
  arguments matching the header params in order; impl methods list header
  params first (parser prepends them when omitted and inherits header bounds
  when written without bounds), then trait method params. Bound method calls
  resolve statically from declared bounds (`E0004` on ambiguity, hinting
  `Trait.method(value)`), trait-qualified calls `Trait.method(receiver, ...)`
  require a visible trait and explicit receiver, and monomorphization checks
  concrete type arguments against bounds recursively through generic impl
  target bounds (`E0004` with instantiation span and generic `impl[T] ... for
  Type[T]:` hint). Impl methods share a type's member namespace, so duplicate
  method names stay duplicate-member errors. Public traits, trait generic
  method params, public-trait impl membership, generic impl target params, and
  `T: A + B` bounds appear in interface v6
  (`octo-module-interface-v6`/`octo-iface-v6:`), so changing a trait
  signature, impl set, generic impl parameters, or bound invalidates dependent
  cache identities. Do not add dynamic dispatch, trait objects, blanket or
  overlapping specialized impls, trait generics/associated types,
  primitive/operator impls, qualified impl headers, or generic ABI forms
  without a new decision and tests.
- **C-ABI stack/byval pitfalls (D393):** one shared `sysv_call_layout` in
  `abi.rs` drives both LLVM and owned C wrappers/calls. Two-slot aggregates
  (`Str`, `List`, scalar option/result/enum/tuple/struct) never split across
  register and stack: with fewer than two GP slots they spill whole to the
  stack; on LLVM they must be emitted as `ptr byval(T)` (matching Clang's C
  ABI lowering), and extern-call `cabi` temp slots must be preallocated with
  the same placement decisions or defined values go missing. Memory
  aggregates (24+ bytes, affine user enums) are always stack-placed `byval`
  and do not consume GP slots; a hidden `sret` pointer consumes `rdi`;
  outgoing stack areas are 16-byte aligned and stack budgets must fit signed
  32-bit displacements. The pinned Rust ABI profile stays six-slot and never
  uses `byval`; wasm32 keeps flattened lowering. C-ABI `Option[Str]`/list
  parameters transfer buffer ownership: Rust hosts must allocate payloads
  with `octo_alloc` (static string pointers are invalid), and Rust bridges
  must `octo_free` consumed `Option[Str]` buffers.
- **Worker-guide context budget (D394):** keep root `AGENTS.md` at or under
  32 KiB and add domain detail only in the registered package-local guides
  (`crates/compiler/guides/{frontend,ownership-dataflow,proof,backends}.md`,
  `crates/devtool/guides/tooling.md`). Each guide must link `AGENTS.md` and
  its canonical docs, must not claim a canonical role or duplicate suite-total
  labels, and joins the decision/error-code audit scans; register any new
  guide in `WORKER_GUIDES` in `crates/devtool/src/lib.rs`.
- **Interface artifact closure (D395):** `iface-<key>` files are
  `octo-interface-artifact-v1` records, not bare interface text; parse/compare
  through `InterfaceArtifact` (embedded `ModuleInterface::parse`, trace,
  digest, exact canonical text). `cache_identity` now appends ordered `dep`
  trace lines (or `dep-cycle`); a transitive dependency-interface change
  invalidates importer cache identities and artifacts. `dependency_trace` is
  DFS post-order with dedup; cycles error, missing imports record `missing`.
  Interfaces remain derived in-process and are still not consumed for
  linking.
- **Proof literal-selection budget (D396):** symbolic literal selection allows
  at most 128 items per list and 256 total literal nodes shared across all
  alternatives (or written slots); over-cap/over-budget selections return no
  model and report `unknown`. Conflicting symbolic keys still fall back to
  `unknown`/failed; `sat_bf_limited` DNF exhaustion returns
  `UnknownCause::DnfBudget` without printing to stderr.
- **Native test mode (D397):** `octo test --native` sets `Program::main` to
  each selected test function and compiles one uncached native executable per
  test on the selected `OCTO_BACKEND` (LLVM or owned); child stdout is
  discarded like the interpreter, nonempty stderr/nonzero exit becomes the
  trimmed `FAILED: <reason>` line, and list/filter/status/summary/exit output
  must stay byte-identical to the interpreter. The LLVM `@main` wrapper calls
  the selected `Program::main` function symbol, not a hardcoded `octo_fn_main`.
- **Partitioned symbolic list writes (D398):** conflicting parameter-backed
  list keys update aliasing entries to fresh piecewise symbols with conditional
  facts in proof bounds; lists marked `symbolic_partitioned` must not be
  exported in result/return-case/`mut ref` summaries (those facts would be
  dropped and could produce unsound failed claims). Writes must invalidate
  cached symbolic reads for the list base, including summary constant writes
  passed through `apply_constant_list_write`. Parameter-backed nested list
  element conflict shapes remain conservative `unknown`.
- **Differential-fuzz families
  (D405/D450/D451/D457/D464/D468/D471/D474/D478/D485/D487/D489/D491/D492/D506/D518/D525/D529/D536/D546/D556):**
  `FuzzFamily::ALL` now has twenty-seven deterministic families (`scalar`,
  `structs`, `enums`, `generics`, `contracts`, `traits`, `patterns`,
  `aggregates`, `parallel`, `nested`, `strings`, `tuples`, `vectors`, `loops`,
  `operators`, `refs`, `recursion`, `booleans`, `constants`, `bindings`,
  `comparisons`, `mixed`, `arithmetic`, `lists`, `ownership`, `control`,
  `methods`);
  keep
  generators valid for
  every level and seed, keep `octo-fuzz-v1` token parsing and the expanded
  family error list in sync, and keep level-0..3 source growth valid for the
  level-scoped work assertion. New generators must compile under
  `compile_to_mir` across deterministic seeds before CLI replay coverage is
  added. The `aggregates` generator (D450) uses `ref` methods/parameters only
  on bound variables, binds copied `ref` fields locally before calling methods,
  and covers nested copy/affine structs, tuples, vectors, affine user enums,
  patterns, `Option`/`Result`, and list iteration; the `parallel` generator
  (D451) keeps worker output print-free so scheduling order never affects
  stdout, prints results in index loops, and covers plain/context workers,
  helper loops, empty counts, and accumulated totals; the `nested`
  generator (D457) covers `Option[Str]`/`Result[Int, Str]`,
  `Option[List[Int]]`, `Result[List[Str], List[Int]]`,
  `Option[Result[List[Int], Str]]`, `Result[Option[Str], List[Int]]`,
  `Option[Result[List[Str], Option[List[Int]]]]`, and list rows over the
  result shapes, binding affine list/result clones before consumption; the
  `operators` generator (D478) covers custom
  `op_add`/`op_sub`/`op_mul`/`op_neg`/`op_eq` operator methods,
  `op_iadd`/`op_isub` compound assignments, `op_radd`/`op_rsub` reverse
  operators, and a second `Offset` owner struct with small operands; the
  `refs` generator (D485) covers `ref`/`mut ref` functions and methods,
  chained mutating calls, counter swaps, and list element writes/swaps with
  small operands; the `control` generator (D546) covers nested conditionals,
  early returns, while-loop guards with break/continue, method-level branch
  decisions, and counted predicate loops with small operands; the `methods`
  generator (D556) covers ref/mut-ref struct methods, nested struct fields,
  method return values, and list-backed method aggregation with small operands;
  the `recursion` generator (D487) covers self-recursive
  contract-annotated functions (`sum_to`, `fib`, `gcd`, `power`), ref-list
  recursive traversal (`sum_from`, `total_len`), accumulator recursion
  (`count_down`), and alternating-sign recursion (`alternating`) with small
  operands; recursive `List`-backed enum types are kept out of fuzz families
  because owned lowering currently overflows its stack on them; the `booleans`
  generator (D489) covers `and`/`or`/`not`/equality truth tables,
  short-circuit side effects tracked through a `mut ref` counter struct,
  implication/xor/same helpers, `if`/`elif`/`else` sign classification with
  parity checks, nested boolean flags, and compound-condition `while` loops;
  the `constants` generator (D491) covers top-level `const`
  integer/bool/string declarations with constant arithmetic, short-circuit
  division avoidance, and string concatenation, equality checks in constant
  booleans, constant-driven helper functions, bounded `while` loops,
  const-valued list rows, and `elif` chains over constants; the `bindings`
  generator (D492) covers explicit typed and untyped `let` bindings, tuple
  and nested-tuple destructuring, local helper bindings, and affine
  string/list bindings with explicit `.clone()`; the `comparisons` generator
  (D506) covers Int relational predicates, Bool/Str equality, custom
  operator-struct `op_eq`/`op_lt` scoring, tuple equality and Int-tuple
  ordering, nested Int-tuple ordering, and vector lane-wise comparison masks
  with small operands; the `mixed` generator (D518) combines structs with
  `ref` methods and `mut ref` mutation, `List[Int]` loops, user enum
  patterns, `Option[Int]` patterns, vectors in structs, tuple returns,
  `Result[Int, Str]` patterns, and lists of structs/enums with small
  operands; the `arithmetic` generator (D525) covers integer
  division/remainder tuples, mixed-precedence arithmetic, signed expressions
  with negative operands, ratio classification, bounded loop accumulation,
  and compound `+=`/`*=` assignments with small nonzero divisors; the
  `lists` generator (D529) covers `List[Int]` literals, empty lists,
  length/indexing/loops, `mut ref` element writes, fallbacks on empty lists,
  nested list rows with clones, max-index scans over positive and negative
  values, end swaps, row sums, list clones, and `List[Str]` loops with small
  operands; the `ownership` generator (D536) covers owned affine `List`/`Str`
  consumption, explicit `.clone()` before moves, move returns, affine
  struct/tuple parameters, reassignment drops, nested list clones, and
  branch-scoped moves with small operands.
- **Nested enum-shaped `Str`/`Option[Str]` side pitfalls (D452):** keep
  `OptionStrResult`/`OptionStrResultOption` class arms before generic
  enum-shaped `EnumOption`/`EnumResult` arms in `abi.rs`, `machine_ir.rs`,
  and owned `x86_64.rs`; a nested `Result` with a direct `Str` side is
  admissible as a composite side only when it classifies as `StrResult`,
  `MixedStrResult`, or `OptionStrResult` (D453 lifts that restriction; see the
  D453 pitfall below). Owned `emit_enum_side_from_c`/`emit_enum_side_to_c`
  special-case `OptionStrResult` sides with canonical
  `{res_tag, opt_tag, ptr, len}` rows, option-tag normalization, ownership
  transfer/clone, and trailing zeroing; wasm rows are 5 words (40 bytes)
  for `Option[Option[Result[Str, Str]]]`/
  `Option[Option[Result[Int, Str]]]`/
  `Option[Result[Result[Int, Str], Result[Int, Str]]]` with tag order
  `{outer opt, inner opt, res}` (or `{opt, outer res, inner res}`) and 6
  words (48 bytes) for `Option[Option[Result[Option[Str], Str]]]` with tag
  order `{opt, opt, res, opt}`. Host checks must free only active `Str`
  pointer words, never scalar `Ok` payload words.
- **Nested `Str`-side composition pitfalls (D453):** lifting
  `is_c_abi_safe_enum_result_composition` to any safe composite-side pair
  means generic `Option` payload wrapping in `c_abi_class` and both list
  predicates must exclude `is_nested_str_option_shape`/
  `is_c_abi_nested_str_option` inner chains, otherwise `Option^64(Str)` and
  `List[Option^64(Str)]` leak through as `EnumOption`/`List` instead of
  `Unsupported`. Keep `StrResult`/`MixedStrResult`/`OptionStrResult` class
  arms ahead of generic `EnumOption`/`EnumResult`. Owned
  `c_abi_enum_result_wide` must send direct `Str` sides to the generic wide
  path even at three words because the narrow path's
  `emit_user_enum_normalize` only accepts scalar enums and `Int`/`Bool` and
  panics on `Str`. LLVM nested `Option` conversion builds internal `None`
  through single-path `emit_internal_none_str_option(inner_ty)` rather than
  recursively converting a zero C row, which is exponential in chain depth.
  Wasm rows: 6-word `Option[Result[Option[Option[Str]], Str]]` is
  `{opt, res, opt, opt, ptr, len}` for `Ok` and `{opt, res, ptr, len, 0, 0}`
  for `Err`; 5-word `Result[Option[Option[Str]], Option[Option[Str]]]` is
  `{res, opt, opt, ptr, len}`; 8-word
  `Option[Option[Result[Option[Option[Option[Str]]], Int]]]` is
  `{opt, opt, res, opt, opt, opt, ptr, len}` for `Ok` and
  `{opt, opt, res, val, 0, 0, 0, 0}` for `Err`.
- **`Option[List[T]]` and bare `List[T]` enum-side pitfalls (D455/D456):**
  list composite sides are admitted only over C-ABI-safe list elements;
  D456 extends admission from `Option[List[T]]` to bare `List[T]` sides in
  `is_c_abi_safe_enum_composite_side` and
  `is_c_abi_scalar_enum_payload_type` (`abi.rs`),
  `is_c_abi_scalar_enum_payload`/`is_c_abi_scalar_enum_list_payload`
  (`machine_ir.rs`), and `c_abi_scalar_enum_payload_ty` (`x86_64.rs`), with
  `Result[List[Int], Str]` and `Result[List[Str], List[Int]]` at three
  words, while list sides over C-ABI-unsafe element types stay `E0009`.
  `is_c_abi_safe_enum_option_side` admits `Option[List[T]]` with a
  two-word payload width (`c_abi_enum_payload_c_words`/`_qwords`),
  `cabi_enum_payload_type_tag` naming `List_<elem>`, and recursive
  `c_abi_uses_list`/affine-side detection through lists and nested
  `Option`/`Result`. LLVM C-to-internal enum conversion must branch on
  affine-containing sides and convert only the active side with
  `zeroinitializer` inactive payloads; otherwise an inactive list payload
  corrupts the active `Str` payload. List↔enum helpers delegate to
  `emit_clist_from_words` plus `emit_octo_list_from_cabi`. Owned export
  wrappers must initialize `conv_temp_base`, and list conversion depth is
  threaded through `emit_enum_side_from_c`/`emit_enum_side_to_c` and row
  wrappers; D453's direct-`Str` row widening is generalized to affine-side
  row widening. Wasm32 rows keep list payloads as two words (`ptr`, `len`)
  with padded strides: 4-word `Result[Option[List[Int]], Str]` is
  `{res,opt,ptr,len}` for `Ok(Some)` and `{res,ptr,len,0}` for `Err(Str)`;
  6-word `Option[Result[Option[Option[Str]], Option[List[Int]]]]` is
  `{opt,res,opt,opt,ptr,len}` for `Ok(Some(Some))` and
  `{opt,res,opt,ptr,len,0}` for `Err(Some)`; host checks must free active
  list buffers, each active `Str` pointer, and list-row buffers exactly once.
  D456 wasm rows: 3-word `Result[List[Int], Str]` and
  `Result[List[Str], List[Int]]` are `{res,ptr,len}`, 4-word
  `Option[Result[List[Int], Str]]` is `{opt,res,ptr,len}`, 4-word
  `Result[Option[Str], List[Int]]` is `{res,opt,ptr,len}` for `Ok(Some)`
  and `{res,ptr,len,0}` for `Err(list)`, and 5-word
  `Option[Result[List[Str], Option[List[Int]]]]` is `{opt,res,ptr,len,0}`
  for `Ok` and `{opt,res,opt,ptr,len}` for `Err`.
- **Wide scalar struct C-ABI pitfalls (D416):** standalone and list-element
  scalar structs may have any non-empty `Int`/`Bool` field count, while
  `Option`/`Result` payloads and `List[Option[...]]`/`List[Result[...]]`
  rows stay limited to one/two fields (D355/D356). C rows use
  `max(2, field_count)` qwords: keep the zero second word for one-field rows
  and one word per field for wider rows. Three-or-more-field structs cross
  native SysV by memory (`byval` parameter and hidden `sret` return) through
  the shared `abi.rs` helpers; internal owned returns keep registers through
  three qwords and internal `sret` above that, so the export wrapper reads
  three-field results from `rax`/`rdx`/`rcx` and wider results from its
  internal sret buffer. List row conversions must use
  `max(2, field_count) * 8` bytes on the C side and `field_count * 8` bytes
  on the owned side, and `wasm32` flattens the C words after an out-pointer.
  Do not reintroduce the deleted flat one/two-field payload helpers; wide and
  narrow rows share `c_abi_scalar_struct_leaf_count` and the structural
  `emit_scalar_agg_row_at` conversion path (D447).
- **Scalar vector C-ABI pitfalls (D415/D421):** fixed-width scalar vectors
  are C-ABI eligible only for `Vector[Int|Bool, N]` with `N` in `1..=16` as
  standalone extern/export values, recursively nested C-ABI list elements,
  and (D421) `Option`/`Result` payloads and `List[Option[...]]`/
  `List[Result[...]]` rows; other element types, out-of-range lanes, nested
  vector `Option`/`Result` payloads, and Rust-ABI vectors stay rejected.
  SysV placement stays single-source in `abi.rs`: one/two lanes use GP slots,
  three or more use `byval`/hidden `sret` memory passing. `Bool` lanes
  normalize `0`/`1` in both directions. D421 vector-payload rows use
  `%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` with
  `lanes.max(2)` C words per payload (one-lane vectors add a zeroed pad word),
  normalized outer tags (`0`/`1`), normalized active `Bool` lanes, and zeroed
  padding/inactive/short-side words in both directions; `abi.rs` owns payload
  and row sizing (`c_abi_scalar_vector_payload_c_words`,
  `c_abi_vector_payload_c_words`, `c_abi_vector_option_c_words`,
  `c_abi_vector_result_c_words`) and LLVM/owned/wasm share the C stride
  (`1 + max(2, N)` words) versus the internal enum stride (`1 + N` qwords),
  so one-lane rows differ by one padding word. Extend all eight owned
  extern/export list guard/dispatch/allocation-stride sites together when
  touching vector rows. Do not introduce backend-local ABI rules, change
  internal vector layout, or widen vector shapes without a new decision.
- **Interface cache-only boundary (D413):** module interfaces carry public
  declarations, contracts, traits/impls, generic signatures, exports, and
  externs, but never generic template bodies/digests or proof-summary
  sections, and linker/object builds must not consume interfaces instead of
  emitted IR/assembly. Generic template body edits stay fingerprint-neutral
  when public signatures/contracts are unchanged; do not add interface-driven
  linking, source-free monomorphization, or weak/linkonce deduplication
  without a new decision.
- **Proof witness replay and nested-loop pitfalls (D414):** every accepted
  proof-lite obligation mints a `ProofWitness` over the exact counterexample
  formula and replays it before reporting `proved`; replay must stay
  zero-search (no calls to `sat_bf`, `dnf`, `sat_cubes`,
  `integer_feasible`, `fm_model`, or DPLL search, only syntactic
  normalization/subsumption and checked arithmetic over recorded
  certificates), and mint/replay failure fails closed to `unknown` with no
  bypass/assume flag. Do not weaken certificate checks or skip replay on
  ordinary solver paths. Nested loops preserve outer invariants only when
  inner invariants carry the needed facts after inner-loop mutation; missing
  inner facts, unestablished entry facts, and unproved preservation stay
  `unknown`, with no unrolling or automatic strengthening.
- **Gate boundaries and generic linkage (D412):** cross-module generic
  instantiation stays on the whole-program monomorphization fallback: the
  template's defining module owns each concrete instance symbol and emits its
  body, callers declare/call it, and no duplicate strong symbols or
  weak/linkonce deduplication are introduced. Interfaces carry no template
  bodies/digests yet. Keep floats/tensors, GPU directions, nested/wasm
  structured-concurrency semantics, CFG codegen migration, expanded Rust ABI
  shapes, owned wasm targeting, automatic optimizer selection/thresholds, and
  the C10.2 measurement/compression harness explicitly deferred; only the D406
  `--mir-passes` opt-in optimizer surface is active.
- **Cross-module proof summary eligibility (D411):** source builds run one
  proof-lite summary fixpoint over all loaded module HIR functions, so
  cross-module calls use only proved `ensures` assumptions and exact
  return/`mut ref` templates while cyclic/recursive dependencies stay
  `unknown` and unproved callee `ensures` are never assumed. Interfaces carry
  contract signatures only; do not add an interface proof-summary section,
  trusted/declared assumption mode, or source-free summary consumption without
  a recorded interface-linking decision.
- **Literal selection vector leaves (D410):** `Sym::Vector` is selectable as
  an aggregate literal leaf only when every lane is selectable within the
  shared 256-node budget; vectors have type-fixed lane counts, so ragged shape
  merging and fresh literal unions reject mismatched lane counts while nested
  list lengths still merge raggedly. Opaque/parameter-backed vectors,
  out-of-budget literals, and shape mismatches stay `unknown`; keep vector
  summary export rules and partitioned-list rejection unchanged.
- **Gate-review boundaries (D409):** glob imports (`as *`) are rejected by
  the parser with a dedicated `E0001` diagnostic; user type names stay
  program-global and unqualified. V3 mask/EVL syntax and IR stay deferred per
  D279 until a concrete legal candidate and measured workload exist. Runtime
  failures and contract checks use only the shared `trap.rs` source-located
  message contract across interpreter/LLVM/owned; DWARF/`.loc`/local-struct
  debug info and build-id artifacts stay deferred until an S6 decision.
  Generic `export`/`main`/`extern`/ABI signatures stay `E0009`, and LLVM stays
  the default backend with S6/S7 gated on parity, C7 evidence, and C10.2
  measurement.
- **Context query pitfalls (D408):** `octo-dev callers` and
  `octo-dev reaching-tests` parse one file without imports, type inference, or
  monomorphization. Direct calls match exact callable names; method calls
  match exact `Receiver.method`, then trait-qualified `Trait.method` through
  in-file `impl` blocks, and otherwise fall back to every in-file `*.method`
  definition (documented syntactic over-approximation). Keep output ordering
  deterministic and test-pinned, keep usage errors at exit 2 and unknown
  callable names at exit 1, and do not add a public `octo` flag or a
  token-compression surface.
- **Recipe emitters and target facts (D407):** `TargetProfile::facts()` is
  the single declared source for vector/parallel/debug facts feeding plan
  costs; every recipe carries a deterministic `emit=` fragment tied to actual
  lowering types/symbols, and native plans include `scalar-form` while wasm
  plans do not. Keep `chosen=none`, derive no thresholds from baseline
  observations, and do not select a recipe or change default IR/`--opt`
  behavior without a later selection decision.
- **Opt-in MIR passes and activation (D406):** passes run only post-
  monomorphization through `PassManager`/`VerifiedProgram` tokens and
  `PassContext`; the default pipeline selects none and `--opt` snapshots stay
  unchanged. `--mir-passes` accepts only the registered ordered list
  (`constant-folding`, `dead-code-elimination`, `proved-check-elimination`),
  validates before compilation, and prints the stderr note; constant folding
  must never fold trapping arithmetic/division/remainder or drop evaluation
  order, and DCE must never remove affine values, drops, parameters, or
  effectful/trapping rvalues. Pass-dump corpus snapshots change only through
  `octo-dev pass-dump <file> --bless`.
- **Transactional MIR invariants (D404):** transactions enter only through
  `pass::verify`-minted `VerifiedProgram` and named `MirPass` steps; do not add
  raw-MIR constructors or arbitrary apply closures. Validation must keep
  metadata/function identity and unrelated functions unchanged, record sorted
  change-log spans, reject new candidate-region legality causes, and allow
  removing a check only when it is an `Ensures` check backed by minted
  `ProvedCheckFacts`; the machine-IR verification view stays unavailable until
  a canonical MIR lowering exists (never fabricate it), and automatic
  selection stays `selection-disabled`.
- **Pass framework tokens and dumps (D403):** `VerifiedProgram` is minted only
  by `pass::verify` and `ProvedCheckFacts` only by proof-lite; do not add a
  public field/constructor or CLI bypass. Passes run in explicit
  `PassManager` order and are re-verified after each pass; the default
  pipeline must not select any pass. `tests/pass/<case>/expected.dump`
  snapshots change only via `octo-dev pass-dump <file> --bless` (restricted to
  `tests/pass/<case>/input.octo`), never by hand, and the machine-IR dump
  stays the honest unavailable note until a canonical MIR lowering exists.
- **Memoized analysis query keys (D402):** `query::AnalysisQueries` distinguishes
  analyses with `octo-query-v1:<kind>:<target>:<opt>/<cpu>:<digest>` over a
  digest of checked program structs/enums/functions; proof-evidence entries
  also include the proof-report digest. Reuse the session API rather than
  recomputing or keying by path, and keep `octo-dev` outputs unchanged.
- **Proved-check facts and stripping (D401):** `proved_check_facts` mints an
  opaque `ProvedCheckFacts` token carrying only `proved` ensures clauses
  (function/symbol/span/text/provenance); fields are private so consumers
  cannot fabricate facts. `strip_proved_check_facts`/`strip_proved_checks`
  remove only matching `Ensures` checks; `requires`, invariants, asserts,
  unknown/failed ensures, non-contract traps, and interpreter paths stay
  intact. Do not widen the token or strip path without a recorded decision.
- **Nested list conflict partitions (D400):** shape-backed parameter/nested
  list symbols (`items: None`) conditionally equate lengths and every
  constant write slot present on either side via exact writes or
  deterministic/cached base elements; inner lists with symbolic writes,
  havoc, or partitions are rejected from conditional equality (stay
  conservative), and unwritten nested slots remain unrelated/tainted. Nested
  conflicting writes can prove alias/disjoint/same-slot/struct-field/depth-3
  claims; partitioned lists still cannot be exported in summaries.
- **Required `backends` declarations (D399):** every `tests/run` fixture must
  have a `backends` file with exactly one of `owned` or
  `owned-unsupported # rationale` (rationale comment required on the same
  line); audit and the `m0` harness reject missing, empty, repeated, unknown,
  combined, or unexplained declarations. All 81 run fixtures declare one (80
  `owned`, 1 `owned-unsupported`).
- **Measured vs target:** counts above are measured; timing results are
  measured in `docs/benchmarks.md` (no timing budgets are asserted), and
  matrix results are measured in `docs/ci-matrix.md`. Do not state unmeasured
  claims.

## Immediate next slice

D563 is the latest recorded slice (added `gcd`/`lcm` pure meta builtins for
non-negative Int greatest common divisor and least common multiple with
overflow checks), following D562 (added the `is_ascii` pure meta builtin
reporting whether a non-empty Str has only ASCII characters), following D561
(fixed guarded tuple-match lowering so pattern-binding extraction runs only
after the arm's pattern tests pass, preventing failed variant tests from
reading payload fields from another variant and later dropping undef affine
values on glibc 2.36+), following D560 (added `is_lower`/`is_upper` pure meta
builtins reporting whether a non-empty Str has only Unicode lowercase or
uppercase characters), following D559 (made the multi-module rust-crate cache
test select the generated package archive by deterministic name instead of
the first `.a` entry in the crate `lib/` directory, removing a
filesystem-order flake seen on remote CI), following D558 (added the
`parse_bool` pure meta builtin parsing exact `true`/`false` Str spellings
into Bool), following D557 (added `ord`/`chr` pure meta builtins converting
single-character Str values and valid Unicode scalar Ints), following D556
(expanded deterministic differential fuzzing from twenty-six to twenty-seven
families with a `methods` generator covering ref/mut-ref struct methods,
nested struct fields, method return values, and list-backed method
aggregation), following D555 (added the
`intersperse` pure meta builtin inserting a separator value between List
elements with predicted memory-cell checking), following D554 (added the
`transpose` pure meta builtin converting equal-length List rows into column
Lists with predicted memory-cell checking), following D553 (added the
`enumerate` pure meta builtin producing ordered index-element Tuple lists with
predicted memory-cell checking), following D552 (added
`strip_prefix`/`strip_suffix` pure meta builtins removing matching Str affixes
with predicted memory-cell checking), following D551 (added
`rotate_left`/`rotate_right` pure meta builtins rotating Lists by a count
modulo length with predicted memory-cell checking), following D550 (added
`is_sorted`/`is_sorted_desc` pure meta builtins reporting non-decreasing and
non-increasing order for homogeneous Int/Bool/Str lists), following D549
(added `at`/`remove_at` pure meta builtins for checked List/Str positional
element access and removal), following D548 (added the `sort_desc` pure meta
builtin sorting homogeneous Int/Bool/Str lists descending with predicted
memory-cell checking), following
D547 (added `split_at`/`lines` pure meta builtins
splitting Str or List values into left/right Tuples and Str text into ordered
newline-separated line lists), following D546 (expanded deterministic
differential fuzzing from twenty-five to twenty-six families with a `control`
generator covering nested conditionals, early returns, loop guards, and
counted predicate loops), following D545 (added `compare`/`between` pure meta
builtins
ordering same-kind Int/Bool/Str operands and testing inclusive bounds),
following D544 (added `octo-dev meta-eval --cached` shared-cache
evaluation with deterministic `cache:` hit/miss/disabled status output),
following D543 (added `is_space`/`is_alnum` pure meta builtins
reporting whether a non-empty Str contains only Unicode whitespace or ASCII
alphanumeric characters), following D542 (added `field_lines`/
`field_cols`/`variant_lines`/`variant_cols`/`method_lines`/`method_cols`
member-position meta declaration-metadata queries), following D541 (added the
`from_bytes`
pure meta builtin decoding a List[Int] of 0..=255 byte values as validated
UTF-8 Str with predicted memory-cell checking), following D540 (added the
`bytes` pure meta builtin returning ordered UTF-8 byte values of a Str as an
Int list with predicted memory-cell checking), following D539 (added
`pad_start`/`pad_end` pure meta
builtins producing left or right padded Str text with repeated fill and
predicted memory-cell checking), following D538 (added the `find_all` pure
meta builtin returning ordered non-overlapping Str match byte offsets or
structurally equal List element indices with predicted memory-cell checking),
following D537 (added `chunks`/`windows` pure meta
builtins partitioning a List into ordered non-overlapping or overlapping
chunk/window lists with predicted memory-cell checking), following D536
(expanded deterministic differential fuzzing from twenty-four to twenty-five
families with an `ownership` generator covering owned affine moves, explicit
clones, move returns, affine struct/tuple parameters, reassignment drops,
nested list clones, and branch-scoped moves), following D535 (added
`is_digit`/`is_alpha` pure meta
builtins reporting whether a non-empty Str contains only ASCII digits or
ASCII letters), following D534 (added the `split_whitespace` pure meta builtin
splitting a Str on Unicode whitespace runs into ordered non-empty words with
predicted memory-cell checking), following D533 (added
`minimum_index`/`maximum_index` pure meta builtins returning the first index
of a homogeneous List of Int, Bool, or Str extreme using sort ordering),
following D532 (added `has_key`/`get_or`
pure meta builtins for Record key presence and field-or-default lookup),
following D531 (added `take`/`drop` pure meta builtins taking the first or
remaining List elements or Str characters clamped to the length, with
predicted memory-cell checking), following D530 (extended
`min`/`max` pure meta builtins to `Bool` (false before true) and `Str`
(UTF-8 byte order) operands alongside existing `Int` behavior), following D529
(expanded deterministic differential
fuzzing from twenty-three to twenty-four families with a `lists` generator
covering list literals, empty lists, length/indexing/loops, `mut ref` element
writes, nested list rows, max-index scans, end swaps, row sums, list clones,
and `List[Str]` loops), following D528 (extended `minimum`/`maximum` pure
meta builtins to homogeneous `List[Bool]` and `List[Str]` operands using
`sort` ordering), following D527 (extended `replace` pure meta builtin to
`List`
operands replacing structurally equal elements with a replacement value after
predicted memory-cell checking), following D526 (`trim_start`/`trim_end` pure
meta builtins stripping leading-only or trailing-only Unicode whitespace
from Str operands), following D525 (expanded deterministic differential
fuzzing from
twenty-two to twenty-three families with an `arithmetic` generator covering
integer division/remainder tuples, mixed-precedence arithmetic, signed
operands, ratio classification, bounded loop accumulation, and compound
assignments), following D524 (`minimum`/`maximum`
pure meta builtins returning the minimum or maximum Int of a `List[Int]`
operand, reporting `IndexOutOfBounds` on empty lists and deterministic
`TypeMismatch` diagnostics), following D523 (`count` pure meta builtin
returning the number of non-overlapping `Str` substring matches or
structurally equal `List` elements), following D522 (`last_index_of` pure meta builtin returning
the last matching `Str` byte offset or `List` element index, or `-1` when
absent, with empty needles returning byte length), following D521
(`method_attribute_names`/`method_attribute_args` meta declaration-metadata
queries returning ordered per-method attribute names and canonical argument
spellings for traits and impls), following D520 (trait method signature and
impl method attribute
syntax parsed, formatted, outlined/shown, reflected in declaration metadata,
and rejected with `E0001` at resolve time), following D519
(`starts_with`/`ends_with` pure meta builtin extensions to `List` operands
with structural prefix/suffix matching, empty-prefix/suffix matches, and
deterministic type/arity diagnostics), following D518 (a `mixed` differential
fuzz family
combining structs, `ref`/`mut ref` methods, list loops, user enum patterns,
`Option`/`Result`, vectors, tuples, and struct/enum row lists across levels
0–3), following D517 (repository-only `octo-dev meta-manifest
<file> <position:expr>...` command decoding ordered canonical splice
requests, building and validating the canonical `octo-meta-manifest-v1`
manifest against the file reflection schema, and printing deterministic
manifest/schema/module/schema_digest/expansions/digest/canonical lines),
following D516 (`first`/`last` pure meta endpoint
builtins returning the first or last List element or Str character with
`IndexOutOfBounds` on empty operands and deterministic type/arity
diagnostics), following D515 (`slice`/`concat` pure meta builtin extensions
to `Str` operands with character-index bounds, `IndexOutOfBounds`
diagnostics, and predicted memory-cell checking), following D514
(`clamp`/`sign` pure meta Int builtins bounding values to closed intervals
and classifying sign with deterministic type/arity diagnostics), following
D513 (`zip` pure meta builtin pairing
two equal-length Lists into a List of two-element Tuples in order with
predicted memory-cell checking and deterministic type/arity/limit
diagnostics), following D512 (`flatten` pure meta builtin concatenating
one nesting level of a List of List in order with predicted memory-cell
checking and deterministic type/arity/limit diagnostics), following D511
(`keys`/`values` pure meta record access builtins returning ordered
field-name `List[Str]` and field-value `List` with deterministic type/arity
diagnostics), following D510 (`dedup` pure meta builtin preserving the first
occurrence of each structurally equal list element in order with
deterministic type/arity diagnostics), following D509 (`sum`/`product` pure
meta builtins evaluating checked Int list folds with `0`/`1` empty-list
results and deterministic overflow/type/arity diagnostics), following D508
(`repeat`
pure meta builtin extended to `List` operands with zero/negative count or
empty-list `[]` results, predicted memory-cell checking, and size-overflow
guards), following D507
(`sort` pure meta builtin sorting homogeneous Int/Bool/Str lists ascending
with predicted memory-cell checking and deterministic type/arity/limit
diagnostics), following D506 (a
`comparisons` differential fuzz family covering Int relational predicates,
Bool/Str equality, custom operator-struct `op_eq`/`op_lt`, tuple equality
and Int-tuple ordering, nested Int-tuple ordering, and vector lane-wise
comparison masks), following D505 (`contains`/`index_of` pure meta builtin
extensions accepting `List`
operands with structural equality, first matching index or `-1`, and
unchanged Str behavior), following D504 (`slice`/`concat`
pure meta builtins with half-open list bounds, `IndexOutOfBounds` diagnostics,
predicted `memory_cells` guarding, and deterministic diagnostics), following
D503 (`range`/`reverse`
pure meta builtins with exclusive integer ranges, predicted `memory_cells`
guarding, string/list reversal, and deterministic diagnostics), following D502 (per-member
`field_attribute_names`/`field_attribute_args`/`variant_attribute_names`/
`variant_attribute_args` meta attribute queries returning ordered nested
`List[List[Str]]`/`List[List[List[Str]]]` results with absent-declaration
empty lists), following D501 (`line`/`col`/`source` meta
declaration-position queries returning `Int` source positions with 0 defaults
for absent declarations), following D500 (repository-only `octo-dev meta-eval
<file> <expr> [--private]` canonical `octo-meta-expr-v1` evaluation command
with schema-context evaluation, deterministic `schema:`/`module:`/`private:`/
`value:` output, and exit-1/exit-2 diagnostics), following D499
(`chars`/`parse_int` pure meta builtins with ordered single-character
splitting, signed decimal parsing, deterministic type/overflow diagnostics,
and arity-before-arguments checking), following D498 (`repeat`/`is_empty` pure meta builtins with arity-before-arguments
checking, predicted `memory_cells` guarding for string repetition, and
deterministic diagnostics), following D497
(`method_type_params`/`method_param_names`/`method_param_types`/`method_rets`
meta declaration-metadata queries with ordered per-method
`List[List[Str]]`/`List[Str]` results and absent-declaration empty lists),
following D496 (`attribute_args`/`variant_field_types` meta
declaration-metadata queries with ordered `List[List[Str]]` results and
absent-declaration empty lists), following D495 (`ty`/`field_types`/
`param_types`/`impl_trait`/`impl_target` meta declaration-metadata queries
with absent-declaration defaults), following D494 (`type_params`/
`param_names`/`ret` meta declaration-metadata queries with ordered `List[Str]`
results and absent-declaration defaults), following D493
(`field_names`/`variant_names`/`method_names` meta declaration-metadata
queries with ordered `List[Str]` results and absent-declaration empty lists),
following D492 (deterministic differential fuzzing expanded from nineteen to
twenty families with a `bindings` generator covering explicit typed and
untyped `let` bindings, tuple and nested-tuple destructuring, local helper
bindings, and affine string/list bindings), following D491 (deterministic differential fuzzing
expanded from eighteen to nineteen families with a `constants` generator
covering top-level `const` declarations, constant arithmetic, short-circuit
constant evaluation, and constant-driven functions and loops), following D490
(`trim`/`to_lower`/`to_upper` meta string normalization builtins with
arity/type checks and canonical expression decoding), following D489
(deterministic differential fuzzing expanded from seventeen to eighteen
families with a `booleans` generator covering boolean operators,
short-circuit side effects, comparison chains, `if`/`elif`/`else`
classification, and compound-condition loops), following D488
(`split`/`join` meta string builtins with arity/type checks and canonical
expression decoding), following D487 (deterministic differential
fuzzing expanded from sixteen to seventeen families with a `recursion`
generator covering self-recursive contract-annotated functions, ref-list
recursive traversal, accumulator recursion, and alternating-sign recursion),
following D486 (`index_of`/`replace` meta string transform builtins with
arity/type checks and canonical expression decoding), following D485 (deterministic
differential fuzzing expanded from fifteen to sixteen families with a `refs`
generator covering `ref`/`mut ref` functions and methods, chained mutating
calls, counter swaps, and list element writes/swaps), following D484
(`starts_with`/`ends_with` meta string predicate builtins with arity/type
checks and canonical expression decoding), following D483 (file-backed
canonical reflection schema caching under the
shared cache root with digest-keyed
`reflection-schemas/<digest>.octo-reflect` entries and miss handling),
following D482 (canonical reflection schema encoding/decoding under
`octo-reflect-v1` with strict structure diagnostics), following D481 (keyed
meta expansion manifest build caching
under `octo-meta-manifest-build-v1` with module/schema/request/limit keys
and validated cache hits that skip evaluation), following D480 (keyed
meta evaluation caching under `octo-meta-eval-v1` with expression/schema/
limit keys and miss-triggered re-evaluation), following D479 (canonical
meta expression encoding/decoding
under `octo-meta-expr-v1` with digest-keyed cache material and strict
structure diagnostics), following D478 (deterministic
differential fuzzing expanded from fourteen to fifteen families with an
`operators` generator covering custom binary/unary/comparison operator
methods, compound assignments, and reverse operators), following D477
(file-backed canonical meta value caching under the shared cache root with
digest-keyed `meta-values/*.octo-value` entries and miss handling for
missing/corrupt/digest-mismatched files), following D476
(arity/type-checked meta string builtins `to_str` and `contains`), following
D475 (canonical meta value encoding/decoding under
`octo-meta-value-v1` with strict structure diagnostics), following D474
(deterministic differential fuzzing expanded from thirteen to fourteen families
with a `loops` generator for contract-annotated while loops, break/continue,
nested loops, for range/list loops, method loop mutation, and early exits),
following D473 (canonical meta
expansion manifest decoding and schema-validated file-backed manifest caching
under the shared cache root), following D472 (strict canonical record/value
decoding with deterministic offset diagnostics for cache-artifact validation),
following D471
(deterministic differential fuzzing expanded from twelve to thirteen families
with a `vectors` generator for fixed-width
vector creation/indexing/length/reductions/elementwise arithmetic/min-max/
reverse, mutable lane writes/swaps, comparisons, struct/enum vector fields,
splat, and vector lists), following D470 (meta expansion manifest construction
from ordered declaration-position splice requests under one schema-context
evaluator with shared hygiene counters and cumulative budgets), following D469
(deterministic meta expansion manifest validation against reflection schemas:
`validate_against` with `SchemaDigestMismatch`/`PositionMismatch`
diagnostics), following D468
(deterministic differential fuzzing expanded from eleven to twelve families
with a `tuples` generator for structural tuple
returns/indexing/destructuring, nested tuples, tuple fields, tuple match
patterns, `List[(Int, Int)]` rows, and `Option[(Int, Int)]` patterns),
following D467 (versioned canonical C2.2 meta expansion manifest:
`MetaExpansion`/`MetaExpansionManifest` over ordered declaration splice
results with schema and content digests), following D466
(deterministic hygienic binder renaming of C2.2 meta syntax values:
`MetaExpr::Hygiene` with per-evaluation `MetaHygiene` counters, `Expansion(n)`
provenance, and capture-free fresh binder names), following D465
(declaration-position C2.2 meta splice
validation: `MetaExpr::Splice` over `Decl`/`Field`/`Variant`/`Method` with
matching-kind checks and deterministic `SpliceMismatch` diagnostics),
following D464 (deterministic differential fuzzing expanded from ten to eleven
families with a `strings` generator for owned string
concatenation/equality/byte length, string-payload structs/enums, `List[Str]`
loops, `Option[Str]`/`Result[Str, Int]` patterns, and string-bearing item
rows), following D463 (typed C2.2 meta syntax values
`MetaSyntax { kind, provenance, binders, spans }` with definition/call-site
origins and deterministic `MetaHygiene` fresh-name counters), following D462
(arity/type-checked pure C2.2 meta builtins `MetaExpr::Builtin`: `len`, `abs`,
`min`, `max` with deterministic error stacks), following D461 (capability-gated C2.2 declaration-metadata
queries in the pure meta evaluator: `MetaExpr::Decl` over `ReflectionSchema`
with a closed field set, private-declaration capability, missing-context
errors, and deterministic eval stacks), following D460 (pure C2.2 `MetaExpr`/`MetaValue` meta-evaluator foundation with checked
arithmetic, short-circuit booleans, branching, indexing/field access,
structural equality, and deterministic step/memory/output/recursion budgets),
following D459 (closed versioned C2.1
reflection schema `octo-reflect-v1` with
`DeclInfo`/`FieldInfo`/`VariantInfo`/`MethodInfo`/`AttrInfo`, canonical
`CanonicalRecord` encoding/digest over declaration metadata only, and
`octo-dev reflect <file>`), following D458
(declaration/field/variant attribute syntax `@name`/`@name(args)` parsed,
formatted, and outlined/shown by `octo-dev` with explicit resolver rejection
until C2 expansion lands), following D457 (deterministic differential fuzzing
expanded from nine to ten families with a `nested` generator for nested
enum-shaped `Option`/`Result`/`List` values and list rows: replay tokens,
level minimization, and compile/three-way replay parity across seeds),
following D456 (nested enum-shaped `Option`/`Result` C-ABI compositions
extended to bare `List[T]` composite sides over C-ABI-safe list elements:
two-word list payloads, recursive list-side conversions, owned/LLVM
parity, 14 `wasm_d456_*` exports, and refreshed snapshots), following
D455 (nested enum-shaped `Option`/`Result` C-ABI
compositions extended to `Option[List[T]]` composite sides over C-ABI-safe
list elements: two-word list payloads, recursive affine-side and
`%T.CList` emission, active-side LLVM enum conversion, owned list-depth
threading, owned/LLVM parity, 18 `wasm_d455_*` exports, and refreshed
snapshots), following D454 (C5.1 dataflow completion: shared `MustSet`
meet-semilattice, reusable `dominators(successors, entry)`, monotone
`iterate(initial, transfer)`, migration of `Cfg::dominators`, the machine-IR
verifier dominators, and the three borrow-checker loop fixed points onto the
shared framework with unit tests and no behavior change), following D453
(nested enum-shaped `Option`/`Result`
C-ABI compositions extended to direct `Str` sides in generic `Result` pairs
and depth-two-through-sixty-three affine `Str` option-chain sides: generic
`EnumOption`/`EnumResult` rows, owned/LLVM parity, five `wasm_d453_*`
exports, and refreshed snapshots), following D452 (nested enum-shaped
`Option`/`Result` C-ABI compositions over direct `Str`/`Option[Str]` payload
sides: canonical nested `Str`/`Option[Str]` rows, recursive widths,
owned/LLVM parity, and wasm fixtures), following D451 (deterministic differential fuzzing expands
from eight to nine families with the `parallel` generator for
`parallel_map`/context-worker execution, deterministic result printing, empty
counts, and accumulated totals under `octo-fuzz-v1` replay-token,
minimization, and compile/three-way parity coverage with no compiler semantics
change), following D450 (deterministic differential fuzzing expands from
seven to eight families with the `aggregates` generator for nested copy/affine
structs, tuples, fixed vectors, affine-payload user enums, methods, patterns,
`Option`/`Result`, and list iteration, with `octo-fuzz-v1` replay-token,
minimization, and compile/three-way parity coverage and no compiler semantics
change), following D449 (shared
`CaptureMode { Shared, Mutable, Move }` capture lattice with strongest-wins
`join` ordered `Shared < Mutable < Move` and `capture_mode(defs, ty, is_mut,
by_value)` over the D448 shareability helpers in `crates/compiler/src/share.rs`,
with unit tests and no syntax, pipeline, or backend change), following D448
(centralized
`crates/compiler/src/share.rs` shareability/capture classification for future
structured parallel regions and closures: `ShareClass { Share, Move,
ExclusiveChunk }`, `share_class(defs, ty)`, and `is_shareable(defs, is_ref,
ty)` over `TypeDefs::is_copy` with unit tests and no syntax, pipeline, or
backend change), following D447
(scalar-payload user enums as scalar user struct fields, scalar structural
tuple elements, and scalar user enum variant fields in C-ABI positions:
embedded `1 + max_fields` leaf-word widths distinct from padded standalone
rows, enum-aware `Bool`/tag normalization through structure-aware scalar
aggregate staging, profile-aware field/element predicates and resolver
acceptance with updated hints, LLVM/owned backend differential fixtures, and
21 new `wasm_scalar_enum_embed_*` exports with host checks and refreshed
snapshots), following D446 (scalar user structs as elements of scalar
structural tuples in C-ABI positions: flattened D435 struct leaf counts in
`%T.CTuple<N>` row widths, struct C-row conversion and collector recursion,
`Bool` leaf normalization, profile-aware scalar-versus-affine tuple checks and
resolver acceptance with updated hints, LLVM/owned backend differential
fixtures, and 14 new `wasm_scalar_tuple_struct_*` exports with host checks and
refreshed snapshots), following D445 (fixed-width scalar vectors as scalar
structural tuple elements in C-ABI positions: lane-count `%T.CTuple<N>` row
widths, vector C-row conversion and collector recursion, `Bool` lane
normalization, resolver acceptance and updated hints, LLVM/owned backend
differential fixtures, and 14 new `wasm_scalar_tuple_vec_*` exports with host
checks and refreshed snapshots), following D444 (scalar-payload user enums as
affine user struct fields, affine-payload user enum variant fields, and affine
structural tuple elements alongside `Str` and scalar aggregate fields:
`%T.CEnum`/`%T.CEnum_<Name>` row words in widened affine rows, tag and `Bool`
normalization, zeroed inactive words, recursive LLVM and owned conversion,
resolver acceptance and updated hints, LLVM/owned backend differential
fixtures, and 12 new `wasm_aff_scalar_enum_*` exports with host checks and
refreshed snapshots), following D443 (affine structural tuples with affine user
struct and affine-payload user enum elements alongside scalar aggregate,
affine tuple, and `Str` elements: recursive
`%T.CStructAffine_<Name>`/`%T.CEnumAffine_<Name>` row words contributing to
`%T.CTupleAffine<W>` and widened `Option`/`Result` rows, shared SysV memory
placement, recursive LLVM/owned struct/enum/tuple conversion, `Str`
transfer/cloning, `Bool` normalization, list strides, resolver acceptance and
updated hints, LLVM/owned backend differential fixtures, and 16 new
`wasm_aff_tuple_*` exports with host checks and refreshed snapshots), following
D442 (affine user structs and affine-payload user enums with nested affine
user struct and affine-payload user enum fields alongside scalar aggregate,
affine tuple, and `Str` fields: recursive
`%T.CStructAffine_<Name>`/`%T.CEnumAffine_<Name>` row words and shared SysV
memory placement, recursive LLVM struct/enum conversion, `Str` leaf
transfer/cloning, leaf-flag owned normalization and list strides, resolver
acceptance and updated hints, LLVM/owned backend differential fixtures, and 21
new `wasm_aff_nested_*` exports with host checks and refreshed snapshots),
following D441 (affine-payload user enums with nested affine structural tuple
variant fields alongside scalar aggregate and `Str` fields: widened
`%T.CEnumAffine_<Name>` row words and shared SysV memory placement, recursive
LLVM tuple conversion, `Str` leaf transfer/cloning, leaf-flag owned
normalization and list strides, resolver acceptance and updated hints,
LLVM/owned backend differential fixtures, and 17 new
`wasm_aff_enum_tuple_*` exports with host checks and refreshed snapshots),
following D440 (affine user structs with nested affine structural tuple fields
alongside scalar aggregate and `Str` fields: widened
`%T.CStructAffine_<Name>` row words and shared SysV memory placement, recursive
LLVM tuple conversion, `Str` leaf transfer/cloning, leaf-flag owned
normalization and list strides, resolver acceptance and updated hints,
LLVM/owned backend differential fixtures, and 11 new
`wasm_aff_struct_tuple_*` exports with host checks and refreshed snapshots),
following D439 (affine structural tuples with nested scalar
user struct, scalar structural tuple, and fixed-width scalar vector elements
alongside `Str` elements flattened to one C word per scalar leaf: leaf-count
`%T.CTupleAffine<W>` rows and shared SysV memory placement, recursive LLVM
element conversion, leaf-flag owned normalization and list strides, resolver
acceptance and updated hints, LLVM/owned backend differential fixtures, and 20
new `wasm_aff_tuple_nested_*` exports with host checks and refreshed
snapshots), following D438 (affine user structs with nested scalar user
struct, scalar structural tuple, and fixed-width scalar vector fields alongside
`Str` fields flattened to one C word per scalar leaf: leaf-count
`%T.CStructAffine_<Name>` rows and shared SysV placement, recursive LLVM field
conversion, leaf-flag owned normalization and list strides, resolver
acceptance and updated hints, LLVM/owned backend differential fixtures, and 12
new `wasm_aff_struct_nested_*` exports with host checks and refreshed
snapshots), following D437 (affine-payload user enums with nested scalar user
struct, scalar structural tuple, and fixed-width scalar vector variant fields
alongside `Str` fields flattened to one C word per scalar leaf: leaf-count
`%T.CEnumAffine_<Name>` rows and shared SysV placement, recursive LLVM field
conversion, leaf-flag owned normalization and list strides, export wrapper
`enum_temp_base` frame rebasing, resolver acceptance and updated hints,
LLVM/owned backend differential fixtures, and 12 new `wasm_aff_enum_nested_*`
exports with host checks and refreshed snapshots), following D436
(scalar-payload user enums with nested scalar user struct,
scalar structural tuple, and fixed-width scalar vector variant fields
flattened to one C word per scalar leaf: leaf-count `%T.CEnum_<Name>` rows and
shared SysV placement, recursive LLVM field conversion, leaf-flag owned
normalization and list strides, resolver acceptance and updated hints,
LLVM/owned backend differential fixtures, and 12 new `wasm_enum_nested_*`
exports with host checks and refreshed snapshots), following D435 (scalar
user structs with nested scalar user
struct, scalar structural tuple, and fixed-width scalar vector fields flattened
to one C word per scalar leaf: leaf-count `%T.CStruct_<Name>` rows and SysV
placement, recursive LLVM field conversion, leaf-flag owned normalization and
list strides, resolver acceptance and updated hints, LLVM/owned backend
differential fixtures, and 16 new `wasm_struct_nested_*` exports with host
checks and refreshed snapshots), following D434 (nested enum-shaped
`Option`/`Result` compositions whose leaves are plain `Int`/`Bool`,
scalar/affine-payload user enums, scalar/affine user structs, scalar/affine
structural tuples, or fixed-width scalar vectors: recursive per-side widths,
vector-tagged named rows, vector lane conversion with `Bool` normalization and
padding zeroing, generic owned vector-side conversion, resolver acceptance and
updated hints, LLVM/owned backend differential fixtures, and 19 new
`wasm_nested_vec_*` exports with host checks and refreshed snapshots), following D433 (nested
enum-shaped `Option`/`Result` compositions whose leaves are plain `Int`/`Bool`,
scalar/affine-payload user enums, scalar/affine user structs, or
scalar/affine structural tuples: recursive per-side widths, struct/tuple-tagged
named rows, affine struct/tuple ownership and LLVM branching, generic owned
struct/tuple-side conversion helpers, resolver acceptance and updated hints,
LLVM/owned backend differential fixtures, and 21 new `wasm_nested_struct_*`
exports with host checks and refreshed snapshots), following D432 (nested enum-shaped
`Option`/`Result` compositions over plain scalars and scalar/affine user
enums: recursive per-side widths, recursively tagged named rows, recursive
affine ownership/branching, generic directional owned conversion helpers,
resolver acceptance and updated hints, LLVM/owned backend differential
fixtures, and 19 new `wasm_nested_*` exports with host checks and refreshed
snapshots), following D431 (multi-field affine-payload
user enum variants with any number of `Int`/`Bool`/`Str` fields per variant
and at least one `Str` field somewhere: flattened per-field C rows of
`max(3, 1 + widest variant words)` with `%T.CEnumAffine_<Name>` for wider
rows, widened `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` payload
rows, per-field LLVM/owned conversions with `Str` transfer/clone and `Bool`
normalization, resolver acceptance and updated hints, backend differential
fixtures, and 12 new `wasm_mf_*` exports with host checks and refreshed
snapshots), following D430 (mixed plain `Int`/`Bool` and scalar or affine
user-struct `Result` C-ABI sides as standalone values and list rows:
two-word `{value, 0}` plain side rows with `Bool` normalization, widened
`%T.CResultStruct_<Ok>_<Err>` rows with plain-side tags, active-side padding
and inactive/short-side zeroing, legacy `%T.CResultStruct` reuse for narrow
rows, non-Copy owned/caller-owned classification for affine struct sides,
resolver acceptance and updated hints, LLVM/owned wrappers and extern calls,
backend differential fixtures, and 19 new `wasm_mixed_struct_*` exports with
host checks and refreshed snapshots), following D429 (affine user-enum `Option`/`Result`
payload values and list rows: `%T.COptionEnum_<Name>`/
`%T.CResultEnum_<Ok>_<Err>` rows with affine enum payloads contributing
three C words, mixed scalar/affine-enum and plain `Int`/`Bool` `Result`
sides, non-Copy owned/caller-owned classification in `machine_ir.rs` and
owned `x86_64.rs`, guarded LLVM forward conversions and branchless reverse
conversions, active-side `Str` transfer/clone and inactive/short-side
zeroing, resolver acceptance and updated hints, LLVM/owned wrappers and
extern calls, backend differential fixtures, and 16 new `wasm_payload_*`
exports with host checks and refreshed snapshots), following D428 (affine
structural tuples with `Int`/`Bool`/`Str` leaves and at least one `Str` leaf
as standalone values, list elements, `Option`/`Result` payload values, and
list rows with `%T.CTupleAffine<W>` rows of `Int/Bool leaves + 2 * Str
leaves` words, widened `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>`
rows, offset-aware recursive conversions, and 16 new `wasm_tup_*` exports
with host checks and refreshed snapshots), following D427 (affine user-struct `Option`/`Result`
payload values and list rows: non-Copy owned/caller-owned classification in
`machine_ir.rs` and owned `x86_64.rs`, `%T.COptionStruct_<Name>`/
`%T.CResultStruct_<Ok>_<Err>` C rows of `1 + max(payload C words)` words,
active-side `Str` transfer/clone and inactive-word zeroing in both
directions, resolver acceptance and updated hints, LLVM/owned conversions and
wrappers, 9 new `wasm_rec_*` exports with host checks and refreshed
snapshots), following D426 (affine user structs with `Int`/`Bool`/`Str`
fields and at least one `Str` field as standalone values and list elements:
shared classification/width/passing descriptors in `abi.rs` and mirrored
machine-IR classes, `%T.CStructAffine_<Name>` memory rows of `max(3, words)`
words, resolver acceptance and updated hints, LLVM/owned conversions and
wrappers, 7 `wasm_rec_*` exports with host checks and refreshed snapshots),
following D425 (recursively nested safe enum-shaped
scalar `Option`/`Result` compositions over nested scalar option chains and
plain scalars as standalone values and `List[...]` rows: recursive
classification, C widths, and pure-scalar-option-chain guards in
`abi.rs`/`machine_ir.rs` mirrored in owned `x86_64.rs`, recursively tagged
`%T.COption...`/`%T.CResult...` named LLVM rows and nested-scalar-option
flat-word bridging in `llvm_ir.rs`, offset-based recursive owned row
normalization, resolver hint updates, compiler/LLVM/owned unit tests,
LLVM/owned CLI differential fixtures, and 27 `wasm_nested_*` exports with
host checks and refreshed snapshots), following D424 (mixed plain
`Int`/`Bool` and enum-shaped
scalar `Result` C-ABI values and list rows: plain two-word `{value, 0}` side
rows with `Bool` normalization, `%T.CResultEnum_<OkTag>_<ErrTag>` widened rows
and existing `%T.CResultEnum` reuse in `abi.rs`/`llvm_ir.rs`/`x86_64.rs`,
resolver hint updates, compiler/LLVM/owned unit tests, LLVM/owned CLI
differential fixtures, and 17 `wasm_mixed_*` exports with host checks and
refreshed snapshots), following D423 (recursively nested scalar
structural-tuple C-ABI values, list elements, and `Option`/`Result`
payloads/rows: recursive classification and flattened scalar-leaf arity/
bool-flag helpers in `abi.rs`, depth-first C flattening and recursive internal
LLVM struct rebuilding in `llvm_ir.rs`, leaf-aware conversion/strides in
owned `x86_64.rs`, resolver hint updates, compiler/LLVM/owned unit tests,
LLVM/owned CLI differential fixtures, and 14 wasm nested-tuple exports with
host checks and refreshed snapshots), following D422 (raising the shared direct nested
scalar/affine-string `Option` C-ABI chain depth bound from 31 to 63 via
`abi.rs::MAX_NESTED_OPTION_CHAIN_DEPTH`, depth-63 boundary and codegen tests,
a depth-32 CLI differential fixture, and wasm depth-32 value/row exports with
refreshed snapshots), following D421 (C-ABI `Option`/`Result` payload values
and list rows over fixed-width scalar vectors `Vector[Int|Bool, N]`
(`1..=16`): `%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` rows of
`1 + max(payload C words)` `i64` words with `lanes.max(2)` payload words,
shared `abi.rs` `byval`/hidden-`sret` memory placement, LLVM/owned/wasm
conversions, resolver hint updates, differential and wasm fixtures, and
refreshed snapshots), following D420 (C-ABI `Option`/`Result` payload values
and list rows over scalar user structs and scalar structural tuples of any
field/element count: widened
`%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>`/
`%T.COptionTuple_<N>`/`%T.CResultTuple_<Ok>_<Err>` rows, shared `abi.rs`
`byval`/hidden-`sret` memory placement, LLVM/owned/wasm conversions, resolver
hint updates, differential and wasm fixtures, and refreshed snapshots),
following D419 (C-ABI `Option`/`Result` payload values and list rows over
scalar user enums of any number of `Int`/`Bool` fields per variant: widened
`%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows, shared `abi.rs`
`byval`/hidden-`sret` memory placement, LLVM/owned/wasm conversions,
resolver hint updates, differential and wasm fixtures, and refreshed
snapshots), following D418 (multi-field scalar-payload user-enum
C-ABI values and list elements: any number of `Int`/`Bool` fields per variant
as standalone extern/export values and recursive C-ABI list elements,
per-wide-enum `%T.CEnum_<Name>` rows of `(1 + max_fields).max(2)` words,
shared `abi.rs` SysV memory placement for multi-field enums, owned x86-64
wide-row conversion/allocation/wrapper paths, resolver hint updates,
classifier/backend unit and differential tests, and wasm multi-field enum
exports/host checks with refreshed snapshots, while `Option`/`Result`
payloads and their list rows remained limited to zero- or one-field scalar
enums), following D417 (arbitrary-arity scalar structural tuple
C-ABI values and list elements: any arity of at least two `Int`/`Bool`
elements as standalone extern/export values and recursive C-ABI list
elements, `%T.CTuple<N>` rows of one word per element, shared `abi.rs` SysV
memory placement for three-or-more-element tuples, owned x86-64 list-row
allocation/wrapper paths, resolver hint updates, classifier/backend unit and
differential tests, and wasm three-/four-element tuple exports/host checks
with refreshed snapshots, while `Option`/`Result` payloads and their list
rows remained exactly-two-element tuples), following D416 (arbitrary-field
scalar user struct C-ABI values and list elements: any non-empty `Int`/`Bool`
field count as standalone extern/export values and recursive C-ABI list
elements, `%T.CStruct_<Name>` rows of `max(2, field_count)` words, shared
`abi.rs` SysV memory placement for three-or-more-field structs, owned x86-64
list-row and wrapper paths, resolver hint updates, classifier/backend unit
and differential tests, and wasm four-field exports/host checks with
refreshed snapshots), following D415 (fixed-width scalar vector C-ABI values and list elements:
shared `abi.rs` classification and SysV placement for `Vector[Int|Bool, N]`
with `N` in `1..=16`, named `%T.CVector_<N>` LLVM/wasm mappings, owned x86-64
conversion and wrapper paths, resolver `E0009` hints, classifier/backend unit
and differential tests, wasm exports/host checks with refreshed snapshots),
following D414 (fail-closed zero-search proof-lite witness
minting/replay: unit-propagation contradictions, structural DNF certificates
with pruned-cube certificates, linear-combination/integer-split cube
infeasibility certificates, Boolean branch trees, corruption-rejection unit
coverage, and the nested-loop `loop_nested_mutated` prove fixture pinning
nested calls, mutated aggregates, missing inner facts, bad entry, and
non-preserved mutation), following D413 (interface cache-only boundary and
generic template body exclusion, pinned by a compiler unit test that generic
body edits leave interfaces/fingerprints unchanged while signature/contract
changes alter them), following D412 (remaining forward-design gates and the
whole-program generic linkage rule: template-module-owned concrete instance
symbols, no interface template bodies or weak/linkonce, LLVM/owned
module-object cache/linkage test, and explicit deferrals for floats/tensors,
GPU, nested/wasm concurrency, CFG migration, Rust ABI expansion, owned wasm,
automatic optimizer selection, and C10.2 measurement), following D411
(whole-program cross-module proof-summary
eligibility pinned by the multi-module `cross_module_proof_summaries` fixture,
with proved-only `ensures` assumptions, exact return/`mut ref` transfer,
cyclic `unknown` verdicts, no interface summary section, and no
trusted/declared assumption mode), following D410 (proof-lite literal selection over
fixed-lane vector aggregate leaves with shared node-budget accounting,
exact lane-arity shape validation, lane-wise fresh union/conditional
equality, nested list/struct/enum vector reads and symbolic vector/lane
writes, unit coverage, and the `literal_vector_aggregate_index` prove
fixture), following D409 (gate review: explicit `as *` glob-import
parser rejection with program-global type names, kept D279 V3 predication
deferral, shared source-located runtime observability contract with DWARF
deferred, kept generic ABI `E0009` rejection, and gated S6/S7 rollout with
LLVM default), following D408 (repository-only single-file syntactic
`octo-dev callers <file> <name>` and `octo-dev reaching-tests <file> <name>`
context queries with exact/`Type.method`/trait-qualified/method-suffix call
resolution, shortest deterministic test paths, deterministic output, usage
exit 2, unknown-target exit 1, and no compiler or public-CLI change), following
D407 (centralized `target.rs` vector/parallel/
debug facts, deterministic per-recipe emitters tied to actual lowering types/
symbols including native owned `scalar-form`, target-fact cost inputs, and
measured runtime/code-size/debug-info baselines with `chosen=none`), following
D406 (safe post-monomorphization MIR `constant-folding`,
`dead-code-elimination`, and proof-guided `proved-check-elimination` in the
explicit canonical opt-in order, an ordered `--mir-passes <list>` surface on
`emit`/`build`/`run` with validation and stderr notes, conservative trap/drop/
effect preservation, `mir_passes` self-profile timing, blessed `tests/pass`
snapshots, and interpreter/LLVM/owned differential parity tests), following
D405 (deterministic differential
fuzzing expanded from five to seven families with trait/impl/bound/qualified-
dispatch and tuple/or-pattern/guard/let-destructuring generators,
compile-across-seeds unit coverage, replay determinism tests, expanded family
parse errors, and unchanged `octo-fuzz-v1` tokens/minimization), following
D404
(verifier-minted optimizer transactions starting only from `VerifiedProgram`,
named `MirPass` steps through `PassContext`, strengthened MIR/CFG/trap/drop/
move/order verification, legality and proved-fact check-integrity re-checks,
deterministic change-log spans, atomic revert with failure-injection/
idempotence tests, and unchanged `selection-disabled`/default IR/code),
following D403 (deterministic named MIR
pass manager with explicit order, verify-after-pass minting of opaque
`VerifiedProgram` tokens without bypass, proof-lite-fact-gated proved-check
elimination, deterministic MIR/CFG/machine-IR dumps, and `octo-dev pass-dump
[--bless]` with audited `tests/pass` corpus snapshots and zero default IR/code
change), following D402
(driver-owned memoized legality/plan analysis queries with canonical
profile-scoped keys, proof-report-scoped evidence caching, unchanged
`octo-dev` report output, and query/cache unit coverage), following D401
(proof-lite minted opaque
`ProvedCheckFacts` token carrying only proved ensures facts with provenance,
consumed by explicit `--strip-checks proved` stripping while preserving D032
strictness; unit coverage plus interpreter/LLVM/owned stripped-vs-unstripped
behavior parity test), following D400 (proof-lite conditional partitions
extended to shape-backed parameter/nested list symbols: equal shapes relate
lengths and constant slots written on either side, proving nested
conflicting-key, struct-field list, and depth-3 partitions while keeping inner
symbolic-write/partitioned lists and unwritten slots conservative; new
`nested_conflicting_symbolic_keys` prove fixture and unit coverage), following
D399 (every `tests/run` fixture declares an
audited `backends` directive: 80 `owned` parity fixtures including the 56
previously unmarked fixtures verified three-way, and one explained
`owned-unsupported` fixture; `octo-dev audit` and the `m0` harness require and
validate the file, directive exclusivity, and `owned-unsupported` rationale),
following D398 (proof-lite conflicting symbolic/constant
parameter-backed list keys modeled as fresh piecewise conditional symbols with
exact partition reads, write-side read-cache invalidation, vector conditional
equality, summary-export rejection for partitioned lists, a new
`conflicting_symbolic_keys` prove fixture, updated precision goldens, and unit
coverage), following D397 (explicit `octo test --native` per-test
native executables on LLVM or `OCTO_BACKEND=owned` with interpreter-parity
selection, status/summary output, body-stdout suppression, trap reasons, and
exit codes; uncached module-executable driver helpers; LLVM selected-entry
symbol fix; unit and CLI runner differential tests), following D396
(proof-lite literal selection bounded by a 128-item per-list cap and 256-node
total literal-tree budget shared across alternatives/slots, nested-list enum
write and budget-boundary prove fixtures, unit coverage, and silent DNF
budget exhaustion without stderr debug output), following D395 (canonical `octo-interface-artifact-v1`
module artifacts with embedded interface, ordered dependency closure trace,
and digest; `dependency_trace`/`module_query_key` ordered traces with
cycle/missing handling; closure lines in cache identity; artifact/digest/
closure validation before module-object reuse, with interface unit tests and
CLI modules/cache fixture coverage), following D394 (root `AGENTS.md` reduced
to a concise index under the 32 KiB runtime context budget, detailed
invariants split into five package-local compiler/tooling worker guides
linking canonical docs, and `octo-dev audit` enforcing the budget, guide
presence/links, and guide content constraints with unit and integration
tests), following D393 (shared
SysV C-ABI argument placement in `abi.rs` driving LLVM and owned x86-64
export/extern wrappers and calls, wide scalar/`Bool`/`Str`/`Option[Str]`/`sret`
differential tests, and `byval` stack aggregates), with D392 immediately
preceding it (generic trait method
signatures, trait-qualified calls, generic impl targets with recursive bound
checking, and interface v6 trait/impl generic parameters, with
parser/formatter/resolver/interface tests, run/oracle/trace/UI coverage),
following D391 (nominal traits, impl blocks, static type-parameter bounds,
static bound-driven method dispatch through monomorphization, and interface
v5 trait/impl/bound records), following D390 (enum/Option/Result variant patterns nested
inside tuple match patterns, with a new HIR/MIR `IsVariant` discriminant test,
synthesized per-slot payload extraction, variant-aware exhaustiveness
witnesses, and run/oracle/trace/UI/prove coverage), following D389 (explicit
`let` fresh-local bindings and `let` tuple destructuring lowered to existing
HIR with parser/formatter/resolver coverage and owned-parity run fixture),
following D388 (proof-lite
constant-divisor quotient/remainder pair sharing and a bounded sound carry
decomposition for parity/divisibility/quotient-sum congruence, with negative
claims kept failed), following D387 (proof-lite prover-idiom hints mapped from unknown
causes and rendered on unknown legality evidence, plus repository-only
`octo-dev map`/`show`/`deps` single-file inspection queries), following D386
(proof-lite enum equality/discriminant refinement with `requires`-seeded
branch paths, unique feasible variant-arm selection under the current path,
and no-injectivity-preserving negatives, plus `octo check`/`emit
--self-profile` phase timings and `octo-dev bench save|compare`
host/toolchain baseline and tolerance-ratchet tooling), following D385 (enum/Option/Result `|` or-patterns via
per-variant expansion with name/position/type compatibility, explicit parser
rejection of reference patterns, and the C5.4 decision keeping custom-index
projections/compound/swap/parallel targets rejected), following D384
(enum/Option/Result match guards through cloned field locals and scoped `If`
chains, plus regular-function tuple parameter patterns with hidden parameter
locals and body-prologue `Destructure`), following D383 (standalone usefulness
pattern matrix with deterministic witness diagnostics and tuple or-patterns),
following D382 (differential/fuzz corpus expansion:
five deterministic scalar/struct/enum/generic/contract fuzz families with
complexity levels, versioned `octo-fuzz-v1` replay tokens, inclusive seed-range
runs, failure minimization, and optional `tests/run/*/backends` directives for
owned parity and `owned-unsupported` negative fixtures with audit validation),
following D381 (owned x86-64 nested place-chain validation
closure for P9: recursive nested list-index and vector-lane place validation
for assignment, compound assignment, and swaps, with deterministic lowering
and owned/LLVM differential fixtures), following D380 (owned x86-64
per-module separate compilation and module artifacts: scoped per-module
assembly emission with
cross-module `.globl` symbols and entry-only `main`, backend-tagged
`oobj-`/`olobj-` object caches with profile flags and validated interface
artifacts, `oexe-`/`olib-` module executable/library caches, multi-module
owned build/run/library/rust-crate wiring, and owned/LLVM executable-plus-
library-host differential and cache-reuse tests), following D379 (owned
x86-64 frame/layout and internal ABI capacity: checked per-type layout widths
replace the 34-qword ceiling, per-function scratch sizing replaces the fixed
scratch stride, arguments beyond six SysV GP slots pass on aligned caller
stack slots with `[rbp + 16]` callee reads, wide aggregate/enum/tuple/vector
returns keep the hidden-sret path, and wide-aggregate/stack-argument
owned-vs-LLVM differential tests plus deterministic 560/5376-byte frame checks
are recorded), following D378 (native
`--opt`/`--cpu` profile support for the owned x86-64 backend: profile flags
forwarded through owned build/run/library/rust-crate/link paths, profile-tagged
owned caches preserved, wasm32 rejection unchanged, and profile
acceptance/cache-isolation/differential tests), following D377 (W0 shared foundations: generic deterministic
fixed-point dataflow in `dataflow.rs` with CFG liveness and move/drop-state
analyses migrated onto it; shared layout/`FnAbi` descriptors extracted from
the owned backend into `layout.rs`; versioned canonical schema/wire codec and
shared interface digest in `schema.rs`; and bounded deterministic obligation
engine in `obligation.rs`, all with unchanged behavior), following
D376 (owned x86-64 bulk language-parity
workstream: arbitrary enum variant field counts within the layout stride,
copy-aggregate `ForList` elements, aggregate/list `Swap`, and acceptance of
programs carrying test definitions on native `run`/`build`, with
owned/LLVM differential fixtures and a deterministic lowering test; the
complete remaining owned-backend completeness inventory is under "Pending for
completeness" in `docs/forward-design.md` §13, and the consolidated
implementation-ready clusters for all remaining epics are in §14), following
D375 (shared
`CAbiOptionStrResultShape` descriptor and side-query helpers in `abi.rs`,
`c_abi_class_predicates!` `macro_rules!` predicate wrappers, `x86_64.rs`
predicate aliases to the shared classifier, and reusable
`host_runtime`/`compile_host_exe`/`compile_bridge_cdylib` helpers in
`backend.rs`; behavior and emitted assembly unchanged), following D374 (outer-option direct C-ABI
`Option[Result[Option[Str], Option[Str]]]`,
`Option[Result[Option[Str], Str]]`, and
`Option[Result[Str, Option[Str]]]` values and `List[...]` rows, including
nested lists and `Option[List[...]]` compositions, on LLVM, owned x86-64, and
wasm, using 40-byte `%T.COptionOptionStrResult = { i64,
%T.CResultOptionStr }` aggregates and stride-aware 48-byte internal owned
rows with outer-tag normalization, zeroed `None` inner results,
D372/D373 inner conversion, backend differential fixtures, and freestanding
wasm fixture/Node host coverage with 192 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D373 (asymmetric direct C-ABI
`Result[Option[Str], Str]` and `Result[Str, Option[Str]]` values and
`List[Result[...]]` rows, including nested lists and `Option[List[...]]`
compositions, on LLVM, owned x86-64, and wasm, reusing the 32-byte
`%T.CResultOptionStr = { i64, %T.COptionStr }` aggregates and 40-byte
internal owned rows with result-tag and option-tag normalization, plain
`Str` sides taking ownership and canonicalizing option tag `0`, inactive
sides zeroed, backend differential fixtures, and freestanding wasm
fixture/Node host coverage with 177 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D372 (direct C-ABI
`Result[Option[Str], Option[Str]]` values and
`List[Result[Option[Str], Option[Str]]]` rows, including nested lists and
`Option[List[...]]` compositions, on LLVM, owned x86-64, and wasm, with
32-byte `%T.CResultOptionStr = { i64, %T.COptionStr }` aggregates,
independent result/option tag normalization, zeroed option `None` payloads,
D101 string transfer/cloning, stride-aware 40-byte internal owned rows,
backend differential fixtures, and freestanding wasm fixture/Node host
coverage with 167 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D371 (direct C-ABI
affine nested `Str` options `Option^d(Str)` for depths `2..=31` on LLVM,
owned x86-64, and wasm, with dynamically emitted
`%T.COption...Str = { i64, prev }` aggregates, `8*(depth+2)`-byte values and
list rows, depth-generic recursive conversion delegating down to the D101
`Option[Str]` conversion, `8*(depth+3)`-byte internal owned rows with a
34-qword scratch stride, depth-five and depth-thirty-one fixtures, a
depth-thirty-two rejection boundary, backend differential fixtures, and
freestanding wasm fixture/Node host coverage with 162 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D370 (direct C-ABI
`Option[Option[Option[Option[Str]]]]` values and
`List[Option[Option[Option[Option[Str]]]]]` rows on LLVM, owned x86-64, and
wasm, using 48-byte `%T.COptionOptionOptionOptionStr = { i64,
%T.COptionOptionOptionStr }` aggregates with outer/mid/inner-tag
normalization, zeroed deeper `None` payloads, recursive string
transfer/cloning through the D369 depth-three conversion, stride-aware
56-byte internal owned rows, backend differential fixtures, and freestanding
wasm fixture/Node host coverage with 158 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D369 (direct C-ABI
`Option[Option[Option[Str]]]` values and
`List[Option[Option[Option[Str]]]]` rows on LLVM, owned x86-64, and wasm,
using 40-byte `%T.COptionOptionOptionStr = { i64,
%T.COptionOptionStr }` aggregates with outer/mid-tag normalization, zeroed
inner `None` payloads, recursive string transfer/cloning through the D368
depth-two conversion, stride-aware 48-byte internal owned rows, backend
differential fixtures, and freestanding wasm fixture/Node host coverage with
153 C exports and refreshed `tests/wasm/expected.ll`/`expected.stdout`),
following D368 (direct C-ABI `Option[Option[Str]]` values and
`List[Option[Option[Str]]]` rows on LLVM, owned x86-64, and wasm, using
32-byte `%T.COptionOptionStr = { i64, %T.COptionStr }` aggregates with
outer-tag normalization, zeroed `None` inner payloads, tag-branching string
transfer/cloning through the D101 option conversion, stride-aware 40-byte
internal owned rows, backend differential fixtures, and freestanding wasm
fixture/Node host coverage with 148 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D367 (direct C-ABI
`Option[Result[Str, Str]]` values and `List[Option[Result[Str, Str]]]` rows
on LLVM, owned x86-64, and wasm, using 32-byte
`%T.COptionStrResult = { i64, %T.CResultStr }` aggregates with outer-tag
normalization, zeroed `None` inner payloads, tag-branching string
transfer/cloning through the D104 str-result conversion, stride-aware 40-byte
internal owned rows, backend differential fixtures, and freestanding wasm
fixture/Node host coverage with 143 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D366 (direct C-ABI
`Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values and
`List[Option[Result[...]]]` rows on LLVM, owned x86-64, and wasm, using
32-byte `%T.COptionMixedResult = { i64, %T.CResultMixed }` aggregates with
outer-tag normalization, zeroed `None` inner payloads, tag-branching string
transfer/cloning through the D359 mixed-result conversion, stride-aware
40-byte internal owned rows, backend differential fixtures, and freestanding
wasm fixture/Node host coverage with 138 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D365 (generalized
direct C-ABI nested scalar options of depth `2..=31` over `Int`/`Bool` on
LLVM, owned x86-64, and wasm, with dynamically named `%T.COption...` types,
`8*(depth+1)`-byte values and list rows, `depth+1` flattened wasm `i64`
arguments, dynamically sized owned wrapper frames/staging/hidden-sret
buffers/row strides, depth-five backend differential fixtures, a depth-32
rejection boundary, and freestanding wasm fixture/Node host coverage with 132
C exports and refreshed `tests/wasm/expected.ll`/`expected.stdout`), following
D364 (depth-four
direct C-ABI nested scalar options and list rows with 40-byte
`%T.COptionOptionOptionOption` values), following D363 (depth-three
direct C-ABI nested scalar options and list rows), following D362 (C-ABI list rows over built-in
enum-shaped `Option`/`Result` payloads `List[Option[Result[...]]]`,
`List[Result[Option[...], ...]]`, combinations with user-enum payloads,
recursively nested lists, and `Option[List[...]]` compositions on LLVM,
owned x86-64, and wasm, with fixed 24-byte C rows, stride-aware internal
enum rows, outer/inner tag and `Bool` normalization, zeroed inactive `None`
inner words, backend differential fixtures, and freestanding wasm
fixture/Node host coverage with 116 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D361 (standalone
C-ABI enum-shaped `Option`/`Result` values over built-in scalar
`Option`/`Result` payloads `Option[Result[...]]`, `Result[Option[...], ...]`,
and `Result[Result[...], ...]` on LLVM, owned x86-64, and wasm, reusing the
24-byte `%T.COptionEnum`/`%T.CResultEnum` aggregates with inner tag/`Bool`/
inactive-`None` normalization, backend differential fixtures, and
freestanding wasm fixture/Node host coverage with 112 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`), following D360 (mixed
scalar/`Str` `Result` C-ABI list rows
`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`, recursively
nested lists, and `Option[List[...]]` compositions on LLVM, owned x86-64, and
wasm, with fixed 24-byte `%T.CResultMixed` C rows, stride-aware 32-byte
internal enum rows, tag and `Bool` normalization, zeroed inactive scalar
words, tag-branching string transfer/cloning, backend differential fixtures,
and freestanding wasm fixture/Node host coverage with 108 C exports and
refreshed `tests/wasm/expected.ll`/`expected.stdout`), following D359
standalone mixed scalar/`Str` `Result` C-ABI values
(`Result[Int|Bool, Str]`/`Result[Str, Int|Bool]` as 24-byte
`%T.CResultMixed` aggregates with normalized tags, zeroed inactive scalar
words, tag-branching string transfer/cloning, SysV `byval`/hidden-`sret`
passing, and 104 C exports), following D358 C-ABI list rows over scalar-user-enum payload `Option`/`Result`
values (`List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
`Option[List[...]]` compositions with 24-byte `%T.COptionEnum`/
`%T.CResultEnum` rows, stride-aware 16/24-byte internal enum rows, outer/inner
tag and `Bool` normalization, zeroed inactive `None` inner words, 99 C
exports), following D357
standalone `Option[E]`/`Result[E1, E2]`
C-ABI values over scalar-payload user enums on LLVM, owned x86-64, and wasm,
with 24-byte `%T.COptionEnum`/`%T.CResultEnum = { i64, i64, i64 }` aggregates,
outer/inner tag and `Bool` normalization, zeroed inactive `None` inner words,
SysV `byval`/hidden-`sret` passing, backend differential fixtures, and
freestanding wasm fixture/Node host coverage with 95 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`, following D356
struct-payload `Option`/`Result` C ABI
list rows `List[Option[S]]`/`List[Result[S1, S2]]`, nested lists, and
`Option[List[...]]` compositions on LLVM, owned x86-64, and wasm, with fixed
24-byte C rows, stride-aware 16/24-byte internal enum rows, tag/`Bool`/word
normalization, zeroed inactive/absent words, backend differential fixtures,
and freestanding wasm fixture/Node host coverage with 90 C exports and
refreshed `tests/wasm/expected.ll`/`expected.stdout`, following D355
standalone `Option[S]`/`Result[S1, S2]` C-ABI values over one- or two-field
scalar user-struct payloads as 24-byte `%T.COptionStruct`/`%T.CResultStruct
= { i64, i64, i64 }` aggregates with tag/`Bool`/word normalization, zeroed
inactive payloads, SysV `byval`/hidden-`sret` passing, and wasm out-pointer-
plus-three-`i64` calls with 86 C exports, D354 scalar user structs as C-ABI
list rows (`List[S]`, nested lists, and `Option[List[S]]` compositions with
fixed 16-byte C rows and stride-aware internal conversion), D353 standalone
one- or two-field scalar user structs as 16-byte `%T.CStruct_<Name> = { i64,
i64 }` C-ABI values, and D352 C-ABI list rows
of tuple-backed
`Option[(Int|Bool, Int|Bool)]` and
`Result[(Int|Bool, Int|Bool), (Int|Bool, Int|Bool)]` elements as 24-byte
`%T.COptionTuple`/`%T.CResultTuple` rows on LLVM, owned x86-64, and wasm,
including recursively nested lists and `Option[List[...]]` compositions,
with tag/`Bool` normalization, zeroed inactive `Option` payloads,
backend differential fixtures, and freestanding wasm fixture/Node host
coverage with 75 C exports and refreshed
`tests/wasm/expected.ll`/`expected.stdout`, following D351 standalone
tuple-backed `Option`/`Result` C-ABI values with 24-byte
`%T.COptionTuple`/`%T.CResultTuple` aggregates, following D350 C-ABI lists of
two-element scalar structural tuples `List[(Int|Bool, Int|Bool)]`, nested
lists, and `Option[List[...]]` compositions with 16-byte `%T.CTuple2`
normalized rows, D417 generalizes standalone and list-element scalar
structural tuples to any arity of at least two `Int`/`Bool` elements with
`%T.CTuple<N>` rows, shared SysV memory placement for three-or-more-element
tuples, owned x86-64 list-row allocation/conversion fixes, resolver hint
updates, LLVM/owned/wasm unit and differential tests, and wasm
three-/four-element tuple fixtures while keeping `Option`/`Result` payloads
exactly two elements, following D349 standalone
two-element scalar structural tuple C ABI `(Int|Bool, Int|Bool)` on LLVM and
owned x86-64 with 16-byte `%T.CTuple2 { i64, i64 }` values, direct
two-register SysV passing, wasm flattened aggregate calls, `Bool` zero/one
normalization, backend differential fixtures, and freestanding wasm
fixture/Node host coverage with 64 C exports, following D348
freestanding wasm32 C-export fixture and Node host coverage for
affine-payload user-enum standalone values and list rows with 24-byte
`%T.CEnumAffine` rows, flattened three-i64 JS calling, string ownership
transfer/cloning, `Bool`/tag normalization, and the wasm export wrapper
parameter-type fix, following D347 standalone
affine-payload user-enum C-ABI parameters and returns on LLVM and owned
x86-64 with 24-byte `%T.CEnumAffine` values, SysV `byval`/hidden-`sret`
native passing, wasm aggregate lowering, string ownership transfer/cloning,
`Bool` payload and tag normalization, plus `backend` differential fixtures,
following D346 C-ABI lists of affine-payload user-enum elements with
24-byte `%T.CEnumAffine` rows, string ownership transfer/cloning, `Bool`
payload and tag normalization, nested and `Option[List[...]]` compositions,
following D345 freestanding wasm32 fixture coverage for
scalar-payload user-enum list rows and standalone values with JS host
conversion checks, Node host out-buffer allocation/freeing, and refreshed
`tests/wasm/expected.ll`/`expected.stdout`, following D344 standalone C-ABI
parameters and returns of
scalar-payload user enums on LLVM and owned x86-64 with 16-byte `%T.CEnum`
rows, normalizing `Bool` payloads and out-of-range tags, plus `backend`
differential fixtures, D418 generalizes standalone and list-element
scalar-payload user enums to any number of `Int`/`Bool` fields per variant
with per-wide-enum `%T.CEnum_<Name>` rows, shared `abi.rs` SysV memory
placement for multi-field enums, owned x86-64 wide-row paths, resolver hint
updates, LLVM/owned/wasm unit and differential tests, and wasm multi-field
enum exports, D419 extends C-ABI `Option`/`Result` payload values and list
rows over scalar user enums of any width with widened
`%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows, shared `abi.rs`
memory placement, LLVM/owned/wasm conversions, and differential/wasm tests,
following D343 C-ABI lists of scalar-payload user-enum
elements on LLVM and owned x86-64 with 16-byte `%T.CEnum` rows, nested and
`Option[List[...]]` compositions, normalizing `Bool` payloads and out-of-range
tags, plus `backend` differential fixtures, following D342 owned x86-64
nested lists over fixed-width vector leaves with vector `.clone()`, vector
list clone/drop, and nested vector-leaf compositions plus the
`nested_vector_lists` run fixture, following D341 owned x86-64 lists of
structural tuple elements including
affine/nested tuples with deep clone/drop, tuple list assignment, and nested
tuple-leaf lists plus the `tuple_lists` run fixture, following D340 owned
x86-64 enum payload fields holding fixed-width vector values with inline qword
lanes and vector-buffer match bindings plus the `vector_enum_fields` run
fixture, following D339 owned
x86-64 nested lists over valid enum-shaped leaves including affine/copy user
enums, nested affine options, and option/result list payloads plus the
`nested_enum_list_leaves` run fixture, following D338 owned x86-64 nested lists over copy and affine struct
leaves including nested `Option[Struct]`/`Result[Struct, Struct]` leaves with
recursive deep clone/drop, inner-list index assignment, and struct/enum/
option/tuple compositions plus the `nested_struct_lists` run fixture,
following D337 owned x86-64 enum payload fields holding copy and
affine struct values with inline layout, clone/drop, match bindings, and
`Option`/`Result` compositions plus the `enum_struct_fields` run fixture,
following D336 owned x86-64 lists of affine struct elements with
deep clone/drop, index assignment, and struct/tuple/enum/option compositions,
plus the `affine_struct_lists` run fixture, and D335 owned x86-64 tuple
elements holding affine struct values with recursive layout/clone/drop,
destructuring, and nested tuple-field assignment, plus the
`struct_tuple_elements` run fixture, and D334 owned x86-64 tuple elements
holding lists, enum-shaped values
including affine options/results, and vectors with recursive clone/drop,
destructuring, and nested tuple-field assignment, plus the
`tuple_container_elements` run fixture, and D333 owned x86-64
struct fields holding tuple values with inline tuple layout, recursive
clone/drop, and tuple field assignment, plus the `struct_tuple_fields` run
fixture, and D332 owned
x86-64 struct fields holding scalar and affine enum-shaped values with inline
qword layout, deep clone/drop, field assignment, and parameter/return support,
plus the `struct_enum_fields` run fixture, and D331 owned x86-64 hidden-sret
returns for internal
enum values wider than four qwords, lifting D330's wide-return rejection and
limiting such functions to five GP parameters, and D330
owned x86-64 internal nested affine enum payload fields such as
`Option[Option[Str]]`, `Option[Box]`, and
`Result[Option[Str], Option[Str]]` with recursive layout, nested move/flag
handling, deep clone, recursive drop, and match bindings, plus the
`nested_affine_enum_fields` run fixture, and D329 owned x86-64 C-ABI
`Bool` payload non-zero-to-true normalization parity matching LLVM for
scalar/nested `Option`/`Result` values and list rows, and D328 direct C-ABI
nested scalar option list rows
`List[Option[Option[Int]]]`/`List[Option[Option[Bool]]]` and nested
compositions on LLVM, owned x86-64, and wasm32 with 24-byte
`%T.COptionOption` rows and in-place normalization, and D327 direct
C-ABI nested scalar options `Option[Option[Int]]`/`Option[Option[Bool]]` on
LLVM, owned x86-64, and wasm32 with 24-byte
`%T.COptionOption { i64, %T.COption }` values and normalized tags, and D326
C-ABI `Option[List[...]]` list elements
such as `List[Option[List[Int]]]`, `List[Option[List[Str]]]`, nested
`List[List[Option[List[Int]]]]`, and `Option[List[Option[List[Int]]]]` on
LLVM and owned x86-64, and D325 C-ABI nested list element chains
ending in affine `Option[Str]`/`Result[Str, Str]` leaves such as
`List[List[Option[Str]]]`, `List[List[Result[Str, Str]]]`, and
`Option[List[List[Option[Str]]]]` on LLVM and owned x86-64, and D324 C-ABI
`Option[List[...]]` composition over affine enum list elements
`Option[List[Option[Str]]]`/`Option[List[Result[Str, Str]]]` on LLVM and
owned x86-64, reusing D323 rows and ownership transfer/cloning, and D323
C-ABI lists of affine enum
elements with 24-byte `%T.COptionStr`/`%T.CResultStr` rows and 32-byte owned
internal enum rows, D322 affine match-scrutinee
and borrow-view loop drop flags on LLVM and owned x86-64, D321 C-ABI lists of
scalar-payload `Option`/`Result` elements on LLVM and owned x86-64 with
normalized 16-byte rows, including recursive `List[List[Option[...]]]` and
`Option[List[Option[...]]]`, D320 owned x86-64 internal affine enum
list elements with per-element variant-aware deep clone/drop, indexed clone,
and index place assignment, D319 owned x86-64 internal list elements
of Copy enum-shaped types with inline qword rows and enum-derived strides,
D318 owned x86-64 native Rust ABI `export "Rust"` wrappers and
generated `--rust-crate` archives over the pinned `Int`/`Bool`/borrowed-`Str`
profile, D317 owned x86-64 C-ABI nested-list export wrappers and `extern "C"`
calls for scalar nested lists and `Option[List[List[...]]]` with recursive
depth-aware conversions,
D316 owned x86-64 internal nested scalar-list elements `List[List[...]]` with
recursive deep clone/drop, chained indexing, nested literals, list-valued
place/field assignment, and internal `Option[List[List[...]]]` payloads,
D315 owned x86-64 internal `Option[List[...]]` enum payloads and C-ABI
`Option[List[Int]]`/`Option[List[Bool]]`/`Option[List[Str]]` export wrappers
and `extern "C"` calls, D314 owned x86-64 C-ABI affine `Option[Str]`/
`Result[Str, Str]` export wrappers and `extern "C"` calls, D313 owned x86-64
C-ABI `List[Str]` export wrappers and extern calls, D312 owned x86-64
`extern "C"` calls for scalar `List[Int]`/`List[Bool]` and scalar-payload
`Option`/`Result`, D311 owned x86-64 C-ABI export wrappers for the same
scalar list/`Option`/`Result` shapes, D310 owned native `--link` builds and
scoped extern `C`/`Rust` calls, D309 owned `--library` archives, and D308
deterministic seeded three-way differential fuzzing; LLVM remains default).
The next candidate slice is broader C ABI coverage (aggregate structs/
vectors/tuples or standalone affine user-enum values), or S5 optimizer
activation with measured benchmark thresholds; each requires a recorded
decision.
D259–D261
recorded the owned-backend, vectorization-planning, and GPU-gate design
decisions; D262/D266/D268 added and extended the S2 machine-IR prototype;
D263–D265 added the standalone V1 legality-analysis and V2 plan-recipe
prototypes; D267 added deterministic `octo-dev legality`/`plans` inspection;
D269 added CFG-derived natural loop regions; D270 attached proof-lite clause
evidence; D271 completed the V1 prototype scope; D272 enriched V2 cost
inputs and measured alternatives; D273 recorded the transactional
apply/revert design; D274 closed the S2 prototype scope; D275 added the S4
export/ABI signature attribute model to `machine_ir`; D276 recorded the
hybrid composition policy and added `octo-dev differential`; D277 added the
standalone `x86_64` scalar lowering, `octo-dev x86-64`, and clang-19
assemble/link execution with differential parity and measured baselines (see
`docs/benchmarks.md`), and D278 added `ForRange`, local compound assignment,
scalar drops, runtime `Check` traps, and string-literal printing; D279 records
the V3 predication/EVL deferral; D280 added the standalone S5 transaction
prototype (`optimizer.rs`); D281 extended the machine-IR export/ABI model with
Option/Result shapes; D282 added Option/Result literal and exhaustive-match
verification; D283 wired `OCTO_BACKEND=owned` into native `build`/`run` with
a backend-tagged executable cache and explicit no-fallback rejection
(library/wasm/Rust-crate/link/non-default profiles initially remained
rejected under `owned`; D309 enables library archives, and LLVM stays the
default); D284 extended the owned emitter with
`Str` ownership values, string operations, and internal value calls plus the
`parameter-mode` guard; D285 added Copy structs with 1–3 `Int`/`Bool` fields
and `ref`/`mut ref` scalar/struct parameters and field reads/writes/compound
assignment; D286 treats scalar `.clone()` on locals/fields as Copy reads;
D287 adds affine single-`Str`-field structs with owned layout/transfer/drop
and Str field reads; D288 adds fixed-width `Vector` values, lane
places/operations, `print`/`len`, and vector-return calls via hidden sret;
D289 adds unit-variant enums, scalar tag values, exhaustive unit `match`,
and scalar enum `.clone()`; D290 adds Copy payload enums with scalar
`Int`/`Bool` fields, match bindings, multi-qword value transfer, ref
reassignment, and affine `Str`-field compound assignment; D291 adds affine
`Str`-field `.clone()` and assignment; D292 adds structural tuples,
nested tuple field places, recursive `Str`-element clone/drop, destructuring,
and tuple pattern/guard matches; D293 adds affine `Str`-payload enums with
recursive enum clone/drop and `Str` match bindings; D294 adds owned
`List[Int]` literals/locals, `len`, `ForList`, `parallel_map`/context calls,
and owned drops; D295 adds `List[Int]` indexed reads and index place
assignment with unsigned bounds checks and traps; D296 adds owned
`List[Int]` value parameters/call-argument transfer and scalar `.clone()` on
indexed elements; D297 adds variable-size struct frame-tail storage,
`List[Int]` struct fields, and field-rooted list index reads; D298 adds
built-in `Option`/`Result` enum lowering and scalar `List[Bool]`; D299 adds
`ref`/`mut ref Str` parameters; D300 adds `ref`/`mut ref List[Int]`
parameters and `Swap` places; D301 adds nested struct fields with recursive
layout, composite Copy/affine literal fields, nested field
assignment/compound assignment, and recursive drops; D302 adds `List[Str]`
literals/reads/writes/compound assignment/recursive drops and compound index
place assignment; D303 adds `List[Int]`/`List[Str]` returns via hidden sret
and nested non-affine enum payload fields such as `Option[Option[Int]]`;
D304 adds frame-tail enum storage with tuple payload fields and tuple
enum-pattern destructuring; D305 adds non-affine struct list elements,
hidden-sret wide struct returns, and recursive affine struct clones; D306
adds wide struct scratch storage, by-reference `Str`/aggregate call
arguments, struct place assignment, and list/nested struct clones; D307 adds
vector aggregate fields/list elements, lane place chains, lane
swap/compound/clone, and elementwise vector compound assignment; D308 adds
deterministic seeded three-way differential fuzzing (`octo-dev
differential-fuzz`); D309 adds owned x86-64 native `--library` archives with
global `export "C"` wrappers for `Int`/`Bool`/`Str` signatures, borrowed
`Str` parameters, caller-owned/cloned `Str` returns, local octo internals, no
`main` wrapper, explicit `export-abi`/`export-signature` rejection, and
backend-tagged `lib-<digest>` archive caching; D310 adds owned x86-64 native
`--link` builds and `extern "C"`/`extern "Rust"` calls for `Int`/`Bool` and
borrowed `Str` parameters with `None`/`Int`/`Bool` returns (plus owned C
`Str` returns), canonicalized link paths, shared-library rpaths, and
runtime-ABI-only dynamic exports, rejecting unsupported declarations with
`extern-abi`/`extern-signature`; D311 expands owned `export "C"` wrappers to
scalar `List[Int]`/`List[Bool]` and scalar-payload `Option`/`Result`
parameters/returns with `List[Bool]` C-byte/owned-qword conversion and
ownership transfer, scalar tag/payload normalization, and explicit
`export-signature` rejection for remaining unsupported shapes; D312 adds
owned x86-64 `extern "C"` calls for scalar `List[Int]`/`List[Bool]` and
scalar-payload `Option`/`Result` parameters/returns with staged argument
preparation, `List[Bool]` C-byte/owned-qword conversion and ownership
transfer, scalar tag/payload normalization, and explicit `extern-signature`
rejection for remaining unsupported shapes; D313 adds owned x86-64 C-ABI
`List[Str]` export wrappers and `extern "C"` calls in parameter and return
positions with CStr-array/owned-element conversion, owned-buffer transfer,
borrowed-literal cloning, and explicit `export-signature`/
`extern-signature` rejection for remaining unsupported shapes; D314 adds
owned x86-64 C-ABI affine `Option[Str]`/`Result[Str, Str]` export wrappers
and `extern "C"` calls using SysV stack-passed 24-byte aggregates and hidden
`sret` returns with five-GP limits, normalized tags, and owned/borrowed
string transfer or cloning; D315 adds owned internal `Option[List[...]]`
enum payloads with recursive drop/deep clone and owned C-ABI
`Option[List[Int]]`/`Option[List[Bool]]`/`Option[List[Str]]` export wrappers
and `extern "C"` calls with C/owned list payload conversion; D316 adds owned
internal nested scalar-list elements `List[List[...]]` with recursive deep
clone/drop, chained indexing, nested literals, and list-valued place/field
assignment; D317 adds owned C-ABI nested-list export wrappers and
`extern "C"` calls for scalar nested lists and `Option[List[List[...]]]`
with recursive depth-aware conversions; D318 adds owned native Rust ABI
`export "Rust"` wrappers and generated `--rust-crate` archives over the
pinned `Int`/`Bool`/borrowed-`Str` profile; D319 adds owned internal list
elements of Copy enum-shaped types (`Option`/`Result`/user enums with inline
qword rows and enum-derived strides); D320 adds owned internal affine enum
list elements with per-element variant-aware deep clone/drop, indexed clone,
and index place assignment; D321 adds C-ABI lists of scalar-payload
`Option`/`Result` elements on LLVM and owned x86-64 with normalized 16-byte
rows and recursive nested/option-list composition; D323 adds C-ABI lists of
immediate affine `Option[Str]`/`Result[Str, Str]` elements on both backends
with 24-byte C rows, 32-byte owned internal enum rows, and ownership
transfer/cloning; D324 adds C-ABI `Option[List[...]]` composition over those
affine enum list elements; D325 extends recursive nested lists to affine
`Option[Str]`/`Result[Str, Str]` leaves on both backends; D326 adds
`Option[List[...]]` list elements with 24-byte `%T.COptionList` rows and
recursive nested payload conversion; D327 adds direct C-ABI nested scalar
options `Option[Option[Int]]`/`Option[Option[Bool]]` on LLVM, owned x86-64,
and wasm32 with 24-byte `%T.COptionOption` values; D328 adds direct C-ABI
nested scalar option list rows on all three targets with 24-byte
`%T.COptionOption` list rows and in-place normalization; D363 extends direct
nested scalar options to depth three
(`Option[Option[Option[Int]]]`/`Option[Option[Option[Bool]]]`) on all three
targets with 32-byte `%T.COptionOptionOption` values and list rows
(flattened four-`i64` wasm arguments and in-place normalization); D364 extends
that to depth four (`Option[Option[Option[Option[Int]]]]`/
`Option[Option[Option[Option[Bool]]]]`) on all three targets with 40-byte
`%T.COptionOptionOptionOption` values and list rows (five flattened wasm
arguments, hidden-sret wide returns on owned); D365 removes the fixed
depth-four cap, accepting depths `2..=31` with dynamically named LLVM types,
`depth+1` flattened wasm arguments, and dynamically sized owned wrapper
frames/staging/hidden-sret buffers/row strides; D366 adds standalone
`Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` C-ABI values
and list rows as 32-byte `%T.COptionMixedResult` aggregates with outer-tag
normalization, zeroed `None` payloads, and tag-branching string
transfer/cloning on all three targets; D367 adds standalone
`Option[Result[Str, Str]]` C-ABI values and list rows as 32-byte
`%T.COptionStrResult` aggregates with outer-tag normalization, zeroed `None`
payloads, and tag-branching string transfer/cloning on all three targets;
D368 adds standalone `Option[Option[Str]]` C-ABI values and list rows as
32-byte `%T.COptionOptionStr` aggregates with outer-tag normalization, zeroed
`None` inner payloads, and tag-branching string transfer/cloning on all three
targets; D369 adds standalone `Option[Option[Option[Str]]]` C-ABI values and
list rows as 40-byte `%T.COptionOptionOptionStr` aggregates with outer/mid-tag
normalization, zeroed inner `None` payloads, and recursive string
transfer/cloning on all three targets; D370 adds standalone
`Option[Option[Option[Option[Str]]]]` C-ABI values and list rows as 48-byte
`%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag
normalization, zeroed deeper `None` payloads, and recursive string
transfer/cloning on all three targets; D371 generalizes direct nested affine
`Str` options and their list rows to depths `2..=31` with dynamically emitted
`%T.COption...Str` chains, `8*(depth+2)`-byte C values/rows,
`8*(depth+3)`-byte owned internal rows, and depth-generic recursive
conversion on all three targets; D372 adds standalone
`Result[Option[Str], Option[Str]]` values and list rows as 32-byte
`%T.CResultOptionStr` aggregates with independent result/option tag
normalization, zeroed option `None` payloads, and string transfer/cloning on
all three targets; D373 adds asymmetric `Result[Option[Str], Str]` and
`Result[Str, Option[Str]]` values and list rows reusing that 32-byte
aggregate and canonicalizing plain `Str` option tags; D374 adds
`Option[Result[Option[Str], Option[Str]]]`,
`Option[Result[Option[Str], Str]]`, and
`Option[Result[Str, Option[Str]]]` values and list rows as 40-byte
`%T.COptionOptionStrResult` aggregates and 48-byte internal rows; D329 aligns owned
x86-64 `Bool` payload normalization with LLVM non-zero-to-true semantics for
scalar/nested `Option`/`Result` values and list rows; D330 adds owned x86-64
internal nested affine enum payload fields with recursive layout/clone/drop;
D331 adds owned hidden-sret returns for internal enums wider than four qwords;
D332 adds owned struct fields holding scalar and affine enum-shaped values;
D333 adds owned struct fields holding tuple values with layout, clone, drop,
and field assignment; D334 adds owned tuple elements holding lists,
enum-shaped values, and vectors with clone/drop, destructuring, and nested
tuple-field assignment; D335 adds owned tuple elements holding affine struct
values with recursive layout/clone/drop, destructuring, and nested tuple-field
assignment; D336 adds owned lists of affine struct elements with deep
clone/drop, index assignment, and struct/tuple/enum/option compositions;
D337 adds owned enum payload fields holding copy and affine struct values with
inline layout, clone/drop, match bindings, and `Option`/`Result`
compositions; D338 adds owned nested lists over copy and affine struct leaves
with recursive deep clone/drop, inner-list index assignment, and
struct/enum/option/tuple compositions; D339 adds owned nested lists over valid
enum-shaped leaves including nested affine options and option/result list
payloads; D340 adds owned enum payload fields holding fixed-width vectors;
D341 adds owned lists of structural tuple elements including affine/nested
tuples; D342 adds owned nested lists over fixed-width vector leaves with
vector `.clone()`; D343 adds C-ABI lists of scalar-payload user-enum elements
on LLVM and owned x86-64 with 16-byte `%T.CEnum` rows, nested and
`Option[List[...]]` compositions, `Bool` payload normalization, and
out-of-range tag normalization; D344 adds standalone C-ABI parameters and
returns of scalar-payload user enums on both backends with the same 16-byte
row and normalization; D345 extends the freestanding wasm32 C-export fixture
and Node host to exercise scalar-payload user-enum list rows and standalone
values through the shared LLVM path; D346 adds C-ABI lists of affine-payload
user-enum elements on LLVM and owned x86-64 with 24-byte `%T.CEnumAffine`
rows, string ownership transfer/cloning, `Bool` payload normalization, and
out-of-range tag normalization; D347 extends the same 24-byte row to
standalone affine-payload user-enum parameters and returns on both backends
with SysV `byval`/hidden-`sret` native passing and wasm aggregate lowering;
D348 extends the freestanding wasm32 C-export fixture and Node host to
exercise affine-payload user-enum standalone values and list rows, fixes the
wasm wrapper parameter declaration, and adds freestanding wasm memory-libcall
symbols for optimized builds; D349 adds standalone two-element scalar
structural tuple C ABI values `(Int|Bool, Int|Bool)` on LLVM and owned
x86-64 with 16-byte `%T.CTuple2` rows, direct two-register SysV passing,
wasm flattened aggregate calls, `Bool` normalization, and backend/wasm
differential fixtures; D350 adds those scalar tuples as C-ABI list elements
(`List[T]`, nested lists, `Option[List[...]]`) on LLVM, owned x86-64, and
wasm with 16-byte normalized `%T.CTuple2` rows and backend/wasm fixtures;
D351 adds standalone tuple-backed `Option`/`Result` C-ABI values with
24-byte `%T.COptionTuple`/`%T.CResultTuple` aggregates, tag/`Bool`
normalization, zeroed inactive payloads, and backend/wasm fixtures; D352
adds those tuple-backed `Option`/`Result` values as C-ABI list rows
(`List[Option[...]]`, `List[Result[...]]`, nested lists, and
`Option[List[...]]` compositions) with 24-byte normalized rows on LLVM,
owned x86-64, and wasm; D353 adds standalone one- or two-field scalar user
structs as 16-byte `%T.CStruct_<Name>` C-ABI values with `Bool` normalization,
zeroed absent fields, and backend/wasm fixtures; D354 adds those scalar
structs as C-ABI list rows (`List[S]`, nested lists, and `Option[List[S]]`
compositions) with fixed 16-byte C rows, stride-aware internal conversion,
`Bool` normalization, zeroed absent second words, and backend/wasm fixtures;
D355 adds standalone `Option[S]`/`Result[S1, S2]` C-ABI values over those
scalar structs as 24-byte `%T.COptionStruct`/`%T.CResultStruct` aggregates
with tag/word normalization, zeroed inactive payloads, and backend/wasm
fixtures; D356 adds those struct-payload `Option`/`Result` values as C-ABI
list rows (`List[Option[S]]`/`List[Result[S1, S2]]`, nested lists, and
`Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
internal enum rows, tag/word normalization, zeroed inactive/absent words, and
backend/wasm fixtures; D357 adds standalone `Option[E]`/`Result[E1, E2]`
C-ABI values over scalar-payload user enums as 24-byte
`%T.COptionEnum`/`%T.CResultEnum` aggregates with outer/inner tag and `Bool`
normalization, zeroed inactive `None` payloads, and backend/wasm fixtures;
D358 adds those enum-payload `Option`/`Result` values as C-ABI list rows
(`List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
`Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
internal enum rows, outer/inner tag and `Bool` normalization, zeroed inactive
`None` inner words, and backend/wasm fixtures; D359 adds standalone mixed
scalar/`Str` `Result` C-ABI values
(`Result[Int|Bool, Str]`/`Result[Str, Int|Bool]`) as 24-byte
`%T.CResultMixed` aggregates with normalized tags, zeroed inactive scalar
words, tag-branching string transfer/cloning, and backend/wasm fixtures; D360
adds those mixed scalar/`Str` `Result` values as C-ABI list rows
(`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`, nested lists,
and `Option[List[...]]` compositions) with fixed 24-byte `%T.CResultMixed`
rows, stride-aware internal enum rows, tag and `Bool` normalization, zeroed
inactive scalar words, tag-branching string transfer/cloning, and backend/wasm
fixtures; D361 generalizes standalone enum-shaped `Option`/`Result` values to
built-in scalar `Option`/`Result` payloads (`Option[Result[...]]`,
`Result[Option[...], ...]`, `Result[Result[...], ...]`) with the same 24-byte
`%T.COptionEnum`/`%T.CResultEnum` aggregates and inner normalization, D362
adds those built-in-payload `Option`/`Result` values as C-ABI list rows
(`List[Option[Result[...]]]`, `List[Result[Option[...], ...]]`,
combinations with user-enum payloads, nested lists, and `Option[List[...]]`
compositions) with fixed 24-byte C rows, stride-aware internal enum rows,
outer/inner tag and `Bool` normalization, zeroed inactive `None` inner words,
and backend/wasm fixtures, D363 extends direct nested scalar options and rows
to depth three with 32-byte `%T.COptionOptionOption` values on LLVM, owned
x86-64, and wasm32, D364 extends them to depth four with 40-byte
`%T.COptionOptionOptionOption` values and hidden-sret wide returns, and D365
generalizes direct nested scalar options to depths `2..=31` with dynamically
named types and owned frame/staging sizing, and D366 adds standalone
`Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values and
their C-ABI list rows with 32-byte `%T.COptionMixedResult` aggregates, D367
adds standalone `Option[Result[Str, Str]]` values and their C-ABI list rows
with 32-byte `%T.COptionStrResult` aggregates, D368 adds standalone
`Option[Option[Str]]` values and their C-ABI list rows with 32-byte
`%T.COptionOptionStr` aggregates, D369 adds standalone
`Option[Option[Option[Str]]]` values and their C-ABI list rows with 40-byte
`%T.COptionOptionOptionStr` aggregates, D370 adds standalone
`Option[Option[Option[Option[Str]]]]` values and their C-ABI list rows with
48-byte `%T.COptionOptionOptionOptionStr` aggregates, D371 generalizes
direct nested affine `Str` option values and their C-ABI list rows to depths
`2..=31` with dynamically emitted `%T.COption...Str` chains and
`8*(depth+2)`-byte rows, D372 adds standalone
`Result[Option[Str], Option[Str]]` values and their C-ABI list rows with
32-byte `%T.CResultOptionStr` aggregates, D373 adds asymmetric
`Result[Option[Str], Str]` and `Result[Str, Option[Str]]` values and list
rows reusing that aggregate, and D374 adds
`Option[Result[Option[Str], Option[Str]]]`,
`Option[Result[Option[Str], Str]]`, and
`Option[Result[Str, Option[Str]]]` values and list rows with 40-byte
`%T.COptionOptionStrResult` aggregates. Every `tests/run`
fixture declares an audited `backends` file: 80 declare `owned` parity
(including the 56 previously unmarked fixtures verified by a three-way
differential sweep) and `owned_unsupported_export` declares
`owned-unsupported` with its pinned Rust ABI export rationale; the owned
backend rejects any other construct with stable diagnostics; next work
is further gated S3/S4 coverage (remaining export/ABI and extern signature
parity such as aggregate structs/enums/vectors/tuples, standalone affine
user-enum values, and wasm paths under `owned`), S5 optimizer
work, or a
V3 representation decision, each requiring its own recorded decision, tests,
differential evidence/measurements, canonical-doc updates, and the full gate. Keep deferred lists and per-decision rationale in `docs/plan.md` and
`docs/decisions.md`; do not expand this handover into a milestone archive.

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
