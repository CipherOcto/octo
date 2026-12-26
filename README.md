# snake (working name)

A fresh Python-ish systems language prototype: static typing with local
inference, move semantics without surface lifetimes, explicit contracts with
proof-lite verdicts, a single LLVM native backend driven by textual IR, and
Rust interop in both directions: a stable C ABI and a pinned native Rust ABI
that can emit/consume native Rust functions and generated Rust crates. The
compiler bootstrap is Rust.

Working name and file extension (`.snake`) are placeholders and can change
cheaply before the language stabilizes.

## Status

**M3 contracts and proof-lite is complete**, and the post-M3 **Rust interop
slices** (C ABI and pinned native Rust ABI, both directions) are implemented,
on top of the M0/M1/M2 core:
`struct`/`enum`/`match`, prelude `Option[T]`/`Result[T, E]`, owned `Str` and
`List[T]` with runtime allocation/free and leak checking, move-by-default with
explicit `.clone()`, `ref`/`mut ref` parameters with a borrow checker,
deterministic drops, list bounds/arithmetic traps, `requires`/`ensures`
runtime checks with clause text and source locations, loop `invariant`
runtime checks, `assert`, deterministic `test "name":` blocks
(`snake test`), relative imports with an embedded snake prelude
(`import prelude`), in-tree proof-lite verdicts (`snake prove`:
`proved`/`failed`/`unknown`), a MIR trace/oracle interpreter (`snake trace`),
`extern "C":` declarations linked to Rust `cdylib` bridges with `--link
<library>`, and `export "C"` functions built as library-mode static archives
for Rust `std` hosts with a host-compatible runtime archive (D016–D024);
plus a pinned native Rust ABI (`export "Rust"` / `extern "Rust"`) and
generated native Rust crates (`snake build --rust-crate`, D026–D028), and a
freestanding zero-import wasm32 library exporter (`--target
wasm32-unknown-unknown`, D029), plus a Blood-inspired warm native executable
cache for `build`/`run` and a measured performance baseline (D030; see
[docs/benchmarks.md](docs/benchmarks.md)), Blood-inspired test selection
(`snake test -k <text>` / `--list`, D031), an explicit non-silent
`--strip-checks <proved|all>` switch (D032), a minimal `snake.toml` package
manifest (`name`/`entry`, D033), a canonical formatter (`snake fmt`, D034),
the Clang/LLVM CI matrix (`scripts/ci.sh`, `.github/workflows/ci.yml`, D035),
C-ABI list transfers (`List[Int]`/`List[Bool]` D036, `List[Str]` D095, nested
lists D097), scalar `Option[Int]`/`Option[Bool]` transfers (D100), and affine
`Option[Str]` transfers (D101), affine `Option[List[T]]` transfers (D102),
scalar `Result[ok, err]` transfers (D103), affine `Result[Str, Str]`
transfers (D104), and repository development helpers (`snake-dev`, D105),
struct
methods (`def Type.method(self: ...)`, D037), field/list-element place
assignment (`p.x = v`, `xs[i] = v`, `self.x = v`, D038), compound
assignment (`+=`, `-=`, `*=`, `/=`, `%=`, D039), enum methods (D040),
associated functions (`def Type.name(args...)`, D041), swap statements
(`a, b = b, a`, D042), multi-target parallel assignment
(`p1, p2 = e1, e2`, D043), operator overloading via `op_*` methods (D044),
reverse operator dispatch via `op_r*` methods with automatic `!=` from
`op_eq` (D045), in-place compound-assignment operator methods `op_iadd`/
`op_isub`/`op_imul`/`op_idiv`/`op_imod` (D046), and compound-assignment
binary operator method fallback (D047), proof-lite modeling of whole-local
built-in compound assignment and swap (D048), proof-lite modeling of
whole-local parallel assignment (D049), and boolean operator overloading via
`op_and`/`op_or` (D050), and proof-lite range-`for` invariant modeling
(D051), proof-lite `for ... in list` invariants/list lengths (D052),
reverse boolean operator methods `op_rand`/`op_ror` (D053), proof-lite
`match` modeling (D054), proof-lite struct/field-place modeling (D055), and
proof-lite field targets for swap/parallel assignment (D056), and proof-lite
list element values for constant-index reads (D057), and proof-lite
list-element places for constant-index updates (D058), and proof-lite
`.clone()` evaluation (D059), and proof-lite string lengths/concatenation
(D060), and proof-lite parameter-list element reads (D061), and proof-lite string literal
contents/equality (D062), and proof-lite parameter-list element writes (D063), and proof-lite enum/`Option`/`Result`
parameter-list elements (D064), proof-lite struct parameter-list elements
(D065), proof-lite division/modulo by constant `±1` (D066), proof-lite
non-negative length axioms (D067), and proof-lite tagged universal length
non-negativity (D068), proof-lite nested struct-element fields (D069), and
proof-lite field-list elements (D070), and the proof-lite field-path
encoding fix (D071), proof-lite nested-list elements and depth paths
(D072/D073), a front-end no-panic corpus test (D074), and proof-lite
unified mixed struct/list path symbols (D075), and proof-lite constant-index
bounds assumptions (D076), and proof-lite constant-divisor `/`/`%` modeling
(D077), proof-lite integer inequality tightening (D078), and reverse binary
operator fallback for compound assignment on built-in local targets (D079),
proof-lite string content origins for unknown-content equality (D080),
proof-lite flattened string concatenation origins (D081), proof-lite
length-aware unknown-content string equality (D082), and deterministic
symmetric opaque string predicates (D083), short-circuit reverse boolean
operator calls (D084), proof-lite literal-content conflict axioms for string
origins (D085), proof-lite string-origin equality congruence/transitivity
(D086), short-circuit reverse boolean calls with ref-Bool operands (D087),
proof-lite literal prefix/suffix string-origin cancellation (D088), and
proof-lite exact empty-string equality by length (D089), proof-lite
non-literal origin-piece cancellation (D090), proof-lite empty-string
equality after origin cancellation (D091), proof-lite concatenation
congruence and targeted concat transitivity (D092), proof-lite
transitivity through tracked concatenation origins (D093), proof-lite
boolean unit propagation before DNF (D094), C-ABI `List[Str]` ownership
transfer (D095), proof-lite DNF linear-feasibility pruning (D096), and
recursive C-ABI nested list ownership transfer (D097), and proof-lite
string-origin boundary conflicts (D098), and proof-lite bounded DPLL fallback
on the cube cap (D099), scalar C-ABI `Option[Int]`/`Option[Bool]` mapping
(D100), affine C-ABI `Option[Str]` mapping (D101), affine C-ABI
`Option[List[T]]` mapping (D102), scalar C-ABI `Result[ok, err]` mapping
(D103), affine C-ABI `Result[Str, Str]` mapping (D104), and repository
development helpers `snake-dev` (D105).
M4 packaging and polish is complete; deferred work is
tracked in
[docs/plan.md](docs/plan.md) and [docs/handover.md](docs/handover.md).

