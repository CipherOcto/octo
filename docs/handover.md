# Handover

Date: 2026-12-24
Repo: `/mnt/kingston/projects/tools/snake`
State: docs-only repository, no source code or Cargo workspace yet.

## Where we left off

The previous session explored three reference projects and then produced a
design answer for a fresh Python-ish systems language prototype. This session
created this sibling repository and wrote the handover docs. Nothing has been
implemented yet.

Locked design decisions:

- **Working name:** `snake`, file extension `.snake`, CLI binary `snake`
  (placeholder; renaming is cheap before M0 completes).
- **Language:** Python-ish when it helps ergonomics; not Python-compatible.
  Indentation syntax, static types with local inference, `requires`/`ensures`,
  no exceptions/unwinding, no GC.
- **Memory:** scalars copy, heap owners move, `.clone()` explicit,
  `ref T`/`mut ref T` parameter-only in borrow checker v0, no surface
  lifetime syntax, deterministic drops.
- **Compiler:** Rust 1.96 bootstrap, Cargo workspace, no Bazel.
- **Backend:** one LLVM native path via **textual LLVM IR**; compile/link with
  `/usr/bin/clang-19` (override with `SNAKE_CLANG`). Do not use `inkwell`/
  `llvm-sys`, Cranelift, a JIT, a C99 fallback, or WASM in the first
  prototype.
- **Interpreter:** one trace/oracle interpreter over the same typed HIR as
  native code; native is authoritative.
- **Contracts:** runtime checks first (with `file:line` constants); later a
  proof-lite checker for a bounded linear `Int`/`Bool` fragment that reports
  `proved` / `unknown` / `failed` honestly.
- **Explicit non-goals:** Python compatibility, proof assistant/dependent
  types, verified backend, self-hosting, multiple backends, lifetimes in
  surface syntax.
- **Runtime:** `#![no_std]` Rust staticlib, `panic = "abort"`, C ABI, linked
  by Clang; port to the new language only after the language stabilizes.

## Next task: M0 walking skeleton

The next session should implement `docs/plan.md` §M0. Order of work:

1. Read `docs/design.md` and `docs/plan.md` (this file is the current state).
2. Verify the host toolchain:
   - `rustc --version` → 1.96.0
   - `clang-19 --version` → 19.1.7
   - `/usr/lib/llvm-19/bin/` contains `clang`, `llc`, `opt`, `wasm-ld`.
3. Probe linking before writing the driver: emit a minimal `.ll` with a
   `main` calling an `extern "C"` function, compile a tiny `no_std` Rust
   staticlib (or a temporary C object if needed to validate flags), and link
   with `clang-19` on this host. Record the working flags in code comments or
   `docs/handover.md`.
4. Create the Cargo workspace and the three crates:
   `crates/cli` (binary `snake`), `crates/compiler`, `crates/runtime`.
5. Implement lexer → parser → minimal check → LLVM IR text → Clang driver →
   native executable for:
   ```python
   def main():
       print("hello")
   ```
   with `run`, `build`, `check`, `emit --emit=ll`.
6. Add `examples/hello.snake` and the M0 tests (`tests/run/hello`,
   a syntax-error UI test, an IR snapshot test).
7. Run the M0 exit commands from `docs/plan.md` and commit the result.

Acceptance:

```sh
cargo test
cargo run -p snake-cli -- check examples/hello.snake
cargo run -p snake-cli -- run examples/hello.snake        # prints hello
cargo run -p snake-cli -- emit examples/hello.snake --emit=ll
```

## Open decisions for M0

Resolve these during implementation and record the outcome here or in
`docs/design.md`:

- Final repo/language name and extension (currently `snake`/`.snake`).
- Whether `print` is a builtin intrinsic or a prelude function.
- Exact Clang link flags for the runtime staticlib on Ubuntu 20.04/Clang 19
  (test; do not assume).
- Diagnostic formatting and the golden-test directive syntax.
- Whether the IR snapshot test normalizes version-specific target lines.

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
- Do not start with a borrow checker or proof engine before M0/M1 are green.
- Do not let the interpreter diverge from native checks; oracle tests must
  compare failure kinds and locations too.
- Do not use `/usr/bin/clang` (10) by accident; resolve explicitly.
- Do not promise or assert unmeasured performance/size results.
