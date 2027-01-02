# Plan

> **Canonical role:** milestone history, exit criteria, and forward roadmap (no per-decision rationale, test inventories, or measured totals).

Milestones are ordered by risk and by how quickly they produce an end-to-end
verdict. Each milestone has an exit criterion; do not start the next one until
the current exit criterion passes.

## M0 — Walking skeleton (complete, 2026-12-24)

Goal: one real program travels through every layer and runs.

Checklist:

1. Create the Cargo workspace with:
   - `rust-toolchain.toml` pinning 1.96.0;
   - `crates/cli` (binary `octo`);
   - `crates/compiler` (library);
   - `crates/runtime` (`#![no_std]` staticlib, `panic = "abort"`, C ABI);
   - `.gitignore` for `target/` and `scratch/`.
2. Lexer:
   - identifiers, integer and string literals, `#` comments, newlines;
   - `INDENT`/`DEDENT` for indentation-based blocks;
   - reject mixed tabs/spaces with a span diagnostic.
3. Parser and AST for:
   - `def main():` and parameterless function definitions;
   - calls (`print("hello")`), string literals, and a minimal statement list.
4. Driver:
   - parse → a small check that `main` exists and `print` is known;
   - emit LLVM IR text (declare and call a runtime print function; define
     `main` returning `i32`);
   - resolve Clang via `OCTO_CLANG` then `clang-19`, failing clearly if
     neither exists;
   - compile and link the `.ll` file with the runtime staticlib;
   - support `--emit=ll` (print IR and stop) and `check` (no codegen).
5. Runtime:
   - expose a C-ABI string print function that writes bytes to stdout;
   - expose an abort/exit path (source-located runtime errors can use the same
     path);
   - verify the staticlib links on this host with Clang 19.
6. CLI (minimal):
   - `octo run <file>`
   - `octo build <file> -o <path>`
   - `octo check <file>`
   - `octo emit <file> --emit=ll`
   - Syntax errors print `E0001`-style code, line/column, and message.
7. Tests:
   - `tests/run/hello` compiles and prints exactly `hello` with exit 0;
   - `tests/ui` has one syntax-error case with expected stderr;
   - at least one IR snapshot test (`tests/ui/.../expected.ll` or a normalized
     snapshot);
   - `cargo test` runs all of the above.
8. An `examples/hello.octo` used by the README/quick-start.

Exit criterion (run from repo root):

```sh
cargo test
cargo run -p octo-cli -- check examples/hello.octo
cargo run -p octo-cli -- run examples/hello.octo        # prints hello
cargo run -p octo-cli -- emit examples/hello.octo --emit=ll
```

All succeed, and `cargo run -p octo-cli -- run ...` produces the expected
output via the compiled native binary, not an interpreter.

## M1 — Core typed language (complete, 2026-12-24)

- Local variables with type inference; immutable literals and mutable
  reassignment.
- `Int` (i64, trapping overflow), `Bool`, `Str`; operators and comparisons;
  string concatenation or interpolation (pick one, document it).
- Typed functions with recursion; `return`; `if`/`elif`/`else`; `while`;
  `for` over integer ranges or lists.
- Overflow traps and their source locations.
- Typed-HIR interpreter with `--trace` (events + locals); it performs the
  same runtime checks as native code.
- Differential tests (`tests/oracle`) compare interpreter and native output
  and failure kind. Examples: `fib`, `fizzbuzz`, integer edge cases.
- Exit: all core constructs compile natively, interpreter agrees on the oracle
  suite, and diagnostics for type errors are span-based.

Implementation notes: chose `for i in start..end` (half-open) and `Str` `+`
concatenation; trace mode is `octo trace <file>` with events + locals on
stderr; decisions and semantics are recorded in `docs/decisions.md` D007–D010.
M1 string concatenation allocates but does not free yet (M2 adds drops).

## M2 — Data and ownership (complete, 2026-12-24)

- `struct`, `enum`, `match`; `Option[T]` and `Result[T, E]`.
- `Str` and `List[T]` as owned heap values with runtime allocation/free.
- Move-by-default for owners, copy for scalars, explicit `.clone()`.
- `ref T` / `mut ref T` on function parameters with a borrow checker v0:
  aliasing, use-after-move, mutable-while-borrowed; no escaping references,
  no lifetime syntax.
- Deterministic drop of owned values at scope exit, including early returns.
- Bounds checks and source-located abort messages.
- Exit: a moved-value error and a borrow conflict each produce precise
  diagnostics with a suggested fix; heap-backed programs run without leaks in
  the test suite (valgrind/ASan where available or runtime counters).

Implementation notes: structs/enums/match, prelude `Option`/`Result`, local
type annotations, list literals/indexing/`len`, `ref`/`mut ref` parameters,
and `.clone()` are implemented (D011). Ownership, flow-sensitive borrow checks,
and deterministic drops on scope exit/early return/break/continue are lowered
through structured MIR consumed by both LLVM and the interpreter (D012–D013).
The runtime allocates/frees string and list buffers and `@octo_runtime_finish`
aborts on live allocations at normal `main` exit. Exit criteria are covered by
`tests/ui/ownership_move`, `tests/ui/ownership_borrow`,
`tests/ui/ownership_move_field`, `tests/ui/match_non_exhaustive`,
`tests/oracle/m2_data`, `tests/oracle/m2_drops`, and
`tests/oracle/m2_bounds`; heap cases exit 0 under the runtime leak counter.
Struct methods and closures were deferred beyond M2; the later struct/enum method, associated-function, language/operator, proof-lite, Rust-interop, ABI, and acceleration slices are summarized in the milestone history below. Closures, traits, and generic ABI signatures remain deferred.

## M3 — Contracts and proof-lite (complete, 2026-12-24)

- `requires` / `ensures` parsed, lowered into runtime checks, and reported
  with file:line and clause text.
- `test` blocks or a test declaration form; deterministic test runner blocks.
- Static proof-lite for the bounded linear `Int`/`Bool` fragment:
  - path-sensitive verification condition generation for acyclic code;
  - loop invariants required for loops;
  - verdicts are visibly `proved`, `unknown`, or `failed`;
  - no overclaiming; unknown contracts still run at runtime.
- Modules/imports and a minimal prelude in the new language.
- Exit: a function with a true linear postcondition is `proved`, a false one
  `failed`, and an out-of-fragment/loop-without-invariant one `unknown`; each
  has a golden test.

Implementation notes: D014 records source-aware spans, contract/invariant/
assert/test syntax, flat-namespace relative imports, the embedded octo
prelude loaded by `import prelude`, and hidden synthetic test functions. D015
records lowering contracts/invariants/asserts to MIR `Check` statements shared
by LLVM and the interpreter, the in-tree deterministic linear proof-lite
fragment/solver with `proved`/`failed`/`unknown` verdicts, `octo prove` and
`octo test`, and deferral of a separate CFG MIR. Exit criteria are covered by
`tests/prove/linear_true`, `tests/prove/linear_false`,
`tests/prove/loop_unknown`, `tests/prove/loop_invariant_proved`, and
`tests/prove/out_of_fragment_unknown`; runtime parity is covered by the
`tests/oracle/m3_*` cases and the `tests/trace/m3_contracts` golden.

## Milestone history — post-M3 slices (complete)

All post-M3 milestones below are implemented and complete. The exit criterion
for each completed slice was stage-appropriate parser/resolver diagnostics,
exact IR snapshots where applicable, run/oracle/trace/prove coverage, the full
`cargo test --workspace` suite, `octo-dev audit`, and `./scripts/ci.sh` green
on the Clang matrix, recorded with measurements in that decision's verification
section in `docs/decisions.md`. Canonical surfaces, rationale, diagnostics,
tests, and historical counts live there; they are intentionally not duplicated
here.

