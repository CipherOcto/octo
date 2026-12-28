# Decision log

> **Canonical role:** decision rationale and decision history (the only home for per-decision details and historical verification).

Audit trail for open decisions settled during implementation. Decisions here
are normative alongside `docs/design.md`; if code and a decision disagree, fix
the code or record a superseding entry.

Format: `DNNN — title`, date, status, decision, evidence/rationale. Append new
entries; do not rewrite old ones except to mark `superseded by DNNN`.

## D001 — Working name and extension — 2026-12-24 — provisional

Kept `octo` as the language/repo name, `.octo` as the file extension, and
`octo` as the CLI binary. Renaming is still a mechanical change (no
compatibility promise yet), but nothing in M0 depends on the name.

## D002 — `print` is a builtin intrinsic — 2026-12-24 — accepted

`print` is resolved by the checker as a compiler builtin, not a prelude
function. M0 signature: exactly one `Str` argument; the runtime function
`octo_print(ptr, i64)` writes the bytes followed by a single newline (`\n`) to
stdout. `print` cannot be redefined by a user function (`E0003`).

Evidence: M0 has no modules or prelude file, so a prelude function would
require loading implicit source; a builtin keeps the M0 pipeline linear.
Revisit when the minimal prelude arrives in M3.

## D003 — Toolchain and link command — 2026-12-24 — accepted, measured

Host: Ubuntu 20.04.6, Rust 1.96.0, `/usr/bin/clang-19` 19.1.7.

- The working link command on this host is:
  `clang-19 -O0 -g <module.ll> <libocto_runtime.a> -o <output>`.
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
  `OUT_DIR`, and `octo-compiler` embeds the archive with `include_bytes!`.
  At build/run time the driver writes the archive to a unique temporary file,
  links, and deletes it. `OCTO_RUNTIME=<path>` overrides the embedded archive.
- Why not a Cargo dependency on `octo-runtime`: `cargo test` builds test
  dependencies with unwinding and `std`, which conflicts with the runtime's
  `#![no_std]` panic handler (`E0152: duplicate lang item panic_impl` and
  `unwinding panics are not supported without std`). The runtime crate is
  still a workspace member (`cargo build -p octo-runtime` produces the same
  staticlib); it sets `test = false`, `doctest = false` because it has no Rust
  test harness and is exercised by native run/build tests instead.
- `octo` binary is self-contained for linking (except for `clang-19` at run
  time): `cargo run -p octo-cli -- run ...` works without a prior build of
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
| `E0005` | control-flow placement error (`break`/`continue` outside a loop) (D010) |
| `E0006` | ownership/borrow error (use-after-move, move out of place, borrow conflict) (D011, D012) |
| `E0007` | match error (non-exhaustive or duplicate arm) (D011) |

Lexer and parser stop at the first error. Resolution collects all diagnostics
and sorts them by source span, then code.

## D005 — Golden-test conventions — 2026-12-24 — accepted

Tests are file-based directories under `tests/`; there are no directive
comments in source files.

- `tests/run/<name>/input.octo` plus `expected.stdout`, `expected.exit`, and
  optional `expected.stderr`: run with `octo run input.octo` from the repo
  root, compare stdout, stderr, and exit code.
- `tests/ui/<name>/input.octo` plus `expected.stderr`: run with
  `octo check input.octo` from the repo root, expect exit code 1, empty
  stdout, and exact stderr.
- `tests/ui/<name>/input.octo` plus `expected.ll`: run with
  `octo emit input.octo --emit=ll`, expect exit 0, empty stderr, and exact
  stdout. There is no normalization: the IR snapshot is exact, including the
  fixed `source_filename = "octo"` and `target triple`. A different Clang/LLVM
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
- Non-main octo functions are emitted as `@octo_fn_<name>` with `void`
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
- Environment: `OCTO_CLANG` selects the Clang executable (checked with
  `--version`; never falls back to `clang` 10); `OCTO_RUNTIME` overrides the
  embedded runtime archive.
- Runtime failure paths: `octo_abort(ptr, i64)` writes a message to stderr and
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
- CLI: `octo trace <file>` runs the typed-HIR interpreter. Program stdout goes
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
  `@octo_fn_<name>` with their declared LLVM return type; `main` remains
  `i32 @main`. Parameters and locals are SSA args stored in entry-block
  `alloca`s; loop iteration counters use hidden `%for<loop_id>` allocas.
- Runtime C ABI added in M1: `octo_print_int(i64)`,
  `octo_print_bool(i8)` (IR zero-extends `i1` to `i8`, nonzero = true),
  `octo_str_concat(ptr, i64, ptr, i64) -> ptr`,
  `octo_str_eq(ptr, i64, ptr, i64) -> i8` (1 equal, 0 unequal; IR compares
  against 0). `octo_print(ptr, i64)` remains the `Str` print.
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
  `integer overflow in \`%\``. Native `octo_abort` adds a newline and exits 1;
  the interpreter produces the same line and exit status.

## D010 — M1 diagnostics, oracle/trace tests, and IR snapshots — 2026-12-24 — accepted

- `E0005` (control-flow placement) is added to the stable code list in D004;
  type errors remain `E0004` with spans at the offending operator/operand/name
  or function name.
- Oracle tests: `tests/oracle/<name>/` has `input.octo`, `expected.stdout`,
  `expected.exit`, optional `expected.stderr`. `crates/cli/tests/oracle.rs`
  compiles once to HIR, runs `interp::run`, and runs native `octo run` from
  the repo root; both must match the expected stdout/stderr/exit exactly (so
  trap description and `path:line:col` must agree). M1 cases: `fib`,
  `fizzbuzz`, `control_flow`, `overflow_add`, `div_zero`, `div_overflow`,
  `neg_overflow`.
- Trace tests: `tests/trace/<name>/` has `input.octo`, `expected.stdout`,
  `expected.stderr`, `expected.exit`; `crates/cli/tests/trace.rs` runs
  `octo trace` and compares all three exactly. M1 cases: `basic`, `trap`.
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


## D011 — M2 declarations, types, and matching — 2026-12-24 — accepted

- **Declarations:** top-level `struct Name:` with indented `field: Type`
  entries and `enum Name:` with indented variants (`Variant` or
  `Variant(Type, ...)`) may appear in any order alongside `def`. Structs are
  constructed positionally (`Point(1, 2)`). User enum variants are qualified
  (`Color.Red`, `Shape.Line(1, 2)`), with `()` optional for zero-field
  variants. Namespaces are checked for duplicate struct/enum/function names,
  duplicate fields, duplicate variants, and collisions with reserved prelude
  names (`E0003`/`E0004`).
- **Prelude types:** `Option[T]` (`Some(x)`, `None`) and
  `Result[T, E]` (`Ok(x)`, `Err(e)`) are built-in enum-like types and use
  unqualified patterns/constructors. `Some(x)` infers `Option[T]` from `x`;
  `None`, `Ok`, `Err`, and empty list literals require an expected type
  (annotation, return type, or argument type). Other generic declarations
  are deferred past M2; only `List[T]`, `Option[T]`, and `Result[T, E]`
  instantiations are accepted, and unknown generic names/arity errors are
  `E0004`.
- **Local annotations:** `name: Type = expr` declares a local with an
  explicit type; `name = expr` keeps M1 inference. Annotation is not a cast
  and does not allow re-declaring an existing name. Types are checked for
  infinite-size value cycles (`struct Node: next: Option[Node]` is rejected
  with an E0004 recursive-type diagnostic, since enums are represented inline
  without indirection).
- **Expressions:** postfix `.field`, `[index]`, and `.clone()`; list literals
  `[a, b]`; `len(x)` for `List[T]` and `Str` returning `Int`. Indexing is
  read-only in M2 and requires a `List[T]` and an `Int` index; there is no
  field/index assignment syntax. `.clone()` is a builtin method restricted to
  place expressions (a variable, field, or list-element chain). `for x in xs`
  iterates a list by value only when the element type is `Copy`; affine
  elements must be reached with a range and `xs[i].clone()`.
- **`match`:** statement-only (`match expr:` with `case Pattern:` arms).
  Patterns cover all variants of the scrutinee type: `Some(x)`, `None`,
  `Ok(v)`, `Err(e)`, `Enum.Variant(bindings)`, and `Enum.Unit`;
  `_` is a discard binding. Non-exhaustive matches and duplicate arms are
  `E0007`; pattern arity/type/binding errors are `E0004`. Bindings are
  by-value locals scoped to the arm, and matching an affine scrutinee moves
  it. Struct methods and closures were deferred beyond M2 (methods were added later in D037; closures remain deferred).
- **Codes:** `E0006` covers ownership/borrow diagnostics and `E0007` covers
  match diagnostics, appended to the D004 table.

## D012 — M2 ownership, borrowing, drops, and memory representation — 2026-12-24 — accepted

- **Copy vs affine:** `Int`, `Bool`, and `None` copy. `Str` and `List[T]`
  are always affine (even `List[Copy]`). A `struct` copies iff every field
  copies; an `enum`, `Option[T]`, or `Result[T, E]` copies iff every variant
  field copies. Affine values move by default on assignment, argument
  passing, return, aggregate construction, and match; reuse after a move is
  `E0006` with a `.clone()` or `ref` hint. Reading a field or list element
  whose type is affine in a non-owning context (print/len/comparison) is a
  borrowed read view; moving such a value requires `.clone()` (`E0006`).
- **References:** `name: ref T` and `name: mut ref T` (with `mut` in the type
  annotation) are allowed only on function parameters. The call site passes a
  variable directly (no call-site `ref` keyword), and that argument must be a
  local variable or another `ref` parameter. Borrows are call-scoped:
  conflicting borrows in one call (mutable alongside any other borrow of the
  same variable) are `E0006`, as are moves/assignments while borrowed.
  Assigning to an immutable `ref` parameter is `E0006`; assigning to a
  `mut ref` parameter stores through the reference, dropping the old value.
  `for x in xs` holds an immutable borrow of a local list for the loop body.
  Branch merges union moved/borrow state and loop analysis uses a conservative
  fixed point. References do not escape calls, cannot be returned, and have no
  surface lifetime syntax.
- **Drops:** owned locals are dropped deterministically in reverse
  declaration order at scope exit, including early `return`, `break`, and
  `continue` paths that leave the scope. Match bindings drop at arm exit;
  moved-from locals are not dropped again; value parameters drop at function
  exit; `ref`/`mut ref` parameters are never dropped. Lowered temporaries are
  hidden locals scoped to the enclosing block and drop at that scope's exit
  unless moved out.
- **Representation and runtime:** `Str` is `%T.Str = { ptr, i64, i1 }`; the
  `i1` flag marks whether the buffer is owned. String literals are static
  with `owned = false`; concatenation and `.clone()` allocate through
  `octo_alloc` (via `octo_str_concat`/`octo_str_clone`) with
  `owned = true`. `List[T]` is `{ ptr, i64 }` over a `octo_alloc` buffer,
  including zero-length lists, freed by `octo_free`. Structs are LLVM
  aggregates; enums are `{ i64 tag, payload0, ... }` with one identified
  payload struct per variant and no heap payload. Drop/clone recursively
  release/copy `Str`, list buffers, and aggregate fields; there are no
  user-defined destructors.
- **Runtime ABI/checks:** added `octo_alloc(i64) -> ptr`,
  `octo_free(ptr)`, `octo_str_clone(ptr, i64) -> ptr`, and
  `octo_runtime_finish()`. The runtime tracks live allocations with an
  atomic counter (`octo_str_concat` is tracked too), ignores null frees,
  and aborts on negative allocation size, double free, or any leak reported
  by `octo_runtime_finish` after the user `main` returns normally
  (`octo runtime: memory leak detected`). List indexing traps with
  `IndexOutOfBounds` (`list index out of bounds`) when the span covers the `[`
  token and the index is `< 0` or `>= len`; native and interpreter use the
  shared trap formatter. Traps abort before the leak check runs.
- **Interpreter parity:** the interpreter consumes the same MIR and models
  moves, drops, references (ref parameters alias the caller's slot), clone
  copies, bounds traps, and arithmetic traps. It does not reproduce the
  native leak counter; native execution remains authoritative and the oracle
  suite runs both sides.

## D013 — M2 MIR pipeline, LLVM helpers, tests, and snapshots — 2026-12-24 — accepted

- **Pipeline:** M2 adds `borrow::check` and `lower::lower`, producing a
  structured ownership MIR (`mir.rs`) with explicit temporaries, moves, and
  `Drop` statements. Both LLVM codegen and the interpreter consume this MIR.
  Contracts and a separate CFG MIR remain M3 work; `compile_to_mir` is the
  new library entry point and `compile_source_to_ll`/`emit_ll` operate on MIR.
- **LLVM IR:** type definitions use `%T.Str`, `%T.L_<key>` for lists,
  `%T.S_<name>` for structs, `%T.E_<name>` plus `%T.P_<key>_<variant>` for
  enums/Option/Result. Each non-Copy type gets generated
  `@octo_drop_<key>`/`@octo_clone_<key>` helpers. Drop flags are hidden
  `%d<id>` i1 allocas; loop counters are `%fl<loop_id>` allocas for both
  range and list loops. User functions stay `@octo_fn_<name>`; `@main`
  calls the user main body, then `@octo_runtime_finish`, and returns 0.
  Bounds checks compare against list length and branch to a source-located
  `octo_abort` trap block.
- **Trace:** hidden compiler/pattern temps are excluded from trace `locals`
  and `assign` events, preserving the M1 `basic`/`trap` goldens. New M2
  values render as `Point(1, 2)`, `[1, 2]`, `Some(7)`, `None`, `Ok(1)`,
  `Err("x")`, and `Enum.Variant(...)`; ref parameters display the aliased
  value at call/return and mutation logs the assignment in the callee.
- **Tests:** measured on this host: `cargo test` passes 30 compiler unit
  tests, 7 CLI `m0.rs` tests, 1 oracle suite test with 10 cases, and 1 trace
  suite test with 3 cases; `cargo fmt --check` is clean. New UI cases:
  `ownership_move`, `ownership_borrow`, `ownership_move_field`,
  `match_non_exhaustive` (diagnostic goldens) and `ir_m2` (IR snapshot);
  `ir_hello`/`ir_arith` snapshots were deliberately updated for the M2
  module header, `@octo_fn_main` wrapper, and temporaries. New oracle cases:
  `m2_data`, `m2_drops`, `m2_bounds`; new trace case: `move`. Heap cases
  exit 0 under the runtime leak counter, satisfying the M2 leak-free
  criterion without valgrind/ASan. No performance timings were recorded.

## D014 — M3 front end: source-aware spans, contracts, tests, imports/prelude — 2026-12-24 — accepted

- **Source table:** `Span` carries a `source: u32` index; `lex_with_source`
  tags every token (and lexer/parser diagnostic) with the file id, and
  `Program.sources` in HIR/MIR maps ids to display paths. Entry 0 is the root
  file path exactly as passed to the compiler; single-file `Span::new` remains
  source 0 for existing tests. `Diagnostic::render_with_sources` selects the
  path per span; `CompileError { sources, diagnostics }` is the new library
  error type for `compile_to_hir`/`compile_to_mir` so CLI and integration
  tests render imported-file diagnostics with the correct path. Runtime traps
  and check failures resolve their source path from the span's source id.
- **Contract/invariant syntax:** `requires`/`ensures` clauses appear at the top
  of a function body before executable statements (`E0001` if late);
  `invariant` clauses appear at the top of a loop body before statements
  (`E0001` if late or outside loops); all clause expressions must be `Bool`
  (`E0004`). `result` names the return value in `ensures` only when the return
  type is `Int` or `Bool`; other functions referencing `result` get `E0004`.
  `requires` sees only parameters; `ensures` sees parameters plus `result`.
  Clause text is normalized from the AST for failure messages and `prove`
  output.
- **Assertions/tests:** `assert expr` is a statement (`Bool` required).
  Top-level `test "name":` blocks resolve to hidden synthetic functions
  `__octo_test_N` appended after user functions; duplicate test names are
  `E0003`. Tests are not callable from user code. A program with tests and no
  `main` gets a synthetic empty `main`, relaxing the M1 missing-`main` error
  only for test-bearing files.
- **Imports/prelude:** `import "relative/path.octo"` loads files relative to
  the importing source path; `import prelude` loads the compiler-embedded
  prelude written in octo (`min`, `max`, `abs`, source name `<prelude>`).
  Imported declarations merge into one flat namespace in deterministic order
  (root declarations first, then imports depth-first in declaration order);
  repeated normalized paths are loaded once. Missing files, empty/absolute
  paths, and cycles are `E0008` (new code appended to the D004 table).
  `print`/`len` remain compiler intrinsics; this revisits D002's prelude note:
  the minimal prelude is explicit opt-in and does not replace builtins.
- **Pipeline/API:** `lib.rs` owns the import loader (`PRELUDE_SOURCE`,
  path normalization) and calls `resolve::resolve(&ast, &sources)`.

## D015 — M3 runtime checks, proof-lite, CLI, and fixtures — 2026-12-24 — accepted

- **Runtime lowering:** contracts, loop invariants, and assertions lower to
  `mir::Stmt::Check(mir::Check { kind, cond, span, function, clause })` with
  `CheckKind::{Requires, Ensures, Invariant, Assert}`. `requires` checks run
  at function entry in source order; `ensures` checks run at every `return`
  and on implicit `None` fall-through before drops, with the hidden `result`
  local assigned from the return value first; `invariant` checks run at the
  start of each loop iteration for `while` and both `for` forms; `assert`
  checks run in place. Both LLVM and the interpreter consume `Check` and abort
  with the shared message format
  `<source>:<line>:<col>: runtime error: requires|ensures|invariant clause
  `<text>` failed in function `<name>`` (assert:
  `assertion `<text>` failed`). Hidden `result` locals are excluded from trace
  output. Checks are always emitted regardless of proof verdicts; no silent
  stripping (an explicit switch is M4).
- **Proof-lite module (`prove.rs`):** runs on typed HIR after resolve and
  borrow checking. It symbolically executes acyclic paths over the bounded
  linear `Int`/`Bool` fragment (locals/params/literals, unary `-`/`not`,
  linear `+`/`-`, multiplication by a constant, comparisons including Bool
  `==`/`!=`, `and`/`or`, `if`/`return` path splitting, `assert` assumption).
  `requires` clauses are assumptions, not obligations. `while` loops are
  supported only with explicit invariants (entry and preservation obligations
  proved, body havoced, invariant assumed at loop exit; range-`for` loops were
  added later in D051); loops without invariants, `for ... in list` loops,
  `match`, calls, non-linear multiplication, `/`,
  `%`, strings, lists, structs, and enums yield `unknown`. Solver: DNF cubes
  (cap 256) over exact rational Fourier–Motzkin elimination with
  branch-and-bound integer search and `i64` variable bounds, checked `i128`
  rational arithmetic, node/depth caps; overflow/limits return `unknown`.
  `Int` is modeled as mathematical integers: `proved` means no non-trapping
  execution in the fragment makes the clause false; `failed` means the solver
  found a satisfying counterexample model under the path/`requires`
  assumptions.
- **CLI:** `octo prove <file>` prints one line per `ensures` clause
  `<function>: ensures `<text>`: <proved|failed|unknown>` plus
  `summary: N proved, N failed, N unknown`; exit 0 for proved/unknown only,
  exit 1 if any `failed`, stderr empty on valid programs. `octo test <file>`
  runs declared test blocks in order on the MIR interpreter, prints
  `test <name> ... ok` or `test <name> ... FAILED: <runtime message>` plus
  `N tests, P passed, F failed`, discards test stdout, exits 1 on failure, and
  prints `0 tests, 0 passed, 0 failed` (exit 0) when none exist. Both commands
  are advertised in `--help` (M3 banner); `trace` trap messages use the
  program source table.
- **CFG MIR:** a separate CFG MIR is deferred past M3: structured MIR with
  explicit `Check` statements is sufficient for runtime enforcement, and
  proof-lite consumes HIR directly. This changes the M3 pipeline sketch in
  earlier docs without changing behavior.
- **Tests/fixtures (measured on this host 2026-12-24):**
  `cargo test --workspace` passes 35 compiler unit tests, 7 CLI `m0.rs`
  integration tests, 1 oracle suite test over 16 cases, 1 trace suite test
  over 4 cases, 1 prove suite test over 5 cases, and 1 test-runner suite test
  over 2 cases; `cargo fmt --all -- --check` is clean. New UI cases:
  `import_missing`, `import_cycle`, `import_type_error` (E0008/imported-path
  E0004), and exact IR snapshot `ir_m3_contracts`; new run cases:
  `m3_import`, `m3_contracts`; new oracle cases: `m3_contracts`,
  `m3_requires_fail`, `m3_ensures_fail`, `m3_assert_fail`,
  `m3_invariant_fail`, `m3_import_contract_fail`; new trace case:
  `m3_contracts`; prove cases: `linear_true`, `linear_false`, `loop_unknown`,
  `loop_invariant_proved`, `out_of_fragment_unknown`; test-runner cases:
  `passing`, `failing`. Exit criteria (true linear `proved`, false linear
  `failed`, loop-without-invariant and out-of-fragment `unknown`) are covered
  by the prove goldens. No performance timings are recorded.

## D016 — Rust interop boundary: stable C ABI only — 2026-12-25 — accepted

- The first Rust integration slice is deliberately **octo calling Rust**
  through a stable C ABI. Rust's `#[repr(Rust)]` layout and `extern "Rust"`
  calling convention are not stable ABI promises, so they are not used across
  the boundary. Rust code exposes C-ABI wrappers with
  `#[unsafe(no_mangle)] pub extern "C" fn ...`; octo declarations name those
  symbols verbatim.
- No unwinding or exceptions cross the boundary. Rust bridges are built with
  `panic = "abort"` (and must not unwind across `extern "C"`); octo traps abort
  as before. Calls are synchronous on the generated program's main thread; no
  callbacks, threads, longjmp, or foreign error objects are part of this slice.
- Inspiration from the sibling Rust tree: stable `repr(C)`/`extern "C"` and
  the `CString`/`CStr` C-ABI string caveats informed the separate borrowed and
  owned string rules. `rustc_public` was not used or vendored; no Rust source
  was copied.
- Reverse direction (Rust calling exported octo functions) is deferred, as
  are fallible `Result`/status conventions, callbacks, and thread integration.
  This is a recorded scope boundary, not an implemented feature.

## D017 — `extern "C":` declarations and ABI type mapping — 2026-12-25 — accepted

- Surface syntax is a top-level block of bodyless declarations:
  `extern "C":` followed by indented `def name(params) -> Type` lines (no
  colon or body). Only `"C"` is accepted; a block of functions is required.
  Extern declarations share the single top-level namespace with functions,
  structs, and enums (`E0003` for ordinary duplicates).
- New diagnostic code `E0009` (extern/FFI error), appended to D004, covers an
  unsupported ABI, a reference parameter, or an unsupported ABI type. `main`
  cannot be declared extern, and extern names may not use the reserved
  `octo_` prefix (which would collide with runtime symbols).
- Supported value mapping:
  - `Int` <-> `int64_t` / LLVM `i64`;
  - `Bool` <-> C `bool` / LLVM `i1 zeroext` (both parameters and return);
  - `Str` parameter <-> borrowed `{ptr, len}` view (`%T.CStr`), no ownership
    transfer and no move of the octo owner; the caller keeps its value and
    drops it normally;
  - `Str` return <-> owned `{ptr, len}` view (`%T.CStr`), converted to
    `%T.Str { ptr, len, owned = true }` so octo releases it with `octo_free`;
    the Rust bridge must allocate that buffer through `octo_alloc`;
  - omitted/`None` return <-> `void`.
  `List[T]`, structs, enums, `Option`, `Result`, and `ref`/`mut ref`
  parameters are rejected with `E0009` in this slice. `Bool` uses the measured
  Rust `extern "C"` `zeroext i1` signature; `Int`/`Bool` arguments are copies.
- Extern declarations have no bodies, contracts, or proof obligations.
  Calls to externs are out of the proof-lite fragment and therefore make
  affected clauses `unknown`; runtime checks in octo remain unchanged and
  are never stripped. Runtime failures inside Rust are the bridge's own
  concern; only octo's own traps/leaks are reported in octo's format.

## D018 — Linking model: `--link` and Rust library kind — 2026-12-25 — accepted, measured

- `octo build <file> -o <out> --link <library>` and
  `octo run <file> --link <library>` (repeatable, also accepted before/after
  the source file) pass libraries to Clang. Link order is: emitted octo
  object, user libraries in argument order, then the octo runtime archive, so
  a bridge may call `octo_alloc`/`octo_free`/`octo_abort`. Link paths are
  validated and canonicalized before invocation; missing paths fail with a
  clear error before Clang runs.
- A shared library (`.so`, the primary recipe for Rust crates using `std`) is
  linked with `-Wl,--export-dynamic` and an rpath for its directory, so the
  library can resolve octo runtime symbols and the built executable works
  from another working directory. Measured on this host: a Rust 1.96.0
  `cdylib` built from `examples/rust_bridge/src/lib.rs` with
  `panic = "abort"` links, runs `rs_add`/`rs_is_even`/`rs_not`/`rs_greet`/
  `rs_len`, returns `Str` buffers through `octo_alloc`, and exits 0 under the
  runtime leak counter.
- A normal Rust `staticlib` that includes `std` is **not** a supported recipe
  in this slice: measured attempts with `rustc --crate-type=staticlib
  -C panic=abort` produced duplicate `rust_begin_unwind` and
  `rust_eh_personality` definitions against the octo runtime and unresolved
  `pthread_*`/`dlsym` symbols. Static archives are still accepted by
  `--link` for self-contained/`#![no_std]` bridges; that path is not exercised
  by the current test suite.
- `--link` is advertised in `--help`; it is not accepted by `emit`, `check`,
  `trace`, `test`, or `prove`. The driver does not invoke Cargo automatically;
  users build the Rust library first and pass its artifact path. Manifest-
  driven Cargo integration is deferred (D020).

## D019 — Interpreter, proof, and diagnostic boundary for externs — 2026-12-25 — accepted

- Native execution is authoritative for programs with extern calls. The MIR
  interpreter evaluates call arguments (so argument traps keep native order)
  and then fails with
  ``<source>:<line>:<col>: runtime error: external function `<name>` cannot be
  called by the interpreter; use native execution``, using the extern
  declaration's name span. `octo trace` and `octo test` therefore report the
  boundary explicitly; they do not invent fake return values or execute a
  second Rust path.
- `octo check` accepts valid extern declarations silently; `octo emit
  --emit=ll` prints `%T.CStr` plus declarations only when externs are present,
  preserving every pre-existing IR snapshot. A new exact snapshot
  `tests/ui/ir_extern` covers `Int`/`Bool`/`Str` declarations and calls; the
  `tests/prove/extern_unknown` golden confirms a clause depending on an extern
  call reports `unknown` and exits 0.
- Interop tests are native-only (`crates/cli/tests/interop.rs`), not part of
  the interpreter-vs-native oracle suite. They compare native stdout/exit
  against `tests/interop/expected.*`, exercise both `run` and `build` + run
  from another directory, verify missing-`--link`/usage errors, and assert the
  interpreter boundary text.

## D020 — Rust ecosystem workflow and deferred integration — 2026-12-25 — accepted

- Committed example: `examples/rust_bridge/` is a standalone Cargo package
  (not a workspace member) with `crate-type = ["cdylib"]`, `panic = "abort"`,
  and a small `OctoStr`/`octo_alloc` shim; `examples/rust_interop.octo`
  declares and calls it. The documented workflow is
  `cargo build --release --manifest-path examples/rust_bridge/Cargo.toml` then
  `octo run examples/rust_interop.octo --link
  examples/rust_bridge/target/release/libocto_bridge.so`. The test harness
  compiles the same `src/lib.rs` directly with `rustc` to avoid a nested Cargo
  target/lockfile dependency during `cargo test`, and the Cargo build was
  also verified manually with an isolated target directory.
- Deferred, explicitly not implemented: a published/first-party Rust support
  crate for the ABI shim, automatic Cargo invocation or `octo.toml` library
  discovery, generated wrapper/bridge code, `List[T]`/struct/enum ABI
  mappings, fallible result/error conventions, reverse Rust->octo exports,
  callbacks, and thread/async crossing. Any future extension must preserve the
  stable-C-ABI rule and record its ownership/lifetime contract in a
  superseding decision plus tests.
- Measured test/fixture additions on this host (2026-12-25):
  `crates/cli/tests/interop.rs` adds 3 tests (native run/build with the Rust
  cdylib, interpreter boundary, link usage/missing library); UI fixtures add
  `extern_abi`, `extern_types`, and `ir_extern` (17 UI cases total); a
  `tests/prove/extern_unknown` golden is added (6 prove cases total); compiler
  unit tests add parser/resolver coverage (38 total); other suites stay at 7
  `m0` tests, 1 oracle suite over 16 cases, 1 trace suite over 4 cases, 1
  prove suite over 6 cases, and 1 runner suite over 2 cases; run fixtures
  remain 4. `cargo fmt --all -- --check` is clean. No performance timings are
  recorded.

## D021 — Rust -> octo exports: surface syntax, C ABI, and ownership — 2026-12-25 — accepted

- Surface syntax is `export "C" def name(params) -> Type:` with a normal octo
  body. Only `"C"` is accepted; `export "C"` is a top-level item. `E0009`
  (D004/D017) covers an unsupported export ABI, `main` as an export, and any
  export name beginning with `octo_` (reserved for runtime symbols). Export
  functions share the single top-level namespace with ordinary functions,
  structs, and enums; duplicate names remain `E0003`.
- Supported export ABI types are the same as D017: `Int` <-> `i64`, `Bool`
  <-> `zeroext i1`, `Str` <-> `%T.CStr = { ptr, i64 }`, and no/`None` return
  <-> `void`. Reference parameters (`ref`/`mut ref`) and `List`, structs,
  enums, `Option`, and `Result` are rejected with `E0009`. Exports have no
  separate contract or proof rule; their bodies are ordinary octo functions
  whose runtime checks and traps remain in force.
- Ownership contract:
  - A `Str` export parameter is a borrowed `{ptr, len}` view. The wrapper
    builds a non-owned octo `%T.Str` (`owned = false`), so octo never frees
    the Rust caller's buffer; the view is valid only for the call.
  - A `Str` export return is always caller-owned and allocated through the
    octo runtime. The wrapper returns an already-owned octo `Str` buffer
    directly and clones a non-owned one (for example a string literal) with
    `octo_str_clone` first. The Rust host must release every returned buffer
    with `octo_free`; buffers are never static literals from the host's point
    of view. `octo_runtime_finish` can be called after freeing all returns to
    check for octo leaks.
  - `Int` and `Bool` are copied values; host buffers never cross.
- Files that contain exports but no `main` receive the same hidden empty
  `main` as test-only files, so `check`/`emit` work; library artifacts omit
  `@main` entirely (D022). Exported symbols use the function name verbatim as
  a raw linker symbol; names must not collide with host/libc symbols (only
  `main` and `octo_`-prefixed names are reserved by the compiler).
- A normal executable build of a file with `export "C"` functions still
  defines `@main` and emits the export wrappers alongside it; unused symbolic
  warnings from Clang do not fail the build.

## D022 — Symbol-clash avoidance: internal linkage, static archives, one host runtime — 2026-12-25 — accepted, measured

Problem: Rust -> octo calls need octo code linked into a Rust `std` host,
possibly with several octo libraries. Three symbol families would otherwise
collide: (a) octo's internal `@octo_fn_<name>`, drop/clone, string, and trap
symbols across libraries; (b) the full octo runtime's panic handler and
`rust_eh_personality` shim against Rust's own `std`/`core` runtime; and (c)
duplicate copies of `octo_*` runtime symbols if each library bundled a
runtime.

Solution implemented in the driver/compiler:

- **Library mode IR** (`llvm_ir::Mode::Library`, `emit_library`): no `@main`;
  every octo function (`@octo_fn_*`) and generated `@octo_drop_*`/
  `@octo_clone_*` helper is emitted with LLVM `internal` linkage; string and
  trap constants remain `private`; only explicit `export "C"` wrappers keep
  default external linkage. Exported wrappers call the internal function and
  are the entire public octo symbol surface (plus the runtime C ABI).
- **Library artifact**: `octo build --library` compiles library-mode IR with
  `clang-19 -O0 -g -fPIC -c` and archives it with `ar rcs`. The archive holds
  only the octo object (deterministic member name `octo.o`; no runtime
  objects bundled), so each library can be linked with others and with one
  runtime copy. The build uses a unique temporary directory and copies the
  final archive to the requested output, which also works across filesystems.
- **Host-compatible runtime**: `crates/runtime/src/runtime_core.rs` holds the
  shared `#![no_std]` `octo_*` implementation. `lib.rs` wraps it with the
  panic handler and `rust_eh_personality` shim for octo executables and
  octo->Rust `cdylib` bridges. `host.rs` exposes the same `octo_*` C ABI
  without those two symbols; `build.rs` compiles it with
  `rustc --crate-type=rlib --emit=obj` and archives it as
  `libocto_runtime_host.a`, embedded in the compiler. `octo runtime --host
  -o <path>` writes that archive. A Rust `std` host links its octo library
  archives first and the host runtime archive last, exactly once:
  `rustc host.rs -L native=<dir> -l static=<lib> ... -l static=octo_runtime_host`.
  The host's own `std` supplies `rust_begin_unwind`/`rust_eh_personality`.
- **Measured on this host (2026-12-25):** `nm -g --defined-only
  libocto_runtime_host.a` lists only `octo_abort`, `octo_alloc`,
  `octo_free`, `octo_print`, `octo_print_bool`, `octo_print_int`,
  `octo_runtime_finish`, `octo_str_clone`, `octo_str_concat`, and
  `octo_str_eq` — no `rust_begin_unwind` or `rust_eh_personality`. The full
  `libocto_runtime.a` still defines `rust_eh_personality` for standalone
  octo executables. Two octo libraries that both define an internal
  `helper`, both use `Str` drop/clone helpers and string literals, and both
  export distinct C functions link into one Rust `std` host without duplicate
  symbols; the host passes under both the default unwinding profile and
  `-C panic=abort`, runs to exit 0, and `octo_runtime_finish` succeeds after
  the host frees returned strings. A scratched host that skipped `octo_free`
  aborted with `octo runtime: memory leak detected`, confirming one shared
  runtime leak counter across libraries. `nm -g --defined-only` on a library
  archive shows only its explicit export wrappers.
- Rejected alternatives: bundling the full runtime in each library duplicates
  `octo_*` and collides with Rust `std`; embedding the no-panic-handler
  runtime into every library still duplicates `octo_*` across libraries and
  breaks the single leak counter; exporting octo internals with unique
  per-library prefixes would hide collisions but leave dead global symbols and
  complicate host linking; compiling octo libraries as shared objects was
  unnecessary for the static-archive host recipe and adds runtime interposition
  questions. The archive + internal-linkage + one host runtime design is the
  smallest auditable option.

## D023 — Library CLI and driver surface — 2026-12-25 — accepted

- `octo build <file> --library [-o <path>]` emits library-mode IR and writes
  a static archive. Default output is `lib<stem>.a` in the current directory.
  `--library` cannot be combined with `--link` (usage error exit 2): the Rust
  host links octo archives and the host runtime, not the octo build.
- `octo emit <file> --emit=ll --library` prints the exact library-mode IR for
  inspection and snapshot tests. Without `--library`, `emit` keeps the
  executable IR shape (including `@main`).
- `octo runtime --host -o <path>` writes the embedded host-compatible runtime
  archive. `--host` and `-o` are required; missing/duplicate options are usage
  errors (exit 2). No other runtime artifact is advertised.
- `--help` lists `--library` and `runtime --host`; `--library` is not accepted
  by `check`, `run`, `trace`, `test`, or `prove`. The driver resolves Clang as
  before (`OCTO_CLANG`, then `clang-19`), uses `ar` (or `$AR`) for archives,
  and reports missing output directories and tool failures clearly. No Cargo
  invocation or manifest discovery is added (still D020-deferred).

## D024 — Reverse-interop tests, examples, and measured verification — 2026-12-25 — accepted, measured

- Fixtures/examples:
  - `examples/rust_library.octo` exports `example_add`, `example_not`,
    `example_greet`, and `example_literal`, with an internal `helper`.
  - `examples/rust_host.rs` is a standalone Rust `std` host with the
    `OctoStr` shim, borrowed-parameter/owned-return rules, `octo_free`, and
    `octo_runtime_finish`; its build/link recipe is documented in the file and
    README and was verified manually on this host (`rust host: ok`, exit 0).
  - `tests/rust_to_octo/{a.octo,b.octo,host.rs,expected.stdout}` exercise
    two libraries with colliding internal names, exported `Int`/`Bool`/`Str`
    (including literal and concatenated returns), leak checking, and default
    `--library` output naming.
  - `tests/rust_to_octo/expected.ll` is the exact library-mode IR snapshot
    for `a.octo` (internal linkage, no `@main`, export wrappers with borrowed
    param / owned-return conversion).
  - UI diagnostics: `tests/ui/export_abi` (unsupported export ABI),
    `tests/ui/export_reserved` (`main` and `octo_` prefix),
    `tests/ui/export_types` (ref parameter, unsupported param/return types).
  - Unit tests in `parser.rs`/`resolve.rs` cover export parsing, export-only
    synthetic main, and invalid export diagnostics.
  - `crates/cli/tests/rust_to_octo.rs` covers native Rust-host linking under
    unwind and abort profiles, archive member naming, the library IR snapshot,
    and `--library`/`runtime` usage errors. `m0.rs` help expectations now list
    `--library` and `runtime --host`.
- Still deferred (unchanged D020 boundaries): automatic Cargo/manifest
  discovery, a published ABI shim crate, callbacks/threads, richer ABI types,
  fallible result/error conventions, and any non-C ABI. Exported `Str` ABI
  types are the same three as D017; no struct/enum/list mapping exists.
- Measured test/fixture counts on this host (2026-12-25): `cargo test
  --workspace` passes 41 compiler unit tests, 3 `interop.rs` tests, 2
  `rust_to_octo.rs` tests, 7 `m0.rs` tests, 1 oracle suite (16 cases), 1
  trace suite (4 cases), 1 prove suite (6 cases), and 1 test-runner suite
  (2 cases); UI cases are 20, run cases remain 4, native interop goldens are
  1 (octo->Rust) plus the Rust->octo host/IR fixtures. `cargo fmt --all --
  --check` is clean. No performance timings are recorded.

## D025 — octo -> Rust dynamic export surface and multi-cdylib hygiene — 2026-12-25 — accepted, measured

- Audit of the octo -> Rust direction found that `--export-dynamic` alone
  makes the octo executable export every global symbol into its dynamic
  symbol table: octo internals (`octo_fn_*`, `octo_drop_*`,
  `octo_clone_*`), `rust_eh_personality`, and many Rust `core` monomorphized
  symbols. Current Rust `cdylib` libraries keep their internal Rust symbols
  local/hidden, so the existing bridge did not crash, but the executable's
  process-wide surface was unnecessarily large and could interpose on future
  shared libraries or host symbols.
- Fix: when any `.so` is linked, the driver still passes `--export-dynamic`
  but also generates a temporary GNU ld version script listing exactly the ten
  runtime C ABI symbols (`octo_print`, `octo_print_int`, `octo_print_bool`,
  `octo_str_concat`, `octo_str_eq`, `octo_str_clone`, `octo_alloc`,
  `octo_free`, `octo_abort`, `octo_runtime_finish`) as `global` and marks
  everything else `local: *`. The list is the constant
  `RUNTIME_EXPORT_SYMBOLS` in `driver.rs`, kept in sync with
  `runtime_core.rs` and the LLVM declarations. The version script is written
  to a temporary file and removed after the link, like the `.ll` and runtime
  archive.
- Measured on this host (2026-12-25): after linking
  `tests/interop/input.octo` with the Rust bridge, `nm -D --defined-only`
  on the executable lists only those ten runtime symbols — no octo
  internals, no `rust_eh_personality`, no `rust_begin_unwind`, and no `core`
  symbols. The executable still runs the existing bridge fixture with
  unchanged output. Two Rust `cdylib` bridges with distinct export names but
  intentionally identical private helper/type names both link into one octo
  executable and produce the expected output under
  `tests/interop/two_bridges/`.
- Tests: `crates/cli/tests/interop.rs` gains two tests (exact executable
  dynamic export set; two-cdylib linking) plus the fixture
  `tests/interop/second_bridge.rs` and `tests/interop/two_bridges/`. Measured
  suite counts become 5 `interop.rs` tests, 2 `rust_to_octo.rs` tests, 41
  compiler unit tests, 7 `m0.rs` tests, 1 oracle suite (16 cases), 1 trace
  suite (4 cases), 1 prove suite (6 cases), and 1 test-runner suite (2
  cases); UI cases remain 20, run cases remain 4. `cargo fmt --all --
  --check` is clean. No performance timings are recorded.
- Boundary preserved: the supported octo -> Rust recipe is still a Rust
  `cdylib` shared library built with `panic = "abort"` and passed via
  `--link`; this decision narrows the executable's dynamic export surface, it
  does not add a new ABI or change `octo_*` runtime semantics.

## D026 — Native Rust ABI mode: research findings and contract — 2026-12-25 — accepted, measured

- Question: can octo and Rust interoperate through Rust's native calling
  convention and plain Rust types without going through `extern "C"` /
  `#[repr(C)]` / `OctoStr` shims, in both directions?
- Measured on the pinned host (Rust 1.96.0 `ac68faa20`, 2026-05-25, LLVM
  22.1.2, `x86_64-unknown-linux-gnu`; Clang 19.1.7): with
  `#[unsafe(no_mangle)] pub fn` (default Rust ABI) rustc emits unmangled
  symbols and:
  - `fn(i64, i64) -> i64` -> `define i64 @f(i64, i64)`;
  - `fn(bool) -> bool` -> `define zeroext i1 @f(i1 zeroext)`;
  - `fn(&str) -> i64` -> `define i64 @f(ptr, i64)` (two separate args, not a
    struct argument);
  - `unsafe extern "Rust" { #[link_name = "f"] fn f(...); }` compiles and
    links directly against a `cdylib` exporting `f`, and calling `f` from a
    Rust host works (measured `caller-ok`, exit 0).
- Measured limits that keep the slice small: `#[repr(Rust)]` aggregate layout
  and passing convention are not simple. On this host a 16-byte struct
  `{i64, i64}` was passed as two `i64`s, a 16-byte `{bool, i64, bool}` was
  passed as `ptr align 8`, 16-byte returns used `ptr sret([16 x i8]) align 8`,
  `String` is 24 bytes, and `Option<i64>`/`Result<i64,i64>` are 16 bytes.
  `String` ownership also depends on the Rust global allocator. Mapping
  aggregates or owned Rust strings would couple octo to unstable layout and
  allocator internals, so they are not in this slice.
- Native Rust ABI contract (pinned profile
  `rust-1.96.0-x86_64-unknown-linux-gnu`, recorded in generated crates as
  `OCTO_NATIVE_ABI`):
  - `Int` <-> `i64`; `Bool` <-> `bool` with `zeroext i1`;
  - `Str` is supported only as a borrowed parameter and maps to Rust `&str`,
    lowered as two LLVM arguments `(ptr, i64)` in declaration/call/wrapper
    signatures; a non-owned octo `%T.Str` is built from the borrowed view;
  - return types are `Int`, `Bool`, or omitted/`None` (`()`); owned `Str`
    returns are rejected with `E0009` ("use `export \"C\"`/`extern \"C\"` for
    owned `Str` returns");
  - `ref`/`mut ref` parameters and `List`, structs, enums, `Option`, `Result`
    are rejected with `E0009`; `main`/`octo_`-prefixed export names remain
    reserved. `export "Rust"` names that are Rust keywords are rejected so the
    generated Rust crate has valid item names;
  - Rust ABI declarations emit `declare ... @name(ptr, i64)` and calls pass
    two arguments; Rust-only programs emit no `%T.CStr` type. The interpreter
    and proof-lite boundaries for extern calls are unchanged (native execution
    is authoritative; `trace`/`test` report the extern-call boundary).
- Surface syntax reuses the existing forms with a new ABI string:
  `extern "Rust":` blocks of bodyless `def` declarations and
  `export "Rust" def name(...):` functions alongside the C forms. `"C"` and
  `"Rust"` are the only accepted ABIs; an unsupported ABI remains `E0009`
  (fixtures `extern_abi`/`export_abi` now use `"System"`). No `unsafe` is
  introduced in octo programs beyond this declaration/export bridge.
- Honest boundary: Rust's native ABI is not a stable cross-compiler ABI.
  This mode is pinned to the measured host profile, not claimed stable across
  rustc versions or targets. The C ABI (D016–D025) remains the stable,
  version-independent recipe and the only path for owned `Str` returns.

## D027 — `--rust-crate`: generated native Rust crate for octo exports — 2026-12-25 — accepted

- `octo build <file> --rust-crate <dir>` (implies `--library`) emits a
  self-contained native Rust package in `<dir>`:
  - `Cargo.toml`: package `octo_<sanitized-stem>` (lowercase ASCII letters,
    digits, `_`; always `octo_` prefixed), edition 2024, `rust-version =
    "1.96"`, standalone `[workspace]`;
  - `build.rs`: links `static=<package>` and `static=octo_runtime_host` from
    `<crate>/lib/`;
  - `src/lib.rs`: one `unsafe extern "Rust"` block with `#[link_name = "..."]`
    declarations for the unmangled octo export symbols, public `#[inline]`
    `pub fn` wrappers with plain Rust types (`i64`, `bool`, `&str`, `()`), and
    `pub const OCTO_NATIVE_ABI = "rust-1.96.0-x86_64-unknown-linux-gnu"`;
  - `lib/lib<package>.a`: the library-mode octo archive (deterministic
    `octo.o` member, internal octo symbols, D022) and
    `lib/libocto_runtime_host.a`: the host-compatible runtime archive.
- Consumers use the generated crate like any Rust library:
  `octo_library = { path = "..." }`, then
  `octo_library::native_add(20, 22)`. There is no `extern "C"` or
  `#[repr(C)]` shim in generated code. Two generated crates with colliding
  internal octo helpers both link into one Cargo host without symbol
  clashes; each crate carries the same host runtime archive, and the linker
  extracts the single runtime object once (measured with `library.octo` and
  `library_b.octo` in one host: `native-rust-ok`, exit 0).
- Usage errors are explicit: `--rust-crate` cannot be combined with `-o` or
  `--link` (exit 2); missing directory value is a usage error (exit 2); a file
  with no `export "Rust"` functions fails with exit 1 and does not create the
  crate directory. Only `export "Rust"` functions are bound in the generated
  crate; `export "C"` functions remain in the archive for C-ABI consumers.
  The compiler does not invoke Cargo or discover manifests (`--rust-crate` only
  writes files); the test suite invokes `cargo` explicitly to validate the
  generated package as a real path dependency.
- Octo -> Rust native workflow: ordinary Rust functions annotated
  `#[unsafe(no_mangle)]` with the Rust ABI are built as a `cdylib` with
  `panic = "abort"` and passed to `octo build`/`run --link`; octo declares
  them in `extern "Rust":`. Existing link/symbol hygiene (D018/D025) applies
  unchanged: the executable exports only the runtime C ABI to the shared
  library.

## D028 — Native Rust ABI tests, examples, and measured verification — 2026-12-25 — accepted, measured

- Examples: `examples/rust_native_library.octo` + `examples/rust_native_host/`
  (Cargo host depending on `../rust_native_crate`, generated by
  `octo build --rust-crate`; `examples/rust_native_crate/` is git-ignored);
  `examples/rust_native_bridge/` (standalone Cargo `cdylib` with plain
  `#[unsafe(no_mangle)] pub fn` items) + `examples/rust_native_interop.octo`
  (`extern "Rust":`).
- Fixtures/tests:
  - `tests/rust_native/{library.octo,library_b.octo,extern_input.octo,
    bridge.rs,expected.ll,extern_expected.ll,extern_expected.stdout}`;
  - `crates/cli/tests/rust_native.rs`: octo calling the native Rust cdylib
    (`run`, `build` + run from another directory, interpreter boundary),
    generated crate consumed by a Cargo host depending on two generated
    crates, exact library/extern IR snapshots (no `%T.CStr`), and
    `--rust-crate` usage/error cases;
  - parser/resolver unit tests for `"Rust"` declarations/exports, rejected
    owned `Str` returns, Rust keyword export names, references, and
    unsupported types; `rust_crate.rs` unit test for safe package names;
  - UI diagnostics `rust_abi_str_return` and `rust_export_keyword`; the
    existing `extern_abi`/`export_abi` fixtures now use `"System"` as the
    unsupported ABI. `m0.rs` help expectations include `--rust-crate <dir>`.
- Measured on this host (2026-12-25): `cargo test --workspace` passes 45
  compiler unit tests, 5 `interop.rs` tests, 2 `rust_to_octo.rs` tests, 3
  `rust_native.rs` tests, 7 `m0.rs` tests, 1 oracle suite (16 cases), 1 trace
  suite (4 cases), 1 prove suite (6 cases), and 1 test-runner suite (2 cases);
  UI cases are 22, run cases remain 4. Both native examples were run manually
  (`42 / true / 11` from octo calling Rust; `native rust host: ok` from the
  Cargo host consuming a generated crate). `cargo fmt --all -- --check` is
  clean. No performance timings are recorded.
- Still deferred: aggregates/enums/`Option`/`Result` in the native ABI,
  owned `Str` returns on the native ABI, Rust version detection/refusal beyond
  the documented profile, Cargo/manifest discovery, and callbacks/threads.

## D029 — Freestanding wasm32 exporter (`--target wasm32-unknown-unknown`) — 2026-12-25 — accepted, measured

- **Scope:** the first WASM slice is a *freestanding library module* target:
  `octo build <file> --library --target wasm32-unknown-unknown` (alias
  `wasm32`) produces a `.wasm` with **zero imports** and exports every
  `export "C"` function plus `memory`, `octo_alloc`, `octo_free`, and
  `octo_runtime_finish`. `octo emit <file> --emit=ll --library --target
  wasm32-unknown-unknown` prints the same textual LLVM IR that is compiled.
  `--target` is accepted only on `build` and `emit`; both require `--library`
  (no standalone wasm executable/`run`, no WASI, no host imports yet).
  `--rust-crate` and `--link` are rejected with the wasm target; default output
  is `<stem>.wasm`; unknown targets and missing/duplicate `--target` values are
  usage errors (exit 2). `validate_wasm_program` rejects, before emitting:
  `extern` declarations (`E0001`-level user error, message names the extern;
  freestanding modules have no imports), `export "Rust"` functions (use
  `export "C"`), and modules with no `export "C"` function (exit 1).
- **Same textual pipeline:** target selection is an emitter option
  (`llvm_ir::Target::{Native,Wasm32}`, `emit_wasm_library_ll`), not a second
  backend. For wasm the IR emits `target triple = "wasm32-unknown-unknown"`
  and no `target datalayout` (Clang supplies the pinned target layout;
  measured clang-19 default:
  `e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-n32:64-S128-ni:1:10:20`, which
  differs from the LLVM 22/23 layout used by blood, so octo does not hardcode
  it). `export "C"` wrappers get a `"wasm-export-name"="<name>"` attribute and
  are anchored in
  `@llvm.used = appending global [N x ptr] [...], section "llvm.metadata"`,
  mirroring the blood/rustc wasm export pattern so exports survive
  `--gc-sections` and appear in the wasm export section. Native IR is
  byte-identical to before (no attributes, no `@llvm.used`).
- **C ABI on wasm32 (measured with clang-19/wasm-ld + Node 22):** `Int` is
  `i64` (JS `BigInt`), `Bool` is `i32` (`zeroext i1`, JS number), `None` is
  void. `%T.CStr = { ptr, i64 }` (`Str`) uses the wasm32 C ABI: a `Str`
  parameter is passed byval and flattened by the wasm backend to two wasm
  arguments `(ptr i32, len i64)`; a `Str` return uses a caller-provided
  16-byte sret out buffer (pointer at offset 0, length `i64` at offset 8).
  Returned `Str` buffers remain caller-owned (`octo_free`), as in the native
  C ABI. Multi-value returns are not used; `blood` keeps the same C ABI and
  host-allocator model, while rustc `wasm32-unknown-unknown` `cdylib` exports
  raw `#[no_mangle] pub extern "C"` scalars with zero imports.
- **Runtime:** `crates/runtime/src/wasm.rs` is a new `#![no_std]` runtime
  compiled by `crates/compiler/build.rs` with
  `rustc --target wasm32-unknown-unknown -C panic=abort -C opt-level=2
  --crate-type=rlib --emit=obj` and embedded as `octo_runtime_wasm.o`
  (requires the `wasm32-unknown-unknown` rustup target; a missing target fails
  the build with an explicit hint). It is a bump allocator starting at
  `@__heap_base`, growing linear memory with `memory.grow` in 64 KiB pages,
  8-byte aligned, capped below 2 GiB; `octo_free` only decrements the live
  allocation counter and traps on underflow; `octo_runtime_finish` traps when
  any allocation is still live. Exported runtime C ABI lengths are `i64` to
  match the compiler's IR declarations exactly — using wasm32 `usize` (u32)
  makes wasm-ld warn about a function-signature mismatch (measured).
  Traps (`octo_abort`, overflow/bounds checks, `panic_handler`) use the
  WebAssembly `unreachable` instruction: no message text is available in a
  freestanding module. `octo_print*` also traps because freestanding wasm has
  no stdout; this is honest (no silent no-op) and documented.
- **Driver:** `driver::compile_ll_to_wasm_library` invokes the resolved
  `clang-19` with `--target=wasm32-unknown-unknown -O0 -nostdlib`, the `.ll`,
  the embedded runtime object, `-Wl,--no-entry`, `-Wl,--export-memory`, and
  `-Wl,--export=octo_alloc|octo_free|octo_runtime_finish`. Clang drives
  `wasm-ld` itself; no `--allow-undefined` is passed, so unresolved symbols
  fail the link (zero-import guarantee). Temporary IR/object files are removed
  after the invocation.
- **Measured verification (2026-12-25):** `cargo test --workspace` passes 45
  compiler unit tests, 5 `interop.rs`, 7 `m0.rs`, 3 `rust_native.rs`, 2
  `rust_to_octo.rs`, 3 `wasm.rs`, 1 oracle (16 cases), 1 trace (4 cases), 1
  prove (6 cases), and 1 test-runner (2 cases); `cargo fmt --all -- --check`
  clean. `tests/wasm/host.mjs` (Node 22.22.3) instantiates
  `tests/wasm/library.octo` with zero imports (asserted via
  `WebAssembly.Module.imports`), checks `wasm_add(20,22)=43` (BigInt),
  `wasm_flag(1)=0`/`wasm_flag(0)=1`, `wasm_greet("octo")="hello octo"` via
  the flat CStr ABI and sret out buffer, `wasm_lit()="literal"`,
  `wasm_eq` equal/unequal over two `Str` params, a 1 MiB `octo_alloc` that
  grows linear memory and is writable, `octo_runtime_finish` after freeing all
  buffers, and an `Int` overflow export trapping as `WebAssembly.RuntimeError`.
  `examples/wasm_library.octo` + `examples/wasm_host.mjs` run manually
  (`add=42`, `flip=01`). Exact IR snapshot: `tests/wasm/expected.ll`.
- **Deferred:** WASI, standalone wasm executables/`@main`/stdout, imported
  host functions or wasm-bindgen-style JS glue, multi-value returns, SIMD/LTO/
  size optimization, the native Rust ABI on wasm, and non-scalar/`List`/
  struct/enum exports.

## D030 — Warm native executable cache and performance baseline — 2026-12-25 — accepted, measured

- **Motivation (Blood-inspired):** Blood's development loop advertises a warm
  store/object cache (`BLOOD_OBJ_CACHE=0` escape hatch) so repeated builds and
  runs avoid re-invoking the LLVM backend. Octo's measured cold native
  `build`/`run` on `examples/fib.octo` were ~82 ms while `check` was ~1 ms
  and `emit --emit=ll` ~1 ms, so almost all loop latency was `clang-19`
  invocation and linking. A warm executable cache removes that repeated work
  without changing language semantics or the textual-IR pipeline.
- **Scope:** built-in cache for native executables produced by `octo build`
  and `octo run` **without `--link`**. Cache entries are keyed by a
  deterministic 128-bit digest (two independent `DefaultHasher`/SipHash passes,
  a cache filename only, not a security boundary) over: cache format version
  `octo-exe-cache-v1` (bump on layout/flag/key changes), the exact emitted
  textual LLVM IR, the resolved Clang executable path and its `--version`
  output, the runtime identity, and `CLANG_COMPILE_FLAGS`. Cache entries are
  written atomically (temp file + rename) under the cache root; on a hit the
  stored executable is copied to the requested `-o` path (`build`) or run
  directly (`run`). Linked builds (`--link`), library builds, wasm targets,
  and `--rust-crate` bypass the cache. No package/manifest or module-object
  cache is added yet.
- **Runtime identity:** hashing the embedded 7.3 MB `libocto_runtime.a` on
  every lookup cost roughly the same order as the warm path saved, so
  `crates/compiler/build.rs` computes the same two-pass digest of the embedded
  runtime bytes once at build time and exposes it via
  `cargo:rustc-env=OCTO_RUNTIME_DIGEST`; `driver::runtime_cache_identity()`
  uses that value. When `OCTO_RUNTIME` overrides the archive, the driver
  digests the external file's bytes so a different runtime still gets a fresh
  key. `build.rs` duplicates the small digest helper; a comment keeps the two
  implementations in sync (the key is local cache hygiene, not a protocol).
- **Environment controls:** `OCTO_CACHE=0` (also `off`/`false`,
  case-insensitive) disables the cache so builds always compile; any other
  value leaves it enabled (documented switch is `0`). `OCTO_CACHE_DIR`
  overrides the cache directory; an empty `OCTO_CACHE_DIR` is an explicit
  error (exit 1) rather than silently falling back. Default root is
  `$XDG_CACHE_HOME/octo` when `XDG_CACHE_HOME` is non-empty, else
  `$HOME/.cache/octo`; if neither is available caching is skipped (build
  still succeeds). `--help` lists `OCTO_CACHE` and `OCTO_CACHE_DIR`.
- **Failure behavior:** a cache directory that cannot be created or an entry
  that cannot be stored is reported as an error (exit 1), not silently
  ignored; if a rename race leaves another process's valid entry at the
  target path, that entry is accepted. Compilation failures never leave a
  partial entry (temporary file removed). The key includes the Clang version
  string, so changing `OCTO_CLANG` or upgrading Clang naturally misses old
  entries.
- **Performance baseline harness:** `crates/cli/tests/baseline.rs` is an
  `#[ignore]`d test (no timing assertions and no CI budget) that spawns the
  built binary on `examples/fib.octo` for 9 samples each of `check`,
  `emit-ir`, `build-cold` (`OCTO_CACHE=0`), `build-warm`, `run-cold`, and
  `run-warm`, printing min/median/mean wall times. Run with
  `cargo test -p octo-cli --test baseline -- --ignored --nocapture`.
  Recorded results live in `docs/benchmarks.md` with host, date, and
  reproduce command.
- **Measured (2026-12-25, host Ubuntu 20.04 x86-64, clang-19 19.1.7, debug
  `octo` binary, fresh temp cache; 9 samples, ms):** check 0.95/0.99/1.01,
  emit-ir 1.02/1.06/1.06, build-cold 79.92/81.06/81.22, build-warm
  17.59/18.05/18.04, run-cold 80.75/82.68/82.47, run-warm 17.35/17.58/17.70
  (min/median/mean). Warm `build`/`run` improves ~4.5x over cold. The remaining
  warm-path ~18 ms is dominated by the `clang-19 --version` probe (measured
  ~10 ms) plus process startup, IR emission, hashing, and file copy; no
  further optimization is claimed. Before the build-time runtime digest fix
  warm builds were ~74 ms, confirming the digest change was necessary.
- **Tests:** new `crates/cli/tests/cache.rs` (5 tests) uses a logging wrapper
  around `clang-19` (the wrapper appends its args to `OCTO_CLANG_LOG`) to
  prove: cold `build` + warm `build`/`run` invoke only
  `clang-19 --version` on hits; `OCTO_CACHE=0` recompiles and leaves the
  cache empty; changing the source produces a new cache entry; empty
  `OCTO_CACHE_DIR` is an exit-1 error; `--link` builds bypass the cache.
  `m0.rs` help test checks the new env lines. All measured green.
- **Deferred:** package manifests, incremental/module object caches, a
  self-cleaning cache size policy, hashing a persistent file digest instead of
  the `--version` probe, and cross-machine/shared caches (identity is
  host-local).

## D031 — Filtered test selection and test listing (`octo test -k`, `--list`) — 2026-12-25 — accepted, measured

- **Motivation (Blood-inspired):** Blood's test runner exposes `-k TEXT` and
  `--list` so a developer can focus a subset of tests and enumerate names
  without running them. Octo already had deterministic declaration-order
  `test "name":` blocks on the MIR interpreter (`octo test`); adding the same
  two ergonomics needs no parser, HIR, MIR, or runtime change.
- **Syntax/CLI:** `octo test <file> [-k <text>] [--list]`, with options
  accepted before or after `<file>`. `-k <text>` keeps only test blocks whose
  declared name contains `<text>` as a **case-sensitive substring** (no
  regex, no tags yet). `--list` prints the selected test names one per line in
  declaration order and exits 0 without running tests or printing the summary.
  `-k` applies to both running and listing. No new command or flag is added to
  other commands.
- **No-match and usage behavior:** a `-k` filter that selects zero tests is an
  explicit error: stderr `error: no tests match filter \`<text>\``, empty
  stdout, exit 2 (distinct from a failing test's exit 1). Without `-k`, a file
  with no test blocks keeps the previous `0 tests, 0 passed, 0 failed` summary
  (exit 0), and `--list` prints nothing (exit 0). Usage errors are exit 2:
  missing file, missing `-k` value, duplicate `-k`, duplicate `--list`,
  unknown option, extra positional argument. Normal run output is unchanged
  except that the summary counts only the selected tests
  (`N tests, P passed, F failed`); each selected test still prints
  `test <name> ... ok` or `... FAILED: <source-located message>`. Test blocks
  still run on the interpreter and still do not simulate `extern` calls.
  `--help` documents `-k <text>` and `--list`.
- **Deliberately not added:** regex/glob matching, case-insensitive matching,
  `--tag`/`--skip-tag`, seed/replay/fuzz flags, and parallel test execution;
  they need language/runtime prerequisites or a separate decision.
- **Verification (measured 2026-12-25):** `crates/cli/tests/runner.rs` grows
  from 1 to 5 tests: `--list` names/order/no summary/no stderr;
  `-k` selection on passing and failing fixtures (exit 0 vs 1 with the
  expected source-located failure line), filter-before-file order, list with
  filter, and case-sensitivity via the uppercase no-match; no-match exit 2 with
  the exact stderr and empty stdout; usage-error matrix. `m0.rs` help test
  checks `-k <text>` and `--list`. Existing golden cases are unchanged and
  `cargo fmt --all -- --check` is clean.

## D032 — Explicit check-stripping switch (`--strip-checks <proved|all>`) — 2026-12-25 — accepted, measured

- **Motivation:** the M3 design deferred a check-stripping switch to M4 with
  the rule that it must be explicit and never silent: proof verdicts never
  strip or alter lowered checks by themselves. This slice adds that switch
  while keeping the default pipeline byte-identical (all existing IR and run
  goldens unchanged).
- **CLI surface:** `--strip-checks <proved|all>` is accepted on `build`,
  `run`, and `emit` (with or without `--library`/`--target`/`--rust-crate`,
  options in any order). It requires a separate value argument (no `=` form);
  duplicate flags, a missing value, or an unknown mode are usage errors
  (exit 2). `check`, `trace`, `test`, `prove`, `runtime` do not accept it and
  report `unknown option \`--strip-checks\``. The interpreter paths remain
  fully checked. `--help` documents the switch and its modes.
- **Mode `proved`:** runs proof-lite on typed HIR (after borrow checking)
  before lowering and removes lowered `Check` statements of kind `Ensures`
  whose `(function, clause span)` has a `proved` verdict from that same
  analysis. `requires` checks are only assumptions in proof-lite and are never
  stripped; `unknown`/`failed` `ensures`, loop `invariant`s, and `assert`s are
  never stripped. Arithmetic-overflow, list-bounds, and leak checks are not
  `Check` statements and always remain. If proof-lite did not produce
  `proved`, no check is removed.
- **Mode `all`:** removes every lowered `Check` statement (contracts,
  invariants, asserts); non-contract traps (overflow, bounds, leak) remain
  emitted. This mode does not consult proof verdicts and is intended for
  explicitly unchecked builds; it is never implied by proof results.
- **Never silent:** whenever the switch is passed, the CLI writes one line to
  stderr before emitting/compiling/running:
  `note: --strip-checks=<mode> removed <N> runtime check(s)`. `N` is the
  number of lowered MIR `Check` statements removed (a proved `ensures` clause
  can lower to more than one check because it is checked at each `return` and
  at function fall-through; measured `proved` fixture: 2 statements for one
  proved clause, `all`: 7 statements). The note appears even when `N` is 0.
  `emit` still writes only IR text to stdout (the note goes to stderr). Usage
  errors do not emit the note.
- **Cache interaction:** stripped IR differs from the unstripped IR, so the
  D030 executable cache keys separate entries automatically; linked builds
  still bypass the cache.
- **Compiler API:** `octo_compiler::StripChecksMode` and
  `compile_to_mir_stripping` return the MIR plus the removed count;
  `prove::strip_proved_checks` matches MIR checks to proved HIR clauses by
  function name and clause span; `strip_all_checks` is a plain recursive MIR
  walker that also traverses `if`/loop/`for`/`match` bodies.
- **Measured verification (2026-12-25):** new `crates/cli/tests/strip.rs` (6
  tests) plus fixtures `tests/strip/{checks,asserts,bounds}.octo`:
  `emit --strip-checks proved` removes the proved `ensures` message and note
  reports 2 removed while keeping unknown `ensures`, `requires`, and
  `assert` messages; `emit --strip-checks all` removes all check messages and
  notes 7 removed while keeping `integer overflow` traps and `@octo_abort`
  calls; `run --strip-checks proved` still aborts on a failing `requires`
  (exit 1, stdout `2\n9\n`); `run --strip-checks all` lets an assert fixture
  print `after` (exit 0) while a list-bounds fixture still aborts (exit 1);
  `build --strip-checks all` produces a binary that prints `after` (exit 0);
  the usage-error matrix covers missing/unknown/duplicate modes on all three
  commands and rejection on `check`/`trace`/`test`. `m0.rs` help test checks
  `--strip-checks <mode>`. `cargo fmt --all -- --check` clean.
- **Deferred:** partial stripping of arithmetic/bounds checks, per-function
  strip attributes, a manifest/profile setting, and any automatic proof-driven
  stripping (still forbidden by design).

## D033 — Minimal package manifest (`octo.toml`) — 2026-12-25 — accepted, measured

- **Motivation:** M4 lists a package manifest and module/object caching. Octo
  has relative imports and one compilation unit per entry file, so module
  object caching has no separate module boundary yet and D030 already caches
  whole native executables; a small manifest that names the package and entry
  is the useful, reversible first step.
- **Format:** `octo.toml` in the current working directory only (no upward
  search, no environment override, no CLI flag yet). Dependency-free parser.
  Only one `[package]` section with exactly two keys:
  `name = "<ascii>"` and `entry = "<path>"`, both double-quoted strings
  (`\"` and `\\` escapes supported; other escapes rejected). `name` must be
  non-empty ASCII letters/digits/`_`/`-`; `entry` must be non-empty and is
  used as a path relative to the manifest directory (the current directory).
  Blank lines and `#` comments (full-line or trailing outside strings) are
  allowed. Unknown sections/keys, duplicate sections/keys, malformed lines or
  strings, invalid names, and missing fields are errors, never ignored:
  `error: octo.toml:<line>: <message>` on stderr, exit 1. A present but
  unreadable manifest is also exit 1 (`error: cannot read \`octo.toml\`: ...`).
  The manifest is not an allowlist: relative `import` paths in the entry file
  keep working as before.
- **Resolution rules:** when `<file>` is omitted, `check`, `build`, `run`,
  `trace`, `test`, `prove`, and `emit` read `entry` from `octo.toml`; options
  such as `test -k`/`--list`, `build -o/--library/--target/--strip-checks`,
  `run --link/--strip-checks`, and `emit --emit=ll/--library/--target/
  --strip-checks` still parse normally without a file. When no file and no
  manifest exist, the command is a usage error (exit 2):
  `error: \`<command>\` requires a source file or an octo.toml with
  \`[package] name\` and \`entry\` in the current directory`.
  When an explicit `<file>` is given, `octo.toml` is not read at all (even an
  invalid manifest is ignored) and all previous defaults are unchanged.
- **Default output names:** when a manifest supplied the entry (`build`
  without `<file>`), the default output uses `name` instead of the entry
  file's stem: native executable `<name>`, library `lib<name>.a`, wasm
  `<name>.wasm`, and `--rust-crate` uses `<name>` as the generated package
  stem. An explicit `-o` always wins. `build <file>` without a manifest keeps
  `a.out` / `lib<stem>.a` / `<stem>.wasm` exactly as before.
- **Not added:** dependencies/registry, workspaces, profiles/optimization
  settings, multiple targets, manifest discovery upward or via flags,
  lockfiles, and module object caching. Relative imports and the D030
  executable cache are unchanged.
- **Measured verification (2026-12-25):** new `crates/cli/tests/manifest.rs`
  (5 tests) creates temp directories and checks: with comments/inline comment
  in `octo.toml`, `check`/`run`/`build`/`emit`/`test`/`test -k --list`/
  `prove`/`trace` all work without a file; `build` creates `<name>` (not
  `a.out`) and the binary prints the expected output; `emit` IR contains the
  entry path; library and wasm builds create `lib<name>.a` and `<name>.wasm`
  while `-o` overrides; an explicit file works even with an invalid manifest
  and keeps `a.out`; missing manifest+file exits 2 for all seven commands (`fmt`
  joined the manifest-fallback commands in D034); a
  12-case invalid-manifest matrix exits 1 with line-located `octo.toml:`
  errors. `m0.rs` help test checks `octo.toml`. `cargo fmt --all -- --check`
  clean; full workspace suite green.

## D034 — Canonical formatter (`octo fmt`) — 2026-12-25 — accepted, measured

- **Motivation:** M4 lists `fmt` once the grammar is stable. The parser accepts
  exactly one statement/declaration header per physical line (no multi-line
  expressions), so a line-oriented canonical formatter can normalize
  indentation and token spacing while preserving every comment and every code
  line's token sequence, without inventing AST reflow rules or dropping
  trivia.
- **CLI:** `octo fmt [--check] [<file>]`. Like the other source commands,
  omitting `<file>` resolves `entry` from `octo.toml` in the current directory
  (extends D033's resolution list to `fmt`). Unknown options, duplicate
  `--check`, extra positionals, and missing file+manifest are exit-2 usage
  errors. Default mode rewrites the file in place only when the formatted text
  differs, and is silent on success. `--check` never writes: it exits 0
  silently when already formatted, and exits 1 with
  `error: \`<path>\` is not formatted; run \`octo fmt <path>\`` on stderr
  (empty stdout) when formatting would change the file. Input is validated by
  the real lexer and parser first; invalid sources print the normal
  line-located `error[E0001]`/`error[E0002]` diagnostic, exit 1, and leave the
  file untouched.
- **Canonical style (implemented in `crates/compiler/src/formatter.rs`):**
  - Indentation is 4 spaces per block depth as derived from the lexer's
    `Indent`/`Dedent` stream (tabs/other indentation styles normalize to
    4 spaces per level, preserving the exact nesting/token stream).
  - One code line per statement/declaration header (same line structure as
    input; no line wrapping or reflow yet).
  - Spaces around binary operators (`+ - * / %`, comparisons, `and`, `or`),
    `=`, and `->`; unary `-` binds tightly (`-x`, `x - -2`); `not` is followed
    by a space (`not flag`, `not (x == y)`); no spaces around `.`, `..`
    (`0..10`), indexing/generic brackets (`xs[0]`, `List[Int]`), or before
    `,`/`:`/closing brackets; `, ` and `: ` after separators; no space before
    `(` for calls/declarations (`def f(x: Int)`, `print(x)`), but keyword
    grouping like `if (x)` keeps a space; all keywords/idents/literals are
    space-separated (`export "C" def`, `extern "C":`, `for i in 0..10:`).
  - String literals are re-emitted with canonical escapes (`\n`, `\t`, `\r`,
    `\0`, `\\`, `\"`); other characters verbatim.
  - Comments are never dropped: trailing comments keep their exact text after
    a canonical two-space gap; standalone comments keep their original
    relative block depth (original indent width mapped to the nearest enclosing
    code depth); comment text is preserved (trailing whitespace trimmed). `#`
    inside string literals is not a comment.
  - Blank lines collapse to at most one; leading/trailing blank lines are
    removed; output ends with exactly one newline (empty output for an empty
    file). `#`-only files keep their comments.
- **Guarantees/tests:** formatting is idempotent
  (`format(format(s)) == format(s)`) and preserves the lexer token-kind stream
  (comments/blank lines produce no tokens; indentation depth and code lines are
  preserved). Compiler unit tests (5) cover spacing/indentation, unary/binary
  minus and ranges, comments/strings/blank-line collapsing, declarations/
  contracts/match/extern/export/test style, and invalid-source rejection. CLI
  `crates/cli/tests/fmt.rs` (7 tests) covers in-place rewrite + silent second
  run, `--check` exit 0/1 without writing, invalid source left untouched,
  comment/string/token preservation, manifest fallback, usage errors, and a
  sweep over every `*.octo` fixture under `examples/` and `tests/`: every
  parseable fixture (plus `PRELUDE_SOURCE`) formats idempotently with an
  unchanged token-kind stream, and every rejected fixture really fails lex or
  parse. `m0.rs` help test checks `fmt [--check] [<file>]` (removed from the
  unimplemented list).
- **Deferred:** line wrapping/reflow, import-file traversal, import sorting,
  configuration files/options, comment reflow, and format-on-build.

## D035 — Clang/LLVM CI matrix — 2026-12-25 — accepted, measured

- **Motivation:** M4 requires a CI matrix over Clang 19 and newer packaged
  LLVM, with IR tests as the gate. Octo emits textual LLVM IR, so a newer
  LLVM is a driver/flag test, not a compiler rewrite; the gate must actually
  run the workspace suite (including `octo emit --emit=ll` snapshots, run
  goldens, wasm host tests, and Rust interop) under each matrix Clang.
- **Gate script:** `scripts/ci.sh [clang ...]` (default `clang-19`) runs
  `cargo fmt --all -- --check`, then for each Clang executes
  `OCTO_CLANG=<clang> cargo test --workspace`, checking the executable exists
  and printing its `--version` line and a final `matrix: ok` summary. IR
  snapshots are part of the workspace suite (`llvm_ir` unit tests and
  `m0.rs` UI snapshots), so each leg is the gate.
- **Workflow:** `.github/workflows/ci.yml` runs `ubuntu-24.04` with a
  `fail-fast: false` matrix of Clang 19, 20, and 23 installed from
  `apt.llvm.org/noble` (`clang-<N>` + `lld-<N>` for wasm-ld), Rust 1.96.0 via
  rustup with `rustfmt` and the `wasm32-unknown-unknown` target, Node 22 for
  wasm host tests, and `./scripts/ci.sh clang-<N>`. It is a thin wrapper around
  the local gate. Validated with `actionlint 1.7.7`; not executed on GitHub
  from this local-only repository (no remote) — see measured evidence below.
- **Test-harness portability fix:** previously every CLI integration test
  helper removed `OCTO_CLANG`, so setting `OCTO_CLANG` for a matrix leg
  would not exercise that compiler. All helpers (`m0.rs`, `cache.rs`,
  `baseline.rs`, `strip.rs`, `manifest.rs`, `fmt.rs`, `wasm.rs`, `interop.rs`,
  `oracle.rs`, `trace.rs`, `prove.rs`, `runner.rs`, `rust_to_octo.rs`,
  `rust_native.rs`) now leave `OCTO_CLANG` inherited: unset it resolves the
  documented default `clang-19`; set it exercises that compiler. `cache.rs`'s
  logging wrapper delegates to the selected Clang (from the test environment
  or `clang-19`), and its dummy shared library is built with that same Clang.
  `OCTO_RUNTIME` is still removed by helpers to keep the embedded runtime
  deterministic.
- **Measured verification (2026-12-25):**
  - Host Ubuntu 20.04, `clang-19` 19.1.7, Rust 1.96.0:
    `./scripts/ci.sh clang-19` green (fmt + full workspace suite).
  - Debian bookworm container with the host Rust 1.96.0 toolchain (including
    `wasm32-unknown-unknown`), `clang-20` 20.1.8 and `clang-23` 23.1.9 from
    `apt.llvm.org/bookworm`, plus `lld-20`/`lld-23` and Node 22.22.3:
    `./scripts/ci.sh clang-20 clang-23` green (fmt + full workspace suite
    under both; 50 unit tests + all CLI suites/wasm host/Rust interop).
  - `actionlint 1.7.7` reports no issues for `.github/workflows/ci.yml`.
  - Recorded in `docs/ci-matrix.md`.
- **Deferred:** Windows/macOS runners, ASan/UBSan jobs, coverage reports,
  caching of Cargo/apt on CI, aarch64, and running the workflow on a hosted
  GitHub remote (no remote exists here).

## D036 — C-ABI mapping for scalar lists — 2026-12-25 — accepted, measured

- **Motivation:** richer ABI types were deferred after D016–D028. `List[Int]`
  and `List[Bool]` are heap buffers of Copy elements with an existing
  `{ ptr, i64 }` representation, so they can cross the stable C ABI without a
  second runtime ABI or element-drop contract. `List[Str]`, nested lists,
  structs/enums/`Option`/`Result`, and the native Rust ABI stay out of this
  slice.
- **Surface/type validation:** C ABI `extern`/`export` parameters and returns
  accept `List[Int]` and `List[Bool]` in addition to `Int`, `Bool`, `Str`;
  `List[Str]`, `List[List[Int]]`, and other element types remain `E0009`.
  The native Rust ABI still rejects all `List` types and owned `Str` returns.
  `ref`/`mut ref` parameters remain rejected. The shared C ABI type predicate
  keeps the two ABI modes independent.
- **Representation and ownership:** `%T.CList = type { ptr, i64 }` is emitted
  only when a C ABI declaration/export uses a list (existing IR snapshots
  unchanged otherwise). `Int` elements are contiguous `i64`/`int64_t`; `Bool`
  elements are one byte each with values `0`/`1` (LLVM `i1` in memory, Rust
  `u8`/C `_Bool`). Unlike `Str`'s borrowed view, list **parameters and returns
  transfer ownership**, matching octo's move semantics:
  - octo -> Rust: passing a `List` to `extern "C"` moves the local in the
    borrow checker, lowers as `CallArg::Owned` (clearing the drop flag), and
    passes the `{ptr, len}` view in `%T.CList`. The bridge must copy/use the
    elements and release the buffer with `octo_free`. A bridge returning a
    list must allocate it with `octo_alloc`; octo receives an owning list
    and frees it.
  - Rust -> octo: an `export "C"` list parameter builds an owning octo list
    from the incoming view, so octo drops/frees the buffer at normal scope
    exit; the host transfers ownership and allocates non-empty buffers with
    `octo_alloc` (an empty list may be `{null, 0}`; `octo_free` ignores null).
    An exported list return is already caller-owned; the host frees it with
    `octo_free` and may call `octo_runtime_finish` after freeing all returns.
- **WebAssembly:** the same C-ABI wrappers apply to freestanding wasm32
  `export "C"` functions. On wasm32 `%T.CList` parameters flatten like
  `%T.CStr` to `(ptr i32, len i64)` and returns use a 16-byte sret out buffer;
  JS hosts allocate through the exported `octo_alloc` and free returned
  buffers with `octo_free`.
- **Interpreter/proof:** unchanged: extern calls remain native-only (the
  interpreter evaluates arguments then traps at the extern boundary), and
  extern calls stay outside the proof-lite fragment.
- **Tests/examples (measured 2026-12-25):**
  - Resolver unit tests accept scalar lists and reject `List[Str]`/nested
    lists in the C ABI while keeping Rust ABI rejections; `tests/ui/
    extern_types` and `export_types` diagnostics updated; new UI fixture
    `extern_list_move` verifies the move error; new exact IR snapshot
    `tests/ui/ir_cabi_list`.
  - `tests/interop/input.octo` + `examples/rust_bridge/src/lib.rs` exercise
    `List[Int]` sum/doubling and `List[Bool]` counting/inversion in the
    octo->Rust direction (with leak-checked frees).
  - `tests/rust_to_octo/{a.octo,b.octo,host.rs,expected.ll}` and
    `examples/rust_library.octo` + `examples/rust_host.rs` exercise both
    directions for `List[Int]` and `List[Bool]`, including empty/null lists.
  - `tests/wasm/library.octo` + `tests/wasm/host.mjs` +
    `tests/wasm/expected.ll`/`expected.stdout` exercise wasm32 list exports
    (`wasm_sum`, `wasm_twice`, `wasm_count_true`, `wasm_invert`).
  - Full workspace tests pass (51 compiler unit tests, 24 UI cases, 5
    interop, 2 `rust_to_octo`, 3 wasm, etc.); `./scripts/ci.sh` re-measured
    green on host `clang-19` 19.1.7 and Debian container `clang-20` 20.1.8 /
    `clang-23` 23.1.9 with Node 22.24.0 after the change (see
    `docs/ci-matrix.md`).
- **Deferred:** `List[Str]`/nested lists, struct/enum/`Option`/`Result` ABI
  mapping, `ref`/`mut ref` across the boundary, native Rust ABI aggregates,
  callbacks/threads, and automatic Cargo/manifest discovery.

## D037 — Struct methods — 2026-12-25 — accepted, measured

- **Surface:** struct methods are top-level declarations written
  `def Type.method(self: Type | ref Type | mut ref Type, ...):` and called
  with `receiver.method(args...)`. Methods are only allowed on user structs
  (not enums or built-in types); the first parameter must be named `self` and
  have the receiver struct type (value, `ref`, or `mut ref`). A method cannot
  be declared with `export`, duplicates per struct are `E0003`, and the method
  name `clone` is reserved because `.clone()` is built in. Associated/static
  methods, enum methods, closures, and field/index assignment are out of this
  slice. A `mut ref` method can reassign the whole `self` value.
- **Desugaring and semantics:** a method call resolves to an ordinary HIR
  `Callee::Function` call with the receiver passed as the first argument. The
  method's HIR name is `Type.method` (LLVM symbol
  `@octo_fn_Type.method`), so diagnostics, contracts, trace output, and
  proof-lite use the qualified name. Receiver modes reuse the existing
  value/reference rules: a value receiver accepts any expression and
  copies/moves it like a normal argument; a `ref`/`mut ref` receiver requires
  a variable (or another reference parameter) and takes a call-scoped borrow
  through the existing borrow checker; passing an immutable reference to a
  `mut ref` receiver is `E0006`. No runtime method table or dynamic dispatch
  exists, and no borrow/lowering/LLVM/interpreter/proof stage needed a
  method-specific path.
- **Diagnostics:** unknown receiver struct, method/name issues, and duplicate
  methods are `E0003`; receiver/argument type mismatches and non-struct
  receivers are `E0004`; `mut ref` receiver mutability conflicts are `E0006`;
  exported methods are `E0009`.
- **Tests (measured 2026-12-25):** parser test for dotted declarations;
  resolver tests covering receiver modes, desugared first-argument calls, and
  invalid declarations/calls; `tests/run/methods` and
  `tests/oracle/methods` exercise value/ref/mut-ref receivers, nested method
  calls, owned `Str`/`List` struct fields, contracts, and native/interpreter
  parity; UI diagnostics `method_signature`, `method_unknown`,
  `method_ref_receiver`; exact IR snapshot `tests/ui/ir_methods`; formatter
  fixture sweep covers the new fixtures. Full workspace tests and
  `cargo fmt --all -- --check` pass.
- **Deferred:** closures, associated/static methods, enum methods, traits,
  operator overloading, field/index assignment, and user generics.

## D038 — Field and list-element place assignment — 2026-12-25 — accepted, measured

- **Surface:** `target = value` now accepts place chains rooted in a local
  variable or reference parameter: fields (`p.x`), nested fields
  (`b.inner.v`), list elements (`xs[i]`), mixed chains (`b.nums[1]`,
  `xs[i].field`), and receiver fields in methods (`self.x = ...`). Existing
  `name = value` and annotated declarations are unchanged. Compound assignment
  (`+=`), destructuring/swap syntax, field/index assignment through temporary
  or call results, and annotation on field/element targets remain unsupported.
  Parser rejects non-place targets as `E0001`; resolver rejects type mismatches
  (`E0004`), immutable reference roots (`E0006`), and borrow-checker rejects
  roots that are borrowed or moved (`E0006`).
- **Evaluation and ownership:** a place assignment evaluates the RHS expression
  before evaluating target index expressions (locked by a
  `bump_index(i)` oracle test: `ys[i] = bump_index(i)` increments `i` first,
  then stores at the new index). The target's existing value is dropped before
  the new value is stored when the place type is affine (for example replacing
  a `Str`/`List` struct field or a `List[Str]` element); copy places skip the
  drop. Moving an affine RHS into the place clears the source drop flag, and
  the root local/parameter remains responsible for dropping the stored value
  at scope exit. List-element targets retain the existing `[`-span bounds trap.
  Assigning a field or element rooted in an immutable `ref` is rejected, as is
  assigning while the root is borrowed (for example inside `for x in xs`) or
  moved. `mut ref` parameters and `mut ref` methods can now mutate individual
  fields; value receivers mutate only their local copy.
- **IR/interpreter/proof:** HIR gains `Stmt::AssignPlace { target, value,
  span }`; lowering emits one MIR `Stmt::AssignPlace { place, ty, value }`
  after lowering the RHS and target index expressions. LLVM computes a real
  place pointer (`GEP` into struct allocas/reference pointees, list buffer
  bounds check + element `GEP`), loads/drops the old affine value, and stores
  the new one. The MIR interpreter mutates the shared `Rc<RefCell<...>>` slot
  through nested field/list chains and logs `assign <place> = <value>` trace
  events. Proof-lite treats place assignment as out of fragment and marks
  affected paths `unknown` (golden `tests/prove/place_unknown`).
- **Tests (measured 2026-12-25):** parser test for field/index targets and
  non-place rejection; resolver test for mutating methods/places and immutable
  ref/type diagnostics; `tests/run/place_assign` and
  `tests/oracle/place_assign` (methods, `mut ref`, nested fields, owned
  `Str`/`List` replacement, affine list elements, RHS-before-index order);
  oracle `tests/oracle/place_bounds` (native/interpreter bounds trap parity);
  UI `place_assign_immutable`, `place_assign_borrow`, `place_assign_type`,
  `place_assign_target`, and exact IR snapshot `tests/ui/ir_place_assign`;
  trace golden `tests/trace/place_assign`; formatter fixture sweep covers new
  fixtures; full workspace tests and `cargo fmt --all -- --check` pass.
- **Deferred:** compound assignment, destructuring/swap, field/index mutation
  through temporaries, custom containers/indexing, and user generics.

## D039 — Compound assignment to places — 2026-12-25 — accepted, measured

- **Surface:** `target op= value` adds `+=`, `-=`, `*=`, `/=`, and `%=`
  where the target is a local variable or a D038 place chain rooted in a local
  or reference parameter (`x += 1`, `p.x -= 2`, `b.nums[i] *= 3`,
  `self.x += dx`). Results must keep the target type: `Int op= Int` for all
  five operators and `Str += Str` for concatenation; wrong operand kinds are
  `E0004` with the compound operator spelling (`+=`). Non-place targets are
  `E0001` with a compound-specific hint. Assigning to an immutable `ref`,
  while the root is borrowed, or to/through a moved root is `E0006`.
- **Evaluation and ownership:** the RHS expression is evaluated before target
  index expressions, matching D038; target index expressions are evaluated
  once (locked by `ys[bump_index(i)] += bump_value(i)` in the run/oracle
  fixture). The old place value is read, the operation uses the same
  overflow/division/bounds trap rules as binary operators, and the old affine
  value is dropped after the new value is computed and before it is stored.
  RHS operands are read non-moving like binary-expression operands, so
  `s += t` leaves a `Str` local `t` usable. Traps point at the compound
  operator span.
- **IR/interpreter/proof:** lexer adds `PlusEq`/`MinusEq`/`StarEq`/`SlashEq`/
  `PercentEq`; AST/HIR carry `CompoundAssign`; lowering emits one MIR
  `Stmt::CompoundAssign { place, ty, op, value, span }`. LLVM computes the
  place pointer once, loads the old value, reuses the binary arithmetic/string
  path, drops the old affine value, and stores. The interpreter reads the
  place, evaluates the binary operation, stores the result, and logs
  `assign <name> = ...` for local targets and `assign <place> = ...` for
  chains. Proof-lite treats compound assignment as out of fragment
  (`unknown`; whole-local built-in compound assignment was modeled later in
  D048); the formatter preserves the operator tokens.
- **Tests (measured 2026-12-25):** lexer/parser/resolver/formatter unit tests;
  `tests/run/compound_assign` and `tests/oracle/compound_assign` (all five
  integer operators, `Str +=`, owned fields, nested fields, methods including
  a `mut ref` method on an owned `Str` field, list elements, RHS-before-index
  and single index evaluation); oracle `compound_bounds` and
  `compound_div_zero`; UI `compound_assign_immutable`, `compound_assign_borrow`,
  `compound_assign_type`, `compound_assign_target`, `compound_assign_moved`,
  and exact IR snapshot `tests/ui/ir_compound_assign`; trace golden
  `tests/trace/compound_assign`; prove golden `tests/prove/compound_unknown`;
  formatter fixture sweep covers new fixtures; full workspace tests and
  `cargo fmt --all -- --check` pass.
- **Deferred:** destructuring/swap, operator overloading, custom indexing,
  compound operators on other types only if their binary operator is defined
  later, and compound assignment through temporaries/call results.

## D040 — Enum methods — 2026-12-25 — accepted, measured

- **Surface:** methods extend from D037 structs to user enums: top-level
  `def Enum.method(self: Enum | ref Enum | mut ref Enum, ...):` declarations.
  The existing method restrictions apply unchanged: the first parameter must
  be named `self` with the owner enum type (optionally `ref`/`mut ref`),
  methods cannot be exported, `.clone()` is reserved, duplicate methods per
  enum are rejected, and the owner must be a declared struct or enum.
  `value.method(args)` desugars to an ordinary function call with the receiver
  first (HIR `Enum.method`, LLVM `@octo_fn_Enum.method`); value receivers
  copy/move like normal arguments, while `ref`/`mut ref` receivers require a
  variable or reference parameter and reuse call-scoped borrowing. A `mut ref`
  receiver may reassign `self`. `Type.Variant(args)` remains variant
  construction; enum methods are called on values, and static/associated
  methods remain unsupported.
- **Semantics:** enum methods reuse existing ref/move and pattern-matching
  rules. Matching a `ref` receiver of an affine enum directly is rejected by
  the existing move check (clone it first, e.g. `match self.clone():`); copy
  enums can be matched through a `ref` receiver. Contracts, trace,
  proof-lite, drops, and the interpreter need no enum-specific changes.
  Declaration diagnostics now say "unknown type" / "receiver struct or enum
  type"; missing-method diagnostics name the owner kind (`enum Shape has no
  method ...`), while struct messages are unchanged.
- **Tests (measured 2026-12-25):** resolver test for value/ref/mut-ref enum
  methods plus invalid receiver, duplicate, missing-method, and export
  diagnostics; `tests/run/enum_methods` and `tests/oracle/enum_methods`
  (match through `ref`, copy and affine enums, `self.clone()`, value receiver
  on a literal, `mut ref` receiver reassigning `self`, contracts, nested
  method calls, native/interpreter parity); UI `enum_method_signature`,
  `enum_method_unknown`, `enum_method_ref_receiver`, and exact IR snapshot
  `tests/ui/ir_enum_methods`; trace golden `tests/trace/enum_methods`; prove
  golden `tests/prove/enum_method_proved`; formatter fixture sweep covers the
  new fixtures; full workspace tests and `cargo fmt --all -- --check` pass.
- **Deferred:** static/associated methods, traits, dynamic dispatch, and
  matching an affine enum through a reference without cloning.

## D041 — Associated functions — 2026-12-25 — accepted, measured

- **Surface:** a top-level dotted declaration `def Type.name(params...):` on a
  user struct or enum whose first parameter is not `self` is an associated
  function, called as `Type.name(args)`. Declarations whose first parameter is
  named `self` remain instance methods (D037, D040) and must have the owner
  type; `self` in any later parameter position is rejected. Associated
  functions cannot be exported, `.clone()` is reserved, and they share the
  `(Type, name)` namespace with instance methods (duplicates are `E0003`) and
  with enum variants (an associated function named like a variant is `E0003`,
  while `Enum.Variant(args)` remains variant construction).
- **Resolution/desugaring:** `Type.name(args)` is resolved before the
  type-as-value diagnostic; arguments use the normal value/ref/mut-ref rules
  via the shared direct-argument path. The call lowers to an ordinary
  `Callee::Function` with no receiver (HIR `Type.name`, LLVM
  `@octo_fn_Type.name`); contracts, trace, proof-lite, drops, and the
  interpreter are shared with functions. Calling an instance method through
  the type name reports `requires a receiver; call it on a value`; missing
  members report `struct ... has no associated function ...` or
  `enum ... has no variant or associated function ...`. Export messages now
  spell the dotted name directly (`\`Point.add\` cannot be exported`).
- **Tests (measured 2026-12-25):** resolver test for associated functions on
  structs/enums (including ref parameters and zero-param functions) and
  invalid receiver/missing-member/variant-conflict/duplicate/non-first-self/
  argument-count diagnostics; `tests/run/associated_functions` and
  `tests/oracle/associated_functions`; UI `associated_requires_receiver`,
  `associated_missing`, `associated_variant_conflict`,
  `associated_arg_count`, and exact IR snapshot
  `tests/ui/ir_associated_functions`; trace golden
  `tests/trace/associated_functions`; prove golden
  `tests/prove/associated_proved`; formatter fixture sweep covers the new
  fixtures; full workspace tests and `cargo fmt --all -- --check` pass.
- **Deferred:** traits, closures, dynamic dispatch, operator overloading,
  user generics, and function values (associated functions require a call
  with parentheses and are exported through top-level wrappers only).

## D042 — Swap statements — 2026-12-25 — accepted, measured

- **Surface:** a statement `first, second = second, first` swaps two place
  expressions (`Int`, `Bool`, `Str`, structs, enums, lists, fields, and list
  elements included). The parser accepts only the exact reversed-place form;
  general destructuring and arbitrary parallel assignment remain unsupported
  (`E0001` "only swap form `a, b = b, a` is supported"). Both targets must be
  assignable places rooted in a local or reference parameter (`E0001`
  "swap target must be a variable, field, or list element"); both target types
  must match (`E0004`), and the target root must not be an immutable `ref`,
  borrowed, or moved (`E0006`).
- **Semantics/desugaring:** each target place is evaluated once, left then
  right, so index expressions run once in that order; the right-hand side is
  the same two places and is not evaluated separately. Values exchange
  without drops (both old values remain owned by their new places), affine
  values swap ownership without changing move/drop state, and swapping the
  same place is a no-op. AST/HIR carry `Stmt::Swap { first, second }`; lowering
  emits one MIR `Stmt::Swap { left, right, ty }`. LLVM computes both place
  pointers (checking bounds for indices), loads both values, and stores them
  swapped. The interpreter evaluates both old values before assigning them
  back, keeps shared-slot/ref mutation, and logs
  `swap <left> <-> <right> | locals: <locals>` when tracing. Proof-lite treats
  swap as out of fragment (`unknown`; whole-local swap was modeled later in
  D048) and marks both roots modified for loop havoc.
- **Tests (measured 2026-12-25):** parser test for local/field/index swap
  forms and syntax rejections; resolver test for swap lowering plus type and
  immutable-ref diagnostics; `tests/run/swap` and `tests/oracle/swap` (locals,
  struct/list fields, affine `Str`, list elements, self-swap, interpreter vs
  native parity); UI `swap_target`, `swap_type`, `swap_immutable`,
  `swap_moved`, `swap_borrow` (`swap_form` was later replaced by
  `parallel_assign_count` when D043 lifted the general parallel-assignment
  restriction), and exact IR snapshot
  `tests/ui/ir_swap`; trace golden `tests/trace/swap`; prove golden
  `tests/prove/swap_unknown`; formatter fixture sweep covers the new
  fixtures; full workspace tests and `cargo fmt --all -- --check` pass.
- **Deferred:** general destructuring/parallel assignment, multiple targets,
  swap expressions/values (swap is statement-only and requires the reversed
  place form), and custom indexing.

## D043 — Multi-target parallel assignment — 2026-12-25 — accepted, measured

- **Surface:** `p1, p2, ... = e1, e2, ...` assigns existing locals and D038
  place chains in parallel; one RHS expression is required per target
  (`E0001` count diagnostic). The exact reversed two-place form still parses
  as D042 `Swap`; all other forms parse as `ParallelAssign`. Tuple/pattern
  destructuring and assignment-declaring new locals remain unsupported.
  Targets must be places rooted in a local or reference parameter; immutable
  `ref`, borrowed, and moved chain roots are `E0006`; per-pair type mismatches
  are `E0004`; `None` values/targets are rejected like other assignments.
- **Semantics/lowering:** all RHS expressions are evaluated left-to-right into
  hidden temporaries first, then all target index expressions are evaluated
  left-to-right, then targets store left-to-right through ordinary assignment
  semantics. This preserves D038's RHS-before-index rule, evaluates each index
  once, drops old affine target values before storing, moves affine RHS values
  (clearing source drop flags), lets whole-local targets overwrite a
  previously moved local, and leaves chain targets rooted in moved locals
  rejected. HIR `Stmt::ParallelAssign` lowers to existing MIR `Assign`/
  `AssignPlace` statements with hidden temps (no new MIR opcode); LLVM,
  interpreter, drops, and trace reuse those statements (trace logs each target
  assignment in order). Proof-lite reports `unknown` and havocs all target
  roots (whole-local modeled parallel assignment was added later in D049).
- **Tests (measured 2026-12-25):** parser test for two- and three-target
  parallel statements and count/target syntax diagnostics; resolver test for
  local/field/multi-target lowering plus type and immutable-ref diagnostics;
  `tests/run/parallel_assign` and `tests/oracle/parallel_assign` (3-way
  rotation, affine string rotation, field/index targets, RHS-before-index
  ordering, interpreter/native parity); UI `parallel_assign_count`,
  `parallel_assign_type`, `parallel_assign_immutable`,
  `parallel_assign_moved`, `parallel_assign_borrow`, updated `swap_target`,
  and exact IR snapshot `tests/ui/ir_parallel_assign`; trace golden
  `tests/trace/parallel_assign`; prove golden `tests/prove/parallel_unknown`;
  formatter fixture sweep covers the fixtures; full workspace tests and
  `cargo fmt --all -- --check` pass.
- **Deferred:** tuple/pattern destructuring, assignment that declares new
  locals, swap expressions, and custom indexing.

## D044 — Operator overloading via `op_*` methods — 2026-12-25 — accepted, measured

- **Surface:** user structs/enums may define ordinary instance methods named
  `op_add`, `op_sub`, `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`,
  `op_le`, `op_gt`, `op_ge`, `op_neg`, and `op_not` to overload `+`, `-`,
  `*`, `/`, `%`, `==`, `!=`, `<`, `<=`, `>`, `>=`, unary `-`, and unary `not`.
  Dispatch happens only when the left operand (or unary operand) has a user
  struct/enum type and the corresponding instance method exists; built-in
  Int/Bool/Str rules take precedence, so `2 * v` remains a built-in Int error.
  `and`/`or` (completed later in D050), compound assignment (`+=` etc.),
  indexing, and built-in type operators are not overloadable, and there is no
  rhs/cross-type dispatch or automatic `!=` from `==`.
- **Method rules:** operator methods are normal methods (leading `self` with
  the owner type, `.clone()` reservation, shared `(Type, name)` namespace).
  A binary operator method must take exactly 2 parameters (`self` plus one
  operand); a unary method must take exactly 1 (`self`). Comparison methods
  must return `Bool`; arithmetic, `op_neg`, and `op_not` must return any
  non-`None` type. Receiver and operand modes reuse ordinary method rules:
  value receivers/operands copy or move, while `ref`/`mut ref` require a
  variable and use call-scoped borrowing.
- **Resolution/lowering:** the resolver desugars the operator to a normal HIR
  `Callee::Function` call with the receiver first (`@octo_fn_Type.op_name` in
  LLVM); no MIR, codegen, interpreter, or proof-lite changes are needed.
  `op_*` methods remain directly callable. Missing methods on a user LHS are
  `E0004` `operator `+` is not defined for `Point`` with a `def
  Point.op_add(...)` hint; unary phrasing is parallel. Wrong arity/return types
  are `E0004` with method-specific messages; operand/receiver errors reuse
  shared method argument diagnostics. Trace shows the desugared call, and
  proof-lite reports `unknown` for user calls.
- **Tests (measured 2026-12-25):** resolver test for positive operator
  desugaring and missing/arity/return/operand-ref/unary diagnostics;
  `tests/run/operator_overloading` and `tests/oracle/operator_overloading`
  (all binary operators, unary `-` and `not`, mixed operand types, enums,
  affine value-receiver struct, interpreter/native parity); UI
  `operator_overload_missing`, `operator_overload_arity`,
  `operator_overload_return`, `operator_overload_operand_ref`,
  `operator_overload_not_return`, and exact IR snapshot
  `tests/ui/ir_operator_overloading`; trace golden
  `tests/trace/operator_overloading`; prove golden
  `tests/prove/operator_unknown`; formatter fixture sweep covers the fixtures;
  full workspace tests and `cargo fmt --all -- --check` pass.
- **Deferred:** compound-assignment overloading (completed in D046),
  rhs/cross-type dispatch (completed in D045), automatic `!=` from `==`
  (completed in D045), overloadable `and`/`or` (completed in D050),
  overloading built-in types, and traits/dynamic dispatch.

## D045 — Reverse operator dispatch and automatic `!=` — 2026-12-25 — accepted, measured

- **Surface:** in addition to D044 forward `op_*` methods, user structs/enums
  may define reverse operator methods `op_radd`, `op_rsub`, `op_rmul`,
  `op_rdiv`, `op_rmod`, `op_req`, `op_rne`, `op_rlt`, `op_rle`, `op_rgt`, and
  `op_rge` so a mixed expression whose right operand has a user struct/enum
  type can dispatch to that type (`4 * vec`, `7 == num`). There are no reverse
  unary methods. When a user type defines `op_eq` but not `op_ne`, `a != b`
  automatically desugars to `not (a.op_eq(b))`; the same fallback applies to
  a reverse `op_req` when `op_rne` is absent. An explicit `op_ne`/`op_rne`
  always wins over automatic negation.
- **Dispatch order:** built-in Int/Bool/Str rules take precedence (so
  `2 * v` with `Int` and a user type stays a built-in type error); otherwise a
  forward `op_*` method on the left user type is used; then a reverse `op_r*`
  method on the right user type; otherwise the existing missing-operator
  diagnostic applies (for a user LHS the `!=` hint now also mentions `op_eq`
  automatic fallback). `and`/`or`, compound assignment, indexing, and built-in
  types remain non-overloadable.
- **Evaluation order/lowering:** source evaluation order is preserved for
  side effects: for a reverse call, the left operand is evaluated first and
  the right receiver second (`make_lhs() + make_wrap()` evaluates `make_lhs`
  first). HIR adds `ExprKind::ReverseCall { callee, receiver, operand }`;
  the borrow checker checks the operand then the receiver in source order
  (releasing any borrows in reverse) while the lowered MIR `RValue::Call`
  passes `[receiver, operand]` in method parameter order. LLVM, the
  interpreter, trace, and proof-lite reuse the ordinary call path; trace shows
  the desugared call and proof-lite reports `unknown`.
- **Validation:** reverse methods use the same rules and `E0004` diagnostics
  as forward operator methods (binary arity 2, comparisons return `Bool`,
  arithmetic must return a non-`None` type; wrong arity/return are
  `E0004` naming `Type.op_r*`), and receiver/operand modes reuse ordinary
  method argument rules (value copies/moves, `ref`/`mut ref` require a
  variable and call-scoped borrow).
- **Tests (measured 2026-12-25):** resolver test
  `resolves_reverse_operators_and_automatic_ne` (reverse dispatch counts,
  forward precedence over reverse, arity/return/operand-ref errors, and
  automatic `!=` fallback via a bad-return `op_eq` diagnostic);
  `tests/run/operator_reverse`, `tests/oracle/operator_reverse`, and
  `tests/trace/operator_reverse` (reverse `4 * vec`, automatic `!=`,
  reverse `==`/`!=`, forward precedence, explicit `op_ne` preference, and
  source-order evaluation); UI `operator_reverse_arity`,
  `operator_reverse_return`, `operator_reverse_receiver_ref`,
  `operator_auto_ne_return`, and exact IR snapshot
  `tests/ui/ir_operator_reverse`; prove golden `tests/prove/reverse_unknown`;
  formatter fixture sweep covers the fixtures; full workspace tests and
  `cargo fmt --all -- --check` pass (host `clang-19`).
- **Deferred:** compound-assignment overloading (completed in D046),
  overloadable `and`/`or`, overloading built-in types, traits/dynamic
  dispatch, and reverse unary operators.

## D046 — In-place compound-assignment operator methods — 2026-12-25 — accepted, measured

- **Surface:** when the target of `x op= y` (`+=`, `-=`, `*=`, `/=`, `%=`)
  has a user struct/enum type `T`, the resolver dispatches to the in-place
  instance method `T.op_iadd`, `T.op_isub`, `T.op_imul`, `T.op_idiv`, or
  `T.op_imod` on the target type. Built-in `Int`/`Str` compound assignment
  keeps D039 rules and cannot be overloaded; there are no reverse in-place
  methods, and a missing `op_i*` method never falls back to `op_add` plus
  assignment (binary-method fallback was added in D047).
- **Method rules:** in-place operator methods are ordinary instance methods
  with exactly 2 parameters (`self` plus one operand), a `self: mut ref T`
  receiver, and return type `None`; operand modes reuse ordinary method
  argument rules (value copies/moves, `ref`/`mut ref` require a variable and
  call-scoped borrow). Because `mut ref self` requires a variable, user-type
  compound targets must be plain locals or reference parameters; a field or
  list-element target is rejected with
  `compound assignment \`+=\` requires a variable target for \`T.op_iadd\``
  (built-in `Int`/`Str` compound assignment keeps full D038 place chains).
  Missing methods are `E0004` `operator \`+=\` is not defined for \`T\`` with
  a `def T.op_iadd(self: mut ref T, other: ...):` or
  `target = target + value` hint; wrong arity, non-`mut ref` self, or a
  non-`None` return are `E0004` naming `T.op_iadd`.
- **Semantics/lowering:** the resolver desugars `x op= y` to an ordinary HIR
  expression-statement call `T.op_i*(ref x, y)` with arguments `[x, y]`; no
  new HIR/MIR variant, codegen, interpreter, or proof-lite path is added.
  The RHS is evaluated before the call; the target is mutably borrowed as
  `self` for the call and the method mutates it in place (including `self.x
  = ...`, `self.s += ...`, or reassigning `self`), so there is no post-call
  old-value drop/store sequence. Aliasing the target in the operand
  (`p += p`, value or ref mode) is `E0006`, and moved targets are `E0006`.
  Trace shows the desugared call and proof-lite reports `unknown`; `op_i*`
  methods remain directly callable as ordinary methods.
- **Tests (measured 2026-12-25):** resolver test
  `resolves_compound_operator_overloading_and_rejects_invalid_methods`
  (desugaring to calls with no `CompoundAssign`, missing method, arity,
  non-`mut ref` self, non-`None` return, field target, operand type);
  `tests/run/operator_compound`, `tests/oracle/operator_compound`, and
  `tests/trace/operator_compound` (all five operators, affine `Str` target,
  enum target with `self` reassignment, direct `op_iadd` call, and RHS
  evaluation before the in-place call); UI `compound_overload_missing`,
  `compound_overload_arity`, `compound_overload_self`,
  `compound_overload_return`, `compound_overload_target`,
  `compound_overload_operand`, `compound_overload_borrow`,
  `compound_overload_moved`, and exact IR snapshot
  `tests/ui/ir_operator_compound`; prove golden
  `tests/prove/compound_overload_unknown`; formatter fixture sweep covers the
  fixtures; full workspace tests and `cargo fmt --all -- --check` pass (host
  `clang-19`).
- **Deferred:** reverse in-place operators, fallback from `op_i*` to `op_*`
  plus assignment (completed in D047), field/list-element targets for
  overloaded compound operators, overloadable built-in types, overloadable
  `and`/`or`, reverse unary operators, and traits/dynamic dispatch.

## D047 — Compound assignment fallback to binary operator methods — 2026-12-25 — accepted, measured

- **Surface:** for a user struct/enum target `T`, `x op= y` (`+=`, `-=`, `*=`,
  `/=`, `%=`) still prefers D046 in-place `op_iadd`/`op_isub`/`op_imul`/
  `op_idiv`/`op_imod`; when that method is missing, the resolver tries the
  D044/D045 binary operator dispatch for `x op y` (forward `op_*` on `T`,
  then reverse `op_r*` on a user RHS type). If the resolved binary method
  returns `T`, the statement desugars to the local assignment
  `x = x op y`; if the result type differs, it is `E0004`
  `compound assignment result ... does not match target type ...`. If neither
  an in-place nor a binary method exists, the missing diagnostic is `E0004`
  `operator \`+=\` is not defined for \`T\`` with hints covering
  `T.op_iadd`, `T.op_add`, and `x = x + value`. An existing but invalid
  `op_i*` method still reports its D046 validation error and does not fall
  back.
- **Targets/ownership:** user-type compound targets remain variables only
  (locals or reference parameters); a field/list-element target is rejected
  before binary dispatch with `compound assignment \`+=\` requires a variable
  target`. Fallback lowering uses ordinary local assignment semantics:
  the RHS evaluates before the operator call and before loading/assigning
  the target, a `ref` receiver borrows the target while the old affine value
  is dropped after the result is computed and before the store, and a value
  receiver moves an affine target into the call and stores the result without
  a double drop. Aliasing follows the binary method's receiver mode:
  `x += x` works with copy types and `ref` receivers (immutable borrows), but
  an affine value receiver reports `E0006` use of moved value. Trace shows
  the binary operator call followed by the assignment; proof-lite reports
  `unknown`.
- **Tests (measured 2026-12-25):** resolver test
  `resolves_compound_fallback_to_binary_operator_methods` (forward fallback,
  reverse `op_radd` fallback, in-place precedence, result mismatch, missing
  diagnostic, field target); `tests/run/operator_compound_fallback`,
  `tests/oracle/operator_compound_fallback`, and
  `tests/trace/operator_compound_fallback` (forward/reverse fallback, affine
  `ref` and value receivers, in-place precedence, `x += x`, RHS-before-call
  order); UI `compound_overload_missing` updated hint,
  `compound_fallback_result`, `compound_fallback_target`,
  `compound_fallback_moved`, and exact IR snapshot
  `tests/ui/ir_compound_fallback`; prove golden
  `tests/prove/compound_fallback_unknown`; formatter fixture sweep covers the
  fixtures; full workspace tests and `cargo fmt --all -- --check` pass (host
  `clang-19`).
- **Deferred:** field/list-element targets for user compound operators,
  reverse in-place operators, fallback for built-in types, overloadable
  `and`/`or`, reverse unary operators, and traits/dynamic dispatch.

## D048 — Proof-lite models whole-local compound assignment and swap — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now models built-in whole-local compound
  assignment (`x op= v` where the target is a plain local and the operation
  stays in the linear fragment: `+=`, `-=`, `*=` on modeled `Int` values with
  constant multiplication) and whole-local swap (`a, b = b, a` where both
  targets are plain locals holding modeled `Int`/`Bool` symbols). Operand and
  arithmetic evaluation reuse the ordinary binary-expression fragment rules
  (mathematical integers, linear expressions).
- **Out of fragment:** `/=`/`%=` compound, `Str +=`, field/list-element
  compound targets, field/list-element swap targets, and parallel assignment
  remain `unknown` and remove/havoc the relevant roots. Whole-local compound
  on a missing/out-of-fragment target symbol marks the state unknown and
  removes the target; whole-local swap with either symbol missing removes both
  roots and marks the state unknown.
- **Implementation:** `prove.rs` factors binary operator modeling into a
  shared `eval_binary(op, left, right)` used by both expressions and compound
  statements; whole-local `CompoundAssign` evaluates the RHS then the old
  target symbol and stores the modeled result, and whole-local `Swap` exchanges
  environment symbols. No HIR, MIR, LLVM, interpreter, or borrow-checker
  changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `compound_local_proved`
  (`+=`, `*=`, `-=` transformation proved), `compound_local_failed` (wrong
  post-state expectation reported `failed`), `compound_local_unknown`
  (`x /= 2` stays `unknown`), `swap_proved` (Int and Bool whole-local swap
  proved via a captured parameter), and `swap_unknown` converted to a field
  swap (`p.x, p.y = p.y, p.x`) to keep place-chain `unknown` coverage; full
  prove suite is 20 cases; full workspace tests and
  `cargo fmt --all -- --check` pass (host `clang-19`: 70 compiler unit tests,
  84 UI cases, 15 run cases, 30 oracle cases, 14 trace cases, 20 prove cases).
- **Deferred:** proof-lite modeling of field/index place updates, parallel
  assignment, `/`/`%`/non-linear arithmetic, strings/structs/enums, and
  user-call effects.

## D049 — Proof-lite models whole-local parallel assignment — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now models parallel assignment (D043) when
  every target is a plain local and every RHS expression evaluates in the
  linear fragment. All RHS expressions are evaluated against the
  pre-statement environment (parallel semantics), then the modeled symbols
  are stored left-to-right into the target locals. The exact reversed
  two-place form remains D042 `Swap` and keeps its exchange modeling.
- **Out of fragment:** any field/list-element target, or any missing/
  out-of-fragment target or RHS symbol, removes all target roots and marks the
  state `unknown`, preserving conservative loop havoc behavior.
- **Implementation:** `prove.rs` replaces the blanket `ParallelAssign`
  unknown/havoc branch with whole-local parallel evaluation and left-to-right
  stores; no HIR, MIR, LLVM, interpreter, or borrow-checker changes.
- **Tests (measured 2026-12-25):** prove fixtures `parallel_proved` (3-way
  whole-local rotation with linear arithmetic proved), `parallel_local_failed`
  (wrong post-state expectation reported `failed`), `parallel_local_unknown`
  (whole-local targets with an out-of-fragment `/` RHS stay `unknown`), and
  `parallel_unknown` converted to a field-target form (`p.x, p.y = p.y,
  p.x + 1`) to retain place-chain `unknown` coverage; full prove suite is 23
  cases; full workspace tests and `cargo fmt --all -- --check` pass (host
  `clang-19`: 70 compiler unit tests, 84 UI cases, 15 run cases, 30 oracle
  cases, 14 trace cases, 23 prove cases).
- **Deferred:** proof-lite modeling of field/index place updates, `/`/`%`/
  non-linear arithmetic, strings/structs/enums, and user-call effects.

## D050 — Boolean operator overloading via `op_and`/`op_or` — 2026-12-25 — accepted, measured

- **Surface:** user structs/enums may overload `and` and `or` through ordinary
  instance methods named `op_and` and `op_or`. Dispatch applies only when the
  left operand is a user struct/enum and the method exists; built-in Bool
  `and`/`or` rules (including short-circuiting) keep precedence. Reverse
  `op_rand`/`op_ror` methods were added later in D053.
- **Method rules:** boolean operator methods are ordinary binary methods
  taking exactly 2 parameters (`self` plus one operand) and must return
  `Bool`; receiver/operand modes reuse ordinary method rules (value copies/
  moves, `ref`/`mut ref` require variables and call-scoped borrowing). A
  non-`Bool` return is `E0004` naming `Type.op_and`/`Type.op_or` with a
  boolean-operator hint; wrong arity uses the shared binary-operator
  diagnostic; operand mismatches reuse method argument diagnostics (the method
  chooses the operand type). Missing methods are `E0004` `operator \`and\` is
  not defined for \`T\`` with a `def T.op_and(...)` hint.
- **Semantics/lowering:** the resolver desugars an overloaded `and`/`or` to an
  ordinary HIR `Callee::Function` call with arguments `[receiver, operand]`.
  Unlike built-in Bool `and`/`or`, overloaded calls do **not** short-circuit:
  both the receiver and operand evaluate left-to-right before the method runs.
  No HIR/MIR/LLVM/interpreter/proof-lite changes are added; trace shows the
  desugared call and proof-lite reports `unknown`.
- **Tests (measured 2026-12-25):** resolver test
  `resolves_boolean_operator_overloading_and_rejects_invalid_methods`
  (desugaring count and no `Binary` `and`/`or`, missing method, `Bool` return
  diagnostic/hint, arity, built-in precedence/no reverse); `tests/run/operator_boolean`
  and `tests/oracle/operator_boolean` (struct and enum `op_and`/`op_or`,
  non-short-circuit evaluation order, built-in Bool short-circuit unchanged);
  `tests/trace/operator_boolean`; UI `operator_boolean_missing`,
  `operator_boolean_return`, `operator_boolean_arity`, and exact IR snapshot
  `tests/ui/ir_operator_boolean`; prove golden
  `tests/prove/operator_boolean_unknown`; formatter fixture sweep covers the
  fixtures; full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 71 compiler unit tests, 88 UI cases, 16 run cases, 31 oracle
  cases, 15 trace cases, 24 prove cases).
- **Deferred:** reverse `and`/`or` methods (completed in D053),
  short-circuiting user boolean operators, overloadable built-in types,
  reverse unary operators, and traits/dynamic dispatch.

## D053 — Reverse boolean operator methods `op_rand`/`op_ror` — 2026-12-25 — accepted, measured

- **Surface/dispatch:** user structs/enums may define reverse boolean methods
  `op_rand` and `op_ror` so a `Bool` left operand with a user right operand
  (`True and gate`, `False or gate`) dispatches to the right type's method.
  Dispatch order remains built-in Bool/Bool `and`/`or` (including
  short-circuiting), then forward `op_and`/`op_or` on a user left type, then
  reverse `op_rand`/`op_ror` on a user right type, then the existing
  diagnostic. There are no reverse-in-place or reverse unary methods.
- **Method rules:** reverse boolean methods are ordinary binary methods with
  exactly 2 parameters (`self` on the right-hand user type plus one `Bool`
  operand) and must return `Bool`; receiver/operand modes reuse ordinary
  method rules (value copy/move, `ref`/`mut ref` require variables and
  call-scoped borrows). Non-`Bool` returns are `E0004` naming
  `Type.op_rand`/`Type.op_ror` with a boolean-operator hint; wrong arity uses
  the shared binary-operator diagnostic. A missing reverse method with a user
  right operand reports `operator \`and\`/\`or\` requires Bool operands, found
  \`Bool\` and \`T\`` with a `def T.op_rand/op_ror(self: ..., other: Bool):`
  hint.
- **Semantics/lowering:** reverse calls resolve through the D045 HIR
  `ReverseCall` node with `[receiver, operand]`: source evaluation order is
  the left `Bool` operand then the right user receiver, and the lowered call
  still passes receiver first. Overloaded `and`/`or` calls do not
  short-circuit (matching D050); built-in Bool `and`/`or` short-circuiting is
  unchanged. No MIR/LLVM/interpreter/proof-lite changes are added; trace
  shows the desugared call and proof-lite reports `unknown`.
- **Tests (measured 2026-12-25):** resolver test
  `resolves_reverse_boolean_operators_and_rejects_invalid_methods`
  (`ReverseCall` desugaring without bool `Binary`, missing-method hint,
  `Bool` return diagnostic, arity); `tests/run/operator_reverse_boolean`,
  `tests/oracle/operator_reverse_boolean`, and
  `tests/trace/operator_reverse_boolean` (struct/enum reverse boolean ops,
  left-before-receiver evaluation order, no short-circuit on overloaded
  calls, built-in Bool short-circuit unchanged); UI
  `operator_reverse_boolean_return`, `operator_reverse_boolean_missing`,
  `operator_reverse_boolean_arity`, exact IR snapshot
  `tests/ui/ir_operator_reverse_boolean`; prove golden
  `tests/prove/operator_reverse_boolean_unknown`; formatter fixture sweep
  covers the fixtures; full workspace suite and `cargo fmt --all -- --check`
  pass (host `clang-19`: 72 compiler unit tests, 92 UI cases, 17 run cases,
  32 oracle cases, 16 trace cases, 31 prove cases).
- **Deferred:** short-circuiting user boolean operators, reverse unary/in-place
  methods, overloadable built-in types, and traits/dynamic dispatch.

## D051 — Proof-lite range-`for` loop invariants — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now analyzes range-`for` loops
  (`for i in start..end:`) that have explicit `invariant` clauses. A
  range-`for` without invariants remains `unknown`, matching `while`;
  `for ... in list` loops (completed in D052) and `match` remain out of
  fragment at D051.
- **Semantics:** `start` and `end` are evaluated once against the pre-loop
  environment; non-`Int` or out-of-fragment bounds make the state unknown.
  The loop variable is initialized to `start` for the entry invariant check.
  The loop body is havoced with a fresh symbolic iteration index plus
  body-modified locals, assuming the invariants and `index < end`; after a
  normal or `continue` body exit, the modeled loop variable is reset to
  `index + 1` regardless of body assignments to the visible loop variable
  (matching the hidden MIR iteration counter), and preservation proves the
  invariants at the next iteration. The captured `end` symbol is unaffected
  by body mutations to variables used in the bound expression. Loop exit
  assumes the invariants and `not (index < end)`; `break` handling follows
  the existing `while` invariant rules.
- **Implementation:** `prove.rs` generalizes `exec_while_invariants` into
  `exec_loop_invariants` with a `LoopCondition::{While, ForRange}` enum and a
  shared `eval_loop_cond`; no HIR/MIR/LLVM/interpreter/borrow-checker changes
  are involved.
- **Tests (measured 2026-12-25):** prove fixtures `for_invariant_proved`
  (plain `sum_to` proved, loop-variable mutation ignored for iteration, and
  once-captured `end` bound), `for_invariant_failed` (wrong postcondition
  reported failed), and `for_invariant_unknown` (missing invariants and an
  out-of-fragment `/` bound stay unknown); full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 71 compiler unit tests,
  88 UI cases, 16 run cases, 31 oracle cases, 15 trace cases, 27 prove cases).
- **Deferred:** proof-lite modeling of `for ... in list` loops (completed in
  D052), `match`, field/index place updates, `/`/`%`/non-linear arithmetic,
  strings/structs/enums, and user-call effects.

## D052 — Proof-lite `for ... in list` loop invariants and list lengths — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now analyzes `for x in xs:` loops with
  explicit `invariant` clauses when `xs` evaluates to a modeled list and the
  element type is modeled (`Int` or `Bool`). Lists are represented by their
  length only (`Sym::List(Lin)`): `len(list)` on a modeled list, list-literal
  lengths (when literal elements contain no user calls), parameter lists of
  any element type, and list copies preserve the length symbol. List elements
  and indexing remain out of fragment (`unknown`).
- **Semantics:** the iterable is evaluated once to a length symbol; missing
  invariants or an out-of-fragment iterable/length leave the state `unknown`.
  The loop variable is bound to an arbitrary fresh `Int`/`Bool` element each
  iteration (entry, body start, and preservation); a hidden fresh index is
  modeled with condition `index < len` but cannot be named by source
  invariants. Entry and preservation obligations follow the D051 loop rules;
  exit assumes invariants and `not (index < len)`. Body-modified locals are
  havoced as usual, and body mutations to the loop variable do not affect the
  hidden index.
- **Implementation:** `prove.rs` adds `Sym::List(Lin)`, `Callee::Len`
  evaluation on modeled lists, pure list-literal length evaluation, symbolic
  parameter list lengths (reserved `0x3000_0000 + LocalId` ids), and a
  `LoopCondition::ForList` variant; no HIR/MIR/LLVM/interpreter/borrow-checker
  changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `for_list_proved`
  (Int/Bool element loops with invariants, list-literal length and `len(xs)`
  proofs), `for_list_failed` (wrong postcondition reported failed), and
  `for_list_unknown` (missing invariants and a user-call iterable stay
  unknown); full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 71 compiler unit tests, 88 UI cases, 16 run cases, 31 oracle
  cases, 15 trace cases, 30 prove cases).
- **Deferred:** proof-lite modeling of list element values/indexing, `match`,
  field/index place updates, `/`/`%`/non-linear arithmetic,
  strings/structs/enums, and user-call effects.

## D054 — Proof-lite `match` modeling — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now models `match` on `Option[T]`,
  `Result[T, E]`, and user enums when the scrutinee evaluates to a modeled
  enum value. Enum-like symbols carry either a known variant index with
  optionally modeled payload fields (from `EnumLit`: `Some`/`None`, `Ok`/
  `Err`, and enum constructors) or an unknown variant with a fresh symbolic
  discriminant. Function parameters of enum/`Option`/`Result` type start as
  unknown-variant symbols. An out-of-fragment scrutinee (for example a call
  result, field access, or `.clone()`) leaves the state `unknown`.
- **Semantics:** a known-variant scrutinee executes only the matching arm and
  binds modeled payload fields to their symbols; a binding whose field type
  is out of fragment (such as `Str`) is unmodeled. An unknown-variant
  scrutinee splits into one path per arm with the discriminant equality
  condition `disc == variant` and arbitrary fresh modeled payload bindings
  per arm (a conservative over-approximation; repeated matches may use
  independent binding symbols). Arm `return`/`break`/`continue` flows
  propagate normally, and `match` statements remain included in loop
  modification collection. Unmodeled payload bindings used by an arm make
  that path `unknown`.
- **Implementation:** `prove.rs` adds `Sym::Enum(EnumVal)`, enum-literal
  evaluation, unknown-variant enum parameter symbols (reserved discriminant
  ids `0x2000_0000 + LocalId`), `fresh_for_ty`/`bind_match_arm`/`exec_match`
  and a `disc_eq` path-condition helper; no HIR/MIR/LLVM/interpreter/
  borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `match_proved` (Option/
  Result/user-enum unknown variants, payload arithmetic, local mutation
  through arms, known-variant literal extraction, Bool payload logic, known
  `Ok` with an unmodeled `Str` `Err` field), `match_failed` (wrong variant
  result and negative payload counterexamples), and `match_unknown` (call-
  result scrutinee and unmodeled `Str` binding used by an arm); full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`:
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16
  trace cases, 34 prove cases).
- **Deferred:** matching on fields/calls/`.clone()`, enum equality and
  discriminant inspection, payload preservation across repeated matches,
  affine-enum move effects, and nested enum payloads beyond fresh modeled
  bindings.

## D055 — Proof-lite struct and field-place modeling — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now models struct values as field-symbol
  records (`Sym::Struct`). `StructLit` evaluates modeled fields; `Field`
  reads return the modeled field symbol (nested field chains included).
  Struct-typed parameters start with arbitrary fresh symbols for modeled
  field types (including recursive fresh fields for nested structs). Field
  chains rooted at a local/reference parameter support `AssignPlace`
  (`p.x = v`, `b.inner.x = v`) and built-in `CompoundAssign` (`p.x += v`,
  supporting `Int`/`Bool` binary rules) by updating the stored struct symbol;
  `Field` reads also feed `match` scrutinees and list lengths. Out-of-fragment
  fields (such as `Str`) are unmodeled (`None`), so using them stays `unknown`.
- **Semantics:** RHS values are evaluated against the current environment
  before writing the new field value; a missing/unmodeled root or intermediate
  field removes the root local from the environment and makes the state
  `unknown`. List-element chains (`xs[i].x = v`), swap/parallel field targets,
  whole-local swap/parallel behavior, and index expressions remain out of
  fragment (`unknown`), as do string fields and user-call results. Struct
  copies and whole-local assignments copy the modeled symbol, and loop havoc
  refreshes modeled fields.
- **Implementation:** `prove.rs` adds `StructVal`, `Sym::Struct`,
  struct-literal/field expression evaluation, field-chain read/write helpers,
  `ExecCtx::defs` (`TypeDefs`) for struct field layouts, and a
  `fresh_for_ty` recursive struct constructor; `analyze_function` now takes
  `TypeDefs`. No HIR/MIR/LLVM/interpreter/borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `struct_proved` (field
  assignment, struct copy, parameter field update, nested field compound
  assignment, field-read `match` scrutinee, list-length field), `struct_failed`
  (field-write and parameter-field counterexamples), and `struct_unknown`
  (user-call struct result, list-element field update, unmodeled `Str` field);
  the older `place_unknown`/`compound_unknown` fixtures were retargeted to
  list-element field chains to keep covering out-of-fragment places; full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`:
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 37 prove cases).
- **Deferred:** list-element and indexed place updates, field targets for
  swap/parallel assignment, struct equality/match patterns, string/nested
  aggregate fields beyond field symbols, and user-call effects.

## D056 — Proof-lite field targets for swap and parallel assignment — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite swap (`a, b = b, a`) and multi-target
  parallel assignment now accept local-rooted field chains on modeled structs
  (`p.x, p.y = p.y, p.x`, nested `b.inner.x`, mixed local/field targets), in
  addition to whole locals. List-element/indexed place chains remain out of
  fragment (`unknown`). Unmodeled fields, missing roots, and out-of-fragment
  RHS values remove all target roots and make the state `unknown`.
- **Semantics:** swap reads both place values before writing, so same-root
  field exchanges and mixed local/field exchanges use the pre-statement
  values. Parallel assignment evaluates every RHS against the pre-statement
  environment and then stores targets left-to-right, matching D043/D049 field
  semantics; parameter `mut ref` field updates are visible to `ensures`.
- **Implementation:** `prove.rs` replaces the whole-local-only `Stmt::Swap`
  and `Stmt::ParallelAssign` branches with `field_chain`/`read_field_path`/
  `write_field_path` handling; no HIR/MIR/LLVM/interpreter/borrow-checker
  changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `swap_field_proved` (local,
  nested, mixed local/field, and parameter-field swaps), `parallel_field_proved`
  (pre-statement RHS evaluation, field swap, nested, and local/field targets),
  and `field_ops_failed` (swap/parallel counterexamples); the older
  `swap_unknown`/`parallel_unknown` fixtures were retargeted to list-element
  field chains to keep covering out-of-fragment places; full workspace suite
  and `cargo fmt --all -- --check` pass (host `clang-19`: 72 compiler unit
  tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 40 prove
  cases).
- **Deferred:** list-element/indexed swap and parallel targets, overlapping
  place aliasing beyond same-root field exchanges, strings, and user-call
  effects.

## D057 — Proof-lite list element values for constant-index reads — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite list symbols now carry an optional element
  vector in addition to their length. Pure list literals (every element free
  of user calls) retain modeled element symbols per position; `xs[i]` reads
  the element when `xs` is such a literal and `i` evaluates to a constant
  in-bounds `Int` (including local variables assigned constants). List
  parameters, copied lists with unknown contents, symbolic indices,
  out-of-bounds constants, unmodeled element values, and literals containing
  user calls remain out of fragment (`unknown`).
- **Semantics:** list length behavior is unchanged (`len`, loops, parameter
  lengths). Indexed reads use the pre-statement element symbol; list-element
  place writes/mutations (`xs[i] = v`, compound/swap/parallel) still remove
  the root and make the state `unknown`. Loop iteration element values
  remain arbitrary fresh symbols (D052), not literal elements.
- **Implementation:** `prove.rs` replaces `Sym::List(Lin)` with
  `Sym::List(ListVal { len, items })`, models pure literal elements, and adds
  an `ExprKind::Index` constant-index read path; no HIR/MIR/LLVM/interpreter/
  borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `list_element_proved`
  (literal reads, arithmetic on elements, local constant index, Bool element,
  copied list), `list_element_failed` (wrong element/index counterexamples),
  and `list_element_unknown` (parameter list, symbolic index, out-of-bounds
  constant, user-call literal, list-element mutation); full workspace suite
  and `cargo fmt --all -- --check` pass (host `clang-19`: 72 compiler unit
  tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 43 prove
  cases).
- **Deferred:** symbolic/parameter list element values, runtime bounds
  reasoning, list-element place writes/compound/swap/parallel targets,
  strings, and user-call effects.

## D058 — Proof-lite list-element places for constant-index updates — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite place chains now consist of field and
  constant-index list steps (`PlaceStep::{Field, Index}`), resolving an index
  expression only when it evaluates to a non-negative constant in-bounds
  `Int`. `AssignPlace`, built-in `CompoundAssign`, `Swap`, and
  `ParallelAssign` update modeled list elements when the root list is
  literal-backed (`items: Some`), including nested chains such as
  `xs[1].x = 9` and `bag.items[1] = 7`, and local constant indices. Parameter
  lists (unknown items), symbolic/out-of-bounds indices, unmodeled elements,
  and user-call values remove the root and make the state `unknown`.
- **Semantics:** assignment/compound evaluation keeps RHS-before-index order
  in fragment (pure index expressions have no side effects); swap reads both
  places before writing; parallel assignment evaluates all RHSs against the
  pre-statement environment, then target indices left-to-right, then stores
  left-to-right (D043/D049/D056). List lengths are preserved by element
  updates; mutation does not affect D052 loop arbitrary-element modeling.
- **Implementation:** `prove.rs` adds `PlaceStep`, `place_chain(expr, env)`,
  `read_place_path`/`write_place_path` replacing the field-only helpers, and
  updates the four place statements; no HIR/MIR/LLVM/interpreter/borrow-checker
  changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `list_place_proved` (element
  assignment, compound assignment, swap, parallel RHS pre-statement
  evaluation, list-element field updates, struct-field list updates, local
  constant index), `list_place_failed` (assignment and swap counterexamples),
  and `list_place_unknown` (parameter list, symbolic index, out-of-bounds
  constant); the `list_element_unknown/mutate_elem` fixture was retargeted to
  a symbolic index; full workspace suite and `cargo fmt --all -- --check` pass
  (host `clang-19`: 72 compiler unit tests, 92 UI cases, 17 run cases, 32
  oracle cases, 16 trace cases, 46 prove cases).
- **Deferred:** parameter/symbolic list element contents, runtime bounds
  reasoning, overlapping place aliasing, strings, and user-call effects.

## D059 — Proof-lite `.clone()` evaluation — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now evaluates `.clone()` on any modeled
  value as the same symbolic value (`Int`/`Bool`, list length and literal
  elements, struct fields, enum variant/payload). This enables clone-backed
  field/list reads, list-length proofs, and `match` scrutinees such as
  `o.clone()` for modeled values. Cloning an out-of-fragment value or reading
  an unmodeled clone element stays `unknown`.
- **Semantics:** cloning is a symbolic value copy, matching deep-copy
  semantics for modeled aggregates: mutating a cloned list element or struct
  field updates only the clone's stored symbol and leaves the original
  unchanged; cloning a list parameter preserves its length symbol while
  keeping its element contents unknown.
- **Implementation:** `prove.rs` replaces the `ExprKind::Clone` `None` arm
  with recursive `eval_expr` (one line); no HIR/MIR/LLVM/interpreter/
  borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `clone_proved` (independent
  list clone mutation, enum clone-backed `match`, struct clone isolation,
  `Int` clone, parameter clone, cloned list length, clone of an unknown-
  variant enum), `clone_failed` (list/`Int` clone counterexamples), and
  `clone_unknown` (user-call list clone, parameter list element clone); full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`: 72
  compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 49 prove cases).
- **Deferred:** strings, parameter/symbolic list element contents, user-call
  effects, and clone aliasing outside the modeled value semantics.

## D060 — Proof-lite string lengths and concatenation — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now models string values by their byte
  length (`Sym::Str(Lin)`). String literals use their UTF-8 byte length,
  string parameters use reserved fresh length symbols (`0x2800_0000 +
  LocalId`), struct `Str` fields receive fresh lengths, `len(s)` returns the
  length, and `s + t` adds lengths linearly (also covering whole-local and
  field `Str +=`). String equality/inequality (`==`/`!=`) remains out of
  fragment (`unknown`).
- **Semantics:** length symbols are treated as mathematical integers like
  list lengths (D052), so proving non-negativity requires
  `requires len(s) >= 0` as with parameters; concatenation length is the sum
  of operand lengths. String fields now support assignment/compound updates
  through the modeled length value; contents are never inspected.
- **Implementation:** `prove.rs` adds `Sym::Str(Lin)`, a reserved
  `STR_LEN_BASE`, string-literal/`len`/`+` handling, fresh string symbols for
  parameters/fields/havoc; no HIR/MIR/LLVM/interpreter/borrow-checker changes
  are involved.
- **Tests (measured 2026-12-25):** prove fixtures `str_len_proved` (literal,
  concat, parameter, copy, appended, `+=`, struct field, field `+=`, parameter
  struct field), `str_len_failed` (wrong literal/concatenation lengths), and
  `str_len_unknown` (string/field equality); `struct_unknown/name_len` was
  retargeted to `name_eq` string equality to retain unmodeled-str coverage,
  and `match_unknown/err_payload` now uses `msg == ""` instead of `len(msg)`;
  full workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`:
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 52 prove cases).
- **Deferred:** string contents/equality/indexing, non-negativity axioms for
  lengths without `requires`, parameter/symbolic list elements, and user-call
  effects.

## D061 — Proof-lite parameter-list element reads — 2026-12-25 — accepted, measured

- **Surface/fragment:** constant-index reads of parameter-backed lists
  (`xs[0]`) now yield arbitrary deterministic element symbols for modeled
  scalar element types (`Int`, `Bool`, `Str` length). Repeated reads of the
  same parameter and index share a symbol, while different indices/parameters
  remain distinct. Pure list literals keep their D057 element symbols.
  `List[Option[_]]`/nested-list elements, symbolic indices, writes to
  parameter lists, and out-of-range deterministic ids stay `unknown`.
- **Semantics:** the element symbol id is
  `0x6000_0000 + param * 4096 + index` for `ListId` parameters (`param <
  1024`, constant `index < 4096`); non-trapping semantics allows reads to
  model arbitrary element values without a length-bound obligation. Element
  type kinds follow the typed `List[T]` element type; mutating a parameter
  list element still requires literal-backed contents (`items: Some`) and is
  therefore `unknown`.
- **Implementation:** `prove.rs` adds `ListVal::elem_ty`, deterministic
  `list_param_elem_var`, and extends the `ExprKind::Index` read path; no
  HIR/MIR/LLVM/interpreter/borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `list_param_elem_proved`
  (same-element reflexivity, cancellation, Bool law, distinct indices, `Str`
  element length, literal reads unchanged), `list_param_elem_failed`
  (arbitrary element and distinct-index counterexamples), and
  `list_param_elem_unknown` (`Option` element match, nested lists, symbolic
  index); the `clone_unknown/clone_param_elem` fixture was retargeted to
  `List[Str]` element equality to keep out-of-fragment coverage; full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`: 72
  compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 55 prove cases).
- **Deferred:** symbolic-index list elements, nested/aggregate element types,
  parameter-list element mutation, bounds reasoning, non-negativity axioms,
  and user-call effects.

## D062 — Proof-lite string literal contents and equality — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite string symbols now carry optional literal
  contents alongside byte length. String equality/inequality (`==`/`!=`) is
  modeled when both operands have literal-backed contents: literals,
  concatenations of literals, struct/list fields assigned literals, compound
  `+=` on literals, and clones of literal-backed strings. Equality involving
  unknown-content strings (parameters, fresh fields/elements, strings
  concatenated with unknown operands, or literals longer than the
  concatenation content cap) remains `unknown`.
- **Semantics:** literal contents are retained for concatenation only up to
  256 bytes; longer concatenated results keep exact lengths but drop content
  (`unknown` for equality). String length/concat behavior from D060 is
  unchanged; string equality never falls back to length comparison.
- **Implementation:** `prove.rs` replaces `Sym::Str(Lin)` with
  `Sym::Str(StrVal { len, content })`, adds `str_concat` and literal content
  handling in Eq/Ne, and threads `content: None` through parameters, fresh
  symbols, and parameter-list element reads; no HIR/MIR/LLVM/interpreter/
  borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `str_eq_proved` (literal
  equality/inequality, literal concatenation, struct field literal and `+=`,
  whole-local `+=`, cloned literal), `str_eq_failed` (false equality and
  inequality counterexamples), and `str_eq_unknown` (parameter equality, self
  equality with unknown content, parameter concatenation, parameter field
  equality); full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 58 prove cases).
- **Deferred:** equality for unknown-content strings, string indexing, length
  non-negativity axioms without `requires`, symbolic-index/nested list
  elements, and user-call effects.

## D063 — Proof-lite parameter-list element writes — 2026-12-25 — accepted, measured

- **Surface/fragment:** constant-index writes to parameter-backed lists
  (`xs[0] = v`, compound `xs[0] += v`, swap/parallel element targets) now
  update per-list overrides for modeled scalar element types (`Int`, `Bool`,
  `Str`) within the D061 deterministic id range. Reads of that index return
  the override; other indices keep their D061 deterministic default symbols.
  Symbolic indices, aggregate/nested element types (`Option`, `List`, structs),
  and indices outside the deterministic range (`>= 4096`) remain `unknown`.
- **Semantics:** overrides live in the list symbol (`ListVal::writes`) and are
  copied by `.clone()`, so cloning a parameter list after a write isolates
  later writes; swap reads both places before writing and parallel assignment
  still evaluates RHS values against the pre-statement environment. List
  length is unchanged by element writes; bounds are not proved (non-trapping
  execution semantics as in D061).
- **Implementation:** `prove.rs` adds `ListVal::writes`,
  `list_param_elem_value`, override-aware `eval_expr` index reads and
  `read_place_path`/`write_place_path` index handling; no HIR/MIR/LLVM/
  interpreter/borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `list_param_mutate_proved`
  (assign, nested compound relation, swap, parallel, `Str` literal content,
  `Bool`, clone isolation after write), `list_param_mutate_failed` (assign and
  compound counterexamples), and `list_param_mutate_unknown` (symbolic index,
  `Option`/nested element types, index `>= 4096`); the
  `list_place_unknown/param_assign` fixture was retargeted to
  `List[Option[Int]]` to retain an out-of-fragment case; full workspace suite
  and `cargo fmt --all -- --check` pass (host `clang-19`: 72 compiler unit
  tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 61 prove
  cases).
- **Deferred:** symbolic-index and aggregate/nested list elements, bounds
  reasoning, length non-negativity axioms, and user-call effects.

## D064 — Proof-lite enum/`Option`/`Result` element reads and writes for parameter lists — 2026-12-25 — accepted, measured

- **Surface/fragment:** constant-index parameter-list elements whose type is
  `Option[_]`, `Result[_, _]`, or a user enum now yield unknown-variant enum
  symbols with the deterministic D061 discriminant id, so `match` on
  parameter-list elements and repeated variant tests are modeled for all
  discriminants. Assigning a known enum/Option/Result literal to a parameter
  list element stores an override, so later `match` sees the known variant and
  modeled payloads. This extends both D061 reads and D063 writes to enum-like
  element types (`List[Option]`, `List[Result]`, `List[Enum]`).
- **Semantics:** default reads remain arbitrary but have a stable variant
  discriminant per `(parameter, index)`; unknown-variant match arms still bind
  fresh modeled payloads and split paths with `disc == variant`, matching D054.
  Writes use the same override semantics as D063, so `Some(5)`/`Ok(7)`/enum
  constructors flow through `match` payload bindings. Struct and nested-list
  element types remain unsupported (`unknown`).
- **Implementation:** `prove.rs` extends `list_param_elem_value` to return a
  deterministic-discriminant `Sym::Enum` for `Option`/`Result`/`Enum`; no
  HIR/MIR/LLVM/interpreter/borrow-checker changes are involved.
- **Tests (measured 2026-12-25):** prove fixtures `list_param_enum_proved`
  (Option classification, same-variant consistency across nested matches,
  `Some(5)` write, Result element arithmetic, user enum element, enum/Result
  writes), `list_param_enum_failed` (wrong Option/Result counters), and
  `list_param_enum_unknown` (struct element, nested list, symbolic index);
  `list_param_elem_unknown/option_elem`,
  `list_param_mutate_unknown/option_assign`, and
  `list_place_unknown/param_assign` were retargeted to struct element types
  to retain out-of-fragment coverage; full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 72 compiler unit tests,
  92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 64 prove cases).
- **Deferred:** struct/nested-list element types, symbolic-index elements,
  bounds reasoning, length non-negativity axioms, and user-call effects.

## D065 — Proof-lite struct parameter-list element reads and writes — 2026-12-25 — accepted, measured

- **Surface/fragment:** constant-index parameter-list elements whose type is
  a struct with directly supported fields (`Int`, `Bool`, `Str`, `List`,
  `Option`, `Result`, enum) now read as deterministic field-symbol structs and
  support whole-element writes, field-chain reads/writes, nested field chains,
  compound assignment, swap, and parallel assignment. Field symbols encode
  `(element id, field index)` in reserved ids (`0x8000_0000 + field * 0x0040_0000
  + offset`, field `< 512`). Nested struct fields, nested-list elements
  (`List[List[T]]`), symbolic indices, and indices outside the D061 range
  remain `unknown`.
- **Semantics:** deterministic field symbols give consistent repeated reads
  (`xs[0].x == xs[0].x`) and distinct fields/elements; writes materialize or
  update the element override, and field-chain writes update only that field
  while preserving other fields. Struct-element string fields use the D060/D062
  `Str` model, and list fields expose `len` via their modeled list length;
  nested list element reads/writes remain out of fragment.
- **Implementation:** `prove.rs` adds `ListVal::elem_struct_fields`,
  `field_symbol_from_ty`, `struct_field_elem_var`, `struct_elem_fields`, and
  struct support in `list_param_elem_value` plus nested-field override
  reads/writes in `read_place_path`/`write_place_path`; top-level nested-list
  elements stay excluded; no HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** prove fixtures `list_param_struct_proved`
  (field reads, cancellation, field/compound/swap/whole writes, `Str` field
  literal equality, list-field length), `list_param_struct_failed` (field and
  whole-element counterexamples), and `list_param_struct_unknown` (nested
  struct field, symbolic and large indices); `list_param_elem_unknown`,
  `list_param_mutate_unknown`, `list_place_unknown`, and
  `list_param_enum_unknown` struct-element cases were retargeted to nested
  struct fields for out-of-fragment coverage; full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 72 compiler unit tests,
  92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 67 prove cases).
- **Deferred:** nested struct/list element types, symbolic-index elements,
  bounds reasoning, length non-negativity axioms, and user-call effects.

## D066 — Proof-lite division and modulo by constant `±1` — 2026-12-25 — accepted, measured

- **Surface/fragment:** `Int` division (`/`) and modulo (`%`) are modeled
  only when the divisor is a constant `1` or `-1`. Division by `1` is the
  identity, division by `-1` is linear negation, and modulo by `±1` is the
  constant `0`; all other divisors (any other constant, zero, or a variable)
  remain out of fragment and yield `unknown`. General division/modulo is
  never modeled as linear arithmetic.
- **Semantics:** the modeled results match the compiler/runtime truncating
  division semantics for these divisors (`x / 1 == x`, `x / -1 == -x`,
  `x % ±1 == 0`), including the linear combination through negation allowing
  cancellation such as `x / -1 + x == 0`. The result reuses the existing
  linear `Lin` representation, so no new solver machinery or trap reasoning is
  added; division-by-zero and non-unit divisors stay `unknown`.
- **Implementation:** `prove.rs` `eval_binary` handles `BinOp::Div` for a
  constant `1`/`-1` divisor and `BinOp::Mod` for constant `±1` using
  `Lin::constant_value`/`Lin::neg`; the module header fragment summary is
  updated. No HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** prove fixtures `divmod_proved` (identity,
  negation, zero modulo, cancellation, literal), `divmod_failed` (wrong
  division and modulo verdicts), and `divmod_unknown` (other constant
  divisors, variable divisor, zero divisor); full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 72 compiler unit tests,
  92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 70 prove cases).
- **Deferred:** other `/`/`%` divisors, bounds reasoning, length
  non-negativity axioms, symbolic-index and nested struct/list elements, and
  user-call effects.

## D067 — Proof-lite non-negative list/string length axioms — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite assumes `0 <= len` for every modeled list or
  string length symbol introduced for top-level list/string parameters, for
  fresh/havoc list and string values (including match payloads and loop
  iteration values), and for list/string fields of freshly modeled struct
  values (including struct parameters and nested struct fields). The axiom is
  added to the function-wide assumptions so it is available to `ensures`,
  `assert`, and loop-invariant checks.
- **Semantics:** list lengths and string byte lengths are always non-negative
  at runtime, so `len(xs) >= 0`, `len(s) >= 0`, `len(s + t) >= len(s)`, and
  `len(xs) + 1 > 0` become provable, while genuinely false clauses such as
  `len(xs) > 0` or `len(s) < 0` are reported `failed` with a zero-length
  counterexample. Non-negativity does not imply positivity or any upper bound.
  Deterministic list-element/field length symbols (D061/D064/D065) do not carry
  this axiom and remain unconstrained.
- **Implementation:** `prove.rs` adds `ExecCtx::note_length` and
  `fresh_length_var`, uses them for parameter, fresh/havoc, and fresh struct
  field list/string lengths, and ANDs collected length axioms with `requires`
  assumptions before execution. No HIR/MIR/LLVM/interpreter/borrow-checker
  changes.
- **Tests (measured 2026-12-25):** prove fixtures `len_nonneg_proved`
  (parameter list/string, arithmetic consequence, concatenation, struct-field
  list/string, cloned list), `len_nonneg_failed` (positivity, negative string,
  negative field), and `len_nonneg_unknown` (non-`±1` modulo, symbolic list
  index); full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 73 prove cases).
- **Deferred:** deterministic parameter-list element/field length axioms,
  bounds reasoning, other `/`/`%` divisors, symbolic-index and nested
  struct/list elements, and user-call effects.

## D068 — Proof-lite tagged length variables with universal non-negativity — 2026-12-25 — accepted, measured

- **Surface/fragment:** all modeled list/string length symbols, including
  deterministic parameter-list element lengths (`List[Str]`) and
  parameter-list struct field lengths (`Str`/`List` fields, D061/D064/D065),
  now carry non-negativity (`0 <= len`) inside the solver itself. This lifts
  the D067 caveat that deterministic element/field length symbols were
  unconstrained.
- **Semantics:** modeled length variables use a tagged 64-bit variable id
  namespace (`LENGTH_VAR_TAG`); the solver adds `-x <= 0` for every tagged
  variable in a query. Identity tagging means concatenation and arithmetic on
  lengths keep the axiom, so `len(xs[0] + xs[1]) >= len(xs[0])`,
  `len(xs[0]) >= 0`, and `len(xs[0].items) + 1 > 0` prove, while false clauses
  such as `len(xs[0]) > 0` fail with a zero-length counterexample. Symbolic
  indices remain out of fragment and yield `unknown`. The change is limited
  to proof-lite reasoning and does not affect runtime semantics.
- **Implementation:** `prove.rs` changes `Lin` coefficient keys to 64-bit
  `LinVar` ids with a `LENGTH_VAR_TAG` bit and `Lin::length_var` constructor,
  tags parameter/fresh/field lengths, extracts the raw id in
  `list_param_elem_var`, adds the tagged-variable lower bound in
  `linear_constraints`, and removes the D067 assumption-threading helpers.
  No HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** prove fixtures `elem_len_proved` (`List[Str]`
  element length, concatenation monotonicity, struct field list/string
  lengths, arithmetic consequence), `elem_len_failed` (positive element length,
  negative field length), and `elem_len_unknown` (symbolic index element
  length, non-`±1` modulo); D067 fixtures remain unchanged and green; full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`:
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases,
  16 trace cases, 76 prove cases).
- **Deferred:** bounds reasoning, other `/`/`%` divisors, symbolic-index and
  nested struct/list elements, and user-call effects.

## D069 — Proof-lite nested struct fields for parameter-list elements — 2026-12-25 — accepted, measured

- **Surface/fragment:** parameter-list elements whose struct type contains
  nested struct fields are now modeled recursively up to three field steps
  (for example `xs[0].mid.inner.v`), using deterministic 64-bit field-path
  symbol ids (`FIELD_VAR_TAG`) derived from the element var and field indices.
  Symbolic indices, indices outside the D061 range, nested list elements, and
  field paths deeper than three steps remain `unknown`.
- **Semantics:** nested field reads are deterministic and consistent across
  repeated reads; whole-element writes, field-chain assignment/compound/
  swap/parallel writes update only the addressed nested field while preserving
  siblings; nested `Str` fields use the D060/D062 model and nested `List`
  fields expose non-negative lengths via D068. Field paths are encoded
  injectively up to the depth cap (`FIELD_PATH_MAX = 3`, field index
  `< 512`); deeper paths are rejected as out of fragment rather than aliased.
  The change is limited to proof-lite reasoning.
- **Implementation:** `prove.rs` widens `BF::Var`/`Nnn::BoolLit`/`Cube.bools`
  and `Lin::var`/`Lin::length_var` to the existing 64-bit `LinVar` space,
  moves `LENGTH_VAR_TAG` to bit 63 and adds `FIELD_VAR_TAG` at bit 62, replaces
  the flat `elem_struct_fields: Option<Vec<Ty>>` with a recursive
  `FieldShape`, adds `field_shape`/`struct_elem_shape`/`field_path_var`/
  `shape_elem_value`, and drops the old `struct_field_elem_var` encoding. No
  HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** prove fixtures `nested_struct_proved`
  (nested read/consistency, write/compound, swap/parallel, `Str` field
  equality, list-field length), `nested_struct_failed` (nested counterexamples
  for read and write), and `nested_struct_unknown` (symbolic nested field and
  field-list element read); `list_param_elem_unknown`,
  `list_param_enum_unknown`, `list_param_struct_unknown`,
  `list_param_mutate_unknown`, and `list_place_unknown` were retargeted to
  too-deep struct paths and nested lists for out-of-fragment coverage; full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`:
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases,
  16 trace cases, 79 prove cases).
- **Deferred:** bounds reasoning, other `/`/`%` divisors, symbolic-index
  elements, nested list elements, field paths deeper than three steps, and
  user-call effects.

## D070 — Proof-lite constant-index elements of struct-element list fields — 2026-12-25 — accepted, measured

- **Surface/fragment:** parameter-list struct elements with a `List` field
  (for example `xs[0].nums[1]` where `xs: List[Bag]` and `nums: List[Int]`)
  now model constant-index element reads, whole/field-list writes, compound
  assignment, swap, parallel assignment, literal field overwrites, and `Str`
  element literal equality/length. The inner element symbol uses a
  deterministic element tag (`ELEM_VAR_TAG`) derived from a compact field-path
  payload and the constant index; field-path payloads now encode the element
  offset in a bounded 49-bit namespace so the derived element ids are
  injective. Field lists whose element type is a struct, symbolic indices,
  nested list elements (`List[List[T]]`), and out-of-range indices stay
  `unknown`.
- **Semantics:** repeated reads of the same field-list element agree, distinct
  indices receive distinct deterministic symbols, and updating one index or
  field preserves sibling fields/elements; whole-field literal assigns replace
  the modeled list. Non-negativity of `Str` element lengths follows from D068.
- **Implementation:** `prove.rs` adds `ELEM_VAR_TAG`/`FIELD_PAYLOAD_MAX`,
  widens `list_param_elem_var`/`list_param_elem_value`/`shape_elem_value` to
  `LinVar`, compacts `field_path_var` to offset-based payloads, and derives
  field-list element ids from field-tagged list lengths in
  `list_param_elem_var`. No HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** prove fixtures `field_list_proved`
  (consistency, cancellation, compound write, swap, whole-literal overwrite,
  `Str` write/equality, `Str` length), `field_list_failed` (wrong read/write
  counterexamples), and `field_list_unknown` (symbolic index and field list
  of struct elements); `nested_struct_unknown` was retargeted to a symbolic
  field-list index; full workspace suite and `cargo fmt --all -- --check` pass
  (host `clang-19`: 72 compiler unit tests, 92 UI cases, 17 run cases,
  32 oracle cases, 16 trace cases, 82 prove cases).
- **Deferred:** field lists of struct elements, nested list elements,
  bounds reasoning, other `/`/`%` divisors, symbolic-index elements, field
  paths deeper than three steps, and user-call effects.
- **Correction (D071):** the offset-only compact field payload introduced
  here allowed leading-zero field paths to collide (e.g. path `[1]` vs
  `[0, 1]`); D071 replaces it with a depth-prefixed payload.

## D071 — Fix proof-lite field-path payload collisions — 2026-12-25 — accepted, measured

- **Bug:** D070's compact field-path payload was `offset * 512^d + fields`,
  omitting a path-depth marker. Different paths with leading zero field
  indices could encode identically (for example `xs[0].a` at path `[1]` and
  `xs[0].z.y` at path `[0, 1]` both encoded `1`), which could unsoundly prove
  equality between distinct fields.
- **Fix:** `field_path_var` now encodes a depth-prefixed payload
  `[depth:2][fields:24][offset:22]` using 8-bit field codes and caps the field
  index at 256 per path component. Payloads stay below `FIELD_PAYLOAD_MAX`
  (48 bits), so field-list element ids still fit below `ELEM_VAR_TAG` after
  the 12-bit index shift. Paths or field indices outside the caps remain
  `unknown`.
- **Tests (measured 2026-12-25):** `nested_struct_failed` gains
  `distinct_paths` (`xs[0].a == xs[0].z.y` is `failed`, not proved); all other
  prove fixtures remain green; full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 72 compiler unit tests,
  92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 82 prove cases).
- **Deferred:** field lists of struct elements, nested list elements, bounds
  reasoning, other `/`/`%` divisors, symbolic-index elements, field paths
  deeper than three steps or with field indices `>= 256`, and user-call
  effects.

## D072 — Proof-lite nested-list elements for parameter lists — 2026-12-25 — accepted, measured

- **Surface/fragment:** `List[List[T]]` parameter lists now model
  constant-index inner elements (`xs[0][1]`) and inner lengths
  (`len(xs[0])`) when `T` is a modeled scalar/`Str`/`Option`/`Result`/enum
  type. Inner element ids use `ELEM_VAR_TAG` plus the `NESTED_ELEM_MARKER`
  bit reserved by D071, encoding `(outer element offset, inner index)`
  injectively. Whole-inner-list writes (`xs[0] = [5, 6]`), compound, swap,
  parallel, string literal writes/equality, and string lengths are modeled.
  Depth-3 lists (`List[List[List[T]]]`), nested lists of struct elements,
  field lists of struct elements, symbolic indices, and out-of-range indices
  remain `unknown`.
- **Semantics:** repeated inner-element reads agree, distinct inner/outer
  indices receive distinct deterministic symbols, inner list lengths are
  non-negative via D068, and inner-list overrides store the updated nested
  list so later reads observe writes. The change is limited to proof-lite.
- **Implementation:** `prove.rs` adds `NESTED_ELEM_MARKER`, builds an inner
  `ListVal` for `Ty::List` elements in `list_param_elem_value`, and decodes
  outer-element-var list lengths into nested element ids in
  `list_param_elem_var`. No HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** prove fixtures `nested_list_proved`
  (inner length, read consistency, write/compound, swap, whole-inner literal,
  string write/equality/length), `nested_list_failed` (wrong read/write,
  distinct inner/outer index counterexamples), and `nested_list_unknown`
  (symbolic inner index, depth-3 list, nested list of structs);
  `list_param_elem_unknown`, `list_param_enum_unknown`,
  `list_param_mutate_unknown`, and `list_place_unknown` were retargeted to
  depth-3 nested lists; full workspace suite and `cargo fmt --all -- --check`
  pass (host `clang-19`: 72 compiler unit tests, 92 UI cases, 17 run cases,
  32 oracle cases, 16 trace cases, 85 prove cases).
- **Deferred:** depth-3 nested lists, nested lists of struct elements, field
  lists of struct elements, bounds reasoning, other `/`/`%` divisors,
  symbolic-index elements, deeper/over-256 field paths, and user-call effects.
- **Extended (D073):** nested-list ids now carry a depth-prefixed path for up
  to three inner index steps (four nested list levels); five-level lists stay
  `unknown`.

## D073 — Proof-lite nested-list depth paths — 2026-12-25 — accepted, measured

- **Surface/fragment:** nested-list element ids now use an explicit
  depth-prefixed layout `ELEM_VAR_TAG | NESTED_ELEM_MARKER | [depth:2]
  [offset:22][inner-index slots: 3 x 12]`, supporting up to three inner index
  steps (four nested list levels, e.g. `xs[0][1][2][3]`) for modeled inner
  element types. Reads, writes, compound assignment, swap/parallel targets,
  and inner lengths are modeled through that depth. Five-level nested lists,
  nested lists of struct elements, symbolic indices, and out-of-range indices
  remain `unknown`.
- **Semantics:** the depth marker makes element paths injective across nesting
  depths, so distinct sibling indices at any supported depth receive distinct
  deterministic symbols while repeated reads agree; inner list lengths remain
  non-negative (D068). The change is limited to proof-lite.
- **Implementation:** `prove.rs` adds `nested_elem_id`/`decode_nested_elem`
  with `NESTED_MAX_DEPTH = 3`, updates `list_param_elem_var` to decode
  untagged outer-element and nested-context lengths and append an index, and
  lets `list_param_elem_value` build inner `ListVal`s for nested contexts
  below the depth cap. No HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** `nested_list_proved` gains depth-3
  write/read and depth-4 consistency cases; `nested_list_failed` gains
  `distinct_depth3`; `nested_list_unknown` retargets to depth-5 lengths;
  `list_param_elem_unknown`, `list_param_enum_unknown`,
  `list_param_mutate_unknown`, and `list_place_unknown` were retargeted to
  depth-5 cases; full workspace suite and `cargo fmt --all -- --check` pass
  (host `clang-19`: 72 compiler unit tests, 92 UI cases, 17 run cases,
  32 oracle cases, 16 trace cases, 85 prove cases).
- **Deferred:** five-level nested lists, nested lists of struct elements,
  field lists of struct elements, bounds reasoning, other `/`/`%` divisors,
  symbolic-index elements, deeper/over-256 field paths, and user-call effects.

## D074 — Front-end no-panic corpus test — 2026-12-25 — accepted, measured

- **Scope:** adds `arbitrary_sources_do_not_panic_through_front_end` in
  `crates/compiler/src/lib.rs`, covering the plan's parser/checker no-panic
  rule beyond the existing lexer-only sample. The corpus runs fixed malformed
  inputs (empty, NUL, unterminated string, bad indentation, unicode, missing
  import), byte-truncation/mutation variants of a representative program, and
  200 deterministic pseudo-random token-ish sources through both
  `compile_to_hir` and `compile_to_mir` using a nonexistent base path so
  import resolution stays deterministic.
- **Implementation:** test-only change; no compiler behavior, diagnostics, or
  output changes. No new dependencies or randomness sources.
- **Tests (measured 2026-12-25):** `cargo test -q -p octo-compiler` passes
  73 unit tests; full workspace suite and `cargo fmt --all -- --check` pass
  (host `clang-19`: 73 compiler unit tests, 92 UI cases, 17 run cases,
  32 oracle cases, 16 trace cases, 85 prove cases).
- **Deferred:** fuzzing tool integration/corpus minimization and larger
  deferred language/ABI/CI items remain unchanged.

## D075 — Unified proof-lite path symbols for mixed struct/list paths — 2026-12-25 — accepted, measured

- **Surface/fragment:** deterministic proof-lite symbols for parameter-list
  elements now use one path encoding instead of separate field, field-list,
  and nested-list namespaces. A base parameter-list element (index `< 4096`)
  is identified by an offset, plus up to four path steps where each step is a
  struct field or constant list index with index `< 256`. This models mixed
  paths such as `xs[0].pairs[0].x`, `xs[0].deep[0][0]`, fields of
  `List[List[Struct]]` elements, nested lists of structs, four-step struct
  field chains, and five-level nested-list lengths; reads, writes, compound
  assignment, swap/parallel targets, and lengths use the same deterministic
  symbols. Symbolic indices, paths deeper than four steps (for example a
  five-field chain or a depth-6 nested-list element), per-step indices
  `>= 256`, base indices `>= 4096`, and recursive or over-budget shapes stay
  `unknown`.
- **Encoding:** `PATH_VAR_TAG = 1 << 61` with payload `[offset:22]
  [step-count:3][4 x (kind:1, index:8)]`; kind 0 is `Field` and kind 1 is
  `Index`. Path ids never overlap `LENGTH_VAR_TAG` (`1 << 63`) or ordinary
  parameter/fresh ids. `FieldShape` is recursive (`Leaf`, `List`, `Struct`),
  and `field_shape` bounds both `List` and `Struct` nesting by the four-step
  path budget so recursive struct types through `List` cannot recurse
  without bound (regression case in `path_mixed_unknown/recursive_struct`).
- **Implementation:** `crates/compiler/src/prove.rs` replaces
  `FIELD_VAR_TAG`/`ELEM_VAR_TAG`/`NESTED_ELEM_MARKER` helpers with
  `PathStep`, `path_id`, `decode_path`, `path_append`, `leaf_symbol`,
  `field_shape`, `elem_shape_for_ty`, `shape_value`, and the rewritten
  `list_param_elem_var`/`list_param_elem_value`. No HIR/MIR/LLVM/
  interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** new prove fixtures `path_mixed_proved`
  (field-list-of-struct consistency/write/swap/len, field nested-list writes,
  `List[List[Struct]]` fields, four-step struct chain, base index 300),
  `path_mixed_failed` (wrong reads, sibling and cross-field distinctness,
  nested-list-of-struct and deep-struct failures), and `path_mixed_unknown`
  (step index 300, depth-6 nested list, five-field struct, base index 5000,
  symbolic field-list index, recursive struct); formerly unknown cases that
  are now modeled were moved into the corresponding proved/failed fixtures
  (`field_list_*`, `nested_list_*`, `list_param_elem_*`,
  `list_param_enum_*`, `list_param_mutate_*`, `list_param_struct_*`,
  `list_place_*`) and unknown fixtures were retargeted to the new boundaries.
  Full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 73 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 88 prove cases).
- **Deferred:** bounds reasoning, other `/`/`%` divisors, symbolic-index
  element paths, user-call effects, and the existing language/ABI/CI
  deferred items.

## D076 — Proof-lite constant-index bounds assumptions — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now records bounds assumptions for constant
  list indexing on modeled lists. Whenever a non-trapping execution evaluates
  a constant-index read or write at index `k` on a modeled list, the path
  assumes `k + 1 <= len(list)` (equivalently `k < len(list)`). This proves
  clauses such as `ensures len(xs) >= 1` after `x = xs[0]`, `ensures len(xs)
  >= 3` after `xs[2] += 1`, nested/field-list bounds, and `requires xs[0] > 0`
  implying `len(xs) >= 1`.
- **Semantics/soundness:** the assumption is valid on non-trapping executions
  because reading or writing an out-of-bounds constant index traps; proof-lite
  still excludes trapping executions (`proved` means the clause cannot
  evaluate false on any non-trapping execution). Bounds are collected from
  evaluated expressions only, and `and`/`or` right-operand bounds are wrapped
  conditionally (`not(left) or bound` for `and`, `left or bound` for `or`) so
  a short-circuited operand adds no unsound assumption; `bounds_failed`
  guards this with `False and xs[0] == 1` and `True or xs[0] == 1`.
  Symbolic indices, out-of-range indices (`>= 4096`), literal out-of-bounds
  reads, and unmodeled shapes remain `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` threads a bounds vector
  through `eval_expr`, `place_chain`, `read_place_path`, `write_place_path`,
  and `eval_loop_cond`, applies collected bounds to state paths
  (`apply_bounds`) and clause/invariant/loop checks
  (`with_assumption_bounds`), and covers `Stmt::Expr` `print`/`len` argument
  evaluation. No HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** new prove fixtures `bounds_proved` (reads,
  returns, constant-expression index, writes/compound/swap/parallel, nested
  and field-list bounds, requires bounds, branch bounds, loop bounds,
  short-circuit true case, `assert`, `print` arguments), `bounds_failed`
  (no-read and short-circuit `and`/`or` counterexamples), and `bounds_unknown`
  (symbolic read/write, base index 5000, literal out-of-bounds read); all
  existing prove fixtures remain unchanged. Full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 73 compiler unit tests,
  92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 91 prove cases).
- **Deferred:** symbolic-index element paths, other `/`/`%` divisors,
  user-call effects, and the existing language/ABI/CI deferred items.

## D077 — Proof-lite division/modulo by constant divisors — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite now models `x / c` and `x % c` for any
  non-zero constant `c` (in addition to constant `±1`, D066), including
  `Int` compound `/=`, `%=`. Constant dividers and constants fold exactly
  with truncation-toward-zero semantics (`-7 / 2 == -3`, `-7 % 2 == -1`,
  `7 % -2 == 1`). Non-constant dividends use fresh quotient `q` and
  remainder `r` variables with linear constraints `x = c*q + r`,
  `|r| <= |c|-1`, and remainder sign matching the dividend (zero allowed),
  which uniquely characterizes truncating integer division.
- **Soundness:** constraints are added as path assumptions via the existing
  bounds channel and apply wherever expressions are evaluated (expressions,
  places, branches, loops, `print` arguments, `assert`, clauses/invariants).
  Variable divisors, zero divisors, and unsupported operand shapes stay
  `unknown`. Obligations that require deriving quotient/remainder integrality
  from the constraints (for example `x / 2 * 2 + x % 2 - x == 0` or
  `x / 2 == x / 2`) currently hit solver limits and report `unknown`;
  `failed` still requires a solver-produced counterexample model.
- **Implementation:** `crates/compiler/src/prove.rs` adds `eval_divmod` with
  fresh quotient/remainder ids (sharing the `ExecCtx` fresh allocator) and
  threads a `fresh` parameter through `eval_expr`, `eval_binary`,
  `place_chain`, `read_place_path`, `write_place_path`, and `eval_loop_cond`.
  No HIR/MIR/LLVM/interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** `divmod_proved` covers bounds, truncation,
  negative dividends/divisors, and constant folds; `divmod_failed` covers
  sign/identity/bound counterexamples; `divmod_unknown` covers variable
  divisors, zero divisors, and solver-limit identity/consistency cases;
  formerly unknown constant-divisor uses were retargeted to variable divisors
  in `compound_local_unknown`, `elem_len_unknown`, `len_nonneg_unknown`,
  `for_invariant_unknown`, and `parallel_local_unknown`, with the now-modeled
  compound case added to `compound_local_failed`. All prove fixtures and
  `cargo fmt --all -- --check` pass (host `clang-19`: 73 compiler unit tests,
  92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 91 prove cases).
- **Deferred:** variable/zero divisors, solver integrality strengthening,
  symbolic-index element paths, user-call effects, and the existing
  language/ABI/CI deferred items.

## D078 — Proof-lite integer inequality tightening — 2026-12-25 — accepted, measured

- **Surface/fragment:** proof-lite's in-tree integer linear solver now
  normalizes every inequality produced during Fourier–Motzkin elimination to
  primitive integer coefficients and floors its right-hand side. For an
  inequality `sum a_i x_i <= b` with rational coefficients, multiply by the
  positive least common multiple `L` of the coefficient denominators, divide
  the integer coefficients by their gcd `g`, and replace the right-hand side
  with `floor(L*b/g)`. Because every modeled solver variable is an integer
  (parameters, locals, lengths, quotient/remainder variables, and path
  symbols), the result has exactly the same integer solution set while
  tightening the rational relaxation. This derives parity/congruence
  consequences such as `2*x <= 1` implying `x <= 0`, `2*x >= 1` implying
  `x >= 1`, `2*x == 2*y` implying `x == y`, and the D077 division/modulo
  identities `x / 2 * 2 + x % 2 - x == 0` and `x / 2 == x / 2`.
- **Soundness:** normalization and floor tightening preserve every integer
  solution, so `failed` still requires a solver-produced integer
  counterexample model and no satisfiable counterexample is lost. Identical
  coefficient rows are deduplicated keeping only the tightest right-hand
  side; deterministic ascending variable-id elimination is retained, with a
  reworked `(variable, saved rows)` back-substitution path for the model.
  Arithmetic overflow (for example in lcm/gcd normalization or row
  comparison) and the unchanged 512-row expansion / branch-and-bound depth
  and node caps return `unknown`; variable/zero divisors and non-linear
  arithmetic remain out of fragment.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `normalize_ineq` and `add_row`, rewrites `fm_model` to normalize and
  deduplicate rows at entry and after every elimination cross-product, and
  reconstructs models from the saved elimination steps. No HIR/MIR/LLVM/
  interpreter/borrow-checker changes.
- **Tests (measured 2026-12-25):** new prove fixtures `int_cuts_proved`
  (gcd/floor tightening for `<=`/`>=` bounds, negative and mixed-multiple
  coefficients, equality parity, and `x + 2*y <= 2` from `2*x + 4*y <= 5`),
  `int_cuts_failed` (no over-tightening, floor/ceiling counterexamples, odd
  sum parity), and `int_cuts_unknown` (non-linear multiplication and
  variable divisor); `divmod_identity` and `div_consistency` moved from
  `divmod_unknown` to `divmod_proved`. All prove fixtures and
  `cargo fmt --all -- --check` pass (host `clang-19`: 73 compiler unit tests,
  92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 94 prove cases).
- **Deferred:** variable/zero divisors, multi-row/Gomory cuts or other
  solver strengthening beyond single-row gcd/floor normalization,
  symbolic-index element paths, user-call effects, and the existing
  language/ABI/CI deferred items.

## D079 — Reverse binary operator fallback for compound assignment on built-in local targets — 2026-12-25 — accepted, measured

- **Surface/dispatch:** for `target op= value` (`+=`, `-=`, `*=`, `/=`, `%=`)
  where the target is a plain local with a non-user type (`Int`, `Bool`,
  `Str`, `List[T]`, etc.) and the built-in compound operation
  `builtin_binary_result(op, target_ty, value_ty)` does not apply, the
  resolver now tries the reverse binary operator method on a user RHS
  owner: `op_radd`, `op_rsub`, `op_rmul`, `op_rdiv`, or `op_rmod`. If that
  method exists, the statement desugars to the local assignment
  `target = target op value` through HIR `Stmt::Assign` with a `ReverseCall`
  whose receiver is the RHS value and whose operand is the target local. The
  result type must equal the target type; a mismatch is `E0004`
  `compound assignment result ... does not match target type ...`. A missing
  reverse method leaves the existing binary type error (`operator += cannot
  be applied to Int and Wrap`), and an existing but invalid reverse method
  reports its normal method validation error without falling back.
- **Precedence/targets:** built-in compound assignment keeps precedence for
  applicable operations (`Int += Int`, `Str += Str`), and user targets keep
  D046 in-place `op_i*` and D047 forward/reverse binary fallback precedence.
  Reverse fallback targets must be variables (locals or reference parameters);
  a field/list-element target is rejected with `compound assignment ... 
  requires a variable target` and the `x = x + value` hint. The target is not
  moved when it is a copy value; affine targets (`Str`, `List[T]`) use
  ordinary assignment drop/move semantics after the call.
- **Semantics/evaluation order:** lowering and execution are reused unchanged
  from `ReverseCall` and local assignment: the source left operand (target)
  is lowered before the right receiver, RHS side-effect statements execute
  before the MIR call, the call passes receiver first, and the assignment
  runs after the call. Borrow checking reuses existing reverse-call and
  assignment rules (value/`ref`/`mut ref` parameter modes); trace shows the
  operator call followed by the assignment, and proof-lite reports `unknown`
  for `ReverseCall` expressions.
- **Implementation:** `crates/compiler/src/resolve.rs` adds the reverse
  fallback branch in the non-user compound-assignment path; no HIR, MIR,
  lowerer, LLVM, interpreter, or proof-lite changes.
- **Tests (measured 2026-12-25):** resolver unit test
  `resolves_reverse_compound_fallback_for_builtin_targets` (Int/Str/List
  targets, result mismatch, field target rejection, missing method,
  invalid arity); `tests/run/compound_reverse`,
  `tests/oracle/compound_reverse`, and `tests/trace/compound_reverse` cover
  all five reverse methods, affine `Str` target, user-target reverse fallback
  regression, and RHS-before-call evaluation order; UI fixtures
  `compound_reverse_result`, `compound_reverse_target`,
  `compound_reverse_missing`, and exact IR snapshot `ir_compound_reverse`.
  Full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 74 compiler unit tests, 95 UI cases, 18 run cases, 33 oracle
  cases, 17 trace cases, 94 prove cases).
- **Deferred:** reverse in-place `op_iadd`/`op_isub`/... methods, field or
  list-element targets for overloaded compound operators, reverse unary
  operators, overloadable `and`/`or`, traits, closures, and dynamic dispatch.

## D080 — Proof-lite string content origins for unknown-content equality — 2026-12-25 — accepted, measured

- **Fragment:** proof-lite already models string byte length and concatenation
  (D060) and literal-backed equality (D062). Unknown-content string values
  (parameters, fresh/havoc symbols, and deterministic field/list-element
  leaves) now carry a structural content origin (`StrOrigin`): a unique
  `Atom` per independently created unknown string, `Lit` for known literal
  contents, and `Concat` of operand origins for concatenation results;
  concatenating with an empty literal preserves the non-empty operand's
  origin. String `==`/`!=` is decided when both operands have literal
  contents (exact byte comparison, D062) or when both have the same content
  origin (equal); different or missing origins and mixed literal/unknown
  comparisons remain `unknown`. Different origins never imply inequality.
  This proves reflexive equality/inequality (`s == s`, `s != s` false for
  `ensures result == False`), copies and `.clone()`, deterministic
  field/list-element self-comparison, identically built concatenations
  (`s + "!" == s + "!"`), and empty-string concatenation identities
  (`s + "" == s`, `"" + s == s`), while distinct parameters, distinct
  concatenation operands/suffixes, and length-differing unknown comparisons
  stay `unknown`.
- **Soundness:** atoms reuse disjoint unique symbol-id namespaces already
  assigned to string parameter lengths, fresh/havoc ids, and path-encoded
  field/element leaves, so the same atom always denotes the same abstract
  string contents; `Concat`/`Lit` equality is congruence of string
  concatenation. Origins are preserved through value copies/clones and
  replaced when a variable or place is assigned a new value. Different
  origins remain unconstrained, so `failed` still requires a solver-produced
  counterexample model and no equality is invented for unknown content.
- **Implementation:** `crates/compiler/src/prove.rs` adds `StrOrigin`,
  `StrVal.origin`, `str_origin`, origin construction in `str_concat` and all
  unknown-content constructors, and the origin branch in `Str ==`/`!=`
  evaluation. No HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** updated prove fixtures `str_eq_proved`
  (16 proved: literal cases plus parameter self equality/inequality, clone,
  copy, field self, list-element self, same-expression concatenation, and
  empty-string concat/prefix), `str_eq_failed` (4 failed, including `s != s`
  and same-expression concat inequality), and `str_eq_unknown` (7 unknown:
  literal comparison, distinct parameters, distinct concat operands and
  suffixes, length-mismatched concat, and struct field literal compare). Full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`: 74
  compiler unit tests, 95 UI cases, 18 run cases, 33 oracle cases, 17 trace
  cases, 94 prove cases).
- **Deferred:** equality/inequality between distinct unknown-content strings
  or between unknown and literal content, string indexing/lexicographic
  ordering if added, and the existing proof-lite/language/ABI/CI deferred
  items.

## D081 — Proof-lite flattened string concatenation origins — 2026-12-25 — accepted, measured

- **Fragment:** D080 concatenation origins were binary trees, so
  `(s + "a") + "bc"` and `s + "abc"` had different origins even though they
  denote the same concatenated string. Concatenation origins are now
  normalized into a flat component sequence: nested `Concat` origins are
  flattened, empty literal segments are dropped, and adjacent literal
  segments are merged. `==`/`!=` still decides only equal origins (or equal
  literal content); different component sequences remain `unknown`.
- **Semantics/soundness:** flattening, dropping empty literals, and merging
  adjacent literals preserve the exact concatenated byte sequence because
  string concatenation is associative with an empty identity, so equal
  normalized origins still imply equal contents. Different origins remain
  unconstrained; no inequality is derived from differing origins.
- **Implementation:** `crates/compiler/src/prove.rs` changes `StrOrigin::Concat`
  to hold a `Vec<StrOrigin>`, adds `push_str_origin` and
  `combine_str_origins`, and simplifies `str_concat` to use the normalized
  combination. No HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds literal-splitting
  associativity, unknown-operand associativity, empty-string identity through
  a middle concatenation, and literal-parenthesization regrouping (20 proved
  total); `str_eq_failed` adds the negated associativity claim (5 failed
  total); `str_eq_unknown` adds a regrouped literal mismatch (8 unknown
  total). Full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 74 compiler unit tests, 95 UI cases, 18 run cases, 33 oracle
  cases, 17 trace cases, 94 prove cases).
- **Deferred:** equality/inequality between distinct unknown-content strings
  or between unknown and literal content, string indexing/lexicographic
  ordering if added, and the existing proof-lite/language/ABI/CI deferred
  items.

## D082 — Proof-lite length-aware unknown-content string equality — 2026-12-25 — accepted, measured

- **Fragment:** when string equality is not resolved by literal contents or
  equal content origins (D062/D080/D081), proof-lite now models `left ==
  right` as `len(left) == len(right) AND opaque`, where `opaque` is a fresh
  tagged boolean content predicate; `!=` is its negation. Equal byte lengths
  are necessary for string equality, so a provable length mismatch proves
  `left != right` (and refutes `left == right`) even when contents are
  unknown: for example `requires len(s) == 4` proves `s != "abc"`,
  `requires len(s) == len(t) + 1` proves `s != t`, and `s + "a" == s` is
  refuted by the constant length difference.
- **Verdict honesty:** the opaque predicate over-approximates actual content
  equality, which is sound for `proved` (every real execution assigns each
  opaque predicate its actual equality truth). A `failed` counterexample
  must be realizable, so `check_valid` downgrades a satisfiable counterexample
  to `unknown` whenever the final query still mentions an opaque predicate
  (tagged `OPAQUE_VAR_TAG`). Equal-length unknown content such as
  `requires len(s) == 3; ensures s == "abc"` therefore stays `unknown`, while
  a concrete length contradiction can still report `failed`.
- **Implementation:** `crates/compiler/src/prove.rs` adds `OPAQUE_VAR_TAG`,
  builds length equality plus an opaque boolean in the unknown `Str` `==`/`!=`
  branch, adds `bf_has_opaque`, and gates `SatResult::Sat` to `Verdict::Unknown`
  in `check_valid` when the counterexample contains an opaque predicate. No
  HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds length-mismatch
  inequality, length-mismatch `==` refutation, parameter length-difference
  inequality, and literal-length mismatch (24 proved total); `str_eq_failed`
  moves the length-differing concat equality to a real failed obligation (6
  failed total); `str_eq_unknown` replaces it with an equal-length unknown
  literal comparison that exercises the opaque-counterexample downgrade (8
  unknown total). Full workspace suite and `cargo fmt --all -- --check` pass
  (host `clang-19`: 74 compiler unit tests, 95 UI cases, 18 run cases, 33
  oracle cases, 17 trace cases, 94 prove cases).
- **Deferred:** content refinement beyond equal origins and length
  inequality (including relating distinct origins or unknown vs literal
  contents), string indexing/lexicographic ordering if added, and the
  existing proof-lite/language/ABI/CI deferred items.

## D083 — Deterministic symmetric opaque string predicates — 2026-12-25 — accepted, measured

- **Fragment:** D082 allocated a fresh opaque content predicate per unknown
  string comparison, so `requires s == t` did not constrain a later `s == t`
  or `t == s` in the body. Opaque predicates are now interned in the `Fresh`
  allocator by a canonicalized unordered pair of `StrOrigin`s (including
  `Lit` origins for known-content literals), and the same predicate variable
  is reused for repeated or reversed comparisons of the same origins. Pairs
  with a missing origin keep a fresh opaque variable.
- **Semantics/soundness:** the predicate is a deterministic function of the
  two content origins and their order is canonicalized, so it is symmetric
  and consistent across repeated evaluations, matching actual string-content
  equality. Equality still requires equal byte lengths, and `failed`
  counterexamples that mention any opaque predicate remain downgraded to
  `unknown` (D082), so no unrealizable failure is reported. Unrelated origin
  pairs keep independent predicates, so no equality is invented between
  unrelated strings.
- **Implementation:** `crates/compiler/src/prove.rs` adds `Fresh` (next-id
  allocator plus opaque-pair map), derives `Ord` for `StrOrigin`, interns
  opaque predicates in `Fresh::opaque_var`, and threads `&mut Fresh` through
  the evaluator in place of `&mut u32`. No HIR/MIR/LLVM/interpreter/resolver/
  borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds assumed parameter
  equality self/reversed comparison, assumed parameter-literal equality,
  assumed equality implying `!=` false, and assumed inequality self
  comparison (29 proved total); `str_eq_unknown` adds an unrelated comparison
  under an assumed equality that must remain `unknown` (9 unknown total);
  `str_eq_failed` remains 6 failed. Full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 74 compiler unit tests,
  95 UI cases, 18 run cases, 33 oracle cases, 17 trace cases, 94 prove cases).
- **Deferred:** content refinement beyond interned origin-pair predicates,
  equality/inequality between unrelated unknown contents, string
  indexing/lexicographic ordering if added, and the existing
  proof-lite/language/ABI/CI deferred items.

## D084 — Short-circuit reverse boolean operator calls — 2026-12-25 — accepted, measured

- **Surface/semantics:** `Bool and user` / `Bool or user` dispatched to
  reverse `op_rand`/`op_ror` (D053) now short-circuit when the left operand
  parameter is `Bool` by value: the Bool left operand is evaluated exactly
  once; if it is `False` for `and` or `True` for `or`, the expression returns
  that deciding Bool without evaluating the right receiver or calling the
  method; otherwise the right receiver is evaluated and the method is called
  with `[receiver, left]`. Forward overloaded `op_and`/`op_or` remain eager
  ordinary calls (D050), as do reverse boolean methods that take the left
  Bool by `ref`/`mut ref`.
- **Lowering/ownership:** resolver emits HIR `ShortCircuitReverseCall`;
  lowering snapshots the left Bool into a temporary and emits an existing MIR
  `If` whose branch lowers the receiver and call, preserving source
  evaluation order and normal call-scoped borrows/drops. No new MIR, LLVM,
  or interpreter path is added. Borrow checking conservatively applies the
  existing reverse-call checks as if the receiver may run (conditionally
  moved affine receivers still have runtime drop flags cleared only on the
  taken path). Proof-lite reports user calls/`ShortCircuitReverseCall` as
  `unknown` as before.
- **Implementation:** `crates/compiler/src/hir.rs` adds
  `ExprKind::ShortCircuitReverseCall`; `resolve.rs` emits it for reverse
  `And`/`Or` with a by-value operand parameter; `borrow.rs` reuses
  `check_reverse_call`; `lower.rs` adds
  `lower_short_circuit_reverse_call` built from `Stmt::If`/`RValue::Call`;
  `prove.rs` treats it as out of fragment. Docs (`design.md`, `AGENTS.md`)
  record the superseding rule for reverse Bool short-circuit.
- **Tests (measured 2026-12-25):** updated `tests/run/operator_reverse_boolean`,
  `tests/oracle/operator_reverse_boolean`,
  `tests/trace/operator_reverse_boolean` expectations, and regenerated the
  exact IR snapshot `tests/ui/ir_operator_reverse_boolean`; new run/oracle/
  trace fixtures `reverse_boolean_short_circuit` cover skipped receiver/side
  effects, left-once evaluation, affine receiver skip/call/drop, and enum
  `ref` receiver calls across `and`/`or`; compiler unit test updated for the
  new HIR variant. Full workspace suite and `cargo fmt --all -- --check` pass
  (host `clang-19`: 74 compiler unit tests, 96 UI cases, 19 run cases, 34
  oracle cases, 18 trace cases, 94 prove cases).
- **Deferred:** forward short-circuit user `and`/`or`, ref-parameter reverse
  boolean short-circuit, reverse in-place/unary operator methods,
  field/list-element targets for overloaded compound operators, and the
  existing language/ABI/CI deferred items.

## D085 — Proof-lite literal-content conflict axioms for string origins — 2026-12-25 — accepted, measured

- **Fragment:** with interned opaque predicates (D083), `requires s == "abc"`
  constrained predicate `opaque(s, Lit("abc"))` but a later comparison
  `s == "abd"` used independent predicate `opaque(s, Lit("abd"))`. When an
  opaque predicate pairs a non-literal `StrOrigin` with a `Lit` origin, and
  another predicate for the same non-literal origin pairs it with a different
  literal string, the analyzer now adds the implication
  `not (new AND existing)` to the path bounds. This encodes that two distinct
  literal contents cannot both equal the same string origin; it applies to
  concatenation origins as well (`s + "!"` against `"abc!"` vs `"abd!"`).
- **Soundness:** actual string equality is functional on contents, so a
  single origin cannot equal two different literal byte strings; the added
  clauses are valid invariants, not approximations. Different literals with
  equal lengths are handled by this axiom, different lengths already by D082
  length equality. Opaque-counterexample downgrade (D082) still applies, so
  equal-length unrelated or plain failed obligations remain `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `Fresh::opaque_var_with_conflicts`, which interns the pair, finds existing
  opaque predicates sharing the non-literal anchor with a different literal,
  and returns deduplicated `not (v_new AND v_other)` constraints; `eval_binary`
  extends the current bounds with those constraints. No HIR/MIR/LLVM/
  interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds assumed literal
  conflict `==` refutation, `!=` proof, and concatenation-origin literal
  conflict (32 proved total); `str_eq_unknown` adds the unproved `s == "abd"`
  under `requires s == "abc"` to verify opaque-counterexample honesty
  (10 unknown total); `str_eq_failed` remains 6 failed. Full workspace suite
  and `cargo fmt --all -- --check` pass (host `clang-19`: 74 compiler unit
  tests, 96 UI cases, 19 run cases, 34 oracle cases, 18 trace cases, 94 prove
  cases).
- **Deferred:** content refinement beyond equal origins, length inequality,
  and literal conflict axioms (including transitivity across distinct opaque
  origins and literal-vs-literal cancellation), string indexing/lexicographic
  ordering if added, and the existing proof-lite/language/ABI/CI deferred
  items.
## D086 — Proof-lite equality congruence/transitivity axioms for string origins — 2026-12-25 — accepted, measured

- **Fragment:** with canonical origin-pair opaque predicates (D083), each
  pair was constrained independently except for D085 literal conflicts, so
  `requires s == t; requires t == u` did not prove `s == u`, and
  `requires s == "abc"; requires t == "abc"` did not prove `s == t`. The
  analyzer now enrolls compared string content origins (up to
  `MAX_STR_ORIGINS = 12`) and, whenever a new origin completes a triple,
  emits the three equality-congruence clauses over that triple's pair
  predicates (`P(a,b) & P(a,c) -> P(b,c)` and permutations), where identical
  origins are `true` and distinct literal pairs are `false`. These axioms
  propagate chained and shared-literal equalities, literal cancellation, and
  literal conflicts (`P(L1,A) & P(L2,A) -> false` is the D085 implication as
  the shared-anchor triangle with `P(L1,L2) = false`). Origins beyond the cap
  still get interned pair predicates but no transitive axioms.
- **Soundness:** actual string-content equality is an equivalence relation
  and agrees with literal contents, so every congruence clause is a
  universally valid invariant. Axioms are accumulated globally in the
  evaluator and conjoined into proof checks (including loop-invariant
  checks) in addition to the path assumptions; the opaque-counterexample
  downgrade (D082) still inspects the original assumptions/path/goal formula,
  so opaque-dependent failures remain `unknown`, while opaque-free failures
  cannot be turned into `unknown` by unrelated axiom variables. Enrolling
  origins monotonically only strengthens the formula with valid invariants.
- **Implementation:** `crates/compiler/src/prove.rs` replaces
  `Fresh::opaque_var_with_conflicts` with `Fresh::{pair_formula,
  register_origin, push_transitivity, str_equality_predicate, axioms_bf}`,
  stores `origins`/`axioms` in `Fresh`, and passes `axioms` into
  `check_valid`. `eval_binary` string equality obtains its opaque predicate
  from `str_equality_predicate`. No HIR/MIR/LLVM/interpreter/resolver/borrow
  changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds chained equality
  both directions, a four-link chain, chained inequality refutation,
  shared-literal equality, literal cancellation, conflict composition through
  an equality chain, and a concatenation-origin chain (40 proved total);
  `str_eq_unknown` adds an equality to an unrelated third origin that must
  stay `unknown` (11 unknown total); `str_eq_failed` remains 6 failed. Full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`:
  74 compiler unit tests, 96 UI cases, 19 run cases, 34 oracle cases, 18
  trace cases, 94 prove cases).
- **Deferred:** content refinement beyond equal origins, length inequality,
  literal conflicts, and congruence/transitivity over enrolled origins
  (including more than 12 origins, string indexing/lexicographic ordering if
  added), and the existing proof-lite/language/ABI/CI deferred items.
## D087 — Short-circuit reverse boolean calls with ref-Bool operands — 2026-12-25 — accepted, measured

- **Surface/semantics:** reverse `op_rand`/`op_ror` calls (`Bool and/or user`
  right operand) now short-circuit for `Bool` left parameters in all parameter
  modes: by value, `ref`, and `mut ref`. For a `ref`/`mut ref` left parameter
  the left expression must be a variable (existing reference argument rule);
  its `Bool` value is read once for the short-circuit decision. When
  `False and value` or `True or value` decides the result, the right receiver
  and method call are skipped and the decided Bool is returned; otherwise the
  receiver evaluates and the method receives `[receiver, left]`, with a copied
  temporary for a by-value parameter or a call-scoped reference to the
  original variable for `ref`/`mut ref`. D084 had narrowed short-circuiting
  to by-value parameters and had also classified non-Bool left parameters as
  `ShortCircuitReverseCall`; this slice gates short-circuiting on the left
  parameter type being `Bool`, so `Int and User` with `op_rand(left: Int)`
  remains an eager `ReverseCall`. Forward overloaded `and`/`or` remain eager.
- **Lowering/ownership:** `resolve_reverse_binary_operator` emits
  `ShortCircuitReverseCall` when the operator is `and`/`or` and the left
  parameter type is `Bool`; `lower_short_circuit_reverse_call` chooses
  `CallArg::Value(left_temp)` for a value parameter or
  `CallArg::Ref { local, mutable }` for a reference parameter while keeping
  the existing MIR `If` and call path. Borrow checking reuses
  `check_reverse_call` conservatively (as if the receiver/call may run),
  preserving call-scoped borrows and drops; no new MIR/LLVM/interpreter path
  is added. Proof-lite continues to report user calls/
  `ShortCircuitReverseCall` as out of fragment.
- **Implementation:** `crates/compiler/src/resolve.rs` widens the
  short-circuit classification and adds the Bool left-type gate;
  `crates/compiler/src/lower.rs` builds the operand call argument according to
  the operand parameter mode; `crates/compiler/src/hir.rs` updates the
  `ShortCircuitReverseCall` documentation. Docs (`design.md`, `AGENTS.md`)
  record the superseding rule.
- **Tests (measured 2026-12-25):** new run/oracle/trace fixtures
  `reverse_boolean_ref_short_circuit` cover skipped and called `ref Bool` and
  `mut ref Bool` left operands (with receiver side effects and left-once
  semantics) plus an eager `Int` left `op_rand`; new exact IR snapshot
  `tests/ui/ir_reverse_boolean_ref_short_circuit`; new resolver unit test
  `classifies_reverse_boolean_short_circuit_by_left_param` checks the HIR
  variant count (4 short-circuit, 1 eager reverse). Full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 75 compiler unit tests,
  97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove cases).
- **Deferred:** forward short-circuit user `and`/`or`, reverse in-place/unary
  operator methods, field/list-element targets for overloaded compound
  operators, and the existing language/proof-lite/ABI/CI deferred items.
## D088 — Proof-lite literal prefix/suffix cancellation for string origins — 2026-12-25 — accepted, measured

- **Fragment:** D086 interned opaque predicates on origin pairs, so
  `requires s + "!" == "abc!"` did not relate to the body comparison
  `s == "abc"`, and `requires s + "!" == t + "!"` did not relate to `s == t`.
  Before interning an opaque pair predicate, proof-lite now cancels matching
  literal prefix/suffix characters from the two origin piece sequences
  (flattened concatenations with literal segments, plus literal origins) and
  keys the predicate on the stripped core pair. For strings,
  `P + C == Q + C` and `C + P == C + Q` hold exactly when `P == Q`, and the
  byte length removed is identical on both sides, so the length equality
  checked by the surrounding expression is preserved. Literal splitting is
  supported (`s + "bc" == "abc"` cancels `bc` to `s == "a"`), as are repeated
  prefix/suffix steps (`"!ab" + s + "cd!" == "!abXYZcd!"` cancels to
  `s == "XYZ"`). Only the resulting core origins enter the D086
  transitivity-congruence closure; cancellation adds no extra origin
  triples or equivalence axioms.
- **Soundness:** cancellation only removes identical literal bytes known to
  be a suffix/prefix on both sides; equality of the remaining cores is
  equivalent to equality of the full strings. Identical-origin and
  literal/literal checks still precede predicate construction, and the D082
  opaque-counterexample downgrade remains unchanged, so unrelated or
  non-matching boundaries (`s + "!" == "abc?"`, `s + "!" == t + "?"`, or
  common content but no literal boundary) stay `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `str_origin_pieces`, `origin_from_pieces`, `common_prefix_chars`,
  `common_suffix_chars`, and `str_cancel_pair`; `str_equality_predicate`
  cancels the pair first and enrolls/predicts the core origins. No
  HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds literal suffix and
  prefix cancellation, partial literal splitting both ways, both-ends
  cancellation, concatenation-origin suffix/prefix cancellation, equality
  implying concatenation equality in both directions, cancellation composed
  with a literal equality chain, and a multi-character suffix (51 proved
  total); `str_eq_unknown` adds a mismatched suffix boundary and a
  concatenation pair with no literal boundary (13 unknown total);
  `str_eq_failed` remains 6 failed. Full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 75 compiler unit tests,
  97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove cases).
- **Deferred:** content reasoning beyond equal origins, length inequality,
  literal conflicts, congruence/transitivity, and literal prefix/suffix
  cancellation (including cancellation through non-literal segments or more
  than 12 enrolled origins, string indexing/lexicographic ordering if added),
  and the existing proof-lite/language/ABI/CI deferred items.
## D089 — Proof-lite exact empty-string equality by length — 2026-12-25 — accepted, measured

- **Fragment:** the empty string is the unique string of length zero. When a
  string equality/inequality comparison has an empty literal on either side
  (`content == Some("")` with the other side lacking known literal content),
  proof-lite now uses the byte-length equality directly and omits the opaque
  content predicate. Thus `requires len(s) == 0` proves `s == ""` and
  `s == ""` is true in both directions, `requires len(s) == 1` proves
  `s != ""`, `requires s != ""` proves `len(s) > 0`, and
  `requires s + t == ""` proves `s == ""` via non-negative lengths.
- **Soundness and scope:** for any string, equality with the empty literal
  holds exactly when its length is zero, so strength is exact rather than an
  approximation. This applies only when a literal empty string is directly
  present; two unknown-origin strings known only to have length zero still
  use the opaque predicate and remain `unknown` (their length-zero shortcut
  would add a disjunction that enlarged formulas and regressed D086 chain
  proofs to `unknown`). Non-empty known-length literal comparisons remain
  `unknown` (`requires len(s) == 1` does not prove `s == "a"`), and the D082
  opaque-counterexample downgrade is unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` computes the length
  equality before predicate construction and returns it directly when either
  operand has literal content `Some("")`; otherwise the existing opaque
  predicate path is used. No HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds `len(s)==0` proving
  `s == ""` and `"" == s`, `len(s)==1` proving `s != ""`, `s + t == ""`
  proving `s == ""`, and `s != ""` proving `len(s) > 0` (56 proved total);
  `str_eq_unknown` adds a same-length non-empty literal comparison that stays
  `unknown` (14 unknown total); `str_eq_failed` remains 6 failed. Existing
  `match_unknown` now reports `err_payload` as `failed` instead of `unknown`:
  on the `Err(msg)` path `msg == ""` is exact length equality, so a non-empty
  `msg` is a realizable contract failure rather than an opaque-dependent
  one. Full workspace suite and `cargo fmt --all -- --check` pass (host
  `clang-19`: 75 compiler unit tests, 97 UI cases, 20 run cases, 35 oracle
  cases, 19 trace cases, 94 prove cases).
- **Deferred:** content refinement beyond empty-literal length exactness,
  equal origins, length inequality, literal conflicts, congruence/
  transitivity, and literal prefix/suffix cancellation (including two
  unknown strings known length-zero, non-empty known-length content,
  string indexing/lexicographic ordering if added), and the existing
  proof-lite/language/ABI/CI deferred items.
## D090 — Proof-lite non-literal origin-piece cancellation — 2026-12-25 — accepted, measured

- **Fragment:** D088 canceled matching literal prefix/suffix characters from
  string origin piece sequences, but `requires s + t == u + t` did not relate
  to `s == u` because the shared `t` is an opaque `StrOrigin::Atom`. String
  equality is cancellative for any identical content piece on the right or
  left, so `str_cancel_pair` now also cancels matching non-literal origin
  pieces (`Atom` pieces) at both ends, repeatedly, alongside literal character
  cancellation. Thus `requires s + t == u + t` proves `s == u`, `requires
  t + s == t + u` proves `s == u`, multi-piece suffix/prefix matches cancel
  (`(s + t) + u == v + (t + u)` proves `s == v`), and literal plus atom
  cancellation (`s + t + "!" == u + t + "!"`) proves `s == u`.
- **Soundness and precision:** in byte-string concatenation, `P + C == Q + C`
  and `C + P == C + Q` hold exactly when `P == Q` for any content `C`,
  including unknown-content origins, so canonicalizing the pair before opaque
  interning is exact. Canceling matching prefix atoms can expose distinct
  literal cores (`s + "a" == s + "b"` cancels `s` to `"a" == "b"`), so the
  formerly `unknown` `distinct_suffix_eq` and `concat_regroup_eq` fixtures now
  report realizable `failed` verdicts. Unrelated four-origin concatenations
  with no matching boundary remain `unknown`, and the D082 opaque-counterexample
  downgrade is unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` extends `str_cancel_pair`
  with matching `StrOrigin::Atom` suffix/prefix cancellation in the existing
  strip loop and updates the module/design comments. No HIR/MIR/LLVM/
  interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds right/left atom
  cancellation, `!=` refutation, multi-piece and literal+atom cancellation
  (61 proved total); `str_eq_unknown` moves the two refined cases out and adds
  an unrelated four-origin concatenation (13 unknown total); `str_eq_failed`
  receives `distinct_suffix_eq` and `concat_regroup_eq` (8 failed total). Full
  workspace suite and `cargo fmt --all -- --check` pass (host `clang-19`:
  75 compiler unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19
  trace cases, 94 prove cases).
- **Deferred:** content reasoning beyond equal origins, length inequality,
  literal conflicts, congruence/transitivity, literal/non-literal boundary
  cancellation, and empty-literal length exactness (including cancellation
  through non-identical pieces, string indexing/lexicographic ordering if
  added), and the existing proof-lite/language/ABI/CI deferred items.

## D091 — Proof-lite empty-string equality after origin cancellation — 2026-12-25 — accepted, measured

- **Motivation:** D089 reduced `Str` comparisons to length equality when an
  unsimplified operand was the empty literal, but after D088/D090 cancellation
  the core pair can expose the empty literal indirectly. For example
  `s + "a" == "a"` cancels the shared suffix `"a"` to `s == ""`; without
  handling that core, the comparison kept an opaque content predicate and
  could not be proved from `len(s) == 0`, even though the empty string is the
  unique length-zero string.
- **Semantics and soundness:** `str_cancel_pair` is exact for shared literal
  and `Atom` boundary cancellation, so a canonical core equal to `Lit("")`
  leaves content equality fully determined by byte-length equality. In
  `Fresh::str_equality_predicate`, when either canonical core is `Lit("")`,
  the predicate returns `BF::Const(true)` before registering origins or
  emitting congruence axioms; `eval_binary` still conjoins the byte-length
  equality, so the whole comparison reduces to length equality. No axioms are
  enrolled for empty-literal pairs, which avoids unsound transitivity through
  an unconditional empty-content constant.
- **Precision changes:** proved cases include `requires len(s) == 0` implying
  `s + "a" == "a"`, `"a" + s == "a"`, and `s + "ab" == "ab"`;
  `requires len(s) > 0` implying `s + "a" != "a"`; `s + "a" == "a"` implying
  `len(s) == 0`; and `s + "a" != "a"` implying `len(s) > 0`. Unconstrained
  `s + "a" == "a"` now has a realizable `len(s) != 0` counterexample and
  reports honest `failed` instead of `unknown`; wrong claims under
  `len(s) == 1` or `len(s) == 0` fail honestly. Non-empty cancellation cores
  keep their opaque/`unknown` behavior.
- **Implementation:** `crates/compiler/src/prove.rs` adds the canonical-empty
  early return in `Fresh::str_equality_predicate` and updates its doc comment
  and the module-level proof-lite fragment description. No HIR/MIR/LLVM/
  interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds six
  cancellation-to-empty cases (67 proved total); `str_eq_unknown` stays at 13
  unknown; `str_eq_failed` adds the unconstrained cancellation case plus wrong
  `len(s) == 1`/`len(s) == 0` claims (11 failed total). Full workspace suite
  and `cargo fmt --all -- --check` pass (host `clang-19`: 75 compiler unit
  tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove
  cases).
- **Deferred:** content reasoning beyond equal origins, length inequality,
  literal conflicts, congruence/transitivity, literal/non-literal boundary
  cancellation, and empty-literal length exactness after cancellation
  (including cancellation through non-identical pieces, string
  indexing/lexicographic ordering if added), and the existing proof-lite/
  language/ABI/CI deferred items.

## D092 — Proof-lite concatenation congruence and targeted concat transitivity — 2026-12-25 — accepted, measured

- **Motivation:** D086/D090 relate equal-content origins through transitivity
  and boundary cancellation, but two equal-piece concatenations with
  different piece ordering or unrelated boundaries were not proved from equal
  components. For example, `requires s == t; ensures s + t == t + s` and
  `requires s == t; requires t == u; ensures s + t == t + u` stayed `unknown`
  even though equal components make the concatenated contents equal.
- **Semantics and soundness:** for two flattened concatenation cores with the
  same number of pieces, corresponding piece-content equality implies equal
  concatenated content. `Fresh::push_concat_congruence` emits that forward
  implication once per canonical compared pair; literal-equal pieces are
  dropped from the antecedent, literal-mismatched pieces skip the axiom, and
  the implication is skipped when all pieces are identical. The converse is
  unsound because equal concatenations can split literal/unknown content at
  different boundaries (for example `s + u == t + v` with different split
  lengths), so no reverse direction is emitted.
- **Transitivity closure scope:** to avoid multiplying every atomic-origin
  triple by new concatenation origins (which exceeded the solver DNF cube
  cap on modest functions), concatenation origins are no longer enrolled in
  the twelve-origin global transitivity closure; atomic and literal origins
  keep D086 behavior. When a comparison is between a concatenation origin and
  an atomic/literal origin, `Fresh::push_concat_transitivity` emits transitive
  clauses between that concatenation and every pair of enrolled origins
  (once per triple), preserving chains such as `requires s + t == u;
  requires u == v; ensures s + t == v` without the global blowup. Chains
  relying only on transitivity through multiple concatenation origins remain
  outside this slice, and the D082 opaque-counterexample downgrade is
  unchanged.
- **Precision changes:** proved cases include `s == t` implying
  `s + t == t + s`, `s + t + "!" == t + s + "!"` (after suffix
  cancellation), `s == t` and `t == u` implying `s + t == t + u` (two
  distinct component premises), and the preserved concat-to-atomic
  transitivity chain. A concatenation comparison with one unrelated component
  pair (`s == t` but unknown `u`/`v` in `s + u == t + v`) remains `unknown`;
  no existing prove fixture verdict changed.
- **Implementation:** `crates/compiler/src/prove.rs` adds the
  `congruence` and `concat_transitivity` caches, `push_concat_congruence`,
  and `push_concat_transitivity`; `register_origin` leaves `Concat` origins
  out of the global closure, and the module doc comment describes the split.
  No HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-25):** `str_eq_proved` adds five concatenation
  congruence/transitivity cases (72 proved total); `str_eq_unknown` adds one
  partial-component congruence case (14 unknown total); `str_eq_failed` is
  unchanged (11 failed total). Full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 75 compiler unit tests,
  97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove cases).
- **Deferred:** transitivity through multiple concatenation origins,
  concatenation reasoning when piece partitions differ or literals split
  differently, content reasoning beyond the established origin/congruence/
  cancellation/empty-literal fragment, string indexing/lexicographic ordering
  if added, and the existing proof-lite/language/ABI/CI deferred items.

## D093 — Proof-lite transitivity through tracked concatenation origins — 2026-12-26 — accepted, measured

- **Motivation:** D092 kept concatenation origins out of the global
  transitivity closure and only related one concatenation origin to enrolled
  atomic/literal origins, so chains through multiple concatenation origins
  stayed `unknown`:
  `requires s + t == u + v; requires u + v == w; ensures s + t == w` and
  `requires s + t == u + v; requires u + v == w + x; ensures s + t == w + x`
  could not use transitivity between the compared concatenation origins.
- **Semantics and soundness:** string-content equality is transitive for all
  origins, including concatenations. `Fresh` now tracks up to
  `MAX_CONCAT_ORIGINS = 12` distinct concatenation origins separately from
  the twelve-origin atomic/literal closure (D086/D092). A shared
  `push_transitivity_triple` canonicalizes triples in a `BTreeSet` and emits
  the existing three transitivity clauses once per triple. When a comparison
  is between a concatenation and an atomic/literal origin,
  `push_concat_mixed_transitivity` emits triples containing that
  concatenation and pairs from the combined atomic/literal plus tracked
  concatenation pool. When both sides are concatenations,
  `push_concat_concat_transitivity` emits only all-concatenation triples, so
  mixed atomic triples are not multiplied on concat-to-concat goals (the
  D092 discriminant that kept congruence proofs under the solver cube cap).
  All emitted clauses are valid transitivity instances; exceeding the
  concatenation cap skips further tracking and leaves obligations `unknown`
  rather than claiming a proof.
- **Precision changes:** proved cases include the mixed chain
  `s + t == u + v; u + v == w` → `s + t == w`, the all-concat chain
  `s + t == u + v; u + v == w + x` → `s + t == w + x`, and a mixed chain
  adding atomic equality `u + v == w; w == x` → `s + t == x`. All D092
  congruence/targeted-atomic tests and every existing prove fixture verdict
  remain unchanged; unrelated chains stay `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `MAX_CONCAT_ORIGINS`, `Fresh::concat_origins`,
  `register_concat_origin`, `push_transitivity_triple`,
  `push_concat_mixed_transitivity`, and `push_concat_concat_transitivity`
  (replacing the D092 `push_concat_transitivity` helper), and updates the
  module/method doc comments. No HIR/MIR/LLVM/interpreter/resolver/borrow
  changes.
- **Tests (measured 2026-12-26):** `str_eq_proved` adds three multi-concat
  transitivity cases (75 proved total); `str_eq_unknown` stays at 14 unknown;
  `str_eq_failed` stays at 11 failed. Full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 75 compiler unit tests,
  97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove cases).
- **Deferred:** transitivity beyond twelve tracked concatenation origins,
  concatenation reasoning when piece partitions differ or literals split
  differently, content reasoning beyond the established
  origin/congruence/cancellation/empty-literal fragment, string
  indexing/lexicographic ordering if added, and the existing proof-lite/
  language/ABI/CI deferred items.

## D094 — Proof-lite boolean unit propagation before DNF — 2026-12-26 — accepted, measured

- **Motivation:** after D092/D093, the two-premise congruence
  `requires s == t; requires u == v; ensures s + u == t + v` still reported
  `unknown`: the counterexample formula's DNF expansion of transitivity and
  congruence clauses exceeded the unchanged `CUBE_CAP = 256` even though the
  assumptions directly force the involved opaque predicates. The same held
  for `(s + u) + "!" == (t + v) + "!"`.
- **Semantics and soundness:** `propagate_boolean_units` collects top-level
  boolean unit conjuncts (`Var(id)` true or `Not(Var(id))` false), substitutes
  them through the whole formula with `simplify_forced` (using the existing
  `bf_and`/`bf_or`/`bf_not` simplifiers), flattens new top-level conjunctions,
  and repeats to a fixed point. Simplified clauses can become new units or
  contradiction; conflicting forced values or `Const(false)` return
  unsatisfiable. `Le` constraints are untouched because only boolean literals
  are substituted, so this is an equivalence/satisfiability-preserving
  simplification. `sat_bf` runs it before NNF/DNF; `CUBE_CAP` and the D082
  opaque-counterexample downgrade are unchanged.
- **Precision changes:** the four-origin two-premise congruence and its
  literal-suffix cancellation variant now prove. A six-origin three-pair
  congruence still reports `unknown`, so the cube cap remains a real bound.
  All existing prove fixture verdicts are unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `simplify_forced` and `propagate_boolean_units`, calls the latter at the
  start of `sat_bf`, and updates the module solver description. No
  HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-26):** `str_eq_proved` adds the two-premise
  congruence and suffix cases (77 proved total); `str_eq_unknown` stays at 14
  unknown; `str_eq_failed` stays at 11 failed. Full workspace suite and
  `cargo fmt --all -- --check` pass (host `clang-19`: 75 compiler unit tests,
  97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove cases).
- **Deferred:** branching/DPLL-style boolean search beyond top-level unit
  propagation, arithmetic constraint propagation, six-origin/multi-premise
  obligations still beyond the cube cap, the D093 concatenation deferrals,
  and the existing proof-lite/language/ABI/CI deferred items.

## D095 — C-ABI `List[Str]` ownership transfer — 2026-12-26 — accepted, measured

- **Motivation:** D036 mapped `List[Int]`/`List[Bool]` across the stable C ABI
  but deferred `List[Str]`, even though internal `List[Str]` values already
  have owned `%T.Str` elements, drop/clone helpers, and the runtime already
  provides `octo_alloc`/`octo_free`/`octo_str_clone` on native and wasm.
  String lists are the common interop aggregate left out of the bridge.
- **C ABI design:** `List[Str]` uses the existing `%T.CList { ptr, i64 }`
  container, emitted only when used, with element array entries of
  `%T.CStr { ptr, i64 }` (`ptr` + `i64` length, 16-byte stride on wasm32).
  Ownership of both the element array and every string buffer transfers with
  the list, matching octo's list move semantics:
  - octo -> Rust extern parameter: the local moves, owned `%T.Str` buffers
    transfer their pointer, non-owned elements (literals and borrowed `Str`
    parameters) are cloned with `octo_str_clone` into `octo_alloc` buffers,
    and the old internal `%T.Str` element array is freed with `octo_free`;
    the bridge frees every element buffer and the array.
  - Rust -> octo extern return: the bridge allocates the `%T.CStr` array and
    each string buffer with `octo_alloc`; octo moves each buffer into an
    owning `%T.Str` element and frees the incoming C array, then drops the
    list normally at scope exit.
  - Rust -> octo `export "C"` parameter: each incoming `%T.CStr` buffer
    becomes an owning `%T.Str` element, the incoming C array is freed, and
    octo frees every string and the internal array at scope exit.
  - octo -> Rust `export "C"` return: the octo list is converted to owned
    `%T.CStr` elements (owned buffers transferred, non-owned cloned) and the
    internal array is freed; the host frees every string buffer and the array
    with `octo_free`.
  Empty input lists may be `{null, 0}`; wrapper conversions allocate zero-size
  buffers through `octo_alloc` (which returns a non-null allocation) and free
  incoming null/empty arrays safely (`octo_free` ignores null). Borrowed
  `Str` parameters remain borrowed/not moved; when placed in a returned list
  the boundary clones them so the returned list is fully owned. Nested lists
  and other element types remain `E0009`, the native Rust ABI still rejects
  all list types, and no new runtime ABI symbols are introduced. The same
  wrappers apply to freestanding wasm32 C exports (flattened `(ptr, len)` param
  and 16-byte sret return; JS hosts allocate CStr element arrays with 16-byte
  stride and free each returned buffer/array with `octo_free`).
- **Implementation:** `crates/compiler/src/resolve.rs` extends `is_c_abi_type`
  to accept `List[Str]` and updates the `E0009` help text; `tests/ui/
  extern_types` and `export_types` now use `List[List[Int]]` for rejection
  diagnostics. `crates/compiler/src/llvm_ir.rs` adds
  `emit_cabi_list_from_octo` and `emit_octo_list_from_cabi` (SSA `phi`
  loop indices, no per-call stack allocation) and wires them into export
  wrappers, extern argument lowering, and extern return lowering; scalar
  lists keep their existing buffer-reuse path. Borrow checking still moves
  any `List[_]` passed to `extern "C"`.
- **Tests (measured 2026-12-26):** resolver unit test
  `resolves_c_abi_string_lists`; `tests/interop/input.octo` +
  `examples/rust_bridge/src/lib.rs` cover octo->Rust `List[Str]` join/reverse,
  literals, empty and empty-element lists, and roundtrips with leak-checked
  frees; `tests/rust_to_octo/{a.octo,b.octo,host.rs,expected.ll}` covers
  Rust->octo exports (`join`, echo, literal+borrowed-parameter list, empty
  list, cross-library swap) with `octo_runtime_finish` leak checking;
  `tests/wasm/{library.octo,host.mjs,expected.ll,expected.stdout}` covers
  wasm32 `List[Str]` join/echo/make/empty with 13 exports; snapshots
  regenerated. Full gate `./scripts/ci.sh clang-19` and
  `cargo fmt --all -- --check` pass (host `clang-19`: 76 compiler unit tests,
  97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove cases,
  plus all CLI suites); Clang 20/23 container legs were not re-measured for
  this slice (last measured after D068).
- **Deferred:** nested lists, structs/enums/`Option`/`Result`, references,
  callbacks/threads, fallible error conventions, owned `Str` returns and all
  list types on the native Rust ABI, and the existing ABI/CI/WASM deferrals.

## D096 — Proof-lite DNF linear-feasibility pruning — 2026-12-26 — accepted, measured

- **Motivation:** D094 proved two-premise four-origin concatenation
  congruence but left the six-origin three-pair case
  `requires s == t; requires u == v; requires w == x; ensures s + u + w == t + v + x`
  `unknown` because DNF expansion multiplied unrelated boolean
  transitivity clauses past `CUBE_CAP = 256` even though the accumulated
  top-level length constraints were already contradictory. Any formula whose
  linear conjuncts conflict (or whose branch-local linear constraints
  conflict) should be rejected before boolean expansion multiplies cubes.
- **Semantics and soundness:** conjunction is commutative, so `dnf` now
  orders `Nnf::And` parts with constants, linear constraints, and boolean
  literals before nested conjunctions/disjunctions; this preserves the
  represented formula while accumulating linear constraints early. Each
  candidate cube produced by `product_cubes` with non-empty linear constraints
  is checked with the existing `integer_feasible` solver on
  `linear_constraints(&cube)`; cubes returning `Infeasible` are dropped because
  linear feasibility is independent of unresolved boolean choices and is
  implied by any model of the cube. `Unknown` feasibility keeps the cube so
  the existing final loop still reports `unknown` if no satisfiable cube is
  found. An empty cube list from a conjunction short-circuits to
  unsatisfiable. Boolean unit propagation (D094), `CUBE_CAP`, the opaque
  counterexample downgrade (D082), and integer limits are unchanged, so the
  optimization can only remove cubes that cannot satisfy the linear fragment
  and never claims a proof the final solver did not produce.
- **Precision changes:** the six-origin three-pair congruence
  `s + u + w == t + v + x` and its suffix variant
  `(s + u + w) + "!" == (t + v + x) + "!"` now report `proved`; every existing
  prove fixture verdict is unchanged, and unrelated/partial congruence cases
  still report `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` updates `product_cubes`
  (drop infeasible partial cubes) and `dnf` (`Nnf::And` deterministic ordering
  and empty-conjunction short-circuit), and updates the module solver
  description. No HIR/MIR/LLVM/interpreter/resolver/borrow changes.
- **Tests (measured 2026-12-26):** `str_eq_proved` adds
  `concat_congruence_three_pairs_eq` and
  `concat_congruence_three_pairs_suffix_eq` (79 proved total);
  `str_eq_unknown` stays at 14 unknown; `str_eq_failed` stays at 11 failed.
  Full gate `./scripts/ci.sh clang-19` and `cargo fmt --all -- --check` pass
  (host `clang-19`: 76 compiler unit tests, 97 UI cases, 20 run cases, 35
  oracle cases, 19 trace cases, 94 prove cases, plus all CLI suites); Clang
  20/23 container legs were not re-measured for this slice.
- **Deferred:** full DPLL-style branching/learning beyond unit propagation
  and linear-cube pruning, arithmetic constraint propagation, cube-cap-bound
  multi-premise or purely boolean obligations, the D093/D095 deferrals, and
  the existing proof-lite/language/ABI/CI deferred items.

## D097 — Recursive C-ABI nested list ownership transfer — 2026-12-26 — accepted, measured

- **Motivation:** D036 and D095 mapped only `List[Int]`, `List[Bool]`, and
  `List[Str]`. Foreign code commonly passes row-major data such as
  `List[List[Int]]` or grouped text such as `List[List[Str]]`, and rejecting
  every nested list forced ad hoc flattening at the bridge. The C ABI can
  carry arbitrary nesting of the already-defined list layout without new
  runtime symbols or a second ABI mechanism because every nested level has
  the same `%T.CList { ptr, i64 }` shape.
- **Surface and type validation:** `is_c_abi_type` becomes recursive:
  `Int`, `Bool`, and `Str` are supported, and `Ty::List(inner)` is supported
  exactly when `is_c_abi_type(inner)`. `extern "C"` and `export "C"`
  parameters/returns therefore accept any finite nesting such as
  `List[List[Int]]`, `List[List[Str]]`, and `List[List[List[Bool]]]`.
  Struct/enum/`Option`/`Result` elements (for example `List[Box]` at any
  depth) remain `E0009`; the four `E0009` help strings now read
  ``supported C ABI types are `Int`, `Bool`, `Str`, and nested `List[T]` of
  them``. The native Rust ABI predicate is unchanged and still rejects all
  list types, `ref`/`mut ref` parameters stay rejected, and no new runtime
  symbols are added.
- **Representation and ownership:** an outer `%T.CList { ptr, i64 }` has
  `%T.CList` elements when the inner type is a list, `%T.CStr { ptr, i64 }`
  elements for `List[Str]`, and `i64`/one-byte `_Bool` elements for scalar
  lists (unchanged). Ownership transfers recursively: on every list level the
  element array and (for `Str` leaves) every string buffer belong to the
  callee after the call. octo->Rust arguments move the local; every owned
  leaf buffer is transferred, non-owned `Str` elements (literals and borrowed
  `Str` parameters) are cloned with `octo_str_clone`, each converted
  `%T.CList` array is allocated with `octo_alloc`, and each replaced
  internal element array is freed. Rust->octo returns and export-parameter
  wrappers move each incoming `%T.CList` into internal lists before freeing
  the incoming outer C element array; incoming CStr buffers become owning
  octo strings. Hosts must release every returned nested array and string
  buffer with `octo_free` (`octo_free(null)` is a no-op, and zero-size
  allocations go through `octo_alloc` so the leak counter balances).
  Conversion loops use SSA `phi` indices and never allocate stack per call.
  The same wrappers apply to freestanding wasm32 C exports (flattened
  `(ptr, len)` parameters, 16-byte sret returns, 16-byte stride for nested
  `%T.CList` and `%T.CStr` elements).
- **Type-name fix:** `llvm_ty_name` now strips a single list/option/result
  key prefix with `strip_prefix` instead of trimming repeated prefixes, so
  nested internal types are distinct (`%T.L_L_Int`, `%T.L_L_Str`) rather than
  colliding as `%T.L_Int`; this fixes an LLVM type-redefinition error for
  nested list locals and snapshots. No other lowering/type behavior changes.
- **Implementation:** `crates/compiler/src/resolve.rs` makes `is_c_abi_type`
  recursive, updates the `E0009` help text, and updates/extends resolver
  tests (rejection fixtures now use `List[Box]`); `crates/compiler/src/
  llvm_ir.rs` generalizes `emit_cabi_list_from_octo` and
  `emit_octo_list_from_cabi` to recurse on the element type and fixes
  `llvm_ty_name` prefix stripping. No HIR/MIR/interpreter/proof changes;
  extern calls remain outside the interpreter and proof-lite fragment.
- **Tests (measured 2026-12-26):** resolver unit tests
  `resolves_c_abi_nested_lists` (positive nested signatures, native Rust ABI
  rejection, struct-element rejection) and updated `resolves_c_abi_*` tests;
  `tests/ui/extern_types` and `export_types` use `List[Box]` and carry the
  new help text; `tests/interop/input.octo` + `examples/rust_bridge/src/
  lib.rs` cover nested `Int` sum/roundtrip and nested `Str` join/wrap with
  empty lists and leak-checked frees (all bridge ABI structs derive
  `Clone, Copy`); `tests/rust_to_octo/{a.octo,b.octo,host.rs,expected.ll}`
  cover nested echo/make/length/join/empty-list exports and host-owned nested
  allocation/free with `octo_runtime_finish`; `tests/wasm/{library.octo,
  host.mjs,expected.ll,expected.stdout}` cover nested wasm32 sum/make/str-make
  /str-join with 17 exports and regenerated snapshots. Full gate
  `./scripts/ci.sh clang-19` and `cargo fmt --all -- --check` pass (host
  `clang-19` 19.1.7: 77 compiler unit tests, 97 UI cases, 20 run cases, 35
  oracle cases, 19 trace cases, 94 prove cases, plus all CLI/interop/wasm
  suites); Clang 20/23 container legs were not re-measured for this slice
  (last measured after D068).
- **Deferred:** struct/enum/`Option`/`Result` and reference C-ABI mappings,
  callbacks/threads, fallible error conventions, owned `Str` returns and all
  list types on the native Rust ABI, and the existing ABI/CI/WASM deferrals.

## D098 — Proof-lite string-origin boundary conflicts — 2026-12-26 — accepted, measured

- **Motivation:** concatenation origins were canceled for matching literal
  prefix/suffix characters and matching non-literal pieces (D088/D090), but
  when the remaining origins still had fixed literal first or last characters
  that disagreed (`s + "!" == "abc?"`, `"!" + s == "?abc"`,
  `s + "a" == t + "b"`), the equality fell back to an opaque content
  predicate. The contradiction was missed, so `requires` clauses that can
  never hold did not make the path unsatisfiable and their contracts reported
  `unknown` instead of vacuously `proved`.
- **Semantics and soundness:** `str_equality_predicate` first canonicalizes
  the origin pair with `str_cancel_pair` (D088/D090). It then compares the
  first and last characters fixed by a non-empty leading/trailing literal
  segment, using the flattened origin pieces so adjacent literals are merged
  and empty literals are ignored. If both sides fix a first character and
  they differ, or both fix a last character and they differ, equality is
  impossible and the predicate becomes `BF::Const(false)`. If either side's
  boundary is unknown (an atom or concatenation starting/ending in an atom),
  no conflict is claimed. The rule is sound because equal byte strings have
  equal first and last characters whenever both sides have a fixed non-empty
  literal boundary; cancellation of shared literal/atom boundaries preserves
  equality in the free monoid and is unchanged. Everything else—opaque
  predicates, congruence/transitivity axioms, length conjunctions, the empty
  literal rule, `CUBE_CAP`, unit propagation, and linear-cube pruning—is
  unchanged. `failed` counterexample honesty (opaque predicates downgrade to
  `unknown`) is unaffected because a conflict produces a concrete `false`.
- **Precision changes:** in `str_eq_unknown`, `assumed_suffix_mismatch_eq`
  (`requires s + "!" == "abc?"`) and `assumed_concat_no_boundary_eq`
  (`requires s + "!" == t + "?"`) now report `proved`; all other unknown
  verdicts remain unchanged. `str_eq_proved` adds the two moved cases plus
  `assumed_prefix_mismatch_eq`, `assumed_both_boundary_mismatch_eq`, and
  `assumed_multichar_suffix_mismatch_eq` (84 proved total);
  `str_eq_unknown` has 12 unknown; `str_eq_failed` stays 11 failed.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `str_origin_first_char`, `str_origin_last_char`, and
  `str_origins_conflict`, and calls the conflict check at the start of
  `str_equality_predicate` after cancellation; module docs updated. No
  HIR/MIR/LLVM/interpreter/CLI changes.
- **Tests (measured 2026-12-26):** updated `tests/prove/str_eq_proved` and
  `tests/prove/str_eq_unknown` fixtures with regenerated `expected.stdout`/
  `expected.exit` (stderr empty); full gate `./scripts/ci.sh clang-19` and
  `cargo fmt --all -- --check` pass (host `clang-19` 19.1.7: 77 compiler unit
  tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove
  cases, plus all CLI suites); Clang 20/23 container legs were last
  re-measured after D068.
- **Deferred:** splitting fixed literals across unknown pieces or general
  string word-equation reasoning, variable/zero or non-linear arithmetic,
  full DPLL-style boolean search, struct/enum/`Option`/`Result` C-ABI
  mappings, owned `Str` returns on the native Rust ABI, and the existing
  language/ABI/CI/WASM deferrals.

## D099 — Proof-lite bounded DPLL fallback on the cube cap — 2026-12-26 — accepted, measured

- **Motivation:** D094/D096 simplified boolean counterexample formulas and
  pruned infeasible linear cubes before DNF expansion, but formulas whose DNF
  still exceeds `CUBE_CAP = 256` returned `unknown` even when simple
  Boolean branching would decide them. For example a conjunction of nine
  tautology clauses `(a or not a) and ... and (i or not i)` has a concrete
  `failed` counterexample (`ensures result == False` on a function returning
  that conjunction) but expands to 512 cubes.
- **Semantics and soundness:** `sat_bf` now calls `sat_bf_limited` with a
  deterministic budget (`DPLL_DEPTH_LIMIT = 16`, `DPLL_NODE_LIMIT = 256`).
  Each node propagates top-level boolean units, tries NNF/DNF with
  `CUBE_CAP`, and solves the resulting cubes with the unchanged integer
  feasibility path. If DNF exceeds the cap, the solver picks the smallest
  Boolean variable id occurring in the formula, attempts `formula AND var`,
  and then `formula AND NOT var`; any `Sat` branch decides `Sat`, both
  `Unsat` decides `Unsat`, and any unresolved branch keeps `Unknown`.
  Branching on a Boolean variable partitions the formula's models exactly, so
  `Sat`/`Unsat` results are sound; depth/node exhaustion returns `Unknown`,
  never an unsound verdict. Opaque predicates stay in the formula and the
  existing `bf_has_opaque` downgrade in `check_valid` is unchanged.
- **Precision changes:** the nine-variable tautology fixture moves from
  `unknown` to `failed`; the existing 94 prove fixtures are unchanged.
  A 25-variable variant stays `unknown` because branching exhausts the depth
  limit before DNF fits `CUBE_CAP`, demonstrating conservative budgeting.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `collect_bool_vars`, `sat_cubes`, and `sat_bf_limited`, and routes `sat_bf`
  through the bounded search; module docs updated. No front-end/HIR/MIR/
  interpreter/LLVM/CLI changes.
- **Tests (measured 2026-12-26):** two new prove fixtures
  `tests/prove/boolean_cube_cap_failed` (exit 1, `failed`) and
  `tests/prove/boolean_dpll_limit_unknown` (exit 0, `unknown`) with empty
  stderr; `str_eq_proved` stays 84 proved, `str_eq_unknown` 12 unknown,
  `str_eq_failed` 11 failed. Full gate `./scripts/ci.sh clang-19` and
  `cargo fmt --all -- --check` pass (host `clang-19` 19.1.7: 77 compiler unit
  tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 96 prove
  cases, plus all CLI suites); the Clang 20/23 container legs were
  re-measured green for this state (see `docs/ci-matrix.md`).
- **Deferred:** conflict-driven clause learning, non-chronological
  backtracking, higher budget tuning, general string word equations,
  variable/zero or non-linear arithmetic, struct/enum/`Option`/`Result`
  C-ABI mappings, owned `Str` returns on the native Rust ABI, and the
  existing language/ABI/CI/WASM deferrals.

## D100 — Scalar C-ABI `Option[Int]`/`Option[Bool]` mapping — 2026-12-26 — accepted, measured

- **Motivation:** `Option[Int]` and `Option[Bool]` are common return/parameter
  shapes for fallible bridges (`None` for absence), but the C ABI rejected all
  `Option` values. Scalar options are copy values with a fixed two-word layout,
  so they can cross the stable C boundary without allocation or ownership
  changes and without widening to other aggregates.
- **Surface and type validation:** `is_c_abi_type` accepts
  `Ty::Option(inner)` exactly when `inner` is `Int` or `Bool`. List element
  validation is factored into `is_c_abi_list_element_type` (`Int`/`Bool`/`Str`
  and nested lists only), so `List[Option[Int]]` remains rejected.
  `Option[Str]`, `Option[List[...]]`, `Option[Option[...]]`, other aggregates,
  references, and all `Option` values on the native Rust ABI remain `E0009`.
  The four `E0009` help strings now read ``supported C ABI types are `Int`,
  `Bool`, `Str`, `Option[Int]`, `Option[Bool]`, and nested `List[T]` of the
  scalar/string types``.
- **Representation:** `%T.COption = type { i64, i64 }` is emitted only when a
  C-ABI declaration/wrapper uses a scalar option. Tag `0` is `Some` and tag `1`
  is `None`; the payload slot is `i64` for `Option[Int]`, the zero-extended
  `0`/`1` `Bool` for `Option[Bool]`, and `0` for `None`. Conversion helpers
  (`emit_cabi_option_from_octo`, `emit_octo_option_from_cabi`) map between
  the internal `{i64, %T.P_key_0, %T.P_key_1}` option aggregate and
  `%T.COption`, normalizing non-zero incoming tags to `None` and normalizing
  outgoing payloads to `0` for `None`. Scalar options are copy values, so no
  drop/clone or ownership changes are needed. Extern argument/return lowering
  and C export wrappers (native and wasm32) use the conversions; wasm32 passes
  the two `i64` fields flattened and returns through a 16-byte sret slot.
- **Implementation:** `crates/compiler/src/resolve.rs` adds the scalar option
  check and list-element predicate helper, updates help text, and adds
  `resolves_c_abi_scalar_options`; `crates/compiler/src/llvm_ir.rs` emits
  `%T.COption` when used, collects scalar option extern types into the type
  registry, extends C-ABI declarations/wrappers/extern calls with option
  entries, and adds the two conversion helpers. `%T.CList`/`%T.CStr` and
  native Rust ABI behavior are unchanged.
- **Tests (measured 2026-12-26):** resolver unit test
  `resolves_c_abi_scalar_options` (positive both payloads plus
  `Option[Str]`/`List[Option[Int]]`/`Option[List[Int]]`/native Rust ABI
  rejections); updated UI `extern_types`/`export_types` help text;
  `tests/interop/input.octo` + `examples/rust_bridge/src/lib.rs` cover
  octo->Rust `Option[Int]`/`Option[Bool]` `Some`/`None` roundtrips through
  `rs_opt_inc`/`rs_opt_not`; `tests/rust_to_octo/{a.octo,b.octo,host.rs,
  expected.ll}` cover Rust->octo option conversion in both directions and
  cross-library `lib_b_opt_is_some`; `tests/wasm/{library.octo,host.mjs,
  expected.ll,expected.stdout}` cover wasm32 `wasm_opt_inc`/`wasm_opt_not`
  `Some`/`None` with 19 exports and regenerated snapshots. Full gate
  `./scripts/ci.sh clang-19` and `cargo fmt --all -- --check` pass (host
  `clang-19` 19.1.7: 78 compiler unit tests, 97 UI cases, 20 run cases, 35
  oracle cases, 19 trace cases, 96 prove cases, plus all CLI/interop/wasm
  suites); Clang 20/23 container legs were last re-measured after D099 (see
  `docs/ci-matrix.md`).
- **Deferred:** `Option[Str]`, `Option[List[...]]`, `Result` and
  struct/enum C-ABI mappings, owned `Str` returns on the native Rust ABI,
  callbacks/threads, fallible error conventions, and the existing
  language/CI/WASM deferrals.

## D101 — Affine C-ABI `Option[Str]` mapping — 2026-12-26 — accepted, measured

- **Motivation:** `Option[Str]` is the natural shape for an optional string
  argument or result across the stable C boundary, but the C ABI rejected all
  string-carrying options. Because `Str` is affine, this option is the first
  C-ABI aggregate that must transfer string ownership and the first aggregate
  larger than two machine words.
- **Surface and type validation:** `is_c_abi_type` accepts
  `Ty::Option(inner)` exactly when `inner` is `Int`, `Bool`, or `Str`. List
  element validation still allows only `Int`/`Bool`/`Str` and nested lists, so
  `List[Option[Int]]` and `List[Option[Str]]` remain rejected;
  `Option[List[...]]`, `Option[Result[...]]`, other aggregates, references,
  and all options on the native Rust ABI remain `E0009`. The four `E0009` help
  strings now include `Option[Str]`.
- **Representation and ownership:** `%T.COptionStr = type { i64, %T.CStr }` is
  emitted only when a C-ABI declaration/wrapper uses an `Option[Str]`. Tag `0`
  is `Some` and tag `1` is `None`; the payload is `%T.CStr { ptr, i64 }`
  (`ptr` is 32-bit on wasm32). The option is affine: an extern parameter moves
  the octo local, transfers an owned internal `%T.Str` buffer, and clones a
  non-owned string (literal or borrowed parameter) with `octo_str_clone`;
  bridge-returned `Some` buffers transfer into an owning `%T.Str`
  (`owned = true`) and are freed by octo's drop, while `None` normalizes the
  payload slot to `{null, 0}`. Export `"C"` wrappers take parameter ownership
  into octo (octo frees the buffer at scope exit) and return caller-owned
  buffers (non-owned internal strings are cloned), which hosts free with
  `octo_free`. Borrow/move checking and lowering reuse the existing D036
  list-ownership treatment rather than introducing a new MIR path; the
  interpreter/proof boundary is unchanged (extern calls trap in the
  interpreter and are out of proof-lite).
- **ABI lowering:** On the native SysV ABI the 24-byte aggregate crosses by
  memory: extern declarations and C export wrappers use a hidden
  `ptr sret(%T.COptionStr) align 8` return parameter and
  `ptr byval(%T.COptionStr) align 8` parameters, and extern call arguments
  use stack slots allocated once in the function entry. The wasm32 target
  keeps the existing default aggregate lowering for C exports: flattened
  `(i64 tag, i32 ptr, i64 len)` parameters and a 24-byte sret return with the
  `%T.CStr` element at offset 8.
- **Implementation:** `crates/compiler/src/resolve.rs` extends
  `is_c_abi_type`, the help text, and `resolves_c_abi_scalar_options`;
  `crates/compiler/src/borrow.rs` and `crates/compiler/src/lower.rs` treat
  `Option[Str]` extern arguments as ownership-transferring; `llvm_ir.rs` adds
  `is_c_abi_scalar_option_type`/`is_c_abi_str_option_type`/
  `cabi_option_llvm`, emits `%T.COptionStr`, adds
  `emit_cabi_str_option_from_octo`/`emit_octo_str_option_from_cabi`, and
  wires sret/byval declarations, call slots, and export wrappers by target.
  `examples/rust_bridge/src/lib.rs` adds the `OctoOptionStr` ABI struct with
  `rs_opt_str_len`/`rs_opt_str_wrap`.
- **Tests (measured 2026-12-26):** resolver unit test
  `resolves_c_abi_scalar_options` (positive `Option[Str]` plus
  `Option[Result[Int, Str]]`/`List[Option[Int]]`/`Option[List[Int]]`/native
  Rust ABI rejections); updated UI `extern_types`/`export_types` help text;
  `tests/interop/input.octo` covers literal/non-owned and owned string
  options plus `None` through `rs_opt_str_len`/`rs_opt_str_wrap`;
  `tests/rust_to_octo/{a.octo,b.octo,host.rs,expected.ll}` cover Rust->octo
  `Option[Str]` parameters/returns, literals, empty strings, and `None` with
  leak-checked frees; `tests/wasm/{library.octo,host.mjs,expected.ll,
  expected.stdout}` cover wasm32 `Option[Str]` `Some`/`None` and literal
  returns (22 C exports). Snapshots regenerated. Full gate
  `./scripts/ci.sh clang-19` and `cargo fmt --all -- --check` pass (host
  `clang-19` 19.1.7: 78 compiler unit tests, 97 UI cases, 20 run cases, 35
  oracle cases, 19 trace cases, 96 prove cases, plus all CLI/interop/wasm
  suites); Clang 20/23 container legs were last re-measured after D099.
- **Deferred:** `Option[List[...]]`, nested options, `Result`/struct/enum
  C-ABI mappings, options on the native Rust ABI, owned `Str` returns on the
  native ABI, fallible error conventions, and the existing language/ABI/CI/
  WASM deferrals.

## D102 — Affine C-ABI `Option[List[T]]` mapping — 2026-12-26 — accepted, measured

- **Motivation:** optional lists are a common bridge shape (an optional
  argument or a missing result), and extending the affine option model to
  `Option[List[T]]` covers lists of every already-supported C-ABI element type
  without adding a separate ABI type per element.
- **Surface and type validation:** `is_c_abi_type` accepts
  `Ty::Option(inner)` when `inner` is `Int`, `Bool`, `Str`, or a `List` over
  supported list elements (`Int`/`Bool`/`Str` and recursively nested lists).
  List elements still never include options, so `List[Option[...]]` and
  `Option[List[Option[...]]]` remain rejected; `Option[Option[...]]`,
  `Option[Result[...]]`, aggregates, references, and all options on the
  native Rust ABI remain `E0009`. The four `E0009` help strings now include
  `Option[List[T]]`.
- **Representation and ownership:** `%T.COptionList = type { i64, %T.CList }`
  is emitted only when used (and pulls in `%T.CList`). Tag `0` is `Some` and
  tag `1` is `None`. The affine option transfers list ownership recursively
  through the existing D036/D095/D097 list conversion: an octo->Rust
  parameter moves the local and transfers owned buffers/clones non-owned
  strings before the bridge frees the list; a bridge-returned `Some` list
  moves into an owning octo list while `None` normalizes the payload to a
  null list; Rust->octo export parameters take ownership into octo and
  exported `Some` returns are caller-owned with non-owned strings cloned.
  Empty `Some` lists convert through the existing zero-size list path.
- **ABI lowering:** Native SysV uses hidden `ptr sret(%T.COptionList) align 8`
  returns and `ptr byval(%T.COptionList) align 8` parameters (the shared
  entry-allocated call-slot path now records the exact option aggregate type,
  so `Option[Str]` and `Option[List[T]]` can mix in one function). The wasm32
  target keeps flattened `(i64 tag, i32 ptr, i64 len)` parameters and a
  24-byte sret return with the `%T.CList` element at offset 8.
- **Implementation:** `crates/compiler/src/resolve.rs` updates
  `is_c_abi_type`, help text, and `resolves_c_abi_scalar_options`;
  `crates/compiler/src/borrow.rs` and `crates/compiler/src/lower.rs` treat
  `Option[List[...]]` extern arguments as ownership-transferring;
  `crates/compiler/src/llvm_ir.rs` adds `is_c_abi_list_option_type`/
  `is_c_abi_large_option_type`, emits `%T.COptionList`, adds
  `emit_cabi_list_option_from_octo`/
  `emit_octo_list_option_from_cabi` (tracking the current LLVM block for
  conversion-loop phis), and generalizes large-option `sret`/`byval`/slot
  handling. `examples/rust_bridge/src/lib.rs` adds `OctoOptionList`,
  `rs_opt_list_sum`, and `rs_opt_list_double`.
- **Tests (measured 2026-12-26):** resolver unit test
  `resolves_c_abi_scalar_options` (positive `Option[List[Int]]`/
  `Option[List[Str]]` plus `Option[Option[Int]]`/`Option[List[Option[Int]]]`
  rejections); updated UI help text; octo->Rust `Option[List[Int]]`
  sum/double/empty/`None` through `rs_opt_list_*`;
  `tests/rust_to_octo/{a.octo,b.octo,host.rs,expected.ll}` cover
  `Option[List[Int]]` and `Option[List[Str]]` parameters/returns,
  empty/`None` cases, and cross-library `lib_b_opt_list_is_some` with
  leak-checked frees; `tests/wasm/{library.octo,host.mjs,expected.ll,
  expected.stdout}` cover wasm32 `Option[List[Int]]` and
  `Option[List[Str]]` sum/make/none/len (26 C exports). Snapshots regenerated.
  Full gate `./scripts/ci.sh clang-19` and `cargo fmt --all -- --check` pass
  (host `clang-19` 19.1.7: 78 compiler unit tests, 97 UI cases, 20 run cases,
  35 oracle cases, 19 trace cases, 96 prove cases, plus all CLI/interop/wasm
  suites); Clang 20/23 container legs were last re-measured after D099.
- **Deferred:** nested options, `Result`/struct/enum C-ABI mappings, options
  on the native Rust ABI, owned `Str` returns on the native ABI, fallible
  error conventions, and the existing language/ABI/CI/WASM deferrals.

## D103 — Scalar C-ABI `Result[ok, err]` mapping — 2026-12-26 — accepted, measured

- **Motivation:** fallible C boundaries need an explicit success/error value
  rather than sentinel payloads, and scalar `Result[ok, err]` covers the
  common status-plus-value case without introducing affine payload ownership
  or aggregate ABI rules.
- **Surface and type validation:** `is_c_abi_type` accepts
  `Ty::Result(ok, err)` only when both payloads are `Int` or `Bool`.
  `Result[Int, Str]`, `Result[Str, Int]`, `List[Result[...]]`,
  `Option[Result[...]]`, aggregates, references, and all `Result` types on
  the native Rust ABI remain `E0009`. The four `E0009` help strings now
  include `Result[T, E]` with `Int`/`Bool` payloads.
- **Representation and ownership:** `%T.CResult = type { i64, i64 }` is
  emitted only when used. Tag `0` is `Ok` and tag `1` is `Err`; the payload
  slot holds the active variant's `Int` or zero-extended `Bool` payload
  (`0`/`1`). Both payloads are copy values, so `Result[ok, err]` is a copy
  type under the existing ownership rules: no borrow, move-flag, drop, or
  clone changes apply. Non-zero incoming tags normalize to `Err`; `Bool`
  payloads normalize to `i1` on conversion back into octo.
- **ABI lowering:** The 16-byte aggregate behaves like D100 scalar `Option`:
  native SysV passes/returns `%T.CResult` directly (no `sret`/`byval`), and
  wasm32 flattens `(i64 tag, i64 payload)` parameters with a 16-byte sret
  return. Conversion applies to extern calls, C export wrappers, and wasm32
  C exports.
- **Implementation:** `crates/compiler/src/resolve.rs` updates
  `is_c_abi_type`, help text, and adds unit test
  `resolves_c_abi_scalar_results`; `crates/compiler/src/llvm_ir.rs` adds
  `is_c_abi_scalar_result_type`, emits `%T.CResult`, adds
  `emit_cabi_result_from_octo`/`emit_octo_result_from_cabi`, and wires
  `Ty::Result` through extern declarations/calls, C export wrappers, and type
  collection. `examples/rust_bridge/src/lib.rs` adds `OctoResult`,
  `rs_result_inc`, `rs_result_not`, and `rs_result_swap`.
- **Tests (measured 2026-12-26):** resolver unit test
  `resolves_c_abi_scalar_results` (positive `Result[Int, Int]`/
  `Result[Bool, Bool]`/`Result[Int, Bool]` plus non-scalar payload,
  list/option element, and native Rust ABI rejections); updated UI
  `extern_types`/`export_types` help text; octo->Rust
  `Result[Int, Int]`/`Result[Bool, Bool]` increment/flip/swap roundtrips
  through `rs_result_*`; `tests/rust_to_octo/{a.octo,b.octo,host.rs,
  expected.ll}` cover `Result[Int, Int]`, mixed `Result[Int, Bool]`, and
  `Result[Bool, Bool]` parameters/returns with Bool payload normalization;
  `tests/wasm/{library.octo,host.mjs,expected.ll,expected.stdout}` cover
  wasm32 `Result[Int, Int]`/`Result[Int, Bool]`/`Result[Bool, Bool]`
  (29 C exports). Snapshots regenerated. Full gate
  `./scripts/ci.sh clang-19` and `cargo fmt --all -- --check` pass (host
  `clang-19` 19.1.7: 79 compiler unit tests, 97 UI cases, 20 run cases, 35
  oracle cases, 19 trace cases, 96 prove cases, plus all CLI/interop/wasm
  suites); Clang 20/23 container legs were last re-measured after D099.
- **Deferred:** non-scalar `Result` payloads, `Result` list/option elements,
  `Result` on the native Rust ABI, struct/enum C-ABI mappings, nested options,
  owned `Str` returns on the native ABI, fallible error conventions, and the
  existing language/ABI/CI/WASM deferrals.

## D104 — Affine C-ABI `Result[Str, Str]` mapping — 2026-12-26 — accepted, measured

- **Motivation:** a fallible C boundary often returns either an owned success
  string or an owned error string (for example a value or an error message).
  Extending the scalar `Result` mapping with the affine `Result[Str, Str]`
  shape covers that case without introducing heterogeneous payload layouts or
  list/option element changes.
- **Surface and type validation:** `is_c_abi_type` accepts
  `Ty::Result(ok, err)` when both payloads are `Int`/`Bool` (D103) or both are
  `Str` (D104). `Result[Str, Int]`, `Result[Int, Str]`, `Result[Str, Bool]`,
  `List[Result[...]]`, `Option[Result[...]]`, aggregates, references, and all
  `Result` types on the native Rust ABI remain `E0009`. The four `E0009` help
  strings now include `Result[Str, Str]`.
- **Representation and ownership:** `%T.CResultStr = type { i64, %T.CStr }` is
  emitted only when used. Tag `0` is `Ok` and tag `1` is `Err`; the `%T.CStr`
  payload holds the active variant's string buffer and transfers ownership in
  both directions like D101 `Option[Str]`: an octo->Rust argument moves the
  local, transfers an owned buffer, or clones a non-owned string
  (literal/borrowed) with `octo_str_clone`; a bridge-returned result's active
  buffer becomes an owning octo `Str` and the inactive payload normalizes to
  an empty non-owned string; a Rust->octo export parameter transfers its
  buffer to octo; an exported result return is caller-owned with non-owned
  strings cloned. Inactive payloads are never dropped (the drop helper is
  tag-directed).
- **ABI lowering:** Native SysV uses hidden `ptr sret(%T.CResultStr) align 8`
  returns and `ptr byval(%T.CResultStr) align 8` parameters through the shared
  large-aggregate call-slot path (so `Result[Str, Str]` and the D101/D102
  options can mix in one function). The wasm32 target keeps flattened
  `(i64 tag, i32 ptr, i64 len)` parameters and a 24-byte sret return with the
  `%T.CStr` payload at offset 8.
- **Implementation:** `crates/compiler/src/resolve.rs` updates
  `is_c_abi_type`, help text, and adds unit test
  `resolves_c_abi_string_results`; `crates/compiler/src/borrow.rs` and
  `crates/compiler/src/lower.rs` treat `Result[Str, Str]` extern arguments as
  ownership-transferring; `crates/compiler/src/llvm_ir.rs` adds
  `is_c_abi_str_result_type`/`is_c_abi_large_result_type`/
  `is_c_abi_result_type`/`cabi_result_llvm`/`cabi_large_value_llvm`, emits
  `%T.CResultStr`, adds `emit_cabi_str_result_from_octo`/
  `emit_octo_str_result_from_cabi`, and generalizes native large-aggregate
  `sret`/`byval` handling and slot preallocation. `examples/rust_bridge/src/
  lib.rs` adds `OctoResultStr`, `rs_resstr_len`, and `rs_resstr_wrap`.
- **Tests (measured 2026-12-26):** resolver unit test
  `resolves_c_abi_string_results` (positive `Result[Str, Str]` plus
  mixed-payload, list/option element, and native Rust ABI rejections); updated
  UI `extern_types`/`export_types` help text; octo->Rust `Result[Str, Str]`
  len/wrap/literal/owned/`Ok`/`Err` roundtrips through `rs_resstr_*`;
  `tests/rust_to_octo/{a.octo,b.octo,host.rs,expected.ll}` cover
  `Result[Str, Str]` wrap/len/flip parameters and returns with leak-checked
  frees; `tests/wasm/{library.octo,host.mjs,expected.ll,expected.stdout}`
  cover wasm32 `Result[Str, Str]` len/wrap/empty/flip (32 C exports).
  Snapshots regenerated. Full gate `./scripts/ci.sh clang-19` and
  `cargo fmt --all -- --check` pass (host `clang-19` 19.1.7: 80 compiler unit
  tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 96 prove
  cases, plus all CLI/interop/wasm suites); Clang 20/23 container legs were
  last re-measured after D099.
- **Deferred:** mixed scalar/string `Result` payloads, `Result` list/option
  elements, `Result` on the native Rust ABI, struct/enum C-ABI mappings,
  nested options, owned `Str` returns on the native ABI, fallible error
  conventions, and the existing language/ABI/CI/WASM deferrals.

## D105 — Repository development tool `octo-dev` — 2026-12-26 — accepted, measured

- **Motivation:** the craftkit survey showed that repository-side meta tooling
  cuts machine time by removing hand-maintained invariants, while keeping
  handwritten Rust and fixtures readable. Octo has exact IR/diagnostic
  snapshots, derived fixture/export counts, and documentation cross-references
  that were previously refreshed by hand and could drift silently.
- **Surface:** a new std-only workspace member `crates/devtool` builds the
  binary `octo-dev` with `refresh [--check]`,
  `counts [--check|--write]`, and `audit`; `-h/--help` prints usage and usage
  errors exit 2. It adds no dependencies (`std` + `octo-compiler` only), no
  public `octo` CLI flags, and no language syntax. It reads the repository
  and compiler library directly; `find_root` walks up for the workspace root.
- **`refresh`:** regenerates UI `expected.ll` via `emit_ll`, UI
  `expected.stderr` via `compile_to_mir(...).render()`, and the library/wasm
  snapshots for `tests/rust_to_octo/expected.ll`,
  `tests/wasm/expected.ll`, `tests/rust_native/expected.ll`, and
  `tests/rust_native/extern_expected.ll`. `--check` writes nothing, prints
  `stale <path>` for each mismatch, and exits 1.
- **`counts`:** derives compiler unit tests (lines starting with `#[test]`
  under `crates/compiler/src`), UI/run/oracle/trace/prove case counts
  (directories with `input.octo`), and wasm C exports (lines starting with
  `export "C" def ` in `tests/wasm/library.octo`), then prints
  `name: count` lines. `--write` replaces the block between
  `<!-- octo-dev counts begin -->` and `<!-- octo-dev counts end -->` in
  `docs/handover.md`; `--check` fails if the block is stale. The two flags
  are mutually exclusive.
- **`audit`:** checks `docs/decisions.md` headings are
  `## DNNN — title — date — status`, bodies are non-empty, ids are unique and
  form a contiguous `D001..=DNNN` range (file order is not enforced because
  D051/D052 were backfilled after D053), and every `DNNN` reference in the
  canonical docs names a known id; `D001–DNNN` ranges and `current DNNN
  suite` markers must name the latest decision; referenced `ENNNN`
  diagnostic codes must exist in `crates/compiler/src/diag.rs`; UI cases have
  `input.octo` and exactly one of `expected.ll`/`expected.stderr`; run,
  oracle, trace, and prove cases have `input.octo` and `expected.exit`;
  known snapshot files exist; and the handover counts block is fresh.
  Diagnostic-code scanning covers AGENTS/README/design/handover/plan/ci-matrix
  (decisions.md mentions historical `E0152` from a Rust panic-language note).
- **Implementation:** `Cargo.toml` adds `crates/devtool`;
  `crates/devtool/{Cargo.toml,src/lib.rs,src/main.rs}` contain the logic and
  CLI; `crates/devtool/tests/devtool.rs` covers clean audit/counts-check,
  derived counts, fresh snapshots, and usage errors.
- **Tests (measured 2026-12-26):** 2 `octo-dev` unit tests and 4 integration
  tests; full gate `./scripts/ci.sh clang-19` and
  `cargo fmt --all -- --check` pass with 80 compiler unit tests, 97 UI cases,
  20 run cases, 35 oracle cases, 19 trace cases, 96 prove cases, plus all CLI
  suites; Clang 20/23 container legs were last re-measured after D099.
- **Deferred:** fixture scaffolding, automatic commit integration, rewriting
  historical decision order, public-CLI documentation checks for `octo`,
  scanning `docs/decisions.md` for error codes with an explicit allowlist, and
  cross-checking test names or golden outputs beyond snapshot refresh.

## D106 — Generics and meta-programming current state and forward engineering — 2026-12-26 — accepted

- **Motivation:** the language survey found that generics are limited to
  built-in `List[T]`/`Option[T]`/`Result[T, E]` and that language-level
  meta-programming has no design yet. Both should be tracked explicitly so
  current implementation work prepares for generics and avoids wasted
  effort, without pretending generic or meta features already exist.
- **Current state (measured by source survey, not a code change):**
  - The parser accepts generic-shaped type annotations (`TypeAnnKind::
    Generic`) for any name/argument list (`crates/compiler/src/ast.rs`,
    `parser.rs`), but `Ty` is a closed enum with only `List`, `Option`,
    `Result`, `Struct`, and `Enum` (`crates/compiler/src/hir.rs`).
  - `resolve_type_ann` accepts only the three built-in generic names with
    fixed arity; applying arguments to a user struct/enum reports
    “type `X` does not take type arguments” with the hint
    “user-defined generic types are not supported yet”; unknown generic
    names are rejected (`crates/compiler/src/resolve.rs`). There are no
    type parameters on declarations, no bounds/traits, no type-variable
    substitution, and no monomorphization pass. Concrete built-in
    instantiations work through ownership, interpreter, LLVM, proof-lite, and
    supported ABI paths; that support is special-cased, not a general generic
    system. No dedicated UI/resolver fixture currently locks the generic
    rejection/arity diagnostics.
  - Language-level meta-programming (macros, `comptime`/const evaluation,
    reflection, derives, syntax extensions) is absent and listed as a
    prototype non-goal; there is no recorded decision proposing such a
    feature. The D105 `octo-dev` tool is repository-side development
    tooling, not user meta-programming. `docs/research-notes.md` has no
    craftkit/meta section; D105 is the recorded outcome of that survey.
  - Canonical status references: design §3.2 and §8/§9, D011, plan D106
    future-goals section, and handover D106 status section.
- **Future goal:** user-defined generics with monomorphization remains the
  intended direction, but is unscheduled and requires its own decision covering:
  declaration syntax/type parameters (structs, enums, functions, methods,
  associated functions), trait/bound policy (traits remain out of scope
  unless decided), monomorphization timing/recursion/depth limits,
  ownership/drop/move/operator/method behavior after substitution,
  interpreter/proof-lite behavior, and C/native ABI rules (likely only
  concrete monomorphized signatures, or explicit rejection). Language-level
  meta-programming is not committed; any macro/comptime/reflection/derive
  design needs a new explicit decision. Repository-side tooling remains the
  preferred way to automate development meta-work for now.
- **Forward-engineering guardrails (to avoid wasted effort):**
  - Centralize type-shape and ABI classification. When touching a type or
    ABI slice, prefer extending shared `Ty` helpers or a single
    classification table over adding another scattered `match` on
    `List`/`Option`/`Result`; keep it easy to add a type-variable case and a
    substitution visitor later. The current duplicated ABI predicates in
    `resolve.rs`/`llvm_ir.rs` are the first consolidation candidate when
    that path is next changed.
  - Keep built-in generic recursion behind helpers (display, copy/affine,
    type traversal, element/payload classification) so user generics can
    reuse them rather than duplicating per-stage logic.
  - Keep stage boundaries: parser/AST carries generic-shaped syntax; resolver
    owns semantic typing; LLVM/interpreter/proof-lite consume typed
    concrete types. Do not add generic or macro logic to backend/interpreter
    code.
  - Treat diagnostics as API: add a UI/resolver fixture for generic
    rejection and arity messages before or with the next type-system slice;
    avoid growing ad hoc hint strings without coverage.
  - Do not add macro-like hidden source rewriting, ad hoc code generation
    hooks, or user-extensible syntax to ordinary language features; use
    explicit compiler stages and `octo-dev` (`refresh`, `counts`, `audit`)
    for repository automation.
  - When generic slices start, require stage-appropriate tests (resolver
    units, UI diagnostics, run/oracle/trace, IR snapshots, proof-lite, ABI
    rejection/acceptance) and record a new decision before implementation.
- **Deferred:** the generic design decision and implementation itself,
  trait/bound policy, meta-programming policy, type/ABI classification
  consolidation, and the generic rejection fixture.

## D107 — Post-M4 direction: LLVM IR substrate, modules/generics, and gated staged metaprogramming — 2026-12-26 — accepted

- **Motivation:** review the three captured meta-programming surveys (Tern,
  ax, LNSL; `docs/meta-survey-*.md`), the D106 state and guardrails, and the
  LLVM backend architectures of GHC, Zig, and Rust to choose the direction
  after M4.
- **Review evidence:**
  - The surveys optimize total LLM/source cost rather than characters and
    converge on one language with staged/typed compile-time evaluation over
    typed syntax or AST values, hygiene, deterministic/budgeted execution,
    inspectable expansions, and measurement before expanding the surface.
    Tern and ax favor readable familiar tokens plus derive/reflection; LNSL
    adds structural/delta edits, a canonical semantic graph, and an LLM
    context interface. None is adopted here as syntax or semantics.
  - Octo baseline: `crates/compiler/src/llvm_ir.rs` is a 3,983-line direct
    string emitter (`emit_mode`/`Codegen`) with duplicated C-ABI predicates;
    there is no typed LLVM IR model, Clang version/feature gate, module
    boundary, or DWARF debug-info layer. Existing strengths to preserve are
    the canonical pipeline, structured MIR plus `Check`s, interpreter/native
    parity, exact textual-IR snapshots, canonical formatter, honest
    proof-lite verdicts, and `octo-dev`.
  - LLVM backends: GHC models LLVM as typed `GHC.Llvm.Syntax` printed by
    `GHC.Llvm.Ppr`, with explicit supported-version bounds
    (`GHC.CmmToLlvm.Version*`) and symbol mangling; Zig has a typed
    `std.zig.llvm.Builder`, target feature/legalization decisions, and a
    per-function `FuncGen` with explicit value/block/loop tables plus LLVM
    C-API target-machine emission; Rust separates backend-agnostic
    `rustc_codegen_ssa` from `rustc_codegen_llvm` with explicit type/ABI/
    builder/declaration/debuginfo modules. Offline `ontology-anything`
    extraction of Rust's two codegen crates (partial because markdown prose
    was skipped; 2,345 entities/3,993 relations and 2,139/3,721) concentrated
    call fan-in around builder/type/ABI/debug helpers; GHC `.hs` and Zig
    `.zig` are outside the offline ontology parser, so those were reviewed
    directly from source. No reference code is copied.
- **Direction (D107):**
  1. Keep the single textual LLVM backend and external Clang driver; do not
     adopt LLVM C API bindings, a JIT, or a second backend. The immediate
     enabling slice is a typed textual LLVM IR module/builder layer inside
     `octo-compiler` (module/type/function/block/instruction/value/linkage/
     attribute model printed to text), separate MIR-to-backend lowering from
     IR printing, a Clang/LLVM version/feature table validated across the
     existing 19/20/23 matrix, and one type/ABI classification/naming path
     per D106. Preserve existing IR semantics/snapshots; no public CLI change
     in the refactor.
  2. After that substrate, the next language-scale work order is: (a) named
     modules/separate compilation with stable symbol identity/mangling,
     visibility/imports, and module object caching; (b) user-defined
     generics with monomorphization under D106. Each needs its own decision
     before implementation: module work must settle namespaces/visibility,
     cross-module linkage and ABI, and cache keys; generic work must settle
     inference, substitution/ownership/operator behavior, monomorphization
     limits/naming, interpreter/proof-lite behavior, and ABI policy.
  3. Track language-level meta-programming as a gated future direction, not a
     permanent blanket non-goal and not an implemented feature: no meta
     syntax/evaluator is authorized by D107. Any proposal must first have the
     module/stable-identity substrate and record a new decision; implementation
     must start with a deterministic, budgeted, capability-limited evaluator
     over a restricted typed subset, typed syntax values with hygiene and
     provenance, and inspectable expansions/caching. Explore in levels: pure
     compile-time values/types, then reflection/derive, then typed
     quote/splice, then delimited syntax blocks (the last remains deferred).
     No textual macro substitution, Rust proc-macro/second dialect, or hidden
     codegen hook.
  4. Before adopting token-compression, delta-editing/CSG, transformation
     algebra, or an LCI-style public context interface, measure real total
     token cost (generation + context + correction), first-pass correctness,
     and repair cost on a documented task corpus; record the measurement in
     `docs/benchmarks.md` or a dated research note. Repository-side automation
     stays in `octo-dev`; public `octo` flags are added only when
     implemented and never listed in `--help` as placeholders. Delta-native
     editing, stable semantic IDs, rewrite rules, and aggressive syntax
     compression are deferred, not adopted.
  5. Keep existing non-goals: no multiple backends/JIT/C99 path, no proof
     assistant/dependent types/verified backend/self-hosting, no general C FFI
     widening (existing D016–D104 boundaries stay), and no query engine/salsa
     dependency or full incremental compiler until module work justifies it.
- **Canonical homes / next action:** roadmap in `docs/plan.md`, backend/design
  direction in `docs/design.md` §5/§8, external review in
  `docs/research-notes.md`, current state in `docs/handover.md`. This decision
  is a docs-only direction record; implementation starts with a separately
  recorded slice and tests.
- **Deferred:** typed IR model/builder implementation, Clang version/feature
  table, module system, module object cache, user generics, compile-time
  evaluator/meta levels, token/delta/LCI experiments, and all associated
  syntax/CLI decisions.

## D108 — Typed textual LLVM IR substrate and Clang feature gate — 2026-12-26 — accepted

- **Motivation:** implement the first D107 slice without adding a second
  backend or changing language semantics: separate MIR-to-backend lowering
  from textual IR printing, centralize the C/Rust ABI classification shared
  by resolver and emitter, and gate supported Clang/LLVM versions explicitly.
- **Typed textual IR model (new `llvm_ir/ir.rs`):** defines typed `Module`,
  `NamedType`, `Type` (`Void`/`I1`/`I8`/`I32`/`I64`/`Ptr`/named/struct/array),
  `Value`, `Linkage`, `RetType`, `Param`/`ParamKind`, `CallArg`/`CallArgKind`,
  `FunctionAttr`, `Const`, `Global`, `Declaration`, `Instruction`
  (`Alloca`/`Load`/`Store`/`Binary`/`Icmp`/`Call`/`Ret`/`Br`/`CondBr`/`Phi`/
  `ExtractValue`/`InsertValue`/`Gep`/`Select`/`Zext`/`PtrToInt`/
  `Unreachable`), `Block`, and `Function`. Its printer is the only writer of
  module headers, type definitions, declarations, globals, function bodies,
  and the executable `@main` wrapper. `llvm_ir.rs` keeps MIR lowering and
  builds model values; it no longer emits raw instruction text.
- **Centralized ABI classification (`abi.rs`):** `CAbiClass` and the
  C/Rust ABI predicates used by the resolver and emitter live in one module
  (D106/D107 consolidation); resolver and `llvm_ir.rs` import them instead
  of duplicating predicates.
- **Clang/LLVM version and feature gate (`llvm_version.rs`):** parses
  `clang --version`, enforces the measured supported range `[19.0.0,
  24.0.0)` (Clang 19/20/23 matrix; exclusive upper bound), and validates the
  required textual-IR features (opaque pointers, `wasm-export-name`,
  `@llvm.used` appending global). `driver.rs` rejects unparseable or
  unsupported Clang versions and failed feature checks before compiling.
- **Snapshot policy:** all existing snapshots stay byte-identical except two
  intentional canonicalizations (`tests/ui/ir_m2`, `tests/ui/ir_enum_methods`)
  where an empty payload struct now prints `{}` instead of `{  }` (matching
  the existing option payload spelling); goldens were refreshed with
  `octo-dev refresh`. No public CLI change.
- **Tests/verification:** IR model/printer unit tests cover types, values,
  attribute spelling, globals, instructions, functions, and module section
  layout; version parser/gate unit tests cover supported/unsupported and
  malformed versions; ABI unit tests cover accepted and rejected C/Rust ABI
  shapes. `octo-dev audit`, `counts --check`, `refresh --check`, and
  `./scripts/ci.sh clang-19` pass on the host. After installing `clang-20`
  20.1.8 and `clang-23` 23.1.9 plus `lld-20`/`lld-23` from `apt.llvm.org/focal`
  on the host, `./scripts/ci.sh clang-20 clang-23` also passed both full
  workspace legs (measured after D108). Compile-loop timing is appended to
  `docs/benchmarks.md` (no budget enforced).
- **Not changed / deferred:** named modules/separate compilation and module
  object cache, user-defined generics/monomorphization, and gated staged
  meta-programming still require their own decisions (D109+). No LLVM C API
  bindings, JIT, Cranelift, C99 backend, WASI, or new public CLI flag was
  added.

## D109 — Named modules, explicit `pub` visibility, and stable symbol mangling — 2026-12-26 — accepted

- **Motivation:** implement the first named-module slice from D107 without
  adding separate compilation/module object caching yet: give each file a
  module identity, make cross-module visibility explicit, and stabilize
  internal LLVM symbol names so later separate compilation can key on them.
- **Module identity (new):**
  - A file may begin with `module <name>` as its first top-level item;
    otherwise the module name is the file stem. Names are ASCII identifiers,
    must be unique across the loaded program, and `prelude` is reserved for
    the embedded prelude (`E0008` for duplicate/reserved/invalid stem names).
  - The entry file is loaded first and is the entry module; imported files are
    loaded once by normalized relative path in depth-first import order (cycle,
    missing-file, absolute/empty-path diagnostics stay `E0008`).
  - The embedded prelude is the module `prelude` and declares `pub def min`,
    `max`, and `abs`.
- **Visibility and imports (new):**
  - `pub` is accepted before top-level `def`, `struct`, and `enum` (including
    `pub def Type.method` / associated declarations). `export` is independent
    host-ABI visibility and does not make an octo name importable. `pub` is
    rejected on other top-level forms (`E0001`).
  - `import "path.octo"` / `import prelude` brings only the `pub` top-level
    functions, structs, and enums of the directly imported module into the
    importing module's scope; imports are not transitive. Private declarations
    are simply absent (existing unknown function/type/method `E0003`
    diagnostics). Imported names that collide with a local, extern, or another
    imported name are `E0008` at the conflicting import.
  - User type names remain program-global (a documented prototype limitation
    of `Ty::Struct(String)`/`Ty::Enum(String)`): duplicate user type names
    across modules are `E0003`. Within a module, top-level function, struct,
    enum, and extern names are unique. Methods/associated functions must be
    declared in the module that defines the owner type, and a public method
    requires a public owner type (`E0003`).
  - Public functions/methods, public struct fields, and public enum payloads
    may not expose a private user type (`E0003`). Non-user built-in types and
    imported public types are unrestricted.
  - `main` and `test "name":` blocks are allowed only in the entry module
    (`main` `E0003`; imported tests `E0008`). `extern` declarations remain
    program-global, unique across the program, and callable from every module.
    `export` symbol names must be unique program-wide (`E0003`).
- **Stable symbols (new):**
  - Entry-module functions keep the historical `octo_fn_<name>` symbol
    (including synthetic `main` and test functions). Non-entry module
    functions mangle to `octo_fn_m<len>_<module>_<name>` (method names keep
    their `Type.method` dot), and any program-wide symbol collision is `E0003`.
  - HIR/MIR `Function` carries `module` and `symbol`; the LLVM emitter defines
    and calls internal functions through `symbol`. `export` wrappers keep the
    unmangled external symbol (`@name`) and call the internal `symbol`.
    Interpreter trace, proof-lite reports, and check/contract text keep the
    source function name.
- **Compatibility / snapshots:** single-file programs (with or without a
  module header) keep historical entry-module symbols and existing IR
  snapshots byte-identical. Imported fixtures now mark imported helpers `pub`;
  new tests cover module headers, visibility, conflicts, non-transitive
  imports, private methods/types, duplicate module/type names, foreign method
  declarations, stable mangling in an exact IR snapshot, and native execution
  across modules with same-named private helpers; parser and formatter tests
  cover `module` and `pub`.
- **Verification (measured after implementation):** `cargo test -p
  octo-compiler` passes 92 unit tests; `octo-dev audit`, `counts --check`,
  and `refresh --check` are clean; `./scripts/ci.sh clang-19` and
  `./scripts/ci.sh clang-20 clang-23` pass all three full workspace legs on
  the Ubuntu 20.04 host with 92 compiler unit tests, 106 UI cases, 21 run
  cases, oracle 35, trace 19, prove 96, and all CLI/interop/wasm/devtool
  suites (`docs/ci-matrix.md`).
- **Not changed / deferred:** no separate compilation, per-module object cache,
  qualified `module.name` call syntax, re-exports/globs/aliases, field-level
  visibility, or relaxed program-global type names. Separate compilation and
  module object caching require a later decision (D110+). Separate backends,
  LLVM C API bindings, JIT, generics, and meta-programming remain out of
  scope.

## D110 — Separate compilation and module object caching for native executables — 2026-12-26 — accepted

- **Motivation:** implement the remaining D107 module slice on top of D109's
  stable module symbols without changing single-file IR snapshots or the
  existing D030 executable cache contract.
- **Scope and compatibility (new):**
  - Separate compilation applies only to native executable `build`/`run` of
    programs with more than one code-bearing module (the embedded prelude
    counts when imported). Single-module programs, `emit`, `--library`,
    `wasm32-unknown-unknown`, and `--rust-crate` keep the whole-program
    `emit_ll` path and existing single-object behavior unchanged.
  - `--link` native executable builds still bypass the executable cache
    (D030); multi-module linked builds compile fresh module objects and link
    them without storing cache entries.
- **Per-module IR (`llvm_ir::emit_module` / `emit_modules`):**
  - Emit one native executable IR text per code-bearing module in stable
    first-appearance order (MIR function order; the entry module is first).
  - Each module IR contains the program's type definitions, runtime and
    extern declarations, private string/trap globals, internal
    `octo_drop_*`/`octo_clone_*` helpers, and only the MIR functions and
    export wrappers owned by that module. Functions from other modules are
    declared with their stable `module`-qualified symbols and matching
    signature; `@main` is emitted only in the entry module and calls
    `octo_fn_main`.
  - Internal helpers are emitted `internal` in scoped module IR (duplicated
    per object) and private constants stay `private`, so object-local
    symbols do not collide while cross-module function symbols resolve at
    link time. Cross-module declarations are emitted through the typed IR
    `Module::octo_declarations` model.
- **Driver and cache (new):**
  - Module objects compile with the existing `-O0 -g` development flags via
    `clang -c` and cache atomically as `obj-<digest>` under the D030 cache
    root. The object key covers the module object cache format, that
    module's textual IR, Clang path/`--version`, and compile flags; it does
    not include runtime identity because objects only reference runtime
    symbols.
  - Multi-module executables cache atomically as `exe-<digest>` keyed by the
    module executable cache format, ordered `(module name, IR)` pairs, Clang
    path/version, runtime identity, and compile flags. A changed entry module
    therefore relinks using cached unchanged-module objects while compiling
    only the changed module; a warm build/run still invokes Clang only for
    `--version`.
  - `OCTO_CACHE`, `OCTO_CACHE_DIR`, and the D030 cache-root resolution
    govern both module objects and module executables; `build -o` copies a
    cached executable, `run` executes the cached path. Links are ordered
    module objects first, then `--link` libraries, then the runtime, with the
    existing shared-library version-script/rpath handling.
- **Tests (measured after implementation):** unit test covers scoped module
  definitions, cross-module `octo_fn_m<len>_*` declarations, internal drop
  helpers, and entry-only `@main`. `crates/cli/tests/modules.rs` verifies a
  cold multi-module build compiles one object per code-bearing module (3 with
  prelude), caches 3 objects and 1 executable, runs with the expected output,
  a warm build/run only probes `--version`, editing only the entry module
  compiles exactly one new object and relinks, and linked module builds
  compile fresh objects while leaving the cache empty. The existing
  `cache.rs` single-module suite stays green unchanged.
- **Verification (measured after implementation):** `cargo test -p
  octo-compiler` passes 93 unit tests; `octo-dev audit`, `counts --check`,
  and `refresh --check` are clean; `./scripts/ci.sh clang-19` and
  `./scripts/ci.sh clang-20 clang-23` pass all three full workspace legs on
  the Ubuntu 20.04 host with 93 compiler unit tests, 106 UI cases, 21 run
  cases, oracle 35, trace 19, prove 96, and all CLI/interop/wasm/devtool
  suites (`docs/ci-matrix.md`).
- **Not changed / deferred:** no separate compilation or object cache for
  libraries, wasm32 modules, generated Rust crates, or `emit`; no dependency
  graph beyond content-addressed per-module IR; no qualified `module.name`
  call syntax, re-exports/globs/aliases, field-level visibility, per-module
  type identity, or new public CLI flags. User-defined generics and gated
  staged meta-programming still require their own decisions.

## D111 — Generic functions with monomorphization (first user-generics slice) — 2026-12-26 — accepted

- **Motivation:** start the D106/D107 user-defined generics work with the
  smallest end-to-end slice that exercises declaration syntax, generic type
  checking, inference, monomorphization, ownership after substitution, and
  stable codegen symbols, while leaving generic structs/enums/methods and
  traits to later decisions.
- **Declaration syntax (new):**
  - A top-level function may declare type parameters after its name:
    `def id[T](x: T) -> T:` / `def pair[A, B](a: A, b: B) -> ...:`.
    Type parameters are ASCII identifiers, must be unique within the
    declaration, and may not collide with built-in type names (`Int`, `Bool`,
    `Str`, `None`, `List`, `Option`, `Result`) or program-global user type
    names (`E0003`).
  - Type parameters may appear in parameter/return annotations, local type
    annotations, and nested built-in generic arguments (`List[T]`,
    `Option[T]`, `Result[T, E]`), including `ref T`/`mut ref T` parameters.
  - Generic methods/associated functions, exported generic functions, generic
    `main`, and generic members of extern blocks are rejected with diagnostics
    (`E0003`/`E0009`). Generic structs and enums are not implemented in this
    slice; generic declarations on structs/enums are parser-rejected and
    applying type arguments to a user type keeps the existing `E0004`
    rejection. Traits/bounds are not added: operations that require a
    concrete built-in type (arithmetic, `print`, equality, indexing a bare
    `T`, field access on bare `T`, `for ... in List[T]` owned-element check)
    remain rejected at template resolution.
  - Explicit call-site type arguments are not added; type parameters are
    inferred from value/reference argument types and, when needed, from the
    expected result type. If a type parameter remains uninferable, the call
    reports `E0003` at the call site. Inference is structural over concrete
    and generic-shaped types and rejects conflicts without implicit
    conversions.
- **Typed HIR and monomorphization (new):**
  - `Ty::Param(String)` and HIR `Function.type_params` represent resolved
    generic templates in the resolver/HIR template stage only. Resolver
    checks generic bodies once with type-parameter placeholders; assigning
    types passed in, moving/cloning values, constructing/matching built-in
    `Option[T]`/`Result[T, E]`, and calling other generic or concrete
    functions type-check symbolically.
  - At the end of resolution, a monomorphization pass in `mono.rs`
    substitutes template type parameters, rewrites all call targets to
    concrete functions, and emits only concrete `hir::Function`s with no
    `Ty::Param` left. Downstream borrow checking, owner lowering, MIR,
    interpreter, proof-lite, and LLVM emission consume concrete HIR unchanged;
    copy/affine/drop decisions are therefore made after substitution.
  - Instances are keyed by `(template function, ordered concrete type
    arguments)` and reused. Concrete names display as `name[Type, ...]`;
    LLVM symbols extend the template's stable symbol with
    `__<type-mangle>` (`I`/`B`/`S`/`N` scalars, `L<inner>`,
    `O<inner>`, `R<ok>_<err>`, length-prefixed `S<len>_<name>` /
    `E<len>_<name>` user types), preserving the D109 module prefix and
    checked for collisions program-wide.
  - Monomorphization is bounded to prevent infinite generic recursion:
    at most 16 nested instantiation levels and 256 total instances per
    program; exceeding either reports `E0003` at the call site. Recursive
    generic functions are supported while within the budget (including
    polymorphic recursion when it remains finite).
- **Modules / ABI / tooling:** generic functions follow normal `pub`/import
  rules; instances belong to the defining module's symbol namespace and
  cannot be exported, so all monomorphized functions stay internal octo
  functions with no C/native ABI widening. Interpreter trace and proof-lite
  see concrete instances; contract clause text keeps the template source
  span/text and concreteness follows substituted types. No new public CLI
  flag or cache format is added; multi-module object emission from D110
  already keys on the emitted concrete IR.
- **Tests (measured 2026-12-26):** parser unit test for `def id[T]`/`pair[A, B]`
  type parameters plus empty-list and generic-struct syntax rejection; resolver
  unit tests cover monomorphization reuse, expected-result inference
  (`Option[Int] = nothing()`), struct arguments, concrete instance display
  names and symbols (`octo_fn_id__I`, `octo_fn_first__S5_Point`, ...),
  argument conflicts, uninferable calls, and the instantiation depth limit.
  UI diagnostics: `generic_method`, `generic_export`, `generic_main`,
  `generic_duplicate_param`, `generic_uninferable`,
  `generic_argument_conflict`, `generic_unknown_type_param`,
  `generic_depth_limit`, `generic_user_type_args`; `ir_generics` is an exact
  IR snapshot locking the monomorphized instance symbols. Run fixture
  `generic_functions` and oracle fixture `generic_functions` exercise generic
  calls, nested built-ins, expected-result inference, affine moves/clones,
  recursion, generic-call-generic, list/ref arguments, and `Option` matching;
  run fixture `generic_modules` covers imported `pub` generic functions whose
  instances stay in the utility module (`octo_fn_m4_util_pick__I`/`__S`/`__B`)
  plus an entry-module instance (`octo_fn_local_id__S5_Point`). Trace fixture
  `generic_functions` records concrete instance names (`id[Int]`,
  `choose[Int]`), and prove fixture `generic_contract` reports
  `constant[Int]: ensures \`true\`: proved`. Actual diagnostic codes:
  duplicate/conflicting type parameters and unsupported generic methods/main
  are `E0003`, exported generics are `E0009`, unknown type names (including
  undeclared type parameters) are `E0004`, uninferable calls and the
  instantiation depth limit are `E0003`, and argument conflicts are `E0004`.
- **Not changed / deferred:** generic structs/enums/methods/associated
  functions, explicit call-site type arguments, traits/bounds, generic
  operators/methods on substituted types, generic C/native ABI exports,
  and generic externs. Staged meta-programming remains gated by D107.
- **Verification (measured after implementation):** `cargo test -p
  octo-compiler` passes 96 unit tests; `octo-dev audit`, `counts --check`,
  and `refresh --check` are clean; `./scripts/ci.sh clang-19` and
  `./scripts/ci.sh clang-20 clang-23` pass all three full workspace legs on
  the Ubuntu 20.04 host with 96 compiler unit tests, 116 UI cases, 23 run
  cases, oracle 36, trace 20, prove 97, and all CLI/interop/wasm/devtool
  suites (`docs/ci-matrix.md`).

## D112 — Acceleration substrate: target/optimization profiles and typed SIMD IR primitives — 2026-12-26 — accepted

- **Motivation and forward-engineering direction:** keep the canonical
  `tokens → AST → resolve/types → typed HIR → borrow → owner lowering → MIR →
  LLVM IR text → clang` pipeline unchanged while laying the substrate for
  vectorization/SIMD, execution parallelism, and later GPU/Burn-style
  acceleration. The track is staged and each later slice needs its own
  decision:
  1. **D112 (this slice):** central target/CPU/optimization profile, opt-in
     driver flags with cache isolation, typed textual LLVM vector/lane
     primitives, and measured dev-loop timings. No language syntax changes.
  2. **Next (SIMD surface):** first-class fixed-width integer vectors with
     Blood-inspired lane operations/intrinsics, resolver/HIR/MIR/interpreter
     parity, proof-lite behavior, IR snapshot coverage, and opt-in target
     feature gating; built on `Type::Vector`/lane instructions rather than a
     second lowering path. C/native/rust ABI mappings stay rejected until
     explicitly decided.
  3. **Next (execution parallelism):** an explicit shared-memory/ownership
     model, thread/synchronization surface, deterministic trace/interpreter
     behavior, and allocator/printing synchronization in the runtime. The
     default program stays single-threaded; atomics already used by runtime
     allocation counters are not a public threading contract.
  4. **Later (GPU/Burn-style):** tensor/float/shape/device typing and an
     external runtime/FFI or explicit backend decision. No float/tensor
     syntax, GPU LLVM target wiring, or third-party acceleration dependency is
     introduced by D112.
- **Target/optimization profile (new):** `crates/compiler/src/target.rs`
  centralizes target kind (`native`, `wasm32-unknown-unknown`), optimization
  level (`0`, `1`, `2`, `3`, `s`, `z`), and CPU profile (`generic`, `native`,
  `x86-64-v2`, `x86-64-v3`, `x86-64-v4`, `wasm-simd128`). `TargetProfile`
  validates CPU/target compatibility and renders the ordered Clang flags:
  - native default remains exactly `-O0 -g`; other native levels pass
    `-O<level>` without `-g`; CPU choices add `-march=native` or
    `-march=x86-64-v{2,3,4}`;
  - wasm default remains exactly `-O0` (driver adds `-nostdlib`); CPU choice
    `wasm-simd128` adds `-msimd128`.
  All driver compile paths (single-module executables, module objects,
  multi-module links, libraries, wasm, generated Rust crates) take the
  profile; existing public wrappers keep the default native/wasm profile and
  new `_with_profile` functions accept an explicit one. Compile flags are
  already hashed into executable/module object cache keys, so profiles never
  share cache entries and the default cache format/keys are unchanged.
- **CLI surface:** `build` and `run` accept `--opt <level>` and
  `--cpu <profile>` (documented in `--help`, repeat/parse errors exit 2,
  target/CPU mismatches exit 2). `emit`, `check`, `trace`, `test`, `prove`,
  and `fmt` do not accept them. No `OCTO_OPT`/`OCTO_CPU` environment
  variables, LTO/PGO, `-C target-cpu` attribute emission in textual IR, or
  new public subcommand is added.
- **Optimized wasm driver detail:** for optimized wasm builds (`--opt` other
  than `0`), the driver compiles the IR to an object with the selected
  profile and links it at `-O0`. On this host the Clang wasm link driver at
  `-O2`/`-O3` invokes an external `wasm-opt` (Binaryen 91) that rejects
  LLVM-emitted `v128.const`; compiling with LLVM's own `-O2`/`-O3` and linking
  at `-O0` avoids that host-tool bug while preserving the requested LLVM
  optimization. The default `-O0` wasm path remains the original single
  invocation.
- **Typed LLVM IR SIMD foundation:** `crates/compiler/src/llvm_ir/ir.rs`
  gains `Type::Vector(lanes, element)` printed as `<N x T>`, additional
  integer/vector `BinaryOp`s (`sub`, `mul`, `or`, `shl`, `lshr`, `ashr`), and
  `ExtractElement`/`InsertElement` lane instructions with constructors and
  printing. The new model surface is currently covered by unit tests and
  marked `#[allow(dead_code)]` where the default pipeline does not yet emit
  it; default textual IR snapshots are unchanged. It is the single typed
  destination for the next SIMD lowering slice, not a second backend.
- **Tests (measured 2026-12-26):** `target.rs` unit tests cover default
  native/wasm flags, opt/CPU flag rendering, and validation; the IR printer
  test covers vector types, vector arithmetic/comparison, and lane
  extract/insert (99 compiler unit tests total). New
  `crates/cli/tests/accel.rs` (5 tests) covers help advertising, `--opt`
  levels plus `--cpu native` execution, native `--opt 3 --cpu x86-64-v3`
  build, optimized wasm + `wasm-simd128` build and Node host ABI execution,
  usage errors (missing/unknown/duplicate profiles and target/CPU mismatch),
  and distinct cache entries for `--opt 0` vs `--opt 2`. The `m0.rs` help
  assertion includes the new flags.
- **Benchmarks:** a dated 2026-12-26 baseline table for the default dev loop
  is appended to `docs/benchmarks.md`; no timing budget is enforced.
- **Not changed / deferred:** language-level SIMD types/lane syntax/intrinsics
  or auto-vectorization guarantees, language floats/tensors, threads/parallel
  runtime APIs, GPU/Burn integration, LTO/PGO, `--opt`/`--cpu` on commands
  other than `build`/`run`, environment-variable profile overrides, and
  target-attribute text in default IR snapshots. `docs/design.md` non-goals
  and `docs/plan.md` now record the staged acceleration direction.
- **Verification (measured after implementation):** `cargo test -p
  octo-compiler` passes 99 unit tests; `octo-dev audit`, `counts --check`,
  and `refresh --check` are clean; `./scripts/ci.sh clang-19` and
  `./scripts/ci.sh clang-20 clang-23` pass all three full workspace legs on
  the Ubuntu 20.04 host (99 compiler unit tests, 116 UI cases, 23 run cases,
  oracle 36, trace 20, prove 97, and all CLI/interop/wasm/devtool suites
  including the new `accel.rs` tests).

## D113 — Meta Level 1 pure compile-time constants, prelude-as-source, and `octo-dev outline` — 2026-12-26 — accepted

- **Motivation:** start the D107 staged meta-programming order with its
  smallest deterministic slice (pure compile-time values), remove the
  embedded prelude string as a second source form, and add a repository
  outline helper for agent/developer context without adding public `octo`
  CLI flags or macro-like rewrites.
- **Language surface:** a top-level `const NAME: Type = expr` declaration
  (optional leading `pub`) may appear anywhere among top-level items and one
  per line. `const` becomes a lexer/parser keyword; `pub const` uses the
  existing direct-import visibility rules (visible to direct importers only,
  non-transitive). Constant names share the per-module top-level namespace
  with functions, structs, enums, and externs; duplicates/reserved names are
  `E0003`, import collisions are `E0008`, and user type names remain
  program-global. The annotation must be exactly `Int`, `Bool`, or `Str`.
- **Pure evaluation:** the resolver evaluates constants before function
  bodies over a restricted pure subset: `Int`/`Bool`/`Str` literals, unary
  `-`/`not`, binary `+ - * / % == != < <= > >=` and `and`/`or` with the same
  typing/result rules as ordinary expressions (`Str + Str` concatenates,
  equality for `Int`/`Bool`/`Str`, ordering for `Int`), parentheses, and
  references to constants visible from the declaring module (own-module
  constants including private ones, plus `pub const` from direct imports).
  Arithmetic uses checked 64-bit signed semantics; compile-time overflow and
  division/modulo by zero are diagnostics. `and`/`or` short-circuit, so a
  decisive left operand avoids evaluating a failing right operand. Constant
  dependency cycles are rejected. Functions calls, method calls, lists,
  fields, indexing, and any collection/user type are not allowed in constant
  expressions.
- **Resolution/inlining:** each valid constant resolves to a typed
  `hir::ConstValue` (`Int`, `Bool`, `Str`); readable `hir::ConstDef` metadata
  (`name`, `module`, `visible`, `ty`, `value`, `span`) is retained in
  deterministic declaration order for tooling/future stages. Every
  expression reference to a constant is substituted with the corresponding
  literal HIR expression at its use-site span before borrow checking, so
  ownership, drops, MIR, interpreter, proof-lite, LLVM, and ABI stages need
  no new constant path; no runtime constant symbols are emitted and
  interpreter/native behavior stays identical. Local names still shadow
  constants only where normal scoping permits, and failed constants are not
  exposed to later stages.
- **Diagnostics:** new stable code `E0010` (`Code::Const`) covers invalid
  constant annotation types, non-constant expressions, unknown/non-visible
  constant references, cycles, checked integer overflow, and division or
  modulo by zero. Annotation/value type mismatches remain `E0004`; duplicate
  or reserved constant names remain `E0003`; private constants used from
  another module fail as an unknown variable (`E0003`) in function bodies or
  as "not a visible constant" (`E0010`) in constant expressions.
- **Prelude as source:** the embedded prelude source moves to
  `crates/compiler/src/prelude.octo` and `PRELUDE_SOURCE` becomes
  `include_str!("prelude.octo")`; `PRELUDE_NAME`, `import prelude`, and the
  formatted prelude sweep behavior are unchanged. The prelude remains a
  normal octo module embedded at compiler build time.
- **Repository tooling (`octo-dev outline <file>`):** a new D105 command
  parses one source file with the compiler's public lexer/parser and prints a
  deterministic outline (file label, explicit/implicit module name, imports,
  constants with source expressions, structs/fields, enums/variants,
  function/method signatures including visibility/export/generics/params/
  return type, and test names). Relative paths resolve from the repository
  root, imports are not followed, parse diagnostics render normally, usage
  errors exit 2, and file/parse errors exit 1. It is repository tooling only:
  no public `octo` command or flag is added.
- **Non-goals / deferred:** no `comptime`/macro/quote/splice/reflection/
  derive/syntax-expansion surface (D107 levels 2–4 remain gated behind a new
  decision and measurement gate), no const type parameters/generics, no
  float/List/struct/enum/`Option`/`Result` constants, no constant control
  flow/calls/blocks, no runtime constant globals or ABI mapping, no hidden
  source rewriting, and no new public CLI flag.
- **Tests:** lexer/parser/formatter/resolver unit tests cover `const`
  syntax, visibility/formatting, inlining, short-circuiting, cycles,
  checked overflow/div-zero, type errors, reserved/duplicate names, and
  non-constant expressions (106 compiler unit tests). New UI fixtures cover
  `ir_const` exact IR snapshots (constants inlined, no constant symbols) and
  `const_bad_type`, `const_bad_expr`, `const_type_mismatch`, `const_cycle`,
  `const_overflow`, `const_div_zero`, and `const_private` diagnostics; new
  run/oracle fixtures `const_values` exercise cross-module public/private
  constants and arithmetic/string/boolean evaluation in native and
  interpreter runs. `octo-dev` tests cover outline output and usage/error
  paths; `tests/fmt.rs` continues to cover all fixtures and the prelude.
- **Verification (measured after implementation):** `cargo test -p
  octo-compiler` passes 106 unit tests; `octo-dev audit`, `counts --check`,
  and `refresh --check` are clean; `./scripts/ci.sh clang-19 clang-20
  clang-23` passes all three full workspace legs on the Ubuntu 20.04 host
  (106 compiler unit tests, 124 UI cases, 24 run cases, 37 oracle cases, 20
  trace cases, 97 prove cases, 32 wasm C exports, and all CLI/interop/wasm/
  devtool suites).

## D114 — Fixed-width SIMD vectors (`Vector[T, N]`) on the D112 IR primitives — 2026-12-26 — accepted

- **Motivation:** add the first language-level SIMD surface on top of the D112
  typed textual IR model (`<N x T>`, vector binary ops, lane
  extract/insert), keeping vectors as ordinary inline values so every
  pipeline stage proves out the same semantics before structured parallelism
  or GPU work.
- **Type syntax and validation:** `Vector[Int, N]` and `Vector[Bool, N]` are
  built-in fixed-width vector types; `Vector` joins the reserved top-level
  type names. `TypeAnnKind::Vector { elem, lanes }` parses the element type
  followed by an integer literal lane count (a missing/non-literal lane
  argument is a syntax error). The resolver accepts only element types
  `Int` and `Bool` and lane counts `1..=16`; invalid element types and
  out-of-range counts are `E0004` (`Code::Type`) with a
  `Vector[Int, 4]`-style hint. Vector types are distinct from `List[T]`,
  `Option[T]`, and `Result[T, E]`.
- **Values and ownership:** vector values are inline `Copy` values. A struct
  copies iff all fields copy, including vector fields; `List[Vector[T, N]]`
  is allowed with the normal affine list rules; `.clone()` remains available
  on places and is a no-op copy for vectors. No heap allocation, drop
  helper, or reference storage is introduced for vectors; references remain
  function-parameter-only.
- **Construction and operations:**
  - A list literal `[e0, ..., eN-1]` is a vector literal when its expected
    type is `Vector[T, N]`: it must have exactly `N` elements, each of type
    `T`. Without a vector expected type, list literals remain `List` literals.
  - `Vector.splat(x)` requires expected type `Vector[T, N]` and `x: T`; it
    returns all lanes equal to `x` (without an expected vector type the
    element type/lane count cannot be inferred and is `E0004`).
  - `v.lane(i)` takes an `Int` index and returns lane `i`; `v.with_lane(i, x)`
    returns a new vector with lane `i` set to `x`. Both bounds-check
    `0 <= i < N` at runtime and trap with the new `TrapKind::LaneOutOfBounds`
    (`vector lane index out of bounds`) at the method-call span.
  - `mask.any()` and `mask.all()` accept `Vector[Bool, N]` and reduce the
    mask lanes to `Bool`; `mask.select(a, b)` accepts `Vector[Bool, N]` and
    two vectors of the same element type and lane count, returning a
    lane-wise selection; `v.reduce_add()` accepts `Vector[Int, N]` and sums
    lanes left-to-right with checked 64-bit signed addition, trapping with
    the scalar `+` overflow description at the call span.
- **Operators:** vector operators are built-in and dispatch before user
  operator methods (vectors are not user types). For two vectors of the same
  `Vector[Int, N]` type, `+ - * / %` and unary `-` operate lane-wise with the
  ordinary checked `Int` overflow/division/remainder traps at the operator
  span; `== != < <= > >=` compare lane-wise and produce `Vector[Bool, N]`
  masks (so whole-vector equality is `all(a == b)`). For two vectors of the
  same `Vector[Bool, N]` type, `and`/`or` combine lanes non-short-circuit,
  unary `not` inverts lanes, and `==`/`!=` produce lane masks. Mismatched
  lane counts/element types, scalar-vector mixing, unsupported element
  operations, and ordering on bool vectors are `E0004` with matching-type
  hints; no implicit conversions exist. Non-vector `and`/`or` keep their
  existing scalar short-circuit lowering.
- **Lowering and IR:** HIR gains `Ty::Vector(Box<Ty>, u32)` (with
  `contains_param`/`substitute`/`mangle_key`/`display` and generic
  `unify_pattern` recursion). New HIR `Callee` forms lower to distinct MIR
  `RValue` forms for vector literals, splats, lane extract/insert, select,
  `any`/`all`, and `reduce_add`; vector binary/unary operations reuse
  `RValue::Binary`/`RValue::Unary` with the vector result type. LLVM lowers
  `Vector[Int, N]` to `<N x i64>` and `Vector[Bool, N]` to `<N x i1>`,
  using D112 `Instruction::Binary`/`Icmp`/`ExtractElement`/`InsertElement`
  plus small model extensions (dynamic i32 lane index, vector-condition
  `select`, and `trunc`) rather than a second backend path. Checked vector
  `+ - *` call `@llvm.{sadd,ssub,smul}.with.overflow.vNi64`, inspect the
  overflow mask lane-by-lane, and trap on any overflow; `/ %` and unary `-`
  check each lane in left-to-right order before the scalar operation; vector
  comparisons use `icmp` directly on the vector type. Vector intrinsics are
  declared only in modules that use them, so all existing default IR
  snapshots remain byte-identical.
- **Interpreter and trace:** the interpreter represents vectors as
  `Value::Vector { elem, values }`, implements the same lane-wise checked
  operations, bounds/overflow traps, and evaluation order as native code,
  and renders trace values as `Vector[Int, 4](1, 2, 3, 4)` (or
  `Vector[Bool, 4](True, ...)`-style `true`/`false` lane text as produced by
  `display_trace`). Vector values are not printable via `print`.
- **Proof-lite:** vectors are outside the bounded linear-integer/boolean
  fragment. Vector parameters/locals are not given scalar symbolic
  representations, vector expressions/literals and vector builtins evaluate
  to unknown, and contracts whose conditions involve vector values (for
  example `all(v == w)`) report `unknown` rather than `proved` or `failed`;
  proof-lite never fabricates a vector proof.
- **Target/feature behavior and ABI:** vector values are target-independent
  inline IR and must compile correctly on every supported target; hardware
  SIMD remains opt-in through the existing D112 `--cpu` profile
  (`x86-64-v2/v3/v4`, `native`, `wasm-simd128`). Default native `-O0 -g` and
  wasm `-O0` paths legalize vector IR without a CPU profile; no new flag,
  target attribute, automatic CPU requirement, or unmeasured speed claim is
  added. No C-ABI (`extern "C"`/`export "C"`) or native Rust ABI mapping is
  added: `Ty::Vector` (and lists/options/results containing vectors) stays
  `Unsupported` in `abi.rs`, so resolver ABI checks reject vector signatures
  with the existing `E0009` diagnostics.
- **Non-goals / deferred:** no floats, tensors, dynamic vector widths/const
  generics, vector indexing syntax, vector `print`/`len`, load/store or
  slice intrinsics, swizzles/reductions beyond `any`/`all`/`reduce_add`,
  saturating/wrapping opt-in modes, automatic loop vectorization guarantees,
  threads/parallel runtime APIs, GPU/Burn integration, or ABI mappings for
  vectors. `docs/plan.md` stage 2 is implemented by this slice; stages 3–4
  stay gated behind later decisions.
- **Tests:** parser/resolver/ABI/IR-model unit tests cover vector type
  parsing, typing diagnostics, copy classification, generic monomorphization
  unification, ABI rejection, and dynamic lane/vector-select printing. New
  UI fixtures cover an exact `ir_vector` IR snapshot plus invalid element
  type, lane range, operand mismatch, unknown vector method, and rejected
  vector ABI signatures. New run/oracle fixtures cover literals, splat,
  lane/with_lane, checked arithmetic/div/mod, comparisons/masks, boolean
  lane ops, select/any/all/reduce_add, generic functions with vector type
  arguments, bounds/overflow traps, and native-vs-interpreter parity. New
  trace and prove fixtures cover vector display and unknown proof reporting;
  CLI acceleration tests cover default and `--cpu` builds/runs of a vector
  program, including wasm default vs `wasm-simd128`.
- **Verification (measured after implementation):** `cargo fmt --all -- --check`, `git diff --check`, `octo-dev audit`, `octo-dev refresh --check`, and `octo-dev counts --check` are clean; `./scripts/ci.sh clang-19 clang-20 clang-23` reported `matrix: ok` for all three legs with 109 compiler unit tests, 130 UI cases, 30 run cases, 43 oracle cases, 21 trace cases, and 98 prove cases. Native `run`/`trace` and interpreter-oracle parity pass for the vector fixtures on `clang-19`, and the CLI acceleration tests cover default/`--cpu` native execution plus default/`--cpu wasm-simd128` wasm builds. Existing default IR snapshots remain byte-identical; `octo prove` reports the vector contracts in `vector_unknown` as `unknown`.

## D115 — Structured data-parallel map (`parallel_map`) with synchronized runtime — 2026-12-26 — accepted

- **Motivation and stage:** first execution-parallelism slice of the D112
  acceleration track (stage 3) after D114 SIMD vectors. It adds one explicit,
  structured data-parallel builtin with a no-shared-mutable-state ownership
  model; all other code remains single-threaded, and thread/shared-memory
  language surfaces, execution-parallelism extensions beyond this slice, and
  GPU/Burn-style work stay behind later decisions.
- **Surface:** builtin `parallel_map(worker, count) -> List[Int]`.
  `parallel_map` is a reserved top-level name (not a value). The first
  argument must be an unqualified identifier naming a visible top-level
  non-generic function with exactly one value parameter `Int` and return type
  `Int` (`def worker(i: Int) -> Int:`); methods/associated functions, generic
  functions, externs, locals, and other argument forms are rejected with
  `E0004` and a matching-worker hint. The second argument is an `Int`
  expression evaluated once before any worker call. The result has length
  `count` in index order: `result[i] = worker(i)` for `0 <= i < count`.
- **Range/traps:** `count` must satisfy `0 <= count <= i64::MAX / 8`
  (`1152921504606846975`), checked before any worker call; otherwise both
  native and interpreter trap with new `TrapKind::ParallelCount`
  (`parallel_map count out of range`) at the call span. A trap inside any
  worker (overflow, bounds, contract, assert, allocation failure) aborts the
  process from that worker with the normal source-located trap message; a
  worker failure is not recoverable and there is no partial result.
- **Ownership/concurrency model:** workers receive only their `Int` index and
  return an `Int`; there is no shared mutable octo state, no captures, no
  `ref`/`mut ref` parameters, and no non-`Int` result transfer. Each result is
  stored into a distinct list slot, so the result list is deterministic and
  safe to drop with the existing `List[Int]` ownership rules. On native
  targets workers may run concurrently on a bounded platform thread set
  (at most `min(count, 8)` pthread workers); the interpreter runs workers
  sequentially in ascending index order, and freestanding wasm32 executes the
  same loop sequentially in index order because it has no threads or host
  imports. The observable result and traps are identical across paths; worker
  `print` calls are serialized line-by-line by the runtime but their order is
  scheduling-dependent on native (tests avoid relying on unsynchronized print
  ordering, and programs must not assume a worker print order).
- **Pipeline/lowering:** resolver validates the surface and emits HIR
  `Callee::ParallelMap(FunctionId)` with the single `count` argument and type
  `List[Int]`. Borrow checking reads `count` non-moving. Proof-lite treats
  calls as out of fragment (contracts depending on `parallel_map` report
  `unknown`). MIR gains `RValue::ParallelMap { worker, count, span }`; the
  interpreter evaluates `count`, checks the range, then calls the worker
  sequentially and collects `Value::Int` results (nested deterministic trace
  call/return events). Native LLVM lowers to a range-checked call
  `@octo_parallel_map(ptr @<worker_symbol>, i64 count) -> ptr` and builds the
  `%T.L_Int { ptr, i64 }` result; the declaration is emitted only in modules
  that use `parallel_map`, so all pre-D115 default IR snapshots stay
  byte-identical. Wasm32 lowering emits a range check, allocation, sequential
  loop calling the worker symbol directly, and list construction in IR (no
  runtime function-pointer/indirect-call path and no new wasm imports).
- **Runtime synchronization:** `crates/runtime/src/runtime_core.rs` adds
  `octo_parallel_map` backed by libc `pthread_create`/`pthread_join` with an
  atomic index counter and bounded workers; result slots are disjoint.
  `LIVE_ALLOCATIONS` uses `AcqRel` updates and the finish check uses `Acquire`
  so worker allocations/frees are visible after joins; `octo_print*` and
  `octo_abort` serialize writes with an atomic spinlock so output lines do
  not interleave. Native executable link commands add `-lpthread` after the
  runtime archive; linked-executable dynamic exports stay exactly the D025
  runtime ABI (the helper is not added to the version-script export list).
  The wasm runtime is unchanged; the host-compatible runtime shares the
  synchronized core, and Rust `std` hosts link pthread through their existing
  toolchain support. No new CLI flag, target profile, cache-key input, or
  public runtime ABI export is added.
- **Non-goals / deferred:** no shared-memory/atomic/ownership language
  surface, spawn/join handles, task cancellation, channels, worker closures or
  captures, generic/method/extern workers, `ref`/`mut ref` or `Str`/list
  worker arguments/results, user-controlled worker counts/CPU affinity,
  wasm threads/WASI threads, guaranteed worker print order, automatic
  parallelization of loops, or GPU/Burn integration.
- **Tests:** resolver unit tests cover `parallel_map` validation
  (worker signature/visibility/generic rejection, count type/arity). UI
  fixtures cover an exact `ir_parallel_map` native IR snapshot plus
  diagnostics for bad worker and bad count type/arity. Run and oracle
  fixtures cover deterministic ordered results, worker allocation/free
  synchronization under leak checking, count range traps, and worker trap
  parity. Trace and prove fixtures cover deterministic sequential worker
  call events and `unknown` proof reporting; CLI tests cover native
  concurrency/result ordering, serialized worker output lines, optimized
  profiles, and a wasm32 library executed through Node with zero imports.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with 110 compiler unit
  tests, 133 UI cases, 34 run cases, 47 oracle cases, 22 trace cases, 99 prove
  cases, 32 wasm C exports, and the new 2-test `parallel.rs` CLI suite (native
  concurrency/result ordering/serialized output, optimized profile, and
  zero-import wasm32 Node execution); `octo-dev audit`, `counts --check`,
  `refresh --check`, and `cargo fmt --all -- --check` are clean.

## D116 — Vector lane indexing syntax (`v[i]`) — 2026-12-26 — accepted

- **Motivation and surface:** add the deferred D114 vector indexing read form
  `v[i]` for any vector-valued expression `v` of type `Vector[T, N]`. It is
  equivalent to the existing `v.lane(i)` operation: `i` must have type `Int`
  (otherwise `E0004` with a lane-index hint), the result has type `T`, and the
  index is bounds-checked against `N`. `Vector[Int, N]` and `Vector[Bool, N]`
  both support indexing; no implicit vector/scalar conversion is added.
- **Evaluation and traps:** the base expression is evaluated once, then the
  index expression once; a runtime out-of-range index (`i < 0` or `i >= N`)
  traps with `TrapKind::LaneOutOfBounds` (`vector lane index out of bounds`) at
  the `[` token span, matching the list-index trap-span convention. The
  existing `.lane(i)` method keeps its method-name span. Worker/parallel and
  interpreter semantics are unchanged.
- **Lowering and reuse:** resolver lowers `v[i]` to the existing HIR
  `Callee::VectorLane` with arguments `[base, index]`, so MIR
  `RValue::LaneExtract`, LLVM vector extract/bounds checks, interpreter lane
  extraction, borrow non-moving reads, and proof-lite's out-of-fragment
  `unknown` treatment are reused with no new IR instruction, runtime helper,
  ABI mapping, or CLI flag. Default IR snapshots stay byte-identical unless a
  fixture uses the new syntax.
- **Ownership and place rules:** vectors remain inline `Copy` values, so the
  base may be a variable, parameter, field, list element, or temporary vector
  expression (for example `(a + b)[i]` or `base()[i]`). Vector indexing is a
  read, never an assignment place: `v[i] = x`, compound assignment, and swap
  targets are rejected by the existing non-place target diagnostics. List
  indexing keeps its existing place-root requirement and bounds semantics;
  non-int indexes and indexing non-vector values keep explicit `E0004`
  diagnostics (the non-indexable message now names both `List[T]` and
  `Vector[T, N]`).
- **Non-goals / deferred:** no vector-element assignment/store (`v[i] = x`),
  compound/swap targets, slices/ranges, vector `len`/`print`, swizzles beyond
  `lane`/`with_lane`, matrix/tensor multi-index syntax, or new ABI mappings.
- **Tests:** resolver unit test covers valid indexed reads (parameters,
  temporaries, list-element vectors, bool vectors, field vectors) and rejects
  non-Int indexes, non-indexable values, and vector-index assignment targets.
  UI fixtures cover an exact `ir_vector_index` native IR snapshot plus
  `vector_bad_index` diagnostics. Run and oracle fixtures cover indexed reads,
  base-before-index evaluation order, temporaries, nested list/vector reads,
  and the bracket-span bounds trap. Trace and prove fixtures cover sequential
  interpreter parity and `unknown` proof reporting; existing default IR
  snapshots remain unchanged.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with 111 compiler unit
  tests, 135 UI cases, 36 run cases, 49 oracle cases, 23 trace cases, 100 prove
  cases, 32 wasm C exports, and all CLI/interop/wasm/devtool suites;
  `octo-dev audit`, `counts --check`, `refresh --check`, `cargo fmt --all --
  --check`, and `git diff --check` are clean. Existing pre-D116 default IR
  snapshots remain byte-identical; `ir_vector_index` fixes the exact bracketed
  trap span and native/interpreter parity is covered by `vector_index_run` and
  `vector_index_trap_bounds`.

## D117 — Vector lane assignment and lane place targets (`v[i] = x`) — 2026-12-26 — accepted

- **Motivation and surface:** complete the D116 vector indexing form by making
  `v[i]` usable as an assignment place on a vector-valued place chain rooted
  in a local or reference parameter. `v[i] = x` stores `x` into lane `i` of a
  `Vector[T, N]` value, and `v[i] op= x` applies the existing D039 compound
  assignment rules to that lane (`Int` vectors for `+= -= *= /= %=`, matching
  the scalar compound rules). Targets may be a local (`v[i]`), field
  (`p.v[i]`), list element (`xs[j][i]`), or any existing D038 place chain that
  resolves to a vector; the lane index must be `Int` (`E0004` lane-index
  diagnostic otherwise), and the stored value must match the lane element
  type `T`.
- **Evaluation order and traps:** RHS is evaluated before target index
  expressions, and target indices are evaluated left-to-right, matching D038.
  The base place and lane index are evaluated once per statement; lane bounds
  (`0 <= i < N`) trap with `TrapKind::LaneOutOfBounds` at the `[` token span
  (the D116 convention). Out-of-range compound assignment traps the same way
  after evaluating the RHS. Vectors remain inline `Copy` values, so no drops
  or move-state changes are introduced by storing a lane.
- **Lowering and reuse:** `v[i] = x` resolves through a place-target path to
  the existing HIR `ExprKind::Index` place shape (read `v[i]` stays the D116
  `Callee::VectorLane` call). MIR gains `Place::Lane { base, base_ty, index,
  elem_ty, lanes, span }`; lowering `lower_place` builds it for vector bases.
  `AssignPlace`, `CompoundAssign`, `Swap`, and `ParallelAssign` reuse their
  existing MIR statements with lane places. LLVM lowers a lane store as a
  vector load/modify/store (`extractelement`/`insertelement`) with the
  existing checked lane bounds helper rather than taking a pointer into
  `<N x i1>` vector memory; the interpreter mutates the shared vector slot
  and logs lane place assignments (`v[<index>]`) in trace mode. No new
  runtime helper, ABI mapping, CLI flag, or provenance path is added, and
  default pre-D117 IR snapshots stay byte-identical.
- **Ownership and places:** lane assignment targets obey D038 root rules:
  immutable `ref` roots, borrowed roots, and moved roots keep their `E0006`
  diagnostics; non-place targets remain rejected. `v[i]` is not a place for
  reads/borrows outside assignment targets (it remains a read-only lane
  extraction), and vector elements remain scalar `Int`/`Bool` values.
- **Proof-lite:** vector lane places are outside the bounded fragment;
  `place_chain` declines vector-index target chains, and contracts whose
  conditions depend on lane assignment/compound/swap report `unknown` rather
  than a fabricated proof.
- **Non-goals / deferred:** no vector element references/pointers,
  `.with_lane` change, vector slices/ranges, swizzles beyond `lane`/`with_lane`,
  vector `len`/`print`, floats/tensors, ABI mappings, or automatic
  vectorization. `Vector` remains `Copy` and immutable through read indexing;
  only statement assignment targets gain lane stores.
- **Tests:** resolver unit tests cover valid local/field/list-element/bool
  lane assignment, compound lane assignment, swap/parallel lane targets, and
  rejection of non-Int indexes, wrong value types, immutable `ref` roots, and
  non-place roots. UI fixtures cover exact native IR for a lane assignment
  (with the bracket-span bounds trap) and diagnostics for invalid lane
  assignment targets. Run/oracle fixtures cover local/field/list-element
  lane stores, compound lane ops, bool lanes, lane swap/parallel assignment,
  evaluation order, `.clone()` on a lane place, and native-vs-interpreter
  parity and traps; trace and prove fixtures cover interpreter place logs and
  `unknown` proof reporting. The existing `accel.rs` vector-profile test also builds a wasm32 library
  with `Int`/`Bool` lane stores and compound assignment under default and
  `--cpu wasm-simd128` profiles.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with `matrix: ok` and 112
  compiler unit tests, 137 UI cases, 38 run cases, 51 oracle cases, 24 trace
  cases, 101 prove cases, 32 wasm C exports, and all CLI/interop/wasm/devtool
  suites; `octo-dev audit`, `counts --check`, `refresh --check`,
  `cargo fmt --all -- --check`, and `git diff --check` are clean. Existing
  pre-D117 default IR snapshots remain byte-identical; `ir_vector_lane_assign`
  fixes the native lane-store IR and bracket-span bounds trap, and
  native/interpreter parity is covered by `vector_lane_assign_run` and
  `vector_lane_assign_trap_bounds`.

## D118 — Vector length and integer min/max reductions (`len`, `reduce_min`, `reduce_max`) — 2026-12-26 — accepted

- **Motivation and surface:** finish the remaining basic vector queries/reductions
  deferred by D114. `len(v)` and the method form `v.len()` accept any
  `Vector[T, N]` and return its compile-time lane count `N` as `Int`; the
  receiver/argument expression is still evaluated exactly once (so side
  effects and traps are preserved), then the length constant is yielded.
  `v.reduce_min()` and `v.reduce_max()` accept `Vector[Int, N]` and fold lanes
  left-to-right to the minimum/maximum `Int`; `N >= 1` guarantees a value.
  `Vector[Bool]` has no min/max reduction (`E0004` with a
  `Vector[Int, N]` hint); reductions take no arguments, and `len` keeps its
  existing List/Str support while gaining Vector.
- **Lowering and reuse:** resolver emits HIR `Callee::VectorLen` for both
  `len(v)` and `v.len()`; lowering evaluates the vector argument for its side
  effects and yields a constant `Int` operand, so no new MIR, LLVM, interpreter,
  runtime, or ABI path is needed for length. Min/max use new
  `Callee::VectorReduceMin`/`VectorReduceMax` and MIR
  `RValue::VectorReduceMin`/`VectorReduceMax`; LLVM extracts lane 0 and uses
  scalar `icmp` + `select` for each remaining lane (no overflow traps or new
  intrinsics), and the interpreter folds values in the same left-to-right
  order. Vectors remain `Copy`; no drops or borrow movement rules change.
  Default pre-D118 IR snapshots stay byte-identical; fixtures that use the new
  operations get exact snapshots.
- **Proof-lite / ABI:** `len(v)` on a vector and min/max reductions remain
  outside the linear-integer fragment and report `unknown`; the C/native Rust
  ABI still rejects vector signatures with `E0009`. No CLI flag or target
  profile change.
- **Non-goals / deferred:** no vector `print`, `min`/`max` for Bool vectors,
  saturating/wrapping reductions, product/bitwise reductions, float/tensor
  types, slices/swizzles, or automatic vectorization.
- **Tests:** resolver unit test covers `len(v)`, `v.len()`, bool-vector length,
  `reduce_min`/`reduce_max`, and rejects bool min/max, bad arity, and
  non-List/Str/Vector `len`. UI fixtures cover an exact
  `ir_vector_len_reduce` IR snapshot and updated `vector_bad_method`/`len`
  diagnostics. Run/oracle fixtures cover length, min/max, negative lanes,
  lane-wise-expression reductions, and single-evaluation of receiver side
  effects; trace and prove fixtures cover interpreter parity and `unknown`
  proof reporting.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with `matrix: ok` and 113
  compiler unit tests, 138 UI cases, 39 run cases, 52 oracle cases, 25 trace
  cases, 102 prove cases, 32 wasm C exports, and all CLI/interop/wasm/devtool
  suites; `octo-dev audit`, `counts --check`, `refresh --check`,
  `cargo fmt --all -- --check`, and `git diff --check` are clean. Existing
  pre-D118 default IR snapshots remain byte-identical; `ir_vector_len_reduce`
  fixes the constant length and min/max reduction IR, and native/interpreter
  parity is covered by `vector_len_reduce_run`.

## D119 — Synchronized vector printing (`print(v)`) — 2026-12-26 — accepted

- **Motivation and surface:** allow `print` on any `Vector[Int, N]` or
  `Vector[Bool, N]` value with the deterministic one-line format
  `[1, 2, 3, 4]` / `[true, false, ...]` and a trailing newline. The argument
  is evaluated once like other `print` arguments (so side effects/traps are
  preserved); vector `print` remains type-checked and rejects non-vector
  arguments through the existing `print` diagnostics (now naming Vector as an
  accepted category).
- **Runtime and atomicity:** a new internal runtime helper
  `octo_print_vector(ptr, lanes, is_bool)` formats all lanes under the
  existing `OUTPUT_LOCK` and writes `[`, comma-separated lane text, `]\n` in a
  single locked region, so D115 `parallel_map` workers cannot interleave
  parts of a vector line. The helper reads an `i64` lane array (`Bool` lanes
  normalized to 0/1) built by compiler-side LLVM stores; no vector type is
  passed across the runtime boundary. Freestanding wasm32 gets a matching
  trapping stub (no stdout); the host-compatible runtime picks up the shared
  implementation automatically. The symbol stays hidden from the D025 dynamic
  export list; no public CLI, ABI signature, or wasm export surface changes.
- **Lowering:** LLVM's `RValue::Print` handles `Ty::Vector` by storing each
  lane into a stack `[N x i64]` and calling `@octo_print_vector(ptr, i64
  lanes, i8 is_bool)`; the declaration is emitted only in modules that print a
  vector so all pre-D119 default IR snapshots stay byte-identical. The
  interpreter renders the same bracketed text and retains its existing trace
  value display (`Vector[Int, N](...)`). Proof-lite keeps print-containing
  contract paths out of fragment (`unknown`) as before.
- **Non-goals / deferred:** no custom formatting/width/precision, no vector
  `Str` conversion, no `print` change for structs/enums/lists/options/results,
  no new runtime export symbols, and no automatic vectorization changes.
- **Tests:** resolver unit coverage accepts vector `print` and rejects
  non-printable values; UI fixture `ir_vector_print` pins the conditional
  helper declaration and lane-array codegen; run/oracle fixture
  `vector_print_run` covers Int/Bool vectors, expressions, and evaluation
  order; trace fixture `vector_print_trace` covers interpreter output/trace.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with `matrix: ok` and 114
  compiler unit tests, 139 UI cases, 40 run cases, 53 oracle cases, 26 trace
  cases, 102 prove cases, 32 wasm C exports, and all CLI/interop/wasm/devtool
  suites (including the unchanged ten-symbol linked-export check); `octo-dev
  audit`, `counts --check`, `refresh --check`, `cargo fmt --all -- --check`,
  and `git diff --check` are clean. Existing pre-D119 default IR snapshots
  remain byte-identical; `ir_vector_print` pins the conditional helper
  declaration, and native/interpreter parity is covered by
  `vector_print_run`. A freestanding wasm32 library using `print(v)` builds
  against the trapping runtime stub.

## D120 — Vector lane-wise min/max and reverse swizzle (`min`, `max`, `reverse`) — 2026-12-26 — accepted

- **Motivation and surface:** complete the fixed-width vector operation set with
  lane-wise integer min/max and lane-order reversal. `a.min(b)` and `a.max(b)`
  accept two identical `Vector[Int, N]` values and return the lane-wise minimum
  or maximum `Vector[Int, N]`; comparisons are pure, so there are no overflow
  traps. Bool receivers or arguments are rejected (`E0004`, use `and`/`or` for
  Bool lane combining), as are wrong arity and mismatched element/lane types.
  `v.reverse()` accepts any `Vector[T, N]` (`T` = `Int` or `Bool`), takes no
  arguments, and returns the same type with lanes in reverse order. Receiver
  and argument evaluate once, left-to-right; vectors remain `Copy`, with no
  drops or borrow changes.
- **Lowering and reuse:** resolver emits HIR `Callee::VectorMin`,
  `VectorMax`, and `VectorReverse`; lowering produces MIR
  `RValue::VectorMin`, `VectorMax`, and `VectorReverse`. LLVM implements
  min/max with the existing typed vector `icmp` plus `select <N x i1>` on
  `<N x i64>` values, and `reverse()` with static `extractelement` /
  `insertelement` shuffles into `undef`, so no typed textual-IR instruction or
  runtime helper is added. The interpreter performs the same lane-wise
  comparisons and lane reversal. No CLI, target, ABI, or wasm surface changes;
  default pre-D120 IR snapshots stay byte-identical and fixtures using the new
  operations get exact snapshots.
- **Proof-lite / ABI:** vector min/max and reverse expressions remain outside
  the bounded linear-integer/boolean fragment and report `unknown`; vector
  signatures are still rejected across the C/native Rust ABI (`E0009`).
- **Non-goals / deferred:** no Bool min/max, saturating/clamp/abs operations,
  arbitrary swizzle/permute syntax, vector slices, `select` changes, floats or
  tensors, or automatic vectorization.
- **Tests:** resolver unit test covers valid min/max/reverse and rejects Bool
  min/max, bad arity, and mismatched argument types/lanes. UI fixtures cover an
  exact `ir_vector_min_max_reverse` IR snapshot and `vector_bad_lane_ops`
  diagnostics. Run/oracle fixtures cover lane-wise min/max, reverse for Int and
  Bool vectors, and evaluation order; trace and prove fixtures cover
  interpreter logging and `unknown` proof reporting. `accel.rs` exercises the
  new operations in its wasm profile build.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with `matrix: ok` and 115
  compiler unit tests, 141 UI cases, 41 run cases, 54 oracle cases, 27 trace
  cases, 103 prove cases, 32 wasm C exports, and all CLI/interop/wasm/devtool
  suites; `octo-dev audit`, `counts --check`, `refresh --check`,
  `cargo fmt --all -- --check`, and `git diff --check` are clean. Existing
  pre-D120 default IR snapshots remain byte-identical; `ir_vector_min_max_reverse`
  pins the vector `icmp`/`select` and extract/insert sequences, and
  native/interpreter parity is covered by `vector_min_max_reverse_run`.

## D121 — Context argument for `parallel_map` workers — 2026-12-26 — accepted

- **Motivation and surface:** let structured data-parallel workers receive a
  per-call immutable `Int` context without introducing shared mutable state,
  captures, closures, handles, or channels. The existing two-argument form
  `parallel_map(worker, count)` stays unchanged and requires a top-level
  non-generic octo function with signature `(Int) -> Int`. A new three-argument
  form `parallel_map(worker, count, context)` requires a top-level
  non-generic octo function with signature `(Int, Int) -> Int`: the first
  parameter receives the index, the second receives the context value, and
  the result remains `List[Int]`. Count and context are `Int` expressions;
  evaluation is left-to-right (count then context) before the existing
  non-negative count-range trap. Context is passed by value to every worker
  invocation; workers still cannot capture locals or mutate shared state, and
  no scheduling/output-order guarantee is added beyond D115.
- **Lowering and runtime reuse:** HIR keeps `Callee::ParallelMap(worker)` with
  one argument for the two-argument form and two arguments (`count`,
  `context`) for the context form; MIR `RValue::ParallelMap` gains
  `context: Option<Operand>`. The interpreter evaluates both operands in order
  and calls the worker with `[index]` or `[index, context]` sequentially. LLVM
  evaluates both operands and emits the same sequential wasm32 loop (calling
  the worker with one or two `i64` arguments) or native runtime helper call;
  the context form calls a new hidden `@octo_parallel_map_ctx(ptr, i64, i64)`
  runtime helper (declared only when used) that shares the D115 allocation,
  count-range, bounded-pthread, and deterministic-slot logic through one
  internal runtime context with a plain/context worker variant. The helper
  stays outside the ten-symbol dynamic export list; no CLI, ABI, or wasm export
  surface changes. Existing pre-D121 IR snapshots remain byte-identical.
- **Diagnostics/limits:** arity errors report `expects 2 or 3 arguments` with
  a hint showing both forms; the worker signature message depends on the call
  form (`(Int) -> Int` or `(Int, Int) -> Int`), context type mismatches are
  `E0004` (`parallel_map` context must be Int), and generic/local/extern/main
  workers remain rejected. Proof-lite still reports `unknown` for
  `parallel_map` expressions.
- **Non-goals / deferred:** no multiple contexts, non-Int contexts, closures/
  captures, shared mutable state/atomics, handles/channels/cancellation, wasm
  threads, worker print ordering, or automatic parallelization.
- **Tests:** resolver unit test covers a valid context worker and rejects
  wrong worker arity per form, by-reference context parameter, non-Int
  context, and bad call arity. UI fixtures cover an exact
  `ir_parallel_map_ctx` IR snapshot and updated `parallel_map_bad_count`
  diagnostics. Run/oracle fixtures cover context results and left-to-right
  count/context evaluation order; trace and prove fixtures cover interpreter
  parity and `unknown` proof reporting; `parallel.rs` covers native optimized
  and wasm32 sequential context execution.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with `matrix: ok` and 116
  compiler unit tests, 142 UI cases, 42 run cases, 55 oracle cases, 28 trace
  cases, 104 prove cases, 32 wasm C exports, and all CLI/interop/wasm/devtool
  suites; `octo-dev audit`, `counts --check`, `refresh --check`,
  `cargo fmt --all -- --check`, and `git diff --check` are clean. Existing
  pre-D121 default IR snapshots (including `ir_parallel_map`) remain
  byte-identical; `ir_parallel_map_ctx` pins the conditional
  `@octo_parallel_map_ctx` declaration and call, and native/interpreter parity
  is covered by `parallel_map_ctx_run`.

## D122 — Generic instance methods and associated functions — 2026-12-26 — accepted

- **Motivation and surface:** extend D111 top-level generic functions to generic
  members of concrete user structs and enums:
  `def Type.method[T](self: Type | ref Type | mut ref Type, ...)` and
  `def Type.name[T](...)` associated functions. Type parameters are declared on
  the member, validated like D111 duplicates/built-in-or-user-type collisions,
  and may appear in non-receiver parameter/return/local annotations (including
  nested built-ins and `ref`/`mut ref`). The receiver remains the concrete
  owner type (`Type`/`ref Type`/`mut ref Type`); generic structs/enums stay
  unsupported, and generic operator methods (`op_*`) are rejected in this
  slice so operator dispatch never sees unresolved template parameters.
  Generic members are internal octo functions (methods cannot be exported
  anyway; generic exports remain rejected). Explicit call-site type arguments
  are still not added; type parameters are inferred from value/reference
  arguments, the receiver (for concrete owner types this adds no substitution
  facts), and the expected result type.
- **Resolution and monomorphization:** D111's argument-inference loop is
  factored into shared helpers used by top-level generic calls, generic method
  calls, and generic associated calls (with `expected` now threaded into
  associated-call resolution). Call sites resolve to `Callee::Function(template
  id)` with a substituted concrete result type; the existing end-of-resolution
  `mono.rs` pass rewrites template members, reuses instances by
  `(template, type args)`, emits concrete HIR with no `Ty::Param`, and follows
  the same depth-16/256-instance limits, symbol mangling
  (`<template_symbol>__<mangle>`, e.g. `octo_fn_Box.get__I`), and collision
  checks. Instance display names include the member name (`Box.get[Int]`).
  Borrow checking, drops, MIR, interpreter, proof-lite, and LLVM consume
  concrete HIR unchanged; no runtime, ABI, CLI, or wasm surface changes.
  Pre-D122 default IR snapshots remain byte-identical.
- **Diagnostics:** generic operator methods report `E0003`; uninferable method/
  associated type parameters and inference conflicts report `E0003`/`E0004`
  with the existing hints adapted to `generic method`/`generic associated
  function`; wrong arity/receiver/argument types reuse the normal member
  diagnostics, and `parallel_map` continues to require top-level workers.
- **Non-goals / deferred:** generic structs/enums (including generic receiver
  types), generic operator methods, explicit call-site type arguments, traits/
  bounds, generic exports/ABI signatures, generic externs, and higher staged
  meta-programming.
- **Tests:** resolver unit tests cover generic instance methods, associated
  functions, expected-result inference, `ref` generic arguments, reuse, and
  rejection of generic operator methods/uninferable/conflicting calls. UI
  `ir_generic_methods` is an exact IR snapshot and `generic_method_bad` covers
  diagnostics.
  Run/oracle fixtures cover generic methods/associated functions on structs
  and enums including monomorphized ownership and cross-calls; trace and prove
  fixtures cover concrete instance names and contract reporting; module
  visibility remains governed by existing method/associated rules.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with `matrix: ok` and 117
  compiler unit tests, 143 UI cases, 43 run cases, 56 oracle cases, 29 trace
  cases, 105 prove cases, 32 wasm C exports, and all CLI/interop/wasm/devtool
  suites; `octo-dev audit`, `counts --check`, `refresh --check`,
  `cargo fmt --all -- --check`, and `git diff --check` are clean. Existing
  pre-D122 default IR snapshots remain byte-identical; `ir_generic_methods`
  pins the monomorphized member symbols, and native/interpreter parity across
  a two-module program is covered by `generic_methods_run`.

## D123 — Explicit call-site type arguments — 2026-12-26 — accepted

- **Motivation and surface:** let generic callers choose type arguments
  explicitly instead of relying only on argument/expected-result inference
  (`D111`/`D122`). Explicit type arguments are written in square brackets
  immediately before the call parentheses on the callee:
  `f[Int, Str](args)` for top-level generic functions,
  `value.method[Int](args)` for generic instance methods, and
  `Type.name[Int](args)` for generic associated functions. The list supplies
  every declared type parameter of that generic callee in declaration order;
  partial lists and mixed explicit/inferred forms are not supported. Type
  arguments are type annotations resolved in the current type scope
  (including enclosing generic-function type parameters), must not be `None`
  or references, and resolve concrete types through the normal type
  annotation rules (`List[T]`, `Option[T]`, `Result[T, E]`, `Vector[T, N]`,
  structs, enums, scalars). Inferred calls keep their existing syntax and
  behavior.
- **Parsing and ambiguity:** in expression positions, `Name[...](` after an
  identifier is parsed as explicit call type arguments only when the
  matching `]` is immediately followed by `(`; otherwise `xs[i]` remains
  ordinary list/vector indexing. The same lookahead applies after
  `.member` for method/associated calls. The AST `Call` and `MethodCall`
  nodes carry the optional type-argument list; the canonical formatter keeps
  the tokens unchanged, and the `octo-dev` outline expression printer keeps
  the bracket list (covered by an `outline_expr_prec` unit test).
- **Resolution and monomorphization:** explicit type arguments build the
  substitution directly (after checking count/types), then the existing
  `resolve_generic_arg` unifies each argument against the substituted
  parameter type and `finish_generic_call` computes the result type; there is
  no inference from the expected result when explicit arguments are given.
  Resolver-time monomorphization reuses the D111 `(template, type args)`
  instance cache, symbols, and depth/instance budgets; HIR `ExprKind::Call`
  carries the explicit type list so an explicit call such as
  `tag[Int]()` (where `T` appears in neither parameters nor result) still
  instantiates deterministically. Monomorphization substitutes any enclosing
  function type parameters in the explicit list before emitting the concrete
  instance and leaves downstream stages unchanged.
- **Diagnostics and limits:** wrong explicit type-argument count is `E0004`
  (`generic function/method/associated function ... expects N type
  arguments, found M`); explicit type arguments on a non-generic function,
  method, associated function, struct/enum constructor, variant, extern,
  builtin (`print`/`len`/`parallel_map`/`Some`/`Ok`/`Err`/`None`/`main`), or
  vector method/`Vector.splat`/`.clone()` are `E0004` with a
  remove-the-brackets hint; `None`/unknown type arguments are `E0004`;
  explicit/inferred argument conflicts remain `E0004`. The uninferable
  generic hint now mentions explicit type arguments as an option. Generic
  structs/enums, generic operator methods, explicit type arguments on
  `parallel_map` workers, and partial/mixed type-argument lists remain
  rejected.
- **Non-goals / deferred:** generic structs/enums (including generic
  constructors and receiver types), generic operator methods, partial type
  arguments, explicit type arguments on exports/externs/ABI signatures,
  traits/bounds, defaults/wildcards, const generics, and higher staged
  meta-programming.
- **Tests:** resolver unit test covers explicit function/method/associated
  calls, enclosing type-parameter passing, monomorphized explicit-only
  instantiations, and rejection diagnostics; parser coverage covers the
  bracket/call lookahead and index ambiguity. UI `ir_generic_type_args` is
  an exact IR snapshot; `generic_type_args_bad` pins diagnostics. Run/oracle
  fixtures cover explicit and inferred calls, trace and prove fixtures cover
  interpreter parity and contract reporting, and formatter/devtool coverage
  keeps tokens and outline output intact.
- **Verification (measured 2026-12-26):** `cargo test --workspace` and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass with `matrix: ok` and 119
  compiler unit tests, 145 UI cases, 44 run cases, 57 oracle cases, 30 trace
  cases, 106 prove cases, 32 wasm C exports, and all
  CLI/interop/wasm/devtool suites; `octo-dev audit`, `counts --check`,
  `refresh --check`, `cargo fmt --all -- --check`, and `git diff --check` are
  clean. Existing pre-D123 default IR snapshots remain byte-identical;
  `ir_generic_type_args` pins the monomorphized explicit-call and method/
  associated symbols, and native/interpreter parity across a two-module
  program is covered by `generic_type_args_run`.

## D124 — Permanent canonical document roles and `octo-dev audit` gate — 2026-12-26 — accepted

- **Motivation:** document roles were recorded only as prose in `AGENTS.md`,
  while `README.md`, `docs/handover.md`, `docs/plan.md`, `docs/design.md`, and
  `docs/ci-matrix.md` accumulated per-decision status chains, archived slice
  summaries, and repeated measured totals. That duplication made every slice
  update the same facts in several places and let the canonical-home rule be
  bypassed. The role contract must be explicit in every document and enforced
  by repository automation, not by convention alone.
- **Canonical role contract:** each canonical document carries an exact
  `> **Canonical role:** ...` banner naming its single purpose, and
  `AGENTS.md` contains the matching `## Canonical document roles` table.
  - `README.md`: overview, quick start, and repository map; no decision
    changelog or measured suite totals.
  - `docs/handover.md`: current state, the generated counts block, pitfalls,
    immediate next slice, and host environment; no archived slice headings,
    roadmap/deferred-list duplication, or repeated suite totals.
  - `docs/design.md`: current language semantics, ABI, pipeline, and
    non-goals; no implementation-status history or measured totals.
  - `docs/plan.md`: milestone history, exit criteria, and forward roadmap; no
    per-decision rationale, test inventories, or measured totals.
  - `docs/decisions.md`: decision rationale and decision history (the only
    home for per-decision details and historical verification).
  - `docs/ci-matrix.md`: Clang/LLVM gate command, supported environments, and
    the current measured matrix; no per-slice diary or repeated suite totals.
  - `docs/benchmarks.md`: measured development-loop timings only.
- **Automated gate:** `octo-dev audit` requires every role banner, requires
  the README links to all canonical documents (plus `AGENTS.md`), and checks
  each non-decision document for the forbidden duplication markers that
  violate its role:
  - README: no `## Status` changelog heading and no suite-total labels.
  - Handover: no archived `## Where we left off` / `## Deferred items` /
    `## Next task...` / dated `## Verification (...)` sections, no `###`
    subsections, a `current DNNN suite` marker, counts markers, and no suite
    totals outside the generated counts block.
  - Design: no `Resolved during` / `Resolved as post-M4` / `Status (D...`
    implementation-history chains and no suite totals.
  - Plan: no `Status (D...`, `Canonical details/tests:`, `Exit (measured`,
    `Measured 2026-...`, or suite-total labels.
  - CI matrix: must retain `## Gate command`, `## Measured matrix`,
    `./scripts/ci.sh`, the `clang-19`/`clang-20`/`clang-23` legs, Rust
    `1.96.0`, Node 22, and `.github/workflows/ci.yml`; no `After DNNN` diary
    entries or suite-total labels.
  - All non-decision role documents reject `re-measured after D...` residual
    history wording.
  - Existing decision-ID/range/`current DNNN suite`, diagnostic-code, fixture,
    snapshot, and counts-freshness audits remain in force; adding D124 updated
    the latest-ID range and suite markers to name that then-current decision.
- **Cleanup:** remove the archived slice narrative from `handover.md` while
  retaining the measured current-state summary, counts block, all unique
  pitfalls, and host environment; compress `plan.md` post-M3 slice sections
  into a milestone-history table with decisions and exit outcomes while
  retaining M0–M3 summaries and the forward roadmap; replace `design.md` §9
  implementation-status/open-question duplicate lists with a short pointer to
  plan/decisions; reduce `README.md` to overview/quick start/document map and
  repository layout; reduce `ci-matrix.md` to gate/CI environment/current
  measured table; preserve `decisions.md` and `benchmarks.md` content.
- **Tests:** `octo-dev` unit tests cover the role-banner and forbidden-marker
  checker (missing banner, bad README links, archived handover headings, plan
  diary/status markers, CI-matrix diary/totals) and the integration suite
  keeps `octo-dev audit` and `counts --check` clean on the real tree.
- **Non-goals:** no new public `octo` CLI flags, no third-party workspace
  dependencies, no automatic rewriting of document prose beyond the existing
  counts-block writer, and no enforcement of prose length beyond the explicit
  role markers and forbidden-duplication patterns. Historical rationale in
  `docs/decisions.md` is not rewritten.
- **Verification (measured 2026-12-26):** `cargo test --workspace`,
  `octo-dev audit`, `counts --check`, `refresh --check`,
  `cargo fmt --all -- --check`, `git diff --check`, and the full
  `./scripts/ci.sh clang-19 clang-20 clang-23` matrix pass after cleanup; the
  counts remain 119 compiler unit tests, 145 UI cases, 44 run cases, 57 oracle
  cases, 30 trace cases, 106 prove cases, and 32 wasm C exports.


## D125 — Research-backed forward-engineering design document and canonical role — 2026-12-26 — accepted

- **Motivation:** the remaining epics were tracked as one-line gated notes in
  `docs/plan.md` and `docs/design.md` §9. Without explicit extension points,
  researched alternatives, staged slices, exit criteria, and cross-epic
  dependencies, each future slice would have to redo architecture research or
  improvise against the current pipeline, increasing rewrite risk. The
  repository needed a canonical home for forward-engineering design that is
  clearly separate from current semantics, recorded decisions, and scheduling.
- **New canonical role:** add `docs/forward-design.md` with the exact banner
  `> **Canonical role:** research-backed forward-engineering directions,
  staging, and acceptance criteria for gated epics (design-only; no authorized
  semantics or implementation).` It is design input only: a direction becomes
  binding only through a new decision in `docs/decisions.md`, and implemented
  slices update `docs/design.md`. `docs/plan.md` remains the scheduling
  authority.
- **Content contract:** the document defines a decision protocol and
  invariants, an architecture extension-point map tied to real compiler
  anchors (`ast.rs`, `resolve.rs`, `hir.rs`, `mono.rs`, `borrow.rs`,
  `lower.rs`, `mir.rs`, `llvm_ir/ir.rs`, `abi.rs`, `target.rs`, `prove.rs`,
  `driver.rs`, `crates/devtool`), a research-input map across the read-only
  sibling repositories (Blood, Ahsare, Rust, GHC, Zig) and existing meta/MLIR
  surveys, and one section per gated epic:
  - generic data types, monomorphization, and traits/bounds;
  - higher meta-programming levels 2–4 (reflection/derive, typed quote/splice,
    delimited syntax blocks, pure evaluator/hygiene/budgets/caching);
  - structured concurrency, shareability/captures, atomics/synchronization,
    wasm/GPU boundaries, and acceleration targets;
  - module interfaces/fingerprints, invalidation/caches, generic
    instantiation linkage, and qualified/re-export/field visibility stages;
  - closures, operator completion, tuples/patterns, custom indexing, and a
    derived CFG analysis view;
  - proof-lite fragment/provenance, path/divisor/enum precision, call
    summaries, loop invariants, budgets, and soundness discipline.
  Each epic records goals, non-goals, a proposed direction, rejected
  alternatives, staged slices with exit criteria, and open questions for a
  future decision, plus cross-epic sequencing and measurement gates.
- **Research method:** sibling repositories are read-only references; only
  architectural ideas are borrowed, with no source copied and direct reuse
  requiring a license check. Existing exploration notes in
  `docs/research-notes.md` and `docs/meta-survey-*.md` remain the dated survey
  home; this document provides the synthesis and directed design.
- **Gate and document updates:** add `docs/forward-design.md` to
  `CANONICAL_DOC_ROLES`; require its ten section anchors, reject status-history
  markers/suite totals there, scan it for decision references and diagnostic
  codes, require README/AGENTS references, and add a `octo-dev` unit test for
  the role checks. Update `AGENTS.md` read order/role table/rules, `README.md`
  document map, `docs/design.md` §9 pointer, `docs/plan.md` milestone table and
  forward-goal header, `docs/handover.md` current state/pitfalls/next slice and
  latest-suite marker, and the then-current marker wording in D124 so the
  decision-range audit remains truthful with D125 as the latest decision.
- **Non-goals:** no language syntax/semantics, ABI, runtime, CLI flag, cache
  behavior, or implementation change; no new diagnostic codes; no third-party
  dependencies; no new public `octo` command; no rewrite of historical
  decision rationale; no acceptance criteria treated as authorization.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `counts --check`, `refresh --check`,
  `cargo test --workspace`, and `./scripts/ci.sh clang-19 clang-20 clang-23`
  pass after the change; derived counts and IR snapshots are unchanged.

## D126 — Generic user structs and enums with concrete monomorphization — 2026-12-26 — accepted

- **Motivation and slice scope:** D125 staged generic user data types as the
  first slice (S1) of the generic epic, while D111/D122/D123 had only generic
  functions, generic members on concrete user types, and explicit call-site
  type arguments; `struct Box[T]`/`enum Maybe[T]` were still rejected by the
  old `generic_user_type_args` fixture. D126 implements user-declared generic
  structs/enums with concrete monomorphization before any downstream stage,
  plus methods/associated functions on generic owners through the existing
  method-level generic mechanism (the partial S2 dependency needed to make
  generic data types usable). Non-goals: traits/bounds, generic operator
  methods (`op_*`/`op_r*`/`op_i*` with method type parameters remain
  rejected), generic exports/`main`/externs/ABI signatures, const generics,
  higher-kinded/associated types, specialization, type-erased/universal
  representations, and any template representation in borrow/MIR/LLVM/
  interpreter/proof-lite.
- **Syntax and static semantics:** `struct Name[T, ...]:` and
  `enum Name[T, ...]:` accept ordered type parameters validated against
  duplicates and built-in/user type names (`E0003`), sharing
  `validate_type_params` with generic functions. User type annotations
  `Name[Type, ...]` require the declared arity; missing or excess arguments
  are `E0004` with `write Name[...]`/`pass every type argument` hints.
  Constructors (`Name[Int](args)` / `Name(args)`) and variants
  (`Enum.Variant[Type](args)` / unit `Enum.Variant[Type]()`) infer omitted
  type arguments from explicit type arguments, from expected annotation/
  return/argument types (`x: Maybe[Int] = Maybe.Empty`), and from field/
  variant argument unification; uninferable struct/variant type parameters
  are `E0003`, and variant-field conflicts are `E0004`. Field access, variant
  patterns, match exhaustiveness, `.clone()`, and operator dispatch use the
  substituted types; `TypeDefs::is_copy`/`variants` substitute templates,
  so copy/move/drop and equality/operator behavior follow concrete
  instantiations. Methods/associated functions on generic owners reuse
  D122/D123 receiver/generic inference (`def Box.get[T](self: ref Box[T]) ->
  T`), with receiver mismatch diagnostics retaining `Box[...]` spelling.
- **Representation and monomorphization:** resolver-stage HIR adds
  `Ty::Generic(String, Vec<Ty>)` alongside `Ty::Param` and records
  `type_params` on `StructDef`/`EnumDef`; `substitute`, `contains_param`,
  `display`, and `mangle_key` handle both templates. `crates/compiler/src/
  mono.rs` now also instantiates concrete synthetic nominal types named
  `Name$<canonical mangle args joined by $>` (for example `Box$I`, `Maybe$S`,
  `Pair$I$B`, `Box$S5_Box$I`) keyed by `(is_struct, name, args)`,
  deduplicated in deterministic discovery order, collision-checked, and
  budgeted by the existing 256-instance limit (combined function/type
  instances) and depth-16 function limit. Cycle analysis tracks nominal owner
  names on the active traversal stack, so direct recursive value cycles and
  type-argument-transforming cycles (`Node[T]` containing
  `Node[List[T]]`, `Tree[T]` containing `Tree[List[T]]`, or mutual
  `A[T]`/`B[U]` cycles) are rejected as `recursive type ... has infinite
  size` while `List[...]` indirection remains allowed
  (`struct Good[T]: next: List[Good[T]]`). Monomorphization rewrites all
  concrete declaration/function/local/expression types (recursing through
  `List`, `Option`, `Result`, and `Vector` so nested generic applications
  instantiate instead of leaking templates), `StructLit`/`EnumLit` names, and
  call type arguments, and reuses existing function
  instance names/symbols (`Box.get[Int]`, `octo_fn_Box.get__I`). Generated
  IR therefore contains ordinary concrete structs/enums such as
  `%T.S_Box$I`/`%T.E_Maybe$S`; downstream stages are unchanged and never see
  `Ty::Param`/`Ty::Generic` (LLVM type helpers keep unreachable guards).
  `unify_instantiated` maps synthetic concrete names back to template
  applications during function-call rewriting so already-translated
  arguments unify with template signatures.
- **ABI, modules, interpreter, proof-lite:** concrete monomorphized instances
  pass the existing ABI classifier, so unsupported generic payloads at C/
  native/wasm boundaries reject with `E0009` rather than widening, and generic
  exports/externs remain rejected by existing checks. Generic user types in
  `pub` declarations are included in `exposed_private_type` recursion
  (`E0003` when exposing a private generic type). The trace interpreter,
  proof-lite, and codegen see concrete types; trace displays the synthetic
  concrete names for generic instances.
- **Diagnostics and tests:** `E0003` covers duplicate/conflicting/uninferable
  type parameters (including generic structs and enum variants), private
  generic type exposure, and generic operator-method rejection; `E0004`
  covers type arity, variant field mismatch, and method argument/receiver
  mismatch; `E0009` covers unsupported generic ABI parameters/returns. Added
  parser unit test `parses_generic_struct_and_enum_declarations`; resolver
  unit tests `monomorphizes_generic_structs_and_enums` and
  `diagnoses_invalid_generic_structs_and_enums`; UI diagnostics
  `generic_adts_bad`, `generic_adt_abi`, `generic_module_visibility`,
  `generic_recursive_cycles`, and updated `generic_user_type_args`
  (non-generic type arguments now hint `remove the [...]`); exact IR snapshot
  `ir_generic_adts`; native run `generic_adts` (including nested generic
  container `List[Box[Int]]` and field ownership); two-module
  native/interpreter differential oracle `generic_adts_run`; trace fixture
  `generic_adts`; and `octo-dev outline` renders generic struct/enum type
  parameters (integration test updated). Existing pre-D126 IR snapshots
  remain unchanged; derived counts update to 122 compiler unit tests, 150 UI
  cases, 45 run cases, 58 oracle cases, 31 trace cases, 106 prove cases, and
  32 wasm C exports.
- **Canonical docs:** `docs/design.md` §3.2/pipeline/non-goals and §9 record
  current generic ADT semantics and remaining deferred surface;
  `docs/forward-design.md` updates its current-state line only;
  `docs/plan.md` adds the D126 milestone row and roadmap notes;
  `docs/handover.md` updates current state, counts, pitfalls, next-slice
  wording, and latest-suite marker; `AGENTS.md` and `README.md` update their
  generic rules/overview and decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D127 — Generic operator methods — 2026-12-26 — accepted

- **Motivation and slice scope:** D126 delivered generic user structs/enums
  and generic methods on generic owners but kept generic operator methods
  (`op_*`/`op_r*`/`op_i*` with method type parameters) rejected, leaving the
  D125 generic-epic S2 operator-method direction incomplete. D127 accepts
  generic operator methods across every existing operator family—forward
  binary/boolean/comparison, reverse binary/boolean/comparison, unary, and
  in-place compound—on generic owners (`struct Box[T]` with `op_add[T](self:
  ref Box[T], ...)`) and concrete owners with method type parameters (`def
  Acc.op_add[T](self: ref Acc, other: T) -> Int`), without changing dispatch
  precedence, operator spelling, or downstream representations. Non-goals:
  traits/bounds, operators on a bare unconstrained type parameter inside an
  operator body, explicit `[...]` type-argument syntax on operator
  expressions, new operator names or reverse in-place/unary methods, generic
  ABI/export/extern/`main` signatures, and any `Ty::Param`/`Ty::Generic` leak
  past monomorphization.
- **Syntax and static semantics:** operator declarations with type parameters
  are no longer rejected at validation; the old `generic operator method ...
  is not supported yet` diagnostic is removed. Operator dispatch reuses the
  D122/D123 generic-member inference helpers with an extra expected-result
  input: forward binary operators unify the receiver pattern first and then
  resolve the RHS operand (with the partially substituted parameter as
  expected type); reverse operators unify the receiver with the already
  resolved RHS and unify the operand parameter with the already resolved LHS;
  unary operators unify the receiver with the operand; in-place operators
  unify the variable target receiver and then the operand, requiring the
  template to declare `self: mut ref Owner` and return `None` before
  substitution. Comparison operator templates (`op_eq`/`op_ne`/`op_lt`/... and
  reverse equivalents) and boolean templates (`op_and`/`op_or`/`op_rand`/
  `op_ror`) must declare a concrete `Bool` return in the template, not a type
  parameter. Since operator expressions have no explicit `[...]` syntax, type
  parameters are inferred only from the receiver pattern, the other operand,
  and the expected result type (including the compound target type passed to
  D047/D079 fallbacks); uninferable parameters remain `E0003`. Missing `!=`
  automatically negates an inferred generic `op_eq`/`op_req` call, reverse
  call evaluation order (LHS before RHS receiver) is preserved, and reverse
  generic boolean short-circuit classification uses the substituted operand
  type (`Bool` by value/`ref`/`mut ref`, with receiver/call skipped on
  decisive `False and`/`True or`). Generic functions whose bodies apply an
  operator to a generic owner instantiate the operator template using the
  enclosing function's type substitution. Without traits/bounds, applying a
  built-in operator to a bare `T` in an operator body remains `E0004`
  (`operator `+` cannot be applied to `T` and `T`).
- **HIR and monomorphization:** `hir::ExprKind::ReverseCall` and
  `ShortCircuitReverseCall` now carry `type_args: Vec<Ty>` alongside their
  `FunctionId` callee (ordinary `Call` already did), and the resolver fills
  concrete inferred type arguments on forward, reverse, unary, and in-place
  operator calls. `mono.rs` factors template-call rewriting into shared
  `rewrite_call_callee`/`rewrite_call_callee_function` helpers used by `Call`,
  `ReverseCall`, and `ShortCircuitReverseCall`; explicit type arguments are
  instantiated under the enclosing substitution and cleared, template
  parameters are unified against already-translated `[receiver, operand]`/
  `[receiver]` arguments using `unify_instantiated`, and instances reuse the
  existing `(template, type args)` cache, names (`Box.op_add[Int]`), symbols
  (`octo_fn_Box.op_add__I`), depth-16/256-instance budgets, and collision
  checks. Borrow checking, lowering, proof-lite, MIR, the interpreter, and
  LLVM see ordinary concrete `Call`/reverse-call nodes and concrete synthetic
  types as before; pre-D127 IR snapshots remain byte-identical.
- **Diagnostics and tests:** `E0003` reports uninferable type parameters with
  `generic operator method` wording; `E0004` reports template arity, wrong
  comparison/boolean return, non-`mut ref` or non-`None` in-place templates,
  operand/receiver mismatches after substitution, and built-in operators on
  bare type parameters; compound-target diagnostics retain the compound
  spelling (`+=`) and underlying binary operator hint. Added resolver unit
  test `resolves_generic_operator_methods_and_reports_diagnostics` and
  updated pre-D127 generic method/struct tests; UI diagnostics
  `generic_operators_bad` and exact IR snapshot `ir_generic_operators` (with
  `generic_method_bad` refreshed to drop the obsolete rejection); native run
  `generic_operators` covering all families, generic functions, enum owners,
  compound fallback, and short-circuiting; two-module native/interpreter
  oracle `generic_operators_run`; trace `generic_operators`; and proof-lite
  `generic_operator_contract`. Derived counts are 123 compiler unit tests,
  152 UI cases, 46 run cases, 59 oracle cases, 32 trace cases, 107 prove
  cases, and 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records generic operator semantics in
  §3.1/§3.2 and updates non-goals/open directions; `docs/forward-design.md`
  updates only its current-state line; `docs/plan.md` adds the D127 milestone
  row and roadmap notes; `docs/handover.md` updates current state, counts,
  pitfalls, and next-slice wording; `AGENTS.md` and `README.md` update their
  generic rules/overview and decision range; `crates/devtool` count
  expectations follow the derived counts.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D128 — Custom indexing methods — 2026-12-26 — accepted

- **Motivation and slice scope:** D125 staged custom indexing as S4 of the
  closures/patterns/custom-indexing epic, and D127 completed generic operator
  methods. D128 implements the first custom indexing slice: explicit
  `op_index_get`/`op_index_set` instance methods on user structs/enums opt
  into existing `value[index]` read and `value[index] = new` assignment
  syntax, desugared in the resolver to ordinary method calls with no new HIR
  node, MIR opcode, runtime helper, or parser syntax. Non-goals: custom
  indexing place chains (`value[i].field = v`, `value[i][j] = v`, setter
  through field/list-element receivers), compound/swap/parallel targets,
  projections or `.clone()` through custom index results, custom indexing on
  built-in types, indexing call results/temporaries, value-returning setters,
  new CLI/AST/formatter surface, and any downstream representation changes.
- **Syntax, protocol, and evaluation:** reads `value[index]` desugar to
  `value.op_index_get(index)`; the method must declare exactly 2 parameters
  (receiver plus one index) and a non-`None` return, with any ordinary
  receiver mode (`value`/`ref`/`mut ref`, subject to existing variable
  requirements for reference receivers) and any parameter type (including
  `Str` keys and generic parameters). Writes `value[index] = new` desugar to
  `value.op_index_set(index, new)`; the target receiver must be a variable
  (`Expr::Ident`), the method must declare exactly 3 parameters with
  `self: mut ref Owner`, and it must return `None`. Protocol arity/receiver/
  return rules are checked on the declared template at use sites (`E0004`)
  before argument resolution; key/value type mismatches and generic
  inference reuse ordinary method diagnostics (`E0003`/`E0004`), and
  immutable-reference/borrow/move errors reuse `E0006`/ownership rules.
  Built-in `List[T]`/`Vector[T, N]` indexing keeps precedence; custom
  dispatch applies only to user struct/enum types after those rules and
  requires a place base for reads (rejecting call results/temporaries and
  custom-index results). Writes evaluate receiver, then index, then value
  left-to-right as an ordinary method call; the setter body performs storage
  through normal place assignment, so normal drop/move semantics apply.
  Methods may be generic on generic owners (for example
  `def Box.op_index_get[T](self: ref Box[T], index: Int) -> T`) and infer
  type arguments from receiver/index/expected-result types like other calls
  (D122/D123/D127), including inside generic functions.
- **Resolution and stage effects:** `resolve_method_call` factors its
  already-resolved-receiver dispatch into `resolve_method_call_with_receiver`
  so `Expr::Index` reads and `AssignPlace` writes call the same method
  resolution path (argument/arity checks, generic substitution/
  monomorphization type arguments, receiver modes). Assignment interception
  reuses the resolved base/index HIR and extracts
  `finish_assign_place_target` to preserve existing place-assignment
  validation; built-in vector/list target behavior remains unchanged.
  `op_index_get`/`op_index_set` calls are ordinary HIR `Call` nodes, so
  borrow checking, owner lowering, proof-lite, interpreter, LLVM, and ABI
  paths are unchanged and no templates leak. Custom index results are HIR
  calls, not places: field access, nested indexing, `.clone()`, and
  compound/swap/parallel targets are rejected (existing place diagnostics
  or `custom indexing on T does not produce a place`); setter protocol
  checks use the index span. Pre-D128 IR snapshots remain byte-identical.
- **Diagnostics and tests:** new `E0004` diagnostics cover missing
  `op_index_get`/assignment method, wrong read/write arity, `None` getter
  return, non-`mut ref`/non-`None` setter, setter field/list-element
  receiver, non-place custom index results, and generic/argument mismatches;
  read misses explain `def Owner.op_index_get` and setter misses explain
  `def Owner.op_index_set`. Added resolver unit test
  `resolves_custom_indexing_methods_and_reports_diagnostics`; UI diagnostics
  `custom_index_bad`; exact IR snapshot `ir_custom_index`; native run
  `custom_index` covering reads/writes, generic owners/functions, `Str`
  keys, generic-key methods, enum receivers, value receivers, and affine
  `Str` moves/drops; two-module native/interpreter oracle
  `custom_index_run`; trace `custom_index`; and proof-lite
  `custom_index_unknown` confirming calls stay `unknown`. Derived counts are
  124 compiler unit tests, 154 UI cases, 47 run cases, 60 oracle cases, 33
  trace cases, 108 prove cases, and 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records custom indexing semantics in
  §3.1 and removes it from non-goals except rejected projections/targets;
  `docs/forward-design.md` updates only its current-state line;
  `docs/plan.md` adds the D128 milestone row and range; `docs/handover.md`
  updates current state, counts block, pitfalls, and next-slice wording;
  `AGENTS.md` and `README.md` add the custom-index rules/overview and update
  the decision range; `crates/devtool` count expectations follow derived
  counts.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D129 — Canonical module interface and fingerprint foundation — 2026-12-26 — accepted

- **Slice scope:** add a canonical, deterministic in-memory module interface
  artifact and fingerprint for every source module, captured from
  pre-monomorphization HIR without changing language syntax, CLI behavior,
  linking, or cache policy. This is Epic 7 S1 in `docs/forward-design.md`: it
  creates the semantic-interface boundary that later separate-compilation and
  cross-module work can adopt, but nothing consumes the artifact for linking
  or invalidation yet.
- **Representation and stage effects:** new
  `crates/compiler/src/interface.rs` defines `ModuleInterface` (`module`,
  sorted unique `imports`, canonically sorted `items`, and a deterministic
  `fingerprint`) and typed items for public structs/enums (fields, variants,
  and type parameters), public top-level functions, methods, associated
  functions, public scalar constants, exported ABI functions (included even
  when octo-private, marked with their `export "C"`/`"Rust"` ABI), and
  extern declarations. Private declarations, tests, and synthetic or
  monomorphized declarations are absent. HIR carries declaring module and
  `pub` visibility on structs/enums, `visible` on functions, module names on
  externs, and `Program::interfaces`; resolution builds and validates the
  interfaces after HIR construction and before monomorphization, and
  monomorphization preserves them untouched. No AST, parser, borrow, MIR,
  LLVM, interpreter, proof-lite, formatter, CLI, or driver path changes.
- **Canonicalization and fingerprints:** item order is the canonical
  `kind:name` sort key; imports are sorted/deduplicated; fields, variants,
  type parameters, and parameters retain declared order; type spellings use
  the canonical `Ty::display` form; string constants use deterministic escaped
  literals. The fingerprint is versioned
  (`octo-module-interface-v1` payload plus `octo-iface-v1:` 128-bit FNV-1a
  hex prefix) and covers module name, imports, and all rendered items. Public
  signature/order-insensitive edits produce identical interfaces; function
  bodies, comments, `.octo` source paths, and private declarations do not
  affect the fingerprint. It remains local cache-key material, not a security
  boundary, with no new dependency.
- **Validation:** `ModuleInterface::validate` rejects empty modules/imports,
  unsorted or duplicate imports/items, and fingerprint mismatches. Before
  returning interfaces, the builder cross-checks the pre-monomorphization HIR
  so every public/exported function/member, public struct/enum/constant, and
  extern appears exactly once with matching module, signature, visibility,
  export ABI, and unique symbol, and no private declaration leaks in.
- **Tests (measured 2026-12-26):** new compiler unit tests in
  `interface::tests`: `builds_canonical_public_interface_with_fingerprint`
  (canonical render, generic struct/enum/method/associated signatures, export/
  extern inclusion, private exclusion), `fingerprints_are_deterministic_and_
  body_comment_and_order_insensitive` (body/comment/declaration-order equality
  and public-change sensitivity),
  `tracks_module_imports_and_public_visibility` (multi-module imports,
  cross-module public symbol rendering, private exclusion), and
  `validation_rejects_tampered_or_unsorted_interfaces` (fingerprint, import,
  item, duplicate, and empty-module rejection). No UI/run/oracle/trace/prove
  fixtures or IR snapshots change. Derived counts are 128 compiler unit tests,
  154 UI cases, 47 run cases, 60 oracle cases, 33 trace cases, 108 prove cases,
  and 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records the interface foundation under
  module semantics and pipeline notes; `docs/forward-design.md` updates only
  the Epic 7 current-state line; `docs/plan.md` adds the D129 milestone row
  and range; `docs/handover.md` updates current state, counts block, pitfalls,
  and next-slice wording; `AGENTS.md` records the interface invariant;
  `README.md` mentions the foundation and decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D130 — Derived typed CFG analysis view over structured MIR — 2026-12-26 — accepted

- **Slice scope:** add an internal, analysis-only control-flow graph view
  derived from structured MIR (`crates/compiler/src/cfg.rs`), covering
  branches, joins, loops, `match`, returns, `break`/`continue`, runtime checks,
  and potentially trapping statements. Structured MIR remains the executable
  and interpreter form; no pipeline stage, LLVM IR, interpreter, proof-lite,
  CLI, or existing snapshot changes. This is the first Epic 8 S6 slice: the
  graph API and validation foundation are in place, with no dataflow consumer
  migrated yet.
- **Graph model:** `Cfg { name, symbol, entry, blocks }` holds ordered
  `BasicBlock`s with `id`, non-control `stmts`, and one `Terminator`:
  `Goto`, `Branch { cond, then_block, else_block }`, `Match { scrutinee, ty,
  arms, span }`, `Fallible { next, trap }`, `Check { check, pass, fail }`,
  `ForRange`/`ForList` loop-header branches, `Return`, `Break`/`Continue` with
  resolved loop targets, and `Trap { traps }`. Places/operands/types/checks are
  reused from MIR, and trap descriptions reuse `trap::Trap`/`TrapKind`.
  `successors`, deterministic BFS `reachable`, and `trap_sites` expose graph
  queries.
- **Construction semantics:** `If` creates branch/then/else/join blocks;
  `Loop` creates a header with break exit and back edges; `ForRange`/`ForList`
  headers branch to body/exit with back edges; `Match` arms branch to a join;
  `Return`/`Break`/`Continue` terminate paths; unreachable MIR after a
  terminator is retained in disconnected blocks; an implicit function-end
  return terminates the final reachable block. `Check` statements split into
  pass and trap-failure blocks with `Trap::check` details. Non-control
  statements with trap sites split into a statement block plus a `Fallible`
  normal/trap edge; trap collection covers checked arithmetic (`+`, `-`, `*`,
  unary `-`, `/`, `%` including div/rem-by-zero and overflow), list/vector
  index and lane bounds, `parallel_map` count range, vector `reduce_add`
  overflow, and check failures, sorted/deduplicated by span and kind. Calls
  remain opaque (no interprocedural trap edges in this slice).
- **Validation:** `Cfg::validate` checks non-empty graphs, contiguous block
  ids, valid entry/edges, unique match-arm variants per match edge, non-empty
  trap blocks, and that `Fallible`/`Check` trap edges target `Trap` blocks;
  unreachable blocks are permitted because MIR may contain statements after a
  terminator.
- **Tests (measured 2026-12-26):** new compiler unit tests in `cfg::tests`:
  `builds_branch_loop_match_cfg_and_validates` (If/for-range/while
  break/continue/match/if-else blocks, successors, reachability, validation),
  `models_checks_and_trap_sites_explicitly` (requires/assert check pass/trap
  edges plus index/division/negation/overflow trap sites), and
  `keeps_unreachable_continuations_and_rejects_bad_graphs` (dead continuation
  preservation, bad edge/id/trap-target/empty-trap validation). No UI/run/
  oracle/trace/prove fixtures or snapshots change. Derived counts are 131
  compiler unit tests, 154 UI cases, 47 run cases, 60 oracle cases, 33 trace
  cases, 108 prove cases, and 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records the derived CFG view under the
  pipeline notes; `docs/forward-design.md` updates the Epic 8 current-state
  line; `docs/plan.md` adds the D130 milestone row and range;
  `docs/handover.md` updates current state, counts block, pitfalls, and
  next-slice wording; `AGENTS.md` records the CFG invariant; `README.md`
  mentions the CFG analysis view and decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D131 — Qualified module access with import aliases — 2026-12-26 — accepted

- **Slice scope:** implement Epic 7 S3: add explicit module qualifier aliases
  via `import "relative/path.octo" as alias` and `import prelude as alias`,
  and resolve qualified access to public members of the aliased module without
  changing program-global user type identity, import transitivity, or the
  downstream pipeline. Syntax is parsed into `ImportDecl::alias` /
  `ModuleImport::alias`; the alias is a resolver-only qualifier and lowers to
  ordinary HIR calls, literals, constructors, variants, and associated calls,
  so borrow, owner lowering, MIR, LLVM, interpreter, proof-lite, and snapshots
  do not gain new paths.
- **Resolution and semantics:** an aliased import keeps the existing
  unqualified public-name import in addition to binding the qualifier, so
  public type names remain usable unqualified in annotations and match
  patterns. The alias shares the importing module's top-level namespace and
  collides (`E0008`, `Code::Import`) with local/extern declarations, imported
  names, other aliases, reserved names, `prelude`, and user type names.
  Malformed or missing aliases are `E0001` (`Code::Syntax`); local variables
  and parameters shadow aliases; using an alias as a value is `E0003`
  (`Code::Name`). Qualified resolution consults per-module public export
  tables for top-level functions, constants, and types plus existing
  module-scoped associated-function/variant tables: `alias.func(...)`
  (including generic and explicit type arguments), `alias.CONST`,
  `alias.Struct(...)`, `alias.Struct.assoc(...)`, `alias.Enum.Variant(...)`,
  `alias.Enum.Unit`, and `alias.Enum.assoc(...)`. Missing qualified members
  and private declarations are `E0003` with distinct diagnostics; alias
  qualifiers on types validate membership/publicness before delegating to the
  existing constructor or variant resolution. Deferred without a new decision
  and tests: alias-only imports, qualified type annotations, qualified
  `parallel_map` worker names, `module.name` syntax, re-exports/globs,
  field-level visibility, and aliased type identity.
- **Implementation:** `crates/compiler/src/ast.rs` adds `ImportDecl::alias`;
  `parser.rs` parses the contextual `as` alias and rejects malformed/`as`
  aliases; `lib.rs` propagates aliases on import edges; `resolve.rs` adds
  `ModuleImport::alias`, alias namespace/collision checks, per-module
  `ModuleExports` public tables, alias-qualified field/method/call resolution,
  shadowing, and diagnostics; `interface.rs` test helper records `alias:
  None`; `devtool` outline renders `path as alias`/`prelude as alias`.
- **Tests (measured 2026-12-26):** parser unit test
  `parses_import_aliases_and_rejects_malformed_alias` (alias parsing plus
  malformed/`as` rejection); resolver unit tests
  `resolves_qualified_module_alias_members` (const, function, generic call,
  struct constructor/method/associated function, enum variant/unit variant,
  unqualified public import compatibility, local shadowing) and
  `diagnoses_invalid_qualified_module_alias_access` (private member, missing
  member, alias-as-value, enum constructor error, alias collision); `octo-dev`
  outline test covers alias import rendering; formatter fixture sweep covers
  the new alias fixtures. Added run fixture `tests/run/module_alias_access`,
  oracle fixture `tests/oracle/module_alias_access`, trace fixture
  `tests/trace/module_alias_access`, and UI fixtures
  `tests/ui/module_alias_private_member`,
  `tests/ui/module_alias_missing_member`, and
  `tests/ui/module_alias_as_value`. Derived counts are 134 compiler unit
  tests, 157 UI cases, 48 run cases, 61 oracle cases, 34 trace cases, 108
  prove cases, and 32 wasm C exports. No IR snapshot changes.
- **Canonical docs:** `docs/design.md` records alias syntax, qualified access,
  diagnostics, and explicit deferrals under module semantics;
  `docs/forward-design.md` updates only the Epic 7 current-state line;
  `docs/plan.md` adds the D131 milestone row, updates the range, and updates
  roadmap step 2; `docs/handover.md` updates current state, counts block,
  pitfalls, and next-slice wording; `AGENTS.md` records the alias invariant
  and status list; `README.md` mentions module qualifier aliases and updates
  the decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D132 — Explicit `pub import` re-exports and visibility closure — 2026-12-26 — accepted

- **Slice scope:** implement the re-export portion of Epic 7 S4. A top-level
  `pub import "relative/path.octo"` or `pub import prelude` marks an import as
  re-exported: the target module's public names remain visible to the
  importing module as before and are also exported to modules that directly
  import the re-exporting module. `pub import ... as alias` keeps the alias as
  a module-local qualifier (aliases are never re-exported). Ordinary imports
  remain non-transitive and user type names remain program-global. Globs,
  field-level visibility, and interface-driven linking/caching remain deferred.
- **Visibility closure and diagnostics:** each module's exported set starts
  with its accepted public top-level structs, enums, constants, and functions
  and extends through explicit `pub import` edges transitively, deduplicating
  the same declaration reached through multiple re-export paths (diamond
  re-exports). Private declarations, export-only private ABI functions,
  externs, and aliases are never re-exported. Direct import visibility consumes
  the target module's export set, so public types re-exported through a chain
  make their public methods/associated functions usable through existing
  resolver/type tables. Re-exported names share ordinary import visibility and
  collision diagnostics (`E0008`, `Code::Import`); importing the same
  declaration through multiple paths deduplicates, while conflicting
  declarations still report an explicit conflict. No HIR/MIR/LLVM/interpreter/
  proof/borrow/lowering paths change; `pub import` is resolved entirely in the
  front end.
- **Interface artifacts:** `ModuleInterface` gains sorted unique
  `re_exports: Vec<InterfaceReExport { source, item }>` records containing
  canonical public source items (structs/enums/public functions/methods/
  associated functions/constants; no externs or export-only private
  functions). Re-exports flatten transitively with the original source module
  name, are validated against source interfaces and internal item uniqueness,
  and render as `reexport <source> <item>` lines that participate in the
  fingerprint. Because the payload changed, `INTERFACE_FORMAT` and
  `FINGERPRINT_PREFIX` advance to `octo-module-interface-v2` and
  `octo-iface-v2:`; source public signature/name changes now invalidate
  re-exporting module fingerprints while body/comment changes do not.
- **Implementation:** `ast.rs` adds `ImportDecl::visible`; `parser.rs` parses
  `pub import` and keeps aliases; `lib.rs` propagates and merges `visible` on
  import edges; `resolve.rs` adds `ModuleImport::visible`, `ModuleExportEntry`,
  closure computation, export-set-based direct imports, same-declaration import
  deduplication, and re-export collision diagnostics; `interface.rs` adds
  re-export items, closure flattening/validation, format/prefix v2, and updated
  test helpers; `devtool` outline prints a `pub ` prefix on re-exported
  imports.
- **Tests (measured 2026-12-26):** parser test
  `parses_import_aliases_and_rejects_malformed_alias` now also checks
  `pub import` visibility; resolver unit test
  `resolves_public_import_reexports_transitively_and_diagnoses_conflicts`
  covers a transitive three-module re-export chain, private-name exclusion,
  non-`pub` non-transitivity (`unknown function`), and local/re-export name
  conflicts (`E0008`); interface unit test
  `tracks_public_reexports_transitively_and_fingerprint` checks canonical
  `reexport` rendering, private exclusion, source-change fingerprint
  invalidation, and non-`pub` failure. Added run fixture
  `tests/run/module_reexport`, oracle fixture
  `tests/oracle/module_reexport`, trace fixture
  `tests/trace/module_reexport`, and UI fixtures
  `tests/ui/module_reexport_private`,
  `tests/ui/module_reexport_conflict`, and
  `tests/ui/module_reexport_nonpub`; `octo-dev` outline test covers `pub
  import` rendering; formatter sweep covers the new fixtures. Derived counts
  are 136 compiler unit tests, 160 UI cases, 49 run cases, 62 oracle cases, 35
  trace cases, 108 prove cases, and 32 wasm C exports. No IR snapshot changes.
- **Canonical docs:** `docs/design.md` records `pub import` syntax/semantics,
  closure/visibility rules, and interface v2 re-export records;
  `docs/forward-design.md` updates only the Epic 7 current-state line;
  `docs/plan.md` adds the D132 milestone row, updates the range, and updates
  roadmap step 2; `docs/handover.md` updates current state, counts block,
  pitfalls, and next-slice wording; `AGENTS.md` records re-export/interface v2
  invariants and the status list; `README.md` mentions re-exports and updates
  the decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D133 — Struct field visibility with `pub` fields — 2026-12-26 — accepted

- **Slice scope:** complete the field-visibility portion of Epic 7 S4. Struct
  fields are now module-private by default and become accessible outside the
  declaring module only when marked `pub` (`pub name: Type`). Enum variants and
  their positional fields remain accessible through a public enum. Re-exported
  types retain the declaring module's field visibility; generic monomorphization
  copies field visibility; globs and interface-driven caching/linking remain
  deferred. No downstream borrow/MIR/LLVM/interpreter/proof paths change apart
  from carrying the new HIR metadata.
- **Semantics and diagnostics:** within the declaring module, fields remain
  freely readable/writable and structs remain constructible regardless of
  visibility. Outside the declaring module, reading a private field and calling
  positional struct construction when any field is private are `E0003`
  (`Code::Name`) diagnostics with distinct hints (`mark the field pub` /
  `provide a public constructor function`); private-field structs remain
  usable through public constructor functions/methods that live in the
  declaring module, and public fields are accessed/constructed normally.
  Qualified module-alias and re-exported type paths reuse the same checks
  because they resolve through the existing struct definition/type tables.
  Existing `exposed_private_type` validation remains for all public struct
  fields (private fields are not yet allowed to expose private user types).
- **Interface and tooling:** `InterfaceField` carries `visible`, struct field
  rendering uses a `pub ` prefix for public fields and no prefix for private
  fields, and the canonical payload/fingerprint advances to
  `octo-module-interface-v3`/`octo-iface-v3:`. Interface validation continues
  to cross-check fields against HIR; changing field visibility changes the
  fingerprint. `octo-dev outline` prints `pub ` on public fields. Existing
  multi-module fixtures that construct/access fields across modules were
  updated with `pub` fields; single-module fixtures keep unmarked (now private)
  fields because same-module access is unchanged.
- **Tests (measured 2026-12-26):** parser unit test
  `parses_struct_field_visibility` (public/private field parsing and malformed
  `pub` field rejection); resolver unit test
  `enforces_struct_field_visibility_across_modules` (public field
  construction/access, private-field struct via constructor function/method,
  private field access `E0003`, private field construction `E0003`, generic
  private-field construction `E0003`); interface unit test
  `tracks_struct_field_visibility_in_render_and_fingerprint` (canonical
  `pub x: Int` rendering and visibility-change fingerprint invalidation).
  Added UI fixtures `tests/ui/module_private_field_access` and
  `tests/ui/module_private_field_construct`; `octo-dev` outline test covers
  public field rendering; formatter sweep and existing run/oracle fixtures cover
  public `pub` fields and private-field methods. Derived counts are 139
  compiler unit tests, 162 UI cases, 49 run cases, 62 oracle cases, 35 trace
  cases, 108 prove cases, and 32 wasm C exports. No IR snapshot changes.
- **Canonical docs:** `docs/design.md` records `[pub] field: Type` syntax,
  module-private default, cross-module construction/access rules, enum
  exception, and interface v3 field markers; `docs/forward-design.md` updates
  only the Epic 7 current-state line; `docs/plan.md` adds the D133 milestone
  row, updates the range, and updates roadmap step 2; `docs/handover.md`
  updates current state, counts block, pitfalls, and next-slice wording;
  `AGENTS.md` records the field visibility and v3 interface invariants plus the
  status list; `README.md` mentions `pub` field visibility and updates the
  decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D134 — Content-addressed library, wasm, and Rust-crate artifact caching — 2026-12-26 — accepted

- **Slice scope:** implement Epic 7 S2 caching for native static-library
  archives, freestanding wasm library modules, and generated Rust crate
  archives. The existing whole-program compile paths and `--link` uncached
  behavior remain; no separate-compilation, interface-driven link, or
  cross-module generic change is added.
- **Cache behavior:** native static-library builds (`build --library`, and the
  archive emitted by `build --rust-crate`, which shares
  `compile_ll_to_library_with_profile`) store the archive atomically as
  `lib-<digest>` under the D030 cache root. The key covers the library cache
  format (`octo-lib-cache-v1`), emitted library-mode IR, resolved Clang path
  and `--version`, resolved `ar` path and `--version`, and profile compile
  flags. Freestanding wasm library builds store the module as
  `wasm-<digest>` keyed by the wasm cache format (`octo-wasm-lib-cache-v1`),
  target triple, library-mode IR, Clang path/version, embedded wasm runtime
  digest (`OCTO_WASM_RUNTIME_DIGEST` from `build.rs`), profile compile flags,
  and runtime export symbols. Warm builds copy the cached artifact to `-o`;
  `OCTO_CACHE=0`/`off`/`false` compiles fresh without populating the cache and
  `OCTO_CACHE_DIR` validation still applies. `--link` remains rejected for
  library builds and bypassed for native executables. Output-parent validation,
  error messages, archive member determinism (`octo.o`), and generated Rust
  crate file emission are preserved.
- **Implementation:** `crates/compiler/src/driver.rs` adds
  `LIB_CACHE_FORMAT`/`WASM_LIB_CACHE_FORMAT`, `resolve_ar_info`,
  `library_cache_key`, `wasm_library_cache_key`, `ensure_output_parent`, and
  `install_cached_artifact`, and splits library/wasm compilation into cached
  wrappers plus uncached `compile_ll_to_library_at`/
  `compile_ll_to_wasm_library_at` helpers. `crates/compiler/build.rs` exports
  `OCTO_WASM_RUNTIME_DIGEST` using the existing two-pass digest helper
  (kept in sync with `driver::cache_digest`). No compiler IR, HIR, MIR,
  interpreter, runtime, or language-surface change is added.
- **Tests (measured 2026-12-26):** `crates/cli/tests/cache.rs` adds
  `library_builds_use_cached_archive_and_preserve_path_sensitivity` (cold
  archive build, warm clang/ar `--version`-only hit, byte-identical archive,
  different source path cache miss, `--opt 2` profile isolation,
  `OCTO_CACHE=0` bypass, no temporary leftovers),
  `wasm_library_builds_use_cached_module` (cold/warm byte-identical wasm
  module, optimized `--opt 2` cache entry and hit, `OCTO_CACHE=0` bypass),
  and `rust_crate_build_reuses_cached_library_archive` (cold generated crate,
  warm crate reuses cached archive without compiling or running `ar rcs`,
  byte-identical archive and generated files). Existing cache/module suites and
  formatter sweep remain green; derived counts are unchanged.
- **Canonical docs:** `docs/design.md` records the library artifact cache and
  revised bypass rules; `docs/forward-design.md` updates Epic 7 current state
  and cache-bypass wording; `docs/plan.md` adds the D134 milestone row, updates
  the range, and updates roadmap step 2; `docs/handover.md` updates current
  state, suite version, cache pitfalls, and next-slice wording; `AGENTS.md`
  records D134 cache keys/digests and the status list; `README.md` updates the
  decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D135 — Interface fingerprints in module object and executable cache keys — 2026-12-26 — accepted

- **Slice scope:** advance Epic 7 S2's semantic-invalidation goal now that
  canonical interfaces (D129) and library/wasm/crate caching (D134) exist.
  Separate-compilation module object and executable cache keys now include
  each module's semantic cache identity derived from its interface.
  Cross-module linking, on-disk interface artifacts, globs, and generic
  cross-module instantiation remain deferred.
- **Semantics:** MIR `Program` carries the resolved interface list from HIR
  so cache-key consumers see pre-monomorphization interfaces after lowering.
  `interface::cache_identity` renders a module's own fingerprint plus one
  `import <name> <fingerprint>` line per sorted direct import (missing
  interface entries are explicitly `missing`). Editing a body or private
  declaration leaves the identity unchanged; a public signature, constant,
  field-visibility, or re-export change changes the module fingerprint and
  therefore invalidates both that module and direct importers even when their
  emitted IR is unchanged. Module object cache keys add the identity to the
  existing format/IR/Clang/flags key; module executable cache keys add the
  ordered `(name, IR, identity)` triples. `--link` builds still bypass both
  caches and no IR snapshot changes.
- **Implementation:** `crates/compiler/src/interface.rs` adds
  `cache_identity`; `crates/compiler/src/mir.rs` and `lower.rs` carry
  `Program::interfaces`; `llvm_ir::emit_modules`/`emit_modules_ll` return
  `(name, IR, identity)` triples; `driver.rs` keys module objects/executables
  with the identity; CLI multi-module build/run paths thread the triples
  through unchanged otherwise.
- **Tests (measured 2026-12-26):** interface unit test
  `cache_identity_tracks_own_and_dependency_interfaces` covers own/import
  rendering, body-only insensitivity, and public-interface invalidation of the
  importing identity; LLVM module emission test asserts identity lines.
  Integration test
  `module_objects_recompile_when_dependency_interface_changes` in
  `crates/cli/tests/modules.rs` verifies (1) adding a public constant with
  unchanged IR recompiles the owning module and its direct importer while
  prelude stays cached, and (2) a body-only edit recompiles only the owning
  module and reuses the importer object. Derived counts become 140 compiler
  unit tests (other derived counts unchanged).
- **Canonical docs:** `docs/design.md` updates the interface and module-cache
  semantics; `docs/forward-design.md` updates Epic 7 current state;
  `docs/plan.md` adds the D135 milestone row/range/roadmap step 2;
  `docs/handover.md` updates current state, suite version, interface/cache
  pitfalls, and next-slice wording; `AGENTS.md` records the D135 identity in
  the module-cache/interface invariants and status list; `README.md` updates
  the decision range; `crates/devtool/tests/devtool.rs` updates the compiler
  unit test expectation.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D136 — Reverse in-place compound operator methods — 2026-12-26 — accepted

- **Slice scope:** implement the reverse in-place operator part of the
  forward-design operator-surface slice (Epic 8 S1): user struct/enum RHS
  types may declare `op_iradd`/`op_irsub`/`op_irmul`/`op_irdiv`/`op_irmod`
  methods for compound assignment `target op= value`. Field/list-element
  overloaded compound targets, forward short-circuit user `and`/`or`, reverse
  unary operators, and built-in type overloading remain deferred.
- **Semantics and dispatch:** a reverse in-place method takes exactly two
  parameters: a `self` receiver of the RHS user type in value, `ref`, or
  `mut ref` mode, plus `target: mut ref L`, and returns `None`. Arity,
  target-mode, return-type, receiver/argument-mismatch, and uninferable
  generic diagnostics are `E0004`/`E0003` at the use site with reverse
  in-place-specific hints (`must take 2 parameters (self and one target)`,
  `must take its target as mut ref`, `must return None`). For a user-type
  target, target-owned `op_iadd`/`op_isub`/`op_imul`/`op_idiv`/`op_imod`
  methods keep precedence (D046), then target-owned binary operator fallback
  (D047), then RHS `op_ir*`, then RHS reverse binary fallback (`op_r*`). For
  non-user targets where the built-in compound rule does not apply, RHS
  `op_ir*` takes precedence over the D079 `op_r*` fallback; built-in compound
  rules still win when applicable. Only variable targets are accepted:
  field/list-element targets are rejected with
  `compound assignment <op>= requires a variable target`. Dispatch is
  attempted only for `+=`, `-=`, `*=`, `/=`, `%=` on user RHS types and
  desugars to an ordinary HIR expression call
  `Stmt::Expr(Call { callee: owner.op_ir*, args: [receiver, target], ty: None })`
  (receiver first, target second as a call-scoped `mut ref`); no
  `ReverseCall` HIR, MIR opcode, codegen, interpreter, or proof-lite change is
  added. `ref`/`mut ref` receivers require a variable; value receivers accept
  temporaries with ordinary move/copy rules. Generic reverse in-place methods
  use the existing receiver/target unification and monomorphization path
  (`Box.op_irmul[Int]`, symbol `octo_fn_Box.op_irmul__I`).
- **Implementation:** `crates/compiler/src/resolve.rs` adds
  `reverse_compound_operator_method` and
  `resolve_reverse_in_place_operator`, and inserts reverse-in-place dispatch
  in both the user-target and non-user-target `CompoundAssign` resolver
  branches after value resolution/None checks and before reverse binary
  fallback. Existing HIR/MIR/LLVM/interpreter/borrow/proof paths are reused
  unchanged.
- **Tests (measured 2026-12-26):** resolver unit test
  `resolves_reverse_in_place_operator_methods_and_reports_diagnostics` covers
  valid desugaring (`Stmt::Expr` call returning `None`, no compound MIR
  statement), precedence over `op_radd`, target-owned `op_add` precedence over
  RHS `op_iradd`, generic monomorphization (`Box.op_irmul[Int]`/
  `octo_fn_Box.op_irmul__I`), and seven diagnostics (arity, non-`mut ref`
  target, non-`None` return, field target, target type mismatch, uninferable
  generic, and non-variable `ref` receiver). Added run/oracle/trace fixture
  `reverse_inplace` (all five operators, `op_iradd` over `op_radd`, value
  receiver side-effect order, target-owned `op_add` precedence, user-target
  reverse-in-place fallback, and generic `op_irmul`), UI fixture
  `reverse_inplace_bad` (diagnostics), UI IR snapshot `ir_reverse_inplace`
  (call argument order/mut-ref lowerings), and prove fixture
  `reverse_inplace_unknown` (proof-lite reports `unknown`). Derived counts are
  141 compiler unit tests, 164 UI cases, 50 run cases, 63 oracle cases, 36
  trace cases, 109 prove cases, and 32 wasm C exports; existing IR snapshots
  are unchanged.
- **Canonical docs:** `docs/design.md` records reverse in-place method
  syntax, dispatch precedence, generic validation, and non-goals;
  `docs/forward-design.md` updates Epic 8 current state and operator direction;
  `docs/plan.md` adds the D136 milestone row and range; `docs/handover.md`
  updates current state, suite version, operator pitfalls, counts block, and
  next-slice wording; `AGENTS.md` records reverse in-place invariants and the
  status list; `README.md` mentions reverse in-place operator methods and
  updates the decision range; `crates/devtool/tests/devtool.rs` updates the
  derived count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D137 — Field/list-element targets for overloaded compound operators — 2026-12-26 — accepted

- **Slice scope:** complete the remaining Epic 8 S1 operator slice by allowing
  field/list-element place chains rooted in a local or reference parameter as
  targets of overloaded compound assignment (`+=`, `-=`, `*=`, `/=`, `%=`).
  Local/variable targets keep the existing D046/D047/D079/D136 paths, built-in
  `Stmt::CompoundAssign` place rules (D039) stay unchanged for non-overloaded
  targets, and overloaded compound targets that are vector lanes remain
  rejected (built-in lane compound assignment is unchanged).
- **Semantics and dispatch:** place targets evaluate the RHS expression first,
  then compute the target place once (evaluating target index expressions
  once), matching D038/D039 ordering. Dispatch precedence is unchanged: for a
  user struct/enum target, target-owned in-place `op_i*`, then target-owned
  binary `op_*` fallback, then RHS reverse in-place `op_ir*`, then RHS reverse
  binary `op_r*`; for non-user targets where the built-in compound rule does
  not apply, RHS `op_ir*` precedes `op_r*`; built-in compound rules win for
  built-in target/value pairs. In-place `op_i*`/`op_ir*` methods mutate the
  place through a call-scoped `mut ref`; binary `op_*`/`op_r*` fallbacks must
  return the target type and store the returned value back through ordinary
  place assignment (`E0004` result mismatch). Missing user-target methods
  report `E0004` with the `T.op_iadd`, `T.op_add`, and `target = target + value`
  hints; signature validation covers arity, receiver/target modes, return
  types, type mismatches, and uninferable generic parameters. Affine by-value
  target parameters are rejected as move-outs (`E0006`); immutable-ref,
  borrowed, and moved place roots are `E0006`; overloaded lane targets report
  `E0004` with `overloaded compound assignment <op>= cannot target a vector
  lane`. Generic methods unify receiver/operand/expected target types and
  monomorphize with the method's argument order, leaving no template
  parameters downstream.
- **HIR/MIR/lowering:** resolver emits HIR
  `Stmt::OperatorCompoundPlace { target, value, op, method, type_args, shape }`
  with `CompoundPlaceShape::{ForwardInPlace, ForwardBinary, ReverseInPlace,
  ReverseBinary}`; monomorphization rewrites target/value and instantiates the
  method with `[target, value]` (forward) or `[value, target]` (reverse)
  argument order. Lowering builds the RHS call argument first, lowers the
  target place once, passes MIR `CallArg::PlaceRef { place, mutable }` for
  `ref`/`mut ref` target parameters (LLVM passes the computed `GEP`/bounds-check
  place pointer; the interpreter evaluates the place into a temporary slot and
  writes it back for mutable references), or a copy temp for value target
  parameters; in-place shapes emit `Stmt::Expr(Call)` returning `None`, and
  binary shapes store the call result through `Stmt::AssignPlace` with ordinary
  drop/move behavior. Borrow checking adds `check_operator_compound_place`
  matching RHS-first, target-place, root mutability/borrow, and affine
  move-out rules. Proof-lite reports `unknown` for `OperatorCompoundPlace` and
  removes the target root from modeled values while marking the root modified.
  No new LLVM codegen path, runtime symbol, or ABI change is introduced.
- **Implementation:** `crates/compiler/src/{resolve,hir,mono,lower,borrow,mir,
  interp,llvm_ir,prove}.rs` add the HIR statement/shape, resolver
  `resolve_operator_compound_place` plus forward/reverse place call helpers
  with shared unification/lane checks, monomorphization rewrite, lowering,
  `CallArg::PlaceRef`, interpreter writeback, LLVM place-pointer call
  arguments, borrow checking, and proof-lite havoc/unknown handling.
- **Tests (measured 2026-12-26):** resolver unit tests updated for D137 place
  targets and new `resolves_place_compound_operator_dispatch_and_reports_diagnostics`
  covers forward in-place precedence, forward/reverse binary and reverse
  in-place shapes, generic `Ctr.op_iadd[Int]`/`GAdd.op_add[Bool]`/
  `Box.op_irmul[Int]` monomorphization, lane-target rejection, missing-method
  hint (`target = target + value`), result mismatch, and place in-place mode
  diagnostics. Added run/oracle/trace fixture `place_compound` covering field,
  list-element, nested field, list-element field, generic forward/reverse,
  mut-ref roots, value receivers, affine field in-place/reverse writebacks,
  evaluation order RHS-before-index, and single index evaluation; UI
  `place_compound_bad` (missing method, immutable ref, lane target, result
  mismatch, forward/reverse in-place signature diagnostics), UI
  `place_compound_borrow` (affine move-out and moved root), UI IR snapshot
  `ir_place_compound` (field/list-element place-pointer calls and bounds
  traps), and prove `place_compound_unknown`. The obsolete variable-target UI
  fixtures `compound_fallback_target`, `compound_overload_target`, and
  `compound_reverse_target` and the `case_variable_target` case from
  `reverse_inplace_bad` were removed because D137 now accepts those field
  targets. Derived counts: 142 compiler unit tests, 164 UI cases, 51 run cases,
  64 oracle cases, 37 trace cases, 110 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` updates operator/compound semantics,
  place-call lowering, and non-goals; `docs/forward-design.md` updates Epic 8
  current state, operator direction, and S1 staging; `docs/plan.md` adds the
  D137 milestone row and range; `docs/handover.md` updates current state,
  suite version, operator/compound pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records D137 invariants and status; `README.md` mentions
  place overloaded compound targets and updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D138 — Forward short-circuit boolean operator calls — 2026-12-26 — accepted

- **Slice scope:** complete Epic 8 S2 by making forward user boolean operator
  calls (`left and right`, `left or right` where `left` is a user struct/enum
  with `op_and`/`op_or`) short-circuit when the method's right operand
  parameter is `Bool` in value, `ref`, or `mut ref` mode, while keeping
  built-in Int/Bool/Str/Vector rules unchanged and keeping forward
  `op_and`/`op_or` with non-`Bool` right operands eager ordinary calls. No
  reverse/unary/compound operator semantics or CLI surface changes.
- **Semantics and evaluation order:** the left receiver is evaluated once
  first, then the right Bool operand once. When that right Bool decides the
  operator (`False` for `and`, `True` for `or`), the deciding Bool is returned
  and the method call is skipped. Otherwise the method is invoked with
  `[receiver, operand]`: a value receiver moves/copies into the call as
  usual, a `ref`/`mut ref` receiver uses its variable reference, a value
  operand receives a copy temporary of the once-read Bool, and a
  `ref`/`mut ref` operand receives a call-scoped reference to its variable
  while the branch decision uses the value read before the call (so a
  mutating method observes the original variable and can update it). An
  affine receiver temporary or moved local is dropped on the skipped path
  through ordinary scoped/drop-flag behavior. Borrow/move checking stays
  conservative as if the call may run, in source order (receiver then
  operand), so a value receiver still counts as moved after the expression
  and ref/mut-ref borrow conflicts report `E0006`. Resolver keeps existing
  `op_and`/`op_or` signature validation and generic inference; concrete
  substituted operand type selects short-circuit only when it is `Bool`.
- **HIR/MIR/lowering:** resolver emits HIR
  `ExprKind::ShortCircuitForwardCall { callee, type_args, receiver, operand,
  op }` for the short-circuit case (remaining cases keep `ExprKind::Call`).
  Monomorphization rewrites receiver/operand and instantiates the callee with
  `[receiver, operand]` argument order plus concrete type arguments, leaving
  no template placeholders downstream. Lowering
  (`lower_short_circuit_forward_call`) reuses the existing MIR `Stmt::If` and
  `RValue::Call` path without a new MIR opcode or LLVM backend path: it
  initializes a result Bool temp to the deciding value (`False` for `and`,
  `True` for `or`), evaluates the receiver argument first into the outer
  scope, evaluates the right Bool once into a decision temp, and emits a call
  body on the non-decisive branch (`then_body` for `and`, `else_body` for
  `or`) using value/reference call arguments; the interpreter and LLVM see the
  same branch and drop behavior. Borrow checking shares one
  `check_operator_call` helper for forward/reverse source-order operator
  arguments. Proof-lite reports this expression out of fragment (`unknown`)
  instead of making an unsound assumption.
- **Implementation:** `crates/compiler/src/{hir,resolve,mono,borrow,lower,prove}.rs`
  add the HIR variant, resolver classification (non-generic and generic),
  monomorphization rewrite, source-order operator-call borrow helper, forward
  short-circuit lowering, and proof-lite exclusions.
- **Tests (measured 2026-12-26):** updated resolver unit test
  `resolves_boolean_operator_overloading_and_rejects_invalid_methods` to
  count `ShortCircuitForwardCall` and added an eager non-`Bool` operand case.
  Updated existing `operator_boolean` run/oracle/trace expectations and
  `ir_operator_boolean` IR snapshot for skipped calls. Added run/oracle/trace
  fixture `forward_boolean_short_circuit` (value receiver skip/call/drop with
  affine `Str` field, evaluation order with side-effecting receiver and right
  operand, `ref Bool` and `mut ref Bool` operand modes with mutation, generic
  `op_and`/`op_or`, enum `ref` receiver, eager `Int` operand, and built-in
  Bool short-circuit unchanged), UI IR snapshot
  `ir_forward_boolean_short_circuit`, UI borrow fixture
  `forward_boolean_short_circuit_borrow` (`E0006` conservative borrow), and
  prove fixture `forward_boolean_short_circuit_unknown`. Derived counts: 142
  compiler unit tests, 166 UI cases, 52 run cases, 65 oracle cases, 38 trace
  cases, 111 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records forward short-circuit
  semantics, evaluation/drop/borrow behavior, and HIR generic type-argument
  note; `docs/forward-design.md` updates Epic 8 current state, operator
  direction, and S2 staging; `docs/plan.md` adds the D138 milestone row and
  range; `docs/handover.md` updates current state, suite version, operator/
  generic pitfalls, next-slice wording, and counts block; `AGENTS.md` records
  forward short-circuit invariants and status; `README.md` mentions boolean
  short-circuit and updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D139 — Proof-lite provenance and deterministic unknown/budget causes — 2026-12-26 — accepted

- **Slice scope:** complete Epic 9 S1 by adding internal clause provenance and
  deterministic unknown/budget causes to proof-lite, preserving the existing
  user-facing `prove` report format and all existing prove fixtures, and fixing
  a latent solver soundness bug in unknown/infeasible branch combination. No
  CLI surface, report text, contract semantics, stripping behavior, or new
  modeled fragment is added.
- **Provenance and causes:** `prove.rs` publicly exposes `ProofRule`
  (`LinearIntBoolSolver`, `OpaqueStringContent`, `OutOfFragment`,
  `BudgetExhausted`, `NoReturnStates`) and `UnknownCause` (`OutOfFragment`,
  `StepBudget`, `StateBudget`, `DnfBudget`, `DpllBudget`, `IntegerSolverLimit`,
  `IntegerSolverOverflow`, `StringOriginBudget`, `OpaqueStringContent`,
  `NoReturnStates`, `LoopInvariant`). `ClauseReport` gains a public
  `provenance: ClauseProvenance` field carrying ordered rule and unknown-cause
  lists; `Report::render` is unchanged. Clause analysis records rules on proved
  or failed outcomes and explicit causes on unknown outcomes, so diagnostics and
  tests can inspect why a verdict was reached without changing user output.
- **HIR evaluation and loops:** symbolic `State` tracks unknown causes across
  expression evaluation, branch/match merging, loop entry/body/break analysis,
  and exit states; missing loop invariants record `LoopInvariant`, step/state
  cap hits record `StepBudget`/`StateBudget`, no-return states record
  `NoReturnStates`, and ordinary out-of-fragment expressions or calls record
  `OutOfFragment`. String-origin tracking records `StringOriginBudget` when
  origin or concatenation caps are hit.
- **Solver causes and soundness:** `check_valid` distinguishes `Proved`,
  `Failed`, and `Unknown(UnknownCause)`; opaque string-content counterexamples
  report `OpaqueStringContent` rather than `failed`. `SatResult` carries an
  explicit cause; DNF cube-cap exhaustion followed by bounded DPLL fallback
  reports `DnfBudget` or `DpllBudget` at depth/node limits, and integer
  Fourier–Motzkin/branch-and-bound limits and checked-arithmetic overflows
  report `IntegerSolverLimit`/`IntegerSolverOverflow`. Added
  `combine_int_branches` so an `Unknown(cause)` branch combined with an
  infeasible sibling remains `Unknown(cause)` instead of being misclassified as
  infeasible, keeping integer feasibility sound under budget exhaustion.
- **Implementation:** `crates/compiler/src/prove.rs` adds the provenance/cause
  types and fields, deterministic cause tracking through evaluation, loop,
  string-origin, DNF/DPLL, and integer-solver paths, the branch-combination fix,
  and four unit tests (`attributes_provenance_rules_and_unknown_causes`,
  `budget_caps_report_deterministic_unknown_causes`,
  `solver_budget_causes_and_branch_combination`,
  `step_budget_marks_unknown_cause`). Derived counts: 146 compiler unit tests,
  166 UI cases, 52 run cases, 65 oracle cases, 38 trace cases, 111 prove cases,
  32 wasm C exports; existing prove fixtures remain unchanged.
- **Canonical docs:** `docs/design.md` records the internal provenance,
  deterministic budget/unknown behavior, and unchanged report format;
  `docs/forward-design.md` updates Epic 9 current state and S1 staging;
  `docs/plan.md` adds the D139 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D140 — Proof-lite divisor precision and constant path refinement — 2026-12-26 — accepted

- **Slice scope:** first Epic 9 S2 slice. Proof-lite now models division and
  remainder by a non-constant divisor when the dividend is an exact linear
  constant multiple of that divisor, and refines single-variable constant
  equalities implied by `requires`, `if`/`else` branches, or `assert` into the
  symbolic environment and path. No CLI/report format change, no new syntax,
  no runtime/interpreter/codegen change, and no new prove-fixture verdicts
  outside the new cases.
- **Divisor semantics:** `eval_divmod` recognizes `dividend == k * divisor`
  for symbolically non-constant `divisor` via `divisible_multiple` (exact
  coefficient/constant proportionality with checked arithmetic) and emits
  quotient `k` and remainder `0`. This covers `x / x == 1`, `x % x == 0`,
  `(k * d) / d == k`, `(k * d) % d == 0`, and `0 / d == 0` on non-trapping
  paths; a zero divisor traps, and proof-lite's `proved` semantics already
  exclude trapping executions. Constant divisors keep the existing D066/D077
  quotient/remainder modeling; other variable divisors and literal zero
  divisors remain out of fragment (`unknown`).
- **Constant refinement:** `collect_refinements` extracts
  `variable == constant` facts from linear-integer equalities under branch
  truth (`Eq` true, `Ne` false, `And` true, `Or` false, `Not` inverted),
  only when the linear difference has exactly one variable with an exactly
  divisible constant. `refine_state` substitutes those constants through
  `Sym` expressions and path formulas; `requires` refinements apply to the
  initial symbolic environment, and `if`/`else`/`assert` refinements apply to
  the corresponding branch state. Refinement is a logical consequence of the
  path condition and never guesses from disjunctions, multi-variable
  equalities, or non-linear expressions.
- **Implementation:** `crates/compiler/src/prove.rs` adds `Lin::substitute_var`,
  `bf_substitute_var`, `divisible_multiple`, `eval_linear_int`,
  `collect_refinements`, `substitute_sym`, and `refine_state`, hooks them into
  `eval_divmod`, requires setup, `Stmt::If`, and `Stmt::Assert`, and adds unit
  test `models_proportional_variable_divisors_and_refines_constant_paths`.
  New prove fixtures `divisor_precision_proved` (self, scaled, negative
  scaled, zero-dividend quotient/remainder, `requires`/branch/`assert`/else
  refinement) and `divisor_precision_unknown` (unrelated variable divisor,
  offset dividend, literal zero divisor, unknown branch). Derived counts: 147
  compiler unit tests, 166 UI cases, 52 run cases, 65 oracle cases, 38 trace
  cases, 113 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records proportional variable-divisor
  modeling and constant path refinement and narrows the out-of-fragment
  divisor wording; `docs/forward-design.md` updates Epic 9 current state and
  S2 staging; `docs/plan.md` adds the D140 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D141 — Proof-lite bounded symbolic list-index reads — 2026-12-26 — accepted

- **Slice scope:** second Epic 9 S2 slice. Proof-lite now models symbolic
  reads of modeled parameter-backed lists with an element shape under
  non-trapping bounds, exposes deterministic alias behavior for repeated
  identical indices, and conservatively turns abstraction-dependent
  counterexamples into `unknown` instead of `failed`. No CLI/report format
  change, no language/runtime/codegen change, and no symbolic place/write
  modeling.
- **Read semantics and bounds:** for a modeled list with no literal items but
  with an element shape and a single-tagged-variable length, a non-constant
  index expression evaluates to a deterministic arbitrary element symbol
  keyed by `(list identity, index Lin)` and adds the non-trapping path bounds
  `0 <= index` and `index + 1 <= len(list)`. Repeated reads with the same list
  identity and index expression return the same element symbol; nested list
  elements allocate fresh deterministic symbols by shape. Constant indices
  keep the existing D061/D075 path-symbol modeling, and symbolic list writes
  or place chains continue to havoc the root and report `unknown`.
- **Soundness discipline:** the arbitrary element is an over-approximation:
  proofs that hold for the arbitrary symbol hold on all non-trapping
  executions, so `proved` is sound. A satisfying counterexample that depends
  on variables introduced by these arbitrary element symbols is reported
  `unknown` (`OutOfFragment`) rather than `failed`, avoiding false failures
  from index aliasing that the fragment cannot resolve (for example
  `xs[i] == xs[j]` without a constant index refinement).
- **Implementation:** `crates/compiler/src/prove.rs` adds `Lin` ordering,
  `list_symbolic_base`, `list_symbolic_index_bounds`, `Fresh::fresh_for_shape`,
  symbolic-element cache/taint tracking, variable collectors for `Lin`/`BF`/
  `Sym`, symbolic-index handling in `eval_expr` `Index`, and a taint-aware
  `check_valid` fallback. Added unit test
  `models_symbolic_list_indices_with_tainted_counterexample_fallback`, new
  prove fixtures `symbolic_index_proved` (alias, bounds, length after read,
  nested string length, refined constant indices, field list length) and
  `symbolic_index_unknown` (arbitrary value, distinct indices, symbolic write,
  write-then-symbolic read, literal control), and updated existing fixtures
  whose symbolic-index obligations now prove (`len_nonneg_unknown`,
  `elem_len_unknown`, `bounds_unknown`, `list_param_enum_unknown`). Derived
  counts: 148 compiler unit tests, 166 UI cases, 52 run cases, 65 oracle cases,
  38 trace cases, 115 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records bounded symbolic list-index
  read semantics, path bounds, alias keys, and the conservative `unknown`
  fallback while keeping symbolic places/writes and literal-backed symbolic
  reads out of fragment; `docs/forward-design.md` updates Epic 9 current state
  and S2 staging; `docs/plan.md` adds the D141 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D142 — Proof-lite exact symbolic list-element writes — 2026-12-26 — accepted

- **Slice scope:** third Epic 9 S2 slice. Proof-lite now models symbolic
  list-element writes (whole elements, compound updates, and field chains) on
  modeled parameter-backed lists when the write state is unambiguous, exposes
  exact read-after-write for the same symbolic key, and conservatively leaves
  the state `unknown` for alias-changing writes or constant reads while
  preserving genuine `failed` counterexamples. No CLI/report format change, no
  language/runtime/codegen change.
- **Write semantics and bounds:** a symbolic write adds the same non-trapping
  path bounds as symbolic reads (`0 <= index`, `index + 1 <= len(list)`).
  `symbolic_list_store` accepts a pristine list (no constant writes and no
  existing symbolic writes) or replaces the value for the same single tracked
  symbolic key; a different symbolic key, an existing constant write, or a
  previously tainted/havoc state fails the write and leaves the caller state
  `unknown`. Symbolic reads reuse `symbolic_element_current`, which returns an
  exact stored value when no alias intervened and otherwise a deterministic
  arbitrary tainted element. Deeper field chains read the current element,
  update the field, and store the whole element back. Constant-index writes or
  reads on a list with active symbolic writes leave the fragment (`unknown`)
  so stale constant-write values cannot leak.
- **Soundness discipline:** exact same-key read-after-write is precise for
  non-trapping executions, so genuine mismatches (for example storing `5` then
  ensuring `result == 6`) still report `failed`. Any write at a potentially
  aliasing symbolic key or constant index, and any constant read while
  symbolic writes exist, becomes `unknown`; arbitrary reads at unrelated keys
  are tainted so counterexamples depending on them stay `unknown`. Place
  chains (`AssignPlace`, compound assignment, swap, parallel assignment)
  share the same `PlaceStep::SymbolicIndex` read/write path, with literal-list
  symbolic places still out of fragment.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `ListVal::symbolic_writes`/`symbolic_havoc`, `PlaceStep::SymbolicIndex`,
  `symbolic_element_current`, `symbolic_list_store`, symbolic place and
  expression read/write handling, alias guards in constant-index paths, and
  refinement substitution of symbolic write keys/values. Added unit test
  `models_symbolic_list_writes_conservatively` and new prove fixtures
  `symbolic_write_proved` (store/read, same-key overwrite, compound update,
  bounds, field store, parallel same-key), `symbolic_write_unknown` (two keys,
  constant after symbolic, symbolic after constant, unrelated read, other
  index), and `symbolic_write_failed` (wrong stored value, wrong bound).
  Updated existing fixtures whose symbolic-index place bodies now model
  (`bounds_unknown`, `compound_unknown`, `list_param_mutate_unknown`,
  `parallel_unknown`, `place_unknown`, `struct_unknown`, `swap_unknown`,
  `symbolic_index_unknown`). Derived counts: 149 compiler unit tests, 166 UI
  cases, 52 run cases, 65 oracle cases, 38 trace cases, 118 prove cases, 32
  wasm C exports.
- **Canonical docs:** `docs/design.md` records exact same-key symbolic writes,
  bounds, alias-havoc fallback, and remaining symbolic-place/write
  exclusions; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D142 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D143 — Proof-lite proved value-call summaries — 2026-12-26 — accepted

- **Slice scope:** first Epic 9 S4 slice. Proof-lite now computes bounded
  intra-program summaries for same-program functions with value parameters
  and proved `ensures` clauses, assumes those proved clauses at call sites,
  and models the call result as a fresh tainted arbitrary symbol. No CLI or
  report-format change, no language/runtime/codegen change, and no modeling of
  unproved contracts, `ref`/`mut ref` callees, or cross-module summaries.
- **Summary fixpoint:** `compute_function_summaries` runs a monotone
  deterministic fixpoint (bounded by the total number of `ensures` clauses
  plus one round): each round analyzes every function with the current
  summary table and records the proved `ensures` clause expressions for
  functions whose parameters are all `ParamValue` and whose return type has a
  modeled `FieldShape`. Summaries grow only with proved clauses; recursive or
  cyclic dependencies without an independent seed remain empty and unknown.
- **Call-site semantics:** `eval_summary_call` evaluates arguments
  left-to-right, builds a fresh result symbol from the callee return shape,
  marks it tainted, maps callee parameter local ids to the argument symbols
  and `result` to the fresh result, evaluates each summarized `ensures`
  clause with ordinary proof-lite expression evaluation, and adds the
  resulting boolean assumptions (and any bounds collected while evaluating
  the clause) at the call site. Functions without a proved summary,
  unsupported return shapes, or ref parameters return `unknown` as before.
- **Soundness discipline:** proved callee `ensures` clauses hold on
  non-trapping executions where the callee returns (a false callee `requires`
  aborts the call and is outside non-trapping caller paths), so assuming them
  is sound for `proved`. Because the fresh result is only constrained by the
  proved summary, a counterexample depending on it is reported `unknown`
  (`OutOfFragment`) rather than `failed`; `strip_proved_checks` uses the same
  summary table so stripping matches the prove report.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `FunctionSummary`, `Fresh::summaries`/`with_summaries`,
  `base_function_summary`, `compute_function_summaries`,
  `eval_summary_call`, summary-aware `analyze_function`/`prove`/
  `strip_proved_checks`, and unit test
  `uses_proved_call_summaries_with_tainted_result_fallback`. New prove
  fixtures `call_summary_proved` (direct value summaries, requires-based
  summary, fixpoint chain, Bool/Str/List results) and `call_summary_unknown`
  (no contract, ref callee, partial summary tainted counterexample, wrong
  summary result, recursive summary cycle, and a genuine failed clause).
  Derived counts: 150 compiler unit tests, 166 UI cases, 52 run cases, 65
  oracle cases, 38 trace cases, 120 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records proved value-call summary
  semantics, taint and unknown fallbacks; `docs/forward-design.md` updates
  Epic 9 current state and S4 staging; `docs/plan.md` adds the D143 milestone
  row and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D144 — Proof-lite immutable-ref and statement-call summaries — 2026-12-26 — accepted

- **Slice scope:** second Epic 9 S4 summary slice. Proof-lite summaries now
  accept immutable `ref` parameters and return-`None` functions, and
  function-call expression statements handled by a proved summary preserve
  caller symbolic state instead of immediately becoming `unknown`. `mut ref`
  callees, unsummarized calls, loop invariants, and cross-module summaries
  remain out of fragment; no CLI, report-format, language, or codegen change.
- **Summary eligibility:** `base_function_summary` now excludes only
  `LocalKind::is_mut_ref()` parameters, allowing value and immutable-`ref`
  parameters, and accepts `Ty::None` return types with `ret_shape: None`;
  modeled non-`None` returns keep a `FieldShape` result symbol. None-returning
  summaries have no `result` local and can constrain statement calls through
  their proved parameter-only `ensures` clauses.
- **Statement-call semantics:** `eval_statement_call` looks up a proved
  summary, evaluates arguments left-to-right (preserving any argument bounds
  and taint), maps callee parameter locals to the argument symbols, and
  assumes only proved `ensures` clauses that do not mention the discarded
  `result` local (`expr_mentions_local`); clauses mentioning `result` are
  skipped so the ignored result cannot taint later proofs. `Stmt::Expr` for
  `Callee::Function` uses this path, applies collected bounds, and keeps the
  caller's environment unchanged; a missing summary, argument evaluation
  failure, or `mut ref` callee falls back to `unknown` as before.
- **Soundness discipline:** summarized callees take only value or immutable
  `ref` parameters, so they cannot mutate caller-visible locals; preserving
  caller state on a summarized statement call is therefore sound on
  non-trapping executions. Proved callee `ensures` clauses remain assumptions
  as in D143, return-`None` and immutable-ref results are not modeled as
  mutations, and `strip_proved_checks` uses the same summary table. A genuine
  post-call mismatch still reports `failed` when it does not depend on
  ignored result clauses.
- **Implementation:** `crates/compiler/src/prove.rs` updates
  `FunctionSummary.ret_shape` to an `Option<FieldShape>`, extends
  `base_function_summary`, adds `eval_statement_call` and
  `expr_mentions_local`, and routes function-call `Stmt::Expr` through the
  summary statement path. Updates unit test
  `uses_proved_call_summaries_with_tainted_result_fallback` (`use_ref` now
  proves) and adds
  `models_immutable_ref_and_statement_call_summaries`. New prove fixtures
  `call_summary_ref_proved` (immutable ref Int/List/Str summaries),
  `call_summary_statement_proved` (ignored result without taint, None-return
  ref/value statement summaries, parameter-only ensures propagation), and
  `call_summary_statement_unknown` (missing summary, `mut ref` callee, and a
  genuine post-statement failure); `call_summary_unknown` now expects
  `use_ref_len` proved. Derived counts: 151 compiler unit tests, 166 UI cases,
  52 run cases, 65 oracle cases, 38 trace cases, 123 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records immutable-ref/None/statement
  summary semantics and result-clause skipping; `docs/forward-design.md`
  updates Epic 9 current state and S4 staging; `docs/plan.md` adds the D144
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D145 — Proof-lite repeated-match enum payload preservation — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S3 enum/discriminant refinement slice. Repeated
  matches on the same unknown-variant enum value now reuse deterministic
  arbitrary payload symbols instead of allocating independent fresh symbols
  per arm, preserving payload identity across nested, copied, cloned, and
  list-element matches. No CLI, report-format, language, runtime, or codegen
  change; broader enum equality and discriminant reasoning remain open.
- **Payload identity:** `Fresh` records `enum_payloads` keyed by
  `(discriminant Lin, variant, field index)`. For unknown-variant match arms,
  `ExecCtx::enum_payload` builds (or returns the cached) modeled symbol for the
  binding local type using the same `fresh_for_ty` construction as before, so
  repeated matches on the same discriminant/variant/field alias while
  different variants, fields, or enum values remain distinct. Known-variant
  matches keep using their modeled literal payload fields. Unsupported payload
  types (for example `Vector`) cache `None` and remain unmodeled.
- **Semantics and soundness:** two matches on the same enum value (including
  copies, clones, repeated list-element reads with deterministic
  discriminants, and nested payload enums) observe the same arbitrary payload
  on every modeled non-trapping path, matching runtime value semantics.
  Arbitrary payloads are still arbitrary: a clause that can fail for some
  payload value (such as negative `Some(v)` with `ensures result >= 0`)
  remains `failed`, and unsupported payloads remain `unknown` rather than
  being guessed.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `Fresh::enum_payloads`, `ExecCtx::enum_payload`, and a discriminant-aware
  `bind_match_arm` parameter used by unknown-variant match splitting; adds
  unit test `preserves_enum_payloads_across_repeated_matches`. New prove
  fixtures `enum_payload_repeat_proved` (repeated Option/user-enum fields,
  nested Option payloads, copied enum, parameter-list element, cloned Str
  payload) and `enum_payload_repeat_unknown` (unsupported Vector payload).
  Adds oracle fixture `enum_payload_repeat` for interpreter/native parity
  (`same_option`, `same_boxed`, `nested_option` repeated matches). Derived
  counts: 152 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 125 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records repeated-match payload reuse
  and unsupported-payload fallback; `docs/forward-design.md` updates Epic 9
  current state and S3 staging; `docs/plan.md` adds the D145 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D146 — Proof-lite call-site precondition assumptions and summary coverage — 2026-12-26 — accepted

- **Slice scope:** follow-up Epic 9 S4 summary slice. Functions with any
  `requires` or `ensures` clauses are now summarized even when no `ensures`
  clause is proved, and callee `requires` clauses are assumed at call sites on
  non-trapping paths (both expression and statement calls). No CLI,
  report-format, language, runtime, or codegen change.
- **Summary coverage:** `FunctionSummary` records the callee `requires`
  expressions; `base_function_summary` accepts same-program functions with at
  least one `requires` or `ensures` clause, value or immutable-`ref`
  parameters (no `mut ref`), and a modeled return type or `Ty::None`.
  `compute_function_summaries` retains base summaries for every candidate in
  each fixpoint round, using `(summary count, total proved ensures)` as the
  convergence metric so requires-only summaries enter the fixpoint and can
  feed callers even before any `ensures` is proved. No-clause functions remain
  unsummarized.
- **Call-site semantics:** before evaluating proved `ensures` (and before
  result-dependent clause skipping in statement calls), call-site summary
  evaluation maps callee parameter locals to evaluated argument symbols and
  evaluates each `requires` clause with ordinary proof-lite expression
  evaluation, adding resulting boolean assumptions and clause bounds to the
  caller path. Unsupported `requires` expressions are skipped conservatively
  (they add no assumption), while the call result remains an arbitrary tainted
  symbol and non-result statement clauses keep caller state unchanged.
- **Soundness discipline:** a call whose `requires` is false traps at the
  runtime contract check, so on non-trapping paths the callee `requires`
  holds; assuming it at the caller is sound for `proved` and prevents
  counterexamples that violate preconditions from being reported. Proved
  callee `ensures` remain the only postcondition assumptions, results remain
  tainted, `mut ref` callees stay excluded, and `strip_proved_checks` uses the
  same summary table.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `FunctionSummary.requires`, updates `base_function_summary` and
  `compute_function_summaries`, and evaluates callee `requires` in both
  `eval_summary_call` and `eval_statement_call`; adds unit test
  `assumes_call_preconditions_and_summarizes_requires_only_functions`. New
  prove fixtures `call_precondition_proved` (requires-only expression and
  statement calls, immutable-ref `None` requires, combined requires/ensures)
  and `call_precondition_unknown` (no-clause callee and `mut ref` callee).
  Derived counts: 153 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 127 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records call-site precondition
  assumptions and requires-only summary coverage; `docs/forward-design.md`
  updates Epic 9 current state and S4 staging; `docs/plan.md` adds the D146
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D147 — Proof-lite clause-free call summary coverage — 2026-12-26 — accepted

- **Slice scope:** final Epic 9 S4 summary-coverage slice. All same-program
  functions with value or immutable-`ref` parameters and a modeled or `None`
  return shape are now summarized even when they declare no `requires` or
  `ensures` clauses. Clause-free calls carry empty clause assumptions, return
  an arbitrary tainted result for value calls, and preserve caller state for
  statement calls; `mut ref` parameters, unmodeled return shapes, and
  unmodeled call arguments still fall back to `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Summary eligibility:** `base_function_summary` no longer rejects functions
  whose `requires` and `ensures` are both empty. Every eligible function
  enters the monotone fixpoint with its `requires` expressions and an empty
  proved-`ensures` set; functions with `mut ref` parameters or no modeled
  `FieldShape`/`Ty::None` return shape remain unsummarized. No-clause
  summaries give no postcondition assumptions beyond the always-sound empty
  clause set.
- **Semantics and soundness:** a clause-free summary still models a value call
  as a fresh arbitrary tainted result (so a dependent counterexample is
  `unknown`, not a guessed body result) and a statement call as preserving
  caller state because summarized callees take only value/immutable-`ref`
  parameters. Since `requires`/`ensures` are empty, the call adds no
  assumptions; call arguments must still evaluate in the modeled env. The
  change makes previously conservative `unknown` clauses precise, including
  independent facts after clause-free calls and clauses whose returned
  constants make the goal unconditional.
- **Implementation:** `crates/compiler/src/prove.rs` removes the no-clause
  rejection in `base_function_summary`, updates
  `models_immutable_ref_and_statement_call_summaries` and
  `assumes_call_preconditions_and_summarizes_requires_only_functions` for the
  new behavior, and adds unit test
  `summarizes_clause_free_functions_conservatively`. New prove fixtures
  `call_summary_clause_free_proved` (statement state preservation, enum result
  classification, chained clause-free calls) and
  `call_summary_clause_free_unknown` (tainted arbitrary result dependence and
  unmodeled `Vector` return shape). Updates existing fixtures whose verdicts
  become more precise: `call_precondition_unknown` (`after_plain` now
  `failed`), `call_summary_statement_unknown` (`unknown_call` now `proved`),
  `for_list_unknown` (`call_list` now `proved`), and `match_unknown`
  (`via_call` now `proved`). Derived counts: 154 compiler unit tests, 166 UI
  cases, 52 run cases, 66 oracle cases, 38 trace cases, 129 prove cases, 32
  wasm C exports.
- **Canonical docs:** `docs/design.md` records clause-free summary coverage
  and tainted results; `docs/forward-design.md` updates Epic 9 current state
  and S4 staging; `docs/plan.md` adds the D147 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D148 — Proof-lite mut-ref call summaries and scalar effects — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation adding `mut ref` parameters to
  proof-lite call summaries. A summarized `mut ref` parameter is either
  preserved (its final symbolic value equals its initial value) or has a
  straight-line scalar `Int`/`Bool` effect template expressed solely in callee
  parameter locals. Statement calls transfer scalar effects to the caller's
  referenced local and evaluate post-call `ensures` clauses under the
  transferred state; unchanged `mut ref` parameters preserve caller state,
  including for expression calls. Expression calls with scalar mutations,
  branching/inconsistent effects, and non-scalar changed effects stay
  `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Summary eligibility and effect extraction:** `base_function_summary` no
  longer rejects `mut ref` parameters and records their local ids. During
  `analyze_function`, effects are computed from all reachable return states:
  non-ok, missing, or disagreeing final parameter symbols yield no effect; a
  final symbol equal to the post-`requires` initial symbol is `Preserved`;
  otherwise an `Int`/`Bool` template referencing only matching-type callee
  parameter locals is stored as `Scalar`. Templates referencing fresh,
  length, path, or non-parameter variables are rejected, as are changed
  non-scalar values. Summary fixpoint convergence now compares full summaries
  (including effects) rather than only counts.
- **Soundness and fallbacks:** at statement-call sites, arguments evaluate
  before effects; `requires` clauses are evaluated against pre-call parameter
  symbols, scalar effects are instantiated against those symbols for both
  the post-state `ensures` environment and caller-local writeback, and
  updates are applied only after all clause evaluations succeed. Preserved
  `mut ref` arguments keep caller state unchanged under any added assumptions.
  Missing/unknown effects reject the summary call (`unknown`), expression
  calls with scalar effects reject the summary (`unknown`) because they
  cannot write back into the caller env, and multi-path differing effects stay
  `unknown`. Tainted arbitrary-value call results and the rule against
  assuming unproved `ensures` are unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` adds `MutRefEffect`,
  `FunctionSummary.mut_ref_params`/`mut_effects`, `FunctionAnalysis.mut_effects`,
  effect extraction and scalar-template validation, scalar instantiation for
  `Int`/`Bool` symbols, writeback in `eval_statement_call`, preserved-only
  gating in `eval_summary_call`, and `PartialEq` derives on internal symbol
  types for fixpoint convergence. Unit tests update
  `models_immutable_ref_and_statement_call_summaries` (`use_mut_inc` now
  proved) and `assumes_call_preconditions_and_summarizes_requires_only_functions`
  (`after_mut` now proved), and add
  `summarizes_mut_ref_calls_and_scalar_effects` (preserved `mut ref` requires
  assumptions, scalar Int/Bool writeback and chained calls, and conservative
  expression-call/branching fallbacks). New prove fixtures
  `call_summary_mut_ref_proved` and `call_summary_mut_ref_unknown`; existing
  `call_precondition_unknown` updates `after_mut` from `unknown` to `proved`
  and `call_summary_statement_unknown` updates `after_mut_reset` from
  `unknown` to `proved`.
  Derived counts: 155 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 131 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records `mut ref` summary/effect
  semantics and expression-call fallbacks; `docs/forward-design.md` updates
  Epic 9 current state, gaps, and S4 staging; `docs/plan.md` adds the D148
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D149 — Proof-lite mut-ref expression-call writeback — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation enabling summarized calls with
  scalar `mut ref` effects to write back into the caller environment when used
  directly as the value expression of a local assignment or `return`. Nested
  mutating expressions (for example inside a binary operation or argument)
  remain `unknown`. No CLI, report-format, language, runtime, or codegen
  change.
- **Evaluation and soundness:** a shared `prepare_summary_call` helper
  evaluates argument symbols left-to-right, builds the pre-call callee
  environment, instantiates scalar effect templates against those pre-call
  symbols, assumes callee `requires` clauses on the pre-call state, creates
  and taints the fresh result when the value is used, evaluates `ensures`
  clauses on the post-call environment (with `result` inserted for value
  calls; result-dependent clauses skipped for discarded statement calls), and
  returns caller-local updates applied only after all clause evaluation
  succeeds. `eval_value_expr` uses this for direct function-call values in
  `Stmt::Assign` and `Stmt::Return`; `eval_summary_call` in nested evaluation
  still rejects non-preserved `mut ref` effects, and tainted results continue
  to turn dependent false counterexamples into `unknown`. Statement calls and
  expression calls with preserved effects behave as before.
- **Implementation:** `crates/compiler/src/prove.rs` refactors the D148 call
  path into `PreparedCall`/`prepare_summary_call`, adds `eval_value_expr` and
  routes direct assignment and return expression evaluation through it, and
  updates the unit test `summarizes_mut_ref_calls_and_scalar_effects` to cover
  direct assignment/return positive proofs, nested-mutating expression
  fallback, tainted-result conservative `unknown`, and branching effects.
  Updates prove fixtures `call_summary_mut_ref_proved` (direct assignment and
  return writeback proofs) and `call_summary_mut_ref_unknown` (tainted/nested/
  branching fallbacks). Derived counts unchanged: 155 compiler unit tests, 166
  UI cases, 52 run cases, 66 oracle cases, 38 trace cases, 131 prove cases, 32
  wasm C exports.
- **Canonical docs:** `docs/design.md` records direct expression-call
  writeback and nested fallback; `docs/forward-design.md` updates Epic 9
  current state, gaps, and S4 staging; `docs/plan.md` adds the D149 milestone
  row and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, and next-slice wording; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D150 — Proof-lite mut-ref aggregate effect transfer — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation generalizing `mut ref` effect
  transfer from scalar parameters to modeled struct and enum values. A changed
  parameter stores a `Template { template, initial }` pair; unchanged
  parameters remain `Preserved`. Templates support `Int`/`Bool` leaves
  expressed over callee scalar parameters and initial scalar fields of the
  same parameter, including cross-field expressions and nested structs, plus
  known-variant enum/struct constructor literals using those leaves. Changed
  strings/lists, unknown-variant enums, branching/inconsistent effects, nested
  mutating expressions, and unmodeled shapes remain `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Pairing and soundness:** at call sites `instantiate_template` builds
  variable substitution maps from callee scalar parameters to caller argument
  symbols and from every initial scalar leaf of the mut ref parameter to the
  corresponding caller argument field/leaf, then instantiates `Int`/`Bool`,
  recursive `Struct`, and known-variant `Enum` templates. Any template subtree
  structurally equal to the corresponding initial subtree passes the caller
  argument subtree through unchanged, preserving arbitrary non-scalar fields
  without inventing symbols. Missing mappings, shape mismatches, changed
  strings/lists, or unknown variants reject the call (`unknown`); updates are
  applied only after pre-call `requires` and post-call `ensures` evaluation
  succeed, and summary fixpoint convergence still compares full summaries.
  During extraction, a changed template is accepted only when validation with
  identity parameter symbols succeeds, ensuring it references only callee
  scalar parameters and initial scalar leaves.
- **Implementation:** `crates/compiler/src/prove.rs` replaces
  `MutRefEffect::Scalar` with `Template { template, initial }`, adds
  `collect_initial_scalar_maps`, `instantiate_template`,
  `instantiate_template_sym`, and `instantiate_new_sym`, updates call-site
  preparation and effect validation, and adds unit test
  `summarizes_mut_ref_aggregate_effects` (field mutation, cross-field
  expressions, scalar constructor reset, Bool field from Int comparison, and
  enum reset). New prove fixtures
  `call_summary_mut_ref_aggregate_proved` and
  `call_summary_mut_ref_aggregate_unknown` (changed list field and branching
  field mutation fallbacks). Derived counts: 156 compiler unit tests, 166 UI
  cases, 52 run cases, 66 oracle cases, 38 trace cases, 133 prove cases, 32
  wasm C exports.
- **Canonical docs:** `docs/design.md` records aggregate template transfer and
  fallbacks; `docs/forward-design.md` updates Epic 9 current state, gaps, and
  S4 staging; `docs/plan.md` adds the D150 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D151 — Proof-lite mut-ref static container templates — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation allowing static string and list
  literal templates inside `mut ref` effect transfer. Changed parameters whose
  struct/enum fields are assigned literal strings (including literal
  concatenations) or list literals of modeled elements now validate and
  transfer; unchanged non-scalar subfields still pass through structurally.
  Mutated parameter-backed lists/strings, list element writes, nested mutating
  expressions, branching effects, and unmodeled shapes remain `unknown`. No
  CLI, report-format, language, runtime, or codegen change.
- **Template rules and soundness:** `instantiate_template_sym` and
  `instantiate_new_sym` route `Sym::Str`/`Sym::List` templates through
  `instantiate_static_str` and `instantiate_static_list`.
  `instantiate_static_str` accepts only content-backed strings with no origin
  and constant length (literal or literal-concat). `instantiate_static_list`
  accepts only lists with modeled `items`, constant length equal to item
  count, and no constant/symbolic writes or symbolic havoc; items are
  recursively instantiated with the same scalar parameter/initial-field
  substitutions, preserving caller-independent list literal semantics. Any
  other changed container shape fails template validation/instantiation and
  falls back to `unknown`, so parameter-backed mutation is never guessed.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `instantiate_static_str`, `instantiate_static_list`, and recursive
  `Str`/`List` handling in the template instantiators; extends unit test
  `summarizes_mut_ref_aggregate_effects` with list reset, string clear, and
  nested struct field mutation; updates prove fixtures
  `call_summary_mut_ref_aggregate_proved` (list/string literal resets and
  nested wrapper field mutation) and
  `call_summary_mut_ref_aggregate_unknown` (list element write and branching
  field mutation fallbacks). Derived counts unchanged: 156 compiler unit
  tests, 166 UI cases, 52 run cases, 66 oracle cases, 38 trace cases, 133
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records static container template
  transfer and conservative fallbacks; `docs/forward-design.md` updates Epic 9
  current state, gaps, and S4 staging; `docs/plan.md` adds the D151 milestone
  row and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, and next-slice wording; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D152 — Proof-lite mutable-environment evaluation for nested calls — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation unifying mutating-call writeback
  across expression evaluation. `eval_expr` now takes a mutable symbolic
  environment, and summarized function calls inside arguments, binary
  operands, conditions, struct/enum fields, and statement value expressions
  write scalar/aggregate `mut ref` updates back left-to-right. Nested
  mutating expressions and condition/argument calls no longer fall back solely
  because they are nested; branching/inconsistent effects, mutated
  parameter-backed containers, and unmodeled shapes remain `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Evaluation and soundness:** `prepare_summary_call` evaluates arguments
  through the mutable environment, then builds pre-call callee symbols,
  applies effect templates and caller updates after all `requires`/`ensures`
  evaluation succeeds, and `eval_expr` installs updates before returning call
  results. Short-circuit `and`/`or`, `len`, list/struct/enum literals, unary/
  binary expressions, field/index bases and indices, `place_chain`, loop
  conditions, assignment/return values, and contract checks all evaluate
  left-to-right against the same environment; failed evaluation still drives
  the enclosing state to `unknown` at statement/condition handling sites, and
  tainted arbitrary results keep dependent counterexamples conservatively
  `unknown`. Direct `eval_value_expr`/`eval_summary_call` special cases were
  removed in favor of the single mutable evaluator path.
- **Implementation:** `crates/compiler/src/prove.rs` changes `eval_expr`,
  `prepare_summary_call`, `place_chain`, `eval_loop_cond`, and statement/branch
  evaluator call sites to mutable environments, removes the duplicate
  expression-call helpers, makes loop-invariant/return-state handling mutable
  as needed, extends unit test `summarizes_mut_ref_calls_and_scalar_effects`
  with nested assignment, condition, and call-argument mutation proofs, and
  updates prove fixture `call_summary_mut_ref_proved` with those cases (while
  `call_summary_mut_ref_unknown` retains tainted/branching fallbacks). Derived
  counts unchanged: 156 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 133 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records mutable-evaluation writeback
  and fallbacks; `docs/forward-design.md` updates Epic 9 current state, gaps,
  and S4 staging; `docs/plan.md` adds the D152 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, and next-slice wording; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D153 — Proof-lite mut-ref parameter-backed list element effects — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation adding parameter-backed list
  constant-index write effects to `mut ref` summaries. A summarized callee that
  writes `xs[i] = value` at constant indices on a `mut ref List` parameter
  produces a list effect template whose length equals the initial list length
  and whose `writes` map carries instantiated values; statement/expression
  calls compose those writes into the caller's list state (parameter-backed
  writes map or literal `items` entries). Symbolic-index writes, writes whose
  values depend on initial list elements, mutated strings, and other changed
  container shapes remain `unknown`. No CLI, report-format, language, runtime,
  or codegen change.
- **Substitution and soundness:** scalar substitution maps are generalized
  from `u32` local ids to `LinVar` keys so tagged length/path variables can be
  substituted. Initial/caller list pairing maps the callee initial list length
  variable to the caller list length (supporting length-derived written values
  such as `len(xs)`); template validation with identity arguments requires the
  length to stay structural and all written values to instantiate from callee
  scalar params/initial scalar leaves. Call-site `instantiate_list_template`
  rejects symbolic writes/havoc and symbolic/havoc caller state, preserves the
  caller list identity and existing writes/items, and overrides only written
  constant indices. List literal templates still replace caller state via the
  D151 static path; any unmapped variable or unsafe composition falls back to
  `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` generalizes
  `instantiate_lin`/`instantiate_bf` and substitution maps to `LinVar`, adds
  list length pairing in `collect_initial_scalar_maps`, adds
  `instantiate_list_template`, updates template instantiation for `Sym::List`,
  adds unit test `summarizes_mut_ref_list_element_effects`, and adds prove
  fixtures `call_summary_mut_ref_list_proved` (constant writes, parameter and
  length-derived values, multiple writes, literal caller preservation) and
  `call_summary_mut_ref_list_unknown` (symbolic-index and
  initial-element-dependent writes). Derived counts: 157 compiler unit tests,
  166 UI cases, 52 run cases, 66 oracle cases, 38 trace cases, 135 prove cases,
  32 wasm C exports.
- **Canonical docs:** `docs/design.md` records list element effect composition
  and fallbacks; `docs/forward-design.md` updates Epic 9 current state, gaps,
  and S4 staging; `docs/plan.md` adds the D153 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D154 — Proof-lite mut-ref symbolic-index list element effects — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation extending D153 list element write
  templates to a single exact symbolic-index write (`xs[i] = value`) on a
  `mut ref List` parameter. A callee template with unchanged length, no
  constant writes, and one symbolic-write entry transfers onto pristine
  parameter-backed caller lists by substituting the index and value through
  callee scalar parameters and the caller list length, inserting the symbolic
  override or updating the same already-tracked symbolic key (D142).
  Constant-write/symbolic composition, literal caller lists, conflicting
  symbolic keys, initial-element-dependent values, mutated strings, and other
  changed container shapes remain `unknown`. No CLI, report-format, language,
  runtime, or codegen change.
- **Substitution and soundness:** `instantiate_list_template` gains a
  symbolic branch requiring exactly one template symbolic write, empty
  constant writes, unchanged structural length, and a caller list with no
  literal items, constant writes, or symbolic havoc; the index is
  instantiated with `instantiate_lin` and the value with
  `instantiate_new_sym`, so unmapped callee locals or initial-element path
  variables fail closed. The caller receives the symbolic write only when its
  symbolic-write map is empty or contains exactly that same symbolic key;
  any other caller state returns `None` and summary application stays
  `unknown`. Constant-index templates retain the D153 path and literal list
  templates retain the D151 static path.
- **Implementation:** `crates/compiler/src/prove.rs` adds the symbolic branch
  in `instantiate_list_template`, extends unit test
  `summarizes_mut_ref_list_element_effects` with symbolic write,
  parameter-derived value, same-key update, and constant-plus-symbolic
  composition cases, and updates prove fixtures
  `call_summary_mut_ref_list_proved` (symbolic write, parameter value,
  same-key update) and `call_summary_mut_ref_list_unknown`
  (constant+symbolic composition, literal symbolic caller, conflicting keys,
  initial-element dependence). Derived counts are unchanged: 157 compiler unit
  tests, 166 UI cases, 52 run cases, 66 oracle cases, 38 trace cases, 135 prove
  cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records symbolic-index list effect
  composition and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S4 staging; `docs/plan.md` adds the D154 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D155 — Proof-lite mut-ref parameter-backed string effects — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation adding parameter-backed string
  effects to `mut ref` summaries. A summarized callee whose `mut ref Str`
  parameter, or struct string field, changes through assignment or `+=`
  concatenation produces a string template whose length linear expression and
  structural content origin are instantiated at call sites: callee string
  parameter/initial-field lengths and origins substitute with caller argument
  lengths and origins, literal segments stay literal, and concatenations
  normalize through the existing origin machinery. Literal caller strings,
  string parameters copied across call sites, and struct string fields
  (including concatenating two initial string fields) transfer; strings
  produced by fresh/tainted call results, branching effects, and unmapped
  origins stay `unknown`. No CLI, report-format, language, runtime, or codegen
  change.
- **Substitution and soundness:** template instantiation adds a `str_sub`
  origin map keyed by origin atoms alongside the linear and boolean maps.
  `collect_initial_scalar_maps` pairs initial/caller string lengths and origin
  atoms (including within struct fields), scalar `Str` parameters contribute
  their symbolic length variable and origin atom through `param_syms`, and
  `template_valid_for_function` validates `Str` parameters with identity
  symbols. `instantiate_str_template` accepts static literal templates or
  fully substituted origin templates and converts a substituted single literal
  origin back to literal content only when the length matches and the content
  cap is respected; any unmapped origin atom, conflicting map entry, or
  non-literal template with missing origin falls back to `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` threads the origin map
  through template instantiation, adds `instantiate_str_template`,
  `instantiate_str_origin`, `str_val_from_origin`, and `insert_str_origin`,
  extends `collect_initial_scalar_maps` and `template_valid_for_function` for
  strings, adds unit test `summarizes_mut_ref_string_effects`, and adds prove
  fixtures `call_summary_mut_ref_string_proved` (append, literal caller,
  parameter copy/concatenation, struct field and cross-field concatenation) and
  `call_summary_mut_ref_string_unknown` (fresh-result string and branching
  append). Derived counts: 158 compiler unit tests, 166 UI cases, 52 run cases,
  66 oracle cases, 38 trace cases, 137 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records parameter-backed string effect
  composition and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S4 staging; `docs/plan.md` adds the D155 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D156 — Proof-lite parameter-backed string container effects — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation extending D155 string origin
  substitution to new-value templates used by list element writes, list
  literal resets, and enum payload literals. A summarized callee assigning a
  string parameter or concatenation into a `mut ref List[Str]` constant or
  symbolic index, resetting the list to a literal containing string
  parameters, or constructing a known enum variant with a string parameter
  now instantiates the string length and origin through caller scalar string
  arguments. Fresh/tainted string results and unmapped origins still fall back
  to `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** the origin-atom substitution map is threaded
  through `instantiate_new_sym`, static list instantiation, and
  `instantiate_list_template` (constant and symbolic writes).
  `instantiate_str_value` accepts static literal strings or fully substituted
  origin templates, rejecting mixed content/origin or unmapped origins;
  `instantiate_str_template` delegates to it after the unchanged-initial
  shortcut. List literal items and enum payload fields therefore support
  parameter-backed strings only when every origin atom resolves to a caller
  scalar string parameter or initial field.
- **Implementation:** `crates/compiler/src/prove.rs` threads the string origin
  map through new-value/list/static-list/enum instantiation, adds
  `instantiate_str_value`, removes the static-only string helper, adds unit
  test `summarizes_mut_ref_container_string_effects`, and adds prove fixtures
  `call_summary_mut_ref_string_container_proved` (list element write and
  append, list literal reset, enum payload reset) and
  `call_summary_mut_ref_string_container_unknown` (fresh-result string
  element write). Derived counts: 159 compiler unit tests, 166 UI cases, 52 run
  cases, 66 oracle cases, 38 trace cases, 139 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records container string effect
  composition and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S4 staging; `docs/plan.md` adds the D156 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D157 — Proof-lite mut-ref list value replacements — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation adding list value-replacement
  effects to `mut ref` summaries. When a callee replaces a `mut ref List`
  parameter (or struct list field) with another list parameter or a list
  value whose modeled length differs from the initial target length, the
  replacement list template is instantiated as a fresh value: the callee list
  parameter length variable and length-derived element identities substitute
  with the caller argument length, constant and symbolic writes instantiate
  through caller scalar/string/list arguments, and preserved element shape
  carries over. Fresh/tainted list results, symbolic havoc, and collisions
  between substituted symbolic keys stay `unknown`; in-place constant and
  symbolic writes retain the D153/D154 composition path. No CLI,
  report-format, language, runtime, or codegen change.
- **Substitution and soundness:** scalar list parameters contribute their
  symbolic length variable through `param_syms`, and
  `template_valid_for_function` validates `List` parameters with identity
  length symbols. `instantiate_list_template` treats a template whose length
  differs from the initial target as a value replacement and calls
  `instantiate_list_value`, which instantiates lengths, nested writes, and
  symbolic write keys/values through all substitution maps while rejecting
  symbolic havoc and duplicate substituted keys. `instantiate_new_sym` uses
  `instantiate_list_value` for list values, so nested list/struct/enum values
  are handled recursively; static list literals retain the D151/D156 path.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `instantiate_list_value`, list-parameter mapping in `instantiate_template`
  and `template_valid_for_function`, value-replacement dispatch in
  `instantiate_list_template`, recursive list handling in
  `instantiate_new_sym`, adds unit test
  `summarizes_mut_ref_list_value_replacements`, and adds prove fixtures
  `call_summary_mut_ref_list_replace_proved` (list parameter replacement,
  element identity, written source list, struct list field replacement) and
  `call_summary_mut_ref_list_replace_unknown` (fresh-result list replacement).
  Derived counts: 160 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 141 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records list value-replacement
  composition and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S4 staging; `docs/plan.md` adds the D157 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D158 — Proof-lite mut-ref nested element effects — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation extending D153-D157 effects to
  constant-index nested places rooted at a parameter-backed `mut ref` list.
  Summary templates may contain derived list/field path symbols such as
  `xs[0][1]`, deeper nested indices, or `xs[0].field`; template instantiation
  maps those deterministic path symbols from the callee list parameter length
  to the corresponding path derived from the caller list argument length, so
  nested list and struct element writes compose into caller list writes and
  prove through subsequent nested reads; same-list element-path reads such as
  `xs[0] = xs[1]` also substitute and prove. Literal-backed nested callers,
  path symbols from unmapped bases, and other out-of-fragment nested states
  stay `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** `instantiate_template` records each list
  parameter's caller length as a base map and runs `add_template_path_maps`
  over all symbolic variables in the effect template. Variables carrying the
  path tag decode their base index and path steps, resolve the caller base
  element path from the paired caller length, and replay `path_append` for the
  decoded steps; length-tagged and plain path variables map to the corresponding
  caller length or path variable. Variables from non-path bases or unmapped
  list parameters remain unmapped and fail closed during downstream
  instantiation; constant-length (literal) callers fail path derivation and
  therefore keep nested effects `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds list base tracking in
  `instantiate_template`, adds `add_template_path_maps`, updates the D154
  list-element unit test/fixtures so same-list element reads prove, adds unit
  test `summarizes_mut_ref_nested_element_effects`, and adds prove fixtures
  `call_summary_mut_ref_nested_proved` (nested list, deeper nested list, and
  list-of-struct field writes) and
  `call_summary_mut_ref_nested_unknown` (literal-backed nested caller). Derived
  counts: 161 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases,
  38 trace cases, 143 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nested element effect path
  substitution and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S4 staging; `docs/plan.md` adds the D158 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D159 — Proof-lite mut-ref nested string effects — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation extending D158 nested path
  substitution to string origin atoms. Effects that assign an initial nested
  parameter-backed string element or struct field into another nested place
  (for example `xs[0][1] = xs[0][0].clone()` or
  `xs[0].text = xs[1].text.clone()`) now map the source string's length
  variable and origin atom from the callee list path to the paired caller list
  path, so copied nested strings compare equal to the original caller place.
  Literal-backed nested callers and path origins from unmapped bases remain
  `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** `add_template_path_maps` now additionally
  collects conditional origin atoms from string templates (recursing through
  nested list/struct/enum values) and maps path-tagged atoms through the same
  decoded base/index/steps substitution used for integer variables, recording
  `Atom(caller_path)` in the origin substitution map. Non-path atoms (scalar
  string parameters) and atoms already mapped by initial-field pairing remain
  governed by their existing mappings; unmapped path atoms fail closed during
  string template instantiation.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `collect_sym_origin_atoms`/`collect_origin_atoms`, threads `str_sub` through
  `add_template_path_maps`, adds unit test
  `summarizes_mut_ref_nested_string_effects`, and adds prove fixtures
  `call_summary_mut_ref_nested_string_proved` (nested list string copy and
  list-of-struct string field copy) and
  `call_summary_mut_ref_nested_string_unknown` (literal-backed nested string
  caller). Derived counts: 162 compiler unit tests, 166 UI cases, 52 run cases,
  66 oracle cases, 38 trace cases, 145 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nested string effect path/
  origin substitution and fallbacks; `docs/forward-design.md` updates Epic 9
  current state, gaps, and S4 staging; `docs/plan.md` adds the D159 milestone
  row and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D160 — Proof-lite struct-parameter field path symbols — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation giving struct parameters
  deterministic field/element path symbols so struct-field list elements are
  modelable locally and through summaries. `b.items[0]` reads/writes, struct
  method element writes transferred to callers, literal struct callers,
  length-derived element writes, and nested struct-field list writes now
  prove; copies between two elements of the same struct field list
  (`self.items[0] = self.items[1]`) remain `unknown` pending struct-field path
  substitution. No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** the list-parameter path offset space is
  bounded at 512 parameters and struct parameters use a disjoint offset base
  (`STRUCT_PARAM_BASE = 512`) with field steps encoded through the existing
  path encoding; struct parameter fields are initialized by
  `deterministic_param_sym`, which mirrors the modeled scalar/string/list/
  option/enum/struct field shapes and falls back to fresh symbols for
  unsupported parameter types. Initial-field pairing in summary templates
  continues to map scalar/string/list-field length symbols, and nested field
  paths remain within the existing four-step path budget.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `STRUCT_PARAM_BASE`/`STRUCT_PARAM_MAX`, bounds `LIST_PARAM_MAX` to 512,
  adds `deterministic_param_sym`, initializes struct parameters with it, adds
  unit test `summarizes_mut_ref_struct_field_list_effects`, moves the
  struct-field list-write case from the aggregate unknown fixture to the
  aggregate proved fixture, and adds prove fixtures
  `call_summary_mut_ref_field_list_proved` (direct field element write,
  method transfer, length-derived value, literal caller, nested struct field)
  and `call_summary_mut_ref_field_list_unknown` (same-field element copy).
  Derived counts: 163 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 147 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records struct-parameter field path
  modeling and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S2/S4 staging; `docs/plan.md` adds the D160 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D161 — Proof-lite derived struct-field path substitution — 2026-12-26 — accepted

- **Slice scope:** Epic 9 S4 continuation extending D160 struct-field path
  symbols with derived path substitution. When an initial struct field/list
  path base maps to a caller path base, template symbols extending that base
  now substitute through the caller path: same-field element copies
  (`self.items[0] = self.items[1]`), nested struct-field element copies, and
  string-element copies (`self.texts[0] = self.texts[1].clone()`) prove.
  Literal-backed struct callers and call-result element writes stay `unknown`.
  No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** `add_derived_path_maps` scans existing
  length/path substitution entries and derives mappings for template path
  variables and string origin atoms whose decoded offset matches a mapped base
  and whose steps extend that base's steps; it appends the suffix steps to the
  mapped caller path within the four-step budget. Inserted mappings reuse the
  existing `int_sub`/`str_sub` channels so downstream instantiation still fails
  closed for unmapped bases, non-path literals, or over-budget paths.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `add_derived_path_maps` and calls it after list-parameter path mapping,
  updates the struct-field list test and fixtures so element copies move from
  unknown to proved, adds unit test `substitutes_struct_field_paths`, and adds
  prove fixtures `call_summary_mut_ref_field_path_proved` (same-field element
  copy, nested struct-field copy, string-element copy) and
  `call_summary_mut_ref_field_path_unknown` (literal caller element copy);
  `call_summary_mut_ref_field_list_unknown` now covers a fresh-result element
  write. Derived counts: 164 compiler unit tests, 166 UI cases, 52 run cases,
  66 oracle cases, 38 trace cases, 149 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records derived struct-field path
  substitution and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S2/S4 staging; `docs/plan.md` adds the D161 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-26):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D162 — Proof-lite literal-backed caller paths — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation resolving summary-template path
  symbols against caller literal lists and structs. Element/field copies and
  reads whose callee template reads or copies a caller literal list element
  now prove for `Int`, `Bool`, `Str`, struct, and nested-list literal elements,
  including struct-field literal lists and nested literal callers. Literal
  symbolic-index writes and out-of-range literal element paths stay `unknown`.
  No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** `collect_literal_list_bases` pairs callee
  parameter-list blocks or struct-field list path bases with caller lists that
  have modeled literal items, walking aligned struct fields. `resolve_literal_base`
  picks the most specific base prefix and walks constant index/field steps
  through literal items/fields, failing closed for out-of-range indices,
  symbolic havoc, symbolic writes, or unmodeled fields. `add_literal_path_maps`
  records scalar/length/origin substitutions plus a `sym_sub` container
  identity map; `instantiate_literal_list` applies constant template writes to
  literal items while preserving unchanged literal elements (nested lists and
  strings), and rejects template symbolic writes on literal bases. Boolean
  `BF::Var` path symbols map into `bool_sub` in template/derived path mapping
  so Bool element copy templates validate and instantiate, and unmappable list
  path variables in `add_template_path_maps` are skipped individually while
  downstream instantiation still fails closed for any unmapped variable.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `LiteralListBase`/`LiteralBaseKind`, `collect_literal_list_bases`,
  `resolve_literal_base`, `literal_path_value`, `insert_sym_sub`,
  `add_literal_path_maps`, `collect_sym_bool_vars`/`collect_bf_bool_vars`,
  `literal_list_base`, and `instantiate_literal_list`; threads `sym_sub` and
  `bool_sub` through template instantiation; adds unit test
  `substitutes_literal_caller_paths`; moves literal-caller cases from unknown
  to proved in `summarizes_mut_ref_nested_element_effects`,
  `summarizes_mut_ref_nested_string_effects`, and
  `substitutes_struct_field_paths`; adds prove fixtures
  `call_summary_mut_ref_literal_proved` and `call_summary_mut_ref_literal_unknown`;
  updates `call_summary_mut_ref_field_path_proved`/`_unknown`,
  `call_summary_mut_ref_nested_proved`/`_unknown`, and
  `call_summary_mut_ref_nested_string_proved`/`_unknown` so literal copies move
  to proved and symbolic/out-of-range negatives stay unknown. Derived counts:
  165 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 151 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records literal-backed caller path
  substitution and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S2/S4 staging; `docs/plan.md` adds the D162 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D163 — Proof-lite value-parameter struct fields — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation resolving summary-template paths
  that read fields of value or immutable-`ref` struct parameters against the
  caller's argument struct. Scalar, Bool, Str, nested struct, and list-field
  element/container references through such a parameter now prove for both
  symbolic and literal caller structs, including multiple struct parameters,
  list field copies, immutable-`ref` receiver fields, and the existing
  `compound_overload_unknown`/`reverse_inplace_unknown` overload cases
  (repurposed to branching methods that stay unknown). Value enum
  parameters and literal value-list element references remain `unknown` (the
  latter is the next recorded gap). No CLI, report-format, language, runtime,
  or codegen change.
- **Substitution and soundness:** every struct-typed callee parameter gets a
  root path base at its deterministic per-parameter offset, and
  `resolve_literal_base` walks template field/index steps through the caller
  argument struct (symbolic or literal); symbolic parameter-backed list fields
  resolve constant indices through deterministic list-element symbols, while
  out-of-range literal fields, unmodeled fields, and enum value parameters
  fail closed. Template validation (`template_valid_for_function`) mirrors
  `analyze_function` by building deterministic struct-parameter symbols with
  the same `TypeDefs`, so valid struct-parameter effect templates are accepted
  and unmapped variables still reject the summary.
- **Implementation:** `crates/compiler/src/prove.rs` adds struct-parameter
  root bases in `instantiate_template`, extends `literal_path_value` with
  deterministic list-element fallback for modeled parameter-backed list
  fields, passes `TypeDefs` and `Ty::Struct` deterministic symbols into
  `template_valid_for_function`, adds unit test
  `substitutes_value_parameter_struct_fields`, and adds prove fixtures
  `call_summary_mut_ref_value_params_proved` (symbolic/literal struct fields,
  immutable-`ref` fields, reverse in-place `ref` receiver fields, multiple
  parameters, nested fields, list-field elements and copies) and
  `call_summary_mut_ref_value_params_unknown` (value enum parameter). Derived
  counts: 166 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 153 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records value-parameter struct/base
  resolution and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S2/S4 staging; `docs/plan.md` adds the D163 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D164 — Proof-lite literal value-list arguments — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation exposing literal list value
  arguments to summary-template instantiation. Element/field references into a
  literal value-list parameter (`ys[1]`, `ps[1].x`, `ys[0][1]`), list value
  copies (`xs = ys`), and string/list/struct literal elements now substitute
  into mut-ref effects; literal out-of-range value-list indices stay `unknown`.
  No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** literal value-list parameters register both
  an element-block path base (reusing the parameter list block encoding) and a
  container identity in `sym_sub` keyed by the parameter length variable, so
  `literal_list_base`/`instantiate_literal_list` preserve modeled literal
  items and reject symbolic writes or out-of-range indices. Non-literal value
  lists keep using existing path/length substitution. Conflicting mappings and
  unmapped variables still fail closed.
- **Implementation:** `crates/compiler/src/prove.rs` registers literal list
  parameter bases and `sym_sub` identities in `instantiate_template`, relaxes
  `literal_list_base` to accept parameter length identities, adds unit test
  `substitutes_literal_value_list_arguments`, and adds prove fixtures
  `call_summary_mut_ref_value_list_args_proved` (literal element read, list
  replacement, struct/string/nested-list literal value elements) and
  `call_summary_mut_ref_value_list_args_unknown` (out-of-range literal
  value-list index). Derived counts: 167 compiler unit tests, 166 UI cases, 52
  run cases, 66 oracle cases, 38 trace cases, 155 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records literal value-list argument
  substitution and fallbacks; `docs/forward-design.md` updates Epic 9 current
  state, gaps, and S2/S4 staging; `docs/plan.md` adds the D164 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D165 — Proof-lite constant-instantiated symbolic-index writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation resolving single symbolic-index
  mut-ref list write templates when caller substitution makes the index a
  constant. Constant-index writes through symbolic-index callee parameters now
  transfer onto parameter-backed, literal, struct-field, nested-list, and
  value-list-replacement target lists, including constant-folding expressions
  such as `n - n`; non-constant literal symbolic writes, out-of-range constants,
  and negative constants stay `unknown`. No CLI, report-format, language,
  runtime, or codegen change.
- **Substitution and soundness:** after instantiation, a single symbolic write
  with a constant non-negative index becomes an ordinary constant write:
  literal items update their existing slot (failing closed when out of range),
  and parameter-backed lists insert into the constant `writes` map. Nested
  value instantiation converts constant symbolic keys into `writes` too and
  rejects conflicting constant/symbolic keys; non-constant indices retain the
  existing D154 pristine-list symbolic-write rules and reject literal lists.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `apply_constant_list_write`, accepts template symbolic writes in
  `literal_list_base`, handles constant symbolic writes in
  `instantiate_literal_list`, `instantiate_list_template`, and
  `instantiate_list_value`, adds unit test
  `resolves_constant_instantiated_symbolic_writes`, adds prove fixtures
  `call_summary_mut_ref_constant_index_proved` and
  `call_summary_mut_ref_constant_index_unknown`, and updates the existing
  `field_path_unknown`, `literal_unknown`, and `list_unknown` fixtures so
  literal non-constant-index negative cases remain unknown. Derived counts:
  168 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 157 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records constant-instantiated
  symbolic-index writes and fallbacks; `docs/forward-design.md` updates Epic 9
  current state, gaps, and S2/S4 staging; `docs/plan.md` adds the D165
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D166 — Proof-lite enum parameter and field value transfer — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S3/S4 continuation resolving enum values copied
  through `mut ref` summary effect templates. Enum parameters, struct enum
  fields, and list-enum elements can now be copied into caller-owned enum
  positions (including literal, symbolic, nested-struct, and list callers)
  while preserving the caller enum's discriminant and payload identity;
  enum-dependent branching effects and unsupported payload operations stay
  `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Substitution and soundness:** `instantiate_enum_value` rebuilds known
  enum-variant literals from substituted payloads and copies opaque
  discriminant-bearing enum templates when their discriminant variable maps
  to a caller enum symbol through `sym_sub` (direct enum parameters or
  literal/field path resolution) or to a substituted path variable through
  `int_sub` (parameter-backed list elements). Caller argument enums register
  their callee discriminant key in `sym_sub`; template validation includes
  identity enum parameter symbols so copying an enum parameter into a changed
  aggregate validates. Unmapped enum symbols remain rejected.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `instantiate_enum_value`, routes `instantiate_template_sym` and
  `instantiate_new_sym` enum cases through it, registers enum parameter
  discriminant mappings in `instantiate_template`, and adds enum parameter
  symbols in `template_valid_for_function`; adds unit test
  `substitutes_enum_parameter_and_field_values` and prove fixtures
  `call_summary_mut_ref_enum_proved` and `call_summary_mut_ref_enum_unknown`.
  Derived counts: 169 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 159 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records enum summary value transfer and
  fallbacks; `docs/forward-design.md` updates Epic 9 current state, gaps, and
  S2/S3/S4 staging; `docs/plan.md` adds the D166 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D167 — Proof-lite pure return-expression templates — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation capturing uniform return expressions in
  call summaries. Same-program functions whose every explicit return path
  produces the same modelable value over their parameters/literals now expose
  that value template to call sites, so constructor results (`make_point()`),
  identity functions over scalars/structs/enums/lists, nested calls, and list
  aliases instantiate exactly; branching/multiple-distinct returns, fallthrough,
  and unmodeled expressions keep the arbitrary tainted result fallback. No
  CLI, report-format, language, runtime, or codegen change.
- **Extraction and soundness:** `analyze_function` records each explicit
  `return` expression symbol independently of the `ensures`-only `result`
  local, requires no fallthrough and all return states `ok`, checks that every
  return symbol is identical, and validates a template with identity parameter
  symbols (including deterministic struct paths, enum discriminants, and list
  lengths) before storing `ret_template`. `prepare_summary_call` instantiates
  the template against pre-call argument symbols through the shared
  parameter/literal path substitution maps and keeps exact results untainted so
  genuine failures report `failed`; missing or uninstantiable templates keep
  the fresh tainted arbitrary result (`unknown`). Parameter list aliases pass
  through caller list identity via `sym_sub` (`list_alias_lookup`), preserving
  caller items/writes.
- **Implementation:** `crates/compiler/src/prove.rs` adds `ret_template` to
  `FunctionSummary`/`FunctionAnalysis`, factors `build_template_maps` and
  `identity_param_syms`, adds `instantiate_value_template` and
  `list_alias_lookup`, records explicit return symbols in `ExecCtx`, extends
  unit test `uses_proved_call_summaries_with_tainted_result_fallback` (exact
  `wrong` now `failed`, added branching `wrong_two` as tainted `unknown`),
  updates scalar/string/list/container summary unit tests so exact pure results
  prove and branching fallback helpers keep unknown coverage (scalar wrong
  return contracts now report `failed`), adds unit test
  `instantiates_pure_return_templates`, and adds prove fixtures
  `call_summary_result_template_proved` and
  `call_summary_result_template_unknown`. Derived counts: 170 compiler unit
  tests, 166 UI cases, 52 run cases, 66 oracle cases, 38 trace cases, 161
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records exact return templates and the
  tainted fallback boundary; `docs/forward-design.md` updates Epic 9 current
  state and S4 staging; `docs/plan.md` adds the D167 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the invariant/
  status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D168 — Proof-lite conservative havoc fallback for unknown mut-ref effects — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation for effectful call summaries. When
  a same-program summarized function's `mut ref` effect is unavailable
  (branching mutation, fresh-result assignment, or a template that cannot be
  instantiated), proof-lite now conservatively havocs the caller argument with
  a fresh tainted value instead of discarding the whole statement as unknown.
  Unaffected facts and tautologies prove; clauses depending on the mutated
  value stay `unknown` through taint. No CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** `prepare_summary_call` processes each `mut ref`
  parameter independently: preserved parameters remain unchanged and
  instantiable effect templates still transfer exactly, while a missing or
  uninstantiable effect replaces the caller local and callee post-state symbol
  with a fresh structural copy marked tainted; callee `requires` assumptions
  are still assumed on non-trapping paths, and post-call `ensures` assumptions
  are skipped when any effect was havocked because they may relate the
  mutated parameter to its pre-call value. Exact D167 return templates still
  instantiate when present; otherwise the result stays a fresh tainted symbol
  of the summary return shape. Tainted variables include all havoced fields,
  lengths, origins, discriminants, and elements, so a sat counterexample that
  depends on havoc stays `unknown`, while a tautology or an unaffected-local
  fact can prove without claiming any relationship for the mutated value.
- **Implementation:** `crates/compiler/src/prove.rs` adds `Fresh::fresh_like`
  (shared with the existing `ExecCtx` havoc path) and the per-parameter havoc
  fallback in `prepare_summary_call`; updates proof unit tests
  `summarizes_mut_ref_string_effects` and
  `summarizes_mut_ref_list_value_replacements` so tautological post-call
  clauses prove while added dependent cases stay unknown; updates prove
  fixtures `call_summary_mut_ref_string_unknown` and
  `call_summary_mut_ref_list_replace_unknown` with explicit dependent-unknown
  cases; and adds `call_summary_mut_ref_havoc_proved`. Derived counts: 170
  compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38 trace
  cases, 162 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records the tainted-havoc fallback and
  skipped-ensures boundary; `docs/forward-design.md` updates Epic 9 current
  state and S4 staging; `docs/plan.md` adds the D168 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the invariant/
  status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D169 — Proof-lite path-backed havoc lists and tainted element reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation for havocked list identities.
  Havocked lists (loop-modified list locals/fields and D168 unknown-effect
  caller arguments) now receive deterministic path bases from a finite pool
  after the struct-parameter path range, so constant-index element reads and
  writes survive havoc instead of dropping the state as out of fragment.
  Element reads under a list base tainted by an abstraction or unknown call
  effect taint the deterministic element and derived summary values/args,
  preserving the D168 dependent-counterexample boundary. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** `Fresh::fresh_like` allocates the next path
  base offset in the reserved havoc range (`HAVOC_LIST_BASE`..+256) when
  available and falls back to the prior fresh raw length variable after
  exhaustion; the struct-parameter range shrinks to 256 offsets so the path
  namespace stays disjoint and bounded. Tainted symbols record list base
  offsets recursively; constant-index element reads under those offsets add
  the element's deterministic path variables to the tainted set. Summary call
  arguments that are tainted taint instantiated effects and exact return
  results conservatively. Loop-modified parameter lists and struct-field lists
  now preserve constant-index writes and invariants across loop havoc, while
  clauses that depend on an unknown call's havocked element remain `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` reserves the havoc path
  range, adds `havoc_list_next`, `tainted_list_offsets`, `havoc_list_len`,
  `read_list_element`, `sym_tainted`, `list_base_offset`, and
  `collect_list_offsets`; switches constant-index element reads/writes to the
  taint-aware reader; taints summary effects/results for tainted arguments;
  updates unit test `summarizes_mut_ref_container_string_effects` (tautology
  proves, new dependent case stays unknown); updates prove fixture
  `call_summary_mut_ref_string_container_unknown` with an explicit dependent
  case; and adds `loop_havoc_list_proved` (parameter-list length/invariant,
  element-invariant, and struct-field-list cases). Derived counts: 170
  compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38 trace
  cases, 163 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records path-backed havoc lists and
  tainted element/argument propagation; `docs/forward-design.md` updates Epic
  9 current state and S2/S4 staging; `docs/plan.md` adds the D169 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D170 — Proof-lite reverse operator call summaries — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation for operator-overload expression
  calls. Ordinary `ReverseCall` expressions (`left + user` desugared to
  `user.op_radd(left)`) now evaluate through the same-program call summary
  infrastructure as ordinary calls: the left operand is evaluated first, then
  the receiver, while callee parameters receive `[receiver, operand]` in
  declaration order. Exact return templates, tainted fallback results, and
  `mut ref` effect writeback apply with reverse-call evaluation order; short
  circuit `ShortCircuitReverseCall`/`ShortCircuitForwardCall` forms remain out
  of fragment. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `prepare_summary_call` factors an inner
  `prepare_summary_call_with_args` over pre-evaluated argument symbols and
  optional caller locals. `eval_expr` for `ReverseCall` evaluates `operand`
  then `receiver`, builds receiver-first argument symbols/locals, and invokes
  the shared summary preparation/taint/effect logic. Missing summaries, missing
  local targets for `mut ref` parameters, and short-circuit forms remain
  `unknown`; exact templates report genuine `failed` clauses, branching
  methods keep tainted arbitrary results (`unknown`), and tainted arguments
  propagate taint into reverse-call results/effects.
- **Implementation:** `crates/compiler/src/prove.rs` extracts
  `prepare_summary_call_with_args`, adds the `ExprKind::ReverseCall` summary
  evaluation path, adds unit test
  `models_reverse_operator_calls_through_summaries`, repurposes prove fixture
  `reverse_unknown` to a branching reverse method (still unknown), and adds
  `reverse_operator_proved` (parameter, literal, and pre-evaluated variable
  reverse calls). Derived counts: 171 compiler unit tests, 166 UI cases, 52 run
  cases, 66 oracle cases, 38 trace cases, 164 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records reverse-call summary evaluation
  and short-circuit exclusion; `docs/forward-design.md` updates Epic 9 current
  state and S4 staging; `docs/plan.md` adds the D170 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the invariant/
  status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D171 — Proof-lite short-circuit operator call summaries — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation for short-circuit boolean operator
  expressions. Forward `ShortCircuitForwardCall` (`user and bool` / `user or
  bool`) and reverse `ShortCircuitReverseCall` (`bool and user` / `bool or
  user`) now leave the proof-lite fragment only when necessary: decisive
  constant operands short-circuit to the deciding Bool without the method call
  (reverse also skips evaluating the receiver), and non-decisive calls through
  side-effect-free, contract-free operator methods are modeled through the
  same-program call summary infrastructure. Methods with `mut ref` parameters
  or `requires`/proved `ensures` clauses, missing summaries, and reverse
  receivers containing user calls remain out of fragment. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** `eval_expr` evaluates forward receiver then
  operand and reverse operand first; decisive constants (`False` for `and`,
  `True` for `or`) return the deciding Bool without evaluating/summarizing the
  skipped path. Non-decisive calls require a two-parameter summary with no
  `mut ref` parameters and no summary clauses, then combine the evaluated Bool
  operand with the summarized method result (`operand and method` for `and`,
  `operand or method` for `or`) so the symbolic short-circuit rule stays sound;
  taint from tainted arguments propagates through the shared summary logic and
  dependent counterexamples stay `unknown`. Exact return templates expose
  genuine counterexamples as `failed`, while branching/unmodeled method results
  remain tainted arbitrary symbols (`unknown`). Reverse receivers must be
  side-effect free because receiver evaluation is conditional on the left
  operand.
- **Implementation:** `crates/compiler/src/prove.rs` adds the
  `ShortCircuitForwardCall`/`ShortCircuitReverseCall` evaluation arms,
  `short_circuit_decisive` and `eval_short_circuit_method` helpers, unit test
  `models_short_circuit_operator_calls_through_summaries`, repurposes prove
  fixtures `forward_boolean_short_circuit_unknown`,
  `operator_boolean_unknown`, and `operator_reverse_boolean_unknown` to
  branching operator methods (still unknown), and adds
  `short_circuit_operator_proved` (decisive and summarized forward/reverse
  cases). Derived counts: 172 compiler unit tests, 166 UI cases, 52 run cases,
  66 oracle cases, 38 trace cases, 165 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records short-circuit operator summary
  evaluation and exclusions; `docs/forward-design.md` updates Epic 9 current
  state and S4 staging; `docs/plan.md` adds the D171 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the invariant/
  status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D172 — Proof-lite loop call-mutation havoc — 2026-12-27 — accepted

- **Slice scope:** Soundness fix for proof-lite loop invariant preservation.
  Loop preservation previously havoced only locals assigned directly in the
  loop body; a local mutated only through a summarized or unmodeled call with
  a `mut ref` argument (including method receivers, operator calls, or nested
  expressions and loop conditions) kept its stale pre-loop value during
  preservation checking. A loop such as `while i < n: inc(x); i = i + 1`
  with `requires x == 0`, invariant `x <= 5`, and body `inc(x)` could prove an
  invalid postcondition using the stale pre-loop `x`. Loop analysis now
  conservatively havocs every local roots passed to `mut ref` parameters by
  any call/operator expression in loop conditions, invariants, and bodies.
  No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `collect_mut_ref_sites` derives each HIR
  function's `mut ref` parameter positions from `Function.locals` kinds and is
  threaded into proof analysis. `collect_mutated_expr` recursively scans all
  expression forms, mapping each `ExprKind::Call` user function, `ReverseCall`,
  `ShortCircuitReverseCall`/`ShortCircuitForwardCall` receiver/operand, and
  `OperatorCompoundPlace` target/value argument order to the callee's `mut ref`
  parameter positions and adding the root locals of those arguments.
  `collect_modified_stmts` scans every statement's embedded expressions
  (assignments, places, swaps, parallel targets, returns, conditions,
  matches, assertions, nested loops/matches) in addition to direct targets,
  and loop invariant setup adds the current loop condition and invariants.
  Missing/unmodeled function signatures are still covered because sites come
  from HIR declarations rather than summary availability. Unaffected loop
  proofs remain proved; counterexamples from call-mutated locals stay
  `unknown` with `LoopInvariant`.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `Fresh::mut_ref_sites`, `collect_mut_ref_sites`, `collect_call_mutated_locals`,
  `collect_mutated_expr`, extended `collect_modified_stmts`, and threads the
  sites through `prove`, `strip_proved_checks`, `compute_function_summaries`,
  and `analyze_function`. Adds unit test `havocs_loop_call_mutated_locals`
  (direct call, method call, condition call, and unaffected invariant), adds
  prove fixtures `loop_call_havoc_unknown` and `loop_call_havoc_proved`.
  Derived counts: 173 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 167 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records loop call-mutation havoc;
  `docs/forward-design.md` updates Epic 9 current state and loop-invariant
  guidance; `docs/plan.md` adds the D172 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D173 — Proof-lite distinct symbolic list write keys — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation for symbolic list-element writes.
  Previously a modeled parameter-backed list could track only one symbolic
  write key (plus same-key updates); a second distinct symbolic key such as
  `xs[i]` followed by `xs[i + 1]` fell out of fragment. Proof-lite now tracks
  multiple symbolic write keys when each new key's linear index differs from
  every existing tracked key by a nonzero constant, so provably disjoint
  symbolic writes compose exactly while aliasable distinct keys remain
  `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `symbolic_keys_disjoint` compares normalized
  linear index expressions and accepts only a constant difference with
  nonzero value (for example `i + 1` versus `i`); linear equality reuses the
  existing key update. `symbolic_list_store` still requires a pristine list
  (no constant writes, literal items, or symbolic havoc), adds the same
  non-trapping index bounds, and rejects any key that could alias an existing
  tracked key. Reads at tracked keys return exact stored values; unrelated
  symbolic reads remain deterministic tainted arbitrary elements, and
  constant reads/writes or later aliasable writes leave the state `unknown`.
  Genuine mismatches after exact symbolic writes still report `failed`.
- **Implementation:** `crates/compiler/src/prove.rs` updates
  `symbolic_list_store`, adds `symbolic_keys_disjoint` and unit test
  `models_distinct_symbolic_list_write_keys` (two/three constant-offset keys,
  same-key update, nested struct fields, genuine failed value, aliasable
  unknown), and adds prove fixture `symbolic_distinct_write_proved`. Derived
  counts: 174 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 168 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records constant-offset symbolic key
  tracking; `docs/forward-design.md` updates Epic 9 state, gaps, and S2
  staging; `docs/plan.md` adds the D173 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D174 — Proof-lite compound-assignment RHS mutation order — 2026-12-27 — accepted

- **Slice scope:** Soundness fix for proof-lite local compound assignment
  evaluation order. `x += rhs` previously read the old target value before
  evaluating `rhs`, while interpreter/native semantics evaluate the RHS first
  and then read the possibly mutated target. With a summarized RHS call such
  as `y += bump(y)` (where `bump` mutates `y`), proof-lite false-proved a
  stale `y + 10` postcondition and false-failed the actual `y + 11` result.
  Local compound assignment now evaluates the RHS first, then reads the old
  target value from the updated environment, then applies the binary
  operation and stores the result. No CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** The local-target branch of
  `Stmt::CompoundAssign` evaluates the RHS through the shared mutable
  environment, removes the target and reports `unknown` on failure, then
  reads the current target symbol before `eval_binary`; field/list-element
  place branches already evaluated the RHS and place indices before reading
  the old place value. Existing non-mutating compound proofs are unchanged,
  while mutating RHS calls now expose genuine failures and prove the actual
  runtime value.
- **Implementation:** `crates/compiler/src/prove.rs` reorders local
  `Stmt::CompoundAssign` evaluation and adds unit test
  `models_local_compound_rhs_mutation_order` plus prove fixture
  `compound_rhs_mutation` (stale expectation fails, actual expectation
  proves). Derived counts: 175 compiler unit tests, 166 UI cases, 52 run
  cases, 66 oracle cases, 38 trace cases, 169 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records compound-assignment evaluation
  order in proof-lite; `docs/forward-design.md` updates Epic 9 current state;
  `docs/plan.md` adds the D174 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D175 — Proof-lite built-in boolean short-circuit side-effect gating — 2026-12-27 — accepted

- **Slice scope:** Soundness fix for proof-lite evaluation of built-in
  `and`/`or` expressions. `eval_expr` previously evaluated both operands
  unconditionally, so a right operand that mutated caller locals through a
  summarized `mut ref` call applied those mutations to the proof state even
  when a decisive left operand short-circuits and runtime skips the call. A
  function `skipped_mutation` with `requires y == 1; ensures y == 0; z =
  False and clear(y)` false-proved `y == 0`, while runtime short-circuits and
  leaves `y == 1`. Built-in boolean short-circuit evaluation now skips
  decisive constant right operands and keeps symbolic-left right operands
  with potential `mut ref` call mutations out of fragment; bounds from
  evaluated right operands remain conditional on the left operand as before
  (D076). No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** For `BinOp::And`/`BinOp::Or`, `eval_expr`
  evaluates the left operand first; when the left symbol is `BF::Const` and
  decisive (`False` for `and`, `True` for `or`), it returns that constant
  without evaluating the right expression, so skipped side effects and traps
  do not affect the proof state. When the left symbol is symbolic and the
  right expression may mutate caller locals (`expr_may_mutate_locals` scans
  calls/operators whose `mut ref` parameter positions receive local
  arguments, using the D172 `mut_ref_sites` map), evaluation returns `None`
  (`unknown`, `OutOfFragment`) instead of applying conditional side effects.
  Constant non-decisive left operands (`True and rhs`, `False or rhs`) always
  evaluate the right expression because runtime always does. Non-mutating
  right operands keep the existing conditional-bounds behavior, so existing
  proofs remain unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` updates the
  `BinOp::And`/`BinOp::Or` arm of `eval_expr`, adds
  `expr_may_mutate_locals`, unit test
  `models_boolean_short_circuit_side_effects`, and prove fixture
  `boolean_short_circuit_side_effects` (skipped mutation fails, skipped
  invariant proves, always-run proves, symbolic-left mutating RHS is unknown,
  non-mutating symbolic RHS proves). Derived counts: 176 compiler unit tests,
  166 UI cases, 52 run cases, 66 oracle cases, 38 trace cases, 170 prove
  cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records short-circuit side-effect
  gating; `docs/forward-design.md` updates Epic 9 current state and S4
  staging; `docs/plan.md` adds the D175 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D176 — Proof-lite deferred operand local reads — 2026-12-27 — accepted

- **Slice scope:** Soundness fix for proof-lite expression evaluation order
  relative to lowering. Lowering emits subexpression statements left-to-right
  but keeps plain copy-local operands as `Operand::Local(id)` and reads them
  only when the final MIR instruction executes. A later sibling expression
  that mutates that local through a `mut ref` call therefore changes the
  earlier operand at runtime, while proof-lite captured its pre-mutation
  symbol. Confirmed false proofs: `xs[bump_idx(xs, 0)]` proved the old element,
  `x + bump_int(x)` proved the old `x`, `pair(x, bump_ret(x))` and
  `Pack(x, bump_ret(x))` used stale `x`, and `xs[bump_ret2(x)] = x` stored the
  stale RHS. Proof-lite now refreshes deferred plain-local operands from the
  post-evaluation environment and conservatively rejects nested place steps
  whose earlier index local is mutated by a later index expression. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `collect_mutated_locals` derives the set of
  caller locals mutating calls/operators (`mut ref` parameter positions bound
  to variable arguments, using the D172 `mut_ref_sites` map) may change;
  `suffix_mutated_locals` computes later-sibling mutation sets and
  `refresh_deferred_local` replaces a captured symbol for a plain
  `ExprKind::Local` operand when a later sibling can mutate it. Applied to
  non-short-circuit binary operands, user-call argument evaluation,
  `ReverseCall` operands, forward short-circuit receiver operands,
  struct/enum literal fields, index reads (evaluating a mutating index before
  a plain local/field base, with nested bases staying out of fragment), and
  place/compound-assignment RHS values. `place_chain` tracks deferred plain
  local index operands and rejects place chains where a later index expression
  can mutate an earlier deferred index local. Runtime probes confirmed the
  corrected values (11, 12, 27, 27, 2) match native/interpreter execution.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `collect_mutated_locals`, `mutated_locals`, `suffix_mutated_locals`,
  `refresh_deferred_local`, `is_plain_place_chain`, and `place_chain_inner`,
  and updates binary/call/reverse/short-circuit/literal/index/place-chain
  evaluation. Adds unit test `models_deferred_operand_reads` and prove fixture
  `deferred_operand_reads` (proved/failed/unknown cases). Derived counts: 177
  compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38 trace
  cases, 171 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records deferred operand refresh and
  nested-place exclusion; `docs/forward-design.md` updates Epic 9 current
  state and S4 staging; `docs/plan.md` adds the D176 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D177 — Proof-lite failed literal-field mutation gating — 2026-12-27 — accepted

- **Slice scope:** Soundness fix for proof-lite evaluation of struct and enum
  literal field expressions. A field expression that evaluated out of fragment
  returned `None`, but `StructLit`/`EnumLit` kept it as an unknown field and
  preserved the rest of the modeled environment. When that failed expression
  contained an unmodeled call with `mut ref` arguments (for example a
  `Vector`-returning function with a `mut ref Int` parameter), proof-lite kept
  stale locals while runtime applied the mutations: `p = Pair(x, bump_vec(x))`
  with `requires x == 1; ensures x == 1` false-proved even though runtime
  mutated `x` to 2 (runtime probe confirmed 22 for `x * 10 + p.a`). Proof-lite
  now returns out of fragment for a struct/enum literal when a field
  expression fails to evaluate and may mutate caller locals through `mut ref`
  calls; non-mutating unsupported field values still keep other fields'
  facts. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `ExprKind::StructLit` and `ExprKind::EnumLit`
  evaluate fields sequentially; if a field returns `None` and
  `expr_may_mutate_locals` reports potential `mut ref` mutation for that field
  expression (including nested argument calls from the D172 HIR mut-ref site
  map), the whole expression returns `None` so the enclosing statement poisons
  the proof state instead of retaining stale locals. Deep mutation through an
  unmodeled call argument such as `make_vec(bump_ret(x))` is covered because
  `collect_mutated_locals` recurses into call arguments. Successful field
  values still receive D176 deferred plain-local refresh.
- **Implementation:** `crates/compiler/src/prove.rs` gates failed field
  evaluation in `EnumLit`/`StructLit`, adds unit test
  `rejects_failed_literal_fields_with_mutating_calls` (struct/enum direct
  mutation, nested argument mutation, and a non-mutating unsupported-field
  proof), and adds prove fixture `literal_failed_field_mutation` (one proved,
  three unknown). Derived counts: 178 compiler unit tests, 166 UI cases, 52
  run cases, 66 oracle cases, 38 trace cases, 172 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records failed literal-field mutation
  gating; `docs/forward-design.md` updates Epic 9 current state and S4
  staging; `docs/plan.md` adds the D177 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D178 — Proof-lite contract-clause mutation tracking — 2026-12-27 — accepted

- **Slice scope:** Soundness fix for proof-lite treatment of side effects in
  `requires`/`ensures` clauses. Three confirmed false proofs were fixed:
  (1) function `mut ref` effect summaries compared post-body values against a
  snapshot taken after `requires` evaluation, so a callee whose `requires`
  mutated a `mut ref` parameter reported `Preserved` and the caller kept a
  stale value (`caller` proved `y == 1` while runtime left `y == 2`);
  (2) a failed `requires`/`ensures` expression that could mutate locals
  (for example an unmodeled vector-returning `mut ref` call) left the modeled
  environment stale, so later contract clauses and caller summaries used
  pre-mutation values (`requires x == 1; requires len(bump_vec(x)) == 2;
  ensures x == 1` proved, and a callee with unmodeled mutating `ensures`
  reported `Preserved` to its caller); (3) call-site summary evaluation
  mutated the pre-call argument environment with `requires` effects before
  instantiating return templates, and ignored failed mutating `requires`/
  `ensures` assumptions. No CLI, report-format, language, runtime, or codegen
  change.
- **Semantics and soundness:** `analyze_function` captures `initial_mut`
  values from `initial_env` before evaluating `requires`, evaluates
  `requires` clauses sequentially on the mutable environment, and marks the
  initial state unknown when a failed clause expression may mutate locals via
  `mut_ref_sites` (skipping stale refinements). The `ensures` loop evaluates
  clauses sequentially on each return state and marks a state unknown when a
  failed clause may have skipped mutations, so later clauses, return
  templates, and `mut ref` effects cannot use stale values. Summary evaluation
  (`prepare_summary_call_with_args`) snapshots `pre_call` arguments for
  effect-template and return-template instantiation, evaluates `requires`
  assumptions sequentially in a separate `requires_env`, and returns
  out-of-fragment when a failed `requires` or `ensures` assumption may mutate
  locals; modeled `requires`/`ensures` mutations still transfer through
  effect templates to caller locals. Runtime probes confirmed caller values
  of 2 for both `requires` and `ensures` mutation cases.
- **Implementation:** `crates/compiler/src/prove.rs` updates
  `analyze_function` and `prepare_summary_call_with_args`, adds unit test
  `models_contract_clause_side_effects`, and adds prove fixture
  `contract_clause_mutations` (7 proved, 2 failed, 3 unknown). Derived counts:
  179 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 173 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records contract-clause mutation
  tracking; `docs/forward-design.md` updates Epic 9 current state and S4
  staging; `docs/plan.md` adds the D178 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D179 — Proof-lite list-literal item side effects — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 precision continuation for list literals. Proof-lite
  previously modeled a list literal only when every item was free of user
  calls, so `[x, bump_ret(x)]` or `[compute()]` fell out of fragment even when
  the calls had summaries. Lowering evaluates items left to right into the
  final `ListLit` instruction, keeping plain copy-local items as deferred
  operands whose reads happen after later items may mutate them. Proof-lite now
  evaluates list-literal items sequentially with summaries and side effects,
  refreshes deferred plain copy-local items from the post-item environment,
  gates failed items that may mutate locals through `mut ref` calls, keeps
  non-mutating unknown items and the literal length, and leaves vector
  literals out of fragment. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** `ExprKind::ListLit` returns `None` for vector
  literal types; otherwise it evaluates every item with `eval_expr`, returns
  `None` when an item fails while `expr_may_mutate_locals` reports potential
  mutation (the D177 gating rule), computes `suffix_mutated_locals`, and
  refreshes plain copy-local items via `refresh_deferred_local`. Runtime probes
  confirmed `[x, bump_ret(x)]` yields `27` and `[bump_ret(x), x]` yields `72`
  for `x * 10` combination from `x = 1`; stale expectations fail, actual
  expectations prove, and passing the literal to a summarized function proves
  the composed value. Existing fixture `list_element_unknown/call_elem`
  (`[compute()]`) now proves as a genuine precision improvement.
- **Implementation:** `crates/compiler/src/prove.rs` updates the `ListLit`
  arm, adds unit test `models_list_literal_side_effects`, adds prove fixture
  `list_literal_side_effects` (3 proved, 2 failed, 1 unknown), and updates
  fixture `list_element_unknown` (`call_elem` proved; 1 proved, 0 failed, 4
  unknown). Derived counts: 180 compiler unit tests, 166 UI cases, 52 run
  cases, 66 oracle cases, 38 trace cases, 174 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records list-literal item evaluation;
  `docs/forward-design.md` updates Epic 9 current state and S4 staging;
  `docs/plan.md` adds the D179 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D180 — Proof-lite discarded expression-statement side effects — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 precision continuation for discarded expression
  statements. Proof-lite previously handled only function-call expression
  statements through summaries and a narrow side-effect-free `print`/`len`
  case; other non-function expression statements (for example
  `print(bump_ret(x))`, `len(bump_list(xs))`, or a mutating call whose value
  is discarded) fell out of fragment even when their argument effects were
  modeled. The statement path now evaluates non-function expressions through
  `eval_expr` (including modeled `print` argument evaluation), applies
  modeled side effects and bounds, gates failed expressions that may mutate
  locals out of fragment, and leaves locals unchanged for failed
  side-effect-free expressions. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** `Stmt::Expr` keeps the existing
  `Callee::Function` summary path (with result-discard ensure filtering) and
  for other expressions computes `expr_may_mutate_locals` (D175/D176),
  evaluates `print` arguments with the same per-argument mutation gate, and
  otherwise calls `eval_expr` on the discarded expression. A successful or
  side-effect-free failed evaluation preserves the modeled state and bounds;
  a failed evaluation that may mutate locals marks the state unknown
  (`OutOfFragment`). Runtime probe confirmed discarded print and mutating
  `len` argument effects; stale expectations fail, actual expectations prove,
  and unmodeled mutating discarded calls stay unknown.
- **Implementation:** `crates/compiler/src/prove.rs` updates the `Stmt::Expr`
  handling, adds unit test `models_discarded_expression_side_effects`, and
  adds prove fixture `discarded_expression_effects` (3 proved, 1 failed, 1
  unknown). Derived counts: 181 compiler unit tests, 166 UI cases, 52 run
  cases, 66 oracle cases, 38 trace cases, 175 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records discarded expression-statement
  evaluation; `docs/forward-design.md` updates Epic 9 current state and S4
  staging; `docs/plan.md` adds the D180 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D181 — Proof-lite nested index-read side effects — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 precision continuation for mutating-index reads.
  Proof-lite previously handled a mutating index expression only when the base
  place chain was a plain local/field chain and fell out of fragment for
  nested place chains such as `xs[0][bump_zero(k)]`, even when the index
  mutation affected an unrelated local. Mutating-index reads now build the
  full nested place chain with the D176 deferred-index rules and read the
  final place from the post-index environment via `read_place_path`, so
  unrelated nested mutations verify while an earlier nested plain-local index
  that a later index mutates still stays out of fragment. The obsolete
  `is_plain_place_chain` helper is removed. No CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** `ExprKind::Index` evaluates the full place
  chain through `place_chain` when `expr_may_mutate_locals(index)` is true,
  then reads the root symbol from the updated environment with
  `read_place_path` (including bounds and symbolic-index handling). Nested
  deferred index locals mutated by a later index are rejected by
  `place_chain_inner` as in D176. Runtime probes confirmed nested read values
  of 7 for unrelated index mutation, base-mutation, and deferred-index
  mutation cases; proof proves the first two, fails the stale expectation, and
  keeps the deferred-index case unknown.
- **Implementation:** `crates/compiler/src/prove.rs` updates the
  `ExprKind::Index` arm, removes `is_plain_place_chain`, adds unit test
  `models_nested_index_side_effects`, and adds prove fixture
  `nested_index_side_effects` (2 proved, 1 failed, 1 unknown). Derived counts:
  182 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 176 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nested mutating-index place
  reads; `docs/forward-design.md` updates Epic 9 current state and S4
  staging; `docs/plan.md` adds the D181 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D182 — Proof-lite nested fresh-list constant-index writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-write composition continuation. Proof-lite
  previously recorded constant-index writes (`xs[i][0] = 5`) only on lists
  whose length carried a parameter or path identity, so freshly modeled nested
  lists from `fresh_for_shape` fell out of fragment even when both the write
  and its read-back were exact. Exact constant-index writes now record into
  the `writes` map on arbitrary fresh-shape lists, and reads of written
  indices read the stored value, while unwritten indices, other symbolic keys,
  deeper uncached paths, and parameter-backed path-depth/index guards keep
  their existing `unknown` results. No CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** `write_place_path` adds a `fresh_shape_list`
  check for lists whose single length variable is a tagged length without a
  path tag and outside the parameter length range. For such lists, a
  constant-index write with no nested remainder stores the exact value in
  `writes` after the non-trapping bounds check, and a nested remainder still
  requires an existing modeled element. Parameter/path-backed lists keep the
  previous `read_list_element` depth/index guards. Runtime probes confirmed
  native and trace values of 5 and 12 for nested symbolic-key writes and
  compound updates; proof proves write/read-back, same-key overwrite,
  compound update, field-list writes, and list overwrite, reports `failed`
  for a wrong constant-index value, and stays `unknown` for unwritten indices,
  other keys, and deeper nested writes.
- **Implementation:** `crates/compiler/src/prove.rs` updates the
  `PlaceStep::Index` write path, adds the `fresh_shape_list` helper and unit
  test `models_fresh_nested_list_writes`, and adds prove fixture
  `nested_fresh_list_writes` (5 proved, 1 failed, 3 unknown). Derived counts:
  183 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 177 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records fresh-shape nested list writes
  and their unwritten-index boundary; `docs/forward-design.md` updates Epic 9
  current state and S4 staging; `docs/plan.md` adds the D182 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D183 — Proof-lite deeper fresh-list constant-index writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-write composition continuation after
  D182. Constant-index writes whose path continues below a freshly modeled
  nested list (for example `xs[i][0][1] = 5`, `xs[i][0].x = 7`, or a compound
  update at depth three) previously stopped because the unwritten intermediate
  element required a parameter/path-derived deterministic identity. The fresh
  nested-element write path now synthesizes the intermediate element from the
  list's `elem_shape` and records exact writes in the synthesized element's
  `writes` map, while tainting the synthesized element so counterexamples that
  depend on its arbitrary parts stay `unknown`. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** in `write_place_path`'s fresh-shape
  constant-index branch, a missing `writes` entry is created with
  `fresh_for_shape(elem_shape)` followed by `taint_sym`, then the recursive
  write continues with normal bounds and per-step checks. Exact stored values
  and field/list updates read back correctly, unwritten sibling indices and
  other outer symbolic keys remain `unknown`, constant-index wrong values
  remain `failed`, and symbolic-index counterexamples depending on the tainted
  synthesized element remain `unknown`. Native and trace probes confirmed
  depth-three writes produce the expected values (5) and update the target
  nested slot.
- **Implementation:** `crates/compiler/src/prove.rs` updates the
  fresh-shape `PlaceStep::Index` write branch, adds unit test
  `models_deeper_fresh_nested_list_writes`, adds prove fixture
  `deeper_fresh_list_writes` (4 proved, 1 failed, 3 unknown), and updates
  `nested_fresh_list_writes` (`deeper_write` now proves; 6 proved, 1 failed,
  2 unknown). Derived counts: 184 compiler unit tests, 166 UI cases, 52 run
  cases, 66 oracle cases, 38 trace cases, 178 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records deeper fresh-shape nested list
  writes and their taint boundary; `docs/forward-design.md` updates Epic 9
  current state and S4 staging; `docs/plan.md` adds the D183 milestone row
  and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D184 — Proof-lite multi-key symbolic-list summary transfer — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 symbolic-write summary continuation. `mut ref`
  list summaries previously transferred only a single symbolic-index write
  onto a pristine parameter-backed caller list (D154/D165), leaving callees
  that write multiple constant-offset symbolic keys (`xs[i] = 5; xs[i + 1] =
  6`) unknown at call sites even when the writes were disjoint. Multi-key
  symbolic writes now compose onto pristine parameter-backed caller lists when
  instantiated keys are all non-constant, distinct, and disjoint from tracked
  caller keys by nonzero constant offsets (or all constant, applied as exact
  distinct writes). Literal caller lists likewise accept multiple symbolic
  template writes when every instantiated index is a distinct in-range
  non-negative constant. Mixed constant/symbolic instantiated keys, duplicate
  instantiated keys, aliasable keys, and non-pristine caller lists stay out of
  fragment. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `instantiate_list_template` instantiates every
  template symbolic write (rejecting duplicate instantiated keys), branches
  all-constant instantiations through exact `apply_constant_list_write`
  updates, and for all-symbolic instantiations merges keys only when each new
  key equals an existing tracked key or differs from every tracked key by a
  nonzero constant; `instantiate_literal_list` applies multiple constant-
  instantiated keys to literal items with duplicate/out-of-range/negative
  checks. Runtime probes confirmed caller values of 5/6 for the two-key
  summary and literal-caller execution; proof proves two/three-key transfer,
  overlapping repeated calls with latest-value semantics, and parameter/
  literal constant callers, reports `failed` for wrong-value expectations,
  and keeps aliasable two-call keys unknown.
- **Implementation:** `crates/compiler/src/prove.rs` updates
  `instantiate_list_template` and `instantiate_literal_list`, adds unit test
  `transfers_multi_key_symbolic_list_summaries`, and adds prove fixture
  `multi_key_summary_transfer` (5 proved, 3 failed, 1 unknown). Derived
  counts: 185 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 179 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records multi-key symbolic summary
  transfer and its alias/mixed-key boundaries; `docs/forward-design.md`
  updates Epic 9 current state and S4 staging; `docs/plan.md` adds the D184
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D185 — Proof-lite linear equality path refinement — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 path/refinement precision continuation. Path
  refinement previously handled only single-variable equalities that resolve
  to an integer constant (D140), so equalities such as `b == a + 1` did not
  rewrite environment symbols or path conditions. Proof-lite now refines one
  `+1`/`-1`-coefficient variable of a multi-variable linear equality implied by
  `requires`, an `if`/`else` branch, or an `assert` to the negated linear rest,
  while preserving existing single-variable constant refinement (including
  divisible non-unit coefficients). This lets local symbolic list writes
  through related parameters be recognized as disjoint and lets callers pass
  constant-offset parameter pairs to summarized `mut ref` callees. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `collect_refinements` records
  `(LinVar, Lin)` replacements, deriving a replacement only when the equality
  difference has a `±1` coefficient variable and negating the remaining linear
  expression; existing single-variable constant extraction is unchanged.
  `substitute_sym`, `refine_state`, and initial `requires` refinement apply
  sequential replacements through `Lin::substitute_lin_var` /
  `bf_substitute_lin`, updating later pending replacements so chained
  equalities eliminate variables without reintroducing them. Disjunctions,
  non-unit multi-variable coefficients, and non-equality conditions remain
  unrefined. Runtime probes confirmed `xs[a]`/`xs[b]` writes with `b == a + 1`
  produce values 5/6 and sum 11; proof proves local/caller/branch/chained
  cases, reports `failed` for wrong arithmetic expectations, and keeps an
  unrelated `a + 1` read unknown.
- **Implementation:** `crates/compiler/src/prove.rs` generalizes
  `collect_refinements`/`refine_state`/`substitute_sym`, adds linear
  substitution helpers, removes obsolete constant-only helpers, adds unit
  test `refines_linear_path_equalities`, and adds prove fixture
  `linear_equality_refinement` (6 proved, 1 failed, 1 unknown). Derived
  counts: 186 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 180 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records linear equality path
  refinement; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D185 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D186 — Proof-lite scaled-coefficient linear equality refinement — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 refinement continuation after D185. Linear
  equality refinement previously required a `+1`/`-1` variable coefficient for
  multi-variable equalities, so scaled relations such as `2 * a == 2 * b` or
  `2 * a == 2 * b + 2` did not rewrite symbols or symbolic list keys. Proof-
  lite now refines the first variable whose nonzero coefficient exactly
  divides every remaining coefficient and the constant, producing the negated
  rest divided by that coefficient; single-variable constant refinement is
  subsumed with the same behavior. No CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** `Lin::div_exact` performs checked division of
  every coefficient and the constant; `collect_refinements` selects the first
  variable (in deterministic coefficient-map order) whose rest negates and
  divides exactly, skipping variables without exact divisibility. Non-divisible
  scaled equalities such as `2 * a == 3 * b` remain unrefined; chained
  refinements still compose through pending replacements. Runtime probes and
  existing fixtures remain green; proof proves same-key and offset scaled
  symbolic writes, branch refinement, chained scaled equalities, and negative
  scale cases, reports `failed` for a wrong scaled equality expectation, and
  keeps a non-divisible scaled key case unknown.
- **Implementation:** `crates/compiler/src/prove.rs` adds `Lin::div_exact`,
  generalizes `collect_refinements`, adds unit test
  `refines_scaled_linear_equalities`, and adds prove fixture
  `scaled_coefficient_refinement` (5 proved, 1 failed, 1 unknown). Derived
  counts: 187 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 181 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records exact-coefficient linear
  refinement; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D186 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D187 — Proof-lite deterministic fresh nested-list element reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-read continuation. Constant-index
  reads of unwritten elements in freshly modeled nested lists (for example
  `xs[i][0]` or `ys[i][0].x`) previously failed because fresh-shape list
  lengths carry arbitrary thread-local ids rather than parameter/path
  identities, so repeated reads could not alias and assumptions about those
  elements did not survive. Fresh-shape lists now allocate deterministic
  arbitrary element symbols keyed by `(list length variable, index)` and taint
  their abstraction variables. Repeated sets of the same list element alias
  and prove `requires`/`ensures` facts, while distinct outer/inner keys stay
  independent and tainted counterexamples stay `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `Fresh::read_fresh_shape_element` keys fresh
  elements by the single length variable and constant index, synthesizes from
  the list element shape on first use, and taints the result; index reads in
  `eval_expr`/`read_place_path` fall back to it when parameter/path element
  identity is unavailable, and the fresh-shape write path reuses the same
  cached element so writes preserve prior element facts. Parameter-backed
  path/index depth guards, unwritten sibling behavior, and symbolic-index
  taint semantics are unchanged. Runtime probes confirmed repeated nested
  reads return the required value; proof proves repeated const/field reads,
  write-preservation, and repeated symbolic reads, reports `failed` for a
  wrong constant-index value, and keeps distinct outer/inner keys and
  tainted-symbolic wrong values unknown.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `fresh_shape_elems`, `Fresh::read_fresh_shape_element`, read-path fallbacks,
  and fresh-shape write reuse; adds unit test `models_fresh_nested_list_reads`
  and prove fixture `fresh_nested_list_reads` (5 proved, 1 failed, 3 unknown).
  Derived counts: 188 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 182 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records deterministic fresh nested
  element reads; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D187 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D188 — Proof-lite nested fresh-shape list summary transfer — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. `mut ref`
  list summaries for nested symbolic-index writes (for example
  `xs[i][0] = 5`) previously could not be instantiated because the inner
  nested list template carries a callee-internal fresh-shape length identity;
  template validation rejected it and calls conservatively havoc'd the
  argument. Template instantiation now threads the caller fresh allocator and
  materializes nested fresh-shape list templates as fresh tainted caller list
  identities while preserving their exact constant/symbolic writes. Nested
  single-cell, multi-cell, multi-outer-key disjoint, and deeper nested writes
  transfer through `mut ref` summaries; mismatched values, aliasable outer
  keys, and copy-valued inner writes stay `unknown`. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** `instantiate_template`,
  `instantiate_template_sym`, `instantiate_value_template`,
  `instantiate_new_sym`, `instantiate_list_template`,
  `instantiate_literal_list`, `instantiate_list_value`,
  `instantiate_static_list`, and `instantiate_enum_value` take `&mut Fresh`.
  `instantiate_list_value` maps an unmapped fresh-shape list length
  (`fresh_shape_list`) to a fresh caller length variable and taints the
  materialized list, preserving exact `writes`/`symbolic_writes`; other
  unmapped lengths still fail conservatively. Template validity checks use a
  temporary fresh allocator. Existing symbolic-key distinctness rules govern
  outer keys, so aliasing outer indices remain unknown, and scalar/dependent
  values that cannot instantiate stay conservative. Runtime probes confirmed
  nested writes and read-back; proof proves nested cell/pair/neighbor/deep
  writes and same-key updates, and keeps wrong, aliasable-outer, and
  copy-valued postconditions unknown rather than claiming them.
- **Implementation:** `crates/compiler/src/prove.rs` threads `&mut Fresh`
  through template instantiation and adds the fresh-shape fallback in
  `instantiate_list_value`; adds unit test
  `summarizes_nested_symbolic_list_effects` and prove fixture
  `nested_symbolic_summary` (5 proved, 0 failed, 3 unknown). Derived counts:
  189 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 183 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nested fresh-shape list
  template materialization in `mut ref` symbolic summaries;
  `docs/forward-design.md` updates Epic 9 current state and S2/S4 staging;
  `docs/plan.md` adds the D188 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range; `crates/devtool/tests/devtool.rs`
  updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D189 — Proof-lite nested fresh-shape leaf summary transfer — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. Nested
  symbolic-index writes into multi-field struct elements of `mut ref` lists
  (for example `xs[i].x = 7`) previously could not be instantiated because
  unmodified sibling fields carry callee-internal fresh scalar identities.
  `instantiate_new_sym` now materializes unmapped callee-internal leaf values
  (`Int`, `Bool`, `Str`, `Enum`) as fresh tainted caller symbols through
  `materialize_fresh_leaf`, so exact assigned fields transfer through the
  summary while sibling facts and copy-valued field writes stay `unknown`.
  Single-field, multi-field, multi-key outer, and mixed Bool/Str struct shapes
  prove; wrong assigned constants fail; sibling preservation and field copies
  remain unknown. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** each unmapped leaf occurrence becomes an
  independent fresh arbitrary symbol of the same category via
  `Fresh::fresh_like`, then is tainted so dependent counterexamples stay
  `unknown`; concrete assigned values and mapped parameters remain exact.
  Struct fields recurse per field, lists retain D188 fresh-shape-list
  materialization, and other unmapped list identities still fail
  conservatively. Independent per-occurrence symbols intentionally drop
  callee-internal copy equalities, keeping `xs[i].x = xs[i].y` unknown rather
  than claiming an equality across distinct fresh symbols. Runtime probes
  confirmed the nested field updates; proof verifies assigned fields, mixed
  sibling shapes, and wrong-constant failure, while sibling preservation and
  field copies stay tainted unknown.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `materialize_fresh_leaf` and leaf fallbacks in `instantiate_new_sym`; adds
  unit test `summarizes_nested_symbolic_struct_effects` and prove fixture
  `nested_struct_symbolic_summary` (4 proved, 1 failed, 2 unknown). Derived
  counts: 190 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 184 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nested fresh-shape leaf
  materialization for summary templates; `docs/forward-design.md` updates
  Epic 9 current state and S2/S4 staging; `docs/plan.md` adds the D189
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D190 — Proof-lite shared synthetic template identity — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. Repeated
  callee-internal leaf variables in one `mut ref` effect template (for
  example `xs[i].x = xs[i].y`, `xs[i].x = xs[i].y + 1`, boolean negation, or
  cloned string fields) were materialized independently per occurrence, so
  copied or expression-derived field equalities could not prove. A
  per-instantiation `SyntheticVars` map now shares one fresh tainted caller
  symbol per unmapped internal integer, boolean, string-origin atom, and enum
  discriminant variable. Shared field copies, arithmetic relations, boolean
  relations, and string copies prove; copies across distinct outer elements
  or keys stay `unknown`; sibling preservation stays `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `SyntheticVars` allocates via the caller
  `Fresh` allocator, caches each mapping within one top-level template
  instantiation, and taints each newly allocated symbol. Synthetic helpers
  instantiate linear, boolean, string, and enum templates using mapped caller
  variables first and shared fresh variables for unmapped internal ones;
  strict index/length instantiation remains unchanged. Separate
  instantiations of different outer keys still allocate independent symbols,
  so cross-element copies remain conservative, and every synthetic symbol
  stays tainted so dependent counterexamples stay `unknown`. The D189
  `nested_struct_symbolic_summary` fixture updates `after_copy_field` to
  proved; proof covers copied/expression/bool/string field cases and keeps
  cross-element copy unknown.
- **Implementation:** `crates/compiler/src/prove.rs` adds `SyntheticVars`,
  `instantiate_lin_synthetic`, `instantiate_bf_synthetic`, and shared string
  and enum instantiation; adds unit test `shares_synthetic_template_identity`
  and prove fixture `shared_template_identity` (4 proved, 0 failed, 1
  unknown), and updates
  `nested_struct_symbolic_summary` (`after_copy_field` now proved; 5 proved,
  1 failed, 1 unknown). Derived counts: 191 compiler unit tests, 166 UI cases,
  52 run cases, 66 oracle cases, 38 trace cases, 185 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records shared synthetic template
  identity; `docs/forward-design.md` updates Epic 9 current state and S2/S4
  staging; `docs/plan.md` adds the D190 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D191 — Proof-lite compatible aliasable symbolic writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. Symbolic
  list-element writes to distinct keys were tracked only when their linear
  indices differed by a nonzero constant, so possibly aliasing keys such as
  `xs[i] = 5; xs[j] = 5` were rejected and stayed `unknown`. A new
  `symbolic_key_compatible` check tracks a new or overwritten key whenever
  every existing possibly aliasing key stores the same value; conflicting
  values and later conflicting overwrites remain `unknown`. Direct writes and
  `mut ref` summary transfers both use the rule; single-write summary
  transfer can now add or update compatible entries on caller lists with
  existing symbolic writes. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** two symbolic keys whose indices are not
  disjoint by a nonzero constant may alias; storing the same value for both
  is sound either way because an aliased location receives that value and
  non-aliased locations do too. An exact-key overwrite is allowed only when
  no other possibly aliasing key stores a conflicting value, preventing a
  later update from desynchronizing aliased keys; disjoint keys and exact
  overwrites with no aliasing conflict retain prior behavior. All
  symbolic-write taint and bound rules stay intact, and incompatible
  conflicts stay out of fragment. The D184
  `multi_key_summary_transfer` fixture and unit test now prove `alias_keys`
  (6 proved, 3 failed, 0 unknown); new fixture
  `aliasable_symbolic_writes` covers direct and summary same-value proof, a
  wrong-value failure, and conflicting alias writes staying unknown.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `symbolic_key_compatible` and applies it in `symbolic_list_store` and both
  symbolic summary-transfer branches; adds unit test
  `supports_compatible_aliasable_symbolic_writes`, updates
  `transfers_multi_key_symbolic_list_summaries`, and adds prove fixture
  `aliasable_symbolic_writes` (3 proved, 1 failed, 3 unknown). Derived counts:
  192 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 186 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records compatible aliasable symbolic
  writes and summary rules; `docs/forward-design.md` updates Epic 9 current
  state, recorded gaps, and S2/S4 staging; `docs/plan.md` adds the D191
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D192 — Proof-lite nested summary sibling-fact preservation — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. In-place nested
  `mut ref` summary updates such as `xs[i].x = 7`, `xs[i].x = xs[i].y + 1`,
  and `xs[i][0] = 5` previously replaced the caller element with a fresh
  tainted symbol, losing caller facts about untouched sibling fields,
  nested cells, and inner lengths. `ListVal` now records
  `symbolic_initial` (the initial arbitrary element template per symbolically
  written key, excluded from value equality); `write_place_path` records it
  for read-modify-write symbolic paths and clears it on whole-element
  replacement. Summary transfer pairs that template with the caller's current
  element (deterministic for constant indices, symbolic for symbolic indices),
  preserving untouched sibling fields and cached fresh-shape elements. The
  materialized nested list length also uses the paired identity, which fixes
  D188's over-tainting of mapped parameter write values (for example
  `xs[i][0] = v`). Whole-element replacements keep conservative unknown
  results. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `SyntheticVars` now carries the caller bounds
  vector so pairing a symbolic element uses the same non-trapping bounds and
  fresh element cache as normal evaluation; it also distinguishes length-tag
  variables so paired list lengths retain `LENGTH_VAR_TAG`. Pairing seeds
  only absent synthetic mappings, preserving template-internal shared
  identity and avoiding conflicting overwrites. `symbolic_initial` is
  recorded only when the symbolic write had no prior entry for that key, so a
  replacement followed by a nested mutation does not incorrectly pair with
  the caller's old element; whole-element replacement removes the entry.
  Value equality ignores the metadata and all result lists clear or retain
  metadata only along valid paths. D189's
  `nested_struct_symbolic_summary` fixture now proves `sibling_y` (6 proved,
  1 failed, 0 unknown); new fixture
  `nested_summary_sibling_preservation` proves sibling field, expression,
  nested-cell, and parameter-value cases and keeps both whole-replacement
  old/new sibling checks unknown.
- **Implementation:** `crates/compiler/src/prove.rs` adds `ListVal`
  `symbolic_initial` with manual `PartialEq`, records/clears it in
  `write_place_path`, adds `pair_synthetic_initial`,
  `caller_synthetic_element`, and `seed_symbolic_initial`, threads bounds into
  `SyntheticVars`, and uses paired identity in `instantiate_list_value`; adds
  unit test `preserves_sibling_facts_across_nested_summaries`, updates
  `summarizes_nested_symbolic_struct_effects`, and adds prove fixture
  `nested_summary_sibling_preservation` (4 proved, 0 failed, 2 unknown).
  Derived counts: 193 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 187 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records initial-element pairing for
  nested summary updates; `docs/forward-design.md` updates Epic 9 current
  state and S2/S4 staging; `docs/plan.md` adds the D192 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D193 — Proof-lite summary pairing metadata propagation — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. D192 preserved
  sibling facts for one summary transfer, but a wrapper function calling an
  in-place nested summary lost the pairing metadata when its own effect
  template was instantiated, so callers of the wrapper could not retain
  untouched sibling facts. Symbolic summary transfers that add a new
  symbolically written key now propagate the paired caller element as the
  result list's `symbolic_initial` entry when the caller had no prior write
  for that key. Sibling fields, expression-derived fields, nested cells, and
  multi-call wrappers prove across chained summary transfers; replacement
  chains and old-sibling expectations remain `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `seed_symbolic_initial` returns the paired
  caller element; single and multi-write summary transfers store it in
  `symbolic_initial` only for newly written keys without existing metadata,
  while preserving existing entries. If the caller already had a symbolic
  write for the key (for example from an earlier replacement), no metadata is
  recorded, so whole-element replacements remain conservative. Existing
  alias compatibility, bounds propagation, and taint rules are unchanged;
  metadata still does not participate in value equality. New fixture
  `summary_pairing_propagation` proves wrapper field, wrapper two-call, and
  wrapper nested-cell cases and keeps wrapper replacement, old-sibling, and
  replace-then-modify checks unknown.
- **Implementation:** `crates/compiler/src/prove.rs` changes
  `seed_symbolic_initial` to return the caller element and records it in both
  symbolic summary-transfer result branches; adds unit test
  `propagates_initial_element_metadata_across_summaries` and prove fixture
  `summary_pairing_propagation` (3 proved, 0 failed, 3 unknown). Derived
  counts: 194 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 188 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records summary pairing-metadata
  propagation; `docs/forward-design.md` updates Epic 9 current state and
  S2/S4 staging; `docs/plan.md` adds the D193 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D194 — Proof-lite compatible constant and symbolic list writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. A modeled list
  could previously hold either constant-index writes or symbolic-index writes,
  never both, so writes such as `xs[0] = 5; xs[i] = 5` (and the summary
  transfers and reads that follow) stayed `unknown`. Constant-index and
  symbolic-index writes now compose when every possibly aliasing entry stores
  the same value: a symbolic key may alias any constant slot, and a constant
  index can only alias the same slot; compatible mixed lists track both maps,
  read back exactly written constant slots and exact symbolic keys, and
  transfer mixed constant/symbolic summary templates (including compatible
  writes onto callers that already hold constant or symbolic entries).
  Conflicting values and untracked constant reads after symbolic writes remain
  `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `constant_key_compatible` requires every
  symbolic entry to equal the new constant value; `symbolic_key_compatible`
  also checks constant entries (all constants for a non-constant symbolic
  index, the exact slot for a constant index). Writes that could alias with
  different values are rejected so the statement and proof state become
  `unknown`. Constant reads return an exact constant-written slot value even
  when compatible symbolic writes are present, and still reject untracked
  constant slots while symbolic writes exist; symbolic reads keep their exact
  key value or tainted arbitrary fallback. Summary template transfer applies
  template constant writes compatibly before symbolic writes, preserves
  literal-list and parameter-backed paths, rejects nested initial pairing for
  mixed templates conservatively, and checks instantiated list values for
  constant/symbolic value consistency. New fixture
  `compatible_constant_symbolic_writes` proves direct and summary compositions
  in both orders (5 proved), fails a wrong symbolic value (1 failed), and
  keeps both conflict directions, untracked constant reads, and conflicting
  summary transfers `unknown` (4 unknown).
- **Implementation:** `crates/compiler/src/prove.rs` updates
  `instantiate_literal_list`, `instantiate_list_template`,
  `instantiate_list_value`, `apply_constant_list_write`,
  `symbolic_list_store`, `constant_key_compatible`,
  `symbolic_key_compatible`, `eval_expr` constant reads, and
  `read_place_path`/`write_place_path`; adds unit test
  `supports_compatible_constant_and_symbolic_list_writes` and prove fixture
  `compatible_constant_symbolic_writes` (5 proved, 1 failed, 4 unknown).
  Derived counts: 195 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 189 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records compatible constant/symbolic
  list-write composition and read/summary rules; `docs/forward-design.md`
  updates Epic 9 current state, recorded gaps, and S2 staging; `docs/plan.md`
  adds the D194 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D195 — Proof-lite path-disjoint list write keys — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 symbolic-list-write continuation. D194 composed
  constant and symbolic writes only when possibly aliasing entries stored the
  same value, and D173/D191 recognized disjoint symbolic keys only by a
  nonzero constant offset. Proof-lite now uses the current proof context
  (function `requires` assumptions, state path conditions, and current
  statement bounds) to prove that two linear write keys cannot be equal, so
  writes under constraints such as `requires i >= 1` or `requires i < j`
  track different constant and symbolic values exactly. Conflicting writes
  under unconstrained or satisfiable-equal contexts remain `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `symbolic_keys_disjoint` first keeps the
  syntactic nonzero-constant-difference check and then declares keys disjoint
  only when the equality formula `left - right == 0` conjoined with the proof
  context is solver-`Unsat`; solver `Sat` or `Unknown` leaves keys potentially
  aliasing. Constant-key compatibility checks each symbolic entry for the same
  provable disjointness before rejecting a differing value, and symbolic-key
  compatibility does the same for each constant slot and each differing
  symbolic entry. Context includes `requires` assumptions, the current state
  path, and bounds accumulated by the current statement, all valid on
  non-trapping analysis paths; summary-template transfers without a caller
  context keep the syntactic rules. New fixture `path_disjoint_list_writes`
  proves constant-before-symbolic, symbolic-before-constant, and both symbolic
  key orders under inequality constraints, fails a branch where refinement
  makes keys equal before overwriting, and keeps an unconstrained differing
  alias write `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds `lin_equality_bf` and
  `context_with_bounds`, extends `symbolic_keys_disjoint`,
  `constant_key_compatible`, `symbolic_key_compatible`,
  `symbolic_list_store`, and `write_place_path` with optional context, threads
  `requires_assumptions` plus each statement's state path into assignment,
  compound-assignment, swap, and parallel-assignment writes, and updates
  summary calls to pass no context. Adds unit test
  `uses_path_context_to_disprove_list_key_aliases` and prove fixture
  `path_disjoint_list_writes` (4 proved, 1 failed, 1 unknown). Derived counts:
  196 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 190 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records context-proved disjoint write
  keys; `docs/forward-design.md` updates Epic 9 current state and S2 staging;
  `docs/plan.md` adds the D195 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range; `crates/devtool/tests/devtool.rs`
  updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D196 — Proof-lite path-disjoint summary write transfer — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation. D195 proved disjoint list write
  keys in direct function bodies using the current proof context, but a
  `mut ref` callee whose symbolic writes are disjoint under its own `requires`
  (for example `requires i < j` with `xs[i] = 5; xs[j] = 6`) was not
  summarized because template validation and caller instantiation lacked that
  context. Template validation now evaluates the callee's evaluable `requires`
  clauses under identity parameter symbols, and call-site effect/result
  template instantiation uses the evaluated callee `requires` assumptions plus
  current argument/statement bounds as its compatibility context. Disjoint
  defined effects transfer through summaries for constant or symbolic caller
  indices and for mixed constant/symbolic effects; satisfiable-alias effects
  still stay `unknown`. No CLI, report-format, language, runtime, or codegen
  change.
- **Semantics and soundness:** `SyntheticVars` carries an optional cloned proof
  context used by template symbolic/constant compatibility checks. In
  `prepare_summary_call_with_args`, callee `requires` clauses are evaluated
  before effect instantiation with the existing sequential `requires_env`
  handling and bounds collection, then combined into an effect context; moving
  requires evaluation earlier preserves its side-effect/assumption ordering
  relative to caller updates because only bounds and assumptions are produced
  there. `template_valid_for_function` evaluates only clauses that model
  successfully and ignores unmodeled clauses, so validation never assumes an
  unavailable fact. Context-disjointness still uses solver `Unsat` of linear
  key equality conjoined with the context; `Sat`/`Unknown` remains
  conservative. New fixture `path_disjoint_summary_writes` proves direct callee
  self-checking, constant caller arguments, symbolic caller constraints,
  call-site requires-only assumptions, and constant-versus-symbolic disjoint
  transfer, fails a wrong postcondition, and keeps a non-strict `i <= j`
  potentially-aliasing summary `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds a context field to
  `SyntheticVars`, threads optional context through `instantiate_template` and
  `instantiate_value_template`, applies it in summary-template compatibility
  and `apply_constant_list_write`, reorders callee `requires` evaluation ahead
  of effect instantiation in `prepare_summary_call_with_args`, and evaluates
  callee `requires` in `template_valid_for_function`. Adds unit test
  `transfers_path_disjoint_summary_writes` and prove fixture
  `path_disjoint_summary_writes` (5 proved, 1 failed, 1 unknown). Derived
  counts: 197 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 191 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records context-proved disjoint summary
  write transfer; `docs/forward-design.md` updates Epic 9 current state and
  S2/S4 staging; `docs/plan.md` adds the D196 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D197 — Proof-lite caller-context summary writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation. D196 gave summary effect transfer
  the callee's `requires` context, but a caller `mut ref` call statement whose
  write composes with earlier caller writes under the caller's own `requires`
  or branch conditions still stayed `unknown` because the caller's statement
  proof context was not passed into summary preparation. Statement calls now
  supply `requires` assumptions plus the current state path as additional
  compatibility context; expression calls and operator summaries continue with
  no caller context. Caller constant-before-symbolic and symbolic-before-
  symbolic disjoint writes prove, while unconstrained possibly-aliasing caller
  writes stay `unknown` and wrong postconditions remain `failed`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `prepare_summary_call` and
  `prepare_summary_call_with_args` accept an optional caller context;
  `eval_statement_call` passes the state's combined `requires_assumptions` and
  `path`, and `prepare_summary_call_with_args` conjoins it with evaluated
  callee `requires`/argument bounds before effect/result template
  instantiation. All context facts hold on non-trapping proof paths: caller
  requires and accumulated path conditions are assumed, and callee requires are
  assumed at call sites under the existing D146 non-trapping rule. Missing
  context (expression/operator calls) leaves previous compatibility behavior.
  New fixture `caller_context_summary_writes` proves constant and symbolic
  caller writes composing with a disjoint summarized `mut ref` write, fails a
  wrong value expectation, and keeps an unconstrained possibly-aliasing caller
  write `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds optional context
  parameters through `prepare_summary_call`, `prepare_summary_call_with_args`,
  and `eval_statement_call`, combines caller context into `effect_context`, and
  supplies `requires_assumptions` plus `state.path` at the statement-call
  handler. Adds unit test `transfers_caller_context_into_summary_writes` and
  prove fixture `caller_context_summary_writes` (2 proved, 1 failed, 1
  unknown). Derived counts: 198 compiler unit tests, 166 UI cases, 52 run
  cases, 66 oracle cases, 38 trace cases, 192 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records caller-context summary write
  composition; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D197 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D198 — Proof-lite expression-call context propagation — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation. D197 passed caller `requires` and
  statement path context into statement-call summaries, but function and
  operator calls evaluated inside expressions still prepared their summaries
  with no caller context, so an assignment RHS or nested expression call could
  not compose disjoint earlier caller writes with a summarized `mut ref`
  effect. `eval_expr` now accepts an optional proof context and propagates it
  through recursive expression evaluation, function-summary argument/result
  calls, reverse operator calls, and short-circuit method calls; statement
  expression sites supply `requires_assumptions` plus the current state path.
  Caller constant-before-symbolic and symbolic-before-symbolic disjoint writes
  prove through expression calls, while unconstrained possibly-aliasing writes
  stay `unknown` and wrong postconditions remain `failed`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `eval_expr` threads `Option<&BF>` context to
  nested subexpressions, `prepare_summary_call` argument evaluation, callee
  clause evaluation, `ReverseCall`, and `ShortCircuitForwardCall`/
  `ShortCircuitReverseCall` via `eval_short_circuit_method`. `place_chain`
  and `eval_loop_cond` also accept and forward optional context for index and
  loop-condition expressions. Statement paths, assignment/compound/swap/
  parallel RHS evaluation, match scrutinees, return values, conditionals,
  loops, assertions, invariants, and discarded expressions construct the
  caller context (`requires_assumptions` conjoined with `state.path`), while
  top-level requires/ensures analysis and template validation pass `None`.
  Context facts remain assumptions on non-trapping proof paths only, matching
  D196/D197. New fixture `expression_context_summary_writes` proves constant,
  symbolic, and nested binary expression-call writes, fails a wrong
  postcondition, and keeps an unconstrained possibly-aliasing caller write
  `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds the `eval_expr`
  context parameter and propagation, extends `prepare_summary_call`,
  `eval_short_circuit_method`, `place_chain`, and `eval_loop_cond` with
  optional context, and passes caller context from statement expression sites.
  Adds unit test `transfers_caller_context_through_expression_calls` and prove
  fixture `expression_context_summary_writes` (3 proved, 1 failed, 1 unknown).
  Derived counts: 199 compiler unit tests, 166 UI cases, 52 run cases, 66
  oracle cases, 38 trace cases, 193 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records expression-call context
  propagation; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D198 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D199 — Proof-lite variable-divisor sign bounds — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation. Proof-lite modeled variable `/`/`%`
  divisors only for exact linear constant-multiple dividends, leaving sign or
  magnitude facts with variable divisors `unknown`. When the current proof
  context proves the divisor is strictly positive or negative, truncating
  division and remainder now add sound sign and magnitude bounds derived from
  the dividend sign (quotient sign and `|q| <= |x|` for known-sign operands;
  remainder sign and `|r| <= min(|x|, |d| - 1)`), while unknown divisor signs,
  zero divisors, nonlinear multiplication, and exact quotient/remainder
  identities stay `unknown`/unmodeled. No CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** `eval_binary` and `eval_divmod` accept the
  optional proof context (propagated by D198); variable divisors fall back to
  `eval_variable_divmod`, which combines caller context and accumulated
  expression bounds and uses the internal linear solver to prove divisor and
  dividend signs before adding linear bounds. Quotient sign/magnitude bounds
  are added only from the proven divisor sign (and dividend sign when known),
  and remainder bounds use truncation-toward-zero facts that hold for every
  nonzero divisor and dividend; no nonlinear equality linking quotient,
  divisor, and remainder is asserted. Missing sign context returns `None` so
  unconstrained variable divisors remain out of fragment. New fixture
  `variable_divisor_bounds` proves positive/negative divisor and dividend
  combinations, dividend-magnitude quotient bounds, positive/negative divisor
  remainder bounds and magnitude limits, fails a wrong stronger quotient
  bound, and keeps an unconstrained divisor sign `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` threads context through
  `eval_binary` and `eval_divmod`, adds `eval_variable_divmod` with solver-
  proved sign/magnitude bounds for quotient and remainder, and updates
  `eval_binary` call sites. Adds unit test
  `models_variable_divisor_sign_bounds` and prove fixture
  `variable_divisor_bounds` (8 proved, 1 failed, 1 unknown). Derived counts:
  200 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 194 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records variable-divisor sign/magnitude
  bounds; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D199 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D200 — Proof-lite nonlinear multiplication sign bounds — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation. Non-linear multiplication of two
  symbolic integers previously returned `unknown` unless one operand was a
  constant factor. When the current proof context proves operand signs,
  `x * y` now adds sound sign and lower-bound facts (`x * y >= 0` for same
  signs or identical/negated linear factors, `x * y <= 0` for opposite signs,
  `x * y >= x` when `x >= 0` and `y >= 1`, `x * y >= -x` when `x <= 0` and
  `y <= -1`, and exact zero when either factor is context-zero), while
  unknown-sign products, general nonlinear product equalities, and the
  existing constant-scaling path remain as before. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** `eval_binary` falls back to
  `eval_nonlinear_mul` when neither multiplication operand is constant; a
  shared `context_proves` helper checks whether the current proof context plus
  solver axioms entails a bound using `Unsat`, without turning `Sat`/`Unknown`
  into a proof. The product is a fresh linear symbol constrained only by sound
  sign/lower-bound implications derived from proven operand facts, with exact
  zero short-circuited for context-zero operands and syntactic square/negative
  square facts. No nonlinear equality between operands and product is
  asserted. New fixture `nonlinear_multiplication_bounds` proves same/opposite
  sign products, zero operands, square and negated-square signs, and positive/
  negative magnitude lower bounds, fails a too-strong lower bound, and keeps
  unconstrained product signs `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds `context_proves`,
  `eval_nonlinear_mul`, and the `BinOp::Mul` fallback, and reuses
  `context_proves` from `eval_variable_divmod`. Adds unit test
  `models_nonlinear_multiplication_sign_bounds` and prove fixture
  `nonlinear_multiplication_bounds` (9 proved, 1 failed, 1 unknown). Derived
  counts: 201 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 195 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records context-proven nonlinear
  multiplication bounds; `docs/forward-design.md` updates Epic 9 current state
  and S2 staging; `docs/plan.md` adds the D200 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D201 — Proof-lite small-dividend division and remainder identities — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation of D199. Variable-divisor `/` and
  `%` modeled only sign and magnitude bounds, so the common small-dividend
  case (`0 <= x < d`, or the corresponding negative dividend/divisor
  inequalities, meaning `|x| < |d|`) could not prove exact remainder identity
  or zero quotient. When the current proof context proves the divisor sign and
  `|x| < |d|`, truncating division now returns exact quotient `0` and
  remainder dividend `x`; missing divisor-sign or smallness facts keep the
  D199 fresh-symbol bounds path. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** `eval_variable_divmod` combines the already
  solver-proven divisor/dividend signs with context implications for the four
  sign combinations (`0 <= x < d`, `-d < x <= 0` with `d > 0`, `0 <= x < -d`
  with `d < 0`, and `x > d` with both non-positive), returning constants only
  when the exact truncating identity holds under `Unsat` entailment. No
  inequality implication is inferred from an unknown or satisfiable case.
  New fixture `small_dividend_divmod` proves remainder identity and zero
  quotient for all four sign combinations and fails a wrong remainder value.
- **Implementation:** `crates/compiler/src/prove.rs` adds the small-dividend
  branch inside `eval_variable_divmod` before fresh quotient/remainder symbol
  creation. Adds unit test `models_small_dividend_divmod_identities` and prove
  fixture `small_dividend_divmod` (8 proved, 1 failed, 0 unknown). Derived
  counts: 202 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle
  cases, 38 trace cases, 196 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records small-dividend exact division/
  remainder identities; `docs/forward-design.md` updates Epic 9 current state
  and S2 staging; `docs/plan.md` adds the D201 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D202 — Proof-lite nonzero-divisor remainder bounds — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation of D199/D201. Remainder `/`-family
  modeling previously required a context-proven divisor sign; a nonzero
  divisor with unknown sign still determines remainder sign and `|r| <= |x|`.
  When the context proves `d != 0` and the dividend sign (without proving the
  divisor sign), `x % d` now adds the dividend-sign remainder bounds and
  `|r| <= |x|`; quotient `x / d`, unknown divisor sign with unknown divisor
  zero-ness, and unknown dividend sign stay out of fragment. No CLI, report-
  format, language, runtime, or codegen change.
- **Semantics and soundness:** `eval_variable_divmod` checks a disjunctive
  solver entailment of `d != 0` (not `d <= 0 and d >= 0`) in addition to the
  D199 sign entailment. When the divisor sign is not proven but nonzero and
  the dividend sign is proven, only the remainder is modeled, with truncated-
  division sign and magnitude bounds that hold for every nonzero divisor; no
  |d|-dependent bound or quotient bound is added without a divisor sign.
  New fixture `nonzero_divisor_remainder` proves nonnegative/nonpositive and
  zero-dividend remainder bounds with unknown divisor sign, fails a wrong
  stronger remainder claim, and keeps unknown divisor sign without nonzero
  evidence plus unknown-sign quotient `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds the nonzero-divisor
  check and unknown-sign remainder branch inside `eval_variable_divmod`. Adds
  unit test `models_nonzero_divisor_remainder_bounds` and prove fixture
  `nonzero_divisor_remainder` (3 proved, 1 failed, 2 unknown). Derived counts:
  203 compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38
  trace cases, 197 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nonzero-divisor remainder
  bounds; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D202 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D203 — Proof-lite zero-dividend division and remainder identities — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation of D199/D202. A dividend proven zero
  by context bounds (without syntactic constant folding or single-variable
  refinement, for example `x >= 0 and x <= 0`) still yielded unknown-sign
  quotient/remainder paths when the divisor was nonzero but its sign was
  unknown. When the context proves the divisor nonzero and both dividend
  bounds (`x <= 0` and `x >= 0`), `/` and `%` now return exact constant `0`
  regardless of divisor sign; missing nonzero evidence or non-zero dividend
  bounds keep the existing D199/D202/D140 paths. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** `eval_variable_divmod` computes both dividend
  sign entailments independently and returns constant `0` only when the
  context proves `d != 0` and `x <= 0 and x >= 0`; no divisor sign is assumed
  and unknown-nonzero divisors still return `None`. New fixture
  `zero_dividend_divmod` proves unknown-sign nonzero-divisor quotient and
  remainder, known-sign quotient, fails a wrong nonzero expectation, and
  keeps an unproven nonzero divisor `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds the interval-zero
  dividend branch in `eval_variable_divmod`. Adds unit test
  `models_zero_dividend_divmod_identities` and prove fixture
  `zero_dividend_divmod` (3 proved, 1 failed, 1 unknown). Derived counts: 204
  compiler unit tests, 166 UI cases, 52 run cases, 66 oracle cases, 38 trace
  cases, 198 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records interval-zero dividend
  identities; `docs/forward-design.md` updates Epic 9 current state and S2
  staging; `docs/plan.md` adds the D203 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D204 — Structural tuples and numeric field access — 2026-12-27 — accepted

- **Slice scope:** Epic 8 S3 first bounded tuple slice. Adds structural tuple
  types `(T1, T2, ...)` with at least two elements, parenthesized tuple
  literals `(e1, e2, ...)`, numeric field reads/writes `tuple.0`, and
  whole-value copy/move/clone/drop behavior. Tuple fields participate in D038
  place assignment chains, D039 compound targets, D042 swaps, and D043
  parallel targets through the existing place path. Parenthesized
  destructuring, tuple function/parameter patterns, match patterns and
  exhaustiveness, tuple equality/ordering operators, tuple `print`/`len`,
  tuple `ref` elements, tuple const/ABI/extern/export forms, and tuple generic
  pattern syntax remain deferred. No CLI, report-format, or existing snapshot
  change beyond new cases.
- **Semantics and ownership:** tuple types preserve left-to-right element
  order and identity; literals require at least two elements, non-`None`
  element types, and exact element types when an expected tuple annotation is
  present. A tuple is `Copy` iff every element is `Copy`; moves, clones, and
  deterministic drops process elements left-to-right. Numeric field access
  requires a place base, parses nonnegative literal indices after `.`, cannot
  be called, and reports non-numeric or out-of-range fields as `E0003`.
  Single-expression parentheses remain grouping and one-element tuple literals
  or types are syntax errors. `.clone()` clones affine elements in order;
  tuple values remain outside built-in operators and proof-lite's modeled
  fragment (tuple literals evaluate item side effects and report `unknown`).
- **Implementation:** `ast.rs` adds `TypeAnnKind::Tuple` and `Expr::TupleLit`;
  `parser.rs` parses tuple types/literals and numeric postfix fields while
  preserving D042/D043 unparenthesized forms; `hir.rs` adds `Ty::Tuple` and
  `ExprKind::TupleLit` with copy/mangle/display/substitution support;
  `resolve.rs` resolves tuple annotations/literals, numeric field places,
  diagnostics, cycle/exposure/private checks, and formatter rendering;
  `mono.rs` rewrites/unifies/translates tuples; `borrow.rs` checks elements
  left-to-right; `mir.rs`/`lower.rs` add `RValue::TupleLit` with ordered
  element initializers and scoped drop temps; `interp.rs` adds
  `Value::Tuple`, trace rendering, field places, and literal evaluation;
  `llvm_ir.rs` emits structural `%T.T_<key>` aggregates with deterministic
  keys, element-order drop/clone helpers, literal insertion, and field
  extraction/GEP places; `prove.rs` and `cfg.rs` handle the new form
  conservatively; `crates/devtool/src/lib.rs` renders tuple outline syntax.
- **Tests:** parser unit test `parses_tuple_types_literals_and_numeric_fields`;
  resolver unit test `resolves_tuple_types_literals_and_numeric_fields` and
  diagnostics; LLVM type-key unit assertions; fixtures `tests/run/tuples`,
  `tests/oracle/tuples`, `tests/trace/tuples`,
  `tests/ui/tuple_field_out_of_range`, `tests/ui/tuple_field_non_numeric`,
  and `tests/ui/ir_tuple`. Derived counts: 206 compiler unit tests, 169 UI
  cases, 53 run cases, 67 oracle cases, 39 trace cases, 198 prove cases, 32
  wasm C exports.
- **Canonical docs:** `docs/design.md` records tuple semantics and non-goals;
  `docs/forward-design.md` updates Epic 8 current state, S3 staging, and open
  questions; `docs/plan.md` adds the D204 milestone row and range;
  `docs/handover.md` updates current state, suite version, pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D205 — Rebrand language and tooling as Octo 🐙 — 2026-12-27 — accepted

- **Slice scope:** repository-wide brand rename from the working name to Octo
  with mascot 🐙. Renames the language, CLI binary (`octo`), workspace crates
  (`octo-cli`/`octo-compiler`/`octo-runtime`/`octo-dev`), source extension
  (`.octo`), prelude source (`prelude.octo`), manifest (`octo.toml`), runtime
  and generated IR symbol prefix (`octo_*`), environment variables
  (`OCTO_CLANG`, `OCTO_RUNTIME`, `OCTO_CACHE`, `OCTO_CACHE_DIR`), cache
  directory defaults, test/tooling crate imports, fixture paths, docs, and
  examples. No language semantics changed and no legacy `snake` compatibility
  aliases are added.
- **Implementation and docs:** mechanical content replacement across tracked
  text files plus path renames (`.snake` → `.octo`, `rust_to_snake` →
  `rust_to_octo`); README, design heading, and CLI help surface the Octo name
  and 🐙 mascot; canonical docs, count markers (`octo-dev counts`), and
  generated snapshots use the renamed symbols/paths. Derived counts are
  unchanged: 206 compiler unit tests, 169 UI cases, 53 run cases, 67 oracle
  cases, 39 trace cases, 198 prove cases, 32 wasm C exports.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D206 — Parenthesized tuple destructuring statements — 2026-12-27 — accepted

- **Slice scope:** Epic 8 S3 second slice. Adds irrefutable parenthesized tuple
  destructuring statements `(p1, p2, ...) = expr` with at least two pattern
  entries, identifiers, `_` wildcards, and nested parenthesized tuple
  patterns. The RHS is a single expression; D042/D043 unparenthesized swap and
  parallel-assignment forms are unchanged. Destructuring declares fresh
  locals only (duplicate or already-declared names are rejected), consumes
  whole affine RHS tuples, and drops wildcard affine leaves. Tuple match
  patterns, exhaustiveness/reachability, tuple/function parameter patterns,
  partial moves out of place chains, annotations on patterns, and
  tuple/pattern destructuring targets in swaps/parallel assignment remain
  deferred.
- **Semantics and ownership:** the parser disambiguates a statement-start
  `(...)` with a top-level comma followed immediately by `=` as a tuple
  pattern; `(x) = expr` grouping assignment and tuple literals stay unchanged.
  The resolver checks the RHS is a tuple (or reports `E0004`), matches nested
  tuple arities and shapes, flattens leaves left-to-right into
  `hir::DestructureTarget { path, local }` entries (including wildcard leaves
  for affine drop handling), rejects duplicate bindings (`E0003`) and
  already-declared names (`E0004`), and declares new locals of the element
  types. Affine RHS tuples are moved as a whole (clearing the source drop
  flag); Copy tuples copy. Borrow checking moves the RHS when affine and
  keeps existing field/index partial-move errors. Lowering emits one MIR
  `Stmt::Destructure { value, ty, targets }`; the interpreter evaluates the
  RHS once and logs each bound local assignment left-to-right (hidden duplicate
  bindings stay hidden), the LLVM backend uses `extractvalue` chains, stores
  destination locals with drop flags, and drops wildcard affine leaves, and the
  CFG builder records RHS traps. Proof-lite evaluates RHS side effects and
  reports `unknown` for destructuring while removing bound locals from modeled
  environments; modified-local collection includes new bindings and RHS
  effects.
- **Implementation:** `ast.rs` adds `Stmt::Destructure` and
  `DestructurePattern`; `parser.rs` adds lookahead disambiguation and nested
  pattern parsing; `hir.rs`/`mono.rs` add/carry `Destructure` and
  `DestructureTarget`; `resolve.rs` flattens patterns, declares locals, and
  emits diagnostics; `borrow.rs` checks RHS moves; `lower.rs`/`mir.rs` emit
  the new MIR statement; `interp.rs`, `llvm_ir.rs`, `cfg.rs`, and `prove.rs`
  implement conservative/parity handling.
- **Tests:** parser unit test `parses_tuple_destructuring_statements`;
  resolver unit test `resolves_tuple_destructuring_and_rejects_invalid_patterns`;
  fixtures `tests/run/tuple_destructure`, `tests/oracle/tuple_destructure`,
  `tests/trace/tuple_destructure`, `tests/ui/tuple_destructure_non_tuple`,
  `tests/ui/tuple_destructure_arity`,
  `tests/ui/tuple_destructure_duplicate`, `tests/ui/ir_tuple_destructure`, and
  `tests/prove/tuple_destructure_unknown`. Derived counts: 208 compiler unit
  tests, 173 UI cases, 54 run cases, 68 oracle cases, 40 trace cases, 199
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records tuple destructuring semantics
  and remaining non-goals; `docs/forward-design.md` updates Epic 8 current
  state and S3 staging; `docs/plan.md` adds the D206 milestone row and range;
  `docs/handover.md` updates current state, suite version, pitfalls, and
  next-slice wording; `AGENTS.md` records the invariant/status; `README.md`
  updates the decision range; `crates/devtool/tests/devtool.rs` updates count
  expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D207 — Tuple match patterns and pattern-matrix exhaustiveness — 2026-12-27 — accepted

- **Slice scope:** Epic 8 S3 final slice. Extends `match` to structural tuple
  scrutinees with parenthesized tuple patterns, `_` wildcards, identifier
  bindings, `Int`/`Bool`/`Str` literals, and nested tuple patterns, plus
  matrix-level reachability and exhaustiveness diagnostics before lowering.
  Enum/Option/Result matches keep their variant-pattern rules; tuple equality
  or ordering, `print`/`len`, tuple `ref` elements, tuple/pattern parameter
  syntax or `let` patterns, or-patterns, guards, reference patterns, and
  mixed enum/tuple nested patterns remain deferred.
- **Syntax and diagnostics:** tuple patterns reuse the parenthesized D204
  shape with at least two elements; pattern atoms are `_`, identifiers,
  `-`-prefixed or bare integer literals, booleans, strings, and nested
  tuples. The resolver checks tuple shapes/arities and literal element types
  (`E0004`), rejects duplicate arm bindings (`E0003`), checks reachability of
  each arm against earlier rows and exhaustiveness against all rows with a
  Maranget-style usefulness test over tuple/Bool finite constructors and
  open Int/Str constructors (`E0007`), and reports non-exhaustive
  (`missing pattern`) and unreachable arms. Wildcard/literal/tuple patterns
  on enum scrutinees and variant patterns on tuple scrutinees are rejected
  with `E0004`.
- **Semantics and lowering:** the scrutinee is evaluated once into a hidden
  block local; each arm has a guard built from element literal comparisons
  (nested tuple paths use numeric field reads) and consumes the whole tuple
  through the existing D206 `Destructure` statement into binding locals or
  wildcard drops, preserving D038/D204/D206 move/drop and partial-move rules.
  The arm guards lower to nested `If` statements with the final exhaustive
  arm as the unconditional `else`, so no new HIR/MIR/interpreter/LLVM opcode
  is introduced; interpreter, native, trace, CFG trap collection, and
  proof-lite reuse existing paths (proof-lite reports `unknown` after
  evaluating side effects). Binding locals are logged left-to-right in trace
  order and hidden scrutinee locals stay invisible.
- **Implementation:** `ast.rs` replaces the pattern struct with a `Pattern`
  enum; `parser.rs` parses tuple/literal/wildcard/ident/variant patterns;
  `resolve.rs` plans tuple arms, implements matrix usefulness diagnostics,
  and lowers tuple matches to HIR `Block`/`Assign`/`If`/`Destructure`;
  downstream borrow, lowering, MIR, interpreter, LLVM, CFG, and proof-lite
  paths remain unchanged apart from using the new AST pattern shape.
- **Tests:** parser unit test `parses_tuple_match_patterns`; resolver unit
  test `resolves_tuple_match_patterns_and_matrix_diagnostics`; fixtures
  `tests/run/match_tuple`, `tests/oracle/match_tuple`,
  `tests/trace/match_tuple`, `tests/ui/match_tuple_non_exhaustive`,
  `tests/ui/match_tuple_unreachable`,
  `tests/ui/match_tuple_literal_mismatch`,
  `tests/ui/match_tuple_pattern_shape`, `tests/ui/ir_match_tuple`, and
  `tests/prove/tuple_match_unknown`. Derived counts: 210 compiler unit
  tests, 178 UI cases, 55 run cases, 69 oracle cases, 41 trace cases, 200
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records tuple match semantics and
  remaining deferred tuple features; `docs/forward-design.md` updates Epic 8
  current state and marks the S3 pattern-matrix work delivered;
  `docs/plan.md` adds the D207 milestone row and range; `docs/handover.md`
  updates current state, suite version, pitfalls, and next-slice wording;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D208 — Proof-lite structural tuple modeling — 2026-12-27 — accepted

- **Slice scope:** proof-lite precision slice following D204/D206/D207.
  Structural tuples become modeled values in the existing symbolic field
  machinery: tuple parameters, tuple literals, nested tuple/struct/list field
  shapes, numeric field reads, tuple destructuring bindings, tuple return
  templates/summaries, and tuple matches lowered by D207 evaluate using the
  same `Sym::Struct` field representation and deterministic path symbols as
  user structs. Tuple elements whose types stay outside the proof fragment
  (for example vectors) still make dependent paths honestly `unknown`.
- **Implementation and semantics:** `crates/compiler/src/prove.rs` reuses
  `Sym::Struct`/`FieldShape::Struct` for `Ty::Tuple`, adds tuple branches to
  `field_shape`, `deterministic_param_sym`, `fresh_for_ty`, parameter
  initialization, identity parameter symbols, and evaluates `TupleLit`
  through the struct-field refresh/side-effect rules. `Stmt::Destructure`
  now evaluates the RHS once, extracts each bound target path from modeled
  tuple fields (whole-tuple binding for empty paths), binds destination
  locals, and reports `unknown` after removing bound locals when the RHS or a
  bound path is out of fragment. No language syntax, MIR, interpreter, LLVM,
  or summary-format change is introduced; unmodeled tuple cases keep
  deterministic `UnknownCause::OutOfFragment` reporting.
- **Tests:** prove.rs unit test
  `models_tuple_literals_fields_destructuring_and_match_refinement`; fixtures
  `tests/prove/tuple_match_proved` (parameter, literal, nested tuple, field,
  destructuring, match, summary, struct/list nesting), updated
  `tests/prove/tuple_match_unknown`, and updated
  `tests/prove/tuple_destructure_unknown` (out-of-fragment vector tuple
  elements keep the clause honestly unknown).
  Derived counts: 211 compiler unit tests, 178 UI cases, 55 run cases, 69
  oracle cases, 41 trace cases, 201 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records tuple proof-lite modeling;
  `docs/forward-design.md` updates Epic 9 current state/staging;
  `docs/plan.md` adds the D208 milestone row and range; `docs/handover.md`
  updates current state, suite version, pitfalls, and next-slice wording;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D209 — CFG predecessor, dominance, frontier, and back-edge analyses — 2026-12-27 — accepted

- **Slice scope:** Epic 8 S6 analysis-adoption slice on the existing derived
  CFG view. Adds deterministic `predecessors` (deduplicated and ordered),
  `dominators`, `immediate_dominators`, `dominance_frontier`, and `back_edges`
  queries over reachable blocks while preserving the analysis-only contract:
  no codegen, interpreter, MIR, IR, proof, or default-output change.
- **Semantics:** dominators use a block-id-ordered fixed point with entry
  dominating itself, unreachable blocks having empty dominator sets and `None`
  immediate dominators, and immediate dominators identified as the strict
  dominator dominated by every other strict dominator. Dominance frontiers
  follow the standard immediate-dominator walk for reachable merge blocks with
  at least two reachable predecessors; back edges emit `(tail, head)` pairs
  where the head dominates the tail, skipping self-edges. Out-of-range targets
  are ignored defensively, while valid graphs are expected to pass
  `Cfg::validate`.
- **Implementation:** `crates/compiler/src/cfg.rs` adds the five public query
  methods reusing existing `successors`/`reachable` and canonical terminators;
  no new CFG node or edge shape is introduced.
- **Tests:** cfg.rs unit tests
  `computes_predecessors_dominators_frontiers_and_back_edges` and
  `dominators_agree_with_simple_path_enumeration`; the latter differentially
  checks dominator sets against bounded simple-path enumeration over a
  branch/check CFG, and the former checks dominance/frontier/back-edge
  invariants over branch, loop, check, and trap control flow. Derived counts:
  213 compiler unit tests, 178 UI cases, 55 run cases, 69 oracle cases, 41
  trace cases, 201 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` updates the derived CFG description;
  `docs/forward-design.md` updates Epic 8 current state and S6 staging;
  `docs/plan.md` adds the D209 milestone row and range; `docs/handover.md`
  updates current state, suite version, pitfalls, and next-slice wording;
  `AGENTS.md` records the CFG query surface; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D210 — CFG block liveness analysis — 2026-12-27 — accepted

- **Slice scope:** Epic 8 S6 analysis-adoption slice on the derived CFG view.
  Adds deterministic block-boundary liveness (`live_in`/`live_out` sets of MIR
  `LocalId`s) while preserving the analysis-only contract: no codegen,
  interpreter, MIR, IR, proof, or default-output change. Also corrects the
  D209 `back_edges` dominance direction so a reported `(tail, head)` pair is
  emitted only when `head` dominates `tail` as documented, and updates the
  D209 unit assertion to match.
- **Semantics:** per-block uses and definitions are computed from MIR
  statements and terminators using the existing `cfg` views. Incoming
  definitions are match-arm bindings (`Terminator::Match` arm bindings defined
  at arm block entry) and `ForRange`/`ForList` loop variables defined at loop
  body entry. Liveness iterates backward over block ids using terminator
  successors until a fixed point; unreachable blocks still get computed sets
  from the same equations. Return blocks have empty `live_out` because their
  terminator has no successors. Dead stores are not live anywhere.
- **Implementation:** `crates/compiler/src/cfg.rs` adds `Liveness`
  (`live_in`, `live_out`), `Cfg::liveness()`, `MatchEdge::bindings` populated
  from match arm bindings, and `LivenessEffects` helpers covering all MIR
  statements/rvalues/operands/init/places/terminators. No consumer is
  migrated and no new MIR or CFG node shape is introduced.
- **Tests:** cfg.rs unit test `computes_block_liveness_with_match_bindings_and_loops`
  checks parameter liveness at entry, absence of dead assigned-only locals,
  loop-header live-in for loop variables, return-block empty `live_out`, and
  match-arm bindings defined at arm entry rather than live before the arm;
  the D209 dominance/back-edge test and differential path-enumeration test
  continue to pass. Derived counts: 214 compiler unit tests, 178 UI cases, 55
  run cases, 69 oracle cases, 41 trace cases, 201 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` adds liveness to the derived CFG
  description; `docs/forward-design.md` updates Epic 8 current state and S6
  staging; `docs/plan.md` adds the D210 milestone row and range;
  `docs/handover.md` updates current state, suite version, pitfalls, and
  next-slice wording; `AGENTS.md` records the CFG query surface; `README.md`
  updates the decision range; `crates/devtool/tests/devtool.rs` updates count
  expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D211 — Structural tuple equality and inequality — 2026-12-27 — accepted

- **Slice scope:** bounded language and proof-lite slice following D204/D206/
  D207/D208. Structural tuples support `==` and `!=` when both operand types
  are the same tuple type and every element type recursively supports
  equality (`Int`, `Bool`, `Str`, or tuples of those). Tuple ordering,
  `print`/`len`, tuple `ref` elements, and tuple const/ABI/extern/export forms
  stay rejected.
- **Semantics and implementation:** resolver `equality_supported` accepts
  scalar and nested tuple equality types (`E0004` keeps mismatched-type and
  unsupported-element diagnostics with tuple-aware hints). Owner lowering
  checks both tuple operands once (place/locals reused, other expressions
  lowered once to temps), reads element fields left-to-right, compares scalar
  elements with existing `RValue::Binary Eq`, combines results through MIR
  `If` assignments without introducing short-circuit MIR `And`, and negates
  for `!=` through `RValue::Unary Not`. No new MIR opcode, interpreter path,
  or LLVM helper is added. Proof-lite evaluates tuple equality by recursively
  comparing modeled `Sym::Struct` tuple fields through existing scalar
  equality rules and negates for `!=`, keeping unmodeled tuple elements
  honestly `unknown`.
- **Tests:** resolver unit test
  `resolves_tuple_equality_and_rejects_unsupported_elements`; fixtures
  `tests/run/tuple_equality` and `tests/oracle/tuple_equality` (scalar/nested
  tuple equality, inequality, and single-evaluation call operands),
  `tests/ui/tuple_equality_unsupported` (unsupported list element diagnostic),
  and `tests/prove/tuple_equality_proved` (known literal equal/different and
  nested tuple cases). Derived counts: 215 compiler unit tests, 179 UI cases,
  56 run cases, 70 oracle cases, 41 trace cases, 202 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records tuple equality/inequality and
  proof-lite modeling; `docs/forward-design.md` updates Epic 8 current state/
  S3 staging and Epic 9 current state; `docs/plan.md` adds the D211 milestone
  row and range; `docs/handover.md` updates current state, suite version,
  pitfalls, and next-slice wording; `AGENTS.md` records the tuple invariant and
  decision list; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D212 — Lexicographic tuple ordering — 2026-12-27 — accepted

- **Slice scope:** follows D211. Structural tuples support `<`, `<=`, `>`,
  and `>=` when both operands have the same tuple type whose elements are
  recursively `Int` or tuples of `Int` (lexicographic order, first unequal
  element decides, equal tuples are `<=` and `>=`). Ordering for tuples with
  `Bool`, `Str`, list, struct, enum, or other element types stays rejected
  with `E0004`; tuple equality rules from D211 are unchanged.
- **Implementation:** resolver `ordering_supported` recursively accepts Int
  and tuples of supported elements, with tuple-aware ordering diagnostics in
  `check_binary`. Owner lowering evaluates both tuple operands once (places/
  locals reused, other expressions lowered once), reads fields left-to-right,
  computes scalar `Lt`/`Eq` booleans with existing MIR binary ops, folds the
  first-unequal comparison through MIR `If` assignments (no short-circuit MIR
  `And`/`Or`), and derives `<=`/`>`/`>=` by local boolean selection/negation;
  no new MIR opcode, interpreter path, or LLVM helper is added. Proof-lite
  recursively evaluates modeled `Sym::Struct` tuple fields with existing
  scalar `Lt`/`Eq` rules and folds lexicographic BFs for all four operators.
- **Tests:** resolver unit test
  `resolves_tuple_ordering_and_rejects_unsupported_elements`; fixtures
  `tests/run/tuple_ordering` and `tests/oracle/tuple_ordering` (all four
  operators, equal prefixes, nested tuples, single-evaluation call operands),
  `tests/ui/tuple_ordering_unsupported` (String-element tuple diagnostic), and
  `tests/prove/tuple_ordering_proved` (literal/nested ordering clauses).
  Derived counts: 216 compiler unit tests, 180 UI cases, 57 run cases, 71
  oracle cases, 41 trace cases, 203 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records tuple ordering and proof-lite
  modeling; `docs/forward-design.md` updates Epic 8 current state/S3 staging
  and Epic 9 current state; `docs/plan.md` adds the D212 milestone row and
  range; `docs/handover.md` updates current state, suite version, pitfalls,
  and next-slice wording; `AGENTS.md` records the tuple invariant and decision
  list; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D213 — Tuple patterns in enum variant fields — 2026-12-27 — accepted

- **Slice scope:** follows D206/D207/D211/D212. Enum, `Option`, and `Result`
  match arms remain variant-based, but variant field patterns may now be
  irrefutable parenthesized tuple patterns (identifiers, `_`, and nested
  tuples), for example `case Pair.P((a, b)):` or `case Some((a, _)):`.
  Wildcard/literal patterns as top-level variant patterns remain rejected,
  and enum patterns nested inside tuple patterns remain deferred.
- **Implementation:** AST `Pattern::Variant.bindings` now holds
  `DestructurePattern` values parsed with the existing D206 tuple-pattern
  element parser. Resolver validates tuple field shapes/arities through
  `collect_destructure_pattern` (`E0004`), detects duplicate binding names
  across fields and nested tuples (`E0003`), allocates one hidden field local
  per variant field for `MatchArm.bindings`, declares tuple leaf locals in the
  arm scope, and prepends a `hir::Stmt::Destructure` consuming the hidden
  field local inside an arm-local `Block` so existing borrow, MIR,
  interpreter, LLVM, CFG, and proof paths stay in parity.
- **Tests:** parser unit test `parses_enum_variant_tuple_patterns`; resolver
  unit test `resolves_tuple_patterns_in_enum_variant_fields`; fixtures
  `tests/run/match_enum_tuple_pattern` and
  `tests/oracle/match_enum_tuple_pattern` (tuple/nested tuple payloads,
  affine string binding, wildcard leaves, `Option` tuple payload),
  `tests/ui/match_enum_tuple_pattern_shape` (tuple arity diagnostic), and
  `tests/prove/match_enum_tuple_pattern_proved` (symbolic and literal payload
  destructuring). Derived counts: 218 compiler unit tests, 181 UI cases, 58
  run cases, 72 oracle cases, 41 trace cases, 204 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records tuple patterns in variant
  fields; `docs/forward-design.md` updates Epic 8 current state/S3 staging;
  `docs/plan.md` adds the D213 milestone row and range; `docs/handover.md`
  updates current state, suite version, pitfalls, and next-slice wording;
  `AGENTS.md` records the pattern invariant and decision list; `README.md`
  updates the decision range; `crates/devtool/tests/devtool.rs` updates count
  expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).


## D214 — CFG move/drop-state analysis — 2026-12-27 — accepted

- **Slice scope:** Epic 8 S6 analysis-consumer slice on the derived CFG view.
  Adds deterministic block-boundary move/drop-state availability for MIR
  locals (`Empty`, `Full`, `Maybe`) as `Cfg::move_states()`. Analysis-only:
  no codegen, interpreter, MIR, IR, proof, or default-output change, and no
  existing borrow/codegen consumer is migrated yet.
- **Semantics:** parameters start `Full` and other locals `Empty`; explicit
  `RValue::MoveLocal`, owned call arguments (`CallArg::Owned`), owned
  list/tuple/struct/enum literal elements, and `Destructure` move values clear
  sources; assignments, `Destructure` target locals, match-arm binding locals,
  and range/list loop body variables become `Full`; `Drop` clears the local;
  branch/loop joins produce `Maybe` when incoming states differ. Match edges
  inject arm-binding definitions and range/list loop terminators inject loop
  variables on the body edge, mirroring D210 liveness entry definitions.
  Unreachable blocks keep `None` state entries; the worklist fixed point is
  deterministic over block ids.
- **Implementation:** `crates/compiler/src/cfg.rs` adds `LocalAvailability`,
  `MoveStates`, `Cfg::move_states()`, `Cfg::{local_count, params}` metadata
  populated by `build_function_cfg`, and move-state statement/rvalue transfer
  helpers over explicit MIR ownership operations.
- **Tests:** cfg.rs unit test
  `computes_move_drop_states_across_branches_matches_and_loops` checks entry
  parameter initialization, unconditional move/drop clearing, conditional
  move joins to `Maybe`, match-scrutinee move and arm-binding definitions,
  loop-header states, and reachable/unreachable block state presence.
  Derived counts: 219 compiler unit tests, 181 UI cases, 58 run cases, 72
  oracle cases, 41 trace cases, 204 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records the CFG move/drop-state
  analysis; `docs/forward-design.md` updates Epic 8 current state and S6
  staging; `docs/plan.md` adds the D214 milestone row and range;
  `docs/handover.md` updates current state, suite version, pitfalls, and
  next-slice wording; `AGENTS.md` records the CFG invariant and decision list;
  `README.md` updates the decision range; `crates/devtool/tests/devtool.rs`
  updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D215 — Public contract signatures in module interfaces — 2026-12-27 — accepted

- **Slice scope:** Epic 7 interface-content slice following D129/D132/D133.
  Canonical module interfaces now include the normalized clause texts of
  public `requires`/`ensures` contracts on top-level functions, instance
  methods, and associated functions, with the interface format bumped to
  `octo-module-interface-v4` and fingerprint prefix to `octo-iface-v4:`.
  Interfaces remain in-memory/cache-only: no CLI, ABI, linking, proof-summary,
  or cross-module proof behavior changes.
- **Semantics:** interface function/method/associated-function items record
  ordered clause texts from resolved HIR (`format_clause` normalization), and
  canonical rendering appends ` requires("...") ensures("...")` (with omitted
  empty groups) before hashing. Clause text/order changes alter the item
  render and fingerprint, so direct importers' semantic cache identities change
  through D135; private declarations' contracts remain excluded, and
  bodies/comments/source paths remain fingerprint-independent.
- **Implementation:** `crates/compiler/src/interface.rs` adds `requires`/
  `ensures` fields to `InterfaceItem::{Function, Method, AssociatedFunction}`,
  `clause_texts`/`render_contracts` helpers, contract rendering in all three
  item arms, and the v4 format/prefix constants; `crates/compiler/src/llvm_ir.rs`
  and interface/LLVM tests expect the v4 fingerprint prefix.
- **Tests:** interface unit test
  `tracks_public_contract_signatures_in_render_and_fingerprint` covers public
  function/method/associated-function contract rendering, private-contract
  exclusion, validation, body/comment independence, and fingerprint changes on
  clause edits; `cache_identity_tracks_own_and_dependency_interfaces` adds a
  contract-only public edit changing both library and importing-app cache
  identities. Derived counts: 220 compiler unit tests, 181 UI cases, 58 run
  cases, 72 oracle cases, 41 trace cases, 204 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records v4 interfaces with public
  contract signatures; `docs/forward-design.md` updates Epic 7 current
  state/direction; `docs/plan.md` adds the D215 milestone row and range;
  `docs/handover.md` updates current state, suite version, pitfalls, and
  next-slice wording; `AGENTS.md` records the interface invariant and decision
  list; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D216 — Canonical module interface text serialization — 2026-12-27 — accepted

- **Slice scope:** Epic 7 interface-foundation slice following D129/D215.
  Adds `ModuleInterface::parse(&str)` to parse canonical rendered interface
  text back into a validated `ModuleInterface` (including structs/enums,
  functions/methods/associated functions with contract clause texts, constants,
  externs, imports, and re-exports). Interfaces remain in-memory/cache-only:
  no CLI, persistence format/cache behavior, linker consumption, or ABI/language
  semantics change.
- **Semantics:** the parser requires the exact current format line
  (`octo-module-interface-v4`), accepts an optional single trailing newline,
  tokenizes the canonical line grammar (including quoted/escaped clause and
  constant strings and nested generic/tuple/ref types), reconstructs canonical
  items, and validates ordering, uniqueness, fingerprint consistency, and exact
  canonical rendering. Tampered fingerprints, format mismatches, noncanonical
  whitespace, malformed items, and empty/missing fields are rejected.
- **Implementation:** `crates/compiler/src/interface.rs` adds a zero-dependency
  line tokenizer/string decoder, recursive type/parameter/clause-list parsers,
  item parsers for all `InterfaceItem` variants, and
  `ModuleInterface::parse`; method versus associated-function reconstruction
  uses the leading `self` receiver convention.
- **Tests:** interface unit tests
  `parses_canonical_interface_text_round_trip` (sample interface with all item
  kinds, contract-bearing interface, optional final newline, and multi-module
  re-export interfaces) and `rejects_malformed_or_tampered_interface_text`
  (format mismatch, fingerprint tamper, noncanonical whitespace, malformed
  constant line, empty/truncated text). Derived counts: 222 compiler unit
  tests, 181 UI cases, 58 run cases, 72 oracle cases, 41 trace cases, 204
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records canonical interface text
  round-trip validation; `docs/forward-design.md` updates Epic 7 current
  state and the serialization open question; `docs/plan.md` adds the D216
  milestone row and range; `docs/handover.md` updates current state, suite
  version, pitfalls, and next-slice wording; `AGENTS.md` records the interface
  parsing invariant and decision list; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D217 — Guarded tuple match arms — 2026-12-27 — accepted

- **Slice scope:** Epic 8 S3 tuple-pattern slice following D206/D207/D213.
  Tuple `match` arms accept an optional `if expr` guard (`case Pattern if
  guard:`) whose expression can reference the arm's pattern bindings.
  Enum/Option/Result match guards remain rejected, and no enum-guard semantics
  are added.
- **Semantics:** guard expressions must have type `Bool` (`E0004` otherwise);
  guards on enum/Option/Result matches are `E0004` (with existing duplicate
  variant diagnostics if repeated). Guarded arms do not contribute pattern
  coverage to later-arm reachability or whole-match exhaustiveness, but remain
  reachable until an earlier unguarded arm covers them. Lowering evaluates
  pattern-literal tests and the guard from a cloned scrutinee destructured
  into guard-scope bindings, then either executes the body by destructuring
  the original hidden scrutinee or falls through to the next arm without
  consuming affine scrutinee values. Multiple guards on repeated fallthrough
  arms each see their own cloned bindings, and all existing ownership/drop
  lowering, interpreter, LLVM, CFG, and proof paths are reused.
- **Implementation:** `crates/compiler/src/ast.rs` adds `MatchArm.guard`;
  `parser.rs` parses an optional `if` expression after the pattern before the
  body; `resolve.rs` resolves guards in a cloned-scrutinee guard scope with
  guard bindings, combines pattern-literal tests with the guard condition,
  excludes guarded arms from tuple-matrix coverage, and emits non-Bool/enum
  guard diagnostics.
- **Tests:** parser unit test `parses_tuple_match_guards`; resolver unit test
  `resolves_tuple_match_guards_and_diagnostics` (guard lowering without
  residual `Stmt::Match`, later-arm reachability, enum guard rejection,
  non-Bool guard rejection, guarded-wildcard non-exhaustiveness); fixtures
  `tests/run/match_tuple_guard` and `tests/oracle/match_tuple_guard` (literal
  and binding guards, repeated guard fallthrough, nested tuples, affine string
  bindings), `tests/ui/match_tuple_guard_non_bool`,
  `tests/ui/match_tuple_guard_enum`, and
  `tests/prove/match_tuple_guard_proved` (symbolic guarded tuple match with
  affine string fallthrough verified). Derived counts: 224 compiler unit
  tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace cases, 205
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records guarded tuple match arms;
  `docs/forward-design.md` updates Epic 8/9 current state and S3 staging;
  `docs/plan.md` adds the D217 milestone row and range; `docs/handover.md`
  updates current state, suite version, pitfalls, and next-slice wording;
  `AGENTS.md` records the tuple-match guard invariant and decision list;
  `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D218 — Persisted module interface cache artifacts — 2026-12-27 — accepted

- **Slice scope:** Epic 7 interface persistence follow-up to D216/D110.
  Native separate-compilation module object cache entries now persist the
  module's canonical interface text as `iface-<key>` alongside `obj-<key>`,
  and object-cache hits validate the artifact through
  `ModuleInterface::parse`. No linker consumption, interface-driven cross-module
  linking, CLI/ABI, or whole-program target behavior changes.
- **Semantics:** `emit_modules`/`emit_modules_ll` carry a fourth canonical
  interface text element derived from `Program::interfaces`; module executable
  keys ignore the extra element (so existing key composition is unchanged).
  On a module-object cache hit, the object is reused only when the persisted
  interface text matches the current rendered interface byte-for-byte and
  round-trips through `ModuleInterface::parse`; a missing or corrupted
  artifact recompiles only that module object and atomically rewrites its
  interface artifact. Cached executable hits remain unchanged.
- **Implementation:** `crates/compiler/src/llvm_ir.rs` and `lib.rs` extend
  separate-compilation module tuples with canonical interface text;
  `crates/compiler/src/driver.rs` updates module-cache tuple signatures, adds
  `module_interface_artifact_matches` and
  `write_module_interface_artifact`, and validates/repairs artifacts in
  `build_module_objects`.
- **Tests:** CLI integration test
  `module_objects_validate_persisted_interface_artifacts` in
  `crates/cli/tests/modules.rs` builds a three-module program, checks all
  persisted artifacts parse canonically, then verifies that a missing artifact
  and a tampered artifact each recompile only one module object and repair the
  artifact while preserving executable behavior. LLVM module emission unit
  test also checks emitted interface text. Derived counts unchanged: 224
  compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace
  cases, 205 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records persisted/validated module
  object interface artifacts; `docs/forward-design.md` updates Epic 7 current
  state and open question; `docs/plan.md` adds the D218 milestone row and
  range; `docs/handover.md` updates current state, suite version, pitfalls,
  and next-slice wording; `AGENTS.md` records the cache invariant and
  decision list; `README.md` updates the decision range.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D219 — Multi-module native static-library separate compilation — 2026-12-27 — accepted

- **Slice scope:** follows D110/D134/D218. Native `build --library` programs
  with more than one code-bearing module now emit scoped library IR per
  module, compile `-fPIC` module objects with cached `iface-<key>` artifacts,
  and assemble/cache the static archive instead of falling back to one
  whole-program library IR. Single-module libraries, library `emit`, wasm32,
  generated Rust crates, and `--link` rejection keep their existing behavior.
- **Semantics:** scoped library modules omit `@main`; user functions in a
  module that are called from another module keep external linkage so
  cross-module calls resolve inside the archive, while all other user
  functions, drop/clone helpers, and private constants remain `internal` and
  `export "C"`/`"Rust"` wrappers stay global. Cross-module global symbols keep
  their existing module-qualified mangled names; distinct libraries therefore
  do not clash on internal helpers. Archive members are staged as
  `module-<index>.o` in stable program order. Library module objects are cached
  as `lobj-<digest>` keyed by module library-object cache format, module IR,
  semantic cache identity, Clang path/version, `-fPIC`, and profile flags,
  with persisted canonical `iface-<key>` validation/repair on hits. The archive
  caches as `lib-<digest>` keyed by the module library cache format, Clang/
  `ar` path/version, profile flags, and ordered module names plus module-object
  cache keys; warm builds copy the cached archive, `OCTO_CACHE=0` bypasses
  both caches, and `--link` remains rejected for libraries.
- **Implementation:** `crates/compiler/src/llvm_ir.rs` adds
  `emit_library_module`/`emit_library_modules` and cross-module call-symbol
  collection for external linkage; `crates/compiler/src/lib.rs` re-exports
  `emit_library_modules_ll`; `crates/compiler/src/driver.rs` adds library
  module-object/archive cache keys, `ModuleObjectKind` `-fPIC` object builds,
  and `compile_modules_to_library_with_profile`/archive staging;
  `crates/cli/src/main.rs` routes multi-module `build --library` through the
  scoped module path.
- **Tests:** compiler unit test
  `emit_library_modules_keeps_cross_module_calls_external_and_helpers_internal`;
  CLI integration tests
  `multi_module_libraries_compile_separate_objects_and_link_exports` in
  `crates/cli/tests/modules.rs` (two multi-module archives linked into one C
  host, deterministic archive members, private helper collision isolation) and
  `multi_module_library_caches_objects_and_archives` in
  `crates/cli/tests/cache.rs` (cold/warm caching, `-fPIC`, byte-identical
  archives, edited-module-only recompilation, interface-artifact repair).
  Derived counts: 225 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 205 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records scoped multi-module library IR
  and cache/artifact behavior; `docs/forward-design.md` updates Epic 7 current
  state and open question; `docs/plan.md` adds the D219 milestone row and
  range; `docs/handover.md` updates current state, suite version, pitfalls,
  and next-slice wording; `AGENTS.md` records the decision range;
  `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D220 — Multi-module freestanding wasm library separate compilation — 2026-12-27 — accepted

- **Slice scope:** follows D029/D134/D218/D219. Freestanding wasm32 library
  builds (`build --library --target wasm32-unknown-unknown`) with more than
  one code-bearing module now emit scoped library IR per module, compile wasm
  module objects with cached `iface-<key>` artifacts, and link/cache the final
  wasm module instead of using one whole-program wasm IR. Single-module wasm
  libraries, wasm `emit`, native libraries/executables, generated Rust crates,
  and `--link` rejection keep their existing behavior.
- **Semantics:** scoped wasm library modules use the wasm target triple, omit
  `@main`, keep cross-module called user functions external while other user
  functions and helpers stay `internal`, and emit each `export "C"` wrapper
  (`"wasm-export-name"` plus `@llvm.used` anchor) only in its defining module.
  Module objects cache as `wobj-<digest>` keyed by wasm module-object cache
  format, target triple, module IR, semantic cache identity, Clang
  path/version, and profile flags, with persisted canonical `iface-<key>`
  validation/repair. The linked zero-import wasm module caches as
  `wasm-<digest>` keyed by wasm module library format, target triple,
  Clang/version, embedded runtime digest, profile flags, runtime export
  symbols, and ordered module names plus wasm module-object cache keys; warm
  builds copy the cached module, `OCTO_CACHE=0` bypasses caches, and linking
  always uses `-O0` with the embedded runtime as before.
- **Implementation:** `crates/compiler/src/llvm_ir.rs` adds
  `emit_wasm_library_module`/`emit_wasm_library_modules` and scope-filters the
  wasm `@llvm.used` export anchor; `crates/compiler/src/lib.rs` re-exports
  `emit_wasm_library_modules_ll`; `crates/compiler/src/driver.rs` adds
  `ModuleObjectKind::WasmLibrary` (`wobj-`), wasm module-object/module cache
  keys, `compile_wasm_module_object`, and
  `compile_modules_to_wasm_library_with_profile`;
  `crates/cli/src/main.rs` routes multi-module wasm `build --library` through
  the scoped module path.
- **Tests:** compiler unit test
  `emit_wasm_library_modules_scopes_exports_and_cross_module_calls`; CLI
  integration tests `multi_module_wasm_library_builds_and_runs_in_node` in
  `crates/cli/tests/wasm.rs` (export call across modules in Node when
  available) and `multi_module_wasm_library_caches_objects_and_module` in
  `crates/cli/tests/cache.rs` (cold/warm caching, byte-identical modules,
  edited-module-only recompilation, `wobj-`/`iface-` counts). Derived counts:
  226 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41
  trace cases, 205 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records scoped multi-module wasm
  library IR/cache behavior; `docs/forward-design.md` updates Epic 7 current
  state; `docs/plan.md` adds the D220 milestone row and range;
  `docs/handover.md` updates current state, suite version, pitfalls, and
  next-slice wording; `AGENTS.md` records the decision list and module-cache
  invariant; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D221 — Multi-module generated Rust crate module archive path — 2026-12-27 — accepted

- **Slice scope:** follows D026/D027/D134/D219. `--rust-crate` builds for a
  program with more than one code-bearing module now compile the generated
  crate archive through the scoped native library module path (`lobj-`/
  `iface-`/`lib-`) instead of one whole-program library IR; the generated
  Rust crate files and exported wrappers are unchanged, and single-module
  crates keep the whole-program archive path.
- **Semantics:** scoped module IR keeps cross-module called functions
  external and other user functions/helpers internal; Rust export wrappers
  remain global, module objects compile with `-fPIC` and cache with validated
  `iface-<key>` artifacts, and the archive caches as `lib-<digest>` keyed by
  ordered module-object keys. No new syntax, ABI, or runtime behavior changes.
- **Implementation:** `crates/cli/src/main.rs` selects
  `emit_library_modules_ll` + `compile_modules_to_library_with_profile` when
  `code_module_names(program).len() > 1` in `build_rust_crate`; otherwise it
  keeps `emit_library_ll` + `compile_ll_to_library_with_profile`.
- **Tests:** CLI integration test
  `multi_module_rust_crate_uses_cached_module_objects` in
  `crates/cli/tests/cache.rs` builds a multi-module `--rust-crate` cold and
  warm, checks two module compile invocations, `lib-`/`lobj-`/`iface-` cache
  entries, deterministic archive members, and warm clang-only `--version`
  probing. Derived counts unchanged: 226 compiler unit tests, 183 UI cases,
  59 run cases, 73 oracle cases, 41 trace cases, 205 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records the multi-module crate archive
  path; `docs/forward-design.md` updates Epic 7 current state;
  `docs/plan.md` adds the D221 milestone row and range; `docs/handover.md`
  updates current state, suite version, pitfalls, and next-slice wording;
  `AGENTS.md` records the decision list and module-cache invariant;
  `README.md` updates the decision range.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
## D222 — Proof-lite canonical nonlinear monomial identities — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation. Non-linear multiplication of
  symbolic integers previously created independent fresh product symbols for
  each syntactic `a * b` (D200), so commutative, associative, constant-scaled,
  and negated forms of the same product could not be recognized as equal.
  Products now canonicalize into a sorted multiset of primitive linear factors
  with one scalar scale and share a single opaque product variable per
  monomial, while retaining D200 sign/lower-bound inference and taint
  conservatism for unknown-sign products. No CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** `eval_nonlinear_mul` decomposes each operand
  into a scalar scale plus primitive normalized linear factors (dividing
  coefficients and constants by their gcd and normalizing the first nonzero
  coefficient positive), flattening already-modeled product factors when an
  operand is an exact scalar multiple of a product variable. Factors sort
  deterministically into a monomial key; the first occurrence creates a fresh
  product variable, and repeated monomial forms reuse it. Sign bounds are
  added as in D200; when neither nonnegative nor nonpositive is proven, the
  product symbol is tainted so dependent counterexamples report `unknown`
  rather than `failed`. No general nonlinear product equality is asserted.
- **Implementation:** `crates/compiler/src/prove.rs` adds `LinFactor`,
  `gcd_i128`, `normalize_lin_factor`, and `decompose_lin_factor`, adds
  `nonlinear_products`/`product_terms` maps to `Fresh`, and rewrites
  `eval_nonlinear_mul`.
- **Tests:** extends compiler unit test
  `models_nonlinear_multiplication_sign_bounds` with commutative, associative,
  scaled, negated, and unknown-equality cases; adds prove fixture
  `nonlinear_monomial_identities` (5 proved, 0 failed, 2 unknown). Derived
  counts: 226 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases,
  41 trace cases, 206 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records canonical monomial identities
  and unknown-sign taint; `docs/forward-design.md` updates Epic 9 current
  state and S2 staging; `docs/plan.md` adds the D222 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
## D223 — Proof-lite variable-divisor quotient and remainder relation — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D199/D202/D222.
  Variable-divisor `/` and `%` previously allocated independent quotient and
  remainder symbols with sign/magnitude bounds only, so `(x / d) * d + x % d
  == x` stayed `unknown` even when divisor and dividend signs were proven.
  When both signs are context-proven, quotient and remainder symbols are now
  shared per `(dividend, divisor)` linear key and linked by the exact
  truncating identity `q * d + r == x` through the D222 canonical monomial
  product. Unknown divisor sign keeps the D199/D202 bounds or out-of-fragment
  behavior; no CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** for a context-proven positive or negative
  divisor and context-proven dividend sign, `q` and `r` are created once per
  exact linear `(dividend, divisor)` pair. Sound truncating bounds constrain
  `q` and `r` (quotient sign and `|q| <= |x|`, remainder sign and
  `|r| <= |d| - 1`), and `eval_nonlinear_mul` builds the shared product
  monomial `q * d` with proven sign bounds before asserting `q * d + r == x`.
  The pair uniquely determines truncating quotient/remainder for nonzero `d`,
  so related `/` and `%` expressions constrain each other while missing
  remainder facts still fail honestly and unknown-sign divisor cases stay
  `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `Fresh::divmod_pairs`, rewrites the proven-sign branch of
  `eval_variable_divmod` to allocate/reuse shared `(q, r)` symbols, add
  combined truncating bounds, evaluate `q * d` via `eval_nonlinear_mul` with
  the bounds-aware context, and assert the exact linear identity.
- **Tests:** new compiler unit test
  `models_variable_divisor_quotient_remainder_relation`; new prove fixture
  `variable_divisor_identities` (6 proved, 1 failed, 1 unknown). Derived
  counts: 227 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases,
  41 trace cases, 207 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records the shared variable-divisor
  quotient/remainder relation; `docs/forward-design.md` updates Epic 9
  current state and S2 staging; `docs/plan.md` adds the D223 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
## D224 — Proof-lite variable-divisor relation for unknown-sign dividends — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D223. The shared
  variable-divisor quotient/remainder identity now also applies when only the
  divisor sign is context-proven and the dividend sign is unknown:
  `(x / d) * d + x % d == x` and related quotient bounds prove without a
  dividend-sign precondition. Unknown divisor sign keeps the D199/D202
  bounds/out-of-fragment behavior; no CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** with proven divisor sign, `(q, r)` is shared
  by exact `(dividend, divisor)` linear key and constrained by divisor-based
  `|r| <= |d| - 1` bounds plus the exact identity `q * d + r == x` through the
  D222 canonical monomial. When the dividend sign is unknown, quotient bounds
  are encoded conditionally (`x >= 0 => 0 <= q <= |x|` for positive divisor and
  the corresponding negative-divisor sign cases) as disjunctive linear facts.
  The product of unconstrained sign is tainted so dependent counterexamples
  report `unknown` instead of `failed`.
- **Implementation:** `crates/compiler/src/prove.rs` generalizes the shared
  pair branch in `eval_variable_divmod`, adds conditional quotient bounds for
  unknown-sign dividends, and keeps the exact product identity.
- **Tests:** new compiler unit test
  `models_variable_divisor_relation_for_unknown_dividend_sign`; new prove
  fixture `variable_divisor_unknown_dividend` (5 proved, 0 failed, 1 unknown).
  Derived counts: 228 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 208 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records conditional bounds and the
  shared relation for unknown-sign dividends; `docs/forward-design.md`
  updates Epic 9 current state and S2 staging; `docs/plan.md` adds the D224
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
## D225 — Proof-lite conditional remainder bounds for unknown-sign dividends — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D224. When the divisor
  sign is context-proven but the dividend sign is unknown, remainder `%` now
  adds conditional sign and magnitude bounds (`x >= 0 => 0 <= r <= x` and
  `x <= 0 => x <= r <= 0`) alongside the existing divisor-based
  `|r| <= |d| - 1` bounds and shared `q * d + r == x` relation. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** truncating remainder takes the dividend's sign
  (or is zero) and satisfies `|r| <= |x|`, so the conditional disjunctive
  bounds are sound for any nonzero divisor. The shared nonlinear product
  remaining tainted keeps unguarded or counterexample-dependent claims
  `unknown` rather than `failed`, while branch-refined claims prove.
- **Implementation:** `crates/compiler/src/prove.rs` adds the conditional
  bounds in the unknown-dividend-sign path of `eval_variable_divmod`.
- **Tests:** new compiler unit test
  `models_conditional_remainder_bounds_for_unknown_dividend_sign`; new prove
  fixture `variable_divisor_conditional_remainder` (4 proved, 0 failed,
  1 unknown). Derived counts: 229 compiler unit tests, 183 UI cases, 59 run
  cases, 73 oracle cases, 41 trace cases, 209 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records conditional remainder bounds;
  `docs/forward-design.md` updates Epic 9 current state and S2 staging;
  `docs/plan.md` adds the D225 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
## D226 — Proof-lite literal-backed symbolic list reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation. Symbolic-index reads on
  literal-backed lists previously stayed out of fragment because symbolic
  reads only handled parameter-backed element shapes. For scalar `Int`/`Bool`
  literal-backed lists of at most 64 elements, `xs[i]` now adds non-trapping
  index bounds and relates a fresh result symbol to each element through
  conditional equalities (`i == k => result == items[k]`), making in-range
  symbolic reads exact. String/aggregate elements, larger literals, and
  symbolic writes to literal-backed lists stay out of fragment; no CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** the conditional equations hold for every
  in-range index because the non-trapping bounds force the index into the
  literal length; unmatched positions are vacuous. Repeated reads on the same
  literal and index therefore agree, branch/requires context can narrow the
  index and object bounds, and genuinely wrong claims now report `failed`
  instead of `unknown`. Literal list items are updated by constant-index
  writes first, so writes feed the read model consistently.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `LITERAL_SYMBOLIC_READ_MAX`, `literal_symbolic_element`, and the
  literal-backed branch in `ExprKind::Index` before parameter-list symbolic
  reads.
- **Tests:** new compiler unit test
  `models_symbolic_index_reads_on_literal_lists`; new prove fixture
  `literal_symbolic_index` (5 proved, 1 failed, 1 unknown). The existing
  `list_element_unknown` fixture now reports its negative literal-index
  counterexample as `failed` rather than `unknown` because the read is exact.
  Derived counts: 230 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 210 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records exact scalar literal-backed
  symbolic reads and remaining out-of-fragment shapes; `docs/forward-design.md`
  updates Epic 9 current state, S2 staging, and recorded gaps; `docs/plan.md`
  adds the D226 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
## D227 — Proof-lite literal-backed structural symbolic list reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D226. Symbolic-index reads
  on small literal-backed lists of tuple/struct elements built recursively
  from `Int`/`Bool` (directly or as struct/tuple fields) now select exactly
  through conditional leaf-field equations, so `xs[i].x` bounds, cross-field
  sums, nested tuple fields, and repeated structural reads prove. String/
  enum/list elements and larger literals stay out of fragment; no CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** the result takes a fresh structural shape from
  the first item via `fresh_like`, then for every literal position `k` adds
  `i == k => result == items[k]` recursively over scalar leaves (linear
  equalities for `Int`, iff facts for `Bool`). Non-trapping index bounds force
  some position to match, so the conditional facts are exact; wrong claims
  depend on actual item values and report `failed`, while unsupported shapes
  return `None` and stay `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` generalizes
  `literal_symbolic_element` with `literal_selectable` and
  `conditional_symbol_equal`, replacing the scalar-only construction.
- **Tests:** new compiler unit test
  `models_symbolic_index_reads_on_structural_literal_lists`; new prove fixture
  `literal_structural_index` (5 proved, 1 failed, 1 unknown). Derived counts:
  231 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41
  trace cases, 211 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records recursive structural literal
  selection and remaining out-of-fragment shapes; `docs/forward-design.md`
  updates Epic 9 current state, S2 staging, and recorded gaps; `docs/plan.md`
  adds the D227 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
## D228 — Proof-lite literal-backed enum symbolic list reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D227. Symbolic-index reads
  on small literal-backed lists of known-variant enum/Option/Result values now
  select exactly through conditional discriminant facts and cached payload
  equalities, covering same-variant, mixed-variant, and nested-enum literal
  lists. String/list elements and larger literals stay out of fragment; no
  CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** the result is a fresh unknown-variant enum
  symbol whose discriminant is constrained per literal position by
  `i == k => disc == variant[k]`. Payloads reuse the D145
  `(disc, variant, field)` cache, and each position asserts
  `i == k => payload == item.field` recursively through the shared conditional
  equality helper, including nested enum payload discriminants. Non-trapping
  index bounds guarantee some position matches, so later matches see exact
  variants and payloads while unsupported payload shapes return `None`.
- **Implementation:** `crates/compiler/src/prove.rs` extends
  `literal_selectable` to known-variant selectable enums and adds recursive
  enum handling to `conditional_symbol_equal`, removing the separate
  top-level enum helper in favor of the shared path.
- **Tests:** new compiler unit test
  `models_symbolic_index_reads_on_enum_literal_lists`; new prove fixture
  `literal_enum_index` (4 proved, 1 failed, 1 unknown). Derived counts: 232
  compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace
  cases, 212 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records recursive known-variant enum
  literal selection and remaining out-of-fragment shapes; `docs/forward-design.md`
  updates Epic 9 current state, S2 staging, and recorded gaps; `docs/plan.md`
  adds the D228 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D229 — Proof-lite literal-backed string symbolic list reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D228. Symbolic-index reads
  on small literal-backed lists of `Str` elements with known literal content
  or a structural origin now select through conditional element facts,
  including strings nested in tuple/struct/known-variant enum payloads. No
  CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** when every literal item is a string with the
  same known content, the selected result is that exact string value (length
  and content), so equality, length, and concatenation goals prove directly.
  Otherwise the result is a fresh string symbol and each position adds
  `index == k => result.len == item[k].len` plus
  `index == k => str_equality_predicate(result, item[k])`; non-trapping index
  bounds guarantee some position matches, so branch-narrowed equalities,
  lengths, and parameter-backed clones prove while cross-literal content
  comparisons stay on the opaque-content boundary and report `unknown`
  (`OpaqueStringContent`). Unsupported elements, nested-list elements, and
  lists beyond the 64-element cap still return `None` and stay out of fragment.
- **Implementation:** `crates/compiler/src/prove.rs` admits known-content or
  known-origin `Sym::Str` in `literal_selectable`, adds
  `homogeneous_literal_string` for shared exact content, and adds the
  `(Sym::Str, Sym::Str)` conditional equality path in
  `conditional_symbol_equal`.
- **Tests:** new compiler unit test
  `models_symbolic_index_reads_on_string_literal_lists`; new prove fixture
  `literal_string_index` (5 proved, 1 failed, 1 unknown). Updated
  `literal_structural_index` and `literal_enum_index` fixtures and unit tests to
  prove length-only string payload goals and keep a mixed cross-literal
  equality as the `OpaqueStringContent` unknown boundary; updated the scalar
  fixture unit test's `str_elem` unknown cause to `OpaqueStringContent`.
  Derived counts: 233 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 213 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records string literal selection and the
  opaque cross-literal boundary; `docs/forward-design.md` updates Epic 9
  current state, S2 staging, and recorded gaps; `docs/plan.md` adds the D229
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D230 — Proof-lite literal-backed nested list symbolic reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D229. Symbolic-index reads
  on small literal-backed lists whose elements are themselves literal-backed
  nested lists now select recursively when all alternatives have compatible
  fixed list/struct/enum payload shapes, covering constant and symbolic inner
  indices, repeated reads, `len`, string lengths, tuple/struct fields,
  list-valued struct fields, and deeper nesting. Ragged/conflicting list
  shapes and nested enum elements stay out of fragment; no CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** before adding any facts, `literal_shape` and
  `merge_literal_shape` validate that every outer alternative agrees on nested
  list arities and recursively on struct fields and repeated enum-variant
  fields (different enum variants may coexist). A fresh result preserves exact
  fixed list slots via `fresh_literal_like` rather than `fresh_like`'s
  arbitrary list; `conditional_symbol_equal` then adds
  `index == k => result.len == item.len` and recursively equates each fixed
  slot, so inner constant/symbolic reads see exact item values while ragged or
  shape-conflicting literals return `None` before any conditional facts are
  added. Nested enum slots are created as unknown-variant symbols and
  `literal_selectable` rejects them on a second selection, leaving that case
  conservatively `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds `LiteralShape`,
  `literal_shape`, `merge_literal_shape`, `Fresh::fresh_literal_like`, list
  support in `literal_selectable`, a `(Sym::List, Sym::List)` branch in
  `conditional_symbol_equal`, prevalidation in `literal_symbolic_element`, and
  nested-list payload creation for enum payloads via `fresh_literal_like`.
- **Tests:** new compiler unit test
  `models_symbolic_index_reads_on_nested_literal_lists`; new prove fixture
  `literal_nested_list_index` (9 proved, 1 failed, 2 unknown). Derived counts:
  234 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41
  trace cases, 214 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records recursively uniform nested-list
  selection and ragged/nested-enum/opaque boundaries; `docs/forward-design.md`
  updates Epic 9 current state, S2 staging, and recorded gaps; `docs/plan.md`
  adds the D230 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D231 — Proof-lite literal-backed symbolic list index writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D230. Direct
  symbolic-index element writes into small literal-backed lists now model
  exact updated element values for later constant and symbolic reads, covering
  parameter/literal values, repeated writes to the same key, distinct-index
  writes under context disjointness, boolean/string/struct literals, and
  constant-index reads of updated or untouched slots. Nested literal-list
  symbolic writes remain out of fragment; no CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** after validating that every old slot and the
  written value are selectable with mutually compatible fixed list/struct/enum
  shapes, `symbolic_literal_list_store` adds non-trapping index bounds into a
  local buffer and rebuilds each slot `k` as a fresh selectable symbol with
  `index == k => slot' == value` and `index != k => slot' == old slot`
  conditional equations. Bounds and facts are committed only after every slot
  is built, so unsupported or ragged value shapes leave the write out of
  fragment without partial constraints. Existing literal selection then reads
  the rebuilt slots exactly, so false postconditions now report `failed`
  instead of staying `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `symbolic_literal_list_store` and routes `PlaceStep::SymbolicIndex` writes on
  `items.is_some()` lists to it while leaving nested rest paths and
  parameter-backed list storage on their existing D142 paths.
- **Tests:** new compiler unit test
  `models_symbolic_index_writes_into_literal_lists`; new prove fixture
  `literal_symbolic_writes` (9 proved, 1 failed, 1 unknown). Updated
  `list_element_unknown` (`mutate_elem` now `failed`) and `list_place_unknown`
  (`symbolic_index_assign` now `failed`, exit 1) to reflect the stronger
  model. Derived counts: 235 compiler unit tests, 183 UI cases, 59 run cases,
  73 oracle cases, 41 trace cases, 215 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records direct literal-list
  symbolic-index writes and remaining nested-write boundary;
  `docs/forward-design.md` updates Epic 9 current state, S2 staging, and
  recorded gaps; `docs/plan.md` adds the D231 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D232 — Proof-lite literal-backed nested symbolic list index writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D231. Symbolic-index writes
  now follow nested place paths into literal-backed nested lists (for example
  `xs[i][j] = v` and `xs[i].items[j] = v`), updating each candidate slot clone
  through the remaining path and conditionally selecting the updated slot.
  Constant inner indices, symbolic inner indices, struct-field list paths, and
  repeated writes at constant inner indices prove; shape-changing nested writes
  stay out of fragment, and repeated writes where both outer and inner indices
  are symbolic can exhaust the deterministic DNF budget and stay `unknown`. No
  CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `symbolic_literal_list_store` takes the
  remaining place path; for each outer literal position it either uses the
  written value directly (empty rest) or writes into a clone of the old slot
  with `write_place_path`, then validates the updated slot is selectable and
  shape-compatible with the old slot before committing any facts into the
  outer slot's conditional old/new equations. Local bounds/facts are staged
  until every slot is built, so shape-incompatible nested writes return
  `false` without partial constraints.
- **Implementation:** `crates/compiler/src/prove.rs` extends
  `symbolic_literal_list_store` with `rest`/`context`, recursively builds and
  validates updated candidate slots, and routes nested `SymbolicIndex` writes
  on literal-backed lists through it.
- **Tests:** new compiler unit test
  `models_nested_symbolic_index_writes_into_literal_lists`; new prove fixture
  `literal_nested_symbolic_writes` (6 proved, 1 failed, 2 unknown). Updated the
  D231 unit test and `literal_symbolic_writes` fixture (`nested_write` now
  proved; 10 proved, 1 failed, 0 unknown). Derived counts: 236 compiler unit
  tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace cases, 216 prove
  cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nested literal-list
  symbolic-index writes and shape/budget boundaries; `docs/forward-design.md`
  updates Epic 9 current state, S2 staging, and recorded gaps; `docs/plan.md`
  adds the D232 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D233 — Proof-lite branching pure return-expression summaries — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation following D232. Clause-free
  functions with multiple explicit returns now summarize branching outcomes as
  conditional return cases (`path_i => result == value_i`) when every return
  path is modeled and both path conditions and return expressions are strictly
  parameter-derived; calls to prelude `min`/`max`/`abs` and similar branching
  pure helpers prove exact postconditions, and impossible postconditions now
  report `failed`. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `FunctionAnalysis`/`FunctionSummary` carry
  `ReturnCase` entries capturing each explicit return's symbolic path condition
  and value template only when there is no uniform D167 result template, no
  fallthrough, and every return state is modeled and aligned with its return
  value. `instantiate_bf_strict` substitutes only mapped parameter Int/Bool
  variables and rejects unmapped internal or opaque variables; return templates
  that instantiate to tainted/internal symbols are rejected. At call sites,
  `instantiate_return_cases` allocates a fresh result shape symbol and adds
  `condition_i => result == value_i` facts through `conditional_symbol_equal`;
  any unmarshallable condition or template falls back to the existing tainted
  arbitrary result, so counterexamples depending on opaque conditions stay
  `unknown`.
- **Implementation:** `crates/compiler/src/prove.rs` adds `ReturnCase`,
  `FunctionAnalysis.return_cases`, `FunctionSummary.ret_cases`,
  `instantiate_bf_strict`, `instantiate_return_cases`, return-case capture in
  `analyze_function`, summary propagation in `compute_function_summaries`, and
  the `ret_template` → return cases → tainted fallback result selection order
  in `prepare_summary_call_with_args`.
- **Tests:** new compiler unit test
  `models_branching_return_summaries`; new prove fixture
  `branch_return_summaries` (5 proved, 1 failed, 1 unknown). Updated stronger
  verdicts in unit tests `attributes_provenance_rules_and_unknown_causes`,
  `instantiates_pure_return_templates`,
  `uses_proved_call_summaries_with_tainted_result_fallback`, and
  `summarizes_clause_free_functions_conservatively` (adding opaque string
  branch cases to preserve tainted-fallback coverage), and in prove fixtures
  `call_summary_clause_free_unknown`, `call_summary_result_template_unknown`,
  `out_of_fragment_unknown` (`ident` now `failed`), and `reverse_unknown`
  (`add_reverse` now `proved`). Derived counts: 237 compiler unit tests, 183 UI
  cases, 59 run cases, 73 oracle cases, 41 trace cases, 217 prove cases, 32
  wasm C exports.
- **Canonical docs:** `docs/design.md` records conditional branching return
  cases and tainted-fallback boundaries; `docs/forward-design.md` updates Epic
  9 current state and S4 summary staging; `docs/plan.md` adds the D233
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D234 — Proof-lite branching `mut ref` effect summaries — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation following D233. Summarized `mut ref`
  parameters whose final values differ across branches now transfer as
  conditional effect cases when every terminal state is modeled and each path
  condition and final value template is strictly parameter-derived. This
  covers conditional integer/boolean/double-parameter updates, struct field
  updates, literal list/string replacements, and local/statement/expression
  operator-call sites; opaque path conditions (for example string comparisons)
  and unsupported final shapes keep the D168 tainted havoc fallback. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `MutRefEffect::Cases { initial, cases }` stores
  `MutRefCase { condition, template }` pairs captured only when the parameter's
  final value varies across modeled return states and every state's path
  condition instantiates strictly over parameters (`instantiate_bf_strict`)
  and every final template instantiates without tainted/internal symbols.
  At call sites, `instantiate_mut_ref_cases` stages case facts, instantiates
  each condition with the template/initial-caller pairings, rejects newly
  tainted templates or non-marshallable conditions, allocates a fresh result
  shape (preserving literal-backed list shape when the first case is a literal
  list), and adds `condition_i => final == value_i` facts through
  `conditional_symbol_equal`; any failure returns `None` so the caller uses the
  conservative tainted havoc. Branching string mutations add conditional length
  facts plus opaque content predicates, so counterexamples depending on content
  stay `unknown` (OpaqueStringContent).
- **Implementation:** `crates/compiler/src/prove.rs` adds `MutRefCase`,
  `MutRefEffect::Cases`, `instantiate_mut_ref_cases`, branch-case capture in
  `analyze_function`'s `mut_effects` computation, and case handling in
  `prepare_summary_call_with_args`.
- **Tests:** new compiler unit test
  `models_branching_mut_ref_effect_summaries`; new prove fixture
  `branch_mut_ref_effects` (6 proved, 3 failed, 1 unknown). Updated stronger
  verdicts in unit test `summarizes_mut_ref_calls_and_scalar_effects`
  (`after_branch_mut` now `failed`, `after_branch_mut_true` proved),
  `summarizes_mut_ref_string_effects` (`after_maybe_dep` remains unknown with
  `OpaqueStringContent` from conditional string content facts), and prove
  fixtures `call_summary_mut_ref_aggregate_unknown` (`after_maybe_bump` now
  `failed`), `call_summary_mut_ref_unknown` (`after_branch_mut` now `failed`),
  and `compound_overload_unknown` (`add_pair` now `proved`). Derived counts:
  238 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41
  trace cases, 218 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records branching `mut ref` effect cases
  and fallback boundaries; `docs/forward-design.md` updates Epic 9 current
  state, S4 summary staging, and recorded gaps; `docs/plan.md` adds the D234
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D235 — Proof-lite branch-summary path conditions over struct fields — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation following D234. Branch-summary path
  conditions for both D233 return cases and D234 `mut ref` effect cases now
  resolve struct-field paths and literal parameter paths of any parameter, not
  only paths present in the return/effect template. This lets branching pure
  helpers compare or select struct fields (`min_point(p, q)` with `p.x < q.x`)
  and lets conditional mutations depend on fields or literal-list elements of
  other parameters (`bump_if_less(x, p.x)`, `xs[0] > 0`). Opaque or
  non-marshallable conditions and tainted/internal templates keep their
  existing tainted fallbacks. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** `build_summary_maps` now accepts an optional
  condition alongside the template and applies `add_template_path_maps`,
  `add_derived_path_maps`, and `add_literal_path_maps` to a `Sym::Bool`
  wrapper of the condition after the template, using the same parameter and
  initial-caller path bases. `build_condition_template_maps` exposes this for
  return-case capture/instantiation and `mut ref` effect-case capture/
  instantiation; `instantiate_bf_strict` still rejects unmapped internal or
  opaque variables, and value/effect templates remain strictly validated for
  taint. Only path-variable mappings are added, so condition substitutions are
  exactly the existing parameter substitutions rather than new facts.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `build_summary_maps`/`build_condition_template_maps` and routes D233 and D234
  condition validation/instantiation through them.
- **Tests:** new compiler unit test
  `models_struct_field_branch_conditions_in_summaries`; new prove fixture
  `struct_field_branch_conditions` (4 proved, 1 failed, 0 unknown). Updated
  stronger verdicts in unit test
  `models_short_circuit_operator_calls_through_summaries` (`forward_branching`
  now `failed`), and prove fixtures `compound_fallback_unknown`
  (`add_pair` now `failed`), `forward_boolean_short_circuit_unknown`,
  `operator_boolean_unknown`, `operator_reverse_boolean_unknown`, and
  `operator_unknown` (`combine`/`add_unknown` now `failed`), and
  `reverse_inplace_unknown` (`add_acc` now `proved`). Derived counts: 239
  compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace
  cases, 219 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records branch-condition parameter-path
  resolution for D233/D235 and D234/D235; `docs/forward-design.md` updates Epic
  9 current state, S4 staging, and recorded gaps; `docs/plan.md` adds the D235
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D236 — Proof-lite branch-summary enum discriminant conditions — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4/S3 continuation following D235. Branch-summary
  path conditions for D233 return cases and D234 `mut ref` effect cases now
  resolve enum/Option/Result discriminant comparisons against caller
  discriminants or known variant constants, and call sites receive the
  exhaustive disjunction of instantiated case conditions. This proves
  match-arm helpers and conditional mutations over known enum/Option/Result
  literals, caller-path-narrowed discriminants, and valid opaque enum
  discriminants (`post_bump_unknown`), while genuine impossible
  postconditions still report `failed` and opaque non-marshallable conditions
  still fall back conservatively. No CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** `build_summary_maps` maps each enum/Option/
  Result parameter's `ENUM_DISC_BASE + param` discriminant in `int_sub` to
  the caller symbol's known variant constant or opaque discriminant variable;
  `add_literal_path_maps` does the same for literal-path enum leaves. The
  D233/D234 case instantiation stages bounds atomically and adds
  `or_i condition_i`, which holds because captured cases come from modeled
  exhaustive terminal paths (for example exhaustive `match` arms). Without
  that fact, opaque discriminants outside the covered variants would produce
  spurious `failed` verdicts; with it, conditional result/effect facts compose
  with linear solving.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `insert_lin_sub`/`enum_discriminant_lin`, maps discriminants in
  `build_summary_maps` and `add_literal_path_maps`, adds staged exhaustive
  condition disjunctions in `instantiate_return_cases` and
  `instantiate_mut_ref_cases`, and stages return-case bounds atomically.
- **Tests:** new compiler unit test
  `models_enum_discriminant_branch_conditions_in_summaries`; new prove fixture
  `enum_discriminant_branch_conditions` (12 proved, 1 failed, 0 unknown)
  covering user enums, Option/Result, narrowed discriminants, conditional
  `mut ref` updates with known/opaque variants, and struct-field enum
  conditions. Derived counts: 240 compiler unit tests, 183 UI cases, 59 run
  cases, 73 oracle cases, 41 trace cases, 220 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records discriminant condition mapping
  and exhaustive case disjunctions for D233/D234/D236; `docs/forward-design.md`
  updates Epic 9 current state, S3/S4 staging, and recorded gaps;
  `docs/plan.md` adds the D236 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range; `crates/devtool/tests/devtool.rs`
  updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D237 — Proof-lite branch-summary string equality conditions — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation following D236. Branch-summary path
  conditions (D233 return cases and D234 `mut ref` effect cases) that compare
  `Str` parameters against literals or concatenations now carry their interned
  opaque content-equality predicates through `FunctionSummary` and rebuild
  them against caller string origins at call sites. This proves string-branch
  helpers (`pick`, `bump_if_a`) for literal callers, matching caller path or
  `requires` predicates, balanced `mut ref` branches, and concatenation
  conditions, while unconstrained content-dependent mismatches stay `unknown`
  and known-literal impossible postconditions report `failed`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `analyze_function` records every interned
  opaque predicate variable's origin pair in `FunctionAnalysis`/
  `FunctionSummary.opaque_predicates`. Capture validates conditions with
  `bf_condition_marshallable` (mapped scalar/length variables and interned
  opaque predicates); instantiation uses `instantiate_bf_with_fresh`, which
  substitutes string origins through the existing `str_sub` map (re-normalizing
  concatenation pieces) and calls `Fresh::str_equality_predicate` so caller
  predicates canonicalize and share identity with caller path/`requires`
  predicates. Unmapped origins or anonymous opaque predicates still reject the
  case and keep the D233/D234 conservative fallbacks.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `opaque_predicates` to `FunctionAnalysis`/`FunctionSummary`,
  `bf_condition_marshallable`, `substitute_str_origin`, and
  `instantiate_bf_with_fresh`, routes D233/D234 capture validation and case
  instantiation through them, and removes the superseded strict scalar-only
  condition instantiation helper.
- **Tests:** new compiler unit test
  `models_string_equality_branch_conditions_in_summaries`; new prove fixture
  `string_branch_conditions` (7 proved, 1 failed, 2 unknown) covering literal,
  `requires`-guarded, caller-path, concatenated, and `mut ref` string
  conditions plus conservative unknown mismatches. Updated stronger provenance
  expectations in unit tests `instantiates_pure_return_templates`,
  `uses_proved_call_summaries_with_tainted_result_fallback`,
  `summarizes_clause_free_functions_conservatively`, and
  `models_branching_mut_ref_effect_summaries` (opaque string branch mismatches
  now report `OpaqueStringContent` instead of `OutOfFragment`). Derived counts:
  241 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41
  trace cases, 221 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records string-equality branch predicate
  mapping for D233/D234/D237; `docs/forward-design.md` updates Epic 9 current
  state, S4 staging, and recorded gaps; `docs/plan.md` adds the D237 milestone
  row and range; `docs/handover.md` updates current state, suite version,
  proof-lite pitfalls, next-slice wording, and counts block; `AGENTS.md`
  records the invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D238 — Proof-lite branch-summary string field conditions — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation following D237. Branch-summary path
  conditions (D233 return cases and D234 `mut ref` effect cases) that compare
  `Str` struct fields or list elements against literals now map their interned
  opaque string-content equality predicate origins through the same
  struct-field and literal/list-element path substitutions as the case
  template. This proves string-branch helpers over `Box.name` and
  `List[Str]` elements for `requires`-guarded and literal callers, matching
  caller predicates, and balanced `mut ref` branches, while unconstrained
  content-dependent mismatches stay `unknown` and known-literal impossible
  postconditions report `failed`. No CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** `build_condition_template_maps` now threads the
  summary's `opaque_predicates` origin-pair map into `build_summary_maps`.
  For each opaque predicate variable appearing in a condition, both string
  origins are mapped through `add_template_path_maps`,
  `add_derived_path_maps`, and `add_literal_path_maps` using a synthetic
  `Sym::Str` origin carrier, extending D235/D237 path substitution to opaque
  condition predicates. Unmapped origins still reject the case and keep the
  D233/D234 conservative fallbacks.
- **Implementation:** `crates/compiler/src/prove.rs` extends
  `build_summary_maps`/`build_condition_template_maps` with optional opaque
  predicate origins, builds the predicate map before return/effect case
  capture in `analyze_function`, and passes it through
  `instantiate_return_cases` and `instantiate_mut_ref_cases`.
- **Tests:** new compiler unit test
  `models_string_field_branch_conditions_in_summaries`; new prove fixture
  `string_field_branch_conditions` (6 proved, 2 failed, 1 unknown) covering
  struct-field and list-element string conditions for `requires`-guarded,
  literal, and `mut ref` callers plus conservative unknown/failed cases.
  Derived counts: 242 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 222 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records string-field/list-element
  branch predicate mapping for D233/D234/D238; `docs/forward-design.md`
  updates Epic 9 current state, S4 staging, and recorded gaps; `docs/plan.md`
  adds the D238 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count
  expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D239 — Proof-lite branch-summary enum payload conditions — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation following D238. Branch-summary
  conditions and return/effect templates (D233/D234) that read payload fields
  bound by matches on direct enum/Option/Result parameters now map those
  payload symbols to caller payload symbols. Known literal enum arguments use
  their modeled payload field; opaque enum arguments reuse the deterministic
  caller payload symbol keyed by `(caller discriminant, variant, field index)`
  from the D145 cache. This proves payload-extracting helpers,
  payload-conditioned returns, and payload-guarded `mut ref` effects for
  `Int`/`Bool`/`Str` payloads, while unsupported nested enum expressions (for
  example matching a tuple field) stay `unknown` and impossible known-literal
  postconditions report `failed` as in D145. The slice also fixes a summary
  soundness bug: equality path refinement could simplify caller-visible branch
  guards away from exported summary conditions; exported conditions now use a
  separate unrefined path while internal reasoning keeps the refined path. No
  CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `FunctionAnalysis`/`FunctionSummary` record
  `enum_payloads` maps from `(discriminant, variant, field index)` to modeled
  payload symbols. Capture validates and instantiates cases with identity
  payload substitutions for payloads rooted at direct enum parameters.
  Call-site instantiation maps each such payload through caller literal
  payload fields or `Fresh::enum_payload_like` (sharing the D145 deterministic
  payload cache, using the template shape) and instantiates conditions and
  templates with the same substitutions. Symbolic `State` carries
  `summary_path` alongside `path`; branch, match-arm, assert, bound, and loop
  updates maintain both, while `refine_state` substitutes only `path`.
  Return/effect case capture stores `summary_path` as the exported condition,
  preventing equality branch guards such as `if x == 1` or `if v == 1` from
  being erased.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `FunctionAnalysis`/`FunctionSummary.enum_payloads`,
  `Fresh::fresh_for_template`, `Fresh::enum_payload_like`,
  `extend_enum_payload_identity_maps`, `extend_enum_payload_caller_maps`,
  `instantiate_value_template_with_maps`, `instantiate_template_with_maps`,
  and `State.summary_path`; threads payload maps through return/effect case
  capture and instantiation.
- **Tests:** new compiler unit tests
  `models_enum_payload_branch_conditions_in_summaries` and
  `preserves_equality_branch_guards_in_summaries`; new prove fixture
  `enum_payload_branch_conditions` (10 proved, 4 failed, 1 unknown) covering
  Int/Str/Bool payload conditions, known and opaque payload failures,
  payload-guarded `mut ref` effects, and the nested-enum conservative boundary.
  Updated stronger verdict expectations in unit test
  `substitutes_value_parameter_struct_fields` (`after_wrap` is now `failed`
  because an arbitrary `Has(v)` payload may be negative per D145) and prove
  fixture `call_summary_mut_ref_value_params_unknown` (`after_wrap` now
  `failed`, exit 1). Derived counts: 244 compiler unit tests, 183 UI cases, 59
  run cases, 73 oracle cases, 41 trace cases, 223 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records enum-payload summary mapping and
  unrefined exported summary guards for D233/D234/D239; `docs/forward-design.md`
  updates Epic 9 current state, S4 staging, and recorded gaps; `docs/plan.md`
  adds the D239 milestone row and range; `docs/handover.md` updates current
  state, suite version, proof-lite pitfalls, next-slice wording, and counts
  block; `AGENTS.md` records the invariant/status; `README.md` updates the
  decision range; `crates/devtool/tests/devtool.rs` updates count
  expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D240 — Proof-lite nested enum payload branch conditions — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S4 continuation following D239. Enum payload
  symbols in branch-summary conditions/templates now map through already
  mapped enum symbols rather than only direct enum-parameter discriminants.
  Matches on struct fields (`b.m`), literal list elements (`xs[0]`), and tuple
  elements (`w.0`) now resolve payloads for `Int` payloads in return and
  `mut ref` effect cases, while symbolic-index list matches (`xs[i]`) stay
  `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `extend_enum_payload_identity_maps` accepts
  payload entries whose discriminant variable is mapped to an enum symbol or
  is an identity-mapped parameter-rooted path variable. Call-site
  `extend_enum_payload_caller_maps` resolves the caller enum symbol from the
  condition/template map's `sym_sub` (covering direct parameters, struct/tuple
  fields, and literal list elements) and then uses the existing D239 known
  payload field or deterministic `Fresh::enum_payload_like` path. Unresolved
  nested paths conservatively skip mapping so related cases keep the existing
  `unknown` fallback.
- **Implementation:** `crates/compiler/src/prove.rs` updates
  `extend_enum_payload_identity_maps` and
  `extend_enum_payload_caller_maps` to use mapped `sym_sub` enum symbols and
  identity-mapped path discriminants; no new summary fields or syntax.
- **Tests:** new compiler unit test
  `models_nested_enum_payload_branch_conditions_in_summaries`; new prove
  fixture `nested_enum_payload_branch_conditions` (10 proved, 5 failed, 1
  unknown) covering struct-field, literal-list-element, and tuple-element
  payload returns/effects plus the symbolic-index unknown boundary. Updated
  D239 fixture `enum_payload_branch_conditions` and unit test
  `models_enum_payload_branch_conditions_in_summaries` where the nested tuple
  case now proves. Derived counts: 245 compiler unit tests, 183 UI cases, 59
  run cases, 73 oracle cases, 41 trace cases, 224 prove cases, 32 wasm C
  exports.
- **Canonical docs:** `docs/design.md` records nested enum-payload mapping for
  D233/D234/D240; `docs/forward-design.md` updates Epic 9 current state, S4
  staging, and recorded gaps; `docs/plan.md` adds the D240 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D241 — Proof-lite nested enum literal-list symbolic reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation following D240. Literal-backed
  nested-list symbolic-index reads now support nested enum elements whose
  selection result was previously an opaque enum symbol with conditional
  discriminant/payload facts. Matching `xs[i][j]` on literal-backed nested
  enum lists now proves known-result ranges, constrained exact results, and
  genuine wrong postconditions, while ragged/conflicting shapes and
  nested-list enum writes stay `unknown`. No CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** `literal_selectable` permits opaque enum
  symbols with empty fields when produced by prior conditional selection;
  `literal_shape` represents them with an empty variant map that merges with
  known variant shapes. `conditional_symbol_equal` gains an opaque-enum pair
  case that relates discriminants under the selection condition and transfers
  each cached source variant payload entry to a result payload entry, adding
  `condition AND item_disc == variant => payload equal`. If the source enum has
  no cached payload entries, selection returns `None` and stays conservative.
  Known-variant enum selection and payload cache keys are unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` updates
  `literal_selectable`, `literal_shape`, and `conditional_symbol_equal`.
- **Tests:** new compiler unit test `models_nested_enum_symbolic_index_reads`;
  new prove fixture `nested_enum_symbolic_index` (2 proved, 2 failed) covering
  constrained exact selection, allowed-result ranges, and wrong-constant/
  wrong-claim failures. Updated stronger expectations in prove fixture
  `literal_nested_list_index` (`nested_enum` now proved; 10 proved, 1 failed,
  1 unknown) and unit test `models_symbolic_index_reads_on_nested_literal_lists`.
  Derived counts: 246 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 225 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records nested enum literal-list
  selection for D226-D232/D241 and keeps nested enum writes out of fragment;
  `docs/forward-design.md` updates Epic 9 current state, S2 staging, and
  recorded gaps; `docs/plan.md` adds the D241 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite pitfalls,
  next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D242 — Proof-lite ragged nested literal-list symbolic reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D241. Literal-backed
  nested-list symbolic-index reads now support ragged nested lists such as
  `[[1], [2, 3]]` or `[[Wrap.Has(1)], [Wrap.Empty, Wrap.Has(3)]]`, covering
  `len(xs[i])`, constant/symbolic inner indices, ragged enum matches, deeper
  ragged nests, and ragged writes at a valid constant inner index while
  conflicting shapes, shape-changing ragged writes, ragged out-of-bounds
  writes, and ragged enum payload-list selections stay `unknown`. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** selection prevalidation allows nested list
  alternatives of different lengths through a ragged shape merge that
  recursively merges common positions and extends with longer slots while
  keeping struct arities and repeated variant arities strict. Result symbols
  are built by a union constructor that models lists up to the widest
  alternative at every position: uniform lengths keep a constant modeled
  length, ragged lengths use a fresh length variable related to each
  alternative's length under its selection condition, shared known literal
  string content stays exact, structs recurse field-by-field, and enums stay
  opaque for D241 conditional discriminant/payload transfer. List conditional
  equality requires the union model to cover every item slot, relates the full
  length under the selection condition, and constrains the common slot prefix;
  extra union slots are unobservable through the non-trapping index bounds.
  Strict store shape merging is unchanged so shape-changing writes stay out of
  fragment.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `merge_literal_shape_ragged` and `Fresh::fresh_literal_union`, routes
  `literal_symbolic_element` through them, and extends the list branch of
  `conditional_symbol_equal`.
- **Tests:** new compiler unit test
  `models_ragged_nested_literal_symbolic_reads`; new prove fixture
  `ragged_nested_literal_index` (7 proved, 2 failed, 1 unknown) covering ragged
  length bounds, constant/symbolic inner reads, ragged second-slot selection,
  ragged enum matches, nested ragged depth, ragged constant-index writes, wrong
  postconditions, and a conservative out-of-bounds write. Updated stronger
  expectations in prove fixture `literal_nested_list_index` (`nested_ragged`
  now proved; 11 proved, 1 failed, 0 unknown) and unit test
  `models_symbolic_index_reads_on_nested_literal_lists`.
  Derived counts: 247 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 226 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records ragged nested literal-list
  selection for D226-D232/D242 and keeps conflicting shapes and ragged
  shape-changing writes out of fragment; `docs/forward-design.md` updates
  Epic 9 current state, S2 staging, and recorded gaps; `docs/plan.md` adds the
  D242 milestone row and range; `docs/handover.md` updates current state,
  suite version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D243 — Proof-lite payload-free opaque enum conditional discriminants — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2/S4 continuation following D242. Conditional
  equality between opaque enum symbols (introduced by D241 literal selection
  and shared with D233/D234 summary case instantiation) no longer fails when
  the source enum has no cached payload entries; it relates discriminants
  under the selection/case condition and skips payload transfer. This enables
  nested literal-list symbolic selection over payload-free variants (for
  example all-payload-free enums or slots whose alternatives are all `Empty`)
  and strengthens branching summary effect instantiation over aggregate fields
  containing opaque payload-free enum fields. Later payload access for
  un-cached variants remains arbitrary/unknown, so no payload facts are
  invented. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** when cached source payload entries exist, D241
  still transfers each entry conditionally to the result payload cache. When
  the source has no cached payload entries, only `condition => result_disc ==
  source_disc` is recorded; matching the result later on a payload variant
  allocates an arbitrary fresh payload as before, which is conservative. The
  discriminant relation is sound for every opaque source regardless of how its
  variant was constrained.
- **Implementation:** `crates/compiler/src/prove.rs` changes the empty
  payload-key path in `conditional_symbol_equal` from `None` to `Some(())`.
- **Tests:** new compiler unit test
  `models_payload_free_nested_enum_symbolic_index_reads`; new prove fixture
  `payload_free_nested_enum_symbolic_index` (4 proved, 2 failed) covering
  payload-free nested enum matches, exact selection, Empty-only slots, and
  wrong postconditions. Updated stronger expectations in prove fixture
  `call_summary_mut_ref_enum_unknown` (`after_branching_unknown` now failed
  because the modeled branch effect returns an arbitrary negative `Some`
  payload) and its unit test
  (`after_branching_unknown` now `Failed` under the linear solver).
  Derived counts: 248 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 227 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records payload-free opaque enum
  conditional discriminants for D226-D232/D242/D243; `docs/forward-design.md`
  updates Epic 9 current state, S2 staging, and recorded gaps;
  `docs/plan.md` adds the D243 milestone row and range; `docs/handover.md`
  updates current state, suite version, proof-lite pitfalls, next-slice
  wording, and counts block; `AGENTS.md` records the invariant/status;
  `README.md` updates the decision range; `crates/devtool/tests/devtool.rs`
  updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D244 — Proof-lite unknown-sign nonzero divisor quotient bounds — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D243. Variable-divisor
  quotient `/` now models sound magnitude bounds when the proof context proves
  the divisor is nonzero but does not prove its sign: with `x >= 0`, `-x <= q
  <= x`; with `x <= 0`, `x <= q <= -x`; with unknown dividend sign, the
  corresponding bounds are conditional on `x >= 0` / `x <= 0`. No divisor sign,
  quotient sign, or exact `q * d + r == x` product identity is inferred, and
  divisors without context-proven nonzero evidence remain out of fragment. No
  CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** for integer `d != 0`, `|d| >= 1`, and truncating
  toward zero gives `|trunc(x / d)| <= |x|`, so the magnitude bounds hold for
  every nonzero divisor regardless of its sign. Unknown-sign divisors still
  keep the D202 remainder behavior unchanged; sharing quotient/remainder
  symbols and the exact product identity stay gated on a proven divisor sign.
- **Implementation:** `crates/compiler/src/prove.rs` extends the unknown-sign
  branch of `eval_variable_divmod` to return a bounded quotient symbol when
  `divisor_nonzero` is context-proven, leaving the remainder branch unchanged.
- **Tests:** new compiler unit test
  `models_unknown_sign_divisor_quotient_bounds`; new prove fixture
  `unknown_sign_divisor_quotient` (4 proved, 2 failed) covering nonnegative,
  nonpositive, small-range, and unknown-dividend-sign conditional bounds plus
  genuine wrong-sign/wrong-upper failures. Updated stronger expectations in
  prove fixture `nonzero_divisor_remainder` (`div_nonzero_unknown_sign` now
  failed because an unknown-sign divisor can make a nonnegative-dividend
  quotient negative) and unit test `models_nonzero_divisor_remainder_bounds`.
  Derived counts: 249 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 228 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records quotient magnitude bounds for
  unknown-sign nonzero divisors (D244); `docs/forward-design.md` updates Epic 9
  current state, S2/S4 staging, and recorded gaps; `docs/plan.md` adds the D244
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D245 — Proof-lite DNF cube normalization and subsumption for repeated nested writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D244. DNF cube expansion
  normalizes cube constraints (sorted and deduplicated linear rows) and keeps
  only minimal cubes in disjunctions: a cube whose constraints are a subset of
  another cube's covers every model of the stronger cube, so the stronger cube
  is redundant and dropped. This collapses duplicate and stronger encodings of
  the same conditional case (for example `i <= 0` versus `i == 0` under
  `0 <= i`) produced by repeated conditional facts from chained nested
  symbolic-index writes, keeping the deterministic cube cap a measure of
  distinct minimal disjuncts. The raw pair pre-check allows up to `8 * cap`
  pairs so pruning can shrink the result back under the cap; exceeding either
  bound still reports `DnfBudget` deterministically. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** reordering or deduplicating identical linear
  constraints does not change a cube's model set, and dropping a cube whose
  constraints are a superset of another cube's constraints preserves the
  disjunction's model set (the weaker cube covers all its models). Stronger
  subsumed cubes are removed only; conflicting overwrites and
  possible-alias cases still produce genuine failed counterexamples, and
  shape-changing or unsupported nested writes stay out of fragment.
- **Implementation:** `crates/compiler/src/prove.rs` adds `Cube::normalize`,
  `cube_subsumes`, and `insert_cube`, and routes `product_cubes` and the
  `Nnf::Or` branch through subsumption pruning with the `8 * cap` raw-pair
  work bound.
- **Tests:** new compiler unit test
  `dnf_cube_subsumption_prunes_redundant_disjuncts`; extended prove fixture
  `literal_nested_symbolic_writes` (10 proved, 3 failed, 1 unknown) and unit
  test `models_nested_symbolic_index_writes_into_literal_lists` with
  `nested_write_two` now proved plus repeated three-write, depth-3, and
  context-disjoint inner-write proving cases and genuine
  conflicting-overwrite/possible-alias counterexamples. Derived counts: 250
  compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace
  cases, 228 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records DNF cube normalization and
  subsumption for repeated nested symbolic-index writes (D245);
  `docs/forward-design.md` updates Epic 9 current state, S2 staging, and
  recorded gaps; `docs/plan.md` adds the D245 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D246 — Proof-lite unknown-sign nonzero divisor shared identity and conditional remainder bounds — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D245. When the proof
  context proves a variable divisor is nonzero but does not prove its sign,
  `/` and `%` now share quotient/remainder symbols via `fresh.divmod_pairs`
  and assert the exact truncating identity `q * d + r == x` through the D222
  canonical nonlinear product monomial. Quotient magnitude bounds keep the
  D244 rules. Remainder bounds now cover unknown-sign dividends through
  conditional dividend-sign bounds (`x >= 0 => 0 <= r <= x`, `x <= 0 => x <= r
  <= 0`) and `|r| <= |d| - 1` bounds conditional on `d > 0` / `d < 0`, so the
  identity proves for all dividend signs with only `d != 0` required. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** truncating integer division satisfies
  `q * d + r == x`, `|q| <= |x|`, remainder sign matching the dividend, and
  `|r| <= |d| - 1` for every nonzero divisor regardless of sign. The product
  symbol remains tainted when its sign is not context-proven, so any
  counterexample depending on it is reported `unknown` rather than `failed`;
  this conservatively converts the prior D244/D202 unknown-sign nonzero
  divisor failure verdicts (`q_mag_wrong_sign`, `q_mag_wrong_upper`,
  `div_nonzero_unknown_sign`, `mod_nonzero_wrong`) to `unknown` while all
  proved bounds remain proved. Divisors without context-proven nonzero
  evidence stay out of fragment.
- **Implementation:** `crates/compiler/src/prove.rs` restructures the
  unknown-sign branch of `eval_variable_divmod` to share quotient/remainder
  symbols, emit conditional dividend/divisor-sign remainder bounds, and add
  the tainted-product identity.
- **Tests:** new compiler unit test
  `models_unknown_sign_divisor_identity_and_remainder`; new prove fixture
  `unknown_divisor_identity` (7 proved, 0 failed, 3 unknown) covering the
  identity for all dividend signs, bound variables, commuted forms,
  conditional remainder sign/magnitude branches, and conservative unknown
  wrong claims. Updated fixtures `unknown_sign_divisor_quotient` (4 proved, 0
  failed, 2 unknown) and `nonzero_divisor_remainder` (3 proved, 0 failed, 3
  unknown) and unit tests `models_unknown_sign_divisor_quotient_bounds` and
  `models_nonzero_divisor_remainder_bounds`. Derived counts: 251 compiler unit
  tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace cases, 229
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records shared identity and conditional
  remainder bounds for unknown-sign nonzero divisors (D246);
  `docs/forward-design.md` updates Epic 9 current state, S2/S4 staging, and
  recorded gaps; `docs/plan.md` adds the D246 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates count expectations.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D247 — Proof-lite deferred plain-local refresh for nested place-chain index steps — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D246. `place_chain` now
  records every plain-local index step in a place path and refreshes each from
  the post-evaluation environment after all index expressions have run,
  replacing the old D176 conservative out-of-fragment rejection when a later
  index expression mutates an earlier deferred plain-local index. A refreshed
  negative constant index stays out of fragment. Non-local index steps (calls
  and other expressions) are not deferred. The refresh applies to writes,
  compound place operations, swap/parallel targets, and mutating-index reads
  that share `place_chain`. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** lowering evaluates a base place's index
  expressions left to right, then the index expression, then the final place
  address, so a plain copy-local index operand reads its post-mutation value.
  Refreshing every deferred step models that order; if a refreshed local is
  not a modeled `Int` or is a negative constant, the read/write stays out of
  fragment. A runtime probe (`xs[i][idx_mut(i, 0)] = 5`, reading
  `xs[1][0]`) confirmed the write targets the refreshed outer index.
- **Implementation:** `crates/compiler/src/prove.rs` changes
  `place_chain_inner` to record an optional deferred local per place step and
  refreshes all recorded plain-local index steps in `place_chain` from `env`
  after evaluation; the `ExprKind::Index` comment is updated accordingly.
- **Tests:** extended prove fixture `deferred_operand_reads` with
  `nested_target_literal`, `nested_target_wrong`, `nested_target_depth3`, and
  `nested_compound`, with `nested_target` now proved (10 proved, 3 failed, 0
  unknown); updated fixture `nested_index_side_effects` where
  `nested_deferred_bad` now proves (3 proved, 1 failed, 0 unknown); updated
  unit tests `models_deferred_operand_reads` and
  `models_nested_index_side_effects`. Derived counts are unchanged: 251
  compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace
  cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records deferred nested index-step
  refresh (D247); `docs/forward-design.md` updates Epic 9 current state, S2
  staging, and recorded gaps; `docs/plan.md` adds the D247 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range; counts in
  `crates/devtool/tests/devtool.rs` stay unchanged.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D248 — Proof-lite shape-changing nested literal-list symbolic writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D247. Symbolic-index
  writes into literal-backed nested lists now accept shape-changing
  replacements (for example replacing a nested list with a longer or shorter
  list, replacing an outer element with a different-length list, or replacing
  a struct element whose list field changes length) when old and updated slot
  shapes are ragged-compatible. Equal-shape slots keep the D231 fresh-literal
  representation; differing shapes build each slot with `fresh_literal_union`
  under the same conditional old/new equalities. No CLI, report-format,
  language, runtime, or codegen change.
- **Semantics and soundness:** the ragged union shape (D242) represents both
  alternatives with a shared widest shape: the write condition constrains the
  slot to the updated value while its negation constrains it to the old value,
  including conditional lengths and element leaves. Because the conditions
  partition the symbolic index and ragged compatibility is checked before
  committing facts, each slot is exact for the selected branch and shorter
  branches only constrain their common prefix through the conditional length
  equality. Incompatible kinds, non-selectable updated values, and trapping
  out-of-bounds write targets still stay out of fragment.
- **Implementation:** `crates/compiler/src/prove.rs` changes
  `symbolic_literal_list_store` to validate differing shapes with
  `merge_literal_shape_ragged`, build changed slots through
  `fresh_literal_union(&[old, updated])`, and removes the unused strict
  `merge_literal_shape` helper.
- **Tests:** extended prove fixture `literal_nested_symbolic_writes` where
  `nested_write_shape_change` now proves and added
  `nested_write_shape_change_wrong` (failed), `nested_write_shape_shorter`,
  `nested_write_shape_outer`, and `nested_write_shape_struct` (proved):
  14 proved, 4 failed, 0 unknown, exit 1. Updated unit test
  `models_nested_symbolic_index_writes_into_literal_lists`. Derived counts are
  unchanged: 251 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle
  cases, 41 trace cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records shape-changing nested
  literal-list symbolic writes (D248); `docs/forward-design.md` updates Epic 9
  current state, S2 staging, and recorded gaps; `docs/plan.md` adds the D248
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; counts in `crates/devtool/tests/devtool.rs` stay unchanged.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D249 — Proof-lite partial tuple destructuring with unmodeled fields — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D248. Tuple
  destructuring statements (`(a, b) = expr`, including the lowering of tuple
  `match` arm bindings) now bind every modeled target even when another
  target field is unmodeled (for example a `Vector` element), leaving only
  the unmodeled target out of the modeled environment instead of poisoning
  unrelated facts in the statement. No CLI, report-format, language, runtime,
  or codegen change.
- **Semantics and soundness:** a tuple literal or parameter that contains an
  unmodeled element already evaluates to a `StructVal` with `None` in that
  field, and non-mutating failed item evaluation can only produce that `None`
  shape. Binding the modeled fields and leaving unmodeled bindings absent is
  therefore sound: expressions depending on an unmodeled binding still fail
  out of fragment and report `unknown`, while clauses independent of it can
  prove. If the whole value expression itself fails, the existing unknown
  state and target removal behavior is unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` changes the
  `Stmt::Destructure` evaluation to insert each modeled target into the
  environment and remove each unmodeled target, preserving the statement
  state instead of marking it unknown.
- **Tests:** updated prove fixture `tuple_destructure_unknown`
  (`tally` now proves; added `mixed_fact` proved and `use_unmodeled` unknown:
  2 proved, 0 failed, 1 unknown) and `tuple_match_unknown` (`unmodeled` now
  proves; added `unmodeled_wrong` failed: 1 proved, 1 failed, 0 unknown, exit
  1); updated unit test
  `models_tuple_literals_fields_destructuring_and_match_refinement`. Derived
  counts are unchanged: 251 compiler unit tests, 183 UI cases, 59 run cases,
  73 oracle cases, 41 trace cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records partial tuple destructuring
  with unmodeled fields (D249); `docs/forward-design.md` updates Epic 9
  current state, S2 staging, and recorded gaps; `docs/plan.md` adds the D249
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; counts in `crates/devtool/tests/devtool.rs` stay unchanged.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D250 — Proof-lite place-target operator compound summaries and literal symbolic place reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D249. Proof-lite now
  models `Stmt::OperatorCompoundPlace` (field/list-element overloaded
  compound targets) through the existing operator-method summaries for all
  four shapes (`ForwardInPlace`, `ForwardBinary`, `ReverseInPlace`,
  `ReverseBinary`): RHS evaluation runs before target index evaluation,
  mut-ref receiver updates and binary results write back into the one-time
  target place, and reverse calls keep `[value, target]` argument order.
  While wiring target reads, literal-backed symbolic-index place reads now
  use the existing exact conditional literal selection (`literal_symbolic_element`)
  instead of rejecting literal lists. No CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** place-target calls reuse D137 lowering order
  (RHS value first, then target place chain, refreshing a deferred plain-local
  RHS against target-index mutations) and D046/D047/D136/D137 dispatch
  summaries. Mut-ref receiver updates come from the summary's post-call
  parameter value and are written back through the target place path;
  binary fallbacks store the summarized call result; reverse shapes only
  update other mut-ref locals when their operand is a plain local. Missing
  summaries, non-place reads, out-of-fragment path writes, and unmodeled
  targets conservatively remove the target root and report `unknown`.
  Literal symbolic place reads use the same exact conditional selection and
  non-trapping bounds as expression reads (D226/D230), keeping dependent
  selections exact without adding new facts outside the path.
- **Implementation:** `crates/compiler/src/prove.rs` implements the
  `Stmt::OperatorCompoundPlace` proof arm using `prepare_summary_call_with_args`
  and `write_place_path`/`read_place_path`, and extends `read_place_path`'s
  `PlaceStep::SymbolicIndex` branch to select literal-backed lists via
  `literal_symbolic_element`.
- **Tests:** extended prove fixture `place_compound_unknown` with
  `add`/`fallback`/`list_elem_range`/`rev_place`/`rev_binary` proved and
  `add_wrong`/`list_elem_wrong`/`rev_binary_wrong` failed (5 proved, 3
  failed, 0 unknown, exit 1); added compiler unit test
  `models_place_target_operator_compound_summaries`. Derived counts: 252
  compiler unit tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace
  cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records place-target operator compound
  summaries and literal symbolic place reads (D250);
  `docs/forward-design.md` updates Epic 9 current state, S2 staging, and
  recorded gaps; `docs/plan.md` adds the D250 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D251 — Proof-lite partial parallel assignment — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D250. Proof-lite now
  treats a side-effect-free RHS expression in `Stmt::ParallelAssign` that
  leaves the linear fragment as unmodeling only its own target, instead of
  invalidating the whole statement and havocking all target roots. Modeled
  sibling targets keep their values and unrelated facts remain provable. A
  failed RHS expression that may mutate caller locals through `mut ref` calls
  still invalidates the statement and removes every target root
  conservatively. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** parallel-assignment RHS evaluation still runs
  left-to-right against the pre-statement environment with per-value bounds
  applied only for modeled values; target place chains are still computed for
  every target after RHS evaluation. During left-to-right stores, an
  unmodeled RHS removes only its target root and continues; place-chain
  evaluation or place write failures still remove all belonging roots and
  report `unknown`. This matches D249's partial-destructuring treatment of
  unmodeled bindings while preserving the D177/D180 rule that a failed
  mutating expression must not leave stale caller facts.
- **Implementation:** `crates/compiler/src/prove.rs` updates the
  `Stmt::ParallelAssign` arm to collect per-RHS `Option<Sym>` results with
  isolated value bounds, gate failed RHS expressions on
  `expr_may_mutate_locals`, and remove only the unmodeled target root while
  continuing to store modeled targets.
- **Tests:** extended prove fixture `parallel_local_unknown` with
  `parallel_local_unknown` and `first_rhs_unmodeled` proved,
  `wrong_parallel` failed, and `unmodeled_target`/`mutating_failed` unknown
  (2 proved, 1 failed, 2 unknown, exit 1); added compiler unit test
  `models_partial_parallel_assignment`. Derived counts: 253 compiler unit
  tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace cases, 229
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records partial parallel-assignment
  proof modeling (D251); `docs/forward-design.md` updates Epic 9 current
  state, S2 staging, and recorded gaps; `docs/plan.md` adds the D251
  milestone row and range; `docs/handover.md` updates current state, suite
  version, proof-lite pitfalls, next-slice wording, and counts block;
  `AGENTS.md` records the invariant/status; `README.md` updates the decision
  range; `crates/devtool/tests/devtool.rs` updates the compiler unit-test
  count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D252 — Proof-lite vector length constants — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D251. Proof-lite now
  models `len(v)`/`v.len()` on `Vector[T, N]` as the compile-time constant
  lane count `N` when the argument has the resolver's `VectorLen` callee.
  The argument is still evaluated for side effects; if that evaluation leaves
  the fragment and the argument may mutate caller locals through `mut ref`
  calls, the length stays `unknown`. Other vector operations (lanes,
  reductions, reverse, masks) remain outside the fragment. No CLI,
  report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `len(Vector[T, N])` is always `N` at runtime
  (D118), independent of the vector's lanes, so without side effects the
  modeled length is exact. Evaluating the argument and rejecting failed
  mutating arguments preserves the D177/D180 rule that skipped or failed
  side-effecting calls must not leave stale caller facts; side-effect-free
  arguments that leave the fragment may still yield `N`. Per-value bounds
  are applied only when argument evaluation succeeds.
- **Implementation:** `crates/compiler/src/prove.rs` handles
  `Callee::VectorLen` in `eval_expr`, reading the lane count from the
  argument's `Ty::Vector(_, lanes)`, evaluating the argument into isolated
  bounds, and returning `Int(lanes)` unless a failed argument may mutate
  locals.
- **Tests:** extended prove fixture `vector_len_reduce_unknown` with
  `vec_len` and `vec_len_call` proved while `vec_len_mutating_call` and
  `vec_min` stay unknown (2 proved, 0 failed, 2 unknown, exit 0); updated
  `tuple_destructure_unknown` to read an unmodeled vector lane instead of its
  now-modeled length; added compiler unit test `models_vector_length_constants`.
  Derived counts: 254 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records vector length constant proof
  modeling (D252); `docs/forward-design.md` updates Epic 9 current state, S2
  staging, and recorded gaps; `docs/plan.md` adds the D252 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D253 — Proof-lite vector literals and constant lane reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D252. Proof-lite now keeps
  modeled elements of fixed-lane vector literals (`Sym::Vector`) and selects a
  constant in-bounds lane through resolver `Callee::VectorLane`, covering both
  `v[i]` and `v.lane(i)`. Vector length now also works on literal-backed
  vector assignments. Dynamic or out-of-bounds lane indices, parameter-backed
  vectors, vector reductions/reverse/masks, and failed subexpressions that may
  mutate locals remain `unknown`. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** vector literals evaluate elements left to
  right with the same failed-mutating-element gate and deferred plain-local
  refresh as list/struct literals (D176/D179), preserving element order and
  exact lane values. Lane reads evaluate the receiver then the index,
  refresh a deferred plain-local receiver when the index may mutate locals
  (matching lowering order), and only return modeled elements for constant
  non-negative in-bounds lanes. Non-modeled elements, negative/out-of-bounds
  constants, and symbolic lane indices return out-of-fragment without
  fabricating equalities.
- **Implementation:** `crates/compiler/src/prove.rs` adds `Sym::Vector`/
  `VectorVal`, evaluates vector-typed `ExprKind::ListLit` items into
  `Sym::Vector`, handles `Callee::VectorLane` in `eval_expr`, and extends all
  exhaustive `Sym` traversals (variable/origin collection, fresh/template
  materialization, literal selection rejection, list offsets, and symbolic
  substitution) recursively through vector items.
- **Tests:** extended prove fixture `vector_index_unknown` with
  `literal_lane` and `lane_method` proved, `literal_lane_wrong` failed, and
  `first`/`literal_lane_out_of_bounds` unknown (2 proved, 1 failed, 2 unknown,
  exit 1); added compiler unit test `models_vector_literals_and_lane_reads`.
  Derived counts: 255 compiler unit tests, 183 UI cases, 59 run cases, 73
  oracle cases, 41 trace cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records vector literal/lane proof
  modeling (D253); `docs/forward-design.md` updates Epic 9 current state, S2
  staging, and recorded gaps; `docs/plan.md` adds the D253 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D254 — Proof-lite literal vector operations — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D253. Proof-lite now models
  immutable vector literal operations: `reverse()`, `with_lane(i, x)`,
  `reduce_add()` (including linear symbolic integer sums), constant
  `reduce_min()`/`reduce_max()`, constant lane-wise `min`/`max`, constant
  `any()`/`all()` masks, and constant `select(mask, a, b)`. Symbolic min/max,
  out-of-bounds or dynamic lanes, and parameter-backed vectors remain
  `unknown`. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** every modeled vector operation evaluates its
  arguments left to right via `eval_vector_operands`, applying bounds only for
  modeled arguments and rejecting failed arguments that may mutate locals
  conservatively; side-effect-free failed arguments simply leave the
  operation out of fragment. Integer reductions combine modeled `Lin`
  expressions exactly, min/max/any/all/select require constant lane facts to
  avoid fabricating ordering or boolean choices, and lane counts must match.
- **Implementation:** `crates/compiler/src/prove.rs` adds
  `eval_vector_operands`, `vector_int_constants`, and
  `eval_vector_operation`, and dispatches `Callee::VectorReverse`,
  `VectorWithLane`, `VectorReduceAdd`, `VectorReduceMin`, `VectorReduceMax`,
  `VectorMin`, `VectorMax`, `VectorAny`, `VectorAll`, and `VectorSelect` from
  `eval_expr`.
- **Tests:** extended prove fixture `vector_unknown` with literal operation
  cases (9 proved, 1 failed, 4 unknown, exit 1); added compiler unit test
  `models_vector_literal_operations`. Derived counts: 256 compiler unit tests,
  183 UI cases, 59 run cases, 73 oracle cases, 41 trace cases, 229 prove
  cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records literal vector operation proof
  modeling (D254); `docs/forward-design.md` updates Epic 9 current state, S2
  staging, and recorded gaps; `docs/plan.md` adds the D254 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D255 — Proof-lite lane-wise vector operators — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D254. Proof-lite now models
  lane-wise vector unary and binary operators on modeled literal vectors:
  `+ - * / %`, unary `-`, `and`/`or`, unary `not`, and lane-wise
  `== != < <= > >=` producing boolean vectors, with `any()`/`all()` combining
  lane boolean formulas (`bf_or`/`bf_and`) rather than only constant flags.
  Parameter-backed vectors, mismatched/unknown lanes, and unsupported
  operations stay `unknown`. No CLI, report-format, language, runtime, or
  codegen change.
- **Semantics and soundness:** scalar short-circuit handling is restricted to
  `Bool` result type so vector `and`/`or` evaluate both operands
  non-short-circuit and recurse per lane through `eval_binary`. Unary vector
  operators require all modeled lanes of the right element kind; binary
  vector operators require equal lane counts and all modeled lanes and
  delegate each lane to existing scalar rules (linear arithmetic, checked
  divmod, string/tuple/boolean equality, integer ordering). `any()`/`all()`
  fold lane `BF` values with the existing boolean simplifiers, so literal and
  symbolic comparisons (e.g. under `requires x == y`) reduce exactly without
  introducing new facts.
- **Implementation:** `crates/compiler/src/prove.rs` restricts the scalar
  `ExprKind::Binary` short-circuit branch to `expr.ty == Ty::Bool`, adds
  vector arms to `Unary`, adds recursive vector-lane dispatch at the top of
  `eval_binary`, and updates `VectorAny`/`VectorAll` in
  `eval_vector_operation` to combine symbolic lane boolean formulas.
- **Tests:** extended prove fixture `vector_unknown` with literal vector
  arithmetic/comparison/mask cases (17 proved, 2 failed, 4 unknown, exit 1);
  added compiler unit test `models_vector_lane_wise_operators`. Derived
  counts: 257 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle
  cases, 41 trace cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records lane-wise vector operator proof
  modeling (D255); `docs/forward-design.md` updates Epic 9 current state, S2
  staging, and recorded gaps; `docs/plan.md` adds the D255 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D256 — Proof-lite symbolic vector lane reads — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D255. Symbolic lane
  indices (`v[i]` / `v.lane(i)`) on modeled literal vectors now use the
  existing exact conditional literal-selection machinery (`literal_symbolic_element`)
  with non-trapping bounds `0 <= i < N`, yielding exact conditional lane
  equalities and `failed` counterexamples when the selected lane contradicts
  the contract. Parameter-backed vectors, constant out-of-bounds lanes, and
  unselectable lane shapes remain `unknown`. No CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** the vector lane branch selects constant
  in-bounds lanes directly as before; non-constant indices call the shared
  literal-selection helper parameterized by lane length `N`. Selection
  prevalidates every lane shape/selectability before adding any facts,
  assumes the same non-trapping path bounds as literal list indexing
  (`0 <= i` and `i + 1 <= N`), and attaches conditional lane equalities
  without adding facts outside the path.
- **Implementation:** `crates/compiler/src/prove.rs` factors
  `literal_symbolic_element` into `literal_symbolic_element_with_len` with a
  shared `symbolic_index_bounds` helper, and routes non-constant
  `Callee::VectorLane` indices through it with length `Lin::constant(lanes)`.
- **Tests:** extended prove fixture `vector_index_unknown` with `lane_sym` and
  `lane_sym_method` proved and `lane_sym_wrong` failed (4 proved, 2 failed, 2
  unknown, exit 1); added compiler unit test
  `models_symbolic_vector_lane_reads`. Derived counts: 258 compiler unit
  tests, 183 UI cases, 59 run cases, 73 oracle cases, 41 trace cases, 229
  prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records symbolic vector lane selection
  (D256); `docs/forward-design.md` updates Epic 9 current state, S2 staging,
  and recorded gaps; `docs/plan.md` adds the D256 milestone row and range;
  `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D257 — Proof-lite constant vector lane writes — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D256. Place assignments to
  constant in-bounds lanes of modeled literal vectors (`v[0] = 9`, including
  vector fields of modeled structs) now update the stored vector lanes, so
  subsequent constant or symbolic lane reads prove from the updated value.
  Symbolic lane write targets, constant out-of-bounds lanes, and
  parameter-backed vectors stay `unknown`. No CLI, report-format, language,
  runtime, or codegen change.
- **Semantics and soundness:** `PlaceStep` gains lane variants; place chains
  over vector-typed bases push a constant `Lane` step (or `SymbolicLane` for
  non-constant indices) and deferred plain-local index refresh preserves the
  lane step kind. `write_place_path` replaces the modeled lane slot exactly
  when the index is in bounds (or descends through an existing modeled lane
  element for nested place chains), and `read_place_path` reads the updated
  lane for later place reads. Unmodeled roots, out-of-range lanes, and
  symbolic lane writes fail the write conservatively and remove the root.
- **Implementation:** `crates/compiler/src/prove.rs` extends `PlaceStep`,
  `place_chain_inner`, `place_chain` deferred refresh, `read_place_path`, and
  `write_place_path` for vector lane steps.
- **Tests:** extended prove fixture `vector_lane_assign_unknown` with
  `lane_set_lit`, `lane_set_other`, and `lane_set_then_sym` proved,
  `lane_set_wrong` failed, and `lane`/`lane_set_out_of_bounds` unknown (3
  proved, 1 failed, 2 unknown, exit 1); added compiler unit test
  `models_vector_lane_place_writes`. Derived counts: 259 compiler unit tests,
  183 UI cases, 59 run cases, 73 oracle cases, 41 trace cases, 229 prove
  cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records constant vector lane place
  writes (D257); `docs/forward-design.md` updates Epic 9 current state, S2
  staging, and recorded gaps; `docs/plan.md` adds the D257 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).

## D258 — Proof-lite branching aggregate return summaries — 2026-12-27 — accepted

- **Slice scope:** Epic 9 S2 continuation following D257. Branching pure
  return-case summaries (`if`/`return` paths with distinct values, D233) now
  materialize a caller result shape from a compatible literal union of the
  instantiated case values before adding conditional equalities, so literal
  list returns and ragged branch lengths transfer `path_i => result == value_i`
  facts into caller list lengths and elements. Scalar/struct branching
  behavior is unchanged; incompatible shapes fall back to the fresh-shape
  arbitrary result. No CLI, report-format, language, runtime, or codegen change.
- **Semantics and soundness:** `instantiate_return_cases` instantiates every
  case value and condition first, then uses `fresh_literal_union` over the
  case values (falling back to `fresh_for_shape` when unioning is
  unsupported) so list slots exist for `conditional_symbol_equal` to attach
  conditional length and element equalities. The exhaustive case disjunction
  (D236) still guarantees one branch condition holds; values remain
  parameter-derived and taint checks are unchanged.
- **Implementation:** `crates/compiler/src/prove.rs` restructures
  `instantiate_return_cases` to collect instantiated case values, build the
  union result shape, and then add conditional equalities and bounds.
- **Tests:** extended prove fixture `branch_return_summaries` with branching
  list/ragged cases (9 proved, 2 failed, 1 unknown, exit 1); updated fixtures
  `clone_unknown` (now 1 proved, 0 failed, 1 unknown, exit 0) and
  `call_summary_mut_ref_list_replace_unknown` (now 1 proved, 1 failed, 0
  unknown, exit 1) to reflect the modeled fresh-list replacement; added
  compiler unit test `models_branching_aggregate_return_summaries`. Derived
  counts: 260 compiler unit tests, 183 UI cases, 59 run cases, 73 oracle
  cases, 41 trace cases, 229 prove cases, 32 wasm C exports.
- **Canonical docs:** `docs/design.md` records branching aggregate return
  summaries (D258); `docs/forward-design.md` updates Epic 9 current state, S2
  staging, and recorded gaps; `docs/plan.md` adds the D258 milestone row and
  range; `docs/handover.md` updates current state, suite version, proof-lite
  pitfalls, next-slice wording, and counts block; `AGENTS.md` records the
  invariant/status; `README.md` updates the decision range;
  `crates/devtool/tests/devtool.rs` updates the compiler unit-test count.
- **Verification (measured 2026-12-27):** `cargo fmt --all -- --check`,
  `git diff --check`, `octo-dev audit`, `octo-dev counts --check`,
  `octo-dev refresh --check`, `cargo test --workspace`, and
  `./scripts/ci.sh clang-19 clang-20 clang-23` pass (`matrix: ok`).
