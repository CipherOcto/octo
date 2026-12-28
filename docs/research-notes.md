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

Applied additively while the implementation session was active:
`docs/forward-design.md` §3 gained the upstream-LLVM vectorization and GPU
direction precedent rows; §6 gained the "GPU direction tracks (research
only)" subsection (A/B/C); §10 gained the three GPU dependency rows and the
"GPU directions A/B/C" traceability row; `docs/plan.md` Stage 4 now names
Directions A/B/C as gated research tracks (not committed milestones). Still
proposed and not applied: a short gated "vectorization legality and planning"
subsection in §6 referencing V1–V3; §10 sequencing that puts V1 diagnostics
before any plan IR; and a `docs/decisions.md` entry only when a concrete slice
(for example a legality remark format or target-profile metadata) actually
starts.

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

Not yet applied (canonical-doc edits were kept to the GPU direction tracks
this session): `docs/forward-design.md` §3 rows for Zig/GHC/Rust
backend-ownership patterns; §5 or §6 a gated "owned backend" section
referencing the S0–S7 ladder; §10 sequencing (S0/S1 parallel to V1–V3,
S2–S4 after the language surface stabilizes for the covered subset, S5
depends on V1–V2 measurements, S6/S7 milestone-level decisions);
`docs/plan.md` long-horizon "own backend eventually replaces LLVM" direction
with S0–S7 names (not committed exit criteria); `docs/decisions.md` entries
only when S1 (backend contract and invariant amendment), S2 promotion from
scratch, S3 first target slice, and S6 default flip start.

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
