# Research notes from the prior exploration

These notes summarize what the previous session learned from inspecting three
projects. They are background for the design, not requirements to copy code.
Re-check exact details in the original repositories if a decision depends on
them.

## Blood (`/mnt/kingston/projects/tools/blood`)

- Self-hosting systems language with its own LLVM IR text emitter (roughly 200
  files including tests), BIR/query/store pipeline, package manifest model, and
  a custom runtime.
- Development loop strengths observed in docs/source: single-binary workflow,
  warm store, filtered tests (`blood test -k`), a `--trace` interpreter with
  recent events and locals, replay/fuzz modes, `--symbols` with source lines
  and locals, sanitizer flags, `blood profile`, `blood bench`, dylib hot
  reload, and seed/replay support.
- It emits LLVM IR as text and invokes Clang rather than binding LLVM through
  Rust. That keeps IR inspectable and version-flexible; its WASM path clamps
  full LTO to thin and uses `--lto-O3`.
- Published Wasm size comparison against Rust (measured 2026-12-22 with Blood
  0.0.18 / Rust 1.100.1, six workloads): Blood was ~25–27% smaller gzip in the
  headline, but the numbers apply only to that benchmark module; speed numbers
  were deliberately withheld pending re-measurement. Caveats include an
  asymmetric regex workload excluded from wins, equal-SIMD blake3, and
  differing stdlib/crate dependencies. Do not generalize the size result.
- Its style/engineering rules emphasized: one canonical thing, removing dead
  paths instead of compatibility layers, measuring first, never overselling
  boundaries, documenting changes in the same commit, and verifying
  compiler/emitter changes against real Clang/WASM linkers.
- Local exploration notes live in Blood's git-ignored `scratch/`, including
  `project-exploration.md`, `rust-comparison-survey.md`, and
  `install-clang.sh`.

Lesson for this project: keep one canonical pipeline and invest early in
inspectable stages, runtime diagnostics, and deterministic tests. Borrow the
ergonomics, not Blood's full architecture or self-hosting burden.

### What Blood advertises beyond Rust (surveyed 2026-12-25)

Re-read Blood's `README.md` and guides (`docs/guide/testing.md`,
`effects.md`, `perf.md`, `ownership.md`) to separate capabilities Rust also
has from things Blood calls out as differentiators:

- **Fast incremental feedback:** a query/store pipeline with warm checks/tests
  and an object cache; `BLOOD_OBJ_CACHE=0` is the documented escape hatch.
  `blood test -k <text>` filters tests, `--list` enumerates them, and
  `--tag`/`--seeds`/`--replay` support focused/rerun workflows. `blood guide`
  offers an in-tool tour.
- **Capability-injected testing:** `needs`/`provide` declarations inject test
  capabilities instead of ambient test setup.
- **Property testing with shrinking/replay** and **model checking** are
  first-class CLI workflows, not external crates.
- **Performance tooling:** `blood profile` (save/compare) and `blood bench`
  are built in.
- **Small wasm output:** a published six-workload gzip comparison claimed
  ~25–27% smaller wasm than Rust 1.100.1 (narrow scope; speed numbers were
  withheld; do not generalize).

Adopted or planned for octo, in small auditable slices (each with tests and
a decision record):

1. **Warm native executable cache** (D030, implemented): `build`/`run` reuse
   cached executables keyed by IR, Clang identity, runtime identity, and
   flags; `OCTO_CACHE=0` disables; measured warm build/run ~18 ms vs ~81 ms
   cold on `examples/fib.octo`; baseline harness in
   `crates/cli/tests/baseline.rs` and `docs/benchmarks.md`.
2. **Filtered tests / listing** (D031, implemented): `octo test -k <text>`
   (case-sensitive substring) and `octo test --list` over the existing
   deterministic `test "name":` blocks, with an explicit no-match exit 2 and
   no language/parser change.
3. **Deferred until the language has the prerequisites:** property testing
   with shrinking, model checking, capability injection, profiler/benchmark
   subcommands, and a guided tour. Octo's interpreter already provides
   `--trace` and differential oracle tests; that remains the diagnostics
   counterpart to Blood's `--trace`.

Not adopted: Blood's effects system and self-hosting architecture are outside
octo's design; octo keeps its own small, explicit surface.

## Rattle (`/home/mmacedoeu/_w/ai/tools/rattle`)

- Anthropic research preview of a Rust-like dependently typed language with
  contracts/proofs checked in AnTT, a large Rust-implemented cubical type
  theory proof assistant (~2,057 Rust files, ~1.28M lines including a
  translated Mathlib with 230k+ theorems).
- Scale and build cost are far beyond a small prototype: four to six hour
  bootstrap, Bazel 9.3.1, pinned Rust nightly, ~32 GiB RAM requirement, and an
  x86-64/Linux Lean model for the verified backend. This host lacks Bazel and
  the pinned nightly and has slightly less RAM than Rattle asks for.
- Valuable ideas: proofs/contracts are integrated into the language and
  compiler rather than bolted on; the backend is verified in stages; there is
  an explicit trust boundary about what is proved; a Rust-dialect mode allows
  safety verdicts on ordinary Rust; dev modes (`--only`, incremental/watch)
  aim at fast iteration.
- Runtime diagnostics are sparse compared with Blood: compile-time failures
  abort with `SIGILL` and no unwinding/destructors, stack overflow is
  `SIGTRAP`, and stack traces are function-name-only without line tables at
  O0. Debug-speed goals in its README are goals, not measured claims.
- Limits: x86-64 Linux only; no `static mut`, unions, `repr(packed)`, FFI
  coverage gaps; trusted front end with known miscompiles; heavy proof
  assistant is inseparable from the full experience.

Lesson for this project: keep contracts/obligations as a first-class pipeline
stage and report proof verdicts honestly, but do not attempt a proof
assistant, dependent types, a verified backend, or a Bazel bootstrap.

## Ahsare (`/mnt/kingston/projects/tools/ahsare`)

- Python-compatible scripting language and agent toolchain written in Rust:
  version 0.4.0-alpha.13, nine crates, roughly 175k lines of Rust, over a
  thousand tests, and ~107 `.ahs` files. Apache-2.0.
- Surface and static features: Python-style spelling with indentation,
  contracts/`prove` using an in-house bounded decision procedure for 64-bit
  `Int`/`Bool`/`List[Int]`, static units (`Meter`, `Second`), `secret(T)`
  taint, capabilities (`uses FS`), and `verify` JSON verdicts.
- Multiple execution paths exist: tree-walk interpreter, instruction VM with a
  Cranelift machine-code tier, whole-program Cranelift JIT, C99 `-O3 -g` AOT
  via Clang (partial coverage), and a browser WASM interpreter/checker.
  `.py` files keep Python semantics/shared objects while `.ahs` files use
  value semantics and truncating division. This split is a major source of
  complexity and semantic edges.
- Agent tooling: `look` summaries, `plan`/`apply`/`undo`/`do`/`guard`,
  history/resume/why, bounded MCP server. Its own reported experiments include
  negative results: model-written Ahsare programs were roughly 1.05× Python
  tokens, one six-job agent run cost 78% more and had a wrong job, and a
  48-session pilot showed +3% tokens with a short reference / +21% with a full
  guide while all arms were 48/48 correct. Hand-written token benchmarks
  looked much better (0.69× Python) than model-written ones. This honesty is a
  model for documentation.
- `docs/DESIGN_V15.md` credits Rattle as inspiration for proof lines (ideas
  only, no code).
- Documentation inconsistencies noted: `SECURITY.md` still names a 0.3.x
  support line; headline claims should always be read alongside the measured
  results and limitations.

Lesson for this project: adopt the Python-ish surface, contracts, units-like
static checks later if cheap, and honest diagnostics/measurement. Reject
Python compatibility and multiple execution backends early.

## Rust sibling (`/mnt/kingston/projects/tools/rust`)

- Read-only survey of the Rust compiler monorepo (compiler + standard library
  + rustc-dev-guide), not a dependency and not an edit target. Its `AGENTS.md`
  imposes strict LLM-use gates (external-repo routing, prohibited text, named
  reviewer, soundness-sensitive implementation restrictions), so only
  architecture/ABI facts were taken as inspiration.
- `compiler/rustc_abi` documents that ABI is layout + calling convention:
  `#[repr(C)]` and `extern "C"` are stable boundaries, while `#[repr(Rust)]`
  layout and `extern "Rust"` calling convention are not stable ABI promises.
  This directly motivated D016: cross the boundary only with `extern "C"` and
  `#[repr(C)]`/primitive types.
- `library/std/src/ffi` (`CString`/`CStr`/`OsString`) shows the standard
  library's explicit split between owned and borrowed C string views and the
  caveats around interior NULs and ownership. This informed D017's separate
  borrowed `Str` parameter and owned `Str` return rules rather than pretending
  octo `Str` and Rust `String` are the same object.
- `compiler/rustc_public` shows a public-query API aim (crates.io/semver,
  `run!`, session-bound queries, unstable/unpublished shape) and is not used
  here; octo has no need to couple to compiler internals for C-ABI interop.
- Lesson for this project: an "almost seamless" Rust ecosystem path is not a
  second ABI or generated Rust-runtime clone. It is a thin stable C-ABI
  wrapper, a small ABI shim (`OctoStr` + `octo_alloc` for owned returns), a
  prebuilt artifact linked with `--link`, and explicit honest boundaries
  (interpreter cannot execute externs; std staticlibs collide with the no_std
  runtime; reverse exports/Cargo automation deferred at D020 and reverse
  exports later implemented in D021–D024).
- Symbol-clash investigation for Rust -> octo (D022): a Rust `std` host
  already defines panic/unwind symbols (`rust_begin_unwind` and
  `rust_eh_personality`), while the full octo runtime defines its own panic
  handler and a `rust_eh_personality` shim. Linking the full runtime into a
  Rust `std` host therefore collides. A `#![no_std]` runtime object built
  without the panic handler and shim exposes only the `octo_*` C ABI
  (measured with `nm -g --defined-only`), so the host's own Rust runtime stays
  authoritative. The remaining clashes are octo-internal symbols across
  multiple libraries and duplicate runtime copies, solved by emitting library
  IR with `internal` octo functions/helpers and no `@main`, archiving only
  the octo object, and having the Rust host link library archives plus one
  host-compatible runtime archive. This mirrors Rust's own boundary rule:
  only explicit `extern "C"` symbols are stable cross-language entry points;
  everything else is private to the unit. No Rust compiler source was copied.

## Native Rust ABI investigation (D026–D028)

- Inspected rustc 1.96.0 LLVM IR for `#[unsafe(no_mangle)] pub fn` functions
  (default Rust ABI) on x86-64 Linux: `i64` maps to `i64`, `bool` to
  `zeroext i1`, borrowed `&str` to two arguments `(ptr, i64)`, and symbols are
  unmangled. `unsafe extern "Rust" { #[link_name = "..."] fn ...; }` in a Rust
  caller compiles and links against a Rust `cdylib` exporting those symbols.
- Measured `#[repr(Rust)]` aggregates and `String` to judge scope: a 16-byte
  struct was passed as two `i64`s, another 16-byte struct was passed by `ptr
  align 8`, 16-byte returns used `ptr sret([16 x i8]) align 8`, `String` is
  24 bytes, and `Option<i64>`/`Result<i64,i64>` are 16 bytes. Because these
  conventions and the `String` allocator are compiler-version-specific, the
  prototype native profile is pinned to Rust 1.96.0 x86-64 Linux and supports
  only `Int`, `Bool`, and borrowed `Str` parameters with `Int`/`Bool`/`None`
  returns. Owned `Str` returns remain on the stable C ABI.
- The generated native crate uses `unsafe extern "Rust"` with `#[link_name]`
  and public wrappers over the octo archive, so Rust consumers depend on it
  as a normal Cargo path package without `extern "C"` or `#[repr(C)]` glue.
  This is idea-level integration only; no Rust compiler source or std code was
  copied.

## WASM exporter investigation (D029)

- **Blood (`compiler/llvm`, `compiler/llvm/unit/export.blood`,
  `compiler/codegen/export.blood`, `compiler/llvm/runtime/wasm.blood`):**
  Blood supports freestanding `wasm32-unknown-unknown` and `wasm32-wasip1`
  through its textual LLVM IR (no separate wasm backend). Export wrappers stay
  on the ordinary C ABI (`ccc`) and, on wasm targets, add
  `"wasm-export-name"="<name>"` to the wrapper plus an `@llvm.used` anchor;
  internal runtime hooks get `"wasm-export-name"` too when exported
  (`blood_alloc`, `blood_free`, `__blood_last_trap_ptr`). Raw exports of
  struct/slice types imply host-buffer allocation demands, which is why
  allocator exports are kept in the module. Freestanding wasm traps use
  `@llvm.trap`/`unreachable` with a trap record and no stdio; the freestanding
  runtime supplies a bump/coalescing allocator over `@__heap_base` and
  `@llvm.wasm.memory.size/grow.i32`. Blood links with
  `wasm-ld --no-entry --gc-sections --stack-first -z stack-size=...` and
  `--export-memory`. Lesson borrowed: reuse the textual IR + C ABI, attach
  `wasm-export-name` + `@llvm.used`, export the allocator/free helpers, and
  make freestanding failure an explicit trap.
- **Rust (`compiler/rustc_codegen_llvm`, `tests/codegen-llvm/wasm-abi`,
  `tests/codegen-llvm/wasm_custom_section.rs`):** rustc emits LLVM IR for the
  wasm target and marks exported functions with LLVM attributes
  (`wasm-import-module`/`wasm-export-name`-style attributes are applied in
  `rustc_codegen_llvm::attributes`); a `wasm32-unknown-unknown` `cdylib`
  built from `#[unsafe(no_mangle)] pub extern "C" fn` exports those raw
  symbols with zero imports (measured on Rust 1.96.0: exports were
  `memory`, `__data_end`, `__heap_base`, and the two `no_mangle` functions;
  `i64` returns map to wasm `i64`/JS BigInt, `bool` to `i32`; instantiating
  with `{}` succeeded). The Rust wasm runtime still carries `std`, so the
  module was ~1.4 MB; octo's `#![no_std]` runtime object is much smaller.
  Lesson borrowed: scalar C ABI maps directly to wasm types with zero
  imports; i64/Bool/Str ABI choices should be measured rather than assumed.
- **Measured host facts (clang-19 19.1.7, LLVM 19, wasm-ld 19.1.7, Node
  22.22.3):**
  - `clang-19 --target=wasm32-unknown-unknown` emits the default datalayout
    `e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-n32:64-S128-ni:1:10:20` and
    triple `wasm32-unknown-unknown`; hand-written octo-like IR without a
    datalayout compiles/link fine and Clang supplies this layout. Blood's
    pinned LLVM 22/23 layout includes `i128:128`, so octo does not embed a
    wasm datalayout.
  - A function with `"wasm-export-name"="add"` is exported without extra
    `--export` flags when linked through `clang-19 ... -Wl,--no-entry
    -Wl,--export-memory`; `wasm-ld` is invoked by the clang driver.
  - `%T.CStr { ptr, i64 }` on wasm32: a parameter is lowered byval and
    flattened to `(ptr i32, i64 len)`; a return uses a caller-provided
    16-byte sret out buffer (pointer at offset 0, `i64` length at offset 8).
    JS must pass `i64` args as BigInt; `Bool` is an i32 number; a struct
    return is not a multi-value return in this lowering.
  - A `no_std` wasm runtime compiled with
    `rustc --target=wasm32-unknown-unknown -C panic=abort --emit=obj` links
    with zero imports using `extern "C" { static __heap_base: u8; }` and
    `core::arch::wasm32::{memory_grow, unreachable}`.
  - ABI mismatch trap: octo's IR declares `octo_str_concat(ptr, i64, ptr,
    i64)` / `octo_alloc(i64)`, but wasm32 Rust `usize` is 32-bit; a runtime
    exporting `usize` lengths made wasm-ld warn `function signature mismatch`.
    The wasm runtime therefore uses `i64` lengths at the C boundary and
    converts internally.
- **Design chosen for octo:** library-mode only (`--library --target
  wasm32-unknown-unknown`), zero imports, `export "C"` only, `wasm-export-name`
  + `@llvm.used`, exported memory and allocator/free/finish, freestanding
  `no_std` bump runtime with leak counting, `unreachable` traps, and no
  stdout (`octo_print*` traps). WASI, standalone wasm exe, host imports, and
  optimization tuning remain deferred.

## Meta-programming design surveys (for later review)

Inputs collected from other agents asked how to design a language with
meta-programming and token cost in mind. These are comparative research
inputs, not decisions; compare them against D106 (generics future goal and
current guardrails) and D107 (post-M4 direction and gated meta-programming
levels) before selecting any mechanism.

1. **Claude artifact — “Tern: a token-minimal metaprogramming language”**
   (`https://claude.ai/artifact/AuyGFf5W4aFznZHchiu7a6#8afd12d5-4386`),
   captured 2026-12-26 via an isolated logged-in `site-login`/cloakbrowser
   profile. Full captured proposal: [meta-survey-tern.md](meta-survey-tern.md).
   - Core thesis: minimize total tokens to a correct program (reads + writes +
     repair), not characters per file; canonical spelling, local inference,
     familiar tokens, features must pay rent on a measured corpus.
   - Meta-programming model: one language at every stage with four escalating
     levels — compile-time `$` values/blocks, `$for`/`$if` with types as
     values, typed `gen` quotes/splices for declarations, and delimited
     `syntax` blocks for DSLs; pure deterministic compile-time evaluation with
     declared capabilities, content-hash caching, and step budgets.
   - Token-saving mechanisms beyond N:1 generation: derives (`+json`, `+eq`),
     local inference/effects/error sets, implicit-argument lambdas, pipelines,
     `with` context, update syntax, tables, `check`/`ex` specs, and tooling
     (`outline`, `expand`, named-node `patch`, canonical `fmt`, structured
     diagnostics with only-when-valid `fix:` lines).
   - Compiler/roadmap: Rust bootstrap + LLVM, lossless parser tree, demand
     queries, bytecode VM compile-time interpreter, Tern IR ownership/
     specialization, and a Phase 0 token-measurement harness before language
     choices; risks include no training data, inferred ownership, review cost
     of inference, and macro dialect growth.
   - Review against Octo D106: compare typed quotes/evaluation levels,
     purity/sandboxing, derive and syntax-block boundaries, compile-time
     budget/capability rules, and the measure-first gate; note Octo's current
     non-goal for language meta-programming and no traits/macros decision.

2. **Grok Bot artifact — “ax”**
   (`https://grok.com/bot/b2e4dd7c-3299-4ab6-b310-842cabb917ab`), captured
   2026-12-26 via an isolated logged-in `site-login`/cloakbrowser profile.
   Full captured proposal: [meta-survey-ax.md](meta-survey-ax.md).
   - Core bet: staging is the meta system — ordinary stage-0 ax builds types,
     functions, and constants for stage 1+; agents read generators, never
     expansions. One homogeneous language/AST for runtime and meta, Rust
     semantics interpreter first, optional typed-AST quote/splice as library
     sugar, hygiene by default.
   - Types: parametric + Rust-style traits/bounds and coherence, Zig-style
     types-as-values (`fn Vec(T: Type) -> Type`), associated types/simple GATs
     before HKT, `derive(...)` as stage-0 reflection over `@typeInfo`.
   - Syntax/token strategy: tiny keyword set (~12–16), BPE-friendly words over
     punctuation, one canonical formatter (`ax fmt --canon`), explicit
     callsite stage markers (`map!(...)`/`map @ ...`), and a first-class
     compression catalog (specialize, derive, canon, named patterns, token
     sugar, machine-readable error codes, traits as docs).
   - Pipeline/bootstrap: source → parse → stage-0 eval → residual MIR → LLVM
     IR → object; Rust `axc0`, then self-hosted `axc1`; in-box agent contract
     (`AGENTS.md` defaults, `ax check --json`, no IR dumps unless asked).
   - Review against Octo D106: compare staging-as-meta vs Octo's non-goal,
     trait/bound and GAT prerequisites, derive/reflection model, residual MIR
     and monomorphization interaction, syntax-minimalism risks, and the
     bootstrap/self-hosting sequencing.

