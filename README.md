# snake (working name)

> **Canonical role:** overview, quick start, and repository map (no decision changelog or measured totals).

A fresh Python-ish systems language prototype: static typing with local
inference, move semantics without surface lifetimes, explicit contracts with
proof-lite verdicts, a single LLVM native backend driven by textual IR, and
Rust interop in both directions: a stable C ABI and a pinned native Rust ABI
that can emit/consume native Rust functions and generated Rust crates. The
compiler bootstrap is Rust.

Working name and file extension (`.snake`) are placeholders and can change
cheaply before the language stabilizes.

## What is implemented

The prototype covers the M0–M4 language and toolchain slices:

- **Language and ownership:** `struct`/`enum`/`match`, prelude
  `Option[T]`/`Result[T, E]`, owned `Str` and `List[T]` with runtime
  allocation/free and leak checking, move-by-default with explicit `.clone()`,
  `ref`/`mut ref` parameters with borrow checking, deterministic drops,
  trapping arithmetic/bounds, struct/enum methods, associated functions,
  field/list-element place assignment, compound assignment, swap and parallel
  assignment, custom indexing methods (`op_index_get`/`op_index_set`), and
  user operator overloading (forward, reverse, in-place, reverse in-place,
  boolean short-circuit, generic operator methods, and field/list-element
  overloaded compound targets).
- **Contracts and tooling:** `requires`/`ensures` runtime checks with clause
  text and source locations, loop `invariant` checks, `assert`, deterministic
  `test "name":` blocks (`snake test`), relative module imports with explicit
  `pub` visibility, `as` qualifier aliases, `pub import` re-exports, and `pub`
  struct field visibility (module-private unmarked fields), the embedded snake
  prelude,
  proof-lite verdicts
  (`snake prove`: `proved`/`failed`/`unknown`), and a MIR trace/oracle
  interpreter (`snake trace`).
- **Interop and targets:** `extern "C":`/`export "C"` over the narrow C ABI
  (scalars, strings, lists including recursive lists, scalar/affine
  `Option`, and scalar/string `Result`), pinned native Rust ABI
  (`export "Rust"`/`extern "Rust"` and `--rust-crate`), library-mode static
  archives for Rust `std` hosts, and a freestanding zero-import
  `wasm32-unknown-unknown` library target (D029). General C FFI, WASI, and
  standalone wasm executables remain out of scope.
- **Packaging and acceleration:** warm native executable cache and measured
  baseline, filtered/listed tests, explicit `--strip-checks`, minimal
  `snake.toml`, canonical `snake fmt`, the Clang/LLVM matrix, `snake-dev`
  repository tooling, named modules with separate compilation for
  multi-module native executables, generic functions/methods, user generic
  structs/enums, generic operator methods with monomorphization and
  explicit call-site type arguments, qualified module access with import
  aliases, explicit `pub import` re-exports, `pub` struct field visibility,
  canonical in-memory module interfaces and fingerprints, a derived typed CFG
  analysis view over structured MIR, pure compile-time
  `const` declarations, typed textual LLVM IR primitives with opt-in
  `--opt`/`--cpu` profiles, fixed-width SIMD vectors, and structured
  `parallel_map`.

Current state, measured counts, pitfalls, and the immediate next slice live in
[docs/handover.md](docs/handover.md); language semantics are in
[docs/design.md](docs/design.md); milestone history and the forward roadmap are
in [docs/plan.md](docs/plan.md); research-backed staging for gated epics is in
[docs/forward-design.md](docs/forward-design.md); rationale and per-decision
verification are in [docs/decisions.md](docs/decisions.md). Do not duplicate
those facts here.

## Quick start

