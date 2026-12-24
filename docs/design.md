# Design: snake (working name)

Status: pre-code design. This document is normative for the prototype until
replaced by a recorded decision in `docs/handover.md`.

## 1. Goal

Design a fresh Python-ish systems language that takes the best engineering
ideas from Blood, Rust, Rattle, and Ahsare, and build a smallish prototype with
a Rust bootstrap and an LLVM native backend.

The prototype should prove four things:

1. Python-like syntax can feel natural without dynamic semantics or Python
   compatibility baggage.
2. Ownership and memory safety can work without writing lifetime annotations
   in the surface language.
3. Contracts can be a normal compiler stage, with runtime enforcement first
   and honest proof-lite verdicts later.
4. A small compiler can have a fast, inspectable, deterministic development
   loop and emit native code through LLVM textual IR.

## 2. What is borrowed from where

| Source | Take | Do not take |
| --- | --- | --- |
| Blood | Single canonical pipeline; inspectable `--emit` stages; textual LLVM IR emitter; trace interpreter over checked IR; deterministic golden tests; source-located runtime errors; freestanding runtime; fast single-binary workflow | Its full BIR/query/store complexity, self-hosting bootstrap, or UI stack in the prototype |
| Rust | Move semantics and explicit `.clone()`; enums and `match`; `Option`/`Result`; Cargo workspace; `rustc` bootstrap host; LLVM as backend | Surface lifetime annotations, macros, traits-heavy generics, and heavyweight stdlib in the first prototype |
| Rattle | Contracts/verification as a first-class pipeline stage with honest `proved`/`unknown`/`failed` outcomes; respect for a trust boundary | AnTT, dependent types, a proof assistant, a verified backend, x86 model, Bazel, multi-hour bootstrap |
| Ahsare | Python spelling and indentation; `requires`/`ensures`; agent-readable diagnostics (what failed, where, one fix); honest reporting of negative measurements | Python compatibility, `.py`/`.ahs` dual semantics, multiple execution paths (tree-walk, VM+Cranelift, JIT, C99 AOT, WASM), AI/GPU features |

The prototype is deliberately narrower than any of the four.

## 3. Language slice

### 3.1 Surface syntax

Python-style indentation, `def`, `if`/`elif`/`else`, `while`, `for`, `struct`,
`enum`, `match`, and `#` comments. Example:

```python
def clamp(x: Int, lo: Int, hi: Int) -> Int:
    requires lo <= hi
    ensures lo <= result and result <= hi
    if x < lo:
        return lo
    elif x > hi:
        return hi
    else:
        return x

def main():
    print(clamp(7, 0, 5))
```

- Working file extension: `.snake` (placeholder).
- Blank lines and comments are not significant to layout; indentation creates
  `INDENT`/`DEDENT` tokens. Mixed tabs and spaces in one block are rejected
  with a dedicated diagnostic.
- Function signatures require parameter and return annotations (except
  `main`/`None` where inference is unambiguous). Local variable types are
  inferred from initializers.
- Local bindings are mutable by default using assignment (`x = x + 1`), for
  Python-ish ergonomics. Borrow checking still protects references.
- No exceptions. `return`, `break`, and `continue` are the only non-local
  control flow in the first slice.

### 3.2 Types and values

- `Int`: 64-bit signed, with trapping overflow by default. No arbitrary
  precision; explicit wrapping operations come later if needed.
- `Bool`, `Str` (owned UTF-8 string), `List[T]`.
- `None`/unit for functions without a result.
- `Option[T]` and `Result[T, E]` as prelude enums.
- User-defined `struct`s and `enum`s with `match` in M2.
- Generics: deferred to M2/M3; monomorphization is the intended approach, with
  prelude generic types first.
- `print` is a builtin in M0, resolved by the checker and lowered to a
  runtime call (`snake_print(ptr, i64)`). In M0 it takes exactly one `Str`
  and writes the bytes plus a trailing newline. It may move into a prelude
  layer later (D002).

### 3.3 Memory model

