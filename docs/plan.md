# Plan

Milestones are ordered by risk and by how quickly they produce an end-to-end
verdict. Each milestone has an exit criterion; do not start the next one until
the current exit criterion passes.

## M0 — Walking skeleton (complete, 2026-12-24)

Goal: one real program travels through every layer and runs.

Checklist:

1. Create the Cargo workspace with:
   - `rust-toolchain.toml` pinning 1.96.0;
   - `crates/cli` (binary `snake`);
   - `crates/compiler` (library);
   - `crates/runtime` (`#![no_std]` staticlib, `panic = "abort"`, C ABI);
   - `.gitignore` for `target/` and `scratch/`.
2. Lexer:
   - identifiers, integer and string literals, `#` comments, newlines;
   - `INDENT`/`DEDENT` for indentation-based blocks;
   - reject mixed tabs/spaces with a span diagnostic.
3. Parser and AST for:
   - `def main():` and parameterless function definitions;
   - calls (`print("hello")`), string literals, and a minimal statement list.
4. Driver:
   - parse → a small check that `main` exists and `print` is known;
   - emit LLVM IR text (declare and call a runtime print function; define
     `main` returning `i32`);
   - resolve Clang via `SNAKE_CLANG` then `clang-19`, failing clearly if
     neither exists;
   - compile and link the `.ll` file with the runtime staticlib;
   - support `--emit=ll` (print IR and stop) and `check` (no codegen).
5. Runtime:
   - expose a C-ABI string print function that writes bytes to stdout;
   - expose an abort/exit path (source-located runtime errors can use the same
     path);
   - verify the staticlib links on this host with Clang 19.
6. CLI (minimal):
   - `snake run <file>`
   - `snake build <file> -o <path>`
   - `snake check <file>`
   - `snake emit <file> --emit=ll`
   - Syntax errors print `E0001`-style code, line/column, and message.
7. Tests:
   - `tests/run/hello` compiles and prints exactly `hello` with exit 0;
   - `tests/ui` has one syntax-error case with expected stderr;
   - at least one IR snapshot test (`tests/ui/.../expected.ll` or a normalized
     snapshot);
   - `cargo test` runs all of the above.
8. An `examples/hello.snake` used by the README/quick-start.

Exit criterion (run from repo root):

```sh
cargo test
cargo run -p snake-cli -- check examples/hello.snake
cargo run -p snake-cli -- run examples/hello.snake        # prints hello
cargo run -p snake-cli -- emit examples/hello.snake --emit=ll
```

All succeed, and `cargo run -p snake-cli -- run ...` produces the expected
output via the compiled native binary, not an interpreter.

## M1 — Core typed language (complete, 2026-12-24)

- Local variables with type inference; immutable literals and mutable
  reassignment.
- `Int` (i64, trapping overflow), `Bool`, `Str`; operators and comparisons;
  string concatenation or interpolation (pick one, document it).
- Typed functions with recursion; `return`; `if`/`elif`/`else`; `while`;
  `for` over integer ranges or lists.
- Overflow traps and their source locations.
- Typed-HIR interpreter with `--trace` (events + locals); it performs the
  same runtime checks as native code.
- Differential tests (`tests/oracle`) compare interpreter and native output
  and failure kind. Examples: `fib`, `fizzbuzz`, integer edge cases.
- Exit: all core constructs compile natively, interpreter agrees on the oracle
  suite, and diagnostics for type errors are span-based.

Implementation notes: chose `for i in start..end` (half-open) and `Str` `+`
concatenation; trace mode is `snake trace <file>` with events + locals on
stderr; decisions and semantics are recorded in `docs/decisions.md` D007–D010.
M1 string concatenation allocates but does not free yet (M2 adds drops).

## M2 — Data and ownership (complete, 2026-12-24)

- `struct`, `enum`, `match`; `Option[T]` and `Result[T, E]`.
- `Str` and `List[T]` as owned heap values with runtime allocation/free.
- Move-by-default for owners, copy for scalars, explicit `.clone()`.
- `ref T` / `mut ref T` on function parameters with a borrow checker v0:
  aliasing, use-after-move, mutable-while-borrowed; no escaping references,
  no lifetime syntax.
- Deterministic drop of owned values at scope exit, including early returns.
- Bounds checks and source-located abort messages.
- Exit: a moved-value error and a borrow conflict each produce precise
  diagnostics with a suggested fix; heap-backed programs run without leaks in
  the test suite (valgrind/ASan where available or runtime counters).

Implementation notes: structs/enums/match, prelude `Option`/`Result`, local
type annotations, list literals/indexing/`len`, `ref`/`mut ref` parameters,
and `.clone()` are implemented (D011). Ownership, flow-sensitive borrow checks,
and deterministic drops on scope exit/early return/break/continue are lowered
through structured MIR consumed by both LLVM and the interpreter (D012–D013).
The runtime allocates/frees string and list buffers and `@snake_runtime_finish`
aborts on live allocations at normal `main` exit. Exit criteria are covered by
`tests/ui/ownership_move`, `tests/ui/ownership_borrow`,
`tests/ui/ownership_move_field`, `tests/ui/match_non_exhaustive`,
`tests/oracle/m2_data`, `tests/oracle/m2_drops`, and
`tests/oracle/m2_bounds`; heap cases exit 0 under the runtime leak counter.
Struct methods and closures were deferred beyond M2 (struct methods were added in M3.9/D037, enum methods in M3.12/D040, associated functions in M3.13/D041, swap statements in M3.14/D042, parallel assignment in M3.15/D043, operator overloading in M3.16/D044,
reverse operator dispatch plus automatic `!=` in M3.17/D045, and in-place
compound operator methods in M3.18/D046, compound-assignment binary
fallback in M3.19/D047, and proof-lite whole-local compound/swap modeling in
M3.20/D048, proof-lite whole-local parallel-assignment modeling in
M3.21/D049, boolean operator overloading in M3.22/D050, and proof-lite
range-`for` invariant modeling in M3.23/D051, and proof-lite `for ... in list`
list-length/invariant modeling in M3.24/D052, reverse boolean operator
methods in M3.25/D053, proof-lite `match` modeling in M3.26/D054, and
proof-lite struct/field-place modeling in M3.27/D055, and proof-lite field
targets for swap/parallel assignment in M3.28/D056, and proof-lite list
element values for constant-index reads in M3.29/D057, and proof-lite
list-element places for constant-index updates in M3.30/D058, and
proof-lite `.clone()` evaluation in M3.31/D059, and proof-lite string
lengths/concatenation in M3.32/D060, and proof-lite parameter-list element
reads in M3.33/D061, and proof-lite string literal contents/equality in
M3.34/D062, and proof-lite parameter-list element writes in M3.35/D063, and proof-lite enum/`Option`/`Result` parameter-list elements in
M3.36/D064, proof-lite struct parameter-list elements in M3.37/D065, and
proof-lite division/modulo by constant `±1` in M3.38/D066, and proof-lite
non-negative length axioms in M3.39/D067, and tagged universal length
non-negativity in M3.40/D068, and proof-lite nested struct-element fields in
M3.41/D069, and proof-lite field-list elements in M3.42/D070, and the proof-lite field-path encoding fix in M3.43/D071, and proof-lite depth-2 nested-list elements in M3.44/D072, and proof-lite nested-list depth paths in M3.45/D073, and the front-end no-panic corpus test in M3.46/D074, and proof-lite unified mixed struct/list path symbols in M3.47/D075, and proof-lite constant-index bounds assumptions in M3.48/D076, and proof-lite constant-divisor `/`/`%` modeling in M3.49/D077, and proof-lite integer inequality tightening in M3.50/D078, and reverse binary operator fallback for compound assignment on built-in local targets in M3.51/D079, and proof-lite string content origins for unknown-content equality in M3.52/D080, and proof-lite flattened string concatenation origins in M3.53/D081, and proof-lite length-aware unknown-content string equality in M3.54/D082, deterministic symmetric opaque string predicates in M3.55/D083, short-circuit reverse boolean operator calls in M3.56/D084, proof-lite literal-content conflict axioms for string origins in M3.57/D085, and proof-lite string-origin equality congruence/transitivity in M3.58/D086, short-circuit reverse boolean calls with ref-Bool operands in M3.59/D087, proof-lite literal prefix/suffix string-origin cancellation in M3.60/D088, proof-lite exact empty-string equality by length in M3.61/D089, and proof-lite non-literal origin-piece cancellation in M3.62/D090, and proof-lite empty-string equality after origin cancellation in M3.63/D091, and proof-lite concatenation congruence and targeted concat transitivity in M3.64/D092, and proof-lite transitivity through tracked concatenation origins in M3.65/D093, proof-lite boolean unit propagation before DNF in M3.66/D094, C-ABI
`List[Str]` ownership transfer in M3.67/D095, and proof-lite DNF
linear-feasibility pruning in M3.68/D096, and recursive C-ABI nested list
ownership transfer in M3.69/D097, and proof-lite string-origin boundary conflict
contradictions in M3.70/D098, proof-lite bounded DPLL fallback on the cube
cap in M3.71/D099, scalar C-ABI `Option[Int]`/`Option[Bool]` mapping in
M3.72/D100, affine C-ABI `Option[Str]` mapping in M3.73/D101, affine
C-ABI `Option[List[T]]` mapping in M3.74/D102, and scalar C-ABI
`Result[ok, err]` mapping in M3.75/D103, affine C-ABI
`Result[Str, Str]` mapping in M3.76/D104, and repository development helpers
`snake-dev` in M4.8/D105; closures remain deferred), as do user generics.

## M3 — Contracts and proof-lite (complete, 2026-12-24)

- `requires` / `ensures` parsed, lowered into runtime checks, and reported
  with file:line and clause text.
- `test` blocks or a test declaration form; deterministic test runner blocks.
- Static proof-lite for the bounded linear `Int`/`Bool` fragment:
  - path-sensitive verification condition generation for acyclic code;
  - loop invariants required for loops;
  - verdicts are visibly `proved`, `unknown`, or `failed`;
  - no overclaiming; unknown contracts still run at runtime.
- Modules/imports and a minimal prelude in the new language.
- Exit: a function with a true linear postcondition is `proved`, a false one
  `failed`, and an out-of-fragment/loop-without-invariant one `unknown`; each
  has a golden test.

Implementation notes: D014 records source-aware spans, contract/invariant/
assert/test syntax, flat-namespace relative imports, the embedded snake
prelude loaded by `import prelude`, and hidden synthetic test functions. D015
records lowering contracts/invariants/asserts to MIR `Check` statements shared
by LLVM and the interpreter, the in-tree deterministic linear proof-lite
fragment/solver with `proved`/`failed`/`unknown` verdicts, `snake prove` and
`snake test`, and deferral of a separate CFG MIR. Exit criteria are covered by
`tests/prove/linear_true`, `tests/prove/linear_false`,
`tests/prove/loop_unknown`, `tests/prove/loop_invariant_proved`, and
`tests/prove/out_of_fragment_unknown`; runtime parity is covered by the
`tests/oracle/m3_*` cases and the `tests/trace/m3_contracts` golden.

## M3.5 — Rust interop slice (complete, 2026-12-25)

Goal: make snake call Rust crates through a stable, auditable C ABI without
muddying the language or claiming a second runtime.

- Top-level `extern "C":` bodyless declarations with `E0009` diagnostics for
  unsupported ABIs, references, and non-ABI types (D016–D017).
- snake-to-C ABI mapping for `Int`, `Bool`, and borrowed/owned `Str`;
  `Bool` uses the measured `zeroext i1` C ABI; `Str` returns are allocated by
  the bridge through `snake_alloc` and owned/dropped by snake.
- `--link <library>` on `build`/`run`; Rust `cdylib` is the supported recipe
  for `std` crates, with `--export-dynamic` and an rpath so runtime symbols
  resolve and built executables are relocatable. No automatic Cargo invocation
  yet; normal Rust `std` staticlibs remain unsupported due to runtime symbol
  collisions (D018).
- Native execution stays authoritative; the interpreter reports extern calls
  as unavailable after evaluating arguments; proof-lite treats them as out of
  fragment; checks are never stripped (D019).
- Standalone `examples/rust_bridge/` Cargo `cdylib` + `examples/rust_interop.snake`
  and native interop harness/fixtures (D020).
- Exit: `cargo test --workspace` passes the interop harness (native `run` and
  `build` linked against the Rust bridge, interpreter boundary, link errors),
  every prior suite still passes, and `cargo fmt --all -- --check` is clean.
  Measured 2026-12-25: 38 compiler unit tests, 3 interop tests, 7 `m0` tests,
  17 UI cases, 4 run cases, 16 oracle cases, 4 trace cases, 6 prove cases,
  and 2 test-runner cases pass; the Cargo example build was verified
  manually with an isolated target dir. No performance timings are recorded.

Explicitly deferred beyond this slice: reverse Rust->snake exports (implemented
by M3.6 below), Cargo/manifest library discovery, a published ABI helper
crate, `List`/struct/enum ABI mappings, fallible error/status conventions,
callbacks, and threads.

## M3.6 — Reverse Rust -> snake interop slice (complete, 2026-12-25)

Goal: let Rust `std` hosts call exported snake functions in one or more snake
libraries without symbol clashes, preserving the narrow stable-C-ABI rule.

- `export "C" def name(...):` top-level syntax with `E0009` validation:
  only `"C"`, no `main`/`snake_`-prefixed export names, no reference params,
  and only `Int`/`Bool`/`Str` ABI types; export-only files get a synthetic
  empty `main` (D021).
- Export wrappers map borrowed `Str` parameters to non-owned snake `Str` and
  return uniformly caller-owned `Str` buffers (cloning non-owned literals)
  that the Rust host frees with `snake_free`; leak checks via
  `snake_runtime_finish` (D021).
- Library mode IR omits `@main`, marks `@snake_fn_*` and drop/clone helpers
  `internal`, and keeps only export wrappers global. `snake build --library`
  emits a snake-only static archive (deterministic `snake.o`, `-fPIC`);
  `snake emit --emit=ll --library` prints the IR (D022–D023).
- Runtime split into shared `runtime_core.rs`, full `lib.rs` (panic handler +
  `rust_eh_personality` shim), and host `host.rs` (same `snake_*` C ABI
  without those symbols); `build.rs` embeds both archives and `snake runtime
  --host -o <path>` writes the host-compatible one so a Rust `std` host links
  snake libraries plus one runtime without duplicate panic symbols (D022).
- Exit: `cargo test --workspace` passes the new two-library Rust-host test
  (default unwind and `panic=abort`), the library IR snapshot, export
  diagnostics, unit tests, and all prior suites; `cargo fmt --all -- --check`
  is clean; examples/rust_library.snake + examples/rust_host.rs run manually.
  Measured 2026-12-25: 41 compiler unit tests, 3 interop tests, 2
  rust_to_snake tests, 7 `m0` tests, 20 UI cases, 4 run cases, 16 oracle
  cases, 4 trace cases, 6 prove cases, 2 test-runner cases. No performance
  timings are recorded.

Follow-up (D025): snake->Rust executables linked against `.so` libraries now
export only the ten runtime C ABI symbols via a generated version script
(hiding snake internals, `rust_eh_personality`, and `core` symbols); tests
cover the exact dynamic export set and two Rust cdylibs in one snake
executable.

Explicitly deferred beyond this slice: automatic Cargo/manifest discovery, a
published ABI helper crate, `List`/struct/enum ABI mappings, fallible
error/status conventions, callbacks, and threads (D020/D024).

## M3.7 — Native Rust ABI slice (complete, 2026-12-25)

Goal: research and prototype native interop without the C ABI mechanism in
both directions, while keeping the pinned-ABI risk explicit and auditable.

- Research (D026): on Rust 1.96.0 x86-64 Linux, plain `#[unsafe(no_mangle)] pub
  fn` functions use unmangled symbols and a native ABI where `i64`, `bool`
  (`zeroext i1`), and borrowed `&str` (`ptr, i64`) are predictable, and
  `unsafe extern "Rust"` declarations link directly without `extern "C"`.
  `#[repr(Rust)]` aggregates use pointer/sret conventions and `String` is
  allocator-bound, so those are excluded from the first slice.
