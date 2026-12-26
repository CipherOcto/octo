# Handover

Date: 2026-12-26
Repo: `/mnt/kingston/projects/tools/snake`
State: **M0, M1, M2, M3, and M4 complete and green, plus bidirectional
post-M3 Rust interop slices (C ABI D016–D025 and pinned native Rust ABI
D026–D028), a freestanding wasm32 exporter slice (D029), M4.2 warm native
executable cache + measured baseline (D030), M4.3 filtered test
selection/listing (D031), M4.4 explicit check stripping (D032), M4.5 the
minimal snake.toml manifest (D033), M4.6 the canonical formatter (D034),
M4.7 the Clang/LLVM CI matrix (D035), post-M4 M3.8 C-ABI scalar lists
(`List[Int]`/`List[Bool]`, D036), M3.9 struct methods (D037), M3.10
field/list-element place assignment (D038), M3.11 compound assignment
(D039), M3.12 enum methods (D040), M3.13 associated functions (D041), M3.14
swap statements (D042), M3.15 multi-target parallel assignment (D043), and
M3.16 operator overloading (D044), M3.17 reverse operator dispatch plus
automatic `!=` (D045), M3.18 in-place compound-assignment operator methods
(D046), M3.19 compound-assignment binary operator fallback (D047), and
M3.20 proof-lite whole-local compound assignment and swap modeling (D048),
M3.21 proof-lite whole-local parallel-assignment modeling (D049), and M3.22
boolean operator overloading (D050), and M3.23 proof-lite range-`for`
invariant modeling (D051), and M3.24 proof-lite `for ... in list` invariants
and list lengths (D052), M3.25 reverse boolean operator methods
`op_rand`/`op_ror` (D053), M3.26 proof-lite `match` modeling (D054), and
M3.27 proof-lite struct and field-place modeling (D055), and M3.28
proof-lite field targets for swap and parallel assignment (D056), and M3.29
proof-lite list element values for constant-index reads (D057), and M3.30
proof-lite list-element places for constant-index updates (D058), and M3.31
proof-lite `.clone()` evaluation (D059), M3.32 proof-lite string lengths
and concatenation (D060), M3.33 proof-lite parameter-list element reads
(D061), M3.34 proof-lite string literal contents/equality (D062), and M3.35
proof-lite parameter-list element writes (D063), and M3.36 proof-lite
enum/`Option`/`Result` parameter-list element reads/writes (D064), and M3.37
proof-lite struct parameter-list element reads/writes (D065), and M3.38
proof-lite division/modulo by constant `±1` (D066), and M3.39 proof-lite
non-negative list/string length axioms (D067), and M3.40 proof-lite tagged
length variables with universal non-negativity (D068), and M3.41
proof-lite nested struct-element fields (D069), and M3.42 proof-lite
field-list elements (D070), and M3.43 proof-lite field-path encoding fix
(D071), and M3.44 proof-lite depth-2 nested-list elements (D072), and M3.45 proof-lite
nested-list depth paths (D073), and M3.46 front-end no-panic corpus test (D074),
and M3.47 proof-lite unified mixed struct/list path symbols (D075), and M3.48
proof-lite constant-index bounds assumptions (D076), and M3.49 proof-lite
constant-divisor `/` and `%` modeling (D077), and M3.50 proof-lite integer
inequality tightening (D078), M3.51 reverse binary operator fallback for
compound assignment on built-in local targets (D079), M3.52 proof-lite
string content origins for unknown-content equality (D080), M3.53
proof-lite flattened string concatenation origins (D081), M3.54 proof-lite
length-aware unknown-content string equality (D082), and M3.55 deterministic
symmetric opaque string predicates (D083), and M3.56 short-circuit reverse
boolean operator calls (D084), and M3.57 proof-lite literal-content conflict
axioms for string origins (D085), M3.58 proof-lite string-origin equality
congruence/transitivity (D086), M3.59 short-circuit reverse boolean calls
with ref-Bool operands (D087), M3.60 proof-lite literal prefix/suffix
cancellation for string origins (D088), M3.61 proof-lite exact empty-string
equality by length (D089), and M3.62 proof-lite non-literal origin-piece
cancellation (D090), M3.63 proof-lite empty-string equality after origin
cancellation (D091), M3.64 proof-lite concatenation congruence and
targeted concat transitivity (D092), M3.65 proof-lite transitivity
through tracked concatenation origins (D093), M3.66 proof-lite boolean unit
propagation before DNF (D094), M3.67 C-ABI `List[Str]` ownership transfer
(D095), and M3.68 proof-lite DNF linear-feasibility pruning (D096), and M3.69 recursive C-ABI nested list ownership transfer (D097), and M3.70 proof-lite string-origin boundary conflicts (D098), and M3.71 proof-lite bounded DPLL fallback on the cube cap (D099), M3.72 scalar C-ABI `Option[Int]`/`Option[Bool]` mapping (D100), M3.73 affine
C-ABI `Option[Str]` mapping (D101), M3.74 affine C-ABI `Option[List[T]]`
mapping (D102), M3.75 scalar C-ABI `Result[ok, err]` mapping (D103),
M3.76 affine C-ABI `Result[Str, Str]` mapping (D104), M4.8 repository
development tooling `snake-dev` (D105), and the generics/meta-programming
current-state and forward-engineering record (D106), the post-M4
direction review (D107), the typed textual LLVM IR substrate plus
Clang/LLVM version/feature gate (D108), and named modules with explicit
`pub` visibility and stable symbol mangling (D109), separate compilation
with module object caching for multi-module native executables (D110),
generic functions with monomorphization (D111), the acceleration
substrate of target/optimization profiles plus typed SIMD IR primitives
(D112), Meta Level 1 pure compile-time constants plus prelude-as-source
and `snake-dev outline` (D113), fixed-width SIMD vectors
(`Vector[Int|Bool, N]`, D114), structured `parallel_map` with
synchronized runtime output/allocation (D115), read-only vector lane
indexing syntax `v[i]` (D116), vector lane assignment/compound/swap/
parallel place targets `v[i] = x` (D117), and vector length/min/max
reductions (`len(v)`, `v.len()`, `reduce_min`, `reduce_max`, D118),
synchronized vector printing (`print(v)`, D119), lane-wise vector
`min`/`max` plus `reverse()` swizzles (D120), and an optional immutable `Int`
context argument for `parallel_map` workers (D121), and generic instance
methods/associated functions on concrete structs/enums (D122), and explicit
call-site type arguments for generic functions/methods/associated functions
(D123).**
All three Clang legs were last re-measured green on the Ubuntu 20.04 host
after D123 with `clang-19` 19.1.7, `clang-20` 20.1.8 / `clang-23` 23.1.9 from
apt.llvm.org focal and the same full workspace suite
(`./scripts/ci.sh clang-19 clang-20 clang-23`); see `docs/ci-matrix.md`.
The compiler handles the core typed
language, structs, enums, `match`, prelude `Option`/`Result`, `List[T]`, owned
`Str`, moves/`.clone()`, `ref`/`mut ref` parameter borrowing, struct and enum
methods, associated functions, field/list-element place
assignment, compound assignment, swap statements, parallel assignment,
operator overloading with reverse dispatch and automatic `!=` plus in-place
compound operator methods with binary-method fallback, deterministic drops,
source-located
bounds/arithmetic traps, contracts
(`requires`/`ensures`), loop `invariant`s, `assert`, `test` blocks, relative
imports with explicit module visibility and an embedded snake prelude, separate per-module native object compilation and caching, runtime contract checks, in-tree
proof-lite verdicts (`snake prove`), calling Rust `cdylib` bridges through
`extern "C":` + `--link`, and exporting C-ABI snake functions to Rust `std`
hosts through `export "C"` + library-mode static archives + the
host-compatible runtime archive, and native Rust ABI interop through
`export "Rust"` / `extern "Rust"` plus generated native Rust crates
(`--rust-crate`), and emits freestanding zero-import wasm32 library modules
from the same textual IR (`--library --target wasm32-unknown-unknown`). It
compiles natively via textual LLVM IR and also runs on a MIR trace/oracle
interpreter. See `docs/decisions.md` for the decision audit trail
(D001–D123). Repository invariants are checked by the std-only `snake-dev`
workspace tool (`refresh`, `counts`, `audit`, `outline`; D105/D113). Top-level generic
functions with monomorphization are implemented in D111; generic instance
methods and associated functions on concrete structs/enums are implemented in
D122; explicit call-site type arguments (`f[Int](...)`, `x.m[Int](...)`,
`Type.f[Int](...)`) are implemented in D123; generic structs/enums and traits
remain future work (D106/D107).
D113 implements D107 Meta Level 1: pure top-level `const`/`pub const`
declarations over scalar `Int`/`Bool`/`Str` values with checked resolver-time
evaluation and literal inlining, prelude-as-source
(`crates/compiler/src/prelude.snake` via `include_str!`), and the
repository-only `snake-dev outline <file>` helper. Higher language-level
meta-programming (reflection/derive, quote/splice, syntax blocks) remains a
gated future direction with no syntax/evaluator until a new decision (D107).
D112 adds opt-in `--opt`/`--cpu` build profiles and typed LLVM vector/lane
IR primitives; D114 implements language-level fixed-width SIMD vectors
(`Vector[Int|Bool, N]`, `1 <= N <= 16`) with Copy ownership, expected-type
literals and `Vector.splat`, lane/mask builtins, checked lane-wise operators,
interpreter/trace parity, proof-lite `unknown`, and rejected ABI signatures.
D115 adds `parallel_map(worker, count) -> List[Int]` over top-level
`(Int) -> Int` workers: no shared mutable state/captures, ordered results,
native bounded pthread workers, deterministic sequential interpreter/wasm
execution, synchronized runtime printing/allocation, count-range trap, and
out-of-fragment proof-lite reporting. D116 adds read-only `v[i]` vector lane
indexing (equivalent to `v.lane(i)`, bracket-span bounds trap); D117 makes
`v[i]` an assignment place (`v[i] = x`, compound, swap/parallel targets) via
MIR `Place::Lane` with the same bracket-span bounds trap. D118 adds vector
length (`len(v)`/`v.len()`) and `reduce_min`/`reduce_max` for Int vectors;
D119 adds synchronized vector printing (`print(v)`); D120 adds lane-wise
vector `min`/`max` for Int vectors and the `reverse()` lane-order swizzle;
D121 adds an optional immutable `Int` context argument to `parallel_map`
workers; D122 adds generic instance methods and associated functions on
concrete user structs/enums; D123 adds explicit call-site type arguments for
generic functions, methods, and associated functions. Wider
execution-parallelism and GPU/Burn-style acceleration remain staged behind
later decisions (D112/D114/D115/D116/D117/D118/D119/D120/D121/D122/D123).

## Where we left off

M3 was implemented on top of the M2 language. The canonical pipeline is now:

```text
source(s) + imports/prelude (+ extern "C" declarations / export "C" defs)
  -> lexer (source-tagged spans) -> per-file module ASTs + import edges
  -> resolve/types (per-module visible scopes) -> typed HIR
  -> borrow check -> owner lowering (contracts/asserts become Check stmts)
  -> structured MIR -> LLVM IR text (executable or library mode) -> clang-19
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
  validated/canonicalized. `.so` links add `-Wl,--export-dynamic` plus a
  generated version script exporting only the ten snake runtime C ABI symbols
  (D025) and an rpath for the library's directory; measured working recipe is
  a Rust `cdylib` with `panic = "abort"`. Normal Rust `std` `staticlib` is unsupported (duplicate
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

### Reverse Rust -> snake interop slice (D021–D024)

- **Export syntax/ABI (`export "C" def name(...):`):** lexer/parser/AST/HIR/
  MIR carry `export_abi`. `E0009` rejects non-`"C"` ABIs, `main`/`snake_`-
  prefixed export names, reference parameters, and non-`Int`/`Bool`/`Str`
  types. Export-only files get a synthetic empty `main`; library IR omits
  `@main`. `Int` <-> `i64`, `Bool` <-> `zeroext i1`, borrowed `Str` params
  become non-owned snake `Str`, and `Str` returns are always caller-owned
  buffers (owned snake results pass through; literals are cloned with
  `snake_str_clone`) that the Rust host frees with `snake_free`.
- **Symbol-clash solution:** library-mode IR (`llvm_ir::Mode::Library`,
  `emit_library`) marks all `@snake_fn_*` and drop/clone helpers `internal`,
  keeps string/trap constants `private`, and leaves only explicit export
  wrappers global. `snake build --library` compiles with
  `clang-19 -O0 -g -fPIC -c` and `ar rcs` into a snake-only archive with
  deterministic member `snake.o` (default output `lib<stem>.a`; `--library`
  cannot combine with `--link`). `snake emit --emit=ll --library` prints the
  same IR.
- **Host-compatible runtime:** runtime source is split into
  `runtime_core.rs` (shared `snake_*`), `lib.rs` (full staticlib with panic
  handler + `rust_eh_personality` shim), and `host.rs` (same C ABI, no panic
  handler/shim). `build.rs` embeds full `libsnake_runtime.a` and host
  `libsnake_runtime_host.a`; `snake runtime --host -o <path>` writes the host
  archive. Rust `std` hosts link snake libraries first and the host runtime
  once: `rustc host.rs -L native=<dir> -l static=<lib> -l
  static=snake_runtime_host`. Measured: two snake libraries with colliding
  internal helpers link and run under default unwind and `-C panic=abort`
  hosts; skipping `snake_free` triggers `snake runtime: memory leak detected`.
- **Examples/tests:** `examples/rust_library.snake` + `examples/rust_host.rs`
  (manual recipe verified); `tests/rust_to_snake/{a.snake,b.snake,host.rs,
  expected.stdout,expected.ll}`; `crates/cli/tests/rust_to_snake.rs`; UI
  fixtures `export_abi`, `export_reserved`, `export_types`; parser/resolver
  unit tests; `m0.rs` help checks updated. `libsnake_runtime_host.a` exports
  only `snake_*` symbols (no `rust_begin_unwind`/`rust_eh_personality`).

### Native Rust ABI slice (D026–D028)

- **Research/profile (D026):** measured on Rust 1.96.0 x86-64 Linux: plain
  `#[unsafe(no_mangle)] pub fn` functions expose unmangled symbols with the
  Rust ABI (`i64`; `bool` = `zeroext i1`; borrowed `&str` = two LLVM args
  `ptr, i64`), and `unsafe extern "Rust"` declarations link directly to them.
  `#[repr(Rust)]` structs use pointer/sret passing conventions and `String` is
  allocator-bound, so the native ABI supports only `Int`, `Bool`, and borrowed
  `Str` parameters with `Int`/`Bool`/`None` returns. The profile is pinned to
  `rust-1.96.0-x86_64-unknown-linux-gnu` and is not claimed stable across
  compilers/targets; owned `Str` returns stay on the C ABI.
- **Surface/IR:** `extern "Rust":` blocks and `export "Rust" def ...` reuse
  the existing syntax with `"Rust"` as a second accepted ABI (`"C"` and
  `"Rust"`; unsupported ABIs remain `E0009`). Rust ABI declarations/wrappers
  expand borrowed `Str` to `(ptr, i64)` and emit no `%T.CStr` for Rust-only
  programs; export wrappers build a non-owned snake `Str` from the borrowed
  view. `export "Rust"` validates Rust keyword names, rejects owned `Str`
  returns, references, and non-ABI types. Interpreter/proof-limit behavior is
  unchanged.
- **Generated crate (D027):** `snake build <file> --rust-crate <dir>` (implies
  `--library`) writes `Cargo.toml` (package `snake_<sanitized-stem>`,
  `rust-version = "1.96"`, standalone `[workspace]`), `build.rs` (links the
  snake archive + host runtime from `<dir>/lib/`), `src/lib.rs` (`unsafe
  extern "Rust"` declarations with `#[link_name]`, public inline wrappers,
  `SNAKE_NATIVE_ABI` const), `lib/lib<package>.a`, and
  `lib/libsnake_runtime_host.a`. `-o`/`--link` conflicts, missing directory
  values, and files with no `export "Rust"` functions fail clearly. The
  compiler writes files only; no Cargo invocation in production paths.
- **Examples/tests (D028):** `examples/rust_native_library.snake` +
  `examples/rust_native_host/` (Cargo host depending on generated
  `examples/rust_native_crate/`, git-ignored); `examples/rust_native_bridge/`
  (standalone Cargo `cdylib` with plain `#[unsafe(no_mangle)] pub fn`) +
  `examples/rust_native_interop.snake`; fixtures `tests/rust_native/`;
  `crates/cli/tests/rust_native.rs` (native cdylib calls, generated crate used
  by a Cargo host with two generated crates, exact IR snapshots with no
  `%T.CStr`, usage errors); UI `rust_abi_str_return`, `rust_export_keyword`
  (existing `extern_abi`/`export_abi` now use `"System"`); parser/resolver
  unit tests; `rust_crate.rs` package-name test; `m0.rs` help check updated.

### Freestanding wasm32 slice (D029)

- **CLI/target:** `--target wasm32-unknown-unknown` (alias `wasm32`) on
  `build`/`emit`, library mode only (`--library` required; error exit 2
  otherwise). `build` default output is `<stem>.wasm`; explicit `-o` works.
  `--link` and `--rust-crate` are rejected with the wasm target; unknown
  targets, missing/duplicate `--target` values are exit 2 usage errors.
  `validate_wasm_program` rejects (exit 1): `extern` declarations
  (freestanding zero-import modules), `export "Rust"` functions (use
  `export "C"`), and modules with no `export "C"` function.
- **IR (`llvm_ir::Target::Wasm32`, `emit_wasm_library_ll`):** same textual
  pipeline; `target triple = "wasm32-unknown-unknown"` with no hardcoded
  datalayout (Clang-19 supplies its own). `export "C"` wrappers get
  `"wasm-export-name"="<name>"` and are anchored in
  `@llvm.used = appending global [N x ptr] [...], section "llvm.metadata"`.
  Native IR is unchanged. `%T.CStr` keeps the wasm32 C ABI: `Str` parameters
  flatten to `(ptr i32, len i64)`, `Str` returns use a 16-byte sret out buffer
  (i32 ptr at offset 0, i64 len at offset 8); `Int` = i64, `Bool` = i32.
- **Runtime (`crates/runtime/src/wasm.rs`):** new `#![no_std]` freestanding
  runtime compiled by `build.rs` with
  `rustc --target wasm32-unknown-unknown -C panic=abort -C opt-level=2
  --crate-type=rlib --emit=obj` into embedded `snake_runtime_wasm.o` (build
  fails with a hint if the `wasm32-unknown-unknown` rustup target is missing).
  Bump heap from `@__heap_base`, `memory.grow` in 64 KiB pages, 8-byte
  aligned, capped below 2 GiB; `snake_free` decrements the live counter (no
  reuse) and traps on underflow; `snake_runtime_finish` traps on live
  allocations. Runtime C ABI lengths are `i64` to match IR declarations (using
  wasm32 `usize`/u32 makes wasm-ld warn about signature mismatch). Traps use
  `unreachable`; `snake_print*` and `snake_abort` trap (no stdout/message in
  freestanding wasm).
- **Driver:** `driver::compile_ll_to_wasm_library` runs resolved `clang-19`
  with `--target=wasm32-unknown-unknown -O0 -nostdlib <ll> <runtime.o>
  -Wl,--no-entry -Wl,--export-memory
  -Wl,--export=snake_alloc --export=snake_free --export=snake_runtime_finish
  -o <out>`; Clang drives `wasm-ld`; no `--allow-undefined` (zero imports).
