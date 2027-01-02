# Tooling, formatter, manifest, and repository workflow (worker guide)

> **Canonical docs:** [docs/design.md](../../../docs/design.md), [docs/decisions.md](../../../docs/decisions.md), [docs/handover.md](../../../docs/handover.md), [docs/forward-design.md](../../../docs/forward-design.md). Read this guide before changing that area; the
> canonical documents above own semantics and measurements, and this guide
> records working invariants and decision pointers that must stay consistent
> with them. See the root [AGENTS.md](../../AGENTS.md) for repository rules and
> the other worker guides.

- **Canonical formatter (`octo fmt [--check] [<file>]`, D034):** line-oriented;
  it must preserve comments (trailing/standalone), string semantics, the
  lexer token-kind stream, and be idempotent. `--check` never writes and exits
  1 with the documented stderr message when unformatted; invalid sources use
  the normal lexer/parser diagnostic and are untouched; success (and in-place
  formatting) is silent. `<file>` omitted resolves manifest `entry`. Keep the
  fixture sweep in `crates/cli/tests/fmt.rs` green; do not add reflow/wrapping,
  import traversal, or config without a new decision.
- **Forward-engineering design (`docs/forward-design.md`, D125):** the
  canonical research-backed, design-only staging document for gated epics
  (generics/traits, higher meta levels, structured concurrency/acceleration,
  module interfaces/separate compilation, closures/patterns/custom indexing/
  CFG view, proof-lite generalization). It records proposed directions,
  rejected alternatives, compiler extension points, staged slices, exit
  criteria, open questions, and cross-epic dependencies, but authorizes
  nothing by itself; each implementation slice still needs its own decision.
  Do not add status/milestone history or measured totals there.
- **Repository development tool (`octo-dev`, D105):** std-only workspace
  member `crates/devtool` built from `std` + `octo-compiler`; no third-party
  dependencies and no public `octo` CLI flags. `refresh [--check]` regenerates
  the exact UI/LLVM snapshots from the compiler library; `outline <file>`
  prints a deterministic single-file source outline without following imports
  (D113; usage errors exit 2, file/parse errors exit 1); `map <file>`
  prints a deterministic single-file module map without following imports,
  `show <file> <name>` prints one declaration's detail, `reflect <file>`
  prints the canonical `octo-reflect-v1` declaration-metadata schema dump with
  its deterministic digest without following imports (D459), `meta-eval <file>
  <expr> [--private] [--cached]` evaluates one canonical `octo-meta-expr-v1`
  expression against that schema with default deterministic budgets and prints
  `schema:`/`module:`/`private:`/`value:` lines (D500), with `--cached`
  adding a `cache:` hit/miss/disabled line through the shared cache root
  (D544), `meta-manifest
  <file> <position:expr>...` builds and validates the canonical
  `octo-meta-manifest-v1` manifest from ordered `decl`/`field`/`variant`/
  `method` splice requests with default budgets and prints `manifest:`/
  `schema:`/`module:`/`schema_digest:`/`expansions:`/`digest:`/`canonical:`
  lines (D517), and `deps <file>`
  prints transitive imports in dependency order with repository-relative paths
  and fails on import cycles (D387); `callers <file> <name>` prints sorted
  single-file syntactic call sites for exact callable names, `Type.method`
  targets, trait-qualified calls through in-file impls, and `*.method` suffix
  targets, while `reaching-tests <file> <name>` prints declared tests that
  transitively reach a target with the shortest deterministic callee path
  (D408; both parse one file without imports or type inference, reject
  unknown names with exit 1, and reject bad usage with exit 2); `counts
  [--check|--write]` derives the generated suite counts and wasm export count,
  and keeps the block between
  `<!-- octo-dev counts begin -->` and `<!-- octo-dev counts end -->` in
  `docs/handover.md` fresh; `audit` checks decision headings/unique contiguous
  ids/references, `D001–DNNN` and `current DNNN suite` markers, diagnostic
  codes, fixture layout, snapshot presence, counts freshness, the
  canonical document roles/duplication guard (D124/D125), and the root
  agent-guide 32 KiB context budget plus package-local worker-guide
  existence/links (D394). `bench save
  <baseline> [fixture] [samples]` and `bench compare <baseline> [fixture]
  [samples] [tolerance-pct]` measure compiler self-profile medians through the
  library, record host/Rust/Clang/fixture/sample context, and exit 1 when a
  saved-baseline tolerance ratchet regresses (D386). Regenerate snapshots
  with `octo-dev refresh` and the counts block with `octo-dev counts
  --write`; `octo-dev pass-dump <file>` prints canonical pass before/after
  MIR/CFG/machine-IR dumps in the D406 order
  (`constant-folding`, `dead-code-elimination`, `proved-check-elimination`) and
  `--bless` is the only snapshot-bless path for
  `tests/pass/<case>/expected.dump` (D403/D406; never hand-edit pass snapshots;
  add corpus cases for new pass behavior and bless them);
  `differential-fuzz` now runs twenty-seven deterministic families
  (`scalar`/`structs`/`enums`/`generics`/`contracts`/`traits`/`patterns`/
  `aggregates`/`parallel`/`nested`/`strings`/`tuples`/`vectors`/`loops`/
  `operators`/`refs`/`recursion`/`booleans`/`constants`/`bindings`/
  `comparisons`/`mixed`/`arithmetic`/`lists`/`ownership`/`control`/`methods`) with
  `octo-fuzz-v1` replay tokens and level minimization
  (D382/D405/D450/D451/D457/D464/D468/D471/D474/D478/D485/D487/D489/D491/D492/D506/D518/D525/D529/D536/D546/D556); keep new
  generators compiling across deterministic seeds and replay-tested on all
  three engines;
  `octo-dev audit` must pass and validates `tests/pass` input/dump presence.
  `octo-dev plans` renders each recipe's cost inputs and deterministic `emit=`
  fragment from `TargetProfile::facts()`/recipe emitters; keep `chosen=none`,
  update `docs/benchmarks.md` when recipe emitter or cost-input behavior
  changes, and never derive a threshold from a single observation (D407).
  The public `octo emit/build/run --mir-passes <list>` surface is an explicit
  ordered opt-in over the registered pass names and must print the stderr note;
  keep the default pipeline and `--opt` snapshots unchanged (D406).
  Decision file order is not enforced
  because backfilled decisions (D051/D052 after D053) may be out of order.
