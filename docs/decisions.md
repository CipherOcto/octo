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

## D007 — M1 language surface and semantics — 2026-12-24 — accepted

- **Functions:** parameters require `name: Type` annotations; return annotation
  `-> Type` is optional and defaults to `None`. `main` takes no parameters and
  must return `None` (calling `main` is `E0003`). Functions resolve in two
  passes, so calls may precede definitions and recursion works.
- **Locals:** block-scoped, declared by first assignment (`x = expr`), inferred
  type, mutable by default. Assigning a name visible in an enclosing scope
  reassigns that variable; local shadowing is not allowed. A `for` loop
  variable is a fresh binding in the loop's scope and may shadow an outer name.
  Use before assignment is `E0003`; assigning a different type is `E0004`.
- **Control flow:** `if`/`elif`/`else`, `while`, `break`, `continue`;
  `for i in start..end` is the M1 iteration form (lists arrive in M2). Range
  bounds are `Int`, evaluated once, and the range is half-open. The hidden
  iteration index is independent of the visible loop variable, so mutating `i`
  in the body does not change iteration. `break`/`continue` outside a loop is
  `E0005` (new code appended to D004's table).
- **Comparisons:** `== != < <= > >=` are left-associative and not chained;
  `a < b < c` is not a range test (use `and`).
- **Operators and precedence:** `or` < `and` < `not` < comparisons <
  `+ -` < `* / %` < unary `-` < primary/parentheses. `and`/`or` short-circuit
  in both native codegen and the interpreter. `+` adds `Int` or concatenates
  two `Str` values. `==`/`!=` work on `Int`, `Bool`, and `Str`; ordering
  comparisons require `Int`. There are no implicit conversions.
- **`Int` semantics:** 64-bit signed with trapping overflow for `+`, `-`,
  `*`, unary `-`. `/` and `%` truncate toward zero (Rust/C), not Python floor
  semantics; divisor zero and `INT64_MIN / -1` (or `% -1`) trap. Integer
  literals must fit in `i64`; `-9223372036854775808` is not a literal and must
  be formed by arithmetic such as `(-9223372036854775807) - 1`.
- **`Str`:** M1 picks `+` concatenation (not interpolation); `Bool` prints as
  `true`/`false`. `print` takes exactly one `Int`, `Bool`, or `Str` argument
  and appends a newline.
- **Returns:** `return` and `return expr`; a `None` function accepts only bare
  `return`, and a non-`None` function requires a value. A non-`None` function
  must return on every path (if with both branches returning counts; loops do
  not, even `while True`). Unreachable statements after a terminator are not
  diagnosed and are not emitted natively.

## D008 — Interpreter and trace CLI — 2026-12-24 — accepted

- The interpreter module (`interp.rs`) consumes the same typed HIR as LLVM
  codegen and enforces the same runtime traps/messages via `trap.rs`.
- CLI: `snake trace <file>` runs the typed-HIR interpreter. Program stdout goes
  to stdout; trace events and runtime error lines go to stderr. Exit code is 0
  on success and 1 on trap. The `--trace` flag spelling was not adopted; the
  trace mode is the explicit `trace` subcommand (matching the design layout's
  `run|check|build|emit|trace`). Library API: `interp::run` (silent, captures
  stdout/trap) and `interp::run_with_trace` (also returns trace text).
- Trace format (one event per line, two spaces of indentation per call depth):
  - `call name(args) | locals: ...` on function entry (params are locals);
  - `assign name = value | locals: ...` after assignment, including the
    implicit per-iteration assignment of a `for` loop variable;
  - `print value` before/with program output;
  - `return [value] | locals: ...` on function exit (including implicit
    `None` returns as bare `return`).
  - Values: `Int` decimal, `Bool` `true`/`false`, `Str` Rust debug-quoted with
    escapes, `None` as `None`. Locals are listed in local-id order as
    `name=value` pairs, or `(none)` when empty.
- A trap prints the shared message after the trace events on stderr.

## D009 — M1 runtime/LLVM ABI and trap semantics — 2026-12-24 — accepted

- LLVM value mapping: `Int` -> `i64`, `Bool` -> `i1`, `Str` ->
  `%Str = type { ptr, i64 }`, `None` -> no value. User functions are
  `@snake_fn_<name>` with their declared LLVM return type; `main` remains
  `i32 @main`. Parameters and locals are SSA args stored in entry-block
  `alloca`s; loop iteration counters use hidden `%for<loop_id>` allocas.
- Runtime C ABI added in M1: `snake_print_int(i64)`,
  `snake_print_bool(i8)` (IR zero-extends `i1` to `i8`, nonzero = true),
  `snake_str_concat(ptr, i64, ptr, i64) -> ptr`,
  `snake_str_eq(ptr, i64, ptr, i64) -> i8` (1 equal, 0 unequal; IR compares
  against 0). `snake_print(ptr, i64)` remains the `Str` print.
- String concatenation allocates with libc `malloc` (IR computes the total
  length and inserts it into the `%Str` value; runtime returns the byte
  pointer). M1 intentionally does not free these allocations; deterministic
  drop/ownership is M2 work. No leak-free claim is made for M1.
- Arithmetic traps: `llvm.sadd/ssub/smul.with.overflow.i64` intrinsics; unary
  `-` is `ssub.with.overflow(0, x)`. Division/remainder check divisor zero
  first, then `lhs == INT64_MIN && rhs == -1`, then `sdiv`/`srem`.
- Trap message format (shared by native and interpreter):
  `<source>:<line>:<col>: runtime error: <description>`, where `<source>` is
  the path passed on the CLI and the span is the operator token. Descriptions:
  `integer overflow in \`+\``, `integer overflow in \`-\``,
  `integer overflow in \`*\``, `integer overflow in unary \`-\``,
  `division by zero`, `remainder by zero`, `integer overflow in \`/\``,
  `integer overflow in \`%\``. Native `snake_abort` adds a newline and exits 1;
  the interpreter produces the same line and exit status.

## D010 — M1 diagnostics, oracle/trace tests, and IR snapshots — 2026-12-24 — accepted

- `E0005` (control-flow placement) is added to the stable code list in D004;
  type errors remain `E0004` with spans at the offending operator/operand/name
  or function name.
- Oracle tests: `tests/oracle/<name>/` has `input.snake`, `expected.stdout`,
  `expected.exit`, optional `expected.stderr`. `crates/cli/tests/oracle.rs`
  compiles once to HIR, runs `interp::run`, and runs native `snake run` from
  the repo root; both must match the expected stdout/stderr/exit exactly (so
  trap description and `path:line:col` must agree). M1 cases: `fib`,
  `fizzbuzz`, `control_flow`, `overflow_add`, `div_zero`, `div_overflow`,
  `neg_overflow`.
- Trace tests: `tests/trace/<name>/` has `input.snake`, `expected.stdout`,
  `expected.stderr`, `expected.exit`; `crates/cli/tests/trace.rs` runs
  `snake trace` and compares all three exactly. M1 cases: `basic`, `trap`.
  Trace events and traps share stderr, with traps last.
- UI tests add `type_error` (E0004 span) and `ir_arith` (exact LLVM snapshot
  showing overflow intrinsic blocks and `if` control flow). IR snapshots are
  exact and now include the full module header (`%Str`, runtime declarations,
  LLVM intrinsics), raw string globals plus `%Str` descriptor globals, and
  trap message globals. Trap strings embed the source path passed to the
  compiler, so snapshots are intentionally path-sensitive (tests run from the
  repo root with fixed relative paths). No normalization is done.
- Measured 2026-12-24: `cargo test` passes 33 compiler unit tests, 7 CLI
  `m0.rs` integration tests, 1 oracle suite test (7 cases), and 1 trace suite
  test (2 cases). Timings were not recorded.
