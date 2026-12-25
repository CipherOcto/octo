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
  callbacks, richer ABI types, and threads.
- Defer everything else: proof assistant, Python compatibility, multiple
  backends, self-hosting, WASM, rich stdlib, async, general C FFI.