Measured on the current host (2026-12-26): `cargo test --workspace` passes
(114 compiler unit tests, 2 `snake-dev` unit tests, 6 `snake-dev` integration
tests, 6 `accel.rs` tests, 5 `interop.rs` tests, 2 `rust_to_snake.rs` tests,
3 `rust_native.rs` tests, 3 `wasm.rs` tests, 5 CLI `cache.rs` tests, 2 CLI
`modules.rs` tests, 6 CLI `strip.rs` tests, 5 CLI `manifest.rs` tests, 7 CLI
`fmt.rs` tests, 7 CLI `m0.rs` integration tests, 2 CLI `parallel.rs` tests,
1 oracle suite test over 53 cases, 1 trace suite test over 26 cases, 1 prove
suite test over 102 cases, 5 test-runner tests over 2 golden cases plus
`--list`/`-k`/no-match/usage coverage); `cargo fmt --all -- --check` is clean.
Fixtures: 139 UI cases, 40 run cases, 53 oracle cases, native snake->Rust
interop goldens (including the two-bridge fixture), Rust->snake host + library
IR fixtures, native Rust ABI fixtures, and freestanding wasm fixtures with a
Node 22 host (`tests/wasm/`, 32 C exports including D101 `Option[Str]`, D102
`Option[List[T]]`, D103 scalar `Result`, and D104 `Result[Str, Str]` checks).
Baseline
timings are recorded in [docs/benchmarks.md](docs/benchmarks.md); warm
`build`/`run` on `examples/fib.snake` measured ~18 ms vs ~81 ms cold (9
samples, debug binary). The Clang/LLVM matrix (`./scripts/ci.sh <clang>...`)
was measured green with Clang 19.1.7, 20.1.8, and 23.1.9 on the Ubuntu 20.04
host, re-measured after D117 (see
[docs/ci-matrix.md](docs/ci-matrix.md)).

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

