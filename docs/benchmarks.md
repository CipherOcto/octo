# Performance baseline

> **Canonical role:** measured development-loop timings only (no counts, decisions, or roadmap).

Recorded wall-clock measurements for the development loop. These are
observations on one host, not budgets or guarantees; no test asserts timings.
Re-run the command below and replace/append the table when the pipeline
changes.

## Reproduce

```sh
cargo test -p snake-cli --test baseline -- --ignored --nocapture
```

The harness spawns the debug `snake` binary on `examples/fib.snake` for 9
samples per case (`check`, `emit --emit=ll`, `build` with cache disabled,
`build` with a warm cache, `run` with cache disabled, `run` with a warm
cache). Cold cases set `SNAKE_CACHE=0`; warm cases use a fresh temporary
`SNAKE_CACHE_DIR`. It prints min/median/mean milliseconds.

## 2026-12-25 — warm executable cache (D030)

Host: Ubuntu 20.04.6 x86-64, kernel 5.15, i9-9900K; Rust 1.96.0 (debug
build), clang-19 19.1.7, 9 samples, fresh cache directory, fixture
`examples/fib.snake`.

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 0.95 | 0.99 | 1.01 |
| emit-ir | 1.02 | 1.06 | 1.06 |
| build-cold (`SNAKE_CACHE=0`) | 79.92 | 81.06 | 81.22 |
| build-warm | 17.59 | 18.05 | 18.04 |
| run-cold (`SNAKE_CACHE=0`) | 80.75 | 82.68 | 82.47 |
| run-warm | 17.35 | 17.58 | 17.70 |

Observations:

- `check` and IR emission are ~1 ms; cold native compile/link (~80 ms) is
  dominated by the `clang-19` invocation and link of the runtime archive.
- Warm `build`/`run` (~18 ms) is ~4.5x faster than cold. The remaining time is
  dominated by the `clang-19 --version` identity probe (~10 ms measured
  separately) plus process startup, IR emission, cache-key hashing, and file
  copy.
- Hashing the 7.3 MB embedded runtime archive in the cache key made warm
  builds ~74 ms; the build-time runtime digest (`SNAKE_RUNTIME_DIGEST`,
  D030) removed that overhead.

No earlier baseline was recorded before D030 (the pre-cache figures above
under "cold" are the baseline for comparison). Future slices should append a
new dated table rather than overwrite history.


## 2026-12-26 — typed textual LLVM IR substrate (D108)

Host: same host as the 2026-12-25 table (Ubuntu 20.04.6 x86-64, kernel 5.15,
i9-9900K; Rust 1.96.0 debug build, clang-19 19.1.7, 9 samples, fresh cache
directory, fixture `examples/fib.snake`). The previous 2026-12-25 table is
the before-reference for this refactor.

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 1.05 | 1.09 | 1.10 |
| emit-ir | 1.20 | 1.25 | 1.26 |
| build-cold (`SNAKE_CACHE=0`) | 82.02 | 85.85 | 100.83 |
| build-warm | 17.13 | 17.61 | 17.61 |
| run-cold (`SNAKE_CACHE=0`) | 82.81 | 84.99 | 88.59 |
| run-warm | 17.80 | 18.58 | 18.47 |

Observations:

- IR emission remains sub-millisecond-to-low-millisecond scale (debug build;
  median 1.25 ms vs 1.06 ms before); cold/warm native cases are dominated by
  `clang-19`/process overhead and stay within run-to-run noise.
- No performance budget is enforced; these are observations only.

## 2026-12-26 — module object cache slice (D110)

Host: same Ubuntu 20.04.6 x86-64 host and clang-19 19.1.7 setup; Rust 1.96.0
debug build, 9 samples, `cargo test -p snake-cli --test baseline -- --ignored
--nocapture`, fixture `examples/fib.snake` (single module, which intentionally
keeps the whole-program path and D030 executable cache). Separate compilation
and the `obj-`/`exe-` module caches are exercised by
`crates/cli/tests/modules.rs` (cold build compiles 3 module objects; editing
only the entry module compiles 1 new object and relinks).

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 1.06 | 1.10 | 1.16 |
| emit-ir | 1.24 | 1.35 | 1.36 |
| build-cold (`SNAKE_CACHE=0`) | 81.31 | 83.83 | 84.17 |
| build-warm | 17.59 | 19.10 | 18.84 |
| run-cold (`SNAKE_CACHE=0`) | 83.03 | 83.92 | 84.12 |
| run-warm | 17.50 | 18.03 | 18.11 |

Observations:

- Single-module timings remain within run-to-run noise of the D108 table;
  this slice deliberately leaves the single-module IR/cache path unchanged.
- No performance budget is enforced; multi-module object reuse is verified by
  the invocation-count assertions in `modules.rs`, not by a timing budget.

## 2026-12-26 — acceleration substrate: target/optimization profiles (D112)

Host: same Ubuntu 20.04.6 x86-64 host (kernel 5.15, i9-9900K, Rust 1.96.0
debug build, clang-19 19.1.7), 9 samples, fresh cache directory, fixture
`examples/fib.snake`; `cargo test -p snake-cli --test baseline -- --ignored
--nocapture`. Default `--opt 0`/`--cpu generic` flags are unchanged by D112,
so this table is the post-D112 development-loop reference.

| case | min (ms) | median (ms) | mean (ms) |
| --- | ---: | ---: | ---: |
| check | 1.05 | 1.09 | 1.10 |
| emit-ir | 1.24 | 1.26 | 1.28 |
| build-cold (`SNAKE_CACHE=0`) | 78.50 | 80.63 | 81.51 |
| build-warm | 17.00 | 17.26 | 17.27 |
| run-cold (`SNAKE_CACHE=0`) | 80.36 | 82.22 | 82.75 |
| run-warm | 17.12 | 17.44 | 17.49 |

Observations:

- Default dev-loop timings stay within run-to-run noise of the D110 table;
  selecting `--opt`/`--cpu` is opt-in and does not change the default command
  line or IR text.
- Cache isolation between profiles is verified behaviorally by
  `crates/cli/tests/accel.rs` (`--opt 0` and `--opt 2` produce two `exe-`
  entries); optimized runtime speed is not claimed or budgeted here.
