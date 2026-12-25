# Handover

Date: 2026-12-25
Repo: `/mnt/kingston/projects/tools/snake`
State: **M0, M1, M2, and M3 complete and green, plus the post-M3 Rust interop
slice (D016–D020).** The compiler handles the core typed language, structs,
enums, `match`, prelude `Option`/`Result`, `List[T]`, owned `Str`,
moves/`.clone()`, `ref`/`mut ref` parameter borrowing, deterministic drops,
source-located bounds/arithmetic traps, contracts (`requires`/`ensures`), loop
`invariant`s, `assert`, `test` blocks, relative imports with an embedded snake
prelude, runtime contract checks, in-tree proof-lite verdicts (`snake prove`),
and calling Rust `cdylib` bridges through `extern "C":` + `--link`. It compiles
natively via textual LLVM IR and also runs on a MIR trace/oracle interpreter.
See `docs/decisions.md` for the decision audit trail (D001–D020).

## Where we left off

M3 was implemented on top of the M2 language. The canonical pipeline is now:

```text
source(s) + imports/prelude (+ extern "C" declarations)
  -> lexer (source-tagged spans) -> AST (merged) -> resolve/types -> typed HIR
  -> borrow check -> owner lowering (contracts/asserts become Check stmts)
  -> structured MIR -> LLVM IR text -> clang-19
                    \-> trace interpreter            (--link libraries optional)
typed HIR -> proof-lite (`prove`) -> proved/unknown/failed report
```

### Rust interop slice (D016–D020)

- **Surface/ABI (`extern "C":`):** top-level block of bodyless
  `def name(params) -> Type` declarations; ABI must be `"C"`; extern names are
  linker symbols verbatim. `E0009` rejects non-C ABIs, `ref`/`mut ref`
  parameters, and non-ABI types; `main` and `snake_`-prefixed extern names are
  rejected. `Int` <-> `i64`, `Bool` <-> C `bool` (`zeroext i1`), `Str`
  parameter <-> borrowed `%T.CStr { ptr, i64 }` view (no move), `Str` return
  <-> owned buffer allocated with `snake_alloc` and dropped with
  `snake_free`, `None` <-> `void`. Lists/structs/enums/`Option`/`Result` are
  not mapped yet.
- **Pipeline:** resolver collects extern signatures and `Callee::Extern`;
  borrow checking treats arguments as non-moving reads; lowering passes
  scalars/borrowed strings and marks returned strings owned; LLVM emits
  `%T.CStr` and C-ABI declarations only when externs exist, with matching
  `zeroext i1` for `Bool`; interpreter evaluates arguments then raises
  `TrapKind::ExternalCall` (`external function ... cannot be called by the
  interpreter; use native execution`) so `trace`/`test` never fake results.
  Proof-lite leaves extern calls out of fragment (`unknown`).
- **Driver/CLI:** `--link <library>` (repeatable) on `build`/`run`; link order
  is snake object, user libraries in order, runtime archive. Paths are
  validated/canonicalized. `.so` links add `-Wl,--export-dynamic` and an rpath
  for the library's directory; measured working recipe is a Rust `cdylib` with
  `panic = "abort"`. Normal Rust `std` `staticlib` is unsupported (duplicate
  `rust_begin_unwind`/`rust_eh_personality`, unresolved pthread/dlsym).
  `--link` is not accepted by `emit`/`check`/`trace`/`test`/`prove`, and no
  Cargo invocation is automatic.
- **Examples/tests:** standalone Cargo example `examples/rust_bridge/` (not a
  workspace member) + `examples/rust_interop.snake`; `tests/interop/input.snake`
  + expected output; `crates/cli/tests/interop.rs` (native `run` and `build`
  linked against the Rust cdylib, interpreter boundary, missing-library/usage
  errors); UI diagnostics `extern_abi`, `extern_types`, and exact IR snapshot
  `ir_extern`; prove golden `extern_unknown`; parser/resolver unit tests.
  Existing IR snapshots are unchanged
  because `%T.CStr` and extern declarations appear only when externs are used.

### M3 additions

- **Front end** (`diag.rs`, `lexer.rs`, `ast.rs`, `parser.rs`):
  - `Span` carries a source-table id; `lex_with_source` tags tokens and
    lexer/parser errors; `Diagnostic::render_with_sources` renders imported
    paths. New code `E0008` (import).
  - Keywords `requires`, `ensures`, `invariant`, `assert`, `test`, `import`;
    `Clause`/`TestDecl`/`ImportDecl` AST nodes.
  - Function bodies accept leading `requires`/`ensures` clauses before
    statements (late clauses are `E0001`); loops accept leading `invariant`
    clauses (`E0001` if late/outside loops); `assert expr`; top-level
    `test "name":` blocks; `import "relative/path.snake"` and
    `import prelude`.
