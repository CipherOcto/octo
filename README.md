# snake (working name)

A fresh Python-ish systems language prototype: static typing with local
inference, move semantics without surface lifetimes, explicit contracts with
proof-lite verdicts, and a single LLVM native backend driven by textual IR.
The compiler bootstrap is Rust.

Working name and file extension (`.snake`) are placeholders and can change
cheaply before the language stabilizes.

## Status

**M2 data and ownership is complete** on top of the M0/M1 core:
`struct`/`enum`/`match`, prelude `Option[T]`/`Result[T, E]`, owned `Str` and
`List[T]` with runtime allocation/free and leak checking, move-by-default with
explicit `.clone()`, `ref`/`mut ref` parameters with a borrow checker,
deterministic drops (including early `return`/`break`/`continue`), list bounds
traps, and a MIR trace/oracle interpreter (`snake trace`). Contracts and
proof-lite (M3) are next (see [docs/plan.md](docs/plan.md)).

Measured on the current host (2026-12-24): `cargo test --workspace` passes
(30 compiler unit tests, 7 CLI `m0.rs` integration tests, 1 oracle suite test
covering 10 cases, 1 trace suite test covering 3 cases); `cargo fmt --check`
is clean. No performance timings are recorded yet.

## Quick start

```sh
cargo test --workspace
cargo run -p snake-cli -- check examples/hello.snake
cargo run -p snake-cli -- run examples/hello.snake      # prints hello
cargo run -p snake-cli -- run examples/fib.snake        # 0 1 1 2 3 5 8 13 21 34
cargo run -p snake-cli -- trace examples/fib.snake      # trace events on stderr
cargo run -p snake-cli -- emit examples/hello.snake --emit=ll
cargo run -p snake-cli -- build examples/hello.snake -o hello
./hello
```

`snake run` compiles a native executable through LLVM IR + Clang and runs it;
`snake trace` runs the same lowered MIR in the interpreter (stdout is program
output, stderr is trace events plus any trap line); `check` and `build` are
silent on success. `print` appends a newline.

M2 semantics in brief: `/` and `%` truncate toward zero (`-7 / 2 == -3`),
comparisons do not chain (use `and`), `Str` concatenation uses `+`, and
overflows, division-by-zero, and list bounds failures abort with
`path:line:col: runtime error: <description>`. Affine values (`Str`, `List`,
structs/enums containing owners) move on assignment/return/argument passing;
use `.clone()` on a place or pass a variable to a `ref`/`mut ref` parameter.
Function parameters bind references with `x: ref T` or `x: mut ref T`, and
calls pass the variable directly. Full decisions are in
[docs/decisions.md](docs/decisions.md).

## Start here

1. [AGENTS.md](AGENTS.md) — rules and invariants for agent sessions.
2. [docs/handover.md](docs/handover.md) — current state, pitfalls, and the
   next task (M3).
3. [docs/design.md](docs/design.md) — language, pipeline, toolchain, and
   deliberate non-goals.
4. [docs/decisions.md](docs/decisions.md) — decision audit trail (D001–D013).
5. [docs/plan.md](docs/plan.md) — milestones with exit criteria.
6. [docs/research-notes.md](docs/research-notes.md) — what was learned from the
   Blood, Rattle, and Ahsare exploration that shaped the design.

## Repository layout (M2)

- `crates/compiler` — lexer, parser, AST, resolver + types, typed HIR, borrow
  checker, owner lowering, structured MIR, shared trap formatting, LLVM IR
  text emitter, Clang driver, MIR interpreter. `build.rs` compiles and embeds
  the runtime staticlib.
- `crates/runtime` — `#![no_std]` Rust staticlib with C ABI (`snake_print`,
  `snake_print_int`, `snake_print_bool`, `snake_str_concat`, `snake_str_eq`,
  `snake_str_clone`, `snake_alloc`, `snake_free`, `snake_runtime_finish`,
  `snake_abort`).
- `crates/cli` — the `snake` binary (`check`, `build`, `run`, `trace`,
  `emit --emit=ll`) and integration test harnesses (`m0.rs`, `oracle.rs`,
  `trace.rs`).
- `examples/hello.snake`, `examples/fib.snake`, `tests/run/`, `tests/ui/`,
  `tests/oracle/`, `tests/trace/` — fixtures and golden tests.
- `docs/` — handover, design, plan, decision log, research notes.

## Host toolchain

- Rust 1.96.0 (`rustc`, `cargo`)
- Clang 19: `/usr/bin/clang-19` (LLVM 19 tools under `/usr/lib/llvm-19/bin`);
  override with `SNAKE_CLANG`
- Linux x86-64; default `clang` on this host is 10 and must not be used.
- No Bazel, no sudo assumption.