- **Tests/examples:** `tests/wasm/library.snake`,
  `tests/wasm/host.mjs` (Node 22 host: zero-import assertion, BigInt i64,
  CStr flat/sret calls, 1 MiB memory growth, leak finish, overflow trap),
  `tests/wasm/expected.ll`, `tests/wasm/expected.stdout`, rejection fixtures
  `unsupported_extern.snake`, `unsupported_rust_export.snake`,
  `no_exports.snake`; `crates/cli/tests/wasm.rs` (3 tests). Examples:
  `examples/wasm_library.snake` + `examples/wasm_host.mjs`. `m0.rs` help check
  includes `--target <target>` and `wasm32-unknown-unknown`. Node checks are
  skipped only if `node` is absent (present on this host, 22.22.3).

### C-ABI scalar list slice (D036)

- **Surface/type validation:** `extern "C"`/`export "C"` parameters and
  returns accept `List[Int]` and `List[Bool]` in addition to `Int`, `Bool`,
  `Str`; `List[Str]`, nested lists, other aggregates, and all `List` types on
  the native Rust ABI remain `E0009` (in this D036 slice; `List[Str]` was
  later added in D095, and the rejection fixtures now use nested lists).
  `ref`/`mut ref` stay rejected. The resolver uses separate C ABI
  (`Int`/`Bool`/`Str`/`List[Int]`/`List[Bool]`) and Rust ABI predicates.
- **IR/ownership:** `%T.CList = type { ptr, i64 }`, emitted only when a C ABI
  declaration/export uses a list (existing snapshots unchanged otherwise).
  `Int` elements are contiguous `i64`; `Bool` elements are one byte each
  (`0`/`1`, LLVM `i1` in memory). Unlike `Str` views, list parameters and
  returns transfer ownership: snake->Rust extern calls move the local (borrow
  checker marks it moved; lowering uses `CallArg::Owned`, clearing the drop
  flag) and the bridge frees the buffer with `snake_free`; a bridge returns a
  buffer allocated with `snake_alloc` that snake owns and drops. Rust->snake
  export wrappers build an owning snake list from the incoming view so snake
  drops/frees it at scope exit; exported list returns are caller-owned and
  the host frees them with `snake_free`. Empty lists may be `{null, 0}` because
  `snake_free` ignores null; hosts allocate non-empty buffers with
  `snake_alloc`.
- **Wasm:** the same C-ABI wrappers apply to freestanding wasm32
  `export "C"` functions: `%T.CList` params flatten to `(ptr i32, len i64)`,
  returns use a 16-byte sret out buffer; JS hosts allocate via the exported
  `snake_alloc` and free returned buffers with `snake_free`.
- **Interpreter/proof:** unchanged (extern boundary trap; out of proof-lite
  fragment).
- **Tests/examples:** resolver unit tests (positive scalar lists plus
  nested-list rejection after D095 moved `List[Str]` to a valid ABI type;
  Rust ABI still rejects lists); updated UI
  `extern_types`/`export_types`; new UI `extern_list_move` (ownership move
  error) and exact IR snapshot `tests/ui/ir_cabi_list`; `tests/interop/
  input.snake` + `examples/rust_bridge/src/lib.rs` (Int sum/doubling, Bool
  count/invert, leak-checked frees); `tests/rust_to_snake/{a.snake,b.snake,
  host.rs,expected.ll}` and `examples/rust_library.snake` + `examples/
  rust_host.rs` (both directions, both element types, empty/null list);
  `tests/wasm/library.snake` + `tests/wasm/host.mjs` + `expected.ll`/
  `expected.stdout` (`wasm_sum`, `wasm_twice`, `wasm_count_true`,
  `wasm_invert`); `examples/wasm_library.snake` + `examples/wasm_host.mjs`
  (`sum=42`).

### C-ABI string-list slice (D095)

- **Surface/type validation:** `extern "C"`/`export "C"` parameters and
  returns also accept `List[Str]`; nested lists, other aggregates, references,
  and all lists on the native Rust ABI stay `E0009`. `is_c_abi_type` accepts
  `Int`, `Bool`, `Str`, `List[Int]`, `List[Bool]`, and `List[Str]`; the `E0009`
  help text lists all six. `tests/ui/extern_types` and `export_types` now use
  `List[List[Int]]` for rejection.
- **IR/ownership:** `List[Str]` uses `%T.CList { ptr, i64 }` with element
  entries of `%T.CStr { ptr, i64 }` (16-byte stride on wasm32). Ownership of the
  element array and every string buffer transfers with the list: snake->Rust
  extern arguments move the local, transfer owned `%T.Str` buffers, clone
  non-owned elements (literals/borrowed `Str` params) with `snake_str_clone`,
  and free the internal `%T.Str` array; Rust->snake extern returns allocate the
  C array and each string with `snake_alloc`, and snake moves the buffers into
  owning `%T.Str` elements while freeing the C array; Rust->snake export
  parameters take each CStr buffer into an owned element and free the incoming
  C array; exported returns are caller-owned, so hosts free every string buffer
  and the array with `snake_free`. Empty input lists may be `{null, 0}`;
  wrappers allocate zero-size buffers through `snake_alloc`. Scalar lists keep
  their existing buffer-reuse path, no new runtime symbols are added, and the
  same wrappers apply to wasm32 C exports.
- **Interpreter/proof:** unchanged (extern boundary trap; out of proof-lite
  fragment).
- **Tests/examples:** resolver unit test `resolves_c_abi_string_lists`;
  `tests/interop/input.snake` + `examples/rust_bridge/src/lib.rs` cover
  snake->Rust join/reverse, literals, empty and empty-element lists, and
  roundtrips with leak-checked frees; `tests/rust_to_snake/{a.snake,b.snake,
  host.rs,expected.ll}` cover Rust->snake join/echo/literal+borrowed list/empty
  list/cross-library swap with `snake_runtime_finish` leak checks;
  `tests/wasm/{library.snake,host.mjs,expected.ll,expected.stdout}` cover wasm32
  join/echo/make/empty with 13 exports (4 D036 + 3 D095 list functions).
- **Tests (measured 2026-12-26):** host `clang-19` 19.1.7: 76 compiler unit
  tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove
  cases, plus all CLI suites; `cargo fmt --all -- --check` clean. Clang 20/23
  container legs last re-measured after D068.

### Struct method slice (D037)

- **Surface:** top-level `def Type.method(self: Type | ref Type |
  mut ref Type, ...):` declarations on user structs only; first parameter must
  be named `self` with the receiver struct type. Methods cannot be exported,
  duplicate methods per struct are rejected, `.clone()` is reserved, and
  unknown structs/non-struct receivers are diagnosed. Calls are
  `receiver.method(args)`.
- **Desugaring:** the resolver turns a method call into an ordinary HIR
  `Callee::Function` call with the receiver as the first argument; HIR names
  are `Type.method` and LLVM symbols `@snake_fn_Type.method`. Value receivers
  accept any expression and copy/move like normal arguments; `ref`/`mut ref`
  receivers require a variable (or reference parameter) and reuse
  call-scoped borrow checking. A `mut ref` method may reassign `self`; field
  and list-element place assignment was added later in D038. No runtime
  method table, dynamic dispatch, static methods, closures, or traits exist
  (enum methods were added later in D040). Contracts, trace, proof-lite,
  drops, and interpreter paths needed no method-specific changes.
- **Tests/examples:** parser test for dotted declarations; resolver tests for
  receiver modes/call desugaring and invalid declarations/calls;
  `tests/run/methods` and `tests/oracle/methods` (value/ref/mut-ref receivers,
  nested method calls, owned `Str`/`List` fields, contracts, native/interpreter
  parity); UI diagnostics `method_signature`, `method_unknown`,
  `method_ref_receiver`; exact IR snapshot `tests/ui/ir_methods`; formatter
  sweep covers the fixtures.

### Place assignment slice (D038)

- **Surface:** `target = value` accepts field/list-element place chains rooted
  in a local or reference parameter: `p.x`, `p.inner.x`, `xs[i]`, `b.nums[1]`,
  `xs[i].field`, and `self.x` in methods. Non-place targets are `E0001`
  (parser); immutable `ref` roots, borrowed roots, and moved roots are `E0006`
  (resolver/borrow checker); type mismatches are `E0004`. Compound assignment,
  destructuring/swap, annotation on place targets, and assignment through
  temporaries/call results remain unsupported.
- **Evaluation and ownership:** the RHS is evaluated before target index
  expressions (`ys[i] = bump_index(i)` stores at the incremented `i`; locked
  by an oracle fixture). Old affine values are dropped before the new value is
  stored; copy places skip the drop; affine RHS moves clear the source drop
  flag and the root local/parameter drops the stored value at scope exit.
  List-element targets keep the `[`-span bounds trap.
- **IR/interpreter/proof:** parser emits `Stmt::AssignPlace`; resolver/HIR
  carry `Stmt::AssignPlace { target, value, span }` and lowering emits one MIR
  `Stmt::AssignPlace { place, ty, value }` with RHS and index expressions
  lowered in order. LLVM computes a place pointer (`GEP` into struct
  allocas/reference pointees, list bounds check + element `GEP`),
  drops/replaces affine values, and stores. The interpreter mutates shared
  `Rc<RefCell<...>>` slots through nested chains and logs
  `assign <place> = <value>` trace events. Proof-lite marks place assignment
  out of fragment (`unknown`; golden `tests/prove/place_unknown`).
- **Tests/examples (measured 2026-12-25):** parser test
  `parses_place_assignment_targets`; resolver test
  `resolves_place_assignment_and_rejects_invalid_targets`;
  `tests/run/place_assign` and `tests/oracle/place_assign`; oracle
  `tests/oracle/place_bounds`; UI `place_assign_immutable`,
  `place_assign_borrow`, `place_assign_type`, `place_assign_target`, exact IR
  snapshot `tests/ui/ir_place_assign`; trace golden `tests/trace/place_assign`;
  prove golden `tests/prove/place_unknown`; formatter sweep covers the
  fixtures.

### Compound assignment slice (D039)

- **Surface:** `target op= value` with `+=`, `-=`, `*=`, `/=`, `%=` on locals
  and D038 places (`x += 1`, `p.x -= 2`, `b.nums[i] *= 3`, `self.x += dx`).
  `Int` supports all five; `Str` supports `+=`. Non-place targets are `E0001`
  (parser); wrong operand types are `E0004` with the compound spelling;
  immutable-ref, borrowed, and moved roots are `E0006` (moved targets report
  use-of-moved-value).
- **Evaluation and ownership:** RHS is evaluated before target index
  expressions and target indices are evaluated once (locked by
  `ys[bump_index(i)] += bump_value(i)`). The old value is read, the operation
  uses the same overflow/division/bounds trap rules as binary operators at
  the compound operator span, the old affine value is dropped after the new
  value is computed and before the store, and RHS operands are read non-moving
  like binary operands (`s += t` leaves `t` usable).
- **IR/interpreter/proof:** lexer adds `PlusEq`/`MinusEq`/`StarEq`/`SlashEq`/
  `PercentEq`; AST/HIR/lowering carry `CompoundAssign` and emit one MIR
  `Stmt::CompoundAssign { place, ty, op, value, span }`. LLVM computes the
  place pointer once, loads old, reuses the binary arithmetic/string path,
  drops old when affine, and stores. The interpreter reads the place, uses the
  shared binary evaluator, stores, and logs `assign <name> = ...` (local
  targets) or `assign <place> = ...` (chains). Proof-lite reports `unknown`;
  the formatter preserves compound operator tokens.
- **Tests/examples (measured 2026-12-25):** lexer/parser/resolver/formatter
  unit tests; `tests/run/compound_assign` and `tests/oracle/compound_assign`;
  oracle `compound_bounds` and `compound_div_zero`; UI
  `compound_assign_immutable`, `compound_assign_borrow`,
  `compound_assign_type`, `compound_assign_target`, `compound_assign_moved`,
  exact IR snapshot `tests/ui/ir_compound_assign`; trace golden
  `tests/trace/compound_assign`; prove golden `tests/prove/compound_unknown`;
  formatter sweep covers the fixtures.

### Enum method slice (D040)

- **Surface:** top-level `def Enum.method(self: Enum | ref Enum |
  mut ref Enum, ...):` declarations on user enums, using the same rules as
  D037 methods: first param named `self` with the owner enum type, no export,
  `.clone()` reserved, duplicates per enum rejected, owner must be a declared
  struct or enum. Calls are `receiver.method(args)` and desugar to ordinary
  function calls with the receiver first (HIR `Enum.method`, LLVM
  `@snake_fn_Enum.method`); value receivers copy/move, `ref`/`mut ref`
  receivers require a variable or reference parameter and reuse call-scoped
  borrowing, and a `mut ref` receiver may reassign `self`. Variant
  construction `Enum.Variant(args)` is unchanged.
- **Semantics:** existing match/move rules apply: a `ref` affine enum cannot be
  matched by value directly (`match self.clone():` is required), while copy
  enums match through `ref`. No lowering, codegen, or interpreter changes
  were needed; contracts, trace, proof-lite, and drops are shared. Diagnostics
  say "unknown type" for unknown owners and name the owner kind for missing
  enum methods (`enum Shape has no method ...`).
- **Tests/examples (measured 2026-12-25):** resolver test for enum receiver
  modes and invalid receiver/duplicate/missing-method/export diagnostics;
  `tests/run/enum_methods` and `tests/oracle/enum_methods`; UI
  `enum_method_signature`, `enum_method_unknown`,
  `enum_method_ref_receiver`, exact IR snapshot `tests/ui/ir_enum_methods`;
  trace golden `tests/trace/enum_methods`; prove golden
  `tests/prove/enum_method_proved`; formatter fixture sweep covers the
  fixtures.

### Associated function slice (D041)

- **Surface:** dotted declarations `def Type.name(params...):` on a user
  struct or enum are associated functions when the first parameter is not
  named `self`; they are called as `Type.name(args)` and share the
  `(Type, name)` namespace with instance methods (duplicate member) and enum
  variants (conflict rejected; `Enum.Variant(args)` remains construction).
  Instance methods still require a leading `self` with the owner type;
  `self` in later parameter positions is rejected. Associated functions
  cannot be exported and `.clone()` is reserved.
- **Resolution/codegen:** `Type.name(args)` resolves before the type-as-value
  diagnostic and desugars to an ordinary function call with no receiver (HIR
  `Type.name`, LLVM `@snake_fn_Type.name`); arguments use the shared direct
  argument rules, and contracts, trace, proof-lite, drops, and the interpreter
  are shared with functions. Calling an instance method through the type
  reports `requires a receiver`; missing struct members report `has no
  associated function`, and missing enum members report `has no variant or
  associated function`. Export diagnostics spell the dotted name.
- **Tests/examples (measured 2026-12-25):** resolver test for associated
  functions on structs/enums and invalid receiver/missing/variant-conflict/
  duplicate/non-first-self/argument-count cases; `tests/run/associated_functions`
  and `tests/oracle/associated_functions`; UI
  `associated_requires_receiver`, `associated_missing`,
  `associated_variant_conflict`, `associated_arg_count`, exact IR snapshot
  `tests/ui/ir_associated_functions`; trace golden
  `tests/trace/associated_functions`; prove golden
  `tests/prove/associated_proved`; formatter sweep covers the fixtures.

### Swap slice (D042)

- **Surface:** `place1, place2 = place2, place1` swaps two places; the parser
  accepts only the exact reversed-place form (`E0001` "only swap form...").
  Targets must be assignable places rooted in a local or reference parameter
  (`E0001` "swap target must be..."), with equal types (`E0004`), and roots
  must not be immutable refs, borrowed, or moved (`E0006`).
- **Lowering/codegen:** each target place is evaluated once (left then right);
  the right-hand reversed places are not evaluated separately. Values exchange
  without drops or move-state changes (affine values stay live in their new
  places), and swapping the same place is a no-op. HIR `Stmt::Swap` lowers to
  one MIR `Stmt::Swap { left, right, ty }`; LLVM computes both place pointers
  (bounds checks for indices), loads both values, then stores them swapped.
  The interpreter evaluates both old values before assigning them back and
  logs `swap <left> <-> <right> | locals: ...`; proof-lite reports `unknown`
  and havocs both roots for place chains (whole-local swaps were modeled later
  in D048); the formatter needs no special case (existing comma token
  formatting applies).
- **Tests/examples (measured 2026-12-25):** parser test for local/field/index
  swap forms and syntax rejections; resolver test for swap lowering plus type
  and immutable-ref diagnostics; `tests/run/swap` and `tests/oracle/swap`
  (locals, struct fields, affine `Str`, list elements, self-swap,
  interpreter/native parity); UI `swap_target`, `swap_type`,
  `swap_immutable`, `swap_moved`, `swap_borrow` (`swap_form` was replaced by
  `parallel_assign_count` when D043 lifted the restriction), exact IR snapshot
  `tests/ui/ir_swap`; trace golden `tests/trace/swap`; prove golden
  `tests/prove/swap_unknown`; formatter sweep covers the fixtures.

### Parallel assignment slice (D043)

- **Surface:** `p1, p2, ... = e1, e2, ...` assigns existing locals and D038
  place chains with one RHS expression per target; the exact reversed
  two-place form still parses as D042 `Swap`. Count mismatches/non-place
  targets are `E0001`, per-pair type mismatches `E0004`, and immutable-ref/
  borrowed/moved chain roots `E0006`. Tuple/pattern destructuring and
  assignment-declaring new locals remain unsupported.
- **Lowering/semantics:** all RHS expressions evaluate left-to-right into
  hidden temporaries, then target indices evaluate left-to-right, then stores
  run left-to-right through ordinary MIR `Assign`/`AssignPlace` (no new MIR
  opcode). Old affine targets drop before storing, affine RHS values move,
  whole-local targets overwrite previously moved locals, and each index is
  evaluated once. Trace logs each target assignment in order; proof-lite
  reports `unknown` and havocs all target roots for place chains (whole-local
  parallel assignment was modeled later in D049); the formatter needs no
  special case.
- **Tests/examples (measured 2026-12-25):** parser test for parallel
  statements and count/target diagnostics; resolver test for parallel lowering
  plus type/immutable-ref diagnostics; `tests/run/parallel_assign` and
  `tests/oracle/parallel_assign` (3-way rotation, affine string rotation,
  field/index targets, RHS-before-index ordering, interpreter/native parity);
  UI `parallel_assign_count`, `parallel_assign_type`,
  `parallel_assign_immutable`, `parallel_assign_moved`,
  `parallel_assign_borrow`, updated `swap_target`, exact IR snapshot
  `tests/ui/ir_parallel_assign`; trace golden `tests/trace/parallel_assign`;
  prove golden `tests/prove/parallel_unknown`; formatter sweep covers the
  fixtures.

### Operator-overloading slice (D044)

- **Surface:** user structs/enums overload `+ - * / % == != < <= > >=` and
  unary `-`/`not` through ordinary instance methods `op_add`, `op_sub`,
  `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`, `op_le`, `op_gt`,
  `op_ge`, `op_neg`, `op_not`. Dispatch only when the left/unary operand is a
  user struct/enum and the method exists; built-in Int/Bool/Str rules take
  precedence, and `and`/`or` (added later in D050), compound assignment,
  indexing, and built-in types were not overloadable at D044.
- **Rules/lowering:** binary methods must take 2 parameters (self + operand),
  unary methods 1 (self); comparisons must return `Bool`; arithmetic/`op_neg`/
  `op_not` must return non-`None`. Receiver/operand modes reuse method rules
  (value copies/moves, `ref`/`mut ref` require variables and call-scoped
  borrows). Operators desugar in the resolver to ordinary HIR
  `Callee::Function` calls with receiver first (`@snake_fn_Type.op_name`); no
  MIR/LLVM/interpreter/proof-lite changes. Missing methods report `operator
  `+` is not defined for `Point`` with a `def Point.op_add(...)` hint;
  arity/return mistakes are `E0004`; operand errors reuse shared method
  diagnostics. Trace shows calls; proof-lite reports `unknown`; `op_*` methods
  remain directly callable.
