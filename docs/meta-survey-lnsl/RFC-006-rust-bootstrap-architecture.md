# RFC-006: Rust Bootstrap Compiler and LLVM Architecture

**Status:** Proposed implementation architecture\
**Depends on:** RFC-001 through RFC-005

## 1. Purpose

Specify the first implementation architecture and sequencing for a Rust
bootstrap compiler that can eventually be replaced by a self-hosted
compiler.

## 2. Design constraints

-   Rust is the bootstrap implementation language, not the source
    language's semantic authority.
-   LLVM is the initial backend, not the language's primary IR.
-   The metaprogramming evaluator is an early architectural component.
-   Source and delta inputs converge on the same semantic graph.
-   Compiler services must support LCI queries.
-   Incremental computation must be designed in, not bolted on later.

## 3. Proposed repository

``` text
lnsl/
  compiler/
    lexer/
    parser/
    syntax_ir/
    semantic_graph/
    diagnostics/
    typecheck/
    inference/
    evaluator/
    reflection/
    transforms/
    specialization/
    ownership/
    effects/
    delta/
    incremental/
    mir/
    bir/
    llvm/
    driver/

  lci/
    summaries/
    context/
    diagnostics/
    protocol/
    tokenization/

  runtime/
    core/
    memory/
    collections/
    concurrency/

  std/
  tests/
    syntax/
    types/
    metaprogramming/
    deltas/
    llvm/
    benchmarks/

  docs/
    rfc/
    grammar/
    design/
```

The directory structure is provisional. Avoid creating empty crates for
every directory before module boundaries are validated.

## 4. Component responsibilities

  Component        Responsibility
  ---------------- ----------------------------------------------------
  Lexer            Tokens, spans, lexical diagnostics
  Parser           Surface grammar to syntax representation
  Syntax IR        Syntax nodes, hygiene, provenance
  Semantic graph   Stable IDs, declarations, references, dependencies
  Type checker     Constraint generation and resolution
  Inference        Type inference and ambiguity reporting
  Evaluator        Typed compile-time execution
  Reflection       Compile-time metadata queries
  Transforms       Syntax and semantic transformations
  Specialization   Generic instantiation and cache keys
  Ownership        Borrowing, moves and lifetime validation
  Effects          Effect inference and checking
  Delta            Structural edit parsing and application
  Incremental      Dependency tracking and query invalidation
  MIR              Typed, high-level semantic representation
  BIR              Lowered backend representation
  LLVM             LLVM IR generation and target integration
  LCI              Context, summaries and diagnostics
  Driver           CLI, build orchestration and linking

## 5. Rust implementation choices

Initial recommendations: - Arena-backed syntax and semantic nodes. -
Interned identifiers and types. - Opaque stable declaration IDs. -
Structured diagnostics. - Explicit compiler phase boundaries. -
Immutable or versioned semantic snapshots where practical. -
Dependency-tracked query computation.

Evaluate an incremental query framework such as Salsa, but keep the
semantic model independent of the framework.

## 6. Parser

A handwritten parser or Pratt parser is suitable for the initial
expression grammar.

The parser must: - Produce precise spans. - Recover from common syntax
errors. - Preserve comments/trivia needed for source synchronization. -
Avoid embedding type inference in parsing. - Keep ambiguity resolution
deterministic.

## 7. Semantic graph

Implement stable IDs, declaration versions and dependency edges before
building delta editing.

The graph should distinguish: - Semantic identity. - Current content. -
Source location. - Generated provenance. - Dependency category. -
Validation state.

Use versioned snapshots or transactional candidate graphs so failed
deltas do not mutate accepted program state.

## 8. Type representation

Use interned type structures with explicit forms for: - Primitive
types. - Nominal types. - Structural records. - Tuples. - Arrays and
vectors. - Functions. - References and pointers. - Generic parameters. -
Compile-time value parameters. - Algebraic variants. - Effects.

Type inference should generate constraints and resolve them in a
dedicated phase. Do not hide arbitrary inference decisions in parser
code.

## 9. Compile-time evaluator

Implement an interpreter over a typed, restricted language subset.

