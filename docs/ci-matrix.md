# Clang/LLVM CI matrix

The IR snapshot suite, end-to-end run/wasm/Rust-interop tests, and formatter
fixture sweep run under each matrix Clang through `SNAKE_CLANG`. Every test
harness honors `SNAKE_CLANG` (unset, the compiler resolves `clang-19`), so the
same workspace suite genuinely exercises the selected compiler.

## Gate command

```sh
./scripts/ci.sh                 # clang-19 (pinned reference)
./scripts/ci.sh clang-19 clang-20 clang-23
```

The script runs `cargo fmt --all -- --check` once, then
`SNAKE_CLANG=<clang> cargo test --workspace` for each executable and prints
one summary line per leg. The workspace run includes the compiler `llvm_ir`
unit tests, the `m0.rs` UI IR snapshots and run goldens, interop/wasm tests,
and the formatter fixture sweep. CI installs Rust 1.96.0 with the
`wasm32-unknown-unknown` target, `clang-<N>` plus `lld-<N>` (for wasm-ld), and
Node 22 for the wasm host tests.

## Measured matrix (2026-12-26)

Host/container details: workspace at this commit; Rust 1.96.0 for every leg
(no external crates); `cargo fmt --all -- --check` clean on each leg.

| Clang | Environment | Result |
| --- | --- | --- |
| 19.1.7 (`clang-19`) | Ubuntu 20.04 host, Rust 1.96.0, Node 22.22.3 | full workspace suite green via `./scripts/ci.sh clang-19`, re-measured on the host after D123 |
| 20.1.8 (`clang-20`) | Ubuntu 20.04 host, apt.llvm.org focal, Rust 1.96.0, Node 22.22.3 | full workspace suite green via `./scripts/ci.sh clang-20`, re-measured on the host after D123 (earlier container legs through D099) |
| 23.1.9 (`clang-23`) | Ubuntu 20.04 host, apt.llvm.org focal, Rust 1.96.0, Node 22.22.3 | full workspace suite green via `./scripts/ci.sh clang-23`, re-measured on the host after D123 (earlier container legs through D099) |

After D108 (typed textual LLVM IR substrate and Clang/LLVM version gate), the
full matrix was re-measured on the Ubuntu 20.04 host after installing
`clang-20` 20.1.8 and `clang-23` 23.1.9 plus `lld-20`/`lld-23` from
`apt.llvm.org/focal`: `./scripts/ci.sh clang-20 clang-23` reported
`matrix: ok` for both legs with 90 compiler unit tests, 97 UI cases, 20 run
cases, oracle 35 cases, trace 19 cases, prove 96 cases, and all CLI/interop/
wasm/devtool suites.

After D109 (named modules, explicit `pub` visibility, and stable symbol
mangling), the full matrix was re-measured on the Ubuntu 20.04 host:
`./scripts/ci.sh clang-19` and `./scripts/ci.sh clang-20 clang-23` reported
`matrix: ok` for all three legs with 92 compiler unit tests, 106 UI cases, 21
run cases, oracle 35 cases, trace 19 cases, prove 96 cases, and all
CLI/interop/wasm/devtool suites.

After D110 (separate compilation and module object caching for multi-module
native executables), the full matrix was re-measured on the Ubuntu 20.04
host: `./scripts/ci.sh clang-19` and `./scripts/ci.sh clang-20 clang-23`
reported `matrix: ok` for all three legs with 93 compiler unit tests, 106 UI
cases, 21 run cases, oracle 35 cases, trace 19 cases, prove 96 cases, and all
CLI/interop/wasm/devtool suites (including the new `modules.rs` cache tests).

After D111 (generic functions with monomorphization), the full matrix was
re-measured on the Ubuntu 20.04 host: `./scripts/ci.sh clang-19` and
`./scripts/ci.sh clang-20 clang-23` reported `matrix: ok` for all three legs
with 96 compiler unit tests, 116 UI cases, 23 run cases, oracle 36 cases,
trace 20 cases, prove 97 cases, and all CLI/interop/wasm/devtool suites.

After D112 (acceleration substrate: target/optimization profiles and typed
SIMD IR primitives), the full matrix was re-measured on the Ubuntu 20.04
host: `./scripts/ci.sh clang-19` and `./scripts/ci.sh clang-20 clang-23`
reported `matrix: ok` for all three legs with 99 compiler unit tests, 116 UI
cases, 23 run cases, oracle 36 cases, trace 20 cases, prove 97 cases, and all
CLI/interop/wasm/devtool suites (including the new `accel.rs` profile and
optimized-wasm tests).