- `export "Rust"` and `extern "Rust":` surface forms with `E0009` validation:
  `Int`/`Bool`, borrowed `Str` parameters, no owned `Str` returns, no
  references/aggregates; Rust keyword export names rejected. IR uses
  `(ptr, i64)` for borrowed `Str` and emits no `%T.CStr` for Rust-only code.
- `snake build <file> --rust-crate <dir>` generates a self-contained native
  Rust crate (`Cargo.toml`, `build.rs`, `src/lib.rs`, snake archive + host
  runtime archive) exposing `export "Rust"` functions as ordinary Rust `pub
  fn` items over `extern "Rust"` declarations (D027).
- Exit: `cargo test --workspace` passes the native Rust ABI tests (snake ->
  native Rust cdylib; generated crate consumed by a Cargo host depending on
  two generated crates; exact IR snapshots; diagnostics), all prior suites
  pass, both examples run manually, and `cargo fmt --all -- --check` is clean.
  Measured 2026-12-25: 45 compiler unit tests, 5 `interop.rs` tests, 2
  `rust_to_snake.rs` tests, 3 `rust_native.rs` tests, 7 `m0` tests, 22 UI
  cases, 4 run cases, 16 oracle cases, 4 trace cases, 6 prove cases, 2
  test-runner cases. No performance timings are recorded.

Explicitly deferred beyond this slice: aggregates/enums/`Option`/`Result` and
owned `Str` returns on the native ABI, exact rustc version refusal beyond the
documented profile, manifest-driven Cargo discovery, callbacks, and threads.
The C ABI remains the stable, version-independent interop boundary.

## M3.8 — C-ABI scalar lists (D036) — complete

Goal: extend the stable C ABI with the simplest heap-backed aggregate using
existing `List` ownership and the runtime `snake_alloc`/`snake_free` pair.

- `extern "C"`/`export "C"` parameters and returns accept `List[Int]` and
  `List[Bool]`; `List[Str]`, nested lists, other aggregates, and the native
  Rust ABI stay rejected (`E0009`). `%T.CList = { ptr, i64 }` is emitted only
  when used.
- Ownership transfer matches snake moves: snake->Rust moves a list argument
  (bridge frees with `snake_free`, returns allocated via `snake_alloc`);
  Rust->snake export takes ownership into a snake list that drops/frees at
  scope exit; exported returns are caller-owned. Empty lists may be
  `{null, 0}`; `snake_free` ignores null.
- `Int` elements are contiguous `i64`; `Bool` elements are one byte (`0`/`1`).
  The wrappers apply to freestanding wasm32 C exports too (flattened
  `(ptr, len)` params, 16-byte sret returns; JS allocates via exported
  `snake_alloc`).
- Exit (measured 2026-12-25): resolver unit tests, updated `extern_types`/
  `export_types` diagnostics, new `extern_list_move` UI case and
  `ir_cabi_list` IR snapshot, snake->Rust interop fixture/example, Rust->snake
  host/library fixtures + IR snapshot, and wasm Node host all pass; full
  workspace tests pass (51 compiler unit tests, 24 UI cases, 5 interop, 2
  `rust_to_snake`, 3 wasm, etc.); `cargo fmt --all -- --check` is clean.
- Deferred: `List[Str]`/nested lists, struct/enum/`Option`/`Result` mapping,
  references and callbacks/threads. (`List[Str]` was later added in
  M3.67/D095 and recursive nested lists in M3.69/D097; aggregates, references,
  and callbacks remain deferred.)

## M3.9 — Struct methods (D037) — complete

Goal: add the smallest useful method surface on top of existing function-call
machinery without introducing a second semantics or dynamic dispatch.

- Top-level `def Type.method(self: Type | ref Type | mut ref Type, ...):`
  on user structs only; first parameter must be `self` of the receiver type;
  methods cannot be exported, duplicates are per struct, and `.clone()` is a
  reserved method name.
- `receiver.method(args)` resolves to an ordinary HIR `Callee::Function` call
  with the receiver as the first argument; value receivers copy/move, while
  `ref`/`mut ref` receivers require a variable and reuse call-scoped borrowing
  and mutability diagnostics. HIR names are `Type.method` (LLVM
  `@snake_fn_Type.method`); contracts, trace, proof-lite, drops, and the
  interpreter work unchanged. A `mut ref` method may reassign `self`.
- Exit (measured 2026-12-25): parser/resolver unit tests, `tests/run/methods`,
  `tests/oracle/methods` (native/interpreter parity including owned fields and
  contracts), UI diagnostics `method_signature`/`method_unknown`/
  `method_ref_receiver`, exact IR snapshot `tests/ui/ir_methods`, formatter
  fixture sweep, and full workspace tests pass; `cargo fmt --all -- --check`
  is clean.
- Deferred: closures, traits, and user generics (field/index assignment was
  added in M3.10/D038, compound assignment in M3.11/D039, enum methods in
  M3.12/D040, associated functions in M3.13/D041, swap statements in
  M3.14/D042, parallel assignment in M3.15/D043, operator overloading in
  M3.16/D044, reverse operator dispatch plus automatic `!=` in M3.17/D045,
  in-place compound operator methods in M3.18/D046, and compound-assignment
  binary fallback in M3.19/D047).

## M3.10 — Field and list-element place assignment (D038) — complete

Goal: let locals and references mutate aggregate fields and list elements
without adding compound assignment or a second execution path.

- `p.x = v`, `p.inner.x = v`, `xs[i] = v`, `b.nums[i] = v`, and
  `self.x = v` in methods; targets must be place chains rooted in a local or
  reference parameter. Non-place targets are `E0001`; immutable-reference
  roots are `E0006`; wrong types are `E0004`.
- RHS is evaluated before target index expressions; old affine field/element
  values drop before the new value is stored; copy places skip drops; affine
  RHS moves and the root drops the stored value at scope exit. List bounds
  traps keep the `[` span. `mut ref` parameters and methods can mutate fields;
  value receivers mutate their local copy.
- HIR `Stmt::AssignPlace` lowers to one MIR `Stmt::AssignPlace { place, ty,
  value }`; LLVM computes place pointers (`GEP` into struct/reference storage,
  bounds check + element `GEP`) and drops old affine values; the interpreter
  mutates shared ref slots and logs place-assignment trace events; proof-lite
  treats it as out of fragment (`tests/prove/place_unknown`).
- Exit (measured 2026-12-25): parser/resolver tests, `tests/run/place_assign`,
  `tests/oracle/place_assign`, `tests/oracle/place_bounds`, UI diagnostics
  `place_assign_immutable`/`place_assign_borrow`/`place_assign_type`/
  `place_assign_target`, exact IR snapshot `tests/ui/ir_place_assign`, trace
  golden `tests/trace/place_assign`, prove golden `place_unknown`, formatter
  sweep, and full workspace tests pass; `cargo fmt --all -- --check` is clean.
- Deferred: compound assignment (added in M3.11/D039), swap statements (added
  in M3.14/D042), parallel assignment (added in M3.15/D043), tuple/pattern
  destructuring, mutation through temporaries/call results, custom
  containers/indexing.

## M3.11 — Compound assignment (D039) — complete

Goal: add `op=` sugar over locals and D038 places without a second evaluation
or ownership path.

- `+=`, `-=`, `*=`, `/=`, `%=` target locals and place chains rooted in a
  local or reference parameter; `Int` supports all five and `Str` supports
  `+=`. Non-place targets are `E0001`; wrong operand types are `E0004` with
  the compound spelling; immutable-ref, borrowed, and moved roots are `E0006`;
  moved targets report use-of-moved-value.
- RHS is evaluated before target index expressions; target indices are
  evaluated once. The old value is read, the binary operation uses the same
  overflow/division/bounds traps (at the operator span), the old affine value
  is dropped after computing the new value, and RHS operands are read
  non-moving like binary operands.
- Lexer adds `PlusEq`/`MinusEq`/`StarEq`/`SlashEq`/`PercentEq`; AST/HIR carry
  `CompoundAssign`; lowering emits MIR `Stmt::CompoundAssign { place, ty, op,
  value, span }`. LLVM computes the place pointer once, loads old, reuses the
  binary arithmetic/string path, drops old when affine, and stores. The
  interpreter reads the place, uses the shared binary evaluator, stores, and
  logs `assign <name> = ...`/`assign <place> = ...`; proof-lite reports
  `unknown` (whole-local built-in compound assignment was modeled later in
  M3.20/D048).
- Exit (measured 2026-12-25): lexer/parser/resolver/formatter unit tests;
  `tests/run/compound_assign` and `tests/oracle/compound_assign` (all five
  operators, `Str +=`, methods, owned/nested fields, list elements,
  RHS-before-index/single index); oracle `compound_bounds`/`compound_div_zero`;
  UI `compound_assign_immutable`/`compound_assign_borrow`/
  `compound_assign_type`/`compound_assign_target`/`compound_assign_moved`,
  exact IR snapshot `tests/ui/ir_compound_assign`, trace golden
  `tests/trace/compound_assign`, prove golden `compound_unknown`, formatter
  sweep, and full workspace tests pass; `cargo fmt --all -- --check` is clean.
- Deferred: tuple/pattern destructuring (swap statements were added in
  M3.14/D042 and parallel assignment in M3.15/D043; operator overloading was
  added in M3.16/D044, reverse dispatch/automatic `!=` in M3.17/D045, and
  in-place compound operator methods in M3.18/D046, and compound-assignment
  binary fallback in M3.19/D047),
  custom indexing, and compound assignment through temporaries/call results.

## M3.12 — Enum methods (D040) — complete

Goal: extend D037 methods to user enums without new lowering, codegen, or
interpreter paths.

- Top-level `def Enum.method(self: Enum | ref Enum | mut ref Enum, ...):`
  declarations; first param must be named `self` with the owner enum type,
  methods cannot be exported, `.clone()` is reserved, duplicates per enum are
  rejected, and owner lookup accepts declared structs or enums. Calls are
  `value.method(args)` and desugar to ordinary function calls with the
  receiver first (HIR `Enum.method`, LLVM `@snake_fn_Enum.method`); value
  receivers copy/move, `ref`/`mut ref` receivers require a variable and reuse
  call-scoped borrowing, and a `mut ref` receiver may reassign `self`.
- Semantics reuse existing match/move rules: matching a `ref` affine enum
  directly is rejected by the move check (use `match self.clone():`); copy
  enums match through `ref`. Diagnostics: unknown owner type; ownership
  diagnostics name the owner kind (`enum Shape has no method ...`);
  struct messages are unchanged. Contracts, trace, proof-lite, drops, and the
  interpreter are shared with functions.
- Exit (measured 2026-12-25): resolver test for enum receivers and invalid
  declarations/calls; `tests/run/enum_methods` and
  `tests/oracle/enum_methods`; UI `enum_method_signature`,
  `enum_method_unknown`, `enum_method_ref_receiver`, exact IR snapshot
  `tests/ui/ir_enum_methods`, trace golden `tests/trace/enum_methods`, prove
  golden `tests/prove/enum_method_proved`, formatter fixture sweep, and full
  workspace tests pass; `cargo fmt --all -- --check` is clean.
- Deferred: traits, dynamic dispatch, matching an affine enum through a
  reference without cloning, and static/associated functions (added in
  M3.13/D041).

## M3.13 — Associated functions (D041) — complete

Goal: allow dotted type-owned functions without a receiver while keeping the
method rule and shared function pipeline.

- `def Type.name(params...):` on a user struct or enum with no leading `self`
  parameter declares an associated function called as `Type.name(args)`.
  Declarations with a leading `self` remain instance methods and validate the
  owner type; `self` in later parameter positions is rejected. Associated
  functions cannot be exported, `.clone()` is reserved, and the `(Type, name)`
  namespace is shared with methods (duplicates rejected) and enum variants
  (conflicts rejected while `Enum.Variant(args)` stays variant construction).
- Calls resolve before the type-as-value diagnostic and desugar to ordinary
  calls with no receiver (HIR `Type.name`, LLVM `@snake_fn_Type.name`),
  reusing value/ref/mut-ref argument checking, contracts, trace, proof-lite,
  drops, and the interpreter. Diagnostics distinguish a method called on a
  type (requires a receiver), a missing struct member, and a missing enum
  variant/associated function.
- Exit (measured 2026-12-25): resolver test for associated functions and
  invalid declarations/calls; `tests/run/associated_functions` and
  `tests/oracle/associated_functions`; UI `associated_requires_receiver`,
  `associated_missing`, `associated_variant_conflict`,
  `associated_arg_count`, exact IR snapshot
  `tests/ui/ir_associated_functions`; trace golden
  `tests/trace/associated_functions`; prove golden
  `tests/prove/associated_proved`; formatter fixture sweep, and full workspace
  tests pass; `cargo fmt --all -- --check` is clean.
- Deferred: traits, closures, dynamic dispatch, user generics, and function
  values (calls require parentheses; export through top-level wrappers;
  operator overloading was added in M3.16/D044 and reverse dispatch plus
  automatic `!=` in M3.17/D045).

## M3.14 — Swap statements (D042) — complete

Goal: add the deferred swap slice as a bounded statement form without
general destructuring or parallel assignment.

- A statement `place1, place2 = place2, place1` swaps two places (locals or
  field/list-element chains rooted in a local or reference parameter); the
  parser accepts only the exact reversed-place form (`E0001` otherwise), and
  both target types must match (`E0004`). Immutable-ref, borrowed, and moved
  roots remain `E0006`.
- Each target place is evaluated once (left then right), values exchange
  without drops and without changing move/drop state, and swapping the same
  place is a no-op. AST/HIR carry `Stmt::Swap`; lowering emits one MIR
  `Stmt::Swap { left, right, ty }`. LLVM loads both places then stores them
  swapped; the interpreter exchanges shared slots and logs
  `swap <left> <-> <right> | locals: ...`; proof-lite reports `unknown` and
  havocs both roots for place chains (whole-local swap was modeled later in
  M3.20/D048); the formatter fixture sweep covers the syntax.
- Exit (measured 2026-12-25): parser and resolver swap tests;
  `tests/run/swap` and `tests/oracle/swap`; UI `swap_target`, `swap_type`,
  `swap_immutable`, `swap_moved`, `swap_borrow` (`swap_form` was replaced by
  `parallel_assign_count` in D043), exact IR
  snapshot `tests/ui/ir_swap`; trace golden `tests/trace/swap`; prove golden
  `tests/prove/swap_unknown`; formatter fixture sweep and full workspace tests
  pass; `cargo fmt --all -- --check` is clean.
- Deferred: tuple/pattern destructuring, assignment that declares locals,
  swap expressions, and custom indexing.

## M3.15 — Multi-target parallel assignment (D043) — complete

Goal: extend D042's swap surface to general parallel assignment without new
MIR opcodes or ownership paths.

- `p1, p2, ... = e1, e2, ...` assigns existing locals and place chains with
  one RHS expression per target; the exact reversed two-place form still
  parses as D042 `Swap`. Count mismatches and non-place targets are `E0001`,
  target type mismatches `E0004`, and immutable-ref/borrowed/moved chain roots
  `E0006`.
- All RHS expressions evaluate left-to-right into hidden temporaries, then
  target indices evaluate left-to-right, then stores run left-to-right
  through ordinary `Assign`/`AssignPlace` semantics: old affine targets drop
  before storing, affine RHS values move, whole-local targets become live
  again, and each index is evaluated once. Proof-lite reports `unknown` and
  havocs all target roots (whole-local modeled parallel assignment was added
  later in M3.21/D049); trace logs each target assignment in order.
- Exit (measured 2026-12-25): parser/resolver parallel-assignment tests;
  `tests/run/parallel_assign` and `tests/oracle/parallel_assign` (3-way
  rotation, affine string rotation, field/index targets, RHS-before-index
  ordering, interpreter/native parity); UI `parallel_assign_count`,
  `parallel_assign_type`, `parallel_assign_immutable`,
  `parallel_assign_moved`, `parallel_assign_borrow`, updated `swap_target`,
  exact IR snapshot `tests/ui/ir_parallel_assign`; trace golden
  `tests/trace/parallel_assign`; prove golden `tests/prove/parallel_unknown`;
  formatter fixture sweep and full workspace tests pass; `cargo fmt --all --
  --check` is clean.