Initial evaluator operations: - Constants. - Arithmetic and
comparisons. - Branches. - Bounded loops. - Function calls. - Type
construction. - Reflection. - Syntax-object construction. - Declaration
generation.

The evaluator must enforce fuel, memory, recursion and capability limits
from its first usable version.

Do not use Rust procedural macros as the implementation of LNSL
metaprogramming semantics.

## 10. Intermediate representations

### 10.1 SIR

Syntax, source spans, hygiene, comments/trivia and generation
provenance.

### 10.2 CSG

Stable semantic declarations, expressions, types, dependencies and
source associations. Shared by source and delta interfaces.

### 10.3 MIR

Resolved types, generic instantiations, ownership/effect facts,
compile-time stages and high-level operations.

### 10.4 BIR

Explicit control flow, memory operations, target data layout and
ABI-facing constructs.

### 10.5 LLVM IR

Generated from BIR. LLVM optimization and code generation follow.

LLVM IR MUST NOT be used as the canonical representation for macros,
source edits or high-level semantic transformations.

## 11. LLVM integration

Initial target: - Native object generation. - Platform linker
integration. - Integer and floating-point operations. - Structs, tuples
and arrays. - Functions and calls. - Control flow. - Basic references
and pointers. - Runtime support calls. - Generic specialization.

Pin and document the LLVM version used by the bootstrap compiler. Keep
LLVM-specific types out of public semantic APIs.

## 12. Incremental compilation

Track dependencies for: - Types. - Values. - Compile-time
computations. - Layout and ABI. - Generated declarations. - Effects. -
Target configuration.

A change should invalidate the smallest correct dependency region.

Correctness takes priority over avoiding recompilation. If dependency
completeness cannot be proven, invalidate conservatively.

## 13. LCI implementation

Start with: - CLI queries. - JSON request/response protocol. - Module
and type summaries. - Symbol/dependency lookup. - Structured
diagnostics. - Token-budgeted context. - Semantic graph version
reporting.

Do not require an external agent protocol for the compiler's internal
LCI API.

## 14. Build and test strategy

Test each phase independently: - Lexer/parser golden tests. - Syntax
normalization tests. - Type inference and ambiguity tests. - Evaluator
determinism and budget tests. - Hygiene tests. - Delta transaction and
conflict tests. - Incremental invalidation tests. - LLVM IR
verification. - Native execution tests. - LCI budget and freshness
tests. - End-to-end LLM token benchmarks.

## 15. Implementation sequence

1.  RFC and grammar test corpus.
2.  Lexer, parser and diagnostics.
3.  SIR and basic CSG.
4.  Minimal type checker and inference.
5.  MIR and basic LLVM backend.
6.  Executable language kernel.
7.  Projections, pipelines and placeholders.
8.  Compile-time evaluator.
9.  Reflection and derivation.
10. Stable IDs and structural deltas.
11. Incremental validation.
12. LCI.
13. Ownership and effects maturity.
14. Standard library and FFI.
15. Self-hosting.

The evaluator architecture must be planned from the beginning even
though the first executable milestone may precede its full
implementation.

## 16. Self-hosting

The Rust compiler remains the bootstrap implementation.

Self-hosting is achieved when the LNSL compiler can compile its own
source and produce a compiler executable that passes the same
conformance suite.

The project should retain: - Rust bootstrap compiler. - Reproducible
bootstrap procedure. - Cross-checking tests between bootstrap and
self-hosted compiler. - Versioned compiler conformance corpus.

## 17. First prototype acceptance criteria

The prototype should support: 1. Functions and inferred types. 2.
Structural record types. 3. Field projections. 4. Pipelines. 5.
Contextual placeholders with deterministic arity. 6. Basic compile-time
functions. 7. Syntax-object generation. 8. One user-defined derivation.
9. Stable semantic declaration IDs. 10. Source and delta input paths.
11. LLVM native compilation. 12. Token benchmark harness.

A prototype is successful only if it demonstrates a meaningful reduction
in total task-token cost on a controlled workload while preserving
equivalent behavior.