- **Tests/examples (measured 2026-12-25):** resolver test for positive
  desugaring and missing/arity/return/operand-ref/unary diagnostics;
  `tests/run/operator_overloading` and `tests/oracle/operator_overloading`
  (all binary operators, unary `-`/`not`, mixed operand types, enum, affine
  value-receiver struct, interpreter/native parity); UI
  `operator_overload_missing`, `operator_overload_arity`,
  `operator_overload_return`, `operator_overload_operand_ref`,
  `operator_overload_not_return`, exact IR snapshot
  `tests/ui/ir_operator_overloading`; trace golden
  `tests/trace/operator_overloading`; prove golden
  `tests/prove/operator_unknown`; formatter sweep covers the fixtures.

### Reverse-operator slice (D045)

- **Surface:** reverse instance methods `op_radd`, `op_rsub`, `op_rmul`,
  `op_rdiv`, `op_rmod`, `op_req`, `op_rne`, `op_rlt`, `op_rle`, `op_rgt`, and
  `op_rge` on a user struct/enum right operand (`4 * vec`, `7 == num`); no
  reverse unary methods. Missing `!=` automatically becomes
  `not (op_eq call)` (forward `op_eq` or reverse `op_req`); explicit
  `op_ne`/`op_rne` wins, and forward `op_eq` fallback runs before reverse
  dispatch. Dispatch order is built-in rules, forward `op_*`, reverse `op_r*`,
  then the existing missing-operator diagnostic.
- **Evaluation/lowering:** the left operand evaluates before the right
  receiver. HIR adds `ExprKind::ReverseCall { callee, receiver, operand }`;
  borrow checking checks operand then receiver in source order (releasing
  borrows in reverse), and lowering emits a normal MIR `RValue::Call` with
  args `[receiver, operand]`. LLVM/interpreter/trace/proof-lite reuse the
  ordinary call path (proof-lite `unknown`). Validation messages use
  `Type.op_r*` and the same arity/return/receiver rules as D044.
- **Tests/examples (measured 2026-12-25):** resolver test
  `resolves_reverse_operators_and_automatic_ne`; `tests/run/operator_reverse`,
  `tests/oracle/operator_reverse`, and `tests/trace/operator_reverse`; UI
  `operator_reverse_arity`, `operator_reverse_return`,
  `operator_reverse_receiver_ref`, `operator_auto_ne_return`, exact IR
  snapshot `tests/ui/ir_operator_reverse`; prove golden
  `tests/prove/reverse_unknown`; formatter sweep covers the fixtures.

### In-place compound-operator slice (D046)

- **Surface:** user struct/enum targets of `+=`, `-=`, `*=`, `/=`, `%=`
  dispatch to in-place instance methods `op_iadd`, `op_isub`, `op_imul`,
  `op_idiv`, `op_imod` on the target type. Built-in `Int`/`Str` compound
  assignment keeps D039 place chains and is not overloadable; no reverse
  in-place methods (binary-method fallback was added in D047).
- **Rules/lowering:** methods take exactly 2 parameters (`self: mut ref T`
  plus one operand) and return `None`; operand modes reuse ordinary method
  argument rules. User-type compound targets must be variables (locals or
  reference params) because `mut ref self` requires a variable; field/list
  targets are `E0004`, missing methods are `E0004` with a `def T.op_iadd(...)`
  or `target = target + value` hint, and wrong arity/self/return are `E0004`.
  The resolver emits an ordinary HIR `Stmt::Expr(Call { callee, args })` with
  args `[target, operand]`; the RHS evaluates before the call, the target is
  mutably borrowed for the call, and the method mutates it in place. No new
  HIR/MIR/codegen/interpreter/proof-lite path; trace shows the call and
  proof-lite reports `unknown`. `p += p` (value or ref operand) and moved
  targets are `E0006`.
- **Tests/examples (measured 2026-12-25):** resolver test
  `resolves_compound_operator_overloading_and_rejects_invalid_methods`;
  `tests/run/operator_compound`, `tests/oracle/operator_compound`, and
  `tests/trace/operator_compound` (all five operators, affine `Str` target,
  enum `self` reassignment, direct `op_iadd` call, RHS-before-call); UI
  `compound_overload_missing`, `compound_overload_arity`,
  `compound_overload_self`, `compound_overload_return`,
  `compound_overload_target`, `compound_overload_operand`,
  `compound_overload_borrow`, `compound_overload_moved`, exact IR snapshot
  `tests/ui/ir_operator_compound`; prove golden
  `tests/prove/compound_overload_unknown`; formatter sweep covers the
  fixtures.

### Compound-fallback slice (D047)

- **Surface:** for a user target `T`, `target op= value` prefers D046
  `op_i*`; when absent it tries D044/D045 binary dispatch for `target op
  value` (forward `op_*` on `T`, then reverse `op_r*` on a user RHS type) and
  desugars to local assignment `target = target op value` when the result type
  is `T`. Result mismatch is `E0004`; when neither method exists the missing
  diagnostic is `E0004` with `T.op_iadd`, `T.op_add`, and `x = x + value`
  hints. Invalid existing `op_i*` still reports D046 validation errors without
  fallback. User targets stay variables only; field/list targets are rejected.
- **Semantics/lowering:** fallback is HIR `Stmt::Assign { local, expr }` with
  the binary operator call/`ReverseCall` as `expr`; no new MIR/codegen path.
  RHS evaluates before the call and target load, `ref` receivers drop the old
  affine target after computing the result, value receivers move an affine
  target with no double drop, and `x += x` works for copy/`ref` receivers but
  is `E0006` for an affine value receiver. Trace shows call then assignment;
  proof-lite reports `unknown`.
- **Tests/examples (measured 2026-12-25):** resolver test
  `resolves_compound_fallback_to_binary_operator_methods`;
  `tests/run/operator_compound_fallback`,
  `tests/oracle/operator_compound_fallback`, and
  `tests/trace/operator_compound_fallback`; UI `compound_overload_missing`
  updated hint, `compound_fallback_result`, `compound_fallback_target`,
  `compound_fallback_moved`, exact IR snapshot `tests/ui/ir_compound_fallback`;
  prove golden `tests/prove/compound_fallback_unknown`; formatter sweep covers
  the fixtures.

### Proof-lite whole-local compound/swap slice (D048)

- **Surface/fragment:** proof-lite models built-in whole-local compound
  assignment (`x op= v` on a plain local) for the linear fragment (`+=`, `-=`,
  `*=` on modeled `Int`, including constant multiplication) and whole-local
  swap (`a, b = b, a` on two plain locals) by exchanging modeled `Int`/`Bool`
  symbols. Binary operation modeling is centralized in `eval_binary(op, left,
  right)` shared with `ExprKind::Binary`.
- **Out of fragment:** `/=`/`%=`, `Str +=`, field/list-element compound
  targets, field/list-element swap targets, and parallel assignment remain
  `unknown` and remove/havoc relevant roots (whole-local parallel assignment
  was modeled later in D049). A whole-local compound on a
  missing/out-of-fragment symbol removes the target and marks the state
  unknown; a whole-local swap with a missing symbol removes both roots and
  marks the state unknown. No HIR/MIR/LLVM/interpreter changes.
- **Tests/examples (measured 2026-12-25):** prove fixtures
  `compound_local_proved`, `compound_local_failed`, `compound_local_unknown`,
  `swap_proved`, and `swap_unknown` rewritten as a field swap to retain
  place-chain unknown coverage; full prove suite 20 cases at D048 (23 after
  D049).

### Proof-lite whole-local parallel-assignment slice (D049)

- **Surface/fragment:** proof-lite models parallel assignment when every
  target is a plain local and every RHS expression evaluates in the linear
  fragment. All RHS expressions evaluate against the pre-statement
  environment (parallel semantics), then modeled symbols are stored
  left-to-right; the reversed two-place form remains D042 swap modeling.
- **Out of fragment:** any field/list-element target or missing/
  out-of-fragment target or RHS symbol removes all target roots and marks the
  state `unknown`. No HIR/MIR/LLVM/interpreter changes.
- **Tests/examples (measured 2026-12-25):** prove fixtures `parallel_proved`,
  `parallel_local_failed`, `parallel_local_unknown`, and `parallel_unknown`
  rewritten as a field-target form to retain place-chain unknown coverage;
  full prove suite 23 cases.

### Boolean-operator slice (D050)

- Overloadable `and`/`or` via `op_and`/`op_or` (2 params, `Bool` return,
  user left operand only, no reverse forms), lowered as ordinary calls so both
  operands evaluate left-to-right without short-circuit; built-in Bool
  short-circuit stays unchanged. Canonical details/diagnostics/tests:
  `docs/decisions.md` D050.

### Proof-lite range-`for` slice (D051)

- Proof-lite analyzes `for i in start..end` with explicit invariants,
  modeling once-evaluated bounds and the hidden iteration counter (body
  assignments to the visible loop variable do not affect iteration);
  missing invariants and out-of-fragment bounds remain `unknown`. Canonical
  details/tests: `docs/decisions.md` D051.

### Proof-lite `for ... in list` slice (D052)

- Proof-lite models list lengths (`len(list)`, pure list-literal lengths, and
  arbitrary parameter list lengths) and analyzes `for x in xs` with explicit
  invariants using an arbitrary fresh `Int`/`Bool` element per iteration;
  element values/indexing, missing invariants, and out-of-fragment iterables
  remain `unknown`. Canonical details/tests: `docs/decisions.md` D052.

### Reverse-boolean slice (D053)

- `Bool and value`/`Bool or value` dispatch to reverse `op_rand`/`op_ror`
  methods on a user right type after built-in/forward dispatch, via HIR
  `ReverseCall` (left evaluated first), requiring `Bool` returns; D084/D087
  later added short-circuiting for Bool left parameters (value, `ref`, and
  `mut ref`) via HIR `ShortCircuitReverseCall`. Built-in Bool short-circuit
  unchanged. Canonical details/tests: `docs/decisions.md` D053, D084, D087.

### Proof-lite `match` slice (D054)

- Proof-lite models `match` on modeled enum/`Option`/`Result` values:
  known-variant literals run only their arm with modeled payload bindings,
  while unknown-variant values split one path per arm with a discriminant
  equality condition and fresh modeled bindings; out-of-fragment scrutinees
  and unmodeled bindings used by an arm remain `unknown`. Canonical
  details/tests: `docs/decisions.md` D054.

### Proof-lite struct/field slice (D055)

- Proof-lite models struct literals, nested field reads, and local-rooted
  field-chain `AssignPlace`/`CompoundAssign` through field-symbol structs;
  struct parameters receive fresh modeled fields, while `Str`/unmodeled
  fields, list-element places, and swap/parallel field targets stay `unknown`.
  Canonical details/tests: `docs/decisions.md` D055.

### Proof-lite field swap/parallel slice (D056)

- Proof-lite swap and parallel assignment now model local-rooted field chains
  on structs (including nested and mixed local/field targets); swap reads both
  places before writing, parallel assignment evaluates RHSs against the
  pre-statement environment and stores left-to-right; list-element places stay
  `unknown`. Canonical details/tests: `docs/decisions.md` D056.

### Proof-lite list element slice (D057)

- Proof-lite models pure list-literal element symbols for constant-index
  reads (`xs[i]`, including local constant indices and copied literals);
  parameter lists, symbolic indices, out-of-bounds constants, user-call
  literals, and list-element mutations remain `unknown`. Canonical
  details/tests: `docs/decisions.md` D057.

### Proof-lite list-element place slice (D058)

- Proof-lite place chains now carry field and constant-index list steps, so
  literal-backed list elements support assignment, compound assignment, swap,
  and parallel assignment (including nested field chains); parameter lists,
  symbolic/out-of-bounds indices, and unmodeled fields stay `unknown`.
  Canonical details/tests: `docs/decisions.md` D058.

### Proof-lite clone slice (D059)

- Proof-lite evaluates `.clone()` on modeled values as an independent symbolic
  copy (compiled list/struct/enum/Int values), enabling clone-backed reads and
  `match` scrutinees while keeping unmodeled values unknown. Canonical
  details/tests: `docs/decisions.md` D059.

### Proof-lite string slice (D060)

- Proof-lite models string values by UTF-8 byte length (`len`, literals,
  parameters, struct fields, `+`, whole-local/field `+=`); string equality
  and contents remain `unknown`. Canonical details/tests:
  `docs/decisions.md` D060.

### Proof-lite parameter-list element slice (D061)

- Proof-lite constant-index reads of parameter-backed `List[Int]`, `List[Bool]`,
  and `List[Str]` yield deterministic per-(parameter, index) element symbols
  (repeated reads agree, distinct indices differ); symbolic indices, nested or
  aggregate elements, and parameter-list writes stay `unknown`. Canonical
  details/tests: `docs/decisions.md` D061.

### Proof-lite string equality slice (D062)

- Proof-lite retains literal-backed string contents (up to 256 bytes for
  concatenation) and proves `==`/`!=` for literal strings, literal
  concatenations, struct fields, and clones; equality involving unknown
  contents remains `unknown`. Canonical details/tests: `docs/decisions.md`
  D062.

### Proof-lite parameter-list write slice (D063)

- Proof-lite parameter-backed `List[Int]`/`List[Bool]`/`List[Str]` elements
  support constant-index assignment, compound assignment, swap, and parallel
  targets via per-list overrides; reads see overrides, other indices keep
  deterministic D061 symbols, `.clone()` copies overrides, and symbolic/
  aggregate/out-of-range places stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D063.

### Proof-lite enum-like list element slice (D064)

- Proof-lite constant-index parameter-list elements of type `Option`, `Result`,
  or a user enum read as deterministic-discriminant unknown variants, accept
  literal variant overrides, and support `match` payload binding/writes;
  struct and nested-list elements remain `unknown`. Canonical details/tests:
  `docs/decisions.md` D064.

### Proof-lite struct list element slice (D065)

- Proof-lite parameter-list elements with supported struct types use
  deterministic field symbols for field reads and support whole/field/compound/
  swap/parallel writes, `Str` field contents, and list-field lengths; nested
  struct/list elements, symbolic indices, and large indices stay `unknown`.
  Canonical details/tests: `docs/decisions.md` D065.

### Proof-lite constant `±1` division/modulo slice (D066)

- Proof-lite models `Int` `/` by constant `1`/`-1` (identity/negation) and `%`
  by constant `±1` (zero); other constant, zero, and variable divisors stay
  `unknown`. Canonical details/tests: `docs/decisions.md` D066.

### Proof-lite non-negative length slice (D067)

- Proof-lite assumes `0 <= len` for modeled parameter, fresh/havoc, and fresh
  struct-field list/string lengths; deterministic list-element/field length
  symbols remain unconstrained (extended to all lengths by D068). Canonical
  details/tests: `docs/decisions.md` D067.

### Proof-lite tagged length slice (D068)

- Modeled list/string length variables use a tagged 64-bit id namespace and
  the solver enforces `0 <= len` for all of them, including deterministic
  parameter-list element and struct field lengths. Canonical details/tests:
  `docs/decisions.md` D068.

### Proof-lite nested struct-element slice (D069)

- Proof-lite parameter-list struct elements model nested struct fields up to
  three field steps with deterministic 64-bit field-path symbols; deeper
  paths, nested list elements, and symbolic indices stay `unknown`. Canonical
  details/tests: `docs/decisions.md` D069.

### Proof-lite field-list element slice (D070)

- Constant-index elements of `List` fields on parameter-list struct elements
  use deterministic element symbols for reads/writes/compound/swap/parallel,
  literal overwrites, string equality, and lengths; field lists of struct
  elements, symbolic indices, and nested lists stay `unknown`. Canonical
  details/tests: `docs/decisions.md` D070.

### Proof-lite field-path encoding fix (D071)

- Fixed a D070 collision where leading-zero field paths shared ids; field
  paths now use depth-prefixed payloads with a 256-field-index cap, and
  `nested_struct_failed/distinct_paths` guards against regression. Canonical
  details/tests: `docs/decisions.md` D071.

### Proof-lite nested-list element slice (D072)

- Depth-2 `List[List[T]]` parameter list elements and inner lengths are
  modeled with nested deterministic ids for scalar/string/option/result/enum
  inner types; depth-3 lists, nested lists of structs, symbolic indices, and
  field lists of structs stay `unknown` (extended through three inner index
  steps by D073). Canonical details/tests: `docs/decisions.md` D072.

### Proof-lite nested-list depth slice (D073)

- Nested-list ids use explicit depth-prefixed paths supporting up to three
  inner index steps (four nested list levels); five-level lists, nested lists
  of structs, symbolic indices, and field lists of structs stay `unknown`.
  Canonical details/tests: `docs/decisions.md` D073.

### Front-end no-panic corpus slice (D074)

- Added a deterministic corpus test running malformed, truncated, mutated,
  and pseudo-random sources through `compile_to_hir` and `compile_to_mir`.
  Canonical details/tests: `docs/decisions.md` D074.

### Proof-lite unified mixed path slices (D075)

- Replaced the separate field/field-list/nested-list deterministic symbol
  namespaces with one `PATH_VAR_TAG` path encoding: base parameter-list
  element (index `< 4096`) plus up to four field/index path steps (each
  `< 256`). Models field-list-of-struct, `List[List[Struct]]` fields, nested
  lists of structs, five-level nested-list lengths, and four-step struct
  chains for reads/writes/compound/swap/parallel; symbolic indices, paths
  deeper than four steps, per-step indices `>= 256`, base indices `>= 4096`,
  and recursive/over-budget shapes stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D075.

### Proof-lite bounds slice (D076)

- Constant-index reads/writes on modeled lists now assume
  `index + 1 <= len(list)` on non-trapping paths through expression, place,
  branch, loop, `print` argument, `assert`, and clause/invariant evaluation;
  short-circuited `and`/`or` right-operand bounds are conditional so skipped
  reads add no assumption. Canonical details/tests: `docs/decisions.md` D076.

### Proof-lite constant-divisor div/mod slice (D077)

- `/` and `%` by any non-zero constant divisor now use exact constant folding
  or linear quotient/remainder constraints with truncation-toward-zero sign
  rules; variable/zero divisors and integrality-heavy solver-limit obligations
  stay `unknown`. Canonical details/tests: `docs/decisions.md` D077.

### Proof-lite integer tightening slice (D078)

- Fourier–Motzkin rows are normalized to primitive integer coefficients with
  a floored right-hand side (exact for integer variables), and duplicate
  coefficient rows keep the tightest bound; quotient/remainder identities such
  as `x / 2 * 2 + x % 2 - x == 0` and `x / 2 == x / 2` now prove, while
  variable/zero divisors, non-linear arithmetic, and expansion/node-limit
  obligations stay `unknown`. Canonical details/tests: `docs/decisions.md`
  D078.

### Reverse compound fallback slice (D079)

- Built-in local compound targets (`Int`, `Bool`, `Str`, `List[T]`) whose
  built-in compound rule does not apply now dispatch to reverse binary
  operator methods (`op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod`) on a
  user RHS type and desugar to `target = target op value` via HIR
  `ReverseCall` + assignment; result mismatch, missing methods, and field
  targets keep explicit `E0004` diagnostics. Canonical details/tests:
  `docs/decisions.md` D079.

### Proof-lite string origin slice (D080)

- Unknown-content `Str` symbols now carry structural content origins
  (`Atom` per independent unknown string, `Lit` content, `Concat` of
  origins), so reflexive equality/inequality, copies/clones, deterministic
  field/list-element self-comparisons, empty-string concat identities, and
  identically built concatenations prove, while distinct or mixed
  unknown/literal contents stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D080.

### Proof-lite flattened string origins slice (D081)

- Concatenation origins are flattened into a component sequence with empty
  literals dropped and adjacent literals merged, so associativity, empty
  identity, and literal regrouping prove while mismatched regrouping stays
  `unknown`. Canonical details/tests: `docs/decisions.md` D081.

