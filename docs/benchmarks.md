# Performance baseline

> **Canonical role:** measured development-loop timings only (no counts, decisions, or roadmap).

Recorded wall-clock measurements for the development loop. These are
observations on one host, not budgets or guarantees; no test asserts timings.
Re-run the command below and replace/append the table when the pipeline
changes.

## Reproduce

```sh
cargo test -p octo-cli --test baseline -- --ignored --nocapture
```

The harness spawns the debug `octo` binary on `examples/fib.octo` for 9
samples per case (`check`, `emit --emit=ll`, `build` with cache disabled,
`build` with a warm cache, `run` with cache disabled, `run` with a warm
cache). Cold cases set `OCTO_CACHE=0`; warm cases use a fresh temporary
`OCTO_CACHE_DIR`. It prints min/median/mean milliseconds.

## 2026-12-25 — warm executable cache (D030)

Host: Ubuntu 20.04.6 x86-64, kernel 5.15, i9-9900K; Rust 1.96.0 (debug
build), clang-19 19.1.7, 9 samples, fresh cache directory, fixture
`examples/fib.octo`.

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 0.95 | 0.99 | 1.01 |
| emit-ir | 1.02 | 1.06 | 1.06 |
| build-cold (`OCTO_CACHE=0`) | 79.92 | 81.06 | 81.22 |
| build-warm | 17.59 | 18.05 | 18.04 |
| run-cold (`OCTO_CACHE=0`) | 80.75 | 82.68 | 82.47 |
| run-warm | 17.35 | 17.58 | 17.70 |

Observations:

- `check` and IR emission are ~1 ms; cold native compile/link (~80 ms) is
  dominated by the `clang-19` invocation and link of the runtime archive.
- Warm `build`/`run` (~18 ms) is ~4.5x faster than cold. The remaining time is
  dominated by the `clang-19 --version` identity probe (~10 ms measured
  separately) plus process startup, IR emission, cache-key hashing, and file
  copy.
- Hashing the 7.3 MB embedded runtime archive in the cache key made warm
  builds ~74 ms; the build-time runtime digest (`OCTO_RUNTIME_DIGEST`,
  D030) removed that overhead.

No earlier baseline was recorded before D030 (the pre-cache figures above
under "cold" are the baseline for comparison). Future slices should append a
new dated table rather than overwrite history.


## 2026-12-26 — typed textual LLVM IR substrate (D108)

Host: same host as the 2026-12-25 table (Ubuntu 20.04.6 x86-64, kernel 5.15,
i9-9900K; Rust 1.96.0 debug build, clang-19 19.1.7, 9 samples, fresh cache
directory, fixture `examples/fib.octo`). The previous 2026-12-25 table is
the before-reference for this refactor.

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 1.05 | 1.09 | 1.10 |
| emit-ir | 1.20 | 1.25 | 1.26 |
| build-cold (`OCTO_CACHE=0`) | 82.02 | 85.85 | 100.83 |
| build-warm | 17.13 | 17.61 | 17.61 |
| run-cold (`OCTO_CACHE=0`) | 82.81 | 84.99 | 88.59 |
| run-warm | 17.80 | 18.58 | 18.47 |

Observations:

- IR emission remains sub-millisecond-to-low-millisecond scale (debug build;
  median 1.25 ms vs 1.06 ms before); cold/warm native cases are dominated by
  `clang-19`/process overhead and stay within run-to-run noise.
- No performance budget is enforced; these are observations only.

## 2026-12-26 — module object cache slice (D110)

Host: same Ubuntu 20.04.6 x86-64 host and clang-19 19.1.7 setup; Rust 1.96.0
debug build, 9 samples, `cargo test -p octo-cli --test baseline -- --ignored
--nocapture`, fixture `examples/fib.octo` (single module, which intentionally
keeps the whole-program path and D030 executable cache). Separate compilation
and the `obj-`/`exe-` module caches are exercised by
`crates/cli/tests/modules.rs` (cold build compiles 3 module objects; editing
only the entry module compiles 1 new object and relinks).

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 1.06 | 1.10 | 1.16 |
| emit-ir | 1.24 | 1.35 | 1.36 |
| build-cold (`OCTO_CACHE=0`) | 81.31 | 83.83 | 84.17 |
| build-warm | 17.59 | 19.10 | 18.84 |
| run-cold (`OCTO_CACHE=0`) | 83.03 | 83.92 | 84.12 |
| run-warm | 17.50 | 18.03 | 18.11 |

