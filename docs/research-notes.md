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

Adopted or planned for snake, in small auditable slices (each with tests and
a decision record):

1. **Warm native executable cache** (D030, implemented): `build`/`run` reuse
   cached executables keyed by IR, Clang identity, runtime identity, and
   flags; `SNAKE_CACHE=0` disables; measured warm build/run ~18 ms vs ~81 ms
   cold on `examples/fib.snake`; baseline harness in
   `crates/cli/tests/baseline.rs` and `docs/benchmarks.md`.
2. **Filtered tests / listing** (D031, implemented): `snake test -k <text>`
   (case-sensitive substring) and `snake test --list` over the existing
   deterministic `test "name":` blocks, with an explicit no-match exit 2 and
   no language/parser change.
3. **Deferred until the language has the prerequisites:** property testing
   with shrinking, model checking, capability injection, profiler/benchmark
   subcommands, and a guided tour. Snake's interpreter already provides
   `--trace` and differential oracle tests; that remains the diagnostics
   counterpart to Blood's `--trace`.

Not adopted: Blood's effects system and self-hosting architecture are outside
snake's design; snake keeps its own small, explicit surface.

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
  snake `Str` and Rust `String` are the same object.
- `compiler/rustc_public` shows a public-query API aim (crates.io/semver,
  `run!`, session-bound queries, unstable/unpublished shape) and is not used
  here; snake has no need to couple to compiler internals for C-ABI interop.
- Lesson for this project: an "almost seamless" Rust ecosystem path is not a
  second ABI or generated Rust-runtime clone. It is a thin stable C-ABI
  wrapper, a small ABI shim (`SnakeStr` + `snake_alloc` for owned returns), a
  prebuilt artifact linked with `--link`, and explicit honest boundaries
  (interpreter cannot execute externs; std staticlibs collide with the no_std
  runtime; reverse exports/Cargo automation deferred at D020 and reverse
  exports later implemented in D021–D024).
- Symbol-clash investigation for Rust -> snake (D022): a Rust `std` host
  already defines panic/unwind symbols (`rust_begin_unwind` and
  `rust_eh_personality`), while the full snake runtime defines its own panic
  handler and a `rust_eh_personality` shim. Linking the full runtime into a
  Rust `std` host therefore collides. A `#![no_std]` runtime object built
  without the panic handler and shim exposes only the `snake_*` C ABI
  (measured with `nm -g --defined-only`), so the host's own Rust runtime stays
  authoritative. The remaining clashes are snake-internal symbols across
  multiple libraries and duplicate runtime copies, solved by emitting library
  IR with `internal` snake functions/helpers and no `@main`, archiving only
  the snake object, and having the Rust host link library archives plus one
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
  and public wrappers over the snake archive, so Rust consumers depend on it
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
  module was ~1.4 MB; snake's `#![no_std]` runtime object is much smaller.
  Lesson borrowed: scalar C ABI maps directly to wasm types with zero
  imports; i64/Bool/Str ABI choices should be measured rather than assumed.
- **Measured host facts (clang-19 19.1.7, LLVM 19, wasm-ld 19.1.7, Node
  22.22.3):**
  - `clang-19 --target=wasm32-unknown-unknown` emits the default datalayout
    `e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-n32:64-S128-ni:1:10:20` and
    triple `wasm32-unknown-unknown`; hand-written snake-like IR without a
    datalayout compiles/link fine and Clang supplies this layout. Blood's
    pinned LLVM 22/23 layout includes `i128:128`, so snake does not embed a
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
  - ABI mismatch trap: snake's IR declares `snake_str_concat(ptr, i64, ptr,
    i64)` / `snake_alloc(i64)`, but wasm32 Rust `usize` is 32-bit; a runtime
    exporting `usize` lengths made wasm-ld warn `function signature mismatch`.
    The wasm runtime therefore uses `i64` lengths at the C boundary and
    converts internally.
- **Design chosen for snake:** library-mode only (`--library --target
  wasm32-unknown-unknown`), zero imports, `export "C"` only, `wasm-export-name`
  + `@llvm.used`, exported memory and allocator/free/finish, freestanding
  `no_std` bump runtime with leak counting, `unreachable` traps, and no
  stdout (`snake_print*` traps). WASI, standalone wasm exe, host imports, and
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
   - Review against Snake D106: compare typed quotes/evaluation levels,
     purity/sandboxing, derive and syntax-block boundaries, compile-time
     budget/capability rules, and the measure-first gate; note Snake's current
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
   - Review against Snake D106: compare staging-as-meta vs Snake's non-goal,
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
   - Review against Snake D106: compare LNSL's aggressive compression and
     delta-native editing with Snake's canonical source/MIR and D106
     guardrails; compare its one-evaluator typed synthesis model with Tern and
     ax; note LCI vs Snake's current diagnostics/snapshots and `snake-dev`, and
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
  the three provides such Snake-specific measurements yet.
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
  assumes a much larger compiler/incremental substrate than Snake currently
  has.
- **Fit with Snake:** adopt the shared guardrails (staged typed evaluation,
  hygiene/provenance, deterministic budgets/capabilities, inspectable
  expansions, measurement before surface change) as gated future direction,
  not immediate features. Keep Snake’s readable Python-ish surface and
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
  assumptions explicit. Directly relevant to Snake’s textual-IR choice:
  text output does not require string-building as the IR representation.
- **Zig (`src/codegen/llvm.zig`, `src/codegen/llvm/FuncGen.zig`,
  `lib/std/zig/llvm/Builder.zig`, `lib.zig`):** models LLVM with a typed
  builder (types, constants, instructions, globals/functions, attributes,
  metadata, bitcode writer), target legalization/feature decisions in
  `llvm.zig`, and per-function state in `FuncGen` (`func_inst_table`,
  blocks/loops, args, return pointer). Final target-machine/emit work still
  uses LLVM C API bindings (`lib/bindings.zig`). Relevant lessons are the
  typed builder boundary, per-function value/block tables, target feature
  decisions, and explicit debug-metadata state; Snake keeps external Clang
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
- **Synthesis for Snake:** immediate work is a typed textual LLVM IR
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

### Forward-engineering implications for Snake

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
  implicit join—rather than exposing unsynchronized threads. Snake must decide
  and check shared-memory/ownership rules at the language level; runtime
  synchronization, allocator/printing thread-safety, and deterministic
  trace/interpreter behavior are prerequisites. Keep the default program
  single-threaded and wasm single-threaded until decided.
- **Separate legality from lowering:** MLIR's polyhedral/affine and transform
  ecosystem shows that dependence analysis and schedule choice are distinct,
  hard problems. Snake's proof-lite/contracts can express explicit obligations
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
  explicit `--link` for snake->Rust, and library-mode internal linkage plus a
  host-compatible runtime archive for Rust->snake; then add a pinned native
  Rust ABI (`export "Rust"`/`extern "Rust"`, D026–D028) with borrowed `&str`
  and generated Rust crates, keeping the C ABI as the stable boundary for
  owned strings and cross-version use; defer manifest-driven Cargo discovery,
  callbacks, richer ABI types, and threads; the freestanding wasm32 library
  exporter (D029) reuses the same textual IR and C ABI (zero imports,
  `wasm-export-name` + `@llvm.used`, embedded `no_std` wasm runtime).
- Defer everything else: proof assistant, Python compatibility, multiple
  backends, self-hosting, WASI/standalone wasm executables/host imports, rich
  stdlib, async, general C FFI.