| Milestone | Slice | Decision(s) |
| --- | --- | --- |
| M3.5 | Rust interop octo -> Rust (stable C ABI) | D016–D020, D025 |
| M3.6 | Reverse Rust -> octo exports and host runtime | D021–D024 |
| M3.7 | Native Rust ABI and generated Rust crates | D026–D028 |
| M3.8 | C-ABI scalar lists | D036 |
| M3.9 | Struct methods | D037 |
| M3.10 | Field/list-element place assignment | D038 |
| M3.11 | Compound assignment to places | D039 |
| M3.12 | Enum methods | D040 |
| M3.13 | Associated functions | D041 |
| M3.14 | Swap statements | D042 |
| M3.15 | Multi-target parallel assignment | D043 |
| M3.16 | Operator overloading via `op_*` | D044 |
| M3.17 | Reverse operator dispatch and automatic `!=` | D045 |
| M3.18 | In-place compound operator methods | D046 |
| M3.19 | Compound assignment binary-method fallback | D047 |
| M3.20 | Proof-lite whole-local compound/swap | D048 |
| M3.21 | Proof-lite whole-local parallel assignment | D049 |
| M3.22 | Boolean operator overloading | D050 |
| M3.23 | Proof-lite range-`for` invariants | D051 |
| M3.24 | Proof-lite `for ... in list` invariants/lengths | D052 |
| M3.25 | Reverse boolean operator methods | D053 |
| M3.26 | Proof-lite `match` modeling | D054 |
| M3.27 | Proof-lite struct/field-place modeling | D055 |
| M3.28 | Proof-lite field targets for swap/parallel | D056 |
| M3.29 | Proof-lite list-element reads | D057 |
| M3.30 | Proof-lite list-element places | D058 |
| M3.31 | Proof-lite `.clone()` evaluation | D059 |
| M3.32 | Proof-lite string lengths/concatenation | D060 |
| M3.33 | Proof-lite parameter-list reads | D061 |
| M3.34 | Proof-lite string literal equality | D062 |
| M3.35 | Proof-lite parameter-list writes | D063 |
| M3.36 | Proof-lite enum/`Option`/`Result` parameter elements | D064 |
| M3.37 | Proof-lite struct parameter elements | D065 |
| M3.38 | Proof-lite constant `±1` division/modulo | D066 |
| M3.39 | Proof-lite non-negative length axioms | D067 |
| M3.40 | Proof-lite tagged length variables | D068 |
| M3.41 | Proof-lite nested struct fields | D069 |
| M3.42 | Proof-lite field-list elements | D070 |
| M3.43 | Proof-lite field-path encoding fix | D071 |
| M3.44–M3.45 | Proof-lite nested-list elements and depth paths | D072–D073 |
| M3.46 | Front-end no-panic corpus test | D074 |
| M3.47 | Proof-lite unified mixed struct/list paths | D075 |
| M3.48 | Proof-lite constant-index bounds assumptions | D076 |
| M3.49 | Proof-lite constant-divisor `/`/`%` modeling | D077 |
| M3.50 | Proof-lite integer inequality tightening | D078 |
| M3.51 | Reverse compound assignment fallback | D079 |
| M3.52–M3.55 | Proof-lite string origins and opaque predicates | D080–D083 |
| M3.56 | Short-circuit reverse boolean calls | D084 |
| M3.57–M3.58 | Proof-lite string-origin conflicts/congruence | D085–D086 |
| M3.59 | Ref-Bool reverse boolean short-circuit | D087 |
| M3.60–M3.65 | Proof-lite string-origin cancellation/transitivity | D088–D093 |
| M3.66 | Proof-lite boolean unit propagation | D094 |
| M3.67 | C-ABI `List[Str]` ownership transfer | D095 |
| M3.68 | Proof-lite DNF linear-feasibility pruning | D096 |
| M3.69 | Recursive C-ABI nested list ownership | D097 |
| M3.70–M3.71 | Proof-lite origin boundary conflicts and bounded DPLL | D098–D099 |
| M3.72–M3.76 | C-ABI scalar/affine `Option` and `Result` mappings | D100–D104 |
| M4.1 | Freestanding wasm32 exporter | D029 |
| M4.2 | Warm native executable cache and timing baseline | D030 |
| M4.3 | Filtered test selection and listing | D031 |
| M4.4 | Explicit check stripping | D032 |
| M4.5 | Minimal package manifest | D033 |
| M4.6 | Canonical formatter | D034 |
| M4.7 | Clang/LLVM CI matrix | D035 |
| M4.8 | Repository development tool `octo-dev` | D105 |
| Post-M4 direction | Generics/meta status and direction review | D106–D107 |
| Post-M4 | Typed textual LLVM IR substrate and Clang gate | D108 |
| Post-M4 | Named modules, visibility, stable symbols | D109 |
| Post-M4 | Separate compilation and module object cache | D110 |
| Post-M4 | Generic functions and monomorphization | D111 |
| Post-M4 | Acceleration substrate and typed SIMD IR | D112 |
| Post-M4 | Meta Level 1 constants, prelude-as-source, outline | D113 |
| Post-M4 | Fixed-width SIMD vectors | D114, D116–D120 |
| Post-M4 | Structured `parallel_map` and context argument | D115, D121 |
| Post-M4 | Generic members and explicit call-site type arguments | D122, D123 |
| Post-M4 | Permanent canonical document roles and audit gate | D124 |
| Post-M4 | Research-backed forward-engineering design document and role | D125 |
| Post-M4 | Generic user structs/enums and concrete monomorphization | D126 |
| Post-M4 | Generic operator methods | D127 |
| Post-M4 | Custom indexing methods | D128 |
| Post-M4 | Canonical module interface and fingerprint foundation | D129 |
| Post-M4 | Derived typed CFG analysis view over MIR | D130 |
| Post-M4 | Qualified module access with import aliases | D131 |
| Post-M4 | Explicit `pub import` re-exports and visibility closure | D132 |
| Post-M4 | Struct field visibility (`pub` fields) | D133 |
| Post-M4 | Library/wasm/Rust-crate artifact caching | D134 |
| Post-M4 | Interface fingerprints in module cache keys | D135 |
| Post-M4 | Reverse in-place compound operator methods | D136 |
| Post-M4 | Field/list-element overloaded compound targets | D137 |
| Post-M4 | Forward short-circuit boolean operator calls | D138 |
| Post-M4 | Proof-lite provenance and deterministic unknown/budget causes | D139 |
| Post-M4 | Proof-lite divisor precision and constant path refinement | D140 |
| Post-M4 | Proof-lite bounded symbolic list-index reads | D141 |
| Post-M4 | Proof-lite exact symbolic list-element writes | D142 |
| Post-M4 | Proof-lite proved value-call summaries | D143 |
| Post-M4 | Proof-lite immutable-ref and statement-call summaries | D144 |
| Post-M4 | Proof-lite repeated-match enum payload preservation | D145 |
| Post-M4 | Proof-lite call-site precondition assumptions and summary coverage | D146 |
| Post-M4 | Proof-lite clause-free call summary coverage | D147 |
| Post-M4 | Proof-lite mut-ref call summaries and scalar effects | D148 |
| Post-M4 | Proof-lite mut-ref expression-call writeback | D149 |
| Post-M4 | Proof-lite mut-ref aggregate effect transfer | D150 |
| Post-M4 | Proof-lite mut-ref static container templates | D151 |
| Post-M4 | Proof-lite mutable-environment evaluation for nested calls | D152 |
| Post-M4 | Proof-lite mut-ref parameter-backed list element effects | D153 |
| Post-M4 | Proof-lite mut-ref symbolic-index list element effects | D154 |
| Post-M4 | Proof-lite mut-ref parameter-backed string effects | D155 |
| Post-M4 | Proof-lite parameter-backed string container effects | D156 |
| Post-M4 | Proof-lite mut-ref list value replacements | D157 |
| Post-M4 | Proof-lite mut-ref nested element effects | D158 |
| Post-M4 | Proof-lite mut-ref nested string effects | D159 |
| Post-M4 | Proof-lite struct-parameter field path symbols | D160 |
| Post-M4 | Proof-lite derived struct-field path substitution | D161 |
| Post-M4 | Proof-lite literal-backed caller paths | D162 |
| Post-M4 | Proof-lite value-parameter struct fields | D163 |
| Post-M4 | Proof-lite literal value-list arguments | D164 |
| Post-M4 | Proof-lite constant-instantiated symbolic-index writes | D165 |
| Post-M4 | Proof-lite enum parameter and field value transfer | D166 |
| Post-M4 | Proof-lite pure return-expression templates | D167 |
| Post-M4 | Proof-lite conservative havoc fallback for unknown mut-ref effects | D168 |
| Post-M4 | Proof-lite path-backed havoc lists and tainted element reads | D169 |
| Post-M4 | Proof-lite reverse operator call summaries | D170 |
| Post-M4 | Proof-lite short-circuit operator call summaries | D171 |
| Post-M4 | Proof-lite loop call-mutation havoc | D172 |
| Post-M4 | Proof-lite distinct symbolic list write keys | D173 |
| Post-M4 | Proof-lite compound-assignment RHS mutation order | D174 |
| Post-M4 | Proof-lite built-in boolean short-circuit side-effect gating | D175 |
| Post-M4 | Proof-lite deferred operand local reads | D176 |
| Post-M4 | Proof-lite failed literal-field mutation gating | D177 |
| Post-M4 | Proof-lite contract-clause mutation tracking | D178 |
| Post-M4 | Proof-lite list-literal item side effects | D179 |
| Post-M4 | Proof-lite discarded expression-statement side effects | D180 |
| Post-M4 | Proof-lite nested index-read side effects | D181 |
| Post-M4 | Proof-lite nested fresh-list constant-index writes | D182 |
| Post-M4 | Proof-lite deeper fresh-list constant-index writes | D183 |
| Post-M4 | Proof-lite multi-key symbolic-list summary transfer | D184 |
| Post-M4 | Proof-lite linear equality path refinement | D185 |
| Post-M4 | Proof-lite scaled-coefficient linear equality refinement | D186 |
| Post-M4 | Proof-lite deterministic fresh nested-list element reads | D187 |
| Post-M4 | Proof-lite nested fresh-shape list summary transfer | D188 |
| Post-M4 | Proof-lite nested fresh-shape leaf summary transfer | D189 |
| Post-M4 | Proof-lite shared synthetic template identity | D190 |
| Post-M4 | Proof-lite compatible aliasable symbolic writes | D191 |
| Post-M4 | Proof-lite nested summary sibling preservation | D192 |
| Post-M4 | Proof-lite summary pairing metadata propagation | D193 |
| Post-M4 | Proof-lite compatible constant and symbolic list writes | D194 |
| Post-M4 | Proof-lite path-disjoint list write keys | D195 |
| Post-M4 | Proof-lite path-disjoint summary write transfer | D196 |
| Post-M4 | Proof-lite caller-context summary writes | D197 |
| Post-M4 | Proof-lite expression-call context propagation | D198 |
| Post-M4 | Proof-lite variable-divisor sign bounds | D199 |
| Post-M4 | Proof-lite nonlinear multiplication sign bounds | D200 |
| Post-M4 | Proof-lite small-dividend division and remainder identities | D201 |
| Post-M4 | Proof-lite nonzero-divisor remainder bounds | D202 |
| Post-M4 | Proof-lite zero-dividend division and remainder identities | D203 |
| Post-M4 | Structural tuples and numeric field access | D204 |
| Post-M4 | Rebrand language and tooling as Octo 🐙 | D205 |
| Post-M4 | Parenthesized tuple destructuring statements | D206 |
| Post-M4 | Tuple match patterns and pattern-matrix exhaustiveness | D207 |
| Post-M4 | Proof-lite structural tuple modeling | D208 |
| Post-M4 | CFG predecessor, dominance, frontier, and back-edge analyses | D209 |
| Post-M4 | CFG block liveness analysis | D210 |
| Post-M4 | Structural tuple equality and inequality | D211 |
| Post-M4 | Lexicographic tuple ordering | D212 |
| Post-M4 | Tuple patterns in enum variant fields | D213 |
| Post-M4 | CFG move/drop-state analysis | D214 |
| Post-M4 | Public contract signatures in module interfaces | D215 |
| Post-M4 | Canonical module interface text serialization | D216 |
| Post-M4 | Guarded tuple match arms | D217 |
| Post-M4 | Persisted module interface cache artifacts | D218 |
| Post-M4 | Multi-module native static-library separate compilation | D219 |
| Post-M4 | Multi-module freestanding wasm library separate compilation | D220 |
| Post-M4 | Multi-module generated Rust crate module archive path | D221 |
| Post-M4 | Proof-lite canonical nonlinear monomial identities | D222 |
| Post-M4 | Proof-lite variable-divisor quotient and remainder relation | D223 |
| Post-M4 | Proof-lite variable-divisor relation for unknown-sign dividends | D224 |
| Post-M4 | Proof-lite conditional remainder bounds for unknown-sign dividends | D225 |
| Post-M4 | Proof-lite literal-backed symbolic list reads | D226 |
| Post-M4 | Proof-lite literal-backed structural symbolic list reads | D227 |
| Post-M4 | Proof-lite literal-backed enum symbolic list reads | D228 |
| Post-M4 | Proof-lite literal-backed string symbolic list reads | D229 |
| Post-M4 | Proof-lite literal-backed nested list symbolic reads | D230 |
| Post-M4 | Proof-lite literal-backed symbolic list index writes | D231 |
| Post-M4 | Proof-lite literal-backed nested symbolic list index writes | D232 |
| Post-M4 | Proof-lite branching pure return-expression summaries | D233 |
| Post-M4 | Proof-lite branching `mut ref` effect summaries | D234 |
| Post-M4 | Proof-lite branch-summary path conditions over struct fields | D235 |
| Post-M4 | Proof-lite branch-summary enum discriminant conditions | D236 |
| Post-M4 | Proof-lite branch-summary string equality conditions | D237 |
| Post-M4 | Proof-lite branch-summary string field conditions | D238 |
| Post-M4 | Proof-lite branch-summary enum payload conditions | D239 |
| Post-M4 | Proof-lite nested enum payload branch conditions | D240 |
| Post-M4 | Proof-lite nested enum literal-list symbolic reads | D241 |
| Post-M4 | Proof-lite ragged nested literal-list symbolic reads | D242 |
| Post-M4 | Proof-lite payload-free opaque enum conditional discriminants | D243 |
| Post-M4 | Proof-lite unknown-sign nonzero divisor quotient bounds | D244 |
| Post-M4 | Proof-lite DNF cube subsumption for repeated nested writes | D245 |
| Post-M4 | Proof-lite unknown-sign divisor identity and remainder bounds | D246 |
| Post-M4 | Proof-lite deferred nested place-chain index-step refresh | D247 |
| Post-M4 | Proof-lite shape-changing nested literal-list symbolic writes | D248 |
| Post-M4 | Proof-lite partial tuple destructuring with unmodeled fields | D249 |
| Post-M4 | Proof-lite place-target operator compound summaries | D250 |
| Post-M4 | Proof-lite partial parallel assignment | D251 |
| Post-M4 | Proof-lite vector length constants | D252 |
| Post-M4 | Proof-lite vector literals and lane reads | D253 |
| Post-M4 | Proof-lite literal vector operations | D254 |
| Post-M4 | Proof-lite lane-wise vector operators | D255 |
| Post-M4 | Proof-lite symbolic vector lane reads | D256 |
| Post-M4 | Proof-lite constant vector lane writes | D257 |
| Post-M4 | Proof-lite branching aggregate return summaries | D258 |

## Future goals — direction and roadmap (D106–D263)

Current state and D106 guardrails are recorded in `docs/decisions.md` D106;
the post-M4 direction review is D107; external surveys and LLVM backend
review are in `docs/research-notes.md` and `docs/meta-survey-*.md`;
research-backed staging, extension points, rejected alternatives, and
acceptance criteria for the deferred epics are in
[docs/forward-design.md](forward-design.md) (design-only; this file remains
the scheduling authority). This is a forward-looking roadmap: nothing below
is authorized for implementation until its own decision/slice records syntax,
semantics, tests, and measurements.

### Post-M4 priority order (D107)

1. **Typed textual LLVM IR substrate (completed as D108; no language
   change).**
   - Add an internal typed LLVM IR model/builder inside `octo-compiler`
     covering module, type, function, block, instruction, value, linkage,
     attributes, and constant forms, with a printer producing the existing
     textual IR. Keep MIR-to-backend lowering separate from text printing.
   - Add a Clang/LLVM version-and-feature gate validated across the existing
     Clang 19/20/23 matrix; encode target-specific features (native/wasm32)
     explicitly instead of scattering them through string emission.
   - Consolidate type/ABI classification and naming in one path per D106;
     remove duplicated C-ABI predicates as that path is touched.
   - Keep the single textual backend and external Clang driver. Do not add
     LLVM C API bindings, a JIT, or another backend.
   - Acceptance: existing IR snapshots stay semantically equivalent (only
     intentional formatting changes allowed with refreshed goldens); new
     unit tests cover the IR model/printer and version gate; full CI passes
     on clang-19/20/23; record compile-loop timing before/after; no public
     CLI change.
   - Implemented in D108: `llvm_ir/ir.rs` model/printer, typed lowering,
     centralized `abi.rs` classification, and Clang version/feature gate;
     default IR goldens unchanged except canonical empty-struct spelling.
