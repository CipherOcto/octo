# RFC-003: Canonical Semantic Graph, Source Synchronization and Deltas

**Status:** Proposed architecture\
**Depends on:** RFC-001 and RFC-002

## 1. Purpose

Define the common semantic foundation for complete-source compilation
and structural-delta editing.

Both interfaces MUST produce and modify the same canonical semantic
program. Neither is a second-class adapter.

## 2. Core model

The compiler maintains a Canonical Semantic Graph (CSG).

The CSG represents: - Modules and namespaces. - Declarations and stable
identities. - Expressions and types. - References and dependencies. -
Effects and ownership facts. - Generated declarations. - Source
provenance. - Compilation state.

The CSG is authoritative for semantic identity and dependency analysis.
Authored source remains authoritative for user-authored spelling,
comments, formatting and source annotations.

## 3. Stable semantic identities

Every declaration receives a stable identity independent of: - Source
line number. - Current declaration name. - Formatting. - File offset.

Identity MUST survive ordinary renames and localized edits.

The implementation SHOULD use opaque IDs with a persistence strategy.
Hashes MAY help detect content changes but MUST NOT be the sole identity
mechanism where a small edit would unintentionally create a new
identity.

The compiler must distinguish: - Declaration identity. - Declaration
content/version. - Source location. - Generated origin.

## 4. Dual input interfaces

### 4.1 Source input

Complete source is parsed into syntax IR and reconciled with the CSG.

### 4.2 Delta input

A structural delta identifies target declarations and operations, then
updates a candidate CSG.

Both paths invoke the same semantic validation pipeline.

## 5. Delta operation set

Initial operations:

  Operation   Meaning
  ----------- -----------------------------------------------
  `add`       Add a declaration or member
  `modify`    Change an existing declaration
  `remove`    Remove a declaration or member
  `rename`    Rename with reference tracking
  `derive`    Attach or update generated behavior
  `move`      Move a declaration between modules/namespaces
  `replace`   Replace a selected structural node
  `assert`    Require a precondition

Illustrative source-like delta:

``` text
patch users {
    modify User {email:str}
    add fn emails(xs) = xs |> map(.email)
}
```

This is a proposed surface representation. A structured wire
representation is also required.

## 6. Delta addressing

A delta SHOULD target a stable declaration ID. Human-readable names may
be used as a convenience only when they resolve uniquely.

A delta MAY include: - Expected declaration identity. - Expected prior
version or semantic hash. - Expected type. - Expected structural
precondition. - Expected module identity.

Line numbers MUST NOT be the sole target mechanism.

## 7. Transactional semantics

Delta application is atomic.

Required sequence:

1.  Resolve targets.
2.  Validate preconditions.
3.  Apply edits to a candidate graph.
4.  Recompute affected declarations and dependencies.
5.  Run type, ownership, effect and metaprogramming validation.
6.  Commit the candidate graph if valid.
7.  Otherwise reject the transaction and preserve the accepted graph.

A failed delta MUST NOT leave partial semantic mutations.

## 8. Conflict handling

If a target has changed since the delta was authored, the compiler
reports a conflict.

It MUST NOT silently overwrite the newer declaration.

Conflict diagnostics SHOULD identify: - Target declaration. - Expected
version. - Actual version. - Conflicting structural region. - Whether
automatic rebase is safe.

Automatic rebase is permitted only when the compiler can establish that
the edits do not overlap semantically.

## 9. Source synchronization

After a successful delta, the compiler attempts to produce a localized
source patch.

The synchronization layer MUST preserve: - Comments. - Formatting
outside the changed region. - User-authored annotations. - Source
provenance. - Stable declaration identities.

If a localized patch cannot faithfully represent the semantic change,
the compiler MUST report this and provide a complete replacement for the
affected declaration or file. It MUST NOT silently discard source
information.

## 10. Generated declarations

Generated declarations are associated with: - The generating
transformation. - Input declaration identities. - Compile-time
arguments. - Expansion version. - Generated semantic identity. - Source
provenance.

A change to a derivation invalidates generated declarations whose
provenance depends on it.

Users must be able to inspect and debug generated declarations without
treating them as ordinary authored source.

## 11. Incremental invalidation

The CSG maintains dependency edges.

When a declaration changes, the compiler invalidates only dependent
semantic queries and generated artifacts.

Dependency categories SHOULD distinguish: - Type dependency. - Value
dependency. - Compile-time dependency. - Layout/ABI dependency. - Effect
dependency. - Generated-code dependency. - Build configuration
dependency.

The implementation MUST avoid both stale results and unnecessary
whole-program invalidation.

## 12. Semantic equivalence

Equivalent source forms may map to equivalent semantic nodes.

Normalization MUST preserve: - Evaluation order. - Side effects. -
Ownership moves and borrows. - Error behavior. - Floating-point
semantics. - Panic/trap behavior where observable. - Source provenance
needed for diagnostics.

Textual similarity is not proof of semantic equivalence.

## 13. Undo and audit

The compiler SHOULD retain transaction history sufficient for: - Undo. -
Diff. - Conflict diagnosis. - Agent audit. - Reproduction of accepted
changes.

The persistence format and retention policy are OPEN.

## 14. Acceptance tests

-   Parse source and construct a CSG.
-   Apply equivalent source edit and semantic delta.
-   Preserve declaration identity through rename.
-   Reject stale preconditions.
-   Roll back failed transactions.
-   Preserve comments during localized source synchronization.
-   Invalidate dependent compile-time results.
-   Avoid invalidating unrelated modules.
-   Inspect generated declaration provenance.