- **Import loader** (`lib.rs`):
  - `PRELUDE_SOURCE` embedded snake prelude (`min`, `max`, `abs`, source name
    `<prelude>`); flat-namespace merge in deterministic order (root then
    depth-first imports), dedup by normalized path, cycle detection.
  - `CompileError { sources, diagnostics }` + `CompileError::render()`;
    `compile_to_hir`/`compile_to_mir` now return `CompileError` on failure.
  - Relative imports resolve against the importing file's path, so the CLI
    behaves relative to its working directory; library callers should use
    matching cwd/relative paths (the oracle test sets cwd to the repo root).
- **Resolver/types** (`resolve.rs`):
  - `resolve(program, sources)`; source table in HIR/MIR; clauses type-check as
    `Bool`; `requires` sees params only, `ensures` sees params plus hidden
    `result` when return type is `Int`/`Bool`; `E0004` for `result` elsewhere;
    clause text normalized from AST.
  - Loop invariants resolved in loop-variable scope; `assert` resolved with
    text; tests resolved into hidden `__snake_test_N` functions with duplicate
    test name checking (`E0003`); test-only files get a synthetic empty `main`.
- **Borrow checker** (`borrow.rs`): checks loop invariants as non-moving reads
  in loop iteration states and `assert` conditions as non-moving reads.
- **Lowering/MIR** (`mir.rs`, `lower.rs`, `trap.rs`):
  - MIR `Check { kind, cond, span, function, clause }` with
    `CheckKind::{Requires, Ensures, Invariant, Assert}` and `Stmt::Check`.
  - Requires checks at entry, ensures checks at every return and implicit
    `None` fall-through before drops (hidden `result` assigned from the return
    value), invariants at each iteration start of `while`/`for` loops, assert
    in place. Shared failure descriptions in `trap.rs`; hidden `result` is
    excluded from trace output.
- **LLVM/interpreter** (`llvm_ir.rs`, `interp.rs`):
  - LLVM emits `check_ok`/`check_fail` branches to `snake_abort` with interned
    clause messages; trap messages use the span's source-table path.
  - Interpreter handles `Check` with identical trap text; added
    `interp::run_function(program, function_id)` for the test runner.
- **Proof-lite** (`prove.rs`):
  - In-tree deterministic analyzer on typed HIR after borrow checking.
    Bounded linear `Int`/`Bool` fragment, path-sensitive `if`/`return`
    symbolic execution, `while` invariants as entry/preservation obligations
    with exit assumptions; out-of-fragment constructs and loops without
    invariants return `unknown`.
  - Solver uses exact rational Fourier–Motzkin elimination + branch-and-bound
    integer search with `i64` bounds, checked `i128` arithmetic, and
    cube/node/depth caps (limits -> `unknown`). `requires` are assumptions;
    only `ensures` are reported as obligations. `Int` is modeled as
    mathematical integers (overflow traps remain separate runtime checks).
- **CLI** (`crates/cli/src/main.rs`):
  - New `snake test <file>` (deterministic declaration-order interpreter test
    runner) and `snake prove <file>` (verdict lines + summary, exit 1 on any
    `failed`); `--help` updated to M3 and advertises both. `trace` trap lines
    resolve paths through the source table.
- **Fixtures/tests**:
  - UI: `import_missing`, `import_cycle`, `import_type_error` (E0008 and
    imported-file E0004), `ir_m3_contracts` (exact IR snapshot).
  - Run: `m3_import` (relative import + prelude), `m3_contracts`.
  - Oracle: `m3_contracts`, `m3_requires_fail`, `m3_ensures_fail`,
    `m3_assert_fail`, `m3_invariant_fail`, `m3_import_contract_fail`.
  - Trace: `m3_contracts` (hidden `result` stays out of trace locals).
  - Prove goldens: `linear_true`, `linear_false`, `loop_unknown`,
    `loop_invariant_proved`, `out_of_fragment_unknown`.
  - Test-runner goldens: `tests/test/passing`, `tests/test/failing`.
  - Harnesses: `crates/cli/tests/prove.rs`, `crates/cli/tests/runner.rs`;
    `m0.rs` help expectations updated. Unit tests added in lexer/parser/
    resolver for M3 syntax/diagnostics.

## Verification (measured on this host, 2026-12-25)

```sh
cargo test --workspace
cargo fmt --all -- --check
cargo run -q -p snake-cli -- check examples/fib.snake
cargo run -q -p snake-cli -- run examples/fib.snake
cargo run -q -p snake-cli -- trace examples/fib.snake
cargo run -q -p snake-cli -- emit examples/hello.snake --emit=ll
cargo run -q -p snake-cli -- prove tests/prove/linear_true/input.snake
cargo run -q -p snake-cli -- test tests/test/passing/input.snake
cargo build --release --manifest-path examples/rust_bridge/Cargo.toml
cargo run -q -p snake-cli -- run examples/rust_interop.snake \
  --link examples/rust_bridge/target/release/libsnake_bridge.so
```

Measured: `cargo test --workspace` passes 38 compiler unit tests, 3
`interop.rs` tests, 7 CLI `m0.rs` tests, 1 oracle suite test (16 cases), 1
trace suite test (4 cases), 1 prove suite test (6 cases), and 1 test-runner
suite test (2 cases); `cargo fmt --all -- --check` is clean. Fixtures: 17 UI
cases, 4 run cases, 1 native interop golden. The standalone Cargo bridge
example builds as a `cdylib` and links/runs via `--link`; the test harness
compiles the same Rust source directly with `rustc`. No performance timings
are recorded yet.

