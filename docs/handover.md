# Handover

Date: 2026-12-24
Repo: `/mnt/kingston/projects/tools/snake`
State: **M0 and M1 complete and green.** The core typed language compiles
natively through textual LLVM IR and also runs on the typed-HIR trace/oracle
interpreter. See `docs/decisions.md` for the decision audit trail (D001–D010).

## Where we left off

M1 was implemented in this session on top of the M0 walking skeleton.

### M1 additions

- **Front end** (`lexer.rs`, `parser.rs`, `ast.rs`):
  - keywords `if`/`elif`/`else`/`while`/`for`/`in`/`break`/`continue`/`and`/
    `or`/`not`/`True`/`False`; operators `+ - * / % == != < <= > >=`, `->`,
    `..`, `=`; same INDENT/DEDENT layout rules.
  - typed parameters (`name: Type`), optional return annotation (`-> Type`,
    default `None`), local assignment, `if`/`elif`/`else`, `while`,
    `for i in start..end`, `break`, `continue`, bare/valued `return`, calls,
    precedence with short-circuit `and`/`or` and unary `not`/`-`.
- **Resolver/types** (`resolve.rs`, rewritten `hir.rs`):
  - two-pass function table (forward calls and recursion), typed HIR with
    per-local IDs and per-function `loop_id`s.
  - block-scoped locals declared by first assignment, mutable reassignment
    with fixed types, no local shadowing; loop var is a fresh scope binding.
  - expression/statement type checking, span-based `E0004` diagnostics,
    `E0005` for `break`/`continue` outside a loop, return-on-every-path check
    for non-`None` functions, `main` signature and no-call checks.
- **LLVM IR** (`llvm_ir.rs`): `%Str = { ptr, i64 }`; `i64`/`i1` scalars; alloca
  locals; branches for `if`/`while`/`for`; short-circuit `and`/`or` via phi;
  `llvm.sadd/ssub/smul.with.overflow.i64` checks; zero/`INT64_MIN` division
  checks; runtime `snake_print_int`, `snake_print_bool`, `snake_str_concat`,
  `snake_str_eq`; source-located trap strings and `snake_abort`.
- **Runtime** (`crates/runtime/src/lib.rs`): Int decimal printing (handles
  `i64::MIN`), Bool printing, `malloc`-backed `snake_str_concat`,
  `snake_str_eq`; existing Str print/abort/personality shim retained.
  Concatenated strings are intentionally not freed in M1 (M2 adds drops).
- **Shared traps** (`trap.rs`): one `TrapKind`/`Trap::message` formatter used
  by native codegen and the interpreter:
  `<source>:<line>:<col>: runtime error: <description>`.
- **Interpreter** (`interp.rs`) and CLI:
  - `interp::run` (silent, captures stdout/trap) and `interp::run_with_trace`
    (events + locals); same overflow/division checks and messages as native.
  - CLI subcommand `snake trace <file>`: program stdout on stdout, trace
    events and trap line on stderr; exit 0/1. No `--trace` flag is advertised.
  - Trace lines: `call name(args) | locals: ...`, `assign name = value |
    locals: ...`, `print value`, `return [value] | locals: ...`, indented two
    spaces per call depth; `Str` values are Rust-debug quoted.
- **Fixtures/tests**:
  - `examples/fib.snake`; `tests/run/hello`, `tests/run/helper` (unchanged).
  - `tests/ui/`: `syntax_error`, `mixed_indentation`, `ir_hello` (updated IR
    snapshot), `type_error` (E0004), `ir_arith` (overflow/`if` IR snapshot).
  - `tests/oracle/`: `fib`, `fizzbuzz`, `control_flow`, `overflow_add`,
    `div_zero`, `div_overflow`, `neg_overflow`.
  - `tests/trace/`: `basic`, `trap`.
  - `crates/cli/tests/oracle.rs` (interpreter vs native) and
    `crates/cli/tests/trace.rs` (trace goldens).
  - Measured at this session: `cargo test` → 33 compiler unit tests, 7 CLI
    `m0.rs` tests, 1 oracle suite test (7 cases), 1 trace suite test (2 cases);
  all pass. `cargo fmt --check` clean. No timings recorded yet.
- **Docs**: `docs/decisions.md` D007–D010; `docs/design.md` updated for M1
  syntax/types/traps/layout/open decisions; `docs/plan.md` M1 marked complete;
  `README.md` updated.

## M1 verification (measured on this host)

```sh
cargo test
cargo run -q -p snake-cli -- check examples/fib.snake     # silent, exit 0
cargo run -q -p snake-cli -- run examples/fib.snake       # 0 1 1 2 3 5 8 13 21 34
cargo run -q -p snake-cli -- trace examples/fib.snake     # events+locals on stderr
cargo run -q -p snake-cli -- emit examples/hello.snake --emit=ll
```