After D113 (Meta Level 1 pure compile-time constants, prelude-as-source, and
`snake-dev outline`), the full matrix was re-measured on the Ubuntu 20.04
host: `./scripts/ci.sh clang-19` and `./scripts/ci.sh clang-20 clang-23`
reported `matrix: ok` for all three legs with 106 compiler unit tests, 124 UI
cases, 24 run cases, oracle 37 cases, trace 20 cases, prove 97 cases, and all
CLI/interop/wasm/devtool suites (including the new `outline` integration
tests).

After D114 (fixed-width SIMD vectors `Vector[Int|Bool, N]`), the full matrix
was re-measured on the Ubuntu 20.04 host: `./scripts/ci.sh clang-19
clang-20 clang-23` reported `matrix: ok` for all three legs with 109 compiler
unit tests, 130 UI cases, 30 run cases, oracle 43 cases, trace 21 cases, prove
98 cases, and all CLI/interop/wasm/devtool suites (including the new vector
acceleration tests and vector fixtures).

After D115 (structured data-parallel `parallel_map` with synchronized
runtime), the full matrix was re-measured on the Ubuntu 20.04 host:
`./scripts/ci.sh clang-19 clang-20 clang-23` reported `matrix: ok` for all
three legs with 110 compiler unit tests, 133 UI cases, 34 run cases, oracle 47
cases, trace 22 cases, prove 99 cases, and all CLI/interop/wasm/devtool suites
(including the new 2-test `parallel.rs` native/wasm parallel tests and
parallel-map fixtures).

After D116 (read-only vector lane indexing `v[i]`), the full matrix was
re-measured on the Ubuntu 20.04 host: `./scripts/ci.sh clang-19 clang-20
clang-23` reported `matrix: ok` for all three legs with 111 compiler unit
tests, 135 UI cases, 36 run cases, oracle 49 cases, trace 23 cases, prove 100
cases, and all CLI/interop/wasm/devtool suites (including the new vector-index
fixtures).

After D117 (vector lane assignment and lane place targets `v[i] = x`), the
full matrix was re-measured on the Ubuntu 20.04 host: `./scripts/ci.sh
clang-19 clang-20 clang-23` reported `matrix: ok` for all three legs with 112
compiler unit tests, 137 UI cases, 38 run cases, oracle 51 cases, trace 24
cases, prove 101 cases, and all CLI/interop/wasm/devtool suites (including
the lane-assignment fixtures and wasm32 lane-store profile builds).

After D118 (vector length `len(v)`/`v.len()` and `reduce_min`/`reduce_max`),
the full matrix was re-measured on the Ubuntu 20.04 host: `./scripts/ci.sh
clang-19 clang-20 clang-23` reported `matrix: ok` for all three legs with 113
compiler unit tests, 138 UI cases, 39 run cases, oracle 52 cases, trace 25
cases, prove 102 cases, and all CLI/interop/wasm/devtool suites (including
the length/reduction fixtures).

After D119 (synchronized vector `print(v)`), the full matrix was re-measured
on the Ubuntu 20.04 host: `./scripts/ci.sh clang-19 clang-20 clang-23`
reported `matrix: ok` for all three legs with 114 compiler unit tests, 139 UI
cases, 40 run cases, oracle 53 cases, trace 26 cases, prove 102 cases, and all
CLI/interop/wasm/devtool suites (including the vector-print fixture and
unchanged runtime dynamic export check).

After D120 (vector lane-wise `min`/`max` and `reverse()` swizzle), the full
matrix was re-measured on the Ubuntu 20.04 host: `./scripts/ci.sh clang-19
clang-20 clang-23` reported `matrix: ok` for all three legs with 115 compiler
unit tests, 141 UI cases, 41 run cases, oracle 54 cases, trace 27 cases, prove
103 cases, and all CLI/interop/wasm/devtool suites (including the
min/max/reverse fixtures and wasm32 vector profile builds).

After D121 (optional `Int` context argument for `parallel_map` workers), the
full matrix was re-measured on the Ubuntu 20.04 host: `./scripts/ci.sh
clang-19 clang-20 clang-23` reported `matrix: ok` for all three legs with 116
compiler unit tests, 142 UI cases, 42 run cases, oracle 55 cases, trace 28
cases, prove 104 cases, and all CLI/interop/wasm/devtool suites (including the
context parallel-map fixtures, native threaded/optimized context execution,
and wasm32 sequential context execution).