`snake run` compiles a native executable through LLVM IR + Clang and runs it;
`snake trace` runs the same lowered MIR in the interpreter (stdout is program
output, stderr is trace events plus any trap line); `snake prove` reports
honest `proved`/`failed`/`unknown` verdicts for `ensures` clauses in the
bounded linear `Int`/`Bool` fragment (exit 1 if anything is `failed`);
`snake test` runs `test "name":` blocks deterministically on the interpreter;
`-k <text>` filters by case-sensitive name substring and `--list` prints
matching names in declaration order (a filter matching nothing exits 2);
`build`/`run`/`emit` accept `--strip-checks <proved|all>` to explicitly remove
runtime contract/assert checks (never silent: a stderr note reports the
removed count; `proved` removes only proof-lite-proved `ensures` checks, `all`
removes every contract/invariant/assert check, and overflow/bounds/leak traps
always stay; interpreter commands stay fully checked); when `<file>` is
omitted, `check`/`build`/`run`/`trace`/`test`/`prove`/`emit`/`fmt` read
`entry` (and `name` for default build outputs) from `snake.toml` in the
current directory (strict `[package] name`/`entry` format, `#` comments
allowed, explicit files ignore the manifest); `snake fmt [--check] [<file>]`
rewrites a file in place only when changed (silent), validates with the real
lexer/parser, preserves comments/strings and the token stream, is idempotent,
and `--check` exits 1 without writing when unformatted;
`check` and `build` are silent on success. `print` appends a newline.
`extern "C":`/`extern "Rust":` declare bodyless foreign functions and
`export "C" def ...:`/`export "Rust" def ...:` mark snake functions for
export; `build`/`run` accept repeatable
`--link <library>` entries. The narrow C ABI bridge supports `Int`, `Bool`,
`Str` (borrowed parameters and caller-owned returns), `List[Int]`/`List[Bool]`
(ownership-transferring `{ptr, len}` buffers in both directions, freed with
`snake_free`; `Int` elements are `i64`, `Bool` elements one byte `0`/`1`),
`List[Str]` (D095: `{ptr, len}` of `{ptr, len}` string elements where both
the element array and each string buffer transfer ownership and are freed with
`snake_free`), recursively nested lists of those types (D097: each nested
`%T.CList` element owns its array and element ownership transfers at every
level), scalar `Option[Int]`/`Option[Bool]` (D100: `%T.COption { i64, i64 }`
with tag 0 `Some`/tag 1 `None` and an `i64` payload, a copy value), and affine
`Option[Str]` (D101: `%T.COptionStr { i64, %T.CStr }` with string ownership
transfer and non-owned clones), affine `Option[List[T]]` (D102:
`%T.COptionList { i64, %T.CList }` over supported list element types with
recursive ownership transfer), scalar `Result[ok, err]` (D103:
`%T.CResult { i64, i64 }` with tag 0 `Ok`/tag 1 `Err` and `Int`/`Bool`
payloads, a copy value), and affine `Result[Str, Str]` (D104:
`%T.CResultStr { i64, %T.CStr }` with active-variant string ownership
transfer and inactive-payload normalization). Other aggregates, nested
options, mixed/non-scalar `Result` payloads, references,
and callbacks stay out of the bridge; the native Rust ABI still supports only `Int`, `Bool`, and borrowed
`Str` parameters with `Int`/`Bool` returns. For snake -> Rust,
normal Rust crates are wrapped as `cdylib` libraries with `extern "C"` exports
and `Str` returns are allocated with `snake_alloc` (linked executables export
only the snake runtime C ABI to shared libraries, not snake internals); for Rust -> snake,
`build --library` emits a snake-only static archive (snake internals are
LLVM `internal`, no `@main`), `runtime --host -o <path>` writes the
host-compatible runtime archive without Rust panic/unwind symbols, and the
Rust host links libraries first and that runtime once. Exported `Str` returns
from snake are owned and freed by the host with `snake_free`; call
`snake_runtime_finish` afterwards to check for leaks. The native Rust ABI
(`export "Rust"`/`extern "Rust"`) uses Rust's calling convention with plain
Rust types (`i64`, `bool`, borrowed `&str`, and `Int`/`Bool`/`()` returns), is
pinned to the measured Rust 1.96.0 x86-64 Linux profile, rejects owned `Str`
returns, and `snake build <file> --rust-crate <dir>` generates a native Rust
crate you can add as a Cargo path dependency (no `extern "C"` or `#[repr(C)]`
shim). Native execution is authoritative for extern calls; `trace`/`test`
report them as unavailable in the interpreter.