2. **Named modules and separate compilation (implemented across D109/D110).**
   - Replace the one-translation-unit/flat-namespace import model with named
     modules/files, explicit visibility/import rules, stable symbol identity
     and mangling, and per-module linking/library behavior.
   - Add module object caching keyed by module dependencies, emitted IR,
     Clang/runtime identity, target, and flags; keep the existing executable
     cache behavior.
   - Settle namespace/import syntax, visibility rules, cross-module C/native
     ABI, symbol collisions, diagnostics, and compatibility with embedded
     prelude/imports. Do not start implementation without a recorded
     decision covering these and stage tests.
   - Implemented in D109/D110: `module <name>` / file-stem identity, `pub`
     visibility and non-transitive imports, per-module scopes, stable mangled
     symbols, per-module object emission for multi-module native executables,
     and `obj-<digest>`/`exe-<digest>` caching; single-module `emit`,
     libraries, wasm32, and generated crates keep the whole-program path.
     D129 adds canonical in-memory module interfaces and deterministic
     fingerprints captured before monomorphization as the semantic interface
     foundation; D131 adds `import ... as alias` qualifiers and qualified
     public-member access while keeping unqualified public imports and
     program-global type names; D132 adds explicit `pub import` public
     re-exports with transitive visibility closure and interface re-export
     records; D133 adds `pub` struct field visibility with module-private
     unmarked fields and interface v3 field markers; D134 content-address
     caches native static-library archives, freestanding wasm library modules,
     and generated Rust crate archives by IR, toolchain identity, profile
     flags, and linked runtime identity while keeping `--link` native builds
     uncached; D135 carries interfaces into MIR and derives module semantic
     cache identities (own interface fingerprint plus direct-import
     fingerprints) used by module object and executable cache keys; D215
     carries public `requires`/`ensures` contract clause texts in interfaces
     with the v4 format/fingerprint prefix; D216 adds canonical text parsing
     with format/fingerprint/canonicality validation (still in-memory/cache-only
     without persistence or linker consumption); D217 adds guarded tuple match
     arms with binding scopes, non-consuming cloned-scrutinee fallthrough,
     Bool-guard diagnostics, and guarded-arm coverage exclusion; D218 persists
     and validates canonical interface text alongside cached native module
     objects; D219 moves multi-module native static libraries onto scoped
     `-fPIC` per-module objects, cached archives, and preserved internal
     linkage for non-cross-module functions; D220 adds the parallel scoped
     per-module `wobj-`/`iface-` cache and `wasm-` module cache path for
     multi-module freestanding wasm32 libraries; D221 routes multi-module
     `--rust-crate` archive builds through the native scoped module library
     path; D222 canonicalizes proof-lite nonlinear products into sorted
     primitive linear factors with scalar scales, sharing one monomial symbol
     across commutative/associative/scaled/negated forms while tainting
     unknown-sign products; D223 links variable-divisor quotient and
     remainder symbols with the exact truncating identity `q * d + r == x`
     when divisor and dividend signs are proven; D224 extends that relation
     and conditional quotient bounds to unknown-sign dividends when the
     divisor sign is proven, with the product kept conservatively tainted;
     D225 adds conditional remainder sign/magnitude bounds for unknown-sign
     dividends when the divisor sign is proven; D244 adds quotient magnitude
     bounds for context-proven nonzero divisors with unknown sign; D246 shares
     quotient/remainder symbols with the exact truncating identity and
     conditional dividend/divisor-sign remainder bounds while keeping the
     unknown-sign product tainted; D247 refreshes deferred plain-local nested
     place-chain index steps from the post-evaluation environment after later
     index expression side effects; D248 models shape-changing nested
     literal-list symbolic writes through ragged union slots; D249 binds
     modeled tuple-destructuring targets while leaving unmodeled bindings
     absent; D250 models place-target operator compound calls through
     forward/reverse method summaries with place writeback and extends
     literal symbolic place reads to exact selection; D251 leaves
     side-effect-free out-of-fragment parallel-assignment RHS targets
     unmodeled while keeping modeled sibling targets; D252 models vector
     length as the constant lane count; D253 models vector literals and
     constant lane reads; D254 models literal vector reverse/with_lane/
     reductions/lane-wise min-max/masks/select; D255 models lane-wise vector
     operators and comparisons; D256 models symbolic lane reads on literal
     vectors; D257 models constant vector lane place writes; D258 models
     branching aggregate return summaries; D226 models symbolic-index
     reads on small scalar literal-backed lists through conditional element
     equalities and non-trapping bounds; D227 extends exact symbolic selection
     recursively to tuple/struct literal elements; D228 extends it to
     known-variant enum/Option/Result elements with conditional discriminant
     and payload facts; D229 extends it to known-content/origin string
     elements with shared literal content for homogeneous lists and conditional
     length/equality implications otherwise, leaving opaque cross-literal
     content unknown; D230 extends exact selection recursively to compatible
     literal-backed nested lists with fixed-slot conditional element
     equations, leaving ragged shapes and nested enum elements unknown; D242
     extends literal-backed nested-list symbolic reads to ragged nested list
     lengths through widest-alternative union results with conditional length
     and slot equations;
     D231 models direct symbolic-index writes into literal-backed lists through
     conditional old/new slot equations; D232 extends those symbolic-index
     writes to nested literal-list paths through slot-clone updates and
     conditional selection, leaving DNF-budget repeated nested writes unknown;
     D248 extends those writes to shape-changing nested replacements through
     ragged union slots; D233 adds branching pure return-expression
     case summaries with parameter-only path conditions and conditional
     `path_i => result == value_i` facts, keeping opaque conditions and
     internal/tainted return values as tainted fallbacks; D234 adds branching
     `mut ref` effect cases with parameter-only path conditions and conditional
     final-value facts, keeping opaque conditions, tainted/internal templates,
     and unsupported final shapes on the D168 tainted havoc fallback; D235
     resolves branch-summary path conditions through parameter/struct-field/
     literal parameter-path substitutions alongside their templates; D236
     maps enum/Option/Result discriminant conditions to caller discriminants or
     known variant constants and records the exhaustive case-condition
     disjunction at call sites; D237 carries opaque string-content equality
     predicates in branch conditions and rebuilds them against caller string
     origins; D238 maps those condition predicate origins through struct-field
     and list-element path substitutions; D239 maps direct enum-parameter
     payload symbols in branch conditions/templates to caller payloads and
     preserves unrefined equality branch guards in exported summary conditions;
     D240 maps payloads through mapped enum paths for struct/tuple fields and
     literal list elements; D241 selects nested enum elements in literal-backed
     nested-list symbolic reads via conditional discriminant/payload transfer;
     D242 supports ragged nested literal-list symbolic reads through
     widest-alternative union results and conditional length/slot equations;
     D243 relates payload-free opaque enum discriminants under selection and
     summary-case conditions while leaving un-cached payload access unknown;
     D245 normalizes DNF cubes and prunes subsumed stronger cubes so repeated
     conditional nested symbolic-index writes stay within the deterministic
     cube cap;
     D246 shares quotient/remainder symbols with the exact truncating identity
     and conditional dividend/divisor-sign remainder bounds for context-proven
     nonzero unknown-sign divisors while keeping the unknown-sign product
     tainted;
     D247 refreshes deferred plain-local nested place-chain index steps from
     the post-evaluation environment after later index expression side effects;
     D248 models shape-changing nested literal-list symbolic writes with
     ragged union slots; D249 binds modeled tuple-destructuring targets while
     leaving unmodeled bindings conservative; D250 models place-target
     operator compound calls and literal symbolic place reads; D251 keeps
     modeled sibling targets of parallel assignment when a side-effect-free
     RHS leaves the fragment; D252 models `Vector[T, N]` length as the
     constant lane count with side-effect evaluation; D253 models vector
     literals and constant in-bounds lane reads with side-effect-aware
     evaluation; D254 models literal vector operations; D255 models lane-wise
     vector unary/binary operators and comparisons; D256 models symbolic lane
     reads on literal vectors; D257 models constant vector lane place writes;
     D258 models branching aggregate return summaries;
     interface-driven cross-module linking and
     globs remain
     deferred.
3. **User-defined generics and monomorphization (D106; first slice
   implemented in D111; generic methods/associated functions in D122;
   explicit call-site type arguments in D123; generic user structs/enums in
   D126; generic operator methods in D127).**
   - Use the stable declaration/module identities and typed IR builder from
     steps 1–2 so monomorphization naming, cache keys, and cross-module
     linkage are not ad hoc.
   - Keep the D106 requirement list below; start with a decision and
     stage-appropriate tests before implementation.
   - Implemented in D111/D122/D123/D126/D127: top-level generic functions,
     generic instance methods/associated functions, explicit call-site type
     arguments, user-declared generic structs/enums with concrete
     monomorphized instances and stable symbols/depth/instance budgets, and
     generic operator methods over the forward/reverse/unary/in-place
     families. Traits/bounds and generic exports/ABI signatures remain
     deferred.
4. **Gated staged meta-programming (D107; Level 1 implemented in D113).**
   - Level 1 (implemented in D113): top-level pure compile-time constants
     (`const NAME: Type = expr`, scalar `Int`/`Bool`/`Str`, checked
     resolver-time evaluation, literal inlining into concrete HIR,
     `pub`/import visibility, cycle/overflow diagnostics `E0010`, HIR
     `ConstDef` metadata), plus prelude-as-source (`prelude.octo` via
     `include_str!`) and the repository-only `octo-dev outline <file>`
     command. No public `octo` CLI flag or macro rewriting was added.
   - Levels 2–4 (reflection/derive over declarations, typed quote/splice
     generating declarations, delimited syntax blocks) remain gated behind
     new decisions with a deterministic budgeted/capability-limited
     evaluator, typed syntax values with hygiene/provenance, inspectable
     expansions, content-addressed caching, and a measurement gate. No
     textual macro substitution, Rust proc-macro second dialect, or hidden
     codegen hook.
   - Keep `octo-dev` (D105) as repository automation; higher language-level
     meta features require a new explicit decision.
5. **Agent-facing context interface (deferred, measured).**
   - Outline/expansion inspection, machine-readable diagnostics, and
     context/delta interfaces from the surveys are candidates only after
     core compiler substrate work. Before adopting any token-compression,
     delta editing/CSG, rewrite algebra, or public context UI, measure total
     tokens (generation + context + correction), first-pass correctness, and
     repair cost on a documented corpus; record results in
     `docs/benchmarks.md` or a dated research note. No placeholders in
     `--help`.
6. **Acceleration track: vectorization/SIMD, execution parallelism, and GPU/Burn-style (D112 first slice; D114 SIMD vectors; D115 structured `parallel_map`; D116 vector indexing; D117 lane assignment places; D118 length/min/max; D119 vector print; D120 min/max and reverse; D121 parallel_map context).**
   - Keep the canonical pipeline and textual LLVM backend; acceleration is
     opt-in and never slows the default development loop (`-O0 -g` native,
     `-O0` wasm) or requires third-party workspace dependencies without a new
     decision.
   - **Stage 1 (implemented in D112):** central target/CPU/optimization
     profile (`crates/compiler/src/target.rs`), `--opt`/`--cpu` on
     `build`/`run` with per-target validation and cache-isolated flags, typed
     textual IR vector/lane primitives (`<N x T>`, lane ops, extract/insert),
     and measured dev-loop timings in `docs/benchmarks.md`.
   - **Stage 2 (implemented in D114; indexing in D116; lane assignment in D117; length/reductions in D118; printing in D119; min/max and reverse in D120):** first-class
     fixed-width `Vector[Int|Bool, N]` types/lane operations inspired by
     Blood's `simd<T, N>` notes, with `Copy` ownership, interpreter/oracle
     parity, proof-lite `unknown` behavior, exact IR snapshot coverage (reusing
     the D112 typed IR primitives and checked vector overflow intrinsics),
     opt-in target feature via the existing `--cpu` profile, and ABI rejection
     (`E0009`) until a future decision adds mappings. D116 adds read-only
     `v[i]` lane indexing lowered to the existing `VectorLane` path (bracket-
     span trap); D117 makes `v[i]` an assignment place (`v[i] = x`, compound,
     swap/parallel targets) through MIR `Place::Lane` and value
     load/modify/store lowering with the same bracket-span trap; D118 adds
     vector `len(v)`/`v.len()` and `reduce_min`/`reduce_max`; D119 adds
     `print(v)` with synchronized runtime formatting; D120 adds lane-wise Int
     `min`/`max` and `reverse()` lane-order swizzles. Floats, tensors, dynamic
     widths, slices/arbitrary swizzles, and automatic vectorization remain deferred.
   - **Stage 3 (first slice implemented in D115; wider surface gated):**
     structured `parallel_map(worker, count) -> List[Int]` with top-level
     `(Int) -> Int` workers, no shared mutable state or captures, disjoint
     result slots, deterministic interpreter/wasm execution, native bounded
     pthread workers, synchronized runtime printing/allocation, and a
     deterministic `parallel_map count out of range` trap. D121 adds the
     additive `parallel_map(worker, count, context)` form over top-level
     `(Int, Int) -> Int` workers with an immutable `Int` context evaluated
     left-to-right before the count-range trap. Shared-memory/
     atomics/synchronization language surfaces, spawn/join handles, channels/
     cancellation, wasm threads, and other execution-parallelism extensions
     remain behind later decisions; default programs stay single-threaded.
   - **Stage 4 (later gated track):** GPU/Burn-style acceleration through a
     recorded external runtime/FFI or explicit backend decision; no float/
     tensor/device syntax or third-party GPU dependency is implied by D112.
     Three distinct research tracks are recorded in `docs/research-notes.md`
     ("Three GPU directions") and stay gated behind their own decisions and
     measurements; none is a committed milestone:
     - **Direction A — GPU-targeting compiler:** Octo compiles programs to
       GPU code while running on CPU. Separate device pipeline alongside the
       owned-backend ladder; reuse the Rust-offload manifest-of-roots shape
       and planning-IR discipline (legality → plan → execute, masks/EVL,
       target heuristic tables). Start with a device-model note and a
       planning prototype over existing `Vector[T,N]`/`parallel_map`; any
       device syntax, runtime, or dependency needs a recorded decision, and
       float/tensor support stays a separate decision.
     - **Direction B — GPU-executing compiler:** Octo's own bulk analysis and
       optimization passes run as GPU kernels over flat SoA tables. Scratch
       spike only: flatten one existing analysis (CFG liveness/move-state,
       D210/D214) and prototype in Futhark/scratch against the corpus before
       any dependency; require measured end-to-end gain across cold,
       incremental, and batch builds plus deterministic ordering; no GPU
       dependency in the default workspace.
     - **Direction C — GPU-resident compiler toolchain:** most of the pipeline
       runs on GPU with host RPC/IPC for I/O and OS services (nCPU/Direct GPU
       Compilation pattern). Far-horizon design/scratch research only, gated
       on determinism/replay/trace, content-addressed caching (D110/D134/
       D135), residency-economics measurements, and explicit platform and
       invariant decisions; never runtime JIT and never the default path
       without a decision.
   - Measure before setting budgets or claiming speedups; preserve exact
     default IR snapshots, ownership rules, and honest proof/interpreter
     reporting at every stage.