### Proof-lite length-aware string equality slice (D082)

- Unknown/different-origin string equality is modeled as equal byte lengths
  plus an opaque content predicate; length mismatch proves `!=` and refutes
  `==`, while equal-length unknown content and failed counterexamples still
  depending on the opaque predicate stay `unknown`. Canonical details/tests:
  `docs/decisions.md` D082.

### Deterministic opaque string predicate slice (D083)

- Opaque string-content predicates are interned by canonicalized origin
  pairs, so repeated and symmetric unknown-content comparisons share one
  predicate (`requires s == t` proves `s == t`, `t == s`, and `s != t`
  false), while unrelated comparisons remain `unknown`. Canonical
  details/tests: `docs/decisions.md` D083.

### Short-circuit reverse boolean slice (D084)

- Reverse `op_rand`/`op_ror` calls with a value `Bool` left parameter now
  short-circuit through HIR `ShortCircuitReverseCall` lowered to an existing
  MIR `If` + call: the left Bool is evaluated once, `False and value` /
  `True or value` skip the receiver/call, and forward overloads or ref-Bool
  left parameters stay eager. Canonical details/tests: `docs/decisions.md`
  D084.

### Proof-lite literal conflict slice (D085)

- Opaque string predicates sharing one non-literal origin with distinct
  literal contents now get pairwise not-both implications, so assuming
  `s == "abc"` refutes `s == "abd"` and proves `s != "abd"` (including
  concatenation origins), while opaque-dependent failures remain `unknown`.
  Canonical details/tests: `docs/decisions.md` D085.

### Proof-lite equality congruence slice (D086)

- Compared string origins are enrolled (up to 12) and new triples get
  equality-congruence clauses over interned pair predicates, so chained
  assumed equalities (`s == t; t == u` proves `s == u`), shared-literal
  equalities, literal cancellation, and conflict composition prove, and D085
  literal conflicts are the shared-anchor special case; unrelated third
  origins stay `unknown`. Canonical details/tests: `docs/decisions.md` D086.

### Ref-Bool reverse boolean short-circuit slice (D087)

- Reverse `op_rand`/`op_ror` now short-circuit for `Bool` left parameters in
  value, `ref`, and `mut ref` modes: the left value is read once, decisive
  `False and` / `True or` skips the receiver/call, and a taken call passes a
  copy or call-scoped reference according to the parameter mode. Non-Bool
  left parameters remain eager `ReverseCall` (fixing D084's over-broad
  classification). Canonical details/tests: `docs/decisions.md` D087.

### Proof-lite string cancellation slice (D088)

- Opaque string pair predicates now intern after canceling matching literal
  prefix/suffix characters from both origin sequences, so concatenation
  equalities cancel to core origin equalities in both directions (including
  literal splitting and repeated cancellation); mismatched or non-literal
  boundaries stay `unknown`. Canonical details/tests: `docs/decisions.md`
  D088.

### Proof-lite empty-string equality slice (D089)

- Comparisons with an empty literal now use length equality directly (the
  empty string is the unique length-zero string) without an opaque predicate,
  proving `len(s) == 0` ↔ `s == ""`, non-empty `!= ""`, and empty-concat
  length facts; non-empty known-length and unknown-vs-unknown length-zero
  comparisons keep their opaque/`unknown` behavior. Canonical details/tests:
  `docs/decisions.md` D089.

### Proof-lite origin-piece cancellation slice (D090)

- Origin pairs now also cancel matching non-literal `Atom` pieces at prefix/
  suffix boundaries, alongside literal character cancellation, so
  `s + t == u + t` proves `s == u` and repeated piece matches cancel; two
  always-false `s + "a" == s + "b"`-style cases now report honest `failed`.
  Canonical details/tests: `docs/decisions.md` D090.

### Proof-lite empty-string-after-cancellation slice (D091)

- When origin cancellation leaves the empty literal on either side
  (`s + "a" == "a"` cancels to `s == ""`), the equality predicate returns
  true before enrolling origins/axioms so the length conjunct decides the
  comparison. This proves `len(s) == 0` ↔ `s + "a" == "a"` and
  `len(s) > 0` ↔ `s + "a" != "a"`, while unconstrained `s + "a" == "a"` now
  reports honest `failed`; non-empty cores remain opaque/`unknown`. Canonical
  details/tests: `docs/decisions.md` D091.

### Proof-lite concatenation-congruence slice (D092)

- Equal-piece-count concatenation origins now emit a forward component-wise
  congruence implication (`s == t` proves `s + t == t + s`, and
  `s == t, t == u` proves `s + t == t + u`), while concatenation origins stay
  out of the global twelve-origin transitivity closure and targeted
  concat-to-atomic transitivity preserves `s + t == u; u == v` →
  `s + t == v`. Transitivity through multiple concatenation origins and
  differing piece partitions remain `unknown`. Canonical details/tests:
  `docs/decisions.md` D092.

### Proof-lite tracked-concat transitivity slice (D093)

- Up to twelve concatenation origins are tracked separately for transitivity:
  mixed concat/atomic comparisons emit triples over the combined tracked
  origins, and concat-vs-concat comparisons emit all-concat triples only. This
  proves chains such as `s + t == u + v; u + v == w` → `s + t == w`, the
  all-concat double chain, and mixed atomic continuations while preserving
  D092 verdicts. Canonical details/tests: `docs/decisions.md` D093.

### Proof-lite boolean-unit-propagation slice (D094)

- `sat_bf` now propagates top-level boolean unit conjuncts to a fixed point
  (substituting forced literals through all conjuncts) before NNF/DNF,
  preserving satisfiability and leaving `CUBE_CAP` and the opaque downgrade
  unchanged. This unlocks two-premise four-origin concatenation congruence
  and its suffix-cancelled variant that previously overflowed cube expansion;
  a six-origin three-pair case remains `unknown` (D096 later proves it via
  linear-cube pruning). Canonical details/tests: `docs/decisions.md` D094.

### Proof-lite DNF linear-feasibility pruning slice (D096)

- `Nnf::And` parts are processed in deterministic order (constants, linear
  constraints, literals before nested conjunctions/disjunctions), and
  `product_cubes` drops partial cubes whose accumulated linear constraints are
  infeasible using the existing `integer_feasible` solver. `Unknown`
  feasibility retains the cube, `CUBE_CAP`/boolean unit propagation/opaque
  downgrade are unchanged, and an empty conjunction cube list short-circuits
  to unsatisfiable. This proves the six-origin three-pair concatenation
  congruence and its suffix variant while preserving all prior verdicts.
  Canonical details/tests: `docs/decisions.md` D096.

### Recursive C-ABI nested list slice (D097)

- **Surface/type validation:** `is_c_abi_type` is recursive: `Int`, `Bool`,
  `Str`, and `List[T]` when `T` is C-ABI-supported. `extern "C"`/`export "C"`
  parameters and returns accept any finite nesting (`List[List[Int]]`,
  `List[List[Str]]`, `List[List[List[Bool]]]`); struct/enum/`Option`/`Result`
  elements (for example `List[Box]`) remain `E0009`, as do references and all
  lists on the native Rust ABI. The `E0009` help strings now read
  ``supported C ABI types are `Int`, `Bool`, `Str`, and nested `List[T]` of
  them``; UI rejection fixtures use `List[Box]`.
- **IR/ownership:** `%T.CList` elements are `%T.CList` for nested lists,
  `%T.CStr` for `List[Str]`, and contiguous scalars for `List[Int]`/
  `List[Bool]`. `emit_cabi_list_from_snake` and `emit_snake_list_from_cabi`
  recurse on the element type; every level's element array and each `Str`
  leaf buffer transfer ownership (non-owned snake strings cloned with
  `snake_str_clone`, replaced arrays freed, loops use SSA `phi` indices).
  Hosts free every returned nested array and string buffer with `snake_free`;
  empty lists may be `{null, 0}` and zero-size allocations use `snake_alloc`.
  `llvm_ty_name` strips only one list/option/result key prefix via
  `strip_prefix`, so nested internal types are `%T.L_L_Int`/`%T.L_L_Str`
  instead of colliding as `%T.L_Int`. Scalar-list conversions are unchanged,
  no runtime symbols are added, and the same wrappers apply to wasm32 C
  exports (16-byte stride for nested `%T.CList`/`%T.CStr` elements).
- **Interpreter/proof:** unchanged (extern boundary trap; out of proof-lite
  fragment).
- **Tests/examples:** resolver unit test `resolves_c_abi_nested_lists` plus
  updated `resolves_c_abi_*` tests; `tests/ui/extern_types`/`export_types`
  updated; `tests/interop/input.snake` + `examples/rust_bridge/src/lib.rs`
  cover nested `Int` sum/roundtrip and nested `Str` join/wrap (bridge ABI
  structs derive `Clone, Copy`, leak-checked frees);
  `tests/rust_to_snake/{a.snake,b.snake,host.rs,expected.ll}` cover nested
  echo/make/length/join/empty-list exports with `snake_runtime_finish` leak
  checks; `tests/wasm/{library.snake,host.mjs,expected.ll,expected.stdout}`
  cover nested wasm32 sum/make/str-make/str-join with 17 exports and
  regenerated snapshots.
- **Tests (measured 2026-12-26):** host `clang-19` 19.1.7: 77 compiler unit
  tests, 97 UI cases, 20 run cases, 35 oracle cases, 19 trace cases, 94 prove
  cases, plus all CLI/interop/wasm suites; `cargo fmt --all -- --check` clean.
  Clang 20/23 container legs were re-measured after D099 — see `docs/ci-matrix.md`.

### Proof-lite string-origin boundary-conflict slice (D098)

- `str_equality_predicate` checks, after `str_cancel_pair`, whether the
  remaining flattened origins have fixed leading or trailing literal
  characters that disagree; such origins are contradictory (`Const(false)`),
  so impossible concatenation equalities such as `s + "!" == "abc?"`,
  `"!" + s == "?abc"`, and `s + "a" == t + "b"` make the enclosing path
  unsatisfiable. Boundaries that are unknown or matching keep the existing
  opaque-predicate behavior; all other proof-lite mechanisms are unchanged.
  This moves two `str_eq_unknown` cases to `proved` and adds
  prefix/both-boundary/multi-char conflict cases (84 proved, 12 unknown, 11
  failed; fixture stderr stays empty). Canonical details/tests:
  `docs/decisions.md` D098.

### Proof-lite bounded DPLL fallback slice (D099)

- `sat_bf` uses a bounded deterministic DPLL-style search
  (`DPLL_DEPTH_LIMIT = 16`, `DPLL_NODE_LIMIT = 256`): each node propagates
  boolean units and tries DNF; when DNF exceeds `CUBE_CAP`, it branches on the
  smallest Boolean variable, returning `Sat` if any branch is `Sat`, `Unsat`
  only if both branches are `Unsat`, and `Unknown` on depth/node exhaustion.
  This decides a nine-variable tautology conjunction as `failed`; a
  25-variable variant stays `unknown` at the limit; all prior verdicts are
  unchanged. Canonical details/tests: `docs/decisions.md` D099.

### Scalar C-ABI `Option` slice (D100)

- `is_c_abi_type` accepts scalar `Option[Int]`/`Option[Bool]`; list elements
  remain scalar/string types and nested lists (`List[Option[Int]]` rejected),
  and non-scalar/`Option` on native Rust ABI remain `E0009`. Layout is
  `%T.COption = { i64, i64 }` (tag 0 `Some`, tag 1 `None`; payload `i64` or
  zero-extended `Bool`, `0` for `None`), emitted only when used. Conversion
  helpers normalize tags/payloads and apply to extern calls, C exports, and
  wasm32 (flattened two `i64` params, 16-byte sret). Option values are copy
  values, so no ownership/drop changes apply. Canonical details/tests:
  `docs/decisions.md` D100.

### Affine C-ABI `Option[Str]` slice (D101)

- `is_c_abi_type` accepts `Option[Str]` alongside `Option[Int]`/`Option[Bool]`;
  list elements still exclude options, and `Option[List[...]]`,
  `Option[Result[...]]`, aggregates, references, and native Rust ABI options
  remain `E0009`. `%T.COptionStr = { i64, %T.CStr }` (tag 0 `Some`, tag 1
  `None`) is emitted only when used. Extern arguments move the snake value and
  transfer owned buffers/clone non-owned strings; returns transfer CStr
  buffers into owning snake strings; C export wrappers take/return owned
  buffers. Native SysV declarations/wrappers use `sret`/`byval` for the
  24-byte aggregate with entry-allocated call slots; wasm32 keeps flattened
  `(tag, ptr, len)` parameters and 24-byte sret returns. Canonical
  details/tests: `docs/decisions.md` D101.

### Affine C-ABI `Option[List[T]]` slice (D102)

- `is_c_abi_type` accepts `Option[List[T]]` when `T` is a supported list
  element type; list elements still exclude options (`List[Option[...]]` and
  `Option[List[Option[...]]]` rejected), and nested options/`Result`/
  aggregates/native Rust ABI options remain `E0009`. `%T.COptionList = { i64,
  %T.CList }` (tag 0 `Some`, tag 1 `None`) is emitted only when used and
  pulls in `%T.CList`; conversion reuses recursive D036/D095/D097 list
  ownership transfer. Native SysV `sret`/`byval` handling records per-type
  call slots (mixing `Option[Str]` and `Option[List[T]]` works); wasm32 keeps
  flattened `(tag, ptr, len)` parameters and 24-byte sret returns. Canonical
  details/tests: `docs/decisions.md` D102.

### Scalar C-ABI `Result[ok, err]` slice (D103)

- `is_c_abi_type` accepts `Result[ok, err]` only when both payloads are
  `Int` or `Bool`; `Result[Int, Str]`/`Result[Str, Int]`, `List[Result[...]]`,
  `Option[Result[...]]`, aggregates, references, and native Rust ABI
  `Result` remain `E0009`. `%T.CResult = { i64, i64 }` (tag 0 `Ok`, tag 1
  `Err`, payload `i64` or normalized `Bool`) is emitted only when used. The
  type is copy, so no ownership/drop changes apply. Native SysV passes/returns
  it directly (like D100 scalar options); wasm32 flattens `(tag, payload)`
  parameters with a 16-byte sret return. Canonical details/tests:
  `docs/decisions.md` D103.

### Affine C-ABI `Result[Str, Str]` slice (D104)

- `is_c_abi_type` accepts `Result[Str, Str]` alongside D103 scalar results;
  mixed scalar/string payloads, `List[Result[...]]`, `Option[Result[...]]`,
  aggregates, references, and native Rust ABI `Result` remain `E0009`.
  `%T.CResultStr = { i64, %T.CStr }` (tag 0 `Ok`, tag 1 `Err`) is emitted only
  when used and follows D101 affine string ownership (move/transfer, clone
  non-owned, inactive payload normalization). Native SysV uses shared
  `sret`/`byval` large-aggregate slots; wasm32 flattens `(tag, ptr, len)`
  parameters with a 24-byte sret return. Canonical details/tests:
  `docs/decisions.md` D104.

### Repository development tool slice (D105)

- `crates/devtool` builds the std-only `snake-dev` binary (no third-party
  dependencies, no public `snake` CLI flags): `refresh [--check]` regenerates
  exact UI/LLVM snapshots from the compiler library; `counts
  [--check|--write]` derives compiler unit tests, UI/run/oracle/trace/prove
  case counts, and wasm C exports, updating the marked block in this file;
  `audit` checks decision headings/body/unique contiguous ids (file order not
  enforced because D051/D052 were backfilled after D053), `DNNN` references,
  ranges, current-suite markers, diagnostic codes, fixture layout, snapshot
  presence, and counts freshness. Canonical details/tests:
  `docs/decisions.md` D105.

### Generics and meta-programming status (D106)

- **Generics today:** built-in `List[T]`, `Option[T]`, and `Result[T, E]`
  plus top-level generic functions (`def f[T](...)`, D111) and generic
  instance methods/associated functions on concrete user structs/enums (D122)
  work end-to-end. Generic templates are checked with `Ty::Param`, then
  monomorphized at the end of resolution in `crates/compiler/src/mono.rs`
  into concrete HIR with reusable `name[Type, ...]` functions and
  `<template_symbol>__<mangle>` symbols (depth 16 / 256 instances). D123 adds
  explicit call-site type arguments (`f[Int](...)`, `value.method[Int](...)`,
  `Type.name[Int](...)`) that build the monomorphization substitution directly
  and are carried on HIR calls through `mono.rs`. Generic structs/enums,
  generic operator methods, and trait bounds remain deferred; user
  struct/enum type arguments still report “type `X` does not take type
  arguments” with the “generic structs and enums are not supported yet” hint
  (`crates/compiler/src/resolve.rs`). UI/resolver fixtures cover generic
  member/export/main/duplicate/conflict/uninferable/depth/ABI rejection plus
  exact IR symbols and explicit type-argument diagnostics.
- **Meta-programming today:** no language-level macros, `comptime`/const
  evaluation, reflection, derives, or syntax extensions; this remains a
  prototype non-goal. `snake-dev` (D105) is repository development tooling,
  not user meta-programming; `docs/research-notes.md` has no craftkit/meta
  section and D105 is the recorded survey outcome.
- **Future goal:** generic structs/enums, generic operator methods, and
  traits/bounds (the first slice of top-level generic functions and
  monomorphization is D111, generic member methods/associated functions are
  D122, and explicit call-site type arguments are D123; later slices need
  their own decisions covering inference/substitution,
  ownership/operator/method behavior, interpreter/proof-lite behavior, ABI
  rules, and tests).
  Language-level meta-programming remains non-goal unless a new decision
  chooses a bounded mechanism; keep repository automation in `snake-dev`.
- **Forward-engineering guardrails (avoid wasted effort):** centralize
  type/ABI classification (shared `Ty` helpers or one table; consolidate the
  duplicated `resolve.rs`/`llvm_ir.rs` ABI predicates when that path is next
  touched), keep generic recursion behind helpers, keep parser/resolver/
  backend stage boundaries, lock generic diagnostics with fixtures before the
  next type-system slice, and do not add ad-hoc macro-like source rewriting
  or codegen hooks. Full decision and rationale: `docs/decisions.md` D106;
  roadmap: `docs/plan.md` “Future goals”.

### Post-M4 direction review (D107)

- **Review basis:** Tern/ax/LNSL surveys (`docs/meta-survey-*.md`), D106
  state/guardrails, and GHC/Zig/Rust LLVM backend architectures (direct
  source plus local offline `ontology-anything` extraction of Rust’s
  `rustc_codegen_llvm`/`rustc_codegen_ssa`; no dependency added). Full
  findings: `docs/research-notes.md`; decision: `docs/decisions.md` D107.
- **Recorded direction:** keep the single textual LLVM backend and external
  Clang driver. The immediate enabling slice is a typed textual LLVM IR
  module/builder layer inside `snake-compiler`, separate MIR-to-backend
  lowering from text printing, a Clang/LLVM version/feature gate tested
  across 19/20/23, and one type/ABI classification/naming path (also the
  D106 consolidation candidate). Preserve existing IR semantics/snapshots;
  no public CLI change in that refactor. Do not add LLVM C API bindings/JIT/
  second backend.
- **After the substrate:** (1) named modules/separate compilation with stable
  symbol identity/mangling, visibility/imports, and module object caching
  (implemented in D109/D110); (2) user-defined generics and monomorphization
  under D106 (first slice implemented in D111; generic methods/associated
  functions implemented in D122; explicit call-site type arguments implemented
  in D123; generic structs/enums and traits remain).
