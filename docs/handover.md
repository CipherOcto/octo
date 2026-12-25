# Handover

Date: 2026-12-24
Repo: `/mnt/kingston/projects/tools/snake`
State: **M0, M1, and M2 complete and green.** The compiler handles the core
typed language plus structs, enums, `match`, prelude `Option`/`Result`,
`List[T]`, owned `Str`, moves/`.clone()`, `ref`/`mut ref` parameter borrowing,
deterministic drops, and source-located bounds traps. It compiles natively via
textual LLVM IR and also runs on a MIR trace/oracle interpreter. See
`docs/decisions.md` for the decision audit trail (D001–D013).

## Where we left off

M2 was implemented in this session on top of the M1 language. The canonical
pipeline is now:

```text
source -> lexer -> AST -> resolve/types -> typed HIR -> borrow check
       -> owner lowering -> structured MIR -> LLVM IR text -> clang-19
                                           \-> trace interpreter
```

Contracts and CFG MIR remain M3 work.

### M2 additions

- **Front end** (`lexer.rs`, `ast.rs`, `parser.rs`):
  - `struct Name:` fields `field: Type`; `enum Name:` variants `Name` or
    `Name(Types)`; declarations in any order with `def`.
  - `TypeAnn` supports `ref T`, `mut ref T`, `List[T]`, `Option[T]`,
    `Result[T, E]`; local annotated assignment `name: Type = expr`.
  - `match expr:` with `case Pattern:` arms and patterns `Some(x)`, `None`,
    `Ok(v)`, `Err(e)`, `Enum.Variant(...)`, `Enum.Unit`, `_`;
    `for x in expr:` list loops; postfix `.field`, `.clone()`, `[index]`;
    list literals `[...]`.
- **Typed HIR and resolver** (`hir.rs`, `resolve.rs`):
  - `Program { source_name, structs, enums, functions, main }`; `Ty` adds
    `List`, `Option`, `Result`, `Struct`, `Enum`; locals record `hidden` and
    `LocalKind::{Local, ParamValue, ParamRef { mutable }}`.
  - type-def namespace/duplicate checks, reserved prelude names, recursive
    generic validation, infinite-size value-cycle rejection, two-pass function
    signatures, local annotation inference/deferred construction, list/struct/
    enum constructors, `.clone()` place restriction, field/index read typing,
    `len`, match typing/exhaustiveness (`E0007`) and bindings, `ref`/`mut ref`
    parameter-only validation, `always_returns` over blocks/exhaustive match.
  - `diag.rs` adds `E0006` ownership and `E0007` match.
- **Borrow checker and lowering** (`borrow.rs`, `lower.rs`, `mir.rs`):
  - flow-sensitive moved/immutable-borrow/mutable-borrow state; use-after-move,
    move-out-of-field/index, borrow conflicts, move/assign while borrowed,
    immutable-ref assignment, call-scoped borrow release, `for x in xs`
    immutable loop borrow, branch merge and loop fixed point (`E0006`).
  - owner lowering produces structured MIR with explicit hidden temporaries,
    moves, owned/copy inits, clone, call args (value/owned/ref), list/struct/
    enum construction, and explicit `Drop` statements on scope exit, `return`,
    `break`, `continue`, and match arm exit.
- **LLVM IR emitter** (`llvm_ir.rs`) rewritten for MIR:
  - `%T.Str = { ptr, i64, i1 }`, `%T.L_<key> = { ptr, i64 }`, struct
    `%T.S_<name>`, enum `%T.E_<name>` with per-variant payload structs;
    per-affine-type `@snake_drop_<key>`/`@snake_clone_<key>` helpers.
  - explicit drop flags `%d<id>`, loop counters `%fl<loop_id>` for both range
    and list loops, ref parameters as `ptr`, bounds checks with
    `IndexOutOfBounds` trap span at `[`.
  - user functions remain `@snake_fn_<name>`; `@main` calls user main, then
    `@snake_runtime_finish`, and returns 0.
- **Interpreter** (`interp.rs`) rewritten for MIR:
  - values for `Int`/`Bool`/`Str`/`List`/`Struct`/`Enum`/`None`; ref
    parameters alias caller slots; moves/drops/clones/matches/list loops;
    bounds and arithmetic traps share `trap.rs` messages.
  - trace keeps M1 exact format for existing goldens by skipping hidden
    locals; aggregate values render as `Point(1, 2)`, `[1, 2]`, `Some(7)`,
    `None`, `Ok(1)`, `Err("x")`, `Enum.Variant(...)`.
  - interpreter intentionally does not emulate the native leak counter.
- **Runtime** (`crates/runtime/src/lib.rs`):
  - added `snake_alloc(i64)`, `snake_free(ptr)`, `snake_str_clone(ptr, i64)`,
    `snake_runtime_finish()`; `snake_str_concat` now allocates through the
    tracked allocator.
  - live-allocation atomic counter; aborts on negative size, double free, or
    a nonzero live count at `snake_runtime_finish` after normal `main` exit
    (`snake runtime: memory leak detected`). Traps abort before that check.
- **Library/CLI** (`lib.rs`, `crates/cli/src/main.rs`):
  - new `compile_to_mir` entry point (resolve -> borrow -> lower);
    `emit_ll`/`compile_source_to_ll` consume MIR; CLI uses `mir::Program`.
  - `--help` still advertises only implemented commands/options; only
    `--emit=ll` is implemented.