7. **Owned native backend ladder and vectorization planning (research direction in `docs/research-notes.md`; design-only, gated).**
   - Long-horizon goal: Octo designs, grows, and owns its own native backend
     and eventually replaces LLVM for native targets, while keeping the
     textual LLVM backend as the default until a recorded decision flips it.
     Staging, backend contract, and exit criteria are in
     `docs/forward-design.md` §11 (S0–S7); the persistent research execution
     backlog is at the end of `docs/research-notes.md`. These are not
     committed milestones and authorize no syntax, semantics, ABI, CLI, or
     dependency changes without their own decisions; D259 records the S1
     backend contract/opt-in policy, D260 the V1–V3 planning policy, D261 the
     GPU direction gate status (Direction B closed as negative feasibility),
     D262 the standalone S2 scalar machine-IR prototype, D263/D264 the
     standalone V1 legality-analysis prototypes (vector/`parallel_map` and
     loop/barrier/dependence checks), D265 the standalone V2 plan-recipe
     prototype with measured cost-input baseline, D266 the S2 machine-IR
     string/vector coverage extension, D267 the deterministic `octo-dev
     legality`/`plans` inspection transport, D268 the S2 machine-IR
     aggregate/match/list/ABI-placeholder coverage extension, D269 the
     CFG-derived natural loop-region slice, D270 the proof-lite evidence
     provenance slice, D271 the loop-predicate/trip-count refinement slice
     completing the V1 prototype scope, and D272 the V2 richer cost-input and
     per-alternative measurement baseline, and D273 the design-only
     transactional apply/revert model, D274 the S2 prototype scope closure
     keeping S3/S4 as gated implementation slices, D275 the S4 export/ABI
     signature attribute model, D276 the hybrid-backend composition policy
     with three-way `octo-dev differential` tooling, and D277 the first
     standalone S3a owned x86-64 scalar assembly slice with clang-19
     assemble/link execution, stable rejection diagnostics, differential
     parity, and recorded measurements, and D278 the scalar control-flow,
     compound-assignment, check-trap, and string-literal extension reaching
     5/59 `tests/run` coverage, and D279 the deliberate deferral of the V3
     predication/EVL representation with explicit revisit triggers, and D280
     the standalone S5 transactional apply/validate/score/commit/revert
     prototype with selection still disabled, and D281 the machine-IR
     Option/Result type and C-ABI classification extension, and D282 the
     Option/Result literal and exhaustive-match verification extension, and
     D283 the opt-in `OCTO_BACKEND=owned` wiring into native `build`/`run`
     with a backend-tagged executable cache and explicit no-fallback
     rejection diagnostics, D284 the owned x86-64 `Str` value/ownership
     lowering extension with string operations and value-call tests, and D285
     the owned x86-64 Copy-struct and `ref`/`mut ref` parameter/field
     extension unlocking 8/59 fixture coverage, D286 scalar Copy `.clone()`
     on locals/fields unlocking 9/59 coverage, D287 affine single-`Str`
     field structs unlocking 12/59 coverage, D288 fixed-width vector and
     lane-place lowering unlocking 22/59 coverage, D289 unit-variant enums
     and `match` lowering unlocking 27/59 coverage, and D290 Copy payload
     enums with match bindings and affine `Str`-field compound unlocking
     30/59 coverage, D291 affine `Str`-field clone/assignment unlocking
     31/59 coverage, and D292 structural tuples with nested field places,
     recursive `Str`-element clone/drop, destructuring, and tuple matches
     unlocking 37/59 coverage, and D293 affine `Str`-payload enums with
     recursive enum clone/drop and `Str` match bindings unlocking 38/59
     coverage, D294 owned `List[Int]` locals/literals, `len`, `ForList`,
     `parallel_map`/context calls, and owned drops unlocking 43/59 coverage,
     D295 `List[Int]` indexed reads and index place assignment unlocking
     44/59 coverage, and D296 owned `List[Int]` value parameters and indexed
     scalar `.clone()` unlocking 45/59 coverage, and D297 variable-size
     struct frame-tail storage with `List[Int]` fields and field-rooted list
     index reads unlocking 46/59 coverage, and D298 built-in
     `Option`/`Result` enum lowering and scalar `List[Bool]` unlocking 47/59
     coverage, D299 `ref`/`mut ref Str` parameters unlocking 48/59 coverage,
     and D300 `ref`/`mut ref List[Int]` parameters and `Swap` places unlocking
     49/59 coverage, D301 nested struct fields with recursive layout,
     composite literal fields, nested field assignment/compound assignment,
     and recursive drops, and D302 `List[Str]` literals/reads/writes/
     compound assignment/recursive drops plus compound index place
     assignment unlocking 52/59 coverage (`place_assign`,
     `compound_assign`, `custom_index`), and D303 owned `List[Int]`/
     `List[Str]` returns via hidden sret and nested non-affine enum payload
     fields unlocking 53/59 coverage (`generic_functions`), and D304
     frame-tail enum storage with tuple payload fields and tuple enum-pattern
     destructuring unlocking 54/59 coverage (`match_enum_tuple_pattern`), and
     D305 non-affine struct lists, hidden-sret wide struct returns, and affine
     struct clones unlocking 55/59 coverage (`generic_adts`), and D306 wide
     struct scratch storage, `PlaceRef` `Str`/aggregate call arguments, struct
     place assignment, and list/nested struct clones unlocking 56/59 coverage
     (`place_compound`), and D307 vector aggregate fields/list elements, lane
     place chains, lane swap/compound/clone, and elementwise vector compound
     assignment unlocking 59/59 coverage (`vector_run`,
     `vector_index_run`, `vector_lane_assign_run`), and D308 deterministic
     seeded three-way differential fuzzing via `octo-dev differential-fuzz`,
     and D309 owned x86-64 native `--library` archives with scoped
     `export "C"` scalar/`Str` wrappers, explicit unsupported-signature
     rejection, and backend-tagged archive caching, and D310 owned native
     `--link` builds and scoped extern `C`/`Rust` calls with rpaths and
     runtime-ABI-only dynamic exports, and D311 owned x86-64 C-ABI export
     wrappers for scalar `List[Int]`/`List[Bool]` and scalar-payload
     `Option`/`Result` with `List[Bool]` byte/qword conversion and ownership
     transfer, and D312 owned x86-64 `extern "C"` calls for scalar
     `List[Int]`/`List[Bool]` and scalar-payload `Option`/`Result` with
     staged argument conversion and tag/payload normalization, and D313 owned
     x86-64 C-ABI `List[Str]` export wrappers and extern calls with CStr-array
     and owned-element ownership transfer, and D314 owned x86-64 C-ABI
     `Option[Str]`/`Result[Str, Str]` export wrappers and extern calls with
     SysV stack aggregates, hidden `sret` returns, normalized tags, and
     owned/borrowed string transfer or cloning, and D315 owned internal
     `Option[List[...]]` enum payloads and owned x86-64 C-ABI
     `Option[List[Int]]`/`Option[List[Bool]]`/`Option[List[Str]]` export
     wrappers and extern calls with C/owned list payload conversion and deep
     enum list clones, and D316 owned internal nested scalar-list elements
     `List[List[...]]` with recursive deep clone/drop, chained indexing,
     nested literals, and list-valued place/field assignment, and D317 owned
     x86-64 C-ABI nested-list export wrappers and `extern "C"` calls for
     scalar nested lists and `Option[List[List[...]]]` with recursive
     depth-aware conversions, and D318 owned x86-64 native Rust ABI
     `export "Rust"` wrappers and generated `--rust-crate` archives over the
     pinned `Int`/`Bool`/borrowed-`Str` profile, and D319 owned internal list
     elements of Copy enum-shaped types (`Option`/`Result`/user enums with
     inline qword rows and enum-derived strides), and D320 owned internal
     affine enum list elements with variant-aware deep clone/drop, indexed
     clone, and index place assignment, and D321 C-ABI lists of scalar-payload
     `Option`/`Result` elements (`List[Option[Int]]`, `List[Option[Bool]]`,
     scalar `List[Result[...]]`, recursive `List[List[Option[...]]]` and
     `Option[List[Option[...]]]`) on both LLVM and owned x86-64 with
     normalized 16-byte element rows and matching `%T.COption`/`%T.CResult`
     and internal enum layouts, and D322 fixes affine loop drop ownership on
     both LLVM and owned (match scrutinees clear their drop/enum flag after
     transferring fields into arm bindings, and hidden `Field`/`Index` read
     views never drop the previous view or acquire ownership) with a new
     `affine_match_loop_views` run fixture reaching 60/60 owned parity, and
     D323 C-ABI lists of affine enum elements
     (`List[Option[Str]]`/`List[Result[Str, Str]]`) on LLVM and owned x86-64
     with 24-byte `%T.COptionStr`/`%T.CResultStr` rows, 32-byte owned internal
     enum rows, and ownership transfer/cloning, and D324 C-ABI
     `Option[List[...]]` composition over those affine enum list elements,
     and D325 C-ABI nested list element chains ending in affine
     `Option[Str]`/`Result[Str, Str]` leaves
     (`List[List[Option[Str]]]`, `List[List[Result[Str, Str]]]`,
     `Option[List[List[Option[Str]]]]`) on LLVM and owned x86-64, and D326
     C-ABI `Option[List[...]]` list elements
     (`List[Option[List[Int]]]`, `List[Option[List[Str]]]`, nested and
     affine-enum payload variants) on LLVM and owned x86-64, and D327 direct
     C-ABI nested scalar options `Option[Option[Int]]`/`Option[Option[Bool]]`
     on LLVM, owned x86-64, and wasm32 with 24-byte
     `%T.COptionOption { i64, %T.COption }` values and normalized tags, and
     D328 direct nested scalar option list rows
     (`List[Option[Option[Int]]]`, `List[Option[Option[Bool]]]`, nested
     compositions) on all three targets with in-place normalization, and D363
     depth-three scalar nested options
     (`Option[Option[Option[Int]]]`/`Option[Option[Option[Bool]]]`) and list
     rows on all three targets with 32-byte `%T.COptionOptionOption` values,
     D364 depth-four scalar nested options
     (`Option[Option[Option[Option[Int]]]]`/`Option[Option[Option[Option[Bool]]]]`)
     and list rows on all three targets with 40-byte
     `%T.COptionOptionOptionOption` values, and D365 generalized scalar nested
     option values and list rows for depths `2..=31` with dynamically named
     types and dynamically sized owned wrapper layout, D329
     owned x86-64 C-ABI `Bool` payload non-zero-to-true normalization parity
     matching LLVM for scalar/nested `Option`/`Result` values and list rows,
     D330 owned x86-64 internal nested affine enum payload fields with
     recursive layout, nested move/flag handling, deep clone, recursive drop,
     and match bindings, D331 owned x86-64 hidden-sret returns for
     internal enum values wider than four qwords, and D332 owned struct
     fields holding scalar and affine enum-shaped values with layout, clone,
     drop, field assignment, and parameter/return support, D333 owned struct
     fields holding tuple values with inline layout, recursive clone/drop, and
     tuple field assignment, D334 owned tuple elements holding lists,
     enum-shaped values (including affine options/results), and vectors with
     recursive clone/drop, destructuring, and nested tuple-field assignment,
     D335 owned tuple elements holding affine struct values with recursive
     layout/clone/drop, destructuring, and nested tuple-field assignment, and
     D336 owned lists of affine struct elements with deep clone/drop, index
     assignment, and compositions over tuples/enums/options, and D337 owned
     enum payload fields holding copy and affine struct values with inline
     layout, clone/drop, match bindings, and `Option`/`Result` compositions,
     and D338 owned nested lists over copy and affine struct leaves with
     recursive deep clone/drop, inner-list index assignment, and
     struct/enum/option/tuple compositions, and D339 owned nested lists over
     valid enum-shaped leaves including affine/copy user enums, nested affine
     options, and option/result list payloads, and D340 owned enum payload
     fields holding fixed-width vector values, D341 owned lists of
     structural tuple elements including affine/nested tuples, D342 owned
     nested lists over fixed-width vector leaves with vector `.clone()`,
     D343 C-ABI lists of scalar-payload user-enum elements on LLVM and owned
     x86-64 with 16-byte `%T.CEnum` rows, nested and `Option[List[...]]`
     compositions, and `Bool`/tag normalization, D344 standalone C-ABI
     parameters and returns of scalar-payload user enums on both backends
     with the same 16-byte row, and D345 freestanding wasm32 C-export fixture
     and Node host coverage for scalar-payload user-enum list rows and
     standalone values, and D346 C-ABI lists of affine-payload user-enum
     elements on LLVM and owned x86-64 with 24-byte `%T.CEnumAffine` rows,
     nested and `Option[List[...]]` compositions, string ownership
     transfer/cloning, `Bool` payload normalization, and out-of-range tag
     normalization, and D347 standalone affine-payload user-enum C-ABI
     parameters and returns on LLVM and owned x86-64 with the same 24-byte
     `%T.CEnumAffine` row, SysV `byval`/hidden-`sret` memory passing, wasm
     aggregate lowering, string ownership transfer/cloning, and `Bool`/tag
     normalization, D348 freestanding wasm32 C-export fixture and Node
     host coverage for affine-payload user-enum standalone values and list
     rows, and D349 standalone two-element scalar structural tuple C ABI
     `(Int|Bool, Int|Bool)` values with 16-byte `%T.CTuple2` rows, direct
     two-register SysV passing, wasm flattened aggregate calls, and `Bool`
     normalization, D350 C-ABI lists of those two-element scalar
     structural tuple elements (`List[T]`, nested lists, and
     `Option[List[...]]` compositions) on LLVM, owned x86-64, and wasm with
     16-byte normalized `%T.CTuple2` rows and backend/wasm fixtures, and
     D351 standalone tuple-backed `Option`/`Result` C-ABI values with 24-byte
     `%T.COptionTuple`/`%T.CResultTuple` aggregates, tag/`Bool`
     normalization, zeroed inactive payloads, and backend/wasm fixtures, and
     D352 tuple-backed `Option`/`Result` C-ABI list rows (`List[Option[...]]`,
     `List[Result[...]]`, nested lists, and `Option[List[...]]` compositions)
     with 24-byte normalized rows on LLVM, owned x86-64, and wasm plus
     backend/wasm fixtures, D353 standalone one- or two-field scalar user
     structs as 16-byte `%T.CStruct_<Name>` C-ABI values with `Bool`
     normalization, zeroed absent fields, and backend/wasm fixtures, D354
     those scalar structs as C-ABI list rows (`List[S]`, nested lists, and
     `Option[List[S]]` compositions) with fixed 16-byte C rows, stride-aware
     internal conversion, `Bool` normalization, zeroed absent second words,
     and backend/wasm fixtures, and D355 standalone `Option[S]`/`Result[S1,
     S2]` C-ABI values over those scalar structs as 24-byte
     `%T.COptionStruct`/`%T.CResultStruct` aggregates with tag/word
     normalization, zeroed inactive payloads, and backend/wasm fixtures, and
     D356 those struct-payload `Option`/`Result` values as C-ABI list rows
     (`List[Option[S]]`/`List[Result[S1, S2]]`, nested lists, and
     `Option[List[...]]` compositions) with fixed 24-byte C rows,
     stride-aware internal enum rows, tag/word normalization, zeroed
     inactive/absent words, and backend/wasm fixtures, and D357 standalone
     `Option[E]`/`Result[E1, E2]` C-ABI values over scalar-payload user enums
     as 24-byte `%T.COptionEnum`/`%T.CResultEnum` aggregates with outer/inner
     tag and `Bool` normalization, zeroed inactive `None` payloads, and
     backend/wasm fixtures, and D358 those enum-payload `Option`/`Result`
     values as C-ABI list rows (`List[Option[E]]`/`List[Result[E1, E2]]`,
     nested lists, and `Option[List[...]]` compositions) with fixed 24-byte C
     rows, stride-aware internal enum rows, outer/inner tag and `Bool`
     normalization, zeroed inactive `None` inner words, and backend/wasm
     fixtures, and D359 standalone mixed scalar/`Str` `Result` C-ABI values
     (`Result[Int|Bool, Str]`/`Result[Str, Int|Bool]`) as 24-byte
     `%T.CResultMixed` aggregates with normalized tags, zeroed inactive scalar
     words, tag-branching string transfer/cloning, and backend/wasm fixtures,
     and D360 those mixed scalar/`Str` `Result` values as C-ABI list rows
     (`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`, nested
     lists, and `Option[List[...]]` compositions) with fixed 24-byte
     `%T.CResultMixed` rows, stride-aware internal enum rows, tag and `Bool`
     normalization, zeroed inactive scalar words, tag-branching string
     transfer/cloning, and backend/wasm fixtures, and D361 standalone
     enum-shaped `Option`/`Result` C-ABI values over built-in scalar
     `Option`/`Result` payloads (`Option[Result[...]]`,
     `Result[Option[...], ...]`, `Result[Result[...], ...]`) as 24-byte
     `%T.COptionEnum`/`%T.CResultEnum` aggregates with inner tag/`Bool`/
     inactive-`None` normalization and backend/wasm fixtures, and D362 C-ABI
     list rows over those built-in enum-shaped `Option`/`Result` payloads
     (`List[Option[Result[...]]]`, `List[Result[Option[...], ...]]`,
     combinations with user-enum payloads, nested lists, and
     `Option[List[...]]` compositions) with fixed 24-byte C rows,
     stride-aware internal enum rows, outer/inner tag and `Bool`
     normalization, zeroed inactive `None` inner words, and backend/wasm
     fixtures, D363 depth-three scalar nested option values and list rows with
     32-byte `%T.COptionOptionOption` values and backend/wasm fixtures, D364
     depth-four scalar nested option values and list rows with 40-byte
     `%T.COptionOptionOptionOption` values and backend/wasm fixtures, and D365
     generalized direct nested scalar option values and list rows for depths
     `2..=31` with dynamically named LLVM types and dynamically sized owned
     wrapper frame/staging/hidden-sret/row layout, and D366 standalone
     `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values
     and C-ABI list rows as 32-byte `%T.COptionMixedResult` aggregates with
     outer-tag normalization, zeroed `None` payloads, and tag-branching string
     transfer/cloning and backend/wasm fixtures, and D367 standalone
     `Option[Result[Str, Str]]` values and C-ABI list rows as 32-byte
     `%T.COptionStrResult` aggregates with outer-tag normalization, zeroed
     `None` payloads, tag-branching string transfer/cloning, and backend/wasm
     fixtures, and D368 standalone `Option[Option[Str]]` values and C-ABI list
     rows as 32-byte `%T.COptionOptionStr` aggregates with outer-tag
     normalization, zeroed `None` inner payloads, tag-branching string
     transfer/cloning, and backend/wasm fixtures, and D369 standalone
     `Option[Option[Option[Str]]]` values and C-ABI list rows as 40-byte
     `%T.COptionOptionOptionStr` aggregates with outer/mid-tag normalization,
     zeroed inner `None` payloads, recursive string transfer/cloning, and
     backend/wasm fixtures, and D370 standalone
     `Option[Option[Option[Option[Str]]]]` values and C-ABI list rows as
     48-byte `%T.COptionOptionOptionOptionStr` aggregates with
     outer/mid/inner-tag normalization, zeroed deeper `None` payloads,
     recursive string transfer/cloning, and backend/wasm fixtures, and D371
     generalized direct nested affine `Str` option values and C-ABI list rows
     for depths `2..=31` with dynamically emitted `%T.COption...Str` chains,
     `8*(depth+2)`-byte C rows, `8*(depth+3)`-byte owned internal rows, and
     depth-generic recursive conversion on all three targets, and D372
     standalone `Result[Option[Str], Option[Str]]` values and C-ABI list
     rows as 32-byte `%T.CResultOptionStr` aggregates with independent
     result/option tag normalization, zeroed option `None` payloads,
     string transfer/cloning, and backend/wasm fixtures, D373 adds
     asymmetric `Result[Option[Str], Str]`/`Result[Str, Option[Str]]` values
     and C-ABI list rows reusing that aggregate with plain-`Str` option-tag
     canonicalization and ownership, and D374 adds outer-option
     `Option[Result[Option[Str], Option[Str]]]`,
     `Option[Result[Option[Str], Str]]`, and
     `Option[Result[Str, Option[Str]]]` values and C-ABI list rows as 40-byte
     `%T.COptionOptionStrResult` aggregates and 48-byte internal rows with
     outer-tag normalization, zeroed `None` inner results, D372/D373 inner
     conversion, and backend/wasm fixtures, and D376 widens owned x86-64
     language parity for arbitrary-width enum variant fields (within the
     layout stride), copy-aggregate `ForList` iteration, aggregate/list
     `Swap`, and native `run`/`build` acceptance of programs carrying test
     definitions, with owned/LLVM differential fixtures, and D377 lands the
     W0 shared foundations: generic deterministic fixed-point dataflow with CFG
     liveness and move/drop-state analyses migrated onto it, shared
     layout/`FnAbi` descriptors extracted from the owned backend, a versioned
     canonical schema/wire codec and shared interface digest, and a bounded
     deterministic obligation engine, all with unchanged behavior, and D378
     forwards native `--opt`/`--cpu` profiles through owned
     build/run/library/rust-crate/link paths with profile-tagged executable and
     library caches and profile acceptance/cache-isolation/differential tests,
     and D379 removes the owned backend's 34-qword layout/scratch ceiling with
     checked per-type layout widths and per-function scratch sizing and adds
     internal stack-argument passing beyond six SysV GP slots with wide-sret
     returns, plus wide-aggregate/stack-argument owned-vs-LLVM differential
     fixtures and deterministic frame-size tests, and D380 gives the owned
     x86-64 backend per-module separate compilation with scoped module
     assembly, cross-module global symbols, backend-tagged module object and
     executable/library caches, and owned/LLVM multi-module differential and
     cache-reuse tests, and D381 closes reachable owned nested list-index and
     vector-lane place-chain gaps for assignment, compound assignment, and
     swaps with recursive chain validation and differential fixtures, and D382
     expands deterministic differential fuzzing to scalar/struct/enum/generic/
     contract feature families with replay tokens, seed ranges, level-based
     failure minimization, and optional run-fixture `backends` directives for
     owned parity and unsupported-construct expectations, and D383 factors
     tuple-match usefulness/exhaustiveness into the standalone `pattern.rs`
     matrix with deterministic witness diagnostics and adds tuple-scrutinee
     `|` or-patterns with identical-binding validation and coverage, and D384
     adds enum/Option/Result match guards via cloned field locals and
     regular-function tuple parameter patterns via hidden parameters plus
     body-prologue `Destructure`, and D385 adds enum/Option/Result or-patterns
     with per-variant expansion and records the C5.4 policy keeping
     custom-index projections/compound/swap/parallel targets rejected, and
     D386 extends proof-lite enum equality/discriminant refinement with
     `requires`-seeded branch paths, unique feasible variant-arm selection,
     and no-injectivity-preserving negatives, plus compiler self-profile
     phase timings (`octo check`/`emit --self-profile`) and `octo-dev bench
     save|compare` host/toolchain baseline and tolerance-ratchet tooling, and
     D387 adds proof-lite prover-idiom hints on unknown verdicts (rendered on
     legality evidence) and repository-only `octo-dev map`/`show`/`deps`
     single-file inspection queries, and D388 adds proof-lite constant-divisor
     quotient/remainder sharing and bounded congruence decomposition for
     parity/divisibility/quotient-sum obligations, and D389 adds explicit
     `let` fresh-local bindings and `let` tuple destructuring, and D390 adds
     enum/Option/Result variant patterns nested inside tuple match patterns
     (with a new `IsVariant` discriminant test across HIR/MIR/backends/proof-
     lite), and D391 adds nominal traits, `impl` blocks, static bounds, and
     static bound-driven dispatch with interface v5 trait/impl/bound records,
     and D392 adds generic trait method signatures, trait-qualified calls, and
     generic impl targets with recursive bound checking and interface v6
     trait/impl generic parameters, and D393 adds a shared SysV C-ABI argument
     placement planner driving LLVM and owned x86-64 export/extern wrappers and
     calls with stack arguments, whole-value `byval`/inline aggregate spill, and
     a signed-32-bit stack budget, and D394 splits the oversized root agent
     guide into package-local compiler/tooling worker guides that link
     canonical docs, keeps the root file under the 32 KiB runtime context
     budget, and adds `octo-dev audit` budget/link enforcement with unit and
     integration tests, and D395 adds canonical `octo-interface-artifact-v1`
     persisted module artifacts with embedded interfaces, ordered dependency
     closure traces, and digests, ordered `dependency_trace`/`module_query_key`
     query keys and cache-identity closure lines, and artifact/closure
     validation before module-object reuse with interface unit and CLI
     modules/cache fixture tests, and D396 bounds proof-lite symbolic literal
     selection at 128 items per list under a shared 256-node literal-tree
     budget with nested-list enum write/budget-boundary prove fixtures and
     silent DNF budget exhaustion, and D397 adds `octo test --native`
     per-test native executables with interpreter-parity output on LLVM and
     owned, uncached module-executable driver helpers, and selected-entry
     symbol emission in the LLVM `@main` wrapper, and D398 models conflicting
     symbolic/constant parameter-backed list keys as fresh piecewise
     conditional symbols with exact partition reads, read-cache invalidation
     on writes, vector conditional equality, and partitioned-list
     summary-export rejection, plus a `conflicting_symbolic_keys` prove
     fixture and precision golden updates, and D399 requires every
     `tests/run` fixture to declare an audited `backends` directive (`owned`
     parity for all 80 supported fixtures, including the 56 previously
     unmarked fixtures verified three-way, and explained
     `owned-unsupported` for the pinned Rust ABI export fixture) with audit
     and `m0` harness enforcement, and D400 extends proof-lite conditional
     partitions to shape-backed nested/parameter-backed list symbols (equal
     shapes relate lengths and tracked constant slots), closing nested
     conflicting-key, struct-field list, and depth-3 partition proofs while
     keeping inner symbolic-write/partitioned lists and unwritten slots
     conservative, and D401 exports opaque verifier-minted proof-lite
     `ProvedCheckFacts` facts consumed by explicit D032 proved-check stripping
     with interpreter/LLVM/owned stripped-vs-unstripped behavior parity, and
     D402 promotes legality/plan analysis to driver-owned memoized queries with
     canonical profile-scoped keys and unchanged `octo-dev` report output,
     and D403 adds a deterministic named MIR pass framework with explicit
     pass order, verify-after-pass minting of an opaque `VerifiedProgram`
     token (no bypass), proof-lite-fact-gated proved-check elimination,
     deterministic MIR/CFG/machine-IR dumps, and `octo-dev pass-dump
     [--bless]` with audited `tests/pass` corpus snapshots and no default
     pipeline IR/code change, and D404 upgrades the optimizer transaction
     prototype to begin only from verifier-minted programs, apply named MIR
     passes, strengthen MIR/CFG/trap/drop/move/order verification, re-check
     legality and proved-fact check integrity, record deterministic change-log
     spans, and revert atomically with failure-injection/idempotence tests
     while automatic selection and default IR/code stay unchanged, and D405
     expands deterministic three-way differential fuzzing with trait/impl/
     bound-dispatch and tuple/or-pattern/guard/let-pattern families while
     preserving `octo-fuzz-v1` replay tokens, minimization, and seed
     determinism, and D406 activates opt-in post-monomorphization MIR passes
     (`constant-folding`, `dead-code-elimination`, `proved-check-elimination`)
     through an explicit ordered `--mir-passes` flag on `emit`/`build`/`run`
     with trap/drop-preserving semantics, refreshed `tests/pass` snapshots,
     CLI usage/note coverage, and interpreter/LLVM/owned differential parity
     while default IR/code and `--opt` remain unchanged, and D407 centralizes
     target-profile vector/parallel/debug facts in `target.rs`, adds
     deterministic recipe emitters for every existing legal vector/parallel
     alternative including native owned `scalar-form`, renders `emit=`
     fragments tied to actual lowering types/symbols, and records measured
     runtime/code-size/debug-info baselines in `docs/benchmarks.md` while
     `chosen=none` and no threshold or selection is introduced, and D408 adds
     repository-only single-file syntactic `octo-dev callers` and
     `octo-dev reaching-tests` context queries (call sites by exact/
     `Type.method`/trait-qualified/suffix resolution and shortest transitive
     test paths, deterministic output, usage/unknown-target exits) without
     changing the compiler pipeline or adding a public CLI flag, and D409
     resolves the open forward-engineering gates: glob imports stay rejected
     with an explicit parser diagnostic and program-global type names, V3
     predicate-mask/EVL stays deferred per D279 with no candidate/workload,
     the observability contract is the shared source-located runtime message
     format (DWARF/`.loc` still deferred), generic ABI/export stays `E0009`,
     and S6/S7 rollout stays gated with LLVM as the default backend, and D410
     extends proof-lite literal selection to fixed-lane vector aggregate
     leaves (shared 256-node budget, exact lane-arity shape checks,
     lane-wise fresh union and conditional equality, symbolic list-element
     vector/lane reads and writes across nested list/struct/enum shapes) with
     a prove fixture and unit coverage, and D411 records whole-program
     cross-module proof-summary eligibility (proved `ensures` only, exact
     return/`mut ref` summary transfer, cyclic summaries `unknown`, no
     interface summary section or trusted-assumption mode) with the
     multi-module `cross_module_proof_summaries` prove fixture, and D412
     records the remaining forward-design gates: C4.2 whole-program
     monomorphization fallback with defining-module-owned concrete instance
     symbols (pinned on LLVM/owned module-object caching and linkage), plus
     explicit deferrals for floats/tensors, GPU directions, nested/wasm
     structured-concurrency semantics, CFG codegen migration, Rust ABI profile
     expansion, owned wasm targeting, automatic optimizer selection, and the
     C10.2 context measurement harness, and D413 fixes the interface boundary
     as cache/fingerprint/artifact-validation metadata only (never linker
     input), with generic template bodies/digests and proof-summary sections
     excluded from interfaces and fingerprint-neutral for body edits while
     public signatures/contracts still change them, and D414 adds zero-search
     proof-lite witness minting/replay (unit-propagation contradictions,
     structural DNF certificates with pruned-cube certificates, linear or
     integer-split cube infeasibility certificates, and Boolean branch trees)
     with fail-closed `unknown` on mint/replay failure and the nested-loop
     `loop_nested_mutated` prove fixture, and D415 adds fixed-width scalar
     vector C-ABI values and list elements (`Vector[Int|Bool, N]`, `1..=16`)
     via named `%T.CVector_<N>` aggregates, shared `abi.rs` SysV placement
     (GP slots for one/two lanes, memory for three or more), LLVM/owned/wasm
     conversions, and classifier/backend/wasm tests, and D416 generalizes
     standalone and list-element scalar user structs to any non-empty
     `Int`/`Bool` field count with `max(2, field_count)`-word C rows,
     memory-passed wide structs, and unchanged one-/two-field
     `Option`/`Result` payload bounds, and D417 generalizes standalone and
     list-element scalar structural tuples to any arity of at least two
     `Int`/`Bool` elements with `%T.CTuple<N>` rows, shared `abi.rs` SysV
     placement (two elements in GP slots, three or more memory-passed), and
     unchanged two-element `Option`/`Result` payload bounds, and D418
     generalizes standalone and list-element scalar-payload user enums to any
     number of `Int`/`Bool` fields per variant with per-wide-enum
     `%T.CEnum_<Name>` rows, shared `abi.rs` SysV memory placement for
     multi-field enums, LLVM/owned/wasm conversions, and unchanged
     zero-/one-field `Option`/`Result` payload bounds, and D419 extends C-ABI
     `Option`/`Result` payloads and list rows over scalar user enums to any
     number of `Int`/`Bool` fields per variant with widened
     `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows, shared
     `abi.rs` SysV memory placement, LLVM/owned/wasm conversions, and
     differential/wasm tests, and D420 extends C-ABI `Option`/`Result`
     payloads and list rows over scalar user structs and scalar structural
     tuples to any field/element count with widened
     `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>`/
     `%T.COptionTuple_<N>`/`%T.CResultTuple_<Ok>_<Err>` rows, shared `abi.rs`
     SysV memory placement, LLVM/owned/wasm conversions, and
     differential/wasm tests, and D421 extends C-ABI `Option`/`Result`
     payloads and list rows over fixed-width scalar vectors to
     `%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` rows, shared
     `abi.rs` SysV memory placement, LLVM/owned/wasm conversions, and
     differential/wasm tests, and D422 raises the shared direct nested
     scalar/affine-string `Option` C-ABI chain depth bound from 31 to 63 with
     depth-63 unit/backend coverage and wasm depth-32 fixtures, and D423
     admits recursively nested scalar structural tuples in standalone,
     list-element, and `Option`/`Result` payload/row C-ABI positions by
     flattening each tuple to its scalar leaves and widening nested-tuple
     payload rows by leaf count, and D424 admits C-ABI `Result` values and
     list rows mixing plain `Int`/`Bool` sides with enum-shaped scalar sides,
     using two-word plain side rows and `%T.CResultEnum_<OkTag>_<ErrTag>`
     widened rows while reusing the `%T.CResultEnum` row family, and D425
     admits recursively nested safe enum-shaped scalar `Option`/`Result`
     compositions over nested scalar option chains and plain scalars as
     standalone values and `List[...]` rows with recursive per-side row widths
     and recursively tagged named rows, and D426 admits affine user structs
     whose fields are `Int`/`Bool`/`Str` with at least one `Str` field as
     standalone C-ABI values and list elements with
     `%T.CStructAffine_<Name>` memory rows of `max(3, words)` `i64` words,
     shared `abi.rs` `byval`/hidden-`sret` placement, LLVM/owned/wasm
     conversions, and differential/wasm fixtures, and D427 admits affine
     user-struct `Option`/`Result` payload values and list rows with
     `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` rows, shared
     `abi.rs` SysV memory placement, LLVM/owned/wasm conversions, and
     differential/wasm fixtures, and D428 admits affine structural tuples
     whose leaves are `Int`/`Bool`/`Str` with at least one `Str` leaf as
     standalone C-ABI values, list elements, and `Option`/`Result` payload
     values and list rows with `%T.CTupleAffine<W>` rows,
     `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` widened rows,
     shared `abi.rs` SysV memory placement, LLVM/owned/wasm conversions, and
     differential/wasm fixtures, and D429 admits affine-payload user enums as
     `Option`/`Result` payload values and list rows with widened
     `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows, shared
     `abi.rs` SysV memory placement, LLVM/owned/wasm conversions, and
     differential/wasm fixtures, and D430 extends mixed plain `Int`/`Bool`
     and scalar/affine user-struct `Result` C-ABI sides as standalone values
     and list rows with two-word plain side rows, widened
     `%T.CResultStruct_<Ok>_<Err>` rows, shared `abi.rs` SysV memory
     placement, LLVM/owned/wasm conversions, and differential/wasm fixtures,
     and D431 generalizes affine-payload user enum variants to any number of
     `Int`/`Bool`/`Str` fields (at least one `Str` field somewhere) as
     standalone values, list rows, and `Option`/`Result` payloads with
     per-enum `%T.CEnumAffine_<Name>` flattened rows, widened
     `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows, shared
     `abi.rs` SysV memory placement, LLVM/owned/wasm conversions, and
     differential/wasm fixtures, and D432 admits nested enum-shaped
     `Option`/`Result` compositions over plain scalars and scalar or
     affine user enums as standalone values, list rows, and extern/export
     signatures with recursive per-side widths, recursively tagged named
     rows, recursive owned conversion, and LLVM/owned/wasm conversions, and
     D433 extends those nested compositions to scalar/affine user structs and
     structural tuples as standalone values, list rows, and extern/export
     signatures with recursive per-side widths, struct/tuple-tagged named
     rows, recursive affine ownership/branching, and LLVM/owned/wasm
     conversions, and D434 extends those nested compositions to fixed-width
     scalar vector leaves as standalone values, list rows, and extern/export
     signatures with recursive per-side widths, vector-tagged named rows,
     vector lane conversion with `Bool` normalization and padding zeroing,
     and LLVM/owned/wasm conversions, and D435 extends scalar user structs to
     nested scalar user struct, scalar structural tuple, and fixed-width
     scalar vector fields flattened to one C word per scalar leaf with
     leaf-count C rows, shared SysV placement, recursive leaf conversion, and
     LLVM/owned/wasm fixtures, and D436 extends scalar-payload user enums to
     nested scalar user struct, scalar structural tuple, and fixed-width
     scalar vector variant fields flattened to one C word per scalar leaf with
     leaf-count `%T.CEnum_<Name>` rows, shared SysV placement, recursive field
     conversion, LLVM/owned differential fixtures, and wasm fixtures, and D437
     extends affine-payload user enums to nested scalar user struct, scalar
     structural tuple, and fixed-width scalar vector variant fields alongside
     `Str` fields flattened to one C word per scalar leaf with leaf-count
     `%T.CEnumAffine_<Name>` rows, shared SysV placement, recursive field
     conversion, LLVM/owned differential fixtures, and wasm fixtures, and D438
     extends affine user structs to nested scalar user struct, scalar
     structural tuple, and fixed-width scalar vector fields alongside `Str`
     fields flattened to one C word per scalar leaf with leaf-count
     `%T.CStructAffine_<Name>` rows, shared SysV placement, recursive field
     conversion, LLVM/owned differential fixtures, and wasm fixtures, and D439
     extends affine structural tuples to nested scalar user struct, scalar
     structural tuple, and fixed-width scalar vector elements alongside `Str`
     elements flattened to one C word per scalar leaf with leaf-count
     `%T.CTupleAffine<W>` rows, shared SysV memory placement, recursive
     element conversion, LLVM/owned differential fixtures, and wasm fixtures,
     and D440 extends affine user structs to nested affine structural tuple
     fields alongside scalar aggregate and `Str` fields with widened
     `%T.CStructAffine_<Name>` row words, recursive tuple conversion,
     LLVM/owned differential fixtures, and wasm fixtures, and D441 extends
     affine-payload user enums to nested affine structural tuple variant fields
     alongside scalar aggregate and `Str` fields with widened
     `%T.CEnumAffine_<Name>` row words, recursive tuple conversion,
     LLVM/owned differential fixtures, and wasm fixtures, and D442 extends
     affine user structs and affine-payload user enums to nested affine user
     struct and affine-payload user enum fields with recursive
     `%T.CStructAffine_<Name>`/`%T.CEnumAffine_<Name>` row words, recursive
     struct/enum conversion, LLVM/owned differential fixtures, and wasm
     fixtures, and D443 extends affine structural tuples to nested affine user
     struct and affine-payload user enum elements with recursive
     `%T.CStructAffine_<Name>`/`%T.CEnumAffine_<Name>`/`%T.CTupleAffine<W>` row
     words, recursive struct/enum/tuple conversion, LLVM/owned differential
     fixtures, and wasm fixtures, and D444 admits scalar-payload user enums as
     affine user struct fields, affine-payload user enum fields, and affine
     structural tuple elements with `%T.CEnum`/`%T.CEnum_<Name>` row words,
     tag/`Bool` normalization, LLVM/owned differential fixtures, and wasm
     fixtures, D445 admits fixed-width scalar vectors as scalar structural
     tuple elements in C-ABI positions with lane-count row widths, vector
     C-row conversion, `Bool` lane normalization, LLVM/owned differential
     fixtures, and wasm fixtures, and D446 admits scalar user structs as
     elements of scalar structural tuples in C-ABI positions with flattened
     struct leaf widths, struct C-row conversion, `Bool` leaf normalization,
     LLVM/owned differential fixtures, and wasm fixtures, and D447 admits
     scalar-payload user enums as scalar user struct fields, scalar structural
     tuple elements, and scalar user enum variant fields in C-ABI positions
     with embedded `1 + max_fields` leaf widths distinct from padded
     standalone rows, enum-aware `Bool`/tag normalization, recursive scalar
     aggregate conversion, LLVM/owned differential fixtures, and wasm
     fixtures, and D448 adds centralized `share` module shareability/capture
     helpers (`ShareClass`, `share_class`, `is_shareable`) over `TypeDefs`
     with unit tests for future structured regions and closures, with no
     syntax, pipeline, or backend change, and D449 adds the shared
     `CaptureMode { Shared, Mutable, Move }` lattice with strongest-wins `join`
     and `capture_mode(defs, ty, is_mut, by_value)` over the same helpers with
     unit tests and no syntax, pipeline, or backend change, and D450 expands
     deterministic differential fuzzing from seven to eight families with an
     `aggregates` generator covering nested copy/affine structs, tuples,
     vectors, enums, methods, patterns, `Option`/`Result`, and list iteration
     under replay-token and three-way parity coverage, and D451 expands
     deterministic fuzzing from eight to nine families with a `parallel`
     generator for `parallel_map`/context-worker execution under replay-token
     and three-way parity coverage, and D452 admits nested enum-shaped
     `Option`/`Result` C-ABI compositions over direct `Str`/`Option[Str]`
     payload sides with canonical `%T.CStr`/`%T.COptionStr` rows, recursive
     widths, LLVM/owned differential fixtures, and wasm fixtures, and D453
     lifts that nested `Str`/`Option[Str]` class restriction to admit direct
     `Str` sides in generic `Result` pairs and depth-two-through-sixty-three
     affine `Str` option chain sides with generic `EnumOption`/`EnumResult`
     rows, owned/LLVM parity, five additional wasm exports, and refreshed
     snapshots, and D454 adds the shared `MustSet` meet-semilattice,
     reusable `dominators(successors, entry)` solver, and monotone `iterate`
     helper to `dataflow.rs`, migrating `Cfg::dominators`, the machine-IR
     verifier dominators, and the three borrow-checker loop fixed points onto
     the shared framework with unit tests and no behavior change, and D455
     admits `Option[List[T]]` composite sides over C-ABI-safe list elements in
     nested enum-shaped `Option`/`Result` C-ABI rows (with two-word list
     payloads, recursive affine-side/list emission, active-side LLVM enum
     conversion, owned list-depth threading, owned/LLVM differential fixtures,
     18 `wasm_d455_*` exports, and refreshed snapshots), and D456 admits
     bare `List[T]` composite sides over C-ABI-safe list elements in nested
     enum-shaped `Option`/`Result` C-ABI rows (two-word list payloads,
     recursive list-side conversions, owned/LLVM differential fixtures,
     14 `wasm_d456_*` exports, and refreshed snapshots), and D457 expands
     deterministic differential fuzzing from nine to ten families with a
     `nested` generator for nested enum-shaped `Option`/`Result`/`List`
     values and list rows (replay tokens, level minimization, and
     compile/three-way replay parity across seeds), and D458 adds
     declaration/field/variant attribute syntax `@name` and `@name(args)`
     parsed, formatted, and outlined/shown by `octo-dev` with explicit
     resolver rejection until C2 expansion lands, and D459 adds the closed
     versioned C2.1 reflection schema (`octo-reflect-v1`) with
     `DeclInfo`/`FieldInfo`/`VariantInfo`/`MethodInfo`/`AttrInfo`, canonical
     `CanonicalRecord` encoding/digest over declaration metadata only, and the
     repository-side `octo-dev reflect <file>` dump, and D460 adds the pure
     `MetaExpr`/`MetaValue` meta-evaluator foundation with checked scalar/
     string arithmetic and comparisons, structural equality, short-circuit
     booleans, branching, list/tuple indexing, record fields, and deterministic
     step/memory/output/recursion budgets, and D461 adds capability-gated
     declaration-metadata queries (`MetaExpr::Decl` over `ReflectionSchema`
     with a closed field set and private-declaration capability), and D462
     adds arity/type-checked pure meta builtins (`len`, `abs`, `min`, `max`)
     with checked arithmetic, and D463 adds typed meta syntax values
     (`MetaSyntax` with kind/provenance/binders/spans) and deterministic
     hygiene fresh-name counters, and D464 expands deterministic differential
     fuzzing from ten to eleven families with a `strings` generator covering
     owned string operations, string-payload aggregates, lists, and
     Option/Result patterns, and D465 adds declaration-position meta splice
     validation (`MetaExpr::Splice` over `Decl`/`Field`/`Variant`/`Method`
     with matching-kind checks and deterministic `SpliceMismatch` errors),
     and D466 adds deterministic hygienic binder renaming of meta syntax values
     (`MetaExpr::Hygiene` with per-evaluation `MetaHygiene` counters,
     `Expansion(n)` provenance, and capture-free fresh binder names), and D467
     adds the versioned canonical meta expansion manifest record
     (`MetaExpansion`/`MetaExpansionManifest` over ordered declaration splice
     results with schema and content digests), and D468 expands deterministic
     differential fuzzing from eleven to twelve families with a `tuples`
     generator covering structural tuple returns, indexing, destructuring,
     nested tuples, match patterns, tuple lists, and option tuples, and D469
     adds deterministic meta expansion manifest validation against reflection
     schemas (`SchemaDigestMismatch`/`PositionMismatch` diagnostics), and D470
     adds manifest construction from ordered declaration-position splice
     requests under one schema-context evaluator with shared hygiene counters
     and cumulative budgets, and D471 expands deterministic differential
     fuzzing from twelve to thirteen families with a `vectors` generator
     covering fixed-width vector operations, lane writes/swaps, comparisons,
     struct/enum vector fields, splat, and vector lists, and D472 adds strict
     canonical record/value decoding with deterministic offset diagnostics for
     cache-artifact validation, and D473 adds canonical meta expansion manifest
     decoding and schema-validated file-backed manifest caching under the
     shared cache root, and D474 expands deterministic differential fuzzing
     from thirteen to fourteen families with a `loops` generator covering
     contract-annotated while loops, break/continue, nested loops, for
     range/list loops, method loop mutation, and early exits, and D475 adds
     canonical meta value encoding/decoding (`octo-meta-value-v1`) with strict
     structure diagnostics for meta-value caches, and D476 adds arity/type
     checked meta string builtins (`to_str`, `contains`), and D477 adds
     canonical meta value caching under the shared cache root with digest-keyed
     `meta-values/*.octo-value` entries and miss handling, and D478 expands
     deterministic differential fuzzing from fourteen to fifteen families with
     an `operators` generator covering custom
     binary/unary/comparison operator methods, compound assignments, and
     reverse operators, and D479 adds canonical meta expression
     encoding/decoding (`octo-meta-expr-v1`) with strict structure
     diagnostics for cache-key material, and D480 adds keyed meta evaluation
     caching (`octo-meta-eval-v1`) under the shared cache root with
     expression/schema/limit keys and miss-triggered re-evaluation, and D481
     adds keyed expansion manifest build caching (`octo-meta-manifest-build-v1`)
     under the shared cache root with module/schema/request/limit keys, and
     D482 adds canonical reflection schema encoding/decoding
     (`octo-reflect-v1`) with strict structure diagnostics, and D483 adds
     digest-keyed reflection schema caching under the shared cache root with
     miss handling, and D484 adds `starts_with`/`ends_with` meta string
     predicate builtins, and D485 expands deterministic differential fuzzing
     from fifteen to sixteen families with a `refs` generator covering
     `ref`/`mut ref` functions/methods, counter swaps, and list element
     writes/swaps, and D486 adds `index_of`/`replace` meta string transform
     builtins, and D487 expands deterministic differential fuzzing from
     sixteen to seventeen families with a `recursion` generator covering
     self-recursive contract-annotated functions, ref-list recursive
     traversal, accumulator recursion, and alternating-sign recursion, and
     D488 adds `split`/`join` meta string builtins, and D489 expands
     deterministic differential fuzzing from seventeen to eighteen families
     with a `booleans` generator covering boolean operators, short-circuit
     side effects, comparison chains, `if`/`elif`/`else` classification, and
     compound-condition loops, and D490 adds `trim`/`to_lower`/`to_upper`
     meta string normalization builtins, and D491 expands deterministic
     differential fuzzing from eighteen to nineteen families with a
     `constants` generator covering top-level `const` declarations, constant
     arithmetic, short-circuit constant evaluation, and constant-driven
     functions and loops, and D492 expands deterministic differential fuzzing
     from nineteen to twenty families with a `bindings` generator covering
     explicit typed and untyped `let` bindings, tuple and nested-tuple
     destructuring, local helper bindings, and affine string/list bindings,
     and D493 adds `field_names`/`variant_names`/`method_names`
     declaration-metadata queries, and D494 adds `type_params`/`param_names`/
     `ret` declaration-metadata queries, and D495 adds `ty`/`field_types`/
     `param_types`/`impl_trait`/`impl_target` declaration-metadata queries,
     and D496 adds `attribute_args`/`variant_field_types` declaration-metadata
     queries, D497 adds `method_type_params`/`method_param_names`/
     `method_param_types`/`method_rets` declaration-metadata queries, and
     D498 adds `repeat` and `is_empty` pure meta builtins, D499 adds `chars`
     and `parse_int` pure meta builtins, D500 adds the repository-only
     `octo-dev meta-eval` canonical expression inspection command, D501 adds
     `line`/`col`/`source` declaration-position metadata queries, and D502 adds
     `field_attribute_names`/`field_attribute_args`/`variant_attribute_names`/
     `variant_attribute_args` member attribute metadata queries, D503 adds
     `range` and `reverse` pure meta builtins, D504 adds `slice` and `concat`
     pure meta builtins, and D505 extends `contains`/`index_of` pure meta
     builtins to `List` operands, and D506 expands deterministic differential
     fuzzing from twenty to twenty-one families with a `comparisons` generator
     covering Int relational predicates, Bool/Str equality, custom
     operator-struct `op_eq`/`op_lt`, tuple equality and Int-tuple ordering,
     nested Int-tuple ordering, and vector lane-wise comparison masks, and D507
     adds `sort` pure meta builtin, and D508 extends `repeat` to `List`
     operands, and D509 adds `sum` and `product` pure meta builtins, and D510
     adds `dedup` pure meta builtin, and D511 adds `keys` and `values` pure
     meta builtins, and D512 adds `flatten` pure meta builtin, and D513 adds
     `zip` pure meta builtin, and D514 adds `clamp` and `sign` pure meta
     builtins, and D515 extends `slice` and `concat` pure meta builtins to
     `Str` operands, and D516 adds `first` and `last` pure meta builtins, and
     D517 adds the repository-only `octo-dev meta-manifest` canonical
     splice-request manifest dump command, and D518 expands deterministic
     differential fuzzing from twenty-one to twenty-two families with a
     `mixed` generator covering structs, `ref`/`mut ref` methods, list
     loops, user enum patterns, `Option`/`Result`, vectors, tuples, and
     struct/enum row lists, and D519 extends `starts_with` and `ends_with` pure
     meta builtins to `List` operands, and D520 extends attribute syntax to
     trait method signatures and impl methods, and D521 adds
     `method_attribute_names` and `method_attribute_args` meta
     declaration-metadata queries, and D522 adds `last_index_of` pure meta
     builtin, and D523 adds `count` pure meta builtin, and D524 adds
     `minimum` and `maximum` pure meta builtins, and D525 expands deterministic
     differential fuzzing from twenty-two to twenty-three families with an
     `arithmetic` generator covering division/remainder tuples,
     mixed-precedence arithmetic, signed operands, ratio classification,
     bounded loop accumulation, and compound assignments, and D526 adds
     `trim_start` and `trim_end` pure meta builtins, and D527 extends
     `replace` pure meta builtin to `List` operands, and D528 extends
     `minimum`/`maximum` pure meta builtins to `Bool` and `Str` lists, and
     D529 expands deterministic differential fuzzing from twenty-three to
     twenty-four families with a `lists` generator covering list literals,
     empty lists, element writes, nested rows, max-index scans, swaps, row
     sums, clones, and `List[Str]` loops, and D530 extends `min`/`max` pure
     meta builtins to `Bool` and `Str` operands, and D531 adds `take`/`drop`
     pure meta builtins, and D532 adds `has_key`/`get_or` pure meta builtins,
     and D533 adds `minimum_index`/`maximum_index` pure meta builtins, and
     D534 adds the `split_whitespace` pure meta builtin, and D535 adds
     `is_digit`/`is_alpha` pure meta builtins, and D536 expands deterministic
     differential fuzzing from twenty-four to twenty-five families with an
     `ownership` generator covering owned affine moves, clones, returns,
     affine parameters, reassignment, and branch-scoped moves, and D537 adds
     `chunks`/`windows` pure meta builtins, and D538 adds the `find_all`
     pure meta builtin, and D539 adds `pad_start`/`pad_end` pure meta
     builtins, and D540 adds the `bytes` pure meta builtin, and D541 adds the
     `from_bytes` pure meta builtin, and D542 adds `field_lines`/`field_cols`/
     `variant_lines`/`variant_cols`/`method_lines`/`method_cols` member-position
     meta declaration-metadata queries, and D543 adds `is_space`/`is_alnum`
     pure meta builtins, and D544 adds `octo-dev meta-eval --cached`
     shared-cache evaluation with status output, and D545 adds
     `compare`/`between` pure meta builtins, and D546 expands
     deterministic differential fuzzing from twenty-five to twenty-six
     families with a `control` generator covering nested conditionals, early
     returns, loop guards, and counted predicate loops, and D547 adds
     `split_at`/`lines` pure meta builtins, and D548 adds the `sort_desc`
     pure meta builtin, and D549 adds `at`/`remove_at` pure meta builtins,
     and D550 adds `is_sorted`/`is_sorted_desc` pure meta builtins, and
     D551 adds `rotate_left`/`rotate_right` pure meta builtins, and D552
     adds `strip_prefix`/`strip_suffix` pure meta builtins, and D553 adds
     the `enumerate` pure meta builtin, and D554 adds the `transpose` pure
     meta builtin, and D555 adds the `intersperse` pure meta builtin, and
     D556 expands deterministic differential fuzzing from twenty-six to
     twenty-seven families with a `methods` generator covering ref/mut-ref
     struct methods, nested struct fields, method return values, and
     list-backed method aggregation, and D557 adds `ord`/`chr` pure meta
     builtins, and D558 adds the `parse_bool` pure meta builtin, and D559
     makes the multi-module rust-crate cache test select the generated
     package archive by name, D560 adds `is_lower`/`is_upper` pure meta
     builtins, D561 moves guarded tuple-arm binding extraction inside the
     arm's pattern-test branch so failed variant tests never read or drop
     payload fields from another variant, D562 adds the `is_ascii` pure meta
     builtin, and D563 adds `gcd`/`lcm` pure meta builtins.
     The complete
     remaining owned-backend completeness inventory (structural capacity,
     ABI/Rust-profile expansion, profiles, wasm/target boundaries, per-module
     separate compilation, native tests, language-lowering edges, observability,
     optimizer, and S5–S7 rollout gates) is tracked under "Pending for
     completeness" in `docs/forward-design.md` §13, and the consolidated
     all-epics implementation clusters (C1–C10) are in §14 of the same
     document.
   - S0 boundary freeze and three-way differential corpus convention first;
     S1 backend contract and invariant-amendment decision; S2 machine-IR
     verification prototype (scratch until promoted); S3 first x86-64 Linux
     slice via the existing external toolchain (selection before assembler/
     linker ownership); S4 full current-language coverage and runtime parity;
     S5 Octo-owned optimizer/planner; S6 default flip for the chosen target
     by decision; S7 self-host compiler components after the surface
     stabilizes.
   - Vectorization legality and planning (`docs/forward-design.md` §12):
     V1 pure legality diagnostics over structured MIR/CFG first; V2
     inspectable plan recipes for existing legal `Vector`/`parallel_map`
     lowerings tied to cost estimates; V3 predication/EVL research decision
     only. No automatic vectorization/parallelization surface, cost claims,
     or synthetic thresholds before measured baselines.
   - GPU directions A/B/C stay in the acceleration track's Stage 4 above and
     are independent of this ladder; Direction A would be a separate device
     pipeline beside the owned native backend sharing its contract.
   - Acceptance: every stage records timings and differential evidence before
     claims; one default backend at a time; no new backend dependency without
     a decision; default IR snapshots, wasm path, interpreter oracle, and
     proof-lite reports preserved.