Observations:

- Single-module timings remain within run-to-run noise of the D108 table;
  this slice deliberately leaves the single-module IR/cache path unchanged.
- No performance budget is enforced; multi-module object reuse is verified by
  the invocation-count assertions in `modules.rs`, not by a timing budget.

## 2026-12-26 — acceleration substrate: target/optimization profiles (D112)

Host: same Ubuntu 20.04.6 x86-64 host (kernel 5.15, i9-9900K, Rust 1.96.0
debug build, clang-19 19.1.7), 9 samples, fresh cache directory, fixture
`examples/fib.octo`; `cargo test -p octo-cli --test baseline -- --ignored
--nocapture`. Default `--opt 0`/`--cpu generic` flags are unchanged by D112,
so this table is the post-D112 development-loop reference.

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 1.05 | 1.09 | 1.10 |
| emit-ir | 1.24 | 1.26 | 1.28 |
| build-cold (`OCTO_CACHE=0`) | 78.50 | 80.63 | 81.51 |
| build-warm | 17.00 | 17.26 | 17.27 |
| run-cold (`OCTO_CACHE=0`) | 80.36 | 82.22 | 82.75 |
| run-warm | 17.12 | 17.44 | 17.49 |

Observations:

- Default dev-loop timings stay within run-to-run noise of the D110 table;
  selecting `--opt`/`--cpu` is opt-in and does not change the default command
  line or IR text.
- Cache isolation between profiles is verified behaviorally by
  `crates/cli/tests/accel.rs` (`--opt 0` and `--opt 2` produce two `exe-`
  entries); optimized runtime speed is not claimed or budgeted here.

## 2026-12-28 — research baseline before owned-backend/GPU work (D258 state)

Host: Ubuntu 20.04.6 x86-64 (kernel 5.15.0-139, Intel i9-9900K), Rust 1.96.0
debug build, clang-19 19.1.7, 9 samples, fresh cache directory, fixture
`examples/fib.octo`; command
`cargo test -p octo-cli --test baseline -- --ignored --nocapture`.
Recorded as the before-reference for the research directions in
`docs/research-notes.md` and `docs/forward-design.md` §11–§12; no code or
pipeline change accompanied this run.

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 1.29 | 1.38 | 1.41 |
| emit-ir | 1.54 | 1.56 | 1.57 |
| build-cold (`OCTO_CACHE=0`) | 84.82 | 89.37 | 89.63 |
| build-warm | 20.12 | 21.39 | 21.51 |
| run-cold (`OCTO_CACHE=0`) | 90.67 | 92.97 | 94.07 |
| run-warm | 18.05 | 18.70 | 18.60 |

Observations:

- Within host/run-to-run variance of the 2026-12-26 D112 table; cold native
  cases remain dominated by external `clang-19` invocation and link.
- No budget or speedup is claimed from this table; it anchors later
  differential/optimizer/GPU-economics measurements.

## 2026-12-28 — V2 plan-recipe cost inputs (D265)

Host: same Ubuntu 20.04.6 x86-64 host (kernel 5.15.0-139, Intel i9-9900K),
Rust 1.96.0 debug build (`target/debug/octo`), clang-19 not invoked (IR
emission only). Scratch fixtures live in git-ignored `scratch/v2-plan-measure/`.
Each fixture was measured with 9 samples of
`target/debug/octo emit <fixture> --emit=ll`; these are development-loop
observations for the structural plan cost inputs (`lanes`/`elements`,
`context`, `count`), not recipe selection thresholds or runtime claims.

Vector fixtures: literal + `Vector.splat(2)` + lane-wise `+` +
`reduce_add()`, lane count `N`:

| fixture | lanes `N` | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: | ---: |
| `vec1.octo` | 1 | 1.386 | 1.481 | 1.475 |
| `vec2.octo` | 2 | 1.466 | 1.489 | 1.527 |
| `vec4.octo` | 4 | 1.427 | 1.489 | 1.595 |
| `vec8.octo` | 8 | 1.620 | 1.706 | 1.720 |
| `vec16.octo` | 16 | 1.672 | 1.830 | 1.856 |

Parallel fixtures: one `(Int) -> Int` or `(Int, Int) -> Int` worker with
constant `count`:

| fixture | context | count | min (ms) | median (ms) | mean (ms) |
| --- | --- | ---: | ---: | ---: | ---: |
| `par_noctx_const8.octo` | no | 8 | 1.624 | 1.668 | 1.721 |
| `par_ctx_const8.octo` | yes | 8 | 1.546 | 1.674 | 1.792 |
| `par_noctx_const1024.octo` | no | 1024 | 1.690 | 1.821 | 1.795 |

Observations:

- Vector emit median rises from 1.481 ms at `N=1` to 1.830 ms at `N=16`
  (emitted IR bytes also grew from 2249 to 10057 in the same run), so the
  structural `lanes`/`elements` cost inputs track a measured compile-side
  cost direction; per-mille differences are within run-to-run noise and no
  threshold is derived.
- Parallel context and count changes stay within noise of each other at IR
  emission time; `count` is modeled as a runtime operand and no compile-time
  scaling is claimed from this table. `max_workers` stays the existing D115
  runtime bound (at most `min(count, 8)` native pthreads, 1 sequential).
- No plan alternative is selected and no performance budget is enforced.


## 2026-12-28 — V2 per-alternative runtime/code-size baseline (D272)

Host: same Ubuntu 20.04.6 x86-64 host (kernel 5.15.0-139, Intel i9-9900K),
Rust 1.96.0 debug build (`target/debug/octo`), clang-19 19.1.7, 9 samples
after one warmup, stdout/stderr discarded. Scratch fixtures live in git-ignored
`scratch/v2-alt-measure/`: `vec_loop.octo` runs 20,000 iterations of literal
`splat + lane-wise + + reduce_add` over `Vector[Int, 4]`; `par_work.octo`
runs `parallel_map(worker, 64)` with a 200-iteration pure worker.
`vec_loop.exe` and `par_work.exe` were built once with `OCTO_CACHE=0 octo
build`; native rows time direct executable execution, while interpreter rows
time the end-to-end `octo trace <fixture>` process (front end + lowered MIR
interpretation). These are development-loop baseline observations, not
selection thresholds, budgets, or cross-backend speed claims.

| alternative / case | fixture | min (ms) | median (ms) | mean (ms) |
| --- | --- | ---: | ---: | ---: |
| `llvm-vector` (compiled executable) | `vec_loop.octo` | 0.637 | 0.679 | 0.737 |
| `interpreter-lanes` (`octo trace`) | `vec_loop.octo` | 517.779 | 543.356 | 541.674 |
| `native-pthreads` (compiled executable) | `par_work.octo` | 0.638 | 0.659 | 0.670 |
| `sequential-parallel` (`octo trace`) | `par_work.octo` | 69.372 | 76.620 | 75.867 |

Code-size observations (bytes, same fixtures; `par_work_wasm.octo` is the
exported wasm library variant of the same worker):

| alternative / artifact | source | LLVM IR bytes | emitted artifact bytes |
| --- | --- | ---: | ---: |
| `llvm-vector` | `vec_loop.octo` | 5533 | 878872 (native executable) |
| `interpreter-lanes` | `vec_loop.octo` | n/a | n/a (host interpreter; no per-candidate code artifact) |
| `native-pthreads` | `par_work.octo` | 8971 | 878992 (native executable) |
| `sequential-parallel` | `par_work.octo` | n/a | n/a (host interpreter; no per-candidate code artifact) |
| `wasm-sequential` | `par_work_wasm.octo` | 8022 | 3025 (wasm module) |

Observations:

- The measured process-level difference between native compiled execution and
  `octo trace` is dominated by interpreter execution plus repeated front-end
  work for these small scratch loops; the table records raw baselines only.
- Native executable sizes are dominated by the shared runtime/startup code; the
  per-candidate difference between vector and parallel fixtures is within
  link variance, while emitted IR and wasm bytes reflect the candidate shape.
- The wasm-sequential alternative was measured for artifact size only; no
  wasm runtime measurement is claimed here.
- No alternative is selected (`chosen=none` stays), no threshold is derived,
  and no performance budget is enforced.

## 2026-12-28 — S3a owned x86-64 scalar slice (D277)

Host: same Ubuntu 20.04.6 x86-64 host (kernel 5.15.0-139, Intel i9-9900K),
Rust 1.96.0 debug build (`target/debug/octo`, `target/debug/octo-dev`),
clang-19 19.1.7, 7 samples for compile commands and 9 samples after one
warmup for executable runs; stdout/stderr discarded. Scratch fixture lives in
git-ignored `scratch/x86-measure/sum.octo`: `work(n)` runs a `while` loop with
checked `+`/`*`/`/`/`%` over 2,000,000 iterations and `main` prints the
result. `sum.s` was produced by `octo-dev x86-64`, assembled with `clang-19
-c`, and linked with the embedded runtime archive plus `-lpthread -ldl -lm`;
the LLVM executable was built once with `OCTO_CACHE=0 octo build` (default
`--opt 0`). Both executables printed the same value
(`5714287714285`). These are development-loop observations, not selection
thresholds or default-backend speed claims.

| measurement | owned x86-64 | LLVM path | note |
| --- | ---: | ---: | --- |
| emit median (ms) | 2.05 | 1.89 | `octo-dev x86-64` vs `octo emit --emit=ll`; includes CLI startup |
| cold build median (ms) | 67.86 | 95.06 | owned = clang assemble + link; LLVM = `octo build` with `OCTO_CACHE=0` |
| executable run median (ms) | 33.16 | 40.57 | direct execution of the same 2,000,000-iteration loop |
| assembly / IR size (bytes) | 6,767 | n/a | 198 lines of `.s` for owned |
| object size (bytes) | 2,520 | n/a | assembled owned object |
| executable size (bytes) | 878,936 | 878,904 | runtime-dominated; not a code-density claim |

Observations:

- The owned path's external assembler/link build is faster on this fixture
  because the LLVM path also emits/debug-info compiles textual IR at `--opt
  0`; no optimization or code-quality claim is made.
- Executable size is dominated by the shared runtime archive; the 32-byte
  difference is link/ordering variance, not a code-size measurement.
- Coverage is intentionally narrow (scalar MIR subset only); unsupported
  constructs are rejected with diagnostics and never fall back silently.

## 2026-12-29 — compiler self-profile baseline (D386)

Host: Ubuntu 20.04.6 x86-64 (kernel 5.15.0-139, Intel i9-9900K), Rust 1.96.0
debug build (`target/debug/octo-dev`), Clang 19.1.7, fixture `examples/fib.octo`,
9 samples with one warmup process per save. Phase medians are measured
in-process through the compiler library (front end resolve/type, borrow,
lowering, `--strip-checks proved`, and LLVM text emission); they exclude CLI
process startup and `clang-19`. Reproduce:

```sh
target/debug/octo-dev bench save scratch/bench-baseline.txt examples/fib.octo 9
target/debug/octo-dev bench compare scratch/bench-baseline.txt examples/fib.octo 9 10
target/debug/octo check examples/fib.octo --self-profile
target/debug/octo emit examples/fib.octo --emit=ll --strip-checks proved --self-profile
```

| phase | median (ms) |
| --- | ---: |
| front_resolve | 0.133 |
| borrow | 0.012 |
| lower | 0.017 |
| strip | 0.131 |
| emit_ll | 0.157 |
| total | 0.452 |

Observations:

- The saved baseline records `host=linux-x86_64`, `rustc=rustc 1.96.0
  (ac68faa20 2026-05-25)`, and `clang=Ubuntu clang version 19.1.7` with every
  number; comparisons print both baseline and current context and per-metric
  deltas.
