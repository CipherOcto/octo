# LNSL --- Language RFC 0.1

**Working designation:** LLM-Native Systems Language (LNSL)\
**Status:** Architecture baseline; several semantic sections remain
provisional.\
**Bootstrap:** Rust\
**Backend:** LLVM\
**Primary objective:** Minimize total LLM token expenditure per
successfully completed programming task.

## RFC set

  -----------------------------------------------------------------------
  RFC                                 Subject
  ----------------------------------- -----------------------------------
  RFC-001                             Language kernel, lexical model,
                                      syntax and core semantics

  RFC-002                             Unified staged metaprogramming

  RFC-003                             Canonical semantic graph, source
                                      synchronization and deltas

  RFC-004                             LLM Context Interface (LCI)

  RFC-005                             Token-economy benchmarks and
                                      evaluation methodology

  RFC-006                             Rust bootstrap compiler and LLVM
                                      architecture
  -----------------------------------------------------------------------

## Normative language

The words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and
**MAY** are used as requirements language.

This is an architecture baseline, not a claim that every detail is
finalized. Sections marked **OPEN** require experiments or a later RFC
before implementation becomes normative.

## Established design decisions

-   Aggressive source compression.
-   Source and structural-delta editing are equally native.
-   Adaptive type annotation: infer where unambiguous; require
    annotations at unresolved or contract-sensitive boundaries.
-   Static, inferred, structural and parametric type system.
-   Unified staged evaluator for compile-time computation, reflection,
    syntax generation and specialization.
-   Canonical semantic graph shared by source and delta interfaces.
-   Rust bootstrap compiler and LLVM backend.
-   LLM Context Interface as a compiler subsystem.

## Core thesis

The language optimizes for *tokens per successfully completed task*, not
character count. It reduces information that must be generated,
repeated, remembered and repaired while preserving precise semantics,
safe systems programming and efficient native code.

## Implementation guardrail

Do not implement every proposed feature at once. First validate the
compression kernel, semantic graph, staged evaluator and task-token
benchmark on a deliberately small prototype.