- Scalars (`Int`, `Bool`, `None`) are `Copy`.
- Heap owners (`Str`, `List[T]`, structs/enums containing owners) are affine:
  assignment or passing by value moves ownership; reuse after a move is a
  compile error with a suggested fix (`.clone()` or pass a reference).
- `.clone()` is explicit deep copy for owners.
- References: `ref T` and `mut ref T` are allowed on function parameters only
  in the initial borrow model. Calls are checked for aliasing and liveness; no
  references escape the call, no returning references, no surface lifetime
  annotations. Expand only after this works.
- No GC. Drop of owned buffers is deterministic at scope exit. User-defined
  destructors are out of scope for the first prototype; implicit drop covers
  built-in heap owners.
- Bounds checks on `List` indexing; overflow checks on `Int` arithmetic.
  Failures abort with a source-located message.

### 3.4 Contracts and proof-lite

- `requires` and `ensures` clauses appear at the top of a function body before
  executable statements. `result` names the return value in `ensures`.
- Contracts enter the grammar in M3; M0–M2 do not need to parse them. When
  enforced, failures abort with the contract clause, function name, and source
  location.
- M3: static proof-lite for a bounded fragment: `Int`/`Bool`, arithmetic and
  comparisons, path conditions from `if`/`return`, function-call-free or
  inlined straight-line code, and loops only when annotated with an explicit
  `invariant`. The checker reports `proved`, `unknown`, or `failed`. Unknown
  is an acceptable and visible result.
- Runtime contract checks stay in the binary unless an explicit flag removes
  them; unproved contracts are never dropped implicitly.

## 4. Pipeline

```text
source
  → lexer (INDENT/DEDENT, reject mixed tabs/spaces)
  → AST
  → name resolution + type checking
  → typed HIR
  → ownership/borrow checking
  → contract lowering / obligation generation
  → CFG MIR
  → LLVM IR text
  → clang-19
  → executable
```

- `check` runs through contracts/obligations and stops before codegen.
- `--emit=ast|hir|mir|ll` exposes each stage as text for debugging and
  snapshot tests. Emitting an intermediate stage never runs later stages.
- Diagnostics carry a stable code (for example `E0001`), a source span, a
  primary message, and a short fix hint where the compiler knows one. The
  exact M0 format and codes (`E0001`–`E0004`) are recorded in D004.
- The trace interpreter consumes the same typed HIR and performs the same
  runtime checks as native code. Native execution is authoritative.
  Differential tests compare observable behavior: stdout, exit status, and
  failure kind/source location.

## 5. LLVM and toolchain

- Emit modern LLVM IR text with opaque pointers and a target triple. Compile
  and link by invoking Clang on the `.ll` file plus the runtime staticlib.
- Why textual IR instead of `inkwell`/`llvm-sys`:
  - no Rust crate/LLVM version lock;
  - IR is inspectable and snapshot-testable;
  - upgrading to a newer LLVM is a driver/flag change validated by the same
    IR tests;
  - faster prototype iteration and no C++ build dependency in Cargo.
- Pinned reference backend: `/usr/bin/clang-19` (LLVM 19.1.7 on the current
  host). `/usr/lib/llvm-19/bin` contains `clang`, `llc`, `opt`, and `wasm-ld`.
  Ubuntu's default `clang` on this host is 10 and is not used.
- Driver resolution order: `SNAKE_CLANG`, then `clang-19`, then a clear
  error. A future LLVM version is selected through the same variable and must
  pass the IR test suite. Do not chase newer LLVM versions before M1 is green.
- Default compile modes: development uses `-O0 -g`; release uses `-O2` (or
  `-O3` once measured). Linking flags are hidden behind the driver.
- First target: Linux x86-64 GNU only. M0 emits the host Clang triple
  `x86_64-pc-linux-gnu` (conceptually the same target as
  `x86_64-unknown-linux-gnu`) to avoid `-Woverride-module`; see D003. WASM
  (`wasm32` via `wasm-ld-19`) is a deferred M4+ option, not an M0
  requirement.
- Debugging in M0–M2: source locations for runtime failures are passed as
  constants by the compiler, so useful errors do not depend on DWARF. Rich
  DWARF line tables are a later milestone; the trace interpreter covers
  line-level tracing meanwhile.