- **Meta-programming:** tracked as a gated future direction, not an
  implemented feature. Prerequisites include module/stable declaration
  identities, a deterministic budgeted/capability-limited typed evaluator,
  typed syntax values with hygiene/provenance, inspectable expansions, and
  caching; levels progress from pure compile-time values/types to reflection/
  derive, then typed quote/splice, with delimited syntax blocks deferred.
  No textual macro substitution, proc-macro second dialect, or hidden codegen
  hook. Token compression, delta-editing/CSG, rewrite algebra, and LCI-style
  public context interfaces require measured total-token/task evidence and
  a new decision; repository automation stays in `snake-dev`.
- **Next action:** the typed textual LLVM IR substrate was implemented in
  D108, named modules/visibility/stable symbols in D109, separate compilation
  with module object caching for multi-module native executables in D110,
  generic functions with monomorphization in D111, generic instance
  methods/associated functions in D122, and explicit call-site type arguments
  in D123 (see below). Remaining generics work (generic structs/enums, traits)
  and staged
  meta-programming need their own recorded decisions and tests. Do not start
  them without those decisions.

### Typed textual LLVM IR substrate (D108)

- **Implemented:** `crates/compiler/src/llvm_ir/ir.rs` defines the typed
  textual LLVM IR model (module, named types, types, values, linkage,
  parameter/return attributes, call arguments, function attributes,
  constants, globals, declarations, instructions, blocks, functions) and a
  canonical printer; `llvm_ir.rs` keeps MIR lowering and now builds typed
  model values instead of formatting raw instruction strings. `abi.rs`
  centralizes C/Rust ABI classification shared by the resolver and emitter;
  `llvm_version.rs` parses `clang --version`, enforces the measured range
  `[19.0.0, 24.0.0)`, and checks required textual-IR features in
  `driver.rs` before compiling.
- **Snapshots/behavior:** existing IR snapshots are unchanged except two
  refreshed goldens (`tests/ui/ir_m2`, `tests/ui/ir_enum_methods`) where an
  empty payload struct now canonicalizes `{  }` to `{}`; no public CLI change.
  New unit tests cover the IR model/printer, version parser/feature gate,
  and ABI classification.
- **Verification:** `snake-dev audit`, `counts --check`, `refresh --check`,
  `git diff --check`, and `./scripts/ci.sh clang-19` are green on the host.
  `clang-20` 20.1.8 and `clang-23` 23.1.9 (with `lld-20`/`lld-23`) were
  installed from `apt.llvm.org/focal`, and `./scripts/ci.sh clang-20 clang-23`
  then passed both full workspace legs on the host (measured after D108; see
  `docs/ci-matrix.md`). Timings are appended to `docs/benchmarks.md` (no
  budget).
- **Frontier ordering:** named modules/visibility/stable symbols are
  implemented in D109 and separate compilation/module object caching for
  multi-module native executables in D110; next is user generics
  monomorphization (D106), then gated staged meta-programming (D107).

### Named modules, visibility, and stable symbols (D109)

- **Syntax/identity:** optional first-line `module <name>` (else file stem);
  ASCII identifier module names unique program-wide, `prelude` reserved for
  the embedded module. `pub` prefixes top-level `def`/`struct`/`enum`
  declarations including methods (`pub def Type.m`); `export` remains an
  independent host-ABI boundary and does not make a name importable.
  Imports (`import "relative.snake"` / `import prelude`) bring only direct
  `pub` top-level names and are non-transitive; collisions with local,
  extern, or other imported names are `E0008`, private names are absent
  (`E0003`). User type names stay program-global; methods must live in their
  owner type's module and public methods/fields/signatures cannot expose
  private user types; `main` and `test` blocks are entry-module-only; `extern`
  declarations stay program-global and unique; `export` symbols are unique
  program-wide (`E0003`).
- **Loader:** `lib.rs` builds a module graph from normalized paths/direct
  imports (dedup, cycle/missing/absolute/empty diagnostics preserved), then
  hands `ModuleInput`s/import edges to `resolve::resolve_modules`.
  `resolve::resolve` keeps the single-module wrapper for unit tests.
- **Symbols/backend:** HIR/MIR `Function` adds `module` and `symbol`.
  Entry-module functions keep `snake_fn_<name>` (including synthetic `main`
  and tests); non-entry functions use
  `snake_fn_m<len>_<module>_<name>`, with program-wide collision checks;
  `export` wrappers keep unmangled external names and call the internal
  symbol. `llvm_ir.rs` defines/calls via `function.symbol`; interpreter trace,
  prove reports, and contract text keep source function names.
- **Fixtures/tests:** UI diagnostics `module_private_function`,
  `module_public_exposes_private`, `module_duplicate_name`,
  `module_import_conflict`, `module_private_method`, `module_not_transitive`,
  `module_duplicate_type`, `module_method_foreign_type`; exact IR snapshot
  `ir_modules`; run fixture `modules_public`; parser/formatter unit tests.
  Existing import fixtures (`tests/run/m3_import`,
  `tests/oracle/m3_import_contract_fail`) mark helpers `pub`; the prelude is
  module `prelude` with `pub def min`/`max`/`abs`. Single-file snapshots stay
  byte-identical.
- **Deferred:** qualified module call syntax, re-exports/globs/aliases,
  field-level visibility, per-module type identity; separate compilation for
  libraries/wasm/crates/`emit` (implemented for multi-module native
  executables in D110).

### Separate compilation and module object cache (D110)

- **Scope:** native executable `build`/`run` for programs with more than one
  code-bearing module (the imported embedded prelude counts). Single-module
  programs, `emit`, `--library`, `wasm32-unknown-unknown`, and `--rust-crate`
  keep the whole-program IR path and existing single-object behavior; links
  still bypass caching per D030.
- **Emitter:** `llvm_ir::emit_module` / `emit_modules` emit one scoped native
  executable IR text per code-bearing module in stable first-appearance order.
  Each module defines only its own MIR functions/export wrappers, all type
  definitions, runtime/extern declarations, private string/trap globals, and
  internal `snake_drop_*`/`snake_clone_*` helpers; it declares other modules'
  stable function symbols through the typed `Module::snake_declarations` list
  and emits `@main` only in the entry module. `code_module_names` exposes the
  ordered module names without emitting IR.
- **Driver/cache:** module objects compile via `clang -O0 -g -c` and cache
  atomically as `obj-<digest>` keyed by module object format, module IR,
  Clang path/version, and compile flags (runtime identity is excluded because
  objects only reference runtime symbols). Multi-module executables cache
  atomically as `exe-<digest>` keyed by ordered `(module name, IR)` pairs,
  Clang path/version, runtime identity, and flags under the D030 cache
  root/controls; a changed module recompiles only its object and relinks.
  Linked multi-module builds compile fresh objects and bypass both caches.
- **Fixtures/tests:** `llvm_ir` unit test covers scoped definitions,
  cross-module `snake_fn_m<len>_*` declarations, internal drop helpers, and
  entry-only `@main`; `crates/cli/tests/modules.rs` covers cold 3-object
  compile (app/util/prelude), cache contents, warm build/run (`--version`
  only), entry-module edit recompiling exactly one object and relinking, and
  linked-build cache bypass with correct output. Existing `cache.rs` tests
  remain unchanged and green.
- **Deferred:** separate compilation/object caching for libraries, wasm32,
  generated Rust crates, and `emit`; dependency-graph invalidation beyond
  content-addressed per-module IR; qualified module call syntax;
  re-exports/globs/aliases; field-level visibility; per-module type identity.

### Generic functions and monomorphization (D111)

- **Surface:** top-level `def f[T](...)` / `def pair[A, B](...)` type
  parameters; validation rejects duplicate/conflicting names and generic
  methods/exports/`main`; generic structs/enums remain parser/type-rejected.
  Type parameters substitute through parameter/return/local annotations and
  nested built-ins. Calls infer from value/ref arguments and expected result
  type; uninferable calls and conflicts diagnose at the call site.
- **Compiler:** resolver type-checks generic bodies with `Ty::Param`;
  `crates/compiler/src/mono.rs` runs at the end of resolution, substitutes
  templates, rebuilds calls, reuses instances by `(template, type_args)`,
  and emits concrete HIR only (`name[Type, ...]`, symbol
  `<template_symbol>__<I|B|S|N|L...|O...|R...|S<len>_<name>|E<len>_<name>>`).
  Budgets are 16 nested levels and 256 instances per program. D110 module
  prefixes are preserved; instances stay in their defining module and cannot
  be exported. Borrow/drop/MIR/interpreter/proof-lite/LLVM consume concrete
  HIR unchanged; contract clause spans/text stay from the template.
- **Fixtures/tests:** parser/resolver unit tests (96 total compiler tests),
  UI diagnostics `generic_method`, `generic_export`, `generic_main`,
  `generic_duplicate_param`, `generic_uninferable`,
  `generic_argument_conflict`, `generic_unknown_type_param`,
  `generic_depth_limit`, `generic_user_type_args`, exact IR snapshot
  `ir_generics`; run `generic_functions`/`generic_modules`, oracle
  `generic_functions`, trace `generic_functions`, prove `generic_contract`.
- **Deferred:** generic structs/enums, traits/bounds, generic operators on
  substituted types, and generic C/native ABI signatures. (D122 implements
  generic instance methods and associated functions on concrete structs/enums;
  D123 implements explicit call-site type arguments.)

### Generic instance methods and associated functions (D122)

- **Surface:** `def Type.method[T](self: ...)` and `def Type.name[T](...)`
  on concrete structs/enums accept type parameters validated like D111
  (duplicates/built-in-or-user type collisions). Receiver types stay the
  concrete owner; type parameters may appear in non-receiver annotations,
  nested built-ins, and `ref`/`mut ref` parameters. Generic operator methods
  are rejected (`E0003`). Inference comes from value/ref arguments and the
  expected result type; uninferable/conflicting calls report `E0003`/`E0004`;
  explicit call-site type arguments are added in D123, and generic members
  remain internal.
- **Pipeline:** D111's argument-inference logic is shared by generic
  function/method/associated calls (associated resolution now threads the
  expected type). Resolution still emits a template `Callee::Function(id)`
  with a substituted concrete result type; `mono.rs` materializes concrete
  instances with `name[Type...]` and `<template_symbol>__<mangle>` symbols
  through the existing depth/instance budgets and collision checks. No
  runtime, ABI, CLI, or wasm changes; pre-D122 IR snapshots stay byte-identical.
- **Tests:** resolver unit test covers struct/enum methods, associated
  functions, expected-result inference, `ref` generic arguments, nested calls,
  symbol names, and operator/uninferable/conflict diagnostics (117 compiler
  unit tests total). UI `ir_generic_methods` exact IR snapshot and
  `generic_method_bad` diagnostics; run/oracle `generic_methods_run` is a
  two-module fixture exercising imported `pub` generic methods/associated
  functions, ownership, `mut ref`, and Option returns; trace
  `generic_methods_trace` shows concrete instance names; prove
  `generic_method_contract` reports proved concrete instances.
- **Deferred:** generic structs/enums, generic operator methods, traits/
  bounds, generic exports/ABI signatures, and generic externs (explicit
  call-site type arguments are implemented in D123).

### Explicit call-site type arguments (D123)

- **Surface:** generic callees accept explicit type arguments immediately
  before the call parentheses: `f[Int, Str](args)` for top-level functions,
  `value.method[Int](args)` for instance methods, and
  `Type.name[Int](args)` for associated functions. The list supplies every
  declared type parameter in declaration order (partial/mixed lists are
  rejected); type annotations resolve through normal rules in the current
  type scope, including enclosing generic-function type parameters, and must
  not be `None` or references. Lookahead treats `Name[...](` as call type
  arguments only when the matching `]` is followed by `(`; otherwise
  `xs[i]` remains indexing.
- **Compiler:** resolver builds the substitution directly from explicit
  arguments (argument unification and result substitution still use
  `resolve_generic_arg`/`finish_generic_call`), and HIR `ExprKind::Call`
  carries the explicit type list so `mono.rs` can instantiate calls such as
  `tag[Int]()` whose type parameter appears in neither arguments nor result.
  Monomorphization substitutes enclosing type parameters in explicit lists,
  reuses the existing `(template, type_args)` cache/depth/instance budgets,
  emits concrete instances, and clears the list on concrete HIR. No runtime,
  ABI, CLI, or wasm changes; pre-D123 IR snapshots stay byte-identical.
- **Diagnostics:** wrong explicit type-argument count, explicit arguments on
  non-generic functions/methods/associated functions/constructors/variants/
  externs/builtins/vector methods/`Vector.splat`/`.clone()`, `None`, unknown
  types, and explicit/inferred conflicts are `E0004`; the uninferable hint
  now mentions explicit type arguments. Tests: parser/resolver unit coverage
  (`resolves_explicit_call_type_arguments_and_rejects_invalid_uses`,
  `parses_explicit_call_type_arguments_and_indexing`), UI
  `ir_generic_type_args` exact IR snapshot and `generic_type_args_bad`
  diagnostics, two-module run/oracle `generic_type_args_run`, trace
  `generic_type_args_trace`, and prove `generic_type_args_contract`.
- **Deferred:** generic structs/enums, generic operator methods, partial or
  mixed type arguments, explicit type arguments on exports/externs/ABI
  signatures, traits/bounds, defaults/wildcards, and const generics.

### Acceleration substrate (D112)

- **Direction:** staged acceleration without a pipeline rewrite: D112 provides
  the centralized target/CPU/opt profile and typed textual IR vector/lane
  primitives; next gated slices are language SIMD (Blood-inspired fixed-width
  lane surface with interpreter/oracle parity), execution parallelism with an
  explicit shared-memory/ownership model, and later GPU/Burn-style
  integration through a recorded external-runtime/FFI or backend decision.
- **Target profiles:** `crates/compiler/src/target.rs` defines `TargetKind`,
  `OptLevel` (`0`, `1`, `2`, `3`, `s`, `z`), `CpuProfile` (`generic`,
  `native`, `x86-64-v2`, `x86-64-v3`, `x86-64-v4`, `wasm-simd128`), and
  validated `TargetProfile::clang_flags()`. Defaults are unchanged (`-O0 -g`
  native; `-O0` wasm plus driver `-nostdlib`).
- **CLI/driver/cache:** `build`/`run` accept `--opt` and `--cpu`; invalid,
  duplicate, or target-mismatched values exit 2. Every driver compile path
  uses the profile flags and native cache keys already hash those flags, so
  profiles are isolated. Optimized wasm builds compile IR to an object with
  the selected profile and link at `-O0`, avoiding the host Clang driver's
  external old `wasm-opt` post-link step (Binaryen 91 rejects `v128.const`);
  default `-O0` wasm remains single-invocation. `emit` and other commands do
  not accept the flags; no env overrides/LTO/PGO.
- **Typed IR foundation:** `Type::Vector(lanes, elem)` (`<N x T>`), `BinaryOp`
  `sub`/`mul`/`or`/`shl`/`lshr`/`ashr`, and `ExtractElement`/`InsertElement`
  lane instructions with display tests; unused by default lowering (marked
  `#[allow(dead_code)]`) and default IR snapshots are unchanged.
- **Tests:** `target.rs` unit tests plus IR printer test (99 compiler unit
  tests); `crates/cli/tests/accel.rs` covers help, opt levels, native CPU
  execution/build, optimized wasm + `wasm-simd128` build and Node host
  execution, usage errors, and cache-key isolation.

### Fixed-width SIMD vectors (D114)

- **Surface/types:** `Vector[T, N]` with `T` restricted to `Int` or `Bool` and
  literal lane count `1 <= N <= 16` (`E0004` otherwise). Vectors are `Copy`
  inline values (`Ty::Vector(Box<Ty>, u32)` with display/mangling/generic
  substitution/unification), usable in locals, parameters, structs/enums,
  lists, and generic functions. No implicit scalar/vector conversions.
- **Construction/methods:** expected-type list literal `[e0, ..., eN-1]`
  (exactly `N` elements) and `Vector.splat(x)`; `v.lane(i)`/`v.with_lane(i, x)`
  bounds-check at runtime and trap with `TrapKind::LaneOutOfBounds`
  (`vector lane index out of bounds`); `mask.any()`, `mask.all()`,
  `mask.select(a, b)`, and checked left-to-right `v.reduce_add()` (traps with
  the scalar `+` overflow message). Vector methods/builtins are non-moving.
- **Operators:** built-in and dispatched before user methods. Same-type
  `Vector[Int, N]` supports checked lane-wise `+ - * / %` and unary `-`;
  `Vector[Bool, N]` supports non-short-circuit `and`/`or` and unary `not`;
  lane-wise comparisons produce `Vector[Bool, N]` (`==`/`!=` on both element
  types, ordering only for `Int`). Mismatched lanes/elements, scalar-vector
  mixing, and unsupported lane operations are `E0004`. Vector compound
  assignment uses the normal binary vector path. Scalars keep short-circuit
  `and`/`or`.
- **Pipeline/lowering:** resolver adds `Callee::Vector{Splat,Lane,WithLane,
  Select,Any,All,ReduceAdd}`; MIR adds vector `RValue` forms and reuses
  binary/unary `RValue`s for vector operations; LLVM maps `Vector[Int, N]` to
  `<N x i64>` and `Vector[Bool, N]` to `<N x i1>` using the D112 IR model plus
  dynamic i32 lane indices, vector-condition `select`, and `trunc`. Checked
  vector `+ - *` use `@llvm.{sadd,ssub,smul}.with.overflow.vNi64` declared
  only when used; `/`, `%`, and unary `-` check lanes left-to-right; vector
  comparisons emit vector `icmp`. Existing default IR snapshots are unchanged.
- **Interpreter/trace/proof-lite:** `Value::Vector { elem, values }` implements
  the same checked operation/trap/evaluation order as native code and renders
  trace values like `Vector[Int, 4](1, 2, 3, 4)`; vectors are not printable.
  Proof-lite treats vectors as out of fragment and reports vector contracts
  `unknown` without fabricated proofs.
- **Targets/ABI:** vector IR legalizes on default native `-O0 -g` and wasm
  `-O0` paths; hardware SIMD remains opt-in via the existing D112 `--cpu`
  profile (and wasm builds succeed with default and `--cpu wasm-simd128`). No
  C-ABI or native Rust ABI mapping is added; `Ty::Vector` and containers
  holding vectors stay unsupported and are rejected with `E0009`.
- **Tests:** unit tests cover parser syntax/diagnostics, resolver
  typing/methods/operators/generic unification, ABI rejection, and IR model
  dynamic lane/select printing (109 compiler unit tests total). UI fixtures:
  exact `ir_vector` snapshot, plus `vector_bad_lanes`, `vector_bad_elem`,
  `vector_mismatch`, `vector_bad_method`, `vector_abi`. Run and oracle
  fixtures: `vector_run` and `vector_trap_lane`, `vector_trap_with_lane`,
  `vector_trap_overflow`, `vector_trap_div`,
  `vector_trap_reduce_overflow`. Trace: `vector_trace`; prove:
  `vector_unknown`; CLI `accel.rs` covers native default/`--cpu` and wasm
  default/`wasm-simd128` builds of a vector program.
- **Deferred:** floats/tensors, dynamic widths/const generics, vector indexing
  syntax, swizzles, saturating/wrapping modes, load/store/slice intrinsics,
  vector `print`/`len`, automatic vectorization guarantees, ABI mappings, and
  stages 3–4 (execution parallelism, GPU/Burn).

### Structured data-parallel map (D115)

- **Surface/ownership:** `parallel_map(worker, count) -> List[Int]`;
  `parallel_map` is reserved. `worker` must be an unqualified identifier
  naming a visible top-level non-generic snake function with signature
  `(Int) -> Int` (not a method/associated function/extern/local/generic);
  `count` is an `Int` expression evaluated once. D121 adds the additive
  `parallel_map(worker, count, context)` form with `(Int, Int) -> Int`
  workers and an immutable `Int` context passed to every invocation. Results are ordered by index
  (`result[i] = worker(i)` for `0 <= i < count`), workers receive only their
  `Int` index and return one `Int` into a disjoint slot, with no captures,
  shared mutable snake state, or `ref`/`mut ref` parameters. Best-effort
  `count` range is `0..=i64::MAX/8`; outside it both native and interpreter
  trap with `TrapKind::ParallelCount` (`parallel_map count out of range`) at
  the call span. Worker traps abort with their normal source-located message.
  Worker `print` lines are serialized by the runtime; native print order is
  scheduling-dependent and must not be assumed.