## Pitfalls and notes to carry forward

- **IR snapshots are exact and path-sensitive** (embedded source path in trap
  and check strings). Update them deliberately via `snake emit ... --emit=ll`
  after inspecting diffs; add new snapshots as fixtures under `tests/ui/`.
  Contract checks add `check_ok`/`check_fail` blocks and `.trap.N` strings
  before arithmetic traps in emission order.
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
  `ForRange` and `ForList`.
- **Hidden locals:** lowering inserts hidden `_tN` locals and contract
  `result` locals; interpreter trace must exclude them or goldens change.
- **Contract `result`:** available in `ensures` only for `Int`/`Bool` returns;
  it is assigned from the return temp before `ensures` checks and before
  drops. Out-of-fragment clauses still execute runtime checks.
- **Proof-lite honesty:** do not widen the fragment without tests for
  `proved`/`failed`/`unknown`; solver limits must stay `unknown`. `requires`
  clauses are assumptions (no call-site proof in M3). `proved` assumes
  mathematical-integer evaluation on non-trapping paths; `failed` reports a
  solver counterexample model. `for` loops and `match` are currently
  out-of-fragment even with invariants.
- **Imports:** flat namespace (no module qualifiers); deterministic merge
  order; repeated normalized paths load once; missing/absolute/empty/cycle
  paths are `E0008`. Runtime/diagnostic paths use the source table, so
  imported-file errors point at the imported path.
- **Test runner:** tests are hidden synthetic functions appended after user
  functions; the runner uses the interpreter (same MIR checks/traps), discards
  test stdout, prints declaration-order lines and a summary, and returns 1 on
  failure. Test-only files get a synthetic empty `main`.
- **Leak detection** runs only in the `@main` wrapper after the user main
  returns normally; traps (including contract failures) abort before it. The
  interpreter does not model the leak counter.
- **Defaults to preserve:** integer literals must fit `i64` (`INT64_MIN` via
  arithmetic); `/`/`%` truncate toward zero; comparisons do not chain; loops
  are not treated as definitely returning; trace is `snake trace`; no
  `unsafe` in snake programs beyond the narrow `extern "C"` declaration bridge
  in §3.5 of the design.
- **Rust interop pitfalls:** use a Rust `cdylib` (not a `std` `staticlib`) so
  the bridge has its own Rust runtime without colliding with snake's runtime;
  linking must keep user libraries before the snake runtime archive and add
  `--export-dynamic`/rpath for `.so`. Extern names must be real unmangled
  linker symbols (`#[unsafe(no_mangle)] pub extern "C"`). A `Str` return must
  be allocated with `snake_alloc`, or snake will later free the wrong memory;
  borrowed `Str` arguments are only valid during the call. The interpreter
  intentionally cannot execute externs (argument evaluation happens first,
  then `TrapKind::ExternalCall`), and extern calls keep proof-lite clauses
  `unknown`. Adding an extern makes `%T.CStr`/declarations appear in IR; do
  not add them unconditionally or existing snapshots will churn.
- **Measured vs target:** counts above are measured; no timing budgets are
  set or measured. Do not state unmeasured claims.

## Next task: M4 — Packaging and polish

Read `docs/design.md`, `docs/plan.md`, `docs/decisions.md`, and this handover,
then implement M4 per `docs/plan.md` §M4 (package manifest/module caching,
`fmt`, explicit check-stripping switch, optional WASM through textual IR,
CI/LLVM matrix, performance baseline). Measure before setting budgets; keep
checks non-silent and honest proof reporting intact. Rust interop is already
at M3.5 (D016–D020); do not silently widen its ABI or automate Cargo without a
new recorded decision and tests.

## Deferred items

- Struct method syntax and closures.
- User-defined generics and monomorphization.
- Separate CFG MIR (deferred past M3; structured MIR + `Check` suffices).
- Package manifest/module caching, formatter, strip-checks switch, WASM,
  CI matrix, performance baseline (M4).
- Rust interop follow-ups: reverse Rust->snake exports, Cargo/manifest
  discovery, a first-party ABI helper crate, `List`/struct/enum ABI mappings,
  fallible result/status conventions, callbacks, and threads (D020).

## Host and environment

- OS: Ubuntu 20.04.6 (glibc 2.31), kernel 5.15, x86-64, AVX2 only,
  i9-9900K, 31 GiB RAM.
- Rust: 1.96.0 (`/home/mmacedoeu/.cargo/bin/{rustc,cargo}`).
- Clang: `/usr/bin/clang-19` (19.1.7); LLVM 19 tools in
  `/usr/lib/llvm-19/bin`. Default `/usr/bin/clang` is 10.0 — do not use it.
- `wasm-ld` is only at `/usr/lib/llvm-19/bin/wasm-ld`, not in `/usr/bin`.
- No Bazel; no passwordless sudo. Tools in the host user's `~/.cargo/bin`.