- Deferred: tuple/pattern destructuring, assignment declaring new locals, swap
  expressions, and custom indexing.

## M3.16 — Operator overloading via `op_*` methods (D044) — complete

Goal: allow user structs/enums to overload arithmetic, comparison, and unary
operators without adding a new IR node or codegen path.

- User structs/enums may define ordinary instance methods `op_add`, `op_sub`,
  `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`, `op_le`, `op_gt`,
  `op_ge`, `op_neg`, and `op_not` for `+ - * / % == != < <= > >=`, unary `-`,
  and unary `not`. Dispatch applies only when the left/unary operand is a user
  struct/enum and the method exists; built-in Int/Bool/Str rules take
  precedence, and `and`/`or`, compound assignment, indexing, and built-ins
  are not overloadable.
- Binary methods must take exactly 2 parameters (self + operand); unary
  methods exactly 1 (self). Comparison methods must return `Bool`; arithmetic,
  `op_neg`, and `op_not` must return a non-`None` type. Receiver/operand modes
  reuse method rules (value copies/moves; `ref`/`mut ref` require variables
  and call-scoped borrows). Missing methods report `operator `+` is not
  defined for `Point`` with a `def Point.op_add(self: ..., other: ...):`
  hint; arity/return mistakes are `E0004`; operand errors reuse shared method
  diagnostics.
- Overloaded operators desugar in the resolver to ordinary HIR
  `Callee::Function` calls with receiver first (`@snake_fn_Type.op_name`);
  no MIR/LLVM/interpreter/proof-lite changes are needed. Trace shows the
  call; proof-lite reports `unknown`; `op_*` methods remain directly callable.
- Exit (measured 2026-12-25): resolver test for operator desugaring and
  missing/arity/return/operand-ref/unary mistakes; `tests/run/operator_overloading`
  and `tests/oracle/operator_overloading` (all binary operators, unary `-` and
  `not`, mixed operand types, enum, affine value-receiver struct,
  interpreter/native parity); UI `operator_overload_missing`,
  `operator_overload_arity`, `operator_overload_return`,
  `operator_overload_operand_ref`, `operator_overload_not_return`, exact IR
  snapshot `tests/ui/ir_operator_overloading`; trace golden
  `tests/trace/operator_overloading`; prove golden
  `tests/prove/operator_unknown`; formatter fixture sweep and full workspace
  tests pass; `cargo fmt --all -- --check` is clean.
- Deferred at M3.16 (rhs/cross-type dispatch and automatic `!=` were completed
  in M3.17/D045, compound-assignment overloading in M3.18/D046,
  compound-assignment binary fallback in M3.19/D047, and overloadable
  `and`/`or` in M3.22/D050): overloading built-in types and
  traits/dynamic dispatch.

## M3.17 — Reverse operator dispatch and automatic `!=` (D045) — complete

Goal: extend D044 operator overloading to mixed operands whose right side is
the user type, and remove the need to write `op_ne` when `op_eq` exists,
without adding a codegen path.

- User structs/enums may define reverse instance methods `op_radd`, `op_rsub`,
  `op_rmul`, `op_rdiv`, `op_rmod`, `op_req`, `op_rne`, `op_rlt`, `op_rle`,
  `op_rgt`, and `op_rge`; there are no reverse unary methods. Dispatch order:
  built-in Int/Bool/Str rules first, then a forward `op_*` on the left user
  type, then a reverse `op_r*` on the right user type, then the existing
  missing-operator diagnostic. `and`/`or`, compound assignment (completed in
  M3.18/D046), indexing, and built-in types were not overloadable.
- A missing `!=` uses `not (op_eq call)` automatically (forward `op_eq` or
  reverse `op_req`); an explicit `op_ne`/`op_rne` wins. Forward `op_eq`
  fallback runs before reverse dispatch.
- Reverse calls preserve source evaluation order: the left operand is
  evaluated first and the right receiver second, including side effects.
  HIR adds `ExprKind::ReverseCall { callee, receiver, operand }`; the borrow
  checker checks operand then receiver in source order (releasing borrows in
  reverse), while lowered MIR call arguments are `[receiver, operand]`.
  LLVM, the interpreter, trace, and proof-lite reuse the ordinary call path;
  proof-lite reports `unknown`.
- Reverse methods use the same validation and `E0004` diagnostics as forward
  methods (arity 2, comparison returns `Bool`, arithmetic non-`None`; errors
  name `Type.op_r*`), and receiver/operand modes reuse ordinary method rules.
- Exit (measured 2026-12-25): resolver test
  `resolves_reverse_operators_and_automatic_ne`; `tests/run/operator_reverse`,
  `tests/oracle/operator_reverse`, and `tests/trace/operator_reverse` (reverse
  `4 * vec`, automatic `!=`, forward precedence, explicit `op_ne` preference,
  source-order evaluation); UI `operator_reverse_arity`,
  `operator_reverse_return`, `operator_reverse_receiver_ref`,
  `operator_auto_ne_return`, exact IR snapshot
  `tests/ui/ir_operator_reverse`; prove golden `tests/prove/reverse_unknown`;
  formatter fixture sweep and full workspace tests pass; `cargo fmt --all --
  --check` is clean.
- Deferred: compound-assignment overloading (completed in M3.18/D046),
  compound-assignment binary fallback (completed in M3.19/D047), overloadable
  `and`/`or`, overloading built-in types, reverse unary operators, and
  traits/dynamic dispatch.

## M3.18 — In-place compound-assignment operator methods (D046) — complete

Goal: let user structs/enums overload `+=`, `-=`, `*=`, `/=`, and `%=`
without adding a codegen path or changing built-in compound semantics.

- When the target of `target op= value` has a user struct/enum type `T`,
  dispatch to the in-place instance method `T.op_iadd`/`op_isub`/`op_imul`/
  `op_idiv`/`op_imod` on the target type. Built-in `Int`/`Str` compound rules
  keep D039 place chains; there are no reverse in-place methods, and a
  missing method is `E0004` with a `def T.op_iadd(self: mut ref T, other:
  ...):` or `target = target + value` hint (binary-method fallback was added
  in M3.19/D047).
- In-place methods must take exactly 2 parameters (`self: mut ref T` plus one
  operand) and return `None`. Operand modes reuse ordinary method argument
  rules. Because `mut ref self` requires a variable, user-type compound
  targets must be locals or reference parameters; field/list-element targets
  are rejected (`compound assignment ... requires a variable target`).
  Aliasing the target in the operand (`p += p`) or using a moved target is
  `E0006`.
- The resolver desugars the statement to an ordinary HIR
  `Stmt::Expr(Call { callee: Function(id), args: [target, operand] })`; the
  RHS is evaluated before the call and the method mutates the target in
  place. No new HIR/MIR variant, codegen, interpreter, or proof-lite path is
  added; trace shows the call and proof-lite reports `unknown`.
- Exit (measured 2026-12-25): resolver test
  `resolves_compound_operator_overloading_and_rejects_invalid_methods`;
  `tests/run/operator_compound`, `tests/oracle/operator_compound`, and
  `tests/trace/operator_compound` (all five operators, affine `Str` target,
  enum `self` reassignment, direct `op_iadd` call, RHS-before-call); UI
  `compound_overload_missing`, `compound_overload_arity`,
  `compound_overload_self`, `compound_overload_return`,
  `compound_overload_target`, `compound_overload_operand`,
  `compound_overload_borrow`, `compound_overload_moved`, exact IR snapshot
  `tests/ui/ir_operator_compound`; prove golden
  `tests/prove/compound_overload_unknown`; formatter fixture sweep and full
  workspace tests pass; `cargo fmt --all -- --check` is clean.
- Deferred: reverse in-place operators, `op_i*`-to-`op_*` fallback
  (completed in M3.19/D047), field/list-element targets for overloaded
  compound operators, overloadable built-in types, overloadable `and`/`or`,
  reverse unary operators, and traits/dynamic dispatch.

## M3.19 — Compound-assignment binary operator fallback (D047) — complete

Goal: let user-type `target op= value` reuse the D044/D045 binary operator
methods when no D046 in-place method exists, without adding new lowering.

- Dispatch for a user target `T`: use `T.op_i*` when present (D046, taking
  precedence); otherwise try forward `T.op_*`, then reverse `op_r*` on a user
  RHS type. If the binary method returns `T`, desugar to the local assignment
  `target = target op value` through ordinary HIR `Stmt::Assign`. Result type
  mismatch is `E0004`; if neither method exists, `E0004` `operator +=` is not
  defined for `T` with hints `T.op_iadd`, `T.op_add`, and `x = x + value`. An existing but invalid `op_i*` still reports its D046
  validation error without fallback.
- User compound targets stay variables only; field/list targets are rejected
  before binary dispatch. Fallback obeys ordinary assignment drop/move rules:
  RHS evaluates before the operator call/target load, `ref` receivers drop the
  old affine target before storing the new result, value receivers move an
  affine target with no double drop, and `x += x` works for copy/`ref`
  receivers but fails `E0006` for an affine value receiver. Trace shows the
  call then assignment; proof-lite reports `unknown`.
- Exit (measured 2026-12-25): resolver test
  `resolves_compound_fallback_to_binary_operator_methods`;
  `tests/run/operator_compound_fallback`,
  `tests/oracle/operator_compound_fallback`, and
  `tests/trace/operator_compound_fallback`; UI `compound_overload_missing`
  updated hint, `compound_fallback_result`, `compound_fallback_target`,
  `compound_fallback_moved`, exact IR snapshot `tests/ui/ir_compound_fallback`;
  prove golden `tests/prove/compound_fallback_unknown`; formatter fixture
  sweep and full workspace tests pass; `cargo fmt --all -- --check` is clean.
- Deferred: field/list-element targets for user compound operators, reverse
  in-place operators, built-in-type fallback, overloadable `and`/`or`, reverse
  unary operators, and traits/dynamic dispatch.

## M3.20 — Proof-lite whole-local compound assignment and swap (D048) — complete

Goal: close the proof-lite gap for built-in whole-local compound assignment
and whole-local swap without expanding the linear fragment or adding new
lowering.

- Model whole-local built-in compound assignment (`x op= v` where the target
  is a plain local) with the existing linear fragment rules for `+=`, `-=`,
  and `*=` (constant multiplication); share binary-operator modeling through
  `eval_binary`. `/=`/`%=`, `Str +=`, field/list-element targets, and
  missing/out-of-fragment target symbols stay `unknown` (removing the target).
- Model whole-local swap (`a, b = b, a` with two plain locals) by exchanging
  modeled `Int`/`Bool` symbols; field/list-element swap targets remain
  `unknown` and havoc both roots. Parallel assignment remains `unknown`.
- Exit (measured 2026-12-25): prove fixtures `compound_local_proved`,
  `compound_local_failed`, `compound_local_unknown`, `swap_proved`, and
  `swap_unknown` updated to field swap; prove suite 20 cases; full workspace
  tests and `cargo fmt --all -- --check` pass (host `clang-19`: 70 compiler
  unit tests, 84 UI cases, 15 run cases, 30 oracle cases, 14 trace cases, 20
  prove cases).
- Deferred: proof-lite modeling of field/index place updates, parallel
  assignment, `/`/`%`/non-linear arithmetic, strings/structs/enums, and
  user-call effects.

## M3.21 — Proof-lite whole-local parallel assignment (D049) — complete

Goal: model whole-local parallel assignment (D043) in proof-lite using the
existing linear fragment while preserving conservative havoc for place chains.

- When every target is a plain local and every RHS expression evaluates in
  the linear fragment, evaluate all RHS expressions against the pre-statement
  environment and store modeled symbols left-to-right; the reversed two-place
  form remains D042 swap modeling.
- Any field/list-element target or missing/out-of-fragment target/RHS symbol
  removes all target roots and marks the state `unknown`.
- Exit (measured 2026-12-25): prove fixtures `parallel_proved`,
  `parallel_local_failed`, `parallel_local_unknown`, and `parallel_unknown`
  converted to field targets; prove suite 23 cases; full workspace tests and
  `cargo fmt --all -- --check` pass (host `clang-19`: 70 compiler unit tests,
  84 UI cases, 15 run cases, 30 oracle cases, 14 trace cases, 23 prove cases).
- Deferred: proof-lite modeling of field/index place updates, `/`/`%`/
  non-linear arithmetic, strings/structs/enums, and user-call effects.

## M3.22 — Boolean operator overloading (D050) — complete

Goal: let user structs/enums overload `and`/`or` via `op_and`/`op_or` while
keeping built-in Bool short-circuit semantics and ordinary call lowering.

- Overloaded boolean operators are 2-parameter instance methods returning
  `Bool`, dispatch only on a user left operand, have no reverse forms, and
  desugar to ordinary HIR calls (no short-circuit). Details and diagnostics:
  see `docs/decisions.md` D050.
- Exit (measured 2026-12-25): resolver test
  `resolves_boolean_operator_overloading_and_rejects_invalid_methods`;
  `tests/run/operator_boolean`, `tests/oracle/operator_boolean`,
  `tests/trace/operator_boolean`; UI `operator_boolean_missing`,
  `operator_boolean_return`, `operator_boolean_arity`, exact IR snapshot
  `tests/ui/ir_operator_boolean`; prove golden
  `tests/prove/operator_boolean_unknown`; full gate (host `clang-19`):
  71 compiler unit tests, 88 UI cases, 16 run cases, 31 oracle cases, 15 trace
  cases, 24 prove cases.
- Deferred: reverse `and`/`or`, short-circuit user boolean operators,
  overloadable built-in types, reverse unary operators, traits/dynamic
  dispatch.

## M3.23 — Proof-lite range-`for` loop invariants (D051) — complete

Goal: extend proof-lite loop analysis from `while` to range-`for` loops with
explicit invariants, preserving the hidden iteration-counter semantics.

- Range-`for` bounds are evaluated once; body entry havocs the iteration index
  and body-modified locals, body exit resets the visible loop variable to
  `index + 1` for preservation, and loop exit assumes invariants and
  `not index < end`. `for ... in list`, missing invariants, and out-of-fragment
  bounds stay `unknown`. Canonical details: `docs/decisions.md` D051.
- Exit (measured 2026-12-25): prove fixtures `for_invariant_proved`,
  `for_invariant_failed`, `for_invariant_unknown`; full gate (host
  `clang-19`): 71 compiler unit tests, 88 UI cases, 16 run cases, 31 oracle
  cases, 15 trace cases, 27 prove cases.
- Deferred: `for ... in list` proof-lite (completed in M3.24/D052), `match`,
  field/index place updates, `/`/`%`/non-linear arithmetic,
  strings/structs/enums, user-call effects.

## M3.24 — Proof-lite `for ... in list` invariants and list lengths (D052) — complete

Goal: extend proof-lite loop analysis to list iteration with explicit
invariants while keeping element values and indexing conservatively out of
fragment.

- Lists are modeled by length only (`len(list)`, pure list-literal lengths,
  arbitrary parameter lengths); `for x in xs` with invariants binds `x` to an
  arbitrary fresh `Int`/`Bool` element each iteration and models a hidden
  index with `index < len`. Missing invariants, out-of-fragment iterables, and
  list element indexing stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D052.
- Exit (measured 2026-12-25): prove fixtures `for_list_proved`,
  `for_list_failed`, `for_list_unknown`; full gate (host `clang-19`):
  71 compiler unit tests, 88 UI cases, 16 run cases, 31 oracle cases, 15 trace
  cases, 30 prove cases.
- Deferred: list element values/indexing, `match`, field/index place updates,
  `/`/`%`/non-linear arithmetic, strings/structs/enums, user-call effects.

## M3.25 — Reverse boolean operator methods (D053) — complete

Goal: complete reverse operator dispatch for `and`/`or` on a user right
operand with a `Bool` left operand, reusing the D045 `ReverseCall` path.

- `op_rand`/`op_ror` are 2-parameter instance methods returning `Bool`, with
  left-before-receiver evaluation and no short-circuit; missing methods get
  an `op_rand`/`op_ror` hint. Canonical details/tests: `docs/decisions.md`
  D053.
