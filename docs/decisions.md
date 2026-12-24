# Decision log

Audit trail for open decisions settled during implementation. Decisions here
are normative alongside `docs/design.md`; if code and a decision disagree, fix
the code or record a superseding entry.

Format: `DNNN — title`, date, status, decision, evidence/rationale. Append new
entries; do not rewrite old ones except to mark `superseded by DNNN`.

## D001 — Working name and extension — 2026-12-24 — provisional

Kept `snake` as the language/repo name, `.snake` as the file extension, and
`snake` as the CLI binary. Renaming is still a mechanical change (no
compatibility promise yet), but nothing in M0 depends on the name.

## D002 — `print` is a builtin intrinsic — 2026-12-24 — accepted

`print` is resolved by the checker as a compiler builtin, not a prelude
function. M0 signature: exactly one `Str` argument; the runtime function
`snake_print(ptr, i64)` writes the bytes followed by a single newline (`\n`) to
stdout. `print` cannot be redefined by a user function (`E0003`).

Evidence: M0 has no modules or prelude file, so a prelude function would
require loading implicit source; a builtin keeps the M0 pipeline linear.
Revisit when the minimal prelude arrives in M3.

## D003 — Toolchain and link command — 2026-12-24 — accepted, measured

Host: Ubuntu 20.04.6, Rust 1.96.0, `/usr/bin/clang-19` 19.1.7.

- The working link command on this host is:
  `clang-19 -O0 -g <module.ll> <libsnake_runtime.a> -o <output>`.
  No extra link flags or libraries are needed; the runtime's only unresolved
  symbols are libc `write` and `_exit`, resolved by Clang's default libc link.
- Emitted IR uses `target triple = "x86_64-pc-linux-gnu"`, the host Clang
  default triple. With `x86_64-unknown-linux-gnu` Clang emitted
  `-Woverride-module`; matching the host triple removes the warning. The
  conceptual target remains Linux x86-64 GNU.
- The runtime staticlib defines a no-op `extern "C" fn rust_eh_personality`.
  The toolchain's precompiled `core` objects are built for unwinding; when a
  runtime panic helper pulls a `core` object in, its DWARF unwind table
  references `rust_eh_personality`, and the link failed with
  `undefined reference to rust_eh_personality`. With `panic = "abort"` no
  unwinding occurs, so the stub is sound for this runtime.
- Runtime delivery: `crates/compiler/build.rs` compiles
  `crates/runtime/src/lib.rs` with `rustc` (`--edition=2024`,
  `--crate-type=staticlib`, `-C panic=abort`, `-C opt-level=2`,
  `-C debuginfo=0`, `-C overflow-checks=off`, `-C debug-assertions=off`) into
  `OUT_DIR`, and `snake-compiler` embeds the archive with `include_bytes!`.
  At build/run time the driver writes the archive to a unique temporary file,
  links, and deletes it. `SNAKE_RUNTIME=<path>` overrides the embedded archive.
- Why not a Cargo dependency on `snake-runtime`: `cargo test` builds test
  dependencies with unwinding and `std`, which conflicts with the runtime's
  `#![no_std]` panic handler (`E0152: duplicate lang item panic_impl` and
  `unwinding panics are not supported without std`). The runtime crate is
  still a workspace member (`cargo build -p snake-runtime` produces the same
  staticlib); it sets `test = false`, `doctest = false` because it has no Rust
  test harness and is exercised by native run/build tests instead.
- `snake` binary is self-contained for linking (except for `clang-19` at run
  time): `cargo run -p snake-cli -- run ...` works without a prior build of
  the runtime crate.

## D004 — Diagnostic format and codes — 2026-12-24 — accepted

Diagnostics go to stderr and exit with code 1 (exit code 2 is CLI usage error;
0 is success, including silent `check` and `build`):

```text
error[E0001]: <message>
  --> <path>:<line>:<col>
  help: <hint>
```

The `help:` line is omitted when there is no hint. Lines and columns are
1-based; columns count Unicode scalar values. Paths are printed exactly as
passed on the command line.

Stable codes for M0:

| Code | Meaning |
| --- | --- |
| `E0001` | syntax error (lexer/parser) |
| `E0002` | indentation error (mixed tabs/spaces, inconsistent dedent) |
| `E0003` | name error (missing `main`, duplicate/builtin/unknown names) |
| `E0004` | type error (argument count/type) |

Lexer and parser stop at the first error. Resolution collects all diagnostics
and sorts them by source span, then code.

## D005 — Golden-test conventions — 2026-12-24 — accepted

Tests are file-based directories under `tests/`; there are no directive
comments in source files.

- `tests/run/<name>/input.snake` plus `expected.stdout`, `expected.exit`, and
  optional `expected.stderr`: run with `snake run input.snake` from the repo
  root, compare stdout, stderr, and exit code.
- `tests/ui/<name>/input.snake` plus `expected.stderr`: run with
  `snake check input.snake` from the repo root, expect exit code 1, empty
  stdout, and exact stderr.
- `tests/ui/<name>/input.snake` plus `expected.ll`: run with
  `snake emit input.snake --emit=ll`, expect exit 0, empty stderr, and exact
  stdout. There is no normalization: the IR snapshot is exact, including the
  fixed `source_filename = "snake"` and `target triple`. A different Clang/LLVM
  or codegen change that alters text must update the snapshot explicitly.

The M0 harness lives in `crates/cli/tests/m0.rs` and uses only the standard
library. Unit tests live next to lexer/parser/resolver/IR code.

## D006 — M0 language and CLI scope — 2026-12-24 — accepted

- Functions are parameterless and have no return annotations in M0; calls
  take no arguments. `main` is required and returns process exit code 0.
- Only bare `return` is accepted. `return <expr>` is a syntax error (`E0001`).
  In `main` a bare `return` emits `ret i32 0`; in other functions it emits
  `ret void`. Statements after a `return` in the same M0 function are not
  emitted (there are no basic blocks yet, and instructions after a terminator
  are invalid IR).
- Non-main snake functions are emitted as `@snake_fn_<name>` with `void`
  return; `main` is emitted as `@main`.
- `print` takes one `Str`; the only `Str` expression in M0 is a string literal.
- Indentation: spaces-only or tabs-only indentation are both accepted; mixing
  tabs and spaces within a line or between a block and its parent/sibling is
  `E0002`. Tab stops are 8 columns. Indentation width uses display width after
  expanding tabs. Blank lines and comment-only lines do not affect layout.
- CLI commands implemented in M0: `check <file>`, `build <file> [-o <path>]`
  (default `a.out`, silent on success), `run <file>` (temporary executable is
  removed afterwards), `emit <file> --emit=ll`. `emit` requires `--emit=ll`;
  other stages are rejected with exit code 2 and are not advertised in
  `--help`. No `--trace`, `--emit=ast|hir|mir`, `fmt`, or other unimplemented
  flags are listed.
- Environment: `SNAKE_CLANG` selects the Clang executable (checked with
  `--version`; never falls back to `clang` 10); `SNAKE_RUNTIME` overrides the
  embedded runtime archive.
- Runtime failure paths: `snake_abort(ptr, i64)` writes a message to stderr and
  exits 1; M0 generated code declares it but emits no runtime failure path yet
  (bounds/overflow/contracts arrive in later milestones).