`--target wasm32-unknown-unknown` (alias `wasm32`) with `--library` emits a
freestanding, zero-import WebAssembly module from the same textual LLVM IR via
`clang-19`/`wasm-ld`: every `export "C"` function is exported (with the wasm32
C ABI: `Int` = `i64`/JS BigInt, `Bool` = `i32`, `Str` params flattened to
`(ptr i32, len i64)`, `Str` returns via a 16-byte sret out buffer), along with
`memory`, `snake_alloc`, `snake_free`, and `snake_runtime_finish`. Default
output is `<stem>.wasm`. The freestanding runtime uses a bump heap from
`@__heap_base` + `memory.grow` and `unreachable` traps: there is no stdout
(`snake_print*` traps), no WASI, no host imports (`extern` declarations,
`export "Rust"`, and export-free modules are rejected for this target), and no
standalone wasm executable/`run` yet. Building requires the
`wasm32-unknown-unknown` Rust target; Node 22 is used by the tests/examples.

M3 semantics in brief: `/` and `%` truncate toward zero (`-7 / 2 == -3`),
comparisons do not chain (use `and`), `Str` concatenation uses `+`, and
overflows, division-by-zero, list bounds, contract/invariant, and assertion
failures abort with `path:line:col: runtime error: <description>` (contract
lines include the clause text and function name). Affine values (`Str`,
`List`, structs/enums containing owners) move on assignment/return/argument
passing; use `.clone()` on a place or pass a variable to a `ref`/`mut ref`
parameter. Function parameters bind references with `x: ref T` or
`x: mut ref T`, and calls pass the variable directly. Struct and enum methods are
declared top-level as `def Type.method(self: Type | ref Type | mut ref Type,
...):` and called as `value.method(...)`; they desugar to ordinary function
calls with the receiver first (D037, D040). A dotted `def Type.name(args...)`
with no leading `self` declares an associated function on a struct or enum,
called as `Type.name(args)` and desugared to an ordinary function call with no
receiver (D041). Place assignment targets field and
list-element chains rooted in a local or reference parameter (`p.x = v`,
`xs[i] = v`, `b.nums[1] = v`, `self.x = v`); the RHS is evaluated before
target index expressions, old affine values are dropped before the new value
is stored, and assigning through an immutable reference, a borrowed root, or
a moved root is rejected (D038). Compound assignment (`+=`, `-=`, `*=`,
`/=`, `%=`) reads and writes the same local/place targets (`Int` all five,
`Str` `+=`), evaluates the RHS before target index expressions with a single
index evaluation, drops the old affine value after computing the new one, and
reads RHS operands non-moving (D039). Swap statements accept exactly
`place1, place2 = place2, place1` on locals and place chains with equal types;
each place is evaluated once and values exchange without drops or move-state
changes (D042). Multi-target parallel assignment
(`p1, p2, ... = e1, e2, ...`) evaluates all RHS expressions into hidden
temporaries before target indices and stores left-to-right with ordinary
drop/move semantics; the reversed two-place form stays swap, and tuple
destructuring is unsupported (D043). User structs/enums overload `+ - * / % ==
!= < <= > >=` and unary `-`/`not` through ordinary instance methods named
`op_add`, `op_sub`, `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`,
`op_le`, `op_gt`, `op_ge`, `op_neg`, and `op_not`; dispatch applies only when
the left/unary operand is a user type and built-in rules never dispatch, and
comparison methods must return `Bool` (D044). Reverse methods `op_radd`,
`op_rsub`, `op_rmul`, `op_rdiv`, `op_rmod`, `op_req`, `op_rne`, `op_rlt`,
`op_rle`, `op_rgt`, and `op_rge` dispatch on a user right operand after
built-in/forward dispatch, preserving left-before-right evaluation order, and
a missing `!=` negates `op_eq`/`op_req` unless an explicit `op_ne`/`op_rne`
exists (D045). User struct/enum targets of `+=`, `-=`, `*=`, `/=`, `%=`
dispatch to in-place `op_iadd`, `op_isub`, `op_imul`, `op_idiv`, `op_imod`
methods taking `self: mut ref T` and returning `None`; targets must be
variables and built-in compound rules stay unchanged (D046). When no `op_i*`
method exists, `target op= value` falls back to D044/D045 binary operator
dispatch and assigns the result back to the variable target when it matches
the target type (D047). Proof-lite models whole-local built-in compound
assignment (`+=`, `-=`, `*=`) and whole-local swap in its linear fragment,
models whole-local parallel assignment against the pre-statement environment,
and treats field/list targets and out-of-fragment values as `unknown`
(D048/D049). Boolean `and`/`or` overload through `op_and`/`op_or` (2 params,
`Bool` return) and reverse `op_rand`/`op_ror` on a user right operand
(`Bool and value`) short-circuit on a `Bool` left operand (value, `ref`, or
`mut ref`) through HIR `ShortCircuitReverseCall` (D053, D084, D087); forward
overloaded `and`/`or` remain
eager ordinary calls (D050), and built-in Bool rules stay short-circuiting.
Files are modules (`module <name>` or the file stem), and relative imports
bring only direct `pub` declarations (non-transitively, with stable mangled
symbols for non-entry modules); `import prelude` loads the embedded snake
prelude module. Multi-module native executables compile and cache one object
per code-bearing module (D110). Top-level generic functions
(`def f[T](...)`) infer type arguments from values/references and expected
results and are monomorphized into concrete functions with stable
`<template_symbol>__<mangle>` symbols (D111), generic instance methods and
associated functions on concrete structs/enums are implemented in D122, and
explicit call-site type arguments (`f[Int](...)`, `value.method[Int](...)`,
`Type.name[Int](...)`) are implemented in D123 (generic operator methods,
generic structs/enums, and traits remain deferred). D112 adds an acceleration substrate: `build`/`run`
accept opt-in `--opt <0|1|2|3|s|z>` and `--cpu <generic|native|x86-64-v2|v3|v4|wasm-simd128>`
profiles (defaults stay `-O0 -g` native and `-O0` wasm, with profile flags
isolated in cache keys), and the typed textual LLVM IR model gains vector
types and lane instructions as the SIMD foundation. D114 adds language-level
fixed-width SIMD vectors (`Vector[Int|Bool, N]` with `1 <= N <= 16`,
expected-type list literals and `Vector.splat`, `lane`/`with_lane`, masks with
`any`/`all`/`select`, checked lane-wise operators and `reduce_add`, interpreter
parity, proof-lite `unknown`, and rejected ABI signatures); later execution
parallelism and GPU/Burn-style features remain staged behind later decisions.
D116 adds read-only vector lane indexing (`v[i]`, equivalent to `v.lane(i)`
with a bracket-span bounds trap); D117 makes `v[i]` an assignment place
(`v[i] = x`, `v[i] += x`, and lane swap/parallel targets) through a new
`Place::Lane` MIR place with the same bracket-span bounds trap and value
read-modify-write lowering. D118 adds vector length (`len(v)`/`v.len()`) and
integer reductions `reduce_min`/`reduce_max`. D119 adds synchronized vector
printing (`print(v)` in `[lane, ...]` form). D120 adds lane-wise vector
`min`/`max` and the `reverse()` lane-order swizzle. D121 adds an optional
immutable `Int` context argument to `parallel_map(worker, count, context)`
with `(Int, Int) -> Int` workers. D122 adds generic instance methods and
associated functions on concrete user structs/enums, monomorphized through
the D111 instance pipeline. D123 adds explicit call-site type arguments for
generic functions, methods, and associated functions, including calls whose
type parameter is not inferable from arguments or result.
D115 adds the structured `parallel_map(worker, count) -> List[Int]` builtin:
workers are top-level `(Int) -> Int` functions with no shared mutable state,
results are ordered by index, native execution uses bounded pthread workers
with synchronized runtime printing/allocation, and interpreter/wasm32 execute
the loop sequentially. Full decisions are in
[docs/decisions.md](docs/decisions.md).