- Exit (measured 2026-12-25): resolver test
  `resolves_reverse_boolean_operators_and_rejects_invalid_methods`;
  `tests/run/operator_reverse_boolean`,
  `tests/oracle/operator_reverse_boolean`,
  `tests/trace/operator_reverse_boolean`; UI
  `operator_reverse_boolean_return`/`_missing`/`_arity`, exact IR snapshot
  `tests/ui/ir_operator_reverse_boolean`; prove golden
  `tests/prove/operator_reverse_boolean_unknown`; full gate (host
  `clang-19`): 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 31 prove cases.
- Deferred: short-circuit user boolean operators, reverse unary/in-place
  methods, built-in overloading, traits/dynamic dispatch.

## M3.26 — Proof-lite `match` modeling (D054) — complete

Goal: model `match` on modeled enum/`Option`/`Result` values with variant
tracking and path-sensitive arms while keeping out-of-fragment scrutinees and
payloads `unknown`.

- Known-variant literals execute only their arm with modeled payload
  bindings; unknown-variant parameters split one path per arm using a
  discriminant equality condition and arbitrary fresh payload bindings.
  Unmodeled payload bindings and out-of-fragment scrutinees yield `unknown`.
  Canonical details/tests: `docs/decisions.md` D054.
- Exit (measured 2026-12-25): prove fixtures `match_proved`, `match_failed`,
  `match_unknown`; full gate (host `clang-19`): 72 compiler unit tests, 92 UI
  cases, 17 run cases, 32 oracle cases, 16 trace cases, 34 prove cases.
- Deferred: matching on fields/calls/`.clone()`, enum equality/discriminant
  inspection, payload preservation across repeated matches, affine-enum move
  effects, nested enum payloads, and user-call effects.

## M3.27 — Proof-lite struct and field-place modeling (D055) — complete

Goal: model struct values and field-chain reads/writes in proof-lite so field
places no longer make the whole state `unknown`, while keeping unmodeled
fields and list-element places out of fragment.

- Struct literals and parameters produce field-symbol structs; `Field` reads
  and local-rooted field-chain `AssignPlace`/`CompoundAssign` update modeled
  fields; `Str` fields, list-element chains, and swap/parallel field targets
  stay `unknown`. Canonical details/tests: `docs/decisions.md` D055.
- Exit (measured 2026-12-25): prove fixtures `struct_proved`,
  `struct_failed`, `struct_unknown`; full gate (host `clang-19`): 72 compiler
  unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 37
  prove cases.
- Deferred: list-element/indexed places, field targets for swap/parallel,
  struct equality/pattern matching, strings, and user-call effects.

## M3.28 — Proof-lite field targets for swap and parallel assignment (D056) — complete

Goal: extend proof-lite swap and parallel-assignment modeling from whole
locals to local-rooted field chains on modeled structs, keeping list-element
places out of fragment.

- Swap reads both field places before writing; parallel assignment evaluates
  RHS values against the pre-statement environment and stores field targets
  left-to-right; list-element chains and unmodeled fields stay `unknown`.
  Canonical details/tests: `docs/decisions.md` D056.
- Exit (measured 2026-12-25): prove fixtures `swap_field_proved`,
  `parallel_field_proved`, `field_ops_failed`; full gate (host `clang-19`):
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 40 prove cases.
- Deferred: list-element/indexed swap/parallel targets, overlapping place
  aliasing, strings, and user-call effects.

## M3.29 — Proof-lite list element values for constant-index reads (D057) — complete

Goal: model list literal element symbols for constant-index reads while
keeping parameter lists, symbolic indexing, and list-element writes out of
fragment.

- Pure list literals retain element symbols; `xs[i]` resolves when `xs` is a
  pure literal and `i` is a constant in-bounds index; list-element mutations
  and other indexing stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D057.
- Exit (measured 2026-12-25): prove fixtures `list_element_proved`,
  `list_element_failed`, `list_element_unknown`; full gate (host `clang-19`):
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 43 prove cases.
- Deferred: symbolic/parameter list elements, bounds reasoning, list-element
  place updates, strings, and user-call effects.

## M3.30 — Proof-lite list-element places for constant-index updates (D058) — complete

Goal: close the list-place gap left by D057 so constant-index list elements on
literal-backed lists support assignment, compound assignment, swap, and
parallel assignment, including nested field chains.

- Place chains carry field and constant-index list steps; reads/writes update
  literal-backed list elements at in-bounds constant indices; parameter lists,
  symbolic indices, and out-of-bounds constants stay `unknown`. Canonical
  details/tests: `docs/decisions.md` D058.
- Exit (measured 2026-12-25): prove fixtures `list_place_proved`,
  `list_place_failed`, `list_place_unknown`; full gate (host `clang-19`): 72
  compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 46 prove cases.
- Deferred: symbolic/parameter list elements, bounds reasoning, overlapping
  aliasing, strings, and user-call effects.

## M3.31 — Proof-lite `.clone()` evaluation (D059) — complete

Goal: model `.clone()` on modeled values as an independent symbolic value
copy so clone-backed reads, lengths, and `match` scrutinees work.

- `.clone()` evaluates to the inner modeled symbol; cloned list/struct/enum
  mutations affect only the clone, and cloned parameter lists preserve length
  while keeping elements unknown. Canonical details/tests:
  `docs/decisions.md` D059.
- Exit (measured 2026-12-25): prove fixtures `clone_proved`, `clone_failed`,
  `clone_unknown`; full gate (host `clang-19`): 72 compiler unit tests, 92 UI
  cases, 17 run cases, 32 oracle cases, 16 trace cases, 49 prove cases.
- Deferred: strings, parameter/symbolic list elements, and user-call effects.

## M3.32 — Proof-lite string lengths and concatenation (D060) — complete

Goal: model string byte lengths and concatenation in proof-lite while keeping
string equality and contents out of fragment.

- `Sym::Str` carries byte length; literals, parameters, struct fields, `len`,
  `+`, and whole-local/field `+=` are modeled; `==`/`!=` remain `unknown`.
  Canonical details/tests: `docs/decisions.md` D060.
- Exit (measured 2026-12-25): prove fixtures `str_len_proved`,
  `str_len_failed`, `str_len_unknown`; full gate (host `clang-19`): 72
  compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 52 prove cases.
- Deferred: string contents/equality/indexing, length non-negativity axioms
  without `requires`, parameter/symbolic list elements, and user-call effects.

## M3.33 — Proof-lite parameter-list element reads (D061) — complete

Goal: give constant-index reads of parameter-backed lists deterministic
arbitrary element symbols for modeled scalar element types.

- Reads `xs[0]` on `List[Int]`/`List[Bool]`/`List[Str]` parameters share a
  deterministic per-(parameter, index) symbol; literals keep D057 symbols;
  symbolic indices, aggregate/nested element types, and parameter-list writes
  stay `unknown`. Canonical details/tests: `docs/decisions.md` D061.
- Exit (measured 2026-12-25): prove fixtures `list_param_elem_proved`,
  `list_param_elem_failed`, `list_param_elem_unknown`; full gate (host
  `clang-19`): 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 55 prove cases.
- Deferred: symbolic-index list elements, nested/aggregate element types,
  parameter-list mutation, bounds reasoning, and user-call effects.

## M3.34 — Proof-lite string literal contents and equality (D062) — complete

Goal: retain literal-backed string contents so `==`/`!=` can be proved for
literal strings and literal-derived fields/locals while unknown contents stay
out of fragment.

- Literal contents (capped at 256 bytes for concatenation) flow through
  literals, concatenation, field/compound updates, and clones; equality on
  unknown contents remains `unknown`. Canonical details/tests:
  `docs/decisions.md` D062.
- Exit (measured 2026-12-25): prove fixtures `str_eq_proved`,
  `str_eq_failed`, `str_eq_unknown`; full gate (host `clang-19`): 72
  compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 58 prove cases.
- Deferred: unknown-content string equality/indexing, length non-negativity
  axioms, symbolic/nested list elements, and user-call effects.

## M3.35 — Proof-lite parameter-list element writes (D063) — complete

Goal: allow constant-index writes to parameter-backed list elements for
modeled scalar element types using per-list overrides while keeping symbolic
and aggregate element places out of fragment.

- `xs[0] = v`, compound, swap, and parallel writes update `ListVal::writes`
  overrides; reads see overrides, other indices keep D061 deterministic
  symbols, `.clone()` copies overrides, and symbolic/nested/out-of-range
  places stay `unknown`. Canonical details/tests: `docs/decisions.md` D063.
- Exit (measured 2026-12-25): prove fixtures `list_param_mutate_proved`,
  `list_param_mutate_failed`, `list_param_mutate_unknown`; full gate (host
  `clang-19`): 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 61 prove cases.
- Deferred: symbolic-index and aggregate/nested list elements, bounds
  reasoning, length non-negativity axioms, and user-call effects.

## M3.36 — Proof-lite enum/`Option`/`Result` element reads and writes for parameter lists (D064) — complete

Goal: extend D061/D063 parameter-list element modeling to enum-like element
types using deterministic variant discriminants.

- `List[Option[_]]`, `List[Result[_, _]]`, and `List[Enum]` parameter elements
  support constant-index reads (arbitrary variant with stable discriminant),
  writes (literal variant overrides), and `match` payload binding; struct and
  nested-list element types remain `unknown`. Canonical details/tests:
  `docs/decisions.md` D064.
- Exit (measured 2026-12-25): prove fixtures `list_param_enum_proved`,
  `list_param_enum_failed`, `list_param_enum_unknown`; full gate (host
  `clang-19`): 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 64 prove cases.
- Deferred: struct/nested-list element types, symbolic-index elements, bounds
  reasoning, length non-negativity axioms, and user-call effects.

## M3.37 — Proof-lite struct parameter-list element reads and writes (D065) — complete

Goal: model constant-index parameter-list elements with supported struct
types using deterministic field symbols and override-aware field writes.

- Struct elements with directly supported fields (`Int`/`Bool`/`Str`/`List`/
  `Option`/`Result`/enum) support field reads, whole writes, field/compound/
  swap/parallel writes, and list-field lengths; nested struct/list elements,
  symbolic indices, and large indices stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D065.
- Exit (measured 2026-12-25): prove fixtures `list_param_struct_proved`,
  `list_param_struct_failed`, `list_param_struct_unknown`; full gate (host
  `clang-19`): 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 67 prove cases.
- Deferred: nested struct/list element types, symbolic-index elements, bounds
  reasoning, length non-negativity axioms, and user-call effects.

## M3.38 — Proof-lite division and modulo by constant `±1` (D066) — complete

Goal: model `Int` `/` and `%` only for constant `±1` divisors as exact linear
operations without modeling general division.

- Division by `1` is identity, by `-1` is negation, and modulo by `±1` is
  zero; other constant, zero, and variable divisors stay `unknown`. Canonical
  details/tests: `docs/decisions.md` D066.
- Exit (measured 2026-12-25): prove fixtures `divmod_proved`,
  `divmod_failed`, `divmod_unknown`; full gate (host `clang-19`): 72 compiler
  unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases,
  70 prove cases.
- Deferred: other `/`/`%` divisors, bounds reasoning, length non-negativity
  axioms, symbolic-index and nested struct/list elements, and user-call
  effects.

## M3.39 — Proof-lite non-negative list/string length axioms (D067) — complete

Goal: assume `0 <= len` for modeled list/string length symbols so length
clauses are provable/failed honestly without user-supplied lower bounds.

- Parameter, fresh/havoc, and fresh struct-field list/string lengths carry the
  axiom; deterministic list-element/field length symbols remain unconstrained.
  Canonical details/tests: `docs/decisions.md` D067.
- Exit (measured 2026-12-25): prove fixtures `len_nonneg_proved`,
  `len_nonneg_failed`, `len_nonneg_unknown`; full gate (host `clang-19`):
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases,
  16 trace cases, 73 prove cases.
- Deferred: deterministic element/field length axioms, bounds reasoning, other
  `/`/`%` divisors, symbolic-index and nested struct/list elements, and
  user-call effects.

## M3.40 — Proof-lite tagged length variables with universal non-negativity (D068) — complete

Goal: enforce `0 <= len` in the solver for all modeled list/string length
variables, including deterministic parameter-list element and field lengths.

- Length variables use a tagged 64-bit id namespace; concatenation and
  arithmetic preserve the tag so element/field length clauses prove/fail
  honestly; symbolic indices stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D068.
- Exit (measured 2026-12-25): prove fixtures `elem_len_proved`,
  `elem_len_failed`, `elem_len_unknown`; full gate (host `clang-19`):
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases,
  16 trace cases, 76 prove cases.
- Deferred: bounds reasoning, other `/`/`%` divisors, symbolic-index and nested
  struct/list elements, and user-call effects.

## M3.41 — Proof-lite nested struct-element fields (D069) — complete

Goal: model nested struct field paths (up to three field steps) on
parameter-list struct elements with deterministic 64-bit field-path symbols.

- Nested reads, writes, compound/swap/parallel targets, `Str` fields, and
  list-field lengths are modeled up to depth 3; deeper paths, nested list
  elements, and symbolic indices stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D069.
- Exit (measured 2026-12-25): prove fixtures `nested_struct_proved`,
  `nested_struct_failed`, `nested_struct_unknown`; full gate (host
  `clang-19`): 72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 79 prove cases.
- Deferred: bounds reasoning, other `/`/`%` divisors, symbolic-index elements,
  nested list elements, deeper struct paths, and user-call effects.

## M3.42 — Proof-lite field-list elements (D070) — complete

Goal: model constant-index elements of `List` fields on parameter-list struct
elements with deterministic element symbols derived from compact field paths.

- Field-list element reads, writes, compound/swap/parallel, literal
  overwrites, string equality, and lengths are modeled; field lists of struct
  elements, symbolic indices, and nested list elements stay `unknown`. Canonical
  details/tests: `docs/decisions.md` D070.
- Exit (measured 2026-12-25): prove fixtures `field_list_proved`,
  `field_list_failed`, `field_list_unknown`; full gate (host `clang-19`):
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases,
  16 trace cases, 82 prove cases.
- Deferred: field lists of struct elements, nested list elements, bounds
  reasoning, other `/`/`%` divisors, symbolic-index elements, deeper field
  paths, and user-call effects.

## M3.43 — Fix proof-lite field-path payload collisions (D071) — complete

Goal: restore injectivity of deterministic field-path symbol ids after D070.

- Replaced the offset-only payload with a depth-prefixed `[depth:2]
  [fields:24][offset:22]` payload and a 256-field-index cap; added a
  regression case where two distinct paths previously proved equal. Canonical
  details/tests: `docs/decisions.md` D071.
- Exit (measured 2026-12-25): `nested_struct_failed` includes `distinct_paths`;
  full gate (host `clang-19`): 72 compiler unit tests, 92 UI cases, 17 run
  cases, 32 oracle cases, 16 trace cases, 82 prove cases.
- Deferred: field lists of struct elements, nested list elements, bounds
  reasoning, other `/`/`%` divisors, symbolic-index elements, deeper/over-256
  field paths, and user-call effects.

## M3.44 — Proof-lite depth-2 nested-list elements (D072) — complete

Goal: model constant-index elements and lengths of `List[List[T]]` parameter
lists for modeled inner element types.

- Inner element reads/writes/compound/swap/parallel, whole-inner-list writes,
  string equality/length, and non-negative inner lengths are modeled; depth-3
  lists, nested lists of structs, symbolic indices, and field lists of structs
  stay `unknown`. Canonical details/tests: `docs/decisions.md` D072.
- Exit (measured 2026-12-25): prove fixtures `nested_list_proved`,
  `nested_list_failed`, `nested_list_unknown`; full gate (host `clang-19`):
  72 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases,
  16 trace cases, 85 prove cases.
- Deferred: depth-3 nested lists, nested lists of struct elements, field lists
  of struct elements, bounds reasoning, other `/`/`%` divisors, symbolic-index
  elements, deeper/over-256 field paths, and user-call effects.

## M3.45 — Proof-lite nested-list depth paths (D073) — complete

Goal: extend nested-list deterministic ids with explicit depth-prefixed paths
supporting up to three inner index steps (four nested list levels).

- Depth-3/4 nested-list reads/writes and sibling distinctness are modeled;
  five-level lists, nested lists of structs, symbolic indices, and field lists
  of structs stay `unknown`. Canonical details/tests: `docs/decisions.md` D073.