- **Pipeline:** HIR `Callee::ParallelMap(FunctionId)` with one `count`
  argument and `List[Int]` type; borrow checker treats `count` as a
  non-moving read; proof-lite reports `unknown`; MIR `RValue::ParallelMap {
  worker, count, span }`. The interpreter evaluates `count`, checks the range,
  then calls the worker sequentially in ascending index order (nested
  deterministic trace call/return lines). Native LLVM emits a range check,
  `@snake_parallel_map(ptr @<worker_symbol>, i64 count) -> ptr`, and builds
  `%T.L_Int`; the declaration is emitted only in modules using `parallel_map`
  so prior default IR snapshots stay unchanged. Wasm32 emits the range check,
  allocation, and a sequential loop calling the worker symbol directly, with
  no runtime function-pointer path and no new imports.
- **Runtime synchronization:** `runtime_core.rs` adds `snake_parallel_map`
  using libc pthreads (bounded `min(count, 8)` workers), an atomic index
  counter, and disjoint result stores; `snake_print*`/`snake_abort` share an
  atomic output spinlock; `LIVE_ALLOCATIONS` uses `AcqRel` updates and
  `Acquire` finish checks. Native executable links add `-lpthread` after the
  runtime archive; the version-script dynamic export set is unchanged. The
  wasm runtime is unchanged; the host-compatible runtime shares the
  synchronized core. No new CLI flag, target profile, or cache-key field.
- **Tests:** resolver unit test covers resolution and worker/count/arity/
  reserved diagnostics (110 compiler unit tests total). UI fixtures:
  exact `ir_parallel_map` snapshot, `parallel_map_bad_worker`,
  `parallel_map_bad_count`. Run/oracle fixtures: `parallel_map_run`
  (ordered results, worker string allocation/free under leak checks, zero
  count), `parallel_map_trap_negative`, `parallel_map_trap_large`,
  `parallel_map_trap_worker`. Trace: `parallel_map_trace`; prove:
  `parallel_map_unknown`; CLI `parallel.rs` covers native default and
  `--opt 2 --cpu x86-64-v3` result ordering/serialized worker prints and wasm
  default/`wasm-simd128` zero-import Node execution (2 tests).
- **Deferred:** shared-memory/atomic/synchronization language surfaces,
  spawn/join handles, cancellation, channels, closures/captures, generic/
  method/extern workers, `ref`/`Str`/list worker arguments/results, user
  worker counts/CPU affinity, wasm threads/WASI threads, guaranteed worker
  print order, automatic loop parallelization, and stages 4+ (GPU/Burn).

### Vector lane indexing syntax (D116)

- **Surface:** `v[i]` reads lane `i` of any `Vector[T, N]` expression
  (`Int` or `Bool` elements), equivalent to `v.lane(i)`: the base is evaluated
  once, then the index (must be `Int`, else `E0004`), and return type is `T`.
  Any vector-valued base works (variables, parameters, fields, list elements,
  and temporary vector expressions such as `(a + b)[i]` or `base()[i]`) since
  vectors are `Copy`; list indexing keeps its place-root requirement.
- **Traps/places:** out-of-range indexes (`i < 0` or `i >= N`) trap with
  `TrapKind::LaneOutOfBounds` (`vector lane index out of bounds`) at the `[`
  token span (`.lane(i)` keeps the method-name span). `v[i]` is a read, never
  an assignment place: `v[i] = x`, compound assignment, and swap targets keep
  the existing non-place target diagnostics.
- **Pipeline:** resolver lowers `v[i]` to the existing HIR
  `Callee::VectorLane` with `[base, index]`, reusing MIR `RValue::LaneExtract`,
  bounds-checked LLVM vector extraction, interpreter evaluation, borrow
  non-moving reads, and proof-lite `unknown`. No new IR instruction, runtime
  helper, ABI mapping, or CLI flag; default IR snapshots stay unchanged.
- **Tests:** resolver unit test covers valid indexed reads (parameters,
  temporaries, list-element/bool/field vectors) and rejects non-Int indexes
  and non-indexable values (111 compiler unit tests total at D116). UI
  fixtures: exact `ir_vector_index` snapshot and `vector_bad_index`
  diagnostics. Run/oracle fixtures: `vector_index_run`
  (ordered results, base-before-index evaluation, temporaries, nested
  list/vector and field reads) and `vector_index_trap_bounds` (bracket-span
  trap). Trace: `vector_index_trace`; prove: `vector_index_unknown`.
- **Deferred:** vector element stores/assignment places, compound/swap targets,
  slices/ranges, vector `len`/`print`, swizzles beyond `lane`/`with_lane`,
  matrix/tensor multi-index syntax, and ABI mappings (lane assignment places
  are implemented in D117 below).

### Vector lane assignment and lane place targets (D117)

- **Surface:** `v[i] = x` and `v[i] op= x` (`+= -= *= /= %=`) target lane `i`
  of a vector place chain rooted in a local or `ref`/`mut ref` parameter:
  locals (`v[i]`), fields (`p.v[i]`), list elements (`xs[j][i]`), and D038
  chains. Indexes must be `Int` (`E0004` otherwise) and values must match the
  lane element type. RHS evaluates before target index expressions; target
  indices evaluate left-to-right; out-of-range lanes trap with
  `LaneOutOfBounds` at the `[` span.
- **Pipeline:** reads stay `Callee::VectorLane`; assignment targets resolve
  through a place-target path to HIR `ExprKind::Index` and lower to new MIR
  `Place::Lane { base, base_ty, index, elem_ty, lanes, span }`, reused by
  `AssignPlace`, `CompoundAssign`, `Swap`, and `ParallelAssign`. LLVM performs
  vector load/modify/store (`extractelement`/`insertelement`) plus the D116
  checked lane bounds helper (never a pointer into `<N x i1>` memory); the
  interpreter mutates shared vector slots and logs lane place assignments in
  trace output. Vectors stay inline `Copy`, so no drops/move-state changes
  occur. Proof-lite declines vector lane place chains and reports `unknown`.
- **Tests:** resolver unit test covers local/field/list-element/mut-ref/bool
  lane assignment, compound, swap, and parallel targets plus invalid index,
  value type, immutable-ref, and swap-type diagnostics (112 compiler unit
  tests total). UI fixtures: exact `ir_vector_lane_assign` and
  `vector_bad_lane_assign` diagnostics; `vector_bad_index` drops its former
  assignment-target case. Run/oracle fixtures: `vector_lane_assign_run`
  (locals, compound, `mut ref`, bool lanes, fields, list elements, lane
  swap/parallel assignment, RHS-before-index order, lane `.clone()`) and
  `vector_lane_assign_trap_bounds` (bracket-span trap after RHS/index
  side effects). Trace: `vector_lane_assign_trace`; prove:
  `vector_lane_assign_unknown`.
- **Deferred:** vector slices/ranges, `len`/`print`, swizzles beyond
  `lane`/`with_lane`, element references/pointers, floats/tensors, ABI
  mappings, and automatic vectorization.

### Vector length and integer reductions (D118)

- **Surface:** `len(v)` and `v.len()` return the lane count `N` of any
  `Vector[T, N]` as `Int`, evaluating the receiver/argument once for side
  effects. `v.reduce_min()`/`v.reduce_max()` fold `Vector[Int, N]` lanes
  left-to-right to the minimum/maximum `Int` with no overflow traps; Bool
  vectors are rejected (`E0004`). Global `len` retains List/Str support.
- **Pipeline:** `Callee::VectorLen` lowers to a constant `Int` after emitting
  the receiver evaluation, so no new MIR/LLVM/interpreter/runtime path is
  needed for length. Min/max add HIR/MIR vector reduction forms lowered via
  scalar `icmp`+`select` in LLVM and matching left-to-right folds in the
  interpreter; no new intrinsics, runtime helpers, ABI mapping, or CLI flags.
  Proof-lite reports `unknown` for all three operations.
- **Tests:** resolver unit test covers `len(v)`, `v.len()`, bool length,
  min/max, and invalid-arity/type diagnostics (113 compiler unit tests total).
  UI `ir_vector_len_reduce` exact IR snapshot plus updated
  `vector_bad_method` diagnostics; run/oracle `vector_len_reduce_run`; trace
  `vector_len_reduce_trace`; prove `vector_len_reduce_unknown`.
- **Deferred:** vector `print`, Bool min/max, product/bitwise/saturating
  reductions, floats/tensors, slices/swizzles, ABI mappings, and automatic
  vectorization.

### Synchronized vector printing (D119)

- **Surface:** `print(v)` accepts `Vector[Int, N]` and `Vector[Bool, N]`,
  prints `[1, 2, 3, 4]` / `[true, false, ...]` with a trailing newline, and
  evaluates the argument once. Non-vector arguments keep the `print`
  type-error path (now naming Vector).
- **Runtime/lowering:** a hidden `snake_print_vector(ptr, lanes, is_bool)`
  runtime helper formats the lane array under `OUTPUT_LOCK` in one lock region
  (so D115 parallel lines cannot interleave); freestanding wasm gets a
  trapping stub and the host runtime shares the core implementation. LLVM
  builds a stack `[N x i64]` lane array (Bool lanes zero-extended) and calls
  the helper; its declaration is emitted only in modules using vector print
  so earlier IR snapshots stay unchanged. The interpreter renders the same
  bracketed text while keeping `Vector[Int, N](...)` trace display. The
  helper stays hidden from the ten-symbol D025 dynamic export list.
- **Tests:** resolver unit test accepts vector print and rejects
  non-printable values (114 compiler unit tests total). UI `ir_vector_print`
  exact IR snapshot; run/oracle `vector_print_run`; trace
  `vector_print_trace`.
- **Deferred:** custom formats/width/precision, printing structs/enums/lists/
  options/results, and changes to the runtime export ABI.

### Vector lane-wise min/max and reverse swizzle (D120)

- **Surface:** `a.min(b)`/`a.max(b)` take two identical `Vector[Int, N]`
  values and return lane-wise minimum/maximum `Vector[Int, N]` with pure
  comparisons (no overflow traps); Bool vectors, wrong arity, and mismatched
  element/lane types are `E0004`. `v.reverse()` takes no arguments, accepts
  `Vector[Int, N]` or `Vector[Bool, N]`, and returns the same type with lane
  order reversed. Receiver/argument evaluate once left-to-right; vectors stay
  `Copy` with no drop/borrow changes.
- **Pipeline:** HIR `Callee::VectorMin`/`VectorMax`/`VectorReverse` lower to
  MIR `RValue::VectorMin`/`VectorMax`/`VectorReverse`. LLVM emits vector
  `icmp slt`/`sgt` plus `select <N x i1>` for min/max and static
  `extractelement`/`insertelement` shuffles into `undef` for `reverse()`; the
  interpreter performs the same lane operations. No runtime helpers, typed-IR
  instructions, ABI mappings, CLI flags, or wasm surface changes; pre-D120
  IR snapshots are unchanged and proof-lite reports `unknown`.
- **Tests:** resolver unit test covers valid min/max/reverse and invalid
  arity/type cases (115 compiler unit tests total). UI
  `ir_vector_min_max_reverse` exact IR snapshot and `vector_bad_lane_ops`
  diagnostics; run/oracle `vector_min_max_reverse_run`; trace
  `vector_min_max_reverse_trace`; prove `vector_min_max_reverse_unknown`;
  `accel.rs` wasm profile build exercises min/max/reverse.
- **Deferred:** Bool min/max, saturating/clamp/abs operations, arbitrary
  swizzle/permute syntax, vector slices, floats/tensors, ABI mappings, and
  automatic vectorization.

### Context-aware `parallel_map` workers (D121)

- **Surface:** the existing `parallel_map(worker, count)` requires a top-level
  non-generic snake `(Int) -> Int` worker and is unchanged. The new
  `parallel_map(worker, count, context)` form requires `(Int, Int) -> Int`:
  the worker receives `(index, context)` per call and returns `Int` into the
  disjoint `List[Int]` slot. Count and context are `Int` expressions evaluated
  left-to-right (count then context) before the D115 count-range trap;
  `context` is passed by value, with no captures, shared mutable state, or new
  ordering/scheduling guarantee.
- **Pipeline:** HIR keeps `Callee::ParallelMap(worker)` with one (`count`) or
  two (`count`, `context`) arguments; MIR `RValue::ParallelMap` gains
  `context: Option<Operand>`. The interpreter evaluates both operands in order
  and passes `[index]` or `[index, context]` sequentially. LLVM emits the same
  wasm32 sequential loop with one or two `i64` worker arguments, or native
  `@snake_parallel_map_ctx(ptr, i64, i64)` (declared only when used), which
  shares the D115 allocation/pthread/slot logic through a plain/context worker
  variant in `runtime_core.rs`. The helper is hidden from the D025 dynamic
  export list; pre-D121 IR snapshots stay byte-identical and proof-lite still
  reports `unknown`.
- **Tests:** resolver unit test covers valid context calls and wrong worker
  arity per form, `ref` parameters, non-Int context, and bad call arity (116
  compiler unit tests total). UI `ir_parallel_map_ctx` exact IR snapshot and
  updated `parallel_map_bad_count` diagnostics; run/oracle
  `parallel_map_ctx_run` (results and count/context evaluation order); trace
  `parallel_map_ctx_trace`; prove `parallel_map_ctx_unknown`; `parallel.rs`
  covers native optimized/threaded context execution and wasm32 sequential
  context execution.
- **Deferred:** multiple/non-Int contexts, closures/captures, shared mutable
  state/atomics, handles/channels/cancellation, wasm threads, and guaranteed
  worker print order.

### Pure compile-time constants, prelude-as-source, and outline tooling (D113)

- **Surface/evaluation:** top-level `const NAME: Type = expr` and
  `pub const ...` with scalar `Int`/`Bool`/`Str` annotations. Expressions are
  pure and acyclic: literals, unary `-`/`not`, binary arithmetic/comparison/
  equality/boolean/string concatenation with ordinary type rules,
  parentheses, and references to visible constants (own module plus direct
  `pub const` imports). Checked 64-bit arithmetic and div/mod-by-zero are
  diagnosed; `and`/`or` short-circuit. Invalid annotation types,
  non-constant expressions, unknown constants, cycles, overflow, and
  div/mod-by-zero are `E0010`; annotation/value mismatches are `E0004`;
  duplicate/reserved names are `E0003`; import collisions are `E0008`.
  Constants share the per-module top-level namespace and `pub` visibility.
- **Resolution/inlining:** constants are evaluated before function bodies;
  valid values are retained as `hir::ConstDef` metadata (`name`, `module`,
  `visible`, `ty`, `value`, `span`) and every use site is substituted with a
  literal HIR expression at that site. Borrow checking, drops, MIR,
  interpreter, proof-lite, LLVM, and ABI stages are unchanged and emit no
  runtime constant symbols.
- **Prelude-as-source:** `crates/compiler/src/prelude.snake` is embedded with
  `include_str!("prelude.snake")`; `PRELUDE_SOURCE`, `PRELUDE_NAME`,
  `import prelude`, and the formatter prelude sweep are unchanged.
- **Repository tooling:** `snake-dev outline <file>` prints a deterministic
  single-file AST outline (module, imports, constants, structs/enums,
  function/method signatures, tests) without following imports; usage errors
  exit 2 and read/parse errors exit 1. It adds no public `snake` flag.
- **Tests:** new lexer/parser/formatter/resolver units cover syntax/eval/
  visibility/cycles/overflow/type errors (106 compiler unit tests total);
  UI fixtures `ir_const` (exact IR, inlined literals) and `const_bad_type`,
  `const_bad_expr`, `const_type_mismatch`, `const_cycle`, `const_overflow`,
  `const_div_zero`, `const_private`; run and oracle fixtures `const_values`
  (cross-module constants, native/interpreter parity); `snake-dev` outline
  integration tests.
- **Deferred:** higher meta levels (reflection/derive, quote/splice, syntax
  blocks), const generics/type parameters, collection/user-type/float
  constants, calls/control flow in constants, and runtime constant globals
  or ABI mappings remain gated behind later decisions.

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
    `<prelude>`; source file `crates/compiler/src/prelude.snake` since D113);
    flat-namespace merge in deterministic order (root then depth-first
    imports), dedup by normalized path, cycle detection.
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
./scripts/ci.sh                # fmt check + full workspace tests under clang-19
./scripts/ci.sh clang-19 clang-20 clang-23   # matrix (measured host 19, container 20/23)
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
cargo build --release --manifest-path examples/rust_native_bridge/Cargo.toml
cargo run -q -p snake-cli -- run examples/rust_native_interop.snake \
  --link examples/rust_native_bridge/target/release/libsnake_native_bridge.so
cargo run -q -p snake-cli -- build examples/rust_native_library.snake \
  --rust-crate examples/rust_native_crate
cargo run --manifest-path examples/rust_native_host/Cargo.toml
cargo run -q -p snake-cli -- build examples/wasm_library.snake \
  --library --target wasm32-unknown-unknown -o /tmp/wasm_library.wasm
node examples/wasm_host.mjs /tmp/wasm_library.wasm
cargo run -q -p snake-cli -- emit tests/wasm/library.snake --emit=ll \
  --library --target wasm32-unknown-unknown
mkdir -p /tmp/snake_example
cargo run -q -p snake-cli -- build examples/rust_library.snake --library \
  -o /tmp/snake_example/libsnake_example.a
cargo run -q -p snake-cli -- runtime --host \
  -o /tmp/snake_example/libsnake_runtime_host.a
rustc --edition=2024 examples/rust_host.rs \
  -L native=/tmp/snake_example -l static=snake_example \
  -l static=snake_runtime_host -o /tmp/snake_example/host
