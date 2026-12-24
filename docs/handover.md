# Handover

Date: 2026-12-24
Repo: `/mnt/kingston/projects/tools/snake`
State: **M0 walking skeleton complete and green.** Rust workspace with
`crates/cli`, `crates/compiler`, `crates/runtime`; all M0 exit commands pass.
See `docs/decisions.md` for the M0 decision audit trail (D001–D006).

## Where we left off

M0 was implemented in this session. What exists now:

- Workspace: `Cargo.toml` (resolver 3, edition 2024, `panic = "abort"` for
  dev and release), `rust-toolchain.toml` pinned to 1.96.0, `.gitignore`
  covering `/target/` and `/scratch/`.
- `crates/compiler`:
  - `build.rs` compiles `crates/runtime/src/lib.rs` with `rustc` into an
    embedded staticlib (`libsnake_runtime.a`).
  - `lexer.rs` — line-oriented lexer with INDENT/DEDENT, comments, string
    escapes, integer literals, mixed-tab/space rejection (`E0002`).
  - `ast.rs`, `parser.rs` — `def name():`, call statements, string/int/id
    expressions, bare `return`; syntax errors `E0001`.
  - `hir.rs`, `resolve.rs` — name resolution, minimal types (`Int`, `Str`,
    `None`), builtin `print`, typed HIR lowering; diagnostics `E0003`/`E0004`.
  - `llvm_ir.rs` — deterministic textual LLVM IR with opaque pointers and
    string constants; `@main -> i32`, user functions -> `@snake_fn_<name>`
    `void`, calls to `snake_print`.
  - `driver.rs` — Clang resolution (`SNAKE_CLANG`, then `clang-19`, clear
    error), temporary `.ll` + materialized embedded runtime, link via
    `clang-19 -O0 -g <ll> <archive> -o <out>`, cleanup.
  - `diag.rs` — stable codes `E0001`–`E0004`, spans, rendering.
- `crates/runtime` — `#![no_std]` staticlib (`panic = "abort"`, C ABI):
  `snake_print(ptr, len)` writes bytes + newline to stdout;
  `snake_abort(msg, len)` writes stderr + exits 1; no-op
  `rust_eh_personality` link shim. `test = false`, `doctest = false`.
- `crates/cli` — binary `snake` with `check`, `build`, `run`, `emit --emit=ll`;
  usage exit code 2; diagnostics/toolchain failures exit 1; silent success for
  `check`/`build`.
- Fixtures/tests:
  - `examples/hello.snake`.
  - `tests/run/hello`, `tests/run/helper` (helper call, bare return, escaped
    string).
  - `tests/ui/syntax_error`, `tests/ui/mixed_indentation`,
    `tests/ui/ir_hello` (exact `expected.ll` snapshot).
  - `crates/cli/tests/m0.rs` harness + CLI behavior tests; unit tests in
    compiler modules.
  - Measured at this session: `cargo test` → 24 compiler unit tests + 7 CLI
    integration tests pass (the run suite covers 2 run cases; the ui suite
    covers 3 UI/IR cases); 0 runtime/doc tests (none exist).
- Docs: `README.md` updated; `docs/design.md` updated for resolved decisions
  and actual M0 layout; `docs/plan.md` first-session checklist checked;
  `docs/decisions.md` added.

## M0 exit verification (measured on this host)

```sh
cargo test                                          # all tests pass
cargo run -p snake-cli -- check examples/hello.snake   # silent, exit 0
cargo run -p snake-cli -- run examples/hello.snake     # prints `hello`, exit 0
cargo run -p snake-cli -- emit examples/hello.snake --emit=ll
```

`run` compiles a native binary through LLVM IR + Clang; it does not use an
interpreter. `run` and `build` resolve Clang via `SNAKE_CLANG` then
`clang-19`; do not add a silent `clang` fallback.

## Resolved M0 open decisions

Full rationale and evidence are in `docs/decisions.md`:

- D001: name/extension/CLI kept as `snake` / `.snake` / `snake` (provisional).
- D002: `print` is a builtin intrinsic in M0, one `Str` argument, outputs the
  bytes plus `\n`, lowered to `snake_print(ptr, i64)`.
- D003: Clang command `clang-19 -O0 -g <ll> <archive> -o <out>`; IR triple
  `x86_64-pc-linux-gnu`; runtime defines `rust_eh_personality` no-op shim;
  runtime archive is compiled by `crates/compiler/build.rs` and embedded in
  the compiler binary, with `SNAKE_RUNTIME` override.
- D004: diagnostic format `error[E0001]: ...\n  --> path:line:col\n  help: ...`
  and stable codes `E0001`–`E0004`.