- `octo check --self-profile` reports front/borrow/lower phases (strip,
  mir_passes, and emit are `0.000ms` for `check`); `octo emit --self-profile`
  adds strip, opt-in MIR pass application (D406), and LLVM text emission. Both
  write the profile line to stderr so `emit` stdout stays pure IR.
- `bench compare` exits 1 when any metric exceeds the tolerance percentage
  (default 10%); no test asserts timings or enforces a performance budget, and
  these are development-loop observations only.

## 2026-12-30 — V2 recipe emitters and target-fact baselines (D407)

Host: same Ubuntu 20.04.6 x86-64 host (kernel 5.15.0-139, Intel i9-9900K),
Rust 1.96.0 debug build (`target/debug/octo`), clang-19 19.1.7, 9 samples
after one warmup, stdout/stderr discarded. Scratch fixtures live in git-ignored
`scratch/v2-alt-measure/` (`vec_loop.octo` loop over `Vector[Int, 4]`;
`par_work.octo` `parallel_map(worker, 64)`), rebuilt at D407; native rows time
direct executable execution, interpreter rows time the end-to-end
`octo trace <fixture>` process. These are development-loop observations for
recipe cost inputs, not selection thresholds or budgets, and `chosen` remains
`none`.

| alternative / case | fixture | min (ms) | median (ms) | mean (ms) |
| --- | --- | ---: | ---: | ---: |
| `llvm-vector` (`--opt 0`) | `vec_loop.octo` | 0.615 | 0.664 | 0.667 |
| `llvm-vector` (`--opt 2`) | `vec_loop.octo` | 0.416 | 0.456 | 0.459 |
| `scalar-form` owned (`--opt 0`) | `vec_loop.octo` | 0.601 | 0.628 | 0.727 |
| `interpreter-lanes` (`octo trace`) | `vec_loop.octo` | 532.007 | 572.040 | 569.293 |
| `native-pthreads` (`--opt 0`) | `par_work.octo` | 0.644 | 0.713 | 0.711 |
| `native-pthreads` (`--opt 2`) | `par_work.octo` | 0.593 | 0.614 | 0.621 |
| `sequential-parallel` (`octo trace`) | `par_work.octo` | 71.409 | 76.292 | 77.445 |

Code-size and debug-section observations (bytes; `readelf -SW` on the linked
executables, emitted IR from `octo emit --emit=ll`):

| artifact | fixture / flags | IR bytes | executable bytes | `.debug_info` | `.debug_line` |
| --- | --- | ---: | ---: | ---: | ---: |
| `llvm-vector` | `vec_loop.octo`, `--opt 0` | 5441 | 878872 | 162327 | 100740 |
| `llvm-vector` | `vec_loop.octo`, `--opt 2` | 5441 | 878872 | 162327 | 100740 |
| `scalar-form` owned | `vec_loop.octo`, `--opt 0` | n/a | 883888 | 162578 | 101129 |
| `native-pthreads` | `par_work.octo`, `--opt 0` | 8764 | 878992 | 162327 | 100740 |
| `native-pthreads` | `par_work.octo`, `--opt 2` | 8764 | 878992 | 162327 | 100740 |

Observations:

- `target.rs::TargetProfile::facts()` supplies the `simd_bits`, vector backend,
  `max_workers`, `effective_workers`, `dispatch`, `context_supported`, and
  debug-info cost inputs used by the D407 recipes; measured `--opt 0` vs
  `--opt 2` rows show the vector and native-pthreads runtime direction while
  the linked executable size and debug sections stay dominated by the shared
  runtime archive (identical at `--opt 0`/`--opt 2` for these fixtures).
- Decoded debug line tables contain no fixture source line rows for these
  textual-IR artifacts; D407 records that honest baseline rather than claiming
  fixture debug-info parity.
- Interpreter rows include front-end/process startup; no cross-backend speed
  claim or threshold is derived, no performance budget is enforced, and
  `chosen=none` stays unchanged.