- **Package manifest (`octo.toml`, D033):** current directory only and only
  when `<file>` is omitted; `[package] name` (ASCII letters/digits/`_`/`-`)
  and `entry` (relative path) are the only supported keys; the parser is
  dependency-free and strict (`#` comments and `\"`/`\\` escapes allowed;
  unknown sections/keys, duplicates, malformed strings, invalid names, and
  missing fields are line-located exit-1 errors). With a manifest, `build`
  default outputs use `name` (`<name>`, `lib<name>.a`, `<name>.wasm`), `-o`
  wins, and `--rust-crate` uses `name` as the package stem; explicit files
  keep the old defaults and ignore the manifest. Do not add dependencies,
  workspaces, profiles, or upward discovery without a new decision.
- **No unmeasured claims.** In docs or comments, distinguish measured facts
  from targets or expectations.

## Token-efficient code rules

- Prefer one generic / `impl Trait` (or equivalent) API over near-copies;
  extract shared logic when it appears twice.
- Prefer derives and existing macros over hand-rolled trait impls; do not
  paste macro-expanded output into chat or the repo.
- Prefer iterators, `?`, and early returns over nested match boilerplate.
- Let types and bounds document the code; do not restate them in comments.
  Name a standard pattern when it fits instead of re-explaining it.
- Change the smallest surface: the generic/helper, not every call site;
  edit unexpanded source only.
- After each change, typecheck/compile before rewriting; fix the error do not
  regenerate the whole file.
- Per task: state the goal and reuse constraint, verify with the check/build
  and named tests, and leave drive-by refactors outside that API out of scope.
- Do not copy-paste functions to tweak types, hand-write trait impls when a
  derive/generic impl exists, or rewrite for clarity without a reuse
  constraint.

## Working style

- Start with the smallest end-to-end slice. Get `main → LLVM IR text → clang-19
  → executed binary` working before expanding the language.
- Prefer `cargo test`; keep the test harness self-contained and dependency-light.
- When a design question is unresolved during implementation, choose the
  reversible option consistent with `docs/design.md` and record the decision
  in `docs/handover.md` or the relevant doc.
- Leave the working tree clean after commits; do not commit generated build
  artifacts.