- Exit (measured 2026-12-25): extended `nested_list_proved`,
  `nested_list_failed`, `nested_list_unknown`; retargeted four out-of-fragment
  fixtures to depth-5 cases; full gate (host `clang-19`): 72 compiler unit
  tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace cases, 85 prove
  cases.
- Deferred: five-level nested lists, nested lists of struct elements, field
  lists of struct elements, bounds reasoning, other `/`/`%` divisors,
  symbolic-index elements, deeper/over-256 field paths, and user-call effects.

## M3.46 — Front-end no-panic corpus test (D074) — complete

Goal: exercise the plan's parser/checker no-panic expectation on malformed,
truncated, mutated, and pseudo-random sources.

- Test-only slice in `crates/compiler/src/lib.rs`; runs each corpus sample
  through `compile_to_hir` and `compile_to_mir` with a nonexistent base path.
  Canonical details/tests: `docs/decisions.md` D074.
- Exit (measured 2026-12-25): compiler unit tests 73; full gate (host
  `clang-19`): 73 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 85 prove cases.
- Deferred: fuzzing tool/corpus minimization and the existing language/ABI/CI
  deferred items.

## M3.47 — Proof-lite unified mixed struct/list path symbols (D075) — complete

Goal: model mixed field/index paths on parameter-list elements under one
bounded deterministic path encoding instead of separate field/nested-list
namespaces.

- `PATH_VAR_TAG = 1 << 61`, payload `[offset:22][step-count:3][4 x (kind:1,
  index:8)]`; a base parameter-list element (index `< 4096`) plus up to four
  field/index steps (each `< 256`). Covers field-list-of-struct,
  `List[List[Struct]]` fields, nested lists of structs, five-level nested-list
  lengths, and four-step struct chains for reads/writes/compound/swap/parallel.
- Recursive `FieldShape` (`Leaf`/`List`/`Struct`) with the path budget applied
  to both `List` and `Struct` nesting so recursive list-bearing structs stay
  `unknown` without unbounded recursion.
- Exit (measured 2026-12-25): new `path_mixed_proved`/`_failed`/`_unknown`
  fixtures; formerly unknown cases moved to the matching proved/failed
  fixtures and unknown fixtures retargeted to five steps, per-step index 300,
  base index 5000, symbolic index, and recursive struct; host `clang-19`: 73
  compiler unit tests, 92 UI cases, 17 run cases, 32 oracle cases, 16 trace
  cases, 88 prove cases.
- Canonical details/tests: `docs/decisions.md` D075. Deferred: bounds
  reasoning, other `/`/`%` divisors, symbolic-index element paths, user-call
  effects, and the existing language/ABI/CI deferred items.

## M3.48 — Proof-lite constant-index bounds assumptions (D076) — complete

Goal: use non-trapping constant-index list reads/writes to assume
`index + 1 <= len(list)` in proof-lite paths without unsound short-circuit
assumptions.

- Bounds are threaded through expression, place-chain, branch, loop,
  `print` argument, `assert`, and clause/invariant evaluation; `and`/`or`
  right-operand bounds are conditional on the left operand. Covers direct
  reads/writes/compound/swap/parallel, nested and field-list bounds, and
  requires-derived bounds.
- Exit (measured 2026-12-25): new `bounds_proved` (19 clauses proved),
  `bounds_failed` (no-read and short-circuit counterexamples), and
  `bounds_unknown` (symbolic/out-of-range reads) fixtures; existing prove
  fixtures unchanged; host `clang-19`: 73 compiler unit tests, 92 UI cases,
  17 run cases, 32 oracle cases, 16 trace cases, 91 prove cases.
- Canonical details/tests: `docs/decisions.md` D076. Deferred: symbolic-index
  element paths, other `/`/`%` divisors, user-call effects, and the existing
  language/ABI/CI deferred items.

## M3.49 — Proof-lite division/modulo by constant divisors (D077) — complete

Goal: model `/` and `%` by any non-zero constant divisor with
truncation-toward-zero semantics instead of only constant `±1`.

- Constant operands fold exactly; non-constant dividends get fresh quotient
  and remainder variables constrained linearly (`x = c*q + r`, `|r| <=
  |c|-1`, sign(remainder) matches sign(dividend) or zero). Variable and zero
  divisors stay `unknown`; obligations needing quotient/remainder integrality
  beyond solver limits also stay `unknown`.
- Exit (measured 2026-12-25): expanded `divmod_proved`/`divmod_failed`/
  `divmod_unknown`; retargeted old constant-divisor unknown cases to variable
  divisors; host `clang-19`: 73 compiler unit tests, 92 UI cases, 17 run
  cases, 32 oracle cases, 16 trace cases, 91 prove cases.
- Canonical details/tests: `docs/decisions.md` D077. Deferred: variable/zero
  divisors, solver integrality strengthening, symbolic-index element paths,
  user-call effects, and the existing language/ABI/CI deferred items.

## M3.50 — Proof-lite integer inequality tightening (D078) — complete

Goal: recover integer consequences lost by rational Fourier–Motzkin
elimination so modeled division/modulo identities prove instead of hitting
solver limits.

- During elimination, normalize every inequality to primitive integer
  coefficients (lcm of denominators, gcd of coefficients) and floor the
  right-hand side; all solver variables are integers, so the integer
  solution set is unchanged while rational relaxations tighten and prune.
  Deduplicate identical coefficient rows keeping the tightest bound, keep
  deterministic ascending variable elimination, and preserve the 512-row
  expansion cap and branch-and-bound node/depth limits.
- Exit (measured 2026-12-25): new `int_cuts_proved` (9 proved: gcd/floor
  bounds, equality parity, mixed multiples), `int_cuts_failed` (5 failed:
  no over-tightening/parity counterexamples), and `int_cuts_unknown`
  (non-linear and variable-divisor cases); `divmod_identity` and
  `div_consistency` moved from `divmod_unknown` to `divmod_proved`; host
  `clang-19`: 73 compiler unit tests, 92 UI cases, 17 run cases, 32 oracle
  cases, 16 trace cases, 94 prove cases.
- Canonical details/tests: `docs/decisions.md` D078. Deferred: variable/zero
  divisors, multi-row/Gomory cuts or other solver strengthening,
  symbolic-index element paths, user-call effects, and the existing
  language/ABI/CI deferred items.

## M3.51 — Reverse binary operator fallback for compound assignment on built-in local targets (D079) — complete

Goal: let a built-in local target (`Int`, `Bool`, `Str`, `List[T]`) use
`target op= value` through a reverse binary operator method on a user RHS
type without changing built-in compound rules or codegen.

- When the built-in compound operation does not apply, look up the reverse
  method (`op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod`) on the RHS
  user owner and desugar to the local assignment `target = target op value`
  via HIR `ReverseCall`; the result type must match the target type. Built-in
  compound precedence and D046/D047 user-target precedence stay unchanged,
  and field/list-element targets remain rejected with the variable-target
  diagnostic.
- Exit (measured 2026-12-25): resolver test
  `resolves_reverse_compound_fallback_for_builtin_targets`; new
  run/oracle/trace fixtures `compound_reverse`; UI `compound_reverse_result`,
  `compound_reverse_target`, `compound_reverse_missing`, and exact IR
  snapshot `ir_compound_reverse`; host `clang-19`: 74 compiler unit tests,
  95 UI cases, 18 run cases, 33 oracle cases, 17 trace cases, 94 prove cases.
- Canonical details/tests: `docs/decisions.md` D079. Deferred: reverse
  in-place `op_i*` methods, field/list-element targets for overloaded
  compound operators, reverse unary operators, traits, closures, dynamic
  dispatch, and the existing language/ABI/CI deferred items.

## M3.52 — Proof-lite string content origins for unknown-content equality (D080) — complete

Goal: prove reflexive string equality/inequality and same-origin comparisons
for unknown-content strings without claiming equality between distinct
unknown strings.

