# snake (working name)

A fresh Python-ish systems language prototype: static typing with local
inference, move semantics without surface lifetimes, explicit contracts with
proof-lite verdicts, and a single LLVM native backend driven by textual IR.
The compiler bootstrap is Rust.

Working name and file extension (`.snake`) are placeholders and can change
cheaply before M0 is finished.

## Status

Pre-code. Design and handover documentation are complete; the next task is the
M0 walking skeleton described in [docs/plan.md](docs/plan.md).

## Start here

1. [AGENTS.md](AGENTS.md) — rules and invariants for agent sessions.
2. [docs/handover.md](docs/handover.md) — where the previous session stopped
   and the concrete first task.
3. [docs/design.md](docs/design.md) — language, pipeline, toolchain, and
   deliberate non-goals.
4. [docs/plan.md](docs/plan.md) — milestones with exit criteria.
5. [docs/research-notes.md](docs/research-notes.md) — what was learned from the
   Blood, Rattle, and Ahsare exploration that shaped the design.

## Host toolchain

- Rust 1.96.0 (`rustc`, `cargo`)
- Clang 19: `/usr/bin/clang-19` (LLVM 19 tools under `/usr/lib/llvm-19/bin`)
- Linux x86-64; default `clang` on this host is 10 and must not be used.
- No Bazel, no sudo assumption.