/tmp/snake_example/host    # prints "rust host: ok"
```

### Derived counts

Generated by `cargo run -q -p snake-dev -- counts --write` (D105); do not edit
the block by hand. `snake-dev audit` fails when it is stale.

<!-- snake-dev counts begin -->
| fact | count |
|---|---|
| compiler unit tests | 119 |
| UI cases | 145 |
| run cases | 44 |
| oracle cases | 57 |
| trace cases | 30 |
| prove cases | 106 |
| wasm C exports | 32 |
<!-- snake-dev counts end -->

Measured (2026-12-26, current D123 suite): `cargo test --workspace` passes 119
compiler unit tests, 3 `snake-dev` unit tests, 6 `snake-dev` integration
tests, 6 `accel.rs` tests, 5 `interop.rs` tests, 2 `rust_to_snake.rs` tests, 3
`rust_native.rs` tests, 3 `wasm.rs` tests, 5 `cache.rs` tests, 2 `modules.rs`
tests, 6 `strip.rs` tests, 5 `manifest.rs` tests, 7 `fmt.rs` tests, 7 CLI
`m0.rs` tests, 3 `parallel.rs` tests, 1 oracle suite test (57 cases), 1 trace
suite test (30 cases), 1 prove suite test (106 cases), and 5
test-runner tests (2 golden cases plus `--list`/`-k`/no-match/usage coverage);
`cargo fmt --all -- --check` is clean. Fixtures: 145 UI cases (including D109
module visibility diagnostics, D111 generic diagnostics, D113 const
diagnostics/`ir_const`, D114 vector diagnostics/`ir_vector`, D115
`parallel_map` diagnostics/`ir_parallel_map`, D116 vector-index
diagnostics/`ir_vector_index`, D117 lane-assignment
diagnostics/`ir_vector_lane_assign`, D118 `ir_vector_len_reduce` and updated
vector-method diagnostics, D119 `ir_vector_print`, D120
`ir_vector_min_max_reverse` plus `vector_bad_lane_ops`, D121
`ir_parallel_map_ctx` plus updated `parallel_map_bad_count`, D122
`ir_generic_methods` plus `generic_method_bad`, D123 `ir_generic_type_args`
plus `generic_type_args_bad`, and the
`ir_modules`/`ir_generics` exact IR snapshots), 44 run cases (including `modules_public`, D111
`generic_functions`/`generic_modules`, D113 `const_values`, D114 `vector_run`
plus vector traps, D115 `parallel_map_run` plus parallel-map traps, D116
`vector_index_run` plus its bounds trap, D117 `vector_lane_assign_run`
plus its bounds trap, D118 `vector_len_reduce_run`, D119 `vector_print_run`,
D120 `vector_min_max_reverse_run`, D121 `parallel_map_ctx_run`, D122
`generic_methods_run`, and D123 `generic_type_args_run`), 57 oracle cases
(including D114 vector parity/traps, D115 parallel-map parity/traps, D116
vector-index parity/traps, D117 lane-assignment parity/traps, D118
length/reduction parity, D119 print parity, D120 min/max/reverse parity,
D121 context parallel-map parity, D122 generic member parity, and D123
explicit type-argument parity), native
snake->Rust interop goldens
(including the two-bridge fixture and D036/D095/D097 list transfers), Rust->snake
host/IR fixtures under `tests/rust_to_snake/` (including
`List[Int]`/`List[Bool]`/`List[Str]` and nested-list both directions), native Rust ABI
fixtures/snapshots under `tests/rust_native/`, and freestanding wasm
fixtures/host/snapshot under `tests/wasm/` (32 C exports including six
core scalar/String functions, four D036, three D095, four D097 list
functions, two D100 scalar option functions, three D101 `Option[Str]`
functions, four D102 `Option[List[T]]` functions, three D103 scalar
`Result` functions, and three D104 `Result[Str, Str]` functions). The node
host checks run with
Node 22.22.3 and assert zero wasm imports; `examples/wasm_library.snake` +
`examples/wasm_host.mjs` print `add=42`, `flip=01`, and `sum=42`. The standalone Cargo bridge example builds as a
`cdylib` and links/runs via `--link`; the Rust->snake example builds and runs
manually with the commands above. Both test harnesses compile the Rust sources
directly with `rustc`. `crates/cli/tests/baseline.rs` is `#[ignore]`d (no
assertions); recorded timings (2026-12-25, debug binary, 9 samples on
`examples/fib.snake`): check ~0.99 ms median, emit-ir ~1.06 ms, cold
build/run ~81/83 ms, warm build/run ~18 ms (see `docs/benchmarks.md`). No
performance budgets are enforced. The Clang/LLVM matrix measured green on the
Ubuntu 20.04 host with `clang-19` 19.1.7, `clang-20` 20.1.8, and `clang-23`
23.1.9 (current D123 suite; earlier container legs through D099 — see
`docs/ci-matrix.md`);
`.github/workflows/ci.yml` was linted with `actionlint 1.7.7`
and has not run on a hosted GitHub remote (none configured) — see
`docs/ci-matrix.md`.

## Pitfalls and notes to carry forward

- **IR snapshots are exact and path-sensitive** (embedded source path in trap
  and check strings). Update them deliberately via `snake emit ... --emit=ll`
  after inspecting diffs; add new snapshots as fixtures under `tests/ui/`.
  Contract checks add `check_ok`/`check_fail` blocks and `.trap.N` strings
  before arithmetic traps in emission order.
- **Runtime embedding:** both runtime archives are compiled by
  `crates/compiler/build.rs` and embedded with `include_bytes!`; do not turn
  `snake-runtime` into a normal Cargo dependency (test builds unwind and use
  `std`, conflicting with the `#![no_std]` panic handler). Keep the
  `rust_eh_personality` shim in the full runtime (`lib.rs`), and keep it out
  of `host.rs`; `runtime_core.rs` is shared and must stay `#![no_std]`-free
  internally (the crate root sets `#![no_std]`).
- **Ref syntax:** parameters are `name: ref T` / `name: mut ref T`; calls pass
  a variable directly (`bump(n)`), not `bump(ref n)`. Ref args must be a local
  variable or another ref parameter.
- **Struct/enum methods and associated functions (D037, D040, D041):**
  declarations are top-level `def Type.name(...):` on structs or enums only.
  A leading `self` parameter with the owner type declares an instance method
  (`value.name(args)`), while no leading `self` declares an associated
  function (`Type.name(args)`). Neither can be exported, `.clone()` is
  reserved, and the `(Type, name)` namespace is shared with enum variants
  (variant conflict is rejected). Calls desugar to `Callee::Function` with the
  receiver first for methods and no receiver for associated functions;
  HIR/LLVM names are `Type.name` / `@snake_fn_Type.name`. `ref`/`mut ref`
  receivers require a variable like ordinary ref arguments (no chained
  temporary receivers for those modes). Enum methods reuse existing match/move
  rules: matching a `ref` affine enum by value is rejected, so use
  `match self.clone():`. Do not add traits or dynamic dispatch without a new
  decision/tests.
- **Place assignment (D038):** target chains are rooted in a local or
  reference parameter (`p.x`, `p.inner.x`, `xs[i]`, `b.nums[1]`,
  `xs[i].field`, `self.x`); temporaries/call results and non-place targets
  are rejected. Evaluation order is RHS first, then target index expressions;
  old affine values are dropped before the new value is stored and copy
  places skip the drop. Assigning through an immutable `ref`, while the root
  is borrowed, or after it was moved is `E0006`. HIR `Stmt::AssignPlace`
  lowers to one MIR `Stmt::AssignPlace { place, ty, value }`; keep LLVM place
  pointers (`GEP` + bounds check) and the interpreter's shared-slot mutation
  in sync. Proof-lite treats place assignment as out of fragment (`unknown`).
  Do not add tuple/pattern destructuring, custom indexing, or mutation
  through temporaries without a new decision/tests.
- **Compound assignment (D039):** `x op= v` and `place op= v` for `+=`, `-=`,
  `*=`, `/=`, `%=` (`Int` all five, `Str +=` only). Lowering emits one MIR
  `Stmt::CompoundAssign { place, ty, op, value, span }` after evaluating the
  RHS and computing target indices; the old value is loaded once, the shared
  binary operation runs (traps at the compound operator span), the old affine
  value drops after computing the new value, and then the store happens. RHS
  operands are read non-moving like binary operands. Keep the lexer/formatter
  token spelling and the interpreter's local-vs-place trace logging in sync;
  proof-lite reports `unknown` for field/list-element and out-of-fragment
  compound targets, while D048 models built-in whole-local `+=`/`-=`/`*=` in
  the linear fragment. For user struct/enum targets, D046 dispatches
  to in-place `op_iadd`/`op_isub`/`op_imul`/`op_idiv`/`op_imod` methods
  (`self: mut ref T`, return `None`, variable targets only) as ordinary HIR
  calls, and D047 falls back to binary `op_*`/`op_r*` dispatch plus local
  assignment when the in-place method is absent (target variable only,
  mismatched result type `E0004`). Do not add tuple/pattern destructuring,
  custom indexing, or compound assignment through temporaries without a new
  decision/tests.
- **Swap statements (D042):** `place1, place2 = place2, place1` parses to
  `Stmt::Swap` only in the exact reversed two-place form; other multi-target
  forms parse to D043 `ParallelAssign`. Both places are evaluated once (left
  then right), values exchange without drops or move-state changes, and
  swapping the same place is a no-op. Lowering emits one MIR
  `Stmt::Swap { left, right, ty }`; LLVM loads both place pointers/values
  before storing so aliasing and affine payloads are safe; the interpreter
  evaluates both old values before writing back and logs
  `swap <left> <-> <right> | locals: ...`; proof-lite models whole-local swaps
  by exchanging modeled symbols (D048) and marks both roots modified and
  reports `unknown` for place-chain swaps. Keep resolver (`E0004` type mismatch), borrow checker
  (`E0006` immutable-ref/borrowed/moved roots), LLVM, interpreter, and
  proof-lite in sync.
- **Parallel assignment (D043):** `p1, p2, ... = e1, e2, ...` accepts existing
  locals and D038 place chains, one RHS expression per target; the reversed
  two-place form is still D042 `Swap`. Lowering evaluates all RHS expressions
  into hidden scoped temporaries (affine ones moved/registered for drops),
  computes all target places (indices once, left to right), then emits
  ordinary `Assign`/`AssignPlace` stores left to right—so old affine targets
  drop before storing and whole-local targets become live again. Borrow
  checking validates target roots before RHS, evaluates RHS left-to-right
  with per-target move mode, then checks chain roots/index expressions after
  RHS. Proof-lite models whole-local parallel assignment against the
  pre-statement environment and stores left-to-right (D049), while chain
  targets and out-of-fragment values mark all target roots modified and report
  `unknown`. Trace shows each target assignment in order (hidden temps are
  filtered).
  Do not add tuple/pattern destructuring, assignment declaring locals, or
  swap expressions without a new decision/tests.
- **Operator overloading (D044):** user structs/enums dispatch `+ - * / %
  == != < <= > >=` and unary `-`/`not` to ordinary instance methods `op_add`,
  `op_sub`, `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`, `op_le`,
  `op_gt`, `op_ge`, `op_neg`, `op_not` only when the left/unary operand is a
  user struct/enum and the method exists. Built-in Int/Bool/Str rules take
  precedence, and `and`/`or`, indexing, and built-in types are not
  overloadable. Binary methods must take exactly 2 params
  (self + operand), unary exactly 1 (self); comparisons must return `Bool`,
  arithmetic/`op_neg`/`op_not` any non-`None`; receiver/operand modes reuse
  method rules. Resolver desugars to HIR `Callee::Function` calls with
  receiver first (`@snake_fn_Type.op_name`), so no MIR/LLVM/interpreter/
  proof-lite changes exist; trace logs calls and proof-lite reports `unknown`.
  Missing methods are `E0004` with a `def Type.op_name(...)` hint. Reverse
  methods `op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod`/`op_req`/`op_rne`/
  `op_rlt`/`op_rle`/`op_rgt`/`op_rge` dispatch on a user right operand after
  built-in and forward dispatch (D045); HIR `ReverseCall` evaluates the left
  operand before the right receiver while MIR passes `[receiver, operand]`.
  Missing `!=` auto-negates an existing `op_eq`/`op_req` call; explicit
  `op_ne`/`op_rne` wins, and forward `op_eq` fallback precedes reverse
  dispatch. In-place compound methods `op_iadd`/`op_isub`/`op_imul`/`op_idiv`/
  `op_imod` (`self: mut ref T`, 2 params, return `None`) handle user-type
  `target op= value` as ordinary HIR calls on variable targets (D046);
  missing in-place methods fall back to binary `op_*`/`op_r*` dispatch plus
  local assignment (D047), and built-in compound rules stay unchanged.
  `and`/`or` overload via `op_and`/`op_or` (2 params, `Bool` return, user
  left operand) as ordinary eager calls (D050), and reverse `op_rand`/
  `op_ror` (user right operand) short-circuit with a `Bool` left parameter
  (value, `ref`, or `mut ref`) via HIR `ShortCircuitReverseCall` (D053,
  D084, D087). Do not add
  reverse in-place operators, field/list-element targets for overloaded
  compound operators, reverse unary operators, short-circuit forward user
  `and`/`or`, or built-in overloading without a new decision.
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
  solver counterexample model. Range-`for` loops and `for ... in list` loops
  with invariants are modeled by D051/D052; list element values/indexing and
  `match` remain out-of-fragment even with invariants.
- **Imports:** per-file modules with direct `pub` imports (D109; no module
  qualifier syntax yet); deterministic DFS load order; repeated normalized
  paths load once; missing/absolute/empty/cycle/duplicate-module-name paths
  are `E0008`. Runtime/diagnostic paths use the source table, so
  imported-file errors point at the imported path. Multi-module native
  executables compile per-module objects with `internal` helpers and cached
  `obj-`/`exe-` entries (D110); single-module paths keep the whole-program
  IR cache format.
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
  `unsafe` in snake programs beyond the narrow `extern "C"`/`export "C"` C-ABI
  bridge in §3.5 of the design.
- **Rust interop pitfalls (snake -> Rust):** use a Rust `cdylib` (not a
  `std` `staticlib`) so the bridge has its own Rust runtime without colliding
  with snake's runtime; linking must keep user libraries before the snake
  runtime archive and add the export-dynamic/version-script/rpath handling for
  `.so` (D025). Never pass raw `--export-dynamic` without the version script:
  it exposes snake internals, `rust_eh_personality`, and `core` symbols into
  the dynamic table. Keep `RUNTIME_EXPORT_SYMBOLS` in `driver.rs` in sync
  with `runtime_core.rs` and `llvm_ir::emit_declarations`. Extern names
  must be real unmangled linker symbols (`#[unsafe(no_mangle)] pub extern
  "C"`). A `Str` return must be allocated with `snake_alloc`, or snake will
  later free the wrong memory; borrowed `Str` arguments are only valid during
  the call. The interpreter intentionally cannot execute externs (argument
  evaluation happens first, then `TrapKind::ExternalCall`), and extern calls
  keep proof-lite clauses `unknown`. Adding an extern makes
  `%T.CStr`/declarations appear in IR; do not add them unconditionally or
  existing snapshots will churn. Export-only files also add `%T.CStr` and
  wrappers; existing IR snapshots stay unchanged only while export-free.
- **Rust interop pitfalls (Rust -> snake):** exported names are raw linker
  symbols; `main` and the `snake_` prefix are rejected (`E0009`), but other
  names can still collide with host/libc symbols. Library mode must keep all
  snake internals `internal` and omit `@main`; never bundle runtime objects in
  library archives. A Rust `std` host must link snake libraries before the
  host-compatible runtime archive and link that runtime exactly once; do not
  link the full `libsnake_runtime.a` into a Rust `std` host (panic-handler and
  `rust_eh_personality` clashes). Exported `Str` parameters are borrowed for
  the call only; every exported `Str` return is caller-owned, including
  literals (wrapped with `snake_str_clone`), and must be freed with
  `snake_free`; call `snake_runtime_finish` after freeing all returns. Library
  builds require `-fPIC` for Rust PIE hosts and use deterministic archive
  member `snake.o`.
- **Native Rust ABI pitfalls:** the Rust calling convention is not a stable
  ABI. The native mode is pinned to `rust-1.96.0-x86_64-unknown-linux-gnu`;
  do not add aggregates/enums/`String` without re-measuring the pinned
  compiler and documenting the layout/ownership contract. `&str` is two LLVM
  args `(ptr, i64)`, not a `%T.CStr` struct; `Bool` uses `zeroext i1`; owned
  `Str` returns are rejected on `"Rust"` and stay on `"C"`. Exported Rust ABI
  names are generated Rust item names, so Rust keywords are rejected. The
  generated crate links both its snake archive and a copy of
  `libsnake_runtime_host.a`; multiple generated crates in one Cargo host were
  measured to link cleanly (archive extraction pulls one runtime object).
  `--rust-crate` is standalone (`[workspace]`) and must not be nested inside
  the consuming host's workspace directory (sibling path dependency works;
  `examples/rust_native_crate/` is git-ignored). The compiler does not invoke
  Cargo outside tests.
- **C-ABI list pitfalls (D036, D095, D097):** `List[T]` over `Int`, `Bool`,
  `Str`, and recursively nested lists crosses the C ABI, and only in `"C"`
  mode; other element types/aggregates remain unsupported. Keep
  `is_c_abi_type` and `is_rust_abi_type` separate so the native Rust ABI never
  accepts lists. Nested lists use `%T.CList` elements converted recursively;
  internal nested list types are named with a single `strip_prefix` strip
  (`%T.L_L_Int`) because `trim_start_matches` collides names. Every level's
  element array and each `Str` leaf buffer transfers ownership. `%T.CList` is emitted only when used; do not
  emit it unconditionally or existing IR snapshots churn. List parameters and
  returns transfer ownership (unlike borrowed `Str` views): snake->Rust calls
  move the local in `borrow.rs` and lower via `CallArg::Owned` (clearing the
  drop flag), Rust->snake wrappers take ownership into a snake list dropped
  at scope exit, and exported returns are caller-owned. For `List[Str]`, the
  element array holds `%T.CStr { ptr, i64 }` entries and ownership of **each
  string buffer as well as the array** transfers in both directions: bridges
  must free every element buffer and the array with `snake_free`; snake clones
  non-owned elements (literals/borrowed `Str` params) with `snake_str_clone`
  when converting to C and marks incoming CStr buffers owning when converting
  from C; wrapper conversions free the replaced element array and use SSA
  `phi` loop indices (no per-call `alloca`). Empty lists may be `{null, 0}`
  (`snake_free` ignores null); host buffers (including zero-length strings)
  must come from `snake_alloc` so the leak counter stays balanced. `Bool`
  elements are one byte (`0`/`1`, not a packed bit array or Rust `bool` pointer
  unless the bridge guarantees `0`/`1`). Wasm32 flattens `%T.CList` params
  like `%T.CStr` and returns via a 16-byte sret buffer; `List[Str]` elements
  are 16 bytes each (`ptr` i32 at offset 0, `i64` len at offset 8).
- **WASM pitfalls (D029):** snake's runtime C ABI declarations use `i64`
  lengths/sizes (`snake_alloc(i64)`, `snake_str_concat(ptr, i64, ptr, i64)`),
  while wasm32 Rust `usize` is 32-bit: the wasm runtime must export `i64`
  lengths or wasm-ld warns about a function signature mismatch. `clang-19`'s
  wasm32 datalayout is `e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-n32:64-S128-ni:1:10:20`
  (newer LLVM used by blood includes `i128:128`), so snake emits no datalayout
  for wasm and lets Clang supply it. `%T.CStr {ptr, i64}` on wasm32 lowers to
  a flattened `(ptr i32, len i64)` param and a 16-byte sret out buffer for
  returns (`ptr` at offset 0, `i64` len at offset 8); JS passes `i64` as
  BigInt. Exports need `"wasm-export-name"` and `@llvm.used` to survive wasm
  linker GC; runtime exports are passed as `-Wl,--export=...`. Freestanding
  wasm has no stdout/message channel: `snake_print*` and `snake_abort` trap
  with `unreachable`; there are no imports (non-`--allow-undefined`). Building
  the compiler requires the `wasm32-unknown-unknown` rustup target installed
  because `build.rs` compiles `crates/runtime/src/wasm.rs` unconditionally.
  Native IR must stay byte-identical: wasm-only attributes/`@llvm.used` are
  gated on `Target::Wasm32`. `--target` requires `--library`; do not add
  `run`/WASI/host imports without a new decision.
- **Warm executable cache pitfalls (D030):** cache entries are keyed by
  format version `snake-exe-cache-v1`, emitted textual IR, resolved Clang path
  and `--version` output, runtime identity, and `CLANG_COMPILE_FLAGS`. The
  embedded runtime digest is computed once in `crates/compiler/build.rs`
  (`cargo:rustc-env=SNAKE_RUNTIME_DIGEST`) using the same two-pass digest as
  `driver::cache_digest`; keep those two helpers in sync when changing the
  digest. Do not hash the multi-MB embedded archive per lookup (measured: warm
  builds regressed from ~18 ms to ~74 ms when it was hashed per run). An
  external `SNAKE_RUNTIME` is content-hashed. `SNAKE_CACHE_DIR=""` must stay an
  explicit error, not a silent fallback. Linked (`--link`), library, wasm, and
  `--rust-crate` builds intentionally bypass the cache; `run` executes a cache
  hit directly, so do not delete the cached path on exit (only temporary
  uncached executables are removed). Tests use a logging wrapper passed via
  `SNAKE_CLANG` that records args to `SNAKE_CLANG_LOG`.