## Start here

1. [AGENTS.md](AGENTS.md) — rules and invariants for agent sessions.
2. [docs/handover.md](docs/handover.md) — current state, pitfalls, and
   post-M4 directions.
3. [docs/design.md](docs/design.md) — language, pipeline, toolchain, and
   deliberate non-goals.
4. [docs/decisions.md](docs/decisions.md) — decision audit trail (D001–D123).
5. [docs/plan.md](docs/plan.md) — milestones with exit criteria.
6. [docs/research-notes.md](docs/research-notes.md) — what was learned from the
   Blood, Rattle, Ahsare, and Rust sibling exploration that shaped the design.
7. [docs/benchmarks.md](docs/benchmarks.md) — recorded development-loop timings
   with host, date, and reproduce command.

## Repository layout (M3 + Rust interop + wasm32 library target)

- `crates/compiler` — lexer, parser, AST, source-table import loader,
  resolver + types, typed HIR, borrow checker, owner lowering, structured MIR
  with contract `Check` statements, shared trap formatting, proof-lite
  (`prove.rs`), canonical formatter (`formatter.rs`), LLVM IR text emitter,
  Clang driver, MIR interpreter.
  `build.rs` compiles and embeds the native runtime archives and the
  freestanding `wasm32-unknown-unknown` runtime object (`crates/runtime/src/wasm.rs`,
  requiring the `wasm32-unknown-unknown` rustup target).