### User-defined generics and monomorphization (D106)

Goal: replace the hard-coded `List[T]`/`Option[T]`/`Result[T, E]` special
cases with user-declared generic structs/enums/functions/methods and
monomorphization, while preserving the existing ownership, operator,
interpreter, proof-lite, and ABI guarantees.

Before implementation, record a new decision covering:

- declaration syntax and where type parameters are allowed (structs, enums,
  functions, methods, associated functions), including recursive generic
  types and infinite-size rejection;
- trait/bound policy (traits remain out of scope unless explicitly decided);
- monomorphization strategy, naming in HIR/MIR/LLVM, recursion/depth limits,
  and diagnostics for unsatisfiable or infinite instantiation;
- move/copy/drop/borrow and operator/method dispatch behavior after type
  substitution, plus inference for generic constructors/calls;
- interpreter and proof-lite behavior for monomorphized or symbolic generic
  types;
- C/native ABI rules: concrete monomorphized signatures only or explicit
  rejection, never silent widening;
- tests at each stage (resolver units, UI diagnostics, run/oracle/trace, IR
  snapshots, proof-lite, ABI rejection/acceptance).

First slice (D111) implements only top-level generic functions and
monomorphization, with concrete HIR for all downstream stages; D122 adds
generic instance methods and associated functions on concrete structs/enums;
D123 adds explicit call-site type arguments; D126 adds user-declared generic
structs/enums with concrete monomorphization, constructor/variant inference,
and methods/associated functions on generic owners; D127 adds generic
operator methods over the existing operator families. Traits/bounds and
generic ABI/export signatures stay open for later decisions.