- **Formatter pitfalls (D034):** `snake fmt` is deliberately line-oriented
  because the parser accepts one statement/declaration header per physical
  line; it must preserve the lexer token-kind stream and be idempotent
  (`format(format(s)) == format(s)`). Never drop comments: trailing comments
  get a two-space gap, standalone comments map their original indentation to
  the nearest enclosing code depth, and `#` inside strings is not a comment.
  Do not add reflow/wrapping/import traversal/config without a new decision.
  `--check` must not write and exits 1 with the documented stderr message when
  the file would change; invalid sources use the normal lexer/parser
  diagnostics and are untouched. `fmt` resolves `snake.toml` `entry` when
  `<file>` is omitted. Every parseable fixture under `examples/`/`tests/` plus
  `PRELUDE_SOURCE` is swept by `tests/fmt.rs`; keep that sweep green.
- **Manifest pitfalls (D033):** `snake.toml` is read from the current working
  directory only (no upward search) and only when `<file>` is omitted; an
  explicit file ignores the manifest entirely, even if invalid. The format is
  deliberately tiny (`[package] name`/`entry`, `#` comments, `\"`/`\\`
  escapes) and strict: unknown sections/keys, duplicates, malformed strings,
  invalid names, and missing fields are line-located exit-1 errors. With a
  manifest, default build outputs are `<name>`, `lib<name>.a`, `<name>.wasm`,
  and the `--rust-crate` package stem; explicit `-o` wins. File-based
  defaults remain `a.out`/`lib<stem>.a`/`<stem>.wasm`. Missing manifest and
  file is exit 2. Do not add dependencies, profiles, workspaces, or upward
  discovery without a new decision; multi-module native executables use the
  content-addressed module object cache (D110), while single-module programs
  remain one translation unit (D030 caches executables).
- **Check-stripping pitfalls (D032):** `--strip-checks <proved|all>` is only
  on `build`/`run`/`emit`; `proved` runs proof-lite on typed HIR before
  lowering and removes `Ensures` MIR checks matching a proved clause by
  `(function, clause span)`. Never widen it to require/invariant/assert or
  overflow/bounds/leak traps, and never strip automatically from proof
  verdicts: the flag must be explicit and always print
  `note: --strip-checks=<mode> removed <N> runtime check(s)` to stderr (even
  when `N` is 0; `emit` stdout stays pure IR). `N` counts lowered MIR `Check`
  statements, which can exceed the clause count because an `ensures` clause is
  checked at each `return` and at fall-through (measured: 2 for one proved
  clause). `check`/`trace`/`test` reject the flag and stay fully checked.
  Missing/unknown/duplicate modes are exit-2 usage errors. Stripped IR has a
  distinct D030 cache key automatically.
- **Test filter/listing pitfalls (D031):** `snake test` accepts options in any
  order after `test`; `-k` is a case-sensitive substring match on the declared
  test name and applies to both running and `--list`. `--list` prints only
  names (one per line, declaration order, no summary, no stderr) and exits 0.
  A filter that matches nothing is exit 2 with
  `error: no tests match filter \`<text>\`` and empty stdout; without `-k` a
  zero-test file keeps the old `0 tests, 0 passed, 0 failed` exit 0. Summary
  counts cover only selected tests. Do not add regex/tags/seeds/parallelism
  without a new decision.
- **CI matrix pitfalls (D035):** `scripts/ci.sh [clang ...]` is the local gate
  (`cargo fmt --all -- --check`, then `SNAKE_CLANG=<clang> cargo test
  --workspace` per executable, default `clang-19`); `.github/workflows/ci.yml`
  is a thin `ubuntu-24.04` matrix (Clang 19/20/23 from `apt.llvm.org/noble`
  with `lld-<N>`, Rust 1.96.0 + rustfmt + wasm target, Node 22) wrapping it.
  All CLI test helpers now inherit `SNAKE_CLANG` instead of removing it:
  unset resolves the documented `clang-19` default, set exercises that
  compiler across IR snapshots, run goldens, wasm, and Rust interop. Do not
  reintroduce `env_remove("SNAKE_CLANG")` in test helpers; `cache.rs`'s
  logging wrapper and dummy shared library must be built by the selected
  Clang (`underlying_clang()` reads `SNAKE_CLANG`, else `clang-19`).
  `SNAKE_RUNTIME` stays removed so the embedded runtime is deterministic.
  Measured green legs: host `clang-19` 19.1.7, `clang-20` 20.1.8, and
  `clang-23` 23.1.9 from apt.llvm.org focal (`docs/ci-matrix.md`). The workflow
  was validated with `actionlint 1.7.7` but has not run on GitHub (no
  remote); do not claim hosted-CI results.
- **Measured vs target:** counts above are measured; timing results are
  measured in `docs/benchmarks.md` (no timing budgets are asserted), and
  matrix results are measured in `docs/ci-matrix.md`. Do not state unmeasured
  claims.

## Next task: post-M4 directions

Read `docs/design.md`, `docs/plan.md`, `docs/decisions.md`, and this handover
before proceeding. M4 is complete: M4.2 (warm executable cache + baseline,
D030), M4.3 (filtered test selection/listing, D031), M4.4 (explicit check
stripping, D032), M4.5 (minimal snake.toml manifest, D033), M4.6 (canonical
formatter, D034), and M4.7 (Clang/LLVM CI matrix, D035) are done, as is the
post-M4 C-ABI list slice (D036: `List[Int]`/`List[Bool]` ownership
transfer; D095: `List[Str]` ownership transfer), struct methods (D037),
field/list-element place assignment (D038), compound assignment (D039),
enum methods (D040), associated functions (D041), swap statements (D042),
parallel assignment (D043), operator overloading (D044), reverse operator
dispatch plus automatic `!=` (D045), in-place compound-assignment operator
methods (D046), compound-assignment binary operator fallback (D047),
proof-lite whole-local compound/swap modeling (D048), proof-lite whole-local
parallel-assignment modeling (D049), boolean operator overloading (D050),
proof-lite range-`for` invariant modeling (D051), proof-lite `for ... in list`
invariants/list lengths (D052), reverse boolean operator methods (D053),
proof-lite `match` modeling (D054), proof-lite struct/field-place modeling
(D055), proof-lite field targets for swap/parallel assignment (D056),
proof-lite list element values for constant-index reads (D057), proof-lite
list-element places for constant-index updates (D058), proof-lite `.clone()`
evaluation (D059), proof-lite string lengths/concatenation (D060),
proof-lite parameter-list element reads (D061), proof-lite string literal
contents/equality (D062), proof-lite parameter-list element writes (D063),
proof-lite enum-like parameter-list elements (D064), proof-lite struct
parameter-list elements (D065), and proof-lite solver/pruning, string-origin, and boolean-search slices through
D099, recursive C-ABI nested lists (D097), scalar C-ABI options (D100), and
affine C-ABI `Option[Str]` (D101), affine C-ABI `Option[List[T]]` (D102),
scalar C-ABI `Result[ok, err]` (D103), and affine C-ABI `Result[Str, Str]`
(D104), the repository development tool (D105), the generics/
meta-programming status record (D106), the post-M4 direction review
(D107), the typed textual LLVM IR substrate and Clang gate (D108),
named modules/visibility/stable symbols (D109), separate
compilation/module object caching for multi-module native executables (D110),
generic functions with monomorphization (D111), generic methods/associated
functions (D122), the acceleration substrate
of target/optimization profiles plus typed SIMD IR primitives (D112), Meta
Level 1 pure compile-time constants with prelude-as-source and
`snake-dev outline` (D113), fixed-width SIMD vectors `Vector[Int|Bool, N]`
(D114), structured `parallel_map` with synchronized runtime (D115),
read-only vector lane indexing `v[i]` (D116), vector lane assignment /
lane place targets (D117), vector length/min/max reductions (D118), and
synchronized vector printing (D119), lane-wise vector `min`/`max` plus `reverse()`
swizzles (D120), the `parallel_map` context argument (D121), generic
methods/associated functions (D122), and explicit call-site type arguments
(D123).
D107 sets the order; its first slice, the typed textual LLVM IR substrate
(separate lowering/printer, centralized C/Rust ABI classification, and
Clang/LLVM version/feature gate), is implemented in D108; its second slice
(named modules/visibility/stable symbols) in D109 and its module object
cache/separate-compilation completion in D110; generic functions and
monomorphization are implemented in D111, and the D112 acceleration substrate
adds opt-in `--opt`/`--cpu` profiles and typed IR vector/lane primitives;
D114 implements language-level fixed-width SIMD vectors on those primitives;
D115 implements the first stage-3 execution-parallelism slice with
`parallel_map` and synchronized runtime output/allocation; D116 adds read-only
`v[i]` vector lane indexing on the existing `VectorLane` path, D117 adds
lane assignment/compound/swap/parallel place targets via `Place::Lane`, and
D118 adds vector length and Int min/max reductions, D119 adds synchronized
vector printing, D120 adds lane-wise Int min/max and `reverse()` swizzles, and
D121 adds a context argument to `parallel_map` workers, D122 adds generic
methods/associated functions, and D123 adds explicit call-site type arguments.
Next are wider generics (generic structs/enums, traits), higher staged
meta-programming levels, wider execution-parallelism surfaces (shared memory/
atomics/handles/channels), and the gated GPU track behind their own decisions
and measurement gate. Re-run `./scripts/ci.sh`
after changes;
keep separate compilation/object caching for libraries,
wasm32, generated crates, and `emit` deferred until its own decision. The freestanding wasm32 exporter
is done (D029): keep it library mode/zero-import unless a new decision extends
it. Measure before setting budgets; keep checks non-silent and honest proof
reporting intact. Rust interop is at M3.5–M3.8 (D016–D028, D036, D095, D097, D100, D101, D102, D103, D104); do not
silently widen its ABI or automate Cargo without a new recorded decision and
tests. The native Rust ABI stays pinned to the measured rustc profile until a
new decision says otherwise. Pick the next slice from the deferred list
below, record a new decision (D124+) with tests, and update
design/plan/handover in the same change.

## Deferred items

- Closures; traits, reverse in-place/unary operator methods, field/list-element
  targets for overloaded compound operators, short-circuit forward user
  `and`/`or` (reverse Bool short-circuit is D084/D087), or overloading built-in
  types, tuple/pattern destructuring, and wider
  user generics beyond D111 generic functions, D122 generic members, and D123
  explicit call-site type arguments
  (D037–D085, D111, D122, D123). Proof-lite still treats symbolic-index element paths,
  paths deeper than four steps, per-step indices `>= 256`, base indices
  `>= 4096`, recursive/over-budget shapes, match scrutinees on calls, enum
  equality/discriminant inspection, symbolic-index places, unknown-content
  string equality between distinct or literal-mixed contents beyond
  length/origin/pair/conflict/congruence/cancellation/empty-literal reasoning
  (D080/D081/D082/D083/D085/D086/D088/D089/D090/D091/D092/D093/D094/D095/D096/D098/D099), `/`/`%`
  with variable/zero divisors or non-linear arithmetic, and user-call effects
  (including `ShortCircuitReverseCall`) as out of fragment
  (D048/D049/D051/D052/D054/D055/D056/D057/D058/D059/D060/D061/D062/D063/D064/D065/D066/D067/D068/D069/D070/D071/D072/D073/D074/D075/D077/D080/D081/D082/D083/D084/D085/D086/D087/D088/D089/D090/D091/D092/D093/D094/D095/D096/D098/D099).
- Post-M4 direction items (D107): qualified module call syntax,
  re-exports/globs/aliases, field-level visibility, and separate
  compilation/object caching beyond native executables (typed textual IR
  model/printer, centralized ABI classification, and Clang/LLVM
  version/feature gate were completed in D108; named modules, explicit `pub`
  visibility, and stable symbol mangling in D109; separate compilation and
  module object caching for multi-module native executables in D110).
- Wider user-defined generics and monomorphization (D111 implements top-level
  generic functions, D122 generic instance methods/associated functions on
  concrete structs/enums, and D123 explicit call-site type arguments; generic
  structs/enums, generic operator methods, and traits/bounds remain future
  work with D106 guardrails).
- Higher language-level meta-programming (macros/`comptime` beyond pure
  constants/reflection/derives/syntax extensions) is a gated future direction
  (D107: typed staged evaluator, hygiene/provenance, budgets/capabilities,
  expansion inspection, caching and a measurement gate); Level 1 pure
  compile-time constants are implemented in D113, and no higher-level
  syntax/evaluator exists until a new decision. Const generics, collection/
  user-type/float constants, and runtime constant globals/ABI mappings remain
  deferred.
- Acceleration follow-ups (D112/D114/D115/D116/D117/D118/D119/D120/D121): wider execution parallelism
  (shared-memory/atomics/synchronization language surface, spawn/join/task
  handles, channels/cancellation, wasm threads, generic/affine workers
  beyond D121's immutable `Int` context),
  GPU/Burn-style tensor/float/device typing and integration, LTO/PGO/
  environment profile overrides, and ABI mappings for vector types (D114
  vectors stay rejected by the C and native Rust ABIs). SIMD non-goals from
  D114 (floats/tensors, dynamic widths/const generics, vector slices/swizzles,
  load/store intrinsics, saturating/wrapping modes, automatic vectorization
  guarantees; D116 adds `v[i]` reads, D117 adds `v[i]` lane assignment
  places, D118 adds vector `len`/min/max, D119 adds vector `print`, and D120
  adds lane-wise `min`/`max` and `reverse()`)
  and D115
  non-goals (worker print order, automatic parallelization) remain deferred.
- Separate CFG MIR (deferred past M3; structured MIR + `Check` suffices).
- Native executable
  caching/baseline (D030), filtered/listed tests (D031), explicit check
  stripping (D032), the entry manifest (D033), the canonical formatter
  (D034), the Clang/LLVM CI matrix (D035), C-ABI lists (D036 integer/bool,
  D095 string, D097 nested lists, D100 scalar options, D101 affine string
  options, D102 affine list options, D103 scalar results, D104 string results),
  struct methods (D037), place assignment (D038), compound assignment (D039),
  enum methods (D040), associated functions (D041), swap statements (D042),
  parallel assignment (D043), operator overloading (D044), reverse operator
  dispatch plus automatic `!=` (D045), in-place compound-assignment operator
  methods (D046), compound-assignment binary operator fallback (D047),
  proof-lite whole-local compound/swap modeling (D048), proof-lite
  whole-local parallel-assignment modeling (D049), boolean operator
  overloading (D050), proof-lite range-`for` invariant modeling (D051), and
  proof-lite `for ... in list` invariants/list lengths (D052), reverse
  boolean operator methods (D053), proof-lite `match` modeling (D054), and
  proof-lite struct/field-place modeling (D055), and proof-lite field targets
  for swap/parallel assignment (D056), and proof-lite list element values for
  constant-index reads (D057), and proof-lite list-element places for
  constant-index updates (D058), and proof-lite `.clone()` evaluation (D059), and proof-lite string lengths/concatenation
  (D060), and proof-lite parameter-list element reads (D061), and proof-lite string literal
  contents/equality (D062), and proof-lite parameter-list element writes
  (D063), and proof-lite enum-like parameter-list elements (D064), proof-lite
  struct parameter-list elements (D065), proof-lite constant `±1`
  division/modulo (D066), proof-lite non-negative length axioms (D067), and
  proof-lite tagged universal length non-negativity (D068), and proof-lite
  nested struct-element fields (D069), and proof-lite field-list elements
  (D070), the proof-lite field-path encoding fix (D071), proof-lite
  nested-list elements/depth paths (D072/D073), the front-end no-panic corpus
  test (D074), proof-lite unified mixed struct/list path symbols (D075), and
  proof-lite constant-index bounds assumptions (D076), and proof-lite
  constant-divisor `/`/`%` modeling (D077), proof-lite integer inequality
  tightening (D078), reverse binary operator fallback for compound
  assignment on built-in local targets (D079), proof-lite string content
  origins for unknown-content equality (D080), proof-lite flattened string
  concatenation origins (D081), proof-lite length-aware unknown-content
  string equality (D082), deterministic symmetric opaque string predicates
  (D083), short-circuit reverse boolean operator calls (D084),
  proof-lite literal-content conflict axioms for string origins (D085), and
  proof-lite string-origin equality congruence/transitivity (D086), and
  short-circuit reverse boolean calls with ref-Bool operands (D087), and
  proof-lite literal prefix/suffix string-origin cancellation (D088), and
  proof-lite exact empty-string equality by length (D089), proof-lite
  non-literal origin-piece cancellation (D090), proof-lite empty-string
  equality after origin cancellation (D091), and proof-lite concatenation
  congruence and targeted concat transitivity (D092), and proof-lite
  transitivity through tracked concatenation origins (D093), and proof-lite
  boolean unit propagation before DNF (D094), C-ABI `List[Str]` ownership
  transfer (D095), proof-lite DNF linear-feasibility pruning (D096),
  recursive C-ABI nested list ownership transfer (D097), proof-lite
  string-origin boundary conflicts (D098), proof-lite bounded DPLL fallback
  on the cube cap (D099), scalar C-ABI `Option[Int]`/`Option[Bool]` mapping
  (D100), affine C-ABI `Option[Str]` mapping (D101), affine C-ABI
  `Option[List[T]]` mapping (D102), and scalar C-ABI `Result[ok, err]`
  mapping (D103), affine C-ABI `Result[Str, Str]` mapping (D104), and the
  repository development tool `snake-dev` (D105) are done.
- Devtool follow-ups (D105): fixture scaffolding, automatic commit
  integration, rewriting historical decision order, public-CLI documentation
  checks, decisions.md error-code allowlist, and cross-checking test
  names/behaviors beyond snapshot refresh.
- CI follow-ups: Windows/macOS runners, sanitizers, coverage, Cargo/apt
  caching, aarch64, and running the workflow on a hosted remote (no remote
  exists here).
- Rust interop follow-ups: manifest-driven Cargo discovery, a first-party ABI
  helper crate, struct/enum and mixed/non-scalar-payload `Result` ABI
  mappings (including the pinned native Rust ABI aggregates), nested-option
  mappings,
  owned `Str` returns on the native ABI, fallible result/status conventions
  beyond scalar/string-pair `Result` (D103/D104), callbacks, and threads
  (D020/D024/D026–D028, D036, D095, D097, D100, D101, D102, D103, D104).
- WASM follow-ups: WASI, standalone wasm executables/`@main`/stdout, wasm host
  imports or JS glue, multi-value returns, SIMD/LTO/size optimization, native
  Rust ABI on wasm, and non-scalar exports (D029).

## Host and environment

- OS: Ubuntu 20.04.6 (glibc 2.31), kernel 5.15, x86-64, AVX2 only,
  i9-9900K, 31 GiB RAM.
- Rust: 1.96.0 (`/home/mmacedoeu/.cargo/bin/{rustc,cargo}`).
- Clang: `/usr/bin/clang-19` (19.1.7); LLVM 19 tools in
  `/usr/lib/llvm-19/bin`. Default `/usr/bin/clang` is 10.0 — do not use it.
- `wasm-ld` is only at `/usr/lib/llvm-19/bin/wasm-ld`, not in `/usr/bin`;
  `clang-19 --target=wasm32-unknown-unknown` invokes it successfully.
- Rust target `wasm32-unknown-unknown` is installed for Rust 1.96.0 and is
  required by `crates/compiler/build.rs` (D029). Node 22.22.3 is available for
  the wasm host tests (`tests/wasm/host.mjs`, `examples/wasm_host.mjs`).
- No Bazel; no passwordless sudo. Tools in the host user's `~/.cargo/bin`.