Oracle tests compare interpreter and native stdout, stderr, and exit code
exactly, including trap description and `path:line:col`. Native `snake run`
remains authoritative.

## Next task: M2 — Data and ownership

Read `docs/design.md`, `docs/plan.md`, and `docs/decisions.md` first, then
implement M2 in the order of `docs/plan.md` §M2:

1. `struct`, `enum`, `match`; `Option[T]` and `Result[T, E]` as prelude types.
2. `Str` and `List[T]` as owned heap values with runtime allocation/free.
   Replace M1's intentional string-concat leak with deterministic drops at
   scope exit (including early returns, `break`/`continue`).
3. Move-by-default for owners, copy for scalars, explicit `.clone()`.
4. `ref T` / `mut ref T` on function parameters with borrow checker v0:
   aliasing, use-after-move, mutable-while-borrowed; no escaping references,
   no lifetime syntax.
5. Bounds checks and source-located abort messages for `List` indexing.
6. Extend the HIR interpreter and native codegen together; add oracle tests
   for moved/borrowed failures and heap programs; add UI tests for move/borrow
   diagnostics with suggested fixes.
7. Keep M1 conventions: all tests at the stage they change; no unimplemented
   flags in `--help`; update docs in the same change.

## Open items for M2+ (deferred)

- Struct method syntax and closures (M2).
- Whether proof-lite uses an in-tree linear solver or an optional external SMT
  process (M3; prefer in-tree for the bounded fragment).
- M1 notes to carry forward: integer literals must fit `i64` (form
  `INT64_MIN` via arithmetic); `/` and `%` truncate toward zero; comparisons
  are not chained; loops are not treated as definitely returning; trace is
  `snake trace`, not a `--trace` flag; string concat allocations leak until
  the M2 drop implementation.

## Host and environment

- OS: Ubuntu 20.04.6 (glibc 2.31), kernel 5.15, x86-64, AVX2 only,
  i9-9900K, 31 GiB RAM.
- Rust: 1.96.0 (`/home/mmacedoeu/.cargo/bin/{rustc,cargo}`).
- Clang: `/usr/bin/clang-19` (19.1.7); LLVM 19 tools in
  `/usr/lib/llvm-19/bin`. Default `/usr/bin/clang` is 10.0 — do not use it.
- `wasm-ld` is only at `/usr/lib/llvm-19/bin/wasm-ld`, not in `/usr/bin`.
- No Bazel; no passwordless sudo. Tools in the host user's `~/.cargo/bin`.
- A prior session script
  `/mnt/kingston/projects/tools/blood/scratch/install-clang.sh` installed
  Clang 19 on this host; it is not needed for this repo.

## Reference repositories (read-only)

All three are sibling/existing projects on this machine. Do not edit them while
working in this repo. Details and lessons are summarized in
`docs/research-notes.md`.

- **Blood:** `/mnt/kingston/projects/tools/blood` — source for pipeline,
  textual LLVM IR emitter, trace interpreter, deterministic tests, and dev-loop
  ergonomics. Its own exploration notes are local-only under its git-ignored
  `scratch/` (`project-exploration.md`, `rust-comparison-survey.md`).
- **Rattle:** `/home/mmacedoeu/_w/ai/tools/rattle` — source for contracts/
  verification as a first-class stage and honest proof boundaries. Its
  `AGENTS.md` requires reading `skills/rattle/SKILL.md` before writing Rattle
  or its specs; we are not building in Rattle, so this is only relevant if
  inspecting examples. Building it is not needed.
- **Ahsare:** `/mnt/kingston/projects/tools/ahsare` — source for Python-ish
  surface, contracts, and agent-readable diagnostics, plus negative lessons
  about multiple backends. It is not needed as a dependency.

## Immediate pitfalls to avoid

- Do not add execution paths or semantics beyond the HIR interpreter and the
  LLVM native path.
- Do not let the interpreter diverge from native checks; oracle tests must
  compare failure kinds and locations too.
- Do not use `/usr/bin/clang` (10) by accident; resolve explicitly.
- Do not promise or assert unmeasured performance/size results.
- Do not claim M1 strings are leak-free: `snake_str_concat` uses `malloc` and
  freeing is M2 work.
- Do not remove the `rust_eh_personality` shim from the runtime without
  re-testing the Clang link; the toolchain `core` is built for unwinding.
- `snake` embeds the runtime archive at compile time; if you edit
  `crates/runtime/src/lib.rs`, `crates/compiler/build.rs` reruns via
  `rerun-if-changed` (Cargo watches the runtime source). Rebuild after runtime
  edits.
- IR snapshots are exact and path-sensitive (trap strings embed the source
  path as passed on the CLI). Update them deliberately when codegen changes.