- Unknown-content `Str` symbols now carry a structural `StrOrigin` (`Atom`
  per independently created unknown string, `Lit` for known literal contents,
  `Concat` of operand origins, with empty-string concatenation preserving the
  non-empty operand's origin). `==`/`!=` is decided for literal content
  (D062) or equal origins; different or missing origins and mixed
  literal/unknown comparisons stay `unknown`.
- Exit (measured 2026-12-25): `str_eq_proved` (16 proved), `str_eq_failed`
  (4 failed including `s != s`), `str_eq_unknown` (7 unknown including
  distinct parameters and distinct concatenations); host `clang-19`: 74
  compiler unit tests, 95 UI cases, 18 run cases, 33 oracle cases, 17 trace
  cases, 94 prove cases.
- Canonical details/tests: `docs/decisions.md` D080. Deferred: equality
  between distinct unknown-content strings or unknown and literal content,
  string indexing/lexicographic ordering if added, and the existing
  proof-lite/language/ABI/CI deferred items.

## M3.53 — Proof-lite flattened string concatenation origins (D081) — complete

Goal: make equal-string reasoning respect concatenation associativity, empty
literals, and adjacent literal regrouping for unknown-content origins.

- Concatenation origins are flattened into a component sequence with empty
  literals dropped and adjacent literals merged; equality still holds only
  for equal origins or equal literal content, and different regrouping stays
  `unknown`.
- Exit (measured 2026-12-25): `str_eq_proved` (20 proved), `str_eq_failed`
  (5 failed), `str_eq_unknown` (8 unknown); host `clang-19`: 74 compiler unit
  tests, 95 UI cases, 18 run cases, 33 oracle cases, 17 trace cases, 94 prove
  cases.
- Canonical details/tests: `docs/decisions.md` D081. Deferred: equality
  between distinct unknown-content strings or unknown and literal content,
  string indexing/lexicographic ordering if added, and the existing
  proof-lite/language/ABI/CI deferred items.

## M3.54 — Proof-lite length-aware unknown-content string equality (D082) — complete

Goal: derive sound string equality/inequality from byte lengths when contents
are unknown or have different origins, without inventing counterexamples that
depend on unmodeled content.

- Unknown/different-origin string equality is modeled as equal byte lengths
  combined with an opaque content predicate. Length mismatch proves `!=` (and
  refutes `==`); equal-length unknown content remains `unknown`, and any
  `failed` verdict whose counterexample still mentions an opaque predicate is
  downgraded to `unknown`.
- Exit (measured 2026-12-25): `str_eq_proved` (24 proved), `str_eq_failed`
  (6 failed including length-differing concat equality), `str_eq_unknown`
  (8 unknown including equal-length unknown literal comparison); host
  `clang-19`: 74 compiler unit tests, 95 UI cases, 18 run cases, 33 oracle
  cases, 17 trace cases, 94 prove cases.
- Canonical details/tests: `docs/decisions.md` D082. Deferred: content
  refinement beyond equal origins and length inequality, string
  indexing/lexicographic ordering if added, and the existing
  proof-lite/language/ABI/CI deferred items.

## M3.55 — Deterministic symmetric opaque string predicates (D083) — complete

Goal: let repeated and symmetric unknown-content string comparisons share one
opaque content predicate so assumed equalities flow into obligations.

- Opaque predicates are interned by canonicalized origin pairs (including
  literal-with-unknown pairs), so `requires s == t` proves `s == t`,
  `t == s`, and `s != t` false; unrelated comparisons still share no
  predicate and stay `unknown`.
- Exit (measured 2026-12-25): `str_eq_proved` (29 proved), `str_eq_failed`
  (6 failed), `str_eq_unknown` (9 unknown); host `clang-19`: 74 compiler unit
  tests, 95 UI cases, 18 run cases, 33 oracle cases, 17 trace cases, 94 prove
  cases.
- Canonical details/tests: `docs/decisions.md` D083. Deferred: content
  refinement beyond interned origin-pair predicates, equality between
  unrelated unknown contents, string indexing/lexicographic ordering if
  added, and the existing proof-lite/language/ABI/CI deferred items.

## M3.56 — Short-circuit reverse boolean operator calls (D084) — complete

Goal: make `Bool and user` / `Bool or user` with reverse `op_rand`/`op_ror`
short-circuit the receiver and method call when the Bool left value decides
the result, while still evaluating the left operand exactly once.

- HIR `ShortCircuitReverseCall` is produced for reverse boolean methods whose
  Bool operand parameter is by value; lowering evaluates the left operand
  into a temporary and emits an existing MIR `If` containing the receiver
  lowering and call, so no new MIR/codegen/interpreter path is added.
  `False and value` and `True or value` skip the receiver/call; otherwise the
  method receives `[receiver, left]`. Forward overloaded `and`/`or` and
  ref-Bool left parameters remain eager, and borrow checking conservatively
  applies the existing reverse-call receiver checks.
- Exit (measured 2026-12-25): updated `operator_reverse_boolean` run/oracle/
  trace expectations and `ir_operator_reverse_boolean` IR snapshot; new
  `reverse_boolean_short_circuit` run/oracle/trace fixtures covering skipped
  side effects, left-once evaluation, affine receiver skip/drop, and enum/ref
  receivers; host `clang-19`: 74 compiler unit tests, 96 UI cases, 19 run
  cases, 34 oracle cases, 18 trace cases, 94 prove cases.
- Canonical details/tests: `docs/decisions.md` D084. Deferred: forward
  short-circuit user `and`/`or`, ref-Bool reverse short-circuit, reverse
  in-place/unary operators, field/list-element targets for overloaded
  compound operators, and the existing language/ABI/CI deferred items.

## M3.57 — Proof-lite literal-content conflict axioms for string origins (D085) — complete

Goal: use disjoint known literal contents to refute impossible equalities
between opaque string predicates that share one origin.

- When an opaque predicate compares a non-literal origin with a literal and
  same-origin predicates exist for other literals, proof-lite emits pairwise
  not-both implications; so `requires s == "abc"` proves `s == "abd"` false
  and `s != "abd"` true, including concatenated-origin literals. Equal-length
  unknown content and failed counterexamples depending on opaque predicates
  stay `unknown`.
- Exit (measured 2026-12-25): `str_eq_proved` (32 proved), `str_eq_failed`
  (6 failed), `str_eq_unknown` (10 unknown); host `clang-19`: 74 compiler unit
  tests, 96 UI cases, 19 run cases, 34 oracle cases, 18 trace cases, 94 prove
  cases.
- Canonical details/tests: `docs/decisions.md` D085. Deferred: content
  refinement beyond equal origins, length inequality, and literal conflict
  axioms, equality between unrelated unknown contents, string
  indexing/lexicographic ordering if added, and the existing
  proof-lite/language/ABI/CI deferred items.

## M3.58 — Proof-lite string-origin equality congruence/transitivity (D086) — complete

Goal: propagate string-content equalities across chains and shared literals.

- Compared string origins are enrolled (up to 12) and triples get the three
  equality-congruence clauses over interned pair predicates, so chained
  assumed equalities, shared-literal equalities, literal cancellation, and
  conflict composition prove; unrelated third origins stay `unknown`.
- Exit (measured 2026-12-25): `str_eq_proved` (40 proved), `str_eq_failed`
  (6 failed), `str_eq_unknown` (11 unknown); host `clang-19`: 74 compiler
  unit tests, 96 UI cases, 19 run cases, 34 oracle cases, 18 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D086. Deferred: content
  refinement beyond the 12-origin congruence closure, equality between
  unrelated unknown contents, string indexing/lexicographic ordering if
  added, and the existing proof-lite/language/ABI/CI deferred items.

## M3.59 — Short-circuit reverse boolean calls with ref-Bool operands (D087) — complete

Goal: extend reverse `op_rand`/`op_ror` short-circuiting to reference left
parameters and keep non-Bool left operands eager.

- `ShortCircuitReverseCall` is emitted for `and`/`or` reverse methods whose
  left parameter is `Bool` in value, `ref`, or `mut ref` mode; the left value
  is read once for the decision, the receiver/call are skipped on decisive
  values, and a taken call passes a copy or call-scoped reference according
  to the operand parameter mode. Non-Bool left parameters remain eager
  `ReverseCall`.
- Exit (measured 2026-12-25): new `reverse_boolean_ref_short_circuit` run/
  oracle/trace fixtures and `ir_reverse_boolean_ref_short_circuit` exact IR
  snapshot, plus resolver classification unit test; host `clang-19`: 75
  compiler unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace
  cases, 94 prove cases.
- Canonical details/tests: `docs/decisions.md` D087. Deferred: forward
  short-circuit user `and`/`or`, reverse in-place/unary operator methods,
  field/list-element targets for overloaded compound operators, and the
  existing language/proof-lite/ABI/CI deferred items.

## M3.60 — Proof-lite literal prefix/suffix cancellation for string origins (D088) — complete

Goal: relate concatenation equalities to equality of their non-literal cores.

- Before interning an opaque string-pair predicate, matching literal prefix/
  suffix characters are canceled from both origin piece sequences, so
  `requires s + "!" == "abc!"` proves `s == "abc"`, `requires s + "!" ==
  t + "!"` proves `s == t`, literal splitting and repeated cancellation work,
  and equality implies concatenation equality; mismatched boundaries stay
  `unknown`.
- Exit (measured 2026-12-25): `str_eq_proved` (51 proved), `str_eq_failed`
  (6 failed), `str_eq_unknown` (13 unknown); host `clang-19`: 75 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D088. Deferred: cancellation
  beyond literal boundaries or the 12-origin congruence closure, equality
  between unrelated unknown contents, string indexing/lexicographic ordering
  if added, and the existing proof-lite/language/ABI/CI deferred items.

## M3.61 — Proof-lite exact empty-string equality by length (D089) — complete

Goal: decide equality involving the empty literal from byte length alone.

- Comparisons with an empty literal on either side now return the length
  equality directly (no opaque content predicate), since the empty string is
  the unique string of length zero; non-empty known-length literal
  comparisons and unknown-vs-unknown length-zero comparisons remain
  `unknown`/opaque, preserving D086/D088 behavior.
- Exit (measured 2026-12-25): `str_eq_proved` (56 proved), `str_eq_failed`
  (6 failed), `str_eq_unknown` (14 unknown); host `clang-19`: 75 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D089. Deferred: content
  reasoning beyond the empty literal and the established origin/congruence/
  cancellation fragment, string indexing/lexicographic ordering if added,
  and the existing proof-lite/language/ABI/CI deferred items.

## M3.62 — Proof-lite non-literal origin-piece cancellation (D090) — complete

Goal: cancel shared unknown-content origins at concatenation boundaries.

- `str_cancel_pair` also cancels matching `Atom` origin pieces at prefix/
  suffix boundaries while iterating with literal character cancellation, so
  `s + t == u + t` proves `s == u`, `t + s == t + u` proves `s == u`,
  multi-piece and literal+atom boundary cancellations prove, and unmatched
  boundaries stay `unknown`. Two formerly unknown always-false cases now
  report honest `failed`.
- Exit (measured 2026-12-25): `str_eq_proved` (61 proved), `str_eq_failed`
  (8 failed), `str_eq_unknown` (13 unknown); host `clang-19`: 75 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D090. Deferred: content
  reasoning beyond the established origin/congruence/cancellation/empty-
  literal fragment, string indexing/lexicographic ordering if added, and the
  existing proof-lite/language/ABI/CI deferred items.

## M3.63 — Proof-lite empty-string equality after origin cancellation (D091) — complete

Goal: apply empty-string length exactness after origin cancellation exposes
an empty core.

- When `str_cancel_pair` yields `Lit("")` on either side,
  `Fresh::str_equality_predicate` returns true without enrolling origins or
  axioms so the existing length conjunct decides equality. This proves
  `len(s) == 0` ↔ `s + "a" == "a"` (and `"a" + s == "a"`, `s + "ab" == "ab"`),
  `len(s) > 0` ↔ `s + "a" != "a"`, while non-empty cores stay opaque/unknown.
  Unconstrained `s + "a" == "a"` now reports honest `failed`.
- Exit (measured 2026-12-25): `str_eq_proved` (67 proved), `str_eq_failed`
  (11 failed), `str_eq_unknown` (13 unknown); host `clang-19`: 75 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D091. Deferred: content
  reasoning beyond the established origin/congruence/cancellation/empty-
  literal fragment, string indexing/lexicographic ordering if added, and the
  existing proof-lite/language/ABI/CI deferred items.

## M3.64 — Proof-lite concatenation congruence and targeted concat transitivity (D092) — complete

Goal: prove equal concatenations from equal components while keeping the
transitivity closure bounded.

- The forward component-wise concatenation implication is emitted for
  compared equal-piece-count `Concat` origins; concatenation origins leave the
  global twelve-origin transitivity closure, and targeted concat-to-atomic
  transitivity clauses preserve chains such as `s + t == u; u == v` →
  `s + t == v`. Unrelated component pairs stay `unknown`, and no existing
  prove verdict changed.
- Exit (measured 2026-12-25): `str_eq_proved` (72 proved), `str_eq_unknown`
  (14 unknown), `str_eq_failed` (11 failed); host `clang-19`: 75 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D092. Deferred: transitivity
  through multiple concatenation origins, differing piece partitions/literal
  splitting, content reasoning beyond the established origin/congruence/
  cancellation/empty-literal fragment, string indexing/lexicographic ordering
  if added, and the existing proof-lite/language/ABI/CI deferred items.

## M3.65 — Proof-lite transitivity through tracked concatenation origins (D093) — complete

Goal: make transitivity work across chains of concatenation origins without
reintroducing the D092 global-closure blowup.

- Up to twelve concatenation origins are tracked separately; mixed transitivity
  triples are emitted when a concatenation is compared with an atomic/literal
  origin, and all-concat triples when two concatenations are compared. This
  proves `s + t == u + v; u + v == w` → `s + t == w`, the all-concat chain
  `s + t == u + v; u + v == w + x`, and mixed atomic continuations; unrelated
  chains stay `unknown` and no existing verdict changed.
- Exit (measured 2026-12-26): `str_eq_proved` (75 proved), `str_eq_unknown`
  (14 unknown), `str_eq_failed` (11 failed); host `clang-19`: 75 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D093. Deferred: transitivity
  beyond twelve tracked concatenation origins, differing piece
  partitions/literal splitting, content reasoning beyond the established
  origin/congruence/cancellation/empty-literal fragment, string
  indexing/lexicographic ordering if added, and the existing proof-lite/
  language/ABI/CI deferred items.

## M3.66 — Proof-lite boolean unit propagation before DNF (D094) — complete

Goal: prune boolean counterexample formulas before DNF so forced predicates
do not waste the cube budget.

- Top-level boolean units are substituted to a fixed point before NNF/DNF,
  preserving satisfiability and leaving `CUBE_CAP`/opaque downgrade unchanged.
  This proves two-premise four-origin concatenation congruence and its
  suffix-cancelled variant; a six-origin three-pair case remains `unknown`.
- Exit (measured 2026-12-26): `str_eq_proved` (77 proved), `str_eq_unknown`
  (14 unknown), `str_eq_failed` (11 failed); host `clang-19`: 75 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94
  prove cases.
- Canonical details/tests: `docs/decisions.md` D094. Deferred:
  DPLL-style branching, arithmetic propagation, cube-cap-bound multi-premise
  obligations, the D093 deferrals, and the existing proof-lite/language/ABI/
  CI deferred items.

## M3.67 — C-ABI `List[Str]` ownership transfer (D095) — complete

Goal: complete the stable C-ABI list mapping with string elements while
preserving ownership transfer and the existing single-backend/interpreter
boundary.

- `List[Str]` maps to `%T.CList {ptr, i64}` with `%T.CStr {ptr, i64}` element
  entries; ownership of the element array and every string buffer transfers in
  both directions (snake->Rust moves the local and clones non-owned/literal
  elements via `snake_str_clone`; Rust->snake export wrappers take ownership of
  element buffers and release the incoming C array; exported returns are
  caller-owned and freed with `snake_free`). Empty lists and empty strings are
  supported, nested lists/aggregates/references and all native-Rust-ABI lists
  remain `E0009`, and no runtime ABI symbols are added. The same wrappers apply
  to wasm32 C exports.
- Exit (measured 2026-12-26): resolver unit test `resolves_c_abi_string_lists`;
  updated UI `extern_types`/`export_types`; snake->Rust interop join/reverse and
  empty/literal coverage with leak-checked frees; Rust->snake exports (join,
  echo, literal/borrowed list, empty list, cross-library swap) with
  `snake_runtime_finish` leak checks; wasm32 join/echo/make/empty coverage and
  regenerated IR snapshots; host `clang-19`: 76 compiler unit tests, 97 UI
  cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove cases, plus
  all CLI suites.
- Canonical details/tests: `docs/decisions.md` D095. Deferred: nested lists,
  structs/enums/`Option`/`Result`, references, callbacks/threads, fallible
  error conventions, owned `Str` returns and all lists on the native Rust ABI,
  and the existing ABI/CI/WASM deferrals.

## M3.68 — Proof-lite DNF linear-feasibility pruning (D096) — complete

Goal: reject infeasible linear cubes before boolean DNF expansion multiplies
unrelated clauses past the cube cap.

- `Nnf::And` parts are processed in deterministic order with linear
  constraints and literals before disjunctions, and `product_cubes` drops
  partial cubes whose accumulated linear constraints are infeasible (keeping
  `Unknown` feasibility so the final result remains conservative). Boolean
  unit propagation, `CUBE_CAP`, and the opaque counterexample downgrade are
  unchanged. This proves the six-origin three-pair concatenation congruence
  and its suffix variant; all prior prove verdicts remain unchanged.
- Exit (measured 2026-12-26): `str_eq_proved` (79 proved, adding two
  three-pair cases), `str_eq_unknown` (14 unknown), `str_eq_failed` (11
  failed); host `clang-19`: 76 compiler unit tests, 97 UI cases, 20 run
  cases, 35 oracle cases, 19 trace cases, 94 prove cases, plus all CLI suites.
- Canonical details/tests: `docs/decisions.md` D096. Deferred: full
  DPLL-style branching/learning, arithmetic constraint propagation,
  cube-cap-bound purely boolean or other multi-premise obligations, and the
  existing proof-lite/language/ABI/CI deferred items.

## M3.69 — Recursive C-ABI nested list ownership transfer (D097) — complete

Goal: let the stable C ABI carry arbitrary nesting of the existing list
layout while keeping ownership transfer and the single-backend boundary.

- `is_c_abi_type` is recursive over `List[T]` for `Int`/`Bool`/`Str` and
  nested lists; outer `%T.CList` holds `%T.CList` elements for nested lists
  and `%T.CStr` elements for string lists, with recursive conversion and
  ownership transfer of every level's array and string buffers in both
  directions (non-owned snake strings cloned via `snake_str_clone`, replaced
  arrays freed; hosts free every nested array/buffer with `snake_free`).
  Conversion loops use SSA `phi` indices; nested internal type names are
  unique (`%T.L_L_Int` etc.). Other element types, references, and all
  native Rust ABI lists remain `E0009`. The same wrappers apply to wasm32 C
  exports.
- Exit (measured 2026-12-26): resolver unit tests including
  `resolves_c_abi_nested_lists`; updated `extern_types`/`export_types` (now
  `List[Box]`); snake->Rust and Rust->snake nested `Int`/`Str` roundtrip,
  make, join, empty-list, and leak-checked coverage; wasm32 nested coverage
  (17 exports) with regenerated snapshots; host `clang-19`: 77 compiler unit
  tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove
  cases, plus all CLI suites.
- Canonical details/tests: `docs/decisions.md` D097. Deferred: struct/enum/
  `Option`/`Result` and reference ABI mappings, callbacks/threads, fallible
  error conventions, owned `Str` returns and all lists on the native Rust
  ABI, and the existing ABI/CI/WASM deferrals.

## M3.70 — Proof-lite string-origin boundary conflicts (D098) — complete

Goal: reject impossible string concatenation equalities before opaque
content predicates hide the contradiction.

- After `str_cancel_pair`, `str_equality_predicate` returns `Const(false)`
  when the remaining origins have fixed leading or trailing literal characters
  that disagree; fixed boundaries that match or involve an unknown boundary
  keep the existing opaque-predicate path. This makes contradictory `requires`
  equalities such as `s + "!" == "abc?"` or `"!" + s == "?abc"`
  unsatisfiable, proving their contracts vacuously while preserving all prior
  verdicts.
- Exit (measured 2026-12-26): `str_eq_proved` has 84 proved (adding five
  boundary-conflict cases), `str_eq_unknown` has 12 unknown, `str_eq_failed`
  stays 11 failed; host `clang-19`: 77 compiler unit tests, 97 UI cases, 20
  run cases, 35 oracle cases, 19 trace cases, 94 prove cases, plus all CLI
  suites.
- Canonical details/tests: `docs/decisions.md` D098. Deferred: non-literal
  boundary splitting beyond cancellation, full string word equations beyond
  the current origin/cancellation/conflict fragment, and the existing
  proof-lite/language/ABI/CI deferred items.

## M3.71 — Proof-lite bounded DPLL fallback on the cube cap (D099) — complete

Goal: decide Boolean/linear counterexample formulas that exceed the DNF cube
cap without changing soundness or existing verdicts.

- `sat_bf` runs a deterministic bounded search (`DPLL_DEPTH_LIMIT = 16`,
  `DPLL_NODE_LIMIT = 256`): per node propagate boolean units and try
  NNF/DNF with `CUBE_CAP`; if expansion still exceeds the cap, branch on the
  smallest Boolean variable and recompute both assignments (`Sat` if any
  branch is `Sat`, `Unsat` only if both are `Unsat`, otherwise `Unknown`).
- Exit (measured 2026-12-26): new `boolean_cube_cap_failed` fixture decides a
  nine-variable tautology conjunction as `failed`; new
  `boolean_dpll_limit_unknown` (25 variables) stays `unknown` at the depth
  limit; all 94 prior prove fixtures unchanged (84 proved/12 unknown/11 failed
  in `str_eq_*`); host `clang-19`: 77 compiler unit tests, 97 UI cases, 20
  run cases, 35 oracle cases, 19 trace cases, 96 prove cases, plus all CLI
  suites.
- Canonical details/tests: `docs/decisions.md` D099. Deferred: CDCL/learning,
  non-chronological backtracking, budget tuning, general string word
  equations, variable/zero or non-linear arithmetic, and the existing
  proof-lite/language/ABI/CI deferrals.

## M3.72 — Scalar C-ABI `Option[Int]`/`Option[Bool]` mapping (D100) — complete

Goal: let scalar optional values cross the stable C ABI as copy values while
keeping list elements, non-scalar options, and the native Rust ABI unchanged.

- `is_c_abi_type` accepts `Option[Int]`/`Option[Bool]` (list element validation
  remains `Int`/`Bool`/`Str` and nested lists, so `List[Option[Int]]` is
  rejected). `%T.COption = { i64, i64 }` (tag 0 `Some`, 1 `None`; payload
  `i64` or zero-extended `Bool`, `0` for `None`) is emitted only when used;
  conversion helpers normalize tags/payloads and are wired into extern calls,
  C exports, and wasm32 wrappers (flattened two `i64` params, 16-byte sret).
- Exit (measured 2026-12-26): resolver unit test
  `resolves_c_abi_scalar_options`; updated UI help text; snake->Rust,
  Rust->snake, and wasm32 `Option[Int]`/`Option[Bool]` `Some`/`None`
  roundtrips with regenerated snapshots (wasm now 19 exports); host
  `clang-19`: 78 compiler unit tests, 97 UI cases, 20 run cases, 35 oracle
  cases, 19 trace cases, 96 prove cases, plus all CLI suites.
- Canonical details/tests: `docs/decisions.md` D100. Deferred: `Option[Str]`,
  `Option[List[...]]`, `Result`/struct/enum ABI mappings, owned `Str` returns
  on the native Rust ABI, and the existing ABI/CI/WASM deferrals.

## M3.73 — Affine C-ABI `Option[Str]` mapping (D101) — complete

Goal: let optional strings cross the stable C ABI as an ownership-transferring
option without widening list elements, other options, or the native Rust ABI.

- `is_c_abi_type` accepts `Option[Str]` alongside `Option[Int]`/`Option[Bool]`;
  list elements still exclude options, and `Option[List[...]]`,
  `Option[Result[...]]`, aggregates, references, and native Rust ABI options
  remain `E0009`. `%T.COptionStr = type { i64, %T.CStr }` (tag 0 `Some`, 1
  `None`) is emitted only when used; extern arguments move the snake value and
  transfer/clone string buffers, returns transfer CStr buffers into owning
  snake strings, and C export wrappers take/return owned buffers. Native SysV
  declarations/wrappers use `sret`/`byval` for the 24-byte aggregate with
  entry-allocated call slots; wasm32 keeps flattened `(tag, ptr, len)`
  parameters and a 24-byte sret return.
- Exit (measured 2026-12-26): resolver unit test
  `resolves_c_abi_scalar_options`; updated UI help text; snake->Rust,
  Rust->snake, and wasm32 `Option[Str]` `Some`/`None`/literal roundtrips with
  regenerated snapshots (wasm now 22 exports); host `clang-19`: 78 compiler
  unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 96
  prove cases, plus all CLI suites; Clang 20/23 legs last re-measured after
  D099.
- Canonical details/tests: `docs/decisions.md` D101. Deferred:
  `Option[List[...]]`, nested options, `Result`/struct/enum ABI mappings,
  options on the native Rust ABI, owned `Str` returns on the native ABI, and
  the existing ABI/CI/WASM deferrals.

## M3.74 — Affine C-ABI `Option[List[T]]` mapping (D102) — complete

Goal: let optional lists of supported element types cross the stable C ABI
through the affine option model without widening list elements or the native
Rust ABI.

- `is_c_abi_type` accepts `Option[List[T]]` when `T` is a supported list
  element type; list elements still exclude options. `%T.COptionList = { i64,
  %T.CList }` (tag 0 `Some`, tag 1 `None`) is emitted only when used and
  reuses recursive D036/D095/D097 list ownership conversion. Native SysV uses
  `sret`/`byval` for this 24-byte aggregate with per-type call slots; wasm32
  keeps flattened `(tag, ptr, len)` parameters and a 24-byte sret return.
- Exit (measured 2026-12-26): resolver unit test
  `resolves_c_abi_scalar_options`; updated UI help text; snake->Rust,
  Rust->snake, and wasm32 `Option[List[Int]]`/`Option[List[Str]]`
  sum/double/echo/make/none/len roundtrips with regenerated snapshots (wasm
  now 26 exports); host `clang-19`: 78 compiler unit tests, 97 UI cases, 20
  run cases, 35 oracle cases, 19 trace cases, 96 prove cases, plus all CLI
  suites; Clang 20/23 legs last re-measured after D099.
- Canonical details/tests: `docs/decisions.md` D102. Deferred: nested options,
  `Result`/struct/enum ABI mappings, options on the native Rust ABI, owned
  `Str` returns on the native ABI, and the existing ABI/CI/WASM deferrals.

## M3.75 — Scalar C-ABI `Result[ok, err]` mapping (D103) — complete

Goal: let scalar fallible results cross the stable C ABI as a copy value with
both payloads visible, without widening list/option elements or the native
Rust ABI.

- `is_c_abi_type` accepts `Result[ok, err]` only when both payloads are `Int`
  or `Bool`; non-scalar payloads, `List[Result[...]]`, `Option[Result[...]]`,
  aggregates, references, and native Rust ABI `Result` remain `E0009`.
  `%T.CResult = { i64, i64 }` (tag 0 `Ok`, tag 1 `Err`, payload `i64` or
  normalized `Bool`) is emitted only when used. The type is copy, so no
  ownership/drop changes apply; native SysV passes it directly and wasm32
  flattens `(tag, payload)` parameters with a 16-byte sret return.
- Exit (measured 2026-12-26): resolver unit test
  `resolves_c_abi_scalar_results`; updated UI help text; snake->Rust,
  Rust->snake, and wasm32 `Result[Int, Int]`/`Result[Bool, Bool]`/
  `Result[Int, Bool]` roundtrips with regenerated snapshots (wasm now 29
  exports); host `clang-19`: 79 compiler unit tests, 97 UI cases, 20 run
  cases, 35 oracle cases, 19 trace cases, 96 prove cases, plus all CLI
  suites; Clang 20/23 legs last re-measured after D099.
- Canonical details/tests: `docs/decisions.md` D103. Deferred: non-scalar
  `Result` payloads, `Result` list/option elements, struct/enum ABI mappings,
  nested options, owned `Str` returns on the native ABI, and the existing
  ABI/CI/WASM deferrals.

## M3.76 — Affine C-ABI `Result[Str, Str]` mapping (D104) — complete

Goal: let string success/error results cross the stable C ABI with ownership
transfer, without adding heterogeneous payloads or widening list/option
elements or the native Rust ABI.

- `is_c_abi_type` accepts `Result[Str, Str]` in addition to D103's scalar
  `Result` payloads; mixed scalar/string payloads, `List[Result[...]]`,
  `Option[Result[...]]`, aggregates, references, and native Rust ABI `Result`
  remain `E0009`. `%T.CResultStr = { i64, %T.CStr }` (tag 0 `Ok`, tag 1 `Err`)
  is emitted only when used and follows the D101 affine string ownership
  model; native SysV uses `sret`/`byval` for the 24-byte aggregate, and wasm32
  flattens `(tag, ptr, len)` parameters with a 24-byte sret return.
- Exit (measured 2026-12-26): resolver unit test
  `resolves_c_abi_string_results`; updated UI help text; snake->Rust,
  Rust->snake, and wasm32 `Result[Str, Str]` len/wrap/empty/flip roundtrips
  with regenerated snapshots (wasm now 32 exports); host `clang-19`: 80
  compiler unit tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace
  cases, 96 prove cases, plus all CLI suites; Clang 20/23 legs last
  re-measured after D099.
- Canonical details/tests: `docs/decisions.md` D104. Deferred: mixed
  scalar/string payloads, `Result` list/option elements, struct/enum ABI
  mappings, nested options, owned `Str` returns on the native ABI, and the
  existing ABI/CI/WASM deferrals.

## M4 — Packaging and polish

- Package manifest and module/object caching (keep it simple; measure first).
- `fmt` (canonical formatter) once the grammar is stable.
- Explicit switch for stripping proven/runtime checks; never silent.
- Optional WASM target through the same textual IR and `wasm-ld-19`.
- CI matrix over Clang 19 and any newer packaged LLVM; IR tests are the gate.
- Performance baseline harness for check/compile/run latency (recorded
  numbers, not arbitrary assertions).

### M4.1 — Freestanding wasm32 exporter (D029) — complete

- `snake build <file> --library --target wasm32-unknown-unknown` (alias
  `wasm32`) emits a zero-import `.wasm` through the same textual LLVM IR and
  `clang-19`/`wasm-ld`: `export "C"` wrappers get `"wasm-export-name"` plus
  `@llvm.used` anchors, `memory` and `snake_alloc`/`snake_free`/
  `snake_runtime_finish` are exported, and `--target` is rejected unless
  `--library` is set (no standalone wasm exe/`run`, no WASI, no host imports).
- `snake emit <file> --emit=ll --library --target wasm32-unknown-unknown`
  prints the exact wasm IR snapshot; default build output is `<stem>.wasm`.
- New freestanding `#![no_std]` runtime `crates/runtime/src/wasm.rs`
  (bump heap from `@__heap_base` + `memory.grow`, live-allocation leak
  accounting, `unreachable` traps; `i64` runtime lengths matching IR
  declarations; `snake_print*` traps because there is no stdout). `build.rs`
  compiles it with `rustc --target wasm32-unknown-unknown -C panic=abort`
  (target must be installed; missing target fails the build with a hint).
- Validation: wasm target rejects `extern` declarations, `export "Rust"`, and
  modules without `export "C"` (exit 1 with explicit messages).
- Exit: `tests/wasm/host.mjs` (Node 22) instantiates the fixture with zero
  imports and checks scalar/`Str` C-ABI calls (BigInt `i64`, flattened CStr
  params, 16-byte sret `Str` returns), 1 MiB memory growth, leak check, and
  overflow trap; exact IR snapshot `tests/wasm/expected.ll`; usage/rejection
  errors tested; `examples/wasm_library.snake` + `examples/wasm_host.mjs` run.
  Measured 2026-12-25: 45 compiler unit tests, 5 `interop.rs`, 7 `m0.rs`, 3
  `rust_native.rs`, 2 `rust_to_snake.rs`, 3 `wasm.rs`, 1 oracle (16 cases), 1
  trace (4 cases), 1 prove (6 cases), 1 test-runner (2 cases); 22 UI cases, 4
  run cases. No performance timings are recorded.
- Deferred: WASI, standalone wasm exe/`@main`/stdout, host imports or JS glue,
  multi-value returns, SIMD/LTO/size tuning, native Rust ABI on wasm, and
  non-scalar/aggregate exports.

### M4.2 — Warm native executable cache + baseline (D030) — complete

- Blood-inspired warm executable cache for native `build`/`run` without
  `--link`: cache key = format version + emitted textual IR + resolved Clang
  path and `--version` + runtime identity + compile flags; atomic
  temp-file/rename entries under `$XDG_CACHE_HOME/snake` (or
  `$HOME/.cache/snake`), overridable with `SNAKE_CACHE_DIR` (empty = error),
  disabled with `SNAKE_CACHE=0`. `build` copies the cached executable to `-o`;
  `run` executes it directly on a hit. Linked/library/wasm/`--rust-crate`
  builds bypass the cache.
- Runtime identity is a build-time digest (`SNAKE_RUNTIME_DIGEST` from
  `crates/compiler/build.rs`) of the embedded runtime archive, avoiding hashing
  the 7.3 MB archive per lookup; an external `SNAKE_RUNTIME` is content-hashed.
- Baseline harness `crates/cli/tests/baseline.rs` (`#[ignore]`, no timing
  assertions) prints min/median/mean for `check`, `emit-ir`, cold/warm `build`,
  and cold/warm `run`; results are recorded in `docs/benchmarks.md`.
- Exit: `crates/cli/tests/cache.rs` (5 tests) uses a logging `clang-19` wrapper
  to verify hit/miss behavior, `SNAKE_CACHE=0`, source-change keys, empty
  `SNAKE_CACHE_DIR`, and `--link` bypass; measured 2026-12-25 warm
  `build`/`run` ~18 ms vs ~81 ms cold (min/median/mean in
  `docs/benchmarks.md`).
- Deferred: package manifests, incremental/module object caches, cache size
  eviction, cross-machine caches.

### M4.3 — Filtered test selection and listing (D031) — complete

- Blood-style `snake test <file> [-k <text>] [--list]` (options in any order)
  over existing `test "name":` blocks; no parser/HIR/MIR change. `-k` is a
  case-sensitive substring filter applied to running and listing; `--list`
  prints matching names one per line in declaration order without running and
  without a summary. A filter matching zero tests is exit 2 with
  `error: no tests match filter \`...\`` on stderr; without `-k`, zero-test
  files keep the old summary (exit 0). Summary counts and lines cover only
  selected tests. Usage errors (missing file/`-k` value, duplicate flags,
  unknown option, extra argument) exit 2. `--help` updated.
- Exit: `tests/runner.rs` covers listing, filtering (pass and fail fixtures,
  order, case sensitivity), no-match exit 2, and usage errors; `m0.rs` help
  check updated. Deferred: regex/glob matching, tags, seeds/replay/fuzz, and
  parallel test execution.

### M4.4 — Explicit check-stripping switch (D032) — complete

- `snake build/run/emit --strip-checks <proved|all>`: `proved` removes only
  lowered `ensures` `Check` statements whose proof-lite verdict is `proved`
  (matched by function and clause span); `all` removes all lowered
  contract/invariant/assert `Check` statements. `requires`, `unknown`/`failed`
  ensures, invariants, asserts (under `proved`), and arithmetic-overflow,
  bounds, and leak traps remain. Interpreter paths (`check`/`trace`/`test`)
  reject the flag and stay fully checked. Missing/unknown/duplicate modes exit
  2.
- Never silent: every use prints
  `note: --strip-checks=<mode> removed <N> runtime check(s)` to stderr (even
  when `N` is 0; N counts lowered MIR `Check` statements); `emit` keeps stdout
  pure IR. Default pipeline is unchanged (all existing goldens pass); stripped
  IR gets a distinct D030 cache key.
- Exit: `crates/cli/tests/strip.rs` (6 tests) + `tests/strip/` fixtures cover
  IR message removal, runtime behavior (assert stripped, requires/unknown
  ensures/bounds kept), `build` output, and usage-error matrix; `m0.rs` help
  check updated. Deferred: partial overflow/bounds stripping, per-function
  attributes, manifest/profile settings, and automatic proof-driven stripping.

### M4.5 — Minimal package manifest (D033) — complete

- `snake.toml` in the current directory with `[package] name = "..."`
  (ASCII letters/digits/`_`/`-`) and `entry = "..."` (relative path);
  dependency-free parser supporting `#` comments/blank lines and `\"`/`\\`
  escapes, rejecting unknown sections/keys, duplicates, malformed strings,
  invalid names, and missing fields with `error: snake.toml:<line>: ...`
  (exit 1).
- Omitted `<file>` resolves through `entry` for
  `check`/`build`/`run`/`trace`/`test`/`prove`/`emit` (including option-only
  invocations like `test -k`/`--list` and `build --library`). Explicit files
  ignore the manifest and keep `a.out`/`lib<stem>.a`/`<stem>.wasm`. Missing
  manifest+file is exit 2. With a manifest, default outputs are `<name>`,
  `lib<name>.a`, `<name>.wasm`, and the `--rust-crate` package stem; `-o`
  wins.
- Exit: `crates/cli/tests/manifest.rs` (5 tests) covers all seven commands
  (fmt added in M4.6), build/library/wasm default names, `-o`, explicit-file
  override of an invalid
  manifest, missing file/manifest usage errors for all commands, and a
  12-case invalid-manifest matrix; `m0.rs` help check updated.
- Deferred: dependencies/registry, workspaces, profiles/targets, upward
  discovery/CLI manifest flag, lockfiles, and module object caching (snake is
  still one translation unit per entry; D030 caches executables).

### M4.6 — Canonical formatter (D034) — complete

- `snake fmt [--check] [<file>]`: formats one file in place only when changed
  (silent on success); `--check` exits 1 with `error: \`<path>\` is not
  formatted; run \`snake fmt <path>\`` and never writes; invalid sources print
  the normal lexer/parser diagnostic, exit 1, and are untouched. `<file>`
  omitted resolves `snake.toml` `entry` (extends D033). Usage errors exit 2.
- Canonical line-oriented style: 4-space indentation from lexer block depth;
  spaces around binary operators/`=`/`->`; tight unary `-` and no spaces around
  `.`/`..`/index brackets; `, `/`: `; no space before call/decl `(`
  (`def f(x)`, `print(x)`); `not`/keyword spacing; canonical string escapes;
  comments preserved (trailing `  #...`, standalone at relative block depth);
  `#` inside strings not a comment; blank lines collapse to at most one;
  leading/trailing blanks removed; single trailing newline.
- Guarantees: idempotent and token-kind-stream preserving. Tests: 5 compiler
  unit tests + `crates/cli/tests/fmt.rs` (7 tests) including a sweep of every
  parseable `*.snake` fixture under `examples/`/`tests/` plus
  `PRELUDE_SOURCE`; `m0.rs` help updated (fmt removed from unimplemented).
- Deferred: line wrapping/reflow, import traversal/sorting, config files,
  comment reflow, format-on-build.

### M4.7 — Clang/LLVM CI matrix (D035) — complete

- `scripts/ci.sh [clang ...]`: `cargo fmt --all -- --check`, then
  `SNAKE_CLANG=<clang> cargo test --workspace` per executable with version
  banner and final summary; defaults to `clang-19`.
- `.github/workflows/ci.yml`: `ubuntu-24.04`, fail-fast-off matrix of Clang
  19/20/23 from `apt.llvm.org/noble` (`clang-<N>` + `lld-<N>`), Rust 1.96.0
  with `rustfmt` + `wasm32-unknown-unknown`, Node 22, running `scripts/ci.sh`.
  Workflow linted with `actionlint 1.7.7`; not executed on a GitHub remote
  from this local repository.
- All CLI test helpers now honor `SNAKE_CLANG` (unset = default `clang-19`);
  `cache.rs` wrapper delegates to the selected compiler. This makes each
  matrix leg run the IR snapshots and the rest of the suite under that Clang.
- Exit (measured 2026-12-25): host `clang-19` 19.1.7 green; Debian container
  with Rust 1.96.0 and `clang-20` 20.1.8 / `clang-23` 23.1.9 green via
  `./scripts/ci.sh clang-20 clang-23`; see `docs/ci-matrix.md`.
- Deferred: Windows/macOS, sanitizers, coverage, CI caches, aarch64, hosted
  GitHub execution.

### M4.8 — Repository development tool `snake-dev` (D105) — complete

- Std-only workspace member `crates/devtool` (`std` + `snake-compiler`, no
  third-party dependencies) providing `snake-dev refresh [--check]`,
  `counts [--check|--write]`, and `audit`; no public `snake` CLI flags.
- `refresh` regenerates exact snapshots from the compiler library (UI
  `expected.ll`/`expected.stderr`, Rust->snake, wasm, and native Rust ABI
  snapshots); `--check` reports stale paths without writing and exits 1.
- `counts` derives compiler unit tests, UI/run/oracle/trace/prove case counts,
  and wasm C exports; `--write` updates the marked block in
  `docs/handover.md` and `--check` fails when stale.
- `audit` checks decision heading format/body/unique contiguous ids (not file
  order, because D051/D052 were backfilled after D053), `DNNN` references,
  `D001–DNNN` ranges, `current DNNN suite` markers, diagnostic codes, fixture
  layout, snapshot presence, and counts freshness.
- Exit (measured 2026-12-26): 2 `snake-dev` unit tests and 4 integration tests
  pass; `snake-dev audit`, `counts --check`, and `refresh --check` are clean;
  host `clang-19` full gate green with 80 compiler unit tests, 97 UI cases, 20
  run cases, 35 oracle cases, 19 trace cases, 96 prove cases, plus all CLI
  suites; Clang 20/23 legs last re-measured after D099.
- Canonical details/tests: `docs/decisions.md` D105. Deferred: fixture
  scaffolding, automatic commit integration, rewriting historical decision
  order, public-CLI documentation checks, decisions.md error-code allowlist,
  and cross-checking test names/behaviors beyond snapshot refresh.

## Future goals — direction and roadmap (D106, D107, D108, D109, D110, D111, D112, D113, D114, D115, D116, D117, D118, D119, D120, D121, D122, D123)

Current state and D106 guardrails are recorded in `docs/decisions.md` D106;
the post-M4 direction review is D107; external surveys and LLVM backend
review are in `docs/research-notes.md` and `docs/meta-survey-*.md`. This is a
forward-looking roadmap: nothing below is authorized for implementation
until its own decision/slice records syntax, semantics, tests, and
measurements.

### Post-M4 priority order (D107)

1. **Typed textual LLVM IR substrate (completed as D108; no language
   change).**
   - Add an internal typed LLVM IR model/builder inside `snake-compiler`
     covering module, type, function, block, instruction, value, linkage,
     attributes, and constant forms, with a printer producing the existing
     textual IR. Keep MIR-to-backend lowering separate from text printing.
   - Add a Clang/LLVM version-and-feature gate validated across the existing
     Clang 19/20/23 matrix; encode target-specific features (native/wasm32)
     explicitly instead of scattering them through string emission.
   - Consolidate type/ABI classification and naming in one path per D106;
     remove duplicated C-ABI predicates as that path is touched.
   - Keep the single textual backend and external Clang driver. Do not add
     LLVM C API bindings, a JIT, or another backend.
   - Acceptance: existing IR snapshots stay semantically equivalent (only
     intentional formatting changes allowed with refreshed goldens); new
     unit tests cover the IR model/printer and version gate; full CI passes
     on clang-19/20/23; record compile-loop timing before/after; no public
     CLI change.
   - Status (D108): implemented in `llvm_ir/ir.rs` (model/printer),
     `llvm_ir.rs` (typed lowering), `abi.rs` (shared C/Rust ABI classes), and
     `llvm_version.rs` + `driver.rs` (Clang version/feature gate); goldens
     refreshed only for canonical empty-struct `{}` spelling; clang-19 local
     gate green and timings appended to `docs/benchmarks.md`; Clang 20/23
     legs still require the container matrix run.
2. **Named modules and separate compilation (implemented across D109/D110).**
   - Replace the one-translation-unit/flat-namespace import model with named
     modules/files, explicit visibility/import rules, stable symbol identity
     and mangling, and per-module linking/library behavior.
   - Add module object caching keyed by module dependencies, emitted IR,
     Clang/runtime identity, target, and flags; keep the existing executable
     cache behavior.
   - Settle namespace/import syntax, visibility rules, cross-module C/native
     ABI, symbol collisions, diagnostics, and compatibility with embedded
     prelude/imports. Do not start implementation without a recorded
     decision covering these and stage tests.
   - Status (D109): `module <name>` / file-stem module identity, `pub`
     visibility with non-transitive imports, per-module name/method scopes,
     program-global user type names, entry-module `main`/tests, program-global
     externs, stable `snake_fn_*`/length-prefixed mangled symbols in HIR/MIR/
     LLVM, UI diagnostics/IR snapshot, run fixture, and parser/formatter tests
     are implemented.
   - Status (D110): multi-module native executable `build`/`run` emit one
     scoped IR text per code-bearing module (`emit_module`/`emit_modules`)
     with cross-module declarations and entry-only `@main`, cache module
     objects as `obj-<digest>`, and cache/link executables as `exe-<digest>`
     under the D030 cache controls; editing one module reuses unchanged-module
     objects, and `--link` builds bypass both caches. Single-module programs,
     `emit`, libraries, wasm32, and generated Rust crates keep the
     whole-program path. Qualified module syntax, re-exports, and field
     visibility remain deferred.
3. **User-defined generics and monomorphization (D106; first slice
   implemented in D111; generic methods/associated functions in D122;
   explicit call-site type arguments in D123).**
   - Use the stable declaration/module identities and typed IR builder from
     steps 1–2 so monomorphization naming, cache keys, and cross-module
     linkage are not ad hoc.
   - Keep the D106 requirement list below; start with a decision and
     stage-appropriate tests before implementation.
   - Status (D111): top-level generic functions (`def f[T](...)`) with
     argument/expected-result inference, resolver-time monomorphization into
     concrete HIR, stable `<template_symbol>__<mangle>` instance symbols,
     16-depth/256-instance budgets, and no `Ty::Param` downstream are
     implemented; D122 adds generic instance methods and associated functions
     on concrete structs/enums with shared inference and monomorphization;
     D123 adds explicit call-site type arguments (`f[Int](...)`,
     `value.method[Int](...)`, `Type.name[Int](...)`) threaded through HIR
     calls into monomorphization. Generic structs/enums, generic operator
     methods, and traits/bounds remain deferred.
4. **Gated staged meta-programming (D107; Level 1 implemented in D113).**
   - Level 1 (implemented in D113): top-level pure compile-time constants
     (`const NAME: Type = expr`, scalar `Int`/`Bool`/`Str`, checked
     resolver-time evaluation, literal inlining into concrete HIR,
     `pub`/import visibility, cycle/overflow diagnostics `E0010`, HIR
     `ConstDef` metadata), plus prelude-as-source (`prelude.snake` via
     `include_str!`) and the repository-only `snake-dev outline <file>`
     command. No public `snake` CLI flag or macro rewriting was added.
   - Levels 2–4 (reflection/derive over declarations, typed quote/splice
     generating declarations, delimited syntax blocks) remain gated behind
     new decisions with a deterministic budgeted/capability-limited
     evaluator, typed syntax values with hygiene/provenance, inspectable
     expansions, content-addressed caching, and a measurement gate. No
     textual macro substitution, Rust proc-macro second dialect, or hidden
     codegen hook.
   - Keep `snake-dev` (D105) as repository automation; higher language-level
     meta features require a new explicit decision.
5. **Agent-facing context interface (deferred, measured).**
   - Outline/expansion inspection, machine-readable diagnostics, and
     context/delta interfaces from the surveys are candidates only after
     core compiler substrate work. Before adopting any token-compression,
     delta editing/CSG, rewrite algebra, or public context UI, measure total
     tokens (generation + context + correction), first-pass correctness, and
     repair cost on a documented corpus; record results in
     `docs/benchmarks.md` or a dated research note. No placeholders in
     `--help`.
6. **Acceleration track: vectorization/SIMD, execution parallelism, and GPU/Burn-style (D112 first slice; D114 SIMD vectors; D115 structured `parallel_map`; D116 vector indexing; D117 lane assignment places; D118 length/min/max; D119 vector print; D120 min/max and reverse; D121 parallel_map context).**
   - Keep the canonical pipeline and textual LLVM backend; acceleration is
     opt-in and never slows the default development loop (`-O0 -g` native,
     `-O0` wasm) or requires third-party workspace dependencies without a new
     decision.
   - **Stage 1 (implemented in D112):** central target/CPU/optimization
     profile (`crates/compiler/src/target.rs`), `--opt`/`--cpu` on
     `build`/`run` with per-target validation and cache-isolated flags, typed
     textual IR vector/lane primitives (`<N x T>`, lane ops, extract/insert),
     and measured dev-loop timings in `docs/benchmarks.md`.
   - **Stage 2 (implemented in D114; indexing in D116; lane assignment in D117; length/reductions in D118; printing in D119; min/max and reverse in D120):** first-class
     fixed-width `Vector[Int|Bool, N]` types/lane operations inspired by
     Blood's `simd<T, N>` notes, with `Copy` ownership, interpreter/oracle
     parity, proof-lite `unknown` behavior, exact IR snapshot coverage (reusing
     the D112 typed IR primitives and checked vector overflow intrinsics),
     opt-in target feature via the existing `--cpu` profile, and ABI rejection
     (`E0009`) until a future decision adds mappings. D116 adds read-only
     `v[i]` lane indexing lowered to the existing `VectorLane` path (bracket-
     span trap); D117 makes `v[i]` an assignment place (`v[i] = x`, compound,
     swap/parallel targets) through MIR `Place::Lane` and value
     load/modify/store lowering with the same bracket-span trap; D118 adds
     vector `len(v)`/`v.len()` and `reduce_min`/`reduce_max`; D119 adds
     `print(v)` with synchronized runtime formatting; D120 adds lane-wise Int
     `min`/`max` and `reverse()` lane-order swizzles. Floats, tensors, dynamic
     widths, slices/arbitrary swizzles, and automatic vectorization remain deferred.
   - **Stage 3 (first slice implemented in D115; wider surface gated):**
     structured `parallel_map(worker, count) -> List[Int]` with top-level
     `(Int) -> Int` workers, no shared mutable state or captures, disjoint
     result slots, deterministic interpreter/wasm execution, native bounded
     pthread workers, synchronized runtime printing/allocation, and a
     deterministic `parallel_map count out of range` trap. D121 adds the
     additive `parallel_map(worker, count, context)` form over top-level
     `(Int, Int) -> Int` workers with an immutable `Int` context evaluated
     left-to-right before the count-range trap. Shared-memory/
     atomics/synchronization language surfaces, spawn/join handles, channels/
     cancellation, wasm threads, and other execution-parallelism extensions
     remain behind later decisions; default programs stay single-threaded.
   - **Stage 4 (later gated track):** GPU/Burn-style acceleration through a
     recorded external runtime/FFI or explicit backend decision; no float/
     tensor/device syntax or third-party GPU dependency is implied by D112.
   - Measure before setting budgets or claiming speedups; preserve exact
     default IR snapshots, ownership rules, and honest proof/interpreter
     reporting at every stage.

### User-defined generics and monomorphization (D106)

Goal: replace the hard-coded `List[T]`/`Option[T]`/`Result[T, E]` special
cases with user-declared generic structs/enums/functions/methods and
monomorphization, while preserving the existing ownership, operator,
interpreter, proof-lite, and ABI guarantees.

Before implementation, record a new decision covering:

- declaration syntax and where type parameters are allowed (structs, enums,
  functions, methods, associated functions), including recursive generic
  types and infinite-size rejection;
- trait/bound policy (traits remain out of scope unless explicitly decided);
- monomorphization strategy, naming in HIR/MIR/LLVM, recursion/depth limits,
  and diagnostics for unsatisfiable or infinite instantiation;
- move/copy/drop/borrow and operator/method dispatch behavior after type
  substitution, plus inference for generic constructors/calls;
- interpreter and proof-lite behavior for monomorphized or symbolic generic
  types;
- C/native ABI rules: concrete monomorphized signatures only or explicit
  rejection, never silent widening;
- tests at each stage (resolver units, UI diagnostics, run/oracle/trace, IR
  snapshots, proof-lite, ABI rejection/acceptance).

First slice (D111) implements only top-level generic functions and
monomorphization, with concrete HIR for all downstream stages; D122 adds
generic instance methods and associated functions on concrete structs/enums;
D123 adds explicit call-site type arguments. The remaining items above stay
open for later decisions.

### Language-level meta-programming (D107 direction; Level 1 D113)

Level 1 pure compile-time constants are implemented in D113 (`const`/`pub
const` over scalar `Int`/`Bool`/`Str`, pure checked expressions with
constant references, resolver-time literal inlining, and `E0010`); the
prelude is now a source file embedded with `include_str!`, and `snake-dev
outline <file>` provides repository-side source outlines. Higher levels
(typed reflection/derive, quote/splice expansion, and delimited syntax
blocks) remain gated future work requiring a new explicit decision and the
D107 evaluator/hygiene/budget/capability/expansion-inspection/measurement
prerequisites. No hidden source rewriting or macro-like codegen hooks are
added to normal language features. Repository automation stays in
`snake-dev` (D105).

### Forward-engineering guardrails while doing current work (D106, D107)

- **Centralize type/ABI classification.** Prefer shared `Ty` helpers or one
  classification table over new scattered `match`es on `List`/`Option`/
  `Result`; when touching the ABI path, consolidate the duplicated predicates
  in `resolve.rs`/`llvm_ir.rs` first so a future type-variable/substitution
  visitor has one place to extend.
- **Reuse generic recursion helpers.** Display, copy/affine, type traversal,
  and element/payload classification should stay helper-based so user
  generics can reuse them.
- **Keep stage boundaries.** Generic-shaped syntax is parser/AST; semantics
  are resolver/HIR; LLVM/interpreter/proof-lite consume concrete typed forms.
  MIR-to-backend lowering and LLVM text printing should not collapse into one
  string-building pass as the typed IR layer is introduced.
- **Lock diagnostics with fixtures.** Add a UI/resolver fixture for generic
  rejection and arity messages before or with the next type-system slice.
- **Use repository tooling.** Regenerate snapshots/counts with `snake-dev` and
  keep `snake-dev audit` green; no ad hoc rewriting scripts.
- **Measure before surface changes.** Do not adopt token compression,
  delta-editing, rewrite rules, or new public context interfaces from the
  surveys without measured task/token evidence and a recorded decision.
- **Keep acceleration policy centralized.** Target/CPU/optimization flags
  belong in `target.rs`/the driver, not scattered in CLI or lowering code; new
  SIMD/lowering work must extend the typed IR model and preserve default
  snapshots and cache-key isolation.

## Cross-cutting testing rules

- **UI tests:** each case directory has one source file plus expected
  diagnostics/IR snapshot; expected records carry a stable diagnostic code.
- **Run tests:** compile natively, execute, compare stdout, stderr, exit code.
- **Oracle tests:** run interpreter and native, compare observable behavior
  including error kind and source line.
- **Fuzz/no-panic:** parser/checker takes arbitrary bytes without panicking.
- **Budget:** record timings against a saved baseline before setting budgets.

## First session checklist

- [x] Read `docs/handover.md`, `docs/design.md`, `docs/plan.md`.
- [x] Confirm `clang-19 --version` and `rustc --version` on the host.
- [x] Probe the staticlib link command with a tiny generated `.ll` before
      building the full driver.
- [x] Implement M0 in the order in the checklist.
- [x] Run the M0 exit commands and commit.