- D005: file-based golden tests under `tests/run/<name>` and `tests/ui/<name>`;
  IR snapshot is exact with no normalization.
- D006: M0 language/CLI scope details (bare return, parameterless functions,
  indentation rules, CLI exit codes, environment overrides).

## Next task: M1 — core typed language

Read `docs/design.md`, `docs/plan.md`, and `docs/decisions.md` first, then
implement M1 in the order of `docs/plan.md` §M1. Work items:

1. Add expression grammar and types: local variables with inference
   (`x = expr`), mutable reassignment, `Int`/`Bool`/`Str`, operators and
   comparisons; pick one of string concatenation or interpolation and record
   the decision in `docs/decisions.md`.
2. Typed functions with parameters and return annotations, recursion, `return
   <expr>`; `if`/`elif`/`else`, `while`, `for` over integer ranges or lists.
3. Trapping `Int` overflow in native code with source-located abort via the
   runtime (`snake_abort`), plus the same checks in a typed-HIR interpreter.
4. Introduce the HIR trace interpreter (`snake trace` or `--trace` — decide and
   document; do not advertise until implemented) and `--emit=hir`/`ast` only
   when implemented and tested.
5. Oracle tests in `tests/oracle` comparing interpreter and native stdout,
   stderr failure kind, and source location.
6. Keep the M0 conventions: all tests at the stage they change; no
   unimplemented flags in `--help`; update docs in the same change.

## Open items for M1+ (deferred, do not assume settled)

- Struct method syntax and closures (M2).
- Whether proof-lite uses an in-tree linear solver or an optional external SMT
  process (M3; prefer in-tree for the bounded fragment).
- `--trace` / interpreter CLI spelling and event format (M1).
- Whether IR snapshot normalization is needed if the host triple or Clang
  version changes; currently snapshots are exact.

## Host and environment

- OS: Ubuntu 20.04.6 (glibc 2.31), kernel 5.15, x86-64, AVX2 only,
  i9-9900K, 31 GiB RAM.
- Rust: 1.96.0 (`/home/mmacedoeu/.cargo/bin/{rustc,cargo}`).
- Clang: `/usr/bin/clang-19` (19.1.7); LLVM 19 tools in
  `/usr/lib/llvm-19/bin`. Default `/usr/bin/clang` is 10.0 — do not use it.
- `wasm-ld` is only at `/usr/lib/llvm-19/bin/wasm-ld`, not in `/usr/bin`.
- No Bazel; no passwordless sudo. Tools in the host user's `~/.cargo/bin`.
- A prior session script `/mnt/kingston/projects/tools/blood/scratch/install-clang.sh`
  installed Clang 19 on this host; it is not needed for this repo.

## Reference repositories (read-only)

All three are sibling/existing projects on this machine. Do not edit them while
working in this repo. Details and lessons are summarized in
`docs/research-notes.md`.

- **Blood:** `/mnt/kingston/projects/tools/blood` — source for pipeline, textual
  LLVM IR emitter, trace interpreter, deterministic tests, and dev-loop
  ergonomics. Its own exploration notes are local-only under its git-ignored
  `scratch/` (`project-exploration.md`, `rust-comparison-survey.md`).
- **Rattle:** `/home/mmacedoeu/_w/ai/tools/rattle` — source for contracts/
  verification as a first-class stage and honest proof boundaries. Its
  `AGENTS.md` requires reading `skills/rattle/SKILL.md` before writing Rattle
  or its specs; we are not building in Rattle, so this is only relevant if
  inspecting examples. Building it is not needed.
- **Ahsare:** `/mnt/kingston/projects/tools/ahsare` — source for Python-ish
  surface, contracts, and agent-readable diagnostics, plus negative lessons
  about multiple backends. It is not needed as a dependency.

## Immediate pitfalls to avoid

- Do not add execution paths or semantics beyond the HIR interpreter and the
  LLVM native path.
- Do not start a borrow checker or proof engine before M0/M1 are green.
- Do not let the interpreter diverge from native checks; oracle tests must
  compare failure kinds and locations too.
- Do not use `/usr/bin/clang` (10) by accident; resolve explicitly.
- Do not promise or assert unmeasured performance/size results.
- Do not remove the `rust_eh_personality` shim from the runtime without
  re-testing the Clang link; the toolchain `core` is built for unwinding.
- `snake` embeds the runtime archive at compile time; if you edit
  `crates/runtime/src/lib.rs`, `crates/compiler/build.rs` reruns via
  `rerun-if-changed` (Cargo watches the runtime source). Rebuild after runtime
  edits.
