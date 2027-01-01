# Agent instructions

> **Canonical role:** repository rules, canonical-document contract, and invariant summaries.

Read in this order before changing anything:

1. `docs/handover.md`
2. `docs/design.md`
3. `docs/plan.md`
4. `docs/forward-design.md` (when starting a gated epic)
5. `AGENTS.md` (this file)

`docs/design.md` is the current design authority. `docs/forward-design.md` is
design-only research input for gated epics; no direction there is authorized
semantics until a decision records it. If code and docs disagree, fix the docs
in the same change or raise the conflict explicitly; do not silently drift.

## Canonical document roles

Each canonical document carries the matching `> **Canonical role:** ...`
banner, and `octo-dev audit` enforces these roles (D124), extended with the
forward-engineering design role in D125. Keep each fact in
its canonical home and link or summarize elsewhere; do not bypass the gate by
adding archive/status chains or duplicate measured totals.

| Document | Canonical role |
| --- | --- |
| `README.md` | Overview, quick start, and repository map; no decision changelog or measured totals. |
| `docs/handover.md` | Current state, generated counts block, pitfalls, immediate next slice, and host environment; no milestone archive, roadmap duplication, or repeated totals. |
| `docs/design.md` | Current language semantics, ABI, pipeline, and non-goals; no implementation-status history or measured totals. |
| `docs/forward-design.md` | Research-backed forward-engineering directions, staging, and acceptance criteria for gated epics; design-only, no authorized semantics or implementation, and no status history or measured totals. |
| `docs/plan.md` | Milestone history, exit criteria, and forward roadmap; no per-decision rationale, test inventories, or measured totals. |
| `docs/decisions.md` | Decision rationale and decision history; the only home for per-decision details and historical verification. |
| `docs/ci-matrix.md` | Clang/LLVM gate command, supported environments, and current measured matrix; no per-slice diary or repeated totals. |
| `docs/benchmarks.md` | Measured development-loop timings only; no counts, decisions, or roadmap. |

`octo-dev audit` rejects missing/wrong role banners, missing README document
links, archived handover headings/subsections, design/plan status-history
markers, missing forward-design required sections or status-history markers,
`After DNNN` matrix diary entries, duplicated suite-total labels outside
the handover counts block, and (D394) a root `AGENTS.md` over the 32 KiB
runtime context budget or missing/mislinked package-local worker guides.

## Repository rules

- This is a from-scratch prototype. Modify only this repository. The sibling
  repositories `blood`, `ahsare`, `rattle`, `rust`, `ghc`, and `zig` are
  read-only references.
- Do not copy source code from the reference repositories without checking
  their licenses. Borrow architectural ideas, not files.
- Keep local scratch artifacts in git-ignored `scratch/`. Do not commit
  scratch files or reference-repository checkouts.
- Every new language feature needs at least one test at the stage it changes:
  parser/checker diagnostic tests, IR snapshot tests, end-to-end run tests,
  or interpreter-vs-native differential tests.
- Do not add an unimplemented CLI flag to `--help`.
- Record measured timings before enforcing any performance budget.
- Keep each fact in one canonical home and reference/summarize sparingly
  elsewhere: decision rationale in `docs/decisions.md`, language semantics in
  `docs/design.md`, milestone history in `docs/plan.md`, current state and
  pitfalls in `docs/handover.md`, matrix measurements in
  `docs/ci-matrix.md`, timings in `docs/benchmarks.md`. Do not copy full
  descriptions into every doc when a short link/summary suffices.

## Worker guides (package-local)

The root guide stays within the runtime context budget (32 KiB, enforced by
`octo-dev audit`, D394). Detailed domain invariants live in package-local
worker guides that link the canonical documents and record decision pointers;
read the matching guide before changing that area, and keep facts in their
canonical home rather than duplicating them across guides:

| Area | Worker guide | Use when |
| --- | --- | --- |
| Front end and language surface | `crates/compiler/guides/frontend.md` | parser/AST/resolver/HIR, modules/interfaces, generics/traits/bounds, methods/operators/tuples/patterns |
| Ownership and dataflow | `crates/compiler/guides/ownership-dataflow.md` | places/assignment/swaps/compounds, borrow/move/drop, CFG/dataflow/shared foundations |
| Contracts and proof | `crates/compiler/guides/proof.md` | requires/ensures/invariants, proof-lite fragment/rules/limits/evidence, strip-checks |
| Backends, ABI, runtime | `crates/compiler/guides/backends.md` | LLVM text IR, owned x86-64, wasm32, C/Rust ABI, runtime, caches, profiles, Clang toolchain |
| Tooling and workflow | `crates/devtool/guides/tooling.md` | formatter, manifest, `octo-dev` audit/counts/map/show/deps/bench/fuzz, token/workflow rules |