```sh
cargo test --workspace
./scripts/ci.sh                 # fmt check + workspace tests (clang-19)
./scripts/ci.sh clang-19 clang-20 clang-23   # Clang/LLVM matrix (D035)
cargo run -p snake-cli -- check examples/hello.snake
cargo run -p snake-cli -- run examples/hello.snake      # prints hello
cargo run -p snake-cli -- run examples/fib.snake        # 0 1 1 2 3 5 8 13 21 34
cargo run -p snake-cli -- trace examples/fib.snake      # trace events on stderr
cargo run -p snake-cli -- prove tests/prove/linear_true/input.snake
cargo run -p snake-cli -- test tests/test/passing/input.snake
cargo run -p snake-cli -- test tests/test/passing/input.snake --list
cargo run -p snake-cli -- test tests/test/passing/input.snake -k doubles
cargo run -p snake-cli -- emit examples/hello.snake --emit=ll
cargo run -p snake-cli -- build examples/hello.snake -o hello
./hello

# Rust interop (snake -> Rust): build the example cdylib bridge and link it
cargo build --release --manifest-path examples/rust_bridge/Cargo.toml
cargo run -p snake-cli -- run examples/rust_interop.snake \
  --link examples/rust_bridge/target/release/libsnake_bridge.so

# Rust interop (Rust -> snake): build a snake library + host runtime, then
# link a Rust std host against them (see examples/rust_host.rs)
mkdir -p /tmp/snake_example
cargo run -p snake-cli -- build examples/rust_library.snake --library \
  -o /tmp/snake_example/libsnake_example.a
cargo run -p snake-cli -- runtime --host \
  -o /tmp/snake_example/libsnake_runtime_host.a
rustc --edition=2024 examples/rust_host.rs \
  -L native=/tmp/snake_example -l static=snake_example \
  -l static=snake_runtime_host -o /tmp/snake_example/host
/tmp/snake_example/host    # prints "rust host: ok"

# Native Rust ABI (Rust -> snake): generate a native Rust crate and use it
# directly as a Cargo path dependency
cargo run -p snake-cli -- build examples/rust_native_library.snake \
  --rust-crate examples/rust_native_crate
cargo run --manifest-path examples/rust_native_host/Cargo.toml

# Native Rust ABI (snake -> Rust): plain #[no_mangle] Rust-ABI cdylib
cargo build --release --manifest-path examples/rust_native_bridge/Cargo.toml
cargo run -p snake-cli -- run examples/rust_native_interop.snake \
  --link examples/rust_native_bridge/target/release/libsnake_native_bridge.so

# Freestanding wasm32 library module (zero imports), run by a Node host
cargo run -p snake-cli -- build examples/wasm_library.snake --library \
  --target wasm32-unknown-unknown -o /tmp/wasm_library.wasm
node examples/wasm_host.mjs /tmp/wasm_library.wasm   # add=42, flip=01, sum=42
cargo run -p snake-cli -- emit tests/wasm/library.snake --emit=ll \
  --library --target wasm32-unknown-unknown

# Warm executable cache (D030): second build/run skips clang compile+link.
# Disable with SNAKE_CACHE=0; override the directory with SNAKE_CACHE_DIR.
cargo run -p snake-cli -- run examples/fib.snake
# Explicit check stripping (D032): `proved` removes only proof-lite-proved
# ensures checks; `all` removes every contract/assert check. Always prints a
# note; overflow/bounds traps stay.
cargo run -p snake-cli -- emit examples/fib.snake --emit=ll --strip-checks proved
# Performance baseline (ignored; prints min/median/mean, no assertions):
cargo test -p snake-cli --test baseline -- --ignored --nocapture

# Project manifest (D033): with snake.toml in the current directory
#   [package]
#   name = "my_app"
#   entry = "src/main.snake"
# the commands work without an explicit <file> and `build` defaults to `my_app`:
#   cargo run -p snake-cli -- run
#   cargo run -p snake-cli -- build --library --target wasm32-unknown-unknown

# Canonical formatter (D034): rewrites in place only when changed (silent);
# --check exits 1 without writing if the file is not formatted.
cargo run -p snake-cli -- fmt examples/hello.snake
cargo run -p snake-cli -- fmt --check examples/hello.snake
```

Command notes: `snake run` compiles a native executable through textual LLVM
IR + Clang; `snake trace` runs the same lowered MIR in the interpreter
(stdout is program output, stderr is trace events plus any trap line);
`snake prove` reports honest `proved`/`failed`/`unknown` verdicts for `ensures`
clauses (exit 1 if anything is `failed`); `snake test` runs `test "name":`
blocks deterministically on the interpreter, with `-k <text>` substring
filtering and `--list` name output (a filter matching nothing exits 2).
`build`/`run`/`emit` accept `--strip-checks <proved|all>` and always print a
removed-count note; interpreter commands stay fully checked. With `snake.toml`
in the current directory, omitted `<file>` resolves `entry` and default
outputs use `name`; explicit files ignore the manifest. `snake fmt` is silent
on success, never writes under `--check`, and preserves comments, strings, and
the token stream. `check` and `build` are silent on success; `print` appends a
newline.

Language semantics, ownership rules, operator overload surface, module
visibility, C/native/wasm ABI mappings, proof-lite fragment limits, and
non-goals are specified in [docs/design.md](docs/design.md). Machine
measurements are in [docs/handover.md](docs/handover.md),
[docs/benchmarks.md](docs/benchmarks.md), and
[docs/ci-matrix.md](docs/ci-matrix.md).

## Start here

1. [AGENTS.md](AGENTS.md) — rules, invariants, and canonical document roles.
2. [docs/handover.md](docs/handover.md) — current state, derived counts,
   pitfalls, immediate next slice, and host environment.
3. [docs/design.md](docs/design.md) — language, pipeline, ABI, toolchain, and
   deliberate non-goals.
4. [docs/decisions.md](docs/decisions.md) — decision rationale and audit trail
   (D001–D185).