After D122 (generic instance methods and associated functions on concrete
structs/enums), the full matrix was re-measured on the Ubuntu 20.04 host:
`./scripts/ci.sh clang-19 clang-20 clang-23` reported `matrix: ok` for all
three legs with 117 compiler unit tests, 143 UI cases, 43 run cases, oracle 56
cases, trace 29 cases, prove 105 cases, and all CLI/interop/wasm/devtool
suites (including the generic-member fixtures and two-module generic-method
run/oracle parity).

After D123 (explicit call-site type arguments for generic functions, methods,
and associated functions), the full matrix was re-measured on the Ubuntu 20.04
host: `./scripts/ci.sh clang-19 clang-20 clang-23` reported `matrix: ok` for
all three legs with 119 compiler unit tests, 145 UI cases, 44 run cases,
oracle 57 cases, trace 30 cases, prove 106 cases, and all
CLI/interop/wasm/devtool suites (including the explicit type-argument
fixtures and two-module run/oracle parity).

The Clang 20/23 container legs were re-measured after D068 (proof-lite tagged
length variables): `./scripts/ci.sh clang-20` and `./scripts/ci.sh clang-23`
both reported `matrix: ok` in the Debian bookworm container with the mounted
host Rust 1.96.0 toolchain and Node 22.22.3. The earlier re-measure after D036
(C-ABI scalar lists) covered 51 compiler unit tests, 24 UI cases, 5 run cases,
oracle (16 cases), prove (6 cases), trace (4 cases), plus the CLI/interop/wasm
suites; later host legs expanded the suite to 72 compiler unit tests, 92 UI
cases, 17 run cases, oracle (32 cases), prove (76 cases), trace (16 cases),
and the same CLI/interop/wasm suites.

After D037 (struct methods), the host `clang-19` 19.1.7 leg was re-measured
green with 54 compiler unit tests, 28 UI cases, 5 run cases, oracle (17
cases), trace (4 cases), prove (6 cases), plus the same CLI suites listed
above; the Clang 20/23 container legs have not been re-measured since D037.

After D038 (field/list-element place assignment), the host `clang-19` 19.1.7
leg was re-measured green with 56 compiler unit tests, 33 UI cases, 6 run
cases, oracle (19 cases), trace (5 cases), prove (7 cases), plus the same CLI
suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs have not been re-measured since D036.

After D039 (compound assignment), the host `clang-19` 19.1.7 leg was
re-measured green with 60 compiler unit tests, 39 UI cases, 7 run cases,
oracle (22 cases), trace (6 cases), prove (8 cases), plus the same CLI suites
listed above through `./scripts/ci.sh clang-19`; the Clang 20/23 container
legs have not been re-measured since D036.

After D040 (enum methods), the host `clang-19` 19.1.7 leg was re-measured
green with 61 compiler unit tests, 43 UI cases, 8 run cases, oracle (23
cases), trace (7 cases), prove (9 cases), plus the same CLI suites listed
above through `./scripts/ci.sh clang-19`; the Clang 20/23 container legs have
not been re-measured since D036.

After D041 (associated functions), the host `clang-19` 19.1.7 leg was
re-measured green with 62 compiler unit tests, 48 UI cases, 9 run cases,
oracle (24 cases), trace (8 cases), prove (10 cases), plus the same CLI suites
listed above through `./scripts/ci.sh clang-19`; the Clang 20/23 container
legs have not been re-measured since D036.

After D042 (swap statements), the host `clang-19` 19.1.7 leg was
re-measured green with 64 compiler unit tests, 55 UI cases, 10 run cases,
oracle (25 cases), trace (9 cases), prove (11 cases), plus the same CLI suites
listed above through `./scripts/ci.sh clang-19`; the Clang 20/23 container
legs have not been re-measured since D036.

After D043 (parallel assignment), the host `clang-19` 19.1.7 leg was
re-measured green with 66 compiler unit tests, 60 UI cases, 11 run cases,
oracle (26 cases), trace (10 cases), prove (12 cases), plus the same CLI
suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs have not been re-measured since D036.

After D044 (operator overloading), the host `clang-19` 19.1.7 leg was
re-measured green with 67 compiler unit tests, 66 UI cases, 12 run cases,
oracle (27 cases), trace (11 cases), prove (13 cases), plus the same CLI
suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs have not been re-measured since D036.