- **Fixtures/tests**:
  - UI diagnostics: `ownership_move` (use after move E0006),
    `ownership_borrow` (mutable borrow conflict E0006),
    `ownership_move_field` (move out of field E0006),
    `match_non_exhaustive` (E0007), plus new `ir_m2` snapshot.
  - Updated exact IR snapshots: `ir_hello`, `ir_arith`.
  - Oracle (interpreter vs native): existing `fib`, `fizzbuzz`,
    `control_flow`, `overflow_add`, `div_zero`, `div_overflow`,
    `neg_overflow`; added `m2_data`, `m2_drops`, `m2_bounds`.
  - Trace: existing `basic`, `trap`; added `move`.
  - Unit tests in lexer/parser/resolve/interp/llvm_ir.

## M2 verification (measured on this host)

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo run -q -p snake-cli -- check examples/fib.snake
cargo run -q -p snake-cli -- run examples/fib.snake
cargo run -q -p snake-cli -- trace examples/fib.snake
cargo run -q -p snake-cli -- emit examples/hello.snake --emit=ll
```

Measured: `cargo test --workspace` passes 30 compiler unit tests, 7 CLI
`m0.rs` tests, 1 oracle suite test (10 cases), and 1 trace suite test (3
cases); `cargo fmt --check` is clean. Heap-backed oracle cases (`m2_data`,
`m2_drops`) exit 0, so the runtime leak counter reports no live allocations.
No performance timings are recorded yet.

## Pitfalls and notes to carry forward

- **IR snapshots are exact and path-sensitive** (embedded source path in trap
  strings). Update them deliberately via `snake emit ... --emit=ll` after
  inspecting diffs; add new snapshots as fixtures under `tests/ui/`.
- **Runtime embedding:** the staticlib is compiled by `crates/compiler/build.rs`
  and embedded with `include_bytes!`; do not turn it into a normal Cargo
  dependency (test builds unwind and use `std`, conflicting with the
  `#![no_std]` panic handler). Keep the `rust_eh_personality` shim.
- **Ref syntax:** parameters are `name: ref T` / `name: mut ref T`; calls pass
  a variable directly (`bump(n)`), not `bump(ref n)`. Ref args must be a local
  variable or another ref parameter.
- **`.clone()` is place-only:** `x.clone()`, `obj.field.clone()`,
  `xs[i].clone()`. Literals/call results need a temporary variable. Moving an
  affine field/index requires `.clone()`; non-owning reads (print/len/
  comparison) lower to unregistered view temps and are not dropped.
- **List iteration by value** requires a `Copy` element type; for affine
  elements iterate `0..len(xs)` and use `xs[i].clone()`.
- **Drop flags and loop counters:** every non-Copy local (including params)
  gets a `%d<id>` flag; loop ids must be allocated as `%fl<loop_id>` for both
  `ForRange` and `ForList` (this was an early IR bug: FizzBuzz emitted an
  undefined `%fl0` until `collect_for_list_ids` collected range loop IDs too).
- **Hidden locals:** lowering inserts hidden `_tN` locals; interpreter trace
  must exclude them or M1 trace goldens change. Match bindings and loop vars
  user-visible logs remain.
- **Leak detection** runs only in the `@main` wrapper after the user main
  returns normally; traps call `snake_abort` and exit before it. The
  interpreter does not model the leak counter, so the oracle compares stdout/
  stderr/exit for normal/trap programs; native leak correctness is enforced
  by heap programs exiting 0.
- **Defaults to preserve:** integer literals must fit `i64` (`INT64_MIN` via
  arithmetic); `/`/`%` truncate toward zero; comparisons do not chain; loops
  are not treated as definitely returning; trace is `snake trace`, not a
  `--trace` flag; no `unsafe`/FFI in snake programs.
- **Measured vs target:** test counts above are measured; no timing budgets are
  set or measured. Do not state unmeasured claims.

## Next task: M3 — Contracts and proof-lite

Read `docs/design.md`, `docs/plan.md`, and `docs/decisions.md` first, then
implement M3 in the order of `docs/plan.md` §M3:

1. `requires` / `ensures` parsed at the top of function bodies before
   statements, with `result` naming the return value; report failures with
   file:line and clause text.
2. `test` blocks or a deterministic test declaration/runner form.
3. Static proof-lite for the bounded linear `Int`/`Bool` fragment:
   path-sensitive VC generation for acyclic code; loops require explicit
   invariants; verdicts visibly `proved`, `unknown`, or `failed`; never
   overclaim and never drop unproved runtime checks silently.
4. Modules/imports and a minimal prelude in the language.
5. Exit criteria: a true linear postcondition is `proved`, a false one
   `failed`, and an out-of-fragment/loop-without-invariant one `unknown`, each
   with a golden test.

## Deferred items

- Struct method syntax and closures (beyond M2).
- User-defined generics and monomorphization (beyond M2).
- Proof-lite solver choice: in-tree linear solver preferred for the bounded
  fragment; optional external SMT only if it stays dependency-light and
  unverified results are honest (M3 open decision).
- Package manifest/module caching, formatter, strip-checks switch, WASM,
  CI matrix, performance baseline (M4).

## Host and environment

- OS: Ubuntu 20.04.6 (glibc 2.31), kernel 5.15, x86-64, AVX2 only,
  i9-9900K, 31 GiB RAM.
- Rust: 1.96.0 (`/home/mmacedoeu/.cargo/bin/{rustc,cargo}`).
- Clang: `/usr/bin/clang-19` (19.1.7); LLVM 19 tools in
  `/usr/lib/llvm-19/bin`. Default `/usr/bin/clang` is 10.0 — do not use it.
- `wasm-ld` is only at `/usr/lib/llvm-19/bin/wasm-ld`, not in `/usr/bin`.
- No Bazel; no passwordless sudo. Tools in the host user's `~/.cargo/bin`.
