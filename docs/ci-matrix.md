# Clang/LLVM CI matrix

> **Canonical role:** Clang/LLVM gate command, supported environments, and current measured matrix (no per-slice diary or duplicated suite totals).

The IR snapshot suite, end-to-end run/wasm/Rust-interop tests, and formatter
fixture sweep run under each matrix Clang through `SNAKE_CLANG`. Every test
harness honors `SNAKE_CLANG` (unset, the compiler resolves `clang-19`), so the
same workspace suite genuinely exercises the selected compiler. Per-slice
historical verification belongs in `docs/decisions.md`; suite totals belong in
the generated counts block in `docs/handover.md`.

## Gate command

```sh
./scripts/ci.sh                 # clang-19 (pinned reference)
./scripts/ci.sh clang-19 clang-20 clang-23
```

The script runs `cargo fmt --all -- --check` once, then
`SNAKE_CLANG=<clang> cargo test --workspace` for each executable and prints
one summary line per leg. The workspace run includes the compiler `llvm_ir`
unit tests, the `m0.rs` UI IR snapshots and run goldens, interop/wasm tests,
devtool audits, and the formatter fixture sweep.

## Supported environments and CI workflow

- Local host: Ubuntu 20.04 x86-64 with Rust 1.96.0 and the
  `wasm32-unknown-unknown` target installed; Clang 19.1.7 at `/usr/bin/clang-19`,
  Clang 20.1.8 / 23.1.9 installed from `apt.llvm.org` focal with
  `lld-20`/`lld-23`; Node 22.22.3 for the wasm host tests.
- CI workflow `.github/workflows/ci.yml`: `ubuntu-24.04` fail-fast-off matrix
  with Clang 19, 20, and 23 from `apt.llvm.org/noble` (`clang-<N>` +
  `lld-<N>`), Rust 1.96.0 with `rustfmt` and the wasm target, Node 22, and
  `scripts/ci.sh`. The workflow was validated locally with `actionlint 1.7.7`;
  it has not run on a hosted GitHub remote (none is configured in this
  workspace), so hosted-CI results must not be claimed.

## Measured matrix (2026-12-26)

Workspace at `D124`; Rust 1.96.0 for every leg (no external crates);
`cargo fmt --all -- --check` clean on each leg. Each row ran the full workspace
suite through `./scripts/ci.sh` at the current commit.

| Clang | Environment | Result |
| --- | --- | --- |
| 19.1.7 (`clang-19`) | Ubuntu 20.04 host, Rust 1.96.0, Node 22.22.3 | full workspace suite green via `./scripts/ci.sh clang-19` |
| 20.1.8 (`clang-20`) | Ubuntu 20.04 host, apt.llvm.org focal, Rust 1.96.0, Node 22.22.3 | full workspace suite green via `./scripts/ci.sh clang-20` |
| 23.1.9 (`clang-23`) | Ubuntu 20.04 host, apt.llvm.org focal, Rust 1.96.0, Node 22.22.3 | full workspace suite green via `./scripts/ci.sh clang-23` |
