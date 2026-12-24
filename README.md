# snake (working name)

A fresh Python-ish systems language prototype: static typing with local
inference, move semantics without surface lifetimes, explicit contracts with
proof-lite verdicts, and a single LLVM native backend driven by textual IR.
The compiler bootstrap is Rust.

Working name and file extension (`.snake`) are placeholders and can change
cheaply before the language stabilizes.

## Status

**M0 walking skeleton is complete.** `snake` lexes, parses, checks, emits
textual LLVM IR, and links a native executable through `clang-19` plus the
embedded `no_std` runtime staticlib. The M0 slice supports parameterless
`def` functions, `print("...")` calls, bare `return`, and string/int literals.
There is no interpreter or trace mode yet; M1 is next (see
[docs/plan.md](docs/plan.md)).

Measured on the current host (2026-12-24): `cargo test` passes (24 compiler
unit tests + 7 CLI integration tests). Timings are not yet recorded.

## Quick start

```sh
cargo test
cargo run -p snake-cli -- check examples/hello.snake
cargo run -p snake-cli -- run examples/hello.snake      # prints hello
cargo run -p snake-cli -- emit examples/hello.snake --emit=ll
cargo run -p snake-cli -- build examples/hello.snake -o hello
./hello
```

`snake run` compiles a native executable through LLVM IR + Clang and runs it;
`check` and `build` are silent on success. `print` appends a newline.

## Start here

1. [AGENTS.md](AGENTS.md) — rules and invariants for agent sessions.
2. [docs/handover.md](docs/handover.md) — current state and the next task
   (M1).
3. [docs/design.md](docs/design.md) — language, pipeline, toolchain, and
   deliberate non-goals.
4. [docs/decisions.md](docs/decisions.md) — decision audit trail (M0 open
   decisions resolved, with evidence).
5. [docs/plan.md](docs/plan.md) — milestones with exit criteria.
6. [docs/research-notes.md](docs/research-notes.md) — what was learned from the
   Blood, Rattle, and Ahsare exploration that shaped the design.

## Repository layout (M0)

- `crates/compiler` — lexer, parser, AST, resolver + minimal types, typed HIR,
  LLVM IR text emitter, Clang driver. `build.rs` compiles and embeds the
  runtime staticlib.
- `crates/runtime` — `#![no_std]` Rust staticlib with C ABI (`snake_print`,
  `snake_abort`).
- `crates/cli` — the `snake` binary (`check`, `build`, `run`, `emit --emit=ll`)
  and the file-based integration test harness.
- `examples/hello.snake`, `tests/run/`, `tests/ui/` — fixtures and golden
  tests.
- `docs/` — handover, design, plan, decision log, research notes.

## Host toolchain

- Rust 1.96.0 (`rustc`, `cargo`)
- Clang 19: `/usr/bin/clang-19` (LLVM 19 tools under `/usr/lib/llvm-19/bin`);
  override with `SNAKE_CLANG`
- Linux x86-64; default `clang` on this host is 10 and must not be used.
- No Bazel, no sudo assumption.