## Session workflow rules

These rules come from the session efficiency survey and apply to every agent
session in this repository:

- Batch independent reads/searches/edits into one response; consolidate
  exploratory `sed`/`grep`/`ls`/`cat` probes rather than issuing one command
  per probe. Search commands are cheap to run but each round-trip costs model
  latency.
- Iterate with focused tests (`cargo test -p ... <filter>`,
  `cargo test -q -p octo-compiler meta::tests`,
  `cargo test -q -p octo-dev --test devtool`), then run the full workspace
  suite and Clang matrix once per slice before commit. Do not rerun the full
  suite after every edit.
- Launch long runs (`cargo test --workspace`, `./scripts/ci.sh ...`) in the
  background, do independent read-only or doc work while they run, and read
  the result when needed. Do not spin with repeated short `task_output` polls
  when a completion notification will resume the turn. Never modify tracked
  files while tests or the Clang matrix run against the working tree.
- Prefer dedicated `read`/`edit`/`write`/`grep`/`glob` tools for edits and
  targeted lookups, and `scratch/patch_*.py` scripts with exact unique-match
  assertions for multi-site source/doc edits.
- Use `octo-dev counts --write`/`refresh` (never hand-edit counts), and keep
  generated artifacts such as `tests/wasm/expected.ll` untouched unless the
  slice changes their inputs.

## Core architecture invariants

- **Python-ish, not Python-compatible.** No `.py` execution mode, no dynamic
  typing, no `eval`, no dual semantics.
- **Canonical pipeline:**
  `tokens → AST → resolve/types → typed HIR → borrow → owner lowering →
  structured MIR (with contract Checks) → LLVM IR text → clang-19 → executable`.
  Typed CFG/machine-IR/optimizer views are analysis-only unless a recorded
  decision migrates a consumer. Owned x86-64 is explicit via
  `OCTO_BACKEND=owned`; unsupported constructs fail with stable labels and
  never silently fall back to LLVM, and wasm32 stays on the LLVM path until a
  target decision.
- **One LLVM backend.** Emit textual LLVM IR compiled by `clang-19` (or
  `OCTO_CLANG`); no inkwell/llvm-sys, Cranelift, JIT, or C99 backend. The
  freestanding wasm32 library target uses the same textual IR and
  `clang-19`/`wasm-ld` with zero imports.
- **One interpreter, explicit ownership.** Scalars copy; heap owners move;
  `.clone()` is explicit; `ref`/`mut ref` are call-scoped borrows. Affine
  values drop deterministically and leaks trap at runtime finish. No
  exceptions, unwinding, GC, or implicit mutable sharing.
- **Narrow interop only.** `unsafe` is out of scope for Octo programs; only
  the explicit C ABI (`extern "C"`/`export "C"`, `--link`, `--library`,
  `runtime --host`) and pinned native Rust ABI (`extern "Rust"`/`export
  "Rust"`, Rust 1.96.0 x86-64 Linux profile) cross the boundary. C-ABI shape
  classification and SysV placement are single-source in
  `crates/compiler/src/abi.rs`; no backend-local ABI rules.
- **Stable module interfaces (v6).** `crates/compiler/src/interface.rs` owns
  canonical rendering, parsing, fingerprints
  (`octo-module-interface-v6`/`octo-iface-v6:`), and cache identities; do not
  consume interfaces for linking or widen them without a new recorded decision.
- **Gated features require decisions.** Do not add closures, dynamic dispatch,
  trait objects, blanket/overlapping or primitive/operator impls, trait
  generics/associated types, generic ABI/export/extern/`main` signatures,
  floats/tensors, general C FFI, partial affine moves, reference patterns,
  custom-index place chains/projections/compound/swap/parallel targets,
  eager lowering of short-circuit Bool operands, or new CLI/help flags
  without a recorded decision and tests.
- **Dependencies:** std + `octo-compiler` only; no external crates or proc
  macros. Keep local scratch under git-ignored `scratch/`.
- **Gates:** `cargo fmt --all -- --check`, `git diff --check`,
  `octo-dev audit`, `octo-dev counts --check`, `octo-dev refresh --check`,
  full workspace tests, and `./scripts/ci.sh clang-19 clang-20 clang-23` before
  commit; never hand-edit generated counts (`octo-dev counts --write`). See
  the tooling guide for `octo-dev` commands and token/workflow rules.