### Language-level meta-programming (D107 direction; Level 1 D113)

Level 1 pure compile-time constants are implemented in D113 (`const`/`pub
const` over scalar `Int`/`Bool`/`Str`, pure checked expressions with
constant references, resolver-time literal inlining, and `E0010`); the
prelude is now a source file embedded with `include_str!`, and `octo-dev
outline <file>` provides repository-side source outlines. Higher levels
(typed reflection/derive, quote/splice expansion, and delimited syntax
blocks) remain gated future work requiring a new explicit decision and the
D107 evaluator/hygiene/budget/capability/expansion-inspection/measurement
prerequisites. No hidden source rewriting or macro-like codegen hooks are
added to normal language features. Repository automation stays in
`octo-dev` (D105).

### Forward-engineering guardrails while doing current work (D106, D107)

- **Centralize type/ABI classification.** Prefer shared `Ty` helpers or one
  classification table over new scattered `match`es on `List`/`Option`/
  `Result`; when touching the ABI path, consolidate the duplicated predicates
  in `resolve.rs`/`llvm_ir.rs` first so a future type-variable/substitution
  visitor has one place to extend.
- **Reuse generic recursion helpers.** Display, copy/affine, type traversal,
  and element/payload classification should stay helper-based so user
  generics can reuse them.
