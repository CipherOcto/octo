# RFC-004: LLM Context Interface (LCI)

**Status:** Proposed architecture\
**Depends on:** RFC-001 and RFC-003

## 1. Purpose

Provide compact, structured, budget-aware access to compiler knowledge
so an LLM does not need to ingest entire source files or repositories to
perform localized work.

The LCI is a compiler subsystem, not a language feature.

## 2. Design goals

-   Reduce context tokens required for a task.
-   Expose authoritative type and API information.
-   Discover available transformations and capabilities.
-   Return actionable diagnostics.
-   Support source and delta workflows.
-   Avoid stale summaries.
-   Remain model- and tokenizer-independent.

## 3. Interface forms

Initial delivery: 1. CLI. 2. Structured JSON request/response protocol.
3. Library API within the compiler process.

Later integrations MAY include: - Language server. - MCP server. - IDE
agent protocol. - Build-system integration.

The semantic API must not depend on one agent protocol.

## 4. Core query operations

Provisional CLI:

``` text
lnsl lci summary <module>
lnsl lci type <type>
lnsl lci symbol <name-or-id>
lnsl lci deps <symbol>
lnsl lci callers <symbol>
lnsl lci diagnostics
lnsl lci diff
lnsl lci expand <symbol>
lnsl lci transformations <type>
```

## 5. Summary levels

The LCI SHOULD support: - Public API summary. - Type summary. -
Dependency summary. - Relevant implementation excerpt. - Full source
retrieval. - Generated expansion summary. - Recent semantic changes.

The default response should be the smallest useful representation for
the requested operation.

## 6. Token budgets

A request MAY specify a maximum token budget.

Illustrative CLI:

``` text
lnsl lci context users --budget 1200
```

The budget is a presentation limit. It MUST NOT truncate or alter the
compiler's internal semantic model.

When content exceeds the budget, the LCI should prioritize: 1. Relevant
public contracts. 2. Required type definitions. 3. Direct dependencies.
4. Affected implementations. 5. Additional context by relevance.

The response MUST identify omitted categories and provide continuation
or targeted-query options.

## 7. Tokenizer adapters

Token counting MUST use actual tokenizer implementations or compatible
official libraries.

The LCI SHOULD support pluggable tokenizer adapters. It MUST NOT assume
character count or whitespace-delimited words approximate model token
count.

If no tokenizer is configured, the response should report byte/character
estimates as estimates, not token counts.

## 8. Symbol and type discovery

A symbol response SHOULD include: - Stable semantic ID. - Qualified
name. - Signature. - Visibility. - Effect summary. - Relevant
constraints. - Source location. - Dependencies. - Generated/authored
status.

A type response SHOULD include: - Nominal or structural identity. -
Fields and types. - Variants. - Relevant capabilities. - Layout when
requested. - Derivations available or applied.

## 9. Transformation discovery

Example:

``` text
lnsl lci transformations User
```

Possible result:

``` text
type User
fields:
  id: UUID
  name: str
  active: bool

available derivations:
  Eq
  Hash
  Debug
  Serialize
  Deserialize
  Validate
  OpenAPI
```

The result MUST reflect actual compiler-visible capabilities, not
guessed library conventions.

## 10. Diagnostics

Diagnostics should be compact, structured and machine-actionable.

Illustrative text:

``` text
E104 users.active_users
expected: List[User]
found:    List[str]
cause:    map(.name)
```

Structured diagnostic fields: - Code. - Severity. - Stable declaration
ID. - Source span. - Expected type. - Actual type. - Root-cause
relation. - Related locations. - Suggested fix, if available. - Whether
the fix is mechanically safe.

Suggested fixes MUST be distinguishable from compiler-established facts.

## 11. Freshness and versioning

Every LCI response SHOULD include: - Project/build identity. - Semantic
graph version. - Relevant declaration versions. - Whether the response
is complete or budget-limited.

An agent applying a delta can include the version it used as a
precondition.

## 12. Security

The LCI MUST respect: - Module visibility. - Workspace permissions. -
Compile-time capability restrictions. - Secret redaction rules. - Build
environment boundaries.

It MUST NOT expose environment secrets or arbitrary filesystem contents
through summaries.

## 13. Acceptance tests

-   Generate module summary within budget.
-   Retrieve exact type signature.
-   Discover only registered transformations.
-   Return structured diagnostic.
-   Detect stale semantic version.
-   Preserve privacy and module visibility.
-   Produce tokenizer counts using a selected tokenizer adapter.