- `crates/runtime` — `#![no_std]` Rust runtime with C ABI (`snake_print`,
  `snake_print_int`, `snake_print_bool`, `snake_str_concat`, `snake_str_eq`,
  `snake_str_clone`, `snake_alloc`, `snake_free`, `snake_runtime_finish`,
  `snake_abort`); shared `runtime_core.rs`, full `lib.rs` (panic handler +
  `rust_eh_personality` shim), host-compatible `host.rs`, and freestanding
  `wasm.rs` (bump heap from `@__heap_base` + `memory.grow`, leak counter,
  `unreachable` traps, `i64` lengths matching the IR C ABI, `snake_print*`
  traps).
- `crates/cli` — the `snake` binary (`check`, `build`, `run`, `trace`,
  `test`, `prove`, `emit --emit=ll`, `runtime --host`; `--library` on
  `build`/`emit`; `--target wasm32-unknown-unknown` on `build`/`emit`) and
  integration test harnesses (`m0.rs`, `cache.rs`, `modules.rs`, `baseline.rs`,
  `strip.rs`, `manifest.rs`, `fmt.rs`, `interop.rs`, `rust_to_snake.rs`,
  `rust_native.rs`, `wasm.rs`, `oracle.rs`, `trace.rs`, `prove.rs`,
  `runner.rs`).
  `src/manifest.rs` is the dependency-free `snake.toml` parser;
  `crates/compiler/src/formatter.rs` is the canonical token-line formatter.
- `examples/hello.snake`, `examples/fib.snake`, `examples/rust_interop.snake`,
  `examples/rust_bridge/` (standalone Cargo `cdylib` ABI shim),
  `examples/rust_library.snake`, `examples/rust_host.rs` (standalone Rust
  `std` host), `examples/rust_native_library.snake`,
  `examples/rust_native_host/`, `examples/rust_native_bridge/`,
  `examples/rust_native_interop.snake`, `examples/wasm_library.snake` +
  `examples/wasm_host.mjs`, `tests/run/`, `tests/ui/`, `tests/interop/`,
  `tests/rust_to_snake/`, `tests/rust_native/`, `tests/wasm/`,
  `tests/oracle/`, `tests/trace/`, `tests/prove/`, `tests/test/` — fixtures
  and golden tests.
- `scripts/ci.sh` — local CI gate: `cargo fmt --all -- --check`, then
  `SNAKE_CLANG=<clang> cargo test --workspace` per requested Clang (default
  `clang-19`); `.github/workflows/ci.yml` runs the same gate in a Clang
  19/20/23 Ubuntu 24.04 matrix (all test helpers honor `SNAKE_CLANG`).
- `docs/` — handover, design, plan, decision log, research notes, benchmark
  baseline, CI matrix evidence (`docs/ci-matrix.md`).

## Host toolchain

- Rust 1.96.0 (`rustc`, `cargo`) with the `wasm32-unknown-unknown` target
  installed (required by the compiler build for the freestanding wasm runtime)
- Clang 19: `/usr/bin/clang-19` (LLVM 19 tools under `/usr/lib/llvm-19/bin`);
  override with `SNAKE_CLANG`; clang drives `wasm-ld` for the wasm target.
  Matrix legs measured green with Clang 19.1.7, 20.1.8, and 23.1.9.
- Native executable cache: enabled by default under
  `$XDG_CACHE_HOME/snake` or `$HOME/.cache/snake`; caches executables
  (`exe-*`) and multi-module objects (`obj-*`); `SNAKE_CACHE=0` disables,
  `SNAKE_CACHE_DIR` overrides the directory
- Node 22 (22.22.3 on the current host) for the wasm host tests/examples
- Linux x86-64; default `clang` on this host is 10 and must not be used.
- No Bazel, no sudo assumption.