- **Keep stage boundaries.** Generic-shaped syntax is parser/AST; semantics
  are resolver/HIR; LLVM/interpreter/proof-lite consume concrete typed forms.
  MIR-to-backend lowering and LLVM text printing should not collapse into one
  string-building pass as the typed IR layer is introduced.
- **Lock diagnostics with fixtures.** Add a UI/resolver fixture for generic
  rejection and arity messages before or with the next type-system slice.
- **Use repository tooling.** Regenerate snapshots/counts with `octo-dev` and
  keep `octo-dev audit` green; no ad hoc rewriting scripts.
- **Measure before surface changes.** Do not adopt token compression,
  delta-editing, rewrite rules, or new public context interfaces from the
  surveys without measured task/token evidence and a recorded decision.
- **Keep acceleration policy centralized.** Target/CPU/optimization flags
  belong in `target.rs`/the driver, not scattered in CLI or lowering code; new
  SIMD/lowering work must extend the typed IR model and preserve default
  snapshots and cache-key isolation.

## Cross-cutting testing rules

- **UI tests:** each case directory has one source file plus expected
  diagnostics/IR snapshot; expected records carry a stable diagnostic code.
- **Run tests:** compile natively, execute, compare stdout, stderr, exit code.
  Every fixture has a `backends` file declaring either `owned` parity runs or
  `owned-unsupported # rationale` negative expectations without duplicating
  fixtures; `octo-dev audit` and the `m0` harness require and validate it
  (D399).
- **Oracle tests:** run interpreter and native, compare observable behavior
  including error kind and source line.
- **Fuzz/no-panic:** parser/checker takes arbitrary bytes without panicking.
- **Budget:** record timings against a saved baseline before setting budgets.

## First session checklist

- [x] Read `docs/handover.md`, `docs/design.md`, `docs/plan.md`.
- [x] Confirm `clang-19 --version` and `rustc --version` on the host.
- [x] Probe the staticlib link command with a tiny generated `.ll` before
      building the full driver.
- [x] Implement M0 in the order in the checklist.
- [x] Run the M0 exit commands and commit.