5. [docs/plan.md](docs/plan.md) — milestone history, exit criteria, and
   forward roadmap.
6. [docs/forward-design.md](docs/forward-design.md) — research-backed
   forward-engineering directions, staging, and acceptance criteria for gated
   epics (design-only).
7. [docs/ci-matrix.md](docs/ci-matrix.md) — Clang/LLVM gate command, CI
   environment, and current measured matrix.
8. [docs/benchmarks.md](docs/benchmarks.md) — recorded development-loop timings
   with host, date, and reproduce command.
9. [docs/research-notes.md](docs/research-notes.md) — what was learned from the
   Blood, Rattle, Ahsare, and Rust sibling exploration that shaped the design.

## Repository layout

- `crates/compiler` — lexer, parser, AST, source-table import loader,
  resolver + types, typed HIR, borrow checker, owner lowering, structured MIR
  with contract `Check` statements, shared trap formatting, proof-lite
  (`prove.rs`), canonical formatter (`formatter.rs`), LLVM IR text emitter,
  Clang driver, and MIR interpreter.
  `build.rs` compiles and embeds the native runtime archives and the
  freestanding `wasm32-unknown-unknown` runtime object
  (`crates/runtime/src/wasm.rs`, requiring the `wasm32-unknown-unknown` rustup
  target).
- `crates/runtime` — `#![no_std]` Rust runtime with C ABI (`snake_print`,
  `snake_print_int`, `snake_print_bool`, `snake_str_concat`, `snake_str_eq`,
  `snake_str_clone`, `snake_alloc`, `snake_free`, `snake_runtime_finish`,
  `snake_abort`); shared `runtime_core.rs`, full `lib.rs` (panic handler +
  `rust_eh_personality` shim), host-compatible `host.rs`, and freestanding
  `wasm.rs`.
- `crates/cli` — the `snake` binary (`check`, `build`, `run`, `trace`,
  `test`, `prove`, `emit --emit=ll`, `fmt`, `runtime --host`; `--library` on
  `build`/`emit`; `--target wasm32-unknown-unknown` on `build`/`emit`) and
  integration test harnesses (`m0.rs`, `cache.rs`, `modules.rs`, `baseline.rs`,
  `strip.rs`, `manifest.rs`, `fmt.rs`, `interop.rs`, `rust_to_snake.rs`,
  `rust_native.rs`, `wasm.rs`, `oracle.rs`, `trace.rs`, `prove.rs`,
  `runner.rs`). `src/manifest.rs` is the dependency-free `snake.toml` parser.
- `crates/devtool` — std-only `snake-dev` repository tool (`refresh`,
  `counts`, `audit`, `outline`; D105/D113/D124/D125/D126).
- `examples/` — hello/fib, C-ABI interop bridges and hosts, native Rust ABI
  bridges/generated crates/hosts, and freestanding wasm library hosts.
- `tests/` — `ui/`, `run/`, `oracle/`, `trace/`, `prove/`, `test/`,
  `interop/`, `rust_to_snake/`, `rust_native/`, `wasm/`, and `strip/`
  fixtures and golden tests.
- `scripts/ci.sh` — local CI gate: `cargo fmt --all -- --check`, then
  `SNAKE_CLANG=<clang> cargo test --workspace` per requested Clang (default
  `clang-19`); `.github/workflows/ci.yml` runs the same gate in a Clang
  19/20/23 Ubuntu 24.04 matrix (all test helpers honor `SNAKE_CLANG`).
- `docs/` — canonical roles: current state and pitfalls (`handover.md`),
  semantics (`design.md`), research-backed gated directions
  (`forward-design.md`), milestone history/roadmap (`plan.md`), decision
  rationale (`decisions.md`), matrix evidence (`ci-matrix.md`), timings
  (`benchmarks.md`), and exploration notes (`research-notes.md`).

## Host toolchain

- Rust 1.96.0 (`rustc`, `cargo`) with the `wasm32-unknown-unknown` target
  installed (required by the compiler build for the freestanding wasm runtime).
- Clang 19: `/usr/bin/clang-19` (LLVM 19 tools under `/usr/lib/llvm-19/bin`);
  override with `SNAKE_CLANG`; clang drives `wasm-ld` for the wasm target.
  Matrix legs measured green with Clang 19.1.7, 20.1.8, and 23.1.9.
- Native executable cache: enabled by default under
  `$XDG_CACHE_HOME/snake` or `$HOME/.cache/snake`; caches executables
  (`exe-*`) and multi-module objects (`obj-*`); `SNAKE_CACHE=0` disables,
  `SNAKE_CACHE_DIR` overrides the directory.
- Node 22 (22.22.3 on the current host) for the wasm host tests/examples.
- Linux x86-64; default `clang` on this host is 10 and must not be used.
- No Bazel, no sudo assumption.