After D045 (reverse operator dispatch and automatic `!=`), the host
`clang-19` 19.1.7 leg was re-measured green with 68 compiler unit tests,
71 UI cases, 13 run cases, oracle (28 cases), trace (12 cases), prove
(14 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D036.

After D046 (in-place compound-assignment operator methods), the host
`clang-19` 19.1.7 leg was re-measured green with 69 compiler unit tests,
80 UI cases, 14 run cases, oracle (29 cases), trace (13 cases), prove
(15 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D036.

After D046, the Clang 20 and 23 container legs were re-measured green via
`./scripts/ci.sh clang-20 clang-23` in a Debian bookworm container with the
host Rust 1.96.0 toolchain mounted (including `wasm32-unknown-unknown`),
Clang 20.1.8 / 23.1.9 with `lld-20`/`lld-23` from `apt.llvm.org/bookworm`,
and Node 22.22.3: 69 compiler unit tests, 80 UI cases, 14 run cases, oracle
(29 cases), trace (13 cases), prove (15 cases), plus the same CLI suites
listed above. All three matrix legs were green at D046.

After D047 (compound-assignment binary operator fallback), the host
`clang-19` 19.1.7 leg was re-measured green with 70 compiler unit tests,
84 UI cases, 15 run cases, oracle (30 cases), trace (14 cases), prove
(16 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D048 (proof-lite whole-local compound assignment and swap modeling), the
host `clang-19` 19.1.7 leg was re-measured green with 70 compiler unit tests,
84 UI cases, 15 run cases, oracle (30 cases), trace (14 cases), prove
(20 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D049 (proof-lite whole-local parallel-assignment modeling), the host
`clang-19` 19.1.7 leg was re-measured green with 70 compiler unit tests,
84 UI cases, 15 run cases, oracle (30 cases), trace (14 cases), prove
(23 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D050 (boolean operator overloading via `op_and`/`op_or`), the host
`clang-19` 19.1.7 leg was re-measured green with 71 compiler unit tests,
88 UI cases, 16 run cases, oracle (31 cases), trace (15 cases), prove
(24 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D051 (proof-lite range-`for` loop invariants), the host `clang-19`
19.1.7 leg was re-measured green with 71 compiler unit tests, 88 UI cases,
16 run cases, oracle (31 cases), trace (15 cases), prove (27 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs have not been re-measured since D046.

After D052 (proof-lite `for ... in list` invariants and list lengths), the
host `clang-19` 19.1.7 leg was re-measured green with 71 compiler unit tests,
88 UI cases, 16 run cases, oracle (31 cases), trace (15 cases), prove
(30 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D053 (reverse boolean operator methods `op_rand`/`op_ror`), the host
`clang-19` 19.1.7 leg was re-measured green with 72 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(31 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D054 (proof-lite `match` modeling), the host `clang-19` 19.1.7 leg was
re-measured green with 72 compiler unit tests, 92 UI cases, 17 run cases,
oracle (32 cases), trace (16 cases), prove (34 cases), plus the same CLI
suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs have not been re-measured since D046.

After D055 (proof-lite struct and field-place modeling), the host `clang-19`
19.1.7 leg was re-measured green with 72 compiler unit tests, 92 UI cases,
17 run cases, oracle (32 cases), trace (16 cases), prove (37 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs have not been re-measured since D046.

After D056 (proof-lite field targets for swap and parallel assignment), the
host `clang-19` 19.1.7 leg was re-measured green with 72 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(40 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D057 (proof-lite list element values for constant-index reads), the
host `clang-19` 19.1.7 leg was re-measured green with 72 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(43 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D058 (proof-lite list-element places for constant-index updates), the
host `clang-19` 19.1.7 leg was re-measured green with 72 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(46 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D059 (proof-lite `.clone()` evaluation), the host `clang-19` 19.1.7 leg
was re-measured green with 72 compiler unit tests, 92 UI cases, 17 run cases,
oracle (32 cases), trace (16 cases), prove (49 cases), plus the same CLI
suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs have not been re-measured since D046.

After D060 (proof-lite string lengths and concatenation), the host `clang-19`
19.1.7 leg was re-measured green with 72 compiler unit tests, 92 UI cases,
17 run cases, oracle (32 cases), trace (16 cases), prove (52 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs have not been re-measured since D046.

After D061 (proof-lite parameter-list element reads), the host `clang-19`
19.1.7 leg was re-measured green with 72 compiler unit tests, 92 UI cases,
17 run cases, oracle (32 cases), trace (16 cases), prove (55 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs have not been re-measured since D046.

After D062 (proof-lite string literal contents and equality), the host
`clang-19` 19.1.7 leg was re-measured green with 72 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(58 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D063 (proof-lite parameter-list element writes), the host `clang-19`
19.1.7 leg was re-measured green with 72 compiler unit tests, 92 UI cases,
17 run cases, oracle (32 cases), trace (16 cases), prove (61 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs have not been re-measured since D046.

After D064 (proof-lite enum/`Option`/`Result` parameter-list element reads
and writes), the host `clang-19` 19.1.7 leg was re-measured green with 72
compiler unit tests, 92 UI cases, 17 run cases, oracle (32 cases), trace
(16 cases), prove (64 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D065 (proof-lite struct parameter-list element reads and writes), the
host `clang-19` 19.1.7 leg was re-measured green with 72 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(67 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D066 (proof-lite division/modulo by constant `±1`), the host `clang-19`
19.1.7 leg was re-measured green with 72 compiler unit tests, 92 UI cases,
17 run cases, oracle (32 cases), trace (16 cases), prove (70 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs have not been re-measured since D046.

After D067 (proof-lite non-negative list/string length axioms), the host
`clang-19` 19.1.7 leg was re-measured green with 72 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(73 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs have not been
re-measured since D046.

After D068 (proof-lite tagged length variables with universal
non-negativity), the host `clang-19` 19.1.7 leg was re-measured green with
72 compiler unit tests, 92 UI cases, 17 run cases, oracle (32 cases), trace
(16 cases), prove (76 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`.

After D068, the Clang 20/23 Debian bookworm container legs were also
re-measured green with the full workspace suite via `./scripts/ci.sh clang-20`
and `./scripts/ci.sh clang-23` (mounting host Rust 1.96.0 and Node 22.22.3).

After D069 (proof-lite nested struct-element fields), the host `clang-19`
19.1.7 leg was re-measured green with 72 compiler unit tests, 92 UI cases,
17 run cases, oracle (32 cases), trace (16 cases), prove (79 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs were last re-measured after D068.

After D070 (proof-lite field-list elements), the host `clang-19` 19.1.7 leg
was re-measured green with 72 compiler unit tests, 92 UI cases, 17 run cases,
oracle (32 cases), trace (16 cases), prove (82 cases), plus the same CLI
suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs were last re-measured after D068.

After D071 (proof-lite field-path encoding fix), the host `clang-19` 19.1.7
leg was re-measured green with 72 compiler unit tests, 92 UI cases, 17 run
cases, oracle (32 cases), trace (16 cases), prove (82 cases), plus the same
CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs were last re-measured after D068.

After D072 (proof-lite depth-2 nested-list elements), the host `clang-19`
19.1.7 leg was re-measured green with 72 compiler unit tests, 92 UI cases,
17 run cases, oracle (32 cases), trace (16 cases), prove (85 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs were last re-measured after D068.

After D073 (proof-lite nested-list depth paths), the host `clang-19` 19.1.7
leg was re-measured green with 72 compiler unit tests, 92 UI cases, 17 run
cases, oracle (32 cases), trace (16 cases), prove (85 cases), plus the same
CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs were last re-measured after D068.

After D074 (front-end no-panic corpus test), the host `clang-19` 19.1.7 leg
was re-measured green with 73 compiler unit tests, 92 UI cases, 17 run cases,
oracle (32 cases), trace (16 cases), prove (85 cases), plus the same CLI
suites listed above through `./scripts/ci.sh clang-19`; the Clang 20/23
container legs were last re-measured after D068.

After D075 (proof-lite unified mixed struct/list path symbols), the host
`clang-19` 19.1.7 leg was re-measured green with 73 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(88 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D076 (proof-lite constant-index bounds assumptions), the host
`clang-19` 19.1.7 leg was re-measured green with 73 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(91 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D077 (proof-lite constant-divisor division/modulo), the host
`clang-19` 19.1.7 leg was re-measured green with 73 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(91 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D078 (proof-lite integer inequality tightening), the host
`clang-19` 19.1.7 leg was re-measured green with 73 compiler unit tests,
92 UI cases, 17 run cases, oracle (32 cases), trace (16 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D079 (reverse binary operator fallback for compound assignment on
built-in local targets), the host `clang-19` 19.1.7 leg was re-measured green
with 74 compiler unit tests, 95 UI cases, 18 run cases, oracle (33 cases),
trace (17 cases), prove (94 cases), plus the same CLI suites listed above
through `./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D080 (proof-lite string content origins for unknown-content equality),
the host `clang-19` 19.1.7 leg was re-measured green with 74 compiler unit
tests, 95 UI cases, 18 run cases, oracle (33 cases), trace (17 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D081 (proof-lite flattened string concatenation origins), the host
`clang-19` 19.1.7 leg was re-measured green with 74 compiler unit tests,
95 UI cases, 18 run cases, oracle (33 cases), trace (17 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D082 (proof-lite length-aware unknown-content string equality), the
host `clang-19` 19.1.7 leg was re-measured green with 74 compiler unit tests,
95 UI cases, 18 run cases, oracle (33 cases), trace (17 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D083 (deterministic symmetric opaque string predicates), the host
`clang-19` 19.1.7 leg was re-measured green with 74 compiler unit tests,
95 UI cases, 18 run cases, oracle (33 cases), trace (17 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D084 (short-circuit reverse boolean operator calls), the host
`clang-19` 19.1.7 leg was re-measured green with 74 compiler unit tests,
96 UI cases, 19 run cases, oracle (34 cases), trace (18 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D085 (proof-lite literal-content conflict axioms for string origins),
the host `clang-19` 19.1.7 leg was re-measured green with 74 compiler unit
tests, 96 UI cases, 19 run cases, oracle (34 cases), trace (18 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D086 (proof-lite string-origin equality congruence/transitivity), the
host `clang-19` 19.1.7 leg was re-measured green with 74 compiler unit tests,
96 UI cases, 19 run cases, oracle (34 cases), trace (18 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D087 (short-circuit reverse boolean calls with ref-Bool operands), the
host `clang-19` 19.1.7 leg was re-measured green with 75 compiler unit tests,
97 UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D088 (proof-lite literal prefix/suffix string-origin cancellation), the
host `clang-19` 19.1.7 leg was re-measured green with 75 compiler unit tests,
97 UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D089 (proof-lite exact empty-string equality by length), the host
`clang-19` 19.1.7 leg was re-measured green with 75 compiler unit tests,
97 UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D090 (proof-lite non-literal origin-piece cancellation), the host
`clang-19` 19.1.7 leg was re-measured green with 75 compiler unit tests,
97 UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D091 (proof-lite empty-string equality after origin cancellation), the
host `clang-19` 19.1.7 leg was re-measured green with 75 compiler unit tests,
97 UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D092 (proof-lite concatenation congruence and targeted concat
transitivity), the host `clang-19` 19.1.7 leg was re-measured green with 75
compiler unit tests, 97 UI cases, 20 run cases, oracle (35 cases), trace
(19 cases), prove (94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D093 (proof-lite transitivity through tracked concatenation origins),
the host `clang-19` 19.1.7 leg was re-measured green with 75 compiler unit
tests, 97 UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove
(94 cases), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.


After D094 (proof-lite boolean unit propagation before DNF), the host
`clang-19` 19.1.7 leg was re-measured green with 75 compiler unit tests, 97
UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove (94
cases), plus the same CLI suites listed above through `./scripts/ci.sh
clang-19`; the Clang 20/23 container legs were last re-measured after D068.


After D095 (C-ABI `List[Str]` ownership transfer), the host `clang-19`
19.1.7 leg was re-measured green with 76 compiler unit tests, 97 UI cases,
20 run cases, oracle (35 cases), trace (19 cases), prove (94 cases), plus the
same CLI suites listed above through `./scripts/ci.sh clang-19`; the Clang
20/23 container legs were last re-measured after D068.


After D096 (proof-lite DNF linear-feasibility pruning), the host `clang-19`
19.1.7 leg was re-measured green with 76 compiler unit tests, 97 UI cases,
20 run cases, oracle (35 cases), trace (19 cases), prove (94 cases; 79 proved
in `str_eq_proved`), plus the same CLI suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D097 (recursive C-ABI nested list ownership transfer), the host
`clang-19` 19.1.7 leg was re-measured green with 77 compiler unit tests, 97
UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove (94
cases), plus the same CLI/interop/wasm suites listed above through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D068.

After D098 (proof-lite string-origin boundary conflicts), the host
`clang-19` 19.1.7 leg was re-measured green with 77 compiler unit tests, 97
UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove (94 cases;
`str_eq_proved` 84 proved, `str_eq_unknown` 12 unknown), plus the same
CLI/interop/wasm suites listed above through `./scripts/ci.sh clang-19`; the
Clang 20/23 container legs were last re-measured after D068.

After D099 (proof-lite bounded DPLL fallback on the cube cap), the host
`clang-19` 19.1.7 leg was re-measured green with 77 compiler unit tests, 97
UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove (96 cases;
`str_eq_proved` 84 proved, `str_eq_unknown` 12 unknown), plus the same
CLI/interop/wasm suites listed above through `./scripts/ci.sh clang-19`.
The Clang 20/23 container legs were also re-measured green after D099 via
`./scripts/ci.sh clang-20 clang-23` in the Debian bookworm container with the
host Rust 1.96.0 toolchain and Node 22.22.3, reporting `matrix: ok` for both
legs with the same full workspace suite (77 compiler unit tests, 97 UI cases,
20 run cases, oracle 35 cases, trace 19 cases, prove 96 cases, plus all
CLI/interop/wasm suites).

After D100 (scalar C-ABI `Option[Int]`/`Option[Bool]` mapping), the host
`clang-19` 19.1.7 leg was re-measured green with 78 compiler unit tests, 97
UI cases, 20 run cases, oracle (35 cases), trace (19 cases), prove (96 cases),
plus the same CLI/interop/wasm suites listed above through `./scripts/ci.sh
clang-19`; the Clang 20/23 container legs were last re-measured after D099.

After D101 (affine C-ABI `Option[Str]` mapping), the host `clang-19` 19.1.7
leg was re-measured green with 78 compiler unit tests, 97 UI cases, 20 run
cases, oracle (35 cases), trace (19 cases), prove (96 cases), interop (5
tests), `rust_to_snake` (2 tests), wasm (3 tests, 22 C exports), plus the same
CLI suites through `./scripts/ci.sh clang-19`; the Clang 20/23 container legs
were last re-measured after D099.

After D102 (affine C-ABI `Option[List[T]]` mapping), the host `clang-19`
19.1.7 leg was re-measured green with the same suite counts (78 compiler unit
tests, 97 UI cases, 20 run cases, oracle 35 cases, trace 19 cases, prove 96
cases, interop 5 tests, `rust_to_snake` 2 tests, wasm 3 tests with 26 C
exports) through `./scripts/ci.sh clang-19`; the Clang 20/23 container legs
were last re-measured after D099.

After D103 (scalar C-ABI `Result[ok, err]` mapping), the host `clang-19`
19.1.7 leg was re-measured green with 79 compiler unit tests, 97 UI cases, 20
run cases, oracle 35 cases, trace 19 cases, prove 96 cases, interop 5 tests,
`rust_to_snake` 2 tests, wasm 3 tests with 29 C exports, plus the same CLI
suites through `./scripts/ci.sh clang-19`; the Clang 20/23 container legs were
last re-measured after D099.

After D104 (affine C-ABI `Result[Str, Str]` mapping), the host `clang-19`
19.1.7 leg was re-measured green with 80 compiler unit tests, 97 UI cases, 20
run cases, oracle 35 cases, trace 19 cases, prove 96 cases, interop 5 tests,
`rust_to_snake` 2 tests, wasm 3 tests with 32 C exports, plus the same CLI
suites through `./scripts/ci.sh clang-19`; the Clang 20/23 container legs were
last re-measured after D099.

After D105 (repository development tool `snake-dev`), the host `clang-19`
19.1.7 leg was re-measured green with 80 compiler unit tests, 97 UI cases, 20
run cases, oracle 35 cases, trace 19 cases, prove 96 cases, plus the same CLI
suites and the `snake-dev` unit/integration tests through
`./scripts/ci.sh clang-19`; the Clang 20/23 container legs were last
re-measured after D099.

`.github/workflows/ci.yml` runs the same gate on `ubuntu-24.04` with
`apt.llvm.org/noble` packages for Clang 19, 20, and 23, Rust 1.96.0 with the
wasm target, and Node 22. The workflow YAML was validated locally with
`actionlint 1.7.7`; it has not been executed on GitHub from this workspace
(no remote). The container legs above ran the same `scripts/ci.sh` commands
against `apt.llvm.org` Clang packages.