## 6. Bootstrap and runtime

- Compiler host: Rust 1.96.0, Cargo workspace, Rust 2024 edition. No Bazel.
- Crates:
  - `snake-compiler`: lexer, parser, resolver/types, HIR, borrow, contracts,
    MIR, LLVM IR text emitter, driver.
  - `snake-cli`: the `snake` binary and subcommands.
  - `snake-runtime`: `#![no_std]` Rust staticlib, `panic = "abort"`, C ABI.
- Runtime initial responsibilities:
  - allocation primitives for heap owners;
  - `print`/stdout writing;
  - abort paths for bounds/overflow/contract failures with a source-location
    string;
  - process exit codes (0 success, nonzero failure).
- The runtime is linked by Clang as a static archive. M0 measured link
  command: `clang-19 -O0 -g <module.ll> <libsnake_runtime.a> -o <out>`
  (D003). The runtime archive is compiled from `crates/runtime/src/lib.rs`
  by `crates/compiler/build.rs` and embedded in the compiler binary; the
  driver materializes it to a temporary file for the link, and
  `SNAKE_RUNTIME` overrides the embedded archive. The runtime defines a
  no-op `rust_eh_personality` shim so the toolchain's unwinding-built
  `core` objects link under `panic = "abort"`.
- Self-hosting is explicitly out of scope for the prototype. Port the runtime
  to the new language later only after the surface language is stable.
- Do not implement a Cranelift/JIT path. LLVM native compilation is fast
  enough at prototype scale, and the HIR interpreter covers fast tracing and
  testing.

## 7. Target repository layout

```text
.
  Cargo.toml                    # workspace
  rust-toolchain.toml           # 1.96.0
  crates/
    cli/
      src/main.rs               # snake binary: check|build|run|emit
      tests/m0.rs               # file-based run/ui/IR harness + CLI checks
    compiler/
      build.rs                  # compiles + embeds the runtime staticlib
      src/
        lexer.rs  parser.rs  ast.rs  diag.rs
        resolve.rs  hir.rs
        llvm_ir.rs  driver.rs  lib.rs
    runtime/
      src/lib.rs                # no_std Rust staticlib (test = false)
  examples/hello.snake
  tests/
    run/<name>/                 # input.snake, expected.stdout/exit[/stderr]
    ui/<name>/                  # input.snake, expected.stderr or expected.ll
  docs/
    decisions.md                # decision audit trail
```

M0 is a subset of the intended shape. Still to arrive in later milestones:
`types.rs`, `borrow.rs`, `contracts.rs`, `mir.rs`, `lib/`, `tests/oracle/`,
`tests/budget/`. M0 uses `resolve.rs` for resolution, minimal types, and HIR
lowering; the generated IR is deterministic (fixed `source_filename`,
`x86_64-pc-linux-gnu` triple) and snapshotted exactly.

## 8. Non-goals for the prototype

- Python compatibility, `.py` files, shared object semantics, `eval`, dynamic
  typing.
- Exceptions, stack unwinding, GC.
- Surface lifetime syntax, escaping references, full Rust borrow checking.
- Proof assistant, dependent types, verified backend, x86 model.
- Bazel, multiple compilers, a JIT, or a C99/AOT fallback path.
- Self-hosting the compiler or runtime early.
- Async, traits/macros, rich stdlib, package registry, formatter polish,
  C FFI, WASM, GPU/AI features.

## 9. Open decisions

Resolved during M0 (rationale in `docs/decisions.md`):

- Language/repo name, `.snake` extension, and `snake` CLI name: kept
  provisionally (D001).
- `print` is a builtin intrinsic in M0 (D002).
- Diagnostic format and stable codes `E0001`–`E0004` (D004).
- Golden-test conventions and exact IR snapshots (D005).
- Target triple, Clang link command, and runtime embedding (D003).

Still open for later milestones:

- Exact syntax for struct methods and closures (deferred until M2).
- Whether proof-lite uses an in-tree linear solver or an optional external
  SMT process (M3; prefer in-tree for the bounded fragment; no unverified
  dependency).
- `--trace`/interpreter CLI spelling and trace event format (M1).