3. **ChatGPT artifact — LNSL (LLM-Native Systems Language)**
   (`https://chatgpt.com/c/6b2ff6bb-1cf0-83b0-86b1-1fafc7c71165`), captured
   2026-12-26 via the logged-in `site-login`/cloakbrowser ChatGPT profile.
   Summary: [meta-survey-lnsl.md](meta-survey-lnsl.md). Downloaded generated
   package `lnsl-rfc-0.1.zip` (20,222 bytes; 6 RFCs + README) and unpacked it
   under [meta-survey-lnsl/](meta-survey-lnsl/).
   - Objective: minimum total LLM tokens per successfully completed task
     (`generation + context + correction`, plus expansion cost), measured with
     real tokenizers and repair/first-pass-success metrics; compiler should
     recover anything deterministically inferable.
   - Kernel/editing: aggressive source compression (selected by user),
     structural `.field` projections, pipelines, `_` placeholders, adaptive
     type annotations, source + structural deltas equally native against
     stable semantic IDs, transactional validated edits, and canonical
     Semantic Graph (CSG).
   - Meta-programming (RFC-002): one typed staged model (CT/GEN/RT), evaluator
     over compile-time values/types/syntax objects/semantic IR, typed quoted
     syntax with hygiene, reflection, `@derive`, specialization with
     budgets/cache identity, typed rewrite rules and transformation algebra.
   - Tooling/process: LLM Context Interface (LCI) for summaries, query
     operations, token budgets, discovery and structured diagnostics; RFC-005
     token-economy benchmarks; RFC-006 Rust-bootstrap/LLVM architecture; the
     conversation recommends a grammar/tokenizer experiment before backend
     work.
   - Later conversation tail (also captured 2026-12-26 via the persisted
     ChatGPT profile): survey of LLVM loop/SLP vectorizers, MLIR dialects,
     TVM, IREE, and Triton; proposed hardware-independent optimization layer
     with a Heterogeneous Execution and Optimization (HEO) subsystem, automatic
     parallelization plus explicit `parallel for` intent, and an open
     systems-vs-numerical/tensor scope question. The user identified APL
     (Dyalog) as the “everything is a vector” language; APL-derived lessons
     cover function-transforming operators/composability, rank/shape
     polymorphism, tacit composition graphs, typed syntax quotation and
     structural transformations instead of runtime source strings, semantic
     idiom recognition/canonicalization, and a uniform rank-0..N value model,
     synthesized with Terra staging, Zig comptime/reflection, MLIR lowering,
     and CSG/semantic deltas. See the “Later conversation updates” section of
     [meta-survey-lnsl.md](meta-survey-lnsl.md). These remain future-direction
     input; D106/D107 gates and existing D112/D114/D115 non-goals are
     unchanged.
   - Review against Octo D106: compare LNSL's aggressive compression and
     delta-native editing with Octo's canonical source/MIR and D106
     guardrails; compare its one-evaluator typed synthesis model with Tern and
     ax; note LCI vs Octo's current diagnostics/snapshots and `octo-dev`, and
     that all three surveys call for measured token/task evidence before
     expanding the language surface.

## Post-M4 direction review: surveys and sibling LLVM backends (2026-12-26)

Recorded outcome: `docs/decisions.md` D107. Plan roadmap: `docs/plan.md`
“Future goals — direction and roadmap”; design references: §5/§8/§9.

### Meta-programming surveys: convergence and boundaries

- **Shared objective:** minimize total tokens per successful task
  (generation + context + correction, with expansion cost), not characters on
  disk; Tern and LNSL explicitly require real tokenizer/task measurement,
  first-pass correctness, and repair cost before expanding syntax. None of
  the three provides such Octo-specific measurements yet.
- **Shared meta model:** one language/AST for compile-time and runtime;
  compile-time evaluation over typed values/types/syntax objects; explicit
  stages; typed quotes/reflection over declarations; hygiene; deterministic
  and budgeted evaluation with capability limits; generated output must be
  inspectable (outline/expand/patch) and cacheable by content/dependencies.
  Tern’s four levels (`$`/types-as-values -> typed quotes -> delimited
  `syntax`), ax’s staging-as-meta residual MIR, and LNSL’s CT/GEN/RT +
  reflection/derive/rewrite algebra are variations on this model.
- **Differences and risks:** Tern/ax favor readable familiar keywords and
  canonical formatting; LNSL’s aggressive compression, structural deltas
  (CSG), and transformation algebra are more invasive and open-ended. Tern
  names no-training-data, inferred-ownership surprises, and macro dialect
  growth as risks; ax assumes traits/coherence/GATs and Rust-style bounds;
  LNSL adds stable semantic IDs/transactional edits and a public LCI, which
  assumes a much larger compiler/incremental substrate than Octo currently
  has.
- **Fit with Octo:** adopt the shared guardrails (staged typed evaluation,
  hygiene/provenance, deterministic budgets/capabilities, inspectable
  expansions, measurement before surface change) as gated future direction,
  not immediate features. Keep Octo’s readable Python-ish surface and
  canonical formatter; reject textual macro substitution, a proc-macro
  second dialect, and unmeasured compression/delta editing. Delay LCI and
  CSG until modules/stable identities and measured token benefits exist.

### LLVM backends: GHC, Zig, Rust (source + ontology review)

- **GHC (`compiler/GHC/Llvm`, `CmmToLlvm`):** defines a typed LLVM abstract
  syntax (`GHC.Llvm.Syntax`: module/function/block/statement/type/meta) and
  a separate pretty-printer (`GHC.Llvm.Ppr`); `CmmToLlvm.{Base,CodeGen,
  Data,Ppr,Regs,Config,Mangler,Version}` separates lowering, typing/ABI,
  symbol naming, version checks, and post-link symbol fixups. Its
  supported-version lower/upper bounds and warning path make LLVM-version
  assumptions explicit. Directly relevant to Octo’s textual-IR choice:
  text output does not require string-building as the IR representation.
- **Zig (`src/codegen/llvm.zig`, `src/codegen/llvm/FuncGen.zig`,
  `lib/std/zig/llvm/Builder.zig`, `lib.zig`):** models LLVM with a typed
  builder (types, constants, instructions, globals/functions, attributes,
  metadata, bitcode writer), target legalization/feature decisions in
  `llvm.zig`, and per-function state in `FuncGen` (`func_inst_table`,
  blocks/loops, args, return pointer). Final target-machine/emit work still
  uses LLVM C API bindings (`lib/bindings.zig`). Relevant lessons are the
  typed builder boundary, per-function value/block tables, target feature
  decisions, and explicit debug-metadata state; Octo keeps external Clang
  instead of adopting C-API bindings or bitcode generation.
- **Rust (`compiler/rustc_codegen_ssa`, `compiler/rustc_codegen_llvm`):**
  backend-agnostic codegen lives in `rustc_codegen_ssa` (module/codegen
  units, MIR lowering, traits); `rustc_codegen_llvm` owns LLVM-specific
  builder/type/ABI/declare/value/attributes/const/debuginfo/link/write
  modules and implements the backend boundary. This separation confirms the
  value of explicit type/ABI/builder boundaries even though Rust binds LLVM
  through an FFI layer rather than text.
- **Ontology measurement (local scratch, not a dependency):**
  `ontology-anything extract --offline --merge` over
  `rust/compiler/rustc_codegen_llvm` and `rust/compiler/rustc_codegen_ssa`
  produced partial graphs (markdown prose skipped, exit 3) with 2,345
  entities/3,993 relations and 2,139/3,721 respectively. Call fan-in
  concentrated on builder/type/ABI/debug helpers (`Builder.call_intrinsic`,
  `GenericCx.llcx`, `type_di_node`, ABI representation helpers), supporting
  explicit module boundaries before adding generic/meta machinery. The
  offline parser does not read `.hs` or `.zig`, so GHC/Zig findings come from
  direct source review. No reference code is copied.
- **Synthesis for Octo:** immediate work is a typed textual LLVM IR
  model/builder + version/feature gate + centralized type/ABI/naming path,
  with MIR-to-backend lowering separated from printing. This is a small
  internal refactor that prepares for modules, monomorphization, debug info,
  and metaprogramming without changing the one-backend/textual-IR design.

## MLIR parallelism facilities: research for forward engineering (2026-12-26)

Context: survey of MLIR's parallelism/vectorization ecosystem to inform the
staged acceleration direction (D112 substrate → language SIMD → structured
parallelism → GPU), without adopting MLIR. The repository, host toolchain, and
CI matrix use no MLIR libraries, dialects, passes, or binaries; `clang-19/20/23`
remain the only LLVM tools. These notes are reference design input, not a
decision to add MLIR.

### Facilities reviewed

- **Structured control flow (`scf`):** `scf.for`/`scf.while` (loop-carried
  values), `scf.forall` (target-independent multi-dimensional parallel region
  over virtual threads, optional `mapping` attributes, `shared_outs` with
  `tensor.parallel_insert_slice`, implicit join/synchronization point), and
  `scf.parallel` (parallel loop nest with explicit `scf.reduce`/
  `scf.reduce.return` reductions). Lowering/transformation passes include
  `convert-scf-to-openmp`, `convert-parallel-loops-to-gpu`,
  `scf-forall-to-for`, `scf-forall-to-parallel`,
  `scf-parallel-for-to-nested-fors`, and parallel-loop tiling/fusion/
  specialization.
- **Polyhedral/affine (`affine`):** quasi-affine maps and integer sets,
  dependence analysis, `affine.parallel`, `affine.vector_load/store`; passes
  `affine-parallelize`, `affine-loop-tile`, `affine-loop-fusion`,
  `affine-loop-coalescing`, `affine-super-vectorize` (target-independent n-D
  virtual vectors; reduction vectorization is opt-in via
  `--vectorize-reductions`, default off), `lower-affine`,
  `raise-scf-to-affine`.
- **Structured ops (`linalg`):** `linalg.generic` and named ops with iterator
  types `parallel`/`reduction` and indexing maps; tiling, fusion, promotion,
  vectorization; `convert-linalg-to-parallel-loops`,
  `convert-linalg-to-affine-loops`, `convert-linalg-to-loops`,
  `convert-elementwise-to-linalg`.
- **Retargetable vectors (`vector`):** multi-dimensional `vector` types and
  operations (`vector.transfer_read/write` with masks,
  `vector.reduction`, `vector.contract`, `vector.outerproduct`, broadcast/
  shuffle/extract/insert, gather/scatter) with Virtual Vector → Hardware
  Vector → LLVM lowering. The documentation states explicit automatic
  vectorization (raising scalar loops to vector ops) is a separate,
  out-of-scope piece.
- **Async/task parallelism (`async`):** `async.execute`, `convert-async-to-llvm`,
  and `async-parallel-for` (splits `scf.parallel` into concurrent async
  compute tasks with optional work-splitting/workers).
- **Device/runtime parallelism (`omp`, `gpu`, `acc`):** `convert-scf-to-openmp`
  + `convert-openmp-to-llvm`; `gpu.launch`/`gpu.thread_id`,
  `convert-parallel-loops-to-gpu`, `gpu-map-parallel-loops`, kernel outlining,
  and a GPU device pipeline; OpenACC lowering. These are target-specific
  lowering paths over the same structured parallel IR.
- **Transform dialect:** external schedule/control IR over handles with
  structured tiling/vectorization/fusion, loop transforms, and GPU mapping
  (`transform.structured.*`, `transform.loop.*`,
  `transform.gpu.map_forall_to_blocks`/`map_nested_forall_to_threads`,
  `transform-interpreter`). Schedules are inspectable and composable.
- **LLVM metadata:** `llvm.loop.parallel_accesses` and `llvm.access.group`
  mark loop-carried memory independence for LLVM's loop transformations.
- **Recent RFCs (not upstream baseline):** Ripple (September 2025) proposes a
  compiler-interpreted API for SPMD blocks and loop annotations targeting SIMD
  without new LLVM instructions/types, with a standalone `ripple` MLIR dialect
  and API for block shape/index, reductions, broadcast, slicing, and
  shuffles; discussion is ongoing and adoption is not assumed. A distributed
  heterogeneous computing MLIR dialect RFC (June 2025) explores explicit
  device/sharding abstractions.

### Forward-engineering implications for Octo

- **Do not adopt MLIR now.** Its value here is design vocabulary and pass
  architecture. Adoption would need `mlir-<N>`/LLVM dev packages in CI, a
  version/feature gate, and a recorded decision; the current textual LLVM IR
  and Clang driver stay canonical (D107/D112 direction).
- **SIMD surface first:** the next SIMD slice should keep fixed-width vector types
  and explicit lane operations/constructors as first-class language values,
  mapping directly onto the D112 `Type::Vector`/lane IR primitives. MLIR's
  `vector` dialect argues for separating value-level vector ops from
  buffer/load-store and target legalization, and for explicit extract/insert/
  shuffle/reduction/broadcast operations rather than relying on an
  auto-vectorizer; automatic loop vectorization remains a later opt-in with
  legality checks and measurements.
- **Structured parallelism over raw threads:** model parallel regions the way
  `scf.forall`/`scf.parallel` do—parallel iteration space with unspecified
  order, explicit reductions/shared outputs, private-by-default locals, and an
  implicit join—rather than exposing unsynchronized threads. Octo must decide
  and check shared-memory/ownership rules at the language level; runtime
  synchronization, allocator/printing thread-safety, and deterministic
  trace/interpreter behavior are prerequisites. Keep the default program
  single-threaded and wasm single-threaded until decided.
- **Separate legality from lowering:** MLIR's polyhedral/affine and transform
  ecosystem shows that dependence analysis and schedule choice are distinct,
  hard problems. Octo's proof-lite/contracts can express explicit obligations
  and diagnostics; auto-parallelization/auto-vectorization should not be
  promised before those analyses and measurements exist.
- **Keep mapping/schedule inspectable:** `scf.forall` mapping attributes and
  the transform dialect suggest a future explicit schedule or mapping layer
  (CPU/thread count, chunking, GPU blocks/threads) that is inspectable and
  separate from core semantics, consistent with D107's inspectable-expansion
  gate.
- **GPU remains a separate, gated pipeline:** MLIR's `gpu` path (launch/
  thread-id/kernel outlining and separate device compilation) confirms that
  GPU support is a substantial target/backend addition, not an extension of
  the native `-O0` story; keep it behind an explicit external-runtime/FFI or
  backend decision.

### Sources

- `https://mlir.llvm.org/docs/Dialects/SCFDialect/`
- `https://mlir.llvm.org/docs/Dialects/Affine/`
- `https://mlir.llvm.org/docs/Dialects/Linalg/`
- `https://mlir.llvm.org/docs/Dialects/Vector/`
- `https://mlir.llvm.org/docs/Dialects/Transform/`
- `https://mlir.llvm.org/docs/Passes/`
- `https://discourse.llvm.org/t/rfc-ripple-a-compiler-interpreted-api-to-support-spmd-and-loop-annotation-programming-for-simd-targets/88241`
- `https://discourse.llvm.org/t/rfc-an-mlir-dialect-for-distributed-heterogeneous-computing/86960`

## Synthesis that produced this design

- Start with one front end, one typed IR, one native LLVM backend, and one HIR
  interpreter as trace/oracle.
- Use Rust for the bootstrap compiler and a `no_std` staticlib runtime; link
  via Clang; avoid Bazel and C++ LLVM bindings.
- Emit textual LLVM IR so the backend version is a driver choice validated by
  snapshot and end-to-end tests.
- Make contracts a normal compiler stage: runtime checks first, proof-lite for
  a bounded fragment later, always with honest `proved`/`unknown`/`failed`.
- Keep ownership simple: moves, explicit clones, parameter-only references, no
  lifetime annotations, no GC.
- Keep FFI narrow: after M3, add the stable-C-ABI Rust bridge in both
  directions (D016–D024): `extern "C":`/`export "C"`, `Int`/`Bool`/`Str`,
  explicit `--link` for octo->Rust, and library-mode internal linkage plus a
  host-compatible runtime archive for Rust->octo; then add a pinned native
  Rust ABI (`export "Rust"`/`extern "Rust"`, D026–D028) with borrowed `&str`
  and generated Rust crates, keeping the C ABI as the stable boundary for
  owned strings and cross-version use; defer manifest-driven Cargo discovery,
  callbacks, richer ABI types, and threads; the freestanding wasm32 library
  exporter (D029) reuses the same textual IR and C ABI (zero imports,
  `wasm-export-name` + `@llvm.used`, embedded `no_std` wasm runtime).
- Defer everything else: proof assistant, Python compatibility, multiple
  backends, self-hosting, WASI/standalone wasm executables/host imports, rich
  stdlib, async, general C FFI.

## Future directions: self-growing compilers, GPU-hosted compilation, and LLVM's vectorization frontier (2026-12-28)

This survey follows up two earlier research conversations (GPU-executing
compilers; LLVM's experimental vectorization work) and is a read-only review
of the sibling checkouts plus upstream LLVM documentation/source fetched at
`main` on 2026-12-28. It is research input only: nothing here authorizes
syntax, semantics, IR, ABI, dependencies, or roadmap commitments, and any
slice that starts from it still needs a recorded decision under the D124/D125
protocol. No source code was copied; the sibling repositories stay
read-only references.

### Four different questions that are easy to conflate

| Question | Examples observed | Relevance to Octo |
| --- | --- | --- |
| A compiler whose *stages* run on a GPU in parallel | Pareas (Futhark-parallel front end/back end to RISC-V) | Long-horizon spike only; needs flat-table IR and a measured hotspot first |
| A GPU that *hosts* a deterministic serial compiler | nCPU (ARM64 machine in Metal running a self-hosting C compiler) | Shows GPU hosting, replay, and self-host verification are possible; not parallel compiler algorithms |
| A compiler that *targets* a GPU / heterogeneous device | Rust experimental `std::offload`; LLVM NVPTX/AMDGPU backends; OctoFlow SPIR-V stack | Separate, gated pipeline with its own root manifest and runtime decision |
| A compiler that *grows its own backend* | Zig's self-hosted per-target backends; GHC's native code generator with LLVM as an optional backend; Rust's backend-agnostic `rustc_codegen_ssa` boundary with alternate backend experiments | The explicit long-horizon goal: Octo grows, designs, and builds its own backend alternative and eventually replaces LLVM for native targets (see the S0–S7 ladder below) |
| LLVM's own experimental frontier | VPlan, Sandbox IR/Vectorizer, VP intrinsics, split SLP analyses | Design vocabulary for legality/planning/execution separation; LLVM is the current default backend, with replacement planned via the S0–S7 own-backend ladder |

### What upstream LLVM is and where it is moving

- **LLVM is still a CPU-resident compiler that targets GPUs** through its
  NVPTX/AMDGPU backends; nothing in the main-tree vectorizer directories
  surveyed here runs compiler passes on a GPU. GPU-resident compilation is
  research outside the LLVM main tree.
- **VPlan is becoming a scenario-based planning layer in LoopVectorize**
  (`llvm/docs/VectorizationPlan.md`). Its workflow is explicitly
  Legal Step → Plan Step → Execute Step: legality encodes constraints, the
  plan step builds candidate VPlans, computes their cost, applies
  VPlan-to-VPlan optimizations while pruning sub-optimal plans, and only the
  execute step modifies the IR. VPlans are analysis-like (building them never
  mutates input IR), use a hierarchical CFG with SESE regions, model recipes
  that own both cost estimation and code generation ("align cost &
  execute"), and already absorb some legality checks as VPlan transforms
  (for example fixed-order recurrence reordering that can invalidate a VPlan).
  Stated goals include outer-loop vectorization, SLP-in-VPlan, function
  vectorization, and re-vectorizing already-vectorized IR.
- **Vector Predication (VP) is a five-stage IR roadmap**
  (`llvm/docs/Proposals/VectorPredication.md`): IR-level VP intrinsics
  (mask + explicit vector length) → backend SDNodes and VP legalization →
  lifting InstSimplify/InstCombine/DAGCombiner to predicating matchers →
  deprecating older masked intrinsics → predicated first-class IR
  instructions. This shows predication is a multi-stage IR/lowering design,
  not a single pass.
- **Sandbox IR + Sandbox Vectorizer show transactional, modular vectorization**
  (`llvm/docs/SandboxIR.md`, `llvm/docs/SandboxVectorizer.md`). Sandbox IR is
  a transactional layer over LLVM IR with save/revert; the Sandbox Vectorizer
  is an explicitly experimental, not-enabled-by-default function pass wrapped
  around an internal pass manager and a *region* pass pipeline
  (`tr-save` → `bundle-vec` → `pack-reuse` → `tr-accept`/`tr-revert`). Regions
  exist so profitability is evaluated per region instead of being averaged
  across a whole function, and each pass can be lit-tested in isolation. A
  user-selectable pipeline string (`-sbvec-passes=...`) makes the sequence an
  explicit artifact. The default pipeline is a small SLP-style bottom-up
  vectorizer (`seed-collection`, `bundle-vec`, `load-store-vec`,
  `pack-reuse`).
- **The SLP vectorizer is being split into named analyses**:
  `SLPCompatibilityAnalysis`, `SLPCostAnalysis`, `SLPMemoryUtils`,
  `SLPReductionUtils`, `SLPTypeUtils` alongside the main pass.
- **Vectorization diagnostics are a first-class output**: `-Rpass=loop-vectorize`,
  `-Rpass-missed=loop-vectorize`, and `-Rpass-analysis=loop-vectorize` report
  skipped loops and the specific causing construct (`llvm/docs/Vectorizers.md`).
- **Gaps that remain open upstream** (and that a forward-engineered design can
  target without replacing LLVM): legality, cost, and lowering are still
  intertwined in large passes outside VPlan; the cost model is hand-tuned
  heuristics without an in-tree measurement/feedback loop; there is no
  cross-target plan IR that compares CPU-SIMD, multicore, and device
  alternatives in one representation; there is no transactional optimization
  framework outside the vectorizer; and proof/contract facts are not wired
  into vectorization legality.

### Patterns extracted from the sibling repositories

| Project | Observed mechanism | Transferable pattern | Guard / cost |
| --- | --- | --- | --- |
| Pareas (`Snektron/pareas`) | Compiler stages in Futhark: parallel merge-table lexer, LLP parser using bracket matching via binary tree/radix sort, parallel AST fix-up and resolution passes, RISC-V instruction generation and register allocation; a C++ host orchestrates stages through table I/O; Futhark backend selectable and kernels cached | Data-oriented IR as flat tables + bulk parallel kernels, with a clean host/kernel boundary per stage; measure per stage | Needs a Futhark/CUDA/Metal toolchain dependency and a simple C-like language; not justified for Octo's scale now |
| nCPU (`robertcprice/nCPU`) | Metal-hosted deterministic ARM64 machine; runs a self-hosting C compiler (`cc.c`) compiled for the GPU; content-addressed compile cache; debugger, trace, watchpoints, zero-copy shared buffers | Deterministic replay/trace and content caches are prerequisites for trusting GPU-hosted compilation; self-compilation (stage0 → stage1) verifies the hosted compiler | Host-specific (Metal); README also carries unverified neural/JEPA claims; proves hosting, not parallel compilation |
| Futhark (`diku-dk/futhark`) | Cascading IR levels with explicit memory representations (SOACS → GPU → GPUMem; Seq/SeqMem; MC/MCMem) and separate pipelines per target; parallelism only from explicit SOACs; work/span cost model; incremental flattening emits multiple code versions chosen at runtime by size thresholds; device heuristics table; autodiff passes | Separate representation-changing pipelines, explicit cost model, target heuristics kept in tables outside core IR, runtime selection among precompiled variants only after thresholds are measured | Purely functional data-parallel source assumptions do not transfer to an ownership language |
| OctoFlow (`octoflow-lang/octoflow`) | Self-hosted compiler largely written in its own language; an IR builder emitting SPIR-V byte-by-byte at runtime; Loom dispatch-chain GPU VM; design doc for evolving SPIR-V variants | Far-future research only: self-hosting and searching over precompiled variants are conceivable research topics; runtime code generation is not in scope | Runtime JIT/generation conflicts with the one-LLVM-backend, no-JIT rule (D107/D108) and determinism; the evolution/"algorithm space" doc is design aspiration, not verified behavior |
| Rust (`rust-lang/rust`) | Experimental `std::offload` (`gpu_offload`/`offload_kernel`): single source compiled in three passes — host emits a HostMetadata manifest, the device target is compiled separately (amdgcn/nvptx) using the manifest as monomorphization roots, host embeds the device image via an offload runtime and linker wrapper; backend boundary via `rustc_codegen_ssa` traits | A heterogeneous target is a separate compilation pipeline with an explicit manifest of monomorphized roots, not a flag in the native pipeline; keeps the backend boundary typed | Needs device runtime, linker wrapper, and toolchain policy; cross-compilation and generic handling become their own decision |
| Zig (`ziglang/zig`) | Single analyzed per-function IR (`Air`) with explicit tag+data and safe/wrap/saturating variants; separate `Legalize`/`Liveness`/`Verify` passes; many backends including LLP/SPIR-V/C/WASM; opt-in incremental mode per backend | Verification passes and per-target legalization are first-class; incremental compilation is opt-in and measured per target | Octo already owns typed HIR/MIR/typed LLVM IR; a new analyzed IR is a decision, not an import |
| Blood (`anomalyco/blood`) | Textual LLVM IR + Clang; warm query/store pipeline; contracts; engineering rules (one canonical thing, remove dead paths instead of compatibility layers, measure first) | Confirms the D108/D107 textual-IR + Clang strategy; supports measurement-first engineering discipline | Pre-alpha; do not treat feature claims as validated |
| Ahsare (`ocop0909/ahsare`) | `ahsare prove` with Omega-test decision procedure, explicit `proved`/`FAILED`/`open` verdicts and safe check stripping; cross-engine differential testing | Proof/contract facts can drive check elimination and legality with honest verdicts and negative tests | Bounded solver fragment and budgets; no unbounded proving claims |
| GHC (`ghc/ghc`) | Typed LLVM abstract syntax/printer with version bounds (already surveyed in this file) | Typed IR builder boundary around textual LLVM keeps version churn centralized | none new |
| MLIR surveys (this file) | Structured parallel regions, explicit mapping/schedule attributes, legality separated from lowering, GPU as separate device pipeline | Design vocabulary only, as already recorded | Do not adopt MLIR dialects or binaries (D125 conclusion) |

### Distilled design principles

1. **Separate legality, planning, and execution.** VPlan's Legal → Plan →
   Execute split and MLIR's legality/schedule split both say the same thing:
   legality questions must be answerable without mutating the program, and
   choosing an alternative must be its own inspectable step.
2. **Make alternatives explicit and tie cost to lowering.** The VPlan recipe
   pattern — one object that estimates the cost of a candidate *and* lowers it
   — prevents cost estimates from drifting from what is actually emitted.
3. **Speculative transformation needs transactions and region-local
   profitability.** Sandbox IR's save/revert with per-region accept/revert
   gives testable isolated passes and avoids averaging profitability over a
   whole function; a configurable pipeline string makes optimization order an
   explicit, dumpable artifact.
4. **Predication is an IR concept, not a pass.** Mask plus explicit vector
   length is a multi-stage commitment across IR, lowering, and combination;
   decide representation once, before looping code depends on it.
5. **Cost models and runtime variant selection are measurement-gated.**
   Futhark's incremental flattening only exists because work/span costs and
   measured size thresholds justify it; heuristics belong in target tables,
   not in core semantics.
6. **Data-oriented representation is a prerequisite for parallel/GPU-hosted
   compilation.** Pareas gets GPU-parallel stages only because its IR is flat
   tables; nCPU shows deterministic caching/replay is what makes a hosted
   compiler trustworthy. Neither justifies rewriting Octo's IR as tables
   before a measured hotspot exists.
7. **Heterogeneous targets are separate pipelines.** Rust's offload manifest
   of monomorphization roots is the shape to copy conceptually: same source
   and generics, separate device compilation, host embedding, runtime
   dependency, all behind one decision.
8. **"Self-growing" means Octo grows its own backend and replaces LLVM in
   stages, under decisions.** Growth is staged ownership transfer: start from
   the existing MIR → backend boundary (MIR is already backend-neutral and
   `abi.rs` owns ABI classification), grow an Octo-owned machine IR, target
   selector, optimizer/planner, and eventually a compiler written in Octo
   that compiles itself with its own backend. During the transition LLVM
   stays default until differential parity and benchmarks justify a switch;
   growth is gated by recorded decisions (D124/D125), never by autonomous
   code mutation, runtime JIT, or a second ungoverned interpreter. Octo's
   proof-lite facts are the optimizer differentiator LLVM lacks for legality
   and check elimination.

### Forward-engineered direction for Octo (gated research tracks)

None of these tracks authorizes semantics; each maps to existing pipeline
anchors and names its own gate.

- **V0 — Baseline and inspectability (near-term, no new semantics).** Keep
  LLVM as the optimizer; make the MIR → typed LLVM IR (D108) → Clang path and
  its target/optimization profiles (D112) inspectable and measured before any
  optimizer claim (record timings per the benchmarks convention). Anchor:
  `mir.rs`, `llvm_ir/ir.rs`, `target.rs`, `llvm_version.rs`, `prove.rs`.
- **V1 — Vectorization/parallelism legality diagnostics over MIR.** Build a
  pure legality pass over structured MIR that answers "could this loop or
  region be widened / run in parallel, and if not why", using the CFG view
  (D130/D209), liveness (D210), move/drop availability (D214), alias/dependence
  reasoning, and proof-lite context (D250 and the current lane-literal rules).
  Emit deterministic remark-style diagnostics with cause codes, mirroring
  `-Rpass-missed`/`-Rpass-analysis`, through `octo-dev`-style inspectable
  output — not new language surface. Exit: snapshot tests over a small corpus
  and negative tests; no transformations.
- **V2 — Explicit plan representation (design-only until V1 is measured).** A
  typed in-memory `Plan` model for alternatives that already exist as legal
  lowerings — lane width/shape over `Vector[T, N]` (D114/D116–D120) and
  chunking/worker count for structured `parallel_map` (D115/D121) — with
  recipe-style objects that estimate cost and emit the chosen lowering. Must
  satisfy the D107 inspectable-expansion gate: plan dump is deterministic and
  covered by tests. Do not introduce cost-model assumptions without recorded
  benchmark timings; do not add runtime autotuning before static thresholds
  are measured.
- **V3 — Predication and explicit vector length research.** Before any
  loop auto-vectorization, study whether active masks/EVL are needed in
  Octo's vector lowering and what typed LLVM IR support (VP intrinsics behind
  the `llvm_version.rs` feature gate) and interpreter/trace semantics they
  would require. Design note and decision only; no surface syntax until then.
- **V4 — GPU/offload as a separate compilation pipeline (gated, far; see
  Direction A in the three-GPU-directions section below).** If
  device support is ever chosen, follow the offload-manifest shape: host
  compilation emits a manifest of monomorphized kernel roots, device
  compilation is a separate scoped pipeline with its own target, and host
  embedding requires an explicit external runtime/FFI decision (D112 stage-4
  gate, D107). No MLIR adoption, no new workspace dependencies, wasm stays
  unchanged. OctoFlow-style runtime SPIR-V JIT stays rejected unless a new
  decision overturns the one-backend rule.
- **V5 — GPU-hosted compilation spike (long-horizon, optional, scratch-only; see
  Direction B in the three-GPU-directions section below for the parallel-pass
  spike and Direction C for the resident-toolchain research question).**
  Only after an analysis has a naturally flat-table representation and host
  profiling shows the pass is a hotspot: prototype a deterministic,
  parallel batch pass outside the build in `scratch/`, with replay/trace and
  content-addressed result caching (nCPU pattern). Any GPU/Futhark/CUDA/Metal
  dependency entering the workspace requires its own decision; do not start
  by porting the lexer or parser (Pareas' scale mismatch).
- **V6 — Self-grown backend and self-hosting.** The long-horizon goal is an
  Octo-owned backend that replaces LLVM for native targets, with the Octo
  compiler eventually written in Octo and compiled by that backend. See the
  S0–S7 ladder in the "Self-grown backend" section below; it also absorbs
  finer incremental keys (D110/D134/D135), meta-levels 2–4 (D113 gates), and
  decisions fed by measurements.

### Guardrails and rejected readings of the research

- **Adopting MLIR/GPU dialects now:** rejected by the recorded MLIR
  conclusion; design vocabulary only.
- **Runtime JIT / SPIR-V emission / self-modifying optimizer:** rejected by
  the one-LLVM-backend and no-JIT rules (D107/D108); every expansion stays
  inspectable and testable.
- **Porting compiler stages to GPU now:** premature; Octo's program scale and
  table-shaped IR prerequisite are absent, and no dependency may enter the
  workspace without a decision.
- **Surface syntax for masking, auto-vectorization, or auto-parallelization:**
  wait for V1/V3 existence and measurements; current SIMD/`parallel_map`
  surfaces stay explicit (D112/D114/D115/D121).
- **Replacing LLVM's optimizer:** out of scope for the current slices, and
  every precondition still stands (own legality analysis, plan IR, measured
  cost model, differential oracle, target-profile metadata). The long-horizon
  end-state is an Octo-owned backend/optimizer replacing LLVM for native
  targets through the staged S0–S7 ladder, with LLVM kept working as the
  default until each gate's evidence exists.
- **Copying code from Futhark/Pareas/OctoFlow:** no; license check first, and
  architectural ideas only.

### Additive doc updates (applied in this session)

Applied additively: `docs/forward-design.md` §3 gained the upstream-LLVM
vectorization, GPU direction precedent, and backend-ownership rows; §6 gained
the "GPU direction tracks (research only)" subsection (A/B/C); §10 gained the
GPU and owned-backend dependency rows plus GPU/owned-backend/vectorization
traceability rows; §11 adds the owned-native-backend epic (S0–S7) and §12 the
vectorization legality/planning epic (V0–V3); `docs/plan.md` Stage 4 names
Directions A/B/C and the new item 7 records the owned-backend ladder and
vectorization planning as gated design-only directions. Decisions recorded:
D259 (S1 backend contract and opt-in backend policy), D260 (V1–V3 legality/
planning policy), D261 (GPU direction gate status). The persistent execution
backlog is at the end of this file.

### Sources

- Prior ChatGPT conversations that initiated this research (read earlier in
  this session):
  `https://chatgpt.com/c/6b31b360-98fc-83b2-bca0-fda684ab9f9f` (GPU-executing
  compilers; LLVM experimental SIMD) and
  `https://chatgpt.com/c/6b2ff6bb-1cf0-83b0-86b1-1fafc7c71165`
  (MLIR/TVM/IREE/Triton, HEO idea, APL lessons).
- LLVM upstream (fetched from `llvm/llvm-project` `main` on 2026-12-28 via the
  GitHub API and `raw.githubusercontent.com`; a full clone was not kept):
  `llvm/docs/VectorizationPlan.md`, `llvm/docs/SandboxVectorizer.md`,
  `llvm/docs/SandboxIR.md`, `llvm/docs/Vectorizers.md`,
  `llvm/docs/Proposals/VectorPredication.md`, directory listings of
  `llvm/lib/Transforms/Vectorize/`, `.../SandboxVectorizer/`,
  `.../SandboxVectorizer/Passes/`, `.../SLPVectorizer/`.
  URLs: `https://github.com/llvm/llvm-project/tree/main/llvm/docs`,
  `https://github.com/llvm/llvm-project/tree/main/llvm/lib/Transforms/Vectorize`.
- Sibling checkouts under `/mnt/kingston/projects/tools/`:
  `pareas`, `nCPU`, `futhark`, `octoflow`, `rust`, `zig`, `blood`, `ahsare`.
  Observations there are read-only source/doc review; project README claims
  (notably nCPU's neural/accelerator sections and OctoFlow's roadmap and
  algorithm-space document) were not independently verified and are treated
  as design assertions only.

## Self-grown backend: how Octo grows an LLVM replacement (2026-12-28)

Clarification recorded after the survey above: "self-grow" here means the Octo
project designs, builds, and grows **its own backend alternative**, with the
long-horizon goal of replacing LLVM for native code generation. This section
turns the sibling/LLVM patterns into a forward-engineered ladder. It is design
input only; no stage authorizes syntax, IR, ABI, or behavior changes without a
recorded decision, and it does not weaken the current one-LLVM-backend rule
(D107/D108) until a decision deliberately amends it at a gate.

### Why an owned backend is reachable from where Octo is now

- **MIR is already backend-neutral.** Struct/enum/tuple/match/places,
  overloaded operators, generic operators, and monomorphization are resolved
  before MIR (D037–D053, D128, D204–D217, D250); the backend receives concrete
  types and calls. MIR is the natural backend seam instead of starting over.
- **The existing LLVM path is already a typed model plus a printer.**
  `llvm_ir/ir.rs` models module/type/function/block/instruction/value and owns
  printing (D108); `llvm_ir.rs` keeps MIR-to-backend lowering; `abi.rs` is the
  single ABI classifier shared with the resolver; `target.rs` and
  `llvm_version.rs` centralize target/toolchain gates (D112 direction). Those
  are the exact seams an owned backend plugs into: a second target of the same
  lowering boundary, not a rewrite of the front end.
- **The language subset is still tractable for a first backend.** No floats,
  no async, no exceptions/unwinding (panic abort), no GC, no closures;
  traps are canonical (`trap::Trap`), and `parallel_map` lowers to explicit
  runtime calls (D115/D121). The `no_std` Rust runtime archive is a static
  library linked by the driver; the wasm path reuses textual IR (D029).
- **Proof-lite and contracts are an optimizer asset** LLVM does not have:
  proved facts can justify check elimination and legality before an owned
  optimizer exists (D250 and the prove rules; Ahsare's proved/failed/open
  pattern).
- **Cost/legality planning precedes the optimizer.** The V0–V3 tracks above
  (legality diagnostics, plan recipes, measurements) are the required input
  to an owned optimizer; without them an owned backend would only match a
  naive LLVM lowering, not replace LLVM.

### Patterns for owning a backend (from the inspected sources)

| Source | Backend-ownership pattern | What Octo should take |
| --- | --- | --- |
| Zig (`ziglang/zig`) | Self-hosted compiler; one analyzed per-function IR (`Air`) with explicit tag+data and safe/wrap/saturating forms; per-target codegen directories (x86_64, aarch64, riscv64, wasm, spirv, llvm, c); explicit `Legalize`/`Liveness`/`Verify` passes; own incremental mode per backend | Grow a small, verifiable machine IR with explicit checked ops; make verify/legalize/liveness passes first-class; grow targets one at a time; compiler code can eventually be written in the language |
| GHC (`ghc/ghc`) | Its own native code generator (NCG) emits assembly as the dependable default; LLVM is an optional backend selected by a flag; typed LLVM AST/printer is used only on the LLVM path | Keep LLVM available as an optional backend during and after the transition; do not let LLVM types leak into MIR/target logic |
| Rust (`rust-lang/rust`) | Backend-agnostic `rustc_codegen_ssa` boundary with `rustc_codegen_llvm`, plus experimental `rustc_codegen_cranelift`/`rustc_codegen_gcc`; MIR/collector feeds all backends | Define one explicit backend contract in HIR/MIR terms; during transition each backend implements the same contract so differential tests compare outputs; do not import Cranelift/JIT |
| LLVM (`llvm-project`) | Target-independent IR → machine IR → per-target selection/register allocation; VPlan planning and Sandbox transactional passes as transformation discipline | Mirror the layering conceptually and reuse the VPlan/Sandbox planning ideas; do not clone LLVM's size, pass zoo, or C++ infrastructure |
| Blood (`anomalyco/blood`) | Textual LLVM IR emitter + external Clang; inspectable stages; single-binary workflow | Emit inspectable textual artifacts for the owned backend too (textual machine IR and assembly snapshots), not opaque binary IR |
| Ahsare (`ocop0909/ahsare`) | Proved facts strip runtime checks with honest verdicts; differential testing across engines | Use proof-lite facts for check elimination in the owned optimizer; make interpreter + LLVM backend + owned backend a three-way differential oracle |
| Futhark (`diku-dk/futhark`) | Cascading IR levels with explicit memory representations and separate per-target pipelines; target heuristics tables; runtime selection only from measured thresholds | Keep target heuristics in tables/profiles, keep legality/cost planning separate from selection, and gate any runtime variant choice on measurements |
| Pareas, nCPU, OctoFlow | GPU-parallel compilation, GPU-hosted deterministic self-hosting, self-hosted GPU compiler with runtime SPIR-V builder | Self-hosting pattern only (Octo compiler written in Octo, compiled by Octo's own backend); no GPU-hosted passes or runtime JIT in the backend ladder |

### The S0–S7 ladder (each stage has an exit gate and a decision point)

- **S0 — Treat the existing boundary as the backend seam (now, no new
  semantics).** Freeze the architecture rules that make replacement possible:
  backend lowering consumes typed MIR, never re-resolves types; `abi.rs` is
  the only ABI classifier; target/toolchain facts stay in `target.rs`/
  `llvm_version.rs`; cache/interface keys include backend identity before a
  second backend exists; textual `--emit` snapshots stay stable. Build a
  differential corpus convention (every run/oracle/prove fixture is a future
  three-way test: interpreter vs LLVM path vs owned backend). Exit: no code
  changes beyond tests/rules; the `octo-dev` observability hooks are named.
- **S1 — Record the backend contract and amend the invariant by decision.**
  Decide (new decision) that Octo may grow an opt-in owned backend while LLVM
  stays the default, what "own backend" means for supported targets, and how
  `OCTO_BACKEND`/CLI selection is exposed only after it works (do not add
  unimplemented flags to `--help`). Contract in MIR terms: concrete types and
  layouts, ABI classification (C ABI D016–D024, pinned Rust ABI D026–D028),
  module symbols (D109/D110), traps/trace hooks, runtime archive and call
  targets for `parallel_map` (D115/D121), target profile (D112). Exit:
  decision recorded with non-goals; contract documented in `design.md` through
  the normal review path.
- **S2 — Octo-owned machine IR with verification (design + prototype in
  `scratch/` until a decision promotes it).** Per-function machine IR with
  virtual registers and blocks, explicit checked operations (overflow/div/
  bounds traps as explicit trap edges, Zig-Air style), call/ABI placeholders,
  and a textual printer. Reuse the CFG analysis view (D130/D209), liveness
  (D210), and move/drop availability (D214) where types match; add
  verify/legalize/liveness passes with snapshot tests. No executable output
  yet. Exit: deterministic dumps, verifier rejects malformed IR, no change to
  existing snapshots or language semantics.
- **S3 — First target slice with textual assembly (the replacement
  experiment).** One target first: Linux x86-64 SysV, matching the pinned CI
  host from `docs/ci-matrix.md` (D035). Lower a deliberately small MIR subset
  (Int/Bool scalars, checked arithmetic/traps, branches/loops/calls/returns,
  struct/tuple layout, place assignment/drop order as observable behavior,
  string/list via existing runtime ABI calls) to textual assembly using naive
  register/stack allocation; assemble and link through the existing external
  toolchain driver first (system assembler/linker via Clang), so the owned
  backend replaces LLVM's instruction selection first while the linker/driver
  stays unchanged. Replace nothing by default: run opt-in differential tests
  interpreter vs LLVM vs owned backend over `tests/run`, `tests/oracle`,
  `tests/prove`, and ABI interop fixtures. Exit: behavioral equivalence on
  the corpus for the covered subset, ABI-compatible objects for the covered
  C/Rust calls, recorded compile-time/run-time measurements, and a coverage
  report of rejected constructs with clear diagnostics (never silent wrong
  code).
- **S4 — Full current-language coverage and runtime parity.** Cover enums/
  match, Option/Result, tuples/patterns, custom indexing/operators, generics
  monomorphized in MIR, module symbols/multi-module objects, traps/traces,
  `parallel_map` runtime calls, wasm left untouched on the textual LLVM path
  (D029). Extend object/executable caches to key on backend identity and
  interface fingerprints (D110/D134/D135). Watertight differential harness
  with fuzzing/seeded generators (Ahsare pattern) and explicit negative tests
  for rejected constructs. Exit: every existing native fixture passes on the
  owned backend; no silent fallback without a diagnostic.
- **S5 — Octo-owned optimizer/planner (the part LLVM used to do).** Build the
  transformation layer on the V1–V3 discipline: pure legality analysis over
  CFG/MIR, explicit plan recipes that tie cost to lowering, transactional
  apply/revert with region-local profitability (Sandbox pattern), and target
  profiles. First passes: constant folding/simplification, dead code, inlining
  candidate with interface keys, check elimination from proof-lite/contract
  facts, then vector/parallel plan selection over existing legal lowerings
  (D114/D115/D121). Every pass has isolated tests and must beat or match
  recorded LLVM-path timings on the benchmark corpus before being claimed.
  Exit: measured comparison table committed to `docs/benchmarks.md`; cost
  model thresholds backed by data; no runtime autotuner until static
  thresholds are measured.
- **S6 — Flip the default for native Linux x86-64 (decision gate).** A
  recorded decision makes the owned backend canonical for that target; LLVM
  becomes the optional/maintained backend for remaining targets and for
  regression comparison (GHC pattern), or stays as a fallback only until the
  second target/wasm story is decided. Update `octo-dev audit`, docs,
  snapshots, and CI to run both backends differentially; keep `--emit`
  textual LLVM IR stable. Exit: benchmark parity/superiority demonstrated,
  crash/fallback rate zero on the corpus, docs/decisions updated in the same
  change, old LLVM path still green in CI.
- **S7 — Self-grow: compiler in Octo, compiled by Octo's own backend.** Once
  the surface language is stable enough (D107 deliberately deferred
  self-hosting), port the runtime first, then compiler components (using
  D113-gated meta-levels to write passes in Octo), until the compiler is
  written in Octo and compiled by its own backend; stage0 (Rust bootstrap)
  → stage1 → stage2 differential artifacts and self-compilation tests (nCPU
  and OctoFlow show the viability of self-hosted compilers; Blood's
  single-binary workflow and query/incremental caching are the ergonomic
  target). Exit: stage1/stage2 equivalence on the corpus, reproducible
  bootstrap instructions, measured bootstrap time, and the owned backend
  compiling the compiler's own MIR → native.

### Non-negotiables during the transition

- **One default backend at a time; no dual semantics.** Two backends may exist
  only as differential targets under one MIR and one contract; observable
  behavior (traps, drop order, trace, ABI) is defined once and must match.
  The interpreter remains the reference oracle.
- **ABI and runtime stay exact.** C ABI (D016–D024) and pinned Rust ABI
  (D026–D028) are compatibility boundaries for the owned backend from S3 on;
  the `no_std` runtime archive and `parallel_map` runtime calls are linked
  exactly as today; wasm32 stays on the textual LLVM/wasm-ld path until a
  separate decision (D029).
- **Toolchain reuse before replacement.** Initially reuse the external
  assembler/linker/driver (Clang or system `as`/`ld`) as assembly/link
  backend while replacing LLVM IR/selection/optimization; own ELF/linker
  work is a later decision, not a prerequisite.
- **No banned shortcuts:** no Cranelift/JIT/LLVM C API bindings, no MLIR, no
  third-party backend dependency entering the workspace without a decision,
  no runtime code generation, no copied code from sibling repos (license
  check first), no unimplemented CLI flags in `--help`.
- **Target order follows measured need:** x86-64 Linux first (pinned CI host);
  aarch64/others only after S4/S6 and only with a decision; GPU/offload stays
  the separate V4 track.
- **Measure before claims:** compile-time, run-time, binary size, and
  bootstrap timings recorded per the benchmarks convention; no "replaces
  LLVM" claim before the S6 gate evidence exists.

### Documentation updates for this direction

Applied: `docs/forward-design.md` §3 gained the backend-ownership row; §11
records the owned-native-backend epic with the backend contract, S0–S7
staging, exit criteria, rejected alternatives, and open decision questions;
§10 gained the owned-backend dependency and traceability rows; `docs/plan.md`
item 7 records the long-horizon direction (not committed milestones). Decision recorded: D259 accepts the S1 backend contract/opt-in policy. Still
decision-gated: S2 promotion from scratch, S3 first target slice, and S6
default flip; `docs/handover.md`/`docs/design.md` update only with an
implemented slice.

## Three GPU directions: targeting, executing, and residency (2026-12-28)

The initiating ChatGPT talk separates three questions that must not be mixed.
This section records each distinction, maps the sibling evidence, and names
how Octo can explore it forward. All three remain research/design directions:
none authorizes syntax, IR, runtime, dependencies, or a roadmap commitment
without a recorded decision (D124/D125 protocol).

### The three categories and their test questions

| Category | Compiler executes on GPU? | Generates GPU code? | Parallel compiler algorithms? | Closest observed precedents |
| --- | --- | --- | --- | --- |
| **GPU-targeting compiler** (Octo compiles programs that run on a GPU; compiler itself runs on CPU) | No | Yes | CPU-side, limited | LLVM/MLIR, Triton, TVM; Rust `std::offload`; OctoFlow (SPIR-V builder) |
| **GPU-executing compiler** (Octo's own parsing/analysis/optimization passes run on GPU) | Partially/full | No requirement (Pareas targets RISC-V) | Yes, designed as data-parallel kernels | Pareas (Futhark front end/back end); Futhark as a prototyping vehicle |
| **GPU-resident compiler toolchain** (most of the pipeline runs on GPU, CPU only for host services) | Yes, typically the whole compiler | Optional | Hosting first; parallel algorithms not required | nCPU (GPU-hosted ARM64 machine running a self-hosting C compiler); Direct GPU Compilation (GPU as primary execution environment with host RPC) |

They are independent: a GPU-targeting compiler can be entirely CPU-executed
(LLVM is), a GPU-executing compiler need not target GPUs at all (Pareas), and
a GPU-resident toolchain can run an ordinary serial compiler on the GPU (nCPU
explicitly does not demonstrate parallel compiler optimization). Octo should
keep these three tracks separate from each other and from the S0–S7 owned
native backend ladder (which is CPU-hosted codegen replacing LLVM).

### Direction A — GPU-targeting compiler (compile programs to GPU code)

This is the only GPU direction that fits Octo's current architecture as a
future extension: it is a separate target/compilation pipeline, not a change
to how the compiler itself runs. It corresponds to the V4 track above and
would eventually be a second backend target beside the S-ladder native
backend, both implementing the same S1 backend contract.

**Sibling patterns.** Rust `std::offload` compiles one source in three passes
— host emits a manifest of monomorphized kernel roots, the device target is
compiled separately from that manifest, and the host embeds the device image
through an explicit offload runtime/linker wrapper. OctoFlow self-hosts a
compiler emitting SPIR-V from runtime IR builders (its runtime JIT part is
rejected for Octo). Futhark keeps per-target pipelines
(SOACS → GPU → GPUMem; Seq; MC) with device heuristics in tables and runtime
variant choice only from measured thresholds. The LLVM vectorization survey
adds the planning discipline: VPlan's Legal → Plan → Execute scenario model
with recipes that estimate cost and emit the same alternative, VP intrinsics'
mask + explicit vector length as an IR concept spanning several stages,
Sandbox IR's transactional save/revert with region-local profitability, and
SLP's split legality/cost/memory/reduction analyses.

**Own LLVM-vectorization-informed design.** Treat vectorization as a
semantics-based planning problem rather than a final backend pass: a dedicated
vectorization planning IR (design-only, in the V2 `Plan` family) that
represents alternatives — scalar, CPU SIMD, structured parallel, device —
with legality checked before planning, cost and lowering tied in one recipe,
and the chosen plan materialized last. Masks and explicit vector lengths are
decided once if predication is needed. Target heuristics (wave/block/tile
sizes, shared memory, divergence limits) live in target-profile tables, not
in core IR; device code versions are chosen by measured thresholds, never
unmeasured autotuning. An owned device backend would reuse the same backend
contract as the S-ladder, with the device path remaining an explicit,
separately compiled pipeline.

**Exploration ladder (design spikes only unless a decision says otherwise):**

- **GA0 — Device model note.** Decide what a device target would mean for
  Octo's present type subset: no floats exist yet, so int/bool-only device
  compute first; explicit memory/transfer model; kernel entry surface
  (existing top-level workers of `parallel_map`, D115/D121, are the only
  callable roots today); trap semantics; how module symbols, interface
  fingerprints, and cache keys (D110/D134/D135) include a device target and
  ABI; wasm stays untouched (D029). No syntax.
- **GA1 — Planning-only prototype for existing constructs.** Extend the
  V1/V2 legality and plan-recipe design so the alternatives for an existing
  `Vector[T,N]` (D114) or `parallel_map` (D115/D121) lowering are inspectable
  and costed; validate cost estimates against benchmarks before claiming
  anything. Exit: deterministic plan dumps and measured correlation.
- **GA2 — Offload-manifest prototype.** Following Rust offload, host
  compilation emits a manifest of monomorphized kernel roots from existing
  MIR; device compilation consumes only that manifest as a separate scoped
  pipeline; host embedding targets an explicit external runtime behind a
  decision (no new workspace dependency, no MLIR adoption). Exit: a
  scratch-only end-to-end compile path using a minimal synthetic kernel.
- **GA3 — First device experiment, gated.** One device target/runtime pair
  chosen by decision with pinned toolchain features (target/version gate
  like D108/D112); kernel code generated from device MIR text and assembled
  by the external toolchain; differential results against interpreter and
  CPU paths; record transfer and dispatch overhead alongside speedup. Float/
  tensor surface remains a separate decision.
- **GA4 — Surface adoption gate.** New syntax/types/kernels only after
  GA1–GA3 measurements justify them in a recorded decision; until then user
  programs stay on the CPU path.

**Guardrails:** no implicit GPU offload, no MLIR adoption, no new device
dependency or runtime without decision, no device memory in core semantics
before the decision, no claims from microbenchmarks alone, and never let the
device path bypass the shared ABI/target-profile checks.

### Direction B — GPU-executing compiler (Octo's passes use GPU compute)

Here the compiler itself is a heterogeneous data-processing system: the GPU
executes bulk passes over OCTO's IR/analysis data while the CPU keeps
orchestration, I/O, diagnostics, and incremental scheduling. This is the V5
scratch spike, not on the critical path. Representative precedents: Pareas
puts its parallel lexer (merge-table scan), LLP parser (bracket matching via
binary tree/radix sort), resolution/rewrite passes, and RISC-V backend in
Futhark, with a C++ host orchestrating stages through table I/O and cached
compiled kernels; Futhark is the recommended prototyping vehicle; nCPU is the
counterexample warning — running a compiler on a GPU does not make its
algorithms parallel; Direct GPU Compilation instead treats the GPU as the
application's execution platform.

**Own LLVM-vectorization-informed design.** Compiler passes are vectorizable
when they are bulk independent operations over flat data, not irregular
pointer graphs: data-oriented layouts (structure-of-arrays, compact integer
IDs, flat adjacency arrays, batched operations) are the analogue of LLVM's
dense vector forms and batch-wide legality checks. Start from passes that
look like batched dependence/liveness queries, which the CFG view already
models over integer-indexed blocks and locals (D130/D209; liveness D210;
move/drop availability D214) and which the planning layer needs anyway in
V1/V2 (dependence matrices, alias checks, reachability sets). Use a
work/span cost reasoning: dispatch and transfer overheads make small compiles
slower; benchmark cold, incremental, and large-batch builds separately. Keep
heuristics/target facts in tables, and make outputs scheduling-order
independent (sorted, canonical results).

**Exploration ladder:**

- **GB0 — Representation audit and single-pass flattening.** In `scratch/`,
  represent one existing analysis (start with CFG reachability/liveness or a
  batched declaration scan over `Program.functions`/`locals`, which are
  already Vec/index-based in `mir.rs`/`cfg.rs`) as flat SoA tables; measure
  CPU baseline and data sizes. Exit: correctness equal to the existing
  analysis, recorded table sizes and timings; no dependency.
- **GB1 — Parallel-algorithm prototype off the build.** Prototype one bulk
  pass in Futhark (or a scratch kernel language) against the real corpus;
  compare outputs exactly and measure speedup including data transfer.
  Exit: report that says whether the work/span cost can beat dispatch
  overhead; if not, stop (not a failure).
- **GB2 — Batch execution model.** Determine which compiler stages process
  independent functions/declarations and can be batched into one parallel
  pass; design deterministic scheduling and an inspectable trace; reuse
  content-addressed caching (D110/D134/D135) for kernel results. Exit:
  batched-vs-sequential measurements on cold/incremental/batch builds.
- **GB3 — Optional GPU kernel experiment, gated.** Only if GB1/GB2 show a
  clear speedup: select one platform/runtime and kernel path, add a feature/
  target gate and dependency decision, keep the CPU path canonical and
  deterministic, and ensure interpreter/LLVM output is unchanged. Exit:
  differential equality, measured end-to-end gain, and a defined fallback.
- **GB4 — Grow by measured hotspots only.** Repeat one pass at a time;
  never port the whole compiler; do not start with register allocation or
  sequential orchestration.

**Guardrails:** no GPU dependency in the default workspace/build; no
nondeterministic result ordering; no claims from kernel time that ignore
transfer/dispatch; keep LLVM as the codegen backend and the interpreter as
oracle; keep this track independent of GPU-targeting and of the S-ladder.

### Direction C — GPU-resident compiler toolchain (pipeline lives on GPU)

This is the most radical and furthest-away direction: most of Octo's compile
pipeline runs on GPU hardware, with a CPU host reduced to I/O, OS services,
or diagnostics. It would require amending architecture invariants and is not
part of the S0–S7 backend ladder; it is a separate research question.
Precedents: nCPU hosts a deterministic ARM64 machine in Metal with zero-copy
shared buffers, a GPU-side SVC buffer, a debugger/trace/watchpoints, a
content-addressed compile cache, and a ~4k-line self-hosting C compiler that
compiles itself on the GPU — demonstrating determinism, replay, and
self-host verification rather than parallel compilation speed. Direct GPU
Compilation treats the GPU as the primary execution environment for host
applications using a GPU-compatible C library and host RPC for services the
GPU cannot provide. OctoFlow is a self-hosted GPU language/VM, but its
runtime SPIR-V JIT stays rejected for Octo. Pareas supplies the evidence that
some compiler algorithms can be expressed as GPU kernels, and nCPU supplies
the hosting/determinism model.

**Own LLVM-vectorization-informed design.** A resident toolchain needs the
same three-part discipline as VPlan/Sandbox, applied to residency: pure
legality analysis, explicit plans/cost, and transactional execution with
replayable state, all held in flat GPU-resident tables. Plan search across
candidates is itself a parallel workload when plans are data rather than
host objects; target-profile and heuristic tables can live in host memory
and be uploaded once. Deterministic ordering, canonical output sorting, and
content-addressed caching are mandatory so results do not depend on GPU
thread scheduling.

**Exploration ladder:**

- **GC0 — Residency definition and boundary spec (design only).** Define what
  "resident" means: which stages run on GPU (lexing? resolution? CFG/
  proof-lite? codegen?), what stays host-side (filesystem, process/toolchain
  spawning, stdout/stderr, diagnostics transport, compile cache I/O), the
  RPC/host-service boundary, determinism/replay/trace requirements, and
  failure diagnostics. Compare with nCPU's host-SVC model and Direct GPU
  Compilation's host RPC. Exit: a design note with an explicit non-goal list;
  no code.
- **GC1 — Hosted-compiler feasibility spike in `scratch/`.** Demonstrate the
  smallest honest residency proof: either run a deterministic compiler
  interpreter/VM (an Octo-like subset compiler) on a GPU compute path, or
  run one Octo analysis as a GPU-resident loop with content-addressed cached
  artifacts; measure cold/warm/batch builds and transfer boundaries
  (zero-copy buffers where the platform allows, nCPU pattern). Exit:
  deterministic repeated outputs (byte-identical) across runs, a trace/
  replay artifact, and measured timings versus CPU.
- **GC2 — Residency economics.** Compare against the CPU baseline on the
  compile corpus, separating single-file latency, incremental builds, and
  large generated batches; identify which stages actually benefit from
  residency versus simple GPU-executing batches (Direction B) and whether
  host RPC/transfer costs dominate.
- **GC3 — Platform and hosting decision gate.** Choosing a platform/runtime
  (Metal/CUDA/OpenCL/Vulkan/etc.), the compiler's execution substrate, a
  CPU fallback policy, and any dependency is a recorded decision; until then
  all work stays scratch/demo. Unsupported features must fail with explicit
  diagnostics, never silently fall back to different semantics.
- **GC4 — Residency gate.** Ship only if GC2/GC3 show a concrete use case
  where residency beats the CPU-hosted pipeline; otherwise keep it as a
  research demo. Never make it the default or only path from this ladder,
  and never present it as an LLVM replacement claim.

**Guardrails:** no runtime JIT/code generation (one textual-LLVM/owned-
backend rule); no dual semantics or alternate interpreter; determinism and
replay are non-negotiable; no third-party GPU runtime/wrapper dependency
without a decision; keep the CPU pipeline canonical until the decision says
otherwise; keep GC separate from the `self-grown backend` ladder.

### Cross-direction summary

| Direction | Octo stance today | Next artifact | Gate | Main risk |
| --- | --- | --- | --- | --- |
| GPU-targeting (A) | Allowed as separate gated pipeline (V4); not started | GA0 device-model note + GA1 plan-recipe design | Recorded decision for any target/runtime/syntax; float/tensor decision first | Scope creep into core semantics; runtime/toolchain dependency; unmeasured performance claims |
| GPU-executing (B) | Scratch research spike only (V5) | GB0/GB1 one-pass SoA + Futhark prototype report | Dependency decision before anything enters the workspace; measured end-to-end gain | Dispatch/transfer overhead; small compile sizes; nondeterministic output |
| GPU-resident toolchain (C) | Far-horizon research only; not on roadmap | GC0 residency boundary spec; GC1 scratch feasibility demo | Decisions for platform, runtime, invariant change, and use case | Enormous platform/dependency cost; determinism; no proven benefit yet |

Shared enablers keep these tracks cheap to test without compromising Octo:
the existing index-based MIR/CFG representation (`mir.rs`, `cfg.rs`) is a
head start for flat-table experiments; plan/legality recipes from V1/V2 serve
both directions A/B/C; deterministic trace/diagnostic output and
content-addressed caching (D110/D134/D135) are prerequisites for B and C;
and the S0–S7 backend ladder provides the owned backend that a GPU-targeting
compiler would eventually target beside the native one. Priorities stay:
S0–S7 native backend ownership and V1–V3 planning first; A only after V2
measurements and a runtime decision; B only as a measured one-pass spike; C
only as a design/scratch research program.

## Research program — execution backlog (2026-12-28)

This is the persistent working plan for the research directions above. It is
design/research input only: no item authorizes syntax, semantics, ABI, CLI,
dependencies, or implementation without a recorded decision. Checked items
have durable artifacts in the repository; "next" marks the active frontier.
The canonical staging lives in `docs/forward-design.md` §11 (owned native
backend) and §12 (vectorization legality and planning), with roadmap summary
in `docs/plan.md`; this list is the execution order.

### P0 — Canonicalize and contract the owned backend (first slice)

- [x] **P0.1** Owned-native-backend epic in `docs/forward-design.md` §11:
      goals, non-goals, backend contract, S0–S7 staging, exit criteria,
      rejected alternatives, open decision questions.
- [x] **P0.2** Vectorization legality/planning epic in `docs/forward-design.md`
      §12: legality predicates, plan-recipe discipline, diagnostics, cost
      model, V0–V3 staging.
- [x] **P0.3** S1 backend-contract spec inside §11: typed-MIR boundary, ABI
      and symbol rules, trap/drop/eval-order invariance, runtime call targets,
      target/profile/cache-key rules, opt-in selection policy, differential
      oracle convention, machine-IR and first-target outline.
- [x] **P0.4** Differential harness specification inside §11 (interpreter vs
      LLVM path vs owned backend over existing fixture classes; comparison
      fields; coverage matrix convention; rejection diagnostics).
- [x] **P0.5** `docs/plan.md` roadmap item for the owned-backend ladder and
      vectorization planning (design-only, gated, not committed milestones).
- [x] **P0.6** Cross-epic dependency/traceability rows in
      `docs/forward-design.md` §10 and research-input row in §3.
- [x] **P0.7** S1 backend contract recorded as D259 (accepted design
      decision; `OCTO_BACKEND` opt-in policy, x86-64 first, machine-IR and
      cache rules settled). Verification data in D259; implementation still
      gated on S2/S3 slices.

### P1 — Source-level LLVM extraction and Octo planning design

- [x] **P1.1** First source-level extraction appended below (VPlan
      recipe/cost interfaces, legality query class and requirements, VP
      intrinsic declarative table, Sandbox IR tracker/callbacks and
      accept/revert threshold). Remaining depth: `VPlanVerifier.cpp`
      invariants, `VPlanTransforms`/construction, SLP split analysis APIs,
      region pass manager details.
- [x] **P1.2** Legality predicate catalogue draft appended below (candidates,
      type/shape, ownership/CFG, traps/effects, dependence/alias, pattern/
      custom-index, proof-lite evidence, deterministic output shape).
- [x] **P1.3** Plan-recipe data-model draft appended below (candidate key,
      alternative set, cost inputs with provenance, lowering ref, deterministic
      plan dump, transactional discipline, validation protocol).
- [x] **P1.4** Standalone V1 legality analyzer prototype promoted in
      `crates/compiler/src/legality.rs` by D263 (vector/`parallel_map`
      candidates, stable causes, deterministic render, 4 unit tests; unwired
      from CLI/pipeline) and extended by D264 (structured loop candidates,
      effect/control/trap/place-write/move-drop barriers, conservative
      loop-carried dependence, 10 unit tests total; still unwired), plus D265
      vector-typed unary/binary operator candidates (11 unit tests). D267 adds
      deterministic `octo-dev legality` transport. D269 adds CFG-derived
      natural loop regions (`loop_regions`/`LoopRegion`) with deterministic
      header liveness/move-state summaries, and D270 attaches proof-lite
      clause evidence with symbol/span/rule/unknown provenance plus the
      `octo-dev legality-evidence` transport, and D271 adds constant-predicate
      loop refinements (zero-trip skipping, single-iteration dependence
      suppression, constant branch folding) plus loop-region trip-count
      summaries (15 unit tests total).
- [x] **P1.5** Standalone V2 plan-recipe prototype promoted in
      `crates/compiler/src/plan.rs` by D265: deterministic in-memory
      `Plan`/`Recipe`/`CostInput`/`LoweringRef` dumps for legal vector and
      `parallel_map` findings over existing legal lowerings (`chosen` always
      none; 4 unit tests), with deterministic `octo-dev plans` transport added
      by D267. Structural cost inputs
      have provenance and a dated 2026-12-28 measurement baseline in
      `docs/benchmarks.md` (vector lane-count emit timing/IR-size direction;
      parallel context/count within noise), and by D272 with richer static
      cost inputs (`scalar_ops`/`result_kind`/`worker_arity`/
      `effective_workers`/`debug_info`) plus per-alternative runtime/artifact
      baselines; D273 records the design-only transactional apply/validate/
      score/revert model and gates implementation behind a future decision;
      D280 promotes a standalone transactional prototype (`optimizer.rs`) with
      atomic revert, validation/CFG checks, provenance/threshold-gated scoring,
      and `selection-disabled` kept; D281 adds Option/Result machine-IR types
      and completes C-ABI option/result classification and ownership tests;
      D282 adds Option/Result literal and exhaustive-match verification;
      D283 wires explicit `OCTO_BACKEND=owned` into native `build`/`run` with
      a backend-tagged owned executable cache and explicit no-fallback
      rejection diagnostics; D284 adds owned x86-64 `Str` values,
      `+`/`==`/`!=`/`len`/`print`/`clone`/`+=`/drop and value calls with the
      canonical `{ptr,len,owned}` ownership model and `parameter-mode` guard;
      D285 adds owned x86-64 Copy structs (1–3 `Int`/`Bool` fields) and
      `ref`/`mut ref` scalar/struct parameters and field operations; D286 adds
      scalar `.clone()` on locals/fields as Copy reads; D287 adds supported
      affine structs with a single `Str` field (packed ≤3-qword payload,
      owned transfer/drop, Str field reads), raising measured fixture
      coverage to 12/59 (`operator_compound_fallback` included); D288 adds
      owned fixed-width `Vector` values, lane places, vector operations,
      `print`/`len`, and vector-return calls via hidden sret, D289 adds
      unit-variant enum tags and `match`, and D290 adds Copy payload enums
      with match bindings and affine `Str`-field compound assignment, and
      D291 adds affine `Str`-field clone/assignment, and D292 adds structural
      tuples, nested tuple field places, recursive `Str`-element clone/drop,
      destructuring, and tuple matches, D293 adds affine `Str`-payload
      enums with recursive enum clone/drop and `Str` match bindings, and D294
      adds owned `List[Int]` locals/literals, `len`, `ForList`,
      `parallel_map`/context calls, and owned drops, and D295 adds `List[Int]`
      indexed reads and index place assignment with unsigned bounds checks
      and traps, and D296 adds owned `List[Int]` value parameters/call-argument
      ownership transfer and scalar `.clone()` on indexed elements, and D297
      adds variable-size struct frame-tail storage, `List[Int]` fields, and
      field-rooted list index reads, and D298 adds built-in `Option`/`Result`
      enum lowering and scalar `List[Bool]`, and D299 adds `ref`/`mut ref
      Str` parameters, and D300 adds `ref`/`mut ref List[Int]` parameters and
      `Swap` places, and D301 adds nested struct fields with recursive layout,
      composite literal fields, nested field assignment/compound assignment,
      and recursive drops, and D302 adds `List[Str]` literals/reads/writes/
      compound assignment/recursive drops and compound index place
      assignment, raising measured fixture coverage to 52/59, and D303 adds
      `List[Int]`/`List[Str]` returns via hidden sret and nested non-affine
      enum payload fields, raising measured fixture coverage to 53/59, and
      D304 adds frame-tail enum storage with tuple payload fields and tuple
      enum-pattern destructuring, raising measured fixture coverage to 54/59,
      and D305 adds non-affine struct list elements, hidden-sret wide struct
      returns, and affine struct clones, raising measured fixture coverage to
      55/59, and D306 adds wide struct scratch storage, by-reference
      `Str`/aggregate call arguments, struct place assignment, and list/
      nested struct clones, raising measured fixture coverage to 56/59, and
      D307 adds vectors as non-affine struct/list aggregates with lane place
      chains, vector indexing/field reads, lane swap/compound/clone, and
      elementwise vector compound assignment, raising measured fixture
      coverage to 59/59, and D308 adds deterministic seeded three-way
      differential fuzzing (`octo-dev differential-fuzz`).

### P2 — Machine IR and first-target design content

- [x] **P2.1** Machine-IR draft spec appended below: module/function/block/
      VReg model, typed checked ops and explicit trap/fallible edges,
      call/ABI placeholders, constants/data, textual syntax, verifier rules,
      S3/S4 coverage matrix, open S2 decision notes.
- [x] **P2.2** x86-64 SysV lowering outline draft appended below (ABI/runtime
      call boundary, instruction table, naive stack allocator, textual
      assembly via existing external toolchain, rejected-with-diagnostic
      states, open S3 questions).
- [x] **P2.3** Standalone S2 machine-IR model/printer/verifier
      promoted in `crates/compiler/src/machine_ir.rs` by D262 (unwired from
      pipeline; 6 unit tests), extended by D266 with `Str` and fixed-width
      vector types/ops, lane-bounds/checked-arithmetic trap rules, and the
      trapping-instruction-must-end-fallible-block verifier rule, and by D268
      with tuple/struct/enum/list types and ops, exhaustive `match`
      terminators with block-entry arm bindings, and `place ref` call modes
      (12 unit tests total; still unwired). D274 closes the S2 research
      prototype scope and keeps concrete target lowering (S3) and full
      export/ABI signature attributes (S4) as gated implementation slices in
      `docs/forward-design.md` §11. D275 adds the C/Rust export-signature
      attribute model to `machine_ir.rs`; D276 records the hybrid composition
      policy and adds the `octo-dev differential` comparator; D277 implements
      the standalone S3a owned x86-64 scalar subset (`x86_64.rs`) with
      clang-19 assembly/link execution, stable rejection diagnostics,
      differential parity evidence, and recorded measurements. D278 extends
      the scalar slice with `ForRange`, local compound assignment, scalar
      drops, runtime checks, and string-literal printing (5/59 `tests/run`
      coverage). LLVM remains the default and canonical pipeline backend, and
      full language coverage stays gated under S4.

### P3 — GPU direction depth artifacts (A/B/C)

- [x] **P3.A1** Direction A device-model draft appended below (int/bool subset,
      `parallel_map` roots and monomorphized manifest, buffer/transfer model,
      failure policy, target/cache identity, external runtime boundary,
      planning reuse, open GA0 questions).
- [x] **P3.A2** Direction A runtime/toolchain comparison notes appended
      below (LLVM offload/OpenMP, SPIR-V/Vulkan/OpenCL, PTX/CUDA, Metal,
      WebGPU; decision questions; no adoption).
- [x] **P3.B1** Spike run and results appended below: scratch SoA CFG
      liveness proxy, CPU reference vs OpenMP batch, exact checksum match;
      dispatch overhead dominates small/medium batches, only large synthetic
      batches scale (2.27x at 8192 functions/64 MiB); no Futhark/GPU toolchain
      installed, GPU kernel remains gated. Follow-up real-corpus sizes also
      recorded (402 files, 2,666 functions, 376,535 block-local cells total,
      max 153 blocks/186 locals per function) — Direction B provisionally
      closed as negative feasibility; revisit only on changed workload/profiling.
- [x] **P3.C1** Direction C residency boundary spec draft appended below
      (stage/host boundary, RPC surface, determinism/replay/trace, cache
      keys, failure diagnostics, platform survey, economics template,
      smallest honest GC1 demo scope).

### P4 — Evidence and measurement foundation

- [x] **P4.1** Corpus category map appended below (counts stay canonical in
      `docs/handover.md`); MIR-construct coverage matrix deferred to P2.1
      machine-IR spec.
- [x] **P4.2** Baseline harness re-run and dated table appended to
      `docs/benchmarks.md` (2026-12-28, fixture `examples/fib.octo`, 9
      samples) before any cost/backend-speed claim.
- [x] **P4.3** Remaining sibling source-reading appendix appended below
      (Rust offload internals, Zig Air/codegen, GHC Llvm/NCG, Futhark
      pipelines/backends, Pareas passes, nCPU docs, Blood, Ahsare).

Status rule: update these checkboxes and add the artifact reference in the
same change that lands the content; when a slice becomes implementation work,
it leaves this backlog and enters `docs/plan.md` with a recorded decision in
`docs/decisions.md`.

### P4.1 corpus map (first pass, 2026-12-28)

The canonical fixture counts live in `docs/handover.md`'s generated counts
block; do not duplicate them here. Category purposes for the future
three-way differential oracle and first-backend slice:

| Directory | Purpose | First-backend relevance |
| --- | --- | --- |
| `tests/ui` | UI diagnostics and exact LLVM IR snapshots | Negative diagnostics reuse; IR snapshots are LLVM-path only until an owned textual artifact exists |
| `tests/run` | Native compile/run goldens (stdout/stderr/exit) | Core behavioral parity corpus for S3/S4 |
| `tests/oracle` | Interpreter vs native differential behavior | Direct template for the three-way oracle; must stay green on every backend |
| `tests/trace` | Deterministic interpreter trace events | Trace parity contract; backend-independent |
| `tests/prove` | Proof-lite verdicts and check/strip behavior | Optimizer/check-elimination expectations (S5); must stay unchanged by backend work |
| `tests/interop`, `tests/rust_native`, `tests/rust_to_octo` | C/Rust ABI and linkage fixtures | ABI compatibility boundary from S3 onward |
| `tests/wasm` | Freestanding wasm32 textual path | Unchanged until a separate decision (D029) |
| `tests/strip`, `tests/test` | Check stripping and test-harness cases | Cover `--strip` behavior and `test` entry rules for the differential harness |

MIR-construct coverage for S3/S4 should be filled from `mir.rs` (types:
Int/Bool/Str/List/Option/Result/tuples/structs/enums/Vector; statements:
Assign, AssignPlace, CompoundAssign, Swap, Destructure, Drop, Check, etc.)
against fixture classes during the machine-IR spec work (P2.1); the
`tests/ui` snapshot set is the closest existing index of emitted constructs.

### P1.1 LLVM source-level extraction (first pass, 2026-12-28)

Fetched read-only from `llvm/llvm-project` `main` via
`raw.githubusercontent.com` (not kept in the workspace; no code copied).
Concrete interfaces observed:

- **VPlan recipes tie cost and execution in one class**
  (`llvm/lib/Transforms/Vectorize/VPlan.h`): `VPBlockBase` declares pure
  virtual `execute(VPTransformState *)` and
  `cost(ElementCount VF, VPCostContext &Ctx)`. `VPRecipeBase` declares pure
  virtual `execute(VPTransformState &)`, exposes `cost(ElementCount VF,
  VPCostContext &Ctx)` which delegates to virtual
  `computeCost(ElementCount VF, VPCostContext &Ctx)`. `VPlan` itself exposes
  `execute(VPTransformState *)` and `cost(ElementCount VF, VPCostContext &Ctx)`.
  Cost and lowering live on the same recipe object; `VPCostContext` carries
  target/cost-model context rather than the recipe reaching global state.
- **Legality is a separate query class with an explicit requirements object**
  (`llvm/include/llvm/Transforms/Vectorize/LoopVectorizationLegality.h`):
  `LoopVectorizationHints` encapsulates metadata hints (width, interleave,
  is-vectorized with undefined/disabled/enabled force kinds) and writes them
  back only when requested; `LoopVectorizationLegality` exposes
  `canVectorize(bool)`, `canVectorizeFPMath(bool)`,
  `canVectorizeLoopNestCFG`, `canVectorizeLoopCFG`, `canVectorizeInstrs`/
  `canVectorizeInstr`, `canVectorizeMemory`, `canVectorizeIndirectUnsafeDependences`,
  `canVectorizeWithIfConvert`, and `canVectorizeOuterLoop`. The comments note
  it currently handles innermost loop vectorization; outer-loop work is a todo.
  A `LoopVectorizationRequirements` companion records lazy bail-out reasons
  for remarks.
- **VP intrinsics are a central declarative table**
  (`llvm/include/llvm/IR/VPIntrinsics.def`): macros
  `BEGIN_REGISTER_VP_INTRINSIC(VPID, MASKPOS, EVLPOS)` and
  `BEGIN_REGISTER_VP_SDNODE(VPSD, LEGALPOS, TDNAME, MASKPOS, EVLPOS)` register
  each intrinsic with mask/EVL operand positions plus properties mapping to a
  functional intrinsic or ISD opcode (for example `vp_sdiv`, `vp_srem`,
  `vp_udiv`, `vp_urem` register mask position 2, EVL position 3). The header
  comment says the table is the central enumeration of VP intrinsics and
  should become the place for per-instruction comments.
- **Sandbox IR transactions use change callbacks and a tracker**
  (`llvm/include/llvm/SandboxIR/Context.h`): the context registers
  erase/create/move/set-use callbacks (bounded at 16 callbacks) and exposes
  `save()` / `revert(bool RevertAll)` delegating to an IR tracker.
- **Sandbox region profitability is a cost-threshold decision**
  (`llvm/lib/Transforms/Vectorize/SandboxVectorizer/Passes/TransactionAcceptOrRevert.cpp`):
  after region passes run, the scoreboard's `CostAfter - CostBefore` compared
  with `-Opts.sbvec_cost_threshold` decides accept (`Tracker.accept()`) versus
  revert (`getTracker().revert()`), with a TODO to print costs/write remarks.
  This confirms cost-before/after as the region-local accept criterion.

Octo design implications recorded for P1.2/P1.3: a legality query object that
returns requirements/causes without mutation (analogous to the legality
classes); recipe objects owning both cost inputs and lowering for each
alternative; a declarative op-property table if predication/masking is ever
adopted (mask/EVL positions and lowering mapping in one place); a deterministic
transaction/change log with region scoreboards and explicit threshold
decisions; and cost context passed explicitly from target profiles rather
than hidden globals. Upstream source URLs:
`https://github.com/llvm/llvm-project/blob/main/llvm/lib/Transforms/Vectorize/VPlan.h`,
`.../llvm/include/llvm/Transforms/Vectorize/LoopVectorizationLegality.h`,
`.../llvm/include/llvm/IR/VPIntrinsics.def`,
`.../llvm/include/llvm/SandboxIR/Context.h`,
`.../llvm/lib/Transforms/Vectorize/SandboxVectorizer/Passes/TransactionAcceptOrRevert.cpp`.

### P0.7 draft S1 decision text (recorded as D259 on 2026-12-28)

Title suggestion: "Opt-in owned native backend and backend contract". Scope:
allow an opt-in Octo-owned native backend alongside the textual LLVM backend,
implementing the §11 contract over typed MIR; LLVM remains default. Non-goals:
removing LLVM, changing language semantics, new CLI flags in `--help` before a
working slice, any new dependency/toolchain, wasm path changes, optimizer
claims, GPU. Invariants: one default backend, interpreter oracle, ABI
(D016–D024, D026–D028), trap/drop/eval-order invariance, cache keys include
backend identity, no copied sibling code. Stage effects to verify when
implemented: `mir.rs` unchanged input boundary, `abi.rs`/`target.rs` owner
rules, backend module naming, differential harness, determinism of textual
dumps, snapshot policy. Tests before acceptance: key/cache isolation tests and
the S0 boundary checks; S1 itself adds no semantics. Documentation updates on
acceptance: `docs/decisions.md` entry, `docs/design.md` backend/pipeline note,
`docs/handover.md` current state/pitfalls, `docs/plan.md` milestone outcome,
`docs/forward-design.md` direction status. Measurements: none claimed at S1;
record compile-loop baseline only when S2/S3 artifacts exist.

### P1.2 Octo legality predicate catalogue (draft, design-only)

Analysis-only, over typed MIR (`mir.rs`) and the derived CFG view (`cfg.rs`),
returning legal/rejected plus stable cause identifiers and explanations; no
mutation, no new language surface. Candidate classes and predicate groups,
grounded in existing constructs:

- **Candidates:** (a) explicit vector operations/lane places (`RValue::
  VectorLit/Splat/LaneExtract/LaneInsert/VectorSelect/VectorAny/VectorAll/
  VectorReduce*/VectorMin/Max/Reverse`, `Place::Lane` D114–D120); (b) a
  structured `parallel_map` row (`RValue::ParallelMap` with worker/count/
  context D115/D121); (c) loop-like CFG regions built from `Terminator::
  ForRange`/`ForList` header shapes and back edges (D130, D209), treating
  loop bodies as potential future widening targets even though no
  auto-vectorization is authorized.
- **Type/shape predicates:** element types (`Int`, `Bool`, later user
  types), lane count constants, fixed-width target feature availability from
  `target.rs` profiles, `Copy`/affine classification, aggregate layout and
  ABI boundaries (`abi.rs` classes), dynamic lane indices vs constant lane
  indices, vector results as values (not places; custom index results are
  values D128).
- **Ownership/borrow predicates:** use CFG liveness (D210) and move/drop
  state (D214): no moves inside candidate region unless fully contained and
  dropped in order; no drops of values live across the candidate boundary;
  borrowed params immutable unless later region decisions allow; affine
  locals must not be partially moved; check trap/drop ordering (D038, D039,
  D042, D043, D137, D046/D053/D079 operator dispatch paths) is preserved
  under any proposed width/chunk alternative.
- **Traps/effects predicates:** candidate region traps lower to canonical
  `trap::Trap` sites (`trap.rs`: overflow add/sub/mul/neg, div/rem zero and
  overflow, index/lane bounds, `ParallelCount`, contract/assert checks).
  Widening must not duplicate or skip a trap (e.g. lane bounds, array bounds,
  coupled check spans); printing (`RValue::Print`), calls (`RValue::Call`),
  `Check`, `Drop`, `ParallelMap`, and contract checks are side-effect
  barriers unless their effect rules are explicitly modeled. `Synchronous`
  evaluation of operand lists (`Init` vectors/list/tuple/struct/enum) and
  place index evaluation order (RHS before target indices D038/D043) must be
  preserved.
- **Dependence/alias predicates:** place chains (`Local`/`Field`/`Index`/
  `Lane`), list-element stores, and worker result slots. For `parallel_map`,
  result slots are disjoint by construction and workers are top-level
  functions over index/context args with no shared mutable state (D115/D121);
  candidate legal only if worker calls stay pure/thread-safe as currently
  modeled. For loop-like regions, require provable independence between
  `AssignPlace`/`CompoundAssign`/`Swap` writes and reads; unknown aliases
  reject with cause; remember D137 place refs evaluate once.
- **Pattern/match/custom-index predicates:** `Stmt::Match` arms (D207/D213),
  destructuring (D206/D249), custom-index desugaring (D128) are treated as
  control/data barriers unless proven side-effect-free in later decisions;
  guard expressions/clauses (`Check` / D217) are effects when they may trap.
- **Proof-lite evidence (optional, honest):** consume facts with provenance
  from `prove.rs` summaries/conditions (e.g. D250, D251, D252–D258 vector
  facts) only where a decision defines the hand-off format; unknown facts
  never make a candidate legal silently; budgets deterministic.
- **Output shape:** deterministic, ordered list of `Candidate { kind, span,
  status: Legal | Rejected, causes: [CauseId...] }`; cause identifiers are
  stable strings (decision decides whether they become diagnostic codes);
  snapshots compare the full ordered output. No transformer consumes V1
  results except future plan/optimizer slices by decision.

### P1.3 Plan-recipe data model (draft, design-only)

For a legal candidate, an inspectable alternative plan where each recipe ties
cost estimation to emission of an existing legal lowering.

- **Candidate key:** `(function symbol, span, kind, shape)` where shape names
  the current construct (e.g. `Vector` operation kind + elem type + lane
  count; `ParallelMap` worker/count/context presence; loop header shape from
  CFG with loop id). Deterministic key used for dump ordering and snapshot
  tests.
- **Alternative set (only existing lowerings):** `Scalar`/baseline form
  (current lowering), fixed-width vector shape/width alternatives where the
  target profile and MIR type support them, chunk/worker-count alternatives
  for `parallel_map` (bounded, deterministic), and later device alternatives
  from Direction A behind its own gate. No alternative may invent semantics
  not already present in MIR/interpreter behavior.
- **Recipe schema:** `Recipe { id, candidate_key, alternative, cost_inputs:
  CostInputs, lower: LoweringRef }`. `CostInputs` are measured/derived
  quantities with explicit provenance (lane count, trip/iteration count where
  statically known, operations count by kind, memory/place access count,
  predicted traps/checks, dispatch/transfer cost estimates for parallel
  forms, target profile fields from `target.rs`). `LoweringRef` names the
  exact existing lowering path/parameters so cost and emission cannot drift
  (VPlan recipe discipline). Cost is a function of `CostInputs` plus profile
  tables; any threshold or weight must have a recorded benchmark source
  before use.
- **Plan:** `Plan { candidate_key, alternatives: [Recipe], chosen: Option<
  AlternativeId>, evidence: EvidenceRefs }`; deterministic ordering; plan
  dump is inspectable text/snapshot only after a decision fixes format and
  transport (`octo-dev`/analysis-only command surface not yet decided).
- **Transactional discipline (future):** when an automatic transform is ever
  authorized, apply passes mutate a change log with save/accept/revert and a
  region scoreboard comparing before/after cost against a recorded threshold
  (Sandbox `TransactionAcceptOrRevert` pattern); V2 only models/validates
  costs and dumps plans, never mutates default output.
- **Validation protocol:** for each recipe type, a benchmark fixture pair
  (baseline lowering vs alternative) with measured compile time/run time/size
  recorded under `docs/benchmarks.md` before any declared win; cost
  correlation checked against those measurements; negative/unknown evidence
  keeps a plan unselected. No runtime autotuner until static thresholds are
  validated.

These drafts feed V1/V2 decisions and the S5 optimizer in
`docs/forward-design.md` §11–§12; they change no code and are not authorized
semantics.

### P2.1 Draft machine-IR specification (design-only, S2 input)

Scope: an inspectable, per-function machine IR owned by Octo that the first
native backend (S3 x86-64 Linux SysV) will lower from typed MIR. This is a
design draft for the S2 decision; no implementation is authorized. It
deliberately mirrors the existing typed-MIR/backend split (`llvm_ir/ir.rs`
model + `llvm_ir.rs` lowering) and keeps trap/drop/ABI decisions visible.

**Data model (per module):**

- `Module { name, types, functions, data, globals?, externs }` mirroring
  `mir::Program`: concrete structs/enums (`StructDef`/`EnumDef`), function
  table with `module` and stable `symbol` (D109), extern declarations, and
  string/data constants. No resolver/mono types: `Ty::Param`/`Ty::Generic`
  never appear (monomorphized concrete MIR only).
- `Function { symbol, params: [VReg], ret_ty, blocks: [Block], locals: [
  Ty ], source? }`. Each MIR `LocalId` maps deterministically to a VReg (or
  stack slot when address-taken); `ref`/`mut ref` params become pointer-like
  reference VRegs with `LocalKind::ParamRef { mutable }` metadata retained
  only for verification.
- `Block { id, insts, terminator }`; `VReg` ids are numeric and printed
  deterministically (`v0`, `v1`, ...). `BlockId` matches CFG block order
  (`cfg.rs`) where practical so liveness/dominance/move-state views (D130,
  D209, D210, D214) can be reused directly.
- **Instructions** are typed, three-address, and side-effect-explicit:
  `const`/`str.const`/`copy`/`move`/`clone`, `load`/`store` (local or place),
  `drop`, `unary`/`binary` checked ops, `cmp`, `select`, `call`, `print`,
  `len`, aggregate/vector ops, `place.compute`, and `check`. Every op that can
  trap carries an explicit trap edge (see below) rather than an implicit
  signal; operator-overloaded calls remain ordinary `call`s after MIR
  desugaring (D037–D053/D079/D128/D137).
- **Vector ops** mirror the MIR rvalues: `vlit`, `splat`, `lane.extract`
  (bounds trap `LaneOutOfBounds` at the lane span), `lane.insert`,
  `vselect`, `vany`, `vall`, `vreduce.add/min/max` (add overflow trap),
  `vmin/vmax`, `vreverse`; fixed width is encoded in the type/op (D114–D120).
- **Control flow:** block terminators `jump(block)`, `branch(cond, then,
  else)`, `match(scrutinee, ty, arms)` (variant dispatch, D207/D213),
  `fallible { next, trap }` for a single potentially trapping instruction
  (mirroring `cfg::Terminator::Fallible`), `check { pass, fail }`,
  `for_range`/`for_list` header shapes or explicit lowered loop blocks (S2
  should keep a canonical form matching CFG loops for analysis), `return`,
  `break`/`continue` targets, and `trap [kind@span ...]` (canonical
  `trap::Trap` descriptions retained for diagnostics/tests).
- **ABI placeholders:** `call` instructions name either an internal symbol,
  an `extern` symbol, or a backend runtime symbol; argument forms retain
  MIR `CallArg` distinction (`value`, `owned`, `ref { mutable }`,
  `place_ref { place, mutable }`), with ABI classification performed only by
  `abi.rs` (C ABI D016–D024, pinned Rust ABI D026–D028) during lowering, not
  in the machine IR itself. Export wrappers and `main`/test entry symbols
  follow D109/D110 naming.
- **Runtime/data:** `str.const` and aggregate constants are module data
  entries with deterministic ordering; runtime archive symbols
  (`octo_parallel_map`, `octo_parallel_map_ctx`) are normal externs in the
  `parallel_map` lowering; allocation/printing call targets are recorded as
  explicit calls so the backend never invents hidden runtime behavior.
- **Textual syntax:** line-oriented, deterministic, printable and
  snapshot-testable (inspired by textual LLVM IR discipline D108 and Blood's
  inspectable artifacts): `func @symbol(v0: i64, ...) -> T { bb0: ... }`,
  `v3 = add.checked i64 v1, v2  ; trap OverflowAdd @src:line:col`, explicit
  `trap ...` terminators and `fallible` edges, comments only for diagnostics
  metadata. No unstable hash/pointer ordering.

**Verifier rules (S2 must test all):**

1. Every VReg is defined exactly once, in a dominating position (or is a
   parameter/constant); every use is typed and defined.
2. Types are concrete; `Str`/`List`/`Option`/`Result`/aggregate layout rules
   agree with `abi.rs`/type definitions; vector lane counts are constants.
3. Every terminator has valid targets; `fallible` trap blocks contain the
   matching canonical trap site(s); `check` fail blocks match their check.
4. Move/drop discipline is acyclic along MIR order: no use after move/drop
   without a redefinition; every moved/owned local has a drop on every exit
   path as MIR guarantees (D038–D043); copy vs affine types respected.
5. Place chains are well-typed; `place_ref`/`lane`/`bounds` instructions
   carry the original span used by trap diagnostics.
6. Calls match declared signatures/ABI modes; `extern`/export attributes
   match interface metadata; no hidden globals.
7. `match` arms are ordered/deterministic and exhaustive per MIR lowering
   (D207/D213), with explicit binding VRegs.
8. Deterministic textual printing: same input -> byte-identical dump.

**Per-stage MIR coverage matrix (first backend slices):**

| Stage | MIR constructs covered | Must reject with diagnostic |
| --- | --- | --- |
| S3a | Int/Bool scalars, checked `+ - * / %`, unary neg/not, comparisons/logic, `Assign`, `If`, `Loop`, `ForRange` basics, `Return`, `Break`/`Continue`, source-located traps | `Str`, lists/aggregates, `Match`, calls to non-runtime, vectors, `Check`, `parallel_map`, `ForList` (until S4) |
| S3b | `Callee::Function` internal calls (entry module), `main`/tests entry, `CallArg::Value`/simple `Ref`/`Owned` for scalars, `Drop` of copy types, `AssignPlace` on locals | cross-module symbols, C/Rust ABI externs, struct fields, owned/drop values |
| S3c | structs/tuples layout + field places, `Swap`, `CompoundAssign`, `Destructure` (tuple patterns), `Check` (contract/assert), `ForList` on literal/indexed lists with bounds traps | enums/match, Option/Result, Str/list runtime, vectors, `PlaceRef`, `parallel_map` |
| S4 | Str/List/Option/Result/enums/match/custom-index/operator dispatch after MIR, generics via monomorphization, modules/multi-module symbols, ABI interop fixtures, vectors (D114–D120), `parallel_map` runtime calls, trace parity | unsupported target/features or unmodeled constructs (never silent wrong code) |

**Notes for S2 decision:** verify whether the machine IR keeps a structured
loop/for form or lowers to explicit blocks; whether each trap site is a block
terminator (`fallible`) or an attached trap edge; whether debug/source spans
live in a side table rather than printed syntax; and how backend identity
joins cache keys (D110/D134/D135). Nothing here is authorized until the S1/S2
decisions; the existing textual LLVM backend and MIR/interpreter behavior are
unchanged.

### P2.2 Draft x86-64 Linux SysV lowering outline (design-only, S3 input)

Target: Linux x86-64 System V ABI, matching the pinned host/CI target; no
CPU extension assumptions beyond baseline x86-64 in the first slice. The
machine IR stays target-neutral; this lowering table is target-specific and
selectable from `target.rs` profiles. Output is textual assembly first,
assembled/linked through the existing external toolchain driver before any
object-emitter or linker ownership.

**ABI boundary (must match existing C/Rust ABI behavior):**

- Integer arguments `rdi, rsi, rdx, rcx, r8, r9`; return `rax`; stack
  16-byte aligned at call boundaries; callee-saved `rbx, rbp, r12–r15`
  preserved by prologue/epilogue. Bool values follow the C ABI
  `zeroext i1` convention (`al`/`u8` with upper bits zero) as classified in
  `abi.rs`; Int is 64-bit.
- Aggregate/Str/List/Option/Result classification comes only from `abi.rs`
  and must match LLVM's emitted ABI for interop fixtures (`tests/interop`,
  `tests/rust_native`, `tests/rust_to_octo`); where LLVM uses an `sret`
  hidden pointer or flattened fields, the owned backend mirrors it and the
  differential harness checks C/Rust call compatibility. Rust ABI (D026–D028)
  and C ABI (D016–D024) stay distinct classifications.
- Runtime symbols are ordinary extern calls with the existing signatures:
  `@octo_abort(ptr, len) -> !`, `@octo_print`, `@octo_print_int`,
  `@octo_print_bool`, `@octo_print_vector`, `@octo_alloc`, `@octo_free`,
  `@octo_str_*`, `@octo_parallel_map*` (worker function pointer + count +
  optional context as emitted today), and `@octo_runtime_finish` at normal
  program exit. Per-type `octo_drop_<key>`/`octo_clone_<key>` helper
  generation must reproduce the LLVM path's semantics and internal linkage;
  owned-backend lowering can start by calling runtime/helper sequences with
  identical behavior rather than re-deriving drop order.

**Instruction lowering table (first slice):**

| Machine-IR op | x86-64 lowering |
| --- | --- |
| `const` (Int/Bool) | `movabs`/`mov` immediate to slot/reg |
| `copy`/`move` scalar | register/slot move |
| checked add/sub/mul | `add`/`sub`/`imul` + `jo` to `octo_abort` trap block (`OverflowAdd/Sub/Mul`) |
| checked neg | `neg` + `jo` (`OverflowNeg`) |
| div/rem | check divisor zero (`test`/`jz` -> `DivByZero`/`RemByZero`), check `INT64_MIN / -1` (`cmp`/`je` -> `OverflowDiv`/`OverflowRem`), then `cqo`/`idiv` |
| comparisons/logic | `cmp` + `setcc`/`movzx`; short-circuit forms branch as MIR lowering orders them; bool `not` XOR/select |
| branch/loop/for-range/for-list | labels + `cmp`/`jcc`/`jmp`, matching CFG block order and `loop_id` metadata; break/continue target blocks explicit |
| locals/places | each address-taken local or place base gets stack slot; `lea` base + scaled index + field offset; list index bounds check before access (`IndexOutOfBounds` at bracket span); vector lane bounds (`LaneOutOfBounds` at lane span) |
| calls | SysV register/stack argument marshaling, aligned stack, direct `call symbol`; internal, extern, export-wrapper, and runtime symbols all explicit; `CallArg::Ref` passes slot/place address; `PlaceRef` computed once before call as MIR specifies (D137) |
| drops/clones | call generated `octo_drop_<key>`/`octo_clone_<key>` or inline copy for Copy types exactly matching MIR `Stmt::Drop`/`RValue::Clone` semantics |
| lists/strings/aggregates/vectors | runtime helper calls (`octo_alloc`, `octo_str_*`, print helpers) and aggregate loads/stores mirroring existing layout rules in `llvm_ir.rs`; vectors use SIMD registers/stack slots or runtime helpers per D114–D120 semantics; exact layout to be frozen by S3 differential tests |
| traps/checks | call `@octo_abort` with the canonical `Trap::message` bytes in module data (exact text/exit parity with interpreter/LLVM path); contract/assert fail branch mirrors `Check` lowering |
| match/destructure | variant tag load + branch table/compare chain; arm binding slots; D206/D207/D213 binding order |

**Allocator and code shape (S3 simplicity):**

- Naive first strategy: every VReg gets one stack slot; fixed scratch
  registers (`rax, rcx, rdx, r10, r11`), loads before use/stores after def;
  prologue/epilogue saves callee-saved registers used by runtime calls.
  Correctness and inspectability precede optimization; S5 later adds passes
  under the §12 plan/recipe discipline with measurements.
- Deterministic assembly printing (stable label numbering, stable data
  ordering) for snapshots; function symbols follow D109 (`octo_fn_*`,
  module mangling, entry `main`, export wrappers, test entries).
- Rejected-with-diagnostic states at S3 boundaries: any machine-IR construct
  not yet lowered produces an explicit compile-time error naming the
  construct and span; no fallback to LLVM silently and no stub codegen.

**Validation and open S3 questions:** assemble/link via the existing driver
invocation so Clang/runtime archive identity and cache rules still apply;
differential fixtures compare stdout/stderr/exit and trap text; disassembly
inspection is a debugging aid, not a semantic oracle. Open: exact aggregate
ABI mirroring tests to add first; whether trap messages use one module data
blob per function or shared strings; whether S3 emits assembly via the driver
to a temporary `.s` or adds an object path; how `octo_runtime_finish` is
invoked on all exit paths for parity with LLVM emission.

### P3.A1 Draft Direction A device-model note (design-only, GA0 input)

Scope: what a GPU-targeting pipeline would mean for Octo without adopting a
device runtime, syntax, or dependency. The device pipeline is a separate
compilation pipeline beside the owned native backend, sharing the S1 backend
contract and cache-key rules; no device syntax or semantics are authorized.

- **Initial value subset:** `Int`/`Bool` scalars, `Vector[Int|Bool, N]`
  operations, and the existing structured `parallel_map` worker shapes over
  index/context arguments (D114–D121). Floats/tensors, strings/printing,
  contracts/assert checks, dynamic allocation, closures, and arbitrary
  recursion are explicitly out of the first model (rejected with diagnostics);
  floats/tensors are their own decision (IEEE semantics, interpreter/report,
  ABI, proof-lite treatment first).
- **Kernel roots:** top-level `parallel_map` worker functions with
  `(Int) -> Int` or `(Int, Int) -> Int` signatures are the only candidate
  roots until a decision adds more. The host compilation emits a
  **monomorphized root manifest** (symbol, parameter types, launch shape,
  target profile) after mono/borrow; a separate device-compilation pass
  consumes only that manifest as its input (Rust `std::offload` shape), never
  the whole program, and produces a device image/module artifact keyed in the
  cache.
- **Execution/memory model:** linear global index derived from launch
  dimensions; explicit read-only input buffers and output slots; explicit
  host↔device transfer boundary with synchronous copy semantics initially
  (no implicit migration, no zero-copy promise, no host pointers in device
  code). Buffer length is passed with the buffer; out-of-range indices trap
  or fail deterministically according to a recorded policy (no partial
  silently-corrupted output). `Vector` lane operations map to lane-wise
  scalar/SIMD-capable device ops without changing their existing semantics.
- **Failure/trap policy:** device-side trap/error handling must be defined
  before any surface lands (deterministic error propagation to host,
  no detached asynchronous failure); printing and contract check messages do
  not exist on device in the first model and are rejected at compile time.
- **Target/profile/cache identity:** add a device target descriptor/version
  plus runtime/toolchain identity to target/profile metadata and cache keys
  (alongside backend identity and module interface fingerprints D110/D134/
  D135); the same program compiled for CPU vs device never shares object or
  executable cache entries. `llvm_version.rs`-style feature gating applies if
  the device path ever uses textual LLVM/offload tooling.
- **External runtime boundary:** embedding/launching a device image requires
  an explicit external runtime/FFI or backend decision, pinned toolchain
  versions, and a recorded dependency policy; no third-party GPU crate enters
  the workspace beforehand. Candidate backends (SPIR-V/Vulkan/OpenCL,
  PTX/CUDA, Metal, LLVM offload tooling) are evaluated read-only in a
  comparison table; OctoFlow-style runtime SPIR-V JIT remains rejected
  (one-backend/no-JIT rule D107/D108 unless a new decision overturns it).
- **Planning reuse:** candidate alternatives (scalar/CPU SIMD/structured
  parallel/device) follow the §12 legality → plan-recipe model; device
  heuristics (block/wave/tile sizes, shared-memory limits, divergence
  constraints) live in target-profile tables, and runtime variant selection
  only after measured thresholds. GA1 starts with planning dumps over
  existing `Vector`/`parallel_map` lowerings, not code generation.

Open GA0 questions for a later decision: which device runtime/toolchain is
first, whether the device artifact is integrated through an offload manifest
only or a full separate target, exact buffer ownership/transfer API (if any
surface exists), and how `tests/run`/`tests/oracle` semantics extend to
device execution without an interpreter implementation.

### P3.B1 Direction B spike prerequisites (checked 2026-12-28)

Host toolchain check: no Futhark compiler (`futhark*`) is installed on this
host (PATH and `/usr/bin` checked). The spike therefore starts with the
CPU-reference/SoA measurement step (flatten one `cfg.rs` analysis, e.g.
liveness/move-state over integer-indexed blocks/locals) and a pure-C or
scratch harness prototype; adding a Futhark/CUDA/Metal/OpenCL toolchain
requires its own decision before any dependency enters the workspace. Do not
start with lexer/parser or register allocation; require scheduling-order
independent output and cold/incremental/batch timings against the CPU path.

### P3.C1 Draft Direction C residency boundary spec (design-only, GC0 input)

Scope: define what "GPU-resident compiler toolchain" could mean for Octo
without adopting a platform, runtime, or invariant change. Precedent facts
checked read-only: nCPU's `docs/gpu/compilation_pipeline.md` describes a
Metal-hosted ARM64 machine running a self-hosting C compiler with a
content-addressed `CompileCache` (`~/.ncpu/compile_cache/`) and an NCCD
binary format instead of ELF for GPU memory; its `docs/gpu/
rust_metal_kernel.md` reports self-compile timing differences between
GPU-hosted and other runs; Pareas demonstrates compiler stages expressed as
parallel kernels with host orchestration; Direct GPU Compilation treats the
GPU as the primary execution environment with host RPC for missing services.
None of these is an adopted dependency or benchmark for Octo.

**Stage boundary (proposed):** resident candidates are bulk, CPU-independent
stages over already-flat data: lexing/token tables, declaration-level
resolution batches, CFG/liveness/move-state dataflow over functions, and
plan/optimizer batch evaluation. Host-resident by default: filesystem and
process I/O, manifest/cache file management, toolchain spawning (assembler/
linker/Clang), diagnostics formatting/transport to CLI, test harness,
interpreter oracle runs, and anything requiring OS signals or sockets. A
stage is moved only with explicit host↔device interface and deterministic
output ordering; no resident stage changes observable language semantics.

**Host services / RPC boundary:** define a minimal synchronous host IPC
surface (read file/manifest and write artifact, fetch runtime/interface
metadata, report diagnostics/progress, abort/cancel) with typed request/
response records; no network assumptions, no host filesystem calls from
device kernels, no dynamic loading. Failure of a host service is an explicit
diagnostic, never a silent CPU fallback with different semantics.

**Determinism, replay, and trace:** every resident compilation must be
byte-identical across runs for the same inputs (canonical sorting of
tables/output, deterministic reductions/order, fixed schedule-independent
results); a replayable trace of stage inputs/outputs and cache digests must
exist for debugging (nCPU debugger/trace precedent); nondeterministic
scheduling may change timing but never output. Interpreter and LLVM outputs
remain the oracle regardless of where a pass ran.

**Cache keys and artifacts:** content-addressed results include input source
digests, module interface fingerprints (D110/D134/D135), backend/resident
implementation identity, target/profile, runtime/toolchain version, and
scheduling-affecting parameters; cache directories/artifact paths follow the
existing `OCTO_CACHE` controls; cache is functional/immutable so parallel
writers cannot tear entries. Artifact format for resident stages must be
versioned and readable by CPU tooling for inspection.

**Failure diagnostics:** unsupported stages/ops/platform limits fail before
execution with an explicit message naming the stage/construct; device-side
errors propagate synchronously to the host CLI with source locations; no
partial silent outputs; resource limits (buffer sizes, dispatch counts,
compile budgets) are deterministic declared limits.

**Platform survey (read-only candidates, no choice yet):** Metal (nCPU
precedent, Apple-only), CUDA/PTX (NVIDIA, with LLVM offload tooling
precedent), OpenCL/SPIR-V and Vulkan compute (OctoFlow/SPIR-V and Futhark
OpenCL/HIP precedents), WebGPU/WGSL (Futhark `CWebGPU` backend exists as a
research target), and CPU fallback. Each candidate requires its own
platform/runtime/version/dependency decision and capability probe; no
third-party crate enters the workspace beforehand.

**Economics template:** measure per stage on cold builds, incremental builds,
and large generated batches: CPU baseline, data marshaling/transfer cost,
kernel/dispatch cost, total wall time, determinism check, and memory
footprint. Require a concrete use case where residency beats the CPU-hosted
pipeline and Direction B batch execution; otherwise keep the research demo
and close the track. No budgets or speedup claims before measured baselines.

**Smallest honest GC1 demo scope:** one deterministic stage (for example a
batched CFG/liveness or declaration scan over flat tables) running on a
host-compatible GPU path with synchronous host RPC for inputs/outputs/report,
replayed byte-identically across runs, with a trace file and measured timing
vs CPU. No compiler integration, no default path change, no new workspace
dependency; any extension of scope requires GC3 platform/runtime/invariant
decisions.

### P3.A2 Direction A runtime/toolchain comparison notes (read-only)

No runtime or dependency is chosen; this table only records what the sibling
sources show and what a GA0/GA3 decision must settle. Verify exact
licenses/versions before any reuse.

| Candidate path | Precedent observed in siblings | Likely artifact/interface shape | Decision questions before adoption |
| --- | --- | --- | --- |
| LLVM offload + OpenMP runtime | Rust `std::offload` three-pass manifest → device → host embed using OpenMP offload runtime and LLVM tooling; works with amdgcn/nvptx targets | Host manifest of monomorphized roots; separate device compile; host embeds image; runtime call/AOT | Adds LLVM/offload toolchain dependency and version gate; `llvm_version.rs` extension; target list; runtime archive/linking |
| SPIR-V + Vulkan/OpenCL compute | OctoFlow emits SPIR-V bytecode via an IR builder; Futhark has OpenCL/HIP/WebGPU codegen backends | Device module artifact + runtime command/pipeline setup + buffer upload/download | SPIR-V toolchain availability; driver/runtime dependency; validation; deterministic copy semantics; no runtime JIT |
| PTX/CUDA | Futhark CUDA backend; Rust offload amdgcn/nvptx device compile precedent | Textual/LLVM-like device module + CUDA runtime | Vendor-only runtime; toolchain/version pinning; sync copy default; no host pointers |
| Metal | nCPU hosts an ARM64 machine and self-hosting compiler in Metal shaders | Apple-only compute shader/command queue runtime | Platform lock-in; not Linux CI compatible for default; research-only unless a decision says otherwise |
| WebGPU/WGSL | Futhark `CWebGPU.hs` research backend exists | Browser/WebGPU compute pipeline | Async/validation model; not first native choice; separate decision |

GA3 decision must pin: first runtime/toolchain and version floor; artifact
format and embedding path; buffer/transfer API (or absence); error/trap
propagation; cache-key versioning; what remains unsupported/rejected; and
measured comparison including transfer/dispatch overhead (not just kernel
time). Direction A remains gated behind V2 planning measurements and its own
runtime/backend decision; no syntax/dependency is implied here.

### P4.3 Remaining sibling source-reading appendix (2026-12-28)

Read-only review; no source copied; licenses to check before any reuse.

- **Rust `std::offload`** (`rust/src/doc/rustc-dev-guide/src/offload/
  {usage,internals,installation,contributing}.md`): internals describe a
  "single-source, three-pass compilation" — host pass writes a manifest of
  every `#[offload_kernel]` instance with concrete generic arguments; device
  pass (`nvptx64`, `amdgcn-amd-amdhsa`, future intel) reads the manifest via
  `-Zoffload=Device=<manifest>` and adds those instances as monomorphization
  roots; host pass emits OpenMP offload runtime calls, uses type-system
  ownership to decide move-to/from/both for kernel arguments, and loads
  device artifacts. Device compilation recompiles kernels (does not yet use
  the query system). `core::offload::Region` is a host handle to a contiguous
  memory region partitioned across execution units; `offload!` calls
  `check_launch`; only `Region` passed by value can be mapped like slices,
  and nested regions are rejected during type checking.
- **Zig** (`zig/src/Air.zig`, `zig/src/codegen/*`): `Air` is per-function
  analyzed IR produced by Sema and consumed by codegen; data is a
  `MultiArrayList(Inst)` with `tag`/`data` plus an `extra` `u32` index array
  (SoA-friendly layout); exposes `Air/Legalize.zig`, `Air/Liveness.zig`,
  `Air/Print.zig`, `Air/Verify.zig`; backends exist for x86_64, aarch64,
  arm, riscv64, wasm, spirv, llvm, c. Confirms per-target codegen and
  explicit verify/legalize/liveness as first-class passes.
- **GHC** (`ghc/compiler/GHC/Llvm/Syntax.hs`, `Ppr.hs`, `Types.hs`,
  `MetaData.hs`; `ghc/compiler/GHC/CmmToAsm/`): typed LLVM module model
  (`LlvmModule`, `LlvmFunction`, `LlvmBlock`, `LlvmStatement`, `LlvmExpression`,
  atomic ordering/op types) with a separate pretty-printer module; native
  code generator directories (`CmmToAsm/AArch64`, `CFG`, `BlockLayout`,
  `Dwarf`) alongside the optional LLVM backend. Confirms typed builder/printer
  boundary and own-codegen-with-optional-LLVM pattern.
- **Futhark** (`futhark/src/Futhark/Passes.hs`, `CodeGen/Backends/*`,
  `CodeGen/OpenCL/Heuristics.hs`): typed pass pipelines `standardPipeline :
  Pipeline SOACS SOACS`, `gpuPipeline :: Pipeline SOACS GPU`,
  `gpumemPipeline :: Pipeline SOACS GPUMem`, `seqPipeline`,
  `mcPipeline`; backends include CUDA, OpenCL, HIP, WebGPU, multicore
  C/ISPC/WASM, Python, sequential C; OpenCL heuristics table module exists.
  Confirms representation-changing per-target pipelines and heuristic tables.
- **Pareas** (`pareas/src/compiler/frontend.fut` 159 lines, `backend.fut`,
  `passes/{ids,reorder,symbol_resolution,tokenize,type_resolution,util,...}.fut`,
  ~6.1k Futhark lines total): parallel compiler passes (tokenize,
  symbol/type resolution, reorder, ids) in Futhark with C++ host
  (`main.cpp`, `frontend.cpp`, `backend.cpp`). Confirms table-shaped parallel
  passes + host orchestration, and the scale mismatch with Octo's full
  compiler.
- **nCPU** (`nCPU/docs/gpu/compilation_pipeline.md`, `docs/gpu/
  rust_metal_kernel.md`, `docs/architecture/HERO_THESIS.md`): GPU-hosted ARM64
  emulator (~1.9M IPS claim), self-hosting `cc.c` compiled by host GCC to
  stage0 then run on Metal; `CompileCache` at `~/.ncpu/compile_cache/` skips
  recompilation; NCCD binary format used because GPU filesystem lacks
  `lseek` for ELF section patching; docs mention self-compile timing rows.
  Treat neural/JEPA and performance claims as project assertions, not
  verified measurements. Relevant pattern: deterministic GPU hosting +
  content-addressed compile cache + replay/debug tooling.
- **Blood** (`blood/compiler/{bir,check,codegen,comptime,derive,drive,emit,
  llvm,cfg,prove,...}`): self-hosting pipeline with BIR/check/codegen and
  separate `llvm` emitter; earlier research notes record its textual LLVM IR
  + Clang strategy, query/store incremental checks, contracts, and
  measurement-first engineering rules.
- **Ahsare** (`ahsare/docs/DESIGN_V15.md`; earlier notes): `ahsare prove`
  returns `proved` / `FAILED` / `open` per function with concrete
  counterexamples and check stripping for proved lines; notes explicitly say
  unproved lines stay run-time checks and recursion termination is outside
  the claim. Confirms honest verdict vocabulary and proof-driven check
  removal as the model for Octo's S5 optimizer.

### Remaining backlog next actions after this pass

All research/design backlog items are complete (D274 closes the S2
research-prototype scope; P1/V1/V2 prototype and design tails are complete).
Remaining work is gated future implementation: S3–S7 owned-backend slices in
`docs/forward-design.md` §11, GPU Directions A/C under D261, and any P3.B1
revisit only if workload scale or toolchain changes (V3 is closed as a
deliberate deferral by D279 with explicit revisit triggers). Direction B is provisionally closed as a negative
feasibility result based on real corpus sizes and proxy timings; Direction
A/C remain design-only pending their decisions. D259–D274 record the
S1/planning/GPU-gate decisions, the standalone S2/V1/V2 prototype slices, the
devtool inspection transport, the CFG loop-region slice, the proof-lite
evidence slice, the loop-predicate refinement slice, the V2 cost-input/
measurement baseline, the transactional apply/revert design, the
S2-scope/S3-S4 gating decision, the D275 export-signature model, the D276
hybrid policy and differential tooling, the D277 first x86-64 scalar slice,
the D278 scalar control-flow/check/string-literal extension; D279 closes the
V3 predication/EVL research gate as a deliberate deferral with explicit
revisit triggers; D280 promotes the standalone S5 transaction prototype;
D281 extends the machine-IR/ABI Option/Result signature model, D282 adds
Option/Result literal/match verification, D283 wires opt-in
`OCTO_BACKEND=owned` into native `build`/`run` with backend-tagged caching and
no-fallback errors, D284 extends the owned subset with `Str` ownership
values, string operations, and internal value calls, and D285 adds Copy
struct values plus `ref`/`mut ref` scalar/struct parameter and field support,
D286 models scalar Copy `.clone()` on locals/fields, D287 adds affine
single-`Str`-field structs with ownership, D288 adds owned fixed-width
vector values and lane places, D289 adds unit-variant enums and `match`, and
D290 adds Copy payload enums with match bindings and affine `Str`-field
compound assignment, D291 adds affine `Str`-field clone/assignment, D292
adds structural tuples, destructuring, and tuple pattern/guard matches,
D293 adds affine `Str`-payload enums with recursive enum clone/drop and
`Str` match bindings, D294 adds owned `List[Int]` locals/literals,
`len`, `ForList`, `parallel_map`/context calls, and owned drops, and D295
adds `List[Int]` indexed reads and index place assignment with unsigned
bounds checks and traps, and D296 adds owned `List[Int]` value parameters,
call-argument ownership transfer, and scalar `.clone()` on indexed
elements, D297 adds variable-size struct frame-tail storage,
`List[Int]` struct fields, and field-rooted list index reads, D298 adds
built-in `Option`/`Result` enum lowering and scalar `List[Bool]`, and D299
adds `ref`/`mut ref Str` parameters, D300 adds `ref`/`mut ref List[Int]`
parameters and `Swap` places, D301 adds nested struct fields with
recursive layout, composite literal fields, nested field assignment/compound
assignment, and recursive drops, and D302 adds `List[Str]` literals/reads/
writes/compound assignment/recursive drops and compound index place
assignment, and D303 adds `List[Int]`/`List[Str]` returns via hidden sret
and nested non-affine enum payload fields, and D304 adds frame-tail enum
storage with tuple payload fields and tuple enum-pattern destructuring, and
D305 adds non-affine struct list elements, hidden-sret wide struct returns,
and affine struct clones, and D306 adds wide struct scratch storage,
by-reference `Str`/aggregate call arguments, struct place assignment, and
list/nested struct clones, and D307 adds vectors as non-affine struct/list
aggregates with lane place chains, vector indexing/field reads, lane
swap/compound/clone, and elementwise vector compound assignment, and D308
adds deterministic seeded three-way differential fuzzing, D309 adds owned
x86-64 native `--library` archives with scoped `export "C"` scalar/`Str`
wrappers, explicit `export-abi`/`export-signature` rejection, and
backend-tagged archive caching, and D310 adds owned native `--link` builds
and scoped extern `C`/`Rust` scalar/borrowed-`Str` calls with runtime-ABI
export scripts and rpaths, and D311 adds owned x86-64 C-ABI export wrappers
for scalar `List[Int]`/`List[Bool]` and scalar-payload `Option`/`Result`
with `List[Bool]` byte/qword conversion and ownership transfer, and D312
adds owned x86-64 `extern "C"` calls for scalar `List[Int]`/`List[Bool]` and
scalar-payload `Option`/`Result` with staged argument conversion and
tag/payload normalization, and D313 adds owned x86-64 C-ABI `List[Str]`
export wrappers and extern calls with CStr-array and owned-element ownership
transfer, and D314 adds owned x86-64 C-ABI `Option[Str]`/`Result[Str, Str]`
export wrappers and extern calls with SysV stack aggregates, hidden `sret`
returns, normalized tags, and owned/borrowed string transfer or cloning, and
D315 adds owned internal `Option[List[...]]` enum payloads and owned x86-64
C-ABI `Option[List[Int]]`/`Option[List[Bool]]`/`Option[List[Str]]` export
wrappers and extern calls with C/owned list payload conversion and deep enum
list clones, and D316 adds owned internal nested scalar-list elements
`List[List[...]]` with recursive deep clone/drop, chained indexing, nested
literals, and list-valued place/field assignment, and D317 adds owned x86-64
C-ABI nested-list export wrappers and `extern "C"` calls for scalar nested
lists and `Option[List[List[...]]]` with recursive depth-aware conversions,
and D318 adds owned x86-64 native Rust ABI `export "Rust"` wrappers and
generated `--rust-crate` archives over the pinned `Int`/`Bool`/borrowed `Str`
profile, and D319 adds owned internal list elements of Copy enum-shaped types
(`Option`/`Result`/user enums with inline qword rows and enum-derived
strides), and D320 adds owned internal affine enum list elements with
per-element variant-aware deep clone/drop, indexed clone, and index place
assignment, and D321 widens C-ABI lists on both LLVM and owned to
scalar-payload `Option`/`Result` elements (`List[Option[Int]]`,
`List[Option[Bool]]`, scalar `List[Result[...]]`, recursive
`List[List[Option[...]]]`/`Option[List[Option[...]]]`) with normalized
16-byte `%T.COption`/`%T.CResult` and internal enum rows, and D322 fixes
affine loop ownership drops on both LLVM and owned (clearing match scrutinee
drop/enum flags after arm-binding transfer and keeping non-owning
`Field`/`Index` view temps unowned) with the `affine_match_loop_views` run
fixture, and D323 adds C-ABI lists of affine enum elements
(`List[Option[Str]]`/`List[Result[Str, Str]]`) on LLVM and owned with
24-byte `%T.COptionStr`/`%T.CResultStr` rows, 32-byte owned internal enum
rows, and ownership transfer/cloning, and D324 makes C-ABI
`Option[List[...]]` compose with those affine enum list elements, and D325
extends C-ABI nested list element chains to affine `Option[Str]`/
`Result[Str, Str]` leaves, and D326 adds C-ABI `Option[List[...]]` list
elements on both backends using 24-byte `%T.COptionList` rows with recursive
nested payload conversion, and D327 adds direct C-ABI nested scalar options
`Option[Option[Int]]`/`Option[Option[Bool]]` on LLVM, owned x86-64, and
wasm32 with 24-byte `%T.COptionOption` values, and D328 adds direct nested
scalar option C-ABI list rows and nested compositions on all three targets,
and D363 extends direct nested scalar options and rows to depth three
(`Option[Option[Option[Int]]]`/`Option[Option[Option[Bool]]]`) with 32-byte
`%T.COptionOptionOption` values, and D364 extends direct nested scalar options
and rows to depth four with 40-byte `%T.COptionOptionOptionOption` values,
and D365 generalizes direct nested scalar options and rows to depths `2..=31`
with dynamically named LLVM types, `depth+1` flattened wasm arguments, and
dynamically sized owned wrapper frames/staging, and D366 adds standalone
`Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values and
list rows as 32-byte `%T.COptionMixedResult` aggregates with outer-tag
normalization, zeroed `None` payloads, and tag-branching string
transfer/cloning, and D367 adds standalone `Option[Result[Str, Str]]` values
and list rows as 32-byte `%T.COptionStrResult` aggregates with outer-tag
normalization, zeroed `None` payloads, and tag-branching string
transfer/cloning, and D368 adds standalone `Option[Option[Str]]` values and
list rows as 32-byte `%T.COptionOptionStr` aggregates with outer-tag
normalization, zeroed `None` inner payloads, and tag-branching string
transfer/cloning, and D369 adds standalone `Option[Option[Option[Str]]]`
values and list rows as 40-byte `%T.COptionOptionOptionStr` aggregates with
outer/mid-tag normalization, zeroed inner `None` payloads, and recursive
string transfer/cloning, and D370 adds standalone
`Option[Option[Option[Option[Str]]]]` values and list rows as 48-byte
`%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag
normalization, zeroed deeper `None` payloads, and recursive string
transfer/cloning, and D371 generalizes direct nested affine `Str` options and
list rows to depths `2..=31` with dynamically emitted `%T.COption...Str`
chains, `8*(depth+2)`-byte C values/rows, and depth-generic recursive
conversion on all three targets, and D372 adds standalone
`Result[Option[Str], Option[Str]]` values and list rows as 32-byte
`%T.CResultOptionStr` aggregates with independent result/option tag
normalization, zeroed option `None` payloads, and string transfer/cloning on
all three targets, D373 adds asymmetric `Result[Option[Str], Str]` and
`Result[Str, Option[Str]]` values and list rows reusing that aggregate with
plain-`Str` option-tag canonicalization and ownership, and D374 adds
`Option[Result[Option[Str], Option[Str]]]`,
`Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]`
values and list rows as 40-byte `%T.COptionOptionStrResult` aggregates and
48-byte internal rows with outer-tag normalization, zeroed `None` inner
results, and D372/D373 inner conversion, and D329 aligns owned
x86-64 `Bool` payload normalization with LLVM
non-zero-to-true semantics for scalar/nested `Option`/`Result` values and
list rows, D330 adds owned x86-64 internal nested affine enum payload
fields with recursive layout, clone, and drop, D331 adds owned hidden-sret
returns for internal enum values wider than four qwords, and D332 adds owned
struct fields holding scalar and affine enum-shaped values with inline qword
layout, deep clone/drop, field assignment, and parameter/return support, and
D333 adds owned struct fields holding tuple values with inline tuple layout,
recursive clone/drop, and tuple field assignment, D334 adds owned tuple
elements holding lists, enum-shaped values (including affine options/results),
and vectors with recursive clone/drop, destructuring, and nested tuple-field
assignment, D335 adds owned tuple elements holding affine struct values
with recursive layout/clone/drop, destructuring, and nested tuple-field
assignment, D336 adds owned lists of affine struct elements with deep
clone/drop, index assignment, and struct/tuple/enum/option compositions, and
D337 adds owned enum payload fields holding copy and affine struct values
with inline layout, clone/drop, match bindings, and `Option`/`Result`
compositions, and D338 adds owned nested lists over copy and affine struct
leaves with recursive deep clone/drop, inner-list index assignment, and
struct/enum/option/tuple compositions, and D339 adds owned nested lists over
valid enum-shaped leaves including affine/copy user enums, nested affine
options, and option/result list payloads, while still rejecting affine
user-enum C-ABI elements, deeper or affine nested options beyond D330/D327,
aggregate C ABI, and wasm under owned,
D340 adds owned enum payload fields holding fixed-width vector values, and
D341 adds owned lists of structural tuple elements including affine/nested
tuples, D342 adds owned nested lists over fixed-width vector leaves with
vector `.clone()` and deep clone/drop, D343 adds C-ABI lists of
scalar-payload user-enum elements on LLVM and owned x86-64 with 16-byte
`%T.CEnum` rows, nested and `Option[List[...]]` compositions, `Bool` payload
normalization, and out-of-range tag normalization, D344 adds standalone
C-ABI parameters and returns of scalar-payload user enums on both backends
with the same 16-byte row and normalization, D345 extends the
freestanding wasm32 C-export fixture and Node host to exercise scalar-payload
user-enum list rows and standalone values through the shared LLVM path, and
D346 adds C-ABI lists of affine-payload user-enum elements on LLVM and owned
x86-64 with 24-byte `%T.CEnumAffine` rows, string ownership transfer or
`octo_str_clone` cloning, `Bool` payload normalization, and out-of-range tag
normalization, and D347 extends the same 24-byte row to standalone
C-ABI parameters and returns of affine-payload user enums on LLVM and owned
x86-64 with SysV `byval`/hidden-`sret` native passing, wasm aggregate
lowering, string ownership transfer/cloning, and `Bool`/tag normalization,
and D348 extends the freestanding wasm32 C-export fixture and Node host to
exercise affine-payload user-enum standalone values and list rows (and fixes
the wasm export wrapper affine-enum parameter declaration), and D349 adds
standalone two-element scalar structural tuple `(Int|Bool, Int|Bool)` C-ABI
values on LLVM, owned x86-64, and wasm32 with 16-byte `%T.CTuple2` rows,
direct two-register SysV passing, flattened wasm aggregate calls, and `Bool`
normalization, D350 adds those two-element scalar tuples as C-ABI list
elements (`List[T]`, nested lists, and `Option[List[...]]` compositions) on
LLVM, owned x86-64, and wasm32 with 16-byte normalized `%T.CTuple2` rows,
D351 adds standalone `Option`/`Result` values of those tuples as 24-byte
`%T.COptionTuple`/`%T.CResultTuple` aggregates with tag/`Bool` normalization
and zeroed inactive payloads on all three targets, and D352 adds those
tuple-backed `Option`/`Result` values as C-ABI list rows (`List[Option[...]]`,
`List[Result[...]]`, nested lists, and `Option[List[...]]` compositions)
with 24-byte normalized rows on all three targets, and D353 adds standalone
one- or two-field scalar user structs as 16-byte `%T.CStruct_<Name>` C-ABI
values with `Bool` normalization, zeroed absent fields, and backend/wasm
fixtures on all three targets, D354 adds those scalar structs as C-ABI list
rows (`List[S]`, nested lists, and `Option[List[S]]` compositions) with fixed
16-byte C rows, stride-aware internal conversion, `Bool` normalization, and
zeroed absent second words on all three targets, and D355 adds standalone
`Option[S]`/`Result[S1, S2]` C-ABI values over those scalar structs as
24-byte `%T.COptionStruct`/`%T.CResultStruct` aggregates with tag/word
normalization and zeroed inactive payloads on all three targets, and D356
adds those struct-payload `Option`/`Result` values as C-ABI list rows
(`List[Option[S]]`/`List[Result[S1, S2]]`, nested lists, and
`Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
internal enum rows, tag/word normalization, and zeroed inactive/absent words
on all three targets, and D357 adds standalone `Option[E]`/`Result[E1, E2]`
C-ABI values over scalar-payload user enums as 24-byte
`%T.COptionEnum`/`%T.CResultEnum` aggregates with outer/inner tag and `Bool`
normalization, zeroed inactive `None` payloads, SysV `byval`/hidden-`sret`
passing, and wasm out-pointer-plus-three-`i64` calls on all three targets, and
D358 adds those enum-payload `Option`/`Result` values as C-ABI list rows
(`List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
`Option[List[...]]` compositions) with fixed 24-byte C rows, stride-aware
internal enum rows, outer/inner tag and `Bool` normalization, and zeroed
inactive `None` inner words on all three targets, and D359 adds standalone
mixed scalar/`Str` `Result` C-ABI values
(`Result[Int|Bool, Str]`/`Result[Str, Int|Bool]`) as 24-byte
`%T.CResultMixed` aggregates with normalized tags, zeroed inactive scalar
words, tag-branching string transfer/cloning, and SysV `byval`/hidden-`sret`
or wasm sret-plus-three-flattened-`i64` calls on all three targets, and D360
adds those mixed scalar/`Str` `Result` values as C-ABI list rows
(`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`, nested lists,
and `Option[List[...]]` compositions) with fixed 24-byte `%T.CResultMixed`
rows, stride-aware internal enum rows, tag and `Bool` normalization, zeroed
inactive scalar words, tag-branching string transfer/cloning, and SysV
`byval`/hidden-`sret` or wasm sret-plus-three-flattened-`i64` calls on all
three targets, and D361 generalizes standalone enum-shaped `Option`/`Result`
C-ABI values to built-in scalar `Option`/`Result` payloads
(`Option[Result[...]]`, `Result[Option[...], ...]`,
`Result[Result[...], ...]`) as 24-byte `%T.COptionEnum`/`%T.CResultEnum`
aggregates with inner tag/`Bool`/inactive-`None` normalization and SysV
`byval`/hidden-`sret` or wasm sret-plus-three-flattened-`i64` calls, and D362
adds those built-in enum-shaped `Option`/`Result` payloads as C-ABI list rows
(`List[Option[Result[...]]]`, `List[Result[Option[...], ...]]`,
combinations with user-enum payloads, nested lists, and `Option[List[...]]`
compositions) with fixed 24-byte C rows, stride-aware internal enum rows,
outer/inner tag and `Bool` normalization, zeroed inactive `None` inner words,
and SysV `byval`/hidden-`sret` or wasm sret-plus-three-flattened-`i64` calls on
all three targets, and D363 extends direct nested scalar options and list rows
to depth three with 32-byte `%T.COptionOptionOption` values and SysV
`byval`/hidden-`sret` or wasm sret-plus-four-flattened-`i64` calls on all three
targets, and D364 extends direct nested scalar options and list rows to depth
four with 40-byte `%T.COptionOptionOptionOption` values and SysV
`byval`/hidden-`sret` or wasm sret-plus-five-flattened-`i64` calls on all three
targets, and D365 generalizes direct nested scalar options and list rows to
depths `2..=31` with dynamically named LLVM types, `depth+1` flattened wasm
arguments, and dynamically sized owned wrapper frames/staging, and D366 adds
standalone `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]`
values and list rows as 32-byte `%T.COptionMixedResult` aggregates with
outer-tag normalization, zeroed `None` payloads, and tag-branching string
transfer/cloning on all three targets, and D367 adds standalone
`Option[Result[Str, Str]]` values and list rows as 32-byte
`%T.COptionStrResult` aggregates with outer-tag normalization, zeroed `None`
payloads, and tag-branching string transfer/cloning on all three targets, and
D368 adds standalone `Option[Option[Str]]` values and list rows as 32-byte
`%T.COptionOptionStr` aggregates with outer-tag normalization, zeroed `None`
inner payloads, and tag-branching string transfer/cloning on all three
targets, D369 adds standalone `Option[Option[Option[Str]]]` values and
list rows as 40-byte `%T.COptionOptionOptionStr` aggregates with outer/mid-tag
normalization, zeroed inner `None` payloads, and recursive string
transfer/cloning on all three targets, and D370 adds standalone
`Option[Option[Option[Option[Str]]]]` values and list rows as 48-byte
`%T.COptionOptionOptionOptionStr` aggregates with outer/mid/inner-tag
normalization, zeroed deeper `None` payloads, and recursive string
transfer/cloning on all three targets, D371 generalizes direct nested affine
`Str` options and list rows to depths `2..=31` with dynamically emitted
`%T.COption...Str` chains, `8*(depth+2)`-byte C values/rows, and depth-generic
recursive conversion on all three targets, D372 adds standalone
`Result[Option[Str], Option[Str]]` values and list rows as 32-byte
`%T.CResultOptionStr` aggregates with independent result/option tag
normalization, zeroed option `None` payloads, and string transfer/cloning on
all three targets, D373 adds asymmetric `Result[Option[Str], Str]` and
`Result[Str, Option[Str]]` values and list rows reusing that aggregate with
plain-`Str` option-tag canonicalization and ownership, and D374 adds
`Option[Result[Option[Str], Option[Str]]]`,
`Option[Result[Option[Str], Str]]`, and `Option[Result[Str, Option[Str]]]`
values and list rows as 40-byte `%T.COptionOptionStrResult` aggregates and
48-byte internal rows with outer-tag normalization, zeroed `None` inner
results, and D372/D373 inner conversion, while still rejecting
`Result` over
mixed-result payloads, affine direct nested `Str` options deeper
than depth thirty-one, multi-field user enums, depth-thirty-two nested scalar
options, and general aggregate C ABI.
No research/design backlog item is left partial,
while further S3/S4 concrete-lowering coverage, remaining export/ABI and
extern signature parity, optimizer pass activation, default-backend flip, and
wasm under `owned` remain decision-gated.

### P3.B1 spike result — SoA CFG liveness, CPU vs OpenMP batch (2026-12-28)

Scratch-only proxy experiment (`scratch/direction-b-liveness-spike.c`,
git-ignored; not part of the compiler or workspace). It implements a
deterministic synthetic CFG generator (64 blocks, 256 locals per function,
conditional/back edges) and a bitset liveness fixed point matching the
`cfg.rs` block/liveness dataflow shape, using structure-of-arrays edge and
bitmask tables. Compiled with `gcc -O2` and separately with
`gcc -O2 -fopenmp`; parallel loop is `schedule(static)` over independent
functions with an XOR checksum reduction (exact match verified every run).
Reported numbers are best of 3–20 reps on the current Linux x86-64 host
(i9-9900K, gcc 9.4.0); they are proxy observations, not Octo end-to-end
timings and not GPU measurements.

| workload | functions | seq best (ms) | OpenMP best (ms) | speedup | checksum match |
| --- | ---: | ---: | ---: | ---: | --- |
| incremental/single | 1 | 0.004 | 0.006 | 0.67x | yes |
| batch small | 64 | 0.297 | 15.518 | 0.02x | yes |
| batch medium | 512 | 2.535 | 2.255 | 1.12x | yes |
| large batch | 8192 | 47.399 | 20.867 | 2.27x | yes |

Observations matching the plan's risk model: dispatch/thread-pool overhead
dominates tiny workloads (small batch regresses sharply), medium batches
barely break even, and only large batches amortize overhead; synthetic graph
size/memory (~64 MiB bitsets at 8192 functions) is already far larger than
typical Octo compilation units, so a GPU kernel is not justified from this
proxy alone. Next evidence before any kernel/dependency decision: measure
real Octo CFG/analysis data sizes from the compiler corpus, then decide
whether a batched analysis ever reaches the large-batch regime; otherwise
close Direction B as a negative feasibility result. No Futhark/GPU toolchain
is installed on this host; adding one remains decision-gated.

### P3.B1 follow-up — real Octo corpus CFG/analysis sizes (2026-12-28)

Scratch harness (`scratch/octo-cfg-stats`, git-ignored; depends on
`octo-compiler` by path, no compiler changes) compiled every
`tests/{run,oracle,trace,prove}/**/input.octo` to MIR, built program CFGs with
`cfg::build_program_cfgs`, exercised `Cfg::liveness()` and
`Cfg::move_states()`, and aggregated sizes:

- 402 files scanned, 402 compiled, 0 compile errors; 2,666 functions, 22,366
  blocks, 24,366 locals total across the four fixture categories.
- Block-local cells (`blocks × locals` per function, the liveness/move-state
  working-set shape): 376,535 cells total for the entire corpus; max figures
  per program/function: 85 functions per program, 153 blocks and 186 locals
  per function.
- By category: oracle 73 programs/359 functions/2,080 blocks; prove 229/1,738/
  17,439 (max 909 blocks in one program); run 59/368/1,940; trace 41/201/907.
  Largest single compilation unit is far smaller than the spike's large-batch
  regime (8,192 functions × 64 blocks × 256 locals, ~64 MiB bitsets).

Interpretation for Direction B: real Octo compile units and even the whole
test corpus are tiny relative to the workload size where the CPU/OpenMP proxy
began to scale (and dispatch/transfer overhead still dominated small/medium
batches). A GPU-executing compiler kernel is not justified by current corpus
evidence; close Direction B as a negative feasibility result unless a future
workload (very large generated modules/batches) changes the size regime, any
GPU toolchain/runtime decision is made explicitly, and real per-pass profiling
shows a hotspot. Recorded here so the negative result is not rediscovered as a
promising shortcut.

## Plan review against Rust and Blood patterns (2026-12-29)

This review checked the remaining-work clusters in `docs/forward-design.md`
§13–§14 against the sibling `rust` and `blood` checkouts and the existing
ontology extracts in git-ignored `scratch/ontology/`. It records transferable
engineering patterns only; no sibling source was copied and no sibling
repository was modified.

### Ontology observations and coverage

- `scratch/ontology/rustc_codegen_ssa.json` (2,139 entities, 3,721 relations,
  35 `IMPLEMENTS`) is dominated by `src/back` (816), `src/mir` (478), `src`
  (376), and `src/traits` (361); `rustc_codegen_llvm.json` (2,345 entities,
  93 `IMPLEMENTS`) is dominated by `src/llvm` (644), `src/back` (286), and
  `src/debuginfo` (164). The relation shape confirms the Rust backend split:
  backend-agnostic MIR lowering, layout/ABI, and driver/linker interface live
  outside backend-specific emission, with typed traits bridging the two.
- `snake-crates.json` (1,150 entities, 3,447 relations, 7 `IMPLEMENTS`) is the
  baseline graph of this repository; the comparison motivated the shared
  backend-contract, verifier-token, and dataflow patterns below.
- `blood-pkg.json` (4,001 entities) covers Blood's packages (UI/JS/Rust host
  code), not its compiler: `.blood` sources are skipped by the offline parser.
  Blood compiler observations therefore come from its source tree and docs,
  not from that graph. The ontology extractor can be rerun on specific Rust
  crates (for example `rustc_abi`, `rustc_borrowck`, `rustc_pattern_analysis`)
  when planning those clusters, with outputs kept in `scratch/ontology/`.

### Adoptable patterns mapped to the plan

| # | Pattern | Sibling evidence | Plan effect |
| --- | --- | --- | --- |
| 1 | One layout/ABI source and a typed backend-agnostic codegen boundary; emitted bytes preserved during refactors | Blood `compiler/codegen/{layout,abi,frame_layout}.blood` and `compiler/llvm/AGENTS.md` (layout decided once, `FnAbi` rendering, typed policies not boolean modes); Rust `rustc_abi` plus `rustc_codegen_ssa/src/traits` and `src/mir` split shown by the ontology | Add a shared `layout`/`FnAbi` prerequisite before C8.1/C9.1; derive owned frame/scratch budgets from layout; split `x86_64.rs` into layout/frame/ABI/emitter modules; add golden emitted-byte preservation tests |
| 2 | Generic fixed-point dataflow framework with forward/backward, per-edge effects, and result cursors; borrow/move checking over the CFG rather than source-shaped HIR | Rust `rustc_mir_dataflow/src/framework`, `rustc_borrowck` on MIR (`src/doc/rustc-dev-guide/src/borrow-check.md`, `mir/dataflow.md`); Blood `compiler/own/flow.blood` and `compiler/cfg` | Add a reusable dataflow module and move the CFG borrow/move/drop migration ahead of closures and structured regions so C3, C5, C6 loop invariants, and C7 share one flow engine |
| 3 | Deterministic obligation/solver core with normalization, selection, overlap checks, canonical cache keys, and depth budgets | Rust `rustc_next_trait_solver`, `solve/trait-solving.md`, `coherence.md`; Blood traits/default tests and `effects.md` bounds | Factor one obligation engine before trait resolution; reuse it for C1 bounds, C3 shareability/discard classes, and C5 closure capture modes instead of three ad-hoc checks |
| 4 | One canonical wire/schema codec with tag/field ordering and content hashes; one schema projection for reflection, serialization, and tooling | Blood `compiler/syntax/README.md` (`canon.blood`, canonical tag order, `DefHash`) and `compiler/derive`; Rust metadata-driven `rustc_metadata` | Use one canonical codec module for C4 interface artifacts, cache keys, C2 expansion manifests/schema, and C10 outline dumps; add golden digest and version-bump tests |
| 5 | Fail-closed verifier tokens, no bypass flags, zero-search witness replay, offline-only SMT oracle | Blood `compiler/prove/README.md` (`VerifiedUnit`, fail-closed gate, zero-search replay, no SMT in CI) and `compiler/llvm/AGENTS.md` | Require verification tokens for optimizer/pass/interface consumption in C7/C8/C9; add witness replay and structured `unknown` reasons/hints in C6; keep any SMT differential check offline-only |
| 6 | Demand-driven memoization plus red-green ordered dependency traces and hash comparison | Rust `src/doc/rustc-dev-guide/src/query.md` and `queries/incremental-compilation.md` (ordered reads, try-mark-green); Blood warm store (`blood load`, `compiler/store_v2`, `compiler/query`) | Add per-module query keys, ordered dependency traces, and red-green reuse checks in C4/C7/C10; test ordering and tampered-interface cases without adding workspace dependencies |
| 7 | Pass-manager contract with validate-after-pass, deterministic before/after dumps, and generic-IR optimization before monomorphization | Rust `mir/passes.md`, `mir/optimizations.md` (`MirPass`, `run_optimization_passes`, mir-opt bless workflow); Blood `Emit`/`FnEmit` separation | Define the pass framework and validation hook before C7 transactions; add before/after snapshot tooling and a pre-monomorphization optimization boundary; keep default snapshots unchanged |
| 8 | Closure capture-mode inference and environment/function desugaring | Rust `closure.md` (shared/mut/move capture and call-trait inference); Blood second-class closure rule and `compiler/own/closure_remap_tests.blood` | Add a shared capture-mode lattice module used by C5 closures and C3 workers; desugar to an environment struct plus ordinary function; reject escaping closures and dynamic dispatch |
| 9 | Pattern usefulness/exhaustiveness matrix as a standalone analysis with witnesses, separate from lowering | Rust `rustc_pattern_analysis/src/{pat_column,usefulness,constructor,checks}.rs`; Blood guarded `catch` arms and `|` alternatives (`docs/guide/effects.md`) | Factor pattern matrix diagnostics out of resolve/lower before adding C5 pattern forms; reuse witnesses for diagnostics and keep guarded arms out of coverage |
| 10 | Sealed meta/comptime pipeline with staging, validation, cache dedupe, expansion inspection, and optional native-vs-interpreter differential mode | Blood `compiler/comptime/{pipeline,prep,wire,validate,worker,fold,emit_lib_cache}.blood`, `BLOOD_COMPTIME_NATIVE`/`BLOOD_COMPTIME_DIFF`, `blood show --expanded`; Rust expansion hygiene/provenance | Make expansion staging and `octo-dev` expanded inspection explicit in C2; plan a differential meta-engine mode only if native meta is later added; keep declaration schema single-sourced |
| 11 | Concrete structured-concurrency ownership rules: lexical scope/join, linear task handles, cancellation joins, value-returning failed channel sends, lexical mutex leases, deterministic interpreter VM, explicit wasm turn semantics | Blood `docs/guide/concurrency.md` (`scope`/`fork`/`all`/`race`, `Channel.try_send` returning `Full { item }`/`Closed { item }`, `Mutex.with`, deterministic fibers/virtual time, wasm single-turn, linear types) | Fix C3 semantics around moved-item returns, guard scopes, deterministic VM time, and wasm rejection; allow C3.1 to start with existing named worker functions so closures are not a hard prerequisite |
| 12 | Single target-profile table and strict accepted-spelling/refusal tests; no hidden fallback | Blood `compiler/codegen/target_profile.blood`, `docs/targets.md`, CLI verb specs; Rust target/feature-gate tables | Keep C8.3/C9.5/C3 target facts in one table with explicit alias/refusal tests; encode unsupported feature/target combinations as typed errors |
| 13 | Fast developer/agent loop: warm query store, map/show queries, filtered/seeded/replay tests and traces, compiler self-profile, baseline save/compare, lint ratchet, package-local short guides | Blood `docs/compiler-workflow.md` (`blood load`, `test -k/--list/--trace/--failed/--slowest`, replay tokens, `--seeds`/`--fuzz`, `--self-profile`, `bench --compare/--save`, `tools/lint-ratchet.sh`, package-local guides); Rust `tests/best-practices.md` and fixture directives | Add replay tokens/seeds/minimization and fixture directive/revision conventions in C10.3; add compiler self-profile/baseline compare in C10.4; split the oversized root guide into package-local worker guides now; add query helpers before token-compression work |
| 14 | Prover-friendly idiom guidance and structured out-of-fragment reasons | Blood `compiler/prove/README.md` ("Code the prover can follow": ordered `requires`, early bounds, `&&` short-circuit) | Add proof-friendly idiom docs and hints for `unknown` in C6; keep negative fixtures asserting unsound shortcuts stay rejected |

### Plan corrections applied

- Add a shared-foundations wave before independent cluster work: canonical
  schema/codec, shared layout/`FnAbi` plus backend contract, generic dataflow
  framework with CFG borrow/move-drop migration, and the obligation engine.
- Move CFG/dataflow migration ahead of closures and patterns, and make
  structured concurrency's first slice usable with named worker functions so
  C3 does not wait for C5 closures.
- Make C8.1 frame/layout capacity and C9.1 aggregate ABI work consume the shared
  layout/`FnAbi` descriptors instead of growing `x86_64.rs` local rules.
- Add weak/linkonce symbol support and canonical interface codec/dependency
  trace acceptance to C4, and verification-token/pass-manager/pre-mono
  optimization boundaries to C7.
- Split the root agent guide into package-local worker guides and add
  replay/seed/self-profile workflow items to C10 without adding public CLI
  flags ahead of implementation.
- Retain the plan's deferrals and non-goals: no SMT solver in CI, no closure
  escape or dynamic dispatch, no custom-index place chains, no wasm threading
  without a decision, and no default-backend flip before measured parity.

### Sources read for this review

- Sibling docs/source: Blood `AGENTS.md`, `docs/compiler-workflow.md`,
  `docs/guide/{concurrency,ownership,effects}.md`, `docs/targets.md`,
  `compiler/README.md`, `compiler/syntax/README.md`,
  `compiler/prove/README.md`, `compiler/llvm/AGENTS.md`, and directory listings
  under `compiler/{codegen,cfg,own,comptime,derive,store_v2,drive}`.
- Sibling docs/source: Rust `src/doc/rustc-dev-guide/src/{query.md,
  queries/incremental-compilation.md,borrow-check.md,backend/backend-agnostic.md,
  backend/lowering-mir.md,backend/monomorph.md,mir/dataflow.md,mir/passes.md,
  mir/optimizations.md,closure.md,coherence.md,debuginfo/llvm-codegen.md,
  tests/best-practices.md,fuzzing.md}` plus listings of
  `compiler/rustc_pattern_analysis/src`, `rustc_mir_dataflow/src`,
  `rustc_codegen_ssa/src/traits`, and `rustc_abi/src`.
- Ontology outputs in `scratch/ontology/` (`README.md`,
  `rustc_codegen_ssa.json`, `rustc_codegen_llvm.json`,
  `rust-rustc-hir.json`, `rust-core-num.json`, `blood-pkg.json`,
  `snake-crates.json`).
